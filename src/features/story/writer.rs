//! Who writes a story's chapters (docs/research/story-writer-model.md): the
//! chat's own model, or one of a cloud's chosen for it in the settings. Read
//! with the turn, so that a run goes out on what the settings said when it was
//! asked for; the client is built when the run starts.
//!
//! The writer's provider and model are all that is chosen. The key, the address
//! and the allowed sessions are the provider's, from its section of the chat
//! engine's settings, and the sampling is the engine's
//! ([`writer_sampling`](super::run::writer_sampling)).

use std::sync::Arc;

use crate::shared::api::cloud::{chat_base, cloud_client, resolve_api_key};
use crate::shared::api::contract::EngineBackend;
use crate::shared::api::retry::RetryBackend;
use crate::shared::config::{AppConfig, CloudProvider, SecretSlot};
use crate::shared::secrets::stored_key;

/// Who writes, as the settings name them.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Writer {
    /// The chat's model.
    #[default]
    Chat,
    /// A model of its own.
    Own(OwnWriter),
    /// One was chosen that cannot be asked. The chat's model does not take its
    /// place: the person would wait for one writer and be given another.
    Missing(NoWriter),
}

/// What the settings leave out of the writer they name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoWriter {
    /// No model is chosen for the provider.
    Model(CloudProvider),
    /// The provider has no key.
    Key(CloudProvider),
}

/// A writer of its own: a cloud's model and what its client is built from.
#[derive(Clone, PartialEq)]
pub struct OwnWriter {
    pub provider: CloudProvider,
    pub model: String,
    /// The streams the provider's section allows at once.
    pub sessions: u32,
    base: String,
    key: String,
    /// The gateway's provider-wide switch.
    attribution: bool,
}

/// Without the key: the parameters of a turn are printed by a failing test.
impl std::fmt::Debug for OwnWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnWriter")
            .field("provider", &self.provider)
            .field("model", &self.model)
            .field("sessions", &self.sessions)
            .field("base", &self.base)
            .finish_non_exhaustive()
    }
}

impl Writer {
    /// The writer `cfg` names. With the story tools off no key is decrypted for
    /// one that no turn can call.
    pub fn of(cfg: &AppConfig) -> Self {
        let chosen = &cfg.tools.story_writer;
        let Some(provider) = chosen.mode.cloud_provider().filter(|_| cfg.tools.story) else {
            return Writer::Chat;
        };
        let Some(model) = chosen.model() else {
            return Writer::Missing(NoWriter::Model(provider));
        };
        let section = cfg.engine.section(provider);
        let stored = chosen
            .secret_key()
            .and_then(|k| stored_key(&cfg.api_keys, &k.storage_name()));
        match resolve_api_key(stored.as_deref(), section.api_key_env.as_deref()) {
            Ok(key) => Writer::Own(OwnWriter {
                provider,
                model: model.to_owned(),
                sessions: section.sessions.max(1),
                base: chat_base(provider, section.url.as_deref()).to_owned(),
                key,
                attribution: cfg.openrouter.attribution,
            }),
            Err(_) => Writer::Missing(NoWriter::Key(provider)),
        }
    }

    /// The writer of its own, when that is who writes.
    pub fn own(&self) -> Option<&OwnWriter> {
        match self {
            Writer::Own(own) => Some(own),
            Writer::Chat | Writer::Missing(_) => None,
        }
    }

    /// What is missing of the writer chosen.
    pub fn missing(&self) -> Option<NoWriter> {
        match self {
            Writer::Missing(what) => Some(*what),
            Writer::Chat | Writer::Own(_) => None,
        }
    }
}

impl OwnWriter {
    /// The writer's client, retried as the chat's engine on a cloud is.
    pub fn backend(&self) -> Arc<dyn EngineBackend> {
        RetryBackend::wrap(cloud_client(
            self.provider,
            &self.base,
            self.key.clone(),
            &self.model,
            self.attribution,
        ))
    }

    /// The writer as the person is told of it: the model and whose it is.
    pub fn name(&self) -> String {
        format!("{} ({})", self.model, self.provider.display_name())
    }
}

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
