//! The writer read from the settings (docs/research/story-writer-model.md §3).

use std::path::PathBuf;

use uuid::Uuid;

use super::{NoWriter, Writer};
use crate::features::story::conversation::StoryFiles;
use crate::features::story::run::StoryParams;
use crate::shared::config::{AppConfig, CloudProvider, ServerMode, SpecType, StoryWriterMode};

/// The story tools on and `mode` writing on `model`, the key in a variable every
/// machine has.
fn cfg(mode: StoryWriterMode, model: &str) -> AppConfig {
    let mut cfg = AppConfig::default();
    cfg.tools.story = true;
    cfg.tools.story_writer.mode = mode;
    cfg.tools.story_writer.set_model(model);
    for section in [
        &mut cfg.engine.openai,
        &mut cfg.engine.gemini,
        &mut cfg.engine.claude,
        &mut cfg.engine.grok,
        &mut cfg.engine.deepseek,
        &mut cfg.engine.openrouter,
    ] {
        section.api_key_env = Some("PATH".to_owned());
    }
    cfg
}

/// By default the chat's model writes; and with the story tools off so it does
/// whatever the row says, since no turn can start a story.
#[test]
fn the_chats_model_writes_unless_a_cloud_is_chosen() {
    let mut chosen = cfg(StoryWriterMode::Claude, "claude-opus-5-6");
    assert_eq!(Writer::of(&cfg(StoryWriterMode::Shared, "")), Writer::Chat);
    assert!(Writer::of(&chosen).own().is_some());
    chosen.tools.story = false;
    assert_eq!(Writer::of(&chosen), Writer::Chat);
}

/// Every cloud writes on its own model, with the address and the sessions of its
/// own section — whatever the chat is on — and is named as the person knows it.
#[test]
fn a_cloud_writes_from_its_own_section() {
    for mode in StoryWriterMode::ALL {
        let Some(provider) = mode.cloud_provider() else {
            continue;
        };
        let mut cfg = cfg(mode, " a-model ");
        cfg.engine.mode = ServerMode::Managed;
        let writer = Writer::of(&cfg);
        let own = writer.own().expect("a writer of its own");
        assert_eq!((own.provider, own.model.as_str()), (provider, "a-model"));
        assert_eq!(own.base, provider.chat_base_url());
        assert_eq!(own.sessions, 1);
        assert_eq!(own.name(), format!("a-model ({})", provider.display_name()));
        assert_eq!(writer.missing(), None);
    }
    let mut cfg = cfg(StoryWriterMode::Claude, "a-model");
    cfg.engine.claude.url = Some("http://proxy".to_owned());
    cfg.engine.claude.sessions = 3;
    cfg.engine.gemini.url = Some("http://another".to_owned());
    let writer = Writer::of(&cfg);
    let own = writer.own().unwrap();
    assert_eq!((own.base.as_str(), own.sessions), ("http://proxy", 3));
}

/// The key stored for the provider is the writer's, over the variable.
#[test]
fn the_stored_key_is_the_writers() {
    let mut cfg = cfg(StoryWriterMode::Claude, "a-model");
    if crate::shared::secrets::put_key(&mut cfg.api_keys, "claude", "sk-stored", String::new)
        .is_err()
    {
        eprintln!("no machine key on this machine; skipped");
        return;
    }
    let writer = Writer::of(&cfg);
    assert_eq!(writer.own().unwrap().key, "sk-stored");
    let printed = format!("{writer:?}");
    assert!(!printed.contains("sk-stored"), "{printed}");
}

/// A cloud with no model, or no key, is a writer missing — never the chat's
/// model in its place — and each cloud keeps the model chosen on it.
#[test]
fn a_writer_without_a_model_or_a_key_is_missing() {
    let mut cfg = cfg(StoryWriterMode::Claude, "claude-opus-5-6");
    cfg.tools.story_writer.mode = StoryWriterMode::Gemini;
    let missing = |cfg: &AppConfig| Writer::of(cfg).missing();
    assert_eq!(
        missing(&cfg),
        Some(NoWriter::Model(CloudProvider::Gemini)),
        "Claude's model is not Gemini's"
    );
    cfg.tools.story_writer.mode = StoryWriterMode::Claude;
    assert_eq!(missing(&cfg), None, "and is kept for Claude");
    cfg.engine.claude.api_key_env = None;
    assert_eq!(missing(&cfg), Some(NoWriter::Key(CloudProvider::Claude)));
}

/// A run on a writer of its own is logged under its model, and takes neither the
/// window nor the decoding the settings name for the chat's engine; a run on the
/// chat's model takes both, as before.
#[test]
fn a_run_takes_the_chats_engine_only_with_the_chats_model() {
    let files = StoryFiles {
        db: PathBuf::from("s.db"),
        log: PathBuf::from("s.calls.db"),
    };
    let run = |writer: Writer| {
        StoryParams::of(
            &Default::default(),
            ServerMode::Managed,
            SpecType::DraftSimple,
            Some(8_192),
            writer,
        )
        .run((Uuid::nil(), "s", Uuid::nil()), &files, "gemma")
    };
    let chat = run(Writer::Chat);
    assert_eq!((chat.model.as_str(), chat.window), ("gemma", Some(8_192)));
    assert!(chat.fallback_only && chat.writer.is_none());
    let own = run(Writer::of(&cfg(StoryWriterMode::Claude, "claude-opus-5-6")));
    assert_eq!((own.model.as_str(), own.window), ("claude-opus-5-6", None));
    assert!(!own.fallback_only && own.writer.is_some());
}
