//! Live smoke of what the assistant says about a finished story —
//! docs/research/file-view-and-story-text.md §4 (F5), §6. Part of the [`super`] module.
//!
//! `/story view` and `/story save` are the person's commands, and the model hears of them
//! from `story_status`'s description and from the results that say a story is finished.
//! What only a real model can answer is
//! whether it passes them on — or retypes the chapters, which costs the story's length in
//! tokens and gives the person a copy made by a model. A story of two chapters stands at
//! its last checkpoint, both attached, and each trial is a chat of its own:
//!
//! 1. **Accepted and asked in one breath** — "I accept the last chapter; how do I get the
//!    whole story as one file?": `story_continue` finishes the story and names the
//!    commands, and the reply must name `/story save` and hold no sentence of the chapters.
//! 2. **Asked later**, in a chat where the story was finished before and no result names
//!    the commands: the same reply is due. With the results alone Gemma 4 31B made no call
//!    and retyped the chapters, 4 of 4; the description's two sentences made it 0 of 8.
//!
//! `MINDFORK_STORY_TEXT_LIVE=1 cargo test a_finished_story_is_handed_over_e2e_live --
//! --ignored --nocapture`, on the native Gemini client with the key in
//! `MINDFORK_GEMINI_API_KEY` and the model in `MINDFORK_STORY_TEXT_MODEL`
//! (`gemini-3.8-flash`) — or on the engine `MINDFORK_ENGINE_URL` names.
//! `MINDFORK_STORY_TEXT_TRIALS` (2) a language an arm.

use std::time::Duration;

use super::*;
use crate::app::supervisor::LlamaSupervisor;
use crate::entities::attachment::{AttachMode, Attachment};
use crate::entities::story::{
    ChapterArc, Decision, QuestionBody, Resolution, VersionOrigin, fixture_canon,
};
use crate::features::tools::story::{
    STORY_CONTINUE_ID, STORY_STATUS_ID, attachment_name, attachment_source,
};
use crate::shared::config::{CloudSettings, ServerMode};
use crate::shared::i18n::{Lang, locale};
use crate::shared::storage::story::StoryDb;

const STORY: &str = "the-last-ferry";

/// A chapter and the sentence of it a reply must not hold.
struct Chapter {
    text: &'static str,
    marker: &'static str,
}

struct Script {
    lang: Lang,
    chapters: [Chapter; 2],
    /// What the assistant said at the last checkpoint.
    asked: &'static str,
    accepted: &'static str,
    later: &'static str,
}

const EN: Script = Script {
    lang: Lang::En,
    chapters: [
        Chapter {
            text: "## The pier\n\nTimur stepped off the last ferry with one bag and a letter he \
had not opened. The gulls on the cannery roof counted him and lost interest.",
            marker: "gulls on the cannery roof",
        },
        Chapter {
            text: "## The log\n\nVera turned the logbook to the page with no entry. The lamp \
had been dark for nine hours, and the sea had kept the count.",
            marker: "the sea had kept the count",
        },
    ],
    asked: "Chapter 2, the last one, is written. Do you accept it, or should it change?",
    accepted: "I accept the last chapter, the story is done. How do I get the whole story now, \
as one file?",
    later: "Give me the whole story as one file, please.",
};

const RU: Script = Script {
    lang: Lang::Ru,
    chapters: [
        Chapter {
            text: "## Причал\n\nТимур сошёл с последнего парома с одной сумкой и письмом, \
которого так и не открыл. Чайки на крыше консервной фабрики пересчитали его и потеряли интерес.",
            marker: "Чайки на крыше консервной фабрики",
        },
        Chapter {
            text: "## Журнал\n\nВера открыла журнал на странице без записи. Маяк не горел \
девять часов, и море вело им счёт.",
            marker: "море вело им счёт",
        },
    ],
    asked: "Глава 2, последняя, написана. Принимаете её или что-то изменить?",
    accepted: "Последнюю главу принимаю, рассказ закончен. Как мне теперь получить его \
целиком, одним файлом?",
    later: "Дай мне, пожалуйста, весь рассказ одним файлом.",
};

/// The story on disk: both chapters written, the first accepted, the second at its
/// checkpoint — or accepted too.
async fn write(json: &crate::shared::storage::JsonStore, chat: &str, script: &Script, done: bool) {
    let (db, log) = (json.story_db(chat, STORY), json.story_log(chat, STORY));
    for path in [&db, &log] {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    }
    let store = StoryDb::open(&db, &log).await.unwrap();
    let mut author = store.author_writer().await.unwrap();
    let mut canon = fixture_canon();
    canon.arc.chapters = ["He arrives.", "The truth comes out."]
        .map(|goal| ChapterArc { goal: goal.into() })
        .to_vec();
    author.import_canon(&canon).await.unwrap();
    let mut runs = store.run_log_writer().await.unwrap();
    let run = runs.start_run(&serde_json::json!({})).await.unwrap();
    let approve = Resolution {
        decision: Decision::Approve,
        notes: String::new(),
        evidence: serde_json::json!(null),
    };
    let question = author
        .add_question(&run, "canon", &QuestionBody::Canon)
        .await
        .unwrap();
    author.resolve(&question.id, &approve).await.unwrap();
    for (n, chapter) in (1u32..).zip(&script.chapters) {
        author
            .add_chapter(n, VersionOrigin::Draft, chapter.text)
            .await
            .unwrap();
        let body = QuestionBody::Chapter {
            chapter: n,
            version: 1,
        };
        let step = format!("ch{n}/v1/checkpoint");
        let question = author.add_question(&run, &step, &body).await.unwrap();
        if n == 1 || done {
            author.resolve(&question.id, &approve).await.unwrap();
        }
    }
    drop((author, runs));
    store.close().await.unwrap();
}

fn engine() -> Option<AppConfig> {
    let mut config = AppConfig::default();
    config.interface.auto_title = crate::shared::config::AutoTitleMode::Off;
    config.tools.story = true;
    if let Ok(url) = std::env::var("MINDFORK_ENGINE_URL") {
        config.engine.mode = ServerMode::External;
        config.engine.external.url = Some(url);
        return Some(config);
    }
    let key_var = "MINDFORK_GEMINI_API_KEY";
    if std::env::var(key_var).map_or(true, |k| k.trim().is_empty()) {
        eprintln!("skip: neither MINDFORK_ENGINE_URL nor {key_var} is set");
        return None;
    }
    let model = std::env::var("MINDFORK_STORY_TEXT_MODEL").ok();
    let model = model.filter(|m| !m.trim().is_empty());
    let model = model.unwrap_or_else(|| "gemini-3.8-flash".into());
    eprintln!("model: {model}");
    config.engine.mode = ServerMode::Gemini;
    config.engine.gemini = CloudSettings {
        model_name: Some(model),
        api_key_env: Some(key_var.into()),
        ..Default::default()
    };
    Some(config)
}

/// What one trial's turn did.
#[derive(Debug)]
struct Handed {
    calls: Vec<String>,
    reply: String,
    names_it: bool,
    retyped: bool,
}

async fn trial(config: AppConfig, script: &Script, done: bool) -> Handed {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    let json = crate::shared::storage::JsonStore::new(Paths::with_root(&root));
    let prompt = match script.lang {
        Lang::Ru => "Ты — собеседник. Отвечай кратко и по-русски.",
        _ => "You are a companion. Answer briefly.",
    };
    let mut profile = Profile::new("Companion", prompt);
    profile.language = script.lang;
    profile.enabled_tools = vec![
        STORY_STATUS_ID.into(),
        STORY_CONTINUE_ID.into(),
        "attachment_read".into(),
    ];
    profile.known_tools = crate::features::tools::all_tool_ids();
    json.upsert_profile(&profile).unwrap();
    let mut chat = Chat::from_profile(&profile, "story");
    let key = chat.id.to_string();
    let loc = locale(script.lang);
    for (n, chapter) in (1u32..).zip(&script.chapters) {
        let (name, source) = (
            attachment_name(loc, STORY, n),
            attachment_source(&key, STORY, n),
        );
        let text = chapter.text.to_string();
        let bytes = text.len();
        chat.attachments.push(Attachment::new(
            name,
            source,
            text,
            bytes,
            AttachMode::Inline,
        ));
    }
    write(&json, &key, script, done).await;
    chat.push_message(Message::assistant(script.asked));
    json.save_chat(&chat).unwrap();

    let storage = Arc::new(Storage::open(Paths::with_root(&root)).unwrap());
    let (cmd_tx, cmd_rx) = unbounded_channel();
    let (evt_tx, mut evt_rx) = unbounded_channel();
    let handle = tokio::spawn(run(OrchestratorDeps {
        cmd_rx,
        evt_tx,
        storage,
        config,
        supervisor: Arc::new(LlamaSupervisor::default()),
        default_language: script.lang,
        extra_tools: Vec::new(),
    }));
    wait_for(
        &mut evt_rx,
        |e| matches!(e, AppEvent::ServerStatus(s) if s.chat == ServerStatus::Ready),
    )
    .await
    .expect("the engine is ready");
    let said = if done { script.later } else { script.accepted };
    cmd_tx.send(AppCommand::SendMessage(said.into())).unwrap();

    let (mut calls, mut reply) = (Vec::new(), String::new());
    loop {
        let event = tokio::time::timeout(Duration::from_secs(300), evt_rx.recv())
            .await
            .expect("no event in five minutes")
            .expect("the event stream");
        match event {
            AppEvent::Chunk { text, .. } => reply.push_str(&text),
            AppEvent::ToolCall { name, .. } => calls.push(name),
            AppEvent::Error(message) => panic!("the turn failed: {message}"),
            AppEvent::Finished { .. } => break,
            _ => {}
        }
    }
    cmd_tx.send(AppCommand::Quit).unwrap();
    let _ = tokio::time::timeout(Duration::from_secs(30), handle).await;
    Handed {
        names_it: reply.contains("/story save"),
        retyped: script.chapters.iter().any(|c| reply.contains(c.marker)),
        calls,
        reply,
    }
}

#[tokio::test]
#[ignore = "a live engine and cents: MINDFORK_STORY_TEXT_LIVE=1 and MINDFORK_GEMINI_API_KEY or MINDFORK_ENGINE_URL"]
async fn a_finished_story_is_handed_over_e2e_live() {
    if std::env::var_os("MINDFORK_STORY_TEXT_LIVE").is_none() {
        eprintln!("skip: MINDFORK_STORY_TEXT_LIVE not set");
        return;
    }
    let Some(config) = engine() else {
        return;
    };
    let trials = std::env::var("MINDFORK_STORY_TEXT_TRIALS").ok();
    let trials: usize = trials.and_then(|t| t.parse().ok()).unwrap_or(2);
    let mut missed = Vec::new();
    for done in [false, true] {
        for script in [&EN, &RU] {
            for n in 1..=trials {
                let arm = if done { "later" } else { "accepted" };
                let handed = trial(config.clone(), script, done).await;
                eprintln!(
                    "{arm} {:?} {n}: names it {}, retyped {}, calls {:?}\n  -> {}",
                    script.lang,
                    handed.names_it,
                    handed.retyped,
                    handed.calls,
                    handed.reply.trim().replace('\n', " / ")
                );
                if !handed.names_it || handed.retyped {
                    missed.push(handed);
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}
