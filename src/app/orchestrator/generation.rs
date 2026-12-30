//! Assistant reply generation: send/regenerate/delete-exchange commands,
//! starting a turn, and the background task for the client-side agentic loop (spec §6.3).

use std::collections::HashSet;
use std::sync::Arc;

use futures_util::StreamExt;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::app::events::{AppEvent, FeedLanding, ToolDecision};
use crate::entities::chat::DeletedCause;
use crate::entities::chat_branch::ParkCause;
use crate::entities::message::{
    Message, MessageFinish, MessageMetadata, MessageRole, ToolCallRecord,
};
use crate::entities::profile::ToolId;
use crate::entities::sampling::SamplingConfig;
use crate::entities::subagent::{RunKind, RunOutcome, SubagentRun};
use crate::features::tools::subagent::{
    CALL_SUBAGENT_ID, START_SUBAGENT_ID, SubagentArgs, withheld_from_subagent,
};
use crate::features::tools::{
    ChatEffect, ToolContext, ToolParams, ToolRegistry, TurnInfo, control, effective_tool_ids,
};
use crate::shared::api::{
    ApiMessage, ApiToolCall, ChatChunk, ChatRequest, EngineBackend, FinishReason,
    ThinkingAccumulator, ThinkingBlock, ThinkingRef, ToolCallAccumulator, VisionSupport,
};
use crate::shared::config::ServerMode;
use crate::shared::session_budget::SessionBudget;
use crate::shared::tokens::estimate_prompt;

use super::Orchestrator;
use super::request::{
    PromptContext, RequestEnv, build_request, build_request_in, observation_query,
    user_message_times, withhold_images,
};

/// How long the turn waits to learn whether the engine takes images
/// ([`TurnLoop::vision`]). Long enough for a local `/props` many times over, short enough
/// that a server which accepts a connection and then says nothing cannot hold a turn.
const VISION_PROBE: std::time::Duration = std::time::Duration::from_secs(5);

/// Result of a completed generation task (internal channel).
/// What the generation task sends the orchestrator on its one channel: the
/// turn's progress while it runs, then its result. One channel, so every
/// progress message of a turn is delivered **before** its result — which is
/// what lets the orchestrator's in-flight table (docs/subagent-live.md §3.2)
/// be dropped at landing without a race.
pub(super) enum GenMessage {
    Progress { id: Uuid, progress: TurnProgress },
    Done(GenResult),
}

/// One step of a running turn, as the orchestrator's in-flight table needs
/// it (docs/subagent-live.md §3.1): the parent's rounds as they file, and a
/// sub-agent run's life — start, rounds, end — so the transcript is a row of
/// the list and openable while it runs (spec §9.3.2).
pub(super) enum TurnProgress {
    /// The parent's loop filed a round: its assistant message, then the tool
    /// messages — exactly what `file_round` pushed.
    RoundFiled(Vec<Message>),
    /// A sub-agent is about to run: the run as it will land — id, persona,
    /// title, `name`, `created_at`, `User(message)` — with no rounds and no
    /// outcome yet.
    ChildStarted(Box<SubagentRun>),
    /// The sub-agent's loop filed a round. Every `Child*` step names its
    /// run: several runs can be in flight at once (spec §9.3.2, stage 2 of
    /// docs/research/parallel-subagents.md), and the mirror keys on the id.
    ChildRoundFiled { run: Uuid, messages: Vec<Message> },
    /// One step of the turn's own stream (docs/history/subagent-live.md §8,
    /// last bullet): the orchestrator mirrors the round in progress, so the
    /// chat's feed can be rebuilt whole when the user comes back to it
    /// mid-turn. The screen gets the same step directly, as it always did.
    OwnStep(StreamStep),
    /// One step of the sub-agent's stream (§8): the same events its loop
    /// would send a feed, carried as progress so they stay in order with
    /// `ChildRoundFiled` on the one channel. The orchestrator keeps the
    /// round's partial and forwards the step to the screen while the
    /// transcript is the open conversation.
    ChildStep { run: Uuid, step: StreamStep },
    /// The sub-agent run's own token count so far (completion, reasoning).
    ChildTokens {
        run: Uuid,
        completion: u64,
        reasoning: Option<u32>,
    },
    /// Where a run stands (spec §11.10, docs/research/tasks-screen.md §4.3):
    /// the same report the status-bar chip gets straight from the task
    /// ([`AppEvent::SubagentProgress`]), carried to the orchestrator too and
    /// stored on the run's mirror — so a background run's position outlives
    /// the screen that happens to be open, and the tasks screen reads it
    /// off the seat.
    ChildProgress {
        run: Uuid,
        progress: crate::app::events::SubagentProgress,
    },
    /// A dialogue's next line begins (spec §9.13): which side of the
    /// transcript the coming stream belongs to, so the open transcript draws
    /// it in the right bubble. Also resets the round-in-progress partial.
    ChildLineStarted { run: Uuid, role: MessageRole },
    /// A dialogue **edited** its transcript — the director discarded or
    /// rewrote a line — so appending cannot express it: the full replacement.
    ChildTranscript { run: Uuid, messages: Vec<Message> },
    /// The run returned; the landed run carries the same fields.
    ChildEnded {
        run: Uuid,
        outcome: RunOutcome,
        finished_at: chrono::DateTime<chrono::Utc>,
        tokens: u64,
    },
    /// A `start_subagent` call (spec §9.3.2,
    /// docs/research/background-subagents.md §4.2): everything the run
    /// needs, built by the parent as for a group child, handed to the
    /// orchestrator to spawn **outside** the turn — its own task, its own
    /// token, the app's budget. The parent's record lands with the turn
    /// carrying a placeholder; [`super::Orchestrator::spawn_background_run`]
    /// fills it in when the run ends.
    BackgroundStart(Box<BackgroundStart>),
}

/// One step of a loop's stream, as the orchestrator mirrors it (see
/// [`TurnProgress::OwnStep`] / [`TurnProgress::ChildStep`]).
pub(super) enum StreamStep {
    Chunk(String),
    Thoughts(String),
    ToolStarted {
        call_id: String,
        name: String,
        arguments: String,
    },
    ToolCall {
        call_id: String,
        name: String,
        arguments: String,
        result: String,
        images: usize,
    },
    Continue,
    Rewrite,
}

impl StreamStep {
    /// The step as the screen takes it, under `stream` — the id the feed
    /// showing it accepts (a sub-agent's transcript, a messenger's turn).
    pub(super) fn into_event(self, stream: Uuid) -> AppEvent {
        match self {
            StreamStep::Chunk(text) => AppEvent::Chunk {
                generation_id: stream,
                text,
            },
            StreamStep::Thoughts(text) => AppEvent::Thoughts {
                generation_id: stream,
                text,
            },
            StreamStep::ToolStarted {
                call_id,
                name,
                arguments,
            } => AppEvent::ToolCallStarted {
                generation_id: stream,
                call_id,
                name,
                arguments,
            },
            StreamStep::ToolCall {
                call_id,
                name,
                arguments,
                result,
                images,
            } => AppEvent::ToolCall {
                generation_id: stream,
                call_id,
                name,
                arguments,
                result,
                images,
            },
            StreamStep::Continue => AppEvent::AssistantContinue {
                generation_id: stream,
            },
            StreamStep::Rewrite => AppEvent::AssistantRewrite {
                generation_id: stream,
            },
        }
    }
}

/// Which surface a turn answers (ADR 0013): the terminal's one turn, or a
/// messenger's seat beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Surface {
    Terminal,
    Bridge,
}

pub(super) struct GenResult {
    pub(super) id: Uuid,
    pub(super) chat_id: Uuid,
    /// New domain messages (assistant with tool_calls, tool results, the final one) —
    /// in order of appearance; the orchestrator appends them to `Chat`.
    pub(super) messages: Vec<Message>,
    /// Tool effects (applied by the orchestrator — the owner of `Chat`).
    pub(super) effects: Vec<ChatEffect>,
    /// Messages discarded by the "rewrite" tool (`rewrite_current_message`):
    /// the previous (incorrect) version + its tool message. Kept in `Chat.deleted`
    /// for manual recovery; not part of inference/the feed. See spec §9.3.
    pub(super) deleted: Vec<Message>,
    /// What the **last** round of this turn actually cost, as the server counted
    /// it. The auto-compaction trigger reads it (spec §6.7); `None` when the
    /// provider reported no `usage`, and then the trigger stays quiet rather than
    /// guessing (sub-decision S2).
    pub(super) usage: Option<TurnUsage>,
    /// The message this turn **continues** (`/continue`, spec §6.4): the turn's
    /// first assistant message is folded into it in place rather than pushed.
    pub(super) continuation: Option<Uuid>,
    /// How many of the chat's images the request carried as markers, because the engine
    /// takes none — the orchestrator's once-per-chat note reads it.
    pub(super) images_withheld: usize,
    /// The turn's last request beside the size the server reported for it, and the
    /// engine generation it was measured on — what the chat's next turn is bounded
    /// by (docs/research/prompt-cut-detection.md §3.1). `None` off an external
    /// server and when no round reported a size.
    pub(super) anchor: Option<(u64, super::prompt_cut::PromptAnchor)>,
    /// The turn was one the app started on a notice (see [`GenSpawn::woken`]) —
    /// whose `<silent>` is taken back out (spec §9.3.6).
    pub(super) woken: bool,
}

/// The exact size of one round, as reported by the server's `usage`.
///
/// The last round of a turn is the largest — within a turn the history only
/// grows — and the *next* turn's prompt is close to `prompt + completion` plus
/// whatever the user types, which is what makes this a usable trigger input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TurnUsage {
    pub(super) prompt_tokens: u32,
    pub(super) completion_tokens: u64,
    /// The turn's largest prefill sample as the engine measured it (llama.cpp
    /// only; `None` elsewhere) — what the slow-prefill note is computed
    /// from (docs/research/slow-prefill-detection.md §3).
    pub(super) prefill: Option<crate::shared::api::contract::Prefill>,
    /// The first round of the turn the server processed less of than it
    /// certainly held — cut in silence to fit its window, as Ollama does
    /// (docs/research/prompt-cut-detection.md). Then `prompt_tokens` is the cut
    /// figure, and the trigger reads the cut itself instead. Told of an
    /// external server only.
    pub(super) cut: Option<super::prompt_cut::PromptCut>,
}

impl TurnUsage {
    /// A lower bound on the next turn's prompt: this turn's prompt plus what was
    /// generated on top of it. The user's next message and any injection deltas
    /// come on top — which the threshold's headroom is there to absorb.
    pub(super) fn next_prompt_estimate(self) -> u64 {
        self.prompt_tokens as u64 + self.completion_tokens
    }
}

/// What `/continue` resumes (spec §6.4): the trailing partial assistant
/// message. `text` rides along for the echo filter — llama.cpp returns
/// prefill + continuation, and the stream must not re-deliver what is already
/// on screen (docs/research/continue-generation.md §4d, §7.1).
#[derive(Debug, Clone)]
pub(super) struct ContinuationSeed {
    pub(super) message_id: Uuid,
    pub(super) text: std::sync::Arc<str>,
}

impl TurnLoop<'_> {
    /// Whether a text tail this loop leaves could be resumed by `/continue`:
    /// the mode's answer, unless its prefill takes no history with a tool call
    /// and this one holds some — the chat's, or the loop's own rounds
    /// ([`ServerMode::continues_without_tools_only`]).
    fn prefill_resumes(&self) -> bool {
        self.shared.continuation_supported
            && !(self.shared.engine_mode.continues_without_tools_only()
                && (self.shared.history_carries_tools || carries_tool_calls(&self.messages)))
    }
}

/// Whether `messages` hold a tool call: an assistant message with calls, or a
/// tool result.
fn carries_tool_calls(messages: &[Message]) -> bool {
    messages
        .iter()
        .any(|m| m.role == MessageRole::Tool || !m.tool_calls.is_empty())
}

/// Strips a server echo of the continuation seed from the front of a round's
/// text stream. Bytes are withheld while they keep matching the seed; on a
/// full match the echo is dropped and everything after it flows; on the first
/// mismatch the withheld bytes plus the current delta flow as real content —
/// a non-echoing server (a future llama.cpp, vLLM) loses nothing. A stream
/// that dies while still matching was echoing (the only servers this filter
/// is enabled for echo, and real content diverges at the first new byte), so
/// the withheld bytes are dropped rather than appended twice.
pub(super) struct EchoFilter {
    seed: std::sync::Arc<str>,
    matched: usize,
    decided: bool,
}

impl EchoFilter {
    pub(super) fn new(seed: std::sync::Arc<str>) -> Self {
        Self {
            seed,
            matched: 0,
            decided: false,
        }
    }

    /// The visible part of `delta` — empty while the echo is being consumed,
    /// possibly prefixed with previously withheld bytes on a mismatch.
    pub(super) fn push(&mut self, delta: &str) -> String {
        if self.decided {
            return delta.to_string();
        }
        let remaining = &self.seed.as_bytes()[self.matched..];
        let n = delta.len().min(remaining.len());
        if delta.as_bytes()[..n] == remaining[..n] {
            self.matched += n;
            if self.matched == self.seed.len() {
                self.decided = true;
                // `n` ends exactly where the seed does — a char boundary of
                // the seed, and the bytes match, so of `delta` too.
                return delta[n..].to_string();
            }
            String::new()
        } else {
            self.decided = true;
            // The withheld bytes are byte-identical to the seed's prefix, and
            // `matched` only ever advanced by whole deltas — a char boundary.
            format!("{}{delta}", &self.seed[..self.matched])
        }
    }
}

impl Orchestrator {
    pub(super) fn handle_send(&mut self, text: String) {
        if !self.gen_state.is_idle() {
            return;
        }
        // A messenger's turn is running in this chat (ADR 0013, D1): the text
        // goes back to the box rather than start a second turn here.
        if self.seat_holds_open_chat() {
            let _ = self.evt_tx.send(AppEvent::RestoreInput(text));
            return;
        }
        let text = text.trim().to_string();
        // An empty message is normally nothing to send — unless images are staged, in
        // which case "look at this" with no words is a complete request (spec §9.10).
        let has_staged_images = self
            .active_id
            .and_then(|id| self.staged_images.get(&id))
            .is_some_and(|staged| !staged.is_empty());
        if text.is_empty() && !has_staged_images {
            return;
        }
        let Some(active_id) = self.active_id else {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale().t("ui.err.no_active_chat").into(),
            ));
            return;
        };
        // A sub-agent transcript is read-only (spec §11.2): the screen refuses
        // first; this is the route-independent answer, with the text returned.
        if self.parent_of(active_id).is_some() {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale().t("ui.err.read_only_chat").into(),
            ));
            let _ = self.evt_tx.send(AppEvent::RestoreInput(text));
            return;
        }
        let Some(backend) = self.ready_backend() else {
            // Server not ready: the UI already cleared the input box — return the
            // text so the user doesn't lose the message (the error is shown separately).
            let _ = self.evt_tx.send(AppEvent::RestoreInput(text));
            return;
        };

        // Staging is consumed here and nowhere else: the images become part of the
        // message, and from this point `/image remove` can no longer reach them. Taken
        // only after every early return above, so a failed send leaves them staged.
        let images = self.take_staged_images(active_id);
        // Pasted images whose names are still on their way park the turn until they
        // land (docs/research/pasted-image-names.md F4).
        let unnamed = self
            .name_board
            .pending(&images.iter().map(|i| i.id).collect::<Vec<_>>());

        // Add the user's message to the history and echo it in the feed. The UI
        // cleared the input box on send — also clear the chat's saved draft.
        let sent;
        {
            let Some(chat) = self.chat_mut(active_id) else {
                return;
            };
            let message = Message::user(&text).with_images(images);
            sent = message.id;
            chat.push_message(message);
            chat.draft.clear();
        }
        self.mark_dirty(active_id);
        let _ = self.evt_tx.send(AppEvent::UserMessage {
            text,
            id: Some(sent),
        });
        // The message may be the line's own continuation at a place a branch
        // is parked: its bubble then carries a variants mark.
        self.refresh_branches(active_id);

        if !unnamed.is_empty() {
            self.park_turn(active_id, backend, unnamed);
            return;
        }
        self.start_generation(active_id, backend, None);
        self.title_after_user_message(active_id);
    }

    /// Announces a terminal turn and begins the state machine on it — unless it was
    /// reserved, which did both when it was parked (docs/research/pasted-image-names.md
    /// F4, [`super::pasted_names`]).
    fn begin_turn(
        &mut self,
        started: AppEvent,
        id: Uuid,
        cancel: &CancellationToken,
        reserved: bool,
    ) {
        if reserved {
            return;
        }
        let _ = self.evt_tx.send(started);
        self.gen_state.begin(id, cancel.clone());
    }

    /// Automatic titling at the `AfterUserMessage` point (spec §11.2), fired for the
    /// conversation's first user message — **after** the reply's own request, so on a
    /// single-slot server the title never queues ahead of the answer
    /// (docs/history/auto-chat-title.md D3). A parked turn fires it when it starts.
    pub(super) fn title_after_user_message(&mut self, chat_id: Uuid) {
        if self
            .chats
            .iter()
            .find(|c| c.id == chat_id)
            .is_some_and(|c| crate::features::rename_chat::is_first_user_message(&c.messages))
        {
            self.maybe_auto_title(
                chat_id,
                crate::shared::config::AutoTitleMode::AfterUserMessage,
            );
        }
    }

    /// Regenerates the last assistant reply (spec §11.7): everything after the
    /// last user message (the old reply + tool messages) leaves the line as a
    /// branch, and generation starts again from the same request. The feed is
    /// rebuilt via a re-emit of `ChatActivated`. Ignored during generation.
    pub(super) fn handle_regenerate(&mut self) {
        if !self.gen_state.is_idle() || self.seat_holds_open_chat() {
            return;
        }
        // Unconditional (not a setting): the reply being spoken is about to vanish.
        self.stop_tts();
        let Some(active_id) = self.active_id else {
            return;
        };
        // Check server readiness BEFORE truncating the history: otherwise, on a
        // not-yet-ready server (model loading), the old reply would be wiped out
        // and the new one wouldn't arrive.
        let Some(backend) = self.ready_backend() else {
            return;
        };
        {
            let Some(chat) = self.chat_mut(active_id) else {
                return;
            };
            // A task notification is a user-side row (spec §9.3.2): the
            // reply it woke is redone, the notification kept.
            let Some(idx) = chat
                .messages
                .iter()
                .rposition(|m| m.role == MessageRole::User || m.is_notification())
            else {
                return; // no user message — nothing to regenerate
            };
            // The reply being replaced (with its rounds' tool messages) is
            // kept as a branch: the first variant of its place, which the
            // mark on the new reply's header returns to (spec §11.7,
            // docs/research/chat-branches.md §3.10). Nothing to park — the
            // reply never arrived — is still a regeneration.
            let now = chrono::Utc::now();
            chat.park_tail(idx + 1, ParkCause::Regenerate, now);
            chat.modified_at = now;
        }
        // The feed is rebuilt without the old reply, and a background run or
        // a follow-up planned in it ends with it (research forks F8, F5).
        self.after_line_moved(active_id, FeedLanding::Tail);
        // A reply to a notice is redone as the turn it was: nobody typed it, so it
        // may again choose silence (spec §9.3.6) or be re-asked when empty.
        let woken = self
            .chats
            .iter()
            .find(|c| c.id == active_id)
            .and_then(|c| c.messages.last())
            .is_some_and(Message::is_notification);
        if woken {
            self.start_woken_generation(active_id, backend);
        } else {
            self.start_generation(active_id, backend, None);
        }
    }

    /// Resumes the last interrupted assistant reply in place (`/continue`,
    /// spec §6.4): the history goes out with the partial as its trailing
    /// assistant message and the engine continues it (assistant prefill),
    /// everything that arrives appending into the same `Message`. A turn
    /// interrupted **between** tool rounds — the chat ends with tool results —
    /// resumes the agentic loop instead, with nothing to prefill. Every
    /// refusal answers with the route that works (docs/lessons.md §4); the
    /// cheap state gates (`generating`, no chat, a read-only transcript) were
    /// already answered by the typed route on the screen.
    /// Whether `/continue` resumes a partial reply on the engine as configured —
    /// the one answer the command's gate, a turn's `Finished.continuable` and its
    /// interruption notes all read (spec §6.4). The catalogue's answer is what
    /// tells an `external` gateway from a llama.cpp
    /// (docs/history/gateway-images-and-continue.md, fork H2).
    pub(super) fn continuation_supported(&self) -> bool {
        self.config.engine.supports_continuation(
            self.effective_model_name().as_deref(),
            self.endpoint_catalogued(),
        )
    }

    pub(super) fn handle_continue(&mut self) {
        if !self.gen_state.is_idle() || self.seat_holds_open_chat() {
            return;
        }
        let Some(active_id) = self.active_id else {
            return;
        };
        if self.parent_of(active_id).is_some() {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale().t("ui.err.read_only_chat").into(),
            ));
            return;
        }
        // The capability gate first — its answer does not depend on the server
        // being up, and a cloud user should hear "cannot" rather than wait out
        // a readiness check to hear it (single source of truth: research §2).
        if !self.continuation_supported() {
            // A gateway gets its own note: the generic one says external engines
            // continue, which is exactly what is not true here. `external` is one
            // once its catalogue has answered; the gateway's own mode is one by
            // name, before it has.
            let engine = &self.config.engine;
            let gateway = match engine.mode {
                ServerMode::OpenRouter => true,
                ServerMode::External => self.endpoint_catalogued(),
                _ => false,
            };
            // DeepSeek's API by its URL: neither a gateway nor an engine the
            // generic note's "external engines continue" is true of
            // (docs/history/deepseek-mode.md, fork F2).
            let deepseek = engine.mode == ServerMode::External
                && crate::shared::config::is_deepseek_host(engine.external.url.as_deref());
            let key = if deepseek {
                "ui.cmd.continue_unsupported_deepseek"
            } else if gateway {
                "ui.cmd.continue_unsupported_gateway"
            } else {
                "ui.cmd.continue_unsupported"
            };
            let _ = self
                .evt_tx
                .send(AppEvent::Error(self.ui_locale().t(key).into()));
            return;
        }
        let seed = {
            let Some(chat) = self.chats.iter().find(|c| c.id == active_id) else {
                return;
            };
            match chat.messages.last() {
                // Interrupted between rounds: the loop resumes on the recorded
                // tool results — the ordinary agentic request shape.
                Some(m) if m.role == MessageRole::Tool => None,
                Some(m) if m.role == MessageRole::Assistant => {
                    if m.text.is_empty() {
                        // Cut inside the reasoning, before any visible text —
                        // no provider can resume a thought over a chat API (F4).
                        let _ = self.evt_tx.send(AppEvent::Error(
                            self.ui_locale().t("ui.cmd.continue_thoughts").into(),
                        ));
                        return;
                    }
                    let finish = m.metadata.as_ref().and_then(|md| md.finish);
                    if finish == Some(crate::entities::message::MessageFinish::Stop) {
                        let _ = self.evt_tx.send(AppEvent::Error(
                            self.ui_locale().t("ui.cmd.continue_complete").into(),
                        ));
                        return;
                    }
                    // `Cancelled`/`Error`/`Length`, and `None` for messages
                    // stored before the bookkeeping existed (fork F1).
                    Some(ContinuationSeed {
                        message_id: m.id,
                        text: std::sync::Arc::from(m.text.as_str()),
                    })
                }
                _ => {
                    let _ = self.evt_tx.send(AppEvent::Error(
                        self.ui_locale().t("ui.cmd.continue_nothing").into(),
                    ));
                    return;
                }
            }
        };
        // A text tail rides a prefill, and DeepSeek's prefix completion takes
        // none over a history with a tool call in it (spec §6.4).
        if seed.is_some()
            && self.config.engine.mode.continues_without_tools_only()
            && self.history_carries_tools(active_id)
        {
            let _ = self.evt_tx.send(AppEvent::Error(
                self.ui_locale()
                    .t("ui.cmd.continue_unsupported_deepseek_tools")
                    .into(),
            ));
            return;
        }
        let Some(backend) = self.ready_backend() else {
            return;
        };
        // A tool-result tail resumes as an ordinary next round (`seed` is
        // `None`); a text tail rides the prefill.
        self.start_generation(active_id, backend, seed);
    }

    /// Whether the chat's history, as a request carries it — what a compaction
    /// summary stands in for is not sent — holds a tool call: an assistant
    /// message with calls, or a tool result. What DeepSeek's prefix completion
    /// refuses ([`ServerMode::continues_without_tools_only`]).
    pub(super) fn history_carries_tools(&self, chat_id: Uuid) -> bool {
        let Some(chat) = self.chats.iter().find(|c| c.id == chat_id) else {
            return false;
        };
        let sent_from = chat
            .compaction_view(self.config.compaction.enabled)
            .map_or(0, |(_, upto)| upto);
        carries_tool_calls(chat.messages.get(sent_from..).unwrap_or_default())
    }

    /// Takes the last exchange back: the assistant's reply together with the
    /// user message that triggered it leave the line as a branch (spec §11.7).
    /// The user's text is returned to the input box (`RestoreInput`) so it can
    /// be edited and resent. Ignored during generation.
    pub(super) fn handle_delete_last(&mut self) {
        if !self.gen_state.is_idle() || self.seat_holds_open_chat() {
            return;
        }
        // Unconditional (not a setting): the exchange being spoken is about to vanish.
        self.stop_tts();
        let Some(active_id) = self.active_id else {
            return;
        };
        let user_text;
        {
            let Some(chat) = self.chat_mut(active_id) else {
                return;
            };
            // A task notification is a user-side row (spec §9.3.2): the
            // exchange it woke goes with it, and nothing returns to the box.
            let Some(idx) = chat
                .messages
                .iter()
                .rposition(|m| m.role == MessageRole::User || m.is_notification())
            else {
                return; // no user message — nothing to delete
            };
            user_text = if chat.messages[idx].is_notification() {
                String::new()
            } else {
                chat.messages[idx].text.clone()
            };
            // The exchange is kept as a branch — `/fork N` at the person's
            // last message, under its own cause (spec §11.7, research §3.10).
            // What the input box holds stays in the box: the text handed back
            // below is put in front of it.
            let now = chrono::Utc::now();
            chat.park_tail(idx, ParkCause::Takeback, now);
            chat.modified_at = now;
        }
        self.after_line_moved(active_id, FeedLanding::Tail);
        let _ = self.evt_tx.send(AppEvent::RestoreInput(user_text));
    }

    /// Returns the engine if the chat server is ready; otherwise emits a clear
    /// error into the chat feed (`AppEvent::Error`) and returns `None`. Gates both
    /// send and regenerate — so the request doesn't go to a still-loading server
    /// (otherwise 503 → "engine returned an error status"). For chat-list
    /// operations (auto-title) the error must go into the overlay — there
    /// [`EngineManager::backend_if_ready`](super::engines::EngineManager) is used directly.
    pub(super) fn ready_backend(&self) -> Option<Arc<dyn EngineBackend>> {
        match self.engines.backend_if_ready(self.ui_locale()) {
            Ok(backend) => Some(backend),
            Err(msg) => {
                let _ = self.evt_tx.send(AppEvent::Error(msg));
                None
            }
        }
    }

    /// Starts generation from the chat's current state (the history is already
    /// prepared: either the user's message was appended, or the old reply was
    /// truncated). The shared part for sending a new message, regenerating,
    /// and `/continue` — which passes the `continuation` seed so the turn
    /// prefills the trailing partial and appends into it (spec §6.4).
    pub(super) fn start_generation(
        &mut self,
        active_id: Uuid,
        backend: Arc<dyn EngineBackend>,
        continuation: Option<ContinuationSeed>,
    ) {
        self.start_generation_woken(
            active_id,
            backend,
            continuation,
            false,
            Surface::Terminal,
            None,
        );
    }

    /// The turn the app starts on a background run's task notification
    /// (spec §9.3.2): nobody typed anything, so an empty first generation is
    /// worth one muted re-ask rather than an empty bubble (fork F11).
    pub(super) fn start_woken_generation(
        &mut self,
        active_id: Uuid,
        backend: Arc<dyn EngineBackend>,
    ) {
        self.start_generation_woken(active_id, backend, None, true, Surface::Terminal, None);
    }

    /// A messenger's turn on `chat_id`, in a seat of its own beside the
    /// terminal's (ADR 0013, D1): the generation id and the token that stops
    /// it, for the seat the bridge keeps; `None` when the chat is gone.
    pub(super) fn start_seat_generation(
        &mut self,
        chat_id: Uuid,
        backend: Arc<dyn EngineBackend>,
        woken: bool,
    ) -> Option<(Uuid, CancellationToken)> {
        self.start_generation_woken(chat_id, backend, None, woken, Surface::Bridge, None)
    }

    /// The turn a parked message was reserved for (docs/research/pasted-image-names.md
    /// F4, [`super::pasted_names`]): built now that its images' names are in, under the
    /// id and the token it began with — `GenerationStarted` already went out, and the
    /// state machine is already busy with it. `None` when the chat is gone.
    pub(super) fn start_reserved_generation(
        &mut self,
        chat_id: Uuid,
        backend: Arc<dyn EngineBackend>,
        reserved: (Uuid, CancellationToken),
    ) -> Option<(Uuid, CancellationToken)> {
        self.start_generation_woken(
            chat_id,
            backend,
            None,
            false,
            Surface::Terminal,
            Some(reserved),
        )
    }

    /// [`Self::start_generation`] with the flags its entry points differ by:
    /// whether the app woke the turn itself, which surface it answers, and — for a
    /// parked turn — the id and token it was reserved with.
    fn start_generation_woken(
        &mut self,
        active_id: Uuid,
        backend: Arc<dyn EngineBackend>,
        continuation: Option<ContinuationSeed>,
        woken: bool,
        surface: Surface,
        reserved: Option<(Uuid, CancellationToken)>,
    ) -> Option<(Uuid, CancellationToken)> {
        // Speech stops per the setting (off by default: listening to the reply
        // while the next one is being written is legitimate). See spec §11.9.
        // A messenger's turn is not the terminal's, so what plays there stays.
        if surface == Surface::Terminal && self.config.tts.stop_on_generation_start {
            self.stop_tts();
        }
        // A snapshot at the start of the turn: sampling, available tools, context.
        let sampling = self.effective_sampling(active_id);
        let chat_ref = self.chats.iter().find(|c| c.id == active_id)?;
        let profile_id = chat_ref.profile_id;
        let profile_lang = self
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .map(|p| p.language)
            .unwrap_or_default();
        let enabled = self
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .map(|p| p.enabled_tools.clone())
            .unwrap_or_default();
        // The profile's companion features (spec §6.2, §6.6), each off by default:
        // time rows date every user message by the machine's clock; the earlier
        // conversations and the notes are blocks of the system prompt.
        let companion = self
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .map(|p| p.companion)
            .unwrap_or_default();
        let time_rows = companion.time_rows;
        // What `{{char}}`/`{{user}}` in the persona stand for (spec §10).
        let (char_name, user_name) = self.persona_names(profile_id);
        let persona = crate::features::persona_macros::Persona {
            names: crate::features::persona_macros::Names {
                char: &char_name,
                user: &user_name,
            },
            seed: crate::features::persona_macros::seed_of(active_id),
        };
        // Where this chat's verbatim history starts, if compression folded
        // anything away. It decides three things at once, which is the point:
        // what the request carries, whether the summary block is in the prompt,
        // and whether the read-back tools are offered (spec §6.7, S12).
        let history_upto = chat_ref
            .compaction_view(self.config.compaction.enabled)
            .map(|(_, upto)| upto);
        // The chat's attached code project (spec §9.12). Like the folded range
        // above, it decides two things at once — whether the `code_*` tools are
        // offered and whether the prompt carries the workspace block — so the
        // block can never name a tool the turn does not have.
        let workspace = chat_ref.workspace.clone();
        // Where the editing tools record what a file looked like before they
        // changed it. Derived here, with the workspace, so the two cannot
        // disagree about which chat is being edited.
        let workspace_journal = workspace.as_ref().map(|_| {
            self.storage
                .json()
                .workspace_dir()
                .join(active_id.to_string())
        });
        // Where `python_exec` keeps what the code saved (docs/history/sandbox-file-exchange.md
        // §11 S5): every chat has one, created with its first file.
        let files_dir = self.stored_files_dir(active_id);
        // The effective set = profile ∩ global switches (spec §9.4).
        let mut allowed = effective_tool_ids(
            &enabled,
            &crate::features::tools::ToolGates {
                web: self.config.tools.web_enabled,
                python: self.config.tools.python_enabled,
                fs: self.config.tools.fs_enabled,
                mcp: self.config.mcp.enabled,
                background: self.config.tools.subagent_background,
                followups: companion.followups,
                // Nobody is waiting for a woken turn — a follow-up, a background
                // run's notice — so it draws nothing, whatever the switch says
                // (docs/history/image-generation.md §6.6, F7). A messenger's turn
                // is someone's, and draws.
                image_gen: self.config.image_gen.enabled && !woken,
                story: self.config.tools.story,
                history: history_upto.is_some(),
                workspace: workspace.is_some(),
                // Which slots carry a line, so a `code_test` with nothing to
                // run is never advertised (spec §9.12).
                workspace_commands: workspace
                    .as_ref()
                    .map(crate::features::tools::code::WorkspaceCommands::of)
                    .unwrap_or_default(),
                sampling_provider: self.config.engine.mode.cloud_provider(),
                sampling_endpoint: self.endpoint_sampling_fields(),
            },
        );
        // A messenger's turn has none of the four dangerous families, whatever
        // `confirm_dangerous` says (ADR 0013, D3): nobody at the terminal can
        // answer a popup, and they are what a stolen account would want. Taken
        // out before anything below reads the set — the schemas, the blocks
        // that name tools, a sub-agent's inheritance.
        if surface == Surface::Bridge {
            allowed.retain(|id| !self.registry.get(id).is_some_and(|tool| tool.danger()));
        }
        // Does this turn actually offer the read-back tools? A folded range
        // normally implies them, but a profile can have them switched off — and
        // then the summary block must not name them (spec §6.7).
        let history_tools = allowed.iter().any(|t| {
            t == crate::features::tools::history::HISTORY_READ_ID
                || t == crate::features::tools::history::HISTORY_SEARCH_ID
        });
        // Can this turn hand the chat's files to the code? Since stage 5's parity, that is
        // the tool being offered at all — both modes run in a job directory
        // (docs/history/sandbox-file-exchange.md §12 T4/T5, §14 V1). One value, read twice: the
        // images snapshot below is built only for such a turn, and so is the block that
        // tells the model what it may name — in that mode's own folder form (§14 V2).
        let stages_files = allowed
            .iter()
            .any(|t| t == crate::features::tools::PYTHON_EXEC_ID);
        let python_dirs = self.config.tools.python_mode.dirs();
        // `image_generate` changes a picture the chat already has, named as the chat
        // names it: the conversation's images are its inputs too (spec §9.15).
        let draws = allowed
            .iter()
            .any(|t| t == crate::features::tools::image_gen::IMAGE_GENERATE_ID);
        let profile_loc = crate::shared::i18n::locale(profile_lang);
        let schemas = self.registry.schemas_for(&allowed, profile_loc);
        // Copied out before the `chat_mut` borrow below (config can't be read
        // while `Chat` is mutably borrowed). `AttachmentSettings` is `Copy`.
        let attach_cfg = self.config.attachments;
        let compact_cfg = self.config.compaction.clone();
        // Which attached files have a semantic index — the pinned block only
        // offers `attachment_search` for those (spec §9.7), and for one whose
        // index is still being built, which a search waits for (G5 of
        // docs/research/attachment-birth-turn.md). One indexed lookup, and only
        // when the chat has attachments at all.
        let indexed: Vec<Uuid> = if chat_ref.attachments.is_empty() {
            Vec::new()
        } else {
            searchable_ids(
                &self.storage,
                &self.index_board,
                active_id,
                &chat_ref.attachments,
            )
        };
        // The other chats of this profile, for `chat_search`/`chat_read`
        // (spec §9.11) — built only when the turn actually offers the pair,
        // like the history render below. The snapshot is those tools' whole
        // world, so the scope (this profile, not this chat, nothing hidden) is
        // decided in one place: `snapshot_other_chats`.
        let chat_tools_on = allowed.iter().any(|t| {
            t == crate::features::tools::chats::CHAT_SEARCH_ID
                || t == crate::features::tools::chats::CHAT_READ_ID
        });
        let other_chats: Vec<crate::features::tools::chats::ChatRef> = if chat_tools_on {
            crate::features::tools::chats::snapshot_other_chats(&self.chats, profile_id, active_id)
        } else {
            Vec::new()
        };
        // Does this turn offer the reader of parked branches, or their search
        // (spec §9.17)? Only then is the chat's shelf of them rendered below;
        // and only with the reader does a read of a line say that branches
        // stand beside it.
        let branch_reader = allowed
            .iter()
            .any(|t| t == crate::features::tools::branches::BRANCH_READ_ID);
        let branch_search = allowed
            .iter()
            .any(|t| t == crate::features::tools::branches::BRANCH_SEARCH_ID);
        // The questions the chat's stories wait on, with the person's rows since
        // each was put to them (docs/history/fabula.md §4, PR 9): what `story_continue`
        // reads as an answer, and what the request's reminder line names. Read
        // only when the turn offers the tool.
        let story_pending = if allowed
            .iter()
            .any(|t| t == crate::features::tools::story::STORY_CONTINUE_ID)
        {
            super::story_runs::pending_answers(&self.storage, &self.story_board, chat_ref)
        } else {
            Vec::new()
        };
        // What the companion knew when the conversation in front of the model
        // began (docs/research/companion-platform.md C2): one cut for both of its
        // blocks, so each is the same text from turn to turn and the prompt's
        // prefix holds (spec §6.6). The earlier conversations are rendered here,
        // over the chats in memory; the notes need the embedder and are picked in
        // the generation task. Addresses only when the turn can read them.
        let memory_cut =
            crate::features::companion_memory::memory_cut(chat_ref, self.config.compaction.enabled);
        let earlier_block = if companion.earlier_chats {
            let list =
                crate::features::companion_memory::earlier_chats(&self.chats, chat_ref, memory_cut);
            crate::features::companion_memory::render_earlier(
                &list,
                chrono::Utc::now(),
                allowed
                    .iter()
                    .any(|t| t == crate::features::tools::chats::CHAT_READ_ID),
                profile_loc,
            )
        } else {
            None
        };
        let notes_recall = allowed
            .iter()
            .any(|t| t == crate::features::tools::notes::NOTE_RECALL_ID);

        // The profile's "self-model" at the start of the turn. Injection into the
        // system prompt happens only if the profile enabled get_self_model (opt-in);
        // the injection itself (observations by relevance to the chat's opening +
        // recency) happens in the generation task (needs async embedding). See
        // docs/history/narrative-as-notes.md (Tier 2), docs/research/prompt-caching.md
        // F1 (e1).
        let self_model_params =
            crate::entities::self_model::SelfModelParams::from_settings(&self.config.self_model);
        let inject_enabled = enabled
            .iter()
            .any(|t| t == crate::features::tools::self_model::GET_SELF_MODEL_ID);
        // A one-time idempotent migration of the old "self-model" narrative into
        // self-notes (@self). Best-effort. See docs/history/narrative-as-notes.md, step 6.
        if inject_enabled {
            crate::features::tools::notes::migrate_self_narrative(&self.storage, profile_id);
        }
        let self_model = self.storage.db().self_model_get(profile_id).ok().flatten();

        // The turn's cancellation token is created before the tool context: its
        // clone goes into `ToolContext.cancel` (long-running tools — MCP/network —
        // are interrupted via Esc).
        let cancel = reserved
            .as_ref()
            .map_or_else(CancellationToken::new, |(_, c)| c.clone());

        // Resolved once and used three times: `ToolContext.model_name` (what
        // `get_llm_name` answers, spec §9.14), the `GenerationStarted` event
        // below (the live bubble's header) and `GenSpawn.model_name` (the
        // finished message's metadata). One read, so no pair of them can
        // disagree. In `external` mode with no model named in settings this is
        // what the engine said it is running (see `model_name::ModelDiscovery`)
        // — the message records the model that actually answered, not a blank.
        let model_name = self.effective_model_name();
        let engine_mode = self.config.engine.mode;

        // Build the request/context + take the chat's opening (the query for the
        // relevance-based injection of observations in the task).
        // The turn's session budget (spec §11.6): every stream of the turn —
        // the loops' own and a tool's summary request (`ToolContext::sessions`)
        // — takes a permit of this one budget, and under a shared KV pool
        // (`session_pool`, admission-by-budget §4.4) a reservation of it, so
        // it is made before the context and shared with the task.
        // App-wide since background runs (docs/research/background-subagents.md
        // §4.7): the same `Arc` a run out in the background holds, so the
        // run and this turn take turns under one permit count and one pool.
        let sessions = self.session_budget();
        let mut request;
        let ctx;
        let observations_by;
        // Which `tool-image-N` names the chat has already spent. Collected whatever the
        // turn stages, unlike the images themselves: a name is a few bytes, and a turn
        // that cannot stage a file can still produce an image the next turn will name
        // against.
        let image_names;
        {
            let chat = self.chat_mut(active_id)?;
            // What the code may be handed this turn (docs/history/sandbox-file-exchange.md §12
            // T2/T4): the images the conversation carries, and the chat's files as the one
            // numbered list the block shows, the tool resolves and the popup reports.
            // Empty — and not even collected — for a turn that cannot stage anything.
            let images: Vec<crate::entities::message_image::MessageImage> = if stages_files || draws
            {
                chat.messages
                    .iter()
                    .flat_map(|m| m.images.iter().cloned())
                    .collect()
            } else {
                Vec::new()
            };
            image_names = ToolImageNames::seeded(
                chat.messages
                    .iter()
                    .flat_map(|m| m.images.iter())
                    .map(|i| i.name.as_str()),
            );
            let inputs = if stages_files {
                crate::features::chat_inputs::items(
                    &chat.attachments,
                    &chat.files,
                    &images.iter().collect::<Vec<_>>(),
                    &files_dir,
                )
            } else {
                Vec::new()
            };
            request = build_request(
                chat,
                sampling.clone(),
                schemas,
                &PromptContext {
                    attachments: &attach_cfg,
                    compaction: &compact_cfg,
                    indexed: &indexed,
                    files: &inputs,
                    python_dirs,
                    history_tools,
                    // A project can be attached while the profile has some or
                    // all of the tools switched off; the block describes what
                    // this turn actually has, and nothing else.
                    offered_tools: &allowed,
                    time_rows: time_rows.then_some(
                        &crate::features::time_row::local as crate::features::time_row::Clock<'_>,
                    ),
                    earlier_chats: earlier_block.as_deref(),
                    names: Some(persona),
                    loc: profile_loc,
                },
            );
            // A story's question rides at the request's tail while it waits.
            super::story_runs::remind(&mut request, profile_loc, &story_pending);
            observations_by = observation_query(chat, compact_cfg.enabled);
            // `turn` is built by the last access to `chat`; after this the `chat`
            // borrow ends and `self` (deps/config) can be read for `new`.
            let turn = TurnInfo {
                profile_id,
                chat_id: active_id,
                // The persona as the model read it, macros substituted.
                system_message: crate::features::persona_macros::persona(
                    &chat.system_message,
                    persona,
                )
                .into_owned(),
                effective_sampling: sampling,
                user_times: user_message_times(chat),
                // The turn's attachment snapshot — what `attachment_read` sees
                // (spec §9.7). `Arc` — the context is cloned per call and the
                // texts can be large.
                attachments: std::sync::Arc::from(chat.attachments.clone()),
                // The very list the pinned block was just rendered from, handed to the
                // tools so `files` resolves against what the model was told rather than
                // against a list re-derived a round later (fork F12, §12 T2).
                inputs: std::sync::Arc::from(inputs),
                // The folded-away range, rendered for `history_read`/
                // `history_search` (spec §6.7). Rendered only when the tools are
                // actually in this turn's set: with none of them offered, the
                // work would be pure cost — and a chat with no compaction skips
                // it entirely, which is every chat until the first roll.
                history: history_upto
                    .filter(|_| history_tools)
                    .and_then(|upto| {
                        crate::features::compaction::HistoryView::render(
                            &chat.messages[..upto],
                            profile_loc,
                        )
                    })
                    .map(std::sync::Arc::new),
                other_chats: std::sync::Arc::from(other_chats),
                // The chat's parked tails, rendered for `branch_read` and
                // `branch_search` — by the rule of the folded range above:
                // only when the turn offers one of them, and nothing at all in
                // a chat with no branch.
                branches: (branch_reader || branch_search)
                    .then(|| crate::features::tools::branches::BranchShelf::of(chat, profile_loc))
                    .flatten()
                    .map(std::sync::Arc::new),
                branch_reader,
                branch_search,
                workspace: workspace.clone(),
                workspace_journal,
                files_dir: Some(files_dir),
                // The chat's stored files, which a call versions its names against
                // (docs/history/sandbox-file-exchange.md §11 S5).
                files: std::sync::Arc::from(chat.files.clone()),
                // The images the conversation carries, which a call can stage into
                // `/w/in` (§12 T4). Cloned only for a turn that can actually use them —
                // otherwise a chat's pixels would be copied into every context that has
                // no way to reach them.
                images: std::sync::Arc::from(images),
                stages_files,
                lang: profile_lang,
                cancel: cancel.clone(),
                model_name: model_name.clone(),
                engine_mode,
                sessions: Some(sessions.clone()),
                silent_lane: false,
            };
            let mut turn_ctx = ToolContext::new(
                self.tool_deps(backend.clone()),
                ToolParams::from_config(&self.config),
                turn,
            );
            turn_ctx.story_pending = std::sync::Arc::from(story_pending);
            ctx = turn_ctx;
        }

        // The history already ends with the partial being continued —
        // `build_request` sent it as the trailing assistant message; the flag
        // is what makes the wire ask the server to continue it in place.
        request.continue_final = continuation.is_some();

        let id = reserved.as_ref().map_or_else(Uuid::new_v4, |(id, _)| *id);
        let started = AppEvent::GenerationStarted {
            generation_id: id,
            model: model_name.clone(),
            continuation: continuation.is_some(),
            woken,
        };
        // The confirmation channel for this turn (fork F8). The sender is kept
        // next to the turn id so a reply arriving for an older turn — the user
        // pressed a key just as the turn was cancelled and a new one began — is
        // dropped instead of unblocking the wrong call.
        let (confirm_tx, confirm_rx) = tokio::sync::mpsc::unbounded_channel();
        let evt_tx = match surface {
            Surface::Terminal => {
                self.begin_turn(started, id, &cancel, reserved.is_some());
                self.inflight = Some(super::InflightTurn {
                    generation: id,
                    chat: active_id,
                    rounds: Vec::new(),
                    partial: Default::default(),
                    children: Vec::new(),
                    continuation: continuation.is_some(),
                });
                self.confirm = Some((id, confirm_tx));
                self.evt_tx.clone()
            }
            // A seat's events reach the orchestrator, tagged with the turn, and
            // the screen only while its chat is open (`handle_seat_event`). No
            // tool of its set asks, so no answer is ever routed in.
            Surface::Bridge => {
                drop(confirm_tx);
                if self.active_id == Some(active_id) {
                    let _ = self.evt_tx.send(started);
                }
                let (seat_tx, mut seat_rx) = tokio::sync::mpsc::unbounded_channel();
                let forward = self.seat_evt_tx.clone();
                tokio::spawn(async move {
                    while let Some(event) = seat_rx.recv().await {
                        if forward.send((id, event)).is_err() {
                            return;
                        }
                    }
                });
                seat_tx
            }
        };
        spawn_generation(GenSpawn {
            backend,
            registry: self.registry.clone(),
            ctx,
            request,
            image_names,
            cancel: cancel.clone(),
            confirm_dangerous: surface == Surface::Terminal && self.config.tools.confirm_dangerous,
            image_cfg: self.config.images,
            confirm_rx,
            id,
            chat_id: active_id,
            max_rounds: self.config.max_tool_rounds,
            workspace_max_rounds: self.config.workspace.max_rounds,
            subagent: SubagentLimits::from_config(&self.config.tools),
            sessions,
            concurrent_calls: self.config.engine.active_concurrent_calls(),
            compaction_summary: self
                .chats
                .iter()
                .find(|c| c.id == active_id)
                .and_then(|c| c.compaction_view(self.config.compaction.enabled))
                .map(|(s, _)| s.to_string()),
            allowed,
            self_model,
            self_model_params,
            inject_enabled,
            maintenance_protocol: self.config.self_model.maintenance_protocol,
            observations_by,
            prompt_notes: companion.notes_in_prompt.then_some(PromptNotes {
                cut: memory_cut,
                recall: notes_recall,
            }),
            engine_mode,
            continuation_supported: self.continuation_supported(),
            history_carries_tools: self.history_carries_tools(active_id),
            endpoint_sampling_fields: self.endpoint_sampling_fields(),
            model_name,
            anchor: self.context.anchor_for(active_id),
            ui_loc: self.ui_locale(),
            compaction_enabled: self.config.compaction.enabled,
            continuation,
            woken,
            seat: surface == Surface::Bridge,
            evt_tx,
            done_tx: self.done_tx.clone(),
            background: self.background_slots.clone(),
        });
        Some((id, cancel))
    }

    /// Did this turn deliver the conversation's **first** substantive reply?
    ///
    /// Asked **before** the turn's result is applied: afterwards the reply is
    /// part of the history and the question can no longer be asked.
    /// Regenerating the first reply re-fires by construction — the truncation
    /// removed the only reply, so the next one is again the first
    /// (spec §11.2, D2).
    fn is_first_reply(&self, res: &GenResult) -> bool {
        let substantive = res
            .messages
            .iter()
            .any(|m| m.role == MessageRole::Assistant && !m.text.trim().is_empty());
        substantive
            && self
                .chats
                .iter()
                .find(|c| c.id == res.chat_id)
                .is_some_and(|c| {
                    c.messages.iter().any(|m| m.role == MessageRole::User)
                        && !crate::features::rename_chat::has_assistant_reply(&c.messages)
                })
    }

    /// The slow-prefill note (docs/research/slow-prefill-detection.md §3.3):
    /// from the turn's largest prefill sample as the engine measured it, the
    /// seconds a stream cancelled during its prompt would hold its slot at
    /// the batch this server runs — the managed launch line's, or llama.cpp's
    /// default for an external server — and, when that is worth saying, one
    /// feed note per server session naming the figures and the one change:
    /// the *Batch (-b)* field for a managed server, the launch line for an
    /// external one. A cloud, a server without timings, an external server
    /// that is not a llama-server, a batch at the knee or a prompt too short
    /// to measure say nothing.
    pub(super) fn note_slow_prefill(
        &mut self,
        prefill: Option<crate::shared::api::contract::Prefill>,
    ) {
        use crate::shared::api::managed::{LLAMA_DEFAULT_BATCH, launched_batch, prefill_hold};
        use crate::shared::config::ServerMode;
        let Some(prefill) = prefill else { return };
        let managed = &self.config.engine.managed;
        let (batch, key) = match self.config.engine.mode {
            ServerMode::Managed => (
                launched_batch(managed.batch_size, managed.gpu_layers),
                "ui.notice.slow_prefill_managed",
            ),
            // The note names llama-server's launch flags, so an external server
            // is told only once it has answered llama.cpp's own `/props` — the
            // slot count is that answer. Ollama runs llama.cpp inside and sends
            // its `timings`, but answers `/props` with a 404, takes no `-b`, and
            // times its first request with the model's load in it: measured on
            // 0.35.1, 19 tokens in 30.8 s, and a first turn told it ran at 124
            // tokens/s on a 4090 (docs/research/slow-prefill-detection.md §2.1).
            // Asked before the claim, so a llama-server whose answer is still on
            // its way is told at the next turn instead.
            ServerMode::External if self.slots.known().is_some() => {
                (LLAMA_DEFAULT_BATCH, "ui.notice.slow_prefill_external")
            }
            _ => return,
        };
        let Some(hold) = prefill_hold(batch, prefill) else {
            return;
        };
        let tps = prefill.tokens_per_second().unwrap_or_default().round() as u32;
        tracing::info!(
            tokens = prefill.tokens,
            ms = prefill.ms,
            tps,
            batch,
            hold,
            "slow prefill: a cancelled stream would hold its slot for a batch"
        );
        if !self.engines.claim_prefill_note() {
            return;
        }
        let loc = self.ui_locale();
        let _ = self.evt_tx.send(AppEvent::Notice(loc.tf(
            key,
            &[
                ("tps", &tps.to_string()),
                ("hold", &hold.to_string()),
                ("batch", &batch.to_string()),
            ],
        )));
    }

    pub(super) fn handle_done(&mut self, mut res: GenResult) {
        // A messenger's turn lands from its seat (ADR 0013, D1); everything
        // below but the generation gate, the speech and the terminal's
        // notification is the same landing.
        let Some(seat) = self.claim_landing(&mut res) else {
            return;
        };
        self.note_withheld_images(res.chat_id, res.images_withheld);
        // A woken turn that chose silence leaves no trace (spec §9.3.6); the feed,
        // which streamed the marker, is rebuilt without it below.
        let silent = res.woken && self.drop_silent_reply(res.chat_id, &mut res.messages);
        // What a woken turn wrote, for a notification once it has landed
        // (spec §11.12) — read before the rows move into the chat.
        let woken_reply = (res.woken && seat.is_none())
            .then(|| super::notify::woken_reply_text(&res.messages))
            .flatten();
        // What a messenger's turn answers, read before the rows move too.
        let seat = seat.map(|s| {
            let reply =
                super::bridge::SeatReply::of(&res.messages, &res.effects, silent, res.woken);
            (s, reply)
        });
        // A messenger's turn is not spoken at the terminal: its person is not
        // there.
        let to_speak = spoken_reply(&res, silent || seat.is_some());
        if silent {
            self.mark_dirty(res.chat_id);
            if self.active_id == Some(res.chat_id) {
                self.refresh(res.chat_id);
            }
        }
        if res.messages.is_empty() && res.effects.is_empty() && res.deleted.is_empty() {
            // The line is where the turn found it. After a regeneration that
            // is a line ending on the question, with the replaced reply parked
            // behind it — said again, now that no reply is on its way to carry
            // the mark (research §3.10).
            self.refresh_branches(res.chat_id);
            // A turn that landed nothing still ends the wait of a result
            // that arrived meanwhile (docs/research/background-subagents.md §4.4).
            self.land_pending_runs(res.chat_id);
            self.land_seat_reply(seat, res.chat_id);
            self.after_turn_followups(res.woken, res.chat_id);
            self.bridge_after_landing(res.chat_id);
            return;
        }
        // Did the model edit the "self-model" via its own tools this turn? If so —
        // signal `SelfModelChanged` (an open `F3` screen will re-fetch the snapshot).
        let self_model_touched = res.messages.iter().any(|m| {
            m.tool_calls
                .iter()
                .any(|tc| crate::features::tools::self_model::is_self_model_tool(&tc.name))
        });
        // Read before the apply below — afterwards the reply is part of the
        // history and the question can no longer be asked.
        let first_reply = self.is_first_reply(&res);
        // The exchange's language model, for the profile's history (spec
        // §9.14). Also read before the apply: the messages move into the chat
        // below, and a `/continue` tail is folded away by `land_continuation`.
        // Every round of one turn carries the same frozen name (the single
        // `effective_model_name` read), so the newest metadata suffices; a
        // turn whose engine did not say a name records nothing (`model: None`).
        let turn_llm: Option<(String, crate::shared::config::ServerMode)> = res
            .messages
            .iter()
            .rev()
            .filter(|m| m.role == MessageRole::Assistant)
            .find_map(|m| {
                let md = m.metadata.as_ref()?;
                Some((md.model.clone()?, md.mode))
            });
        // Sub-agent runs that landed with this turn and have a reply to name
        // themselves by — titled below, once they are part of the chat
        // (docs/research/subagent-chats.md §3.10).
        let landed_runs: Vec<Uuid> = res
            .messages
            .iter()
            .flat_map(|m| m.tool_calls.iter())
            .filter_map(|r| r.subagent.as_deref())
            .filter(|run| run.final_reply().is_some())
            .map(|run| run.id)
            .collect();
        // Attachments a tool produced this turn (spec §9.9) and the files it stored
        // (docs/history/sandbox-file-exchange.md §11 S7) — applied below, outside the `chat`
        // borrow.
        let mut landed = Landed::default();
        let mut turn_rows: Vec<Message> = Vec::new();
        if let Some(chat) = self.chat_mut(res.chat_id) {
            // Discarded by the "rewrite" tool — into the deleted archive (manual
            // recovery by editing JSON), like Ctrl+E/Ctrl+R. See spec §9.3, §11.7.
            if !res.deleted.is_empty() {
                let deleted = std::mem::take(&mut res.deleted);
                chat.record_deleted(deleted, String::new(), DeletedCause::Rewrite);
            }
            land_continuation(chat, &mut res);
            // Where the turn's rows begin in the chat: the message a
            // `/continue` resumed, which its first round was folded into,
            // else the first row pushed below.
            let start = res
                .continuation
                .and_then(|seed| chat.messages.iter().rposition(|m| m.id == seed))
                .unwrap_or(chat.messages.len());
            for msg in res.messages {
                chat.push_message(msg);
            }
            turn_rows = chat.messages[start..].to_vec();
            // Tool effects are applied by the orchestrator (the owner of Chat, §4.4.2).
            landed = apply_effects(chat, res.effects);
            self.mark_dirty(res.chat_id);
            self.emit_chat_list();
        }
        // The same path `/file attach` takes — one place decides what attaching
        // entails (spec §9.7). A turn cancelled after the tool ran still gets
        // here: the transcript was already paid for.
        for a in landed.attached {
            self.insert_attachment(res.chat_id, a, None);
        }
        self.list_stored_files(res.chat_id, landed.stored);
        // The feed streamed this turn without the stored messages' ids, so its
        // blocks had nothing to be folded by: the rows as they landed give them
        // their keys (docs/research/block-fold-and-partial-copy.md §3.2).
        if !turn_rows.is_empty() {
            let _ = self.evt_tx.send(AppEvent::TurnLanded {
                chat_id: res.chat_id,
                messages: turn_rows,
            });
            // What landed may be the line's continuation at a place a branch
            // is parked — a turn a notification woke has no sent message
            // before it to say so.
            self.refresh_branches(res.chat_id);
        }
        // A background run that ended while this turn ran: its notification
        // goes after the turn's rows, and the assistant may be woken on it
        // (docs/research/background-subagents.md §4.4). Before the silent
        // follow-ups, which a turn in flight makes wait their turn.
        self.land_pending_runs(res.chat_id);
        // The profile's language-model history (spec §9.14): an exchange just
        // completed, so append a record when the model differs — by name or
        // mode — from the newest one (the store decides, `llm_history_note`).
        if let Some((model, mode)) = turn_llm {
            self.record_llm_history(res.chat_id, model, mode);
        }
        if self_model_touched {
            let _ = self.evt_tx.send(AppEvent::SelfModelChanged);
        }
        // The conversation's first reply just landed — maybe give the chat its
        // name (`interface.auto_title` at `AfterAssistantReply`, spec §11.2).
        // Ahead of the four background follow-ups only because it is the one
        // the user can see happen; none of the five depend on each other.
        if first_reply {
            self.maybe_auto_title(
                res.chat_id,
                crate::shared::config::AutoTitleMode::AfterAssistantReply,
            );
        }
        // A sub-agent transcript's whole life lands at once, so both trigger
        // points are now — one request per landed run (spec §9.3.2, §11.2).
        for run in landed_runs {
            self.maybe_auto_title_run(run);
        }
        // Maybe the conversation is approaching the model's context window
        // (spec §6.7) — it reads what this turn actually cost, the freshest
        // measurement available. **Ahead** of the three loops below: the
        // silent lane runs one request at a time in the order they were
        // asked for, and the roll is the one silent task that protects the
        // *next* turn (docs/research/silent-tasks-budget.md §4.5, fork F6).
        // The slow-prefill note, from the engine's own clock over the prompt
        // (docs/research/slow-prefill-detection.md §3.3): once per server
        // session, before the roll it may be about to advise on.
        self.note_slow_prefill(res.usage.as_ref().and_then(|u| u.prefill));
        // A turn the server served may have loaded the model, and Ollama says
        // what window it loaded it with only then (docs/research/ollama-window.md).
        if res.usage.is_some() {
            self.ask_window_after_turn();
        }
        // The turn's last request, kept so the chat's next turn can tell a
        // prompt the server cut in silence (docs/research/prompt-cut-detection.md
        // §3.1).
        if let Some((epoch, anchor)) = res.anchor {
            self.context.keep_anchor(epoch, res.chat_id, anchor);
        }
        let folding = self.maybe_auto_compact(res.chat_id, res.usage);
        if let Some(cut) = res.usage.and_then(|u| u.cut) {
            self.note_prompt_cut(cut, folding);
        }
        // Then background auto-reflection (Tier 3), notes auto-consolidation
        // ("sleep", Tier 3), and/or self-model auto-consolidation ("sleep"
        // for the self-model, stage A1 — docs/history/self-model-consolidation.md).
        self.maybe_auto_reflect(res.chat_id);
        self.maybe_auto_consolidate(res.chat_id);
        self.maybe_auto_self_consolidate(res.chat_id);
        if silent && self.active_id == Some(res.chat_id) {
            self.refresh(res.chat_id);
        }
        if let Some(text) = woken_reply {
            self.notify_unasked(res.chat_id, super::notify::Unasked::Reply(&text));
        }
        if let Some(reply) = to_speak {
            self.speak_landed_reply(res.chat_id, reply);
        }
        self.land_seat_reply(seat, res.chat_id);
        self.after_turn_followups(res.woken, res.chat_id);
        // What the messenger sent while this turn ran is answered now.
        self.bridge_after_landing(res.chat_id);
    }

    /// The gate in front of a landing. A messenger's turn is found by its seat
    /// (ADR 0013, D1); the terminal's must be the turn `gen_state` holds — a
    /// stale result lands nothing (`None`). `Some(seat)` for a landing, the
    /// seat when it was a messenger's.
    fn claim_landing(&mut self, res: &mut GenResult) -> Option<Option<super::bridge::Seat>> {
        if let Some(seat) = self.take_seat(res.id) {
            return Some(Some(seat));
        }
        // Apply only the result of the current generation (protection against
        // stale ones): finish() transitions to Idle only on a matching id.
        if !self.gen_state.finish(res.id) {
            return None;
        }
        // The turn is over: drop its confirmation sender, so `confirm` really is
        // `None` between turns as its doc says. Nothing depends on this — a reply
        // arriving now is dropped by the `generation_id` guard, and the receiver
        // is gone with the task — but a field that outlives what it describes is
        // an invitation to reason wrongly about it later.
        self.confirm = None;
        self.carry_inflight_rename(res);
        Some(None)
    }

    /// A messenger's landed turn answered to the phone (ADR 0013, D5 (b)).
    /// The open feed streamed the turn, or was opened on it: it is rebuilt
    /// from what landed, which is what the terminal's turn leaves too.
    fn land_seat_reply(
        &mut self,
        seat: Option<(super::bridge::Seat, super::bridge::SeatReply)>,
        chat_id: Uuid,
    ) {
        let Some((seat, reply)) = seat else {
            return;
        };
        if self.active_id == Some(chat_id) {
            self.refresh(chat_id);
        }
        self.answer_seat(seat, reply);
    }

    /// The follow-ups' part of a turn's end (spec §9.3.6): the turn may have
    /// planned or cancelled one, and a delivery it held is due now. The open
    /// conversation is woken on a notice waiting there — unless this very turn
    /// was the wake for it and failed, which waits for the next moment instead.
    fn after_turn_followups(&mut self, woken: bool, chat_id: Uuid) {
        self.tick_followups();
        if let Some(open) = self.active_id
            && !(woken && chat_id == open)
        {
            self.maybe_wake_followup(open);
        }
    }

    /// Appends a record to the chat's profile's language-model history when
    /// the exchange's model differs from the newest record (spec §9.14; the
    /// dedup lives in [`crate::shared::storage::Db::llm_history_note`]).
    /// Best-effort, like the reflection follow-ups around its call site: a
    /// failed write is logged and never fails the turn (docs/lessons.md §8 —
    /// prefer best-effort on paths that protect data).
    fn record_llm_history(
        &self,
        chat_id: Uuid,
        model: String,
        mode: crate::shared::config::ServerMode,
    ) {
        let Some(profile_id) = self
            .chats
            .iter()
            .find(|c| c.id == chat_id)
            .map(|c| c.profile_id)
        else {
            return;
        };
        let rec = crate::entities::profile::LlmChange {
            changed_at: chrono::Utc::now(),
            model,
            mode,
        };
        if let Err(err) = self.storage.db().llm_history_note(profile_id, &rec) {
            tracing::warn!(error = %err, profile = %profile_id,
                "failed to record the language-model history");
        }
    }

    /// Retires the in-flight mirror (docs/history/subagent-live.md §3.6): every
    /// progress message preceded the turn's result on the one channel. What it
    /// still knows — a title the user gave the running transcript — is carried
    /// onto the landed run's record here, then it goes.
    fn carry_inflight_rename(&mut self, res: &mut GenResult) {
        let Some(inflight) = self.inflight.take().filter(|t| t.generation == res.id) else {
            return;
        };
        // Every running transcript the user named while it ran — there can
        // be several in one turn now (spec §9.3.2).
        for edited in inflight
            .children
            .iter()
            .map(|c| &c.run)
            .filter(|r| r.renamed_manually)
        {
            if let Some(run) = res
                .messages
                .iter_mut()
                .flat_map(|m| m.tool_calls.iter_mut())
                .filter_map(|r| r.subagent.as_deref_mut())
                .find(|r| r.id == edited.id)
            {
                run.title = edited.title.clone();
                run.renamed_manually = true;
            }
        }
    }

    /// Routes the user's answer into the turn that asked (spec §9.8, fork F8).
    ///
    /// A reply for a turn that is no longer in flight is **dropped**: the user
    /// can press a key at the exact moment a turn is cancelled and the next one
    /// starts, and unblocking the new turn's call with the old turn's answer
    /// would run a tool nobody looked at. Same guard as `AppEvent::TokenUsage`'s
    /// `generation_id`.
    pub(super) fn handle_confirm_tool(
        &mut self,
        generation_id: Uuid,
        call_id: String,
        decision: ToolDecision,
    ) {
        let Some((id, tx)) = &self.confirm else {
            return;
        };
        if *id != generation_id {
            tracing::debug!(reply_for = %generation_id, in_flight = %id,
                "dropped a tool confirmation from a finished turn");
            return;
        }
        let _ = tx.send((call_id, decision));
    }
}

/// The reply to speak if the profile speaks its replies (spec §11.9): the
/// turn's last assistant message, when it has words and was neither stopped
/// nor broken. A `/continue` is not spoken again from the start; `skip` — a
/// silence, or a messenger's turn — has nothing to say at the terminal.
fn spoken_reply(res: &GenResult, skip: bool) -> Option<Uuid> {
    if skip || res.continuation.is_some() {
        return None;
    }
    res.messages
        .iter()
        .rev()
        .find(|m| m.role == MessageRole::Assistant)
        .filter(|m| !m.text.trim().is_empty())
        .filter(|m| {
            !matches!(
                m.metadata.as_ref().and_then(|md| md.finish),
                Some(MessageFinish::Cancelled | MessageFinish::Error)
            )
        })
        .map(|m| m.id)
}

/// `/continue`: the turn's first assistant message finishes the seed in place
/// (fork F8) — same id, same bubble, no seam — instead of opening a message of
/// its own. A turn that continues nothing passes through untouched.
fn land_continuation(chat: &mut crate::entities::chat::Chat, res: &mut GenResult) {
    let Some(seed_id) = res.continuation else {
        return;
    };
    let Some(pos) = res
        .messages
        .iter()
        .position(|m| m.role == MessageRole::Assistant)
    else {
        return;
    };
    let round = res.messages.remove(pos);
    match chat.messages.iter_mut().rfind(|m| m.id == seed_id) {
        Some(seed) => merge_continuation(seed, round),
        // The seed vanished mid-turn (edited away by hand): keep the round as
        // its own message rather than lose the text.
        None => res.messages.insert(pos, round),
    }
}

/// The effects of a turn the caller applies once the `chat` borrow ends.
#[derive(Default)]
struct Landed {
    /// An attachment needs the whole orchestrator (index prune, background indexing,
    /// the feed note), which cannot be had while `chat` is borrowed.
    attached: Vec<crate::entities::attachment::Attachment>,
    /// A stored file's listing goes through the same path a background run's landing
    /// takes ([`Orchestrator::list_stored_files`]), so the two cannot drift.
    stored: Vec<crate::entities::chat_file::ChatFile>,
}

/// Applies one turn's tool effects to `chat`: identity in place, and what needs the
/// orchestrator collected for the caller.
fn apply_effects(chat: &mut crate::entities::chat::Chat, effects: Vec<ChatEffect>) -> Landed {
    let mut landed = Landed::default();
    for effect in effects {
        match effect {
            ChatEffect::SetSystemMessage(s) => chat.system_message = s,
            ChatEffect::SetSamplingOverride(s) => chat.sampling_override = Some(*s),
            ChatEffect::AddAttachment(a) => landed.attached.push(*a),
            ChatEffect::AddChatFile(f) => landed.stored.push(*f),
        }
    }
    landed
}

// `story_continue`'s interception: a child module, so it reaches the loop's parts.
#[path = "generation_story.rs"]
mod story_call;

/// What the generation task needs to put the companion's notes into the system
/// prompt (docs/research/companion-platform.md C2 (a)).
#[derive(Debug, Clone, Copy)]
pub(super) struct PromptNotes {
    /// Only notes written before this are candidates
    /// ([`crate::features::companion_memory::memory_cut`]).
    pub(super) cut: chrono::DateTime<chrono::Utc>,
    /// The turn offers `note_recall` — then the block says where the rest is.
    pub(super) recall: bool,
}

/// Which limit ended a turn — the two are enforced together and the message has
/// to name the right one, or it sends the user to a setting that was not the
/// problem (docs/lessons.md §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoundLimit {
    /// `max_tool_rounds` (spec §6.3) — the budget for *external* work.
    Tools,
    /// `workspace.max_rounds` (spec §9.12) — the budget for work inside the
    /// attached project, which is exempt from the one above.
    Workspace,
}

/// Parameters for launching the generation task (the agentic loop).
struct GenSpawn {
    backend: Arc<dyn EngineBackend>,
    registry: Arc<ToolRegistry>,
    ctx: ToolContext,
    request: ChatRequest,
    cancel: CancellationToken,
    id: Uuid,
    chat_id: Uuid,
    max_rounds: u32,
    /// How many rounds this turn may spend entirely inside the attached project
    /// (`config.workspace.max_rounds`; 0 — no limit). Separate from
    /// `max_rounds` because the `code_*` family is exempt from that one, and
    /// "exempt" is not "unbounded" (spec §9.12).
    workspace_max_rounds: u32,
    /// A sub-agent run's limits (`config.tools`, spec §9.3.2).
    subagent: SubagentLimits,
    /// The turn's session budget — the permits of the active engine section's
    /// `sessions` (spec §11.6) over the KV pool the streams share when one is
    /// known ([`super::pool`]), shared with the turn's `ToolContext` so a
    /// tool's own engine request counts too. One permit, and the turn's loops
    /// take turns exactly as they did before the setting existed.
    sessions: Arc<SessionBudget>,
    /// Width of a round's concurrent tool group — the active section's
    /// `concurrent_calls` (spec §6.3). One: the sequential round.
    concurrent_calls: u32,
    /// The chat's rolling summary when one is in force (`Chat::compaction_view`)
    /// — the folded half of the dialogue director's conversation brief
    /// (spec §9.13, fork F6); the unfolded half is the request's own tail.
    compaction_summary: Option<String>,
    /// Effectively allowed tools (protection against calling a disabled one).
    allowed: Vec<ToolId>,
    /// The `tool-image-N` numbers the chat has already spent, read off its messages while
    /// the chat was borrowed. See [`ToolImageNames`].
    image_names: ToolImageNames,
    /// The profile's "self-model" (a snapshot at the start of the turn) + injection
    /// parameters/flags. Injection into the system prompt is done in the task (needs
    /// async embedding for relevance-based selection of observations). See
    /// docs/history/narrative-as-notes.md (Tier 2).
    self_model: Option<crate::entities::self_model::SelfModel>,
    self_model_params: crate::entities::self_model::SelfModelParams,
    inject_enabled: bool,
    maintenance_protocol: bool,
    /// The query for relevance-based injection of observations: the chat's opening
    /// ([`observation_query`]), so the pick holds from turn to turn.
    observations_by: String,
    /// The companion's notes block (`Profile.companion.notes_in_prompt`, spec
    /// §6.6): picked in the task by the same query as the observations. `None` —
    /// the profile has it off, and the request is what it was without it.
    prompt_notes: Option<PromptNotes>,
    /// Engine mode and model name — a snapshot for `Message.metadata` (spec §8.3).
    engine_mode: ServerMode,
    /// [`Orchestrator::continuation_supported`], read once when the turn starts:
    /// what `Finished.continuable` and the interruption notes promise, so neither
    /// can name `/continue` where the command would refuse.
    continuation_supported: bool,
    /// [`Orchestrator::history_carries_tools`] for the turn's chat, read when the
    /// turn starts: with the turn's own rounds, what decides whether a prefill
    /// would be refused where [`ServerMode::continues_without_tools_only`] holds.
    history_carries_tools: bool,
    /// What the endpoint published about the model's sampling fields, for the
    /// same snapshot (docs/history/gateway-capabilities.md §4, G3(ii)).
    endpoint_sampling_fields: Option<std::sync::Arc<[String]>>,
    model_name: Option<String>,
    /// The chat's last request beside the size the server reported for it — the
    /// bound of this turn's first round (docs/research/prompt-cut-detection.md
    /// §3.1) — and the engine generation it was kept under, which the turn's own
    /// anchor goes back with. `None` off an external server.
    anchor: (u64, Option<super::prompt_cut::PromptAnchor>),
    /// Interface language (axis B) — for error messages shown to a human.
    ui_loc: &'static crate::shared::i18n::Locale,
    /// `tools.confirm_dangerous` — when off, nothing is asked and no tool is
    /// gated, so the loop behaves exactly as it did before the feature (spec
    /// §9.8). Snapshotted at the start of the turn, like the other config.
    confirm_dangerous: bool,
    /// Limits for an image a tool returned (`config.images`): the same downscale
    /// ceiling and byte cap a user's `/image attach` gets, so third-party pixels
    /// cannot cost more than the user's own (spec §9.10).
    image_cfg: crate::shared::config::ImageSettings,
    /// The user's answers to [`AppEvent::ToolConfirmRequest`], routed in by the
    /// orchestrator. The **only** channel in the codebase that runs orchestrator
    /// → task; everything else (`title_tx`, `imp_done`, the background-task done
    /// channel) runs the other way. See docs/history/tool-confirmation.md §3, fork F8.
    confirm_rx: UnboundedReceiver<(String, ToolDecision)>,
    /// `compaction.enabled` — read only to pick *which* advice a context-overflow
    /// error gives (spec §6.7): with compression on it names `/compact`, with it
    /// off it names the setting. Pointing at a command that would refuse is the
    /// dead end this project has closed three times.
    compaction_enabled: bool,
    /// The message this turn continues (`/continue`, spec §6.4): its text feeds
    /// the echo filter on the first round, its id rides `GenResult` so the
    /// orchestrator folds the round into it in place.
    continuation: Option<ContinuationSeed>,
    /// The app started this turn itself, on a background run's task
    /// notification (spec §9.3.2): nobody typed anything, and the whole new
    /// input is the note. Measured on the gate model, such a turn can spend
    /// its entire reply cap in `reasoning_content` and land empty
    /// (docs/research/background-dialogues.md §3, fork F11), so it gets the
    /// one-shot muted re-ask a dialogue's line gets.
    woken: bool,
    /// A messenger's turn in a seat of its own (ADR 0013, D1): its stream
    /// reaches the orchestrator only, which shows it while its chat is open.
    seat: bool,
    evt_tx: UnboundedSender<AppEvent>,
    done_tx: UnboundedSender<GenMessage>,
    /// The background-run slots (see [`TurnShared::background`]).
    background: Arc<BackgroundSlots>,
}

/// What the confirmation round trip owns, behind [`TurnShared::confirm`]'s
/// lock: the reply receiver and the "approved for this turn" set. One lock
/// for both, held for the whole ask-and-wait, is what makes the popup one
/// question at a time when several loops of the turn run at once
/// (docs/research/parallel-subagents.md §4.3).
struct ConfirmState {
    /// The user's answers to [`AppEvent::ToolConfirmRequest`], routed in by
    /// the orchestrator — the one channel that runs orchestrator → task.
    rx: UnboundedReceiver<(String, ToolDecision)>,
    /// Tools the user approved "for the rest of this turn" (fork F4). The turn
    /// is the natural unit — it is the scope of one user request and it ends by
    /// itself, so nothing outlives it and no standing permission accumulates.
    /// Shared by every loop of the turn for the same reason: same turn, same
    /// request.
    allowed_for_turn: HashSet<ToolId>,
}

/// Everything [`confirm_call`] needs that does not change between calls.
struct ConfirmGate<'a> {
    /// `tools.confirm_dangerous`. When `false` the gate is a no-op and never
    /// even asks the registry — the whole feature is switchable off (spec §9.8).
    enabled: bool,
    registry: &'a ToolRegistry,
    evt_tx: &'a UnboundedSender<AppEvent>,
    cancel: &'a CancellationToken,
    id: Uuid,
    /// Agent-scaffold language: the refusal text is read by the **model**
    /// (axis A), unlike the popup, which the user reads.
    loc: &'static crate::shared::i18n::Locale,
    /// The turn's snapshot, for the one question the popup cannot answer from the
    /// arguments alone: which of the chat's files a `python_exec` call would copy into the
    /// sandbox (docs/history/sandbox-file-exchange.md §12 T6).
    ctx: &'a ToolContext,
}

/// Asks the user before a dangerous tool call, if the feature is on.
///
/// Returns `None` when the call may proceed, or `Some(text)` — the result to
/// hand the model instead of running it. Approving "for the turn" is recorded in
/// `allowed_for_turn`, so the same tool is not asked about again before the turn
/// ends.
///
/// Waiting is bounded only by cancellation (fork F6): `Esc` and `Quit` both fire
/// the turn's token, so a popup left open cannot wedge the task forever. A
/// closed channel — the orchestrator dropped the sender because the turn is over
/// — reads as a refusal rather than as approval.
async fn confirm_call(
    gate: ConfirmGate<'_>,
    call: &ApiToolCall,
    confirm: &tokio::sync::Mutex<ConfirmState>,
) -> Option<String> {
    // Taken before the check and held through the answer: a sibling loop that
    // reaches a dangerous call meanwhile waits here, so at most one popup is
    // ever open and an "allow for this turn" given to the first covers the
    // second before it asks. Cancellation inside the wait releases it.
    let mut state = confirm.lock().await;
    let ConfirmState {
        rx: confirm_rx,
        allowed_for_turn,
    } = &mut *state;
    let needs_ask = gate.enabled
        && !allowed_for_turn.contains(call.name.as_str())
        && gate
            .registry
            .get(&call.name)
            .is_some_and(|tool| tool.danger());
    if !needs_ask {
        return None;
    }
    // What this call would hand the sandbox, resolved with the list the call itself
    // resolves against (§12 T6): the popup's compact view of the arguments drops arrays,
    // so `files` — the argument that decides what leaves the chat — is invisible without
    // this, and a set resolved twice could disagree with what goes in.
    let inputs = (call.name == crate::features::tools::PYTHON_EXEC_ID).then(|| {
        use crate::features::chat_inputs::NamedFiles;
        // An argument that cannot be read names nothing, and the call it belongs to will be
        // refused before it runs — so the popup asks about the code alone rather than
        // inventing a file list for it.
        let named = match serde_json::from_str::<serde_json::Value>(&call.arguments)
            .as_ref()
            .map(crate::features::chat_inputs::named_files)
        {
            Ok(NamedFiles::Named(named)) => named,
            Ok(NamedFiles::Malformed) | Err(_) => Vec::new(),
        };
        // The turn's list — the same one `stage` will resolve against. Derived afresh,
        // this popup could name a different set than the call ends up staging, which is
        // the one thing it exists to prevent (fork F12).
        crate::features::chat_inputs::for_confirm(&gate.ctx.inputs, &named, gate.ctx.python_net)
    });
    let _ = gate.evt_tx.send(AppEvent::ToolConfirmRequest {
        generation_id: gate.id,
        call_id: call.id.clone(),
        name: call.name.clone(),
        arguments: call.arguments.clone(),
        inputs,
    });
    let decision = tokio::select! {
        _ = gate.cancel.cancelled() => None,
        reply = wait_for_decision(confirm_rx, &call.id) => reply,
    };
    match decision {
        Some(ToolDecision::AllowForTurn) => {
            allowed_for_turn.insert(call.name.clone());
            None
        }
        Some(ToolDecision::Allow) => None,
        Some(ToolDecision::Deny) => Some(gate.loc.tf("loop.tool_denied", &[("name", &call.name)])),
        // Cancelled, or the channel closed with the question unanswered.
        None => Some(gate.loc.t("loop.tool_cancelled").to_string()),
    }
}

/// The answer to **this** call, skipping any that arrive for another one.
///
/// A mismatch is possible whenever the model made several calls in one round and
/// the user answered them out of order; answering the wrong call would run a tool
/// the user never looked at, so the id is checked rather than assumed.
async fn wait_for_decision(
    confirm_rx: &mut UnboundedReceiver<(String, ToolDecision)>,
    call_id: &str,
) -> Option<ToolDecision> {
    loop {
        let (id, decision) = confirm_rx.recv().await?;
        if id == call_id {
            return Some(decision);
        }
        tracing::debug!(reply_for = %id, waiting_for = %call_id,
            "dropped a tool confirmation meant for another call");
    }
}

/// Accumulator for a single stream round.
struct RoundOutput {
    text: String,
    thoughts: String,
    /// The references to the reasoning (Anthropic's signature / OpenAI's reasoning
    /// items), in order: needed to resend the thinking blocks on an assistant turn
    /// with a tool call in the same turn. Empty for backends with no extended
    /// thinking (llama.cpp) or when there were no "thoughts"; several on Responses
    /// ([`ThinkingAccumulator`]).
    thinking: Vec<ThinkingRef>,
    /// The thought signature on the round's text (Gemini: the last part of a
    /// reply without calls), kept on the message and resent with its text on
    /// later turns ([`ChatChunk::TextSignature`]). `None` on every other backend.
    text_signature: Option<String>,
    calls: Vec<ApiToolCall>,
    reason: FinishReason,
    /// Tokens generated in the round: the exact value from the server's `usage`, else
    /// the count of streamed deltas (an approximation — for llama-server one delta ≈
    /// one token).
    tokens: u64,
    /// The prompt's processing as the engine measured it (llama.cpp's `timings`;
    /// `None` elsewhere) — the slow-prefill note's sample
    /// (docs/research/slow-prefill-detection.md §3.1).
    prefill: Option<crate::shared::api::contract::Prefill>,
    /// The **exact** prompt size the server reported for this round, from `usage`.
    /// `None` when the provider reported none — and then it stays `None` rather
    /// than falling back to the byte estimate: auto-compaction reads this, and
    /// the estimate's error changes sign by content type (§9a M9 of the
    /// research), i.e. it is unsafe precisely on the tool-heavy chats that
    /// overflow first. See sub-decision S2.
    prompt_tokens: Option<u32>,
    /// Reasoning tokens ("thoughts") for the round from `usage` (`0` — the provider
    /// doesn't separate them).
    reasoning_tokens: u32,
    /// Who served the round and what it cost, where the endpoint said — a
    /// gateway does ([`Served`](crate::shared::api::contract::Served)).
    served: Option<crate::shared::api::contract::Served>,
}

/// Launches the client-side agentic-loop task (spec §6.3): stream → on
/// `finish_reason=ToolCalls` execute tools → a new request, up to
/// `max_rounds`. Effects and new messages are returned to the orchestrator.
fn spawn_generation(spawn: GenSpawn) {
    let GenSpawn {
        backend,
        registry,
        ctx,
        mut request,
        cancel,
        confirm_dangerous,
        image_cfg,
        confirm_rx,
        id,
        chat_id,
        max_rounds,
        workspace_max_rounds,
        subagent,
        sessions,
        concurrent_calls,
        allowed,
        image_names,
        self_model,
        self_model_params,
        inject_enabled,
        maintenance_protocol,
        observations_by,
        prompt_notes,
        engine_mode,
        continuation_supported,
        history_carries_tools,
        endpoint_sampling_fields,
        model_name,
        anchor: (anchor_epoch, anchor),
        ui_loc,
        compaction_enabled,
        compaction_summary,
        continuation,
        woken,
        seat,
        evt_tx,
        done_tx,
        background,
    } = spawn;

    tokio::spawn(async move {
        // Injecting the "self-model" into the system prompt (in the task — needs
        // async embedding of the chat's opening for relevance-based selection of
        // observations; Tier 2). With injection disabled, `inject_self_model`
        // returns system as is.
        {
            // The companion's notes go in ahead of the self-model, which stays last
            // (spec §6.6): picked by the same opening, so both hold turn to turn.
            if let Some(pn) = prompt_notes {
                request.system = inject_prompt_notes(
                    request.system.take(),
                    &ctx.storage,
                    ctx.embedder.as_ref(),
                    ctx.profile_id,
                    &observations_by,
                    pn,
                    chrono::Utc::now(),
                    ctx.loc,
                )
                .await;
            }
            let (recent, pick) = injection_recent(
                &ctx.storage,
                ctx.embedder.as_ref(),
                ctx.profile_id,
                inject_enabled,
                &observations_by,
                &self_model_params,
            )
            .await;
            // The note routes the protocol names are the ones this request
            // offers (docs/history/memory-routing.md F2).
            let routes = crate::features::tools::self_model::NoteRoutes::offered(&request.tools);
            request.system = inject_self_model(
                request.system.take(),
                self_model.as_ref(),
                inject_enabled,
                maintenance_protocol,
                &self_model_params,
                chrono::Utc::now(),
                &recent,
                pick,
                routes,
                ctx.loc,
            );
        }
        // Prompt-token estimate (after self-model injection) — the exact count will
        // come from the server's `usage` and replace the estimate. See spec §11.1.
        let _ = evt_tx.send(AppEvent::TokenUsage {
            generation_id: id,
            completion: 0,
            context: Some(estimate_prompt_tokens(&request)),
            context_exact: false,
            reasoning: None,
            cached: None,
        });

        let shared = TurnShared {
            background,
            backend,
            registry,
            confirm_dangerous,
            image_cfg,
            confirm: tokio::sync::Mutex::new(ConfirmState {
                rx: confirm_rx,
                allowed_for_turn: HashSet::new(),
            }),
            counters: TurnCounters::default(),
            id,
            max_rounds,
            workspace_max_rounds,
            subagent,
            sessions,
            concurrent_calls,
            engine_mode,
            continuation_supported,
            history_carries_tools,
            endpoint_sampling_fields,
            model_name,
            ui_loc,
            evt_tx: evt_tx.clone(),
            done_tx: done_tx.clone(),
            seat,
            compaction_enabled,
            compaction_summary,
        };
        let mut turn = TurnLoop {
            shared: &shared,
            ctx,
            request,
            cancel,
            // Asked on the first result that carries an image, and not again.
            vision: None,
            images_withheld: 0,
            image_names,
            allowed,
            messages: Vec::new(),
            effects: Vec::new(),
            deleted: Vec::new(),
            round: 0,
            workspace_rounds: 0,
            total_tokens: 0,
            total_reasoning: 0,
            last_usage: None,
            pending_new_bubble: false,
            woken,
            depth: 0,
            run_id: None,
            ended_by_limit: None,
            persona: None,
            echo_seed: continuation.as_ref().map(|c| c.text.clone()),
            anchor,
            staged: Vec::new(),
        };
        let reason = turn.run().await;

        // Whether `/continue` would resume what this turn leaves behind — the
        // interruption notes name the command only when it will actually work
        // (fork F9; text derived from state, docs/lessons.md §4). A tool-result
        // tail resumes the loop; an assistant tail needs visible text; a turn
        // that filed nothing left nothing new — unless it was itself a
        // continuation, whose seed still stands.
        let tail_continuable = match turn.messages.last() {
            Some(m) if m.role == MessageRole::Tool => true,
            Some(m) if m.role == MessageRole::Assistant => !m.text.is_empty(),
            _ => continuation.is_some(),
        };
        // A tool-result tail resumes the loop; anything else resumes by
        // prefill, which DeepSeek's prefix completion refuses over a tool call
        // anywhere in the history the request carries (`prefill_resumes`).
        let resumes = match turn.messages.last() {
            Some(m) if m.role == MessageRole::Tool => turn.shared.continuation_supported,
            _ => turn.prefill_resumes(),
        };
        let continuable = resumes
            && matches!(
                reason,
                FinishReason::Cancelled | FinishReason::Error | FinishReason::Length
            )
            && tail_continuable;
        let _ = evt_tx.send(AppEvent::Finished {
            generation_id: id,
            reason,
            continuable,
        });
        let _ = done_tx.send(GenMessage::Done(GenResult {
            id,
            chat_id,
            messages: turn.messages,
            effects: turn.effects,
            deleted: turn.deleted,
            usage: turn.last_usage,
            continuation: continuation.map(|c| c.message_id),
            images_withheld: turn.images_withheld,
            anchor: turn.anchor.map(|a| (anchor_epoch, a)),
            woken,
        }));
    });
}

/// What every loop of one turn shares: the engine, the registry, the UI
/// channel, the progress channel, the confirmation round trip and the limits. Owned by the generation
/// task, one per turn; the turn's own loop borrows it, and a **child** loop — a
/// sub-agent run (docs/research/subagent-chats.md §3.2) — borrows it from its
/// parent for the duration of the call, which is sound because the parent is
/// suspended inside `execute_call` while the child runs. Split out of
/// [`TurnLoop`] so that a nested loop is the same type over the same shared
/// part, not a second loop with its own copy of these behaviours.
struct TurnShared {
    backend: Arc<dyn EngineBackend>,
    registry: Arc<ToolRegistry>,
    confirm_dangerous: bool,
    image_cfg: crate::shared::config::ImageSettings,
    /// The dangerous-call confirmation round trip (spec §9.8), one question
    /// at a time — see [`ConfirmState`].
    confirm: tokio::sync::Mutex<ConfirmState>,
    /// The turn's running token totals across every loop of it — what the
    /// status bar shows (docs/research/parallel-subagents.md §4.4). Each loop
    /// still keeps its own count for its record; this is the sum, kept where
    /// concurrent loops can all add to it.
    counters: TurnCounters,
    /// The turn's generation id: every streamed event and every confirmation
    /// request carries it, a child's included — the popup and the reply
    /// routing know one turn, not one loop.
    id: Uuid,
    max_rounds: u32,
    workspace_max_rounds: u32,
    /// A sub-agent run's limits (spec §9.3.2).
    subagent: SubagentLimits,
    /// The turn's session budget (docs/research/parallel-subagents.md §4.2):
    /// a permit is held for the duration of one request stream and for nothing
    /// else — a round's tool execution, a popup waiting for the user, a child's
    /// web fetch hold no session. Every loop of the turn, the turn's own
    /// included, streams under it; sized from the active engine section's
    /// `sessions`. With one permit the loops take turns as they always did.
    /// Under a shared KV pool a stream also reserves what it will occupy and
    /// waits for room (docs/research/admission-by-budget.md §4.1). Shared
    /// (`Arc`) with the turn's `ToolContext`: a tool's own engine request —
    /// `fetch_url`'s page summary — takes a permit of the same budget
    /// (docs/research/concurrent-tools.md §4.5).
    sessions: Arc<SessionBudget>,
    /// Width of a round's concurrent tool group (spec §6.3,
    /// docs/research/concurrent-tools.md §4.2–§4.4): how many of a segment's
    /// marked calls are alive at once. One: no segment is formed and every
    /// call takes the sequential path, bit for bit.
    concurrent_calls: u32,
    engine_mode: ServerMode,
    /// See [`GenSpawn::continuation_supported`].
    continuation_supported: bool,
    /// See [`GenSpawn::history_carries_tools`].
    history_carries_tools: bool,
    /// What the endpoint published about the model's sampling fields, when it
    /// published anything: the turn's metadata snapshot must not record a field
    /// the endpoint drops (docs/history/gateway-capabilities.md §4, G3(ii)).
    endpoint_sampling_fields: Option<std::sync::Arc<[String]>>,
    model_name: Option<String>,
    ui_loc: &'static crate::shared::i18n::Locale,
    evt_tx: UnboundedSender<AppEvent>,
    /// The progress channel to the orchestrator — the same one the result
    /// goes on, so progress and result arrive in order ([`GenMessage`]).
    done_tx: UnboundedSender<GenMessage>,
    /// `compaction.enabled` — picks which advice a context-overflow error gives
    /// (see [`GenSpawn::compaction_enabled`]).
    compaction_enabled: bool,
    /// The chat's rolling summary, for the dialogue director's brief
    /// (see [`GenSpawn::compaction_summary`]).
    compaction_summary: Option<String>,
    /// See [`GenSpawn::seat`].
    seat: bool,
    /// How many background runs are out, against the cap
    /// (`tools.subagent_background_max`) — owned by the orchestrator, taken
    /// by the loop that starts a run, released by the run that ends
    /// (docs/research/background-subagents.md §4.8).
    background: Arc<BackgroundSlots>,
}

/// The turn-wide token totals ([`TurnShared::counters`]): the sum of every
/// round's [`RoundShare`] — each loop adds its streamed deltas as they arrive
/// and moves its share to the server's exact `usage` whenever one arrives, so
/// the bar's number is one figure whichever loop produced the token.
#[derive(Default)]
struct TurnCounters {
    tokens: std::sync::atomic::AtomicU64,
    reasoning: std::sync::atomic::AtomicU32,
}

/// One round's share of the [`TurnCounters`]: what the round has put into them
/// so far, moved to its new figure by the difference.
///
/// A wire can report `usage` on **every chunk**: Gemini does, with cumulative
/// figures (measured 2026-11-13 on `gemini-4-hydrogen`: thoughts 181 → 825 →
/// 1036, the reply's count absent while it thinks). So a report *replaces* the
/// round's figures rather than correcting by its gap from the delta count —
/// that correction, applied once per chunk, took the gap away again and again
/// and wrapped the turn's `AtomicU64` below zero (the bar's sum then overflowed:
/// a panic in a debug build), and the reasoning summed every chunk's running
/// total. A round only ever takes back what it put in, so the shared total
/// cannot wrap whatever other loops do meanwhile.
#[derive(Debug, Default)]
struct RoundShare {
    /// Reply tokens this round has added to `TurnCounters::tokens`.
    tokens: u64,
    /// Reasoning tokens this round has added to `TurnCounters::reasoning`.
    reasoning: u32,
    /// The latest exact reply count from `usage`, `None` before the first.
    exact: Option<u64>,
    /// Deltas streamed since `exact` (all of them before it), one token each.
    since_exact: u64,
}

impl RoundShare {
    /// The round's own reply count now: the latest exact figure plus the
    /// deltas that came after it — the delta count before any figure.
    fn count(&self) -> u64 {
        self.exact.unwrap_or(0) + self.since_exact
    }

    /// What the round reports as its size once it ends: the server's figure
    /// when one came, the delta count otherwise.
    fn reported(&self) -> u64 {
        self.exact.unwrap_or(self.since_exact)
    }

    /// A text or thoughts delta arrived — about one token.
    fn delta(&mut self, counters: &TurnCounters) {
        self.since_exact += 1;
        self.sync_tokens(counters);
    }

    /// The server's figures for the round so far: they replace the round's
    /// reply count and its reasoning.
    fn usage(&mut self, counters: &TurnCounters, completion: u64, reasoning: u32) {
        use std::sync::atomic::Ordering::Relaxed;
        self.exact = Some(completion);
        self.since_exact = 0;
        self.sync_tokens(counters);
        if reasoning >= self.reasoning {
            counters
                .reasoning
                .fetch_add(reasoning - self.reasoning, Relaxed);
        } else {
            counters
                .reasoning
                .fetch_sub(self.reasoning - reasoning, Relaxed);
        }
        self.reasoning = reasoning;
    }

    /// Moves the round's part of the turn's reply count to [`Self::count`].
    fn sync_tokens(&mut self, counters: &TurnCounters) {
        use std::sync::atomic::Ordering::Relaxed;
        let target = self.count();
        if target >= self.tokens {
            counters.tokens.fetch_add(target - self.tokens, Relaxed);
        } else {
            counters.tokens.fetch_sub(self.tokens - target, Relaxed);
        }
        self.tokens = target;
    }
}

/// One round's token report from [`stream_round`] to its [`RoundSink`]: the
/// turn's totals for the status bar, the loop's own cumulative count for a
/// transcript's counter, the exact context when the server said.
struct TokenReport {
    turn_completion: u64,
    own_completion: u64,
    turn_reasoning: Option<u32>,
    own_reasoning: Option<u32>,
    context: Option<u64>,
    context_exact: bool,
    /// The share of `context` read from the provider's cache — about the same
    /// request as `context`, so it travels with the exact figure only
    /// (docs/research/cached-tokens.md §4.4).
    cached: Option<u32>,
}

/// One agentic loop's state: the turn's own, or a sub-agent's run inside it.
/// Moved verbatim out of [`spawn_generation`]'s async block (Sonar S3776): the
/// loop itself is [`Self::run`], one tool round is [`Self::tool_round`], its calls
/// — [`Self::execute_round`] / [`Self::resolve_round`], one call's result —
/// [`Self::resolve_call_result`]. The struct follows
/// the module's parameter-struct pattern ([`GenSpawn`], [`ConfirmGate`]); it
/// still never touches `Chat` — results go back through [`GenResult`].
struct TurnLoop<'a> {
    /// Borrowed immutably by every loop of the turn — the parent's and any
    /// number of children running at once (the mutable parts sit behind
    /// their own locks and atomics, see [`TurnShared`]).
    shared: &'a TurnShared,
    ctx: ToolContext,
    request: ChatRequest,
    /// This loop's cancellation: the turn's token for the turn's own loop; a
    /// child token for a sub-agent, so a run timeout ends the child alone while
    /// `Esc` on the turn ends both.
    cancel: CancellationToken,
    /// What the engine answered about images, asked at most once per loop
    /// ([`TurnLoop::vision`]).
    vision: Option<VisionSupport>,
    /// How many images the request carried that the engine takes none of, and so went as
    /// markers instead ([`withhold_images`]). The orchestrator tells the user once
    /// per chat (docs/research/history-images-no-vision.md, fork W1(a)).
    images_withheld: usize,
    /// The `tool-image-N` numbers this chat has spent — seeded from the images it already
    /// carries and grown as the turn produces more. See [`ToolImageNames`].
    image_names: ToolImageNames,
    allowed: Vec<ToolId>,
    /// New domain messages accumulated across the loop's rounds.
    messages: Vec<Message>,
    /// Tool effects accumulated across the loop's rounds.
    effects: Vec<ChatEffect>,
    /// Discarded by the "rewrite" tool (for the deleted archive).
    deleted: Vec<Message>,
    round: u32,
    /// Rounds spent entirely on the attached project. Exempt from
    /// `max_tool_rounds`, bounded by `workspace.max_rounds`.
    workspace_rounds: u32,
    /// Cumulative reply-token counter across all agentic-loop rounds — the
    /// live indicator keeps growing from round to round.
    total_tokens: u64,
    /// Cumulative reasoning tokens ("thoughts") across rounds.
    total_reasoning: u32,
    /// The exact size of the most recent round, when the server reported one.
    /// Written by [`Self::stream`], so neither call site can forget it.
    last_usage: Option<TurnUsage>,
    /// The next domain assistant message starts a new bubble (after
    /// `send_followup_message`). See spec §9.3.
    pending_new_bubble: bool,
    /// The turn the app started itself on a task notification — the one
    /// turn allowed a muted re-ask when its first round comes back empty
    /// (see [`GenSpawn::woken`]).
    woken: bool,
    /// Nesting level: `0` for the turn's own loop, `1` for a sub-agent's run.
    /// [`Self::run_subagent`] refuses below the top — the belt under the braces
    /// of an allowed set that never offers `call_subagent` there.
    depth: u8,
    /// The run this loop is: `None` for the turn's own loop, whose stream
    /// reaches the feed; the run's id for a sub-agent's, whose stream goes to
    /// the orchestrator as progress under that id — its text would land in
    /// the parent's bubble — while only the turn's token total passes to the
    /// bar (see [`RoundSink`]). What every progress step of the loop is keyed by.
    run_id: Option<Uuid>,
    /// Which budget ended this loop, when one did — the parent reads it to
    /// record a sub-agent's outcome as `RoundLimit` rather than `Completed`.
    ended_by_limit: Option<RoundLimit>,
    /// A sub-agent's display name for the status-bar chip
    /// (`AppEvent::SubagentProgress`); `None` on the turn's own loop, which
    /// reports nothing of the kind.
    persona: Option<String>,
    /// The continuation seed's text, consumed by the **first** round's stream:
    /// llama.cpp echoes the prefill back, and the filter keeps it off the
    /// screen and out of the round (`/continue`, research §4d). `None` on an
    /// ordinary turn, on every later round, and on a sub-agent's loop.
    echo_seed: Option<std::sync::Arc<str>>,
    /// The loop's last request beside the size the server reported for it: what
    /// the next round is bounded by when the server may cut a prompt in silence
    /// (docs/research/prompt-cut-detection.md §3.1). Seeded with the chat's
    /// previous turn on the turn's own loop; written by [`Self::stream`]; `None`
    /// off an external server.
    anchor: Option<super::prompt_cut::PromptAnchor>,
    /// The arguments of every scene this loop has staged with `run_dialogue`
    /// and seen land: an identical one is not staged a second time in a turn
    /// (see [`TurnLoop::run_dialogue`]).
    staged: Vec<serde_json::Value>,
}

/// The limits of one sub-agent run, snapshotted from `config.tools` with the
/// rest of the turn's configuration (spec §9.3.2, docs/research/subagent-chats.md §3.12).
#[derive(Debug, Clone, Copy)]
struct SubagentLimits {
    /// The per-round reply cap, min'ed with the effective `max_tokens` —
    /// a dialogue participant's line rides the same cap (spec §9.13).
    max_tokens: usize,
    /// The whole run — every round and tool call of it.
    run_timeout: std::time::Duration,
    /// The whole dialogue run (`run_dialogue`) — every participant line and
    /// director checkpoint of it. Its own knob: the honest default differs
    /// from the sub-agent's by an order of magnitude (spec §9.13).
    dialogue_run_timeout: std::time::Duration,
    /// How many of one round's sub-agents run at once
    /// (`tools.subagent_parallel`; docs/research/parallel-subagents.md §4.2).
    parallel: u32,
}

impl SubagentLimits {
    fn from_config(tools: &crate::shared::config::ToolSettings) -> Self {
        Self {
            max_tokens: tools.subagent_max_tokens,
            run_timeout: std::time::Duration::from_secs(tools.subagent_run_timeout_secs),
            dialogue_run_timeout: std::time::Duration::from_secs(tools.dialogue_run_timeout_secs),
            parallel: tools.subagent_parallel,
        }
    }
}

/// Where one loop's events go. The turn's own loop sends everything to the
/// screen; a sub-agent's loop sends its stream to the **orchestrator** as
/// progress (docs/history/subagent-live.md §8) — it is the transcript's
/// stream, not the parent's — except the token counter, which also goes on
/// to the status bar re-based on the parent's, with its `context` half
/// dropped: the child's prompt size is not the conversation's, and the bar
/// shows one number (research §3.5).
struct RoundSink<'a> {
    evt_tx: &'a UnboundedSender<AppEvent>,
    done_tx: &'a UnboundedSender<GenMessage>,
    turn: Uuid,
    /// `None` on the turn's own loop, whose stream goes to the screen
    /// directly and to the orchestrator as a mirror; `Some(run id)` on a
    /// sub-agent's, whose stream goes to the orchestrator only, keyed by the
    /// run — several can be in flight at once.
    child: Option<Uuid>,
    /// A dialogue's streams grow the open transcript **per message**, not per
    /// token (research §3.7): the token-level partial has no speaker side yet,
    /// and half the lines land on the `User` side — streaming them into the
    /// assistant-side partial would draw every other line in the wrong bubble.
    /// `true` drops a child's stream steps and keeps only the token counter;
    /// the filed messages (`ChildRoundFiled`) carry the transcript's growth.
    mute_steps: bool,
    /// A messenger's seat (ADR 0013): the turn's own steps reach the
    /// orchestrator only, which forwards them while the chat is open — one
    /// channel for the mirror and the screen, so a late opening never shows a
    /// step twice.
    seat: bool,
}

impl RoundSink<'_> {
    fn send(&self, event: AppEvent) {
        let progress = match self.child {
            None => {
                // The turn's own loop: the screen gets every event as it
                // always did; the orchestrator mirrors the round's steps.
                let step = stream_step(&event);
                if !(self.seat && step.is_some()) {
                    let _ = self.evt_tx.send(event);
                }
                match step {
                    Some(step) => TurnProgress::OwnStep(step),
                    None => return,
                }
            }
            // A retry or an error inside the run: the parent's result text
            // says how the run ended; nothing to draw meanwhile.
            Some(run) => {
                if self.mute_steps {
                    return;
                }
                match stream_step(&event) {
                    Some(step) => TurnProgress::ChildStep { run, step },
                    None => return,
                }
            }
        };
        let _ = self.done_tx.send(GenMessage::Progress {
            id: self.turn,
            progress,
        });
    }

    /// The token counter: the turn's totals go to the status bar from every
    /// loop (one number, whichever loop produced the token); a child's own
    /// count goes to the orchestrator for its transcript's counter.
    fn tokens(&self, r: TokenReport) {
        match self.child {
            None => {
                let _ = self.evt_tx.send(AppEvent::TokenUsage {
                    generation_id: self.turn,
                    completion: r.turn_completion,
                    context: r.context,
                    context_exact: r.context_exact,
                    reasoning: r.turn_reasoning,
                    cached: r.cached,
                });
            }
            Some(run) => {
                // The child's prompt size is not the conversation's: the
                // bar shows one number, so the `context` half is dropped —
                // and the cache figure with it, being about the same request.
                let _ = self.evt_tx.send(AppEvent::TokenUsage {
                    generation_id: self.turn,
                    completion: r.turn_completion,
                    context: None,
                    context_exact: false,
                    reasoning: r.turn_reasoning,
                    cached: None,
                });
                let _ = self.done_tx.send(GenMessage::Progress {
                    id: self.turn,
                    progress: TurnProgress::ChildTokens {
                        run,
                        completion: r.own_completion,
                        reasoning: r.own_reasoning,
                    },
                });
            }
        }
    }
}

/// The mirrored shape of a feed event, when it is one of the round's steps.
fn stream_step(event: &AppEvent) -> Option<StreamStep> {
    Some(match event {
        AppEvent::Chunk { text, .. } => StreamStep::Chunk(text.clone()),
        AppEvent::Thoughts { text, .. } => StreamStep::Thoughts(text.clone()),
        AppEvent::ToolCallStarted {
            call_id,
            name,
            arguments,
            ..
        } => StreamStep::ToolStarted {
            call_id: call_id.clone(),
            name: name.clone(),
            arguments: arguments.clone(),
        },
        AppEvent::ToolCall {
            call_id,
            name,
            arguments,
            result,
            images,
            ..
        } => StreamStep::ToolCall {
            call_id: call_id.clone(),
            name: name.clone(),
            arguments: arguments.clone(),
            result: result.clone(),
            images: *images,
        },
        AppEvent::AssistantContinue { .. } => StreamStep::Continue,
        AppEvent::AssistantRewrite { .. } => StreamStep::Rewrite,
        _ => return None,
    })
}

impl TurnLoop<'_> {
    /// The kind of request this loop's rounds are, for the budget's ratio
    /// (docs/research/title-impersonation-usage.md §3.1): the turn's own,
    /// or a child run's — a persona's prompt and the turn's tools, a
    /// population of its own.
    fn shape(&self) -> crate::shared::session_budget::Shape {
        if self.depth == 0 {
            crate::shared::session_budget::Shape::Turn
        } else {
            crate::shared::session_budget::Shape::Run
        }
    }

    /// Is the tool in the turn's effectively allowed set (profile ∩ global
    /// switches)?
    fn allowed_has(&self, name: &str) -> bool {
        self.allowed.iter().any(|t| t == name)
    }

    /// Tells the status bar where a sub-agent run stands (spec §9.3.2): the
    /// round about to start, or the tool it is entering. Sent **around** the
    /// muted sink — this is the one event of a child's that is meant for the
    /// parent's screen. A no-op on the turn's own loop.
    fn report_progress(&self, tool: Option<&str>) {
        let (Some(name), Some(run)) = (&self.persona, self.run_id) else {
            return;
        };
        // `tool_round` counts the round before it executes the calls, so a
        // tool belongs to the round already counted; a stream opens the next.
        let counted = self.round + self.workspace_rounds;
        let round = if tool.is_some() { counted } else { counted + 1 };
        let progress = crate::app::events::SubagentProgress {
            name: name.clone(),
            round,
            tool: tool.map(str::to_string),
            kind: crate::app::events::RunProgressKind::Subagent,
        };
        // The same position to the orchestrator, for the run's mirror and
        // the tasks screen (spec §11.10) — one value, two readers.
        self.progress(TurnProgress::ChildProgress {
            run,
            progress: progress.clone(),
        });
        let _ = self.shared.evt_tx.send(AppEvent::SubagentProgress {
            generation_id: self.shared.id,
            run,
            progress: Some(progress),
        });
    }

    /// Sends one step of the turn to the orchestrator (see [`TurnProgress`]).
    fn progress(&self, progress: TurnProgress) {
        let _ = self.shared.done_tx.send(GenMessage::Progress {
            id: self.shared.id,
            progress,
        });
    }

    /// A filed round, reported as the parent's or the sub-agent's by depth.
    fn report_progress_filed(&self, messages: Vec<Message>) {
        self.progress(match self.run_id {
            None => TurnProgress::RoundFiled(messages),
            Some(run) => TurnProgress::ChildRoundFiled { run, messages },
        });
    }

    /// This loop's event sink (see [`RoundSink`]).
    fn sink(&self) -> RoundSink<'_> {
        RoundSink {
            evt_tx: &self.shared.evt_tx,
            done_tx: &self.shared.done_tx,
            turn: self.shared.id,
            child: self.run_id,
            mute_steps: false,
            seat: self.shared.seat,
        }
    }

    /// The agentic loop itself: stream → on `finish_reason=ToolCalls` execute
    /// tools → a new request, up to `max_rounds`. Returns the turn's finish
    /// reason.
    /// One round through [`stream_round`], recording what it cost.
    ///
    /// Both call sites go through here so the usage cannot be recorded at one of
    /// them and forgotten at the other — the round-limit branch runs its own
    /// final round, and it is the one whose size the next turn actually starts
    /// from.
    async fn stream(&mut self) -> RoundOutput {
        // The continuation seed is the first round's alone: it filters the
        // server's echo of the prefill (research §4d, §7.1).
        let echo = self.echo_seed.take().map(EchoFilter::new);
        // What this stream will occupy of a shared KV pool
        // (docs/research/admission-by-budget.md §4.2): the calibrated estimate
        // of the request, floored by the last round's exact size plus what it
        // generated (the history only grows), plus the reply cap — which a
        // child and a summary always carry, and the turn's own stream may not
        // (then it reserves the pool: it never overlaps another stream anyway).
        let estimate = estimate_prompt_tokens(&self.request);
        let floor = self.last_usage.map_or(0, TurnUsage::next_prompt_estimate);
        let need = self.shared.sessions.price(
            self.shape(),
            estimate,
            floor,
            self.request.sampling.max_tokens.map(|m| m as u64),
        );
        // What the request certainly holds, for telling a server that cut it in
        // silence (docs/research/prompt-cut-detection.md §3): an external
        // server's alone — llama-server and the clouds refuse an overlong
        // prompt rather than cut it.
        let shape = (self.shared.engine_mode == ServerMode::External).then(|| {
            super::prompt_cut::RequestShape::of(&self.request, self.shared.model_name.as_deref())
        });
        let held = shape.as_ref().map(|s| s.held(self.anchor.as_ref()));
        // A session for the stream, and only for the stream: the permit and
        // the reservation are dropped with this block, before the round's
        // tools run.
        let out = {
            let Some(_session) = self.shared.sessions.acquire(need, &self.cancel).await else {
                return cancelled_round();
            };
            stream_round(
                &self.shared.backend,
                self.request.clone(),
                &self.cancel,
                self.shared.id,
                &self.sink(),
                &self.shared.counters,
                self.total_tokens,
                self.total_reasoning,
                self.shared.ui_loc,
                self.shared.compaction_enabled,
                self.prefill_resumes(),
                echo,
            )
            .await
        };
        // The prefill was consumed by the round that carried it: later rounds
        // end with tool results (nothing to continue), and re-suppressing
        // thinking there would change rounds that continue nothing.
        self.request.continue_final = false;
        if let Some(prompt_tokens) = out.prompt_tokens {
            let cut =
                held.and_then(|held| super::prompt_cut::PromptCut::judge(prompt_tokens, held));
            if let Some(cut) = cut {
                tracing::warn!(
                    processed = cut.processed,
                    held = cut.held,
                    "the server processed less of the prompt than it held — cut to fit its window"
                );
            } else {
                // The exact size next to the estimate made for the same request:
                // the estimator's correction for every later reservation of the
                // turn (admission-by-budget §4.3) — never a cut one, which would
                // price the next request by a figure the server did not process.
                self.shared
                    .sessions
                    .record_usage(self.shape(), estimate, prompt_tokens as u64);
            }
            // The turn keeps its largest prefill sample: a session's first
            // round processes the prompt cold, later rounds ride the cache
            // (docs/research/slow-prefill-detection.md §3.1).
            let mut prefill = self.last_usage.as_ref().and_then(|u| u.prefill);
            crate::shared::api::contract::Prefill::keep_larger(&mut prefill, out.prefill);
            self.last_usage = Some(TurnUsage {
                prompt_tokens,
                completion_tokens: out.tokens,
                prefill,
                cut: self.last_usage.and_then(|u| u.cut).or(cut),
            });
            if let Some(shape) = shape {
                self.anchor = Some(shape.served(prompt_tokens));
            }
        }
        out
    }

    async fn run(&mut self) -> FinishReason {
        // A chat that got an image while a model that sees was selected replays it on every
        // turn, and an engine that takes none refuses the whole request for it — a `500`
        // from llama.cpp without a projector, a `404` from a gateway's router, every turn
        // (docs/research/history-images-no-vision.md §2.1). So on the engine's "no" the
        // request's images go as markers. A request without images asks nothing.
        if self.request.messages.iter().any(|m| !m.images.is_empty())
            && self.vision().await == VisionSupport::Unsupported
        {
            self.images_withheld += withhold_images(&mut self.request.messages, self.ctx.loc);
        }
        let mut muted_retry_left = self.woken;
        let mut empty_retry_left = true;
        loop {
            self.report_progress(None);
            let mut out = self.stream().await;
            self.total_tokens += out.tokens;
            self.total_reasoning += out.reasoning_tokens;

            let mut asked_again = false;

            // A turn the app started on a task notification can spend its
            // whole cap thinking and say nothing — measured 2 in 5 on the
            // gate model (docs/research/background-dialogues.md §3). The
            // recovery is the dialogue's (spec §9.13): one re-ask with
            // thinking muted, whose tokens count like any other round's. A
            // second empty reply is reported honestly.
            if muted_retry_left
                && out.calls.is_empty()
                && out.text.trim().is_empty()
                && out.reason != FinishReason::Cancelled
            {
                muted_retry_left = false;
                asked_again = true;
                self.request.sampling.reasoning_budget = Some(0);
                self.report_progress(None);
                out = self.stream().await;
                self.total_tokens += out.tokens;
                self.total_reasoning += out.reasoning_tokens;
            }

            // A round right after tool results that says nothing — no text, no
            // call, a clean stop — ends the turn on its narration ("first I'll
            // look at the project…") with no answer behind it. The model's, not
            // the engine's: one such request, replayed, came back empty 3 times
            // in 40 under llama.cpp b11556 and 2 in 40 under b11513, from the
            // same rendered prompt; muted, 0 in 40
            // (docs/research/empty-round-after-tools.md). So it is asked once
            // more per turn with thinking muted, and the turn's own budget is
            // put back for any round after it; a second empty answer stands, as
            // it always did. A round the woken re-ask above already asked again
            // is not asked a third time.
            if empty_retry_left
                && !asked_again
                && self.round + self.workspace_rounds > 0
                && out.reason == FinishReason::Stop
                && out.calls.is_empty()
                && out.text.trim().is_empty()
            {
                empty_retry_left = false;
                tracing::info!(
                    thoughts = out.thoughts.len(),
                    "an empty answer after a tool round; asking once more, muted"
                );
                let budget = self.request.sampling.reasoning_budget.replace(0);
                self.report_progress(None);
                out = self.stream().await;
                self.request.sampling.reasoning_budget = budget;
                self.total_tokens += out.tokens;
                self.total_reasoning += out.reasoning_tokens;
            }

            // A round with tool calls — execute and continue the loop.
            if out.reason == FinishReason::ToolCalls && !out.calls.is_empty() {
                if let Some(reason) = self.tool_round(out).await {
                    return reason;
                }
                continue;
            }

            // The final round (Stop/Length/Cancelled/Error, or no calls).
            if let Some(mut m) = finalize_message(
                &out,
                &self.ctx.effective_sampling,
                self.shared.engine_mode,
                &self.shared.model_name,
                self.shared.endpoint_sampling_fields.as_deref(),
            ) {
                m.new_bubble = self.pending_new_bubble;
                self.messages.push(m);
            }
            return out.reason;
        }
    }

    /// Which budget, if either, the turn has run out of — the ordinary one, or
    /// the workspace ceiling that keeps an exempt loop from running forever.
    ///
    /// `workspace.max_rounds == 0` means the user switched the second one off.
    /// That is a supported choice rather than an oversight, and what remains
    /// underneath it is `Esc`, the per-command timeout and the one-at-a-time
    /// gate (spec §9.12).
    fn budget_exhausted(&self) -> Option<RoundLimit> {
        if self.round >= self.shared.max_rounds {
            return Some(RoundLimit::Tools);
        }
        if self.shared.workspace_max_rounds > 0
            && self.workspace_rounds >= self.shared.workspace_max_rounds
        {
            return Some(RoundLimit::Workspace);
        }
        None
    }

    /// Whether a call by this name spends a round of the `max_tool_rounds`
    /// budget — the tool's own answer (`Tool::counts_toward_round_limit`).
    ///
    /// An unknown name counts: it is about to become a "no such tool" result,
    /// and a model inventing tool names is exactly the loop the limit is for.
    fn counts_toward_round_limit(&self, name: &str) -> bool {
        self.shared
            .registry
            .get(name)
            .is_none_or(|tool| tool.counts_toward_round_limit())
    }

    /// The turn's round budget is spent: one final round **without tools**.
    ///
    /// DON'T execute new calls — ask the model instead to sum up what's already
    /// been gathered. Otherwise (the previous behavior) the round would only
    /// contain an intent to call more tools with empty text →
    /// `finalize_message` returned `None`, and the user got no reply at all,
    /// even though enough data had accumulated over the previous rounds. Tools
    /// are removed from the request, so the model must answer with text (the
    /// stream goes into the feed).
    ///
    /// Returns the finish reason of that final round (usually `Stop`; on user
    /// cancellation/a stream error — `Cancelled`/`Error`), not an artificial
    /// `Stop`.
    async fn final_round(&mut self, limit: RoundLimit) -> FinishReason {
        // Name the limit that actually fired: quoting `max_tool_rounds` at
        // someone whose turn was ended by the *project* budget points them
        // at the wrong setting (docs/lessons.md §4).
        let (key, n) = match limit {
            RoundLimit::Tools => ("loop.round_limit_reached", self.shared.max_rounds),
            RoundLimit::Workspace => (
                "loop.workspace_round_limit_reached",
                self.shared.workspace_max_rounds,
            ),
        };
        self.sink().send(AppEvent::Error(
            self.ctx.loc.tf(key, &[("max_rounds", &n.to_string())]),
        ));
        self.ended_by_limit = Some(limit);
        self.request.tools.clear();
        // Taking the tools away does not tell the model. This request is the
        // one that just produced a call, less the tool list, and Gemma 4
        // answered it with the same call written out as text — a raw
        // `<|tool_call>call:run_dialogue{…` as the user's reply, on the live
        // gate and again locally (docs/research/e2e-gate-budget.md §7).
        note_on_last(
            &mut self.request.messages,
            &self.ctx.loc.tf(
                "prompt.round_limit_final",
                &[("max_rounds", &n.to_string())],
            ),
        );
        // The final round's token counter is emitted by `stream_round` itself
        // (from `base = total_*`); after that the turn ends, no need to accumulate.
        let final_out = self.stream().await;
        if let Some(mut m) = finalize_message(
            &final_out,
            &self.ctx.effective_sampling,
            self.shared.engine_mode,
            &self.shared.model_name,
            self.shared.endpoint_sampling_fields.as_deref(),
        ) {
            m.new_bubble = self.pending_new_bubble;
            self.messages.push(m);
        }
        final_out.reason
    }

    /// Files the round's messages: on `rewrite` the round is discarded into the
    /// deleted archive, otherwise it is appended, with `followup` opening the
    /// next assistant message as its own bubble.
    fn file_round(
        &mut self,
        mut am: Message,
        tool_msgs: Vec<Message>,
        rewrite: bool,
        followup: bool,
    ) {
        if rewrite {
            // Discard the round: assistant + tool messages → the deleted archive.
            // The live feed clears the current bubble for the rewritten reply.
            // `pending_new_bubble` is deliberately left alone (the final round absorbs it).
            self.deleted.push(am);
            self.deleted.extend(tool_msgs);
            self.sink().send(AppEvent::AssistantRewrite {
                generation_id: self.shared.id,
            });
            return;
        }
        // assistant BEFORE this round's tool messages.
        am.new_bubble = std::mem::take(&mut self.pending_new_bubble);
        // The orchestrator's in-flight mirror of this round
        // (docs/subagent-live.md §3.1): the parent's rounds rebuild its feed
        // after a switch back; a sub-agent's grow its open transcript.
        let filed: Vec<Message> = std::iter::once(am.clone())
            .chain(tool_msgs.iter().cloned())
            .collect();
        self.report_progress_filed(filed);
        self.messages.push(am);
        self.messages.extend(tool_msgs);
        if followup {
            // The next assistant message — as a separate bubble.
            self.pending_new_bubble = true;
            self.sink().send(AppEvent::AssistantContinue {
                generation_id: self.shared.id,
            });
        }
    }

    /// One round that ended in tool calls: the round-limit final round, the
    /// control-tool recognition, executing every call, and assembling the
    /// round's domain messages. `Some(reason)` ends the turn; `None` — run the
    /// next round.
    async fn tool_round(&mut self, out: RoundOutput) -> Option<FinishReason> {
        if let Some(limit) = self.budget_exhausted() {
            return Some(self.final_round(limit).await);
        }
        // A round spent entirely inside the attached project does not cost the
        // budget (spec §9.12). The limit exists to stop a model looping on
        // *external* work, where every round is a request and possibly money;
        // a code fix is read → change → check, and eight rounds end it halfway.
        // A round is counted when **any** call in it counts, so mixing a
        // `web_search` into a round of reads still spends one — the exemption
        // cannot be used as a way round the limit.
        if out
            .calls
            .iter()
            .any(|c| self.counts_toward_round_limit(&c.name))
        {
            self.round += 1;
        } else {
            // Exempt, but still counted: see `workspace.max_rounds`.
            self.workspace_rounds += 1;
        }

        // Conversation control tools (spec §9.3) are recognized only if
        // they're actually enabled in the profile — otherwise a plain
        // refusal below. `rewrite` discards the current round; `followup`
        // starts a new bubble.
        let rewrite = out
            .calls
            .iter()
            .any(|c| c.name == control::REWRITE_CURRENT_ID && self.allowed_has(&c.name));
        let followup = out
            .calls
            .iter()
            .any(|c| c.name == control::SEND_FOLLOWUP_ID && self.allowed_has(&c.name));

        // The assistant turn with calls — into the request history (also
        // needed for inference in the next continuation/rewrite round). With
        // extended thinking (Anthropic) or reasoning items (OpenAI Responses)
        // we attach the thinking blocks, in order: an assistant turn with
        // tool_use in the same turn is required to carry them, otherwise the
        // next request → 400. They exist only if the model actually returned
        // "thoughts"; other backends ignore the field. The round's thoughts
        // text rides on the first block — Anthropic's one block resends its
        // text with the signature, Responses sends only id + ciphertext.
        let thinking: Vec<ThinkingBlock> = out
            .thinking
            .iter()
            .enumerate()
            .map(|(i, r)| ThinkingBlock {
                text: if i == 0 {
                    out.thoughts.clone()
                } else {
                    String::new()
                },
                signature: r.signature.clone(),
                id: r.id.clone(),
            })
            .collect();
        self.request.messages.push(
            ApiMessage::assistant_tool_calls(out.text.clone(), out.calls.clone())
                .with_thinking_blocks(thinking)
                .with_thought_signature(out.text_signature.clone()),
        );
        let (records, tool_msgs) = self.execute_round(&out.calls, rewrite).await;

        // The round's domain assistant message (text + thoughts + tool blocks).
        let mut am = Message::assistant(out.text.clone());
        if !out.thoughts.is_empty() {
            am.thoughts = Some(out.thoughts.clone());
        }
        am.thought_signature = out.text_signature.clone();
        am.tool_calls = records;

        self.file_round(am, tool_msgs, rewrite, followup);
        // An attachment a tool produced this round (a video transcript,
        // spec §9.9) is mirrored into the turn's snapshot, so
        // `attachment_read`/`attachment_search` find it in the **next
        // round** — which is when the model, having just been told it
        // exists, will ask for it. Without this the tool result would be
        // an instruction the turn cannot carry out: the effect itself is
        // applied to `Chat` by the orchestrator only when the turn ends
        // (docs/history/youtube-transcript.md §3 F1). Its search index starts
        // here too, so `attachment_search` has one to wait for in this turn
        // (docs/research/attachment-birth-turn.md G2).
        //
        // Once per round, not per call: within a round the model has
        // already issued its calls, so finer granularity would buy
        // nothing. The loop still never touches `Chat` — this is its own
        // snapshot.
        let fresh = sync_attachments(&mut self.ctx, &self.effects);
        start_attachment_indexes(&self.ctx, &fresh, self.shared.ui_loc, &self.shared.evt_tx);
        sync_files(&mut self.ctx, &self.effects);
        // …and the numbered list over them, last, because it reads both. It re-derives
        // rather than re-numbers: `#N` and the `/w/in` name the pinned block promised
        // outlive the round they were promised in (fork F12, §12 T2–T3). Only for a turn
        // that has such a list — for any other, building one would be pure cost.
        if self.ctx.stages_files {
            self.ctx.sync_inputs();
        }

        // The turn was cancelled while tools were executing — what's
        // accumulated is already saved above, don't start the next round.
        if self.cancel.is_cancelled() {
            return Some(FinishReason::Cancelled);
        }
        None
    }

    /// Executes a round's calls and returns its records and tool messages, in
    /// the model's order. Three phases (docs/research/parallel-subagents.md
    /// §4.1): the ordinary calls resolve in the model's order, as they always
    /// did, while the round's `call_subagent` calls — its parallel group — are
    /// only announced and prepared ([`Self::resolve_round`]); the group runs,
    /// at most `tools.subagent_parallel` children at once, each card closing
    /// as its run lands ([`Self::run_group`]); the request history and the
    /// round's records are written in the model's order, so what the model
    /// and the chat see is exactly what a sequential round would have left.
    async fn execute_round(
        &mut self,
        calls: &[ApiToolCall],
        rewrite: bool,
    ) -> (Vec<ToolCallRecord>, Vec<Message>) {
        let (mut results, group, mut announced) = self.resolve_round(calls, rewrite).await;
        if !group.is_empty() {
            for (i, done) in self.run_group(group).await {
                self.effects.extend(done.effects);
                self.keep_tool_sample(done.prefill);
                // The card closes as its run lands, whatever the order.
                self.announce_result(&calls[i], &done.result.text, 0);
                announced[i] = true;
                results[i] = Some(done.result);
            }
        }
        let mut records: Vec<ToolCallRecord> = Vec::new();
        let mut tool_msgs: Vec<Message> = Vec::new();
        for (i, call) in calls.iter().enumerate() {
            let result = results[i]
                .take()
                .expect("every call of the round resolves in one of the phases");
            self.record_call(
                call,
                result,
                rewrite,
                announced[i],
                &mut records,
                &mut tool_msgs,
            )
            .await;
        }
        (records, tool_msgs)
    }

    /// Phase one: every ordinary call resolved in the model's order — a
    /// **segment** of consecutive concurrent-marked calls as one group at its
    /// position ([`Self::run_segment`], docs/research/concurrent-tools.md
    /// §4.2), everything else one at a time; every sub-agent call announced
    /// (its card opens) and prepared as a [`ChildSpec`], or refused on the
    /// spot when the call is malformed. The third value says which cards a
    /// segment already closed as its results landed.
    ///
    /// The loop itself answers two questions and nothing else: which of the
    /// three kinds the call at `i` is, and where the next one starts. What
    /// each kind *does* is a method of its own — the shape docs/lessons.md
    /// §10 prescribes for a dispatch whose arms carry preconditions.
    async fn resolve_round(
        &mut self,
        calls: &[ApiToolCall],
        rewrite: bool,
    ) -> (Vec<Option<CallResult>>, Vec<(usize, ChildSpec)>, Vec<bool>) {
        let mut results: Vec<Option<CallResult>> = calls.iter().map(|_| None).collect();
        let mut group: Vec<(usize, ChildSpec)> = Vec::new();
        let mut announced = vec![false; calls.len()];
        let mut i = 0;
        while i < calls.len() {
            let call = &calls[i];
            if let Some(refusal) = self.refuse_broken_arguments(call, rewrite) {
                self.announce_call(call);
                results[i] = Some(refusal);
                i += 1;
            } else if self.is_group_call(call, rewrite) {
                self.queue_group_call(call, i, &mut group, &mut results);
                i += 1;
            } else if self.is_story_continue(call, rewrite) {
                results[i] = Some(self.resolve_story_continue(call).await);
                i += 1;
            } else if self.is_background_call(call, rewrite) {
                results[i] = Some(self.resolve_background_call(call));
                i += 1;
            } else {
                let end = self.segment_end(calls, i, rewrite);
                self.resolve_ordinary(&calls[i..end], i, rewrite, &mut results, &mut announced)
                    .await;
                i = end;
            }
        }
        (results, group, announced)
    }

    /// A member of the round's parallel group: the card opens and the
    /// [`ChildSpec`] joins the group under the call's own index, or a
    /// malformed call is refused on the spot and never reaches the group
    /// (docs/research/parallel-subagents.md §4.1).
    fn queue_group_call(
        &mut self,
        call: &ApiToolCall,
        at: usize,
        group: &mut Vec<(usize, ChildSpec)>,
        results: &mut [Option<CallResult>],
    ) {
        self.announce_call(call);
        match self.child_spec(&Self::call_args(call)) {
            Ok(spec) => group.push((at, spec)),
            Err(refusal) => results[at] = Some(refusal),
        }
    }

    /// A background run starts now and answers at once — its card opens and
    /// closes within the round, like any call's
    /// (docs/research/background-subagents.md §4.2, and
    /// docs/research/background-dialogues.md §4.2 for the scene's twin).
    fn resolve_background_call(&mut self, call: &ApiToolCall) -> CallResult {
        self.announce_call(call);
        self.report_progress(Some(&call.name));
        let args = Self::call_args(call);
        if call.name == crate::features::tools::dialogue::START_DIALOGUE_ID {
            self.start_background_dialogue(&args)
        } else {
            self.start_background(&args)
        }
    }

    /// Everything that is not a sub-agent call, at index `at` of the round:
    /// `span` is either the one call, resolved where it stands, or a segment
    /// of two or more run at once ([`Self::run_segment`]). The segment's
    /// results arrive in the model's order, so its effects land in that order
    /// too (fork F6): a sequential round and a concurrent one leave the same
    /// `Chat`. A segment closes its cards as the results land, which is what
    /// it marks in `announced`.
    async fn resolve_ordinary(
        &mut self,
        span: &[ApiToolCall],
        at: usize,
        rewrite: bool,
        results: &mut [Option<CallResult>],
        announced: &mut [bool],
    ) {
        if span.len() == 1 {
            results[at] = Some(self.resolve_call(&span[0], rewrite).await);
            return;
        }
        for (j, done) in self.run_segment(span).await {
            self.effects.extend(done.effects);
            self.keep_tool_sample(done.prefill);
            results[at + j] = Some(done.result);
            announced[at + j] = true;
        }
    }

    /// Whether `call` may be a member of a concurrent segment: a round not
    /// being discarded, a name the profile offers, and a tool whose author
    /// marked it (`Tool::concurrent`, docs/research/concurrent-tools.md §4.1).
    /// A control call, a sub-agent, a disabled name or a writer is none of
    /// these and resolves at its own position, as it always did.
    fn is_concurrent_call(&self, call: &ApiToolCall, rewrite: bool) -> bool {
        !rewrite
            && !control::is_control_tool(&call.name)
            && self.allowed_has(&call.name)
            && self.shared.registry.is_concurrent(&call.name)
            && call.arguments_error().is_none()
    }

    /// The answer to a call whose arguments are not JSON, ahead of every kind of call —
    /// a sub-agent, a background run, a segment member, an ordinary one — so none of
    /// them runs on the `{}` that [`Self::call_args`] would make of it. A disabled tool,
    /// a control call and a round being rewritten keep their own answers.
    fn refuse_broken_arguments(&self, call: &ApiToolCall, rewrite: bool) -> Option<CallResult> {
        if rewrite || control::is_control_tool(&call.name) || !self.allowed_has(&call.name) {
            return None;
        }
        let err = call.arguments_error()?;
        tracing::warn!(tool = %call.name, error = %err, "a call's arguments are not JSON; not run");
        Some(
            self.ctx
                .loc
                .tf(
                    "loop.call_args_invalid",
                    &[("name", &call.name), ("err", &err)],
                )
                .into(),
        )
    }

    /// The end (exclusive) of the segment that starts at `start`: the first
    /// later index whose call is not a concurrent member, or the round's end.
    /// At a width of one no segment is ever formed — `start + 1` — so the
    /// default of a local engine takes the sequential path bit for bit
    /// (docs/research/concurrent-tools.md §4.4).
    fn segment_end(&self, calls: &[ApiToolCall], start: usize, rewrite: bool) -> usize {
        if self.shared.concurrent_calls <= 1 {
            return start + 1;
        }
        let members = calls[start..]
            .iter()
            .take_while(|c| self.is_concurrent_call(c, rewrite))
            .count();
        start + members.max(1)
    }

    /// Runs a segment of concurrent calls (docs/research/concurrent-tools.md
    /// §4.3): every member's card opens first, the invocations run as futures
    /// inside this task — at most `concurrent_calls` of them polled at once —
    /// each card closing as its result lands, and the results come back in
    /// the model's order, with the index each had in the segment. The
    /// confirmation gate is not consulted: a marked tool is never dangerous,
    /// which a registry test pins.
    async fn run_segment(&self, calls: &[ApiToolCall]) -> Vec<(usize, CallDone)> {
        let names: Vec<&str> = calls.iter().map(|c| c.name.as_str()).collect();
        self.report_progress(Some(&names.join(", ")));
        for call in calls {
            self.announce_call(call);
        }
        let width = self.shared.concurrent_calls.max(1) as usize;
        // The futures are made by calling the `async fn` directly rather than
        // inside an `async move` closure: the closure form captures `&self`
        // under a higher-ranked lifetime the spawned task cannot name
        // ("implementation of `FnOnce` is not general enough").
        let members: Vec<_> = calls
            .iter()
            .enumerate()
            .map(|(j, call)| self.invoke_member(j, call))
            .collect();
        let mut done: Vec<(usize, CallDone)> = futures_util::stream::iter(members)
            .buffer_unordered(width)
            .collect()
            .await;
        done.sort_by_key(|(j, _)| *j);
        done
    }

    /// A tool's own request as part of the turn's largest prefill sample
    /// (docs/research/page-summary-usage.md §3.2): the page summary's stream
    /// is a stream of the turn (spec §9.3.1), so its timing competes with the
    /// rounds' for the one note. Folded into the round that carried it — a
    /// round always precedes its tools — and dropped where no round reported
    /// a usage, since a provider without one sends no timing either.
    fn keep_tool_sample(&mut self, sample: Option<crate::shared::api::contract::Prefill>) {
        if let Some(usage) = &mut self.last_usage {
            crate::shared::api::contract::Prefill::keep_larger(&mut usage.prefill, sample);
        }
    }

    /// One member of a segment: the invocation under the same `select!` with
    /// the turn's cancellation token the sequential path uses, the outcome
    /// mapped the same way, and the card closed as the result lands. The card
    /// carries the tool's own image count — none of the marked tools returns
    /// images, and the record keeps the prepared count as always. Returns the
    /// member's index in the segment with its result.
    async fn invoke_member(&self, j: usize, call: &ApiToolCall) -> (usize, CallDone) {
        let args = Self::call_args(call);
        let invoked = tokio::select! {
            _ = self.cancel.cancelled() => None,
            res = self.shared.registry.invoke(&call.name, &self.ctx, args) => Some(res),
        };
        let done = match invoked {
            None => CallDone {
                result: self.ctx.loc.t("loop.tool_cancelled").to_string().into(),
                effects: Vec::new(),
                prefill: None,
            },
            Some(Ok(outcome)) => CallDone {
                result: CallResult {
                    text: outcome.result,
                    images: outcome.images,
                    subagent: None,
                },
                effects: outcome.effects,
                prefill: outcome.prefill,
            },
            Some(Err(err)) => CallDone {
                result: self
                    .ctx
                    .loc
                    .tf(
                        "loop.tool_error",
                        &[("name", &call.name), ("err", &err.to_string())],
                    )
                    .into(),
                effects: Vec::new(),
                prefill: None,
            },
        };
        self.announce_result(call, &done.result.text, done.result.images.len());
        (j, done)
    }

    /// Phase two: the group's children as futures inside this task, at most
    /// `tools.subagent_parallel` polled at once, yielded in completion order
    /// with the index each had in the round.
    async fn run_group(&self, group: Vec<(usize, ChildSpec)>) -> Vec<(usize, CallDone)> {
        let width = self.shared.subagent.parallel.max(1) as usize;
        let shared = self.shared;
        let loc = self.ctx.loc;
        futures_util::stream::iter(
            group
                .into_iter()
                .map(|(i, spec)| async move { (i, run_child(shared, loc, spec).await) }),
        )
        .buffer_unordered(width)
        .collect()
        .await
    }

    /// One call's arguments as the tools take them. A no-argument call gives an
    /// empty argument string — stored as an empty OBJECT, not `Null`: otherwise
    /// serializing the history entry gives `"null"`, and strict providers
    /// (Anthropic) expect an object in `input` (see shared/api/anthropic/wire.rs).
    /// An object is also safer for invoke (deserializing a struct from `null`
    /// panics).
    fn call_args(call: &ApiToolCall) -> serde_json::Value {
        serde_json::from_str(&call.arguments).unwrap_or_else(|_| serde_json::json!({}))
    }

    /// Opens a call's card before it runs (spec §11.3).
    fn announce_call(&self, call: &ApiToolCall) {
        self.sink().send(AppEvent::ToolCallStarted {
            generation_id: self.shared.id,
            call_id: call.id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
        });
    }

    /// Closes a call's card with its result.
    fn announce_result(&self, call: &ApiToolCall, result: &str, images: usize) {
        self.sink().send(AppEvent::ToolCall {
            generation_id: self.shared.id,
            call_id: call.id.clone(),
            name: call.name.clone(),
            arguments: call.arguments.clone(),
            result: result.to_string(),
            images,
        });
    }

    /// Resolves one ordinary call of the round: the card opens, the result
    /// comes from [`Self::resolve_call_result`] (gates, confirmation, the
    /// invocation). A control call and a call skipped by a rewrite never get
    /// a card.
    async fn resolve_call(&mut self, call: &ApiToolCall, rewrite: bool) -> CallResult {
        let args = Self::call_args(call);
        let is_control = control::is_control_tool(&call.name);
        self.report_progress(Some(&call.name));
        if !is_control && !rewrite {
            self.announce_call(call);
        }
        self.resolve_call_result(call, &args, is_control, rewrite)
            .await
    }

    /// Whether the engine takes images — asked **once per loop**, bounded, and interruptible.
    ///
    /// The answer is a property of the server and the model behind it, so it cannot change
    /// inside a turn; asking, though, is a real HTTP round trip on the turn's critical path.
    /// `OpenAiClient::vision` fetches `/props` and nothing memoizes it, so a turn whose
    /// rounds each returned an image paid the round trip each time — up to `max_tool_rounds`
    /// of them.
    ///
    /// Two ways it could stop the turn outright, both closed here. The engine client sets a
    /// **connect** timeout and no request timeout — right for a stream that may take
    /// minutes, wrong for a probe — so a server that accepted the connection and then
    /// stalled the response waited for ever. And this was a bare `await`, outside the loop's
    /// cancellation: `Esc` could not end it, and the turn sat in `Cancelling`.
    ///
    /// A probe that does not answer in time is [`VisionSupport::Unknown`], which is already
    /// the answer for everything that is not llama.cpp, so nothing about what gets sent
    /// changes — the turn simply stops waiting to find out.
    async fn vision(&mut self) -> VisionSupport {
        if let Some(known) = self.vision {
            return known;
        }
        let answer = tokio::select! {
            biased;
            () = self.cancel.cancelled() => VisionSupport::Unknown,
            answered = tokio::time::timeout(VISION_PROBE, self.ctx.engine.vision()) => {
                answered.unwrap_or(VisionSupport::Unknown)
            }
        };
        self.vision = Some(answer);
        answer
    }

    /// Records one resolved call: the tool message into the request history,
    /// the record and the domain tool message for the round — and closes the
    /// card, unless the round already did as the result landed (`announced`,
    /// the parallel group's case).
    async fn record_call(
        &mut self,
        call: &ApiToolCall,
        result: CallResult,
        rewrite: bool,
        announced: bool,
        records: &mut Vec<ToolCallRecord>,
        tool_msgs: &mut Vec<Message>,
    ) {
        let CallResult {
            text: mut result,
            images,
            subagent,
        } = result;
        let is_control = control::is_control_tool(&call.name);
        // Nothing the model cannot take is sent, and nothing withheld goes unsaid
        // (docs/history/sandbox-file-exchange.md §11 S8): a result that promised an image the
        // model never receives gets a chart described that it has not seen (§10). What
        // became of each image is said here and only here, since only here is it known.
        let offered = images.len();
        let entries: Vec<Option<String>> = images.iter().map(|i| i.entry.clone()).collect();
        let (images, fates) = if offered > 0 && self.vision().await == VisionSupport::Unsupported {
            (Vec::new(), vec![ImageFate::NoVision; offered])
        } else {
            // Decoded and downscaled here, once, so the same prepared bytes go into the
            // request and into the stored message — the object the model sees and the
            // object the chat keeps must be one (spec §9.10).
            let (prepared, taken) = prepare_tool_images(
                images,
                self.shared.image_cfg,
                std::mem::take(&mut self.image_names),
            )
            .await;
            self.image_names = taken;
            let fates = prepared
                .iter()
                .map(|p| match p {
                    Some(_) => ImageFate::Shown,
                    None => ImageFate::Dropped,
                })
                .collect();
            (prepared.into_iter().flatten().collect(), fates)
        };
        say_image_fates(&mut result, self.ctx.loc, &entries, &fates);
        // A UI tool block — only for regular executed calls (the internal
        // followup/rewrite ones, and ones skipped during a rewrite, don't get one).
        if !is_control && !rewrite && !announced {
            self.announce_result(call, &result, images.len());
        }
        self.request.messages.push(
            ApiMessage::tool(&call.id, &result).with_images(
                images
                    .iter()
                    .map(|image| {
                        crate::shared::api::ApiImage::new(
                            image.mime.clone(),
                            &image.data,
                            // The label history replay gives the same picture, so the
                            // round's request and every later one agree byte for byte.
                            Some(super::request::tool_image_label(
                                Some(&call.name),
                                &image.name,
                            )),
                        )
                    })
                    .collect(),
            ),
        );
        records.push(ToolCallRecord {
            id: call.id.clone(),
            name: call.name.clone(),
            arguments: Self::call_args(call),
            result: Some(result.clone()),
            // The thought signature (Gemini 3) is persisted — needed on history replay.
            thought_signature: call.thought_signature.clone(),
            images: images.len(),
            subagent,
        });
        tool_msgs.push(tool_message(call, result).with_images(images));
    }

    /// One call's result text: the disabled/control/rewrite gates, the
    /// confirmation round-trip (spec §9.8), and the invocation under a
    /// `select!` with the turn's cancellation token — moved verbatim from the
    /// loop body.
    async fn resolve_call_result(
        &mut self,
        call: &ApiToolCall,
        args: &serde_json::Value,
        is_control: bool,
        rewrite: bool,
    ) -> CallResult {
        if !self.allowed_has(&call.name) {
            // Protection: the tool is disabled globally/in the profile.
            self.ctx
                .loc
                .tf("loop.tool_disabled", &[("name", &call.name)])
                .into()
        } else if is_control {
            // A control tool: the result is "permission" (the model will
            // see it in the next round). Executed by the loop, not
            // through the registry.
            control::control_permission_text(&call.name, self.ctx.loc).into()
        } else if rewrite {
            // This round is being discarded — side-effect tools aren't executed.
            self.ctx.loc.t("loop.rewrite_skipped").to_string().into()
        } else if let Some(refusal) = confirm_call(
            ConfirmGate {
                enabled: self.shared.confirm_dangerous,
                registry: &self.shared.registry,
                evt_tx: &self.shared.evt_tx,
                cancel: &self.cancel,
                id: self.shared.id,
                loc: self.ctx.loc,
                ctx: &self.ctx,
            },
            call,
            &self.shared.confirm,
        )
        .await
        {
            // Declined, or the turn was cancelled while the popup was
            // open. Either way the loop carries on and the model is
            // told (fork F5) — ending the turn here would throw away
            // the text already streamed.
            refusal.into()
        } else if call.name == CALL_SUBAGENT_ID {
            // A loop-executed tool (spec §9.3.2): the sub-agent is a nested
            // loop over this turn's shared part, not a registry call.
            self.run_subagent(args).await
        } else if call.name == START_SUBAGENT_ID {
            // Reached only below the top of the turn (the round's own calls
            // resolve in `resolve_round`): refused there, no nesting.
            self.start_background(args)
        } else if call.name == crate::features::tools::dialogue::START_DIALOGUE_ID {
            // Reached only below the top of the turn, like its sibling above.
            self.start_background_dialogue(args)
        } else if call.name == crate::features::tools::dialogue::RUN_DIALOGUE_ID {
            // The second loop-executed tool (spec §9.13): a directed dialogue
            // of two personas, driven by this loop over the same shared part.
            self.run_dialogue(args).await
        } else {
            // Execution under a `select!` with the cancellation token: Esc
            // doesn't wait for a long-running tool (MCP/network) to finish.
            // Tools that read `ctx.cancel` terminate themselves (MCP sends
            // the server notifications/cancelled); this is a safety net
            // for the rest.
            let invoked = tokio::select! {
                _ = self.cancel.cancelled() => None,
                res = self.shared.registry.invoke(&call.name, &self.ctx, args.clone()) => Some(res),
            };
            match invoked {
                None => self.ctx.loc.t("loop.tool_cancelled").to_string().into(),
                Some(Ok(outcome)) => {
                    self.effects.extend(outcome.effects);
                    self.keep_tool_sample(outcome.prefill);
                    CallResult {
                        text: outcome.result,
                        images: outcome.images,
                        subagent: None,
                    }
                }
                Some(Err(err)) => self
                    .ctx
                    .loc
                    .tf(
                        "loop.tool_error",
                        &[("name", &call.name), ("err", &err.to_string())],
                    )
                    .into(),
            }
        }
    }
}

impl TurnLoop<'_> {
    /// Runs a sub-agent (spec §9.3.2, docs/research/subagent-chats.md
    /// §3.2–§3.4) — the single-call path, reached only where a
    /// `call_subagent` meets the loop outside a round's parallel group: a loop
    /// below the top, which refuses the name whatever the allowed set says.
    /// A round's own calls go through [`Self::child_spec`] and [`run_child`]
    /// as a group in [`Self::tool_round`].
    async fn run_subagent(&mut self, args: &serde_json::Value) -> CallResult {
        match self.child_spec(args) {
            Err(refusal) => refusal,
            Ok(spec) => {
                let done = run_child(self.shared, self.ctx.loc, spec).await;
                self.effects.extend(done.effects);
                done.result
            }
        }
    }

    /// Whether a call of this round belongs to its parallel group
    /// (docs/research/parallel-subagents.md §4.1): a `call_subagent` the
    /// profile offers, at the top of the turn, in a round that is not being
    /// discarded. Everything else — every other tool, a nested loop's
    /// refusal, a switched-off tool's refusal — takes the ordinary path.
    fn is_group_call(&self, call: &ApiToolCall, rewrite: bool) -> bool {
        call.name == CALL_SUBAGENT_ID && self.depth == 0 && !rewrite && self.allowed_has(&call.name)
    }

    /// Whether a call of this round starts a **background** run —
    /// `start_subagent` (docs/research/background-subagents.md §4.1) or
    /// `start_dialogue` (background-dialogues.md §4.2): the same three
    /// conditions as the group's, for the twins the profile offers only
    /// when `tools.subagent_background` is on.
    fn is_background_call(&self, call: &ApiToolCall, rewrite: bool) -> bool {
        (call.name == START_SUBAGENT_ID
            || call.name == crate::features::tools::dialogue::START_DIALOGUE_ID)
            && self.depth == 0
            && !rewrite
            && self.allowed_has(&call.name)
    }

    /// Starts a background run (docs/research/background-subagents.md
    /// §4.2): the spec a group child would get, over a token of its own —
    /// not the turn's, so `Esc` ends the turn and not the run — handed to
    /// the orchestrator as progress to spawn outside this task. The call's
    /// result is the *started* line with the transcript's address, and the
    /// record lands with the turn carrying a placeholder run the landing
    /// fills in. Refused past the cap (`tools.subagent_background_max`),
    /// with the number, and below the top of the turn.
    fn start_background(&mut self, args: &serde_json::Value) -> CallResult {
        let loc = self.ctx.loc;
        let spec = match self.child_spec_with(args, START_SUBAGENT_ID, CancellationToken::new()) {
            Ok(spec) => spec,
            Err(refusal) => return refusal,
        };
        if let Err(out) = self.shared.background.take() {
            return loc
                .tf(
                    "tool.start_subagent.result.too_many",
                    &[("n", &out.to_string())],
                )
                .into();
        }
        let placeholder = SubagentRun {
            id: spec.run_id,
            kind: RunKind::Subagent,
            title: spec.parsed.initial_title(),
            renamed_manually: false,
            name: spec.parsed.name.clone(),
            created_at: chrono::Utc::now(),
            finished_at: None,
            system_message: spec.parsed.system_message.clone(),
            sampling_override: None,
            messages: vec![spec.user.clone()],
            outcome: None,
            tokens: 0,
            participants: Vec::new(),
            background: true,
        };
        let address = crate::features::chat_links::uri(spec.run_id);
        let text = loc.tf(
            "tool.start_subagent.result.started",
            &[
                ("name", &spec.parsed.initial_title()),
                ("address", &address),
            ],
        );
        self.progress(TurnProgress::BackgroundStart(Box::new(BackgroundStart {
            spec: RunSpec::Subagent(Box::new(spec)),
            parts: SharedParts::of(self.shared),
        })));
        CallResult {
            text,
            images: Vec::new(),
            subagent: Some(Box::new(placeholder)),
        }
    }

    /// Starts a **background dialogue** (spec §9.13,
    /// docs/research/background-dialogues.md §4.2): the scene is parsed here
    /// so the model gets a straight refusal for a malformed call and the
    /// *started* line can name the transcript, the director's inputs are
    /// snapshotted (fork F3 — the persona and the conversation brief as they
    /// are at the call), and the run leaves the turn as progress. The record
    /// lands with the turn as a `kind: Dialogue` placeholder the landing
    /// fills in. Refused past the shared cap (`tools.subagent_background_max`,
    /// fork F7) and below the top of the turn.
    fn start_background_dialogue(&mut self, args: &serde_json::Value) -> CallResult {
        use crate::features::tools::dialogue::{self, START_DIALOGUE_ID};
        let loc = self.ctx.loc;
        let parsed = match dialogue::DialogueArgs::parse(args, loc) {
            Ok(parsed) => parsed,
            Err(err) => {
                return loc
                    .tf(
                        "loop.tool_error",
                        &[("name", START_DIALOGUE_ID), ("err", &err.to_string())],
                    )
                    .into();
            }
        };
        if self.depth > 0 {
            return loc
                .tf("loop.tool_disabled", &[("name", START_DIALOGUE_ID)])
                .into();
        }
        if let Err(out) = self.shared.background.take() {
            return loc
                .tf(
                    "tool.start_subagent.result.too_many",
                    &[("n", &out.to_string())],
                )
                .into();
        }
        // The participants' lines run under the chat's sampling; the scene
        // caps each of them itself, exactly as the foreground driver does.
        let spec = DialogueSpec {
            run_id: Uuid::new_v4(),
            persona: self.ctx.system_message.clone(),
            brief: conversation_brief(
                self.shared.compaction_summary.as_deref(),
                &self.request.messages,
                loc,
            ),
            sampling: self.ctx.effective_sampling.clone(),
            cancel: CancellationToken::new(),
            loc,
            args: parsed,
            transcript_readable: self.offers(crate::features::tools::chats::CHAT_READ_ID),
        };
        let placeholder = spec.placeholder();
        let text = loc.tf(
            "tool.start_dialogue.result.started",
            &[
                ("name", &placeholder.title),
                ("address", &crate::features::chat_links::uri(spec.run_id)),
            ],
        );
        self.progress(TurnProgress::BackgroundStart(Box::new(BackgroundStart {
            spec: RunSpec::Dialogue(Box::new(spec)),
            parts: SharedParts::of(self.shared),
        })));
        CallResult {
            text,
            images: Vec::new(),
            subagent: Some(Box::new(placeholder)),
        }
    }

    /// Everything a child needs, built by the parent before the child starts
    /// (research §3.3): the parsed call; the turn's tools minus the withheld
    /// ones, in the turn's order, with their schemas; the request over the
    /// parent's environment under the child's persona and reply cap; a context
    /// of its own; a cancellation token under the parent's, so `Esc` on the
    /// turn ends the child while a timeout ends the child alone. `Err` is the
    /// result to hand the model instead of a run: a malformed call, or a loop
    /// below the top — no nesting, twice over (research §3.2).
    fn child_spec(&self, args: &serde_json::Value) -> Result<ChildSpec, CallResult> {
        self.child_spec_with(args, CALL_SUBAGENT_ID, self.cancel.child_token())
    }

    /// [`Self::child_spec`] for either delegation tool: `tool` names the
    /// caller in a refusal, `cancel` is the run's token — a child of the
    /// turn's for a group child, a fresh one for a background run.
    fn child_spec_with(
        &self,
        args: &serde_json::Value,
        tool: &str,
        cancel: CancellationToken,
    ) -> Result<ChildSpec, CallResult> {
        let loc = self.ctx.loc;
        let parsed = SubagentArgs::parse(args, loc).map_err(|err| {
            CallResult::from(loc.tf(
                "loop.tool_error",
                &[("name", tool), ("err", &err.to_string())],
            ))
        })?;
        if self.depth > 0 {
            return Err(loc.tf("loop.tool_disabled", &[("name", tool)]).into());
        }
        let limits = self.shared.subagent;
        // A background run has no one to ask: while the user wants every
        // dangerous call confirmed, it is not offered those tools at all, so it
        // plans without them instead of acting unasked
        // (docs/research/safe-defaults.md D7).
        let unconfirmable = tool == START_SUBAGENT_ID && self.shared.confirm_dangerous;
        // Nobody waits for a background run either, so it draws no pictures
        // (docs/history/image-generation.md §6.6, F7); a group child is part of
        // the turn the person is watching, and shares its ceiling.
        let background = tool == START_SUBAGENT_ID;
        let allowed: Vec<ToolId> = self
            .allowed
            .iter()
            .filter(|t| !withheld_from_subagent(t))
            .filter(|t| {
                !(background && t.as_str() == crate::features::tools::image_gen::IMAGE_GENERATE_ID)
            })
            .filter(|t| {
                !(unconfirmable
                    && self
                        .shared
                        .registry
                        .get(t)
                        .is_some_and(|tool| tool.danger()))
            })
            .cloned()
            .collect();
        let schemas = self.shared.registry.schemas_for(&allowed, loc);
        // The reply cap on top of the effective sampling, as the tool-less
        // version applied it.
        let mut sampling = self.ctx.effective_sampling.clone();
        sampling.max_tokens = Some(
            sampling
                .max_tokens
                .map_or(limits.max_tokens, |m| m.min(limits.max_tokens)),
        );
        // The child's context is the parent's — environment, scope, journal —
        // under its own persona and knobs, with no folded history to read back
        // and the token the caller chose (see `child_spec_with`).
        let mut ctx = self.ctx.clone();
        ctx.system_message = parsed.system_message.clone();
        ctx.effective_sampling = sampling.clone();
        // The child answers the parent's message, written this instant, and has
        // no earlier one (spec §9.3.2).
        ctx.user_times = crate::features::tools::UserMessageTimes {
            answering: Some(chrono::Utc::now()),
            previous: None,
        };
        ctx.history = None;
        // Nor the parent's parked branches: their reader and their search are
        // withheld, and a read of another chat must not name a tool the child
        // does not have.
        ctx.branches = None;
        ctx.branch_reader = false;
        ctx.branch_search = false;
        ctx.cancel = cancel.clone();
        // Which attached files have an index — the attachment block names
        // `attachment_search` only for those (spec §9.7), same as the parent.
        let indexed: Vec<Uuid> = if ctx.attachments.is_empty() {
            Vec::new()
        } else {
            searchable_ids(
                &ctx.storage,
                &ctx.index_board,
                ctx.chat_id,
                &ctx.attachments,
            )
        };
        // The chat's files as the child sees them (§12 T13): its context is the parent's,
        // so the list is the same one — and the block is built for a child that actually
        // offers the tool, which the parent's turn may have withheld.
        // Literally the parent's list, not a re-derivation of it: the child's context is
        // the parent's clone, so `stage` will resolve against `ctx.inputs`, and a block
        // numbered afresh here would be telling the child a different `#N` than the one
        // its own tool honours (fork F12).
        let inputs: &[crate::features::chat_inputs::ChatInput] = if ctx.stages_files
            && allowed
                .iter()
                .any(|t| t == crate::features::tools::PYTHON_EXEC_ID)
        {
            &ctx.inputs
        } else {
            &[]
        };
        let user = Message::user(parsed.message.clone());
        let request = build_request_in(
            &parsed.system_message,
            std::slice::from_ref(&user),
            &RequestEnv {
                attachments: &ctx.attachments,
                workspace: ctx.workspace.as_ref(),
                compaction: None,
            },
            sampling,
            schemas,
            &PromptContext {
                attachments: &ctx.attachment_cfg,
                // Only `enabled` is read, and only by the `&Chat` wrapper a
                // sub-agent does not go through: its compaction is `None` above.
                compaction: &crate::shared::config::CompactionSettings::default(),
                indexed: &indexed,
                files: inputs,
                // The child runs in the mode its parent's context carries.
                python_dirs: ctx.python_mode.dirs(),
                history_tools: false,
                offered_tools: &allowed,
                // The child's one message is the parent's, written this instant:
                // a row would date nothing the child needs (spec §6.2).
                time_rows: None,
                earlier_chats: None,
                names: None,
                loc,
            },
        );
        Ok(ChildSpec {
            parsed,
            // The run's identity, minted before it runs: the list shows the
            // transcript under this id from the first round on, and the
            // landed record keeps it (docs/subagent-live.md §3.1).
            run_id: Uuid::new_v4(),
            allowed,
            request,
            ctx,
            cancel,
            user,
            limits,
            max_rounds: self.shared.max_rounds,
            depth: self.depth + 1,
        })
    }
}

/// What a child needs to run — see [`TurnLoop::child_spec`]. Owns everything
/// of its own, so several can be built by one parent and run at once — or
/// be carried out of the turn altogether (a background run,
/// [`BackgroundStart`]): opaque to the orchestrator, which only hands it
/// to [`spawn_background_run`].
pub(super) struct ChildSpec {
    parsed: SubagentArgs,
    run_id: Uuid,
    allowed: Vec<ToolId>,
    request: ChatRequest,
    ctx: ToolContext,
    cancel: CancellationToken,
    user: Message,
    limits: SubagentLimits,
    max_rounds: u32,
    depth: u8,
}

/// What a child leaves for its parent to record: the call's result (the
/// reply text with its trailer, and the run for the record) and the effects
/// addressed to the parent's chat (research §3.4).
struct CallDone {
    result: CallResult,
    effects: Vec<ChatEffect>,
    /// The engine's timing of a request the call made on its own — a page
    /// summary's — for the turn's largest sample (page-summary-usage §3.2).
    prefill: Option<crate::shared::api::contract::Prefill>,
}

/// A background run about to start (docs/research/background-subagents.md
/// §4.2): the child's spec over a token of its own, and the parts of the
/// turn's shared state a run needs — the engine, the registry, the limits —
/// as `Arc`s and copies, so the run owes the turn nothing once spawned.
pub(super) struct BackgroundStart {
    spec: RunSpec,
    parts: SharedParts,
}

/// What a background run *is* (docs/research/background-dialogues.md F5): a
/// sub-agent over its `ChildSpec`, a directed scene over its own, or a story's
/// run (docs/history/fabula.md §4, PR 8; [`super::story_runs`]). They share every later
/// step — the seat, the landing by id, the notification, the stop — so only
/// the start and the spawn branch.
pub(super) enum RunSpec {
    Subagent(Box<ChildSpec>),
    Dialogue(Box<DialogueSpec>),
    Story(Box<super::story_runs::StorySpec>),
}

/// A background dialogue's start (F3): the parsed scene plus the director's
/// inputs **snapshotted at the call** — the parent's persona and the folded
/// conversation brief — because a scene ending twenty minutes later has no
/// turn left to read them from.
pub(super) struct DialogueSpec {
    run_id: Uuid,
    args: crate::features::tools::dialogue::DialogueArgs,
    persona: String,
    brief: String,
    sampling: SamplingConfig,
    cancel: CancellationToken,
    loc: &'static crate::shared::i18n::Locale,
    /// [`DialogueCtx::transcript_readable`], as the staging turn offered it.
    transcript_readable: bool,
}

impl BackgroundStart {
    /// The run's id — minted with the spec, the placeholder's and the
    /// landed record's.
    pub(super) fn run_id(&self) -> Uuid {
        match &self.spec {
            RunSpec::Subagent(spec) => spec.run_id,
            RunSpec::Dialogue(spec) => spec.run_id,
            RunSpec::Story(spec) => spec.run_id(),
        }
    }

    /// The provider a story's own writer is on and the streams it allows;
    /// `None` for every run on the chat's engine.
    pub(super) fn story_writer(&self) -> Option<(crate::shared::config::CloudProvider, u32)> {
        match &self.spec {
            RunSpec::Story(spec) => spec.writer().map(|w| (w.provider, w.sessions)),
            RunSpec::Subagent(_) | RunSpec::Dialogue(_) => None,
        }
    }

    /// The run as it will land, before it runs: what the orchestrator's
    /// mirror starts from (the same shape `ChildStarted` carries).
    pub(super) fn placeholder(&self) -> SubagentRun {
        match &self.spec {
            RunSpec::Subagent(spec) => SubagentRun {
                id: spec.run_id,
                kind: RunKind::Subagent,
                title: spec.parsed.initial_title(),
                renamed_manually: false,
                name: spec.parsed.name.clone(),
                created_at: chrono::Utc::now(),
                finished_at: None,
                system_message: spec.parsed.system_message.clone(),
                sampling_override: None,
                messages: vec![spec.user.clone()],
                outcome: None,
                tokens: 0,
                participants: Vec::new(),
                background: true,
            },
            RunSpec::Dialogue(spec) => spec.placeholder(),
            RunSpec::Story(spec) => spec.placeholder(),
        }
    }
}

/// A story run's start as `story_continue`'s call hands one over (docs/history/
/// fabula.md §4, PR 9): the slot taken, and the parts of a turn a story run
/// reads — the backend and the slots — over defaults for the rest.
#[cfg(test)]
impl BackgroundStart {
    pub(super) fn story_for_test(
        spec: super::story_runs::StorySpec,
        backend: Arc<dyn EngineBackend>,
        background: Arc<BackgroundSlots>,
    ) -> Self {
        background.take().expect("a free background slot");
        let tools = crate::shared::config::ToolSettings::default();
        Self {
            spec: RunSpec::Story(Box::new(spec)),
            parts: SharedParts {
                backend,
                registry: Arc::new(ToolRegistry::new()),
                image_cfg: Default::default(),
                max_rounds: 1,
                workspace_max_rounds: 1,
                subagent: SubagentLimits::from_config(&tools),
                concurrent_calls: 1,
                engine_mode: ServerMode::default(),
                continuation_supported: false,
                history_carries_tools: false,
                endpoint_sampling_fields: None,
                model_name: None,
                ui_loc: crate::shared::i18n::locale(crate::shared::i18n::Lang::En),
                compaction_enabled: false,
                compaction_summary: None,
                background,
            },
        }
    }
}

impl DialogueSpec {
    /// The scene as it will land before its first line: the opening the
    /// caller authored, the two personas, `kind: Dialogue` — the shape
    /// `DialogueCtx::run_parsed` reports through `ChildStarted`.
    fn placeholder(&self) -> SubagentRun {
        SubagentRun {
            id: self.run_id,
            kind: RunKind::Dialogue,
            title: self.args.initial_title(self.loc),
            renamed_manually: false,
            name: None,
            created_at: chrono::Utc::now(),
            finished_at: None,
            system_message: String::new(),
            sampling_override: None,
            messages: vec![if self.args.opening_by_a {
                Message::assistant(self.args.opening.clone())
            } else {
                Message::user(self.args.opening.clone())
            }],
            outcome: None,
            tokens: 0,
            participants: vec![
                crate::entities::subagent::Participant {
                    name: self.args.a.name.clone(),
                    system_message: self.args.a.system_message.clone(),
                },
                crate::entities::subagent::Participant {
                    name: self.args.b.name.clone(),
                    system_message: self.args.b.system_message.clone(),
                },
            ],
            background: true,
        }
    }
}

/// The cloneable half of [`TurnShared`] — what a background run takes with
/// it out of the turn.
struct SharedParts {
    backend: Arc<dyn EngineBackend>,
    registry: Arc<ToolRegistry>,
    image_cfg: crate::shared::config::ImageSettings,
    max_rounds: u32,
    workspace_max_rounds: u32,
    subagent: SubagentLimits,
    concurrent_calls: u32,
    engine_mode: ServerMode,
    continuation_supported: bool,
    history_carries_tools: bool,
    /// The endpoint's published sampling fields, carried for the snapshot the
    /// dialogue's messages record (docs/history/gateway-capabilities.md §4, G3(ii)).
    endpoint_sampling_fields: Option<std::sync::Arc<[String]>>,
    model_name: Option<String>,
    ui_loc: &'static crate::shared::i18n::Locale,
    compaction_enabled: bool,
    compaction_summary: Option<String>,
    background: Arc<BackgroundSlots>,
}

impl SharedParts {
    fn of(shared: &TurnShared) -> Self {
        Self {
            backend: shared.backend.clone(),
            registry: shared.registry.clone(),
            image_cfg: shared.image_cfg,
            max_rounds: shared.max_rounds,
            workspace_max_rounds: shared.workspace_max_rounds,
            subagent: shared.subagent,
            concurrent_calls: shared.concurrent_calls,
            engine_mode: shared.engine_mode,
            continuation_supported: shared.continuation_supported,
            history_carries_tools: shared.history_carries_tools,
            endpoint_sampling_fields: shared.endpoint_sampling_fields.clone(),
            model_name: shared.model_name.clone(),
            ui_loc: shared.ui_loc,
            compaction_enabled: shared.compaction_enabled,
            compaction_summary: shared.compaction_summary.clone(),
            background: shared.background.clone(),
        }
    }
}

/// How many background runs are out, against the cap
/// (`tools.subagent_background_max`, docs/research/background-subagents.md
/// §4.8). Owned by the orchestrator, shared with every turn: a loop takes a
/// slot when it starts a run, the run gives it back when it ends — so two
/// siblings of one round cannot both pass a cap of one.
#[derive(Debug)]
pub(super) struct BackgroundSlots {
    out: std::sync::atomic::AtomicU32,
    max: std::sync::atomic::AtomicU32,
}

impl BackgroundSlots {
    pub(super) fn new(max: u32) -> Self {
        Self {
            out: std::sync::atomic::AtomicU32::new(0),
            max: std::sync::atomic::AtomicU32::new(max.max(1)),
        }
    }

    /// The cap, as the settings say now (a settings edit lowers or raises
    /// it for the *next* start; runs already out are not ended).
    pub(super) fn set_max(&self, max: u32) {
        self.max
            .store(max.max(1), std::sync::atomic::Ordering::SeqCst);
    }

    /// Takes a slot, or says how many are out when none is free.
    fn take(&self) -> Result<(), u32> {
        use std::sync::atomic::Ordering::SeqCst;
        let max = self.max.load(SeqCst);
        let mut out = self.out.load(SeqCst);
        loop {
            if out >= max {
                return Err(out);
            }
            match self.out.compare_exchange(out, out + 1, SeqCst, SeqCst) {
                Ok(_) => return Ok(()),
                Err(seen) => out = seen,
            }
        }
    }

    /// How many slots are taken: the runs out.
    #[cfg(test)]
    pub(super) fn out(&self) -> u32 {
        self.out.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn release(&self) {
        use std::sync::atomic::Ordering::SeqCst;
        let _ = self
            .out
            .try_update(SeqCst, SeqCst, |n| Some(n.saturating_sub(1)));
    }
}

/// What a background run says to the orchestrator: its stream and rounds
/// while it runs (the same steps a turn's child sends, keyed by the run's
/// own generation id), and its end — the landed run, the result text the
/// notification quotes, and the effects for the parent chat.
pub(super) enum BackgroundMessage {
    Progress {
        generation: Uuid,
        progress: TurnProgress,
    },
    Done {
        generation: Uuid,
        run: Box<SubagentRun>,
        result: String,
        effects: Vec<ChatEffect>,
    },
}

/// What the orchestrator adds to a [`BackgroundStart`] to spawn it
/// (docs/research/background-subagents.md §4.2): the run's own generation
/// id, the app-wide session budget, and the channels.
pub(super) struct BackgroundSpawn {
    pub(super) generation: Uuid,
    pub(super) sessions: Arc<SessionBudget>,
    pub(super) evt_tx: UnboundedSender<AppEvent>,
    pub(super) bg_tx: UnboundedSender<BackgroundMessage>,
}

/// Spawns a background run as a task of its own: a [`TurnShared`] built
/// from the parts the turn handed over — no confirmation round trip (its
/// calls run as with `confirm_dangerous` off, research fork F3, the user's
/// decision), fresh counters, the app's budget — and the same [`run_child`]
/// a group child runs under, so everything a sub-agent is, a background
/// one is. Returns the run's cancellation token, which the orchestrator
/// keeps for `/subagents stop`, the deletion of the spawning exchange and
/// `Quit`.
pub(super) fn spawn_background_run(
    start: BackgroundStart,
    spawn: BackgroundSpawn,
) -> CancellationToken {
    let BackgroundStart { mut spec, parts } = start;
    let BackgroundSpawn {
        generation,
        sessions,
        evt_tx,
        bg_tx,
    } = spawn;
    let cancel = match &mut spec {
        RunSpec::Subagent(spec) => {
            // The run streams under the app's budget, like the turn it left.
            spec.ctx.sessions = Some(sessions.clone());
            spec.cancel.clone()
        }
        // A scene's own streams are priced by `DialogueCtx` against the same
        // budget (F4); its participants have no tools, so there is no tool
        // context to hand one to.
        RunSpec::Dialogue(spec) => spec.cancel.clone(),
        RunSpec::Story(spec) => spec.cancel.clone(),
    };
    // The run's progress goes on a channel of its own and is forwarded under
    // its generation id, so the orchestrator can tell it from the turn's;
    // its end follows on the same path, after the channel has closed, so
    // the landing never overtakes the last filed round.
    let (done_tx, mut done_rx) = tokio::sync::mpsc::unbounded_channel::<GenMessage>();
    let (end_tx, end_rx) = tokio::sync::oneshot::channel::<BackgroundMessage>();
    let forward = bg_tx;
    tokio::spawn(async move {
        while let Some(message) = done_rx.recv().await {
            if let GenMessage::Progress { progress, .. } = message {
                let _ = forward.send(BackgroundMessage::Progress {
                    generation,
                    progress,
                });
            }
        }
        if let Ok(end) = end_rx.await {
            let _ = forward.send(end);
        }
    });
    // Nothing ever asks: the gate is off, and the receiver is never read.
    let (_confirm_tx, confirm_rx) = tokio::sync::mpsc::unbounded_channel();
    let slots = parts.background.clone();
    let shared = TurnShared {
        backend: parts.backend,
        registry: parts.registry,
        confirm_dangerous: false,
        image_cfg: parts.image_cfg,
        confirm: tokio::sync::Mutex::new(ConfirmState {
            rx: confirm_rx,
            allowed_for_turn: HashSet::new(),
        }),
        counters: TurnCounters::default(),
        id: generation,
        max_rounds: parts.max_rounds,
        workspace_max_rounds: parts.workspace_max_rounds,
        subagent: parts.subagent,
        sessions,
        concurrent_calls: parts.concurrent_calls,
        engine_mode: parts.engine_mode,
        continuation_supported: parts.continuation_supported,
        history_carries_tools: parts.history_carries_tools,
        endpoint_sampling_fields: parts.endpoint_sampling_fields.clone(),
        model_name: parts.model_name,
        ui_loc: parts.ui_loc,
        evt_tx,
        done_tx,
        seat: false,
        compaction_enabled: parts.compaction_enabled,
        compaction_summary: parts.compaction_summary,
        background: parts.background,
    };
    tokio::spawn(async move {
        let (result, effects) = match spec {
            RunSpec::Subagent(spec) => {
                let loc = spec.ctx.loc;
                // A background run's landing offers no sample: the child's
                // stays with its loop (page-summary-usage §7).
                let CallDone {
                    result, effects, ..
                } = run_child(&shared, loc, *spec).await;
                (result, effects)
            }
            // The scene runs through the very same driver the turn's own
            // `run_dialogue` enters, over a context built from the snapshot
            // (docs/research/background-dialogues.md §4.2) — so a background
            // scene and a foreground one cannot drift apart.
            RunSpec::Dialogue(spec) => {
                let DialogueSpec {
                    run_id,
                    args,
                    persona,
                    brief,
                    sampling,
                    cancel,
                    loc,
                    transcript_readable,
                } = *spec;
                let result = DialogueCtx {
                    shared: &shared,
                    loc,
                    sampling,
                    persona,
                    brief,
                    cancel,
                    depth: 0,
                    run_id,
                    transcript_readable,
                }
                .run_parsed(args)
                .await;
                (result, Vec::new())
            }
            // The story engine on the turn's backend, its every call under the
            // app's budget (docs/history/fabula.md §3); it reports no rounds, so the
            // run's mirror stays its placeholder until it lands.
            RunSpec::Story(spec) => {
                let (run, text, effects) = spec
                    .run(shared.backend.clone(), shared.sessions.clone())
                    .await;
                let result = CallResult {
                    text,
                    images: Vec::new(),
                    subagent: Some(Box::new(run)),
                };
                (result, effects)
            }
        };
        slots.release();
        let run = result
            .subagent
            .expect("a background run always lands a run on its result");
        let _ = end_tx.send(BackgroundMessage::Done {
            generation,
            run,
            result: result.text,
            effects,
        });
        // Dropping the shared part closes the run's progress channel; the
        // forwarder then delivers the end above, last.
        drop(shared);
    });
    cancel
}

/// Runs one sub-agent over the turn's shared part: a child loop of the same
/// type as the turn's own, borrowing `shared` immutably and owning nothing of
/// its parent — which is what lets a round's group run several at once
/// (docs/research/parallel-subagents.md §4.1, §4.3). Reports the run's start
/// and end to the orchestrator, assembles the run and the result text.
async fn run_child(
    shared: &TurnShared,
    loc: &'static crate::shared::i18n::Locale,
    spec: ChildSpec,
) -> CallDone {
    let ChildSpec {
        parsed,
        run_id,
        allowed,
        request,
        ctx,
        cancel,
        user,
        limits,
        max_rounds,
        depth,
    } = spec;
    let started = chrono::Utc::now();
    let progress = |progress: TurnProgress| {
        let _ = shared.done_tx.send(GenMessage::Progress {
            id: shared.id,
            progress,
        });
    };
    progress(TurnProgress::ChildStarted(Box::new(SubagentRun {
        id: run_id,
        kind: RunKind::Subagent,
        title: parsed.initial_title(),
        renamed_manually: false,
        name: parsed.name.clone(),
        created_at: started,
        finished_at: None,
        system_message: parsed.system_message.clone(),
        sampling_override: None,
        messages: vec![user.clone()],
        outcome: None,
        tokens: 0,
        participants: Vec::new(),
        background: false,
    })));

    let mut child = TurnLoop {
        shared,
        ctx,
        request,
        cancel: cancel.clone(),
        // A child asks the same engine, and asks it for itself: its loop is its own.
        vision: None,
        images_withheld: 0,
        // A child's chat opens with the one user message, so that is all it can have spent.
        image_names: ToolImageNames::seeded(user.images.iter().map(|i| i.name.as_str())),
        allowed,
        // A child is never a woken turn: the notification reaches the parent.
        woken: false,
        messages: Vec::new(),
        effects: Vec::new(),
        deleted: Vec::new(),
        round: 0,
        workspace_rounds: 0,
        total_tokens: 0,
        total_reasoning: 0,
        last_usage: None,
        pending_new_bubble: false,
        depth,
        run_id: Some(run_id),
        ended_by_limit: None,
        persona: Some(parsed.initial_title()),
        // A sub-agent's run continues nothing — the seed is the turn's.
        echo_seed: None,
        // Its first request extends nothing the server has measured: its own
        // text bounds it, its later rounds the round before.
        anchor: None,
        staged: Vec::new(),
    };
    // Boxed: `run` → `tool_round` → here → `run` is a recursive async chain,
    // and the compiler needs one indirection in it.
    let finished = tokio::time::timeout(limits.run_timeout, Box::pin(child.run())).await;
    // A child the provider's filter stopped is stored as `Completed` — `RunOutcome`
    // is persisted, and a value of its own would be the chat-format change fork C2
    // declined — but its status line tells the parent model, which used to learn it
    // only from Gemini's in-text note (docs/research/content-filter-finish.md §3).
    let filtered = matches!(finished, Ok(FinishReason::Filtered));
    let outcome = match finished {
        Err(_) => {
            // The run's own token, so the parent's turn goes on.
            cancel.cancel();
            RunOutcome::TimedOut
        }
        Ok(FinishReason::Cancelled) => RunOutcome::Cancelled,
        Ok(FinishReason::Error) => RunOutcome::Failed,
        Ok(_) if child.ended_by_limit.is_some() => RunOutcome::RoundLimit,
        Ok(_) => RunOutcome::Completed,
    };
    // Everything the parent keeps, out of the child. Its own discarded drafts
    // (`rewrite_current_message`) are dropped: the archive's promise is
    // recovering what the *user* lost (research §3.6).
    let child_messages = std::mem::take(&mut child.messages);
    let child_effects = std::mem::take(&mut child.effects);
    let child_tokens = child.total_tokens;
    drop(child);
    // The chip goes with the run; the parent's turn is still generating.
    let _ = shared.evt_tx.send(AppEvent::SubagentProgress {
        generation_id: shared.id,
        run: run_id,
        progress: None,
    });
    let finished_at = chrono::Utc::now();
    progress(TurnProgress::ChildEnded {
        run: run_id,
        outcome,
        finished_at,
        tokens: child_tokens,
    });
    let mut run = SubagentRun {
        id: run_id,
        kind: RunKind::Subagent,
        title: parsed.initial_title(),
        renamed_manually: false,
        name: parsed.name.clone(),
        created_at: started,
        finished_at: Some(finished_at),
        system_message: parsed.system_message.clone(),
        sampling_override: None,
        messages: std::iter::once(user).chain(child_messages).collect(),
        outcome: Some(outcome),
        tokens: child_tokens,
        participants: Vec::new(),
        background: false,
    };
    // Effects go to the chat they describe (research §3.4): identity to the
    // run, environment to the parent — which mirrors an attachment into its
    // own snapshot at the round's end, as for any tool.
    let mut effects = Vec::new();
    for effect in child_effects {
        match effect {
            ChatEffect::SetSystemMessage(s) => run.system_message = s,
            ChatEffect::SetSamplingOverride(s) => run.sampling_override = Some(*s),
            a @ (ChatEffect::AddAttachment(_) | ChatEffect::AddChatFile(_)) => effects.push(a),
        }
    }

    // The model's result: the final reply and one line naming the transcript —
    // and, when the run did not complete, why (docs/lessons.md §4: a result
    // that says only "cannot" costs the next three turns).
    let address = crate::features::chat_links::uri(run.id);
    let body = run
        .final_reply()
        .map(str::to_string)
        .unwrap_or_else(|| loc.t("tool.call_subagent.result.empty").to_string());
    let status = match outcome {
        RunOutcome::Completed if filtered => loc.tf(
            "tool.call_subagent.result.filtered",
            &[("address", &address)],
        ),
        RunOutcome::Completed => loc.tf(
            "tool.call_subagent.result.transcript",
            &[("address", &address)],
        ),
        RunOutcome::Cancelled => loc.tf(
            "tool.call_subagent.result.cancelled",
            &[("address", &address)],
        ),
        RunOutcome::TimedOut => loc.tf(
            "tool.call_subagent.result.timeout",
            &[
                ("address", &address),
                ("secs", &limits.run_timeout.as_secs().to_string()),
            ],
        ),
        RunOutcome::Failed => loc.tf("tool.call_subagent.result.failed", &[("address", &address)]),
        RunOutcome::RoundLimit => loc.tf(
            "tool.call_subagent.result.round_limit",
            &[
                ("address", &address),
                ("max_rounds", &max_rounds.to_string()),
            ],
        ),
    };
    CallDone {
        result: CallResult {
            text: format!("{body}\n\n{status}"),
            images: Vec::new(),
            subagent: Some(Box::new(run)),
        },
        effects,
        // The child's own sample stays with its loop (page-summary-usage §7).
        prefill: None,
    }
}

/// How a dialogue loop ended, before it maps onto [`RunOutcome`]
/// (spec §9.13). `Cancelled` is the parent's `Esc` through the child token;
/// `Failed` names whose generation the engine gave nothing usable for — a
/// participant's line (empty even after the muted re-ask, research §5.1) or
/// a checkpoint the director's engine failed on.
enum DialogueEnd {
    Stopped {
        reason: String,
        summary: Option<String>,
    },
    Cap,
    Cancelled,
    Failed {
        who: String,
    },
}

/// One dialogue run's mutable state, owned **outside** the timed loop so a
/// timeout keeps the partial transcript (the future is dropped, the state
/// survives — the same shape `run_subagent` gets from its child loop).
struct DialogueState {
    /// The run's id — what its progress steps and chip are keyed by.
    run_id: Uuid,
    /// The run's title — the status-bar chip names the scene by it.
    title: String,
    /// The role-encoded transcript (research §3.5): participant `a` is
    /// `Assistant`, `b` is `User`, director interventions are `System`.
    transcript: Vec<Message>,
    /// Standing director notes per participant — each participant's system
    /// appendix from the moment it was issued (identity stays with the run,
    /// research §3.4).
    notes_a: Vec<String>,
    notes_b: Vec<String>,
    /// Generated lines, retried ones included — the `max_messages` meter.
    generated: usize,
    next_checkpoint: usize,
    /// How much of the transcript the director has been shown.
    rendered: usize,
    /// The director's persistent conversation: script increments as `user`
    /// turns, its verdicts as its own **text** turns — each call rendered
    /// `name(arguments)`, no `tool` result — which keeps its context
    /// append-only, the cache-friendly shape §5.1 of the dialogue research
    /// measured, and alternating on a template without a tool role, which
    /// Gemma 3's is (docs/research/dialogue-director-history.md §3.1).
    director_msgs: Vec<ApiMessage>,
    tokens: u64,
    reasoning: u32,
}

/// Appends `note` to the request's last message — the round limit's final
/// round says there are no tools left ([`TurnLoop::final_round`]).
///
/// On the wire only, and onto the last message rather than as a turn of its
/// own: that message is the last round's `tool` result (or a `user` turn), and
/// a separate `user` turn after the tool results would break a template that
/// enforces alternation, as Gemma 3's does. The stored chat never sees it.
pub(super) fn note_on_last(messages: &mut Vec<ApiMessage>, note: &str) {
    use crate::shared::api::contract::ApiRole;
    match messages.last_mut() {
        Some(last) if matches!(last.role, ApiRole::Tool | ApiRole::User) => {
            if !last.content.is_empty() {
                last.content.push_str("\n\n");
            }
            last.content.push_str(note);
        }
        _ => messages.push(ApiMessage::user(note)),
    }
}

/// The director's conversation brief (fork F6): the chat's rolling summary
/// when one is in force, then the tail of the parent request's own
/// conversation — most recent turns within a fixed budget. Empty on a chat
/// with no history yet.
fn conversation_brief(
    summary: Option<&str>,
    messages: &[ApiMessage],
    loc: &'static crate::shared::i18n::Locale,
) -> String {
    const BRIEF_BUDGET: usize = 4000;
    let mut tail: Vec<String> = Vec::new();
    let mut spent = 0usize;
    for m in messages.iter().rev() {
        let label = match m.role {
            crate::shared::api::contract::ApiRole::User => loc.t("prompt.dialogue.role_user"),
            crate::shared::api::contract::ApiRole::Assistant => {
                loc.t("prompt.dialogue.role_assistant")
            }
            _ => continue,
        };
        let text = m.content.trim();
        if text.is_empty() {
            continue;
        }
        let line = format!("{label}: {text}");
        if spent + line.len() > BRIEF_BUDGET && !tail.is_empty() {
            break;
        }
        spent += line.len();
        tail.push(line);
        if spent > BRIEF_BUDGET {
            break;
        }
    }
    tail.reverse();
    let mut parts: Vec<String> = Vec::new();
    if let Some(s) = summary.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(s.to_string());
    }
    if !tail.is_empty() {
        parts.push(tail.join("\n"));
    }
    if parts.is_empty() {
        return String::new();
    }
    format!("{}\n{}", loc.t("prompt.dialogue.brief"), parts.join("\n\n"))
}

/// Everything a directed dialogue needs from the turn that staged it
/// (spec §9.13, docs/research/background-dialogues.md F6 — the user's
/// decision, 2026-09-05). The driver used to be a `TurnLoop` method and
/// reached into the loop for five unrelated things: the locale and sampling
/// of `ToolContext`, the parent chat's persona, the turn's live request tail
/// (from which the director's brief is folded) and the turn's cancellation
/// token. Naming them makes the scene runnable from anywhere that can
/// produce them — the live turn below, and a background task from a
/// snapshot — without the loop's other twenty fields coming along.
struct DialogueCtx<'a> {
    /// The turn's shared parts: the backend, the counters, the limits, the
    /// event and progress senders. Borrowed immutably, like every loop's.
    shared: &'a TurnShared,
    /// The profile's language — every prompt and result text of the scene.
    loc: &'static crate::shared::i18n::Locale,
    /// The sampling the participants' lines run under (the director's is
    /// derived from it: muted, with a small verdict cap).
    sampling: SamplingConfig,
    /// The parent chat's persona — the head of the director's system prompt
    /// (fork F6 of the dialogue track: the main agent directs).
    persona: String,
    /// The director's conversation brief, already folded
    /// ([`conversation_brief`]): the rolling summary plus the tail of the
    /// parent's own conversation.
    brief: String,
    /// The scene's own token — a child of the turn's for a foreground
    /// dialogue, so `Esc` ends both.
    cancel: CancellationToken,
    /// The nesting guard's input: `0` for a scene staged by the turn's own
    /// loop, which is the only depth that may stage one.
    depth: u8,
    /// The run's id, minted by whoever starts the scene: a foreground call
    /// mints it here, a background one mints it at the call so its *started*
    /// line can name the transcript's address before the scene begins
    /// (docs/research/background-dialogues.md §4.2).
    run_id: Uuid,
    /// Whether the caller can read the transcript back — `chat_read` is among
    /// the tools of the request that staged the scene. The result names the
    /// address as a route only where it is one (docs/lessons.md §4).
    transcript_readable: bool,
}

impl TurnLoop<'_> {
    /// Runs a directed dialogue (spec §9.13, docs/research/two-agent-dialogue.md)
    /// on behalf of the turn: names what the scene needs from this loop and
    /// hands it to [`DialogueCtx::run`], which is the driver.
    async fn run_dialogue(&mut self, args: &serde_json::Value) -> CallResult {
        // An identical scene is not staged twice in one turn. A scene is six
        // requests or more, and a model that does not take the ending as an
        // answer stages the same one again: Gemma 4, eight and nine times to
        // the round limit before the result named what it could not reach,
        // and still three times in one of two runs after
        // (docs/research/e2e-gate-budget.md §7). A repeat costs one cheap round
        // now, whatever the model makes of the words.
        if self.staged.contains(args) {
            return self
                .ctx
                .loc
                .t("tool.run_dialogue.result.already_staged")
                .to_string()
                .into();
        }
        let result = DialogueCtx {
            shared: self.shared,
            loc: self.ctx.loc,
            sampling: self.ctx.effective_sampling.clone(),
            persona: self.ctx.system_message.clone(),
            brief: conversation_brief(
                self.shared.compaction_summary.as_deref(),
                &self.request.messages,
                self.ctx.loc,
            ),
            cancel: self.cancel.child_token(),
            depth: self.depth,
            run_id: Uuid::new_v4(),
            transcript_readable: self.offers(crate::features::tools::chats::CHAT_READ_ID),
        }
        .run(args)
        .await;
        // Only a scene that ran counts: a malformed call repeated gets its own
        // refusal again, not "already staged".
        if result.subagent.is_some() {
            self.staged.push(args.clone());
        }
        result
    }

    /// Whether this turn's request offers the tool `id` — the set the model
    /// can actually call, after the profile, the switches and the withheld.
    fn offers(&self, id: &str) -> bool {
        self.request.tools.iter().any(|t| t.name == id)
    }
}

impl DialogueCtx<'_> {
    /// The dialogue's own status-bar chip (spec §9.13): which line is being
    /// written, or that the director is judging the scene — so a parent turn
    /// parked inside a long dialogue never reads as a stuck "generating"
    /// (docs/lessons.md §4). Worded by the screen; cleared with the run.
    fn dialogue_chip(
        &self,
        run: Uuid,
        title: &str,
        round: u32,
        kind: crate::app::events::RunProgressKind,
    ) {
        let progress = crate::app::events::SubagentProgress {
            name: title.to_string(),
            round,
            tool: None,
            kind,
        };
        // The scene's position to the orchestrator too — the tasks screen
        // reads it off the run's mirror (spec §11.10).
        self.progress(TurnProgress::ChildProgress {
            run,
            progress: progress.clone(),
        });
        let _ = self.shared.evt_tx.send(AppEvent::SubagentProgress {
            generation_id: self.shared.id,
            run,
            progress: Some(progress),
        });
    }

    /// Sends one step of the scene to the orchestrator, keyed by the turn
    /// that owns it — [`TurnLoop::progress`] for a scene.
    fn progress(&self, progress: TurnProgress) {
        let _ = self.shared.done_tx.send(GenMessage::Progress {
            id: self.shared.id,
            progress,
        });
    }

    /// The scene itself (spec §9.13, research §3.3): two persona contexts
    /// and a director context taking strictly sequential turns on one
    /// backend — at most one request of the scene in flight, the feature's
    /// VRAM contract (research §3.9). Returns the result text and the run
    /// for the record, exactly as `run_subagent` does.
    async fn run(&self, args: &serde_json::Value) -> CallResult {
        use crate::features::tools::dialogue::{self, RUN_DIALOGUE_ID};
        let loc = self.loc;
        let parsed = match dialogue::DialogueArgs::parse(args, loc) {
            Ok(a) => a,
            Err(err) => {
                return loc
                    .tf(
                        "loop.tool_error",
                        &[("name", RUN_DIALOGUE_ID), ("err", &err.to_string())],
                    )
                    .into();
            }
        };
        // No nesting, whatever the allowed set says — the same second lock
        // `run_subagent` keeps on its own door.
        if self.depth > 0 {
            return loc
                .tf("loop.tool_disabled", &[("name", RUN_DIALOGUE_ID)])
                .into();
        }
        self.run_parsed(parsed).await
    }

    /// The scene over already-parsed arguments — the seam a background start
    /// enters through, having parsed at the call to answer the model at once
    /// (docs/research/background-dialogues.md §4.2).
    async fn run_parsed(
        &self,
        parsed: crate::features::tools::dialogue::DialogueArgs,
    ) -> CallResult {
        use crate::features::tools::dialogue;
        let loc = self.loc;
        let started = chrono::Utc::now();
        let limits = self.shared.subagent;
        let a_label = parsed.label(true, loc);
        let b_label = parsed.label(false, loc);

        // Participants ride the chat's sampling under the shared per-line cap;
        // the director's checkpoints run with thinking muted (the probe's
        // empty-turn rule, research §5.1) and a small verdict cap.
        let mut sampling = self.sampling.clone();
        sampling.max_tokens = Some(
            sampling
                .max_tokens
                .map_or(limits.max_tokens, |m| m.min(limits.max_tokens)),
        );
        let mut muted = sampling.clone();
        muted.reasoning_budget = Some(0);
        let mut director_sampling = muted.clone();
        director_sampling.max_tokens = Some(512.min(limits.max_tokens));

        let direction = parsed
            .direction
            .clone()
            .unwrap_or_else(|| loc.t("prompt.dialogue.direction_default").to_string());
        let appendix = loc.tf(
            "prompt.dialogue.director",
            &[("a", &a_label), ("b", &b_label), ("direction", &direction)],
        );
        // The director is the main agent directing (fork F6): the parent
        // turn's own persona, the conversation brief, then the appendix. The
        // self-model injection stays top-turn-only (ADR 0010 F3).
        let director_system = [self.persona.as_str(), &self.brief, &appendix]
            .iter()
            .filter(|s| !s.trim().is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join("\n\n");
        let verdict_schemas = dialogue::verdict_tools(loc, &a_label, &b_label);

        let participants = vec![
            crate::entities::subagent::Participant {
                name: parsed.a.name.clone(),
                system_message: parsed.a.system_message.clone(),
            },
            crate::entities::subagent::Participant {
                name: parsed.b.name.clone(),
                system_message: parsed.b.system_message.clone(),
            },
        ];
        let opening = if parsed.opening_by_a {
            Message::assistant(parsed.opening.clone())
        } else {
            Message::user(parsed.opening.clone())
        };
        let run_id = self.run_id;
        let cancel = self.cancel.clone();
        self.progress(TurnProgress::ChildStarted(Box::new(SubagentRun {
            id: run_id,
            kind: RunKind::Dialogue,
            title: parsed.initial_title(loc),
            renamed_manually: false,
            name: None,
            created_at: started,
            finished_at: None,
            system_message: appendix.clone(),
            sampling_override: None,
            messages: vec![opening.clone()],
            outcome: None,
            tokens: 0,
            participants: participants.clone(),
            background: false,
        })));

        let run = run_id;
        let mut st = DialogueState {
            run_id,
            title: parsed.initial_title(loc),
            transcript: vec![opening],
            notes_a: Vec::new(),
            notes_b: Vec::new(),
            generated: 0,
            next_checkpoint: parsed.moderate_every,
            rendered: 0,
            director_msgs: Vec::new(),
            tokens: 0,
            reasoning: 0,
        };
        let finished = tokio::time::timeout(
            limits.dialogue_run_timeout,
            Box::pin(self.dialogue_loop(
                &mut st,
                &parsed,
                (&a_label, &b_label),
                &director_system,
                &director_sampling,
                &verdict_schemas,
                &sampling,
                &muted,
                &cancel,
                run,
            )),
        )
        .await;
        let end = match finished {
            Err(_) => {
                // The run's own token, so the parent's turn goes on.
                cancel.cancel();
                None
            }
            Ok(end) => Some(end),
        };
        let outcome = match &end {
            None => RunOutcome::TimedOut,
            Some(DialogueEnd::Cancelled) => RunOutcome::Cancelled,
            Some(DialogueEnd::Failed { .. }) => RunOutcome::Failed,
            Some(DialogueEnd::Cap) => RunOutcome::RoundLimit,
            Some(DialogueEnd::Stopped { .. }) => RunOutcome::Completed,
        };
        // The chip goes with the run; the parent's turn is still generating.
        let _ = self.shared.evt_tx.send(AppEvent::SubagentProgress {
            generation_id: self.shared.id,
            run: run_id,
            progress: None,
        });
        let finished_at = chrono::Utc::now();
        self.progress(TurnProgress::ChildEnded {
            run: run_id,
            outcome,
            finished_at,
            tokens: st.tokens,
        });
        let run = SubagentRun {
            id: run_id,
            kind: RunKind::Dialogue,
            title: parsed.initial_title(loc),
            renamed_manually: false,
            name: None,
            created_at: started,
            finished_at: Some(finished_at),
            system_message: appendix,
            sampling_override: None,
            messages: st.transcript,
            outcome: Some(outcome),
            tokens: st.tokens,
            participants,
            background: false,
        };

        // The result closes the door (docs/lessons.md §4): how it ended, and
        // the one route to the words — the transcript's address.
        let generated = st.generated.to_string();
        let mut status = match &end {
            Some(DialogueEnd::Stopped { reason, summary }) => {
                let mut s = loc.tf(
                    "tool.run_dialogue.result.completed",
                    &[
                        ("a", &a_label),
                        ("b", &b_label),
                        ("messages", &generated),
                        ("reason", reason),
                    ],
                );
                if let Some(summary) = summary {
                    s.push('\n');
                    s.push_str(
                        &loc.tf("tool.run_dialogue.result.summary", &[("summary", summary)]),
                    );
                }
                s
            }
            Some(DialogueEnd::Cap) => loc.tf(
                "tool.run_dialogue.result.cap",
                &[
                    ("a", &a_label),
                    ("b", &b_label),
                    ("max_messages", &parsed.max_messages.to_string()),
                ],
            ),
            Some(DialogueEnd::Cancelled) => loc.t("tool.run_dialogue.result.cancelled").to_string(),
            Some(DialogueEnd::Failed { who }) => {
                loc.tf("tool.run_dialogue.result.failed", &[("who", who)])
            }
            None => loc.tf(
                "tool.run_dialogue.result.timeout",
                &[("secs", &limits.dialogue_run_timeout.as_secs().to_string())],
            ),
        };
        // The address is a route only for a caller holding `chat_read`. To one
        // without it, it is a door with no key — and Gemma 4, told only that
        // the scene had ended, staged the identical scene again and again until
        // the round limit: nine times on the live gate, eight on a local run of
        // the same weights (docs/research/e2e-gate-budget.md §7). So it is told
        // what is true instead: the lines stay with the user, and staging the
        // scene again would not hand them over either.
        status.push_str("\n\n");
        status.push_str(&loc.tf(
            if self.transcript_readable {
                "tool.run_dialogue.result.transcript"
            } else {
                "tool.run_dialogue.result.transcript_unreadable"
            },
            &[("address", &crate::features::chat_links::uri(run.id))],
        ));
        CallResult {
            text: status,
            images: Vec::new(),
            subagent: Some(Box::new(run)),
        }
    }

    /// The dialogue's main loop (research §3.3): participant turns in strict
    /// alternation, a director checkpoint every `moderate_every` generated
    /// lines, until the director stops it or the cap fires.
    #[allow(clippy::too_many_arguments)] // one internal seam; a struct would re-group what DialogueState already holds
    async fn dialogue_loop(
        &self,
        st: &mut DialogueState,
        parsed: &crate::features::tools::dialogue::DialogueArgs,
        labels: (&str, &str),
        director_system: &str,
        director_sampling: &SamplingConfig,
        verdict_schemas: &[crate::shared::api::contract::ToolSchema],
        sampling: &SamplingConfig,
        muted: &SamplingConfig,
        cancel: &CancellationToken,
        run: Uuid,
    ) -> DialogueEnd {
        use crate::features::tools::dialogue;
        loop {
            if st.generated >= parsed.max_messages {
                return DialogueEnd::Cap;
            }
            if st.generated >= st.next_checkpoint {
                st.next_checkpoint += parsed.moderate_every;
                match self
                    .dialogue_checkpoint(
                        st,
                        parsed,
                        labels,
                        director_system,
                        director_sampling,
                        verdict_schemas,
                        sampling,
                        muted,
                        cancel,
                        run,
                    )
                    .await
                {
                    Ok(Some((reason, summary))) => {
                        return DialogueEnd::Stopped { reason, summary };
                    }
                    Ok(None) => continue,
                    Err(end) => return end,
                }
            }
            let speaker_a =
                dialogue::next_speaker_a(&st.transcript).unwrap_or(!parsed.opening_by_a);
            let line = match self
                .dialogue_line(
                    st, parsed, labels, speaker_a, None, sampling, muted, cancel, run,
                )
                .await
            {
                Ok(line) => line,
                Err(end) => return end,
            };
            self.progress(TurnProgress::ChildRoundFiled {
                run: st.run_id,
                messages: vec![line.clone()],
            });
            st.transcript.push(line);
            st.generated += 1;
        }
    }

    /// One participant's line: the derived view (research §3.2), one streamed
    /// generation, and the muted re-ask when the reply came back empty — the
    /// all-thinking spiral the probe measured (research §5.1).
    #[allow(clippy::too_many_arguments)]
    async fn dialogue_line(
        &self,
        st: &mut DialogueState,
        parsed: &crate::features::tools::dialogue::DialogueArgs,
        labels: (&str, &str),
        speaker_a: bool,
        one_shot: Option<&str>,
        sampling: &SamplingConfig,
        muted: &SamplingConfig,
        cancel: &CancellationToken,
        run: Uuid,
    ) -> Result<Message, DialogueEnd> {
        use crate::features::tools::dialogue;
        let loc = self.loc;
        let persona = if speaker_a { &parsed.a } else { &parsed.b };
        let notes = if speaker_a { &st.notes_a } else { &st.notes_b };
        let who = if speaker_a { labels.0 } else { labels.1 };
        let (system, messages) = dialogue::participant_view(
            &st.transcript,
            speaker_a,
            &persona.system_message,
            notes,
            one_shot,
            &dialogue::ViewText {
                scene: parsed.scene.as_deref(),
                begins: loc.t("prompt.dialogue.begins"),
                note_prefix: loc.t("prompt.dialogue.note_prefix"),
            },
        );
        let request = |s: SamplingConfig| ChatRequest {
            system: Some(system.clone()),
            messages: messages.clone(),
            sampling: s,
            tools: Vec::new(),
            ..Default::default()
        };
        // The coming stream's side, for the open transcript (stage 2): the
        // line's tokens draw in the speaker's own bubble.
        let role = if speaker_a {
            MessageRole::Assistant
        } else {
            MessageRole::User
        };
        self.progress(TurnProgress::ChildLineStarted {
            run: st.run_id,
            role,
        });
        self.dialogue_chip(
            st.run_id,
            &st.title,
            (st.generated + 1) as u32,
            crate::app::events::RunProgressKind::DialogueLine,
        );
        let mut out = self
            .dialogue_stream(request(sampling.clone()), cancel, st, run, true)
            .await;
        match out.reason {
            FinishReason::Cancelled => return Err(DialogueEnd::Cancelled),
            FinishReason::Error => {
                return Err(DialogueEnd::Failed {
                    who: who.to_string(),
                });
            }
            _ => {}
        }
        if out.text.trim().is_empty() {
            // The whole cap went into reasoning — re-ask once with thinking
            // muted; a second empty reply fails the run honestly. The re-ask
            // is the same line starting over: the open transcript's partial
            // resets with it.
            self.progress(TurnProgress::ChildLineStarted {
                run: st.run_id,
                role,
            });
            out = self
                .dialogue_stream(request(muted.clone()), cancel, st, run, true)
                .await;
            match out.reason {
                FinishReason::Cancelled => return Err(DialogueEnd::Cancelled),
                FinishReason::Error => {
                    return Err(DialogueEnd::Failed {
                        who: who.to_string(),
                    });
                }
                _ => {}
            }
            if out.text.trim().is_empty() {
                return Err(DialogueEnd::Failed {
                    who: who.to_string(),
                });
            }
        }
        let Some(mut m) = finalize_message(
            &out,
            &self.sampling,
            self.shared.engine_mode,
            &self.shared.model_name,
            self.shared.endpoint_sampling_fields.as_deref(),
        ) else {
            return Err(DialogueEnd::Failed {
                who: who.to_string(),
            });
        };
        if !speaker_a {
            // The role-encoded transcript (research §3.5): b's side is `User`.
            m.role = MessageRole::User;
        }
        Ok(m)
    }

    /// One director checkpoint: the incremental script, the verdict request
    /// (thinking muted), and the verdicts applied in call order
    /// (research §3.3–§3.4). `Ok(Some(..))` — the director stopped the
    /// dialogue; `Ok(None)` — it goes on. A reply with no tool call counts as
    /// `continue` — the dialogue proceeds toward its cap rather than stalling.
    #[allow(clippy::too_many_arguments)]
    async fn dialogue_checkpoint(
        &self,
        st: &mut DialogueState,
        parsed: &crate::features::tools::dialogue::DialogueArgs,
        labels: (&str, &str),
        director_system: &str,
        director_sampling: &SamplingConfig,
        verdict_schemas: &[crate::shared::api::contract::ToolSchema],
        sampling: &SamplingConfig,
        muted: &SamplingConfig,
        cancel: &CancellationToken,
        run: Uuid,
    ) -> Result<Option<(String, Option<String>)>, DialogueEnd> {
        use crate::features::tools::dialogue::{self, Verdict};
        let loc = self.loc;
        let user = self.dialogue_script(st, labels);
        st.director_msgs.push(ApiMessage::user(user));
        let request = ChatRequest {
            system: Some(director_system.to_string()),
            messages: st.director_msgs.clone(),
            sampling: director_sampling.clone(),
            tools: verdict_schemas.to_vec(),
            ..Default::default()
        };
        self.dialogue_chip(
            st.run_id,
            &st.title,
            st.generated as u32,
            crate::app::events::RunProgressKind::DialogueDirector,
        );
        let out = self.dialogue_stream(request, cancel, st, run, false).await;
        match out.reason {
            FinishReason::Cancelled => return Err(DialogueEnd::Cancelled),
            FinishReason::Error => {
                return Err(DialogueEnd::Failed {
                    who: loc.t("tool.run_dialogue.director_label").to_string(),
                });
            }
            _ => {}
        }
        // The verdicts stay in the director's own conversation, so it
        // remembers what it already directed (research §3.2) — as its own
        // text turn rather than a tool-call turn with a `tool` result: a
        // template without a tool role renders that result as a second user
        // turn in a row and Gemma 3's refuses the pair
        // (docs/research/dialogue-director-history.md §3.1).
        st.director_msgs
            .push(ApiMessage::assistant(dialogue::verdict_turn(
                &out.text, &out.calls,
            )));
        let (verdicts, _unknown) = dialogue::parse_verdicts(&out.calls);
        for verdict in verdicts {
            match verdict {
                Verdict::Continue => {}
                Verdict::Stop { reason, summary } => {
                    self.dialogue_stop(st, &reason, summary.as_deref());
                    return Ok(Some((reason, summary)));
                }
                Verdict::Note { to_a, to_b, text } => {
                    self.dialogue_note(st, labels, (to_a, to_b), text);
                }
                Verdict::Retry { note } => {
                    self.dialogue_retry(
                        st,
                        parsed,
                        labels,
                        note.as_deref(),
                        sampling,
                        muted,
                        cancel,
                        run,
                    )
                    .await?;
                }
                Verdict::Rewrite { text } => self.dialogue_rewrite(st, labels, text),
            }
        }
        Ok(None)
    }

    /// The incremental script one checkpoint shows the director
    /// (research §3.3): the transcript lines it has not seen yet, each
    /// labelled by its speaker, under the opening or the continuation header.
    /// Advances `rendered` — interventions are excluded, since the director's
    /// own tool-call turns already carry them.
    fn dialogue_script(&self, st: &mut DialogueState, labels: (&str, &str)) -> String {
        let loc = self.loc;
        let new_lines: Vec<String> = st.transcript[st.rendered..]
            .iter()
            .filter(|m| m.role != MessageRole::System)
            .map(|m| {
                let who = if m.role == MessageRole::Assistant {
                    labels.0
                } else {
                    labels.1
                };
                format!("{who}: {}", m.text)
            })
            .collect();
        st.rendered = st.transcript.len();
        let header = if st.director_msgs.is_empty() {
            loc.t("prompt.dialogue.script_opening")
        } else {
            loc.t("prompt.dialogue.script_more")
        };
        format!(
            "{header}\n\n{}\n\n{}",
            new_lines.join("\n\n"),
            loc.t("prompt.dialogue.ask")
        )
    }

    /// The `Stop` verdict's intervention row — the reason, and the director's
    /// closing summary when it wrote one.
    fn dialogue_stop(&self, st: &mut DialogueState, reason: &str, summary: Option<&str>) {
        let loc = self.loc;
        let line = match summary {
            Some(s) => loc.tf(
                "tool.run_dialogue.stop_line_summary",
                &[("reason", reason), ("summary", s)],
            ),
            None => loc.tf("tool.run_dialogue.stop_line", &[("reason", reason)]),
        };
        self.dialogue_intervention(st, line);
    }

    /// The `Note` verdict: a standing direction filed as an intervention row
    /// and appended to each addressed participant's notes — identity stays
    /// with the run from the moment it was issued (research §3.4).
    fn dialogue_note(
        &self,
        st: &mut DialogueState,
        labels: (&str, &str),
        to: (bool, bool),
        text: String,
    ) {
        let loc = self.loc;
        let (to_a, to_b) = to;
        let whom = match to {
            (true, false) => labels.0.to_string(),
            (false, true) => labels.1.to_string(),
            _ => format!("{}, {}", labels.0, labels.1),
        };
        self.dialogue_intervention(
            st,
            loc.tf(
                "tool.run_dialogue.note_line",
                &[("to", &whom), ("text", &text)],
            ),
        );
        if to_a {
            st.notes_a.push(text.clone());
        }
        if to_b {
            st.notes_b.push(text);
        }
    }

    /// The `Retry` verdict: discard the last line and generate it again, with
    /// the director's note as a one-shot instruction. A no-op when there is
    /// nothing generated to retry or the `max_messages` cap leaves no slot for
    /// the regeneration.
    #[allow(clippy::too_many_arguments)]
    async fn dialogue_retry(
        &self,
        st: &mut DialogueState,
        parsed: &crate::features::tools::dialogue::DialogueArgs,
        labels: (&str, &str),
        note: Option<&str>,
        sampling: &SamplingConfig,
        muted: &SamplingConfig,
        cancel: &CancellationToken,
        run: Uuid,
    ) -> Result<(), DialogueEnd> {
        let loc = self.loc;
        // Only a generated line can be retried, and the retry's regeneration
        // spends a `max_messages` slot of its own.
        if st.generated == 0 || st.generated >= parsed.max_messages {
            return Ok(());
        }
        let Some(last) = st
            .transcript
            .iter()
            .rposition(|m| m.role != MessageRole::System)
        else {
            return Ok(());
        };
        let speaker_a = st.transcript[last].role == MessageRole::Assistant;
        let who = if speaker_a { labels.0 } else { labels.1 };
        // A discard cannot be expressed by appending: the open transcript
        // gets the full replacement (stage 2), with the intervention row
        // saying what happened.
        st.transcript.remove(last);
        let line = match note {
            Some(n) => loc.tf(
                "tool.run_dialogue.retry_line_note",
                &[("who", who), ("note", n)],
            ),
            None => loc.tf("tool.run_dialogue.retry_line", &[("who", who)]),
        };
        st.transcript.push(Message::new(MessageRole::System, line));
        st.rendered = st.transcript.len();
        self.progress(TurnProgress::ChildTranscript {
            run: st.run_id,
            messages: st.transcript.clone(),
        });
        let line = self
            .dialogue_line(
                st, parsed, labels, speaker_a, note, sampling, muted, cancel, run,
            )
            .await?;
        self.progress(TurnProgress::ChildRoundFiled {
            run: st.run_id,
            messages: vec![line.clone()],
        });
        st.transcript.push(line);
        st.generated += 1;
        Ok(())
    }

    /// The `Rewrite` verdict: the director's final cut replaces the last
    /// line's words in place. A no-op when there is no line to rewrite.
    fn dialogue_rewrite(&self, st: &mut DialogueState, labels: (&str, &str), text: String) {
        let loc = self.loc;
        let Some(last) = st
            .transcript
            .iter()
            .rposition(|m| m.role != MessageRole::System)
        else {
            return;
        };
        let who = if st.transcript[last].role == MessageRole::Assistant {
            labels.0
        } else {
            labels.1
        };
        let line = loc.tf("tool.run_dialogue.rewrite_line", &[("who", who)]);
        // The final cut replaces the words; the original's thoughts described
        // a line that no longer exists. An in-place edit cannot be expressed
        // by appending: the open transcript gets the full replacement
        // (stage 2).
        st.transcript[last].text = text;
        st.transcript[last].thoughts = None;
        st.transcript.push(Message::new(MessageRole::System, line));
        st.rendered = st.transcript.len();
        self.progress(TurnProgress::ChildTranscript {
            run: st.run_id,
            messages: st.transcript.clone(),
        });
    }

    /// Files one director intervention as a `System` entry of the transcript
    /// (rendered as a note row, research §3.4) and mirrors it live.
    fn dialogue_intervention(&self, st: &mut DialogueState, text: String) {
        let m = Message::new(MessageRole::System, text);
        self.progress(TurnProgress::ChildRoundFiled {
            run: st.run_id,
            messages: vec![m.clone()],
        });
        st.transcript.push(m);
        // The director already knows what it did — its own tool-call turn
        // carries it — so interventions are not re-rendered into the script.
        st.rendered = st.transcript.len();
    }

    /// One streamed dialogue generation through the child sink, with the
    /// run's tokens accounted. `steps` — whether the stream's tokens reach
    /// the open transcript (a participant's line does, stage 2 of the track;
    /// a director checkpoint stays muted — its deliberation is not a line).
    ///
    /// The stream takes a session permit and a pool reservation like every
    /// other (`TurnLoop::stream`, spec §6.3): the scene's "one request in
    /// flight" was an invariant of running *inside* a turn, and a background
    /// scene has no turn to be inside — so the admission guard is what keeps
    /// it (docs/research/background-dialogues.md R3, fork F4). Nothing is
    /// priced at one session with no pool, which is the behaviour every
    /// foreground scene had before.
    async fn dialogue_stream(
        &self,
        request: ChatRequest,
        cancel: &CancellationToken,
        st: &mut DialogueState,
        run: Uuid,
        steps: bool,
    ) -> RoundOutput {
        let sink = RoundSink {
            evt_tx: &self.shared.evt_tx,
            done_tx: &self.shared.done_tx,
            turn: self.shared.id,
            child: Some(run),
            mute_steps: !steps,
            seat: false,
        };
        // Each context is its own conversation, so there is no last-round
        // floor to raise the estimate with — the request is priced as it is.
        let need = self.shared.sessions.price(
            crate::shared::session_budget::Shape::Run,
            estimate_prompt_tokens(&request),
            0,
            request.sampling.max_tokens.map(|m| m as u64),
        );
        let Some(_session) = self.shared.sessions.acquire(need, cancel).await else {
            return cancelled_round();
        };
        let out = stream_round(
            &self.shared.backend,
            request,
            cancel,
            self.shared.id,
            &sink,
            &self.shared.counters,
            st.tokens,
            st.reasoning,
            self.shared.ui_loc,
            self.shared.compaction_enabled,
            false,
            None,
        )
        .await;
        st.tokens += out.tokens;
        st.reasoning += out.reasoning_tokens;
        out
    }
}

/// What one tool call produced for the model: its result text, any images it
/// returned (spec §9.10), and — for `call_subagent` — the run for the record.
/// Every gate and refusal path yields text alone — only a real invocation can
/// produce pixels or a transcript, which is what `From<String>` keeps cheap to express.
struct CallResult {
    text: String,
    images: Vec<crate::features::tools::ToolImage>,
    subagent: Option<Box<SubagentRun>>,
}

impl From<String> for CallResult {
    fn from(text: String) -> Self {
        Self {
            text,
            images: Vec::new(),
            subagent: None,
        }
    }
}

/// The stem every tool image's name is built on.
const TOOL_IMAGE_PREFIX: &str = "tool-image-";

/// Hands out `tool-image-N.<ext>` names, skipping every `N` the chat has already used.
///
/// A tool image is named for the **chat**, not for the call that produced it. Numbered per
/// call, two rounds each returning one chart both produced `tool-image-1.png`, and a name
/// two items share resolves to nothing (`Resolved::Shared`, §12 T2) — so the model naming
/// its own chart in the next call's `files` got a refusal instead of the file, and the
/// round was spent on finding that out.
#[derive(Debug, Default)]
struct ToolImageNames(std::collections::HashSet<u32>);

impl ToolImageNames {
    /// Seeds from the names a chat's images already carry. Anything that is not
    /// `tool-image-<number>.<ext>` claims no number — a user's `chart.png` is not in the
    /// family, and a user's own `tool-image-2.png` is.
    fn seeded<'a>(names: impl Iterator<Item = &'a str>) -> Self {
        Self(names.filter_map(Self::number_of).collect())
    }

    /// `tool-image-7.png` → `7`; any other name → `None`.
    fn number_of(name: &str) -> Option<u32> {
        let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
        stem.strip_prefix(TOOL_IMAGE_PREFIX)?.parse().ok()
    }

    /// The next free name. The number is taken whatever the extension: `tool-image-1.png`
    /// and `tool-image-1.jpg` are two different names to `resolve`, and two names one
    /// digit apart to a reader.
    fn next(&mut self, mime: &str) -> String {
        let mut n = 1;
        while !self.0.insert(n) {
            n += 1;
        }
        format!("{TOOL_IMAGE_PREFIX}{n}.{}", ext_of(mime))
    }
}

/// Decodes, downscales and re-encodes the images a tool returned, on the blocking pool.
///
/// The same preparation a user's `/image attach` gets, for the same reasons (spec §9.10):
/// third-party pixels must not cost more than the user's own, and a provider that takes
/// only png/jpeg must not be handed a webp. An image that fails to decode, or is over
/// `images.max_bytes`, is **dropped** — a half-broken picture is not something the model
/// can act on — as a `None` in its place, so the caller can say which one it was
/// (docs/history/sandbox-file-exchange.md §11 S8).
///
/// Names come from `taken`, which is handed back so the turn keeps them: naming happens
/// **after** the drop, so a result whose first image failed to decode does not hand the
/// second a number the model's own label contradicts.
async fn prepare_tool_images(
    images: Vec<crate::features::tools::ToolImage>,
    cfg: crate::shared::config::ImageSettings,
    mut taken: ToolImageNames,
) -> (
    Vec<Option<crate::entities::message_image::MessageImage>>,
    ToolImageNames,
) {
    if images.is_empty() {
        return (Vec::new(), taken);
    }
    // A task that never came back prepared nothing, and every image is said as dropped.
    let offered = images.len();
    tokio::task::spawn_blocking(move || {
        use base64::Engine as _;
        let b64 = base64::engine::general_purpose::STANDARD;
        let prepared = images
            .into_iter()
            .map(|image| {
                let raw = b64.decode(&image.data).ok()?;
                if raw.len() as u64 > cfg.max_bytes {
                    tracing::warn!(bytes = raw.len(), "tool image over the size cap, dropped");
                    return None;
                }
                let prepared =
                    crate::features::image_prepare::prepare(&raw, cfg.downscale_px).ok()?;
                Some(crate::entities::message_image::MessageImage::new(
                    taken.next(prepared.mime),
                    format!("tool:{}", Uuid::new_v4()),
                    prepared.mime,
                    prepared.width,
                    prepared.height,
                    b64.encode(&prepared.bytes),
                ))
            })
            .collect();
        (prepared, taken)
    })
    .await
    .unwrap_or_else(|_| {
        (
            std::iter::repeat_with(|| None).take(offered).collect(),
            ToolImageNames::default(),
        )
    })
}

/// Appends a note to a tool's result, a blank line after what the tool said.
fn push_note(result: &mut String, note: &str) {
    if !result.is_empty() {
        result.push_str("\n\n");
    }
    result.push_str(note);
}

/// What became of one image a tool offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ImageFate {
    /// It goes to the model with the result.
    Shown,
    /// The engine reports it takes no images, so none of the result's went.
    NoVision,
    /// The preparation dropped it: over `images.max_bytes`, or undecodable.
    Dropped,
}

/// Says what became of each image a call offered, in the result the model reads — the one
/// place that says it, because only the loop knows (spec §9.10).
///
/// An image the tool named on a line of its result (`ToolImage::entry`) is said at the end
/// of that line: " — shown to you below", or not shown and why. The tool used to write
/// "shown" itself, and on an engine without vision the loop's note below then contradicted
/// it in the same result. An image no line names — MCP's — is counted into one note per
/// reason, as before; a shown one needs no note, the image itself follows.
pub(super) fn say_image_fates(
    result: &mut String,
    loc: &crate::shared::i18n::Locale,
    entries: &[Option<String>],
    fates: &[ImageFate],
) {
    let (mut no_vision, mut dropped) = (0usize, 0usize);
    for (entry, fate) in entries.iter().zip(fates) {
        let suffix = match fate {
            ImageFate::Shown => "loop.image_shown",
            ImageFate::NoVision => "loop.image_not_shown_no_vision",
            ImageFate::Dropped => "loop.image_not_shown_dropped",
        };
        if let Some(line) = entry {
            if end_line(result, line, loc.t(suffix)) {
                continue;
            }
            tracing::warn!(line = %line, "a tool image's line is not in its result");
        }
        match fate {
            ImageFate::Shown => {}
            ImageFate::NoVision => no_vision += 1,
            ImageFate::Dropped => dropped += 1,
        }
    }
    for (n, key) in [
        (no_vision, "loop.images_no_vision"),
        (dropped, "loop.images_dropped"),
    ] {
        if n > 0 {
            push_note(result, &loc.tf(key, &[("n", &n.to_string())]));
        }
    }
}

/// Appends `suffix` to the **last** line of `text` that is exactly `line`, and says whether
/// there was one. The last, because a tool lists its files after the console output: code
/// that printed the same words must not have them claimed for its chart.
pub(super) fn end_line(text: &mut String, line: &str, suffix: &str) -> bool {
    let mut start = 0;
    let mut found = None;
    for piece in text.split_inclusive('\n') {
        if piece.strip_suffix('\n').unwrap_or(piece) == line {
            found = Some(start + line.len());
        }
        start += piece.len();
    }
    let Some(end) = found else {
        return false;
    };
    text.insert_str(end, suffix);
    true
}

/// The file extension matching a prepared image's MIME type.
fn ext_of(mime: &str) -> &'static str {
    if mime == "image/jpeg" { "jpg" } else { "png" }
}

/// Rebuilds the turn's attachment snapshot from the `AddAttachment` effects the
/// round produced, applying the same dedupe-by-source rule the orchestrator will
/// apply when it persists them — so what the model can read now and what ends up
/// in the chat file are the same set. Returns the ids it mirrored for the first
/// time, for [`start_attachment_indexes`].
///
/// A no-op in the overwhelming majority of rounds (no such effect), so it checks
/// before rebuilding rather than cloning the list every round.
pub(super) fn sync_attachments(ctx: &mut ToolContext, effects: &[ChatEffect]) -> Vec<Uuid> {
    let added: Vec<&crate::entities::attachment::Attachment> = effects
        .iter()
        .filter_map(|e| match e {
            ChatEffect::AddAttachment(a) => Some(a.as_ref()),
            _ => None,
        })
        .collect();
    if added.is_empty() {
        return Vec::new();
    }
    let mut list: Vec<crate::entities::attachment::Attachment> = ctx.attachments.to_vec();
    let mut fresh = Vec::new();
    for a in added {
        if list.iter().any(|x| x.id == a.id) {
            continue; // already mirrored by an earlier round
        }
        list.retain(|x| x.source != a.source);
        list.push(a.clone());
        fresh.push(a.id);
    }
    ctx.attachments = list.into();
    fresh
}

/// The attachments `attachment_search` can reach: those with an index, and those
/// whose index is being built — the search waits for it (G5 of
/// docs/research/attachment-birth-turn.md). What the pinned block offers search for.
pub(super) fn searchable_ids(
    storage: &crate::shared::storage::Storage,
    board: &crate::features::attachment_index::IndexBoard,
    chat_id: Uuid,
    attachments: &[crate::entities::attachment::Attachment],
) -> Vec<Uuid> {
    let mut ids = storage
        .db()
        .attachment_indexed_ids(chat_id)
        .unwrap_or_default();
    ids.extend(
        attachments
            .iter()
            .filter(|a| board.building(a.id).is_some() && !ids.contains(&a.id))
            .map(|a| a.id)
            .collect::<Vec<_>>(),
    );
    ids
}

/// Starts the search index of each attachment the round just mirrored — at the end
/// of the round that produced it, not when the turn lands, so a search later in the
/// same turn has an index to wait for instead of none at all
/// (docs/research/attachment-birth-turn.md G2). Only a by-reference file is indexed
/// (fork F13: an inline one is in the prompt whole). The board's claim is the only
/// one: a sub-agent's attachment reaches its parent's round end too, and the landing
/// starts only what nobody has.
pub(super) fn start_attachment_indexes(
    ctx: &ToolContext,
    ids: &[Uuid],
    loc: &'static crate::shared::i18n::Locale,
    evt_tx: &UnboundedSender<AppEvent>,
) {
    for a in ctx.attachments.iter().filter(|a| ids.contains(&a.id)) {
        if a.mode != crate::entities::attachment::AttachMode::ByReference
            || !ctx.index_board.begin(a.id, false)
        {
            continue;
        }
        super::attachments::spawn_attachment_index(super::attachments::AttachIndexTask {
            embedder: ctx.embedder.clone(),
            storage: ctx.storage.clone(),
            params: ctx.chunk_params,
            loc,
            evt_tx: evt_tx.clone(),
            board: ctx.index_board.clone(),
            index: super::attachments::AttachIndex {
                chat_id: ctx.chat_id,
                attachment_id: a.id,
                name: a.name.clone(),
                source: a.source.clone(),
                text: a.text.clone(),
            },
        });
    }
}

/// Rebuilds the turn's stored-file snapshot from the `AddChatFile` effects so far, with
/// the rule the landing applies (a name already listed stays as it is) — so the next
/// round's `python_exec` versions its names against the files this turn already made
/// (docs/history/sandbox-file-exchange.md §11 S5). A no-op in a round without such an effect.
pub(super) fn sync_files(ctx: &mut ToolContext, effects: &[ChatEffect]) {
    let added: Vec<&crate::entities::chat_file::ChatFile> = effects
        .iter()
        .filter_map(|e| match e {
            ChatEffect::AddChatFile(f) => Some(f.as_ref()),
            _ => None,
        })
        .collect();
    if added.is_empty() {
        return;
    }
    let mut list: Vec<crate::entities::chat_file::ChatFile> = ctx.files.to_vec();
    for f in added {
        if !list
            .iter()
            .any(|x| crate::entities::chat_file::same_name(&x.name, &f.name))
        {
            list.push(f.clone());
        }
    }
    ctx.files = list.into();
}

/// The feed note for a failed turn.
///
/// One helper for **both** failure paths — the pre-stream `Err` and the in-stream
/// [`ChatChunk::Error`] — so the two can never drift into describing the same
/// condition differently.
///
/// - The conversation outgrew the window: say what to do about it rather than
///   handing back raw provider JSON in a generic wrapper. Which advice depends on
///   the switch — naming `/compact` while compression is off would send the user to
///   a command that refuses (spec §6.7, sub-decision S4).
/// - `partial` — text or "thoughts" already reached the screen, so the reply is a
///   fragment rather than a failure to answer. Saying only "generation error"
///   there leaves the user guessing whether what they can see is the whole
///   answer, which is the defect class this project keeps re-learning
///   (docs/lessons.md §4): name what happened *and* the way to a whole reply.
fn engine_error_note(
    err: &str,
    compaction_enabled: bool,
    partial: bool,
    continuable: bool,
    ui_loc: &'static crate::shared::i18n::Locale,
) -> String {
    ui_loc.tf(
        engine_error_key(err, compaction_enabled, partial, continuable),
        &[("err", err)],
    )
}

/// Which of the five things to tell the user — split out from
/// [`engine_error_note`] so the decision can be tested as a decision, without
/// asserting on localized prose. `continuable` — the mode can resume the kept
/// partial (`/continue`), so the note names the route that picks up where the
/// cut happened rather than only the one that starts over (fork F9).
pub(super) fn engine_error_key(
    err: &str,
    compaction_enabled: bool,
    partial: bool,
    continuable: bool,
) -> &'static str {
    match (
        crate::features::compaction::is_context_overflow(err),
        compaction_enabled,
        partial,
        continuable,
    ) {
        (true, true, _, _) => "ui.err.context_overflow",
        (true, false, _, _) => "ui.err.context_overflow_off",
        (false, _, true, true) => "ui.err.generation_interrupted_continuable",
        (false, _, true, false) => "ui.err.generation_interrupted",
        (false, _, false, _) => "ui.err.generation_failed",
    }
}

/// Streams a single request, relaying `Text`/`Thoughts` to the UI, accumulating
/// tool calls and the token counter. `base_tokens`/`base_reasoning` — tokens/
/// reasoning tokens accumulated by previous rounds; the UI counter grows
/// cumulatively. Returns the accumulated round.
#[allow(clippy::too_many_arguments)]
async fn stream_round(
    backend: &Arc<dyn EngineBackend>,
    request: ChatRequest,
    cancel: &CancellationToken,
    id: Uuid,
    sink: &RoundSink<'_>,
    counters: &TurnCounters,
    own_base_tokens: u64,
    own_base_reasoning: u32,
    ui_loc: &'static crate::shared::i18n::Locale,
    compaction_enabled: bool,
    continuation_supported: bool,
    mut echo: Option<EchoFilter>,
) -> RoundOutput {
    let mut text = String::new();
    let mut thoughts = String::new();
    let mut thinking = ThinkingAccumulator::default();
    let mut text_signature: Option<String> = None;
    let mut acc = ToolCallAccumulator::default();
    let mut reason = FinishReason::Stop;
    // Live count: the number of reply deltas (≈ tokens); each exact `usage`
    // replaces the approximation, and the round's reasoning with it (`0` — the
    // provider doesn't separate them). Kept as the round's share of the turn's
    // counters, which a report may come for on every chunk (`RoundShare`).
    let mut share = RoundShare::default();
    // The exact prompt size, when the server reports one. Deliberately without an
    // estimate fallback — see `RoundOutput::prompt_tokens`.
    let mut usage_prompt: Option<u32> = None;
    // The engine's own clock over the prompt (llama.cpp's `timings`), for
    // the slow-prefill note (docs/research/slow-prefill-detection.md §3.1).
    let mut usage_prefill: Option<crate::shared::api::contract::Prefill> = None;
    // Who served the round, and for how much — a gateway's own two facts.
    let mut round_served: Option<crate::shared::api::contract::Served> = None;
    // The round's cache figures (read, written) — for the log line at its end.
    let mut usage_cache: (Option<u32>, Option<u32>) = (None, None);

    // The reply counter: `context: None` leaves the prior conversation estimate
    // untouched (emitted by start_generation); the exact `context` only comes from the server's usage.
    // Each delta is counted into the turn's total as it arrives; an exact
    // `usage` replaces the round's part of it (see the `Usage` arm).
    let emit_completion = |share: &mut RoundShare| {
        use std::sync::atomic::Ordering::Relaxed;
        share.delta(counters);
        sink.tokens(TokenReport {
            turn_completion: counters.tokens.load(Relaxed),
            own_completion: own_base_tokens + share.count(),
            turn_reasoning: None,
            own_reasoning: None,
            context: None,
            context_exact: false,
            cached: None,
        });
    };

    match backend.chat_stream(request, cancel.clone()).await {
        Ok(mut stream) => {
            while let Some(chunk) = stream.next().await {
                match chunk {
                    ChatChunk::Text(t) => {
                        // A continuation round strips the server's echo of the
                        // prefill: the withheld bytes are already on screen and
                        // in the seed message (research §4d).
                        let visible = strip_echo(echo.as_mut(), t);
                        emit_completion(&mut share);
                        relay_text(visible, &mut text, sink, id);
                    }
                    ChatChunk::Thoughts(t) => {
                        thoughts.push_str(&t);
                        sink.send(AppEvent::Thoughts {
                            generation_id: id,
                            text: t,
                        });
                        emit_completion(&mut share);
                    }
                    // A reference to the reasoning (Anthropic signature / OpenAI
                    // reasoning item) — not shown in the UI, accumulated for resending
                    // on tool use: one entry per reasoning item on Responses (a reply
                    // may carry several), one block on Anthropic (`ThinkingAccumulator`).
                    ChatChunk::ThoughtsSignature(r) => thinking.push(r),
                    // The last one the reply carries is the one it ends on.
                    ChatChunk::TextSignature(s) => text_signature = Some(s),
                    ChatChunk::ToolCall(delta) => acc.push(delta),
                    ChatChunk::Usage(u) => {
                        // The exact count from the server: both the reply and the
                        // conversation (prompt) — replaces the delta-based approximation
                        // and the conversation estimate. Reasoning tokens ("thoughts") —
                        // cumulative across rounds (base + current). A report on
                        // every chunk (Gemini) is a running total, so each one
                        // replaces the round's share rather than adding to it.
                        use std::sync::atomic::Ordering::Relaxed;
                        usage_prompt = Some(u.prompt_tokens);
                        usage_prefill = u.prefill.or(usage_prefill);
                        usage_cache = (u.cached_tokens, u.cache_write_tokens);
                        share.usage(counters, u64::from(u.completion_tokens), u.reasoning_tokens);
                        sink.tokens(TokenReport {
                            turn_completion: counters.tokens.load(Relaxed),
                            own_completion: own_base_tokens + share.count(),
                            turn_reasoning: Some(counters.reasoning.load(Relaxed)),
                            own_reasoning: Some(own_base_reasoning + u.reasoning_tokens),
                            context: Some(u.prompt_tokens as u64),
                            context_exact: true,
                            cached: u.cached_tokens,
                        });
                    }
                    // Recorded on the message, shown nowhere yet
                    // (docs/research/openrouter-mode.md, fork F11).
                    ChatChunk::Served(served) => round_served = Some(served),
                    // The engine is waiting before another attempt (spec §6.8). Not
                    // a failure yet, so nothing is recorded — only shown, and only
                    // while it lasts.
                    ChatChunk::Retry {
                        attempt,
                        max,
                        delay,
                    } => {
                        sink.send(AppEvent::Retrying {
                            generation_id: id,
                            attempt,
                            max,
                            // Rounded up: a chip reading "in 0 s" while it waits
                            // would be its own small lie.
                            delay_secs: delay.as_secs().max(1),
                        });
                    }
                    // A failure that arrived *after* the stream opened. Before this
                    // arm the reply simply stopped — the partial text was kept and
                    // persisted with nothing on screen saying why, so an overloaded
                    // provider looked like a model that had finished talking
                    // (docs/research/cloud-retry-backoff.md §1.2).
                    ChatChunk::Error { message, .. } => {
                        let partial = !text.is_empty() || !thoughts.is_empty();
                        // `/continue` resumes visible text, not a bare thought
                        // (fork F4) — so the note names it only for one.
                        let continuable = continuation_supported && !text.is_empty();
                        sink.send(AppEvent::Error(engine_error_note(
                            &message,
                            compaction_enabled,
                            partial,
                            continuable,
                            ui_loc,
                        )));
                        // The client always yields `Finished(Error)` next; setting the
                        // reason here keeps this correct even if one ever stops.
                        reason = FinishReason::Error;
                    }
                    ChatChunk::Finished(r) => {
                        reason = r;
                        break;
                    }
                }
            }
        }
        Err(err) => {
            let err = err.to_string();
            sink.send(AppEvent::Error(engine_error_note(
                &err,
                compaction_enabled,
                false,
                false,
                ui_loc,
            )));
            reason = FinishReason::Error;
        }
    }

    // One line per round with what the provider reused and wrote: where a
    // prefix broken on the turn's first round shows, which the bar — about the
    // latest round — may not (docs/research/cached-tokens.md, F2). Logged here,
    // once, because a wire can report usage on every chunk (Gemini).
    if let Some(prompt) = usage_prompt {
        tracing::info!(
            generation = %id,
            kind = "turn",
            prompt,
            cached = ?usage_cache.0,
            written = ?usage_cache.1,
            "round usage"
        );
    }

    RoundOutput {
        text,
        thoughts,
        thinking: thinking.finish(),
        text_signature,
        calls: acc.finish(),
        reason,
        tokens: share.reported(),
        prompt_tokens: usage_prompt,
        prefill: usage_prefill,
        reasoning_tokens: share.reasoning,
        served: round_served,
    }
}

/// The continuation echo filter over one text delta ([`stream_round`]'s `Text`
/// arm): with no filter armed the delta passes through whole.
fn strip_echo(echo: Option<&mut EchoFilter>, t: String) -> String {
    match echo {
        Some(f) => f.push(&t),
        None => t,
    }
}

/// Accumulates a visible text delta and relays it to the feed; an empty one (a
/// chunk the echo filter withheld whole) sends nothing.
fn relay_text(visible: String, text: &mut String, sink: &RoundSink<'_>, id: Uuid) {
    if visible.is_empty() {
        return;
    }
    text.push_str(&visible);
    sink.send(AppEvent::Chunk {
        generation_id: id,
        text: visible,
    });
}

/// Client-side estimate of the prompt's token count (the whole conversation) for
/// the live indicator before the server's exact `usage.prompt_tokens` arrives,
/// and for the session budget's reservations (admission-by-budget §4.2).
/// Accounts for the system message, message texts, tool-call arguments in
/// the history, and the tool schemas as the wire sends them — the largest
/// part of a turn's prompt (measured: 24 schemas, 18 116 bytes, about 4270
/// tokens against 85 for the rest of a fresh chat's request —
/// docs/research/roll-usage-calibration.md §2.1), counted as one part at
/// the text's bytes-per-token; the budget's calibration absorbs the
/// difference.
pub(super) fn estimate_prompt_tokens(req: &ChatRequest) -> u64 {
    let tools = (!req.tools.is_empty()).then(|| crate::shared::api::openai::tools_json(&req.tools));
    let mut parts: Vec<&str> = Vec::with_capacity(req.messages.len() + 1);
    for m in &req.messages {
        parts.push(m.content.as_str());
        for tc in &m.tool_calls {
            parts.push(tc.arguments.as_str());
        }
    }
    if let Some(t) = &tools {
        parts.push(t.as_str());
    }
    estimate_prompt(req.system.as_deref(), parts)
}

/// Blends relevant and recent self-notes for relevance-based injection
/// (Tier 2): first the relevant ones (in decreasing order of closeness, up to
/// `n`), then **the freshest observation is guaranteed** (continuity of "what I
/// just noticed") — bumping the last relevant one out if there's no room.
/// Dedup by id. A pure function — testable.
pub(super) fn blend_self_notes(
    relevant: Vec<crate::entities::note::Note>,
    fresh: &[crate::entities::note::Note],
    n: usize,
) -> Vec<crate::entities::note::Note> {
    let mut out: Vec<crate::entities::note::Note> = Vec::new();
    let mut seen: std::collections::HashSet<Uuid> = std::collections::HashSet::new();
    for r in relevant {
        if out.len() >= n {
            break;
        }
        if seen.insert(r.id) {
            out.push(r);
        }
    }
    if let Some(f) = fresh.first()
        && !seen.contains(&f.id)
    {
        if out.len() >= n && !out.is_empty() {
            out.pop();
        }
        out.push(f.clone());
    }
    out
}

/// Gathers observations (self-notes) for injection into the system prompt (Tier 2),
/// and says how they were picked. When the observation nearest `query` (the
/// chat's opening) clears the floor ([`notes::OBSERVATION_LEAD_FLOOR`], read in
/// the embedder's scale), the relevant ones lead and the freshest observation is
/// guaranteed a place ([`blend_self_notes`]); the picks after the lead need not
/// clear it. Otherwise the chat takes the latest ones: under the floor, with no
/// query or no embedder, and with one place, which the guaranteed freshest
/// observation would take anyway. Decided on the opening, so the pick and its
/// header hold from turn to turn (spec §17.4,
/// docs/history/self-model-observations.md §4.4). Empty if injection is
/// disabled. Async (embedding the query) — that's why it's factored out of the
/// sync handler into the generation task. Tested over a temp store +
/// `MockEmbedder`.
///
/// [`notes::OBSERVATION_LEAD_FLOOR`]: crate::features::tools::notes::OBSERVATION_LEAD_FLOOR
pub(super) async fn injection_recent(
    storage: &crate::shared::storage::Storage,
    embedder: &dyn crate::shared::api::Embedder,
    profile_id: Uuid,
    inject_enabled: bool,
    query: &str,
    params: &crate::entities::self_model::SelfModelParams,
) -> (
    Vec<crate::entities::self_model::NarrativeSegment>,
    crate::entities::self_model::ObservationPick,
) {
    use crate::entities::self_model::ObservationPick;
    if !inject_enabled {
        return (Vec::new(), ObservationPick::Latest);
    }
    use crate::features::tools::notes;
    let n = params.narrative_in_prompt;
    let fresh = notes::self_notes_recent(storage, profile_id, params.max_narrative);
    let relevant = if n > 1 {
        notes::self_notes_relevant(storage, embedder, profile_id, query, n).await
    } else {
        Vec::new()
    };
    let floor = storage
        .db()
        .similarity_scale()
        .map(notes::OBSERVATION_LEAD_FLOOR);
    let (picked, pick) = match relevant.first() {
        Some((_, lead)) if *lead >= floor => (
            blend_self_notes(
                relevant.into_iter().map(|(note, _)| note).collect(),
                &fresh,
                n,
            ),
            ObservationPick::Nearest,
        ),
        _ => (fresh, ObservationPick::Latest),
    };
    let segments = picked
        .into_iter()
        .map(|nt| crate::entities::self_model::NarrativeSegment {
            id: nt.id,
            text: nt.content,
            created_at: nt.created_at,
        })
        .collect();
    (segments, pick)
}

/// Appends the companion's notes block to the system prompt
/// (`Profile.companion.notes_in_prompt`, docs/research/companion-platform.md
/// C2 (a)): the notes nearest `query` — the conversation's opening, the same
/// query the observations are picked by — written before the cut, over the
/// floor ([`crate::features::tools::notes::notes_for_prompt`]). Nothing over the
/// floor, no embedder, or no text yet: `system` passes through untouched. Async
/// (embedding the query), so it runs in the generation task; tested over a temp
/// store + `MockEmbedder`.
#[allow(clippy::too_many_arguments)]
pub(super) async fn inject_prompt_notes(
    system: Option<String>,
    storage: &crate::shared::storage::Storage,
    embedder: &dyn crate::shared::api::Embedder,
    profile_id: Uuid,
    query: &str,
    pn: PromptNotes,
    now: chrono::DateTime<chrono::Utc>,
    loc: &crate::shared::i18n::Locale,
) -> Option<String> {
    use crate::features::companion_memory::{NOTES_SHOWN, render_notes};
    let notes = crate::features::tools::notes::notes_for_prompt(
        storage,
        embedder,
        profile_id,
        query,
        pn.cut,
        NOTES_SHOWN,
    )
    .await;
    let picks: Vec<(chrono::DateTime<chrono::Utc>, &str)> = notes
        .iter()
        .map(|n| (n.updated_at, n.content.as_str()))
        .collect();
    let Some(block) = render_notes(&picks, pn.recall, now, loc) else {
        return system;
    };
    Some(match system {
        Some(s) => format!("{s}\n\n{block}"),
        None => block,
    })
}

/// Mixes the "self-model" into the turn's system prompt (SelfModel MVP, see
/// docs/history/self-model-mvp.md): a compact render of the current model (if non-empty) plus,
/// when `maintenance_protocol` is on, a persona-neutral maintenance protocol. Returns
/// the previous `system` unchanged if injection is disabled (the profile hasn't enabled
/// `get_self_model`) or there's nothing to mix in (an empty model and the protocol is off).
/// The protocol is mixed in even for an empty model — to get the model to start maintaining it.
/// A pure function — testable with no engine.
#[allow(clippy::too_many_arguments)]
pub(super) fn inject_self_model(
    system: Option<String>,
    model: Option<&crate::entities::self_model::SelfModel>,
    enabled: bool,
    maintenance_protocol: bool,
    params: &crate::entities::self_model::SelfModelParams,
    now: chrono::DateTime<chrono::Utc>,
    recent: &[crate::entities::self_model::NarrativeSegment],
    pick: crate::entities::self_model::ObservationPick,
    routes: crate::features::tools::self_model::NoteRoutes,
    loc: &crate::shared::i18n::Locale,
) -> Option<String> {
    if !enabled {
        return system;
    }
    // Observations (self-notes) can exist without the model blob — then we render
    // an empty model with observations. `render_for_prompt` returns None only if it's empty
    // both structurally and in observations.
    let empty;
    let m = match model {
        Some(m) => m,
        None => {
            empty = crate::entities::self_model::SelfModel::new(uuid::Uuid::nil());
            &empty
        }
    };
    let block = m.render_for_prompt(
        params.prompt_cap,
        params.narrative_in_prompt,
        now,
        recent,
        pick,
        loc,
    );
    // Gather the parts to mix in: the model render (if any) + the protocol (if enabled).
    let mut parts: Vec<String> = Vec::new();
    if let Some(b) = block {
        parts.push(b);
    }
    if maintenance_protocol {
        // The maintenance protocol is assembled from the shared POLICY_CORE (stage 6) — the same
        // rules as the background auto-reflection.
        parts.push(crate::features::tools::self_model::maintenance_protocol(
            loc, routes,
        ));
        // A data-aware note: if the self-description has grown past its target —
        // a concrete hint to shorten it (the static protocol becomes specific once
        // the summary is actually bloated). See docs/summary-as-snapshot.md (stage 2).
        if let Some(hint) = m.summary_fill_hint(params.summary_target_chars, loc) {
            parts.push(format!("({hint})"));
        }
    }
    if parts.is_empty() {
        return system; // nothing to mix in
    }
    let inject = parts.join("\n\n");
    Some(match system {
        Some(s) => format!("{s}\n\n{inject}"),
        None => inject,
    })
}

/// A domain tool message (role `Tool`) tied to the call.
fn tool_message(call: &ApiToolCall, result: String) -> Message {
    let mut m = Message::new(MessageRole::Tool, result);
    m.tool_call_id = Some(call.id.clone());
    m.tool_name = Some(call.name.clone());
    m
}

/// The turn's final assistant message (if there's text/thoughts) with a metadata
/// snapshot: the engine mode, model name, and sampling, **pared down to the fields
/// available in that mode** (the engine wouldn't accept an unavailable field — spec §8.3).
/// The round's finish reason is recorded too (`MessageFinish`, spec §6.4) — it is
/// what lets `/continue` tell an interrupted reply from a completed one.
fn finalize_message(
    out: &RoundOutput,
    sampling: &SamplingConfig,
    mode: ServerMode,
    model: &Option<String>,
    endpoint_fields: Option<&[String]>,
) -> Option<Message> {
    if out.text.is_empty() && out.thoughts.is_empty() {
        return None;
    }
    let mut m = Message::assistant(out.text.clone());
    if !out.thoughts.is_empty() {
        m.thoughts = Some(out.thoughts.clone());
    }
    m.thought_signature = out.text_signature.clone();
    m.metadata = Some(MessageMetadata {
        // G3(ii): the snapshot records what was *applied*, so it must not name a
        // field the endpoint drops — that is the same lie as the settings screen
        // showing it, and this is the copy that survives into the chat file
        // (docs/history/gateway-capabilities.md §4).
        sampling: sampling.retain_supported(mode.cloud_provider(), endpoint_fields),
        mode,
        model: model.clone(),
        provider: out.served.as_ref().and_then(|s| s.provider.clone()),
        cost_nanos: out.served.as_ref().and_then(|s| s.cost_nanos),
        finish: Some(match out.reason {
            FinishReason::Length => MessageFinish::Length,
            FinishReason::Cancelled => MessageFinish::Cancelled,
            FinishReason::Error => MessageFinish::Error,
            // `ToolCalls` reaches here only with an empty call list (a claim
            // with nothing behind it) — the round ended like a plain stop.
            // `Filtered` is stored as a stop too: `/continue` refuses it, which is
            // right, since resuming meets the same filter, and a value of its own
            // would be a chat-format change for a record nothing reads
            // (docs/research/content-filter-finish.md, fork C2).
            FinishReason::Stop | FinishReason::ToolCalls | FinishReason::Filtered => {
                MessageFinish::Stop
            }
        }),
    });
    Some(m)
}

/// Folds the continuation round's first assistant message into the seed
/// message it continues, in place (`/continue`, fork F8): the text is appended
/// byte-exactly — the seam is the model's own, already echo-stripped — the
/// thoughts are joined, tool calls extend, and the metadata becomes the
/// round's, except the model name, which stays the seed's unless the
/// continuation outgrew what it continued (fork F7). The message keeps its id
/// and timestamp: it is the same reply, finished later.
pub(super) fn merge_continuation(seed: &mut Message, round: Message) {
    let seed_len = seed.text.len();
    seed.text.push_str(&round.text);
    if let Some(t) = round.thoughts {
        match &mut seed.thoughts {
            Some(existing) => {
                existing.push_str("\n\n");
                existing.push_str(&t);
            }
            None => seed.thoughts = Some(t),
        }
    }
    seed.tool_calls.extend(round.tool_calls);
    // The reply now ends on the round, and so does its signature.
    if round.thought_signature.is_some() {
        seed.thought_signature = round.thought_signature;
    }
    let kept_model = seed.metadata.as_ref().and_then(|md| md.model.clone());
    let outgrown = round.text.len() > seed_len;
    if let Some(mut md) = round.metadata {
        if !outgrown && kept_model.is_some() {
            md.model = kept_model;
        }
        seed.metadata = Some(md);
    }
}

/// A round that never streamed: cancelled while waiting for a session, or for
/// room in the pool (`SessionBudget::acquire`). Nothing was produced, nothing
/// was counted, and the loop lands what it already has.
fn cancelled_round() -> RoundOutput {
    RoundOutput {
        text: String::new(),
        thoughts: String::new(),
        thinking: Vec::new(),
        text_signature: None,
        calls: Vec::new(),
        reason: FinishReason::Cancelled,
        tokens: 0,
        prompt_tokens: None,
        prefill: None,
        reasoning_tokens: 0,
        served: None,
    }
}

#[cfg(test)]
mod session_tests {
    use super::*;

    /// The round a loop lands when cancelled before it could stream: nothing
    /// produced, nothing counted (the budget's own waits are tested with it,
    /// `shared::session_budget`).
    #[test]
    fn a_round_cancelled_while_waiting_is_empty() {
        let round = cancelled_round();
        assert_eq!(round.reason, FinishReason::Cancelled);
        assert_eq!((round.tokens, round.prompt_tokens), (0, None));
        assert!(round.text.is_empty() && round.calls.is_empty());
    }
}

#[cfg(test)]
mod brief_tests {
    use super::*;

    fn en() -> &'static crate::shared::i18n::Locale {
        crate::shared::i18n::locale(crate::shared::i18n::Lang::En)
    }

    /// The lines of a brief under its header.
    fn lines(brief: &str) -> Vec<&str> {
        brief.lines().skip(1).filter(|l| !l.is_empty()).collect()
    }

    /// Every recent turn is in the brief, oldest first, each under its role;
    /// what is neither the person's nor the assistant's, and a blank turn, are
    /// left out. Found untested by a mutant that ended the tail after one line
    /// (docs/research/cargo-mutants.md §5.2).
    #[test]
    fn the_brief_holds_the_recent_turns_in_their_order() {
        let messages = [
            ApiMessage::user("first"),
            ApiMessage::assistant("second"),
            ApiMessage::tool("call-1", "a tool's result"),
            ApiMessage::assistant("   "),
            ApiMessage::user("third"),
        ];
        let brief = conversation_brief(None, &messages, en());
        assert_eq!(
            lines(&brief),
            ["User: first", "Assistant: second", "User: third"],
            "{brief}"
        );
        assert!(
            brief.starts_with(en().t("prompt.dialogue.brief")),
            "{brief}"
        );
    }

    /// The tail is the most recent turns that fit the budget of 4000 bytes: an
    /// older turn that would pass it is where the brief begins.
    #[test]
    fn the_brief_begins_where_its_budget_ends() {
        let turn = |c: char| c.to_string().repeat(1500);
        let messages = [
            ApiMessage::user(turn('a')),
            ApiMessage::assistant(turn('b')),
            ApiMessage::user(turn('c')),
        ];
        let brief = conversation_brief(None, &messages, en());
        let kept = lines(&brief);
        assert_eq!(
            kept.len(),
            2,
            "two turns fit 4000 bytes, the third does not"
        );
        assert!(kept[0].starts_with("Assistant: bbb") && kept[1].starts_with("User: ccc"));
    }

    /// One turn longer than the whole budget is still told, whole, and nothing
    /// older rides along with it.
    #[test]
    fn a_turn_longer_than_the_budget_is_the_whole_brief() {
        let messages = [
            ApiMessage::user("older"),
            ApiMessage::assistant("z".repeat(5000)),
        ];
        let brief = conversation_brief(None, &messages, en());
        let kept = lines(&brief);
        assert_eq!(kept.len(), 1, "{}", kept.len());
        assert_eq!(kept[0].len(), "Assistant: ".len() + 5000);
    }

    /// The rolling summary comes first, the tail after it; with neither there is
    /// no brief at all, not a header over nothing.
    #[test]
    fn the_summary_leads_and_an_empty_chat_has_no_brief() {
        let brief = conversation_brief(
            Some("  the story so far  "),
            &[ApiMessage::user("hi")],
            en(),
        );
        let body: Vec<&str> = brief.lines().skip(1).collect();
        assert_eq!(body, ["the story so far", "", "User: hi"], "{brief}");
        assert_eq!(conversation_brief(Some("  "), &[], en()), "");
        assert_eq!(
            conversation_brief(None, &[ApiMessage::assistant("")], en()),
            ""
        );
    }
}
