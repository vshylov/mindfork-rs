//! The disposable search cache (`cache.db`) — a full-text index over chat
//! message text. See [docs/research/chat-content-search.md](../../../../docs/research/chat-content-search.md),
//! §2 (why a second database) and §7a (this schema).
//!
//! **This is derived data, and that changes the rules.** `data.db` holds notes,
//! the self-model and RAG — irreplaceable user content, hence the
//! schema-versioning machinery of ADR 0006 (steps in transactions, downgrade
//! guards, pre-migration backups). A search index needs **none of it**: a
//! version mismatch, an unreadable file or a corrupt schema is answered by
//! *deleting the file and starting empty* (~350 ms to rebuild on the real
//! corpus), never by a migration step and never by failing. So [`CacheDb::open`]
//! self-heals instead of bailing — a disposable index must not be able to block
//! startup. `features/backup.rs` uses an allowlist, so this file is excluded
//! from archives with no code change, and a restore correctly lands without an
//! index and rebuilds it.
//!
//! **Two shape decisions from the probe (§7a):**
//!
//! - *External-content FTS5*, not a standalone FTS table. A standalone table can
//!   only carry `chat_id` as `UNINDEXED`, so "re-index this one chat" means a
//!   full scan to find its old rows; an external-content table keeps the metadata
//!   in a real table with a real index. The price is triggers on write, which is
//!   the right trade — deletes happen on every incremental re-index, while a full
//!   rebuild is rare and runs in the background.
//! - *Diff at message level*, not chat level. A chat is saved every ~800 ms while
//!   a reply streams; re-indexing a large chat wholesale would cost ~385 ms per
//!   save. Since history is append-only apart from truncation, a diff over
//!   `(message_id, text_hash)` reduces a streaming save to **one** row deleted and
//!   re-inserted. See [`CacheDb::index_chat`].
//!
//! **The parked tails have tables of their own** (`parked`, `parked_fts` —
//! docs/research/chat-branches.md §10.3). A chat's branches — what a fork, a
//! regeneration or a take-back set aside — are searched only by the person,
//! and only when they switched that on; every tool reads the lines. Kept in
//! `messages` behind a column, a parked row would be one forgotten `WHERE`
//! away from an assistant's search. In a table no existing query names, that
//! boundary is the schema's. The two tables have one shape, so one diff
//! ([`CacheDb::index_chat`]) writes both.
//!
//! **FSD.** Query escaping (research §4) is pure logic and lives in `features`,
//! which `shared` may not depend on. So [`CacheDb::search_chats`] takes an
//! **already-escaped** FTS5 query, and `app` — which may use both — calls
//! `features::chat_search::to_fts_query` and passes the result down.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

/// Schema version of the disposable cache database (`PRAGMA user_version`). A
/// mismatch in either direction is answered by wiping the file — unlike
/// `data.db` there is nothing here worth migrating, so this constant is bumped
/// freely whenever the schema changes.
pub const CACHE_SCHEMA: u32 = 3;

/// One message as it goes into the index. `role`/`ts` were stored for stage 2's
/// message-level screen, which shows them; `role` also decides whether a row
/// is what a tool returned, which the person's search leaves out unless asked
/// ([`ToolResults`]).
#[derive(Debug, Clone, PartialEq)]
pub struct IndexedMessage {
    /// The message's own id (stable across saves — the diff key).
    pub id: Uuid,
    /// The sub-agent transcript this message belongs to, or `None` for the
    /// chat's own messages (spec §9.3.2). A transcript lives inside its
    /// parent's file, so it is indexed *under the parent's `chat_id`* — the
    /// per-file bookkeeping, the guarded re-index and `forget_chat` never see
    /// it — and this is what tells the two levels apart at query time.
    pub sub_id: Option<Uuid>,
    /// `user` / `assistant` / ….
    pub role: String,
    /// Timestamp, RFC 3339 (stored as text — the index never sorts by it).
    pub ts: String,
    /// The indexed text. Stage 1 indexes `message.text` only (fork F3).
    pub text: String,
    /// The message is in a parked tail of the chat, not on its line: it goes
    /// to the parked tables, which only the person's search reads (module
    /// doc). Never set together with `sub_id` — a transcript whose exchange
    /// is parked is out of the index, as it is out of the chat list.
    pub parked: bool,
}

/// One matching message, as [`CacheDb::search_messages`] returns it: everything
/// the message-level search screen shows, straight out of the index (the chats
/// themselves are not read — that is the point of the cache).
#[derive(Debug, Clone, PartialEq)]
pub struct MessageHit {
    /// The chat whose **file** holds the message — a transcript's parent.
    pub chat_id: Uuid,
    /// The sub-agent transcript the message belongs to; `None` — the chat's
    /// own message. [`Self::scope_id`] folds the two into one id.
    pub sub_id: Option<Uuid>,
    pub message_id: Uuid,
    pub role: String,
    /// Timestamp, RFC 3339 — as stored (see [`IndexedMessage::ts`]).
    pub ts: String,
    /// The message's full text; the snippet is built from it in `features`.
    pub text: String,
}

impl MessageHit {
    /// The id of the conversation the hit is shown under: the transcript's
    /// when it has one, otherwise the chat's. A transcript's id stands for
    /// itself everywhere the UI and the tools address conversations
    /// (spec §11.2.1), so this is the grouping key on every consumer.
    pub fn scope_id(&self) -> Uuid {
        self.sub_id.unwrap_or(self.chat_id)
    }
}

/// Which level of a chat file a single-conversation query reads
/// (spec §11.2.1): the chat's own messages, or one sub-agent transcript's.
/// A transcript's messages are never part of its parent's scope — "the first
/// match in this chat" on a parent row lands on the parent's own text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexScope {
    /// A chat of the list: `chat_id = ? AND sub_id IS NULL`.
    Chat(Uuid),
    /// A sub-agent transcript: `sub_id = ?` (transcript ids are unique on
    /// their own, so the parent's id is not needed).
    Transcript(Uuid),
}

/// The role the index stores for what a tool returned — one spelling for the
/// writer (`app`'s `role_str`) and for [`ToolResults::Exclude`].
pub const TOOL_ROLE: &str = "tool";

/// Whether a query reads the messages that hold what a tool returned (role
/// [`TOOL_ROLE`]: a note the assistant read, a page it fetched).
///
/// The index holds them whatever the person's setting says
/// (`interface.search_tool_results`, spec §11.2.1), so the switch acts at
/// once, both ways, with nothing to rebuild — the rule the parked tables
/// follow. The assistant's searches always include them: a long conversation
/// is mostly tool output, and `history_search` exists to reach it (spec §9.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolResults {
    Include,
    /// The person's search by default: a note the assistant reads in every
    /// chat would otherwise bring up every chat for any of its words.
    Exclude,
}

impl ToolResults {
    /// The condition this adds to a query over the rows aliased `alias`:
    /// appended after a `WHERE`, so it starts with `AND`; empty when nothing
    /// is left out. `TOOL_ROLE` is a constant — nothing user-typed is spliced.
    fn clause(self, alias: &str) -> String {
        match self {
            Self::Include => String::new(),
            Self::Exclude => format!(" AND {alias}.role <> '{TOOL_ROLE}'"),
        }
    }
}

/// SQLite full-text index over chat content. Disposable — see the module doc.
pub struct CacheDb {
    conn: Mutex<Connection>,
}

impl CacheDb {
    /// Opens the cache at `path`, creating it if absent.
    ///
    /// Never fails because of the cache's *contents*: an unreadable file, a
    /// corrupt schema or a `user_version` that is not [`CACHE_SCHEMA`] (in
    /// either direction) is answered by deleting the file and starting empty,
    /// logged at `info`. Only an I/O failure that also prevents creating a fresh
    /// database is reported as an error.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        match Self::try_open(path) {
            Ok(db) => Ok(db),
            Err(err) => {
                tracing::info!(
                    path = %path.display(),
                    error = %format!("{err:#}"),
                    "cache.db is unusable — deleting it and starting empty (derived data, rebuilt in the background)"
                );
                remove_db_files(path);
                Self::try_open(path).with_context(|| format!("recreating {}", path.display()))
            }
        }
    }

    /// Opens an in-memory cache (for tests).
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self> {
        Self::from_conn(Connection::open_in_memory()?)
    }

    fn try_open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        Self::from_conn(conn)
    }

    fn from_conn(conn: Connection) -> Result<Self> {
        migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Bookkeeping for the startup reconciliation (research §3): `chat_id →
    /// (mtime_ms, size)` of the chat file as it was when indexed. A chat whose
    /// file differs — or is absent from this map — needs re-indexing.
    pub fn indexed_state(&self) -> Result<HashMap<Uuid, (i64, u64)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT chat_id, mtime_ms, size FROM indexed_chats")?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    parse_uuid(r.get::<_, String>(0)?),
                    (r.get::<_, i64>(1)?, r.get::<_, i64>(2)? as u64),
                ))
            })?
            .collect::<rusqlite::Result<HashMap<_, _>>>()?;
        Ok(rows)
    }

    /// Brings one chat's index in line with `messages`, and records the file
    /// state it was built from. `messages` is all of the file that is indexed:
    /// the line's messages and its transcripts', and the parked tails'
    /// ([`IndexedMessage::parked`]), which are written to tables of their own
    /// by the same diff.
    ///
    /// Diffs at **message level** on `(message_id, text_hash)`: a row whose text
    /// is unchanged is left untouched, so a streaming save that appends to the
    /// last message rewrites exactly one row instead of the whole chat. A
    /// changed message is deleted and re-inserted rather than updated — that
    /// keeps the FTS index in step through the `AFTER DELETE`/`AFTER INSERT`
    /// triggers alone (see [`baseline_ddl`]).
    ///
    /// `role`/`ts` are not part of the diff key: they are fixed when a message
    /// is created, so text is the only field that can change under a stable id.
    ///
    /// One transaction, so the index is never observed half-updated — and the
    /// reconciliation can write chat by chat while search stays usable.
    pub fn index_chat(
        &self,
        chat_id: Uuid,
        mtime_ms: i64,
        size: u64,
        messages: &[IndexedMessage],
    ) -> Result<()> {
        self.index_chat_guarded(chat_id, None, mtime_ms, size, messages)
            .map(|_| ())
    }

    /// [`index_chat`](Self::index_chat), but only if the chat's recorded file
    /// state is still `expected` — i.e. **nobody has indexed it since the caller
    /// looked**. Returns whether the write happened.
    ///
    /// This exists because the index has two writers with very different
    /// freshness: the post-save hook, which always holds the current chat, and
    /// the startup reconciliation, which reads a chat and may only get round to
    /// writing it hundreds of milliseconds later. Without the guard the
    /// reconciliation's older snapshot can land *after* a live save and wipe it
    /// — a chat silently missing from search until the next launch, and exactly
    /// the common case of "launch the app and immediately keep typing".
    ///
    /// The comparison is against the bookkeeping row, which is the index's own
    /// record of what it holds — an exact token, unlike mtime, which two writes
    /// in the same millisecond would tie on.
    pub fn index_chat_if_unchanged(
        &self,
        chat_id: Uuid,
        expected: Option<(i64, u64)>,
        mtime_ms: i64,
        size: u64,
        messages: &[IndexedMessage],
    ) -> Result<bool> {
        self.index_chat_guarded(chat_id, Some(expected), mtime_ms, size, messages)
    }

    /// The shared body. `guard: None` writes unconditionally; `Some(expected)`
    /// writes only when the recorded state still matches — checked **inside the
    /// transaction**, so the check and the write cannot be separated.
    fn index_chat_guarded(
        &self,
        chat_id: Uuid,
        guard: Option<Option<(i64, u64)>>,
        mtime_ms: i64,
        size: u64,
        messages: &[IndexedMessage],
    ) -> Result<bool> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        let chat = chat_id.to_string();

        if let Some(expected) = guard {
            let current: Option<(i64, u64)> = tx
                .query_row(
                    "SELECT mtime_ms, size FROM indexed_chats WHERE chat_id = ?1",
                    params![chat],
                    |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)? as u64)),
                )
                .optional()?;
            if current != expected {
                return Ok(false);
            }
        }

        // The line and the parked tails, each against its own table. A message
        // a switch or a regeneration moved between them leaves one and enters
        // the other here, in this one transaction.
        diff_rows(&tx, LINE, &chat, messages.iter().filter(|m| !m.parked))?;
        diff_rows(&tx, PARKED, &chat, messages.iter().filter(|m| m.parked))?;

        tx.execute(
            "INSERT INTO indexed_chats(chat_id, mtime_ms, size) VALUES (?1, ?2, ?3)
             ON CONFLICT(chat_id) DO UPDATE SET mtime_ms = excluded.mtime_ms, size = excluded.size",
            params![chat, mtime_ms, size as i64],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Drops a chat from the index entirely — its file is gone, or the chat was
    /// hidden. Also forgets the reconciliation bookkeeping, so it is re-indexed
    /// from scratch should the file come back.
    pub fn forget_chat(&self, chat_id: Uuid) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        let chat = chat_id.to_string();
        tx.execute("DELETE FROM messages WHERE chat_id = ?1", params![chat])?;
        tx.execute("DELETE FROM parked WHERE chat_id = ?1", params![chat])?;
        tx.execute(
            "DELETE FROM indexed_chats WHERE chat_id = ?1",
            params![chat],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Conversations having at least one message matching an
    /// **already-escaped** FTS5 query (built by
    /// `features::chat_search::to_fts_query` — see the module doc on FSD).
    /// Order is unspecified: stage 1 *filters* the chat list and the user's
    /// existing sort orders it, because trigram's `bm25` is weak (research §5).
    ///
    /// A "conversation" here is a chat **or a sub-agent transcript**: the id
    /// set is `COALESCE(sub_id, chat_id)`, so a transcript's id stands for
    /// itself and a parent whose only matches are inside a transcript is *not*
    /// in the set — the list's membership rule then shows the transcript under
    /// a dimmed parent (spec §11.2.1, docs/research/subagent-chats.md §3.9).
    ///
    /// A malformed query surfaces as an `Err` (FTS5 reports a syntax error)
    /// rather than a panic; the caller is expected to have escaped it, and to
    /// have dropped tokens shorter than trigram's 3-character floor.
    ///
    /// `tools` — whether a match in what a tool returned counts ([`ToolResults`]).
    pub fn search_chats(&self, fts_query: &str, tools: ToolResults) -> Result<Vec<Uuid>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT DISTINCT COALESCE(m.sub_id, m.chat_id)
             FROM messages_fts f
             JOIN messages m ON m.id = f.rowid
             WHERE messages_fts MATCH ?1{}",
            tools.clause("m")
        ))?;
        // FTS5 reports a syntax error when the cursor is filtered, which is
        // either of these two calls depending on the fault — so the context goes
        // around both.
        let ids = (|| -> rusqlite::Result<Vec<Uuid>> {
            stmt.query_map(params![fts_query], |r| {
                Ok(parse_uuid(r.get::<_, String>(0)?))
            })?
            .collect()
        })()
        .with_context(|| format!("full-text query {fts_query:?}"))?;
        Ok(ids)
    }

    /// Individual messages matching an **already-escaped** FTS5 query, at most
    /// `limit` of them (see the module doc on FSD, and [`Self::search_chats`]).
    ///
    /// Ordered by chat, then by insertion, so the caller can group in a single
    /// pass. Within a chat that order is only *approximately* chat order — a
    /// message whose text changed is deleted and re-inserted, taking a fresh
    /// rowid — so the orchestrator, which owns the chats, re-orders the hits
    /// against the real message list.
    ///
    /// When the query matches more than `limit` messages the cut falls by chat
    /// id, which is arbitrary with respect to the order the screen shows. That
    /// is why [`Self::count_matching_messages`] exists: the screen says
    /// "showing N of M" rather than silently truncating. On the measured corpus
    /// the worst case is 163 hits against a cap of 200, so this is a safety
    /// valve rather than an everyday path (docs/history/chat-search-stage2.md §2).
    pub fn search_messages(
        &self,
        fts_query: &str,
        limit: usize,
        tools: ToolResults,
    ) -> Result<Vec<MessageHit>> {
        self.search_messages_where(fts_query, None, limit, tools)
    }

    /// The one body under [`Self::search_messages`] and
    /// [`Self::search_messages_in`]: a single SQL text and row mapping, so the
    /// scoped twin cannot drift from the original — the rule the FTS escaper
    /// already lives by. `scope: None` searches every chat; `Some(ids)` are
    /// conversation ids in the [`Self::search_chats`] sense — a chat's or a
    /// transcript's, matched through [`SCOPE_ID`].
    fn search_messages_where(
        &self,
        fts_query: &str,
        scope: Option<&[Uuid]>,
        limit: usize,
        tools: ToolResults,
    ) -> Result<Vec<MessageHit>> {
        let scope_clause = match scope {
            Some(ids) => format!(" AND {SCOPE_ID} IN ({})", vec!["?"; ids.len()].join(", ")),
            None => String::new(),
        } + &tools.clause("m");
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT m.chat_id, m.sub_id, m.message_id, m.role, m.ts, m.text
             FROM messages_fts f
             JOIN messages m ON m.id = f.rowid
             WHERE messages_fts MATCH ?{scope_clause}
             ORDER BY m.chat_id, m.sub_id, m.id
             LIMIT ?"
        ))?;
        let params = scoped_params(fts_query, scope.unwrap_or_default(), Some(limit));
        let hits = (|| -> rusqlite::Result<Vec<MessageHit>> {
            stmt.query_map(rusqlite::params_from_iter(params.iter()), |r| {
                Ok(MessageHit {
                    chat_id: parse_uuid(r.get::<_, String>(0)?),
                    sub_id: r.get::<_, Option<String>>(1)?.map(parse_uuid),
                    message_id: parse_uuid(r.get::<_, String>(2)?),
                    role: r.get(3)?,
                    ts: r.get(4)?,
                    text: r.get(5)?,
                })
            })?
            .collect()
        })()
        .with_context(|| format!("full-text message query {fts_query:?}"))?;
        Ok(hits)
    }

    /// How many messages the query matches in total — the honest denominator of
    /// "showing N of M" when [`Self::search_messages`] hit its cap. With every
    /// role counted it counts in the index alone (no join, no text read); a
    /// role left out lives in `messages`, so then the join is paid.
    pub fn count_matching_messages(&self, fts_query: &str, tools: ToolResults) -> Result<usize> {
        let sql = match tools {
            ToolResults::Include => {
                "SELECT count(*) FROM messages_fts WHERE messages_fts MATCH ?1".to_string()
            }
            ToolResults::Exclude => format!(
                "SELECT count(*)
                 FROM messages_fts f
                 JOIN messages m ON m.id = f.rowid
                 WHERE messages_fts MATCH ?1{}",
                tools.clause("m")
            ),
        };
        let conn = self.conn.lock().unwrap();
        let n: i64 = conn
            .query_row(&sql, params![fts_query], |r| r.get(0))
            .with_context(|| format!("full-text message count {fts_query:?}"))?;
        Ok(n as usize)
    }

    /// The ids of one conversation's matching messages — unlimited, because a
    /// single conversation is bounded. Used by "open this chat at its first
    /// match" (`Enter` in the chat list's content mode): the caller picks the
    /// earliest by real chat order, which only it can know. The scope is one
    /// level of one file (see [`IndexScope`]): a parent's own messages, or
    /// one transcript's.
    pub fn matching_messages_in_chat(
        &self,
        fts_query: &str,
        scope: IndexScope,
        tools: ToolResults,
    ) -> Result<Vec<Uuid>> {
        let (clause, id) = match scope {
            IndexScope::Chat(id) => ("m.chat_id = ?2 AND m.sub_id IS NULL", id),
            IndexScope::Transcript(id) => ("m.sub_id = ?2", id),
        };
        let roles = tools.clause("m");
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT m.message_id
             FROM messages_fts f
             JOIN messages m ON m.id = f.rowid
             WHERE messages_fts MATCH ?1 AND {clause}{roles}"
        ))?;
        let ids = (|| -> rusqlite::Result<Vec<Uuid>> {
            stmt.query_map(params![fts_query, id.to_string()], |r| {
                Ok(parse_uuid(r.get::<_, String>(0)?))
            })?
            .collect()
        })()
        .with_context(|| format!("full-text query {fts_query:?} in one chat"))?;
        Ok(ids)
    }

    /// Individual matching messages **within the given conversations** — the
    /// scoped face of [`Self::search_messages`], for the cross-chat tools
    /// (spec §9.11). The index spans every chat of every profile, so a caller
    /// that filtered a *global* `LIMIT`-ed result afterwards could have its own
    /// hits starved by another profile's; scoping inside the query keeps the
    /// cap honest. An id may name a chat or a sub-agent transcript; a chat's
    /// id covers its own messages only (the transcripts are listed by their
    /// own ids — the [`Self::search_chats`] rule).
    ///
    /// `chat_ids` becomes one placeholder each (SQLite's ceiling is 32766 —
    /// thousands of chats fit; the caller passes one profile's list). Empty
    /// `chat_ids` returns no rows without touching SQL (`IN ()` is a syntax
    /// error). Ordering and the escaped-query contract are those of
    /// [`Self::search_messages`].
    pub fn search_messages_in(
        &self,
        fts_query: &str,
        chat_ids: &[Uuid],
        limit: usize,
    ) -> Result<Vec<MessageHit>> {
        if chat_ids.is_empty() {
            return Ok(Vec::new());
        }
        // The assistant's search: what a tool returned is part of what it
        // looks for ([`ToolResults`]).
        self.search_messages_where(fts_query, Some(chat_ids), limit, ToolResults::Include)
    }

    /// How many messages the query matches **within the given chats** — the
    /// honest denominator when [`Self::search_messages_in`] hit its cap. Unlike
    /// [`Self::count_matching_messages`] it needs the join: the scope lives in
    /// `messages`, not in the FTS shadow.
    pub fn count_matching_messages_in(&self, fts_query: &str, chat_ids: &[Uuid]) -> Result<usize> {
        if chat_ids.is_empty() {
            return Ok(0);
        }
        let conn = self.conn.lock().unwrap();
        let placeholders = vec!["?"; chat_ids.len()].join(", ");
        let params = scoped_params(fts_query, chat_ids, None);
        let n: i64 = conn
            .query_row(
                &format!(
                    "SELECT count(*)
                     FROM messages_fts f
                     JOIN messages m ON m.id = f.rowid
                     WHERE messages_fts MATCH ? AND {SCOPE_ID} IN ({placeholders})"
                ),
                rusqlite::params_from_iter(params.iter()),
                |r| r.get(0),
            )
            .with_context(|| format!("scoped full-text message count {fts_query:?}"))?;
        Ok(n as usize)
    }

    /// Messages **within the given chats** whose text contains any of `needles`
    /// (case-sensitive `instr`) and passes `keep` — a linear scan rather than an
    /// index query, for the words the trigram tokenizer cannot hold (shorter than
    /// three characters, spec §9.11). The caller passes every casing it wants
    /// found as a needle, and decides in `keep` what really counts as a match
    /// (a whole word); this layer only narrows the rows. Returns the first
    /// `limit` kept hits in [`Self::search_messages`]'s order and how many were
    /// kept in all — one pass, so the honest total costs nothing extra. A text
    /// that fails `keep` is dropped as it is read, so a common needle never holds
    /// the scope's whole text in memory at once.
    ///
    /// Empty `needles` or `chat_ids` return nothing without touching SQL.
    pub fn scan_messages_in(
        &self,
        needles: &[String],
        chat_ids: &[Uuid],
        limit: usize,
        keep: impl Fn(&str) -> bool,
    ) -> Result<(Vec<MessageHit>, usize)> {
        if needles.is_empty() || chat_ids.is_empty() {
            return Ok((Vec::new(), 0));
        }
        let any_needle = vec!["instr(m.text, ?) > 0"; needles.len()].join(" OR ");
        let scope = vec!["?"; chat_ids.len()].join(", ");
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT m.chat_id, m.sub_id, m.message_id, m.role, m.ts, m.text
             FROM messages m
             WHERE {SCOPE_ID} IN ({scope}) AND ({any_needle})
             ORDER BY m.chat_id, m.sub_id, m.id"
        ))?;
        let params: Vec<rusqlite::types::Value> = chat_ids
            .iter()
            .map(|id| id.to_string().into())
            .chain(needles.iter().map(|n| n.clone().into()))
            .collect();
        let mut rows = stmt
            .query(rusqlite::params_from_iter(params.iter()))
            .context("scanning messages for a short word")?;
        let mut hits = Vec::new();
        let mut total = 0usize;
        while let Some(r) = rows.next().context("scanning messages for a short word")? {
            let text: String = r.get(5)?;
            if !keep(&text) {
                continue;
            }
            total += 1;
            if hits.len() < limit {
                hits.push(MessageHit {
                    chat_id: parse_uuid(r.get::<_, String>(0)?),
                    sub_id: r.get::<_, Option<String>>(1)?.map(parse_uuid),
                    message_id: parse_uuid(r.get::<_, String>(2)?),
                    role: r.get(3)?,
                    ts: r.get(4)?,
                    text,
                });
            }
        }
        Ok((hits, total))
    }

    /// The chats that have a **parked** message matching an already-escaped
    /// FTS5 query — the parked half of [`Self::search_chats`], for the
    /// person's search with *Search in parked branches* on (research §10.3).
    /// A chat's own id: a parked tail is no conversation of its own.
    pub fn search_parked_chats(&self, fts_query: &str, tools: ToolResults) -> Result<Vec<Uuid>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT DISTINCT p.chat_id
             FROM parked_fts f
             JOIN parked p ON p.id = f.rowid
             WHERE parked_fts MATCH ?1{}",
            tools.clause("p")
        ))?;
        let ids = (|| -> rusqlite::Result<Vec<Uuid>> {
            stmt.query_map(params![fts_query], |r| {
                Ok(parse_uuid(r.get::<_, String>(0)?))
            })?
            .collect()
        })()
        .with_context(|| format!("full-text query {fts_query:?} over parked messages"))?;
        Ok(ids)
    }

    /// The parked messages matching an already-escaped FTS5 query, at most
    /// `limit` — the parked half of [`Self::search_messages`], ordered the
    /// same way. Which tail of its chat a hit is in is not stored: the caller
    /// resolves it from the chat, as it resolves a hit's position on a line.
    pub fn search_parked(
        &self,
        fts_query: &str,
        limit: usize,
        tools: ToolResults,
    ) -> Result<Vec<MessageHit>> {
        self.parked_where(fts_query, None, limit, tools)
    }

    /// One chat's parked messages matching the query — unlimited, since one
    /// chat is bounded: what "open this chat at its first match" falls back
    /// to when the line holds none ([`Self::matching_messages_in_chat`]).
    pub fn parked_matches_in_chat(
        &self,
        fts_query: &str,
        chat_id: Uuid,
        tools: ToolResults,
    ) -> Result<Vec<Uuid>> {
        Ok(self
            .parked_where(fts_query, Some(chat_id), usize::MAX, tools)?
            .into_iter()
            .map(|hit| hit.message_id)
            .collect())
    }

    /// The one body under the two parked searches.
    fn parked_where(
        &self,
        fts_query: &str,
        chat_id: Option<Uuid>,
        limit: usize,
        tools: ToolResults,
    ) -> Result<Vec<MessageHit>> {
        let scope = if chat_id.is_some() {
            " AND p.chat_id = ?2"
        } else {
            ""
        }
        .to_string()
            + &tools.clause("p");
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(&format!(
            "SELECT p.chat_id, p.message_id, p.role, p.ts, p.text
             FROM parked_fts f
             JOIN parked p ON p.id = f.rowid
             WHERE parked_fts MATCH ?1{scope}
             ORDER BY p.chat_id, p.id
             LIMIT {}",
            // SQLite's own "no limit"; a `usize::MAX` does not fit its integer.
            i64::try_from(limit).unwrap_or(-1)
        ))?;
        let mut values: Vec<rusqlite::types::Value> = vec![fts_query.to_string().into()];
        values.extend(chat_id.map(|id| id.to_string().into()));
        let hits = (|| -> rusqlite::Result<Vec<MessageHit>> {
            stmt.query_map(rusqlite::params_from_iter(values.iter()), |r| {
                Ok(MessageHit {
                    chat_id: parse_uuid(r.get::<_, String>(0)?),
                    sub_id: None,
                    message_id: parse_uuid(r.get::<_, String>(1)?),
                    role: r.get(2)?,
                    ts: r.get(3)?,
                    text: r.get(4)?,
                })
            })?
            .collect()
        })()
        .with_context(|| format!("full-text message query {fts_query:?} over parked messages"))?;
        Ok(hits)
    }

    /// How many parked messages the query matches in all — the parked half of
    /// [`Self::count_matching_messages`], under the same rule for the join.
    pub fn count_parked(&self, fts_query: &str, tools: ToolResults) -> Result<usize> {
        let sql = match tools {
            ToolResults::Include => {
                "SELECT count(*) FROM parked_fts WHERE parked_fts MATCH ?1".to_string()
            }
            ToolResults::Exclude => format!(
                "SELECT count(*)
                 FROM parked_fts f
                 JOIN parked p ON p.id = f.rowid
                 WHERE parked_fts MATCH ?1{}",
                tools.clause("p")
            ),
        };
        let conn = self.conn.lock().unwrap();
        let n: i64 = conn
            .query_row(&sql, params![fts_query], |r| r.get(0))
            .with_context(|| format!("full-text message count {fts_query:?} over parked"))?;
        Ok(n as usize)
    }

    /// Number of indexed messages. Test-only for now — nothing in the app reads
    /// it, and gating it (rather than allowing dead code) keeps the module
    /// honest about what is actually wired. Lift the gate if a diagnostic ever
    /// wants it; the precedent is `SaveQueue::is_dirty`.
    #[cfg(test)]
    pub fn message_count(&self) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let n: i64 = conn.query_row("SELECT count(*) FROM messages", [], |r| r.get(0))?;
        Ok(n as usize)
    }
}

/// The table of the lines' messages (and their transcripts').
const LINE: &str = "messages";
/// The table of the parked tails' messages (module doc).
const PARKED: &str = "parked";

/// Brings one chat's rows of `table` in line with `rows` — the message-level
/// diff of [`CacheDb::index_chat`], which the two tables share because they
/// have one shape.
///
/// A row whose text is unchanged is left where it is; a changed one is
/// deleted and re-inserted, so the FTS index follows through the table's
/// triggers alone; a row whose message is no longer in `rows` goes.
fn diff_rows<'m>(
    tx: &rusqlite::Transaction<'_>,
    table: &str,
    chat: &str,
    rows: impl Iterator<Item = &'m IndexedMessage>,
) -> Result<()> {
    // What is indexed for this chat right now: message_id → (rowid, hash).
    let existing: HashMap<String, (i64, i64)> = {
        let mut stmt = tx.prepare(&format!(
            "SELECT message_id, id, text_hash FROM {table} WHERE chat_id = ?1"
        ))?;
        stmt.query_map(params![chat], |r| {
            Ok((r.get::<_, String>(0)?, (r.get::<_, i64>(1)?, r.get(2)?)))
        })?
        .collect::<rusqlite::Result<HashMap<_, _>>>()?
    };

    let mut seen: HashSet<String> = HashSet::new();
    for msg in rows {
        let message_id = msg.id.to_string();
        // A malformed chat with a repeated message id would otherwise violate
        // UNIQUE(chat_id, message_id) and leave it unindexed entirely. This is
        // derived data — tolerate the input and keep the first occurrence.
        if !seen.insert(message_id.clone()) {
            continue;
        }
        let hash = text_hash(&msg.text);
        match existing.get(&message_id) {
            Some((_, old)) if *old == hash => continue, // unchanged — leave the row alone
            Some((rowid, _)) => {
                tx.execute(
                    &format!("DELETE FROM {table} WHERE id = ?1"),
                    params![rowid],
                )?;
            }
            None => {}
        }
        tx.execute(
            &format!(
                "INSERT INTO {table}(chat_id, sub_id, message_id, text_hash, role, ts, text)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
            ),
            params![
                chat,
                msg.sub_id.map(|id| id.to_string()),
                message_id,
                hash,
                msg.role,
                msg.ts,
                msg.text
            ],
        )?;
    }

    // Messages that disappeared (history truncation: Ctrl+E / regenerate).
    for (message_id, (rowid, _)) in &existing {
        if !seen.contains(message_id) {
            tx.execute(
                &format!("DELETE FROM {table} WHERE id = ?1"),
                params![rowid],
            )?;
        }
    }
    Ok(())
}

/// The conversation id of an indexed row, as SQL: the transcript's when the
/// row belongs to one, else the chat's. One spelling for every scoped query, so
/// the UI filter, the tools' scope and their count can never disagree on what
/// an id means.
const SCOPE_ID: &str = "COALESCE(m.sub_id, m.chat_id)";

/// The parameter row for a chat-scoped query: the escaped query, then one id
/// per `IN` placeholder, then the optional `LIMIT`. One heterogeneous list via
/// [`rusqlite::types::Value`], because `params!` cannot take a runtime-sized
/// id list.
fn scoped_params(
    fts_query: &str,
    chat_ids: &[Uuid],
    limit: Option<usize>,
) -> Vec<rusqlite::types::Value> {
    let mut params: Vec<rusqlite::types::Value> = Vec::with_capacity(chat_ids.len() + 2);
    params.push(fts_query.to_string().into());
    params.extend(chat_ids.iter().map(|id| id.to_string().into()));
    if let Some(limit) = limit {
        params.push((limit as i64).into());
    }
    params
}

/// Brings the cache to [`CACHE_SCHEMA`]. Deliberately *not* the ADR 0006
/// machinery: there are no steps and no downgrade guard, because both answers
/// are the same — a version that is not ours means the caller should wipe the
/// file, which [`CacheDb::open`] does on any error from here.
fn migrate(conn: &Connection) -> Result<()> {
    let version = read_user_version(conn)?;
    if version != 0 && version != CACHE_SCHEMA {
        bail!("cache.db schema is {version}, this build indexes {CACHE_SCHEMA}");
    }
    // One transaction for the schema and its stamp, as for `data.db` (see
    // `db::migrate`): one commit instead of one per statement, and a creation that
    // fails keeps nothing. `unchecked_` only because this takes `&Connection`;
    // nothing else is open on it here.
    let tx = conn.unchecked_transaction()?;
    // Idempotent, and also repairs a database whose creation was interrupted.
    baseline_ddl(&tx)?;
    if version == 0 {
        set_user_version(&tx, CACHE_SCHEMA)?;
    }
    tx.commit()?;
    Ok(())
}

/// The cache schema (research §7a). Idempotent — it runs on every open.
///
/// `messages_fts` is an **external-content** FTS5 table: it stores only the
/// index and reads column values back through `messages`, which is what lets a
/// re-index find one chat's rows by a real index instead of a full scan. Its two
/// triggers are the standard external-content pair; there is no `AFTER UPDATE`
/// trigger because [`CacheDb::index_chat`] never updates `text` — it deletes and
/// re-inserts.
///
/// `parked` and `parked_fts` are the same pair for the messages of the chats'
/// parked tails (module doc). `parked.sub_id` is there so that the two tables
/// have one shape and one diff writes both; nothing sets it.
fn baseline_ddl(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS indexed_chats (
             chat_id  TEXT PRIMARY KEY,
             mtime_ms INTEGER NOT NULL,
             size     INTEGER NOT NULL
         );

         CREATE TABLE IF NOT EXISTS messages (
             id         INTEGER PRIMARY KEY,
             chat_id    TEXT NOT NULL,
             sub_id     TEXT,
             message_id TEXT NOT NULL,
             text_hash  INTEGER NOT NULL,
             role       TEXT NOT NULL,
             ts         TEXT NOT NULL,
             text       TEXT NOT NULL,
             UNIQUE(chat_id, message_id)
         );

         CREATE INDEX IF NOT EXISTS messages_sub_id ON messages(sub_id);

         CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
             text,
             content='messages',
             content_rowid='id',
             tokenize='trigram'
         );

         CREATE TRIGGER IF NOT EXISTS messages_ai AFTER INSERT ON messages BEGIN
             INSERT INTO messages_fts(rowid, text) VALUES (new.id, new.text);
         END;

         CREATE TRIGGER IF NOT EXISTS messages_ad AFTER DELETE ON messages BEGIN
             INSERT INTO messages_fts(messages_fts, rowid, text)
             VALUES ('delete', old.id, old.text);
         END;

         CREATE TABLE IF NOT EXISTS parked (
             id         INTEGER PRIMARY KEY,
             chat_id    TEXT NOT NULL,
             sub_id     TEXT,
             message_id TEXT NOT NULL,
             text_hash  INTEGER NOT NULL,
             role       TEXT NOT NULL,
             ts         TEXT NOT NULL,
             text       TEXT NOT NULL,
             UNIQUE(chat_id, message_id)
         );

         CREATE VIRTUAL TABLE IF NOT EXISTS parked_fts USING fts5(
             text,
             content='parked',
             content_rowid='id',
             tokenize='trigram'
         );

         CREATE TRIGGER IF NOT EXISTS parked_ai AFTER INSERT ON parked BEGIN
             INSERT INTO parked_fts(rowid, text) VALUES (new.id, new.text);
         END;

         CREATE TRIGGER IF NOT EXISTS parked_ad AFTER DELETE ON parked BEGIN
             INSERT INTO parked_fts(parked_fts, rowid, text)
             VALUES ('delete', old.id, old.text);
         END;",
    )?;
    Ok(())
}

fn read_user_version(conn: &Connection) -> Result<u32> {
    Ok(conn.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? as u32)
}

fn set_user_version(conn: &Connection, v: u32) -> Result<()> {
    // `PRAGMA user_version = N` doesn't accept a bound parameter — we format it
    // in (v: u32, injection is impossible).
    conn.execute_batch(&format!("PRAGMA user_version = {v};"))?;
    Ok(())
}

/// Deletes the database and its journal siblings. Best effort: a file that is
/// already gone (or cannot be removed) leaves [`CacheDb::open`] to report the
/// failure of the *recreate*, which is the error worth showing.
fn remove_db_files(path: &Path) {
    let _ = std::fs::remove_file(path);
    // SQLite appends the suffix to the full file name (`cache.db-wal`), so this
    // is not `with_extension`.
    for suffix in ["-wal", "-shm"] {
        let mut name = OsString::from(path.as_os_str());
        name.push(suffix);
        let _ = std::fs::remove_file(PathBuf::from(name));
    }
}

/// FNV-1a, 64-bit — the message-level diff key (research §7a).
///
/// Hand-rolled rather than `DefaultHasher`, whose output is explicitly not
/// stable across Rust versions: a changed hash function would silently re-index
/// every message after a toolchain upgrade. Stored as `i64` because SQLite (and
/// `rusqlite`) has no unsigned integer; the wrap is bit-preserving, and the
/// value is only ever compared for equality.
fn text_hash(text: &str) -> i64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET_BASIS;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(PRIME);
    }
    hash as i64
}

fn parse_uuid(s: String) -> Uuid {
    Uuid::parse_str(&s).unwrap_or(Uuid::nil())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache() -> CacheDb {
        CacheDb::open_in_memory().unwrap()
    }

    /// The cache's schema is one transaction too: one it cannot finish keeps none of
    /// what it began. A view named `messages` stops it at the index on `messages`,
    /// after `indexed_chats` was created ([`CacheDb::open`] then wipes the file).
    #[test]
    fn a_schema_that_fails_partway_leaves_nothing_behind() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE VIEW messages AS SELECT 1 AS sub_id")
            .unwrap();
        assert!(migrate(&conn).is_err());
        let left: i64 = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE name = 'indexed_chats'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(left, 0, "a table created before the failure outlived it");
        assert_eq!(read_user_version(&conn).unwrap(), 0);
    }

    fn msg(text: &str) -> IndexedMessage {
        IndexedMessage {
            id: Uuid::new_v4(),
            sub_id: None,
            role: "user".into(),
            ts: "2026-07-29T10:00:00Z".into(),
            text: text.into(),
            parked: false,
        }
    }

    /// The rowids currently backing a chat's messages, keyed by message id. The
    /// rowid **is** the FTS docid, so preserving it is the property the
    /// message-level diff rests on.
    fn rowids(db: &CacheDb, chat: Uuid) -> HashMap<Uuid, i64> {
        let conn = db.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT message_id, id FROM messages WHERE chat_id = ?1")
            .unwrap();
        stmt.query_map(params![chat.to_string()], |r| {
            Ok((parse_uuid(r.get::<_, String>(0)?), r.get::<_, i64>(1)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<HashMap<_, _>>>()
        .unwrap()
    }

    /// Rows in the FTS index with no message behind them — i.e. whether the
    /// delete trigger is doing its job. Returns the count and additionally runs
    /// SQLite's own check; both are pinned as *effective* by
    /// `orphan_check_catches_a_missing_delete_trigger`.
    ///
    /// Two corrections that a probe forced, because the obvious spellings of
    /// both halves are silently vacuous on an external-content table:
    ///
    /// - The join is against the `%_docsize` **shadow** table, not against
    ///   `messages_fts` itself. A plain scan of the FTS table reads its column
    ///   values back through the content table, so it yields exactly the rows of
    ///   `messages` and can never show an orphan — measured: with one stale
    ///   entry in the index, `SELECT count(*) FROM messages_fts` is 0 while
    ///   `MATCH` still returns the deleted row.
    /// - `integrity-check` is passed **1**. The bare
    ///   `VALUES('integrity-check')` — and the explicit `0` — only verify the
    ///   index's internal consistency; only the `1` form compares it against the
    ///   content table, which is the failure mode here.
    fn orphan_fts_rows(db: &CacheDb) -> i64 {
        let conn = db.conn.lock().unwrap();
        // Both pairs — the lines' and the parked tails' — by the same check.
        [LINE, PARKED]
            .into_iter()
            .map(|table| {
                let orphans: i64 = conn
                    .query_row(
                        &format!(
                            "SELECT count(*) FROM {table}_fts_docsize d
                             LEFT JOIN {table} m ON m.id = d.id
                             WHERE m.id IS NULL"
                        ),
                        [],
                        |r| r.get(0),
                    )
                    .unwrap();
                conn.execute_batch(&format!(
                    "INSERT INTO {table}_fts({table}_fts, rank) VALUES('integrity-check', 1);"
                ))
                .expect("the FTS index must match the content table");
                orphans
            })
            .sum()
    }

    fn parked_msg(text: &str) -> IndexedMessage {
        IndexedMessage {
            parked: true,
            ..msg(text)
        }
    }

    /// What a tool returned (role [`TOOL_ROLE`]) is in the index whatever a
    /// search wants, and every query of the person's search leaves it out on
    /// [`ToolResults::Exclude`] — the line's and the parked tables' alike, the
    /// counts by the join they then need. The assistant's scoped search reads
    /// it always (spec §11.2.1, §9.11).
    #[test]
    fn tool_results_are_left_out_only_when_a_search_asks() {
        let db = cache();
        let (chat, other) = (Uuid::new_v4(), Uuid::new_v4());
        let tool = |text: &str, parked: bool| IndexedMessage {
            role: TOOL_ROLE.into(),
            parked,
            ..msg(text)
        };
        let said = msg("иргачеф по утрам");
        let read = tool("заметка: любимый кофе — иргачеф", false);
        let parked_read = tool("заметка: иргачеф, второй раз", true);
        db.index_chat(chat, 1, 1, &[read.clone(), parked_read.clone()])
            .unwrap();
        db.index_chat(other, 1, 1, std::slice::from_ref(&said))
            .unwrap();
        let word = "\"иргачеф\"";
        let (inc, exc) = (ToolResults::Include, ToolResults::Exclude);

        let mut both = db.search_chats(word, inc).unwrap();
        both.sort();
        let mut expected = vec![chat, other];
        expected.sort();
        assert_eq!(both, expected);
        assert_eq!(db.search_chats(word, exc).unwrap(), vec![other]);

        assert_eq!(db.search_messages(word, 10, inc).unwrap().len(), 2);
        let hits = db.search_messages(word, 10, exc).unwrap();
        assert_eq!(
            hits.iter().map(|h| h.message_id).collect::<Vec<_>>(),
            vec![said.id]
        );
        assert_eq!(db.count_matching_messages(word, inc).unwrap(), 2);
        assert_eq!(db.count_matching_messages(word, exc).unwrap(), 1);
        assert_eq!(
            db.matching_messages_in_chat(word, IndexScope::Chat(chat), inc)
                .unwrap(),
            vec![read.id]
        );
        assert!(
            db.matching_messages_in_chat(word, IndexScope::Chat(chat), exc)
                .unwrap()
                .is_empty()
        );

        assert_eq!(db.search_parked_chats(word, inc).unwrap(), vec![chat]);
        assert!(db.search_parked_chats(word, exc).unwrap().is_empty());
        assert_eq!(db.search_parked(word, 10, inc).unwrap().len(), 1);
        assert!(db.search_parked(word, 10, exc).unwrap().is_empty());
        assert_eq!(
            db.parked_matches_in_chat(word, chat, inc).unwrap(),
            vec![parked_read.id]
        );
        assert!(
            db.parked_matches_in_chat(word, chat, exc)
                .unwrap()
                .is_empty()
        );
        assert_eq!(db.count_parked(word, inc).unwrap(), 1);
        assert_eq!(db.count_parked(word, exc).unwrap(), 0);

        // The assistant's search, scoped to the chat that only read the note.
        let theirs = db.search_messages_in(word, &[chat], 10).unwrap();
        assert_eq!(
            theirs.iter().map(|h| h.message_id).collect::<Vec<_>>(),
            vec![read.id]
        );
        assert_eq!(theirs[0].role, TOOL_ROLE);
    }

    fn parked_count(db: &CacheDb) -> i64 {
        let conn = db.conn.lock().unwrap();
        conn.query_row("SELECT count(*) FROM parked", [], |r| r.get(0))
            .unwrap()
    }

    /// The boundary the tools rest on (research §10.3): a message of a parked
    /// tail is in tables of its own, and **no query that existed before them
    /// returns it** — one assertion per query, over a word only the tail says.
    /// The parked queries find it, and find nothing of the line.
    #[test]
    fn a_parked_message_is_found_by_the_parked_queries_and_by_no_other() {
        let db = cache();
        let (chat, other) = (Uuid::new_v4(), Uuid::new_v4());
        let on_line = msg("пароля я не помню, ИИ тоже");
        let parked = parked_msg("пароль — ЗАНЗИБАР-42, сказал ИБ");
        db.index_chat(chat, 1, 1, &[on_line.clone(), parked.clone()])
            .unwrap();
        db.index_chat(other, 1, 1, &[msg("про занзибар на линии другого чата")])
            .unwrap();
        assert_eq!(db.message_count().unwrap(), 2);
        assert_eq!(parked_count(&db), 1);

        let word = "\"занзибар-42\"";
        let scope = [chat];
        assert!(
            db.search_chats(word, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert!(
            db.search_messages(word, 10, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            db.count_matching_messages(word, ToolResults::Include)
                .unwrap(),
            0
        );
        assert!(
            db.matching_messages_in_chat(word, IndexScope::Chat(chat), ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert!(db.search_messages_in(word, &scope, 10).unwrap().is_empty());
        assert_eq!(db.count_matching_messages_in(word, &scope).unwrap(), 0);
        // The scan for a short word, which reads rows and not the FTS index.
        let (hits, total) = db
            .scan_messages_in(&["ИБ".to_string()], &scope, 10, |_| true)
            .unwrap();
        assert!(hits.is_empty() && total == 0, "{hits:?}");
        // The line's own short word is still found by it.
        let (hits, _) = db
            .scan_messages_in(&["ИИ".to_string()], &scope, 10, |_| true)
            .unwrap();
        assert_eq!(hits.len(), 1);

        // The parked half: the chat, the message, the count.
        assert_eq!(
            db.search_parked_chats(word, ToolResults::Include).unwrap(),
            vec![chat]
        );
        let hits = db.search_parked(word, 10, ToolResults::Include).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(
            (hits[0].chat_id, hits[0].sub_id, hits[0].message_id),
            (chat, None, parked.id)
        );
        assert_eq!(hits[0].text, parked.text);
        assert_eq!(db.count_parked(word, ToolResults::Include).unwrap(), 1);
        assert_eq!(
            db.parked_matches_in_chat(word, chat, ToolResults::Include)
                .unwrap(),
            vec![parked.id]
        );
        assert!(
            db.parked_matches_in_chat(word, other, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        // And nothing of a line: one word is on this chat's line, the other
        // on the other chat's as well as in this chat's tail.
        let line_only = "\"помню\"";
        assert!(
            db.search_parked_chats(line_only, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(db.count_parked(line_only, ToolResults::Include).unwrap(), 0);
        assert_eq!(
            db.search_parked_chats("\"занзибар\"", ToolResults::Include)
                .unwrap(),
            vec![chat],
            "the other chat's line is not parked"
        );
    }

    /// A switch, a regeneration, a take-back: a message leaves the line for a
    /// tail, or comes back. One write moves its row between the tables, and
    /// neither index keeps a trace of where it was.
    #[test]
    fn a_message_moves_between_the_line_and_a_tail_in_one_write() {
        let db = cache();
        let chat = Uuid::new_v4();
        let kept = msg("первый вопрос");
        let moved = msg("ответ с маркером КЕСТРЕЛЬ");
        let word = "\"кестрель\"";

        db.index_chat(chat, 1, 1, &[kept.clone(), moved.clone()])
            .unwrap();
        assert_eq!(
            db.search_chats(word, ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert!(
            db.search_parked_chats(word, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        let rows = rowids(&db, chat);

        // Regenerated: the reply is parked, another stands on the line.
        let parked = IndexedMessage {
            parked: true,
            ..moved.clone()
        };
        let fresh = msg("другой ответ");
        db.index_chat(chat, 2, 2, &[kept.clone(), fresh.clone(), parked])
            .unwrap();
        assert!(
            db.search_chats(word, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            db.search_parked_chats(word, ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert_eq!(
            rowids(&db, chat).get(&kept.id),
            rows.get(&kept.id),
            "what did not move was not rewritten"
        );
        assert_eq!(orphan_fts_rows(&db), 0);

        // Switched back: the two trade places.
        let parked = IndexedMessage {
            parked: true,
            ..fresh.clone()
        };
        db.index_chat(chat, 3, 3, &[kept.clone(), moved.clone(), parked])
            .unwrap();
        assert_eq!(
            db.search_chats(word, ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert!(
            db.search_parked_chats(word, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            db.search_parked_chats("\"другой\"", ToolResults::Include)
                .unwrap(),
            vec![chat]
        );
        assert_eq!(orphan_fts_rows(&db), 0);
    }

    /// A chat that is hidden or gone takes its parked rows with it; and the
    /// parked search is capped under an honest count, as the line's is.
    #[test]
    fn parked_rows_die_with_their_chat_and_are_capped_under_an_honest_count() {
        let db = cache();
        let (gone, hidden, kept) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        for chat in [gone, hidden, kept] {
            let tails: Vec<IndexedMessage> = (0..3)
                .map(|n| parked_msg(&format!("вариант {n}")))
                .collect();
            db.index_chat(chat, 1, 1, &tails).unwrap();
        }
        let word = "\"вариант\"";
        assert_eq!(db.count_parked(word, ToolResults::Include).unwrap(), 9);
        assert_eq!(
            db.search_parked(word, 4, ToolResults::Include)
                .unwrap()
                .len(),
            4
        );

        db.forget_chat(gone).unwrap();
        // A hidden chat is recorded with no messages (the reconciliation's
        // way of dropping it without forgetting its file).
        db.index_chat(hidden, 2, 2, &[]).unwrap();
        assert_eq!(
            db.search_parked_chats(word, ToolResults::Include).unwrap(),
            vec![kept]
        );
        assert_eq!(db.count_parked(word, ToolResults::Include).unwrap(), 3);
        assert_eq!(parked_count(&db), 3);
        assert_eq!(orphan_fts_rows(&db), 0);
    }

    #[test]
    fn round_trip_index_and_search() {
        let db = cache();
        let chat = Uuid::new_v4();
        db.index_chat(chat, 42, 7, &[msg("hello world"), msg("second message")])
            .unwrap();

        assert_eq!(db.message_count().unwrap(), 2);
        assert_eq!(
            db.search_chats("\"hello\"", ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert!(
            db.search_chats("\"nothing here\"", ToolResults::Include)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn scoped_search_sees_only_the_given_chats() {
        // The property the cross-chat tools rest on (spec §9.11): the index is
        // profile-blind, so the scope must hold inside the query — not as a
        // post-filter a LIMIT could starve.
        let db = cache();
        let (mine, foreign) = (Uuid::new_v4(), Uuid::new_v4());
        db.index_chat(mine, 1, 1, &[msg("shared password phrase")])
            .unwrap();
        db.index_chat(foreign, 1, 1, &[msg("shared password phrase")])
            .unwrap();

        let hits = db.search_messages_in("\"password\"", &[mine], 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].chat_id, mine, "the foreign chat must not surface");
        assert_eq!(
            db.count_matching_messages_in("\"password\"", &[mine])
                .unwrap(),
            1
        );

        assert!(
            db.search_messages_in("\"password\"", &[], 10)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            db.count_matching_messages_in("\"password\"", &[]).unwrap(),
            0
        );
    }

    #[test]
    fn scoped_search_cap_cuts_within_the_scope_not_before_it() {
        // A global LIMIT applied before the scope filter could return only the
        // foreign chat's rows and read as "no hits here". The scoped query must
        // fill its cap from the scope alone, and the scoped count stays the
        // honest denominator.
        let db = cache();
        let (mine, foreign) = (Uuid::new_v4(), Uuid::new_v4());
        // The foreign chat sorts first by chat_id often enough that an unscoped
        // LIMIT 2 would take its rows; make it big to force the point.
        db.index_chat(
            foreign,
            1,
            1,
            &(0..20)
                .map(|i| msg(&format!("needle {i}")))
                .collect::<Vec<_>>(),
        )
        .unwrap();
        db.index_chat(
            mine,
            1,
            1,
            &[msg("needle a"), msg("needle b"), msg("needle c")],
        )
        .unwrap();

        let hits = db.search_messages_in("\"needle\"", &[mine], 2).unwrap();
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().all(|h| h.chat_id == mine));
        assert_eq!(
            db.count_matching_messages_in("\"needle\"", &[mine])
                .unwrap(),
            3
        );
    }

    #[test]
    fn scan_finds_short_words_the_index_cannot_within_the_scope() {
        // Two characters are beneath the trigram tokenizer: MATCH finds nothing.
        let db = cache();
        let (mine, foreign) = (Uuid::new_v4(), Uuid::new_v4());
        db.index_chat(
            mine,
            1,
            1,
            &[msg("тезис SP из новеллы"), msg("sp в нижнем"), msg("SPA")],
        )
        .unwrap();
        db.index_chat(foreign, 1, 1, &[msg("SP тоже здесь")])
            .unwrap();
        assert!(
            db.search_messages_in("\"SP\"", &[mine], 10)
                .unwrap()
                .is_empty(),
            "the premise: the index cannot answer a two-character word"
        );

        // Every casing as a needle; `keep` decides what counts (here: not "SPA").
        let needles: Vec<String> = ["SP", "Sp", "sP", "sp"].map(String::from).to_vec();
        let keep = |t: &str| !t.contains("SPA");
        let (hits, total) = db.scan_messages_in(&needles, &[mine], 10, keep).unwrap();
        assert_eq!(total, 2);
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().all(|h| h.chat_id == mine), "scope holds");

        // The limit bounds the hits, not the honest total.
        let (hits, total) = db.scan_messages_in(&needles, &[mine], 1, keep).unwrap();
        assert_eq!((hits.len(), total), (1, 2));
        // A limit of zero is a count.
        let (hits, total) = db.scan_messages_in(&needles, &[mine], 0, keep).unwrap();
        assert_eq!((hits.len(), total), (0, 2));

        assert_eq!(db.scan_messages_in(&[], &[mine], 10, keep).unwrap().1, 0);
        assert_eq!(db.scan_messages_in(&needles, &[], 10, keep).unwrap().1, 0);
    }

    #[test]
    fn trigram_matches_cyrillic_infix_and_folds_case() {
        // The reason trigram was chosen (fork F1): today's chat filter is a
        // substring match, and FTS5 has no Russian stemmer. Both claims of
        // research §1.2 are pinned here.
        let db = cache();
        let chat = Uuid::new_v4();
        db.index_chat(chat, 1, 1, &[msg("это тестовое сообщение")])
            .unwrap();

        assert_eq!(
            db.search_chats("\"естов\"", ToolResults::Include).unwrap(),
            vec![chat],
            "infix match, which a word-based tokenizer cannot do"
        );
        assert_eq!(
            db.search_chats("\"ЕСТОВ\"", ToolResults::Include).unwrap(),
            vec![chat],
            "trigram folds case for Cyrillic on this SQLite build"
        );
    }

    #[test]
    fn unchanged_messages_keep_their_rowids_on_reindex() {
        // The property the whole design rests on: a chat is saved every ~800 ms
        // while a reply streams, so a save that only changes the last message
        // must rewrite exactly one row.
        let db = cache();
        let chat = Uuid::new_v4();
        let (a, b, c) = (msg("first"), msg("second"), msg("streaming original"));
        db.index_chat(chat, 1, 1, &[a.clone(), b.clone(), c.clone()])
            .unwrap();
        let before = rowids(&db, chat);

        let grown = IndexedMessage {
            text: "streaming replaced".into(),
            ..c.clone()
        };
        db.index_chat(chat, 2, 2, &[a.clone(), b.clone(), grown])
            .unwrap();
        let after = rowids(&db, chat);

        // The property: the two untouched messages keep their rowid — which is
        // the FTS docid, so their index entries were never rewritten.
        assert_eq!(after[&a.id], before[&a.id], "untouched message rewritten");
        assert_eq!(after[&b.id], before[&b.id], "untouched message rewritten");
        // The changed one *was* rewritten. Its rowid is deliberately not
        // asserted: it was the highest in the table, so SQLite hands the freed
        // value straight back — the observable effect is on the text, not the id.
        assert_eq!(db.message_count().unwrap(), 3);
        assert_eq!(
            db.search_chats("\"replaced\"", ToolResults::Include)
                .unwrap(),
            vec![chat]
        );
        assert!(
            db.search_chats("\"original\"", ToolResults::Include)
                .unwrap()
                .is_empty(),
            "the superseded text is still searchable"
        );
        assert_eq!(orphan_fts_rows(&db), 0);
    }

    #[test]
    fn reindex_adds_and_removes_messages() {
        let db = cache();
        let chat = Uuid::new_v4();
        let (a, b) = (msg("alpha content"), msg("beta content"));
        db.index_chat(chat, 1, 1, &[a.clone(), b.clone()]).unwrap();
        assert_eq!(
            db.search_chats("\"beta\"", ToolResults::Include).unwrap(),
            vec![chat]
        );

        // Truncation (Ctrl+E / regenerate): the tail is gone from the index.
        db.index_chat(chat, 2, 2, std::slice::from_ref(&a)).unwrap();
        assert_eq!(db.message_count().unwrap(), 1);
        assert!(
            db.search_chats("\"beta\"", ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(orphan_fts_rows(&db), 0);

        // And an appended message becomes searchable.
        let c = msg("gamma content");
        db.index_chat(chat, 3, 3, &[a, c]).unwrap();
        assert_eq!(
            db.search_chats("\"gamma\"", ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert_eq!(db.message_count().unwrap(), 2);
        assert_eq!(orphan_fts_rows(&db), 0);
    }

    #[test]
    fn a_stale_writer_cannot_clobber_a_fresher_index() {
        // The lost update this guard exists for, in the order it actually
        // happens: the startup reconciliation reads a chat while it is still
        // empty, the app then saves and indexes the real conversation, and the
        // reconciliation only gets round to writing afterwards. Unguarded, its
        // older snapshot wins and the chat is missing from search until the
        // next launch.
        let db = cache();
        let chat = Uuid::new_v4();

        // What the reconciliation saw when it read: nothing indexed yet.
        let seen_by_reconcile = db.indexed_state().unwrap().get(&chat).copied();
        assert_eq!(seen_by_reconcile, None);

        // Meanwhile the live save indexes the real conversation.
        db.index_chat(chat, 200, 2000, &[msg("настоящая переписка")])
            .unwrap();

        // The reconciliation now tries to write its stale, empty snapshot.
        let wrote = db
            .index_chat_if_unchanged(chat, seen_by_reconcile, 100, 500, &[])
            .unwrap();
        assert!(!wrote, "the stale write must be refused");
        assert_eq!(db.message_count().unwrap(), 1, "the fresh index was wiped");
        assert_eq!(
            db.search_chats("\"настоящая\"", ToolResults::Include)
                .unwrap(),
            vec![chat]
        );
        assert_eq!(
            db.indexed_state().unwrap().get(&chat),
            Some(&(200, 2000)),
            "and the bookkeeping still describes the fresh write"
        );
    }

    #[test]
    fn a_guarded_write_goes_through_when_nothing_moved() {
        // The other half: the guard must not make the reconciliation a no-op.
        let db = cache();
        let chat = Uuid::new_v4();
        db.index_chat(chat, 1, 10, &[msg("старое содержимое")])
            .unwrap();

        let seen = db.indexed_state().unwrap().get(&chat).copied();
        let wrote = db
            .index_chat_if_unchanged(chat, seen, 2, 20, &[msg("новое содержимое")])
            .unwrap();
        assert!(wrote);
        assert_eq!(
            db.search_chats("\"новое\"", ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert!(
            db.search_chats("\"старое\"", ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(db.indexed_state().unwrap().get(&chat), Some(&(2, 20)));
    }

    #[test]
    fn forget_chat_drops_rows_and_bookkeeping_of_that_chat_only() {
        let db = cache();
        let (one, two) = (Uuid::new_v4(), Uuid::new_v4());
        db.index_chat(one, 1, 10, &[msg("shared word here")])
            .unwrap();
        db.index_chat(two, 2, 20, &[msg("shared word too")])
            .unwrap();

        db.forget_chat(one).unwrap();

        assert_eq!(
            db.search_chats("\"shared\"", ToolResults::Include).unwrap(),
            vec![two]
        );
        assert_eq!(db.message_count().unwrap(), 1);
        let state = db.indexed_state().unwrap();
        assert!(!state.contains_key(&one), "bookkeeping left behind");
        assert_eq!(state.get(&two), Some(&(2, 20)));
        assert_eq!(orphan_fts_rows(&db), 0);
    }

    #[test]
    fn search_isolates_chats() {
        let db = cache();
        let (one, two) = (Uuid::new_v4(), Uuid::new_v4());
        db.index_chat(one, 1, 1, &[msg("apples and pears")])
            .unwrap();
        db.index_chat(two, 1, 1, &[msg("oranges and lemons")])
            .unwrap();

        assert_eq!(
            db.search_chats("\"apples\"", ToolResults::Include).unwrap(),
            vec![one]
        );
        assert_eq!(
            db.search_chats("\"oranges\"", ToolResults::Include)
                .unwrap(),
            vec![two]
        );
        let both = db.search_chats("\"and\"", ToolResults::Include).unwrap();
        assert_eq!(both.len(), 2);
    }

    #[test]
    fn search_messages_returns_rows_per_message_and_isolates_chats() {
        // Stage 1 answers "which chats mention this?"; stage 2 answers "where
        // exactly" — so the same chat must yield one row per matching message,
        // carrying everything the screen shows.
        let db = cache();
        let (one, two) = (Uuid::new_v4(), Uuid::new_v4());
        let a = IndexedMessage {
            id: Uuid::new_v4(),
            sub_id: None,
            role: "assistant".into(),
            ts: "2026-07-29T10:00:00+00:00".into(),
            text: "первое упоминание маркера".into(),
            parked: false,
        };
        let b = msg("второе упоминание маркера");
        db.index_chat(one, 1, 1, &[a.clone(), b.clone(), msg("ничего")])
            .unwrap();
        db.index_chat(two, 1, 1, &[msg("маркера тут тоже")])
            .unwrap();

        let hits = db
            .search_messages("\"маркера\"", 100, ToolResults::Include)
            .unwrap();
        assert_eq!(hits.len(), 3);
        // Grouping is a single pass: all of a chat's hits are adjacent.
        let chats: Vec<Uuid> = hits.iter().map(|h| h.chat_id).collect();
        let mut deduped = chats.clone();
        deduped.dedup();
        assert_eq!(
            deduped.len(),
            2,
            "hits of one chat must be adjacent: {chats:?}"
        );

        let mine: Vec<&MessageHit> = hits.iter().filter(|h| h.chat_id == one).collect();
        assert_eq!(mine.len(), 2);
        let first = mine.iter().find(|h| h.message_id == a.id).unwrap();
        assert_eq!(first.role, "assistant");
        assert_eq!(first.ts, a.ts);
        assert_eq!(
            first.text, a.text,
            "the whole text — the snippet is built from it"
        );
        assert!(mine.iter().any(|h| h.message_id == b.id));

        // A query matching nothing yields nothing (not "everything").
        assert!(
            db.search_messages("\"отсутствует\"", 100, ToolResults::Include)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn search_messages_respects_the_limit_and_the_count_stays_honest() {
        let db = cache();
        let chat = Uuid::new_v4();
        let msgs: Vec<IndexedMessage> = (0..10).map(|i| msg(&format!("совпадение {i}"))).collect();
        db.index_chat(chat, 1, 1, &msgs).unwrap();

        assert_eq!(
            db.search_messages("\"совпадение\"", 3, ToolResults::Include)
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            db.search_messages("\"совпадение\"", 100, ToolResults::Include)
                .unwrap()
                .len(),
            10
        );
        // The cap truncates the rows, never the count — that is what lets the
        // screen say "showing N of M" rather than quietly lying.
        assert_eq!(
            db.count_matching_messages("\"совпадение\"", ToolResults::Include)
                .unwrap(),
            10
        );
        assert_eq!(
            db.count_matching_messages("\"нет\"", ToolResults::Include)
                .unwrap(),
            0
        );
    }

    #[test]
    fn matching_messages_in_chat_is_scoped_to_that_chat() {
        let db = cache();
        let (one, two) = (Uuid::new_v4(), Uuid::new_v4());
        let (a, b) = (msg("общее слово раз"), msg("общее слово два"));
        db.index_chat(one, 1, 1, &[a.clone(), msg("прочее"), b.clone()])
            .unwrap();
        db.index_chat(two, 1, 1, &[msg("общее слово чужое")])
            .unwrap();

        let mut ids = db
            .matching_messages_in_chat("\"общее\"", IndexScope::Chat(one), ToolResults::Include)
            .unwrap();
        ids.sort();
        let mut want = vec![a.id, b.id];
        want.sort();
        assert_eq!(ids, want);
        assert_eq!(
            db.matching_messages_in_chat("\"общее\"", IndexScope::Chat(two), ToolResults::Include)
                .unwrap()
                .len(),
            1
        );
        assert!(
            db.matching_messages_in_chat("\"прочее\"", IndexScope::Chat(two), ToolResults::Include)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn malformed_message_queries_are_errors_not_panics() {
        // Same contract as `search_chats`: escaping is the caller's job, but a
        // slip must surface as an `Err` — these run from a background task.
        let db = cache();
        assert!(
            db.search_messages("\"unterminated", 10, ToolResults::Include)
                .is_err()
        );
        assert!(
            db.count_matching_messages("\"unterminated", ToolResults::Include)
                .is_err()
        );
        assert!(
            db.matching_messages_in_chat(
                "\"unterminated",
                IndexScope::Chat(Uuid::new_v4()),
                ToolResults::Include
            )
            .is_err()
        );
    }

    fn sub_msg(sub: Uuid, text: &str) -> IndexedMessage {
        IndexedMessage {
            sub_id: Some(sub),
            ..msg(text)
        }
    }

    /// The two-level contract (spec §11.2.1): a transcript's messages are
    /// indexed under the parent's file, yet every query that names a
    /// conversation sees the transcript as one of its own — its id stands for
    /// itself in the id set, in the scoped search, and in the per-conversation
    /// first-match lookup; and the parent's scope is its *own* messages only.
    #[test]
    fn a_transcript_is_its_own_conversation_in_every_query() {
        let db = cache();
        let (parent, run) = (Uuid::new_v4(), Uuid::new_v4());
        let own = msg("родительское слово");
        let inner = sub_msg(run, "дочернее слово");
        db.index_chat(parent, 1, 1, &[own.clone(), inner.clone()])
            .unwrap();

        // The id set: the transcript for its match, the parent for its own.
        assert_eq!(
            db.search_chats("\"дочернее\"", ToolResults::Include)
                .unwrap(),
            vec![run]
        );
        assert_eq!(
            db.search_chats("\"родительское\"", ToolResults::Include)
                .unwrap(),
            vec![parent]
        );
        let mut both = db.search_chats("\"слово\"", ToolResults::Include).unwrap();
        both.sort();
        let mut want = vec![parent, run];
        want.sort();
        assert_eq!(both, want);

        // Hits carry both ids, and the scope folds them.
        let hits = db
            .search_messages("\"дочернее\"", 10, ToolResults::Include)
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].chat_id, hits[0].sub_id), (parent, Some(run)));
        assert_eq!(hits[0].scope_id(), run);

        // The scoped search and its count address the transcript by its own
        // id, and a parent's id does not reach inside its transcripts.
        let scoped = db.search_messages_in("\"слово\"", &[run], 10).unwrap();
        assert_eq!(scoped.len(), 1);
        assert_eq!(scoped[0].message_id, inner.id);
        assert_eq!(
            db.count_matching_messages_in("\"слово\"", &[run]).unwrap(),
            1
        );
        let scoped = db.search_messages_in("\"слово\"", &[parent], 10).unwrap();
        assert_eq!(scoped.len(), 1);
        assert_eq!(scoped[0].message_id, own.id);

        // The first-match lookup, per level.
        assert_eq!(
            db.matching_messages_in_chat(
                "\"слово\"",
                IndexScope::Chat(parent),
                ToolResults::Include
            )
            .unwrap(),
            vec![own.id]
        );
        assert_eq!(
            db.matching_messages_in_chat(
                "\"слово\"",
                IndexScope::Transcript(run),
                ToolResults::Include
            )
            .unwrap(),
            vec![inner.id]
        );
    }

    /// The per-file bookkeeping is untouched by the second level: a re-index
    /// diffs transcript rows like any other, and forgetting the parent takes
    /// its transcripts with it.
    #[test]
    fn transcript_rows_live_and_die_with_the_parent_file() {
        let db = cache();
        let (parent, run) = (Uuid::new_v4(), Uuid::new_v4());
        let inner = sub_msg(run, "дочернее слово");
        db.index_chat(parent, 1, 1, &[msg("своё"), inner.clone()])
            .unwrap();
        let before = rowids(&db, parent);

        // Unchanged text — the row is left alone (same rowid).
        db.index_chat(parent, 2, 2, &[msg("своё"), inner.clone()])
            .unwrap();
        assert_eq!(rowids(&db, parent)[&inner.id], before[&inner.id]);

        // The exchange was taken back — the transcript's rows go.
        db.index_chat(parent, 3, 3, &[msg("своё")]).unwrap();
        assert!(
            db.search_chats("\"дочернее\"", ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(orphan_fts_rows(&db), 0);

        db.index_chat(parent, 4, 4, &[inner]).unwrap();
        db.forget_chat(parent).unwrap();
        assert!(
            db.search_chats("\"дочернее\"", ToolResults::Include)
                .unwrap()
                .is_empty()
        );
        assert_eq!(db.message_count().unwrap(), 0);
    }

    #[test]
    fn indexed_state_round_trip() {
        let db = cache();
        assert!(db.indexed_state().unwrap().is_empty());

        let chat = Uuid::new_v4();
        db.index_chat(chat, 1_700_000_000_123, 4096, &[msg("x y z")])
            .unwrap();
        assert_eq!(
            db.indexed_state().unwrap().get(&chat),
            Some(&(1_700_000_000_123, 4096))
        );

        // Re-indexing replaces the recorded file state rather than duplicating it.
        db.index_chat(chat, 1_700_000_999_999, 8192, &[msg("x y z")])
            .unwrap();
        let state = db.indexed_state().unwrap();
        assert_eq!(state.len(), 1);
        assert_eq!(state.get(&chat), Some(&(1_700_000_999_999, 8192)));
    }

    #[test]
    fn a_malformed_query_is_an_error_not_a_panic() {
        let db = cache();
        // Unescaped input is the caller's bug (research §4), but it must surface
        // as an `Err` — this layer is called from a background task.
        assert!(
            db.search_chats("\"unterminated", ToolResults::Include)
                .is_err()
        );
    }

    #[test]
    fn open_wipes_a_database_from_another_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache.db");
        let chat = Uuid::new_v4();
        {
            let db = CacheDb::open(&path).unwrap();
            db.index_chat(chat, 1, 1, &[msg("indexed under the old schema")])
                .unwrap();
            assert_eq!(db.message_count().unwrap(), 1);
        }
        {
            // Stamp a version this build does not index — as a future (or an
            // older) release would leave behind.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch("PRAGMA user_version = 99;").unwrap();
        }

        let db = CacheDb::open(&path).unwrap();
        assert_eq!(db.message_count().unwrap(), 0, "stale index kept");
        assert!(db.indexed_state().unwrap().is_empty());
        // And the fresh file is usable and stamped with our version.
        db.index_chat(chat, 2, 2, &[msg("indexed again")]).unwrap();
        assert_eq!(
            db.search_chats("\"again\"", ToolResults::Include).unwrap(),
            vec![chat]
        );
        assert_eq!(
            read_user_version(&db.conn.lock().unwrap()).unwrap(),
            CACHE_SCHEMA
        );
    }

    #[test]
    fn open_wipes_a_file_that_is_not_a_database() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cache.db");
        std::fs::write(&path, b"this is not a database, it is a note to self").unwrap();

        let db = CacheDb::open(&path).unwrap();
        let chat = Uuid::new_v4();
        db.index_chat(chat, 1, 1, &[msg("recovered")]).unwrap();
        assert_eq!(
            db.search_chats("\"recovered\"", ToolResults::Include)
                .unwrap(),
            vec![chat]
        );
    }

    #[test]
    fn duplicate_message_ids_do_not_fail_the_whole_chat() {
        // Malformed input must not leave a chat unindexed — this is derived data.
        let db = cache();
        let chat = Uuid::new_v4();
        let one = msg("only once please");
        db.index_chat(chat, 1, 1, &[one.clone(), one.clone()])
            .unwrap();
        assert_eq!(db.message_count().unwrap(), 1);
        assert_eq!(
            db.search_chats("\"once please\"", ToolResults::Include)
                .unwrap(),
            vec![chat]
        );
    }

    #[test]
    fn text_hash_is_stable_and_distinguishes() {
        // Pinned values: FNV-1a is specified, so a rewrite that changed the
        // constants (or the byte order) would show up here rather than as a
        // silent full re-index after a toolchain upgrade.
        assert_eq!(text_hash(""), 0xcbf2_9ce4_8422_2325_u64 as i64);
        assert_eq!(text_hash("a"), 0xaf63_dc4c_8601_ec8c_u64 as i64);
        assert_ne!(text_hash("hello"), text_hash("hellp"));
    }

    #[test]
    fn orphan_check_catches_a_missing_delete_trigger() {
        // Mutation test for `orphan_fts_rows`: an orphan check that cannot fail
        // is worse than none, and on an external-content table the obvious
        // spellings genuinely cannot (see the helper's doc). This builds the
        // schema **without** the delete trigger and pins what each form sees.
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE messages (
                 id INTEGER PRIMARY KEY, chat_id TEXT, message_id TEXT,
                 text_hash INTEGER, role TEXT, ts TEXT, text TEXT);
             CREATE VIRTUAL TABLE messages_fts USING fts5(
                 text, content='messages', content_rowid='id', tokenize='trigram');
             CREATE TRIGGER messages_ai AFTER INSERT ON messages BEGIN
                 INSERT INTO messages_fts(rowid, text) VALUES (new.id, new.text);
             END;
             -- deliberately no AFTER DELETE trigger
             INSERT INTO messages(chat_id, message_id, text_hash, role, ts, text)
             VALUES ('c', 'm', 0, 'user', 't', 'orphan me');
             DELETE FROM messages;",
        )
        .unwrap();

        let count = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();

        // The bug this causes, stated in user terms: the message is gone, yet a
        // search still matches it — so its chat would still show up in results.
        assert_eq!(
            count("SELECT count(*) FROM messages_fts WHERE messages_fts MATCH '\"orphan\"'"),
            1
        );
        // What the helper checks does see it...
        assert_eq!(
            count(
                "SELECT count(*) FROM messages_fts_docsize d
                 LEFT JOIN messages m ON m.id = d.id WHERE m.id IS NULL"
            ),
            1
        );
        assert!(
            conn.execute_batch(
                "INSERT INTO messages_fts(messages_fts, rank) VALUES('integrity-check', 1);"
            )
            .is_err(),
            "integrity-check(1) must notice the index outliving its content"
        );
        // ...and the two spellings it deliberately avoids do not.
        assert_eq!(
            count(
                "SELECT count(*) FROM messages_fts f
                 LEFT JOIN messages m ON m.id = f.rowid WHERE m.id IS NULL"
            ),
            0,
            "a plain scan of an external-content FTS table reads through to the content table"
        );
        assert!(
            conn.execute_batch("INSERT INTO messages_fts(messages_fts) VALUES('integrity-check');")
                .is_ok(),
            "the bare integrity-check only verifies the index's internal consistency"
        );
    }
}
