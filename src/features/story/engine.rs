//! The model port over the chat's own `EngineBackend` (docs/history/fabula.md §3;
//! docs/research/fabula-engine.md §8, §14 *Integration work*): every attempt
//! goes to the model and into the call log, under its address.
//!
//! - **Schema-constrained where the engine can, the fallback elsewhere.** A
//!   JSON call sends its schema as `ChatRequest::output_schema` when the
//!   backend says it enforces one (`EngineBackend::enforces_output_schema`,
//!   asked once per adapter), and the call log records `schema`; otherwise it
//!   records `fallback` (spec §8). The prompt carries the schema either way
//!   ([`super::port::system_with_schema`]), the reply is read leniently and
//!   validated, and an invalid one is repaired once.
//! - **Every attempt is recorded**, the failed ones too, with what the
//!   provider reported of its cost: what replay serves, what M1 measures and
//!   what T1's budget counts.
//! - **The answer's text, not its thoughts.** A thinking channel is the
//!   model's own, and only its length reaches the log.
//! - **The backend's own decorators stay.** A transient failure that
//!   `RetryBackend` absorbs never reaches the policy; one it gives up on does,
//!   and the policy tries once more (spec §8, *What still breaks a reply*).

use std::sync::Arc;
use std::time::Instant;

use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use super::port::{
    Answer, Attempt, Attempts, CallAddress, LlmPort, PortError, Prompt, Role, Turn, flattened,
    prompt_sha256, run_json, run_session, run_text,
};
use super::schema::Schema;
use crate::entities::sampling::SamplingConfig;
use crate::shared::api::contract::{
    ApiMessage, ChatChunk, ChatRequest, ChatStream, EngineBackend, FinishReason, OutputSchema,
    Reuse, Served, TokenUsage,
};
use crate::shared::session_budget::{SessionBudget, Shape};
use crate::shared::storage::story::{CallStatus, CallUsage, Mechanism, NewCall, RunLogWriter};
use crate::shared::tokens::estimate_prompt;

/// The run log's capability, shared between the adapter, which records the
/// calls, and the chapter's loop, which records the steps (spec §9).
pub type SharedLog = Arc<Mutex<RunLogWriter>>;

/// The port over a live engine.
pub struct EngineAdapter {
    backend: Arc<dyn EngineBackend>,
    log: SharedLog,
    model: String,
    sampling: SamplingConfig,
    /// A role's sampling in place of `sampling`: the characters' with
    /// thinking off, the World Master's with it on (spec §8, *Thinking is a
    /// role's setting*).
    roles: Vec<(Role, SamplingConfig)>,
    cancel: CancellationToken,
    /// The backend's answer to `enforces_output_schema`, asked once.
    enforces: tokio::sync::OnceCell<bool>,
    /// Never send the schema to the provider, whatever it can do.
    fallback_only: bool,
    /// The app's session budget, which every call takes as a background
    /// dialogue's lines do (docs/history/fabula.md §3): at `sessions = 1` a story's
    /// calls and the chat's turns take turns request by request. `None` — no
    /// budget, as the harnesses run.
    sessions: Option<Arc<SessionBudget>>,
    /// What a call costs where the provider names no price (Anthropic): the
    /// runner's list price, so that B0's equal cost is money there too
    /// (docs/history/fabula.md §6, T21). `None` — the provider's price or none.
    price: Option<ListPrice>,
}

/// A model's list price, in dollars a million tokens. Above `long.above`
/// tokens of prompt the whole call is priced at the long pair, as Haiku 5.5
/// is. A session's turns are read from the provider's cache and written to it
/// ([`Reuse::Soon`]), and both are priced against the plain prompt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListPrice {
    /// A million prompt tokens.
    pub input: f64,
    /// A million reply tokens.
    pub output: f64,
    /// What a token read from the cache costs, as a share of a plain one.
    pub read: f64,
    /// The price of a long prompt, where the model has one.
    pub long: Option<LongPrompt>,
}

/// What a token written to the cache for five minutes costs, as a share of a
/// plain one: every Claude model alike.
const CACHE_WRITE: f64 = 1.25;

/// The tokens a call is billed for.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Billed {
    /// The whole prompt, what was read and written included.
    pub input: u64,
    /// Its part read from the cache.
    pub read: u64,
    /// Its part written there.
    pub written: u64,
    /// The reply, its thinking included.
    pub output: u64,
}

/// The price of a call whose prompt runs past `above` tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LongPrompt {
    /// The prompt's tokens at most at the ordinary price.
    pub above: u64,
    /// A million prompt tokens past it.
    pub input: f64,
    /// A million reply tokens past it.
    pub output: f64,
}

impl ListPrice {
    /// The dollars of a call that billed `tokens`.
    pub fn cost(&self, tokens: Billed) -> f64 {
        let (i, o) = match self.long {
            Some(long) if tokens.input > long.above => (long.input, long.output),
            _ => (self.input, self.output),
        };
        let plain = tokens.input.saturating_sub(tokens.read + tokens.written);
        let prompt =
            plain as f64 + tokens.read as f64 * self.read + tokens.written as f64 * CACHE_WRITE;
        (prompt * i + tokens.output as f64 * o) / 1e6
    }
}

/// `usage`, `written` of whose prompt went to the cache, with the list price's
/// dollars where the provider gave none.
fn priced(mut usage: CallUsage, written: u64, price: Option<ListPrice>) -> CallUsage {
    if usage.cost_usd.is_none()
        && let (Some(price), Some(input), Some(output)) =
            (price, usage.input_tokens, usage.output_tokens)
    {
        usage.cost_usd = Some(price.cost(Billed {
            input,
            read: usage.cached_tokens.unwrap_or(0),
            written,
            output,
        }));
    }
    usage
}

impl EngineAdapter {
    /// An adapter that sends every call to `backend` with `sampling`, records
    /// it through `log` under the name `model`, and stops when `cancel` fires.
    pub fn new(
        backend: Arc<dyn EngineBackend>,
        log: RunLogWriter,
        model: impl Into<String>,
        sampling: SamplingConfig,
        cancel: CancellationToken,
    ) -> Self {
        Self::sharing(backend, Arc::new(Mutex::new(log)), model, sampling, cancel)
    }

    /// The same over a run log the caller shares: the chapter's loop
    /// records its steps through it while the adapter records the calls.
    pub fn sharing(
        backend: Arc<dyn EngineBackend>,
        log: SharedLog,
        model: impl Into<String>,
        sampling: SamplingConfig,
        cancel: CancellationToken,
    ) -> Self {
        Self {
            backend,
            log,
            model: model.into(),
            sampling,
            roles: Vec::new(),
            cancel,
            enforces: tokio::sync::OnceCell::new(),
            fallback_only: false,
            sessions: None,
            price: None,
        }
    }

    /// The same adapter on the fallback mechanism alone: for an engine that
    /// says it constrains and must not be asked to — a managed `llama-server`
    /// with a draft model, whose grammar crashes under `json_schema` (docs/history/
    /// fabula.md §5) — and for measuring one mechanism against the other.
    pub fn fallback_only(mut self) -> Self {
        self.fallback_only = true;
        self
    }

    /// The same adapter with every call under `sessions`.
    pub fn with_sessions(mut self, sessions: Arc<SessionBudget>) -> Self {
        self.sessions = Some(sessions);
        self
    }

    /// The same adapter pricing at `price` every call whose provider names
    /// no price.
    pub fn with_list_price(mut self, price: ListPrice) -> Self {
        self.price = Some(price);
        self
    }

    /// The same adapter with `sampling` for `role`'s calls.
    pub fn with_role_sampling(mut self, role: Role, sampling: SamplingConfig) -> Self {
        self.roles.retain(|(r, _)| *r != role);
        self.roles.push((role, sampling));
        self
    }

    /// The sampling `role`'s calls go out with.
    fn sampling_for(&self, role: Role) -> &SamplingConfig {
        self.roles
            .iter()
            .find(|(r, _)| *r == role)
            .map_or(&self.sampling, |(_, s)| s)
    }

    /// Whether a JSON call goes out schema-constrained.
    async fn constrained(&self) -> bool {
        !self.fallback_only
            && *self
                .enforces
                .get_or_init(|| self.backend.enforces_output_schema())
                .await
    }

    /// Gives the run log's capability back; none while another holder
    /// shares it.
    pub fn into_log(self) -> Option<RunLogWriter> {
        Arc::try_unwrap(self.log).ok().map(Mutex::into_inner)
    }
}

#[async_trait::async_trait]
impl LlmPort for EngineAdapter {
    async fn json(
        &self,
        call: &CallAddress,
        role: Role,
        schema: &Schema,
        prompt: &Prompt,
    ) -> Result<Value, PortError> {
        let constrained = self.constrained().await;
        let output_schema = constrained.then(|| {
            OutputSchema::new(role.as_str(), schema.to_json())
                .expect("a printed schema is one JSON value")
        });
        let mut live = Live {
            adapter: self,
            call,
            role,
            mechanism: if constrained {
                Mechanism::Schema
            } else {
                Mechanism::Fallback
            },
            output_schema,
            prompt_sha256: prompt_sha256(prompt, Some(schema)),
            reuse: Reuse::Never,
        };
        run_json(&mut live, &call.address, schema, prompt).await
    }

    async fn text(
        &self,
        call: &CallAddress,
        role: Role,
        prompt: &Prompt,
    ) -> Result<String, PortError> {
        let mut live = Live {
            adapter: self,
            call,
            role,
            mechanism: Mechanism::Text,
            output_schema: None,
            prompt_sha256: prompt_sha256(prompt, None),
            reuse: Reuse::Never,
        };
        run_text(&mut live, &call.address, prompt).await
    }

    async fn session(
        &self,
        call: &CallAddress,
        role: Role,
        system: &str,
        turns: &[Turn],
    ) -> Result<String, PortError> {
        let mut live = Live {
            adapter: self,
            call,
            role,
            mechanism: Mechanism::Text,
            output_schema: None,
            prompt_sha256: prompt_sha256(&flattened(system, turns), None),
            reuse: Reuse::Soon,
        };
        run_session(&mut live, &call.address, system, turns).await
    }
}

/// One call's attempts against the engine.
struct Live<'a> {
    adapter: &'a EngineAdapter,
    call: &'a CallAddress,
    role: Role,
    mechanism: Mechanism,
    /// Sent with every attempt when the provider constrains the decoding.
    output_schema: Option<OutputSchema>,
    prompt_sha256: String,
    /// A session's turns follow one another; a verdict or a text of its own has
    /// no next request.
    reuse: Reuse,
}

#[async_trait::async_trait]
impl Attempts for Live<'_> {
    async fn attempt(&mut self, attempt: &Attempt) -> Result<Answer, PortError> {
        let adapter = self.adapter;
        let request = ChatRequest {
            system: Some(attempt.system.clone()),
            messages: attempt
                .turns
                .iter()
                .map(|t| match t.role {
                    "assistant" => ApiMessage::assistant(t.content.clone()),
                    _ => ApiMessage::user(t.content.clone()),
                })
                .collect(),
            sampling: adapter.sampling_for(self.role).clone(),
            output_schema: self.output_schema.clone(),
            reuse: self.reuse,
            ..ChatRequest::default()
        };
        // A permit of the app's budget for the stream's length, priced as a
        // run's request is; a cancellation while waiting is the run's.
        let _session = match &adapter.sessions {
            Some(budget) => {
                let need = budget.price(
                    Shape::Run,
                    estimate_prompt(
                        request.system.as_deref(),
                        request.messages.iter().map(|m| m.content.as_str()),
                    ),
                    0,
                    request.sampling.max_tokens.map(|m| m as u64),
                );
                let Some(reservation) = budget.acquire(need, &adapter.cancel).await else {
                    return Err(PortError::Cancelled {
                        address: self.call.address.clone(),
                    });
                };
                Some(reservation)
            }
            None => None,
        };
        let started = Instant::now();
        let stream = adapter
            .backend
            .chat_stream(request, adapter.cancel.child_token())
            .await;
        let reply = collect(stream).await;
        let latency_ms = u64::try_from(started.elapsed().as_millis()).ok();
        let answer = reply.answer();
        tracing::info!(
            address = %self.call.address,
            attempt = attempt.number,
            status = ?answer.status,
            chars = answer.text.len(),
            thought_chars = reply.thought_chars,
            "story call"
        );
        let mut response = answer.to_json();
        response["thought_chars"] = json!(reply.thought_chars);
        // What the provider counted of the thinking, where it counts it apart:
        // a thought it does not show is still billed (docs/journal/
        // stories.md, PR 5's finding on Gemini 3.x).
        response["reasoning_tokens"] = json!(reply.usage.map(|u| u.reasoning_tokens));
        response["served_by"] = json!(reply.served.as_ref().and_then(|s| s.provider.clone()));
        let record = NewCall {
            run: self.call.run.clone(),
            address: self.call.address.clone(),
            attempt: attempt.number,
            role: self.role.as_str().to_owned(),
            model: adapter.model.clone(),
            params: serde_json::to_value(adapter.sampling_for(self.role)).unwrap_or(Value::Null),
            mechanism: self.mechanism,
            request: attempt.to_json(),
            prompt_sha256: self.prompt_sha256.clone(),
            response: Some(response),
            status: answer.status,
            usage: priced(reply.usage(), reply.written(), adapter.price),
            latency_ms,
        };
        adapter.log.lock().await.record_call(record).await?;
        Ok(answer)
    }
}

/// What one streamed reply brought.
#[derive(Default)]
struct Collected {
    text: String,
    thought_chars: usize,
    finish: Option<FinishReason>,
    error: Option<(String, bool)>,
    usage: Option<TokenUsage>,
    served: Option<Served>,
}

async fn collect(stream: anyhow::Result<ChatStream>) -> Collected {
    let mut reply = Collected::default();
    let mut stream = match stream {
        Ok(stream) => stream,
        Err(e) => {
            // The decorators below the adapter retried what could be retried.
            reply.error = Some((format!("{e:#}"), false));
            return reply;
        }
    };
    while let Some(chunk) = stream.next().await {
        match chunk {
            ChatChunk::Text(t) => reply.text.push_str(&t),
            ChatChunk::Thoughts(t) => reply.thought_chars += t.chars().count(),
            ChatChunk::Usage(u) => reply.usage = Some(u),
            ChatChunk::Served(s) => reply.served = Some(s),
            ChatChunk::Error { message, transient } => reply.error = Some((message, transient)),
            ChatChunk::Finished(reason) => {
                reply.finish = Some(reason);
                break;
            }
            ChatChunk::ThoughtsSignature(_)
            | ChatChunk::TextSignature(_)
            | ChatChunk::ToolCall(_)
            | ChatChunk::Retry { .. } => {}
        }
    }
    reply
}

impl Collected {
    fn answer(&self) -> Answer {
        let failed = |status, error: &str, transient| (status, Some(error.to_owned()), transient);
        let (status, error, transient) = match (&self.error, self.finish) {
            (Some((message, transient)), _) => {
                (CallStatus::Error, Some(message.clone()), *transient)
            }
            (None, Some(FinishReason::Stop | FinishReason::ToolCalls)) => {
                (CallStatus::Ok, None, false)
            }
            (None, Some(FinishReason::Length)) => (CallStatus::Cut, None, false),
            (None, Some(FinishReason::Filtered)) => (CallStatus::Refused, None, false),
            (None, Some(FinishReason::Cancelled)) => failed(CallStatus::Error, "cancelled", false),
            (None, Some(FinishReason::Error)) => failed(
                CallStatus::Error,
                "the provider ended the reply with an error",
                true,
            ),
            (None, None) => failed(
                CallStatus::Error,
                "the stream ended before the reply finished",
                true,
            ),
        };
        Answer {
            status,
            text: self.text.clone(),
            error,
            transient,
            cancelled: self.finish == Some(FinishReason::Cancelled),
        }
    }

    /// The prompt tokens written to the provider's cache; the call log has no
    /// column for them, so they are read for the price alone.
    fn written(&self) -> u64 {
        self.usage
            .and_then(|u| u.cache_write_tokens)
            .map_or(0, u64::from)
    }

    fn usage(&self) -> CallUsage {
        CallUsage {
            input_tokens: self.usage.map(|u| u64::from(u.prompt_tokens)),
            output_tokens: self.usage.map(|u| u64::from(u.completion_tokens)),
            cached_tokens: self.usage.and_then(|u| u.cached_tokens).map(u64::from),
            cost_usd: self
                .served
                .as_ref()
                .and_then(|s| s.cost_nanos)
                .map(|n| n as f64 / 1e9),
        }
    }
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
