//! Orchestrator tests — a message's text edited where it stands, `/edit N`
//! (docs/research/message-edit.md §3.4–§3.7). Part of the [`super`] module
//! (fixtures in mod.rs).

use super::*;
use crate::entities::chat::Compaction;
use crate::entities::chat_edit::EditTarget;

/// The open chat `q1 a1 q2 a2`, and its message ids.
fn editable() -> (
    tempfile::TempDir,
    Orchestrator,
    UnboundedReceiver<AppEvent>,
    Uuid,
    Vec<Uuid>,
) {
    let messages = vec![
        Message::user("q1"),
        Message::assistant("a1"),
        Message::user("q2"),
        Message::assistant("a2"),
    ];
    let ids = messages.iter().map(|m| m.id).collect();
    let (d, mut orch, rx, chat) = bare_with_chat(messages);
    orch.active_id = Some(chat);
    (d, orch, rx, chat, ids)
}

fn drain(rx: &mut UnboundedReceiver<AppEvent>) -> Vec<AppEvent> {
    std::iter::from_fn(|| rx.try_recv().ok()).collect()
}

fn notices(events: &[AppEvent]) -> Vec<String> {
    events
        .iter()
        .filter_map(|e| match e {
            AppEvent::Notice(text) => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn opened(events: &[AppEvent]) -> Vec<(Uuid, EditTarget)> {
    events
        .iter()
        .filter_map(|e| match e {
            AppEvent::OpenEdit { chat, target } => Some((*chat, target.clone())),
            _ => None,
        })
        .collect()
}

fn texts(orch: &Orchestrator, chat: Uuid) -> Vec<String> {
    let chat = orch.chats.iter().find(|c| c.id == chat).unwrap();
    chat.messages.iter().map(|m| m.text.clone()).collect()
}

fn loc() -> &'static crate::shared::i18n::Locale {
    crate::shared::i18n::locale(crate::shared::i18n::Lang::default())
}

/// Opening answers with the target and its text from the chat; a note row and
/// a reply with no text are refused with a note naming the number.
#[test]
fn opening_sends_the_target_or_says_why_not() {
    let (_d, mut orch, mut rx, chat, ids) = editable();
    orch.handle_edit_open(ids[1]);
    let events = drain(&mut rx);
    assert_eq!(
        opened(&events),
        [(
            chat,
            EditTarget {
                message: ids[1],
                number: 2,
                text: "a1".into(),
                part: false,
            }
        )]
    );
    assert!(notices(&events).is_empty());

    // A reply whose rounds only called tools.
    let mut silent = Message::assistant("");
    silent.tool_calls = vec![crate::entities::message::ToolCallRecord {
        id: "c1".into(),
        name: "web_search".into(),
        arguments: serde_json::json!({}),
        result: Some("r".into()),
        thought_signature: None,
        images: 0,
        subagent: None,
    }];
    let silent_id = silent.id;
    orch.chats[0].push_message(Message::user("q3"));
    orch.chats[0].push_message(silent);
    orch.handle_edit_open(silent_id);
    let events = drain(&mut rx);
    assert!(opened(&events).is_empty());
    assert_eq!(
        notices(&events),
        [loc().tf("ui.edit.no_text", &[("number", "6")])]
    );

    // An id the line does not hold.
    orch.handle_edit_open(Uuid::new_v4());
    assert_eq!(notices(&drain(&mut rx)), [loc().t("ui.edit.gone")]);
}

/// Where a fork is ignored, opening is: a turn running, a transcript open.
#[test]
fn opening_is_ignored_where_a_fork_is() {
    let (_d, mut orch, mut rx, _chat, ids) = editable();
    orch.gen_state
        .begin(Uuid::new_v4(), tokio_util::sync::CancellationToken::new());
    orch.handle_edit_open(ids[0]);
    assert!(drain(&mut rx).is_empty());
    orch.gen_state = crate::app::gen_state::GenState::Idle;

    orch.active_id = Some(Uuid::new_v4());
    orch.handle_edit_open(ids[0]);
    assert!(drain(&mut rx).is_empty());
}

/// A kept edit replaces the text and nothing else, marks the message, rebuilds
/// the feed on it and says so — after the rebuild, which would drop a note sent
/// before it.
#[test]
fn a_kept_edit_rebuilds_the_feed_on_the_message_and_says_so() {
    let (_d, mut orch, mut rx, chat, ids) = editable();
    orch.handle_edit_message(ids[0], "q1, corrected".into());

    assert_eq!(texts(&orch, chat), ["q1, corrected", "a1", "q2", "a2"]);
    let stored = &orch.chats[0].messages[0];
    assert!(stored.edited_at.is_some(), "the mark");
    assert!(orch.chats[0].branches.is_empty(), "nothing parked");

    let events = drain(&mut rx);
    let rebuilt = events
        .iter()
        .position(|e| {
            matches!(
                e,
                AppEvent::ChatActivated {
                    landing: FeedLanding::Reveal { message },
                    ..
                } if *message == ids[0]
            )
        })
        .expect("the feed is rebuilt on the message");
    let said = events
        .iter()
        .position(|e| matches!(e, AppEvent::Notice(_)))
        .expect("a note");
    assert!(rebuilt < said, "the note comes after the rebuild");
    assert_eq!(
        notices(&events),
        [loc().tf("ui.edit.done", &[("number", "1")])]
    );
    assert!(
        events.iter().any(|e| matches!(e, AppEvent::ChatList(_))),
        "the chat list is sent again: a card's preview may be this message"
    );
}

/// The person's last message, answered: the note names the route to a reply
/// to the new text. A message the summary stands for: the note says the model
/// reads the summary.
#[test]
fn the_note_names_the_regeneration_and_the_summary() {
    let (_d, mut orch, mut rx, _chat, ids) = editable();
    orch.handle_edit_message(ids[2], "q2, corrected".into());
    let done = loc().tf("ui.edit.done", &[("number", "3")]);
    assert_eq!(
        notices(&drain(&mut rx)),
        [format!("{done} {}", loc().t("ui.edit.done_regen"))]
    );

    // A summary stands for q1 a1; q2 is sent as it is.
    orch.config.compaction.enabled = true;
    orch.chats[0].compaction = Some(Compaction {
        summary: "They talked about q1.".into(),
        upto: 2,
        boundary_id: ids[2],
        compacted_at: chrono::Utc::now(),
        rolls: 1,
    });
    orch.handle_edit_message(ids[1], "a1, corrected".into());
    let done = loc().tf("ui.edit.done", &[("number", "2")]);
    assert_eq!(
        notices(&drain(&mut rx)),
        [format!("{done} {}", loc().t("ui.edit.done_folded"))]
    );
    assert_eq!(
        orch.chats[0].compaction.as_ref().unwrap().summary,
        "They talked about q1.",
        "the summary is left as it is (research F4)"
    );

    // With compaction off, no summary is read, and none is mentioned.
    orch.config.compaction.enabled = false;
    orch.handle_edit_message(ids[1], "a1, again".into());
    assert_eq!(
        notices(&drain(&mut rx)),
        [loc().tf("ui.edit.done", &[("number", "2")])]
    );
}

/// Unchanged, empty and gone write nothing and rebuild nothing; each says so.
#[test]
fn an_edit_that_writes_nothing_says_why() {
    let (_d, mut orch, mut rx, chat, ids) = editable();
    let before = orch.chats[0].clone();

    orch.handle_edit_message(ids[0], "q1".into());
    orch.handle_edit_message(ids[0], "  ".into());
    orch.handle_edit_message(ids[1], String::new());
    orch.handle_edit_message(Uuid::new_v4(), "x".into());

    assert_eq!(orch.chats[0], before);
    let events = drain(&mut rx);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, AppEvent::ChatActivated { .. }))
    );
    assert_eq!(
        notices(&events),
        [
            loc().tf("ui.edit.unchanged", &[("number", "1")]),
            loc().tf("ui.edit.empty", &[("number", "1")]),
            loc().tf("ui.edit.empty_reply", &[("number", "2")]),
            loc().t("ui.edit.gone").to_string(),
        ]
    );
    let _ = chat;
}

/// A turn that started between the screen's check and the command: the edit is
/// not kept, and not lost either — the mode opens again on the person's text.
#[test]
fn an_edit_refused_by_a_running_turn_returns_its_text() {
    let (_d, mut orch, mut rx, chat, ids) = editable();
    let before = orch.chats[0].clone();
    orch.gen_state
        .begin(Uuid::new_v4(), tokio_util::sync::CancellationToken::new());
    orch.handle_edit_message(ids[3], "a2, what I typed".into());

    assert_eq!(orch.chats[0], before);
    let events = drain(&mut rx);
    assert_eq!(
        opened(&events),
        [(
            chat,
            EditTarget {
                message: ids[3],
                number: 4,
                text: "a2, what I typed".into(),
                part: false,
            }
        )]
    );
    assert!(notices(&events).is_empty(), "the title says why");
}

/// The edit reaches the disk, the chat's index row with it: the old text is
/// not found by a search, the new one is. Through the real loop — the index
/// update rides the save, which `Quit` flushes.
#[tokio::test]
async fn the_full_text_index_holds_the_edited_text() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let engine: Arc<dyn EngineBackend> = Arc::new(MockBackend::scripted(vec![
        ChatChunk::Text("кристаллография — наука о кристаллах".into()),
        ChatChunk::Finished(crate::shared::api::FinishReason::Stop),
    ]));

    // A conversation, recorded.
    let (cmd_tx, mut evt_rx, handle) = spawn_orch_at(&root, Some(engine), AppConfig::default());
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    cmd_tx
        .send(AppCommand::SendMessage("расскажи про минералогию".into()))
        .unwrap();
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    // The person's message edited.
    let (cmd_tx, mut evt_rx, handle) = spawn_orch_at(&root, None, AppConfig::default());
    let first = match wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap()
    {
        AppEvent::ChatActivated { messages, .. } => messages[0].id,
        _ => unreachable!(),
    };
    cmd_tx
        .send(AppCommand::EditMessage {
            message: first,
            text: "расскажи про палеонтологию".into(),
        })
        .unwrap();
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Notice(_)))
        .await
        .unwrap();
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    // Asked again.
    let (cmd_tx, mut evt_rx, handle) = spawn_orch_at(&root, None, AppConfig::default());
    let messages = match wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap()
    {
        AppEvent::ChatActivated { messages, .. } => messages,
        _ => unreachable!(),
    };
    assert_eq!(messages[0].text, "расскажи про палеонтологию");
    assert!(messages[0].edited_at.is_some(), "the mark is on the disk");
    for (query, found) in [("минералогию", false), ("палеонтологию", true)]
    {
        cmd_tx.send(AppCommand::SearchChats(query.into())).unwrap();
        let hits = match wait_for(&mut evt_rx, |e| {
            matches!(e, AppEvent::ChatSearchResults { .. })
        })
        .await
        .unwrap()
        {
            AppEvent::ChatSearchResults { chat_ids, .. } => chat_ids.unwrap_or_default(),
            _ => unreachable!(),
        };
        assert_eq!(!hits.is_empty(), found, "{query}");
    }
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
}
