//! A chat message and related types. See spec §5.1.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::message_image::MessageImage;
use crate::entities::sampling::SamplingConfig;
use crate::shared::config::ServerMode;

/// The message's role in the chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

/// A tool-call record (for collapsible tool blocks in the UI). See spec §5.1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallRecord {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// A thought signature (Gemini 3 `thoughtSignature`) tied to this call.
    /// Persisted for history replay: Gemini 3 requires the signature on historical
    /// `functionCall`s (otherwise `400`). Other providers — `None` (Anthropic/OpenAI
    /// have one signature per turn, not persisted). See docs/research/gemini-native-client.md §2.3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thought_signature: Option<String>,
    /// How many images this call returned (spec §9.10). A **count**, deliberately: the
    /// pixels live on the `Tool` message the call produced, and the feed only needs to
    /// know a chip is due. Persisting the count is what makes a reloaded conversation
    /// show the same block as a live one, without the feed having to walk to another
    /// message to find out. Additive — old records read as `0`.
    #[serde(default, skip_serializing_if = "crate::entities::message::is_zero")]
    pub images: usize,
    /// The sub-agent run a `call_subagent` call produced — its whole transcript,
    /// kept on the record so it lives and dies with the exchange that made it
    /// (spec §9.3.2, docs/research/subagent-chats.md §3.1). Boxed: a run holds
    /// messages, which hold records, and the type is recursive. Additive — old
    /// records read `None` and render as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent: Option<Box<crate::entities::subagent::SubagentRun>>,
}

/// `skip_serializing_if` for a count that is almost always zero.
pub(crate) fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// The same, for a `u64` counter.
pub(crate) fn is_zero_u64(n: &u64) -> bool {
    *n == 0
}

/// Why a reply's generation ended (spec §6.4). Recorded on the assistant
/// message so `/continue` can tell an interrupted reply (`Cancelled`/`Error`/
/// `Length`) from one the model finished on its own (`Stop`). Additive
/// (ADR 0006): messages stored before the field read as `None`, which the
/// command treats as "unknown, continuable" — the interruptions worth resuming
/// predate the bookkeeping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageFinish {
    /// The model finished on its own (EOS).
    Stop,
    /// Cut by the token/context limit (`finish_reason = length`).
    Length,
    /// Cancelled by the user (`Esc`/`/stop`).
    Cancelled,
    /// The stream failed mid-reply (transport drop, provider error).
    Error,
}

/// A snapshot of the generation parameters actually applied to the message.
///
/// `sampling` holds **only** the fields available in the engine mode at generation
/// time (see [`SamplingConfig::retain_supported`]) — other fields the engine
/// wouldn't have accepted, so they don't make it into the "what was applied"
/// snapshot. `mode` — the engine mode (managed/external/openai/gemini/claude),
/// `model` — the model name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub sampling: SamplingConfig,
    /// The engine mode the message was generated with. `#[serde(default)]` → old
    /// messages without the field read as `Managed`.
    #[serde(default)]
    pub mode: ServerMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The company that served the request, where the endpoint names one — a
    /// gateway does (`"Amazon Bedrock"` behind an Anthropic slug). Recorded and
    /// not yet shown (docs/research/openrouter-mode.md, fork F11). Additive
    /// (ADR 0006): absent from every message written before it, and from every
    /// engine that is not a gateway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// What **this round's** request cost on the gateway's own meter, in
    /// billionths of a dollar. One round, not the turn: a turn's tool rounds
    /// are requests of their own. Additive, like `provider`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_nanos: Option<u64>,
    /// How this reply's generation ended. See [`MessageFinish`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish: Option<MessageFinish>,
}

/// A chat message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub role: MessageRole,
    pub text: String,
    /// The reasoning (CoT) block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thoughts: Option<String>,
    /// Tool calls in this message.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCallRecord>,
    pub timestamp: DateTime<Utc>,
    #[serde(default = "default_true")]
    pub is_markdown: bool,
    /// The assistant message starts a **new bubble** in the feed (not merged with
    /// the previous assistant block). Set by the control tool "write another
    /// message" (`send_followup_message`) for the second and later messages.
    /// `false` by default — the normal agentic-loop round merging. See spec §9.3.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new_bubble: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<MessageMetadata>,
    /// For the `Tool` role: the tool-call id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    /// For the `Tool` role: the tool name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
    /// Images attached to this message (spec §9.10). Message-scoped, unlike file
    /// attachments: an image belongs to the turn that introduced it and is replayed as
    /// ordinary history afterwards. Additive (ADR 0006 F12) — old chats read unchanged
    /// and a chat without images serializes exactly as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<MessageImage>,
    /// A **task notification** (spec §9.3.2, docs/research/background-subagents.md
    /// §4.4): the run whose result this row delivers. Stored on a `System` row —
    /// the feed's note look — and sent to the model as *user* text, merged in
    /// front of the user message that follows it, so a later request sees the
    /// result exactly where the model first read it. Additive (ADR 0006 F12):
    /// old chats read `None`, and a chat without one serializes as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notification: Option<Uuid>,
    /// The notification is a **follow-up** coming due (spec §9.3.6) rather than a
    /// run's result: `notification` names the follow-up, and while nothing the
    /// person wrote follows the row, the request adds the woken turn's choice to
    /// write first or stay silent. Additive like `notification`: an older binary
    /// reads the row as a plain task notification.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub followup: bool,
    /// The person's words came as a **voice note** from the messenger and are
    /// the recogniser's transcript (ADR 0013, stage C, D7 (a)): the feed marks
    /// the row with its length, and the request labels it so a misheard word
    /// reads as the recogniser's. The recording itself is not kept. Additive
    /// (ADR 0006 F12): old chats read `None`, and a chat without one serializes
    /// as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<VoiceMark>,
    /// The thought signature on an assistant reply's **text** (Gemini 3 and later:
    /// `thoughtSignature` on the last part of a reply without calls), resent with
    /// the text on every later turn — not enforced, recommended by Google for the
    /// reasoning's quality (docs/journal/engine.md, "Gemini 4 takes thinking
    /// levels"). A call's signature lives on its [`ToolCallRecord`]. Other
    /// providers — `None`; an opaque token, never shown. Additive (ADR 0006 F12):
    /// old chats read `None`, and a reply without one serializes as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thought_signature: Option<String>,
    /// When the person last changed this message's text where it stands
    /// (`/edit N`, docs/research/message-edit.md F3): the feed marks the
    /// header `edited`. Only the moment is kept — never the text it replaced,
    /// so an edit that removes something pasted by mistake removes it from the
    /// file. Additive (ADR 0006 F12): old chats read `None`, an older build
    /// drops the mark on its next save and nothing else, and a message never
    /// edited serializes as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<DateTime<Utc>>,
}

/// What is kept of a voice note: how long it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceMark {
    pub seconds: u32,
}

fn default_true() -> bool {
    true
}

impl Message {
    /// Creates a message with a new `id` and the current time.
    pub fn new(role: MessageRole, text: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            role,
            text: text.into(),
            thoughts: None,
            tool_calls: Vec::new(),
            timestamp: Utc::now(),
            is_markdown: true,
            new_bubble: false,
            metadata: None,
            tool_call_id: None,
            tool_name: None,
            images: Vec::new(),
            notification: None,
            followup: false,
            voice: None,
            thought_signature: None,
            edited_at: None,
        }
    }

    pub fn user(text: impl Into<String>) -> Self {
        Self::new(MessageRole::User, text)
    }

    /// A task notification delivering the background run `run`'s result
    /// (see [`Message::notification`]): a `System` row for the feed, user text
    /// on the wire.
    pub fn notification(run: Uuid, text: impl Into<String>) -> Self {
        let mut m = Self::new(MessageRole::System, text);
        m.notification = Some(run);
        m
    }

    /// A follow-up's notice coming due (see [`Message::followup`]): a notification
    /// row naming the follow-up `id`.
    pub fn followup_notice(id: Uuid, text: impl Into<String>) -> Self {
        let mut m = Self::notification(id, text);
        m.followup = true;
        m
    }

    /// Whether this row is a follow-up's notice.
    pub fn is_followup_notice(&self) -> bool {
        self.followup && self.notification.is_some()
    }

    /// Whether this row is a task notification — a user-side boundary of the
    /// conversation for the model, a note for the feed.
    pub fn is_notification(&self) -> bool {
        self.notification.is_some()
    }

    /// A user message carrying the images staged with `/image attach` (spec §9.10).
    /// Builder-style, because the images are known only at send time — staging lives in
    /// the orchestrator until the turn that consumes it.
    pub fn with_images(mut self, images: Vec<MessageImage>) -> Self {
        self.images = images;
        self
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self::new(MessageRole::Assistant, text)
    }

    /// A user message that came as a voice note `seconds` long (see
    /// [`Message::voice`]).
    pub fn with_voice(mut self, seconds: u32) -> Self {
        self.voice = Some(VoiceMark { seconds });
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_roundtrip_minimal_message() {
        let m = Message::user("привет");
        let json = serde_json::to_string(&m).unwrap();
        let back: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(m, back);
    }

    #[test]
    fn role_serializes_lowercase() {
        let json = serde_json::to_string(&MessageRole::Assistant).unwrap();
        assert_eq!(json, "\"assistant\"");
    }

    #[test]
    fn defaults_applied_on_minimal_json() {
        // No is_markdown/tool_calls — the defaults should apply.
        let raw = format!(
            r#"{{"id":"{}","role":"user","text":"hi","timestamp":"2026-06-14T00:00:00Z"}}"#,
            Uuid::nil()
        );
        let m: Message = serde_json::from_str(&raw).unwrap();
        assert!(m.is_markdown);
        assert!(m.tool_calls.is_empty());
        assert!(m.thoughts.is_none());
    }

    #[test]
    fn images_are_additive_and_not_serialized_when_empty() {
        // A message without images must serialize exactly as it did before the field
        // existed — that is what keeps every stored chat readable by both binaries.
        let plain = Message::user("hi");
        assert!(!serde_json::to_string(&plain).unwrap().contains("images"));
        // And an old chat file, which has no such key, reads with no migration.
        let raw = format!(
            r#"{{"id":"{}","role":"user","text":"hi","timestamp":"2026-06-14T00:00:00Z"}}"#,
            Uuid::nil()
        );
        let m: Message = serde_json::from_str(&raw).unwrap();
        assert!(m.images.is_empty());

        // With an image the payload round-trips whole (it is the chat file that stores
        // it — fork F2 of docs/research/multimodal-images.md).
        let with_image = Message::user("look").with_images(vec![
            crate::entities::message_image::MessageImage::new(
                "a.png",
                "D:\\a.png",
                "image/png",
                40,
                30,
                "AAAA".into(),
            ),
        ]);
        let json = serde_json::to_string(&with_image).unwrap();
        assert!(json.contains("\"images\""));
        let back: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(back, with_image);
    }

    #[test]
    fn tool_call_thought_signature_defaults_and_roundtrips() {
        // An old record with no field reads as None (no migration).
        let raw = r#"{"id":"c1","name":"calc","arguments":{}}"#;
        let rec: ToolCallRecord = serde_json::from_str(raw).unwrap();
        assert!(rec.thought_signature.is_none());
        // With a signature — round-trip; an empty field isn't serialized.
        let with_sig = ToolCallRecord {
            id: "c1".into(),
            name: "calc".into(),
            arguments: serde_json::json!({}),
            result: None,
            thought_signature: Some("SIG".into()),
            images: 0,
            subagent: None,
        };
        let json = serde_json::to_string(&with_sig).unwrap();
        assert!(json.contains("thought_signature"));
        let back: ToolCallRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(back.thought_signature.as_deref(), Some("SIG"));
        // Without a signature — the key is absent (skip_serializing_if).
        let no_sig = ToolCallRecord {
            id: "c1".into(),
            name: "calc".into(),
            arguments: serde_json::json!({}),
            result: None,
            thought_signature: None,
            images: 0,
            subagent: None,
        };
        assert!(
            !serde_json::to_string(&no_sig)
                .unwrap()
                .contains("thought_signature")
        );
    }

    /// A reply's text signature is additive (ADR 0006 F12): a message stored
    /// before it reads `None` and one without it serializes as before; one that
    /// has it round-trips.
    #[test]
    fn reply_thought_signature_is_additive() {
        let raw = r#"{"id":"00000000-0000-0000-0000-000000000001","role":"assistant","text":"hi","timestamp":"2026-11-20T00:00:00Z"}"#;
        let old: Message = serde_json::from_str(raw).unwrap();
        assert!(old.thought_signature.is_none());
        assert!(
            !serde_json::to_string(&old)
                .unwrap()
                .contains("thought_signature")
        );
        let mut signed = Message::assistant("hi");
        signed.thought_signature = Some("SIG".into());
        let json = serde_json::to_string(&signed).unwrap();
        let back: Message = serde_json::from_str(&json).unwrap();
        assert_eq!(back.thought_signature.as_deref(), Some("SIG"));
    }

    /// The end-state field is additive (ADR 0006): a snapshot without it stays
    /// byte-stable and reads back as `None`; a recorded state round-trips in
    /// its lowercase wire spelling.
    #[test]
    fn metadata_finish_is_additive() {
        let mut md = MessageMetadata {
            sampling: Default::default(),
            mode: Default::default(),
            model: None,
            provider: None,
            cost_nanos: None,
            finish: None,
        };
        let js = serde_json::to_string(&md).unwrap();
        assert!(!js.contains("finish"), "absent must stay absent: {js}");
        let back: MessageMetadata = serde_json::from_str(&js).unwrap();
        assert_eq!(back.finish, None);

        md.finish = Some(MessageFinish::Length);
        let js = serde_json::to_string(&md).unwrap();
        assert!(js.contains("\"finish\":\"length\""), "{js}");
        let back: MessageMetadata = serde_json::from_str(&js).unwrap();
        assert_eq!(back.finish, Some(MessageFinish::Length));
    }

    /// Fork F11 of docs/research/openrouter-mode.md: who served a round and
    /// what it cost are recorded beside the model, and both are additive
    /// (ADR 0006). A snapshot written before they existed — here one in the
    /// words of a stored chat — reads with neither; a message from an engine
    /// that is not a gateway is written without the keys, so its chat file
    /// stays readable by the binary that wrote it; and a recorded pair comes
    /// back as it went, the cost a whole number of billionths.
    #[test]
    fn who_served_a_round_and_its_cost_are_additive() {
        /// The record as a chat file holds it, the sampling snapshot aside.
        fn stored_as(md: &MessageMetadata) -> serde_json::Value {
            let mut json = serde_json::to_value(md).unwrap();
            if let Some(record) = json.as_object_mut() {
                record.remove("sampling");
            }
            json
        }
        let stored = r#"{"sampling":{"temperature":0.7},"mode":"external","model":"qwen-3.6","finish":"stop"}"#;
        let old: MessageMetadata = serde_json::from_str(stored).unwrap();
        assert_eq!((old.provider.as_deref(), old.cost_nanos), (None, None));
        assert_eq!(
            stored_as(&old),
            serde_json::json!({"mode":"external","model":"qwen-3.6","finish":"stop"}),
            "absent must stay absent"
        );

        let served = MessageMetadata {
            mode: ServerMode::OpenRouter,
            model: Some("anthropic/claude-haiku-4.5".into()),
            provider: Some("Amazon Bedrock".into()),
            cost_nanos: Some(37_000),
            ..old
        };
        assert_eq!(
            stored_as(&served),
            serde_json::json!({
                "mode": "openrouter",
                "model": "anthropic/claude-haiku-4.5",
                "provider": "Amazon Bedrock",
                "cost_nanos": 37_000,
                "finish": "stop"
            })
        );
        let written = serde_json::to_string(&served).unwrap();
        let back: MessageMetadata = serde_json::from_str(&written).unwrap();
        assert_eq!(back, served);

        // A free round costs nothing, and that is a figure: it is written.
        let free = MessageMetadata {
            cost_nanos: Some(0),
            ..served
        };
        assert_eq!(stored_as(&free)["cost_nanos"], 0);
    }
}
