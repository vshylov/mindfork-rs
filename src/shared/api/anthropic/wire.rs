//! Serde types for the Anthropic Messages protocol (`/v1/messages`) and translating the domain
//! [`ChatRequest`] into its format. Differences from OpenAI (see ADR 0004, Phase 2):
//! - the system message — a **top-level** `system` field (not a role in `messages`);
//! - only `user`/`assistant` roles; tool results — `tool_result` blocks
//!   **inside a user message** (there's no `tool` role);
//! - assistant tool calls — `tool_use` blocks in its `content`;
//! - `max_tokens` is **required**; a tool's schema is `input_schema` (not `parameters`).
//!
//! Adjacent messages of the same role are merged (Anthropic requires strict
//! user/assistant alternation; our agentic-loop produces several `tool` messages in a row →
//! one user block).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::entities::sampling::ReasoningEffort;
use crate::shared::api::contract::{ApiImage, ApiMessage, ApiRole, ChatRequest, Reuse};
use crate::shared::api::effort::CarriesEffort;
use crate::shared::api::error::EngineError;

/// The default `max_tokens` if unset in sampling (Anthropic requires the field).
pub const DEFAULT_MAX_TOKENS: u64 = 4096;

// ---------- request ----------

#[derive(Debug, Serialize)]
pub struct AntRequest {
    pub model: String,
    pub max_tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<AntSystem>,
    pub messages: Vec<AntMessage>,
    pub stream: bool,
    /// The automatic breakpoint, which the server keeps on the request's last
    /// block: the rounds of a turn read what the round before them wrote.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_control: Option<AntCache>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<AntTool>>,
    /// Extended thinking. Modern Claude models (Opus 4.6+/Sonnet 4.6/Fable 5) accept
    /// only `{type:"adaptive"}` — the old `budget_tokens` gets a `400`. `display:
    /// "summarized"` is needed so the "thoughts" text arrives non-empty (default `omitted`).
    /// Sent only when reasoning is enabled. See docs/journal/engine.md (CoT for Claude).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking: Option<AntThinking>,
    /// Reasoning depth (`output_config.effort`, GA), sent only with thinking and
    /// a set `reasoning_effort` (except `none`); and the reply's schema
    /// (`output_config.format`), sent only with one. Absent when neither is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_config: Option<AntOutputConfig>,
    /// The shape a muted turn is in; none for a turn that is not muted.
    #[serde(skip)]
    pub mute: Option<Mute>,
}

/// A mark on Anthropic's prompt cache, which keeps nothing it was not asked to
/// (docs/research/prompt-caching.md §9): what the prompt holds up to the marked
/// block is written once and read by the next request that begins with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AntCache {
    #[serde(rename = "type")]
    kind: &'static str,
    /// How long an unread entry is kept: an hour, or, unset, five minutes. A
    /// read starts the time again.
    #[serde(skip_serializing_if = "Option::is_none")]
    ttl: Option<&'static str>,
}

impl AntCache {
    /// The mark for a prompt whose next use is `reuse`; none for one with no
    /// next use, since a write is billed above the plain prompt.
    fn of(reuse: Reuse) -> Option<Self> {
        let ttl = match reuse {
            Reuse::Never => return None,
            Reuse::Soon => None,
            Reuse::AfterPerson => Some("1h"),
        };
        Some(Self {
            kind: "ephemeral",
            ttl,
        })
    }
}

/// The `system` field: a plain string, or, to carry a cache mark, one text block.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AntSystem {
    Text(String),
    Blocks(Vec<AntBlock>),
}

impl AntSystem {
    fn new(text: String, cache: Option<AntCache>) -> Self {
        // A mark on a blank block is refused.
        match cache.filter(|_| !text.trim().is_empty()) {
            Some(cache) => Self::Blocks(vec![AntBlock::Text {
                text,
                cache_control: Some(cache),
            }]),
            None => Self::Text(text),
        }
    }
}

/// Anthropic's extended-thinking config. `type` is `adaptive` — the only "on"
/// mode from Opus 4.7 on — or, for the 4.5 generation, which has no adaptive
/// mode, `enabled` with a `budget_tokens` ([`AntRequest::think_within_a_budget`]);
/// `display` — `summarized` for a visible CoT, taken by both. A muted turn
/// sends `disabled`, or `between_tools` where the model names it instead
/// ([`Mute`]); neither takes a `display`.
#[derive(Debug, Serialize)]
pub struct AntThinking {
    #[serde(rename = "type")]
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<&'static str>,
}

/// Anthropic's `output_config`: the effort level (`low`/`medium`/`high`/`xhigh`/
/// `max`) and the reply's format. Each is sent only when set.
#[derive(Debug, Serialize)]
pub struct AntOutputConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<AntFormat>,
}

/// `output_config.format`: `{type: "json_schema", schema}` (docs/research/
/// fabula-engine.md §8). The grammar binds the reply and not the thinking, and
/// the schema's text rides as it was printed, since its properties are the
/// order Claude writes them in and a `Value` would sort them (docs/lessons.md
/// §8).
#[derive(Debug, Serialize)]
pub struct AntFormat {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub schema: Box<serde_json::value::RawValue>,
}

#[derive(Debug, Serialize)]
pub struct AntMessage {
    pub role: &'static str,
    pub content: Vec<AntBlock>,
}

/// A message content block. Serialized with an internal `type` tag.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AntBlock {
    Text {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<AntCache>,
    },
    /// A reasoning block (extended thinking) for resending. Must come **first**
    /// in an assistant turn with `tool_use`; the signature is mandatory (otherwise `400`). See
    /// [`ThinkingBlock`](crate::shared::api::contract::ThinkingBlock).
    Thinking { thinking: String, signature: String },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        content: AntToolResultContent,
    },
    /// An image the user attached (spec §9.10). Anthropic takes three source types
    /// (base64, a URL, a Files-API `file_id`); we send base64, because the payload is
    /// already in hand — the chat file stores it — and the other two would add an upload
    /// round trip or a hosting requirement for no gain at our sizes.
    Image {
        source: AntImageSource,
        #[serde(skip_serializing_if = "Option::is_none")]
        cache_control: Option<AntCache>,
    },
}

impl AntBlock {
    fn text(text: impl Into<String>) -> Self {
        Self::Text {
            text: text.into(),
            cache_control: None,
        }
    }

    /// Marks a block of a person's message; the other kinds are never marked.
    fn mark(&mut self, cache: AntCache) {
        if let Self::Text { cache_control, .. } | Self::Image { cache_control, .. } = self {
            *cache_control = Some(cache);
        }
    }
}

/// The `content` of an [`AntBlock::ToolResult`]: a plain string, or an array of blocks.
///
/// Anthropic accepts both, and the array form is the only way an image can ride along with
/// a tool's answer (verified live on claude-haiku-4-5,
/// docs/research/mcp-tool-images.md §2.2). The `untagged` representation is what keeps the
/// promise: a result with no images serializes as the bare JSON string this builder has
/// always emitted, byte for byte. Pinned by
/// `a_tool_result_without_images_keeps_its_string_content`.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AntToolResultContent {
    Text(String),
    Blocks(Vec<AntBlock>),
}

/// The `source` of an [`AntBlock::Image`]. Only the base64 variant exists here; the
/// struct is separate (rather than inline fields) because Anthropic nests it, and
/// `media_type` is a required sibling of the data rather than a guess from the bytes.
#[derive(Debug, Serialize)]
pub struct AntImageSource {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub media_type: String,
    pub data: String,
}

#[derive(Debug, Serialize)]
pub struct AntTool {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// How many of the person's latest messages carry a mark of their own: this
/// turn's, and the one before it, which is where the turn before wrote its first
/// request. The automatic breakpoint finds an entry at most twenty positions
/// behind itself, and a turn of many tool rounds is longer than that; without a
/// mark there, the conversation before such a turn would be written again. With
/// the system message's and the automatic one, these are the four a request may
/// carry.
const MARKED_MESSAGES: usize = 2;

/// Builds the Anthropic request body from the domain [`ChatRequest`]. `model` is required.
/// From sampling, **only `max_tokens`** is sent (the required field): the newest
/// Claude models (4.x) have "locked in" sampling and reject `temperature`/`top_p`/`top_k`
/// as deprecated (HTTP 400), so these fields aren't sent at all. The UI marks them
/// as unsupported for Claude. See ADR 0004 and docs/journal/engine.md (Phase 2).
pub fn build_request(req: &ChatRequest, model: &str, stream: bool) -> AntRequest {
    let tools = if req.tools.is_empty() {
        None
    } else {
        Some(
            req.tools
                .iter()
                .map(|t| AntTool {
                    name: t.name.clone(),
                    description: t.description.clone(),
                    input_schema: t.parameters.clone(),
                })
                .collect(),
        )
    };
    // Extended thinking is enabled by the sampling `thinking` flag, in the adaptive
    // shape: from Opus 4.7 on `budget_tokens` is a `400`, and depth is set by `effort`.
    // The sampling's `reasoning_budget` is never sent. A model that has no adaptive
    // mode — the 4.5 generation — refuses this shape, and the client asks again in
    // the other one (`AntRequest::think_within_a_budget`).
    // Thinking off is sent as `disabled`: the 5.5 generation thinks when the
    // field is absent, so leaving it out was no "off" at all. A model that takes
    // no `disabled` says so, and the client asks again in the shape it names
    // (`Mute`, `refused_mute`).
    // A continuation request (`/continue`, spec §6.4) goes out without it:
    // Anthropic rejects a prefill combined with extended thinking, and resuming
    // a visible reply must not re-open reasoning — the same choice the
    // OpenAI-compatible wire makes with `enable_thinking: false`.
    // A turn is muted by either field, as on every other wire: the orchestrator
    // mutes a re-asked empty round, the director's checkpoints and a page's
    // summary with `reasoning_budget: 0` and leaves the user's `thinking: true`
    // in place (docs/lessons.md, *the thinking switch reaches a gateway*).
    let muted = req.sampling.thinking == Some(false) || req.sampling.reasoning_budget == Some(0);
    let thinking = match (req.sampling.thinking, req.continue_final) {
        (_, true) => None,
        _ if muted => Some(Mute::Disabled.thinking().expect("disabled is a shape")),
        (Some(true), false) => Some(AntThinking {
            kind: ADAPTIVE,
            budget_tokens: None,
            display: Some("summarized"),
        }),
        _ => None,
    };
    let effort = thinking
        .as_ref()
        .filter(|t| t.kind == ADAPTIVE)
        .and_then(|_| req.sampling.reasoning_effort.and_then(ant_effort));
    let format = req.output_schema.as_ref().map(|s| AntFormat {
        kind: "json_schema",
        schema: s.schema.clone(),
    });
    let output_config =
        (effort.is_some() || format.is_some()).then_some(AntOutputConfig { effort, format });
    let (mut messages, persons) = build_messages(req);
    let cache = AntCache::of(req.reuse);
    if let Some(cache) = cache {
        for &(message, block) in persons.iter().rev().take(MARKED_MESSAGES) {
            messages[message].content[block].mark(cache);
        }
    }
    // The trailing assistant message is the prefill being continued, and
    // Anthropic rejects a prefill that ends in whitespace — the **wire copy**
    // is right-trimmed; the stored message keeps its bytes (the seam caveat is
    // recorded in docs/research/continue-generation.md §4h).
    if req.continue_final
        && let Some(last) = messages.last_mut().filter(|m| m.role == "assistant")
        && let Some(AntBlock::Text { text, .. }) = last.content.last_mut()
    {
        text.truncate(text.trim_end().len());
    }
    AntRequest {
        model: model.to_string(),
        max_tokens: req
            .sampling
            .max_tokens
            .map(|m| m as u64)
            .unwrap_or(DEFAULT_MAX_TOKENS),
        system: req.system.clone().map(|text| AntSystem::new(text, cache)),
        messages,
        stream,
        cache_control: cache,
        mute: thinking
            .as_ref()
            .is_some_and(|t| t.kind != ADAPTIVE)
            .then_some(Mute::Disabled),
        tools,
        thinking,
        output_config,
    }
}

/// The effort level → Anthropic's `output_config.effort` value. `None`
/// (including `ReasoningEffort::None`) — the field isn't sent.
///
/// The API's vocabulary is `low`/`medium`/`high`/`xhigh`/`max` (measured
/// 2026-10-01, docs/research/effort-tiers.md §2): `minimal` is a schema error
/// there, so it rides as `low`; the top two are sent as they are. Which of them
/// a **model** has is its own — the 4.6 generation has `max` and no `xhigh` —
/// and its refusal names what it takes, which the client answers
/// ([`refuses_effort`]).
fn ant_effort(e: ReasoningEffort) -> Option<&'static str> {
    match e {
        ReasoningEffort::None => None,
        ReasoningEffort::Minimal | ReasoningEffort::Low => Some("low"),
        ReasoningEffort::Medium => Some("medium"),
        ReasoningEffort::High => Some("high"),
        ReasoningEffort::XHigh => Some("xhigh"),
        ReasoningEffort::Max => Some("max"),
    }
}

impl CarriesEffort for AntRequest {
    /// The `output_config.effort` the body carries — sent only with thinking on.
    fn effort(&self) -> Option<&'static str> {
        self.output_config.as_ref().and_then(|c| c.effort)
    }

    /// Asks for `instead` in place of that effort; with `None` the effort goes
    /// and the model reasons at its own depth. The format stays either way.
    fn respell_effort(&mut self, instead: Option<&'static str>) {
        if self.effort().is_some() {
            self.set_effort(instead);
        }
    }
}

/// `thinking.type` for the mode where the model decides how much to think.
const ADAPTIVE: &str = "adaptive";

/// The least a thinking budget may be — the API's own floor (*"budget_tokens:
/// Input should be greater than or equal to 1024"*).
const MIN_THINKING_BUDGET: u64 = 1024;

impl AntRequest {
    /// Sets `output_config.effort`, keeping the format; the config goes when it
    /// is left with neither.
    fn set_effort(&mut self, effort: Option<&'static str>) {
        let format = self.output_config.take().and_then(|c| c.format);
        self.output_config =
            (effort.is_some() || format.is_some()).then_some(AntOutputConfig { effort, format });
    }

    /// Whether the body asks for adaptive thinking — the shape a model of the
    /// 4.5 generation refuses.
    pub fn thinks_adaptively(&self) -> bool {
        self.thinking.as_ref().is_some_and(|t| t.kind == ADAPTIVE)
    }

    /// Rewrites adaptive thinking in the shape the 4.5 generation takes:
    /// `{type: "enabled", budget_tokens}`. A body that does not think adaptively
    /// is left as it is.
    ///
    /// Measured 2026-10-01 on `claude-haiku-4-5`, `claude-sonnet-4-5` and
    /// `claude-opus-4-5` (docs/journal/engine.md): adaptive is a `400` on all
    /// three, `enabled` with a budget a `200` with a `thinking` block, and
    /// `display: "summarized"` is taken beside it.
    ///
    /// - **The effort becomes the budget** ([`thinking_budget`]) and
    ///   the effort goes (the format stays): Sonnet 4.5 and Haiku 4.5 answer any effort with
    ///   *"This model does not support the effort parameter"*, and one rule
    ///   for the three is worth more than Opus 4.5's `low`…`high`.
    /// - **Half the reply's cap at most.** `max_tokens` covers the thinking and
    ///   the answer, and the API refuses a budget that is not below it; half
    ///   leaves the answer at least as much as the thoughts.
    /// - **No room, no thinking.** Under the API's floor of 1024 the turn goes
    ///   out without thinking rather than not at all.
    pub fn think_within_a_budget(&mut self) {
        if !self.thinks_adaptively() {
            return;
        }
        let wished = thinking_budget(self.effort());
        self.set_effort(None);
        let room = self.max_tokens / 2;
        self.thinking = (room >= MIN_THINKING_BUDGET).then(|| AntThinking {
            kind: "enabled",
            budget_tokens: Some(wished.min(room)),
            display: Some("summarized"),
        });
    }

    /// Whether the body is a muted turn: it asks for thinking off, in one of
    /// the shapes a model may take ([`Mute`]).
    pub fn is_muted(&self) -> bool {
        self.mute.is_some()
    }

    /// Rewrites a muted body in `shape`; a body that is not muted is left as
    /// it is. The format stays either way.
    pub fn mute_as(&mut self, shape: Mute) {
        if self.mute.is_none() {
            return;
        }
        self.mute = Some(shape);
        self.thinking = shape.thinking();
        self.set_effort((shape == Mute::LowestEffort).then_some(LOWEST_EFFORT));
    }

    /// The shape a muted body is in.
    pub fn mute(&self) -> Option<Mute> {
        self.mute
    }
}

/// The lowest effort the API's vocabulary has, for a model that always thinks.
const LOWEST_EFFORT: &str = "low";

/// How a turn asks for thinking off. Each Claude model takes its own, and the
/// one it does not take it refuses with a `400` that names the way (measured
/// 2026-11-01, docs/journal/stories.md, *PR 4*):
///
/// | Model | `disabled` | `between_tools` | no `thinking`, effort `low` |
/// | --- | --- | --- | --- |
/// | Haiku 5.5, and the generations before 5.5 | taken | refused | taken |
/// | Sonnet 5.5 | refused, naming `between_tools` | taken | taken |
/// | Opus 5.5, Fable 5.1 | refused, naming adaptive and the effort | refused | taken |
///
/// `between_tools` turns off the thinking before the first output, which is
/// all of it for a turn that calls no tool. The last shape is no "off": the
/// model thinks adaptively, as little as its lowest effort lets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mute {
    /// `thinking: {type: "disabled"}`.
    Disabled,
    /// `thinking: {type: "between_tools"}`, with no other field.
    BetweenTools,
    /// No `thinking`, and `output_config.effort: "low"`.
    LowestEffort,
}

impl Mute {
    /// The `thinking` field the shape sends.
    fn thinking(self) -> Option<AntThinking> {
        let kind = match self {
            Mute::Disabled => "disabled",
            Mute::BetweenTools => "between_tools",
            Mute::LowestEffort => return None,
        };
        Some(AntThinking {
            kind,
            budget_tokens: None,
            display: None,
        })
    }
}

/// The shape to ask again in, when a muted request was refused for the one it
/// carried: Sonnet 5.5 names `between_tools` in place of `disabled`; a model
/// that takes neither `disabled` nor `between_tools` is asked at its lowest
/// effort. A `400` only, and substrings rather than the sentence, because
/// providers reword; a false positive costs one extra round trip.
pub fn refused_mute(err: &EngineError, sent: Mute) -> Option<Mute> {
    if err.status != Some(400) {
        return None;
    }
    let message = err.message.to_lowercase();
    match sent {
        Mute::Disabled if message.contains("between_tools") && message.contains("instead") => {
            Some(Mute::BetweenTools)
        }
        Mute::Disabled
            if message.contains("thinking.type.disabled") && message.contains("not supported") =>
        {
            Some(Mute::LowestEffort)
        }
        Mute::BetweenTools
            if message.contains("thinking.type.between_tools")
                && message.contains("not supported") =>
        {
            Some(Mute::LowestEffort)
        }
        _ => None,
    }
}

/// The thinking budget an effort level stands for, in tokens — the table the
/// Gemini 2.5 wire already maps the same scale onto (`gemini::wire`): `low`
/// 1024, `medium` 8192, `high` and above 24576. A turn that names no depth
/// thinks at `medium`'s.
fn thinking_budget(effort: Option<&str>) -> u64 {
    match effort {
        Some("low") => MIN_THINKING_BUDGET,
        Some("high" | "xhigh" | "max") => 24576,
        _ => 8192,
    }
}

/// Whether a failed request was refused for asking to think adaptively —
/// *"adaptive thinking is not supported on this model"*. A `400` only, and two
/// substrings rather than the sentence, because providers reword; a false
/// positive costs one extra round trip.
pub fn refuses_adaptive_thinking(err: &EngineError) -> bool {
    if err.status != Some(400) {
        return false;
    }
    let message = err.message.to_lowercase();
    message.contains("adaptive thinking") && message.contains("not supported")
}

/// Whether a failed request was refused for the effort level it carried —
/// *"This model does not support effort level 'xhigh'. Supported levels: high,
/// low, max, medium."* A `400` only, and the two words rather than the
/// sentence, because providers reword; a false positive costs one extra round
/// trip.
pub fn refuses_effort(err: &EngineError) -> bool {
    err.status == Some(400) && err.message.to_lowercase().contains("effort level")
}

/// Translates history into Anthropic messages, merging adjacent ones of the same role.
///
/// Beside them, where each of the person's messages ends: its message and block
/// among the ones built, since a tool's result shares a message with what the
/// person wrote after it.
fn build_messages(req: &ChatRequest) -> (Vec<AntMessage>, Vec<(usize, usize)>) {
    let mut out: Vec<AntMessage> = Vec::new();
    let mut persons = Vec::new();
    for m in &req.messages {
        let (role, blocks): (&'static str, Vec<AntBlock>) = match m.role {
            ApiRole::User => ("user", user_blocks(m)),
            ApiRole::Assistant => {
                let mut blocks = Vec::new();
                // A thinking block (with a signature) must go FIRST in an assistant turn with
                // tool_use — otherwise Anthropic returns 400. Only placed on the current
                // agentic-loop turn (see ApiMessage::with_thinking_blocks). One block per reply
                // without the interleaved-thinking beta, which the app does not request;
                // were several to arrive, each would be resent as its own block.
                for tb in &m.thinking {
                    blocks.push(AntBlock::Thinking {
                        thinking: tb.text.clone(),
                        signature: tb.signature.clone(),
                    });
                }
                blocks.extend(text_blocks(&m.content));
                for tc in &m.tool_calls {
                    // Our arguments are a JSON string; Anthropic STRICTLY requires
                    // `input` to be an OBJECT. An argument-less call could have been saved
                    // in history as `null` (old chats), and `"null"`/an array/a scalar
                    // would parse into a non-object → Anthropic 400 ("tool_use.input:
                    // Input should be an object"). Any non-object is coerced to `{}`.
                    let input = serde_json::from_str::<Value>(&tc.arguments)
                        .ok()
                        .filter(Value::is_object)
                        .unwrap_or_else(|| serde_json::json!({}));
                    blocks.push(AntBlock::ToolUse {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        input,
                    });
                }
                ("assistant", blocks)
            }
            // A tool result → a tool_result block inside a user message.
            ApiRole::Tool => ("user", vec![tool_result_block(m)]),
            // The system message goes as the top-level `system` field, not in messages.
            ApiRole::System => continue,
        };
        if blocks.is_empty() {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.role == role => last.content.extend(blocks),
            _ => out.push(AntMessage {
                role,
                content: blocks,
            }),
        }
        if m.role == ApiRole::User
            && let Some(last) = out.last()
        {
            persons.push((out.len() - 1, last.content.len() - 1));
        }
    }
    (out, persons)
}

fn text_blocks(content: &str) -> Vec<AntBlock> {
    if content.is_empty() {
        Vec::new()
    } else {
        vec![AntBlock::text(content)]
    }
}

/// The blocks of a user turn: images (each behind its label) first, then the text.
///
/// Images before text is Anthropic's own documented recommendation, and it is the order
/// every backend in this project uses so that a prompt behaves the same wherever it is
/// sent. A message with no images produces exactly what [`text_blocks`] always did.
fn user_blocks(m: &ApiMessage) -> Vec<AntBlock> {
    if m.images.is_empty() {
        return text_blocks(&m.content);
    }
    let mut blocks = image_blocks(&m.images);
    blocks.extend(text_blocks(&m.content));
    blocks
}

/// Image blocks, each preceded by its label when it has one. Shared by the user turn and
/// the tool result, so both carry an image in exactly the same base64 shape.
fn image_blocks(images: &[ApiImage]) -> Vec<AntBlock> {
    let mut blocks = Vec::with_capacity(images.len() * 2);
    for image in images {
        if let Some(label) = &image.label {
            blocks.push(AntBlock::text(label.clone()));
        }
        blocks.push(AntBlock::Image {
            source: AntImageSource {
                kind: "base64",
                media_type: image.mime.clone(),
                data: image.data.to_string(),
            },
            cache_control: None,
        });
    }
    blocks
}

/// The `tool_result` block for a tool message (spec §9.10, docs/research/mcp-tool-images.md).
///
/// With no images the `content` stays the plain string it always was. With images it
/// becomes an array of blocks — the tool's own text **first** (it is the answer; the image
/// illustrates it), then each image behind its label. Anthropic's images-before-text advice
/// is about a user's request, not a tool's output, so the user ordering is deliberately not
/// mirrored here.
fn tool_result_block(m: &ApiMessage) -> AntBlock {
    let tool_use_id = m.tool_call_id.clone().unwrap_or_default();
    if m.images.is_empty() {
        return AntBlock::ToolResult {
            tool_use_id,
            content: AntToolResultContent::Text(m.content.clone()),
        };
    }
    let mut blocks = text_blocks(&m.content);
    blocks.extend(image_blocks(&m.images));
    AntBlock::ToolResult {
        tool_use_id,
        content: AntToolResultContent::Blocks(blocks),
    }
}

// ---------- streaming events ----------

/// An Anthropic SSE stream event (the tag is the `type` field in `data`). Uninteresting events
/// (`ping`, `content_block_stop`, `message_stop`) land in [`AntStreamEvent::Other`].
///
/// `error` is **not** one of them, though it used to be: Anthropic documents that a
/// failure after the stream opens arrives as an `error` event — an
/// `overloaded_error` there is the same condition as a pre-stream `529` — and
/// letting it fall into `Other` made an overloaded truncation identical to a normal
/// completion (docs/research/cloud-retry-backoff.md §1.2).
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AntStreamEvent {
    MessageStart {
        message: AntStartMessage,
    },
    ContentBlockStart {
        index: usize,
        content_block: AntStartBlock,
    },
    ContentBlockDelta {
        index: usize,
        delta: AntDelta,
    },
    MessageDelta {
        delta: AntStopDelta,
        #[serde(default)]
        usage: Option<AntUsage>,
    },
    Error {
        #[serde(default)]
        error: AntStreamError,
    },
    #[serde(other)]
    Other,
}

/// The payload of an in-stream `error` event. `type` names the condition
/// (`overloaded_error`, `api_error`, …) and is the half worth showing; `message` is
/// prose and can be empty.
#[derive(Debug, Default, Deserialize)]
pub struct AntStreamError {
    #[serde(default, rename = "type")]
    pub name: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct AntStartMessage {
    #[serde(default)]
    pub usage: Option<AntUsage>,
}

/// The start of a content block. Only `tool_use` matters (gives id+tool name).
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AntStartBlock {
    ToolUse {
        id: String,
        name: String,
    },
    #[serde(other)]
    Other,
}

/// A content block delta.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AntDelta {
    TextDelta {
        text: String,
    },
    InputJsonDelta {
        partial_json: String,
    },
    ThinkingDelta {
        thinking: String,
    },
    /// The "thoughts" block's signature (arrives at the end of the thinking block). Needed for
    /// resending thinking on tool-use in the same turn.
    SignatureDelta {
        signature: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Default, Deserialize)]
pub struct AntStopDelta {
    #[serde(default)]
    pub stop_reason: Option<String>,
}

/// The counter of a message: `input_tokens` on `message_start`, `output_tokens`
/// on `message_delta`. With caching on, `input_tokens` is only the **uncached
/// remainder** — 13 tokens of a 7.4k prompt (docs/research/prompt-caching.md
/// §3.3) — and the two cache fields hold the rest.
#[derive(Debug, Default, Deserialize)]
pub struct AntUsage {
    #[serde(default)]
    pub input_tokens: u32,
    #[serde(default)]
    pub output_tokens: u32,
    #[serde(default)]
    pub cache_creation_input_tokens: Option<u32>,
    #[serde(default)]
    pub cache_read_input_tokens: Option<u32>,
}

impl AntUsage {
    /// The domain's counter, from `message_start`'s usage (`self`) and the
    /// `output_tokens` of `message_delta`. The prompt is the **sum** of the
    /// three input fields — the whole prompt, as every other wire reports it
    /// (docs/research/cached-tokens.md §4.2). Anthropic counts "thoughts" in
    /// `output_tokens` and does not separate them.
    pub fn token_usage(&self, output_tokens: u32) -> crate::shared::api::contract::TokenUsage {
        let prompt = self
            .input_tokens
            .saturating_add(self.cache_creation_input_tokens.unwrap_or(0))
            .saturating_add(self.cache_read_input_tokens.unwrap_or(0));
        crate::shared::api::contract::TokenUsage {
            prompt_tokens: prompt,
            completion_tokens: output_tokens,
            reasoning_tokens: 0,
            prefill: None,
            cached_tokens: self.cache_read_input_tokens,
            cache_write_tokens: self.cache_creation_input_tokens,
        }
    }
}

/// `claude-haiku-4-5`'s answer to a thinking turn, as it came on 2026-10-01.
#[cfg(test)]
pub(super) const ADAPTIVE_REFUSED: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"adaptive thinking is not supported on this model"},"request_id":"req_x"}"#;

/// `claude-sonnet-5-5`'s answer to `thinking: {type: "disabled"}`, as it came
/// on 2026-11-01.
#[cfg(test)]
pub(super) const DISABLED_REFUSED_NAMING_BETWEEN_TOOLS: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"To turn thinking off on this model, send \"thinking\": {\"type\": \"between_tools\"} instead of {\"type\": \"disabled\"}. The model does not think before responding. The short updates it writes between tool calls come back as thinking blocks."},"request_id":"req_x"}"#;

/// `claude-opus-5-5`'s and `claude-fable-5-1`'s answer to `disabled`, as it
/// came on 2026-11-01.
#[cfg(test)]
pub(super) const DISABLED_REFUSED: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"\"thinking.type.disabled\" is not supported for this model. Use \"thinking.type.adaptive\" and \"output_config.effort\" to control thinking behavior."},"request_id":"req_x"}"#;

/// The answer of every model but Sonnet 5.5 to `between_tools`, as it came on
/// 2026-11-01.
#[cfg(test)]
pub(super) const BETWEEN_TOOLS_REFUSED: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"\"thinking.type.between_tools\" is not supported for this model."},"request_id":"req_x"}"#;

/// `claude-sonnet-4-6`'s answer to `effort: "xhigh"`, as it came on 2026-10-01 —
/// the fixture of this module's tests and the client's.
#[cfg(test)]
pub(super) const EFFORT_REFUSED: &str = r#"{"type":"error","error":{"type":"invalid_request_error","message":"This model does not support effort level 'xhigh'. Supported levels: high, low, max, medium."},"request_id":"req_x"}"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::sampling::{ReasoningEffort, SamplingConfig};
    use crate::shared::api::contract::{ApiMessage, ApiToolCall, ThinkingBlock, ToolSchema};

    /// A request with no next one: no cache mark is in its body, which the tests
    /// of everything else in it rest on.
    fn req(messages: Vec<ApiMessage>) -> ChatRequest {
        ChatRequest {
            reuse: Reuse::Never,
            continue_final: false,
            output_schema: None,
            system: Some("Ты — ассистент.".into()),
            messages,
            sampling: SamplingConfig {
                temperature: Some(0.7),
                top_k: Some(40),
                max_tokens: Some(256),
                ..Default::default()
            },
            tools: vec![],
        }
    }

    /// A user turn with no images must serialize exactly as it did before image
    /// support — one text block, nothing else. The mirror of the Chat Completions
    /// guarantee (spec §9.10): a text-only conversation cannot change shape because a
    /// sibling feature landed.
    #[test]
    fn a_text_only_user_turn_is_unchanged_by_the_image_support() {
        let body = build_request(&req(vec![ApiMessage::user("привет")]), "claude-x", false);
        let json = serde_json::to_value(&body).unwrap();
        let content = json["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 1);
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[0]["text"], "привет");
    }

    #[test]
    fn images_become_base64_blocks_ahead_of_the_text() {
        let msg =
            ApiMessage::user("what is this?").with_images(vec![crate::shared::api::ApiImage::new(
                "image/png",
                "QUJD",
                Some("Image #1 — \"a.png\":".into()),
            )]);
        let json = serde_json::to_value(build_request(&req(vec![msg]), "claude-x", false)).unwrap();
        let content = json["messages"][0]["content"].as_array().unwrap();
        // Label, image, then the user's own words — the order Anthropic documents.
        assert_eq!(content.len(), 3);
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[0]["text"], "Image #1 — \"a.png\":");
        assert_eq!(content[1]["type"], "image");
        assert_eq!(content[1]["source"]["type"], "base64");
        assert_eq!(content[1]["source"]["media_type"], "image/png");
        assert_eq!(
            content[1]["source"]["data"], "QUJD",
            "the payload is bare base64 here, NOT a data: URI — that is the OpenAI shape"
        );
        assert_eq!(content[2]["text"], "what is this?");
    }

    /// An image-only message ("look at this") must not grow an empty text block:
    /// Anthropic rejects a blank `text`, so this is a 400 rather than cosmetics.
    #[test]
    fn an_image_only_turn_carries_no_empty_text_block() {
        let msg = ApiMessage::user("").with_images(vec![crate::shared::api::ApiImage::new(
            "image/jpeg",
            "QQ==",
            None,
        )]);
        let json = serde_json::to_value(build_request(&req(vec![msg]), "claude-x", false)).unwrap();
        let content = json["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 1);
        assert_eq!(content[0]["type"], "image");
        assert_eq!(content[0]["source"]["media_type"], "image/jpeg");
    }

    /// The tool-side half of the same guarantee: without images the `tool_result`
    /// `content` must stay a bare JSON **string**, not a one-element block array. Every
    /// stored conversation that ever called a tool replays through this path.
    #[test]
    fn a_tool_result_without_images_keeps_its_string_content() {
        let r = req(vec![
            ApiMessage::user("посчитай"),
            ApiMessage::assistant_tool_calls(
                "",
                vec![ApiToolCall {
                    thought_signature: None,
                    id: "t1".into(),
                    name: "calc".into(),
                    arguments: "{}".into(),
                }],
            ),
            ApiMessage::tool("t1", "2"),
        ]);
        let json = serde_json::to_value(build_request(&r, "claude-x", false)).unwrap();
        let block = &json["messages"][2]["content"][0];
        assert_eq!(block["type"], "tool_result");
        assert!(
            block["content"].is_string(),
            "a result with no images must serialize as a string, got {:?}",
            block["content"]
        );
        assert_eq!(block["content"], "2");
    }

    /// An MCP screenshot tool: `tool_result.content` widens into an array of blocks —
    /// the result text first, then the labelled image as bare base64.
    #[test]
    fn a_tool_result_image_becomes_a_block_after_the_result_text() {
        let r = req(vec![
            ApiMessage::user("сними скриншот"),
            ApiMessage::assistant_tool_calls(
                "",
                vec![ApiToolCall {
                    thought_signature: None,
                    id: "t1".into(),
                    name: "screenshot".into(),
                    arguments: "{}".into(),
                }],
            ),
            ApiMessage::tool("t1", "screenshot taken").with_images(vec![
                crate::shared::api::ApiImage::new(
                    "image/png",
                    "QUJD",
                    Some("Image #1 — \"shot.png\":".into()),
                ),
            ]),
        ]);
        let json = serde_json::to_value(build_request(&r, "claude-x", false)).unwrap();
        let block = &json["messages"][2]["content"][0];
        assert_eq!(block["type"], "tool_result");
        assert_eq!(block["tool_use_id"], "t1");
        let inner = block["content"].as_array().unwrap();
        assert_eq!(inner.len(), 3);
        assert_eq!(inner[0]["type"], "text");
        assert_eq!(inner[0]["text"], "screenshot taken");
        assert_eq!(inner[1]["type"], "text");
        assert_eq!(inner[1]["text"], "Image #1 — \"shot.png\":");
        assert_eq!(inner[2]["type"], "image");
        assert_eq!(inner[2]["source"]["type"], "base64");
        assert_eq!(inner[2]["source"]["media_type"], "image/png");
        assert_eq!(
            inner[2]["source"]["data"], "QUJD",
            "bare base64 inside a tool_result too — never a data: URI"
        );
    }

    /// A tool that returns only an image must not add an empty `text` block: Anthropic
    /// rejects a blank `text`, so this is a 400 rather than cosmetics.
    #[test]
    fn an_image_only_tool_result_carries_no_empty_text_block() {
        let r = req(vec![
            ApiMessage::user("сними скриншот"),
            ApiMessage::assistant_tool_calls(
                "",
                vec![ApiToolCall {
                    thought_signature: None,
                    id: "t1".into(),
                    name: "screenshot".into(),
                    arguments: "{}".into(),
                }],
            ),
            ApiMessage::tool("t1", "").with_images(vec![crate::shared::api::ApiImage::new(
                "image/jpeg",
                "QQ==",
                None,
            )]),
        ]);
        let json = serde_json::to_value(build_request(&r, "claude-x", false)).unwrap();
        let inner = json["messages"][2]["content"][0]["content"]
            .as_array()
            .unwrap();
        assert_eq!(inner.len(), 1);
        assert_eq!(inner[0]["type"], "image");
        assert_eq!(inner[0]["source"]["media_type"], "image/jpeg");
    }

    /// The conversation of a turn deep in its tool rounds: two of the person's
    /// messages before this turn's, and the rounds so far.
    fn deep_in_a_turn(reuse: Reuse) -> serde_json::Value {
        let call = |id: &str| ApiToolCall {
            thought_signature: None,
            id: id.into(),
            name: "look".into(),
            arguments: "{}".into(),
        };
        let r = ChatRequest {
            reuse,
            ..req(vec![
                ApiMessage::user("first"),
                ApiMessage::assistant("one"),
                ApiMessage::user("second"),
                ApiMessage::assistant_tool_calls("", vec![call("t1")]),
                ApiMessage::tool("t1", "seen"),
                // No reply came between: it shares the result's message.
                ApiMessage::user("third"),
                ApiMessage::assistant_tool_calls("", vec![call("t2")]),
                ApiMessage::tool("t2", "seen again"),
            ])
        };
        serde_json::to_value(build_request(&r, "claude-x", true)).unwrap()
    }

    /// The text of every marked block of the messages, in order.
    fn marked(json: &serde_json::Value) -> Vec<&str> {
        json["messages"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|m| m["content"].as_array().unwrap())
            .filter(|b| b.get("cache_control").is_some())
            .map(|b| b["text"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn a_conversation_is_marked_at_its_head_its_two_latest_messages_and_its_end() {
        let json = deep_in_a_turn(Reuse::AfterPerson);
        let mark = serde_json::json!({"type": "ephemeral", "ttl": "1h"});
        assert_eq!(
            json["system"],
            serde_json::json!([
                {"type": "text", "text": "Ты — ассистент.", "cache_control": mark}
            ])
        );
        assert_eq!(marked(&json), ["second", "third"]);
        assert_eq!(json["cache_control"], mark, "the automatic one, at the end");
        // Four in all, which is as many as a request may carry.
        assert_eq!(json.to_string().matches("cache_control").count(), 4);
        // A result and the message after it are one message: the mark is on the
        // person's block, not on the result's.
        let shared = json["messages"][4]["content"].as_array().unwrap();
        assert_eq!(shared.len(), 2);
        assert!(shared[0].get("cache_control").is_none(), "{shared:?}");
        assert_eq!(shared[1]["cache_control"], mark);
    }

    #[test]
    fn a_run_asks_for_five_minutes_and_a_one_off_for_nothing() {
        let run = deep_in_a_turn(Reuse::Soon);
        let mark = serde_json::json!({"type": "ephemeral"});
        assert_eq!(run["cache_control"], mark);
        assert_eq!(run["system"][0]["cache_control"], mark);
        assert_eq!(marked(&run), ["second", "third"]);
        let one_off = deep_in_a_turn(Reuse::Never);
        assert!(!one_off.to_string().contains("cache_control"), "{one_off}");
        assert_eq!(one_off["system"], "Ты — ассистент.");
    }

    #[test]
    fn a_message_that_ends_in_an_image_is_marked_on_it_and_a_blank_system_is_not() {
        let mut r = req(vec![ApiMessage::user("").with_images(vec![
            crate::shared::api::ApiImage::new("image/png", "QUJD", None),
        ])]);
        r.reuse = Reuse::Soon;
        r.system = Some(" \n".into());
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        let block = &json["messages"][0]["content"][0];
        assert_eq!(block["type"], "image");
        assert_eq!(block["cache_control"]["type"], "ephemeral");
        assert_eq!(json["system"], " \n", "a mark on a blank block is refused");
    }

    #[test]
    fn system_is_top_level_and_sampling_mapped() {
        let body = build_request(&req(vec![ApiMessage::user("привет")]), "claude-x", true);
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["model"], "claude-x");
        assert_eq!(json["system"], "Ты — ассистент.");
        assert_eq!(json["max_tokens"], 256);
        // Claude 4.x doesn't accept temperature/top_p/top_k — don't send them at all.
        assert!(json.get("temperature").is_none());
        assert!(json.get("top_p").is_none());
        assert!(json.get("top_k").is_none());
        // The message — a user with a text block.
        assert_eq!(json["messages"][0]["role"], "user");
        assert_eq!(json["messages"][0]["content"][0]["type"], "text");
        assert_eq!(json["messages"][0]["content"][0]["text"], "привет");
    }

    #[test]
    fn max_tokens_defaults_when_absent() {
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.max_tokens = None;
        let json = serde_json::to_value(build_request(&r, "claude-x", false)).unwrap();
        assert_eq!(json["max_tokens"], DEFAULT_MAX_TOKENS);
    }

    /// A fork can end the line on a tool result — between a reply's first
    /// bubble and its follow-up — with the person's message next
    /// (`shared::api::forked_line_tests`).
    #[test]
    fn a_line_cut_after_a_tool_result_takes_the_persons_message_next() {
        use crate::shared::api::forked_line_tests::{assert_in_order, forked_line};
        let json = serde_json::to_value(build_request(&forked_line(), "claude-x", false)).unwrap();
        let messages = json["messages"].as_array().unwrap();
        let call = messages
            .iter()
            .position(|m| {
                m["content"]
                    .as_array()
                    .is_some_and(|c| c.iter().any(|b| b["type"] == "tool_use"))
            })
            .expect("the call");
        assert_eq!(messages[call]["role"], "assistant");
        // The result opens the turn after the call: a `tool_result` that is not
        // first in its turn is refused.
        let after = &messages[call + 1];
        assert_eq!(after["role"], "user");
        assert_eq!(after["content"][0]["type"], "tool_result");
        assert_eq!(after["content"][0]["tool_use_id"], "call-1");
        assert!(
            messages[call + 1..].iter().all(|m| m["role"] == "user"),
            "nothing of the assistant's follows the cut: {json}"
        );
        assert_in_order(&json["messages"]);
    }

    #[test]
    fn tool_calls_become_tool_use_and_results_merge_into_user() {
        // assistant(tool_use) → tool → tool: two results merge into one user.
        let r = req(vec![
            ApiMessage::user("посчитай"),
            ApiMessage::assistant_tool_calls(
                "",
                vec![ApiToolCall {
                    thought_signature: None,
                    id: "t1".into(),
                    name: "calc".into(),
                    arguments: "{\"x\":1}".into(),
                }],
            ),
            ApiMessage::tool("t1", "2"),
            ApiMessage::tool("t1", "доп"),
        ]);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        // [0] user, [1] assistant(tool_use), [2] user(2× tool_result).
        assert_eq!(json["messages"][1]["role"], "assistant");
        assert_eq!(json["messages"][1]["content"][0]["type"], "tool_use");
        assert_eq!(json["messages"][1]["content"][0]["name"], "calc");
        assert_eq!(json["messages"][1]["content"][0]["input"]["x"], 1);
        assert_eq!(json["messages"][2]["role"], "user");
        assert_eq!(json["messages"][2]["content"][0]["type"], "tool_result");
        assert_eq!(json["messages"][2]["content"][0]["tool_use_id"], "t1");
        assert_eq!(json["messages"][2]["content"][1]["content"], "доп");
    }

    #[test]
    fn tool_use_input_coerced_to_object_when_not_object() {
        // An argument-less call could have been saved in history as `null` → the string "null".
        // Anthropic strictly requires an object — coerce to `{}` (otherwise 400).
        for raw in ["null", "", "[1,2]", "42", "\"x\""] {
            let r = req(vec![
                ApiMessage::user("введи"),
                ApiMessage::assistant_tool_calls(
                    "",
                    vec![ApiToolCall {
                        thought_signature: None,
                        id: "t1".into(),
                        name: "get_sampling".into(),
                        arguments: raw.into(),
                    }],
                ),
            ]);
            let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
            let input = &json["messages"][1]["content"][0]["input"];
            assert!(
                input.is_object(),
                "input must be an object for arguments={raw:?}, got {input}"
            );
        }
    }

    #[test]
    fn tools_use_input_schema() {
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.tools = vec![ToolSchema {
            name: "calc".into(),
            description: "Считает".into(),
            parameters: serde_json::json!({"type":"object"}),
        }];
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert_eq!(json["tools"][0]["name"], "calc");
        assert_eq!(json["tools"][0]["input_schema"]["type"], "object");
        assert!(json["tools"][0].get("parameters").is_none());
    }

    #[test]
    fn parses_stream_events() {
        let start =
            r#"{"type":"message_start","message":{"usage":{"input_tokens":25,"output_tokens":1}}}"#;
        match serde_json::from_str::<AntStreamEvent>(start).unwrap() {
            AntStreamEvent::MessageStart { message } => {
                assert_eq!(message.usage.unwrap().input_tokens, 25)
            }
            other => panic!("expected MessageStart, got {other:?}"),
        }
        let td =
            r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"hi"}}"#;
        match serde_json::from_str::<AntStreamEvent>(td).unwrap() {
            AntStreamEvent::ContentBlockDelta {
                delta: AntDelta::TextDelta { text },
                ..
            } => assert_eq!(text, "hi"),
            other => panic!("expected TextDelta, got {other:?}"),
        }
        let tu = r#"{"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"tu1","name":"calc","input":{}}}"#;
        match serde_json::from_str::<AntStreamEvent>(tu).unwrap() {
            AntStreamEvent::ContentBlockStart {
                index,
                content_block: AntStartBlock::ToolUse { id, name },
            } => {
                assert_eq!(index, 1);
                assert_eq!(id, "tu1");
                assert_eq!(name, "calc");
            }
            other => panic!("expected ToolUse start, got {other:?}"),
        }
        let md = r#"{"type":"message_delta","delta":{"stop_reason":"tool_use"},"usage":{"output_tokens":15}}"#;
        match serde_json::from_str::<AntStreamEvent>(md).unwrap() {
            AntStreamEvent::MessageDelta { delta, usage } => {
                assert_eq!(delta.stop_reason.as_deref(), Some("tool_use"));
                assert_eq!(usage.unwrap().output_tokens, 15);
            }
            other => panic!("expected MessageDelta, got {other:?}"),
        }
        // ping/other — Other (no crash).
        assert!(matches!(
            serde_json::from_str::<AntStreamEvent>(r#"{"type":"ping"}"#).unwrap(),
            AntStreamEvent::Other
        ));
    }

    #[test]
    fn thinking_off_by_default() {
        // Default sampling (thinking=None) — the thinking field isn't sent.
        let json = serde_json::to_value(build_request(
            &req(vec![ApiMessage::user("привет")]),
            "claude-x",
            true,
        ))
        .unwrap();
        assert!(json.get("thinking").is_none());
        assert!(json.get("output_config").is_none());
    }

    /// The mute the application sends (`thinking: false`, effort `none`,
    /// budget `0`) asks for thinking off in so many words: the 5.5 generation
    /// thinks when the field is absent (docs/history/fabula.md §4, *Thinking on
    /// Claude*). No `display`, no effort; a continuation sends neither.
    #[test]
    fn a_muted_turn_asks_for_thinking_disabled() {
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(false);
        r.sampling.reasoning_effort = Some(ReasoningEffort::High);
        r.sampling.reasoning_budget = Some(0);
        let body = build_request(&r, "claude-x", true);
        assert!(body.is_muted());
        assert_eq!(body.mute(), Some(Mute::Disabled));
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["thinking"], serde_json::json!({"type": "disabled"}));
        assert!(json.get("output_config").is_none(), "{json}");
        r.continue_final = true;
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert!(json.get("thinking").is_none());
        assert!(!build_request(&req(vec![]), "claude-x", true).is_muted());
        // The budget mutes alone too: the user's switch stays on beside it on
        // the turns the orchestrator mutes for itself.
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = Some(ReasoningEffort::High);
        r.sampling.reasoning_budget = Some(0);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert_eq!(json["thinking"], serde_json::json!({"type": "disabled"}));
        assert!(json.get("output_config").is_none(), "{json}");
    }

    /// Each shape of thinking off as it goes out, the reply's format kept;
    /// a body that is not muted is not rewritten.
    #[test]
    fn a_muted_body_takes_each_shape_and_keeps_its_format() {
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(false);
        r.output_schema = Some(
            crate::shared::api::contract::OutputSchema::new("mood", r#"{"type":"object"}"#.into())
                .unwrap(),
        );
        let mut body = build_request(&r, "claude-x", true);
        let sent = |body: &AntRequest| {
            let json = serde_json::to_value(body).unwrap();
            (json["thinking"].clone(), json["output_config"].clone())
        };
        let format = serde_json::json!({"type": "json_schema", "schema": {"type": "object"}});
        body.mute_as(Mute::BetweenTools);
        assert_eq!(
            sent(&body),
            (
                serde_json::json!({"type": "between_tools"}),
                serde_json::json!({"format": format})
            )
        );
        body.mute_as(Mute::LowestEffort);
        assert_eq!(
            sent(&body),
            (
                Value::Null,
                serde_json::json!({"effort": "low", "format": format})
            )
        );
        body.mute_as(Mute::Disabled);
        assert_eq!(
            sent(&body),
            (
                serde_json::json!({"type": "disabled"}),
                serde_json::json!({"format": format})
            )
        );
        let mut thinking = thinking_at(ReasoningEffort::High);
        thinking.mute_as(Mute::LowestEffort);
        assert!(thinking.thinks_adaptively(), "a thinking turn is not muted");
        assert_eq!(thinking.effort(), Some("high"));
    }

    /// The refusals as the API sent them on 2026-11-01, each read as the shape
    /// to ask again in; anything else is no answer.
    #[test]
    fn a_refused_mute_names_the_next_shape() {
        let refusal = |status: u16, body: &str| {
            EngineError::status(
                crate::shared::api::error::SUBJECT_ANTHROPIC,
                reqwest::StatusCode::from_u16(status).unwrap(),
                &reqwest::header::HeaderMap::new(),
                body,
            )
        };
        let refused = |body: &str| refusal(400, body);
        assert_eq!(
            refused_mute(
                &refused(DISABLED_REFUSED_NAMING_BETWEEN_TOOLS),
                Mute::Disabled
            ),
            Some(Mute::BetweenTools)
        );
        assert_eq!(
            refused_mute(&refused(DISABLED_REFUSED), Mute::Disabled),
            Some(Mute::LowestEffort)
        );
        assert_eq!(
            refused_mute(&refused(BETWEEN_TOOLS_REFUSED), Mute::BetweenTools),
            Some(Mute::LowestEffort)
        );
        // A refusal of another shape than the one sent, of another field, or
        // not a `400`, is not this one.
        assert_eq!(
            refused_mute(&refused(BETWEEN_TOOLS_REFUSED), Mute::Disabled),
            None
        );
        assert_eq!(
            refused_mute(&refused(DISABLED_REFUSED), Mute::LowestEffort),
            None
        );
        assert_eq!(refused_mute(&refused(EFFORT_REFUSED), Mute::Disabled), None);
        assert_eq!(
            refused_mute(&refusal(529, DISABLED_REFUSED), Mute::Disabled),
            None
        );
    }

    #[test]
    fn thinking_enabled_sends_adaptive_with_effort() {
        // thinking=true → adaptive+summarized; reasoning_effort → output_config.effort.
        // Claude 4.x rejects budget_tokens (reasoning_budget) — DON'T send it.
        let mut r = req(vec![ApiMessage::user("посчитай")]);
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = Some(ReasoningEffort::High);
        r.sampling.reasoning_budget = Some(2048);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert_eq!(json["thinking"]["type"], "adaptive");
        assert_eq!(json["thinking"]["display"], "summarized");
        assert_eq!(json["output_config"]["effort"], "high");
        // reasoning_budget doesn't leak out (no budget_tokens key).
        assert!(json.get("budget_tokens").is_none());
        assert!(json["thinking"].get("budget_tokens").is_none());
    }

    #[test]
    fn thinking_effort_none_omits_output_config() {
        // thinking is enabled, but effort isn't set → output_config isn't sent.
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(true);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert_eq!(json["thinking"]["type"], "adaptive");
        assert!(json.get("output_config").is_none());
    }

    /// A thinking turn at `effort`.
    fn thinking_at(effort: ReasoningEffort) -> AntRequest {
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = Some(effort);
        build_request(&r, "claude-x", true)
    }

    /// The API's own five levels: the top two go out as they are — `xhigh` rode
    /// as `high` until the API had the value — and `minimal`, which it has not,
    /// as `low`.
    #[test]
    fn the_scale_maps_onto_the_apis_five_levels() {
        for (effort, sent) in [
            (ReasoningEffort::Minimal, "low"),
            (ReasoningEffort::Low, "low"),
            (ReasoningEffort::Medium, "medium"),
            (ReasoningEffort::High, "high"),
            (ReasoningEffort::XHigh, "xhigh"),
            (ReasoningEffort::Max, "max"),
        ] {
            assert_eq!(thinking_at(effort).effort(), Some(sent), "{effort:?}");
        }
        // The switch is not a level: thinking on with `none` sends no config.
        assert_eq!(thinking_at(ReasoningEffort::None).effort(), None);
    }

    #[test]
    fn a_refused_level_is_respelt_or_removed() {
        let mut body = thinking_at(ReasoningEffort::XHigh);
        body.respell_effort(Some("high"));
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["output_config"]["effort"], "high");
        assert_eq!(json["thinking"]["type"], "adaptive", "thinking stays on");
        body.respell_effort(None);
        let json = serde_json::to_value(&body).unwrap();
        assert!(json.get("output_config").is_none(), "{json}");
        // A body that carries no effort gains none.
        let mut plain = build_request(&req(vec![ApiMessage::user("hi")]), "claude-x", true);
        plain.respell_effort(Some("high"));
        assert_eq!(plain.effort(), None);
    }

    #[test]
    fn only_a_400_about_the_effort_level_is_a_refusal_of_it() {
        let refusal = |status: u16, body: &str| {
            EngineError::status(
                crate::shared::api::error::SUBJECT_ANTHROPIC,
                reqwest::StatusCode::from_u16(status).unwrap(),
                &reqwest::header::HeaderMap::new(),
                body,
            )
        };
        assert!(refuses_effort(&refusal(400, EFFORT_REFUSED)));
        assert!(!refuses_effort(&refusal(529, EFFORT_REFUSED)));
        // The other `400` a thinking turn can meet, measured on the 4.5 generation —
        // each predicate reads its own refusal and not the other's.
        assert!(!refuses_effort(&refusal(400, ADAPTIVE_REFUSED)));
        assert!(refuses_adaptive_thinking(&refusal(400, ADAPTIVE_REFUSED)));
        assert!(!refuses_adaptive_thinking(&refusal(529, ADAPTIVE_REFUSED)));
        assert!(!refuses_adaptive_thinking(&refusal(400, EFFORT_REFUSED)));
    }

    /// A thinking turn at `effort` (or at none) under a reply cap of `max_tokens`,
    /// rewritten for a model without adaptive thinking.
    fn budgeted(effort: Option<ReasoningEffort>, max_tokens: usize) -> serde_json::Value {
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = effort;
        r.sampling.max_tokens = Some(max_tokens);
        let mut body = build_request(&r, "claude-x", true);
        assert!(body.thinks_adaptively());
        body.think_within_a_budget();
        assert!(!body.thinks_adaptively());
        serde_json::to_value(&body).unwrap()
    }

    /// The effort becomes the budget, capped at half the reply's cap, and the
    /// effort parameter itself goes — Sonnet 4.5 and Haiku 4.5 have none.
    #[test]
    fn adaptive_thinking_is_rewritten_as_a_budget() {
        for (effort, max_tokens, budget) in [
            // Room for every wish.
            (Some(ReasoningEffort::Minimal), 64000, 1024),
            (Some(ReasoningEffort::Low), 64000, 1024),
            (Some(ReasoningEffort::Medium), 64000, 8192),
            (Some(ReasoningEffort::High), 64000, 24576),
            (Some(ReasoningEffort::XHigh), 64000, 24576),
            (Some(ReasoningEffort::Max), 64000, 24576),
            // No depth named, or the switch beside thinking on: `medium`'s.
            (None, 64000, 8192),
            (Some(ReasoningEffort::None), 64000, 8192),
            // The app's default cap: half of it is the ceiling.
            (Some(ReasoningEffort::High), 16384, 8192),
            (None, 16384, 8192),
            // The least room there is.
            (Some(ReasoningEffort::High), 2048, 1024),
        ] {
            let json = budgeted(effort, max_tokens);
            assert_eq!(
                json["thinking"],
                serde_json::json!({"type": "enabled", "budget_tokens": budget, "display": "summarized"}),
                "{effort:?} under {max_tokens}"
            );
            assert!(json.get("output_config").is_none(), "{effort:?}: {json}");
            assert!(
                json["thinking"]["budget_tokens"].as_u64().unwrap()
                    < json["max_tokens"].as_u64().unwrap(),
                "the API refuses a budget that is not below the cap"
            );
        }
    }

    /// Under the API's floor there is no budget to give: the turn goes out
    /// without thinking, and without the effort that rode beside it.
    #[test]
    fn no_room_for_a_budget_means_no_thinking() {
        let json = budgeted(Some(ReasoningEffort::High), 2047);
        assert!(json.get("thinking").is_none(), "{json}");
        assert!(json.get("output_config").is_none(), "{json}");
    }

    /// A turn that does not think has nothing to rewrite, and the adaptive
    /// shape itself is unchanged on the wire.
    #[test]
    fn a_turn_without_adaptive_thinking_is_left_alone() {
        let mut plain = build_request(&req(vec![ApiMessage::user("hi")]), "claude-x", true);
        assert!(!plain.thinks_adaptively());
        plain.think_within_a_budget();
        assert!(
            serde_json::to_value(&plain)
                .unwrap()
                .get("thinking")
                .is_none()
        );
        let adaptive = serde_json::to_value(thinking_at(ReasoningEffort::High)).unwrap();
        assert_eq!(
            adaptive["thinking"],
            serde_json::json!({"type": "adaptive", "display": "summarized"})
        );
    }

    #[test]
    fn thinking_block_prepended_to_assistant_tool_use() {
        // An assistant turn with tool_use + a thinking block: thinking comes first (with a signature),
        // then tool_use. Anthropic requires exactly this order (otherwise 400).
        let r = req(vec![
            ApiMessage::user("посчитай"),
            ApiMessage::assistant_tool_calls(
                "",
                vec![ApiToolCall {
                    thought_signature: None,
                    id: "t1".into(),
                    name: "calc".into(),
                    arguments: "{\"x\":1}".into(),
                }],
            )
            .with_thinking_blocks(vec![ThinkingBlock {
                text: "надо сложить".into(),
                signature: "sig-abc".into(),
                id: None,
            }]),
            ApiMessage::tool("t1", "2"),
        ]);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        let blocks = &json["messages"][1]["content"];
        assert_eq!(blocks[0]["type"], "thinking");
        assert_eq!(blocks[0]["thinking"], "надо сложить");
        assert_eq!(blocks[0]["signature"], "sig-abc");
        assert_eq!(blocks[1]["type"], "tool_use");
        assert_eq!(blocks[1]["name"], "calc");
    }

    #[test]
    fn assistant_without_thinking_has_no_thinking_block() {
        // Without a thinking block (a regular/historical turn) — no thinking block in the output.
        let r = req(vec![
            ApiMessage::user("посчитай"),
            ApiMessage::assistant_tool_calls(
                "",
                vec![ApiToolCall {
                    thought_signature: None,
                    id: "t1".into(),
                    name: "calc".into(),
                    arguments: "{}".into(),
                }],
            ),
            ApiMessage::tool("t1", "2"),
        ]);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert_eq!(json["messages"][1]["content"][0]["type"], "tool_use");
    }

    #[test]
    fn parses_signature_delta() {
        let sd = r#"{"type":"content_block_delta","index":0,"delta":{"type":"signature_delta","signature":"sig-xyz"}}"#;
        match serde_json::from_str::<AntStreamEvent>(sd).unwrap() {
            AntStreamEvent::ContentBlockDelta {
                delta: AntDelta::SignatureDelta { signature },
                ..
            } => assert_eq!(signature, "sig-xyz"),
            other => panic!("expected SignatureDelta, got {other:?}"),
        }
    }
    /// A schema whose properties are not in alphabetical order: printed as it
    /// is, `thought` stays ahead of `act`.
    const SCHEMA: &str = r#"{"type":"object","properties":{"thought":{"type":"string"},"act":{"type":"string"}},"required":["thought","act"],"additionalProperties":false}"#;

    fn with_schema(mut r: ChatRequest) -> ChatRequest {
        r.output_schema = Some(
            crate::shared::api::contract::OutputSchema::new("character", SCHEMA.to_owned())
                .unwrap(),
        );
        r
    }

    /// `output_config.format` with the schema's text as it was printed, and no
    /// effort beside it on a turn without thinking (docs/history/fabula.md §4, PR 3).
    #[test]
    fn a_schema_rides_as_output_config_format_in_its_printed_order() {
        let r = with_schema(req(vec![ApiMessage::user("hi")]));
        let text = serde_json::to_string(&build_request(&r, "claude-x", true)).unwrap();
        assert!(
            text.contains(&format!(
                r#""output_config":{{"format":{{"type":"json_schema","schema":{SCHEMA}}}}}"#
            )),
            "{text}"
        );
        assert!(!text.contains("effort"), "{text}");
    }

    #[test]
    fn a_schema_and_an_effort_share_output_config() {
        let mut r = with_schema(req(vec![ApiMessage::user("hi")]));
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = Some(ReasoningEffort::Low);
        let json = serde_json::to_value(build_request(&r, "claude-x", true)).unwrap();
        assert_eq!(json["output_config"]["effort"], "low");
        assert_eq!(json["output_config"]["format"]["type"], "json_schema");
        assert_eq!(json["thinking"]["type"], "adaptive");
    }

    /// The two rewrites that take the effort away leave the format: a 4.5
    /// model thinking within a budget, and an effort the model refused.
    #[test]
    fn taking_the_effort_away_keeps_the_format() {
        let mut r = with_schema(req(vec![ApiMessage::user("hi")]));
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = Some(ReasoningEffort::High);
        r.sampling.max_tokens = Some(8192);
        let mut body = build_request(&r, "claude-x", true);
        body.think_within_a_budget();
        let json = serde_json::to_value(&body).unwrap();
        assert!(json["output_config"].get("effort").is_none(), "{json}");
        assert_eq!(json["output_config"]["format"]["type"], "json_schema");
        assert_eq!(json["thinking"]["type"], "enabled");

        let mut body = build_request(&r, "claude-x", true);
        body.respell_effort(None);
        assert_eq!(body.effort(), None);
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["output_config"]["format"]["type"], "json_schema");
        body.respell_effort(Some("medium"));
        assert_eq!(
            body.effort(),
            None,
            "an effort is never added where none was"
        );

        // Without a schema the config goes with its effort, as before.
        let mut r = req(vec![ApiMessage::user("hi")]);
        r.sampling.thinking = Some(true);
        r.sampling.reasoning_effort = Some(ReasoningEffort::High);
        let mut body = build_request(&r, "claude-x", true);
        body.respell_effort(None);
        let json = serde_json::to_value(&body).unwrap();
        assert!(json.get("output_config").is_none(), "{json}");
    }
}

/// In-stream `error` events — the shape Anthropic sheds load with once a stream is
/// open. See docs/research/cloud-retry-backoff.md §1.2.
#[cfg(test)]
mod stream_error_tests {
    use super::*;

    #[test]
    fn an_overloaded_error_event_is_parsed_rather_than_ignored() {
        // Verbatim from Anthropic's streaming docs.
        let data = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
        let event: AntStreamEvent = serde_json::from_str(data).unwrap();
        let AntStreamEvent::Error { error } = event else {
            panic!("an error event must not land in Other — that is the defect");
        };
        assert_eq!(error.name, "overloaded_error");
        assert_eq!(error.message, "Overloaded");
        assert!(crate::shared::api::error::stream_error_transient(
            &error.name,
            None
        ));
    }

    #[test]
    fn an_error_event_without_a_message_still_names_the_condition() {
        let data = r#"{"type":"error","error":{"type":"api_error"}}"#;
        let AntStreamEvent::Error { error } = serde_json::from_str(data).unwrap() else {
            panic!("expected an error event")
        };
        assert_eq!(
            crate::shared::api::error::stream_error_text(&error.name, &error.message),
            "api_error"
        );
    }

    /// The events that genuinely carry nothing must keep falling through — the new
    /// variant must not widen into them.
    #[test]
    fn uninteresting_events_still_land_in_other() {
        for data in [
            r#"{"type":"ping"}"#,
            r#"{"type":"message_stop"}"#,
            r#"{"type":"content_block_stop","index":0}"#,
        ] {
            assert!(matches!(
                serde_json::from_str::<AntStreamEvent>(data).unwrap(),
                AntStreamEvent::Other
            ));
        }
    }

    /// `/continue` (spec §6.4): the flag right-trims the trailing prefill (a
    /// prefill ending in whitespace is a `400`) and drops the thinking block
    /// (prefill is incompatible with extended thinking) — and with it off the
    /// body is byte-identical, thinking included.
    #[test]
    fn continuation_trims_the_prefill_and_drops_thinking() {
        let mut r = ChatRequest {
            messages: vec![
                ApiMessage::user("вопрос"),
                ApiMessage::assistant("Оборванный ответ "),
            ],
            ..Default::default()
        };
        r.sampling.thinking = Some(true);
        let off = serde_json::to_value(build_request(&r, "claude-haiku-4-5", false)).unwrap();
        assert_eq!(
            off["messages"][1]["content"][0]["text"],
            "Оборванный ответ "
        );
        assert_eq!(off["thinking"]["type"], "adaptive");

        r.continue_final = true;
        let on = serde_json::to_value(build_request(&r, "claude-haiku-4-5", false)).unwrap();
        assert_eq!(
            on["messages"][1]["content"][0]["text"], "Оборванный ответ",
            "the wire copy is right-trimmed; the stored message keeps its bytes"
        );
        assert!(
            on.get("thinking").is_none(),
            "prefill is incompatible with extended thinking"
        );
        // ...and nothing else moves with the flag.
        let (mut a, mut b) = (off, on);
        for j in [&mut a, &mut b] {
            j.as_object_mut().unwrap().remove("thinking");
            j["messages"][1]["content"][0]
                .as_object_mut()
                .unwrap()
                .remove("text");
        }
        assert_eq!(
            a, b,
            "the flag touches only the trim and the thinking block"
        );
    }
}

/// Anthropic's cache fields and the whole-prompt sum
/// (docs/research/cached-tokens.md §4.2).
#[cfg(test)]
mod cache_figure_tests {
    use super::AntUsage;

    /// With caching on, `input_tokens` is only the uncached remainder: the
    /// figures of docs/research/prompt-caching.md §3.3 (13 fresh, 2304
    /// written, 5067 read) are one 7384-token prompt, as every other wire
    /// would report it.
    #[test]
    fn the_prompt_is_the_sum_of_the_three_input_fields() {
        let start: AntUsage = serde_json::from_str(
            r#"{"input_tokens":13,"cache_creation_input_tokens":2304,"cache_read_input_tokens":5067,"output_tokens":1}"#,
        )
        .unwrap();
        let u = start.token_usage(42);
        assert_eq!(u.prompt_tokens, 7384);
        assert_eq!(
            (u.cached_tokens, u.cache_write_tokens),
            (Some(5067), Some(2304))
        );
        assert_eq!((u.completion_tokens, u.reasoning_tokens), (42, 0));
    }

    /// Nothing asks Anthropic to cache today: the fields come as zeros, and
    /// the prompt is `input_tokens` alone. A `message_start` without them
    /// reports no figure at all.
    #[test]
    fn zeros_are_a_miss_and_absence_is_no_figure() {
        let zeros: AntUsage = serde_json::from_str(
            r#"{"input_tokens":6910,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}"#,
        )
        .unwrap();
        let u = zeros.token_usage(2);
        assert_eq!(
            (u.prompt_tokens, u.cached_tokens, u.cache_write_tokens),
            (6910, Some(0), Some(0))
        );
        let bare: AntUsage = serde_json::from_str(r#"{"input_tokens":10}"#).unwrap();
        let u = bare.token_usage(2);
        assert_eq!(
            (u.prompt_tokens, u.cached_tokens, u.cache_write_tokens),
            (10, None, None)
        );
    }
}
