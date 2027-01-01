//! SQLite storage of notes and RAG (with sqlite-vec). Isolation by `profile_id`
//! is mandatory in every query (invariant, spec §9.5). See spec §5.2.
//!
//! The RAG vector is stored in a `vec0` virtual table with a **partition key**
//! of `profile_id` — this guarantees correct per-profile kNN (rather than "top-k
//! across all profiles, then filtering"). The vector dimensionality is fixed on
//! the first insert (lazy).

use std::sync::{Mutex, Once};

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::entities::attachment::{AttachmentHit, IndexState};
use crate::entities::note::Note;
use crate::entities::rag::{RagDocument, RagHit, RagSourceInfo, RagStoredSource};
use crate::entities::self_model::SelfModel;
use crate::shared::storage::schema::DB_SCHEMA;

static REGISTER_VEC: Once = Once::new();

/// Registers the sqlite-vec extension (once per process).
fn register_sqlite_vec() {
    // The entry-point function's type is inferred from sqlite3_auto_extension's
    // signature; transmute annotations here would only add noise (this is the
    // canonical sqlite-vec pattern).
    #[allow(clippy::missing_transmute_annotations)]
    REGISTER_VEC.call_once(|| unsafe {
        rusqlite::ffi::sqlite3_auto_extension(Some(std::mem::transmute(
            sqlite_vec::sqlite3_vec_init as *const (),
        )));
    });
}

/// SQLite storage of notes and RAG.
pub struct Db {
    conn: Mutex<Connection>,
}

impl Db {
    /// Opens the DB at a path (creating it if absent) and applies migrations.
    pub fn open(path: &std::path::Path) -> Result<Self> {
        register_sqlite_vec();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        Self::from_conn(conn)
    }

    /// Opens an in-memory DB (for tests).
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        register_sqlite_vec();
        Self::from_conn(Connection::open_in_memory()?)
    }

    /// Runs `f` with everything it writes inside **one** explicit transaction —
    /// a fixture accelerator for tests that seed a file-backed DB, not a
    /// production primitive.
    ///
    /// Every write method takes the lock itself and runs in autocommit, i.e. one
    /// implicit transaction (one fsync) per statement — and both `rag_insert` and
    /// `delete_matching` issue two statements per row, so seeding a few hundred
    /// rows costs a four-figure number of fsyncs. The transaction is *opened and
    /// committed around* `f` rather than held across it: [`Mutex`] is not
    /// reentrant, so the lock must be released before `f` calls back into `Db` —
    /// but a transaction belongs to the **connection**, not to the lock, so the
    /// writes in between join it regardless.
    ///
    /// Not panic-safe by design: a panic inside `f` leaves the transaction open,
    /// and dropping the connection at the end of the test rolls it back. Use it
    /// for seeding, not around assertions.
    #[cfg(test)]
    pub(crate) fn batch<T>(&self, f: impl FnOnce() -> T) -> T {
        self.conn.lock().unwrap().execute_batch("BEGIN").unwrap();
        let out = f();
        self.conn.lock().unwrap().execute_batch("COMMIT").unwrap();
        out
    }

    fn from_conn(conn: Connection) -> Result<Self> {
        let mut conn = conn;
        migrate(&mut conn)?;
        attachment_move::carry_over(&mut conn);
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}

/// Brings the DB to the current schema (ADR 0006): additive DDL (idempotent, every
/// time) + a baseline `user_version` stamp + breaking steps in transactions. Downgrade
/// (a DB newer than the app) — a protective `bail`; the user-facing localized refusal
/// is placed by [`crate::features::data_migration`] (peeking `user_version` before
/// opening storage).
fn migrate(conn: &mut Connection) -> Result<()> {
    // The baseline and its stamp are **one** transaction. In autocommit every
    // statement was a transaction of its own — 31 on a fresh file, each with a
    // journal created and deleted and two fsyncs — so a fresh database cost 31
    // commits where one does, and a failure partway left the tables before it
    // behind. Measured (docs/journal/storage.md, "the schema in one transaction"):
    // a fresh `Db::open` 363 ms → 13 ms on a slow disk, and the test suite on the
    // Windows CI runner 562 s → 161 s. On an existing database the statements write
    // nothing, so the transaction commits empty.
    let tx = conn.transaction()?;
    // CREATE ... IF NOT EXISTS runs EVERY time — this is the mechanism for adding new
    // tables/indexes to an existing DB without a version bump (the additive policy, F12).
    baseline_ddl(&tx)?;

    let from = read_user_version(&tx)?;
    if from > DB_SCHEMA {
        // Dropping `tx` rolls the DDL above back: a newer version's file is refused
        // untouched.
        bail!("data.db is from a newer app version (schema {from}, supported is {DB_SCHEMA})");
    }
    // An existing/fresh DB (user_version = 0) gets stamped with the baseline version.
    // This is not a data migration (the DDL is idempotent) — no pre-migration backup needed.
    if from == 0 {
        set_user_version(&tx, DB_SCHEMA)?;
    }
    tx.commit()?;
    apply_db_steps(conn, DB_STEPS, from)?;
    Ok(())
}

/// A breaking SQLite migration step: a schema/data transformation in a transaction. The
/// `DB_STEPS` registry is empty for now (all schemas = 1); the first real breaking
/// change will add a step + a fixture.
#[allow(dead_code)] // constructed by the first real migration (and in tests)
struct DbStep {
    to: u32,
    summary: &'static str,
    apply: fn(&Connection) -> Result<()>,
}

const DB_STEPS: &[DbStep] = &[];

/// Runs breaking steps `> from`: each in its own transaction **together** with the
/// `user_version` update — on error, a full rollback (neither the schema nor the
/// version changes).
fn apply_db_steps(conn: &mut Connection, steps: &[DbStep], from: u32) -> Result<()> {
    // `from.max(1)`: baseline = 1, real steps start at 2 (the 0→1 stamp is not a step).
    for step in steps.iter().filter(|s| s.to > from.max(1)) {
        let tx = conn.transaction()?;
        (step.apply)(&tx).with_context(|| format!("data.db migration → v{}", step.to))?;
        set_user_version(&tx, step.to)?;
        tx.commit()?;
    }
    Ok(())
}

fn read_user_version(conn: &Connection) -> Result<u32> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? as u32)
}

fn set_user_version(conn: &Connection, v: u32) -> Result<()> {
    // `PRAGMA user_version = N` doesn't accept a bound parameter — we format
    // it in (v: u32, injection is impossible). Inside a transaction the
    // change is atomic with it.
    conn.execute_batch(&format!("PRAGMA user_version = {v};"))?;
    Ok(())
}

/// Reads the `PRAGMA user_version` of a DB file (0 — file missing / fresh). For
/// coordinating the shared pre-migrate moment in [`crate::features::data_migration`]:
/// the downgrade guard and the backup decision are made before opening storage.
pub fn peek_user_version(path: &std::path::Path) -> Result<u32> {
    if !path.exists() {
        return Ok(0);
    }
    let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    read_user_version(&conn)
}

/// Whether there are pending **real** breaking DB migrations. Baseline (0→1) doesn't
/// count — it's idempotent and needs no backup. Determines whether the DB is included
/// in the pre-migration backup.
pub fn needs_step_migration(user_version: u32) -> bool {
    DB_STEPS.iter().any(|s| s.to > user_version.max(1))
}

// ---------- compaction (VACUUM) ----------
//
// A long-lived `data.db` accumulates free pages — deleted notes, `/rag remove`d
// chunks, an attachment index dropped with its chat — and SQLite never returns
// them to the file system on its own. Backup and restore compact it (spec
// §12.3): the archive carries a compacted copy, and a restore compacts what it
// unpacked (an archive made before this existed, or by another tool, is
// fragmented).
//
// Both entry points work on a **file** and open a bare connection, deliberately
// not going through [`Db::open`]: no migration is run, so compacting neither
// writes a schema into someone else's database nor trips the downgrade guard.
// The callers hold the single-instance lock, so the file is quiescent.
//
// `VACUUM` preserves `PRAGMA user_version` and the ROWIDs of tables with an
// explicit `INTEGER PRIMARY KEY` — which is what keeps the `vec0` indexes
// joinable (`rag_vectors.rowid = rag_documents.rowid`). That is a load-bearing
// property rather than an incidental one, so it is pinned by
// `vacuum_into_preserves_the_vector_index`.

/// Writes a compacted copy of the database at `src` into a **new** file `dest`
/// (`VACUUM INTO`). The copy is a single self-contained file — a WAL, if there
/// is one, is folded in — so it needs no `-wal`/`-shm` sidecars.
///
/// The source is left untouched, which is load-bearing rather than tidiness —
/// this runs on live user data during a backup, and **a backup must not modify
/// what it is backing up**. Two measured hazards are closed for it: SQLite
/// deletes a stale `data.db-wal` next to a file it reads as zero-page (a
/// VFS-level delete that read-only flags do not prevent), hence the header
/// check below; and a read-write open tidies up the directory, hence the
/// read-only open. The price is that a genuinely hot WAL cannot be recovered
/// read-only and this fails instead — the caller then packs `data.db` together
/// with its sidecars, which is the consistent thing to do anyway.
pub fn vacuum_into(src: &std::path::Path, dest: &std::path::Path) -> Result<()> {
    use rusqlite::OpenFlags;

    register_sqlite_vec();
    if !is_sqlite_file(src) {
        bail!("{} is not a SQLite database", src.display());
    }
    let dest_str = dest
        .to_str()
        .with_context(|| format!("non-UTF-8 destination path {}", dest.display()))?;
    // `VACUUM INTO` refuses to write into a file that already exists.
    if dest.exists() {
        std::fs::remove_file(dest)
            .with_context(|| format!("removing a stale {}", dest.display()))?;
    }
    let conn = Connection::open_with_flags(
        src,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("opening {} read-only", src.display()))?;
    // The file name is an ordinary SQL expression, so it binds as a parameter.
    conn.execute("VACUUM INTO ?1", [dest_str])
        .with_context(|| format!("compacting {} into {}", src.display(), dest.display()))?;
    Ok(())
}

/// A compacted copy of a database held in SQLite's memory (`memdb`), not on
/// disk: what [`vacuum_into_memory`] makes. Its bytes are the file a
/// [`vacuum_into`] would have written. Dropped, the memory is freed — the
/// `memdb` lives exactly as long as the one connection to it.
pub struct MemoryCopy {
    conn: Connection,
}

impl MemoryCopy {
    /// The copy's bytes — the database file it would be on disk. SQLite hands
    /// a `memdb`'s pages over without copying them.
    pub fn bytes(&mut self) -> Result<rusqlite::serialize::Data<'_>> {
        self.conn
            .serialize(rusqlite::MAIN_DB)
            .context("reading the compacted copy out of memory")
    }
}

/// [`vacuum_into`], into memory: the same compacted copy, with no scratch file.
/// Writing that file was most of a big database's compaction on a slow disk —
/// 4.06 s for 285 MB, where this took 0.24 s
/// (docs/research/backup-big-entry.md §5, F2). The copy costs RAM — up to about
/// twice the database's size, as `memdb` grows its buffer by doubling — so the
/// caller decides when it fits. The source is opened as
/// [`vacuum_into`] opens it: header-checked, read-only, never modified.
pub fn vacuum_into_memory(src: &std::path::Path) -> Result<MemoryCopy> {
    use rusqlite::OpenFlags;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);
    register_sqlite_vec();
    if !is_sqlite_file(src) {
        bail!("{} is not a SQLite database", src.display());
    }
    // A `memdb` name is shared by every connection of the process that opens
    // it, so each copy gets one of its own.
    let name = format!(
        "file:/mindfork-compact-{}-{}?vfs=memdb",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    // Opened first and held: a `memdb` is freed when its last connection closes,
    // and the `VACUUM INTO` below opens and closes one of its own.
    let conn = Connection::open_with_flags(
        &name,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .context("opening an in-memory database")?;
    // `SQLITE_OPEN_URI` is what makes `VACUUM INTO` read its target as a URI;
    // the source's own name is a path and is read as one.
    let source = Connection::open_with_flags(
        src,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_URI,
    )
    .with_context(|| format!("opening {} read-only", src.display()))?;
    source
        .execute("VACUUM INTO ?1", [&name])
        .with_context(|| format!("compacting {} into memory", src.display()))?;
    Ok(MemoryCopy { conn })
}

/// Compacts the database file in place (`VACUUM`). Transactional: on failure
/// the file is left exactly as it was. Refuses a file that isn't a database
/// rather than opening it (see [`vacuum_into`] on why opening is not free).
pub fn vacuum(path: &std::path::Path) -> Result<()> {
    register_sqlite_vec();
    if !is_sqlite_file(path) {
        bail!("{} is not a SQLite database", path.display());
    }
    let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    conn.execute_batch("VACUUM")
        .with_context(|| format!("compacting {}", path.display()))?;
    Ok(())
}

/// Whether the file starts with the SQLite header magic — i.e. whether handing
/// it to SQLite is safe (see [`vacuum_into`]). An empty file is a valid empty
/// database to SQLite, but deliberately reads as `false` here: it is one of the
/// zero-page cases that provoke the sidecar delete, and there is nothing in it
/// to compact anyway.
pub(crate) fn is_sqlite_file(path: &std::path::Path) -> bool {
    use std::io::Read;

    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 16];
    f.read_exact(&mut head).is_ok() && &head == SQLITE_MAGIC
}

/// The first 16 bytes of every SQLite database file.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// The `user_version` a database file's header records (offset 60, four bytes,
/// big-endian — SQLite's file format), read from the bytes alone: the backup's
/// manifest names the version of the database it packs, and opening the file
/// through SQLite is not free (see [`vacuum_into`]). `None` — not a SQLite
/// file, or shorter than its header. In WAL mode the header can lag a change
/// not yet checkpointed; a compacted copy has no WAL.
pub fn header_user_version(path: &std::path::Path) -> Option<u32> {
    use std::io::Read;

    let mut head = [0u8; 64];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    user_version_in_header(&head)
}

/// [`header_user_version`] of a database's bytes already in hand — a copy in
/// memory ([`vacuum_into_memory`]).
pub fn user_version_in_header(head: &[u8]) -> Option<u32> {
    if head.get(..16)? != SQLITE_MAGIC {
        return None;
    }
    let field: [u8; 4] = head.get(60..64)?.try_into().ok()?;
    Some(u32::from_be_bytes(field))
}

/// The number of free pages a database file's header records (offset 36, four
/// bytes, big-endian), read from the bytes alone, like [`header_user_version`].
/// `0` — nothing a `VACUUM` would give back: a file `VACUUM INTO` wrote, which is
/// what every backup since compaction packs. `None` — not a SQLite file, or
/// shorter than its header. In WAL mode the main file's header can lag; the
/// caller asks whether a `-wal` lies beside it.
pub fn header_freelist_count(path: &std::path::Path) -> Option<u32> {
    use std::io::Read;

    let mut head = [0u8; 64];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    if &head[..16] != SQLITE_MAGIC {
        return None;
    }
    let [a, b, c, d] = [head[36], head[37], head[38], head[39]];
    Some(u32::from_be_bytes([a, b, c, d]))
}

/// The idempotent DB schema (additive; see [`migrate`]).
fn baseline_ddl(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);

         CREATE TABLE IF NOT EXISTS notes (
             id          TEXT PRIMARY KEY,
             profile_id  TEXT NOT NULL,
             content     TEXT NOT NULL,
             tags        TEXT NOT NULL,
             created_at  TEXT NOT NULL,
             updated_at  TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_notes_profile ON notes(profile_id);

         CREATE TABLE IF NOT EXISTS note_vectors (
             note_id     TEXT PRIMARY KEY,
             profile_id  TEXT NOT NULL,
             embedding   TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_note_vectors_profile ON note_vectors(profile_id);

         CREATE TABLE IF NOT EXISTS rag_documents (
             rowid       INTEGER PRIMARY KEY,
             id          TEXT NOT NULL UNIQUE,
             profile_id  TEXT NOT NULL,
             source      TEXT NOT NULL,
             chunk_text  TEXT NOT NULL,
             created_at  TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_rag_profile ON rag_documents(profile_id);

         CREATE TABLE IF NOT EXISTS rag_sources (
             profile_id  TEXT NOT NULL,
             source      TEXT NOT NULL,
             content     TEXT NOT NULL,
             created_at  TEXT NOT NULL,
             PRIMARY KEY (profile_id, source)
         );

         CREATE TABLE IF NOT EXISTS self_models (
             profile_id  TEXT PRIMARY KEY,
             data        TEXT NOT NULL,
             version     INTEGER NOT NULL,
             updated_at  TEXT NOT NULL
         );

         CREATE TABLE IF NOT EXISTS self_model_versions (
             rowid       INTEGER PRIMARY KEY,
             profile_id  TEXT NOT NULL,
             version     INTEGER NOT NULL,
             data        TEXT NOT NULL,
             written_at  TEXT NOT NULL,
             author      TEXT NOT NULL,
             model       TEXT,
             mode        TEXT,
             chat_id     TEXT
         );
         CREATE INDEX IF NOT EXISTS idx_self_model_versions_profile
             ON self_model_versions(profile_id);

         CREATE TABLE IF NOT EXISTS note_links (
             profile_id  TEXT NOT NULL,
             from_id     TEXT NOT NULL,
             to_id       TEXT NOT NULL,
             relation    TEXT NOT NULL,
             created_at  TEXT NOT NULL,
             PRIMARY KEY (profile_id, from_id, to_id, relation)
         );
         CREATE INDEX IF NOT EXISTS idx_note_links_from ON note_links(profile_id, from_id);
         CREATE INDEX IF NOT EXISTS idx_note_links_to ON note_links(profile_id, to_id);

         CREATE TABLE IF NOT EXISTS note_superseded (
             note_id        TEXT PRIMARY KEY,
             profile_id     TEXT NOT NULL,
             superseded_by  TEXT NOT NULL,
             superseded_at  TEXT NOT NULL
         );

         CREATE TABLE IF NOT EXISTS note_rag_links (
             profile_id  TEXT NOT NULL,
             note_id     TEXT NOT NULL,
             source      TEXT NOT NULL,
             created_at  TEXT NOT NULL,
             PRIMARY KEY (profile_id, note_id, source)
         );
         CREATE INDEX IF NOT EXISTS idx_note_rag_note ON note_rag_links(profile_id, note_id);
         CREATE INDEX IF NOT EXISTS idx_note_rag_source ON note_rag_links(profile_id, source);

         CREATE TABLE IF NOT EXISTS llm_history (
             rowid       INTEGER PRIMARY KEY,
             profile_id  TEXT NOT NULL,
             changed_at  TEXT NOT NULL,
             model       TEXT NOT NULL,
             mode        TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_llm_history_profile ON llm_history(profile_id);

         CREATE TABLE IF NOT EXISTS fragments (
             id          INTEGER PRIMARY KEY,
             hash        BLOB NOT NULL UNIQUE,
             chunk_text  TEXT NOT NULL,
             embed_gen   INTEGER,
             embedding   BLOB
         );

         CREATE TABLE IF NOT EXISTS attachment_index (
             id             INTEGER PRIMARY KEY,
             chat_id        TEXT NOT NULL,
             attachment_id  TEXT NOT NULL,
             name           TEXT NOT NULL,
             total          INTEGER,
             UNIQUE (chat_id, attachment_id)
         );

         CREATE TABLE IF NOT EXISTS attachment_fragments (
             index_id     INTEGER NOT NULL,
             fragment_id  INTEGER NOT NULL,
             PRIMARY KEY (index_id, fragment_id)
         ) WITHOUT ROWID;
         CREATE INDEX IF NOT EXISTS idx_attachment_fragments_fragment
             ON attachment_fragments(fragment_id);

         CREATE TABLE IF NOT EXISTS followups (
             id          TEXT PRIMARY KEY,
             profile_id  TEXT NOT NULL,
             chat_id     TEXT NOT NULL,
             about       TEXT NOT NULL,
             due_at      TEXT NOT NULL,
             created_at  TEXT NOT NULL,
             state       TEXT NOT NULL,
             closed_at   TEXT
         );
         CREATE INDEX IF NOT EXISTS idx_followups_state ON followups(state);
         CREATE INDEX IF NOT EXISTS idx_followups_chat ON followups(chat_id);",
    )?;

    // The embedding generation each vector was produced under (see the
    // [`embed_gen`] module). A nullable column is additive and
    // backward-compatible — every query names its columns explicitly, so an
    // older binary simply ignores it — which is exactly the case ADR 0006 F12
    // says needs no `DB_SCHEMA` bump. `CREATE TABLE IF NOT EXISTS` cannot
    // express it, hence the guarded `ALTER` (research §8.1, S2).
    //
    // Deliberately **not** applied to the `vec0` virtual table: a virtual table
    // cannot take an `ALTER`, and it is joined by `rowid` to `rag_documents` (S1).
    // `fragments` is younger than the marker and was created with it.
    for table in ["note_vectors", "rag_documents"] {
        add_column_if_missing(conn, table, "embed_gen", "INTEGER")?;
    }
    // Younger than the table by a day, and both are newer than any release.
    add_column_if_missing(conn, "attachment_index", "total", "INTEGER")?;
    Ok(())
}

/// Whether a table already has a column. Used to make `ALTER TABLE ... ADD
/// COLUMN` idempotent — [`baseline_ddl`] runs on every open. Checked rather
/// than tolerating the "duplicate column name" error: matching on an error
/// string would also swallow a genuinely different failure.
fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    // `PRAGMA table_info(x)` takes no bound parameter, so the name is formatted
    // in — every caller passes a hardcoded table name, so injection is
    // impossible.
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        if row.get::<_, String>(1)? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Adds a column when it is missing (idempotent — see [`column_exists`]).
fn add_column_if_missing(conn: &Connection, table: &str, column: &str, decl: &str) -> Result<()> {
    if !column_exists(conn, table, column)? {
        conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN {column} {decl}"))?;
    }
    Ok(())
}

/// Whether a table exists. The vector tables are created lazily (on the first
/// insert), so readers must check for the table rather than for the recorded
/// dimensionality — the two indexes share `meta.rag_dim`, and either one may have
/// registered it first.
fn table_exists(conn: &Connection, name: &str) -> Result<bool> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type IN ('table','view') AND name = ?1",
            [name],
            |r| r.get(0),
        )
        .optional()?;
    Ok(found.is_some())
}

// ---------- the `meta` key/value table ----------
//
// A handful of small facts about the whole DB live here rather than in their own
// tables: the vector dimensionality shared by both indexes (`rag_dim`), the
// embedding-model fingerprint the stored vectors were produced under
// (`embed_canary`/`embed_model_id`, see [`crate::shared::embed_identity`]), the
// generation counter those vectors are stamped with (`embed_gen`, see the
// [`embed_gen`] module), that model's measured similarity range
// (`embed_cal_*`, see [`crate::shared::embed_calibration`]), and which profiles
// a model change invalidated (`rag_stale_profiles`). Adding one is a key, not a
// schema bump.

/// Vector dimensionality shared by the RAG base and the attachment index.
const KEY_RAG_DIM: &str = "rag_dim";
/// The embedding generation now in force — a monotonic counter bumped on every
/// detected model change. Absent means the first one (see
/// [`current_embed_gen`]).
const KEY_EMBED_GEN: &str = "embed_gen";
/// Embedding of [`crate::shared::embed_identity::CANARY_TEXT`] under the model
/// that produced the stored vectors — a JSON array of f32.
const KEY_EMBED_CANARY: &str = "embed_canary";
/// Display name of that model (metadata for the message shown to the user).
const KEY_EMBED_MODEL_ID: &str = "embed_model_id";
/// Id of the input-prefix convention the stored vectors were produced under
/// ([`crate::shared::embed_prefix::EmbedConvention::id`]). Unlike the model name
/// this **is** part of identity: switching it changes the vector space, and the
/// canary alone can detect that by as little as 0.0025 (see
/// docs/research/embedding-input-prefixes.md §4). Absent on a record written
/// before conventions existed — read as the default one.
const KEY_EMBED_CONVENTION: &str = "embed_convention";
/// The active model's mean cosine over the calibration corpus's **unrelated**
/// pairs — the floor of its usable similarity range (see
/// [`crate::shared::embed_calibration`]). Written together with
/// [`KEY_EMBED_CAL_PARAPHRASE`]; either one missing means "never calibrated",
/// and the project's thresholds are then used exactly as written.
const KEY_EMBED_CAL_UNRELATED: &str = "embed_cal_unrelated";
/// The same model's mean over the **paraphrase** pairs — the ceiling of that
/// range.
const KEY_EMBED_CAL_PARAPHRASE: &str = "embed_cal_paraphrase";
/// Profiles whose RAG documents predate the current embedding model — a JSON
/// array of uuid strings.
const KEY_RAG_STALE_PROFILES: &str = "rag_stale_profiles";

/// Reads a `meta` value (`None` — the key has never been written).
fn meta_get(conn: &Connection, key: &str) -> Result<Option<String>> {
    let value: Option<String> = conn
        .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
        .optional()?;
    Ok(value)
}

/// Writes a `meta` value, replacing any previous one.
fn meta_set(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO meta(key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

/// Removes a `meta` key (a no-op when it is absent). Deleting is how a fact is
/// unset — readers treat "no key" as the natural empty state, so a leftover
/// `"[]"`/`""` value would only be a second way to say the same thing.
fn meta_del(conn: &Connection, key: &str) -> Result<()> {
    conn.execute("DELETE FROM meta WHERE key = ?1", [key])?;
    Ok(())
}

/// The embedding generation currently in force. A free function rather than the
/// public [`Db::embed_generation`] because `self.conn` is a non-reentrant
/// [`std::sync::Mutex`]: every writer stamps its row **under the lock it already
/// holds** (same reasoning as `read_stale_profiles`).
///
/// Absent — or unparseable, the usual "garbage in `meta` degrades to the natural
/// empty state" rule — reads as generation 1. That errs in the safe direction:
/// rows stamped with a higher generation then read as foreign and get
/// re-embedded, rather than being served from a vector space nothing matches.
fn current_embed_gen(conn: &Connection) -> Result<u32> {
    Ok(meta_get(conn, KEY_EMBED_GEN)?
        .and_then(|v| v.parse().ok())
        .unwrap_or(FIRST_EMBED_GEN))
}

/// The generation a DB that has never seen a model change is at.
const FIRST_EMBED_GEN: u32 = 1;

/// The sentinel a `NULL` generation is folded to for comparison. Rows written
/// before the marker existed carry `NULL` — their true generation is unknown, so
/// they must read as **foreign**, and a plain `embed_gen = ?`/`<> ?` would
/// evaluate to `NULL` (neither true nor false) and silently skip exactly the
/// rows most in need of the work. Generations start at [`FIRST_EMBED_GEN`], so
/// this value can never collide with a real one.
const NULL_EMBED_GEN: i64 = -1;

/// The current RAG vector dimensionality (if the vector table already exists).
fn vec_dim(conn: &Connection) -> Result<Option<usize>> {
    Ok(meta_get(conn, KEY_RAG_DIM)?.map(|d| d.parse().unwrap_or(0)))
}

/// Registers the vector dimensionality for the whole DB. It is **shared** by the
/// RAG base and the chat attachment index (`meta.rag_dim`): sqlite-vec fixes the
/// dimension per table, and mixing vectors from different embedding models is
/// meaningless anyway. A mismatch is an error — switching the embedding model
/// goes through `/rag rebuild`, which resets both indexes ([`Db::reset_vectors`]).
fn ensure_dim(conn: &Connection, dim: usize) -> Result<()> {
    if dim == 0 {
        bail!("refusing to index an empty embedding");
    }
    match vec_dim(conn)? {
        Some(existing) if existing == dim => Ok(()),
        Some(existing) => bail!("embedding dim mismatch: table is {existing}, got {dim}"),
        None => meta_set(conn, KEY_RAG_DIM, &dim.to_string()),
    }
}

/// Creates the RAG virtual vector table for the needed dimensionality (once).
fn ensure_vec_table(conn: &Connection, dim: usize) -> Result<()> {
    ensure_dim(conn, dim)?;
    conn.execute(
        &format!(
            "CREATE VIRTUAL TABLE IF NOT EXISTS rag_vectors USING vec0(
                 profile_id TEXT partition key,
                 embedding float[{dim}]
             )"
        ),
        [],
    )?;
    Ok(())
}

/// Runs `f` inside a savepoint — released when it succeeds, rolled back when it
/// fails, so a write of several steps is whole or not there. A savepoint and not a
/// transaction: it also nests in one that is already open.
fn in_savepoint<T>(conn: &Connection, f: impl FnOnce() -> Result<T>) -> Result<T> {
    conn.execute_batch("SAVEPOINT step")?;
    match f() {
        Ok(value) => {
            conn.execute_batch("RELEASE step")?;
            Ok(value)
        }
        Err(err) => {
            let _ = conn.execute_batch("ROLLBACK TO step; RELEASE step");
            Err(err)
        }
    }
}

fn row_to_note(r: &rusqlite::Row) -> rusqlite::Result<Note> {
    Ok(Note {
        id: parse_uuid(r.get::<_, String>(0)?),
        profile_id: parse_uuid(r.get::<_, String>(1)?),
        content: r.get(2)?,
        tags: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or_default(),
        created_at: parse_dt(r.get::<_, String>(4)?),
        updated_at: parse_dt(r.get::<_, String>(5)?),
    })
}

/// Cosine similarity of two vectors (0 if lengths differ or a norm is zero).
fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum();
    let nb: f32 = b.iter().map(|x| x * x).sum();
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

fn parse_uuid(s: String) -> Uuid {
    Uuid::parse_str(&s).unwrap_or(Uuid::nil())
}

fn parse_dt(s: String) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

// ---------- domain submodules (god-object breakup: docs/history/refactoring-god-objects.md, stage 5) ----------

mod attachment_move;
mod attachments;
mod embed_gen;
mod followups;
mod fork;
mod graph;
mod llm_history;
mod notes;
mod rag;
mod self_model;
mod stats;
mod timeline;

pub use embed_gen::{ReembedPending, ReembedRow};
pub use fork::ForkCopy;
pub use stats::{DbStats, KeyedRow, stats_of_file, stats_of_image};
pub(in crate::shared::storage) use stats::{has_table, open_file, open_image};
pub use timeline::{DbTimeline, ProfileTimeline, timeline_of_file, timeline_of_image};

#[cfg(test)]
mod migrate_tests {
    use super::*;

    fn table_exists(conn: &Connection, name: &str) -> bool {
        super::table_exists(conn, name).unwrap()
    }

    #[test]
    fn baseline_stamps_fresh_db_to_v1() {
        let db = Db::open_in_memory().unwrap();
        let conn = db.conn.lock().unwrap();
        assert_eq!(read_user_version(&conn).unwrap(), DB_SCHEMA);
        // The schema was applied (one of the baseline tables exists).
        assert!(table_exists(&conn, "notes"));
    }

    #[test]
    fn migrate_is_idempotent() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        assert_eq!(read_user_version(&conn).unwrap(), DB_SCHEMA);
    }

    #[test]
    fn migrate_refuses_downgrade() {
        let mut conn = Connection::open_in_memory().unwrap();
        set_user_version(&conn, DB_SCHEMA + 5).unwrap();
        assert!(migrate(&mut conn).is_err());
    }

    /// The baseline is one transaction: a schema that fails partway keeps none of the
    /// tables it created before the failure, and no stamp. A view named like a table
    /// makes it fail there — `CREATE TABLE IF NOT EXISTS notes` passes over the view
    /// and the index on it is refused — after `meta` has been created.
    #[test]
    fn a_baseline_that_fails_partway_leaves_nothing_behind() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE VIEW notes AS SELECT 1 AS profile_id")
            .unwrap();
        assert!(migrate(&mut conn).is_err());
        assert!(
            !table_exists(&conn, "meta"),
            "a table created before the failure outlived it"
        );
        assert_eq!(read_user_version(&conn).unwrap(), 0);
    }

    /// A database from a newer version is refused untouched: the additive DDL that
    /// runs before the version is read goes back with the refusal.
    #[test]
    fn a_newer_database_is_refused_untouched() {
        let mut conn = Connection::open_in_memory().unwrap();
        set_user_version(&conn, DB_SCHEMA + 5).unwrap();
        assert!(migrate(&mut conn).is_err());
        assert!(
            !table_exists(&conn, "notes"),
            "the refusal wrote the schema"
        );
        assert_eq!(read_user_version(&conn).unwrap(), DB_SCHEMA + 5);
    }

    #[test]
    fn peek_user_version_zero_for_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(peek_user_version(&dir.path().join("nope.db")).unwrap(), 0);
    }

    /// The header's bytes say what `PRAGMA user_version` says — on a database
    /// the app opened, on its compacted copy, and on one stamped by hand — and
    /// a file that is not SQLite, or too short, says nothing.
    #[test]
    fn header_user_version_reads_the_pragma_from_the_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.db");
        Db::open(&src).unwrap();
        assert_eq!(header_user_version(&src), Some(DB_SCHEMA));
        let dest = dir.path().join("compact.db");
        vacuum_into(&src, &dest).unwrap();
        assert_eq!(header_user_version(&dest), Some(DB_SCHEMA));

        let stamped = dir.path().join("stamped.db");
        set_user_version(&Connection::open(&stamped).unwrap(), 0x0102_0304).unwrap();
        assert_eq!(header_user_version(&stamped), Some(0x0102_0304));
        assert_eq!(
            header_user_version(&stamped),
            Some(peek_user_version(&stamped).unwrap())
        );

        // The same answer from bytes already in hand, and none from a cut header.
        let bytes = std::fs::read(&stamped).unwrap();
        assert_eq!(user_version_in_header(&bytes), Some(0x0102_0304));
        assert_eq!(user_version_in_header(&bytes[..63]), None);

        let not_a_db = dir.path().join("x.db");
        std::fs::write(&not_a_db, b"SQLITE").unwrap();
        assert_eq!(header_user_version(&not_a_db), None);
        std::fs::write(&not_a_db, SQLITE_MAGIC).unwrap();
        assert_eq!(header_user_version(&not_a_db), None, "a cut header");
        assert_eq!(header_user_version(&dir.path().join("none.db")), None);
    }

    #[test]
    fn no_pending_step_migration_at_v1() {
        // The DB_STEPS registry is empty — there are no real migrations (besides baseline).
        assert!(!needs_step_migration(0));
        assert!(!needs_step_migration(1));
    }

    #[test]
    fn apply_db_steps_commits_and_rolls_back_transactionally() {
        fn good(c: &Connection) -> Result<()> {
            c.execute_batch("CREATE TABLE t_ok(x)")?;
            Ok(())
        }
        fn bad(c: &Connection) -> Result<()> {
            c.execute_batch("CREATE TABLE t_bad(x)")?;
            bail!("deliberate step failure");
        }

        let mut conn = Connection::open_in_memory().unwrap();
        set_user_version(&conn, 1).unwrap();

        // A successful step: the table is created, version = 2.
        apply_db_steps(
            &mut conn,
            &[DbStep {
                to: 2,
                summary: "ok",
                apply: good,
            }],
            1,
        )
        .unwrap();
        assert_eq!(read_user_version(&conn).unwrap(), 2);
        assert!(table_exists(&conn, "t_ok"));

        // A failing step: a full rollback — no table, the version is unchanged.
        let res = apply_db_steps(
            &mut conn,
            &[DbStep {
                to: 3,
                summary: "bad",
                apply: bad,
            }],
            2,
        );
        assert!(res.is_err());
        assert_eq!(read_user_version(&conn).unwrap(), 2);
        assert!(!table_exists(&conn, "t_bad"));
    }
}

#[cfg(test)]
mod compact_tests {
    use super::*;
    use crate::entities::rag::RagDocument;

    /// A database with real content **and** free pages: rows are inserted and
    /// some of them deleted, which is what leaves pages behind for compaction
    /// to reclaim. Returns the profile whose two surviving chunks must still be
    /// searchable afterwards.
    ///
    /// The two phases are batched (see [`Db::batch`]) but kept as **separate**
    /// transactions: the file has to grow to hold every row and only then have
    /// pages freed, which is what leaves a freelist behind.
    fn fragmented_db(path: &std::path::Path) -> Uuid {
        let profile = Uuid::new_v4();
        let db = Db::open(path).unwrap();
        db.batch(|| {
            for i in 0..200 {
                let text = format!("scratch {i} {}", "x".repeat(500));
                db.rag_insert(&RagDocument::new(profile, "scratch", text, vec![0.0, 1.0]))
                    .unwrap();
            }
            db.rag_insert(&RagDocument::new(
                profile,
                "keep",
                "the kept chunk",
                vec![1.0, 0.0],
            ))
            .unwrap();
            db.rag_insert(&RagDocument::new(
                profile,
                "keep",
                "another kept",
                vec![0.9, 0.1],
            ))
            .unwrap();
        });
        db.batch(|| db.rag_delete_by_source(profile, "scratch").unwrap());
        profile
    }

    /// The header's free-page count is what `PRAGMA freelist_count` says: some
    /// on a database that deleted rows, none on its `VACUUM INTO` copy — what a
    /// backup packs — and nothing at all from a file that is not SQLite.
    #[test]
    fn header_freelist_count_reads_the_pragma_from_the_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.db");
        fragmented_db(&src);
        let free = header_freelist_count(&src).unwrap();
        assert!(free > 0);
        assert_eq!(i64::from(free), freelist(&src));
        let dest = dir.path().join("compact.db");
        vacuum_into(&src, &dest).unwrap();
        assert_eq!(header_freelist_count(&dest), Some(0));
        let not_a_db = dir.path().join("x.db");
        std::fs::write(&not_a_db, b"SQLITE").unwrap();
        assert_eq!(header_freelist_count(&not_a_db), None);
    }

    /// The copy in memory is, byte for byte, the file `vacuum_into` writes —
    /// the vector index joined, the free pages gone, the schema stamp kept — and
    /// a file that is not a database is refused before SQLite opens it.
    #[test]
    fn vacuum_into_memory_makes_the_file_vacuum_into_writes() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.db");
        fragmented_db(&src);
        let on_disk = dir.path().join("compact.db");
        vacuum_into(&src, &on_disk).unwrap();
        let mut copy = vacuum_into_memory(&src).unwrap();
        let bytes = copy.bytes().unwrap();
        assert_eq!(&bytes[..], &std::fs::read(&on_disk).unwrap()[..]);
        drop(bytes);
        // Two copies at once are two databases, not one.
        let mut second = vacuum_into_memory(&src).unwrap();
        assert_eq!(second.bytes().unwrap().len(), copy.bytes().unwrap().len());

        let not_a_db = dir.path().join("x.db");
        std::fs::write(&not_a_db, b"SQLITE").unwrap();
        assert!(vacuum_into_memory(&not_a_db).is_err());
        assert_eq!(
            std::fs::read(&not_a_db).unwrap(),
            b"SQLITE",
            "left as it was"
        );
    }

    fn freelist(path: &std::path::Path) -> i64 {
        let conn = Connection::open(path).unwrap();
        conn.pragma_query_value(None, "freelist_count", |r| r.get(0))
            .unwrap()
    }

    fn len(path: &std::path::Path) -> u64 {
        std::fs::metadata(path).unwrap().len()
    }

    #[test]
    fn vacuum_into_preserves_the_vector_index() {
        // The load-bearing property: `rag_vectors` is a `vec0` virtual table
        // joined to `rag_documents` by rowid. If VACUUM renumbered either side,
        // search would silently return the wrong text (or nothing) — a failure
        // no size assertion would notice.
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.db");
        let profile = fragmented_db(&src);
        let dest = dir.path().join("compact.db");

        vacuum_into(&src, &dest).unwrap();

        assert!(freelist(&src) > 0, "the source keeps its free pages");
        assert_eq!(freelist(&dest), 0, "the copy has none");
        assert!(len(&dest) < len(&src), "and is therefore smaller");

        let copy = Db::open(&dest).unwrap();
        let hits = copy.rag_search(profile, &[1.0, 0.0], 5).unwrap();
        assert_eq!(hits.len(), 2, "both surviving chunks are still indexed");
        assert_eq!(hits[0].chunk_text, "the kept chunk");
        assert_eq!(hits[0].source, "keep");
        assert_eq!(hits[1].chunk_text, "another kept");
    }

    #[test]
    fn vacuum_into_preserves_the_schema_version() {
        // A compacted copy must still be readable by the same app: a lost
        // `user_version` would read as 0 and re-stamp the baseline.
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.db");
        Db::open(&src).unwrap();
        let dest = dir.path().join("compact.db");
        vacuum_into(&src, &dest).unwrap();
        assert_eq!(peek_user_version(&dest).unwrap(), DB_SCHEMA);
    }

    #[test]
    fn vacuum_into_overwrites_a_stale_destination() {
        // `VACUUM INTO` itself refuses an existing file; a leftover scratch file
        // from a crashed run must not break the next backup.
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.db");
        Db::open(&src).unwrap();
        let dest = dir.path().join("compact.db");
        std::fs::write(&dest, b"leftovers").unwrap();
        vacuum_into(&src, &dest).unwrap();
        assert_eq!(peek_user_version(&dest).unwrap(), DB_SCHEMA);
    }

    #[test]
    fn vacuum_reclaims_free_pages_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.db");
        let profile = fragmented_db(&path);
        let before = len(&path);
        assert!(freelist(&path) > 0);

        vacuum(&path).unwrap();

        assert_eq!(freelist(&path), 0);
        assert!(len(&path) < before);
        let db = Db::open(&path).unwrap();
        assert_eq!(db.rag_search(profile, &[1.0, 0.0], 5).unwrap().len(), 2);
    }

    #[test]
    fn vacuum_into_does_not_touch_the_source_directory() {
        // Measured, not assumed: SQLite deletes a stale `data.db-wal` next to a
        // file it reads as zero-page, and a read-write open tidies the directory
        // in general. Backup calls this on live user data, so "the source is
        // only read" is a correctness requirement — this test fails if either
        // guard is relaxed.
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.db");
        fragmented_db(&real);
        let valid = std::fs::read(&real).unwrap();

        for (label, content) in [
            ("placeholder", b"SQLITE".to_vec()),
            ("empty", Vec::new()),
            ("a real database", valid),
        ] {
            let case = tempfile::tempdir().unwrap();
            let src = case.path().join("data.db");
            let wal = case.path().join("data.db-wal");
            std::fs::write(&src, &content).unwrap();
            std::fs::write(&wal, b"stale wal").unwrap();

            let _ = vacuum_into(&src, &case.path().join("out.db"));

            assert!(src.is_file(), "{label}: the source must survive");
            assert!(wal.is_file(), "{label}: and so must its sidecar");
            assert_eq!(std::fs::read(&wal).unwrap(), b"stale wal", "{label}");
            assert_eq!(std::fs::read(&src).unwrap(), content, "{label}");
        }
    }

    #[test]
    fn compacting_a_non_database_fails() {
        // This is what the backup fallback rests on: a file that isn't SQLite
        // (or is corrupt) must report an error rather than produce a bogus copy.
        let dir = tempfile::tempdir().unwrap();
        let junk = dir.path().join("data.db");
        std::fs::write(&junk, b"definitely not a database").unwrap();
        assert!(vacuum_into(&junk, &dir.path().join("out.db")).is_err());
        assert!(vacuum(&junk).is_err());
    }
}
