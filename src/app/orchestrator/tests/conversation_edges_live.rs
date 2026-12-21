//! Live smoke of a conversation's edges —
//! docs/research/greeting-and-impersonation-shapes.md §7. Part of the [`super`]
//! module.
//!
//! Four chats, each a shape some engine refused before the fix, every step
//! through the orchestrator as the screen drives it:
//!
//! 1. **A greeting chat's turn.** The line opens with the model's greeting,
//!    which Gemma 3's template refused with a `400` on every turn.
//! 2. **`Ctrl+U` with the person's last message unanswered.** The swap made it
//!    a trailing assistant turn: a `400` on Gemini and Claude from 4.6, the
//!    message handed back verbatim by llama.cpp.
//! 3. **`Ctrl+U` in an empty chat.** A request of a system prompt alone: a
//!    `400` on Gemini and Anthropic, the persona dropped on Gemma 3.
//! 4. **A message after an unanswered one.** Two user turns in a row on the
//!    OpenAI-compatible wire: a `400` on Gemma 3.
//!
//! GO is no failure and a reply in each; whether the greeting's turn knew the
//! name the greeting used is logged, not asserted — a 4B model's recall is its
//! own (research §2.1). The control is this file against `main`, red where the
//! research measured the shapes refused.
//!
//! A local engine — the general live gate's: `MINDFORK_ENGINE_URL=…/v1 cargo test
//! conversation_edges_e2e_live -- --ignored --nocapture`. A cloud through the
//! app's own native client, opt-in for its cents: `MINDFORK_EDGES_LIVE=gemini`
//! (`MINDFORK_GEMINI_API_KEY`, `gemini-helium` by default) or `=claude`
//! (`MINDFORK_CLAUDE_API_KEY`, `claude-sonnet-5-5`), the model in
//! `MINDFORK_EDGES_MODEL`.

use super::*;
use crate::app::supervisor::LlamaSupervisor;
use crate::shared::config::{CloudSettings, ServerMode};

const PERSONA: &str =
    "You are Mara, the keeper of the Grey Rock lighthouse. Reply in one or two short sentences.";
const GREETING: &str = "*Mara looks up from the logbook.* Kettle's on. Sit, Alex.";
const UNANSWERED: &str = "I brought you some fish from the harbour, the mackerel are running.";
const FIRST: &str = "Hello, is anyone up there?";

/// What a step came back with: the text, and the failure the screen was told of.
struct Outcome {
    text: String,
    failed: Option<String>,
}

impl Outcome {
    fn assert_answered(&self, step: &str) {
        assert!(self.failed.is_none(), "{step}: {:?}", self.failed);
        assert!(!self.text.trim().is_empty(), "{step}: an empty answer");
    }
}

async fn recv(evt_rx: &mut UnboundedReceiver<AppEvent>) -> AppEvent {
    tokio::time::timeout(std::time::Duration::from_secs(300), evt_rx.recv())
        .await
        .expect("no event in five minutes")
        .expect("the event stream")
}

async fn open(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    chat: Uuid,
) {
    cmd_tx
        .send(AppCommand::OpenChat {
            chat,
            landing: FeedLanding::Top,
        })
        .unwrap();
    wait_for(evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .expect("the chat is activated");
}

async fn turn(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    text: &str,
) -> Outcome {
    cmd_tx.send(AppCommand::SendMessage(text.into())).unwrap();
    let mut out = Outcome {
        text: String::new(),
        failed: None,
    };
    loop {
        match recv(evt_rx).await {
            AppEvent::Chunk { text, .. } => out.text.push_str(&text),
            AppEvent::Error(message) => out.failed = Some(message),
            AppEvent::Finished { reason, .. } => {
                if reason == FinishReason::Error && out.failed.is_none() {
                    out.failed = Some("finished with an error".into());
                }
                eprintln!("turn [{reason:?}] {text:?}\n  -> {}", out.text.trim());
                return out;
            }
            _ => {}
        }
    }
}

async fn impersonate(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    seed: &str,
) -> Outcome {
    cmd_tx
        .send(AppCommand::Impersonate { seed: seed.into() })
        .unwrap();
    let mut out = Outcome {
        text: String::new(),
        failed: None,
    };
    let mut started = false;
    loop {
        match recv(evt_rx).await {
            AppEvent::ImpersonationStarted { .. } => started = true,
            AppEvent::ImpersonationChunk { text, .. } => out.text.push_str(&text),
            AppEvent::Error(message) => {
                out.failed = Some(message);
                // Refused before it started: no finish follows.
                if !started {
                    eprintln!("impersonation {seed:?} refused: {:?}", out.failed);
                    return out;
                }
            }
            AppEvent::ImpersonationFinished { reason, .. } => {
                if reason == FinishReason::Error && out.failed.is_none() {
                    out.failed = Some("finished with an error".into());
                }
                eprintln!(
                    "impersonation [{reason:?}] seed {seed:?}\n  -> {}",
                    out.text.trim()
                );
                return out;
            }
            _ => {}
        }
    }
}

/// The four chats on `config`'s engine.
async fn run_edges(config: AppConfig) {
    let mut config = config;
    config.interface.auto_title = crate::shared::config::AutoTitleMode::Off;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let json = crate::shared::storage::JsonStore::new(Paths::with_root(&root));
    let mut profile = Profile::new("Mara", PERSONA);
    profile.language = crate::shared::i18n::Lang::En;
    profile.greeting = Some(GREETING.into());
    profile.enabled_tools = Vec::new();
    profile.known_tools = crate::features::tools::all_tool_ids();
    json.upsert_profile(&profile).unwrap();
    // As `new_chat_value` opens a chat: the greeting is its first message.
    let greeted = |title: &str| {
        let mut chat = Chat::from_profile(&profile, title);
        chat.push_message(Message::assistant(GREETING));
        chat
    };
    let greeting_chat = greeted("greeting");
    let mut unanswered_chat = greeted("unanswered");
    unanswered_chat.push_message(Message::user(UNANSWERED));
    let empty_chat = Chat::from_profile(&profile, "empty");
    let mut stuck_chat = Chat::from_profile(&profile, "stuck");
    stuck_chat.push_message(Message::user(FIRST));
    for chat in [&greeting_chat, &unanswered_chat, &empty_chat, &stuck_chat] {
        json.save_chat(chat).unwrap();
    }

    let storage = Arc::new(Storage::open(Paths::with_root(&root)).unwrap());
    let (cmd_tx, cmd_rx) = unbounded_channel();
    let (evt_tx, mut evt_rx) = unbounded_channel();
    let handle = tokio::spawn(run(OrchestratorDeps {
        cmd_rx,
        evt_tx,
        storage,
        config,
        supervisor: Arc::new(LlamaSupervisor::default()),
        default_language: crate::shared::i18n::Lang::En,
        extra_tools: Vec::new(),
    }));
    let mut ready = false;
    while !ready {
        match wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ServerStatus(_)))
            .await
            .expect("the server's status")
        {
            AppEvent::ServerStatus(s) => ready = s.chat == ServerStatus::Ready,
            _ => unreachable!(),
        }
    }

    // 1. The greeting chat's turn.
    open(&cmd_tx, &mut evt_rx, greeting_chat.id).await;
    let greeted_turn = turn(
        &cmd_tx,
        &mut evt_rx,
        "Thanks. Is it ready yet? And what did you just call me?",
    )
    .await;
    eprintln!(
        "the greeting's name recalled: {}",
        greeted_turn.text.to_lowercase().contains("alex")
    );

    // 2. Ctrl+U with the person's last message unanswered.
    open(&cmd_tx, &mut evt_rx, unanswered_chat.id).await;
    let tail = impersonate(&cmd_tx, &mut evt_rx, "").await;

    // 3. Ctrl+U in an empty chat, with the opening's first words typed.
    open(&cmd_tx, &mut evt_rx, empty_chat.id).await;
    let opening = impersonate(&cmd_tx, &mut evt_rx, "Hi, I").await;

    // 4. A message after an unanswered one.
    open(&cmd_tx, &mut evt_rx, stuck_chat.id).await;
    let after = turn(&cmd_tx, &mut evt_rx, "Is the kettle on?").await;

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    greeted_turn.assert_answered("the greeting chat's turn");
    tail.assert_answered("Ctrl+U after an unanswered message");
    assert!(
        !tail.text.contains(UNANSWERED),
        "Ctrl+U handed the person's own message back: {:?}",
        tail.text
    );
    opening.assert_answered("Ctrl+U in an empty chat");
    after.assert_answered("a message after an unanswered one");
}

#[tokio::test]
#[ignore = "requires a running OpenAI-compatible server (MINDFORK_ENGINE_URL)"]
async fn conversation_edges_e2e_live() {
    let Ok(url) = std::env::var("MINDFORK_ENGINE_URL") else {
        eprintln!("skip: MINDFORK_ENGINE_URL not set");
        return;
    };
    let mut config = AppConfig::default();
    config.engine.mode = ServerMode::External;
    config.engine.external.url = Some(url);
    config.engine.external.model_name = std::env::var("MINDFORK_ENGINE_MODEL").ok();
    run_edges(config).await;
}

#[tokio::test]
#[ignore = "a cloud and cents: MINDFORK_EDGES_LIVE=gemini|claude and its key"]
async fn conversation_edges_cloud_e2e_live() {
    let Ok(which) = std::env::var("MINDFORK_EDGES_LIVE") else {
        eprintln!("skip: MINDFORK_EDGES_LIVE not set");
        return;
    };
    let (mode, key_var, default_model) = match which.as_str() {
        "gemini" => (
            ServerMode::Gemini,
            "MINDFORK_GEMINI_API_KEY",
            "gemini-helium",
        ),
        "claude" => (
            ServerMode::Claude,
            "MINDFORK_CLAUDE_API_KEY",
            "claude-sonnet-5-5",
        ),
        other => panic!("MINDFORK_EDGES_LIVE is gemini or claude, not {other:?}"),
    };
    if std::env::var(key_var).map_or(true, |k| k.trim().is_empty()) {
        eprintln!("skip: {key_var} not set");
        return;
    }
    let model = std::env::var("MINDFORK_EDGES_MODEL")
        .ok()
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| default_model.into());
    eprintln!("{which}: {model}");
    let mut config = AppConfig::default();
    config.engine.mode = mode;
    let cloud = CloudSettings {
        model_name: Some(model),
        api_key_env: Some(key_var.into()),
        ..Default::default()
    };
    match mode {
        ServerMode::Gemini => config.engine.gemini = cloud,
        _ => config.engine.claude = cloud,
    }
    run_edges(config).await;
}
