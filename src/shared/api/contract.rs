//! The inference engine contract (`EngineBackend`) and its types. Hides the transport
//! (HTTP to an OpenAI-compatible server or a cloud provider) behind a trait —
//! testability (mock/replay) and the ability to swap the transport. See spec §6.1
//! and ADR 0004.

use std::pin::Pin;

use anyhow::Result;
use futures_util::Stream;
use tokio_util::sync::CancellationToken;

use crate::entities::sampling::SamplingConfig;

/// The role of a message in a request to the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiRole {
    /// The system role. The system message is passed via [`ChatRequest::system`],
    /// so it's never constructed as a message role — kept for the enum's completeness.
    #[allow(dead_code)]
    System,
    User,
    Assistant,
    Tool,
}

impl ApiRole {
    pub fn as_wire(self) -> &'static str {
        match self {
            ApiRole::System => "system",
            ApiRole::User => "user",
            ApiRole::Assistant => "assistant",
            ApiRole::Tool => "tool",
        }
    }
}

/// A tool call by the assistant (in the history of an assistant message). See spec §9.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApiToolCall {
    pub id: String,
    pub name: String,
    /// Arguments as a JSON string (that's how the server returns/accepts them).
    pub arguments: String,
    /// The thought signature tied to the call (Gemini 3 `thoughtSignature`). Needed for
    /// resending on tool-use: Gemini 3 requires it on `functionCall` parts (otherwise
    /// `400`). Other backends — `None` (Anthropic/OpenAI have one signature per turn, carried
    /// via [`ThinkingRef`]). See docs/research/gemini-native-client.md §2.3.
    pub thought_signature: Option<String>,
}

impl ApiToolCall {
    /// Why the call's arguments cannot be read, when they cannot: not empty, and not one
    /// JSON value. An empty string is a call with no arguments, not a broken one. A call cut
    /// short — a provider's stream that lost its end, a reply cut by the cap — arrives like
    /// this, and read as `{}` it reached the tool as a call with nothing in it: the model was
    /// told a field was missing and sent the same call again (docs/journal/engine.md, "a
    /// broken call is answered as broken").
    pub fn arguments_error(&self) -> Option<String> {
        let args = self.arguments.trim();
        if args.is_empty() {
            return None;
        }
        serde_json::from_str::<serde_json::Value>(args)
            .err()
            .map(|e| e.to_string())
    }
}

/// A reasoning block (extended thinking / reasoning item) for resending in history.
/// Needed by providers that require the reasoning to be returned along with the tool call
/// in the same turn, otherwise the round's next request returns `400`/degrades:
/// - **Anthropic**: a thinking block with `signature` on an assistant turn with `tool_use`
///   (see [`anthropic::wire`](super::anthropic));
/// - **OpenAI Responses**: a reasoning item (`id` + `encrypted_content`) right before
///   its own `function_call` (see [`openai::responses`](super::openai)).
///
/// A reply may carry **several** — gpt-5.6 returned two to five reasoning items in
/// half of the replies probed, each with its own id and ciphertext — and every one
/// is resent as its own item, in order ([`ApiMessage::thinking`]). Fusing them into
/// one (the contents concatenated under the last id) is what the API rejects with
/// `400 invalid_encrypted_content` (docs/journal/engine.md, the multi-item entry).
///
/// Other backends (llama.cpp Chat Completions) ignore the field. Not needed between turns
/// (reload/new request) — both providers only require it for the most
/// recent assistant turn, so it isn't persisted in the domain `Message`. `text` is what
/// the server sent (with `display:summarized` this is a summary), resent unchanged
/// (Anthropic); `id` is filled only by OpenAI Responses (Anthropic has `None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinkingBlock {
    pub text: String,
    /// The signature (Anthropic `signature`) or encrypted reasoning
    /// (OpenAI `encrypted_content`) — resent unchanged.
    pub signature: String,
    /// The reasoning item's id (OpenAI `rs_…`); `None` for Anthropic.
    pub id: Option<String>,
}

/// A reference to reasoning from the stream: the reasoning item's id (OpenAI `rs_…`,
/// `None` for Anthropic) and the signature/encrypted content. Arrives as the chunk
/// [`ChatChunk::ThoughtsSignature`], accumulates over the turn, then attaches to the
/// assistant message as [`ThinkingBlock`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThinkingRef {
    pub id: Option<String>,
    pub signature: String,
}

/// An image passed to the model as part of a message's content (spec §9.10).
///
/// Provider-agnostic on purpose: every backend takes base64 plus a MIME type, and each
/// wraps them differently (`image_url` with a `data:` URI for Chat Completions and xAI,
/// an `image`/`source` block for Anthropic, `inline_data` for Gemini, `input_image` for
/// Responses). See docs/research/multimodal-images.md §2.2 for the four verified shapes.
///
/// `data` is an [`Arc<str>`](std::sync::Arc) rather than a `String` because
/// [`super::retry::RetryBackend`] clones the whole [`ChatRequest`] per attempt: a
/// megabyte of base64 copied on every retry would be a real cost for no reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiImage {
    /// `image/png` or `image/jpeg` — normalized at attach time.
    pub mime: String,
    /// The payload, base64, without a `data:` prefix.
    pub data: std::sync::Arc<str>,
    /// A short text part emitted immediately **before** the image (`Image #1 — "a.png":`).
    /// Anthropic documents labelling images when several are present, and it is the only
    /// way a model can refer to one by the name the user sees in `/image list`. Built in
    /// the app layer, because it is prompt scaffold in the **profile** language (axis A)
    /// and the wire layer has no locale.
    pub label: Option<String>,
}

impl ApiImage {
    pub fn new(mime: impl Into<String>, data: &str, label: Option<String>) -> Self {
        Self {
            mime: mime.into(),
            data: std::sync::Arc::from(data),
            label,
        }
    }
}

/// A conversation message passed to the model.
#[derive(Debug, Clone)]
pub struct ApiMessage {
    pub role: ApiRole,
    pub content: String,
    /// Images carried by this message (spec §9.10). Empty for every message that has
    /// none, which is what keeps a text-only request byte-identical to what the app sent
    /// before the feature existed — see the wire builders.
    pub images: Vec<ApiImage>,
    /// The tool-call id (for the `Tool` role).
    pub tool_call_id: Option<String>,
    /// Tool calls (for the `Assistant` role that initiated a tool call).
    pub tool_calls: Vec<ApiToolCall>,
    /// The reasoning blocks (Anthropic extended thinking, OpenAI Responses reasoning
    /// items) for resending in the current agentic-loop turn, in the order the reply
    /// produced them. Set only on an assistant turn with `tool_use` (see
    /// [`ThinkingBlock`]); other backends ignore it. Empty by default; one block on
    /// Anthropic, one **per reasoning item** on Responses.
    pub thinking: Vec<ThinkingBlock>,
    /// The thought signature on an assistant reply's **text** (Gemini 3 and later put
    /// one on the last part of a reply without calls — in a stream, often an empty
    /// text part). Resent on the reply's text part; not enforced, recommended by
    /// Google ("performance may degrade" without it). Arrives as
    /// [`ChatChunk::TextSignature`] and is kept on the domain message, unlike
    /// [`thinking`](Self::thinking): it serves every later turn, not only the
    /// current one. A call's signature rides on the call ([`ApiToolCall`]).
    /// Other backends ignore it.
    pub thought_signature: Option<String>,
}

impl ApiMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: ApiRole::User,
            content: content.into(),
            tool_call_id: None,
            tool_calls: Vec::new(),
            thinking: Vec::new(),
            images: Vec::new(),
            thought_signature: None,
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: ApiRole::Assistant,
            content: content.into(),
            tool_call_id: None,
            tool_calls: Vec::new(),
            thinking: Vec::new(),
            images: Vec::new(),
            thought_signature: None,
        }
    }

    /// An assistant turn with tool calls (content can be empty).
    pub fn assistant_tool_calls(content: impl Into<String>, tool_calls: Vec<ApiToolCall>) -> Self {
        Self {
            role: ApiRole::Assistant,
            content: content.into(),
            tool_call_id: None,
            tool_calls,
            thinking: Vec::new(),
            images: Vec::new(),
            thought_signature: None,
        }
    }

    /// Attaches the reply's thinking blocks, in order (builder-style) — several on
    /// OpenAI Responses, see [`ThinkingBlock`].
    pub fn with_thinking_blocks(mut self, thinking: Vec<ThinkingBlock>) -> Self {
        self.thinking = thinking;
        self
    }

    /// Attaches the reply's text signature (builder-style). See
    /// [`thought_signature`](Self::thought_signature).
    pub fn with_thought_signature(mut self, signature: Option<String>) -> Self {
        self.thought_signature = signature;
        self
    }

    /// Attaches images to the message (builder-style). See [`ApiImage`].
    pub fn with_images(mut self, images: Vec<ApiImage>) -> Self {
        self.images = images;
        self
    }

    pub fn tool(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: ApiRole::Tool,
            content: content.into(),
            tool_call_id: Some(tool_call_id.into()),
            tool_calls: Vec::new(),
            thinking: Vec::new(),
            images: Vec::new(),
            thought_signature: None,
        }
    }
}

/// An OpenAI tool schema sent to the server (it returns valid
/// `tool_calls`). Tool implementations (`features/tools`) build it.
#[derive(Debug, Clone)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    /// JSON Schema of the parameters object.
    pub parameters: serde_json::Value,
}

/// A request for one generation turn.
#[derive(Debug, Clone, Default)]
pub struct ChatRequest {
    /// The system message (substituted first). See spec §6.2.
    pub system: Option<String>,
    /// The conversation (user/assistant/tool).
    pub messages: Vec<ApiMessage>,
    pub sampling: SamplingConfig,
    /// Schemas of the available tools (empty — no tool-calling). `tool_choice=auto`.
    pub tools: Vec<ToolSchema>,
    /// Continue the **trailing assistant message** in place instead of starting
    /// a new reply (`/continue`, spec §6.4). Only the OpenAI-compatible wire
    /// acts on it — llama.cpp continues such a tail by default and the explicit
    /// `continue_final_message` pair plus `enable_thinking:false` ride along
    /// for vLLM and thinking templates (research §2, §7.1); other wires ignore
    /// it, and [`ServerMode::supports_continuation`](crate::shared::config::ServerMode)
    /// keeps it from reaching them. `false` — a request byte-identical to
    /// before the field existed.
    pub continue_final: bool,
    /// The schema the reply must meet, held by the provider's schema-constrained
    /// decoding where the backend has one ([`EngineBackend::enforces_output_schema`]):
    /// `response_format` on Chat Completions, `output_config.format` on Anthropic,
    /// `text.format` on Responses, `responseJsonSchema` on Gemini
    /// (docs/research/fabula-engine.md §8). `None` — a request byte-identical to
    /// before the field existed.
    pub output_schema: Option<OutputSchema>,
    /// When a request that begins with this one is expected, for a provider that
    /// is asked for its prompt cache and bills it by the time it is kept.
    /// Anthropic alone reads it; every other wire caches by itself, and its
    /// request is byte-identical whatever this says.
    pub reuse: Reuse,
}

/// When the next request with the same beginning is expected
/// (docs/research/prompt-caching.md §9).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Reuse {
    /// By itself, within minutes: the rounds of a run, a story's session, a
    /// dialogue.
    #[default]
    Soon,
    /// After a person has read the reply and written the next message.
    AfterPerson,
    /// Never: a title, a summary, a verdict. A cache write is billed above the
    /// plain prompt, so it is not asked for.
    Never,
}

/// A schema for the reply, as the JSON text it was printed as.
///
/// The text goes to the wire as it is, never through a [`serde_json::Value`]: a
/// `Value` sorts its keys, and a schema's properties are the order a model writes
/// them in, so a sorted schema has a character act before it thinks
/// (docs/lessons.md §8).
#[derive(Debug, Clone)]
pub struct OutputSchema {
    /// What the schema is called. OpenAI requires a name of letters, digits, `_`
    /// and `-`, at most 64 of them, on both its wires; llama.cpp, Anthropic and
    /// Gemini do not read it.
    pub name: String,
    /// The schema itself.
    pub schema: Box<serde_json::value::RawValue>,
}

impl OutputSchema {
    /// A schema named `name` from its JSON text; an error when the text is not
    /// one JSON value.
    pub fn new(name: impl Into<String>, json: String) -> Result<Self, serde_json::Error> {
        Ok(Self {
            name: name.into(),
            schema: serde_json::value::RawValue::from_string(json)?,
        })
    }
}

/// The reason generation finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    Stop,
    Length,
    ToolCalls,
    Cancelled,
    Error,
    /// The provider's content filter stopped the reply (or refused the prompt).
    /// Not a failure — what arrived before it is kept — and not continuable, since
    /// resuming meets the same filter. Each client maps its own spelling here
    /// ([docs/research/content-filter-finish.md](../../../docs/research/content-filter-finish.md)).
    Filtered,
}

impl FinishReason {
    /// Maps the string `finish_reason` from the server response.
    pub fn from_wire(s: &str) -> Self {
        match s {
            "stop" => FinishReason::Stop,
            "length" => FinishReason::Length,
            "tool_calls" => FinishReason::ToolCalls,
            // OpenAI's own value, and one of the five OpenRouter normalises every
            // routed provider's reason into.
            "content_filter" => FinishReason::Filtered,
            _ => FinishReason::Stop,
        }
    }
}

/// What an endpoint's catalogue says about one model
/// ([docs/history/gateway-capabilities.md](../../../docs/history/gateway-capabilities.md)).
///
/// Every field is `Option` and every `None` means **"the catalogue did not say"**,
/// never "no" — a positive answer can narrow what the application offers, and
/// silence can never widen or invent. Measured on OpenRouter, which carries both
/// per model; llama.cpp lists neither
/// ([openrouter-external.md](../../../docs/research/openrouter-external.md) §8.1, M5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelCapabilities {
    /// The model's context window in tokens (`context_length`), used **as
    /// reported** — the same rule `/props` follows (spec §6.7).
    pub context_length: Option<u32>,
    /// The request parameters the endpoint says this model takes
    /// (`supported_parameters`), in the endpoint's own spelling — the translation
    /// to our field names lives in [`crate::entities::sampling`], because the two
    /// vocabularies differ (their `repetition_penalty` is our `repeat_penalty`).
    /// An empty list is read as silence: a catalogue that lists nothing is not
    /// claiming the model takes nothing.
    pub sampling_fields: Option<std::sync::Arc<[String]>>,
}

/// The token counter from the server response (the `usage` field). The server sends it
/// as the stream's final chunk when `stream_options.include_usage=true` is requested
/// (see the `openai::wire` module). Fields may be zero if the server didn't return them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TokenUsage {
    /// Tokens in the prompt (the request's context size) — the **whole** prompt,
    /// the part read from the provider's cache included, on every wire. Every
    /// reader means that: the counter, the compaction trigger, the budget's
    /// calibration, the prompt-cut judgment. Anthropic alone reports the cached
    /// part apart from `input_tokens`, and its client adds it back
    /// (docs/research/cached-tokens.md §4.2).
    pub prompt_tokens: u32,
    /// Tokens in the reply (generated by the model).
    pub completion_tokens: u32,
    /// Reasoning ("thoughts") tokens, already included in `completion_tokens`. Returned by
    /// reasoning providers (OpenAI Responses `output_tokens_details.reasoning_tokens`;
    /// OpenAI-compat/llama.cpp `completion_tokens_details.reasoning_tokens`). `0` —
    /// the provider doesn't separate them (Anthropic: "thoughts" are counted in `completion_tokens`).
    pub reasoning_tokens: u32,
    /// The prompt's processing as the engine measured it — `llama-server`'s
    /// `timings` on the stream's last chunk: the tokens actually processed,
    /// **net of the prefix cache**, and the time they took. `None` from every
    /// other provider. What the slow-prefill note is computed from
    /// (docs/research/slow-prefill-detection.md §3.1).
    pub prefill: Option<Prefill>,
    /// How much of `prompt_tokens` the provider read from its prompt cache.
    /// `None` — the wire said nothing (a server that does not report);
    /// `Some(0)` — it said, and nothing was reused. The two are kept apart on
    /// purpose: a miss that reads like silence is a broken prefix nobody sees
    /// (docs/research/cached-tokens.md §4.1).
    pub cached_tokens: Option<u32>,
    /// How much of `prompt_tokens` the provider wrote into its cache — billed
    /// above the input price on OpenAI 5.6+ and Anthropic, where a broken
    /// prefix shows as writes rather than missing reads. `None` — not reported
    /// (Gemini has no such figure).
    pub cache_write_tokens: Option<u32>,
}

impl TokenUsage {
    /// The `round usage` log line of one request: its `kind` (`turn`, `title`,
    /// `roll`, `impersonation`, `summary`, `background`), the prompt, and what
    /// the provider read from its cache and wrote to it
    /// (docs/research/cached-tokens.md §9, F6). Called **once per request,
    /// after its stream** — a wire can report usage on every chunk (Gemini).
    /// The muted turns have nowhere else to show it: a broken prefix on a roll,
    /// which re-sends the whole conversation, is the costliest miss there is.
    pub fn log_round(&self, kind: &'static str) {
        tracing::info!(
            kind,
            prompt = self.prompt_tokens,
            cached = ?self.cached_tokens,
            written = ?self.cache_write_tokens,
            "round usage"
        );
    }
}

/// A prompt's processing, measured by the engine: `tokens` processed (the
/// cached prefix excluded) in `ms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Prefill {
    pub tokens: u32,
    pub ms: u32,
}

impl Prefill {
    /// Prompt tokens per second, `None` when nothing was processed or the
    /// clock read zero.
    pub fn tokens_per_second(self) -> Option<f64> {
        (self.tokens > 0 && self.ms > 0)
            .then(|| f64::from(self.tokens) * 1000.0 / f64::from(self.ms))
    }

    /// Keeps the larger of two samples by tokens processed — the one rule
    /// every holder of "the largest prefill sample" applies: a turn's rounds
    /// and its tools' own requests, a silent loop's rounds and tools
    /// (docs/research/page-summary-usage.md §3.2). `None` changes nothing;
    /// a tie keeps what was there.
    pub fn keep_larger(kept: &mut Option<Prefill>, sample: Option<Prefill>) {
        if let Some(p) = sample
            && kept.is_none_or(|k| p.tokens > k.tokens)
        {
            *kept = Some(p);
        }
    }
}

/// Who served a request and what it cost, where the endpoint says so — a
/// **gateway** does (OpenRouter names the routed provider on every chunk and
/// puts its own meter's figure on the last one); nothing else does.
///
/// Recorded on the message and not yet shown anywhere
/// (docs/research/openrouter-mode.md, fork F11): the provider is what a "the
/// model went mad" report turns on, since through a gateway the tool-call
/// parsing belongs to whoever was routed to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Served {
    /// The routed provider, as the gateway spells it (`"Amazon Bedrock"`).
    pub provider: Option<String>,
    /// The request's cost in billionths of a dollar — an integer, so that it
    /// sums and compares exactly.
    pub cost_nanos: Option<u64>,
}

/// A tool-call delta from the stream (accumulated by `index`). See spec §6.3.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolCallDelta {
    pub index: usize,
    /// The call's id (usually in the first delta).
    pub id: Option<String>,
    /// The function name (usually in the first delta).
    pub name: Option<String>,
    /// A delta of the arguments string (concatenated).
    pub arguments: String,
    /// The call's thought signature (Gemini 3 `thoughtSignature`). Only the Gemini client
    /// emits it (others give `None`); accumulates into [`ApiToolCall::thought_signature`].
    pub thought_signature: Option<String>,
}

/// An incremental fragment of the model's response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatChunk {
    /// A delta of the main text.
    Text(String),
    /// A delta of "thoughts" (reasoning).
    Thoughts(String),
    /// A reference to reasoning (Anthropic `signature_delta` / an OpenAI reasoning item).
    /// Needed to resend the thinking block on an assistant turn with a tool call
    /// (see [`ThinkingBlock`]). Backends without extended thinking don't emit it.
    ThoughtsSignature(ThinkingRef),
    /// The thought signature on the reply's text (Gemini `thoughtSignature` on a
    /// part that is not a call) — kept on the message and resent with its text on
    /// every later turn ([`ApiMessage::thought_signature`]). Only the Gemini client
    /// emits it; carries no content, so a consumer may ignore it.
    TextSignature(String),
    /// A tool-call delta (the server parses `<tool_call>` itself).
    ToolCall(ToolCallDelta),
    /// The token counter (`usage`) — usually a separate chunk before finishing.
    Usage(TokenUsage),
    /// Who served the request and what it cost ([`Served`]) — a gateway's
    /// answer, sent once, beside the token counter. Carries no content, so a
    /// consumer may ignore it.
    Served(Served),
    /// The turn failed **after** the stream was already open.
    ///
    /// This is the stream's error channel, and it exists because such a failure
    /// cannot be returned as `Err`: the caller already holds the stream. Every
    /// client yields it immediately before `Finished(`[`FinishReason::Error`]`)`,
    /// so a consumer that only watches `Finished` behaves exactly as it did
    /// before.
    ///
    /// Before it existed, an in-stream failure was a `tracing::warn!` and nothing
    /// more: a reply cut off mid-sentence was indistinguishable from a finished
    /// one — Anthropic's in-stream `error` event (its `529 overloaded_error`
    /// arrives this way), an OpenAI-shaped error object inside a `200` stream from
    /// llama.cpp, a Gemini error payload, a dropped connection. See
    /// docs/research/cloud-retry-backoff.md §1.2.
    ///
    /// `transient` says whether another attempt could succeed
    /// ([`stream_error_transient`](super::error::stream_error_transient)). Nothing
    /// reads it yet — the retry decorator (stage 2 of that research) is its
    /// consumer; it is carried now so the clients' classification lives in one
    /// place from the start.
    Error { message: String, transient: bool },
    /// A transient failure is being retried, and the next attempt starts in
    /// `delay`.
    ///
    /// Emitted by [`RetryBackend`](super::retry::RetryBackend) *before* it waits,
    /// so the UI can say what is happening while it happens rather than after —
    /// silence for up to [`RETRY_AFTER_CAP`](super::retry::RETRY_AFTER_CAP) is the
    /// door left open (docs/lessons.md §4). `attempt` is the one about to start and
    /// counts from 2; `max` is the total a turn gets.
    ///
    /// Never carries content, so a consumer may ignore it: the turn either
    /// continues normally afterwards or ends with [`ChatChunk::Error`].
    Retry {
        attempt: u32,
        max: u32,
        delay: std::time::Duration,
    },
    /// Generation finished.
    Finished(FinishReason),
}

impl ChatChunk {
    /// The pair of chunks that ends a failed stream: the reason, then the
    /// terminator.
    ///
    /// The **ordering is a contract**, which is why it lives here rather than
    /// being spelled out at each of the eight places a client gives up (four
    /// transport drops, four provider error payloads). A consumer that watches
    /// only [`Finished`](ChatChunk::Finished) must still see it — that is what
    /// keeps this addition backwards-compatible — and a client that yielded the
    /// error alone would leave the turn generating forever.
    pub fn failure(message: String, transient: bool) -> [ChatChunk; 2] {
        [
            ChatChunk::Error { message, transient },
            ChatChunk::Finished(FinishReason::Error),
        ]
    }
}

/// An accumulator of tool calls from streaming deltas (by `index`).
#[derive(Debug, Default)]
pub struct ToolCallAccumulator {
    calls: Vec<ApiToolCall>,
}

impl ToolCallAccumulator {
    pub fn push(&mut self, delta: ToolCallDelta) {
        let index = self.slot_for(&delta);
        while self.calls.len() <= index {
            self.calls.push(ApiToolCall::default());
        }
        let call = &mut self.calls[index];
        if let Some(id) = delta.id
            && !id.is_empty()
        {
            call.id = id;
        }
        if let Some(name) = delta.name
            && !name.is_empty()
        {
            call.name = name;
        }
        // The thought signature (Gemini) arrives together with the call — store it on it.
        if let Some(sig) = delta.thought_signature
            && !sig.is_empty()
        {
            call.thought_signature = Some(sig);
        }
        call.arguments.push_str(&delta.arguments);
    }

    /// The call a delta belongs to. One that opens a new index with neither an id nor a
    /// name, while the call before it holds arguments that are not one JSON value yet, is
    /// that call's continuation: Nebius (vLLM 0.22) sends a call's last argument fragment
    /// under the next index, and kept apart it was a nameless gap, dropped, with the call
    /// cut short (docs/journal/engine.md, "a call's arguments split across two indices").
    /// A second call opens with its name, and a call whose arguments parse is never
    /// extended.
    fn slot_for(&self, delta: &ToolCallDelta) -> usize {
        let blank = |s: &Option<String>| s.as_deref().is_none_or(str::is_empty);
        match self.calls.last() {
            Some(prev)
                if delta.index >= self.calls.len()
                    && blank(&delta.id)
                    && blank(&delta.name)
                    && !prev.name.is_empty()
                    && serde_json::from_str::<serde_json::Value>(&prev.arguments).is_err() =>
            {
                self.calls.len() - 1
            }
            _ => delta.index,
        }
    }

    /// Returns the assembled calls (dropping nameless "gaps").
    pub fn finish(self) -> Vec<ApiToolCall> {
        self.calls
            .into_iter()
            .filter(|c| !c.name.is_empty())
            .collect()
    }
}

/// An accumulator of the reasoning references a round streams
/// ([`ChatChunk::ThoughtsSignature`]), one entry per block to resend.
///
/// Two shapes arrive. **OpenAI Responses** sends a reference **with an id** per
/// reasoning item, and a reply may carry several (gpt-5.6: two to five in half
/// the replies probed) — each is its own entry, in order, because the API
/// verifies every item's ciphertext under its own id and rejects a fusion of two
/// with `400 invalid_encrypted_content`. **Anthropic** sends the signature of its
/// one thinking block **without an id**; an id-less reference appends to a
/// trailing id-less entry — a signature split across deltas stays one block, the
/// behaviour the loop had before the accumulator existed.
#[derive(Debug, Default)]
pub struct ThinkingAccumulator {
    refs: Vec<ThinkingRef>,
}

impl ThinkingAccumulator {
    pub fn push(&mut self, r: ThinkingRef) {
        match (r.id, self.refs.last_mut()) {
            (None, Some(last)) if last.id.is_none() => last.signature.push_str(&r.signature),
            (id, _) => self.refs.push(ThinkingRef {
                id,
                signature: r.signature,
            }),
        }
    }

    /// The references in the order they arrived.
    pub fn finish(self) -> Vec<ThinkingRef> {
        self.refs
    }
}

/// A stream of reply fragments.
pub type ChatStream = Pin<Box<dyn Stream<Item = ChatChunk> + Send>>;

/// The inference engine (chat). Implementations: an HTTP client to an
/// OpenAI-compatible server ([`super::openai::OpenAiClient`]), the cloud wires
/// ([`super::openai::ResponsesClient`], [`super::anthropic::AnthropicClient`],
/// [`super::gemini::GeminiClient`]), the retrying wrapper
/// ([`super::retry::RetryBackend`]) and a mock for tests.
#[async_trait::async_trait]
pub trait EngineBackend: Send + Sync {
    /// A streaming single-turn request. Cancellation — via `cancel`.
    async fn chat_stream(&self, req: ChatRequest, cancel: CancellationToken) -> Result<ChatStream>;

    /// The engine's own context window in tokens, when it can say — the budget
    /// history compression measures itself against (spec §6.7, sub-decision S1
    /// of docs/research/history-compression.md).
    ///
    /// "What window does this engine have" is engine knowledge, so it belongs on
    /// the engine contract (ADR 0004) rather than in the layer above: the
    /// orchestrator asks and stays provider-agnostic. The default is `None` —
    /// **"cannot say", never "unlimited"** — so a backend that has no way to
    /// answer leaves auto-compaction inactive rather than acting on a guess. Only
    /// [`super::openai::OpenAiClient`] overrides it (llama.cpp's `/props`); the
    /// cloud protocols have no such endpoint and model windows are free-form
    /// (§11), so there the answer comes from an explicit setting or not at all.
    ///
    /// Called rarely — once per applied engine, re-asked when readiness flips —
    /// so a network round trip here is not on any hot path.
    async fn context_budget(&self) -> Option<u32> {
        None
    }

    /// What the **endpoint's own catalogue** says about the model this backend is
    /// configured for, when it says anything at all.
    ///
    /// The default is `None` — "did not say" — and everything downstream treats
    /// it that way: a silent catalogue leaves the window unknown and every
    /// sampling field offered, i.e. exactly the behaviour that shipped before
    /// this existed. Only [`super::openai::OpenAiClient`] overrides it, off the
    /// `GET /v1/models` it already fetches for the model's name; a llama.cpp
    /// answers that endpoint without either key, which is the same "did not say".
    ///
    /// Asked on the same schedule as [`Self::context_budget`] — once per applied
    /// engine, in the background — and by the same background task, so a gateway
    /// is not asked the same question twice
    /// ([docs/history/gateway-capabilities.md](../../../docs/history/gateway-capabilities.md) §3).
    async fn model_capabilities(&self) -> Option<ModelCapabilities> {
        None
    }

    /// Whether this engine can accept images in a request (spec §9.10).
    ///
    /// Same shape and the same reasoning as [`context_budget`](Self::context_budget):
    /// capability is engine knowledge, so it is answered here rather than guessed by the
    /// layer above. The default is [`VisionSupport::Unknown`] — "cannot say", never
    /// "no" — because the honest answer for an arbitrary OpenAI-compatible server is that
    /// we do not know, and refusing an attach on that basis would be wrong for every
    /// vLLM/LM Studio user running a vision model.
    ///
    /// [`super::openai::OpenAiClient`] overrides it with llama.cpp's `/props`
    /// (`modalities.vision`), which is the same fetch `context_budget` already makes, and
    /// then with the model's catalogue entry — OpenRouter's, and DeepSeek's own list,
    /// which answer both ways; xAI's entry does not say, so Grok stays `Unknown`
    /// (docs/research/effort-tiers.md §9.4). The OpenAI, Anthropic and Gemini backends
    /// answer [`VisionSupport::Supported`] statically, since every current-generation
    /// model on those three takes images and a legacy text-only model produces a clear
    /// provider error on send. A model-name allowlist is
    /// deliberately not used — it goes stale and then lies, the trap
    /// docs/research/grok-xai-provider.md recorded for reasoning detection.
    async fn vision(&self) -> VisionSupport {
        VisionSupport::Unknown
    }

    /// What the engine says it is running, when it can say — the name shown on
    /// the feed and recorded in a message's metadata snapshot (spec §11.3) for a
    /// server the user connected to without naming its model.
    ///
    /// The third question of the same shape as [`context_budget`](Self::context_budget)
    /// and [`vision`](Self::vision), and for the same reason: what model is
    /// loaded is engine knowledge, so it is answered here rather than guessed
    /// above. The default is `None` — **"cannot say", never a placeholder** — and
    /// a caller that gets it shows nothing, exactly as it did before this method
    /// existed.
    ///
    /// Only [`super::openai::OpenAiClient`] overrides it: the cloud backends are
    /// unreachable without a configured model name, so there is never a blank to
    /// fill. The answer is already display-shaped
    /// ([`gguf::display_id`](crate::shared::gguf::display_id)) — a bare
    /// `llama-server` answers with the whole `-m` path.
    ///
    /// Asked once per applied engine (and again when readiness flips), never per
    /// turn. See docs/research/external-model-name.md §4.
    async fn model_id(&self) -> Option<String> {
        None
    }

    /// How many requests the engine can serve at once, when it can say — the
    /// slot count a `llama-server` reports as `total_slots` on `/props`. Shown
    /// next to the `sessions` field of the settings screen as a hint; never
    /// applied to it (spec §11.6, docs/research/parallel-subagents.md fork F8).
    ///
    /// The fourth question of the same shape as
    /// [`context_budget`](Self::context_budget), with the same default — `None`,
    /// **"cannot say"** — because no cloud protocol and no other local server
    /// has an endpoint for it, and the app sends what the user typed either
    /// way. Only [`super::openai::OpenAiClient`] overrides it, from the fetch
    /// the three questions above already make.
    async fn parallel_slots(&self) -> Option<u32> {
        None
    }

    /// Which local server this is, when it is one the app knows by name —
    /// Ollama or LM Studio (docs/research/local-servers.md §4, stage 1). What
    /// the app tells the user about the server's window names that server's own
    /// setting, and what its silent cut loses, and the two servers differ in
    /// both.
    ///
    /// The fifth question of the same shape as
    /// [`context_budget`](Self::context_budget), with the same kind of default:
    /// [`ServerKind::Other`] — "not one the app knows", never a guess. Only
    /// [`super::openai::OpenAiClient`] overrides it, and each answer rests on a
    /// field only that server sends: LM Studio answers every unknown path `200`,
    /// so a status alone would name it whatever was asked.
    async fn server_kind(&self) -> ServerKind {
        ServerKind::Other
    }

    /// Whether this engine holds a reply to [`ChatRequest::output_schema`] by
    /// schema-constrained decoding, so that its sampler cannot write what the
    /// schema forbids (docs/research/fabula-engine.md §8).
    ///
    /// The sixth question of the same shape as
    /// [`context_budget`](Self::context_budget), with a default that errs the
    /// safe way: `false`. A caller that hears it puts the schema in the prompt
    /// instead (the fallback mechanism), which every model can follow, and its
    /// validator checks the reply either way. Overridden by
    /// [`super::openai::OpenAiClient`] (not DeepSeek's API, which takes
    /// `json_object` only; a gateway's model only when its catalogue lists
    /// `structured_outputs`), [`super::AnthropicClient`], the Responses client
    /// and the Gemini client.
    async fn enforces_output_schema(&self) -> bool {
        false
    }
}

/// Which local server an endpoint is. See [`EngineBackend::server_kind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServerKind {
    /// Answers `GET /api/version` with its version.
    Ollama,
    /// Answers `GET /api/v1/models` with its models, each keyed.
    LmStudio,
    /// Anything else: a llama-server, vLLM, a proxy — or a server that has not
    /// answered yet.
    #[default]
    Other,
}

impl ServerKind {
    /// The product's own name, which no locale translates; `None` for a server
    /// that is not one the app knows.
    pub fn product(self) -> Option<&'static str> {
        match self {
            Self::Ollama => Some("Ollama"),
            Self::LmStudio => Some("LM Studio"),
            Self::Other => None,
        }
    }
}

/// Whether an engine accepts image input. See [`EngineBackend::vision`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VisionSupport {
    /// The engine cannot be asked (no `/props`, or it did not answer). Attaching is
    /// allowed with a neutral note: a send-time provider error is a better outcome than
    /// refusing a capability the server may well have.
    #[default]
    Unknown,
    Supported,
    /// The engine answered "no images" — the only case where an attach is refused, and
    /// the refusal names what would fix it (the `mmproj` setting, for a managed server).
    Unsupported,
}

/// What a text is being embedded *as*.
///
/// Some model families (e5 and relatives) expect the input to be marked with its
/// role, and score noticeably worse without it; others (bge-m3) expect bare text
/// and score *worse* with a marker. The marker itself is applied centrally by
/// [`crate::shared::embed_prefix::PrefixedEmbedder`] — a call site's only job is
/// to state, truthfully, which side of a comparison its text is on.
///
/// **There is deliberately no `Default`.** A silently defaulted role is the exact
/// failure this type exists to prevent: it is invisible, and on a compressed
/// model it costs up to 17% of the usable similarity range (see
/// docs/research/embedding-input-prefixes.md §2.3).
///
/// The rule for choosing, in one line: **ask what the vector will be compared
/// against.** Only a search query against a stored index is [`Query`]; anything
/// stored, and anything compared against something stored, is [`Passage`] — even
/// when it reads like a question. See the full per-site table in the research
/// doc §5.
///
/// [`Query`]: EmbedRole::Query
/// [`Passage`]: EmbedRole::Passage
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EmbedRole {
    /// A search query, matched against stored passages. Asymmetric retrieval only.
    Query,
    /// Text that is stored as a vector, or is compared against stored vectors.
    ///
    /// This is also the role for every **symmetric** comparison (trait against
    /// trait, observation against observation): both sides must be embedded the
    /// same way, and the project's similarity gates are calibrated on
    /// passage-role text.
    Passage,
}

/// A source of embeddings for RAG. Per the M5 decision — a **dedicated** embedding server
/// (a separate process/port), so it's split off from [`EngineBackend`] (chat).
/// See docs/decisions/0002-embeddings-dedicated-server.md.
#[async_trait::async_trait]
pub trait Embedder: Send + Sync {
    /// Returns embeddings for each input text (in the same order).
    ///
    /// Every text in one call shares `role`; a comparison between two roles
    /// therefore takes two calls (deliberate — batches in this codebase are
    /// homogeneous everywhere except web-search reranking).
    async fn embed(&self, texts: Vec<String>, role: EmbedRole) -> Result<Vec<Vec<f32>>>;
}

/// A stub embedder: returns an error (the embedding server isn't configured). RAG is
/// unavailable in this mode, but the tool doesn't "crash" — the error goes to the model.
pub struct UnavailableEmbedder;

#[async_trait::async_trait]
impl Embedder for UnavailableEmbedder {
    async fn embed(&self, _texts: Vec<String>, _role: EmbedRole) -> Result<Vec<Vec<f32>>> {
        anyhow::bail!("embedding server is not configured — RAG unavailable")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line a muted request leaves: its kind, the prompt, and the cache's
    /// read and write as reported — `None` kept apart from `Some(0)`, as the
    /// bar keeps them (cached-tokens.md §4.1).
    #[test]
    fn a_round_usage_line_names_its_kind_and_the_cache_figures() {
        use std::io::Write;
        use std::sync::{Arc, Mutex};

        #[derive(Clone, Default)]
        struct Buf(Arc<Mutex<Vec<u8>>>);
        impl Write for Buf {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let buf = Buf::default();
        let writer = buf.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            TokenUsage {
                prompt_tokens: 9245,
                cached_tokens: Some(0),
                cache_write_tokens: Some(9242),
                ..Default::default()
            }
            .log_round("roll");
            TokenUsage {
                prompt_tokens: 120,
                ..Default::default()
            }
            .log_round("title");
        });
        let out = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 2, "{out}");
        assert!(
            lines[0].contains("round usage")
                && lines[0].contains("kind=\"roll\"")
                && lines[0].contains("prompt=9245")
                && lines[0].contains("cached=Some(0)")
                && lines[0].contains("written=Some(9242)"),
            "{}",
            lines[0]
        );
        assert!(
            lines[1].contains("kind=\"title\"")
                && lines[1].contains("cached=None")
                && lines[1].contains("written=None"),
            "{}",
            lines[1]
        );
    }

    #[test]
    fn finish_reason_mapping() {
        assert_eq!(FinishReason::from_wire("stop"), FinishReason::Stop);
        assert_eq!(FinishReason::from_wire("length"), FinishReason::Length);
        assert_eq!(
            FinishReason::from_wire("tool_calls"),
            FinishReason::ToolCalls
        );
        assert_eq!(
            FinishReason::from_wire("content_filter"),
            FinishReason::Filtered
        );
        assert_eq!(FinishReason::from_wire("weird"), FinishReason::Stop);
    }

    #[test]
    fn role_wire_strings() {
        assert_eq!(ApiRole::System.as_wire(), "system");
        assert_eq!(ApiRole::Tool.as_wire(), "tool");
    }

    /// Empty is a call with no arguments; anything that is not one JSON value is broken,
    /// the cut-off tail of a stream above all — and saying so is the point of the error.
    #[test]
    fn a_call_says_when_its_arguments_are_not_json() {
        let with = |arguments: &str| ApiToolCall {
            arguments: arguments.into(),
            ..ApiToolCall::default()
        };
        for whole in ["", "  ", "{}", r#"{"code": "print(1)"}"#, " [1] "] {
            assert_eq!(with(whole).arguments_error(), None, "{whole:?}");
        }
        for broken in [
            r#"{"code": "print(1)", "files": ["sales"#,
            "{",
            r#"{"a":1}}"#,
        ] {
            assert!(with(broken).arguments_error().is_some(), "{broken:?}");
        }
    }

    #[test]
    fn accumulator_assembles_split_tool_call() {
        let mut acc = ToolCallAccumulator::default();
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: Some("call_1".into()),
            name: Some("note_save".into()),
            arguments: "{\"con".into(),
        });
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: None,
            name: None,
            arguments: "tent\":\"hi\"}".into(),
        });
        let calls = acc.finish();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "call_1");
        assert_eq!(calls[0].name, "note_save");
        assert_eq!(calls[0].arguments, "{\"content\":\"hi\"}");
    }

    #[test]
    fn accumulator_carries_thought_signature() {
        // Gemini attaches the signature to the call delta — it lands on the assembled ApiToolCall.
        let mut acc = ToolCallAccumulator::default();
        acc.push(ToolCallDelta {
            index: 0,
            id: Some("calc-0".into()),
            name: Some("calc".into()),
            arguments: "{}".into(),
            thought_signature: Some("SIG".into()),
        });
        let calls = acc.finish();
        assert_eq!(calls[0].thought_signature.as_deref(), Some("SIG"));
    }

    #[test]
    fn accumulator_handles_two_parallel_calls() {
        let mut acc = ToolCallAccumulator::default();
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: Some("a".into()),
            name: Some("f".into()),
            arguments: "{}".into(),
        });
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 1,
            id: Some("b".into()),
            name: Some("g".into()),
            arguments: "{}".into(),
        });
        assert_eq!(acc.finish().len(), 2);
    }

    /// A blank delta at index `i` carrying `arguments`.
    fn blank(index: usize, arguments: &str) -> ToolCallDelta {
        ToolCallDelta {
            thought_signature: None,
            index,
            id: Some(String::new()),
            name: Some(String::new()),
            arguments: arguments.into(),
        }
    }

    /// Nebius's stream as recorded (gpt-oss-120b through OpenRouter): the call's last
    /// fragment arrives under index 1, its id and name empty. One call, whole.
    #[test]
    fn accumulator_joins_the_tail_sent_under_the_next_index() {
        let mut acc = ToolCallAccumulator::default();
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: Some("chatcmpl-tool-b92a".into()),
            name: Some("python_exec".into()),
            arguments: "{\n  \"code\": \"print(1)\",\n  \"files\": [\"sales".into(),
        });
        acc.push(blank(1, ""));
        acc.push(blank(1, ".csv\"]\n}"));
        let calls = acc.finish();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "python_exec");
        let args: serde_json::Value = serde_json::from_str(&calls[0].arguments).unwrap();
        assert_eq!(args["files"][0], "sales.csv");
    }

    /// A call whose arguments already parse is never extended: a blank delta after it is
    /// the gap it always was, and the call stays as it came.
    #[test]
    fn a_blank_delta_after_a_whole_call_is_not_joined() {
        let mut acc = ToolCallAccumulator::default();
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: Some("a".into()),
            name: Some("f".into()),
            arguments: "{\"x\":1}".into(),
        });
        acc.push(blank(1, "{\"y\":2}"));
        let calls = acc.finish();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].arguments, "{\"x\":1}");
    }

    /// A second call opens with its name, so it is kept apart even while the first one's
    /// arguments are still incomplete.
    #[test]
    fn a_named_call_at_the_next_index_is_its_own() {
        let mut acc = ToolCallAccumulator::default();
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: Some("a".into()),
            name: Some("f".into()),
            arguments: "{\"x\":".into(),
        });
        acc.push(ToolCallDelta {
            thought_signature: None,
            index: 1,
            id: None,
            name: Some("g".into()),
            arguments: "{}".into(),
        });
        let calls = acc.finish();
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].arguments, "{\"x\":");
    }

    /// An id opens a call too, its name possibly a delta later: the second call keeps
    /// its own id, and the first is not handed it.
    #[test]
    fn a_call_opened_by_its_id_alone_is_its_own() {
        let mut acc = ToolCallAccumulator::default();
        for (index, id, name, arguments) in [
            (0, Some("a"), Some("f"), "{\"x\":"),
            (1, Some("b"), None, ""),
            (1, None, Some("g"), "{}"),
        ] {
            acc.push(ToolCallDelta {
                thought_signature: None,
                index,
                id: id.map(Into::into),
                name: name.map(Into::into),
                arguments: arguments.into(),
            });
        }
        let calls = acc.finish();
        assert_eq!(
            calls.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }

    #[test]
    fn thinking_accumulator_keeps_one_entry_per_reasoning_item() {
        // OpenAI Responses: a reply with three reasoning items, each with its own
        // id and ciphertext — three entries, in the reply's order, none fused.
        let mut acc = ThinkingAccumulator::default();
        for (id, enc) in [("rs_1", "AAA"), ("rs_2", "BBB"), ("rs_3", "CCC")] {
            acc.push(ThinkingRef {
                id: Some(id.into()),
                signature: enc.into(),
            });
        }
        let refs = acc.finish();
        assert_eq!(refs.len(), 3);
        assert_eq!(refs[0].id.as_deref(), Some("rs_1"));
        assert_eq!(refs[0].signature, "AAA");
        assert_eq!(refs[1].id.as_deref(), Some("rs_2"));
        assert_eq!(refs[2].id.as_deref(), Some("rs_3"));
        assert_eq!(refs[2].signature, "CCC");
    }

    #[test]
    fn thinking_accumulator_appends_idless_deltas_into_one_block() {
        // Anthropic: the one block's signature, however many deltas carry it —
        // the shape the loop kept before the accumulator existed.
        let mut acc = ThinkingAccumulator::default();
        acc.push(ThinkingRef {
            id: None,
            signature: "sig-".into(),
        });
        acc.push(ThinkingRef {
            id: None,
            signature: "tail".into(),
        });
        let refs = acc.finish();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].id, None);
        assert_eq!(refs[0].signature, "sig-tail");
    }

    #[test]
    fn thinking_accumulator_never_appends_to_an_item_with_an_id() {
        let mut acc = ThinkingAccumulator::default();
        acc.push(ThinkingRef {
            id: Some("rs_1".into()),
            signature: "AAA".into(),
        });
        acc.push(ThinkingRef {
            id: None,
            signature: "sig".into(),
        });
        let refs = acc.finish();
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].signature, "AAA");
        assert_eq!(refs[1].id, None);
        assert_eq!(refs[1].signature, "sig");
    }

    #[test]
    fn thinking_accumulator_without_input_gives_no_blocks() {
        assert!(ThinkingAccumulator::default().finish().is_empty());
    }

    #[test]
    fn keep_larger_keeps_the_larger_by_tokens_and_ignores_none() {
        let mut kept = None;
        super::Prefill::keep_larger(&mut kept, None);
        assert!(kept.is_none());
        super::Prefill::keep_larger(&mut kept, Some(super::Prefill { tokens: 40, ms: 20 }));
        assert_eq!(kept.map(|p| p.tokens), Some(40));
        super::Prefill::keep_larger(
            &mut kept,
            Some(super::Prefill {
                tokens: 3236,
                ms: 1615,
            }),
        );
        assert_eq!(kept.map(|p| p.tokens), Some(3236));
        super::Prefill::keep_larger(&mut kept, Some(super::Prefill { tokens: 45, ms: 20 }));
        assert_eq!(
            kept.map(|p| p.tokens),
            Some(3236),
            "a smaller sample changes nothing"
        );
        super::Prefill::keep_larger(&mut kept, None);
        assert_eq!(kept.map(|p| p.ms), Some(1615), "nor does none");
    }
}
