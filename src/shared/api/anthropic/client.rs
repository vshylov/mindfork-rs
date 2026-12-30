//! An HTTP client to the Anthropic Messages API (`platform.claude.com`), implementing
//! [`EngineBackend`]. A protocol separate from OpenAI (`/v1/messages`, headers
//! `x-api-key` + `anthropic-version`, event-based SSE). See ADR 0004, Phase 2.
//!
//! Anthropic has no embeddings — [`Embedder`](super::super::contract::Embedder) isn't
//! implemented here (RAG uses a separate embedder, ADR 0002).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use async_stream::stream;
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use tokio_util::sync::CancellationToken;

use super::wire::{self, AntDelta, AntStartBlock, AntStreamEvent, AntUsage, Mute};
use crate::shared::api::contract::{
    ChatChunk, ChatRequest, ChatStream, EngineBackend, FinishReason, ThinkingRef, ToolCallDelta,
    VisionSupport,
};
use crate::shared::api::effort::{self, EffortMemo, EffortWire};
use crate::shared::api::error::{self, EngineError, SUBJECT_ANTHROPIC};
use crate::shared::api::http;

/// The Anthropic API version (the mandatory `anthropic-version` header). Shared
/// with the model catalogue ([`super::super::catalogue`]), which sends the same
/// header — one spelling for the whole provider.
pub(crate) const ANTHROPIC_VERSION: &str = "2023-06-01";

/// A client to the Anthropic Messages API.
pub struct AnthropicClient {
    http: reqwest::Client,
    /// The base URL with no suffix (the client appends `/v1/messages`), e.g.
    /// `https://api.anthropic.com`.
    base_url: String,
    api_key: String,
    model: String,
    /// The effort levels this model has refused, and what it took in each
    /// one's place. The API's vocabulary has `xhigh` and `max`; which of them a
    /// model has is its own — the 4.6 generation has no `xhigh` — and its
    /// refusal says so. (The Models API publishes it too; why the refusal is
    /// read instead is on [`Self::open`].)
    efforts: EffortMemo,
    /// This model has refused adaptive thinking and taken a thinking budget —
    /// the 4.5 generation. From then on a thinking turn goes out in that shape
    /// at once. Set only once the budgeted request was accepted.
    budget_thinking: AtomicBool,
    /// The shape of thinking off this model took in place of `disabled` —
    /// `between_tools` on Sonnet 5.5, the lowest effort on a model that always
    /// thinks ([`Mute`]). Kept only once a request in it was accepted.
    mute: Mutex<Option<Mute>>,
}

impl AnthropicClient {
    pub fn new(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        Self {
            http: http::engine_client(),
            base_url,
            api_key: api_key.into(),
            model: model.into(),
            efforts: EffortMemo::default(),
            budget_thinking: AtomicBool::new(false),
            mute: Mutex::new(None),
        }
    }

    /// The shape this model was found to take for thinking off; none while it
    /// has not refused `disabled`. For the tests and smokes.
    #[cfg(test)]
    pub(super) fn mutes_as(&self) -> Option<Mute> {
        *self
            .mute
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether this model has been found to think within a budget rather than
    /// adaptively — unset while it has not refused the adaptive shape. For the
    /// tests and smokes, which must tell a turn that survived the refusal from
    /// one that never met it.
    #[cfg(test)]
    pub(super) fn thinks_within_a_budget(&self) -> bool {
        self.budget_thinking.load(Ordering::Relaxed)
    }

    /// Sends the request, and answers the two refusals a thinking turn can meet
    /// that are about the request's **shape** rather than its content.
    ///
    /// - An **effort level** the model does not have (`xhigh` on the 4.6
    ///   generation) — [`effort::send_asking_again`], the nearest listed.
    /// - **Adaptive thinking** on a model that has no such mode — the 4.5
    ///   generation, `claude-haiku-4-5` among it. The thinking switch is on by
    ///   default, so on such a model *every ordinary turn* was this `400`. The
    ///   request is made once more with a thinking budget
    ///   ([`wire::AntRequest::think_within_a_budget`]) and the shape is kept
    ///   for the client only once it was accepted.
    ///
    /// Both facts are published — `GET /v1/models/{id}` lists
    /// `capabilities.thinking.types` and `capabilities.effort` per model
    /// (measured 2026-10-01). They are read off the refusal anyway: a refused
    /// request is free and only a model that needs the other shape meets it,
    /// once per client, while asking ahead would cost every session a request
    /// and still need this path under it for the day that request fails.
    async fn open(
        &self,
        req: &ChatRequest,
        cancel: &CancellationToken,
    ) -> Result<Option<reqwest::Response>, EngineError> {
        let mut body = wire::build_request(req, &self.model, true);
        if self.budget_thinking.load(Ordering::Relaxed) {
            body.think_within_a_budget();
        }
        let learned = *self
            .mute
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(shape) = learned {
            body.mute_as(shape);
        }
        if body.is_muted() {
            return self.send_muted(&mut body, cancel).await;
        }
        let first = effort::send_asking_again(self, &mut body, cancel).await;
        let Err(refused) = &first else {
            return first;
        };
        if !(body.thinks_adaptively() && wire::refuses_adaptive_thinking(refused)) {
            return first;
        }
        tracing::info!(
            model = %self.model,
            "the model does not take adaptive thinking; asking again with a thinking budget"
        );
        body.think_within_a_budget();
        let second = effort::send_asking_again(self, &mut body, cancel).await;
        if matches!(second, Ok(Some(_))) {
            self.budget_thinking.store(true, Ordering::Relaxed);
        }
        second
    }

    /// Sends a muted turn, and answers the refusal of its shape (docs/history/fabula.md
    /// §4, *Thinking on Claude*): `disabled` first, then the shape the refusal
    /// names, at most twice — Sonnet 5.5 names `between_tools`, Opus 5.5 and
    /// Fable 5.1 take neither and are asked at their lowest effort. The shape
    /// is kept for the client once a request in it was accepted.
    async fn send_muted(
        &self,
        body: &mut wire::AntRequest,
        cancel: &CancellationToken,
    ) -> Result<Option<reqwest::Response>, EngineError> {
        let mut sent = effort::send_asking_again(self, body, cancel).await;
        for _ in 0..2 {
            let Err(refused) = &sent else {
                break;
            };
            let Some(next) = body
                .mute()
                .and_then(|shape| wire::refused_mute(refused, shape))
            else {
                break;
            };
            tracing::info!(model = %self.model, shape = ?next, "the model takes another thinking-off shape; asking again");
            body.mute_as(next);
            sent = effort::send_asking_again(self, body, cancel).await;
            if matches!(sent, Ok(Some(_))) {
                *self
                    .mute
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(next);
            }
        }
        sent
    }

    /// What this model has been found to take in place of the effort `wish` —
    /// unset while it has not refused it. For the tests and smokes, which must
    /// tell a turn that survived a refusal from one that never met it.
    #[cfg(test)]
    pub(super) fn learned(&self, wish: &str) -> Option<Option<&'static str>> {
        self.efforts.instead_of(wish)
    }
}

impl EffortWire for AnthropicClient {
    type Body = wire::AntRequest;

    fn model(&self) -> &str {
        &self.model
    }

    fn efforts(&self) -> &EffortMemo {
        &self.efforts
    }

    async fn send(
        &self,
        body: &wire::AntRequest,
        cancel: &CancellationToken,
    ) -> Result<Option<reqwest::Response>, EngineError> {
        let url = format!("{}/v1/messages", self.base_url);
        let request = self
            .http
            .post(&url)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .json(body);
        let Some(response) = http::send_cancellable(request, cancel).await? else {
            return Ok(None);
        };
        error::check_status(SUBJECT_ANTHROPIC, response)
            .await
            .map(Some)
    }

    /// The nearest level the refusal itself lists; with nothing listed the
    /// refusal is the answer.
    fn answer(&self, wish: &'static str, refused: &EngineError) -> Option<Option<&'static str>> {
        if !wire::refuses_effort(refused) {
            return None;
        }
        effort::nearest(wish, &effort::listed(&refused.message)).map(Some)
    }
}

/// Maps Anthropic's `stop_reason` to the domain [`FinishReason`].
fn map_stop_reason(s: &str) -> FinishReason {
    match s {
        "end_turn" | "stop_sequence" => FinishReason::Stop,
        "max_tokens" => FinishReason::Length,
        "tool_use" => FinishReason::ToolCalls,
        // The streaming classifiers stopped the reply.
        "refusal" => FinishReason::Filtered,
        _ => FinishReason::Stop,
    }
}

#[async_trait::async_trait]
impl EngineBackend for AnthropicClient {
    async fn chat_stream(&self, req: ChatRequest, cancel: CancellationToken) -> Result<ChatStream> {
        let Some(response) = self.open(&req, &cancel).await? else {
            return Ok(http::cancelled_stream());
        };

        let mut events = response.bytes_stream().eventsource();

        let s = stream! {
            // The input side (with the cache fields) arrives in message_start,
            // output_tokens — in message_delta.
            let mut start = AntUsage::default();
            loop {
                tokio::select! {
                    biased;
                    _ = cancel.cancelled() => {
                        yield ChatChunk::Finished(FinishReason::Cancelled);
                        break;
                    }
                    next = events.next() => {
                        match next {
                            None => {
                                yield ChatChunk::Finished(FinishReason::Stop);
                                break;
                            }
                            Some(Err(err)) => {
                                let message = error::chain_text(&err);
                                tracing::warn!(error = %message, "SSE stream error (anthropic)");
                                for chunk in ChatChunk::failure(message, true) { yield chunk; }
                                break;
                            }
                            Some(Ok(event)) => {
                                match serde_json::from_str::<AntStreamEvent>(&event.data) {
                                    Ok(AntStreamEvent::MessageStart { message }) => {
                                        if let Some(u) = message.usage {
                                            start = u;
                                        }
                                    }
                                    Ok(AntStreamEvent::ContentBlockStart {
                                        index,
                                        content_block: AntStartBlock::ToolUse { id, name },
                                    }) => {
                                        yield ChatChunk::ToolCall(ToolCallDelta { thought_signature: None,
                                            index,
                                            id: Some(id),
                                            name: Some(name),
                                            arguments: String::new(),
                                        });
                                    }
                                    Ok(AntStreamEvent::ContentBlockStart { .. }) => {}
                                    Ok(AntStreamEvent::ContentBlockDelta { index, delta }) => match delta {
                                        AntDelta::TextDelta { text } if !text.is_empty() => {
                                            yield ChatChunk::Text(text);
                                        }
                                        AntDelta::ThinkingDelta { thinking } if !thinking.is_empty() => {
                                            yield ChatChunk::Thoughts(thinking);
                                        }
                                        AntDelta::SignatureDelta { signature } if !signature.is_empty() => {
                                            yield ChatChunk::ThoughtsSignature(ThinkingRef {
                                                id: None,
                                                signature,
                                            });
                                        }
                                        AntDelta::InputJsonDelta { partial_json } => {
                                            yield ChatChunk::ToolCall(ToolCallDelta { thought_signature: None,
                                                index,
                                                id: None,
                                                name: None,
                                                arguments: partial_json,
                                            });
                                        }
                                        _ => {}
                                    },
                                    Ok(AntStreamEvent::MessageDelta { delta, usage }) => {
                                        let completion = usage.map(|u| u.output_tokens).unwrap_or(0);
                                        yield ChatChunk::Usage(start.token_usage(completion));
                                        let reason = delta
                                            .stop_reason
                                            .as_deref()
                                            .map(map_stop_reason)
                                            .unwrap_or(FinishReason::Stop);
                                        yield ChatChunk::Finished(reason);
                                        break;
                                    }
                                    // The documented way a failure arrives once the
                                    // stream is open: `overloaded_error` here is the
                                    // `529` that would have been the status code a
                                    // moment earlier.
                                    Ok(AntStreamEvent::Error { error: e }) => {
                                        let transient = error::stream_error_transient(&e.name, None);
                                        tracing::warn!(
                                            name = %e.name,
                                            transient,
                                            message = %e.message,
                                            "anthropic reported an error inside the stream"
                                        );
                                        let message = error::stream_error_text(&e.name, &e.message);
                                        for chunk in ChatChunk::failure(message, transient) { yield chunk; }
                                        break;
                                    }
                                    Ok(AntStreamEvent::Other) => {}
                                    Err(err) => {
                                        tracing::warn!(error = %err, data = %event.data, "failed to parse anthropic SSE chunk");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        };

        Ok(Box::pin(s))
    }

    /// Claude takes images on every current model, so the answer is static.
    ///
    /// Deliberately **not** a model-name allowlist: a hardcoded list of vision
    /// models goes stale the week after it is written and then lies confidently —
    /// the trap docs/research/grok-xai-provider.md recorded for reasoning detection.
    /// A genuinely text-only model returns a clear provider error on send, which is
    /// a far better failure than refusing an attach on a guess.
    async fn vision(&self) -> VisionSupport {
        VisionSupport::Supported
    }

    /// `output_config.format` is generally available, and every model of the
    /// two current generations takes it (docs/research/fabula-engine.md §8).
    /// Not a model-name list, for the reason [`Self::vision`] gives: a model that
    /// refuses the format fails its call with the provider's words.
    async fn enforces_output_schema(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::api::sse_stub::{self, collect, serve as serve_sse};

    /// The input side of the counter arrives in `message_start` and the output
    /// in `message_delta`; the cache fields ride the first and must survive to
    /// the second, summed into a whole prompt (docs/research/cached-tokens.md
    /// §4.2–§4.3).
    #[tokio::test]
    async fn the_cache_fields_of_message_start_reach_the_usage() {
        let base = serve_sse(&[
            r#"{"type":"message_start","message":{"usage":{"input_tokens":13,"cache_creation_input_tokens":2304,"cache_read_input_tokens":5067,"output_tokens":1}}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"pong"}}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":2}}"#,
        ]);
        let client = AnthropicClient::new(base, "k", "claude-x");
        let req = ChatRequest {
            messages: vec![crate::shared::api::contract::ApiMessage::user("hi")],
            ..Default::default()
        };
        let chunks = collect(client.chat_stream(req, Default::default()).await.unwrap()).await;
        let usage = chunks
            .iter()
            .find_map(|c| match c {
                ChatChunk::Usage(u) => Some(*u),
                _ => None,
            })
            .expect("usage");
        assert_eq!(usage.prompt_tokens, 13 + 2304 + 5067);
        assert_eq!(usage.cached_tokens, Some(5067));
        assert_eq!(usage.cache_write_tokens, Some(2304));
        assert_eq!(usage.completion_tokens, 2);
    }

    /// The headline defect: Anthropic sheds load *after* accepting the stream, and
    /// that event used to fall into `AntStreamEvent::Other` — so the connection then
    /// closed, the `None` arm reported `Finished(Stop)`, and an overloaded
    /// truncation was byte-for-byte a normal completion.
    #[tokio::test]
    async fn an_overloaded_error_mid_stream_ends_the_turn_as_an_error() {
        let base = serve_sse(&[
            r#"{"type":"message_start","message":{"usage":{"input_tokens":10}}}"#,
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Half an ans"}}"#,
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
        ]);
        let client = AnthropicClient::new(base, "k", "claude-x");
        let req = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![crate::shared::api::contract::ApiMessage::user("hi")],
            sampling: Default::default(),
            tools: vec![],
            ..Default::default()
        };
        let chunks = collect(client.chat_stream(req, Default::default()).await.unwrap()).await;

        assert!(
            chunks.contains(&ChatChunk::Text("Half an ans".into())),
            "the partial text still arrives: {chunks:?}"
        );
        let Some(ChatChunk::Error { message, transient }) = chunks
            .iter()
            .find(|c| matches!(c, ChatChunk::Error { .. }))
            .cloned()
        else {
            panic!("the error must reach the consumer, not just the log: {chunks:?}");
        };
        assert!(message.contains("overloaded_error"), "{message}");
        assert!(transient, "an overloaded provider is worth another attempt");
        assert_eq!(
            chunks.last(),
            Some(&ChatChunk::Finished(FinishReason::Error)),
            "and the turn must not end as a plain Stop: {chunks:?}"
        );
    }

    /// The other half of the same claim: a stream that ends normally must still end
    /// as `Stop`, with no error chunk invented.
    #[tokio::test]
    async fn a_clean_stream_still_finishes_without_an_error_chunk() {
        let base = serve_sse(&[
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"pong"}}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":2}}"#,
        ]);
        let client = AnthropicClient::new(base, "k", "claude-x");
        let req = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![crate::shared::api::contract::ApiMessage::user("hi")],
            sampling: Default::default(),
            tools: vec![],
            ..Default::default()
        };
        let chunks = collect(client.chat_stream(req, Default::default()).await.unwrap()).await;
        assert!(
            !chunks.iter().any(|c| matches!(c, ChatChunk::Error { .. })),
            "{chunks:?}"
        );
        assert_eq!(
            chunks.last(),
            Some(&ChatChunk::Finished(FinishReason::Stop))
        );
    }

    /// The streaming classifiers stop a reply with `stop_reason: "refusal"`: what
    /// arrived before it stays, and the turn ends as filtered rather than as a
    /// complete answer (docs/research/content-filter-finish.md).
    #[tokio::test]
    async fn a_refusal_ends_the_turn_as_filtered() {
        let base = serve_sse(&[
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Here is how"}}"#,
            r#"{"type":"message_delta","delta":{"stop_reason":"refusal"},"usage":{"output_tokens":3}}"#,
        ]);
        let client = AnthropicClient::new(base, "k", "claude-x");
        let chunks = collect(
            client
                .chat_stream(sse_stub::hello(), Default::default())
                .await
                .unwrap(),
        )
        .await;
        assert!(
            chunks.contains(&ChatChunk::Text("Here is how".into())),
            "{chunks:?}"
        );
        assert_eq!(
            chunks.last(),
            Some(&ChatChunk::Finished(FinishReason::Filtered))
        );
    }

    /// A whole reply: one word, and the reason it stopped.
    const REPLY: sse_stub::Canned = (
        "200 OK",
        "text/event-stream",
        "data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"pong\"}}\n\n\
         data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":2}}\n\n",
    );

    /// A thinking turn at the settings' `xhigh`.
    fn thinking_at_xhigh() -> ChatRequest {
        let mut req = sse_stub::hello();
        req.sampling.thinking = Some(true);
        req.sampling.reasoning_effort = Some(crate::entities::sampling::ReasoningEffort::XHigh);
        req
    }

    /// The 4.6 generation has `max` and no `xhigh`, and says so: the turn is
    /// asked again at the nearest level the refusal lists — `high`, the lower of
    /// the two it stands between — and the next turn asks for that at once.
    #[tokio::test]
    async fn a_refused_level_is_asked_again_as_the_nearest_listed() {
        let (url, stub) = sse_stub::serve_in_turn(&[
            (sse_stub::BAD_REQUEST, sse_stub::JSON, wire::EFFORT_REFUSED),
            REPLY,
            REPLY,
        ]);
        let client = AnthropicClient::new(url, "k", "claude-sonnet-4-6");
        for _ in 0..2 {
            let chunks = collect(
                client
                    .chat_stream(thinking_at_xhigh(), CancellationToken::new())
                    .await
                    .expect("the turn survives the refusal"),
            )
            .await;
            assert!(
                chunks.contains(&ChatChunk::Text("pong".into())),
                "{chunks:?}"
            );
        }
        let efforts: Vec<serde_json::Value> = stub
            .join()
            .unwrap()
            .iter()
            .map(|b| {
                let body: serde_json::Value = serde_json::from_str(b).unwrap();
                body["output_config"]["effort"].clone()
            })
            .collect();
        assert_eq!(efforts, ["xhigh", "high", "high"]);
        assert_eq!(client.learned("xhigh"), Some(Some("high")));
    }

    /// A `400` that is about neither the level nor the thinking shape is
    /// reported as it came, after one request.
    #[tokio::test]
    async fn another_refusal_of_a_thinking_turn_is_reported_as_it_came() {
        let (url, stub) = sse_stub::serve_in_turn(&[(
            sse_stub::BAD_REQUEST,
            sse_stub::JSON,
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"prompt is too long: 250000 tokens > 200000 maximum"}}"#,
        )]);
        let client = AnthropicClient::new(url, "k", "claude-haiku-4-5");
        let err = client
            .chat_stream(thinking_at_xhigh(), CancellationToken::new())
            .await
            .err()
            .expect("the refusal is the answer");
        assert!(err.to_string().contains("prompt is too long"), "{err}");
        assert_eq!(stub.join().unwrap().len(), 1);
        assert_eq!(client.learned("xhigh"), None);
        assert!(!client.thinks_within_a_budget());
    }

    /// The `thinking` object and the `output_config` of each request the stub
    /// was sent, in order.
    fn shapes_sent(bodies: &[String]) -> Vec<(serde_json::Value, serde_json::Value)> {
        bodies
            .iter()
            .map(|b| {
                let body: serde_json::Value =
                    serde_json::from_str(b).unwrap_or_else(|e| panic!("{e}: {b:?}"));
                (body["thinking"].clone(), body["output_config"].clone())
            })
            .collect()
    }

    /// The defect: the 4.5 generation has no adaptive thinking, the thinking
    /// switch is on by default, and so every ordinary turn on `claude-haiku-4-5`
    /// was a `400`. The turn completes on the second request, which thinks
    /// within a budget and carries no effort — and the next turn goes out in
    /// that shape at once.
    #[tokio::test]
    async fn refused_adaptive_thinking_is_asked_again_with_a_budget() {
        let (url, stub) = sse_stub::serve_in_turn(&[
            (
                sse_stub::BAD_REQUEST,
                sse_stub::JSON,
                wire::ADAPTIVE_REFUSED,
            ),
            REPLY,
            REPLY,
        ]);
        let client = AnthropicClient::new(url, "k", "claude-haiku-4-5");
        for _ in 0..2 {
            let mut req = thinking_at_xhigh();
            req.sampling.max_tokens = Some(16384);
            let chunks = collect(
                client
                    .chat_stream(req, CancellationToken::new())
                    .await
                    .expect("the turn survives the refusal"),
            )
            .await;
            assert!(
                chunks.contains(&ChatChunk::Text("pong".into())),
                "{chunks:?}"
            );
        }
        let budget =
            serde_json::json!({"type": "enabled", "budget_tokens": 8192, "display": "summarized"});
        assert_eq!(
            shapes_sent(&stub.join().unwrap()),
            [
                (
                    serde_json::json!({"type": "adaptive", "display": "summarized"}),
                    serde_json::json!({"effort": "xhigh"})
                ),
                (budget.clone(), serde_json::Value::Null),
                (budget, serde_json::Value::Null),
            ]
        );
        assert!(client.thinks_within_a_budget());
    }

    /// A budget refused too is the turn's error, and teaches the client
    /// nothing: the next turn starts from the adaptive shape again.
    #[tokio::test]
    async fn a_budget_that_was_refused_too_is_not_remembered() {
        let (url, stub) = sse_stub::serve_in_turn(&[
            (
                sse_stub::BAD_REQUEST,
                sse_stub::JSON,
                wire::ADAPTIVE_REFUSED,
            ),
            (
                sse_stub::BAD_REQUEST,
                sse_stub::JSON,
                r#"{"type":"error","error":{"type":"invalid_request_error","message":"thinking: Extra inputs are not permitted"}}"#,
            ),
            REPLY,
        ]);
        let client = AnthropicClient::new(url, "k", "claude-x");
        let err = client
            .chat_stream(thinking_at_xhigh(), CancellationToken::new())
            .await
            .err()
            .expect("both shapes were refused");
        assert!(err.to_string().contains("Extra inputs"), "{err}");
        assert!(!client.thinks_within_a_budget());
        collect(
            client
                .chat_stream(thinking_at_xhigh(), CancellationToken::new())
                .await
                .expect("the stub takes the third request"),
        )
        .await;
        let kinds: Vec<_> = shapes_sent(&stub.join().unwrap())
            .into_iter()
            .map(|(thinking, _)| thinking["type"].clone())
            .collect();
        assert_eq!(kinds, ["adaptive", "enabled", "adaptive"]);
    }

    #[test]
    fn stop_reason_mapping() {
        assert_eq!(map_stop_reason("end_turn"), FinishReason::Stop);
        assert_eq!(map_stop_reason("stop_sequence"), FinishReason::Stop);
        assert_eq!(map_stop_reason("max_tokens"), FinishReason::Length);
        assert_eq!(map_stop_reason("tool_use"), FinishReason::ToolCalls);
        assert_eq!(map_stop_reason("refusal"), FinishReason::Filtered);
        assert_eq!(map_stop_reason("weird"), FinishReason::Stop);
    }

    /// Every Claude model of the two current generations takes
    /// `output_config.format`, so the answer is static (docs/history/fabula.md §4, PR 3).
    #[tokio::test]
    async fn claude_constrains_a_reply_to_its_schema() {
        let client = AnthropicClient::new("http://127.0.0.1:9", "k", "claude-x");
        assert!(client.enforces_output_schema().await);
    }

    /// A muted turn: thinking off, as the application's muted turns send it.
    fn muted() -> ChatRequest {
        let mut req = sse_stub::hello();
        req.sampling.thinking = Some(false);
        req.sampling.reasoning_effort = Some(crate::entities::sampling::ReasoningEffort::None);
        req.sampling.reasoning_budget = Some(0);
        req
    }

    /// Two muted turns against a stub that answers with `replies` in turn; the
    /// `thinking` and `output_config` of every request it was sent.
    async fn two_muted_turns(
        model: &str,
        replies: &'static [sse_stub::Canned],
    ) -> (AnthropicClient, Vec<(serde_json::Value, serde_json::Value)>) {
        let (url, stub) = sse_stub::serve_in_turn(replies);
        let client = AnthropicClient::new(url, "k", model);
        for _ in 0..2 {
            let chunks = collect(
                client
                    .chat_stream(muted(), CancellationToken::new())
                    .await
                    .expect("the turn survives the refusals"),
            )
            .await;
            assert!(
                chunks.contains(&ChatChunk::Text("pong".into())),
                "{chunks:?}"
            );
        }
        let sent = shapes_sent(&stub.join().unwrap());
        (client, sent)
    }

    /// Haiku 5.5 and the generations before 5.5 take `disabled` (measured
    /// 2026-11-01): one request a turn, nothing learned.
    #[tokio::test]
    async fn a_muted_turn_goes_out_disabled() {
        let (client, sent) = two_muted_turns("claude-haiku-5-5", &[REPLY, REPLY]).await;
        let disabled = (
            serde_json::json!({"type": "disabled"}),
            serde_json::Value::Null,
        );
        assert_eq!(sent, [disabled.clone(), disabled]);
        assert_eq!(client.mutes_as(), None);
    }

    /// Sonnet 5.5 refuses `disabled` and names `between_tools`; the turn is
    /// asked again in it, and the next turn goes out in it at once.
    #[tokio::test]
    async fn a_model_that_names_between_tools_is_asked_in_it() {
        let (client, sent) = two_muted_turns(
            "claude-sonnet-5-5",
            &[
                (
                    sse_stub::BAD_REQUEST,
                    sse_stub::JSON,
                    wire::DISABLED_REFUSED_NAMING_BETWEEN_TOOLS,
                ),
                REPLY,
                REPLY,
            ],
        )
        .await;
        let between = (
            serde_json::json!({"type": "between_tools"}),
            serde_json::Value::Null,
        );
        assert_eq!(
            sent,
            [
                (
                    serde_json::json!({"type": "disabled"}),
                    serde_json::Value::Null
                ),
                between.clone(),
                between,
            ]
        );
        assert_eq!(client.mutes_as(), Some(Mute::BetweenTools));
    }

    /// Opus 5.5 and Fable 5.1 always think: `disabled` is refused, and the
    /// turn is asked with no `thinking` at the lowest effort, from then on at
    /// once.
    #[tokio::test]
    async fn a_model_that_always_thinks_is_asked_at_its_lowest_effort() {
        let (client, sent) = two_muted_turns(
            "claude-opus-5-5",
            &[
                (
                    sse_stub::BAD_REQUEST,
                    sse_stub::JSON,
                    wire::DISABLED_REFUSED,
                ),
                REPLY,
                REPLY,
            ],
        )
        .await;
        let lowest = (
            serde_json::Value::Null,
            serde_json::json!({"effort": "low"}),
        );
        assert_eq!(
            sent,
            [
                (
                    serde_json::json!({"type": "disabled"}),
                    serde_json::Value::Null
                ),
                lowest.clone(),
                lowest,
            ]
        );
        assert_eq!(client.mutes_as(), Some(Mute::LowestEffort));
    }

    /// The ladder has two steps at most: a `between_tools` refused too goes to
    /// the lowest effort, and a third refusal is the turn's error, with
    /// nothing learned from it.
    #[tokio::test]
    async fn the_ladder_ends_at_the_lowest_effort_and_a_refusal_there_is_the_error() {
        let (url, stub) = sse_stub::serve_in_turn(&[
            (
                sse_stub::BAD_REQUEST,
                sse_stub::JSON,
                wire::DISABLED_REFUSED_NAMING_BETWEEN_TOOLS,
            ),
            (
                sse_stub::BAD_REQUEST,
                sse_stub::JSON,
                wire::BETWEEN_TOOLS_REFUSED,
            ),
            (
                sse_stub::BAD_REQUEST,
                sse_stub::JSON,
                r#"{"type":"error","error":{"type":"invalid_request_error","message":"prompt is too long"}}"#,
            ),
        ]);
        let client = AnthropicClient::new(url, "k", "claude-x");
        let err = client
            .chat_stream(muted(), CancellationToken::new())
            .await
            .err()
            .expect("the last refusal is the answer");
        assert!(err.to_string().contains("prompt is too long"), "{err}");
        let sent = shapes_sent(&stub.join().unwrap());
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[2].1, serde_json::json!({"effort": "low"}));
        assert_eq!(client.mutes_as(), None);
    }
}

/// A manual smoke against the real Anthropic API. Marked `#[ignore]` — doesn't run in CI.
/// Run: `MINDFORK_ANTHROPIC_KEY=sk-ant-... cargo test anthropic -- --ignored`.
#[cfg(test)]
mod ignored_smoke {
    use super::*;
    use crate::entities::sampling::SamplingConfig;
    use crate::shared::api::contract::{ApiMessage, ApiToolCall, ThinkingBlock, ToolSchema};

    fn client_from_env() -> Option<AnthropicClient> {
        let key = std::env::var("MINDFORK_ANTHROPIC_KEY").ok()?;
        let model =
            std::env::var("MINDFORK_ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-opus-4-8".into());
        Some(AnthropicClient::new(
            "https://api.anthropic.com",
            key,
            model,
        ))
    }

    #[tokio::test]
    #[ignore = "requires MINDFORK_ANTHROPIC_KEY (live Anthropic API)"]
    async fn simple_generation() {
        let Some(client) = client_from_env() else {
            eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
            return;
        };
        let req = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: Some("You are a helpful assistant.".into()),
            messages: vec![ApiMessage::user("Reply with exactly: pong")],
            sampling: SamplingConfig {
                max_tokens: Some(64),
                ..Default::default()
            },
            tools: vec![],
            ..Default::default()
        };
        let mut stream = client.chat_stream(req, Default::default()).await.unwrap();
        let mut text = String::new();
        let mut finish = None;
        while let Some(chunk) = stream.next().await {
            match chunk {
                ChatChunk::Text(t) => text.push_str(&t),
                ChatChunk::Finished(r) => {
                    finish = Some(r);
                    break;
                }
                ChatChunk::Error { message, .. } => {
                    eprintln!("engine error: {message}");
                }
                _ => {}
            }
        }
        assert!(!text.is_empty(), "expected non-empty response");
        assert!(matches!(
            finish,
            Some(FinishReason::Stop | FinishReason::Length)
        ));
    }

    /// Image input (spec §9.10): a base64 `image` block reaches the model and is
    /// described. Verified live before the wire was written — see
    /// docs/research/multimodal-images.md §2.2.
    #[tokio::test]
    #[ignore = "requires MINDFORK_ANTHROPIC_KEY (live Anthropic API)"]
    async fn image_input_is_described() {
        let Some(client) = client_from_env() else {
            eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
            return;
        };
        let req = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![
                ApiMessage::user(crate::shared::api::VISION_PROMPT).with_images(vec![
                    crate::shared::api::ApiImage::new(
                        "image/png",
                        &crate::shared::api::blue_square_png_base64(),
                        None,
                    ),
                ]),
            ],
            sampling: SamplingConfig {
                max_tokens: Some(256),
                ..Default::default()
            },
            tools: vec![],
            ..Default::default()
        };
        let mut stream = client.chat_stream(req, Default::default()).await.unwrap();
        let mut text = String::new();
        while let Some(chunk) = stream.next().await {
            match chunk {
                ChatChunk::Text(t) => text.push_str(&t),
                ChatChunk::Error { message, .. } => eprintln!("engine error: {message}"),
                ChatChunk::Finished(_) => break,
                _ => {}
            }
        }
        eprintln!("anthropic vision reply: {text}");
        crate::shared::api::assert_sees_blue_square(&text, "anthropic");
    }

    /// Phase A: with thinking enabled, extended thinking runs and its signature
    /// arrives; the visible **summary is best-effort**.
    ///
    /// The original assertion — `display:"summarized"` implies non-empty
    /// "thoughts" — turned out not to be an invariant, and it had been failing:
    /// **measured** on `claude-opus-4-8` (2026-08-12, five runs, clean streams with
    /// no error chunk) the turn comes back `thoughts=0 chars, signature=380 chars,
    /// text=50 chars`. A signature that long only exists for a real thinking block,
    /// so thinking *did* happen — Anthropic simply summarized a short one to
    /// nothing. The deterministic claims are therefore the signature (which is also
    /// what the tool-use round-trip depends on, and which is empty if `thinking` is
    /// ever dropped from the request or `signature_delta` stops being parsed) and
    /// the answer itself; the summary is logged, not asserted. Same shape as the
    /// OpenAI Responses sibling, whose comment already said "on a trivial task the
    /// summary might be absent".
    ///
    /// `reasoning_effort: High` is kept for the reason its tool-use sibling states:
    /// `thinking:{type:"adaptive"}` lets the model decide *whether* to think, and
    /// without the nudge a trivial prompt can skip reasoning altogether — which
    /// would empty the signature too, and that assertion is the point of this smoke.
    #[tokio::test]
    #[ignore = "requires MINDFORK_ANTHROPIC_KEY (live Anthropic API)"]
    async fn extended_thinking_streams_thoughts_and_signature() {
        let Some(client) = client_from_env() else {
            eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
            return;
        };
        let req = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![ApiMessage::user(
                "Think step by step: what is 17 * 23? Show brief reasoning.",
            )],
            sampling: SamplingConfig {
                max_tokens: Some(2048),
                thinking: Some(true),
                reasoning_effort: Some(crate::entities::sampling::ReasoningEffort::High),
                ..Default::default()
            },
            tools: vec![],
            ..Default::default()
        };
        let mut stream = client.chat_stream(req, Default::default()).await.unwrap();
        let mut thoughts = String::new();
        let mut signature = String::new();
        let mut text = String::new();
        while let Some(chunk) = stream.next().await {
            match chunk {
                ChatChunk::Thoughts(t) => thoughts.push_str(&t),
                ChatChunk::ThoughtsSignature(r) => signature.push_str(&r.signature),
                ChatChunk::Text(t) => text.push_str(&t),
                ChatChunk::Finished(_) => break,
                ChatChunk::Error { message, .. } => {
                    eprintln!("engine error: {message}");
                }
                _ => {}
            }
        }
        eprintln!(
            "thoughts={} chars, signature={} chars, text={} chars",
            thoughts.len(),
            signature.len(),
            text.len()
        );
        if thoughts.is_empty() {
            eprintln!("note: the provider delivered no thinking summary for this turn");
        }
        assert!(
            !signature.is_empty(),
            "expected a thinking signature — extended thinking did not run \
             (thoughts={} chars, text={} chars)",
            thoughts.len(),
            text.len()
        );
        assert!(!text.is_empty(), "expected final answer");
    }

    /// Phase B: thinking + tool-use. The first round gives "thoughts"+a signature+a call; the second
    /// request resends the thinking block (with the signature) on an assistant turn with tool_use and
    /// the tool result — Anthropic must not return 400 (which is exactly what checks the signature).
    #[tokio::test]
    #[ignore = "requires MINDFORK_ANTHROPIC_KEY (live Anthropic API)"]
    async fn thinking_with_tool_use_round_trips_signature() {
        let Some(client) = client_from_env() else {
            eprintln!("skip: MINDFORK_ANTHROPIC_KEY not set");
            return;
        };
        let tool = ToolSchema {
            name: "get_weather".into(),
            description: "Get the current weather for a city.".into(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {"city": {"type": "string"}},
                "required": ["city"],
            }),
        };
        let sampling = SamplingConfig {
            max_tokens: Some(2048),
            thinking: Some(true),
            // High effort: nudge the model to actually think before the
            // call (otherwise on a trivial request adaptive thinking might
            // skip the reasoning — and there'd be no signature).
            reasoning_effort: Some(crate::entities::sampling::ReasoningEffort::High),
            ..Default::default()
        };
        // A prompt with an explicit reasoning step (picking a city) — so the model
        // generates a thinking block with a signature before calling the tool.
        let prompt = "Two candidate cities: Paris and Berlin. Reason briefly about \
             which one is the capital of France, then call the get_weather tool for \
             that city.";
        let round1 = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![ApiMessage::user(prompt)],
            sampling: sampling.clone(),
            tools: vec![tool.clone()],
            ..Default::default()
        };
        let mut stream = client
            .chat_stream(round1, Default::default())
            .await
            .unwrap();
        let mut thoughts = String::new();
        let mut signature = String::new();
        let mut acc = crate::shared::api::ToolCallAccumulator::default();
        let mut reason = FinishReason::Stop;
        while let Some(chunk) = stream.next().await {
            match chunk {
                ChatChunk::Thoughts(t) => thoughts.push_str(&t),
                ChatChunk::ThoughtsSignature(r) => signature.push_str(&r.signature),
                ChatChunk::ToolCall(d) => acc.push(d),
                ChatChunk::Finished(r) => {
                    reason = r;
                    break;
                }
                ChatChunk::Error { message, .. } => {
                    eprintln!("engine error: {message}");
                }
                _ => {}
            }
        }
        assert_eq!(
            reason,
            FinishReason::ToolCalls,
            "model should call the tool"
        );
        let calls = acc.finish();
        assert!(!calls.is_empty(), "expected a tool call");
        assert!(!signature.is_empty(), "expected a thinking signature");
        let call = &calls[0];

        // Second round: assistant(thinking+signature, tool_use) → tool_result.
        let round2 = ChatRequest {
            continue_final: false,
            output_schema: None,
            system: None,
            messages: vec![
                ApiMessage::user(prompt),
                ApiMessage::assistant_tool_calls(
                    "",
                    vec![ApiToolCall {
                        thought_signature: None,
                        id: call.id.clone(),
                        name: call.name.clone(),
                        arguments: call.arguments.clone(),
                    }],
                )
                .with_thinking_blocks(vec![ThinkingBlock {
                    text: thoughts.clone(),
                    signature: signature.clone(),
                    id: None,
                }]),
                ApiMessage::tool(&call.id, "18°C, sunny"),
            ],
            sampling,
            tools: vec![tool],
            ..Default::default()
        };
        let mut stream = client
            .chat_stream(round2, Default::default())
            .await
            .unwrap();
        let mut text = String::new();
        let mut finish = None;
        while let Some(chunk) = stream.next().await {
            match chunk {
                ChatChunk::Text(t) => text.push_str(&t),
                ChatChunk::Finished(r) => {
                    finish = Some(r);
                    break;
                }
                ChatChunk::Error { message, .. } => {
                    eprintln!("engine error: {message}");
                }
                _ => {}
            }
        }
        // If the signature hadn't been resent/were invalid, Anthropic would return 400
        // and chat_stream would yield Finished(Error) with empty text.
        assert!(
            matches!(finish, Some(FinishReason::Stop | FinishReason::Length)),
            "second round must succeed (signature round-trip), got {finish:?}"
        );
        assert!(
            !text.is_empty(),
            "expected a final answer after tool result"
        );
    }
}
