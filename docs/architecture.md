# mindfork-rs architecture

This document describes **how `mindfork-rs` is built** — a console (TUI) AI chat
application in Rust. It's a map of the code and data flows: layers, modules,
contracts, lifecycles, and invariants. It complements, but does not replace, the
sources of truth:

- **[spec.md](../spec.md)** — engineering specification ("what" and "why");
- **[CLAUDE.md](../CLAUDE.md)** — orientation guide and the map of the other documents;
- **[docs/journal/](journal/)** — the implementation log (M0–M9 + post-M9), split by
  subsystem: how each part got the way it is, with its decisions and live-run outcomes;
- **[docs/decisions/](decisions/)** — ADRs (recorded technical decisions),
  including [0004](decisions/0004-engine-contract-multi-provider.md) — `shared/api`
  boundaries and multi-provider inference without a crate split;
  [0005](decisions/0005-python-sandbox-wasmer.md) — Python sandbox via a
  `wasmer`/WASIX sidecar behind `shared/sandbox.rs`;
  [0006](decisions/0006-data-schema-versioning.md) — data schema versioning and the
  JSON migration scaffold; [0007](decisions/0007-plugins-mcp-host-import-format.md) —
  plugins: MCP tool host + neutral import exchange format;
  [0008](decisions/0008-api-key-storage.md) — API key entry in settings with
  machine-bound encryption in the config; and
  [0009](decisions/0009-tts-speech-synthesis.md) — speech synthesis (TTS): cloud
  provider, our own speakable-text extractor, in-process `rodio` player; and
  [0010](decisions/0010-subagent-nested-turn.md) — the subagent as a nested
  turn with the turn's tools, its transcript on the call's record;
  [0011](decisions/0011-dialogue-directed-run.md) — the directed dialogue as
  a scripted multi-context run; and
  [0012](decisions/0012-concurrent-tool-calls.md) — concurrent tool calls in
  a round: the segment and the per-tool mark; and
  [0013](decisions/0013-messenger-bridge.md) — the messenger bridge: a seat of
  its own for a turn whose chat is not on screen, Telegram first; and
  [0014](decisions/0014-fabula-story-engine.md) — Fabula, a multi-agent story
  engine inside mindfork, used from the chat through tools (in progress, [fabula.md](history/fabula.md)); and
  [0015](decisions/0015-chat-branches.md) — branches inside a chat: the line,
  and the tails kept beside it;
- **[docs/install.md](install.md)** — install/run, engine, env.

> Terminology: **engine** = the inference provider behind the `EngineBackend`
> trait — a local OpenAI-compatible server (llama.cpp `llama-server`) **or** the
> cloud (OpenAI / Gemini / Anthropic / xAI, or the OpenRouter gateway in front of
> them, [ADR 0004](decisions/0004-engine-contract-multi-provider.md));
> **application** = `mindfork-rs`, the engine's HTTP client. The agentic loop is
> **client-side** — the application's orchestrator runs it.

---

## 1. The big picture

`mindfork-rs` is a single Rust binary crate (edition 2024) organized by
**Feature-Sliced Design (FSD)**. The application itself **contains no ML stack**:
inference is done by an external engine — a local `llama-server` process (managed
subprocess or external) or a cloud API (OpenAI / Gemini / Anthropic / xAI, or
the OpenRouter gateway) — and the
application talks to it over HTTP (SSE streaming, `/v1/embeddings` for RAG; see
§6 and ADR 0004).

Three "axes" the system is built around:

1. **A single owner of state.** The orchestrator (`app/orchestrator.rs`) solely
   owns the domain state (profiles, chats, `Storage`) and is the only writer to
   disk. The UI holds only a read-only projection.
2. **Unidirectional flow.** The UI sends `AppCommand`s upward, the orchestrator
   sends `AppEvent`s downward. No shared mutable locks on `Chat` — so deadlock is
   impossible by construction.
3. **Transport behind a trait.** Everything that depends on the inference server
   is hidden behind `EngineBackend`/`Embedder` (`shared/api`) — hence testability
   (mock/replay) and engine swappability.

```mermaid
flowchart TB
    subgraph TERM["Terminal (main thread)"]
        UI["ratatui render loop<br/>(app/runtime.rs)"]
    end
    subgraph TOKIO["tokio runtime"]
        ORCH["Orchestrator<br/>(app/orchestrator.rs)<br/>state owner + generation state machine"]
        SUP["Server supervisor<br/>(app/supervisor.rs)"]
        TOOLS["Tools<br/>(features/tools)"]
        STORE["Storage<br/>(shared/storage: JSON + SQLite)"]
    end
    subgraph EXT["External processes"]
        LLM["llama-server (chat)<br/>OpenAI /v1"]
        EMB["llama-server (embeddings)<br/>/v1/embeddings"]
    end

    UI -- "AppCommand (mpsc)" --> ORCH
    ORCH -- "AppEvent (mpsc)" --> UI
    ORCH -- "chat_stream / SSE" --> LLM
    ORCH --> TOOLS
    TOOLS -- "embed" --> EMB
    ORCH --> STORE
    ORCH --> SUP
    SUP -. "launch / probe /health" .-> LLM
    SUP -. "launch" .-> EMB
```

---

## 2. FSD layers

Dependencies point **downward**: `app → screens → widgets → features`, and under
them the bottom pair `entities` and `shared`, which see each other — the one
place the chain is not an arrow. A layer never imports a layer above it;
`main.rs` is the crate root, above them all. Cross-cutting infrastructure
(engine, storage) lives in `shared` behind traits, and that is why the pair
exists: `shared/storage` reads and writes the domain types (`Chat`, `Profile`,
`Note`, `RagDocument`, `SelfModel`), `shared/api` serializes `SamplingConfig` on
every provider's wire, and the domain types take their settings and locale from
`shared/config` and `shared/i18n` (spec §4's deliberate adaptation, so since
M2). **The rule is gated**: `tools/layer_check.py` (CI's `lint` job) fails on a
production line that names a layer above its own; test code and comments are
exempt ([research/fsd-layer-gate.md](research/fsd-layer-gate.md)).

```mermaid
flowchart TD
    app["app/<br/>orchestrator, runtime loop, events, supervisor"]
    screens["screens/<br/>chat, settings — full screens + Intent"]
    widgets["widgets/<br/>message_feed, input_box, chat_list, status_bar, …"]
    features["features/<br/>tools, spellcheck, profiles, migration, rag_*, …"]
    entities["entities/<br/>chat, message, profile, note, rag, sampling"]
    shared["shared/<br/>api, storage, config, markdown, wrap, theme, keys, paths, …"]

    app --> screens
    app --> widgets
    app --> features
    app --> entities
    app --> shared
    screens --> widgets
    screens --> features
    screens --> entities
    screens --> shared
    widgets --> features
    widgets --> entities
    widgets --> shared
    features --> entities
    features --> shared
    entities --> shared
    shared --> entities
```

**Key FSD invariant in the code:** `screens`/`widgets` **never import `app`**.
A screen doesn't know about `AppCommand` — it returns its own intent
(`ChatIntent`/`ChatListIntent`/`SettingsIntent`; the chat list widget hands the
screen a `ChatListAction`), and `app/runtime.rs` translates it into an
`AppCommand`. Likewise, a screen never performs terminal side effects (mouse
capture, clipboard writes) itself — it signals an intent, and `runtime` executes
it.

What a screen receives from the orchestrator is a type defined **below both**:
plain data in `entities` (`TaskList`, `SubagentProgress`, `ChildView`, `LiveTurn`
— `entities/{task,subagent,live_turn}.rs`), a scenario's own progress in
`features` (`RagProgress`, `FileProgress`, `ToolDecision`), a server's status in
`shared`. `app/events.rs` re-exports each beside the event that carries it, so
the orchestrator imports one module and the screen never names `app`. The eleven
now in `entities` were defined in `app/events.rs` and imported from there by the
chat and tasks screens for seven weeks before the gate existed — the shape of
leak the gate is for ([research/fsd-layer-gate.md](research/fsd-layer-gate.md) §1).

**The loop ends when its event channel does.** Draining is
`drain_events` (`app/runtime/mod.rs`), which distinguishes an empty queue from a
**closed** one: the sender belongs to the orchestrator task, so a closed channel
means that task has ended — a panic being the case that matters, since the hook
restores the terminal and the task dies while the UI carries on. The loop used to
read the two states identically (`while let Ok(..) = rx.try_recv()`), so the
interface kept running with nothing behind it: every command went into a channel
with no reader and nothing ever answered. Now the session ends with a localized
line naming the log, a non-zero exit code, and — since `main` keeps the task's
`JoinHandle` — the panic itself in the log
(docs/research/robustness-and-defaults.md D1).

### Layer mapping from attempt #1 (`lamellama-rs`)

| lamellama-rs (crate) | mindfork-rs (layer/module)       |
|----------------------|----------------------------------|
| `llama-core`         | `entities/`                      |
| `llama-app`          | `app/orchestrator.rs` + `features/` |
| `llama-engine`       | `shared/api/` (`OpenAiClient`)   |
| `llama-tools`        | `features/tools/`                |
| `llama-storage`      | `shared/storage/`                |
| `llama-spell`        | `features/spellcheck/`           |
| `llama-ui` (`gpui`)  | `screens/` + `widgets/`          |

---

## 3. Module map

```
src/
├─ main.rs                  thin entry point: "peek" phase (language/root before
│                           parsing), CLI parsing (features/cli), single-instance,
│                           tokio, ratatui::init; main() -> ExitCode with localized
│                           error printing
│
├─ app/                     composition: orchestration, TUI loop, contract, servers
│  ├─ orchestrator/         state owner, split by feature (god object broken up,
│  │  │                     `Chat` still has a single owner — see §11 below):
│  │  ├─ mod.rs             scaffold: Orchestrator (17 fields), run() loop, command
│  │  │                     dispatcher, shared helpers (emitters, chat_mut, mark_dirty);
│  │  │                     video_config(config): the video slot resolved — its
│  │  │                     settings, the stored key of the provider they name and
│  │  │                     the gateway's switch (spec §9.9)
│  │  ├─ engines.rs         EngineManager: server lifecycle, readiness,
│  │  │                     apply_chat/embed/impersonation, backend_if_ready.
│  │  │                     apply_embed takes the embedder's `dress` (EmbedderDress)
│  │  │                     as an argument — the one road an embedder is installed by
│  │  ├─ embed_guard.rs     EmbedGuard: Embedder decorator detecting an embedding-
│  │  │                     model change (canary, lazy on first use) and retiring the
│  │  │                     vectors it orphans — bumps the embedding generation, deletes
│  │  │                     nothing — see spec §9.3.4
│  │  ├─ reembed.rs         `/reindex`: DB-global background job re-embedding every
│  │  │                     foreign-generation vector in place from the text already
│  │  │                     stored (batched, cancellable, resumable), plus the
│  │  │                     backfill stage that rebuilds by-reference attachments
│  │  │                     the index has no rows for, from the text in the chat
│  │  │                     files — spec §9.3.4
│  │  ├─ save_queue.rs      SaveQueue: debounced queue for deferred chat saves
│  │  ├─ restart_queue.rs   RestartQueue: debounces server (re)starts on engine
│  │  │                     settings edits (a series of edits → one restart)
│  │  ├─ generation.rs      send/regenerate/take back an exchange (both park what
│  │  │                     they cut — `Chat::park_tail`) + the agentic-loop task
│  │  ├─ chats.rs           chat list (new/switch/rename/clone/copy/delete) + draft
│  │  ├─ branches.rs        a fork and a switch of the open chat's line (ADR 0015):
│  │  │                     the take-back's guards, then `after_line_moved`, which
│  │  │                     `Ctrl+R`/`Ctrl+E` call too — the feed rebuilt, orphaned
│  │  │                     runs and follow-ups cancelled; `emit_branches` with
│  │  │                     every activation, `refresh_branches` when the line
│  │  │                     grows or a turn ends with nothing landed
│  │  ├─ message_edit.rs    a message's text edited in place (`/edit`): EditOpen
│  │  │                     answers OpenEdit with the target, EditMessage writes,
│  │  │                     re-lands the feed (`Reveal`) and says what the edit
│  │  │                     did not change; a busy refusal sends the text back
│  │  ├─ compaction.rs      history compression (`/compact` and the automatic
│  │  │                     trigger): one single-turn roll (the title.rs shape —
│  │  │                     its text comes back on a typed channel), the boundary
│  │  │                     re-found by message id, plus `ContextDiscovery` — what
│  │  │                     is known about the engine's context window (asked once
│  │  │                     per applied engine, epoch-guarded against a stale
│  │  │                     answer) and each chat's last request beside the size
│  │  │                     the server reported for it. Never edits
│  │  │                     `chat.messages` — only what a request carries, spec §6.7
│  │  ├─ prompt_cut.rs      a prompt the server cut in silence (Ollama): a
│  │  │                     request's `RequestShape` — hashes and byte sizes of
│  │  │                     what a server renders as given — and the lower bound
│  │  │                     of what it held, from the previous request's exact
│  │  │                     size or its own text's floor; `PromptCut::judge`
│  │  │                     against the round's `usage`. External servers only.
│  │  │                     Spec §6.7, docs/research/prompt-cut-detection.md
│  │  ├─ pool.rs            the KV pool the app's streams share, when the app can
│  │  │                     know it (`pool_for`: managed `-c` unless the server
│  │  │                     reported exactly one slot — without `-np` it runs four
│  │  │                     unified ones; an external llama.cpp's `n_ctx` when it
│  │  │                     reports more than one slot; none on the clouds) — the
│  │  │                     figure the `SessionBudget` is built with. Spec §6.3,
│  │  │                     docs/research/admission-by-budget.md §4.4,
│  │  │                     silent-tasks-budget.md §4.3
│  │  ├─ model_name.rs      `ModelDiscovery` — what the engine says it is running
│  │  │                     when settings cannot say (`external` with a blank
│  │  │                     "Model (opt.)"): the `ContextDiscovery` shape, but
│  │  │                     asked **eagerly** (a caption is on screen before the
│  │  │                     first message) and only when `active_model_name()`
│  │  │                     is `None` — a typed name always wins and nothing is
│  │  │                     written back to settings. `effective_model_name()`
│  │  │                     is what the turn reads; the screen gets the
│  │  │                     discovered half via `AppEvent::EngineModel`. Spec §11.3
│  │  ├─ local_servers.rs   a local Ollama or LM Studio, found and offered:
│  │  │                     the look at the start of an engineless chat and for
│  │  │                     `/local` (through the supervisor), the pick written
│  │  │                     into the external section — and the embedder's while
│  │  │                     it is not configured — by `handle_update_config`
│  │  │                     (docs/research/local-servers.md, stage 2)
│  │  ├─ llm_history.rs     the one-time seed of a profile's language-model
│  │  │                     history (spec §9.14): at bootstrap, a history with
│  │  │                     no records at all is filled from the model names the
│  │  │                     profile's stored replies already carry — "what the
│  │  │                     recorder would have written, had it existed then"
│  │  │                     (timestamps from the replies, time-ordered across
│  │  │                     the chats, consecutive (name, mode) runs collapsed).
│  │  │                     The forward recorder itself is in generation.rs
│  │  ├─ profiles.rs        create/edit/delete profiles
│  │  ├─ settings.rs        config + server (re)start via the supervisor;
│  │  │                     embedder_dress — EmbedGuard { PrefixedEmbedder { … } },
│  │  │                     built for the start-up, a settings edit and a relaunch alike;
│  │  │                     the tool registry rebuilt by what the video client is
│  │  │                     built from — `video`, the key of the provider that
│  │  │                     watches, and the gateway's switch while the slot speaks
│  │  │                     to the gateway (video_follows)
│  │  ├─ title.rs           chat auto-title (background task) + the automatic
│  │  │                     trigger (`interface.auto_title`, spec §11.2): fires
│  │  │                     once per conversation from handle_send/handle_done,
│  │  │                     never for a manually renamed chat; automatic runs
│  │  │                     log failures where requested ones report to the list
│  │  ├─ impersonation.rs   "on behalf of the user" reply (background task)
│  │  ├─ rag.rs             indexing/removing files in the knowledge base
│  │  ├─ attachments.rs     chat file attachments (`/file attach`): background
│  │  │                     read/extract → mode by budget → the chat; background
│  │  │                     indexing of a by-reference file into the chat-scoped
│  │  │                     semantic index (best-effort, spec §9.7)
│  │  ├─ files_out.rs       a chat's file on its way to the person (`/file view`,
│  │  │                     `/file save`, spec §9.7): the handle resolved and the save
│  │  │                     planned (`WriteOut`) on the loop, the disk touched off it, the
│  │  │                     outcome back through `/file open`'s channel
│  │  ├─ story_text.rs      `/story`: the chat's stories gathered (`Shelf` — attachments on
│  │  │                     the loop, databases off it), one picked, shown or written out
│  │  ├─ command_values.rs  what the commands of a family may name in the open chat, for the
│  │  │                     list over the input box (spec §11.5), built off the loop; the
│  │  │                     folder a path is being typed in, read off it
│  │  ├─ images.rs          images staged for the next message (`/image attach`):
│  │  │                     capability probe + background decode/downscale → staging
│  │  │                     (session-only, per chat), consumed by the send (spec §9.10).
│  │  │                     One seam for every source: file, clipboard, downloaded —
│  │  │                     a URL is resolved to bytes first (async), then prepared.
│  │  │                     `/image generate` (spec §9.15) on its own channel
│  │  │                     (ImageDrawResult): drawn off the loop by the slot's
│  │  │                     client, kept by `image_gen::store_drawn` as the tool
│  │  │                     keeps one, the prepared copy staged as
│  │  │                     `MessageImage::copy_of(file)`; the chat is changed in
│  │  │                     `handle_draw_result`, by its owner
│  │  ├─ pasted_names.rs    a pasted image's name (spec §9.10, `images.name_pasted`):
│  │  │                     the chat's engine asked once at paste, in the silent lane
│  │  │                     (`Shape::Name`); the answer slugged, made unique in the
│  │  │                     chat and landed on the image by id — staged or on a
│  │  │                     message not yet sent; a send whose images await names is
│  │  │                     a **parked** turn — reserved (id begun, GenerationStarted
│  │  │                     sent) and built only once the names land or 10 s pass;
│  │  │                     `NameBoard` decides whether a name may still land
│  │  ├─ search.rs          chat content search (`Ctrl+F` in the list): indexes a
│  │  │                     chat right after it is saved + the startup reconciliation
│  │  │                     pass (stat-only walk of `chats/`), and answers a query —
│  │  │                     escaping it here, since `shared` may not use `features`.
│  │  │                     With `interface.search_parked_branches` on it also asks
│  │  │                     the parked tables, and groups those hits by branch from
│  │  │                     the chat it holds (`branch_groups`). Tool results are
│  │  │                     left out unless `interface.search_tool_results` is on;
│  │  │                     a hit on one opens the round that called the tool
│  │  │                     (`shown_at`), since the feed draws no block for it
│  │  ├─ tts.rs             speech synthesis: conversation snapshot → chunks (a
│  │  │                     message's blocks packed sentence by sentence, 200 → 300
│  │  │                     → 400 characters, `chunk_utterances`) → synth/playback
│  │  │                     pipeline that keeps `LOOKAHEAD` (40 s) of sound queued
│  │  │                     ahead, asks a stalled chunk a second time
│  │  │                     (`synthesize_hedged`: past what was queued, ≥ 10 s; the
│  │  │                     first answer kept, the other dropped) and logs every
│  │  │                     chunk's and every run's timings —
│  │  │                     synthesis, sound, the silence heard (`run_speech`, over a
│  │  │                     `SpeechQueue`; tests in tts/tests/: pipeline.rs on a paused
│  │  │                     clock, live.rs `#[ignore]`) — stop points (§11.9); one
│  │  │                     `speak` for `/tts` and for a landed reply a profile
│  │  │                     speaks (`speak_landed_reply`, `companion.speak_replies`),
│  │  │                     in the profile's voice for the mode (`Profile.voices`
│  │  │                     → `TtsSettings::with_voice`), a setup failure of an
│  │  │                     unasked one said once (`auto_speech_failed`);
│  │  │                     speech_gateway(): what a client of the OpenRouter gateway's
│  │  │                     is built with besides the slot's settings — the attribution
│  │  │                     switch and the session's FormatMemo (Orchestrator.tts_formats)
│  │  ├─ mcp.rs             McpManager: MCP server lifecycle (spawn/status/
│  │  │                     restart budget/TOFU catalog pinning), epoch-tagged events
│  │  ├─ reflection.rs      self-model auto-reflection (window/watermark, signals)
│  │  ├─ consolidation.rs   note auto-consolidation ("sleep")
│  │  ├─ tool_loop.rs       shared "silent" agentic loop for background tasks (reflection/consolidation)
│  │  ├─ background.rs      slot registry for silent background tasks (BgSlot by BackgroundKind)
│  │  ├─ background_runs.rs sub-agent runs out in the background: seats, landing by id, the notification (spec §9.3.2)
│  │  ├─ story_runs.rs      a story's run out in the background, the third payload (spec §9.16,
│  │  │                     docs/history/fabula.md PR 8): its spec and placeholder, the run on the turn's
│  │  │                     backend, or on the client of the story's own writer, under the app's budget, the landing — the record, the
│  │  │                     notification's body, the chapter's attachment decided against the chat
│  │  │                     at the landing, the line a quit leaves; the turn's snapshot of the
│  │  │                     questions waiting, with the person's rows since each was put (PR 9),
│  │  │                     and the reminder line at the request's tail
│  │  ├─ generation_story.rs story_continue as the turn's loop runs it (PR 9): a child module of
│  │  │                     generation.rs, so it reaches the loop's parts — the slot taken, the
│  │  │                     answer read, the run handed over as RunSpec::Story
│  │  ├─ tasks.rs           the tasks screen's snapshot (AppEvent::TaskList): rows off the seats,
│  │  │                     the turn's children and the chats' records (spec §11.10)
│  │  ├─ notes_view.rs      the notes screen's snapshot (AppEvent::NotesView) and its edits
│  │  │                     (EditNote); what the prompt carries picked as a turn picks it
│  │  │                     (spec §11.11)
│  │  ├─ notify.rs          notifications for someone not looking (spec §11.12): whether to
│  │  │                     send (Notify me, focus, the open chat), the terminal's bytes
│  │  │                     as AppEvent::TerminalAttention, the ntfy push from a task
│  │  ├─ followups.rs       the companion's follow-ups (spec §9.3.6): the next delivery
│  │  │                     moment (followup_next, the loop's deadline), the notice row,
│  │  │                     the wake on the open conversation, `<silent>` taken back out,
│  │  │                     cancels on a take-back or a deleted conversation
│  │  ├─ bridge.rs          the messenger bridge (spec §11.13, ADR 0013): a bot per profile
│  │  │                     (refresh_bridges), the pairing, the bridged chat, and the
│  │  │                     **seat** — a messenger's turn beside the terminal's, its mirror,
│  │  │                     its landing answered to the phone (its words, then the
│  │  │                     pictures it drew, read off the disk in a task of their own),
│  │  │                     what waits for it, the wakes
│  │  ├─ bridge_task.rs     one bot's tasks: the poller (getMe, long-polled getUpdates →
│  │  │                     `Inbound`; an album gathered, the paired account's pictures
│  │  │                     fetched and prepared, and its voice notes fetched and heard
│  │  │                     by the recognition settings a `watch` keeps current, before
│  │  │                     they go up) and the sender (`Outbound` → typing… or
│  │  │                     recording…, the reply cut into Telegram's markup, plain text
│  │  │                     when refused, a voice note by `sendVoice`, a drawn picture
│  │  │                     by `sendPhoto` — the original, or the JPEG copy
│  │  │                     `features::bridge::telegram::photo` makes when Telegram
│  │  │                     would refuse it)
│  │  ├─ bridge_voice.rs    voice notes in the bridge (ADR 0013 stage C): what the bots hear
│  │  │                     with (`hearing`, `refresh_hearing`), a heard note become the
│  │  │                     person's message marked as spoken, an unheard one said, and a
│  │  │                     reply to a voice note synthesised and written as one
│  │  ├─ request.rs         mapping domain messages to the engine wire format
│  │  └─ tests/             orchestrator tests, split by feature (mod.rs — fixtures;
│  │                        generation/chats/profiles/settings/title/impersonation/
│  │                        self_model/reflection/rag/request + live.rs #[ignore];
│  │                        gateway_live.rs and gateway_live_embed.rs — the
│  │                        `openrouter` mode's smokes on the production supervisor,
│  │                        and gateway_live_speech.rs — `/tts` through the gateway,
│  │                        the playback queue and the sound card;
│  │                        #[ignore], docs/install.md §7.1)
│  ├─ gen_state.rs          GenState: pure Idle/Generating/Cancelling state machine
│  │                        (begin/request_cancel/finish transitions, no I/O)
│  ├─ events.rs             AppCommand (UI→orchestrator) and AppEvent (orchestrator→UI); the
│  │                        payload types a screen draws are defined below and re-exported here (§2)
│  ├─ key_echo.rs           `mindfork keys`: each key as the app receives it — the
│  │                        runtime's own key modes and batches (enable_key_modes,
│  │                        read_batch, chunk_batch), an InputBox sketch per key; no
│  │                        data root, no log (spec §11.5, docs/research/macos.md §13.9)
│  ├─ runtime/              tokio↔TUI bridge. God object broken up (docs/refactoring-god-
│  │  │                     objects.md, stage 7; external surface — only run):
│  │  ├─ mod.rs             run/run_loop (the loop, dirty redraw), ActiveScreen, SpellLoader;
│  │  │                     compose_frame (the frame in its drawing order) and too_small
│  │  │                     (the window the layers in front need — below it the frame is
│  │  │                     the "window too small" notice, spec §11.1.1)
│  │  ├─ input.rs           input batching + clipboard paste (Windows path): Chunk, coalescing;
│  │  │                     route_batch (a batch against the frame that was on screen: under
│  │  │                     the notice, a quit key or one Esc to the layer in front)
│  │  ├─ small_window_tests.rs  #[cfg(test)]: the gate — every screen and popup at 459
│  │  │                     window sizes, each frame the notice or the screen whole
│  │  ├─ demo_reel.rs       #[cfg(test)]: the animated demo — a Director plays the
│  │  │                     orchestrator's part from a script through this loop's own
│  │  │                     path (keys, apply_event, present), a frame per beat on a
│  │  │                     virtual clock; regenerator → target/reel/, drawn by
│  │  │                     tools/demo_reel.py (docs/research/demo-reel.md)
│  │  ├─ dispatch.rs        apply_event (AppEvent→screen) + Intent→AppCommand translation
│  │  └─ clipboard.rs       read/write the system clipboard (arboard)
│  ├─ supervisor.rs         ServerSupervisor: (re)start managed / connect to external;
│  │                        puts the batch cap around every embedder it builds and
│  │                        the retry around a cloud's (shared/api/embed_policy.rs);
│  │                        asks the OpenRouter gateway about the key, for the
│  │                        embedder as for the chat engines (spawn_key_check).
│  │                        supervisor/gateway_tests.rs — #[cfg(test)], against a
│  │                        local stub over a real socket
│  └─ verify.rs             `mindfork setup --verify`: starts what the settings describe
│                           through the supervisor's own managed_config /
│                           managed_embed_config + ServerHandle::launch, both servers at
│                           once, reports /props, stops them; refuses a busy port
│
├─ screens/                 full screens (FSD "pages"); do NOT depend on app
│  ├─ chat/                 ChatScreen: chat UI state. God object broken up
│  │  │                     (docs/history/refactoring-god-objects.md, stage 2):
│  │  ├─ mod.rs             ChatIntent, popup types, struct ChatScreen, accessors
│  │  ├─ feed.rs            projects AppEvent into the feed (messages/generation/tool/tokens)
│  │  ├─ input.rs           key/mouse/paste handling, draft, spellcheck, commands
│  │  ├─ popups.rs          popups: spellcheck suggestions, confirmations, the chat's
│  │  │                     HELP_SECTION table (the help dialog itself is
│  │  │                     widgets/help_dialog.rs, drawn by the runtime)
│  │  ├─ impersonation.rs   preview of the reply written on the user's behalf (Ctrl+U)
│  │  ├─ edit.rs            the input box as a message's editor (`/edit`, `↑`): the
│  │  │                     person's box set aside whole (`std::mem::replace`) and
│  │  │                     given back on Enter/Esc — two undo histories that never
│  │  │                     meet; the keys the mode holds, the title and its tag
│  │  ├─ completion.rs      completing a command while it is typed: the highlight, the
│  │  │                     six keys, the mouse, two keys read in one batch (spec §11.5)
│  │  ├─ completion_values.rs what the command being typed may name: the screen's own things,
│  │  │                     and when the orchestrator is asked for the rest and for a folder
│  │  ├─ rag.rs             RAG indexing progress banner (RagBanner: before/name/location/after,
│  │  │                     fitted to the row at render time — location dropped, name elided)
│  │  └─ render.rs          screen rendering; input_height: the input row grows with its
│  │                        text up to `interface.input_max_rows`, never past half the
│  │                        window (spec §11.5); chat_areas: the screen's four areas by
│  │                        arithmetic, the input box the one cut back; min_size: the
│  │                        chat's minimum window and the open popup's (spec §11.1.1)
│  ├─ chat_list.rs          ChatListScreen: full-screen chat list (Esc), → ChatListIntent
│  ├─ awaited_chat.rs       AwaitedChat: the chat a screen asked for and stays in front for
│  │                        (the list, the results, the tasks screen) — so the previous
│  │                        chat is never drawn in between; spec §11.2, §10 below
│  ├─ search.rs             SearchScreen: message-level content search results (Ctrl+G in
│  │                        the list's content mode), grouped by chat with a highlighted
│  │                        snippet — a transcript's and a parked branch's hits as groups
│  │                        under their chat; Enter → a jump into the feed, → SearchIntent
│  ├─ tasks.rs              TasksScreen: every sub-agent/dialogue run across every chat —
│  │                        running with its position, landed with its outcome — and the
│  │                        app's own silent tasks (F7, /tasks; spec §11.10), → TasksIntent;
│  │                        `Stoppable`: F6 stops a run's seat or a silent task's slot
│  ├─ notes.rs              NotesScreen: the profile's notes — list, search, an opened note
│  │                        with its links and trace, text/tags editors, delete behind a
│  │                        question — and what this conversation's prompt carries
│  │                        (/notes; spec §11.11), → NotesIntent
│  └─ settings/             SettingsScreen: sections (Model/Sampling/Tools/Plugins/
│     │                     Memory/Data/Profiles/Interface) with field groups; "Plugins" is the
│     │                     MCP host — master switch, server editor (Ctrl+N/Ctrl+D over
│     │                     config.mcp.servers) and live statuses, spec §9.6;
│     │                     Assistant/Impersonation subsections
│     │                     ("Profiles": the two subsections edit different lists — assistant
│     │                     profiles vs. impersonation personas, spec §11.8).
│     │                     God object broken up (docs/history/refactoring-god-objects.md, stage 1):
│     ├─ mod.rs             SettingsIntent, section/subsection enums, field types
│     │                     (FieldId/FieldRow/Editor/…), struct SettingsScreen
│     ├─ catalog.rs         section/subsection field builders + availability gates;
│     │                     video_rows — the Tools section's video group by its provider:
│     │                     FieldId::VideoProvider first, the rows of the section that
│     │                     provider reads, no resolution row and the provider-wide
│     │                     switch last through the gateway (spec §11.6)
│     ├─ apply.rs           key handling, field editor, toggles/cycles, saving
│     ├─ spec.rs            field_spec: access table for a config field's value (get/set/cycle/num)
│     ├─ choice.rs          Choice-field selection popup + reset field to default
│     ├─ picker.rs          model picker: the provider's catalogue behind a model row
│     │                     (Enter) with a filter line and "type a name by hand" first —
│     │                     the one screen-initiated network question (AppCommand::ListModels
│     │                     → AppEvent::ModelCatalogue), docs/research/model-picker.md;
│     │                     a row whose entry carries ModelFacts (the OpenRouter gateway's)
│     │                     shows the window, the price and "no tools" in the name's place.
│     │                     The speech rows have a list in one mode, the gateway's:
│     │                     model_slot(config, field) answers ModelSlot::Speech for the
│     │                     model row and both voice rows, offered(field, models) turns
│     │                     the one answer into the models or into the voices of the
│     │                     model the slot names, no_voice_to_pick(field) sends Enter to
│     │                     the editor where there are none; a speech model's row shows
│     │                     "voices: N" and no price (spec §11.6).
│     │                     The video group's model row has one too, while its provider
│     │                     is the gateway: model_slot answers ModelSlot::Video,
│     │                     slot_source reads the section `video.openrouter`, and the
│     │                     row shows the window and the price without "no tools"
│     ├─ search.rs          field search overlay (`/`): index/filter/jump
│     ├─ render.rs          rendering: menu, tab strip, field list, popups
│     └─ helpers.rs         free functions: row builders, descriptions, parsers
│
├─ widgets/                 composite UI blocks (FSD "widgets")
│  ├─ message_feed.rs       feed: markdown, collapsible thoughts (Ctrl+T) and tool
│  │                        cards (Ctrl+O) — both collapsed by default, the state
│  │                        per chat (`FeedView`, spec §11.3); one block alone by a
│  │                        click on its pill (fold_at/toggle_block, its fold state
│  │                        in its cache entry, not CacheKey), scroll, wrap,
│  │                        where the view lands — a jump, the first row, a place
│  │                        restored, a reveal, a hit, and what a rewrap keeps
│  │                        (pending/marker, the line on the first row, §4),
│  │                        in-feed search (Ctrl+F): highlight scope, match list and
│  │                        next/prev to the matched line — see the invariant in §4,
│  │                        `chat://` links (known_chats → CacheKey, styled in the
│  │                        block builder before the wrap; `chat_links()` feeds the
│  │                        Ctrl+L picker, `chat_link_at` answers a click from a
│  │                        viewport-sized map rebuilt by each render),
│  │                        the model name on the assistant's header
│  │                        (`FeedMessage.model` ← `MessageMetadata.model`,
│  │                        `set_show_model_name` → CacheKey, spec §11.3);
│  │                        a message's number at the right end of its row
│  │                        (`numbers` over `FeedMessage::is_numbered`, drawn by
│  │                        `push_number` in the block's wrap, checked in the
│  │                        cache beside the fingerprint; spec §11.3), with the
│  │                        variants mark before it (`set_variants`, `RowTag`) and
│  │                        the tag's click targets (`Tap`, `tap_at` — the fold
│  │                        map's arithmetic);
│  │                        drawn bordered or bare (`FeedFrame`, spec §11.1.1);
│  │                        the border carries the token counter at its bottom
│  │                        right corner (`fit_counter`, spec §11.3);
│  │                        the feed's own text selection (`press`/`drag`/
│  │                        `release`/`autoscroll`, `selected_text`; §10 below)
│  ├─ feed_selection.rs     the arithmetic of that selection: `FeedPoint` (block,
│  │                        row, column), `RowFact` (the rail's width, a soft wrap,
│  │                        the tail a message's number takes),
│  │                        the cells painted, the text copied, a word and a line
│  │                        (`FeedRows` — tested on rows without drawing them)
│  ├─ chat_link_picker.rs   the Ctrl+L overlay over a chat's `chat://` references
│  ├─ command_list.rs       the commands that fit while one is typed, on the feed's
│  │                        last rows: not a popup — no keys, no focus, no dimming
│  ├─ row_picker.rs         a list of one-line rows to pick one from: what `/fork`
│  │                        and `/branch` open bare — the conversation's messages,
│  │                        the chat's parked branches (spec §11.7)
│  ├─ local_server_picker.rs the *Local servers* list: a row per server and model, Enter picks, Esc closes
│  │                        (spec §11.3) — the profile-picker shape: snapshot in,
│  │                        ChatLinkAction out
│  ├─ input_box.rs          our own multiline input (ADR 0001): cursor, wrap, spellcheck,
│  │                        single-line mode (settings fields), visual navigation;
│  │                        bordered, or bare with the title as a tag
│  │                        (`RenderOpts::bare`/`text_width`, spec §11.1.1);
│  │                        the mouse: a press by `SelectUnit`, a drag clamped to
│  │                        the text (a tall draft scrolls), spec §11.5
│  ├─ logo.rs               brand mark drawn with terminal cells (half blocks
│  │                        `▀`/`▄`/`█`): 10×6 glyph + wordmark in our own pixel
│  │                        font → 65×6 horizontal lockup, left-aligned in the
│  │                        help overlay header. Brand colors (except `mind` —
│  │                        theme-dependent per the brand), docs/branding.md §5
│  ├─ chat_list.rs          chat list widget (search/sort/F2/F5); wrapped by ChatListScreen
│  ├─ help_dialog.rs        the help/"About" dialog (F1): tabs, per-screen hotkey
│  │                        sections (HelpSection; each screen owns its table, the
│  │                        app composes HELP_SECTIONS), "you are here" marker +
│  │                        scroll anchor, HelpState/handle_key; runtime-owned and
│  │                        drawn over the active screen (spec §11.7,
│  │                        docs/history/help-hotkeys-context.md). "License"/"Disclaimer"
│  │                        show the interface language's text
│  │                        (credits::license_text), the disclaimer through
│  │                        shared::markdown (ADR 0003); a tab strip narrower
│  │                        than its tabs shows a window around the active one
│  │                        (tab_window); "About" ends with the Locations group
│  │                        (location_lines) from the paths::Locations the
│  │                        runtime's HelpOverlay holds — the demo's made up
│  ├─ status_bar.rs         server status/generation/quiet chips — and the
│  │                        token counter where the feed has no border. The hint
│  │                        block's geometry is shared::ui's; what is local is the
│  │                        capped, shedding column choice the status pill's
│  │                        competition for the row makes chat-specific
│  │                        (HINT_ROWS_MAX/corner_cols/trim_to_fit/keep_order),
│  │                        within the rows the chat allows (`height`'s ceiling),
│  │                        the height read off the bar at rest (`at_rest`: a
│  │                        chip that comes and goes sheds hints, not a row),
│  │                        and the pill fitted to the row (`fit_pill`)
│  ├─ token_counter.rs      the token counter's text, notes and style — one type for
│  │                        the feed's bottom border and the status pill (spec §11.3)
│  ├─ profile_list.rs       profile selection overlay when creating a chat
│  └─ impersonation_preview.rs  streaming preview of the reply (Ctrl+U), bordered or bare
│
├─ features/                user-facing scenarios (FSD "features")
│  ├─ tools/                tool registry and implementations (client-side)
│  │  ├─ mod.rs             Tool, ToolContext, ToolOutcome/ChatEffect, ToolRegistry, ToolConfig
│  │  ├─ meta.rs            catalog metadata for the UI: tool group/description/gate
│  │  ├─ confirm.rs         ToolDecision (allow / allow for this turn / deny). In `features`
│  │  │                     rather than next to AppCommand: `screens` produces it and may
│  │  │                     not import `app` (same reason as RagProgress). See spec §9.8
│  │  ├─ mcp.rs             McpTool: wrapper for an MCP server tool (id mcp__srv__tool,
│  │  │                     clip/timeout/cancel) + McpSnapshot/catalog_hash (TOFU) +
│  │  │                     diff_catalog (a catalog against the approved one, tool by tool) +
│  │  │                     catalog_review (the held tools' old and new text, for the window)
│  │  ├─ present.rs         call presentation for the feed (ToolPresentation): highlighted
│  │  │                     code / python console / compact header instead of raw JSON.
│  │  │                     `ArgDetail` picks the presentation: Compact (a collapsed card,
│  │  │                     the confirmation popup) folds what fits into the header; Full
│  │  │                     (an expanded card) puts the name alone there and enumerates
│  │  │                     every argument below, one `key: value` line each
│  │  ├─ rag.rs             rag_add/rag_search: chunking, embedding, kNN, stitching;
│  │  │                     rag_search refuses over a stale base, asked before and
│  │  │                     after the query is embedded (spec §9.3.4)
│  │  ├─ notes/             notes. God object broken up (docs/history/refactoring-god-objects.md,
│  │  │                     stage 4; external surface `notes::*` preserved via re-export
│  │  │                     `pub(crate) use <submod>::*` from mod.rs):
│  │  │  ├─ mod.rs          ID constants, thresholds, SELF_NOTE_TAG, is_self_note/parse_*/
│  │  │  │                  clip/cosine, re-exports
│  │  │  ├─ save.rs         note_save + create_note/ensure_note_vectors/similarity gate
│  │  │  ├─ recall.rs       note_recall + semantic path, related blocks, formatting
│  │  │  ├─ edit.rs         note_revise/note_supersede/note_merge
│  │  │  ├─ graph.rs        note_link/note_neighbors (typed link graph)
│  │  │  ├─ cite.rs         note_cite_source (note→RAG source citation)
│  │  │  ├─ overview.rs     consolidate_notes + consolidation overviews (user/@self)
│  │  │  ├─ prompt_notes.rs the notes nearest the opening for the prompt (spec §6.6):
│  │  │  │                  every pick over NOTES_FLOOR, written before the memory cut
│  │  │  └─ self_notes.rs   self-note (@self) subsystem: recent/relevant, graph
│  │  ├─ introspection.rs   get/set_sampling, get/set_system_message, get_last_user_message_time
│  │  ├─ followups.rs       followup_plan/followup_cancel (spec §9.3.6) — gated by the
│  │  │                     profile's switch (ToolGate::Followups), withheld from a sub-agent;
│  │  │                     the weekday check, the pending caps, writes to `followups`
│  │  ├─ llm.rs             get_llm_name/get_llm_history — the language model's
│  │  │                     name and the profile's history of model changes
│  │  │                     (spec §9.14); the naming mirror of self_model.rs
│  │  ├─ python.rs          python_exec (Wasmer sandbox or local); what the code
│  │  │                     saves to /w/out is stored with the chat, and the files
│  │  │                     a call names are copied into /w/in before it runs
│  │  │                     (docs/history/sandbox-file-exchange.md)
│  │  ├─ web.rs             web_search (multi-provider DDG/Mojeek/Ecosia + anti-bot,
│  │  │                     incl. a captcha served behind HTTP 200) + two
│  │  │                     extractions: extract_readable (prose, for ranking)
│  │  │                     and extract_rich (+headings/code, for fetch_url)
│  │  ├─ fetch.rs           fetch_url (page fetch + summarization via the engine;
│  │  │                     over a shared::net::GuardedClient — the URL is the
│  │  │                     model's, so local/private addresses are refused;
│  │  │                     a page over the attachment budget is attached to the
│  │  │                     chat instead of being cut — ChatEffect::AddAttachment,
│  │  │                     named by what a second field confirms: og:title, an
│  │  │                     <h1> the <title> begins with, the <title> without its
│  │  │                     site segment (NameFields; spec §9.3.1);
│  │  │                     a YouTube link is answered with metadata + a pointer
│  │  │                     to youtube_watch instead of "no readable text";
│  │  │                     a cut at MAX_EXTRACT_CHARS is stated in the result
│  │  │                     and in the attachment, with the last heading)
│  │  ├─ youtube.rs         youtube_watch: what a video says and shows. Free
│  │  │                     metadata (watch page/oEmbed, pure parse) + the video
│  │  │                     call via shared/video; degrades to metadata when no
│  │  │                     provider is configured. transcript: true adds the
│  │  │                     words — one call, split on a marker; a large one
│  │  │                     becomes a chat attachment. With a provider that reads
│  │  │                     the whole video (reads_segments() is false — the
│  │  │                     gateway's) the segment is a sentence of the prompt
│  │  │                     (segment_in_words), length_gate measures the whole
│  │  │                     video, and the result says the whole was read — spec §9.9
│  │  ├─ gateway_live_tests.rs  #[ignore]: youtube_watch on the gateway's client, as
│  │  │                     the agentic loop calls it (docs/install.md §7.1)
│  │  ├─ image_gen.rs       image_generate: a picture drawn by the image slot's
│  │  │                     provider via shared/image_gen (spec §9.15). The
│  │  │                     original is kept as a `generated` chat file
│  │  │                     image-N.<ext> (ChatEffect::AddChatFile), a copy goes
│  │  │                     back as a ToolImage; `images` resolves the chat's
│  │  │                     handles (chat_inputs). TurnDraws — the turn's
│  │  │                     ceiling and the stop after a refusal, in
│  │  │                     ToolContext::draws; gated by ToolGate::ImageGen
│  │  ├─ calc.rs            calculate (our own math expression evaluator)
│  │  ├─ datetime.rs        current_time (date/time, chrono)
│  │  ├─ fs.rs              fs_read/fs_write/fs_list (files; fs_enabled gate + sandbox)
│  │  ├─ attachment.rs      attachment_read (one page of an attached file) +
│  │  │                     attachment_search (by meaning, chat-scoped index);
│  │  │                     both read the snapshot/index, never the disk — spec §9.7
│  │  ├─ history.rs         history_read (one page of the folded-away part of this
│  │  │                     conversation) + history_search (over `cache.db`'s
│  │  │                     full-text index, no embedder — the local 8k user is who
│  │  │                     compression is for). Offered only while the chat has a
│  │  │                     folded range, the same condition that puts the summary
│  │  │                     block in the prompt — spec §6.7. A two-character
│  │  │                     word walks the range's blocks (HistoryView::blocks)
│  │  ├─ chats.rs           chat_search + chat_read over the profile's *other*
│  │  │                     chats (optional, off by default). ChatRef snapshot +
│  │  │                     snapshot_other_chats — the one place the scope is
│  │  │                     decided (profile, not this chat, nothing hidden);
│  │  │                     search over `cache.db` scoped in SQL, reads via the
│  │  │                     history renderer — spec §9.11
│  │  ├─ branches.rs        branch_read and branch_search — the two tools that
│  │  │                     reach a parked branch (optional, each off by default):
│  │  │                     the list of a chat's tails and one of them as a paged
│  │  │                     transcript, addressed as `/branch N K` is; and a scan
│  │  │                     of the tails for a query's words, a hit naming its
│  │  │                     tail and page. BranchShelf — the open chat's tails
│  │  │                     rendered per turn; another chat's are read from its
│  │  │                     file under chats.rs's snapshot and guards — spec §9.17
│  │  ├─ story.rs           story_status (gate ToolGate::Story = tools.story) and the words a story
│  │  │                     run's landing is told in: the notification, the question, the stop,
│  │  │                     the quit — model-facing, so in the profile's language (spec §9.16);
│  │  │                     story/conversation.rs — story_create (an ordinary tool: the canon as
│  │  │                     arguments, every problem named, the draft stored with P1 open) and
│  │  │                     story_continue (loop-executed, like start_dialogue), their schemas,
│  │  │                     refusals and started lines, and the reminder line (PR 9)
│  │  └─ subagent.rs        call_subagent — schema + args; the loop runs it (ADR 0010)
│  ├─ spellcheck/           check, segment, dict, mod — Hunspell + segmenter + personal dictionary
│  ├─ story/                Fabula's engine (docs/history/fabula.md §3; the simulation removed after M3, §6
│  │                        T28): port.rs — LlmPort and the one policy every answer walks (a cut
│  │                        or a transient failure tried once more, an invalid reply repaired once
│  │                        quoting the validator, a refusal final); engine.rs — the port over the
│  │                        chat's EngineBackend, every attempt into the call log, the schema sent
│  │                        to the provider where it enforces one, else the fallback, a role's own
│  │                        sampling; schema.rs — Schema, the dialect by construction, printed in
│  │                        the order declared, and the validator that runs before serde;
│  │                        dialect.rs — the dialect's own check of the printed JSON; writer.rs —
│  │                        who writes, read from the settings with the turn: the chat's model, a
│  │                        cloud's with its client, or what is missing of one; single.rs —
│  │                        B0, one writer in one session (`LlmPort::session`), rebuilt from the
│  │                        call log on a resume; an `Ask` names the chapter it writes (M3's story
│  │                        at `b0/`, chapter n at `ch<n>/b0/`); a version that comes back
│  │                        unchanged opens the session again from itself (`opens_at`), a fresh
│  │                        reader's critique next, and twice running ends it (`Ended::Settled`);
│  │                        idea.rs — the person's own words beside the canon, kept in the
│  │                        approval's evidence and clipped to the window; single_story.rs — the story tools' engine (PR
│  │                        15, T25–T27): P1, a chapter as a session of its own to 24 revisions
│  │                        under the chapter's budget, P2, a person's change as one turn over the
│  │                        version and their notes; author_prompts.rs — the canon as the writer
│  │                        reads it, never a planted token, and the rules of the prose; export.rs
│  │                        — the story as markdown, for the hidden runner; whole.rs — a chat's
│  │                        story as one text for `/story`: the attached chapters, the database
│  │                        filling the gaps, the title from the `story_create` call; board.rs — the story runs out: a story claimed
│  │                        by one run at a time, the call each is in, what `story_status` and a
│  │                        quit read; run.rs — a run as the app starts it (PR 8): the story opened
│  │                        from its chat's directory, the window the settings or the engine name, the time limit cancelling the calls so
│  │                        the engine stops at a turn, the landing's data read from the stores;
│  │                        answer.rs — the person's reply to a pause read by one
│  │                        schema-constrained call (the Listener), conservatively, and the
│  │                        resolution with its evidence (PR 9); conversation.rs — what the chat
│  │                        tools do to a story's files: an id from the title, the draft stored
│  │                        and P1 opened with no call, the pending question answered from the
│  │                        person's rows and the story claimed for the run that follows; eval.rs
│  │                        — M3's hidden runner (PR 13), `mindfork story-eval`: B0 alone now,
│  │                        the systems' names kept for M3's stories on disk, the frozen premises
│  │                        held to `premises/SHA256SUMS`, the model named by the command's options,
│  │                        a story written into its own directory with its markdown and trace, a
│  │                        batch that skips what ended; judge.rs — its blind judging (PR 14),
│  │                        `story-eval judge|verdict`: a judge of the panel on its own wire and
│  │                        call log (`Role::Judge`), each pair read both ways as Story 1 and 2, a
│  │                        control's rival its paragraphs shuffled, one record a reading; the count
│  │                        of the votes (both orders agreeing), ties no win, the binomial tail;
│  │                        live_route.rs — the route the live smokes run on
│  ├─ profiles.rs           pure profile operations (sanitize_name, ProfileEdit)
│  ├─ chat_search_sort.rs   chat list filter/sort
│  ├─ companion_memory.rs   the companion's memory blocks (spec §6.6): the memory cut,
│  │                        the earlier conversations (picked and rendered over the
│  │                        chats in memory) and the notes block's render — shared
│  │                        room by the observations' water-filling
│  ├─ chat_search.rs        to_fts_query: raw input → a *literal* FTS5 MATCH (every
│  │                        token quoted, inner quotes doubled; tokens under the
│  │                        trigram 3-char floor dropped). QueryWords: the model's
│  │                        searches split by what answers each word — the index
│  │                        (3+ chars) or a whole-word check (2 chars); relax_query
│  │                        drops words found nowhere (spec §9.11). Pure, tested
│  │                        without a DB
│  ├─ chat_links.rs         the `chat://<id>` address scheme (spec §9.11, §11.3):
│  │                        the single producer (`uri`/`short_id`) and reader
│  │                        (`hex_needle`, `resolve_prefix`, `find_refs`) shared by
│  │                        the tools that mint addresses and the feed that draws
│  │                        them. `find_refs` returns only addresses that resolve
│  ├─ rename_chat.rs        auto-title (digest, cleanup, trigger predicates), renaming
│  ├─ chat_export.rs        format_conversation / format_range (copy the conversation or part of it)
│  ├─ chat_files.rs         a chat's stored files on disk (data/files/<chat-id>/): store
│  │                        under a free name (a call's output, or an original
│  │                        /file attach kept), find the unlisted, delete our copy;
│  │                        marks what a call wrote as a download (`mark`,
│  │                        Zone.Identifier, track §13 U11)
│  ├─ chat_inputs.rs        the chat's files as ONE numbered list — attachments, stored
│  │                        files, the messages' images — with each one's name in
│  │                        /w/in; the numbering /file list, /file remove, the pinned
│  │                        block and python_exec's `files` all take; `open_path`
│  │                        says what a handle means on disk for /file open.
│  │                        `items` numbers a fresh list; `reconcile` re-derives one
│  │                        while carrying the #N and the /w/in name a turn already
│  │                        promised, so a round that adds a file cannot renumber
│  │                        under a model still reading the block (ToolContext.inputs,
│  │                        refreshed by ToolContext::sync_inputs once a round).
│  │                        An image that is a copy of a listed file
│  │                        (`MessageImage::file_id`, /image generate) is that
│  │                        file's item, as an attachment's original is
│  ├─ rag_command.rs        /rag add|remove|list|rebuild parser
│  ├─ compaction.rs        history compression, pure part: one renderer of a
│  │                       message range (parameterized by the tool-result clip,
│  │                       so what the summarizer saw is what the reader can
│  │                       re-read) feeding both the digest — which, unlike the
│  │                       title one, carries tool activity, the invisible bulk of
│  │                       a long chat — and `HistoryView`, the paginated view the
│  │                       read-back tools serve; plus the cut planner (snapped to
│  │                       a User boundary), the two prompts and the overflow
│  │                       detector behind the "the window is full" hint
│  ├─ compact_command.rs   /compact parser
│  ├─ reindex_command.rs    /reindex parser (top-level, not a /rag subcommand: it
│  │                        spans notes, attachments and every profile's base)
│  ├─ attachment_index.rs   IndexBoard: which attachments' search indexes are being
│  │                        built, their progress (attachment_search waits on it),
│  │                        and the outcome note held until the file lands
│  │                        (docs/research/attachment-birth-turn.md §5)
│  ├─ file_view.rs          a text for the feed to show (`FileView`: its kind by its
│  │                        name, the cap, what a terminal would act on left out) and
│  │                        `split_save`, where a name ends and a path begins
│  ├─ story_command.rs      /story [list|view|save] parser
│  ├─ file_command.rs       /file attach|remove|list|view|save|open|folder parser + FileProgress
│  │                        (chat attachments and stored files, spec §9.7,
│  │                        docs/file-attachments.md; opening goes through
│  │                        shared/os_open.rs)
│  ├─ image_command.rs      /image attach|remove|list parser + ImageProgress
│  │                        (images staged for the next message, spec §9.10)
│  ├─ image_fetch.rs        downloads an image named by URL (`/image attach <url>`):
│  │                        http(s) only re-checked per redirect, ≤5 hops, timeouts,
│  │                        a byte ceiling on the stream; the address itself is not
│  │                        filtered — the user typed it (spec §9.10)
│  ├─ image_name.rs         a pasted image's name: the naming request (English, muted),
│  │                        the answer → `[a-z0-9-]` slug, `clipboard/<slug>.png`, the
│  │                        name made unique in a chat, and `NameBoard` — whether a name
│  │                        may still land (docs/research/pasted-image-names.md)
│  ├─ image_prepare.rs      decode/downscale/normalize an attached image to png|jpeg
│  │                        (the `image` crate; a png already within the ceiling is
│  │                        passed through byte for byte); `jpeg_copy` — always JPEG,
│  │                        for a messenger's photo
│  ├─ exit_command.rs       /exit | /quit parser — the typed route out, for terminals
│  │                        that claim both Ctrl+Q and F10 (spec §11.7)
│  ├─ tts_command.rs        /tts [N|all|stop] parser (speech synthesis, spec §11.9)
│  ├─ followups.rs          the follow-ups' rules (spec §9.3.6), pure: deliverable_at
│  │                        (quiet hours, the day's cap), parse_when/weekday_named, the
│  │                        notice and the silence clause, is_silent, the local clock
│  ├─ time_row.rs           the time rows (spec §6.2): a dated line per user message,
│  │                        derived from the stored timestamps when a request is built
│  │                        (full on the first seen and on a new day, compact within one);
│  │                        `gap` — a duration in two number-neutral units, which
│  │                        `get_last_user_message_time` shares
│  ├─ rag_ingest.rs         scan, read_text, RagProgress (indexing progress types)
│  ├─ cli.rs                our own micro CLI argument parser (all text lives in locale bundles;
│  │                        `story-eval`, hidden, hands its arguments to the runner unread)
│  ├─ bridge/               the messenger bridge below the orchestrator (ADR 0013):
│  │                        `Inbound`/`Outbound` — the plain data a channel and the
│  │                        orchestrator exchange — the pairing code, the messenger's
│  │                        commands, a forward as a quote; `telegram.rs` reads Telegram's
│  │                        messages into them (private chats only, never a bot), and
│  │                        `photo` makes a drawn picture what `sendPhoto` takes
│  ├─ backup.rs             data backup/restore (zip, transactional, optional AES-256
│  │                        password — spec §12.3); reports phase progress through a
│  │                        callback, the CLI prints it (sandbox_setup's shape)
│  │  ├─ parallel.rs        the worker pool both halves run on: an entry compressed
│  │                        whole into a one-entry zip on a worker, appended raw
│  │                        (`raw_copy_file`) by the writer as it lands, the database's
│  │                        compaction the first job; unpacking on per-worker handles
│  │                        (docs/research/backup-speed.md)
│  │  ├─ chunked.rs         a big entry on many threads: deflate in 1 MiB chunks ended
│  │                        by a sync flush, assembled in order into a one-entry zip
│  │                        by the writer — WinZip AE-2 applied here with a password
│  │  └─ dates.rs           the dates entries carry: written as the file's mtime (DOS
│  │                        date + `UT` field, kept by a raw copy since zip 9.6; the
│  │                        big entry's hand-written headers take `header_date`),
│  │                        read back on restore, the 1980 default read as none
│  ├─ data_stats.rs         `mindfork stats` (spec §12.4): a read-only summary of the live
│  │                        data or of a backup archive — a tolerant projection of the chat
│  │                        file, `db::stats_of_file`/`stats_of_image` for data.db, text and
│  │                        `--json` renderers; nothing is created, migrated or unpacked.
│  │                        `data_stats/compare.rs` — `--compare`: chats by the ids of their
│  │                        messages (ahead / diverged), database rows by key and digest,
│  │                        stories by their rows (`storage::story::stats`), the verdict;
│  │                        `data_stats/snapshot.rs` — reading the other copy
│  │                        (a snapshot, format-guarded, or an archive — told by the bytes).
│  │                        A story is deleted while its chat is (docs/history/fabula.md §6 T4)
│  ├─ data_migration.rs     schema migration orchestration at startup (ADR 0006): downgrade/
│  │                        corruption gates, pre-migration backup, control-parse
│  ├─ terminal_input.rs     CLI terminal input: the hidden backup-password prompt, and
│  │                        discarding keys typed while a long command was running
│  ├─ themes.rs             `mindfork themes export|check`: which file a name means
│  │                        (a name is a theme of data/themes or a built-in one,
│  │                        anything that looks like a path is that file) and the
│  │                        table a ThemeReport is printed as, in the command's
│  │                        language (spec §11.6)
│  ├─ sandbox_setup.rs      Python sandbox provisioning (mindfork sandbox setup): wasmer +
│  │                        python.webc + wheels from a lock list (sha256), an installed
│  │                        package at another version replaced by its RECORD; cache warmup;
│  │                        packs CPython + site-packages into packed-sandbox.webc
│  ├─ provision.rs          `mindfork setup` — the settings half: the typed flags and
│  │                        `--set KEY=VALUE` applied to AppConfig and VALIDATED before any
│  │                        download (the launch's own preflight_model; a --set key must
│  │                        survive a round trip through the config's types, because
│  │                        #[serde(default)] drops an unknown key in silence);
│  │                        clear_dead_binaries after a successful --llama
│  ├─ llama_setup.rs        llama.cpp downloader (mindfork llama backends|setup|installed
│  │                        |remove)
│  │                        + resolve_binary: what an empty/bare binary setting means
│  │                        (data/llama/'s last install, beside the app, PATH — spec §3.4);
│  │                        the backends are DERIVED from the release's asset names, not
│  │                        pinned; sha256 from the release, resumable download, one
│  │                        directory per install under data/llama/ (spec §3.4)
│  ├─ import.rs             import from the neutral mindfork-import format
│  │                        (docs/import-format.md): profiles + chats from external
│  │                        converters, idempotent (UUIDv5 from keys)
│  ├─ character_card/       character cards (spec §10): `sniff` tells a card from a
│  │                        mindfork-import file by the bytes — a PNG's `ccv3`/`chara`
│  │                        text chunk (`png.rs`: the chunk framing only, the image is
│  │                        never decoded), a CHARX's `card.json`, V1–V3 JSON — and
│  │                        reads every edition onto one `Card`; `profile.rs` maps it
│  │                        onto a new profile (one system message in SillyTavern's
│  │                        order, the examples in a labelled block, always-on lore
│  │                        kept and keyed lore counted) and renders the preview the
│  │                        CLI prints before saving. Nothing in a card is run
│  └─ persona_macros.rs     `{{char}}`/`{{user}}`, the comments, `{{reverse}}` and the
│                           random macros (`{{random}}`, `{{pick}}`, `{{roll}}`): a
│                           persona's are substituted when a request is built, the
│                           random ones drawn from the chat's id so the prefix holds;
│                           a greeting's once, when it is placed (spec §10)
│
├─ entities/                domain types (no I/O); serde-serializable
│  ├─ attachment.rs         Attachment/AttachMode/AttachmentInfo — a file attached
│  │                        to a chat (text snapshot, budget in estimated tokens);
│  │                        AttachmentChunk/AttachmentHit — its semantic index;
│  │                        resolve_handle/Resolved — what `#N`/a name/a path
│  │                        reaches for /file and /image remove (a shared name
│  │                        resolves to all its holders, and is refused; a bare
│  │                        `N` is `#N` unless an item is called that — one core,
│  │                        resolve_handle_by, also behind chat_inputs::resolve)
│  ├─ chat.rs               Chat, ChatSummary, CharacterNames, Chat::from_profile, draft,
│  │                        FeedView (per-chat collapse state of the feed's foldable blocks:
│  │                        two flags plus the blocks a click flipped, named by FoldKey)
│  ├─ chat_branch.rs        Branch/ParkCause — a tail of the conversation off the
│  │                        line (ADR 0015); `Chat::fork_cut`/`fork_at`/`switch_to`
│  │                        (pure), `park_tail` (the cut `Ctrl+R`/`Ctrl+E` share with
│  │                        a fork, under their own cause), `branch_view` → BranchView
│  │                        (the line's variants marks, the parked tails in tree order)
│  ├─ chat_edit.rs          EditTarget/Edited — `Chat::edit_target` (the stored message a
│  │                        bubble's edit changes: a reply's last round with text) and
│  │                        `Chat::edit_message` (trimmed; `edited_at` set, a reply's
│  │                        thought signature cleared; same/empty text refused)
│  ├─ chat_file.rs          ChatFile/FileOrigin — a file stored with a chat (bytes in
│  │                        data/files/<chat-id>/): a call's output, one adopted at
│  │                        startup, an original /file attach kept, or a picture
│  │                        image_generate drew (`generated`, chats 7); the name
│  │                        sanitizer and versioning
│  ├─ feed_landing.rs       FeedLanding/FeedPlace — where the feed stands once a chat is
│  │                        activated, and a row of it that can be found again; what
│  │                        ChatActivated and OpenChat carry (docs/research/feed-landing.md)
│  ├─ live_turn.rs          LiveTurn/LivePartial/LiveTool — the generation in flight on a
│  │                        conversation being activated: what ChatActivated seeds the feed with
│  ├─ message.rs            Message, MessageRole, ToolCallRecord, MessageMetadata
│  ├─ message_image.rs      MessageImage/ImageInfo — an image carried BY A MESSAGE
│  │                        (base64 payload in the chat file, patch-formula estimate);
│  │                        message-scoped, unlike attachment.rs (spec §9.10)
│  ├─ profile.rs            Profile, ProfileSummary, ToolId
│  ├─ note.rs               Note
│  ├─ rag.rs                RagDocument / RagHit
│  ├─ sampling.rs           SamplingConfig, ReasoningEffort, resolve (three-tier priority)
│  ├─ self_model.rs         SelfModel — the per-profile self-model (§9)
│  ├─ story/                Fabula's domain (docs/research/fabula-engine.md §4–§5, docs/history/fabula.md):
│  │                        keys the canon fixes and ids derived from position (`run2`, `ch1/v2`,
│  │                        `q3`); canon.rs — Canon and check() (every problem at once: keys,
│  │                        routes, a map every place of which reaches every other, starts, empty
│  │                        texts) and where each item starts; manuscript.rs — a chapter's versions
│  │                        and their origin, the pauses' questions (P1, P2) and answers
│  ├─ subagent.rs           SubagentRun/RunKind/RunOutcome — a run's record on its parent chat
│  │                        (RunKind::Story since CHAT_SCHEMA 8);
│  │                        RunProgressKind/SubagentProgress (its position — the status-bar
│  │                        chip) and ChildView (a transcript's view) — what the screens are told
│  ├─ followup.rs           Followup/FollowupState/QuietHours — a return the companion planned
│  │                        (spec §9.3.6); stored in SQLite, not in the chat file
│  ├─ task.rs               BackgroundKind/AppTask/TaskRun/TaskList — the app's silent tasks and
│  │                        the tasks screen's snapshot (spec §11.10)
│  └─ workspace.rs          the code workspace attached to a chat (spec §9.12)
│
└─ shared/                  infrastructure and utilities (FSD "shared")
   ├─ api/                  inference engine layer (contract + per-family implementations, ADR 0004)
   │  ├─ contract.rs        EngineBackend, Embedder, ChatRequest/Chunk, ThinkingRef, ToolCallAccumulator (agnostic);
   │  │                     OutputSchema — a reply's schema as its printed text (a RawValue: a Value would sort
   │  │                     its properties), and `enforces_output_schema`, false unless a client overrides it (every cloud wire does)
   │  ├─ openai/            OpenAI family:
   │  │  ├─ client.rs+wire.rs   Chat Completions: OpenAiClient (reqwest+SSE, /health probe, embed; local/external/proxy — sampling sent as-is; xAI — `for_xai`: GET /models/{name}, the efforts the model lists;
   │  │  │                      the OpenRouter gateway — `for_openrouter`: the gateway's dialect, GET /model/{slug}, GET /key, attribution headers;
   │  │  │                      a schema as `response_format` json_schema, constrained everywhere but DeepSeek and a gateway model whose entry
   │  │  │                      lacks `structured_outputs`, the gateway asked for `provider.require_parameters`)
   │  │  ├─ gateway_tests.rs    #[cfg(test)]: the gateway client against a local stub — dialect, muted effort, headers, key verdicts
   │  │  ├─ xai_tests.rs        #[cfg(test)]: the xAI client against the same stub — the entry by name, an effort as the model's list has it, a refused parameter
   │  │  └─ responses/          Responses API: ResponsesClient + wire (OpenAI cloud, /v1/responses — reasoning summaries, effort, verbosity;
   │  │                         a schema as `text.format` json_schema, strict; a refusal part ends the turn as filtered)
   │  ├─ gemini/            native Gemini: client.rs + wire.rs (generateContent, x-goog-api-key — thought summaries, thinkingLevel/Budget, thoughtSignature per call and per text reply;
   │  │                     a schema as `responseJsonSchema`, carried beside the knobs as its printed text)
   │  ├─ anthropic/         Anthropic Messages API: client.rs + wire.rs (Claude, /v1/messages; a schema as
   │  │                     `output_config.format` beside the effort; thinking off as `disabled`, or in the
   │  │                     shape a model's refusal names — `between_tools`, the lowest effort — kept per client;
   │  │                     the prompt cache marked by `ChatRequest::reuse`, the one wire that reads it)
   │  ├─ cloud.rs           a cloud's chat client from its section and key (`cloud_client`): the one
   │  │                     place that knows which wire a provider speaks, for the supervisor's
   │  │                     engines and a story's writer; the key's resolution, stored before env
   │  ├─ catalogue.rs       the provider's model catalogue behind the settings picker: eight
   │  │                     endpoint shapes (OpenAI-compatible / Gemini native / Anthropic /
   │  │                     xAI language-models / OpenRouter's text models / OpenRouter's
   │  │                     embedding models / OpenRouter's speech models —
   │  │                     CatalogueShape::OpenRouterSpeech, the text list under the
   │  │                     gateway's own filter `?output_modalities=speech` /
   │  │                     OpenRouter's models that take video —
   │  │                     CatalogueShape::OpenRouterVideo, the public list under
   │  │                     `?input_modalities=video` without a key and the account's
   │  │                     whole list with one, which does not take that filter) into one
   │  │                     CatalogModel carrying the role the endpoint claimed —
   │  │                     Unstated where it claimed none, ModelRole::Speech for what
   │  │                     answers with speech — ModelFacts (window, price, tools) where
   │  │                     it published them, and `voices` (`supported_voices`, read
   │  │                     leniently); CatalogModel::voice(name) is a voice as a list
   │  │                     entry, and ModelSlot::Speech the slot that is offered them.
   │  │                     ModelFacts::video is what an entry takes as input
   │  │                     (`architecture.input_modalities`) — what ModelSlot::Video's
   │  │                     list is narrowed by, not what a row shows, so
   │  │                     ModelFacts::is_empty ignores it; that list opens with the
   │  │                     Gemini family, which orders it and never narrows it.
   │  │                     CatalogueShape::OpenRouterImages is the gateway's picture
   │  │                     models, `GET /images/models` — typed parameters, an object
   │  │                     where the chat list has an array — for ModelSlot::Image:
   │  │                     ModelRole::Image, ModelFacts::edits from
   │  │                     `input_references`, the SVG-only entries left out
   │  ├─ effort.rs          the reasoning-effort scale across providers: the ladder, a
   │  │                      refusal's own list, "nearest", and the ask-again every client
   │  │                      whose model may refuse a value goes through (EffortWire)
   │  ├─ embed_policy.rs    two Embedder decorators the supervisor stacks over a client:
   │  │                     BatchedEmbedder (a request carries at most MAX_INPUTS = 64
   │  │                     texts; a longer input goes in parts, answered as one list
   │  │                     in order; a part answering another number of vectors than
   │  │                     it had texts is an error) and RetryEmbedder (a transient
   │  │                     failure asked again under retry.rs's RetryPolicy — the
   │  │                     clouds only). See spec §6.8, §9.3
   │  ├─ managed.rs         ServerHandle (managed llama-server process), ManagedConfig, wait_until_ready, ChildExit, PortLedger
   │  ├─ llama_args.rs      the user's raw server arguments: which are refused per ManagedRole
   │  ├─ local_servers.rs   Ollama and LM Studio as the app reads them: what tells each apart, LM Studio's per-instance window, the look on this machine's ports and the list's rows
   │  │                     (a field's flag, the connection, an agent, a fetch) and which LLAMA_*
   │  │                     variables the child loses — a table read from llama.cpp's --help
   │  ├─ sse.rs             a response's body as server-sent events, for every client: the
   │  │                     leading byte order marks off before eventsource-stream sees them
   │  ├─ thoughts.rs        streaming <think> parser (falls back to reasoning_content)
   │  └─ mock.rs            mock engine for tests (#[cfg(test)])
   ├─ storage/              storage
   │  ├─ schema.rs          schema versions (SETTINGS/PROFILES/CHAT/DB_SCHEMA, STORY/STORY_CALLS_SCHEMA)
   │  │                     + pure JSON migration scaffold (Step/JsonArtifact/Assessment, ADR 0006)
   │  ├─ story/             a story's database (docs/research/fabula-engine.md §6, §9): StoryDb,
   │  │                     a handle on an actor — a thread of its own owning the only connections
   │  │                     to the story file and its call-log sibling (outside backups); every read
   │  │                     and write is a job on it. schema.rs — the tables (the simulation's gone
   │  │                     in place, T28), append-only triggers on all but run, the version read
   │  │                     before any DDL, the default rollback journal; writers.rs —
   │  │                     AuthorWriter/RunLogWriter, not Clone (a compile-time assertion), one per
   │  │                     store at a time, given back on drop; actor.rs — the queries: the canon
   │  │                     versioned per document and frozen once approved, the call log read by
   │  │                     address or a run's whole in order; actor_manuscript.rs — the chapters'
   │  │                     versions in their order, the pauses (an answer with its approval in one
   │  │                     transaction), a chapter's spend over the runs the story knows. A run is
   │  │                     numbered past the last of either file, since a restore can put a story
   │  │                     back behind its log. stats.rs — the read-only summary `mindfork stats` takes of a
   │  │                     file or a backup's image, never through the actor: counts and a unit
   │  │                     per row (`<table>/<key>:<digest>`). status.rs — where a story stands
   │  │                     for `story_status`, read through an actor over read-only connections
   │  │                     beside a run that holds the story's own. One open per file per process
   │  ├─ json.rs            atomic write (write-rename + .bak) for config/profiles/chats
   │  ├─ db/               SQLite + sqlite-vec: notes/RAG, isolated by profile_id.
   │  │  │                 God object broken up by domain (docs/history/refactoring-god-objects.md,
   │  │  │                 stage 5; `impl Db` — several blocks, schema/helpers in mod.rs;
   │  │  │                 domain tests — in that submodule's `mod tests`, local `db()`):
   │  │  ├─ mod.rs         struct Db, open/from_conn, version-aware migrate() (baseline_ddl
   │  │  │                 every time + user_version + DB_STEPS inside transactions), ensure_dim
   │  │  │                 (shared by both vec0 tables)/ensure_*_vec_table/vec_dim/table_exists,
   │  │  │                 shared helpers (row_to_note/parse_uuid/parse_dt/cosine)
   │  │  ├─ notes.rs       notes: insert/list/edit/delete + embeddings/semantics
   │  │  ├─ followups.rs   the companion's planned returns (`followups`): insert, the
   │  │  │                 pending ones, close once (delivered/cancelled), the day's count
   │  │  ├─ graph.rs       link graph + supersession + source citation
   │  │  ├─ self_model.rs  self-model: get/upsert/atomic update
   │  │  ├─ attachments.rs the semantic index over `/file attach` files: `fragments`
   │  │  │                 (text and vector, once per text) and each chat's references
   │  │  │                 to them (dimensionality shared with RAG, reset together —
   │  │  │                 spec §9.7)
   │  │  ├─ attachment_move.rs  the index of 0.32 and earlier carried over to the
   │  │  │                 shared fragments at start, and the file compacted once
   │  │  ├─ embed_gen.rs   embedding generations: the counter, the re-embed work
   │  │  │                 queue (global — one embedder invalidates every profile
   │  │  │                 at once) and in-place vector replacement; plus the active
   │  │  │                 model's similarity calibration (same once-per-model fact:
   │  │  │                 embed_calibration/set_embed_calibration, the infallible
   │  │  │                 similarity_scale()) — spec §9.3.4
   │  │  └─ rag.rs         RAG: documents/search/sources/dimensionality + delete by path
   │  ├─ cache/             CacheDb (`cache.db`) — the disposable full-text index over
   │  │                     chat message text: external-content FTS5, tokenize='trigram',
   │  │                     diffed per message (a streaming save rewrites one row) +
   │  │                     `indexed_chats` bookkeeping for the startup pass. A
   │  │                     nullable `sub_id` marks a subagent transcript's rows
   │  │                     (indexed under the parent's chat_id); every query that
   │  │                     names a conversation folds it through
   │  │                     COALESCE(sub_id, chat_id), and `IndexScope` picks one
   │  │                     level of one file. The messages of the chats' parked
   │  │                     branches sit in tables of their own (`parked`,
   │  │                     `parked_fts`), written by the same diff and read by the
   │  │                     person's search alone — no query a tool runs names them.
   │  │                     Every query of the person's search takes `ToolResults`:
   │  │                     `Exclude` adds `role <> 'tool'` (what a tool returned —
   │  │                     the rows stay indexed, so the setting acts at once); the
   │  │                     tools' scoped search reads them always.
   │  │                     Derived data, so open() self-heals: a corrupt file or a
   │  │                     foreign schema is deleted and started empty, never
   │  │                     migrated
   │  └─ mod.rs             Storage facade (thread-safe)
   ├─ embed_identity.rs    identity of the embedding model that produced the stored
   │                       vectors: CANARY_TEXT/CANARY_MATCH + EmbedFingerprint
   │                       (canary vector + display name, matches()). See spec §9.3.4
   ├─ embed_calibration.rs per-model calibration of the similarity gates: probe_texts/
   │                       measure → Calibration (two means) → SimilarityScale (affine
   │                       map anchored on the bge-m3 reference constants; identity when
   │                       nothing is calibrated). Corpus — embed_probes.json, a fixed
   │                       measurement fixture (include_str!, bilingual, DO NOT EDIT:
   │                       it defines the reference constants; allowlisted in
   │                       tools/cyrillic_scan.py). See spec §9.3.4
   ├─ gguf.rs              what a GGUF path can say about the model: parse_shard/Shard
   │                       (the gguf-split `-00001-of-00003.gguf` tail → index/total/stem,
   │                       all() = the parts that must lie beside it) + display_name (a
   │                       model's name for the UI: no directory, no extension, no part
   │                       tail). Used by the managed preflight and by config.rs's
   │                       active_model_name. See spec §3.4
   ├─ embed_prefix.rs      per-model input prefixes: EmbedConvention (none/e5/e5-instruct)
   │                       + PrefixedEmbedder, an Embedder decorator marking each text
   │                       by its EmbedRole. Installed INSIDE EmbedGuard, so the canary
   │                       and the calibration probes go through it. Default `none` —
   │                       a no-op. See docs/research/embedding-input-prefixes.md
   ├─ config.rs            AppConfig and its sections (Engine/Embed/Tool/Interface/Impersonation…)
   ├─ credits.rs           app metadata for the "About" dialog (F1): brand name,
   │                       author, links, license text (MIT), the model-output
   │                       disclaimer (DISCLAIMER.md — a supplement, kept OUT of
   │                       LICENSE so the MIT text stays byte-identical), plus the
   │                       Russian translations of both (docs/legal/, unofficial —
   │                       license_text/disclaimer_text pick by interface language),
   │                       build_date() — the MINDFORK_BUILD_EPOCH stamp build.rs
   │                       compiles in, rendered as an ISO date; None in a debug
   │                       build, where a build script that did not re-run makes
   │                       the stamp older than the source (spec §11.7),
   │                       components
   │                       (name/version/license) + gates (names ↔ Cargo.toml,
   │                       versions ↔ Cargo.lock, LICENSE carries nothing but MIT,
   │                       each translation mirrors its original's structure)
   ├─ markdown/            our own pulldown-cmark renderer (ADR 0003): tables + LaTeX +
   │  │                    theme. God object broken up by subsystem (docs/refactoring-god-
   │  │                    objects.md, stage 6; internal wiring via re-export; subsystem
   │  │                    tests in each submodule's `mod tests`, shared helpers in `mod testkit`):
   │  ├─ mod.rs            render/render_with + highlight_code (highlighting without ``` —
   │  │                    for feed tool cards) + styles from the palette
   │  ├─ writer.rs         Writer: pulldown-cmark event walker → lines
   │  ├─ code.rs           code block highlighting (syntect: syntax + theme from the palette).
   │  │                    SYNTAX_SET = the dump build.rs assembles from syntect's bundled
   │  │                    syntaxes + the grammars vendored in syntaxes/ (its SOURCES.md,
   │  │                    docs/history/vendored-syntaxes.md); canonical_lang maps only what
   │  │                    no grammar answers — an alias shadows a real grammar
   │  ├─ table.rs          TableBuilder + render_table (table layout/rendering)
   │  ├─ latex.rs          LaTeX→unicode: delimiter normalization + command converter
   │  ├─ html.rs           text of raw HTML blocks (pulldown gives them as opaque chunks
   │  │                    with no Text events, so they used to render as nothing):
   │  │                    tags stripped, script/style dropped, entities decoded (§11.4)
   │  ├─ mermaid.rs        ```mermaid → text graphics, whitelist + hard fallback to source
   │  ├─ speak.rs          speakable_text: TTS-ready text (code/mermaid/tables/
   │  │                    display-math → a spoken-aside note; §11.9)
   │  └─ telegram.rs       telegram_parts: markdown → Telegram's HTML subset, cut between
   │                       blocks into messages ≤ 4096, each with its plain text (§11.13)
   ├─ messenger/           the messengers' wires (ADR 0013): `telegram.rs` — the Bot API
   │                       client (getMe/getUpdates/sendMessage/sendChatAction, getFile and
   │                       a capped download, sendVoice, sendPhoto; no error carries the
   │                       token's URL);
   │                       `telegram_fake.rs` (tests) — a Bot API of the tests' own that a
   │                       message, a photo or a voice note "from the phone" is put into,
   │                       and that keeps the voice notes the bot sends
   ├─ mcp.rs               minimal MCP client (stdio, tools-only, 2025-11-25 revision):
   │                       McpConnection (transport, testable over a duplex) + McpClient
   │                       (subprocess: kill/exited monitor, Job Object kill-on-close,
   │                       .bat/.cmd forbidden) + parse_call_result (what the model reads
   │                       of a result) + StderrTail (a server's last stderr lines, the
   │                       cause line picked out). See spec §9.6, ADR 0007
   ├─ oklab.rs             colour arithmetic for the themes: the WCAG contrast
   │                       ratio, sRGB↔OKLab (out of gamut the chroma gives way
   │                       and the lightness holds), `fit` — a colour moved along
   │                       lightness by the smallest amount that clears a floor on
   │                       every ground — and `shifted`, a background moved by a
   │                       given distance (docs/history/theme-modes.md §10.2)
   ├─ net.rs               address policy for URLs the MODEL chose (fetch_url,
   │                       web_search page fetches): GuardedClient = a DNS
   │                       resolver that only returns allowed addresses (so the
   │                       approved address is the connected one — no rebinding
   │                       window) + an IP-literal check hyper's connector would
   │                       otherwise skip + a per-hop redirect check. Off-limits:
   │                       loopback/private/link-local/CGNAT/multicast/reserved and
   │                       their IPv4-mapped spellings. tools.web_allow_private
   │                       opens them; /image attach <url> is NOT affected (the
   │                       user types that one). The same ranges are also published
   │                       as a CIDR list (BLOCKED_V4/V6 + sandbox_net_rules), which
   │                       the Python sandbox hands wasmer as its own filter — one
   │                       test holds the list against the predicate. See spec §9.3,
   │                       docs/research/safe-defaults.md D4
   ├─ console.rs           whether this process owns its console alone
   │                       (GetConsoleProcessList = 1, what a double-click from
   │                       Explorer gives) — and, when it does, waiting for Enter
   │                       after a refusal, since Windows destroys that window with
   │                       the process. Unix always answers "no". See
   │                       docs/research/robustness-and-defaults.md D3
   ├─ child_env.rs         what a child the MODEL drives does not inherit: the
   │                       credential-shaped variable names and the ones settings
   │                       name as key sources, removed from the local Python
   │                       interpreter and the workspace commands. llama-server and
   │                       MCP servers keep the whole environment (spec §9.6, D5/D6)
   ├─ http_stub.rs         #[cfg(test)]: a scripted HTTP server over a real socket
   │                       for the clients that are not engines — speech and
   │                       video — one step per request, every request kept, one
   │                       beyond the script answered `500`
   ├─ http_text.rs         a fetched page's body → text, for both readers of
   │                       model-chosen pages (fetch_url, web_search's result
   │                       fetches): Content-Encoding undone (gzip/deflate — the
   │                       request advertises none, some servers compress anyway;
   │                       inflated size bounded, an unknown coding an error; the
   │                       body itself read under the same ceiling as it arrives,
   │                       so a model-chosen page cannot fill memory — N3),
   │                       then text_decode with the Content-Type and the host's
   │                       TLD as the hint. reqwest's text() is NOT used: built
   │                       without `charset`, it is from_utf8_lossy. See spec §9.3.1
   ├─ text_decode.rs       bytes → text by an order: BOM → the bytes when they read
   │                       as UTF-8 (more characters decode than sequences break)
   │                       → pure ASCII: what is declared → a declaration the bytes
   │                       do not refute (Content-Type charset, <meta>/XML
   │                       declaration up to <body>; a disagreement settled by
   │                       whether the detector's guess reads like one) →
   │                       chardetng with a TLD hint. Transport-free, and its
   │                       local-file side serves fs_read, the code tools'
   │                       TextFile, the changes screen, /file attach and /rag:
   │                       decode_file (a NUL is binary unless the file is whole
   │                       BOM'd UTF-16; <meta> read only for markup, by
   │                       extension), encode (names the character an encoding
   │                       cannot store; UTF-16 written by hand), round_trips (the
   │                       check an edit is written back behind), tld_hint (the
   │                       interface language → the detector's hint)
   │                       (docs/research/local-file-encoding.md §3)
   ├─ ui.rs                small rendering helpers: dim_background, scrollbar,
   │                       paint_canvas (the full colour mode: the pass over a
   │                       FINISHED frame that puts the palette's canvas and text
   │                       colour under every cell a widget left at the terminal's
   │                       default — a no-op in the system mode) with
   │                       set_background/ERASE_SCREEN/RESET_STYLE, the bytes
   │                       app/runtime erases the terminal to a new canvas with;
   │                       strip_styles (the monochrome mode: the pass that takes
   │                       every colour and attribute off the finished frame and
   │                       leaves reverse video on the cells drawn on MONO_MARK);
   │                       finish_frame (both passes, the one call a frame ends
   │                       with); mark_selected (a list's `› ` marker where
   │                       styling alone said which row is selected)
   │                       (spec §11.6, docs/history/theme-modes.md),
   │                       ListScroll (a list's scroll offset kept between frames —
   │                       the ONLY place a ListState is built; see spec §11.2),
   │                       prime_full_redraw (full-redraw sentinel — space +
   │                       marker modifier, doesn't touch wide-glyph tail cells),
   │                       screen_chrome (a full-screen screen's panel + footer
   │                       strip) and the ONE hotkey grid: hint_grid_layout /
   │                       widest_hint_grid / render_hint_grid (+ the hotkey_grid
   │                       convenience). Right-aligned, columns lined up
   │                       vertically, an incomplete bottom row under the columns
   │                       above; the chat bar passes its status pill as `lead`
   │                       and keeps only its keep order and its F1 rule locally. Every
   │                       footer and the bar come out of here, so they cannot
   │                       drift (spec §11.1,
   │                       docs/history/status-hints-unified.md). Shedding is
   │                       here too — capped_hint_grid / keep_hints, one rule
   │                       for the bar and the footers; footer_keep_order (F1,
   │                       Esc, then the list's order) and footer_rows (a third
   │                       of the window, no row the panel needs) bound a
   │                       screen's footer (spec §11.1.1). Border titles
   │                       too: fit_title (whole parts, the Esc one first),
   │                       title_forms / fit_title_pair / titled_panel (a
   │                       panel's two titles, never one over the other; the
   │                       feed's header is the same rule); and the small
   │                       window's pieces (spec §11.1.1): MinSize (the smallest
   │                       window a layer is drawn in), render_too_small + WayOut
   │                       (the notice, and the keys it names), Prompt (a modal
   │                       question as tall as its wrapped text, its keys on the
   │                       border or in the body — never cut) with confirm_prompt,
   │                       legend_width (what a popup's border needs for its keys)
   ├─ wrap.rs              word wrap by column (unicode-width) + width-aware truncation
   │                       (truncate_to_width — tail, elide_middle — both ends kept);
   │                       wrap_hanging — a wrap under a prefix repeated on every
   │                       row (a quote's `> `, a gutter's `│ `; the monochrome mode)
   ├─ i18n.rs              agent scaffold language (axis A) + UI (axis B): Lang(Ru/En/Ext)/
   │                       Locale/t/tf, built-in locales/{ru,en}.json + external
   │                       data/locales/*.json (init/registry, docs/history/i18n-external-locales.md)
   ├─ theme.rs             Palette (user/assistant/tool/… roles), auto/dark/light.
   │                       Palette::for_interface — the ONE place the interface
   │                       settings become a palette: the colour mode, its theme,
   │                       the compatibility flag. The full mode's palettes
   │                       (Palette::full, FULL_THEMES) are dark/light on the
   │                       canvas they were tuned against (CANVAS_DARK/LIGHT, the
   │                       `canvas` field; Reset = the terminal's own). The
   │                       contrast floors are tests here (spec §11.6).
   │                       The monochrome mode is Palette::mono — the `mono` flag
   │                       widgets read to say in glyphs what styling said, with
   │                       the helpers that say it: selected_mark, tab_label, the
   │                       bracketed keycap, and selection/search_match, the two
   │                       styles drawn on MONO_MARK (reverse video after the pass).
   │                       Palette::full answers a built-in name first
   │                       (Palette::built_in), then the user's themes.
   │                       Colour only: keycap/hint/hint_marked (the one place a
   │                       "dangerous" red keycap is chosen) — the grid that lays
   │                       hints out lives in ui.rs, one layer up.
   │                       Auto's polarity-dependent values (the `dark` flag and
   │                       the keycap/selection backdrop) come from a process-wide
   │                       OnceLock set once at startup — set_detected_background
   ├─ user_theme.rs        the user's themes, data/themes/<name>.json: ROLES (the
   │                       ONE table of the palette's colours — what a file's keys
   │                       are read by, a report lists and an export writes),
   │                       parse (named colours kept, the rest fitted to the
   │                       contrast floors), ThemeReport, export, and the
   │                       process-wide Registry read once at startup (init);
   │                       tests bring their own through with_registry, a
   │                       thread-local override (spec §11.6)
   ├─ colour_depth.rs      how many colours the terminal draws: Terminal.app without
   │                       COLORTERM=truecolor gets the 256 — a last pass of
   │                       ui::finish_frame maps every RGB colour to its nearest
   │                       (cube or grey ramp), read once at startup (spec §11.6)
   ├─ mouse.rs             the mouse reports the app asks for (spec §11.3): button and
   │                       drag reports in SGR (`?1000h ?1002h ?1006h`), not crossterm's
   │                       EnableMouseCapture with every movement; Windows asks the
   │                       console through crossterm's input mode. What a press
   │                       selects by: `SelectUnit` from `ClickCounter` (a double
   │                       and a triple click on one cell within `MULTI_CLICK`)
   ├─ notify.rs            notifications (spec §11.12): NotificationSettings/NotifyEscape
   │                       (read leniently), the OSC 777/OSC 9 escape and the bell (tmux
   │                       passthrough), the ntfy push (title in the query, bearer token)
   ├─ osc11.rs             asking the terminal for its background (OSC 11), so Auto
   │                       can follow it: pure parse/luminance + a two-phase IO half
   │                       (begin in main.rs before Storage::open, harvest in
   │                       app/runtime after ratatui::init; Windows does both at
   │                       once). docs/terminal-background-detection.md
   ├─ os_open.rs           opening one of a chat's files, or its folder, in the desktop
   │                       (`/file open`/`/file folder`, fork F9 of
   │                       docs/history/sandbox-file-exchange.md): `ShellExecuteW` / `xdg-open` /
   │                       `open`, one argument and no shell line, plus the policy that
   │                       makes that safe — `is_document`/`decide`, an allowlist of
   │                       document types, everything else opening the folder it sits in
   │                       (the chat's folder holds what `python_exec` wrote). Blocking:
   │                       callers run it on the blocking pool. `FROM_ELSEWHERE`,
   │                       `zone_of`, `set_zone`: Windows' mark of a download, which
   │                       makes Office open a call's workbook or document in
   │                       Protected View (a CSV only if Excel's text-file setting is on)
   ├─ keys.rs              layout-independent Ctrl shortcuts (`hotkey_char`: Windows
   │                       keyboard-layout resolution → JCUKEN table → pass-through);
   │                       the image paste's `Alt+V` (`is_image_paste_chord`), read
   │                       by the chat and by `mindfork keys`
   ├─ server.rs            ServerStatus (server status for the UI)
   ├─ session_budget.rs    `SessionBudget` — the app's request streams: the permit
   │                       count of `sessions` and, over a shared KV pool, a token
   │                       reservation per stream (calibrated prompt estimate —
   │                       the tool schemas counted as the wire sends them,
   │                       `openai::tools_json`; roll-usage-calibration §3.1 —
   │                       + reply cap) that waits for room rather than overflowing
   │                       the pool; `price`/`acquire`/`record_usage`, one ratio per
   │                       `Shape` of request — the turn's rounds, a child run's, a
   │                       loop's, the roll, the title, impersonation, the page
   │                       summary — recorded by each kind for its own
   │                       (title-impersonation-usage §3.1, the summary's since
   │                       page-summary-usage §3.1), plus the
   │                       **silent lane** (`acquire_silent`: one permit for the
   │                       app's own background requests over the same pool sum,
   │                       labelled so the tasks screen can say which task waits,
   │                       and displaceable: a child token the holder streams on,
   │                       cancelled by an interactive waiter that would then fit —
   │                       `stream_token`/`displaced`, `SILENT_YIELDS_MAX`).
   │                       Here rather than in `app` because `features::tools`
   │                       (the summary) reserves too. Spec §6.3,
   │                       docs/research/admission-by-budget.md, silent-tasks-budget.md,
   │                       silent-preemption.md
   ├─ image_gen/           image generation for `image_generate` (spec §9.15):
   │                       the `ImageGenerator` contract (`draw` → a `Picture` or
   │                       `Drawing::Refused`, an answer; an `Err` is everything
   │                       else) and four clients — `OpenAiImages`
   │                       (`/images/generations`, `/images/edits` with `data:`
   │                       URLs), `XaiImages` (xAI's dialect of them: the ratio,
   │                       `b64_json`, `image`/`images` with `<IMAGE_n>`, the
   │                       price in ticks, the charged refusal), `GeminiImages`
   │                       (`generateContent`, `responseModalities: ["IMAGE"]`, a
   │                       thought signature dropped) and `GatewayImages` (the
   │                       gateway's `/images`, sending only what the model's
   │                       `GET /images/models` entry lists). `resolve(settings, key, attribution)` →
   │                       `ImageGenSlot` — the tool's switches and the config or
   │                       what it lacks (`Missing`). A slot of its own like video:
   │                       the providers that draw are not the ones that chat.
   │                       Key — the stored key of the provider the settings name
   ├─ video/               video understanding for `youtube_watch`: the
   │                       `VideoUnderstanding` contract + two clients of it,
   │                       `GeminiVideo` (`generateContent` with a `file_data`
   │                       YouTube URL) and `GatewayVideo` (gateway.rs — the
   │                       OpenRouter gateway's `chat/completions` with a
   │                       `video_url` part, non-streaming; §6 below);
   │                       `client(cfg)` builds the one `VideoConfig.provider`
   │                       names, and `reads_segments()` says whether a segment
   │                       is the provider's to cut — `true` by default, `false`
   │                       for the gateway's. A slot of its own, like TTS — only
   │                       Gemini takes video, so routing it through the chat
   │                       engine would deny it to local-model users. Key — the
   │                       shared key of the provider the settings name, Gemini's
   │                       or the gateway's (ADR 0008); `VideoConfig`'s `Debug`
   │                       redacts it. gateway_tests.rs — #[cfg(test)], against a
   │                       local stub answering with the gateway's own measured
   │                       bodies; gateway_live_tests.rs — #[ignore],
   │                       docs/install.md §7.1. Spec §9.9
   ├─ stt/                 speech recognition, the slot that hears a voice note from the
   │                       messenger (ADR 0013 stage C, spec §11.13): `Hearing` — the plain
   │                       data a bot is handed (settings, key, attribution) — and
   │                       `transcriber` → `Transcriber::transcribe`, one route
   │                       (`/audio/transcriptions`) in two shapes: a multipart form
   │                       (OpenAI, a server of the person's own) and the gateway's JSON.
   │                       The note goes as it came; a `400`/`415`/`422` is asked once more
   │                       as WAV and remembered in the session's `WavMemo`. tests.rs —
   │                       against a local stub
   ├─ tts/                 speech synthesis (TTS): `TtsEngine` + `AudioClip` contract,
   │                       `openai` client (`/audio/speech`: `OpenAiTts::cloud`,
   │                       `::external` and `::gateway` — the OpenRouter gateway, whose
   │                       audio format is negotiated and remembered per model in the
   │                       session's `FormatMemo`, and whose answer is read by its
   │                       `Content-Type`) and
   │                       `gemini` client (generateContent + AUDIO), `playback` (rodio
   │                       queue, lazy device open; `SpeechQueue` — what the pipeline
   │                       plays into — with `ahead`, the sound still queued, from each
   │                       clip's length and the player's position; a container decoded
   │                       whole before it is queued, off the runtime's threads;
   │                       `decoder` — without gapless trimming). gateway_tests.rs — #[cfg(test)],
   │                       against a local stub; gateway_live_tests.rs — #[ignore],
   │                       docs/install.md §7.1. `AudioClip::into_mono` — a clip as mono
   │                       samples, what a voice note is written from. See spec §11.9, §6 below
   ├─ voice_note.rs        voice notes, OGG/Opus mono, in Rust (`opus-rs` + `ogg`, no C):
   │                       `encode` (a rate Opus does not take raised to one it does),
   │                       `decode` (to 16 kHz, the pre-skip dropped), `wav`, `resample`
   │                       (ADR 0013 stage C, rule 1)
   ├─ sandbox.rs           SandboxRunner (behind a trait) + two runners: WasmerSandbox,
   │                       the `wasmer` sidecar for sandbox mode (WASIX isolation, §8; runs
   │                       only the packed image, refuses an unpacked site-packages), and
   │                       LocalSandbox, the machine's own interpreter for Local mode. One
   │                       job directory per call for both (prepare_job: the script beside
   │                       in/ and out/, the staged copies, and the working directory that
   │                       makes the relative form work everywhere) and one collect_outputs
   │                       under OutputLimits::DEFAULT once the process exits
   │                       (SandboxOutput.files). The mode picks the runner, never a second
   │                       code path (docs/history/sandbox-file-exchange.md §14)
   ├─ secrets.rs           machine-bound secret storage: cloud API keys + the backup
   │                       password (ApiKeyEntry — one record
   │                       per machine, put_key/stored_key/is_ours): DPAPI (Windows) and
   │                       HKDF(machine-id)+ChaCha20-Poly1305 (Linux). See §12
   ├─ paths.rs             data location (defaults.json) + scaffold/interface language
   │                       (Option<Lang>: explicit or from the OS locale) + dictionary fallback next to the binary;
   │                       ensure_dirs() also seeds a missing dictionaries/ with a localized README (spec §11.5);
   │                       locations() — the program/data/logs folders the "About" tab names (spec §11.7)
   ├─ instance.rs          single-instance
   └─ logging.rs           tracing to a file (stdout is used by the TUI)
```

---

## 4. UI ↔ orchestrator data flow

The heart of the architecture is a unidirectional flow through two `mpsc`
channels. The contract is described in
[`app/events.rs`](../src/app/events.rs).

```mermaid
flowchart LR
    subgraph MAIN["Main thread — render loop (runtime.rs)"]
        POLL["poll input<br/>(crossterm, timeout)"]
        BATCH["event batching<br/>process_input_batch (paste)"]
        SCREEN["ChatScreen / SettingsScreen<br/>handle_key → Intent"]
        VIEW["view model<br/>(read-only projection)"]
        DRAW["ratatui draw<br/>(gated by dirty flag)"]
    end
    subgraph TASK["tokio — orchestrator task"]
        LOOP["select!: cmd_rx / done / status / title / imp / rag"]
        STATE["State: Idle / Generating{id} / Cancelling{id}"]
        DOMAIN["profiles, chats, active_id, Storage"]
    end

    POLL --> BATCH --> SCREEN
    SCREEN -- "Intent→AppCommand (cmd_tx)" --> LOOP
    LOOP --> STATE
    LOOP --> DOMAIN
    LOOP -- "AppEvent (evt_tx)" --> VIEW
    VIEW --> DRAW
```

### Commands and events (the contract)

`AppCommand` (UI → orchestrator) includes: `SendMessage`, `SetDraft`,
`SetFeedView` (which of the feed's foldable blocks are expanded — stored per
chat, the `SetDraft` playbook, §11.3 of the spec),
`RegenerateLast`, `DeleteLastExchange`, `Cancel`, `Impersonate`/
`CancelImpersonation`, `NewChat`, `SwitchChat`, `RenameChat`/`AutoRenameChat`,
`CloneChat`, `CopyChat`, `DeleteChat`, `CreateProfile`/`DeleteProfile`,
`UpdateConfig`/`UpdateProfile`, `RagAdd`/`RagDelete`,
`FileAttach`/`FileRemove`/`FileList`, `SearchChats` (a **raw** content query from
the chat list — escaping it is the orchestrator's job, so that rule lives in one
place), `SearchMessages` (the same raw query answered at **message** level — the
`Ctrl+G` screen), `OpenChatAt { chat, message }` (activate a chat **and put the
feed on one of its messages** — a jump from a search hit), `OpenChat { chat,
landing }` (activate a chat with the feed where the screen asks: the first row
for a followed `chat://` reference, the place it was followed from on the way
back) and
`OpenChatAtFirstMatch { chat, query }` (`Enter` in the list's content mode; the
orchestrator resolves *which* message, since only it holds both the index and the
chat and can therefore order the matches by real chat position),
`Tts`/`TtsStop`, `Compact` (fold the earlier part of the active chat into a
rolling summary — §6.7 of the spec), `ListModels` (**the only question the UI
asks the network**: the settings screen's model picker asking a provider for its
catalogue, and it carries the *slot*, not a key — the orchestrator holds the
config and the secrets, and `orchestrator/catalogue.rs::source` turns the slot's
mode into a `CatalogueRequest`: for the OpenRouter gateway the slot also picks
the list (`/embeddings/models` for the embedder; `/models/user` with a key and
the public `/models` without one for the two chat slots, the same pair
under `?output_modalities=speech` for `ModelSlot::Speech`, and for
`ModelSlot::Video` the account's list whole with a key and the public one under
`?input_modalities=video` without — `CatalogueShape::OpenRouterVideo`), the one
cloud that is
asked without a key; the speech slot is answered `NotConfigured` in every speech
mode but `openrouter` — `speech_mode` — since no other has a list to read, and
its one answer serves the model row and both voice rows; the video slot is
answered `NotConfigured` unless its provider is `openrouter` — `video_mode` —
Gemini's own list saying nothing of video;
docs/research/model-picker.md), `Quit`.

`AppEvent` (orchestrator → UI) includes: `ServerStatus`, `ChatList`,
`ChatRenamed`, `ChatSearchResults` (the reply to `SearchChats`: the chats with at
least one matching message, plus the query echoed back; `chat_ids: None` means
"not a searchable query — do not filter", deliberately an `Option` so the event
can never claim that *every* chat matched), `MessageSearchResults` (the reply to
`SearchMessages`: the matching messages **grouped by chat** — chats in the list's
order, messages in chat order — each with a snippet built in Rust and the matched
byte ranges to highlight, plus the echoed query and a `total` that may exceed the
hits carried, since they are capped at `HIT_CAP`; the screen shows "showing N of
M" rather than truncating silently), `ChatListError`, `CopyToClipboard`,
`ProfileList`, `Settings`,
`ChatActivated` (which carries `feed_view` — the chat's stored collapse state,
the counterpart of `draft` for the view — `landing: FeedLanding`, where the feed
stands once it is rebuilt: the tail for an ordinary opening, the first row, a
message to jump to, a message to show without moving the view, a place read
earlier, or a hold for rows that arrived by themselves (§4) — and `child: Option<ChildView>`,
set when the activated "chat" is a subagent transcript, §10), `CharacterNames` (the active chat profile's role names for the
feed's headers — sent on activation and after a profile edit, §10 of the spec),
`UserMessage`, `RestoreInput`, `GenerationStarted`, `Chunk`,
`Thoughts`, `TokenUsage`, `ToolCallStarted`/`ToolCall` (a call's card opens
running and is completed in place by `call_id` — spec §11.3), `AssistantContinue`/`AssistantRewrite`
(conversation control tools — §8), `Finished`,
`Impersonation{Started,Chunk,Finished}`, `RagProgress`, `FileProgress`
(the outcome of a `/file` command) and `Attachments` (the active chat's
attachment cards for the status-bar chip — §9.7 of the spec), `SelfModelView`,
`SelfModelChanged` (a lightweight "self-model changed" signal — an open `F3`
screen re-requests the snapshot; §9.7), `ModelCatalogue` (the answer to
`ListModels`, already narrowed to what that slot can use; an `Err` leaves the row
the text field it has always been, and an **empty** `Ok` is an answer too), `BackgroundTask{kind,active}` (a quiet
status-bar indicator for background reflection/consolidation/compression),
`SubagentProgress{generation_id, run, progress}` (where a subagent run stands —
name, round, tool — for the status-bar chip while the parent's turn is inside
`call_subagent`; keyed by the run, since several run at once, and `None`
clears that run's line; the screen shows the one line or the count and the
latest; spec §9.3.2), `BackgroundRuns{out}` (how many sub-agent runs are
out in the background — a quiet indicator with the count, `0` clears it),
`TtsActive`
(speech synthesis is running — a "♪ speaking" chip in the status bar; §11.9),
`Error`, `Notice` (a plain informational note in the feed — the
counterpart of `Error` for an outcome that is not a failure) and `Compacted`
(a rolling summary was made: the feed draws its boundary divider; `chat.messages`
is unchanged, so nothing else moves).

`TokenUsage { completion, context, context_exact, reasoning, cached }` — the live token
counter: the reply (`completion`, accumulated across agentic-loop rounds) and the
conversation/prompt (`context`). Dual source: a live approximation from the number
of streamed deltas, plus an exact count from the server's `usage` block (requested
via `stream_options.include_usage=true`; arrives as a final `ChatChunk::Usage`
chunk). Before `usage` arrives, the conversation count is shown as a client-side
estimate (`shared/tokens.rs`, a "UTF-8 bytes / 4" heuristic) marked `~`; the exact
`prompt_tokens` replaces it. The status bar shows the sum as a single number.
`reasoning` is the reasoning-token count for "thoughts" (included in `completion`),
known only from `usage` (`None` — leave the previous value alone); reasoning
providers supply it (OpenAI Responses `output_tokens_details.reasoning_tokens`,
OpenAI-compat/llama.cpp `completion_tokens_details.reasoning_tokens`; Anthropic
doesn't split it out → `0`). When `>0` the status bar shows a "(reasoning N)" note
next to the sum. `cached` is how much of `context` the provider read from its
prompt cache: it describes the same request, so it travels with an exact `context`
only, the screen replaces it whenever `context` changes, and a sub-agent's report
drops it with `context`. The bar shows it as a share, `(reasoning N · cache P%)`,
rounded down (docs/research/cached-tokens.md §4.4).

### Flow invariants

- **Command serialization.** The orchestrator is a single `tokio` task with a
  `select!` over its channels; commands are processed strictly sequentially. No
  memory races — owned values (clones/snapshots) are passed through the channels.
- **`generation_id`.** Every generation run gets a `Uuid`; every streaming event
  carries it. The UI drops events with a stale id — closing the classic race
  "Stop → immediately Send/Regenerate → the old stream's tail arrives late".
- **dirty redraw.** `runtime.rs` draws a frame only on change (an applied event,
  input/mouse/resize, a dictionary reload, a spellcheck recompute). Nothing is
  redrawn while idle — otherwise `ratatui` would reposition the cursor every tick
  and throw off its blink phase. The loop body still spins every tick and wakes
  debounced deferred actions (spellcheck recheck). A spinner (RAG/attachment
  indexing banner, impersonation preview) keeps a `shared::ui::Spinner` clock and
  asks for a frame only when its glyph changes (`ChatScreen::spinner_due`, once a
  `SPINNER_STEP` = 200 ms): Windows Terminal re-finds the URLs it underlines only
  after 100 ms of quiet output, and a frame per tick never gave it that (spec
  §4.4.1).
- **Atomic frame (DEC 2026).** Every `terminal.draw` is wrapped in
  `BeginSynchronizedUpdate`/`EndSynchronizedUpdate` (CSI `?2026h`/`?2026l`): the
  terminal applies the frame as a whole, so the hardware cursor is never visible
  in an intermediate state while the diff is being written. Without this, during
  streaming/animations it would "jump" between the input box and the last written
  cell (the token counter / RAG spinner) — ratatui repositions the cursor with
  separate writes after the diff. Terminals without 2026 support (conhost) ignore
  the mode — a graceful degradation; `?2026l` is duplicated in the panic hook and
  on exit. See spec §4.4.1.
- **Feed positions are derived, never stored.** A jump and in-feed search both
  need a scroll row, and a row is only knowable inside `MessageFeed::render`: the
  per-block cache it is measured against is filled by `build_lines` at the current
  width, so nothing outside can compute one (see docs/history/chat-search-stage2.md
  §1.1). Both therefore work as **pending requests consumed by the next render**,
  and both re-derive their row on every frame rather than keeping it — which is what
  lets them survive the rewrap a resize forces. The jump names a *message*
  (fork S6 refused to store an intra-block offset), and since stage 3 of
  docs/research/feed-landing.md lands on the match inside it, found by the frame
  that highlights it; in-feed search resolves the
  *matched line*, which is only affordable because it is re-derived rather than
  stored. Both accumulate the row **through the wrap**, so they stay correct if the
  second wrap ever stops being an identity.
- **The searched query is deliberately not in `CacheKey`.** It used to be, and a
  key mismatch clears every block — so changing it re-ran markdown + syntect over
  the whole chat. Since in-feed search types into a field, that would have been the
  price of each keystroke; the highlight is applied *after* the cache instead, to
  the lines handed to the renderer. Measured on the largest real chat: 17 ms (a warm
  frame) against 39 ms. The **marker** stays in the key, correctly — it changes the
  rail colour, which is baked into the block. See docs/history/in-feed-search.md §1.2.
- **Full redraw (wide glyphs).** A wide emoji occupies two cells — its own and a
  **tail** cell, which `ratatui` resets to default. When the glyph disappears, the
  tail stays a default space in both buffers, the diff considers it unchanged and
  skips it, and conhost doesn't clear the second half itself → a "dangling"
  artifact. Fixed by a full redraw: `prime_full_redraw` (`shared/ui.rs`) marks the
  buffer, and the loop rewrites every cell. Triggers are: a feed change/scroll
  involving risk-group glyphs (`ChatScreen::mark_feed_changed`,
  `feed::is_risky_glyph`) and **closing** the emoji/spellcheck popups.
  **Boundary with upstream:** `ratatui-core` 0.1.2 (ratatui#2585) sends the tail
  itself, but only when a wide glyph is replaced by narrower content AND it carried
  a style visible on an empty cell (background, `REVERSED`/`UNDERLINED`/`BLINK`/
  `CROSSED_OUT`) — unstyled glyphs remain our responsibility. We don't trigger a
  redraw on **selection move**: the glyph stays wide, and the sentinel can't write
  into its tail (the backend would print the second half without a `MoveTo` and
  shift the row — open ratatui#2651), so there's no benefit there — reprinting the
  glyph itself clears the background. Both boundaries are pinned by the canary
  `widgets::emoji_picker::upstream_repaints_styled_tail_on_close_but_not_on_selection_move`:
  if it fails, upstream moved the boundary and the workaround needs revisiting.
- **A feed jump can only be applied inside `render`.** Turning a feed index into a
  scroll row needs the per-block render cache measured at the current panel width,
  and neither the width nor the cache exists outside `MessageFeed::render` — the
  cache is filled by `build_lines`, keyed on width and palette. So "put the view on
  message N" cannot be a scroll setter called from `activate_chat`: it is
  necessarily a **deferred request consumed by the next render**
  (`pending`: a row of a block for a jump or a restored place, a reveal for a
  variant switch). The row is derived from the per-block lengths of the cache
  `build_lines` has just filled, which address the drawn rows exactly. The link back from a feed position to a `Message` is
  `FeedMessage::message_ids`, recorded inside `from_messages` **at the merge site**:
  that projection folds an agentic round's assistant messages many-to-one and drops
  `Tool`/`System` messages, so the mapping is unrecoverable after the fact (the live
  streaming path pushes `FeedMessage` literals and never goes through
  `from_messages`, so the in-flight bubble has no id by construction).
- **Every route into an activation says where the feed stands.**
  `AppEvent::ChatActivated::landing` is a `FeedLanding` (`entities::feed_landing`),
  and `Orchestrator::activate_at` is the one funnel that sends it; `activate` is
  that with the tail. A route that knows where the reader should be looking
  passes it: a search hit its message (`Jump`), a variant switch the variant's
  first message (`Reveal`), `/greeting` the first row, and the screen's own two —
  a followed reference (`Top`) and its way back (`Place`) — through
  `AppCommand::OpenChat`. A transcript that is not running turns `Tail` into
  `Top` inside the funnel. Before this an activation could ask for a message or
  got `scroll_to_bottom()`, and three routes that were never decisions ended at
  the last row (docs/research/feed-landing.md §2.1).
- **A place is read from the last drawn frame and applied once.**
  `MessageFeed::place` turns the view's first row into `FeedPlace { message, row }`
  — the first message id of the bubble holding it and the row inside its block —
  from `DrawnRows`, the frame the reader saw. `restore_place` puts it back as a
  pending row, clamped to the block, applied by one frame: fork S6 refused to
  *store* a row inside a block because a rewrap changes its height, and this
  does not store one across a rewrap — from that frame on a rewrap keeps the
  view as it keeps any other (below). A
  block with no message behind it (a note, a transcript's persona, the reply
  being written) is not a place; the next bubble that has one stands in.
  `ChatScreen::activate_chat` reads the place **before** it replaces the feed
  when the chat is the one already open, which is what lets a reveal put the
  view back where it was.
- **A text opened for reading is a feed item with an id of its own**
  (`FeedRole::File`, `FeedMessage::viewed`; docs/research/file-view-and-story-text.md
  §3.1). No message stands behind it, so `from_messages` cannot bring it back: a refresh
  takes the viewed items out with the message each stands under (`viewed_files`) and puts
  them back (`put_back`), and the item's own id is what `place`/`restore_place` find the
  reader's row by. `show_file` inserts above a streaming bubble and lands on the block's
  first row. An answer to a typed command goes through `push_answer`, which takes the
  feed to it: under a chapter open for reading a plain note is hundreds of rows below.
- **A rebuild is not an arrival.** `activate` was the only way to show the open
  chat's new rows, so a delivery — a background run's result, a follow-up, rows
  from the messenger, a silent reply taken out — got everything an opening gets:
  the last row, the search closed, the lists closed, the input box reloaded.
  `Orchestrator::refresh` is the same funnel with `FeedLanding::Hold`, and
  `ChatScreen::activate_chat` answers a hold for the chat already open by
  rebuilding the feed and returning: the view by the place read before the
  rebuild (a feed at its tail still follows it), a jump's mark found again by
  message id (`MessageFeed::marked`/`remark` — the rebuild drops the feed's
  notes, and the mark is an index), the token counter, the search, the selection
  and the lists as they were. The input box is loaded from `draft` only when
  the chat **changes**, for every landing. And a turn the app started on a
  notice says so (`AppEvent::GenerationStarted::woken`), so its bubble scrolls
  into view only for a feed that was following (`begin_woken_generation`).
- **A landing ends tail-following when it is asked for** (`MessageFeed::land`),
  not in the frame that applies it. Content that arrives on its own scrolls a
  following feed to its end, which drops a pending request — and the orchestrator
  sends a note right behind two activations (a variant switch, a search hit in a
  parked branch). The screen's own tests applied one event and drew; the pty run
  applied both and found the landing gone.
- **A rewrap keeps the view by the line on its first row.** `scroll` is a row
  number, and a `CacheKey` change (width, palette, `Ctrl+T`, `Ctrl+O`, a setting,
  a compaction boundary) gives every block other rows. `render` then puts the view
  back on what the frame last drawn had on its first row (`DrawnRows::top`, a
  `TopLine`): the logical line that row was a piece of, **named by what the line
  says** — a hash of its glyphs, whitespace apart (`feed_selection::ink`; a wrap
  breaks a line at whitespace and moves no glyph), and which of the block's lines
  that say the same it is. A blank row is named by the next line under it that
  says something and the rows between, the separator by its distance from the
  block's end. Two cheaper ways were built first and both failed the pty run of
  stage 3: a **share of the block's rows** is a row off at a step, and a window
  dragged by its edge is rewrapped at every width, so the error walks the view
  away; a **line's number** is defeated by a table above it, which is laid out in
  other rows at another width. The share is the fallback where a line cannot be
  told (`rewrapped_row`). The lines are made per block on first use
  (`CachedBlock::said`, a `OnceCell`), and a frame records its top line only for
  a feed that is not following its tail: reading every row of a long reply at
  each chunk of it cost 2.5 ms beside a 10 ms build on a 40K-character reply, and
  a feed at its tail needs none of it. A jump used to leave an index behind
  (`anchor`) that did this for the hit alone and was released by a manual scroll;
  the field is gone.
- **A search hit lands on its match** (`Pending::Hit`). `focus_message` with a
  query asks for the block, and the frame that highlights the query has the
  match rows (`matches`): the message's first row if the first match is on that
  screenful, the match a third of the view down otherwise.
- **The marker is a rendering input and where the view stands is not.** A jump
  sets `pending` (consumed by the next render) and `marker`,
  the accent rail saying where you landed, which **survives scrolling** and is
  dropped only on a chat change or another jump. Only `marker` is in the feed's
  `CacheKey`, because its color is baked into the cached block. Keying the cache
  on anything a manual scroll clears was
  measured and rejected: it cost a
  full markdown+syntect rebuild on the first scroll after a jump (38 ms against
  17 ms on the largest real chat, scaling linearly with chat size) — and since
  `scroll_to_bottom` would have been what cleared it, **every send** would have
  re-rendered the whole chat. See
  [docs/history/chat-search-stage2.md](history/chat-search-stage2.md) §1.
- **Input batching.** A large clipboard paste on Windows arrives as ordinary
  character-by-character `KeyEvent`s (crossterm's bracketed paste only works on
  unix); `process_input_batch` coalesces a run of text keys (≥2) into
  `Chunk::Paste`, fixing both the slowdown and a spurious send on `Enter` inside a
  paste. `read_batch_from` (`app/runtime/mod.rs`, over an `EventSource` a test
  scripts on a clock of its own) gathers the batch: a drain holding two **key
  presses** or more is taken for a paste and its tail chased until no key has come
  for `PASTE_GAP` = 20 ms. Only keys count, in the drain and in the chase — a
  stream of mouse reports once kept a chase going until the pointer rested
  (docs/research/mouse-always-captured.md §3). `collect_press` drops key releases
  and `MouseEventKind::Moved`; a tick whose batch ends up empty draws no frame.

---

## 5. Generation lifecycle and the client-side agentic loop

The per-active-chat state machine lives in `GenState`
([`app/gen_state.rs`](../src/app/gen_state.rs)): a pure type with
correct-by-construction transitions (`begin`/`request_cancel`/`finish`); the
orchestrator only calls them and runs the side effects around them.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Generating: SendMessage / RegenerateLast / Impersonate<br/>(gate: server Ready)
    Generating --> Cancelling: Cancel
    Generating --> Idle: Finished (Stop/Length/Error)
    Cancelling --> Idle: task finished (partial reply preserved)
    Idle --> Idle: list/settings/RAG commands (don't depend on generation)
```

Generation itself runs in a **separate `tokio` task**, which streams
`AppEvent`s to the UI directly and returns the result (new domain messages +
tool effects) to the orchestrator through an internal `done_tx` channel (type
`GenResult`). The orchestrator — the sole owner of `Chat` — appends the
messages and applies the effects itself.

`GenState` is the **terminal's** turn. A turn that came from a messenger runs
in a **seat** beside it (`app/orchestrator/bridge.rs`, ADR 0013, spec §11.13):
started by `start_seat_generation` (`Surface::Bridge`), it leaves `GenState`,
the in-flight mirror and the confirmation channel alone, keeps a mirror of its
own (`Seat.turn`), sends its stream steps to the orchestrator only — which
forwards them while its chat is open — and lands through the same
`handle_done`, found by its generation id instead of the `GenState` gate. A
chat never has two turns: `turn_running_in(chat)` covers both kinds, and what
a messenger sends meanwhile waits for one turn after the running one lands.

**Client-side agentic loop** (spec §6.3): the server doesn't execute our tools,
so the orchestrator drives the loop between HTTP rounds.

```mermaid
sequenceDiagram
    participant UI
    participant ORCH as Orchestrator (gen task)
    participant LLM as llama-server
    participant REG as ToolRegistry

    UI->>ORCH: SendMessage(text)
    Note over ORCH: check State::Idle + server Ready
    ORCH->>UI: GenerationStarted{id}
    loop round < max_tool_rounds
        ORCH->>LLM: chat_stream(req, cancel)
        LLM-->>ORCH: Text / Thoughts / ToolCall / Usage deltas
        ORCH->>UI: Chunk / Thoughts / TokenUsage (by generation_id)
        alt finish = Stop / Length / Cancelled
            ORCH->>UI: Finished{reason}
            Note over ORCH: finalize the reply, exit
        else finish = ToolCalls
            ORCH->>REG: invoke(name, args, &ToolContext)
            REG-->>ORCH: ToolOutcome{result, effects}
            ORCH->>UI: ToolCall{name,args,result}
            Note over ORCH: applied: tool message goes into history,<br/>effects are applied by the orchestrator
        end
    end
    ORCH-->>UI: (via done_tx) new Message + ChatEffect
```

Details:

- `max_tool_rounds` (default **8**) — protects against looping forever.
- **The loop is `TurnLoop<'a>` over a `TurnShared`** (`generation.rs`): what one
  turn shares — backend, registry, the UI sender, the confirmation receiver and
  the "approved for this turn" set, the generation id, the image and round
  limits, and the **session budget** (`shared::session_budget::SessionBudget`:
  the permits of the active engine section's `sessions`, spec §11.6, over the
  KV pool `pool.rs` computed for the turn; `TurnLoop::stream` prices its
  request — the estimate scaled by the budget's latest exact-to-estimate
  ratio, floored by the loop's `last_usage`, plus the reply cap — and holds a
  permit and that reservation for one request stream and for nothing else — a
  round's tools, a popup, a child's fetch run permit-free — so at the default
  of one the turn's loops take turns exactly as before, under a shared pool a
  stream that would not fit waits for room, and a loop cancelled while waiting
  lands what it has; every round's exact `usage` is recorded back as the
  ratio; docs/research/parallel-subagents.md §4.2, admission-by-budget.md §4 —
  and beside that interactive lane the budget's **silent lane**
  (`acquire_silent`: one permit, the same pool sum, a label) is what the
  app's own requests stream on: `tool_loop::run_rounds`, `spawn_title`,
  `spawn_compact`, `spawn_impersonation` on the shared engine, and a summary
  inside a silent loop through `ToolContext.silent_lane`; the pool is known
  at one session too, since a managed server without `-np` runs four
  unified slots — docs/research/silent-tasks-budget.md §4; and an
  interactive stream that does not fit beside a silent one **displaces**
  it: the holder streams on the reservation's child token, reads
  `displaced()` and makes the same request again, at most
  `SILENT_YIELDS_MAX` times, the displacing waiter admitted ahead of the
  retry; impersonation and the in-loop summary hold —
  docs/research/silent-preemption.md §4) — is one struct owned by the generation task; the loop itself holds
  only its own request, context, cancellation token, allowed set, accumulators
  and a `depth`. A nested loop (a subagent run,
  [docs/research/subagent-chats.md](research/subagent-chats.md) §3.2) is the
  same type borrowing the same shared part from its parent for the duration of
  the call. Likewise `build_request` is a wrapper over `build_request_in`, which
  takes the persona, the messages and a `RequestEnv` (attachments, project,
  compaction view) separately — a subagent's request is its own persona over
  its parent's environment. `PromptContext.time_rows` carries the clock when the
  profile switched time rows on (`Profile.companion.time_rows`, spec §6.2): the rows
  are computed over the whole history (`features::time_row::rows`) and
  `api_messages` puts each in front of its user message's words — after a merged
  notification — so nothing about them is stored and the prefix holds. A
  subagent's request passes `None`. `request::fold_opening` then takes a leading
  assistant turn of plain text that another turn follows — a profile's greeting —
  out of the list and into the system prompt right after the persona, ahead of
  every block, so the conversation opens with the person on every provider
  (Gemma 3's template refuses the model's turn first; spec §6.2,
  [docs/research/greeting-and-impersonation-shapes.md](research/greeting-and-impersonation-shapes.md)). `PromptContext.earlier_chats` carries the
  rendered earlier conversations (`Profile.companion.earlier_chats`, spec §6.6),
  appended after the project block; the notes block needs the embedder, so the
  generation task appends it (`generation::inject_prompt_notes`, from
  `GenSpawn.prompt_notes`) just before the self-model — both decided by
  `companion_memory::memory_cut`, so neither moves from turn to turn. A subagent's
  request carries neither. The turn's `TurnInfo.user_times`
  (`request::user_message_times`) says which user message the turn answers and the
  one before it — what `get_last_user_message_time` reports; a background task gets
  `UserMessageTimes::latest`. The subagent run itself is §8's `call_subagent`
  note and [ADR 0010](decisions/0010-subagent-nested-turn.md). A child loop
  carries a `persona` and reports `AppEvent::SubagentProgress` **around** its
  muted `RoundSink` (`report_progress`, at each round's start and each tool's
  entry; the parent sends the clearing `None` after the run) — the one event
  of a child's meant for the parent's screen. At landing, `handle_done`
  collects the runs that arrived with the turn and `maybe_auto_title_run`
  starts the title task for each (both `auto_title` points; `renamed_manually`
  wins), through the same `view()`-resolved task a transcript's `Ctrl+R` uses.
- **The parallel group** ([docs/research/parallel-subagents.md](research/parallel-subagents.md)
  §4.1–§4.3, [ADR 0010](decisions/0010-subagent-nested-turn.md) amended).
  `tool_round` hands its calls to `execute_round`, which runs three phases
  (`resolve_round`, `run_group`, then the records): the ordinary calls
  resolve in the model's order (`resolve_call`); the round's `call_subagent` calls — those
  the profile offers, at depth 0, in a round not being discarded
  (`is_group_call`) — are announced, turned into a `ChildSpec` each
  (`child_spec`: the parsed call, the tools minus the withheld, the request
  over the parent's environment, a context and a child token of its own)
  and run as futures **inside the generation task**,
  `futures_util::stream::iter(..).buffer_unordered(tools.subagent_parallel)`
  over `run_child(&TurnShared, loc, spec)` — a free function that owns
  nothing of the parent; each result closes its card as it lands; then
  `record_call` writes the tool messages and records in the model's order.
  `TurnShared` is `&'a TurnShared` for every loop; its mutable parts are a
  `tokio::sync::Mutex<ConfirmState>` (the reply receiver and the
  "approved for this turn" set, locked for the whole ask-and-wait — one
  popup at a time) and the `TurnCounters` atomics. At the default of 1 the
  group runs one child at a time in the model's order, the tool's original
  behaviour. `run_dialogue` is not a member (ADR 0011's one-request
  contract); a nested loop still refuses the name.
- **A background dialogue** ([docs/research/background-dialogues.md](research/background-dialogues.md)
  §4, ADR 0011 amended). `start_dialogue` is the scene's twin of
  `start_subagent`, so `BackgroundStart` carries a two-variant `RunSpec`:
  `Subagent(ChildSpec)` or `Dialogue(DialogueSpec)` — the parsed scene plus
  the director's inputs **snapshotted at the call** (the parent's persona and
  the folded `conversation_brief`), its sampling, its own token and the run's
  id, minted at the call so the *started* line can name the transcript.
  `placeholder()` branches on the variant; `spawn_background_run` branches
  once at the end, building a `DialogueCtx` from the snapshot and calling the
  same `DialogueCtx::run_parsed` the turn's own `run_dialogue` enters, so the
  two paths cannot drift. Everything after the start is the sub-agent path
  unchanged — the seat, the mirror, the landing by id, the stop, the unread
  mark — because all of it is keyed by run id; only `finish_landing` reads
  `run.kind` to pick the notification's wording. Every dialogue stream
  (`dialogue_stream`) now takes a permit and a pool reservation from the same
  `SessionBudget`, which is what carries ADR 0011's one-request contract once
  a scene outlives its turn. A turn the app starts on a notification is marked
  `woken`, and a first round that comes back empty is re-asked once with
  thinking muted (`TurnLoop::run`) — the recovery a participant's line has.
- **The background runs** ([docs/research/background-subagents.md](research/background-subagents.md)
  §4, ADR 0010's second amendment). A `start_subagent` call resolves at
  its position in phase one (`is_background_call` → `start_background`):
  the `ChildSpec` a group child would get, over a **fresh** token, is
  handed to the orchestrator as `TurnProgress::BackgroundStart` together
  with the cloneable half of `TurnShared` (`SharedParts`), and the call's
  result is the *started* line plus a **placeholder** `SubagentRun`
  (`background: true`, no outcome) that lands on the record with the
  turn. The orchestrator (`background_runs.rs`) takes the app-wide
  session budget (`session_budget()`, memoized per engine mode, count and
  pool — the one `Arc` every turn and run streams under), a generation id
  of the run's own, and `spawn_background_run` builds a `TurnShared` from
  the parts — no confirmation round trip (`confirm_dangerous: false`),
  fresh counters — and runs the very same `run_child` in a task of its
  own; its progress is forwarded on a channel of its own
  (`BackgroundMessage`, keyed by that generation id) and its end follows
  after the channel closes, so the landing never overtakes the last filed
  round. The cap is `BackgroundSlots` (owned by the orchestrator, taken by
  the loop, released by the run). At the end `land_background_run`
  re-finds the record by id (`Chat::child_mut_including_deleted`) and
  fills it in — deferred to `handle_done` (`land_pending_runs`) when a
  turn is still running in that chat — then appends the notification row
  (`Message::notification`) and wakes the assistant (`maybe_wake`:
  active, idle, the setting on) — or, when the chat is not the open one,
  sets `Chat.unread` (additive) so the list says a result is waiting;
  `activate_at` clears it, which makes opening the chat the read. `request::api_messages` sends the row as
  user text merged into the next user message. `Esc` never reaches a
  run's token; `handle_stop_subagent_run`, `cancel_orphaned_background_runs`
  (delete/regenerate), `cancel_background_runs_of` (a deleted chat) and
  `stop_all_background_runs` (`Quit`, landing every run *cancelled* from
  its mirror) do.
- **The concurrent segment** ([docs/research/concurrent-tools.md](research/concurrent-tools.md)
  §4.2–§4.4, [ADR 0012](decisions/0012-concurrent-tool-calls.md)). Phase one
  walks the round by segments: `resolve_round` takes the next segment from
  `segment_end` — the maximal run of consecutive calls `is_concurrent_call`
  admits (not a rewrite, not a control call, offered by the profile, and
  marked by its author: `ToolRegistry::is_concurrent`) — and a segment of
  one goes through `resolve_call` exactly as before. A longer one goes
  through `run_segment(&self, calls)`: every card opens first
  (`announce_call`), the members run as futures inside the generation task,
  `futures_util::stream::iter(..).buffer_unordered(TurnShared.concurrent_calls)`
  over `invoke_member` (the same `select!` with the turn's token as the
  sequential path, the same outcome mapping, the card closed as the result
  lands), and the results come back sorted into the model's order — the
  effects go to `self.effects` and the results into their `results[i]` slots
  in that order, so `record_call` and everything after it are untouched.
  `TurnShared.concurrent_calls` is read at the turn's start from the active
  engine section (`EngineSettings::active_concurrent_calls`, floor 1); at 1
  `segment_end` never forms a segment, so a local engine's default takes the
  sequential path bit for bit. Anything not admitted — a writer, a disabled
  or unknown name, a control call, a `call_subagent` — ends the segment and
  resolves at its own position, which is what keeps the round's result equal
  to a sequential round's: no read is moved across a write. `CallDone` (a
  result and its effects) is the shape a segment member and a group child
  both hand back; the sub-agent group still runs after the whole ordinary
  phase.
- **The turn's progress channel** ([docs/history/subagent-live.md](history/subagent-live.md)
  §3.1–§3.2). `done_tx` carries `GenMessage::{Progress{id, TurnProgress},
  Done(GenResult)}`: `file_round` sends `RoundFiled`/`ChildRoundFiled` by
  depth, `run_subagent` sends `ChildStarted(SubagentRun)` before the child
  runs (the run's id is minted there and kept by the landed record) and
  `ChildEnded` after. One channel, so progress precedes the result. The
  orchestrator keeps `inflight: Option<InflightTurn>` — the parent's filed
  rounds and its round in progress (`partial`), the running runs
  (`children: Vec<InflightChild>`, keyed by run id: several run at once
  since the parallel group, spec §9.3.2; a run out in the **background**
  has the same `InflightChild` in a seat of `background_runs` that outlives
  the turn, and `child_any`/`child_mut_any`, `view()`, `forward_child`,
  `emit_chat_list` and `activate_at` consult both tables) — created by
  `start_generation`, fed by `handle_progress` (a step from another
  generation is dropped; **every `Child*` step names its run**), read and
  dropped by `handle_done` (a title given to any running transcript is
  copied onto the landed run first). Never a source of
  truth: `GenResult` is. **The child's stream is progress too** (history plan
  §8): its `RoundSink` carries the run's id instead of muting, turning
  `Chunk`/`Thoughts`/`ToolCallStarted`/`ToolCall`/`AssistantContinue`/
  `AssistantRewrite` into `TurnProgress::Child*` and the token counter into
  `ChildTokens` (the run's own count; the bar gets the **turn's** total from
  `TurnShared.counters`, atomics every loop adds to); each `InflightChild`
  keeps its `stream` (the run's own stream id) and `partial` (the
  round in progress, reset by `ChildRoundFiled`/`ChildRewrite`), and
  `forward_child(run, …)` re-emits a step to the screen under that child's
  stream while its transcript is the open conversation; `ChildEnded` emits
  its `Finished`. **The parent's round in progress is mirrored the same way**
  (§8, last bullet): the live loop's sink sends the screen its events as
  ever and the orchestrator `TurnProgress::OwnStep(StreamStep)` — one
  `StreamStep` shape for both loops, applied by `apply_step` to `partial`
  or `child_partial` (text, thoughts, the round's tool calls with their
  results), reset by a filed round or a rewrite.
- **Server readiness gate.** Sending/regenerating/impersonating only start in
  `ServerStatus::Ready`. The probe hits `/health` (outside `/v1`): `200` —
  ready, `503 Loading model` — still loading (not ready), `404` — a server
  without `/health`, treated as alive. This keeps the first request from going
  to a still-loading managed server and failing with `503`. When not ready, the
  text is put back into the input box
  (`RestoreInput`).
- **Turns of one role in a row go as one.** Gemini's `build_contents` and
  Anthropic's `build_messages` merge any adjacent same-role messages; the
  OpenAI-compatible `build_chat_request` merges two `user` turns, or two
  `assistant` turns neither of which carries calls (`push_merged`: texts joined
  with a blank line, a turn's parts kept in order). Gemma 3's template refuses two
  in a row, and a reply that failed before its first word leaves the person's
  message last, so the next stands right after it (spec §6.2). The Responses wire
  sends them as given: OpenAI's own server has no template.
- **"Thoughts" (CoT).** llama.cpp: `delta.reasoning_content` (`llama-server
  --reasoning-format`) → `ChatChunk::Thoughts`; the fallback path is a streaming
  parser for `<think>…</think>` (`shared/api/thoughts.rs`), which stitches the
  tags across chunk boundaries. **Anthropic (Claude):** `wire::build_request`
  sends `thinking:{type:"adaptive", display:"summarized"}` when
  `sampling.thinking==Some(true)` (+ `output_config.effort` from
  `reasoning_effort`); the sampling's `reasoning_budget` is never sent. A model
  with no adaptive mode — the 4.5 generation — refuses that shape, and
  `AnthropicClient::open` asks once more as `{type:"enabled", budget_tokens}`
  (`AntRequest::think_within_a_budget`: the effort as the budget, half of
  `max_tokens` at most), kept in `budget_thinking` once accepted (spec §8.1).
  `thinking_delta`→`Thoughts`,
  `signature_delta`→`ChatChunk::ThoughtsSignature`. **OpenAI Responses:**
  `reasoning.summary` (we send `"detailed"` — more reliable than `"auto"`) →
  `response.reasoning_summary_text.delta` (and `response.reasoning_text.delta`) →
  `Thoughts`; depth is set via `reasoning.effort` (`ReasoningEffort`: `none`, then
  `minimal`…`max`; which of them a model has is its own — §6, "A refused effort"). **Summaries are only delivered to verified OpenAI
  organizations** — otherwise the "thoughts" stream is empty (raw CoT is never
  delivered). `supported_sampling_fields(OpenAi)` =
  `max_tokens`+`thinking`+`reasoning_effort`+`verbosity`.
  **Gemini (native `generateContent`):** `generationConfig.thinkingConfig.
  includeThoughts:true` → parts `{text, thought:true}` → `Thoughts`; depth is
  `thinkingLevel` (3.x and later: `minimal/low/medium/high`) or `thinkingBudget`
  (2.5, tokens), generation inferred from the model name — `wire::takes_thinking_level`,
  true for every name but `gemini-2.x`/`1.x` (Gemini 4, the aliases, Gemma 4);
  `reasoning_budget==0` mutes it (2.5 Flash — `0`, 2.5 Pro — minimum `128`, later —
  `minimal`). A refused level is answered by `wire::instead_of_refused`: the level
  above where the refusal names one, no level where it names none (spec §8.1).
  `usageMetadata.thoughtsTokenCount` → `reasoning_tokens`.
  `supported_sampling_fields(Gemini)` = `temperature`/`top_p`/`top_k`/`max_tokens`/
  `seed`/`frequency_penalty`/`presence_penalty`+`thinking`/`reasoning_effort`.
  Blocks (`promptFeedback.blockReason`, a `finishReason` like `SAFETY`/
  `RECITATION`) surface as a note in the feed, instead of a silently empty `Stop`;
  `MALFORMED_RESPONSE` (a reply Gemini discarded, no text after the thoughts) is
  yielded as `ChatChunk::failure`, so the feed's cut-short note tells it and the
  empty-round re-ask does not fire (spec §6.4).
- **Reasoning re-send on tool use** (a shared mechanism for Anthropic and OpenAI
  Responses). Both providers require the reasoning to be sent back along with the
  tool call in the same turn (otherwise `400`/quality drop):
  `ChatChunk::ThoughtsSignature(ThinkingRef{id, signature})` — only OpenAI carries
  an `id` (the `rs_…` reasoning element); Anthropic's is `None`. The agentic loop
  accumulates the round's references (`ThinkingAccumulator`: one entry per
  id-bearing reasoning element — a Responses reply may carry **several** — and
  Anthropic's id-less signature deltas fused into its one block) and attaches
  `ApiMessage.thinking` (`with_thinking_blocks`, `Vec<ThinkingBlock{text,signature,id}>`)
  to the turn with the calls. Anthropic: `build_messages` puts `AntBlock::Thinking`
  **first** in the assistant turn; OpenAI Responses: `build_input` puts every
  reasoning element (`id`+`encrypted_content`), in order, **before** the
  `function_call`s — fusing them under one id is rejected
  (`400 invalid_encrypted_content`). It only lives in the
  turn's memory (between turns both providers auto-drop old thinking → not
  persisted). `supported_sampling_fields(Claude)` = `max_tokens`+`thinking`+
  `reasoning_effort`.
- **Gemini thought signatures are per-tool-call and persisted** (unlike the
  mechanism above). For Gemini, `thoughtSignature` is bound to a **specific**
  `functionCall`, not one per turn, and for Gemini 3 it's **required** on
  historical calls (otherwise `400`). So `ThinkingRef`/`ThinkingBlock` aren't used
  — instead a `thought_signature` field lives on the call itself:
  `ToolCallDelta`→`ApiToolCall` (the client fills it from the part, the
  accumulator collects it by index) and it's **persisted** in `ToolCallRecord`
  (`#[serde(default,skip_serializing_if)]`, no migration). Within one generation
  the signature travels through `out.calls`; between generations, through
  persistence (`record_to_api`); `wire::build_contents` resends it alongside
  `functionCall`. Confirmed against live Gemini 3.1 Pro (round trip without
  `400`). A reply **without** calls is signed too, on its last part — in a stream
  an empty text part: the client yields it as `ChatChunk::TextSignature`,
  `RoundOutput::text_signature` keeps the round's last, and it is persisted on the
  domain `Message::thought_signature` (additive) and resent on the reply's text
  part (`ApiMessage::thought_signature`, set by `message_to_api` and on the tool
  round's in-turn message). Not enforced by the API, recommended for the
  reasoning's quality; a signature from another Gemini model is accepted, a forged
  one is a `400` (measured 2026-11-20). The background tool loop (`tool_loop.rs`)
  and the other consumers ignore the chunk.
- **Engine failures reach the feed** (spec §6.8). `stream_round` handles both paths
  — the pre-stream `Err` and the in-stream `ChatChunk::Error` — through one
  `engine_error_key`/`engine_error_note` pair, so they cannot describe the same
  condition differently. Five answers: the two overflow messages of §6.7,
  `ui.err.generation_interrupted` when text or "thoughts" had already been
  streamed (the reply is a fragment — say so and name `Ctrl+R`; its
  `_continuable` variant names `/continue` when the mode can resume it), and
  `ui.err.generation_failed` otherwise. The partial reply is still finalized and
  persisted, as before; what is new is that the feed says why it stopped.
- **EOS.** Stopping is strictly by the model's special-token id (server-side); the
  application **doesn't send** a text-based EOS `stop` string (anti-self-abort).
- **Regeneration** truncates history through the last user message inclusive
  and restarts `start_generation`; **deleting the last exchange** removes the
  last user+assistant pair and returns the user's text to the input box.
- **Continuation** (spec §6.4, `/continue`): `handle_continue` reads the tail —
  a text-bearing assistant message whose `MessageMetadata.finish` is an
  interruption (or absent, for pre-field data) goes back out as the request's
  trailing assistant message with `ChatRequest.continue_final` set, a
  tool-result tail resumes the loop with no prefill, and everything else is a
  localized refusal. The gate is `ServerMode::supports_continuation(model,
  catalogued)` —
  managed/external unconditionally, Anthropic by an
  allowlist-by-version over the model id (≤4.5 continues, 4.6+ rejects,
  unparseable refuses), OpenAI/Grok/Gemini never (Gemini refuses a trailing
  `model` turn since 2026-12-20), DeepSeek in its own mode by the
  beta prefix completion and only over a history with no tool call
  (`ServerMode::continues_without_tools_only`, read by `handle_continue`
  through `Orchestrator::history_carries_tools` and by a finished turn through
  `TurnLoop::prefill_resumes`); a **gateway** is answered by the
  slug's vendor against that same table (`gateway_model_continues`: Anthropic
  ≤4.5 continues, everything else refuses) — `external` once its
  catalogue has answered for the model, `openrouter` always, since that mode is
  the gateway by name. The orchestrator asks it through
  `EngineSettings::supports_continuation`, which answers `false` for `external`
  at DeepSeek's host (`is_deepseek_host`): that API answers a prefill on `/v1`
  with a restart, or with a `400` when tools and thinking are on
  (docs/history/deepseek-mode.md §1). The Anthropic wire additionally
  drops the thinking block and right-trims the trailing prefill on a
  continuation request. `finalize_message` records the end state
  (`MessageFinish`) that makes the eligibility readable; the turn carries a
  `ContinuationSeed` whose text drives `EchoFilter` in `stream_round`
  (llama.cpp echoes the prefill — withheld by byte-prefix match, flushed
  intact the moment the stream diverges), and `handle_done` folds the turn's
  first assistant message into the seed in place (`merge_continuation`: same
  id, text appended with no separator, the model name kept unless the
  continuation outgrew the partial). `GenerationStarted { continuation }` and
  `Finished { continuable }` tell the screen which bubble to open and which
  interruption note to word; the in-flight mirror carries the same flag so a
  mid-turn rebuild folds the filed round into the seed's view
  (`activate_at`) and appends the live partial into the resumed bubble
  (`LiveTurn::continues`).

---

## 6. Engine layer (`shared/api`)

The transport is hidden behind two traits — this gives engine swappability,
multi-provider support, and mocking in tests. Three modules are shared by
every client: **`error`** (`EngineError` — status, `Retry-After` and the
provider's body kept as fields; `check_status`; the transient/permanent
classification), **`http`** (one `reqwest::Client` with a 10 s **connect**
timeout, and `send_cancellable`, which puts the initial POST inside the
cancellation token's reach) and **`retry`** (`RetryBackend`, below) — see
spec §6.8. **`embed_policy`** is the embedder's counterpart of `retry`: the two
`Embedder` decorators the supervisor stacks over a client (`BatchedEmbedder`,
`RetryEmbedder`, below). The rest is laid out by family
([ADR 0004](decisions/0004-engine-contract-multi-provider.md)): **`contract`**
(provider-agnostic traits and types), **`openai`** (two protocols in the
family: `client`+`wire` — Chat Completions for local/external `llama-server`/
a proxy, **for the xAI Grok cloud, for DeepSeek's API and for the OpenRouter
gateway**; `responses`
— the Responses API for the OpenAI cloud), **`gemini`** (native `generateContent` for the Google Gemini
cloud), **`anthropic`** (Claude, Messages API), **`managed`** (launching a child
`llama-server`).

```mermaid
classDiagram
    class EngineBackend {
        <<trait>>
        +chat_stream(req, cancel) ChatStream
    }
    class Embedder {
        <<trait>>
        +embed(texts, role) Vec~Vec~f32~~
    }
    class PrefixedEmbedder {
        shared/embed_prefix.rs
        marks input per EmbedConvention
    }
    class OpenAiClient {
        openai/: Chat Completions, reqwest + SSE
        +probe() /health
        +check_key() /key (gateway)
        local/external/proxy, xAI, OpenRouter
        Bearer, embed
    }
    class ResponsesClient {
        openai/responses/: /v1/responses
        Bearer, event-based SSE, reasoning/verbosity
    }
    class GeminiClient {
        gemini/: generateContent, SSE
        x-goog-api-key, thinking, thoughtSignature
    }
    class AnthropicClient {
        anthropic/: /v1/messages
        x-api-key, event-based SSE
    }
    class UnavailableEmbedder {
        RAG not configured → error
    }
    class BatchedEmbedder {
        embed_policy.rs
        at most MAX_INPUTS texts per request
    }
    class RetryEmbedder {
        embed_policy.rs
        a cloud's transient failure, asked again
    }
    class MockBackend {
        #[cfg(test)]
    }
    EngineBackend <|.. OpenAiClient
    EngineBackend <|.. ResponsesClient
    EngineBackend <|.. GeminiClient
    EngineBackend <|.. AnthropicClient
    EngineBackend <|.. MockBackend
    Embedder <|.. OpenAiClient
    Embedder <|.. UnavailableEmbedder
    Embedder <|.. PrefixedEmbedder
    Embedder <|.. BatchedEmbedder
    Embedder <|.. RetryEmbedder
```

The provider is picked in settings via a single mode selector (`managed`/
`external`/`openai`/`gemini`/`claude`/`grok`/`deepseek`/`openrouter` — `ServerMode::ALL`,
the one list the settings popup and `←/→` both read; six of the eight are a
`CloudProvider`); the API key is either **entered in
settings** (stored encrypted with the machine key, `shared/secrets.rs` — see
§12) or given as an **env-variable name** (fallback); the secret never lands on
disk in plaintext. The `model` field is required for the cloud — the backend
itself fills it in (the domain `ChatRequest` doesn't carry a model). Mapping
between mode and backend/protocol:

| Mode | Backend | Protocol | Sampling (`supported_sampling_fields`) |
|---|---|---|---|
| managed / external | `OpenAiClient` | Chat Completions | the full set (llama.cpp extensions) |
| **gemini** | **`GeminiClient`** | **native `generateContent`** | `temperature`/`top_p`/`top_k`/penalties/`seed`/`max_tokens`+`thinking`/`reasoning_effort` |
| **openai** | **`ResponsesClient`** | **Responses (`/v1/responses`)** | `max_tokens`+`thinking`+`reasoning_effort`+`verbosity` |
| claude | `AnthropicClient` | Messages (`/v1/messages`) | `max_tokens`+`thinking`+`reasoning_effort` |
| grok | `OpenAiClient` (`for_xai`) | Chat Completions | `temperature`/`top_p`/`max_tokens`/`seed`+`thinking`/`reasoning_effort` |
| deepseek | `OpenAiClient` (`for_deepseek`) | Chat Completions | `temperature`/`top_p`/`max_tokens`/`seed`/penalties+`thinking`/`reasoning_effort` |
| **openrouter** | **`OpenAiClient` (`for_openrouter`)** | **Chat Completions, the gateway's dialect** | `temperature`/`top_k`/`top_p`/`min_p`/`max_tokens`/`seed`/penalties/`repeat_penalty`+`thinking`/`reasoning_effort` — the ceiling, narrowed per model by the catalogue |

**Chat Completions sampling** (`OpenAiClient`): for llama.cpp and xAI there is
no dialect or filtering — all fields are sent as-is (llama.cpp ignores what it
doesn't know; the other clouds moved to their own protocols, `WireDialect` was
removed). The one dialect is the OpenRouter gateway's, below. One field is
respelled on evidence instead: a server that refuses the thinking switch as a
boolean (DeepSeek's API, a `422`, `wire::refuses_boolean_thinking`) is sent the
same request once more as `{"type": …}`
(`ChatCompletionRequest::with_typed_thinking`), and the client's
`thinking_typed` memo keeps that spelling once the second request is not refused
over `thinking` too (docs/research/deepseek-api.md §4). The **OpenAI** cloud
runs on Responses (`ResponsesClient`): the system message → top-level
`instructions`, history → an `input` array of elements,
`max_tokens`→`max_output_tokens`, `store:false`, a flat function-tool with
`strict:false`; reasoning summary/`effort`/`verbosity` (see "Thoughts (CoT)").
**A refused effort** is answered in one place, `shared/api/effort.rs`: the ladder
of depths, `listed` (what a refusal says the model takes — OpenAI's quoted list,
Anthropic's bare one), `nearest`, the per-client `EffortMemo`, and
`send_asking_again`, which a client reaches through `EffortWire` (its body type,
its one attempt `send`, and `answer` — what a refusal offers in the value's
place). It applies what the client has learned, sends, asks once more on an
answered refusal, and records the pair only once the second request is accepted.
`ResponsesClient` and `AnthropicClient` answer with the nearest listed value (each
wire's `refuses_effort`); `GeminiClient` with the level above the refused one
(`wire::refuses_thinking_level`, `level_above`); `OpenAiClient` answers one
refusal, of the parameter itself (`wire::refuses_effort_parameter`), with no
effort at all — spec §8.1. **xAI's efforts are the one set read ahead of a
refusal**: `wire::xai_effort` over `ModelEntry::listed_efforts`, from the entry
`for_xai` fetches by name, with the request's wish read by `wire::effort_wish`
(`none` for each of the three ways a request says "do not reason").
The **Gemini** cloud runs on native `generateContent` (`GeminiClient`): system →
top-level `systemInstruction`, `user`/`model` roles (a tool result →
`functionResponse` in user), a call → `functionCall` (an args object, no
`call_id`), `thinkingConfig`; the `thoughtSignature` thought signature is
per-tool-call, and a text reply's on its text (both persisted). `AnthropicClient` sends only `max_tokens` from
sampling + extended thinking (`thinking`/`reasoning_effort` → adaptive, or a
budget on the 4.5 generation; Claude 4.x rejects temperature/top_p/top_k, and
from Opus 4.7 on `budget_tokens` too). The **Grok** cloud
(xAI) is the exception that needs no client of its own: its Chat Completions
endpoint already streams reasoning in `delta.reasoning_content` — the field
`OpenAiClient` parses for llama.cpp — and takes a tool result back with no
thinking signature at all, so `cloud_chat_setup` hands it a plain `OpenAiClient`
(key + model + `for_xai`: the model's entry comes from `GET /models/{name}` —
an alias resolved, the window and `capabilities.reasoning_effort` in one answer —
and an effort goes out as that list has it: the `"none"` the auxiliary turns ask
for where it is listed and the lowest depth where it is not, `"max"` as
`"xhigh"`; a model that lists nothing refuses the parameter and is asked again
without it). `supported_sampling_fields(Grok)`
= `temperature`/`top_p`/`max_tokens`/`seed` + reasoning: the penalties are a hard
`400` there and `top_k`/`min_p` are dropped silently. See
docs/research/grok-xai-provider.md.

**DeepSeek's API** (`deepseek`) is the same shape: a plain `OpenAiClient` with
key + model + `for_deepseek` (docs/history/deepseek-mode.md §4.1). What the
builder sets: the thinking switch is `{"type": …}` from the first request (the
`thinking_typed` memo `external` learns from a `422`, set at construction); a
turn that asks for reasoning to be off is sent `thinking: disabled` and no
effort; every other effort goes as it came, since DeepSeek maps the scale onto
its three listed depths itself; the window (`context_window`) and the image
input (a top-level `input_modalities`) are read from the entry in
`GET /models` by `ModelEntry::deepseek_window`/`takes_images_top_level`, on
this client alone — so `external` at the same URL reads what it read, and does
not become catalogued (deepseek-api.md, fork F3); `/props`, Ollama's and LM
Studio's routes are never asked; and a continuation is the beta prefix completion
— `ChatCompletionRequest::with_prefix_completion` marks the trailing assistant
message `prefix: true` and drops the tool schemas and the reasoning asks, and
`OpenAiClient::send` posts a body that `continues_by_prefix` to
`deepseek_beta_base` (`/beta` in place of `/v1`). A tool's images are re-homed into
a user message, as on every endpoint of this client, and `deepseek-flash` reads
them there. The picker reads the same list
(`CatalogueShape::DeepSeek`: role `Chat`, the display name, the window).

The **OpenRouter gateway** (`openrouter`) is the second cloud on
`OpenAiClient`, and the first that the client is **told** about rather than
left to infer: `cloud_chat_setup` and `cloud_embed_setup` build it with
`for_openrouter(attribution)`, which sets `OpenAiClient.gateway`. `external`
recognises a gateway only once `GET /models` has answered for the configured
model, and four behaviours hang on that one lookup; with the field set they are
the mode's own (docs/research/openrouter-mode.md §2.3, §4.1):

- **the dialect** — `send_chat` passes the body through
  `ChatCompletionRequest::for_gateway`: `repeat_penalty` moves to
  `repetition_penalty`, every llama.cpp-only field is cleared (`dynatemp_*`,
  `typical_p`, `top_n_sigma`, `adaptive_*`, `mirostat*`, `dry_*`, `xtc_*`,
  `samplers`, `repeat_last_n`, `thinking`, `reasoning_budget`,
  `chat_template_kwargs`, `continue_final_message`/`add_generation_prompt`),
  `top_k` and `min_p` stay;
- **a muted turn** — `muted_effort` → `wire::gateway_muted_effort`: on a model
  whose entry says `reasoning.mandatory: true` (or on a server that has already
  refused) the request carries the lowest effort `ModelEntry::lowest_effort`
  finds in `reasoning.supported_efforts` and no `reasoning` object;
  `omit_effort_none_for` keeps `"none"` off the wire for such a model, so one
  that lists no efforts is asked nothing. The `400` recovery
  (`reasoning_off_refused`) stays underneath;
- **the model's facts** — `fetch_catalogue_entry` asks `fetch_gateway_entry`,
  `GET /model/{slug}` (`wire::ModelEnvelope`), one entry instead of the list;
  `props()` and `listed_models()` return `None` without a request, so
  `context_budget`, `parallel_slots` and `model_id` cost nothing and `vision`
  and `model_capabilities` read the entry;
- **attribution** — `auth` adds `HTTP-Referer` and `X-OpenRouter-Title`
  (`ATTRIBUTION_REFERER`, `ATTRIBUTION_TITLE`) to every request this client
  makes — chat, embeddings, `/key`, `/model/{slug}` — when the switch is on.
  The settings picker's list request is `catalogue::fetch`, a client of its
  own: `CatalogueRequest.attribution`, which the orchestrator sets from the
  same switch for the gateway's mode alone, has it carry the same two lines
  (`openai::attributed` — the one place they are written). The speech client
  and the video client (both below) are the third and the fourth that write
  them, through the same function.

`check_key` (`GET /key`) answers a `KeyVerdict` — `Accepted`, `Refused` (`401`/
`403`, the gateway's words), `Unjudged` (any other status), `NoAnswer` (no HTTP
answer) — which the supervisor turns into the slot's status (below). The stream
parser reads two more fields a gateway sends — `provider` on a chunk and
`usage.cost` on the last — and yields them as `ChatChunk::Served`.

**Speech through the gateway is not this client's** — the speech slot is no
`EngineBackend`, and its mode (`TtsMode::OpenRouter`, the section
`TtsSettings.openrouter`) is served by `shared/tts/openai.rs`, where
`OpenAiTts` has a constructor per mode: `cloud`, `external`, `gateway`. The
first two ask for one format and know what comes back (`Format::Fixed`: `pcm`,
`wav`); the gateway's is `Format::Negotiated(Arc<FormatMemo>)`, because over its
21 speech models no format is taken by all and the route takes `pcm` and `mp3`
alone. `negotiate` asks for what the memo says of the model — `pcm` for one it
knows nothing about — and on a refusal `names_the_format` recognises (a `400`
whose body holds `response_format`) asks for `GatewayFormat::other()`, once,
and keeps what was answered; any other refusal is `gateway_refusal`, the
gateway's `error.message` behind the status. `labelled` makes the clip out of
the answer's `Content-Type` — `audio/pcm` or `audio/L16` is
`AudioClip::Pcm` at the label's `rate` and `channels` (24 kHz mono where it
names none, logged), anything else `AudioClip::Encoded` for the decoder, no
label what was asked — and never looks at the bytes. **The memo is the
session's, not the client's**: speech clients are stateless and built per
`/tts` command (ADR 0009), so one held inside would pay the refused request
with every command. The orchestrator owns it (`tts_formats`) and hands it, with
the attribution switch as it stands, to `engines_from_config` as a
`GatewaySpeech` (`Orchestrator::speech_gateway`); the assistant's-voice and the
user's-voice engines of one command share it. No key check precedes any of
this: nothing of the speech slot is applied, so the supervisor never sees it,
and a refused key is the first request's answer. `playback::decoder` builds
the container decoder **without gapless trimming** for every mode — a streamed
MP3's `Info` tag is written before the stream's length is known, and trimming
by it panicked on one model's clip and cut another's in half (spec §11.9;
docs/research/openrouter-mode.md §13).

**Video through the gateway is not this client's either.** The video slot has
no mode: `VideoSettings.provider` (`VideoProvider`: `Gemini`, the default, or
`OpenRouter`) names who watches, and `shared::video::client(cfg)` builds
`GeminiVideo` or `shared/video/gateway.rs`'s `GatewayVideo` behind the one
contract, `VideoUnderstanding`. `GeminiVideo` mutes thinking the way the chat
client does — the level by the model's name — and answers a refused level the
same way too: once more at the level above (`gemini::level_above`,
`says_level_refused`), kept in `muted_level` once accepted. `VideoConfig` carries the `provider` and the
`attribution` the client is built with — the second `false` for Gemini whatever
the switch says (`resolve_config`). What `GatewayVideo` borrows from
`shared::api::openai` is the model's entry (`ModelEnvelope`,
`ModelEntry::lowest_effort`) and `attributed`. `describe` is two requests at
most. `lowest_effort` asks `GET {base}/model/{slug}` and keeps the answer in the
client (`effort: Mutex<Option<Option<&'static str>>>` — `Some(None)` is "it
lists none", which a `4xx` is too, the gateway not knowing the model; a `5xx`,
a `429` or no answer sets nothing and is asked again with the next video).
`body` is `POST {base}/chat/completions`,
non-streaming: the prompt and a `video_url` part in one user message,
`max_tokens`, and `reasoning: {effort}` only where an effort was found — no
bounds, no resolution, no `processing`, since the gateway honours none of them.
`answer_from(status, text)` is pure, and reads the answer **in the order of what
can be trusted**: the body's `error` before the status (`refusal_in` — the
gateway's `error.message` and, from `error.metadata.raw`, the provider's — since
one refusal arrives as a `200`); `usage.prompt_tokens_details.video_tokens`
before the text, zero or absent being an error whatever the text says; then the
text, `truncated` when `finish_reason` is `length`, an empty one an error naming
the finish reason. `reads_segments()` answers `false`, which is what
`youtube_watch` reads to name a segment in the prompt and measure the whole
video (§8). The client lives in the tool registry, so there is no key check and
no status here either: `orchestrator::video_config` resolves the slot, and the
registry is rebuilt by what the client is built from (§12, "Configuration";
spec §9.9; docs/research/openrouter-mode.md §4.5, §14).

Anthropic, xAI and Responses have no
embeddings — of the clients only `OpenAiClient` implements `Embedder` (RAG uses
a separate one, ADR 0002), which is how the gateway's embeddings ride with its
chat mode.
**External** authenticates like a cloud: its Bearer key (for an
OpenAI-compatible proxy or gateway) is either entered in settings — stored per
**slot**, `secrets::ExternalSlot`, since each slot's `external` URL is a server of
its own — or named by `api_key_env`, resolved through the same
`resolve_api_key(stored, env)` chain, and **absent** stays legitimate there: a local
`llama-server` needs none and then no `Authorization` header is sent
(docs/history/external-api-key.md).

- **`ChatRequest`** = `system` + `messages` (user/assistant/tool, including
  `tool_calls` and tool results) + `sampling` + `tools`. History is append-only →
  a local server reuses the prefix cache. Each backend translates it into its
  own wire format (OpenAI Chat Completions or Anthropic Messages: system →
  top-level, tool results → `tool_result` blocks in user, adjacent roles
  merged).
- **`ApiMessage.images`** (`Vec<ApiImage>`: mime + base64 `Arc<str>` + a label
  part) carries image input (spec §9.10). `Arc` because `RetryBackend` clones the
  whole request per attempt. In the Chat Completions family (llama.cpp **and**
  xAI, whose shapes are byte-identical) `WireMessage.content` is an untagged
  `Text(String) | Parts(Vec<Value>)`, and **parts are emitted only when a message
  has images** — a text-only request stays byte-identical to what the client sent
  before the feature, which the prefix cache and Gemma's two template branches
  both depend on (pinned by `a_text_only_request_is_unchanged_by_the_image_support`).
  The other three formats follow the same rule in their own dialects:
  `AntBlock::Image{source:{type:"base64",media_type,data}}` (Anthropic),
  an `inline_data` part (Gemini), and `input_image` with a `data:` URI inside a
  `content` array (Responses) — each with its own "text-only is unchanged" test.
  Every backend puts **images before text**, and each image behind a label part
  built in the app layer (axis A), so one prompt behaves the same wherever it
  goes. A **tool result** may carry images too (spec §9.10): there the result
  text leads and the images follow it, inside the tool result itself, on
  Anthropic and Responses. **Gemini**'s multimodal `functionResponse` is a hard
  `400`, so its builder emits them as user parts immediately after the response,
  and **every endpoint of `OpenAiClient`** — llama.cpp, any external server, the
  gateway, xAI, DeepSeek — gets them re-homed by `shaped_for_endpoint` into one
  user message after the run of tool results (`wire::rehome_tool_images`), with
  nothing asked first: inside a tool message, Gemma 4 on llama.cpp answered
  English requests in JSON (docs/history/image-generation.md §11.3, fork F11).
  A tool's image is labelled `tool → name:` by `request::tool_image_label` — no
  word of any language, since in a user message a localized label pulled replies
  into the profile's language; a user's own image keeps the numbered, localized
  label. The choice is static per provider; a request with no images serializes
  byte-identically to before in all four formats, each with its own test.
- **`EngineBackend::context_budget() -> Option<u32>`** (`None` by default) —
  the window the engine runs, for the compaction trigger (spec §6.7).
  `OpenAiClient` reads llama.cpp's `/props` (`n_ctx`, as given) and, where that
  says nothing, Ollama's `/api/ps` — the `context_length` of the configured
  model's entry among the loaded ones (`LoadedModels::window_of`, `:latest`
  for a bare name), then LM Studio's `/api/v1/models` — the window of the
  instance a request naming the configured model runs in
  (`local_servers::LmStudioModels::window_of`). Both lists hold only loaded
  models, so the orchestrator asks an external server that said nothing once
  more after the first turn it served (`ask_window_after_turn`,
  docs/research/ollama-window.md, docs/research/local-servers.md).
- **`EngineBackend::server_kind() -> ServerKind`** (`Other` by default:
  `Ollama`, `LmStudio`, `Other`) — which local server an external engine is,
  asked by the same background task as the window, in `external` mode only,
  and kept in `ContextDiscovery` with it: the window and cut notes are written
  per server (`Orchestrator::for_server`), each naming that server's setting.
  `OpenAiClient` tells Ollama by `/api/version` and LM Studio by
  `/api/v1/models`, each by a **required** field — LM Studio answers every
  path it does not serve with `200` and an `error` body, so a status, or a
  shape whose every field is optional, would name it whatever was asked.
  Delegated by `RetryBackend`, with its test.
- **`EngineBackend::vision() -> VisionSupport`** (`Unknown` by default,
  `Supported`/`Unsupported`) — the same "engine knowledge belongs on the engine
  contract" shape as `context_budget`, and delegated by `RetryBackend` for the
  same reason. `OpenAiClient` answers from the `/props` fetch it already makes
  (`modalities.vision`) and, where that says nothing, from the catalogue entry
  for the configured model (`ModelEntry::takes_images`,
  `architecture.input_modalities`) — which in the `openrouter` mode is the only
  source and is asked without a `/props` request; the clouds with a client of
  their own answer statically; anything that says nothing either way
  stays `Unknown`, which the orchestrator treats optimistically. Managed servers
  gain `--mmproj` (`ManagedConfig`, with the missing-file preflight `-md` has).
- **`EngineBackend::model_id() -> Option<String>`** (`None` by default) — the
  third question of that shape, and the one only `external` mode ever asks: what
  model is this server running, when settings do not say (spec §11.3).
  `OpenAiClient` answers from `GET /v1/models` when the catalogue lists **exactly
  one** entry — the standard endpoint, and the *public* one (an `--api-key`
  `llama-server` answers it with no key while `/props` is `401`) — then from
  `/props` (`model_alias`, falling back to `model_path`). Several listed models
  is silence, not a guess: there the request's own `model` picks one. The answer
  comes back display-shaped through `gguf::display_id`, which reduces a `.gguf`
  path to its base name and leaves an org-qualified id (`meta-llama/Llama-3-8B`)
  alone. Delegated by `RetryBackend` — `external` is wrapped in it, so the
  delegation *is* the feature. See docs/research/external-model-name.md.
- **`EngineBackend::parallel_slots() -> Option<u32>`** (`None` by default) —
  the fourth question of that shape: how many requests the server serves at
  once, llama.cpp's `total_slots` on the same `/props` fetch. It feeds a
  **hint** next to the `sessions` field of the settings screen (spec §11.6),
  never the field: the orchestrator asks it in `slots.rs` (the
  `ModelDiscovery` shape — epoch, pending, re-asked when the engine is applied
  or its readiness flips) and the answer travels as `AppEvent::EngineSlots` to
  the chat screen, which hands it to each settings screen it builds. Delegated
  by `RetryBackend` with its test from the start
  (docs/research/parallel-subagents.md §4.7).
- **`ChatChunk`** = `Text` | `Thoughts` | `ThoughtsSignature(ThinkingRef)` |
  `ToolCall(ToolCallDelta)` | `Usage(TokenUsage)` — `prompt_tokens` the whole prompt
  on every wire (Anthropic's client sums `input_tokens` and its two cache fields),
  `cached_tokens`/`cache_write_tokens` as `Option` (`None` — not reported, `Some(0)`
  — a reported miss; Gemini's absent key is a zero; docs/research/cached-tokens.md
  §4.1–§4.3), and `prefill: Option<Prefill>`,
  llama.cpp's `timings` (`prompt_n` net of the prefix cache, `prompt_ms`),
  `None` from the other clients; the turn loop keeps its largest sample on
  `TurnUsage.prefill` (a tool's own request's included — `ToolOutcome.prefill`,
  the page summary's, folded by `keep_tool_sample`; page-summary-usage §3.2),
  the roll's `collect_roll` its own on
  `CompactResult.prefill`, the title's on `TitleResult.prefill` and
  impersonation's on `ImpDone.prefill` — the shared engine's only, kept under
  the record's own condition (oneshot-samples §3) — a silent loop's `run_rounds` its own on an
  out-parameter (the first round's, cold and whole, or a tool's —
  `run_tools` folds `ToolsReport.prefill` into it;
  docs/research/roll-timings.md §3, loop-timings.md §3) — every silent
  task landing as `BgDone { kind, outcome, prefill }` through
  `handle_bg_done`, which offers the sample once for every kind after the
  task's own landing — and `note_slow_prefill`, from `handle_done`, from
  that landing, from `handle_title_result` and from `handle_imp_done`, turns it,
  through `launched_batch`/`prefill_hold` in `shared/api/managed.rs`, into one
  `Notice` per chat-server session (`EngineManager.prefill_noted`, cleared at
  `Ready`; docs/research/slow-prefill-detection.md §3) — | `Served(Served)` — who
  served the request and what it cost, where the endpoint says so: a gateway
  names the routed provider on every chunk and puts its meter's figure on the
  last, and `stream_round` keeps the pair for `finalize_message`, which records
  it as `MessageMetadata.provider`/`cost_nanos` (billionths of a dollar, per
  round; additive, shown nowhere yet — spec §6.1); every other consumer of a
  stream ignores the chunk — | `Error{message,transient}` |
  `Finished`. `Error` is the stream's error channel: a failure that arrives after
  the response cannot be an `Err` (the caller holds the stream), so each client
  yields it right before `Finished(Error)` — Anthropic's in-stream `error` event,
  a Gemini error payload, an OpenAI-shaped error object inside a llama.cpp `200`
  stream, or a dropped connection. `transient` is the retry verdict (spec §6.8),
  read by `RetryBackend` (below).
  `ToolCallAccumulator` collects calls split across chunks by `index` — and joins
  a delta that opens a new index with neither id nor name to the call before it
  while that call's arguments are not one JSON value yet (Nebius sends a call's
  last fragment under the next index); `Usage`
  (`prompt_tokens`/`completion_tokens`) arrives as a final chunk when
  `stream_options.include_usage=true` — the token counter. `ThoughtsSignature`
  is emitted by **Anthropic** (a thinking-block signature) and **OpenAI
  Responses** (a reasoning element `id`+`encrypted_content`) — one per Anthropic
  thinking block, one per Responses reasoning element, of which a reply may
  carry several. **Gemini** doesn't send its signature through `ThoughtsSignature`: it's
  per-tool-call, riding the `ToolCallDelta.thought_signature`→`ApiToolCall`→
  `ToolCallRecord` field (persisted). Other backends don't emit signatures.
- **`RetryBackend`** (`retry.rs`) is an `EngineBackend` **decorator**, applied by
  the supervisor to the **cloud** and **external** backends only (`cloud_chat_setup`
  and `external_chat_setup`; managed is left bare — the health monitor and
  `RestartBudget` own its recovery). It re-issues a request only while the turn is
  *uncommitted* — nothing but `Usage` (and `Served`, which rides with it) has
  been yielded — so a round that emitted a
  tool call can never be replayed, and tool effects cannot double-fire. Attempt 1
  runs **eagerly**, before the stream is returned, which is what preserves the
  pre-decorator contract: a failure that will not be retried is still an `Err` for a
  pre-stream failure and an `Error` chunk for an in-stream one. Only once a wait is
  unavoidable does it return the stream and continue inside it, emitting
  `ChatChunk::Retry` *before* sleeping (interruptibly, via the turn's
  `CancellationToken`) so the UI can show the wait while it happens. Policy —
  constants in the module: 3 attempts, ~1 s/~2 s with downward jitter,
  `Retry-After` honoured up to 30 s. **All four self-description methods are
  delegated** (`context_budget`, which auto-compaction depends on — spec §6.7;
  `vision`; `model_id`; `parallel_slots`): each defaults to "cannot say", so a forgotten delegation
  is invisible to every test of the inner client and silently removes the
  capability. It has happened three times; each method now has a delegation test
  asserting a value the decorator could not have produced by falling through
  (lessons §9). See spec §6.8 and docs/research/cloud-retry-backoff.md.
- **`BatchedEmbedder` and `RetryEmbedder`** (`embed_policy.rs`) are `Embedder`
  **decorators**, for the reason `RetryBackend` is one: the clients stay dumb
  about policy and no call site can forget it. The supervisor stacks them,
  outermost first — `BatchedEmbedder { RetryEmbedder { client } }` — so a long
  input is split first and each part is retried by itself: a part that already
  answered is not asked for again.
  `BatchedEmbedder` sends at most `MAX_INPUTS` = 64 texts per request, the parts
  one after another, and answers one list in the order it was given; a part that
  fails fails the call. Every request, split or not, goes through `part`, which
  holds the answer to its count — as many vectors as there were texts, else an
  error — because vectors are matched to texts by position. The number rests on
  a measurement (Gemini's OpenAI-compatible endpoint, and the gateway's two
  Gemini embedding models, refuse the 101st input) and a `const` assertion keeps
  it under 100; the app's own ingest batches (`EMBED_BATCH_CHUNKS` 16,
  `NOTE_BACKFILL_BATCH` 32) pass through whole, and the caller it exists for is
  `rag_add`, which embeds every chunk of its text in one call.
  `RetryEmbedder` asks again after a failure `EngineError::is_transient` calls
  transient, under `RetryPolicy::default()` and `RetryPolicy::decide` — the
  verdict a chat turn is retried by, made `pub(super)` for it. It has no commit
  point to respect (a request answers whole or fails whole) and no stream to
  report into: the wait is a `tracing::warn!` and a `tokio::time::sleep`. A
  failure that is not an `EngineError` — a body that did not parse — is not
  retried. Applied to the **cloud** embedders only (`cloud_embed_setup`);
  `external` and managed are left without it, unlike `RetryBackend`, which
  covers `external` (spec §6.8, §9.3).
- **`ServerHandle`** (`managed.rs`) owns the child `llama-server`: the `Child`
  is handed to a **monitor task** (`spawn_monitor`), which `select!`s between
  its exit (raising an `exited` token) and a `kill` signal (raised in the
  handle's `Drop` → `start_kill`; `kill_on_drop` is kept as a backstop).
  `build_args` assembles the CLI (`-m`, `-ngl`, `-c`, `-b`/`-ub` on a CPU-only
  host — `CPU_BATCH` 256 when `gpu_layers` is 0 and no batch was typed, a
  typed one as is with `-ub` clamped at `SERVER_UBATCH`, nothing on a GPU
  host: docs/research/cpu-batch.md §4.1 — `--jinja`, the no-mmap flag in
  whichever spelling the binary takes (`--load-mode none` since llama.cpp
  2026-07-23, `--no-mmap` before it; `no_mmap_spelling` reads the binary's own
  `--help`, and only when the setting is on), `--flash-attn`; speculative decoding `--spec-type` + draft `-md`/`-ngld`/
  `--spec-draft-n-max`/`-n-min`; for embeddings — `--embeddings -ub <ctx> -b
  <ctx>`; `-np N --kv-unified` when `ManagedConfig.parallel` — the section's
  `sessions` — is above 1: an explicit `-np` alone would *split* the context
  between the slots, and the two flags together are what llama.cpp does on its
  own for its auto default, spec §3.4). Optional flags are added only when set (unset → llama.cpp default);
  `FlashAttn`/`SpecType` are enums in `shared/config`, arriving in
  `ManagedConfig` as primitives (like `reasoning_format`) — the supervisor
  converts the enum to a string.
  **Preflight:** if `model_path` (or the draft `-md`, or `--mmproj`) is set but
  the file doesn't exist — `bail!` before `spawn`. For a **multi-file** model
  (`check_split_model`, `shared/gguf.rs`) the path's own existence is not enough:
  a name in the `-00001-of-00003.gguf` shape must be the *first* part (llama.cpp
  refuses any other) and every sibling part must be on disk — otherwise the
  server would start and die while loading, which reads as the generic early
  exit below.
  **Early exit:** if the file is valid but the process dies *while* loading
  (a corrupt GGUF, OOM), the monitor raises `exited`, and
  `wait_until_ready(..., exited)` stops polling right away with a clear error —
  instead of waiting out the timeout (which would otherwise hang in
  "connecting…" until `MANAGED_READY_TIMEOUT=600s`). `exited` is a
  **`ChildExit`**: the token, a second token `reaped` (armed once the process is
  gone for any reason, its own exit or the kill a dropped handle asked for), and
  what the output readers kept in a `Said` — the first line llama.cpp's argument
  parser refuses a launch with (`error: …`), else the library the dynamic loader
  could not find (`missing_library`, out of `…: error while loading shared
  libraries: <lib>: …`; the message is `missing_library_message`, OpenMP's named
  with its packages, and `llama_setup::version_of` shows the same when a build's
  `--version` exits non-zero), else the first **error-level
  record** (`error_record`: `[timestamp] E <message>`, ANSI-stripped, padding
  collapsed) of the latest burst (records under `BURST_GAP` = 2 s apart), kept
  only when the burst ended within `CAUSE_WINDOW` = 10 s of the reaping, which
  the monitor stamps. `message` turns that into *refused to start: …*, *stopped
  with an error: …* — with the way out for CUDA's unsupported-PTX error
  (`ptx_newer_than_driver`) — or the corrupt-GGUF guess. `supervise` wires a
  spawned child: two `forward_lines` readers and `spawn_monitor`, which after the
  process's exit awaits the readers for at most `OUTPUT_DRAIN` (1 s) before
  arming the token — the exit and the last line race, and a grandchild holding
  the pipe must not hold the probe.
  **Ports:** `launch` is `preflight` + `spawn`; **`PortLedger::launch`** — every
  launch `LlamaSupervisor` makes — puts `port_taken` (a bind of
  `127.0.0.1:<port>`, the address the probe uses; `--verify`'s check too) between
  them and refuses a taken port with `ui.err.managed.port_busy`, which names the
  settings field. The ledger keeps a `Claim` per server it launched (port, the
  handle's `kill` token, its `ChildExit`): a taken port whose holder is a claim
  with its handle dropped and `reaped` not yet armed is our own server a restart
  is replacing, and is launched onto as before; reaped claims are pruned.
  **Raw arguments** (`ManagedConfig.extra_args`, appended last by `build_args`;
  `ManagedConfig.role` says which section wrote the line): `launch` asks
  `llama_args::check(extra_args, role)` before any preflight and bails with
  `Refused::launch_message`; the settings editor asks the same function on
  `Enter` (`screens/settings/helpers.rs::extra_args_error`). `server_command`
  builds the `Command` and `env_remove`s `llama_args::scrubbed_env(role)` —
  the `LLAMA_*` names of the flags refused outright, so none arrives through the
  inherited environment. It also gives the child `CUDA_CACHE_PATH` =
  `ManagedConfig.kernel_cache` (`Paths::cuda_cache_dir`, `data/cuda-cache/`,
  created before the spawn) unless the app's own environment names one —
  `kernel_cache_for` decides; the lookup both `managed_config` and
  `managed_embed_config` read (`BinaryLookup::kernel_cache`, set by
  `from_paths`, `None` in tests) is what keeps the app and `setup --verify` on
  one cache. The table's spellings are llama.cpp's
  (build 11191); `llama_args::the_table_matches_the_binary_live` checks them against
  a real `--help`, and `every_flag_the_app_writes_is_judged` against `build_args`.
  Spec §3.4, docs/research/managed-extra-args.md.

### Server management — `ServerSupervisor` (`app/supervisor.rs`)

The supervisor lives in `app` (composition glue that knows about both
`shared/config` and `shared/api`). It's behind a trait for `MockSupervisor` in
tests (returns `Ready` synchronously, so tests don't depend on a status race).
The look for a local Ollama or LM Studio is the supervisor's too
(`find_local_servers`, no default): `LlamaSupervisor` asks this machine's ports
(`shared::api::local_servers::find`), `DemoSupervisor` finds nothing, and
`MockSupervisor` answers what a test gives it — a unit test never reaches a
server the developer happens to run (docs/research/local-servers.md).

On the orchestrator side, server lifecycle is encapsulated in
**`EngineManager`** (`app/orchestrator/engines.rs`, Phase 3): it owns the
engines (`backend`/`imp_backend`/`embedder`), handles for managed processes,
readiness statuses and probe channels; it exposes `apply_chat/embed/
impersonation`, `backend_if_ready`, `impersonation_backend_if_ready`,
`embedder()`. This removed ~11 fields from `Orchestrator` (27 → 16) without
affecting the "sole owner of `Chat`" invariant.

```mermaid
flowchart TB
    CFG["AppConfig<br/>(EngineSettings / EmbedSettings / ImpersonationEngineSettings)"]
    SUP["ServerSupervisor (LlamaSupervisor)"]
    CFG --> SUP
    SUP -->|apply_chat| CHAT["chat backend + ServerHandle + status<br/>background probe → status_tx"]
    SUP -->|apply_embed| EMB["embedder + ServerHandle + status<br/>background probe → embed_status_tx"]
    SUP -->|apply_impersonation| IMP["managed/external impersonation server<br/>(shared → reuses the chat server)"]
```

Two modes from settings: **managed** (the application launches a child
`llama-server`, waits for `/health`, kills it on exit) and **external**
(connects to any already-running OpenAI-compatible server). Changing the model
in settings = restarting the server; changing embeddings settings re-launches
the embedding server. Restarts are **debounced**
(`orchestrator/restart_queue.rs`, 1.2s of quiet): the settings screen applies
an edit on every field commit, and a series of "binary → model → -ngl" edits
coalesces into one restart with the final values; the config is still saved
and re-emitted to the UI right away. The initial server startup is immediate,
no debounce.

**Embeddings run on a dedicated server**
([ADR 0002](decisions/0002-embeddings-dedicated-server.md)): a separate
process/port, with the `Embedder` trait split off from `EngineBackend`. Not
configured → `UnavailableEmbedder` (RAG returns a clear error instead of
crashing).

**What the supervisor builds is a client inside its policy**
(`shared/api/embed_policy.rs`, §6), by mode:

| Mode | The embedder `ServerSupervisor::apply_embed` returns | Immediate status |
|---|---|---|
| external | `BatchedEmbedder { OpenAiClient }` | `Connecting`, then the `/health` probe |
| managed | `BatchedEmbedder { OpenAiClient }` | `Connecting`, then the `/health` probe |
| openai, gemini | `BatchedEmbedder { RetryEmbedder { OpenAiClient } }` | `Ready` |
| openrouter | `BatchedEmbedder { RetryEmbedder { OpenAiClient.for_openrouter } }` | `Connecting`, then the key check |
| claude, grok, deepseek; nothing configured; a launch that failed | `UnavailableEmbedder`, bare | `NotConfigured`, or `Disconnected` with the launch error |

The cap is every embedder's; the retry is a cloud's alone — a server the user
runs is up or it is down, and its probe and, for a managed one, the relaunch
budget are its recovery.

**One road installs an embedder, and it dresses it.**
`EngineManager::apply_embed` takes a `dress: EmbedderDress` — a boxed
`FnOnce(Arc<dyn Embedder>) -> Arc<dyn Embedder>` — and stores
`dress(setup.embedder)`. `Orchestrator::embedder_dress` builds it from the
settings as they stand: `EmbedGuard { PrefixedEmbedder { what the supervisor
built } }`, the prefixer inside the guard so that the canary and the calibration
probes pass through it. So the whole stack a tool's text goes down is

```text
EmbedGuard { PrefixedEmbedder { BatchedEmbedder { RetryEmbedder { client } } } }
```

with the retry present for a cloud only. All three callers pass the dress:
`apply_embed_settings` (start-up), `flush_restarts` (a settings edit) and
`relaunch_dead_managed_servers`. It is an argument rather than a step taken
afterwards because it used to be one, and only the start-up took it: an edit
and a relaunch installed what the supervisor built as it was, so from the first
change of the embedding settings to the restart there were no
`query:`/`passage:` markers and no model-change check — at the one moment that
check exists for (docs/research/openrouter-mode.md §9, A1).

All three servers are probed the same way: `apply_*` returns an **immediate**
status (`Connecting`, or `Disconnected` when the launch itself fails) and a
background monitor posts the real one to its own channel — the orchestrator's
`run` loop translates each into `AppEvent::ServerStatus`. Stale monitors are
invalidated by a per-server `CancellationToken` (a quick sequence of settings
edits mustn't let the previous server's late verdict overwrite the new one's).
The **cloud** has nothing to load and no `/health` — it's `Ready` at once, with
no monitor.

**The OpenRouter gateway is the one cloud that is asked first.**
`cloud_chat_setup` returns `Connecting` for it and hands the client to
`spawn_key_check`, which asks `OpenAiClient::check_key` (`GET /key`) **once** and
posts the verdict to the slot's status channel, under the same per-server
`CancellationToken` a probe runs under: `Accepted` → `Ready`; `Refused` →
`Disconnected` with the gateway's words (`ui.err.server.key_refused`);
`Unjudged` — an outage, a rate limit — → `Ready`, since the key was not refused
and a request will speak for itself; `NoAnswer` → `Disconnected` with the
transport's reason, said once, and the question again every `RECHECK_POLL` until
something answers. The task ends at the first answer: nothing about a cloud is
periodic, and `/health` is never asked of this host. It serves the three slots
the supervisor applies (the speech slot, which has the mode too, and the video
slot, whose provider may be the gateway, are never applied and are not asked —
§6, "Speech through the gateway" and "Video through the gateway"):
the assistant's and impersonation's engines (`apply_chat`,
`apply_impersonation`) and the embedder — `cloud_embed_setup` takes the slot's
`Monitor` (its `CancellationToken`, status channel and locale), returns
`Connecting` for the gateway and hands the client to the same
`spawn_key_check`, while the other two cloud embedders stay `Ready` at once and
ask nothing. The client the check asks is the one inside the embedder's policy
(`Arc<OpenAiClient>`, cloned before it is wrapped). A refused key is then the
embedder's status rather than a `401` first met in the result of whichever tool
embedded first; the status still gates nothing (below), so the call itself is
not withheld (spec §3.4; docs/research/openrouter-mode.md §3.3, fork F6).

What is provider-wide about the gateway — `AppConfig.openrouter`
(`OpenRouterSettings { attribution }`) — belongs to no slot, so it reaches the
supervisor through a method of its own, `ServerSupervisor::set_gateway`, which
`EngineManager::apply_*` calls before it builds anything. `EngineManager`
remembers what each slot was last applied with as `(settings, keys, gateway)`,
where the third is `Some` **only while the slot speaks to the gateway**
(`gateway_for`): `*_is_current` compares it, so switching the attribution
re-applies the gateway's slots and leaves a managed `llama-server` — which a
comparison of the whole section would have killed and reloaded — alone.

**The chat engine's facts are asked again by every path that applies it.**
`Orchestrator::refresh_chat_engine` — the context window and catalogue entry
(`refresh_engine_facts`), the model's name, the slot count — is called by
`apply_chat_settings` (start-up) and by `flush_restarts` when it applied the chat
engine (a settings edit). Before the second call existed the facts survived any
switch that flipped no status: a managed or external server announces itself
through its probe (`handle_chat_status`), a cloud is ready at once and says
nothing, so after a change to a cloud provider the previous engine's window went
on deciding when compaction fired (docs/research/openrouter-mode.md §4.1, §9 A2).

The monitor doesn't stop at the first verdict — it keeps watching, so a status
describes the present rather than the moment the server was configured
(docs/server-health-monitoring.md):

- **Cadence** — `HEALTHY_POLL` 60 s while healthy, `RECHECK_POLL` 5 s while down
  *or* while a failure streak is pending. Asymmetric because the stakes are: while
  healthy a poll buys little (the next real request would reveal a failure anyway),
  while down the poll **is** the recovery mechanism.
- **Hysteresis** — `Ready` → `Disconnected` takes `FAILURES_TO_UNHEALTHY` = 3
  consecutive failures; the way back takes one success. A single missed poll isn't
  evidence, and a chip that flickers teaches the user to ignore it; a success is
  self-proving. Only a *flip* is published, so a steady server never wakes the UI.
- **Managed child death** — the monitor also watches the `exited` token, so a
  crashed child is reported in ~150 ms instead of after a poll (measured).
- **Recovery** — this is the half users feel: before it, a server that wasn't up
  when the app started stayed unusable (the chat gate reads this status) until a
  restart or a settings edit.
- **Relaunch** — a dead *managed* child can only be revived by launching a new
  process, so `Orchestrator::relaunch_dead_managed_servers` re-`apply`s it under a
  crash-loop budget (`RestartBudget`: ≤3 per 5 min, reset on reaching `Ready`),
  mirroring `McpManager`. External/cloud servers are never relaunched — we don't
  own the process, and their monitor recovers them by itself. Two things keep the
  count honest. A child that died before the first verdict is reported by that
  verdict alone — `spawn_probe` stops there instead of entering the watch, whose
  `exited` arm would report the same death again and, arriving after the
  relaunch, kill the new server and spend a second slot. And a slot whose apply
  came back `Disconnected` synchronously — a refused launch, no process — is
  marked in `EngineManager::refused` and skipped by `needs_relaunch` until the
  next apply or a monitor's report; another server's status used to bring it
  back and refuse it again. The budget's reset is only as good as `Ready`: a
  stranger answering on the port passed for one, which is what the port check
  above removes.

The embeddings probe **doesn't** make RAG eager (ADR 0002): it's a `/health`
GET, and the embedder itself is still first touched on a real call. Without it
the status was derived from configuration alone and read `Ready` for an
unreachable host, so the failure only surfaced on the first `rag_search`. Unlike
the chat status, it **gates nothing** — it's informational (the chip in the
status bar and in the settings "Model" section); RAG's real degradation path is
still the error from the call itself. A probe also can't tell *which model*
answers — that's the canary's job (`embed_guard.rs`, spec §9.3.4).

---

## 7. Domain model and storage

Domain types (`entities/`) — no I/O, serde-serializable.

```mermaid
erDiagram
    PROFILE ||--o{ CHAT : "profile_id"
    PROFILE ||--o{ NOTE : "profile_id (isolation)"
    PROFILE ||--o{ RAG_DOCUMENT : "profile_id (isolation)"
    PROFILE }o--o| IMPERSONATION_PROFILE : "impersonation_profile_id"
    CHAT ||--o{ MESSAGE : "messages[]"
    MESSAGE ||--o{ TOOL_CALL_RECORD : "tool_calls[]"

    PROFILE {
        Uuid id
        string name
        Lang language
        string default_system_message
        Option_Uuid impersonation_profile_id
        Option_SamplingConfig default_sampling
        Vec_ToolId enabled_tools
        bool is_hidden
    }
    CHAT {
        Uuid id
        Uuid profile_id
        string title
        string system_message
        string draft
        Option_SamplingConfig sampling_override
        bool is_hidden
    }
    MESSAGE {
        Uuid id
        MessageRole role
        string text
        Option_String thoughts
        Option_MessageMetadata metadata
    }
    NOTE { Uuid id }
    RAG_DOCUMENT { Uuid id }
    TOOL_CALL_RECORD { string id }
    IMPERSONATION_PROFILE {
        Uuid id
        string name
        string system_message
    }
```

`IMPERSONATION_PROFILE` (the user persona for `Ctrl+U`, spec §11.8) is the one
domain list that lives **outside** `profiles.json` — in `AppConfig.
impersonation_profiles` (`settings.json`), next to the rest of the globally
configured impersonation (engine + sampling). Consequences: the settings screen
edits it through the ordinary config-save path (no dedicated commands/events, no
storage artifact), and the reference from `Profile` crosses files — a dangling id
is legal and reads as "not set" (falling back to the shared default text).

### Two-tier storage (`shared/storage`)

```mermaid
flowchart LR
    STORE["Storage (facade, thread-safe)"]
    subgraph JSON["JSON (json.rs) — atomic write-rename + .bak"]
        SET["settings.json"]
        PRO["profiles.json"]
        CHATS["chats/{id}.json"]
        FILES["files/{chat_id}/<br/>stored files' bytes, listed in the chat"]
    end
    subgraph DB["SQLite + sqlite-vec (db.rs)"]
        NOTES["notes (profile_id)"]
        NV["note_vectors (note_id PK)<br/>note embedding, cosine in Rust"]
        NL["note_links (link graph)<br/>from/to/relation, isolated by profile_id"]
        NSUP["note_superseded (note_id PK)<br/>supersession scar, hidden from results"]
        RAGD["rag_documents (profile_id)"]
        VEC["rag_vectors vec0 (rowid)"]
        SELF["self_models (profile_id PK)"]
        SMV["self_model_versions (profile_id)<br/>every version, who wrote it, spec §17.9"]
        LLMH["llm_history (profile_id)<br/>dated LLM-change records, spec §9.14"]
    end
    subgraph CACHE["SQLite FTS5 (cache/) — derived, disposable"]
        MSG["messages (chat_id, message_id, text_hash)"]
        FTS["messages_fts (external content, trigram)"]
        IC["indexed_chats (mtime, size)<br/>reconciliation bookkeeping"]
    end
    STORE --> JSON
    STORE --> DB
    STORE --> CACHE
```

**A third file, and deliberately a separate one — `cache.db`** (`storage/cache/`,
spec §11.2): the full-text index behind the chat list's content search. It is a
second *database* rather than more tables in `data.db` because it is **derived
data, and that changes the rules.** `data.db` holds notes, the self-model and RAG
— irreplaceable content, hence the machinery below (steps inside transactions,
downgrade guards, pre-migration backups). An index needs **none** of it: a version
mismatch (`PRAGMA user_version` ≠ `CACHE_SCHEMA`), an unreadable file or a corrupt
schema is answered by *deleting the file and starting empty*, so `CacheDb::open`
self-heals instead of bailing — a disposable index must not be able to block
startup — and `CACHE_SCHEMA` is bumped freely, with no step and no ADR 0006
machinery at all. The separation pays elsewhere too: `features/backup.rs` includes
by **allowlist**, so a new file at the root stays out of archives with no code
change (a restore lands without an index and rebuilds it), and deleting it is a
documented repair rather than data loss. See
[docs/research/chat-content-search.md](research/chat-content-search.md) §2.

Storage invariants:

- **Isolation by `profile_id`** — a mandatory `WHERE profile_id = ?` in every
  notes/RAG query (covered by negative tests).
- **Soft delete** (`is_hidden`) everywhere: hiding a profile cascades to hide
  its chats and excludes notes/RAG from result sets. There's no physical
  delete.
- **A fork copies a profile's memory under its own ids** (`/profile fork`,
  spec §10): `Db::profile_fork_copy` (`db/fork.rs`) writes, in one savepoint,
  the notes under new ids with their vectors, every link, scar and citation
  remapped; the knowledge base's sources, and its chunks under new ids and
  rowids with their `vec0` rows; the self-model and its versions with the
  `profile_id` inside each JSON rewritten; `llm_history`; and the stale mark.
  Nothing chat-bound (follow-ups, attachment indexes). The orchestrator writes
  the profile (`features::profiles::fork`, with `forked_from`) before the copy
  and removes it from `profiles.json` if the copy fails. **Carrying one**
  (`mindfork companion export|import`, spec §12.5) is the same copy across
  files: `Db::profile_copy_from` attaches the other database read-only
  (`ATTACH … ?mode=ro` as `carry_src`) and copies into `main` with no vectors
  and no generation, so the notes heal on the next semantic path and the
  chunks join the `/reindex` queue; `features/companion_carry.rs` packs the
  profile and a `memory.db` built that way into a zip beside an unencrypted
  manifest, and unpacks them as a new profile.
- **A single writer** — the orchestrator. Chats are saved debounced (800ms,
  `save_deadline` + a `dirty` set); the write is atomic (write-rename), with a
  `.bak` backup.
- **A database created next to existing chats is news.** `Storage::open` asks
  `db_missing_beside_chats` **before** `Db::open` creates the file — afterwards
  the answer is `false` forever — and carries the verdict on the facade
  (`Storage::chats_without_db`). `shared` logs it (`warn`); `app` turns it into
  the one startup note (`orchestrator::run`, after `bootstrap`, whose `activate`
  rebuilds the feed and would wipe an earlier note). This is the "chats copied
  without `data.db`" case of spec §5.2: everything the database holds starts
  empty while the conversations are whole.
- **The search index is derived, never authoritative.** `cache.db` answers only
  *which conversations match* — a chat, or a subagent transcript inside one,
  told apart by `messages.sub_id` and addressed by `COALESCE(sub_id, chat_id)`
  (spec §11.2.1); the chats themselves are always read from `chats/*.json`,
  and nothing is ever recovered from the index. A transcript's rows are
  indexed **under the parent's `chat_id`** (`indexed_messages` walks the file's
  records), so the per-file bookkeeping, the guarded re-index and
  `forget_chat` know nothing of the second level. So every failure on its path is
  logged and swallowed (best effort): a search that misses a chat is a nuisance, a
  save that failed because of the index would be a bug. Sync rests on the
  single-writer invariant above — the orchestrator indexes a chat right after
  saving it, so only changes made **outside** the app (import, restore, a hand-
  edited file, a deleted cache) need the startup reconciliation pass, which is a
  stat-only walk comparing `(mtime, size)` against `indexed_chats`.
- **Embedding dimensionality** is fixed by the first `/v1/embeddings`
  response and stored in the sqlite-vec schema (`meta.rag_dim`), shared by the
  RAG base and the chat attachment index.
- **Embedding-model identity** is tracked alongside it, because dimensionality
  is *not* identity: two different 1024-d models pass every dimension check
  while living in different vector spaces. So `meta` also holds a fingerprint of
  the model the stored vectors were produced under — `embed_canary` (the
  embedding of a fixed string, the actual signal) and `embed_model_id` (its
  display name) — plus `rag_stale_profiles`, the knowledge bases a detected
  change invalidated. `EmbedGuard` compares the canary on the first embedding
  call and acts on a mismatch (spec §9.3.4); `reset_vectors` clears all four of
  those keys, since with no vectors left there is nothing to be stale relative
  to. All are `meta` keys, so adding them needed no schema bump. A guard is one
  per **installed** embedder — the start-up, a settings edit and a relaunch each
  build a new one (`Orchestrator::embedder_dress`, §6 "Server management") — and
  its check is lazy, so the request that trips it can be any tool's. Hence
  `rag_search` reads `rag_is_stale` twice, before it embeds the query and after:
  the embedding of the query may be the very request on which the guard marked
  the base stale, and the kNN that follows would otherwise measure a new model's
  query against the old model's vectors.
- **The model's similarity range** is recorded next to its identity, for the same
  reason and on the same once-per-model path: the counter says *which* model the
  stored vectors came from, the calibration (`embed_cal_unrelated`/
  `embed_cal_paraphrase` — the two means of the fixed probe corpus, see
  `shared/embed_calibration.rs`) says what its cosines *mean*. The project's
  three memory gates are positions in the reference (bge-m3) scale, not absolute
  numbers, and are read through `Db::similarity_scale()` — **infallible**, because
  a threshold is needed on paths that cannot report a storage error and every
  failure has the same right answer: the identity, i.e. today's behaviour. Either
  half missing or unparseable reads as "never calibrated". `reset_vectors` clears
  it with the fingerprint ("start over"); `drop_vector_tables` deliberately keeps
  it, since by then the guard has already calibrated the model being re-embedded
  into.
- **The input convention** (`meta.embed_convention`) is the one **config-derived**
  component of embedding identity, and the one exception to "identity is
  behavioural". Marking input with `query:`/`passage:` genuinely changes the
  vector space, and the canary does detect it — but by as little as 0.0025 on a
  model whose passage marker barely moves the vector, so the id makes that exact.
  It can only *add* detections, never mask one, which is what separates it from
  the config-only fingerprint rejected in the earlier research. `EmbedGuard` runs
  the canary and the calibration **through** `PrefixedEmbedder`, so both are
  always measured in the same dressing real text gets; the canary carries
  `EmbedRole::Passage`, because stored vectors are all passage-role and a change
  to the *query* marker must therefore not force a reindex. See
  docs/research/embedding-input-prefixes.md §3–§4.
- **Per-row `embed_gen`** records *which* model produced a given vector, against
  the monotonic `meta.embed_gen` counter the guard bumps on a detected change:
  one increment retires the whole DB without deleting a row, so the stored text
  stays available to re-embed from. A row is stamped by its writer under the
  lock it already holds, which makes an unstamped vector impossible to write;
  readers ignore foreign generations, and the re-embed job (`/reindex`) drains
  them. **Rows a chat attachment does not have are a different failure
  with a different fix**: `attachment_index_states` (how many there are of how many,
  any generation) against `attachment_indexed_ids` (searchable now) is
  what keeps the two queues disjoint, so nothing is rebuilt twice — see spec
  §9.3.4 and `orchestrator::reembed::scan_missing_attachments`. `reset_vectors` deliberately leaves the counter alone — it is monotonic,
  and reusing a number would make a surviving old row read as current.
  The column is on the **plain** tables only (`note_vectors`, `rag_documents`,
  `fragments`): a `vec0` virtual table cannot take an `ALTER`, and `rag_vectors`
  joins by `rowid` to a plain table that can. On the first two it was added by a
  guarded `ALTER TABLE ... ADD COLUMN` in `baseline_ddl` (idempotent via
  `PRAGMA table_info`), **not** a `DB_SCHEMA` bump: a nullable column is
  additive and backward-compatible — every query names its columns explicitly,
  so an older binary ignores it — which is exactly the case ADR 0006 F12 says
  needs no bump, and a bump would force a pre-migration backup of `data.db` on
  every upgrade. Pre-existing rows carry `NULL` and are folded to a sentinel so
  they read as **foreign**, which matters because in a real user's database
  every row is one.

- **The attachment index shares its fragments**
  ([docs/research/attachment-index-sharing.md](research/attachment-index-sharing.md)).
  `fragments` holds a text's SHA-256, the text, its vector and generation;
  `attachment_index` is a row per attachment of a chat; `attachment_fragments` refers
  the second to the first. An ordinary table and `vec_distance_L2`, not `vec0`: that
  sets aside 1024 vectors per partition, which for a partition per chat was 4 MB a
  chat, and has no index either. Three invariants:
  - **Linked before embedded, under one lock.** `attachment_index_begin` refers the
    index to every stored fragment of the current generation and returns the rest, so
    nothing it found can be swept before it is referred to.
  - **Dropped, then swept.** `attachment_prune` removes references,
    `fragments_sweep` what has none left. `insert_attachment` leaves the sweep to the
    indexing task while one is running, since re-attaching a file drops the old index
    first and the new one wants its fragments.
  - **A write needs its index.** `attachment_index_add` writes nothing when the index
    is gone, which is how a task learns that its file was removed. An attachment a
    running turn made is not in its chat yet, so a removal spares
    `IndexBoard::unlanded`.
  - **An index knows its size.** `attachment_index.total` is written before the first
    fragment; `IndexState::is_whole` is the one reading of it. `EngineManager` keeps
    "the embedder has become ready" where the status is written, and the loop takes it
    at its head (`resume_attachment_indexes` → `AttachIndexer::resume`): both roads to
    `Ready` pass there, and no caller of `apply_embed` has a step to forget.

### Schema versioning and migrations ([ADR 0006](decisions/0006-data-schema-versioning.md))

Each artifact has its own schema version (per-artifact — they change at
different rates; `settings.json` is at **7**, the chat files at **6**,
`profiles.json` at 1 — the steps are listed in spec §12.2). Ownership map:

- **`shared/storage/schema.rs`** — a pure Value-level scaffold (no I/O):
  constants `SETTINGS_SCHEMA`/`PROFILES_SCHEMA`/`CHAT_SCHEMA`/`DB_SCHEMA`,
  `Step` (`fn(Value)->Result<Value>`), `JsonArtifact` (`current` + structural
  `detect` + a `steps` chain), the `Assessment` verdict (`UpToDate`/`Migrate`/
  `Downgrade`), a registry.
- **`shared/storage/chat_steps.rs`** — the chat-file steps themselves
  (`chat_to_v2` … `chat_to_v9`), kept out of the registry file because a step is a page of
  logic with a golden fixture (`storage/fixtures/`), not a line in a table. A step
  that changes messages reaches every list of them through `message_lists_mut` —
  the line, the parked branches' tails (ADR 0015) and the `deleted` archive's.
- **`features/data_migration.rs`** — orchestration: file I/O, gates,
  pre-migration backup, control-parse. `run(paths, loc)` is called from
  `main.rs` **before** opening storage (for both the TUI and the CLI
  `import`). It lives in `features` (not `shared`) because the pre-migration
  backup is `features::backup`, and `shared` can't depend on `features`
  (FSD). This deviates from the design doc (migration doesn't live inside
  `Storage::open`) — to avoid threading `loc` through ~30 `Storage::open`
  test sites; the scaffold/constants still live in `shared`.

Invariants:

- **version detection is structural** (format doesn't change, zero churn):
  `settings.json` — the `schema_version` field; `profiles.json` — a bare
  array → 1, otherwise `schema_version`; `chats/<id>.json` — the `v` field
  (absent in pre-2 files → 1; written by every save since `CHAT_SCHEMA` 2 —
  `Chat::v`, kept as loaded, so it states what the content conforms to);
- **eager at startup**: the plan = files with a version `< current`;
  non-empty → **one** pre-migration backup (`backups/pre-migrate-<date>.zip`;
  like every archive's, its manifest records the schemas of the files it
  packs, here those before the step — spec §12.3) before any write → steps →
  control-parse (the migrated result fails to parse → abort, the file isn't overwritten) → an atomic write of the
  migrated `Value` (`json::write_json`, `pub(crate)`);
- **downgrade guard**: a version newer than the app → refuse to start
  (localized);
- **hardened reads**: a corrupt `settings.json`/`profiles.json` → refuse to
  start; a corrupt `chats/<id>.json` → skipped with a `warn`, the file is left
  untouched (`json.rs::load_chats`); so is one at an older schema that holds no
  chat — not a JSON object, or an object that parses as a `Chat` neither before
  its steps nor after them (`data_migration::holds_no_chat`): it stays out of the
  plan, so it takes no backup and no step. The control-parse refusal is for a
  file that parsed as a `Chat` before its steps — a step's fault;
- **the typed gate**: `assess_file` gives a `settings.json`/`profiles.json` at
  the current version the same `control_parse` a migrated one gets — over the
  file's **bytes**, where serde's error keeps its line and column — and a value
  the structure refuses ends the start (`migrate.err.*_invalid`). No reader of
  `settings.json` answers a failed parse with the defaults: `main.rs::
  startup_config`, `run_import` and `refuse_a_build_in_use` propagate, and
  `backup::backup_settings` reads its two values from the raw JSON
  ([research/settings-typed-parse.md](research/settings-typed-parse.md));
- the first real step is `settings_to_v2` (`schema.rs`): `tools.subagent_timeout_secs`
  → `subagent_run_timeout_secs`, dropping a value left at the old default and
  carrying a changed one over, and dropping a `subagent_max_tokens` left at
  1024 so the new default applies. The old defaults are frozen in the step as
  literals — a step describes the past and must not follow `config.rs`. Pinned
  by golden-shape tests; the synthetic `current = 2` artifact still covers the
  runner independently of the registry;
- the second is `chat_to_v2` (`chat_steps.rs`): a transcript synthesized on
  every old `call_subagent` record (`messages` and `deleted[].messages`) —
  persona and message from `arguments`, the reply from `result`, the reply's
  time from the answering `Tool` message, a deterministic id
  (`Uuid::new_v5(SUBAGENT_NS, "<chat>/<call>")`) — then `v = 2`. Idempotent
  (a record with a run is skipped), additive in content, pinned by a golden
  v1 fixture and an end-to-end `data_migration` test (one backup, a second
  start finds the file current);
- **a new value of an existing enum is a breaking change**, though nothing in
  the file moves — an older binary fails the parse of the whole file on a value
  it does not know (lessons §8). `settings_to_v4` is that case and the step
  that changes nothing but the version: 4 is the first schema in which a slot's
  `mode` may read `"openrouter"`, and with the version raised an older binary's
  refusal is the downgrade guard's, made before it reads a value. The step
  stamps every file, whether or not a slot uses the mode. Pinned by the golden
  `fixtures/settings_v3.json` (every other value is where it was; an `external`
  section holding the gateway's URL stays `external`) and by a test that reads
  a file naming the gateway with the previous schema's reader and gets
  `Assessment::Downgrade` (spec §12.2). The speech slot's `tts.mode` gained the
  value with a later stage of the same track and **no step of its own**: it is
  one more slot whose mode may name the gateway, and no build with schema 4 had
  been released. The video slot's `provider` and its section `openrouter`, the
  track's last stage, are the other case — **additive**: new fields under
  `#[serde(default)]` beside the ones a file has always held, read as Gemini
  where absent and ignored by a build that does not know them, so they owe no
  step in any release. That a file written before the selector reads as it
  always did is pinned by
  `the_video_slot_chooses_its_provider_and_keeps_both_models`;
- **`settings_to_v5` and `chat_to_v5` are the same case again**, for the
  reasoning effort's `max` (spec §8.1): two steps that change nothing but the
  version. `ReasoningEffort` is a strict enum stored in `settings.json`, in a
  profile's `default_sampling` and in a chat file — the override, a run's, and
  every reply's `metadata.sampling` — and the variant was added without a
  step. Measured on the 0.13.0 binary: the settings and the profiles holding
  it are each a refusal naming an unknown variant, and a chat file holding it
  is **skipped** (F11), so the chat is missing from the list with nothing on
  the screen saying so. The settings' stamp answers for a root downgraded in
  place and for `profiles.json`, which has no step — the start reads the
  settings first, and a step would have been that file's first change of
  shape; the chats' stamp answers for a chat file that arrives without its
  settings, where the `openrouter` value had been left to ride. Pinned by the
  golden `fixtures/settings_v4.json` and `fixtures/chat_v4_effort_xhigh.json`
  (each also checked to hold no key its reader drops — a misspelt key in a
  fixture is ignored, and pins nothing), by the end-to-end
  `run_stamps_a_root_of_the_version_before_the_max_effort`, and by
  `a_file_holding_an_effort_is_a_newer_version_to_a_reader_older_than_it`.
  **Every strict enum a stored file holds** — 26 of them, in `settings.json`,
  `profiles.json`, the chat files and the self-model's JSON in `data.db` — has a
  ledger in `schema/stored_enums_tests.rs`: a `match` **with no wildcard arm**
  naming the schema each value arrived in, and the value's wire form beside it.
  A variant added to one of them does not compile until its schema is named
  there, a schema above its files' is a step not written, and a renamed wire
  form fails a test;
- `settings_to_v6` is a value step again, the shape of `settings_to_v3`: a
  `self_model.prompt_cap` of exactly 1200, the default through 0.9.4, becomes
  4000; any other value stays. Both numbers are frozen in the step
  (`V5_PROMPT_CAP`, `V6_PROMPT_CAP`). Pinned by the golden
  `fixtures/settings_v5.json`, by tests of the parsed outcome (a kept value, a
  file without the field, the whole chain from v1), and by the end-to-end
  `run_raises_a_self_model_cap_left_at_the_old_default`
  ([history/self-model-observations.md](history/self-model-observations.md)
  §3.4, §6 B′);
- **`settings_to_v7` and `chat_to_v6` are the `max` case once more**, for the
  `deepseek` mode (history/deepseek-mode.md, D1): `ServerMode` is held by the
  settings — every slot's mode — and by the chat files, in every reply's
  `metadata.mode`, so one answer in the new mode is enough for 0.20.0 to skip
  the file. The ledger now names `ServerMode` in the chat files too, with
  `openrouter` at the 4 the chats had in 0.13.0, the release that first wrote
  it with no chat step. Pinned by the golden `fixtures/settings_v6.json` (the
  `external`-at-DeepSeek setup 0.20.0's manual names) and
  `fixtures/chat_v5_external_deepseek.json`, by
  `run_stamps_a_root_of_the_version_before_the_deepseek_mode`, and by
  `a_file_holding_the_deepseek_mode_is_a_newer_version_to_the_previous_schema`;
- **`chat_to_v9` is a stamp for a field, not for a value** (ADR 0015):
  `Chat.branches` is additive in shape and takes a step for what an older
  build does with a file that holds it — it parses the file, skips the key,
  and writes the file back without the branches at its first save. The
  exemption of an additive field (§8 of ADR 0006) rests on what ignoring it
  costs, and here that is the conversation. Pinned by the golden
  `fixtures/chat_v8_deleted_archive.json` (a chat as 0.27.0 wrote it, with
  everything that names a place on the line), by
  `run_stamps_a_root_of_the_version_before_branches`, and by
  `a_chat_with_a_branch_is_a_newer_version_to_a_reader_at_schema_8` — a round
  trip through today's reader cannot show the loss, the older reader has to
  be asked. **A chat file has three lists of messages** since then — the
  line, `branches[].messages`, `deleted[].messages` — and a walk names them in
  one place: `Chat::stored_messages_mut` for the typed walks (a run's record
  wherever its exchange went, a clone's fresh ids), `chat_steps::message_lists_mut`
  for the steps, which `a_steps_walk_visits_the_line_the_branches_and_the_archive`
  holds to all three.

The SQLite branch (`db/mod.rs::migrate`, version-aware): `baseline_ddl`
(`CREATE … IF NOT EXISTS`) runs **every time** — an additive mechanism for
adding tables/indexes **without** a bump (additive DDL and `user_version` are
independent). A DB with `user_version = 0` is stamped with `DB_SCHEMA = 1`
(not a data migration → no backup); breaking steps `DB_STEPS` (empty) run
through `apply_db_steps` — **each in its own transaction alongside
`user_version`**, rolled back entirely on error; downgrade — `bail`.
`data_migration` coordinates SQLite with JSON at a single pre-migrate point:
`db::peek_user_version` + `db::needs_step_migration` before storage opens
give the downgrade guard and the shared backup (JSON **or** the DB needs
migration); the actual DB migration happens later, in `Db::open`. The DB
isn't open yet (quiescent) at backup time → its files (`data.db`+`-wal`+
`-shm`) are consistent in the shared zip **without** `rusqlite::backup`.

**Compaction** (`db::vacuum_into` / `db::vacuum`, used by `features/backup.rs`
on both the backup and restore paths — spec §12.3). Both work on a *file* with
a bare connection, deliberately not through `Db::open`: no migration runs, so
compacting neither writes a schema into someone else's database nor trips the
downgrade guard. Two properties are load-bearing and pinned by tests rather
than assumed. **`VACUUM` preserves `user_version` and explicit
`INTEGER PRIMARY KEY` rowids** — which is what keeps the `vec0` indexes
joinable (`rag_vectors.rowid = rag_documents.rowid`); renumbering would make
search silently return the wrong text. And **the backup must not modify the
source**: SQLite deletes a stale `data.db-wal` next to a file it reads as
zero-page (a VFS-level delete that read-only flags don't prevent), so a
non-database is refused by its header *before* being opened, and a real one is
opened read-only. Compaction is best effort throughout — a failure falls back
to packing/leaving the raw files.

### Three-tier sampling (`entities/sampling.rs`)

`resolve` resolves priority **at request time** (not as a snapshot at
creation): `Chat.sampling_override` → `Profile.default_sampling` → the global
`settings.json`. A snapshot of what was actually applied goes into
`Message.metadata`: the engine mode (`mode`), the model name (`model`), and
the sampling, **trimmed down to the fields available in that mode**
(`SamplingConfig::retain_supported`, mirroring the wire dialect — the engine
wouldn't have accepted an unavailable field anyway, so it's excluded from the
"what was applied" snapshot).

---

## 8. Tool system (`features/tools`)

The tool contract: a read-only snapshot + returned effects (no locks on
`Chat`).

```mermaid
flowchart TB
    REG["ToolRegistry<br/>schemas_for = profile ∩ registry · invoke(name,args,ctx)"]
    CTX["ToolContext (snapshot at the start of the turn)<br/>profile_id, chat_id, system_message,<br/>effective_sampling, user_times,<br/>storage: Arc&lt;Storage&gt;, engine, embedder, self_model_params"]
    OUT["ToolOutcome { result: String, effects: Vec&lt;ChatEffect&gt;, wrote: bool, prefill: Option&lt;Prefill&gt; }"]
    EFF["ChatEffect: SetSystemMessage | SetSamplingOverride | AddAttachment"]

    REG --> CTX
    CTX --> OUT
    OUT --> EFF
    EFF -. "applied by the orchestrator (owner of Chat)" .-> ORCH["Chat"]
```

**`AddAttachment` and the turn snapshot.** Effects are applied to `Chat` when
the **turn** ends (`handle_done`), while `ToolContext.attachments` is a snapshot
taken at its start. For the scalar effects that is invisible; for an attachment
it is not, because the tool's own result tells the model to read the file with
`attachment_read` — which reads that snapshot. So the agentic loop mirrors the
round's `AddAttachment` effects into its own `ToolContext`
(`generation::sync_attachments`, once per round, applying the same
dedupe-by-source rule the orchestrator will), and the orchestrator persists them
through `insert_attachment` — the path `/file attach` takes. The loop still
never touches `Chat`: the invariant is intact, the snapshot is its own. See
spec §9.9, docs/history/youtube-transcript.md §3 F1.

The mirror covers searching too: `sync_attachments` returns the ids it mirrored for
the first time, and `start_attachment_indexes` starts their index right there, so
`attachment_search` can reach the file in the same turn. The one owner of "started"
is `features::attachment_index::IndexBoard`, an `Arc` the orchestrator shares with
every turn's `ToolContext`: `begin` is claimed once — by the loop, by a parent loop
mirroring a sub-agent's attachment, or by `insert_attachment` at the landing, which
starts only what nobody has (`land`) — it carries the progress `attachment_search`
waits on (bounded, cancelled with the turn), and it holds the index's outcome note
until the file lands, because a feed note pushed mid-stream opens a new reply bubble
(`ensure_streaming_bubble`). The banner comes down on `FileProgress::IndexEnded` at
once; "searchable" follows "attached" (docs/research/attachment-birth-turn.md §5).

**A tool's images, and who says whether they were shown.** `ToolOutcome.images`
are *offered*, not sent: in `record_call` the loop withholds them all when the
engine reports no vision, and `prepare_tool_images` drops one it cannot prepare
(one `Option` per image, so the loop knows which). So a tool never claims an
image is shown. `ToolImage.entry` carries the result line that names the image
(`python_exec`'s `files:` entry, written without a claim), and
`generation::say_image_fates` ends the **last** whole line equal to it with the
image's `ImageFate` — shown, no vision, dropped; an image with no line (MCP's)
is counted into a per-reason note. A reason the tool itself decides (a switch
off, the per-call cap) the tool writes, and never offers that image. See spec
§9.10.

The registry is built from `ToolConfig` (`standard_registry(&ToolConfig)`)
and rebuilt on `config.tools` edits. The effective tool set =
`Profile.enabled_tools` ∩ global toggles (`effective_tool_ids`); the agentic
loop **also gates the call itself** (a disabled tool is rejected).

**`ToolContext` construction** goes through `ToolContext::new(deps, params,
turn)` from three building blocks (the context's flat public fields are kept
— tool code like `ctx.storage`/`ctx.chunk_params`/… doesn't change):
`ToolDeps` (shared `Arc` dependencies — storage/engine/embedder; assembled in
the orchestrator via the `tool_deps` helper), `ToolParams` (a snapshot of
config parameters; the **only** place that maps `AppConfig` → parameters is
`ToolParams::from_config`), and `TurnInfo` (a turn snapshot: identity +
`Chat` fields). This way a new context field only touches one file
(`tools/mod.rs`) instead of every construction site. See
docs/history/refactoring-solid.md §3.

**`ToolContext.sessions`** (`Option<Arc<shared::session_budget::SessionBudget>>`)
is the turn's session budget — the one `TurnShared` holds for the loops' own
streams (spec §6.3, §11.6) — shared with the tools, so a request a tool makes
of the engine on its own counts against `sessions` too, and reserves its share
of a shared KV pool: `fetch_url`'s `summarize_text` prices its request (the
page's text plus the summary's cap) and holds a permit and the reservation
around its summary stream and around nothing else (`features/tools/fetch.rs`,
ADR 0012; docs/research/admission-by-budget.md §4.5). A background task's
context carries the same budget with **`silent_lane: true`**, so a summary a
silent loop asks for takes the lane the loop's own rounds stream on
(silent-tasks-budget.md §4.2) — and holds it: one tool call inside a
round is not displaced (silent-preemption.md §4.3). The summary's stream
records its exact count under the budget's `Summary` kind at its `Usage`
chunk and hands the engine's timing of its prompt back on
`ToolOutcome.prefill`, with reasoning muted as the title's is
(docs/research/page-summary-usage.md §3). FSD is kept: the type lives in `shared`, not
in `app`.

**`OrchestratorDeps.extra_tools`** — tools registered on top of the standard
set and re-registered on every `rebuild_registry`; empty in production. The
hook exists for tests that need an instrumented tool inside a real turn
(`orchestrator/tests/concurrent.rs`: a counting, delaying read that makes a
segment's overlap observable) — the same door the MCP tools come through,
without a server.

**Catalog metadata** (semantic group, short toggle label, global gate,
"enabled by default") is declared by **the tool itself** via the `Tool` trait
(`group()`/`ui_label()` — required, no default, → a new tool can't be added
without a group and label; `gate()`/`enabled_by_default()` — with defaults of
`None`/`true`). Two more contracts sit beside them: `danger()` (spec §9.8) and
**`concurrent()`** (default `false`; spec §9.2, ADR 0012) — the author's
claim that a call may run at the same time as its neighbours in a round. The
loop reads it through `ToolRegistry::is_concurrent`, the catalog carries it as
`ToolInfo.concurrent` (so the settings hint lists the marked tools), and a
registry test pins the marked set to the documented readers plus `fetch_url`
and that none of them is `danger()`. `meta.rs` carries only types (`ToolGroup`/`ToolGate`/
`ToolInfo`), not values. The UI catalog is a static `CATALOG` (a snapshot of
`ToolRegistry::infos()` on the default `ToolConfig`, since metadata doesn't
depend on config); `default_tool_ids`/`all_tool_ids`/`tool_catalog`/
`effective_tool_ids` are derived from it, and `screens/settings` consumes a
`Vec<ToolInfo>` (FSD: no live `Arc<dyn Tool>`). The catalog is ordered
alphabetically by id (the registry is a `BTreeMap`); the UI re-sorts toggles
by `ToolGroup` (`Ord`).

| Group          | Tools                                                          |
|----------------|-----------------------------------------------------------------|
| Memory/knowledge  | `note_save` (embeds + a compatibility gate: notes at or above `WRITE_GATE_SIMILARITY`, 0.70 in the reference scale, and — listed apart — observations as close, which hold a fact that belongs in the note), `note_recall` (semantic search + spreading activation over the graph, falls back to substring match; **hides `@self` self-notes**), `note_revise` (in-place edit), `note_link`/`note_neighbors` (typed link graph), `note_supersede`/`note_merge` (supersession with a scar / merge with link transfer; **inherit tags**, including `@self` — except that a merge which includes a regular note is a regular note, [memory-routing.md](history/memory-routing.md) F4), `consolidate_notes` (a consolidation overview), `rag_add`, `rag_search`. Notes connectivity (accumulation → integration) + auto "sleep": see [docs/notes-connectivity.md](history/notes-connectivity.md). Self-model observations are ordinary notes tagged `@self` ([docs/narrative-as-notes.md](history/narrative-as-notes.md), §9) |
| Introspection  | `get_sampling`, `set_sampling`, `get_system_message`, `set_system_message`, `get_last_user_message_time`; `get_llm_name`/`get_llm_history` (spec §9.14) — the **language model's** name (from the turn snapshot `ToolContext.model_name`/`engine_mode`, the same single `effective_model_name()` read the header and `MessageMetadata` use) and the profile's dated history of model changes (`data.db` `llm_history`, written by `handle_done` → `record_llm_history` when the pair name+mode differs from the newest record; a history with no records at all is seeded once at bootstrap from the chats' stored metadata — `orchestrator/llm_history.rs`). Named `llm_*` deliberately — the counterpart of the `self_model` family below, never a bare "model" |
| External       | `web_search` (multi-provider + anti-bot), `fetch_url` (fetch+summarize; a YouTube link → metadata + a pointer to `youtube_watch`), `youtube_watch` (what a video says **and shows** — a slot of its own, Gemini by Google's API or through the OpenRouter gateway, degrades to free metadata; `transcript: true` lands the words as a chat attachment; spec §9.9), `image_generate` (a picture drawn by OpenAI, Gemini or the gateway — a slot of its own, gated by `image_gen.enabled`, the original kept as a `generated` chat file; spec §9.15), `python_exec` (the Wasmer sandbox or a local interpreter; what the code saves to `/w/out` is stored with the chat, and the chat's files a call names in `files` are copied into `/w/in` before it runs, spec §9.7, §13.2) — gated by `web_enabled`/`python_enabled` |
| Files          | `fs_read`, `fs_write`, `fs_list` — gated by `fs_enabled`, confined to `fs_root` (empty → refused), the app's own directories out of reach (`reach.rs`); `attachment_read` (one page of a file the user attached with `/file attach`) and `attachment_search` (by meaning, over the chat-scoped index) — **not gated and on by default**: unlike `fs_read` they *narrow* access to what the user explicitly attached, reading the stored snapshot/index rather than the disk. See spec §9.7 |
| Utilities      | `calculate` (our own expression evaluator), `current_time` (chrono) — no I/O, not gated |
| Files (project) | `code_list`, `code_read`, `code_grep`, `code_edit`, `code_write`, `code_build`, `code_run`, `code_test` — the code workspace attached to *this chat* with `/project attach` (spec §9.12). One `CodeTool` enum with one `impl Tool` dispatching to free functions, and `code::ALL` is what the registry loops, so a new member cannot be registered without joining the family's list. The editing pair and the three command tools are `danger()` (so §9.8's confirmation can park them); the editors journal a file's previous bytes before touching it; the whole family is exempt from `max_tool_rounds` and bounded instead by `workspace.max_rounds`. **No global gate**: the project's presence is the gate — and for a command tool, a line in its slot — so with none attached the schemas never reach the prompt and the request is byte-identical to what it was before the feature. The rule lives in `code::offered`, which `effective_tool_ids` consults. Stateless — the root, the command lines and the limits are per-turn snapshots (`ToolContext.workspace`, `ToolContext.workspace_cfg`), not registry parameters |
| Awareness      | `call_subagent` — a **loop-executed** tool (ADR 0010): the loop runs a nested `TurnLoop` with the turn's tools minus itself, `history_*` and the self-model family, over the parent's environment; no history, no nesting; the transcript lives on the call's record (`SubagentRun`) |
| Awareness      | `start_subagent` — the background twin (spec §9.3.2, gate `ToolGate::Background` = `tools.subagent_background`): the same call returns at once and the run outlives the turn, its result delivered as a task notification; the record lands as a placeholder and is filled in by id (`orchestrator/background_runs.rs`) |
| Awareness      | `start_dialogue` — the same twin for a directed scene (spec §9.13, the same gate): the call returns with the scene's address, the director's closing result arrives as a task notification, and the director's brief is the conversation as it was at the call (`features/tools/dialogue.rs`, `DialogueSpec`) |
| Awareness      | `story_status` — where the chat's stories stand (spec §9.16, gate `ToolGate::Story` = `tools.story`, off): read-only, from the story files beside a run that may be writing them, with the run's call from the board. The story's runs go out as the third background payload (`orchestrator/story_runs.rs`), started by `story_continue` |
| Awareness      | `story_create` / `story_continue` — a story driven from the chat (spec §9.16, the same gate): `story_create` stores the canon the call carries as a draft, every problem named, P1 open with no call; `story_continue` is **loop-executed** — the orchestrator reads the person's own rows after the question with one Listener call (never the arguments), records the resolution with its evidence, and starts the next run as the third background payload. Both withheld from a sub-agent |
| Conversation control | `send_followup_message` / `rewrite_current_message` — **control flow** (optional, off by default): recognized by the agentic loop, not `Tool::invoke`. The same settings group also holds the read-back pair `history_read`/`history_search` (the folded range of *this* chat, offered only while one exists — spec §6.7) and the cross-chat pair `chat_search`/`chat_read` (the profile's *other* chats — **optional, off by default**; spec §9.11), and `branch_read` and `branch_search`, the reader and the search of a chat's parked branches (**optional, each off by default**; spec §9.17) |
| Self-model     | `get_self_model`, `reflect`, `update_self_model`, `update_user_model`, `add_insight` — **optional, off by default**: a per-profile "self-model" in SQLite (description + goals + a model of the interlocutor), written directly through `storage` (not via `ChatEffect`). Observations ("narrative") moved into `@self` notes — they're consolidated by note tools (`consolidate_narrative` was removed). **Details in §9** |
| Plugins (MCP)  | `mcp__<server>__<tool>` — **dynamic** `McpTool` wrappers around external MCP servers' tools (`features/tools/mcp.rs`; description/schema is a snapshot of the server, per-call timeout + `ctx.cancel` cancellation, result clipping). Not part of the static `CATALOG`: the registry is rebuilt on `McpManager` events (`rebuild_registry`), and the UI catalog rides an `McpSnapshot` inside `AppEvent::Settings`; the `effective_tool_ids` gate is by the `mcp__` prefix + `config.mcp.enabled`. Double opt-in + TOFU catalog pinning. See spec §9.6, ADR 0007 |

Implementation notes:

- **Call presentation in the feed** (`present.rs`, a pure layer with no
  ratatui) — how to show a specific tool's arguments/result instead of raw
  JSON: `present(name, arguments, result) → ToolPresentation` (a compact
  header suffix + `Code`/`Console`/`Markdown`/`Plain` blocks). `python_exec` —
  code as a highlighted Python block + a console (stdout/stderr/exit code in
  separate colors); `fs_read`/`fs_write` — content highlighted by the path's
  extension; prose tools (`web_search`/`fetch_url`/`note_recall`) — markdown,
  while the **fragment** tools (`rag_search`/`attachment_search`) deliberately
  stay `Plain`: their payload is verbatim pieces of the user's files, and
  markdown-parsing it let a block construct inside a fragment escape its list
  item (a heading on any line after the first split the fragment and rendered as
  a document heading mid-result — the common case, since `chunk_markdown`
  prepends a heading to every `*.md` chunk); short arguments — `name(value)` /
  `name(k=v, …)`. Tool-specific knowledge lives here (the tools layer); the
  `message_feed` widget stays generic and renders the blocks, reusing
  `markdown::highlight_code`. See spec §11.3–11.4.
- **`call_subagent`** (`TurnLoop::run_subagent`, ADR 0010) — recognised by
  name in `resolve_call_result` after the disabled and confirmation gates; a
  child `TurnLoop` over `&mut *self.shared` with a cloned context (persona and
  sampling replaced, `history: None`, a child cancellation token), the turn's
  allowed set filtered by `subagent::withheld_from_subagent`, a request from
  `build_request_in` over the parent's `RequestEnv` (attachments, project, no
  compaction) and a muted `RoundSink` (only the re-based token counter
  passes). Bounded by `tokio::time::timeout(subagent_run_timeout)`; the
  outcome maps from the finish reason and `ended_by_limit`. Effects route by
  kind — identity to the run, `AddAttachment` to the parent's `effects`. The
  result text = the final reply + a `chat://` trailer (and why, when not
  completed); the run rides in `CallResult.subagent` onto the `ToolCallRecord`.
  The `Tool` impl's `invoke` only validates and refuses ("loop only").
- **`run_dialogue`** (`TurnLoop::run_dialogue`, spec §9.13, ADR 0011) — the
  second loop-executed run, on the same seams: recognised by name in
  `resolve_call_result`, depth-guarded, landed as a `SubagentRun` with
  `kind: Dialogue` and `participants`. Not a child `TurnLoop`: a scripted
  sequential loop (`dialogue_loop`) over direct `stream_round` calls — two
  persona contexts derived fresh per line from the role-encoded transcript
  (`features/tools/dialogue.rs::participant_view` — the role swap, the `user`
  prologue, the same-role merge; pure and unit-tested there) and a persistent
  director context (parent persona + `conversation_brief` from
  `TurnShared.compaction_summary` and the request tail + a localized
  appendix). Checkpoint replies are parsed by `dialogue::parse_verdicts` and
  applied by the loop itself (`continue`/`stop`/`note`/`retry`/`rewrite`);
  an empty participant line is re-asked once muted
  (`reasoning_budget: 0`). A participant's line **streams** through an
  unmuted child `RoundSink`: `TurnProgress::ChildLineStarted` carries its
  side, the mirror's `child_line_role` / `LiveTurn.role` seed a late opening,
  and the screen's `stream_role` retargets the streaming bubble
  (`AppEvent::TranscriptLine`); a director checkpoint stays muted
  (`mute_steps` — its deliberation is not a line), and a retry/rewrite
  replaces the open transcript whole (`ChildTranscript` →
  `AppEvent::TranscriptReset`). The status-bar chip
  (`RunProgressKind::DialogueLine`/`DialogueDirector`) names the scene's
  position. Bounded by `tokio::time::timeout(dialogue_run_timeout)`
  around the loop, with the state owned outside it so a timeout keeps the
  partial transcript. Director interventions are `System` entries of the
  run's messages — `FeedMessage::from_message` draws them as note rows, and
  `visible_message_count` counts them the same way (the pinned pair).
- **Conversation control tools** (`send_followup_message` /
  `rewrite_current_message`, `features/tools/control.rs`) — not ordinary
  tools but **control flow**: recognized by the agentic loop itself
  (`generation.rs`), with the `Tool` implementations needed only for schema/
  registration/gating. `send_followup_message` starts a second message as a
  separate bubble (the `Message.new_bubble` flag); `rewrite_current_message`
  discards the started round into `Chat.deleted` and writes the reply again.
  Optional (not in `default_tool_ids`, present in the `all_tool_ids` catalog
  — profile toggles). The live stream ↔ reload cases are kept in sync via
  `AppEvent::AssistantContinue`/`AssistantRewrite`. See spec §9.3.3.
- **MCP server tools** — plugin tools over external stdio subprocesses (the
  "plugins" track, docs/research/plugin-system.md §4, ADR 0007). The protocol
  mini-client is `shared/mcp.rs` (the tools-only subset of the 2025-11-25
  revision: the `McpConnection` transport works over any `AsyncRead`/
  `AsyncWrite` — testable over a duplex; `McpClient` is a subprocess with a
  kill/exited monitor task modeled on `managed.rs` + a Job Object
  kill-on-close on Windows; the command is resolved as a shell would —
  `PATHEXT` completion, so one config works on every platform). Lifecycle is
  `McpManager` (`app/orchestrator/mcp.rs`, mirroring `EngineManager`):
  background spawn tasks send `Ready`/`Failed`/`Exited` events, epoch-guarded,
  into the loop's internal channel `run`; a restart budget (3 crashes/5 min);
  each spawn gets a `StderrTail` from its task, so a failed start or an exit is
  reported with the line the server died with (`Failed.reason`, `Exited.said`)
  and the tail goes to the log at `warn` (docs/research/mcp-2026.md F5); `apply`
  works per server — a slot whose launch is unchanged (`McpSlot::same_launch`:
  command, arguments, `env` declarations, resolved values) is kept with its process,
  epoch and budget and only `retune`d (the wrappers rebuilt from the kept connection
  and catalog when the timeout or limit changed), a changed one replaced, and the
  TOFU pins are left out of every comparison (`without_pins`) (§8 there);
  TOFU catalog pinning, tool by tool (docs/research/mcp-2026.md §9): the whole
  pin (sha256 of names+descriptions+schemas, `config.mcp.servers[].pinned_catalog`)
  and the approved catalog's text (`mcp/<server>.json`, `JsonStore::{load,save}_mcp_catalog`,
  seeded into the manager at startup — `McpManager::with_approved`) are written by
  the orchestrator from `McpEventOutcome::{pin,record}`; on `Ready`,
  `features::tools::mcp::diff_catalog` holds only the existing tools whose text
  changed (`PendingCatalog.held`, shown by the settings row, with their old and new
  text in `PendingCatalog.review` for the review window — `screens/settings/review.rs`),
  added and removed ones pass, `$schema` is left out of the comparison, and no record
  falls back to the whole pin; `confirm` takes the hash the window showed and refuses
  one no longer pending). The
  child's environment is resolved by the manager (`resolve_env`, the
  `EngineManager` precedent — decryption lives here, the spawn layer sees
  plaintext): a **stored secret** (ADR 0008, `mcp-<server>-<VAR>`) wins, the OS
  variable named in `env` is the fallback. Because a secret change alters no
  setting, `is_current` compares the **resolved environment** as well — otherwise
  the debounce would skip the re-apply and the server would keep the old value
  (docs/history/mcp-server-editor.md §9.1). Importing another client's
  `mcpServers` JSON is planned by `features/mcp_import.rs` and applied by the
  orchestrator, which is the only layer allowed to touch the literal secrets such
  a file carries. Call
  cancellation is `ToolContext.cancel` (a clone of the turn's token; the
  agentic loop additionally wraps any tool's `invoke` in a `select!` with it
  — Esc is never blocked).
- **Code workspace, the changes screen** (`features/workspace_diff.rs` +
  `screens/changes.rs`) — the diff is built in `features`, off the runtime, and
  the screen is a pure projection of the snapshot, the rule the message-search
  screen states in as many words. The plan had sketched the opposite (a screen
  diffing the selected file lazily); building it against the codebase's own
  invariant is also cheaper — a rendered diff is a fraction of the two files it
  came from, and it is computed once rather than on every arrow key. `revert`
  writes the baseline back and calls `Journal::forget` as one operation, because
  either half alone is a worse state than neither. The screen opens on the
  reply (`AppEvent::WorkspaceChanges`), not on the key press — the `F3`
  round trip.
- **Code workspace, the change journal** (`features/workspace_journal.rs`) —
  the pre-image of the first touch of every file, under
  `data/workspace/<chat-id>/` (a manifest plus `baseline/<hash-of-rel-path>`).
  Not git: the question is "what did the assistant do", which differs from "what
  differs from HEAD" in both directions — an attached directory need not be a
  repository, and a repository routinely carries the user's own uncommitted work.
  The tools call it **before** writing and refuse the change if it fails; the
  reader half (`entries`/`baseline_of`) is what the changes screen will use.
- **Code workspace (`code.rs`)** — the root comes from the turn snapshot,
  because the registry is built per config while a project is attached per
  chat; every `invoke` therefore starts by resolving `ctx.workspace`, and a
  call arriving without one refuses rather than widening to the file system.
  Both path families share `reach.rs`: after containment, a resolved path inside
  `Paths::app_dirs` (the data root, the binary's directory) is refused, the walker
  filters those directories out whether the project ignores them or not, and the
  missing part of a path is checked for a dangling symbolic link before it is
  judged by its name (docs/research/safe-defaults.md D2, N1); `code_edit` and
  `code_write` also refuse anything under `.git/` (N2). Walking uses
  `ignore` with `require_git(false)` — the default consults `.gitignore` only
  inside a git checkout, so an attached directory that is not a repository
  would have its ignore file disregarded. `effective_tool_ids` gates the
  family through `code::offered`, and `ToolGates` carries the flag plus
  `WorkspaceCommands` (which slots hold a line) — the booleans became a named
  struct when the eighth positional argument tripped
  `clippy::too_many_arguments`, which also removed the wrong-position hazard at
  the test call sites. The gate rule lives in `code.rs` rather than in
  `effective_tool_ids` because it is the family's own: a reader needs a project,
  a command tool needs a project *and* a line.
- **Code workspace, the command slots** — `code_build`/`code_run`/`code_test`
  are one `CodeTool::Command(CommandSlot)` variant running one function, since
  the three differ only in which slot they read. No shell: the line is split by
  `shared::cmdline::split` and the program resolved by `shared::mcp::
  resolve_command` (`PATHEXT` completion on Windows), so quoting is predictable
  and `cmd.exe` never re-parses the arguments — at the cost that a pipeline
  cannot run, which `shared::cmdline::shell_syntax` refuses **by name** both
  when the line is set and when it is executed. stdout and stderr are drained by
  tasks of their own (waiting on a process while a pipe fills is the classic
  deadlock, and a compiler fills stderr), a timeout or `Esc` ends the whole
  process tree through `shared::proc`, and the partial output is **kept** —
  the deliberate inverse of the Python sandbox. One `COMMAND_GATE` semaphore
  permit across the application, and the result is assembled by
  `present::format_console`, which also parses it back, so the two halves of the
  console shape cannot drift.
- **Process trees (`shared/proc.rs`)** — `TreeGuard`, the one place that knows
  how to end a spawned tree: a kill-on-close Job Object on Windows (hoisted out
  of `shared/mcp.rs`, which still uses it unchanged) and `process_group(0)` +
  `killpg` on unix, which MCP deliberately does not take — giving a server its
  own process group changes how signals reach it. Dropping the guard kills,
  because cancellation drops the tool's future and no cleanup of ours runs;
  `disarm()` after reaping stops it signalling a pid the OS has since reused.
- **`web_search`** — tries the keyed providers a key is configured for
  (`keyed_backends` from `tools.web_provider` + the resolved
  `SecretKey::Search` slots; `Backend::Api` — Tavily), then falls back
  across the scraped providers (DDG lite → DDG html → Mojeek → Ecosia,
  `Backend::Scraped`). Keys are resolved in `orchestrator::web_search_keys`
  (stored beats the named env variable) and reach the tool as strings, so the
  secret store stays in one layer; a `SecretKey::Search` edit rebuilds the
  registry, as the key of the video provider does. With no key the order *is* the
  scraped chain, which a test pins. Recognizes anti-bot throttling (HTTP
  202/403/429, and a keyed provider's 429) and
  switches providers instead of parsing an empty result set. A block behind a
  **200** is caught by `is_challenge_page`, anchored on the `<title>` element
  (`CHALLENGE_TITLES`) with the body-phrase list as a second signal, and
  guarded by "a title containing the query is a results page" — the anchor
  moved there after Mojeek rewrote its interstitial out of every phrase the
  previous check knew. Chain order is not fixed: a family that blocked is
  remembered for `PROVIDER_COOLDOWN` and reordered to the back (the two DDG
  entries share one `Provider::family`, hence one throttle), never skipped.
- **`image_generate`** (`image_gen.rs`, spec §9.15) — the client is the
  registry's, built from `ToolConfig::image_gen` (`orchestrator::image_gen_slot`:
  the settings, the stored key of the provider they name, the gateway's switch),
  and rebuilt on a change of the slot, of `images` or of that provider's key. A slot
  that lacks a key or a model still registers the tool, which says what is missing.
  What a turn may spend is the turn's: `ToolContext::draws` (`TurnDraws`) is made
  fresh by every `ToolContext::new` — once a turn — and a sub-agent's context is a
  clone, so its calls count against the turn's ceiling; a refusal sets its stop,
  and every later call answers without reaching the provider. Who is offered the
  tool is decided where the turn's set is: `ToolGates::image_gen` is the switch
  **and not woken** (`start_generation_woken`), and `child_spec_with` drops it from
  a background sub-agent's set; a bridged turn keeps it — it is not dangerous — and
  `SeatReply` reads what it drew off the turn's `AddChatFile` effects (origin
  `generated`), sent to the phone after the words (spec §11.13). The person's
  own road, `/image generate`, uses the same client (`image_gen::client` over
  `orchestrator::image_gen_slot`) and the same keeping (`store_drawn`) from the
  orchestrator, outside any turn — no `TurnDraws`, no ceiling. The
  turn's image snapshot (`ToolContext::images`) is built when the tool is offered
  as well as for `python_exec`, so `images` reaches a conversation's pictures. The
  picture handed to the loop is the original under `images.max_bytes` and a
  prepared copy above it — `prepare_tool_images` drops an oversized tool image
  before it downscales one.
- **`youtube_watch`** (`youtube.rs`, spec §9.9) — the client is the registry's:
  the tool is registered with `shared::video::client(cfg)`, the client of the
  provider the settings name, or with none, and then it degrades to the
  metadata. What the tool asks its client is `reads_segments()`. `true` — the
  native Gemini client — and the request is what it has always been: the bounds
  travel, and the segment is what `length_gate` measures. `false` — the
  gateway's — and the tool treats the video as read whole: `segment_in_words`
  puts the segment in front of the task as a sentence of the prompt, in the
  profile's language; `length_gate` measures the video's own length whatever
  bounds were asked, and refuses a video whose length could not be read unless
  the ceiling is 0, in words that advise no segment (`too_long_whole`,
  `unknown_length_whole`); and the result carries the note that the whole video
  was read and charged (`whole_video_read`). The address handed over is
  `watch_url(id)` — the video's id and nothing else of the pasted link — for
  either provider.
- **Cross-chat pair (`chats.rs`)** — the full-text index is profile-blind
  and includes the current chat, so the scope lives in a turn snapshot
  (`ToolContext::other_chats`, built by `snapshot_other_chats` in
  `start_generation` only when the pair is in the turn's tool set): current
  profile, current chat excluded, hidden dropped — plus the subagent
  transcripts of all of those *and* of the current chat, as `ChatRef`s
  carrying a `ParentRef` (id and title: what `chat_read` opens and what the
  label names). The query is scoped **in SQL** (`CacheDb::search_messages_in`
  — a post-filtered global `LIMIT` could be starved by another profile's
  rows; a transcript's id stands for itself in the scope), and one guarded
  `load_transcript` re-checks the loaded file against the same boundary
  before either tool reads — a chat's own messages, or the run found in the
  parent's file. Pages come from the
  same `HistoryView` renderer and `compaction.page_tokens` as
  `history_read`, so a search hit's page address is exactly what a read
  returns — spec §9.11.
- **Branch reader and search (`branches.rs`)** — every other tool reads a
  conversation's line, so a parked tail (ADR 0015) is reached by these two
  alone. The open chat's tails come as a turn snapshot,
  `ToolContext::branches`: a `BranchShelf` built in `start_generation` from
  `Chat::branch_view` — the order and the figures of `/branch` — with each
  tail rendered through `HistoryView` and the text of its messages kept beside
  the render, and only when the turn offers one of the two in a chat that has
  tails. Rendered rather than cloned or read from disk: a message carries its
  images inline, and the file can be behind the chat in memory. An address is
  the path of `(number, variant)` pairs from the line, parsed back as the
  integers of the text in pairs. With `chat`, the shelf is built at the call
  from another chat's file, resolved and guarded by `chats.rs`
  (`resolve`, `load_chat`) — so it works only on a turn that has the
  cross-chat snapshot. **The notice** is the other half:
  `ToolContext::branch_reader` says whether the turn offers the tool, and
  `chat_read` and `history_read` add one line under their header when it does
  and the line read has tails beside it. **The search** (`BranchSearch`) asks
  the same shelf, or another chat's: `BranchShelf::matching` scans the kept
  texts with `QueryWords::matches` — the rule of the trigram index and of the
  whole-word check, in Rust, because `cache.db` keeps the parked rows for the
  person's search alone, in tables no tool's query reads
  — and `HistoryView::locate` gives each hit the page the reader returns it
  on. It matches a message's text and not its rendered block: a block begins
  with the speaker's label, which a query for "user" would find in every one.
  `ToolContext::branch_search` is what the reader's list asks before it names
  the search, as the search asks `branch_reader` before it names the reader;
  the refusals that name the calling tool are each tool's own (`Refusals`). A
  sub-agent's context drops the shelf and both flags (`child_spec_with`): the
  tools are withheld from it — spec §9.17.
- **RAG** — smart overlapping chunking (`chunk_text`/`chunk_markdown`, sizes
  configurable via `config.rag`/`ChunkParams`); on retrieval, adjacent chunks
  are stitched together by their verbatim overlap (`stitch_hits`). Commands
  `/rag add|remove|list|rebuild`: add/remove files (background, cancellable
  indexing), view sources (chunk count+date), and reindex. Sources' original
  text is stored in `rag_sources` → `/rag rebuild` re-chunks/re-embeds
  without needing the files on disk (a chunk-size or embedding-model change;
  on a vector-dimensionality change the vector table is recreated, if no
  other profile shares the database). All isolated by profile.
- **Self-model (SelfModel)** — a per-profile "self-model" for the agent
  (description + goals + a model of the interlocutor + narrative) in SQLite;
  mutators write directly through `ctx.storage` (no `ChatEffect`), and the
  orchestrator mixes a snapshot into the system prompt. This is a separate
  cross-cutting mechanism — **covered in detail, with diagrams, in §9**
  (domain model, the read/write cycle, tool semantics, the maintenance
  protocol, auto-reflection, future directions).

---

## 9. Self-model (SelfModel)

**The "self-model"** is a per-profile, persistent representation of the
agent's sense of itself, its goals, and the interlocutor, living **across
chats**. The goal is to give the model **continuity and identity**: so that
in a second chat of the same profile it remembers who its interlocutor is,
what it's working toward, and what it's realized about itself. The mechanism
grew from an idea bank ([docs/self-model.md](history/self-model.md)) through
a shipped probe ([docs/self-model-mvp.md](history/self-model-mvp.md)) and two
rounds of fixes based on live testing on Opus 4.8 (log in
[docs/journal/self-model.md](journal/self-model.md)).

Key architectural stance: **the self-model is per-profile data in SQLite
(like notes/RAG), not `Chat` state.** So mutator tools write it **directly**
through `ctx.storage` (not via `ChatEffect`), and the "sole owner of `Chat`"
invariant (§11) isn't affected — there are no new `ChatEffect` variants. The
whole group is **optional** (off by default).

### 9.1 Domain model (`entities/self_model.rs`)

```mermaid
classDiagram
    class SelfModel {
        Uuid profile_id
        u64 version
        String summary
        Vec~Goal~ goals
        UserModel user_model
        Vec~NarrativeSegment~ narrative
        +render_for_prompt() compact
        +render_full() detailed
        +match_goal() resolver
        +match_insight() resolver
    }
    class Goal {
        Uuid id
        String description
        GoalStatus status
        Option~DateTime~ closed_at
    }
    class GoalStatus {
        <<enum>>
        Active
        Completed
        Abandoned
    }
    class UserModel {
        Vec~String~ perceived_traits
        Vec~String~ current_interests
        String relationship_dynamic
        +add_traits() merge
        +remove_traits() merge
    }
    class NarrativeSegment {
        Uuid id
        String text
        DateTime created_at
    }
    SelfModel "1" *-- "0..*" Goal
    SelfModel "1" *-- "1" UserModel
    SelfModel "1" *-- "0..*" NarrativeSegment
    Goal --> GoalStatus
```

Four organs, each with its own role:

- **`summary`** — free-form "about me" text: a coherent self-description
  (who I am, what I value, how I behave). Edited by **integration** (refined),
  not overwritten from scratch.
- **`goals`** — long-term intentions with a **lifecycle** (`Active` →
  `Completed`/`Abandoned`). Closed goals are **not deleted** — kept as a
  "scar" of what was achieved/abandoned and shown in the full read.
- **`user_model`** — a stable, integrated model of the interlocutor:
  `perceived_traits`/`current_interests` (lists, edited by **merge**:
  add/remove with dedup) + `relationship_dynamic` (free text; **replacing a
  non-empty** dynamic is a significant revision, prompting a `note` scar,
  like removing traits). This is a **snapshot of current conclusions**, not a
  mood diary. It's also mixed into **impersonation** (`Ctrl+U`,
  `UserModel::render_for_impersonation`): the agent writes a reply *on behalf
  of* the human, and this is literally a model of that human — the same
  opt-in gate (`get_self_model`).
- **`narrative`** — a "biography of self over time": short insights/
  observations (including noticed contradictions and **revision scars** — in
  prose). It's the observations, not structured fields, that hold "what
  changed and why". **Observations moved into notes** (the `@self` tag, Tier
  1 [narrative-as-notes.md](history/narrative-as-notes.md)): the `narrative`
  field in the blob is kept only for one-time backfill and reconstructing the
  `F3` snapshot; writing/reading goes through notes (embeddings, duplicate
  gates, supersession, "sleep").

**Two render modes** (an important distinction found via live testing): both
take observations as a `recent: &[NarrativeSegment]` parameter (the caller
prepares self-notes via `notes::self_notes_recent`; the render is no longer
pure with respect to the narrative).

- `render_for_prompt(cap, n, now, recent)` — **compact, truncated** (per
  `prompt_cap`), active goals only, `n` picked observations. For **passive
  injection** into the system prompt (saving context window). **Per-section
  budgets** (spec §17.4): shares of the cap (40/20/20/20) with unused room
  carried forward; lists keep whole items (`fit_parts`). The observations come
  last: their room is what the cap leaves of the text as rendered, so they pay
  for every label, and `fit_observations` shares it among the picks by
  water-filling (`water_fill`), each cut at a word boundary, fewer picks under
  160 characters a share. A final character cut of the whole block
  (`truncate_chars`) is a backstop that the observations never reach.
- `render_full(now, recent)` — **untruncated**: goals with a short `#id` and
  status (+ recently closed ones), all observations with a **full** id
  (observations are notes; `note_revise`/`note_supersede` rewrites/supersedes
  them by full id). For **tool reads** (`get_self_model`/`reflect`). The
  **edit echo** (`update_self_model`/`update_user_model`) does **not** use
  the full render — it's delta-compact (stage 4, §9.4 below).

**`summary` is a snapshot, not a chronicle** (summary-as-snapshot,
[docs/history/summary-as-snapshot.md](history/summary-as-snapshot.md)):
`summary` is kept a compact working snapshot ("who I am, what I value, how I
work"), while event-driven conclusions ("what I realized and when") go into
observations via `add_insight` **even the durable ones** — there they're
protected by duplicate gates, the graph, and relevance-based injection.
Discipline comes from **soft size gates** (`SelfModel::summary_fill_hint(target)`,
threshold `SelfModelSettings.summary_target_chars`, default 1000): once it
grows too large, a "shrink me, move event-driven content into observations"
hint shows up on read (`render_self_read`), in injection (a data-aware note
appended to the maintenance protocol), and in the edit echo (a size line). A
gate, not a cap — data isn't truncated; the decision to shrink is left to the
model. The routing axis in `POLICY_CORE` is "state → `summary`, event
conclusion → `add_insight`" (§9.5).

Both modes show **age labels** (`age_label(at, now)`, day-granularity:
today/yesterday/N days/weeks/months/years) on goals (closed ones from
`Goal.closed_at`) and observations. The narrative's FIFO cap is gone
(observations are notes now, no blob growth); the closed-goals cap remains —
folding the oldest into a scar observation "[goal archive] …"
(`fold_closed_goals` returns the scars, the caller writes them as @self
notes; `SelfModelSettings.max_closed_goals`).

**Short `#id`s** (`short_hex` = the first 6 hex chars of the UUID) and a
shared resolver, `resolve_handle` (behind `match_goal`/`match_insight`:
accepts an `#id` prefix or a full UUID, catches ambiguity) — low friction for
the model: it doesn't need to copy 36-character UUIDs.

### 9.2 Storage (`shared/storage/db.rs`)

One table, a JSON blob for the whole model:

```sql
CREATE TABLE IF NOT EXISTS self_models (
    profile_id TEXT PRIMARY KEY,   -- isolated by profile (like notes/RAG)
    data       TEXT NOT NULL,      -- serde JSON of the whole SelfModel
    version    INTEGER NOT NULL,   -- incremented on upsert (counted by storage)
    updated_at TEXT NOT NULL
);
```

`self_model_get(profile_id)` / `self_model_upsert(&model, &author)` (INSERT OR
REPLACE, `version`+1). **No migrations:** the model is a JSON blob + `#[serde(default)]`
on new fields, so shape evolution (new fields/tools) reads old records
without migration — the storage shape hasn't changed at any tier.

**Its history** (spec §17.9) is a second table, one row per write:

```sql
CREATE TABLE IF NOT EXISTS self_model_versions (
    rowid      INTEGER PRIMARY KEY,  -- insertion order, kept across VACUUM
    profile_id TEXT NOT NULL,
    version    INTEGER NOT NULL,     -- the model's version this row is
    data       TEXT NOT NULL,        -- the model as written
    written_at TEXT NOT NULL,
    author     TEXT NOT NULL,        -- turn | background | person | app | unknown
    model      TEXT, mode TEXT, chat_id TEXT  -- when a model wrote it
);
```

Every writer names its author (`entities::self_model_history::VersionAuthor`): the
tools take it from the turn (`ToolContext::self_model_author` — the model name, the
engine mode, the chat, and `silent_lane` for a reflection), the `F3` edit is the
person's, the narrative drain the app's. `self_model_upsert_conn` writes the model and
its row in one savepoint, and first records the model it replaces as `unknown` when
that one has no row — a version from before the history, or from an older build.
`self_model_history(pid)` reads them oldest first (ending at the stored model when it
is newer than the last row); `self_model_delete(pid)` drops the model and its rows —
what clearing it means. `db::timeline` reads the same rows (and the observations and
`llm_history`) read-only, for `mindfork stats --self-model`, as stored.

### 9.3 The read ↔ write cycle per turn

```mermaid
flowchart TB
    subgraph READ["Read — passive, every turn"]
        SNAP["start_generation:<br/>self_model_get(profile_id) → a snapshot into ToolContext"]
        INJ["inject_self_model:<br/>render_for_prompt (compact) + the maintenance protocol"]
        SYS["the turn's system prompt"]
        SNAP --> INJ --> SYS
    end
    subgraph WRITE["Write — active, via tools"]
        RD["get_self_model / reflect (read)"]
        WR["update_self_model / update_user_model<br/>add_insight / consolidate_narrative (write)"]
    end
    DB[("self_models (SQLite)<br/>isolated by profile_id")]
    SYS -.->|"the agent sees itself, decides to call"| RD
    SYS -.-> WR
    WR -->|"write directly via ctx.storage"| DB
    DB -.->|"the next turn re-reads"| SNAP
    DB -.->|"a mutator re-reads the latest mid-turn"| RD
```

Two independent access paths:

- **Reading — passive, every turn.** The self-model is mixed **compactly**
  into the `system` prompt via `generation::inject_self_model` — but only if
  the profile has **enabled** `get_self_model` (an opt-in gate). This way the
  agent "sees itself" on every turn without an explicit tool call.
  Observations (self-notes) go into the prompt **by relevance to the chat's
  opening** (`request::observation_query`: the first user message with text,
  or the summary while one is in force; embed it → find close observations)
  **plus a guarantee of the most recent one** — an old but on-topic observation
  surfaces in a chat on its topic (Tier 2,
  [narrative-as-notes.md](history/narrative-as-notes.md)):
  `notes::self_notes_relevant` (the `@self` notes ranked alone, with their
  cosines) + `blend_self_notes` → `injection_recent`. When the lead is under
  `notes::OBSERVATION_LEAD_FLOOR` (0.50, read through `similarity_scale()`), or
  there is no embedder or no query, the chat takes the latest observations
  instead; `injection_recent` returns which (`ObservationPick`), and
  `render_for_prompt` heads the section with it. The opening, not the
  latest message: the block ends `system`, so a pick that moved with each
  message broke the provider's prefix cache on most turns
  ([prompt-caching.md](research/prompt-caching.md) §2.2, F1 (e1)). Injection **happens
  inside the generation's async task** (`spawn_generation`, not the sync
  `start_generation`) — relevance requires async embedding, and the command
  handler is synchronous.
- **Writing — active, via tools.** Mutators write directly into
  `self_models` under `ctx.profile_id`. The `ToolContext` snapshot may
  intentionally go stale within a turn (as with notes) — mutators re-read the
  latest from the DB, and the next turn picks up a fresh snapshot.

**Writes are atomic** (`Db::self_model_update(profile_id, |m| -> bool)`):
read-modify-write under a **single** connection mutex hold. This closes a
load-modify-write race between three concurrent writers — the turn's tools,
**background auto-reflection** (§9.6, runs concurrently with the user), and a
manual `F3` edit; otherwise reflection could write its own version over a
just-saved `F3` edit. The public `get`/`upsert` delegate to private `*_conn`
helpers; the `mutate` closure can't call `Db` methods (a non-reentrant
`Mutex` → deadlock) — it's a pure value edit.

**Prefix-cache trade-off (deliberate).** The self-model injection lives at
the start of the `system` prompt, so every model update changes the next
turn's `system` and the local `llama-server` reprocesses the context from
scratch. This is an **accepted cost** for the mechanism's capabilities
(decision 2026-07-03): we don't move the block to the end of history to
preserve the cache. Mitigation: age labels in the render have **day
granularity** (`age_label`), so the mere passage of time doesn't perturb the
prompt more than once a day — invalidation happens only on real model edits.

### 9.4 Tools and their semantics

Six tools (all **optional**: in `all_tool_ids`, not in `default_tool_ids`;
DB-only → pass `effective_tool_ids` through `_ => true`; toggled per
profile). Their semantics aren't "CRUD over fields" but **two derived
principles**: *integration instead of accumulation* (from notes
connectivity) and *a current snapshot + a scar in the narrative*.

| Tool | Role | Key semantics |
|---|---|---|
| `get_self_model` | read | `render_full` + a "Observation links" block (`render_self_read`) — the whole model, goals with `#id`, observations with a full id, **observation graph edges** (Tier 2), no truncation; when `summary` has grown too large — a hint to shrink it (the size gate, §9.1) |
| `reflect` | read + rubric | the current model (+ links) + a **self-consolidation overview** (similar pairs / `contradicts` / unlinked, once there are ≥2 observations) + questions (manage goals by `#id`, merge, consolidate observations via note_revise/supersede, **link related observations via note_link**, **has the description grown too large** — event-driven content into observations) |
| `update_self_model` | description + goals | `summary` — **integrate and shrink** (a snapshot, not a chronicle — §9.1); goals — lifecycle by `#id` (complete/abandon), not just add. **The echo is deltas** (stage 4): a summary size line + added/closed goals with `#id` + a count of folded ones, no full `render_full` |
| `update_user_model` | interlocutor | lists — **merge** (add_/remove_, dedup); `note` → a **scar** as an @self note; a reminder is issued when removing traits **or replacing a non-empty dynamic** without a `note`; **related-trait gate** (Tier 2/C): a topically close trait already exists → shown, the model decides "a duplicate (merge)" or "a contradiction (add_insight)"; traits embedded on the fly, threshold 0.72 — a position in the reference (bge-m3) scale, read through `Db::similarity_scale()` so it follows the active model (spec §9.3.4) — mirroring the `add_insight` gate. **The echo is deltas** (stage 4): compact final lists + a scar confirmation, no full `render_full` |
| `add_insight` | observation | `create_note(@self)` + a **gate** (observations at or above `WRITE_GATE_SIMILARITY` 0.70 — the `note_save` gate's threshold, in the reference scale — shown after the write → the repeat is already recorded, so it is merged with the one it repeats via `note_merge`; rewriting the old one beside it would leave both; notes as close are listed apart — an observation that only restates one is merged into it, as a note) |

Observation notes are consolidated by **note tools** (`note_revise`/
`note_supersede`/`note_merge` — supersession with a scar); the former
`consolidate_narrative` was removed (Tier 1,
[narrative-as-notes.md](history/narrative-as-notes.md)). **A graph over
observations** (Tier 2): `note_link`/`note_neighbors` link related
observations (`contradicts`/`refines`/`relates`); links are shown in
`get_self_model`/`reflect` (`self_related_block`). **Cross-organ links**
(Tier 3, Path 1): a "self" observation can be linked to a user note "about
the interlocutor" — such an edge is **shown** in the self-model read
(`[note]`) and in `note_recall` (`[self]`); auto-reflection is given
`note_link`/`note_neighbors` + `note_recall` (note ids) for cross-linking
(`REFLECT_TOOL_IDS`). **Linking to RAG** (Tier 3, Path 3):
`note_cite_source(note_id, source)` binds a note/observation to a
knowledge-base source (by the source's **name** — stable across
`/rag rebuild`); bidirectional — `note_recall`/`get_self_model` show "Source
links", `rag_search` shows "Notes citing these sources".

**Self-consolidation overview** (Tier 3, deferred in Tier 2 until the value
of linking was confirmed — GO):
`notes::build_self_consolidation_overview(storage, profile_id)` — a pure DB
read over **only** `@self` observations (mirroring
`build_consolidation_overview` for user notes): similar pairs (duplicates by
cosine ≥ `CONSOLIDATE_SIMILARITY`), `contradicts` links among observations,
unlinked observations; `None` when there are < 2 observations. Mixed into
`reflect` (between the model and the rubric) and into the auto-reflection
digest — the self-memory "sleep" gets **concrete data**, not just a rubric;
`reflect_system_message` nudges merging similar pairs, checking
`contradicts`, and linking unlinked ones. Isolated by `profile_id`, no
migrations.

Why it's built this way (lessons from live testing, see
[docs/journal/self-model.md](journal/self-model.md)):

- **`get_self_model` doesn't truncate** — it used to return the same compact
  injection with a "…", and the model would complain about the "…".
- **Goals are tracked by `#id`** — ids used to not be shown anywhere, and the
  model was physically unable to close a goal (write-once → "filled it in
  once and forgot").
- **`update_user_model` merges** — it used to replace lists wholesale, and
  "mood" would overwrite what had accumulated ("kindest" ↔ "merciless").
- **The scar lives in the narrative, not on the trait** — traits are flat (a
  current snapshot), while the "biography of change" (what/why) lives in the
  narrative; a `note` on removing/replacing a trait leaves a trace,
  `remove_*` without a `note` gets a reminder.
- **Consolidation** cures the mirror-image disease of accumulation — bloat/
  drift: durable content rises into `summary`/traits, raw duplicates are
  folded. Mirrors `note_merge`/`consolidate_notes`, but **without a graph**
  (the narrative is like self-directed notes).

The goal lifecycle — a "scar" in the self-model's internal idiom (closed
ones are kept):

```mermaid
stateDiagram-v2
    [*] --> Active: add_goals
    Active --> Completed: complete_goals by id
    Active --> Abandoned: abandon_goals by id
    Completed --> Active: reactivation (F3 edit)
    note right of Completed
        Closed goals are NOT deleted —
        visible in render_full (the lifecycle)
    end note
```

### 9.5 Maintenance protocol and predictability regardless of persona

A live-testing observation: spontaneous use of SelfModel tools **depends on
the profile's persona** (a kind, self-aware one — overuses it and flatters;
an "experimental AI" one — underuses it without reminders). Two levers
decouple behavior from the persona:

1. **A persona-neutral "maintenance protocol"** (`self_model::maintenance_protocol(loc, routes)`)
   is mixed into the system prompt **on top of** the profile's persona: when
   to record changes, "the fleeting goes into observations", and the key
   **"accuracy matters more than agreeableness"** (a direct counter-measure
   against a kind persona's flattery). A toggle,
   `config.self_model.maintenance_protocol` (default **on**); mixed in even
   for an empty model (bootstrapping the first entry).
2. **Background auto-reflection** (§9.6) — a deterministic writing path that
   doesn't depend on the model remembering to call the tool on its own.

**A single source of truth for the rules** (refinement stage 6): the wording
of the maintenance protocol and the auto-reflection system message are both
assembled from a single constant, `self_model::POLICY_CORE` (they used to be
duplicated and had already drifted slightly apart). `maintenance_protocol()`
= `POLICY_CORE` framed as "you maintain yourself";
`reflection::reflect_system_message()` = a reflection preamble +
`POLICY_CORE` + an explanation of behavioral signals. The interactive
`reflect` tool's rubric is deliberately **not** built from this — it's a
different genre (questions, not an imperative), but covers the same topics.

**The material-routing axis** (summary-as-snapshot, §9.1): `POLICY_CORE`
splits along **"state → `summary`, event conclusion → `add_insight`"**, not
"durable/fleeting". `summary` is a compact snapshot (who I am, what I value,
how I work); on edit, "integrate **and SHRINK**" + "read it in full before
editing (it's truncated in the prompt)"; event-driven conclusions ("what I
realized and when", answered questions, contradictions) go into observations
**even the durable ones** (there they're protected by duplicate gates, the
graph, relevance-based injection — material is retrievable by topic, and the
description doesn't bloat). This fixed the root cause of the bloat: a
durable insight used to legitimately settle as a paragraph in `summary`,
following the letter of the old rule.

**The subject axis** ([memory-routing.md](history/memory-routing.md)): an observation
is memory about the companion **itself**; a fact about the interlocutor or
their world — what would still be true if the companion did not exist — is a
**note**, even when it arrives as news. The old wording ("event-driven
conclusions, even if stable → `add_insight`", the interlocutor in
`add_insight`'s description, `note_save` named nowhere) sent most such facts
to observations: 7 of 10 on a live profile, 16 of 18 for Gemma 4 31B in the
routing probe. `POLICY_CORE` now says only what an observation is not, since
it is also the background passes' rules and they do not offer `note_save`;
the route (`selfmodel.policy_notes` → `note_save`, `selfmodel.policy_recall`
→ `note_recall`) is appended to the turn's protocol by
`maintenance_protocol(loc, NoteRoutes)` only for the tools the request offers
(`NoteRoutes::offered(&request.tools)`). The write gates look across kinds
(`GateHits { same, other }`, each list capped on its own) and a merge that
includes a regular note is a regular note, so a fact found filed as an
observation is folded into its note rather than the note into the self-model.

### 9.6 Auto-reflection (a background mini agentic loop)

```mermaid
sequenceDiagram
    participant ORCH as Orchestrator (handle_done)
    participant TASK as Background reflection task
    participant LLM as Engine
    participant DB as self_models (SQLite)
    Note over ORCH: every N replies (auto_reflect_every ≥ 1)<br/>gates: profile enabled the self-model, server Ready, one at a time
    ORCH->>TASK: spawn(conversation digest + REFLECT_SYSTEM_MESSAGE)
    loop up to REFLECT_MAX_ROUNDS=6 rounds, 120s timeout
        TASK->>LLM: chat_stream(tools = SelfModel)
        LLM-->>TASK: ToolCall(update_self_model / … / consolidate_narrative)
        TASK->>DB: the tool writes directly
    end
    TASK-->>ORCH: bg_done (kind, outcome) → handle_bg_done clears the "running" flag
    Note over ORCH,DB: the chat/feed are NOT touched — reflection is silent
```

`orchestrator/reflection.rs`: every `config.self_model.auto_reflect_every`
assistant replies (0 = **off by default** — background calls to a cloud API
cost tokens), a background task asks the model to review the recent
conversation (a conversation digest) **itself** and update the self-model.
Unlike auto-titling (a single-turn request with no tools), this is a **mini
agentic loop**: the model is given SelfModel tools (`REFLECT_TOOL_IDS`,
including `consolidate_narrative`), and the loop **executes** its calls,
which write into `Storage`. The chat/feed are **not touched** — reflection is
silent. Gates: the profile has enabled the self-model tools, the server is
`Ready`, only one reflection at a time, there's enough conversation.

The mini agentic loop's body itself (stream → call accumulator → execution →
round) is **shared** between reflection and note auto-consolidation:
`tool_loop::spawn_silent_loop` (`orchestrator/tool_loop.rs`, refinement stage
6). It used to be duplicated verbatim across two modules; now both build a
`SilentLoop { backend, request, allowed, max_rounds, timeout, label,
done_tx, … }` and differ only in parameters (the tool set, limits, log
label) and the system message. The cadence predicate `tool_loop::due` is
also shared. Every round of `run_rounds` streams under the session budget's
**silent lane** (`ctx.sessions`, `background::lane_label(kind)`): priced
like a turn's round — the estimate, floored by the previous round's exact
`usage`, plus the cap — with the reservation dropped before the round's
tools run, and a wait cancelled (the app is quitting) ending the task
quietly, `Ok` with nothing run (docs/research/silent-tasks-budget.md §4.2).
A round **displaced** by an interactive stream (`Streamed::Displaced`:
the stream ended `Cancelled` on the reservation's child token while the
task's own token did not) is made again with the same request, up to
`SILENT_YIELDS_MAX` times; the task's `timeout` is a clock over its
streaming and tools (`stream_round`, `run_tools`), not over its waits
(docs/research/silent-preemption.md §4.4–§4.5). A stream ended `Cancelled`
on the task's own token, or a wait cancelled, is `RoundsEnd::Cancelled {
wrote }` — whether any call of the task changed the profile's stored
memory by then, the tools' own reports (`ToolOutcome.wrote`) ORed per
round by `run_tools` into `ToolsReport` (beside the round's largest
`ToolOutcome.prefill`, page-summary-usage §3.2), an `Err` counting as a
write — →
`BgOutcome::Cancelled { consumed: wrote }` (docs/research/stop-silent-task.md
§3.3; the flag decides whether the landing gives the task's window back,
docs/research/stop-refunds-window.md §3.2, docs/research/acted-by-effect.md
§3.3). The same fact is kept for a reader outside the loop as a state,
`SilentLoop.acted` (`Acting::{Idle, InTools, Wrote}`): `InTools` is stored
at the line that counts a round — "a round of tools is about to run" — and
the token is checked right after that store, so a loop whose token was
cancelled before its tools ran starts none (the quit reads the state after
cancelling the token; docs/research/quit-refunds-window.md §3.1, §3.3);
after the round `Wrote` if a call reported a write, else back to `Idle`. The main generation loop (§5) was deliberately **not** folded
in — it has UI streaming, control-flow tools, Anthropic thinking signatures,
usage, effects; its complexity doesn't pay off the shared drain.

**Cadence is a watermark, not an in-memory counter** (refinement stage 3,
[refinements.md](history/refinements.md)). `Chat.reflected_upto: Option<usize>`
is a watershed index: how many of the first messages are already covered by
reflection. `reflect_window` counts assistant replies **only within the
window `messages[wm..]`** (the watermark is clamped to history length →
resilient to `Ctrl+R`/`Ctrl+E` truncation), and the digest is built over that
same window — otherwise every cycle would re-read what was already reflected
on and spawn duplicate insights. The watermark (`reflected_upto`/
`reflected_at`, `#[serde(default)]` → no migration, lives with the chat →
survives a restart) only advances **when the task is actually spawned** —
skipping on a gate (server not ready, reflection already running) doesn't
lose the accumulated cycle. `modified_at` is left untouched (reflection
doesn't bump the chat up in the list). Note auto-consolidation (below) stayed
on an in-memory counter, but got the same fix: reset only on actual spawn.

**Behavioral signals about the interlocutor in the digest** (stage 4):
`Ctrl+R` (regeneration = "the reply didn't work") and `Ctrl+E` (taking an
exchange back) park what they cut as a branch under their own `ParkCause`
(ADR 0015; docs/research/chat-branches.md §3.10), and a rewrite round is
archived into `Chat.deleted` under `DeletedCause::Rewrite`.
`behavior_markers(chat, since)` (where `since` = the previous `reflected_at`)
counts, within the window, the tails parked under `Regenerate`/`Takeback`
together with the records the same keys left in `Chat.deleted` before they
parked (a chat written up to 0.27 holds them), and the rewrites; it appends a
"Behavioral signals about the interlocutor: …" block to the digest —
reflection gets **actual behavior**, not just self-descriptions
(regeneration/take-back are attributed to the interlocutor, rewrite — to the
agent's own behavior; archive entries without a `cause` — old ones — aren't
counted). A reply the person **switched back to** is on the line again and has
no record, so it is not counted; a fork and a switch are not signals.

**Background task observability** (stage 5): reflection and consolidation
are silent background tasks, so their failures are easy to miss (a stale
cloud key → the feature "doesn't work" for months). The internal done
channel carries an **outcome** (`Result<(), String>`); the orchestrator
counts consecutive failures and at the threshold
(`BACKGROUND_FAILURE_ALERT=3`) emits `AppEvent::Error` **once**, then stays
quiet until the first success (reset) — observability without spam; errors
are logged at `warn` level with `profile_id`. While a task is running,
`BackgroundTask{active}` draws a quiet indicator in the status bar
("✻ reflecting"/"✻ notes sleeping"). After a **successful** reflection —
`SelfModelChanged` (an open `F3` re-requests the snapshot; §9.7); the same
from `handle_done` if the model edited itself with its own tools mid-turn
(detected via `self_model::is_self_model_tool`).

### 9.7 UI: view and edit (`F3`)

The "Self-model" screen (`screens/self_model.rs`, `ActiveScreen::SelfModel`,
see §10) — viewing and **manual editing** of the description/goals/
interlocutor/narrative. The orchestrator owns the data, so `F3` doesn't open
the screen right away: `OpenSelfModel` → `AppCommand::RequestSelfModel` → a
reply `AppEvent::SelfModelView` (the active profile's model snapshot).
Edits: `SelfModelIntent::Edit` → `AppCommand::UpdateSelfModel` → the
orchestrator applies it (`SelfModel::apply_edit`), saves, and
**re-emits** `SelfModelView` (an open screen updates in place). Manual list
edits replace them wholesale — there's a human there (unlike the tools'
merge semantics). When the model changes **outside** this screen (background
reflection, tools mid-turn), a lightweight `SelfModelChanged` arrives — if
the `F3` screen is open, runtime sends `RequestSelfModel` and updates it with
a fresh snapshot; when the screen is closed, the signal is ignored (it
doesn't open the screen, unlike `SelfModelView`). Sizes/injection/protocol/
auto-reflection are fields of the "Self-model" group in the **"Memory"**
settings section (`Sm*`, `catalog::memory_fields`).
**The history** (`H`, spec §17.9) is a view inside the same screen
(`screens/self_model/history.rs`): `SelfModelIntent::History` →
`AppCommand::RequestSelfModelHistory` → `AppEvent::SelfModelHistory` with a
`SelfModelHistoryView` — the versions, the titles of the chats they name, the profile's
`llm_history` — which opens it on an open `F3` only. The comparison of two versions is
the entity's (`self_model_history::changes`); a `SelfModelChanged` refreshes a
standing history as well as the fields. Read-only: nothing is restored from it.
The observation list's **direction** is a display rule of the screen alone
(`entities::self_model::order_narrative`, by each row's own `created_at`, newest
first by default): `interface.self_model_note_order` is read once at open, out of
`ChatScreen`'s settings snapshot — `ActiveScreen` holds a single overlay, so it
cannot change while `F3` stands. The snapshot's own order (`note_list`,
`updated_at`-descending) is what caps the list by recency, not what it is read in.

### 9.8 Invariants

- **The sole owner of `Chat` is unaffected:** mutators write per-profile
  data directly through `storage`, `ChatEffect` isn't involved.
- **Isolated by `profile_id`** — like notes/RAG (a table PK).
- **No migrations** — a JSON blob + `#[serde(default)]`.
- **Every write is a version** — the model and its history row land in one
  savepoint, with the author the writer names; no writer bypasses
  `self_model_upsert_conn`, so the history cannot miss a write of this build.
- **Opt-in** — the whole group is off by default; injection and
  auto-reflection are gated by `get_self_model` being enabled in the
  profile.
- **A mid-turn snapshot can go stale** — the DB is the source of truth; a
  mutator re-reads the latest, the next turn picks up a fresh snapshot.

### 9.9 Future directions

```mermaid
flowchart LR
    Y1["Tier 1 (probe)<br/>entity + 5 tools + injection<br/>summary / goals / user_model / narrative"]
    Y2["Tier 2 (based on live testing)<br/>render_full + goal #id + merge user_model<br/>maintenance protocol + revision scar + consolidate_narrative"]
    F1["Timer-based auto-consolidation<br/>(like notes.auto_consolidate_every)"]
    F2["Unification: narrative → notes (@self)<br/>Tier 1 done; next ↔ RAG"]
    F3["Structured traits with a lifecycle<br/>(if needed; requires a migration)"]
    Y1 --> Y2
    Y2 --> F1
    Y2 --> F2
    Y2 -.->|rejected for now| F3
```

Two philosophies the mechanism stands on, and that set its direction:

- **Integration instead of accumulation** (related to
  [notes-connectivity](history/notes-connectivity.md)): both overwriting
  (loses the past) and pure accumulation (bloat/drift) are diseases; the
  answer is merge + scar + consolidation.
- **A current snapshot + a scar biography:** structured fields = a working
  snapshot of conclusions; the narrative = a biography that remembers what
  changed.

Near-term decision points (deliberately deferred):

- **Timer-based auto-consolidation of the self-model** — like
  `notes.auto_consolidate_every`: a deterministic "sleep" that folds bloat
  without an explicit call. Right now consolidation is manual / via
  auto-reflection — the latter already gets a **self-consolidation
  overview** (`build_self_consolidation_overview`: similar pairs /
  `contradicts` / unlinked), so "sleep" already has concrete data to work
  with; there's no separate timer yet.
- **Unifying the memory organs** — the narrative used to be a **second,
  weaker copy of notes** (append-only, a FIFO cap, no graph). **Tier 1
  done**: observations moved into `@self` notes
  ([narrative-as-notes.md](history/narrative-as-notes.md)) — gaining
  embeddings, duplicate gates, supersession with a scar, "sleep". **Tier 2
  done** (structure): injecting observations **by relevance** — to the chat's
  opening since 2026-10-18 (`injection_recent`), a **graph** over observations
  (`note_link`/`note_neighbors` + an "Observation links" block, the graph
  smoke test — GO), **semantic gates for related `user_model` traits** (step
  C, threshold 0.72). **Tier 3 done in full** (Paths 1–3, all GO). **Path 1**
  (cross-organ links): self-note ↔ user-note edges are **shown** in results
  with `[self]`/`[note]` markers, and `note_recall` outputs ids
  (addressability); the graph mechanics were already cross-organ, Tier 3
  just removed the filters on the results. **Path 2** (mixed results): the
  `notes.recall_includes_self` toggle (off by default) shows self-notes in
  general `note_recall` results with a `[self]` marker — live testing shows
  no contamination (the model cleanly separates "about self"/"about the
  interlocutor" by the marker). **Path 3** (RAG ↔ notes): a note/observation
  cites a RAG **source** (`note_cite_source`, by the source's name — stable
  across reindexing), and search works through both organs
  (`note_recall`/`get_self_model` → "Source links"; `rag_search` → "Notes
  citing these sources"). The organs remain SEPARATE in storage — linked by
  explicit edges/citations. The "narrative as notes" track is **complete**.
- **Structured traits with a lifecycle** (like goals: `active`/`retired` +
  a reason) — considered and **rejected** in favor of "flat traits + a scar
  in the narrative": a trait's change is, in form, a small story, and prose
  suits it more naturally. Worth revisiting only if there's a need for
  machine traversal of trait history (would require migrating
  `Vec<String>` → `Vec<Trait>`).
- **Deliberately NOT doing** (a leftover from the idea bank): `beliefs` with
  numeric `strength`, `contradictions` with `severity`/detect/resolve —
  these invite meaningless numbers; contradictions live as prose in the
  narrative.

---

## 10. UI: screens, widgets, rendering

`runtime.rs` holds one base `ChatScreen` (feed/generation/input) and an
`ActiveScreen { Chat | ChatList | Settings | SelfModel | Search | Changes | Tasks }` enum — the
screen open on top of the chat. An open list/settings/view gets input and is drawn
instead of the chat; the `OpenChatList`/`OpenSettings` event from the chat
creates them, `Close` (Esc) returns to `Chat`. The chat list keeps its
snapshot current via `AppEvent::ChatList` (`app` applies it both to the chat
and to an open list). **`Search`** (the message-level results, `Ctrl+G` in the
list's content mode) follows the self-model pattern — the orchestrator owns the
index, so the screen is created on the reply `AppEvent::MessageSearchResults`, not
on the key; `Esc` returns to the chat list **with the query restored**, so the
search that got you there isn't thrown away. **Adding a variant is not free:**
`ActiveScreen` has 4 exhaustive match sites that force a compile error and about
nine more that compile silently (`_ =>`/`if let`/`matches!`). Two of those were
real bugs when `Search` was added — the `SelfModelView` arm would have *replaced*
the results with a self-model snapshot, and the `Settings` broadcast would have
left the new screen's theme and UI language frozen — so both are now exhaustive by
variant, which forces the next screen to decide too.

**The help dialog is a runtime overlay** (`widgets/help_dialog.rs` +
`HelpOverlay` beside `active` in `run_loop`; spec §11.7,
[help-hotkeys-context.md](history/help-hotkeys-context.md)). `handle_key_event` routes
`F1` above every screen — none keeps an `F1` arm of its own — and while the
dialog is open its keys, pastes and mouse events belong to it; the chat's
`/help` arrives as `ChatIntent::OpenHelp` and is intercepted at the same
level (`?` used to arrive the same way, from an empty input box only, and was
dropped — spec §11.7). Opened from a non-chat screen it forces the "Shortcuts" tab anchored to
that screen's section ("you are here"); the chat restores the remembered tab.
Each screen owns its `HELP_SECTION` table **next to its key handler**, and the
app composes `HELP_SECTIONS` — the one layer that knows every screen exists;
`help_context` is an exhaustive match, so a new screen must decide its
section, and `help_sections_cover_every_context` closes the loop from the
match to the table. The overlay's open/close counts as a screen switch for the
full-repaint rule (the dialog's keycaps and arrows are the wide-glyph risk
group).

**A screen that asks for a chat stays in front until the chat arrives**
(`screens/awaited_chat.rs`, spec §11.2). Opening a chat is a round trip, and
`run_loop` applies the orchestrator's answer on its **next** pass — after the
frame the key made dirty has been drawn and `event::poll(TICK)` has waited. A
screen that set `active = Chat` on the key therefore drew one whole frame of the
**previous** conversation (a full repaint, since a screen switch primes one)
before the right one. So the three screens a chat is opened from — the chat list
(`Switch`, `OpenFirstMatch`, `NewChat`, `Clone`), the results (`OpenHit`) and the
tasks screen (`OpenRun`/`OpenParent`) — record an `AwaitedChat` on themselves in
`dispatch` and stay the active screen; the `ChatActivated` arm's
`hand_over_to_chat` puts the chat screen in front when the awaited activation
lands — in the same `apply_event` call that hands `activate_chat` its data, so no
frame is drawn between the two — which makes the switch one frame. `AwaitedChat::Chat(id)` matches only its own activation (an unrelated one —
the active chat deleted, a background landing — closes nothing);
`AwaitedChat::Created` is for a chat with no id yet and takes the next one. The
state lives **on the screen**, not beside `active`: closing the screen is then the
end of waiting with nothing to clear. Three things keep the wait from becoming a
trap: the chat **already open** is never waited for (`switch_to` treats it as a
no-op and answers nothing — `leave_list_for` and `dispatch_tasks` hand over on the
key), `ChatListError` ends it (`report_chat_list_error`; the refusal lands in the
list, which is still in front), and every screen clears it at the top of
`handle_key` — `app` sets the wait *after* `handle_key` returns, so the asking key
does not clear its own request. `hand_over_to_chat` is an exhaustive match, like
every site that may replace the active screen.

**Going back from a jump — a one-deep back-stack** (`Back`, a local of
`run_loop` beside `active` rather than a variant of it: it has to survive while
another screen is in front). The two **screens** that are a way back are stashed
by `show_chat` at the moment they give way — on the awaited activation, or on the
key for the already-open chat — never while still in front. Two ways down write it, and they differ only in what
"back" is. `Back::Search` — opening a hit stashes the **live `SearchScreen`**, not
the query, since re-running the search would lose the selection and scroll, which
is exactly what coming back is for. `Back::Link` — following a `chat://`
reference (spec §11.3) stashes only the **origin chat's id**, because a chat is
reopened from storage in full and has no screen state to lose. Either way
`ChatIntent::OpenChatList` consumes it: `Esc` in that chat restores the results
whole (or switches back to the origin), the next `Esc` goes on to the list
as before; a chain of followed references therefore steps back one conversation
and no further. The stash of a reference keeps the **place** the feed was on
(`Back::Link::place`, `ChatScreen::feed_place`), sent back with `Esc` as
`OpenChat { landing: Place }` — the chat's id brings back everything but the
view, which is the screen's. The chat screen learns nothing about searching (FSD: `screens` may not
depend on `app`) — `OpenChatList` already means "go back" from its point of view,
and *where* back is, is app-layer knowledge, resolved in `dispatch`. It is cleared by two rules, one for **leaving** and one for **arriving**. Leaving
runs in **one funnel**, the `ChatActivated` arm of `apply_event`, because that event is
where every chat-opening route ends (the list, `Ctrl+N`, a clone, a jump, restoring
the last chat at startup); enumerating those routes by hand is what would rot
silently as routes are added. The test is a **different** chat: `activate()` also
re-emits for the same chat after a regeneration or `Ctrl+E`, and clearing there
would drop the way back for no reason. Arriving is `AppCommand::works_on_the_open_chat`,
checked in `dispatch` just before the command is sent: a way back is for someone
*looking* at the chat they drilled into, and once they send, regenerate, take back an
exchange, compact or attach a file they have arrived. That predicate is an
**exhaustive match** on `AppCommand` rather than a list of the interesting variants,
so a new command cannot join the enum unclassified — the compiler asks. It is session
state, never persisted.
The status bar's `Esc` hint (`status_bar::EscTarget`) is **derived** from this
stack by a pure function called once per frame in the draw path, not mirrored into
a flag — mirroring would mean writing the same rule at each set/clear site to keep
one word honest, which is how a hint drifts from the key it describes. The label
itself is resolved a step later, by `status_bar::esc_hint_key`, in the key handler's
own order of precedence: a **running turn** wins, because mid-turn `Esc` cancels and
goes nowhere, and only otherwise does the target speak. The one feed that streams
under *no* turn is the open transcript of a background run (`LiveTurn.background`
→ `ChatScreen::background_run` → `StatusModel::background_run`, spec §9.3.2):
there `Esc` navigates though the feed is generating, and the corner block gains
its one conditional hint, `F6` — the stop key — for exactly as long as the run
streams. Generation is deliberately
not a fourth `EscTarget` — this stack could never produce it — so the widget reads
both halves off the one `StatusModel` the generation chip and the input box's title
are drawn from, and the three cannot disagree within a frame.

**The notes screen** (`screens/notes.rs`, `ActiveScreen::Notes`, `/notes`; spec
§11.11) opens the tasks screen's way — at once, waiting, with
`AppCommand::RequestNotes` — and for its own reason: the snapshot's second half,
what this conversation's prompt carries, is picked the way a turn picks it, by
embedding the opening (`notes_view::shown_in_prompt` calls `notes_for_prompt` and
`generation::injection_recent` with the turn's own switches, query and memory
cut), so `orchestrator/notes_view.rs` sends the `NotesView` from a task. Edits
(`AppCommand::EditNote` — text, tags, delete) are applied there and answered with
a fresh snapshot; a text edit is re-embedded before the picks are made. The
`NotesView` arm of `apply_event` only refreshes an open notes screen, and the
screen-replacing matches leave it alone. An edit never reaches an `@self` note:
the handler checks the stored note, not the screen.

**The companion's follow-ups** (spec §9.3.6, docs/research/companion-platform.md
C4 (a)). `followup_plan` writes a row to `followups` during a turn; nothing tells
the orchestrator — `handle_done` ends every turn with `after_turn_followups`, which
re-reads the pending rows and keeps `followup_next`, the earliest moment one may be
delivered under its profile's quiet hours and day's cap (`features::followups::
deliverable_at`). The loop's `select!` has a branch for it beside the save queue's,
sleeping until then but never more than a minute (the wall clock, not the
monotonic one, decides). A delivery closes the row first (`followup_close`, once —
a cancel in the same instant wins), then pushes a `Message::followup_notice` — a
task notification with `followup` set — marks a conversation not in view unread,
and wakes the open one (`maybe_wake_followup`: idle, the last row a follow-up's
notice, the engine ready), the same check `switch_to`, `handle_chat_status` and the
turn's end make. `request::api_messages` adds the silence clause to a follow-up
notice that stands alone, never storing it; `handle_done` drops a woken turn's
`<silent>` (`GenResult.woken`) and, when nothing else landed, the notices it
answered. A take-back cancels the conversation's follow-ups created at or after
its last remaining row; `DeleteChat` and a profile's deletion cancel all of theirs.
The tasks screen lists the pending ones from `task_list` (`TaskList.followups`).

**Notifications** (spec §11.12, C5 (a)). The runtime turns on the terminal's focus
reports and passes each to the orchestrator (`AppCommand::TerminalFocus`, kept in
`Orchestrator.focused`, `None` until the terminal says). `handle_done` reads a woken
turn's reply text before its rows move into the chat and, once landed, calls
`notify_unasked(.., Reply)`; `deliver_due_followups` calls it with `Waiting` for
every conversation it touched that is not the open one. The profile's
`companion.notify` decides whether anything is sent; a reply is skipped only when
the terminal reported focus and its conversation is the open one. The terminal's
half is bytes the orchestrator builds (`shared::notify::sequence`, wrapped for tmux
by the environment's `TMUX`) and the runtime writes between frames
(`AppEvent::TerminalAttention`); the ntfy half is a `POST` from a spawned task with
the token read from the machine entry (`SecretKey::NtfyToken`), a failure told once
a session (`Orchestrator.ntfy_failed_noted`).

**The tasks screen** (`screens/tasks.rs`, `ActiveScreen::Tasks`, `F7`/`/tasks`;
spec §11.10, [research/tasks-screen.md](research/tasks-screen.md)) is the round
trip the changes screen is, with one difference that decides its shape: its
snapshot (`AppEvent::TaskList`) is also sent **unasked** — on every
`emit_chat_list` (the rows are a projection of the same two sources, the chats'
records and the run mirrors), on a run's position step and on a silent task's
begin/done — so an event can never be allowed to *open* it, or a run ending
would steal whatever screen the user was reading (the trap stage 2 of the
search track recorded). The key opens the screen at once, waiting, and sends
`AppCommand::RequestTasks`; `apply_event`'s `TaskList` arm refreshes an open
screen, or the one stashed behind a chat, and nothing else; the two exhaustive
screen-replacing matches (`show_self_model`, `show_changes`) list `Tasks` among
the screens they leave alone. The snapshot is built in `orchestrator/tasks.rs`:
the background seats and the turn's children from their mirrors —
`InflightChild.position` holds the `TurnProgress::ChildProgress` step that
`report_progress`/`dialogue_chip` now send beside the status-bar chip, and a
seat's *running* is `BackgroundRun::is_out`, the status bar's own predicate —
everything else from `Chat::children()`; running first, then landed, the landed
half capped at `TASK_LANDED_CAP` with a count. `Back::Tasks` is the third way
down: `Enter`/`P` stash the screen whole and switch chats through the ordinary
route, `ChatIntent::OpenChatList` restores it and re-requests the rows,
`EscTarget::Tasks` words the bar's hint. `spinner_frame_needed` repaints it once
a second while a run is out or a silent task runs (`TasksScreen::needs_repaint`)
— and in the latter case the loop re-sends `RequestTasks` on that tick, since a
task's *waiting* state (`AppTask::waiting`: the snapshot compares
`SessionBudget::silent_streaming` against `background::lane_label`) flips
inside the task — and never when the list is all landed and idle. A silent task's name is
`BackgroundKind::label_key` on the enum itself, read by this screen's rows and
by the `/tasks stop` note alike, so the two surfaces cannot call one task two
things. The run-state words the chat list and this screen share
live in one place (`chat_list::run_state_key`), as does the Paragraph-drawn
lists' scroll rule (`shared::ui::keep_visible`, the changes screen's, now with
two callers).

**Exporting a conversation** (`features/export_command.rs` +
`chat_export::{export_filename, to_import_json}`, spec §11.7). `/export` parses
to a `(format, path?)` pair; the orchestrator writes the file, because it owns
`Chat` *and* the disk and the answer is a path rather than content — unlike
`CopyChat`, which hands text back to the UI. Markdown reuses
`format_conversation` unchanged (one formatter for the clipboard and the file).
That formatter writes one block per bubble the feed draws (`entities::chat::visible_rows`,
the chat card's count), so an agentic reply's rounds copy under one label;
`format_range` takes the first or last N of them for `/copy first|last N`, without the
title (docs/research/block-fold-and-partial-copy.md §3.6);
JSON is a `mindfork-import` v1 document with explicit ids, so `features::import`
reads an export back onto the same chat — a round trip pinned by a test that
parses the export with the app's own importer.

**Copying has two halves** (`shared/osc52.rs` + `app/runtime/clipboard.rs`, spec
§11.7). `copy_text` is the single funnel both routes already used — the
selection (`handle_key_event`) and the whole conversation (`deliver_clipboard`) —
and it now writes the local clipboard (`arboard`) *and*, per
`interface.clipboard_osc52` and the session, an OSC 52 sequence to stdout. The
decision (`plan_terminal`: skip / too large / send) is split from the two side
effects so the rule is testable without a clipboard or a terminal — a mutation of
the ceiling check survived every test while it lived inside the executing
function. `CopyReport { local, terminal }` carries both halves to one `message`,
so the chat feed and the chat list's status area cannot word the same outcome
differently, and the wording never claims an arrival the protocol cannot confirm.
On the chat the outcome is `CopyReport::chip` — the same verdicts in a few words —
shown by `ChatScreen::show_copy_outcome` at the end of the status bar for
`COPY_CHIP_FOR`; the loop drops it with `expire_copy_chip` and draws one frame
then (docs/research/mouse-always-captured.md F10). The chat list keeps `message`.
**Every field copies** (research §5.8): `InputBox::clipboard_key` answers
`Ctrl+C`/`Ctrl+X` with a `Clip` (copy, cut — an edit — or nothing: no selection, a
masked field), each screen lifts the text into its own `…::CopyText` intent, and
`handle_key_event` asks one question of every intent, `AnyIntent::clipboard_text`,
before dispatching — so a field's copy takes `deliver_clipboard` wherever it was
made: `copy_text`, then the chip. A screen without the chat's status bar gets the
chip from `compose_frame`, at the right end of the frame's last row
(`ui::render_copy_chip`) — the chat list too, whose notice line words a whole
conversation's copy (`deliver_clipboard`).

**The input box as a message's editor** (`screens/chat/edit.rs`, spec §11.5,
[research/message-edit.md](research/message-edit.md)). The editing mode is a second
meaning of `self.input`, and it is made by **swapping boxes**, not by a flag every
reader would have to ask: `open_edit` puts a new `InputBox` holding the message's
text in `self.input` and keeps the person's in `MessageEdit::draft`; `close_edit`
swaps it back on `Enter` and `Esc` alike. Every reader that acts on `self.input` —
the suggestions, the emoji, the paste, the mouse, the cursor — so acts on the edit
while the mode is open, without a branch of its own; the readers that send or store
are the ones that ask: `handle_edit_key` (first in `handle_key`, after a modal), the
draft flush (`mark_input_changed` leaves `draft_dirty` alone, `take_dirty_draft`
reads `draft_box()`), `input_is_command`, the clicks on `#N`, a variant and a
`chat://` reference, and the runtime's picture paste (`refused_in_edit`). Their
answers to a held key go to the status bar's chip (`show_copy_outcome`): the feed
stands on the edited message, so a note at its end would not be seen; such a chip is
marked (`CopyChip::of_edit`) and `close_edit` drops it. The title,
the accent border (`RenderOpts.accent`) and the bar's `Esc` hint and hidden hints
(`StatusModel::editing`) are derived from the same `Option<MessageEdit>`.

**Completing a command** (`screens/chat/completion.rs`, spec §11.5,
[research/command-completion.md](research/command-completion.md)). Three layers: the
catalogue (`features/command_catalog.rs`) says what the commands are and, in `classify`,
asks every parser what a line is — one pure list for the box's colour
(`input_is_command`), the spellcheck and the completion, beside the dispatch chain
(`COMMAND_PARSERS`), which clears the box and pushes notes and so cannot be asked;
`features/command_completion.rs` turns a line and a cursor into an `Offer` — rows with
`whole`, a free-text argument, an unknown word; `widgets/command_list.rs` draws it on the
feed's rectangle. The screen keeps only what the person did — `dismissed`, and a moved
highlight with the text it was moved over — and **asks for the offer whenever it needs
it**: it is a function of the box and of what stands before it, and a stored copy would
have to be dropped wherever either changes. `handle_completion_key` sits in `handle_key`
after the modals and the editing mode and before the chords, and answers `None` for what
is not the list's — `Enter` on a whole line among it, so running a command still has one
route, `handle_enter`. The list is not in `popup_needs`: it never raises the minimum
window. `completion_moves` (in `take_full_redraw`, asked before the draw) compares the
rows the list will take with the ones it took, since it covers and uncovers wide glyphs.

**What a command names** is `features/command_values.rs`: a `Kind` per catalogue row that
names something, and `Choices` — the values, whether one is needed, whether a path may
stand beside it. `offer` takes them through the trait `Knows`, so it stays pure. The screen builds
the values it has the things for (`screens/chat/completion_values.rs`) when the offer is
asked for, like the offer itself; the files, the stories and the sources are the
orchestrator's. The loop of the runtime polls `take_values_request` as it polls the draft,
and sends `AppCommand::CommandValues`; `app/orchestrator/command_values.rs` takes what the
loop owns, builds every command's values of that family on the blocking pool and answers
with one event. **A value is checked against the command's own resolver when it is built**
(`chat_inputs::resolve`, `split_save`): its name is written where that name reaches it
alone, its `#N` otherwise, so the list cannot offer a line the command would refuse or
read as something else. Nothing of it is stored; the answer goes when the box holds
another command.

**A path** is `features/command_paths.rs`: a `PathUse` per row that takes one, `split` (the
folder as typed and the name begun in it) and `read`, which lists a folder for what asks —
`PathFor`, a command's row — each entry put through that command's parser, for the same reason
as above. `command_completion` finds where the path stands (`place_of_path`: after the
command's words, after a name typed to its end, or in the place of one) and asks
`Knows::folder`, which answers `Reading` until the folder is here; what of the folder fits is
`TypedPath::rows`, which knows the path and its use and no command, so that a settings field
can ask it too (docs/research/settings-path-completion.md §3.11). `folder_of` is the same
question for the loop, which polls `take_folder_request` and sends `AppCommand::ReadFolder`.
The folder is read on the blocking pool, since a network drive may hold a read for a minute
(`main` gives the pool two seconds on the way out), and `AppEvent::FolderRead` names what
asked and the folder, so a late one is dropped. The loop holds a dirty frame for it up to `FOLDER_WAIT`, polling the keyboard every
`FOLDER_TICK` meanwhile: the list would close and open between two folders otherwise.
`split` refuses a path that names a server on Windows, because opening one authenticates to it.

**A settings field that holds a path** asks the same reader as `PathFor::Field(PathUse)`
(`Gguf`, `Program`, `Config`, `Folder`) — `screens/settings/paths.rs`, the list living in the
editor (`Editor::paths`), so it goes when the editor does. `TypedPath::in_field` follows a
path from the root, `~` or a drive, past the quote it is pasted with, and nothing else; an
empty field asks for the folder `""`, which `read` answers with `places` (Claude's config
folder for the import, `~`, the drives or `/`), and the screen puts the folder of the setting
beside it first. The runtime polls `take_folder_request` on the settings screen too, routes
`FolderRead` by its asker, holds the frame for either screen (`frame_waits_for_folder`), and
reads two keys of one batch as keys while the list is open (`keys_of_batch`). The widget is
the chat's: `command_list::render_in` draws in an area the screen chose — under the strip,
over it, or nowhere (`list_area`). `apply_text` saves a path field through `saved_path`:
trimmed, unquoted, `~` written out (docs/research/settings-path-completion.md §3).

**The mouse on every screen** (research §5.8, spec §11.3). `process_input_batch`
hands a report to `handle_mouse_event`: the help dialog takes the wheel and nothing
else reaches under it; otherwise `ActiveScreen::handle_mouse` gives it to the screen
in front — the chat with its own gesture, the others with the click count of the
chat's one `ClickCounter` (`ChatScreen::count_click`) — and the intent goes through
`run_intent`, the tail the keys share. `ActiveScreen::mouse_tick` drives a field's
autoscroll on any screen. The geometry is the last draw's, recorded where the rows are
drawn: `ListScroll` keeps its area, first row, length and view (`item_at`, `wheel`,
`on_mouse`; one row an item, so `view_h` must be the rows the items really get — the
settings' menu's title takes one); a list drawn line by line keeps a `RowList` of its
items' `RowSpan`s, ids the screen's own, and `RowList::wheel` takes the screen's own
follow rule (`keep_visible`, or `follow_item`, which lets the window stand inside a
selected item taller than itself), so the next draw leaves the window where the wheel
put it. A strip of tabs records a `TabHits` (each tab's columns on its row) where it
is drawn — the settings' subsections, the help's tabs, whose `…` maps to the nearest
hidden tab. A field off the chat has a `FieldGesture` (`widgets/input_box.rs`). Read-only
text — the help's content, an opened note, the diff, a history version — owns a
`shared::cell_selection::CellSelection`: recorded from the drawn buffer right after
the panel is drawn (its rows' symbols, a wide glyph's trailing cell blank), painted
there, and dropped when a draw's rows differ from the last; `Ctrl+C` hands its text up
as the screen's `CopyText` (the help as `HelpKeyOutcome::Copy`), and the chip is drawn
after the help dialog when one is open.

**Mouse capture follows the frame in front** (`app/runtime/mod.rs`, spec §11.3).
The chat keeps the wish — `ChatScreen::mouse_capture`, seeded from
`InterfaceSettings::mouse_captured` (the *Mouse* setting, `app` by default, vetoed
by the legacy terminal mode; no session switch since §5.7 of the research) — and
the loop, before
every frame, asks `mouse_wanted` (the wish, and no "too small" notice — every
screen and the help dialog answer the mouse since stage 3) and hands the answer to
`MouseCapture::change`; only a change reaches
`ask_mouse`, which writes `EnableMouseReports` or `DisableMouseCapture`. No intent
carries capture any more; the screen states a wish and `runtime` executes it.

**The feed's selection** (`widgets/message_feed.rs`, `widgets/feed_selection.rs`,
spec §11.3; docs/research/mouse-always-captured.md §5.3–§5.4). The invariant it
rests on: **every row a cached block holds is a row as drawn** — the block builder
wraps every row to the panel's width, the compaction divider included, and `render`
draws them as they are (the second wrap is left to the empty feed's placeholder).
Beside each row the block keeps a `RowFact` — the chrome's width at the row's start
(`lead`) and at its end (`tail`: a message's number and the padding before it,
spec §11.3) and whether the row continues the line above — made in the builder's
wrap loop from the `LineMark`s
the line's builder handed it (`Body`: a quote's `> ` from the markdown `Writer`,
the gutters and indents of thoughts, the summary and tool cards, the rows those
builders wrapped themselves; `shared::markdown::render_marked`). A code block's
rows, which `pad_code_block` trims and pads, carry the whitespace the trim took
(`glue`), so a copy drops the padding and puts the break's spaces back. A selection is two `FeedPoint`s (block, row, column): anchored to blocks, so
an appended message moves nothing above it, and dropped by whatever makes rows
anew — a `CacheKey` change, a rebuilt or removed block it covers
(`forget_selection_in`/`_from`), `set_selectable(false)` while a reply streams,
a chat switch. Like the click map it is read against **the last drawn frame**
(`DrawnRows`: the inner area, the scroll, each block's first row): a press
resolves there; a drag keeps the pointer's cell and is resolved again after every
frame (`follow_pointer`), so a wheel or an `autoscroll` step under a resting
pointer grows the selection. The highlight is painted on the buffer after the
`Paragraph`, outside the cache. The chat screen owns the grammar
(`handle_mouse_at`: the panel of the press — `MousePanel` — keeps the drag; a
click follows a reference or ends the selection; one selection on the screen,
the feed's or the input box's) and `mouse_tick`, which the loop calls each tick
while the chat is in front.

**Typed routes for the chords** (`features/ui_command.rs` +
`screens/chat/commands.rs`, spec §11.7). One declarative registry (`COMMANDS`:
aliases, `UiCommand`, arity, help label, description key) parsed by one function;
`ChatScreen::try_ui_command` sits in `handle_enter`'s parser table
(`COMMAND_PARSERS`, whose order is the precedence) **before** the
`generating` gate, and `run_ui_command` is an exhaustive match on `UiCommand`, so
a new row cannot ship undecided. Each arm reaches its action through the
**same** handler the chord uses — `handle_ctrl_shortcut` (made `pub(super)` for
exactly this) or the chord's own intent — which is what keeps one behaviour
behind two routes; what the command adds is a localized note wherever a
precondition blocks it. Three intents are new (`RenameChat`, `CloneChat`,
`SearchMessages`), all mapping onto `AppCommand`s the chat list already used.
The help dialog's "Commands" tab is drawn from the **catalogue**
(`features/command_catalog.rs`, `help_dialog::command_rows`): the parser-owning
commands, then the registry read from `COMMANDS`, then the way out — so a command is
discoverable by construction. A
closed-set word may carry **one token** behind it — `/subagents stop 2`,
`/tasks stop reflection` — which the runner reads: `typed_tasks_stop` resolves
the word against `TASK_KINDS` (four protocol words, never localized) and the
chat screen's own four status-bar flags (`task_running`, on exactly while the
task's slot is taken), answers with a note naming the task through
`BackgroundKind::label_key`, and ends in `ChatIntent::StopBackgroundTasks {
kinds }` — `all` collects every running kind (`running_tasks`, the table's
order) — which `dispatch_chat` fans out into the very `AppCommand` the tasks
screen's `F6` sends, once per kind: the third shape of an intent beside "one
command" and "none", and the one that leaves the orchestrator untouched
([research/tasks-stop-command.md](research/tasks-stop-command.md),
[research/tasks-stop-all.md](research/tasks-stop-all.md)). Free text
behind a word is what earns a module.

Stage 2 added the two actions that live in *other* screens:
`features/profile_command.rs` (`/profile list|new|delete` — a subcommand plus an
argument, hence a module) and `/self clear` (a closed-set `Arity::Subcommand` in
the registry). Both destructive ones set `ChatScreen::confirm` **directly**
rather than through `trigger_destructive`: they always ask (where the keys they
mirror do not) and generation does not gate them (nor does it gate those keys),
so `ConfirmAction` gained two data-carrying variants and stopped being `Copy`.
The commands reach `AppCommand::CreateProfile`/`DeleteProfile`/`UpdateSelfModel`
— the same three the settings and self-model screens send — and the *outcome* of
profile CRUD is now announced by the orchestrator (`AppEvent::Notice`), so the
claim is made where the write happens and both routes answer alike.

Stage 3 (docs/history/commands-stage3.md, spec §11.7) added `/autotitle` (a
registry row onto the list's `AppCommand::AutoRenameChat`), the `/profile
system|greeting` text subcommands, and
`features/impersonation_command.rs` (`/impersonation
list|new|delete|use|system` over `AppConfig.impersonation_profiles`) — the
`/profile` module's shape, sharing its prologue (`subcommand_of`), its
name-argument normalization and the three-way `TextEdit`
(`Show`/`Clear`/`Set`; `Show` prefills the box, the `/rename` pattern, and
the parser keeps a text argument's internal newlines). The screen commits
through two intents new to `ChatIntent` but not to the contract —
`UpdateProfile` (the profile texts, the persona link) and `UpdateConfig` (a
working copy of the settings snapshot for the persona list) — and
`ConfirmAction::DeleteImpersonation` builds its intent **at confirm time**
from the current snapshot (`ChatScreen::confirmed_intent`), since a config
edit has no fixed intent to carry. The name matching generalized into
`resolve_named` over `(id, name)` pairs, worded per family. The same track
fixed the **draft-flush order**: `runtime`'s key and mouse paths flush the
pending draft (`input.rs::flush_draft`) *before* dispatching an intent, so a
handler reading `chat.draft` — takeback's recovery record and `RestoreInput`,
regenerate's re-activation, clone's copy, new-chat's switch — never sees the
spent command the loop's own top-of-iteration flush would have delivered one
step late.

`/system [text|reset|clear]` (0.26.2, spec §10, §11.7) is a registry row whose one
free-text argument is read by `profile_command::chat_system_edit` into
`ChatSystemEdit` (`TextEdit`'s three plus `Reset`), carried by
`ChatIntent::ChatSystem` → `AppCommand::ChatSystem` to
`Orchestrator::handle_chat_system`. The orchestrator owns the text, so even the
bare form is answered there — a `RestoreInput` of `/system <text>`, the `/rename`
pattern with a value the screen never held. Beside it,
`handle_update_profile` runs `follow_profile_system_message` on every edit: a
pristine chat whose copy is still the profile's previous text takes the new one
(the language switch's re-derivation keeps the title and role names, and leaves
the system message to this rule).

**A subagent transcript as a chat of the list** (spec §9.3.2, §11.2,
docs/research/subagent-chats.md §3.7–§3.8). `ChatSummary.children` carries the
transcripts' cards, built by `Chat::summary()` from the records; the list widget
flattens the snapshot into `Row`s (a chat, or a transcript with `parent`,
`outcome`, a `dimmed` flag) in `visible()`, which is where the tree rule lives.
**The rows are folded by default** (spec §11.2): `Chat.children_expanded`
(additive, mirrored onto the summary) gates them in `visible()` — but only
while nothing is searched for, since an explicit match outranks the fold; a
folded parent row carries `collapsed_children` and draws a `▸ n` mark beside
its count. The list's `Ctrl+O` (`toggle_children`) emits
`ChatListAction::SetChildrenExpanded` with the absolute value — on a
transcript row it targets the parent and parks the selection there first —
and `/subagents` on the chat screen (`typed_subagents`, reading the list
snapshot the screen holds) sends the same `ChatIntent`; both funnel into
`AppCommand::SetChildrenExpanded`, whose orchestrator handler
(`handle_set_children_expanded`) resolves a transcript's id via `parent_of`,
flips the chat, marks it dirty without touching `modified_at` (the
`SetFeedView` rule), and re-emits the list so an open overlay redraws.
Opening one goes through the ordinary `SwitchChat`: the orchestrator's single
resolver `view(id) → ChatView::{Top, Child}` finds a transcript inside its
parent, `activate_at` emits `ChatActivated` with `child: Some(ChildView
{parent, parent_title, system_message})`, the transcript's messages and the
**parent's** `feed_view`, and `active_id` holds the transcript's id. That last
choice is the read-only mechanism: every orchestrator path that looks the
active id up in `self.chats` fails closed, and the few that must work on a
transcript — rename (`with_child_mut`), the title task, copy, export, speech,
`SetFeedView` (routed to the parent), the startup restore — opt in through
`view()`. Role names are resolved at activation by `names_of` (the parent
persona as `user`, the run's `name` as `assistant`). The screen keeps
`child: Option<ChildView>` (set by `app` right before `activate_chat`), prepends
a `FeedRole::System` bubble, and refuses through one `refuse_read_only` note —
in `handle_ctrl_shortcut` for the three chords, in `try_read_only_refusal`
ahead of every parser for the blocked commands, and at the send. The `chat://`
address book (`refresh_known_chats`) and the link picker (`summary_card`) see
transcripts through the same snapshot.

**The transcript while it runs** (spec §9.3.2, §11.2; docs/history/subagent-live.md
§3.3–§3.6). `view()` and `with_child_mut` have a third arm over the in-flight
run, so every transcript path works on a running one; `emit_chat_list`
appends its card with `ChildSummary.running`; `handle_progress` sends
`AppEvent::TranscriptGrew` for a filed round of the *open* transcript, and
the screen rebuilds its feed from the `transcript` copy it keeps while a
transcript is open. `switch_within_turn` exempts the parent ↔ in-flight child
move from `switch_to`'s cancel; `activate_at` builds the parent's feed
from `chat.messages + inflight.rounds` and sets `ChatActivated.live_turn`,
— `LiveTurn { turn, stream, partial, continues, background }` — which the screen's
`set_live_turn` turns into a resumed generation on the chat, or, on a
transcript, a `begin_generation(stream)`, in both cases seeded with
`partial`: thoughts, text, and the round's tool calls replayed as running or
completed cards, before the rest of the stream resumes into the same bubble
(the chip stays keyed on `turn`; the parent's chunks carry the turn's id and
never land in a transcript). Nothing is refreshed at landing any more. A
`/continue` turn (spec §6.4) rides the same machinery with one difference at
each end: `begin_continuation` re-opens the **last assistant bubble** for
streaming (moved past any trailing notes, `resume_last_assistant_bubble`)
instead of pushing a fresh one, and a mid-turn rebuild folds the filed
continuation round into the seed message's view before `from_messages` runs —
so the `"\n\n"` round-stitching never fires between a partial and its
continuation, and `continues` seeds the live partial into the resumed bubble.

**Search over transcripts** (spec §11.2.1, research §3.9). The orchestrator's
`indexed_messages(chat)` emits the chat's own messages with `sub_id = None`
and each run's with `Some(run.id)`; `group_hits` buckets by
`(chat_id, sub_id)` and emits a chat's `SearchGroup` (`parent: None`) before
one per matched transcript (`parent: Some(chat)`) in call order — the chat's
group is emitted even with no hits, so the screen can head the transcripts
with a "0 matches" row. `first_match_in_chat(id)` resolves `id` through
`view()` into an `IndexScope` (`Chat` — own messages only, `Transcript`) and
orders against that level's messages. The search screen draws a child
header as `  └ title` with no spacer, and its `OpenHit` carries the
transcript's id, which `switch_to` already opens read-only.

**"Self-model"** (`F3`, view+edit) — the orchestrator
owns the data, so `OpenSelfModel` doesn't open the screen right away; it
sends `AppCommand::RequestSelfModel`; the screen is created on the reply
event `AppEvent::SelfModelView { model, names }` (the active profile's model
snapshot, plus that **profile's** `character_names` — the screen heads its
two halves with them, spec §17.7; deliberately not the active chat's, which
`names_of` re-labels for a subagent run).
Edits are handed off by the screen as `SelfModelIntent::Edit` →
`AppCommand::UpdateSelfModel`; the orchestrator applies it, saves, and
**re-emits** `SelfModelView` — the open screen updates in place (`set_model`,
selection is preserved). All three emits go through one
`Orchestrator::emit_self_model_view(pid)`, which reads the snapshot and the
names off the same `pid`. See [docs/self-model-mvp.md](history/self-model-mvp.md).

**Interface language (axis B, i18n).** The UI locale, `&'static Locale`
(from `config.interface.language`, independent of the agents' language
`Profile.language`)
**mirrors the `Palette` plumbing** (docs/history/i18n-ui.md): stored as a
field in the screens (`ChatScreen`/`ChatListScreen`/`SelfModelScreen`,
updated in `set_settings`/`set_loc` from the `Settings` event), broadcast to
open overlay screens by a single `ActiveScreen::set_theme(palette, loc)`;
stateless widgets (`status_bar`/`message_feed`/`chat_list`/…) take `loc` as a
render parameter. The settings screen computes `self.loc()` from its config
snapshot. The orchestrator resolves the UI locale (`ui_locale()`) for error/
notification text and `chat_export`. Text lives as `ui.*` keys in
`locales/{ru,en}.json` (the same mechanism as axis A). Tool results and the
self-model render in the feed follow the **agent's** language (axis A).

**External locales (Tier 3, docs/history/i18n-external-locales.md).** `Lang` is an
enum `Ru`/`En`/`Ext(&'static str)` (external codes are interned via
`Box::leak`). At startup, `i18n::init(paths.locales_dir())` (in `main.rs`,
before `Storage::open`) populates the registry (`OnceLock`): built-in bundles
+ `data/locales/*.json` layered on top (an override by keys of the same code
/ a new language; a corrupt file → warn+skip). Without `init` (tests) — only
the built-ins (`BUILTIN` LazyLock), behavior unchanged. UI language selectors
and `present.rs::exit_labels` use the registry-aware `Lang::all()`; gate
tests use the built-in `Lang::ALL`.

**Colour modes (spec §11.6, docs/history/theme-modes.md).** The palette is built in one
place — `Palette::for_interface(&config.interface)` — called by the chat screen
(`set_settings`), the settings screen (per frame, from its working copy) and the
broadcast to the overlay screens. In the **full** mode it carries a canvas;
widgets never read it. A frame is composed by `app/runtime::compose_frame` —
the active screen, the help dialog over it, then `ui::paint_canvas` under both —
with the palette of the screen **in front** (`front_palette`: the settings
screen's working copy, otherwise the chat's), so a mode picked in settings shows
its background in the same frame as its colours. `draw_frame` keeps what the
previous frame drew in `Drawn` (the screen, the overlay, the canvas);
`canvas_repaint` decides from it whether the terminal must first be erased to a
new canvas (`erase_to_canvas`: the canvas as the current background, the erase —
ratatui's own `autoresize` when the terminal was resized — and the reset), which
also primes a full redraw.

**Small windows (spec §11.1.1, docs/research/small-terminal.md).** Before it
draws anything `compose_frame` asks `too_small` what window the layers in front
need: the active screen's `min_size` — which already counts its open popup —
and the help dialog's while it is up. A smaller window gets
`ui::render_too_small` in place of the frame, and `compose_frame` returns which
keys that notice named (`WayOut`). `Drawn` keeps the verdict for two readers:
`draw_frame`, for which the notice coming or going is a wholesale change of the
frame and therefore a full redraw (decided before the render, from the size the
frame is about to get — a popup raises the minimum with no resize); and
`route_batch`, which reads the next tick's keys **against the frame that was on
screen** — under the notice a quit key quits, one `Esc` goes to the layer in
front where there is one, and everything else is dropped. Invariant: a minimum
is a function of the window and of which layers are open, never of their
content, so the notice cannot flicker with a token counter; and whatever raises
a minimum is something `Esc` leaves (`ChatScreen::popup_needs` is the one list
behind both `min_size` and `has_popup`).

The composed frame is put on the screen by `present`, not by `Terminal::draw`
directly: with the help dialog open it takes `draw`'s steps — `autoresize`,
`get_frame`, compose, `apply_buffer` — without the cursor, because the screen
under the dialog does not know it is covered and its focused input box placed
one, and ratatui's `Frame` cannot take a cursor back. Invariant: **a frame with
the help open has no cursor**, whatever screen and sub-mode is under it; the
gate's rig draws through `present` too.

Above its minimum of three rows the chat is drawn with as much chrome as the
rows allow: `ChatChrome::at(rows)` (`screens/chat/render.rs`) is the ladder of
spec §11.1.1 as one function of the window's height — how many rows the status
bar may take (two, one, none), whether the input box and the feed have their
borders — and `render` builds everything else from it: the input box's
`RenderOpts` (bare, and what its title is — a tag or nothing) **before** the
layout, since the rows a draft wraps into depend on the frame's text width
(`RenderOpts::text_width`, the one source `content_rows` measures with and the
widget wraps with); `input_height` with its border flag (half the window
bordered, a third bare); `status_bar::height` with the ceiling, read off the
bar at rest (`StatusModel::at_rest` — the snapshot less its turn, background,
speech and copy chips, so they never move the input box); `chat_areas`
with the chrome, for the feed's minimum rows; the feed's `FeedFrame`. The three
widgets each own their bare form — `InputBox::render` with `RenderOpts::bare`
(the title as a right-hand tag whose columns come off every row, no
scrollbar), `MessageFeed::render` with `FeedFrame::Bare` (full-width wrap, no
scrollbar, and the tail it follows is the last line of text rather than the
padding row), `impersonation_preview::render` with `Preview::bare` (the
spinner in the prompt column) — and the chat only chooses. The status bar lays
itself out within the rows it is given (`render` reads the ceiling off its
area, so a one-row area never gets the top row of a two-row grid) and fits its
pill to the row at every height (`fit_pill`: a prefix of `state_chips`, the
chat chip alone cut with a mark).

The other screens' footers are bounded in one place: `ui::screen_chrome` takes
the screen's minimum window and asks `ui::footer_rows` for the footer's share —
a third of the window, never a row the panel needs (the minimum's height less
the one row of hints it was counted with) — and `ui::hotkey_grid` sheds past it
through `keep_hints` in `footer_keep_order`. The chat list draws its own frame
(`ChatListState::render`) and does the same with `ChatListState::MIN_SIZE`, which
the screen's `min_size` returns. `keep_hints` and `capped_hint_grid` are the chat
bar's shedding moved down: the bar keeps its own order and its rule that a block
without `F1` is none at all; a footer has no such rule, because `F1` is first in
its order and only a window narrower than its cell goes without it.

The **monochrome** mode is the same shape with the roles swapped: the palette
(`Palette::mono`) carries a flag instead of a canvas, and the pass
(`ui::strip_styles`, run by `ui::finish_frame` right after `paint_canvas`)
*removes* — every colour, every attribute. What a widget must not lose to it, it
says in text, reading `palette.mono`; the two things that stay reverse video it
draws on `MONO_MARK` through `Palette::selection`/`Palette::search_match`, and
the pass is what turns that background into the attribute. Two places wrap
ahead of the feed in this mode, so that a prefix can be on every row
(`wrap::wrap_hanging`): `markdown::Writer::finish` for quoted lines, and the
feed's `push_gutter_line` for thoughts and the compaction summary. The mode
nobody chose is the environment's — `config::set_environment_mode`, called once
from `main.rs::launch_tui` with what `NO_COLOR` says, read back by
`InterfaceSettings::mode`/`set_mode` (the `_under` variants are the tests' seam:
a process-wide `OnceLock` cannot hold two values in one test binary).

**User themes** are palettes too, built once: `user_theme::init` reads
`data/themes/` from `launch_tui`, before the first palette, and
`Palette::full(name)` looks a name up there after the built-in ones. Nothing
downstream knows where a palette came from — the pass paints a user's canvas
like a built-in one, and the caches a palette keys hold a user's theme like any
other. What is specific to a user theme is how it is *made*
(`user_theme::parse`): the colours its file names are taken as written, the
rest are fitted to the contrast floors by `oklab::fit`, and what that did is
kept as a `ThemeReport` for the log and for `mindfork themes check`. The
palette's colours are listed once, in `user_theme::ROLES`; the floor test of the
built-in palettes reads the same table.

Screen enumerations are consolidated into **canonical places**: broadcasting
the palette/locale (a theme/language change) — `ActiveScreen::set_theme`,
routing a clipboard paste — `ActiveScreen::handle_paste` (methods next to
the enum); an intent taken from the active screen is dispatched through a
single `AnyIntent` + `dispatch_any` (single ownership instead of 4 parallel
`Option`s); a clipboard write — `deliver_clipboard` (`apply_event` doesn't
know about `arboard`). The status line receives a `status_bar::StatusModel`
snapshot (assembled by `ChatScreen::status_model`) — a new indicator adds a
field instead of extending the `render`/`height` signatures. The token counter
is assembled once too (`ChatScreen::token_counter`) and handed to whichever of
the two carries it this frame: the feed's border (`FeedFrame::Bordered`) or,
under a chrome with no feed border, the snapshot's `counter`. The per-event
`match` in `apply_event` itself deliberately stays as is (enum dispatch is
idiomatic here). See docs/history/refactoring-solid.md §6.

```mermaid
flowchart TB
    RT["runtime.rs (loop)<br/>ChatScreen + enum ActiveScreen"]
    subgraph SC["screens (return an Intent, not AppCommand)"]
        CHAT["ChatScreen<br/>handle_key→ChatIntent, mutators project AppEvent"]
        CLS["ChatListScreen<br/>wraps chat_list → ChatListIntent"]
        SET["SettingsScreen<br/>sections/fields → SettingsIntent"]
    end
    subgraph WG["widgets"]
        FEED["message_feed"]
        INP["input_box"]
        CL["chat_list (list widget)"]
        SB["status_bar"]
        PL["profile_list (overlay)"]
        IP["impersonation_preview"]
        HELP["help_dialog (F1 overlay)"]
    end
    subgraph SH["shared (rendering)"]
        MD["markdown (pulldown-cmark)"]
        WR["wrap (column-based wrapping)"]
        TH["theme (Palette)"]
        KEY["keys (layout independence)"]
    end

    RT --> CHAT
    RT --> CLS
    RT --> SET
    RT --> HELP
    CHAT --> FEED & INP & SB & PL & IP
    CLS --> CL
    FEED --> MD --> WR
    FEED --> WR
    INP --> WR
    FEED & SB & INP & CL --> TH
    CHAT & SET & CL --> KEY
```

Decisions recorded in ADRs:

- **Our own `InputBox`** ([ADR 0001](decisions/0001-ui-crates-ratatui-030.md)):
  `tui-textarea`/`ratatui-textarea` are incompatible with ratatui 0.30 and
  don't support highlighting arbitrary ranges. Our own widget gives full
  control over `Enter`/`Shift+Enter`, scrolling, spellcheck underlining
  (per-span `UNDERLINED`), visual `↑/↓` navigation across wrapped rows, and a
  single-line mode for settings fields. The widget draws into whatever height
  it is given and scrolls past it; how tall the chat's box is — its text, up to
  `interface.input_max_rows`, within half the window — is the chat screen's
  layout (`screens/chat/render.rs::input_height`, spec §11.5). A rectangle with
  no cell for text gets the border and nothing else: `Block::inner` of it is an
  empty rectangle **outside** the box, and a prompt or a cursor placed from
  that would land on the neighbour (spec §11.1.1).
- **Our own markdown renderer** ([ADR 0003](decisions/0003-own-markdown-renderer.md)):
  a walker over `pulldown-cmark` events (`render(input, width, palette)`).
  Supports tables (box-drawing, "water-fill" column layout), delimiter-scoped
  LaTeX→unicode (only inside `$…$`/`$$…$$`), the theme (`Palette`), code
  highlighting (`syntect` + `ansi-to-tui`).
- **Word wrap** (`shared/wrap.rs`) is computed **before** `Paragraph` (width
  in columns via `unicode-width`) — this preserves row-based scroll/"tail"
  behavior in the feed and exact cursor mapping in the input. `Paragraph::wrap`
  is deliberately not used.
- **Spellcheck** (`features/spellcheck`): Hunspell (`spellbook`) + our own
  segmenter + a personal dictionary; a word is correct if accepted by at
  least one active dictionary; dictionaries are loaded in the background per
  interface settings. The segmenter counts a combining mark (`U+0300–U+036F`,
  `segment::is_mark`) as in-word — a word carrying a stress sign is one word —
  and `check_word` falls back to `segment::strip_marks` when the word as typed
  fails, so a stress sign is not a spelling (spec §11.5).
- **Layout independence** (`shared/keys.rs::hotkey_char`): a Ctrl character is
  normalized to a "physical" Latin key, so shortcuts work under a non-Latin
  layout too. Tiers, first hit wins: (1) **Windows** — resolution through the
  **active layout** (`VkKeyScanExW` → `MapVirtualKeyExW` → scan code → the
  QWERTY letter at that position), the exact inverse of the `ToUnicodeEx`
  lookup crossterm used to produce the character, hence *any* installed layout
  with no per-language data; (2) a static **JCUKEN** table (unix, and Windows
  under conhost where the foreground window's layout can't be queried);
  (3) Windows — any other installed layout, for characters outside the table;
  (4) pass-through. ASCII is never remapped by position (label semantics on
  AZERTY/QWERTZ/Dvorak). On unix the equivalent of tier 1 is the kitty
  protocol's *base layout key*, which crossterm 0.29 doesn't expose
  (crossterm-rs/crossterm#968) — the tier slot is reserved. See
  [docs/research/layout-independent-hotkeys.md](research/layout-independent-hotkeys.md).

---

## 11. Concurrency and ownership

```mermaid
flowchart TB
    subgraph MAIN["Main thread"]
        L["render loop (synchronous)"]
    end
    subgraph RUNTIME["tokio runtime"]
        O["orchestrator task (1)"]
        G["generation task (for the duration of the turn)"]
        T["background tasks: auto-title, impersonation, RAG indexing, auto-reflection, note auto-consolidation"]
        P["background server-readiness probe"]
    end
    L <-->|"cmd_tx / evt_tx (mpsc)"| O
    O -->|"spawn + done_tx"| G
    O -->|"spawn + title_tx / imp_done_tx / evt_tx"| T
    O -->|"status_tx / imp_status_tx"| P
```

Principles:

- **The sole owner of `Chat`** is the orchestrator. Tools get an immutable
  snapshot (`ToolContext`) and return `effects` by value; there's no
  `ChatEffect` channel and no reentrant locks — deadlock is impossible by
  construction (a simplification relative to the server-side agentic loop of
  attempt #1).
- **Internal channels** of the orchestrator (`done_tx`, `status_tx`,
  `title_tx`, `imp_done_tx`, `imp_status_tx`, `bg_done_tx`) feed the results
  of background tasks back into the main `select!` loop, keeping a single
  point of state writes.
- **One channel runs the other way** (`confirm`, spec §9.8): dangerous-tool
  confirmation needs an answer *inside* the running generation task, so the
  orchestrator holds the in-flight turn's sender and routes
  `AppCommand::ConfirmTool` into it. It is deliberately the only one — it exists
  because the loop must **park**, which no result-reporting channel can express.
  Two staleness guards, both of which would otherwise run a tool the user never
  looked at: a reply whose `generation_id` is not the turn in flight is dropped,
  and within a turn a reply is matched to its `call_id`. The wait is a `select!`
  against the turn's cancellation token, so `Esc` still works while the popup is
  open.
- **The "silent" background task family** (auto-reflection/consolidation — a
  mini agentic loop with no UI, sharing a runner,
  `tool_loop::spawn_silent_loop`) is served by a **slot registry**,
  `bg: HashMap<BackgroundKind, BgSlot>` (`orchestrator/background.rs`): a
  slot = the active run's token ("running", one at a time) + a failure
  streak + the **window** the spawn advanced (`Window::Reflection` — the
  chat's watermark and stamp before the spawn; `Window::Counter` — the
  reply count a consolidation's reset took; `None` for the roll), passed
  to `begin_bg` by the spawn tails. One channel `bg_done_tx` carries
  `(kind, BgOutcome)` — `Done`, `Cancelled { consumed }`, `Failed(reason)`
  — one `select!` branch calls `handle_bg_done` (the shared lifecycle:
  clearing the indicator, a failure streak → a single error at the
  threshold, for reflection a success or a stop → `SelfModelChanged`; a
  stop touches the streak not at all, and one landed `consumed: false` —
  none of the task's calls had written to the profile's memory — gets its
  window back through `give_back`: the watermark and stamp restored and
  the chat marked dirty, a counter added back;
  docs/research/stop-refunds-window.md §3.3, acted-by-effect.md §3.3). The
  window travels with the loop's own state (`Refund { window, acted:
  Arc<Acted> }` — `Idle`, `InTools`, `Wrote`, set by the loop around each
  round's tools), so `Quit` applies the same rule in three steps: the arm
  cancels every slot's token (`cancel_bg_all`); `run`, once its loop has
  broken, **listens for the cancelled tasks' own landings** — on
  `bg_done_rx` and on `compact_rx`, since the roll takes a slot but lands
  on its own channel (`settle_silent_tasks`, a `select!` over both: a
  loop's outcome through `handle_bg_done` — the stop's path, `consumed`
  from the loop — a `CompactResult` through `handle_compact_result`, so a
  cancelled roll clears its slot at once and one that had just finished is
  applied for the flush) while any slot is active, for as long as
  `tools.quit_settle_secs` allows — `None`, the default, until every task
  has landed, each bounded by its own run time limit; a number the cap in
  seconds; then `refund_unlanded` decides whatever has not landed by its
  state — `Idle` given back, `InTools` and `Wrote` kept — before the exit
  flush (docs/research/quit-waits-for-the-landing.md §3.1,
  quit-settle-roll-and-cap.md §3, quit-refunds-window.md §3.2,
  acted-by-effect.md §3.2); the
  tasks screen's `F6` stops one via `handle_stop_background_task`
  (docs/research/stop-silent-task.md §3). This way the family's 3rd task (self-model
  auto-consolidation, §9.9) doesn't touch the `run()`/`Quit` scaffold.
  Consolidation cadence (`consolidate_counts`) is separate data, not
  lifecycle. See docs/history/refactoring-solid.md §4. The family's streams
  take the session budget's **silent lane** (`lane_label`), as do the title,
  the compaction roll and impersonation on the shared engine — so a
  landing's requests (`handle_done`: the title, the roll, then the three
  loops, in that order) run one at a time and never overfill the pool beside
  the next turn (docs/research/silent-tasks-budget.md). A turn that does
  not fit beside one displaces it: `spawn_title` and `spawn_compact` loop
  on the reservation as `run_rounds` does — the same request again, up to
  `SILENT_YIELDS_MAX` — and a displaced roll's fragment is never stored as
  the summary (docs/research/silent-preemption.md §4.4).
- **Cancellation** — a `CancellationToken` interrupts an HTTP stream/
  background task; a partial reply is preserved; a new task of the same kind
  cancels the previous one (RAG, impersonation).
- **Terminal restoration** — `ratatui::init` installs a panic hook; mouse
  capture is always released on exit and on panic. `panic = "unwind"` is
  kept deliberately in the release profile, for drop guards.

---

## 12. Entry point, configuration, build

- **`main.rs`** — thin: loads `AppConfig`, seeds it with env variables
  (`apply_env_overrides` — a dev workflow), checks single-instance,
  initializes logging (to a file) and `tokio`, brings up `ratatui`, starts
  the orchestrator and the loop. **The CLI is our own micro-parser,
  `features/cli.rs`** (not `clap`), so that all CLI text (help, parse
  errors, command messages) lives in i18n locale bundles (axis B,
  docs/history/i18n-cli.md): `import <file> [--language] [--yes]` (import
  from the neutral mindfork-import format, `features/import.rs`, or a
  character card, `features/character_card/` — told apart by the bytes; takes
  single-instance, since both write `profiles.json`; the former
  `import-lamellama` was removed — it hints at the replacement),
  `backup [-o FILE] [-c 0..9]`/`restore <archive>` (backup/restore,
  `features/backup.rs`; take single-instance), `stats [archive] [--compare
  other] [--json]` (the data summary and the comparison of two copies,
  `features/data_stats.rs`; answered in `real_main`
  **before** `ensure_dirs` and the log, takes no lock — it only reads,
  spec §12.4), `sandbox setup [--force]`,
  `llama backends|setup|installed` (the llama.cpp downloader,
  `features/llama_setup.rs`; `setup` takes single-instance),
  `setup [--sandbox] [--llama ID] [--model …] [--set K=V] [--verify]` (the
  composite, `features/provision.rs` + `app/verify.rs`; takes
  single-instance once for all of it),
  `locales export <code> -o FILE`,
  `themes export <name> -o FILE` and `themes check [name|file]` (the user's
  themes, `features/themes.rs`; `check` exits with 1 when a theme has
  something to say). Subcommands run without the TUI and exit the process.
  - **`setup` validates, downloads, writes once, verifies — in that order**
    ([docs/research/cloud-provisioning.md](research/cloud-provisioning.md)
    §4.2). The settings half is applied to the in-memory config **before the
    first download**, so a typo in a path or a `--set` key costs nothing; each
    download may fail without stopping the rest, and only a step that
    succeeded contributes its setting (`tools.python_enabled`, the cleared
    dead binary paths); the config is saved once, and only if it differs from
    what was loaded. It is the **third** CLI writer of user data and goes
    through `open_config_for_cli_write` like the other two. Bare `setup` has
    nothing to do: it prints its help and exits `2`.
  - **`llama remove` reads `settings.json` and never writes it**: a build a
    managed field points at is refused unless `--force`, so a delete cannot
    quietly leave three fields aiming at nothing. Settings that cannot be read
    are refused the same way (`refuse_a_build_in_use`) — the check cannot be
    made — and `--force` skips the read along with the check.
  - **The CLI writers of user data share their precautions.**
    `sandbox setup --enable-python`, `llama setup --set-binary` and `setup` all go
    through `open_config_for_cli_write` — `data_migration::run` (the ADR 0006
    downgrade guard) and language seeding on a fresh `settings.json` — and both
    are applied **past the `?`**, so a failed provisioning never writes.
  - **`llama setup` exits `2` when `--backend` is omitted**, after printing
    the list: the backends differ by a factor of thirty-five in download
    size, so there is no default to pick on the user's behalf
    ([docs/research/llama-cpp-download.md](research/llama-cpp-download.md)
    §6 F3). That is the same code a parse error exits with.
  - **A "peek" phase before argument parsing.** `Paths::resolve()` computes
    the root/language **without creating directories** (`--help`/
    `--version` never touch the disk); `ensure_dirs` creates directories
    only on paths that work with data. The CLI language is
    `cli_lang(settings→defaults→En)`: `settings.json`.`interface.language`,
    otherwise `defaults.json`.`default_language` (if the file is present),
    otherwise **English** (full uncertainty → an international default).
    External locales (`i18n::init`) are scanned before parsing, so `--help`
    honors their override; `init` returns warnings (there's no log
    subscriber yet) — they're logged later.
  - **`main() -> ExitCode`.** It prints errors itself
    (`{localized prefix}: {err:#}`, a single-line chain) instead of std/
    anyhow's English `Error:`/`Caused by:`. `Paths::resolve` contexts (before
    the language is known) are in English (the boundary noted in §7 above).
- **Configuration** (`shared/config.rs`): `AppConfig` with sections
  `EngineSettings`, `EmbedSettings`, `ToolSettings`, `InterfaceSettings`,
  `ImpersonationEngineSettings`, `impersonation_sampling`, global sampling, and
  `openrouter: OpenRouterSettings` — what is set once for the gateway, whichever
  slot speaks to it (`attribution`, on by default).
  All fields under `#[serde(default)]` — an old `settings.json` reads without a
  step for every **additive** change; a new value of an existing enum is not one
  (§7, "Schema versioning"). Backend choice via settings or env
  (`MINDFORK_ENGINE_URL` external / `MINDFORK_MODEL` and/or `MINDFORK_LLAMA_BIN`…
  managed — either one asks for the managed mode; similarly `MINDFORK_EMBED_*`).
  - **The engine config is nested by mode/provider:** `EngineSettings`/
    `ImpersonationEngineSettings`/`EmbedSettings` carry `mode` + subsections
    `managed: ManagedSettings`, `external: ExternalSettings`, and one
    `CloudSettings` per cloud provider (`openai`/`gemini`/`claude`/`grok`/
    `deepseek`/`openrouter`, in `CloudProvider::ALL`'s order; for
    embeddings' managed mode — `ManagedEmbedSettings`). Each mode has its
    own fields, so switching mode/provider doesn't lose the other's values.
    `cloud()`/`cloud_mut()` accessors return the active cloud substructure
    by `mode`. The settings screen shows only the fields of the selected
    mode and hides sampling parameters the cloud doesn't support (the
    `cloud_supported_param` filter; values are kept for local models). The
    chat header (`screens/chat::model_meta`) shows the active mode's model.
    See ADR 0004. `ManagedSettings` additionally carries
    `flash_attn: FlashAttn` (`--flash-attn`) and speculative-decoding
    fields (`spec_type: SpecType` + `draft_model`/`draft_gpu_layers`/
    `draft_n_max`/`draft_n_min`); draft fields are only shown in the UI for
    `draft-*` types — for MTP models (`mtp-gemma-…`) that's `draft-mtp`.
  - **The speech slot is nested the same way:** `TtsSettings` carries `mode:
    TtsMode` (`openai`/`gemini`/`openrouter`/`external` — `TtsMode::ALL`, the
    order the row cycles in) and one `TtsCloudSettings` per cloud mode beside
    `external: TtsExternalSettings`. The gateway's section, `openrouter`, is
    the one whose defaults name **no model and no voice**, and its
    `instructions` — a field of the shared type — is never sent and has no
    row. Its `api_key_env` is among
    `named_key_env_vars`, what a model-driven child starts without
    (`shared/child_env.rs`).
  - **The video slot has a selector, not a mode:** `VideoSettings` carries
    `provider: VideoProvider` (`gemini`, the default, or `openrouter` —
    `VideoProvider::ALL`) and `openrouter: VideoGatewaySettings` (`model_name`,
    `url`, `api_key_env`) **beside** `model_name`/`url`/`api_key_env`, which
    are Gemini's and stay where a file has always held them; `media_resolution`
    and `max_minutes` are the slot's, shared. The gateway's section names **no
    default model**. `shared::video::resolve_config(video, stored_key,
    attribution)` reads the section of the provider named and nothing of the
    other's, and `orchestrator::video_config` gives it the stored key of that
    provider and `openrouter.attribution`. Both `api_key_env`s are among
    `named_key_env_vars`. The client lives in the tool registry, so the
    registry is rebuilt by what the client is built from: any change of
    `video`, a change of the key of the provider that watches, and — while the
    slot speaks to the gateway — a change of `openrouter`
    (`Orchestrator::video_follows`).
- **API keys** (`shared/secrets.rs`, docs/research/api-key-storage.md,
  docs/history/external-api-key.md):
  a key can be **entered in settings** — it's encrypted with a **machine
  key** and stored in `settings.json` (`AppConfig::api_keys`) as ciphertext.
  Records are **per-machine**: the config is portable, on another machine
  the record won't decrypt (the key must be re-entered as its own record),
  and it reads back on returning to the original machine. Schemes: **DPAPI**
  (Windows, a user key managed by the OS), **`machine-key-v1`** (Linux:
  HKDF-SHA256 over `/etc/machine-id` + ChaCha20-Poly1305, per-user binding
  via `info`) and **`platform-uuid-v1`** (macOS: the same, over the hardware
  UUID from `gethostuuid` — docs/research/macos.md F2); "our" record is recognized by decrypting the `check` probe
  (we never store the machine id itself in the file). Resolution happens in
  `EngineManager` (`stored_key`); the supervisor gets an already-decrypted
  `stored_key: Option<&str>`; the order is **stored → env fallback**
  (`api_key_env` remains for CI and power users). Which secret a slot reads is
  the settings struct's own answer — `EngineSettings`/`ImpersonationEngineSettings`/
  `EmbedSettings`/`TtsSettings::secret_key()` → `SecretKey::Provider(p)` in a cloud
  mode, `SecretKey::External(slot)` in `external`, `None` for managed, and
  `VideoSettings::secret_key()` → `SecretKey::Provider` of the provider that
  watches — one source
  consulted by both the orchestrator and the settings screen, so a row cannot
  address a different secret than the server resolves. A cloud key is shared by
  chat/impersonation/embeddings/speech of that provider (the gateway's, stored
  as `openrouter`, among them: all four slots have the mode) and by the video
  slot where it names that provider; the four **external**
  slots each have their own, because their four URLs are four independent servers.
  Only the orchestrator writes keys (`AppCommand::SetSecret`); they never land
  in the config snapshot sent to the UI. This protects the **file**
  (transfer/backup/sync), not the machine: local code running as the same
  user can derive the same key — as with Chrome/Git Credential Manager.
- **Data location** (`shared/paths.rs`): **portable** by default — in a
  `data/` subdirectory next to the binary (in dev, `target/debug/data/`; the
  subdirectory separates data from build artifacts/caches): `settings.json`,
  `profiles.json`, `chats/`, `data.db`, `personal_dictionary.txt`,
  `dictionaries/`, `backups/`, `logs/`, and the chats' stories with their call
  logs, `stories/<chat-id>/<story-id>.db` and `story-logs/<chat-id>/<story-id>.db`
  (docs/history/fabula.md §6 T5). A `defaults.json` file next to the
  binary (always outside `data/`; `Defaults` = `DataLocation`
  `portable`/`system`/`path` + `default_language`) switches the root to a
  standard OS folder (the `directories` crate) or a custom directory, and
  sets the scaffold language for new profiles (axis A —
  docs/history/i18n.md); no file → portable mode + `ru` (the old
  `location.json` is read for backward compatibility) — except a binary cargo
  installed (`Defaults::for_binary`: the install root's `.crates2.json` lists it
  and no `data/` is beside it yet), which gets the `system` folder. **Backups**
  (`features/backup.rs`): a zip with configurable compression (the `TOP_DIRS`
  chats/dictionaries/locales/themes/files/workspace/mcp/stories + data.db/profiles/settings/personal
  + `*.bak` + `fs_root` if it's inside the root — one constant for both packing
  and the restore's clearing, so the two cannot drift; `story-logs/` is in neither half,
  and the manifest records the newest story's schema; an archive the app names itself
  never takes a name that exists, `-2`, `-3`… after the second's stamp); restore is transactional (validation → a
  pre-restore copy in `backups/` → cleanup → extraction → rollback on
  failure). The archive is **optionally AES-256 encrypted** with a password
  from `--password` or from the settings (stored via `shared/secrets.rs`,
  same as an API key); `manifest.json` stays plain so the "newer version"
  warning works without it, validation rejects a missing/wrong password
  before the destructive phase, and the pre-restore and pre-migration copies
  inherit the password. See spec §12.3, docs/history/backup-password.md.
  **Both halves run on a pool of threads** (`features/backup/parallel.rs`):
  `backup.threads` workers, never more than the cores, at the level
  `backup.compression` holds (6 by default; `-c` overrides it for `backup`, and
  the pre-restore and pre-migration copies always use it). The writer is the
  calling thread and the only one touching the archive, which keeps the zip
  writer unshared; a bounded channel and an 8 MiB spill-to-scratch threshold keep
  memory proportional to the pool. The archive stays the zip a single thread
  wrote; only the entries' order differs (docs/research/backup-speed.md). `data.db` is **compacted** on both paths (`VACUUM`, see the
  storage section above): the archive carries a compacted copy instead of
  the live file (sidecars folded in), and a restore compacts what it
  unpacked; best effort, and the backup never modifies the source.
- **Dependencies** (see [Cargo.toml](../Cargo.toml)): `ratatui` 0.30 +
  `crossterm`, `tokio`, `reqwest` (rustls), `rusqlite` (bundled) +
  `sqlite-vec`, `pulldown-cmark` + `syntect` + `ansi-to-tui`, `spellbook`,
  `arboard`, `scraper`, `serde`/`serde_json`, `uuid`, `chrono`, `tracing`,
  `zip` + `directories` (backups and the storage mode), `chacha20poly1305`
  + `hkdf` (encrypting stored API keys; on Windows — the system DPAPI via
  `windows-sys`). The CLI is parsed by **our own** parser
  (`features/cli.rs`), not a crate — `clap` was removed
  (docs/history/i18n-cli.md). The application **doesn't depend on an ML
  stack** — that's a key build simplification.
- **Release**: `[profile.release]` with LTO/strip/`opt-level=3`,
  `panic=unwind`. On Windows `.cargo/config.toml` adds
  `-C target-feature=+crt-static` for `x86_64-pc-windows-msvc`: without it the
  binary imports `VCRUNTIME140.dll` from the Visual C++ redistributable, which a
  clean Windows does not carry and no artifact of ours ships — the app then fails
  to start before printing anything. It is a config file rather than a workflow
  variable so every build links the way the release does; cargo does **not**
  merge it with a `RUSTFLAGS` set in the environment, which replaces it entirely
  (docs/research/release-pipeline.md R1).
- **What a release ships beyond the binary** (`.github/workflows/release.yml`):
  README/CHANGELOG/LICENSE/DISCLAIMER/PRIVACY and their `ru` translations,
  `docs/install.md`, the spellcheck dictionaries with their licences under
  `data/dictionaries/`, the vendored grammars' licences under
  `licenses/syntaxes/`, and `THIRD-PARTY-NOTICES.md` — the licence texts of the
  whole locked graph, generated by `cargo about` (`about.toml`, `about.hbs`) from
  the release's own `Cargo.lock` and therefore **not** committed. Beside the
  archives sits **`install.sh`** (`packaging/linux/install.sh`), the Linux install
  script `releases/latest/download/install.sh` resolves to: POSIX `sh`, one
  function called on its last line (a truncated download runs nothing), the
  latest tag read off the releases page's *redirect* rather than the API, the
  archive refused unless `sha256sums.txt` lists it and agrees, unpacked beside
  the target and *moved* in (an upgrade under a running app is a rename, not
  "Text file busy"), and then **the binary is run** — a bare image lacks
  `libasound.so.2`, which the script installs through the distribution's manager
  or names with exit code 3. When the hand-over installs llama.cpp
  (`wants_llama`: `--llama`, or `llama setup`), `ensure_openmp` asks `ldconfig -p`
  for `libgomp.so.1` — the binary that needs it is not there yet — and installs
  it the same way, or names it and goes on. Being an asset, it is in `sha256sums.txt` and
  attested: no new root of trust. The release job runs
  `packaging/linux/install_test.sh` against the release's binary and then
  installs the release's own archive `--from dist`; `packaging.yml` runs the
  same in five bare images, plus the download path. A tag is checked
  against `Cargo.toml` and the CHANGELOG by `tools/release_guard.py` before
  anything builds, and the release is created as a draft (AGENTS.md §6).
- **Package managers** (docs/research/package-managers.md): **Scoop** from a
  bucket of its own, `vshylov/scoop-bucket` — the release's Windows zip, a
  `defaults.json` saying `system` written beside it, Excavator bumping it from the
  releases with the hash read from `sha256sums.txt`; **the AUR's
  `mindfork-rs-bin`** — `packaging/aur/PKGBUILD.in` rendered per release by
  `tools/aur_package.py`, repackaging the release's own `.pkg.tar.zst`, built,
  linted, installed and run on Arch by `packaging/aur/check.sh` before
  `aur.yml` pushes it (on `release: published`, with the owner's key; the AUR's
  host key pinned). `packaging.yml` runs the same check on packaging pull requests.
- **The animated demo** (docs/research/demo-reel.md §3.6): the release's
  `demo-reel` job plays the scripted turn through the tag's own interface
  (`dump_demo_reel`, `app/runtime/demo_reel.rs`) and draws it with
  `tools/demo_reel.py` — JetBrains Mono from the site's own woff2 faces, the
  Python packages from the hash-pinned `tools/media-requirements.txt` — into
  `mindfork-demo-{dark,light}-en.{gif,webp}` and `mindfork-demo-dark-ru.*` (the
  Russian showcase: `features/demo/ru.rs`, test-only, the English one's ids and
  times in other words), release assets like the rest
  (checksummed, attested). **Not a gate**: the job may fail and the release goes
  out without the files. The site's deploy fetches them from the newest
  published release that carries them into `site/static/demo/`; the home page
  draws the animation only when its build finds the files, the still otherwise,
  and the bucket's `demo/` is synced only by a deploy that found them. The cell
  renderer it shares with the stills (`tools/screenshots.py`) fills a block
  element (`█ ▌ ▄`…) as the part of its cell its name says, not from the
  typeface — in the SVG as one `<path>` per colour, boxes that meet joined — so
  a bar has no line between its rows; `media-tools.yml` runs the renderer's
  `--self-test` on any pull request that changes the media tools.
- **The demo for the browser** (docs/research/web-demo.md §12–§13): the
  release's `web-demo` job builds the tag's binary for `i686-unknown-linux-gnu`
  (`tools/web_demo/build_i686.sh`: a sysroot of the distribution's 32-bit
  packages, unpacked without root), writes a guest around it — Alpine's pinned
  kernel and an initramfs holding BusyBox, the binary and its libraries
  (`initramfs.py`) — boots that under Node in the v86 emulator, saves the
  machine once `mindfork demo` has drawn its first frame (`make_state.mjs`),
  then restores the state, types into it and resizes it (`verify_state.mjs`).
  The page with everything it loads is packed as one asset,
  `mindfork-webdemo.tar`, with `manifest.json`: every file's size and sha256,
  and every redistributed piece — name, version, licence, licence texts, where
  its exact source is — read out of the files themselves (`manifest.py`).
  Every third-party piece is pinned by a hash (`fetch.py`, and two packages in
  `build_i686.sh`, taken from Launchpad or a mirror of the archive, whichever
  answers with the pinned file); no tool takes a path (`paths.py`). **Not a gate**, like the
  animation. `web-demo.yml` runs the job's steps on any pull request that
  changes `tools/web_demo/**` and keeps the asset for a week.
- **The demo's page, mindfork.io/try/** (docs/research/web-demo.md §14): the
  site's own template (`site/templates/try.html`) around what the asset brings
  — the fragment its script drives (`stage.html`), the script, the styles of
  its own `wd-` parts — with the licence list rendered from the asset's
  manifest. The fragment borrows the site's `.term` and `.btn`; `build.py`
  refuses an asset that borrows a name the site's Sass does not define. The
  site's deploy runs `tools/site_webdemo.py`: the newest published release
  whose asset the template can read (a manifest of another `format` is passed
  over for the release before), its attestation verified, unpacked into
  `site/static/webdemo/<tag>/` file by file against the manifest's sha256, a
  pointer written to `site/webdemo.json`. A directory per release makes every
  address final, so that pass syncs `immutable` for a year. A build with no
  asset — a pull request's, or any before the first release that carries one —
  renders the page saying so, and the home page without its link; the pull
  request's build also renders the other shape over a stand-in (`--fixture`).

---

## 13. Testability

The architecture is designed to be testable without a server/GPU/network:

- **The engine** — behind the `EngineBackend` trait; tests use `MockBackend`
  (replaying a stream of chunks). The real server — `#[ignore]` smoke tests
  (anti-self-abort, tool calling, "thoughts" — verified against Gemma 4 and
  Qwen).
- **Tools** — against `MockEmbedder` (bag-of-chars + L2) and a mock
  `Storage`: result correctness, returning `effects` (not mutation), JSON
  schema validity.
- **Storage** — `tempfile` + an in-memory SQLite: isolation by
  `profile_id` (negative tests), soft delete/cascade, atomicity, kNN.
- **The orchestrator** — no UI or model: the state machine, races (spamming
  Send, Stop→Send, dropping by `generation_id`), the agentic loop,
  `max_tool_rounds`, sampling priorities, "take back the last exchange" logic.
- **UI** — pure logic: applying an `AppEvent` sequence to the projection,
  markdown/LaTeX rendering, pure functions (`chunk_batch`,
  `format_conversation`, `rag_command::parse`, word wrap).

Status (CLAUDE.md): the M0–M9 plan plus extensive post-M9 work is done;
**729 unit tests green**, **25 `#[ignore]` smoke tests** run against a live
Gemma 4 31B + bge-m3 stack (`llama-server`) — 25/25 green (basic Gemma smoke
tests + end-to-end self-model/notes/narrative tests).

---

*This document describes the implementation of `mindfork-rs`. The source of
truth for "what/why" is [spec.md](../spec.md); recorded decisions are in
[ADR](decisions/); the implementation log is in [docs/journal/](journal/) and
the current status in [CLAUDE.md](../CLAUDE.md).*
