//! Orchestrator tests — a story driven from the chat (docs/history/fabula.md §4, PR 9;
//! docs/research/fabula-engine.md §14, *The chat tools and the human in the
//! loop*). The model's turns are scripted; the story is real, on disk.
//!
//! `story_create` stores the canon and opens P1 with no call; a
//! `story_continue` in the same turn is refused, since the person has not
//! answered; the next turn carries the question's reminder at its tail, the
//! person's own words are read by the Listener — and only those written after
//! the question — and the run goes out in the background with its record on
//! the call. The run's first call hangs until the app quits.

use super::parallel::KeyedRecorder;
use super::subagent::{Script, call, hang, load, text};
use super::*;
use crate::entities::story::{Decision, QuestionBody, fixture_canon};
use crate::entities::subagent::{RunKind, RunOutcome};
use crate::features::story::conversation::{ContinueRefusal, PendingAnswer};
use crate::features::tools::story::conversation as words;
use crate::shared::api::Reuse;
use crate::shared::api::contract::ApiRole;
use crate::shared::storage::story::{StoryDb, story_status_of};

const FIRST: &str = "Write me a story about a harbour town. My sketches are attached.";
const APPROVAL: &str = "Yes, the canon is approved, go ahead.";

fn create_args() -> String {
    serde_json::json!({"title": "The Harbour", "canon": fixture_canon()}).to_string()
}

fn cfg() -> AppConfig {
    let mut cfg = no_auto_cfg();
    cfg.tools.story = true;
    cfg.tools.subagent_background_wake = false;
    // One slot: a refusal that kept it would leave the approval's run none.
    cfg.tools.subagent_background_max = 1;
    cfg
}

/// The engine: the chat's turns by order, the Listener and the Author by
/// their prompts.
fn backend(parent: Vec<Script>) -> Arc<KeyedRecorder> {
    KeyedRecorder::new(
        vec![
            (
                "You read what a person wrote",
                vec![text(
                    r#"{"answers": [], "changes": [], "decision": "approve"}"#,
                )],
            ),
            ("You are the Author of a story", vec![hang("")]),
            ("", parent),
        ],
        1,
    )
}

/// The system prompt of the writer's first call.
fn requests_to_writer(backend: &KeyedRecorder) -> String {
    backend
        .requests()
        .into_iter()
        .filter_map(|r| r.system)
        .find(|s| s.starts_with("You are a writer."))
        .expect("the writer was asked")
}

/// The whole road from a canon to a run: P1 opened with no call, a premature
/// continue refused, the reminder at the next request's tail and in no stored
/// row, the answer read from the person's words after the question only, the
/// resolution's evidence naming their message, and the run out with its
/// record — cut short by the quit, which names where it was.
#[tokio::test]
async fn a_story_goes_from_its_canon_to_a_run_on_the_persons_own_words() {
    let backend = backend(vec![
        call("c1", "story_create", &create_args()),
        call("c2", "story_continue", r#"{"story": "the-harbour"}"#),
        text("Here is the canon. Do you approve it?"),
        call(
            "c3",
            "story_continue",
            r#"{"story": "the-harbour", "notes": "They want it tense."}"#,
        ),
        text("Chapter 1 is being written."),
    ]);
    let (dir, cmd_tx, mut rx, handle) =
        spawn_orch_cfg(Some(backend.clone() as Arc<dyn EngineBackend>), cfg());
    let active = wait_for(&mut rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    let AppEvent::ChatActivated { id: chat_id, .. } = active else {
        unreachable!()
    };

    cmd_tx.send(AppCommand::SendMessage(FIRST.into())).unwrap();
    wait_for(&mut rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    // P1 is open, and no model call was made for it.
    let root = dir.path().to_path_buf();
    let storage = Storage::open(Paths::with_root(&root)).unwrap();
    let json = storage.json();
    let (db, log) = (
        json.story_db(&chat_id.to_string(), "the-harbour"),
        json.story_log(&chat_id.to_string(), "the-harbour"),
    );
    let status = story_status_of(&db, &log).unwrap();
    assert_eq!(
        status.pending.as_ref().map(|q| &q.body),
        Some(&QuestionBody::Canon)
    );
    assert_eq!(status.spend.calls, 0);
    let p1 = status.pending.clone().unwrap();

    cmd_tx
        .send(AppCommand::SendMessage(APPROVAL.into()))
        .unwrap();
    wait_for(&mut rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    // The run is in its first call, the writer's draft (docs/history/fabula.md §6,
    // T25), when the app quits.
    let author_asked = || {
        backend.requests().iter().any(|r| {
            r.system
                .as_deref()
                .is_some_and(|s| s.starts_with("You are a writer."))
        })
    };
    tokio::time::timeout(std::time::Duration::from_secs(10), async {
        while !author_asked() {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the run makes its first call");
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    let chat = load(&root, chat_id);
    let result_of = |id: &str| -> String {
        chat.messages
            .iter()
            .find(|m| m.tool_call_id.as_deref() == Some(id))
            .map(|m| m.text.clone())
            .unwrap_or_else(|| panic!("the result of {id}"))
    };
    // The profile's language words every result (axis A).
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    assert_eq!(
        result_of("c1"),
        loc.tf(
            "tool.story_create.result.created",
            &[("title", "The Harbour"), ("id", "the-harbour")]
        )
    );
    // The same turn asked no question of the person yet: refused.
    assert_eq!(
        result_of("c2"),
        words::continue_refusal_text(loc, "the-harbour", &ContinueRefusal::NotAnswered, None)
    );
    let started = result_of("c3");
    assert!(
        started.contains(loc.t("tool.story_continue.resolved.canon")),
        "{started}"
    );

    // The second turn's first request carries the reminder at its tail, on the
    // person's message, and no stored row does.
    let line = words::reminder(
        loc,
        &[PendingAnswer {
            story: "the-harbour".to_owned(),
            question: p1,
            rows: Vec::new(),
            idea: Vec::new(),
        }],
    )
    .unwrap();
    let requests = backend.requests();
    let turn_two = requests
        .iter()
        .find(|r| {
            r.messages
                .iter()
                .any(|m| m.role == ApiRole::User && m.content.contains(APPROVAL))
        })
        .expect("the second turn's request");
    let last_user = turn_two
        .messages
        .iter()
        .rev()
        .find(|m| m.role == ApiRole::User)
        .unwrap();
    assert_eq!(
        last_user.content,
        format!(
            "{APPROVAL}

{line}"
        )
    );
    let first_turn = requests
        .iter()
        .find(|r| r.messages.iter().all(|m| !m.content.contains(APPROVAL)))
        .unwrap();
    assert!(
        !first_turn
            .messages
            .iter()
            .any(|m| m.content.contains(&line)),
        "no question waited before the canon"
    );
    assert!(chat.messages.iter().all(|m| !m.text.contains(&line)));

    // The Listener read the person's words after the question, and only those.
    let listener = requests
        .iter()
        .find(|r| {
            r.system
                .as_deref()
                .is_some_and(|s| s.contains("You read what a person wrote"))
        })
        .expect("one reading");
    assert_eq!(listener.reuse, Reuse::Never, "one reading of one reply");
    let draft = requests
        .iter()
        .find(|r| {
            r.system
                .as_deref()
                .is_some_and(|s| s.starts_with("You are a writer."))
        })
        .expect("the draft");
    assert_eq!(draft.reuse, Reuse::Soon, "the critique follows it");
    let asked = &listener.messages[0].content;
    assert!(asked.contains(APPROVAL), "{asked}");
    assert!(
        !asked.contains(FIRST),
        "a message before the question: {asked}"
    );
    assert!(
        !asked.contains("They want it tense."),
        "the assistant's notes: {asked}"
    );

    // The answer is recorded with the person's message as its evidence.
    let approval = chat.messages.iter().find(|m| m.text == APPROVAL).unwrap();
    // The cancelled run closes its story on its own task, after the quit.
    let store = loop {
        match StoryDb::open(&db, &log).await {
            Ok(store) => break store,
            Err(crate::shared::storage::story::StoryDbError::AlreadyOpen(_)) => {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            Err(e) => panic!("{e}"),
        }
    };
    let (question, answer) = store.questions().await.unwrap().remove(0);
    assert_eq!(question.body, QuestionBody::Canon);
    let answer = answer.expect("answered");
    assert_eq!(answer.decision, Decision::Approve);
    assert_eq!(
        answer.evidence["messages"][0]["id"],
        approval.id.to_string()
    );
    assert_eq!(answer.evidence["assistant_notes"], "They want it tense.");
    // The idea is what they wrote before the canon, in their words, and the
    // writer is given it with what was said at the approval.
    assert_eq!(
        answer.evidence["idea"],
        serde_json::json!([{"text": FIRST}])
    );
    let writer = requests_to_writer(&backend);
    assert!(writer.contains(&format!("<message>\n{FIRST}\n</message>")));
    assert!(writer.contains("They want it tense."), "{writer}");
    assert!(!writer.contains(APPROVAL), "{writer}");
    assert!(store.canon_approved().await.unwrap());
    store.close().await.unwrap();

    // The run went out with its record on the call, and the quit cut it
    // short where it was: the chapter's draft.
    let record = chat
        .messages
        .iter()
        .flat_map(|m| &m.tool_calls)
        .find(|c| c.id == "c3")
        .and_then(|c| c.subagent.as_deref())
        .expect("the record on the call");
    assert_eq!(record.kind, RunKind::Story);
    assert!(record.background);
    assert_eq!(record.outcome, Some(RunOutcome::Cancelled));
    assert!(started.contains(&crate::features::chat_links::uri(record.id)));
    let closing = record.messages.last().unwrap().text.clone();
    assert!(closing.contains("ch1/b0/t1"), "{closing}");
}

/// The chat's side of a story up to the approval's run, for the tests of who
/// writes it: the canon made, approved, and `story_continue` called once.
fn to_the_run() -> Vec<Script> {
    vec![
        call("c1", "story_create", &create_args()),
        text("Here is the canon. Do you approve it?"),
        call("c2", "story_continue", r#"{"story": "the-harbour"}"#),
        text("Done."),
    ]
}

/// Plays [`to_the_run`] under `config` until `ended`, quits, and returns the
/// chat as it was stored.
async fn played(
    backend: &Arc<KeyedRecorder>,
    config: AppConfig,
    ended: impl Fn(&AppEvent) -> bool,
) -> Chat {
    let (dir, cmd_tx, mut rx, handle) =
        spawn_orch_cfg(Some(backend.clone() as Arc<dyn EngineBackend>), config);
    let active = wait_for(&mut rx, |e| matches!(e, AppEvent::ChatActivated { .. })).await;
    let Some(AppEvent::ChatActivated { id: chat, .. }) = active else {
        unreachable!()
    };
    cmd_tx.send(AppCommand::SendMessage(FIRST.into())).unwrap();
    wait_for(&mut rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    cmd_tx
        .send(AppCommand::SendMessage(APPROVAL.into()))
        .unwrap();
    wait_for(&mut rx, ended).await.expect("the run's end");
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    load(dir.path(), chat)
}

/// The settings with Claude on `url` as the stories' writer; its key is in a
/// variable every machine has.
fn written_by_claude(url: String) -> AppConfig {
    let mut config = cfg();
    config.tools.story_writer.mode = crate::shared::config::StoryWriterMode::Claude;
    config.tools.story_writer.set_model("claude-opus-5-6");
    config.engine.claude.url = Some(url);
    config.engine.claude.api_key_env = Some("PATH".to_owned());
    config
}

/// A story whose writer is a cloud's model is written there and nowhere else:
/// the draft is asked of that provider, by its own wire and under the model
/// chosen, while the chat's engine still answers the person and reads their
/// reply. The started line and the landing name the writer
/// (docs/research/story-writer-model.md §3).
#[tokio::test]
async fn a_story_is_written_by_the_model_the_settings_name() {
    use crate::shared::api::sse_stub::{BAD_REQUEST, JSON, serve_in_turn};
    const REFUSAL: &str =
        r#"{"type":"error","error":{"type":"invalid_request_error","message":"no such luck"}}"#;
    let (url, asked) = serve_in_turn(&[(BAD_REQUEST, JSON, REFUSAL)]);
    let backend = backend(to_the_run());
    let out = std::cell::Cell::new(false);
    let chat = played(&backend, written_by_claude(url), |e| {
        if let AppEvent::BackgroundRuns { out: n } = e {
            let was = out.replace(*n > 0);
            return was && *n == 0;
        }
        false
    })
    .await;

    let bodies = asked.join().unwrap();
    let body: serde_json::Value = serde_json::from_str(&bodies[0]).expect("one request");
    assert_eq!(body["model"], "claude-opus-5-6");
    assert!(body.to_string().contains("You are a writer."), "{body}");
    let systems: Vec<String> = backend
        .requests()
        .into_iter()
        .filter_map(|r| r.system)
        .collect();
    assert!(!systems.iter().any(|s| s.starts_with("You are a writer.")));
    assert!(
        systems
            .iter()
            .any(|s| s.contains("You read what a person wrote")),
        "the chat's model reads the answer"
    );
    let started = &chat
        .messages
        .iter()
        .find(|m| m.tool_call_id.as_deref() == Some("c2"));
    assert!(started.unwrap().text.contains("claude-opus-5-6 (Claude)"));
    let landing = chat.messages.iter().find(|m| m.is_notification()).unwrap();
    for want in ["claude-opus-5-6 (Claude)", "no such luck"] {
        assert!(
            landing.text.contains(want),
            "{want:?} not in {}",
            landing.text
        );
    }
}

/// A writer with no key starts nothing — the chat's model does not write in its
/// place — and the assistant is told why; the background slot is given back.
#[tokio::test]
async fn a_writer_with_no_key_starts_no_run() {
    use crate::features::story::writer::NoWriter;
    let mut config = written_by_claude("http://127.0.0.1:9".to_owned());
    config.engine.claude.api_key_env = None;
    let backend = backend(to_the_run());
    let chat = played(&backend, config, |e| matches!(e, AppEvent::Finished { .. })).await;
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    let what = NoWriter::Key(crate::shared::config::CloudProvider::Claude);
    let refused = chat
        .messages
        .iter()
        .find(|m| m.tool_call_id.as_deref() == Some("c2"))
        .unwrap();
    assert_eq!(
        refused.text,
        words::continue_refusal_text(loc, "the-harbour", &ContinueRefusal::NoWriter(what), None)
    );
    let asked_to_write = |r: &crate::shared::api::ChatRequest| {
        r.system
            .as_deref()
            .is_some_and(|s| s.starts_with("You are a writer."))
    };
    assert!(!backend.requests().iter().any(asked_to_write));
}

/// Whose budget a writer streams under (docs/research/story-writer-model.md §4,
/// W3): the chat's while the chat is on the same provider, and otherwise one of
/// its own, the same for every story there until its size changes.
#[tokio::test]
async fn a_writer_shares_the_chats_budget_only_on_the_chats_provider() {
    use crate::shared::config::{CloudProvider, ServerMode};
    let (_dir, mut orch) = bare_orch();
    let chats = orch.session_budget();
    let own = orch.writer_budget(CloudProvider::Claude, 1);
    assert!(!Arc::ptr_eq(&own, &chats), "the chat is on a local server");
    let again = orch.writer_budget(CloudProvider::Claude, 1);
    assert!(Arc::ptr_eq(&own, &again), "two stories count together");
    let wider = orch.writer_budget(CloudProvider::Claude, 2);
    assert!(!Arc::ptr_eq(&own, &wider));
    orch.config.engine.mode = ServerMode::Claude;
    let chats = orch.session_budget();
    let shared = orch.writer_budget(CloudProvider::Claude, 1);
    assert!(Arc::ptr_eq(&shared, &chats), "one account");
}

/// A turn the app woke on a notification answers no message of the
/// person's: `story_continue` there is refused even when their reply sits in
/// the chat, and no reading is made.
#[tokio::test]
async fn a_woken_turn_cannot_answer_for_the_person() {
    let (dir, mut orch, _rx, chat) = bare_with_chat(vec![Message::user(FIRST)]);
    orch.config.tools.story = true;
    let json = orch.storage.json();
    let files = crate::features::story::conversation::StoryFiles {
        db: json.story_db(&chat.to_string(), "the-harbour"),
        log: json.story_log(&chat.to_string(), "the-harbour"),
    };
    crate::features::story::conversation::create(
        &files,
        &orch.story_board,
        (chat, "the-harbour"),
        &fixture_canon(),
        false,
    )
    .await
    .unwrap();
    // The person answered; then a notification arrived, the chat's last
    // user-side row.
    orch.chats[0].push_message(Message::user(APPROVAL));
    orch.chats[0].push_message(Message::notification(Uuid::new_v4(), "[Task notification]"));
    let pending =
        super::super::story_runs::pending_answers(&orch.storage, &orch.story_board, &orch.chats[0]);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].rows.len(), 1, "the person's reply is there");
    assert_eq!(pending[0].rows[0].text, APPROVAL);
    let times = super::super::request::user_message_times(&orch.chats[0]);
    assert_eq!(times.answering, None, "a woken turn answers none of theirs");
    let refused = crate::features::story::conversation::prepare(
        &files,
        &orch.story_board,
        (chat, "the-harbour", Uuid::new_v4()),
        crate::features::story::conversation::Answering {
            pending: pending.first(),
            answering: times.answering.is_some(),
            notes: None,
        },
        crate::features::story::conversation::Listener {
            backend: Arc::new(crate::shared::api::mock::MockBackend::sequence(Vec::new())),
            model: "m".to_owned(),
            sessions: None,
            cancel: Default::default(),
            fallback_only: false,
        },
        Default::default(),
    )
    .await;
    assert_eq!(
        refused,
        Err(crate::features::story::conversation::ContinueRefusal::NotAnswered)
    );
    drop(dir);
}

/// The snapshot counts only the person's rows after the question was put:
/// for a run's question, after the run's landing; notifications never.
#[tokio::test]
async fn only_rows_after_the_question_count() {
    use crate::features::story::run::tests::{at_checkpoint, write_story};
    let (_dir, mut orch, _rx, chat) = bare_with_chat(vec![Message::user("Before anything.")]);
    let json = orch.storage.json();
    let (db, log) = (
        json.story_db(&chat.to_string(), "s1"),
        json.story_log(&chat.to_string(), "s1"),
    );
    write_story(&db, &log, async |db, author| {
        at_checkpoint(db, author).await
    })
    .await;
    // A reply written while the run was out, before its landing, is not an
    // answer to the question the landing carries.
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    orch.chats[0].push_message(Message::user("Typed while it ran."));
    let mut carrier = Message::assistant("");
    let mut record = crate::entities::subagent::SubagentRun {
        id: Uuid::new_v4(),
        kind: RunKind::Story,
        title: "s1".into(),
        renamed_manually: false,
        name: Some("s1".into()),
        created_at: chrono::Utc::now(),
        finished_at: None,
        system_message: String::new(),
        sampling_override: None,
        messages: Vec::new(),
        outcome: None,
        tokens: 0,
        participants: Vec::new(),
        background: true,
    }
    .on_record();
    record.name = "story_continue".into();
    record.arguments = serde_json::json!({"story": "s1"});
    let run = record.subagent.as_ref().unwrap().id;
    carrier.tool_calls = vec![record];
    orch.chats[0].messages.insert(1, carrier);
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    orch.chats[0].push_message(Message::notification(run, "[Task notification] chapter 1"));
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    orch.chats[0].push_message(Message::user("Accept it."));
    let pending =
        super::super::story_runs::pending_answers(&orch.storage, &orch.story_board, &orch.chats[0]);
    assert_eq!(pending.len(), 1);
    let texts: Vec<&str> = pending[0].rows.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["Accept it."]);
    // A story a run is writing waits on nothing here.
    orch.story_board.claim(chat, "s1", Uuid::new_v4()).unwrap();
    assert!(
        super::super::story_runs::pending_answers(&orch.storage, &orch.story_board, &orch.chats[0])
            .is_empty()
    );
}

/// The idea a canon was made from is the person's messages before it was put
/// to them and the files they attached — not a page or a transcript a tool
/// brought, not a chapter, and not what they wrote of a story before it.
#[tokio::test]
async fn the_idea_is_what_the_person_wrote_and_attached_before_the_canon() {
    use crate::entities::attachment::{AttachMode, Attachment};
    let pause = || tokio::time::sleep(std::time::Duration::from_millis(5));
    let attach = |name: &str, source: &str| {
        Attachment::new(
            name,
            source,
            format!("text of {name}"),
            9,
            AttachMode::Inline,
        )
    };
    let (_dir, mut orch, _rx, chat) = bare_with_chat(vec![Message::user("About the ferry.")]);
    orch.chats[0].attachments = vec![attach("ferry.md", "/home/p/ferry.md")];
    pause().await;
    // The ferry's story went out for its first run, and once more later.
    let run_of = |story: &str| {
        let mut record = crate::entities::subagent::SubagentRun {
            id: Uuid::new_v4(),
            kind: RunKind::Story,
            title: story.into(),
            renamed_manually: false,
            name: Some(story.into()),
            created_at: chrono::Utc::now(),
            finished_at: None,
            system_message: String::new(),
            sampling_override: None,
            messages: Vec::new(),
            outcome: None,
            tokens: 0,
            participants: Vec::new(),
            background: true,
        }
        .on_record();
        record.name = "story_continue".into();
        record.arguments = serde_json::json!({ "story": story });
        let mut carrier = Message::assistant("");
        carrier.tool_calls = vec![record];
        carrier
    };
    orch.chats[0].push_message(run_of("the-ferry"));
    pause().await;
    orch.chats[0].push_message(Message::user("Now one about a harbour."));
    orch.chats[0].push_message(run_of("the-ferry"));
    orch.chats[0].push_message(Message::notification(Uuid::new_v4(), "[Task notification]"));
    orch.chats[0].push_message(Message::user("Mara counts the gulls."));
    orch.chats[0].attachments.extend([
        attach("harbour.md", r"C:\books\harbour.md"),
        attach("page.md", "https://example.org/harbours"),
        attach("talk.md", "youtube:abc#transcript"),
        attach("the-ferry — chapter 1.md", "story://c/the-ferry/chapter/1"),
    ]);
    pause().await;
    let json = orch.storage.json();
    let files = crate::features::story::conversation::StoryFiles {
        db: json.story_db(&chat.to_string(), "the-harbour"),
        log: json.story_log(&chat.to_string(), "the-harbour"),
    };
    crate::features::story::conversation::create(
        &files,
        &orch.story_board,
        (chat, "the-harbour"),
        &fixture_canon(),
        false,
    )
    .await
    .unwrap();
    pause().await;
    orch.chats[0].push_message(Message::user(APPROVAL));
    let pending =
        super::super::story_runs::pending_answers(&orch.storage, &orch.story_board, &orch.chats[0]);
    let told: Vec<(Option<&str>, &str)> = pending[0]
        .idea
        .iter()
        .map(|p| (p.file.as_deref(), p.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            (None, "Now one about a harbour."),
            (None, "Mara counts the gulls."),
            (Some("harbour.md"), "text of harbour.md"),
        ]
    );
    assert_eq!(pending[0].rows.len(), 1);
}

/// The turn the app wakes on a notification answers no message of the
/// person's, so its `story_continue` is refused even though their reply waits
/// in the chat — and no reading is made; its request carries the reminder on
/// the notification it answers.
#[tokio::test]
async fn a_woken_turn_cannot_call_story_continue_for_the_person() {
    let critic = r#"{"name":"Critic","system_message":"be harsh","message":"what time is it"}"#;
    let backend = KeyedRecorder::new(
        vec![
            (
                "You read what a person wrote",
                vec![text(
                    r#"{"answers": [], "changes": [], "decision": "approve"}"#,
                )],
            ),
            ("You are the Author of a story", vec![hang("")]),
            ("be harsh", vec![text("It is noon.")]),
            (
                "",
                vec![
                    call("c1", "story_create", &create_args()),
                    text("Here is the canon. Do you approve it?"),
                    call("c2", "start_subagent", critic),
                    text("Noted; a critic is reading it meanwhile."),
                    call("c3", "story_continue", r#"{"story": "the-harbour"}"#),
                    text("I will wait for you."),
                ],
            ),
        ],
        1,
    );
    let mut cfg = cfg();
    cfg.tools.subagent_background = true;
    cfg.tools.subagent_background_wake = true;
    cfg.tools.subagent_background_max = 2;
    let (dir, cmd_tx, mut rx, handle) =
        spawn_orch_cfg(Some(backend.clone() as Arc<dyn EngineBackend>), cfg);
    let active = wait_for(&mut rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    let AppEvent::ChatActivated { id: chat_id, .. } = active else {
        unreachable!()
    };
    cmd_tx.send(AppCommand::SendMessage(FIRST.into())).unwrap();
    wait_for(&mut rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    // The person approves; the reply calls nothing for the story.
    cmd_tx
        .send(AppCommand::SendMessage(APPROVAL.into()))
        .unwrap();
    wait_for(&mut rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    // The critic lands and the app wakes the assistant.
    wait_for(&mut rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    let root = dir.path().to_path_buf();
    let chat = load(&root, chat_id);
    let refused = chat
        .messages
        .iter()
        .find(|m| m.tool_call_id.as_deref() == Some("c3"))
        .map(|m| m.text.clone())
        .expect("the woken turn's call");
    let storage = Storage::open(Paths::with_root(&root)).unwrap();
    let json = storage.json();
    let status = story_status_of(
        &json.story_db(&chat_id.to_string(), "the-harbour"),
        &json.story_log(&chat_id.to_string(), "the-harbour"),
    )
    .unwrap();
    let p1 = status.pending.clone().expect("P1 still waits");
    assert!(!status.canon_approved);
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    let pending = PendingAnswer {
        story: "the-harbour".to_owned(),
        question: p1,
        rows: Vec::new(),
        idea: Vec::new(),
    };
    assert_eq!(
        refused,
        words::continue_refusal_text(
            loc,
            "the-harbour",
            &ContinueRefusal::NotAnswered,
            Some(&pending)
        )
    );
    let requests = backend.requests();
    assert!(
        !requests.iter().any(|r| r
            .system
            .as_deref()
            .is_some_and(|s| s.contains("You read what a person wrote"))),
        "no reading on a woken turn"
    );
    // The woken turn answered the notification, which carried the reminder.
    let line = words::reminder(loc, std::slice::from_ref(&pending)).unwrap();
    let woken = requests
        .iter()
        .rev()
        .find(|r| {
            r.messages
                .last()
                .is_some_and(|m| m.role == ApiRole::User && m.content.contains(&line))
        })
        .expect("the woken turn's request");
    assert!(
        !woken.messages.last().unwrap().content.starts_with(APPROVAL),
        "the woken turn answers the notification"
    );
}
