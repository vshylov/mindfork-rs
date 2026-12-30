//! Orchestrator tests (no UI, no real model): the generation state machine, races,
//! the agentic loop, sampling priorities, list/profile/RAG operations.

use super::engines::EngineManager;
use super::impersonation::{build_impersonation_request, swap_role_message};
use super::request::{PromptContext, build_request};
use super::restart_queue::RestartQueue;
use super::save_queue::SaveQueue;
use super::title::{TitleOrigin, TitleResult, salvage_title_source};
use super::*;

use crate::app::events::RagProgress;
use crate::entities::chat::FeedView;
use crate::entities::message::{Message, MessageRole};
use crate::features::profiles::ProfileEdit;
use crate::shared::api::{ChatChunk, Embedder, EngineBackend};

use crate::app::supervisor::MockSupervisor;
use crate::shared::api::mock::{MockBackend, MockEmbedder};
use crate::shared::paths::Paths;

/// What a search hit's activation carries: the message the feed is put on and
/// the query highlighted inside it.
#[derive(Debug, PartialEq)]
struct Jump {
    message: Uuid,
    query: String,
}

/// The jump an activation's landing asks for; `None` for every other landing.
fn jump_of(landing: FeedLanding) -> Option<Jump> {
    match landing {
        FeedLanding::Jump { message, query } => Some(Jump { message, query }),
        _ => None,
    }
}

fn test_embedder() -> Arc<dyn Embedder> {
    Arc::new(MockEmbedder::new(16))
}

/// The default config with the **automatic chat titling off** (spec §11.2).
///
/// For tests whose engine is a finite script or a last-request capture: the
/// title request the first exchange fires (on by default) would consume a
/// scripted entry out of turn or overwrite the captured request. The trigger
/// itself is covered in `tests/title.rs`, on the real default config.
fn no_auto_cfg() -> AppConfig {
    let mut cfg = AppConfig::default();
    cfg.interface.auto_title = crate::shared::config::AutoTitleMode::Off;
    // The reply cap is **pinned** here rather than inherited from the shipped
    // default. It is not cosmetic: every stream reserves its cap in the managed
    // server's shared KV pool (admission-by-budget §4.2), so the admission suites
    // measure concurrency in units of this number — and when the shipped default
    // rose to 16384 to stop reasoning models truncating their answers
    // (docs/research/robustness-and-defaults.md F5), two of them changed verdict
    // for a reason that had nothing to do with what they test.
    cfg.default_sampling.max_tokens = Some(2048);
    cfg
}

/// An engine that remembers the last request it was given and replies with a fixed
/// text — lets a test assert what actually *reached the model*, which is the only way to
/// check an injection (a file in the system prompt, an image on a message) rather than
/// the bookkeeping around it.
///
/// Shared by the attachment and image suites: they ask the same question of the same
/// object, and two copies would drift apart exactly where they must not.
pub(super) struct CapturingBackend {
    pub(super) last: std::sync::Mutex<Option<crate::shared::api::ChatRequest>>,
}

impl CapturingBackend {
    pub(super) fn new() -> Arc<Self> {
        Arc::new(Self {
            last: std::sync::Mutex::new(None),
        })
    }

    /// The last request the engine was handed. Panics if no turn has run — a test that
    /// asserts on "the request" when there was none is broken, not passing.
    pub(super) fn last_request(&self) -> crate::shared::api::ChatRequest {
        self.last.lock().unwrap().clone().expect("a request")
    }
}

#[async_trait::async_trait]
impl EngineBackend for CapturingBackend {
    async fn chat_stream(
        &self,
        req: crate::shared::api::ChatRequest,
        _cancel: tokio_util::sync::CancellationToken,
    ) -> anyhow::Result<crate::shared::api::contract::ChatStream> {
        *self.last.lock().unwrap() = Some(req);
        let s = async_stream::stream! {
            yield ChatChunk::Text("ок".to_string());
            yield ChatChunk::Finished(crate::shared::api::FinishReason::Stop);
        };
        Ok(Box::pin(s))
    }
}

/// Like [`spawn_orch_cfg`], but hands the [`MockSupervisor`] back too — for tests that
/// inspect what the orchestrator *asked of* it: how often a server was raised, and with
/// which resolved key (`MockSupervisor::chat_keys`).
fn spawn_orch_sup(
    config: AppConfig,
) -> (
    tempfile::TempDir,
    Arc<MockSupervisor>,
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    let dir = tempfile::tempdir().unwrap();
    let sup = Arc::new(MockSupervisor::with_backend(None));
    let storage = Arc::new(Storage::open(Paths::with_root(dir.path())).unwrap());
    let (cmd_tx, cmd_rx) = unbounded_channel();
    let (evt_tx, evt_rx) = unbounded_channel();
    let handle = tokio::spawn(run(OrchestratorDeps {
        cmd_rx,
        evt_tx,
        storage,
        config,
        supervisor: sup.clone(),
        default_language: crate::shared::i18n::Lang::default(),
        extra_tools: Vec::new(),
    }));
    (dir, sup, cmd_tx, evt_rx, handle)
}

/// Spins up the orchestrator on a temp storage. Returns the channels and a handle.
fn spawn_orch(
    backend: Option<Arc<dyn EngineBackend>>,
) -> (
    tempfile::TempDir,
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    spawn_orch_cfg(backend, AppConfig::default())
}

/// Like [`spawn_orch`], but with a given config (max_tool_rounds, etc.).
fn spawn_orch_cfg(
    backend: Option<Arc<dyn EngineBackend>>,
    config: AppConfig,
) -> (
    tempfile::TempDir,
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    let dir = tempfile::tempdir().unwrap();
    // Deliberately **file-backed**, even though this fixture never restarts:
    // roughly thirty tests built on it reopen storage afterwards
    // (`Storage::open(Paths::with_root(&root))`) to assert what reached disk.
    // In-memory would not merely fail them — the ones asserting *absence*
    // (`removing_an_attachment_drops_its_index`, `an_inline_file_is_not_indexed`)
    // would keep passing against an always-empty store, i.e. pass vacuously.
    // Measured while trying: 6 of those tests failed outright and 2 more passed
    // for the wrong reason. `bare_orch_rx` and `orchestrator::rag::test_deps`
    // are in memory because no test on them reopens storage.
    let (cmd_tx, evt_rx, handle) = spawn_orch_at(dir.path(), backend, config);
    (dir, cmd_tx, evt_rx, handle)
}

/// Like [`spawn_orch_cfg`], with instrumented tools registered on top of the
/// standard set (`OrchestratorDeps::extra_tools`) — the concurrent-segment
/// tests need a read that counts and delays inside a real turn.
fn spawn_orch_tools(
    backend: Option<Arc<dyn EngineBackend>>,
    config: AppConfig,
    extra_tools: Vec<Arc<dyn crate::features::tools::Tool>>,
) -> (
    tempfile::TempDir,
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    let dir = tempfile::tempdir().unwrap();
    let (cmd_tx, evt_rx, handle) = spawn_orch_at_tools(dir.path(), backend, config, extra_tools);
    (dir, cmd_tx, evt_rx, handle)
}

/// Like [`spawn_orch_cfg`], but on an **existing** data root — for two-phase
/// tests that restart the app on the same data (what survived to disk, what a
/// fresh bootstrap makes of it).
///
/// Deliberately **file-backed**, unlike [`spawn_orch_cfg`]: an in-memory
/// database dies with its connection, so a second phase would silently start
/// from an empty `cache.db` and exercise the *rebuild* path instead of the
/// restore one — the test would still pass while covering something else.
fn spawn_orch_at(
    root: &std::path::Path,
    backend: Option<Arc<dyn EngineBackend>>,
    config: AppConfig,
) -> (
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    spawn_orch_at_tools(root, backend, config, Vec::new())
}

/// [`spawn_orch_at`] with instrumented tools on top of the standard set.
fn spawn_orch_at_tools(
    root: &std::path::Path,
    backend: Option<Arc<dyn EngineBackend>>,
    config: AppConfig,
    extra_tools: Vec<Arc<dyn crate::features::tools::Tool>>,
) -> (
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
) {
    let storage = Arc::new(Storage::open(Paths::with_root(root)).unwrap());
    let (cmd_tx, cmd_rx) = unbounded_channel();
    let (evt_tx, evt_rx) = unbounded_channel();
    let deps = OrchestratorDeps {
        cmd_rx,
        evt_tx,
        storage,
        config,
        supervisor: Arc::new(MockSupervisor::with_backend(backend)),
        default_language: crate::shared::i18n::Lang::default(),
        extra_tools,
    };
    let handle = tokio::spawn(run(deps));
    (cmd_tx, evt_rx, handle)
}

/// How long [`wait_for`] waits for its event before it fails the test.
///
/// A minute, where [`generation::wait_for_bounded`] takes five seconds: this bound
/// is under every wait of the suite at once, on every runner, and a wait that is
/// merely slow must not fail. On a paused clock it costs nothing either way — the
/// timer fires the moment the runtime is idle.
const WAIT_BOUND: std::time::Duration = std::time::Duration::from_secs(60);

/// Drains events until the first one matching the predicate (or the channel closes).
///
/// Bounded by [`WAIT_BOUND`]. It used to wait for as long as the channel stayed
/// open, so a regression that stops an event from being sent hung its test instead
/// of failing it, and in CI a hang reads as broken infrastructure (docs/lessons.md
/// §2, recorded six times, each fixed in the one test it bit). Measured with
/// cargo-mutants (docs/research/cargo-mutants.md §10.2): 25 of the 27 mutants that
/// ended in a timeout were this helper, waiting under a handler that did nothing.
async fn wait_for<F: Fn(&AppEvent) -> bool>(
    rx: &mut UnboundedReceiver<AppEvent>,
    pred: F,
) -> Option<AppEvent> {
    let drain = async {
        while let Some(ev) = rx.recv().await {
            if pred(&ev) {
                return Some(ev);
            }
        }
        None
    };
    tokio::time::timeout(WAIT_BOUND, drain)
        .await
        .unwrap_or_else(|_| panic!("no matching event within {WAIT_BOUND:?}"))
}

/// The bound itself: with no event coming and the channel still open, the wait
/// fails the test. The outer timeout is what keeps *this* test from hanging if the
/// bound is ever removed — it then ends without the panic expected, and fails.
#[tokio::test(start_paused = true)]
#[should_panic(expected = "no matching event within")]
async fn a_wait_for_an_event_that_never_comes_fails_instead_of_hanging() {
    let (_tx, mut rx) = unbounded_channel::<AppEvent>();
    let _ = tokio::time::timeout(WAIT_BOUND * 2, wait_for(&mut rx, |_| true)).await;
}

/// Assembles a "bare" orchestrator for unit-testing pure methods (no loop),
/// discarding the event stream.
fn bare_orch() -> (tempfile::TempDir, Orchestrator) {
    let (dir, orch, _rx) = bare_orch_rx();
    (dir, orch)
}

/// Like [`bare_orch`], but also returns the event receiver (to check emission).
fn bare_orch_rx() -> (tempfile::TempDir, Orchestrator, UnboundedReceiver<AppEvent>) {
    let dir = tempfile::tempdir().unwrap();
    // In-memory: a bare orchestrator is built directly and never restarted.
    let storage = Arc::new(Storage::open_in_memory(Paths::with_root(dir.path())).unwrap());
    let (evt_tx, evt_rx) = unbounded_channel();
    let (done_tx, _done_rx) = unbounded_channel();
    let (status_tx, _status_rx) = unbounded_channel();
    let (title_tx, _title_rx) = unbounded_channel();
    let (imp_status_tx, _imp_status_rx) = unbounded_channel();
    let (embed_status_tx, _embed_status_rx) = unbounded_channel();
    let (imp_done_tx, _imp_done_rx) = unbounded_channel();
    let config = AppConfig {
        default_sampling: SamplingConfig {
            temperature: Some(0.1),
            ..Default::default()
        },
        ..Default::default()
    };
    let registry = Arc::new(build_registry(&config, storage.json().sandbox_dir(), None));
    // The server manager: immediately "ready" with a test embedder (as the bare
    // orchestrator used to be). Tests set the chat engine themselves when needed.
    let mut engines = EngineManager::new(
        Arc::new(MockSupervisor::with_backend(None)),
        status_tx,
        imp_status_tx,
        embed_status_tx,
    );
    engines.server_status = ServerStatus::Ready;
    engines.embedder = test_embedder();
    let orch = Orchestrator {
        evt_tx,
        engines,
        mcp: McpManager::new(unbounded_channel().0),
        confirm: None,
        inflight: None,
        background_runs: Vec::new(),
        bg_run_tx: unbounded_channel().0,
        background_slots: Arc::new(super::generation::BackgroundSlots::new(
            crate::shared::config::DEFAULT_SUBAGENT_BACKGROUND_MAX,
        )),
        index_board: Arc::new(crate::features::attachment_index::IndexBoard::new()),
        story_board: Arc::default(),
        pending_landings: Vec::new(),
        session_budget_memo: None,
        writer_budget_memo: None,
        imp_cancel: None,
        imp_gen: None,
        imp_done_tx,
        budget_tx: unbounded_channel().0,
        context: Default::default(),
        images_withheld_noted: Default::default(),
        model_tx: unbounded_channel().0,
        model: Default::default(),
        slots_tx: unbounded_channel().0,
        slots: Default::default(),
        tts_cancel: None,
        tts_gen: None,
        tts_playback: None,
        tts_done_tx: unbounded_channel().0,
        tts_formats: Default::default(),
        greeting_shown: std::collections::HashMap::new(),
        auto_speech_failed: false,
        stt_memo: Default::default(),
        stt_failed: false,
        storage,
        config,
        registry,
        title_tx,
        // No loop drains this either: compaction tests that need a roll's result
        // go through `spawn_orch_cfg` (the real `run` loop), the ones about
        // *applying* one call `handle_compact_result` directly.
        compact_tx: unbounded_channel().0,
        profiles: Vec::new(),
        chats: Vec::new(),
        active_id: None,
        gen_state: GenState::Idle,
        done_tx,
        rag_cancel: None,
        // The bare orchestrator has no loop draining this channel; attachment
        // tests go through `spawn_orch` (the real `run` loop) end to end.
        attach_tx: unbounded_channel().0,
        // Same for images: staging is exercised through the real loop.
        image_tx: unbounded_channel().0,
        draw_tx: unbounded_channel().0,
        name_tx: unbounded_channel().0,
        name_board: crate::features::image_name::NameBoard::new(),
        parked: None,
        // And launches: what the bare tests assert is the plan and the landing, each
        // called directly (`plan_open`, `handle_open_result`).
        open_tx: unbounded_channel().0,
        staged_images: Default::default(),
        bg: std::collections::HashMap::new(),
        bg_done_tx: unbounded_channel().0,
        consolidate_counts: std::collections::HashMap::new(),
        self_consolidate_counts: std::collections::HashMap::new(),
        followup_next: None,
        focused: None,
        ntfy_failed_noted: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        saves: SaveQueue::default(),
        restarts: RestartQueue::default(),
        default_language: crate::shared::i18n::Lang::default(),
        extra_tools: Vec::new(),
        bots: std::collections::HashMap::new(),
        bridge_tx: unbounded_channel().0,
        seats: std::collections::HashMap::new(),
        seat_evt_tx: unbounded_channel().0,
        bridge_waiting: std::collections::HashMap::new(),
        bridge_unanswered: Default::default(),
    };
    (dir, orch, evt_rx)
}

/// A bare orchestrator holding one chat with `messages` — the shared opening
/// of non-async tests that need a conversation in place (title, the list's
/// fold), under the same fixture rule.
fn bare_with_chat(
    messages: Vec<Message>,
) -> (
    tempfile::TempDir,
    Orchestrator,
    UnboundedReceiver<AppEvent>,
    Uuid,
) {
    let (d, mut orch, rx) = bare_orch_rx();
    let profile = Profile::new("P", "sys");
    let mut chat = Chat::from_profile(&profile, "Новый чат");
    for m in messages {
        chat.push_message(m);
    }
    let chat_id = chat.id;
    orch.profiles.push(profile);
    orch.chats.push(chat);
    (d, orch, rx, chat_id)
}

/// An assistant message carrying one sub-agent transcript on its record, plus
/// the run's id — the opening of a test that needs a chat with a child
/// (spec §9.3.2).
fn carrier_with_run(title: &str, texts: &[&str]) -> (Message, Uuid) {
    let run = crate::entities::subagent::SubagentRun::fixture(title, texts);
    let run_id = run.id;
    let mut carrier = Message::assistant("делегировал");
    carrier.tool_calls = vec![run.on_record()];
    (carrier, run_id)
}

/// Enables the whole tool catalog on the profile (including the control followup/
/// rewrite tools) — for control-tool tests. Returns the profile's id.
async fn enable_all_tools(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
) -> Uuid {
    use crate::features::tools::all_tool_ids;
    let pl = wait_for(evt_rx, |e| matches!(e, AppEvent::ProfileList(_)))
        .await
        .unwrap();
    let pid = match pl {
        AppEvent::ProfileList(v) => v[0].id,
        _ => unreachable!(),
    };
    cmd_tx
        .send(AppCommand::UpdateProfile {
            id: pid,
            edit: Box::new(ProfileEdit {
                enabled_tools: Some(all_tool_ids()),
                ..Default::default()
            }),
        })
        .unwrap();
    pid
}

/// The real chat engine from `MINDFORK_ENGINE_URL` (for end-to-end smokes against a live
/// model). `None` — the variable isn't set (the test is skipped).
///
/// **Wrapped in `RetryBackend`, exactly as the supervisor wraps an external
/// server** (spec §6.8). Without this the whole live e2e set would bypass the
/// decorator that sits on every real cloud and external turn — it would be covered
/// by unit tests alone, and a mistake in how it hands a stream over (the head it
/// replays, the commit point, the delegated `context_budget` the compaction trigger
/// reads) would not show up against a real model. Since this backend does not fail
/// transiently in practice, the wrapper is invisible here apart from being
/// exercised.
fn live_backend() -> Option<Arc<dyn EngineBackend>> {
    let client = crate::shared::api::live_client("MINDFORK_ENGINE_URL", "MINDFORK_ENGINE_KEY")?;
    Some(crate::shared::api::retry::RetryBackend::wrap(Arc::new(
        client,
    )))
}

/// The real embedder from `MINDFORK_EMBED_URL` (for live smokes — bge-m3 etc.);
/// `None` when unset → the live smoke falls back to the test `MockEmbedder`.
fn live_embedder() -> Option<Arc<dyn Embedder>> {
    let client = crate::shared::api::live_client("MINDFORK_EMBED_URL", "MINDFORK_EMBED_KEY")?;
    Some(Arc::new(client) as Arc<dyn Embedder>)
}

/// The tuple of a spun-up orchestrator (like [`spawn_orch`]): the data directory,
/// the command channel, the event receiver, the loop's handle.
type OrchHandle = (
    tempfile::TempDir,
    UnboundedSender<AppCommand>,
    UnboundedReceiver<AppEvent>,
    tokio::task::JoinHandle<()>,
);

/// Spins up the orchestrator for a live smoke: chat from `MINDFORK_ENGINE_URL`, an
/// embedder from `MINDFORK_EMBED_URL` (a real server; otherwise a deterministic `MockEmbedder`).
/// `None` when `MINDFORK_ENGINE_URL` is unset (the smoke is skipped).
fn spawn_orch_live() -> Option<OrchHandle> {
    spawn_orch_live_cfg(AppConfig::default())
}

/// Like [`spawn_orch_live`], but with an explicit config (e.g. an MCP host enabled
/// with a real server for an e2e smoke).
fn spawn_orch_live_cfg(config: AppConfig) -> Option<OrchHandle> {
    spawn_orch_live_with(config, true)
}

/// Like [`spawn_orch_live_cfg`], but deliberately **without** an embedder, even
/// when `MINDFORK_EMBED_URL` is set.
///
/// For smokes that must exercise a path the model would otherwise be able to
/// shortcut. With an embedder present a by-reference attachment gets indexed,
/// and `attachment_search` becomes a legitimate — often better — route, so
/// "the model paged through the file" stops being a property of the code and
/// becomes a property of the model's mood that day. Removing the embedder
/// removes the alternative instead of hoping it is not taken.
///
/// Note `MockSupervisor::with_backend_no_embedder`: passing `None` as the
/// embedder is **not** enough, since the mock then falls back to a
/// `MockEmbedder` and the attachment still gets indexed.
fn spawn_orch_live_no_embed(config: AppConfig) -> Option<OrchHandle> {
    spawn_orch_live_with(config, false)
}

fn spawn_orch_live_with(config: AppConfig, with_embedder: bool) -> Option<OrchHandle> {
    spawn_orch_live_paths(config, with_embedder, None)
}

/// Like [`spawn_orch_live_cfg`], with the sandbox at `sandbox` — a provisioned
/// `MINDFORK_SANDBOX_DIR` — rather than the temporary data root's empty one
/// (docs/history/sandbox-file-exchange.md §11 S13).
fn spawn_orch_live_sandbox(config: AppConfig, sandbox: std::path::PathBuf) -> Option<OrchHandle> {
    spawn_orch_live_paths(config, true, Some(sandbox))
}

fn spawn_orch_live_paths(
    config: AppConfig,
    with_embedder: bool,
    sandbox: Option<std::path::PathBuf>,
) -> Option<OrchHandle> {
    let backend = live_backend()?;
    let supervisor: Arc<dyn crate::app::supervisor::ServerSupervisor> = if with_embedder {
        Arc::new(MockSupervisor::with_backend_and_embedder(
            Some(backend),
            live_embedder(),
        ))
    } else {
        Arc::new(MockSupervisor::with_backend_no_embedder(Some(backend)))
    };
    let dir = tempfile::tempdir().unwrap();
    let mut paths = Paths::with_root(dir.path());
    if let Some(sandbox) = sandbox {
        paths = paths.with_sandbox_dir(sandbox);
    }
    let storage = Arc::new(Storage::open(paths).unwrap());
    let (cmd_tx, cmd_rx) = unbounded_channel();
    let (evt_tx, evt_rx) = unbounded_channel();
    let deps = OrchestratorDeps {
        cmd_rx,
        evt_tx,
        storage,
        config,
        supervisor,
        default_language: crate::shared::i18n::Lang::default(),
        extra_tools: Vec::new(),
    };
    let handle = tokio::spawn(run(deps));
    Some((dir, cmd_tx, evt_rx, handle))
}

/// Drains events until `Finished` (or the channel closes), flagging whether a
/// `pred`-matching event occurred along the way. For control-tool end-to-end smokes.
async fn drain_until_finished<F: Fn(&AppEvent) -> bool>(
    rx: &mut UnboundedReceiver<AppEvent>,
    pred: F,
) -> bool {
    let mut saw = false;
    while let Some(ev) = rx.recv().await {
        if pred(&ev) {
            saw = true;
        }
        if matches!(ev, AppEvent::Finished { .. }) {
            break;
        }
    }
    saw
}

/// How a live turn ended, said in the log whatever the smoke asserts next. An
/// empty reply with no calls reads the same to an assertion whether the model
/// chose not to act, thought until the cap (`Length`) or the engine failed —
/// on Qwen in CI a five-minute empty turn failed as "expected
/// update_user_model" and nothing in the log could say which
/// (docs/journal/tools.md, "a background run is started by its call").
#[derive(Default)]
struct TurnTrace {
    thoughts: usize,
    errors: Vec<String>,
}

impl TurnTrace {
    /// Takes the events the helpers do not collect themselves.
    fn observe(&mut self, ev: &AppEvent) {
        match ev {
            AppEvent::Thoughts { text, .. } => self.thoughts += text.chars().count(),
            AppEvent::Error(e) => self.errors.push(e.clone()),
            _ => {}
        }
    }

    fn report(&self, reason: &crate::shared::api::FinishReason, reply: &str, calls: usize) {
        eprintln!(
            "turn ended {reason:?}: {} chars of reply, {} chars of thoughts, {calls} call(s)",
            reply.chars().count(),
            self.thoughts
        );
        for e in &self.errors {
            eprintln!("  error event: {e}");
        }
    }
}

/// Runs one turn: sends a message, drains events until `Finished`, collecting
/// the reply text and the names of called tools. For live smokes; how the turn
/// ended goes to the log ([`TurnTrace`]).
#[cfg(test)]
async fn run_turn_live(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    text: &str,
) -> (String, Vec<String>) {
    cmd_tx.send(AppCommand::SendMessage(text.into())).unwrap();
    let mut out = String::new();
    let mut tools = Vec::new();
    let mut trace = TurnTrace::default();
    while let Some(ev) = evt_rx.recv().await {
        trace.observe(&ev);
        match &ev {
            AppEvent::Chunk { text, .. } => out.push_str(text),
            AppEvent::ToolCall { name, .. } => tools.push(name.clone()),
            AppEvent::Finished { reason, .. } => {
                trace.report(reason, &out, tools.len());
                break;
            }
            _ => {}
        }
    }
    (out, tools)
}

/// Like [`run_turn_live`], but collects pairs (tool name, result) — to check the
/// result text (e.g. the `add_insight` gate firing).
async fn run_turn_capture(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    text: &str,
) -> (String, Vec<(String, String)>) {
    let (out, calls) = run_turn_capture_args(cmd_tx, evt_rx, text).await;
    (out, calls.into_iter().map(|(n, _, r)| (n, r)).collect())
}

/// Like [`run_turn_capture`], but keeps the call **arguments** too — triples
/// (tool name, arguments, result). Needed when the result's shape depends on
/// what the model passed, so the assertion can be made against the shape it
/// actually chose rather than the one it was expected to choose.
async fn run_turn_capture_args(
    cmd_tx: &UnboundedSender<AppCommand>,
    evt_rx: &mut UnboundedReceiver<AppEvent>,
    text: &str,
) -> (String, Vec<(String, String, String)>) {
    cmd_tx.send(AppCommand::SendMessage(text.into())).unwrap();
    let mut out = String::new();
    let mut calls = Vec::new();
    let mut trace = TurnTrace::default();
    while let Some(ev) = evt_rx.recv().await {
        trace.observe(&ev);
        match &ev {
            AppEvent::Chunk { text, .. } => out.push_str(text),
            AppEvent::ToolCall {
                name,
                arguments,
                result,
                ..
            } => calls.push((name.clone(), arguments.clone(), result.clone())),
            AppEvent::Finished { reason, .. } => {
                trace.report(reason, &out, calls.len());
                break;
            }
            _ => {}
        }
    }
    (out, calls)
}

/// Prepares a bare orchestrator with a profile + an active chat (for F3 edits).
fn orch_with_active_profile() -> (tempfile::TempDir, Orchestrator, Uuid) {
    let (dir, mut orch) = bare_orch();
    let profile = Profile::new("P", "sys");
    let pid = profile.id;
    let chat = Chat::from_profile(&profile, "t");
    let chat_id = chat.id;
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);
    (dir, orch, pid)
}

/// Prepares an orchestrator with a chat (user+assistant) and a profile that enabled the
/// self-model; `auto_reflect_every=1`. Returns `(dir, orch, chat_id)`.
fn orch_ready_for_reflection() -> (tempfile::TempDir, Orchestrator, Uuid) {
    use crate::features::tools::self_model::GET_SELF_MODEL_ID;
    let (dir, mut orch) = bare_orch();
    orch.config.self_model.auto_reflect_every = 1;
    let mut profile = Profile::new("P", "sys");
    profile.enabled_tools = vec![GET_SELF_MODEL_ID.into()];
    let mut chat = Chat::from_profile(&profile, "t");
    chat.push_message(Message::user("привет"));
    chat.push_message(Message::assistant("здравствуй"));
    let chat_id = chat.id;
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);
    (dir, orch, chat_id)
}

/// Prepares an orchestrator with a chat (user+assistant), a profile with the self-model
/// enabled, and two `@self` observation-notes in the DB (the signal "there's something
/// to consolidate"); `auto_consolidate_every=1`. Returns `(dir, orch, chat_id)`.
/// See docs/history/self-model-consolidation.md (stage A1).
fn orch_ready_for_self_consolidation() -> (tempfile::TempDir, Orchestrator, Uuid) {
    use crate::entities::note::Note;
    use crate::features::tools::notes::SELF_NOTE_TAG;
    use crate::features::tools::self_model::GET_SELF_MODEL_ID;
    let (dir, mut orch) = bare_orch();
    orch.config.self_model.auto_consolidate_every = 1;
    let mut profile = Profile::new("P", "sys");
    profile.enabled_tools = vec![
        GET_SELF_MODEL_ID.into(),
        "note_merge".into(),
        "update_self_model".into(),
    ];
    let pid = profile.id;
    let mut chat = Chat::from_profile(&profile, "t");
    chat.push_message(Message::user("привет"));
    chat.push_message(Message::assistant("здравствуй"));
    let chat_id = chat.id;
    // Two observation-notes (@self) — the self-consolidation overview is non-empty (observations ≥ 2).
    for text in ["я ценю краткость", "пользователь любит лаконичность"]
    {
        let note = Note::new(pid, text, vec![SELF_NOTE_TAG.to_string()]);
        orch.storage.db().note_insert(&note).unwrap();
    }
    orch.profiles.push(profile);
    orch.chats.push(chat);
    orch.active_id = Some(chat_id);
    (dir, orch, chat_id)
}

// ---------- test submodules (god-object breakup: docs/history/refactoring-god-objects.md, stage 3) ----------

mod attachments;
mod background;
mod background_dialogue;
mod branches;
mod branches_live;
mod bridge;
mod bridge_live;
mod cached_tokens_live;
mod character_card;
mod character_card_live;
mod chats;
mod command_values;
mod compaction;
mod companion_carry_live;
mod companion_memory;
mod companion_memory_live;
mod concurrent;
mod confirm;
mod conversation_edges_live;
mod demo;
mod dialogue;
mod files;
mod files_out;
mod followups;
mod followups_live;
mod gateway_live;
mod gateway_live_embed;
mod gateway_live_speech;
mod generation;
mod images;
mod impersonation;
mod live;
mod llm_history;
mod local_servers;
mod mcp;
mod memory_routing_live;
mod message_edit;
mod message_edit_live;
mod model_name;
mod notes_view;
mod parallel;
mod persona_drift_live;
mod profile_fork_live;
mod profiles;
mod project;
mod rag;
mod reflection;
mod request;
mod search;
mod self_consolidation;
mod self_model;
mod self_model_history_live;
mod settings;
mod silent;
mod speak_replies_live;
mod story;
mod story_conversation;
mod story_live;
mod story_text;
mod story_text_live;
mod subagent;
mod tasks;
mod time_rows_live;
mod title;
mod tts;
mod voice_live;

/// A tool that made a request of its own and reports the engine's timing of
/// it — the page summary's shape (docs/research/page-summary-usage.md §3.2)
/// without the page: the turn and the silent loop fold what it reports into
/// the sample they keep for the slow-prefill note.
struct SampledTool {
    id: &'static str,
    sample: Option<crate::shared::api::contract::Prefill>,
}

#[async_trait::async_trait]
impl crate::features::tools::Tool for SampledTool {
    fn id(&self) -> crate::entities::profile::ToolId {
        self.id.into()
    }
    fn description(&self, _loc: &crate::shared::i18n::Locale) -> String {
        "sampled".into()
    }
    fn parameters(&self, _loc: &crate::shared::i18n::Locale) -> serde_json::Value {
        serde_json::json!({"type": "object", "properties": {}})
    }
    async fn invoke(
        &self,
        _ctx: &crate::features::tools::ToolContext,
        _args: serde_json::Value,
    ) -> anyhow::Result<crate::features::tools::ToolOutcome> {
        Ok(crate::features::tools::ToolOutcome::text("sampled").with_prefill(self.sample))
    }
    fn group(&self) -> crate::features::tools::meta::ToolGroup {
        crate::features::tools::meta::ToolGroup::Files
    }
    fn ui_label(&self) -> &'static str {
        "sampled"
    }
}
