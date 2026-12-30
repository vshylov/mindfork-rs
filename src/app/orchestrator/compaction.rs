//! Conversation history compression: folding the older part of a chat into a
//! rolling summary so it keeps fitting the model's context window (spec §6.7,
//! docs/research/history-compression.md).
//!
//! The shape is `title.rs`'s, not `tool_loop.rs`'s: one independent single-turn
//! request with no history and no tools, whose **text** comes back through a
//! typed channel. A `SilentLoop` cannot be used here — its done channel carries
//! only `Result<(), String>`, and a summary is precisely the text.
//!
//! What compression never does is edit `chat.messages`. Only what a *request*
//! carries changes ([`Chat::compaction_view`](crate::entities::chat::Chat::compaction_view)),
//! so the feed, search, export, TTS and the reflection watermark all keep seeing
//! the whole conversation.

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use tokio::sync::mpsc::UnboundedSender;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::app::events::{AppEvent, BackgroundKind};
use crate::entities::chat::Compaction;
use crate::entities::sampling::{ReasoningEffort, SamplingConfig};
use crate::features::compaction::{
    build_compaction_digest, plan_cut, roll_user_message, summary_system_message,
};
use crate::shared::api::{ApiMessage, ChatChunk, ChatRequest, EngineBackend, Reuse, ServerKind};
use crate::shared::config::ServerMode;
use crate::shared::session_budget::SILENT_YIELDS_MAX;

use super::background::BgOutcome;

use super::Orchestrator;
use super::generation::TurnUsage;
use super::prompt_cut::{PromptAnchor, PromptCut};
use super::title::salvage_title_source;

/// A safety net **well above** the stated word limit, not the budget itself.
/// Measured (§9a of the research): a bare `max_tokens` cap does not shorten a
/// summary, it truncates one mid-sentence — the real limit is the word count
/// stated inside the prompt. This only stops a runaway.
const COMPACT_MAX_TOKENS: usize = 2048;

/// The time limit for one roll. Generous for the same reason as auto-title:
/// a model with thinking baked into its template may reason for a while first.
const COMPACT_TIMEOUT: Duration = Duration::from_secs(180);

/// The result of one summarization roll (an internal channel).
pub(super) struct CompactResult {
    pub(super) chat_id: Uuid,
    /// The cut this roll was planned against. Re-validated on arrival: the user
    /// can edit history (`Ctrl+E`/`Ctrl+R`) while the roll is in flight.
    pub(super) boundary_id: Uuid,
    /// 1 for the first compaction of a chat, +1 per roll after that.
    pub(super) rolls: u32,
    /// Who asked — a failure is reported differently (see [`CompactOrigin`]).
    pub(super) origin: CompactOrigin,
    /// The summary text, or how the roll ended short of one.
    pub(super) text: Result<String, CompactEnd>,
    /// The roll's prompt as the engine timed it (llama.cpp only; `None`
    /// elsewhere, and on a stream that ended short — the usage chunk is the
    /// stream's last). The session's coldest prompt, offered to the
    /// slow-prefill rule at the landing (docs/research/roll-timings.md §3).
    pub(super) prefill: Option<crate::shared::api::contract::Prefill>,
}

/// How a roll ended short of a summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CompactEnd {
    /// An error or the timeout, worded for the user.
    Failed(String),
    /// Stopped by the app's own token — the tasks screen's `F6`, or `Quit`
    /// (docs/research/stop-silent-task.md §3.3): nothing was folded.
    Cancelled,
}

/// What started a roll. The two differ **only** in how a failure is reported
/// (sub-decision S6): a command the user just typed is owed an answer straight
/// away, while a silent background run belongs in the failure streak the
/// background-slot machinery already provides — alerting once at the third
/// consecutive failure instead of on every one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CompactOrigin {
    /// `/compact`.
    Manual,
    /// The threshold was crossed at the end of a turn.
    Auto,
}

/// What a roll is about to do, decided **without** touching the engine.
///
/// The seam exists so the two entry points can share the planning while
/// answering differently: `/compact` turns a `None` into "nothing to compress
/// yet", the automatic trigger just stays quiet — and a test can assert on the
/// plan instead of inferring it from what a roll happened to send.
pub(super) struct RollPlan {
    /// Index of the first message that stays verbatim: `messages[..cut]` is what
    /// this roll folds in. Always a `User` message (see `plan_cut`).
    cut: usize,
    boundary_id: Uuid,
    rolls: u32,
    request: ChatRequest,
}

/// Where the context window comes from and what has been learned about it.
///
/// Only the *discovered* half needs state: an explicit setting and a managed
/// server's `-c` are read straight from the config every time. The engine is
/// asked once per applied engine (`invalidate` on a settings change and on a
/// readiness flip, so a server that came up late is re-asked), never per turn.
/// What one background question about the engine brings back. Both answers ride
/// one landing because they are one round trip's worth of asking: a gateway would
/// otherwise be asked twice for the same thing, by two tasks racing to fill two
/// memos (docs/history/gateway-capabilities.md §3).
#[derive(Default)]
pub(super) struct EngineFacts {
    /// llama.cpp's `/props` window.
    pub(super) budget: Option<u32>,
    /// The endpoint's catalogue entry for the configured model.
    pub(super) caps: Option<crate::shared::api::contract::ModelCapabilities>,
    /// Which local server answered, for an external one — what the notes about
    /// its window name (docs/research/local-servers.md F1).
    pub(super) server: ServerKind,
}

#[derive(Default)]
pub(super) struct ContextDiscovery {
    /// Bumped by [`Self::invalidate`]. An answer that arrives for an older epoch
    /// is dropped: switching from a local 8k model to a cloud one mid-flight must
    /// not leave the cloud measured against the local window.
    epoch: u64,
    /// A question is in flight — don't ask again.
    pending: bool,
    /// An answer arrived for the current epoch (possibly "cannot say").
    answered: bool,
    /// The window the engine reported, in tokens (llama.cpp's `/props`).
    known: Option<u32>,
    /// What the endpoint's catalogue said about the configured model, when it
    /// said anything: the window it publishes and the sampling fields it takes.
    /// Learned by the same background question, in the same epoch — one fetch,
    /// one landing (docs/history/gateway-capabilities.md §3).
    caps: Option<crate::shared::api::contract::ModelCapabilities>,
    /// Which local server the external engine is — `Other` until it answers,
    /// and for every engine that is not Ollama or LM Studio.
    server: ServerKind,
    /// The question was asked once more after a turn, because nothing had
    /// answered it when the engine was applied — once per engine
    /// (docs/research/ollama-window.md F1).
    asked_after_turn: bool,
    /// Each chat's last request beside the size the server reported for it —
    /// what its next turn is bounded by (docs/research/prompt-cut-detection.md
    /// §3.1). A size belongs to the engine that measured it, so it is forgotten
    /// with the rest.
    anchors: std::collections::HashMap<Uuid, PromptAnchor>,
}

impl ContextDiscovery {
    /// Forgets what was learned: the engine changed, or its readiness flipped and
    /// a server that could not answer before may answer now.
    pub(super) fn invalidate(&mut self) {
        self.epoch += 1;
        self.pending = false;
        self.answered = false;
        self.known = None;
        self.caps = None;
        self.server = ServerKind::Other;
        self.asked_after_turn = false;
        self.anchors.clear();
    }

    /// The chat's last request with its size, and the engine generation the
    /// turn's own must come back under to be kept.
    pub(super) fn anchor_for(&self, chat: Uuid) -> (u64, Option<PromptAnchor>) {
        (self.epoch, self.anchors.get(&chat).cloned())
    }

    /// Keeps a turn's last request for the chat's next turn — unless the engine
    /// changed while the turn ran, and its size measured another one.
    pub(super) fn keep_anchor(&mut self, epoch: u64, chat: Uuid, anchor: PromptAnchor) {
        if epoch == self.epoch {
            self.anchors.insert(chat, anchor);
        }
    }

    /// The engine generation a pending answer would have to match.
    #[cfg(test)]
    pub(super) fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Whether a question is in flight — what an eager re-ask leaves behind.
    #[cfg(test)]
    pub(super) fn pending(&self) -> bool {
        self.pending
    }

    /// Which local server answered — what the notes' texts are chosen by.
    #[cfg(test)]
    pub(super) fn server(&self) -> ServerKind {
        self.server
    }

    /// Sets the server a note is about, for a test that is about one without
    /// running the background question.
    #[cfg(test)]
    pub(super) fn set_server(&mut self, server: ServerKind) {
        self.server = server;
    }

    /// Would this answer change what the endpoint offers? Asked before
    /// [`Self::apply`] so a landing that says the same thing (a re-ask after a
    /// readiness flip) does not rebuild the tool registry for nothing.
    fn caps_differ(&self, facts: &EngineFacts) -> bool {
        let published = |c: Option<&crate::shared::api::contract::ModelCapabilities>| {
            c.and_then(|c| c.sampling_fields.clone())
        };
        published(facts.caps.as_ref()) != published(self.caps.as_ref())
    }

    /// Applies an answer if it belongs to the current engine, and says whether
    /// it did.
    fn apply(&mut self, epoch: u64, facts: EngineFacts) -> bool {
        if epoch != self.epoch {
            return false;
        }
        self.pending = false;
        self.answered = true;
        self.known = facts.budget;
        self.caps = facts.caps;
        self.server = facts.server;
        true
    }
}

impl Orchestrator {
    /// `/compact`: fold everything older than the verbatim tail into the rolling
    /// summary. Runs in the background; the result lands in
    /// [`Orchestrator::handle_compact_result`].
    ///
    /// Every refusal is answered, never silent — the user typed a command and is
    /// owed an outcome.
    pub(super) fn handle_compact(&mut self) {
        let ui = self.ui_locale();
        // F10: off means inert. Not even a stored summary is consulted, and the
        // command says where the switch is rather than just declining.
        if !self.config.compaction.enabled {
            let _ = self
                .evt_tx
                .send(AppEvent::Notice(ui.t("ui.compact.disabled").into()));
            return;
        }
        if self.bg_running(BackgroundKind::Compaction) {
            let _ = self
                .evt_tx
                .send(AppEvent::Notice(ui.t("ui.compact.busy").into()));
            return;
        }
        let Some(chat) = self.chats.iter().find(|c| Some(c.id) == self.active_id) else {
            return;
        };
        let chat_id = chat.id;
        let Some(plan) = self.plan_roll(chat) else {
            let _ = self
                .evt_tx
                .send(AppEvent::Notice(ui.t("ui.compact.nothing").into()));
            return;
        };
        if let Err(msg) = self.spawn_roll(chat_id, plan, CompactOrigin::Manual) {
            let _ = self.evt_tx.send(AppEvent::Error(msg));
        }
    }

    /// Compacts on its own once the conversation approaches the model's context
    /// window (spec §6.7, fork F4a). Called at the end of a turn, next to the
    /// other background triggers.
    ///
    /// Runs on **the chat whose turn just finished**, not "the active one": they
    /// are the same today (one generation at a time), and reading the turn's own
    /// id is what stays correct if that ever stops being true (S7).
    ///
    /// Says whether a fold is under way for the chat once it returns — the
    /// cut-prompt note tells the user to ask again after it lands only then.
    pub(super) fn maybe_auto_compact(&mut self, chat_id: Uuid, usage: Option<TurnUsage>) -> bool {
        let (enabled, threshold_pct) = {
            let cfg = &self.config.compaction;
            (cfg.enabled, cfg.threshold_pct)
        };
        if !enabled || threshold_pct == 0 {
            return false;
        }
        // S2: the exact figure or nothing. The byte estimate's error changes sign
        // by content type (§9a M9), so it would fire late on exactly the
        // tool-heavy chats that overflow first — a fallback worse than silence.
        let Some(usage) = usage else { return false };
        let budget = self.context_budget();
        // A request the server cut in silence was over its window, whatever the
        // window is and whatever the cut figure says — so the turn is over the
        // threshold even with no window known (Ollama's, before `/api/ps` has
        // it). No estimate is read as a size: the cut is a fact its bound
        // established, and the fold's size is `tail_tokens`
        // (docs/research/prompt-cut-detection.md §4).
        let over = usage.cut.is_some()
            || budget.is_some_and(|budget| {
                // The reply reserve lives in the headroom the percentage leaves,
                // not in a knob of its own (S5).
                let threshold = budget.saturating_mul(threshold_pct as u64) / 100;
                usage.next_prompt_estimate() >= threshold
            });
        if !over {
            return false;
        }
        // One at a time — the same gate as the other background tasks. A roll
        // already running will move the boundary anyway.
        if self.bg_running(BackgroundKind::Compaction) {
            return true;
        }
        let Some(chat) = self.chats.iter().find(|c| c.id == chat_id) else {
            return false;
        };
        let Some(plan) = self.plan_roll(chat) else {
            // Nothing left to fold: the tail alone already fills the window. Only
            // the read-back tools (stage 3) or a bigger `-c` help here, and both
            // are the user's move — saying it every turn would be nagging, so an
            // external server is told once per session (F3 below). Not in a turn
            // the server cut: its figure is the cut one, and the cut's own note
            // names the same setting.
            tracing::debug!(chat = %chat_id, "over the compaction threshold with nothing left to fold");
            if let (None, Some(budget)) = (usage.cut, budget) {
                self.note_window_too_small(usage.next_prompt_estimate(), budget);
            }
            return false;
        };
        let folded = plan.cut;
        if let Err(reason) = self.spawn_roll(chat_id, plan, CompactOrigin::Auto) {
            // The server not being ready is not a compaction failure — the turn
            // that just ended used it, so this is a transient state and the next
            // turn will try again. It must not spend a strike.
            tracing::debug!(chat = %chat_id, %reason, "auto-compaction deferred");
            return false;
        }
        tracing::info!(
            chat = %chat_id,
            prompt = usage.prompt_tokens,
            budget = ?budget,
            cut = usage.cut.is_some(),
            folded,
            "auto-compaction started"
        );
        true
    }

    /// The context window to measure against, in tokens, or `None` when nothing
    /// can say what it is (then the automatic trigger stays inactive — spec §6.7).
    ///
    /// Order: an explicit setting → a managed server's `-c` (that number *is*
    /// what the child was launched with, and needs no network) → what the engine
    /// itself reports. The last one is asked in the background, so the first turn
    /// after a (re)connect kicks the question off and returns `None`; by the time
    /// a real conversation approaches its window the answer is long since in.
    pub(super) fn context_budget(&mut self) -> Option<u64> {
        if let Some(explicit) = self.config.compaction.context_tokens.filter(|&n| n > 0) {
            return Some(explicit as u64);
        }
        if self.config.engine.mode == ServerMode::Managed {
            let ctx = self.config.engine.managed.context_size;
            return (ctx > 0).then_some(ctx as u64);
        }
        if let Some(known) = self.context.known {
            return Some(known as u64);
        }
        // Last: what the endpoint's catalogue publishes for the configured model
        // — the only source a gateway has, since it serves no `/props`
        // (docs/history/gateway-capabilities.md §1). After `/props` rather than before,
        // because a running server's own report beats a catalogue's description
        // of the model it is running.
        if let Some(published) = self
            .context
            .caps
            .as_ref()
            .and_then(|c| c.context_length)
            .filter(|&n| n > 0)
        {
            return Some(published as u64);
        }
        if !self.context.answered && !self.context.pending {
            self.ask_engine_for_budget();
        }
        None
    }

    /// The sampling fields the endpoint published for the configured model, when
    /// it published any — what narrows the settings screen, the `set_sampling`
    /// schema and the metadata snapshot (spec §8, docs/history/gateway-capabilities.md).
    /// `None` on silence, which is every local server and every cloud.
    pub(super) fn endpoint_sampling_fields(&self) -> Option<std::sync::Arc<[String]>> {
        self.context
            .caps
            .as_ref()
            .and_then(|c| c.sampling_fields.clone())
    }

    /// Whether the endpoint's catalogue answered for the configured model — the
    /// positive sign of a gateway, since a llama.cpp publishes neither key
    /// (docs/history/gateway-images-and-continue.md §2). `false` on silence, which keeps
    /// every capability that reads it exactly as it shipped.
    pub(super) fn endpoint_catalogued(&self) -> bool {
        self.context.caps.is_some()
    }

    /// The engine changed or its readiness flipped: forget what was learned and
    /// ask again **now**, rather than at the first turn. A capability read before
    /// any turn runs — `/continue` as the first command after a restart, which is
    /// that command's main case — would otherwise meet an unanswered question and
    /// fall back to the behaviour a gateway does not have
    /// (docs/history/gateway-images-and-continue.md §4, H2). The same rule
    /// [`Self::refresh_model_name`] already follows for the model's name.
    pub(super) fn refresh_engine_facts(&mut self) {
        self.context.invalidate();
        // Another engine may take images: a chat whose images are left out again is told
        // again (docs/research/history-images-no-vision.md, W1(a)).
        self.images_withheld_noted.clear();
        self.ask_engine_for_budget();
    }

    /// Asks the engine for its window once more after a turn it served, when
    /// nothing said what the window is when the engine was applied
    /// (docs/research/ollama-window.md F1). Ollama lists the window only for a
    /// model it has loaded, and it loads on the first request — so the turn that
    /// just ended is what made the answer possible, and the window it reports is
    /// the one mindfork's own requests run in. Once per engine: a server that
    /// cannot say at all (vLLM, LM Studio) is asked one time more, not every turn.
    pub(super) fn ask_window_after_turn(&mut self) {
        if self.config.engine.mode != ServerMode::External {
            return;
        }
        // A typed window wins over anything the engine could say.
        if self.config.compaction.context_tokens.is_some_and(|n| n > 0) {
            return;
        }
        let ctx = &self.context;
        let said =
            ctx.known.is_some() || ctx.caps.as_ref().and_then(|c| c.context_length).is_some();
        if !ctx.answered || ctx.pending || ctx.asked_after_turn || said {
            return;
        }
        self.context.asked_after_turn = true;
        self.ask_engine_for_budget();
    }

    /// A turn ended over the compaction threshold with nothing earlier to fold:
    /// the window is too small for the conversation itself — Ollama's default of
    /// 4096 tokens against a first turn of about 3500
    /// (docs/research/ollama-window.md F3). Said once per server session, and only
    /// of an external server: its window is a setting of the server's own, and a
    /// server that runs out of it may cut the prompt in silence, as Ollama does.
    fn note_window_too_small(&mut self, prompt: u64, window: u64) {
        if self.config.engine.mode != ServerMode::External {
            return;
        }
        if !self.engines.claim_window_note() {
            return;
        }
        let prompt = prompt.to_string();
        let window = window.to_string();
        let mut args = vec![("prompt", prompt.as_str()), ("window", window.as_str())];
        let key = self.for_server(
            [
                "ui.notice.window_too_small.ollama",
                "ui.notice.window_too_small.lm_studio",
                "ui.notice.window_too_small.other",
            ],
            &mut args,
        );
        let text = self.ui_locale().tf(key, &args);
        let _ = self.evt_tx.send(crate::app::events::AppEvent::Notice(text));
    }

    /// The text of a note about the server's window, for the server it is
    /// about (docs/research/local-servers.md F1): each names that server's own
    /// setting, and what its silent cut loses. `keys` is Ollama's, LM Studio's,
    /// and the one for any other server, in that order. LM Studio's names the
    /// configured model in the `lms load` line, so its text alone takes the
    /// `{model}` argument — `tf` refuses one its template does not use.
    fn for_server<'a>(
        &'a self,
        keys: [&'static str; 3],
        args: &mut Vec<(&str, &'a str)>,
    ) -> &'static str {
        let [ollama, lm_studio, other] = keys;
        match self.context.server {
            ServerKind::Ollama => ollama,
            ServerKind::LmStudio => {
                let model = self.config.engine.external.model_name.as_deref();
                args.push(("model", model.unwrap_or("<model>")));
                lm_studio
            }
            ServerKind::Other => other,
        }
    }

    /// The server cut a request of the turn to fit its window and said nothing
    /// (docs/research/prompt-cut-detection.md): the reply was made without part
    /// of the conversation. Said once per server session, like the window note
    /// (F2) — a window too small for the conversation cuts every turn — and only
    /// of an external server, the only kind it is told of. With a fold under
    /// way the note says to ask again once it lands; without one, what raises
    /// the window.
    pub(super) fn note_prompt_cut(&mut self, cut: PromptCut, folding: bool) {
        if self.config.engine.mode != ServerMode::External {
            return;
        }
        if !self.engines.claim_cut_note() {
            return;
        }
        let keys = if folding {
            [
                "ui.notice.prompt_cut_folding.ollama",
                "ui.notice.prompt_cut_folding.lm_studio",
                "ui.notice.prompt_cut_folding.other",
            ]
        } else {
            [
                "ui.notice.prompt_cut.ollama",
                "ui.notice.prompt_cut.lm_studio",
                "ui.notice.prompt_cut.other",
            ]
        };
        let processed = cut.processed.to_string();
        let held = cut.held.to_string();
        let mut args = vec![("processed", processed.as_str()), ("held", held.as_str())];
        let key = self.for_server(keys, &mut args);
        let text = self.ui_locale().tf(key, &args);
        let _ = self.evt_tx.send(AppEvent::Notice(text));
    }

    /// Asks the engine what its window is, in the background (S1).
    fn ask_engine_for_budget(&mut self) {
        // Deliberately `backend()` rather than `backend_if_ready`: a server that
        // is still loading answers `/props` perfectly well, and gating on
        // readiness would only postpone the question for no gain.
        let Some(backend) = self.engines.backend.clone() else {
            return;
        };
        self.context.pending = true;
        let epoch = self.context.epoch;
        let tx = self.budget_tx.clone();
        // Only an external server is one of the local servers the app knows by
        // name; a managed llama-server would answer two `404`s for nothing.
        let external = self.config.engine.mode == ServerMode::External;
        tokio::spawn(async move {
            // The questions, one task: see `EngineFacts`.
            let facts = EngineFacts {
                budget: backend.context_budget().await,
                caps: backend.model_capabilities().await,
                server: if external {
                    backend.server_kind().await
                } else {
                    ServerKind::Other
                },
            };
            let _ = tx.send((epoch, facts));
        });
    }

    /// Records what the engine answered about its context window.
    pub(super) fn handle_budget_result(&mut self, epoch: u64, facts: EngineFacts) {
        if let Some(n) = facts.budget {
            tracing::info!(context_budget = n, server = ?facts.server, "engine reported its context window");
        }
        if let Some(caps) = &facts.caps {
            tracing::info!(
                context_length = ?caps.context_length,
                sampling_fields = caps.sampling_fields.as_ref().map_or(0, |f| f.len()),
                "the endpoint's catalogue answered for the configured model"
            );
        }
        let fields = facts.caps.as_ref().and_then(|c| c.sampling_fields.clone());
        let narrowed = self.context.caps_differ(&facts);
        // An answer of an engine that is gone is dropped whole. Its list used to
        // reach the screens all the same — sent before the epoch was looked at —
        // and since every applied change asks again, the slower of two engines
        // could answer last and leave its list on the screen of the other.
        if !self.context.apply(epoch, facts) {
            return;
        }
        // The screens are told what the endpoint offers, the same way they are
        // told the slot count (`slots.rs`): a discovered fact reaches the UI as an
        // event, never by the UI asking.
        let _ = self
            .evt_tx
            .send(crate::app::events::AppEvent::EngineSamplingFields(fields));
        // The `set_sampling` schema is baked into the registry, so a catalogue
        // that lands after startup has to rebuild it — otherwise the model keeps
        // being offered fields the endpoint drops, which is half of what this
        // discovery is for (docs/history/gateway-capabilities.md §4, G3).
        if narrowed {
            self.rebuild_registry();
        }
    }

    /// Decides what a roll would fold and builds its request — no engine, no
    /// side effects. `None`: there is nothing worth folding.
    fn plan_roll(&self, chat: &crate::entities::chat::Chat) -> Option<RollPlan> {
        // The scaffold language is the profile's (axis A): the model reads the
        // digest, the instructions and the block header. Refusals are for the
        // human, so they stay in the interface language (axis B).
        let loc = self.profile_locale(chat.profile_id);
        let cfg = &self.config.compaction;

        let previous = chat.compaction_view(true);
        let prev_upto = previous.map_or(0, |(_, i)| i);
        // A cut must move the boundary forward, or the roll would re-summarize
        // what the summary already covers and cost a generation for nothing.
        let cut = plan_cut(&chat.messages, cfg.tail_tokens).filter(|&cut| cut > prev_upto)?;
        let digest = build_compaction_digest(&chat.messages[prev_upto..cut], loc)?;
        // Reasoning is muted the way `title.rs` mutes it: `reasoning_budget = 0`
        // is the only field that reaches a model with thinking baked into its
        // template, and a summarizer that spends its budget reasoning returns an
        // empty `content`.
        let sampling = SamplingConfig {
            max_tokens: Some(COMPACT_MAX_TOKENS),
            temperature: Some(0.3),
            thinking: Some(false),
            reasoning_effort: Some(ReasoningEffort::None),
            reasoning_budget: Some(0),
            ..Default::default()
        };
        let user = match previous {
            Some((summary, _)) => roll_user_message(summary, &digest, loc, cfg.summary_words),
            None => digest,
        };
        Some(RollPlan {
            cut,
            boundary_id: chat.messages[cut].id,
            rolls: chat.compaction.as_ref().map_or(0, |c| c.rolls) + 1,
            request: ChatRequest {
                continue_final: false,
                output_schema: None,
                system: Some(summary_system_message(loc, cfg.summary_words)),
                messages: vec![ApiMessage::user(user)],
                sampling,
                tools: Vec::new(),
                reuse: Reuse::Never,
            },
        })
    }

    /// Launches a planned roll. `Err` — the engine is not ready, with a message
    /// for the human.
    fn spawn_roll(
        &mut self,
        chat_id: Uuid,
        plan: RollPlan,
        origin: CompactOrigin,
    ) -> Result<(), String> {
        let backend = self.engines.backend_if_ready(self.ui_locale())?;
        let cancel = CancellationToken::new();
        let sessions = self.session_budget();
        spawn_compact(
            backend,
            plan,
            chat_id,
            origin,
            cancel.clone(),
            self.ui_locale(),
            self.compact_tx.clone(),
            sessions,
        );
        // No window to give back: an automatic roll stopped is planned again
        // at the next landing anyway, a manual one was the user's to retype.
        self.begin_bg(BackgroundKind::Compaction, cancel, None);
        Ok(())
    }

    /// Applies a finished roll.
    pub(super) fn handle_compact_result(&mut self, res: CompactResult) {
        let CompactResult {
            chat_id,
            boundary_id,
            rolls,
            origin,
            text,
            prefill,
        } = res;
        // S6: a command the user just typed reports its failure at once and the
        // slot closes as a success — the failure streak exists for *silent* runs,
        // and alerting twice would be noise. A background roll does the opposite:
        // it stays quiet and lets the streak alert once at the third consecutive
        // failure. A roll **stopped** (docs/research/stop-silent-task.md §3.3)
        // is neither: the command the user typed is answered with one notice,
        // the automatic roll says nothing and is planned again at the next
        // landing if the conversation is still over the threshold.
        let outcome = match (text, origin) {
            (Ok(summary), _) => {
                match self.apply_compaction(chat_id, boundary_id, rolls, summary, origin) {
                    Ok(()) => BgOutcome::Done,
                    Err(msg) => BgOutcome::Failed(msg),
                }
            }
            (Err(CompactEnd::Cancelled), CompactOrigin::Manual) => {
                let _ = self.evt_tx.send(AppEvent::Notice(
                    self.ui_locale().t("ui.compact.cancelled").into(),
                ));
                BgOutcome::Cancelled { consumed: false }
            }
            (Err(CompactEnd::Cancelled), CompactOrigin::Auto) => {
                BgOutcome::Cancelled { consumed: false }
            }
            (Err(CompactEnd::Failed(msg)), CompactOrigin::Manual) => {
                let _ = self.evt_tx.send(AppEvent::Error(msg));
                BgOutcome::Done
            }
            (Err(CompactEnd::Failed(msg)), CompactOrigin::Auto) => BgOutcome::Failed(msg),
        };
        // The roll's prompt is the session's coldest — a different prefix,
        // a digest that never repeats — and its figure rides the landing
        // beside the outcome, offered to the slow-prefill rule there like
        // every silent task's (docs/research/roll-timings.md §3.2,
        // loop-timings.md §3.3): whatever the landing made of the text, the
        // figure is the engine's.
        self.handle_bg_done(BackgroundKind::Compaction, outcome, prefill);
    }

    /// Stores a completed summary, if the boundary it was written against still
    /// exists. Returns `Err` only for an outcome worth counting as a failure.
    fn apply_compaction(
        &mut self,
        chat_id: Uuid,
        boundary_id: Uuid,
        rolls: u32,
        summary: String,
        origin: CompactOrigin,
    ) -> Result<(), String> {
        let summary = summary.trim().to_string();
        if summary.is_empty() {
            let msg = self.ui_locale().t("ui.err.compact_timeout").to_string();
            if origin == CompactOrigin::Manual {
                let _ = self.evt_tx.send(AppEvent::Error(msg.clone()));
            }
            return Err(msg);
        }
        let Some(chat) = self.chat_mut(chat_id) else {
            return Ok(());
        };
        // The history may have been edited while the roll was in flight. The
        // boundary is re-found by id: if it is gone, the summary can no longer be
        // placed and is dropped rather than pinned to whatever now sits at that
        // index. The next `/compact` rebuilds it.
        let Some(upto) = chat.messages.iter().position(|m| m.id == boundary_id) else {
            tracing::warn!(chat = %chat_id, "compaction boundary vanished mid-roll, discarding");
            return Ok(());
        };
        chat.compaction = Some(Compaction {
            summary: summary.clone(),
            upto,
            boundary_id,
            compacted_at: chrono::Utc::now(),
            rolls,
        });
        // `modified_at` is deliberately not touched: compressing is housekeeping,
        // it should not bump the chat up the list (the reflection precedent).
        self.mark_dirty(chat_id);
        let _ = self.evt_tx.send(AppEvent::Compacted {
            chat_id,
            boundary: boundary_id,
            summary,
            folded: upto,
        });
        Ok(())
    }
}

/// Runs one summarization roll: a single independent request, text collected,
/// result posted to `compact_tx`. The request streams on the **silent lane**
/// of the app's budget (docs/research/silent-tasks-budget.md §4.2), priced
/// from the request it was handed — the digest is sized by the conversation,
/// and it is the one silent request that fires when the conversation is at
/// its largest.
#[allow(clippy::too_many_arguments)]
fn spawn_compact(
    backend: Arc<dyn EngineBackend>,
    plan: RollPlan,
    chat_id: Uuid,
    origin: CompactOrigin,
    cancel: CancellationToken,
    loc: &'static crate::shared::i18n::Locale,
    compact_tx: UnboundedSender<CompactResult>,
    sessions: Arc<crate::shared::session_budget::SessionBudget>,
) {
    let RollPlan {
        boundary_id,
        rolls,
        request,
        cut: _,
    } = plan;
    tokio::spawn(async move {
        let estimate = super::generation::estimate_prompt_tokens(&request);
        let need = sessions.price(
            crate::shared::session_budget::Shape::Roll,
            estimate,
            0,
            request.sampling.max_tokens.map(|m| m as u64),
        );
        // Taken before the timeout starts: waiting behind an open stream is
        // not this roll's slowness. A wait cancelled (the app is quitting)
        // reports as the timeout would — nothing was summarized. A turn that
        // does not fit beside the roll's stream displaces it
        // (docs/research/silent-preemption.md §4.4): the same request is
        // made again, up to `SILENT_YIELDS_MAX` times; then the stream holds.
        let mut yields: u32 = 0;
        let (text, prefill) = loop {
            let Some(lane) = sessions
                .acquire_silent(need, &cancel, "compaction", yields < SILENT_YIELDS_MAX)
                .await
            else {
                let _ = compact_tx.send(CompactResult {
                    chat_id,
                    boundary_id,
                    rolls,
                    origin,
                    text: Err(CompactEnd::Cancelled),
                    prefill: None,
                });
                return;
            };
            let collect = collect_roll(&backend, request.clone(), lane.stream_token());
            let attempt = tokio::time::timeout(COMPACT_TIMEOUT, collect).await;
            // The exact size next to the estimate the reservation was priced
            // from — the loops' line, `record_round_usage`
            // (docs/research/roll-usage-calibration.md §3.2). An attempt that
            // ended short has no usage and records nothing.
            if let Ok(Ok(c)) = &attempt
                && let Some(u) = &c.usage
            {
                sessions.record_usage(
                    crate::shared::session_budget::Shape::Roll,
                    estimate,
                    u.prompt_tokens as u64,
                );
            }
            match attempt {
                Ok(Ok(c)) if c.cancelled && lane.displaced() => {
                    yields += 1;
                    tracing::info!(
                        chat = %chat_id,
                        yields,
                        "the roll's stream was displaced by an interactive one; made again"
                    );
                }
                // Cancelled by the app's own token — a stop from the tasks
                // screen, or the quit: a fragment is not a summary.
                Ok(Ok(c)) if c.cancelled => break (Err(CompactEnd::Cancelled), None),
                Ok(Ok(c)) => {
                    if c.truncated {
                        // Don't hide a truncation — the same rule the conversation's
                        // own overflow follows (§1.2). The summary is still usable,
                        // so this is a log line, not a refusal.
                        tracing::warn!(
                            chat = %chat_id,
                            "the summary hit the token ceiling and was cut; raise the ceiling or lower the word limit"
                        );
                    }
                    if c.filtered {
                        // The same rule for the provider's filter: what arrived is
                        // kept, and the cut is said (content-filter-finish.md §3).
                        tracing::warn!(
                            chat = %chat_id,
                            "the provider's content filter stopped the summary; what arrived is used"
                        );
                    }
                    break (
                        Ok(salvage_title_source(c.text, c.thoughts)),
                        c.usage.and_then(|u| u.prefill),
                    );
                }
                Ok(Err(err)) => {
                    break (
                        Err(CompactEnd::Failed(
                            loc.tf("ui.err.compact_failed", &[("err", &err.to_string())]),
                        )),
                        None,
                    );
                }
                Err(_) => {
                    cancel.cancel();
                    break (
                        Err(CompactEnd::Failed(
                            loc.t("ui.err.compact_timeout").to_string(),
                        )),
                        None,
                    );
                }
            }
        };
        let _ = compact_tx.send(CompactResult {
            chat_id,
            boundary_id,
            rolls,
            origin,
            text,
            prefill,
        });
    });
}

/// What one attempt at the roll's stream collected, to its end or short of it.
#[derive(Default)]
pub(super) struct Collected {
    pub(super) text: String,
    pub(super) thoughts: String,
    /// The reply hit `max_tokens`.
    pub(super) truncated: bool,
    /// The provider's content filter stopped the reply.
    pub(super) filtered: bool,
    /// Ended by the token — the app's own, or the lane's displacement.
    pub(super) cancelled: bool,
    /// The stream's usage chunk, when the stream reached it: the exact
    /// prompt size the budget's calibration records
    /// (docs/research/roll-usage-calibration.md §3.2) and the engine's own
    /// clock over the prompt (roll-timings §3.1). That chunk is the
    /// stream's last, so a stream that ended short leaves this `None`.
    pub(super) usage: Option<crate::shared::api::contract::TokenUsage>,
}

/// One attempt at the roll's stream, read to its end or to where it broke
/// off. Its own function so the spawn reads as the sequence of decisions it
/// is (the analyzer's complexity bar, docs/lessons.md §2).
pub(super) async fn collect_roll(
    backend: &Arc<dyn EngineBackend>,
    request: ChatRequest,
    token: CancellationToken,
) -> anyhow::Result<Collected> {
    let mut stream = backend.chat_stream(request, token).await?;
    let mut c = Collected::default();
    let mut failure: Option<String> = None;
    while let Some(chunk) = stream.next().await {
        match chunk {
            ChatChunk::Text(t) => c.text.push_str(&t),
            // Kept as a salvage source for the same reason as auto-title:
            // a model that never "finished thinking" leaves `content` empty.
            ChatChunk::Thoughts(t) => c.thoughts.push_str(&t),
            // Unlike the other background turns this one is reported to the
            // user when they asked for it (`/compact` is owed an answer), so
            // the reason is carried out instead of only logged — otherwise a
            // roll killed mid-stream would report whatever fragment arrived
            // as if it were a summary.
            ChatChunk::Finished(reason) => {
                c.truncated = matches!(reason, crate::shared::api::FinishReason::Length);
                c.cancelled = matches!(reason, crate::shared::api::FinishReason::Cancelled);
                c.filtered = matches!(reason, crate::shared::api::FinishReason::Filtered);
                break;
            }
            // A background turn: the retry is worth a log line (a flaky provider is
            // otherwise invisible here) but has nothing to show — these turns have no
            // chip of their own.
            ChatChunk::Retry {
                attempt,
                max,
                delay,
            } => {
                tracing::info!(attempt, max, ?delay, "retrying a compaction turn");
            }
            ChatChunk::Error { message, .. } => failure = Some(message),
            // The client hands the usage over before `Finished` — it reads on
            // past `finish_reason` for exactly this chunk.
            ChatChunk::Usage(u) => c.usage = Some(u),
            ChatChunk::ThoughtsSignature(_)
            | ChatChunk::TextSignature(_)
            | ChatChunk::ToolCall(_)
            | ChatChunk::Served(_) => {}
        }
    }
    if let Some(u) = &c.usage {
        u.log_round("roll");
    }
    if let Some(err) = failure {
        anyhow::bail!("{err}");
    }
    Ok(c)
}
