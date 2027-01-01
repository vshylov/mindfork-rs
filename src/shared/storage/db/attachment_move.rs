//! Storage (SQLite) — carrying the attachment index of 0.32 and earlier over to the
//! shared fragments (docs/research/attachment-index-sharing.md §5, A2–A4). Part of
//! the [`super`] module.
//!
//! Until then a fragment was a row of `attachment_documents` for every chat that held
//! it, its vector in the `vec0` table `attachment_vectors`, joined by rowid. The move
//! embeds nothing: the vectors are read out and stored once per text.
//!
//! **No schema step.** The index is derived from the chat files, so an older build
//! that finds its tables empty has lost nothing `/reindex` does not give back, where a
//! step would make it refuse the whole database. It also makes the old tables again
//! whenever it opens the file, and may fill them — which is why the move is not a thing
//! done once, but asked about at every start.

use super::attachments::{fragment_hash, link_fragment, upsert_index};
use super::*;

/// The free pages worth a compaction: below this the file is left alone.
const RECLAIM_MIN_BYTES: i64 = 4 * 1024 * 1024;

/// Moves the old index over, if the file has one, and gives the space back. Best
/// effort: the index is derived, and a start that failed over it would cost the person
/// their chats for the sake of their search.
pub(super) fn carry_over(conn: &mut Connection) {
    match move_rows(conn) {
        Ok(0) => {}
        Ok(rows) => {
            tracing::info!(
                rows,
                "attachments: the search index moved to shared fragments"
            );
            if let Err(err) = reclaim(conn) {
                tracing::warn!(error = %format!("{err:#}"), "data.db: not compacted after the move");
            }
        }
        Err(err) => tracing::warn!(error = %format!("{err:#}"),
            "attachments: the old search index was not carried over; /reindex rebuilds it"),
    }
}

/// One transaction: the rows are in the new tables and the old ones gone, or nothing
/// has changed. Returns the number of old rows.
fn move_rows(conn: &mut Connection) -> Result<usize> {
    if !table_exists(conn, "attachment_documents")? {
        return Ok(0);
    }
    let tx = conn.transaction()?;
    // A file from before the generations has no such column; its rows read as foreign.
    add_column_if_missing(&tx, "attachment_documents", "embed_gen", "INTEGER")?;
    let has_vectors = table_exists(&tx, "attachment_vectors")?;
    let generation = i64::from(current_embed_gen(&tx)?);
    let mut moved = 0;
    {
        let mut rows = tx.prepare(
            "SELECT rowid, chat_id, attachment_id, name, chunk_text, embed_gen
             FROM attachment_documents ORDER BY rowid",
        )?;
        let mut vector = has_vectors
            .then(|| tx.prepare("SELECT embedding FROM attachment_vectors WHERE rowid = ?1"))
            .transpose()?;
        // Two rows of one text may be of two generations: the current one is kept.
        let mut store = tx.prepare(
            "INSERT INTO fragments(hash, chunk_text, embed_gen, embedding)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(hash) DO UPDATE
                 SET embed_gen = CASE WHEN excluded.embed_gen = ?5
                         THEN excluded.embed_gen ELSE embed_gen END,
                     embedding = CASE WHEN excluded.embed_gen = ?5
                         THEN excluded.embedding ELSE embedding END
             RETURNING id",
        )?;
        let mut rows = rows.query([])?;
        while let Some(row) = rows.next()? {
            let rowid: i64 = row.get(0)?;
            let text: String = row.get(4)?;
            let embedding: Option<Vec<u8>> = match vector.as_mut() {
                Some(v) => v.query_row([rowid], |r| r.get(0)).optional()?,
                None => None,
            };
            // A row without a vector is of no generation: it waits for `/reindex`.
            let stamp: Option<i64> = match embedding {
                Some(_) => row.get(5)?,
                None => None,
            };
            let fragment_id: i64 = store.query_row(
                params![fragment_hash(&text), text, stamp, embedding, generation],
                |r| r.get(0),
            )?;
            let index_id = upsert_index(
                &tx,
                parse_uuid(row.get(1)?),
                parse_uuid(row.get(2)?),
                &row.get::<_, String>(3)?,
            )?;
            link_fragment(&tx, index_id, fragment_id)?;
            moved += 1;
        }
    }
    tx.execute_batch(
        "DROP TABLE IF EXISTS attachment_vectors;
         DROP TABLE attachment_documents;",
    )?;
    tx.commit()?;
    Ok(moved)
}

/// Compacts the file when the move freed a good part of it. SQLite keeps freed pages
/// in the file for its own use, so without this a database whose index took 50 MB
/// would go on taking them.
fn reclaim(conn: &Connection) -> Result<()> {
    let pragma =
        |name: &str| -> Result<i64> { Ok(conn.pragma_query_value(None, name, |r| r.get(0))?) };
    let (free, all) = (pragma("freelist_count")?, pragma("page_count")?);
    if free * pragma("page_size")? >= RECLAIM_MIN_BYTES && free * 4 >= all {
        conn.execute_batch("VACUUM")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database 0.32.3 wrote, through its own storage: one file in two chats, a
    /// fragment of a retired generation that another file holds under the current
    /// one, and a knowledge base beside them. Four dimensions, generation 2.
    const V0_32: &[u8] = include_bytes!("../fixtures/attachments_v0_32.db.gz");

    fn old_db() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data.db");
        let mut file = std::fs::File::create(&path).unwrap();
        std::io::copy(&mut flate2::read::GzDecoder::new(V0_32), &mut file).unwrap();
        (dir, path)
    }

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn one<T: rusqlite::types::FromSql>(db: &Db, sql: &str) -> T {
        let conn = db.conn.lock().unwrap();
        conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn an_old_index_is_found_as_it_was_and_stored_once() {
        let (_dir, path) = old_db();
        let db = Db::open(&path).unwrap();

        for (chat, attachment) in [(id(1), id(11)), (id(2), id(21))] {
            let hits = db
                .attachment_search(chat, &[1.0, 0.0, 0.0, 0.0], 2)
                .unwrap();
            assert_eq!(hits.len(), 2);
            assert_eq!(hits[0].text, "chapter one");
            assert_eq!(hits[0].name, "book.txt");
            assert_eq!(hits[0].attachment_id, attachment);
            assert!(hits[0].distance < 0.001);
            assert_eq!(hits[1].text, "глава третья", "nearest first");
        }
        assert_eq!(db.attachment_indexed_ids(id(1)).unwrap(), [id(11), id(12)]);
        assert_eq!(
            one::<i64>(&db, "SELECT COUNT(*) FROM fragments"),
            5,
            "nine rows, five texts"
        );
        for table in ["attachment_documents", "attachment_vectors"] {
            let conn = db.conn.lock().unwrap();
            assert!(!table_exists(&conn, table).unwrap(), "{table} is gone");
        }
        let hits = db.rag_search(id(9), &[0.0, 0.0, 0.0, 1.0], 5).unwrap();
        assert_eq!(hits[0].chunk_text, "knowledge", "the base is untouched");
        let states = db.attachment_index_states(id(1)).unwrap();
        assert!(
            states.iter().all(|s| s.total.is_none() && s.is_whole()),
            "0.32 recorded no size: {states:?}"
        );
    }

    /// The text two files hold, one under each generation, keeps the current vector;
    /// what only the retired one had waits for `/reindex`, as it did.
    #[test]
    fn the_current_generation_wins_and_the_retired_one_waits() {
        let (_dir, path) = old_db();
        let db = Db::open(&path).unwrap();
        assert_eq!(db.attachment_whole_ids(id(3)).unwrap(), [id(31)]);
        let hits = db
            .attachment_search(id(3), &[0.0, 0.0, 1.0, 0.0], 5)
            .unwrap();
        assert_eq!(hits.len(), 1, "what is usable can be searched: {hits:?}");
        assert_eq!(hits[0].text, "shared by both models");
        assert!(hits[0].distance < 0.001, "by the current model's vector");

        let waiting = db.attachment_rows_to_reembed(10).unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].text, "only under the old model");
    }

    /// An older build makes its tables again whenever it opens the file, and may index
    /// into them. Both are carried over at the next start, and nothing is doubled.
    #[test]
    fn what_an_older_build_wrote_since_is_carried_over_too() {
        let (_dir, path) = old_db();
        drop(Db::open(&path).unwrap());
        let old_tables = "CREATE TABLE attachment_documents (
                 rowid INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, chat_id TEXT NOT NULL,
                 attachment_id TEXT NOT NULL, name TEXT NOT NULL, chunk_text TEXT NOT NULL,
                 created_at TEXT NOT NULL);";
        Connection::open(&path)
            .unwrap()
            .execute_batch(old_tables)
            .unwrap();
        let db = Db::open(&path).unwrap();
        assert_eq!(one::<i64>(&db, "SELECT COUNT(*) FROM fragments"), 5);
        drop(db);

        // A row with no vector, and no generation column: older still.
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(old_tables).unwrap();
        conn.execute(
            "INSERT INTO attachment_documents(id, chat_id, attachment_id, name, chunk_text, created_at)
             VALUES ('x', ?1, ?2, 'late.txt', 'written later', '')",
            params![id(4).to_string(), id(41).to_string()],
        )
        .unwrap();
        drop(conn);
        let db = Db::open(&path).unwrap();
        assert_eq!(db.attachment_whole_ids(id(4)).unwrap(), [id(41)]);
        assert!(db.attachment_indexed_ids(id(4)).unwrap().is_empty());
        assert_eq!(db.attachment_rows_to_reembed(10).unwrap().len(), 2);
    }

    /// The index is derived: one that cannot be read costs the search, not the start —
    /// and nothing of it is half moved.
    #[test]
    fn an_index_that_cannot_be_moved_does_not_stop_the_start() {
        let (_dir, path) = old_db();
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute(
                "UPDATE attachment_documents SET chat_id = X'00' WHERE rowid = 5",
                [],
            )
            .unwrap();
        }
        let db = Db::open(&path).unwrap();
        assert_eq!(one::<i64>(&db, "SELECT COUNT(*) FROM fragments"), 0);
        assert_eq!(
            one::<i64>(&db, "SELECT COUNT(*) FROM attachment_documents"),
            9
        );
        assert!(db.attachment_whole_ids(id(1)).unwrap().is_empty());
    }

    /// Freed pages are given back when they are a good part of the file, and a file
    /// with few is left as it is.
    #[test]
    fn the_file_is_compacted_when_the_move_freed_much_of_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.db");
        let conn = Connection::open(&path).unwrap();
        let size = || std::fs::metadata(&path).unwrap().len();
        conn.execute_batch("CREATE TABLE a (b BLOB); CREATE TABLE c (b BLOB)")
            .unwrap();
        conn.execute("INSERT INTO a VALUES (zeroblob(6000000))", [])
            .unwrap();
        conn.execute("INSERT INTO c VALUES (zeroblob(1000000))", [])
            .unwrap();
        conn.execute("DELETE FROM c", []).unwrap();
        let before = size();
        reclaim(&conn).unwrap();
        assert_eq!(size(), before, "a megabyte is not worth a rewrite");
        conn.execute("DELETE FROM a", []).unwrap();
        reclaim(&conn).unwrap();
        assert!(size() < 100_000, "{}", size());
    }
}
