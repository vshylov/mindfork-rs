//! A cloud provider's chat client, built from what the settings hold for it:
//! the one place that knows which wire a provider speaks. The supervisor builds
//! the chat's and impersonation's engines with it, and the story engine the
//! writer's (docs/research/story-writer-model.md §3), which is why it lives
//! below both.

use std::sync::Arc;

use super::contract::EngineBackend;
use super::{AnthropicClient, GeminiClient, OpenAiClient, ResponsesClient};
use crate::shared::config::CloudProvider;

/// A structured API-key resolution error (no locale — the caller localizes it
/// itself). `NoName` — the key isn't saved and the name of the env variable
/// isn't set; `Missing` carries the name of a variable missing from the
/// environment.
#[derive(Debug)]
pub(crate) enum ApiKeyError {
    NoName,
    Missing(String),
}

/// Resolves the API key. Order (docs/research/api-key-storage.md §5, decision
/// point R3):
///
/// 1. **the saved key of this machine** (`stored`, already decrypted by the caller) —
///    it was entered by an explicit action in settings, the target user never sees env;
/// 2. fallback — the env variable named `api_key_env` (CI, power users, systems
///    without a machine-id).
///
/// The secret itself still doesn't sit on disk in plaintext: the saved key is
/// encrypted with the machine key (`shared::secrets`), the config holds ciphertext.
pub(crate) fn resolve_api_key(
    stored: Option<&str>,
    api_key_env: Option<&str>,
) -> Result<String, ApiKeyError> {
    if let Some(key) = stored.filter(|k| !k.is_empty()) {
        return Ok(key.to_string());
    }
    let var = api_key_env
        .filter(|v| !v.is_empty())
        .ok_or(ApiKeyError::NoName)?;
    held(std::env::var(var).ok()).ok_or_else(|| ApiKeyError::Missing(var.to_string()))
}

/// The key a variable holds. One set to nothing, as `KEY=` in a script leaves
/// it, holds none: taken for a key it was sent, and what should have been "no
/// key" came back as the provider's `401` (found live,
/// docs/research/story-writer-model.md §6).
fn held(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

/// The base URL a provider's chat client is given: the settings' override, or
/// the provider's native chat path (Gemini's `…/v1beta`, not the compat one its
/// embeddings take).
pub(crate) fn chat_base(provider: CloudProvider, url_override: Option<&str>) -> &str {
    url_override
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| provider.chat_base_url())
}

/// The OpenRouter gateway's client. Apart from [`cloud_client`] because the
/// supervisor asks this one whether its key is accepted, which the engine
/// contract has no question for. `attribution` — the gateway's provider-wide
/// switch.
pub(crate) fn gateway_client(
    base: &str,
    key: String,
    model: &str,
    attribution: bool,
) -> OpenAiClient {
    OpenAiClient::new(base)
        .with_api_key(Some(key))
        .with_model(Some(model.to_string()))
        .for_openrouter(attribution)
}

/// The chat client of `provider`, by the provider's protocol: OpenAI Responses API
/// (`ResponsesClient` — reasoning summaries, reasoning.effort, verbosity), Gemini
/// via native generateContent (`GeminiClient` — "thoughts" summaries,
/// thinkingLevel/thinkingBudget), the Anthropic Messages API (Claude), or —
/// uniquely — plain Chat Completions for Grok: xAI is the one cloud whose
/// OpenAI-compatible path already carries reasoning (`delta.reasoning_content`,
/// the field `OpenAiClient` parses for llama.cpp) and needs no thinking-signature
/// round-trip on tool use. See docs/research/grok-xai-provider.md. Not retried:
/// the caller wraps it ([`super::retry::RetryBackend`]).
pub(crate) fn cloud_client(
    provider: CloudProvider,
    base: &str,
    key: String,
    model: &str,
    attribution: bool,
) -> Arc<dyn EngineBackend> {
    match provider {
        CloudProvider::OpenAi => Arc::new(ResponsesClient::new(base, key, model.to_string())),
        CloudProvider::Gemini => Arc::new(GeminiClient::new(base, key, model.to_string())),
        CloudProvider::Claude => Arc::new(AnthropicClient::new(base, key, model.to_string())),
        CloudProvider::Grok => Arc::new(
            OpenAiClient::new(base)
                .with_api_key(Some(key))
                .with_model(Some(model.to_string()))
                .for_xai(),
        ),
        // DeepSeek's API is Chat Completions too, read in its own words
        // (docs/history/deepseek-mode.md §4.1).
        CloudProvider::DeepSeek => Arc::new(
            OpenAiClient::new(base)
                .with_api_key(Some(key))
                .with_model(Some(model.to_string()))
                .for_deepseek(),
        ),
        CloudProvider::OpenRouter => Arc::new(gateway_client(base, key, model, attribution)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_api_key_reads_env_and_reports_missing() {
        // PATH is set on every OS — a guaranteed positive case with no env mutation.
        assert!(resolve_api_key(None, Some("PATH")).is_ok());
        assert!(matches!(
            resolve_api_key(None, None),
            Err(ApiKeyError::NoName)
        ));
        match resolve_api_key(None, Some("MINDFORK_DEFINITELY_UNSET_VAR_42")) {
            Err(ApiKeyError::Missing(var)) => assert_eq!(var, "MINDFORK_DEFINITELY_UNSET_VAR_42"),
            _ => panic!("expected ApiKeyError::Missing"),
        }
    }

    /// A saved key takes priority over env (decision point R3) and works on its own —
    /// without the name of an env variable, which the target user never sets at all.
    #[test]
    fn stored_key_wins_over_env_and_works_without_it() {
        // Both a saved key and env exist → we take the saved one.
        assert_eq!(
            resolve_api_key(Some("sk-stored"), Some("PATH")).unwrap(),
            "sk-stored"
        );
        // Only the saved one (the env variable isn't set at all) → it's used.
        assert_eq!(
            resolve_api_key(Some("sk-stored"), None).unwrap(),
            "sk-stored"
        );
        // A missing env variable doesn't get in the way of the saved key.
        assert_eq!(
            resolve_api_key(Some("sk-stored"), Some("MINDFORK_DEFINITELY_UNSET_VAR_42")).unwrap(),
            "sk-stored"
        );
        // An empty saved key is equivalent to absence → fallback to env.
        assert!(resolve_api_key(Some(""), Some("PATH")).is_ok());
        assert!(matches!(
            resolve_api_key(Some(""), None),
            Err(ApiKeyError::NoName)
        ));
    }

    /// A variable that is set and empty holds no key.
    #[test]
    fn an_empty_variable_holds_no_key() {
        let of = |v: &str| held(Some(v.to_owned()));
        assert_eq!((of(""), of(" \n"), held(None)), (None, None, None));
        assert_eq!(of("sk-1").as_deref(), Some("sk-1"));
    }

    /// The settings' address wins, an empty one is none, and Gemini's is the
    /// native path rather than the one its embeddings take.
    #[test]
    fn the_chat_base_is_the_override_or_the_providers_own() {
        let own = |p| chat_base(p, None);
        assert_eq!(
            chat_base(CloudProvider::Claude, Some("http://p")),
            "http://p"
        );
        assert_eq!(
            chat_base(CloudProvider::Claude, Some("")),
            own(CloudProvider::Claude)
        );
        assert!(own(CloudProvider::Gemini).ends_with("/v1beta"));
    }
}
