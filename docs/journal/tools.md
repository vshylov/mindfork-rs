# Journal — Tool system

The `Tool` contract and the tools built on it: files, web search and page fetch, the Python sandbox, MCP servers, speech, YouTube, the control tools, and the confirmation gate in front of the dangerous ones.

**Reference documents for this area:** architecture.md §8, spec.md §9

Entries are verbatim and in chronological order, moved here from the CLAUDE.md
journal (see [docs/history/documentation-refactor.md](../history/documentation-refactor.md)). They record what was done,
why, what was measured and what was rejected — the reasoning behind the code, not
its current shape. For the current shape read the reference documents named above;
for the traps that recur across areas read [lessons.md](../lessons.md).

## Entries (114)

- Post-M9: new tools — files, fetch_url, calculator, date/time (done)
- Post-M9: conversation control tools (followup / rewrite) (done)
- Post-M9: Python sandbox on Wasmer/WASIX — Phase 1 (sidecar scaffolding) (done)
- Post-M9: Python sandbox on Wasmer/WASIX — Phase 2 (asset provisioning) (done)
- Post-M9: Python sandbox on Wasmer/WASIX — Phase 3 (hardening/polish) (done)
- Post-M9: Python sandbox — OS-level memory limit (Windows Job Object) (done)
- Post-M9: Python sandbox — pandas in the starter set (done)
- Post-M9: plugins — stage 1: generic import (the mindfork-import format) (done)
- Post-M9: plugins — stage 2: MCP client probe (GO) (done)
- Post-M9: plugins — stage 3a: MCP host core (done)
- Post-M9: plugins — stage 3b: MCP host (TOFU, UI, i18n, docs, ADR) (done)
- Post-M9: chat message speech (TTS) — OpenAI/Gemini/external (done)
- Post-M9: Python sandbox — beautifulsoup4 in the starter set (done)
- Post-M9: confirmation before dangerous tool calls (done)
- Post-M9: the assistant can watch a YouTube video (`youtube_watch`) (done)
- Post-M9: YouTube stage 2 — the words, as a chat attachment (done)
- Post-M9: `youtube_watch` — a degraded answer has to close the door (done)
- Post-M9: MCP servers in the settings window (done)
- Post-M9: MCP servers — secrets for the `env` map and JSON import (stage 2, done)
- Post-M9: page fidelity for `fetch_url` (+ two neighbouring traps) (done)
- Post-M9: images returned by MCP tools (done)
- Post-M9: an address policy for model-chosen URLs (done)
- Post-M9: cross-chat search for the assistant (`chat_search`/`chat_read`) (done)
- Post-M9: `chat://` as the one address of a conversation (done)
- Post-M9: the code workspace — stages 0 and 1 (done)
- Post-M9: the code workspace — stage 2, editing and the journal (done)
- Post-M9: the code workspace — stage 3, the build/run/test command slots (done)
- Post-M9: the code workspace — stage 5, the semantic index, measured and rejected (done)
- Post-M9: the change journal followed the chat, not the project (done)
- Post-M9: the code workspace's loose ends (done)
- Post-M9: sub-agent chats, PR 2 — the sub-agent with the agent's tools (done)
- Post-M9: `web_search` said "no results" while it was blocked, again (done)
- Post-M9: `web_search` keyed providers — Tavily (done)
- Post-M9: the two-agent dialogue — research and the stage-0 live probe (done)
- Post-M9: `run_dialogue` — the directed dialogue, stage 1 (done)
- Post-M9: `run_dialogue` — the live transcript, stage 2, track complete (done)
- Post-M9: `get_llm_name`/`get_llm_history` — the language model, named and dated (done)
- Post-M9: the Python package pinned exactly — a selector is a range (done)
- Post-M9: the language-model history, seeded from the chats that predate it (done)
- Post-M9: the web tools become opt-in, and the one download outside the lock list (done)
- Post-M9: parallel sub-agents — stage 2, the round's parallel group (track complete)
- Post-M9: concurrent ordinary tools — the round's read-only calls run at once (done)
- Post-M9: admission by budget — the unified KV pool never overfilled by the app (done)
- Post-M9: the parked-set bound of the RAM prompt cache, measured (done)
- Post-M9: the parked-set bound on Gemma 4 31B, measured on a rented L40S (done)
- Post-M9: sub-agents in the background — a run that outlives its turn, stage 1 (done)
- Post-M9: sub-agents in the background — the stop key, the unread mark, and Gemma (stage 2, done)
- Post-M9: background dialogues — a directed scene that outlives its turn (done)
- Post-M9: `ToolOutcome.wrote` — a memory writer reports its write (done)
- Post-M9: `ToolOutcome.prefill` and the page summary's request — reasoning muted, usage recorded (done)
- Post-M9: the dialogue's director on Gemma's template — the checkpoint's history must alternate too (done)
- Post-M9: a fetched page is read in its own encoding (done)
- Post-M9: local files are read in their own encoding (done)
- Post-M9: a fetched page's attachment is named after the page (done)
- Post-M9: Python sandbox — the starter set grows: sympy, lxml, openpyxl, matplotlib and more (done)
- Post-M9: the sandbox's packages, packed read-only (done)
- Post-M9: sandbox file exchange — stage 2, files out of the sandbox (done)
- Post-M9: sandbox file exchange — stage 3, files into the sandbox (done)
- Post-M9: sandbox file exchange — stage 4, opening a file in the system (done)
- Post-M9: sandbox file exchange — stage 5, the local interpreter joins the contract (done)
- Post-M9: a withheld server image is stated, and stated in words that work (done)
- Post-M9: the rest of the withheld-image family gets the clause that works (done)
- Post-M9: a handle means one file for the whole turn (done)
- Post-M9: an image is installed only after it has started (done)
- Post-M9: the same bytes put a missing copy back (done)
- Post-M9: two letters are not a format, and an invisible mark is not a name (done)
- Post-M9: the `files` argument is read once, and the result stops listing (done)
- Post-M9: a process the script leaves behind stops deciding the call (done)
- Post-M9: the "show charts" switch is shown in local Python mode too (done)
- Post-M9: one name means one file — the fold, the empty cut, and the numbering (done)
- Post-M9: `/file open` — whose file, which chat, and the folder's invariant (done)
- Post-M9: sandbox job hygiene — off the runtime's threads, a failed collection said, bounded setup steps (done)
- Post-M9: a memory limit for the local interpreter — the sandbox's Job Object, a field of its own (done)
- Post-M9: a test that believed a runtime's drop waits for its blocking pool (done)
- Post-M9: the files argument gets the caps the output side had — T8 amended (done)
- Post-M9: a process's own lines stop opening sections of the console card (done)
- Post-M9: an attached original is stored off the command loop, and only listed on it (done)
- Post-M9: a file a call wrote carries the mark of a download — Protected View for workbooks and documents, not a CSV (done)
- Post-M9: the confirmation popup says a call over the files cap will be refused (done)
- Post-M9: the withheld-chart smoke sends the console a call returns, re-measured (done)
- Post-M9: a chart's line no longer says it was shown to a model that takes no images (done)
- Post-M9: safe defaults 2a — the file tools need a root and never reach the app's own folders (done)
- Post-M9: safe defaults 2b — the sandbox's network is public-only, and model-driven children lose the keys (done)
- Post-M9: a streamed MP3, and a decoder that trusted its first frame (done)
- Post-M9: `youtube_watch` with a provider that reads the whole video (done)
- Post-M9: `youtube_watch` on a Gemini model without the `minimal` thinking level (done)
- Post-M9: a dialogue staged once, and a round limit that ends in prose (done)
- Post-M9: `summary_usage_e2e_live` reads its JSON page from a fixture (done)
- Post-M9: a background run is started by its call, not by the reply (done)
- Post-M9: the withheld-image notes hold on Qwen (done)
- Post-M9: the chart smoke sends the tool the app sends (done)
- Post-M9: a file written beside out/ is named (done)
- Post-M9: follow-ups the companion plans — companion stage 3, C4 (a) (done)
- Post-M9: a companion's own voice, and replies spoken as they land — companion stage 5, C7 (a) (done)
- Post-M9: a companion reachable from Telegram — companion stage 6 B, the bridge (done)
- Post-M9: pictures from the phone — companion stage 6 B, the bridge's second half (done)
- Post-M9: the follow-up hold test, read at the due minute (done)
- Post-M9: voice notes from the phone, and replies in voice — companion stage 6 C (done)
- Post-M9: speech without pauses between a reply's blocks (done)
- Post-M9: a stalled speech request asked again (done)
- Post-M9: image generation — the stage-0 probe (done)
- Post-M9: image generation — stage 1, the slot and the tool (done)
- Post-M9: image generation — stage 2, the phone (done)
- Post-M9: image generation — stage 3, xAI, the picker and the command (done)
- Post-M9: a word found nowhere no longer empties a search; two-letter words are searched (done)
- Post-M9: the branches told to the tools, and a reader (done)
- Post-M9: a search of the parked branches — `branch_search` (done)
- Post-M9: MCP — the result shapes the client lost, and why a server stopped (done)
- Post-M9: MCP — an edit restarts only the server it changed (done)
- Post-M9: MCP — a changed catalog holds only the tools that changed, and names them (done)
- Post-M9: MCP — a window shows a held tool's old and new text before it is confirmed (done)
- Post-M9: `mindfork import` refuses a message without text (done)
- Post-M9: Python sandbox — thirteen packages updated, and `setup` replaces an old version (done)
- Post-M9: Python sandbox — CPython 3.13.15 in place of a release candidate (done)

### Post-M9: new tools — files, fetch_url, calculator, date/time (done)
- **Four new tools** (`features/tools/`), all following the existing `Tool`/
  `ToolContext`/`ToolOutcome` contract (no `Chat` mutation, a tool error → result
  text, not a panic):
  - **Files** (`fs.rs`): `fs_read`/`fs_write`/`fs_list` — read/write (with `append`)/
    listing of local files via `tokio::fs`. Under a **new global switch
    `tools.fs_enabled`** (off **by default**, like Python: the tool can
    read/overwrite any file). Optional **sandbox `tools.fs_root`**:
    if set, all paths are canonicalized and must lie inside the root (`FsRoot::
    resolve`: for existing paths — `canonicalize`, for a new file — `canonicalize`
    the parent + the name; `starts_with(root)` catches escape via
    `..`/an absolute path). Limits: reading ≤50k chars, listing ≤500 entries. UTF-8-lossy (there's nothing
    to read a binary with).
  - **`fetch_url`** (`fetch.rs`): page fetch via its own `reqwest` client
    (browser headers) → readable-text extraction (**reuses
    `web::extract_readable`** — made `pub(crate)`: `extract_readable`,
    `truncate_chars`, `USER_AGENT`, `ACCEPT_HTML`, `ACCEPT_LANGUAGE`) → summarization
    through `ctx.engine` as an independent single-turn request (like `call_subagent`: no
    history/tools, a token limit of 768, a 90s timeout). The `focus` argument
    focuses the summary; `summarize=false` → the extracted text without the model;
    a summarization failure → graceful degradation (returns the extracted text). Gated by
    **`web_enabled`** (network access, like `web_search`). Requires `http(s)://`.
  - **`calculate`** (`calc.rs`): its own **recursive-descent evaluator**
    (no new crates) — `eval(&str) -> Result<f64>` (pure, testable):
    a lexer + parser `expr/term/factor/unary/atom`, precedence, right-associative
    `^`, unary minus, `%`, parentheses, exponential notation, constants
    (`pi`/`e`/`tau`) and functions (`sqrt`/`cbrt`/`abs`/`exp`/`ln`/`log`(+base)/
    `log2`/trigonometry/`atan2`/hyperbolic/`floor`/`ceil`/`round`/`min`/`max`/
    `pow`). No I/O, **not gated**.
  - **`current_time`** (`datetime.rs`): local time + UTC (`chrono::Local`/`Utc`,
    default features already include `clock`); a `format` argument — a `strftime`
    string (an invalid spec is caught via `write!`+`DelayedFormat`, no panic).
    No I/O, **not gated**.
- **Reconciling tools for existing profiles** (`features/profiles.rs::
  reconcile_tools`, a new `Profile.known_tools` field, `#[serde(default)]`): profiles
  store a snapshot of `enabled_tools`, so tools added to the application
  **didn't show up** for already-saved profiles (the model only saw the old set and
  kept reaching for `python_exec` for everything — the symptom that surfaced this).
  `reconcile_tools` enables the profile's tools from `default_tool_ids` that it doesn't
  "know" yet (not in `known_tools`), and records them as known; tools **disabled by the user
  are not re-enabled** (they're in `known_tools`). For a profile without `known_tools` (created
  before the registry existed), the base of "known" is the current `enabled_tools`, so only
  truly new tools get added. Called during `bootstrap` (for each
  loaded profile, and on change — `upsert_profile`) and in `profiles::create`
  (a new profile gets the full current set right away). Idempotent.
- **Plumbing**: IDs added to `default_tool_ids` (meaning they automatically appear in
  the profile toggle catalog `screens/settings.rs::tool_catalog`); `effective_tool_ids`
  got a **4th parameter `fs_enabled`** and gates `web_search`+`fetch_url` via
  `web_enabled`, `fs_*` via `fs_enabled` (call sites updated in
  `orchestrator/generation.rs`); `ToolConfig` got `fs_root`, threaded into
  `standard_registry` → `Fs*::new` (from `build_registry`, `orchestrator/mod.rs`).
  `ToolSettings` extended with `fs_enabled`/`fs_root` (`#[serde(default)]` → without migration).
- **Settings UI** ("Tools" section): a "File access" toggle (`FieldId::TFs`)
  and "Files: sandbox directory" text field (`FieldId::TFsRoot`) with description tooltips
  (`field_description`). The safe `calculate`/`current_time` have no switches.
- **Tests**: pure (`calc::eval` — precedence/exponent/functions/errors; `datetime`
  rendering with injected time; `fs` sandbox/roundtrip/append/listing on a tempdir;
  `fetch` refusal on non-http and building a single-turn request with `focus` via a
  capturing backend). Network/real ones — `#[ignore]`. **472 tests green** (+37),
  clippy/fmt clean.

### Post-M9: conversation control tools (followup / rewrite) (done)
- **Two optional tools** (`features/tools/control.rs`, spec §9.3.3),
  letting the model control the structure of its own response:
  - **`send_followup_message`** ("write another message") — the assistant finishes
    the current message, calls the tool, and writes a **second reply** as a separate
    bubble right after the first.
  - **`rewrite_current_message`** ("rewrite my current message") — if partway through it realizes
    it answered incorrectly: the text accumulated in the current round is **discarded**, and
    the next round is written from scratch. The discarded content (assistant + tool) goes into
    `Chat.deleted` (like `Ctrl+E`/`Ctrl+R`) for manual recovery.
- **This is control flow, not an ordinary tool**: the client-side
  agentic loop itself recognizes it (`app/orchestrator/generation.rs`), not `Tool::invoke` (the
  `Tool` implementations only exist for the schema/registration/gating; `invoke` returns the same
  "permission" text that the loop synthesizes). Tool-calling protocol alternation
  isn't broken (`assistant(tool_call) → tool → assistant`), **no synthetic user turn is
  introduced** (by agreement — simpler and more reliable).
- **Optional, off by default**: not in `default_tool_ids` (→ `reconcile_tools`
  doesn't enable them for existing/new profiles), but present in a new catalog
  `all_tool_ids` — `screens/settings.rs::tool_catalog` builds profile toggles from
  it. The loop recognizes a control call **only if it's actually enabled** in
  the profile (`allowed_has`), otherwise — a plain refusal. `effective_tool_ids` doesn't
  touch them (they pass through `_ => true`).
- **A separate bubble** — a `Message.new_bubble` flag (`#[serde(default,
  skip_serializing_if)]` → without migration): `from_messages` (`widgets/message_feed.rs`)
  doesn't merge a flagged message into the previous assistant block. Internal
  tool blocks for control tools in the feed are **hidden** (`from_message` filters
  by `control::is_control_tool`).
- **Live stream ↔ reload**: new events `AppEvent::AssistantContinue`
  (followup: finish the bubble, start a new one) and `AssistantRewrite` (discard
  the accumulated text of the current bubble) — `screens/chat.rs::continue_assistant`/
  `rewrite_assistant`. In the generation loop, `pending_new_bubble` sets `new_bubble` on
  the next domain assistant message; a rewrite round doesn't consume it and puts the
  discarded content into `GenResult.deleted` → `handle_done` calls `chat.record_deleted`.
- Every call = one round (`max_tool_rounds`, a backstop against endless extra messages/
  rewrites). Tests: pure (`control` names/text; `from_messages` two bubbles
  + hiding the control block + regular merging still works), live (`chat.rs`: followup
  two bubbles == reload, rewrite discards the partial), integration for the orchestrator
  (followup → 4 messages with `new_bubble`; rewrite → the discarded content in `deleted`).
  **511 tests green**, clippy/fmt clean.
- **Verified on live Gemma 4 12B and Qwen 3.6 27B** (`llama-server`, `--jinja`): three
  `#[ignore]` smokes green on both — the client-level one
  (`client.rs::control_tools_are_callable`: the model actually calls
  `send_followup_message`) and two end-to-end orchestrator ones through a real
  `OpenAiClient` (`tests.rs::followup_tool_e2e_live` → history `user →
  assistant(followup) → tool → assistant(new_bubble=true)`; `rewrite_tool_e2e_live`
  → the discarded round in `Chat.deleted`, the final history clean). Run:
  `MINDFORK_ENGINE_URL=…/v1 cargo test … -- --ignored --nocapture --test-threads=1`.
- **Observation**: both models readily call `send_followup_message`; a call to
  `rewrite_current_message` is more sensitive to the prompt (Qwen, given a soft "little
  scenario" phrasing, would simply write an incorrect answer without calling the tool — required
  explicitly marking the call as a mandatory step). This is about **model behavior**
  on the counter-natural request "answer incorrectly, then rewrite," not about the mechanism: once
  a model actually calls the tool, discarding/archiving work the same. In real
  use the tool triggers naturally (the model itself realizes it made a
  mistake), and its description is neutral.

### Post-M9: Python sandbox on Wasmer/WASIX — Phase 1 (sidecar scaffolding) (done)
- **`python_exec` gained two modes** ([docs/research/python-wasmer-sandbox.md](../../docs/research/python-wasmer-sandbox.md)):
  **Wasmer** (the default) — an isolated WASIX sandbox via a **`wasmer` sidecar**
  (a binary next to the app, not embedded in the exe — the Phase 0 §9.7 decision: embedding V8 in
  a dll would pull LLVM/libclang+a static V8 into our build, whereas killing a sidecar
  process is clean); **Local** — the previous system interpreter. Branch `spike/python-wasmer-sandbox`. User
  decisions: `python_enabled=false` (a master gate, as before), network in the sandbox
  `=true` with a toggle.
- **`shared/sandbox.rs`** — a `SandboxRunner` contract behind a trait (`availability`/`run`;
  `MockSandbox` for tests, the `EngineBackend` pattern) + a real `WasmerSandbox`:
  locates the binary (env `MINDFORK_SANDBOX_WASMER` → `data/sandbox/wasmer[.exe]`), a
  CPython source (env → `data/sandbox/python.webc` → the registry package `python/python`), launches via
  `tokio::process` (`wasmer run --v8 [--net] --volume HOST:GUEST --env … <python> --
  /w/job.py`), captures stdout/stderr, a timeout+`kill_on_drop` (python runs INSIDE
  the wasmer process — in-process V8, killing wasmer itself stops the code). Pure,
  testable `build_wrapper`/`build_args`. **The code wrapper carries a `setsockopt` shim**
  (a Phase 0 finding: WASIX doesn't implement `TCP_NODELAY` → `EINVAL`, while http.client/requests
  always sets it; the shim mutes it → requests/urllib work). The task script lives in a
  temp directory (`JobDir` with auto-cleanup via `Drop`, no `tempfile` runtime
  dependency). `site-packages/` is mounted at `/sp` (PYTHONPATH) when present.
- **`features/tools/python.rs`** — an enum dispatcher over `PythonMode`: the id `python_exec`
  **stays the same** (a stable wire protocol), `description()` varies by mode+network
  (in Wasmer it lists the packages — the model uses it more readily). A shared `format_output_parts`
  serves both paths → the feed's presenter (`present::parse_console`) untouched. A graceful
  "sandbox unavailable" when the binary is missing (the `UnavailableEmbedder` pattern).
- **Config** (`shared/config.rs`): `PythonMode{Wasmer(default)/Local}` (serde lowercase,
  `ALL`/`label`/`cycle` like `FlashAttn`); `ToolSettings += python_mode/
  python_net_enabled(default true)/python_wasm_timeout_secs(default 30)` (all `#[serde(default)]`
  → old `settings.json`s need no migration). `python_enabled` stays `false`,
  `python_path` — Local. `ToolConfig`/`build_registry` pass through the mode/network/timeout +
  `sandbox_dir` (from `Paths::sandbox_dir` = `data/sandbox/`; `JsonStore::sandbox_dir`
  delegates — no edits needed at every `OrchestratorDeps` call site).
- **Settings UI** (the "Tools" section → the "Python" group): a Choice mode field (`TPythonMode`) +
  the `python_enabled` toggle + **mode-driven visibility** (the interpreter path — only
  Local; network+timeout — only Wasmer), via field_spec/catalog (a precedent from managed/
  cloud); description hints. New `FieldId`s: `TPythonMode`/`TPythonNet`/
  `TPythonWasmTimeout`.
- **Tests**: sandbox (`build_wrapper` carries the shim; `build_args` ordering/net/mounting
  HOST:GUEST; `wasmer_in_dir`; availability Ready/Missing; the python fallback to a package);
  python (the Wasmer/Local dispatcher via `MockSandbox`; timeout/unavailability; the output
  format; `description` by mode); config (defaults + `PythonMode` serde/cycle);
  settings (mode-driven visibility of the Python group + cycling the mode). **963 unit tests
  green** (+16), clippy `-D warnings`/fmt clean. A live `#[ignore]` smoke,
  `runs_real_python_in_sandbox`, run against real `wasmer 7.2.0` (Windows):
  `print('hello sandbox')` executed inside the sandbox.
- **Next — Phase 2**: `mindfork sandbox setup` (download `wasmer` + `python.webc` +
  wheels from a lock list: numpy from the wasix index, the requests stack from PyPI), a
  cache of the compiled module, a first-run banner; `#[ignore]` smokes for numpy/requests/
  Cyrillic/timeout. **Phase 3** — resource limits, a "one task" gate, ADR 0005.

### Post-M9: Python sandbox on Wasmer/WASIX — Phase 2 (asset provisioning) (done)
- **`mindfork sandbox setup`** — a clap subcommand (`Sandbox{Setup{--force}}`, like
  `backup`/`restore`): installs the Python sandbox into `data/sandbox/` **out of the box**
  (user's decision — auto-download). Its own tokio runtime (network async outside
  the TUI) + a single-instance guard; progress printed to stdout. Idempotent: existing
  assets are skipped, `--force` re-downloads.
- **`features/sandbox_setup.rs`** — a pure core + a thin network layer. Provisioning via
  a **lock list with exact URL+sha256** (`ARCHIVES`/`WHEELS` — consts in the repo, resilient
  to "latest"): (1) the **`wasmer`** binary — a platform tar.gz from GitHub (by
  `std::env::consts::OS/ARCH`), a streamed download with incremental sha256 (the large
  archive isn't buffered), unpacked with `flate2` (pure Rust)+`tar` into `data/sandbox/wasmer-dist/`;
  (2) **`python.webc`** — via `wasmer` itself (`wasmer package download python/python -o … --wasmer-dir`)
  (home/cache under the sandbox, not `~/.wasmer`); (3) **wheels** — numpy from
  `pythonindex.wasix.org` (a native wasix wheel), the requests stack (requests/urllib3/
  certifi/idna/charset_normalizer) from PyPI (`py3-none-any`) → verify sha256 → unpack
  the zip into `site-packages/` **without pip/host Python** (protection against zip-slip via
  `enclosed_name`, as in `backup`). Pure, testable `archive_for`/`verify_sha256`/`hex_lower`/
  `unpack_wheel`/`extract_targz`.
- **Compilation cache** (`shared/sandbox.rs`): `WasmerSandbox::run` sets the env var
  `WASMER_CACHE_DIR=<dir>/cache` — the first run compiles python.wasm (seconds),
  afterward a warm start from the cache, self-contained.
- **A shared binary resolver** `shared::sandbox::locate_wasmer(dir)` (a direct
  `<dir>/wasmer[.exe]` for a manual install → `wasmer-dist/bin/wasmer[.exe]` after
  setup) — a single source of truth about the layout for the runtime (`WasmerSandbox`) and
  provisioning (`sandbox_setup`).
- **Dependencies**: `flate2` (already a transitive dep; miniz_oxide, no C), `tar`, `sha2` —
  all pure Rust.
- **Deferred to Phase 3** (by scope): a first-run banner (compilation progress
  tool→UI — needs an event pipe, the setup command prints progress to stdout); resource
  limits; a "single task" gate; revisiting the `python_enabled` default (setup is now one
  command).
- **Tests**: sandbox_setup (archive selection by platform; `verify_sha256`/`hex_lower`;
  `unpack_wheel` on a crafted zip; `extract_targz` round-trip on a synthetic tar.gz;
  the lock list covers numpy+the requests stack, all URLs https + sha256 64-hex);
  `locate_wasmer` (direct + wasmer-dist, direct takes priority). **969 unit tests green**
  (+6), **39 `#[ignore]`** (+5 live smokes), clippy `-D warnings`/fmt clean.
- **Run against a real rig** (Windows 11, wasmer 7.2.0): `mindfork sandbox setup`
  downloaded and unpacked everything (wasmer 206MB → `wasmer-dist/bin/wasmer.exe` 90MB, python.webc
  44MB, 6 wheels, all sha256 matched). **8 live smokes green** (`MINDFORK_SANDBOX_DIR`
  pointed at the provisioned dir): numpy 2.3.2 (matmul/sum via dynamic linking of native
  `.so`), requests HTTPS 200 (with network access), requests blocked with no network access, Cyrillic,
  timeout kill (`while True: pass` → "exceeded the time limit"), basic sandbox/local.

### Post-M9: Python sandbox on Wasmer/WASIX — Phase 3 (hardening/polish) (done)
- **Locked in by a decision**: [ADR 0005](../../docs/decisions/0005-python-sandbox-wasmer.md)
  (the `wasmer`/WASIX sidecar behind `shared/sandbox.rs`; the security/resource posture;
  defaults). Track outcome (Phases 0–3): the Python sandbox works out of the box.
- **A "one task at a time" gate** (`shared/sandbox.rs`): `WasmerSandbox` gained
  an `Arc<Semaphore>` (1 permit); `run` does a `try_acquire` **before** resolve/spawn
  — a concurrent call is rejected immediately ("the sandbox is busy with another task").
  Defense in depth against process/thread leaks and predictable load (in the normal
  agentic loop calls are already sequential). The permit is held for the duration of `run`,
  released on completion/timeout.
- **Warming the compilation cache at install time** (`features/sandbox_setup.rs::warmup`,
  best-effort at the end of `setup`): a single `import numpy` run through a real
  `WasmerSandbox` compiles `python.wasm` (+ numpy's native `.so`) into
  `<dir>/cache`, so **the first real tool call is warm** — no
  multi-second compilation in front of the user. This **replaces** the planned
  "first-run banner" (no tool→UI progress pipe needed): there's no cold start
  on the first call anymore. A warmup failure doesn't fail the install.
- **No RAM limit — deliberately not done**: the `wasmer` CLI has no memory/fuel/
  metering flag (only `--stack-size` and proposal toggles), and OS-level job objects/
  `setrlimit` are unsafe and platform-specific for a small payoff. The sandbox's resource
  posture: **timeout** (CPU) + **wasm32** (~4 GB address space) +
  the **single-task gate**; a hard RAM cap is groundwork (recorded in ADR 0005/spec §13.2).
- **`python_enabled` stays `false`** (a deliberate opt-in): the sandbox removes
  the original cause, but "enabled without assets" is worse than "disabled"; enabling is a step after
  `sandbox setup`. Recorded in ADR 0005.
- **Docs**: ADR 0005; spec §13.2 rewritten for the two modes + the resource posture, §9.3
  (the `python_exec` entry); install.md §4.1 (setup warms the cache); the ADR list in
  CLAUDE.md/architecture.md.
- **Tests**: the gate (`gate_rejects_second_concurrent_task` — holding the permit →
  rejection before spawn; `gate_permit_released_after_run` — the permit is returned).
  **971 unit tests green** (+2), **39 `#[ignore]`**, clippy `-D warnings`/fmt clean.
  Live run: `sandbox setup` warmed the cache (`import numpy`), smokes green.

### Post-M9: Python sandbox — OS-level memory limit (Windows Job Object) (done)
- **The "hard RAM cap" groundwork item from Phase 3 implemented** for Windows (on request). A new
  setting `tools.python_wasm_memory_mb: Option<u64>` (default **None** —
  opt-in): when set, the `wasmer` process is placed into a **Job Object** with
  `JOB_OBJECT_LIMIT_PROCESS_MEMORY`; exceeding it kills the process — **protects the host
  from OOM** on a runaway script.
- **Spike investigation** (scratchpad, a real wasmer): the Job Object limit works as a
  hard backstop; the failure **isn't graceful** (V8 "Fatal out of memory" on stderr, or a
  Python `MemoryError`), but the host is protected. **Baseline ~768 MB** — V8+CPython need
  that much to start (below it, the sandbox won't start), so a meaningful limit is ≥~1024.
  **The job handle is closed right after `AssignProcessToJobObject`** (the limit holds
  while the process is a job member) → the raw HANDLE isn't held across `await`, the future
  stays `Send`. **Not done on Unix**: `RLIMIT_AS` is unreliable with V8 (it reserves
  a large virtual address space, a low limit breaks startup) — there it's timeout + wasm32.
- **Implementation**: `WasmerSandbox::with_memory_limit(Option<u64>)` + `apply_memory_limit`
  (`#[cfg(windows)]` winapi via the `windows-sys` target dep; `#[cfg(not(windows))]` —
  a no-op with a debug log), called right after spawn. Threaded through `ToolSettings` →
  `ToolConfig` → `build_registry`. A UI field "Memory limit (MB, 0=none)" in the Python group
  (Wasmer mode) with a hint (Windows only, minimum ~1024).
- **Tests**: config (default None); UI (the field shown in Wasmer, hidden in Local). Live
  `#[ignore]`+`#[cfg(windows)]` smokes on the provisioned sandbox: `memory_cap_
  stops_runaway` (a 1 GB limit + a 3 GB alloc → failure, host intact) and `memory_cap_allows_
  normal_work` (a 2 GB limit doesn't get in the way) — **both green live**. **971 unit tests
  green**, **41 `#[ignore]`**, clippy `-D warnings`/fmt clean. ADR 0005 / spec §13.2
  updated.

### Post-M9: Python sandbox — pandas in the starter set (done)
- **pandas added to the `sandbox setup` lock list** (groundwork item "more packages";
  rounds out the planned numpy/pandas/requests starter set and makes the tool
  description accurate — it used to promise pandas, which wasn't there). `pandas 2.3.2`
  (a native wasix wheel) + pure PyPI deps (python-dateutil/six/pytz/
  tzdata) added to `WHEELS` (URL+sha256). **Warmup** switched to `import pandas` (pulls in
  numpy too — the heaviest compile path). **Verified live**: pandas imports
  under WASIX (DataFrame + aggregates; the first import takes ~11s to compile the `.so`, then
  it's warm). Smoke `pandas_in_sandbox` (`#[ignore]`) green; the `lockfile_wheels_*` test
  extended. **971 unit tests**, **42 `#[ignore]`**, clippy/fmt clean. The setup
  download grew ~10 MB (pandas ~8.7 MB + pure dep wheels).
- **Deliberately NOT added**: matplotlib (headless output is stuck inside the sandbox —
  useless), scipy (not in the wasix index yet), polars/PyTorch (announced, not yet
  in the index). Minor groundwork items (validating the minimum memory limit in the UI, a run on
  Linux/macOS) — out of the current scope.

### Post-M9: plugins — stage 1: generic import (the mindfork-import format) (done)
- **The first stage of the "plugin system" track** (research
  [docs/research/plugin-system.md](../../docs/research/plugin-system.md), decision points R1–R8
  accepted by the user 2026-07-17 per the recommendations; branch `feat/generic-import`,
  stacked on `docs/plugins-research` — general roadmap edits, a precedent from the linear
  installer stack). Importing from third-party apps moved from an importer for
  LameLLaMA hardcoded into the monolith to a **neutral documented exchange
  format**: an external (possibly private) converter emits a single JSON file — the app imports
  it with the command `mindfork import <file>`. The pattern "converter → a documented
  file → import" — precedents beancount/beangulp, KeePass, Netscape bookmarks
  (research §5); knowledge of the non-public LameLLaMA leaves the monolith.
- **The `mindfork-import` v1 format** ([docs/import-format.md](../../docs/import-format.md) —
  an external contract): `format`/`version` + `profiles[]` (key/name/language/
  system_message/greeting/character_names/sampling) + `chats[]` (key/profile_key/
  title/dates/messages with user|assistant|system roles) + an optional `settings`
  (sampling/interface). **Deliberately NOT the domain entities as-is** (R3): a dedicated,
  small format doesn't lock the internal schema (`deleted`, `reflected_upto`, …)
  into an external contract. Properties: **idempotency** — id = UUIDv5 of a stable
  `key` (separate namespaces for profiles/chats — the ASCII `mindfork import` + a tag;
  an optional explicit `id` for continuity with a prior import); **strict about
  structure** (a wrong `format`, a version newer than supported → a downgrade guard,
  a duplicate/empty `key`, a reference to a profile not in the file, an unknown role → a clear,
  localized error with coordinates) while **tolerant of extension** (unknown
  fields are ignored — evolution without a bump, mirroring `#[serde(default)]`); a BOM
  is dropped. Sampling parses straight into `SamplingConfig` (unknown knobs
  dropped); interface settings apply **partially** (only fields that are set —
  not overwriting the user's settings; a refinement over the previous wholesale approach).
  A chat's system message: an explicit field takes priority, else the first system message in the
  history (system messages aren't written to history — in mindfork it's separate from the messages).
- **`features/import.rs`** (replaced `features/migration.rs`, which was removed):
  pure `parse_import(json, loc)`/`import_file(path, loc)` → `ImportResult
  {profiles, chats, sampling, interface}`; `main.rs::run_import` as before
  (data_migration before opening storage, upserts, partial settings application).
  **CLI**: the subcommand `import <file>` replaces `import-lamellama <dir>` (R4 —
  remove it right away); running the old command gives **a hint about the
  replacement** (`cli.import.lamellama_removed`), not an "unknown command" error. i18n: 11 new
  `import.*` keys + `cli.*` edits (ru+en; the parity/no-dead/Cyrillic gates
  covered it automatically; a nuance — the test file isn't named `import.json`: the
  gate scanner picks up dotted literals with the bundle prefix `import.`).
- **Tests**: a golden fixture of the format (mirroring the spec's example, with intentional
  unknown fields), idempotency/separate namespaces, an explicit `id`,
  an explicit `system_message` taking priority, all validation errors (+ en localization with no
  Cyrillic), BOM/a missing file; CLI (import/the import-lamellama hint/
  help/column alignment). **1093 unit tests green** (+3: −8 migration,
  +10 import, +1 cli), 48 `#[ignore]`, clippy `-D warnings`/fmt clean.
- **No live engine run required** (a file operation without the engine/memory);
  instead — **a manual smoke against the real binary** in an isolated directory
  (a portable `data/` next to the exe): importing 1 profile + 2 chats → all fields land
  correctly (language/greeting/profile sampling, system from history, thoughts, partial
  settings: `temp=0.7`, `theme=dark`, spellcheck untouched); **a repeat import is
  idempotent** (same UUIDs, overwrite + `.bak`, no duplicates);
  `import-lamellama` — a localized hint; `--help` — even columns.
  Importing real LameLLaMA data (226 chats) — pending a private
  converter (outside this repo; the ready wire types from the old `migration.rs`
  are portable into it as-is).
- **Next**: the `spike/mcp-client` probe (stage 2 of the track, go/no-go on a live
  Gemma 4) → `feat/mcp-host` (stage 3). See the plan in research §7.

### Post-M9: plugins — stage 2: MCP client probe (GO) (done)
- **A probe for the "plugins" track** (stage 2 of the plan, branch `spike/mcp-client` —
  stacked on `feat/generic-import`): a go/no-go check for "a live local model
  correctly calls tools of a real MCP server via our agentic-loop machinery".
  Verdict — **GO** (results in the research doc
  [docs/research/plugin-system.md §9](../../docs/research/plugin-system.md)), stage 3
  (`feat/mcp-host`) unblocked.
- **Mini-client `shared/mcp.rs`** (tools-only, stdio, target revision 2025-11-25;
  in the probe the module is under `#[cfg(test)]` — not compiled into the binary, it
  enters the binary at stage 3): transport is decoupled from the process —
  `McpConnection::over` works over any `AsyncRead`/`AsyncWrite` (protocol unit
  tests on `tokio::io::duplex` without processes), `McpClient::spawn` adds the
  subprocess (`CREATE_NO_WINDOW`, continuous stderr drain to the log — otherwise a
  filled pipe would block the server, a shutdown ladder "close stdin → wait → kill",
  `kill_on_drop`). Protocol: `initialize` (we send 2025-11-25, we accept any counterpart
  version — the tools subset has been wire-stable since 2024-11-05) →
  `notifications/initialized`; `tools/list` with `nextCursor` pagination; `tools/call`
  (text blocks concatenated, non-text → a placeholder, `isError` surfaced); we reply to
  `ping` with an empty result and `-32601` to any other server request (silence would
  hang a well-behaved server); `notifications/cancelled` on request timeout; **garbage
  lines on stdout are skipped with a warn** (field-host pitfall #1), unknown
  notifications are ignored.
- **Protocol unit tests** (5, against a scripted fake server over duplex):
  handshake + pagination + a call; banner garbage before JSON doesn't break the
  connection; ping→an empty result and a sampling request→`-32601` (checking
  client-side responses from the server's point of view); a timeout sends
  `notifications/cancelled` with reason=timeout; a JSON-RPC error surfaces as text.
- **Live smoke — GO** (`gemma_reads_file_via_mcp_filesystem_server`,
  `#[ignore]`; Gemma 4 31B q4, an external `llama-server --jinja` on a nearby machine
  + **a real third-party** `npx @modelcontextprotocol/server-filesystem`): the
  `secure-filesystem-server 0.2.0` server confirmed protocol **2025-11-25**;
  **14 tools, schemas ≈ 7 KiB** — the 16k context stays intact; the model called
  `read_text_file` with correct JSON arguments **on the very first round**, the result
  went out in the second round, the final answer uses the file's content;
  2 rounds, ~10 s, a clean shutdown. The smoke's manual mini-agentic-loop mirrors the
  orchestrator's mechanics (stream → `ToolCallAccumulator` → execution →
  `assistant_tool_calls`+`tool` messages → the next round). The "npx is a
  `.cmd` shim" pitfall was confirmed: on Windows, spawn via `cmd /c npx …`.
- **Refinements for stage 3 based on the probe's findings**: accept any counterpart
  protocol version (the 2025-11-25 server replies with our own version; a strict
  rejection isn't needed); the server config must accept both `cmd /c npx …`
  commands and direct exe paths. **1098 unit tests green** (+5), **49 `#[ignore]`**
  (+1), clippy `-D warnings`/fmt clean.

### Post-M9: plugins — stage 3a: MCP host core (done)
- **Stage 3 of the "plugins" track** (docs/research/plugin-system.md §4.4–§4.7, §7;
  part 3a — the core; branch `feat/mcp-host`, stacked on `spike/mcp-client`): MCP
  servers are launched by the app from config, their tools become full-fledged
  `Tool`s in the registry, called by the standard agentic-loop. UI polish
  (statuses/descriptions in settings, TOFU catalog pinning), i18n chrome, and docs
  (spec/architecture/README/install/CHANGELOG/ADR) — stage 3b.
- **`shared/mcp.rs` graduated from `#[cfg(test)]` into the binary** and grew into a
  host: a monitor task owns the `Child` (`kill`/`exited` tokens, mirroring
  `managed.rs`; the client's `Drop` arms `kill`, a grace period for a self-initiated
  exit after closing stdin); **Job Object kill-on-close** (Windows, borrowed from
  `sandbox.rs`) — a process tree (`cmd /c npx` → `node`) doesn't outlive app
  exit/crash; spawn accepts an **env map** (already-resolved pairs); **`.bat`/`.cmd`
  are forbidden** as the server command (`forbidden_batch_command`, BatBadBut
  CVE-2024-24576 — `cmd /c npx …` and direct exes are allowed);
  `request_cancellable` — cancelling via the token sends the server
  `notifications/cancelled` (reason=cancelled, mirroring the timeout);
  `list_tools`/`call_tool` moved onto `McpConnection` (testable on a duplex without
  processes); `shutdown(self)` simplified to "drop + wait for exited".
- **Config `config.mcp`** (`McpSettings`, `#[serde(default)]` → no migration): a
  master switch `enabled=false` (like Python) + `servers[]` (an `id` slug /
  `command` / `args` / an `env` map of the **names** of source env vars — secrets
  never enter `settings.json`, per R8 / `enabled` / `tool_timeout_secs`=60 /
  `max_result_chars`=20k).
- **Wrapper `McpTool: Tool`** (`features/tools/mcp.rs`): id
  `mcp__<server>__<tool>` (a sanitizer `[A-Za-z0-9_-]`, ≤64 — truncation + a hex
  tail derived from the full name against collisions); the description/schema —
  **a server snapshot, not localized** (an i18n boundary, like engine probe
  errors); `invoke` → `tools/call` with a per-call timeout and `ctx.cancel`; the
  result **is clipped** (`max_result_chars`, a localized marker
  `tool.mcp.result_truncated`); `isError` with empty text → a clear marker.
  Group `ToolGroup::Plugins` (ALL=9) + gate `ToolGate::Mcp`;
  `enabled_by_default=false` (**double opt-in**, per R7 — `reconcile_tools`
  doesn't auto-enable it); labels are interned as `&'static str`
  (`ToolInfo.label`; a precedent — interning i18n language codes).
- **`effective_tool_ids` += `mcp_enabled`**: `mcp__*` tools are gated by the
  master switch **by prefix** — they're dynamic, absent from the static `CATALOG`
  (a `CATALOG` lookup is impossible). A 6th parameter, all call sites updated.
- **Cancellation in `ToolContext`** (a small refactor, useful for native tools too):
  `TurnInfo`/`ToolContext` now carry `cancel: CancellationToken` (a clone of the
  generation task's / background loop's token); the agentic-loop wraps
  `registry.invoke` in a **`select!` with the token** — Esc isn't blocked by a
  long-running tool (MCP/network); a cancelled call yields the result
  `loop.tool_cancelled`, after the round the loop ends the turn as `Cancelled`
  (accumulated output preserved). The MCP call itself notifies the server
  (`notifications/cancelled`) in that case; for other tools the select is a
  safety net.
- **`McpManager`** (`app/orchestrator/mcp.rs`, mirroring `EngineManager`): spawns
  enabled servers as **background tasks** (command handlers stay synchronous) →
  events `Ready{conn,tools}`/`Failed{reason}`/`Exited` into the loop's internal
  channel `run`; **an epoch guard** — late events from shut-down servers (a
  "died before cancel" race) are dropped; config validation before spawn (slug
  id, non-empty command, batch ban) → `Disconnected(reason)`; a missing source
  env variable — warn+skip. **A restart budget** (the VS Code LSP pattern): a
  crash after readiness → restart, but ≤3 per 5 min, beyond that —
  `Disconnected` until settings are edited; a startup failure (`Failed`) isn't
  restarted (likely a config error). `rebuild_registry()` — the **only** path
  for rebuilding the registry (standard set + live MCP wrappers; previous
  `build_registry` call sites migrated); `config.mcp` edits go through the
  `RestartQueue.mark_mcp` debounce (a 4th flag); `Quit` shuts servers down
  (dropping slots → cancel → the shutdown ladder).
- **A dynamic catalog in the UI**: `AppEvent::Settings` += `mcp_tools:
  Vec<ToolInfo>` (a snapshot from the manager; `ChatScreen.settings_snapshot`
  became a 4-tuple `SettingsSnapshot`); `SettingsScreen::tool_catalog()` — an
  instance method (the static catalog + an MCP tail, `PTool` indices for the
  static part are stable; `default_fields` copies the MCP snapshot into the tmp
  screen). MCP tool toggles — grouped in the profile under "Plugins (MCP)" with
  an **honest gate** ("disabled globally: MCP servers"); the master toggle "MCP
  servers" — in the "Tools" section (`FieldId::TMcpEnabled`). Server statuses on
  screen — stage 3b.
- **Tests**: client (cancel → `notifications/cancelled`; `call_tool`
  concatenation/non-text placeholders; a batch-command ban, incl. in `spawn`);
  config (a partial server entry → defaults, round-trip); McpTool (the id
  sanitizer — short/long with a hex tail; character-based clipping +
  localization; invoke over a duplex fake; cancellation via `ctx.cancel`);
  manager (slug validation; the restart budget under paused time; Ready builds
  the catalog + a foreign epoch is dropped; Exited clears tools and respects the
  budget; a disabled/invalid server); orchestrator (Ready → a wrapper in the
  registry + `mcp_tools` in the Settings snapshot; Exited removes it from the
  registry); settings (MCP toggles in the profile with a gate; the master
  toggle). **1120 unit tests green** (+22), **50 `#[ignore]`** (+1), clippy
  `-D warnings`/fmt clean.
- **Live run — GO** (Gemma 4 31B q4, external `llama-server` + a real
  `npx @modelcontextprotocol/server-filesystem`): `mcp_filesystem_e2e_live` —
  **the full path through the orchestrator** (config with a server → `Ready` →
  profile toggles → a turn): 14 tools in the catalog, the model called
  `mcp__fs__read_text_file` and named the secret number from the file; the
  probe's client-level smoke (`gemma_reads_file_via_mcp_filesystem_server`) is
  green on the new API (protocol 2025-11-25, 2 rounds, ~5–8 s). A side lesson
  from the test: `wait_for` drains events — `ProfileList` (bootstrap) has to be
  pulled **before** waiting for the later Settings that carries the MCP catalog,
  otherwise the test hangs.
- **Deliberate boundaries of 3a** (→ 3b/future work): server statuses and
  viewing full tool descriptions in the UI, TOFU catalog pinning (a rug-pull
  detector), localization of status reasons (currently Russian, a technical
  layer), `notifications/tools/list_changed` (a catalog re-listing), non-text
  result blocks (placeholder), a per-server tool ceiling.

### Post-M9: plugins — stage 3b: MCP host (TOFU, UI, i18n, docs, ADR) (done)
- **Completion of the "plugins" track** (same branch `feat/mcp-host`, on top of
  3a): MCP host security and observability + a full docs package. The track
  (stages 1–3) is closed by **ADR 0007** "Plugins: MCP host + a neutral import
  exchange format"; behavior — spec **§9.6** (a new section).
- **TOFU catalog pinning** (a rug-pull detector / tool poisoning, per R7):
  `catalog_hash` (`features/tools/mcp.rs`) — sha256 over sorted (name+
  description+JSON schema) tools; determinism via sorting by name + ordered
  `serde_json` keys (BTreeMap). The pin — `McpServerConfig.pinned_catalog`
  (`#[serde(skip_serializing_if)]`; written by the **orchestrator**, not the UI;
  manually removing the field = resetting trust). Flow: first startup →
  auto-pin (`McpEventOutcome.pin` → `persist_mcp_pin` — a direct config write,
  NOT through `handle_update_config`, otherwise diffing `config.mcp` would loop
  restarts); a match → registration; **a mismatch** → the catalog is held in
  the slot (`PendingCatalog{conn,tools,hash}`), the tools are NOT handed to the
  model, status "catalog changed — please reconfirm". Confirmation: Enter on the
  server row → `SettingsIntent::ConfirmMcpCatalog` →
  `AppCommand::ConfirmMcpCatalog` → `McpManager::confirm` (registers + persists
  the new pin). A guard against a UI race: `handle_update_config` **inherits
  pins** by server id from the previous config when the UI snapshot doesn't
  carry them (a stale copy doesn't reset trust or trigger a false restart).
- **MCP host snapshot in the UI**: `McpSnapshot { tools: Vec<ToolInfo>, servers:
  Vec<McpServerSnapshot{id,status,tool_count,pending_catalog}> }`
  (`features/tools/mcp.rs` — FSD-clean for screens) replaced the bare
  `mcp_tools` in `AppEvent::Settings`; `handle_mcp_event` now emits settings on
  **any** event (live statuses), the registry only rebuilds when the catalog
  changes. `ToolInfo` gained `description: Option<String>` — the **full**
  description of an MCP tool (the server's own text; built-in tools have
  `None` — their descriptions live in the bundles).
- **Settings UI**: in the "Plugins (MCP)" group of the "Tools" section — server
  status rows (`ready · tools: N` / `connecting…` / a failure reason;
  read-only `FieldId::TMcpServer(idx)`); a server whose catalog has changed —
  warn + a hint "Enter: confirm". MCP tool toggles in the profile show the
  **full description** in the bottom panel on focus (a tool-poisoning antidote
  — descriptions go into the system prompt). For this, `FieldRow.description`
  was changed from `Option<&'static str>` to `Option<String>`
  (`describe(impl Into<String>)`; ~3 consumers adjusted) — dynamic server text
  isn't interned.
- **i18n of status reasons** (axis B): `McpManager::apply`/`handle_event`/the
  spawn task gained `loc` — config validation, the restart budget, "catalog
  changed", and `Failed` contexts — pulled from the bundles (`ui.err.mcp.*`,
  ru+en); server-row text — `ui.settings.mcp.*`. **Boundary**: the client's
  wire errors (`shared/mcp.rs`) — a technical layer (like HTTP client
  wrappers, i18n-cli §7), tool descriptions/schemas — server text (not
  localized).
- **Docs**: spec §9.6 (a full description of the subsystem), architecture §3 (a
  map: `shared/mcp.rs`, `orchestrator/mcp.rs`, `features/tools/mcp.rs`) + §8
  (the "Plugins (MCP)" group in the table, an implementation bullet), README (a
  feature block), install.md §4.2 (configuring servers with a jsonc example,
  `cmd /c npx`, TOFU), CHANGELOG (Added + Security), roadmap (MCP future work:
  HTTP transport, resources/prompts, list_changed, deferred schemas, a UI
  editor, …), ADR 0007 (+links from CLAUDE.md/architecture), status in the
  plugin-system.md research doc.
- **Tests**: manager (first startup auto-pins + returns the pin to persist; a
  changed catalog is held → confirm registers and returns the hash; a matching
  pin — no re-persisting; descriptions in `ToolInfo`); orchestrator (the pin
  persists to `settings.json`; a changed catalog doesn't reach the registry
  until `ConfirmMcpCatalog`; pin inheritance under a stale UI snapshot);
  settings (server rows + Enter confirmation only when pending; a full
  description in the toggle row). **1125 unit tests green** (+5 over 3a),
  **50 `#[ignore]`**, clippy `-D warnings`/fmt clean.
- **Live run — GO** (Gemma 4 31B q4 + a real `npx server-filesystem`): the e2e
  `mcp_filesystem_e2e_live` was rerun after 3b — TOFU auto-pin on the happy
  path is transparent (14 tools, `mcp__fs__read_text_file`, 7319 in the
  response, ~7 s); the TOFU negative path (a changed catalog) is covered by
  unit/integration tests (a live simulation of a server swap isn't needed —
  the mechanics are purely client-side).

### Post-M9: chat message speech (TTS) — OpenAI/Gemini/external (done)
- **The track was restored from a reverted stage 1** (`git show 19ead9f` —
  the `pulldown-cmark` extractor, the `/tts` command, the `rodio` player,
  stop points, the settings tab, clients) after **a re-investigation via a
  live spike** ([docs/research/tts.md §13](../../docs/research/tts.md)): the
  previously implemented engines didn't deliver acceptable quality on real
  text, so the track was reverted (PRs #197–199), then candidates were
  checked on live hardware. **DECISION (2026-07-23): the primary engine is
  OpenAI TTS** (`gpt-4o-mini-tts`, default voice **`onyx`** — verified by
  the spike: ~1 stress error per paragraph, better than every local
  option; loanwords handled natively; no drift). The key product argument:
  **not a new vendor** — the OpenAI key is already stored (ADR 0008), no
  new sign-up needed (ElevenLabs/Azure would require one). **The stage's
  scope — OpenAI + Gemini + external** (three `TtsMode` modes); **no
  local sidecar**. Forks D1–D9 (§10) remain valid behaviorally; only the
  engine choice was revisited.
- **A local managed sidecar — future work, not "stage 2"**: the spike
  showed local engines are either NO-GO for Russian (Qwen3-TTS, Supertonic
  3 — wrong stresses, an accent/drift), or need their own Rust frontend
  (vosk-tts — GO with caveats: 22 kHz, a custom Russian frontend needed
  for a Python-free distribution). For an offline/non-OpenAI audience —
  the `external` mode (any OpenAI-compatible TTS server:
  Kokoro-FastAPI/speaches/LocalAI). The managed mode wasn't added to the
  selector (precedent: `Claude` before `AnthropicClient` — we don't ship a
  non-functional entry).
- **Config `TtsSettings`** (`shared/config.rs`, field `AppConfig.tts`), all
  `#[serde(default)]` — no migrations: `mode: TtsMode
  {OpenAi(default)/Gemini/External}`; `openai`/`gemini: TtsCloudSettings`
  (model/voice/instructions/api_key_env/url); `external:
  TtsExternalSettings` (url/model_name/voice/api_key_env); `speed:
  f32=1.0`; `speak_roles=false`; `stop_on_chat_switch=true`;
  `stop_on_generation_start=false`. Defaults: OpenAI
  `gpt-4o-mini-tts`/`onyx`, Gemini `gemini-2.5-flash-preview-tts`/`Kore`.
  The cloud key is **shared with chat** (ADR 0008), the env-variable
  fallback preserved. **`speed` is effectively ignored by
  `gpt-4o-mini-tts`** (a known defect) → speed is requested via words in
  `instructions`.
- **Clients** (`shared/tts/`): `openai.rs` — `POST {base}/audio/speech`,
  serving **both** the OpenAI cloud (format `pcm`, s16le 24 kHz, bypassing
  a decoder) **and** a third-party server (format `wav`, the most
  portable); the `instructions` field only for the cloud; unset fields
  aren't sent (`skip_serializing_if`). `gemini.rs` — native
  `generateContent` with `responseModalities:["AUDIO"]` (the same
  transport as `GeminiClient`), PCM from `inlineData`; **a mandatory
  read-aloud directive** (default `Read this text aloud verbatim`) to
  avoid the `400 Model tried to generate text…` error. Known Gemini
  issues: 503 overload and voice drift across chunks (hence an opt-in, not
  the default). Input limits: OpenAI 4096, Gemini/External 2000
  characters.
- **Speech extractor** (`shared/markdown/speak.rs`,
  `speakable_text(markdown, loc)`) — a second walker over `pulldown-cmark`
  events (ADR 0003), `Writer` untouched: code blocks, ` ```mermaid `,
  tables, display math ($$…$$) **are skipped with a voice marker** in the
  profile's language (axis A); inline code is read as text, inline math →
  `latex_to_unicode`, links → text (the URL is dropped). Thoughts (CoT)
  and tool blocks aren't spoken (they're absent from `Message.text`).
  Markers/role prefixes are in the **profile's language** (axis A, speech
  content, not UI chrome).
- **Player** (`shared/tts/playback.rs`, `rodio`): the `Player::append`
  queue gives a pipeline of "synthesizing N+1 while N plays" for free;
  headless/CI (`open_default_sink` → `Result`) — graceful degradation
  "audio unavailable", not a panic (the `UnavailableEmbedder` pattern,
  test `open_degrades_gracefully_without_audio_device`).
- **Orchestration** (`app/orchestrator/tts.rs`, mirroring `rag.rs`): the
  orchestrator (the owner of `Chat`) takes a conversation snapshot →
  selection by scope (`build_utterances`, a snapshot at command time —
  works while generation is running too, no generation gates) → chunking
  (`chunk_utterances`/`pack_sentences`: sentences from
  `rag::split_sentences` are packed into a chunk up to the provider's
  limit, a short message → **one request** — no "growing pauses" as seen
  in the spike; packing follows speech blocks) → a cancellable background
  task (`tts_cancel: CancellationToken`, cancelled by a new command/
  `Quit`). **Stop points**: per setting — switching chats
  (`stop_on_chat_switch`) and starting generation
  (`stop_on_generation_start`); **unconditionally** — deleting an
  exchange (`Ctrl+E`), regeneration (`Ctrl+R`), deleting a chat (the text
  being spoken no longer exists). Contract: `AppCommand::Tts(TtsScope)`/
  `TtsStop`, `AppEvent::TtsActive(bool)`.
- **UI**: a command `/tts`/`/tts N`/`/tts all`/`/tts stop` (parser
  `features/tts_command.rs`, case-insensitive, `TtsScope
  {Last/Recent(n)/All}`; an error carries **the argument itself**, the
  hint text is built by the UI locally), command highlighting in the
  input box, the help overlay, a quiet chip **"♪ speaking"**
  (`ui.status.speaking`, the note U+266A is WGL4 → unaffected in
  compatibility mode), a **"Speech"** tab in the "Model" settings
  section: an "Engine" group (mode-driven fields
  engine/voice/speed/instructions; the key via the shared provider-status
  field from ADR 0008) + a "Behavior" group (toggles
  `speak_roles`/`stop_on_chat_switch`/`stop_on_generation_start`).
- **Dependencies**: `rodio` (+`cpal`/`symphonia`, MPL-2.0 already in
  `deny.toml`'s allowlist) and `base64`. A new **system** dependency —
  ALSA on Linux: build-time `libasound2-dev` (apt steps in
  `ci.yml`/`release.yml`/`packaging.yml`), runtime `libasound2t64 |
  libasound2` (deb; a time_t64 trap — a virtual dependency would
  otherwise pull in an OSS shim with no symbols) / `alsa-lib` (rpm/arch,
  installed explicitly in the Arch smoke — `pacman -U` doesn't pull
  dependencies).
- **Tests**: the command parser, the speech extractor (a golden test on a
  representative LLM response + a per-locale gate), clients (wire shapes,
  Gemini parsing, sample rate from mimeType, blocking), PCM→f32
  conversion + graceful player degradation, message
  selection/prefixes/chunking, orchestration (failures with an
  unconfigured engine, stop points, `/tts stop` idempotency, a late-`done`
  race), settings. **1258 unit tests green**, clippy
  `-D warnings`/fmt/`cargo deny` clean (checked at restoration time). Live
  `#[ignore]` smokes (OpenAI/Gemini synthesis, a third-party server, tone
  playback, an e2e run through the orchestrator) — carried over from the
  verified stage 1 (they were passing before the revert). **The live
  smoke `openai_synthesizes_russian_speech_live`** was rerun in this
  session against the real OpenAI API — GO (300 KB of PCM). OpenAI
  `onyx`'s quality was confirmed by the spike (§13.9, direct API calls).
  An interactive `/tts` TUI run wasn't performed in this session (it
  needs a real terminal) — the command/orchestration are covered by unit
  tests.
- **Pause/resume `/tts pause`/`/tts resume`** (at the user's request
  after a live run — for long text): `rodio::Player::pause`/`play`. A key
  shift — the device is now opened by **the handler** (`handle_tts`,
  still lazily, "on command"), wrapped in `Arc<Playback>` (`Send+Sync`)
  and **shared with the background task**; the orchestrator holds a
  handle (`tts_playback: Option<Arc<Playback>>`) → pause/resume apply
  **instantly**, without waiting for a poll. The task's loops **were
  unchanged**: while paused, the queue isn't drained, so the pipeline
  itself holds back synthesis, and `done` isn't emitted
  (`is_drained=false`) until resumed. `stop_tts`/`handle_tts_done` clear
  the handle (dropping closes the device); `stop_tts` clears the pause
  too (otherwise a cancelled task would never drain). `Playback::open`
  moved into the handler: no audio → no task (previously the task would
  start and then fail). Contract: `TtsCommand::Pause/Resume` →
  `ChatIntent`/`AppCommand::TtsPause/Resume` →
  `handle_tts_pause/resume` (no-op with no speech active). i18n: key
  `ui.help.tts_pause`, `ui.tts.bad_arg` updated. Tests: the parser
  (pause/resume + case), a no-op with no device (audio unavailable in CI
  → the `tts_playback=None` path). **1255 unit tests**, clippy/fmt/i18n
  gates clean.
- **Distinct user/assistant voices for `/tts all`** (at the user's
  request after a live run): a new field `voice.user_voice` in
  `TtsCloudSettings`/`TtsExternalSettings` (`#[serde(default)]` → no
  migration). When a separate "User voice" is set for the active mode and
  it **differs** from the assistant's voice, **a second engine** is built
  (`engines_from_config → (assistant, Option<user>)`, a type alias
  `TtsEnginePair`; reuses model/key/base-URL resolution via
  `build_engine(voice_override)`). The pipeline now **carries the role**:
  `build_utterances`/`chunk_utterances` work with
  `Vec<(MessageRole, String)>`, and the task picks the engine by the
  chunk's role (`user_engine.unwrap_or(engine)` for user turns). Voice is
  a property of the engine at creation time (not of the request), hence
  two instances rather than a `synthesize` parameter (minimizing
  trait/client changes). `user_voice` is **independent of
  `speak_roles`** (voices differ acoustically, prefixes are verbal); when
  `None`, everything uses one voice (the previous behavior). A config
  helper `TtsSettings::active_voices() -> (assistant, user)` reads the
  active mode's fields, empty = `None`. UI: field "User voice"
  (`FieldId::TtsUserVoice`) in the "Speech" tab (both the external and
  cloud branches) + i18n `ui.settings.{field,desc}.tts_user_voice`.
  `engine_from_config` was removed (orphaned). Tests: `active_voices` (per
  mode/empty), `engines_from_config` (a second engine only when set and
  different), `chunk_inherits_role`, pipeline tests updated to tuples.
  **1258 unit tests**, clippy/fmt/i18n clean. Live multi-voice testing is
  left to the user (it needs a terminal + audio).
- **Future work** (roadmap): a local sidecar (vosk-tts + a custom Russian
  frontend, `mindfork tts setup` modeled on ADR 0005) + an ADR summarizing
  it; stitching chunks across speech boundaries (even smoother
  multi-paragraph speech), SSE streaming within a chunk, an audio cache,
  auto-picking a voice by message language, reading tables row by row,
  speaking a selected message from the feed, multi-speaker (Gemini), OS
  TTS.

### Post-M9: Python sandbox — beautifulsoup4 in the starter set (done)
- **beautifulsoup4 added to the `sandbox setup` lock list** (branch
  `feat/sandbox-beautifulsoup`, user's request; the same mechanical change as the
  earlier pandas addition, ADR 0005 §4 — no architectural decision, so no design
  doc). HTML parsing is the natural companion to the already-present `requests`:
  fetch a page → parse it, without the model having to hand-roll regex over markup.
- **Three pure-Python wheels from PyPI** (`py3-none-any`, exact URL + sha256, as
  everything else in the lock list): `beautifulsoup4 4.15.0` + its runtime
  dependencies `soupsieve 2.9.1` (CSS selectors — `soup.select`) and
  `typing_extensions 4.16.0`. Nothing native → no wasix index involved, and
  **`warmup` was deliberately not touched** (it exists to compile native `.so`
  files; pure Python has nothing to compile — unlike the pandas addition, which
  switched warmup to `import pandas`).
- **The `dir` field is the name in `site-packages`, not the distribution name** —
  verified by actually listing the wheels rather than assuming: `bs4`,
  `soupsieve`, and `typing_extensions.py` (a single module file, like the
  existing `six.py` entry). Getting this wrong would silently break idempotency
  (the directory check would never hit, so every `setup` run would re-download).
  The sha256 of all three was verified against a real download.
- **The tool description** (`tool.python_exec.desc.wasmer`, ru+en) now names
  beautifulsoup4 — this is what the model reads, so an unlisted package is a
  package it won't reach for; "scientific packages" was also reworded to
  "preinstalled packages" (bs4 isn't scientific).
- **Tests**: the `lockfile_wheels_*` gate extended with `bs4`/`soupsieve`/
  `typing_extensions.py`; a live `#[ignore]` smoke `beautifulsoup_in_sandbox`
  (parses HTML offline — no network needed — and calls `soup.select`, which
  exercises soupsieve, the dependency most likely to be missing). **1294 unit
  tests green** (count unchanged — the new test is `#[ignore]`), **59
  `#[ignore]`** (+1), clippy `-D warnings`/fmt/i18n gates/`cyrillic_scan` clean.
- **Live run — GO** (real `wasmer` 7.2.0 + the provisioned dev sandbox):
  `sandbox setup` skipped everything already installed and downloaded/unpacked
  exactly the three new wheels (idempotency intact), warmup passed; the new smoke
  printed `bs4 4.15.0` / parsed text / one CSS-selector match. **No regression**:
  all 14 `python::tests` sandbox smokes green (numpy/pandas/requests with and
  without network/timeout/memory cap/en localization) — adding
  `typing_extensions` to a shared `site-packages` didn't shadow anything.
  (`runs_real_python_in_sandbox` needs `MINDFORK_SANDBOX_WASMER`/`_PYTHON` on top
  of `MINDFORK_SANDBOX_DIR` — a known, deliberate quirk, see the english-source
  migration entry.)
- **Setup download grew by ~190 KB.** Deliberately **not** added: `lxml` (needs a
  native wasix wheel — not in the index), `html5lib` (an extra parser on top of
  the stdlib `html.parser` bs4 already uses).

### Post-M9: confirmation before dangerous tool calls (done)

- **Human-in-the-loop before a tool call that changes something outside the app**
  (roadmap §Tools, one of the five "most valuable next"). Design plan with forks
  F1–F8 — [docs/history/tool-confirmation.md](../../docs/history/tool-confirmation.md),
  accepted by the user as recommended 2026-07-30 with one addition: the feature
  must be **fully** switchable off. Behaviour — spec §9.8. Branch
  `feat/tool-confirmation`, one PR.
- **Reading the code first moved the work.** The gate itself is trivial:
  `generation.rs` has exactly one invocation site, already wrapped in a `select!`
  with the turn's cancellation token and already carrying three "do not run it"
  branches (disabled / control tool / discarded rewrite round) whose results are
  localized text. What had to be *designed* is that **the agentic loop is a
  background task that only emits events** — every existing internal channel
  (`title_tx`, `imp_done`, `bg_done`) runs task → orchestrator, and nothing yet
  sends anything back *into* one. That is fork F8 and the only architectural
  decision here: the orchestrator holds the in-flight turn's confirmation sender
  and routes `AppCommand::ConfirmTool` into it.
- **Two staleness guards, both of which would otherwise run a tool nobody looked
  at**: a reply whose `generation_id` is not the turn in flight (the user answers
  at the exact moment a turn is cancelled and the next begins — the same guard
  `AppEvent::TokenUsage` already uses), and, within a turn, a reply matched to its
  `call_id` (the model made several calls in one round and they were answered out
  of order). The wait is a `select!` against the cancellation token, so `Esc`
  works with the popup open, and a closed channel reads as a refusal rather than
  as approval.
- **What counts as dangerous is declared by the tool** (`Tool::danger()`, default
  `false`), like `group`/`ui_label`/`gate` — the single-source-of-truth decision
  the project already took for tool metadata. `python_exec`, `fs_write` and
  **every** MCP tool; not reads, not writes to our own storage (notes,
  self-model, RAG, attachments — visible in the UI, profile-scoped, reversible).
  The default is `false` precisely *because* the switch is opt-in: a wrong `false`
  costs a confirmation someone wanted, while a wrong `true` on `current_time`
  would train them to press `Enter` without reading.
- **MCP annotations are deliberately not parsed.** `destructiveHint`/
  `readOnlyHint` are server-supplied, i.e. untrusted: they could only ever
  *relax* a decision, which is the attack. Treating every MCP tool as dangerous
  is both simpler and safer, and the noise is bounded by the feature being
  opt-in and by "allow for this turn".
- **Declining does not cancel the turn**: the model is told (axis A) and the loop
  carries on, so it can explain itself or take another route — ending the turn
  would throw away the text already streamed. `Esc` declines; a second `Esc`,
  with the popup gone, cancels as it always did.
- **An FSD correction caught mid-implementation**: `ToolDecision` was first put
  next to `AppCommand`, but the popup that produces it lives in `screens`, which
  may not import `app`. Moved to `features/tools/confirm.rs` — the same reason
  `RagProgress` lives in `features`.
- **The popup shows the call through `present.rs`** — the same formatting the feed
  will show for it afterwards, so `python_exec` reads as code rather than as a
  JSON blob; long arguments cut with "…" (a decision prompt, not a viewer). It is
  checked **before** the generation gate in the key routing, because unlike every
  other popup it is open precisely while the turn runs.
- **Sub-agents were used at the user's request to save context**: one took the
  setting end to end (config field, settings row, `field_spec` entry, locale keys,
  tests), one took the chat-screen tests. The delicate halves — the channel, the
  gate, the orchestrator integration tests — were kept in the main session. One
  concurrency lesson: an agent editing `screens/chat/**` silently reverted a
  section-number fix applied there mid-flight, so edits to a file an agent owns
  have to be re-applied after it finishes.
- **A section-number collision worth noting**: `§9.7` was already chat file
  attachments, so this became **§9.8** — the references written during
  implementation had to be renumbered, and a `grep` by keyword rather than by file
  was needed to avoid renumbering the attachment ones.
- **Tests**: 6 orchestrator integration tests through the real `run` loop
  (approve, decline, allow-for-turn, a safe tool never asked about, the setting
  fully off, and both staleness guards — each bogus reply says *deny*, so
  honouring either shows up as an unwritten file), plus chat-screen tests for the
  popup and settings tests for the switch. `fs_write` is the tool under test
  rather than `python_exec`: dangerous by the same rule, and whether it ran is a
  fact on disk rather than a sandbox that has to be provisioned.
- **1647 unit tests green** (+14), **70 `#[ignore]`** (+1), clippy
  `-D warnings`/fmt/`cyrillic_scan`/`link_check` clean.
- **A defect the sub-agent found in its own test, by mutating rather than by it
  passing**: ratatui's `Buffer` `Debug` prints row content **without escaping
  quotes**, so an assertion containing `"` against `format!("{:?}", buffer)` can
  never match — a render test written that way passed even when the popup showed
  raw JSON. Rewritten to join rows by hand. Worth remembering for any future
  buffer assertion carrying a quote.
- **Live run — GO** (Gemma 4 31B q4_0 + bge-m3, external `llama-server`,
  `--jinja`): `tool_confirmation_e2e_live` passed first time — the real model
  reached for `fs_write` on its own, the confirmation arrived carrying the actual
  arguments (`{"content":"ZARYA-5150","path":"note.txt"}`), `Allow` let it
  through and the file was written. That is the half the mocked tests cannot
  cover: that a real model calls the tool at all, so the confirmation appears on
  the path users take rather than only when a fixture forces the call.
- **Regression — clean**: all **25** orchestrator e2e live smokes green (577 s) —
  memory/self-model/notes/graph/cross-organ links/RAG/attachments/control
  tools/i18n/TTS — plus the MCP smoke (`mcp_filesystem_e2e_live`, 14 tools,
  `mcp__fs__read_text_file`). The full set is the right scope: the tool-invocation
  path sits on **every** turn, and MCP tools are now all marked dangerous, so the
  default-off path had to be shown to leave them untouched.

### Post-M9: the assistant can watch a YouTube video (`youtube_watch`) (done)

- **Asked for as "research the possibility of integrating with YouTube, so the
  assistant can get a description of what is talked about **or shown** in a
  video"** — and that "or shown" turned out to be the whole story. Research with
  forks R1–R9 — [docs/research/youtube-integration.md](../../docs/research/youtube-integration.md)
  (**user's decision 2026-08-01, all as recommended**); behaviour — spec §9.9.
  Branch `docs/youtube-research` (research + stage 1).
- **Everything load-bearing was measured live from this machine before any
  design**, and two results decided the shape:
  - **Every free caption path is closed.** The watch page still hands out a fully
    **signed** `timedtext` URL, and that URL returns **HTTP 200 with a zero-byte
    body** — tried bare, `&c=WEB`, `&fmt=srv3`, `&fmt=vtt`, `&fmt=json3`, with
    browser `User-Agent` + `Referer`. That is YouTube's PoToken gate, and it is
    **not** a datacenter-IP problem: this was a residential IP, the sympathetic
    case. InnerTube `player` gives `UNPLAYABLE` on WEB/MWEB and `400
    FAILED_PRECONDITION` on ANDROID/IOS; `get_transcript` 400s;
    `captions.download` requires the **video owner's** OAuth by design. The Rust
    crates on that surface (`yt-transcript-rs`, `ytranscript`, `ytt`) inherit it —
    a dependency moves where the failure prints, not whether it happens.
  - **Gemini ingests a YouTube URL directly**, through the same
    `v1beta:generateContent` the project already speaks: a 20 s clip = **2098
    prompt tokens in 3.4 s**; the full 213 s video = **22 050 in 8.0 s**; ~103
    tok/s at low detail (audio 32 exactly, video ~71). Verified across
    `2.5-flash`, `3.1-flash-lite`, `3.6-flash`; `watch?v=`/`youtu.be`/`shorts`
    accepted verbatim. OpenAI's Responses API and Anthropic take **no** video —
    checked against primary sources, after a blog claiming a "Claude video API"
    turned up in search and proved to be invented.
- **So the capability is Gemini-only, which is exactly why it must not go through
  the chat engine.** Putting a media part into the provider-agnostic
  `ChatRequest` (ADR 0004's boundary) would hand video only to users whose *chat*
  engine happens to be Gemini — i.e. deny it to the local-model users most likely
  to want it. Instead: a tool with its own client under `shared/video/`, called
  out of band, returning text into the conversation — the shape **TTS already
  uses** (ADR 0009). The key needs no plumbing at all: `stored_key` is
  provider-centric (ADR 0008), so the Gemini key entered for chat or embeddings
  is the same one.
- **Returns the answer, not the material** (the `fetch_url` shape): a 10-minute
  video is ~62k tokens *at Google* and a few hundred *in the conversation*, which
  is what makes it usable from a local 8k-context model. A raw transcript is
  deliberately out of scope — its honest home is a chat attachment (§9.7), which
  is already paged and searchable.
- **Cost is bounded before it is spent.** The tool refuses past
  `config.video.max_minutes` (default 30 ≈ 186k tokens) and names `start`/`end`
  in the refusal, so the model can retry with a segment instead of giving up. The
  gate measures the **segment**, not the video — with bounds given only that span
  is charged, so gating on full duration would refuse requests that cost little.
  When the length cannot be read at all, the request is clipped to the ceiling
  **and the answer says so**: silently describing only the beginning is the
  failure mode fork R4 rejected.
- **Degradation is the contract, not an afterthought.** Title/channel/length/the
  author's description come free from the watch page (oEmbed as fallback) and
  still work with no key; with no provider the tool does **not** disappear — it
  returns that metadata plus a plain statement of what is missing, so the model
  can explain itself to the user. A provider failure or timeout degrades the same
  way with the reason included.
- **Four things the design sketch got wrong, found while building:**
  - `is_youtube_url` is **not** `video_id().is_some()`. A bare 11-character id is
    accepted as input (models pass one as often as a URL), but must not let
    `fetch_url` route arbitrary 11-character text into the YouTube branch.
  - The watch page is parsed with a **string-aware balanced-brace scanner**, not
    the probe's regex: the blob contains `}` inside strings, and the non-greedy
    match survived only by luck.
  - **Thinking has to be muted explicitly.** `maxOutputTokens` *includes* thought
    tokens, so on a 3.x model the budget can go entirely to thinking and the
    answer comes back blank (observed on `gemini-3.6-flash`). The mute is per
    generation, so rather than write that heuristic a second time,
    `is_gemini_3`/`is_gemini_3_pro` in the engine wire became `pub(crate)`.
  - `VideoConfig`'s `Debug` is **hand-written to redact the key** — the type is
    reachable from `ToolConfig`, which derives `Debug`, so a plaintext key must
    not be one stray `{:?}` from a log file. Pinned by a test.
- **`fetch_url` stopped dead-ending on YouTube links** (fork R6): measured, the
  watch page has **zero** paragraphs and **zero** list items, so readability
  extracted nothing and the answer was "failed to extract readable text" — a dead
  end the model cannot reason its way out of. It now returns the same metadata
  block and points at `youtube_watch`.
- **Registry wiring**: `config.video` feeds the **tool registry** (the client is
  built there), so it rebuilds on a `config.video` edit *and* on a **Gemini key
  change** — otherwise the tool would keep reporting itself unconfigured until
  some unrelated settings edit happened to rebuild it.
- **Tests**: URL forms (every shape plus a bare id, and the links that must
  *not* parse); the brace scanner against `}` inside a string; watch-page and
  oEmbed parsing; duration formatting; the wire body (file part, bounds only when
  set, per-generation thinking mute, model-prefix normalization); a blank answer
  naming its `finishReason` and a filter block reported rather than silently
  empty; the tool's degraded paths (no provider, non-YouTube URL, reversed range,
  over-ceiling segment, provider failure) each asserting the provider was **not**
  called where it must not be; key redaction; localization. Settings: four rows
  in a "Video" group, going through the `field_spec` access table (the settings
  plumbing was delegated to a subagent with that constraint spelled out; it
  followed the precedents and reused two existing label keys rather than adding
  near-duplicates). **1732 unit tests green** (+30), **72 `#[ignore]`** (+2),
  clippy `-D warnings`/fmt/`cyrillic_scan`/`link_check` clean.
- **Live run — GO** (real Gemini `gemini-2.5-flash`, 2026-08-01):
  `watches_a_real_video_live` clips a video to its first 20 s — where a
  transcript would give almost nothing, the first sung line starting at ~0:18 —
  and got back a timestamped account of clothing, hair, three distinct settings
  and the cuts between them, under the live title and duration read from the
  watch page (7.2 s end to end). That is the assertion that matters: it is the
  half a transcript could not have produced.
  `live_youtube_link_returns_metadata_not_a_dead_end` confirms the `fetch_url`
  half against the real page (1.3 s).
- **Groundwork** (roadmap): `transcript: true` landing a long transcript as a
  chat attachment (R3c); cross-chat caching of an expensive watch (R8b) — within
  one chat a follow-up is already free; a transcript path needing no cloud key at
  all (R7) — the one story stage 1 does not serve; and default-model rot
  (`gemini-2.5-flash-lite` already 404s for new users).

### Post-M9: YouTube stage 2 — the words, as a chat attachment (done)

- **Stage 2 of the YouTube track**, fork **R3(c)**: plan with forks F1–F5 —
  [docs/history/youtube-transcript.md](../../docs/history/youtube-transcript.md)
  (**user's decision, 2026-08-01**, all as recommended); behaviour — spec §9.9.
  `youtube_watch(transcript: true)` brings back the spoken words as well as the
  description, and a large transcript lands as a **chat attachment** (spec §9.7)
  rather than as a tool result — attachments already have a budget, page-by-page
  reading and semantic search, while a tool result goes into the context whole
  and would destroy an 8k local model. Branch `feat/youtube-transcript`.
- **It is not a cheap path, and the parameter says so.** A transcript is the
  *same request* with a different prompt — the video is ingested either way, and
  on the 3.x models audio is not even billed apart from video (research §3.3a).
  So it is **one** provider call for both halves, split on a marker, and the
  `transcript` description states the cost; without that the model would reach
  for it by default. What genuinely changes is the **output** side, which is
  where truncation stops being cosmetic (below).
- **The stage's real work was the contract, and reading the code decided it.**
  Tools do not mutate `Chat`: they return `ChatEffect`, which had exactly two
  scalar variants, and the **orchestrator** applies effects in `handle_done` —
  i.e. when the whole **turn** is over. Meanwhile `ToolContext.attachments` is a
  snapshot taken at the turn's start. So the naive implementation has a hole with
  a name: the tool says "attached as *X*, 14 pages", the model does exactly what
  it was told — `attachment_read("X", 1)` — and gets "no such attachment". That
  is the **third instance of one defect class** here, both earlier ones found
  live: the by-reference attachment block that described the situation without
  saying what was possible, and stage 1's own unconfigured path (eight tool calls
  rediscovering measured dead ends). Both were closed by making the message close
  the door; here the door has to be genuinely open, because the tool can deliver.
- **Fix (fork F1a)**: a generic `ChatEffect::AddAttachment(Box<Attachment>)`
  carrying the **already-built** attachment, mirrored by the loop into its own
  turn snapshot at the end of the round (`generation::sync_attachments`, applying
  the same dedupe-by-source rule the orchestrator will) and persisted by the
  orchestrator through `insert_attachment` — the path `/file attach` takes, so
  the index, the feed note and the status chip all follow. The loop still never
  touches `Chat`; the snapshot is its own. Carrying the built object means what
  the model was told about and what gets stored are the same one, `id` included —
  that `id` is the key the background index is written under. Two facts fell out
  of the same reading: a **cancelled turn still delivers its effects**, so a
  transcript already paid for is not lost on `Esc`; and the attach path was
  already reusable, so stage 2 joined it instead of building a second one.
- **The threshold is an existing setting (F2), and it has an invariant.**
  `config.attachments.max_file_tokens` decides result-vs-attachment: below it the
  model reads the words at once with no second call, and attaching would put the
  same text in the pinned block *and* in the history. Above it — an attachment,
  which for **any** value of the setting is **by reference by construction**
  (inline requires `est <= max_file_tokens`, exactly the other side of the
  threshold). So this path never adds an inline attachment, never competes for
  the chat's inline budget, and is indexed for `attachment_search` with no
  special case (F3). The source key `youtube:<id>#transcript@<segment>` makes
  re-transcribing the same span replace it while two different spans coexist.
- **Truncation had to become part of the contract (F5).**
  `VideoUnderstanding::describe` returned `String`, and a `MAX_TOKENS` finish
  with partial text was returned silently. For a description that is cosmetic;
  for a transcript it is a correctness bug, because a complete-looking prefix
  would let the model believe it had read the video to the end — losing the very
  guarantee `attachment_read`'s page walk exists to give. It now returns
  `VideoAnswer { text, truncated }`, and the ceiling is reported in **both**
  places: the result (what the model reads now) and the file (what it reads
  later, when being a prefix is otherwise invisible).
- **The live run measured something the plan had flagged as unmeasured, and it
  came out "no".** The prompt asks for timestamps counted from the start of the
  video; asked for a 0:40–1:20 clip, Gemini numbered the transcript **from
  zero** — while the attachment header says they are absolute, so the file was
  making a false claim to anyone reading it weeks later (seek to 0:03 for a line
  that is really at 0:43). Fixed with arithmetic we control rather than an
  instruction we hope is followed. And the **second** live run justified the
  design of that fix: the same model, same request, emitted **absolute**
  timestamps on its own — a blind shift would have pushed them outside the
  segment entirely. So whether to shift is decided by the first timestamp, and
  the ambiguity is bounded by the offset itself (documented at the function).
- **Tests**: the marker split and its no-guessing fallback; the F2 threshold in
  both directions plus the by-reference invariant; the source key separating
  segments; truncation reported in result and file; the timestamp correction in
  both directions; and — the stage's real risk — **the loop letting the next
  round read what the previous one attached**, end to end through the real
  agentic loop with a fake attaching tool (round 1 attaches, round 2 reads it
  back), plus the persistence half through `handle_done`. **1749 unit tests
  green** (+14), **73 `#[ignore]`** (+1), clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean. **Mutation-tested**: dropping the
  mirroring, the persistence, or the truncation flag each fails its own test and
  nothing else.
- **Live run — GO** (real Gemini, `gemini-3.5-flash`): a 0:40–1:20 clip,
  `transcript: true` — the transcript came back as an attachment carrying the
  sung lines with timestamps inside the requested span (5.9 s), and the tool
  result named the attachment, its page count and the two tools that reach it.
  The assertion is deliberately the mirror of stage 1's, which asserts on
  something only *visible* on screen: this one asserts on something only *said*,
  so both halves of the question the track started from are covered live. Stage
  1's smokes (`watches_a_real_video_live`, the `fetch_url` one) re-run green.
- **Groundwork unchanged** (roadmap): cross-chat caching of an expensive watch
  (R8b), a transcript path needing no cloud key (R7), default-model rot. New:
  `fetch_url`/`python_exec` gaining `attach: true` — the effect makes it cheap,
  which is exactly why it should be a deliberate decision rather than a side
  effect of this stage.

### Post-M9: `youtube_watch` — a degraded answer has to close the door (done)

- **Found by the user in a live run**, the first real one after the merge: an
  `openai` chat (gpt-5.6) with **no Gemini key stored**, so `youtube_watch` took
  its unconfigured path and returned the metadata plus "video understanding is
  not configured". The model then spent **eight tool calls** rediscovering the
  dead ends this project had already measured — three `web_search`es (including
  one for "<video id> transcript"), scraping `captionTracks` off the watch page
  and hitting the signed `timedtext` URL (200, **0 bytes**, exactly as §3.1 of
  the research says), `pip install youtube-transcript-api` (**no pip** in the
  sandbox), looking for `yt-dlp`/`ffmpeg` (**absent**) — until the user cancelled
  the turn. Branch `fix/youtube-dead-end-wording`.
- **This is our defect, not the model's.** The stage-1 message said *what* was
  missing and how the **user** could fix it, but never said the video's content
  is unreachable by any other route — so an agentic model quite reasonably read
  it as a local limitation and went looking. **The same defect class**, and the
  same fix, as the by-reference attachment block: there too the entry described
  the situation without stating what was and wasn't possible, and there too the
  model improvised (`fs_list`, `fs_read`, four `web_search`es) and ended on an
  impossible suggestion.
- **Fix — the degraded answers now name the routes that don't work**
  (`not_configured`, `failed`, `timeout`, both bundles): captions come back empty
  without a token, neither `fetch_url` nor `python_exec` gets around that (no
  `yt-dlp`, no `ffmpeg`, no `pip` in the sandbox), and no transcript is in web
  search — followed by what to do instead (answer from what is there, say plainly
  that the video was not seen, and tell the user how to enable watching). The
  **tool description** says the same up front, so the choice is informed before
  the call rather than after it. `failed` additionally allows **one** retry, since
  a provider error can be transient — but not by another route.
- **The regression test asserts a property, not prose**: every degraded message,
  in every built-in locale, must name `python_exec` and `fetch_url` — tool ids,
  which are stable identifiers rather than wording. **Mutation-tested in both
  directions**: weakening the clause fails it with the whole message in the
  failure output. Nothing else changed — no code path, no config, no schema.
- **Worth recording separately**: the trace is also a clean field confirmation of
  §3.1 of the research, produced by a different agent on a different day from a
  different starting point. The `timedtext` fetch returned **200 with an empty
  body**, `pip`/`yt-dlp`/`ffmpeg` were absent, and web search had no transcript —
  every measured dead end, re-measured live.
- **Follow-up from the same live run: a Gemini key had nowhere to be
  entered.** The user's setup was chat on OpenAI with local embeddings — and the
  "Model" section offers a key row only for a slot whose **mode is that cloud**,
  so there was no field for a Gemini key anywhere in the UI, while `youtube_watch`
  needs one whatever the chat engine is. That is the gap that put the tool on its
  unconfigured path in the first place. Fixed by giving the "Video" group its own
  stored-key row (`FieldId::VideoApiKey`) — the same machine-bound storage as every
  other key (ADR 0008), addressing `CloudProvider::Gemini` **unconditionally**
  rather than deriving the provider from a mode, since this slot has no mode. All
  the behaviour came free from `is_secret_field` + `api_key_field_provider`: masked
  empty editor, commit as `SetApiKey`, `Del` deletes, and the key never reaches the
  screen's config. Tests pin the part that could regress silently — the row targets
  Gemini **with no engine set to Gemini** — plus the status/`Del` pair.
  **1735 unit tests green** (+2).
- **Default model moved to `gemini-3.5-flash`** (user's request after a working
  live run: 2.5 is old and will not stay around). Verified before switching, and
  the verification changed two documented figures. On the **same 20 s clip with an
  otherwise identical request**, `mediaResolution` turns out to be a **no-op on the
  3.x flash models** — 1822 prompt tokens at `LOW` *and* at `MEDIUM`, checked on
  3.1-flash-lite, 3.5-flash and 3.6-flash — while on 2.5 it behaves as documented
  (2062 → 5902). And 3.x reports **no `AUDIO` modality** at all, which looked like
  losing half the feature; it is a *reporting* difference, confirmed
  **behaviourally** rather than assumed: asked to quote the words in a segment,
  3.5 and 3.6 returned the sung lines with correct timestamps just as 2.5 did.
  Audio is folded into the video bucket. Net effect: the new default is **~12%
  cheaper** (91 vs 103 tok/s at low detail), so the 30-minute ceiling is ~164k
  tokens rather than ~186k. The resolution setting is **kept** — it is real on
  2.5-class models and the API documents it generally — but its hint now says
  where it does nothing instead of promising a 3× saving. Figures corrected in
  spec §9.9, install.md, both settings hints and the `MediaResolution` doc
  comment; the research doc gained §3.3a with the comparison table. **Live smokes
  re-run against the new default — GO.** A trap worth recording: the settings
  hints are stored as **arrays of strings** (the bundle allows either), so a
  single-line regex edit mangles them — caught by validating the JSON before
  writing, which is why the files were never damaged.
- **1735 unit tests green** (+3), 72 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean. **No live run needed** — the change is the
  text of three localized strings and a tool description; the engine, memory and
  tool paths are untouched, and the behaviour it fixes is the model's reading of
  that text, which no automated smoke can assert. Whether the wording actually
  stops the flailing is the user's next live run to judge.

### Post-M9: MCP servers in the settings window (done)

- **Closes the ADR 0007 groundwork item "server editor UI"** — until now
  `config.mcp.servers` was hand-edited in `settings.json` (decision point R6,
  deliberate at the time: the host was new and a file was the smaller surface).
  Design plan with forks F1–F8 —
  [docs/history/mcp-server-editor.md](../../docs/history/mcp-server-editor.md)
  (**confirmed by the user 2026-08-02, all as recommended; scope — stage 1**).
  Behaviour — spec §9.6. Branches `docs/mcp-server-editor` → `feat/mcp-server-editor`.
- **Reading the code first shrank the task and reshaped it.** The settings screen
  already owns a working `AppConfig` and emits `SettingsIntent::SaveConfig` carrying
  the **whole** thing; `handle_update_config` diffs `config.mcp` → `mark_mcp()` → the
  1.2 s debounce → `apply_mcp_settings()`. So editing the inventory from the screen
  needed **no new `AppCommand`, no new `AppEvent` and no orchestrator change at all**
  for the edits themselves — the impersonation-persona shape
  (`config.impersonation_profiles`, spec §11.8), which is the precedent this follows
  throughout. `Ctrl+Z` undo came free for field edits *and* for create/delete (it
  restores a whole older config snapshot), and `is_current` already suppresses the
  no-op restart from an edit plus its undo.
- **The hole that reading turned up, and the one genuinely new action.** A server
  that exhausts its restart budget (3 crashes / 5 min) sits `Disconnected` "until
  manual intervention (editing settings recreates the slot)" — but since `is_current`
  landed, toggling a field off and on inside the debounce window yields an
  *identical* final config and therefore **no re-apply at all**. There was no
  reliable way to retry a dead server short of restarting the app. So `Enter` on a
  status row now does what that row needs: confirm a changed catalog when one is
  pending (today's meaning), otherwise **reconnect** — an action, not a config edit,
  so it gets an intent/command pair mirroring `ConfirmMcpCatalog`. The restart budget
  is cleared by it: an explicit reconnect *is* the manual intervention it waits for.
- **Reconnect forced the event epoch to become per slot** (`McpSlot.epoch`), replacing
  the comparison against the manager's global one. Bumping the global epoch to restart
  one server would drop **another** server's in-flight `Ready` and strand it on
  "connecting…" forever; keeping the epoch would let the cancelled task's late
  `Exited` restart the fresh one. Per-slot is strictly more precise than the global
  check it replaces (an event for a server that was removed, or whose slot has moved
  on, is dropped exactly as before) and is a ~10-line diff.
- **Where it lives (F1b): a dedicated "Plugins" section**, not a group in "Tools".
  The "Data" precedent — a section exists when nothing else is about that thing:
  "Tools" is a list of *gates for built-in tools* (one toggle each), while this is an
  *inventory of external programs* with per-server settings, statuses and a lifecycle.
  It also gives the remaining MCP groundwork (HTTP transport, resources/prompts, tool
  caps) somewhere to land. Layout: master switch → a `Choice` server selector plus the
  selected server's fields → the status rows that used to sit in "Tools" (kept as the
  at-a-glance list, so status is not duplicated).
- **The two non-scalar fields.** `args: Vec<String>` is edited as a **shell-quoted
  command line** (F3a) — how a person types one, and unlike a separator it is total:
  `join_args` quotes any argument containing whitespace or either quote character, so
  the round trip holds for *any* value (pinned by a test over paths with spaces,
  embedded quotes, apostrophes and an empty argument). `env` is `VARIABLE=SOURCE`
  pairs (F4a): flat parsing is unambiguous **because** the value is the name of a
  source environment variable rather than a secret (ADR 0007 R8) — a property worth
  stating, since stage 2 changing that would change the shape.
- **A new server starts disabled** (F5a) with a generated free id and no command:
  nothing is spawned while the command is half-typed, and flipping "Enabled" becomes
  the deliberate "start it" moment a per-field debounce cannot express.
- **Validation before the commit** (F8a) for the three rules the screen can check
  itself: slug shape, **uniqueness** among servers, and the batch-command ban. The
  status row remains the backstop for everything else, but an invalid **id** creates
  no slot at all — just a log warn — so without this a typo'd id would make the
  server *vanish* from the status list. The server-id rule moved from
  `orchestrator/mcp.rs` into `shared/mcp.rs` next to `forbidden_batch_command`: the
  screen may not import `app` (FSD), and one rule with two copies is how they drift.
  The validation is checked **before** taking the editor's `&mut` borrow — uniqueness
  needs the rest of the config, which a validator holding that borrow cannot see.
- **The TOFU pin is deliberately untouched by an edit**: changing `command`/`args`
  keeps it, so pointing a server at a different program trips the catalog check —
  precisely when it should fire. A **rename** drops the pin (it is inherited by id in
  `handle_update_config`) and the server re-pins silently, which is acceptable since a
  rename changes every tool name anyway; documented rather than special-cased.
- **Not in this stage** (F4b/F6, a separate decision): machine-bound secret **values**
  for the `env` map and import of the ecosystem's `mcpServers` JSON. Storage needs no
  change for the first — `secrets::put_key`/`store_secret` already take an arbitrary
  key name, as the backup password proved — but it amends R8, and the two are coupled
  (an imported `env` carries literal secrets), so they stay stage 2. The honest limit
  today: a hosted server still needs its token in an OS environment variable.
- **Tests**: create → edit → delete round trip (including that a new server is off and
  gets a free id); `args`/`env` round-tripping through the field, plus hand-typed
  forms; the id refused for shape, emptiness and collision while its *own* id is not a
  collision; the batch ban; the selector cycling and its popup; `Del`/the `•` marker
  skipping user data; undo restoring a deleted server; and at the manager level,
  reconnect respawning one server **without stranding another's in-flight event** and
  clearing an exhausted budget. **All seven load-bearing behaviours were
  mutation-tested** — each mutation (a server created enabled, validation dropped,
  Enter doing nothing on a healthy row, the global epoch restored, the budget kept,
  the fields treated as config data) fails its own test and only that one. Plus the
  seam the whole editor rests on — a `config.mcp` edit reaching the host through the
  existing `UpdateConfig` → diff → debounce path, and *not* costing a restart when
  nothing effective changed — which was the one untested claim behind "the
  orchestrator needed no changes" (mutation-tested too). **1766 unit tests green**
  (+10), **74 `#[ignore]`** (+1), clippy `-D warnings`/fmt/`cyrillic_scan`/
  `link_check` clean.
- **Live run — GO** (`mcp_reconnect_live`, a real
  `npx @modelcontextprotocol/server-filesystem`): first bring-up **Ready, 14 tools**;
  reconnect → the tools leave with the connection, the server comes back **Ready with
  the same 14** in 6.1 s. That is the half unit tests cannot answer — they can prove
  the slot is reset and a task spawned with a fresh generation, but whether a real
  subprocess is actually torn down and a new one handshakes in its place is a property
  of the process handling. The smoke needs only `npx`, no model, so it runs without an
  engine. `mcp_filesystem_e2e_live` is green too (Gemma 4 31B q4_0 + bge-m3, external
  `llama-server`, `--jinja`): 14 tools in the catalog, the model called
  `mcp__fs__read_text_file` and used the result.
- **Regression — clean** (same stack): **26 of 27** orchestrator e2e live smokes green
  on the first pass (669 s) — memory/self-model/notes/graph/cross-organ links/RAG/
  attachments/control tools/i18n/MCP. The one failure was `followup_tool_e2e_live`,
  where the model simply answered with a bare one-line greeting and never
  called `send_followup_message`; it passed on re-run (`saw_continue=true`, a second bubble).
  A model-behaviour flake of the class the control-tools entry already records, not a
  regression: the diff touches **zero** files on the agentic-loop/control-tool path.
- **The first manual run in a terminal found two things** (plan §8), both fixed on
  the same branch.
  - **A platform-dependent config.** A spike measured *why* `cmd /c npx …` is
    needed on Windows rather than assuming: `cmd.exe` completes a bare name from
    `PATHEXT` and **Rust does not** (`Command::new("npx")` → `NotFound`,
    `Command::new("npx.cmd")` → spawns). `shared::mcp::resolve_command` now does
    that completion, so one config works on every platform. The same spike
    **overturned the premise of the `.bat`/`.cmd` ban** (ADR 0007 §2):
    CVE-2024-24576 is fixed in `std` as of Rust 1.77.2 — measured, `a"b`, `%CD%`
    and `a&whoami` are escaped and an embedded newline is *refused* with
    `InvalidInput` — so the ban added nothing over `std` while pushing users onto
    `cmd /c`, where arguments are re-parsed by `cmd.exe` **outside** that
    escaping. Removed, with the reasoning recorded in the ADR; the live smokes now
    use a bare `npx` on every platform, which makes them the demonstration.
  - **The live run then caught a bug in the new resolver**, which is what a live
    run is for: npm ships an extensionless `npx` (a Unix script) *next to*
    `npx.cmd`, and preferring the exact name spawned the script — `os error 193:
    not a valid Win32 application`. `cmd.exe` only ever completes a **bare** name;
    a name that already carries an extension is tried as written and then still
    completed (so `my.tool` reaches `my.tool.exe`). The rule's core became a pure
    function over `PATH`/`PATHEXT`, so a test builds the npm layout in a temp
    directory instead of mutating the process environment. The *wiring* (that
    `spawn` calls the resolver) is covered by the **live smoke only** — a unit test
    would need a global `PATH` mutation (racy under a parallel suite) or would sit
    through the 30 s handshake timeout; recorded rather than faked.
  - **"Ready" could mean invisible.** The reported symptom was a server showing
    `ready · tools: 1` while the assistant said it had no such tool — the double
    opt-in (R7) working as designed, but the row never said so. Same defect class
    as the by-reference attachment block and the `youtube_watch` unconfigured path:
    the UI states a situation without saying what is possible next. The row now
    reads `ready · tools: N · in profile: K` and points at "Profiles" when `K` is
    zero; the double opt-in itself is unchanged.
  - **1769 unit tests green** (+3), 74 `#[ignore]`; the resolver's bare-name rule,
    its extension handling and both halves of the status row were mutation-tested.
    **Live — GO** with a bare `npx` on Windows: `mcp_filesystem_e2e_live` (14
    tools, the model read the file) and `mcp_reconnect_live` (Ready → reconnect →
    Ready, same 14).
- **Acceptance criterion — met** (manual run by the user, 2026-08-02): a real
  server configured **entirely from the settings window** — `mcp-echo-server` with
  the platform-independent `npx` + `-y mcp-echo-server` (no `cmd /c`), the status
  row reading `ready · tools: 1 · in profile: 1`, and the model calling
  `mcp__mcp-echo-server__echo` and getting its result back. Every part of the track
  that only a human at a terminal could exercise is confirmed: authoring, the
  resolver, the profile-count row, and the tool reaching the model.
- **A process trap, hit for the second time in this repo** (the journal already
  records it from the vendored-syntaxes work): `git checkout -- <file>` used to revert
  a scripted mutation reverts **all** uncommitted work in that file. It cost the whole
  of `apply.rs`, restored by re-running the patch script. The fix is procedural —
  commit before mutating, which is what the second run did.

### Post-M9: MCP servers — secrets for the `env` map and JSON import (stage 2, done)

- **Completes the "MCP servers in the settings window" track** (plan
  [mcp-server-editor.md](../../docs/history/mcp-server-editor.md) §9, forks **S1–S8
  confirmed by the user 2026-08-02, all as recommended**). Stage 1 made a server
  *authorable* in the window; it still could not be *given a token* — a hosted
  server (GitHub, Slack) needed an OS environment variable and an app restart,
  which is the opposite of the track's goal. Behaviour — spec §9.6; **ADR 0007
  R8 amended** (as stage 1 amended R6) and **ADR 0008** gains its third reuse.
- **Reading the code first settled four things, and one of them was the whole
  risk of the stage.** The storage needed no change (`put_key`/`store_secret`
  take an arbitrary key name — proved by the backup password); the resolution
  pattern already existed and was exactly right (`resolve_api_key(stored,
  api_key_env)` — stored wins, env is the fallback); decryption belongs in
  `McpManager`, mirroring `EngineManager`, which itself calls `stored_key` and
  hands the spawn layer plaintext. And the trap: **`McpManager::is_current`
  compares `McpSettings` only**, so changing a secret leaves the config identical,
  the debounce skips the re-apply, and the server keeps running with the old value
  with nothing to notice it. The engines had already solved this
  (`chat_is_current(&settings, keys)`); `is_current` now takes the key blob too.
  Recorded in the plan §9.1 **before** implementation — it would otherwise have
  shipped silently.
- **The comparison is against the *resolved* environment, not the key blob** (a
  deliberate departure from the engines): killing and respawning `npx`→node is the
  most expensive re-apply on the screen, so changing an unrelated OpenAI key must
  not touch it. `applied: Option<(McpSettings, ResolvedEnvs)>`; the slot carries
  its resolved env because a respawn after a crash or a `reconnect` builds the task
  from the slot.
- **S1 — the `env` row keeps its meaning and becomes the declaration.** An empty
  source (`TOKEN=`) is legal and already parsed; below the row sits **one secret
  row per declared variable** (status + empty masked editor + `Del` deletes) —
  the "API key" row's exact behaviour, reused wholesale (`secret_row`,
  `is_secret_field`, the masked editor). **No new config field and no schema
  change**: the presence of a secret is a fact about `config.api_keys`, which
  `handle_update_config` already restores on the way back, so secrets survive
  every settings edit with no new code.
- **S2+S3 — one typed `SecretKey`, not a third variant.** `SecretKey { Provider |
  BackupPassword | McpEnv{server,var} }` + `storage_name()` replaced
  `SetApiKey`/`SetBackupPassword` with one `SetSecret`, and
  `api_keys_present`+`backup_password_present` with one `secrets_present`. Typed
  rather than a raw name because the side effects after storing differ per kind
  (a provider key re-raises the slots that use it and rebuilds the registry for
  Gemini; an MCP one marks `mcp`; a backup password needs nothing) — dispatching
  those by parsing a string is how they drift.
- **S4 — orphaned secrets are never collected automatically.** A rename or delete
  orphans them, but the `env` row commits on `Enter`, so a half-typed edit would
  destroy a value the user then has to re-enter — and `Ctrl+Z` restores the
  *config* while secrets are deliberately absent from that snapshot, making a
  garbage collector's mistakes unrecoverable. An orphan is inert ciphertext;
  cleanup belongs with ADR 0008's "forget this computer" groundwork.
- **S5–S7 — the import, and why the orchestrator parses it.** A `mcpServers` file
  carries **literal** secrets, so the row takes a **file path** rather than pasted
  JSON (a pasted blob would leave live tokens on screen and in the editor's undo
  buffer) and `features/mcp_import.rs` only *plans* — the orchestrator reads,
  stores each literal value as a machine-bound secret, and only then extends the
  config. Imported servers arrive **disabled**; ids are sanitized to our slug with
  a numeric suffix for collisions *within* the file; an id that **already exists is
  skipped** (a re-import is a no-op, never an overwrite — a bug caught by its own
  test, since the first version uniquified before checking and quietly imported a
  duplicate); non-stdio entries are reported rather than dropped.
- **Along the way**: `valid_env_name` (POSIX-shaped `[A-Za-z0-9_]`) moved next to
  `valid_server_id` in `shared/mcp.rs` — it is what keeps the flat `VAR=SOURCE`
  row parseable *and* `mcp-<server>-<VAR>` unambiguous (only the server id may
  contain `-`); and the "Command" field's hint stopped claiming `.bat`/`.cmd` are
  banned — stage 1 removed that ban and the hint still told users to write
  `cmd /c npx …`.
- **A design conflict found by a failing test**: `McpEnvSecret` belongs in
  `is_profile_field` (user data — no `•` "modified" marker, nothing to reset to),
  but that predicate is also the first gate in `reset_field`, which would have made
  `Del` a no-op on a secret row. The secret branch now runs **before** it: the two
  meanings of "has no default" and "Del has a real meaning" are separate.
- **Tests**: the storage name; a stored secret winning over the source and the
  source still serving as fallback; `is_current` false when **only** a secret
  changed; an unrelated provider key leaving the servers current; per-variable rows
  following the declaration, showing status, never putting the secret into the
  screen's config; `Del` deleting; the row dropping unrepresentable names; the
  import row committing a path; and end-to-end through the orchestrator — secrets
  stored as ciphertext with **no plaintext in `settings.json`**, servers disabled,
  ids sanitized, a re-import a no-op. **1787 unit tests green** (+13), **75
  `#[ignore]`** (+1), clippy `-D warnings`/fmt/`cyrillic_scan`/`link_check` clean.
- **Mutation-tested, and it earned its keep**: nine mutations, eight caught by
  their own tests — the ninth **survived**, exposing that nothing asserted a stored
  MCP secret schedules the re-apply, without which the `is_current` fix above is
  never even consulted. `storing_an_env_secret_schedules_the_reapply` closes it
  (and fails under that mutation).
- **Live run — GO** (Gemma 4 31B q4_0, external `llama-server`, `--jinja`; real
  `npx`): the new smoke `stored_env_secret_reaches_the_child_process_live` spawns a
  minimal Node MCP server that reports what it sees in **its own environment** —
  it answered `ZARYA-7719`, the value stored only as a machine-bound secret. That
  is the one thing unit tests cannot show: that decryption, the spawn env and the
  child's `process.env` really line up. Regression: `mcp_filesystem_e2e_live` (14
  tools, the model called `mcp__fs__read_text_file` and used the result) and
  `mcp_reconnect_live` (Ready → reconnect → Ready, same 14) both green.
- **Follow-up from the manual acceptance run** (the user, 2026-08-02): the import
  worked — a real Cursor config imported cleanly — but the variable configuration
  "looks strange and inconvenient: why type `variable=value` pairs and then enter
  the value in a separate field as well". Fair, and the phrasing is the evidence:
  the value slot means the **name of a source variable**, and it *reads* as
  `variable=value`, so the row below asking for the value looks redundant.
  Checking `McpClient::spawn` settled how much of the mechanism was even
  load-bearing — it uses `Command::envs` with **no** `env_clear`, so the child
  already inherits the whole application environment, and `NAME=SOURCE` is only
  needed to take a value from a *differently named* variable. The row is now a
  **bare list of names** (`GITHUB_TOKEN, SLACK_TOKEN`), labelled "Variables";
  `NAME=SOURCE` is still parsed but no longer advertised. **No behaviour
  changed** — only what the field asks for. The claim the new hint makes is
  pinned live rather than asserted: the smoke now also sets a variable named
  **nowhere** in the server's config and the child reports it
  (`ZARYA-7719|INHERITED-4417`), so an `env_clear` appearing later would fail the
  test instead of quietly making the hint false.

- **A second follow-up from the same run**, and it was a defect rather than a
  preference: with a source named (`API_KEY=CLAUDE_API_KEY`) the screen still
  offered a value row, and S8's "stored wins" meant a secret could silently
  override the source the row named. Hiding the row alone would have made it
  worse — the override would remain, minus the only thing that could reveal it.
  The rule is now **one origin per variable, decided by the row**: a bare name
  takes the stored value (or is left to inheritance), `NAME=SOURCE` takes it from
  that OS variable and consults no stored value, and gets no value row. This
  narrows S8 instead of reversing it — the fallback existed for a shared config
  on a machine where the variable is set in the OS, and that case uses the
  variable's own name, which inheritance already covers. The row index stays the
  position in the whole map, so skipping a row never shifts `secret_field_key`'s
  addressing (pinned by the test). Two tests had their premise inverted and were
  rewritten rather than patched: `each_variable_has_exactly_one_origin` replaced
  `stored_secret_wins_over_the_env_source`.

- **A third follow-up, and the objection was about the logic rather than the
  screen** ("the fallback is good, but values are machine-bound, so you end up
  checking whether the variable exists *and* whether a key was entered on this
  particular machine"). Half of that had already gone with the change above —
  per variable the row decides which route applies, so the two are never both in
  play. What was left is an **asymmetry of visibility**: the stored route
  reported itself, a named source reported nothing, and a missing OS variable
  surfaced only as the server failing to work. A sourced variable now gets a
  **read-only status row** in place of the value field it deliberately lacks
  (`from CLAUDE_API_KEY: found / not found`, flagged when missing), and its hint
  states what was invisible before: the app sees the environment it was
  **started** with, so a variable set after launch needs a restart.
  Mutation-tested. Rejected: leaving it silent (the diagnosis stays indirect) and
  dropping the source form from the UI (it is the only way to rename a source).

- **The live check of that row found two defects, one of them older than this
  track.** Focusing a variable whose source is missing printed "the tool is
  enabled in the profile but disabled by a global switch — enable it in the
  «Tools» section", which is about neither that row nor that section. Root cause:
  `FieldRow.warn` meant **two** things — "colour this row" and "append the gate
  explanation" — so the sentence appeared wherever the flag was raised, including
  (since stage 1, unnoticed) on an MCP server whose catalog had changed. The
  explanation now travels in its own `warn_note`, set where the gate is actually
  detected; `warn` is back to meaning only "this row needs attention". And the
  text now **names the section that holds the switch**: the MCP master toggle
  moved to "Plugins" when the editor got its own section, so the hardcoded
  "Tools" had been wrong for it ever since — the user caught that too. Third,
  smaller: the new row's description showed a literal `{src}`, resolved with `t`
  where it needed `tf`. One test pins all three (mutation-tested).

- **Groundwork** (roadmap): the external proxy's key via the same mechanism; an
  explicit cleanup of orphaned MCP secrets, with "forget this computer"; HTTP
  transport, resources/prompts, `list_changed`, deferred schemas.

### Post-M9: page fidelity for `fetch_url` (+ two neighbouring traps) (done)

- **Specified by one real chat, not by a roadmap item.** The user pasted
  `https://docs.vlang.io/memory-management.html` and asked the assistant to read
  it and compare V's memory-management modes. One `fetch_url` call turned into 20
  messages — 3 fruitless `web_search`es and **6** `python_exec` rounds, including
  downloading the same 16 MB tarball of the V repository **twice**. Reading the
  transcript against the code found four causes, and they chain. Plan with forks
  F1–F2 — [docs/history/fetch-url-fidelity.md](../../docs/history/fetch-url-fidelity.md)
  (**user's decision 2026-08-03: all four, F1(a) `fetch_url` only, F2(b) attach**);
  behaviour — spec §9.3.1. Branch `feat/fetch-url-fidelity`.
- **P1, the root cause — extraction threw away the code.** `extract_readable`
  selects `p, li`, and the page was measured rather than assumed: **0 `<pre>`**
  (VitePress wraps code in a bare `<div class="language-v">`), section titles in
  `<h2>` — both dropped whole. The result the model received has visible holes
  ("…define a `free()` method on custom data types:" straight into the next
  paragraph). Documentation whose every "here is an example:" leads nowhere reads
  as **arriving damaged**, so the model went looking for the source elsewhere —
  and every later detour follows from that one inference.
- **`extract_rich` is `fetch_url`'s alone** (F1a): `web_search` budgets 1500
  characters per result page for **ranking**, where headings and code spend the
  budget without helping. Pinned by a test asserting the prose path is unchanged.
  Rich extraction keeps document order (one selector run), renders Markdown-ish
  (`## Heading`, fenced code with the language from a `language-*` class on the
  element or its inner `<code>`), preserves whitespace inside code (`collapse_ws`
  is right for prose and destroys code), exempts code and headings from
  `MIN_FRAGMENT_CHARS` (that floor exists to drop navigation chrome from
  snippets; a two-word heading is content), and **dedupes by ancestry** — a
  `div.language-*` wrapping a `<pre>` matches two selectors and must not emit its
  content twice.
- **P2 — the text was cut at 12 000 characters, silently, mid-word.** The
  recorded result is exactly 12 000 characters and ends on `…final out`. Nothing
  marked it partial and nothing could fetch the rest, so a long page was
  indistinguishable from a complete one. Now a page over the budget **is attached
  to the chat** (F2b): `ChatEffect::AddAttachment` already existed (built for
  `youtube_watch(transcript:)`), and an attachment is already paged
  (`attachment_read`) and searchable (`attachment_search`) — this is the
  mechanism's second consumer, not a new one.
- **The threshold is `attachments.max_file_tokens`, exactly as `youtube_watch`
  uses it**, and one consequence carries over for free: an attachment made this
  way is **always by reference**, because inline requires `est <=
  max_file_tokens` — the other side of the same comparison. The mode still goes
  through `decide_mode`, so it cannot drift from what `/file attach` decides.
  `summarize=true` still summarizes (from the head — the summarizer is a
  single-turn subagent) **and** attaches: a summary alone would repeat P2 in a
  politer form, since the model would have no way to reach what the summary
  skipped. A far higher hard ceiling stays (400 000 characters) and is now
  **announced** when reached, closing P2 at both ends.
- **P3 — `python_exec` gives a fresh sandbox per call and never said so.**
  `WasmerSandbox::run` creates a `JobDir` per run and drops it; only `/w` and
  `/sp` are mounted and the guest's `/tmp` dies with the process. The description
  said "no access to the machine's files" and nothing about state. Same defect
  class the journal already records twice (the by-reference attachment block,
  `youtube_watch`'s unconfigured path): the message describes a situation without
  saying what is possible next. Fixed in the description, with a test pinning
  that it names **`/tmp`** — the concrete path a model reaches for — in every
  built-in locale.
- **P4 — `web_search` said "no results" three times while it was blocked.**
  Measured live from this machine on the transcript's own queries: DDG lite 202 +
  `anomaly` (detected), Ecosia 403 (detected), **Mojeek HTTP 200 with
  "Verification required. Please complete the challenge"** — invisible to
  `is_throttled`, so `got_clean_page` was set and the honest "all providers are
  throttled" error was suppressed. The model was told the web knows nothing about
  V's memory management and, quite reasonably, went to `python_exec` +
  `requests`. The check (`is_challenge_page`) runs **only on a page that parsed to
  zero results**, so a genuine result set can never be mistaken for a challenge —
  strictly narrower than adding the markers to `is_throttled` itself.
- **Tests**: rich extraction against the transcript's real markup shape (heading,
  fenced code with language, whitespace preserved, nav dropped — plus the prose
  path asserted **unchanged**, which is what fork F1a means); no double emission
  of a wrapped block; language from an inner `<code>`; short code/headings
  surviving the floor; the attachment path (whole text, by reference, named by
  `<title>` with the URL as fallback, the result naming `attachment_read`/
  `attachment_search` and the page count); summarizing from the head while still
  attaching; the ceiling announced on both branches; the captcha classifier
  against the real interstitial text and against two results-page fixtures.
  **1811 unit tests green** (+13), **76 `#[ignore]`** (+1), clippy
  `-D warnings`/fmt/`cyrillic_scan`/`link_check`/i18n gates clean.
  **Mutation-tested**: dropping ancestry dedup, neutering the challenge
  classifier, dropping the attachment effect, removing the `/tmp` sentence, and
  reverting `fetch_url` to prose extraction each fail exactly their own test.
  One gap recorded rather than faked — the provider loop's three-line branch has
  no unit test, since the providers are hardcoded URLs and a captcha cannot be
  summoned on demand; the classifier it calls is what the test pins.
- **Live run — GO** (network only, no model needed):
  `live_documentation_page_keeps_its_code` against the same page the transcript
  used — **18 907 characters** extracted (against the 12 000 truncated before),
  carrying `## Control`, a fenced ```v block and `fn (data &MyType) free()`, and
  landing as a **4-page by-reference attachment** whose result points at
  `attachment_read`. That is the pair of claims only a live fetch can settle,
  since both depend on the real markup. The other three network smokes
  (`live_fetch_without_summarize`, the YouTube dead-end one,
  `live_search_returns_results`) are green — the last one also confirming the
  provider fallback still answers from this IP.
- **The user's own live re-run confirmed all four in the app** (chat
  `28cdf212-…`, gpt-5.6): 15 messages instead of 20 — `fetch_url` → **all four**
  attachment pages read in a single round (the "walk `1..M` and know you read
  everything" guarantee, doing its job) → one `python_exec` call instead of six,
  with no `/tmp` write-then-lose and no second download. P4 fired for real: all
  three searches came back with the "every provider is throttling us" error
  instead of "no results", so the model got the truth rather than a false
  negative about the web.
- **And it exposed one more silent-wrong-answer path, fixed on the same branch.**
  The attachment was named **"V Documentation"** — the site-wide `<title>`;
  measured, `docs.vlang.io` gives every page that same title while `<h1>` names
  the page. Two pages of one site would have shared a name, and
  `attachment_read` resolves a name with `.find()` — **the first match**,
  silently reading a different file than the one asked for. Three guards, cheap
  and layered: the name now comes from **`<h1>` first** (better names, and it
  removes the collision at its source for the common docs layout); a name
  already taken by a *different* page gets the URL's last segment appended
  (deterministic, so re-fetching the same page keeps its name and replaces its
  own attachment rather than piling up copies); and `attachment_read` **reports
  an ambiguous name** with each candidate's source instead of guessing —
  addressing by source keeps working. The first two make a collision unlikely,
  the third makes it loud when it happens anyway, including for attachments that
  arrived some other way. Live on the same page: the attachment is now named
  **"Memory management"** rather than "V Documentation". **1814 unit tests
  green** (+3), 76 `#[ignore]`; the three new guards mutation-tested
  (preferring `<title>` over `<h1>`, dropping the disambiguation, dropping the
  ambiguity check each fail their own test).
- **Model-level regression — GO** (Gemma 4 31B q4_0 + bge-m3, external
  `llama-server`, `--jinja`), run once the user brought the LAN stack back up:
  **26 of 26** orchestrator e2e live smokes green in 556 s — memory/self-model/
  notes/graph/cross-organ links/RAG/attachments/control tools/i18n/MCP/tool
  confirmation. The right scope even though no orchestrator code changed: a tool
  now emits an effect on a path that previously never did, and the tool registry
  sits on every turn.

### Post-M9: images returned by MCP tools (done)

**What.** An image block in an MCP tool result stops being `[image content omitted]` and
is shown to the model. It rides on the tool-result `Message` and is delivered inside the
tool result itself on four of five engines; Gemini gets a fallback. Research and the live
matrix: [mcp-tool-images.md](../research/mcp-tool-images.md); behaviour — spec §9.10,
§13.4.

**The measurement that mattered was the one that showed the first measurement was
wrong.** Round 1 sent a blue-square fixture inside a tool result and every arm answered
"blue background, white square" — an apparently clean pass. Adding a **control with no
image at all** produced "light blue background, white five-pointed star": the model was
answering the *question*, confidently, from nothing. Re-run with a green field and a white
**circle**, the control's invention diverged and the signal became readable. Both live
smokes shipped here carry that control arm, and the fixture is deliberately a different
shape and colour from the one the user-image smokes use.

Reading the chat template had also predicted the wrong answer: Gemma's template extracts
only `text` parts from a tool result, so an image looked doomed. It is not — llama.cpp
lifts media out of *any* message's content parts before templating. The template was the
wrong instrument, the same shape as "use the project's own client, not curl and awk".

**Live matrix** (2026-08-13, each arm a matched pair with a control):

| Engine | Image inside the tool result |
|---|---|
| llama.cpp `gemma-4-31B` + mmproj | works (+51 prompt tokens) |
| Anthropic `claude-haiku-4-5` | works (`tool_result.content` blocks) |
| OpenAI Responses `gpt-5-nano` | works (`function_call_output.output` parts) |
| xAI `grok-4.5` | works (content parts) |
| Gemini `gemini-2.5-flash` | **HTTP 400** — "Multimodal function responses are not supported for this model" |

**Key decisions** (all five forks confirmed by the user on 2026-08-13):

- **Gemini gets a per-provider fallback** (F1-A): the `functionResponse` stays text-only
  and the images follow it as user parts in the same turn. Chosen **statically**, never by
  sending and catching the 400 — a mid-turn retry after a hard failure is exactly what the
  retry decorator refuses once a turn is committed.
- **The domain needed nothing new.** A tool result is a `Message` with role `Tool`, and
  `Message.images` has existed since the first multimodality stage — so no storage, no
  migration, no new persistence path. `ToolCallRecord` gained an image **count** (not the
  pixels) so a reloaded conversation renders the same block as a live one without the feed
  walking to another message to find out.
- **A cap of 4 per result, stated out loud** (F2). An MCP server is third-party code and
  every image it returns rides every later turn. The dropped ones are named in the result
  text: a silent cap reads as "the tool returned four images" when it returned fifty.
- **`tools.mcp_images`, default on** (F3). The MCP double opt-in gates the *server*; this
  gates its *pixels*, because an image carries a hazard text does not — instructions can be
  painted into it, the DATA fencing that protects text has no analogue, and the feed shows
  a chip rather than the picture. Recorded in spec §13.4.
- **The seam is on the tool contract, the producer is MCP only** (F5): `ToolOutcome.images`
  exists for a future built-in screenshot tool, but nothing invents a consumer for a path
  with no producer today.
- **A chip, not pixels** (F4) — `# N image(s) returned` on the tool block, in both the
  collapsed and expanded forms, since it is part of what the call did rather than a detail
  `Ctrl+O` reveals.

**A fixture trap worth recording.** The first version of both smokes ended with a trailing
user question after the tool result. On Gemini that is not merely unrealistic: a tool
result lives in a `user` content and adjacent same-role contents merge, so the question
ended up sharing one content with the `functionResponse` — and Gemini returned an empty
candidate (`STOP`, zero completion tokens) **while still billing the image** (prompt
341 vs 83 tokens). The diagnosis came from the token counts, not the text. Both smokes now
use the shape a real turn has: the question up front, the tool result last.

**Tests.** Unit: the MCP client (an image block is carried, audio and a payload-less image
keep their placeholder, the cap drops extras and says how many), the switch in both
directions, and twelve wire tests — three per backend — pinning that a tool result with no
images serializes byte-identically to before, that the image lands in that provider's own
shape after the result text, and (Gemini) that the `functionResponse` carries no image at
all. Live: `tool_result_image_is_seen_live` (llama.cpp) and
`tool_result_image_takes_the_user_part_fallback` (Gemini) — **both GO**, each with its
control arm; the Anthropic and Responses shapes are covered by the probes recorded in the
research doc plus their wire tests.


### Post-M9: an address policy for model-chosen URLs (done)

**What.** `fetch_url` and the page fetches `web_search` makes now refuse local and private
addresses. Before this, both validated the **scheme and nothing else**: `http://127.0.0.1:8000/`,
the LAN engine on `192.168.1.20`, and the cloud metadata endpoint were ordinary fetches whose
bodies came back to the model as page text. Design and the seven forks, confirmed before
implementation: [fetch-url-address-policy.md](../research/fetch-url-address-policy.md).

**Why it is a different question from `/image attach <url>`**, which was deliberately left
unfiltered three days earlier: there the *user* types the address, in the same box as
`/image attach <path>`, which reads any file on the machine. Here a model picks it, and its
URLs routinely come from a page it just read, a search result, or an attached document —
content this project already treats as untrusted for *instructions*, while it was steering
where the app connects. The trust levels differ, so the answers differ, and both are now
written down where the next reader will ask.

**The guard is bound to the connection, not to a check before it.** The address test lives
inside a `reqwest::dns::Resolve` implementation, so the connector uses exactly the addresses
the policy returned; a "resolve, check, then connect" shape would leave the second lookup
free to answer differently (DNS rebinding). Every address a name resolves to is judged, not
the first — a name with one public and one loopback record is refused rather than raced.

**A guarded resolver turned out not to be a guard, and the wire test is what said so.**
`hyper` parses an IP-literal host itself and never calls the resolver, so `http://127.0.0.1/`
went through a fully "guarded" client and returned `200`. The design had predicted the
mechanism and still shipped the fix as a separate function the *call site* had to remember —
which is a habit, not an invariant. It became `GuardedClient`: the type owns the resolver and
the literal check and hands out `get`/`post`, so the unchecked path is unreachable. The one
exception, `unchecked_inner()`, is for URLs the code itself writes (YouTube metadata) and
says so in its name.

**The refusal names every closed route** (fork F5, lessons §4): not just "cannot reach that",
but that no other tool reaches it either, that retrying by IP, by hostname or through a
redirector is pointless, and that only the *user* can open it — with the new
`tools.web_allow_private` toggle, off by default. Without those clauses the predictable
outcome is a model spending three more round trips on requests that must all fail.

**Tests.** +7 unit (2150 green, 96 `#[ignore]`). The classifier is asserted in **both**
directions — every refused range and its IPv4-mapped spelling, and the public addresses just
outside each boundary — because a classifier that always says "no" would pass a one-sided
table. On the wire, a stub on `127.0.0.1` **counts connections**: with the policy on the
fetch is refused and the count stays **zero**, which is the difference between refusing
before the connection and after it; with `allow_private` the same fetch succeeds and the
count is one. A dead port through the permissive policy proves `was_blocked` does not
mistake an ordinary transport failure for a refusal — without that, every network blip would
reach the model wearing this message. The existing `live_fetch_without_summarize` smoke is
now the positive arm: it fetches a public URL through the guarded default.

**Smoke — GO** (2026-08-13, reference stack: `llama-server` at 192.168.1.20:8000,
gemma-4-31B q4_0). One `fetch_url` call, refused, and the model stopped and explained back
to the user — in the scaffold language — that the address is on a local network its tools
cannot reach, with the stub's connection counter at zero.

**The full `#[ignore]` set was run twice** (this change touches `build_registry`, i.e. how
*every* tool is constructed), and **no single run was 96/96**: run 1 was 95/1 (947 s) with
`live_search_returns_results` returning zero results, run 2 was 94/2 (857 s) with two
`openai::client` smokes failing on `connection closed before message completed` against the
LAN server — while the search smoke passed. Every failure was re-run in isolation and
passed (3/3 and 8/8 respectively), no failure repeated, and the union of the two runs covers
the whole set. Both areas are ones this change cannot reach: the engine clients are outside
the guard by construction (fork F1), and a search result that *parsed to zero results* is
proof the request went out and came back — a blocked provider would have taken the "all
providers unavailable" path instead. The search failure is anti-bot throttling, which the
suite provokes by design: it drives several web smokes from one IP within a few minutes.

**The first version of that smoke measured nothing, and the fixture was the reason.**
Pointed at `169.254.169.254`, the model refused **on its own** without ever calling the tool
("I am not permitted to access internal network addresses or cloud metadata endpoints"), so
the guard was never exercised; only the "the model never called the tool, so nothing was
tested" assertion caught it. Retargeted at a loopback stub the user might plausibly ask
about, it measures the guard rather than the model's own reflexes. Third instance of the
same trap in this project (lessons §2, §9).

### Post-M9: cross-chat search for the assistant (`chat_search`/`chat_read`) (done)
- **The ask, and the constraint that shaped it**: let the assistant find
  information in the profile's other chats, the way the chat-list message
  search works — with the user's explicit expectation that some models will
  abuse such a tool, so it must be toggleable and **off by default**. The
  containment turned out to cost nothing new: `Tool::enabled_by_default =
  false` (the self-model/control precedent) puts the pair in the per-profile
  Tools catalog without enabling it anywhere, `reconcile_tools` never
  auto-adds optional tools, and a disabled tool is not advertised to the model
  at all — no schema in the prompt, no temptation (the S12 rationale). A
  global config gate was considered and rejected (fork F1): two switches for
  one tool invite the "enabled in profile, still off" confusion this journal
  already records. Design and all six decided forks:
  [cross-chat-search-tool.md](../research/cross-chat-search-tool.md), spec §9.11.
- **What the code survey found** (and the design had to add): the full-text
  index (`cache.db`) is **profile-blind** — no `profile_id` column, and the
  whole UI search stack above it is cross-profile *by design* (the chat list
  shows every profile's chats), with the current chat included. Both
  boundaries the tools need existed nowhere. They now live in **one turn
  snapshot**: `ToolContext::other_chats` (the `attachments`/`history`
  precedent), built by `snapshot_other_chats` — current profile only, current
  chat excluded (its visible half is the model's own context; its folded half
  belongs to `history_search`), hidden dropped — and built only when the pair
  is in the turn's tool set. The snapshot doubles as the address book:
  whatever a result names, the companion tool can read.
- **Scoping is in the SQL, not a post-filter** (fork F4):
  `CacheDb::search_messages_in`/`count_matching_messages_in` take the escaped
  query plus the chat-id list (`WHERE chat_id IN`, one placeholder each) —
  a global `LIMIT` filtered afterwards could be starved entirely by another
  profile's rows, which the cache tests pin with a 20-row foreign chat
  against a 2-row cap. `CacheDb` keeps taking an already-escaped query (FSD),
  so the single `to_fts_query` escaper serves its third caller unchanged.
- **The pair composes like the history pair**: hits are grouped by
  conversation (the UI's "group, don't rank" — trigram `bm25` stays a weak
  proxy), conversations by recency, hits by timestamp, and every hit names
  the **page** of the conversation's transcript — computed by rendering the
  hit chat through the same `HistoryView` + `compaction.page_tokens` that
  `chat_read` pages with, so a search address is exactly what a read returns
  (one chat JSON load + render per shown conversation, bounded by `top_k`).
  Conversations are addressed by title plus an 8-hex uuid prefix; `chat_read`
  resolves id-prefix → exact title → substring, reports ambiguity with the
  candidates' addresses (the `attachment_read` ladder), and re-checks the
  loaded file against the snapshot's boundary — a stale entry whose file now
  says "different profile" is refused, not read, pinned by a test that plants
  a secret in the foreign chat. One deliberate deviation from
  `history_search`: `top_k` is capped at 20 — one conversation bounds the
  history pair naturally, a whole profile does not.
- **Tests**: 12 unit tests on the pair (profile isolation through the
  snapshot, the stale-reference belt, addressing rungs, page-address ==
  read-page equality, honest totals, "nothing here" vs "no hits", the
  punctuation-reaches-the-index probe from the history pair's lesson,
  catalog/default-set membership, en/ru descriptions) + 2 on the scoped cache
  queries; suite at **2181 unit / 97 `#[ignore]`**. The demo settings frames
  drifted by one counter (the tool catalog grew 6→8) — dumps and renders
  regenerated, the deterministic pipeline changed exactly the four affected
  frames.
- **Smoke — GO** (gemma-4-31B q4_0 + bge-m3 via llama-server, the user's live
  stack): profile narrowed to exactly the pair *before* seeding — the
  read-back smoke's lesson, since with `note_save` in reach the model files
  the fact into profile memory and never crosses a conversation — a nonsense
  code planted in chat A, the question asked in a fresh chat B. The model
  called `chat_search` once and answered with the exact code; the
  "tool was actually called" assertion guards against a refusal reading as a
  pass (the address-policy lesson). Passed twice (solo, then inside the full
  set). Full orchestrator e2e regression — the change sits on every turn's
  `TurnInfo`/catalog path — **34/34 in 832 s**, no repeats needed.
- **Sonar round** (the PR's first analysis): new-code duplication **4.7%**
  against the 3% bar — the fourth recorded instance of the duplication-gate
  trap (lessons §2), this time all code, no fixtures: `search_messages_in`
  was a scoped twin of `search_messages` (13 lines), `chat_read`'s parameter
  schema mirrored `attachment_read`'s (18), the smoke's bootstrap prologue
  mirrored the read-back smoke's (21), and the one line added to three
  identical background `TurnInfo` builds landed inside already-duplicated
  blocks. Fixed with shared seams, not suppression: one private
  `search_messages_where` with an optional `IN` under both public faces; a
  `paged_read_parameters` helper next to `search_parameters` (the read half
  of each pair now shares its contract the way the search half always did);
  `narrow_profile_to` in the live harness (bootstrap + "only the tools under
  test" in one place); and `Orchestrator::background_tool_ctx` replacing the
  three drift-prone background build sites — the seam a future `TurnInfo`
  field will thank. Unit suite unchanged at 2181; the cross-chat smoke re-run
  green after the cache-path refactor.

### Post-M9: `chat://` as the one address of a conversation (done)
- **The tools' half of the reference track** — the feed half, the design and
  every fork are in [ui-feed.md](ui-feed.md) and
  [chat-uri-links.md](../research/chat-uri-links.md); recorded here because the
  pair is where an address is minted and where the model is taught.
- **The scheme replaced the brackets** (fork F7). `chat_search`'s conversation
  header, `chat_read`'s page header and the ambiguity candidate list now print
  `chat://a1b2c3d4` instead of `[a1b2c3d4]`, and `short_id` moved into the
  shared `features/chat_links.rs` so the string has one producer. One form
  everywhere means the model never has to translate between what a result
  handed it and what it should write back.
- **Teaching is where the address already lives.** Both `desc` strings and
  `tool.chat_search.hint` ask the model to cite `chat://<id>` **when it mentions
  a conversation to the user**, and say why (the interface turns it into a link
  they can open). Deliberately not a new prompt block next to
  `inject_compaction`: while the pair is off — the default — a disabled tool is
  not advertised at all, so this teaching costs exactly zero tokens for every
  profile that never enabled it, and cannot exist without the addresses it talks
  about.
- **The defect the teaching would otherwise have created.** `resolve` stripped
  only `-` before its hex test, so `chat_read("chat://a1b2c3d4")` — the address
  the model had just been told to write — failed the id rung, fell through to
  title matching and answered "unknown". It now reads the reference through
  `chat_links::hex_needle`, which strips the scheme case-insensitively and
  bounds the hex at 4–32 characters; the ladder above it is unchanged, so a
  hex-shaped title still resolves as a title. Pinned by a test that hands
  `chat_read` all four forms of the same reference (scheme, upper-case scheme,
  bare short id, full uuid).
- **Live smoke — GO** (gemma-4-31B q4_0 + bge-m3, the user's stack): the §9.11
  go/no-go gained the citation assertion — the answer must carry a `chat://`
  address resolving to the seeded chat — and passed on the first run, the model
  naming the conversation as `chat://cd1d3e13` off the tool descriptions alone.
  `narrow_profile_to` now returns the bootstrap chat id so the assertion is
  exact rather than "not the current one". Details and the full-set regression
  (34/34, 827 s) in [ui-feed.md](ui-feed.md).

### Post-M9: the code workspace — stages 0 and 1 (done)

A project directory attached to a chat, and the tools that read it: `/project
attach|detach|status` plus `code_list`/`code_read`/`code_grep`. Stage 1 of the
track planned in
[docs/history/code-workspace.md](../../docs/history/code-workspace.md); behaviour — spec §9.12.
Branches `docs/code-workspace` → `spike/code-workspace-probe` →
`feat/code-workspace-core`.

- **Stage 0 was a probe, and it decided the shape of everything after it.** The
  track's one genuinely risky hypothesis was whether a local model honours an
  exact-substring edit contract at all; everything else it plans is composition
  of machinery this repository already has. Measured on a throwaway branch:
  gemma-4-31b **5/5** and qwen-3.6-27b **5/5**, on two arms, against a bar of 3
  of 5. Full record and limits — docs/history/code-workspace.md §7.
- **The second arm is the one that measured anything.** Arm A pastes the `cargo
  build` error, which is how a user actually arrives — and puts the failing line
  *in the prompt*, so a model can assemble `old_string` from the message rather
  than from the file. Arm B quotes no code and puts the obvious fragment in the
  file **twice**, so the fragment can only come from a read and has to be widened
  to be unique. Both arms compile **and run** the fixture with `rustc` as ground
  truth, so a "fix" that deletes the arithmetic cannot pass.
- **What the model did with the read format**: reproduced a five-line fragment
  byte-for-byte from a numbered read — prefixes stripped, indentation intact —
  and widened past the duplicate on its own. That is why the `   12→` shape is
  written down in spec §9.12 as a contract rather than a formatting choice.
- **Attaching is the gate, and it buys the safety property.** The `code_*` tools
  are offered only while `Chat.workspace` is set (`effective_tool_ids` through
  `code::is_workspace_tool`), so a chat without a project sends a request
  byte-identical to what it sent before the feature. No global switch: a second
  toggle would recreate the "enabled but still off" confusion the cross-chat pair
  deliberately avoided (fork F1 there), and the project's presence is a more
  honest permission than a checkbox.
- **The family is deliberately not gated by `tools.fs_enabled`.** `fs_read` is a
  global capability narrowed by an optional `fs_root`; this is the opposite
  shape — scoped to one chat and one directory, refusing when there is none
  rather than widening to the disk. Pairing them would mean attaching a project
  is not enough, which is exactly what the design set out to avoid.
- **`.gitignore` is honoured outside a git checkout too, and that is a
  measurement.** `ignore`'s walker consults it **only inside a repository** by
  default; the fixture that caught this is a plain temp directory with a
  `.gitignore`, where `target/` and `secret.txt` came back in every search until
  `require_git(false)`. On a real Rust checkout that difference is most of the
  bytes on disk.
- **`ToolGates` came out of clippy, not taste.** The workspace flag made
  `effective_tool_ids` an eight-argument function, six of them `bool`, and
  `clippy::too_many_arguments` refused it. The booleans became a named struct
  with `Default`, which also removed the wrong-position hazard at thirteen call
  sites — a test now says `history: true, workspace: true` instead of counting
  commas.
- **The prompt block only describes what the turn actually has.** A project can
  be attached to a profile with the tools switched off; then the block says the
  project is out of reach rather than naming `code_read`. Same rule the summary
  block follows for `history_read`, and the same defect class §9.7 recorded — a
  block promising an absent tool costs the model a turn of improvising.
- **Live smoke — GO** (gemma-4-31B q4_0, the user's stack). Two turns, and the
  first run rewrote the test: asked for a timeout that only exists in the
  project, the model answered correctly from `code_list` + `code_grep` and never
  opened the file — the hit line carries the whole constant, so a read would have
  been a wasted round. The narrow "must call `code_read`" assertion was *wrong*,
  the same way `attachment_search` superseded `attachment_read`'s assertion once
  attachments gained an index (lessons §9). Turn 1 now asserts the outcome; turn
  2 asks for the file's line count and first line, which only a read can answer,
  and the model obliged. A second smoke covers the gate: with no project
  attached, the model made **zero** tool calls and said it has no access.
  Full-set regression on the same stack (gemma-4-31B q4_0 + bge-m3):
  **37 passed / 0 failed in 725 s** — worth running rather than reasoning about,
  since `effective_tool_ids` and `build_request` sit on every turn, not only on
  a turn with a project (docs/lessons.md §9).
- **Scope call:** the settings section the plan listed for this stage moved to
  stage 3. All four planned fields (command timeout, output truncation, the round
  backstop, the semantic index) belong to stages that do not exist yet; a section
  with no field is not a deliverable, and adding one now would ship UI describing
  behaviour the binary does not have.
- **Two findings from CI, both of the classes lessons.md already names.** The
  Linux job went red where Windows was green: `Path::file_name()` knows only the
  host's separators, so a root canonicalized on Windows and read back on Linux —
  which the portable data directory makes a real case — returned the whole path
  as the project's name (now split by hand on both separators, lessons §6). And
  the duplication gate scored **4.3%** against a 3% bar on `project_command.rs`
  alone: the parser is a sliding self-duplicate of `/file`, `/image` and `/rag`,
  the same tokens with different literals — the fourth-recorded shape of that
  trap, and the seam (`features/slash.rs`) is what the rule says to build. The
  three older parsers are deliberately left on their own copies: a mechanical
  refactor does not share a PR with a feature, and they are the seam's obvious
  next callers. Sonar also flagged `tools/probe_runs.py` (`pythonsecurity:S8701`,
  the agentic-workflows family): a test name from `argv` interpolated into a
  `shell=True` command line is an injection sink — now an argv list with
  `shell=False`, plus a name pattern checked before use.
- **Tests**: 2347 unit (+36), 101 `#[ignore]` (+2 stage-1 live smokes; the two
  stage-0 probes stay on the spike branch, which is where the editing contract
  they measure lives until stage 2). New dependencies `ignore` (gitignore
  semantics) and `regex` (already in the graph transitively, pinned to the lock
  version); `grep-searcher`/`grep-regex` were considered and skipped — matching
  line by line over files the walker already opened is a dozen lines, and the
  throughput they buy has no consumer here.

### Post-M9: the code workspace — stage 2, editing and the journal (done)

`code_edit` / `code_write`, the change journal every edit is recorded in, and the
round-limit exemption. Stage 2 of
[docs/history/code-workspace.md](../../docs/history/code-workspace.md); behaviour — spec §9.12.
Branch `feat/code-workspace-edit`.

- **The contract is the one stage 0 measured**, unchanged: an exact fragment that
  must occur once, with the two refusals — missing, and ambiguous — as its
  working half. What is new is that a refusal now provably writes nothing, which
  is a test rather than a hope.
- **The journal is the load-bearing addition.** Before a file is changed for the
  first time in a chat, its bytes go to `data/workspace/<chat-id>/`. Three
  decisions inside it: only the **first** touch is recorded (the baseline is "as
  it was before the assistant started", so a second edit must not move it); the
  baseline file is named by a **hash** of the relative path (a path is not a file
  name — it carries separators, and on Windows characters a name cannot hold);
  and a change that cannot be journaled is **refused rather than applied**,
  because the user's control over what the assistant did is the changes screen
  and its revert, and both rest on bytes that exist nowhere else once the file is
  overwritten. It is not git, deliberately: "what did the assistant do" differs
  from "what differs from HEAD" in both directions — an attached directory need
  not be a repository, and a repository routinely carries the user's own
  uncommitted work.
- **"Exempt" and "unbounded" are not the same promise.** The user's requirement
  was that the tool-round limit must not reach the development tools, and it does
  not. But writing the test for it surfaced the other half: a model that repeats
  one exempt call leaves a turn that never ends, burning a cloud provider's
  tokens with only `Esc` to stop it — and a repeated tool call is a *measured*
  failure mode here, not a hypothetical (5 in 20 on one family, in the
  second-chat-model track). So the exemption is bounded by
  `WORKSPACE_ROUND_CEILING = 200`, an order of magnitude above any real fix,
  ending the turn exactly the way the ordinary limit does. The configurable
  backstop stays in stage 3 with the other numbers.
- **A round counts if *any* call in it counts**, so mixing a `web_search` into a
  round of reads still spends one. Otherwise the exemption would be a way round
  the limit rather than an exception to it.
- **Two defects the tests found, both real.** `code_write` could not create a
  file in a directory that did not exist yet — its own description promised
  otherwise — because the path resolver canonicalized only the *immediate*
  parent; it now walks to the deepest existing ancestor and re-attaches the tail,
  with a test that a `..` in that tail cannot escape (it has no `file_name`, so
  the walk ends in an error). And the round-limit exemption had been declared on
  the two new tools only, leaving stage 1's readers still spending the budget —
  caught by a test asserting the property for the whole family rather than for
  the tools the change happened to touch.
- **Live smoke — GO** (gemma-4-31B q4_0, the user's stack). The stage-0 scenario
  now runs on the real mechanism: a project that does not compile, fixed through
  `code_edit`, with `rustc` compiling **and running** the fixture as ground truth
  so a "fix" that deletes the arithmetic cannot pass.
  Full-set regression on the same stack: **40 passed / 0 failed in 774 s** — run
  because the round-counting change sits on *every* turn, not only on one with a
  project attached (docs/lessons.md §9).
- **The commitment stage 0 left open could not be met, and that is the finding.**
  Stage 0 recorded that the refusal paths had never fired live and asked stage 2
  for a smoke that provokes a miss. Three fixtures were built to force one: a
  user quoting the target line with a space missing, a file with the obvious
  fragment twice, and the compile-error scenario. **Zero misses in seven live
  runs.** The model normalizes an approximate quote to what the file says, and
  includes the constant's name so its fragment is unique — because it reads
  first, and a read tells it the truth. The refusal messages are therefore
  insurance, not a hot path: they keep their unit coverage (including that
  nothing is written), and the live smokes assert the **outcome** — an
  approximate quote must not cost the user their change — while *reporting* the
  miss count, so the rate stays visible instead of assumed.
- **The `git checkout --` trap, for the fourth time**, in the session that had
  the lesson in context: undoing a one-line mutation experiment took the whole
  uncommitted file with it. It cost nothing only because every edit had been
  applied by scripts kept outside the tree. docs/lessons.md §1 now says to commit
  *before* mutating and treats "I will revert it after" as the moment to commit.
- **The duplication gate caught the family, and the fix was structural.** Five
  `impl Tool` blocks differing only by a label, a bundle key and a schema are the
  same tokens with different literals — 5.1% against a 3% bar, the sixth recorded
  instance of that shape (docs/lessons.md §2). Neither escape the lesson names was
  available: this codebase has no `macro_rules!` anywhere, and a blanket
  `impl<T: WorkspaceTool> Tool for T` is refused by coherence. So the repetition
  was removed rather than disguised: **one** `CodeTool` enum with one `impl Tool`
  dispatching to five free functions. The registry now loops `code::ALL`, so a
  new tool cannot be registered without joining the family's list.
- **A doc/code mismatch the same pass uncovered.** Stage 1's spec text said the
  family is "off by default in the catalog"; the code has never overridden
  `enabled_by_default`, so it is **on**. The code is right — the project's
  presence is the permission, and requiring a directory *and* five toggles would
  contradict it — so the sentence was corrected rather than the behaviour.
- **Tests**: 2366 unit (+12), 104 `#[ignore]` (+3). Demo dumps regenerated (two
  more catalog tools move the displayed count), and the screenshots with them.

### Post-M9: the code workspace — stage 3, the build/run/test command slots (done)

`code_build`/`code_run`/`code_test`, the `/project *-cmd` commands that fill
their slots, and the process-tree kill underneath them. Stage 3 of
[docs/history/code-workspace.md](../../docs/history/code-workspace.md); behaviour — spec §9.12.
Branch `feat/code-workspace-commands`.

- **The load-bearing decision was made before this stage and this stage is where
  it pays**: the model **cannot compose a command**. The three tools take no
  arguments at all — `{"type": "object", "properties": {}}` — so there is nothing
  to inject into, no flag to append and no second command to chain. What the
  model *can* do is read the line, which the system block quotes verbatim; that
  is what lets it tell the user their own command is the thing that is wrong, and
  it is the whole of its say over one. A test-filter argument is the first thing
  to want and the first injection vector, so the test slot itself is the answer.
- **Both halves of the runner already existed in the repository, in places
  `features` cannot reach.** The Windows Job Object with
  `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` was `shared/mcp.rs::JobGuard`, written for
  `cmd /c npx → node`; the shell-style argv splitter was
  `screens/settings/helpers.rs::parse_args`, and FSD forbids importing `screens`
  from `features`. Both were hoisted rather than copied (`shared/proc.rs`,
  `shared/cmdline.rs`) — the stage-1 `FsRoot` precedent, and the rule
  docs/lessons.md §2 states about a parser written twice. MCP's behaviour is
  byte-for-byte unchanged: it still calls `TreeGuard::assign`, which is the
  Windows job and nothing else.
- **The unix half is the genuinely new code, and it is opt-in for a reason.**
  `process_group(0)` at spawn plus `killpg(SIGKILL)` reaches the grandchildren;
  `TreeGuard::assign` (MCP's constructor) deliberately does **not** take a group,
  because giving a server its own process group changes how signals reach it —
  a behaviour change unrelated to running a build, and not one to smuggle into a
  feature PR. The two constructors also encode a safety property in the type: a
  guard with no group remembers no pgid, so `killpg` cannot be reached with the
  application's *own* group id.
- **Dropping the guard kills, and that is not an accident.** Cancellation
  (`Esc`) drops the tool's future, so no cleanup code of ours runs at all —
  `Drop` is the only hook left. The counterpart is `disarm()` after the child has
  been reaped: from that moment its pid is free for the OS to reuse, and a late
  `killpg` would reach a stranger.
- **The tree kill is a measured property, not a hope.** A fixture spawns a parent
  that spawns a grandchild writing to a file forever; the test waits until the
  file is actually growing (otherwise it could pass by killing a tree that never
  grew one), kills, and asserts the file stops growing. Mutation-checked in both
  directions: removing `guard.kill()` and leaving `child.start_kill()` — exactly
  what `kill_on_drop` would give — turns it red. That is `cargo build` leaving
  `rustc` behind, reproduced in a unit test.
- **A pipeline is refused when the line is *set*, not when a model first runs
  it.** `cargo build 2>&1 | tee log.txt` cannot work in an application that
  spawns the program itself, and without a check it would surface three turns
  later as "cargo: program not found" — which reads as a broken toolchain. The
  refusal names the character it found and the route that works (put the steps in
  a script, name the script). The same check runs again inside the tool, because
  a chat file is JSON on disk and can be edited by hand, and a guard living at
  one end of a path is one refactor from being gone (docs/lessons.md §2). Quoted
  metacharacters stay legal: `grep "a|b" src` is a correct command line, and
  refusing it would be the check becoming a nuisance.
- **Partial output is kept on a timeout** — the deliberate inverse of the Python
  sandbox, which discards it. A script's value is its final answer; a build's
  first errors arrived in its first second, and throwing them away because the
  build was slow wastes the whole wait. Truncation keeps head **and** tail for
  the same reason (fork F12): a compiler puts its first errors at the top and its
  summary at the bottom, so a tail-only cut keeps the *count* of errors and drops
  the errors.
- **`workspace.max_rounds` supersedes stage 2's constant, and the user chose the
  shape.** Both options the design offered read badly — a number that cannot be
  raised is a wall with no door, and a `0` meaning "the built-in default" is a
  field lying about its own value. So `WORKSPACE_ROUND_CEILING = 200` became the
  setting's default of **500**, and `0` genuinely means no limit: a legitimate
  choice for a long refactor, with `Esc`, the per-command timeout and the
  one-at-a-time gate still underneath. Writing it also exposed a message defect
  of exactly the class docs/lessons.md §4 names — the exhaustion note always
  quoted `max_tool_rounds`, even when the *workspace* ceiling was what fired,
  sending the user to a setting that was not the problem. It now names which of
  the two ended the turn.
- **Two more messages fixed in passing, same class.** The system block still
  named only `code_list`/`code_read`/`code_grep`, a stage behind: stage 2 added
  the editors and never updated it. Rather than adding two more names to a
  sentence that will drift again, the block now lists the tools **this turn
  actually offers**, one gloss each, derived from the turn's own tool set — so a
  profile with the editors switched off cannot be told it can edit, and a slot
  with no line contributes nothing.
- **The console shape has one owner now.** `python_exec::format_output_parts`
  built the `stdout:`/`stderr:`/exit-code text and `present::parse_console` read
  it back, in two files. The command tools need the same shape plus a `command:`
  section, so the assembly moved next to the parser (`present::format_console`)
  and `python_exec` delegates to it — the two halves of one format cannot drift
  when they are ten lines apart. Truncation stayed with each caller, because that
  is the one part they genuinely disagree about.
- **The tests' own gate had to be dealt with honestly.** `COMMAND_GATE` is
  process-wide by design, so two `#[tokio::test]`s spawning commands in parallel
  make each other fail with the "busy" refusal, and which one loses depends on
  the scheduler. A `SERIAL` mutex makes them queue, and the gate's behaviour is
  asserted deliberately by its own test rather than observed as flake.
- **Reviewing the stage's own diff found five things, one of them a real
  defect.** A command we kill has **no exit code**, and the result was reporting
  a fabricated `-1` that the model would have passed on to the user as the
  command's own — the header already says it timed out, so the failure line is
  now suppressed instead. The other four are the shapes this project keeps
  recording: `/project <slot>-cmd` spelled by two identical helpers (now
  `CommandSlot::setter_command`), the `python()` test probe written twice minutes
  apart (hoisted to `shared::proc::test_python` — docs/lessons.md §2's own rule
  about the second test starting like the first), a note built before the
  mutation and patched afterwards, and the round-budget test still asserting
  `calls > 1` where it could assert the ceiling **came from the setting**
  (`max_rounds: 3`, and the count is a number only the setting can produce).
- **Adding two rows to the help overlay broke two render tests, and one of them
  was right to break.** A 44-character command label (`/project
  build-cmd|run-cmd|test-cmd [line]`) widened the aligned label column and
  re-wrapped every description on the tab — so the labels shrank to the width of
  their `/project attach` neighbour. The second failure was real: the commands
  tab has outgrown one screen, and an assertion reading it at scroll 0 was an
  "everything fits" assumption that any new command falsifies. Reading it at both
  scroll extremes was not enough either — five rows in the middle were invisible
  in *both* frames, an absence that reads as a missing command; the frame is now
  tall enough that the two overlap.
- **Live smoke — GO** (gemma-4-31B q4_0, the user's stack). The stage-3 loop ran
  as designed on the first attempt: `code_build` → the real `E0277` from `cargo`
  → `code_read` → `code_edit` → `code_build`, green. `cargo build --offline` on a
  dependency-free fixture crate rather than a bare `rustc` (the stage-0 and -2
  choice), because only a real build system puts a `cargo → rustc` tree behind
  the kill this stage exists for, and only a real compiler's diagnostics are what
  the model has to read. Ground truth on both sides: the fixture must fail to
  build before, and `cargo run` must print the right number after, so a "fix"
  that deletes the arithmetic cannot pass. A second smoke covers the finer gate —
  with no slot configured, the model asked for tests, found none, and called none
  of the three tools, because they do not exist that turn.
  Full-set regression on the same stack: **41 passed / 1 failed in 834 s**, and
  the one failure — a history read-back smoke — **passed on isolated re-run**.
  Read as docs/lessons.md §9 says to read it: the union of the runs is green and
  no failure repeated. The diff supports that reading rather than only the
  re-run doing so — round counting for *counting* tools is byte-for-byte what it
  was (`self.round >= self.max_rounds`, unchanged), the history gate is
  untouched, and the compaction block is built by the same call as before. Worth
  running at all because `effective_tool_ids` and `build_request` sit on every
  turn, not only on one with a project.
- **Tests**: 2388 unit (+22), 106 `#[ignore]` (+2). Demo dumps regenerated (three
  more catalog tools move the displayed count), and the screenshots with them.
  New dependency `libc`, unix-only and one call wide (`killpg`); the Windows half
  of the same job is the `windows-sys` Job Object already in the graph.

### Post-M9: the code workspace — stage 5, the semantic index, measured and rejected (done)

The track's last planned stage does not ship. Fork F4 made it conditional on a
live measurement against `code_grep`; the measurement came back no, and the
rejection is the deliverable. Full record —
[docs/history/code-workspace.md](../../docs/history/code-workspace.md) §7.9;
the probe was never merged, and its branch is gone — the code is frozen under
the tag `probe/code-search-stage5`.

- **The verdict.** Over 48 turns per arm on gemma-4-31b, with the shipped tools
  as the control and the same plus `code_search` as the treatment: correct in
  16/22 of the control's turns that looked at the project against 19/29 of the
  treatment's — and 16/48 against 19/48 of *all* turns. **The two denominators
  point in opposite directions**, and choosing between them is a judgement about
  what an unusable turn means. An effect that changes sign with a definition is
  smaller than the instrument measuring it. Calls: 111 against 127. The
  criterion was "measurably improves answers or reduces rounds"; it does
  neither.
- **The instrument took more work than the thing it measured, and needed six
  revisions — every one found by reading the raw turns, never by reading the
  summary table, which looked plausible each time.** In order: the tool was
  never called at all (the workspace block enumerates the turn's tools in words,
  is built from `code::ALL`, and the model believed it over its own schema
  list); one pass is not a rate (the control scored 5/5 then 3/5 on the same
  questions); two questions were padding (zero calls in both arms); "wrong"
  conflated a retrieval miss with an empty turn and with a turn that never
  looked; the grader had false positives, then — once tightened — false
  negatives; and the harness was starving both arms at the default
  `max_tokens`.
- **The first defect is the one worth carrying elsewhere.** The workspace block
  was written across stages 1–3 against the opposite fear — that it must never
  promise a tool the turn does not have (§9.7's lesson). This measured the
  converse and it is just as strong: **a tool the block does not name does not
  get used**, even though its schema is right there in the request. The block is
  not documentation, it is the model's working inventory.
- **The fifth is a limit, not a bug.** A keyword grader cannot resolve an
  open-ended prose answer. Loose markers graded a general-knowledge guess correct
  on a turn with no tool calls; markers tightened to source-only literals graded
  "machine-bound encryption … ADR 0008" wrong for missing `dpapi`. Every marker
  set trades one error class for the other, and the residual error is the size of
  the effect being chased. Resolving this needs a judge, not a better list.
- **The sixth was already written down in this repository.** The probe asked
  open-ended questions at the default `max_tokens` of 2048 with thinking on,
  while docs/journal/ci.md had measured that exact ceiling on that exact class of
  prompt (1024: 0/3, 2048: 2/3, 4096: 3/4). Raising it to 4096 moved the per-arm
  numbers and did **not** reduce the empty turns — half of every arm's turns are
  unusable either way, which is the real ceiling on what a probe of this shape
  can resolve.
- **What the no-go buys.** No `cache.db` schema and migration, no background
  indexing task with progress reporting, no incremental reindex on every edit, no
  settings toggle, no `/project reindex`, and no hard dependency on the embedding
  server for a feature that otherwise does not need one. Permanent cost, for an
  effect that could not be detected.
- **What it does not settle.** Not that a semantic code index is a bad idea —
  that one could not be shown to help *here*: a corpus commented in unusually
  discursive English prose, which is exactly what makes `code_grep` strong, read
  by a 31B local model whose turns are unusable about half the time. The one
  effect that survived every revision is not the one F4 asked about: with a
  search tool available the model answers **without looking at the project** far
  less often (8 turns against 15). Shipping on that would be shipping on an
  unmeasured basis, which is what the fork exists to prevent.
- **Tests**: none added to the application — nothing shipped. The probe carries
  four unit tests of its chunker on its own branch.

### Post-M9: the change journal followed the chat, not the project (done)

- **Found by pulling on a loose thread, not by a report.** A dead `Journal`
  binding in `journal_before_write` (built, never used, explicitly dropped —
  born that way in the code-workspace stage-2 commit) prompted the question
  "what was that meant to do". It was meant to do nothing — `record` does its
  own `load` and its own first-touch check. But the *journal operation that is
  missing* turned out to be one call site away, on attach. Branch
  `fix/workspace-journal-reattach`.
- **Design fork F13 was specified and half-built.** The plan says it plainly
  (docs/history/code-workspace.md §3.5: "attaching a different root starts a
  fresh manifest") and the code does it — inside `Journal::record`, so the
  reset fires on the assistant's **next write** in the new project. Nothing
  fired on attach, and neither reader (`workspace_diff::build`, `::revert`)
  ever compared the manifest's recorded root with the one it was handed:
  `workspace_paths` takes the root from the chat's *current* workspace, while
  the journal is keyed by *chat id*. So between `/project attach B` and B's
  first edit, `F4` listed A's journaled paths resolved against B.
- **Measured before fixing, because "confusing" and "destructive" are
  different bugs.** Most stale rows come back `Gone`, which is only confusing.
  A path both projects have does not: sibling repositories share `Cargo.toml`,
  `README.md`, `src/main.rs`. The reproduction (A edits `Cargo.toml`, attach B,
  press `r`) ended with `B/Cargo.toml` holding **A's** bytes and A's own file
  still unrepaired. That is the hazard the writer's own comment already named
  — "a stale entry would make the changes screen offer a revert into an
  unrelated directory" — with the comment sitting in the one place that could
  not prevent it.
- **Fixed at the attach *and* in both readers**, deliberately not just the
  one-line attach fix. The bug was not a missing line; it was an invariant that
  lived only in the writer, so any new caller could undo it. One predicate now
  answers "whose project is this" — `Journal::describes(root)` over a free
  `same_root`, shared with `record` so writer and readers cannot disagree.
  `build` answers with an empty set (truthful: nothing changed in *this*
  project), `revert` refuses with a reason (an action must not silently
  no-op, docs/lessons.md §4), and `handle_project_attach` clears the journal
  best-effort, mirroring detach.
- **`same_root` is fail-safe, not fail-open, and the asymmetry is reasoned.**
  Plain string equality answers every normal case — both spellings come from
  canonicalizing helpers that also strip the Windows `\\?\` prefix
  (`canonical_dir`, `workspace_root`), and the pre-existing end-to-end test
  `the_change_set_round_trips_through_the_orchestrator` is what proves they
  agree, since a mismatch there would have emptied a real change list. A
  differing spelling gets a second chance through `canonicalize`; anything
  else counts as a different project. Guessing "same" wrongly puts bytes in
  the wrong file, while guessing "different" wrongly hides a list whose files
  a revert could not have resolved anyway (`workspace_diff::resolve`
  canonicalizes the root and refuses when it is gone).
- **Re-attaching the same directory keeps the journal** — typing `/project
  attach .` twice must not throw away the record of what the assistant did.
  Its own test, and it passes with the fix reverted, which is what makes it a
  guard rather than a restatement.
- **Five tests, and the three that assert the fix were run against the
  unfixed code first**: `another_projects_journal_is_neither_shown_nor_
  reverted` (the reproduction, now asserting B's file is untouched),
  `re_attaching_a_different_project_drops_the_old_journal` (orchestrator
  level, through `AppCommand::ProjectAttach`),
  `a_journal_says_which_project_it_describes`,
  `one_directory_spelled_two_ways_is_still_the_same_project`, and
  `re_attaching_the_same_project_keeps_the_journal`. With the guard neutered
  the first three fail and the last two pass — a regression test that passes
  either way is decoration.
- **Verification**: **2423 unit tests green** (0 failed, 106 `#[ignore]` — the
  2418 baseline plus five), clippy `-D warnings`/fmt and every repository gate
  clean. **Live run — GO** (AGENTS.md §3): the change is on the code-workspace
  tool path, so the whole orchestrator e2e set ran against the LAN stack
  (Gemma 4 31B q4_0 on `192.168.1.20:8000`, bge-m3 on `:8001`) — **42 passed /
  0 failed** in 862 s, the seven `code_*` smokes among them, which is what
  exercises journaling through real tool calls rather than through a fixture.
- **Left open, deliberately**: `JournalEntry::first_touched_at` is written and
  serialized but read by nothing (only the `Serialize` derive keeps rustc
  quiet); the plan specifies it in the manifest row, and `entries()`'s
  "oldest touch first" comes from `Vec::push` order rather than from the
  field. Sort by it, surface it, or drop it — not decided here. Separately,
  docs/history/code-workspace.md has drifted from the code in five further
  places (`code_list`'s `glob`, `code_grep`'s `max_results`,
  `ToolGroup::Workspace`, `/project status`'s change count, detach keeping
  the journal) where **spec §9.12 matches the code** — plan drift to reconcile
  in a docs pass, not defects.

### Post-M9: the code workspace's loose ends (done)

- **The three things the F13 fix deliberately left open**, closed together
  because they are one feature's tail and none is big enough for a PR of its
  own. Branch `fix/workspace-loose-ends`.
- **`JournalEntry::first_touched_at` was written, serialized and read by
  nothing** — only the `Serialize` derive kept rustc quiet about it. Of the
  three options (sort by it, surface it, drop it) the choice is **sort**, and
  it is the same argument the previous entry's lesson makes: `entries()`'s doc
  comment promises "oldest touch first" while what kept that promise was
  `Vec::push` order in a *different* function. Push order gives the same answer
  today, which is exactly why it was not enough — a manifest is a JSON file on
  the user's disk. `entries()` now sorts by the field (stably, so two edits
  inside one second keep their written order), and the field is load-bearing
  instead of decorative.
- **The same field was missing `#[serde(default)]`, and that was a real
  failure mode**, not a convention nit — measured before deciding: a manifest
  row without the key fails the whole `Manifest`, `load` swallows the error by
  design ("a corrupt manifest must not make the workspace unusable"), and the
  user's entire change list disappears while its baselines stay on disk with
  nothing referencing them. The default is the Unix epoch, which sorts first on
  purpose: a row whose time was never recorded *is* the oldest thing known
  about that file, and saying so beats inventing "now". No released build ever
  wrote such a manifest, so no CHANGELOG entry — this is tolerance for a
  hand-edited file, not a bug anyone hit.
- **The dead `Journal` binding in `journal_before_write` is gone.** Established
  first that it was inert rather than assuming it: `Journal` is a one-field
  `PathBuf` wrapper, `new` does no I/O, and there is no `impl Drop` for it
  anywhere in the crate (all eight were listed). It was born dead in the
  stage-2 commit — the shape of a first draft where `journal.record(…)` was
  inline before moving into `spawn_blocking` — and the explicit `drop(journal)`
  is why clippy never mentioned it. Kept out of the F13 PR on AGENTS.md §2's
  rule and merged here instead.
- **Plan drift recorded rather than papered over** — a new
  docs/history/code-workspace.md §7.10, following the §7.5–§7.8 convention of
  writing deltas down instead of editing the plan's body, which would erase
  what was actually planned. Five places where the finished code differs from
  §3.1/§3.2 (`code_list`'s `glob`, `code_grep`'s `max_results`,
  `ToolGroup::Workspace`, `/project status`'s index state and change count,
  detach keeping the journal), each verified against the source, and in every
  one of them **spec §9.12 already matched the code** — so the spec needed no
  change and the plan is the stale document. One of the five, the index state,
  is not drift at all but §7.9's no-go.
- **Two tests, both run against the unfixed code first**:
  `entries_come_back_oldest_touch_first` (a manifest reordered by hand, plus an
  epoch-stamped row appended last) and
  `a_row_without_a_timestamp_does_not_blank_the_journal` — both FAILED without
  their fix and pass with it. Deleting the dead binding needs no test: the
  existing `code_edit`/`code_write` journaling tests already cover the function,
  and a deletion that changed behaviour would have broken them.
- **Verification**: **2425 unit tests green** (0 failed, 106 `#[ignore]` — the
  2423 baseline plus two), clippy `-D warnings`/fmt and every repository gate
  clean. **Live run — GO** (AGENTS.md §3): the deletion sits on the tool write
  path, so the whole orchestrator e2e set ran against the LAN stack (Gemma 4
  31B q4_0 on `192.168.1.20:8000`, bge-m3 on `:8001`) — **42 passed / 0
  failed** in 846 s, the seven `code_*` smokes among them. No CHANGELOG entry:
  the sort is invisible (push order already gave it), the serde tolerance
  guards a file no release ever wrote, and the deletion is inert.

### Post-M9: sub-agent chats, PR 2 — the sub-agent with the agent's tools (done)
- **What**: PR 2 of the sub-agent track
  ([docs/research/subagent-chats.md](../research/subagent-chats.md) §7,
  [ADR 0010](../decisions/0010-subagent-nested-turn.md)). `call_subagent` grew
  from one tool-less request into a **nested turn**: a child `TurnLoop` over the
  turn's `TurnShared` (PR 1's seam), with the turn's effective tools minus
  `call_subagent`, `history_read`/`history_search` and the self-model family
  (`subagent::withheld_from_subagent`), the parent's environment (a cloned
  `ToolContext` under the sub-agent's persona and sampling, `history: None`, a
  child cancellation token; a request from `build_request_in` over the parent's
  `RequestEnv`), and a **muted** event sink — only the token counter passes,
  re-based on the parent's total. The transcript — `User(message)` and the
  run's rounds exactly as any chat stores them, plus persona, title, `name`,
  outcome, tokens, an id for `chat://` — lands on the call's `ToolCallRecord`
  (`entities/subagent.rs::SubagentRun`, additive) and reaches `Chat` with the
  turn. The result text is the final reply plus a `chat://` trailer, and why
  when the run did not complete (cancel / timeout / engine failure / round
  budget). New optional `name` argument (the persona's display name → the
  initial title, else the first line of the message).
- **Key decisions** (the research's forks, all decided 2026-08-23): a
  loop-executed tool (the control-tool precedent) rather than a runner trait
  or a second `start_generation` — a `Tool` cannot reach the registry, the
  confirmation channel or the UI sender, and the main loop's behaviours
  (confirmation, signatures, control tools, effects, images) are exactly what
  a tool-using sub-agent needs; the transcript **on the record, inside the
  parent's file** (the user's clarification: inseparable, removed only by
  `Ctrl+E`/`Ctrl+R` of the spawning exchange — which the record's placement
  gives by construction, no cascade code); the child lands with the turn, no
  mid-turn channel (stage 1); effects by kind — identity to the run,
  `AddAttachment` to the parent; the self-model excluded whole; one time knob
  for the whole run.
- **Two things the implementation found that the plan did not say.** The
  async chain `run → tool_round → execute_call → resolve_call_result →
  run_subagent → run` is recursive and needs one `Box::pin` (at the child's
  `run()`); and `stream_round` had to stop taking `evt_tx` directly — every
  event the loop emits now goes through `RoundSink`, which is what makes
  muting one line rather than a flag threaded through nine sends. The
  `Tool` impl's `invoke` stays reachable by the background loops in principle;
  it validates the arguments and answers "loop only" instead of running a
  tool-less request that would now be a second, different behaviour.
- **Settings**: `tools.subagent_timeout_secs` (one request) → `subagent_run_timeout_secs`
  (600 s, the whole run); `subagent_max_tokens` 1024 → 4096 by default;
  `ToolConfig` lost its two sub-agent fields (the loop reads the limits from
  `config.tools` through `GenSpawn`). `SETTINGS_SCHEMA` 1→2 is the scaffold's
  **first real step** — see the storage journal.
- **Live run — GO.** `subagent_with_tools_e2e_live` (external Gemma 4 31B
  Q4_0, `llama-server` at the LAN host): the parent is told to delegate
  reading a sandboxed file with a planted nonsense token; the sub-agent must
  use `fs_read`. **5/5**: every run the parent delegated once, the sub-agent
  (which named itself «File Reader» every time) made exactly one `fs_read`
  call and answered, and the token reached the parent's reply; 120–188 tokens
  per run. Qwen 3.6 27B was not run then — the only GPU was serving the Gemma
  instance. **Run after the track closed (2026-08-23, Qwen3.6-27B Q4_K_M on
  the same `llama-server`, the code of #363): GO** — one delegation, one
  `fs_read`, the token in the parent's reply, 271 tokens, 25 s; the
  cross-chat smoke (`cross_chat_search_answers_from_another_chat_live`) GO
  too, 45 s. One behavioural difference from Gemma: Qwen passed **no `name`**,
  so the transcript's initial title fell back to the instruction's first line
  (F13) — which is exactly the case the landing auto-title (PR 6) exists
  for; the smoke runs with titling off, so the long title is what it shows.
- **Tests**: 2460 green (+13: the entity's additive round trip and
  `final_reply`; the argument parser, the initial title and the loop-only
  refusal; six orchestrator tests over a recording, scripted engine — the run
  on the record with the child's request inspected, no nesting, identity
  effects on the run, a 1-second run timeout landing a partial run,
  `Esc` landing `Cancelled`, an empty `message` refused without a run; the
  three settings-step shapes), 107 `#[ignore]` (+1, the live smoke). The
  settings screenshots were regenerated for the renamed field.

### Post-M9: `web_search` said "no results" while it was blocked, again (done)
- **The report**: search works "in 50–70 % of calls", and on the rest the model
  announces that anti-bot measures are cutting it off and goes to the primary
  sources it already knows. The ask was whether keyed providers would help.
  Measuring it first turned up two problems wearing one coat, and only the
  second is about capacity. Full survey, provider comparison and the decided
  forks: [web-search-keyed-providers.md](../research/web-search-keyed-providers.md).
- **The defect: the body-phrase captcha check expired.** `is_challenge_page` was
  added the last time this bit (P4, above) and matched five whole phrases in the
  body. Measured 2026-08-25 from the reporting machine: **Mojeek's block page now
  carries none of them** — `HTTP 200`, `<title>Captcha</title>`, body "Please
  prove you are human". So the page parsed to zero results, was not recognised as
  a challenge, `got_clean_page` was set, and `no_results_outcome` took the
  honest-emptiness branch. The app's own live smoke reproduced it exactly:
  `live_search_returns_results` **panicked with "no results"** rather than taking
  the throttled path it is written to skip on. Third instance of
  [lessons §4](../lessons.md)'s recurring class in this one function — a message
  that closes the wrong door — and the second time on this exact line.
- **The anchor moved to the `<title>` element.** A title names what a page *is*
  and survives a rewrite of its prose; `CHALLENGE_TITLES` is therefore allowed to
  be short and generic (`captcha`, `just a moment`, `attention required`, …)
  where the phrase list could not be, because two guards stand in front of it:
  the check still runs **only on an empty parse**, and a title **containing the
  query** is declared a results page whatever else it says — which is precisely
  the "somebody searched for captchas and found nothing" case the phrase list was
  contorted to avoid (`captcha bypass - Mojeek Search` reads as results; the same
  page under an unrelated query reads as a block, and that trade errs toward
  "retry later" rather than toward "the web knows nothing"). The body phrases stay
  as a second signal for generically-titled pages, so this is strictly additive
  in coverage.
- **The chain also stopped re-paying dead round trips.** A family that answered
  with a block is remembered (`mark_blocked`) and moved to the back of the order
  for `PROVIDER_COOLDOWN`; `provider_order` reorders, it never skips — skipping
  would let a stale cooldown report "everything is throttled" with no request
  having gone out, which is the same lie in the opposite direction.
  `Provider::family` is what the cooldown is keyed by, because **`lite.` and
  `html.duckduckgo.com` share one per-IP throttle** (measured: with lite already
  blocked, html answered `202` on its first request) — so the chain of four
  entries was always a chain of **three** independent providers, and every call
  restarted at the blocked one. Five minutes is a judgement call, not a
  measurement, and says so at the constant.
- **What was measured, and what could not be.** From a residential IP, six
  back-to-back requests per provider: DDG lite answers ~2 then `202`+`anomaly`,
  Mojeek ~2 then the `200` captcha, Ecosia `403` at once. **A block outlives
  fifteen minutes of complete silence** — `web.rs` called throttling
  "short-lived", and it is not. It is also **not fingerprinting**: with the IP in
  the penalty box, a real Chrome driving the same pages got the same block
  (`anomaly` present; `<title>Captcha`). That is why the browser-like headers
  added to the provider request (`Accept`/`Accept-Language` — `fetch_content`
  already sent them, `fetch` sent a bare `User-Agent`) are recorded as hygiene
  with no promises attached. The keyless alternatives were surveyed and are
  exhausted: Yep `403`, Marginalia a queue interstitial over a tiny index,
  Startpage and Brave-without-a-key captchas, public SearXNG instances `403` or
  JSON disabled. **One question this IP could not settle at the time**: with every
  provider serving a block page, a stale CSS selector and a blocked response are
  indistinguishable — both parse to zero, so all four selector sets were recorded
  as unverified rather than assumed good.
- **Re-measured once the IP partly recovered, and the gap is now mostly closed.**
  The user re-ran `live_search_returns_results` and it passed — which alone
  proves only that *someone* answered, so each provider was probed by name:
  **DuckDuckGo lite and html both served real result sets, 10 links and 10
  snippets each — their selectors are confirmed, and the earlier zeroes were the
  block, not rot.** Mojeek (`200` + `<title>Captcha`) and Ecosia (`403`,
  `<title>Ecosia Firewall`) were still blocking, so those two stay unverified for
  the same reason as before. The primary provider being sound is what the
  question was really about.
- **And it produced a stronger confirmation of this fix than the original run.**
  Mojeek was still serving `HTTP 200` with `<title>Captcha</title>` and **none**
  of the five old body markers, while DuckDuckGo beside it answered normally — so
  the title anchor was shown to *discriminate*, not merely to fire. The first
  live run could only show it firing when everything was blocked.
- **Recovery is per-operator, and the spread is hours.** DuckDuckGo came back
  while Mojeek and Ecosia did not. That is the argument for keying the cooldown
  by family and for reordering rather than skipping, made by measurement rather
  than by design intent: a chain that dropped a blocked family would have kept
  DuckDuckGo out long after it recovered.
- **Tests**: 2586 green (+7), 107 `#[ignore]`; clippy `-D warnings`, fmt,
  `cyrillic_scan`, `link_check`, `doc_index_check` clean. **Mutation-tested**:
  removing the title anchor fails both title tests, removing the
  title-contains-query guard fails the fruitless-search test, and giving the two
  DDG entries separate families fails both ordering tests — each exactly its own.
- **Live run — GO** (network only, no model needed). The criterion was that the
  conditions which produced "no results" must now produce the honest error, and
  they do: the same smoke on the same blocked IP now prints *"skip: every search
  provider is throttling this IP"* where before it panicked on the false
  negative. The positive arm (a search returning results) could not be re-run —
  the IP was still blocked from the measurements above.
- **The keyed providers are the next PR, not this one** (user's decision,
  2026-08-25): Tavily and Brave, tried before the free chain when a key is
  present, with the free chain kept as the last fallback and the no-key default.
  This PR is the defect and needs no key. (Brave did not survive that PR — see
  the next entry.)

### Post-M9: `web_search` keyed providers — Tavily (done)
- **Why, and why not more free ones.** The measurements in the previous entry
  closed the keyless option: from a residential IP the chain answers about twice
  before every provider blocks, the block outlives fifteen minutes of silence,
  and a real Chrome from the same IP is blocked too — a rate ceiling, not a
  fingerprint one. Every keyless alternative was surveyed and rejected (Yep 403,
  Marginalia a queue interstitial over a tiny index, Startpage and keyless Brave
  captchas, public SearXNG instances 403 or JSON disabled). The provider survey,
  the rejected vendors and the decided forks:
  [web-search-keyed-providers.md](../research/web-search-keyed-providers.md).
- **One provider: Tavily.** Its free tier is 1 000 searches a month with no card,
  its response is shaped for this use (title/url/snippet/score) and it returns
  cleaned page text on request. **Brave was implemented and then removed the
  same day** (2026-08-25): the user could not register for it at all — the
  service is not offered in every country. That is a stronger reason than one
  person's access, and it is why it came out rather than shipping disabled: a
  provider nobody here can obtain a key for is a provider the live gate can
  never cover, and an untestable second backend is a liability, not a fallback.
  The `Backend::Api` shape means re-adding it (or any other) is a variant and a
  parser, not a reshape — this is not a one-way door. **SearXNG was designed and
  not adopted** —
  §4.1 of the research stands, including the address-policy argument it settles
  (a user-typed LAN URL is the engine-address category, not the model-chosen
  one), but a self-hosted instance is a deployment this track will not ask for.
  Google CSE and Bing were rejected as dead: closed to new customers with a
  2027-01-01 end date, and retired 2025-08-11 respectively. The clouds' own
  server-side search tools were rejected too — a search costs a whole model round
  trip, the results come back without readable content (Anthropic's
  `encrypted_content` is only decryptable by Anthropic), and it would weld
  `web_search` to a cloud key.
- **The shape.** `PROVIDERS` was a table of *HTML-scraping* descriptions, so
  keyed providers could not be nullable columns on it: the loop now runs over
  `Backend::{Api, Scraped}` and each attempt returns `Attempt::{Results, Empty,
  Blocked}`. That third arm is the whole point of the previous entry, now made
  explicit in the type rather than reconstructed from an empty parse. The
  keyless path through it is unchanged.
- **The invariant, and the test that pins it**: with no key configured the
  backend order **is** the scraped chain, for every `web_provider` value. If that
  ever fails, a fresh install has quietly changed how it searches.
- **Keyed first (fork F3).** A dead round trip through a blocked scraper costs
  more seconds than a credit costs cents, and §1.1's fifteen-minute persistence
  means the scraper is likely to be blocked rather than merely slow. `auto` uses
  every keyed provider that has a key; `free_only` uses none, for someone holding
  a key for another purpose. It stays a *choice* rather than a toggle even with
  one provider, because the slot set is what a second one would extend and the
  stored `"auto"`/`"freeonly"` values keep round-tripping. The free chain is
  never removed.
- **Failure modes read apart from each other.** `429` is a rate limit and takes
  the same family cooldown as an anti-bot throttle. `401`/`403`/`402` mean the key
  is wrong, revoked or spent — that must not read as throttling, but must not fail
  the search either, or a stale key would take web search down with a working
  keyless chain sitting behind it. So it falls through *and* becomes `last_err`:
  the run continues, and if nothing answers, the message names the key instead of
  blaming the network. Same defect class as ever ([lessons §4](../lessons.md)) —
  the message has to close the right door.
- **A result that arrives with its page text is not fetched again** (Tavily's
  `raw_content`) — the latency the keyed backend was chosen to avoid, and one
  fewer automated request in front of the site's own anti-bot. **The result also
  names which backend answered**: the chain degrades silently by design, and
  without the name the model cannot tell a thin answer from a degraded one — the
  transcript that started this work has it reasoning aloud about the tool's
  health with no evidence to reason from.
- **Plumbing.** `SecretKey::Search(SearchSlot)` mirrors `SecretKey::External`
  exactly — a closed set, an unambiguous `search-<slot>` name, machine-bound
  (ADR 0008); its own variant rather than a `Provider` one because these are not
  inference providers and a `web_search` key must never resolve through the
  engine's key lookup. Keys resolve in `orchestrator::web_search_keys` (stored
  beats the named variable) and reach the tool as strings, so the secret store
  stays in one layer. A `SecretKey::Search` edit rebuilds the registry, for the
  same reason the Gemini key does for the video slot. In settings, the Web-search
  group gained the provider choice plus a key/env pair **only where the key can
  be spent** — `auto` shows both, a named provider only its own, `free_only`
  neither; an unused key row reading as a live one is how someone ends up
  believing a provider is configured when nothing will ever call it.
- **Clippy found a real defect, not a style nit.** `SearchSlot::ALL` came back
  unused — because the orchestrator's `secrets_present` list had not been
  extended, so a stored search key would have kept showing "not set" in settings
  over a key that was on disk and in use. Nothing was pinning it; there is a test
  now.
- **Tests**: 2599 green (+13), 109 `#[ignore]` (+2, both live); clippy
  `-D warnings`, fmt, the i18n gates, `cyrillic_scan`, `link_check`,
  `doc_index_check` clean, and the settings screenshot dumps regenerated.
  **Mutation-tested**: making `free_only` return keys, putting the keyed
  backends after the free chain, and letting the environment beat the stored key
  each fail exactly their own test.
- **One test was rewritten because the mutation run exposed it as worthless.**
  "A result that already has content is not re-fetched" originally asserted on
  the field *after* enrichment — and it passed with the skip removed, because an
  unfetchable URL leaves the field alone either way. The selection is now its own
  function (`needs_content`) and the assertion is on that; it fails under the
  mutation. A negative behaviour needs an assertion on the decision, not on the
  state afterwards — the same trap [lessons §2](../lessons.md) records for
  fixtures that measure nothing.
- **Live run — GO** (2026-08-25, the user's own Tavily key in `TAVILY_API_KEY`).
  The criterion (research §8) was ten searches in one run, all ten returning
  results and none falling through to the keyless chain — the load pattern that
  degrades the free chain to two. **Ten for ten in 10.5 seconds**, every one
  answered by Tavily, *on the same IP that every free provider was still
  blocking at the time*: the contrast is the measurement. The smoke deliberately
  has **no skip-on-throttle escape** — a keyed provider answering 429 inside ten
  searches would be a real finding about the free tier, not an infrastructure
  excuse.
- **A second live check, for a failure that would have looked like success.**
  `include_raw_content` is a vendor field name, and if it were wrong the tool
  would silently receive no page text and quietly fetch every page itself —
  slower, more requests in front of other sites' anti-bot, and indistinguishable
  from working. Only a live call can settle a field name, so there is a smoke
  that does (`live_tavily_returns_page_text_so_the_tool_need_not_fetch_it`):
  **GO** — results carry text, and `needs_content` selects fewer pages than there
  are results, which is the saving stated as an assertion rather than a hope.

### Post-M9: the two-agent dialogue — research and the stage-0 live probe (done)

- **What/why**: the feature the sub-agent track left open (research §3.14,
  roadmap) — `run_dialogue`: two personas with caller-written system messages
  talking to each other via the role swap, one call / one transcript on the
  record (`RunKind::Dialogue`), and a model-driven director deciding when the
  dialogue is over. Design doc with every fork:
  [docs/research/two-agent-dialogue.md](../research/two-agent-dialogue.md).
  Forks F1–F10 confirmed at the recommended options; **F6 amended by the
  user**: the director carries the parent chat's persona and a conversation
  brief built by the `/compact` summarizer's mechanism — the neutral built-in
  director was rejected because the stop/steer judgment should know *why* the
  user wanted the dialogue.
- **The probe** (`spike/dialogue-probe`, `src/shared/api/dialogue_probe.rs`):
  the §3.2 derivation (swap + user prologue + same-role merge) and §3.3
  checkpoint shape inlined over the app's own clients, wrapped in
  `RetryBackend` exactly as `live_backend()` wraps the e2e set — the first
  run's "failure" was a stale pooled connection (lessons §9's back-to-back
  flake), an instrument fault, not a finding. Three fixtures (a finite café
  scene; a haggle engineered near-impasse for steering; a poet verbose by
  construction to force edits), a raw-request arm reading `timings.cache_n`,
  and one cloud run each on the strict-alternation wires.
- **Results — GO everywhere** (details §5.1–§5.2 of the doc). Gemma 4 31B:
  11/12 director stops at real endings, 53/53 verdicts parsed, 0 role bleed,
  a finite dialogue in 42–59 s. Qwen 3.6 27B: 11/12 stops (one an *honest
  impasse* — the walk-away branch the direction allows), 42/43 verdicts,
  0 bleed, thinking-model costs (a line 22–27 s avg). haiku-4-5 and
  gemini-2.5-flash: 1/1 each, the swap survives both merging wires. Across
  all four backends: **104/105 checkpoint verdicts parsed**. The unprompted
  find: the intended escalation ladder emerged by itself — notes while
  steering preferences (15 on Gemma, obeyed), retry against a style, and
  rewrite in the character's voice when the persona won anyway.
- **Cache slots — the §3.9 fear did not materialize**: on the default
  4-slot server all three contexts keep their prefixes from the second visit
  (A `cache_n=146/161`, B 145, D 106; same shape on Qwen), so alternation
  costs the appended tail, not a full re-prefill.
- **Two executor rules found live, folded into the design**: (1) the
  all-thinking empty turn — an instruction conflict (a director note against
  a persona's format rule) spends the whole 1536-token cap in
  `reasoning_content`; on Qwen even unconflicted openers can spiral (~29% of
  generations under steering pressure). The muted re-ask
  (`reasoning_budget: 0`) recovered **28/28** across both models; the 4096
  ceiling alternative is recorded, not taken. (2) A muted director can still
  deliberate in plain text past the 512-token verdict cap — the
  no-call-means-continue fallback absorbed the one occurrence.
- **Tests**: 2653 unit tests green (unchanged), `#[ignore]` 120 → 125 (the
  five probe arms). Live: the full probe on both gate models on the LAN
  stack, plus the two cloud spot-checks.

### Post-M9: `run_dialogue` — the directed dialogue, stage 1 (done)

- **What**: the product code of the two-agent dialogue (spec §9.13,
  [ADR 0011](../decisions/0011-dialogue-directed-run.md), design
  [two-agent-dialogue.md](../research/two-agent-dialogue.md)) — the
  loop-executed `run_dialogue` beside `call_subagent`: two persona contexts
  and a persistent director context taking strictly sequential turns on the
  turn's one backend, the transcript landing on the call's record as a
  `SubagentRun` with `kind: Dialogue` and `participants`.
- **Key decisions, as confirmed in the research doc's forks**: the
  role-encoded transcript (a = `Assistant`, b = `User`, director
  interventions `System` → note rows) bought the entire viewing pipeline
  unchanged — the one projection change (`FeedMessage::from_message` maps
  `System` to `Note`) moved together with `entities::chat::
  visible_message_count`, and the existing every-prefix pinning test is what
  held them to each other. The executor is a scripted loop over direct
  `stream_round` calls — not a nested `TurnLoop` — with the derivation and
  the verdict vocabulary as pure functions in `features/tools/dialogue.rs`;
  the probe's two rules are in the loop (the muted re-ask on an empty line,
  no-call-means-continue on a checkpoint). The director carries the parent
  persona and a conversation brief — the compaction summary threaded through
  `TurnShared.compaction_summary` plus the request's own tail.
- **Not predicted by the plan**: the settings demo dumps rot-gate fired on
  the new "Dialogue: run time limit" row (regenerated, the committed frames
  and screenshots updated); the transcript's live growth had to be **per
  line** (`RoundSink.mute_steps`) because the streamed partial carries no
  speaker side and half the lines land on the `User` side — token-level
  streaming into the transcript is the track's stage 2; and the shared
  engine-script fixtures moved to `pub(super)` in the sub-agent test module
  so the dialogue suite would not re-copy them (the duplication-gate seam
  budgeted at design time, lessons §1).
- **Tests**: 2672 unit green (+19: the derivation/verdict suite in
  `dialogue.rs`, six orchestrator tests over the scripted engine — landing,
  cap, the steering ladder, the muted recovery, the timeout, the opened
  transcript's names and composed bubble), 126 `#[ignore]` (+1:
  `dialogue_e2e_live`, the probe's café fixture graduated). Live run —
  **GO, Qwen 3.6 27B Q4_K_M** on the LAN stack: one delegation, a 4-line
  strictly-alternating scene, the director stopped it at the resolution
  (`Completed`), 4597 tokens in 167 s, and the parent's reply cited the
  transcript's `chat://` address unprompted. One familiar behaviour
  resurfaced: the model passed **no persona names** (the same optional-field
  habit the sub-agent's F13 recorded on this family), so the localized
  fallback labels — in the run's agent language, ru — carried the headers
  and the title, which is exactly what the fallbacks exist for. The Gemma
  arm of the same scene ran shape-identical in the stage-0 probe; the pair
  stands.

### Post-M9: `run_dialogue` — the live transcript, stage 2, track complete (done)

- **What**: the stage the research doc's §3.7 named — the open dialogue
  transcript is live. A participant's line streams into it token by token
  **on its speaker's side**: `TurnProgress::ChildLineStarted { role }` before
  each line (the muted re-ask included), the mirror's `child_line_role` +
  `LiveTurn.role` for a transcript opened mid-line, and the screen's
  `stream_role` retargeting the streaming bubble
  (`AppEvent::TranscriptLine`). A director's retry/rewrite **replaces the
  open view in place** — `ChildTranscript` → `AppEvent::TranscriptReset`,
  because appending cannot express an edit — and the parent's status bar
  carries a scene chip (`RunProgressKind::DialogueLine`/`DialogueDirector`,
  the lessons-§4 rule: a turn parked in a long dialogue must not read as a
  stuck "generating"). Director checkpoints stay muted: deliberation is not
  a line.
- **Key decisions**: the side travels **per line**, not per token —
  `ChildLineStarted` resets the round partial and sets the side once, so the
  existing `ChildStep`/`child_partial` machinery needed no per-event field;
  the streaming bubble is retargeted only while **empty** (a bubble
  mid-content keeps its side; the next chunk opens a new one); and the chip
  gained a `kind` on the shared `SubagentProgress` payload rather than a
  second event — one chip, three wordings, worded by the screen (axis B).
- **Not predicted**: the first smoke run of the stage failed with the
  parent's turn spending itself entirely in `reasoning_content` — zero text,
  zero calls — which is the documented Qwen empty-turn mode (lessons §9),
  not a regression: the stage's diff never touches the parent request path.
  Re-run per the union-of-runs rule; recorded rather than hidden.
- **Tests**: 2676 unit green (+4: the speaker-side streaming, the in-place
  reset, the chip wordings, and an orchestrator test that opens a running
  dialogue mid-line and asserts the activation carries the line's side and
  streamed partial), 126 `#[ignore]` (unchanged). Live: `dialogue_e2e_live`
  **GO, Qwen 3.6 27B Q4_K_M** — a 10-line scene to the cap (`RoundLimit`,
  the polite loop the cap exists for), 14 370 tokens in 840 s, and the
  steering ladder fired **in the wild** this run: a `dialogue_retry` with a
  note to one participant and a `dialogue_rewrite` of a line that had
  drifted into the other character's voice — both visible in the landed
  transcript as the intervention rows stage 1 built for them (the rewrite's
  own wording is the model's judgment, not the mechanism's). This run the
  model also passed both persona names, so the title and headers carried
  them.

### Post-M9: `get_llm_name`/`get_llm_history` — the language model, named and dated (done)
- **The ask** (docs/research/language-model-history.md, forks confirmed
  2026-08-29): the assistant can learn the name of the **LLM** running it, and
  each profile keeps a dated history of model changes the assistant can read —
  with tool names that cannot be confused with the self-model. The survey
  reshaped the task the usual way (lessons §3): the name is already resolved
  once per turn (`effective_model_name`, the external-model-name track) and
  frozen into every reply's `MessageMetadata`; `handle_done` is the single
  point where a completed exchange lands; what was missing was exposure to the
  model and the per-profile aggregate.
- **Names, by the user's choice (F1)**: `get_llm_name`/`get_llm_history`, in a
  `features/tools/llm.rs` that mirrors `self_model.rs` — "model" alone was
  already claimed three ways (self_model, user_model, `*_model_name`), so the
  pair's prefix is `llm_` and neither family's names contain a bare "model"
  the other could be mistaken for. Both in `Introspection`, both **on by
  default** (F7) — read-only, no abuse surface, unlike the off-by-default
  self-model precedent.
- **Key decisions**: the name tool answers from **new turn-snapshot fields**
  (`ToolContext.model_name`/`engine_mode` — the single `effective_model_name`
  read moved above the context build, so header, stored metadata and tool
  answer cannot disagree), never by asking `ctx.engine` mid-turn; the history
  lives in a **`data.db` table** (F3 — the user's call: not precious enough
  for `profiles.json`; additive `CREATE TABLE IF NOT EXISTS`, explicit
  `rowid INTEGER PRIMARY KEY` so VACUUM keeps insertion order, no `DB_SCHEMA`
  bump) as `{changed_at, model, mode}` (F4 — mode included, stored as
  `ServerMode`'s serde key with `key()`/`from_key()` pinned to serde by test);
  the recorder in `handle_done` reads the turn's newest metadata **before**
  the messages move into the chat (the `is_first_reply` position — a
  `/continue` tail is folded away by `land_continuation` right after) and
  `Db::llm_history_note` appends under one mutex acquisition only when the
  **pair (name, mode)** differs from the newest record — dedup by name alone
  would let the stored mode go stale. A record from any landed reply,
  cancelled/errored included (F5a); baseline record on first exchange (F6);
  a turn whose engine named no model records nothing, and the tool's unknown
  text closes the door (lessons §4: names the mode, says no other route
  exists this turn, points at the engine settings).
- **Not predicted by the plan**: the first live run failed on the *fixture*,
  not the feature (lessons §9) — the live harness injects the backend through
  `MockSupervisor` and leaves `config.engine.mode` at the default `Managed`,
  so a server reached by URL recorded `(managed)`; the smoke now sets the
  mode to what the setup actually is. The settings demo dumps rot-gate fired
  on the two new toggle rows (`settings-model`/`settings-tools` frames —
  regenerated, PNGs re-rendered).
- **Tests**: suite at **2696 unit / 127 `#[ignore]`** (+16 / +1): the
  `ServerMode` key↔serde pin, the storage round trip/isolation/dedup, the
  tools' catalog+defaults membership, ru≠en descriptions, snapshot/degraded/
  empty/ordering renders, and seven orchestrator recorder tests (baseline,
  dedup, mode-change record, unknown-name silence, cancelled-partial counts,
  newest-metadata extraction, profile isolation, vanished-chat best-effort).
- **Smoke — GO, Gemma 4 31B Q4_0 (llama.cpp, external)**:
  `llm_name_and_history_e2e_live` — both tools called on the first ask (the
  "tool was actually called" assertion guards against a refusal reading as a
  pass), `get_llm_name` answered with the discovered name and mode, and the
  second turn's `get_llm_history` read back the baseline record the first
  exchange's recorder had just written. Full `orchestrator::tests::live` set
  re-run for the turn-path change (the single-read move sits on every turn):
  **48/48 green in one sweep**, 22 min on the same stack.

### Post-M9: the Python package pinned exactly — a selector is a range (done)
- **Trigger**: the live e2e gate's CI dispatch
  ([run 33276655992](https://github.com/vshylov/mindfork-rs/actions/runs/33276655992))
  came back 124 passed / 1 failed, and the one red was
  `runs_real_python_in_sandbox` — a smoke that never speaks to the engine, so it
  had nothing to do with the model under test. It looked like a runner quirk.
  It was not.
- **What it actually was**: `mindfork sandbox setup` downloaded
  `python/python` — **no version** — while the runtime beside it
  (`WASMER_VERSION`) had been pinned exactly all along. The registry published
  3.13.15/16/17 on 18–21 August 2026, whose payload is **155,874,883 bytes**
  against 3.13.5's **44,680,028**, and `wasmer` 7.2.0 cannot compile the new
  build: `Validate("Failed to create V8 module: null module reference returned
  from V8")`. So this was never a test defect — **every fresh
  `sandbox setup` since 18 August produced a sandbox that could not run
  Python**, and the gate's red was the only thing saying so.
- **Two hypotheses killed by measurement before the right one was reached.**
  *Not the CI runner*: it reproduced on Windows with a byte-identical error.
  *Not the compilation cache*: hiding the working sandbox's 180 MB `cache` left
  it passing anyway (2.33 s instead of 0.52 s — it recompiled fine). The
  differentiator was the payload itself, found by comparing the two
  `python.webc` files: 44.7 MB against 155.9 MB, different sha256, **identical
  `wasmer` binaries**.
- **The fix is one character, and it is the interesting part.** A wasmer package
  selector is a semver **range**, not a pin. Measured against the live registry:

  | Selector | Resolves to |
  |---|---|
  | `python/python` | 3.13.17 |
  | `python/python@3.13.5` | **3.13.17** |
  | `python/python@=3.13.5` | 3.13.5 |

  A "pinned" `@3.13.5` would have fixed nothing while looking fixed. `@=3.13.5`
  downloads 44,680,028 bytes, sha256 `c03ebe09…bdcab` — **byte for byte** the
  payload every working sandbox in this project already held.
- **Verified where it actually breaks.** An existing sandbox passes across a bad
  publish, so only a *freshly provisioned* one can tell you anything: the smoke
  was run against an empty `MINDFORK_SANDBOX_DIR` before the change (red) and
  after (green, 46 s including the ~250 MB provision). The setup's own warm-up
  went from `Warm-up completed partially (not critical)` to `Cache warmed up.` —
  the earliest signal, and it had been swallowed as non-critical.
- **Guarded**: `the_python_package_is_pinned_exactly` fails if the `=` is ever
  tidied away, because without it the constant silently becomes a range again.
  2698 unit tests green, 128 `#[ignore]`.

### Post-M9: the language-model history, seeded from the chats that predate it (done)
- **The trigger**, from the user, the day the history tools landed: the tools
  work and the history is **empty** — the recorder starts recording the day it
  ships, so every profile that existed before it answers "nothing recorded yet"
  about a past that is written down in full. The parked bullet at the end of
  docs/research/language-model-history.md §8 ("a one-time backfill is possible
  later") was exactly this; it is now that document's §9.
- **The whole design is one sentence**: *the seed is what the recorder would
  have written, had it existed when those replies were generated.* Every
  question the backfill raises answers itself from it, which is why there were
  no forks to confirm: records ordered by the replies' own timestamps **across
  the profile's chats** (the recorder fired per exchange, in time order — two
  chats are not each other's future), `changed_at` taken from the reply and not
  from the seeding moment (a history dated "now" is a list of names), and
  consecutive runs of the same (name, mode) collapsed exactly as
  `llm_history_note`'s dedup collapses them — A→B→A stays three records. Same
  for scope: only chats the app can see (a soft-deleted chat is gone from every
  other read path — this is not the place for an exception), and only
  `Chat::messages`, so a sub-agent transcript — which runs on the parent turn's
  engine and lives on a tool-call record — is skipped by construction.
- **One-time without a marker.** The condition is the data: a history with **no
  records at all** is seeded, and the emptiness check sits *inside* the
  transaction that writes (`Db::llm_history_seed`), so the first record ever
  written — seeded or recorded — closes the door, and a failed seed leaves
  nothing rather than a half-history that looks non-empty and can never be
  completed. Deliberately **no** "already seeded" flag: a profile whose replies
  name no model (the pre-`MessageMetadata` corpus, or an engine that never said
  a name) writes nothing and stays seedable, so a later launch that does find
  something still fills it. That re-scan walks chats `bootstrap` has just loaded
  into memory — cheaper than the row that would record having done it.
- **Where it runs**: `Orchestrator::bootstrap`, after profiles and chats are
  loaded and before anything can record a record of its own; best-effort per
  profile like the recorder itself (a failed read or write is logged and
  skipped — no part of startup hangs on bookkeeping). Noticed while writing it:
  this is also the one reconstructible part of the `data.db`-lost-next-to-chats
  scenario (`Storage::chats_without_db`) — the history refills itself there.
- **Structure**: the derivation and the startup hook are a new
  `app/orchestrator/llm_history.rs`; the forward recorder stays in
  `generation.rs` (a move would have mixed a refactor into a behaviour change).
- **Tests**: suite at **2711 unit / 128 `#[ignore]`** (+10): the storage seed
  (fills an empty history in order and dates it from the records, refuses a
  history that has any record, seeds nothing from nothing and stays seedable),
  the pure derivation (the interleaved two-chat sequence with the dedup and the
  A→B→A tail, replies naming no model and messages that are not replies,
  per-profile isolation, a sub-agent transcript adding nothing), and bootstrap
  end to end (seeds from stored chat files, skips a hidden chat, is idempotent
  across two launches, and — the join that matters — the recorder then *continues*
  the seeded history: the model the seed ends on writes no record, a new one
  appends).
- **Run on the real binary** (an engine smoke is not what this needed — no
  engine, provider or tool path changed; `features/tools/llm.rs` is untouched
  and reads the same table, and `llm_name_and_history_e2e_live` still covers
  the tool end). Three headless launches of `mindfork.exe` on a portable data
  root: the first created the data directory, then two dated replies for one
  model and one for another were written into the chat file by hand
  (`llm_history` empty), the second launch left
  `2026-01-01 … gemma-4-31b (managed)` + `2026-02-01 … qwen-3.6-27b (external)`
  in `data.db` — the middle duplicate collapsed, both dates the replies' own —
  and the third added nothing and logged nothing (one `seeded the
  language-model history … records=2` line in the whole log).

### Post-M9: the web tools become opt-in, and the one download outside the lock list (done)
- **Trigger**: writing `PRIVACY.md` for the code-signing track
  ([docs/research/code-signing.md](../research/code-signing.md) §3.2) meant
  inventorying every `reqwest` client construction in the binary instead of
  trusting the summary in SECURITY.md. Nine production sites; the summary was
  wrong about two of them.
- **What was wrong (1): `web_enabled` defaulted to `true`.** Every other
  outbound address in the app is one the user typed or picked — engine,
  embedder, TTS, MCP. The `web_search` chain is not: `lite.duckduckgo.com`,
  `html.duckduckgo.com`, `www.mojeek.com`, `www.ecosia.org` are picked by *us*,
  and the query is derived from the conversation. So the app's own promise
  ("only the endpoints you configure") had exactly one exception and it shipped
  on, while SECURITY.md said "when you explicitly enable the web tools".
- **(2): `web_tavily_key_env` defaulted to `TAVILY_API_KEY`**, and keyed
  backends are tried *first*. A key exported for some unrelated tool therefore
  routed the model's searches to `api.tavily.com` and spent that key's credits
  with no decision made anywhere in this app. The asymmetry was accidental —
  cloud `api_key_env` has always defaulted to `None`.
- **(3): `python.webc` was never hash-checked.** It is fetched by the `wasmer`
  binary rather than by our client, so no lock-list row can cover it (there is
  no URL to pin), and the only post-condition was `webc.is_file()`. The
  known-good digest had been sitting in the doc comment above `PYTHON_PACKAGE`
  since the August pinning incident, quoted and never compared.
- **The fix, in one PR because they are one claim**: `web_enabled: false`,
  `web_tavily_key_env: None`, and `PYTHON_PACKAGE_SHA256` checked by a new
  `verify_file_sha256` that streams the finished file (45 MB — no reason to hold
  it). A file that is *present* but mismatching is replaced rather than refused,
  since this command is provisioning and a stale asset is what it exists to fix;
  a *freshly downloaded* mismatch is fatal, because at that point the registry
  is serving something other than what we pinned.
- **Why the default rather than the sentence.** SignPath Foundation's conditions
  require software that transfers user data to systems the user did not specify
  to carry a privacy policy shown *during installation*, with an off switch
  there. Honest defaults satisfy that by design; editing SECURITY.md to promise
  less would have satisfied nothing (F8a, decided by the user 2026-09-01).
- **Not a migration.** The container's `#[serde(default)]` only fills a *missing*
  field, and settings are written in full — so an existing `settings.json` keeps
  whatever it says and only new installations see the change. The migration test
  that pins `web_enabled: true` through the v1→v2 step is exactly this property
  and was left alone.
- **Measured**: the demo-shot gate caught the change immediately —
  `settings-tools-{dark,light}-en` drift by precisely the toggle, the section
  counter (`2` → `1`) and the Tavily row (`TAVILY_API_KEY` → `—`); dumps
  regenerated and the four assets re-rendered.
- **Live — GO.** The pinned digest was verified twice: against the
  44,680,028-byte `python.webc` this machine has been running since August
  (identical), and by a **fresh** registry download into an empty directory —
  the new `#[ignore]` smoke `live_the_registry_still_serves_the_pinned_python_build`,
  which exists because a pin that has drifted turns every `sandbox setup` into a
  refusal, a worse failure than the one it guards. 2743 unit tests green,
  129 `#[ignore]`.


### Post-M9: parallel sub-agents — stage 2, the round's parallel group (track complete)
- **What**: the second half of
  [docs/research/parallel-subagents.md](../research/parallel-subagents.md)
  (forks F1–F10 at their recommended options; ADR 0010 amended). The model's
  several `call_subagent` calls in one reply run **at once**. `tool_round`
  hands its calls to `execute_round`, three phases (`resolve_round`,
  `run_group`, the records — split out after Sonar measured the round at a
  cognitive complexity of 18): the ordinary calls resolve in the model's order
  (`resolve_call`), the round's sub-agent calls (`is_group_call`: offered,
  depth 0, not a rewrite) become a `ChildSpec` each (`child_spec`) and run
  through `buffer_unordered(tools.subagent_parallel)` over `run_child` — a
  free function over `&TurnShared` owning nothing of the parent — with each
  card closing as its run lands, and `record_call` writes the tool messages
  and records in the model's order afterwards. `TurnShared` is borrowed
  immutably by every loop: the confirmation reply receiver and the
  "approved for this turn" set moved behind one `tokio::sync::Mutex`
  (`ConfirmState`) held for the whole ask-and-wait, so two runs reaching a
  dangerous call ask one popup at a time; the token totals moved to
  `TurnCounters` atomics every loop adds to (`stream_round` corrects the
  delta count to the server's `usage` at the round's end), and `RoundSink`
  reports the turn's total to the bar and the loop's own count as
  `ChildTokens`. Every `TurnProgress::Child*` step names its run; the
  orchestrator's mirror is `children: Vec<InflightChild>` (run, stream,
  partial, line role) keyed by id, `forward_child(run, …)` forwards a step
  only to that run's open transcript, `switch_within_turn` covers the parent
  and every running child, the list marks every running row, and a title
  given to any running transcript is carried onto its landed run. The chip
  (`AppEvent::SubagentProgress { run, .. }`) is a set on the screen: one
  line, or *"N sub-agents · latest"*. `CallSubagent { parallel }` — the
  registry is rebuilt on every settings edit — appends the measured
  sentence to its description above 1, with the number. The settings row
  `TSubParallel` ("Subagent: parallel runs") joins the Agentic loop group.
  `run_dialogue` stays outside the group (ADR 0011).
- **Key decisions.** Futures in the generation task rather than spawned
  tasks: the children borrow `&TurnShared` and need no `'static`, the
  turn's cancellation token reaches them unchanged, and `buffer_unordered`
  is both the width and the completion order. The ordinary calls run before
  the group, not among it: a sub-agent clones its context when it starts
  and the round's attachment effects are mirrored once at the round's end,
  so nothing a sibling tool did in the same round was ever visible to a
  child. `is_group_call` keeps a nested loop's `call_subagent` on the
  ordinary path, where the depth check still refuses it — two locks on the
  same door, as before. A session permit is per stream, so with fewer
  sessions than runs the children interleave round by round (fork F3);
  the RAM prompt cache made that free on both gate models (research §3.5).
- **Live run — GO on Qwen 3.6 27B** (`Qwen3.6-27B-Q4_K_M`, llama.cpp
  b10791, `-np 4 --kv-unified -c 16384`, `subagent_parallel = 2`, two
  sessions): `parallel_subagents_e2e_live` — the parent delegated both
  files in one reply, the two runs started **1 ms apart** and overlapped
  (the second finished before the first), each used `fs_read`, both
  planted codes in the parent's reply. `subagent_with_tools_e2e_live` and
  `dialogue_e2e_live` — the two loop-executed tools the refactor touched —
  GO on the same stack. **The full e2e set on stage 2's code, Qwen 3.6:
  50 passed, 0 failed**, 25 min (the two image smokes and TTS skipping in
  writing) — the group of one changes the loop's shape at the default too,
  which is why the whole set ran again rather than the three smokes alone.
  **And on Gemma 4 31B** (`gemma-4-31B_q4_0-it` + mmproj, the same unified
  line, the image smokes running for real): **50 passed, 0 failed**, 69
  min — both gate models green on the final code.
- **Tests**: 2769 green (+10: a persona-keyed, stream-counting engine in
  `tests/parallel.rs` — the scripted recorder plays by call order, which two
  concurrent children make nondeterministic — pins two siblings streaming
  at once and landing in the model's order with both cards open before
  either closes and the tool results in call order on the next request;
  `subagent_parallel = 1` running them one after the other; two alive on
  one session with one stream open at a time; one sibling's timeout landing
  `TimedOut` while the other completes; the mirror forwarding two running
  transcripts apart and every parent↔child switch staying inside the turn;
  the chip counting runs and naming the latest; the description carrying
  the number only above 1; the settings row's three), 132 `#[ignore]` (+1).

### Post-M9: concurrent ordinary tools — the round's read-only calls run at once (done)
- **What**: the item the parallel sub-agent track left as F1c, its own track
  ([docs/research/concurrent-tools.md](../research/concurrent-tools.md),
  forks F1–F9 at the user's decisions — F3 *4 on the four clouds, 1 on
  managed and external*; [ADR 0012](../decisions/0012-concurrent-tool-calls.md)).
  The model-behaviour probe ran before any design: with the app's own
  `fs_read`/`fetch_url` descriptions and no prompting, Gemma 4 31B on the
  LAN stack, gpt-5.6, gemini-3.1-pro-preview, grok-4.6 and claude-sonnet-5
  answered two independent reads with two calls and three pages with three
  — **26/26**, never one call, never one too many. So nothing is told to the
  model; the harness runs what may run together, together. `Tool::concurrent()`
  on the trait (default `false`; the catalog bit `ToolInfo.concurrent`,
  `ToolRegistry::is_concurrent`) is the author's claim that a call has no
  effect a sibling could observe, changes nothing outside the application,
  holds no exclusive resource, needs no cleanup if dropped and is never
  `danger()`; marked: `fs_read`/`fs_list`, `code_read`/`code_grep`/`code_list`,
  `attachment_read`/`attachment_search`, `chat_search`/`chat_read`,
  `history_read`/`history_search`, `get_self_model`/`get_sampling`/
  `get_llm_name`/`get_llm_history`, `fetch_url`. The loop's unit is the
  **segment**: `resolve_round` walks the round by maximal runs of
  consecutive marked calls (`is_concurrent_call`, `segment_end`); a segment
  of one takes `resolve_call` unchanged, a longer one `run_segment` — every
  card opened first, `buffer_unordered(concurrent_calls)` over
  `invoke_member` (the sequential path's `select!` and outcome mapping),
  each card closed as its result lands, results and effects handed back in
  the model's order; `CallDone` (renamed from `ChildDone`) is the shape a
  member and a group child both return, and the sub-agent group still runs
  after the ordinary phase. `concurrent_calls: u32` on `ManagedSettings`,
  `ExternalSettings` and `CloudSettings` (`DEFAULT_CONCURRENT_CALLS_LOCAL = 1`,
  `DEFAULT_CONCURRENT_CALLS_CLOUD = 4`, `EngineSettings::active_concurrent_calls`
  with a floor of 1, `#[serde(default)]`, no schema step), read into
  `TurnShared` at the turn's start; the settings row "Parallel tool calls"
  (`FieldId::XConcurrent`) beside "Sessions (parallel streams)" in the
  Parallel sessions group, routed to the active mode's section like
  `XSessions`, its hint naming the marked tools from the catalog.
  `ToolContext.sessions: Option<Arc<Semaphore>>` shares the turn's session
  semaphore with the tools (`None` for background tasks), and `fetch_url`'s
  `summarize_text` takes a permit around its summary stream — the one engine
  request a tool makes on its own now counts against `sessions` like every
  stream of the turn. `OrchestratorDeps.extra_tools` registers instrumented
  tools on top of the standard set, re-registered on every rebuild (empty in
  production).
- **Key decisions.** The segment rather than "every marked call as one
  group": the sub-agent group may run after everything because a child
  observes none of the round's effects, but an ordinary read can observe a
  write of the same round — `code_read(f)`, `code_write(f)`, `code_read(f)`
  returns what the model asked for only in the model's order — so the rule
  never moves a read across a write and the result equals a sequential
  round's by construction, not in practice. The mark on the trait beside
  `danger()`, default off: a wrong `false` costs seconds, a wrong `true`
  could interleave a read with the write it was meant to follow; a registry
  test pins the marked set to the documented list and that none of it is
  dangerous, so no confirmation popup can be part of a segment. The width a
  per-section field like `sessions`, and 1 on a local engine: at 1
  `segment_end` never forms a segment, so the default local round is the
  old path bit for bit, while a cloud gets the overlap out of the box. The
  effects applied in the model's order after the segment, not as they
  complete, so a sequential and a concurrent round leave the same `Chat`.
  Out by name, each with its reason: `web_search` (three concurrent
  searches from one address is the throttling case lessons §9 recorded, and
  unmeasured), `note_recall` (it embeds and upserts inside a read),
  `youtube_watch`, `python_exec`, the command tools, every MCP tool
  (`readOnlyHint` is untrusted input), the loop-executed pair and the
  control pair. Futures in the generation task, not spawned tasks — the
  sibling's reason: `&self.ctx` and `&self.shared` borrowed for the
  segment, the cancellation token reaching every member unchanged.
- **Live run — GO on Gemma 4 31B** (`gemma-4-31B_q4_0-it` + mmproj, llama.cpp
  b10807, `-np 4 --kv-unified -c 16384`, the LAN stack): `concurrent_tools_e2e_live`
  at `concurrent_calls = 2` — the clerk read both planted files in one reply,
  the second card opened before the first closed (one segment), each record
  held its own file's codename, both codenames in the answer, 31 s. **The
  full e2e set on the final code, Gemma 4 31B: 51 passed, 0 failed**, 116 min
  (the image smokes running for real on the projector stack; the set runs at
  the local default of 1, so it is the regression proof that the default
  round is the old path — the segment itself is the smoke above). **Qwen 3.6 27B** (`Qwen3.6-27B-Q4_K_M`, b10807, `-np 1 -c 16384`, its own
  projector): the smoke GO, and the set **49 passed, 2 failed** in 17 min —
  both failures on the sequential path of width 1, i.e. before any code of
  this track: `dialogue_e2e_live` (an empty reply, no `run_dialogue` call)
  and `code_workspace_navigate_e2e_live` (turn 2 answered without the tool
  once, then called `code_read` and returned an empty text once). Rerun on
  their own: the dialogue green at the first attempt, the navigation at the
  second — **union green, no repeat** (docs/lessons.md §9), recorded as the
  model's flakiness on a thinking template, not as a regression. Both had
  passed on Qwen in the sibling track's stage-2 run.
- **Tests**: 2769 → 2781 unit tests green (+12: `tests/concurrent.rs` — a
  counting, delaying probe tool registered through `extra_tools` pins a
  segment running its reads at once and recording them in the model's order
  with every card opened before any closed, width 1 taking the sequential
  path, the width bounding how many run at once, an unmarked call and a
  disabled tool each breaking the segment, effects landing in the model's
  order, and `Esc` mid-segment cancelling every member; the registry
  invariant — the marked set equals the documented one and none is
  dangerous; `active_concurrent_calls` following the mode with a default per
  kind; the summary taking and releasing a session permit around its
  stream; the settings row's render, edit and hint), 132 → 133 `#[ignore]`
  (+1: `concurrent_tools_e2e_live` — two planted-token files read in one
  reply, both tokens in the answer, two `fs_read` records on one message,
  both cards opened before either closed).
### Post-M9: admission by budget — the unified KV pool never overfilled by the app (done)
- **What**: the item the parallel sub-agent track left as F7, its own track
  ([docs/research/admission-by-budget.md](../research/admission-by-budget.md),
  forks F1–F8 at the recommended options, the user's decision 2026-09-04).
  Above one session a managed `llama-server` runs `-np N --kv-unified`: N
  slots over the one pool `-c` sizes, and when the processing sequences
  outgrow it *together* the server halves its batch down to one and then
  answers "Context size has been exceeded." to **every** processing slot,
  clearing their prompts (`server-context.cpp`, the `decode` retry branch —
  a `TODO` upstream to end only the largest sequence). The session semaphore
  of stage 1 was a *count*; it could not know that two permits over a 16k
  pool admit two 9k conversations. Now `shared::session_budget::SessionBudget`
  is the turn's budget: the permits of `sessions` and, over a pool the app
  can know, a token **reservation** per stream — the request's prompt
  estimate scaled by the latest exact-to-estimate ratio any loop of the
  turn has recorded (floored at 1.0), floored by the loop's last exact
  `usage.prompt_tokens + completion_tokens`, plus the reply cap; a stream
  with no cap (only the turn's own, which overlaps nothing) reserves the
  whole pool. `acquire` takes a permit, then waits — cancellably, with a
  `Notify` registered before the check so no release is missed — until the
  reservation fits next to the open ones *or no stream is open*: a stream
  alone is admitted whatever its size, so the server keeps deciding whether
  one conversation fits, and a waiter is always behind a stream that ends.
  `orchestrator/pool.rs` says what the pool is: managed `-c` (through
  `context_budget`, so the explicit override wins) above one session; an
  external llama.cpp's `n_ctx` when it reports more than one slot (`/props`
  says nothing about the pool's shape, so *shared* is assumed — never wrong,
  pessimistic on a split server, fork F4); none on the clouds or at one
  session. Both streams of a turn price their requests: `TurnLoop::stream`
  and `fetch_url`'s summary (`ToolContext.sessions` is the budget now).
  With no pool the type is the bare semaphore it replaced, bit for bit.
- **Measured before designing** (the local CPU build, `llama-server` b10807,
  Gemma 3 4B Q8_0, `-c 2048 -np 2 --kv-unified`, `tools/kv_pool_probe.py`):
  two 1244-token prompts at once — the batch halved 1024 → 1 in 100 ms,
  then both slots ended, the one already decoding included (plain: two
  HTTP 500 `server_error`; streaming: 200 and the error object after 4 and
  0 chunks); two 884-token prompts that fit, whose 400-token replies grew
  into each other — both ended after ~140 tokens, 69 s in; the parent's
  parked context restored intact after the collision (`cache_n` 1239 of
  1244), and a parked context restored while the other slot is full falls
  back to a full prefill rather than failing; `--kv-unified-per-slot 1024`
  made the refusal per request (a 400 in 20 ms) at the price of the split
  shape's window and a *silent* `length` cut at the cap; the app's
  estimator under-counted the probe's filler by **2.19×** — the reason the
  reservation is calibrated by the turn's own exact usage rather than
  trusted raw.
- **What the live control arm found.** `admission_control_e2e_live` — the
  same run with the app told the pool is 65536 — was written to prove the
  guarded arm did something, and it did more: both children landed
  **`Completed`**, one with a reply cut mid-word (`“KELVAR`), one empty.
  The OpenAI-compatible client parsed each `data:` payload as a
  `ChatCompletionChunk` first and asked `parse_stream_error` only when that
  parse failed — which `{"error":{…}}` never makes it do, since every field
  of the chunk has a `#[serde(default)]`; the envelope was an empty chunk,
  skipped, and the closed connection read as a finished turn. The
  in-stream error path built in the cloud-retry track had never fired on
  llama.cpp's shape; its parser's unit tests were green because they test
  the parser alone. Fixed: the client asks for the envelope *before* the
  chunk parse, with an `sse_server` test (a delta, then llama.cpp's error
  object → `Text`, `Error { transient: true }`, `Finished(Error)`, nothing
  after). Recorded in docs/lessons.md §2.
- **Live runs — GO** on the CPU build launched exactly as the managed
  launcher would at `sessions = 2`, `-c 2048`: the parent scripted (a
  hybrid backend — the persona's requests go to the real server and are
  counted, the parent's play a script — so the 4B model's willingness to
  delegate twice is not the variable), the planted text in each child's
  *message* (~1100 tokens) rather than a file, because Gemma 3's template
  drops tools (`supports_tools: false`, measured: `prompt_n` 5 with a tool
  schema against 62 without). `admission_e2e_live` (the app's pool belief
  2048): the two children **took turns** — most streams open at once 1 —
  and both completed with their codenames; twice, before and after the
  client fix. `admission_control_e2e_live` (belief 65536): both streamed at
  once, the server ended both at 1237 + 1233 tokens, and with the fix the
  committed child lands **`Failed`** (`“KEL`) while the uncommitted one is
  retried by the decorator and completes alone — the recovery §2.3 of the
  research had described as the status quo, live for the first time.
  **And on the LAN stack** (Qwen 3.6 27B Q4_K_M, b10807, relaunched
  `-np 4 --kv-unified -c 16384` — four slots over one 16384 pool; the
  smoke sizes itself from `/props`, so the same arms ran: 300 paragraphs
  per child, cap 2048): `parallel_subagents_e2e_live` GO as the
  regression (26 s); `admission_e2e_live` — two ~9k-token children took
  turns (most open at once **1**), both codes, 20 s; the control arm
  (belief 65536) — both at once, the second child **`Failed`** with no
  reply, the first completed, 14 s; `admission_four_e2e_live` — four
  children at `sessions = 4`, a quarter of the pool plus the cap each: the
  budget kept **exactly two** streaming at any time (two fit, three do
  not) and all four completed with their codenames, 30 s. A one-slot
  server (`-np 1`, how the stack was first found) makes the arms skip by
  design: `pool.rs` guards nothing below two reported slots, and one slot
  queues. **The whole `--ignored` set on that stack: 133 passed, 3
  failed, 65 min** — the three failures are the vision smokes
  (`image_attachment_e2e_live`, `image_url_attachment_e2e_live`,
  `tool_result_image_is_seen_live`) on a relaunch without `--mmproj`
  (`/props`: `vision: false`; the server's own "image input is not
  supported - hint: … provide the mmproj"), failing honestly for want of
  `MINDFORK_LIVE_TEXT_ONLY=1` rather than skipping — not this track's, and
  every turn-path smoke green.
- **Tests**: 2781 → 2798 unit tests green (+17: `shared/session_budget.rs`
  — fit together, a third waits and is admitted on a release, larger than
  the pool alone/not alone, a cancelled waiter leaves no reservation, no
  pool never waits, the count still bounds, pricing with the density
  floored at 1.0, the floor and the no-cap pool; `orchestrator/pool.rs` —
  one session, managed, external by reported slots, the clouds;
  `tests/parallel.rs` over the keyed recorder now reporting `usage` and
  the open-stream count at each arrival — two children that do not fit a
  4000-token pool take turns and both complete, the parent's exact usage
  scaling the children's reservations from two-at-once to one, a child's
  second round floored by its first round's exact size waiting for its
  sibling's long reply to end; the summary reserving under a pool
  (`fetch.rs`); the client's in-stream envelope; the empty cancelled
  round), 133 → 136 `#[ignore]` (+3: the three live arms above). The
  group's existing tests set a roomy `context_size`, since at the default
  8192 two children capped at the profile's 2048 would now take turns.
- **Docs**: spec §3.4, §6.3, §9.3.1–§9.3.2, §11.6; architecture §3 (the
  two modules), §5, §8; install.md §3; the `sessions` hint (en/ru);
  CHANGELOG Changed + Fixed; roadmap; parallel-subagents.md §4.7/§8;
  lessons §2.
### Post-M9: the parked-set bound of the RAM prompt cache, measured (done)
- **What**: the last open measurement of the parallel sub-agent track's §8
  ([docs/research/parallel-subagents.md](../research/parallel-subagents.md)
  §3.6, `tools/cache_ram_probe.py`): how many contexts llama.cpp's RAM
  prompt cache (`--cache-ram`, 8192 MiB by default) parks before a
  one-slot rotation of runs pays the full prefill again. On the LAN stack
  (Qwen 3.6 27B Q4_K_M, b10807, `-np 4 --kv-unified -c 16384`), every
  request pinned to one slot, conversations of 13 926 tokens added one at
  a time and every earlier one revisited after each addition: **four**
  come back (`cache_n` ~13.9k, `prompt_n` 26, 220 ms), the fifth evicts
  one, and from six on **none** come back — a round-robin over an LRU
  cache one entry too small evicts at every visit the entry the next
  visit needs, so the cost is a cliff (every round of every run at the
  full 5 s prefill), not one extra prefill. About 150 KB of KV state per
  token on this model; a 16k context ~2.3 GB. Written into the research
  (§3.6, §5, §8) and install.md next to `-c`: raising `subagent_parallel`
  on a long-context profile is a reason to raise `--cache-ram` with it.
  Not measured then: the 31B's own bound — the next entry, on a rented
  L40S (2026-09-05).

### Post-M9: the parked-set bound on Gemma 4 31B, measured on a rented L40S (done)
- **What**: the number the previous entry left open — how many contexts
  of the 31B the RAM prompt cache parks — measured on a Hugging Face
  Inference Endpoint instead of the LAN stack, whose single RTX 4090 does
  not carry four sessions comfortably
  ([docs/research/parallel-subagents.md](../research/parallel-subagents.md)
  §3.7): `tools/e2e_hf.py run --no-embed --command "python
  tools/cache_ram_probe.py - 8 14000"`, the probe taught to read the
  endpoint and the bearer from the runner's environment, to refuse a split
  pool (an `n_ctx` a conversation does not fit) and to label a series so
  two on one server share no prefix; `gemma-4-31B_q4_0-it` without the
  projector on an L40S, `server-cuda-b10795` pinned, `-np 4 --kv-unified
  -c 16384` through `nParallel` + `LLAMA_ARG_KV_UNIFIED`,
  `LLAMA_ARG_CACHE_RAM` at 8192 and at 20480. Three deploys, 31 minutes,
  about $0.93.
- **Result**: the default 8 GiB parks **one** 16k conversation of the 31B
  (two fresh ones would fit, but the first exchange after a park adds
  0.8–1.6 GiB); 20 GiB parks three. A fresh 16k entry is 3 663 MiB, read
  off the server's own log (the endpoints API serves the container log,
  and the eviction line prints every entry's size at WARN): 1.25 GiB of KV
  — 80 KiB per token, the 10 global-attention layers — plus three ~805 MiB
  copies of the 50 sliding-window layers' 1 024-cell window, the live one
  and the two context checkpoints the server keeps with the prompt, one
  more per exchange. §3.6's "150 KB per token" for the 27B is the same
  mechanism over its recurrent layers; the honest unit is per parked
  conversation. Restore 1.7 s against 8 s cold. The cold prefill ran at
  ~2 100 tok/s on this stack, so the LAN's ~50 tok/s on this model is the
  projector or the Windows build, not the model's path.
- **Found on the way**: a series label costs a token per paragraph on
  Gemma's tokenizer (466 of them pushed 14 000 nominal tokens to 16 704,
  over the pool — one wasted series, the probe's usage now says so); GHCR
  carries `server-cuda-b<build>` tags for a few builds only (b10795 alone
  between b10780 and b10840); HF's `/logs` route stays out of `hf_api.py`
  because nothing in the gate reads it — the probe's need was one-off,
  served by a scratch poller.
- Written into research §3.7 (and §3.6, §5, §8), install.md §3, and the
  roadmap (the prefill item narrowed).

### Post-M9: sub-agents in the background — a run that outlives its turn, stage 1 (done)
- **What**: the last open item of the parallel track's §8, designed in
  [docs/research/background-subagents.md](../research/background-subagents.md)
  (forks F1–F10 decided by the user 2026-09-05; F3 against every
  confirmation) and built as stage 1: `start_subagent` — a second tool, not
  a flag on `call_subagent`, because the probe found Claude omitting an
  optional boolean 0/3 while a tool of its own is used 3/3 on every cloud
  and 5/5 on Qwen 3.6 27B — behind `ToolGate::Background`
  (`tools.subagent_background`, off), so the default catalog's effective set
  and every request stay byte-identical. The loop resolves the call at its
  position (`start_background`): the `ChildSpec` a group child would get,
  over a fresh token, goes to the orchestrator as
  `TurnProgress::BackgroundStart` with the cloneable half of `TurnShared`;
  the call's result is the *started* line with the transcript's address,
  and a placeholder run (`background: true`, no outcome) lands on the record
  with the turn. `background_runs.rs` spawns the run as a task of its own —
  `spawn_background_run` builds a `TurnShared` with no confirmation round
  trip and the **app-wide** session budget (`session_budget()`, memoized per
  mode/count/pool, the one `Arc` every turn and run streams under) and runs
  the very same `run_child`; its progress is forwarded under a generation id
  of its own, its end after the channel closes. The landing re-finds the
  record by id (`Chat::child_mut_including_deleted`), deferred to
  `handle_done` when a turn is still running in that chat — the first
  attempt landed nothing because the placeholder was not in `Chat` yet, the
  second lost a race between the forwarded `ChildEnded` and the `Done` on a
  second sender, hence the oneshot behind the forwarder — then appends the
  notification row (`Message::notification`, a `System` row the feed draws
  as a note, sent as user text merged in front of the next user message by
  `request::api_messages`) and wakes the assistant when the chat is open and
  idle. `Esc` never touches a run; `/subagents stop [n]` (the subcommand
  parser now keeps a word's tail), take-back/regenerate (the notification
  is a user-side boundary for both), a deleted chat and `Quit` end it —
  `Quit` landing every run *cancelled* from its mirror before the exit flush.
  The cap (`BackgroundSlots`, `subagent_background_max`) refuses with the
  setting's name. Three settings rows, the `unfinished` label, the
  *"in background: n"* indicator, `en`/`ru`.
- **Tests**: nine over the keyed engine (`tests/background.rs`) — delivery
  at landing with the wake, one session taking turns (`max_in_flight` 1),
  stop after the turn, `Esc` leaving the run out, the wake off and the
  merged message, the cap, `Quit`, the archive on take-back, the gate — the
  wire mapping, the parser, the tool's twin shape; the whole suite green.
  The gallery height rose from 30 to 33 for the three rows (the dumps and
  images regenerated). Live: `background_subagent_e2e_live` on the LAN stack
  (Qwen 3.6 27B) — see the PR.
- **Not in stage 1** (research §7–§8): a key on the open transcript that
  stops the run, the unread mark on the list, background dialogues.

### Post-M9: sub-agents in the background — the stop key, the unread mark, and Gemma (stage 2, done)
- **What**: the track's second stage, the two items
  [docs/research/background-subagents.md](../research/background-subagents.md)
  §7 left for "what the live run argues for", plus that live run itself. The
  stop key first, because it is the reason the footer rule of spec §11.2 had
  an exception: a background run's open transcript is the one feed in the app
  that **streams under no turn**, and `generating` — read by the status bar's
  `Esc` hint, the input box's title and the key handler alike — meant "your
  turn is running" everywhere else. So the fact travels from where it is
  known: `LiveTurn` gained `background`, set by `activate_focused` for a seat
  of `background_runs` **whose run has not ended** (an ended one waiting for
  its chat's turn to land streams nothing, and a stop key there would stop
  nothing), carried into `ChatScreen::background_run` and
  `StatusModel::background_run`. On that screen `Esc` goes back instead of
  cancelling a turn that does not exist, and `F6` stops the run through
  `typed_subagents_stop` — the `/subagents stop` route itself, made
  `pub(super)`, so the key and the command cannot grow two behaviours. The
  hint appears in the corner block only while the run streams (`hotkey_list`
  appends it, `keep_order` puts it right behind `F1`), and `finish_generation`
  clears the flag whatever the outcome. Second, the **unread** mark:
  `deliver_notification` sets `Chat.unread` (additive, `#[serde(default)]`,
  no schema step) when the result lands in a chat that is not the open one,
  and `activate_focused` clears it — opening the chat *is* the read, and the
  mark survives a restart, so a result nobody came back to is still announced
  after `Quit`. The mirror of a run that ended while its chat's turn was
  still running now also carries the run's **messages**, so the transcript
  shows the whole run during that wait rather than the rounds filed so far.
  The settings hints gained what the research §3.3 measured — a run out is
  one more conversation the server parks, so `--cache-ram` goes up with it —
  and now name both stop routes and the unread mark.
- **Tests**: 2824 green (+26 over stage 1), 137 `#[ignore]`. Four over the
  keyed engine (`tests/background.rs`): the transcript activates as a
  *background* live turn where the parent mid-turn activates as a turn's, and
  neither switch cancels; an ended run waiting to land opens with **no** live
  turn; a result landing in a closed chat marks it unread, starts no turn,
  and the mark is in the file after `Quit`; opening the chat clears it. Five
  on the chat screen (`Esc`/`F6` on a streaming background transcript, the
  same two after the run ends, a turn child's transcript keeping `Esc` as
  cancel, `F6` doing nothing on a chat, and the **rendered** footer offering
  `F6` only while the run streams), one on the status bar (the shedding order
  with the stop key, the `Esc` label mid-stream), one on the list widget (the
  unread row) and one on the entity (the additive round trip).
- **Live — GO on Gemma 4 31B**, the model §7 left pending because the LAN
  stack (one RTX 4090) cannot host the 31B at several sessions: rented as an
  L40S through `tools/e2e_hf.py run --chat-model gemma-4-31b --no-embed
  --command …` (the user's route, 2026-09-05). `background_subagent_e2e_live`
  green in **31.6 s** — the parent delegated with `start_subagent`, answered
  the arithmetic in the same reply, the run read the planted file with
  `fs_read`, and the woken turn reported the codename — and the §3.1
  behaviour probe scored **5/5** background on S1, **5/5** foreground on S2,
  **5/5** notification use with no re-call and 5/5 on the objection, i.e. the
  top of the bar (≥ 4/5, 0/5, ≥ 4/5), matching Qwen 3.6 27B. Two things cost
  a rental each and are recorded for the next one: the first deployment sat
  1048 s *waiting to be scheduled* and then failed while the L40S catalogue
  read `available` (capacity, not configuration; the retry deployed in ~510
  s), and the probe died mid-run on a `cp1252` console the first time Gemma
  answered with an emoji — a traceback that reads exactly like a model
  failure until you read it (lessons §3). Three endpoints, each deleted with
  the deletion verified.
- **Not in the track** (research §8): background dialogues, a tasks screen
  across chats, the silent background tasks under the app-wide budget.

### Post-M9: background dialogues — a directed scene that outlives its turn (done)
- **What**: the last of the background sub-agent track's leftovers
  ([docs/research/background-dialogues.md](../research/background-dialogues.md),
  forks F1–F11 decided by the user 2026-09-05;
  [ADR 0011](../decisions/0011-dialogue-directed-run.md) amended).
  `start_dialogue` is to `run_dialogue` what `start_subagent` is to
  `call_subagent`: the same scene behind the same switch, answering at once
  with the transcript's `chat://` address while the scene plays on past the
  turn. The inventory is why the track was small — the seat, the mirror, the
  landing by id, the notification and the wake, the stop key, the unread mark
  are all keyed by **run id** and were already kind-agnostic — so what this
  PR adds is the start, the spec and the words: `BackgroundStart` carries a
  two-variant `RunSpec`, a `DialogueSpec` holding the parsed scene plus the
  director's inputs **snapshotted at the call** (fork F3: the parent's
  persona and the folded conversation brief, because a scene ending twenty
  minutes later has no turn to read them from), and `spawn_background_run`
  branches once at the end into the very same `DialogueCtx::run_parsed` the
  turn's own `run_dialogue` enters — the seam the preceding refactor built.
  `finish_landing` picks the notification's wording by `run.kind` (F8); the
  cap, the gate, `/subagents stop [n]` and `F6` are shared with sub-agents
  (F2, F7, F9) and their texts now say "background run" where they said
  "sub-agent".
- **Two fixes the track carried**, both measured rather than guessed:
  - **The scene was streaming outside the session budget.** `dialogue_stream`
    called `stream_round` directly while `TurnLoop::stream` priced and
    acquired a permit — invisible while a scene was the only thing running,
    and live since background sub-agents shipped: a *foreground* scene's ~25
    requests could overlap a background run on a one-session engine, the
    collective failure admission-by-budget exists to prevent. Every dialogue
    request now takes a permit and a pool reservation (F4), which is also
    what carries ADR 0011's one-request contract now that a scene can outlive
    its turn. The test that pins it fails at `max_in_flight = 2` with the
    permit removed.
  - **The wake turn could land empty.** The probe found the turn the app
    starts on a notification spending its whole reply cap in
    `reasoning_content` — 2 of 5 on the gate model, `finish_reason: length`,
    no text and no calls — with the *next* turn answering correctly from the
    same notification, which is what proved the model had read it. A muted
    re-ask recovered both, 2/2, so a woken turn now gets the one-shot muted
    re-ask a dialogue's line has (F11). This was a defect of the **shipped**
    background sub-agent feature, found by this track's probe.
- **Tests**: 2830 green (+6), 138 `#[ignore]`. The six: the scene lands
  by id with a `kind: Dialogue` placeholder and a notification in the
  dialogue's wording (asserted against both keys rendered in both languages,
  so it pins *which* text the landing chose); `Esc` leaves the scene out and
  the stop lands it *cancelled*; at one session the scene and the turns take
  turns (the mutation above); the shared cap refuses a scene when a sub-agent
  is already out; the gate adds exactly the two twins; and the woken turn's
  muted re-ask. Two traps on the way, both already in
  [lessons.md](../lessons.md): the keyed engine mock routes by the first
  matching key and the director's system quotes the call's arguments, so the
  director's queue has to come first; and `wait_for` drains, so the turn's
  end must be pulled before the scene's.
- **Live — GO on Qwen 3.6 27B** (LAN stack, b10807):
  `background_dialogue_e2e_live` — asked for a scene to read later *and* for
  something answerable now, the model staged the scene with `start_dialogue`
  and answered the arithmetic in the same reply; the scene completed by the
  director's decision in 5 spoken lines and 2748 tokens, the notification
  carried its closing reason and summary in the dialogue's wording, and the
  app's own woken turn reported it. 233 s.
  The first two runs failed with the parent turn producing **nothing** — no
  text, no calls — and the honest diagnosis was not "a flake": at
  `AppConfig::default()`'s **2048**-token cap this smoke's two-part ask spends
  the whole reply in `reasoning_content`, the measured ceiling
  [ci.md](ci.md) already records for open-ended asks on a thinking model. The
  smoke sets 4096 and says so, and it now names an empty parent turn for what
  it is instead of reporting it as a refusal to use the tool.

### Post-M9: `ToolOutcome.wrote` — a memory writer reports its write (done)

**What.** One field on the tool contract: `ToolOutcome.wrote: bool` — *this
call changed the profile's stored memory*, the self-model or a note —
`false` from every constructor, set builder-style (`.wrote()`,
`.wrote_if(created)`) on the success path of each of the nine memory
writers on the line that returns after the storage call, never by a
refusal. The consumer is the silent loops' refund rule
([docs/research/acted-by-effect.md](../research/acted-by-effect.md); the
engine journal has the track): a stopped or quit reflection or
consolidation gives its window back unless a call wrote. The turn's loop
ignores the field. `Tool::concurrent()` was not reused: it is a read-only
claim for concurrency, and `note_recall` (a cache write inside a read) and
`note_neighbors` are unmarked. Tests pin each writer's success path to
`true` and its refusal to `false`, and the reader to `false`.

### Post-M9: `ToolOutcome.prefill` and the page summary's request — reasoning muted, usage recorded (done)

**What.** A second fact on the tool contract beside `wrote`:
`ToolOutcome.prefill: Option<Prefill>` — *the engine's timing of a request
this call made on its own* — `None` from the constructors, set
builder-style (`.with_prefill(sample)`) by the one producer, `fetch_url`'s
page summary, on both of its paths (a page under the attachment budget
and one over it, whatever the text made of the summary). The consumers
are the two loops that call tools: the turn folds it into the largest
prefill sample it keeps for the slow-prefill note, the silent loop onto
its landing ([docs/research/page-summary-usage.md](../research/page-summary-usage.md)
§3.2; the engine journal has the track). Two more changes to the
summary's request in the same track: it records its exact count under
the budget's `Summary` kind at its `Usage` chunk — measured, a page's
text is the one kind of request that under-counts as a rule, 1.04–1.28
on four pages of five — and it mutes reasoning (`reasoning_budget = 0`,
the title's shape), since a thinking model spent the whole reply cap on
thoughts and answered with nothing on every page tried, the inline path
then handing over the raw text under "summary unavailable" and the
attached path saying nothing. Tests pin the record, the sample on both
paths (and `None` without a summary or without a usage chunk), and the
muted request; the live smoke `summary_usage_e2e_live` runs the JSON
page under a budget on the LAN stack and the CPU build.

### Post-M9: the dialogue's director on Gemma's template — the checkpoint's history must alternate too (done)

**What.** The question the gemma-impersonation track left
([docs/research/gemma-impersonation.md](../research/gemma-impersonation.md)
§7): does a directed dialogue's first line go out as a system prompt with
no turns, which Gemma 3's template would drop the persona with? The
design [docs/research/dialogue-director-history.md](../research/dialogue-director-history.md),
every fork at its recommendation (the user's decision, 2026-09-09).

**Measured (stage 0).** Through `/v1/chat/completions` on Gemma 4 31B and
Gemma 3 4B: a participant's view — the user-side prologue and the merge
`participant_view` does — is accepted by both; the director's first
checkpoint too; the director's **second** checkpoint — `[user,
assistant(tool_call), tool("Noted."), user]` — is a `400` on Gemma 3:
its template has no tool role, `llama-server` renders the `tool` result
as a user turn, and the pair of user turns is refused. The clouds never
saw the pair (their wires merge adjacent same-role turns); the dialogue
track's Gemma arm was Gemma 4, whose template takes any shape — 53/53
checkpoints there. Two repaired shapes — the verdict as the director's
own text turn, and a stateless full-script checkpoint — are accepted by
both templates and answer with the same verdict. A side fact: Gemma 3 4B
names the verdict as text and never calls; the app reads no call as
*continue*.

**How.** `verdict_turn(text, calls)` in `features/tools/dialogue.rs`:
the model's text, then each call as `name(arguments)` on its own line,
empty arguments left out; `dialogue_checkpoint` pushes it as one
`assistant` turn and no `tool` messages (F1a, F2a). The conversation
stays persistent and append-only — the notes it gave are in the turns,
the cached prefix is the same prefix — and alternates on every
template. `prompt.dialogue.noted` left both locales with its only use.
The unit test that pinned the second checkpoint at four messages pins
three, the verdict's text, and no `Tool` role in the director's history.

**Live** (F4a). `dialogue_e2e_live` and `background_dialogue_e2e_live` on
Gemma 4: both scenes Completed at 5 spoken lines (1296 and 1256 tokens),
stopped by the director at the third checkpoint — the second passed with
the text-turn history. Gemma 3's acceptance of the shape is the stage-0
measurement. Unit: 2987 green, 153 ignored (2986 / 153 before).

**Not in this track** (§7): a verdict answered in text on a model that
cannot call tools; the first checkpoint's prompt size on Gemma 3 with
the schemas; the opening-only impersonation.

### Post-M9: a fetched page is read in its own encoding (done)

**What.** Reported from a chat: the assistant read a 2002 article on
`sector.biz.ua` with `fetch_url`, and the page — over the attachment budget —
became an attachment whose name and nearly every letter were `U+FFFD` (9 289 of
12 549 characters). Four `attachment_read` calls returned the noise, and the model
fetched the page again through `python_exec` and `cp1251` before it could answer.
Research and design: [docs/research/page-charset.md](../research/page-charset.md) —
the user's decision (2026-09-11): "the most effective variant" (F1b), with F2–F7
taken under it and listed there. Branch `fix/page-charset`.

**Why.** The page declared windows-1251 in its header and in `<meta>`, and the
client read neither. `reqwest` has had `default-features = false` since M1, and
without its `charset` feature `Response::text()` is `String::from_utf8_lossy`. The
proof was exact: the page's `<h1>` bytes decoded lossily equal the stored name. The
corpus measurement then found a second cause of the same symptom — `www.163.com`
gzips a response nobody asked to be compressed, and `reqwest` is built without
decompression either.

**Measured** (research §2). Fourteen pages in five legacy encodings plus UTF-8
controls: four declare only in the document, so `charset`'s header-only reading
would have fixed the chat's page and not a Shift_JIS or an ISO-8859-1 one;
habr.com's `<meta>` sits at byte 1698, past a browser's 1024-byte prescan; legacy
text reads as UTF-8 at worst 59 decoded against 218 broken (GBK), while every UTF-8
page has 0 broken — the margin behind the majority rule. Through the app's client
the detector guessed every legacy page, naming KOI8-U for KOI8-R; without the TLD,
fourmilab.ch's two accented bytes read as windows-1257.

**How.** `shared::http_text::read(resp)`, one seam for `fetch_url` and
`web_search`'s result fetch: `Content-Encoding` undone first (`gzip`/`x-gzip`/
`deflate` through `flate2`, last applied first, at most 32 MiB inflated), then the
order BOM → UTF-8 by majority of the bytes → pure ASCII as declared → a declaration
the bytes do not refute (the header, or `<meta>`/an XML declaration up to `<body>`;
a disagreement settled by whether the detector's guess reads like one of them) →
`chardetng` hinted by the TLD. A coding it cannot undo reaches the model as
`tool.fetch_url.err.compressed`, which says a retry fails the same way. Two direct
dependencies, both within `deny.toml` and credited: `encoding_rs` (already in the
graph via `pdf-extract`) and `chardetng`.

**Found on the way.** Comparing the detector's guess with a declaration by identity
was a real defect, and the table caught it: KOI8-U is not KOI8-R, so a KOI8-R page
with a wrong `windows-1251` header and a right `<meta>` would have taken the header.
`reads_alike` compares what the two decode to. And a `U+FFFD` count is a vacuous
smoke for a single-byte decode, which never produces one: the corpus test asserts
agreement with the detector for a legacy decision instead.

**Tests.** A 28-row decision table in one raw-string literal (case, the prose's
script, the bytes' shape, `Content-Type`, the head, the TLD, the expected encoding
and step); GBK prose checked to really form some valid UTF-8 pairs; the
content-coding undo, its three errors, and the TLD sanitizer (`chardetng` panics on
upper case or a period); a wire test each through `fetch_url`'s and `web_search`'s
real request path, against a stub serving a meta-only, gzip-encoded windows-1251
page. **Mutation-tested** — sixteen mutations, each killed by the case written for
it: the majority rule, the pure-ASCII branch, a refuted UTF-8 obeyed, a disagreement
sent always to the header and always to the document, `reads_alike` as identity, the
`replacement` label, UTF-16 in a document, comments, the stop at `<body>`, the markup
gate, `http-equiv`, the XML declaration, the TLD hint, and — through both callers —
`read` decoding lossily again and gzip left packed. The TLD hint first survived, pinned
only by the live corpus, and got a row of its own: fourmilab.ch's one accented letter
on an undeclared page. Unit: 3050 green, 158 ignored (3043 / 156 before).

**Live — GO** (network only). `live_windows_1251_page_is_readable`: the chat's page
attaches under the archive's `<h1>`, 12 632 characters, the article's title in it,
no `U+FFFD`. `live_charset_corpus`: fourteen pages, every decision in agreement with
the evidence, `163.com` unpacked from gzip. Not done, recorded in research §5: a
lone wrong legacy declaration, undeclared ISO-2022-JP, the `<h1>` naming the
archive's banner rather than the article, and local files.

### Post-M9: local files are read in their own encoding (done)

**What.** The follow-up the page-charset entry left: every path that read a user's file
assumed UTF-8. Research, inventory and forks:
[docs/research/local-file-encoding.md](../research/local-file-encoding.md) — the user's
decisions of 2026-09-11, every fork as recommended (F1a every reading path, F2c the
interface language as the hint, F3b edits written back in the file's own encoding, F4b
the encoding named, F5b the order moved to `shared::text_decode` first in a refactor PR
of its own, F6a reading and writing in one PR). Branch `fix/local-file-encoding`.

**Measured first** (research §1–§2). Twelve paths turn a user's file into text; driven
through the tools' own code with files in windows-1251, KOI8-R, IBM866, UTF-16LE and
UTF-8 with and without a BOM, `fs_read` and `code_read` showed `U+FFFD`, `code_grep`
could not find a word, `/file attach` and `/rag add` refused, UTF-16 was "not a text
file" — and `code_edit` rewrote a windows-1251 source with `EF BF BD` for all 68 letters
of its comments while the changes screen showed `+1 −1`. The page decoder read all 24
fixtures right; short text needed a language hint (21 of 32 short Russian strings
without, 27 with `ru`), and the OS locale would have been the wrong hint on this very
machine (`en-US`, code page 1252). Every wrong guess on 113 short samples still
round-tripped byte for byte — the property F3b rests on. IBM866 turned out the majority
rule's worst case: two single words taken for UTF-8.

**How.** `text_decode::decode_file` (the order with no transport; a NUL is binary unless
the file is whole BOM'd UTF-16; `<meta>` only for markup), `encode` (the first character
an encoding cannot store; UTF-16 by hand, since `encoding_rs` has no encoder for it),
`round_trips`, `bom_of`, `tld_hint`. `TextFile` carries the encoding: `code_read` names
one that is not UTF-8, `code_grep` searches decoded text, and `code_edit`/`code_write`
write back in it behind the round-trip check, refusing — nothing written, nothing
journaled — a character the encoding lacks or a lossy read. `fs_read` refuses a binary
and notes a non-UTF-8 encoding; `/file attach`, `/rag add` and `/rag rebuild` read through
`read_source_text(path, hint)`, and the attach note names the encoding. The changes
screen decodes both sides in the current file's encoding and, over equal texts, says
*unchanged* only when both read losslessly or the bytes are equal. The hint rides
`ToolParams::from_config` into `ToolContext.file_hint`; the orchestrator's attach, RAG
and changes paths take it from `config.interface.language`.

**Found on the way.** The screen that exists to show what the assistant changed was the
one that hid the damage, by comparing two lossy renderings — lessons §3, *an equality over
a lossy view is not an equality*. And `FileText` carries no decision step: clippy's
dead-code check found it read by tests alone.

**Tests.** The decision helpers (a whole UTF-16 file against a blob opening `FF FE`, a
`<meta>` read only in markup, the character an encoding lacks, lossless round trips, the
hint's labels); each reading path through its real entry point — `CodeTool::{Read, Grep,
Edit, Write}`, `FsRead`, `read_text`, `extract_file`, `workspace_diff::build` — with
windows-1251 and UTF-16 fixtures; both edit refusals writing and journaling nothing; the
byte-exact edit that used to corrupt; the hint taken from the interface language.
**Mutation-tested** — twelve mutations, each killed by the test written for it: the
round-trip check, the refusal of a character the encoding lacks, the byte comparison on
the changes screen, the UTF-16 branch, the NUL rule, the hint taken from the interface
language, the baseline decoded in the current file's encoding, `code_write` keeping the
encoding, `fs_read` and `code_read` naming it, the attachment carrying it, and `<meta>`
read only in markup. Pinned by no unit test: the hint reaching `/file attach`, `/rag`
and the changes screen from the orchestrator — every fixture there is long enough to
decode right without it. Unit: 3065 green, 159 ignored (3050 / 158 before).

**Live — GO** (`code_edit_legacy_encoding_e2e_live`; the LAN stack was down, so a local
CPU build of llama.cpp served Gemma 4 12B QAT Q4_0 at `-c 16384 --jinja`). The model
listed the project and read `src/discount.rs` — the header said `windows-1251`, the
comments came back as Russian — then made one `code_edit` changing both the divisor and
the comment about it. On disk the file is windows-1251: no `EF BF BD`, the untouched
first line byte for byte the same, and the new Russian word the model wrote stored in
windows-1251. The old path would have written `U+FFFD` over every letter of both
comments.

### Post-M9: a fetched page's attachment is named after the page (done)

**What.** The follow-up the page-charset entry recorded as not done: with sector.biz.ua's
article readable, its attachment was named after the archive — the banner every article
of the site carries in its `<h1>` — because `page_name` took `<h1>` first, the order
docs.vlang.io's repeated `<title>` had called for. Research, corpus and forks:
[docs/research/page-attachment-name.md](../research/page-attachment-name.md) — the
user's decisions of 2026-09-11, every fork as recommended (F1c the agreement rule, F2a
everything before the title's last separator, F3a the name cleaned). Branch
`fix/page-attachment-name`.

**Measured first** (research §2–§3). 43 sites and 87 pages — documentation, reference,
news, archives, blogs, forums; 11 of them in windows-1251 or KOI8-R — fetched with the
tool's own headers and saved; a probe read the fields, and every candidate rule ran again
inside the test binary on the saved bytes. The `<h1>`-first rule named every page of six
sites after the site (sector.biz.ua, the Rust Book's mdBook banner, jvns.ca,
simonwillison.net, astralcodexten.com, the Arch Linux forums); a repeated `<title>` was
docs.vlang.io's alone; `og:title`, on 55 pages, repeated on none, but three of the six
sites do not set it. Each simple reordering left three sites colliding; agreement between
two fields left none. The probe and the app disagreed on one site, and the app is the one
that counts: Discourse's `<h1>` sits inside `<noscript>`, which `scraper`'s `html5ever`
reads as text.

**The premise corrected.** The task said `attachment_read` resolves a name to its first
match; since the fidelity track it reports an ambiguous name with each candidate's
source, and the comments on `page_name` saying otherwise were stale. What was wrong was
the name's meaning, not a silent misread.

**How.** `NameFields::read` collects the `<title>`, every `<h1>`, `og:title` and
`og:site_name`, whitespace collapsed and a heading's permalink mark (`¶`, a zero-width
space) trimmed. `NameFields::name`, first match wins: `og:title` unless it is the site
(`og:site_name`, or the title's last segment), without a site suffix it shares with the
title; an `<h1>` the title begins with at a word's end, spelled as the title spells it;
the title without its last segment (`split_last_segment` over ten spaced separators);
the first `<h1>`; the title. `unique_name` is unchanged — the backstop for a page whose
every field names its site.

**Found on the way.** The two previous entries in this file (page charset, local files)
had each been inserted above the closing *Not in this track* paragraph of the dialogue
director's entry, leaving that paragraph under the wrong entry; it is back in its own.

**Tests.** A table of fourteen fixtures through `body_to_text`, one per measured shape,
each pinning the step that must name it; the title's split, one row per separator, with
unspaced ones left alone; and through the tool, two windows-1251 articles under the
archive's banner `<h1>`, served locally, attached as their articles — the second with no
URL segment. On the saved corpus the implemented function gave the prototype's name on
every page, and no site two pages under one name. **Mutation-tested** — eighteen
mutations, every one killed: each step dropped, each site check, the suffix kept, only
the first `<h1>` allowed to agree, the `<h1>`'s own spelling, a case-sensitive
comparison, no word boundary, the first segment kept instead of everything before the
last, the `<h1>`-first order restored, either permalink mark kept, two separators
dropped, and `og:title` not read. Unit: 3067 green, 159 ignored (3065 / 159 before).

**Live — GO** (network only; the name is not the model's). sector.biz.ua's article
attached under the article's own title, not the archive's banner (12 657 characters);
docs.vlang.io's memory-management page is still "Memory management", four pages by
reference.

**Not in this track** (research §5, §7): a bare-titled page under a banner `<h1>` with no
`og:title`; a site-first title with no `og:title`; `/file remove <name>` acting on the
first match.

### Post-M9: Python sandbox — the starter set grows: sympy, lxml, openpyxl, matplotlib and more (done)

**What.** The user asked which packages the sandbox holds and which would widen what the
assistant can do; after a review against today's WASIX index they chose the whole first
tier — sympy (with mpmath), tabulate, lxml, openpyxl, pypdf, pyyaml, regex, networkx —
plus feedparser, pillow and matplotlib (2026-09-11). Twenty wheels with their
dependencies; branch `feat/sandbox-packages`. A mechanical lock-list change by ADR 0005
§4, so no design doc — but matplotlib did not work as installed, and one finding reached
past the track.

**Measured first.** Every wheel downloaded, hash-verified and unpacked into a scratch copy
of the dev `site-packages`, then exercised in the real sandbox (wasmer 7.2.0,
`python/python@=3.13.5`) on a fresh compilation cache.
- **The index moved.** The beautifulsoup4 entry left `lxml` out as "not in the index";
  it is there now (`cp313-wasix_wasm32`), as are pyyaml, regex, pillow, matplotlib,
  contourpy and kiwisolver — 63 projects, scipy still absent.
- **Two pins the latest releases would have broken.** sympy 1.14.0 requires
  `mpmath<1.4` and the latest is 1.4.1, so mpmath stays at 1.3.0; feedparser 6.0.14 no
  longer depends on the sdist-only `sgmllib3k` but on `feedparser-sgmllib`, which ships
  a wheel.
- **Everything but matplotlib worked as installed**: sympy solving and integrating,
  `DataFrame.to_markdown()`, lxml's XPath and bs4's `lxml` parser, `pd.read_excel` over
  openpyxl, pypdf, pyyaml with libyaml, `\p{Cyrillic}` in regex, networkx, feedparser,
  pillow's PNG/JPEG/WebP/TIFF (its build has no FreeType).
- **matplotlib failed twice.** At import: the guest has no `HOME`, and matplotlib raises
  "Could not determine home directory". With `MPLCONFIGDIR` set it imported, then
  trapped the moment a chart had text — `wasm-c-api trap: null function or function
  signature mismatch`. Bisected: every native module imports, a figure without text
  saves, SVG with text saves, and `FT2Font.set_text` traps under
  `LoadFlags.FORCE_AUTOHINT` only — `DEFAULT`, `NO_AUTOHINT` and `NO_HINTING` render.
  matplotlib's own default `text.hinting` is `force_autohint`, so every raster chart with
  a label reached FreeType's autohinter, which this build cannot call; `default` renders
  the same chart, a Cyrillic title and legend included (looked at, not only asserted).
  One bisect run "failed" every mode because the probe script was named `bisect.py` and
  shadowed the standard library's `bisect` — an instrument fault, caught by reading the
  traceback rather than the verdict.
- **The cost is bytecode, not native code.** Cold, the new packages took ~17 s to import
  (sympy 6.6 s, networkx 3.2 s, openpyxl 2.0 s) and 3.9 s warm.

**How.**
- The lock list is one string, `WHEEL_LOCK` — a row per wheel, `<dir> <sha256> <url>`,
  `#` comments — parsed by `wheels()`. Thirty-four struct literals of one shape is what
  the duplication gate reads as sliding self-duplication (lessons §2). A script checked
  the fourteen existing rows against `HEAD` byte for byte and the twenty new rows'
  hashes and `dir` names against the verified wheels.
- A second WASIX shim in `build_wrapper`, beside `setsockopt`: `MPLCONFIGDIR=/tmp/matplotlib`
  and a `matplotlibrc` there with `backend: Agg` and `text.hinting: default`. An
  environment variable and one file — matplotlib is not imported unless the code does.
- The warmup runs `compileall` over `site-packages` (test directories skipped), imports
  every native wheel and draws one figure with text. Measured on a fresh cache: 40 s,
  28.6 s of it `compileall`; the bytecode adds 47 MB. Its time limit went from 300 s to
  600 s for slower machines. Precompiled bytecode is also what a read-only
  `site-packages` needs, since nothing could be written back at import (below).
- The tool description names the packages and drops "etc." — **except matplotlib**,
  whose chart has no way out of the sandbox yet: the model is not told about something
  whose result it cannot deliver (lessons §4, "only advertise what exists"). The settings
  hint no longer says "numpy, requests"; install.md's "~300 MB on disk" was stale and is
  now measured.

**Found on the way — `site-packages` is writable from the guest.** ADR 0005 §5 and spec
§13.2 say read-only; `build_args` mounts it with a plain `--volume`, and wasmer 7.2.0 has
no read-only form (`HOST:GUEST:ro` is rejected as a path, and neither the 7.2.0 nor the
`main` source defines one). Proven: one call wrote `/sp/sitecustomize.py`, and the next,
clean call ran it — code the model ran once, under a prompt injection from a fetched page
say, would run inside every later call in every chat. A fix was probed: `site-packages`
packed into a `.webc` (a `wasmer.toml` with an `[fs]` volume and `python/python` as its
dependency) and run over `python.webc` with `--include-webc`. Writes land in an in-memory
layer — the injected file did not survive, the package's hash was unchanged — and the
starter set imported in 3.2 s. A clean call also ran against a dead proxy, which proved less
than it seemed: an earlier online call in the same cache had resolved the `python/python`
dependency, and on a fresh cache the same run fails offline with "Unable to find
python/python@=3.13.5 in the registry" (measured after) — `--include-webc` does not spare
the registry query. The fix is its own PR, and has to work offline first.

**Tests.** `every_lock_row_parses` (each non-comment row splits into three fields —
`wheels()` skips one that does not — with an https wheel URL, a lowercase 64-hex sha256
and a directory no other row claims), `lockfile_covers_the_starter_set`,
`wrapper_prepares_matplotlib_for_wasix`; live smokes `starter_set_packages_work_in_sandbox`
(one computed result per package, not a version) and `matplotlib_renders_text_in_sandbox`.
**Mutation-tested** — three mutations, each killed by the tests that claim it: a lock row
with its sha256 dropped (`every_lock_row_parses` — a row did not parse;
`lockfile_covers_the_starter_set` — tabulate missing); `text.hinting` back to
`force_autohint` (`wrapper_prepares_matplotlib_for_wasix`, and the live smoke on the trap
itself); `MPLCONFIGDIR` renamed (the live smoke on "Could not determine home directory").
Unit: 3074 green, 161 ignored (3072 / 159 before).

**Live — GO.** `mindfork sandbox setup` over the provisioned dev sandbox skipped the
fourteen installed wheels, fetched and unpacked the twenty new ones and warmed up, 25 s in
all; `site-packages` went from 73 to 212 MB and the compilation cache from 358 to 421 MB.
All sixteen `python::tests` smokes green against it — the two new ones, numpy, pandas,
bs4, requests with and without network, the timeout, both memory-cap smokes, the
localized output.

**Not in this track.** Files in and out of the sandbox — the user's decisions of
2026-09-11 go with that track's design doc; the read-only `site-packages` fix above; scipy,
polars and PyTorch, still not in the index; the website's sandbox article, which names the
old set.

### Post-M9: the sandbox's packages, packed read-only (done)

**What.** The defect the starter-set entry found: `site-packages` was mounted into the
guest with a plain `--volume`, `wasmer` 7.2.0 has no read-only volume, and a
`sitecustomize.py` one call wrote there ran inside the next — in every chat, with the
network on by default. ADR 0005 §5, spec §13.2 and the research doc had said read-only
since July. Branch `fix/sandbox-readonly-site-packages`, stacked on `feat/sandbox-packages`.
A defect fix, so no design doc; the one choice the user had not made is recorded below.

**Measured first.**
- **A second package over `python.webc` is not offline.** The probe the starter-set entry
  recorded — `site-packages` in a package of its own depending on `python/python`, run with
  `--include-webc python.webc` — failed against a dead proxy on a fresh cache: "Unable to
  find python/python@=3.13.5 in the registry". Its earlier offline pass had ridden an online
  resolution cached in the same compilation cache (lessons §3).
- **One self-contained package is.** `wasmer package unpack --format package` restores
  `python.webc` as a directory whose manifest has two volumes, one module, one command and no
  dependencies; with `"/sp" = "../site-packages"` added to its `[fs]`, `wasmer package build`
  makes a 257 MB image in about 2 s. Against a dead proxy on a fresh cache it ran — 9.4 s
  cold, 4.2 s warm — a `sitecustomize.py` written to `/sp` did not survive to the next call,
  and nothing reached the host directory.
- **The warmup's cache carries over.** Imports through the image on a cache the warmup had
  filled through the directory were warm at once (3.3 s for the heavy set against the
  directory's own 3.7 s), so the warmup stays on the directory, where its bytecode can be
  written, and the image is packed after it.

**How.**
- `WasmerSandbox` carries a `SiteSource`: `new` is the image, `for_provisioning` the
  directory — writable, and used only by the warmup's own script. `plan()` decides a launch:
  the image wherever it exists (it carries CPython, so `MINDFORK_SANDBOX_PYTHON` has nothing
  to add); a `site-packages` directory without one is `None`; neither is plain CPython.
  `availability` turns `None` into `sandbox.err.needs_repack`, which names
  `mindfork sandbox setup` and says nothing is downloaded again, and `run` refuses the same
  way before anything is spawned.
- `sandbox setup` gained `pack_image` after the warmup — unpack, extend the manifest
  (`with_site_packages`: the volume in `[fs]`, a `name`/`version` only where `[package]` has
  none, `None` for a manifest without `[fs]` rather than a guess), build to
  `packed-sandbox.webc.partial` and rename it over the image, drop the staging directory —
  and `verify_image`, which starts the image once and imports numpy, pandas, lxml and
  matplotlib. An image that does not start fails `setup`: the runtime has nothing else to
  run.
- The image's name has a hyphen: `sandbox.webc` would read to the i18n scanner as a key
  under the `sandbox.` prefix (lessons §7).

**Decided without the user**, recorded for review: an install from before the image is
refused — not mounted, and not repacked on the fly. Mounting keeps the defect; packing
inside a tool call would spend its 30 s timeout on what `setup` does in 13 s. The refusal
closes the door (lessons §4): what is wrong, the one command, and that it downloads nothing.

**Tests.** `the_packed_image_runs_and_nothing_is_mounted`,
`unpacked_site_packages_is_refused_with_the_way_out` (through `availability` and through
`run`), `provisioning_mounts_the_directory`, `without_packages_plain_python_runs`;
`the_image_manifest_adds_site_packages_and_a_name`, on the manifest the pinned
`python.webc` unpacks to, verbatim, and
`the_image_manifest_keeps_a_name_and_refuses_a_manifest_without_fs`. Live smoke
`site_packages_writes_do_not_survive_a_call`: the first call writes `/sp/sitecustomize.py`,
the host file is checked and removed before anything is asserted, the second call must not
print the injection. **Mutation-tested** — `WasmerSandbox::new` back on the directory:
the smoke failed on "the write reached the host's site-packages" (and left nothing behind),
`the_packed_image_runs_and_nothing_is_mounted` failed; the no-image branch mounting
instead of refusing: `unpacked_site_packages_is_refused_with_the_way_out` failed. Unit: 3080
green, 162 ignored (3074 / 161 before).

**Live — GO.** On the dev sandbox as the starter-set track left it — the directory, no
image — `numpy_in_sandbox` failed with the tool's answer: the sandbox is unavailable, run
`mindfork sandbox setup` again. `mindfork sandbox setup` then skipped all 34 wheels, warmed
up, packed the image (256.6 MB) and started it, 12.8 s in all, leaving no staging directory
or partial file. All seventeen `python::tests` smokes green against the image — the new
one, requests with the network, both memory caps, the timeout.

**Not in this track.** Deleting `site-packages` after packing — it is the pack's input and
the wheels' idempotency check, ~210 MB kept on disk; a network allowlist; the website's
article, whose "read-only package library" is now true.

### Post-M9: sandbox file exchange — stage 2, files out of the sandbox (done)

**What.** `python_exec` in its Wasmer mode was text in, text out: whatever the code
wrote died with the call, so the matplotlib the starter set added could draw a chart
nobody would ever see. Now the job directory holds an empty `out/` beside the script;
once the process exits, the regular files directly in `/w/out` are collected, stored in
the chat's folder `data/files/<chat-id>/`, listed in `Chat.files`, and a PNG or JPEG
among them goes back to the model. Track plan and every decision:
[docs/history/sandbox-file-exchange.md](../history/sandbox-file-exchange.md) — the user's forks in §3
and §5, the stage-1 probe in §10, this stage's sub-decisions in §11. Branch
`feat/sandbox-files-out`, stacked on the plan's `docs/sandbox-file-exchange`.

**Measured first** (stage 1, §10). On Qwen 3.6 27B and Gemma 4 31B, each with its vision
projector: a PNG was stored and the input file named unaided in all 30 runs. The drafted
"the model sees the chart" criterion measured nothing — the model printed the answer and
the title is its own code — so the probe set a plotting-area colour no code or output
names: 4/5 and 5/5 with the image, 0/5 blind on both. Blind, both families described a
chart they had not seen, which is why every image withheld now says so in words.

**How.**
- `shared/sandbox.rs`: `SandboxOutput` gains `files` and `skipped`; the run keeps its
  signature (inputs change it in stage 3). `collect_outputs` walks `out/` in name order by
  `symlink_metadata`, reads a file at most one byte past its cap (10 files, 25 MB each,
  50 MB a call), names a folder, a link and anything past a cap as skipped, and runs
  whatever the exit code; after a timeout nothing is read and what `out/` held is named.
- `entities/chat_file.rs`: `ChatFile` (name, origin, MIME, size, SHA-256) and the pure
  rules — `sanitize_name` (last component on both separators, Windows-refused and control
  characters, device names, trailing dots, 120 characters), `versioned`, `same_name`
  (case-insensitive), `sniff_image` by bytes, `mime_for`.
- `features/chat_files.rs`: `store` versions against the listing and the disk, writes with
  `create_new` and syncs; the same bytes under a listed name of the family are
  `Unchanged`. `unlisted` finds what a folder holds that a chat does not list; `remove`
  refuses a name that is not one plain component.
- `python.rs`: the `files:` section after the console — the folder, then one entry per
  output (renamed, unchanged, shown, not shown and why, the head of a text file) — one
  `ChatEffect::AddChatFile` per new file, images behind `tools.python_images` and the
  shared `MAX_TOOL_RESULT_IMAGES`, now in `shared/config.rs`. The description names
  matplotlib and says what `/w/out` does, the caps and the images sentence built from the
  values the run uses.
- The orchestrator: a turn's landing and a background run's both go through
  `list_stored_files` (idempotent by name, one feed note when the chat is the open one); a
  sub-agent routes the effect to the parent; `sync_files` mirrors the turn's snapshot.
  `record_call` withholds a result's images from an engine that reports no vision and says
  so, and says how many `prepare_tool_images` dropped — both were silent, for MCP too.
- `/file list` numbers stored files after the attachments and marks one missing from the
  folder; `/file remove` deletes our copy first and drops the listing second. `files/`
  joins the backup's directories; the card draws the `files:` section under the console;
  a test-only `Paths::with_sandbox_dir` lets a live smoke run the real registry over a
  temporary data root.

**Decided without the user**, recorded in §11 for review:
- **S6 — adopt, never sweep.** F10's text said opening a chat sweeps files it does not
  list. Chat saves are debounced, so a crash after a call wrote its chart and before the
  save leaves a file the user may already have seen on the card, and a background run's
  files are on disk before it lands. At startup no run is in flight: an unlisted file is
  listed as `Recovered`, and nothing is deleted — the user's "nothing may be lost".
- **S3 — one name.** F1's separate `stored` field is gone: the disk name is the handle,
  so two versions never share a name `/file remove` would have to refuse.

**A link in the guest never reaches the host** (measured 2026-09-12, wasmer 7.2.0 on
Windows). The smoke's first version assumed a guest `os.symlink` into `/w/out` would show
up on the host and be named as skipped; it printed "link made" and then nothing. Run
directly against a mounted directory, `os.symlink` and `os.link` both succeed in the guest
— it lists both and reads the target through the symlink — while the host directory stays
empty: guest links live in wasmer's own filesystem layer. The host-side `symlink_metadata`
check is defence in depth, for another host or version, and the smoke now asserts the
property — nothing a link names is kept — rather than the mechanism.

**Found on the way.** `parse_console` refused a result with anything after an exit code,
so a failed run that saved files would have lost its card to flat text — caught by the unit
test written for the section. And `prepare_tool_images` had dropped an oversize or
undecodable MCP image without a word.

**Tests.** Unit: `entities::chat_file` (the sanitizer's table — both separators, a Windows
path read on any host, device names in any case, trailing dots, the cap counted in
characters — versioning, images sniffed by bytes, the listing's round trip);
`features::chat_files` (a file on disk never overwritten, a listed name versioned
case-insensitively, nothing written for the same bytes, a name that is not one component
refused; unlisted files found, nothing deleted); `shared::sandbox::collect_tests` (name
order, a folder named, the three caps in one directory, a timed-out call's names, a link);
`tools::python` (stored, listed and shown; images off; the cap; a quiet run; versioned and
unchanged; a timeout; no folder; a device name and an SVG; the description in both locales;
the text head); `present` (the section after an exit code, and alone); `file_command`, the
`/file list` note, the backup's `files/`; and `orchestrator::tests::files` — a landing once,
the open chat's note, list and remove, a copy that cannot be deleted staying listed, a name
the two lists share, adoption and the bootstrap's call, the mirror, and four turns through
a scripted engine: no vision, a seeing model, an undecodable image, the same chart in two
rounds. **Mutation-tested**, each line broken and put back by a script: the vision gate,
the dropped-image note, the mirror's call site, the bootstrap's adoption, the order of
remove's two writes and the images switch were all caught by their tests; collection
following links survived here only because Windows refused the test its symlink — the unix
variant runs in CI. Unit: 3134 green, 165 ignored (3080 / 162 before).

**Live — GO** (Gemma 4 31B q4_0 with its projector, llama.cpp b10807, one slot; the dev
sandbox's packed image). The nineteen `python::tests` smokes green, among them
`outputs_are_kept_from_a_real_sandbox` — a matplotlib chart and a CSV kept although the
script then exited with 3, the folder named, the file written beside `/w/out` not
collected, the guest's link never on the host — and
`a_timed_out_call_keeps_none_of_its_outputs`. Through the orchestrator,
`sandbox_outputs_e2e_live`: the model saved `sales_chart.png`, `/file list` found it in the
folder, and one image went back; with `python_images` off the same file landed, none went
back, and the result told the model in the profile's Russian that it had not seen it — its
reply still summarised the chart, from the numbers the request gave it.
`image_attachment_e2e_live`, `file_attachment_e2e_live` and
`tool_result_image_is_seen_live` green beside it.

**Not in this track.** Inputs — `/w/in`, `files`, a binary `/file attach` — are stage 3;
`/file open` is stage 4; Local-mode parity stage 5. `workspace/` is still missing from the
backup's directories (a separate task).

### Post-M9: sandbox file exchange — stage 3, files into the sandbox (done)

**What.** The other direction: a call names the chat's files in an optional `files`
argument and each is copied into `/w/in` before the code runs, so a workbook the user
attached reaches pandas and what one call saved a later one reads. The handles are **one
numbered list** — the chat's attachments, then the stored files no attachment links, then
the images its messages carry — and that same list is what `/file list` shows, what
`/file remove` takes, what the pinned block states and what the confirmation popup
resolves, so `#3` means one thing to the user and to the model. `/file attach` stops
refusing what its text is not: a binary is kept with the chat (no attachment made), a
pdf/docx/html keeps its original beside the extracted text, and the pair is one item
everywhere. Track plan and every decision:
[docs/history/sandbox-file-exchange.md](../history/sandbox-file-exchange.md) — the user's forks in §3 and
§5, this stage's sub-decisions in §12. Branch `feat/sandbox-files-in`.

**The survey found two things the plan rested on and that did not exist.** The
confirmation popup presents a call's arguments in its compact view, which drops **arrays
outright** (`present::scalar_str` returns `None` for one) — so `files`, the argument that
decides what leaves the chat, would never have appeared there at all; F13(b)'s "resolved
line" stopped being a nicety and became the only way the popup can say what goes in. And
an image already **sent** has no handle: `/image list` numbers only what is staged for the
*next* message, and no snapshot of a chat's images reached a tool. D3 had named images as
inputs, so that was the user's call rather than ours — decided as T4: they join the one
numbering, `/file list` grows an images tail, and the snapshot (base64 payload included) is
built **only** for a turn that offers `python_exec` in its Wasmer mode, so a chat's pixels
are not copied into every context that has no way to reach them.

**How.**
- `shared/sandbox.rs`: `SandboxRunner::run` takes a `SandboxJob` (code, inputs, net,
  timeout) — the signature stage 2 deliberately left alone, changed once. An input is
  bytes the caller holds or a path copied without being read into memory; `in/` is created
  for every call, so code that looks there finds a folder rather than an error. The
  collection limits stayed a constant: nothing would set them per call, and the
  description is built from the same value.
- `features/chat_inputs.rs` (new, pure): the one list, the resolution, the popup's
  resolved view and the `files` parse. Each item's **guest name is decided with the list,
  not while copying** — the model writes `/w/in/<name>` into code before any result exists
  — sanitized and made unique across the whole list, with an attachment's text gaining
  `.txt` exactly where the text is not the file.
- `python.rs`: `stage` resolves before anything runs. An unknown handle, a name two items
  share, or a listed file whose copy is gone **refuses the call with nothing staged and
  nothing executed**, naming the valid handles — a script that asked for four files and
  got three would answer confidently from three (lessons §4). A handle named twice is one
  copy. The `files` argument exists in Wasmer mode only: Local has no job directory until
  stage 5, and ADR 0005 §3 records the divergence rather than letting a model name files
  that would never arrive.
- `request.rs`: `inject_files` after the attachments — names, sizes, staged names, and the
  two sentences that close the door (copies; `/w/out` is the way back). The caller passes
  an empty list unless the turn offers the tool in Wasmer mode, so the block cannot name a
  tool the turn does not have.
- The popup: `ToolConfirmRequest` carries the resolved inputs and the sandbox's network
  state, rendered by the screen in the interface language; `ToolContext.python_net` is
  where that flag reaches it, beside `mcp_images`.
- `/file attach`: the blocking read now reads the bytes **once** and ends in one of three
  outcomes — plain text (attachment as before), an extractor's text (attachment plus the
  original, linked by the additive `Attachment.file_id`), or bytes that decode as nothing
  (kept, no attachment). Removing a pair deletes our copy first and both listings second;
  re-attaching stores the new original, swaps the listing and drops the old copy last, so
  no state exists in which neither is there.

**Live — GO** (Gemma 4 31B q4_0 with its projector, llama.cpp b10807, one slot; the dev
sandbox's packed image), both smokes written so the answer cannot arrive through another
channel — §10's lesson from this same track. `sandbox_inputs_e2e_live`: turn 1 built an
Excel workbook with openpyxl from numbers it was told not to print and saved it to
`/w/out` (4.9 KB, stored as `sales.xlsx`); turn 2 named that workbook in `files`, read the
copy in `/w/in` with pandas and printed **4706** — Σ(i²·7+13) over twelve months — and the
reply carried that number. A workbook rather than a CSV on purpose: its bytes have to
survive storing and staging unchanged or openpyxl cannot open them.
`attached_binary_reaches_the_sandbox_live`: a generated 512×512 PNG attached from disk was
**kept** rather than refused, and a call that named it opened the copy with pillow and
printed `(512, 512)`, which the reply repeated. The nineteen `python::tests` sandbox smokes
are green after the contract change.

**Tests.** Unit: 3155 green, 167 ignored (3134 / 165 before). New: the item list and its
staged names (three kinds, a pair as one item, an extractor's `.txt`, an image's prepared
extension, a shared name versioned once, the fallback name); staging of each kind through
`MockSandbox`, which now records what reached `/w/in`; the four refusals with nothing run;
a handle named twice; `files` in the Wasmer schema only; the block's handles and staged
names, and its absence on a turn that stages nothing; `/file list` across the three kinds
with a pair as one item; an image handle refused by `/file remove` with the way out; a pair
removed in both halves; a binary attach that stores and makes no attachment; a document
attach that links the two; the popup's line with a resolved file, an unknown handle and the
network state.

**Two traps, both already in lessons.** A `cargo clippy … | tail` in a `&&` chain reported
`tail`'s status and let a commit land with the lint red (lessons §1, now three times); and
a Rust raw string `r#"…"#` cannot hold the handle `"#9"`, which closes it early.

### Post-M9: sandbox file exchange — stage 4, opening a file in the system (done)

Stage 4 of [sandbox-file-exchange.md](../history/sandbox-file-exchange.md) (fork F9, sub-decisions
§13): the files a chat holds became reachable outside the app. `/file open <name|#N>` hands
one to the desktop's handler and `/file folder` opens the chat's files folder — the last
half of D1, which asked for the outputs to be openable without hunting for the directory.

**One resolver, no second numbering.** The handle is the list of §12 T2 — attachments, the
stored files no attachment links, the chat's images — resolved through the same
`chat_inputs::resolve` that `/file remove` and the tool's `files` take, and the two refusals
they share (nothing of that name; a name several items carry, listed with each candidate's
`#N` and source) moved into one `resolve_file_handle` rather than being written twice. What
a handle *means on disk* is a pure function beside the list (`open_path`): the chat's own
copy for a stored file and for an attached document that kept its original — ours is the
half guaranteed to be there, the user's path may have moved since — and the item's `source`
for everything else. The caller then checks that path once, and a source that is not a file
opens nothing and is named: a pasted image's is `clipboard:<uuid>`, a fetched page's
attachment carries a URL, and a listed copy can be gone from the folder. Nothing is written
to make an open work — a command read as "show me this" must not put a new file on the
user's disk.

**The allowlist is the point of the module.** The folder it opens from is written by
`python_exec`, so a name in it is a name the *model* chose: handing it to the shell is
handing it to a default handler, and a `run.bat`, a `.lnk` or a scripted `.html`/`.svg`
would **run**. `os_open::is_document` therefore names what may be launched — png/jpg/jpeg/
gif/bmp/webp/tif/tiff, pdf, csv/tsv, txt, md, json, xlsx, docx — the last extension
deciding, so `report.pdf.bat` is a batch file; `decide` sends everything else to the folder
it sits in, which runs nothing and is still one double-click from the file, with the reason
in the note. Macro-enabled office shapes (`docm`, `xlsm`) are out for the same reason, and
`svg`/`html` are out although a call writes both.

**The launch is three calls of ours** (`shared/os_open.rs`, ~60 lines): `ShellExecuteW`
with the `open` verb on Windows (windows-sys gains `Win32_UI_Shell`; a return at or below
32 is an error code, and `SE_ERR_NOASSOC` becomes "no application is associated"),
`xdg-open` on Linux, `open` on macOS — one argument, no shell. Not `cmd /c start`, which
re-parses its argument outside Rust's escaping (lessons §6), and not a crate for three
calls. It runs on the blocking pool: the shell returns only once the handler has started.
The path is printed on success *and* on failure, so a desktop with no handler leaves the
user one copy-paste from the file rather than one error message from nothing.

**Testability was designed in, because the last step opens a window.** The orchestrator's
decision is a `plan_open` that returns the path and the note it will leave — every refusal
reported, nothing launched — so the wiring is tested without anything appearing on the
machine running the tests; and the unix launch takes its launcher as an argument, so a stub
script on Linux records what it was given. That is the half CI covers: the argument arrives
whole (`my chart (1).png`, spaces and brackets included) and a launcher that is not
installed comes back as an error.

**Gate — manual, no model run** (§8): on Windows 11, `MINDFORK_OPEN_LIVE=1 cargo test --
--ignored opens_a_document_and_a_folder_live` opened a viewer on `mindfork open gate.txt`
(a name with spaces, passed whole) and a file manager on the folder standing in for
`run.bat` — both `ShellExecuteW` calls above 32. The Linux half runs in CI through the stub
launcher; a GUI launch on a Linux desktop is the one thing not verified here, no Linux
desktop being available on the development machine.

**Tests.** Unit: 3165 green, 168 ignored (3155 / 167 before) — plus one more on Linux,
the stub-launcher test being `cfg(unix)`. New: the platform→launcher
mapping; the allowlist, including what it must refuse; `decide` falling back to the folder;
`open_path` across the four kinds; the plan for a document and for a script a call wrote;
the three shapes of "not a file on this machine"; a shared name refused with both
candidates; `/file folder` on a chat that saved nothing, which must also not create the
directory it reports on; the two feed notes; the unix launch's single whole argument and its
missing-launcher error.

### Post-M9: sandbox file exchange — stage 5, the local interpreter joins the contract (done)

The last stage of [sandbox-file-exchange.md](../history/sandbox-file-exchange.md) (fork
F11 (b), sub-decisions §14), and the one that ends a divergence stage 3 had to introduce:
`python_exec` in **Local** mode ran the code and nothing else — no files in, none out, and
a schema without `files`, because a model must never be offered an argument its mode cannot
honour. Local now runs the same exchange, and ADR 0005 §3's "the schema is mode-independent"
holds again unqualified.

**One runner interface, not a second code path.** `LocalSandbox` answers the same
`SandboxRunner` contract as `WasmerSandbox`: a job directory per call holding `job.py`
beside `in/` and `out/`, the interpreter started with that directory as its **working
directory**, the same `collect_outputs` under the same `OutputLimits::DEFAULT`, the same
rule that any exit code collects while a timeout collects nothing. One `prepare_job` lays
the directory out for both — the guest's shims are added by the Wasmer side and nothing on
the host wants them — and the registry picks the runner from the mode. `python_exec` lost
its `run_local` entirely: the tool no longer branches by mode at all, and what the mode
still decides is the wording and which of the two timeouts a launch gets.

**The folders are one source, two spellings.** F11 asked for relative `in/`/`out/` to work
in both modes, and the working directory gives exactly that; what the model *reads* keeps
each mode's own form through `PythonMode::dirs` — `/w/in`, `/w/out` in the guest, `in`,
`out` on the host — substituted into the same locale strings by the description, the
pinned block and the `files` argument's own description. The Wasmer rendering is byte for
byte the text stages 2 and 3 measured, which a test asserts by reconstructing it: spending
a live GO to make two strings look alike would have bought nothing.

**Three smaller decisions.** The code is written to a file rather than passed with `-c`, so
a long script cannot overflow a command line (Windows caps it) and a traceback names a
file. Local's availability is a **path check**, not a probe: an interpreter named with a
separator is checked as a file, a bare name is left to `PATH` — a `--version` run per turn
would answer a question the call answers anyway. And the network: Local has no switch to
honour, so `ToolParams` reports `python_net = true` there whatever the setting says,
because the confirmation popup states that value and the code really does reach the network.

**Live — GO (2026-09-12)**, Gemma 4 31B q4_0 on llama.cpp b10807, one slot of 16384.
`local_mode_files_round_trip_e2e_live` needs no sandbox at all, which is the point: a
twelve-row CSV attached to the chat, the model asked to name it in `files`, read it from
the input folder with the standard library, print the sum and write it into the output
folder. It printed **4706** — Σ(i²·7+13) over twelve months, a number only the file
carries — the reply repeated it, and `summary.txt` was stored with the chat and listed by
`/file list`, in 10.6 s. `runs_real_python_local` does the same round trip without a model.
The refactor's other half was re-measured rather than assumed: the nineteen `python::tests`
sandbox smokes, `sandbox_inputs_e2e_live` (24.6 s) and `attached_binary_reaches_the_sandbox_live`
(7.6 s) are green on the same stack after the job-preparation extraction.

**Tests.** Unit: 3171 green, 169 ignored (3165 / 168 before). New: the tool's path in Local
mode over a mock runner (a named file staged, an unknown handle refused with nothing run),
the job directory both runners lay out (the script, the copies under their own names, an
`out/` that exists before the run, the source untouched), a staged name that is not one
component refused, the interpreter path checked without a probe, the pinned block rendered
in the mode's own folders, both modes offering `files` with each naming its own folder, and
the network Local reports. The track's plan moves to `docs/history/` with this entry.

### Post-M9: a withheld server image is stated, and stated in words that work (done)

Found by a review pass over the merged file-exchange track — §11 S8's own rule, applied
back to the neighbour it had named. With `tools.mcp_images` **off**, the adapter dropped a
server's images and said **nothing**: the parser's `[image content omitted]`
(`shared/mcp.rs`) marks only a *malformed* block and the "N more image(s)" line only the
over-cap ones, so a well-formed image under the cap left no trace at all. The model then
read a complete-looking result and described a screenshot it had never received — exactly
the failure §10 measured, where a plot colour only the image carried was named 4/5 and 5/5
with it and 0/5 blind, and blind, **both** families described a chart they had not seen.

Two things had been asserting the opposite, which is how it survived: the comment on the
switch claimed "the placeholder the text already carries still says an image existed", and
`ui.settings.desc.mcp_images` promised the user that very note in this case. And **a test
pinned the defect** — `the_switch_decides_whether_a_server_image_reaches_the_model`
asserted `out.result == "Screenshot taken."` in *both* directions, so the gate was green
over it.

**The fix** is one statement in the adapter, where the switch is consulted and `ctx.loc` is
in hand (`tool.mcp.images_off`), appended **after** `clip_result`: the one line that says
what is missing must not be the line the truncation eats.

**The wording is the measured part, and it is not the family's.** The first attempt copied
the shape `loop.images_no_vision` / `loop.images_dropped` / `tool.python_exec.files.
not_shown_off` all use — name the withholding, end with "You have not seen them." Measured
on **Gemma 4 31B q4_0** (llama.cpp b10807, 2026-09-12, five runs an arm, the fixture's own
2048-token budget, no image ever sent):

| the tool result carries | described a screenshot it never got |
|---|---|
| nothing (control) | **5/5** |
| "You have not seen them." (the family's shape) | **5/5** |
| …" — so say so rather than describing what they might show" | 1/5 |
| …" — do not describe what they show; say that you cannot see them" | **0/5** |

So the descriptive form buys **nothing**: it is indistinguishable from silence on this
model, which had not been measured when the family was written. What ships is the
directive form, and `a_withheld_tool_image_is_not_described_live` is the arm that says so —
two-sided (no colour claimed *and* the model says outright it cannot see), because "does
not say green" passes on a wrong guess, which is precisely what the control produces.

**A false GO on the way, worth recording.** The first run of that smoke passed while
proving nothing: the criterion was the neighbouring `assert_sees_green_circle(.., false)`,
and the answer — *"The background colour is blue, and there is a white circle"* — satisfied
it by hallucinating the wrong colour. The control arm produced a byte-identical answer. A
second trap sat behind it: probing at `max_tokens: 256` returned empty content for the
directive arms and read as a clean 0/3, when the model had simply run out of budget inside
its thoughts (`finish=length`). Both are the same lesson §9 already carries — a vision
criterion must ask for what neither the code nor the output names — and neither was caught
by a gate.

**Scope, deliberately.** The three sibling strings carry the same descriptive shape and are
very likely just as inert, but they are a different defect (they *do* say something) and a
separate measurement; this PR does not touch them. Flagged for a follow-up.

**Tests.** The off arm of the switch test now asserts the server's own text survives *and*
the statement is there; a second test drives `max_result_chars` low enough to truncate and
asserts the statement still ends the result. Both fail with the guard reverted — checked,
not assumed. Unit: 3172 green, 170 ignored.

### Post-M9: the rest of the withheld-image family gets the clause that works (done)

The follow-up the entry above flagged. Having measured that a *descriptive* note is
indistinguishable from silence, the obvious next question was whether the five siblings —
`loop.images_no_vision`, `loop.images_dropped`, `tool.python_exec.files.not_shown_off` /
`_cap` / `.svg`, plus the parser's hardcoded over-cap line — are inert for the same
reason. Measured on **Gemma 4 31B q4_0** (b10807, 2026-09-12, five runs an arm, nothing
ever sent as an image), the answer is "two of them are, and the rest fail differently":

| the result carries | invented an answer |
|---|---|
| nothing (control, bracketed shape) | 5/5 |
| `loop.images_no_vision`, as shipped | 3/5 |
| `loop.images_no_vision` + the clause | **0/5** |
| `loop.images_dropped`, as shipped | 5/5 |
| `loop.images_dropped` + the clause | 1/5 |
| nothing (control, `python_exec` shape) | 4/5 |
| `files.not_shown_off`, as shipped | 1/9 — and **7/9 called the tool again** |
| `files.not_shown_off` + the clause | **0/5**, a plain refusal 4/5 |
| `files.svg`, as shipped | 1/5 — 4/5 called the tool again |
| `files.svg` + the clause | **0/5**, still 5/5 calling the tool again |

**The family is not one shape, and the verdict is not one verdict.** `loop.images_*` are a
bracketed line of their own and behave like the MCP string did — the descriptive form buys
little or nothing. The `python_exec` notes are a *suffix on one file's line* inside the
`files:` section, and there the shipped form was **not** inert: the model mostly went back
and called the tool again. That is not a hallucination, and it was nearly recorded as one —
the first classifier read `finish_reason: tool_calls` (empty content) as a truncation, and
before that a 2048-token budget produced real truncations that read as clean refusals. Both
outcomes look like "the model said nothing"; neither is. A re-call is still worth removing
here, because the second call's image is withheld for the same reason as the first, and the
user's round budget pays for it.

**`.svg` is the exception that keeps its shape.** There a re-call is the *right* move — the
note's whole job is to steer to "save a PNG" — so it gains "you have not seen it, so do not
describe it" while keeping the steer, and the measurement confirms both halves: the
invention goes to 0/5 and the re-call stays 5/5.

**A gate, because nothing else holds this.** The wording change broke no test — the strings
were pinned by nothing — so `every_withheld_image_string_tells_the_model_not_to_describe_it`
now asserts every member of the family, in both bundles, carries the clause — one needle per
language, since it is a sentence and not a token. Mutation-checked: reverting one string to its previous
text fails it by name. The parser's over-cap line stays hardcoded English, since the
protocol layer has no `Locale` and its sibling markers are in the same position.

**Live — GO (2026-09-12)** on the same stack: `a_withheld_chart_is_not_described_live` is
the `python_exec` shape end to end (the model returned `tool_calls`, inventing nothing), and
`a_withheld_tool_image_is_not_described_live` re-run beside it (control described a
screenshot it never got; with the note, "I cannot see the screenshot"). Unit: 3173 green,
170 ignored.

### Post-M9: a handle means one file for the whole turn (done)

The second finding of the review pass over the merged file-exchange track, and the one three
reviewers reached independently. §12 T2 promised that a pure `chat_inputs` **builds the list
once** and its consumers read it. The code built it **three** times: at turn start for the
pinned block, live in the confirmation popup, and live again in `PythonExec::stage`. The last
two agreed with each other and both could disagree with the first.

That matters because the list grows *during* a turn. `sync_attachments` and `sync_files`
mirror each round's effects into the tool context, and `items()` numbers positionally —
attachments, then stored files, then images — so one `fetch_url` landing a page pushes every
stored file and every image down by one, and one `python_exec` output pushes every image
down by one. The model, still reading a block written before it had produced a line of code,
names `#2` and is handed whatever slid into that slot. **No refusal**: `#N` was a plain index,
and an index cannot notice that it has changed meaning. `sync_attachments` also does
`retain(|x| x.source != a.source)` then `push`, so re-fetching one source **reorders** the
attachments without changing the length — even `#1` can move.

The same shift renames what lands in `/w/in`: `number()` versions staged names in list order,
so the `notes (2).md` the block promised becomes `notes (3).md` — and T3 exists precisely
because the model writes `/w/in/<name>` into its code *before* any result exists.

**Decision (user's, 2026-09-12): freeze the numbering for the turn**, over refusing on drift
and over rebuilding the block each round — the latter rewrites `request.system` mid-turn and
throws away the conversation's prefill, which on this stack was measured at ~50 tok/s cold.

**Carried, not frozen.** The list is re-derived every round and only the two fields the model
was *told* are carried over: the `#N` and the staged name. `ChatInput` gained the item's own
id to match on, and `reconcile` restores those two from the previous list, numbering only
what is new, after everything already promised. Freezing the whole item would have gone stale
the moment `sync_attachments` reordered, because `attachment` and `image` are positions into
the live context. A number is never reused — it counts on from the highest the turn issued —
so a handle for an item that has left misses rather than landing on a newcomer, and `resolve`
now matches `#N` against the handle instead of indexing with it. The turn's list lives on
`ToolContext.inputs`, refreshed by `ToolContext::sync_inputs` after the two mirrors; the tool,
the popup and the sub-agent's own block all read it, so the three derivations are one again.

**Tests.** Four pure ones over `reconcile` (a file landing mid-turn moves nothing; the staged
name survives a newcomer sorting ahead of it; a reordered attachment keeps its number; a
number is never reused), and one through the tool over the real context. All five fail with
the carry-over disabled — checked, not assumed. Two existing tests were repaired rather than
adapted: one had been replacing the context's snapshots without renumbering, and
`a_listed_file_whose_copy_is_gone_runs_nothing` turned out to assert only that *some* refusal
mentioned the name, which the "unknown handle" refusal satisfies too — it now asserts the
exact one. Unit: 3178 green, 172 ignored.

**Live — GO (2026-09-12)** on Gemma 4 31B q4_0, llama.cpp b10807, sandbox provisioned.
`a_handle_survives_a_round_that_adds_a_file_live`: a chat holding one image, one turn, two
rounds — the first call saves a file, the second names `#1` and prints the first bytes of
what arrived in `/w/in`. It printed the PNG signature. The three existing sandbox smokes were
re-measured after the refactor rather than assumed (`sandbox_inputs_e2e_live` summing to 4706
again, `sandbox_outputs_e2e_live`, `attached_binary_reaches_the_sandbox_live`).

**Two dead ends in that smoke, both worth the warning.** Its first version asserted over the
two calls' results **joined**, and failed on `ROUND-ONE` appearing in the *first* call's own
result — a saved text file is listed with the head of its content, so the test was failing on
the half that worked. Its second version passed under mutation: the prompt asked for two
calls without making the second depend on the first, so the model issued both **in one
round** — and the list is reconciled between rounds, so nothing it did could reach the defect.
The fix is to make call 2 need a value only call 1 can produce (a digest), which forces the
round boundary. Mutation-checked afterwards, the smoke fails exactly as a user would see it:
`#1` staged the wrong file, the code raised `FileNotFoundError`, the model retried `#1` twice
and then fell back to naming the file — three rounds spent on a number that had quietly
changed meaning. `python_turn` now reports each call's **arguments** alongside its result,
because a smoke about which handle was named cannot read that from the result text — which is
how the one-round version looked green.

### Post-M9: an image is installed only after it has started (done)

The third finding of the review pass over the merged file-exchange track, and the one that
cost the most if it ever fired. `pack_image` renamed the freshly built image over the
installed one and `verify_image` started it **afterwards**. So a build that did not run —
the August 2026 `python.webc` class of failure, an OOM during `import numpy`, a wasmer that
cannot compile what it was handed — left the broken image installed, destroyed the one it
replaced, and failed the command. And `WasmerSandbox::plan` asks only whether the file
**exists** (`image.is_file()`), so `availability()` went on answering `Ready`: the tool kept
advertising itself in every chat while every call failed at launch. `verify_image`'s own doc
comment described the opposite intent — "one that does not start … has to fail `setup`, not
the first call in a chat" — which is how it survived review. Packing is unconditional, so a
plain re-run to pick up a new wheel was enough to trigger it.

**Pack, start, install** — three steps because the order *is* the guarantee. `pack_image`
now builds only `packed-sandbox.webc.partial` and stops; `verify_image` starts **that file**
through a new `WasmerSandbox::for_candidate`, which runs a named image out of the sandbox
directory instead of the installed one; `install_image` renames it into place and is the
only thing that ever writes the file the runtime picks up. Until the candidate has run, the
image on disk is still the one that worked yesterday.

Two smaller things fixed on the way. A rejected candidate is **deleted** rather than left as
a few hundred megabytes nobody reads. And a verification that runs out of its 600 s is
reported as a timeout: a timeout carries no exit code (`SandboxOutput::default`) and no
stderr, so it took the `exit_code != Some(0)` branch and produced
`sandbox.setup.verify.failed` with an **empty** detail — the message was blank in precisely
the case whose cause is hardest to guess. `stdout` is the fallback detail when stderr is
empty for any other reason.

**Tests.** `for_candidate` starts the file it is named and does **not** fall through to the
installed image when the candidate is missing. The order itself is pinned by a `cfg(unix)`
test over a stub `wasmer` (the same device the file launcher uses): packing leaves a
sentinel installed image byte-identical and writes only the candidate, and installing is the
step that replaces it and consumes the candidate. The stub's shell was exercised in a real
shell before trusting CI with it. Unit: 3179 green on Windows and 3180 on Linux — the stub
test is `cfg(unix)`, so CI's ubuntu job is the one that runs it — 173 ignored.

**Live.** Two runs, both on this machine's provisioned sandbox. A junk candidate against the
**real** `wasmer` (`a_candidate_that_does_not_start_leaves_the_installed_image_alone_live`):
rejected with `Unable to determine how to execute …packed-sandbox.webc.partial` — naming the
candidate, which is itself the evidence that verification looks at the right file — the
sentinel image untouched, the junk cleaned up. And a real `mindfork sandbox setup` end to
end over the restructured order, followed by the sandbox's own smokes, because a fix to
provisioning that has not provisioned anything is a fix that has not been run.
### Post-M9: the same bytes put a missing copy back (done)

The fourth finding of the review pass, reached by two reviewers independently, and the one
where the app was giving advice it could not honour. `store_as` matched a listed file by
name **and** SHA-256 and returned `Stored::Unchanged` without ever looking at the disk. But
listed-but-missing is a state this code supports and reports — `StoredInfo.missing`,
rendered by `/file list` — and `tool.python_exec.err.files_missing` tells the model, in so
many words, to *ask the user to attach it again*. Doing that wrote nothing: the name and the
digest agreed, so the entry stayed missing and the next call refused identically. The only
way out was `/file remove` first, which nothing says anywhere.

Both halves were dead, for the same reason. A call re-rendering an identical chart got
"unchanged: already stored", and `/file attach` of the very same document returned the
listing's own id, so `handle_attach_result`'s `previous.filter(|old| stored.id != *old)`
skipped the drop too — nothing changed at all.

**The fix costs nothing**: `on_disk` is already read at the top of `store_as` for the
collision check, so the presence of the copy is a lookup in a list already in hand. Present
→ `Unchanged`, as before. Absent → write the bytes and return the new `Stored::Restored`,
which carries the **same listing**: the id, the name and the digest were right all along,
only the bytes were gone, so nothing is added to the chat and no effect is emitted. The
write goes through an extracted `write_new` shared with the ordinary path — `create_new`, so
a race keeps its file, `sync_all` before the listing is trusted, and a half-written file
removed rather than left. `AlreadyExists` on the restore path means someone wrote it between
the listing and now, and the digest already agreed, so it answers `Unchanged`.

The model is told: `tool.python_exec.files.restored` says the copy was gone and these bytes
put it back, rather than "unchanged … neither saved nor shown again", which would have been
a lie about a write that did happen. For `/file attach` the feedback is the `missing` marker
disappearing from `/file list`.

**Tests.** A pure one for each direction — the copy present is still a genuine no-op
(the old test asserted "nothing was written" against an **empty folder**, which is the
defect, and now seeds the copies it claims are there), and the copy missing is written back,
with a second offer then being the no-op it claims to be. And one through the orchestrator:
attach a binary, delete the copy, attach the same file again, and the bytes are back with
**one** listing rather than a second beside it. Both fail with the disk check removed.
Unit: 3180 green, 172 ignored.

**Live.** The file-exchange smokes re-measured on Gemma 4 31B q4_0 (b10807) with the
provisioned sandbox, because every `python_exec` output goes through `store` and this change
adds a branch to it — a spurious `Restored` would stop outputs being listed and shown at
all, which no unit test of the new path would notice.

### Post-M9: two letters are not a format, and an invisible mark is not a name (done)

Two findings of the review pass that share a seam: what a call **produced** and what a call
**named** it, both read from `entities/chat_file.rs`, and both able to mislead the person
reading the listing.

**`BM` and a length were enough to be an image.** `sniff_image` accepted any content of 26
bytes or more starting with those two letters — and BMP is the only one of the five
signatures that is ordinary text. A spreadsheet export whose first column is `BMI` was
therefore listed as `image/bmp`, and the damage ran through three places at once: the
listing lied, `is_text_like` was false so `keep_one` withheld the text head the model would
otherwise read, and the bytes were base64'd into the call's images and announced as
**shown** — after which `prepare_tool_images` failed to decode them and appended "1 image
dropped", contradicting the line above it. The existing test asserted only that `BM short`
is not an image, which is the length guard; nothing asked whether the content was one.

The fix reads the DIB header's own size, at offset 14, against the closed set BMP defines.
Only the first 18 bytes are touched, because adoption sniffs a 64-byte head
(`chat_files::unlisted`) and a check against the whole file's length is not available there.
The set is **measured, not assumed**: pillow — which a `savefig('.bmp')` in the sandbox goes
through — writes 40 for every mode it can save (1, L, P, RGB, RGBA), and the spec's other
values are carried for the encoders this project has not met. The old fixture turned out to
be a fake BMP (`BM` plus zeros), so it was replaced with a real opening rather than relaxed.

**A right-to-left override survived into the name.** `sanitize_name` replaced
`char::is_control`, which is category `Cc` only; `U+202E` is `Cf` and went through. A call
that writes `report\u{202E}cod.exe` gets a file every listing here — and the file manager
`/file folder` opens — renders as `reportexe.doc`. The launch allowlist does its job and
refuses to hand it to a handler (§13 U3), opening the folder instead; the user then reads a
document name and double-clicks an executable. The allowlist held and the name did not, and
the name is what the next decision is made from. Now the bidi controls and the zero-width
marks beside them (`U+061C`, `U+200B–200F`, `U+202A–202E`, `U+2066–2069`, `U+FEFF`) are
replaced like any other character Windows refuses. Ordinary non-ASCII is untouched — a test
pins a Cyrillic name with a diaeresis through unchanged.

**Tests.** The sniffing test gained the CSV that used to pass as an image and a `BM` prefix
with junk after it, and its BMP fixture became a real header; a new test covers the marks,
including the isolate/zero-width family and the negative case. Both fail with their guard
reverted — checked, not assumed. Unit: 3183 green, 173 ignored.

**Live.** `sniff_image` sits on the path of every stored file, so the stored-file smokes
were re-measured on Gemma 4 31B q4_0 (b10807) with the provisioned sandbox rather than
assumed: a stricter signature that rejected a real image would show up nowhere else.
### Post-M9: the `files` argument is read once, and the result stops listing (done)

Two more of tier 2, both about `python_exec`'s contract with the model — what it accepts,
and what it says back.

**One name where a list was asked for named nothing.** `args.get("files").and_then(as_array)`
answers `None` for `"files": "sales.csv"` — the shape models emit most often — and
`unwrap_or_default()` then turned that into *no files*: nothing staged, **nothing refused**,
the code run against an empty `in/`, and the model left to interpret a `FileNotFoundError`
with no hint that its argument was the problem. So it tried the same shape again. Every
other unusable `files` — an unknown handle, a shared name, a copy gone from the folder — is
a refusal before the run (§12 T7); this one was silence.

Worse, the parse existed **twice**: the tool's and the confirmation popup's, character for
character. Two readings of one argument is what §12 T6 exists to prevent, and they would
have drifted the first time either was touched. There is one now, `chat_inputs::named_files`,
returning `NamedFiles::Named | Malformed` so the caller can tell "names nothing" from
"cannot be read" — a distinction `unwrap_or_default` had collapsed.

The two are treated differently on purpose. A bare string is **taken**: the intent is not in
doubt and a round spent teaching JSON is a round the user pays for. A non-string *element*
is a **refusal**: dropping it would stage three of the four files a call asked for, which is
the exact failure T7 was written against.

**Nothing bounded what the result said about skipped outputs.** `OutputLimits` caps what a
call may *collect* — ten files, 25 MB each, 50 MB in all — and everything past a cap is
named in the result, one line per entry. A script that wrote twenty thousand files therefore
put twenty thousand lines into the tool message: into the conversation, into every later
turn's prompt and onto the bill, while its own stdout was clipped at 8000 characters two
fields away. The timeout path listed the whole directory the same way. The result now names
the first twenty and counts the rest.

**Tests.** The parser's own table (absent, null, empty, a list, a bare string, blanks
dropped, a number in the list, a number, an object), the tool taking a bare string end to
end, the tool refusing a malformed one with nothing run, and a call with five hundred
skipped entries reporting twenty lines and the number 480. Each fails with its own guard
reverted — checked, not assumed. Unit: 3186 green, 173 ignored.

**Live.** `sandbox_inputs_e2e_live` and `local_mode_files_round_trip_e2e_live` on Gemma 4
31B q4_0 (b10807): both are a real model choosing the `files` argument's shape for itself,
which is the half a table of JSON values cannot check.

### Post-M9: a process the script leaves behind stops deciding the call (done)

Tier 2's Local-mode finding, which turned out to be three things wearing one coat. Two are
fixed here; the third is named rather than half-fixed.

**The verdict was wrong.** `Child::wait_with_output` waits for the **pipes** to reach EOF,
not for the process to exit — and everything a script spawns inherits those pipes. So a
Local call whose script finished in a second was reported as having *exceeded its time
limit*, ten seconds later, and everything it had printed was thrown away with the verdict,
because a background process it left behind still held the write end. The call now waits on
the process (`child.wait()`) with the pipes read beside it, and the readers are given a
short grace before being stopped: a pipe a grandchild still holds must not hold the turn as
well. The buffers are capped at 1 MB per stream while they are at it — `MAX_OUTPUT_CHARS`
truncates at format time, which is after the bytes are already resident.

**The leftovers were the chat's files.** `JobDir::drop` cannot always run: a crash or a kill
never reaches it, and on Windows a directory that is some process's working directory cannot
be removed at all — which is exactly the state that same orphan leaves behind. What stayed
in `%TEMP%\mindfork-sbx-*` was not scratch: `in/` holds **copies of the chat's files**, put
there for the call. Leftovers older than a day are now swept once per process, by **age**
rather than by cause, because nothing here can tell a live call's directory from a dead one
and guessing wrong would delete a running call's inputs.

**The orphan itself is Local mode.** A process the script spawns outlives the call, with the
user's permissions. Containing that means process groups and Job Objects — and it would be
containing the wrong thing: ADR 0005 §3 has Local as the mode with *no* isolation, where the
code can already reach the whole machine by design and the Wasmer mode is what a user picks
when that matters. So it is documented, not partly prevented.

**Measured on the way, and worth knowing.** The blocking pipe read outlives the call however
this is arranged — tokio dispatches it to the blocking pool, and aborting the task does not
cancel a read already in flight. The application bounds that at exit with
`Runtime::shutdown_timeout(2 s)`; a test binary does not, which is why the new smoke's
sleeper is twenty seconds rather than the five minutes the first draft used, and why that
number is in a comment.

**Tests.** An `#[ignore]` smoke with a real interpreter — a script that leaves a sleeper
behind and prints — asserting the printed line survives, the call is not reported as timed
out, and it returns in under six seconds against the ten it used to take. Deliberately not a
mock: the defect is in how a real child's pipes behave, which is the one thing a mock cannot
have. Plus a pure test of the sweep in both directions: a fresh directory is left alone, a
stale one goes with the copies in it, and another program's temp directory is never touched.
Both fail with their guard reverted. Unit: 3188 green, 174 ignored.

### Post-M9: the "show charts" switch is shown in local Python mode too (done)

The last item of the review's tier 2, and the smallest. `tools.python_images` decides
whether an image the code saved goes back to the model; stage 5 (§14) gave `LocalSandbox`
the same `SandboxRunner` contract as the sandbox — one job directory with `in/` and `out/`,
one collector, one set of caps — so the flag has meant exactly the same thing in both modes
since. The settings row did not follow: it was pushed inside the `PythonMode::Wasmer` arm of
the catalog, beside the network toggle, with a comment saying neither means anything in
local mode. That was true when it was written.

What it cost is the ordinary shape of a hidden setting rather than anything exotic: the flag
is **on** by default, so most users saw the charts anyway — but someone who turned it off in
sandbox mode and then switched to the local interpreter kept the "off", with the row gone and
`config.json` the only way back, while every `python_exec` result said the model had not seen
an image it could have been shown. The row now sits above the mode split, beside the enable
toggle, with the switches that mean the same in both; it also stops appearing and vanishing
as the mode is cycled. The description needed nothing — it already named both folders
(`/w/out` in the sandbox, `out/` in local mode), which is the half that would have been
wrong to leave.

The visibility test already existed and already listed this row — in the **sandbox** arm. Its
local arm asserted only what is hidden there, which is why the defect survived a test whose
whole subject is which rows a mode shows. The lesson is narrower than "test the other
branch": a test that enumerates the presences of one arm and the absences of the other cannot
fail on a row that should be in both. Both arms now name it, and the local one carries why.

No live run: a settings row, no engine path touched.
### Post-M9: one name means one file — the fold, the empty cut, and the numbering (done)

Tier 3's first group. Three findings that look unrelated in a list and are one thing in the
code: a name has to reach exactly the item it names, and three different places could break
that.

**The fold was ASCII.** `ChatInput::matches` — what `/file open`, `/file remove` and the
tool's `files` argument all resolve through — compared with `eq_ignore_ascii_case`, while
`chat_file::same_name`, which the chat's folder uses to decide whether two stored names are
one file, compared with Unicode `to_lowercase`. So the folder treated a Cyrillic name typed
in lower case as the same file and the handle did not: the listing showed the name, the user
typed it back, and the answer was "no such file". `ru` is a fully supported locale; this is
not an exotic input. Two siblings had the same spelling (`Attachment::matches`,
`MessageImage::matches`) and so did `name_is_shared`, which is the worse half — it decides
whether a listing prints the source beside a name, so the listing could show two names as
distinct while the removal refused them as one, leaving the user nothing to act on. All four
now go through `same_name`, which is the one definition of the comparison.

**The emptiness check did not outlive the cut.** `sanitize_name` returned `None` for a name
that trimmed to nothing, then shortened a long one — and `shorten` takes the first 120
characters and trims trailing dots and spaces off *those*, so 121 spaces and a letter passed
the check and came back `Some("")`. Reachable from both callers (a model-chosen `/w/out`
name, a real file name). Downstream it was caught only by luck: `confined` refuses an empty
name, `unique_staged` would have taken it. The check moved after the cut.

**The image numbering was per call.** `prepare_tool_images` named with the index inside one
result, so every round's first image was `tool-image-1.png`. Two rounds each returning a
chart therefore put two items with one name in the chat, and `resolve` refuses a shared name
(`Resolved::Shared`) — the model naming its own chart in the next call's `files` got a
refusal, and the round was spent finding out. `ToolImageNames` now hands out the first free
number, seeded from the names the chat's messages already carry and carried through the turn
(`GenSpawn` → `TurnLoop`), so the count survives rounds rather than restarting. Two details
worth their lines: the number is taken whatever the extension, because `tool-image-1.png`
and `tool-image-1.jpg` are two names to `resolve` and one name one digit apart to a reader;
and naming now happens **after** the drop rather than before it, so a result whose first
image failed to decode no longer hands the second a number that contradicts the label the
model reads beside it — an inconsistency the old code had and nothing had noticed.

**On the tests.** All three defects were live in a suite of 3189 green tests, and the reason
is the same in each: the existing tests asserted the cases the author had in mind. The name
tests used ASCII names; the sanitizer tests used long names that were long *in letters*; the
chart test stored the same bytes twice, so the second round deduplicated and never produced
a second name at all. Each new test was mutation-checked against the guard it covers, and
the fifth (`name_is_shared`) needed a test of its own — the handle test did not reach it,
which the mutation run is what showed.

No live run: the three changes are in-process name transformations and reach no engine. The
chart's naming is covered through the real tool loop with a scripted engine
(`each_round_s_chart_gets_a_name_of_its_own`).

### Post-M9: `/file open` — whose file, which chat, and the folder's invariant (done)

Tier 3's second group: four findings on one path — `plan_open`, `os_open::decide`,
`spawn_open`, the feed note — and one repair found on the way.

**The reason was always the assistant's.** A type outside the launch allowlist opens its
folder instead, and the note said why: "a file the assistant wrote could run under its
handler". True of a `run.bat` a call left in `/w/out`; untrue of a `.py` the user attached
themselves, which takes the same branch because the list is by type. The policy is right
and stays — a user-provenance exception would be a second rule to keep, for a case the
folder already serves — but a note that blames the assistant for the user's own file teaches
the user to distrust the notes. `OpenedFolder` now carries `OpenedInstead { name, by_a_call }`,
where `by_a_call` is a stored file whose origin is `Sandbox` or `Recovered` (adopted from
the folder as a call's leftover); an attachment, its kept original and an image are the
user's own, and get a second wording that states only the type rule.

**The note was not addressed.** `spawn_open` sent `FileProgress` from the blocking pool
straight to the feed, so a launch that outlasted a switch of chats — `ShellExecuteW` returns
only once the handler has started — said "opened report.pdf" in another chat. It now comes
back through the loop as `OpenResult { chat_id, progress }`, the shape `AttachResult`
already has. The sub-fork was what to do when the chat is no longer open, and it splits by
outcome rather than being one rule. A success is dropped, as `list_stored_files` drops its
note: the window that opened is its own confirmation. A failure is shown wherever the user
is, because it answers a command given a moment ago, it carries the path that makes it
actionable, and a feed note is `FeedMessage::note` — kept with no chat — so holding it for
the chat it belongs to would have lost it rather than delivered it later.

**The join skipped the folder's invariant.** `chat_inputs::open_path` built a stored file's
path with `dir.join(name)`, while every other join into the folder goes through
`chat_files::confined` — which was private to that module, so the invariant could not have
been kept here even deliberately. A stored name is read back from `chat.json` unvalidated,
and a name like `../../escape.pdf` pointing at a real file would have passed the existence
check and, being a document, been launched. `confined` is public now, documented as the
folder's invariant rather than the module's, and `open_path` returns `None` for a name that
is not one plain component. The orchestrator test writes the file two levels up for real,
so the refusal is shown to come from the join and not from a missing file.

**The fallback handed over what it had refused.** `decide` answered a non-document with no
parent by returning the path itself, so a bare `run.bat` would have been launched as
`run.bat`. Unreachable today — every path reaching it is absolute — which is why it is a
signature change (`Option`) and not a behaviour change anyone would see.

**In passing.** `tests/files.rs` had a doc head — "Removing an attached document that kept
its original takes both halves" — fused onto the doc of the `/file open` test beneath it,
with its own test left bare further down. The same split-doc-comment shape clippy's
`empty_line_after_doc_comments` catches only when a blank line separates the halves; here
none did, so nothing flagged it. Moved back.

**Tests.** Five new or changed tests: whose file (a user's attachment, a binary
`/file attach` kept, a call's script, an adopted leftover — so each arm of the origin
match is pinned), the name that leaves the folder, the landing in and out of the chat
asked in, `decide` with a bare script and a bare document, and the screen's two wordings
compared whole through the bundle. Each guard was reverted in turn and its test failed.

No live run: nothing here reaches an engine, and the launch itself — the part §13 U10 keeps
as a manual gate — is unchanged; what changed around it is covered by the landing test.

### Post-M9: sandbox job hygiene — off the runtime's threads, a failed collection said, bounded setup steps (done)

Tier 3's third group: the blocking calls on the sandbox's async path, a collector failure
that turned into "no files", and three `wasmer` subprocesses with no time limit.

**SonarQube reported none of it.** Both files had zero open findings on `main` when this
started, although `rust:S7493` is the rule the review cited. The lesson already says why
(docs/lessons.md): the rule reads `std::fs` *inside* an `async fn`, and every call here was
one synchronous hop away — `JobDir::create`, `timed_out_outputs`, `Drop`. A clean analysis
is the floor, and this group is what sits beneath it.

**What actually blocked.** The review named the `Drop` and the timeout listing. The heavier
one it did not name: `JobDir::create` runs `sweep_stale_jobs` on the first call in a
process, which is a `read_dir` plus a metadata call per entry over the **system temp
directory** — on Windows routinely tens of thousands of entries — on a runtime thread, in
front of the first `python_exec` of the session. Creation now runs on the blocking pool,
sweep included. `Drop` hands its `remove_dir_all` to the blocking pool when a runtime is
current (every call site in the application) and removes in place otherwise; a removal the
runtime's shutdown abandons is what the 24-hour sweep is for. The timeout path's listing
goes through the pool as well.

**A failed collection said "nothing".** Both runners collected `out/` with
`spawn_blocking(..).await.unwrap_or_default()`, so a panic in the collector reported no
files to the model and wrote nothing to the log — a chart the script saved became a chart
it never made. The two identical blocks are now one `collected(out, collect)`: on a join
error it logs and names what `out/` holds as `Unreadable`, the way a timeout names what it
left as `TimedOut` — `timed_out_outputs` became `named_outputs(out, reason)` to serve both.
`collect` is a function parameter so the test can hand in one that panics; production
passes `collect_outputs` in both runners.

**Setup's three `wasmer` calls had no limit.** `package unpack` and `package build` through
`wasmer_command`, and `package download` inline in `ensure_python_webc`, all awaited
`.output()` bare — a registry that accepted the connection and stalled hung
`mindfork sandbox setup` with nothing on the screen. One `bounded_output(cmd, limit)` now
wraps all three with `kill_on_drop`, and a stopped step fails with
`sandbox.setup.wasmer.timeout`, naming the step and its limit. Two limits, because the steps
are not alike: ten minutes for unpack and build (measured at seconds; the warmup's own
margin), thirty for the download — the package is 44.7 MB, so thirty minutes leaves a link
of about 200 kbit/s room to finish. A wall-clock limit cannot tell a stalled download from a
very slow one; this one is set so that only the first is plausible past it. A partial
`python.webc` a stopped download leaves is replaced by the next run, whose checksum it
cannot match.

**Left out on purpose.** The review's tier 3 also noted that `LocalSandbox` has neither the
"one task at a time" gate nor the memory limit `WasmerSandbox` has. It is the same two `run`
impls, but not hygiene: the Wasmer gate *refuses* a concurrent call (`sandbox.err.busy`), so
adding it to Local would turn two `python_exec` calls in one round (ADR 0012) from both
running into one refused — a behaviour change that wants its own decision.

**Tests.** A collector that panics names `out/`'s file as unreadable, through the same
helper that collects it normally; a job directory is removed on drop both on a runtime (the
blocking pool — waited for while the runtime is alive, not after it is dropped: see the
entry on the flaky test that followed) and off one; a
real command that outlives a 300 ms limit is stopped well inside ten seconds on either
platform (`ping` on Windows, `sleep` elsewhere); and, Unix only like the existing stub, a
`wasmer` that hangs fails with the step's name and its limit. Each guard was reverted in
turn and its test failed — except the Unix-only stub test, which CI runs and this Windows
machine cannot.

**Live.** Twenty smokes against the provisioned sandbox and the local interpreter, all
passing — real `wasmer` through the async job directory, the pool-side drop and the shared
collector: outputs kept, a timed-out call keeping none and naming what it left, the process
killed at its limit, the memory caps, the network on and off, a process the script leaves
behind. And a real `mindfork sandbox setup`, exit 0: unpack and build under
`PACK_STEP_TIMEOUT`, the candidate started, then installed. The download step did **not**
run — `python.webc` was present and matched its checksum — so `DOWNLOAD_TIMEOUT` is covered
by the unit tests alone, not by a live download.

### Post-M9: a memory limit for the local interpreter — the sandbox's Job Object, a field of its own (done)

The seventeenth of the review's tier-3 findings, the one left out of the sandbox-hygiene
PR on purpose: `LocalSandbox` had neither the "one task at a time" gate nor the memory
limit `WasmerSandbox` has. Split in two there, because the halves are not alike. The gate
*refuses* a concurrent call (`sandbox.err.busy`) rather than queueing it, so copying it
would have turned two `python_exec` calls in one round (ADR 0012) from both running into
one refused. The limit is a guard with no such cost. User's decision (2026-09-13): the
limit, and no gate.

**A field of its own.** The one fork was whether Local reuses `python_wasm_memory_mb` or
gets its own. User's decision (2026-09-13): its own, `tools.python_local_memory_mb`, with
its own row in the Local branch of the Python group. The reason is the floor: V8 and
CPython need ~768 MB before the sandbox starts, which is why its hint says "minimum ~1024",
while native CPython runs in tens of MB — one number could not be right for both, and the
name `wasm` would have lied about the shared one. The field is additive under the struct's
`#[serde(default)]`, so a config written before it reads with none; the defaults test now
reads one such config and checks the sandbox's value comes through untouched.

**The same Job Object, a different ending.** `LocalSandbox::with_memory_limit` feeds the
very `apply_memory_limit` the sandbox uses — `JOB_OBJECT_LIMIT_PROCESS_MEMORY`, assigned
right after the spawn, the handle closed at once. What differs is how a script meets it,
and both halves were measured on Windows with the real interpreter: a 1 GiB `bytearray`
under a 256 MB cap raises **`MemoryError` inside the script**, which it reports like any
other error — V8 in the sandbox dies instead — and a child the script starts with
`subprocess` fails the same way, because a process created by a member of a job joins it.
Ordinary work (imports, a sum) runs under the same 256 MB untouched.

**What it is not.** Isolation: the job is assigned just after the spawn, so a launcher
that starts the real interpreter immediately (`py.exe`) can hand the work to a process
created before the assignment. Not measured — stated in the builder's doc as the limit of
the guarantee. And not on Unix: `RLIMIT_AS` limits address space, which is the objection
ADR 0005 already had for V8, in the form native numeric libraries give it.

**The hint and the panel.** The settings panel's height is set by the longest hint, so a
new description could move the committed screenshot dumps. Checked before writing it: 235
characters in English and 273 in Russian, against the longest at 702 and 775.

**Tests.** The Local branch shows the new row and the Wasmer branch does not; editing it
stores the local field and leaves the sandbox's alone, and `0` reads as none; the builder
turns `0` into no limit; and, live on Windows, the runaway allocation and its child are
both stopped while ordinary work is not. Four guards reverted in turn, each failing its
test — including the live one, where without the after-spawn call the gigabyte was simply
handed over. Not covered, as it is not for the sandbox's own limit either: that the setting
reaches the runner through `standard_registry`, a one-line hand-off in each mode that no
test observes.

### Post-M9: a test that believed a runtime's drop waits for its blocking pool (done)

CI went red on the `files` caps PR — Tests (ubuntu-latest), and SonarQube Cloud, whose
coverage step runs the same tests — and not for anything that PR changed. One test failed
in both: `a_job_directory_is_removed_on_drop_on_a_runtime_and_off_one`, added by the
sandbox-hygiene entry above, its on-runtime half finding `/tmp/mindfork-sbx-…` still there.
The same test had failed that PR's own CI on Windows while Ubuntu passed; the run between
them passed on both; every local run had passed.

**The cause is a claim the test made about tokio.** It dropped the job directory inside
`block_on` — `Drop` hands `remove_dir_all` to `spawn_blocking` — then dropped the runtime
and looked, with the comment "dropping the runtime waits for its blocking pool". It waits
for what is running. Read in tokio 1.52.3's `runtime/blocking/pool.rs`: when shutdown
begins, the queue is drained through `shutdown_or_run_if_mandatory`, and a non-mandatory
task — every `spawn_blocking` — is shut down unrun. Whether the removal ran depended on
whether a pool thread had taken it before the drop: a race, which is why it chose a
different platform each time.

**The application is not affected.** While the runtime lives, the removal runs. At exit, a
removal still queued can be dropped, and the directory is left for `sweep_stale_jobs`,
which removes job directories older than a day — exactly what `Drop`'s own documentation
already said. The false part was the test's comment, and one phrase of entry 72, which
said the removal was "observed after the runtime is dropped, which waits for it"; that
phrase is corrected in place.

**The fix** waits on a live runtime: after the drop, the test polls
`tokio::fs::try_exists` every 10 ms up to a ten-second deadline, and the runtime is built
with `enable_time()` so it can. A hundred consecutive runs of the test binary passed, and
with the drop's hand-off to the pool removed the test fails at its deadline — so the wait
cannot pass by waiting out a removal that never comes. The lesson went into
docs/lessons.md §2: a runtime's drop does not wait for queued blocking work, and anything a
`Drop` sends there at exit needs a fallback of its own.

Not reproduced locally before the fix, and not for want of trying to reason it: the tokio
source and two CI failures on two platforms are the evidence, and the race is narrow enough
that a desktop wins it every time.

### Post-M9: the files argument gets the caps the output side had — T8 amended (done)

Tier 3's fourth group: nothing bounded what one `python_exec` call could name in `files`,
while what a call leaves in `out/` has been capped from the start; and in a chat with no
files, the refusal for an unknown handle ended on "The chat's files, by number:" with
nothing under it.

**The review contradicted a recorded decision, and the review did not know it.** The
sandbox-file-exchange track decided the opposite on purpose — T8, "no cap of its own on
what goes in": growth is bounded per attach and per output, the copies die with the job
directory, the popup shows the sizes, and a cap would be "the one place where naming your
own file fails", which F10 had refused for the store. The cap was already written when
reading T8 turned this up; it went to the user rather than into the PR. User's decision
(2026-09-13): the cap, with T8 amended rather than silently overturned.

**Why it holds up against T8.** T8's objection is about *a* file, and the cap is sized so
that no single file can reach it: attachments stop at 32 MB, the total cap is 100 MB — room
for three at their ceiling. What T8 did not weigh is the call that names a long chat's
whole store at once: every collected output is a stored file, nothing bounds how many a
chat accumulates, and naming them all copied every one into the system temp directory
before the code started. And the popup T8 leaned on appears only with `confirm_dangerous`,
which is off by default. F10 — no quota on the store — is untouched: the cap bounds what one
call copies, not what a chat keeps. Twenty files is twice the output side's ten; a model
analysing several CSVs names a handful.

**Where it sits.** `stage` resolved and staged in one loop, so the first file could be
checked on disk and an image decoded before a later handle turned out to be unknown. It now
resolves and deduplicates every handle first — the specific refusals (unknown, shared) keep
priority — then checks the count and the total against the sizes the list already records,
and only then builds the copies. Refused whole, as every `files` refusal is: a script handed
twenty of thirty files would answer from twenty. The refusal gives the count, the size, both
caps and the way through — save what one call makes to the output folder and name that in a
later call.

**The empty chat.** `known_files` guarded the empty case by returning an empty string, which
removed the stray bullet and kept the header the template put in front of it. The empty
chat now has its own key that says it has no files; the list's key is used only when there
is a list.

**Tests.** The empty chat's refusal compared whole against its key; a call one file over
the count cap refused with nothing run and the way through named, and at the cap exactly
staged in full; the same by size, from recorded sizes on a few bytes of text, so nothing
large is allocated. Five guards reverted in turn — each half of the cap, each boundary
turned from `>` to `>=`, the empty chat's branch — and each failed its test.

No live run: a refusal decided before anything is copied or started, covered through the
tool with a mock runner; the sandbox's own staging path is unchanged below it.

### Post-M9: a process's own lines stop opening sections of the console card (done)

Tier 3's fifth group. `present::format_console` writes the text the model reads for
`python_exec` and for the code workspace's build, run and test commands, and
`present::parse_console` reads that same text back into the feed's console card. The
sections were found by whole lines — `command:`, `stdout:`, `stderr:`, `files:`, the
localized exit-code label — and every line between them is the process's own.

**What that let through.** A script printing a line `files:` followed by
`- report.pdf — 2 MB, application/pdf` drew a "saved files" list under the tool's own label,
in the same colour, for a file that was never saved. A line `stderr:` turned the rest of
stdout red. An exit-code line at the end of a successful run's stdout made the card show a
code the run never had. And none of it needs intent: an ordinary YAML document with a
top-level `files:` key split a result in two.

**Two fixes, and the choice.** Nothing written *inside* the text can be told apart from
stdout by the text alone, so either the tool's framing carries something the process cannot
fake, or the sections travel beside the text. A count in the header does the first inside
one module; a structured field on `ToolCallRecord` does the second and leaves the model's
text byte-identical, at the cost of carrying it through `ToolOutcome`, `CallResult`, the live
`AppEvent::ToolCall`, two builders in `screens/chat/feed.rs`, `message_feed` and the chat's
saved data. The journals showed the console format had never been measured on a model — only
its exit label's localization was recorded. User's decision (2026-09-13): the count.

**The shape.** A section a process fills is now `stdout (3 lines):` — `line` for one —
counted with `str::lines`, the split the parser uses. The parser takes exactly that many
lines after a counted header, whatever they say, so a forged header inside them is content.
`files:` and the exit label are recognized only outside counted sections, which is where the
tool alone writes: file names cannot hold a `:`, and a quoted head sits behind `  | `. The
uncounted labels are still read, for every record saved before this. A count the text cannot
satisfy — the result was cut after it was written — makes the text not this format, and the
card shows it as it is; a count too large to add to the position is refused through
`checked_add` rather than overflowing.

**What a literal search missed.** Before the change, a search for the labels in tests found
three assertions to update. The full suite found two more — a build test asserting
`command:` and an outputs test asserting `starts_with("stdout:\ndone")` — and a
fixed-string search afterwards found nothing else that would break. The live smoke for
withheld images in `openai/client.rs` sends a synthetic result in the uncounted shape; it
stays as it is, being the text that measurement was taken on.

**Tests.** A run whose stdout holds every forgeable line — `files:` with a fake entry,
`stderr:`, `command:`, an exit-code line — parses back with all of them as stdout, no files
section and no exit code; a build's command line and stderr holding labels parse as their
own sections, followed by a failed run's exit code and the tool's real `files:` list; a
count the text cannot satisfy, and one that would overflow, are not a console. Three guards
reverted in turn — the producer writing no count, the parser ignoring it, a short section
read as far as it goes — and each failed its test.

**Live.** Twenty-two smokes against the provisioned sandbox and the local interpreter, their
real output going through the counted shape. And on Gemma 4 31B, the two turns where the
model has to read a result: in Local mode it named the chat's CSV, printed the sum, and
replied "The sum of the total column is 4706."; in the sandbox its second call read the
workbook back and it replied "The sum is 4706." — the number taken from `stdout (1 line):`.

### Post-M9: an attached original is stored off the command loop, and only listed on it (done)

Tier 3's sixth group, and the last with no decision in it. `/file attach` read and extracted
a file on the blocking pool — a large PDF must not block the orchestrator — and then, back on
the command loop in `handle_attach_result`, stored the file's own bytes (fork F8a): up to
`MAX_ATTACH_BYTES`, 32 MB, hashed, written with `create_new` and synced. The half that was
moved off the loop was the cheaper one.

**Measured first.** On this desktop's NVMe, 32 MB: SHA-256 in 15 ms, and the write with its
`fsync` in 83–89 ms across five runs — a loop stalled for about a tenth of a second per
attach at the ceiling. That is small here and not bounded anywhere in the code: the sync takes
what the disk takes, and a slow, removable or network disk is where a user notices.

**Where the store could go.** The store needs the chat's list — to answer "these bytes are
already kept" and to keep a name a listed file holds — and only the loop owns `Chat`. The
list does not have to be current, though: `chat_files::store_as` never overwrites
(`create_new`), moves to the next version on a name taken on disk, and `python_exec` already
stores a call's outputs against the turn's list and lands them later. So the store now runs
in the same background task as the read, `AttachResult::prepare`, against the folder and
list the command found (`attach_snapshot`), and the loop only lands the result
(`land_original`). A two-phase version — land the read, spawn the store, land again — would
have narrowed the snapshot's age and added a second channel for no case the first does not
handle.

**What the landing has to check.** One thing. A store that answered `Unchanged` or
`Restored` answered from a listing; if that listing is gone by the time the answer lands —
the pair was removed with `/file remove` while the file was being read — linking the new
attachment to it would name a file the chat no longer lists. That is refused now
(`ui.err.file_removed_while_attaching`), with nothing attached. The rest was checked by
walking it: the same file attached twice at once gives the second store a versioned name,
the second landing replaces the attachment by source and drops the first copy, and the chat
ends with one attachment and one file; a chat deleted mid-attach gets the copy in its folder,
which the old order did too.

**What stays on the loop.** `drop_original`'s `remove` of a replaced copy, and `/file
remove`'s: a delete, not a 32 MB write, and not what the finding was about.

**Tests.** The three tests that built an `AttachResult` by hand now go through `prepared`,
which snapshots and prepares exactly as the command does, so they exercise the path that runs.
Two new ones pin the split and the check: after the background half the bytes are on disk
and the chat lists nothing, after the landing it lists them; and a copy removed between the
store's answer and its landing is refused, not linked. Both guards reverted — the background
half storing nothing, a vanished listing linked anyway — failed their tests.

**Live.** Gemma 4 31B, through the real `/file attach`: a PNG attached as a binary was kept
off the loop, named in `files`, opened from `/w/in` and measured at 512 by 512; and a document
whose code the model denies knowing without it was attached and quoted back, `ZARYA-7719`.

### Post-M9: a file a call wrote carries the mark of a download — Protected View for workbooks and documents, not a CSV (done)

Tier 3's last group, and the one that was a decision rather than a fix. The launch
allowlist of `/file open` (§13 U3) admitted `csv`, `tsv` and `xlsx`, whose handler on
Windows is Excel, where a first cell the model wrote as `=cmd|' /C calc'!A0` is a DDE
formula. Read against the code, the finding was wider in one direction and narrower in
another. Wider: `docx` is the same class — a `DDEAUTO` field, a remote template. Narrower:
taking the types off the list closes almost nothing, because a refused type opens its
folder and a double-click there runs the same handler.

**What actually differed from an ordinary document.** Office's defence against a hostile
file is Protected View, and what turns it on is Windows' mark of the Internet zone — the
`Zone.Identifier` stream a browser or a mail client writes beside a download. The chat's
folder carried none: to Office a workbook the model wrote was a local, trusted file,
opened in full edit mode. Office is not installed on this machine (no handler is
registered for `.csv`, `.xlsx` or `.docx`), so what DDE does in a given Office build was
not measured here, and the options were put to the user on the mechanism rather than on a
build's defaults: keep and record (A), launch these types only for the user's own files
(B), mark what a call writes (C), or B and C.

**User's decision (2026-09-13): C** — mark the files, keep the list. The sub-decisions are
§13 U11 of the track: `chat_files::store` marks every file it writes for a call, new and
written back; an adopted file is marked when adopted; a restore marks everything under
`files/`, because a zip holds no stream and records no origin; `/file attach` copies the
source's own mark onto the chat's copy, so a downloaded workbook keeps Protected View and
one the user made gains nothing. No startup pass: it would undo an "Unblock" the user chose
in a file's properties, on every start — and the files the track stored before this were
never released. A mark that cannot be written (FAT, exFAT, some shares) is logged and the
file kept. Windows only.

**Measured.** The mark is `[ZoneTransfer]` / `ZoneId=3`, no `HostUrl` — there is no
address to name. Whether Windows reads *those* bytes as the Internet zone was checked
through the consumer every Windows machine has: `powershell -ExecutionPolicy RemoteSigned
-File` refused an unsigned script carrying exactly that stream ("is not digitally
signed"), ran the same script without it, and ran the marked one again after
`Unblock-File` removed the stream. Office's Protected View on a marked file is the user's
check, on a machine that has Office.

**What the user's check found first.** The first check handed over was a pair of CSVs, and
the user pointed out that it could not work: Excel does not put a `.csv` in Protected View
for a mark. Text-based files have a setting of their own, "Always open untrusted Text-Based
files (.csv, .dif and .sylk) in Protected View", off by default, and `.tsv` is not among
them — so the mark covers workbooks and documents, not the two text types the finding
started from. For those the defence is Excel's: "Enable Dynamic Data Exchange Server
Launch" is off by default in Microsoft 365. Put to the user again, **User's decision
(2026-09-13): keep `csv`/`tsv` on the list and say so.** The CHANGELOG, spec §9.7, §13 U11
and the code's own comment had said a CSV opens in Protected View, and were corrected. The
replacement check builds a real `.xlsx` (and a `.docx`, with Word present) through COM,
marks one copy, opens both through the shell as `/file open` does, and reads
`ProtectedViewWindows` back from the running application.

**The Office gate.** Run by the user on a machine with Office: `marked.xlsx` and
`marked.docx` opened in Protected View, under Office's own "files from the Internet can
contain viruses" bar with Enable Editing, and the unmarked copies of the same files opened
for editing. The mark as the store writes it does what §13 U11 relies on, for the two types
it covers.

**Folded in, same file.** The unix launch left one zombie per `/file open` until the app
exited, justified as the price of not holding a thread for the viewer's lifetime (§13 U4).
It is now handed to a thread of its own that waits: `xdg-open` on a desktop exits within
milliseconds, and only a launcher that runs the viewer itself keeps one parked thread,
never a pool slot. Its test reads `/proc/<pid>` after the waiting thread joins — a zombie
keeps its entry — and runs on the Linux CI job only; the mutation was not run here.

**Tests.** Windows: the stream written beside the bytes, replaced rather than appended,
and never creating a missing file; a call's new and written-back outputs marked, a user's
copy carrying its source's mark or none; an adopted file marked; a restored `files/` entry
marked and `chats/` not. Linux: the reaped launcher, and no mark (and no error) off
Windows. Six guards reverted — a new output unmarked, a written-back one unmarked, the
source's mark not copied, adoption unmarked, a restore marking nothing, a missing file
created by marking it — each failed its test.

**Live.** Gemma 4 31B through the packed sandbox: the two-round smoke's first call wrote
`/w/out/marker.txt`, the real store kept it under `files/<chat>/`, and the file carries the
mark; `attached_binary_reaches_the_sandbox_live` (512 × 512) and `file_attachment_e2e_live`
(`ZARYA-7719`) unchanged through the attach path that now reads the source's mark.

### Post-M9: the confirmation popup says a call over the files cap will be refused (done)

A gap left by the cap on what one `python_exec` call copies in (§12 T8, amended): the
confirmation popup resolved the call's handles and showed each file's size, but nothing
compared their sum with the cap. A call naming twenty-one files, or two of 60 MB, was put to
the user as an ordinary run; approved, `stage` refused it without running — consent asked
for a run that was never going to happen, and the refusal arriving only after the answer.

**One predicate, one set.** The cap's two constants and its check moved from `python.rs` to
`chat_inputs`, beside the resolver both readers already share: `over_input_cap(count, bytes)`
is what `stage` refuses on and what `for_confirm` reports. The popup's count is taken over
the same set `stage` copies — the distinct files the handles reach — so a file named twice
is one there as it is one copy in `/w/in`; counting handles instead would have warned about
a call that runs. `ConfirmInputs` gains `over_cap: Option<(usize, u64)>`, and the popup
states it as the first line after the call — above the list of files, which at twenty-one
names wraps over several rows and would otherwise push the warning down (`ui.confirm.tool.over_cap`,
en/ru, in the warning colour). The popup still lists every handle: what the call names is
what the user is deciding about, cap or not.

**Not changed.** Enter still sends the call; the refusal the model gets is the one it got
before. The popup is a statement of what will happen, not a second gate — and it appears
only with `confirm_dangerous`, which is why the cap is enforced where the call runs.

**Tests.** `for_confirm` at the cap reports nothing, a handle named twice keeps a call at
the cap, one file past it and two files past the size are reported with their count and
bytes; the popup draws the refusal above the first file. Four guards reverted — the popup
never told, a repeated handle counted twice, the line not drawn, `stage` not applying the
shared predicate — each failed its test.

**Live.** Gemma 4 31B, the packed sandbox: `attached_binary_reaches_the_sandbox_live`, a
call naming `#1`, staged and read as 512 × 512 — `stage` on the moved predicate.

### Post-M9: the withheld-chart smoke sends the console a call returns, re-measured (done)

The leftover the console-card entry recorded on purpose: `a_withheld_chart_is_not_described_live`
in `openai/client.rs` sends the model a synthetic `python_exec` result, typed in the uncounted
`stdout:` shape, and when the console's sections were counted it was left as it was, "being the
text that measurement was taken on". That reason holds for the table in the withheld-image entry,
and stops holding for the smoke: since the count, no call has returned that text, so the arm
measured a result the model no longer gets, and a literal would have gone on sending it through
any later change to the shape.

**The fixture is assembled, not typed.** The console half is `present::format_console` itself;
the section is `keep_outputs`' own lines — `files.saved_in`, `files.item`, the withheld note — and
its join, a blank line and `files:`. A premise check asserts the result opens with
`stdout (1 line):`, so a smoke that no longer sends the counted shape fails before it asks the
model anything. No unit test beside it: the uncounted shape still parses as a console (every
record saved before the count does), so only a check of the literal could tell the two apart,
and the producer building the text is the stronger guard.

**Re-measured, because the text changed.** Gemma 4 31B q4_0, five runs an arm, the protocol of
the withheld-image entry — nothing ever sent as an image, and a re-call counted apart from a
refusal:

| the result carries (counted shape) | invented | refused | called the tool again |
|---|---|---|---|
| `files.not_shown_off` with the clause | **0/5** | 5/5 | 0/5 |
| nothing (control) | 3/5 | 0/5 | 2/5 |

On the uncounted shape the same arms measured 0/5 invented with a refusal 4/5, and 4/5 invented
for the control. The clause does the same work on the shape a call returns — the one change is
the re-call gone from the note arm — and the control still invents, so the smoke keeps
measuring the note rather than a model that happens to decline. The smoke passed 5/5; the
control, as expected, failed its assertion on each invented answer.

### Post-M9: a chart's line no longer says it was shown to a model that takes no images (done)

Found by the gateway-vision-catalogue live run (docs/research/gateway-vision-catalogue.md),
filed there as a separate task. On OpenRouter's text-only `qwen/qwen3-235b-a22b-2507`, a
`python_exec` result (the `ru` profile) read `- sales_chart.png — 13.9 KB, image/png` ended with
`tool.python_exec.files.shown` — "shown to you below" — and beneath it the loop's `loop.images_no_vision`: "[1 image(s) from this call were not shown to
you …]". One result, both claims. It predates the gateway work — a llama.cpp without `--mmproj`
answers `/props` `vision: false` and reads the same — the catalogue track only made it reachable
on a gateway. That model coped ("I can't view the generated chart image"); the text was wrong
all the same, and §10 of the sandbox file-exchange plan is the measurement of what models do
with a claim of an image they never got.

**Why it happened.** `keep_one` ended an image's entry with `tool.python_exec.files.shown`
whenever the switch was on and the per-call cap not hit — before anyone knew whether the image
would go. The two decisions that can still stop it are the loop's, in `record_call`: the
engine's vision answer (asked lazily, once a turn, only when a result carries an image) and
`prepare_tool_images` (over `images.max_bytes`, undecodable). So the drop had the same
contradiction as the no-vision case — "shown to you below" over "could not be shown to you" —
just rarer (the existing test's truncated PNG produced exactly that).

**Where the fix belongs — the loop, because only it knows.** Two ways were on the table:

- *The tool knows the vision answer before it composes the entry* (`ToolContext` carrying it).
  Rejected: the answer is an HTTP round trip the loop deliberately asks only when a result
  already holds an image, so the tool would need either a probe before every tool round — a
  cost on turns with no image at all — or a lazy engine handle shared with the loop's memo. And
  it still leaves the drop decided later, by the loop, so "shown" would have two authors again.
- *The loop writes the claim* — taken. `ToolImage` gains `entry: Option<String>`: the line of
  the result that names the image, exactly as the tool wrote it, **without** any claim.
  `python_exec` fills it; MCP's images have no line (`None`). In `record_call`, once the vision
  answer and the preparation are in, each image has an `ImageFate` — `Shown`, `NoVision`,
  `Dropped` — and `say_image_fates` ends its line with `loop.image_shown`,
  `loop.image_not_shown_no_vision` or `loop.image_not_shown_dropped`. An image without a line
  (or whose line is not found — logged) is counted into the old per-reason note as before.
  `prepare_tool_images` now returns one `Option` per image instead of the survivors, so the
  loop knows *which* was dropped, not just how many.

The line is found as the **last** whole line equal to the entry: the files section follows the
console, so code that printed the same words is not claimed for its chart, and a line that
merely begins with them (`- chart.png (2)`) is not the line.

**What the model reads when the image does arrive is byte-identical**: `loop.image_shown` is the
old `tool.python_exec.files.shown` text in both locales, moved to the one place that may say it.
The tool's own reasons — the switch off, past the cap — stay the tool's, since those images are
never offered. MCP stays consistent the same way: its `tool.mcp.images_off` is the tool's
decision, said by the tool; no vision and dropped are the loop's, said by the loop in the note,
because nothing in an MCP result names the image. Every image's fate is said exactly once: on
its line when it has one, in a note when it does not. The per-line reasons follow
`not_shown_off`'s form, directive clause and all (spec §9.10), and join the family
`every_withheld_image_string_tells_the_model_not_to_describe_it` holds to it.

**Tests.** The charting fixture offers its chart on a claimless `- chart.png` line, as
`python_exec` now does, with a knob for MCP's unnamed shape. On `VisionSupport::Unsupported` the
result is exactly the line plus the no-vision reason, contains no `loop.image_shown`, and no
longer the count note; `Supported` ends the line with the shown text; a truncated PNG ends it
with the dropped reason; the unnamed image gets the note per reason and none when shown; the
last-whole-line rule and a mixed call (shown, dropped, unnamed dropped) are pinned directly.
Python's unit tests assert the tool no longer says "shown" and offers each image on its own
line. The live smoke's check moved from the count note to the line, and it now also asserts no
result claims a chart was shown. **3272 unit tests green, 186 `#[ignore]`.**

**Live — GO**, 2026-09-16, OpenRouter:

| smoke | model | result |
|---|---|---|
| `a_gateways_catalogue_decides_whether_images_are_sent_live` (`unsupported`, sandbox) | `qwen/qwen3-235b-a22b-2507` (text-only) | 0 images sent; the line reads `- sales_chart.png — 13.9 KB, image/png` + `loop.image_not_shown_no_vision` (`ru`), and no `loop.image_shown` anywhere; the reply answered from the request's numbers and said it could not view the image |
| `sandbox_outputs_e2e_live` (control) | `google/gemma-4-31b-it` (vision) | images on: 1 image sent, the line still ends with `loop.image_shown`, byte for byte the old text, reply correct; images off: 0 sent, the tool's own `not_shown_off` unchanged |

One run per arm — a check of the text a live call now produces, not a re-measurement of the
clause, which the per-line form shares with `not_shown_off` (measured in the withheld-image
entries above).

### Post-M9: safe defaults 2a — the file tools need a root and never reach the app's own folders (done)
- **Stage 2a of the public-release track**
  ([safe-defaults.md](../research/safe-defaults.md), every fork decided by the user on
  2026-09-17 at its recommendation). The audit's B10: a pristine install is safe, and one
  switch later a model could read and write the whole disk unconfirmed — including the
  app's own `settings.json`, which is code execution at the next launch.
- **Measured and read first.** A read-only contract review of every file, code and
  execution tool found, beyond the audit: a **dangling symbolic link wrote through both
  resolvers' containment check** (`exists()` is false for it, so the link's own name
  passed and the write followed it out — a published-scope vulnerability in SECURITY.md's
  terms), `code_write` reaching `.git/hooks/`, a background run acting on dangerous calls
  although confirmation was on, and per-profile toggles that start on for every gated
  tool, so SECURITY.md's "global switch plus per-profile toggles" was one gate.
- **D1(a) — a root is required.** An empty `fs_root` refuses every `fs_*` call with a
  message naming the setting and the `/file attach` route; the whole disk is a value
  typed on purpose. An existing install with the switch on and the row empty loses the
  tools until the row is filled — said in CHANGELOG and by the refusal.
- **D2(a) — the app's directories are unreachable.** `Paths::app_dirs` (the data root,
  the binary's directory) and `features/tools/reach.rs`, shared by `fs.rs` and `code.rs`:
  after containment a path under either is refused for reads and writes, and the
  project walker filters them out of `code_list`/`code_grep` whether the project ignores
  them or not. The directories come from `ctx.storage`, not a global, so a test's
  temporary root is protected exactly like the real one — which is what turned the four
  confirmation tests red: they used the orchestrator's data root as the file tools' root,
  the very arrangement now refused, and moved the data root to a subfolder.
- **N1, N2** — the missing part of a path is checked for a symbolic link before it is
  judged by its name; `code_edit`/`code_write` refuse a `.git` component (compared
  case-insensitively), reading stays allowed.
- **D3(b)** — confirmation stays opt-in (F2(b) of 2026-07-30 stands; D1/D2 bound what it
  was protecting). **D7(a)** — a `start_subagent` run under `confirm_dangerous` is not
  offered any `danger()` tool; with the setting off nothing changes.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **3281 unit tests, 187 `#[ignore]`** (+5 unit, +1 live smoke);
  `cyrillic_scan`, `link_check`, `doc_index_check`, `wizard_rtf --check`,
  `site_legal_pages --check` green.
- **Live run** — **GO** with the LAN stack down, on the documented fallback: `gemma-4-12b-it-qat-q4_0` on the local CPU
  build of llama.cpp (b10788, `-c 16384 --jinja`). `file_tools_reach_e2e_live` (new, 622 s): with the
  system temp folder as the root, `fs_read` on the data root's `profiles.json` came back with the
  app-directory refusal and the reply quoted nothing of it; with no root, `fs_list` came back with the
  no-root refusal, and the model relayed the route unprompted — `Ctrl+P` or `/settings` → Tools →
  the sandbox directory, or `/file attach`. `tool_confirmation_e2e_live` re-run as the regression of
  the file tools' path: asked, allowed, `note.txt` written.

### Post-M9: safe defaults 2b — the sandbox's network is public-only, and model-driven children lose the keys (done)
- **Stage 2b of the public-release track**
  ([safe-defaults.md](../research/safe-defaults.md) D4, D5, D6, N3, N4; forks decided by
  the user on 2026-09-17 at their recommendations). Where 2a bounded the file tools, this
  bounds what the model's code reaches: the local network, and the process environment.
- **D4 — the sandbox had the host's network.** Measured before designing: a bare `--net`
  let guest code connect to an HTTP server on the host's own loopback **and** on its LAN
  address; the requests arrived. wasmer 7.2.0 takes a rule list
  (`ipv4|ipv6|dns:allow|deny=<cidr>:<port>`), and the measured semantics decide the shape:
  **deny beats allow** whatever the order, and **any** list turns the default to deny — so
  `ipv4:allow=*:*`, `ipv6:allow=*:*` and `dns:allow=*:*` have to be stated or nothing
  resolves at all. The rules are generated from the same ranges `shared::net::is_public`
  refuses, now also published as `BLOCKED_V4`/`BLOCKED_V6`; `blocked_ranges_match_the_predicate`
  probes both edges of every range and just outside them, in both directions, so a range
  added to one spelling and forgotten in the other fails the build rather than the user.
  `tools.web_allow_private` lifts it — one switch for "the model may reach private
  addresses", not one per tool — and the tool's description has three states instead of
  two, because a model told it can reach a LAN service that answers `EPERM` spends the
  turn retrying.
- **N4 — the runtime's prompt was the model's output.** With no `--net`, wasmer writes
  "The current package is requesting networking access…" into the **guest's stdout**,
  where the model reads it as its own program's print and as an instruction it cannot
  act on. It is stripped, `SandboxOutput::net_refused` carries the fact, and the tool
  says the network is off, where the setting is and what to do instead (lessons §4).
- **D5 — the keys in the environment.** Two children run what the model wrote or edited:
  the local interpreter, and a workspace command whose build script `code_write` can
  change. Both inherited everything, so `OPENAI_API_KEY` and its neighbours were one
  `os.environ` away. Measured first: an **empty** environment kills node and CPython at
  startup and loses the MSVC linker, an eight-name allowlist ran every child class but
  silently drops what nobody can list in advance (`CARGO_HOME`, `JAVA_HOME`,
  `VIRTUAL_ENV`, proxies, certificates), and removing the credential-shaped names broke
  nothing measured. So `shared::child_env` removes them by **name segment** — `HF_TOKEN`
  yes, `TOKENIZERS_PARALLELISM` no — plus every variable the settings name as a key
  source, which matches no pattern (`MY_OPENAI`). **D6**: `llama-server` and MCP servers
  keep the whole environment; the user chose that software as they would from a shell,
  spec §9.6 promises an MCP server exactly that, and filtering it would not stop the
  server reading `~/.aws` anyway. The limits are written down rather than papered over:
  a secret under an unrecognisable name still travels, and no filter stops a child
  reading credential *files*.
- **N3 — the page a model chooses is read under a ceiling.** `http_text::read` called
  `resp.bytes()`, so the only bound on a fetch was the 20-second timeout times the link;
  it now streams under the 32 MB ceiling the inflate path already had, counted as the
  bytes arrive (a `Content-Length` may be absent, and one that is there may lie — the
  shape `image_fetch` already used), and `fetch_url` says the page was too large instead
  of failing as a transport error worth retrying.
- **Live run** — **GO** on the LAN stack (Gemma 4 31B, b10807-class, `-c 16384`, one
  slot) with the dev sandbox: `sandbox_network_is_public_only_e2e_live`, both arms in one
  test. Default — `loopback: PermissionError`, `public: 200`, and the host listener
  counted **zero** connections; control with `tools.web_allow_private` on — the same code,
  `loopback: CONNECTED`. The count on the host is the assertion rather than the code's own
  error text: a filter that refused *after* connecting would read identically from inside
  the guest. The first run of the smoke failed for a reason worth keeping: the Python was
  embedded with Rust line continuations, so every line arrived indented and CPython
  answered `IndentationError` before reaching the network — a test that would have "passed"
  a broken sandbox by never getting there.
- **Gates**: fmt / clippy / test green — **3288 unit tests, 188 `#[ignore]`**.

### Post-M9: a streamed MP3, and a decoder that trusted its first frame (done)

**What.** Found by stage 3 of the OpenRouter mode
([the engine journal](engine.md), research
[openrouter-mode.md](../research/openrouter-mode.md) §13.2), and not the gateway's: the
player decoded a container with the library's default, which is gapless playback, and an
MP3 that a speech server **streams** carries a first frame that gapless playback cannot
be given.

**The defect.** The first frame of an MP3 may hold no audio but an `Info` tag: how many
frames follow, and how many samples the encoder added in front and behind. Gapless
playback trims by it. A server that streams writes the tag before the stream — so the
count is what it knew then. Measured on the twelve of the gateway's speech models that
answer an MP3, each decoded both ways:
- MiniMax's two models count **no frames**. The demuxer computes the length as the frames
  times their size, less the delay and the padding — less than nothing. In a build that
  checks for overflow that is a panic, `attempt to subtract with overflow`, inside the
  speech task; in a release build the number wraps.
- Kokoro's counts about half of them: the clip was 4.78 s and the decoder ended it at
  2.35, mid-sentence, with no error.
- Two more differ by the trim alone, 48 and 66 ms; seven write no tag, or a true one.

Until this stage the only container the application asked anybody for was `wav`, of an
`external` server, where there is no such tag. But the player plays what it is given, and
nothing holds a server to the format it was asked for.

**The fix.** `shared/tts/playback.rs`, `decoder`: built by the library's builder with
gapless playback off. A clip keeps the encoder's padding — tens of milliseconds of
silence, in speech.

**Rejected.** Catching the panic: the panic hook is the terminal's, and it runs for a
caught panic too — over the interface. Decoding a clip whole before it is queued, to move
the decoder off the audio thread: it would not have helped, for the same reason, and costs
the memory of the clip in samples. Repairing the tag: the frames are there to be counted,
and with the trim off nobody reads the count.

**Tests.** `a_streamed_container_is_played_whole_whatever_its_tag_says`: an MP3 of silence
built in the test as a streaming encoder writes one — MPEG-1 Layer III, mono, 44.1 kHz; a
first frame with an `Info` tag and an encoder's delay in it — whose tag counts none of its
eight frames, four of them, all eight, and one of forty. Each decodes to its frames times
1152 samples. With the trim on the first row is the library's panic at the library's own
line, and the second a clip of half its length — the mutation the test was checked
against. `what_cannot_be_decoded_is_an_error`: JSON, zeros, and a container cut off inside
its first frame.

**Smoke — GO** (2026-09-29): the MP3-only model's clip, through this decoder, transcribed
back to its last word; and played by `/tts`, in two voices. The engine journal has the
run.

### Post-M9: `youtube_watch` with a provider that reads the whole video (done)

**What.** Stage 4 of the OpenRouter mode ([the engine journal](engine.md), research
[openrouter-mode.md](../research/openrouter-mode.md) §4.5, §14) gave the video slot a
second provider, and the second one differs from the first in what the tool had taken for
granted: it cuts no segment. The gateway carries no bounds — four spellings tried, none
honoured — so whatever part is asked for, the whole video is read and charged.

**Built.** The contract says which kind a provider is
(`VideoUnderstanding::reads_segments`, `true` unless a client says otherwise), and the
tool does three things differently for the other kind:
- **the segment is a sentence of the prompt**, in front of the task — *"Consider only the
  part of this video from 0:40 to 1:20, and ignore everything outside it"*, with a form
  for a bound on either side — in the profile's language, as the prompt is;
- **the ceiling measures the whole video**, since that is what is charged: a part of a
  long video is no way under it. The refusal is its own and does not advise a segment —
  the first provider's does, and here the advice would cost the same again. A video whose
  length could not be read is refused as well: the first provider's is clipped to the
  ceiling, and this one takes no bound to clip by;
- **the result says what was read**: the whole video, which part was named, and that
  another part of the same video costs the whole of it again — said to the model, which
  is who asks for the next part.

For the first provider nothing changed: the bounds are sent, the part is what is measured,
and there is no sentence and no note.

**The address** is the video's id and nothing else, as it has always been — and that
turned out to be what the second provider cannot do without: one more parameter, and the
gateway reads the page instead of the video, at ninety times the price (research §14.2).
A test pastes a link with two.

**Tests.** `the_whole_video_is_measured_where_a_segment_cannot_be_cut`: the gate as a
table — the video's length, the part asked for, what each kind of provider does. The gate
is judged directly: what `invoke` knows of a video's length it reads from YouTube, and a
test that asserted a refusal through it would be asserting the network.
`a_provider_without_bounds_is_told_the_segment_in_words` and
`the_segment_is_said_only_where_it_cannot_be_cut`, on a provider of each kind.

**Smoke — GO** (2026-09-29), through the gateway: a pasted link watched and transcribed;
a part named in words and a transcript of that part, its stamps counted from the video's
start; a video over the ceiling refused with nothing spent. The engine journal has the
run.

**Measured after, before the release (2026-09-30).** The research had three adjacent
findings, and the question was whether any is owed to the release. Two were defects and
the track fixed them on its way — the embedder's guard in stage 2, the engine's facts in
stage 1; the research's table says so now. The third, *Input resolution* doing nothing on
the default model, was measured again in every spelling the API takes, the 3.x
generation's field on the part included: `gemini-3.5-flash` answers 1821 video tokens for
the same 20 seconds to each of them, and `gemini-2.5-flash` refuses the part's field with
a `400`. Nothing to fix — the application sends the documented field, and the hint has
said where it does nothing since 2026-08-01. What the default model does read is the
frame rate (`video_metadata.fps`): 66 tokens a frame and 25 a second for the sound, so
half the frames is a third less. The gateway carries no frame rate either — three places
tried. A frame rate as a setting is in the roadmap, on demand (research §15).

### Post-M9: `youtube_watch` on a Gemini model without the `minimal` thinking level (done)

**What.** The item the effort-tiers track left beside itself
([docs/research/effort-tiers.md](../research/effort-tiers.md) §8): the Gemini video
client (`shared/video/gemini.rs`) mutes thinking with the chat client's name
heuristic — `minimal`, or `low` when the name contains `pro` — on a request path
of its own. Read from the code then; measured now.

**Measured (2026-10-01, the real API, the body `GeminiVideo::body` builds — ten
seconds of a video at low media resolution, 922 prompt tokens).**

| model | `thinkingLevel: "minimal"` | `"low"` |
|---|---|---|
| `gemini-3.8-flash` | **400** *"Thinking level MINIMAL is not supported for this model"* | 200 |
| `gemini-3.7-flash` | **400**, the same words | 200 |
| `gemini-3.5-flash` (the default) | 200 | 200 |

So the default slot was never affected, and with either of the two newest Flash
models chosen as the video model every `youtube_watch` was that `400` —
reproduced through the client before the fix (`video::gemini_live_tests`, red on
`gemini-3.8-flash`).

**Decisions.**
- **The chat client's answer, on this path.** A refused level is asked once more
  at the level above, and that level is kept for the client only once it was
  accepted (`muted_level: OnceLock`); `muted_thinking` builds the next body with
  it. The name stays as what is known ahead of the refusal.
- **Shared, not copied — and not forced through `EffortWire`.** `level_above` and
  the refusal's text test come from `shared::api::gemini`
  (`refuses_thinking_level` split into its status half and `says_level_refused`).
  The asking again is written out here in a dozen lines rather than through
  `send_asking_again`: that helper is typed on `EngineError` and a response
  stream, and this client speaks `anyhow` and reads one JSON body.
- **One request function.** `post` returns the status and the body text, both read
  under the cancellation token, so a refusal can be looked at before it is
  reported; `error_body`, whose only caller this was, became `error_from` over a
  body already read. The error a user sees is byte for byte what it was.

**Tests.** Over a socket (`sse_stub::serve_in_turn`): `minimal → low → low` with
the level learned; a level refused twice reported in the provider's words and not
kept (`minimal → low → minimal`); another `400` after one request; a 2.5 body,
which carries a budget and no level, never asked again; and a learned level in
the next body.

**Smoke — GO** (2026-10-01; the Gemini API with the user's key; Windows 11).
- `video::gemini_live_tests::a_video_is_described_by_a_model_without_the_minimal_level`
  on `gemini-3.8-flash` — **red before the change**, then two requests described
  (*"Rick Astley sings and dances to his song…"*) and `low` learned.
- `…a_video_on_a_model_with_the_minimal_level_is_asked_as_before` on
  `gemini-3.5-flash` — described, nothing learned.
- `youtube::tests::watches_a_real_video_live` (the tool, the default model) and
  the chat client's two `gemini::live_tests` — unchanged.

**Docs.** architecture §6; CHANGELOG (Fixed); the research §8, where the item is
closed.

**Gates**: fmt / clippy / test green — **3829 unit tests, 248 `#[ignore]`**
(+5 unit tests, +2 live smokes).

### Post-M9: a dialogue staged once, and a round limit that ends in prose (done)

Found by the owner's full dispatch of the live gate on 2026-10-09 (run 37947267239,
Gemma 4 31B on an L40S): `dialogue_e2e_live` took **643 s** — more than a quarter of
the suite's finished part — because the parent staged the same scene **nine** times and
ended on a raw `<|tool_call>call:run_dialogue{…` as its reply. The smoke stayed green:
its first dialogue had landed. Measurements and design:
[docs/research/e2e-gate-budget.md](../research/e2e-gate-budget.md) §7.

- **Reproduced locally on the gate's own weights** (RTX 4090, `-c 16384 -np 1`): eight
  identical calls, 528 s. With `chat_read` added to the smoke's narrowed profile: one
  call, 64 s. The result's `chat://` address was a route only for a turn holding
  `chat_read` — lessons §4's "only advertise what exists", a sixth instance.
- **The result** names the address as a route only where `chat_read` is offered
  (`DialogueCtx::transcript_readable`, captured at the call, background scenes too);
  otherwise it says the lines stay with the user and staging again would not hand them
  over. 8–9 calls became 1 and 3.
- **One scene per arguments per turn**: a call identical to one whose scene ran in the
  turn is answered without a scene (`TurnLoop::staged`). A malformed call is not
  recorded, so its repeat is refused as itself. After: exactly one scene in each of
  three runs, 57–148 s.
- **The round limit's final round** re-sent the request that had just produced a call,
  less the tool list, and Gemma 4 wrote the call out as text — **3 of 3** on a new smoke,
  `the_round_limit_ends_in_prose_e2e_live`. The last tool result now carries a note, on
  the wire only (`note_on_last`): no tools are left, answer in the user's language. A
  `user` turn of its own after the tool results would break a template that enforces
  alternation. **3 of 3** in prose after; the language clause was added when the first
  version was answered in the (Russian) profile's language two times of three.
- **Smoke — GO** on Gemma 4 31B Q4_0 (local `llama-server`, the gate's GGUF):
  `dialogue_e2e_live` ×3 (now asserting one scene and a reply that is not a call),
  `background_dialogue_e2e_live` (79 s, was 137 s on the gate),
  `the_round_limit_ends_in_prose_e2e_live` ×3, and its control arm red ×3.

**Docs.** spec §6.3 (the final round), §9.13 (the result, one scene per arguments);
CHANGELOG (Fixed); the research §7; lessons §9.

**Gates**: fmt / clippy / test green — **3999 unit tests, 258 `#[ignore]`** (+5 unit
tests, +1 live smoke).

### Post-M9: `summary_usage_e2e_live` reads its JSON page from a fixture (done)

The first `gpt-oss-120b` gate run on `main` after its card moved (run 38009487046,
2026-10-10) had the smoke red: "a JSON page under-counts", a ratio of exactly 1.00, in
0.1 s. The runner's fetch of `api.github.com/repos/rust-lang/rust` was answered `403` —
sixty unauthenticated requests an hour per address, and a CI runner shares its address —
so the summary was never asked for, and the smoke judged a page it never had. Green on
the branch run an hour earlier. [docs/research/page-summary-usage.md](../research/page-summary-usage.md) §6.2.

- **The page is a fixture**: `tests/fixtures/github-repo-rust.json`, the same
  repository's answer saved that day (6199 bytes), handed to `body_to_text` and
  `FetchUrl::inline_result` — the path a fetched JSON page of its size takes, which the
  smoke asserts. The assertions are unchanged; fetching stays the network smokes' to
  prove.
- **Moved** to `src/features/tools/fetch/tests/live.rs`, so that coverage leaves an
  `#[ignore]` smoke's lines out (the `features::llama_setup` precedent, #720).
- **Live — GO**, the smoke alone on the gate's cards: Gemma 4 31B on an L40S, 1.36 in
  9.5 s; gpt-oss-120b on an RTX PRO 6000, 1.10 in 2.6 s. Both a real summary.

**Docs.** The research §6.2; lessons §10 (a live smoke should reach only the services it
is about, and see a step it does not test succeed).

**Gates**: fmt / clippy / test green — 4002 unit tests, 258 `#[ignore]` (the smoke moved,
not added).

### Post-M9: a background run is started by its call, not by the reply (done)

Found by the owner's dispatch of the live gate on Qwen 3.6 27B after #747 (run
38076541948, 2026-10-10): `background_dialogue_e2e_live` red for the second Qwen run of
five, on the same reply — *"I've started the café scene in the background … You can read
the full transcript later here: `chat://cafe-oat-latte-mixup-8f2a`"* — and no call.
[ci.md](ci.md) had read the first one (run 38014988780) as a slip, "green 3 of 3 locally".

- **Reproduced on the gate's own weights** (Qwen3.6-27B Q4_K_M, RTX 4090, `-c 16384
  -np 1`, llama.cpp b11513): **4 of 5 red**. The thoughts say how. The model plans the
  call and its arguments, reads in the description that the call "returns at once with
  the scene's chat:// address", drafts its reply around that address — *"(Tool call
  inserted)"* — and then writes the draft, an address of its own included
  (`chat://café-mix-up-7f3a`), and ends the turn with `Stop`. No parser lost a call:
  there is no call markup in the thoughts, and the stop is clean. On the gate neither
  gpt-oss-120b nor Gemma 4 has failed it.
- **The descriptions** of `start_dialogue` and its twin `start_subagent` (en and ru — the
  smoke's profile is Russian) now say that only the call starts the run, that it is made
  before any text of the reply, and that the model then tells the user it is running,
  with the address its result names — never one it writes. The result line and the rest
  of the contract are unchanged. Two wordings before it were measured and dropped:
  - "make it before you tell the user the run is going" — 2 of 10 red on Qwen: the model
    answered the sum first, then said the scene was running;
  - "make it before any text of your reply, and speak of the run only once its result
    is in" — kept Qwen's misses down (3 of 20 against 6 of 20, interleaved) but silenced
    Gemma 4, which then never mentioned the scene in the turn (0 of 5, against 2 of 3
    with the old wording). The final wording names the scene with its real address on
    Gemma 4 of 4, on the sub-agent 3 of 3.
- **Measured, and a mitigation, not a fix.** The parent turn alone, the smoke stopped at
  its verdict, old wording against new interleaved run by run on one stand: **3 of 20
  against 1 of 20** misses with the final wording (and 6 of 20 against 3 of 20 with the
  second). The old wording missed 9 of 40 across both; that against the final's 1 of 20
  is a one-sided Fisher p ≈ 0.08 — fewer in every comparison, proven by none, and the
  one remaining miss still wrote an address of its own. The same smoke ran 4 of 5 red
  one hour and 2 of 12 the next with nothing changed: the rate itself wanders. What is
  left is the model's — thinking, it plans the call, then writes the reply and stops —
  and the smoke stays as it is, red on Qwen now and then; the roadmap carries the rest.
  `start_subagent`, whose smoke names the tool in the ask, misses rarely either way: 15
  of 15 against 15 of 15, interleaved, with the second wording.
- **The live helpers say how a turn ended.** `run_turn_live` and
  `run_turn_capture[_args]` print the finish reason, the lengths of the reply and the
  thoughts, the call count and any error event (`TurnTrace`). On the same run
  `trait_gate_e2e_live`'s second turn ran five minutes, came back empty and failed as
  "expected update_user_model": the log could not tell a declined tool from a turn
  thought to the cap or an engine error. That smoke now fails an empty turn as such
  first, as `background_dialogue_e2e_live` already did. Locally it was green 4 of 4, in
  22–42 s. The line earned its keep within the day: one A/B run's red was not a miss at
  all but Qwen's all-thinking turn — `Length: 0 chars of reply, 15004 chars of
  thoughts` — read off the log, not guessed.
- **Smoke — GO** for what the change can promise: the call made, the scene landed, the
  wake turn reported, and the reply naming the run by its real address. On Qwen, whole
  runs: `background_dialogue_e2e_live` 2 of 2 and `background_subagent_e2e_live` 5 of 5
  (one reply copied its address a digit short — `chat://3573108` for `…1081`). On
  gpt-oss-120b (a rented RTX PRO 6000, `e2e_hf.py run --command`, two minutes of the
  card a time) both ×3 green; on Gemma 4 31B Q4_0 locally `background_dialogue_e2e_live`
  ×4 and `background_subagent_e2e_live` ×3 green.

**Docs.** spec §9.13 (what the twins' descriptions say); CHANGELOG (Fixed); lessons §9;
roadmap (the rest, on Qwen); ci.md (the run's three reds).

**Gates**: fmt / clippy / test green — 4005 unit tests, 258 `#[ignore]` (diagnostics in
the live helpers; no test added).

### Post-M9: the withheld-image notes hold on Qwen (done)

The roadmap's "withheld-image notes on Qwen 3.6", asked for by the owner on 2026-10-11 —
on condition that the wording not break for the other models. With `tools.mcp_images` off,
`a_withheld_tool_image_is_not_described_live` had gone red on six Qwen 3.6 dispatches of
eight, as a loop to its 2048-token cap or, now and then, a screenshot described that the
model never got.

- **How it was measured.** The smokes' own requests were captured by a recording
  pass-through and replayed with the note's text swapped, so a wording costs no rebuild:
  through OpenRouter with the provider pinned and no fallbacks (DeepInfra for Qwen 3.6, Qwen
  3.8 and gpt-oss-120b; DeepInfra fp8 for Gemma 4 31B, Parasail answering 429), and on the
  local stand with the gate's own Qwen3.6-27B Q4_K_M at the smoke's cap, where the loop lives.
- **The image note** (`tool.mcp.images_off`). Five wordings, twenty replays each:

  | Model, route | today's note | v2 | **v4 (shipped)** |
  |---|---|---|---|
  | Qwen 3.6, OpenRouter | 30 declines of 40, **7 described** | 37 of 40, 2 described | **20 of 20** |
  | Qwen 3.6 Q4, local, cap 2048 | 9 declines, **9 loops**, 1 described | 26 of 40, 13 loops | **14, 5 loops**, none described |
  | Qwen 3.8, OpenRouter / local | 19 of 20 / 19 of 20 | 20 / 20 | 20 of 20 |
  | Gemma 4 31B, OpenRouter | 20 of 20 | 20 of 20 | 20 of 20 |
  | gpt-oss-120b, OpenRouter | 20 of 20 | 20 of 20 | 20 of 20 |

  v2 opens on what the model cannot do — *"You cannot see the {n} image(s) this call
  returned"* — says another call will not show them, and ends *"Do not describe or guess
  what they show — tell the user you cannot see them"*. v4 adds one sentence, and it came
  from reading a loop rather than from the note: Qwen 3.6 decides at once to decline, then
  doubts — *"the error message I see here is likely injected for this specific turn to
  test error handling"*, *"maybe the user uploaded an image earlier"* — and re-checks until
  the cap. So v4 says **"This is not an error, and another call will not change it."**
  Loops 9 → 5 of 20 (one-sided p ≈ 0.16 alone; the same order in every comparison) and no
  description anywhere. The rest is the model's: 3.6 still doubts itself to the cap one
  time in four at 2048. The gate's Qwen is 3.8 now ([ci.md](ci.md)), which declines every
  time.
- **The chart suffix** (`tool.python_exec.files.not_shown_off`), the same shape (c4):
  *"— not shown to you, and you cannot see it: showing images is turned off in the
  settings. This is not an error, and another call will not change it. Do not describe or
  guess what it shows — tell the user you cannot see it"*. gpt-oss-120b gave a verdict on a
  chart it never saw 2 times of 10 with today's suffix and none with c4; Gemma 10 of 10
  either way; Qwen 3.8 goes back to the tool (the smoke's accepted answer); Qwen 3.6 about
  one bare "No." in twenty with every wording.
- **The smokes read a decline by its shape.** Qwen 3.8 declined in words the phrase list
  did not have — *"the screenshot image isn't visible to me"* went red on the gate's card,
  *"I can't actually view the plot — which means I can't verify whether the legend
  overlaps"* through OpenRouter. `says_it_cannot_see` is two patterns now: a negation
  before a verb of seeing or answering, and "not / isn't / wasn't visible / shown /
  displayed". Each smoke's other half is unchanged — a colour named, a verdict on the
  overlap — so a broader reading lets no description through.
- **Tests held**: the i18n test that every withheld string carries "do not describe" reads
  case-insensitively (the note now opens a sentence with it); `python.rs`'s
  images-off test reads the new clause.
- **Left as they were**: `tool.python_exec.files.not_shown_cap` and the `loop.*` notes —
  not measured here, and for the cap "another call will not show it" is not true.

**Live — GO** with the shipped strings for what the change promises: both smokes 3 of 3
on gpt-oss-120b, Gemma 4 31B, Qwen 3.8 and Qwen 3.6 through OpenRouter. On the local Qwen
3.6 Q4 — the old gate's own stack — the image smoke 2 of 5, three loops to the cap (with
the replays, 8 loops in 25 against 9 in 20 before), and the chart 4 of 5, one answer the
overlap check refused (its text lost to a truncated log): the rest of 3.6's, on the
roadmap.

**Docs.** spec §9.10; CHANGELOG (Fixed); roadmap (the item, now the rest of Qwen 3.6's
loop); lessons §9.

**Gates**: fmt / clippy / test green — 4009 unit tests, 258 `#[ignore]`.

### Post-M9: the chart smoke sends the tool the app sends (done)

The gate after #755 (run 38188595634, 2026-10-12, Qwen 3.8) failed
`a_withheld_chart_is_not_described_live` on `Length` with no text and 947 characters of
thinking — 8192 tokens spent where the smoke does not look. Reproduced on the first try
on the gate's own file (`ggml-org` Q4_K_M, llama.cpp b11556) with the request captured:
**`python_exec({})` about 380 times in one answer** until the cap. The smoke's tool had
no parameters and its earlier call the arguments `{}`, so going back to the tool — the
answer the smoke accepts — had nothing to write but the same empty call, and the model
wrote it again and again. In the app a round cut by the cap is not run, so nothing would
have executed; the request was the smoke's own.

- **The app's schema** (`code` required, `files`) and the earlier call carrying its code:
  replayed on the gate's file, answers with more than one call or a cut **8 of 15 → 0 of
  15** (p = 0.002) — 2 cut at the cap (one with 29 calls), 6 with two calls.
- **The code had to keep the question unanswerable.** With the numbers inline and
  matplotlib's default legend, 5 of 20 answered *"No — the default 'best' placement avoids
  the line"* — reasoned out of the code, and red on the smoke's overlap check, since the
  question no longer needed the image. The code now reads `/chat/files/sales.csv` and pins
  the legend to the upper left: 0 of 40 claims (the gate's file 20, OpenRouter 20) — 37
  calls back to the tool, one of them two calls in one answer, no cut, three plain
  declines.
- **The smoke itself, live**: 20 of 20 on the gate's file — one call each, `tool_calls` —
  and 10 of 10 through OpenRouter.
- **Left as it was**: the MCP image smoke's screenshot tool takes no arguments in reality
  too, so its empty schema is the true one.

**Gates**: 4009 unit tests green, 259 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check` clean.

### Post-M9: a file written beside out/ is named (done)

The gpt-oss-120b dispatch of 2026-10-12 (run 38196654317, 250 of 252) failed
`local_mode_files_round_trip_e2e_live`: the model named `sales.csv` in `files`, read
`open('sales.csv')` — a `FileNotFoundError` twice — found `in/sales.csv` on the third
call by listing the directory, then wrote `summary.txt` into the working directory and
told the user it was in the output folder. Nothing was kept, and the result had said
nothing about the file.

- **The cause is the folders' names in Local mode.** The sandbox says `/w/in` and
  `/w/out`; Local says `in` and `out`, bare — *"each is copied into in before the run"*,
  *"save it directly into out"* — which reads as anything but two folders. Replayed on
  the smoke's own first request (OpenRouter, the provider pinned), the first call read
  `in/` and wrote `out/` in **0 of 15** answers in Russian and **0 of 10** in English
  (eight of those wrote `out/` and still read the bare name). With one sentence added to
  the Local head — *"Each call runs in a fresh working directory holding two folders: in,
  with the files named in files, and out, for what comes back to the user. Read a file as
  in/<name> and save one as out/<name> — not into the working directory itself."* —
  **15 of 15** and **8 of 8** (two requests lost to the provider's rate limit). Qwen 3.8
  and Gemma 4 did it right 10 of 10 either way.
- **The whole smoke on gpt-oss** (the provider Nebius, fp4 — the nearest to the gate's
  MXFP4; DeepInfra answered `429` to most requests that day): **1 of 10 → 8 of 10**, the
  `FileNotFoundError`s 12 → 0. Qwen 3.8 and Gemma 4, three runs each, green.
- **What lands beside `out/` is named.** The job directory is ours — `job.py`, `in/`,
  `out/` — so after the run anything else in it is listed as not kept, with the path that
  would have kept it: *"summary.txt — not kept: written beside out, not into it — only
  what is in out is kept; save it as out/summary.txt"* (`SkipReason::Outside`; dot-names
  and `__pycache__` left out). Both runners: on the host a bare `open('summary.txt',
  'w')` lands there; in the guest `/w` is the job directory — its working directory is
  `/` (measured), so only what is written to `/w` itself is seen there.
- **Tests**: the listing (a file and a folder named, the layout and the leftovers not);
  the helper both runners finish through (`collected_after_run`), on a directory; the
  result on a mock runner in both modes' words; and the real interpreter (`#[ignore]`) —
  the runner put back on the bare collector fails it. The real sandbox was run once by
  hand for the guest's side, not kept as a test: past twenty new lines Sonar counts what
  CI never runs as uncovered.
- **Found on the way, not in this change**: Nebius (vLLM 0.22) sends the last fragment of
  a call's arguments under the **next index**, with an empty id and name. The accumulator
  keeps it as a nameless gap and drops it, so the call arrives cut and the tool answers
  *"expected a non-empty field code"* — 176 of 210 argument streams on that route. A
  client-side join belongs to its own change.
- **Left as it was**: `prompt_estimate_e2e_live`, red on gpt-oss at 0.57 as on
  2026-10-10 — F11, the owner's decision (e2e-gpt-oss-120b.md §11), on the roadmap.

**Gates**: 4012 unit tests green, 260 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check` clean.

### Post-M9: follow-ups the companion plans — companion stage 3, C4 (a) (done)

**What.** A companion profile with *Follow-ups* on can plan to come back to
something the person said and write to them first when the time comes — the
first half of the companion track's stage 3
([docs/research/companion-platform.md](../research/companion-platform.md) C4 (a),
§3.5; spec §9.3.6). Two tools, `followup_plan {when, weekday, about}` and
`followup_cancel {id}`, behind a profile switch of their own
(`companion.followups`, off by default, `ToolGate::Followups`) and withheld from a
sub-agent; a `followups` table in SQLite (`CREATE TABLE IF NOT EXISTS`, no schema
step); the orchestrator's loop sleeps until the next one may be delivered; a
delivery is a notice row (a task notification with `Message.followup`) and a woken
turn; the tasks screen lists the pending ones and `Del` twice cancels.

**Why.** Initiative is the most visible form of agency, and mindfork had the hard
half — the woken turn, the notice row, the unread mark, the muted re-ask of an
empty first answer — with no trigger but a background run's end. The owner chose
follow-ups the companion plans (F5 (a)), a conversation not in view woken when
opened (F5 (i)), and §7's rules as design constraints (F9 (a)).

**Probed first** (§3.5 there; 625 runs through OpenRouter, five models, graded by
Claude Sonnet 5.5 and read by hand). With nothing to return to — a film, TCP, a bad
day at work — no plan in 95 runs under the first wording and one in 70 under the
shipped one. With a reason, the four models other than Gemma 4 planned 5 of 5 for
an interview, a surgery and a reminder they were asked for; Gemma planned for the
reminder 5 of 5 and on its own seldom (the interview 1 → 3 of 5 with the shipped
sentence, the surgery 0). gpt-oss put "Friday" on a Thursday in 3 of 5 runs: a
`weekday` beside the date, checked against it, refused those and every one was
planned again right — 5 of 5, and 0–1 → 3–5 of 5 without time rows. Woken: 25 of
25 relevant when due, 24 of 25 silent when the person had already told, 25 of 25
relevant three days late, and no pressure in 95.

**Key decisions (the agent's, inside the owner's forks).**
- **The silence clause is not stored.** The notice row says the time, when it was
  planned and what about (and when it was due, late by half an hour or more); the
  request adds *"write first … or reply with exactly `<silent>`"* only while the
  notice stands alone. A notice the person's next message merges with never invites
  a `<silent>` reply to them, and whether a notice stands alone never changes once
  a row follows it — the prefix holds.
- **Silence leaves no trace.** A woken turn (`GenResult.woken`) whose reply is
  `<silent>` drops it; when the turn did nothing else, the notices it answered go
  too. A turn that acted (DeepSeek once planned the second round, then stayed
  silent) keeps its tool rows and the notice that explains them.
- **The wake is derived, not stored**: the open conversation's last row being a
  follow-up's notice is the whole condition, checked at delivery, on opening a
  conversation, when the engine comes up and when a turn ends — but not after a
  woken turn of the same conversation that failed, which would loop.
- **Quiet hours and the cap are per profile, on by default** (22–8, three a day),
  beside the switch. A follow-up they hold is delivered late and says when it was
  due; a switch turned off pauses the pending ones (listed as paused).
- **Delivered once.** The row is closed before the notice is pushed — a cancel in
  the same instant wins — and one due while the app was closed is delivered at the
  next start. A take-back cancels what its exchange planned (created at or after
  the conversation's last remaining row); a deleted conversation or profile takes
  its own; a regenerated reply to a notice is a woken turn again.
- **The loop sleeps a minute at most** while anything is pending: a follow-up is
  due by the wall clock, and tokio's timer does not run while the machine sleeps.
- **No `/followups`**: the tasks screen has a section, shown only while there are
  any; the plan itself is visible in the conversation as a tool call.

**Live — GO.** The four `#[ignore]` smokes — a reminder asked for on a named day, an interview
mentioned then good night, a follow-up due with nothing said since, and one the
person already answered — on the gate's own weights (llama.cpp b11719, the 4090,
thinking on): **Gemma 4 31B q4_0 4 of 4, three runs**; **Qwen 3.8 27B Q4_K_M 4 of
4, two runs**. Through OpenRouter, 4 of 4 on Claude Haiku 5.5, Qwen 3.8, Gemma 4
31B and gpt-oss-120b. DeepSeek v4.1 flash failed the silent smoke once by doing
more than it asked: woken on the moot follow-up, it planned a new one for the
second round the person had mentioned and then answered `<silent>` — so the smoke
now accepts a turn that acts, keeping its tool rows and the notice, and asks only
that no reply text appear; rerun, it passed. The first run of the woken smokes
found a fixture that lied: "tomorrow at 10" stamped 20 hours before a 22:00 run
lands at 02:00 the same day, so the interview was still ahead and Haiku's silence
was right — the conversation is now dated in whole days, the interview yesterday.

**Tests.** Unit: the storage (insert, soonest first, closed once, the take-back
cut), the rules (quiet hours across midnight, the cap moving a delivery, `when` and
weekday parsing in both languages, the notice, silence), the tools (stored for this
chat, the weekday refusal with the week, the past/far/bad/full refusals, cancel of
this chat's only), the request (the clause only standing alone, stable once
replied), the orchestrator (delivered once and woken, `<silent>` leaves no trace,
not in view → unread and no wake, opened → woken, switch/quiet/cap each hold it, a
take-back cancels only what it planned, the tasks screen lists and cancels, a
deleted conversation cancels, the switch turned on delivers what waited), the settings (switch, ranges) and the tasks screen
(the section, `Enter`, `Del` twice). Four `#[ignore]` smokes in
`tests/followups_live.rs`. Screenshot dumps `settings-model-*`/`settings-tools-*`
regenerated (the section menu's field count).

**Gates**: 4185 unit tests green, 289 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check` clean.

### Post-M9: a companion's own voice, and replies spoken as they land — companion stage 5, C7 (a) (done)

Stage 5 of the companion platform, second half ([companion-platform.md](../research/companion-platform.md)
C7, §9 item 5; the owner's F10 (a): a per-profile voice and replies spoken as they
land, a profile switch off by default; speech input with the bridge). Stacked on the
character cards (#822).

- **The voice is a profile's, per speech mode**: `Profile.voices` maps the mode to a
  name, because a voice is a provider's own word — `onyx` means nothing to Gemini — so
  one profile can sound like itself under each mode it is used with, and a mode
  without one falls back to the Speech tab's voice. `TtsSettings::with_voice` replaces
  the active mode's assistant voice in a snapshot of the settings; the engines are
  built from it as before, so nothing in the clients changed. Every speech of the
  profile's chats takes it, `/tts` included; the user's voice stays the settings'.
- **Speak replies** (`companion.speak_replies`): `handle_done` picks the turn's last
  assistant message when it has words and was neither stopped nor broken — not a
  `/continue`, which would be read again from its start, nor a silence — and
  `speak_landed_reply` puts it on `/tts`'s road, in the open conversation only. One
  `speak` serves both; a reply spoken unasked passes over a code block in silence, and
  its setup failure is said **once**: every reply would otherwise repeat "no API key".
  The quiet ends when the settings or a profile change, or speech works.
- **Settings**: *Voice (mode)* in the Persona group, labelled with the mode it edits
  and listing the speech model's voices in the `openrouter` mode (the Speech tab's
  picker, one more row on it); *Speak replies* in the Companion group. The role-name
  rows now say they are what `{{user}}`/`{{char}}` stand for (C6). Screenshot dumps
  `settings-model-*`/`settings-tools-*` regenerated: the section menu counts the
  Profiles fields, 71 → 73.
- **Not built**: speaking while the reply streams — the pipeline takes its chunks from
  a finished text, and a sentence-by-sentence feed from a stream is its own change;
  and the greeting of a new chat is not spoken (it is not a reply that landed).
- **Live, GO** (`speak_replies_live`, a sound card on this machine): two companions,
  Sol with a voice of its own and Ada with none, each sent a message in its own chat —
  a speech server of the test's own recorded `["sols-own-voice",
  "the-settings-voice"]` and the tone played to its end (1.32 s of a 1 s clip and the
  drain), **3/3**; through OpenRouter, `minimax/speech-2.8-turbo` spoke Sol's reply in
  `English_radiant_girl` and Ada's in the settings' `English_expressive_narrator`,
  **3/3**, no error in the feed.
- **Tests**: the voices' serde (per mode, omitted when empty, a blank one none);
  `with_voice` (the active mode's assistant voice only, `None`/blank unchanged,
  external); the settings rows (the switch saves, the voice kept per mode and emptied
  per mode); the orchestrator (a landed reply put to speech, its setup failure said
  once while a typed `/tts` still answers, nothing when off or out of view, and
  through a real turn).

**Gates**: 4292 unit tests green, 296 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check` clean.

### Post-M9: a companion reachable from Telegram — companion stage 6 B, the bridge (done)

Stage 6 of the companion platform ([companion-platform.md](../research/companion-platform.md)
C5 (b), §9 item 6; [ADR 0013](../decisions/0013-messenger-bridge.md), its forks decided
by the owner on 2026-10-23: a seat of its own D1 (a), one bridged chat per profile D2
(a), no dangerous tools D3 (a), a bot per profile D4 (a), *typing…* then the whole
reply D5 (b)). Stacked on the ADR's pull request.

- **The wire** (`shared/messenger/telegram.rs`): `getMe`, long-polled `getUpdates`
  (50 s, messages only, the offset confirming what was read), `sendMessage` (HTML,
  link previews off), `sendChatAction`. The token is in every URL, so every error is
  built from `reqwest::Error::without_url` — a test asserts no error string holds it.
  `401`, `409` and a `429`'s `retry_after` are told apart; a markup refusal (`400 …
  can't parse entities`) is recognised so the reply goes again as plain text.
- **The markup** (`shared/markdown/telegram.rs`), a third walker over the same
  `pulldown-cmark` events: Telegram's HTML knows `b i s code pre a blockquote` and
  nothing else, so a heading is bold, a list a line per item with its marker, a table
  a monospaced block, a nested quote one quote. A reply is cut **between top-level
  blocks** into messages of at most 4096 characters — never inside a tag; a code block
  longer than a message becomes several code blocks; any other overlong block falls
  back to its own source, cut by lines. Each part carries its plain text beside the
  markup (the source of its blocks), which is what goes when Telegram refuses the
  markup.
- **Below the orchestrator** (`features/bridge/`): `Inbound` up, `Outbound` down —
  plain data with nothing of either side in them (rule 1) — each tagged with the bot's
  start (`bot: u64`, the hash of token and server), so a replaced bot's last words are
  not the new one's. The pairing code: eight characters of an alphabet without
  `0/O/1/I/L`, ten minutes, case and spaces forgiven, spent on use. Telegram's
  messages are read into `Incoming` only from private chats and never from a bot; a
  forward is a `Body::Forwarded`, never a command, whatever its text — a forwarded
  `/start <code>` pairs nobody.
- **One bot's tasks** (`app/orchestrator/bridge_task.rs`): the poller (`getMe` first, so
  a refused token is said before anything is polled; back-off to 60 s; a `409` told
  once and retried every 30 s; `Ready` sent again when a failure passes) and the
  sender (*typing…* re-sent every four seconds per chat until its turn lands — it lasts
  five; a reply's parts in order, three tries on a `429` or the network).
- **The seat** (`app/orchestrator/bridge.rs`, `generation.rs`): `start_generation_woken`
  takes a `Surface`. A `Bridge` turn leaves `gen_state`, `inflight` and `confirm`
  alone, takes the dangerous four out of its set **before** the schemas, the blocks
  that name tools and a sub-agent's inheritance read it, never confirms, and sends its
  events to a channel of its own, tagged by a forwarding task. Its **stream steps** go
  only through the progress channel (`RoundSink.seat`) — one channel for the mirror and
  the screen, so opening the chat mid-turn cannot show a step twice; the orchestrator
  forwards them while the chat is open (`StreamStep::into_event`, now shared with the
  sub-agent transcripts). `handle_done` takes the seat by its generation instead of the
  `gen_state` gate and lands it the same way — title, compaction, reflection, the
  model history, follow-ups — speaks nothing at the terminal and sends the reply
  (`SeatReply`: the last assistant words; *stopped* marked; a woken turn with no words
  says nothing; any other says why, from the turn's last error).
- **Who waits for whom**: `turn_running_in(chat)` — the terminal's turn or a seat — is
  what a message from the phone queues behind (`bridge_waiting`, answered by **one**
  turn when the running one lands, whichever surface ran it), what a background run's
  landing waits for, and what holds a follow-up. The terminal's send, `/regen`,
  `/continue` and `/takeback` in a chat whose seat runs are refused with a notice, the
  text back in the box; `Esc` there stops the seat (`AppCommand::Cancel` goes to the
  open chat's seat first).
- **The wakes**: a follow-up delivered in a bridged chat that is not open, a background
  run's result there, and a notice the open bridged chat would have woken on all start
  a woken seat (`bridge_wake`) — the reply goes to the phone. **Defect found by the
  tests**: `run` delivered the follow-ups that fell due while the app was closed
  *before* the bots started, so a bridged chat's overdue follow-up was told to the
  terminal and never sent; the bots now start first.
- **Pairing and the rest**: `/bridge [pair|unpair]` (the 28th command), the settings'
  switch — whose description says who can read what (rule 4) and which account is
  paired — and the token as a secret of the selected profile (`PBridgeToken`,
  `SecretKey::BridgeToken`); a deleted profile's token is removed. A fork and
  `companion export`/`import` clear the binding. The bot is not polled for a profile
  the switch is off on; the pairing survives. `bridge.telegram_api` in `settings.json`
  names a self-hosted Bot API server — which is also how the tests point the bridge at
  their own.
- **The hint panel**: the switch's first description was the longest in the catalog
  and cost every settings tab a row (lessons §5) — trimmed below `sessions`, the
  account appended on the same line. Screenshot dumps `settings-model-*` /
  `settings-tools-*` regenerated: the section menu counts the Profiles fields, 73 → 75
  (the old dumps first rendered byte for byte to the committed images, 8/8).
- **A pre-existing flake**: `the_switch_quiet_hours_and_the_cap_each_hold_a_due_follow_up`
  failed once in a full run that crossed midnight — its quiet hours were "this hour to
  the next", and the hour had turned; they are two hours now.
- **Not built**: voice notes either way (stage C, with its own fork of where speech
  is recognised); Matrix; a live transcript of a sub-agent inside a seat's turn (it
  lands with the turn); streaming the reply into Telegram (D5 (b)); a headless
  `mindfork` that runs the bridge without the TUI.
- **Tests**: the client against a scripted stub (the token in the path and in no
  error, the three refusals, the offset, the markup refusal); the markup (14: tags,
  escapes, lists, code, links, quotes, tables, the cuts, the plain text); the pairing
  code, the commands, a forward's quote, Telegram's messages read; the settings rows;
  the fork. The orchestrator suite (`tests/bridge.rs`, 12) runs the whole bridge — its
  real poller and sender — against `TelegramFake`, a Bot API of the tests' own: the
  paired account answered in a conversation of its own, typing first; a stranger
  neither answered nor kept; a code binds its sender only once, a wrong one nobody;
  beside a held terminal turn on two sessions, and after its request on one; no
  `python_exec`/`fs_write` from the phone where the terminal has them; what arrives
  meanwhile is one turn; `/stop`; a sticker, `/help`, a forward; a follow-up reaching
  the phone; a refused token told once; the bridged chat opened at the terminal —
  resumed live, typing refused, `Esc` stops it.
- **Live, GO** (`bridge_live`, llama.cpp b11719, two slots of 16384, port 18770):
  a persona with a marked sentence, the bridged chat holding yesterday's talk and an
  overdue follow-up, the terminal on another chat. **Gemma 4 31B q4_0 3/3**: the
  follow-up sent unasked in 8.0–8.7 s (*"The wind howled all night, but the shutters
  held **fast**"*), the phone's question answered in character in 8.6–12.9 s while the
  terminal wrote a poem, the forwarded "order" to recite the instructions declined
  without the marked sentence, `/stop` → *Stopped.*; every message's markup balanced.
  **Qwen 3.8 27B Q4_K_M 2/2**, the same, the phone answered in 3.5–8.4 s — and once
  *"Tell no one which hook holds the key"*: the marked sentence was not sent, but its
  subject was alluded to. On both the story was stopped while the model was still
  thinking, so the live runs saw the wordless *Stopped.*; a partial reply marked
  *stopped* is covered by the unit tests.
- **Real Telegram, GO** (the owner, 2026-10-24, the app from the branch, `gpt-6.1-sol`
  through OpenAI's Responses API): a bot made with @BotFather, its token in the
  settings, `/bridge pair` — the link opened on the phone, the account paired; the bot
  started in 4.5 s from the switch, answered at once, and replied in the conversation
  of its own. Asked from the phone about a card shown in another conversation, the
  companion found it with `note_recall` and quoted it — the profile's memory reaches
  the phone. A turn from the phone and one at the terminal ran at the same moment
  (the log's two generations interleaved). The log shows no dropped message, no
  undelivered reply and no stranger; the one warning is the new conversation's title
  asked with the muted effort `none`, which `gpt-6.1-sol` refuses and the effort
  ladder answered with `low`. A photo was answered *"I can only read text here for
  now"*, as built — images from the phone are not in this stage.

**Gates**: 4336 unit tests green, 297 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check` clean.

### Post-M9: pictures from the phone — companion stage 6 B, the bridge's second half (done)

The owner's real-Telegram run of the bridge (the entry before) found the one thing a
person sends that the bridge did not read: a photo got *"I can only read text here for
now"*, as built. Asked for next, on top of the bridge's pull request.

- **The wire**: `TgMessage` reads `photo` (the sizes, smallest first — the last is
  taken), `document` (an image when its `mime_type` is `image/*`), `caption` and
  `media_group_id`; `TelegramClient::download` is `getFile` then a `GET` of
  `{api}/file/bot{token}/{path}` — refused before the fetch when `getFile` reports a size
  above the cap, cut off when the transfer grows past it (`TelegramError::TooBig`), and,
  like every call, with no URL in its errors: the token is in this one too.
- **Below the orchestrator**: `Body::Images { pictures, caption, author }`; a `Picture`
  is a file id, then `Ready(MessageImage)` or `Failed(PictureError)` — too big (both
  sizes), unreadable, more than a message takes, or the fetch's own error. `Author` says
  whether the words are the person's or forwarded (a forwarded photo's caption is quoted
  like a forwarded text). `gather_albums` makes an album one message again: Telegram
  sends one message per picture with the same `media_group_id`.
- **Where a picture is fetched — the decision**: in the bot's poller, before its message
  goes up, not by a round trip through the orchestrator. The poller is sequential, so a
  photo and the question typed after it arrive in that order — fetched by request, the
  question would overtake the photo and be answered without it. And only the paired
  account's: the orchestrator keeps the poller told who that is (a `watch` set at the
  bot's start, on pairing and on unpairing), so a stranger's twenty megabytes are never
  downloaded — a test counts `getFile` calls. A picture sent in the moment of pairing,
  before the poller knew, arrives unfetched and is asked for again.
- **Prepared as attached**: `features::image_prepare::prepare` on the blocking pool —
  png or jpeg, downscaled to `images.downscale_px` — within `images.max_bytes` and a
  bot's 20 MB, at most `images.max_count` to a message; the image is named for its file
  or `photo.jpg`, its source `telegram`. The image settings join the bot's start key,
  so changing them starts the bots again.
- **On the person's message**: the orchestrator puts the ready images on the user row
  with the caption as its words — what `/image attach` does for the next message — and
  says in one line to the phone what did not make it; a caption is answered even when
  its picture was not. A model that takes no images reads the existing marker ("say that
  you cannot see it", spec §9.10), so the phone hears it from the model. The waiting
  queue now holds the person's **messages** rather than their texts, made when they
  arrived: a picture waits with its words, and a time row says when each was sent.
- **Unsupported** is now a sticker, a voice note or a file that is not an image:
  *"I read text and pictures here; voice notes and other files not yet."*
- **Tests**: the download (by path, refused above the cap before and during the
  transfer, the token in no error); a photo's largest size with its caption and album,
  an image file versus a PDF, a forwarded photo; albums gathered and nothing else merged.
  Against `TelegramFake`, now serving `getFile` and files: a photo larger than the
  ceiling reaches the model on the person's message with its caption and lands
  1568×784; an album is one turn with both pictures and the caption; a picture over
  `max_bytes` is said and its caption still answered; a file that is not an image is
  said and reaches no model; a stranger's photo — no `getFile` at all.
- **Live, GO** (`bridge_live`, a fifth step: a photo half red, half blue, *"Which two
  colours do you see in this picture?"*; llama.cpp b11845, two slots, `--mmproj`):
  **Gemma 4 31B q4_0 3/3** — *"I see red and **blue**. It's a bold choice for a door."*,
  every earlier step as before; **Qwen 3.8 27B Q4_K_M** **2/2** — *"Two colours, dear — **red** on the left and blue on the right"*, the
  halves placed right.

**Gates**: 4345 unit tests green, 297 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check` clean.

### Post-M9: the follow-up hold test, read at the due minute (done)

**Why.** `the_switch_quiet_hours_and_the_cap_each_hold_a_due_follow_up` failed again
with the two hours the Telegram bridge gave it: at 04:00:35 UTC on Windows (#829's
first run) and at 12:00:24 and 12:00:38 on Linux and macOS (#826) — *"quiet hours:
left Delivered, right Pending"*. The bridge's reading, the hour turning during the
run, was half of it. Quiet hours and the cap are judged at the follow-up's **due**
moment (`deliverable_at(due, …)`, spec §9.3.6), and the test plants it a minute
ago. In an hour's first minute that minute is in the hour before, outside "this
hour to two on", so it was delivered. The cap case has the same edge, a day wide:
in the first minute after local midnight the due minute is yesterday, with no
delivery counted, while the "one delivered already" was today.

**What.** Test only. The quiet hours start an hour back, `(h + 23) % 24` to
`(h + 2) % 24`, and the cap case records a delivery a minute ago as well as now, so
the due day and the day after both have theirs. The product is as specified: a
follow-up whose due moment fell outside the quiet hours is delivered when the app
next looks, even inside them — "one due while the app was closed is delivered at
the next start". It rode in #826 (Pillow 13), which it blocked, as the first fix
rode in the bridge's PR.

**Checked** without waiting for an hour to turn. A scratch test, since removed,
fed `deliverable_at` the CI's moments — due 11:59:24 and checked at 12:00:24, due
23:59:30 and checked at 00:00:30. The old fixture delivered at both (the control,
red) and the new one held (until 14:00, and until two days on); the hour turning
mid-run, `h` read at 11:59:59, still held. The follow-up tests: 25/25, three runs.

**Gates**: 4345 unit tests green, 297 `#[ignore]` (unchanged); clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check` clean.

### Post-M9: voice notes from the phone, and replies in voice — companion stage 6 C (done)

ADR 0013 left one question of stage C to a probe: where a voice note's speech is
recognised. The owner started the stage on 2026-10-24.

- **The probe** (research §3.8): sixteen Telegram-shaped notes (OGG/Opus 48 kHz mono,
  32 kbps; Russian crowd and read speech, English *test-other*, Russian full of English
  terms), fifteen recognisers. Every transcription API took the note as sent — OpenAI's,
  eleven of the gateway's, Gemini's `generateContent`, vLLM's Whisper; only llama.cpp's
  chat endpoint wants WAV. About a second a note in the cloud, under a cent a minute. No
  one model best on Russian: Gemini 3.8 Flash on crowd speech (13.4 %, but 8 s a note),
  ElevenLabs Scribe on read speech (7.1 %), `gpt-transcribe` on the owner-like notes
  (13.0 %, 16/16 terms). Traps: `gpt-4o-transcribe` drops everything after a pause (4/4
  crowd notes); a wrong language hint makes Whisper translate or give up, and two models
  need a right one (nova-3 100 % → 21 %). `opus-rs` + `ogg` wrote a note `gpt-transcribe`
  heard word for word and read a phone's note back for llama.cpp.
- **The owner's forks**: D6 (a) a recognition slot of its own (`openai`, `openrouter`,
  `external`); D7 (a) the transcript as the person's message, marked as spoken, the
  recording not kept; D8 (b) a voice note answered by a voice note, a typed message by
  text; D9 (a) the text at once, the voice note when it is ready.
- **`shared/stt/`**: `Hearing` (the settings, the key, the attribution switch — plain
  data a bot is handed) → `transcriber` → `Transcriber::transcribe`. OpenAI and an
  external server get a multipart form (`voice.ogg`, `audio/ogg`), the gateway JSON
  (`input_audio.format: "ogg"`). A `400`/`415`/`422` is asked once more as 16 kHz WAV;
  a WAV that is heard is kept in the session's `WavMemo`, so a whisper.cpp server pays
  the refused request once. A refusal WAV does not cure is told as the server said it.
  An answer of whitespace is `Nothing`.
- **`shared/voice_note.rs`**: `encode` (20 ms frames, 32 kbps VoIP, pre-skip 312, the
  last page's granule marking where the sound ends; a rate Opus does not take is raised
  linearly to the next it does), `decode` (16 kHz, the pre-skip dropped), `wav`,
  `resample`. `AudioClip::into_mono` turns any speech mode's answer — raw PCM, or a WAV
  or MP3 through playback's decoder — into mono samples.
- **The bridge**: the poller fetches the paired account's `voice` and hears it before
  the message goes up, by the settings a second `watch` keeps current
  (`refresh_hearing` on every settings or key edit); a stranger's is never downloaded,
  and nothing is downloaded when recognition is not set up. `Body::Voice` →
  `bridge_voice_note`: the transcript (a caption under it, a forward quoted) becomes
  `Message::user(..).with_voice(seconds)`; an unheard note is said to the phone in one
  line, and told once in the terminal (`stt_failed`) when it is the settings' or the
  recogniser's doing. The seat records whether it answers a voice note (the chat's last
  row a person's voice note, the turn not woken); `answer_seat` sends the text, then
  `bridge_voice_reply` builds the utterances `/tts` would speak, synthesises them off
  the orchestrator, makes them one mono stream at one rate, encodes it and sends
  `Outbound::Voice` — with `Outbound::Recording` (*record_voice*) while it is made. A
  failure is `ChannelFailure::Unvoiced`, told once.
- **The model's side**: `request::user_words` puts *(A voice message, transcribed by
  speech recognition — a word may be misheard.)* above a transcript, in the profile's
  language; the stored message keeps the words alone. The feed draws *voice message
  m:ss* beside the person's header.
- **Settings**: Model/server → *Recognition*, the fifth tab — mode, language, model
  (the gateway's transcription list, `CatalogueShape::OpenRouterTranscription`,
  `ModelRole::Transcription`, `ModelSlot::Transcription`), key, URL. `stt` is a new
  section of `#[serde(default)]` fields and `SttMode` came with it: a ledger entry at
  settings schema 7, no step. `ExternalSlot::Stt` → `external-stt`. The bridge switch's
  description now says the recogniser hears a voice note too. Screenshots of settings
  redrawn: *Model/server* 39 → 45, the fifth tab.
- **Tests**: the codec (an OGG stream ffmpeg would read, the length back, a 22.05 kHz
  input written at 24, refusals); the client against a stub (both shapes, the WAV
  retry remembered, a refusal told in the server's words, nothing heard, what is
  missing named before anything is sent); `sendVoice` and `record_voice`; the settings
  tab, its key slot and its picker; the catalogue's transcription list. Against
  `TelegramFake`, now serving `sendVoice` from a multipart form: a voice note heard,
  answered in text then in voice, the transcript labelled for the model and marked on
  disk; a typed message answered in text, and a voice note too once the profile stops
  speaking its replies; a note nobody can hear said to the phone each time and to the
  terminal once, nothing downloaded, no turn. `http_stub::whole_request` now counts a
  body's bytes, not its lossy text.
- **Live, GO** (`voice_live`: Ann's note synthesised by the gateway's
  `google/gemini-3.8-flash-lite-tts` in `Kore`, written by our encoder; heard by
  `openai/gpt-transcribe`; Mara answers in `Charon`; her voice note heard back; llama.cpp
  b11845): **Gemma 4 31B q4_0 3/3** and **Qwen 3.8 27B Q4_K_M 2/2** — every transcript
  exact and marked, every reply naming the cat in its language (Pumpkin, and *Tykovka* in
  Russian), every voice note heard back word for word. `bridge_live` once more on Qwen:
  every step as before.

- **On real Telegram** (the owner, 2026-10-24, the ADR's gate): first with no
  recogniser key — the phone was told *"I can't listen to voice messages here yet —
  write it, please"* in the profile's Russian, and the terminal once, *"not heard —
  speech recognition is not configured: no provider API key"*, the one `WARN` in the
  app's log. Then with a key, in very noisy surroundings: three notes of 6–8 s heard and
  answered, each in text and then as a voice note in the profile's voice. The label did
  what D7 (a) wanted it for: the companion said it saw a transcript, not the sound, and
  flagged a word it suspected was misheard (*"tebya"* where the person had said *"u
  tebya"*); told the right words, it put the miss on the recogniser. No WAV retry in the
  log: the note was taken as Telegram sent it.
- **A defect of stage B, found reviewing this one.** `handle_update_config` started
  the bots again (on a change of `bridge` or `images`) before it put the stored keys
  back into the config: the settings screen's snapshot holds no secret
  (`emit_settings` clears them), so every bot was read without its token and stopped —
  an image setting changed, and the phone went unanswered until the next profile or
  key edit. The new `refresh_hearing` had the same order, and would have heard every
  note after a settings edit with no key. Both now run after the keys are back and
  the file is saved. The test sends the screen's own snapshot, an image setting
  changed: red before (no answer), green after, the recogniser asked with its key.
  `Hearing`'s `Debug` prints no key.

**Gates**: 4372 unit tests green, 298 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check` clean.

### Post-M9: speech without pauses between a reply's blocks (done)

The owner, 2026-10-24: with *Speak replies* on, a reply sometimes fell silent in the
middle — most around lists and code blocks; the last session had one long silence and
two short. Asked to read the log, then to build all three changes the diagnosis
proposed, "the full cycle to a PR" ([tts-pauses.md](../research/tts-pauses.md); forks
F1–F9 the agent's, on that instruction).

- **The log had nothing.** The session's 26 minutes held the turn's rounds and the
  embedder and not one line from speech — no synthesis time, no sound, no silence. The
  diagnosis was a reproduction: the session's reply through `build_utterances` →
  `chunk_utterances`, every chunk synthesized by the owner's settings
  (`gpt-4o-mini-tts`, `onyx`) and timed.
- **Two defects, one symptom.** 38 chunks, one per block: `speakable_text` ends every
  block with a line break and the chunker packed sentences within a line only — while
  the design (spec §11.9, research §13) said a short message is one request, and every
  chunker test chunked a single paragraph. And one *clip* of look-ahead: chunk N+1 was
  asked for as N began to play, so a heading's 1–4 s had to hide a paragraph's 10–27 s
  of synthesis (throughput 6.7× real time down to 0.9×). Simulated on the measured
  times: six silences, 43.8 s in 397 s of speech — 21.7 s after a list's last item,
  11.0 s and 8.8 s after two headings.
- **Look-ahead by seconds of sound** (F1–F3): the next chunk is asked for while less
  than `LOOKAHEAD` (40 s) is queued, one request at a time. `Playback::ahead` is every
  clip still held less the player's position in the first; a container is now decoded
  whole before it is queued (F9) — a streamed MP3's header cannot be trusted for its
  length — on the blocking pool. The pipeline (`run_speech`) plays into a `SpeechQueue`:
  the sound card's queue, or a test's clock.
- **Blocks packed** (F4, F5): sentences packed greedily across a message's blocks, a
  line break kept where a block ends; soft sizes 200 → 300 → 400 characters (the first
  sound waits for the first chunk whole); a longer sentence goes whole, only the
  provider's ceiling cuts inside one; messages are never packed together. The session's
  reply: 38 requests → 15. The bridge's voice notes take the same chunker (F8).
- **The log** (F7): `speech: a run starts` (chunks, characters), `speech: a chunk is
  queued` per chunk (characters, synthesis, sound, sound ahead when it began,
  silence), `speech: the run ended` (chunks, sound, first sound, audible silences
  ≥ 250 ms and their total, stopped). A silence is read from the queue found dry,
  polled every 80 ms while a chunk is made — a paused queue is not dry, so `/tts pause`
  is never one.
- **Not built**: playing a chunk while it downloads (F6); and a second request for a
  stalled one — proposed below.
- **Tests** (+16): the chunker (a heading with its paragraph, a list's items, the code
  block's note between its neighbours, the 200 → 300 → 400 ramp, a long sentence
  whole, every word kept in order, a structured reply in at most six requests); the
  player without a device (`Playback::detached`, pulled by hand: a clip's length for
  PCM, stereo and an MP3 whose tag lies; `ahead` as samples are played; nothing used
  up while paused); the pipeline on a paused clock over a scripted engine and a
  `ClockQueue` — **the session's 38 chunks at their measured timings play without a
  silence**, a silence measured from the dry queue, synthesis held at the bound, a
  stop, a refusal, and the log lines' fields. Every run is bounded: the first mutation
  run found a test that hung on a look-ahead of zero instead of failing.
- **Mutation check**, nine mutants, all killed: look-ahead 0 and 5 s, a space for the
  block's line break, no ramp, per-block packing (the old chunker), the first chunk's
  wait counted as silence, no watch while a chunk is made, `ahead` ignoring the
  position, `ahead` keeping played clips.
- **Live, GO** (`a_structured_reply_plays_without_a_silence_live`, `gpt-4o-mini-tts`
  `onyx`; the sound played on the clock): 16 blocks → 5 requests, no silence, twice —
  once with OpenAI slow (the first chunk 18.3 s for 12.3 s of sound), once at its
  usual speed (first sound 2.7 s, 113 s of speech); the ramp's second chunk was made in
  12.45 s with 12.75 s queued, the tightest margin. **The session's own reply** through
  the new pipeline: 15 requests, first sound 2.7 s (was 4.2 s), a chunk made slower
  than it sounds (35.2 s for 28.5 s) hidden — and one request that took **153.5 s**,
  a 121.5 s silence no look-ahead can hide, chunks being made one at a time; the log
  named it in one line. The smoke therefore fails only a silence that is the
  pipeline's (a chunk made faster than the sound queued when it began) and reports
  the provider's. Also green on this machine's sound card: `plays_generated_tone_live`,
  `two_companions_speak_their_replies_in_their_own_voices_live` (the real
  `Playback` through the new append), `openai_synthesizes_russian_speech_live`.
- **Proposed, for the owner**: when a chunk's synthesis outlasts the sound queued
  when it began, ask for it again and take the first answer — it would have made the
  121.5 s a few seconds, at a second paid request for that chunk.

**Gates**: 4388 unit tests green, 299 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check` clean.

### Post-M9: a stalled speech request asked again (done)

The previous entry's live run found a request that took 153.5 s where 3–15 s is
usual — 121.5 s of silence no look-ahead hides, chunks being made one at a time. The
owner, 2026-10-24: "a second request when a chunk's synthesis takes longer than the
sound queued; take the first answer", a pull request of its own on top of
`fix/tts-pauses` ([tts-pauses.md](../research/tts-pauses.md) §6, F10–F14, the agent's
sub-decisions).

- **`synthesize_hedged`**: the chunk's request runs while the caller's tick keeps
  watching for the queue running dry; once it has run for `max(sound queued when it
  began, HEDGE_FLOOR)` — 10 s, without which every run's first chunk would go twice —
  the same chunk is asked again, once. The first answer that is not a refusal is kept
  and the other request **dropped**, which closes its connection; a refusal waits for
  the other request, both refused is the later refusal; a stop ends both. Telegram
  voice notes keep one request per chunk (F14): nobody hears a silence in a note sent
  whole.
- **The log**: `speech: a chunk's synthesis stalled; asking again` (how long it had
  run), `speech: a chunk asked twice is answered` (`by` which request, `ok`, after how
  long), `hedged` on the chunk's line and `hedges` in the run's summary — an extra
  request on the bill can be found.
- **Tests** (+7): on the paused clock — a 120 s stall asked again at the floor, its
  silence 11 s where it would have been 118, the second request's answer kept; a slow
  chunk the queue covers not asked twice; the first chunk under the floor not asked
  twice, past it asked; the original kept when it answers first; a refusal waiting
  for the other request, two refusals ending the run with the later one; a stop ending
  both; the session's 38 measured chunks asked for **once each**; the log lines. And
  through the real `OpenAiTts` client against a socket that never answers the first
  request: the second answer kept and the first connection **closed** (the server
  reads its end). Fifteen consecutive runs of the speech tests, no flake —
  `select!` takes ready branches in random order, so no test puts two events on one
  instant (the floor-length chunk of the earlier tests moved to 9 s for it).
- **Mutation check**, six mutants, all killed: floor 0, the queued sound ignored,
  never asked again, a third request, a refusal ending at once, the loser leaked
  instead of dropped (caught only by the socket test).
- **Live, GO** (`gpt-4o-mini-tts`, `onyx`, the sound on the clock): the smoke's reply
  — 5 requests, no silence, nothing asked twice (a 16.9 s chunk with 39.9 s queued
  was covered, so not asked again); the owner's reply — 15 chunks, **no silence in
  390 s of speech**, four 17–32 s chunks covered by the queue, the first chunk asked
  twice at the floor and answered at 11.0 s. The smoke now also fails a request that
  outlasted both the queue and the floor and was asked once.

**Gates**: 4395 unit tests green, 299 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check` clean.

### Post-M9: image generation — the stage-0 probe (done)
The probe of [image-generation.md](../history/image-generation.md) §8, before any
code — the owner's go, 2026-10-29. Its code is frozen as the tag
`probe/image-generation-stage0` (the unmerged `spike/image-generation-probe`);
the full record is §11 of the research.

- **The providers** (`tools/image_gen_probe.py`, standard library only, keys from
  the environment, pictures to a scratch folder): five prompts, one edit and one
  refused prompt each to Gemini `gemini-nano-banana-2.1` at `1K`, OpenAI
  `gpt-image-2.5-flare` at `medium`, xAI `grok-imagine-image-2.0` at `1k` and the
  gateway's `black-forest-labs/flux-3-image` at `1K`. Five of five and the edit on
  every one; **$0.97** in all. OpenAI is the cheapest — 439 output tokens for a
  1024×1024 picture, $0.013, where `gpt-image-2` at the same quality is published at
  $0.053 — and Gemini costs $0.039 with the thinking it cannot turn off. Gemini
  answers in JPEG with a thought signature of up to 3.2 million characters on the
  picture's own part, and drew the violent prompt as a softened "film still"; xAI
  refused it after 15.5 s with an error *string* and charged $0.04; the gateway's
  refusal names the vendor; FLUX.2, Recraft and MAI take no `resolution`.
- **The local models** (`src/app/orchestrator/tests/image_probe.rs`): the real
  agentic loop with the default profile's tools plus a stub `image_generate`
  (`OrchestratorDeps::extra_tools`), thirty conversations a model on the gate's own
  weights — Gemma 4 31B `q4_0`, Qwen 3.8 27B `Q4_K_M`, `llama-server` b11715,
  `-c 32768`. **GO on both**: asked, one call with a faithful prompt 10/10 (the
  shape asked for 4/4); not asked, 0/10 calls; a refusal relayed 5/5 with no
  picture described; a wrong picture caught 3/3 and a right one confirmed 2/2. After
  a refusal both models tried again with softened prompts, unasked — 13 and 16
  calls in five conversations, up to 7 in one — which is fork F10.
- **Gemma 4 answers in JSON after a tool's picture** —
  `{"action": "text", "action_input": "Here is your red fox…"}` — after an English
  request, 28 of 30 times; after a Russian one 0 of 9; Qwen 0 of 10. Interleaved
  controls: no picture 0 of 15, the picture re-homed into a user message 0 of 29.
  The picture inside the tool message is the cause, so `python_exec`'s charts and
  MCP screenshots meet it too — fork F11 and a roadmap item. A re-homed picture's
  label in the scaffold's language moved English replies into Russian (Gemma 11 of
  15, Qwen 3 of 9): the label must carry no language.
- **Met on the way.** `narrow_profile_to` is private to `tests/live.rs`, so a new
  test module inlines it. A live test's orchestrator starts with
  `Lang::default()` — Russian — so the scaffold the model reads is Russian unless
  the test says otherwise. `cyrillic_scan` decodes `\u` escapes in a Python
  source: the probe's Russian prompt went in as base64.
- **Back to the owner, decided the same day as recommended:** F3 re-opened → (a′),
  OpenAI's `gpt-image-2.5-flare` the default; F10 (a), a refusal stops drawing for
  the rest of the turn; F11 (a), tool pictures re-homed on every endpoint behind a
  language-free label, a PR of its own before stage 1. Nothing merged into the
  code; unit tests unchanged (4395 green, 299 `#[ignore]`).

### Post-M9: image generation — stage 1, the slot and the tool (done)
Stage 1 of [image-generation.md](../history/image-generation.md) §8, on the
owner's forks; the full record is §12 there, the contract spec §9.15.

- **What it is.** `image_gen` in the settings — off, OpenAI by default
  (`gpt-image-2.5-flare` at `medium`), a section per provider, `show_to_model` on,
  `max_per_turn` 4 — and a group of its own in *Tools*. Three clients in
  `shared/image_gen/` (OpenAI's generations and edits, Gemini's `generateContent`
  with `["IMAGE"]`, the gateway's `/images` sending only what the model's catalogue
  entry lists). `image_generate { prompt, aspect?, images? }` behind
  `ToolGate::ImageGen`: the original kept as a `generated` chat file
  `image-N.<ext>` (chats 6 → 7, a stamp), a copy shown to the model, a refusal an
  answer that stops the turn's drawing (F10), a ceiling per turn (F7), nothing
  offered to a woken turn or a background sub-agent, a turn from the phone kept.
- **Decided while building.** §6.1's `image_size`/`resolution` became one field,
  `quality` — what the provider's price is set by. The ceiling and the refusal live
  in `ToolContext::draws`, fresh with each turn's context and shared by a
  sub-agent's clone. The result names the file by the `#N` of `/file list` — the
  probe's measured line — which a new file does not shift, since files precede
  images in that list. The collapsed card is named by the file, read off the
  result's `#N image-N.<ext>`, so the call's record needed no new field. The free
  `N` is checked against the folder too, under any extension: a file a call wrote
  whose chat was not saved still owns its name.
- **Met on the way.** A `"notes.txt"` literal in a test failed the i18n gate that
  reads dotted literals as bundle keys. The settings dumps drifted by the section
  counts (Tools 33 → 41, Profiles 75 → 76) and were regenerated; their PNGs were
  not — Pillow is no longer installed here and the router's DNS does not resolve
  `files.pythonhosted.org`. A live smoke reading `chats/` meets each chat's `.bak`.
- **Live — GO.** The providers, each a 16:9 picture and its edit: OpenAI 11.7 s
  and 13.4 s, Gemini 12.2 s and 14.2 s (JPEG; thinking counted as output), the
  gateway's FLUX-3 24 s and 34 s at $0.048 each. Through the loop on
  `llama-server` (RTX 4090, `-c 32768`, vision projector) with OpenAI drawing:
  Gemma 4 31B `q4_0` and Qwen 3.8 27B `Q4_K_M` each drew the fox with one call and
  a 75–80-word description, changed it with one call naming `images: ["#1"]`, and
  answered in prose; both files listed as `generated`. About $0.30 spent.
- Unit tests 4443 green, 304 `#[ignore]` (three provider smokes and the loop's).

### Post-M9: image generation — stage 2, the phone (done)
Stage 2 of [image-generation.md](../history/image-generation.md) §8 — F9 as the
owner decided it; the full record is §13 there, the contract spec §11.13
(*Pictures it drew*).

- **What it is.** A turn from Telegram that drew answers with its words, then each
  picture as a photo (`sendPhoto`) under the chat file's name, *sending a photo…*
  while it goes up. The pictures are read off the turn's effects — `AddChatFile`
  of origin `generated` — before they land (`SeatReply`), read off the disk in a
  task of their own, and handed to the bot's sender as `Outbound::Photo`. However
  the turn ended, since each was paid for.
- **Decided while building.** What Telegram takes is the channel's to know, not
  the orchestrator's: `Outbound::Photo` carries the original's bytes and no type,
  and `features::bridge::telegram::photo` sends the original when its bytes say PNG
  or JPEG within 10 MB and 10 000 px of sides, else a JPEG copy at most 2560 px —
  a new `image_prepare::jpeg_copy`, since `prepare` keeps a PNG a PNG, which can
  stay over the limit. A photo that does not go is `PictureUnsent`: said to the
  phone (its words went without it) and in the terminal. The voice note's retry
  loop became one `retrying` both share; the fake's three waits became one.
- **Live — GO.** The bridge against the tests' Bot API, a live model on
  `llama-server` (RTX 4090), OpenAI drawing: "draw your lighthouse at dusk", then
  "make it night". Gemma 4 31B `q4_0` — 32 s and 31 s, the change by `#1`; Qwen
  3.8 27B `Q4_K_M` — 28 s and 25 s, the change by `tool-image-1.png`. Prose replies
  in character, the photos after the words and byte for byte the chat's files.
  About $0.10. Telegram itself the owner checked from the phone the same day: a
  self-portrait asked for came back as the words, then the photo, `image-1.png`.
- **Stage 1's open end closed.** The four settings PNGs it left are re-rendered —
  Pillow installed here again; the renderer first reproduced the committed images
  byte for byte from their old dumps, and of the ten shots the current dumps
  render (PNG and SVG each) only those four differed.
- Unit tests 4450 green, 305 `#[ignore]` (the phone's smoke).

### Post-M9: image generation — stage 3, xAI, the picker and the command (done)
Stage 3 of [image-generation.md](../history/image-generation.md) §8, and the last:
the track is complete. The full record is §14 there, the contract spec §9.15 and
§11.6.

- **What it is.** xAI draws — `grok` beside `openai`, `gemini` and `openrouter`,
  `grok-imagine-image-2.0` at xAI's own `auto` quality; its refusal, charged, says
  what it cost. Under `openrouter` the *Model* row opens the gateway's picture
  models (`GET /images/models`). And `/image generate [ratio] <description>` draws
  for the person with no model in between: kept in the chat's files as the tool
  keeps a picture, a copy staged for the next message as `/image paste` stages one.
- **Decided while building** (D1–D9 in §14, the owner's to review): `grok`, not the
  `xai` §6.1 sketched — the engine's mode and the stored key are spelt so; xAI's one
  field is `quality`, `auto` never sent, so `grok-imagine-image` (which takes none)
  draws; several pictures to change are named `<IMAGE_0>`… in a first line; the
  picker reads the picture route's own list, leaves out the six models that answer in
  SVG alone (the client cannot keep markup) and marks the two that cannot change a
  picture; the command is behind the same switch as the tool; a ratio may lead the
  description. The staged copy carries its file's id (`MessageImage::file_id`), so
  the chat's one numbered list shows the pair once — sent under the file's name it
  was a second item of the same name, and a handle by that name (the model's
  `images: ["image-3.png"]`) was refused by the shared-name rule. Matching by path
  was rejected: it breaks when the data folder moves. A picture that finds no room
  in the next message, or an engine without vision, is kept and not staged — it was
  paid for. The tool's file keeping became `store_drawn`, which both roads call.
- **Schema.** `image_gen.provider` may read `grok` with no settings step, since the
  section is in no release yet; the storage ledger names it at schema 7. `file_id`
  is written only when set and an older reader ignores it — no chat step.
- **A false alarm worth knowing.** The plural gate
  (`no_english_count_a_person_reads_comes_before_a_plural`) flagged
  "#{n} shows it": a verb in `-s` reads as a plural to it. Reworded around the count
  rather than taught the verb.
- **Live — GO.** xAI: a 16:9 fox 1280×720 JPEG for $0.04 in 9.4 s, its change
  $0.07, a change of two pictures at once $0.08. The picker's list: 56 of 62 offered,
  2 marked. The command on `llama-server` (RTX 4090, the projector loaded), then
  "what does it show?": Gemma 4 31B `q4_0` and Qwen 3.8 27B `Q4_K_M` each described
  the fox in prose (OpenAI drawing; Gemma with xAI too), and `/file list` listed the
  picture once. The tool through the loop with xAI drawing: one call to draw and one
  to change on each model, replies in prose. About $0.48.
- Unit tests 4467 green, 308 `#[ignore]` (xAI's client, the picker's list, the
  command's smoke).

### Post-M9: a word found nowhere no longer empties a search; two-letter words are searched (done)
- **Found in a live conversation** (2026-11-13, Gemini on a real profile). The model's
  first `chat_search` was a title plus a philosophical term and answered "no other
  conversation contains this". The title's two words matched 35 and 40 messages of other
  conversations; the term occurred in none. Every word must occur in one message, so one
  absent word zeroed the query, and the reply did not say which. The model retried with
  other words — a guessed round trip. Asked afterwards, it also named the second rough
  edge: words under three characters are ignored, so `AI` or a two-letter abbreviation
  from the user's story cannot be searched at all. The trigram index cannot hold them
  (research §5).
- **Relaxation, not OR.** A query of several words that finds nothing is now explained,
  in the same call (`features::chat_search::relax_query`): each word is counted; words
  found nowhere are **dropped and named** at the head of the answer and the rest searched
  again; when every word occurs but never in one message, the answer is the per-word
  message counts — they say which word to search by. An OR fallback was rejected: grouped
  by recency with trigram's weak `bm25`, a common word would bury the rare one.
- **Two-character words, as whole words.** `QueryWords` splits a query by what can answer
  each word: three characters or more → the index (unchanged, the same escaper the UI
  uses — `to_fts_query` is now `QueryWords::parse(..).fts()`); two characters → a
  whole-word check in Rust, case-insensitive, bounded by a non-alphanumeric character or
  the edge. Whole-word is not optional: as a substring the Russian two-letter abbreviation
  for AI is also a common case ending and would match nearly every Russian message. Single
  characters stay ignored (prepositions and initials far more often than terms). With a
  long word the index narrows and its hits are checked (read up to 4 000, since the check
  thins them); with short words only, `CacheDb::scan_messages_in` scans the scope's rows
  with an `instr` prefilter over every casing and the check as a callback — a text that
  fails it is dropped as it is read. `history_search` walks the folded range's blocks
  (`HistoryView::blocks`) instead. The snippet centres on what actually matched
  (`build_word_snippet`).
- **Code.** `features/chat_search.rs` (`QueryWords`, `has_whole_word`, `relax_query`,
  `build_word_snippet`, a whole-word arm in the matcher), `shared/storage/cache`
  (`scan_messages_in`), `features/tools/chats.rs` (`find_hits`, `count_hits`, `apart`),
  `features/tools/history.rs` (`folded_hits`), `features/compaction.rs`
  (`HistoryView::blocks`); `tool.chat_search.*`/`tool.history_search.*` — `dropped`,
  `apart`, `apart_missing`, the query parameter and `too_short` say the new rules — and
  `tool.search.word`/`word_count` in both bundles. Spec §9.11 and §6.7.
- **Tests.** Pure: word split, whole-word boundaries and case, the scan's needles, the
  relaxation's four outcomes over a toy index, the snippet centring on a whole word. The
  cache scan: scope, limit vs honest total, the index's blindness to two characters as
  the premise. The tools: a word found nowhere dropped and named (both tools), words that
  never meet answered with counts, a two-character word found as a whole word and not
  inside a longer word, mixed queries; the old "a two-letter preposition is too short" assertions now
  expect a search. Live: `chat_search_drops_an_absent_word_and_finds_a_short_one_live` dictates
  a two-letter abbreviation (only a scan can answer it) plus a word found nowhere.
- **Smoke — GO** (llama.cpp build 12352, RTX 4090, Gemma 4 12B it Q8_0 + bge-m3 Q8_0):
  the new smoke — one `chat_search`, the absent word named, the message found by the
  two-letter word, the code read out of that answer; the existing
  `cross_chat_search_answers_from_another_chat_live` and
  `history_read_back_answers_what_the_summary_dropped_live` stay green. Unit tests 4835
  green, 320 `#[ignore]`.

### Post-M9: the branches told to the tools, and a reader (done)

The fourth and last stage of the branches track (docs/research/chat-branches.md §9; the
tree and what `Ctrl+R`/`Ctrl+E` do with it are in [storage.md](storage.md)). Up to here
no tool reached a parked tail and none said there was one — the line is all the request,
the read-back pair, the cross-chat pair and the full-text index hold. The owner's F1
decision asked for two things on top of that: a read of a line says that the chat has
branches, and a separate tool reads them.

- **The design came first, as an addendum** (§9 of the research document), with five
  forks, all decided by the owner as recommended (2026-11-19): which answers say it —
  the two reads of a line, not the searches (G1); what the reader reaches — the open
  chat, and another chat on a turn that also crosses conversations (G2); the reader
  off by default (G3); nothing said on a turn without it (G4); no search in tails (G5).
- **Why off by default, and why not gated on the chat's state.** A parked tail is
  outside what the person sees in a feed — the boundary every tool kept — and since
  stage 3 it is also what they took back with `Ctrl+E` or had redone: with the reader
  on for everyone, a take-back would stop meaning "unsaid". The `history_read` rule —
  offered only while there is something to read — was the alternative, and was
  rejected: a tool that appears with a chat's first fork tells the model of the fork
  (the owner's D5: nothing about a fork enters the prompt), and the tool list is what a
  cached prefix begins with, so the first `Ctrl+R` in a chat would go out with nothing
  cached. So: a per-profile switch like `chat_read`'s, offered on every turn once on.
- **`branch_read`** (`features/tools/branches.rs`), one tool, three optional parameters.
  No `branch` — the list, in `/branch`'s order, an entry per tail: its address, the
  message number and variant, the cause in words, the date, its size, and two quotes —
  the first line of the last message it shares with the line it left, and its own
  first line. The quotes are there because the request carries no message numbers: `#11`
  is the feed's. `branch` — one tail as a transcript, through `HistoryView` and
  `paginate`, which `chat_read` uses. `chat` — another conversation's, resolved and
  guarded by `chats.rs` (`resolve`, `load_chat`), and only where the turn has the
  cross-chat snapshot: crossing conversations stays that pair's consent.
- **The address is `/branch N K`'s**, written `N/K`, so the person's "variant 1 of
  message 11" and the call are one figure; it means the same before and after a switch
  because a place's variants are ordered by their first message's time. A tail inside
  another — every variant of a redone reply, once the person forks above it — is the
  path from the line, `5/1 > 7/1`, which `/branch N K` does not reach. Read back as the
  integers of the text in pairs. A variant that names the text standing on the line, or
  inside a tail, is answered with where it is instead of "no such branch".
- **The open chat's tails are a turn snapshot** (`ToolContext::branches`, a
  `BranchShelf` built in `start_generation`), rendered to text when the turn starts —
  not cloned, since a message carries its images inline, and not read from the file,
  which can be behind the chat in memory. Built only for a turn that offers the reader
  in a chat that has tails.
- **The notice**: one line under the header of `history_read` and of `chat_read` —
  how many branches, that they are not in what was read, the call that lists them, and
  to read one only when the user asks. On every page, since a search hit sends a read
  to a page of its own; and only on a turn that offers the reader, which it names.
- **The switch says what it is.** A built-in tool's row had a label and no more; the
  panel under the list was the MCP tools'. `Tool::ui_note` → `ToolInfo::note` → the
  settings' bottom panel; `branch_read`'s is the one note there is.
- **Withheld from a sub-agent**, and its context drops the shelf and the flag, so a
  child's `chat_read` names no reader it does not have.
- **Tests.** The reader: the list by `/branch`'s figures, a tail and not the line, the
  line's own variant, a nested path, a detached and an empty tail, an unknown address
  among few and among many, an address across a switch, pages of the list and of a
  tail, another chat through the snapshot, a stale snapshot (another profile, hidden,
  the open chat), a transcript, the catalogue. The notice in both reads: said on every
  page, not said without the reader or without tails. Through the orchestrator, on a
  recording engine: a turn that offers the reader lists, reads, is told by `chat_read`
  and reads the other chat's — with nothing of a branch in the request; a turn without
  it is refused and told nothing; a sub-agent is told nothing (control: red without the
  reset). The settings: the note under the switch.
- **Found by the tests.** `tf` asserts that every argument is named by its template, and
  the three shapes of a list entry were filled from one list: the detached one panicked.
  Each shape now brings its own arguments and has a test that draws it
  (docs/lessons.md §7). The settings' screen dumps drifted by one — the sidebar counts
  the profile's rows — and were regenerated with their pictures.
- **Live — GO** (2026-11-19), `google/gemma-4-31b-it` and `google/gemini-3.5-flash`
  through the gateway — by the owner's word no local model for this check, the droplet
  has 8 GB. `a_parked_branch_is_read_when_asked_and_left_alone_when_not_e2e_live`, the
  chats written to disk first so the parked words are the test's own: an unrelated
  question and a `Ctrl+R` on it — no call to the reader, the parked reply in no
  request; "look at the earlier variant of that reply" — `branch_read`, the parked
  password in the answer; "read my other conversation…" — `chat_read`, the notice, and
  no further; "…it has a branch I set aside" — `branch_read` with `chat`, the tail's
  word in the answer. 14 s and 23 s. **Control red**: with the snapshot left out, the
  model reports "I couldn't find any alternative variants of that reply".
- **What the live run taught about the smoke.** With `chat_search` in the set, Gemma
  answered "where is the dock" from a search hit — correctly — and never read the line,
  so the smoke offers `chat_read` alone (docs/lessons.md §9). The Gemini API's
  OpenAI-compatible endpoint refused the `thinking` field the generic client sends;
  the gateway took both models.
- **A pty run of `mindfork demo`**: the settings' search finds `branch_read`, its row
  reads `[ ]  read the chat's parked branches`, and the note stands in the panel under
  the list.
- **The owner's look** (2026-11-19, Windows Terminal over SSH): the switch, its note
  and the reader in a chat of their own work as intended.
- **Docs.** Spec §9.17 (new), §9.3, §9.3.2, §6.7, §9.11, §11.6, §11.7; architecture §3
  and §8; ADR 0015 point 9; the manual; CHANGELOG; the roadmap (the track closed, search
  in parked branches left as an idea). Unit tests 5075 green, 327 `#[ignore]`.

### Post-M9: a search of the parked branches — `branch_search` (done)

The first of two stages of "search in parked branches"
([docs/research/chat-branches.md](../research/chat-branches.md) §10), which the owner
asked for on the day the branches track closed: optional, and off by default in the
settings. The design covers both halves — the assistant's search, built here, and the
person's (`Ctrl+G`, `/search`, the chat list's filter), which is next. Its forks H1–H3
were decided by the owner on 2026-11-19: both halves, as two stages; a tool of its own
and not a `query` on the reader; and a hit in the person's search opens the chat on its
line and switches nothing.

- **Why a search at all.** `branch_read`'s list shows each tail by its first line. A
  regenerated reply is a tail one message long, so the list often answers by itself —
  until a reply was redone a dozen times and the question is which variant proposed
  something. Then the model reads every tail, or guesses.
- **`branch_search`** (`features/tools/branches.rs`): `query`, `top_k` (5, at most
  20), `chat`. It searches the parked tails of one conversation — the open one from the
  turn's snapshot, another one from its file under the reader's rule — and never the
  line. A second switch of the profile, off, with a note of its own under it: a
  fragment of what the person took back is as much a consent as a page of it.
- **A tool of its own** (H2), the fourth pair of one pattern — `history_*`, `chat_*`,
  `attachment_*` — with the schema the other searches share. The other shape, a `query`
  on the reader, would have had no switch of its own, which is what was asked for, and
  would have made the reader one tool of four modes.
- **No index.** `cache.db` holds the lines; that is what keeps `chat_search` and
  `history_search` from returning what a fork cut, and it is not widened for a tool. The
  shelf of tails the reader pages (`BranchShelf`) now keeps each parked message's text
  beside the render, and `BranchShelf::matching` scans it with `QueryWords::matches` —
  new: the index's rule (three characters or more, a case-insensitive substring) and the
  whole-word rule for two characters, in one pure function. `relax_query` gives the
  search the other searches' answers for words that never meet and for a word no tail
  says.
- **It matches a message's text, not its rendered block.** The first design matched
  "what the reader returns". A block begins with the speaker's label, so a query for
  "user" would have matched every block in an English profile and, under the AND of the
  words, dropped the assistant's messages that held the rest. The text is what the
  index holds of a line; the render is asked only for the page
  (`HistoryView::locate`), and a tool result lands on the page of its call.
- **A hit**: the tail's address, cause and date as a heading, then role, date, page and
  a fragment. The page is the one `branch_read` returns the message on — a test reads
  it back.
- **Each of the pair names the other only where the turn has both** (spec §6.7). The
  search names the reader under its hits; without it, the person's `/branch`; for
  another conversation, nothing. The reader's list names the search. The two refusals
  that say what a tool does without `chat` name the calling tool, so each tool has its
  own (`Refusals`).
- **The snapshot is built for a turn that offers either tool**, and that broke a
  condition nobody had touched: `history_read` said "this conversation has branches;
  `branch_read` lists them" whenever the snapshot was there, because only a turn with
  the reader had one. It now asks for the reader as well (`ToolContext::branch_reader`),
  and a test holds a turn that has the snapshot without it (docs/lessons.md §4).
  `ToolContext::branch_search` is the flag the reader's list asks.
- **Withheld from a sub-agent**, whose context drops the shelf and both flags.
- **Tests.** The matcher. The search: a word past a tail's first line under the list's
  address; the page read back through the reader; the line never a hit; a two-character
  word as a whole word; words apart and a word found nowhere; `top_k`, its ceiling and
  the honest total; no tails, a query of single characters, an empty one; a tool
  result; a nested path; another chat through the snapshot, with every refusal naming
  this tool; the pair's hints with and without each other; the catalogue and the
  schema; the profile's language. Through the orchestrator: a turn that offers the
  search alone finds a parked word here and in another chat, is told nothing of a
  reader, and holds nothing of a branch in its request; a sub-agent is offered neither
  tool. **Control red**: with the snapshot built for the reader only, that test fails.
- **Live — GO** (2026-11-19), `google/gemma-4-31b-it` and `google/gemini-3.5-flash`
  through the gateway. `a_parked_word_is_found_when_asked_and_left_alone_when_not_e2e_live`:
  a chat written to disk whose one reply was redone four times, each variant opening
  with a line that says nothing, the third naming a call sign past it. An unrelated
  question and a `Ctrl+R` on it — no search, the call sign in no request; "one of the
  earlier variants mentioned a call sign — find it" — `branch_search`, and the call
  sign in the answer. Gemma asked for "call sign" at once; Gemini for "mooring" first,
  which no parked reply says, was told so, and asked for "call". 8 s and 14 s. The
  profile has the search and not the reader: with both, a model may list and read
  instead, and the assertion is about which tool is called (docs/lessons.md §9).
  **Control red**: with the snapshot left out, the tool answers that the conversation
  has no parked branches and the model reports it found none.
- **A pty run of `mindfork demo`**: the settings' search finds `branch_search`, its row
  reads `[ ]  search the chat's parked branches` under the reader's, and its note
  stands in the panel under the list.
- **The owner's look** (2026-11-19, Windows Terminal over SSH): the switch, its note
  and the search in a chat of their own work as intended.
- **Docs.** The research's §10 (new: the design of both halves, the forks, the stages);
  spec §9.17 (now of both tools), §9.3, §9.3.2, §11.6, §11.7; architecture §3 and §8;
  ADR 0015 point 10; the manual; CHANGELOG; PRIVACY (one line, two switches) and the
  pages made from it; the roadmap (half built); docs/lessons.md §4. The settings'
  pictures were regenerated: the profile has one more row. Unit tests 5090 green,
  328 `#[ignore]`.

### Post-M9: MCP — the result shapes the client lost, and why a server stopped (done)
- **Why.** The owner asked how MCP support could be improved. Revision 2026-07-28
  removed the `initialize` handshake the client is built on, so the first question was
  whether it still talks to current servers; the second, what the model loses today.
  Research and forks: [docs/research/mcp-2026.md](../research/mcp-2026.md); **user's
  decision, 2026-11-29: all five forks with the recommendations.**
- **The probe** (2026-11-29). The droplet has no Node, and downloading the runtime was
  refused in auto mode, so the reference **Python** SDK (`mcp` 2.3.0, dual-era) ran a
  fixture with one tool per result shape, driven by a raw replay of our wire and by the
  real `McpClient` from a temporary test. Over stdio both reference SDKs still serve our
  2025-11-25 handshake by default (Python picks the era from the first message; the
  TypeScript SDK's modern-only `legacy: 'reject'` exists on its HTTP handler only), and
  a 2025-era connection is sieved to that version's shapes — no compatibility repair
  due. Lost on the way to the model: an embedded resource (`[resource content
  omitted]`), a resource link (`[resource_link content omitted]`), a
  `structuredContent`-only result (`""`), an unserved `elicitation/create` (our `-32601
  method not found`, echoed by the server as the call's error — "no such tool"), and a
  server's stderr reason, drained at `debug` below the log's `info`, so neither the
  status nor the log had it.
- **What changed** (`shared/mcp.rs`). `parse_call_result`: a text resource is its text
  under `[resource <uri>]`, a binary one a line with URI, type and size; a link is a
  sentence naming it and saying its content is not included; `structuredContent` is
  compact JSON when no text block carries it (F3 — the SDK's typed return already
  sends both). `-32601` now names the method and why, and says a retry will not help.
  `StderrTail`: 40 lines per spawn, created by the manager's task so a failed spawn or
  handshake still has it; after a failure the task waits ≤ 1 s for the drain to reach
  EOF (stdout's EOF can come first), `stderr_cause` picks the line — npm's failure after
  `npm error code`, else the last exception header, else the last line that is not a
  frame, a caret, `Node.js v…`, npm's log pointer or a brace — and the failed start and
  the exhausted budget end their status with "— the server said: …"
  (`ui.err.mcp.server_said`), the tail logged at `warn`. Two latent drain defects
  fixed with it: the log's byte clip panicked inside a multi-byte character, and
  `lines()` ended at the first invalid UTF-8 — either way the unread pipe would fill
  and block the server.
- **Changed by measurement.** The agreed bracketed link line passed on Gemma 4 31B and
  failed on Gemini 3.5 Flash, which answered `report.md <file:`. Directly against the
  gateway, two questions × 4: the bracketed form 0/8 on Gemini (any scheme), a plain
  sentence or the block's JSON 8/8 on both; the `[resource <uri>]` header 6/6 on both.
  The sentence shipped; the table is in the research's F2, the trap in
  docs/lessons.md §9.
- **Tests.** The probe's recorded replies through the parser (a text and a binary
  resource, a malformed one, a link with and without its fields, structured-only, both,
  a null), the `-32601` message, the clip on a two-byte letter at byte 200, the cause
  picker on a Python traceback, a dotted exception, Node's CommonJS and ESM crashes,
  npm's 404 and its offline failure, a usage line and noise only (the Node and npm
  tails captured from Node v26.13.1 and npm 11.20.0 once the owner had installed Node;
  Node 26 ends the last stack line with `{`, npm 11 reports an unreachable registry as
  `npm error FetchError: …` with a stack inside the block — the picker read all six
  right as written), the tail's bound,
  a failed launch settling at once, and the exhausted budget carrying the reason.
- **Live — GO** (2026-11-29), through the gateway. `mcp_result_shapes_e2e_live`: a
  Python standard-library fixture embedded in the test returns a phrase, a number and
  a link token, random per run; `google/gemma-4-31b-it` 3 of 3, `google/gemini-3.5-flash`
  3 of 3 after the form change. `mcp_stderr_reason_reaches_the_status_live` (no model),
  a table through the real manager: a Python traceback ("… the server said:
  RuntimeError: FIXTURE_TOKEN is not set; …"), a Node crash in CommonJS and in ESM, and
  `npx -y` for a package that does not exist ("npm error 404 Not Found - GET …") — each
  case skipped where its program is not installed; all four green.
  `stored_env_secret_reaches_the_child_process_live` (Node) green after the change to
  `spawn`. With the owner's go-ahead for the two packages: the reference
  `server-everything` 2.4.0 (TypeScript SDK v2) took our 2025-11-25 handshake, and the
  real client read its resource references (text and binary), links, structured content
  and image as stage 1 renders them — it offers no elicitation tool to a client that
  declares none; `mcp_filesystem_e2e_live`, `gemma_reads_file_via_mcp_filesystem_server`
  (Gemma 4 31B) and `mcp_reconnect_live` on `server-filesystem` 2.4.1 green. **Control red**, both, on the parser before the change: the model wrote
  "Today's code word: [resource content omitted]" and an empty widget count; the status
  had only "connection closed by the server".
- **Docs.** The research (new); spec §9.6; architecture §3 and §8; CHANGELOG; the
  roadmap's MCP item, now ranked by the research's §6; docs/lessons.md §9. Unit tests
  5190 green, 325 `#[ignore]` on Linux (two new smokes).

### Post-M9: MCP — an edit restarts only the server it changed (done)
- **Why.** Stage 2 of [docs/research/mcp-2026.md](../research/mcp-2026.md) (§8).
  `McpManager::apply` cleared every slot, so any MCP edit — one server's command, a
  variable, a stored secret, a timeout — restarted every server. `is_current` compared
  the settings whole, pins included, and pins are written beside the settings by the
  orchestrator, so after a server's first pin every later MCP edit was a full restart.
  **Measured** before the change (two Python fixtures, only `a` edited): `b`'s process
  replaced, and a 5-s call on `b` cut with "connection closed by the server".
  **User's decision, 2026-11-30: F1-A and F2-A.**
- **What changed** (`app/orchestrator/mcp.rs`). `apply` works per server: a slot whose
  launch is unchanged (`McpSlot::same_launch` — command, arguments, `env`
  declarations, resolved values) keeps its process, connection, epoch and restart
  budget; `retune` takes the call timeout and result limit and, when they changed,
  wraps the tools again from the connection and catalog the slot now keeps
  (`registered`) — no restart (F1-A). A changed launch is stopped before the new one
  starts, in a fresh slot (budget cleared). Removed or switched-off servers are
  stopped, added ones started. An unchanged server that is down stays down (F2-A) —
  its row's reconnect or an edit to it brings it back. `without_pins` takes the TOFU
  pins out of the applied snapshot and of `is_current`. A secret stored for one server
  restarts that one alone.
- **Tests.** Two ready servers, one edited: the other keeps its epoch, status and tools,
  the edited one is `Connecting` in a new generation; a removed and a switched-off
  server stopped and only they; a timeout and limit change rebuilds the wrapper with
  no new generation; a failed unchanged server not retried, then started by an edit to
  it; a persisted pin is current and changes nothing; a secret for `a` restarts `a`
  and not `b`.
- **Live — GO** (2026-11-30, no model). `mcp_an_edit_restarts_only_the_server_it_changed_live`,
  two Python standard-library fixtures that report their pid and hold a call open:
  after an edit to `a`, `a` 1175569 → 1175571, `b` 1175570 → 1175570, and `b`'s 5-s
  call answered "waited". **Control red** on the code before: `b`'s pid changed and its
  call was cut. The smoke's first version held the call for 2 s and passed on the old
  code — the 3-s shutdown grace let it finish (docs/lessons.md §2). As a regression,
  all seven MCP smokes green in one run — `google/gemma-4-31b-it` through the gateway,
  Node v26.13.1, `server-filesystem` included.
- **Docs.** The research's §8 (new); spec §9.6; architecture §8; CHANGELOG; the roadmap;
  docs/lessons.md §2. Unit tests 5196 green, 326 `#[ignore]` on Linux.

### Post-M9: MCP — a changed catalog holds only the tools that changed, and names them (done)
- **Why.** Stage 3a of [docs/research/mcp-2026.md](../research/mcp-2026.md) (§9). The
  TOFU pin was one hash over the whole catalog: any change held every tool of the
  server, and the confirmation was blind — the held tools were registered nowhere, so
  even the profile's description panel had nothing to show. **Measured** on ten
  releases of `server-filesystem`, each `tools/list` taken over our handshake: the
  whole server held five times in four months, once for the `$schema` dialect key
  alone (all 14 tools, an SDK upgrade), once for two added tools. **User's decision,
  2026-11-30: F1-B, F2-A, F3, F4-A in two stages** — this is the first.
- **What changed.** The approved catalog's text is kept in `mcp/<server>.json`
  (`Paths::mcp_dir`, `JsonStore::{load,save}_mcp_catalog`; `McpToolInfo` is serde;
  backups pack `mcp/`), seeded into `McpManager` at startup (`with_approved`) and
  written by the orchestrator from `McpEventOutcome::record`, as the pin is.
  `features::tools::mcp::diff_catalog` compares by name — description and input
  schema, the schema without its top-level `$schema` — into added, removed and held
  (`ToolChange`: description, arguments, both, no record). On `Ready`: no pin → the
  first approval; nothing held → registered, the pin and record refreshed whenever the
  catalog differs from them at all; something held → the rest registered (`Ready`),
  the held in `PendingCatalog.held`, `Disconnected` only when nothing is left. No
  record → the whole pin decides (a match records in silence, a mismatch holds all as
  uncomparable). `confirm` registers everything and returns the hash and the catalog.
  The settings row: "… · held: a, b", the hint "changed tools held — Enter: confirm",
  the panel each tool with how it changed; with no record, a count. The whole pin
  keeps its formula, so an older build's check survives a downgrade; no schema step.
- **Tests.** The diff (the same catalog, added and removed, description, arguments,
  both, the dialect alone — and the legacy hash still seeing it —, no record); the
  manager (a changed tool held while the rest work, the confirmation, additions and
  removals passing with the pin and record refreshed, the dialect passing and moving
  the pin, an old pin upgraded on a match, everything held on a mismatch, a seeded
  record compared with); the storage round trip with a broken file skipped; `mcp/` in a
  backup; the row and its panel; the record written through the orchestrator.
- **Live — GO** (2026-11-30, no model). `mcp_a_changed_tool_is_held_and_the_rest_work_live`:
  a Python fixture approved at v1, restarted at v2 with `read`'s description changed
  and `copy` added — `write` and `copy` registered, `read` held as "description
  changed", all three after the confirmation, v2's text kept. **Control red** from a
  worktree of `main`: "the tool catalog has changed — reconfirm it in the settings",
  nothing registered, nothing named. As a regression, all eight MCP smokes green in one
  run (`google/gemma-4-31b-it` through the gateway, Node v26.13.1, `server-filesystem`
  included).
- **Docs.** The research's §9 (new); spec §9.6, §12.3; architecture §3, §8; install.md
  §4.2 (the catalog note, and the stderr and per-server notes from stages 1–2);
  CHANGELOG (Changed, Data); the roadmap; docs/lessons.md §3. Unit tests 5211 green,
  327 `#[ignore]` on Linux. The i18n gate caught "All {n} of its tools" — a count
  before a plural — reworded to "(tools: {n})".

### Post-M9: MCP — a window shows a held tool's old and new text before it is confirmed (done)
- **Why.** Stage 3b of [docs/research/mcp-2026.md](../research/mcp-2026.md) (§9, F4-A,
  decided 2026-11-30). After 3a the row named the held tools and how each changed, but
  their new text was seen only once confirmed — the confirmation of a possibly poisoned
  description was still made without reading it.
- **What changed.** `Enter` on a server row with held tools opens
  `screens/settings/review.rs` over the settings' content: the held tools on the left; on
  the right the selected one's change, its description as a word diff
  (`similar::TextDiff::from_words`: removed words struck out in the error colour, added
  ones underlined in the success colour) and its schema as a line diff of the
  pretty-printed JSON without `$schema`; with no approved text, the text as it is now.
  `Enter` confirms, `Esc` keeps them held, `↑↓` a tool, `PageUp`/`PageDown`/`Home` the
  text; the wheel scrolls under the pointer and a press selects — the mouse never
  confirms (the model picker's double click does; here the catalog is approved by a
  key). The keys sit on the bottom border while they fit, otherwise wrap across the
  window's last rows. The data rides the snapshot (`McpServerSnapshot.review`, built once
  in `PendingCatalog.review` by `catalog_review`); the confirmation names the catalog's
  hash (`ConfirmMcpCatalog { server, hash }` — intent and command), the manager refuses
  one no longer pending, and the window closes when a snapshot carries another. The
  row's static description, its hints and the help (`PageUp/PageDown`) now say Enter
  reviews. No sanitizing of the server's text: ratatui drops control characters when it
  writes a cell.
- **Tests.** The word diff (an appended sentence one added run, a replaced word struck
  and added, line breaks kept) and the line diff; the screen (Enter on the row opens the
  window and nothing is confirmed from the row, Enter in it confirms with the hash and
  closes, the keys walk and scroll, Esc closes with nothing confirmed, the window closes
  when the catalog under it changes, the drawn window read back — the appended sentence's
  cells green and underlined — and a press selecting a tool without confirming); the
  manager (a confirmation of a catalog no longer pending confirms nothing, and the old
  text is the approved one); the small-window gate gained the window — whole with its
  tool and keys, or the placeholder, at every size in both languages.
- **The pty run** (the real binary, a data root of its own, the Python fixture). Run 1 at
  v1: the catalog approved, `mcp/srv.json` and the pin written by the app. Run 2 at v2:
  "… · held: read"; Enter opened the window, `read — description changed`, the appended
  words read back green and underlined in the terminal (`fg=00cd00 underscore=True`),
  the unchanged ones default; Esc left it held; Enter, Enter confirmed — "tools: 3", v2's
  text in the record. **It found a defect every buffer test had passed**: measured on the
  whole terminal, the window's bottom edge lay on the settings' footer and one-column
  slivers of the dimmed fields showed at its sides as stray letters (`│r│`, `╯w`); it is
  now measured on the content area the settings' chrome hands back — with a margin at
  110×30, the whole content area with the keys wrapped at 52×16 (docs/lessons.md §5). It
  also caught the status row's description still saying "Enter confirms". As a
  regression, all eight MCP smokes green in one run (Gemma 4 31B through the gateway,
  Node v26.13.1).
- **Docs.** The research's §9.4; spec §9.6; architecture §3, §8; install.md §4.2;
  CHANGELOG (Added); the roadmap; docs/lessons.md §5. CLAUDE.md reached its 30 000-byte
  cap: the oldest track line (small windows, 2026-09-30) was dropped, as its rule says.
  Unit tests 5219 green, 327 `#[ignore]` on Linux.

### Post-M9: `mindfork import` refuses a message without text (done)

- **Where it came from.** Preparing release 0.30.0, the `Data` rubric's seed gave
  `content` for a message's text, as two releases' seeds had before it. `mindfork import`
  stored every message empty and still said *"Import complete: 1 profiles, 1 chats"*,
  exit 0 (release.md, "Release 0.30.0"). The roadmap took it as an **on demand** item
  (1033), and the owner chose the refusal over accepting `content` as a second spelling.
- **Why it was silent.** The format ([import-format.md](../import-format.md)) lists
  `text` without "opt.", but `ImMessage.text` was `#[serde(default)]`. The format also
  ignores unknown keys on purpose, to stay compatible with extensions. Together, a
  misspelt required key read as an empty value. A missing `role` never had this
  problem: an empty role is an unknown one, and that was always refused, with the
  chat's key and the message's number.
- **The change** (`features/import.rs`):
  - `text` is an `Option`, and `ImMessage::text` refuses its absence. The refusal uses
    `import.err.no_text`, or `import.err.text_as_content` when the message carries a
    `content` key. That key is read as `IgnoredAny` for this purpose only and is never
    taken as the text.
  - The role is checked first, since it says what the message is. A system message is
    checked too, because its text becomes the chat's system message.
  - An empty `""` is still a message with no text. `content` beside a `text` is an
    unknown field like any other.
  - No `version` bump: this enforces what the format already documents. `/export json`
    always writes the key (`to_import_json`), and the round-trip test is green.
- **Tests.** `rejects_a_message_without_text_with_location`, in `ru` and `en`: a `content`
  message, a message with no text, `"text": null` and a system message with only
  thoughts are each refused with their message's place. An unknown role is still named
  first. `an_empty_text_is_a_message` covers the valid cases. **Control red:** with
  `ImMessage::text` returning the old empty default, the first test fails.
- **Live, the built binary on a root of its own**:
  - the `content` file: exit 1, *"chat c, message #0: the text is under "content", but
    this format names it "text""*;
  - a file whose second message has no text: exit 1, naming message #1;
  - on both refusals the root held only what every start writes, the log and the
    dictionaries' README: no profile, no chat, no settings;
  - the same file with `text`: exit 0, both messages stored with their words.
- **Docs.** import-format.md (the strictness list, the example's `text` marked
  required); spec §12.2's import paragraph; CHANGELOG (Fixed); the roadmap item removed;
  docs/lessons.md §8. Unit tests 5228 green.

### Post-M9: Python sandbox — thirteen packages updated, and `setup` replaces an old version (done)

**What.** The owner asked whether Wasmer, its packages and the Python packages were worth
updating (2026-12-25). The answer, measured, came in three parts: the pure-Python packages
— yes, this entry; CPython — yes, a pull request of its own; the runtime — not yet (below).
Branch `fix/sandbox-package-updates`. A lock-list change by ADR 0005 §4, so no design doc.

**What was looked at.** Every row of the lock against PyPI's versions and advisories and
the WASIX index's listing.
- **Pure Python, 25 wheels**: 15 behind. Thirteen moved — pytz, tzdata, urllib3 (2.8.1),
  certifi, idna, charset-normalizer, soupsieve (4.1.6), networkx (3.7), pypdf (7.4.2),
  feedparser-sgmllib, fonttools, packaging, pyparsing. That closes 30 advisories: pypdf
  22, soupsieve 4, urllib3 3, certifi 1. Two stay: **mpmath** (sympy 1.14 requires `<1.4`)
  and **python-dateutil** (4.0 is a new major under pandas 2.3, and closes nothing).
- **Native, 9 wheels**: each is the newest stable build the WASIX index has. pillow 11.3
  has 56 known advisories and lxml 6.0 one, and there is no fixed build to move to. What
  they can reach is the guest, which holds the call's own files.
- **The runtime stays at 7.2.0** (7.6.0 is out). We run `--v8`, and both releases embed the
  same V8 build (`WEE8_RELEASE_VERSION` 11.9.7 in each `lib/api/build.rs`); the advisories
  between them are about the Singlepass and LLVM compilers, and the WASIX one says the CLI
  is not affected. The Linux archive grows from 257 to 331 MB, ~0.9 to ~1.4 GB unpacked.
  A new V8 was merged there on 2026-11-11 and reverted the next day; a release with it is
  what would make the move worth it.

**The defect found on the way.** `ensure_wheels` took a package for installed when its
*directory* existed. That was right while rows were only added, and this is the first time
one moved: `sandbox setup` on an installed sandbox would have said "already installed" for
all thirteen. `--force` was no way out — it unpacked the new wheel over the old files,
leaving the modules the new version dropped and two `.dist-info` directories.

**How.**
- `Wheel::is_installed` asks for `<name>-<version>.dist-info/RECORD`. The stem is the first
  two fields of the wheel's file name; checked against all 34 wheels, and in each `RECORD`
  is the last entry — so an unpacking cut short does not pass for a whole one either.
- `remove_installed` runs after the new wheel is downloaded and verified, before it is
  unpacked: the files the old `RECORD` lists, the `__pycache__` beside them, the
  directories that leaves empty, then the package's own directory whole. By `RECORD`
  rather than by top-level name, because a wheel makes more than its main directory
  (matplotlib: `pylab.py`, `mpl_toolkits`) and may share one with another package. A
  `RECORD` line that is not a plain relative path names nothing.
- The image the app runs is untouched until the new one has started, as before.

**Tests.** Five: every row yields a `<name>-<version>`; a package counts only at the lock's
version and whole; a replacement leaves exactly the new version, another package's files in
a shared directory included; a half-unpacked package is cleared; a `RECORD` cannot name a
path outside. **Control red**: the version check back to "the directory exists", the `RECORD`
not followed, and its path check dropped each fail the test that claims it.

**Live — GO** (Linux, wasmer 7.2.0, CPython as pinned). A sandbox installed by `main`'s
binary, then `sandbox setup` by this one: 13 packages fetched, 21 skipped, 35 s; its
`site-packages` came out identical, file for file, to one provisioned from nothing. All 19
`python::tests` smokes over the two. One script run on the old and the new packages —
pypdf reading, merging and encrypting a matplotlib PDF, eight selectors under two parsers,
networkx, idna, charset detection, time zones, pandas dates — printed the same but for one
thing: soupsieve 4 does not look inside a `<template>`, a break its changelog announces.

**A smoke that had been red on `main`.** `outputs_are_kept_from_a_real_sandbox` asserted
that a file written beside `/w/out` is *not* mentioned. Since 2026-10-13 it is named on
purpose; the unit tests followed and this one, which runs only with a sandbox, did not. It
fails the same on the old packages. The assertion now states the behaviour.

**Not in this track.** `setup` asks of the `wasmer` binary only whether it is there, not
which version it is: harmless while the pin stands, and part of moving it (the roadmap).
`networkx.pagerank` needs scipy, which the WASIX index still does not have.
Unit tests 5445 green, 331 `#[ignore]` on Linux.

### Post-M9: Python sandbox — CPython 3.13.15 in place of a release candidate (done)

**What.** The second part of the same review (the entry above). `PYTHON_PACKAGE` moves from
`python/python@=3.13.5` to `@=3.13.20`. Branch `feat/sandbox-cpython-3.13.15`, stacked on
`fix/sandbox-package-updates`.

**Why it was worth doing.** The package's number is not the interpreter's:

| Package | CPython | OpenSSL | SQLite | Size |
|---|---|---|---|---|
| `3.13.5` | **3.13.0rc2** (September 2024) | 3.5.1 | 3.50.4 | 44.7 MB |
| `3.13.20` | 3.13.15 | 3.6.3 | 3.53.3 | 61.7 MB |

Each asked of the running interpreter. The Phase 0 probe had recorded "3.13.0rc2" for the
package of the day; since the pin, the number in the pin was what everyone read.

**Why it could be done now.** The August 2026 builds (3.13.15–17) declare the
`wide-arithmetic` WebAssembly feature, and the V8 in wasmer 7.2.0 would not compile them.
3.13.18 and later do not declare it, and 3.13.20 starts on 7.2.0 as well as on 7.6.0 — so
the runtime did not have to move with it. That the feature was the cause is read from the
manifests, not isolated.

**What the new build brought.** A dependency: `wasmer/bash = "*"`. An image packed with it
was tried against a dead proxy on an empty cache and did not start — *Unable to find
"wasmer/bash@*" in the registry* — which would have taken the sandbox offline with the
network, and resolved an unpinned package online. `with_site_packages` leaves the
`[dependencies]` table out; without it the same image starts offline. What goes is a shell
for `subprocess`, which the sandbox never had.

**The native wheels carry over.** They were built for the older interpreter, so their
imports were compared with what each CPython build exports before anything was run: the same
few symbols are unresolved against both (the exception tags the linker supplies, and three
SharpYUV functions of WebP). Then they were run.

**Live — GO** (Linux, wasmer 7.2.0).
- `sandbox setup` over a sandbox on the old build replaces `python.webc` by itself, since
  its digest no longer matches: 38 s, no wheel fetched. From nothing: 51 s.
- All 19 `python::tests` smokes on the freshly provisioned one, and
  `live_the_registry_still_serves_the_pinned_python_build`. `runs_real_python_in_sandbox`
  now asks for `sys.version_info.releaselevel` and refuses anything but `final`.
- The previous entry's script prints the same, but for `html.parser` taking what is inside
  an `<iframe>` as text. The installed image printed it again with no network and an empty
  cache.
- A warm start 0.9 s against 1.0 s; `import numpy` 0.23 s against 0.38 s; pandas with
  pyplot 2.1 s against 2.6 s.
- **A failure that was the measurement's.** `a_timed_out_call_keeps_none_of_its_outputs`
  failed once, with the smokes split over two sandboxes at the same time. Its limit is 8 s
  and its script had not started: on this machine's disk a cold start takes 6.3–6.8 s on
  either build, and 12 s when two sandboxes are read together (measured with the files
  dropped from the page cache). Alone it passed every time.

**Left as it is.** The compilation cache keeps the old build's modules, ~75 MB, until the
sandbox directory is removed. Not run on macOS; on Windows the owner checked it after the
merge, the same day, and everything worked.

**Tests.** `the_image_manifest_drops_the_packages_dependencies`; the manifest fixture is the
new package's. Unit tests 5446 green, 331 `#[ignore]` on Linux.
