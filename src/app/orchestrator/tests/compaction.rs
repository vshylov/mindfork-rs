//! Orchestrator tests — conversation history compression (`/compact`, spec §6.7).
//! Part of the [`super`] module (fixtures in mod.rs).
//! See docs/research/history-compression.md.
//!
//! Two shapes are used deliberately. The end-to-end tests go through the real
//! `run` loop (`spawn_orch_cfg`), because a roll is a background task whose
//! result comes back through an internal channel — the bare orchestrator has no
//! loop draining it. The ones about *applying* a finished roll drive
//! [`Orchestrator::handle_compact_result`] directly: the boundary races and the
//! "`messages` are never edited" invariant live there, and a direct call is the
//! only way to control the timing they are about.

use super::*;

use std::collections::VecDeque;
use std::sync::Mutex;

use tokio_util::sync::CancellationToken;

use super::super::compaction::{CompactEnd, CompactOrigin};
use crate::features::compaction::summary_system_message;
use crate::shared::api::contract::ChatStream;
use crate::shared::api::{ChatRequest, Reuse, ServerKind};
use crate::shared::config::{CompactionSettings, DEFAULT_COMPACTION_SUMMARY_WORDS};
use crate::shared::i18n::{Lang, locale};

/// An engine that records every request it is given and replies with the
/// scripted texts in order (falling back to a fixed reply once they run out).
///
/// Both halves matter here: a roll's *result* is the summary, and what a roll
/// *sent* is the only thing that tells rolling a summary forward apart from
/// starting one over.
struct RecordingBackend {
    requests: Mutex<Vec<ChatRequest>>,
    replies: Mutex<VecDeque<String>>,
    /// A usage chunk to close every stream with from the moment it is set —
    /// the way a `llama-server` closes one with its `timings`
    /// (docs/research/roll-timings.md §6).
    usage: Mutex<Option<crate::shared::api::contract::TokenUsage>>,
}

impl RecordingBackend {
    fn new(replies: &[&str]) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            replies: Mutex::new(replies.iter().map(|s| (*s).to_string()).collect()),
            usage: Mutex::new(None),
        })
    }

    /// Closes every stream from now on with this usage chunk.
    fn report_usage(&self, usage: crate::shared::api::contract::TokenUsage) {
        *self.usage.lock().unwrap() = Some(usage);
    }

    fn requests(&self) -> Vec<ChatRequest> {
        self.requests.lock().unwrap().clone()
    }

    /// The requests that were summarization rolls, oldest first — told apart by
    /// the system prompt the compaction path builds (a chat turn carries the
    /// profile's own).
    fn rolls(&self) -> Vec<ChatRequest> {
        let sys = summary_system_message(locale(Lang::default()), DEFAULT_COMPACTION_SUMMARY_WORDS);
        self.requests()
            .into_iter()
            .filter(|r| r.system.as_deref() == Some(sys.as_str()))
            .collect()
    }
}

#[async_trait::async_trait]
impl EngineBackend for RecordingBackend {
    async fn chat_stream(
        &self,
        req: ChatRequest,
        _cancel: CancellationToken,
    ) -> anyhow::Result<ChatStream> {
        self.requests.lock().unwrap().push(req);
        let reply = self
            .replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| "ок".to_string());
        let usage = *self.usage.lock().unwrap();
        let s = async_stream::stream! {
            yield ChatChunk::Text(reply);
            // Before `Finished`, as the client hands it over (it reads on past
            // `finish_reason` for exactly this chunk).
            if let Some(u) = usage {
                yield ChatChunk::Usage(u);
            }
            yield ChatChunk::Finished(FinishReason::Stop);
        };
        Ok(Box::pin(s))
    }

    /// A llama-server, as the streams above model one: it answers `/props`,
    /// which is what the slow-prefill note's external arm asks for. One slot,
    /// so no shared pool and no admission the tests here did not have.
    async fn parallel_slots(&self) -> Option<u32> {
        Some(1)
    }
}

/// Compaction on, with a tiny verbatim tail so a couple of exchanges already
/// qualify for a cut (the default 2048 tokens would need a long conversation).
/// Automatic titling off: this suite scripts its engines as ordered reply
/// lists, and the title request the first exchange would fire consumes an
/// entry out of turn (the trigger has its own tests in `tests/title.rs`).
fn compact_cfg(tail_tokens: usize) -> AppConfig {
    let mut cfg = no_auto_cfg();
    cfg.compaction = CompactionSettings {
        enabled: true,
        tail_tokens,
        ..Default::default()
    };
    cfg
}

/// What [`orch_with_history`] hands back: the data directory, the orchestrator,
/// its event stream, the active chat's id, and the engine it will talk to.
type HistoryFixture = (
    tempfile::TempDir,
    Orchestrator,
    UnboundedReceiver<AppEvent>,
    Uuid,
    Arc<RecordingBackend>,
);

/// A bare orchestrator with an active chat of `exchanges` user/assistant pairs
/// and a recording engine already wired in — enough history for a cut to exist.
fn orch_with_history(exchanges: usize) -> HistoryFixture {
    let (dir, mut orch, rx) = bare_orch_rx();
    let profile = Profile::new("P", "sys");
    let mut chat = Chat::from_profile(&profile, "t");
    for i in 0..exchanges {
        chat.push_message(Message::user(format!("вопрос {i}")));
        chat.push_message(Message::assistant(format!("ответ {i}")));
    }
    let chat_id = chat.id;
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);
    // A ready engine, so a refusal can never be "no backend" by accident.
    let backend = RecordingBackend::new(&["сводка"]);
    orch.engines.backend = Some(backend.clone() as Arc<dyn EngineBackend>);
    (dir, orch, rx, chat_id, backend)
}

fn chat_of(orch: &Orchestrator, id: Uuid) -> &Chat {
    orch.chats.iter().find(|c| c.id == id).expect("the chat")
}

/// Everything the orchestrator has emitted so far.
fn drain(rx: &mut UnboundedReceiver<AppEvent>) -> Vec<AppEvent> {
    let mut out = Vec::new();
    while let Ok(e) = rx.try_recv() {
        out.push(e);
    }
    out
}

/// One turn through the real loop. Each turn adds two messages (user +
/// assistant) to the chat.
///
/// `Finished` alone is **not** enough to wait for: the generation task emits it
/// before posting its result, and the assistant message is appended later, by
/// `handle_done` on the loop's side. Waiting for the `ChatList` that
/// `handle_done` emits afterwards is what makes the next command see the whole
/// exchange (the `title.rs` precedent).
async fn turn(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    text: &str,
) {
    cmd_tx.send(AppCommand::SendMessage(text.into())).unwrap();
    wait_for(evt_rx, |e| matches!(e, AppEvent::Finished { .. }))
        .await
        .unwrap();
    wait_for(evt_rx, |e| matches!(e, AppEvent::ChatList(_)))
        .await
        .unwrap();
}

/// Waits for a roll to land, failing loudly rather than hanging if it never
/// does. Returns `(chat_id, boundary, summary, folded)`.
async fn wait_compacted(rx: &mut UnboundedReceiver<AppEvent>) -> (Uuid, Uuid, String, usize) {
    let ev = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        wait_for(rx, |e| matches!(e, AppEvent::Compacted { .. })),
    )
    .await
    .expect("a Compacted event within 10s")
    .expect("a Compacted event");
    match ev {
        AppEvent::Compacted {
            chat_id,
            boundary,
            summary,
            folded,
        } => (chat_id, boundary, summary, folded),
        _ => unreachable!(),
    }
}

/// The single chat as it reached disk. Compaction is persisted with the save
/// debounce, so this runs after `Quit` has flushed.
fn saved_chat(dir: &tempfile::TempDir) -> Chat {
    Storage::open(Paths::with_root(dir.path()))
        .unwrap()
        .json()
        .load_chats()
        .unwrap()
        .into_iter()
        .next()
        .expect("one chat")
}

// ---------- refusals: the command is always answered ----------

/// Fork F10, the load-bearing one: off means **inert**, not "declines quietly".
/// A `Notice` rather than an `Error` — the user turned the feature off, nothing
/// went wrong — and no roll is even started.
#[tokio::test]
async fn the_master_switch_makes_compact_inert() {
    let (_d, mut orch, mut rx, chat_id, backend) = orch_with_history(3);
    orch.config.compaction = CompactionSettings {
        enabled: false,
        tail_tokens: 1, // a cut would exist if the switch let one be planned
        ..Default::default()
    };

    orch.handle_compact();

    let events = drain(&mut rx);
    assert!(
        events.iter().any(|e| matches!(e, AppEvent::Notice(_))),
        "the command must be answered: {events:?}"
    );
    assert!(
        !events.iter().any(|e| matches!(e, AppEvent::Error(_))),
        "a switch that is off is not a failure: {events:?}"
    );
    assert!(chat_of(&orch, chat_id).compaction.is_none());
    assert!(!orch.bg_running(BackgroundKind::Compaction));
    assert!(
        backend.requests().is_empty(),
        "no roll may be started while the switch is off"
    );
}

/// The other refusal: the feature is on, but the whole conversation still fits
/// inside the verbatim tail. Also an answer, never silence.
#[tokio::test]
async fn a_conversation_that_is_still_short_is_answered() {
    let (_d, mut orch, mut rx, chat_id, backend) = orch_with_history(2);
    orch.config.compaction = CompactionSettings {
        enabled: true,
        // Larger than the whole conversation → `plan_cut` finds nothing to fold.
        tail_tokens: 100_000,
        ..Default::default()
    };

    orch.handle_compact();

    let events = drain(&mut rx);
    assert!(
        events.iter().any(|e| matches!(e, AppEvent::Notice(_))),
        "nothing to compact must still be reported: {events:?}"
    );
    assert!(chat_of(&orch, chat_id).compaction.is_none());
    assert!(!orch.bg_running(BackgroundKind::Compaction));
    assert!(
        backend.requests().is_empty(),
        "a refusal must not cost a generation"
    );
}

// ---------- a successful roll, end to end ----------

#[tokio::test]
async fn a_successful_roll_stores_the_summary_and_tells_the_feed() {
    const SUMMARY: &str = "Ранее: обсудили первый и второй вопрос.";
    let backend = RecordingBackend::new(&["ответ один", "ответ два", SUMMARY]);
    let asked = backend.clone();
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend.clone()), compact_cfg(1));
    let activated = wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    let active_id = match activated {
        AppEvent::ChatActivated { id, .. } => id,
        _ => unreachable!(),
    };

    turn(&cmd_tx, &mut evt_rx, "первый вопрос").await;
    turn(&cmd_tx, &mut evt_rx, "второй вопрос").await;

    cmd_tx.send(AppCommand::Compact).unwrap();
    let (event_chat, boundary, summary, folded) = wait_compacted(&mut evt_rx).await;
    assert_eq!(
        event_chat, active_id,
        "the event names the chat it is about"
    );
    assert_eq!(summary, SUMMARY, "the event carries what the model wrote");
    assert_eq!(
        asked.rolls()[0].reuse,
        Reuse::Never,
        "a roll is not repeated"
    );

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    let chat = saved_chat(&dir);
    let c = chat.compaction.expect("a stored summary");
    assert_eq!(c.summary, SUMMARY);
    assert_eq!(c.rolls, 1, "the first compaction of this chat");
    assert_eq!(
        c.upto, folded,
        "the event reports the same span as is stored"
    );
    assert_eq!(c.boundary_id, boundary);
    assert_eq!(
        chat.messages[c.upto].id, c.boundary_id,
        "the stored index and the stored id must point at the same message"
    );
    assert_eq!(
        chat.messages[c.upto].role,
        MessageRole::User,
        "the cut always lands on a user message, so a request can never split \
         an assistant turn from its tool results"
    );
    // Two turns = four messages; folding some of them removed none.
    assert_eq!(chat.messages.len(), 4);
    assert!(c.upto > 0 && c.upto < chat.messages.len());
}

// ---------- stage 3: the read-back tools ----------

/// Waits until the engine has been sent at least `n` requests. The generation
/// task records its request as soon as it runs, so a few yields are enough —
/// and this is the only way to see it, since the bare orchestrator runs no loop
/// and never reaches `handle_done`.
async fn wait_for_requests(backend: &RecordingBackend, n: usize) -> Vec<ChatRequest> {
    for _ in 0..200 {
        let reqs = backend.requests();
        if reqs.len() >= n {
            return reqs;
        }
        tokio::task::yield_now().await;
    }
    panic!("the engine was never sent {n} request(s)");
}

fn offers_history_tools(req: &ChatRequest) -> bool {
    use crate::features::tools::history::{HISTORY_READ_ID, HISTORY_SEARCH_ID};
    req.tools
        .iter()
        .any(|t| t.name == HISTORY_READ_ID || t.name == HISTORY_SEARCH_ID)
}

/// S12 end to end: the two tools reach the model only once this chat actually
/// has a folded-away range — the same condition that puts the summary block in
/// the prompt, which is what lets the block name them without ever promising an
/// absent tool. Two schemas on every turn of every chat is exactly the cost this
/// feature's audience cannot afford.
// Spawns: a turn runs in its own task.
#[tokio::test]
async fn the_read_back_tools_are_offered_only_after_a_compaction() {
    let (_d, mut orch, _rx, chat_id, backend) = orch_with_history(4);
    orch.config = compact_cfg(1);
    orch.profiles[0].enabled_tools = crate::features::tools::default_tool_ids();

    orch.handle_send("первый вопрос".into());
    let reqs = wait_for_requests(&backend, 1).await;
    assert!(
        !offers_history_tools(&reqs[0]),
        "nothing folded yet — the tools must not be offered"
    );

    // Fold, through the real application path.
    let boundary_id = chat_of(&orch, chat_id).messages[2].id;
    // The bare orchestrator runs no loop, so nothing calls `handle_done` to put
    // the state back — do it by hand, or the second `handle_send` is a no-op.
    orch.gen_state = crate::app::gen_state::GenState::Idle;
    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id,
        rolls: 1,
        prefill: None,
        text: Ok("сводка".into()),
    });

    orch.handle_send("второй вопрос".into());
    let reqs = wait_for_requests(&backend, 2).await;
    let turn = reqs.last().unwrap();
    assert!(
        offers_history_tools(turn),
        "with a folded range the tools must be offered"
    );
    // The block that names them is in the same request, from the same condition.
    assert!(
        turn.system
            .as_deref()
            .unwrap_or_default()
            .contains("сводка"),
        "the summary block travels with the tools"
    );
}

/// The turn's snapshot has to carry the folded range itself, or the tools would
/// be offered and then answer "nothing is folded" — the dead end this project
/// keeps closing.
#[test]
fn the_turn_snapshot_carries_the_folded_range() {
    use crate::features::compaction::HistoryView;
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(4);
    orch.config = compact_cfg(1);
    let boundary_id = chat_of(&orch, chat_id).messages[2].id;
    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id,
        rolls: 1,
        prefill: None,
        text: Ok("сводка".into()),
    });

    let chat = chat_of(&orch, chat_id);
    let (_, upto) = chat.compaction_view(true).expect("a folded range");
    let view = HistoryView::render(&chat.messages[..upto], locale(Lang::default()))
        .expect("the folded range renders");
    // What the reader sees is the folded part and nothing after it.
    assert!(view.page(64, 1).is_some());
    let whole: String = (1..=view.page_count(64))
        .map(|p| view.page(64, p).unwrap())
        .collect();
    assert!(whole.contains("вопрос 0"), "{whole}");
    assert!(
        !whole.contains(&chat.messages[upto].text),
        "the verbatim tail is already in the prompt: {whole}"
    );
}

// ---------- the invariant the whole design rests on ----------

/// Compression only changes what a *request* carries. `messages` is compared by
/// id, not by count: a replacement of the same length would pass a count check.
#[tokio::test]
async fn compressing_never_edits_the_conversation() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
    let before: Vec<Uuid> = chat_of(&orch, chat_id)
        .messages
        .iter()
        .map(|m| m.id)
        .collect();
    let boundary_id = chat_of(&orch, chat_id).messages[2].id;

    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id,
        rolls: 1,
        prefill: None,
        text: Ok("сводка".into()),
    });

    let chat = chat_of(&orch, chat_id);
    assert!(chat.compaction.is_some(), "the summary was applied");
    let after: Vec<Uuid> = chat.messages.iter().map(|m| m.id).collect();
    assert_eq!(
        before, after,
        "the feed, search, export and the reflection watermark all keep seeing \
         the whole conversation"
    );
}

// ---------- rolling forward, not restarting ----------

#[tokio::test]
async fn a_second_roll_rolls_the_summary_forward() {
    const FIRST: &str = "Ранее: обсудили погоду.";
    const SECOND: &str = "Ранее: обсудили погоду и встречу.";
    let backend =
        RecordingBackend::new(&["ответ 1", "ответ 2", FIRST, "ответ 3", "ответ 4", SECOND]);
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend.clone()), compact_cfg(1));
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();

    turn(&cmd_tx, &mut evt_rx, "какая погода").await;
    turn(&cmd_tx, &mut evt_rx, "какой прогноз").await;
    cmd_tx.send(AppCommand::Compact).unwrap();
    let (_, _, _, first_upto) = wait_compacted(&mut evt_rx).await;

    turn(&cmd_tx, &mut evt_rx, "во сколько встреча").await;
    turn(&cmd_tx, &mut evt_rx, "перенеси встречу").await;
    cmd_tx.send(AppCommand::Compact).unwrap();
    let (_, _, second_summary, second_upto) = wait_compacted(&mut evt_rx).await;

    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    assert_eq!(second_summary, SECOND);
    assert!(
        second_upto > first_upto,
        "the boundary must move forward: {first_upto} → {second_upto}"
    );
    let chat = saved_chat(&dir);
    let c = chat.compaction.expect("a stored summary");
    assert_eq!(c.rolls, 2, "a roll, not a fresh first compaction");
    assert_eq!(
        c.summary, SECOND,
        "the newest summary replaces the previous"
    );

    // What actually distinguishes a roll from starting over: the request carries
    // the previous summary, and only the span the summary does not yet cover.
    let rolls = backend.rolls();
    assert_eq!(rolls.len(), 2, "one request per compaction");
    let second = &rolls[1].messages[0].content;
    assert!(
        second.contains(FIRST),
        "the second roll must carry the previous summary forward: {second}"
    );
    assert!(
        !second.contains("какая погода"),
        "what the first roll already folded must not be re-summarized: {second}"
    );
    assert!(
        second.contains("какой прогноз"),
        "the span since the previous boundary must be there: {second}"
    );
    assert!(
        !rolls[0].messages[0].content.contains(FIRST),
        "the first roll has no previous summary to roll forward"
    );
}

// ---------- races and failures ----------

/// The history can be edited (`Ctrl+E`/`Ctrl+R`) while a roll is in flight. The
/// boundary is re-found by id, so a summary that can no longer be placed is
/// dropped rather than pinned to whatever now sits at that index.
#[tokio::test]
async fn a_boundary_that_vanished_mid_roll_discards_the_summary() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(3);
    orch.begin_bg(BackgroundKind::Compaction, CancellationToken::new(), None);
    let _ = drain(&mut rx);

    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id: Uuid::new_v4(), // never belonged to this chat
        rolls: 1,
        prefill: None,
        text: Ok("сводка".into()),
    });

    let chat = chat_of(&orch, chat_id);
    assert!(
        chat.compaction.is_none(),
        "a summary with nowhere to attach is discarded, not stored"
    );
    let events = drain(&mut rx);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, AppEvent::Compacted { .. })),
        "nothing to tell the feed about: {events:?}"
    );
    assert!(!orch.bg_running(BackgroundKind::Compaction));
    assert_eq!(
        orch.bg_failures(BackgroundKind::Compaction),
        0,
        "the history moving under the roll is not a failure of the roll"
    );
}

/// Housekeeping must not reorder the chat list (the reflection precedent).
#[tokio::test]
async fn a_compaction_does_not_bump_modified_at() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
    let before = chat_of(&orch, chat_id).modified_at;
    let boundary_id = chat_of(&orch, chat_id).messages[2].id;

    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id,
        rolls: 1,
        prefill: None,
        text: Ok("сводка".into()),
    });

    let chat = chat_of(&orch, chat_id);
    assert!(chat.compaction.is_some(), "the summary was applied");
    assert_eq!(
        chat.modified_at, before,
        "compressing is housekeeping — it must not bump the chat up the list"
    );
}

#[tokio::test]
async fn a_failed_roll_is_reported_and_clears_the_indicator() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(3);
    orch.begin_bg(BackgroundKind::Compaction, CancellationToken::new(), None);
    let _ = drain(&mut rx);

    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id: chat_of(&orch, chat_id).messages[2].id,
        rolls: 1,
        prefill: None,
        text: Err(CompactEnd::Failed("сервер недоступен".into())),
    });

    let events = drain(&mut rx);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AppEvent::Error(m) if m.contains("сервер недоступен"))),
        "the reason reaches the user: {events:?}"
    );
    assert!(
        events.iter().any(|e| matches!(
            e,
            AppEvent::BackgroundTask {
                kind: BackgroundKind::Compaction,
                active: false
            }
        )),
        "the status-bar indicator is cleared: {events:?}"
    );
    assert!(!orch.bg_running(BackgroundKind::Compaction));
    assert!(chat_of(&orch, chat_id).compaction.is_none());
    // The user typed the command and was told directly, so the failure streak is
    // deliberately not advanced — the streak exists for *silent* runs, and a
    // second alert for a command just typed would be noise.
    assert_eq!(orch.bg_failures(BackgroundKind::Compaction), 0);
}

// ---------- stage 2: the automatic trigger ----------
//
// These drive `maybe_auto_compact` directly on a bare orchestrator. Every gate
// it applies is synchronous, and "did a roll start?" is exactly
// `bg_running(Compaction)` — which is also what makes a *negative* assertion
// meaningful here: through the loop, "no `Compacted` event yet" is
// indistinguishable from "the roll is still running".

use super::super::generation::TurnUsage;
use crate::shared::config::{EngineSettings, ManagedSettings, ServerMode};

/// A managed engine with a deliberately tiny window, so a modest `usage` is
/// already over the threshold. Managed is also the one budget source that needs
/// no network (S1), which keeps these tests off the discovery path.
fn auto_cfg(context_size: u32, threshold_pct: u8) -> AppConfig {
    AppConfig {
        compaction: CompactionSettings {
            enabled: true,
            tail_tokens: 1,
            threshold_pct,
            ..Default::default()
        },
        engine: EngineSettings {
            mode: ServerMode::Managed,
            managed: ManagedSettings {
                context_size,
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

fn usage(prompt: u32, completion: u64) -> Option<TurnUsage> {
    Some(TurnUsage {
        prompt_tokens: prompt,
        completion_tokens: completion,
        prefill: None,
        cut: None,
    })
}

// Spawns: reaching a roll (or asking the engine for its window) starts a task.
#[tokio::test]
async fn auto_compaction_fires_once_a_turn_crosses_the_threshold() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
    orch.config = auto_cfg(1000, 75);
    // 700 + 100 = 800 of a 1000-token window: past the 750 mark.
    orch.maybe_auto_compact(chat_id, usage(700, 100));
    assert!(
        orch.bg_running(BackgroundKind::Compaction),
        "a roll must be under way"
    );
}

/// The reply counts towards the next turn's prompt: on its own the prompt is
/// still under the mark, and ignoring what was generated on top of it would
/// postpone the compaction by exactly the turn that overflows.
// Spawns: reaching a roll (or asking the engine for its window) starts a task.
#[tokio::test]
async fn the_reply_counts_towards_the_next_prompt() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
    orch.config = auto_cfg(1000, 75);
    orch.maybe_auto_compact(chat_id, usage(700, 0));
    assert!(!orch.bg_running(BackgroundKind::Compaction), "700 < 750");
    orch.maybe_auto_compact(chat_id, usage(700, 60));
    assert!(orch.bg_running(BackgroundKind::Compaction), "760 >= 750");
}

/// S2: without an exact `usage` the trigger stays quiet rather than falling back
/// to the byte estimate, whose error changes sign by content type (§9a M9) and
/// is worst on exactly the tool-heavy chats that overflow first.
#[test]
fn without_exact_usage_the_trigger_stays_quiet() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
    orch.config = auto_cfg(10, 75); // any conversation is over this window
    orch.maybe_auto_compact(chat_id, None);
    assert!(!orch.bg_running(BackgroundKind::Compaction));
}

/// Fork F10 again, on the new path: off means inert, and a threshold of 0 means
/// "manual only" — both leave `/compact` working.
#[test]
fn the_switch_and_a_zero_threshold_both_disable_the_auto_path() {
    for (enabled, pct) in [(false, 75), (true, 0)] {
        let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
        let mut cfg = auto_cfg(1000, pct);
        cfg.compaction.enabled = enabled;
        orch.config = cfg;
        orch.maybe_auto_compact(chat_id, usage(900, 50));
        assert!(
            !orch.bg_running(BackgroundKind::Compaction),
            "enabled={enabled} pct={pct}"
        );
    }
}

/// One at a time: a roll already in flight is moving the boundary anyway.
#[test]
fn a_roll_already_running_is_not_started_twice() {
    let (_d, mut orch, _rx, chat_id, backend) = orch_with_history(3);
    orch.config = auto_cfg(1000, 75);
    orch.begin_bg(BackgroundKind::Compaction, CancellationToken::new(), None);
    let before = backend.requests().len();
    orch.maybe_auto_compact(chat_id, usage(900, 50));
    assert_eq!(backend.requests().len(), before, "no second roll was sent");
}

/// A conversation with nothing left to fold is over the threshold on every
/// single turn. It must not spin: no roll, and — the part that would be visible
/// — no message.
#[test]
fn nothing_left_to_fold_is_silent() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(10, 75);
    let _ = drain(&mut rx);
    orch.maybe_auto_compact(chat_id, usage(900, 50));
    assert!(!orch.bg_running(BackgroundKind::Compaction));
    assert!(
        drain(&mut rx).is_empty(),
        "an unavoidable state must not nag every turn"
    );
}

/// …but an external server is told, once per server session, that its window
/// is too small for the conversation itself — Ollama's default of 4096 tokens
/// against a first turn of about 3500 (docs/research/ollama-window.md F3).
/// Nothing more on the next turn; told again once the server is `Ready` anew.
#[test]
fn an_external_window_too_small_for_the_conversation_is_said_once() {
    let notes = |rx: &mut UnboundedReceiver<AppEvent>| -> Vec<String> {
        drain(rx)
            .into_iter()
            .filter_map(|e| match e {
                AppEvent::Notice(t) => Some(t),
                _ => None,
            })
            .collect()
    };
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(0, 75);
    orch.config.engine.mode = ServerMode::External;
    orch.config.compaction.context_tokens = Some(4096);
    orch.context.set_server(ServerKind::Ollama);
    let _ = drain(&mut rx);

    orch.maybe_auto_compact(chat_id, usage(3503, 10));
    assert!(
        !orch.bg_running(BackgroundKind::Compaction),
        "nothing to fold"
    );
    let told = notes(&mut rx);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].contains("4096")
            && told[0].contains("3513")
            && told[0].contains("OLLAMA_CONTEXT_LENGTH"),
        "the window, the prompt and the setting: {}",
        told[0]
    );

    orch.maybe_auto_compact(chat_id, usage(3813, 10));
    assert!(notes(&mut rx).is_empty(), "once per server session");

    orch.engines
        .set_chat_status(crate::shared::server::ServerStatus::Ready);
    orch.maybe_auto_compact(chat_id, usage(3813, 10));
    assert_eq!(notes(&mut rx).len(), 1, "a new session, told again");
}

/// Ollama lists a model's window only once the model is loaded, and it loads
/// on the first request: when nothing said what the window is when the engine
/// was applied, it is asked once more after a turn the server served
/// (docs/research/ollama-window.md F1).
// Spawns: asking the engine for its window starts a task.
#[tokio::test]
async fn an_external_window_is_asked_again_after_the_first_turn() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(0, 75);
    orch.config.engine.mode = ServerMode::External;
    let epoch = orch.context.epoch();
    // The start: a cold Ollama, nothing loaded, nothing said.
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts::default(),
    );
    assert_eq!(orch.context_budget(), None);
    assert!(!orch.context.pending());

    orch.ask_window_after_turn();
    assert!(orch.context.pending(), "asked once more");
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts {
            budget: Some(16384),
            caps: None,
            server: Default::default(),
        },
    );
    assert_eq!(orch.context_budget(), Some(16384));
}

/// Once per engine, and only where there is something to learn: not before the
/// start's answer is in, not a second time of a server that cannot say (vLLM,
/// LM Studio), not when a window is known or typed, not of a managed server.
// Spawns: asking the engine for its window starts a task.
#[tokio::test]
async fn the_window_is_not_asked_again_without_a_reason() {
    use crate::app::orchestrator::compaction::EngineFacts;
    let asked = |mode: ServerMode, typed: Option<usize>, known: Option<u32>| {
        let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
        orch.config = auto_cfg(4096, 75);
        orch.config.engine.mode = mode;
        orch.config.compaction.context_tokens = typed;
        let epoch = orch.context.epoch();
        orch.handle_budget_result(
            epoch,
            EngineFacts {
                budget: known,
                caps: None,
                server: Default::default(),
            },
        );
        orch.ask_window_after_turn();
        orch.context.pending()
    };
    assert!(
        asked(ServerMode::External, None, None),
        "the control: asked"
    );
    assert!(
        !asked(ServerMode::External, None, Some(8192)),
        "the window is known"
    );
    assert!(
        !asked(ServerMode::External, Some(4096), None),
        "a typed window wins"
    );
    assert!(
        !asked(ServerMode::Managed, None, None),
        "a managed server's is its -c"
    );

    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(0, 75);
    orch.config.engine.mode = ServerMode::External;
    orch.ask_window_after_turn();
    assert!(
        !orch.context.pending(),
        "not before the start's answer is in"
    );
    let epoch = orch.context.epoch();
    orch.handle_budget_result(epoch, EngineFacts::default());
    orch.ask_window_after_turn();
    orch.handle_budget_result(epoch, EngineFacts::default());
    orch.ask_window_after_turn();
    assert!(!orch.context.pending(), "once per engine, not every turn");
}

// ---------- stage 2: resolving the budget ----------

#[test]
fn an_explicit_setting_outranks_every_other_source() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(1000, 75);
    orch.config.compaction.context_tokens = Some(4096);
    assert_eq!(orch.context_budget(), Some(4096));
    // …and it applies where there is nothing to discover, which is the case it
    // exists for (a cloud model, or a server that does not report its window).
    orch.config.engine.mode = ServerMode::OpenAi;
    assert_eq!(orch.context_budget(), Some(4096));
}

#[test]
fn a_managed_server_is_measured_against_its_own_c_flag() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(3072, 75);
    assert_eq!(orch.context_budget(), Some(3072));
}

/// With no source at all the answer is `None` — "cannot say", never a guess.
/// `/compact` needs no budget, so the user is not stuck either way.
#[test]
fn an_engine_that_cannot_say_leaves_the_budget_unknown() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(3);
    orch.config = auto_cfg(1000, 75);
    orch.config.engine.mode = ServerMode::External;
    // The recording backend keeps the trait's default answer.
    let epoch = orch.context.epoch();
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts::default(),
    );
    assert_eq!(orch.context_budget(), None);
    orch.maybe_auto_compact(chat_id, usage(900, 50));
    assert!(!orch.bg_running(BackgroundKind::Compaction));
}

/// A gateway serves no `/props`, so the catalogue is the only source it has — and
/// with it the automatic trigger works where it used to stay inactive for good
/// (docs/history/gateway-capabilities.md §1; measured: 22 567 tokens and nothing folded).
#[test]
fn a_gateway_is_measured_against_the_catalogue_it_publishes() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(1000, 75);
    orch.config.engine.mode = ServerMode::External;
    let epoch = orch.context.epoch();
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts {
            // No `/props`: a gateway serves none.
            budget: None,
            caps: Some(crate::shared::api::contract::ModelCapabilities {
                context_length: Some(64000),
                sampling_fields: None,
            }),
            server: Default::default(),
        },
    );
    assert_eq!(orch.context_budget(), Some(64000));
}

/// …but a running server's own report still wins: `/props` is what the process
/// serving this turn was started with, while the catalogue describes the model in
/// the abstract. Ordering, not preference — and the explicit setting beats both.
#[test]
fn a_reported_window_wins_over_the_catalogues() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(1000, 75);
    orch.config.engine.mode = ServerMode::External;
    let epoch = orch.context.epoch();
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts {
            budget: Some(16384),
            caps: Some(crate::shared::api::contract::ModelCapabilities {
                context_length: Some(64000),
                sampling_fields: None,
            }),
            server: Default::default(),
        },
    );
    assert_eq!(orch.context_budget(), Some(16384));

    orch.config.compaction.context_tokens = Some(8192);
    assert_eq!(
        orch.context_budget(),
        Some(8192),
        "the user's own number is still first"
    );
}

/// The other half of the same landing: the fields the endpoint published reach
/// the turn's gates, so the `set_sampling` schema and the metadata snapshot stop
/// naming what a gateway drops (docs/history/gateway-capabilities.md §4, G3(ii)).
#[test]
fn the_published_sampling_fields_reach_the_gates() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config.engine.mode = ServerMode::External;
    assert!(
        orch.endpoint_sampling_fields().is_none(),
        "nothing is known before the catalogue answers"
    );
    let epoch = orch.context.epoch();
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts {
            budget: None,
            caps: Some(crate::shared::api::contract::ModelCapabilities {
                context_length: None,
                sampling_fields: Some(vec!["temperature".to_string()].into()),
            }),
            server: Default::default(),
        },
    );
    let fields = orch
        .endpoint_sampling_fields()
        .expect("the catalogue published a list");
    assert_eq!(fields.as_ref(), ["temperature".to_string()].as_slice());
    assert_eq!(
        crate::entities::sampling::available_sampling_fields(None, Some(&fields)),
        vec!["temperature"],
        "and it narrows the offer to exactly that"
    );
}

// Spawns: reaching a roll (or asking the engine for its window) starts a task.
#[tokio::test]
async fn a_discovered_window_is_used_and_can_be_re_asked() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(1000, 75);
    orch.config.engine.mode = ServerMode::External;
    let epoch = orch.context.epoch();
    orch.handle_budget_result(
        epoch,
        crate::app::orchestrator::compaction::EngineFacts {
            budget: Some(16384),
            caps: None,
            server: Default::default(),
        },
    );
    assert_eq!(orch.context_budget(), Some(16384));
    // A readiness flip or an engine change forgets it: the next engine may have
    // a different window, and a server that could not answer before may now.
    orch.context.invalidate();
    assert_eq!(orch.context_budget(), None);
}

/// The epoch is what makes switching engines mid-question safe: an answer about
/// the previous engine must not become the new one's budget.
// Spawns: reaching a roll (or asking the engine for its window) starts a task.
#[tokio::test]
async fn an_answer_about_a_replaced_engine_is_dropped() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(1000, 75);
    orch.config.engine.mode = ServerMode::External;
    let stale = orch.context.epoch();
    orch.context.invalidate();
    orch.handle_budget_result(
        stale,
        crate::app::orchestrator::compaction::EngineFacts {
            budget: Some(131072),
            caps: None,
            server: Default::default(),
        },
    );
    assert_eq!(
        orch.context_budget(),
        None,
        "the late answer belonged to an engine that is gone"
    );
}

/// H2.1 (docs/history/gateway-images-and-continue.md §4): a readiness flip asks the
/// engine's facts again **at once**. A gateway that was unreachable at startup and
/// came up later must not leave `/continue` answering from an unasked question
/// until some turn happens to ask it — the startup path is covered by the running
/// orchestrator's test, and this is the flip's own call site.
// Spawns: the re-ask starts a task.
#[tokio::test]
async fn a_readiness_flip_asks_the_engine_again_at_once() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    orch.config.engine.mode = ServerMode::External;
    let before = orch.context.epoch();
    orch.handle_chat_status(crate::shared::server::ServerStatus::Ready);
    assert!(
        orch.context.epoch() > before,
        "the flip forgets the previous answer"
    );
    assert!(
        orch.context.pending(),
        "and asks again now, not at the next turn"
    );
}

// ---------- stage 2: how a failure is reported, by origin ----------

/// S6: a silent background roll spends a strike, so three consecutive failures
/// alert once — and it does *not* report each one, which is the difference from
/// the manual path.
#[test]
fn an_automatic_failure_advances_the_streak_without_reporting() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(3);
    let _ = drain(&mut rx);
    let boundary_id = chat_of(&orch, chat_id).messages[2].id;
    orch.handle_compact_result(CompactResult {
        chat_id,
        boundary_id,
        rolls: 1,
        origin: CompactOrigin::Auto,
        text: Err(CompactEnd::Failed("сервер недоступен".into())),
        prefill: None,
    });
    assert_eq!(orch.bg_failures(BackgroundKind::Compaction), 1);
    let events = drain(&mut rx);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, AppEvent::Error(m) if m.contains("сервер недоступен"))),
        "a background failure is not announced on its own: {events:?}"
    );
}

/// An empty summary is a failure too — and on the automatic path it must not be
/// announced either, or a model that keeps returning nothing would produce a
/// message a turn.
#[test]
fn an_empty_automatic_summary_is_counted_not_announced() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(3);
    let _ = drain(&mut rx);
    let boundary_id = chat_of(&orch, chat_id).messages[2].id;
    orch.handle_compact_result(CompactResult {
        chat_id,
        boundary_id,
        rolls: 1,
        origin: CompactOrigin::Auto,
        text: Ok("   ".into()),
        prefill: None,
    });
    assert_eq!(orch.bg_failures(BackgroundKind::Compaction), 1);
    assert!(
        !drain(&mut rx)
            .iter()
            .any(|e| matches!(e, AppEvent::Error(_))),
        "no error is shown for a silent run"
    );
    assert!(chat_of(&orch, chat_id).compaction.is_none());
}

// ---------- stage 2: what the user is told when the window is already full ----------

/// An engine that always fails with the body llama-server really sends when a
/// prompt no longer fits (§9a M3 — HTTP 400 before the stream starts).
struct OverflowingBackend;

const OVERFLOW_BODY: &str = "engine returned status 400 Bad Request: \
{\"error\":{\"code\":400,\"message\":\"the request exceeds the available context size\",\
\"type\":\"exceed_context_size_error\",\"n_prompt_tokens\":32706,\"n_ctx\":16384}}";

#[async_trait::async_trait]
impl EngineBackend for OverflowingBackend {
    async fn chat_stream(
        &self,
        _req: ChatRequest,
        _cancel: CancellationToken,
    ) -> anyhow::Result<ChatStream> {
        anyhow::bail!("{OVERFLOW_BODY}")
    }
}

/// Drives one failing turn and returns what the user was told.
async fn overflow_message(compaction_enabled: bool) -> String {
    let mut cfg = compact_cfg(1);
    cfg.compaction.enabled = compaction_enabled;
    let backend: Arc<dyn EngineBackend> = Arc::new(OverflowingBackend);
    let (_dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend), cfg);
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    cmd_tx
        .send(AppCommand::SendMessage("вопрос".into()))
        .unwrap();
    let ev = wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Error(_)))
        .await
        .unwrap();
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    match ev {
        AppEvent::Error(m) => m,
        _ => unreachable!(),
    }
}

/// S4. The message must say what to do — and *which* thing to do depends on the
/// switch, because naming `/compact` while compression is off would send the
/// user to a command that refuses. That dead end is the defect class this
/// project has closed three times.
#[tokio::test]
async fn a_full_window_is_explained_and_never_points_at_a_dead_end() {
    let on = overflow_message(true).await;
    assert!(
        on.contains("/compact"),
        "with compression on, name the command that fixes it: {on}"
    );

    let off = overflow_message(false).await;
    assert!(
        !off.contains("/compact"),
        "with compression off, /compact would refuse — do not send the user there: {off}"
    );
    assert_ne!(on, off, "the two situations need different advice");

    // Whatever the advice, the server's own words survive: the client's rule of
    // never swallowing an error body is what made this diagnosable in the first
    // place.
    for msg in [&on, &off] {
        assert!(
            msg.contains("n_ctx") && msg.contains("16384"),
            "the raw reason is still there: {msg}"
        );
    }
}

/// An ordinary failure keeps the ordinary message: the hint must not attach
/// itself to every error that happens to mention a number.
#[tokio::test]
async fn an_unrelated_failure_is_not_dressed_up_as_an_overflow() {
    struct Broken;
    #[async_trait::async_trait]
    impl EngineBackend for Broken {
        async fn chat_stream(
            &self,
            _req: ChatRequest,
            _cancel: CancellationToken,
        ) -> anyhow::Result<ChatStream> {
            anyhow::bail!("connection refused (os error 10061)")
        }
    }
    let backend: Arc<dyn EngineBackend> = Arc::new(Broken);
    let (_dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend), compact_cfg(1));
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    cmd_tx
        .send(AppCommand::SendMessage("вопрос".into()))
        .unwrap();
    let ev = wait_for(&mut evt_rx, |e| matches!(e, AppEvent::Error(_)))
        .await
        .unwrap();
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    match ev {
        AppEvent::Error(m) => {
            assert!(!m.contains("/compact"), "no compaction advice here: {m}");
            assert!(m.contains("connection refused"), "{m}");
        }
        _ => unreachable!(),
    }
}

/// Impersonation (`Ctrl+U`) sends the conversation too, so it must send the
/// **compacted** view of it — otherwise it keeps hitting the very ceiling this
/// track removes, from a different key (spec §11.8).
///
/// Lives here rather than next to the other impersonation tests because driving
/// a real roll needs this module's fixtures; the request-shaping half is unit
/// tested in `tests/impersonation.rs`. What only this test can catch is the
/// wiring — `handle_impersonate` actually passing the view.
#[tokio::test]
async fn impersonation_sends_the_compacted_view() {
    const SUMMARY: &str = "Ранее: обсудили первый и второй вопрос.";
    let backend = RecordingBackend::new(&["ответ один", "ответ два", SUMMARY, "моя реплика"]);
    let (_dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend.clone()), compact_cfg(1));
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();

    turn(&cmd_tx, &mut evt_rx, "первый вопрос").await;
    turn(&cmd_tx, &mut evt_rx, "второй вопрос").await;
    cmd_tx.send(AppCommand::Compact).unwrap();
    let (_, _, _, folded) = wait_compacted(&mut evt_rx).await;
    assert!(folded > 0, "something was actually folded");

    cmd_tx
        .send(AppCommand::Impersonate {
            seed: String::new(),
        })
        .unwrap();
    wait_for(&mut evt_rx, |e| {
        matches!(e, AppEvent::ImpersonationFinished { .. })
    })
    .await
    .unwrap();
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();

    // The impersonation request is the last one, and the only one with no tools
    // whose system prompt is not a summarization roll.
    let last = backend.requests().pop().expect("an impersonation request");
    let system = last.system.as_deref().unwrap_or_default();
    assert!(
        system.contains(SUMMARY),
        "the summary must reach the impersonation prompt: {system}"
    );
    let sent: Vec<&str> = last.messages.iter().map(|m| m.content.as_str()).collect();
    assert!(
        !sent.iter().any(|t| t.contains("первый вопрос")),
        "the folded exchange must not be sent verbatim: {sent:?}"
    );
}

// ---------- the roll's timings (docs/research/roll-timings.md) ----------
//
// The roll's prompt is the session's coldest — a different prefix, a digest
// that never repeats — and the one sample a warm server gives; its figure is
// offered to the slow-prefill rule at the landing, after the roll's own.

use super::super::compaction::collect_roll;
use crate::shared::api::contract::{Prefill, TokenUsage};

/// A figure that holds a slot for 54 s at the default batch — the CPU build's
/// (slow-prefill-detection.md §6.1): 1900 tokens in 50 s, 38 tok/s.
const SLOW: Prefill = Prefill {
    tokens: 1900,
    ms: 50_000,
};
/// The GPU stack's roll (roll-timings.md §2.1): a hold under a second.
const FAST: Prefill = Prefill {
    tokens: 1466,
    ms: 628,
};
/// The change the note names on an external server.
const ROUTE: &str = "-b 256 -ub 256";

fn usage_with(prefill: Prefill) -> TokenUsage {
    TokenUsage {
        prompt_tokens: prefill.tokens,
        completion_tokens: 3,
        reasoning_tokens: 0,
        prefill: Some(prefill),
        ..Default::default()
    }
}

/// An external server with two exchanges behind it, ready for a manual roll.
async fn external_with_two_turns(
    backend: Arc<RecordingBackend>,
) -> (
    tempfile::TempDir,
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    let mut cfg = compact_cfg(1);
    cfg.engine.mode = ServerMode::External;
    let (dir, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend), cfg);
    wait_for(&mut evt_rx, |e| matches!(e, AppEvent::ChatActivated { .. }))
        .await
        .unwrap();
    turn(&cmd_tx, &mut evt_rx, "первый вопрос").await;
    turn(&cmd_tx, &mut evt_rx, "второй вопрос").await;
    (dir, cmd_tx, evt_rx, handle)
}

/// The slow-prefill notes still in the channel once a quit flushed it in order.
async fn notes_after_quit(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    handle: tokio::task::JoinHandle<()>,
) -> Vec<String> {
    cmd_tx.send(AppCommand::Quit).unwrap();
    handle.await.unwrap();
    drain(evt_rx)
        .into_iter()
        .filter_map(|e| match e {
            AppEvent::Notice(t) if t.contains(ROUTE) => Some(t),
            _ => None,
        })
        .collect()
}

/// The roll's figure reaches the rule (§3.2), and the note follows the roll's
/// own landing — the turns before it ended without a figure and said nothing.
#[tokio::test]
async fn a_slow_roll_is_followed_by_the_note() {
    let backend = RecordingBackend::new(&["ответ один", "ответ два", "сводка"]);
    let (_d, cmd_tx, mut evt_rx, handle) = external_with_two_turns(backend.clone()).await;
    // Only the roll's stream carries the figure.
    backend.report_usage(usage_with(SLOW));

    cmd_tx.send(AppCommand::Compact).unwrap();
    wait_compacted(&mut evt_rx).await;
    let note = tokio::time::timeout(
        std::time::Duration::from_secs(3),
        wait_for(
            &mut evt_rx,
            |e| matches!(e, AppEvent::Notice(t) if t.contains(ROUTE)),
        ),
    )
    .await
    .expect("the note follows the landing")
    .unwrap();
    let AppEvent::Notice(text) = note else {
        unreachable!()
    };
    assert!(text.contains("38"), "the engine's own figure: {text}");

    let again = notes_after_quit(&cmd_tx, &mut evt_rx, handle).await;
    assert!(again.is_empty(), "one note per server session: {again:?}");
}

/// The GPU stack's roll: a hold under the bar, nothing beyond the landing.
#[tokio::test]
async fn a_fast_roll_says_nothing() {
    let backend = RecordingBackend::new(&["ответ один", "ответ два", "сводка"]);
    let (_d, cmd_tx, mut evt_rx, handle) = external_with_two_turns(backend.clone()).await;
    backend.report_usage(usage_with(FAST));

    cmd_tx.send(AppCommand::Compact).unwrap();
    wait_compacted(&mut evt_rx).await;
    let notes = notes_after_quit(&cmd_tx, &mut evt_rx, handle).await;
    assert!(notes.is_empty(), "{notes:?}");
}

/// A session the turn already told (R2): the roll's figure claims nothing
/// twice. Every event is read here rather than skipped past, so the count is
/// the session's whole count.
#[tokio::test]
async fn a_roll_after_the_turn_was_told_says_nothing_again() {
    let backend = RecordingBackend::new(&["ответ один", "ответ два", "сводка"]);
    // The very first stream carries the figure: the turn claims the note.
    backend.report_usage(usage_with(SLOW));
    let mut cfg = compact_cfg(1);
    cfg.engine.mode = ServerMode::External;
    let (_d, cmd_tx, mut evt_rx, handle) = spawn_orch_cfg(Some(backend), cfg);

    /// Waits for `pred`, keeping the slow-prefill notes it reads past.
    async fn until(
        evt_rx: &mut UnboundedReceiver<AppEvent>,
        notes: &mut Vec<String>,
        pred: fn(&AppEvent) -> bool,
    ) {
        loop {
            let e = tokio::time::timeout(std::time::Duration::from_secs(10), evt_rx.recv())
                .await
                .expect("an event within 10 s")
                .expect("the loop is alive");
            if let AppEvent::Notice(t) = &e
                && t.contains(ROUTE)
            {
                notes.push(t.clone());
            }
            if pred(&e) {
                break;
            }
        }
    }
    let mut notes = Vec::new();
    until(&mut evt_rx, &mut notes, |e| {
        matches!(e, AppEvent::ChatActivated { .. })
    })
    .await;
    for text in ["первый вопрос", "второй вопрос"] {
        cmd_tx.send(AppCommand::SendMessage(text.into())).unwrap();
        until(&mut evt_rx, &mut notes, |e| {
            matches!(e, AppEvent::Finished { .. })
        })
        .await;
        until(&mut evt_rx, &mut notes, |e| {
            matches!(e, AppEvent::ChatList(_))
        })
        .await;
    }
    cmd_tx.send(AppCommand::Compact).unwrap();
    until(&mut evt_rx, &mut notes, |e| {
        matches!(e, AppEvent::Compacted { .. })
    })
    .await;
    notes.extend(notes_after_quit(&cmd_tx, &mut evt_rx, handle).await);
    assert_eq!(
        notes.len(),
        1,
        "the turn told it, the roll did not repeat it: {notes:?}"
    );
}

/// The collect keeps the engine's figure off the usage chunk (§3.1); a stream
/// that ended short — cancelled, or an error after the usage — carries none.
#[tokio::test]
async fn the_collect_keeps_the_figure_only_off_a_stream_that_ended() {
    use crate::shared::api::FinishReason;
    let request = || ChatRequest {
        continue_final: false,
        output_schema: None,
        system: None,
        messages: Vec::new(),
        sampling: Default::default(),
        tools: Vec::new(),
        ..Default::default()
    };
    let scripted =
        |chunks: Vec<ChatChunk>| Arc::new(MockBackend::scripted(chunks)) as Arc<dyn EngineBackend>;

    let whole = scripted(vec![
        ChatChunk::Text("сводка".into()),
        ChatChunk::Usage(usage_with(FAST)),
        ChatChunk::Finished(FinishReason::Stop),
    ]);
    let c = collect_roll(&whole, request(), CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(c.text, "сводка");
    assert_eq!(
        c.usage.and_then(|u| u.prefill).map(|p| (p.tokens, p.ms)),
        Some((1466, 628))
    );
    assert!(!c.cancelled && !c.truncated);

    let cut = scripted(vec![
        ChatChunk::Text("сво".into()),
        ChatChunk::Finished(FinishReason::Cancelled),
    ]);
    let c = collect_roll(&cut, request(), CancellationToken::new())
        .await
        .unwrap();
    assert!(c.cancelled, "read as a cut, not a summary");
    assert!(c.usage.is_none(), "the usage chunk never came");

    let broken = scripted(vec![
        ChatChunk::Text("сво".into()),
        ChatChunk::Usage(usage_with(SLOW)),
        ChatChunk::Error {
            message: "boom".into(),
            transient: false,
        },
        ChatChunk::Finished(FinishReason::Error),
    ]);
    assert!(
        collect_roll(&broken, request(), CancellationToken::new())
            .await
            .is_err(),
        "an error is an error, whatever arrived before it"
    );
}

/// The roll's figure rides its landing like every silent task's
/// (docs/research/loop-timings.md §3.3): a summary discarded for a vanished
/// boundary was still a prompt the engine processed at its speed, and the
/// landing offers it (roll-timings R3).
#[tokio::test]
async fn a_discarded_summarys_landing_still_offers_the_sample() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(3);
    orch.config.engine.mode = ServerMode::External;
    orch.slots.pretend_known(Some(1));
    orch.begin_bg(BackgroundKind::Compaction, CancellationToken::new(), None);
    let _ = drain(&mut rx);

    orch.handle_compact_result(CompactResult {
        origin: CompactOrigin::Manual,
        chat_id,
        boundary_id: Uuid::new_v4(), // never belonged to this chat
        rolls: 1,
        prefill: Some(SLOW),
        text: Ok("сводка".into()),
    });

    assert!(chat_of(&orch, chat_id).compaction.is_none());
    let events = drain(&mut rx);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, AppEvent::Notice(t) if t.contains(ROUTE))),
        "the engine's figure, whatever became of the text: {events:?}"
    );
}

/// The roll records its exact usage beside the estimate its reservation was
/// priced from, as every loop's round does (docs/research/roll-usage-calibration.md
/// §3.2): the budget's density is exact over estimate once the stream has
/// reached its usage chunk.
#[tokio::test]
async fn a_roll_records_its_usage_for_the_budget() {
    let (_d, mut orch, _rx, _chat_id, backend) = orch_with_history(3);
    orch.config.compaction = CompactionSettings {
        enabled: true,
        tail_tokens: 1,
        ..Default::default()
    };
    backend.report_usage(TokenUsage {
        prompt_tokens: 100_000,
        completion_tokens: 3,
        reasoning_tokens: 0,
        prefill: None,
        ..Default::default()
    });
    let budget = orch.session_budget();
    assert_eq!(
        budget.density(crate::shared::session_budget::Shape::Roll),
        1.0,
        "nothing recorded yet"
    );

    orch.handle_compact();
    assert!(
        orch.bg_running(BackgroundKind::Compaction),
        "the roll started"
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while budget.density(crate::shared::session_budget::Shape::Roll) == 1.0
        && std::time::Instant::now() < deadline
    {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let rolls = backend.rolls();
    assert_eq!(rolls.len(), 1, "one roll streamed");
    let estimate = super::super::generation::estimate_prompt_tokens(&rolls[0]);
    assert!(estimate > 0);
    let expected = 100_000.0 / estimate as f64;
    assert!(
        (budget.density(crate::shared::session_budget::Shape::Roll) - expected).abs() < 1e-9,
        "exact over the roll's own estimate: {} against {expected}",
        budget.density(crate::shared::session_budget::Shape::Roll)
    );
    assert_eq!(
        budget.density(crate::shared::session_budget::Shape::Turn),
        1.0,
        "the roll's record is the roll's kind's (title-impersonation-usage §3.1)"
    );
}

// ---------- a prompt the server cut in silence (docs/research/prompt-cut-detection.md) ----------

use super::super::prompt_cut::{PromptCut, RequestShape};
use super::subagent::{Script, ScriptRecorder};
use crate::shared::session_budget::Shape;

/// A turn's last round, cut: the server processed `processed` of at least `held`.
fn cut_usage(processed: u32, held: u64) -> Option<TurnUsage> {
    Some(TurnUsage {
        prompt_tokens: processed,
        completion_tokens: 10,
        prefill: None,
        cut: Some(PromptCut { processed, held }),
    })
}

/// One scripted round reporting `prompt` tokens: a call to a tool when `call`,
/// else a reply.
fn round(prompt: u32, call: bool) -> Script {
    let mut chunks = vec![if call {
        ChatChunk::ToolCall(crate::shared::api::contract::ToolCallDelta {
            thought_signature: None,
            index: 0,
            id: Some(format!("c{prompt}")),
            name: Some("probe".into()),
            arguments: "{}".into(),
        })
    } else {
        ChatChunk::Text("ответ".into())
    }];
    chunks.push(ChatChunk::Usage(TokenUsage {
        prompt_tokens: prompt,
        completion_tokens: 5,
        reasoning_tokens: 0,
        prefill: None,
        ..Default::default()
    }));
    chunks.push(ChatChunk::Finished(if call {
        crate::shared::api::FinishReason::ToolCalls
    } else {
        crate::shared::api::FinishReason::Stop
    }));
    Script {
        chunks,
        hang: false,
    }
}

/// A bare orchestrator on a scripted engine, its profile offering the default
/// tools — so a turn's rounds carry schemas, and the round limit's final round
/// drops them. No title, which would take a script out of turn.
fn scripted(mode: ServerMode, scripts: Vec<Script>) -> (HistoryFixture, Arc<ScriptRecorder>) {
    let (d, mut orch, rx, chat_id, backend) = orch_with_history(1);
    orch.config = no_auto_cfg();
    orch.config.engine.mode = mode;
    orch.profiles[0].enabled_tools = crate::features::tools::default_tool_ids();
    let script = ScriptRecorder::new(scripts);
    orch.engines.backend = Some(script.clone() as Arc<dyn EngineBackend>);
    ((d, orch, rx, chat_id, backend), script)
}

/// Runs one turn on a bare orchestrator to its result — not yet landed, so a
/// test sees what the turn reported before the orchestrator acts on it.
async fn turn_result(orch: &mut Orchestrator, text: &str) -> super::super::generation::GenResult {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    orch.done_tx = tx;
    orch.handle_send(text.into());
    loop {
        let message = tokio::time::timeout(std::time::Duration::from_secs(5), rx.recv())
            .await
            .expect("the turn ends")
            .expect("a result");
        if let super::super::generation::GenMessage::Done(res) = message {
            return res;
        }
    }
}

fn notes_of(rx: &mut UnboundedReceiver<AppEvent>) -> Vec<String> {
    drain(rx)
        .into_iter()
        .filter_map(|e| match e {
            AppEvent::Notice(t) => Some(t),
            _ => None,
        })
        .collect()
}

/// Within a turn a round's request only grows, so a round the server reports
/// less of than the round before it was cut — Ollama's prompt cut, to half
/// its window (§3.1). The turn carries the cut; the round's figure is kept out
/// of the session budget's calibration; the landing says it once.
// Spawns: a turn runs in its own task.
#[tokio::test]
async fn a_round_reported_short_of_the_one_before_was_cut() {
    let ((_d, mut orch, mut rx, _chat, _), script) = scripted(
        ServerMode::External,
        vec![round(30_000, true), round(10_270, false)],
    );
    let res = turn_result(&mut orch, "вопрос").await;
    let usage = res.usage.expect("the rounds reported usage");
    assert_eq!(usage.prompt_tokens, 10_270);
    let cut = usage.cut.expect("the second round was cut");
    assert_eq!(cut.processed, 10_270);
    assert!(cut.held >= 30_000, "the round before bounds it: {cut:?}");

    let first = super::super::generation::estimate_prompt_tokens(&script.requests()[0]);
    assert_eq!(
        orch.session_budget().density(Shape::Turn),
        30_000.0 / first as f64,
        "the first round's ratio stands — the cut one was not recorded"
    );

    let _ = drain(&mut rx);
    orch.context.set_server(ServerKind::Ollama);
    orch.handle_done(res);
    let told = notes_of(&mut rx);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].contains("10270")
            && told[0].contains("OLLAMA_CONTEXT_LENGTH")
            && told[0].contains("/regen"),
        "the figure, the setting and the way back: {}",
        told[0]
    );
}

/// llama-server refuses an overlong prompt rather than cut it, and a cloud
/// counts its cache apart: nothing but an external server is judged.
// Spawns: a turn runs in its own task.
#[tokio::test]
async fn a_managed_servers_rounds_are_not_judged() {
    let ((_d, mut orch, mut rx, _chat, _), _script) = scripted(
        ServerMode::Managed,
        vec![round(30_000, true), round(10_270, false)],
    );
    let res = turn_result(&mut orch, "вопрос").await;
    assert_eq!(res.usage.and_then(|u| u.cut), None);
    assert!(res.anchor.is_none(), "nothing kept to bound the next turn");
    let _ = drain(&mut rx);
    orch.handle_done(res);
    assert!(notes_of(&mut rx).is_empty());
}

/// The round limit's final round goes without the tool schemas, so it is
/// smaller than the round before it and was not cut: other tools, no bound.
// Spawns: a turn runs in its own task.
#[tokio::test]
async fn the_final_round_without_tools_is_not_a_cut() {
    let ((_d, mut orch, _rx, _chat, _), script) = scripted(
        ServerMode::External,
        vec![round(3000, true), round(3100, true), round(1000, false)],
    );
    orch.config.max_tool_rounds = 1;
    let res = turn_result(&mut orch, "вопрос").await;
    let requests = script.requests();
    assert_eq!(requests.len(), 3, "two rounds and the final one");
    assert!(!requests[1].tools.is_empty() && requests[2].tools.is_empty());
    assert_eq!(res.usage.and_then(|u| u.cut), None);
}

/// Across turns the chat's previous request bounds the next one when the next
/// extends it (§3.1): the landing keeps it, the next turn starts from it.
// Spawns: a turn runs in its own task.
#[tokio::test]
async fn the_previous_turn_bounds_the_next() {
    async fn second_turn(reported: u32) -> Option<PromptCut> {
        let ((_d, mut orch, _rx, _chat, _), _script) = scripted(
            ServerMode::External,
            vec![round(3500, false), round(reported, false)],
        );
        let first = turn_result(&mut orch, "первый").await;
        assert!(first.anchor.is_some(), "an external server's turn is kept");
        orch.handle_done(first);
        turn_result(&mut orch, "второй").await.usage?.cut
    }
    let cut = second_turn(2051)
        .await
        .expect("half a 4096 window after 3500");
    assert!(cut.held >= 3500, "{cut:?}");
    assert_eq!(second_turn(3600).await, None, "a grown prompt is no cut");
}

/// A cut turn was over the server's window whatever the window is: it folds
/// even when no window is known — Ollama's first turn, before `/api/ps` has
/// it — and the note then says to ask again once the fold lands.
// Spawns: a roll starts a task.
#[tokio::test]
async fn a_cut_turn_folds_without_a_known_window() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(3);
    orch.config = compact_cfg(1);
    orch.config.engine.mode = ServerMode::External;
    assert_eq!(orch.context_budget(), None, "no window known");
    let _ = drain(&mut rx);

    assert!(!orch.maybe_auto_compact(chat_id, usage(1027, 10)));
    assert!(
        !orch.bg_running(BackgroundKind::Compaction),
        "no window, no cut: nothing to measure against"
    );

    assert!(orch.maybe_auto_compact(chat_id, cut_usage(1027, 3000)));
    assert!(
        orch.bg_running(BackgroundKind::Compaction),
        "the fold started"
    );
    orch.note_prompt_cut(
        PromptCut {
            processed: 1027,
            held: 3000,
        },
        true,
    );
    // No server named: the words name no product.
    let folding = orch.ui_locale().tf(
        "ui.notice.prompt_cut_folding.other",
        &[("processed", "1027"), ("held", "3000")],
    );
    assert_eq!(
        notes_of(&mut rx),
        vec![folding],
        "the variant with the fold"
    );
}

/// Once per server session, like the window note; again after `Ready`; never
/// of a managed server.
#[test]
fn the_cut_note_is_said_once_per_server_session() {
    let (_d, mut orch, mut rx, _chat_id, _backend) = orch_with_history(1);
    let _ = drain(&mut rx);
    let cut = PromptCut {
        processed: 2051,
        held: 3600,
    };
    orch.note_prompt_cut(cut, false);
    assert!(notes_of(&mut rx).is_empty(), "a managed server is not told");

    orch.config.engine.mode = ServerMode::External;
    orch.note_prompt_cut(cut, false);
    let told = notes_of(&mut rx);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].contains("2051") && told[0].contains("3600"),
        "{}",
        told[0]
    );
    orch.note_prompt_cut(cut, false);
    assert!(notes_of(&mut rx).is_empty(), "once per server session");

    orch.engines
        .set_chat_status(crate::shared::server::ServerStatus::Ready);
    orch.note_prompt_cut(cut, false);
    assert_eq!(notes_of(&mut rx).len(), 1, "a new session, told again");
}

/// In a cut turn the window note is not said: its figure would be the cut one,
/// and the cut's note names the same setting.
#[test]
fn the_window_note_waits_out_a_cut_turn() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(0, 75);
    orch.config.engine.mode = ServerMode::External;
    orch.config.compaction.context_tokens = Some(4096);
    let _ = drain(&mut rx);

    assert!(!orch.maybe_auto_compact(chat_id, cut_usage(2051, 4300)));
    assert!(
        notes_of(&mut rx).is_empty(),
        "nothing to fold, nothing said"
    );

    orch.maybe_auto_compact(chat_id, usage(3503, 10));
    assert_eq!(
        notes_of(&mut rx).len(),
        1,
        "an uncut turn over 75 % is told"
    );
}

/// Each note names the setting of the server it is about, and what that
/// server's silent cut loses (docs/research/local-servers.md F1): Ollama's
/// variable, LM Studio's Context Length and the `lms` line with the configured
/// model, and for any other server no product at all.
#[test]
fn the_notes_name_the_server_they_are_about() {
    let (_d, mut orch, mut rx, chat_id, _backend) = orch_with_history(1);
    orch.config = auto_cfg(0, 75);
    orch.config.engine.mode = ServerMode::External;
    orch.config.engine.external.model_name = Some("google_gemma-4-e4b-it".into());
    orch.config.compaction.context_tokens = Some(4096);
    let cut = PromptCut {
        processed: 2809,
        held: 4300,
    };
    let mut told = |orch: &mut Orchestrator, server: ServerKind| -> Vec<String> {
        // A new server session, so each note is said again.
        orch.engines
            .set_chat_status(crate::shared::server::ServerStatus::Ready);
        orch.context.set_server(server);
        let _ = drain(&mut rx);
        orch.maybe_auto_compact(chat_id, usage(3503, 10));
        orch.note_prompt_cut(cut, false);
        notes_of(&mut rx)
    };

    let ollama = told(&mut orch, ServerKind::Ollama);
    assert_eq!(ollama.len(), 2, "{ollama:?}");
    assert!(
        ollama.iter().all(|t| t.contains("OLLAMA_CONTEXT_LENGTH")),
        "{ollama:?}"
    );

    let lm_studio = told(&mut orch, ServerKind::LmStudio);
    assert_eq!(lm_studio.len(), 2, "{lm_studio:?}");
    for text in &lm_studio {
        assert!(
            text.contains("Context Length")
                && text.contains("lms unload google_gemma-4-e4b-it")
                && text.contains("lms load google_gemma-4-e4b-it -c 16384")
                && !text.contains("OLLAMA"),
            "{text}"
        );
    }

    let other = told(&mut orch, ServerKind::Other);
    assert_eq!(other.len(), 2, "{other:?}");
    for text in &other {
        assert!(
            !text.contains("OLLAMA") && !text.contains("LM Studio") && text.contains("4"),
            "{text}"
        );
    }
}

/// Which server it is lands with the window, in the same answer, and is
/// forgotten with it when the engine changes — a note about the next engine
/// must not name the last one's setting.
#[test]
fn the_server_lands_with_the_window_and_goes_with_the_engine() {
    let (_d, mut orch, _rx, _chat_id, _backend) = orch_with_history(1);
    assert_eq!(
        orch.context.server(),
        ServerKind::Other,
        "nothing has answered"
    );
    let epoch = orch.context.epoch();
    orch.handle_budget_result(
        epoch,
        super::super::compaction::EngineFacts {
            budget: Some(4096),
            caps: None,
            server: ServerKind::LmStudio,
        },
    );
    assert_eq!(orch.context.server(), ServerKind::LmStudio);

    orch.context.invalidate();
    assert_eq!(orch.context.server(), ServerKind::Other, "another engine");
}

/// A turn's last request is kept per chat for the engine that measured it: an
/// engine change forgets it, and a turn that ran across the change does not
/// bring the old engine's back.
#[test]
fn a_kept_request_is_forgotten_with_the_engine() {
    let (_d, mut orch, _rx, chat_id, _backend) = orch_with_history(1);
    let anchor = || RequestShape::of(&ChatRequest::default(), Some("m")).served(100);
    let (epoch, none) = orch.context.anchor_for(chat_id);
    assert!(none.is_none());
    orch.context.keep_anchor(epoch, chat_id, anchor());
    assert!(orch.context.anchor_for(chat_id).1.is_some());

    orch.context.invalidate();
    assert!(orch.context.anchor_for(chat_id).1.is_none(), "forgotten");
    orch.context.keep_anchor(epoch, chat_id, anchor());
    assert!(
        orch.context.anchor_for(chat_id).1.is_none(),
        "measured on the engine that is gone"
    );
}
