//! Storage (SQLite) — the semantic index over the files attached to chats
//! (`/file attach`, stage 3 of docs/file-attachments.md). Part of the [`super`]
//! module.
//!
//! **A fragment is stored once** (docs/research/attachment-index-sharing.md): its
//! text and vector are a row of `fragments`, keyed by the hash of the text, and a
//! chat's index — a row of `attachment_index` per attachment — holds references to
//! them (`attachment_fragments`). The same file in two chats, and a file attached
//! again after an edit, share what they have in common: neither the embedder's time
//! nor the space is paid twice.
//!
//! **Not `vec0`.** It sets aside room for 1024 vectors in every partition, and the
//! partition was the chat: 4 MB for each chat with an indexed file, at 1024
//! dimensions. It has no index either — the search is the same walk over the chat's
//! vectors, here through `vec_distance_L2` on an ordinary column.
//!
//! **Isolation**: a search reads the chat's own references, so another chat's text
//! cannot come back, and `k` counts this chat's fragments alone. That is strictly
//! narrower than the `profile_id` isolation invariant (spec §9.5) — a chat belongs
//! to exactly one profile. What the chats share is a function of the text alone.
//!
//! **A fragment lives while an index refers to it**: dropping an index drops its
//! references, and [`Db::fragments_sweep`] removes what nothing refers to. The two
//! are apart because a file attached again drops its old index before the new one is
//! built, and the new one is what the old fragments are wanted for.
//!
//! **Dimensionality is shared with RAG** (`meta.rag_dim`, one per DB): switching
//! the embedding model resets both indexes at once (see [`Db::reset_vectors`]).

use sha2::{Digest, Sha256};

use super::*;

/// What a fragment is known by: the hash of its text.
pub(super) fn fragment_hash(text: &str) -> [u8; 32] {
    Sha256::digest(text.as_bytes()).into()
}

impl Db {
    /// Starts an attachment's index, replacing any it had, and refers it to every
    /// one of `fragments` already stored with a usable vector — whichever chat it
    /// was embedded for. Returns the positions of the rest: what the caller embeds
    /// and hands to [`Self::attachment_index_add`]. The texts must be distinct.
    ///
    /// One step, under one lock: a fragment found here is referred to before
    /// anything else can sweep it away.
    pub fn attachment_index_begin(
        &self,
        chat_id: Uuid,
        attachment_id: Uuid,
        name: &str,
        fragments: &[String],
    ) -> Result<Vec<usize>> {
        let conn = self.conn.lock().unwrap();
        in_savepoint(&conn, || {
            let index_id = upsert_index(&conn, chat_id, attachment_id, name)?;
            conn.execute(
                "DELETE FROM attachment_fragments WHERE index_id = ?1",
                params![index_id],
            )?;
            let generation = current_embed_gen(&conn)?;
            let mut link = conn.prepare(
                "INSERT OR IGNORE INTO attachment_fragments(index_id, fragment_id)
                 SELECT ?1, id FROM fragments
                 WHERE hash = ?2 AND embed_gen = ?3 AND embedding IS NOT NULL",
            )?;
            let mut missing = Vec::new();
            for (i, text) in fragments.iter().enumerate() {
                if link.execute(params![index_id, fragment_hash(text), generation])? == 0 {
                    missing.push(i);
                }
            }
            Ok(missing)
        })
    }

    /// Stores freshly embedded fragments and refers the attachment's index to them.
    /// Stamped with the current embedding generation (see the [`super::embed_gen`]
    /// module), read under the lock we already hold — so an unstamped vector cannot
    /// be written. A fragment stored under a retired generation gets the new vector,
    /// for every chat that holds it.
    ///
    /// `false` — the index is gone: its attachment or its chat was removed while the
    /// caller was embedding. Nothing is written, and there is no reason to go on.
    pub fn attachment_index_add(
        &self,
        chat_id: Uuid,
        attachment_id: Uuid,
        batch: &[(&str, Vec<f32>)],
    ) -> Result<bool> {
        let conn = self.conn.lock().unwrap();
        in_savepoint(&conn, || {
            let Some(index_id) = index_of(&conn, chat_id, attachment_id)? else {
                return Ok(false);
            };
            let generation = current_embed_gen(&conn)?;
            for (text, embedding) in batch {
                ensure_dim(&conn, embedding.len())?;
                let fragment_id: i64 = conn.query_row(
                    "INSERT INTO fragments(hash, chunk_text, embed_gen, embedding)
                     VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(hash) DO UPDATE
                         SET embed_gen = excluded.embed_gen, embedding = excluded.embedding
                     RETURNING id",
                    params![
                        fragment_hash(text),
                        text,
                        generation,
                        bytemuck::cast_slice::<f32, u8>(embedding),
                    ],
                    |r| r.get(0),
                )?;
                link_fragment(&conn, index_id, fragment_id)?;
            }
            Ok(true)
        })
    }

    /// The nearest fragments of one chat's attachments (isolation by `chat_id` —
    /// the search never reaches another conversation's files).
    ///
    /// Fragments from a previous embedding generation are filtered out as belt
    /// and braces: [`Self::attachment_indexed_ids`] is the real gate (the tool
    /// answers "nothing indexed" and the pinned block stops advertising search),
    /// but a vector from another model must never reach a result list even if
    /// some future caller reaches this directly.
    pub fn attachment_search(
        &self,
        chat_id: Uuid,
        query: &[f32],
        k: usize,
    ) -> Result<Vec<AttachmentHit>> {
        let conn = self.conn.lock().unwrap();
        // The nearest are chosen by id, and only their texts are then read.
        let mut stmt = conn.prepare(
            "SELECT i.attachment_id, i.name, f.chunk_text, near.distance
             FROM (SELECT l.index_id, l.fragment_id,
                          vec_distance_L2(f.embedding, ?2) AS distance
                   FROM attachment_index i
                   JOIN attachment_fragments l ON l.index_id = i.id
                   JOIN fragments f ON f.id = l.fragment_id
                   WHERE i.chat_id = ?1 AND f.embed_gen = ?3 AND f.embedding IS NOT NULL
                   ORDER BY distance LIMIT ?4) near
             JOIN attachment_index i ON i.id = near.index_id
             JOIN fragments f ON f.id = near.fragment_id
             ORDER BY near.distance",
        )?;
        let hits = stmt
            .query_map(
                params![
                    chat_id.to_string(),
                    bytemuck::cast_slice::<f32, u8>(query),
                    current_embed_gen(&conn)?,
                    k as i64,
                ],
                |r| {
                    Ok(AttachmentHit {
                        attachment_id: parse_uuid(r.get::<_, String>(0)?),
                        name: r.get(1)?,
                        text: r.get(2)?,
                        distance: r.get(3)?,
                    })
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(hits)
    }

    /// Which of a chat's attachments actually have a **usable** index. Drives two
    /// things: the pinned block only points the model at `attachment_search` for
    /// files it can really search, and the tool can tell "nothing indexed here"
    /// from "no hits".
    ///
    /// Fragments from a previous embedding generation therefore do not count — they
    /// are in another model's vector space, so searching them would return noise.
    /// Reporting them as absent makes a model change degrade into exactly the
    /// state the feature already handles (`attachment_read`, the guaranteed
    /// page-by-page path, is unaffected), with no caller change at all — and the
    /// fragments come back the moment the re-embed job stamps them.
    pub fn attachment_indexed_ids(&self, chat_id: Uuid) -> Result<Vec<Uuid>> {
        let conn = self.conn.lock().unwrap();
        let generation = current_embed_gen(&conn)?;
        attachment_ids(
            &conn,
            "SELECT i.attachment_id FROM attachment_index i
             WHERE i.chat_id = ?1 AND EXISTS (
                 SELECT 1 FROM attachment_fragments l JOIN fragments f ON f.id = l.fragment_id
                 WHERE l.index_id = i.id AND f.embed_gen = ?2)
             ORDER BY i.id",
            params![chat_id.to_string(), generation],
        )
    }

    /// Every attachment of this chat that has **any** fragment in the index,
    /// whatever generation it was written under — the complement of
    /// [`Self::attachment_indexed_ids`], and deliberately a different question.
    ///
    /// "Searchable now" is what a turn needs; "indexed at all" is what the
    /// repair job needs, because the two failures have different fixes. Fragments
    /// of a foreign generation are the re-embed queue's work (the text is
    /// already stored, so they only need new vectors); an attachment with none
    /// at all can only be rebuilt from the chat file, and that is the
    /// backfill's work. Asking the searchable question here would make the two
    /// overlap: the backfill would re-chunk files the re-embed pass is about to
    /// handle, and the queue it was counted into would come up short.
    pub fn attachment_known_ids(&self, chat_id: Uuid) -> Result<Vec<Uuid>> {
        let conn = self.conn.lock().unwrap();
        attachment_ids(
            &conn,
            "SELECT i.attachment_id FROM attachment_index i
             WHERE i.chat_id = ?1 AND EXISTS (
                 SELECT 1 FROM attachment_fragments l WHERE l.index_id = i.id)
             ORDER BY i.id",
            params![chat_id.to_string()],
        )
    }

    /// Drops the indexes of a chat's attachments that are no longer attached
    /// (hygiene after `/file remove` and after re-attaching); with an empty `keep`,
    /// all the chat had. An indexing task still at work on one of them finds its
    /// index gone and stops ([`Self::attachment_index_add`]). Returns how many
    /// indexes were dropped; their fragments wait for [`Self::fragments_sweep`].
    pub fn attachment_prune(&self, chat_id: Uuid, keep: &[Uuid]) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        in_savepoint(&conn, || {
            let victims: Vec<i64> = indexes_of(&conn, chat_id)?
                .into_iter()
                .filter(|(_, attachment, _)| !keep.contains(attachment))
                .map(|(id, _, _)| id)
                .collect();
            for id in &victims {
                conn.execute(
                    "DELETE FROM attachment_fragments WHERE index_id = ?1",
                    params![id],
                )?;
                conn.execute("DELETE FROM attachment_index WHERE id = ?1", params![id])?;
            }
            Ok(victims.len())
        })
    }

    /// Gives the chat `to` — a copy of `from`, with the same attachments — the same
    /// indexes. `skip` names the ones still being built: half an index would look
    /// like a whole one in the copy, which nobody is building. Returns how many were
    /// copied.
    pub fn attachment_index_copy(&self, from: Uuid, to: Uuid, skip: &[Uuid]) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        in_savepoint(&conn, || {
            let mut copied = 0;
            for (id, attachment, name) in indexes_of(&conn, from)? {
                if skip.contains(&attachment) {
                    continue;
                }
                let twin = upsert_index(&conn, to, attachment, &name)?;
                conn.execute(
                    "INSERT OR IGNORE INTO attachment_fragments(index_id, fragment_id)
                     SELECT ?1, fragment_id FROM attachment_fragments WHERE index_id = ?2",
                    params![twin, id],
                )?;
                copied += 1;
            }
            Ok(copied)
        })
    }

    /// Removes the fragments no index refers to. Returns how many.
    pub fn fragments_sweep(&self) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        Ok(conn.execute(
            "DELETE FROM fragments WHERE id IN (
                 SELECT f.id FROM fragments f
                 WHERE NOT EXISTS (
                     SELECT 1 FROM attachment_fragments l WHERE l.fragment_id = f.id))",
            [],
        )?)
    }

    /// One fragment written straight into an attachment's index — what
    /// [`Self::attachment_index_begin`] and [`Self::attachment_index_add`] do for a
    /// whole file, for tests that need a row and not a file.
    #[cfg(test)]
    pub fn attachment_insert(
        &self,
        chat_id: Uuid,
        attachment_id: Uuid,
        name: &str,
        text: &str,
        embedding: Vec<f32>,
    ) -> Result<()> {
        upsert_index(&self.conn.lock().unwrap(), chat_id, attachment_id, name)?;
        self.attachment_index_add(chat_id, attachment_id, &[(text, embedding)])?;
        Ok(())
    }
}

/// The id of an attachment's index, if it has one.
fn index_of(conn: &Connection, chat_id: Uuid, attachment_id: Uuid) -> Result<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM attachment_index WHERE chat_id = ?1 AND attachment_id = ?2",
            params![chat_id.to_string(), attachment_id.to_string()],
            |r| r.get(0),
        )
        .optional()?)
}

/// A chat's indexes: the row, the attachment, its name.
fn indexes_of(conn: &Connection, chat_id: Uuid) -> Result<Vec<(i64, Uuid, String)>> {
    let mut stmt =
        conn.prepare("SELECT id, attachment_id, name FROM attachment_index WHERE chat_id = ?1")?;
    let rows = stmt
        .query_map(params![chat_id.to_string()], |r| {
            Ok((r.get(0)?, parse_uuid(r.get::<_, String>(1)?), r.get(2)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// The attachment's index, made if there is none. Returns its id.
pub(super) fn upsert_index(
    conn: &Connection,
    chat_id: Uuid,
    attachment_id: Uuid,
    name: &str,
) -> Result<i64> {
    Ok(conn.query_row(
        "INSERT INTO attachment_index(chat_id, attachment_id, name) VALUES (?1, ?2, ?3)
         ON CONFLICT(chat_id, attachment_id) DO UPDATE SET name = excluded.name
         RETURNING id",
        params![chat_id.to_string(), attachment_id.to_string(), name],
        |r| r.get(0),
    )?)
}

/// Refers an index to a fragment; a second time is the same as once.
pub(super) fn link_fragment(conn: &Connection, index_id: i64, fragment_id: i64) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO attachment_fragments(index_id, fragment_id) VALUES (?1, ?2)",
        params![index_id, fragment_id],
    )?;
    Ok(())
}

/// A query's only column as attachment ids.
fn attachment_ids(
    conn: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<Uuid>> {
    let mut stmt = conn.prepare(sql)?;
    let ids = stmt
        .query_map(params, |r| Ok(parse_uuid(r.get::<_, String>(0)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Db {
        Db::open_in_memory().unwrap()
    }

    /// The two questions the repair paths ask, and why they are two: after a
    /// model change the rows are still there (so the file is *known*) but none
    /// is searchable (so it is not *indexed*). Answering the same for both would
    /// send the `/reindex` backfill to re-chunk a file the re-embed queue is
    /// already holding.
    #[test]
    fn known_and_indexed_diverge_once_a_generation_is_retired() {
        let db = db();
        let (chat, att) = (Uuid::new_v4(), Uuid::new_v4());
        db.attachment_insert(chat, att, "a.txt", "A", vec![1.0, 0.0, 0.0, 0.0])
            .unwrap();
        assert_eq!(db.attachment_known_ids(chat).unwrap(), vec![att]);
        assert_eq!(db.attachment_indexed_ids(chat).unwrap(), vec![att]);

        db.bump_embed_generation().unwrap();
        assert_eq!(
            db.attachment_known_ids(chat).unwrap(),
            vec![att],
            "the rows and their text are still there"
        );
        assert!(
            db.attachment_indexed_ids(chat).unwrap().is_empty(),
            "but none of them can answer a query"
        );

        // A chat that never had an attachment answers empty to both.
        let other = Uuid::new_v4();
        assert!(db.attachment_known_ids(other).unwrap().is_empty());
    }

    #[test]
    fn attachment_knn_respects_chat_isolation() {
        let db = db();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let (att_a, att_b) = (Uuid::new_v4(), Uuid::new_v4());
        // Chat B holds a vector identical to the query — it must not leak into A.
        db.attachment_insert(b, att_b, "b.txt", "B", vec![1.0, 0.0, 0.0, 0.0])
            .unwrap();
        db.attachment_insert(a, att_a, "a.txt", "A near", vec![0.9, 0.1, 0.0, 0.0])
            .unwrap();
        db.attachment_insert(a, att_a, "a.txt", "A far", vec![0.0, 0.0, 1.0, 0.0])
            .unwrap();

        let hits = db.attachment_search(a, &[1.0, 0.0, 0.0, 0.0], 5).unwrap();
        assert_eq!(hits.len(), 2, "only chat A's fragments");
        assert_eq!(hits[0].text, "A near");
        assert_eq!(hits[0].name, "a.txt");
        assert_eq!(hits[0].attachment_id, att_a);
        assert_eq!(hits[1].text, "A far");
    }

    #[test]
    fn search_is_empty_before_any_insert() {
        let db = db();
        assert!(
            db.attachment_search(Uuid::new_v4(), &[1.0, 0.0], 5)
                .unwrap()
                .is_empty()
        );
        assert!(
            db.attachment_indexed_ids(Uuid::new_v4())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn delete_and_prune_scope_to_one_chat() {
        let db = db();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let (one, two) = (Uuid::new_v4(), Uuid::new_v4());
        db.attachment_insert(a, one, "1.txt", "x", vec![1.0, 0.0])
            .unwrap();
        db.attachment_insert(a, two, "2.txt", "y", vec![0.0, 1.0])
            .unwrap();
        // The same attachment id in another chat must survive (isolation).
        db.attachment_insert(b, one, "1.txt", "z", vec![1.0, 1.0])
            .unwrap();

        assert_eq!(db.attachment_prune(a, &[two]).unwrap(), 1);
        assert_eq!(db.attachment_indexed_ids(a).unwrap(), vec![two]);
        assert_eq!(db.attachment_indexed_ids(b).unwrap(), vec![one]);
        // And search no longer returns its fragments.
        let hits = db.attachment_search(a, &[1.0, 0.0], 5).unwrap();
        assert!(hits.iter().all(|h| h.attachment_id == two));

        // Pruning keeps only what is still attached.
        assert_eq!(
            db.attachment_prune(a, &[two]).unwrap(),
            0,
            "nothing to drop"
        );
        assert_eq!(db.attachment_prune(a, &[]).unwrap(), 1);
        assert!(db.attachment_indexed_ids(a).unwrap().is_empty());
        assert_eq!(db.attachment_indexed_ids(b).unwrap(), vec![one]);
    }

    fn texts(list: &[&str]) -> Vec<String> {
        list.iter().map(|t| t.to_string()).collect()
    }

    fn count(db: &Db, table: &str) -> i64 {
        let conn = db.conn.lock().unwrap();
        conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    /// Indexes a whole file, answering for the embedder; returns how many of its
    /// fragments had to be embedded.
    fn index(db: &Db, chat: Uuid, att: Uuid, list: &[&str]) -> usize {
        let all = texts(list);
        let missing = db.attachment_index_begin(chat, att, "a.txt", &all).unwrap();
        let batch: Vec<(&str, Vec<f32>)> = missing
            .iter()
            .map(|i| (all[*i].as_str(), vec![1.0, *i as f32]))
            .collect();
        assert!(db.attachment_index_add(chat, att, &batch).unwrap());
        missing.len()
    }

    /// The whole point: the second chat embeds nothing and stores nothing, and each
    /// of the two still finds the text as its own file's.
    #[test]
    fn a_file_in_a_second_chat_is_stored_once_and_found_in_both() {
        let db = db();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let (in_a, in_b) = (Uuid::new_v4(), Uuid::new_v4());
        assert_eq!(index(&db, a, in_a, &["one", "two", "three"]), 3);
        assert_eq!(
            index(&db, b, in_b, &["one", "two", "three"]),
            0,
            "nothing is left to embed"
        );
        assert_eq!(count(&db, "fragments"), 3);

        for (chat, att) in [(a, in_a), (b, in_b)] {
            let hits = db.attachment_search(chat, &[1.0, 1.0], 5).unwrap();
            assert_eq!(hits.len(), 3);
            assert_eq!(hits[0].text, "two");
            assert!(hits.iter().all(|h| h.attachment_id == att));
        }
    }

    /// An edit costs the fragments it changed, and its order in the file is kept.
    #[test]
    fn an_edited_file_embeds_only_what_changed() {
        let db = db();
        let (chat, old, new) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        index(&db, chat, old, &["one", "two", "three"]);
        let missing = db
            .attachment_index_begin(chat, new, "a.txt", &texts(&["zero", "one", "TWO", "three"]))
            .unwrap();
        assert_eq!(missing, vec![0, 2]);
    }

    /// A fragment outlives the first index that made it and goes with the last one.
    #[test]
    fn a_fragment_is_swept_with_the_last_index_that_refers_to_it() {
        let db = db();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let (in_a, in_b) = (Uuid::new_v4(), Uuid::new_v4());
        index(&db, a, in_a, &["shared", "a alone"]);
        index(&db, b, in_b, &["shared"]);

        db.attachment_prune(a, &[]).unwrap();
        assert_eq!(count(&db, "fragments"), 2, "pruning alone keeps them");
        assert_eq!(db.fragments_sweep().unwrap(), 1, "the one nobody else has");
        assert_eq!(
            db.attachment_search(b, &[1.0, 0.0], 5).unwrap()[0].text,
            "shared"
        );

        db.attachment_prune(b, &[]).unwrap();
        assert_eq!(db.fragments_sweep().unwrap(), 1);
        for table in ["fragments", "attachment_index", "attachment_fragments"] {
            assert_eq!(count(&db, table), 0, "{table} is left empty");
        }
    }

    /// A file attached again drops its old index first; until the sweep, the new one
    /// finds every fragment of it.
    #[test]
    fn an_index_begun_before_the_sweep_takes_the_fragments_of_the_one_it_replaces() {
        let db = db();
        let (chat, old, new) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        index(&db, chat, old, &["one", "two"]);
        db.attachment_prune(chat, &[new]).unwrap();
        assert_eq!(index(&db, chat, new, &["one", "two"]), 0);
        assert_eq!(db.fragments_sweep().unwrap(), 0);
        assert_eq!(db.attachment_indexed_ids(chat).unwrap(), vec![new]);
    }

    /// The attachment was removed while its fragments were being embedded.
    #[test]
    fn nothing_is_written_for_an_index_that_is_gone() {
        let db = db();
        let (chat, att) = (Uuid::new_v4(), Uuid::new_v4());
        let all = texts(&["one"]);
        db.attachment_index_begin(chat, att, "a.txt", &all).unwrap();
        db.attachment_prune(chat, &[]).unwrap();
        assert!(
            !db.attachment_index_add(chat, att, &[("one", vec![1.0, 0.0])])
                .unwrap()
        );
        assert_eq!(count(&db, "fragments"), 0);
    }

    /// A vector of a retired model is not taken for a usable one, and the new one
    /// that replaces it serves every chat that holds the text.
    #[test]
    fn a_retired_fragment_is_embedded_again_for_every_chat() {
        let db = db();
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let (in_a, in_b) = (Uuid::new_v4(), Uuid::new_v4());
        index(&db, a, in_a, &["one"]);
        db.bump_embed_generation().unwrap();
        assert!(db.attachment_indexed_ids(a).unwrap().is_empty());

        assert_eq!(index(&db, b, in_b, &["one"]), 1, "not a usable vector");
        assert_eq!(count(&db, "fragments"), 1);
        assert_eq!(db.attachment_indexed_ids(a).unwrap(), vec![in_a]);
    }

    /// A batch is whole or not there, and a refused one names the dimensionality.
    #[test]
    fn a_batch_of_the_wrong_size_writes_nothing() {
        let db = db();
        let (chat, att) = (Uuid::new_v4(), Uuid::new_v4());
        index(&db, chat, att, &["one"]);
        let refused = db.attachment_index_add(
            chat,
            att,
            &[("two", vec![1.0, 0.0]), ("three", vec![1.0, 0.0, 0.0])],
        );
        assert!(refused.unwrap_err().to_string().contains("dim"));
        assert_eq!(count(&db, "fragments"), 1);
    }

    #[test]
    fn a_copied_chat_has_the_indexes_but_for_the_ones_being_built() {
        let db = db();
        let (chat, copy) = (Uuid::new_v4(), Uuid::new_v4());
        let (whole, half) = (Uuid::new_v4(), Uuid::new_v4());
        index(&db, chat, whole, &["one", "two"]);
        index(&db, chat, half, &["three"]);

        assert_eq!(db.attachment_index_copy(chat, copy, &[half]).unwrap(), 1);
        assert_eq!(db.attachment_known_ids(copy).unwrap(), vec![whole]);
        assert_eq!(db.attachment_search(copy, &[1.0, 0.0], 5).unwrap().len(), 2);
        assert_eq!(count(&db, "fragments"), 3, "the texts are not copied");

        // The copy is a chat of its own: what the first loses, it keeps.
        db.attachment_prune(chat, &[]).unwrap();
        db.fragments_sweep().unwrap();
        assert_eq!(db.attachment_search(copy, &[1.0, 0.0], 5).unwrap().len(), 2);
    }

    #[test]
    fn reindexing_an_attachment_replaces_its_fragments() {
        let db = db();
        let (chat, att) = (Uuid::new_v4(), Uuid::new_v4());
        index(&db, chat, att, &["старый текст"]);
        index(&db, chat, att, &["новый текст"]);
        let hits = db.attachment_search(chat, &[1.0, 0.0], 5).unwrap();
        assert_eq!(hits.len(), 1, "nothing left of the previous run");
        assert_eq!(hits[0].text, "новый текст");
    }

    #[test]
    fn dimension_is_shared_with_rag_and_reset_clears_both() {
        let db = db();
        let chat = Uuid::new_v4();
        let profile = Uuid::new_v4();
        // Indexing an attachment registers the shared dimension...
        db.attachment_insert(chat, Uuid::new_v4(), "a.txt", "x", vec![1.0, 0.0])
            .unwrap();
        assert_eq!(db.rag_dimension().unwrap(), Some(2));
        // ...so a RAG document of a different dimensionality is refused (the same
        // guard as the other way round) — a model change goes through /rag rebuild.
        assert!(
            db.rag_insert(&crate::entities::rag::RagDocument::new(
                profile,
                "s",
                "t",
                vec![0.0, 1.0, 0.0]
            ))
            .is_err()
        );
        // A document of the matching dimensionality is fine — both indexes coexist.
        db.rag_insert(&crate::entities::rag::RagDocument::new(
            profile,
            "s",
            "t",
            vec![0.0, 1.0],
        ))
        .unwrap();

        // The reset drops the base's vectors and the attachments' fragments whole.
        assert_eq!(db.reset_vectors().unwrap(), 1, "attachment chunks dropped");
        assert_eq!(db.rag_dimension().unwrap(), None);
        assert!(db.attachment_indexed_ids(chat).unwrap().is_empty());
        assert!(
            db.attachment_search(chat, &[1.0, 0.0], 5)
                .unwrap()
                .is_empty()
        );
        // The new dimensionality is now free to be registered by either index.
        db.attachment_insert(chat, Uuid::new_v4(), "a.txt", "x", vec![1.0, 0.0, 0.0])
            .unwrap();
        assert_eq!(db.rag_dimension().unwrap(), Some(3));
    }

    #[test]
    fn rag_search_survives_a_dimension_registered_by_attachments_only() {
        // Regression: the RAG reader used to bail out on "no recorded dimension".
        // With a shared `meta.rag_dim` the dimension can be registered while
        // `rag_vectors` does not exist yet — the reader must check the table.
        let db = db();
        db.attachment_insert(Uuid::new_v4(), Uuid::new_v4(), "a.txt", "x", vec![1.0, 0.0])
            .unwrap();
        assert!(
            db.rag_search(Uuid::new_v4(), &[1.0, 0.0], 5)
                .unwrap()
                .is_empty()
        );
    }
}
