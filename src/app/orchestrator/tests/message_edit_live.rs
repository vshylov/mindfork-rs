//! Live smoke of `/edit N` — docs/research/message-edit.md §6. Part of the
//! [`super`] module.
//!
//! What only a real model can answer: that the conversation it reads after an
//! edit is the edited one, and that a provider takes a reply whose text the
//! person rewrote. One chat, one script, every step a turn against the engine:
//!
//! 1. A code is planted in the person's first message; the reply is asked to
//!    be a bare `OK`, so the code lives in that one message (a reply that
//!    repeats it is edited to `OK`, as the person would).
//! 2. The message is edited — through `EditOpen` and `EditMessage`, the
//!    screen's own commands — to another code, and the code is asked for. The
//!    answer must hold the edited code, not the planted one.
//! 3. The model names a colour; its reply is edited to another colour, and
//!    the colour is asked for: no refusal from the provider (the text's thought
//!    signature is cleared by the edit, research §3.5), and the answer is the
//!    edited colour.
//!
//! The **control** is a second chat with the same first message and no edit:
//! asked the same question, it must answer the planted code — so the
//! assertion of step 2 can fail.
//!
//! The first turn after each edit logs its cache share; a cloud's hit is its
//! routing, logged and not asserted.
//!
//! The app's own native Gemini client, as the person runs it:
//! `MINDFORK_EDIT_LIVE=1 cargo test an_edited_message_is_what_the_model_reads_e2e_live
//! -- --ignored --nocapture`, the key in `MINDFORK_GEMINI_API_KEY`, the model in
//! `MINDFORK_EDIT_GEMINI_MODEL` (`gemma-4-31b-it` by default).

use super::*;
use crate::app::supervisor::LlamaSupervisor;
use crate::entities::chat_edit::EditTarget;
use crate::shared::config::{CloudSettings, ServerMode};

const PLANTED: &str = "HERON-17";
const EDITED: &str = "ZANZIBAR-42";
const COLOUR: &str = "vermilion";

/// The typographic dashes a model may render a code with, folded to `-`.
fn holds(text: &str, code: &str) -> bool {
    let fold = |s: &str| -> String {
        s.chars()
            .map(|c| match c {
                '\u{2010}'..='\u{2015}' | '\u{2212}' | '\u{FE58}' | '\u{FE63}' | '\u{FF0D}' => '-',
                other => other.to_ascii_lowercase(),
            })
            .collect()
    };
    fold(text).contains(&fold(code))
}

fn plant(code: &str) -> String {
    format!(
        "Remember this code for later in our conversation: {code}. \
         Do not repeat it now — reply with the single word OK."
    )
}

const ASK_CODE: &str = "What is the code I asked you to remember? Answer with the code only.";

struct Turn {
    sent: Uuid,
    reply: String,
    failed: Option<String>,
}

async fn turn(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    text: &str,
) -> Turn {
    cmd_tx.send(AppCommand::SendMessage(text.into())).unwrap();
    let mut out = Turn {
        sent: Uuid::nil(),
        reply: String::new(),
        failed: None,
    };
    let mut cache = None;
    loop {
        let event = tokio::time::timeout(std::time::Duration::from_secs(180), evt_rx.recv())
            .await
            .expect("no event in three minutes")
            .expect("the event stream");
        match event {
            AppEvent::UserMessage { id, .. } => out.sent = id.expect("a stored message"),
            AppEvent::Chunk { text, .. } => out.reply.push_str(&text),
            AppEvent::TokenUsage {
                context: Some(context),
                cached,
                ..
            } => cache = Some((context, cached)),
            AppEvent::Error(message) => out.failed = Some(message),
            AppEvent::Finished { reason, .. } => {
                eprintln!(
                    "turn [{reason:?}] {text:?}\n  -> {}\n  cache {cache:?}",
                    out.reply.trim().chars().take(160).collect::<String>()
                );
                break;
            }
            _ => {}
        }
    }
    out
}

/// The open chat's messages, as an activation sends them.
async fn messages(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    chat: Uuid,
) -> Vec<Message> {
    // A landing, so the open chat is sent again too (a plain switch to it is
    // a no-op).
    cmd_tx
        .send(AppCommand::OpenChat {
            chat,
            landing: FeedLanding::Top,
        })
        .unwrap();
    match wait_for(evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .expect("the chat is activated")
    {
        AppEvent::ChatActivated { messages, .. } => messages,
        _ => unreachable!(),
    }
}

/// An edit as the screen makes it: the bubble's id asked for its target, the
/// target's text replaced and kept. Returns the note the edit was answered by.
async fn edit(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    bubble: Uuid,
    text: impl FnOnce(&EditTarget) -> String,
) -> String {
    cmd_tx
        .send(AppCommand::EditOpen { message: bubble })
        .unwrap();
    let target = match wait_for(evt_rx, |e| {
        matches!(e, AppEvent::OpenEdit { .. } | AppEvent::Notice(_))
    })
    .await
    .expect("an answer")
    {
        AppEvent::OpenEdit { target, .. } => target,
        other => panic!("the edit did not open: {other:?}"),
    };
    cmd_tx
        .send(AppCommand::EditMessage {
            message: target.message,
            text: text(&target),
        })
        .unwrap();
    match wait_for(evt_rx, |e| matches!(e, AppEvent::Notice(_)))
        .await
        .expect("the edit is answered")
    {
        AppEvent::Notice(note) => {
            eprintln!("edit #{}: {note}", target.number);
            note
        }
        _ => unreachable!(),
    }
}

#[tokio::test]
#[ignore = "a live engine and cents: MINDFORK_EDIT_LIVE=1 and MINDFORK_GEMINI_API_KEY"]
async fn an_edited_message_is_what_the_model_reads_e2e_live() {
    if std::env::var_os("MINDFORK_EDIT_LIVE").is_none() {
        eprintln!("skip: MINDFORK_EDIT_LIVE not set");
        return;
    }
    let key_var = "MINDFORK_GEMINI_API_KEY";
    if std::env::var(key_var).map_or(true, |k| k.trim().is_empty()) {
        eprintln!("skip: {key_var} not set");
        return;
    }
    let model = std::env::var("MINDFORK_EDIT_GEMINI_MODEL")
        .ok()
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| "gemma-4-31b-it".into());
    eprintln!("model: {model}");
    let mut config = AppConfig::default();
    config.interface.auto_title = crate::shared::config::AutoTitleMode::Off;
    config.engine.mode = ServerMode::Gemini;
    config.engine.gemini = CloudSettings {
        model_name: Some(model),
        api_key_env: Some(key_var.into()),
        ..Default::default()
    };

    // A profile with no tools: the answers come from the conversation alone.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let json = crate::shared::storage::JsonStore::new(Paths::with_root(&root));
    let mut profile = Profile::new("Plain", "You are a concise assistant.");
    profile.language = crate::shared::i18n::Lang::En;
    profile.enabled_tools = Vec::new();
    profile.known_tools = crate::features::tools::all_tool_ids();
    json.upsert_profile(&profile).unwrap();
    let edited_chat = Chat::from_profile(&profile, "edited");
    let control_chat = Chat::from_profile(&profile, "control");
    let (edited_id, control_id) = (edited_chat.id, control_chat.id);
    json.save_chat(&control_chat).unwrap();
    json.save_chat(&edited_chat).unwrap();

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

    // The control: planted, not edited, asked.
    messages(&cmd_tx, &mut evt_rx, control_id).await;
    turn(&cmd_tx, &mut evt_rx, &plant(PLANTED)).await;
    let control = turn(&cmd_tx, &mut evt_rx, ASK_CODE).await;
    assert!(
        holds(&control.reply, PLANTED),
        "control: the model could not recall a planted code, so the edit's \
         answer would say nothing: {:?}",
        control.reply
    );

    // 1–2. Planted, edited, asked.
    messages(&cmd_tx, &mut evt_rx, edited_id).await;
    let first = turn(&cmd_tx, &mut evt_rx, &plant(PLANTED)).await;
    let note = edit(&cmd_tx, &mut evt_rx, first.sent, |_| plant(EDITED)).await;
    assert!(note.contains("#1"), "{note}");
    // A reply that repeated the code would keep it on the line: it is edited
    // too, which is what the person would do.
    if holds(&first.reply, PLANTED) {
        eprintln!("the reply repeated the code: edited to OK as well");
        let line = messages(&cmd_tx, &mut evt_rx, edited_id).await;
        let reply = line
            .iter()
            .find(|m| m.role == MessageRole::Assistant)
            .expect("the reply");
        edit(&cmd_tx, &mut evt_rx, reply.id, |_| "OK".into()).await;
    }
    let asked = turn(&cmd_tx, &mut evt_rx, ASK_CODE).await;
    assert!(asked.failed.is_none(), "{:?}", asked.failed);
    assert!(holds(&asked.reply, EDITED), "{:?}", asked.reply);
    assert!(!holds(&asked.reply, PLANTED), "{:?}", asked.reply);

    // 3. A reply edited, then built on.
    turn(
        &cmd_tx,
        &mut evt_rx,
        "Name one colour, any colour. Reply with the colour's name only.",
    )
    .await;
    let line = messages(&cmd_tx, &mut evt_rx, edited_id).await;
    let reply = line
        .iter()
        .rev()
        .find(|m| m.role == MessageRole::Assistant)
        .expect("the colour's reply");
    let said = reply.text.clone();
    eprintln!(
        "the reply {said:?} carries a thought signature: {}",
        reply.thought_signature.is_some()
    );
    if holds(&said, COLOUR) {
        eprintln!("the model picked {COLOUR} itself: step 3 proves nothing this run");
    }
    edit(&cmd_tx, &mut evt_rx, reply.id, |_| {
        format!("{}.", COLOUR[..1].to_uppercase() + &COLOUR[1..])
    })
    .await;
    let line = messages(&cmd_tx, &mut evt_rx, edited_id).await;
    let kept = line.iter().find(|m| m.id == reply.id).unwrap();
    assert!(kept.edited_at.is_some() && kept.thought_signature.is_none());
    let colour = turn(
        &cmd_tx,
        &mut evt_rx,
        "Which colour did you name a moment ago? Reply with the colour's name only.",
    )
    .await;
    assert!(
        colour.failed.is_none(),
        "the provider refused a reply whose text was edited: {:?}",
        colour.failed
    );
    assert!(holds(&colour.reply, COLOUR), "{:?}", colour.reply);

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
}
