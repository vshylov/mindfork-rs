//! Orchestrator tests — chat file attachments (`/file attach|remove|list`).
//! Part of the [`super`] module (fixtures in mod.rs).
//! See docs/file-attachments.md.

use super::*;
use crate::app::events::FileProgress;
use crate::entities::attachment::AttachMode;
use crate::shared::api::EmbedRole;
use crate::shared::config::AttachmentSettings;
use tokio_util::sync::CancellationToken;

/// Writes a file into the orchestrator's temp directory and returns its path as
/// a string (as the user would type it).
fn write_file(dir: &tempfile::TempDir, name: &str, body: &str) -> String {
    let path = dir.path().join(name);
    std::fs::write(&path, body).unwrap();
    path.to_string_lossy().into_owned()
}

/// Waits for the `Attached` outcome of a `/file attach` (reading runs in a
/// background task, so the reply is asynchronous).
async fn wait_attached(
    rx: &mut UnboundedReceiver<AppEvent>,
) -> crate::entities::attachment::AttachmentInfo {
    let ev = wait_for(rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Attached { .. }))
    })
    .await
    .expect("an Attached event");
    match ev {
        AppEvent::FileProgress(FileProgress::Attached { info, .. }) => info,
        _ => unreachable!(),
    }
}

#[tokio::test]
async fn attached_file_reaches_the_model_and_persists_in_the_chat() {
    let backend = CapturingBackend::new();
    // Titling off: the automatic title request would overwrite `backend.last`.
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend.clone()), no_auto_cfg());
    let path = write_file(&dir, "notes.md", "секретное число 4242");

    cmd_tx
        .send(AppCommand::FileAttach { path: path.clone() })
        .unwrap();
    let info = wait_attached(&mut evt_rx).await;
    assert_eq!(info.name, "notes.md");
    assert_eq!(info.mode, AttachMode::Inline, "a small file is inlined");

    // The next turn carries the file's text in the system prompt, and the
    // conversation itself stays clean.
    cmd_tx
        .send(AppCommand::SendMessage("что в файле?".into()))
        .unwrap();
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    let req = backend.last_request();
    let system = req.system.expect("a system prompt");
    assert!(system.contains("секретное число 4242"), "{system}");
    assert!(system.contains("notes.md"), "{system}");
    assert_eq!(req.messages.len(), 1, "the file isn't a message");

    // It is persisted: the chat file on disk carries the snapshot.
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    let chats = crate::shared::storage::Storage::open(Paths::with_root(dir.path()))
        .unwrap()
        .json()
        .load_chats()
        .unwrap();
    let saved = &chats[0].attachments;
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].name, "notes.md");
    assert!(saved[0].text.contains("4242"));
}

#[tokio::test]
async fn removing_an_attachment_takes_it_out_of_the_request() {
    let backend = CapturingBackend::new();
    let (dir, cmd_tx, mut evt_rx, _handle) = spawn_orch(Some(backend.clone()));
    let path = write_file(&dir, "secret.txt", "содержимое-маркер");

    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    wait_attached(&mut evt_rx).await;
    cmd_tx
        .send(AppCommand::FileRemove {
            target: "secret.txt".into(),
        })
        .unwrap();
    wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Removed { .. }))
    })
    .await
    .unwrap();

    cmd_tx
        .send(AppCommand::SendMessage("привет".into()))
        .unwrap();
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    let req = backend.last_request();
    let system = req.system.unwrap_or_default();
    assert!(
        !system.contains("содержимое-маркер"),
        "/file remove must take the text out of what the model sees: {system}"
    );
}

#[tokio::test]
async fn a_file_over_the_budget_is_attached_by_reference_not_refused() {
    let config = AppConfig {
        attachments: AttachmentSettings {
            max_file_tokens: 10, // ≈40 bytes
            excerpt_tokens: 5,
            ..Default::default()
        },
        ..Default::default()
    };
    let (dir, cmd_tx, mut evt_rx, _handle) = spawn_orch_cfg(None, config);
    let body = "начало файла ".to_string() + &"наполнитель ".repeat(50);
    let path = write_file(&dir, "big.txt", &body);

    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    let info = wait_attached(&mut evt_rx).await;
    assert_eq!(
        info.mode,
        AttachMode::ByReference,
        "a file over the budget switches mode instead of being refused"
    );

    // It is listed and addressable by `#N`.
    cmd_tx.send(AppCommand::FileList).unwrap();
    let ev = wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Listed { .. }))
    })
    .await
    .unwrap();
    match ev {
        AppEvent::FileProgress(FileProgress::Listed { items, .. }) => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].name, "big.txt");
        }
        _ => unreachable!(),
    }
    cmd_tx
        .send(AppCommand::FileRemove {
            target: "#1".into(),
        })
        .unwrap();
    wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Removed { .. }))
    })
    .await
    .unwrap();
}

/// A name two attachments share (docs/research/remove-by-shared-name.md §3):
/// `a/notes.md` and `b/notes.md` were listed alike, and `/file remove notes.md` took the
/// first without saying which. Now the name removes nothing and the refusal names both
/// by `#N` and path; `#2` removes exactly the second, and its note names the source.
#[tokio::test]
async fn a_name_two_attachments_share_removes_nothing_and_names_both() {
    let backend = CapturingBackend::new();
    let (dir, cmd_tx, mut evt_rx, _handle) = spawn_orch_cfg(Some(backend.clone()), no_auto_cfg());
    for folder in ["a", "b"] {
        std::fs::create_dir_all(dir.path().join(folder)).unwrap();
        let path = write_file(
            &dir,
            &format!("{folder}/notes.md"),
            &format!("marker-from-{folder}"),
        );
        cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
        wait_attached(&mut evt_rx).await;
    }
    let is_listed = |e: &AppEvent| matches!(e, AppEvent::FileProgress(FileProgress::Listed { .. }));
    let listed = |ev: Option<AppEvent>| match ev {
        Some(AppEvent::FileProgress(FileProgress::Listed { items, .. })) => items,
        other => panic!("not a listing: {other:?}"),
    };
    let outcome = |e: &AppEvent| {
        matches!(
            e,
            AppEvent::FileProgress(FileProgress::Removed { .. } | FileProgress::Failed(_))
        )
    };
    cmd_tx.send(AppCommand::FileList).unwrap();
    let items = listed(wait_for(&mut evt_rx, is_listed).await);
    let sources: Vec<String> = items.iter().map(|i| i.source.clone()).collect();
    assert_eq!(sources.len(), 2);

    cmd_tx
        .send(AppCommand::FileRemove {
            target: "notes.md".into(),
        })
        .unwrap();
    match wait_for(&mut evt_rx, outcome).await {
        Some(AppEvent::FileProgress(FileProgress::Failed(msg))) => {
            assert!(msg.contains(&format!("#1 {}", sources[0])), "{msg}");
            assert!(msg.contains(&format!("#2 {}", sources[1])), "{msg}");
        }
        other => panic!("a shared name removed something: {other:?}"),
    }
    cmd_tx.send(AppCommand::FileList).unwrap();
    assert_eq!(
        listed(wait_for(&mut evt_rx, is_listed).await).len(),
        2,
        "nothing was removed"
    );

    cmd_tx
        .send(AppCommand::FileRemove {
            target: "#2".into(),
        })
        .unwrap();
    match wait_for(&mut evt_rx, outcome).await {
        Some(AppEvent::FileProgress(FileProgress::Removed { name, source })) => {
            assert_eq!(name, "notes.md");
            assert_eq!(
                source.as_deref(),
                Some(sources[1].as_str()),
                "the note says which one went"
            );
        }
        other => panic!("#2 was not removed: {other:?}"),
    }
    cmd_tx.send(AppCommand::SendMessage("hi".into())).unwrap();
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    let system = backend.last_request().system.unwrap_or_default();
    assert!(
        system.contains("marker-from-a") && !system.contains("marker-from-b"),
        "exactly the second file left the request: {system}"
    );

    // One `notes.md` is left: the name reaches it alone, and the note needs no source.
    cmd_tx
        .send(AppCommand::FileRemove {
            target: "notes.md".into(),
        })
        .unwrap();
    match wait_for(&mut evt_rx, outcome).await {
        Some(AppEvent::FileProgress(FileProgress::Removed { source, .. })) => {
            assert_eq!(source, None)
        }
        other => panic!("the last notes.md was not removed: {other:?}"),
    }
}

#[tokio::test]
async fn reattaching_the_same_file_replaces_the_previous_snapshot() {
    let (dir, cmd_tx, mut evt_rx, _handle) = spawn_orch(None);
    let path = write_file(&dir, "draft.txt", "первая версия");
    cmd_tx
        .send(AppCommand::FileAttach { path: path.clone() })
        .unwrap();
    wait_attached(&mut evt_rx).await;

    std::fs::write(dir.path().join("draft.txt"), "вторая версия, длиннее").unwrap();
    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    wait_attached(&mut evt_rx).await;

    cmd_tx.send(AppCommand::FileList).unwrap();
    let ev = wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Listed { .. }))
    })
    .await
    .unwrap();
    match ev {
        AppEvent::FileProgress(FileProgress::Listed { items, .. }) => {
            assert_eq!(items.len(), 1, "no duplicate entry for the same file");
        }
        _ => unreachable!(),
    }
}

/// The turn snapshot must carry the chat's attachments, otherwise
/// `attachment_read` would see nothing (the tool can't reach `Chat` — the
/// orchestrator owns it).
#[tokio::test]
async fn attachment_read_sees_the_chat_files_through_the_turn_snapshot() {
    use crate::features::tools::attachment::{ATTACHMENT_READ_ID, AttachmentRead};
    use crate::features::tools::{Tool, ToolParams, TurnInfo};

    let (dir, mut orch) = bare_orch();
    let profile = Profile::new("P", "sys");
    let mut chat = Chat::from_profile(&profile, "t");
    let body = "страница один и её содержимое\n".repeat(20);
    chat.attachments
        .push(crate::entities::attachment::Attachment::new(
            "doc.txt",
            "/tmp/doc.txt",
            body.clone(),
            body.len(),
            AttachMode::ByReference,
        ));
    let chat_id = chat.id;
    orch.profiles.push(profile.clone());
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);

    // The same snapshot `start_generation` builds for the turn.
    let chat = orch.chats.iter().find(|c| c.id == chat_id).unwrap();
    let ctx = crate::features::tools::ToolContext::new(
        orch.tool_deps(Arc::new(MockBackend::scripted(vec![]))),
        ToolParams::from_config(&orch.config),
        TurnInfo {
            profile_id: profile.id,
            chat_id,
            system_message: chat.system_message.clone(),
            effective_sampling: Default::default(),
            user_times: crate::features::tools::UserMessageTimes::default(),
            attachments: Arc::from(chat.attachments.clone()),
            workspace: chat.workspace.clone(),
            workspace_journal: None,
            files_dir: None,
            files: Arc::from(Vec::new()),
            inputs: Arc::from(Vec::new()),
            images: Arc::from(Vec::new()),
            stages_files: false,
            history: None,
            branches: None,
            branch_reader: false,
            branch_search: false,
            other_chats: Arc::from(Vec::new()),
            lang: crate::shared::i18n::Lang::Ru,
            cancel: tokio_util::sync::CancellationToken::new(),
            model_name: None,
            engine_mode: Default::default(),
            sessions: None,
            silent_lane: false,
        },
    );

    let out = AttachmentRead
        .invoke(&ctx, serde_json::json!({"name": "doc.txt", "page": 1}))
        .await
        .unwrap()
        .result;
    assert!(out.contains("страница один"), "{out}");
    // And the tool is actually registered under its wire name.
    assert!(orch.registry.get(ATTACHMENT_READ_ID).is_some());
    drop(dir);
}

// ---------- the chat-scoped semantic index (stage 3) ----------

/// A config whose budget forces a by-reference attachment and chunks the text
/// finely enough that a short fixture yields several fragments.
fn indexing_config() -> AppConfig {
    AppConfig {
        attachments: AttachmentSettings {
            max_file_tokens: 10, // ≈40 bytes → anything real goes by reference
            excerpt_tokens: 5,
            ..Default::default()
        },
        rag: crate::shared::config::RagSettings {
            chunk_target_chars: 60,
            chunk_overlap_chars: 10,
            chunk_max_chars: 120,
        },
        ..Default::default()
    }
}

/// Waits for the outcome of background indexing: `Ok(chunks)` when the index was
/// built, `Err(reason)` when it was skipped.
async fn wait_indexed(rx: &mut UnboundedReceiver<AppEvent>) -> Result<usize, String> {
    let ev = wait_for(rx, |e| {
        matches!(
            e,
            AppEvent::FileProgress(FileProgress::Indexed { .. })
                | AppEvent::FileProgress(FileProgress::IndexSkipped { .. })
        )
    })
    .await
    .expect("an indexing outcome");
    match ev {
        AppEvent::FileProgress(FileProgress::Indexed { chunks, .. }) => Ok(chunks),
        AppEvent::FileProgress(FileProgress::IndexSkipped { reason, .. }) => Err(reason),
        _ => unreachable!(),
    }
}

#[tokio::test]
async fn a_by_reference_file_is_indexed_and_searchable_within_the_chat() {
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(None, indexing_config());
    // A distinctive fragment in the middle: it is past the excerpt, so only the
    // index (or page reading) can reach it.
    let body = format!(
        "{}\nрецепт борща со свёклой и капустой\n{}",
        "наполнитель наполнитель ".repeat(20),
        "прочий текст прочий текст ".repeat(20)
    );
    let path = write_file(&dir, "book.txt", &body);

    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    let info = wait_attached(&mut evt_rx).await;
    assert_eq!(info.mode, AttachMode::ByReference);
    let chunks = wait_indexed(&mut evt_rx).await.expect("an index was built");
    assert!(chunks > 1, "the fixture must produce several fragments");

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    let storage = crate::shared::storage::Storage::open(Paths::with_root(dir.path())).unwrap();
    let chat = &storage.json().load_chats().unwrap()[0];
    let attachment = &chat.attachments[0];
    assert_eq!(
        storage.db().attachment_indexed_ids(chat.id).unwrap(),
        vec![attachment.id]
    );
    // And the index actually answers by meaning (the same deterministic embedder
    // the orchestrator used).
    let embedder = crate::shared::api::mock::MockEmbedder::new(16);
    let query = embedder
        .embed(vec!["борщ со свёклой".into()], EmbedRole::Passage)
        .await
        .unwrap()
        .remove(0);
    let hits = storage.db().attachment_search(chat.id, &query, 3).unwrap();
    assert!(
        hits.iter().any(|h| h.text.contains("рецепт борща")),
        "the index must find the fragment: {hits:?}"
    );
    // Another chat sees nothing of it (chat scoping, fork F11).
    assert!(
        storage
            .db()
            .attachment_search(Uuid::new_v4(), &query, 3)
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn an_inline_file_is_not_indexed() {
    // Fork F13: an inline file is already in the prompt in full — indexing it
    // would only return duplicates of what the model can see.
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch(None);
    let path = write_file(&dir, "small.txt", "короткая заметка");
    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    assert_eq!(wait_attached(&mut evt_rx).await.mode, AttachMode::Inline);

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    let storage = crate::shared::storage::Storage::open(Paths::with_root(dir.path())).unwrap();
    let chat = &storage.json().load_chats().unwrap()[0];
    assert!(
        storage
            .db()
            .attachment_indexed_ids(chat.id)
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn removing_an_attachment_drops_its_index() {
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(None, indexing_config());
    let path = write_file(&dir, "book.txt", &"текст документа ".repeat(40));
    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    wait_attached(&mut evt_rx).await;
    wait_indexed(&mut evt_rx).await.expect("an index was built");

    cmd_tx
        .send(AppCommand::FileRemove {
            target: "book.txt".into(),
        })
        .unwrap();
    wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Removed { .. }))
    })
    .await
    .unwrap();

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    let storage = crate::shared::storage::Storage::open(Paths::with_root(dir.path())).unwrap();
    let chat = &storage.json().load_chats().unwrap()[0];
    assert!(
        storage
            .db()
            .attachment_indexed_ids(chat.id)
            .unwrap()
            .is_empty(),
        "the removed file's fragments must go with it"
    );
}

#[tokio::test]
async fn attaching_a_missing_file_reports_an_error() {
    let (dir, cmd_tx, mut evt_rx, _handle) = spawn_orch(None);
    let path = dir.path().join("nope.txt").to_string_lossy().into_owned();
    cmd_tx.send(AppCommand::FileAttach { path }).unwrap();
    let ev = wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::Failed(_)))
    })
    .await
    .unwrap();
    match ev {
        AppEvent::FileProgress(FileProgress::Failed(msg)) => assert!(!msg.is_empty()),
        _ => unreachable!(),
    }
}

// ---------- an attachment produced by a tool (spec §9.9, docs/history/youtube-transcript.md) ----------

/// Builds the turn snapshot `start_generation` builds, for a chat that already
/// holds `attachments`.
pub(super) fn turn_ctx(
    orch: &Orchestrator,
    profile_id: Uuid,
    chat_id: Uuid,
    attachments: Vec<crate::entities::attachment::Attachment>,
) -> crate::features::tools::ToolContext {
    use crate::features::tools::{ToolParams, TurnInfo};
    crate::features::tools::ToolContext::new(
        orch.tool_deps(Arc::new(MockBackend::scripted(vec![]))),
        ToolParams::from_config(&orch.config),
        TurnInfo {
            profile_id,
            chat_id,
            system_message: String::new(),
            effective_sampling: Default::default(),
            user_times: crate::features::tools::UserMessageTimes::default(),
            attachments: Arc::from(attachments),
            workspace: None,
            workspace_journal: None,
            files_dir: None,
            files: Arc::from(Vec::new()),
            inputs: Arc::from(Vec::new()),
            images: Arc::from(Vec::new()),
            stages_files: false,
            history: None,
            branches: None,
            branch_reader: false,
            branch_search: false,
            other_chats: Arc::from(Vec::new()),
            lang: crate::shared::i18n::Lang::Ru,
            cancel: CancellationToken::new(),
            model_name: None,
            engine_mode: Default::default(),
            sessions: None,
            silent_lane: false,
        },
    )
}

fn made_up_attachment(
    name: &str,
    source: &str,
    text: &str,
) -> crate::entities::attachment::Attachment {
    crate::entities::attachment::Attachment::new(
        name,
        source,
        text.to_string(),
        text.len(),
        AttachMode::ByReference,
    )
}

/// **The hole this stage exists to close.** Effects are applied to `Chat` only
/// when the whole turn ends, while `ToolContext.attachments` is a turn snapshot —
/// so without the loop mirroring the effect, a tool that says "attached as X, use
/// attachment_read" would be issuing an instruction its own turn cannot carry
/// out. The assertion is therefore the behaviour, not the field: the tool that
/// the result points the model at must find the file in the **next round**.
#[tokio::test]
async fn an_attachment_from_a_tool_is_readable_in_the_next_round_of_the_same_turn() {
    use crate::features::tools::Tool;
    use crate::features::tools::attachment::AttachmentRead;

    let (_d, orch) = bare_orch();
    let body = "расшифровка речи, строка за строкой\n".repeat(20);
    let attachment = made_up_attachment("видео — расшифровка.txt", "youtube:abc#transcript", &body);
    let effects = vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
        attachment.clone(),
    ))];

    let mut ctx = turn_ctx(&orch, Uuid::new_v4(), Uuid::new_v4(), vec![]);
    // Before the round's effects are mirrored the file does not exist yet…
    let before = AttachmentRead
        .invoke(&ctx, serde_json::json!({"name": attachment.name}))
        .await
        .unwrap()
        .result;
    assert!(!before.contains("строка за строкой"), "{before}");

    super::super::generation::sync_attachments(&mut ctx, &effects);

    // …and after them the very next round can read it.
    let after = AttachmentRead
        .invoke(
            &ctx,
            serde_json::json!({"name": attachment.name, "page": 1}),
        )
        .await
        .unwrap()
        .result;
    assert!(
        after.contains("строка за строкой"),
        "the next round must see the attachment: {after}"
    );

    // Mirroring twice (two rounds carrying the same accumulated effect list)
    // must not duplicate it — the effects vector is cumulative, not per round.
    // It is reported as new once, however many rounds pass — what the loop starts
    // the file's index on (docs/research/attachment-birth-turn.md G2).
    assert!(super::super::generation::sync_attachments(&mut ctx, &effects).is_empty());
    assert_eq!(ctx.attachments.len(), 1);
}

/// Stage 2 of docs/research/attachment-birth-turn.md, end to end through the loop's
/// own two steps: the round that attached the page mirrors it and starts its index
/// (G2), and a search in the next round waits for that index and answers from it
/// (G1) — where stage 1 could only say the file was not indexed yet.
#[tokio::test]
async fn a_search_in_the_birth_turn_waits_for_the_index_the_round_started() {
    use crate::features::tools::Tool;
    use crate::features::tools::attachment::AttachmentSearch;

    let (_d, orch, mut rx) = bare_orch_rx();
    let body = "страница спецификации, строка за строкой\n".repeat(20);
    let attachment = made_up_attachment("spec.md", "https://example.com/spec.md", &body);
    let effects = vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
        attachment.clone(),
    ))];
    let mut ctx = turn_ctx(&orch, Uuid::new_v4(), Uuid::new_v4(), vec![]);
    let fresh = super::super::generation::sync_attachments(&mut ctx, &effects);
    assert_eq!(fresh, vec![attachment.id]);
    super::super::generation::start_attachment_indexes(
        &ctx,
        &fresh,
        orch.ui_locale(),
        &orch.evt_tx,
    );
    // Claimed once: the parent mirroring a sub-agent's attachment, or the landing,
    // finds it taken.
    assert!(!ctx.index_board.begin(attachment.id, false));

    let out = AttachmentSearch
        .invoke(&ctx, serde_json::json!({"query": "страница спецификации"}))
        .await
        .unwrap()
        .result;
    let (found, _) = ctx
        .loc
        .t("tool.attachment_search.result.header")
        .split_once("{n}")
        .unwrap();
    assert!(out.starts_with(found), "{out}");
    assert!(out.contains("строка за строкой"), "{out}");

    // The attachment has not landed, so its note is held (G3): the banner ends,
    // nothing is written into the feed mid-reply.
    let mut ended = false;
    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::FileProgress(FileProgress::IndexEnded { .. }) => ended = true,
            AppEvent::FileProgress(FileProgress::Indexed { .. }) => {
                panic!("the note must wait for the attachment to land")
            }
            _ => {}
        }
    }
    assert!(ended, "the banner must come down when the index is done");
}

/// G3 at the landing: the index a round started ended mid-turn and held its note;
/// the landing says "attached" and then releases it — in that order — and does not
/// index the file a second time.
#[tokio::test]
async fn the_landing_releases_a_held_note_after_attached_and_indexes_nothing_twice() {
    let (_d, mut orch, mut rx) = bare_orch_rx();
    let profile = Profile::new("P", "sys");
    let chat = Chat::from_profile(&profile, "t");
    let (profile_id, chat_id) = (profile.id, chat.id);
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);

    let body = "страница спецификации, строка за строкой\n".repeat(20);
    let attachment = made_up_attachment("spec.md", "https://example.com/spec.md", &body);
    let effects = vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
        attachment.clone(),
    ))];
    let mut ctx = turn_ctx(&orch, profile_id, chat_id, vec![]);
    let fresh = super::super::generation::sync_attachments(&mut ctx, &effects);
    super::super::generation::start_attachment_indexes(
        &ctx,
        &fresh,
        orch.ui_locale(),
        &orch.evt_tx,
    );
    assert!(
        ctx.index_board
            .wait(
                &[attachment.id],
                std::time::Duration::from_secs(30),
                &CancellationToken::new(),
            )
            .await
    );
    while rx.try_recv().is_ok() {}
    let rows = orch.storage.db().attachment_indexed_ids(chat_id).unwrap();
    assert_eq!(rows, vec![attachment.id], "the round's index is in place");

    let gen_id = Uuid::new_v4();
    orch.gen_state.begin(gen_id, CancellationToken::new());
    orch.handle_done(super::super::generation::GenResult {
        usage: None,
        continuation: None,
        images_withheld: 0,
        anchor: None,
        woken: false,
        id: gen_id,
        chat_id,
        messages: vec![Message::assistant("готово")],
        effects,
        deleted: vec![],
    });
    // Nothing is spawned at the landing, so a yield lets any stray task show itself.
    tokio::task::yield_now().await;
    let mut order = Vec::new();
    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::FileProgress(FileProgress::Attached { .. }) => order.push("attached"),
            AppEvent::FileProgress(FileProgress::Indexed { .. }) => order.push("indexed"),
            AppEvent::FileProgress(FileProgress::Indexing { .. }) => order.push("indexing"),
            _ => {}
        }
    }
    assert_eq!(order, vec!["attached", "indexed"]);
}

/// An index still running when its turn lands: the landing says "attached" at once,
/// and the index's own end says "searchable" when it comes.
#[tokio::test]
async fn an_index_still_running_at_the_landing_speaks_when_it_ends() {
    let (_d, mut orch, mut rx) = bare_orch_rx();
    let profile = Profile::new("P", "sys");
    let chat = Chat::from_profile(&profile, "t");
    let (profile_id, chat_id) = (profile.id, chat.id);
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);

    let body = "страница спецификации, строка за строкой\n".repeat(20);
    let attachment = made_up_attachment("spec.md", "https://example.com/spec.md", &body);
    let effects = vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
        attachment.clone(),
    ))];
    let mut ctx = turn_ctx(&orch, profile_id, chat_id, vec![]);
    let fresh = super::super::generation::sync_attachments(&mut ctx, &effects);
    super::super::generation::start_attachment_indexes(
        &ctx,
        &fresh,
        orch.ui_locale(),
        &orch.evt_tx,
    );
    // Landed before the spawned task had a chance to run (one-threaded runtime,
    // no await yet).
    let gen_id = Uuid::new_v4();
    orch.gen_state.begin(gen_id, CancellationToken::new());
    orch.handle_done(super::super::generation::GenResult {
        usage: None,
        continuation: None,
        images_withheld: 0,
        anchor: None,
        woken: false,
        id: gen_id,
        chat_id,
        messages: vec![Message::assistant("готово")],
        effects,
        deleted: vec![],
    });
    let outcome = wait_indexed(&mut rx).await;
    assert!(outcome.is_ok(), "{outcome:?}");
    assert_eq!(
        orch.storage.db().attachment_indexed_ids(chat_id).unwrap(),
        vec![attachment.id]
    );
}

/// The other half of F1: what the model was told about is what gets stored —
/// through the same path `/file attach` takes, so the index, the feed note and
/// the status chip all follow.
#[tokio::test]
async fn a_tool_produced_attachment_is_persisted_and_replaces_the_previous_one() {
    let (_d, mut orch, mut rx) = bare_orch_rx();
    let profile = Profile::new("P", "sys");
    let chat = Chat::from_profile(&profile, "t");
    let chat_id = chat.id;
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);

    let source = "youtube:abc#transcript@0:40-1:20";
    let first = made_up_attachment("first.txt", source, "первый вариант расшифровки");
    let gen_id = Uuid::new_v4();
    orch.gen_state.begin(gen_id, CancellationToken::new());
    orch.handle_done(super::super::generation::GenResult {
        usage: None,
        continuation: None,
        images_withheld: 0,
        anchor: None,
        woken: false,
        id: gen_id,
        chat_id,
        messages: vec![Message::assistant("готово")],
        effects: vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
            first.clone(),
        ))],
        deleted: vec![],
    });

    let stored = &orch
        .chats
        .iter()
        .find(|c| c.id == chat_id)
        .unwrap()
        .attachments;
    assert_eq!(stored.len(), 1);
    // The stored object is the one the model was told about — the `id` included,
    // since that is the key the background index is written under.
    assert_eq!(stored[0].id, first.id);
    assert_eq!(stored[0].mode, AttachMode::ByReference);
    // It went through the shared attach path, so the UI hears about it.
    let mut attached = false;
    let mut chip = false;
    while let Ok(e) = rx.try_recv() {
        match e {
            AppEvent::FileProgress(FileProgress::Attached { .. }) => attached = true,
            AppEvent::Attachments(items) => chip = !items.is_empty(),
            _ => {}
        }
    }
    assert!(attached, "the feed note is part of attaching");
    assert!(chip, "so is the status-bar chip");

    // Transcribing the same span again replaces it rather than piling up.
    let second = made_up_attachment("second.txt", source, "исправленная расшифровка");
    let gen_id = Uuid::new_v4();
    orch.gen_state.begin(gen_id, CancellationToken::new());
    orch.handle_done(super::super::generation::GenResult {
        usage: None,
        continuation: None,
        images_withheld: 0,
        anchor: None,
        woken: false,
        id: gen_id,
        chat_id,
        messages: vec![],
        effects: vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
            second.clone(),
        ))],
        deleted: vec![],
    });
    let stored = &orch
        .chats
        .iter()
        .find(|c| c.id == chat_id)
        .unwrap()
        .attachments;
    assert_eq!(stored.len(), 1, "same source → replaced, not duplicated");
    assert_eq!(stored[0].id, second.id);
}

/// A tool that produces an attachment, standing in for `youtube_watch` with a
/// video provider (which a test cannot mock — the registry builds the real
/// Gemini client from config).
struct AttachingTool {
    text: String,
}

#[async_trait::async_trait]
impl crate::features::tools::Tool for AttachingTool {
    fn id(&self) -> String {
        "fake_attach".into()
    }
    fn description(&self, _loc: &crate::shared::i18n::Locale) -> String {
        "attaches something".into()
    }
    fn parameters(&self, _loc: &crate::shared::i18n::Locale) -> serde_json::Value {
        serde_json::json!({"type": "object", "properties": {}})
    }
    fn group(&self) -> crate::features::tools::meta::ToolGroup {
        crate::features::tools::meta::ToolGroup::ExternalWorld
    }
    fn ui_label(&self) -> &'static str {
        "fake attach"
    }
    async fn invoke(
        &self,
        _ctx: &crate::features::tools::ToolContext,
        _args: serde_json::Value,
    ) -> anyhow::Result<crate::features::tools::ToolOutcome> {
        Ok(crate::features::tools::ToolOutcome::with_effects(
            "attached as fake.txt",
            vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
                made_up_attachment("fake.txt", "fake:source", &self.text),
            ))],
        ))
    }
}

/// The call site of the mirroring, end to end through the real agentic loop:
/// round 1 attaches, round 2 reads it back. Without
/// [`sync_attachments`](super::super::generation::sync_attachments) being called
/// in the loop, round 2's `attachment_read` looks into a turn snapshot taken
/// before the attachment existed — which is exactly what the tool result would
/// have told the model to do.
#[tokio::test]
async fn the_loop_lets_the_next_round_read_what_the_previous_one_attached() {
    use crate::features::tools::ToolRegistry;
    use crate::features::tools::attachment::{ATTACHMENT_READ_ID, AttachmentRead};
    use crate::shared::api::contract::ToolCallDelta;
    use crate::shared::server::ServerStatus;

    let call = |id: &str, name: &str, args: &str| {
        vec![
            ChatChunk::ToolCall(ToolCallDelta {
                thought_signature: None,
                index: 0,
                id: Some(id.into()),
                name: Some(name.into()),
                arguments: args.into(),
            }),
            ChatChunk::Finished(FinishReason::ToolCalls),
        ]
    };
    let backend = Arc::new(MockBackend::sequence(vec![
        call("c1", "fake_attach", "{}"),
        // The model reads back exactly what the first round's result named.
        call("c2", ATTACHMENT_READ_ID, r#"{"name":"fake.txt","page":1}"#),
        vec![
            ChatChunk::Text("готово".into()),
            ChatChunk::Finished(FinishReason::Stop),
        ],
    ])) as Arc<dyn EngineBackend>;

    let (_d, mut orch, mut rx) = bare_orch_rx();
    let body = "строка расшифровки, слышимая в ролике\n".repeat(20);
    let mut registry = ToolRegistry::new();
    registry.register(Arc::new(AttachingTool { text: body.clone() }));
    registry.register(Arc::new(AttachmentRead));
    orch.registry = Arc::new(registry);
    orch.engines.backend = Some(backend.clone());
    orch.engines.server_status = ServerStatus::Ready;

    let mut profile = Profile::new("P", "sys");
    profile.enabled_tools = vec!["fake_attach".into(), ATTACHMENT_READ_ID.into()];
    let chat = Chat::from_profile(&profile, "t");
    let chat_id = chat.id;
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);

    orch.handle_send("посмотри ролик".into());

    // The second round's tool result is the assertion: the file the first round
    // attached must be readable now, not next turn.
    let mut read_back = None;
    while let Some(ev) = wait_for(&mut rx, |e| {
        matches!(e, AppEvent::ToolCall { .. } | AppEvent::Finished { .. })
    })
    .await
    {
        match ev {
            AppEvent::ToolCall { name, result, .. } if name == ATTACHMENT_READ_ID => {
                read_back = Some(result);
                break;
            }
            AppEvent::Finished { .. } => break,
            _ => {}
        }
    }
    let read_back = read_back.expect("the second round called attachment_read");
    assert!(
        read_back.contains("строка расшифровки"),
        "the next round must read what the previous one attached: {read_back}"
    );
}

// ---------- one index for a file in several chats (docs/research/attachment-index-sharing.md) ----------

/// The mock embedder, counting the texts it was given beside the check every
/// index begins with; `on_batch` runs before each batch is answered.
struct Counting {
    inner: crate::shared::api::mock::MockEmbedder,
    texts: std::sync::Mutex<Vec<String>>,
    on_batch: Box<dyn Fn() + Send + Sync>,
}

impl Counting {
    fn new(on_batch: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            inner: crate::shared::api::mock::MockEmbedder::new(16),
            texts: Default::default(),
            on_batch: Box::new(on_batch),
        })
    }

    /// How many texts it has embedded since the last call.
    fn take(&self) -> usize {
        std::mem::take(&mut *self.texts.lock().unwrap()).len()
    }
}

#[async_trait::async_trait]
impl crate::shared::api::Embedder for Counting {
    async fn embed(&self, texts: Vec<String>, role: EmbedRole) -> anyhow::Result<Vec<Vec<f32>>> {
        if texts != ["ping"] {
            (self.on_batch)();
            self.texts.lock().unwrap().extend(texts.iter().cloned());
        }
        self.inner.embed(texts, role).await
    }
}

/// A bare orchestrator with `chats` empty chats, the first of them open, that counts
/// what it embeds and cuts files into small fragments.
fn orch_with_chats(
    chats: usize,
) -> (
    tempfile::TempDir,
    Orchestrator,
    UnboundedReceiver<AppEvent>,
    Arc<Counting>,
    Vec<Uuid>,
) {
    let (dir, mut orch, rx) = bare_orch_rx();
    let embedder = Counting::new(|| {});
    orch.engines.embedder = embedder.clone();
    orch.config.rag = indexing_config().rag;
    let profile = Profile::new("P", "sys");
    orch.storage.json().upsert_profile(&profile).unwrap();
    let mut ids = Vec::new();
    for i in 0..chats {
        let chat = Chat::from_profile(&profile, format!("chat {i}"));
        orch.storage.json().save_chat(&chat).unwrap();
        ids.push(chat.id);
        orch.chats.push(chat);
    }
    orch.profiles.push(profile);
    orch.active_id = ids.first().copied();
    (dir, orch, rx, embedder, ids)
}

/// Thirty fragments or so, no two alike.
fn long_text() -> String {
    (0..30)
        .map(|i| format!("Пункт {i}: строка спецификации номер {i}, своя у каждого пункта.\n\n"))
        .collect()
}

#[tokio::test]
async fn a_file_attached_to_a_second_chat_embeds_nothing() {
    let (_d, mut orch, mut rx, embedder, chats) = orch_with_chats(2);
    let text = long_text();
    let first = made_up_attachment("spec.txt", "/a/spec.txt", &text);
    orch.insert_attachment(chats[0], first, None);
    let built = wait_indexed(&mut rx).await.unwrap();
    assert_eq!(embedder.take(), built, "every fragment was new");

    // The same text under another name and from another place.
    let second = made_up_attachment("copy.txt", "/b/copy.txt", &text);
    let second_id = second.id;
    orch.insert_attachment(chats[1], second, None);
    assert_eq!(wait_indexed(&mut rx).await.unwrap(), built);
    assert_eq!(embedder.take(), 0, "all of them were stored already");

    let query = vec![0.5; 16];
    let hits = orch.storage.db().attachment_search(chats[1], &query, 50);
    let hits = hits.unwrap();
    assert_eq!(hits.len(), built);
    assert!(
        hits.iter()
            .all(|h| h.attachment_id == second_id && h.name == "copy.txt"),
        "found as this chat's own file"
    );
}

/// Attaching a file again drops the old snapshot's index before the new one is built;
/// what the two have in common must survive in between, and what only the old one had
/// must not stay behind.
#[tokio::test]
async fn attaching_an_edited_file_again_embeds_the_edit_alone() {
    let (_d, mut orch, mut rx, embedder, chats) = orch_with_chats(1);
    let text = long_text();
    let old = made_up_attachment("spec.txt", "/a/spec.txt", &text);
    orch.insert_attachment(chats[0], old, None);
    let built = wait_indexed(&mut rx).await.unwrap();
    embedder.take();

    let edited = text.replace("строка спецификации номер 12,", "переписанная строка 12,");
    let new = made_up_attachment("spec.txt", "/a/spec.txt", &edited);
    let new_id = new.id;
    orch.insert_attachment(chats[0], new, None);
    wait_indexed(&mut rx).await.unwrap();
    let embedded = embedder.take();
    assert!(
        (1..built / 2).contains(&embedded),
        "the edit alone: {embedded} of {built}"
    );
    let db = orch.storage.db();
    assert_eq!(db.attachment_whole_ids(chats[0]).unwrap(), vec![new_id]);
    let all = db.attachment_search(chats[0], &[0.5; 16], 500).unwrap();
    assert!(all.iter().all(|h| !h.text.contains("номер 12,")), "{all:?}");
    assert_eq!(
        db.fragments_sweep().unwrap(),
        0,
        "swept when the index ended"
    );
}

#[tokio::test]
async fn a_file_removed_while_it_is_indexed_is_indexed_no_further() {
    let (_d, orch, _rx, _, chats) = orch_with_chats(1);
    let storage = orch.storage.clone();
    let embedder = Counting::new({
        let (storage, chat) = (storage.clone(), chats[0]);
        move || {
            storage.db().attachment_prune(chat, &[]).unwrap();
        }
    });
    let index = super::super::attachments::AttachIndex {
        chat_id: chats[0],
        attachment_id: Uuid::new_v4(),
        name: "spec.txt".into(),
        source: "/a/spec.txt".into(),
        text: long_text(),
    };
    let outcome = super::super::attachments::index_attachment(
        &(embedder.clone() as Arc<dyn crate::shared::api::Embedder>),
        &storage,
        crate::features::tools::rag::ChunkParams::from_settings(&orch.config.rag),
        &index,
        orch.ui_locale(),
        &CancellationToken::new(),
        |_, _| {},
    )
    .await;
    assert_eq!(
        outcome,
        Ok(0),
        "nothing to report about a file that is gone"
    );
    assert_eq!(embedder.take(), 16, "one batch, and no second");
    assert!(
        storage
            .db()
            .attachment_whole_ids(chats[0])
            .unwrap()
            .is_empty()
    );
}

/// A turn's own attachment is not in its chat until the turn lands. Removing another
/// file meanwhile must not take its index away.
#[tokio::test]
async fn removing_a_file_spares_the_index_of_one_that_has_not_landed() {
    let (_d, mut orch, mut rx, _, chats) = orch_with_chats(1);
    let other = made_up_attachment("other.txt", "/a/other.txt", &long_text());
    orch.insert_attachment(chats[0], other, None);
    wait_indexed(&mut rx).await.unwrap();

    let page = made_up_attachment("page.md", "https://example.com/", "страница, одна");
    let mut ctx = turn_ctx(&orch, orch.profiles[0].id, chats[0], vec![]);
    let effects = vec![crate::features::tools::ChatEffect::AddAttachment(Box::new(
        page.clone(),
    ))];
    let fresh = super::super::generation::sync_attachments(&mut ctx, &effects);
    super::super::generation::start_attachment_indexes(
        &ctx,
        &fresh,
        orch.ui_locale(),
        &orch.evt_tx,
    );
    wait_for(&mut rx, |e| {
        matches!(e, AppEvent::FileProgress(FileProgress::IndexEnded { .. }))
    })
    .await
    .unwrap();

    orch.handle_file_remove("other.txt".into());
    assert_eq!(
        orch.storage.db().attachment_whole_ids(chats[0]).unwrap(),
        vec![page.id]
    );
}

#[tokio::test]
async fn a_deleted_chat_takes_its_index_along_and_leaves_what_others_hold() {
    let (_d, mut orch, mut rx, _, chats) = orch_with_chats(3);
    for (i, chat) in chats.iter().take(2).enumerate() {
        let text = format!("{}\n\nТолько в чате {i}.", long_text());
        orch.insert_attachment(*chat, made_up_attachment("s.txt", "/s.txt", &text), None);
        wait_indexed(&mut rx).await.unwrap();
    }
    let all = |orch: &Orchestrator, chat| {
        orch.storage
            .db()
            .attachment_search(chat, &[0.5; 16], 500)
            .unwrap()
    };
    let kept = all(&orch, chats[1]);

    orch.handle_delete(chats[0]);
    assert!(all(&orch, chats[0]).is_empty());
    assert_eq!(all(&orch, chats[1]), kept, "the other chat's file is whole");
    assert_eq!(
        orch.storage.db().fragments_sweep().unwrap(),
        0,
        "what the deleted chat held alone went with it"
    );
}

#[tokio::test]
async fn a_deleted_profile_takes_its_chats_indexes_along() {
    let (_d, mut orch, _rx, _, chats) = orch_with_chats(1);
    let db = orch.storage.clone();
    db.db()
        .attachment_insert(chats[0], Uuid::new_v4(), "a.txt", "text", vec![1.0, 0.0])
        .unwrap();
    let other = Profile::new("Q", "sys");
    orch.storage.json().upsert_profile(&other).unwrap();
    orch.profiles.push(other);
    orch.handle_delete_profile(orch.profiles[0].id);
    assert!(db.db().attachment_whole_ids(chats[0]).unwrap().is_empty());
}

/// Chats deleted by an older version kept their indexes: the first start drops them,
/// and touches no index of a chat that is there.
#[tokio::test]
async fn the_start_drops_the_indexes_of_chats_deleted_before() {
    let (_d, mut orch, _rx, _, chats) = orch_with_chats(2);
    for chat in &chats {
        orch.storage
            .db()
            .attachment_insert(*chat, Uuid::new_v4(), "a.txt", "text", vec![1.0, 0.0])
            .unwrap();
    }
    orch.storage.json().hide_chat(chats[0]).unwrap();
    orch.bootstrap().unwrap();
    let known = |id| orch.storage.db().attachment_whole_ids(id).unwrap().len();
    assert_eq!((known(chats[0]), known(chats[1])), (0, 1));
}

/// A copied chat has the same files, and used to have no search over them until
/// `/reindex`. One whose index was being built when the chat was copied is finished in
/// the copy as well.
#[tokio::test]
async fn a_copied_chat_can_search_its_files_at_once() {
    let (_d, mut orch, mut rx, embedder, chats) = orch_with_chats(1);
    let file = made_up_attachment("spec.txt", "/a/spec.txt", &long_text());
    let file_id = file.id;
    orch.insert_attachment(chats[0], file, None);
    let built = wait_indexed(&mut rx).await.unwrap();
    embedder.take();
    let second = left_part_way(&mut orch, chats[0], "late.txt", &numbered("поздний", 20), 2);

    orch.handle_clone(chats[0]);
    let copy = orch.active_id.unwrap();
    assert_ne!(copy, chats[0]);
    let db = orch.storage.clone();
    assert_eq!(db.db().attachment_whole_ids(copy).unwrap(), vec![file_id]);
    let found = db.db().attachment_search(copy, &[0.5; 16], 500).unwrap();
    assert_eq!(found.len(), built + 2);
    assert_eq!(embedder.take(), 0);

    orch.resume_attachment_indexes();
    for _ in 0..2 {
        wait_index_ended(&mut rx).await;
    }
    for chat in [chats[0], copy] {
        assert_eq!(
            db.db().attachment_whole_ids(chat).unwrap(),
            vec![file_id, second]
        );
    }
}

// ---------- an index left part-way (docs/research/attachment-index-sharing.md §8) ----------

/// A text of `n` paragraphs, no two alike and none shared with another `word`.
fn numbered(word: &str, n: usize) -> String {
    (0..n)
        .map(|i| format!("{word}: пункт {i}, своя строка у каждого, и больше ни у кого.\n\n"))
        .collect()
}

/// A file in `chat` whose index the application was closed on after `done` fragments.
fn left_part_way(orch: &mut Orchestrator, chat: Uuid, name: &str, text: &str, done: usize) -> Uuid {
    let file = made_up_attachment(name, &format!("/a/{name}"), text);
    let id = file.id;
    let fragments = fragments_of(orch, text);
    assert!(done < fragments.len());
    let db = orch.storage.db();
    db.attachment_index_begin(chat, id, name, &fragments)
        .unwrap();
    let batch: Vec<(&str, Vec<f32>)> = fragments[..done]
        .iter()
        .map(|f| (f.as_str(), vec![0.5; 16]))
        .collect();
    db.attachment_index_add(chat, id, &batch).unwrap();
    orch.chat_mut(chat).unwrap().attachments.push(file);
    id
}

fn fragments_of(orch: &Orchestrator, text: &str) -> Vec<String> {
    crate::features::tools::rag::chunk_text(
        text,
        crate::features::tools::rag::ChunkParams::from_settings(&orch.config.rag),
    )
}

/// The end of one background index: the file's name.
async fn wait_index_ended(rx: &mut UnboundedReceiver<AppEvent>) -> String {
    let ended = wait_for(rx, |e| {
        assert!(
            !matches!(
                e,
                AppEvent::FileProgress(
                    FileProgress::Indexed { .. } | FileProgress::IndexSkipped { .. }
                )
            ),
            "finishing an index says nothing in the feed: {e:?}"
        );
        matches!(e, AppEvent::FileProgress(FileProgress::IndexEnded { .. }))
    })
    .await;
    match ended {
        Some(AppEvent::FileProgress(FileProgress::IndexEnded { name })) => name,
        other => panic!("{other:?}"),
    }
}

/// What the owner was told and never saw: an index of a few fragments stayed so for
/// good. It is gone on with from where it stopped, in every chat, the open one first —
/// and a file nobody began to index is not touched.
#[tokio::test]
async fn unfinished_indexes_are_finished_the_open_chats_first() {
    let (_d, mut orch, mut rx, embedder, chats) = orch_with_chats(3);
    let (other, open) = (numbered("другой", 30), numbered("открытый", 25));
    let in_other = left_part_way(&mut orch, chats[0], "other.txt", &other, 3);
    let in_open = left_part_way(&mut orch, chats[2], "open.txt", &open, 5);
    let never = made_up_attachment("never.txt", "/a/never.txt", &numbered("нет", 20));
    orch.chat_mut(chats[1]).unwrap().attachments.push(never);
    orch.active_id = Some(chats[2]);
    let left = fragments_of(&orch, &other).len() - 3 + fragments_of(&orch, &open).len() - 5;

    orch.resume_attachment_indexes();
    assert_eq!(wait_index_ended(&mut rx).await, "open.txt");
    assert_eq!(wait_index_ended(&mut rx).await, "other.txt");
    assert_eq!(embedder.take(), left, "only what was not stored");

    let whole = |chat| orch.storage.db().attachment_whole_ids(chat).unwrap();
    assert_eq!(whole(chats[2]), vec![in_open]);
    assert_eq!(whole(chats[0]), vec![in_other]);
    assert!(whole(chats[1]).is_empty(), "no index was ever begun for it");

    // Nothing is left to do, and nothing is done.
    orch.resume_attachment_indexes();
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(rx.try_recv().is_err());
    assert_eq!(embedder.take(), 0);
}

/// An index of 0.32 says nothing of its size; the file's own text does.
#[tokio::test]
async fn an_old_index_that_was_interrupted_is_found_and_finished() {
    let (_d, mut orch, mut rx, embedder, chats) = orch_with_chats(1);
    let db = orch.storage.clone();
    let mut old = |name: &str, text: &str, held: usize| {
        let file = made_up_attachment(name, &format!("/a/{name}"), text);
        let id = file.id;
        for f in fragments_of(&orch, text).iter().take(held) {
            db.db()
                .attachment_insert(chats[0], id, name, f, vec![0.5; 16])
                .unwrap();
        }
        orch.chat_mut(chats[0]).unwrap().attachments.push(file);
        id
    };
    let whole = old("whole.txt", &numbered("целый", 20), usize::MAX);
    let cut = old("cut.txt", &numbered("прерванный", 20), 4);
    let all = fragments_of(&orch, &numbered("прерванный", 20)).len();

    orch.resume_attachment_indexes();
    assert_eq!(wait_index_ended(&mut rx).await, "cut.txt");
    assert_eq!(embedder.take(), all - 4);
    let states = orch.storage.db().attachment_index_states(chats[0]).unwrap();
    assert!(states.iter().all(|s| s.total == Some(s.done)), "{states:?}");
    let ids: Vec<Uuid> = states.iter().map(|s| s.attachment_id).collect();
    assert_eq!(ids, vec![whole, cut]);
}

/// A file that cannot be embedded is not in the way of the next one, and is tried
/// again when the embedder is next ready.
#[tokio::test]
async fn one_file_that_fails_does_not_stop_the_others() {
    struct Picky(Arc<Counting>);
    #[async_trait::async_trait]
    impl crate::shared::api::Embedder for Picky {
        async fn embed(&self, t: Vec<String>, role: EmbedRole) -> anyhow::Result<Vec<Vec<f32>>> {
            anyhow::ensure!(!t.iter().any(|t| t.contains("трудный")), "too long");
            self.0.embed(t, role).await
        }
    }
    let (_d, mut orch, mut rx, embedder, chats) = orch_with_chats(1);
    orch.engines.embedder = Arc::new(Picky(embedder.clone()));
    let hard = left_part_way(&mut orch, chats[0], "hard.txt", &numbered("трудный", 20), 1);
    let easy = left_part_way(&mut orch, chats[0], "easy.txt", &numbered("лёгкий", 20), 1);
    orch.resume_attachment_indexes();
    for _ in 0..2 {
        wait_index_ended(&mut rx).await;
    }
    let db = orch.storage.clone();
    assert_eq!(db.db().attachment_whole_ids(chats[0]).unwrap(), vec![easy]);

    orch.engines.embedder = embedder;
    orch.resume_attachment_indexes();
    assert_eq!(wait_index_ended(&mut rx).await, "hard.txt");
    assert_eq!(
        db.db().attachment_whole_ids(chats[0]).unwrap(),
        vec![hard, easy]
    );
}

/// A file's turn may come minutes after the list was made. One removed since is not
/// given an index anew, and one somebody is at is left to them.
#[tokio::test]
async fn a_file_removed_or_taken_before_its_turn_is_passed_by() {
    let (_d, mut orch, mut rx, _, chats) = orch_with_chats(1);
    let first = left_part_way(&mut orch, chats[0], "first.txt", &numbered("первый", 20), 1);
    let removed = left_part_way(&mut orch, chats[0], "gone.txt", &numbered("убран", 20), 1);
    let taken = left_part_way(&mut orch, chats[0], "taken.txt", &numbered("занят", 20), 1);
    orch.index_board.begin(taken, true);
    let storage = orch.storage.clone();
    let chat = chats[0];
    orch.engines.embedder = Counting::new(move || {
        storage
            .db()
            .attachment_prune(chat, &[first, taken])
            .unwrap();
    });
    orch.resume_attachment_indexes();
    assert_eq!(wait_index_ended(&mut rx).await, "first.txt");
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(rx.try_recv().is_err(), "neither of the others was begun");
    let states = orch.storage.db().attachment_index_states(chat).unwrap();
    let left: Vec<(Uuid, bool)> = states
        .iter()
        .map(|s| (s.attachment_id, s.is_whole()))
        .collect();
    assert_eq!(left, vec![(first, true), (taken, false)], "not {removed}");
}

/// The whole road: a data root the application was closed on, and a start. Nobody asks
/// for anything.
#[tokio::test]
async fn a_start_finishes_what_the_last_one_was_closed_on() {
    let dir = tempfile::tempdir().unwrap();
    let text = numbered("файл", 30);
    let (chat, file) = {
        let (_d, orch) = bare_orch();
        let storage = crate::shared::storage::Storage::open(Paths::with_root(dir.path())).unwrap();
        let profile = Profile::new("P", "sys");
        storage.json().upsert_profile(&profile).unwrap();
        let mut chat = Chat::from_profile(&profile, "t");
        let file = made_up_attachment("f.txt", "/a/f.txt", &text);
        let id = file.id;
        chat.attachments.push(file);
        storage.json().save_chat(&chat).unwrap();
        let mut orch = orch;
        orch.config.rag = indexing_config().rag;
        let fragments = fragments_of(&orch, &text);
        let db = storage.db();
        db.attachment_index_begin(chat.id, id, "f.txt", &fragments)
            .unwrap();
        db.attachment_index_add(chat.id, id, &[(&fragments[0], vec![0.5; 16])])
            .unwrap();
        (chat.id, id)
    };
    let (cmd_tx, mut evt_rx, handle) = spawn_orch_at(dir.path(), None, indexing_config());
    assert_eq!(wait_index_ended(&mut evt_rx).await, "f.txt");
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    let storage = crate::shared::storage::Storage::open(Paths::with_root(dir.path())).unwrap();
    assert_eq!(storage.db().attachment_whole_ids(chat).unwrap(), vec![file]);
}
