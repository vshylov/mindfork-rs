# mindfork-rs Specification

Engineering specification for **mindfork-rs** — a console (TUI) AI chat application in Rust for live, meaningful conversation with local **Gemma** and **Qwen** models.

This is **attempt #2**. Attempt #1 (`lamellama-rs`, a `gpui` + `gpui-component` GUI, `mistral.rs` engine) ran into two roadblocks: the rawness of `gpui` (building a genuinely nice interface is very labor-intensive) and weak Gemma 4 support in `mistral.rs`. So that path was shelved, and instead a **console application** is built on `ratatui`, with inference through a local OpenAI-compatible server (**llama.cpp `llama-server`**; `xinfer` was the original plan — see the historical note above).

The document is derived from the `lamellama-rs` specification (`D:\Projects\lamellama-rs\next_version_spec.md`): the domain model, profiles, per-profile memory isolation, state-ownership discipline, EOS handling, the tool roster, and the testing strategy **carry over as concepts**. The UI layer (`ratatui` instead of `gpui`) and the inference layer (a local OpenAI-compatible server instead of the embedded `mistral.rs` SDK) change, which entails a number of architectural consequences fixed below.

The document's purpose is to serve as the implementation baseline; it records the decisions made and the open questions.

> ⚠️ **Historical note on the engine.** The specification was originally written for
> the **`xinfer`** library, but it turned out too raw (incoherent output on Gemma 4,
> builds poorly on Windows). The project switched to **llama.cpp `llama-server`**; in
> external mode **any OpenAI-compatible server** works (vLLM, LM Studio,
> Ollama, …). The transport is the same OpenAI protocol, so the entire design below
> (streaming, sampling, EOS, "thoughts", client-side agentic loop, tool contract)
> remains valid and has already been brought up to date with the current engine. Specifics: the managed server is
> `llama-server` (`-m`/`-ngl`/`-c`/`--jinja`/`--reasoning-format`), the client is
> `OpenAiClient`, the supervisor is `LlamaSupervisor`, the settings are `EngineSettings`.
> Startup — in [docs/install.md §3](docs/install.md); see decision #1 in [§16.1](#161-accepted-decisions).

---

## Table of Contents

1. [Overview, goals, and differences from attempt #1](#1-overview-goals-and-differences-from-attempt-1)
2. [Technology stack and dependencies](#2-technology-stack-and-dependencies)
3. [Supported models and inference engine](#3-supported-models-and-inference-engine)
4. [Solution architecture (FSD-inspired)](#4-solution-architecture-fsd-inspired)
5. [Domain model and data storage](#5-domain-model-and-data-storage)
6. [Inference engine and the client-side agentic loop](#6-inference-engine-and-the-client-side-agentic-loop)
7. [EOS and stop-token handling](#7-eos-and-stop-token-handling)
8. [Sampling parameters](#8-sampling-parameters)
9. [Tool system](#9-tool-system)
10. [AI-companion profiles](#10-ai-companion-profiles)
11. [TUI: interface and interaction](#11-tui-interface-and-interaction)
12. [Configuration, portability, migration](#12-configuration-portability-migration)
13. [Security](#13-security)
14. [Testing strategy](#14-testing-strategy)
15. [Implementation stages and readiness criteria](#15-implementation-stages-and-readiness-criteria)
16. [Accepted decisions and open questions](#16-accepted-decisions-and-open-questions)
17. [Self-model (SelfModel)](#17-self-model-selfmodel)

---

## 1. Overview, goals, and differences from attempt #1

### 1.1. Vision

`mindfork-rs` is a cross-platform (**Windows, Linux**) console application for talking to local LLMs from the **Gemma** (3, 4) and **Qwen** (3.5, 3.6) families. The key idea carries over from attempt #1: instead of broad, shallow model support — **narrow but high-quality** support for two families, plus a set of **tools** that make the assistant smarter, more self-aware, and "more alive": RAG, notes, Python execution, web search (DuckDuckGo), introspection (reading/changing its own system message and sampling parameters, a sense of time) and — most importantly — `call_subagent` (spinning up a temporary subagent for a second opinion).

Why TUI: the interface ends up fast, predictable, and portable; the application can run in an ordinary terminal and in a **JupyterLab** terminal. That's why markdown rendering is **text-only** (no rendering to images), with **unicode approximation of LaTeX** (arrows and simple formulas stay readable). Mermaid diagrams aren't required yet.

### 1.2. Goals

1. **Quality support for Gemma 3/4 and Qwen 3.5/3.6** — correct chat templates, tokenization, reliable generation stopping, resistance to "self-truncation" on EOS-token text.
2. **Console UI on `ratatui`** — chat list, message feed with markdown, multiline input/editing, ru/en spellcheck.
3. **Inference through a local OpenAI-compatible server** (llama.cpp `llama-server`), which the application connects to over HTTP.
4. **Extensible tool system**, executed by a **client-side agentic loop** (RAG, notes, Python, web, introspection, `call_subagent`).
5. **AI-companion profiles** with a unique identifier; notes and RAG data are stored **separately per profile**.
6. **Increasing response "self-awareness"** through `call_subagent` and the assistant independently changing its own system message.

### 1.3. Differences from attempt #1 (`lamellama-rs`)

| Aspect | lamellama-rs (attempt #1) | mindfork-rs (attempt #2) |
|---|---|---|
| UI framework | `gpui` + `gpui-component` (GUI) | `ratatui` + `crossterm` (TUI) |
| Input/editing | `Input`/`TextInput` gpui-component | **own** multiline widget ([ADR 0001](docs/decisions/0001-ui-crates-ratatui-030.md)) |
| Markdown | gpui-component markdown rendering (incl. graphics) | **own** renderer on `pulldown-cmark` (text only) + unicode-LaTeX ([ADR 0003](docs/decisions/0003-own-markdown-renderer.md)) |
| Spellcheck | `spellbook` + gpui-component `diagnostics_mut` | `spellbook` + own TUI rendering/popup |
| Inference engine | `mistralrs` (embedded Rust SDK) | llama.cpp `llama-server` (external OpenAI-compatible **server**) |
| Tool-calling | mistral.rs **server-side** agentic loop (Rust callbacks in-process) | **client-side** agentic loop in the orchestrator |
| Web search / Python | built-in mistral.rs tools | **our own** implementations (reqwest+DDG, subprocess) |
| Embeddings (RAG) | mistral.rs `EmbeddingModelBuilder` (in-process) | `/v1/embeddings` on a **dedicated** embedding server (ADR 0002) |
| Architectural style | Cargo workspace, Clean Architecture (`llama-*`) | **FSD-inspired** modular structure (see [section 4](#4-solution-architecture-fsd-inspired)) |
| Platforms | desktop (gpui) | Windows + Linux (terminal, incl. JupyterLab) |

### 1.4. What carries over unchanged from attempt #1 (as concepts)

- Domain concepts: a chat as a list of messages; `System`/`User`/`Assistant`/`Tool` roles; a "thoughts" (CoT) field; a per-message Markdown mode; a snapshot of generation parameters in `Message.metadata`.
- The `Profile` entity with a `Uuid`, its own system message, display role names, a greeting, and a set of enabled tools.
- **Notes/RAG isolation by `profile_id`** (a storage invariant).
- **State-ownership discipline**: the orchestrator is the sole owner of `Chat`; tools read an immutable snapshot and never mutate the chat directly; a unidirectional UI ↔ backend data flow; `generation_id` guards against stale streaming events; the `Idle/Generating/Cancelling` state machine.
- EOS handling **by token id**, not by substring; no string stop sequences by default.
- The tool roster and `call_subagent` semantics (second opinion, no nesting allowed).
- Chat operations: create, rename, clone, (soft-)delete, regenerate the last response, take back the last exchange (with the text returned to the input box), edit a message in place.
- Per-profile sampling override priority (`Chat.sampling_override` → `Profile.default_sampling` → global default).
- Soft delete (`is_hidden`), portable storage next to the binary, a backup on save, single-instance enforcement, spellcheck (en_US, en_GB, ru_RU).

### 1.5. What is dropped / not carried over

- GUI (`gpui`/`gpui-component`) and graphical markdown rendering (LaTeX/mermaid to images).
- ~~User impersonation~~ — absent in attempt #1 and not originally planned here either, but **later implemented** in mindfork-rs (`Ctrl+U`, see [§11.8](#118-impersonation-writing-a-message-as-the-user)).
- An on-disk KV cache (we rely on the inference server's prefix caching).
- LoRA in the first version.
- The engine's built-in web/Python tools (we implement our own, since the inference server is external).

---

## 2. Technology stack and dependencies

### 2.1. Base stack

- **Language**: Rust (edition 2024). The skeleton already exists (`cargo new`, `mindfork-rs`).
- **Async runtime**: `tokio` (HTTP client to the inference server, background inference/tool tasks, managing the inference server child process).
- **TUI**: `ratatui` + `crossterm` (terminal backend; cross-platform, Windows + Linux).
- **Inference**: a **local OpenAI-compatible server** (`llama.cpp llama-server`; `/v1/...`); the application talks to it over HTTP. See [section 3](#3-supported-models-and-inference-engine).

### 2.2. Supporting crates (preliminary list)

| Purpose | Crate | Note |
|---|---|---|
| Multiline input/editor | **own widget** (`widgets/input_box.rs`) | The input box and in-place message editing. Off-the-shelf `tui-textarea`/`ratatui-textarea` are incompatible with ratatui 0.30 and don't support highlighting arbitrary ranges → [ADR 0001](docs/decisions/0001-ui-crates-ratatui-030.md). |
| Markdown in the TUI | **own renderer** (`pulldown-cmark` + `syntect`) | Markdown with tables, code highlighting, and theming; `ratatui-markdown`/`tui-markdown` didn't fit (no tables/math, ignores the theme) → [ADR 0003](docs/decisions/0003-own-markdown-renderer.md). Feed scrolling — `tui-scrollview`. |
| Word segmentation | `unicode-segmentation` | Splitting into words for spellcheck (Unicode word boundaries) and for unicode-LaTeX. |
| Spellchecker | `spellbook` | Hunspell-compatible, pure Rust. |
| HTTP client to the LLM | `async-openai` / `reqwest` | OpenAI-compatible client; extended for the server's non-standard fields (`reasoning_content`/`reasoning_effort`) via `serde`. In practice `reqwest` + our own types (`OpenAiClient`) were chosen. |
| HTTP (web tool) | `reqwest` | DuckDuckGo web search and page fetching. |
| Page content extraction | `scraper` / a `readability` crate | "Readable" web page text for the web tool (exact crate — at implementation time). |
| Serialization | `serde`, `serde_json` | Config and chats in JSON; tool schemas; request bodies. |
| Identifiers | `uuid` (v4) | `Profile.id`, `Chat.id`, `Message.id`, `generation_id`. |
| Date/time | `chrono` | Timestamps; the time tool. |
| DB (notes/RAG) | `rusqlite` + `sqlite-vec` | Embedded vector storage. |
| Errors | `anyhow` (application), `thiserror` (internal library modules) | |
| Logging | `tracing` + `tracing-subscriber` | Logging to a file next to the binary (stdout is occupied by the TUI). |
| Async streams | `futures` / `tokio-stream` | Streaming chunks from the inference server into the UI. |
| Cancellation | `tokio_util::sync::CancellationToken` | Stopping generation. |
| Single instance | `single-instance` (or a lock file/named mutex) | Enforcing a single running instance. |

> Exact versions are pinned via `cargo add` at implementation time. LaTeX→unicode (see [11.4](#114-markdown-cot-and-tool-blocks-latex)) is implemented via a custom substitution table or a lightweight crate — to be decided during implementation.

### 2.3. Optional features

- **GPU/CUDA** — pertains to building/running the **inference server** (`llama-server`), not our application: our application is an HTTP client and has no dependency on the ML stack. This is a significant simplification compared to attempt #1 (where `mistralrs` was pulled into the process with a CUDA build). Building/installing the server itself with CUDA/Metal is the user's/installer's responsibility.

---

## 3. Supported models and inference engine

### 3.1. Scope of model support

Target families (per requirements — **mandatory**):

- **Qwen** — 3.5, 3.6 (dense and MoE variants).
- **Gemma** — 3, 4 (including multimodal checkpoints — only text chat is used).

llama.cpp natively supports both families (as well as LLaMa, Mistral, GLM4, DeepSeek, Phi, and others — anything available as GGUF). Other models are "bonus" support, only if they work without extra effort on our application's part (it's model-agnostic at the OpenAI-API level). Narrowing to Gemma/Qwen concerns **verification quality** (templates, EOS, tool-calling, "thoughts"), not a hard ban on other models.

Formats and quantization are **entirely the inference server's responsibility**: GGUF (all quantization types), for llama.cpp — the model's built-in chat template (`--jinja` flag). Our application doesn't implement any of that; it only passes the user the server-launch parameters (see [3.4](#34-managing-the-server-lifecycle)).

### 3.2. The engine as a local server, not an embedded SDK

**Key architectural decision.** The engine is a **standalone HTTP server** (`llama.cpp llama-server`; default port `8000`) that serves an **OpenAI-compatible API** (`/v1/chat/completions`, `/v1/embeddings`, tokenizer endpoints). Embedding the model into our process (an rlib with candle/CUDA) is deliberately **not used** — that would bring back exactly the Windows build complexity the project is escaping. The supported path is precisely a server (CLI `llama-server -m <model.gguf> -ngl <n> --jinja`).

So `mindfork-rs`:

- **launches/uses the inference server locally** and talks to it over HTTP (`http://127.0.0.1:<port>/v1`);
- **runs the tool agentic loop on the client side** (in our orchestrator), not on the server. This differs from attempt #1, where `mistral.rs` executed Rust tool callbacks inside its own process.

Advantages of the decision:

- **Clean separation**: the application doesn't pull the ML stack (candle/CUDA) into its binary; a fast build, simple cross-platform support, GPU-free CI.
- **Full control over the agentic loop**: needed for stateful tools with profile/chat context (`profile_id`, a chat snapshot, effects sent back to the orchestrator), for `call_subagent`, and for memory isolation — all of these are awkward to implement as external MCP servers.
- **Model-source flexibility**: it's possible to connect to an already-running server (e.g. on another machine/port), and to any OpenAI-compatible one (vLLM/LM Studio/Ollama).

Drawbacks and how they're offset:

- HTTP/local streaming overhead — negligible on localhost.
- The inference server has to be installed separately (or shipped alongside) — addressed by configuring the binary path and a "connect to a running server" mode.
- `mistral.rs`'s built-in tools (web/Python) aren't available — **we implement our own** (see [section 9](#9-tool-system)).

> **Note:** the engine layer (`shared/api`) is hidden behind an `EngineBackend` trait, so the transport can be swapped (a different server, theoretically an in-process API) without touching the orchestrator — our agentic loop is already client-side.

### 3.3. Chat templates, "thoughts", tool-calling

- **Chat templates** are applied by the inference server (for GGUF — the model file's built-in chat template, `--jinja` flag). We pass messages structurally (`messages` with `system`/`user`/`assistant`/`tool` roles); formatting happens on the server.
- **"Thoughts" (CoT)**: for Qwen3/Gemma these are extracted either from a dedicated streaming field (`reasoning_content`; enabled in `llama-server` via `--reasoning-format`), or by parsing `<think>…</think>` markup out of the main stream. The "thoughts" parser lives in the engine layer during streaming (it can stitch tags split across a chunk boundary). See [6.5](#65-parsing-thoughts-cot).
- **Tool-calling**: the server supports OpenAI-compatible tool-calling (structured `tool_calls` in the response) and constrained/structured outputs (JSON Schema). We pass `tools` (OpenAI schemas) and `tool_choice`, get back `tool_calls`, **execute them ourselves**, and continue the dialogue (see [6.3](#63-client-side-agentic-loop)).

### 3.4. Managing the server lifecycle

Two modes (chosen in settings):

1. **Managed (default)** — the application launches a `llama-server` child process itself with the necessary arguments (`-m` GGUF, `-ngl`, `-c`, `--jinja`, `--port`, `--no-mmap`, etc. from the model settings — and, on a CPU-only host, the **batch**: the server looks at its queue between batches of `-b` prompt tokens, so a stopped or displaced stream holds its slot for one, 23 s at the default 2048 on a CPU-only host against 6.5 s at 256 for a seventh slower prompt processing, measured in [docs/research/cpu-batch.md](docs/research/cpu-batch.md) §3.1; the *Batch (-b)* field empty means auto — `-b 256 -ub 256` when GPU layers is 0 or the host is a Mac, whose Metal pays 1 % of its prompt speed to cut the wait from 4.35 s to 1.02 s on an M4 ([docs/research/macos.md](docs/research/macos.md) §14.7 D5), nothing passed otherwise, the line byte for byte what it was — and a typed number is passed as is with `-ub` clamped at 512; the embedding server keeps its own batch — and where the batch is **not** at that knee, a GPU host at its defaults or an external server the user launched, the app reads the server's own timing of every prompt — the compaction roll's, the three silent loops', a page summary's a tool asked for, the automatic title's and — on the shared engine — impersonation's included, the cold prompts a server that kept its cache still processes whole: a turn on a warm prefix 31 tokens, the roll 1466, a reflection's first round 2798, a page summary's head 3236 (a stream of the turn: its timing rides the tool's outcome, [docs/research/page-summary-usage.md](docs/research/page-summary-usage.md) §3.2), impersonation's whole conversation 10 642 — the largest a session makes, since nothing of a swapped conversation is in any slot's cache ([docs/research/oneshot-samples.md](docs/research/oneshot-samples.md) §2.1), measured in [docs/research/roll-timings.md](docs/research/roll-timings.md) §2.1 and [docs/research/loop-timings.md](docs/research/loop-timings.md) §2.1 — (`llama-server`'s `timings`, net of the prefix cache) and, once per server session, says in the feed how fast prompts are processed, how long a cancelled stream would hold its slot at the batch the server runs, and the one change — the *Batch (-b)* field, or `-b 256 -ub 256` on the launch line; nothing on a GPU's second, on the clouds, on an external server that is not a llama-server — one that does not answer llama.cpp's `/props`: Ollama sends the same timings, its first with the model's load in them, and takes no `-b` — or on a prompt too short to measure; [docs/research/slow-prefill-detection.md](docs/research/slow-prefill-detection.md)), waits for readiness (polling `/health`), connects. On application exit — cleanly stops the child process. Changing the model = restarting the server. Model-load progress is shown in the UI (parsing the server's stdout/stderr into a log panel — an analog of attempt #1's "View Init Logs"). **Preflight:** before launching, the model file's presence is checked — `spawn` of the child process succeeds even without the GGUF (it only fails if the binary itself is missing), and the server would then die during loading while the readiness probe waited pointlessly until timeout; so a missing/inaccessible file immediately yields `Disconnected` with a clear message instead of hanging in "connecting…". **Multi-file models:** weights too large for one file ship as `gguf-split` parts (`<name>-00001-of-00003.gguf`, …); the server is given the **first** part and reads the rest itself, by name, from the same directory, so the path is passed through untouched. What the preflight adds is the two failures the path alone hides — a part that is not the first (llama.cpp refuses it) and a part missing next to it (an interrupted download) — each named with the file to use or the file to fetch, rather than left to surface as the generic early exit. The part tail names a file, not a model, so it is also cut from the model name shown in the UI (`shared/gguf.rs`). **Early exit:** if the file is valid but the process dies *during* loading (a corrupt GGUF, out of memory), the child-process monitor task raises an `exited` signal that the readiness probe watches — it stops polling immediately with a clear error, instead of waiting for the timeout. When the process ended on llama.cpp's own refusal — its argument parser prints `error: invalid argument: --x` or `error while handling argument "-c": …` and exits at once — that line **is** the error (*"llama-server refused to start: error: invalid argument: --n-cpu-mo"*), cleaned of colour; the exit is announced only once the child's output has been read to the end (at most a second after the process is gone, so a grandchild holding the pipe cannot hold the probe), since the process's exit and its last line race. Otherwise the cause is the first **error-level record** llama.cpp logged in the burst it died in — `E CUDA error: …`, `E srv start: couldn't bind HTTP server socket, …`, a file that is not a GGUF — shown as *"llama-server stopped with an error: …"*: records under 2 s apart are one burst, its first the cause and the rest the aftermath, and a burst that ended more than 10 s before the exit explains nothing (a request error an hour into serving must not take the blame for a crash that prints nothing). One record is recognised and given its way out: CUDA's *the provided PTX was compiled with an unsupported toolchain* — the build carries no kernels for this GPU, only PTX for the driver to compile, and that PTX came from a newer CUDA than the driver knows; the runtime itself starts (minor-version compatibility), so `--list-devices` passes and the failure waits for the first kernel. Measured on a RunPod B200 (compute capability 10.0, a driver for CUDA 13.2) running the `cuda-13.4` build: both servers aborted at their warm-up. The message names a build for an older CUDA (`mindfork llama setup --backend cuda-12 --set-binary`) or a newer driver; the words are NVIDIA's, so if they change the hint goes and the record is still shown. A process the dynamic loader refused never ran: its one line (`…: error while loading shared libraries: <lib>: …`) is the cause, said as the missing library and, for OpenMP's `libgomp.so.1`, the package to install. An exit that logged nothing keeps the generic *corrupt GGUF or out of memory? — see logs*. **A port something already listens on** is refused before the spawn — after the preflight, so a missing model is said first — with the settings field that moves it (*Settings → Model/server → <tab> → Port*): the readiness probe cannot tell our server from whatever answers there, and on a RunPod pod, whose own `nginx` holds 8001, the stranger's `404` passed for a ready embedder while the child died on its bind, `Ready` reset the relaunch budget, and the child was relaunched 17 times in ten seconds. The one holder that is no stranger is our own server a restart is replacing: its handle is dropped and the kill lands a moment after the new launch, so a port held by a child of ours on its way out is launched onto as before (`PortLedger`). `mindfork setup --verify` makes the same check, its refusal naming the `--set` key instead. **The CUDA kernel cache** is the data root's: the child is given `CUDA_CACHE_PATH` = `data/cuda-cache/` unless the app's own environment names one, which it then inherits (`CUDA_CACHE_DISABLE` is the driver's and still applies). A card the build has no kernels of its own for compiles them from PTX at every start without a cache — about 60 s of a 93 s start on a RunPod B200 with `cuda-12.8`, 35 s once cached — and the driver's default, `~/.nv/ComputeCache`, is on a container's disk, which a pod clears at every stop, while the data root is on the volume. Imitated in Docker (a fresh container per start, the 4090 forced to compile with `CUDA_FORCE_PTX_JIT=1`): 39 s every start on 0.14.0, 39 s then 2 s with this. The same on every platform, though only a container gains from it; derived data, outside the backup's allow-list.

   **Raw arguments.** Each managed section — the assistant's, impersonation's and the embedder's — has an *Extra arguments* field (`extra_args`, a list stored as argv and edited as one command line through `shared::cmdline`: whitespace separates, `"…"`/`'…'` quote, no shell is involved), appended **last** to the line the fields build: the way to everything llama.cpp offers and the settings do not — `--n-cpu-moe N` or `-ot <regex>=CPU` for a large mixture-of-experts model on a small card (measured on gemma-4-26B-A4B Q4_1, `-c 16384`, an RTX 4090: 17.3 GB of VRAM at 142 tok/s on the GPU alone, 12.8 GB at 45 with `--n-cpu-moe 10`, 8.4 GB at 28 with `--n-cpu-moe 20`), `-t`, `--cache-type-k`, `-ub`, `--kv-unified-per-slot`. Changing it restarts the server. A repeated flag silently wins in llama.cpp — the last occurrence — and upstream has deprecated the repetition itself (`W DEPRECATED: argument '--port' specified multiple times`), so four kinds of flag are **refused** (`shared::api::llama_args`, the table read from build 11191's `--help`): (1) one a field of **the same section** writes, in any spelling (`-c`/`--ctx-size`, `--no-jinja`, `--port=9000`), the refusal naming the field — per section, so `-np` is the assistant's *Sessions* but free on the impersonation server, which shows no such field, and the embedder's section, which shows a model and a port, leaves `-c`, `-ngl` and `-b` to this field; (2) one the app's connection to its own child depends on — `--api-key`/`--api-key-file` (the server would answer `/health` and refuse everything else), `--api-prefix`, `--ssl-*`, `--embeddings` on a chat server, `--host` on the embedder, which the app binds to loopback itself; (3) one that turns the server into an agent with the host's hands — `--tools` (its `exec_shell_command`, `write_file`, …), `--agent`, `--mcp-servers-*`, the web UI's MCP proxy — a shell for whoever reaches the port, past every guard of the app's own tool layer; (4) one that has it fetch or route models by itself — `-hf` and its kin, `--model-url`, `--docker-repo`, `--models-dir`, the Hugging Face token — for the reason router mode is refused above. Kinds 2–4 name the way that works: start `llama-server` yourself and connect in External mode. The settings editor refuses on `Enter` with the reason in its title, and `ServerHandle::launch` asks the same question before anything is spawned, since `settings.json`, `mindfork setup --set` and a restored backup never meet the editor. The child's environment loses the variables of kinds 2–4 (`LLAMA_API_KEY`, `LLAMA_ARG_TOOLS`, `LLAMA_ARG_HF_REPO`, `HF_TOKEN`, …): llama.cpp reads `LLAMA_ARG_*` for every option and the child inherits the app's environment, so a refused flag must not come in by that door — and, measured, a `LLAMA_API_KEY` set for any other tool used to give a managed server whose `/health` said ok and whose every request was a `401`. Every other `LLAMA_ARG_*` stays: it is the process-wide route, reaching all three managed servers, and the command line beats it. What the field cannot check is whether llama.cpp takes the rest; a typo is the early exit above, in llama.cpp's words. Design, the security review and the measurements: [docs/research/managed-extra-args.md](docs/research/managed-extra-args.md).
2. **External** — connect to an already-running server (URL/port in settings; any OpenAI-compatible one); the application doesn't manage its lifecycle.

**The cloud modes have no lifecycle — with one exception.** `openai`, `gemini`, `claude`, `grok`, `deepseek` and `openrouter` ([8.2](#82-consequences), [ADR 0004](docs/decisions/0004-engine-contract-multi-provider.md)) launch nothing and load nothing. A model name and a key are required — without either the status is `Disconnected` with the reason, and no request is made — and otherwise the engine is `Ready` at once, unprobed. **The OpenRouter gateway is the one cloud that is asked before it is called ready** (`app::supervisor::spawn_key_check`): when the assistant's or impersonation's engine, or the embedder, is applied in that mode the status is `Connecting` while `GET /key` — the one request that says whether a key is good without spending anything — is asked **once**, with the key. Accepted → `Ready`. Refused (`401`/`403`) → `Disconnected` in the gateway's own words (*"OpenRouter refused the API key: User not found."*), so a bad key is the slot's status rather than the first message's error. Any other answer — an outage, a rate limit — judges nothing and is `Ready` too: the key was not refused, and a request will speak for itself. **No answer at all** (DNS, connect, TLS) is the one case that repeats: the status says why, and the question is asked again every 5 s until something answers — the recovery a machine that came back online needs. After the first answer nothing is periodic: a cloud is not watched. **The embedder in this mode is asked the same question, on the same terms** (`cloud_embed_setup`), where the other cloud embedders are `Ready` on a key and a model, unasked: a refused key is the embedder's status — the `emb` chip and the settings' status chip, which carries the gateway's sentence — rather than a `401` first met inside the result of whichever tool embedded first. The embedder's status gates nothing ([11.1](#111-screens-and-navigation)), so a call made on a refused key is still made, and fails in the gateway's words. llama.cpp's `/health` and `/props` are never requested in this mode — the host answers `404` to both — and the model's facts come from `GET /model/{slug}` ([6.7](#67-history-compression-rolling-summary)). The mode's settings are a section `openrouter` in each of the three slots (the model, the name of the key's environment variable, an optional base URL — `https://openrouter.ai/api/v1` when empty — and, for the assistant, `sessions` and `concurrent_calls`) and **one provider-wide section**, `openrouter: { attribution }`, for what belongs to no slot ([11.6](#116-the-settings-screen)); one stored key, `openrouter`, serves every slot ([ADR 0008](docs/decisions/0008-api-key-storage.md)). **The speech slot has the mode too** — `tts.mode`, with a section `tts.openrouter` of the speech slot's own kind (the model, the two voices, the name of the key's variable, the base URL; [11.9](#119-speaking-messages-aloud-tts)) — and it is the one slot in this mode that is **not asked about the key**: it has no engine and no status chip and nothing of it is applied, its client being built when `/tts` is typed, so a refused key is said by the first request, in the gateway's sentence. **The video slot reaches the gateway as well, by a selector rather than a mode** — `video.provider`, `gemini` (the default) or `openrouter`, with a section `video.openrouter` (the model, the name of the key's variable, the base URL) beside Gemini's fields, which stay where a file has always held them ([9.9](#99-watching-a-youtube-video-youtube_watch)) — and, like the speech slot, it is not asked about the key: its client is built with the tool registry and has no status, so a refused key is the first video's answer. With it the gateway serves **all five slots** — chat, impersonation, embeddings, speech and video — on the one stored key. `external` is unchanged and still reaches any gateway, this one included: the mode exists so that a local server and the gateway each keep their settings, and so that what `external` has to **infer** from a catalogue that answered, this mode is **told**. Design, measurements and the adopted forks: [docs/research/openrouter-mode.md](docs/research/openrouter-mode.md).

**Obtaining the binary.** Managed mode needs a `llama-server` on disk, and the app can fetch one: `mindfork llama backends` reads the llama.cpp releases, keeps the assets built for the running OS and architecture, and names the backend each was built with; `mindfork llama setup --backend <id>` downloads that one into `data/llama/<backend>-<tag>/`, verifies it against the sha256 the release publishes, unpacks it and then runs it to report the build number (which must equal the tag's) and the compute devices the backend found. A `--version` that exits non-zero is a **refusal**, not a version: on a bare `ubuntu:24.04` the dynamic loader's own line (`…: error while loading shared libraries: libgomp.so.1: …`) used to be shown as the version and the build installed, its server then failing at every launch; the refusal names the missing library — OpenMP's with its package on each distribution — and the staged download is kept, so the same command after installing it fetches nothing. `install.sh` installs OpenMP's runtime itself when the command it hands over to installs llama.cpp. The list of backends is **derived from the asset names**, not enumerated in our source — upstream renamed the AMD build (`win-hip-radeon-x64` → `win-rocm-10.0-x64`) and changed the Linux archive format (`.zip` → `.tar.gz`) inside fourteen months, so a fixed table would have gone stale twice; the parse is anchored on both ends (`llama-<tag>-bin-<os>[-<backend…>]-<arch>.<ext>`, an empty middle meaning `cpu`, which is how the Linux CPU build spells itself) and anything that does not match exactly is skipped rather than guessed at. A `cuda-*` backend is downloaded together with the release's separate CUDA-runtime archive, because without it the backend does not load and the server silently runs on the CPU. That archive's name is **derived too**, not formatted: upstream spells it without a build tag on Windows (`cudart-llama-bin-win-cuda-12.4-x64.zip`) and — since it began publishing CUDA builds for Linux, 2026-09-14 — with one, as a tarball, there (`cudart-llama-b11070-bin-ubuntu-cuda-12.8-x64.tar.gz`); formatting the first shape for every OS made `setup` refuse CUDA on Linux, naming a file that was never published. `--backend` also takes a **family** — `cuda-12` for the one `cuda-12.*` the build carries — because the minor in the name moves with upstream's toolkit (`cuda-13.3` became `cuda-13.4` inside twelve days) and a saved command line should outlive that; an exact id wins, a family ends at a token boundary, and one that matches two backends is refused with both named, never guessed. With no `--build`, the release is the newest of the last five that carries the named backend **whole** — with its runtime, when one is to be fetched: nightlies are published with no assets, or partly uploaded, often enough to matter (3 of the 40 newest on 2026-09-21). The version is the line of `--version`'s output that *begins* `version:` — not its first line, since newer builds log ahead of it — and a binary that runs but names no build number is reported as such rather than letting the check skip itself in silence ([docs/research/cloud-provisioning.md](docs/research/cloud-provisioning.md) §3.1). The requests carry **no credentials** — a `GITHUB_TOKEN` in the environment is not read, since no variable is ever read for a credential the user did not name (PRIVACY.md §3.8) — so behind a shared address GitHub's 60-requests-an-hour anonymous limit can refuse them, and the error says so in words. `--set-binary` writes the installed path into the managed configs after a successful install: `engine.managed.binary` always, `impersonation_engine.managed.binary` and `embed.managed.binary` only when they are empty — one install serves all three servers, but a path the user typed is a deliberate choice. The engine **mode is never changed**: `managed` is already the default ([12.1](#121-configuration)), so a config in another mode is one the user switched on purpose, and the command reports that state rather than undoing it. Like `sandbox setup --enable-python` it is long-form only and applied past the `?`, and it goes through the same two precautions every CLI write of user data takes — the ADR 0006 downgrade guard first, and language seeding when `settings.json` does not yet exist. `llama remove <id>` deletes an install, identified by its directory name or by a bare backend while that is unambiguous — two builds of one backend name neither, since guessing between them is how the wrong gigabyte is deleted. It reads `settings.json` and never writes it: a build any of the three managed fields points at is **refused** unless `--force`, because removing it silently would leave them aiming at nothing and the failure would surface only at a later launch. There is deliberately no `--all` and no automatic prune — the build worth deleting and the build the user was about to fall back to are indistinguishable from here. Design, the measured release surface and the forks: [docs/research/llama-cpp-download.md](docs/research/llama-cpp-download.md); the user-facing description — [docs/install.md](docs/install.md) §3.1.

**Provisioning in one command.** `mindfork setup` composes the two downloads with the write they leave to the settings screen — for a machine that is new every time (a rented GPU box, a container), where that screen is reached last and on a meter. Every option is one optional step: `--sandbox` (`sandbox setup --enable-python`), `--llama <backend>` (+ `--llama-build`), `--model`, `--mmproj`, `--embed-model`, `--ctx`, `--ngl`, `--set KEY=VALUE` for any other field by its path in `settings.json`, and `--verify`; with none it prints its help and exits `2`. **It writes, where the environment variables override**: `MINDFORK_MODEL` and its kin win over `settings.json` on every launch, in memory, and become permanent by accident the first time the settings screen saves — so what `setup` sets is what that screen shows, and what the user changes there afterwards sticks. The order is the contract: (1) the settings half is applied to the in-memory config and **validated before the first download** — a model or embedding-model path goes through the launch's own preflight (the file exists; a multi-file GGUF is named by its first part with the rest beside it), the projector must exist, relative paths are stored absolute, and a typo therefore costs nothing; (2) the downloads, each of which **may fail without stopping the rest** — at an hourly rate a chat without Python beats no chat — and only a step that succeeded contributes its setting (`tools.python_enabled` is never turned on without the sandbox's assets, ADR 0005 §5); (3) **one** write, through the two precautions every CLI write of user data takes, and only when the config differs from what was loaded, so a re-run on a provisioned machine touches nothing; (4) `--verify`; (5) a per-step summary and a non-zero exit if anything failed. Naming a model **is asking for managed mode**: `--model` sets `engine.mode = managed` and `--embed-model` sets `embed.mode = managed`, each reported with the mode it replaced — unlike `--set-binary`, which leaves the mode alone, because here the user named the engine they want. **No binary path is written**: the empty field already resolves to the build installed last and stays right when a newer one arrives; the single exception runs the other way — after a successful `--llama`, a managed binary path that carries a directory separator and names **no file** (a path restored from another machine: `C:\llama\llama-server.exe` on a Linux pod, which `Path` there reads as one file name) is cleared and said so, while a path that names a file, and a bare name the OS resolves, are the user's and stay. `--set` reads the value as a JSON literal when it parses as one and as text otherwise, retrying a literal that does not fit **as the text it was typed as** (`model_name=4` is the name "4"); what makes it safe to offer is a round trip — every config struct is `#[serde(default)]`, so an unknown key deserializes away **in silence** and a typo would "succeed" — the document is taken through the config's own types and back, and the key must still be there with the value given (numbers compared with a tolerance, since an `f32` field returns the nearest `f32`). `schema_version` (the migrations', ADR 0006) and `api_keys` (the machine-encrypted store, ADR 0008 — and a key on a command line lands in a shell history) are refused. `--verify` starts **what the app will start** — the supervisor's own `managed_config`/`managed_embed_config` through `ServerHandle::launch` and `wait_until_ready`, same timeout — with the chat and embedding servers up **at the same time**, since whether both fit the card is one of the questions; it reports the time to ready and what `/props` says (context, vision, slots), then stops them. A port something already listens on is **refused rather than probed**, because a readiness probe cannot tell our server from that one; an engine in a cloud or external mode, and an embedder nobody configured, are skips, not failures. Design and forks: [docs/research/cloud-provisioning.md](docs/research/cloud-provisioning.md) §4; the user-facing description — [docs/install.md](docs/install.md) §3.3.

Parameters:

- Path to the `llama-server` binary (managed mode) — in settings, and **resolved** rather than taken literally (`features::llama_setup::resolve_binary`, `app::supervisor::BinaryLookup`). A value with a directory part is used exactly as written and never second-guessed — a typo must surface as the preflight's "file not found", not as a silent launch of something else. A bare name (`llama-server`) is looked for **next to the application binary** first and otherwise handed to the OS, i.e. `PATH`; that order costs one `stat` instead of a `PATH` walk of our own, prefers what ships beside the app to whatever the machine happens to have, and makes the platforms agree (Windows' `CreateProcess` already searches the calling image's directory, Unix's `execvp` does not). **An empty field is not "unconfigured" but "find one"**: the build `mindfork llama setup` installed **last** under `data/llama/` ([3.4](#34-managing-the-server-lifecycle) above), otherwise a `llama-server` sitting next to the application, otherwise nothing — and only then `NotConfigured`. **A managed engine with no model file is `NotConfigured` too**, and for a sharper reason than symmetry: a recent `llama-server` started without `-m` does not fail but comes up in **router mode** — `/health` answers `ok`, so the app would report the engine ready, `/props` gives a context window of `0`, every completion comes back `400 "model name is missing from the request"`, and `models_autoload` would have the server fetch a model from Hugging Face if a name happened to match. Managed mode offers router mode nowhere, and `llama-server` has no flag to refuse it, so the refusal is the app's, before the process starts ([docs/research/robustness-and-defaults.md](docs/research/robustness-and-defaults.md) §2.1). Last-installed, not newest-tagged: ordering by build number would move a user from `vulkan-b10871` to `cpu-b10883` — off the GPU — because the CPU build happened to be published later, whereas what they last ran `llama setup` for is what they meant. The same resolution serves the impersonation server and the embedder, since one install runs all three.
- One loaded model instance. How many request streams the app keeps open against it at once is the engine section's **`sessions`** setting ([11.6](#116-the-settings-screen)), **1 by default** — the main agent and its subagents take turns, which is what a consumer PC wants. Above 1 a managed server is launched with `-np N --kv-unified`: N slots over the one context pool `-c` sizes, the shape llama.cpp itself picks when `-np` is not given (four slots, unified — its default since December 2025), so the pool costs no more memory; what N sessions cost is sharing it — and the app keeps that sharing within the pool: every stream of a turn **reserves** what it will occupy (its prompt, estimated and calibrated by the turn's own exact usage, plus its reply cap) and **waits** for room when the streams already open would not leave enough, since the server ends *every* running conversation at once when they outgrow the pool together ([6.3](#63-client-side-agentic-loop)). Design and measurements: [docs/research/parallel-subagents.md](docs/research/parallel-subagents.md); the reservation — [docs/research/admission-by-budget.md](docs/research/admission-by-budget.md).

---

## 4. Solution architecture (FSD-inspired)

### 4.1. Choice of style

Per requirements, **Feature-Sliced Design (FSD)** is preferred — it's convenient for development by AI agents thanks to explicit, narrow "slices" with one-directional dependencies. FSD is a frontend methodology, so here it's applied **in adapted form**: the layers organize **modules inside a single binary crate** (a simple build matters for iterative agent-driven development), and heavy/independent parts can later be split out into workspace crates without changing the boundaries.

### 4.2. Layers (top to bottom; dependencies point only downward)

```
src/
├─ main.rs                  # thin entry point: terminal init, tokio, single-instance, app::run()
├─ app/                     # composition: the TUI event loop, screen routing, DI, the session orchestrator
│  ├─ orchestrator.rs       #   owner of the domain state (SessionState), the generation state machine, the agentic loop
│  ├─ events.rs             #   AppCommand (UI→orchestrator), AppEvent (orchestrator→UI)
│  └─ runtime.rs            #   the tokio ↔ TUI-loop bridge (channels), inference-server management
├─ screens/                 # (FSD "pages") whole screens
│  ├─ chat.rs               #   the chat screen
│  └─ settings.rs           #   the settings screen
├─ widgets/                 # (FSD "widgets") composite UI blocks
│  ├─ chat_list.rs          #   the chat list: search, sorting, renaming
│  ├─ message_feed.rs       #   the message feed: markdown, thoughts, tool blocks, scrolling, word wrap
│  ├─ input_box.rs          #   our own multiline input (ADR 0001): word wrap, cursor, spellcheck indication
│  ├─ status_bar.rs         #   model/tokens/profile/server state
│  └─ dialogs.rs            #   modals: confirmations, profile picker, spellcheck-suggestion popup
├─ features/                # (FSD "features") user scenarios as pure logic (one action each);
│  │                        #   send, regenerate and take-back are orchestrator handlers (app/orchestrator/generation.rs)
│  ├─ chat_search_sort.rs   │  rename_chat.rs       │  chat_export.rs
│  ├─ backup.rs             │  compaction.rs        │  ui_command.rs (the typed routes)
│  ├─ spellcheck/           #   segmentation, checking, suggestions, personal dictionary
│  └─ tools/                #   the registry (mod.rs) and tool implementations (client-side)
│     ├─ rag.rs             │  notes/   │  python.rs   │  web.rs   │  fs.rs   │  code.rs
│     ├─ introspection.rs   │  subagent.rs   │  dialogue.rs   │  mcp.rs
├─ entities/                # (FSD "entities") domain types (no I/O)
│  ├─ profile.rs  │ chat.rs │ message.rs │ note.rs │ rag.rs │ sampling.rs
└─ shared/                  # (FSD "shared") infrastructure and utilities
   ├─ api/                  #   the engine: the OpenAI client (the EngineBackend trait + HTTP implementation)
   ├─ storage/               #   repositories: JSON (config/chats/profiles) + SQLite (notes/RAG)
   ├─ config.rs             #   settings.json, schema versioning
   ├─ markdown.rs            #   markdown rendering + unicode-LaTeX approximation
   ├─ wrap.rs                #   column-based word wrap (unicode-width) for the feed/input
   ├─ keymap.rs  │ theme.rs │ paths.rs │ error.rs
```

The diagram is the shape, not the inventory: the full module map with its invariants is [docs/architecture.md](docs/architecture.md) §3.

FSD dependency rule: `app → screens → widgets → features`, and under them the bottom pair `entities` and `shared`, which see each other (the storage and the engine's wire read and write the domain types; the domain types take their settings and locale from `shared`). A layer never imports a layer above it. The rule is gated in CI — `tools/layer_check.py`, test code and comments exempt ([docs/research/fsd-layer-gate.md](docs/research/fsd-layer-gate.md)). Cross-cutting infrastructure (the engine, storage) lives in `shared` and is exposed to the orchestrator/features via traits.

> Note: the "engine" and "storage" are backend cores living in `shared/api` and `shared/storage`. Pure FSD doesn't have such layers; this is a deliberate adaptation here. If desired, they can easily be split out into separate workspace crates (`mindfork-engine`, `mindfork-storage`, `mindfork-spell`) — the boundaries allow it.

### 4.3. Mapping to attempt #1's layers

| lamellama-rs (crate) | mindfork-rs (layer/module) |
|---|---|
| `llama-core` | `entities/` |
| `llama-app` (orchestration) | `app/orchestrator.rs` + `features/` |
| `llama-engine` (`mistralrs`) | `shared/api/` (`OpenAiClient`) |
| `llama-tools` | `features/tools/` |
| `llama-storage` | `shared/storage/` |
| `llama-spell` | `features/spellcheck/` |
| `llama-ui` (`gpui`) | `screens/` + `widgets/` |

### 4.4. Execution flows and UI ↔ backend state

The discipline from attempt #1 carries over (it's UI-agnostic), but **the bridge is simpler**: `ratatui` has no executor of its own — there's one rendering thread and an ordinary `tokio` runtime.

1. **Single source of truth** — the orchestrator (`app/orchestrator.rs`): it owns `SessionState` (chats, profiles, generation statuses), and is the sole writer to `shared/storage`. The UI holds a read-only projection, updated only by `AppEvent`s.
2. **Unidirectional flow**: UI → orchestrator sends `AppCommand` (SendMessage, Cancel, RegenerateLast, DeleteLast, EditMessage, SwitchChat, RenameChat, DeleteChat, …); orchestrator → UI sends `AppEvent` (ChatUpdated, GenerationStarted/Chunk/Thoughts/ToolProgress/Finished/Cancelled, Error, ServerStatus, …).
3. **Command serialization**: the orchestrator is a single `tokio` task with an `mpsc` queue; commands are processed strictly sequentially.
4. **`generation_id`**: each generation run gets a `Uuid`; every streaming event carries `(chat_id, generation_id)`; events with a stale id are dropped (the classic "Stop → immediately Regenerate → the old stream's tail arrives late" race is closed). Per-chat state machine: `Idle → Generating{id} → Cancelling → Idle`.
5. **State-based command validation** (defense in depth): the UI blocks disallowed actions based on status, and the orchestrator additionally rejects inapplicable commands.

#### 4.4.1. The TUI loop and asynchrony

```
            ┌──────────────── main thread (render loop) ─────────────────┐
crossterm   │  poll input → AppCommand (mpsc → orchestrator)             │
  events ──▶│  drain AppEvent (mpsc ← orchestrator) → update view-model  │
            │  ratatui draw(view-model)                                  │
            └────────────────────────────────────────────────────────────┘
                         ▲ AppEvent                     │ AppCommand
                         │                              ▼
            ┌──────────────────── tokio runtime ────────────────────────┐
            │  orchestrator task: state machine, agentic-loop            │
            │   ├─ EngineBackend (HTTP stream to the server /v1/chat/...) │
            │   ├─ tools (rag/notes/python/web/introspection/subagent)   │
            │   └─ storage (JSON + SQLite)                                │
            │  llama-server child-process supervisor (managed mode)      │
            └────────────────────────────────────────────────────────────┘
```

- The render loop **is never blocked**: input is polled with a timeout (`crossterm::event::poll`), events are drained non-blockingly (`try_recv`). Rendering is **change-driven** (a `dirty` flag): a frame is produced only when an orchestrator event was applied, a terminal event arrived (input/mouse/resize — not a key's release or a pointer moved with no button held, which the input reader drops: nothing answers them, and the Windows console reports every movement), a dictionary reloaded, or spellcheck highlighting was recomputed. Nothing is redrawn while idle — otherwise `ratatui` would reposition the cursor (`frame.set_cursor_position`) on every tick, and terminals (especially Windows Terminal) reset the blink phase on every move → the cursor would blink more often and unevenly. The loop body still runs every tick regardless (the `poll` timeout), which is what wakes up debounced deferred actions (the spellcheck recheck): they run inside the loop, and `dirty` is only raised when the result actually changed. The one timer-driven animation is a **spinner** (the indexing banner, the impersonation preview): its glyph is a function of time, one step per `SPINNER_STEP` = 200 ms (`shared::ui::Spinner`), and it raises `dirty` only when the glyph would change — never on every tick. The step is bounded from below by the terminal, not by taste: Windows Terminal re-finds the URLs it detects in the text only after 100 ms of quiet output (a debounce), so a spinner drawn every 50 ms tick kept each detected link where it stood before the banner's row moved the feed — the hover underlined the line below it and offered its text as the URI (`Invalid URI`). A compile-time assert keeps `SPINNER_STEP - TICK` above those 100 ms.
- A frame is applied **atomically** — synchronized output (DEC private mode 2026): `run_loop` wraps `terminal.draw` in `BeginSynchronizedUpdate`/`EndSynchronizedUpdate` (CSI `?2026h`/`?2026l`); the terminal buffers everything in between and shows the frame as a whole. Without this the hardware cursor would "jump" during streaming/animations: ratatui writes the frame diff while the cursor is visible (the terminal cursor is the write position) and only afterward, in separate writes, moves it back to the input box (the backend's `show_cursor`/`set_cursor_position` are `execute!` calls with an immediate flush; a large diff is also chunked by stdout's small buffer), so the terminal's asynchronous rendering could show the cursor on the diff's last-written cell — the token counter during generation (the status bar at the bottom is written last) or the RAG banner's spinner. Support: Windows Terminal ≥ 1.18 and all modern emulators; terminals without support (conhost compat mode) ignore the unknown private mode — a graceful degradation (the jump remains, as before). Draw errors are propagated after the mode is lifted; `?2026l` is duplicated in the panic hook and on exit (a panic inside `draw` won't leave a frame frozen). Residual behavior: `ratatui` unconditionally sends `show`+`MoveTo` every frame, and WT resets the blink phase on every move — during an active stream the cursor in the input box looks "solid" (not blinking); this is prior behavior, with the jumps gone.
- Inference and tools run in `tokio` tasks; only owned values (clones/snapshots) reach the UI — there are no memory races by construction (`Send` bounds on the channels).
- Cancellation — a `CancellationToken` that aborts the HTTP stream; the partial response is captured.

#### 4.4.2. `Chat` ownership and tools (a simplification vs. attempt #1)

Because the **agentic loop is client-side** and is run by the orchestrator itself (sequentially, between HTTP rounds), the elaborate deadlock protection from attempt #1 (the `ChatEffect` channel, the ban on reentrant locks during server callbacks) **is simplified**:

- Tools have no access to `Chat`. They receive an **immutable snapshot** `ToolContext` (see [9.2](#92-the-tool-contract)) and return `ToolOutcome { result: String, effects: Vec<ChatEffect> }`.
- The orchestrator invokes the tool with `await`, gets the result, **applies the effects to `Chat` itself** outside any locks (it's the sole owner), and continues the loop. The `ChatEffect` channel isn't needed — effects are returned by value.
- The deadlock-freedom property is trivially preserved: no shared mutable locks on `Chat` exist; the cycle "engine → tool → chat lock" is impossible.

---

## 5. Domain model and data storage

### 5.1. Core entities (`entities/`)

Conceptual definitions (exact field names — at implementation time); types are `serde`-serializable. Identical to attempt #1 (section 5 of its specification):

```rust
pub enum MessageRole { System, User, Assistant, Tool }

pub struct Message {
    pub id: Uuid,
    pub role: MessageRole,
    pub text: String,
    pub thoughts: Option<String>,           // the reasoning (CoT) block
    pub tool_calls: Vec<ToolCallRecord>,    // tool calls in this message (for collapsible blocks)
    pub timestamp: DateTime<Utc>,
    pub is_markdown: bool,
    pub metadata: Option<MessageMetadata>,  // a snapshot of the applied generation parameters
    pub tool_call_id: Option<String>,       // for the Tool role
    pub tool_name: Option<String>,
    pub edited_at: Option<DateTime<Utc>>,   // when the text was last edited (`/edit`, §11.7); additive
}

pub struct ToolCallRecord {                 // for rendering collapsible tool blocks
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
    pub result: Option<String>,
    pub subagent: Option<Box<SubagentRun>>, // a `call_subagent` call's transcript (§9.3.2); additive
}

// A subagent run — a chat-shaped transcript that belongs to the call that made it
// (§9.3.2, ADR 0010). `messages` holds the run's rounds exactly as a chat stores them.
pub struct SubagentRun {
    pub id: Uuid,                           // for chat:// references, the list, search
    pub kind: RunKind,                      // Subagent (a director-led dialogue is the planned second kind)
    pub title: String, pub renamed_manually: bool,
    pub name: Option<String>,               // the persona's display name (the call's `name`)
    pub created_at: DateTime<Utc>, pub finished_at: Option<DateTime<Utc>>,
    pub system_message: String, pub sampling_override: Option<SamplingConfig>,
    pub messages: Vec<Message>,
    pub outcome: Option<RunOutcome>,        // Completed | Cancelled | TimedOut | Failed | RoundLimit
    pub tokens: u64,
}

pub struct Chat {
    pub v: u32,                             // the file's schema version (§12.2); absent in pre-2 files → 1
    pub id: Uuid,
    pub profile_id: Uuid,
    pub title: String,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub system_message: String,             // the chat's active system message (the assistant can change it)
    pub character_names: CharacterNames,
    pub messages: Vec<Message>,             // the line: the conversation in front of the person
    pub branches: Vec<Branch>,              // the tails off the line (§11.7); written only when non-empty, schema 9
    pub sampling_override: Option<SamplingConfig>,
    pub is_hidden: bool,                     // soft delete
}

// A tail of the conversation that is off the line: what a fork cut from `messages`
// or a switch displaced (§11.7, docs/research/chat-branches.md §3.1).
pub struct Branch {
    pub after: Option<Uuid>,                // the last message it shares with the line it left; None — it starts the chat
    pub messages: Vec<Message>,             // never empty; its first message names the variant
    pub parked_at: DateTime<Utc>,
    pub cause: ParkCause,                   // Fork | Switch | Regenerate (Ctrl+R) | Takeback (Ctrl+E); the last two are reflection's signal (§17.6)
    pub compaction: Option<Compaction>,     // the summary in force when it left, to have again on return (§6.7)
    pub reflected_upto: Option<usize>,      // the reflection watermark in force when it left
}

pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub default_system_message: String,
    pub character_names: CharacterNames,
    pub greeting: Option<String>,           // the assistant's greeting (the first message)
    pub enabled_tools: Vec<ToolId>,
    pub default_sampling: Option<SamplingConfig>,
    pub is_hidden: bool,
}

// Role names shown to the user (feed headers, `F5` export). Empty = not set:
// the surface falls back to the interface language's label (§11.3).
pub struct CharacterNames { pub user: String, pub assistant: String, pub system: String }

pub struct Note { pub id: Uuid, pub profile_id: Uuid, pub content: String,
                  pub tags: Vec<String>, pub created_at: DateTime<Utc>, pub updated_at: DateTime<Utc> }

pub struct RagDocument { pub id: Uuid, pub profile_id: Uuid, pub source: String,
                         pub chunk_text: String, pub embedding: Vec<f32>, pub created_at: DateTime<Utc> }
```

As in attempt #1, **the system message is held in an explicit `Chat.system_message` field** (rather than "the first System message in history"), because the assistant can change it via a tool.

### 5.2. Data storage

Two-tier (as in attempt #1):

1. **JSON files** (human-readable, easy to back up):
   - `settings.json` — global configuration (model/server launch, inference, default sampling, UI theme, spellcheck, tools).
   - `profiles.json` — the list of profiles.
   - `chats/{chat_id}.json` — one file per chat.
2. **SQLite** (`data.db`) — notes and RAG (need queries and vector search):
   - `notes(id, profile_id, content, tags, created_at, updated_at)`.
   - `rag_documents(id, profile_id, source, chunk_text, created_at)` + a `sqlite-vec` virtual table for embeddings (linked by `id`/`rowid`).
   - `followups(id, profile_id, chat_id, about, due_at, created_at, state, closed_at)` — the returns a companion planned, `pending` → `delivered` or `cancelled` ([§9.3.6](#936-follow-ups-the-companion-plans)). Not in the chat file: a chat holds what was said, this what is still to come.
   - **Per-profile isolation** — a mandatory `WHERE profile_id = ?` on every notes/RAG query (a repository invariant).

**Plus a disposable third file, `cache.db`** — the full-text index behind searching chats by content (`Ctrl+F` in the chat list, [§11.2](#112-the-chat-list-an-overlay)). It holds the text of the chats' **lines** and their sub-agent transcripts, and — in tables of their own (`parked`, `parked_fts`; `CACHE_SCHEMA` 3) — the text of their **parked branches**, which only the person's search reads, and only with *Search in parked branches* on ([§11.2.1](#1121-the-message-level-search-screen)): no query a tool runs names those tables, so what a fork cut cannot come back through an assistant's search by a forgotten filter. It is deliberately **not** a third tier of user data: everything in it is derived from `chats/*.json`, and that changes the rules. It carries none of the schema-versioning machinery of [§12.2](#122-schema-versioning-and-migration), because a version mismatch or a corrupt file is answered by *deleting the file and rebuilding*, never by a migration step and never by refusing to start — a disposable index must not be able to block startup. So deleting it is a **supported repair** rather than data loss, and it is **excluded from backups** ([§12.3](#123-backup-and-deletion) — the archive's include list is an allowlist of user data), so a restore lands without an index and rebuilds it. It is kept in step by the sole writer of chats: the orchestrator indexes a chat right after saving it, and a startup pass reconciles whatever changed outside the app (import, restore, a hand-edited file, a deleted cache).

**Soft delete**: `is_hidden` on chats and profiles; hiding a profile cascades to hide its chats and excludes its notes/RAG from result sets (`WHERE is_hidden = 0`). There's no hard delete.

**Permissions**: on unix the data root is `chmod 0700` at **every** start — not only at creation, since an older version's root was made under the umask (measured on Ubuntu 24.04: `0755`, with `settings.json` at `0644`) — and the JSON files are written `0600`. One mode on the root closes everything beneath it, since reaching a file needs `x` there; a failure is ignored, so a root on a filesystem without unix modes still works. Windows has none to set: a per-user root is covered by the profile's ACL, and DPAPI keeps the secrets user-bound ([ADR 0008](docs/decisions/0008-api-key-storage.md), [docs/research/safe-defaults.md](docs/research/safe-defaults.md) D8).

**Data location**: by default, in a `data/` subdirectory **next to the executable** (portable); a `defaults.json` file can move it to an OS folder/custom directory and set the scaffold/interface language (see [§12.1](#121-configuration)). A binary `cargo install` put in place has no such file — cargo installs only the executable — and is recognised by the record cargo keeps beside its `bin/` (`.crates2.json`, which lists the binary's file name): it starts in the OS folder, as the packages and the installer do, **unless a `data/` is already beside it** — every cargo install up to 0.26.0 made one there, and it stays in use until the user moves it, so an upgrade never opens an empty app over existing chats. The `default_language` field is optional: when absent (a fresh install, a deb/rpm package), the language is detected from the OS locale (`ru*` → Russian, otherwise English). The file tolerates a UTF-8 BOM. In non-portable mode, read-only resources (spellcheck dictionaries) are also looked up in the portable layout next to the binary — an installer/package puts them there. The data root's own `dictionaries/` is created at startup when it is missing, with a localized `README.txt` in it ([§11.5](#115-input-and-editing-spellcheck)) — that is where the user's own dictionaries go.

**Race-free writes**: the orchestrator is the sole writer; a chat is saved after mutations are applied and on a debounce timer for intermediate states; writes are atomic (write-rename), and a backup of the chat file is kept.

**A missing `data.db` is reported, not absorbed.** The database is created when it isn't there, which is right for a first launch and silent everywhere else — and the everywhere else that matters is a data directory carried to another machine, or restored by hand, with `chats/` copied and the database left behind. Then the conversations are on screen and the assistant remembers nothing about them, with nothing anywhere saying why: notes, the self-model, every profile's knowledge base and the semantic index over chat attachments live only here. So the fact is caught at the one moment it is still visible — `Storage::open` asks whether `data.db` is absent **while `chats/` holds chats**, before opening the database creates it — and it is said twice: a `warn` in the log, and one note in the feed at startup naming what is empty, what survived (the conversations and their attachments' text, which are the files that were copied) and the way back (put the file next to `chats/`, or `mindfork restore` an archive). A fresh install has no chats either, so it stays quiet. The supported way to move data is `mindfork backup`/`restore` ([§12.3](#123-backup-and-deletion)), which never produces this state.

**Schema versioning**: every artifact has its own schema version (`SETTINGS_SCHEMA` 6, `PROFILES_SCHEMA` 1, `CHAT_SCHEMA` 5, `DB_SCHEMA` 1) — they change at different rates, which is the whole reason there is no single number; version detection is structural (see [§12.2](#122-schema-versioning-and-migration)), so existing files aren't rewritten. **Read hardening**: a corrupt `settings.json`/`profiles.json` → startup refuses (it used to be silently overwritten with defaults); a corrupt `chats/<id>.json` → skipped with a `warn`, the file on disk is left untouched (previously one corrupt file would take down the whole startup).

---

## 6. Inference engine and the client-side agentic loop

### 6.1. The engine layer (`shared/api`)

Everything that depends on the specific server/HTTP is hidden behind an `EngineBackend` trait — this gives testability (mock/replay) and the option to swap the transport later without touching the orchestrator.

Besides `chat_stream`, the trait carries three questions an engine may be asked **about itself** — its context window (`context_budget`, 6.7), whether it takes images (`vision`, 9.10) and what model it is running (`model_id`, 11.3). All three default to **"cannot say"** rather than to a guess, so an arbitrary OpenAI-compatible server need implement none of them and the layer above degrades honestly; all three are asked once per applied engine, never per turn; and a decorator over the trait must **delegate** each one, or it answers the default and the capability silently disappears (lessons 9).

```rust
pub trait EngineBackend: Send + Sync {
    /// A single-turn streaming request. Returns a stream of chunks.
    async fn chat_stream(&self, req: ChatRequest, cancel: CancellationToken)
        -> Result<BoxStream<'static, ChatChunk>>;

    /// Embeddings (RAG). May spin up a secondary server on demand (see 6.6).
    /// `role` says what the text *is* — a search query or a stored passage; some
    /// model families expect their input marked accordingly (see 9.3.5).
    async fn embed(&self, texts: Vec<String>, role: EmbedRole) -> Result<Vec<Vec<f32>>>;
}

pub struct ChatRequest {
    pub system: String,
    pub messages: Vec<ApiMessage>,          // user/assistant/tool
    pub tools: Vec<ToolSchema>,             // OpenAI schemas of the enabled tools
    pub tool_choice: ToolChoice,            // Auto by default
    pub sampling: SamplingParams,           // see section 8
}

pub enum ChatChunk {
    Text(String),                           // a delta of the main text
    Thoughts(String),                       // a delta of "thoughts" (reasoning_content or <think>)
    ThoughtsSignature(ThinkingRef),         // reasoning to resend on tool-use (Anthropic/OpenAI)
    ToolCallDelta(ToolCallDelta),           // accumulating tool_calls
    Usage(TokenUsage),                      // the server's exact token counts
    Served(Served),                         // who served the request and what it cost — a gateway's answer
    Error { message, transient },           // a failure after the stream opened (see 6.8)
    Finished { reason: FinishReason },       // Stop | ToolCalls | Length | Cancelled | Error
}
```

The default implementation is HTTP to an OpenAI-compatible server (`OpenAiClient` on `reqwest` + our own types), streaming over SSE.

**`Served`** is what only a gateway says: OpenRouter names the routed provider on every chunk (`"Amazon Bedrock"` behind an Anthropic slug) and puts its own meter's figure, `usage.cost`, on the last one. The client yields both once, beside `Usage` — `provider` and `cost_nanos`, the cost in billionths of a dollar, an integer so that it sums and compares exactly — and the turn records them on the round's message (`MessageMetadata.provider`, `MessageMetadata.cost_nanos`: one round's request, not the turn's total; additive, absent from every message written before and from every engine that is not a gateway). **Nothing shows them yet**; the chunk carries no content, so a consumer may ignore it, and the retry decorator ([6.8](#68-transient-engine-failures-and-what-the-user-is-told)) counts it, like `Usage`, as committing nothing ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md), fork F11).

### 6.2. Building the request

1. The system message = `Chat.system_message` (as of the moment of the request).
2. The dialogue = `Chat.messages` → `messages` with `system`/`user`/`assistant`/`tool` roles (including tool-result entries).
   - **Time rows** (a companion feature, `Profile.companion.time_rows`, off by default — §10): every user message reaches the model with a dated row in front of its words, after any task notification merged with it. The full form — `[Thursday, 22 October 2026, 18:40 · 2d 21h after the previous message]` — on the first user message the request carries (after a summary too) and wherever the local date changes since the message before; the compact one within a day — `[21:35 · 24m later]`. The gap is measured to the message just before, whatever its role, said from two minutes on in the locale's number-neutral units; the rows are scaffold text in the profile's language (axis A) and written by the machine's local clock. They are **derived, not stored**: computed from the messages' timestamps on every build (`features/time_row.rs`), so a past message's row is the same text on every turn and the prefix holds ([6.6](#66-kv-cache-and-prefix-caching)), the chat file is unchanged, and switching the feature off removes every row. A sub-agent's request carries none — its one message is the parent's, written that instant. Why: with no timestamp a model cannot tell three days from twenty-five minutes, and in a probe of three models each was wrong in one of the two; a row on every message was right in both ([docs/research/companion-platform.md](docs/research/companion-platform.md) §3.2–§3.3).
   - **The conversation opens with the person.** A leading assistant turn of plain text that another turn follows — a profile's greeting ([§10](#10-ai-companion-profiles)) — leaves the list and joins the system message as one paragraph **right after the persona**, ahead of every other block: *"Your first message in this dialogue was:"* and its text (`prompt.first_message`, `request::fold_opening`). Gemma 3's chat template refuses a conversation that opens with the model's turn (`Conversation roles must alternate`, a `400` on every turn of a greeting chat) and drops a system message that no leading user turn carries; every other provider measured — Gemini, Claude, OpenAI, Grok, DeepSeek, Qwen, Gemma 4 — answers the same either way, so the request has one shape everywhere ([docs/research/greeting-and-impersonation-shapes.md](docs/research/greeting-and-impersonation-shapes.md), 2026-12-21). A turn with tool calls or images stays a turn, and so does a greeting alone — the one request that sends it so is `/continue` extending it. The greeting stays in the line until a compaction folds it into the summary (a cut lands on a user message), so the paragraph is as stable as the persona and the prefix holds ([6.6](#66-kv-cache-and-prefix-caching)).
   - **Two turns of one role in a row go as one.** A reply that failed or was cancelled before its first word is not kept, so the person's next message stands right after their last. Every wire sends such turns merged — texts joined with a blank line, each image where it stood: the Gemini and Anthropic builders always did, the OpenAI-compatible one does since 2026-12-21 (`openai/wire.rs`, `push_merged`), after Gemma 3's template answered two user turns with a `400` and each refusal left one more. A call and its results are never merged.
3. The profile's tools (`Profile.enabled_tools` ∩ globally enabled) → `tools` (OpenAI schemas), `tool_choice = auto`.
4. Sampling — by priority `Chat.sampling_override` → `Profile.default_sampling` → the global default (see [section 8](#8-sampling-parameters)).
5. **No string `stop`** for EOS text (see [section 7](#7-eos-and-stop-token-handling)).

History is append-only — the server reuses the prefix cache (see [6.6](#66-kv-cache-and-prefix-caching)).

### 6.3. Client-side agentic loop

Since the server doesn't execute our tools, the orchestrator runs the loop:

```
round = 0
loop:
    chunks = engine.chat_stream(req, cancel)            # stream into the UI: Text/Thoughts/ToolProgress
    accumulate(assistant_text, thoughts, tool_calls)
    match finish_reason:
        Stop | Length        -> record the response, exit
                                # a Stop with no text and no call after a tool round is
                                # first asked once more, thinking muted (below)
        Filtered             -> record the response, exit (the provider's content filter stopped it)
        Cancelled            -> record the partial response, exit
        ToolCalls:
            round += 1
            if round > max_tool_rounds: the final round — this request without its tools,
                                         # the last tool result noting none are left; record, exit
            append assistant-message(tool_calls) to req.messages
            for segment in segments(tool_calls):         # a maximal run of consecutive concurrent-marked calls (9.2), else one call
                outcomes[segment] = invoke every call of the segment at once, at most concurrent_calls in flight
                                                         # a segment of one is invoked exactly as before; every card opens first
            outcomes[group] = run the round's call_subagent calls as its parallel group (9.3.2)
            for tc in tool_calls:                        # the model's order, whatever the completion order
                apply(outcomes[tc].effects)              # the orchestrator mutates Chat (it's the owner)
                append tool-message(tc.id, outcomes[tc].result) to req.messages
            continue the loop (a new request with the extended history)
```

- `max_tool_rounds` — a safeguard against infinite loops; **8** by default, configurable. When it fires the turn still ends in an answer: a **final round** re-sends the request without its tools, and the last tool result carries a note — on the wire only, never in the chat — that no tools are left and the user is to be answered in their own language. Taking the tools away is not telling the model: Gemma 4, sent the request that had just produced a call less its tool list, wrote the call out as text, and that was the user's reply (three of three before the note, none after; [docs/research/e2e-gate-budget.md](docs/research/e2e-gate-budget.md) §7). The note rides on the last turn rather than as one of its own, because a `user` turn after the tool results breaks a template that enforces alternation. Unlike `mistral.rs` (which executed only the first tool call per turn), the client-side loop executes every call of a round — and a round may carry several: the model emits them unprompted when a task has several independent reads (measured 26/26 on both gate models and four clouds, [docs/research/concurrent-tools.md](docs/research/concurrent-tools.md) §3). The round is walked by **segments**: a maximal run of *consecutive* calls to tools their authors marked `concurrent()` ([9.2](#92-the-tool-contract)) runs as one segment, at most the engine section's `concurrent_calls` of them at once ([11.6](#116-the-settings-screen) — **1** on managed and external, **4** on the clouds; at 1 no segment is formed at all), every card opening first and closing as its own result lands; the results, the tool messages, the records and the effects are written in the **model's order**, so the request history and the stored message are what a sequential round would have left — no read is ever moved across a write. Every other call (a writer, a disabled or unknown name, a control call) ends the segment and runs at its own position, in order. A call whose arguments are **not one JSON value** — a stream that lost its end, a reply cut by its cap — runs on no path (an ordinary call, a segment member, a sub-agent, a background run, a silent loop's call): it is answered at its position with the parser's reason and that nothing ran, and it ends a segment like a writer. An empty string is a call with no arguments, not a broken one. The `call_subagent` calls of a round form its **parallel group** and run at once after the ordinary calls, at most `tools.subagent_parallel` of them, the tool results still appended in the model's order ([9.3.2](#932-call_subagent)). Every request stream of the turn — the loop's own, a subagent's round, a tool's summary — opens under the engine section's **session budget** ([11.6](#116-the-settings-screen)): a permit of `sessions`, and, when the streams share one KV pool (a managed server above one session, an external `llama-server` reporting several slots), a **reservation** of the pool — the request's prompt estimate — the system message, the messages and the tool schemas as the wire sends them, so that the ratio below is the tokenizer's density and not the schemas' overhead in disguise: measured, a fresh chat's first request had estimated 85 tokens against 4358 exact before the schemas were counted ([docs/research/roll-usage-calibration.md](docs/research/roll-usage-calibration.md) §2.1, §3.1) — scaled by the latest exact-to-estimate ratio recorded by a request **of the same kind** — the turn's rounds, a child run's, a silent loop's, the compaction roll, the automatic title, impersonation on the shared engine and a tool's page summary each record their own beside the estimate their reservation was priced from, and each kind prices with the latest ratio of its own kind, since the populations differ by a third and one ratio let a title's 0.65 erase the 1.34 a turn carrying a tool result had recorded ([docs/research/title-impersonation-usage.md](docs/research/title-impersonation-usage.md) §2.1, §3.1; the summary's kind, measured on five pages, is the one that under-counts as a rule — 1.04 to 1.28 on four of them, [docs/research/page-summary-usage.md](docs/research/page-summary-usage.md) §2.1) and floored by the loop's last exact size plus what it generated, plus the reply cap (a stream with no cap reserves the whole pool). A stream that would not fit next to the open ones waits, cancellably, until one ends; a stream that is alone is admitted whatever its size — the server, not the app, decides whether one conversation fits its window. With no pool known, nothing is priced and nothing waits: the behaviour before the budget existed, bit for bit ([docs/research/admission-by-budget.md](docs/research/admission-by-budget.md) §4). Beside that interactive lane the budget has a **silent lane** — one permit for the app's own requests (the title, reflection, the two consolidations, the compaction roll, impersonation on the shared engine, a page summary inside a silent loop) over the *same* pool sum — so they take turns among themselves and never overfill the pool beside a turn or a run; an interactive stream that would not fit beside an open silent one **displaces** it — the silent request is cancelled and made again by its own task after the turn, at most three times per task, after which it holds and the turn waits that one round, bounded by its reply cap — never the reverse; impersonation and a summary inside a silent loop are never displaced ([docs/research/silent-preemption.md](docs/research/silent-preemption.md) §4). The pool is known whenever the server runs more than one slot — at **one session too**, where a `llama-server` launched without `-np` runs four unified slots and the silent lane's requests land on them beside the turn's stream; only a server that reports one slot, or a cloud, has none ([docs/research/silent-tasks-budget.md](docs/research/silent-tasks-budget.md) §4). Design and the decided forks: [docs/research/concurrent-tools.md](docs/research/concurrent-tools.md), [ADR 0012](docs/decisions/0012-concurrent-tool-calls.md).
- **An empty answer after tools is asked once more.** A round that follows a tool round and stops clean with nothing in it — no text, no call — would end the turn on its narration ("first I'll look at the project…"). It is re-sent once per turn, the same history with thinking muted (`reasoning_budget: 0`), and the turn's own budget is put back for any round after it; a second empty answer stands. A cut (`Length`) or a turn with no tool round is not re-asked, nor a round the woken-turn re-ask already asked again. The model's, not the engine's: one such request came back empty 5 in 100 under llama.cpp b11556 and 2 in 40 under b11513 from the same rendered prompt, and 0 in 40 muted ([docs/research/empty-round-after-tools.md](docs/research/empty-round-after-tools.md)).
- Each tool call is shown in the UI as a **collapsible block** (name, arguments, result) + an "assistant is using a tool…" indicator.
- `tool_ctx` — a snapshot taken at the start of the turn (see [9.2](#92-the-tool-contract)).
- **A turn the app starts** ([9.3.2](#932-call_subagent)): when a background run's task notification lands in the open, idle chat, the orchestrator starts a turn with no new user message — the notification is the last user-side row, sent as user text — so the assistant reports the result. `tools.subagent_background_wake` off keeps the note for the next message, which then carries it merged in front.

### 6.4. Cancellation, regeneration, continuation, deletion

- **Cancellation**: a `CancellationToken` aborts the current HTTP stream; the partial response is kept; the chat goes `Cancelling → Idle`.
- **Regenerating the last response**: the last assistant message (and any tool messages from that turn) leaves the line — kept as a branch, the first variant of its place ([§11.7](#117-keybindings-preliminary)) — and the request is repeated with the same context (a new seed, if a random seed is enabled).
- **Continuing a response** (`/continue`, [§11.7](#117-commands); design and measurements — [docs/research/continue-generation.md](docs/research/continue-generation.md)): the history is re-sent with the partial as its **trailing assistant message** and the engine continues it **in place** (assistant prefill). Everything that arrives appends into the same `Message` — same id, same bubble, no separator; the seam is the model's own.
  - **Eligibility** is read off the tail. An assistant message with visible text whose recorded end state (`MessageMetadata.finish`: `stop`/`length`/`cancelled`/`error`; additive — older messages read as absent) is an interruption — or absent — is continued via prefill. A tail of **tool results** (a turn interrupted between rounds) resumes the agentic loop instead: an ordinary next round, no prefill. A reply that ended in `stop`, a thoughts-only fragment (no provider can resume a reasoning trace over a chat API), an unsupported mode, and a subagent transcript are each refused with a note naming the route that works.
  - **Capability is per mode — and, for Anthropic, per model** (`ServerMode::supports_continuation`, the `supported_sampling_fields` pattern). Managed/external: llama.cpp continues a trailing assistant message by default; the wire also sends `continue_final_message: true` + `add_generation_prompt: false` (vLLM's explicit opt-in, ignored by llama.cpp builds that predate it) and `chat_template_kwargs {"enable_thinking": false}` — resuming a visible reply must not re-open reasoning, and on older llama.cpp builds the kwarg lifts the prefill-vs-thinking rejection. **Gemini** refuses: it continued a trailing `model` turn when measured (undocumented), and since 2026-12-20 the API answers one with a `400` — "Requests ending with a model turn are not supported." — on every current model, 2.5 and 3.5 to Gemini 4 and `gemini-helium`; only a few older 3.x previews and Gemma 4 still take it, Gemma degenerating. The gate refuses the whole mode rather than list the old models that still accept, and the probe pins the refusal (`gemini_refuses_a_trailing_model_turn`). **Anthropic** continues on models up to the **4.5 generation** and rejects from 4.6 on — the gate is an allowlist by version read off the model id, refusing what it cannot parse; the continuation request drops the extended-thinking block (prefill and thinking are incompatible) and right-trims the trailing prefill in the wire copy (Anthropic rejects trailing whitespace — the stored message keeps its bytes). **OpenAI** never continues a trailing assistant message and **Grok** measurably restarts — both refuse (research §2, §7.1). **DeepSeek's API** does not continue either: given a cut on `/v1`, it answers `400` ("the `reasoning_content` in the thinking mode must be passed back") when the request carries tool schemas and thinking is on — the app's request at the default settings — and otherwise with a new reply from the beginning, which the echo filter below hides only when the restart repeats the cut byte for byte. **`external` at DeepSeek's host** refuses — `api.deepseek.com` exactly, case aside (`EngineSettings::supports_continuation`, `is_deepseek_host`) — with a note of its own that names the mode: the general one says that external engines continue. Neither answer says "no prefill", so there is no refusal to learn from, and a proxy in front of DeepSeek is not recognised. **The `deepseek` mode continues**, by DeepSeek's beta prefix completion: the cut goes to `/beta/chat/completions` with `"prefix": true` on the trailing assistant message, with no tool schemas — the route refuses a request carrying them — the thinking switch off and no effort. The route also refuses a history holding a tool call, so the mode resumes a text tail only in a conversation without one (`ServerMode::continues_without_tools_only`): an assistant call or a tool result in what the request carries — the chat's history from the compaction boundary on, and the turn's own rounds — makes `/continue` refuse with a note that says so, and a turn ending after a tool round is not announced as continuable. A tail of tool results is no prefill and resumes as anywhere ([docs/history/deepseek-mode.md](docs/history/deepseek-mode.md) §1, §4.2, fork F2). **An `external` gateway** — an endpoint whose catalogue answered for the configured model, which a llama.cpp never does — is answered per route, not per mode: measured through OpenRouter, only Anthropic ≤ 4.5 continues, while OpenAI and every open-weight route restart — a restart would flow past the echo filter and be stored glued onto the partial — and Gemini's route refuses the prefill as the direct API does (measured 2026-12-20; it continued when the table was first measured). So on a gateway the gate reads the slug's vendor against this same table (`anthropic/…` through the version allowlist) and refuses everything else with a note of its own; an `external` endpoint that publishes no catalogue continues as before. The catalogue is asked when the engine is applied rather than at the first turn, because `/continue` as the first command after a restart is the command's main case ([docs/history/gateway-images-and-continue.md](docs/history/gateway-images-and-continue.md) §1.3, fork H2). **The `openrouter` mode** is that gateway by name, so its gate reads the slug's vendor against the same table **whether or not the catalogue has answered** — there is no llama.cpp behind this mode for silence to mean — and its request carries neither the explicit pair nor `chat_template_kwargs`: the gateway reads none of them, and whether a trailing assistant message is continued is the routed vendor's doing ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §2.3, §3.5).
  - **The echo**: llama.cpp returns *prefill + continuation*; a byte-prefix filter withholds the echoed seed from the stream (screen, mirror and stored message alike) and passes everything through unchanged the moment the stream diverges from the seed — a non-echoing server loses nothing. Measured live: the concatenation of both turns' streamed chunks equals the stored text byte-for-byte.
  - The continued turn is a full citizen of the agentic loop — the resumed round may call tools, and later rounds file as separate messages, as always. The interruption notes (cancelled, cut-short, and the `length` note this feature added — a length-cut reply used to stop silently) name `/continue` only when it would actually work in the current mode.
- **A reply the provider's content filter stopped** ends as `FinishReason::Filtered`, whatever the provider calls it — `finish_reason: "content_filter"` on the OpenAI-compatible wire (OpenRouter normalises every route's reason into it), `response.incomplete` with `incomplete_details.reason: "content_filter"` on Responses, `stop_reason: "refusal"` on Anthropic, and on Gemini the finish reasons `SAFETY`, `RECITATION`, `BLOCKLIST`, `PROHIBITED_CONTENT`, `SPII`, `IMAGE_SAFETY` or a `promptFeedback.blockReason`. What arrived before it is kept, and the feed adds one localized note saying why the reply is short; impersonation adds the same kind of note under the draft it leaves in the input box, and a subagent's status line tells the parent model. It is **never continuable** — resuming meets the same filter — and is stored as `stop`, so `/continue` refuses it like any finished reply and the chat format does not change. Tool calls a round produced before a filter reason still run. Before this each provider's fallback arm read the stop as a complete answer — or, on Responses, as a length cut that offered `/continue` into the filter ([docs/research/content-filter-finish.md](docs/research/content-filter-finish.md)).
- **A reply Gemini discards as malformed** — the finish reason `MALFORMED_RESPONSE`, which comes after the thoughts and with no text — ends as a failure of the engine (`ChatChunk::Error`, then `Finished(Error)`): the feed's note about a reply cut short names it and `Ctrl+R`, the thoughts are kept on the message, stored as `error`, and the round is not asked again as an empty one would be. Tool calls a round produced before it still run. It used to read as a stop with no text: the turn was re-asked muted, failed the same way, and ended with nothing on screen ([docs/journal/engine.md](docs/journal/engine.md), "a reply Gemini discards as malformed").
- **Taking the last exchange back**: on request — the **last Assistant message** leaves the line along with the **last User message**, both kept as a branch ([§11.7](#117-keybindings-preliminary)), and the user's text is **returned to the input box**; if the box isn't empty, the deleted message's text is **prepended** to what's already there, separated from the draft by a **blank line** (the restored message is a message of its own, not a continuation of the draft). (If the last message is a user message with no reply, only it is taken back, with its text returned.)

- **A task notification is a user-side row** for both ([9.3.2](#932-call_subagent)): regeneration redoes the reply it woke and keeps the notification; a take-back parks the notification together with that reply and returns nothing to the input box.

### 6.5. Parsing "thoughts" (CoT)

> **Confirmed:** the server sends reasoning in a **dedicated `delta.reasoning_content` field** (in `llama-server` — when started with `--reasoning-format`, e.g. `auto`). Otherwise reasoning arrives inline in `content`, and the fallback `<think>` parsing kicks in (below).

- **Primary path**: reasoning arrives in `delta.reasoning_content` → directly into `ChatChunk::Thoughts`. Enabled via `thinking: true` (+ `reasoning_effort`) in the request.
- **The same text under a second name**: a **gateway** (OpenRouter and the clients that copy its wire) streams reasoning as `delta.reasoning`, where llama.cpp, vLLM, DeepSeek and xAI send `delta.reasoning_content`. The client reads **either**, `reasoning_content` first — a server that sends both sends one trace under two names, and thoughts must not be doubled. An unknown field deserializes away in silence, so until this was added every thought from such a gateway was dropped without a trace, and the `<think>` fallback below could not catch it either: the gateway has already lifted the reasoning out of `content` ([docs/research/openrouter-external.md](docs/research/openrouter-external.md) §5, F1).
- **Fallback path** (external mode without the environment variable): a streaming parser extracts `<think>…</think>` from `content`, correctly handling tags **split across a chunk boundary** (an unfinished-tag buffer). Covered by unit tests in both modes.
- "Thoughts" are stored in `Message.thoughts` and shown in a **collapsible block** in the feed.

### 6.6. KV cache and prefix caching

- No on-disk state cache is used. We rely on **the server's automatic prefix caching** (reusing KV blocks on a matching request prefix) — between turns and between agentic-loop rounds the history is append-only, so prefill only happens for the new tokens, **as long as `system` is unchanged** (see the self-model block below).
- **The self-model block holds between turns.** It ends `system`, ahead of the whole conversation, and any change to it re-prefills the whole prompt; on OpenAI 5.6+ the prompt is re-written at the write rate. Not even the unchanged head of `system` is reused on the stacks measured: Gemma 4 and Qwen 3.8 on llama.cpp, and OpenAI `gpt-6.1-sol`. So its observations ([17.4](#174-injection-into-the-system-prompt)) are picked by the chat's **opening**, not by each new message. The block then changes only with the self-model itself, at a compaction roll, or when the opening is edited, and each of those breaks the prefix anyway. Picked by the latest message, the block had broken the prefix on 6 of 8 follow-up turns; picked by the opening, it broke it on none of 8 ([docs/research/prompt-caching.md](docs/research/prompt-caching.md) §2.2, F1 (e1)).
- **The companion's memory blocks hold between turns too** (companion features, off by default — §10; [docs/research/companion-platform.md](docs/research/companion-platform.md) C2, §3.4). Both are decided by one moment, the **memory cut**: the first user message the request carries, after the summary when one is in force (`features/companion_memory.rs`). *Earlier conversations* (`earlier_chats`) lists the profile's three conversations with a user message before the cut, newest first by their last message before it — `[Conversations before this one]`, `- (2d) Taper plan — chat://3f2a9c1e` — with the address and *"Read one with chat_read."* only when the turn offers `chat_read`; a hidden chat, another profile's and a sub-agent transcript are not listed, and a reply written in an older conversation after the cut moves nothing. *Notes in the prompt* (`notes_in_prompt`) carries the profile's notes — not the `@self` observations — written before the cut whose cosine to the opening (the observations' query, §17.4) clears **0.45** in bge-m3's scale, mapped for another embedder like the other gates: **every** pick, not only the lead, at most four, nearest first, sharing 1 600 characters by the observations' water-filling, under `[Your notes nearest this conversation]` and, when the turn offers `note_recall`, *"More notes are found with note_recall."* (`features/tools/notes/prompt_notes.rs`). No note over the floor, no embedder, or no text yet: no block. There is deliberately **no "latest notes" fallback**: in the probe it carried the person's freshest news into answers about TCP and the planets on five models of five, while relevance alone left them clean, and it raised the fact's use where the model does not search on its own — Gemma 4 from 1 of 15 to 13 of 15 (research §3.4). Order in `system`: the project block, the earlier conversations, the notes, then the self-model, last. A sub-agent's request carries neither.
- **Within a turn**, adding tool results only appends tokens — there's no re-processing of the prefix.
- **Changing the system message** (by the user or by the `set_system_message` tool) changes the start of the prefix → full reprocessing on the next turn (expected). Within the current turn, a `system_message` change is **not applied** (the old prefix keeps acting) — this preserves consistency and the current generation's cache.
- **Anthropic keeps only what it is asked to keep**, so a request says when its next use is expected, `ChatRequest::reuse`, and the Anthropic client turns that into cache marks ([docs/research/prompt-caching.md](docs/research/prompt-caching.md) §9): a chat's turn for an hour, since the next one waits for the person; a run's rounds — a sub-agent, a dialogue, a story, a reflection — for five minutes; a request asked once — a title, a roll, a page's retelling, a verdict — not at all, since a write is billed above the plain prompt. Four marks a request: the end of `system`, the person's two latest messages, and the automatic one at the end. Every other wire caches by itself and is sent what it was sent before.
- KV compression and other optimizations are configured on the inference-server side and are transparent to the application.
- **History is append-only *between compactions*.** A compaction ([6.7](#67-history-compression-rolling-summary)) rewrites the start of the prompt once, so the next turn is a full re-prefill — the same deliberate, justified invalidation as a `set_system_message`, and the ongoing win is a shorter prefix. Compactions are rare threshold events, so a provider-level cache breakpoint would survive between them.

### 6.7. History compression (rolling summary)

The whole conversation is sent on every request, so a long chat eventually stops fitting the model's context window. Measured against the reference stack: llama-server answers **HTTP 400 before the SSE stream even starts** (`exceed_context_size_error`, with `n_prompt_tokens` and `n_ctx` in the body), and `--context-shift` does not rescue an oversized prompt — it only evicts during generation, discarding the **system prompt first**. Compression exists to keep the conversation below that ceiling. Research and measurements: [docs/research/history-compression.md](docs/research/history-compression.md).

**The mechanism changes what a request carries, never what the chat holds.** `Chat.messages` is untouched, so the feed, full-text search, the `F5` export, TTS and the reflection watermark all keep seeing the whole conversation — this is what makes the feature cheap and reversible. A request becomes `system + [summary block] + messages[upto..]`. **Impersonation** (`Ctrl+U`, [§11.8](#118-impersonation-writing-a-message-as-the-user)) builds its own request and reads the same view, so it is subject to the same ceiling and the same relief.

- **Storage** — `Chat.compaction: Option<Compaction>` (`summary`, `upto`, `boundary_id`, `compacted_at`, `rolls`). Additive, no migration (ADR 0006 F12). `upto` is a fast path only: the boundary is re-found by **`boundary_id`** on every read, so an edit that shifts indices cannot leave the summary silently covering the wrong span; if that message is gone the summary is ignored and the whole history is sent until the next compaction rebuilds it.
- **The cut is always a `User` message**, so an assistant turn is never separated from its tool results — which would break Anthropic's strict alternation and Gemini's per-call thought-signature replay. Everything older than the verbatim tail (`compaction.tail_tokens`) is folded in.
- **The roll** is one independent single-turn request (no history, no tools, reasoning muted — the `title.rs` shape), fed a digest of the newly-covered range **including tool activity**: tool results are persisted in history, replayed on every turn and invisible in the feed, so they are the largest hidden cost in a long chat. Rolling (`summarize(previous + next chunk)`) is not merely cheaper than re-summarizing everything — it is the only shape that always fits, since the summarizer has the same context limit as the chat that overflowed.
- **The length limit lives in the prompt, in words**, with `max_tokens` only as a safety net far above it. Measured: a bare token cap does not shorten a summary, it truncates one mid-sentence, and given room the summary **grows with every roll** — a stated limit plus an instruction to drop what later parts superseded fixes both.
- **The block** is prepended to `system` right after the persona, ordered by volatility (persona → summary → attachments → self-model). Its header is in the **profile** language (axis A), marks the content as DATA rather than instructions, and **names the two read-back tools below** — a block that describes a situation without saying what is possible is what sends a model improvising.
- **What the summary dropped is still reachable.** A summary is lossy by construction, so two tools page back into the folded range: **`history_read`** walks it page by page (`compaction.page_tokens`), numbered from 1 with the total stated, so the model can walk `1..M` and *know* it read everything; **`history_search`** finds where to look and returns fragments with their page numbers, so the pair composes — search says *where*, reading guarantees *everything*. Search runs over the full-text index the application already keeps (`cache.db`, [§5.2](#52-data-storage)), not over embeddings: an embedding server is separate and routinely unconfigured (ADR 0002), while the local user with a small window is exactly who compression exists for — and a trigram index matches substrings, so `8823` finds `ZARYA-8823`, identifiers being the first thing a summary loses. The query's words follow `chat_search`'s rules ([§9.11](#911-cross-chat-search-chat_search-and-chat_read)): all of them in one message, a two-character word as a whole word (walked over the folded range's blocks when no long word narrows it), a word found nowhere in the range dropped and named, words that never meet answered with their counts. Both reach **only this conversation's own older messages**, which the user is looking at in the feed, so neither is gated; they are offered to the model **only while a folded range exists**, which is the same condition that puts the block in the prompt. The block names them only when the turn really offers them — a profile can switch the two tools off, and naming a tool the model does not have is a dead end rather than a hint. A page of `history_read` says, under its header, that the conversation has parked branches — on a turn that offers their reader, and only there ([9.17](#917-parked-branches-branch_read-and-branch_search)).
- **The trigger** — a compaction starts by itself once the next turn's prompt would reach `compaction.threshold_pct` (default 75%) of the resolved context window; `/compact` runs one on demand at any time. The remaining quarter is the headroom that lets the user keep typing while the background roll works, and it doubles as the reply reserve — there is deliberately no second knob for that. `0%` means "manual only".
- **The roll streams on the budget's silent lane** ([6.3](#63-client-side-agentic-loop)): one of the app's own requests at a time, priced like a turn's round and waiting for room beside an open reply or run rather than overfilling the pool with it — the roll is the one silent request sized by the conversation, and it fires exactly when the conversation is at its largest (measured: [docs/research/silent-tasks-budget.md](docs/research/silent-tasks-budget.md) §3.1). At a landing it is asked for right after the title and **ahead** of the reflection and consolidation loops, since the lane runs its queue in the order asked and the roll is the one task that protects the next turn. A turn that does not fit beside the roll's stream displaces it ([6.3](#63-client-side-agentic-loop)): the roll is made again from the same plan after the turn, and the fragment its first stream left is never stored as the summary. A roll **stopped** from the tasks screen ([11.10](#1110-the-tasks-screen-f7)) lands as cancelled: the `/compact` the user typed is answered with one notice, an automatic roll says nothing and is planned again at the next landing if the conversation is still over the threshold. At a **quit** the roll is heard like the loops ([17.6](#176-auto-reflection-background)): one still streaming lands cancelled at once, and one that had just finished — its summary unread when the quit came — is applied before the exit flush rather than dropped ([docs/research/quit-settle-roll-and-cap.md](docs/research/quit-settle-roll-and-cap.md)). The roll's prompt is also the session's **coldest** — the summarizer's own system prompt, a digest that never repeats — so its stream's `timings` ride its result (`CompactResult.prefill`) and are offered to the slow-prefill rule of [3.4](#34-managing-the-server-lifecycle) after the roll's own landing, whatever the landing made of the text; a stream that ended short carries none, and the rule's one note per server session decides ([docs/research/roll-timings.md](docs/research/roll-timings.md)).
- **Which token number** — the **exact** `usage.prompt_tokens` the server reported for the turn's last round, plus what was generated on top of it, and nothing else. The client-side byte estimate is not a fallback here: its error **changes sign** by content type (it overestimates Russian prose by 68% while *under*estimating code by 20% and JSON tool results by 7%), i.e. it is unsafe exactly on the tool-heavy chats that overflow first. A provider that reports no usage therefore leaves the automatic trigger inactive rather than acting on a guess.
- **A prompt the server cut in silence.** Ollama answers a prompt over its window with a `200` and cuts it: it drops the oldest messages whole, keeping the system message and the last one, and when those two alone do not fit it cuts the rendered prompt from the front to **half the window** — the instructions first (measured on 0.35.1: 2656 tokens in a window of 2048 became 1027, and the model answered without them). **LM Studio** cuts differently: a request whose last message does not fit beside the system message is refused (`400`, llama.cpp's `exceed_context_size_error` wrapped in a string), and one whose conversation does not fit is asked again by LM Studio itself with **the middle removed** — the system message, the first message and the last kept, everything between dropped at once (measured on 1.1.7: a conversation of 4044 tokens kept every turn, one more turn and it processed 2809 and remembered only the first; [docs/research/local-servers.md](docs/research/local-servers.md) §2). Either server's `usage` then reports what it processed, so the exact figure above is the cut one, and after the second kind of cut it reads a half-empty window. On an **external** server each round is therefore judged against a **lower bound** of what its request held, and a figure more than 32 tokens under it is a cut: the bound is the previous request's exact size when this one extends it — within a turn the round before (same system message, same tools); across turns the chat's last request, kept per chat for the engine that measured it — less the bytes of what this request no longer carries (bytes bound tokens from above), plus a floor of what it carries instead; or the request's own text, counted so it never over-counts (a run of one character counts two, then bytes / 8 — the byte estimate is 3.36× over on rule lines), leaving out the tool schemas, which the server renders in its own format. A cut turn counts as **over the threshold whatever the window is**, so it folds when there is anything to fold even with no window known — the cut, not an estimate, is what the trigger reads; a cut round is not recorded into the session budget's calibration; and the feed says it once per server session, with the fold's `/regen` when one started and the server's setting either way — in the words of the server it is about (below). llama-server and the clouds refuse an overlong prompt instead, so nothing else is judged ([docs/research/prompt-cut-detection.md](docs/research/prompt-cut-detection.md)).
- **The context window** is resolved: an explicit setting → a managed server's own `-c` → what the engine reports about itself (`EngineBackend::context_budget`: llama.cpp's `/props`, then **Ollama's `/api/ps`** — the window it loaded the configured model with, a name without a tag read as Ollama reads it, `:latest` — then **LM Studio's `/api/v1/models`** — the window of the instance a request naming the configured model runs in: the instance with that identifier, or else the model's only instance) → what the **endpoint's catalogue** publishes for the configured model (`EngineBackend::model_capabilities`, `GET /v1/models` → `context_length`) — the last being the only source a gateway has, since it serves no `/props`, and the reason automatic compaction works there at all ([docs/history/gateway-capabilities.md](docs/history/gateway-capabilities.md)). In the **`openrouter` mode** the catalogue's answer is `GET /model/{slug}` — the gateway's entry for that **one** model, two kilobytes where the list is three quarters of a megabyte, and one the gateway resolves a `:variant` suffix and a `~…-latest` alias for, which a lookup of the id in the list cannot — and `/props` is not requested at all; a `404` there is the gateway's answer (no such model) and is kept, a `5xx`, a `429` or no answer is asked again later. A running server's own report comes first because it describes the process serving this turn, where a catalogue describes the model in the abstract; the figure is used **as given** — with no `-np` flag the server reports several slots over an *undivided* context, so dividing by `total_slots` would be wrong by 4x). The engine is asked once per applied engine — by **every** path that applies one, the start-up and a settings edit alike — and re-asked when its readiness flips, so a server that came up late is not left unmeasured; an **external** server that said nothing is asked **once more after the first turn it served** — Ollama lists a model's window only once the model is loaded, and it loads on the first request, so the turn is what makes the answer possible, and the window then read is the one the app's own requests run in (another client's `num_ctx` reloads the model, the app's next request reloads it at the server's setting; measured, [docs/research/ollama-window.md](docs/research/ollama-window.md)); an answer about an engine that has since been replaced is dropped. (Until the settings edit re-asked, what was learned — the window, the catalogue entry, the model's name, the slot count — survived any switch that flipped no status: a managed or external server announces itself through its probe, but a cloud is ready at once and says nothing, so after a change to a cloud provider the previous engine's window went on deciding when compaction fired; [docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §4.1, §9 A2.) With no source at all the automatic trigger stays inactive — `/compact` still works, it needs no budget. A turn that ends over the threshold with **nothing earlier to fold** — the conversation's own instructions and tail fill the window — says nothing and starts nothing, every turn; on an **external** server it is said **once per server session** in the feed, with the window, the prompt and the setting that raises it — **in the words of the server it is about**: Ollama's `OLLAMA_CONTEXT_LENGTH` and its app's context slider; LM Studio's *Context Length* and `lms unload <model>` then `lms load <model> -c 16384` (a second `lms load` of a loaded model starts a second instance, and requests naming the model keep going to the first), with what its cut loses; and for any other server its own settings, naming no product. Which server it is is asked with the window (`EngineBackend::server_kind`), each by a field only it sends — Ollama's `/api/version`, LM Studio's own listing — since LM Studio answers every path it does not serve with a `200` ([docs/research/local-servers.md](docs/research/local-servers.md) F1). There the window is the server's own setting, and Ollama's default — 4096 tokens under 24 GB of GPU memory — is already full at the app's first turn of about 3500, after which Ollama drops the oldest messages in silence, and cuts the prompt from the front, the system message first, once the last message alone does not fit. In a turn the server cut, the cut's own note speaks instead.
- **When it is already too late**, the failure says what to do instead of handing back the provider's raw JSON in a generic wrapper — and *which* advice depends on the switch: with compression on it names `/compact`, with it off it names the setting. Pointing at a command that would refuse is a dead end, not a hint.
- **UI** — `/compact` runs it on demand. The feed draws a muted divider at the boundary, carrying the summary as a foldable block that expands together with the "thoughts" blocks (`Ctrl+T`, [11.3](#113-chat-window)) — no separate hotkey and no extra per-chat state. A quiet status-bar chip shows a roll in progress. A background roll that fails stays silent and spends a strike in the background-task failure streak (three consecutive failures alert once); a roll the user asked for reports its failure immediately, since a command just typed is owed an answer.
- **Off by default? No — on**, where it can act at all: what it prevents is strictly worse than what it does, and the divider keeps it visible. But it is **fully switchable off** (`compaction.enabled`, settings → "Memory" → "Context"), and off means *inert*: no splice, the full history is sent exactly as before the feature existed, `/compact` refuses with a pointer at the setting, and the stored summary is kept rather than discarded — so off → on → off is lossless in both directions.

### 6.8. Transient engine failures and what the user is told

Cloud providers shed load as a matter of course (`429`, `500`/`503`, Anthropic's
dedicated `529 overloaded_error`), and a connection can die at any point. The
contract splits such a failure by **when** it happens, because that decides both
what can be said and what could be done about it.

- **Before the stream opens** — a transport failure or a non-2xx status — is an
  `Err` from `chat_stream`, carrying `EngineError { kind, status, retry_after,
  message }`. The status and any `Retry-After` are kept as fields rather than
  buried in prose (the header in seconds for OpenAI/Anthropic, OpenAI's
  `retry-after-ms`, and for Gemini — which sends no header — the
  `google.rpc.RetryInfo` hint inside the 429 body). The provider's own body is
  never swallowed: its first 500 characters are part of the message, which is what
  lets [§6.7](#67-history-compression-rolling-summary) recognize an overflow and
  answer with `/compact` instead of a generic wrapper.
- **After the stream opens** the failure cannot be an `Err` — the caller already
  holds the stream — so it arrives as `ChatChunk::Error { message, transient }`
  immediately before `Finished(Error)`. This channel exists because such failures
  were previously invisible: the partial reply was kept and nothing said it was a
  fragment, and for Anthropic — whose documented in-stream `error` event is how a
  `529` arrives once a stream is accepted — a truncation was indistinguishable
  from a completed answer.
- **What the user sees** is one of four things, chosen in one place so the two
  paths above cannot describe the same condition differently: the two overflow
  messages of §6.7; *"the reply was cut short"* plus a pointer to `Ctrl+R`, when
  text had already reached the screen (a fragment is a different situation from a
  failure to answer, and a message that does not say which leaves the user
  guessing); or the generic failure. Overflow outranks the fragment wording —
  naming `Ctrl+R` there would invite a retry that overflows again. Background
  turns (auto-title, reflection) log the reason instead, since the failure streak
  already reports them; a **compaction roll** is the exception and reports it,
  because `/compact` was just typed and is owed an answer.
- **`transient`** says whether another attempt could succeed. It is derived from
  the status (`408`/`429`/`500`/`502`/`503`/`504`/`529` — the set converges across
  every provider) or, with no status line left to read, from the provider's error
  *name*. A `400` is never transient: llama.cpp's `exceed_context_size_error` is
  compression's job, not a retry's.
- **A transient failure is retried automatically**, by a decorator around the
  engine rather than by any of the clients, and only on the **cloud and external**
  backends: a managed child that died reloads for minutes, and there the
  supervisor's health monitor and relaunch budget are the recovery mechanism
  ([§3.4](#34-managing-the-server-lifecycle)). A cloud backend, by contrast, is
  never monitored or relaunched, so this is the only recovery it has.
  - **Only before the first content chunk.** Once text, "thoughts" or a tool call
    has been streamed the turn is *committed* — the user has seen it start, no
    provider can resume a broken stream, and splicing a regenerated answer under a
    half-rendered one would be a lie. After that the failure is surfaced and the
    partial reply kept, as above. Because a tool call counts as content, a round
    that produced calls is never replayed **by construction**, so no tool effect
    can fire twice. Retrying happens at this one layer: the orchestrator and the
    agentic loop re-issue nothing.
  - **Three attempts** (the default of both first-party SDKs), waiting ~1 s then
    ~2 s — exponential, jittered *downward* by up to a quarter so many clients do
    not retry on the same beat. A `Retry-After` is honoured as given (providers
    state that an earlier retry fails) up to **30 s**; beyond that the request is
    treated as not retryable and the failure is shown at once, because a provider
    asking for minutes is describing a quota rather than a blip and a frozen
    spinner is worse than an error one can read. Quota-flavoured `429`s are not
    told apart from rate limits — two short waits cost seconds, and a rejected
    request is not billed.
  - **The wait is visible and interruptible**: a quiet status-bar chip says which
    attempt is starting and in how long, and `Esc` during a backoff ends the turn
    immediately rather than after it.
  - The policy is a set of constants, not settings — the same choice the health
    monitor's cadence is kept at.
- **An embedding request is retried as well**, by a decorator over `Embedder`
  (`shared::api::embed_policy::RetryEmbedder`) that reads the same policy and the
  same verdict: three attempts, ~1 s then ~2 s, a `Retry-After` honoured up to
  30 s and not waited for at all above it, and *transient* meaning no HTTP answer
  or one of the statuses above. It differs from the chat retry in three ways.
  - **The clouds only** — OpenAI, Gemini and the OpenRouter gateway. An
    `external` embedder is **not** retried, where an `external` chat backend is,
    and neither is a managed one: a server the user runs is up or it is down, and
    a retry against one that is down is three seconds of waiting per call — for
    the memory tools, which embed several times in a turn, a wait that reads as
    the application hanging on a server nobody started.
  - **There is no commit point.** An embedding request answers whole or fails
    whole, so nothing can be replayed under a reader's eyes and every transient
    failure may be retried. A failure that carries no verdict — a body that did
    not parse — is a statement about the answer and is not asked again.
  - **The wait is not shown.** It is written to the log; there is no chip for it.

  A request of more texts than one request carries
  ([9.3](#93-tool-roster), the embedding lifecycle) is split first and each part
  is retried by itself, so a part that already answered is not asked for again
  ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §4.3,
  fork F8).
- **Timeouts.** Engine clients bound only the **connect** phase (10 s). A stream
  legitimately stays open for minutes and a local prefill can be silent for tens
  of seconds, so a total or idle timeout would cut healthy generations; what is
  bounded is the case with no healthy reading — nobody answering at all. The
  initial request is sent inside the cancellation token's reach, so `Esc` works
  while connecting rather than only once bytes are flowing.

---

## 7. EOS and stop-token handling

### 7.1. Requirement

Generation **must not stop** when the model *mentions* the EOS-token text in its response (printing the string `<|im_end|>` or `<end_of_turn>` as part of the text). Elaborate prompt-injection protection isn't needed — it's enough for generation to keep going.

### 7.2. Solution

- Stopping is done **strictly by the token id of the model's actual special tokens** (EOG/EOS from the vocabulary), which the chat template/tokenizer on the server side takes care of. If the model samples the literal text `<|im_end|>` as ordinary tokens — that's not the end of the turn, the text just ends up in the response.
- **We don't send string `stop` sequences** matching the EOS text (otherwise the truncation bug returns). By default `stop` in the request is empty.
- If string stop sequences are ever needed (e.g. the companion's name as a separator) — that's configured separately and deliberately, with a UI warning.

### 7.3. Nuances

- Real EOG/EOS tokens: Qwen — `<|im_end|>`, `<|endoftext|>`; Gemma — `<end_of_turn>`, `<eos>`. Handling them as special tokens is the server's job.
- The server's default EOS logic (stopping by token id from the tokenizer/template) is already correct and satisfies the anti-truncation requirement; sending string `stop` for EOS text isn't needed (and isn't done).
- Client invariant: the `stop` field in the request is empty by default. Anti-self-truncation is verified by an `#[ignore]` smoke test against a live model (Qwen `<|im_end|>` + Gemma `<end_of_turn>`).

---

## 8. Sampling parameters

### 8.1. Mapping onto the OpenAI-compatible API

`SamplingConfig` serializes into the `POST /v1/chat/completions` body. Besides the standard OpenAI fields (`temperature`, `top_k`, `top_p`, `frequency_penalty`, `presence_penalty`, `max_tokens`, `thinking`/`reasoning_effort`/`reasoning_budget`), the model carries **llama.cpp `llama-server` extensions**: `dynatemp_range`/`dynatemp_exponent` (dynamic temperature), `min_p`, `top_n_sigma`, `typical_p`, `adaptive_target`/`adaptive_decay` (adaptive-p, experimental), `repeat_penalty`, `repeat_last_n`, `dry_multiplier`/`dry_base`/`dry_allowed_length`/`dry_penalty_last_n`/`dry_sequence_breakers`, `xtc_probability`/`xtc_threshold`, `mirostat`/`mirostat_tau`/`mirostat_eta`, `seed`, `samplers` (sampler order). `llama-server` accepts these fields directly in the request body (not only as CLI flags), so they work in both managed and external llama.cpp setups without restarting the server, and are resolved through the levels in 8.3. Every field is an `Option`, **sent only when set** (`skip_serializing_if`): unset extensions never make it into the JSON, so a strict third-party OpenAI server is unaffected by default, and an llama.cpp-incompatible field would either be ignored or rejected by it (a risk only if the user explicitly sets an extension against a strict server). List fields (`dry_sequence_breakers`, `samplers`) are serialized as JSON arrays and **are never sent empty** (an empty `samplers` would be read by the server as "disable all samplers").

**The offer narrows to what the endpoint publishes.** `supported_sampling_fields` is a fact about the *mode* (ADR 0004); an `external` endpoint may also publish, per model, the parameters it takes — OpenRouter's `supported_parameters`, measured — and `available_sampling_fields` intersects the two. Where it speaks, the settings screen, the `set_sampling` schema and `Message.metadata`'s "what was applied" all stop naming fields the endpoint drops; the **wire is unchanged**, since the list is per model while the request is served by a per-provider route, and dropping a field ourselves on that evidence would trade their silent drop for ours. The vocabularies differ and the translation is explicit: their `repetition_penalty` is our `repeat_penalty`, their single `reasoning` covers `thinking` and `reasoning_effort`, and a field with no catalogue name is a llama.cpp extension that no gateway publishes. Silence — no list, an empty list, a cloud provider other than the gateway — narrows nothing ([docs/history/gateway-capabilities.md](docs/history/gateway-capabilities.md)).

**The `openrouter` mode writes the request in the gateway's dialect.** `external` cannot: that mode is also every local `llama-server`, which reads llama.cpp's spelling, so there the offer is translated and the wire is not — and, measured by sending each field with a value of the wrong type, a `repeat_penalty` sent to OpenRouter is a `200` that reaches no model, while a wrong-typed `repetition_penalty` is a `400` naming the field. A client that is **told** it speaks to the gateway (`OpenAiClient::for_openrouter`, `ChatCompletionRequest::for_gateway`) therefore: sends `repeat_penalty` as **`repetition_penalty`**; **leaves out** every field that is llama.cpp's own — `dynatemp_*`, `typical_p`, `top_n_sigma`, `adaptive_*`, `mirostat*`, `dry_*`, `xtc_*`, `samplers`, `repeat_last_n`, and with them `thinking`, `reasoning_budget`, `chat_template_kwargs` and `/continue`'s `continue_final_message`/`add_generation_prompt` — since the gateway drops them, and sending them says nothing to the model while misdescribing the request to anyone reading it; and **keeps** `top_k` and `min_p`, which the gateway reads. The mode's offer, `supported_sampling_fields(OpenRouter)`, is what the gateway's schema reads — `temperature`, `top_k`, `top_p`, `min_p`, `max_tokens`, `seed`, `frequency_penalty`, `presence_penalty`, `repeat_penalty`, `thinking`, `reasoning_effort` — and is the **ceiling**: this is the one cloud whose list the catalogue narrows, because behind the gateway there is a different model per slug and the model's entry is the only thing that knows which of these it takes ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §2.4 D1, §3.5).

**A refusal to stop reasoning is answered, not reported.** Three turns ask for reasoning to be off — the auto-title, the compaction roll and impersonation ([6.7](#67-history-compression-rolling-summary), [11.8](#118-impersonation-writing-a-message-as-the-user)) — and an endpoint may be unable to honour it: measured on OpenRouter, `reasoning_effort: "none"` against a model that always reasons is answered `400 "Reasoning is mandatory for this endpoint and cannot be disabled"`, so those three failed on such a model while ordinary chat worked. The client now re-sends **once** without the field and **remembers** the answer for that server, so a session pays one refusal rather than one per silent turn. Narrow by construction: only a `400`, only when the turn actually asked, and only when the message names reasoning *and* its disabling — anything else surfaces as the failure it is, since answering a `503` by dropping a sampling field would file an outage as a capability. Where the provider publishes the answer it is read ahead of any refusal (xAI lists each model's efforts: `for_xai`, below), and a local `llama-server`, which accepts the request, never takes this path. See [docs/research/openrouter-external.md](docs/research/openrouter-external.md) §5 F2.

**The thinking switch reaches a gateway in the gateway's own field.** `thinking` is a llama.cpp field and a gateway never reads it — measured on OpenRouter, a wrong type in it is a `200` while a wrong type in `reasoning.enabled` is a `400` — so the settings' switch did nothing there: "on" left Claude Haiku 4.5 reasoning zero tokens on every route, "off" left Qwen 3.6 reasoning anyway. Where the endpoint's catalogue lists `reasoning` for the configured model, the client adds `reasoning: {enabled}` beside `thinking`: on when the switch is on, off when it is off **or** the turn carries `reasoning_budget: 0` (the orchestrator's own mute, read the same way by the Responses and Anthropic wires). Only a request with **no** effort changes — a chosen `reasoning_effort` already reaches the gateway, and the silent turns' `"none"` is one. "Off" is sent only where the catalogue states `reasoning.mandatory: false`, because a model that must reason refuses `enabled: false` with the same `400` as `"none"`; and a refusal of it anyway is answered by the recovery above, on the same memo, which then stops asking "off" while leaving "on" alone. No catalogue — every llama.cpp — sends the body unchanged. See [docs/history/gateway-thinking-switch.md](docs/history/gateway-thinking-switch.md).

**A server that types the thinking switch as an object gets it as one.** DeepSeek's API reads `thinking` as `{"type": "enabled" | "disabled"}` and answers llama.cpp's boolean with `422 "thinking: invalid type: boolean …, expected struct ThinkingOptions"`, so in the `external` mode every request failed there: ordinary turns for the default `true`, the silent turns for `false`. The client answers that refusal the way it answers the one above. It sends the same request once more with the switch as the object, and once that second request is not refused over `thinking` as well, every later request on that client is sent so from the start. A server that wanted the boolean after all refuses the object in the same terms, and teaches nothing. The rule is narrow by construction: a `400` or `422`, a message naming `thinking` and a boolean, and a request that carried the switch. The rest of the body travels unchanged, since DeepSeek ignores the llama.cpp fields it does not read and honours `reasoning_effort: "none"`. A llama.cpp is never refused, and its body is byte-identical. See [docs/research/deepseek-api.md](docs/research/deepseek-api.md).

**In the `deepseek` mode the client is told rather than taught** (`OpenAiClient::for_deepseek`, [docs/history/deepseek-mode.md](docs/history/deepseek-mode.md) §4.1). The switch is the object from the first request. A turn that asks for reasoning to be off — in any of the three ways (`wire::asks_reasoning_off`) — is sent `thinking: {"type": "disabled"}` and **no** `reasoning_effort`: the switch is what DeepSeek documents for this wire, and `"none"` a value it takes without naming. Every other effort goes **as it came**: DeepSeek maps the whole scale onto the three depths its list names (`low`, `high`, `max`) itself — `minimal`→`low`, `medium`→`high`, `xhigh`→`high` — and the nearest-tier rule the other wires use would read `medium` as `low`, where DeepSeek reads `high`.

**In the `openrouter` mode a muted turn is answered ahead of the refusal.** Reasoning travels there as the two fields the gateway reads: a chosen effort as `reasoning_effort`, the switch as `reasoning: {enabled}` under the rule above — and `thinking` and `reasoning_budget` do not travel at all. The three muted turns — the title, the compaction roll, impersonation — ask for reasoning to be off, and on a model whose catalogue entry says `reasoning.mandatory: true` that request can only fail: measured, such a model answers both `reasoning_effort: "none"` and `reasoning: {enabled: false}` with the `400` above, and the lowest effort it lists with a `200`. So on such a model the muted turn asks for **the lowest effort the entry's `reasoning.supported_efforts` lists** (`minimal` on Gemini 3.5 Flash, which lists no `none`) and sends no `reasoning` object — instead of being refused, re-sent without the field and billed at the model's default depth. A model that must reason and lists **no** efforts is asked nothing: there is nothing lower to ask for, and the request carries no reasoning field. "Must reason" also covers a server that has already refused, so a catalogue that said nothing, or said `false` wrongly, is corrected by the refusal itself; the `400` recovery above stays underneath, on the same memo. An effort the **user** chose is sent as chosen and not clamped to the entry's list: measured, the gateway accepts an effort the model does not list rather than refusing it. The measurements are recorded where the rule is: `gateway_muted_effort` in `src/shared/api/openai/wire.rs`.

**A value of the scale a model does not have becomes the nearest it has.** The effort is one scale for every provider, chosen once in the settings, and no two models take the same part of it. Measured on 2026-10-01 ([docs/research/effort-tiers.md](docs/research/effort-tiers.md) §2): ten OpenAI models take five different sets of `reasoning.effort` — `gpt-6-sol` has `none`, `gpt-6.1-sol` does not, nine of the ten refuse `minimal`, five take `max` — and nothing publishes a model's set but its own refusal (*"Supported values are: 'low', 'medium', 'high', 'xhigh', and 'max'"*). So on Responses a request goes out as chosen, and a `400` that names `reasoning.effort` (or quotes the value sent) is asked **once** more with the nearest value the refusal lists: among the depths, the closest on the ladder `minimal < low < medium < high < xhigh < max`, the lower one on a tie — never more reasoning than was asked for where less is as near. `none` is a switch, not a depth: refused, it becomes the **lowest** depth listed (`low` on `gpt-6.1-sol` — 0 reasoning tokens in 5 of 5 titles, where the field left out means the model's default `medium`, 29–96 tokens), or no effort at all when nothing is listed; and a depth never becomes `none`. That is the muted turn's case — the title, the roll, impersonation, a page summary, a director's checkpoint ask for `none` unprompted, so on `gpt-6.1-sol` they were the only turns failing — and equally the settings': one setting serves every model, so a depth chosen for one was a `400` on every turn of the next. What was sent instead is remembered for that client **only once it was accepted**, so a refusal read wrongly costs one round trip and teaches the client nothing; after that the turn asks in the learned words at once. A refused depth with nothing listed has nothing to become, and the refusal is reported as it came. The replacement is not announced in the chat: the field's description in the settings says it, and the log names each one learned.

**Gemini 3.x answers the same way without a list.** A muted turn asks 3.x for `thinkingLevel: "minimal"` — the level cannot be switched off — and `gemini-3.1-pro-preview`, `gemini-3.7-flash` and `gemini-3.8-flash` refuse it (*"Thinking level MINIMAL is not supported for this model"*), naming nothing in its place. A name containing `pro` is asked for `low` ahead of the refusal; any other model that refuses a level is asked once more for **the level above it** — the measured answer, since every model that refuses `minimal` takes `low` — under the same rule of remembering only what was accepted. The two Flash models were found by measurement, not by their names: before this, no chat on them got its title.

**Levels are the rule; the budget is 2.5's exception.** Which knob a model takes is read from its name, and the name test is the exception — `gemini-2.x` (and `1.x`) gets `thinkingBudget`, every other model `thinkingLevel`. It used to be the other way round, `contains("gemini-3")`, so every newer name fell to the budget: the four Gemini 4 models took it as a legacy knob (a muted turn's `thinkingBudget: 0` left `gemini-4-neon` thinking 181 tokens), and Gemma 4, which refuses a budget, failed every turn with thoughts on. A refusal of a level is read by whether it names one. *"Thinking level MINIMAL is not supported"* — every Gemini 4 model says it of a muted turn — is answered with the level above, as on 3.x; *"Thinking level is not supported for this model"*, naming none — Gemma 4's answer to `low` and `medium`, while it takes `minimal` and `high` — is answered by sending no level, the thoughts still on, at the model's own depth. Measured 2026-11-20 across Gemini 4, Gemma 4, the `-latest` aliases and 2.5 ([docs/journal/engine.md](docs/journal/engine.md), "Gemini 4 takes thinking levels").

**The scale is `none`, then six depths: `minimal`, `low`, `medium`, `high`, `xhigh`, `max`.** Each wire spells a chosen depth in its provider's own vocabulary, measured 2026-10-01: llama.cpp, Responses and the gateway are sent the word as it is (a llama.cpp passes any string to the chat template; the gateway maps a value a model does not list itself); **Anthropic**'s `output_config.effort` has `low`/`medium`/`high`/`xhigh`/`max`, so `minimal` rides as `low` and the top two go out as they are — `xhigh` rode as `high` until the API had the value — and a model without one of them (the 4.6 generation has `max` and no `xhigh`) answers with a list, *"Supported levels: high, low, max, medium"*, which is answered under the rule above; **Gemini**'s top is `high`, so `xhigh` and `max` ride there (the level on 3.x, the 24 576-token budget on 2.5); **xAI** publishes the efforts each model takes — `capabilities.reasoning_effort` on the model's entry — and its client reads them: a value outside the list goes out as the nearest in it (`max`, which no model has, as `xhigh`; `minimal`, which every model takes and none lists, as `low`, and the two reason alike), and a request not to reason — a muted turn, a zero budget, the thinking switch off with no effort chosen — is sent `none` where the model lists it (`grok-4.3`: no reasoning tokens at all, where the field left out was some three hundred) and the lowest listed depth where it does not (`grok-4.5`–`4.7`, whose default is `high`). A model that publishes no list refuses the parameter itself — *"does not support parameter reasoningEffort"*, whatever the value — and is asked once more without it, remembered once accepted.

**Claude's thinking has two shapes, and a model takes one of them.** A thinking turn goes out as `thinking: {type: "adaptive"}` — the only "on" mode from Opus 4.7 on, where a budget is a `400`. The 4.5 generation (`claude-haiku-4-5`, a current model, among it) has no adaptive mode and answers it `400 "adaptive thinking is not supported on this model"`; since the thinking switch is on by default, every ordinary turn on such a model failed. On that refusal the request is made **once** more as `{type: "enabled", budget_tokens, display: "summarized"}`, and the shape is kept for the client once accepted — the rule above, on a second refusal of its own. The chosen depth becomes the budget — `low` 1024, `medium` and a turn that names none 8192, `high` and above 24 576, the table the Gemini 2.5 wire maps the same scale onto — and `output_config.effort` is not sent, because Sonnet 4.5 and Haiku 4.5 refuse the parameter outright. The budget is **half the reply's cap at most** (`max_tokens` covers the thoughts and the answer, and the API refuses a budget that is not below it) and at least the API's floor of 1024; a cap with no room for that — below 2048 — sends the turn without thinking rather than not at all. Measured 2026-10-01 on all three models; the thoughts and their signature arrive as in the adaptive shape.

**Thinking off reaches Claude in the shape a model takes.** A muted turn — `thinking: false`, or a `reasoning_budget` of `0` beside the user's switch, as the orchestrator mutes its own turns — goes out as `thinking: {type: "disabled"}`. The 5.5 generation thinks when the field is absent, so leaving it out, as the wire did until 2026-11-01, turned nothing off. Each model answers in its own way, measured on 2026-11-01: Haiku 5.5 and the generations before 5.5 take `disabled`; Sonnet 5.5 refuses it with a `400` that names `{type: "between_tools"}` in its place, which turns off the thinking before the first output — all of it on a turn that calls no tool; Opus 5.5 and Fable 5.1 always think, refuse both, and are asked with no `thinking` at effort `low`. The client asks again in the shape the refusal names, at most twice, and keeps the shape once a request in it was accepted, under the rule above. A continuation (`/continue`) sends no `thinking`, as before ([docs/journal/engine.md](docs/journal/engine.md), *Thinking off reaches Claude*).

**What a provider publishes about a model, and why the refusal is read anyway.** OpenAI's model object says nothing of efforts. Anthropic's `GET /v1/models/{id}` lists `capabilities.thinking.types` and `capabilities.effort` per model, and xAI's `GET /v1/language-models/{id}` lists `capabilities.reasoning_effort`; Gemini says only `thinking: true`. The OpenAI, Anthropic and Gemini clients do not ask ahead: a refused request is free and only a model that needs the other answer meets it, once per client, while asking ahead would cost every session a request and still need the refusal's path under it. **xAI's is the one list that is read.** Its refusal names nothing; a muted turn there meets no refusal to learn from — the field left out is the model's default depth, an answer and the wrong one; and the entry that carries the list is the one the client fetches for the context window anyway (`GET /models/{name}`, which also resolves an alias the list of models does not carry as an id — measured 2026-10-01, [docs/research/effort-tiers.md](docs/research/effort-tiers.md) §9). With no entry — a fetch that failed, a name xAI does not know — `none` is left out and anything above `xhigh` is `xhigh`, which holds on every model that publishes a list.

| Parameter | HTTP field | Status |
|---|---|---|
| `Temperature` | `temperature` | ✅ carried over |
| `TopK` | `top_k` | ✅ carried over |
| `TopP` | `top_p` | ✅ carried over |
| `AlphaFrequency` | `frequency_penalty` | ✅ carried over |
| `AlphaPresence` | `presence_penalty` | ✅ carried over |
| `MaxTokens` | `max_tokens` | ✅ carried over |
| reasoning | `thinking` + `reasoning_effort` + `reasoning_budget` | ✅ reasoning on/level/budget |
| `MinP` | `min_p` | ✅ **llama.cpp extension** |
| `RepeatPenalty` / `RepeatLastN` | `repeat_penalty` / `repeat_last_n` | ✅ **llama.cpp extension** |
| `Seed` | `seed` | ✅ **per request** (`-1` = random) |
| `TypicalP`, `TopNSigma` | `typical_p`, `top_n_sigma` | ✅ **llama.cpp extension** |
| Mirostat* | `mirostat`/`mirostat_tau`/`mirostat_eta` | ✅ **llama.cpp extension** |
| DRY*, XTC* | `dry_*` (incl. `dry_sequence_breakers`), `xtc_*` | ✅ **llama.cpp extension** |
| Dynatemp* | `dynatemp_range`/`dynatemp_exponent` | ✅ **llama.cpp extension** (dynamic temperature) |
| Adaptive-p | `adaptive_target`/`adaptive_decay` | ✅ **llama.cpp extension** (experimental) |
| Sampler order | `samplers` (array of names) | ✅ **llama.cpp extension** |
| `MaxRetriesToRegenerateInvalidOutput` | — | not needed (structured outputs reduce "broken" output) |

### 8.2. Consequences

- The `SamplingConfig` model and the sampling settings UI (the "Sampling" section, "Assistant"/"Impersonation" subsections) include all the fields listed above. The llama.cpp extensions default to `None` — for old `settings.json` files and third-party servers behavior doesn't change until the user sets them.
- **A per-request random seed** is now available through the `seed` field (`-1` = random); regeneration variability can still also come from `temperature > 0`.
- A snapshot of the actually applied parameters is saved into `Message.metadata`.
- **Cloud dialects** ([ADR 0004](docs/decisions/0004-engine-contract-multi-provider.md)) accept only a subset of fields (`supported_sampling_fields`): OpenAI/Gemini strip llama.cpp extensions and reasoning signals; **Claude** supports `max_tokens` + extended thinking (`thinking`/`reasoning_effort` → `{type:"adaptive", display:"summarized"}` + `output_config.effort`; on the 4.5 generation, which has no adaptive mode, `{type:"enabled", budget_tokens}`; thinking off as `{type:"disabled"}`, or `between_tools` or the lowest effort where a model refuses it — [8.1](#81-mapping-onto-the-openai-compatible-api)), but **rejects** `temperature`/`top_p`/`top_k`, and the sampling's `reasoning_budget` is never sent (the 4.x models have "locked in" sampling). During tool use, Claude requires returning the thinking block with its signature in the same turn — this is handled by the agentic loop in memory, without persisting it. **Grok** (xAI, plain Chat Completions) takes `temperature`/`top_p`/`max_tokens`/`seed` + reasoning: the penalties are a hard `400` there, and `top_k`/`min_p`/`repeat_penalty` and the llama.cpp extensions are dropped in silence, so they are not offered. **DeepSeek** (its own API, plain Chat Completions) takes `temperature`/`top_p`/`frequency_penalty`/`presence_penalty`/`max_tokens`/`seed` + reasoning — what its request schema reads, measured by sending each field with a value of the wrong type; `top_k`/`min_p`/`repeat_penalty` and the llama.cpp extensions are dropped in silence. In thinking mode DeepSeek leaves `temperature` and the penalties without effect, `top_p` applies per model, and `seed` is honoured in part at best, never reproducibly ([docs/history/deepseek-mode.md](docs/history/deepseek-mode.md) §2.2). **OpenRouter** takes what [8.1](#81-mapping-onto-the-openai-compatible-api) lists for its dialect, narrowed per model by the gateway's catalogue. The settings UI and `get/set_sampling` show only the fields available for the current mode.

### 8.3. Override levels

Priority (highest → lowest): `Chat.sampling_override` (incl. changes made by the assistant via `set_sampling`) → `Profile.default_sampling` → the global `settings.json`.

---

## 9. Tool system

### 9.1. General model

- Tools are executed by the **client-side agentic loop** ([6.3](#63-client-side-agentic-loop)). Each is described by an OpenAI schema (`name`, `description`, `parameters` (JSON Schema), `strict`).
- The list of schemas of the enabled tools is sent to the server; the server (with constrained generation) returns syntactically valid `tool_calls`.
- A tool's result is a string (or a JSON string), added to the history as a `tool` message.
- Unlike attempt #1, web search and Python are **implemented by us** (the engine doesn't provide them).

### 9.2. The tool contract

```rust
/// An immutable snapshot of state at the start of the turn. No shared locks.
pub struct ToolContext {
    pub profile_id: Uuid,
    pub chat_id: Uuid,
    pub system_message: String,             // a snapshot of Chat.system_message
    pub effective_sampling: SamplingConfig, // the effective sampling (after the 8.3 priorities)
    pub last_user_message_at: DateTime<Utc>,
    pub storage: Arc<Storage>,              // notes/rag (internal synchronization, isolation by profile_id)
    pub engine: Arc<dyn EngineBackend>,     // for call_subagent
    pub sessions: Option<Arc<SessionBudget>>, // the turn's session budget (6.3, 11.6), shared with the tools; None for a background task
}

pub enum ChatEffect {                       // returned by a tool, applied by the orchestrator
    SetSystemMessage(String),
    SetSamplingOverride(PartialSamplingConfig),
}

pub struct ToolOutcome { pub result: String, pub effects: Vec<ChatEffect>, pub wrote: bool, pub prefill: Option<Prefill> }
// `wrote` — this call changed the profile's stored memory (the self-model or a note):
// set by a memory writer on the success path that returns after its storage call, never
// by a refusal; read by the silent loops to tell a stopped or quit task that acted on its
// window from one that only looked (docs/research/acted-by-effect.md §3.1).
// `prefill` — the engine's timing of a request this call made on its own (a page
// summary's), `None` from every other provider and from a stream that ended short;
// the loop that called the tool folds it into the largest prefill sample it keeps for
// the slow-prefill note (docs/research/page-summary-usage.md §3.2).

pub trait Tool: Send + Sync {
    fn id(&self) -> ToolId;
    fn schema(&self) -> ToolSchema;
    async fn invoke(&self, ctx: &ToolContext, args: serde_json::Value) -> Result<ToolOutcome>;
    /// May a call run at the same time as its neighbours in a round (6.3)? `true` is the author's claim:
    /// no effect a sibling call could observe, nothing changed outside the application, no exclusive
    /// resource, nothing to clean up if the future is dropped, never `danger()` (9.8). Default `false`.
    fn concurrent(&self) -> bool { false }
}
```

`ToolRegistry` holds the enabled tools, hands schemas to the engine, and maps names to implementations. Mutating tools return `effects` (rather than touching `Chat`); the orchestrator applies them itself (see [4.4.2](#442-chat-ownership-and-tools-a-simplification-vs-attempt-1)).

### 9.3. Tool roster

Semantics and signatures — as in attempt #1 (section 9.3 of its specification). In brief:

| Tool | Arguments | Behavior |
|---|---|---|
| `rag_search` | `{ query, top_k? }` | Embed the query → kNN in `rag_documents` (sqlite-vec, filtered by `profile_id`) → top-N fragments with sources. Refuses over a knowledge base another embedding model indexed, asked before **and after** the query is embedded ([9.3.4](#934-changing-the-embedding-model)). |
| `rag_add` | `{ text, source? }` | Chunking → embedding → written to `rag_documents` (`profile_id`). Returns the number of chunks. Every chunk of the text goes to the embedder in one call, which sends it in requests of at most 64 (the embedding lifecycle, below). |
| `note_save` | `{ content, tags? }` | Memory about the interlocutor and their world — what would still be true if the companion did not exist (projects, works, plans, places, family, setup, views; the companion's reading of their work), as a standalone statement naming who it is about, with topic tags ([§17.3](#173-tools), routing). Written to `notes` (`profile_id`). Returns the id, and up to three notes at or above the write-gate similarity (`0.70` in the bge-m3 scale, mapped per model, [§9.3.4](#934-changing-the-embedding-model)) when there are any — the note is already written, so the hint says a repeat is merged with the one it repeats (`note_merge`, both ids). Below the threshold the gate says nothing: a nearest note that is merely on a neighbouring topic is not shown. Observations at or above it are listed too, apart and under their own lead line: one holding the same fact about the interlocutor belongs in the note, and a merge that includes a note is a note ([§17.3](#173-tools), routing). |
| `note_recall` | `{ query?, tags?, limit? }` | Search notes (text/tags; optionally semantic), filtered by `profile_id`. |
| `python_exec` | `{ code }` | Executes Python in an isolated Wasmer/WASIX sandbox (by default) or a local interpreter — see [13.2](#132-python-execution). Returns stdout/stderr/error. Behind a global switch (disabled by default). |
| `web_search` | `{ query, max_results? }` | Searches DuckDuckGo (our own `reqwest` client) + extracts readable page content. Behind the `web_enabled` global switch (**off** by default, like Python and file access). See [9.3.1](#931-the-web-tool-our-own-implementation). |
| `fetch_url` | `{ url, focus?, summarize? }` | Fetch a page (`reqwest` + **rich** extraction `web::extract_rich` — prose plus headings and code blocks) and summarize it via `ctx.engine` (a one-turn request, like `call_subagent`). `summarize=false` → the extracted text with no model involved. A page over the attachment budget arrives as a **chat attachment** rather than cut — see [9.3.1](#931-the-web-tool-our-own-implementation). Behind the `web_enabled` global switch (network access; **off** by default). |
| `calculate` | `{ expression }` | Evaluates a math expression with our own recursive-descent evaluator (arithmetic, `^`, parens, `pi`/`e`/`tau` constants, `sqrt`/`sin`/`log`/`min`/`max`/… functions). No I/O, not gated. |
| `current_time` | `{ format? }` | Current date/time (local zone + UTC via `chrono`); `format` — a `strftime` string. No I/O, not gated. |
| `fs_read` / `fs_write` / `fs_list` | `{ path, … }` | Read/write/list local files. Behind the `fs_enabled` global switch (disabled by default, like Python), and **only inside `fs_root`**: with the row empty every call refuses and says which setting to fill — the whole disk is a deliberate value (`C:\`, `/`), never the default. Whatever the root, the app's own directories (the data root and the binary's directory, `Paths::app_dirs`) are neither read nor written, and a write through a symbolic link whose target is missing is refused (`features::tools::reach`; [docs/research/safe-defaults.md](docs/research/safe-defaults.md) D1, D2, N1). A file is read in its own encoding (`shared::text_decode`, §9.12), a file not in UTF-8 says which, and a binary is refused. |
| `get_sampling` | `{}` | Returns `ctx.effective_sampling` (JSON), restricted to the fields available in the current engine mode (`supported_sampling_fields`). |
| `set_sampling` | a partial `SamplingConfig` | Returns `ChatEffect::SetSamplingOverride`; applied starting from the next turn. The schema and the applicable fields are restricted to those available in the current mode (a cloud provider would reject the rest); unsupported keys are dropped, with the model notified. If no parameter is available in the current mode, `get_sampling`/`set_sampling` aren't offered to the model at all. |
| `get_system_message` | `{}` | Returns `ctx.system_message`. |
| `set_system_message` | `{ system_message }` | Returns `ChatEffect::SetSystemMessage`; applied starting from the next request build. The only tool that invalidates the chat's prefix cache (justified). |
| `get_last_user_message_time` | `{}` | When the user wrote before the message being answered (ISO 8601) and the gap between the two — the time since the previous exchange; the answered message's own age alongside; or that it is the user's first in the chat. On a turn that answers no message of theirs (a woken turn, a background task) — when they last wrote. Until 2026-10-21 it reported the message just sent ("7s ago") on every ordinary turn ([docs/research/companion-platform.md](docs/research/companion-platform.md) §2.2). |
| `get_llm_name` | `{}` | The name of the **language model** generating this turn, plus the engine mode — from the turn snapshot, never asked of the engine mid-turn. Honest "the engine does not say" when no name is known. See [9.14](#914-the-language-model-tools-get_llm_name-and-get_llm_history). |
| `get_llm_history` | `{}` | The profile's dated history of language-model changes, oldest first — recorded by the orchestrator after completed exchanges. See [9.14](#914-the-language-model-tools-get_llm_name-and-get_llm_history). |
| `call_subagent` | `{ name?, system_message, message }` | **The key feature** — a subagent with this turn's tools, run as a nested turn; its transcript stays on the call's record. See [9.3.2](#932-call_subagent). |
| `run_dialogue` | `{ a, b, opening, scene?, direction?, max_messages?, moderate_every? }` | A **directed dialogue** of two personas the caller composes, written by the same model and steered by a model-driven director that decides when it ends; the transcript stays on the call's record like a subagent's. See [9.13](#913-the-directed-dialogue-run_dialogue). |
| `send_followup_message` | `{}` | **Control** (opt., off by default) — write one more message as a separate reply. See [9.3.3](#933-conversation-control-tools). |
| `rewrite_current_message` | `{}` | **Control** (opt., off by default) — discard the current (in-progress) message and write it again. See [9.3.3](#933-conversation-control-tools). |
| `chat_search` | `{ query, top_k? }` | **Optional, off by default** — full-text search across the *other* chats of the profile, grouped by conversation with page addresses. See [9.11](#911-cross-chat-search-chat_search-and-chat_read). |
| `chat_read` | `{ chat, page? }` | **Optional, off by default** — read another conversation of the profile as a paged transcript. See [9.11](#911-cross-chat-search-chat_search-and-chat_read). |
| `branch_read` | `{ branch?, page?, chat? }` | **Optional, off by default** — the list of a conversation's parked branches, or one of them as a paged transcript. With `branch_search`, the only tools that reach a parked tail. See [9.17](#917-parked-branches-branch_read-and-branch_search). |
| `branch_search` | `{ query, top_k?, chat? }` | **Optional, off by default** — the parked messages of a conversation that say the query's words, grouped by branch, each with the page `branch_read` returns it on. A scan of the tails: the index holds none of them. See [9.17](#917-parked-branches-branch_read-and-branch_search). |
| `followup_plan` | `{ when, weekday, about }` | **Companion** — plan a return to this conversation about something the person said; offered only while the profile's *Follow-ups* switch is on. See [9.3.6](#936-follow-ups-the-companion-plans). |
| `followup_cancel` | `{ id }` | **Companion** — cancel one of this conversation's pending follow-ups. See [9.3.6](#936-follow-ups-the-companion-plans). |

**Concurrent-marked** (`Tool::concurrent()`, [9.2](#92-the-tool-contract); the loop's segments, [6.3](#63-client-side-agentic-loop)) — the readers that hold nothing and change nothing: `fs_read`/`fs_list`, `code_read`/`code_grep`/`code_list`, `attachment_read`/`attachment_search`, `chat_search`/`chat_read`, `branch_read`/`branch_search`, `history_read`/`history_search`, `get_self_model`/`get_sampling`/`get_llm_name`/`get_llm_history`, and `fetch_url`. Not marked, by name: `web_search` (the keyless chain's throttling under concurrent requests is unmeasured), `note_recall` (it writes vectors inside a read), `youtube_watch`, `python_exec`, `code_edit`/`code_write`/`code_build`/`code_run`/`code_test`, every MCP tool, `call_subagent`/`run_dialogue`, the control pair, and every writer. A registry test pins the marked set to this list and that none of it is dangerous ([9.8](#98-confirmation-for-dangerous-tool-calls)).

> **Embedding lifecycle**: a **dedicated** embedding server is used (ADR 0002) — a separate process on its own port, started at launch and kept alive; if not configured, RAG returns a clear error. See [decision #4](#161-accepted-decisions).
>
> **What stands between a tool and the endpoint** is four decorators over `Embedder`, outermost first: the model-change guard ([9.3.4](#934-changing-the-embedding-model)), the input convention ([9.3.5](#935-input-prefixes-per-model-input-convention)), the batch cap, and — for a cloud — the retry ([6.8](#68-transient-engine-failures-and-what-the-user-is-told)). The supervisor puts on the last two — the cap around every embedder that has an endpoint, the retry around a cloud's — and the orchestrator the first two, around whatever the supervisor built and on **every** road that installs an embedder, so no call site can forget one.
>
> **A request carries at most 64 texts** (`shared::api::embed_policy::MAX_INPUTS`, in every mode). A longer input is sent in parts, one after another, and answered as one list in the order it was given; a part that fails fails the call, since a caller holding half the vectors would have to know which half. The number rests on a measurement (2026-09-29, by sending more until the endpoint refused): Gemini's OpenAI-compatible embeddings endpoint refuses the 101st input (`400 "at most 100 requests can be in one batch"`), and so do two of the OpenRouter gateway's 33 embedding models, which are Gemini's; DeepInfra, behind the gateway's `baai/bge-m3`, takes 1024, OpenAI 2048, and a `llama-server` has no count of its own. So the cap has to stay under a hundred — a compile-time assertion holds it there — and at the default chunk size a request of 64 is some tens of thousands of tokens, inside the per-request token ceilings the providers publish. The application's own ingest batches (16 chunks for `/rag add`, attachment indexing and `/reindex`, 32 notes for the vector backfill) pass through whole. What the cap splits is a caller that sends everything it has at once: `rag_add`, which Gemini refused outright for any text of more than a hundred chunks.
>
> **An answer is held to its count**: a request — or a part of one — that comes back with a different number of vectors than it had texts is an error (*"the embedder answered N vectors for M inputs"*). Vectors are matched to their texts by position, so a part one vector short would shift every vector after it onto its neighbour's text, and nothing downstream could tell.

#### 9.3.1. The web tool (our own implementation)

Since the inference server doesn't provide built-in web search, we implement it ourselves:

- **Search**: a multi-provider fallback chain (DuckDuckGo lite/html → Mojeek → Ecosia) over `reqwest`; result parsing (`scraper`); anti-bot throttling detection. Throttling is not always a status code: Mojeek serves its captcha with **HTTP 200**, so a page that parsed to **zero** results is additionally checked for an interstitial (`is_challenge_page`) — otherwise a blocked provider counts as "answered, found nothing", which suppresses the honest "all providers are throttled" error and tells the model the web has nothing on the subject. The check runs **only** on an empty parse, so a real result set can never be mistaken for a challenge. Its anchor is the **`<title>` element**, not phrases in the body: a body-phrase list was the first fix and it silently expired when Mojeek rewrote the page out of every phrase it knew, which put the false "no results" back in front of the model. A title names what a page *is* and survives a rewording; and a title **containing the query** is a results page whatever else it says, which is what keeps a fruitless search for anti-bot topics working. The body phrases remain as a second signal for generically-titled pages.
- **Keyed providers** (`tools.web_provider`, spec §11.6). The keyless chain is scraped HTML under anti-bot pressure, and measured from a residential IP it answers roughly twice before every provider blocks — with a block outliving fifteen minutes of silence, and a real browser from the same IP blocked too, so this is a rate ceiling rather than something better headers can lift. So `web_search` will use a provider with an API key when one is configured: **Tavily** (`api.tavily.com`, `Authorization: Bearer`). The choice is `auto` (use the key when there is one) or `free_only` (ignore the stored key entirely) — a choice rather than a toggle because the slot set is what a second provider would extend; the key is stored machine-encrypted under its own `SecretKey::Search` slot, and a key entered in settings **wins** over the environment variable the settings name — the precedence `api_key_env` has everywhere else. **With no key configured the request path is byte-identical to the keyless tool**, which is the invariant a test pins: configuring a key is the whole opt-in.
- **Keyed providers come first when a key exists.** A dead round trip through a blocked scraper costs more seconds than a credit costs cents. The keyless chain is never removed — it is the last fallback under every setting and the default with no key, so a fresh install still searches.
- **A keyed provider's failures are read apart from each other**: `429` is a rate limit and takes the same cooldown as an anti-bot throttle; `401`/`403`/`402` mean the key is wrong, revoked or out of credit, and that does not fail the search (the chain continues) but is carried as the error the model is shown if *nothing* answers — otherwise a stale key would take web search down while a working keyless chain sat behind it, and the model would be told it was a network problem.
- **A result that arrives with its page text is not fetched again.** Tavily returns cleaned page content on request, which is the latency the keyed backend was chosen to avoid and one fewer automated request in front of the site's own anti-bot. Reranking runs over it exactly as over text the tool fetched itself.
- **The result names which backend answered.** The chain degrades silently by design — a keyed provider, then three scrapers, then nothing — and without it the model cannot tell a thin answer from a degraded one.
- **The chain order is adaptive**: a provider family that answered with a block is remembered for a few minutes and moved to the back, so the next search in the same turn does not re-pay the dead round trip. `lite.` and `html.duckduckgo.com` are one *family* — one operator, one per-IP throttle — so the chain is three independent providers, not four. A cooling family is reordered, **never skipped**: skipping would let a stale cooldown report "everything is throttled" with no request having gone out.
- **Content extraction**: result pages are fetched in parallel, and "readable" text is extracted from the HTML (`scraper`: paragraphs/lists from `<article>`/`<main>`, boilerplate `nav`/`header`/`footer`/`aside` discarded). "Best effort" — one page's fetch failure doesn't fail the whole search. This prose-only extraction is what **ranking** needs and stays deliberately narrow (1500 characters per page); `fetch_url`, which is read by the model rather than ranked, uses the **rich** extraction below.
- **A page is read in its own encoding** (`shared::http_text`, both tools). `reqwest` runs without its `charset` feature, so reading a body as a string meant reading it as UTF-8 whatever it declared — a windows-1251 page came back with U+FFFD for every letter, in the result, in the attachment made of it and in that attachment's search index ([docs/research/page-charset.md](docs/research/page-charset.md)). The body is decoded by an order, first match wins: a byte-order mark; **the bytes themselves when they read as UTF-8** — some non-ASCII, and more characters that decode than sequences that do not, since legacy text does not form UTF-8 by accident while a site moved to UTF-8 routinely keeps its old `<meta charset>`; for pure ASCII, whatever is declared; a declared encoding the bytes do not refute — the `Content-Type` charset or the document's own `<meta>`/XML declaration, looked for up to `<body>` rather than in a browser's first 1024 bytes, and where the two disagree, the one the detector agrees with; and with nothing usable declared, the detector Firefox runs on unlabelled pages (`chardetng`), hinted by the host's top-level domain. A declared UTF-8 the bytes refute is set aside rather than obeyed. A body the server compressed although the request advertises no compression (`gzip`, `deflate`) is unpacked first, its unpacked size bounded; a coding that cannot be undone is **reported** — the tool says that fetching again will fail the same way — rather than decoded as text.
- **Rich extraction** (`fetch_url` only, `web::extract_rich`): the same readability plus **section headings** (`## …`) and **code blocks** (fenced, with the language taken from a `language-*` class on the element or its inner `<code>`), in document order, whitespace inside code preserved and short code/headings exempt from the fragment floor. Prose-only extraction turns a documentation page into prose whose every "here is an example:" leads nowhere — measured on `docs.vlang.io`, which has no `<pre>` at all and wraps code in a bare `div.language-v`. A container that already emitted its content does not emit it twice (ancestry dedup).
- **A page over the budget becomes a chat attachment** (§9.7) instead of being cut: the threshold is `attachments.max_file_tokens`, exactly as `youtube_watch(transcript:)` uses it, so such an attachment is always *by reference* and is immediately paged (`attachment_read`) and, with an embedder configured, **searchable in the same turn**: its index starts at the end of the round that fetched it, and a search that meets it still being built waits for it ([§9.7](#97-chat-file-attachments-file-attach), [docs/research/attachment-birth-turn.md](docs/research/attachment-birth-turn.md)). The result says so — or, with no embedder configured, that the file is read by pages only. Below the threshold the text goes straight into the result. `summarize=true` still summarizes — from the head of the text, since the summarizer is a single-turn subagent — and attaches as well, so a partial summary is a starting point rather than the only access. A hard ceiling on one page's extracted text remains (1 000 000 characters — raised from 400 000, which cut this very specification off after §12) and, when reached, is **stated in the result and in the attachment**: silent truncation made a long page indistinguishable from a complete one, and "this is not the whole page" alone left the model hunting the attachment's end for a chapter the cut had removed. The result names the limit, the last Markdown heading before the cut and the page it starts on, for a body taken verbatim how many characters never arrived, and that no route reaches the rest (re-fetching returns the same beginning — tell the user which part is missing); it calls the attachment what was received, not the whole page. The attachment carries the cut in its header — which the pinned excerpt repeats every later turn — and a bracketed marker where its text stops. A body that is text rather than HTML (any `text/*` but HTML/XML, JSON, JavaScript) is taken verbatim and its header says so instead of claiming markup was removed; `text/markdown` used to fall to the HTML extractor, find no `<p>` and fail. Before any of that the **body** is read under a 32 MB ceiling counted as the bytes arrive — a server may send no `Content-Length`, and one that does is not obliged to be honest — and a page past it is refused in words instead of being pulled into memory for the twenty seconds the request has ([docs/research/safe-defaults.md](docs/research/safe-defaults.md) N3); `web_search`'s result fetches read through the same seam. **The attachment is named after the page, not its site** ([docs/research/page-attachment-name.md](docs/research/page-attachment-name.md)). A page states its name in `og:title`, an `<h1>` and its `<title>`, and its site's name in some of the same places — `docs.vlang.io` repeats one `<title>` on every page, `sector.biz.ua` one banner `<h1>` on every article — so the name is the one a second field confirms, first match wins: `og:title`, unless it is the site's own name (`og:site_name`, or the `<title>`'s last segment), without a trailing segment it shares with the `<title>`; an `<h1>` the `<title>` begins with, as the `<title>` spells it; the `<title>` without its last segment, where a title puts its site; the first `<h1>`; the `<title>`. Whitespace is collapsed, a heading's permalink mark trimmed, and the name clipped to 60 characters. A name a *different* page of the chat already holds gets the URL's last segment appended; re-fetching the same page keeps its name and replaces its own attachment.
- **The summary is a stream of the turn.** `summarize=true` makes one request of `ctx.engine` per page, and that request takes a permit of the engine section's `sessions` ([11.6](#116-the-settings-screen)) — and, under a shared KV pool, a reservation of it for the page's text plus the summary's cap ([6.3](#63-client-side-agentic-loop)) — through `ToolContext.sessions`, held around the summary's stream and around nothing else, so three pages fetched at once in a concurrent segment download together and, on a one-session engine, are summarised one after another; under a shared pool, as many at once as the pool holds; a background task's context carries the same budget on its silent lane ([6.3](#63-client-side-agentic-loop)). The request mutes reasoning as the title's does (`reasoning_budget = 0`): a thinking model spent its whole reply cap on thoughts and answered with nothing, on every page tried ([docs/research/page-summary-usage.md](docs/research/page-summary-usage.md) §2.1). Its stream's usage records under the summary's own kind of the budget ([6.3](#63-client-side-agentic-loop)) — a page's text is the one kind that under-counts as a rule — and the engine's timing of its prompt, the coldest the turn makes, rides the tool's outcome (`ToolOutcome.prefill`, [9.2](#92-the-tool-contract)) into the turn's largest sample for the slow-prefill note of [3.4](#34-managing-the-server-lifecycle), or a silent loop's landing ([docs/research/page-summary-usage.md](docs/research/page-summary-usage.md) §3).
- **Reranking**: results are reordered by embeddings (`ctx.embedder`, ADR 0002) by cosine similarity of the content to the query; if the embedder isn't available, the provider's original order is kept.
- Behind a global switch (privacy), **off by default**. It shipped on until 0.9.9 and was turned off because this was the one subsystem contradicting the app's own claim that everything it contacts is something the user configured: the engines the chain queries are picked by *us*, and the query is derived from the conversation ([docs/research/code-signing.md](docs/research/code-signing.md) §3.2). Turning the switch on is what chooses them. An existing `settings.json` keeps whatever value it already carries. Content fetching + reranking are gated by the call's `fetch_content` argument (default from `config.tools.web_fetch_content`, `true` by default); `false` → the fast "titles/snippets only" path.
- **Address policy** (`shared::net`, [docs/research/fetch-url-address-policy.md](docs/research/fetch-url-address-policy.md)). Both tools follow addresses the *model* chose — `fetch_url` directly, `web_search` through whatever the provider ranked — and such a URL routinely comes from a page just read, a search result or an attached document. So both refuse anything not publicly routable: loopback, the private ranges, link-local (where the cloud metadata endpoint lives), CGNAT, multicast and reserved space, each also in its **IPv4-mapped IPv6** spelling. Three mechanisms, because one is not enough: the check lives inside the client's **DNS resolver**, so the address that was approved is the address connected to (no rebinding window) and *every* address a name resolves to is judged, not the first; an **IP literal** is checked before the request, since `hyper` parses a literal host itself and never calls the resolver; and every **redirect hop** is checked again. The refusal names every closed route — no other tool reaches it either, and retrying by IP, by hostname or through a redirector is pointless — because a message that only says "cannot" spends the model's next three turns. `tools.web_allow_private` (**off** by default) opens the private ranges for someone whose model should read an internal service; it does not touch `/image attach <url>`, which the user types (§9.10), nor the engine addresses in settings, which are LAN by design.

#### 9.3.2. `call_subagent`

- **Purpose**: delegate a task — or get a **second opinion** — to a **subagent**: the same model under a system message the main agent composes, with an optional display `name` for the persona. The response differs from the agent's own point of view, which (by hypothesis) increases self-awareness and quality; with tools, the subagent can also *do* the work it is asked. Design and the decided forks: [docs/research/subagent-chats.md](docs/research/subagent-chats.md), [ADR 0010](docs/decisions/0010-subagent-nested-turn.md).
- **A loop-executed tool.** Like the conversation-control pair ([9.3.3](#933-conversation-control-tools-send_followup_message--rewrite_current_message)), the `Tool` impl exists for the schema, the catalog and the profile toggle; the agentic loop ([6.3](#63-client-side-agentic-loop)) recognises the name and runs the subagent itself — after the disabled gate and the confirmation gate ([9.8](#98-confirmation-for-dangerous-tool-calls)), inside the turn's cancellation, with a tool card and a record like any call. A tool sees only `ToolContext`; the registry, the confirmation channel and the UI sender a tool-using subagent needs live in the loop.
- **A nested turn.** The subagent is a child agentic loop of the same type as the turn's own, sharing the turn's engine, registry, confirmation round trip (a dangerous call inside the run asks the user exactly as outside; "allow for this turn" covers both), generation id and limits. It has its own request — `system = system_message`, one user message = `message` — its own context, round counters and a child cancellation token, and a **muted** event stream: nothing of it reaches the parent's bubble except the token counter, which continues the parent's — and a quiet status-bar chip, *"subagent «name» · round N · tool"*, reported around the muted sink at each round's start and each tool's entry and cleared when the run ends, so a parent turn parked inside a delegation for minutes never reads as a stuck "generating" (docs/lessons.md §4). The chip is worded by the screen in the interface language, guarded by the generation id, and goes with the turn. **The transcript is visible while it runs** ([docs/history/subagent-live.md](docs/history/subagent-live.md)): the generation task reports its progress to the orchestrator on the same channel the result travels (so progress and result arrive in order) — each filed round of the parent and of the subagent, the run's start (its id minted up front and kept by the landed record) and its end — and the orchestrator mirrors the turn in an in-flight table that every transcript path resolves through. So a running run is a row of the list under its parent, marked *running*, with its count growing as rounds file; it opens read-only with the rounds so far and grows as more file; it can be renamed (the title lands on the record as a manual one); and moving between the parent and that transcript — either way — **does not cancel the turn**, the one exception to "a switch cancels" ([11.2](#112-the-chat-list-an-overlay)). Nothing of this is persisted: the mirror is dropped at landing, and a crash loses the turn as before. **The subagent's text streams into its open transcript** (history plan §8): its loop's stream — text, thoughts, tool cards, its own token count — travels to the orchestrator as progress on the same channel as its filed rounds (so it can never arrive out of order with them), is kept as the round in progress, and is forwarded to the screen under the run's own stream id while the transcript is the open conversation; a transcript opened mid-round starts with what has already streamed.
- **What it gets.** The turn's effective tool set **minus** `call_subagent` and `start_subagent` (no nesting — a loop below the top refuses the names regardless of the set), `history_read`/`history_search` (the *parent's* folded history), `branch_read`/`branch_search` (the parent's parked branches, [9.17](#917-parked-branches-branch_read-and-branch_search)) and the self-model family with its injection (the profile persona's identity, not the subagent's). The turn's environment otherwise: the same attached files (`attachment_read`/`attachment_search`, under the parent's index), the same project and change journal (`code_*` edits show in the parent's `F4`), notes, RAG, web, Python, `fs_*`, MCP, the control tools; its system prompt carries the parent's attachment and workspace blocks. **Never the parent's messages** — the main agent decides what to pass.
- **Effects** go to the chat they describe: `set_system_message`/`set_sampling` to the run, an attachment a tool produced to the parent (and into both loops' snapshots).
- **The transcript** — the persona, `User(message)` and the run's rounds exactly as any chat stores them — lives **on the call's `ToolCallRecord`** (`subagent: SubagentRun`, [5.1](#51-core-entities-entities)), inside the parent's file: it is part of the exchange that made it, travels with it into `Chat.deleted` on `Ctrl+E`/`Ctrl+R`, is hidden with the parent, and is ignored by request replay (a request with a stored run is byte-identical to one without). It carries a title (the `name`, else the first line of `message`, until a person or the model names it — **the automatic titling fires at landing** for every run with a substantive reply, under *either* `interface.auto_title` point, since a transcript's question and reply arrive together; `Off` is quiet, and a hand-named run is left alone, [11.2](#112-the-chat-list-an-overlay)), an outcome (`completed`/`cancelled`/`timed_out`/`failed`/`round_limit`), the tokens it cost, and an id for a `chat://` reference ([11.3](#113-the-message-feed)).
- **The result** the main agent gets: the subagent's final reply, then one line naming the transcript's `chat://` address and — when the run did not complete — why. The run lands on the record together with the turn; until the list snapshot carries it, the address in the card is plain text (the "resolves or it is not a reference" rule).
- **Limits**: `max_tool_rounds` and `workspace.max_rounds` apply to the run as to the turn (each run spends one round of the parent's budget, as before); `tools.subagent_max_tokens` caps each of its replies (min'ed with the effective `max_tokens`); `tools.subagent_run_timeout_secs` bounds the whole run. `Esc` on the turn cancels the run with it; the partial transcript lands as `cancelled`. The run's request streams count against the engine's `sessions` ([11.6](#116-the-settings-screen)) like the turn's own: at the default of 1 the parent's stream, the subagent's rounds and any sibling run take turns, one stream at a time ([docs/research/parallel-subagents.md](docs/research/parallel-subagents.md) §4.2); above 1, each round reserves its share of a shared KV pool and waits for room rather than overflowing it ([6.3](#63-client-side-agentic-loop)).
- **Several subagents in one reply — the parallel group** (research §4.1–§4.6; ADR 0010, amended). The model decides, the way Claude Code's agents do: when a reply carries several `call_subagent` calls, the round runs in three phases — the ordinary calls resolve in the model's order as they always did; then the subagent calls run **at once**, at most `tools.subagent_parallel` of them (default **1**: one after another, in the model's order — the behaviour the tool shipped with), the rest starting as siblings finish; then the tool results and records are written in the model's order, so the request history and the stored message are exactly what a sequential round would have left. Their request streams share the engine's `sessions` ([11.6](#116-the-settings-screen)): with fewer sessions than runs the subagents take turns round by round — measured free on llama.cpp, whose RAM prompt cache restores an interleaved context — with more, they stream together, as far as the pool holds them: a round that would not fit next to a sibling's stream waits for it to end instead of provoking the server's collective "Context size has been exceeded" ([6.3](#63-client-side-agentic-loop)). Each card opens when the group starts and closes as its run lands, whatever the order; every run is a row of the list while it runs, opens read-only and streams while open, and moving between the parent and any of them does not cancel the turn. A dangerous call inside two runs asks **one popup at a time** — the second waits for the first answer, and "allow for this turn" given to the first covers the second. One run's timeout ends that run alone; `Esc` ends them all. The status-bar chip counts the runs and names the latest report (*"3 sub-agents · «Critic» · round 2 · web_search"*). Above 1 the tool's description tells the model the contract with the number (*"several call_subagent calls in one message run concurrently, up to N at a time"* — measured to lift a small model from three two-call replies in five to five); at 1 the description is unchanged. `run_dialogue` is not a member of the group: it runs at its position, sequentially inside, as ADR 0011 requires. The parent's round budget spends one round per round, whatever the group's size.
- **A run in the background — `start_subagent`** ([docs/research/background-subagents.md](docs/research/background-subagents.md) §4; ADR 0010, amended a second time). Opt-in: `tools.subagent_background` (off) puts the twin in the catalog's effective set — same parameters, its own description — and until then no request differs by a byte. The call **returns at once** with a *started* line naming the transcript's `chat://` address, and the run leaves the turn: its own task, its own cancellation token (`Esc` ends the turn and not the run), the app's session budget — one `Arc` the turns and the runs share, so at `sessions = 1` a run and the next turn take turns round by round, and under a pool the admission guard covers both ([6.3](#63-client-side-agentic-loop)). Everything else a subagent is, a background one is: the same tools and environment (minus the nested-run family), the same limits and timeout, the transcript on the call's record, the row under its parent marked *running* past the turn's end, the read-only screen that streams while it runs, search, titling, and a switch to it that cancels nothing. The record lands **with the turn as a placeholder** (`background`, no outcome) and is filled in **by id** when the run ends — the auto-title's route; a run that ends while a turn is still running in its chat waits for that turn to land, so its rows never come first. The result is a **task notification**: a stored `System` row of the parent chat (the feed's note look; `Message::notification` names the run) that the model reads as *user* text — merged in front of the next user message on the wire, alone when it starts a turn — worded with the run's reply or the same status line a foreground run returns, and a preamble saying it is not the user's message and grants nothing. When the chat is open and idle the app **starts a turn on it** (`tools.subagent_background_wake`, on) and the assistant reports the result; a chat the user is not looking at keeps the note for their return **and is marked unread in the chat list** (`Chat.unread`, additive: set as the notification lands, cleared by opening the chat — so a result nobody came back to is still visible after a restart). A background run **never asks for a confirmation** — there is no one to ask (the research's fork F3, the user's decision) — so **while `confirm_dangerous` is on it is not offered the dangerous tools at all**: they are left out of its tool list and it plans without them, rather than acting on calls the user asked to confirm ([docs/research/safe-defaults.md](docs/research/safe-defaults.md) D7). With the setting off it gets them as a foreground sub-agent does. `/subagents stop [n]` ends the n-th run out ([11.7](#117-commands)), and so does **`F6` on that run's own open transcript** — the key the screen advertises only while the run streams, where `Esc` merely goes back ([11.2](#112-the-chat-list-an-overlay)); taking back or regenerating the exchange that started one ends it and lands it onto the archived record without a notification; `Quit` lands every run out as *cancelled* before the exit flush; a record stored with `background` and no outcome reads as *unfinished* in the list — never as running, which only the live mirror can say. `tools.subagent_background_max` (2) caps the runs out at once — sub-agents and background dialogues ([9.13](#913-the-directed-dialogue-run_dialogue)) together, since what the cap protects is shared: a call past it is refused with a result naming the setting. A dialogue's notification is worded for a scene and carries the director's closing result where a sub-agent's carries its final reply. The status bar shows *"in background: n"* while any run is out; the tasks screen (`F7`, [11.10](#1110-the-tasks-screen-f7)) lists every run — out or landed — across every chat, a running one with its position, and stops one with the same `F6`. A run's neighbours on the pool include the app's own background requests, one at a time on the budget's silent lane ([6.3](#63-client-side-agentic-loop)) — and a run's round that does not fit beside one displaces it as a turn's does.

#### 9.3.3. Conversation control tools (`send_followup_message` / `rewrite_current_message`)

Unlike ordinary tools (which return a text result without touching the conversation's structure), these are **control-flow** tools: they're recognized by the orchestrator's client-side agentic loop itself (`app/orchestrator/generation.rs`), not by `Tool::invoke`. The `Tool` implementations (`features/tools/control.rs`) exist only for the schema/description/registration/gating. Both are **optional** and **disabled by default**: they're not in `default_tool_ids` (so `reconcile_tools` doesn't enable them), but they are in the `all_tool_ids` catalog — toggles in profile settings. The loop only recognizes them when they're actually enabled in the profile (otherwise it's an ordinary refusal).

- **`send_followup_message`** ("write another message"): the assistant can finish writing its current message, then call the tool — after which it writes a **second reply**, shown as a **separate bubble** right after the first one. Implementation: the loop finalizes the current round's text as a message, adds a tool-result "permission granted", and continues the loop; the next round is the second message. Alternation and inference are standard (`assistant(tool_call) → tool → assistant`), no synthetic user turn is inserted. The "separate bubble" is enforced by the `Message.new_bubble` flag (honored by `from_messages`, which doesn't merge it into the previous assistant block); the control tool's internal tool block is hidden in the feed.
- **`rewrite_current_message`** ("rewrite my current message"): if, partway through writing, the assistant realizes it answered incorrectly, it calls the tool — the current round's accumulated text is **discarded** (the UI clears the bubble to be rewritten), and the next round writes the message from scratch. During the rewrite round, the request **includes** the prior `assistant(partial + tool_call)` + the tool result (the model sees "you were asked to rewrite"); once done, the discarded assistant message and its tool message **move into `Chat.deleted`** (the archive of §11.7 — not a branch: the replaced text was the assistant's own draft, not a continuation the person may return to) — no longer part of inference/the feed, but preserved for manual recovery via JSON editing.

Both are subject to `max_tool_rounds` (each call = one round) — a backstop against endless "extra messages"/"rewrites". UI signals — the `AppEvent::AssistantContinue`/`AssistantRewrite` events (the live feed matches a reload from history).

#### 9.3.4. Changing the embedding model

Stored vectors are only comparable to a query embedded by the **same** model, so
swapping the embedding model silently invalidates everything already indexed.
Dimensionality cannot establish identity — `bge-m3` and
`multilingual-e5-large-instruct` are both 1024-d, yet the same text embedded by
both scores a cosine of only ~0.37, and every existing guard waves the swap
through. See
[docs/research/embedding-model-change-reindex.md](docs/research/embedding-model-change-reindex.md).

- **Detection is behavioural, not config-based.** A fixed canary string is
  embedded and stored (`meta`, together with the model's display name); on the
  next run it is embedded again and compared. This also catches what a config
  fingerprint cannot: the same GGUF path re-pointed at another file, a
  requantization, or a server restarted with different pooling flags. The check
  runs **lazily, on the first real embedding call** after launch or after an
  embedding-settings change — embeddings have no readiness probe (ADR 0002), so
  there is no startup moment when a managed server is known to be up. A failed
  check never blocks the actual work; it simply retries.
- **The guard is armed by every road that installs an embedder** — the start-up,
  an edit of the embedding settings, and the relaunch of a managed embedding
  server that died. It is an argument of the one function that installs an
  embedder (`EngineManager::apply_embed`, its `dress`), not a step a caller takes
  afterwards, because it used to be one: the start-up took it, an edit and a
  relaunch did not, and from the first change of the embedding settings until
  the restart the application ran on the bare client — no check that the stored
  vectors belong to the model now answering, at the one moment the check exists
  for, and no input markers ([§9.3.5](#935-input-prefixes-per-model-input-convention)).
  See [docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §9, A1.
- **Nothing is deleted — a whole *generation* is retired.** Vectors are stamped
  with the **embedding generation** they were produced under (a monotonic
  counter in `meta`, mirrored by an `embed_gen` column on the rows those vectors
  belong to); a detected change bumps the counter, so one increment retires
  the entire database while every row stays where it is. Keeping the rows is
  what makes re-embedding possible at all — it works from the text they already
  hold — and it makes switching *back* to a previous model cost nothing. Rows
  written before the marker existed carry no generation and read as foreign,
  which is the correct default: every row in an existing installation is one.
- **Each store then follows the cheapest correct route**, all of which already
  existed:
  - **notes and `@self` observations** — a foreign vector is invisible to
    semantic search and its note is listed as needing one, so the existing lazy
    backfill re-embeds it on the next semantic path: self-healing, and it costs
    the user nothing. This is the most valuable half of the fix — nothing ever
    refreshed note vectors, so on a dimension change semantic recall silently
    returned arbitrary notes and every duplicate gate stopped firing.
  - **chat attachment indexes** — a foreign index reads as absent (§9.7), so
    `attachment_search` degrades to its "nothing indexed" answer and
    `attachment_read`, the guaranteed page-by-page path, is unaffected.
  - **the knowledge base** — too large to heal on a read path, and it is the
    user's own data, so the affected profiles are additionally recorded as stale
    and `rag_search` **refuses** over them, naming `/reindex` as the fix.
    Refusing rather than warning: the vectors are in a different space, so
    results would be noise dressed up as answers. The tool asks whether the
    base is stale **twice** — before the query is embedded and after —
    because the check above is lazy: the first request a newly installed
    embedder serves may be this query's own, so the base can be sound at the
    top of the tool and another model's at its bottom. Seen on a live switch
    before the second question existed: five passages "found", with the
    notice of the change beside them.
- **Staleness is per profile**, because `/rag rebuild` is. The mark is lifted by
  `/reindex` once that base holds no old-model vectors at all, by a rebuild (as
  soon as the old chunks are deleted, so it stays correct even if the rebuild is
  cancelled or some sources fail — nothing old survives either way), and by
  `/rag remove` once the base is empty, which closes the dead end "removed
  everything, re-added under the new model, still refused".
- **Honesty over noise.** The fingerprint is recorded **after** the generation is
  retired, so an interrupted run redoes it and a healthy launch never
  re-invalidates. A first run with nothing recorded is **silent** — with no prior
  fingerprint there is no evidence anything is stale. The user is told only when
  something was actually affected, and only the knowledge base asks anything of
  them.

**Re-embedding: the `/reindex` command.** Retiring a generation defines a work
queue — *every row whose generation is not the current one* — and `/reindex`
drains it: for each such row, embed the text it already stores, replace the
vector, stamp the generation. It runs in the background with the same progress
banner as `/rag add`, and can be cancelled.

- **Re-embedding is not re-chunking**, which is why this is a command of its own
  rather than a wider `/rag rebuild`. It needs no source text and no chunker, so
  it repairs legacy knowledge-base rows whose stored text is absent and whose
  file is gone (a rebuild counts those as errors and drops them); it covers
  **every** profile in one run instead of one switch per profile; it brings
  attachment indexes back without the user re-attaching each file; and it keeps
  chunk ids stable, so nothing downstream is invalidated. `/rag rebuild` keeps
  its own meaning — re-chunk one profile after a chunking-parameter change.
- **And it builds what has no vectors at all** (the backfill stage, which runs after
  the attachments' own, whose fragments it shares). Re-embedding assumes rows to
  re-embed, and a chat attachment can be
  missing them entirely — most plainly after a data directory is carried to
  another machine without `data.db` ([§5.2](#52-data-storage)): the chats arrive,
  and with them every attachment's snapshot text, but no index over it. The text
  is in the chat file, so this needs no re-attaching either: the stage walks the
  chat files and builds every by-reference attachment whose index is missing or
  unfinished, through the same code path `/file attach` uses, but for one being
  indexed at that moment. Inline attachments
  are skipped (they are never indexed — their whole text is in the request), and
  so are hidden chats. The two halves are disjoint by construction: rows from an
  older model are the re-embed queue's work, rows that are not there the backfill's,
  so nothing is done twice. One file is one step of the progress banner and many
  vectors in the database, so the banner counts files and the closing note counts
  vectors.
- **Top-level, not a `/rag` subcommand**, because it spans notes, chat
  attachments and every profile's knowledge base: filing it under the
  knowledge-base family would misdescribe its scope. That scope is not a breach
  of the `profile_id` isolation invariant (§9.5) — the job serves no query, it
  rewrites a row's vector under the partition key the row already carries.
- **Resumable, and safe to interrupt.** Stamping a row removes it from the
  queue, so an interrupted run leaves a consistent partial state and a rerun
  continues exactly where it stopped. The vector is written before the stamp,
  never the other way round, so a crash in between simply makes the row look
  foreign and it is redone. Knowledge-base search stays refused meanwhile: the
  stale marks are lifted only when the queue is genuinely empty, so a cancelled
  or partly failed run correctly leaves them in place.
- **A dimensionality change needs no special case.** The vector tables are
  fixed-width, so they are dropped up front (keeping the document rows, the
  fingerprint and the stale marks), after which every row simply reads as
  foreign and takes the same path. They are recreated at the new width on the
  first write.

**Thresholds follow the model.** Detecting a change and completing it are not
enough on their own, because the gates that decide when two pieces of memory
mean the same thing — the duplicate-pair threshold of the consolidation
overviews (`0.85`), the related-trait gate of `update_user_model` (`0.72`,
[§17.3](#173-tools)), the summary↔observation overlap (`0.62`) and the write
gates of `note_save`/`add_insight` (`0.70`, [§9.3](#93-tool-roster)) — are absolute
cosines derived from live runs against bge-m3, i.e. positions inside *that*
model's distribution. Cosine distributions differ sharply: measured on a fixed
probe corpus, `multilingual-e5-large-instruct`'s usable range between
"unrelated" and "paraphrase" is **2.6× narrower** than bge-m3's, so used raw its
gates would call unrelated traits duplicates. A correct reindex alone would trade
a silent failure ("the gates never fire") for a loud wrong one ("the gates fire
on everything").

- **The constants keep their values and their meaning**; what changes is that
  they are *read* as positions in a reference scale and mapped into the range
  the active model actually has. The map is affine, anchored on the two
  measured means of the reference model — so bge-m3 maps to itself.
- **Calibration is automatic, not a table of known models.** A table would only
  help models someone has already measured; an arbitrary local GGUF would still
  be handed the reference numbers. Instead a fixed probe corpus — pairs of short
  statements of the kind the gates actually judge, half meaning the same thing
  and half unrelated — is embedded **once**, on the same once-per-model path
  that records the fingerprint, and the two means are stored beside it in
  `meta`. Cost: one extra request of 32 short strings per model change.
- **The absence of a calibration is the identity**, and every failure degrades
  to it: a probe that cannot be embedded or read back, a batch that does not
  describe the corpus, or a measurement that is degenerate (non-finite, out of
  range, or with a zero/inverted span) all leave the thresholds passing through
  **unchanged**. So an installation that has not changed its embedding model is
  unaffected, and a failed calibration can only leave the gates as they were —
  never make them wilder. Calibration failure is logged, never fatal.
- **Where a threshold is shown to the model** (the consolidation overviews print
  the cut-off they selected pairs with), the **effective** value is shown, so
  the number never contradicts the selection beside it.

The probe corpus is a measurement fixture, not prose: it is deliberately
bilingual and phrased in the register the gates operate in, and editing it
invalidates the reference constants and every threshold derived from them. See
[docs/research/embedding-model-change-reindex.md](docs/research/embedding-model-change-reindex.md)
§6 and §8.2.

#### 9.3.5. Input prefixes (per-model input convention)

Some embedding families expect each input marked with its **role**: base e5 wants
`query: ` / `passage: `, the `-instruct` variants want an instruction-shaped
query and a **bare** passage, and bge-m3 — the model the project is calibrated
against — wants no marker at all. So a convention is a per-model choice of three,
not a switch. Setting: "Input prefixes" in the Embeddings tab, default `none`.
See
[docs/research/embedding-input-prefixes.md](docs/research/embedding-input-prefixes.md).

- **What it buys, measured.** On a 40-document / 14-query corpus the prefixes
  changed **no ranking at all** on e5 (12/14 top-1 under every convention); what
  improves is separation — the mean margin by 15% and the **smallest** margin
  25×, from an arbitrary 0.0002 tie to 0.0056. Real robustness, not a correctness
  fix, and the feature is documented as such rather than oversold.
- **A wrong convention is worse than none**, which is why `none` is the default
  and nothing is ever selected automatically: prefixing bge-m3 costs it a rank
  (11/14 → 10/14) and 31% of its margin. When a model change is detected and the
  new model's *name* suggests a convention, the notice says so — a hint, never an
  action.
- **The role is stated at every call site and has no default.** Only a search
  query against a stored index is `Query`; everything stored, and everything
  compared against something stored, is `Passage` — including the sites that read
  like queries but feed the similarity gates (the `note_save` and `add_insight`
  duplicate gates, the related-trait gate, the summary↔observation overlap). All
  of those are symmetric comparisons, so both sides must be marked the same way;
  a mismatched role on one side costs up to 17% of a compressed model's usable
  range. Web-search reranking is the only genuinely mixed site and issues two
  requests.
- **Turning prefixes on is a change of vector space**, and is treated as exactly
  that: the marker is applied by a decorator sitting *inside* the model-change
  guard, so the canary and the calibration probes go through it — and put on
  with the guard, by every road that installs an embedder (§9.3.4), so a
  convention chosen in the settings is in force once the edit is applied, not
  at the next start. Switching the
  convention therefore bumps the embedding generation and offers `/reindex`, just
  like swapping the model (§9.3.4), and a model's similarity range is always
  measured in the same dressing its real text gets. The canary carries the
  passage role: stored vectors are all passage-role, so changing only the *query*
  marker alters retrieval without invalidating anything and correctly forces no
  reindex.

#### 9.3.6. Follow-ups the companion plans

**What.** A companion profile with *Follow-ups* on (`Profile.companion.followups`,
off by default, §10) can plan to come back to something the person said — an
interview, a trip, a reminder they asked for — and, when the time comes, write to
them first in that conversation
([docs/research/companion-platform.md](docs/research/companion-platform.md) C4 (a),
§3.5; the owner's F5 (a) and F9 (a)). Check-ins on a schedule and a greeting from
memory (C4 (b), (c)) are not built.

**The tools.** `followup_plan { when, weekday, about }` writes a pending follow-up
of this conversation to SQLite (`followups`, §5.2): `when` is the person's wall
clock, `YYYY-MM-DD HH:MM`; `weekday` is the day the model means, and a date it
contradicts is refused with the next seven days spelled out — gpt-oss put
"Friday" on a Thursday in 4 of 10 probe runs, and with the check it planned the
right day in 5 of 5. A time in the past, more than a year ahead, or an unreadable
one is refused with the time now; a conversation holds at most 5 pending and a
profile 20. The answer names the time, how far it is, the time now, the id, and
the conversation's other pending ones, so a duplicate can be noticed.
`followup_cancel { id }` cancels one of this conversation's. Both are offered only
while the switch is on (`ToolGate::Followups`), never to a sub-agent, and their
wording — plan only when the person's own words give a reason, never to keep in
touch or because they might be away — was measured before it shipped: across
five models, one plan in 70 runs about a film, a networking question or a bad day
at work (none in 95 under the first wording), and a plan for an interview, a
surgery or a reminder asked for in 84 of 95 (§3.5 there).

**Delivery.** The orchestrator keeps the earliest moment a pending follow-up may
be delivered — due, outside the profile's **quiet hours** (`quiet_from` to
`quiet_until`, 22 to 8 by default), and on a day under the profile's **cap**
(`followups_per_day`, 3 by default) — and sleeps until then, at most a minute at a
time (a follow-up is due by the wall clock, and a monotonic timer stops while the
machine sleeps). A due follow-up becomes a **notice row** in its conversation —
a task notification (§9.3.2) marked as a follow-up (`Message.followup`): the time
now, when it was planned and what about, and when it was due if it is half an hour
late or more — and is marked delivered, once. One due while the app was closed is
delivered at the next start; several due in one conversation are rows of their own
and one wake. A conversation the person is not in is marked unread; a turn running
in the open one holds the delivery until it ends.

**The wake.** The companion is woken on the open conversation whose last row is a
follow-up's notice, when nothing is generating and the engine is ready — at the
delivery, when the person opens that conversation (the owner's F5 (i)), when the
engine comes up, when the turn that held it ends. On the wire the notice is user
text (§9.3.2); standing alone it ends with the choice to **write first or answer
exactly `<silent>`**, added when the request is built and never stored, so a notice
the person's next message merges with carries no such choice. A woken turn whose
reply is `<silent>` leaves no trace: the reply is dropped, and when the turn did
nothing else, the notices it answered go too (§7, rule 2 there). Regenerating a
reply to a notice is a woken turn again.

**Cancelling.** The person cancels on the tasks screen (§11.10); the model with
`followup_cancel`; a deleted conversation or profile takes its follow-ups with it;
taking an exchange back or regenerating it cancels what it planned — every pending
follow-up of the conversation created at or after its last remaining row. A
profile whose switch is off keeps its pending ones, listed as paused and delivered
once the switch is on again.

### 9.4. Enabling tools

- `Profile.enabled_tools` — which tools are available in a given profile's chats (toggles in profile settings).
- Global "master switches" for external tools (web — gates `web_search`, `fetch_url` and `youtube_watch`; Python; file access `fs_enabled` — gates `fs_read`/`fs_write`/`fs_list`; image generation `image_gen.enabled` — gates `image_generate`, [9.15](#915-drawing-a-picture-image_generate)) — in the tools settings (privacy/security). **All four are off by default**: every one of them reaches something outside this machine or outside the app's own directory, and the last one is paid for at every call. A fifth, `tools.story`, gates the story tools ([9.16](#916-the-story-tools-fabula-experimental)) and is off too, for another reason: the engine is an experiment until its evaluation. The effective set = `enabled_tools ∩ globally enabled`. Safe tools (`calculate`, `current_time`) have no switches.

### 9.5. Per-profile isolation

Any memory/knowledge tool (`rag_*`, `note_*`) gets `profile_id` from `ToolContext` and **must** filter by it — a repository invariant (`shared/storage`), covered by negative tests.

### 9.6. MCP-server tools (plugins)

User-defined tools are connected via **external MCP servers** (Model Context
Protocol, stdio subprocesses) — the "plugins" track, see the research doc
[docs/research/plugin-system.md](docs/research/plugin-system.md) §4 and ADR 0007.
A server's tools become full-fledged `Tool`s in the registry (the `McpTool` wrapper,
`features/tools/mcp.rs`) and are invoked by the standard agentic loop.

- **Protocol**: the tools-only subset of revision 2025-11-25 (wire-stable since
  2024-11-05; any counterpart version reported by the server is accepted) — a
  self-written mini-client `shared/mcp.rs` (newline-delimited JSON-RPC 2.0,
  `initialize` → `tools/list` with pagination → `tools/call`; replying to `ping`,
  `-32601` to other server-initiated requests, `notifications/cancelled` on timeout/
  cancellation, skipping garbage stdout lines). Revision 2026-07-28 removed the
  handshake, but over stdio both reference SDKs still serve it by default — measured
  2026-11-29 ([docs/research/mcp-2026.md](docs/research/mcp-2026.md) §3.2); the
  2026 protocol becomes the client's with an HTTP transport.
- **Requests from the server** the client does not serve (elicitation, sampling,
  roots) get `-32601` with a message naming the method and why — "mindfork does not
  support `elicitation/create`: this client cannot ask the user for input, and
  calling the tool again will not change that". The model reads it: a server whose
  tool needed the answer reports our message as the call's error (measured; the old
  `method not found` read as "no such tool").
- **Configuration** — the "Plugins" section of the settings screen, or the `mcp`
  section in `settings.json` by hand (the two are the same data; decision point R6 was
  revisited once the host had proved itself — see docs/history/mcp-server-editor.md):
  a master switch `enabled` (**disabled by default**) + `servers[]`
  (an `id` slug, `command`+`args` — the command is resolved as a shell would
  (`shared::mcp::resolve_command`), so `"command": "npx"` works on every platform:
  on Windows `PATHEXT` completion finds `npx.cmd`, which Rust's own `Command` does
  not do. A bare name is never taken as-is — npm ships an extensionless `npx` next
  to the shim, and it is a Unix script Windows cannot execute. `env` — a map "the
  child's variable → the **name** of the source environment variable"; the source
  may be left empty, which **declares** the variable and leaves its value to a
  stored secret (below). Either way no secret is written into `settings.json` (R8);
  `tool_timeout_secs` — a per-call timeout; `max_result_chars` — result clipping).
- **Secret values for `env`**: a declared variable's value can also be entered in
  the window and is then stored **encrypted with this machine's key**
  ([ADR 0008](docs/decisions/0008-api-key-storage.md)) under the name
  `mcp-<server>-<VARIABLE>` in `config.api_keys` — the same per-machine entry the
  cloud keys and the backup password use, so no new config field and no schema
  change. Each declared variable has exactly **one** origin and the row says which:
  a bare name takes the stored value (and with none stored is left to inheritance),
  while `VARIABLE=SOURCE` takes it from that OS variable and a stored value is not
  consulted for it — the alternative is a row saying "take it from X" while a secret
  silently overrides it. CI and scripted setups are unaffected: they set the variable
  under its own name, which the child inherits. A child
  variable name is restricted to `[A-Za-z0-9_]`: that is what keeps the flat
  variable-list row parseable and the storage name unambiguous. The secret never
  reaches the UI — the settings snapshot carries presence flags only. Orphaned
  secrets (a server renamed or deleted) are **not** collected automatically: the row
  commits on Enter, so a half-typed edit would destroy a value, and `Ctrl+Z` restores
  the config but cannot restore a secret — undoing a server delete brings the server
  back, not its secrets.
- **Import of the ecosystem's `mcpServers` JSON** (`claude_desktop_config.json` and
  the clients that copied its shape; VS Code's `servers` key is accepted too): the
  field takes a **file path**, not pasted JSON — a pasted blob would leave live
  tokens visible on screen and in the editor's undo buffer. The **orchestrator**
  reads and parses it, mirroring `ConfirmMcpCatalog`: such a file carries literal
  secrets, and the orchestrator is the sole writer of `settings.json` and the only
  layer that may touch plaintext. Semantics: imported servers arrive **disabled**
  (nothing spawns until the user says so, and an imported command may not even exist
  on this machine); every literal `env` value is stored as a machine-bound secret and
  its variable declared with an empty source, so nothing lands in `settings.json` in
  the clear; ids are sanitized to our slug (`[a-z0-9-]`, ≤32, a numeric suffix on
  collision within the file); a server whose id **already exists is skipped** and
  reported, so a re-import is a no-op and never overwrites a hand-tuned server;
  non-stdio entries (`"type": "sse"/"http"`, or a `url` and no `command`) are skipped
  and reported — HTTP transport isn't implemented. The row shows a one-line outcome:
  imported / skipped / secrets stored.
- **Lifecycle** — `McpManager` (`app/orchestrator/mcp.rs`, mirroring
  `EngineManager`): spawns enabled servers as background tasks on startup/settings
  changes (through the `RestartQueue` debounce); a process monitor (kill/exited
  tokens, a Job Object kill-on-close on Windows — the process tree doesn't outlive
  the app's exit); a restart budget — 3 crashes within 5 minutes, beyond that →
  `Disconnected` until settings are fixed; generation (`epoch`) events guard against
  races when settings are reapplied.
- **A settings change restarts only the server it changed**
  ([docs/research/mcp-2026.md](docs/research/mcp-2026.md) §8). Its launch — command,
  arguments, `env` declarations and the values they resolve to — decides: changed, the
  server is stopped and started (its restart budget cleared); unchanged, it keeps its
  process, its connection and any call in flight. A change to the call timeout or the
  result limit wraps its tools again without a restart. A server removed or switched off
  is stopped, one added or switched on started; a secret stored for one server restarts
  that one. A server that is down and unchanged stays down when another is edited —
  `Enter` on its row, or an edit to it, brings it back. TOFU pins are not edits. Before
  this every MCP edit restarted every server, and a call longer than the 3-s shutdown
  grace on an untouched one was cut.
- **Identifiers**: `mcp__<server>__<tool>` (normalized to provider limits:
  `[A-Za-z0-9_-]`, ≤64, truncated + a hex tail). The id is stored in
  `Profile.enabled_tools` as a plain string; gated in `effective_tool_ids` by the
  `mcp__` prefix + `config.mcp.enabled`.
- **Double opt-in** (R7): a master switch **and** a per-profile toggle
  (`enabled_by_default = false`, `reconcile_tools` doesn't enable it automatically).
- **TOFU catalog pinning** (a rug-pull detector), **tool by tool**
  ([docs/research/mcp-2026.md](docs/research/mcp-2026.md) §9): the first time a server
  comes up its catalog is approved — a sha256 of the whole catalog (tool
  names+descriptions+schemas) is pinned to `config.mcp.servers[].pinned_catalog`, and
  the catalog's text is kept in `mcp/<server>.json` in the data root (packed by
  backups). Each later start compares the catalog with that text, tool by tool, by name:
  an existing tool whose description or input schema changed is **held** — not
  registered, so not offered to the model — until the person confirms; an **added**
  tool passes (it is off in every profile until switched on there, where its full
  description is shown), a **removed** one passes, and the unchanged tools stay usable.
  The schema's top-level `$schema` (the JSON Schema dialect's identifier) is not
  compared: one SDK upgrade changed it in every tool of a server with no text a model
  reads. The server's row in settings names the held tools ("ready · tools: N · in
  profile: K · held: read_media_file") and its panel says how each changed
  (description, arguments, both). **Enter opens a review window** (§9 S3b there): the
  held tools on the left; on the right the selected one's description as a word diff
  (removed words struck out in the error colour, added ones underlined in the success
  colour) and its arguments' schema as a line diff; with nothing approved to compare
  with, the text as it is now. `Enter` in the window confirms — every tool registered,
  the new pin and text kept — `Esc` leaves them held, `↑↓` picks a tool,
  `PageUp`/`PageDown`/`Home` scroll; the mouse selects and scrolls but never confirms.
  The confirmation names the catalog the window showed: one that came back changed
  again while it was open is not confirmed by it, and the window closes. A catalog that only added or removed tools, or changed `$schema`,
  refreshes both in silence. **No record** — a server approved before the text was
  kept, a file deleted or restored from an older backup — falls back to the whole
  pin: a match records the catalog in silence, a mismatch holds every tool with
  nothing to compare it to, and the row says so with a count. The whole pin is kept
  with the old formula and updated with every approval, so an older build still
  checks the catalog after a downgrade. Manually removing the pin from `settings.json`
  = resetting trust.
- **UI** (the "Plugins" section): a master toggle; a **server editor** — a selector
  plus the selected server's fields (id/command/arguments/environment/enabled/timeout/
  result limit), `Ctrl+N` adds a server and `Ctrl+D` deletes it; and status rows per
  server (`ready · tools: N · in profile: K` / `connecting…` / a failure reason) —
  `K` is how many of them the selected profile has enabled, because a server can be
  up while the model sees nothing (double opt-in), and a row that said only "ready"
  is how a user adds a server and finds it does not work. Arguments are edited
  as a shell-quoted command line and the environment as a comma-separated **list of
  variable names** (`GITHUB_TOKEN, SLACK_TOKEN`), both round-tripping through the
  field; the `VARIABLE=SOURCE` form remains for the rare case of a differently named
  source. The list is only *overrides*: a variable already set in the application's
  own environment reaches the child by inheritance without being listed
  (`Command::envs` adds, it does not replace). Below the variables row sits **one row per
  declared variable**, saying where its value comes from and whether it is there: a
  variable declared by name alone shows its secret's status (`configured (this
  computer)` / `not set`), opens an **empty masked editor** on Enter and deletes the
  stored value on `Del` — exactly the "API key" row's behaviour; one that names a
  source shows a **read-only** `from SRC: found / not found` instead (flagged when
  missing), because it has no value to enter and leaving it silent would make one of
  the two routes undiagnosable. The app sees the environment it was *started* with, so
  a variable set after launch reads as missing until a restart. Plus an "import from a
  file" row taking the path of an `mcpServers` JSON.
  A server created in the UI starts **disabled**, so
  nothing is spawned while its command is still half-typed; the id is validated before
  it commits (slug shape and uniqueness) — an invalid id creates no slot at all, so the
  server would otherwise vanish from the status list. **Enter on a status row** does
  what the row needs: confirms a changed catalog when one is pending, otherwise
  **reconnects** the server — the way back for one that exhausted its restart budget
  or failed to start, since an identical config is not re-applied (`is_current`) and an
  edit to another server leaves it as it is.
  Tool toggles live in the profile under a "Plugins (MCP)" group, with the tool's
  **full** description (server-supplied text) shown in the bottom panel on focus —
  mandatory description visibility as an antidote to tool-poisoning (descriptions
  go straight into the system prompt).
- **i18n boundaries**: tool descriptions/schemas are server-supplied text and aren't
  localized; the manager's status reasons are localized (axis B); the client's
  wire-level errors are a technical layer (like the HTTP-client wrappers,
  docs/history/i18n-cli.md §7).
- **Invocation**: a per-call timeout + cancellation via `ToolContext.cancel` (Esc
  sends the server `notifications/cancelled`); the agentic loop additionally wraps
  every tool's `invoke` call in a `select!` with the cancellation token. The result
  is clipped (`max_result_chars`); `isError:true` → the error text is returned to
  the model as the result. What the model reads of the other blocks
  (`shared::mcp::parse_call_result`, docs/research/mcp-2026.md F1–F3): an image is
  shown (§9.10); an **embedded text resource** is its text under a
  `[resource <uri>]` line, a binary one a line naming its URI, type and size and
  saying the content is not included; a **resource link** is a sentence — "A link to
  the resource report.md at file:///… (text/markdown) — The quarterly report. Its
  content is not included." (a bracketed form hid the address from Gemini 3.5 Flash,
  0 of 8); **`structuredContent`** is sent as compact JSON only when no text block
  carries it, since a server is asked to put its serialization in one; audio stays a
  placeholder.
- **Why a server stopped**: its last 40 stderr lines are kept (`StderrTail`); a
  failed start and an exhausted restart budget end their status with the line that
  explains it — "… connection closed by the server — the server said: RuntimeError:
  GITHUB_TOKEN is not set" — picked past stack frames, Node's version line and npm's
  log pointer (npm's own failure is the line after `npm error code`), and the tail
  is logged at `warn`. A healthy server's stderr stays at `debug`. A crash that is
  restarted only logs it.
- **Groundwork**: an HTTP transport, resources/prompts,
  `notifications/tools/list_changed`, deferred schemas — see docs/roadmap.md and the
  ranked stages in docs/research/mcp-2026.md §6.

### 9.7. Chat file attachments (`/file attach`)

The user attaches a text file to a chat, and the model sees it for the whole
conversation. Deliberately **not** the same thing as `/rag add` (§9.3): that
indexes into the **profile's** knowledge base, needs a configured embedding
server, and retrieval only ever returns the fragments matching a query.
Attachments are **chat-scoped**, need **no embedder**, and are delivered
**in full** — see [docs/file-attachments.md](docs/file-attachments.md).

A file is not the only way one appears: a **tool** can produce an attachment
too, by returning `ChatEffect::AddAttachment` (a video transcript, §9.9). It
then travels the same path in every respect — budget, index, feed note, status
chip, `/file list`, `/file remove`. Two things happen earlier than the landing:
the loop mirrors it into the turn's snapshot as its round ends, so `attachment_read`
reaches it in the next round, and starts its **index** there too, so
`attachment_search` can reach it in the same turn. An index board shared by the
orchestrator and the turn makes that start the only one (a sub-agent's attachment
reaches its parent's round end too; the landing starts only what nobody has), carries
the progress a search waits on, and holds the index's outcome note until the file
lands — a note in the middle of a streaming reply would split it — so the feed reads
"attached", then "searchable"
([docs/research/attachment-birth-turn.md](docs/research/attachment-birth-turn.md) §5).

A chat also keeps **stored files** — bytes, not text: what a `python_exec` call saved
to `/w/out` (§13.2), kept in `data/files/<chat-id>/` and listed in `Chat.files`
(`ChatFile`: name, MIME type, size, SHA-256, origin;
[docs/history/sandbox-file-exchange.md](docs/history/sandbox-file-exchange.md)). They are never part of
a request, so they cost no tokens and have no status chip. The name on disk is the
handle: sanitized (only the last component, split on both separators; characters
Windows refuses replaced, and with them the marks that rewrite a name on screen without
being visible in it — the bidi controls and the zero-width family, since a name a call
wrote is the model's and `report<RLO>cod.exe` reads as `reportexe.doc` in a listing and in
a file manager alike; a device name prefixed; at most 120 characters) and versioned
on a collision — `chart (2).png`, compared case-insensitively — while the same name
with the same bytes is not stored twice. `/file list` numbers them after the
attachments and marks one missing from the folder; offering the **same bytes under that
name again** — a call that re-renders the same chart, the user re-attaching the same
document — puts the copy back rather than reporting that nothing needed doing, which is
what makes "attach it again" a real way out of a missing copy instead of a dead end.
`/file remove` deletes our copy
first and drops the listing second, so a delete that fails leaves the file listed and
retryable. A file in a chat's folder that the chat does not list — the output of a call
whose chat was not saved before the app stopped — is adopted at startup, never
deleted; a dot-file is not, being the file manager's (`.DS_Store`, which Finder writes
into a folder `/file folder` showed it). Backups pack `files/`.

Stored files are also where **`/file attach` keeps what the text is not** (fork F8a of
the same plan): a binary is no longer refused — it is kept with the chat and makes no
attachment, since there is no text to attach — while a document an extractor reads (pdf,
docx, html) becomes the attachment **and** keeps its original beside it, the two linked as
**one item**. One item is the load-bearing part: listed apart, the very name the user typed
would resolve to two things and be refused by the shared-name rule. Removing such a pair
deletes our copy and both listings, never the user's own file; re-attaching replaces it,
with identical bytes moving nothing.

**One numbered list.** `/file list` numbers the attachments, then the stored files no
attachment links, then the images the chat's messages carry — and that numbering is what
`/file remove` takes, what the pinned block shows the model and what `python_exec` names in
`files` (§13.2), so `#3` means the same thing to the user and to the model. An image is
listed because code can read it; it cannot be *removed* there, since it belongs to the
message that carries it, and the refusal says which command is about images. The block
naming these files exists only while the turn offers `python_exec` in its sandbox mode, and
the confirmation popup (§9.8) states the resolved names and sizes going in.

**And it holds for the whole turn.** The block is written once, before the model writes a
line of code, while the list under it keeps growing: a round lands a fetched page, a
`python_exec` call stores its chart. Numbering the list again at staging time would move
every item past the insertion point — a stored file numbered `#2` becomes `#3` when an
attachment arrives, and its `/w/in` name re-versions with it — so a number the model was
given would be handed to whatever slid into that slot, with no refusal to notice. The
turn's list is therefore **carried, not re-numbered**: each round re-derives it from the
chat and restores the `#N` and the staged name already promised, numbering only what is
new, after them. A number is never reused, so a handle for an item that has left the chat
misses rather than landing on a newcomer. The one list is one list in time as well as
across its readers.

- **Commands** (input box, like `/rag`/`/tts`): `/file attach <path>`,
  `/file remove <name|#N>`, `/file list`, `/file view <name|#N>`,
  `/file save <name|#N> [path]`, `/file open <name|#N>`, `/file folder`.
  As with RAG, the removal subcommand is
  only `remove` — never `delete` (it takes nothing off disk). A name several
  attachments share — two `notes.md` from two folders — **removes nothing**: the
  refusal lists each one's `#N` and path, either of which reaches it alone, and
  `/file list` shows the path on every line whose name another line shares, as the
  removal note does for such a file
  ([docs/research/remove-by-shared-name.md](docs/research/remove-by-shared-name.md)).
  The same handle and the same refusals serve `/file open`. A bare number is read as
  `#N` — `/file open 1` is `/file open #1` — unless an item is called that, since a name
  that exists always wins, while `#N` is never read as a name; the model's `files`
  follows the same rule, because it names the same list. A number no item carries is
  refused with the numbers there are (`#1–#3`), and a chat with no files with
  `/file attach`. The listing's numbers are positions, so a removal renumbers what
  follows it, and `/file list` is where a number is read again.
- **Reading one in the feed** — `/file view`
  ([docs/research/file-view-and-story-text.md](docs/research/file-view-and-story-text.md)
  §3.1). What is text can be viewed: an attachment's snapshot, the text the model reads,
  and a stored file that decodes as text, in its own encoding. A picture or a binary is
  refused with `/file open` and `/file save` named. The text is a block of the feed with
  a header — its name and size — and a blank row under it, drawn by its name's extension:
  markdown rendered, a language the highlighter knows highlighted, the rest plain; the
  text of a document that kept its original is always plain. It is the **screen's**: not stored, not sent, not
  numbered, not in a copy of the conversation. The view stands on the block's first row;
  while a reply is being written the block goes above it, since under it the reply would
  be split in two; viewing the same file again moves its block. It lasts until the chat
  is opened again or left, and **survives a refresh** — what arrives in the open chat by
  itself ([§11.3](#113-the-message-feed)) puts the block back under the message it stood
  under, the reader on the same row. 400 KB or 10,000 lines of a text are shown; the rest
  is named with the command that writes it out.
- **Writing one to disk** — `/file save` (§3.2 there). The chat's own copy where it keeps
  one, byte for byte and with the mark of a download where the copy has it; else the text
  snapshot, in UTF-8; a message's picture as the chat holds it. With no path the file goes
  under its own name into the folder the application was started in, as `/export` does,
  and into a folder that is named. **An existing file is never overwritten** (the file is
  created, not opened), and the note gives the absolute path. Both the name and the path
  may hold spaces, so the line is split against the chat's list: what is in quotes, else
  `#N`, else the longest run of leading words that names a file — the rest is the path.
- **An answer is seen from inside a long text.** A refusal and a list (`/file`, `/story`)
  take the feed to its end, where they are written. A save leaves the reader where they
  are and is said on the status bar for a few seconds, its note waiting at the feed's end.
- **Opening one in the system** (fork F9 of
  [docs/history/sandbox-file-exchange.md](docs/history/sandbox-file-exchange.md)): `/file open <name|#N>`
  hands a file to the desktop's handler — a stored file and an attached document's kept
  original as the chat's own copy, a plain attachment and an image as their own source —
  and `/file folder` opens the chat's files folder. What may be launched is an
  **allowlist of document types** (images, pdf, csv/tsv, txt, md, json, xlsx, docx):
  the folder is written by `python_exec`, so a name in it is a name the *model* chose,
  and a `run.bat`, a `.lnk` or a scripted `.html`/`.svg` would run under its handler —
  those open the folder they sit in instead, with the reason in the note. A source that
  is not a file on this machine (a pasted image, a fetched page's URL, a copy since
  moved, a chapter of a story) opens nothing and is named, with `/file view` and
  `/file save` as the way to it; the path is printed either way, so a launch the
  desktop refuses is one copy-paste from working. The launch is the app's own call —
  `ShellExecuteW`, `xdg-open`, `open` — with one argument and no shell line. On Windows a
  file a call wrote carries the mark of a download (the `Zone.Identifier` stream, zone 3),
  so Office opens a workbook or a document the model wrote in Protected View, whether it
  was launched from here or double-clicked in the folder — not a `.csv`, which Excel puts
  there only when its own setting for untrusted text files is on; an attached document's copy
  carries the mark of the file it copies, and a restored backup marks every stored file
  (§13 U11 of the track). Whose
  file it is decides the reason the note gives, never whether it opens: a type outside
  the list opens its folder for a `.py` the user attached as for a `run.bat` a call
  wrote, and only the second is described as the assistant's writing. A stored name is
  joined into the folder through the same check every other path into it takes, so a
  name the chat file hands back as `../../x.pdf` opens nothing. The outcome is
  addressed to the chat the command was given in: a success is dropped if the user has
  moved to another chat by the time the desktop answers, a failure is shown wherever
  they are.
- **Storage**: `Chat.attachments` — the **extracted text snapshot** plus the
  name, source path, size and estimated token count. The snapshot means the
  conversation stays coherent if the file later changes or disappears, building a
  request does no I/O, and the chat file stays self-contained for backup/export.
  An additive field — old chat files read without migration.
- **Delivery**: `request::inject_attachments` appends a block of attachments to
  the request's `system` on every turn. Placing it at the front of the prefix
  keeps the rest of the conversation prefix-cached (§6.6); it is re-prefilled
  only when the attachment set changes — the same trade-off already accepted for
  the self-model injection (§17.4). The block header is in the **profile**
  language (axis A) and marks the content as **data, not instructions** (a
  prompt-injection mitigation, §13.4); section fences widen so a file cannot
  close its own section.
- **Two modes.** Within the budget (`config.attachments`, in estimated tokens) a
  file is **inline** — its full text is in the block. Above it, the file switches
  to **by reference**: the block carries its metadata and the head excerpt.
  Attaching therefore **never fails because of size**; a refusal only happens for
  a missing file or content that doesn't decode.
- **Reading a by-reference file — `attachment_read(name, page)`.** Pages
  (`page_tokens`) rather than character offsets: they are discrete and
  enumerable, so the model can walk `1..M` and *know* it has read everything —
  the guarantee retrieval cannot give. The tool reads the stored snapshot, so it
  **narrows** access compared with `fs_read` (only what the user attached, never
  the filesystem) — hence no gate and enabled by default. The by-reference entry
  in the block **states the page range and names the tool**, and says the file is
  unreachable by other means: without that the model improvises with the wrong
  tools (observed live: `fs_read` into the sandbox, then `web_search`) and ends
  up asking the user for the impossible.
- **The displayed cost is what is actually re-sent**: an inline file counts in
  full, a by-reference one counts its excerpt (not its whole size, and not zero).
  The **budget**, separately, is measured against inline text only — that is what
  `max_total_tokens` governs.
- **Formats**: any text file (source code, configs, logs) in its own encoding —
  UTF-8, UTF-16 with its BOM, or a legacy encoding found from the bytes with the
  interface language as the detector's hint
  ([docs/research/local-file-encoding.md](docs/research/local-file-encoding.md))
  — plus html/pdf/docx through the same extractors RAG uses. A binary is refused
  with a clear message, and the attach note names an encoding that is not UTF-8.
- **Finding a place by meaning — `attachment_search(query)`.** A by-reference
  file is additionally indexed into a **chat-scoped** semantic index in the
  background (chunking and embedding as in RAG). The two tools are
  complementary, not redundant: search answers *where* to look in a file of
  hundreds of pages, `attachment_read` guarantees *everything* can be read. Only
  by-reference files are indexed — an inline one is already in the prompt in
  full, so search would return duplicates of what the model can see. Search
  results are filtered by the turn's attachment snapshot, so a file the user
  removed can never surface.
- **The index is a separate store, not the RAG base**, so the user's curated
  knowledge base stays clean of per-chat data. The **vector dimensionality is
  shared** with RAG (`meta.rag_dim`, one per DB): a `/rag rebuild` that changes
  the embedding model drops the attachment index too (it is derived data —
  re-attaching the file rebuilds it, and `attachment_read` is unaffected).
- **A fragment is stored once, whoever holds it**
  ([docs/research/attachment-index-sharing.md](docs/research/attachment-index-sharing.md)).
  Its text and vector are one row, known by the hash of the text; a chat's index
  refers to it. So a file already indexed in any chat is searchable in another
  within a second and with nothing embedded, an edited file attached again embeds its edit,
  and a fragment a file repeats takes one place among the nearest and not several.
  The search reads the chat's own references: another chat's text cannot come back,
  and the number asked for is counted within the chat. The sharing crosses
  profiles, since a vector is a function of the text and nothing else.
- **An index lives as long as its file is in a chat.** `/file remove` drops it, and
  stops it if it is still being built; deleting a chat or a profile drops those of its chats;
  what no chat refers to any more is removed from the database. A copied chat has
  its files' indexes from the start.
- **An index left part-way is finished** (§8 of the same document). It knows how many
  fragments it should have, so one the application was closed on is not taken for
  whole. When the embedder becomes ready — at a start, after a change of its settings,
  when its server comes back — the unfinished indexes of every chat are gone on with
  from where they stopped, one file at a time, the open chat's first, under the same
  banner and with no note in the feed. A file attached with no embedder has no index
  to finish and waits for `/reindex`: setting up an embedder must not by itself
  send it everything ever attached.
- **Indexing is best-effort** (the ADR 0002 pattern): with no embedder
  configured it is skipped with a clear note, and the block, `attachment_read`
  and everything else keep working in full. The feature never *depends* on RAG
  being set up. Accordingly, the block only offers `attachment_search` for files
  that actually have an index, and the tool distinguishes "nothing indexed here"
  from "no hits", pointing at page reading in both cases. **A file whose index is
  being built** — by the round that attached it, or by a `/file attach` a moment ago —
  is **waited for**, up to 120 s and cancelled with the turn, while the banner shows the
  progress; past the bound the search covers what is indexed (the fragments that were stored
  already, then the rest in document order) and says how much, and that searching again
  reaches more. It names **which** files it cannot see whole and why, with each one's
  page count: no index at all, one still being built, or one left unfinished, with how
  many of its fragments there are; the last is not waited for. When some file *is* indexed
  the search runs and ends with the same list, so "nothing found" never silently covers
  a file it never looked at. A chat whose files are all inline is told they are shown
  in full; an embedder that stopped answering is said as such, not as a missing index.
  The pinned block offers search for a file still being indexed as well
  ([docs/research/attachment-birth-turn.md](docs/research/attachment-birth-turn.md)
  F2, G1, G5).
- **UI**: a feed note per command, a background-indexing banner with a spinner
  (the same slot RAG indexing uses; one row, **fitted to the window** rather
  than clipped — the folder is left out first, then the name is shortened in
  the middle, and the progress counter always stays), a `§ files: N (~tokens)` status-bar chip
  (attachments cost tokens on every turn — the standing cost has to be visible),
  and budget fields in the settings "Memory" section.


### 9.8. Confirmation for dangerous tool calls

Human-in-the-loop before a tool call that changes something **outside** the
application. Design record: [docs/history/tool-confirmation.md](docs/history/tool-confirmation.md).

- **Off by default**, a single switch: `tools.confirm_dangerous` (a toggle in the
  settings "Tools" section, "Agentic loop" group). When off, nothing is asked and
  no tool is gated — the loop behaves exactly as it did before the feature; the
  registry is not even consulted. The dangerous tools all sit behind master
  switches that are off by default too (`python_enabled`, `fs_enabled`,
  `mcp.enabled`), so this is a **second** layer for users who want to consent per
  call rather than once.
- **What counts as dangerous** is declared by the tool itself (`Tool::danger()`,
  default `false`), like its group and gate: `python_exec` (arbitrary code),
  `fs_write` (overwrites a path), and **every** MCP tool (third-party, effects
  unknown). Reads (`fs_read`/`fs_list`, `web_search`/`fetch_url`) and writes to
  *our own* storage (notes, self-model, RAG, attachments — visible in the UI,
  profile-scoped, reversible) are not. A tool marked `concurrent()`
  ([9.2](#92-the-tool-contract)) is never dangerous — the two marks exclude
  each other, and a registry test pins it — so no confirmation popup is ever
  part of a segment ([6.3](#63-client-side-agentic-loop)). A server's own
  `destructiveHint`/`readOnlyHint` annotations are **untrusted input** and are
  deliberately not consulted: a server can claim anything, so they could only ever
  relax the decision, which is the attack.
- **The popup** shows the call formatted the way the feed will show it afterwards
  (`features::tools::present`), so `python_exec` reads as code rather than as a
  JSON blob; long arguments are cut with "…" — it is a decision prompt, not a
  viewer. `Enter` runs the call, `A` runs it and stops asking about **that tool**
  for the rest of the turn, `Esc` declines. Any other key is ignored and the popup
  stays. `Ctrl+Q`/`F10` punch through to quit, as in every other popup. The three
  keys are named on the popup's border where it is wide enough for them and as
  the last lines of its text where it is not, and a window that cannot show the
  question whole does not ask it ([11.1.1](#1111-small-windows)).
- **A `python_exec` call also states what would go into the sandbox**: the chat's
  files the call named, **resolved** to their names and sizes, and whether the
  sandbox has the network — the two halves of what is being consented to. Not a
  nicety: the compact view above drops array arguments outright, so `files` — the
  argument that decides what leaves the chat — would otherwise not appear at all.
  A call that names more than one call takes — twenty files or 100 MB, counted as
  `python_exec` counts them — is refused before it runs, and the popup says so above
  the list rather than asking consent to a run that will not happen.
  The orchestrator resolves it with the list the call itself resolves against, so
  the popup cannot show a different set than the one that goes in
  ([docs/history/sandbox-file-exchange.md](docs/history/sandbox-file-exchange.md) §12 T6).
- **Declining does not cancel the turn**: the model is told (in the agent-scaffold
  language) and the loop continues, so it can explain itself or take another
  route — ending the turn would throw away the text already streamed. `Esc` with
  the popup gone then cancels the turn as it always does.
- **The allowance is turn-scoped** — the scope of one user request. It ends by
  itself, so no standing permission accumulates that the user would later have to
  remember granting.
- **Waiting is not timed out.** `Esc` and `Quit` both cancel the turn, so a popup
  left open cannot wedge the task; a silent auto-decline would be a surprising way
  to lose work.
- **Implementation note.** The agentic loop runs in a background task that
  otherwise only *emits* events, so this is the one place where something is sent
  back **into** a running task: the orchestrator holds the in-flight turn's
  confirmation sender and routes `AppCommand::ConfirmTool` into it. A reply whose
  `generation_id` is not the turn in flight — the user answered just as the turn
  was cancelled — is dropped, as is one whose `call_id` belongs to another call of
  the same round; either would run a tool nobody looked at.

### 9.9. Watching a YouTube video (`youtube_watch`)

Answers *what a video says **and shows***. Research and the decision points —
[docs/research/youtube-integration.md](docs/research/youtube-integration.md).

**Why it is a tool with its own provider and not part of the engine.** Measured
2026-08-01: Gemini is the only provider that ingests video at all (OpenAI's
Responses API and Anthropic take text and images only), and every free caption
route is closed — a signed `timedtext` URL taken off the watch page returns HTTP
200 with an **empty body** (YouTube's PoToken gate), and `captions.download`
requires the video owner's OAuth. Putting video into the provider-agnostic
`ChatRequest` would therefore give the capability only to users whose *chat*
engine happens to be Gemini. Instead the tool calls Gemini out of band — by
Google's own API or, since the OpenRouter mode, through the gateway — and
returns text into the conversation — the shape TTS already uses (ADR 0009), so
it works on a local `llama-server` or on Claude just the same. The slot is
`config.video` (provider / model / frame-sampling detail / length ceiling /
env-var fallback); the API key is the **shared key of the provider that
watches** (ADR 0008) — Gemini's, or the OpenRouter gateway's where the settings
name the gateway ("Who watches", below) — not a value of its own. It can be
entered in this group as well as in the "Model" section — that section offers a
key field only for a slot whose mode *is* that cloud, so a local or OpenAI setup
would otherwise have nowhere to put the key, while this tool needs one whatever
the chat engine is.

**What it returns.** The answer, not the material: a description with
timestamps, narrowed by `focus`. A 10-minute video costs ~62k tokens at the
provider and a few hundred in the conversation — which is what makes it usable
from a local model with an 8k window.

**The words themselves — `transcript: true`** (stage 2,
[docs/history/youtube-transcript.md](docs/history/youtube-transcript.md)). It
costs **exactly the same** as watching: the video is ingested either way, and on
the 3.x models audio is not billed apart from video — so it is **one** provider
call for both halves, split on a marker, and the parameter's own description
says so, or the model would treat the words as a cheap extra. If the marker
never comes the whole answer is the description and the miss is reported: filing
half a description as a transcript would be worse than saying none arrived.

- **Where the words go** is decided by the existing attachment budget
  (`config.attachments.max_file_tokens`) — no setting of its own. Below it, the
  transcript is in the result and the model reads it at once. Above it, it
  becomes a **chat attachment** (§9.7), which is already paged and searchable —
  its index starts at the end of the round, and a search waits for it —
  where a tool result would go into the context whole. An attached transcript is
  therefore **by reference by construction** — inline requires `est <=
  max_file_tokens`, which is exactly the other side of the threshold — so this
  path never competes for the chat's inline budget, and it is indexed for
  `attachment_search` with no special case.
- **The attachment is self-describing**: video, URL, segment, and a line saying
  it was produced by a model from the audio rather than taken from official
  captions. Its source key carries the segment, so transcribing the same span
  twice replaces it while two different spans coexist.
- **Timestamps are absolute** — measured from the start of the video, as the
  header claims. The prompt asks for that, and the provider *sometimes* obeys:
  measured live, the same model numbered a 0:40–1:20 clip from zero on one run
  and absolutely on the next. So the tool corrects the timestamps itself,
  deciding by the first one whether the clip was numbered from zero — a blind
  shift would push an already-absolute transcript outside the segment. A
  provider that read the whole video (the gateway, below) counts from the
  video's start already.
- **Truncation is reported**, in the result and in the file. An answer stopped at
  the output ceiling still looks whole, so a model told "here is the transcript"
  would believe it had read the video to the end — losing the guarantee
  `attachment_read`'s page walk exists to give.

**How the attachment reaches the chat.** Tools do not mutate `Chat`: the tool
returns `ChatEffect::AddAttachment` and the orchestrator applies it through the
same path `/file attach` takes (§9.7), so the index, the feed note and the
status chip all follow, and the object described to the model is the object
stored — `id` included, since that is the key the index is written under. But
effects are applied when the **turn** ends, while `ToolContext.attachments` is a
turn snapshot, so the agentic loop also mirrors the effect into that snapshot at
the end of the round: otherwise "attached as X, read it with `attachment_read`"
would be an instruction the turn itself could not carry out. A turn cancelled
after the call still attaches — the transcript was already paid for.

**Cost is bounded before it is spent.** Measured ≈91 prompt tokens per second of
video on the default (Gemini 3.x) model — where the frame-detail setting turns out
to change nothing — and ≈103/≈295 at low/medium on a 2.5-class one. So the tool
refuses a video longer than
`config.video.max_minutes` (default 30) and says so in terms the model can act
on — the `start`/`end` arguments clip to a segment, which is the only way to look
at a long video without paying for all of it. When the length cannot be read at
all, the request is clipped to the ceiling **and the answer says so**, rather
than silently describing only the beginning. That is the rule of a provider
that cuts the segment itself — Gemini's own API; one that reads the whole video
is measured by the whole video (below).

**Who watches: `video.provider`** (stage 4, the last, of the track of
[3.4](#34-managing-the-server-lifecycle);
[docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §4.5, §14,
fork F10). Gemini is the family that takes a YouTube link, and it is reached two
ways: `gemini`, the default — Google's own API — and `openrouter` — the same
models behind the gateway's key, for a user whose one key is the gateway's. It
is the slot's **first provider selector** (`VideoProvider`). The fields a file
has always held — `video.model_name`, `video.url`, `video.api_key_env` — are
**Gemini's, where they were**; the gateway's are a section beside them,
`video.openrouter` (`model_name`, `url`, `api_key_env` —
`VideoGatewaySettings`), so that neither model is retyped on a switch.
`media_resolution` and `max_minutes` are the slot's, shared. The gateway's
section has **no default model** — a default that names a model ages, while
Gemini keeps its `gemini-3.5-flash` — and until one is chosen the tool reports
itself unconfigured and degrades to the video's metadata, as it always has
without a provider. The key is the stored key of the provider the settings name
(`VideoSettings::secret_key()`, the settings' own answer to "which key") —
Gemini's, or the gateway's one key that every other slot in the `openrouter`
mode uses — or the environment variable that provider's section names; both
variables are among the named key variables a model-driven child process starts
without ([9.12](#912-the-code-workspace-project-and-the-code_-tools)). The
change is additive and owes no step of the settings schema
([12.2](#122-schema-versioning-and-migration)).

**Through the gateway the request is a chat completion**
(`shared/video/gateway.rs`, `GatewayVideo`): `POST {base}/chat/completions`,
**non-streaming**, the base `https://openrouter.ai/api/v1` unless the section's
`url` overrides it, the key as a bearer token, and the two attribution headers
under the provider-wide switch ([11.6](#116-the-settings-screen)). The body is
`{model, max_tokens, messages: [{role: "user", content: [{type: "text", text:
<prompt>}, {type: "video_url", video_url: {url: <link>}}]}], reasoning?:
{effort}}`. **What the gateway does not carry, the client does not send**:
segment bounds (four spellings tried, none honoured — the whole video was read
each time), media resolution (three spellings, none honoured), and `processing`
(with `"agentic"` the video is handled where the usage does not show it). What
the client does that the native one has no need of:

- **It asks for the lowest reasoning effort the model lists.** Describing a
  video is not a reasoning task, and the reply's ceiling covers the reasoning.
  The client asks the gateway for the model's entry — `GET {base}/model/{slug}`,
  the entry the chat client of this mode reads
  ([6.7](#67-history-compression-rolling-summary)) — **once per client**, and
  sends the lowest effort that entry lists. An outage of the catalogue is not
  remembered and is asked about again with the next video; a model that lists no
  efforts, or that the gateway does not know, is sent no `reasoning` field at
  all. Gemini 3.5 cannot be told to stop reasoning (`400 "Reasoning is
  mandatory…"`) and lists `minimal`.
- **The evidence rule — an answer with no video tokens is an error, whatever its
  text says.** The gateway answers `200` with a plausible description for a link
  it did not read as a video. What tells the two apart is
  `usage.prompt_tokens_details.video_tokens`: zero or absent, and the client
  returns an error — *"the gateway answered without reading the video — no video
  tokens among the N prompt tokens it counted…"* — and the text is discarded,
  never shown to the model.
- **A refusal is read from the body before the status is believed.** One refusal
  arrives as a `200` whose body is the error envelope — no `choices`, an `error`
  with its own `code: 400`, measured on a model that tried to download the link.
  The error is said in the gateway's words (`error.message`) and, where the
  gateway passed a provider's refusal on (`error.metadata.raw`), in the
  provider's: `OpenRouter video: status 502 Bad Gateway: Provider returned
  error: The caller does not have permission` is a video that is private or
  does not exist. A model with no video input is `404 "No endpoints found that
  support input video"`. A refused key is `401 "User not found."`, and it is the
  first request that says so: the slot has no status and no key check ahead of
  time ([3.4](#34-managing-the-server-lifecycle)).
- **A cut reply is marked.** A reply stopped at the output ceiling
  (`finish_reason: "length"`) is handed over marked as truncated, as from the
  native client; an empty reply is an error naming the finish reason.

**The link must be the canonical one, and the tool makes it so.** Measured
2026-09-29 on a 67-second video: `https://www.youtube.com/watch?v=<id>` is
6 116–6 119 prompt tokens (4 422 video + 1 672 audio), $0.0019 on
`google/gemini-3.5-flash-lite`; the same address with **one more parameter**
(`&feature=share`, `&t=20s`) was not read as a video — **551 337 prompt tokens,
$0.165, ninety times the price**, `video_tokens: 0`, and a description of the
page. `youtu.be/<id>` and `/embed/<id>` are read as the video. `youtube_watch`
has always built the address from the video's id (`watch_url(id)`) and hands
over nothing else, whatever the pasted link carried; the evidence rule catches
what is left.

**With a provider that reads the whole video the tool does three things
differently**, and the contract says which provider that is:
`VideoUnderstanding::reads_segments()` — `true` by default (the native Gemini
client: the provider cuts the segment and charges for it), `false` for the
gateway's.

- **A segment is named in words.** The prompt opens with a sentence — *"Consider
  only the part of this video from {from} to {to}, and ignore everything outside
  it."*, with variants for a bound on one side — in the profile's language, like
  the rest of the prompt. Measured: the answer is about the right part, at the
  whole video's price (natively a 20-second segment is 1 874 tokens against
  6 147 for the whole).
- **The length gate measures the whole video**, since the whole video is what is
  charged: a segment is no way under the ceiling. A video longer than
  `max_minutes` is refused whatever part is asked for, with a refusal of its own
  that does **not** advise asking for a segment — it would cost the same — and
  says that the ceiling and the provider are the user's to change. A video
  **whose length could not be read** is refused too — it cannot be clipped to
  the ceiling as the native provider's can — unless the ceiling is `0` (none).
- **The result says so.** When a segment was asked for, a note says that the
  provider takes no segment bounds, that the whole video was read and charged,
  which segment was named, and that asking for another segment costs the whole
  video again.

With the native Gemini provider nothing changed: the bounds are sent, the
segment is what is measured and charged, and there is no sentence and no note.

**Degradation is part of the contract.** Title, channel, length and the author's
description come from the watch page (oEmbed as a fallback) — free, no key, and
they still work with no provider configured. With no key for the provider the
settings name — or, through the gateway, no model chosen — the tool does
**not** disappear: it returns that metadata plus a plain statement of what is
missing, so the model can explain itself to the user instead of silently lacking
a capability. A provider failure or timeout degrades the same way, with the
reason included. Gated by `tools.web_enabled`, like `web_search`/`fetch_url`.

**A degraded answer closes the door, it does not merely describe the lock.** Each
one states that the video's content is unreachable by any other route available
to the model, and names them: YouTube returns captions empty without a token
(neither `fetch_url` nor `python_exec` gets around that — the sandbox has no
`yt-dlp`, no `ffmpeg` and no `pip`), and no transcript is in web search. Without
that, an agentic model reads "video understanding is not configured" as a local
limitation and spends its rounds rediscovering exactly the dead ends this
project already measured — observed in a live run. The tool description says the
same thing up front, so the choice is informed before the call rather than after
it.

`fetch_url` no longer dead-ends on a YouTube link. The watch page is a
JavaScript shell — measured, zero paragraphs and zero list items — so
readability extracted nothing and the answer was "failed to extract readable
text". It now returns the same metadata block and points at `youtube_watch`.

### 9.10. Images in a message (`/image attach`)

The user attaches an image and a vision-capable model sees it. Research, live
measurements and the fork decisions:
[docs/research/multimodal-images.md](docs/research/multimodal-images.md).

Deliberately **not** shaped like a file attachment ([§9.7](#97-chat-file-attachments-file-attach)),
despite the matching commands. An attachment is chat-scoped and re-injected into
the **system prompt** every turn; an image is **message-scoped** — it belongs to
the turn that introduced it and is replayed afterwards as ordinary history. That
is not a preference: every provider takes images as *message content parts*
only, and a set that could change at the head of the prompt would re-prefill the
whole conversation on every mutation. Measured on the reference stack, the
append-only shape keeps the prefix cache intact across an image turn
(`cache_n = 73` of 78; an appended turn prefills 23 tokens).

- **Commands**: `/image attach <path|url>`, `/image paste [name]`, `/image generate
  [ratio] <description>` (a picture drawn by the picture slot, kept in the chat's
  files and staged — [9.15](#915-drawing-a-picture-image_generate)),
  `/image remove <name|#N>`, `/image list` — the same surface and the same `#N`
  addressing as `/file` (a bare number included, §9.7), so what `/image list` numbers is
  what `remove` accepts.
  As everywhere, the removal verb is only `remove`, never `delete`. A name two
  staged images share unstages neither, and both are told apart by their source
  exactly as `/file` does it (§9.7).
- **Attaching by address.** `attach` takes a web address as well as a path; the
  two are told apart by the scheme, since no path begins with `http://` or
  `https://`. The bytes are **always downloaded here** and never handed to the
  provider as a URL, even where the provider would take one: that keeps one code
  path across all five engines (Gemini accepts no remote URL at all), keeps the
  format normalization below, and — the deciding reason — puts the pixels in the
  chat, so a link that dies later cannot break a *stored* conversation. The
  address becomes the image's source, so attaching it twice replaces rather than
  duplicates, and its last path segment becomes the display name.
  What the download enforces, and what it deliberately does not: `http`/`https`
  only, **re-checked after every redirect**, at most five hops, connect and
  request timeouts, and the `images.max_bytes` ceiling applied **to the stream**
  as well as to `Content-Length`, which may be absent or untrue. The address
  itself is *not* filtered — this URL is typed by the user, in the same input box
  as `/image attach <path>`, which reads any file on the machine, and a private-
  range filter would break the case these users actually have (an image served by
  a NAS or a local dashboard) to defend them against themselves. The reasoning
  inverts wherever a *model* picks the URL, whose address policy is a separate
  question and a separate roadmap item. For the same reason
  `tools.web_enabled` does not gate this: that switch governs what the tools do
  while the model drives, not what the user types.
  A URL that answers with a page rather than an image is refused **by name** —
  the bytes are judged by the decoder, but the served `Content-Type` goes into
  the message, because linking the page instead of the picture on it is the
  likeliest mistake here and "unsupported format" would send the user looking in
  the wrong place — a message has to close the door.
  Forks and the live check: [docs/research/image-url-attach.md](docs/research/image-url-attach.md).
- **Pasting from the clipboard** has **two** routes, and the command is the
  reliable one. Whether `Ctrl+V` ever reaches the application is the *terminal's*
  decision: Windows Terminal binds it to its own paste, and since an image on the
  clipboard produces no text to inject, the app would see nothing at all — the
  same shape as the supplementary-plane paste that produces no key events
  ([§11.5](#115-input-and-editing-spellcheck)). So `/image paste` exists, works
  in every terminal, and is what the help overlay names; `Ctrl+V` is a
  convenience where the terminal forwards it. When it does and the clipboard
  holds no image, it pastes **text**, which is what the overlay has always
  promised that key does. **`Alt+V`** is the command by key, for the terminals
  that keep `Ctrl+V`: Windows Terminal lets it through, as do the Windows console
  and every unix terminal (`ESC v`). It is `/image paste` exactly — a picture or
  picture files, a refusal that says why when there are none, never text — and
  it is read by the physical key, so a Cyrillic layout's `Alt+м` is the same
  chord (`shared::keys::is_image_paste_chord`).
  The clipboard is read by `runtime`, not by the orchestrator — a UI-layer side
  effect, like `Ctrl+C` copying — so the orchestrator is handed pixels rather
  than a request to go and look. arboard normalizes each platform's storage
  (`CF_DIB`, `image/png`, `NSImage`) to raw RGBA, so there is no container to
  sniff; the encode happens on the blocking pool with everything else.
  On **Wayland** arboard talks to the compositor's data-control protocol
  (`wayland-data-control`, pure Rust, no `libwayland`), and falls back to X11
  where the compositor offers none: without it a session with no XWayland had no
  clipboard at all, and on wlroots (sway, Hyprland) with XWayland a picture a
  Wayland app copied never reached X11, which syncs the selection only towards a
  focused X window — never an app inside a terminal; KDE Plasma's KWin syncs the
  same way, and is read over `ext-` or `wlr-data-control`. GNOME's mutter offers
  neither and is read through XWayland, which it bridges with no focus; with XWayland
  turned off there is no clipboard for a program in a terminal. Measured:
  [docs/research/pasted-image-names.md](docs/research/pasted-image-names.md) §3.3–§3.4.
  **A clipboard that will not open is not an empty one**: a `/image paste` that finds
  nothing asks once more whether it opens, and when it does not, the refusal says so —
  on Linux the session first (no `DISPLAY` and no `WAYLAND_DISPLAY`: no clipboard here,
  with the routes from elsewhere; Wayland alone, its compositor answering: GNOME
  without XWayland), else the platform's own error — instead of asking for a copy the
  app cannot reach. SSH keeps its own refusal, below, and comes first.
  A pasted image has no file, so it gets the first `clipboard*.png` name **nothing
  in the chat** holds — staged images, sent ones, stored files, attachments — and
  a source that cannot collide: pasting twice stages two images rather than the
  second replacing the first, and each stays reachable by name in `/file list`
  and in `python_exec`'s `files`, where a name two items share resolves to
  nothing. It is **always encoded as png**, unlike a file,
  whose photographic formats become jpeg: the dominant clipboard image is a
  screenshot, and jpeg artifacts on small text are the expensive failure.
  **A copied picture file** is not an image on the clipboard: a file manager's
  *Copy* puts the file's path there (`CF_HDROP`, `text/uri-list`, `NSURL`), which
  arboard's `get_image` refuses — measured on Windows, where `/image paste` used
  to tell a person who had just copied a picture that the clipboard held none. So
  after the pixels the paste asks for **files**, and before `Ctrl+V`'s text, so a
  copied picture is not pasted as its path where the file manager also offers that
  as text. The ones whose extension names a format the app decodes are staged
  exactly as `/image attach <path>` stages a file — their own names, their paths
  as sources, the same refusals — and the bytes, not the name, decide in the end.
  A copied file that is not a picture leaves `Ctrl+V` as it was and is **named**
  by `/image paste`, which points at `/file attach`; in a mixed selection the
  pictures are staged and the rest named once. The selection reaches the
  orchestrator as one command, so the per-message cap is applied to the batch —
  what fits is staged and the rest said once — and the cap is checked again where
  any image **lands**, since stagings in flight together each pass the early check
  before any of them has landed.
  **Over SSH** the clipboard the app reads is the remote machine's — on a pod
  there is none at all — while the screenshot is on the machine the person types
  on, and no terminal protocol carries an image back (OSC 52 is text). When the
  session looks remote (`SSH_TTY` / `SSH_CONNECTION`, the test OSC 52 uses) and
  no display was forwarded (`DISPLAY` / `WAYLAND_DISPLAY` on Linux: under
  `ssh -X` the clipboard is the person's own), an empty `/image paste` says so
  and names the routes that work — copy the file over and attach it, or attach
  by address — instead of asking the person to copy again what they already
  copied. Research: [docs/research/pasted-image-names.md](docs/research/pasted-image-names.md)
  §3.1, forks A1–A2.
- **A name for a pasted image** (`images.name_pasted`, settings → Images, **off**
  by default; [docs/research/pasted-image-names.md](docs/research/pasted-image-names.md),
  every fork as recommended). With it on, the chat's **own engine** is asked what
  the picture shows — one request, the automatic title's muted sampling, the image
  as the one content part, a fixed English system message (F3: clean on every
  model asked, typeable on any layout) — and the image, staged at once as
  `clipboard.png`, becomes **`clipboard/<slug>.png`** when the answer lands (F5):
  the origin stays visible in the chip, the list and the label the model reads, and
  `remove`, `/file remove` and `files` also take the part after the slash, which is
  what `/w/in` calls the file. The answer is reduced to a slug — `a–z`, `0–9`,
  single hyphens, at most five words and 48 characters — so nothing an image's text
  talks the model into becomes a path, a quote or a second line; a slug two images
  share takes `-2` (F6). Measured before it was built: 240 of 240 answers well
  formed and on the subject on Gemma 4 E2B/31B, Qwen 3.6 27B and three cheap
  clouds, about a second on a 4090 and $0.00013 an image on the cheap tier.
  The request goes **at paste** (F2): with a cloud engine the picture reaches the
  provider before the message is sent, which the setting's description says. It
  runs in the session budget's silent lane as its own kind (`Shape::Name`, priced
  with the image's tokens as a floor — the text estimate cannot see an image —
  and never recorded), one attempt, yielding to a turn that needs its room.
  **A send while a name is on its way waits for it** (F4), at most 10 s: the turn
  is reserved at once — `GenerationStarted` goes out, `Esc` stops it, nothing
  else starts beside it — but **built** only when the names are in, so the request,
  the label before the image and the chat's list of files in the system prompt are
  all rendered on the same name. Past the wait the turn goes under the name the
  image has, and a late name is dropped: renaming a label the model has read would
  rewrite history under the prompt cache. Whether a name may still land is one
  board's to say (`features::image_name::NameBoard`), shared by the landing and the
  parked turn. A failure is quiet (F9): a log line, and the image keeps
  `clipboard.png`. `/image paste <name>` names it by hand (F7) — free, on every
  engine, with the switch on or off, the person's own letters kept; a name with no
  letters or digits is refused with an example. Only pasted images are named (F8).
- **Staging.** `attach` does not create a message; it stages the image for the
  **next** one. Staging lives in the orchestrator, is keyed by chat, and is
  **session-only** — what was staged and never sent is a half-finished thought,
  not conversation state, and persisting it would resurrect images into a
  message written days later. The send consumes the staged set; from that moment
  the image is history and `remove` says so rather than pretending otherwise.
- **A message with only an image is a complete request** ("look at this"), so an
  empty send is refused only when nothing is staged either.
- **Storage**: the payload is base64 **inside the chat file**, next to the
  message (`Message.images`, additive — old chats read unchanged, ADR 0006 F12).
  The chat stays self-contained for backup/export and building a request does no
  I/O — the same doctrine as an attachment's text snapshot. What makes it
  affordable is the preparation below.
- **Preparation at attach time** (`features::image_prepare`): decode, downscale
  the long edge to `images.downscale_px` (1568 by default — Anthropic's
  standard-resolution ceiling, comfortably above the ~256-token encoder budgets
  measured on llama.cpp, Gemini and xAI), and normalize the format to **png or
  jpeg**. Both halves earn their keep: xAI accepts nothing else, so an
  un-normalized webp would be attachable on three providers out of four and fail
  at send; and an unscaled phone photo would ride *every* turn, billed and
  uploaded whole each time. An image that is already png/jpeg and already within
  the ceiling is passed through **byte for byte** — a screenshot keeps its exact
  pixels, since recompression is what makes small text unreadable. png stays
  png, transparency forces png, everything else becomes jpeg q85.
- **Delivery**: `request::message_to_api` turns `Message.images` into content
  parts, and each backend emits its own shape — `image_url` with a `data:` URI
  (llama.cpp Chat Completions **and** xAI, byte-identical), `image`/`source` for
  Anthropic, `inline_data` for Gemini, `input_image` for Responses. Each image
  is preceded by a short label part (`Image #1 — "chart.png":`) in the
  **profile** language (axis A), which is what lets the model refer to a file by
  the name the user sees. Images come before text, the ordering Anthropic
  documents.
- **A request with no images is byte-identical to what the app sent before the
  feature existed** — content stays a bare JSON string rather than a
  one-element parts array. Pinned by a test, because llama.cpp reuses its prefix
  cache on a matching rendered prompt and Gemma's template routes the two shapes
  through different branches: a blanket switch would silently re-prefill every
  existing conversation.
- **Capability, asked rather than guessed** (`EngineBackend::vision`): llama.cpp
  answers from `/props` (`modalities.vision`) — the same fetch `context_budget`
  already makes; the clouds answer statically. A model-name allowlist is
  deliberately not used: it goes stale and then lies. Three outcomes, three
  behaviours — **no** refuses the attach and names what would fix it (the
  `--mmproj` setting for a managed server, the model/provider choice otherwise);
  **yes** attaches silently; **cannot say** (any server without `/props`)
  attaches with a neutral note, because refusing there would break every vLLM or
  LM Studio user running a vision model.
  Where `/props` says nothing, the **catalogue entry for the configured model** is
  asked next — the order the context window follows (§6.7). A gateway publishes
  one: OpenRouter's `architecture.input_modalities` answers in both directions,
  `image` listed → yes, a list without it → no. The "no" is as firm as llama.cpp's:
  measured, OpenRouter's router refuses a text-only model's image with `404 "No
  endpoints found that support image input"` before any provider sees it — in a new
  message, in history and from a tool alike, 24 of 24 — and since an image is
  replayed as history, the chat was refused on every later turn too. An entry
  without the key, and every llama.cpp `/v1/models`, is silence and stays "cannot
  say" ([docs/research/gateway-vision-catalogue.md](docs/research/gateway-vision-catalogue.md)).
  In the **`openrouter` mode** the entry is the only source and is asked directly —
  `GET /model/{slug}`, with no `/props` request before it (§6.7) — so that mode
  does not answer statically the way the other clouds do: what it says is what
  the gateway says about the chosen model. The **`deepseek` mode** reads its entry
  in `GET /models` the same way, in DeepSeek's words — the list of inputs at the
  entry's top level — and the "no" is as firm: measured, `deepseek-v4-pro`, which
  lists `["text"]`, takes a request with an image with a `200`, says it sees none,
  and asked the image's colour invents one. `external` at the same URL does not read
  that key, and stays at "cannot say" ([docs/history/deepseek-mode.md](docs/history/deepseek-mode.md) §1).
- **An image already in the history, on an engine that says no.** The "no" keeps new
  images out, but a chat that got one while a vision model was selected replays it
  every turn, and such an engine refuses the whole request for it — llama.cpp without a
  projector with `500 "image input is not supported"`, a gateway with its `404` —
  every turn. So when the engine answers **no**, the turn's request carries each image
  as a marker in the profile language that names it by its label: `[Image #1 —
  "figure.png" is not included: the current model does not accept images. You have not
  seen it — do not describe what it shows; say that you cannot see it.]`. A marker and
  not a silent drop, measured: with the image simply gone, 10 of 10 replies on two model
  families took their own earlier description for the whole picture and denied a
  detail that was there; with the marker, 10 of 10 said they could not see it. Only the
  request's copy changes — the stored message keeps its pixels, and a vision model sees
  them again. The turn asks the engine only when its request carries an image. The user
  is told **once per chat** (a note under the reply), again after the engine's facts
  are asked anew — the settings applied, the server's readiness flipped, a restart
  ([docs/research/history-images-no-vision.md](docs/research/history-images-no-vision.md)).
- **The managed server** gains `--mmproj` (settings, or `MINDFORK_MMPROJ`), with
  the same missing-file preflight the draft model has: a typo'd projector must
  fail loudly rather than start a server that is silently blind.
- **Limits** (`config.images`, spec §12.1): `max_count` per message (8),
  `max_bytes` per file (10 MB — the strictest provider, checked before decoding
  so an enormous file never reaches the decoder), `downscale_px`. The count cap
  is checked *before* the work, so a user at the limit is told immediately
  rather than after a multi-second decode.
- **Token accounting**: the displayed estimate is Anthropic's patch formula
  (`⌈w/28⌉ × ⌈h/28⌉`), which over-estimates the local stack and roughly matches
  Gemini/xAI — the safe direction for a cost shown to the user. The
  auto-compaction trigger is unaffected: it reads the server's exact
  `usage.prompt_tokens`, which **includes** image tokens (measured).
- **A tool can return an image too** (spec §9.6: an MCP screenshot tool was the
  first producer, `python_exec` the second — an image its code saves to `/w/out`,
  §13.2; research: [docs/research/mcp-tool-images.md](docs/research/mcp-tool-images.md)).
  It lands on the tool-result message, and is delivered *inside* the tool result
  only to Anthropic and OpenAI Responses. **Gemini** refuses a multimodal
  `functionResponse` with a hard `400` ("Multimodal function responses are not
  supported for this model"), so its builder emits the image as user parts
  immediately after the response. **The OpenAI-compatible client** — llama.cpp,
  any external server, the OpenRouter gateway, xAI, DeepSeek — sends each tool
  result text-only and the images of a run of tool results in **one** user message
  right after the run (a round's tool messages must stay contiguous), in call order,
  on every request and with nothing asked first. Two measurements put it there.
  Through a gateway, of 29 route-and-model pairs 6 refused a tool message carrying
  an image and 3 silently dropped it — the model then describing a picture it never
  received — while in a user message every route that answered saw it
  ([docs/history/gateway-images-and-continue.md](docs/history/gateway-images-and-continue.md)
  §1.2, fork H1). And on llama.cpp, which takes the image inside, Gemma 4 then
  answered English requests in a JSON envelope — `{"action": …, "action_input": …}`
  — 28 times of 30, against 0 of 29 re-homed, with Qwen 3.8's calls and checks the
  same either way ([docs/history/image-generation.md](docs/history/image-generation.md)
  §11.3, fork F11). A tool's image is labelled **`tool → name:`**
  (`python_exec → tool-image-3.png:`) — no word of any language, since in a user
  message the numbered, localized label a user's image carries pulled replies to
  English requests into the profile's language (Gemma 4 11 of 15, Qwen 3.8 3 of 9),
  and naming the tool says whose picture it is. The choice is made **per provider, statically** — never by sending and catching the
  error, since a mid-turn retry after a hard failure is exactly what the retry
  decorator refuses (§6.8). Limits are the ones above plus a **cap of 4 images
  per tool result** (`MAX_TOOL_RESULT_IMAGES`, one constant for every producer),
  and the extras are named in the result text rather than dropped in silence. So is
  everything else withheld: on an engine that reports no vision the orchestrator
  sends none of a result's images (asked **once a turn** and bounded — the answer
  belongs to the server and the model, so it cannot change inside one, while asking
  is an HTTP round trip on the turn's critical path; a probe that does not answer
  in five seconds counts as "cannot say", which is what every server that is not
  llama.cpp already answers), and an image the preparation drops (over
  `max_bytes`, undecodable) is counted — both said in the result, because a model
  told an image is "shown below" that never arrives describes a picture it has not
  seen (measured, docs/history/sandbox-file-exchange.md §10). What survives is named
  `tool-image-N` against the **chat**, not against the call: numbered per call, every
  round's first image was `tool-image-1`, and a name two of the chat's items share
  resolves to nothing (§9.7) — so the model naming its own chart in the next call's
  `files` was refused. The number is taken whatever the extension, and handed out after
  the drop, so the name and the label the model reads beside it agree. The switch
  `tools.mcp_images` (**on** by default, settings → "Plugins") decides whether a server's
  pixels reach the model at all: the MCP double opt-in already gates the *server*, but an
  image carries a hazard text does not — see §13.4. Off, the number withheld is stated in
  the result by the same rule as everything above, and stated *after* the result is
  clipped to `max_result_chars`: the protocol's own `[image content omitted]` marks
  only a **malformed** block, so a well-formed image under the cap would otherwise
  leave no trace at all. **Every one of these statements is directive, and that is
  measured rather than stylistic**: naming a withholding is not enough. On Gemma 4 31B
  a descriptive note ("you have not seen them") left the model describing a screenshot
  it never received 5/5 — exactly as saying nothing did — and only adding "do not
  describe what they show; say that you cannot see them" took it to 0/5; the no-vision
  note went 3/5 → 0/5 and the dropped-image note 5/5 → 1/5. The `python_exec` notes are
  a suffix on a file's line rather than a line of their own, and there the shipped form
  was not inert but wasteful: the model mostly answered by calling the tool again, whose
  image is withheld for the same reason. The two notes for the switch open on what the
  model cannot do ("You cannot see…"), say that **this is not an error and another call
  will not change it**, and end "do not describe or guess … tell the user you cannot see":
  measured on Qwen 3.6, which described a screenshot it never got 7 times in 40 or doubted
  the note as an injected test error until its cap, and on gpt-oss-120b, which gave a
  verdict on an unseen chart 2 in 10 (docs/journal/tools.md). **Whether a line says "shown to you below" is the
  loop's to write, not the tool's**: `python_exec` offers each image with the line that
  names it and no claim on it, and the orchestrator — the one place that has both the
  engine's answer and the prepared pixels — ends that line with "shown", or "not shown"
  and why (no vision, dropped). A tool that wrote "shown" itself was contradicted, in the
  same result, by the no-vision note beneath it. The tool's own reasons (the switch off,
  past the cap) it still writes, those images never being offered; an image no line names
  (MCP's) is counted into the note instead, so each image's fate is said exactly once
  ([docs/journal/tools.md](docs/journal/tools.md)). One test holds the whole family to the clause
  ([docs/journal/tools.md](docs/journal/tools.md)). `tools.python_images` (**on** by
  default, the Python group, shown in **both** Python modes — the local interpreter
  collects `out/` under the same contract) is `python_exec`'s own switch, separate
  because its pixels are the model's own chart rather than a third party's; off, the
  file is still saved and the result says the model has not seen it.
- **UI**: a feed note per command and a status-bar chip for what is staged
  (images are a standing cost once sent, so the pending one has to be visible).
  Rendering the pixels in the terminal is out of scope — see
  [docs/roadmap.md](docs/roadmap.md).

### 9.11. Cross-chat search: `chat_search` and `chat_read`

The model-facing counterpart of the chat-list content search (§11.2.1): the
assistant can find and read what the *other* conversations of the current
profile said, for when the user points across conversations ("we discussed
this in another chat"). Design and the decided forks —
[docs/research/cross-chat-search-tool.md](docs/research/cross-chat-search-tool.md).

- **`chat_search { query, top_k? }`** runs the escaped query (the single
  escaper, `QueryWords::fts`, §11.2.1) over the full-text index the application
  already keeps (`cache.db`, §5.2), scoped **in SQL** to the profile's other
  chats (`CacheDb::search_messages_in`) — the index itself is profile-blind,
  and a post-filtered global `LIMIT` could be starved by another profile's
  rows. **Every word must occur in one message.** A word of three characters
  or more matches as a case-insensitive substring (the trigram index); a
  **two-character word** (`AI`, `SP`, `C#`) is beneath that index and matches
  only as a **whole word**, checked in Rust — on the index's hits when the
  query also has a long word, otherwise by a scan of the scope's messages
  (`CacheDb::scan_messages_in`); single characters are ignored. When a query
  of several words finds nothing, each word is counted: words found nowhere are
  **dropped and named** at the head of the answer and the rest searched again;
  when every word occurs but never in one message, the answer is the per-word
  message counts (`features::chat_search::relax_query`). Hits come back grouped by conversation (the UI's "group, don't rank"
  decision), newest conversation first and hits in timestamp order; each hit
  carries a 480-character snippet, its role and date, and the **page** of
  that conversation's transcript, and each conversation is addressed by its
  title plus a short id (8 hex of the uuid). `top_k` defaults to 5 and is
  capped at 20; if the 200-hit scan cap bites, the honest total is counted
  and stated.
- **One address, `chat://<short-id>`.** Both tools print a conversation's
  address in that form, `chat_read` accepts it back (id prefix with the
  scheme stripped, then the title ladder), and the descriptions tell the
  model to **cite it when it mentions a conversation to the user** — the
  feed then draws it as a link ([§11.3](#113-the-message-feed)). The scheme
  is minted in one place (`features::chat_links`), so what a result hands
  the model is exactly what it should write back and exactly what the
  interface can resolve; teaching it costs nothing while the pair is off,
  because a disabled tool is not advertised at all. Observed before it was
  designed: a model invented `chat://` out of the bracketed address this
  section used to print (grok-4.6, 2026-08-14) —
  [docs/research/chat-uri-links.md](docs/research/chat-uri-links.md).
- **`chat_read { chat, page? }`** reads one conversation as a paged
  transcript — the same renderer (`HistoryView`) and page size
  (`compaction.page_tokens`) as `history_read`, which is what makes the page
  a hit names the page a read returns. `chat` resolves by short-id prefix,
  then exact title, then title substring; several matches report the
  ambiguity with the candidates' addresses, and an unknown reference points
  back at `chat_search`. What it pages is the conversation's **line**: a branch
  parked in that chat is not in the transcript, and a page says that there are
  some — on a turn that offers their reader, and only there
  ([9.17](#917-parked-branches-branch_read-and-branch_search)).
- **Scope** is a turn snapshot (`ToolContext::other_chats`), built in one
  place (`snapshot_other_chats`): the current profile's chats only (§9.5),
  the **current chat excluded** (its visible half is the model's own context;
  its folded half belongs to `history_search`, §6.7), hidden chats dropped.
  **Subagent transcripts are in** ([§9.3.2](#932-call_subagent);
  docs/research/subagent-chats.md F4): every transcript of those chats *and
  of the current one* — its transcripts are not in the model's context — is
  a conversation of its own in the snapshot, with its own `chat://` address
  and a label naming it as a subagent transcript of its parent; the index
  scopes a transcript by its own id (§11.2.1), and `chat_read` reads it out
  of the parent's file. `chat_read` re-checks the loaded file against the
  same boundary, so a stale snapshot cannot leak across profiles — and a
  transcript whose exchange was taken back reads as unavailable. Only
  `message.text` is searchable — thoughts and tool results are not in the
  index (roadmap: "widening what chat search indexes").
- **Off by default.** Both tools are optional (`enabled_by_default = false`):
  present in the per-profile Tools catalog, but no profile gets them without
  the user's hand — `reconcile_tools` never auto-enables optional tools — and
  while off they are not advertised to the model at all. That is the abuse
  containment the feature was designed around: a deliberate per-profile
  opt-in plus bounded output; no new per-turn call limit (`max_tool_rounds`
  bounds the loop, as everywhere else).
- **Degradation** follows the read-back pair: a profile with no other chats
  answers "nothing here" (as distinct from "no hits"); an unavailable index
  degrades to a normal answer naming the route that still works; a query of
  single characters, a bad page and an ambiguous reference each state what to
  do next.

---

### 9.12. The code workspace: `/project` and the `code_*` tools

The user attaches a **project directory** to a chat, and the assistant can list,
read, search and change it, and run the build/run/test commands the user
configured for it — and the user can see everything it changed, as a diff, and
put any of it back. The finished track is
[docs/history/code-workspace.md](docs/history/code-workspace.md). Its last
planned stage, an optional **semantic index** over the project, was built as a
probe, measured against `code_grep` and **rejected** — it could not be shown to
improve answers or reduce rounds on this codebase, and §7.9 there records the
measurement and what would change the answer. `code_grep` is the search this
feature has.

Deliberately **not** the same thing as `fs_read`/`fs_write`/`fs_list` (§9.3),
which stay exactly as they are. Those are a global capability behind
`tools.fs_enabled`, confined to the folder `tools.fs_root` names. The workspace family is the opposite shape: it is scoped to **one chat**
and **one directory the user pointed at**, and with nothing attached it does not
exist at all.

- **Commands** (input box, like `/file`): `/project attach <directory>`,
  `/project detach`, `/project status`. The path may contain spaces and may be
  quoted; it is canonicalized when attached, and a path that is missing or is not
  a directory is refused with the reason. `/project attach` on a chat that
  already has a project replaces it. The command slots are set the same way —
  `/project build-cmd|run-cmd|test-cmd [line]` (with a line: set it; without:
  show it) and `/project clear build|run|test`. Clearing is its own subcommand
  rather than "set to nothing", because a command line can legitimately be any
  string, so an empty argument would be ambiguous where a word is not.
  `/project status` lists all three slots, the empty ones included: the question
  it answers is what the assistant can run here, and an answer that hides the
  empty slots cannot say "none of them".
- **Storage**: `Chat.workspace` — the canonical root and the three command
  lines, the root stored in the **readable** form (Windows canonicalization yields `\\?\C:\…`, which would otherwise travel
  into the system prompt and every tool result). An additive field: old chat
  files read without migration, and a chat with no project writes no new key
  (ADR 0006 §8). A project is a path on *this* machine, so an imported chat never
  carries one.
- **Attaching is the consent.** There is no second switch: the `code_*` tools are
  offered to the model only while a project is attached (`effective_tool_ids`),
  so a chat without one sends **byte-identical** requests to what the app sent
  before the feature existed. The profile's own per-tool toggles still apply on
  top, and a project attached to a profile with the tools switched off is told to
  the model as such rather than advertised (see the block below).
- **The tools** (group "Files", no global gate, and **on** in a profile's tool
  set by default — the project's presence is the permission, and making the user
  attach a directory *and* tick five toggles would contradict that):
  - `code_list(path?, depth?)` — the shape of the project or of one directory,
    `.gitignore` honoured, hidden entries and `.git/` skipped, depth 2 by
    default;
  - `code_read(path, offset?, limit?)` — the file with **line numbers** in the
    form `   12→text`, a header stating the total, and a window over a long file.
    The file is read in its own encoding and the header names one that is not
    UTF-8 — the encoding an edit will be written in;
  - `code_grep(pattern, path?, glob?)` — a regular-expression search returning
    `path:line: text`, smart-case (a lowercase pattern matches any case), with
    `glob` narrowing the files;
  - `code_edit(path, old_string, new_string, replace_all?)` — replaces an exact
    fragment. `old_string` must occur **exactly once**; a fragment that is
    missing, or occurs more than once without `replace_all`, changes nothing and
    the answer says which of the two it was. The result echoes the changed lines,
    numbered, so a second read is not needed to verify. The edit is written back
    in the file's own shape — line endings, BOM **and encoding** — and only when
    the unedited file comes back byte for byte through that encoding; a
    character the encoding cannot store, or a file read with loss, is refused
    with nothing written or journaled. A windows-1251 source read as UTF-8 once
    came back from an ASCII edit with every letter replaced by `EF BF BD`
    ([docs/research/local-file-encoding.md](docs/research/local-file-encoding.md) §1, F3b);
  - `code_write(path, content)` — creates a file (with any missing directories)
    or replaces one whole. Its description sends the model to `code_edit` for a
    change inside an existing file, since a whole-file write can silently drop
    what it did not mention;
  - `code_build()`, `code_run()`, `code_test()` — run the corresponding slot's
    line. **No arguments at all**, by schema: the line is the user's, and the
    model can neither change it, add a flag to it, nor point it somewhere else.
    A slot with no line means its tool is not offered.
- **Running a command** (spec-level behaviour, `features/tools/code.rs`):
  - **No shell.** The line is split into `argv` the way a shell would split it
    (quotes honoured) and the program is spawned directly, completed from
    `PATHEXT` on Windows so one line works on both platforms. A pipeline or a
    redirect therefore cannot run, and the refusal says so **when the line is
    set** — naming the character it found and the route that works (put the
    steps in a script, name the script) — rather than surfacing three turns
    later as a program that could not be found. The same check runs again at
    execution time, because a chat file is JSON on disk and can be edited by
    hand.
  - **The whole process tree is killed** on the timeout and on `Esc`: a Job
    Object on Windows, a process group and `killpg` on unix
    (`shared/proc.rs`). Killing only the process we spawned would leave
    `cargo`'s `rustc` children compiling — the reason this is not `kill_on_drop`
    like the Python sandbox, which runs its interpreter *inside* the process it
    kills.
  - **Partial output is kept** when a command is stopped, and the answer says it
    timed out. That is the deliberate inverse of the sandbox, which discards it:
    a build's first errors arrive in its first second, and throwing them away
    because the build was slow wastes the whole wait.
  - The command runs with the project root as its working directory, with
    `NO_COLOR=1`/`CLICOLOR=0` and any surviving ANSI escapes stripped. It also
    starts **without the credentials in the app's environment** — the
    credential-shaped names and the variables the settings name as key sources
    ([`shared::child_env`], [docs/research/safe-defaults.md](docs/research/safe-defaults.md)
    D5) — because what it runs is the project's own code, which the model may have
    just edited; the local Python interpreter is filtered the same way, while
    `llama-server` and MCP servers keep the whole environment (D6, §9.6). Output is
    capped per stream and cut from the **middle**, keeping head and tail: a
    compiler puts its first errors at the top and its summary at the bottom.
  - **One at a time**, across the application: a second command is refused with
    a message saying to wait, rather than queued — two builds of one project
    fight over the same output directory.
  - The result carries the command line, the duration and the exit code in the
    same shape `python_exec` uses, so the feed renders it as a console with no
    new widget code.
- **The read format is a contract.** The line-number prefix is a reading aid the
  model must strip when it quotes a fragment back; stage 0 measured both live
  model families doing exactly that, byte-for-byte, including indentation
  (docs/history/code-workspace.md §7). It is what the editing stage rests on, so it is
  not changed casually.
- **Confinement.** Every path argument is canonicalized and must lie inside the
  root, which settles `..`, an absolute path elsewhere and a symlink pointing out
  in one check; the walker does not follow links, for the same reason. Reads
  refuse binaries and files over 2 MB, and every listing, search and read states
  when it was truncated.
- **`.gitignore` is honoured even outside a git checkout** — measured, the
  walker's default consults it only inside a repository, and an attached
  directory that is not one would have its ignore file silently disregarded (on a
  Rust checkout, that is `target/`: most of the bytes on disk).
- **The system prompt** carries a block naming the project and its root, marked
  as **data, not instruction** (§13.4), and naming the tools that reach it. When
  a project is attached but the profile has the tools off, the block says the
  project is out of reach instead — a block promising an absent tool is how a
  model spends a turn improvising with the wrong ones (§9.7 learned the same).
- **Editing keeps the file's own shape.** Matching runs on text normalized to
  `\n` (a model writes `\n`; a Windows checkout is CRLF), and the file is written
  back with its original line endings and BOM. Without that, one edit reads as a
  whole-file rewrite in the diff and in the user's own version control.
- **Every change is journaled first.** Before a file is changed for the first
  time in a chat, its bytes are copied to `data/workspace/<chat-id>/` together
  with a manifest row (`features/workspace_journal.rs`). Only the **first** touch
  is recorded — the baseline is "as it was before the assistant started" — and a
  change that cannot be journaled is **refused rather than applied**: the user's
  control over what the assistant did is the changes screen and its revert, and
  both rest on those bytes, which exist nowhere else once the file is
  overwritten. The journal lives under the app's data root, never inside the
  user's project, and detaching the project drops it.
- **The journal belongs to one project, and says so.** Its manifest records
  the root it describes, and attaching a *different* directory drops it at
  that moment. It has to be that moment rather than the assistant's next
  write: in between, the changes screen would diff the previous project's
  baselines against the new root, and reverting a file the two projects both
  have (`Cargo.toml`, `README.md` between sibling repositories) would write
  the previous project's bytes into this one. Both readers check the recorded
  root as well, so the guarantee does not rest on the attach path alone — a
  journal that describes another project is shown as no changes and refuses
  to revert. Re-attaching the **same** directory keeps the journal.
- **The editing and command tools declare themselves dangerous**, so
  `tools.confirm_dangerous` (§9.8) parks them for confirmation when the user
  wants that. The reading tools do not, exactly as `fs_read` does not. A command
  tool is dangerous for a different reason than an edit: it runs the project's
  own code (`build.rs`, an npm script, the test suite). That is inherent to the
  feature and already consented to twice — the user typed the line and attached
  the directory — but it is exactly what someone who turns the setting on wants
  to be asked about.
- **The `code_*` tools are excluded from the tool-round limit.** The limit exists
  to stop a model looping on *external* work, where each round is a request and
  possibly money; a code fix is read → change → check, and a budget of eight
  rounds ends it halfway. A round is counted when **any** call in it counts, so
  mixing a `web_search` into a round of reads still spends one — the exemption is
  not a way round the limit. Exempt is not unbounded: a turn that spends
  `workspace.max_rounds` consecutive rounds inside the project ends the way the
  ordinary limit ends one (a final round without tools), because a repeated tool
  call is a measured failure mode of local models rather than a hypothetical one.
  That number is a setting, defaulting to **500**, and **0 switches it off** —
  turning it off is a legitimate choice for a long refactor, and `Esc`, the
  per-command timeout and the one-at-a-time gate remain underneath it either way.
  The message that ends such a turn names **which** of the two limits fired and
  the setting that raises it.
- **Settings** (§11.6, "Tools" → "Workspace"): `workspace.command_timeout_secs`
  (300), `workspace.output_limit_chars` (10 000 per stream) and
  `workspace.max_rounds` (500; 0 — off). A group rather than a section of its
  own: the capability's gate is a *project*, attached from the chat, so there is
  nothing to switch on here.
- **The system prompt** names the tools **this turn actually offers**, one by
  one, and quotes each configured command line verbatim. The model reading the
  line is deliberate: it is what lets the assistant tell the user that their own
  command is the thing that is wrong, and it is the whole of its say over one.
- **The changes screen** (`F4`, or `/changes`) is the other half of what the
  editing tools promise. They apply a change without asking — there is no
  per-edit popup by design — and what makes that safe is that every change is
  visible afterwards and any of it can be put back. Two panes: the files the
  assistant touched, and the selected file's unified diff against its journaled
  pre-image. `↑↓` picks a file, `Tab` hands the arrows to the diff, `PgUp/PgDn`
  scrolls it, `r` puts one file back behind a confirmation naming it, `Esc`
  returns to the chat.
  - The footer says which of those apply right now
    ([§11.1](#111-screens-and-navigation)): `↑↓` is worded *file* in the file
    pane and *scroll the diff* in the diff pane — where it and `PgUp/PgDn` are
    one hint, because they do the same thing there — and `r` is shown only on a
    file that has bytes to put back. A file already gone from disk has none, so
    arming a revert on it would ask a question whose answer changes nothing.
  - The diff is **against the journal, not against git**, for the reason the
    journal exists: an attached directory need not be a repository, and a
    repository routinely carries the user's own uncommitted work, which is not
    the assistant's doing.
  - Every way a file can fail to have a diff is a **state that says which it
    is** — created, gone from disk, binary or too large to show, or touched and
    left exactly as it was. An empty pane for all five would be
    indistinguishable from a defect.
  - Reverting restores the bytes **and** drops the journal row in one step: a
    restored file still listed would offer a second revert that does nothing,
    and a dropped row whose file was not restored loses the pre-image for good.
    A file the assistant *created* is deleted instead — the only deletion in the
    feature, and it is the user who asks for it.
  - Line endings alone are not a change (matching is on `\n`-normalized text, as
    in the editing tools), and a path that would leave the root is neither
    diffed nor written — re-checked here because a manifest is a file on disk.
    Both sides are read in the current file's encoding, and equal text over
    different bytes — a byte the encoding cannot read decodes to `U+FFFD`
    whatever it was — is a change, not *left exactly as it was*.
- **UI**: a feed note per command. The attach note names the root and what the
  assistant can now do; `/project status` with nothing attached names the command
  that attaches something; setting a slot echoes the line, and clearing one that
  was already empty says so rather than answering with silence.

### 9.13. The directed dialogue: `run_dialogue`

Two personas with caller-written system messages talk **to each other** —
each sees the other's lines as `user` turns, the shape a chat model plays a
role best in — while a model-driven **director** steers the scene and decides
when it is over. Design, the confirmed forks and the stage-0 probe's
measurements: [docs/research/two-agent-dialogue.md](docs/research/two-agent-dialogue.md);
the record shape was left for it by the subagent track (research §3.14,
[ADR 0011](docs/decisions/0011-dialogue-directed-run.md)).

- **A loop-executed tool**, exactly like `call_subagent` ([9.3.2](#932-call_subagent)):
  the `Tool` impl carries the schema, the catalog entry and the profile
  toggle; the agentic loop recognises the name and runs the dialogue itself.
  Withheld from subagent runs and refused below the top loop — no nesting.
- **Arguments.** `a`/`b` — the personas: an optional display `name` and a
  required `system_message`, exactly as the caller wrote it (the persona
  **is** the role instrument, and the tool's description tells the calling
  model to include a line-format clause in it); `opening` — the first line,
  authored by the caller in one persona's voice (`speaker`: `a` default);
  `scene` — an optional shared setting both personas see before the first
  line; `direction` — the caller's brief to the director; `max_messages`
  (default 16, cap 64) and `moderate_every` (default 2, cap 8).
- **Three contexts, strictly in turn.** The canonical state is one
  **role-encoded transcript** on the run: participant `a`'s lines are stored
  `Assistant`, `b`'s are `User`, the director's interventions are `System`
  entries. Every request is **derived** from it fresh: own lines
  `assistant`, the other's `user`, a `user` prologue (the scene, else a
  localized marker) wherever the first mapped line would be `assistant`,
  adjacent same-role entries merged — so every view is strictly alternating,
  which the strictest chat template requires and both merging cloud wires
  accept (measured, research §5.1–§5.2). At most **one request of the scene is
  ever in flight**: participant lines and director checkpoints take turns on
  one backend, and every one of them is priced and admitted by the engine
  section's **session budget** ([6.3](#63-client-side-agentic-loop)) like any
  other stream — which is what keeps the feature's VRAM contract once a scene
  can outlive its turn and meet the next one
  ([docs/research/background-dialogues.md](docs/research/background-dialogues.md)
  R3); on a local server each context's prefix is append-only and keeps its
  cache slot (measured).
- **The director is the main agent directing** (fork F6, the user's
  decision): its system is the parent turn's own persona, then a
  **conversation brief** — the chat's rolling summary when one is in force
  plus the tail of the parent's own conversation within a fixed budget —
  then a localized appendix carrying `direction` (or a default "stop at a
  natural end"). The self-model injection stays top-turn-only (ADR 0010).
  Its conversation is persistent across checkpoints: script increments as
  `user` turns, its verdicts as its own **text** turns — each call rendered
  `name(arguments)`, no `tool` result — so the history alternates on a
  template without a tool role: Gemma 3's rendered the `tool` result that
  followed a tool-call turn as a second user turn in a row and refused the
  pair with a `400` at the second checkpoint, where the clouds' wires merge
  such pairs and Gemma 4's template takes any shape
  ([docs/research/dialogue-director-history.md](docs/research/dialogue-director-history.md) §2.1, §3.1).
- **The verdicts** (sent only inside checkpoint requests, thinking muted):
  `dialogue_continue`; `dialogue_stop { reason, summary? }`;
  `dialogue_note { to, text }` — a standing stage direction appended to the
  target's system from the next line on; `dialogue_retry { note? }` — the
  last line discarded and regenerated by its author under a one-shot note;
  `dialogue_rewrite { text }` — the last line's words replaced outright (a
  note argues *against* the persona; the rewrite is the strong edit —
  measured, research §5.1). Verdicts apply in call order; a reply with no
  call counts as `continue`, so the dialogue proceeds toward its cap rather
  than stalling. Every intervention stays visible in the transcript as a
  `System` entry, drawn as a note row ([11.3](#113-the-message-feed)).
- **The empty-line recovery** (a probe finding): an instruction conflict —
  or, on a thinking model, role-play format pressure alone — can spend the
  whole reply cap in reasoning with no text; such a generation is re-asked
  once with thinking muted, and a second empty reply fails the run. Both
  generations count against `max_messages`, so a spiral cannot loop.
- **The record.** The run lands on the call's `ToolCallRecord` as a
  `SubagentRun` with `kind: dialogue` and `participants` ([5.1](#51-core-entities-entities));
  every transcript surface — the list nesting, the read-only screen, search,
  `chat://`, deletion with the exchange, `/export` — keys off "the record
  has a run" and works unchanged. The transcript's role headers are the
  participants' names (`Assistant` = a, `User` = b), its opening system
  bubble composes both personas and the director's brief, and its initial
  title is `A ↔ B`. Writing the new record kind is why the chat file is at
  `CHAT_SCHEMA` 3 ([12](#12-persistence-backup-and-migrations)): an older
  binary refuses the file politely instead of failing on the unknown variant.
- **The result** the caller gets is compact and closes the door: the
  participants, how many lines, how it ended — the director's reason and
  summary, the cap, the timeout, a cancellation, or whose line failed — and
  the transcript's `chat://` address; the full text is read back with
  `chat_read`, not returned inline. The address is offered as that route
  **only when the staging turn holds `chat_read`** (a background scene
  captures it at the call). Without it the result says what is true instead:
  the lines stay in the scene's chat for the user, no tool of the caller's
  reads them, and staging the scene again would not hand them over — an
  address the model could not open was, to Gemma 4, a reason to stage the
  identical scene nine times on the live gate
  ([docs/research/e2e-gate-budget.md](docs/research/e2e-gate-budget.md) §7).
- **One scene per arguments per turn.** A `run_dialogue` call identical to
  one whose scene already ran in the same turn is answered without a scene:
  the result says it was already staged, where its ending is, and what to
  change for a different one. A repeat costs one round instead of six
  requests or more, whatever the model makes of the result's words; a call
  that was refused (malformed) is refused as itself again.
- **A scene in the background — `start_dialogue`** ([docs/research/background-dialogues.md](docs/research/background-dialogues.md);
  ADR 0011, amended). The twin `start_subagent` is to `call_subagent`, behind
  the same switch (`tools.subagent_background`, off): the call **returns at
  once** with the scene's `chat://` address, the scene leaves the turn — its
  own task and cancellation token, so `Esc` ends the turn and not the scene —
  and the director's closing result arrives later as a **task notification**
  ([9.3.2](#932-call_subagent)) worded for a dialogue and carrying the same
  compact ending the foreground result returns. The record lands with the turn
  as a `kind: dialogue` placeholder holding the participants and the caller's
  opening line, and is filled in **by id** when the scene ends. Everything
  else a scene is, a background scene is: the same three contexts strictly in
  turn, the same limits and timeout, the transcript on the call's record, the
  row under its parent marked *running*, the read-only screen that streams
  each line on its speaker's side, the retake that replaces the open view, and
  `F6`/`/subagents stop [n]` to end it ([11.2](#112-the-chat-list-an-overlay)).
  Two differences are the background's own: the **director's brief is
  snapshotted at the call** — the parent's persona and the conversation as it
  was when the scene was staged, because a scene ending twenty minutes later
  has no turn to read them from — and the run counts against the shared
  `tools.subagent_background_max` with background sub-agents. Both twins'
  descriptions say that **only the call starts the run**: it is made before any
  text of the reply, and the model then tells the user the run is going, with
  the address its result names — never one it writes. A description that only
  said the call returns an address let Qwen 3.6 write the confirmation, address
  and all, and end the turn without the call; the wording makes that rarer and
  does not end it (docs/journal/tools.md).
- **Limits**: `max_messages` counts every generated line, retried ones
  included (`round_limit` when it fires); `tools.subagent_max_tokens` caps
  each line; `tools.dialogue_run_timeout_secs` (default 1800 s — a dialogue
  on a local thinking model is ~25 sequential requests) bounds the whole run,
  landing the partial transcript as `timed_out`. `Esc` cancels the run with
  the turn; each call spends one round of the parent's budget.
- **The open transcript is live** (the track's stage 2). A participant's line
  streams into it token by token **on its speaker's side** — the mirror
  carries the current line's side, so a transcript opened mid-line seeds the
  right bubble with what has already streamed — and a director's retake or
  rewrite **replaces the open view in place** (appending cannot express an
  edit). The parent's status bar carries a chip meanwhile — which line is
  being written, or that the director is judging the scene — so a turn parked
  inside a long dialogue never reads as a stuck "generating"
  (docs/lessons.md §4). The director's own deliberation never streams: it is
  not a line of the scene.

### 9.14. The language-model tools: `get_llm_name` and `get_llm_history`

Two read-only introspection tools about the **LLM running the assistant** —
deliberately named `llm_*`, the counterpart of the `get_self_model` family
(section [17](#17-self-model-selfmodel)) they must never be confused with: the
`llm_*` pair is about the engine's model, `*_self_model` about the stored
personality, and neither name contains a bare "model" the other could be
mistaken for. Design and forks —
docs/research/language-model-history.md.

- **`get_llm_name { }`** — the name of the language model generating this
  turn, plus the engine mode (`managed`/`external`/cloud provider). The answer
  comes from the **turn snapshot** (`ToolContext.model_name`/`engine_mode`) —
  the same single `effective_model_name()` read that names the live bubble's
  header and the stored `MessageMetadata.model` (section
  [11.3](#113-the-message-feed)), resolved once per turn so no pair of the three
  can disagree. The tool never asks the engine mid-turn: the orchestrator-side
  resolver owns the typed-name-wins precedence
  (docs/research/external-model-name.md).
- **`get_llm_history { }`** — the profile's history of language-model changes:
  dated records "date — model (mode)", oldest first, read live from `data.db`
  through the turn's storage handle (like every DB-backed organ) and scoped by
  `profile_id` (section [9.5](#95-per-profile-isolation)).
- **The recorder.** The history is written by the **orchestrator**, not by the
  tools: when a completed exchange lands (`handle_done` — send, regenerate and
  `/continue` alike, and a cancelled or errored turn that still produced a
  reply; a turn that produced nothing never gets there), the newest assistant
  message's metadata names the exchange's model, and `Db::llm_history_note`
  appends a `{ changed_at, model, mode }` record **when the pair (name, mode)
  differs from the newest record** — a mode change with the same name is
  recorded too, or the stored mode would go stale. An empty history gets a
  baseline record on the first qualifying exchange (the original model would
  otherwise be unrecoverable). Best-effort: a failed write is logged and never
  fails the turn.
- **The one-time seed.** The recorder only exists from the release that
  introduced it, so a profile whose exchanges predate it would keep an empty
  history until its next reply — while every one of those replies already names
  its model in `MessageMetadata`. So at startup a history with **no records at
  all** is filled once from that metadata (`orchestrator/llm_history.rs`), by
  one rule: *the seed is what the recorder would have written, had it existed
  then* — the profile's stored assistant replies that name a model, in their own
  timestamp order across the profile's chats, dated by those timestamps (a
  backfill stamped "now" would say nothing), with consecutive runs of the same
  pair collapsed exactly as the recorder's dedup collapses them. Only the chats
  the app can see (a soft-deleted one is gone from every read path) and only the
  parent conversation (a sub-agent transcript runs on the parent turn's engine).
  One-time without a flag: the first record ever written — seeded or recorded —
  closes the door, checked inside the writing transaction. Deriving nothing is
  not a failure: replies that name no model leave the history empty and
  seedable, and the same path refills a history lost with a missing `data.db`.
- **When the engine does not say.** A turn whose model name is unknown
  (`MessageMetadata.model = None` — an external server with no typed name and
  no discovery answer) records nothing, and `get_llm_name` answers honestly
  that the engine does not report a name, naming the route that works (the
  engine settings). The first turn after bootstrap in external mode can
  legitimately be such a turn: discovery is a network round trip
  (docs/research/external-model-name.md §9).
- **Storage.** `data.db` table `llm_history(rowid, profile_id, changed_at,
  model, mode)` — additive `CREATE TABLE IF NOT EXISTS`, no `DB_SCHEMA` bump
  (ADR 0006 F12); `mode` is stored as `ServerMode`'s stable serde key, pinned
  by test. Deliberately **not** in `profiles.json` (fork F3): the history is
  bookkeeping, not precious data, and the ask's dedup makes its growth
  bounded by actual switches.
- **On by default** (fork F7), like the rest of the Introspection group: both
  tools are read-only and reveal only what the chat header may already show;
  `reconcile_tools` adds them to existing profiles on first launch.

### 9.15. Drawing a picture: `image_generate`

The assistant draws when asked to — a picture of something, or a change to a
picture the chat already has — with an image-generation model of a cloud provider.
Research, the probe and the owner's forks —
[docs/history/image-generation.md](docs/history/image-generation.md).

**A slot of its own, out of band.** Like the video tool ([9.9](#99-watching-a-youtube-video-youtube_watch))
the tool calls its provider itself, whatever the chat engine is: the providers that
draw are not the ones that chat — a Gemini picture model takes no function calls at
all — and the person on a local model, who cannot run a diffusion model beside it,
is the one who needs it most. The slot is `config.image_gen`: the switch
`enabled` (**off by default** — every picture is paid for), `provider` (`openai`,
the default; `gemini`; `openrouter`; `grok`, xAI's own endpoint, spelt as the
engine's mode and the stored key are), a section per provider — `model_name`,
`quality` (what the provider's price is set by: OpenAI's and xAI's `quality`,
Gemini's `imageSize`, the gateway's `resolution`), `api_key_env`, `url` — and two
switches of the tool's own, `show_to_model` (on) and `max_per_turn` (4; `0` — no
ceiling). The defaults are OpenAI's `gpt-image-2.5-flare` at `medium`, measured the
cheapest picture of every provider (about $0.013 for 1024×1024), and Gemini's
`gemini-nano-banana-2.1` at `1K`, and xAI's `grok-imagine-image-2.0` at `auto`; the
gateway's section names **no model** — its model row opens the gateway's list of
the models that draw, `GET /images/models` ([11.6](#116-the-settings-screen), the model
picker): newest first, the six that answer in SVG alone left out on their own
entry's word (the client cannot keep a drawing as markup), and a model whose entry
takes no picture to change marked *new pictures only*. The other providers' rows
stay typed fields: OpenAI's list says nothing of what a model does, and Gemini's
calls its picture models chat models. The key
is the **provider's stored key** (ADR 0008) — one entered for chat or speech draws
too — and, like the speech and video slots, nothing asks about it in advance: a
refused key, an organisation OpenAI has not verified or a Gemini key on the free
tier is the first picture's answer, in the provider's words.

**The wires** (`shared/image_gen`). OpenAI: `POST /images/generations`, or
`/images/edits` with the pictures to change as `data:` URLs; one picture, the size
the shape maps to (`1024x1024`, `1536x1024`, `1024x1536`, `1536x864`,
`864x1536`). Gemini: `generateContent` with `responseModalities: ["IMAGE"]` and
`imageConfig` (`aspectRatio`, `imageSize`), the pictures to change as `inlineData`
parts before the prompt; the first image part that is not a thought is the
picture, and a thought signature on it is dropped. The gateway: `POST /images`,
sending `aspect_ratio`, `resolution` and `input_references` only where the model's
entry in `GET /images/models` lists them — a model that takes no pictures to change
is refused by name before anything is sent. xAI: OpenAI's routes in a dialect of
its own — `aspect_ratio` on both, never a pixel size; `response_format:
"b64_json"`, so no temporary link is fetched; `quality` sent unless it is `auto`,
xAI's own default, which a model without the parameter takes; one picture to change
as `image`, several as `images`, the prompt then opening with a line that names them
`<IMAGE_0>`, `<IMAGE_1>` in order. Its answer is a JPEG and states its price,
`usage.cost_in_usd_ticks` (ten billion to the dollar). Its refusal comes after the
drawing and is **charged**: a `400` with the code `imagine:content-moderated` (or
words of moderation without it) and the usage beside it, so the refusal the model
reads ends with what it cost. An edit is always a fresh request with the pictures as
inputs, never a replay of an image model's conversation.

**The tool.** `image_generate { prompt, aspect?, images? }` — group *External
world*, gated by `image_gen.enabled` (`ToolGate::ImageGen`) and then by the
profile's toggle; not dangerous ([9.8](#98-confirmation-for-dangerous-tool-calls)).
`prompt` is the whole picture in words; `aspect` one of `1:1` (the default),
`3:2`, `2:3`, `16:9`, `9:16`; `images` the pictures to change or to draw from, by
the handles the chat already has — `#N` of `/file list`, a stored file's name, an
image of the conversation (`tool-image-2.png`, and `tool-image-2` without the
extension), at most eight. The model does not choose the quality, the size, the
format or the count: they are the price, and the price is the person's.

**What it keeps and says.** The original is stored as the provider sent it in the
chat's folder ([9.7](#97-chat-file-attachments-file-attach)) as `image-N.<ext>` —
the first `N` no file of the chat holds under any extension — listed with the
origin **`generated`** (chats schema 7, [12.2](#122-schema-versioning-and-migration)). The
result's first line says where, in the scaffold language: *Saved as #3
image-3.png (1536×864, 2.1 MB) in the chat's files; the user can open it with
/file open #3.* — then the prompt as the provider rewrote it, when it says so,
and what the provider counted (tokens) or charged (the gateway's cost). With
`show_to_model` on, the picture goes back with the result on the path every tool's
picture takes ([9.10](#910-images-in-a-message-image-attach)), and the loop ends
that first line with whether it was shown; a picture over `images.max_bytes` is
handed over as a prepared copy, since the loop drops an oversized tool image before
it downscales it. Off, the result says the model cannot see it and must not
describe it. The collapsed tool card names the file —
`image_generate(image-3.png)` — rather than the start of the prompt.

**A refusal is an answer, and it ends the turn's drawing.** OpenAI's
`moderation_blocked`, Gemini's block reasons, finish reasons and a declining
sentence with no picture, and a gateway vendor's refusal come back as *"The
provider refused to draw this: «…». This is not a connection error. No more
pictures can be drawn in this turn. Tell the user what was refused and ask what to
change; do not describe a picture."* — and every later call in the turn is
answered without reaching the provider (the probe saw both gate models redraw a
refused request up to seven times, unasked). Any other failure is said in the
provider's words and stops nothing.

**What a turn may spend.** Three bounds, none of them a popup: the switch; the
ceiling per turn (`max_per_turn`), which counts the pictures drawn — a sub-agent's
calls count against the turn that called it — and refuses the call past it with a
sentence the model passes on; and **no drawing in a turn nobody is waiting for**:
a woken turn (a follow-up, a background run's notice) is not offered the tool, nor
is a background sub-agent. A turn the person starts from the messenger keeps it
(ADR 0013, D3), and what it draws goes back to the phone as a photo after the reply's
words ([11.13](#1113-the-messenger-bridge), *Pictures it drew*).

**The person's own road: `/image generate [ratio] <description>`.** The same slot
and client, with no tool, no model and no round: the description is taken as typed
(a ratio the tool offers — `16:9` — may lead it; `1:1` otherwise), the provider
draws, the original is kept in the chat's folder exactly as the tool keeps one
(`image-N.<ext>`, origin `generated`), and a prepared copy is **staged for the next
message**, as `/image paste` stages one ([9.10](#910-images-in-a-message-image-attach)):
the chip counts it, `/image remove` unstages it, and sending it is what shows the
model, under the file's name. The copy carries the stored file's id
(`MessageImage::file_id`), so the chat's one numbered list — `/file list`, the
handles the tools take — shows the pair as **one** item, the file, as it shows an
attached document and its original; named apart, the name would reach two items and
be refused. The notes are the interface's: *drawing* when the request leaves, then
what was drawn — its size and weight, what the provider charged or counted, the `#N`
it is kept under and the copy's cost in tokens. Refused before anything is paid for:
while the switch is off (one switch for both roads), without a key or a model, and
when the next message has no room for another picture (`images.max_count`). An
engine that says it takes no images gets the picture kept and not staged, with the
reason. No ceiling and no stop after a refusal: those bound what a *model* spends,
and this is the person asking; a refusal is a note in the provider's words, with
what it charged for it.

### 9.16. The story tools (Fabula, experimental)

Fabula is a story engine run from the chat. Each chapter is written by one writer —
the chat's own model, or one chosen for it (*The writer's model* below) — in a session of its own: a draft, then a critique and a
revision at a time (docs/history/fabula.md §6, T25–T27). The simulation it was built around —
characters proposing actions, a World Master committing them to a branched event
log, an Author picking a branch and reviewers returning notes — lost to that writer
in M3's blind judging and is not in the tools (docs/history/fabula.md §4, M3). The design is
[docs/research/fabula-engine.md](docs/research/fabula-engine.md) (*the Fabula
spec* below), the plan [docs/history/fabula.md](docs/history/fabula.md), the decision to build it
here [ADR 0014](docs/decisions/0014-fabula-story-engine.md). The engine is an
experiment, so the tools sit behind **`tools.story`, off by default**: off, none of them is in the catalog's effective
set and no request differs by a byte. A profile can turn them off in its tool list
as any tool. The person uses it from the chat: they attach sketches of the work
([§9.7](#97-chat-file-attachments-file-attach)), the assistant composes the canon
with them and stores it with `story_create`, and each answer the story waits for is
the person's own words, read when the assistant calls `story_continue`. At a
chapter's checkpoint the person accepts it, with wishes for the next chapter if
they like, or asks for changes.

- **`story_create`** is synchronous. The canon arrives as the call's arguments —
  the world's rules, the map with its routes, the cast with goals and secrets, the
  style and the arc of chapters — and the engine's checks refuse it with every
  problem named: keys, routes, a map with a place the routes do not reach from
  another (each pair named against the first place, both ways: a scene brings
  everyone in it to its place from wherever they are), starts, empty texts, and the
  reply schemas built on
  the canon's keys held to the schema dialect. A canon that passes is stored as a
  draft under an id made from the story's title (its words in lower case, any
  script, safe as a file name, `-2` when taken), and P1 opens at once with no model
  call. Called again with `story`, it replaces the draft until the canon is
  approved; an approved canon no longer changes this way.
- **`story_continue`** is executed by the turn's loop, as `start_dialogue` is. The
  answer does not come from its arguments: the orchestrator takes the person's
  rows written after the question was put to them — after the canon's last
  revision for P1, after the landing that carried it for P2 and P3 — verbatim, in
  the terminal or through the profile's bridge. Notification rows, attachments and
  tool results never count. One schema-constrained call of the same model (the
  Listener) reads the question and those rows conservatively: a question back, a
  hedge or half an answer is `change` or `unclear`, never `approve`. A turn that
  answers no message of the person's — one the app woke on a notification — and an
  unclear reading resolve nothing, and the tool says "the user has not answered the
  story's question yet; ask them". The resolution is a row the story owns: the
  question, the decision, the person's messages' ids and quotes, and the
  assistant's `notes` recorded as its own. An approved canon opens chapter 1, an
  accepted chapter settles and the next one starts — the last one accepted finishes
  the story, with no run — a change revises the chapter with the person's notes,
  and a change to the canon starts no run — the assistant revises the draft and
  asks again. With no question waiting, it resumes a run
  that stopped short, but only on a turn that answers the person: a turn the app
  woke on a run's notification is refused, since whether a stopped story goes on
  — after a stop the person made, a time limit, a call that failed — is the
  person's to say (docs/history/fabula.md §6, T14 (a)); the woken assistant says where and
  why it stopped and asks. A chapter whose budget is spent starts no run, which would
  stop before its first call: the tool says what was spent and where the budget is
  raised, and an answer read on the way is kept. It takes the background slot
  before the reading's call and claims the story for the run before its files are
  opened.
- **The idea in the person's own words** (docs/research/story-writer-idea.md §3). The
  canon is the assistant's account of what the person described, and an account drops
  lines, so when the person approves it the orchestrator takes the words themselves
  from the chat: their messages up to the moment the canon was put to them, and the
  files they attached — never a page or a transcript a tool brought, a chapter or a
  notification, nor what was written before another story of the chat went out for its
  first run. They are kept with the approval's evidence, at most 24,000 characters, the
  newest message first and the files in what the messages leave, and every chapter's
  writer reads them in its system prompt, within an eighth of the model's window. The
  canon holds where the two differ; what it leaves out is still the person's. What was
  said at the approval follows, for every chapter. No model picks or rewords any of it.
- **The reminder line.** While a question waits, every turn's request carries one
  line naming it, appended to the request's last user-side message — the one the
  turn answers, or a woken turn's notification — in the request's copy only, so a
  reply that answers the question meets the reminder in the same turn and every
  earlier message stays as the last request sent it.

- **Where a story lives.** `stories/<chat-id>/<story-id>.db`, its call log at
  `story-logs/<chat-id>/<story-id>.db`; a chat may hold several. The database is
  in backups, the call log is not, and a story counts as deleted while its chat is
  hidden ([§12.3](#123-backup-and-deletion), [§12.4](#124-a-summary-of-the-data-mindfork-stats)).
- **`story_status`** is synchronous and read-only: for every story of the chat,
  the premise, the chapters accepted out of those the arc plans, the chapter in
  progress with its versions and what it has cost, whether a run is writing it
  now and at which call, and the question waiting for the user's answer — so
  "what is my story doing" never gets a guess. It reads the files read-only beside
  a run that may be writing them, never through the story's own actor, which a
  run holds.
- **A run in the background** — the third payload beside the sub-agent's and the
  dialogue's ([§9.3.2](#932-call_subagent), [§9.13](#913-the-directed-dialogue-run_dialogue)),
  with everything they share: the seat, the record on the call that started it
  (`kind: story`, the reason for `CHAT_SCHEMA` 7→8, [§12.2](#122-schema-versioning-and-migration)),
  the landing by id, the notification and its wake, `/subagents stop` and `F6`,
  the tasks screen, a slot of `tools.subagent_background_max` (docs/history/fabula.md §6,
  T7 (a)). It takes the story **from where it stands to its next pause** — the
  canon's approval (P1) or a chapter's checkpoint (P2) — on the chat's own engine or
  its writer's, each call under the app's session budget, so at `sessions = 1` a chapter's calls
  and the chat's turns take turns request by request. A story has one run at a
  time; a second is refused with the first one's address.
- **The writer's model** ([docs/research/story-writer-model.md](docs/research/story-writer-model.md)).
  `tools.story_writer` names who writes the chapters: `shared`, the default — the chat's
  model, whatever engine it is on — or one of the six clouds, with a model kept for each.
  Its key is the provider's stored one, its address, its key's variable and its `sessions`
  those of the provider's section under *Model/server*, whichever mode the chat is in; its
  sampling is the engine's and is not set. The writer has the chapters alone: the chat's
  model composes the canon, asks the questions and reads the person's answers. It is read
  when a run starts, so a change counts from the next chapter, or from where a stopped one
  goes on. On the provider the chat is on, it shares the chat's session budget; on another
  it has one of its own, so neither waits for the other. A cloud with no model chosen or no
  key **starts no run**, and the tool says which is missing: the chat's model never writes in
  its place. The person's answer is kept, and what needs no writer — the last chapter
  accepted, a change to the canon — goes through. The started line and the landing name
  the model. No price is shown beforehand: the application knows none.
- **A chapter** (docs/history/fabula.md §6, T25–T27) is a session of the writer's, its
  turns sent as the conversation they are, at a medium effort with room for 32,000
  tokens a reply. It is given the canon, **the idea in the person's own words** and what
  was said when they approved the canon, the chapter's goal in the arc, the text of
  every accepted chapter before it, whole, and what the person asked of it at the
  checkpoint before. It writes a draft, then reads it as its editor — a conflict
  that goes slack, a secret spent too soon, a line that announces a plan, a name
  used two ways, facts that disagree with each other or with the chapters before, a
  title that gives away what the chapter keeps back, something the person wrote that
  belongs in it and is missing — and writes it again, at most 24 times
  (`ch<n>/b0/t<k>`, odd turns writing, even ones critiquing). **A revision that comes
  back unchanged**, letter for letter, starts the session over from the chapter's ask
  and that version: the next critique is a fresh reader's, with none of the session's
  critiques before it, and when the revision after it is the same text once more, the
  session ends there (docs/research/story-writer-idea.md §4). The checkpoint asks about the last version that does not break
  off mid-sentence. A change the person asks for is one turn more
  (`ch<n>/b0/h<version>`): the chapter's ask, the version they read as the
  writer's reply, and their notes, not the session's critiques, which would wear
  the notes away (T26 (a)); its version is the person's, and the checkpoint asks
  about it in turn. Without the idea, a story of one chapter is asked what M3's B0
  was, but for the title's rule. The session is rebuilt from the call log, so a run killed anywhere resumes
  at the first turn no run finished.
- **Its bounds.** `tools.story_run_timeout_secs` (6 h, T2 (a)) cancels the run's
  calls, not the run: the engine stops at the step in flight and records it. The
  chapter's budget is `tools.story_budget_tokens` (6,000,000, prompt and reply,
  every call of the chapter in every run of its latest take; `0` — none;
  docs/history/fabula.md §6, T11 (a), T12 (a)) and
  `tools.story_budget_usd` (empty — none), counted where the provider reports a
  call's cost; it is checked before each turn, and a spent one ends the chapter at
  its last version written, asked about at P2 — or, with no version yet, stops the
  run there. The model's window ends it the same way, before a critique and
  revision that would not fit: `compaction.context_tokens` where it is typed, a
  managed server's `-c`, else what the engine reports, else 131,072 tokens. The first
  two are the chat model's, and are not read for a writer of its own.
- **The landing.** The chapter a checkpoint asks about is attached to the chat as
  `<story> — chapter <n>.md` ([§9.7](#97-chat-file-attachments-file-attach)),
  decided inline or by reference against the chat's budget at the landing and
  replacing the attachment of its earlier version (T3 (a)). The notification, in
  the profile's language under the prefix every task notification has — not a
  message from the user, granting nothing — carries the question and what the run
  cost; the woken assistant puts the question to the user in its own words. A run that stopped short says where and
  what continuing does: stopped, its time limit, its budget, a call that gave
  nothing usable. The record's transcript holds the brief and the landing; the
  story's state is its database, and the record is never auto-titled — it is named
  after its story.
- **The story as one text** — the person's commands, whatever `tools.story` says
  ([docs/research/file-view-and-story-text.md](docs/research/file-view-and-story-text.md)
  §3.3–§3.4). `/story` numbers the chat's stories with the chapters there are, how many
  the arc plans and the one that waits for an answer; `/story view [name|#N]` shows one
  whole in the feed and `/story save [name|#N] [path]` writes it to one `.md`, by the
  rules of `/file view` and `/file save` ([§9.7](#97-chat-file-attachments-file-attach)).
  A chat with one story needs no name; with several, a line that names none is answered
  with the list. The text is the title as a heading and the chapters in order, word for
  word, each under its own heading or its number. The title is the one the chat's
  `story_create` call carried — the story keeps only the id made of it — and without one
  the id stands for it. The chapters are the **attachments'** (`story://<chat>/<story>/
  chapter/<n>`), and the story's database, read read-only beside a run, fills in those no
  longer attached: the accepted version, or the one the last checkpoint asked about, never
  a draft the person was not shown. A clone of the chat has the attachments alone.
- **The assistant names the commands.** `story_status`'s description, and the results that
  say a story is finished, tell the model that `/story view` and `/story save` are the
  person's and that the chapters are not to be retyped; a chapter's notification names
  `/file view` with the chapter's file.
- **A quit** lands the run at once from its mirror, cancelled, with a line naming
  the call it was in. Nothing restarts by itself: the next run resumes from the
  first step no run finished (the Fabula spec §9).

### 9.17. Parked branches: `branch_read` and `branch_search`

Every other tool reads a conversation's **line**
([11.7](#117-keybindings-preliminary)): the request, the folded part behind
`history_read`, another chat's transcript behind `chat_read`, the full-text index
behind the searches. The tails that left the line — a fork's, a reply that was
regenerated, an exchange that was taken back — are reached through two tools
alone, by a call that asks for them: `branch_read` lists the tails and reads one,
`branch_search` finds the tail that says a word. Design and the decided forks —
[docs/research/chat-branches.md](docs/research/chat-branches.md) §9 (the reader)
and §10.2 (the search).

- **Each is off by default** (`enabled_by_default = false`), a switch of its own
  among the profile's tools, offered on every turn of a profile that has it. A parked tail is outside
  what the person sees in a feed, which is the boundary the other tools keep, and
  since `Ctrl+R` and `Ctrl+E` park what they cut it is also what a person had
  redone or took back. Each switch says so in the settings: a tool's row can carry a
  note for the bottom panel (`Tool::ui_note`), and these two do. Neither is gated
  on the chat having branches: a tool that appears with a chat's first fork would
  tell the model of the fork ([11.7](#117-keybindings-preliminary): nothing about a fork
  enters the prompt) and would change the tool list the cached prefix begins with.
- **`branch_read {}` lists** the parked tails in the order `/branch` lists them —
  a tail, then the tails that continue from inside it. An entry gives the tail's
  address, the message number and variant it stands for, what parked it in words
  (a fork, a switch, a regenerated reply, an exchange taken back), the date, its
  size, and two quotes: the first line of the last message it shares with the line
  it left, and its own first line. The request carries no message numbers, so the
  quotes are what place a tail in the conversation the model holds.
- **`branch_read { branch }` reads one tail** as a transcript — the renderer and
  the pager of `chat_read` (`HistoryView`, `compaction.page_tokens`). `page` pages
  a transcript and the list alike.
- **An address is what `/branch N K` takes**, written `N/K`: the number the tail's
  first bubble has on its line and its variant among the variants of that place —
  the figure of a message's mark. It means the same before and after a switch
  (the variants of a place are ordered by their first message's time). A tail
  inside another is addressed by the path from the line, `5/1 > 7/1`, which
  `/branch N K` does not reach and the list prints whole; a detached tail by its
  place among the detached, `0/1`. An address is read as its integers in pairs,
  so the separators do not matter.
- **`chat` reads another conversation's branches**, resolved against the
  cross-chat snapshot as `chat_read` resolves and loaded under the same guards
  ([9.11](#911-cross-chat-search-chat_search-and-chat_read)). That snapshot exists
  only on a turn that offers `chat_search` or `chat_read`: crossing conversations
  stays their consent, and without it the answer says what the tool reads without
  `chat`.
- **`branch_search { query, top_k?, chat? }` finds the tail that says a word** —
  what the list, which shows first lines, cannot: in a chat whose reply was redone
  a dozen times, "the variant in which you proposed X". It searches the parked
  tails of **one** conversation — the open one, or with `chat` another one, under
  the reader's rule for it — and never the line, which is in front of the model.
  The words are matched as the other searches match them
  ([9.11](#911-cross-chat-search-chat_search-and-chat_read)): three characters or
  more as a case-insensitive substring, two as a whole word, every word in one
  message; words that never meet are answered with their counts, and a word no
  tail says is dropped and named. What is matched is each parked message's text —
  the tool results among them, as the index holds a line's — but **by a scan, with
  no index**: the full-text index keeps the parked rows in tables that are the
  person's search's alone ([§5.2](#52-data-storage)), and no tool's query reads
  them. The hits
  come grouped by tail, in the list's order — the tail's address, what parked it
  and the date, then each hit with its role, date, the **page** of the tail's
  transcript it is on and a fragment around the match — capped by `top_k` (5,
  at most 20) under an honest total.
- **The pair names each other only where the turn has both**
  ([6.7](#67-history-compression-rolling-summary): an answer never names a tool
  the turn lacks). Under its hits the search names `branch_read` with the address
  and the page; without the reader on the turn it names the person's `/branch`
  instead, and for another conversation nothing. The reader's list names
  `branch_search` on a turn that has it. A refusal that says what a tool does
  without `chat` names that tool.
- **The open chat's tails are a turn snapshot** (`ToolContext::branches`, a
  `BranchShelf`), rendered when the turn starts — for a turn that offers the
  reader or the search, in a chat that has tails: the rule the folded part
  follows. A turn cannot fork or switch, so the snapshot is not stale within it.
- **The notice.** A page of `history_read` or of `chat_read` over a line that has
  parked tails says so in one line under its header: how many, that they are not
  in what was read, the call that lists them, and to read one only when the user
  asks about another branch or variant. It is said **only on a turn that offers
  the reader** — it names it, so a turn with the search alone is told nothing —
  and on every page, since a search hit sends a read to a page of its own. The
  searches of a line (`history_search`, `chat_search`) say nothing of branches and
  find nothing in them.
- **Every answer says what is possible next**: no tails ("all of it is in front of
  you"), an address that names nothing (the addresses there are), the variant that
  stands on the line ("it is the conversation in front of you") or inside a tail
  ("part of branch …"), a page past the end (the real count), `chat` without the
  snapshot, a sub-agent transcript (it has no branches).
- **Both are withheld from a sub-agent**, like the read-back pair: the branches
  are the parent's conversation, and the child's reads name no reader. Neither
  reaches `Chat.deleted`, and neither switches — that is the person's, with
  `/branch`, which the list names.

## 10. AI-companion profiles

A concept carried over in full from attempt #1 (section 10 of its specification):

- **Unique `Profile.id: Uuid`**; a chat is tied to a profile (`Chat.profile_id`).
- **Data isolation**: notes and RAG are separate per profile (`WHERE profile_id = ?`).
- **Creating a chat from a profile**: `default_system_message → Chat.system_message`, `character_names`, `greeting` (as the assistant's first message), and `default_sampling` are copied over.
- **Editing a profile** doesn't affect chats already **begun** (they have their own copy of `system_message`): a chat with conversation content keeps the text it was created with, and **`/system [text|reset|clear]`** ([11.7](#117-keybindings-preliminary)) is its route — bare, the copy comes back as an editable command line; a text replaces it, `reset` takes the profile's again, `clear` removes it; the profile is never touched. A **pristine** chat (`Chat::is_pristine`, the first-launch default one included) still holding the profile's **previous** text takes the new one, as if created now (`follow_profile_system_message`): that is the chat a person goes back to after writing a persona in the settings, and until 0.26.2 its first reply followed the default it was created with. A pristine chat whose copy differs from the old text — `/system` set it — keeps it. The settings row says all this in its description. **Exception — role names** (`character_names`): they're display-only, so they're resolved from the profile at render time (the chat's copy is kept but not used) and a rename applies to existing chats immediately.
- **Deleting a profile** is soft (`is_hidden`), cascading to hide its chats and exclude its notes/RAG.
- **Forking a profile** (`/profile fork [name]`, the open chat's profile) makes a new one with every setting and the whole memory, and none of the chats — below.
- **A profile from a character card** (`mindfork import <card>`) — the community's persona format, read as a new profile — below.

A profile holds: a unique identifier, a system message, and an **optional greeting message** (some models are more interesting when the assistant speaks first) — a direct requirement from the task.

**Companion features** (`Profile.companion: CompanionFeatures`, settings → "Profiles" → the "Companion" group; [docs/research/companion-platform.md](docs/research/companion-platform.md)): what makes a profile a companion rather than an assistant, **each a switch of its own and every one off by default** — a person may want only an assistant, and an assistant and a companion share one installation (the owner's decision of 2026-10-21, §8 there). The group is written to `profiles.json` only once a feature is on, so a profile that never opts in is written exactly as before and no schema step is needed. Today it holds seven: **time rows** (`time_rows`, §6.2) — the date and time in front of every user message the model reads; **notes in the prompt** (`notes_in_prompt`, §6.6) — the profile's notes nearest the conversation's opening; **earlier conversations** (`earlier_chats`, §6.6) — the three conversations before this one, with their addresses when `chat_read` is offered; **follow-ups** (`followups`, §9.3.6) — returns the companion plans and makes when they fall due, with the profile's quiet hours (`quiet_from`, `quiet_until`, 22 to 8) and day's cap (`followups_per_day`, 3), which are on from the start; **notify me** (`notify`, §11.12) — a notification when it writes unasked and the person is not looking; **speak replies** (`speak_replies`, §11.9) — each reply in the open conversation spoken as it lands, in the profile's own voice (`Profile.voices`) where it has one; **messenger bridge** (`bridge`, §11.13) — the profile reachable from Telegram through a bot of its own, while the app runs.

**Forking a companion** ([docs/research/companion-platform.md](docs/research/companion-platform.md) C8 (a)): the experiment the application's name promises — the same memories handed to two models, and the two selves read as they diverge (with the self-model's history, [§17.9](#179-the-self-models-history)). `/profile fork [name]` copies the open chat's profile: every setting (the system message, the greeting, the tools, the companion switches, the names, the scaffold language) under a new id and the given name, by default the profile's own with "— fork"; and, in one savepoint of `data.db`, its whole memory — the notes with their vectors, links, supersession scars and knowledge-base citations, the knowledge base's sources and chunks with their vectors, the self-model and every version of it, the language-model history. Not the chats, and so not what belongs to a chat — its follow-ups, its attachments' indexes. Notes and chunks get new ids, every reference remapped; a vector is copied rather than recomputed, keeping the embedding generation it was made under, and a knowledge base awaiting a re-embed passes the mark on. The profile is written first and taken back if the copy fails, so a fork is whole or not there. The fork records where it came from — `Profile.forked_from`: the parent's id, its name then, when, and the self-model version they share up to — which `profiles.json` holds only for a fork, so no schema step is needed; the `F3` history draws a line there, above the versions the two share, and `mindfork stats --self-model` carries it. The answer says what came along: the notes, the knowledge-base sources, the self-model's versions. Live **GO**: a conversation with the fork knew what the parent's self-model knew of the person — Gemma 4 31B 3/3, Qwen 3.8 27B 2/2.

**Character cards** ([docs/research/companion-platform.md](docs/research/companion-platform.md) C6, the owner's F7 (a)): `mindfork import <file>` reads the community's persona format as well as its own, told apart by the bytes rather than the name — JSON in any edition (V1's flat fields with Pygmalion's spellings, `chara_card_v2`, `chara_card_v3` and a later `chara_card_v*` read as V3), a PNG carrying the card base64-encoded in a `tEXt`, `zTXt` or `iTXt` chunk (`ccv3` preferred over `chara`, the V2 copy read when the V3 one does not parse; only the chunks' framing is walked — the image is never decoded), and a CHARX zip's `card.json` (its assets are not opened). A companion archive or a backup handed to it is refused with its own command named. A card is untrusted text that becomes the persona, so nothing in it is run, rendered or fetched, and the CLI **shows** what the profile will be before saving it — the system message whole, the creator's notes (never sent to the model), and what had no exact home — and asks; where there is no terminal to ask on, `--yes` is required. An import is always a **new** profile, never an overwrite, and holds the single-instance lock (the neutral import's too: both write `profiles.json`, which a running app would write over). The mapping: the card's name → the profile's name, its nickname or name → the assistant's role name (the person's stays empty); one system message in SillyTavern's order — the card's `system_prompt` with `{{original}}` standing for our own opening line, or that line (*"You are {{char}}. Write {{char}}'s replies…"*), the description, the personality, the scenario, the lorebook's always-on entries (`constant`, or an `@@activate` decorator; disabled ones dropped), the example dialogue, and the card's `post_history_instructions` last, labelled, since nothing is placed after the conversation (F11 (a)); the keyed lorebook entries are counted and left out (F7 (a)). The **example dialogue** is a labelled block of `<example>` exchanges said to have never happened — never real turns — and its other side is a nameless visitor rather than `{{user}}`: with the person's name there, what the examples said became the person's past on some models (gpt-oss-120b *"remembered"* an example's cat in 5 runs of 5, and in none with the visitor; research §3.7). `first_mes` → the greeting; `alternate_greetings` → `Profile.alternate_greetings` (written only when there are some, so no schema step), and **`/greeting [N]`** in a chat that holds nothing but its greeting swaps it for the next, or the `N`th — 1 the main one; once the conversation has begun its opening stays. The scaffold language is the card text's (Cyrillic or Latin), `--language` overrides it; the standard tool set, every companion switch off. **The macros** (`features/persona_macros.rs`, case-insensitive): `{{char}}` is the assistant's role name or else the profile's name, `{{user}}` the person's role name or else the profile language's word for a user; `{{// …}}`, `{{comment: …}}` and `{{hidden_key: …}}` are dropped, `{{reverse: …}}` reversed, `{{random: …}}`/`{{pick: …}}`/`{{roll: N}}` drawn; an unknown macro is left as written. A persona's are substituted **when a request is built** — a turn's, and the reflection's, the consolidation's and the self-model's "sleep" that read the persona — the names as the profile has them now, so a rename applies to every chat as the feed's role names do, and the random ones drawn from the chat's own id, the same on every turn, so the prompt's prefix holds (§6.6) — and only in the persona, never in an attached file or a summary. A greeting's are substituted once, when it is placed: it is a message of the conversation. A persona without `{{` is sent byte for byte as before.

**Role names** (`Profile.character_names`, settings → "Profiles" → the "Persona" group): what the interlocutors are called in this profile's chats — the feed's headers (in caps: `GAIA` instead of `YOU`) and the labels of the `F5` conversation export (`Gaia:` instead of `User:`). Both fields are **empty by default** — then each surface uses the interface language's own label, so the chat follows axis B until the user overrides it. The names are resolved at render time from the profile (see the exception above), so they can be changed at any point, including for old chats. Whitespace-only counts as unset. Legacy seed values (the pre-i18n Russian placeholders, and the `You`/`Assistant` they were migrated to) were never displayed and are cleared once at startup so the labels don't get stuck in a foreign language.

**Scaffold language** (`Profile.language: Lang`, i18n Tier 1, [docs/history/i18n.md](docs/history/i18n.md)): the language of background-task prompts, the "self-model" scaffold, and tool results — text that the **model** reads (axis A). This is **not** the language the model answers in (that's set by the system message) and **not** the interface language (axis B, separate). Chosen before the first conversation and then **locked** as soon as the profile has data: visible chats with **conversation content** (messages, deleted-exchange tombstones or a compaction summary — `Chat::is_pristine`), a non-empty self-model, or notes — so that the entire profile's memory stays in one language; the gate is authoritatively checked by the orchestrator (`profile_has_data`), and the UI renders the "Scaffold language" field as locked. A **pristine** chat — the first-launch default one included — binds nothing: everything language-bearing it carries is a re-derivable localized default, so a fresh install's language stays editable. A switch re-derives the untouched defaults — a profile name/system message still byte-equal to the old locale's `defaults.*` (`reseed_language_defaults`), and every pristine chat's default title plus its role-name copies, as if created now (`rederive_pristine_chats`) — its system-message copy follows the profile's by the editing rule above, when it still holds the old text; user-edited text never matches the old default byte-for-byte and is left alone, and a manually renamed title is kept. Resolution — `profile.language` at request time; scaffold text is fetched through `shared/i18n` from the built-in `locales/<lang>.json` bundle, with external `data/locales/*.json` layered on top at startup (Tier 3 — overriding built-in text and adding new languages with no rebuild, [docs/history/i18n-external-locales.md](docs/history/i18n-external-locales.md)). Tiers 1–2 translated the hot core and all 35 tools; `Lang` is `Ru`/`En`/`Ext(code)`.

---

## 11. TUI: interface and interaction

### 11.1. Screens and navigation

The interface needs a terminal to draw on. `mindfork` and `mindfork demo` — and
`mindfork keys`, which reads a terminal's keys (§11.5) — check that stdout is one
**before anything touches the disk**, and otherwise print one localized line
(`cli.tui.no_terminal`; `cli.keys.no_terminal` for `keys`) and exit with code 2 — the code of a wrong
invocation. Only stdout is asked: keys never come from stdin, since crossterm
opens the console itself (`CONIN$` on Windows, `/dev/tty` on unix), so a piped
stdin is a launch that works. Before the check, such a launch entered the
alternate screen, wrote escape codes into the redirected output and waited for
keys forever
([docs/research/public-release-readiness.md](docs/research/public-release-readiness.md) §3.1).
A **second** instance is refused the same way and with the same code — it used to
exit 0, which told whatever started it that the app had run and finished. And when
a refusal is printed into a console this process owns **alone**
(`GetConsoleProcessList` = 1, which is what a double-click from Explorer gives —
measured in [docs/research/robustness-and-defaults.md](docs/research/robustness-and-defaults.md) §2.2),
the app waits for Enter before exiting, because Windows destroys that window with
the process and the message would never be read. Started from a shell, or with
output redirected, it waits for nothing.

Two main screens + overlays (modals):

```
┌──────────────────────────── Chat screen ─────────────────────────────┐
│ ▸ chat list (overlay, Esc)                Title: <chat> · <profile>   │
├──────────────────────────────────────────────────────────────────────┤
│  Message feed (markdown, scroll)                                      │
│   • role/name; ▸ collapsed "thoughts" block; ▸ collapsed tool-call block │
│   • "assistant is using a tool…" indicator                            │
├─────────────────────────────────────── tokens: N (reasoning · cache) ┤
│  Input box (our own multiline widget, spellcheck)                     │
├──────────────────────────────────────────────────────────────────────┤
│ status: server state · generation · key hints                         │
└──────────────────────────────────────────────────────────────────────┘
```

- **Settings screen** — a separate screen (via `Ctrl+P`/a button) with sections (see [11.6](#116-the-settings-screen)).
- **The message-level search screen** — a separate screen opened from the chat list's content mode (`Ctrl+G`): the messages matching the query, with `Enter` jumping the feed onto one and highlighting the query inside it; `Esc` from that chat comes back to the results (see [11.2.1](#1121-the-message-level-search-screen)).
- **The "self-model" screen** — a separate screen (`F3`) for viewing and editing the agent's self-model (see [17.7](#177-ui--the-self-model-screen-f3)).
- **The tasks screen** — a separate screen (`F7`, `/tasks`): every sub-agent and dialogue run across every chat, running with its position or landed with its outcome, and the app's own background work (see [11.10](#1110-the-tasks-screen-f7)).
- **The notes screen** — a separate screen (`/notes`): the assistant's notes about the person, readable, searchable and editable, and which of them — and which observations — this conversation's prompt carries (see [11.11](#1111-the-notes-screen-notes)).
- **Overlays**: the chat list, profile picker when creating a chat, confirmations, the spellcheck-suggestion popup, key-binding help (`F1`), the server startup log.
- **Token counter** at the right corner of the feed's bottom border ([11.3](#113-the-message-feed);
  in the status bar's pill only where a short window takes that border away,
  [11.1.1](#1111-small-windows)): the total "conversation (prompt) + response" count,
  updates live during generation and is visible right from the start (not "starting from one").
  There's a dual source: a live approximation from the number of streamed deltas + an exact
  number from the server's `usage` block (requested via `stream_options.include_usage`; arrives
  at the end of the turn). Until the exact number arrives, the conversation is shown as a client
  **estimate** (the "UTF-8 bytes / 4" heuristic over the system message, the messages and the tool schemas as the wire sends them — a fresh chat reads about 4600, not 85, until the server says 4358; [docs/research/roll-usage-calibration.md](docs/research/roll-usage-calibration.md) §3.1), marked with `~`; the exact `prompt_tokens`
  replaces it. The response counter accumulates across agentic-loop rounds. An external server
  without `usage` support keeps the estimate + the approximation (graceful degradation).
  Gemini sends `usage` on **every chunk**, each a running total of the reply so far: each one
  replaces the round's count — the deltas after it add to it until the next — and never
  corrects it twice, so the figure climbs and ends on the server's. The response counts its
  thoughts on every wire, as the `(reasoning N)` note says it does: Gemini's
  `candidatesTokenCount` leaves them out, and its client adds `thoughtsTokenCount` back.
  A protocol detail this depends on: llama.cpp sends the `usage` chunk **after** the one
  carrying `finish_reason` (`choices` empty, then `[DONE]`), so the client holds the reason
  until the stream's own terminator instead of ending on it — otherwise the exact numbers are
  discarded on every turn and the `~` estimate never goes away. History compression ([6.7](#67-history-compression-rolling-summary))
  reads the same exact figure, and reads nothing else. That figure is the **whole** prompt on every
  wire, the part the provider read from its cache included — Anthropic alone reports that part apart
  from `input_tokens`, and its client adds it back.
  **The cache share** ([docs/research/cached-tokens.md](docs/research/cached-tokens.md)): where the
  provider reports its prompt cache — OpenAI `input_tokens_details.cached_tokens`, the
  OpenAI-compatible `prompt_tokens_details.cached_tokens` (llama.cpp's older `timings.cache_n`;
  DeepSeek's API sends it beside its own `prompt_cache_hit_tokens`, equal),
  Gemini `cachedContentTokenCount`, Anthropic `cache_read_input_tokens` — the counter adds the
  cached share of the conversation in one parenthesis with the thoughts: `(reasoning 120 · cache
  99%)`. Rounded **down**, so one missed token never reads `100%`; shown at `0%` too, since a miss
  is what the figure is for — Gemini leaves a zero out of its reply, and the absent key reads as
  `0`; absent where the server reports nothing. It describes the same request as the conversation
  number — on a tool turn the latest round — arrives and is cleared with it, and a sub-agent's
  figure, like its prompt size, stays off the bar. Each round's prompt, cached and written
  figures go to the log, where a prefix broken on a turn's first round shows even when its later
  rounds read the cache — one `round usage` line per request, of kind `turn`, and of `title`,
  `roll`, `impersonation`, `summary` or `background` for the muted requests the bar does not
  describe (a broken prefix on a roll is the costliest miss there is). The write figure stays in
  the log, off the bar (vLLM's `created_cache_tokens` read as one). Nothing of it is stored.
  **Either note can be turned off** — `interface.show_reasoning_tokens` and
  `interface.show_cache_share` (Settings → Interface → Appearance, both **on** by default,
  [11.6](#116-the-settings-screen)); the total is shown either way, and counts the reasoning
  tokens whether or not they are noted.
- **Server state** in the status bar — compact **chips** (a glyph + a label) per
  server, since there can be several (chat / embeddings / impersonation). The glyph
  encodes the status: `●` ready (green), `◐` connecting (amber), `✕` no connection /
  not configured (red/amber). **The chat server is always shown** and, on a
  disconnect, carries the reason text (`✕ chat: no connection: <why>`) — it blocks
  generation. **Embeddings and impersonation** are separate `emb`/`imp` chips shown
  **only when configured** (`NotConfigured`, incl. impersonation in `shared` mode →
  the chip is hidden), with no reason text (compact; details are in the logs/settings).
  A snapshot of all statuses (`ServerStatuses`) is emitted by the orchestrator
  (`AppEvent::ServerStatus`) on any change to any of them. **All three servers are
  monitored alike**: a configured one starts at `Connecting`, and a background
  `/health` probe resolves it to `Ready`/`Disconnected` (the cloud has nothing to
  load → `Ready` at once, no monitor — except the OpenRouter gateway, where each
  of the three is `Connecting` until the key was judged,
  [3.4](#34-managing-the-server-lifecycle)). The embeddings probe doesn't make RAG eager —
  it's a `/health` GET, the embedder itself is still touched only on a real call
  (ADR 0002) — and it gates nothing: it exists so a configured-but-unreachable
  embedding server can't report itself ready (before it, the status came from the
  settings alone and the failure surfaced only on the first `rag_search`).
- **The status keeps up to date**, rather than describing the moment the server was
  configured: the monitor re-checks every 60 s while healthy and every 5 s while
  down, flips to unavailable only after 3 consecutive failures (one success
  restores it), and publishes only on a change. A **managed** child that dies is
  reported at once from its exit signal and relaunched under a crash-loop budget
  (≤3 per 5 min) — a death before the probe's first verdict is reported once, not
  again by the monitor that follows (the second report used to kill the relaunched
  server and spend a second slot), and a launch refused before anything started (a
  missing model file, a port another program holds) is not retried until the
  settings change; external/cloud servers are never relaunched by us — their
  monitor simply picks the recovery up. This also means a server started *after*
  the app now becomes usable on its own: previously the chat gate kept generation
  blocked until a restart or a settings edit. See
  docs/server-health-monitoring.md.
- **Hotkey hints** in the status bar are fixed except one: **`Esc` means "go back"**,
  and where back is depends on how the chat was reached, so its label follows the key
  — the chat list normally, the search results when the chat was opened from a hit
  ([§11.2.1](#1121-the-message-level-search-screen)). The bar is the only place on
  screen that answers this, so a label still saying "chats" would be the old answer in
  exactly the flow that needs the new one. It is **derived** from the navigation state
  once per frame rather than mirrored into a flag, which makes the hint true of every
  frame by construction. **A running turn outranks all of it**: mid-turn `Esc` goes
  nowhere — it cancels the generation first — so the label says *cancel* and hands the
  navigation target back the moment the turn ends. Two surfaces answer for the key
  while a turn runs (the input box's title reads "generation… `Esc` cancel", and the
  `F1` row says both), and the bar spent every turn contradicting them; the same word
  is now used on all of them. That half is read from the same per-frame snapshot as the
  generation indicator rather than from a fourth navigation target — the back-stack the
  rest is derived from knows nothing about turns — and what the label mirrors is the
  **key's own precedence**: cancel first, then back. The wording is constrained by the
  grid: the hints are laid out in right-aligned columns whose width comes from the
  longest cell, so a label a few characters longer can cost a hint (the corner block
  sheds rather than grows — see the layout bullet below). Hence a short **directional**
  label ("to search"), which also can't be misread as "`Esc` opens search"; and hence
  "cancel", the shortest word that says what a running turn's `Esc` does.
- **The bar's own layout** keeps the hints in one place: the indicators (server
  chips, generation, the quiet background/speech/attachment chips — and the token
  counter, in a window with no feed border) sit on the left of the **top** row, and the hint grid is right-aligned
  **beside them** — a corner block at most **two rows** deep, columns lined up
  vertically, an incomplete bottom row landing under the columns above. The
  block never moves below the indicators and never grows deeper: when the
  indicators leave it too little width — mid-turn the line carries a generation
  indicator and the attachment chips — it
  **sheds hints** instead, least important first (`F1` last: it opens the full
  per-screen list every hidden hint is still on; `Esc` next-to-last — its label
  carries navigation state), and shows them again once the turn's chips leave the
  line. Both earlier arrangements are gone deliberately: the one-hint-per-line
  column beside a busy pill, and the grid on a full-width line **below** the
  indicators — which planted keycaps right under the text and, the indicators
  swelling and shrinking at every turn boundary, teleported the hints between
  two shapes (user's decision, 2026-08-30). The consequence worth stating,
  because it is what the rule is for: **the bar is never taller than two rows,
  and the hints always read as one corner block** — a fuller status line costs
  hints, not rows. In the degenerate case where not even `F1` fits beside the
  indicators, it alone takes the second row, where the bar has one.
- **A chip that comes and goes does not change the bar's height** (user's
  decision, 2026-11-16). The height is the one the bar **at rest** needs
  (`StatusModel::at_rest`): its server chips and the chips that stand until
  the user changes something — attached files, staged images, a transcript's
  read-only mark. The chips that come and go by themselves — a turn's
  generation chip and the `Esc` label it moves, the background work, the
  speech, a copy's outcome (and the token counter, where the pill carries it)
  — are fitted into those rows, shedding hints by the rule above. Before, the
  height followed the line: where the hints just fit beside a quiet pill in one
  row, a copy's `copied` took the bar to a second row for four seconds, and the
  input box and the whole feed moved a row up and back down — twice per copy,
  at both ends of every turn, and with no key pressed at all when background
  work began. The owner read it as having pressed something wrong. The cost is a
  hint or two hidden while such a chip stands — `Ctrl+N` first, all of them on
  `F1`; and where the bar at rest has one row, a pill so full that not even `F1`
  fits beside it shows no hint until it empties. The rule that took the hints'
  second arrangement away (above) applied to the height, which was the
  geometry still following the content.
- **Every screen's hint row is the same block.** The chat bar's geometry — cells
  filled row-by-row, columns lined up vertically, an incomplete bottom row
  right-aligned **under the columns above**, the block hugging the right edge —
  is one implementation (`shared::ui::render_hint_grid`), and the chat list, the
  settings screen, the self-model screen (`F3`), the changes screen (`F4`), the
  tasks screen (`F7`) and the message-search screen all draw their footers with it. The chat bar
  caps its depth at two rows and sheds: it shares a row with indicators that
  swell at every turn boundary. A full-screen panel's footer has the whole
  width and no competitor, so **a screen's footer wraps before it hides a
  key** (user's decision, 2026-08-31) — up to **a third of the window**, and
  past that it sheds too, keeping `F1` first and `Esc` next
  ([11.1.1](#1111-small-windows); user's decision, 2026-09-30). Before this the
  grid existed twice and the four screens drawing it the second way were
  left-aligned and ragged at the right edge — the arrangement the bar itself had
  already rejected, for the reason it rejected it: a left-aligned block competes
  with whatever sits to its left.
- **A hint names a key that does something *here*.** The rule
  [§11.2](#112-the-chat-list-an-overlay) states — an advertised key that is a
  no-op is worse than a missing hint — applies to every screen, against the
  **current** selection and focus, not just to the chat list. Each footer is
  built from the same state its key handler dispatches on, in the same frame, so
  the two cannot disagree: `F3` offers `Enter` only on a row that opens an
  editor (an observation is deleted, never edited) and `Space` only on a goal;
  `F4` words `↑↓` for the focused pane and offers `R` only on a file that has
  bytes to put back; the settings screen offers `←→` on a choice, `Space` on a
  toggle and `Del` where a reset would change something; `Enter` goes away where
  there is nothing selected to open. Hiding is safe because **`F1` lists every
  key of every screen** regardless ([§11.7](#117-keybindings-preliminary)) — it
  is the same reason the chat bar sheds `F1` last — and `F1` is now itself among
  the hints on every screen. The cost, accepted deliberately: a footer reflows
  as the selection moves, and can gain or lose a row with it; the alternative,
  dimming an inapplicable hint, would add a third keycap style and contradict
  the rule.

#### 11.1.1. Small windows

**A frame is drawn whole or not at all.** Every layer — a screen, a popup over
it, the help dialog — has a smallest window it is drawn in, and a window below
the minimum of what is in front gets one centred notice instead of a frame with
parts missing: *Window too small*, the size the window has and the size it
needs (`45×6 — needs 46×12`), and the keys that work. What was drawn there
before was nobody's design — an input box with no row of text and its prompt
standing on the status bar, a cursor below the last row of the terminal, a
panel that was a border around nothing
([docs/research/small-terminal.md](docs/research/small-terminal.md) §1). No
size panics, 0×0 included, which is a size real hosts report.

- **The minimums.** The chat — 20×3: a row of the conversation, the `❯` row,
  and a row between them for the banner or a second row of either; twenty
  columns are where wrapped text stops being a word a row. Above three rows
  the chat is drawn with as much of its chrome as the rows allow (the ladder
  below). The chat list — 24×7; the settings — 46×12, the width being the
  layout's own arithmetic (the menu's 24 columns, the 20 the fields are never
  laid out below, the border); the self-model, the message search and the
  tasks — 30×8; the changes — 40×8. A popup raises its screen's minimum to its
  own: a list to its key legend whole on the border, the emoji picker to its
  whole grid (a cell cut off at the edge can still be selected, unseen), the
  help dialog to its legend over eight rows, a question to the rows its text
  wraps into at the window's width.
- **A minimum depends on the window and on which layers are open, never on
  what they hold.** The chat's three rows are a constant, not the sum of what
  this frame happens to show: a minimum that followed the banner or the status
  bar's second row would put the notice up and take it down as they came and
  went. The notice appears with a resize or with a key that opens something —
  the emoji picker in a 40-column window — and with nothing else.
- **The chat sheds its chrome one piece at a time** (`ChatChrome::at`,
  `screens/chat/render.rs`). Nothing changes from eleven rows up. Below that,
  each step gives up the piece that says the least, so that **the feed keeps
  four rows of the conversation for as long as there is chrome left to give**:

  | window rows | status bar | input box | feed |
  |---|---|---|---|
  | 11 and up | up to two rows | bordered | bordered |
  | 10 | one row | bordered | bordered |
  | 8–9 | one row | a bare `❯` row | bordered |
  | 6–7 | one row | a bare `❯` row | bare |
  | 3–5 | none | a bare `❯` row | bare |

  The status row outlives both borders because its one row carries the
  engine's state and the turn's, where a border's two rows carry a title
  ([docs/research/small-terminal.md](docs/research/small-terminal.md) §5,
  F1(b)). The shape is a function of the window's rows and nothing else — not
  of the draft, the pill or the banner — so it changes when the user drags
  the window's edge and at no other time. The reported 57×5 is four rows of
  the conversation over `❯` and the text being typed.
- **A bare widget.** A bare input box is its rows of text behind the `❯`
  prompt: no border, no title, no scrollbar, and a draft of several rows
  takes at most a third of the window (half, with a border). What the title
  said is given up or moves: the idle key hint and *generating… Esc cancel*
  are given up (`F1` has the keys; the status bar says *generating* while it
  has a row); the in-feed search's counter becomes a **tag** at the right end
  of the row — `3/12`, `0/0` — with its columns taken off every row so the
  text wraps the same on each; the monochrome mode's *command* word is the
  tag too, colour being what says it elsewhere. A bare feed is rows of the
  conversation wrapped to the window's full width, with no title, no
  scrollbar — and it ends on the last line of text, not on the padding row
  under it, so a four-row feed shows four rows of the conversation. The token
  counter its border carried moves into the status bar's pill, which still has
  its row at six and seven rows; below six there is no row for it. A bare
  impersonation preview is the same shape as the bare box, its spinner in the
  prompt column.
- **The status bar within its rows, and the pill within the row.** The bar
  is laid out within the rows the ladder allows: within one row the corner
  block is one row deep and sheds to it, and the `F1`-alone row below the
  pill does not exist. The pill itself is fitted to the row's width **at
  every height**: a chip that would cross the edge is left out with every
  chip behind it, whole — the pill used to be clipped at the edge with no
  mark, and the chip that fell off was the token counter, cut mid-number —
  except the first, the chat server's, which is cut with a mark so that a row
  of any width says what the server is doing. A prefix, so that within a turn
  chips leave one by one from the tail and none jumps left; the room a shed
  chip leaves is a corner again, which `F1` takes.
- **The keys under the notice.** A key pressed at a screen that is not on the
  terminal would be an answer to something nobody read: `Enter` would run a
  tool call, a typed line would be sent. So the batch is read for what the
  notice names and the rest is dropped. `Ctrl+Q`/`F10` always quit. **`Esc`
  reaches the layer in front, while there is one** — the help, a popup, a
  screen over the chat: it is the key that closes, declines or goes back, never
  the one that confirms or sends, and without it a picker opened in a window
  the chat fits and the picker does not could be left only by resizing or by
  quitting. One `Esc` a batch — a second would act on what the first
  uncovered, before a frame of it was drawn. In a window too small for the chat
  itself there is nothing to leave, and only quit works: `Esc` there would
  cancel a running turn unseen. The notice's last line says which of the two
  it is.
- **A question is asked whole or not at all.** A modal question — the tool
  confirmation ([9.8](#98-confirmation-for-dangerous-tool-calls)), a
  destructive key's, a revert's — is a box as tall as its wrapped text, with
  the keys that answer it on its bottom border while the border holds them and
  as the last lines of its body when it does not. A border title longer than
  the border is cut at the corner with no mark, and the tool confirmation's
  legend is 57 columns in `en` and 69 in `ru`: in any window narrower than
  that the key that runs the call was off the screen. A window that cannot
  hold the box is one the question is not asked in — the notice, and `Esc` to
  decline.
- **A border title is fitted, never cut at the corner.** ratatui cuts a title
  longer than its border with no mark, and an editor in a narrow window read
  `edit · Enter ok · Esc cance`; the in-feed search's counter lost everything
  after its number. A title that does not fit keeps whole parts
  (`shared::ui::fit_title`): the part naming `Esc` first, then the parts in
  their order while the title fits; the first part — what the box is, a
  counter, an error — is cut with a mark rather than left out. So a settings
  editor at 46 columns reads `edit · Esc cancel`. Every input box's border
  (the chat's, the editors', the search fields'), the impersonation preview's
  and the help dialog's title.
- **A panel's two titles never overwrite each other.** The message search's
  and the changes screen's right-hand title (a count, a summary) was drawn
  over the left one in a narrow window. The two are fitted like the feed's
  header ([11.3](#113-the-feed)): the left title is owed half the row, the
  right one is shown whole, by its parts from the end (`files: 2`), or not at
  all (`shared::ui::titled_panel`, the chat list's too).
- **The help dialog's tab strip keeps the active tab whole.** The whole strip
  needs the dialog's 76 columns; in a narrower window its last tabs used to be
  cut at the edge, the active
  one too once `Tab` reached them. Narrower, it shows a run of whole tabs with
  the active one in it and `…` on each side that hides some — the leftmost
  such run, so moving through the tabs on screen moves nothing.
- **A popup is never narrower than its key legend.** The profile picker and the
  `chat://` picker were a share of the window with a floor below their
  legends: the profile picker's was cut in every window under 82 columns, the
  `chat://` picker's under 70 in `ru`.
- **The chat's rows are arithmetic** (`screens/chat/render.rs::chat_areas`),
  not the layout solver's: the solver, handed rows that did not add up,
  shortened whichever it liked — the input box lost its row of text while the
  status bar kept two rows of hints. The input box is what is cut back, to
  what the feed's minimum (its border, when it has one, and a row of the
  conversation), the banner and the status bar leave; at the chat's minimum
  that is its one row.
- **A widget draws inside its rectangle.** An input box with no cell for text
  draws its border and nothing else — no prompt on the row under it, no cursor
  there. The cursor of a frame is inside the frame or hidden; under a popup
  that takes the keys, the tool confirmation included, the box is not where the
  cursor is — and under the help dialog, which the runtime draws over every
  screen and every sub-mode, the frame has no cursor at all
  (`app/runtime::present`): the box under it used to keep its cursor blinking
  through the dialog.
- **A screen's footer takes a third of the window at most**
  (`shared::ui::footer_rows`), and never a row the panel above needs: at a
  screen's minimum window it is the one row the minimum was counted with.
  Within that it wraps as before; past it, it **sheds** — `F1` is kept first,
  because it opens the full list of every key the footer hides (the reason
  the chat bar sheds it last), then `Esc`, the way back every screen has,
  then the screen's own hints in the order it lists them, each kept while the
  grid still fits (`shared::ui::footer_keep_order`, `keep_hints` — the chat
  bar's shedding and the footers' are one function). What is kept stays in
  the screen's order. A legend that wrapped without end took 13 rows of a
  57×14 window in `ru` and left the chat list above it one chat; it takes
  four now and the list shows five. At 80×24 nothing changes: seven rows are
  inside a third. The share is a function of the window and the screen, not
  of the hints, so it does not move with the selection — only what fills it
  does.
- **The gate** (`app/runtime/small_window_tests.rs`) draws twenty-one states —
  every screen, every popup of the chat — at 493 window sizes from 0×0 up, in
  every built-in language, through the function the loop draws with; each
  frame is the notice or the screen whole — for the chat, whole as the ladder
  has it at that height; for a panel, what it is for on screen and a footer
  within a third of the window with `F1` in it — with the cursor inside it or
  hidden. On a real console: `tools/console_probe.py --scenario small-window`.

### 11.2. The chat list (an overlay)

A direct requirement from the task:

- Invoked with the **`Esc`** key (the same key closes the overlay — toggling "list ↔ chat"). Quitting the application — `Ctrl+Q`/`F10` (including from this overlay).
- **A search field with two scopes**, toggled by **`Ctrl+F`** (the active one is shown as
  `search: titles` / `search: content`). **Titles** is the default and the historical
  behaviour — a substring match on the title, filtered locally. **Content** is a full-text
  search over the **text of the chats' messages** ("thoughts" and tool calls are
  deliberately out of scope: they would match on words the user never wrote). Content mode
  **filters** — the list keeps the chats with at least one matching message, and the sort
  mode below still orders them; stage 1 deliberately does *not* rank, because the trigram
  index's `bm25` is weak, and ranking becomes a real question only once hits are individual
  messages. The title substring filter is **not** additionally applied in this mode: the
  query has already been answered by the index, and re-applying it to the title would hide
  the very chats the search just found.
- **How a content query matches**: by **substring**, like the title filter users are
  already trained on — which also sidesteps Russian morphology, for which FTS5 has no
  stemmer. The query is turned into a **literal** match by the orchestrator, so ordinary
  text searches for itself instead of erroring (`C++`, `cost-benefit` and `AND` are all
  invalid FTS5 syntax when passed raw); several words mean "all of them, in the same
  message"; and tokens shorter than 3 characters cannot match under a trigram index, so
  they are dropped — a query with nothing left shows the unfiltered list, exactly like an
  empty one. The index itself is a separate, disposable `cache.db`
  ([§5.2](#52-data-storage)). See
  [docs/research/chat-content-search.md](docs/research/chat-content-search.md)
  and [docs/history/chat-search-stage2.md](docs/history/chat-search-stage2.md).
- **From "which chats" to "where exactly"** (content mode only, since in title mode
  the query is a title substring and there is nothing to search message text for):
  **`Ctrl+G`** opens the message-level results screen ([§11.2.1](#1121-the-message-level-search-screen)),
  and **`Enter` opens the selected chat at its first matching message** instead of at
  the tail — the user asked where this text is, so landing on it beats landing at the
  end of the conversation. Which message that is can only be answered by the
  orchestrator (it owns both the index and the chat, so only it can order the matches
  by real chat position), so the list hands over the chat and the raw query
  (`AppCommand::OpenChatAtFirstMatch`); a chat whose match can't be resolved simply
  opens at the tail, exactly like a plain switch. Title mode keeps the historical
  plain switch, and the `Ctrl+G` hint is shown only in content mode — an advertised
  key that is a no-op is worse than a missing hint.
- **With *Search in parked branches* on** ([§11.2.1](#1121-the-message-level-search-screen)),
  content mode also keeps a chat matched only in one of its parked branches. `Enter`
  on it has no message of the line to land on, so the chat opens where the first such
  branch leaves the line, with the note a hit in a branch gets — and nothing is
  switched: the list picks a chat, not a branch.
- **Two sort modes**: by creation date and by last-modified date (toggled with a key; the active mode is indicated).
- **List navigation**: `↑`/`↓` — one row, `PageUp`/`PageDown` — one page (a fixed step, since the list height is only known at render time), `Home`/`End` — to the first/last chat.
  **The window follows the selection, it is not dragged by it**: the selection
  moves inside the visible rows until it reaches the top or the bottom one, and
  only then does the list scroll — symmetrically in both directions. This is a
  property of the *state*, not of the drawing: the scroll offset is kept between
  frames, because a `ListState` rebuilt per frame makes ratatui recompute the
  offset around the selection each time, which pinned the selection to an edge
  row and scrolled the list on every `↑`. The rule belongs to **every** list in
  the interface — this one, the settings screen's two panes and its search, and
  the profile / reference / suggestion popups — and has one implementation,
  `shared::ui::ListScroll`, which is the only place a `ListState` is built.
- **The chat you asked for arrives in one frame.** Opening a chat is a round
  trip — the list says which one, the orchestrator (the owner of the chats)
  answers with `ChatActivated` — and the interface applies that answer a tick
  after the key. A list that closed on the key therefore showed the **previous**
  conversation for that tick: a whole repainted frame of the wrong chat before
  the right one. So the list **stays in front until the chat it asked for is on
  the chat screen** — for `Enter` (a plain switch and the first-match opening
  alike), `Ctrl+N` and `Ctrl+D` — and the same holds for the two other screens a
  chat is opened from: a hit on the results screen
  ([§11.2.1](#1121-the-message-level-search-screen)) and a run or its parent on
  the tasks screen ([§11.10](#1110-the-tasks-screen-f7)), which become the way
  back at the moment they give way, not before. An existing chat is waited for
  **by id**, so an unrelated activation in the meantime (the active chat
  deleted, a background landing) closes nothing; a created one has no id yet,
  so the next activation is taken to be it. The wait is never a trap: the chat
  **already open** is not waited for at all (a switch to it is a no-op the
  orchestrator does not answer — the list closes on the key, as it always did),
  a refusal (`Ctrl+D` on a transcript, a failed save) ends it and is reported
  **in the list**, which is still in front, and any further key ends it too — an
  answer that never comes leaves a list that is simply open.
- **Renaming** a chat in place (`F2`) — in a **single-line `InputBox`**
  (`set_single_line`, see [11.5](#115-input-and-editing-spellcheck)/[11.6](#116-the-settings-screen)),
  which gives spellcheck (error underlining), word-wise navigation/deletion
  (`Ctrl+←/→`, `Ctrl+Backspace/Delete`, or `Alt` for `Ctrl`), `Ctrl+Home/End`, clear/restore (`Ctrl+K`),
  clipboard paste, and horizontal scrolling of a long title. The spellchecker lives in
  the chat screen; `app` lends it to the list screen for highlighting.
- **A title is bounded by the surface that draws it, not in storage** (the
  user's decision of 2026-09-06). `shared::title::sanitize_title` — the one
  normalizer behind `F2`, `/rename`, the model-written title and the migration
  step that names a synthesized transcript — collapses whitespace, trims, and
  rejects an empty result, and **nothing more**: it used to cut at 100
  characters, and a cut made in storage arrives at a screen looking whole,
  which is how a sub-agent run named after the first line of its instruction
  ([§9.3.2](#932-call_subagent)) ended mid-word on a maximized tasks screen
  ([§11.10](#1110-the-tasks-screen-f7)) with half the row still empty. So
  every surface that draws a title in a **fixed row** cuts it to its own
  columns, with the "…" every column cut in this app carries
  (`wrap::truncate_to_width`): the list's rows, the tasks screen's title and
  parent columns, the feed's panel border (where the model/ctx caption keeps
  its corner, [§11.3](#113-the-message-feed)) and the chat-reference picker
  (where the date that tells two same-named conversations apart keeps its
  place). The surfaces that **wrap** — the search screen's group headers
  ([§11.2.1](#1121-the-message-level-search-screen)), a feed note — need
  nothing and lose nothing.
- **A model-written title** (`Ctrl+R` in the list; `/autotitle` in the chat for the
  open conversation — the key is browser-taken, `Ctrl+R` reloads the tab, which is
  what earned the action a typed route, [§11.7](#117-keybindings-preliminary)): the
  model reads a digest of the
  conversation (roles tagged, start+end when long — `features/rename_chat.rs`) and
  answers with a short title in the conversation's language: one single-turn background
  request with no history/tools and reasoning muted (`orchestrator/title.rs`), cleaned
  (`clean_generated_title`) and applied via `ChatRenamed`; failures report into the
  list overlay when it is open, and fall back to a note in the chat feed — the typed
  route's errors must land where the user is. The request is a cold prompt on the chat
  server — its own system over the digest — and its timing is offered to the
  slow-prefill rule of [3.4](#34-managing-the-server-lifecycle) after the title's
  landing, whatever the text made of it ([docs/research/oneshot-samples.md](docs/research/oneshot-samples.md) §3.2).
  **The same task also runs by itself** — `interface.auto_title`
  (the "Interface" section's Behavior group, a tri-state) fires it once per
  conversation: *after the assistant's first reply* (the **default** — the reply is
  what disambiguates a terse opening, so the name is measurably better, and the
  engine is idle by then), *after the user's first message* (the cloud-chat-UI
  timing — the title appears while the reply streams; its request is deliberately
  fired after the reply's own, since on a single-slot `llama-server` it would
  otherwise queue ahead of the answer), or *off*. "First reply" means the first
  **substantive** one: a cancelled or failed first turn defers the title to
  whichever turn actually answers, an existing conversation (which already has
  replies) is never retitled on upgrade, and regenerating the first reply
  re-titles — the name follows what the exchange became. A chat the user renamed
  (`F2` or `/rename <title>`) sets `Chat.renamed_manually` and is never touched;
  the flag is checked again when a result lands, so a rename made while the task
  runs wins. Automatic runs are **quiet** — failures go to the log, the rule for
  background turns — where the requested action reports into the overlay the user is looking
  at ([§6.8](#68-transient-engine-failures-and-what-the-user-is-told)). See
  [docs/history/auto-chat-title.md](docs/history/auto-chat-title.md).
- **The row's message counter counts what the feed draws** (`{n} msg`): user
  messages and assistant replies, one per bubble — an agentic loop's rounds and
  their tool/system rows fold into the reply they belong to, exactly as the
  conversation reads when opened ([§11.3](#113-the-message-feed)). One
  implementation, `entities::chat::visible_message_count`, feeds a chat's card
  and a subagent transcript's alike ([§9.3.2](#932-call_subagent)), and an
  every-prefix equality test beside the feed pins it to the feed's projection.
  The raw row count it replaced included every stored tool result and loop
  round, so a one-exchange chat with a busy tool loop said "34 msg" — a number
  with no referent on any screen.
- **Subagent transcripts are rows of the list, nested under the chat whose
  call made them** ([§9.3.2](#932-call_subagent); docs/research/subagent-chats.md
  §3.7): indented with a `└` in place of the dot, in **call order** under their
  parent (they are the steps of its work, so "newest first" would read them
  backwards), with a muted mark beside the count when the run did not complete
  (*cancelled* / *timed out* / *failed* / *round limit* / *interrupted*).
  **The rows are folded away by default**: like the feed's "thoughts" and tool
  cards ([§11.3](#113-message-feed)), the transcripts are the steps behind an
  answer — detail you ask for. `Ctrl+O` in the list folds/unfolds the selected
  chat's (on a transcript row — its parent's, parking the selection on the
  parent so it never rests on a row the fold hides); `/subagents` typed in the
  chat is the same flip for the open conversation — bare a toggle like the
  key, `expand`/`collapse` setting the state outright — answering which way it
  went and where, since the rows live on another screen. The state is the chat's
  own (`Chat.children_expanded`, additive, default collapsed), saved with the
  draft's debounce and **not** bumping `modified_at`; a collapsed chat shows a
  muted `▸ n` beside its count, so it never reads as a chat without
  transcripts, and the `Ctrl+O` hint appears only on chats that have any, with
  the direction it would take. Opening the list while a fold-hidden transcript
  is the active conversation selects its **parent** rather than the first row.
  The filter rule, in both search scopes: **a row is shown iff it matches; a
  chat is additionally shown — dimmed — when any of its transcripts matches.**
  So a matched transcript never appears without its parent, an unmatched one
  never pads a matched parent, and text found only in the parent shows the
  parent alone. A search **outranks the fold**: the user asked where something
  is, so a matching transcript surfaces under a collapsed parent too — the
  fold hides rows only while nothing is being searched for (an empty query, or
  a content search with no answer yet). Content mode names transcripts from the index by their own ids
  ([§11.2.1](#1121-the-message-level-search-screen)), so the rule is one
  membership test there too — and `Enter` on a transcript row opens it on
  *its* first match, on a chat row on the chat's own (a match inside a
  transcript never drags the parent to a message it does not have). On a
  transcript `Enter` opens it, `F2` renames it,
  `Ctrl+R` has the model title it, `F5` copies it; **`Del` and `Ctrl+D` refuse**
  with a note in the status area naming the way a transcript does go away —
  `Ctrl+E`/`Ctrl+R` of the spawning exchange in the parent, or the parent
  itself — and the hotkey grid does not advertise the two on such a row. The
  orchestrator refuses `DeleteChat`/`CloneChat` for a transcript's id as well,
  whatever route sent them; cloning a **parent** copies its transcripts along
  under fresh ids (two chats answering to one `chat://` prefix would make the
  reference ambiguous). **A subagent that is running right now is a row too**
  ([§9.3.2](#932-call_subagent)): under its parent, marked *running* beside a
  count updated as its rounds file, openable, renameable — a run out in the
  **background** stays such a row after its turn has ended, and one stored
  with no outcome reads *unfinished*. A **chat** whose background run
  finished while it was not the open one is marked *unread* beside its own
  count, its dot in the accent colour, until it is opened
  ([§9.3.2](#932-call_subagent)) — the list is where a result that started no
  turn is announced. On the open transcript of a run that is still out,
  `F6` **stops it** (the same route `/subagents stop` takes) and `Esc` goes
  back to the list without touching it: the run is under no turn, so the
  footer names `F6` while it streams and neither key before or after. **Switching chats
  cancels a running turn** — except between the running turn's chat and that
  transcript, in either direction: looking at the run is not leaving it. Back
  on the parent, its feed holds the rounds the turn has filed so far **and
  the round in progress** — its text, thoughts and tool cards, running or
  answered — and keeps generating into the same bubble; nothing waits for
  the landing.
- **Copying the entire conversation** of the selected chat to the system clipboard (`F5`):
  the overlay only sees a summary, so the text is built by the orchestrator (the owner of `Chat`),
  while writing to the clipboard is a UI-layer concern (`arboard`). Confirmation/error is shown in the
  overlay's status area (success in green, an error in red); the overlay doesn't close.
  **The copy's contents are configurable** (`config.copy`, the "Interface" section): by default —
  only the message text; optionally includes "thoughts" (CoT), tool-call parameters
  (name + arguments), and their results (taken from `Message.tool_calls`).
  Roles are labeled with the chat profile's **custom names** when set (`Gaia:` instead
  of `User:`, §10); otherwise with the interface language's labels.
  **One block per message as the feed draws it**: an assistant reply's rounds — a
  stored message each, an agentic loop's — copy under one label, each round's
  thoughts, text and calls in the order it made them; a `new_bubble` round is a reply
  of its own, as it is drawn. The bubbles are the card's own count
  (`entities::chat::visible_rows`, the rule `visible_message_count` counts).
- **Copying part of a conversation**, from the chat (`/copy first [N]`,
  `/copy last [N]`; [docs/research/block-fold-and-partial-copy.md](docs/research/block-fold-and-partial-copy.md)
  §3.6): the first or last N messages as the feed draws them — the number the card's
  "N msg" counts — one when N is left out, all of them when N is past the end. A
  message that copies empty under `config.copy` (a reply of calls only, with calls
  not copied; a dialogue's note row) is not one of them. The format is the whole
  copy's **without the title**: an excerpt is a quote. N is a number from 1; anything
  else is said in a note, not guessed. The status bar's chip names the count
  (`messages copied: 3`). In a transcript it takes the transcript's messages.
- Virtualization of a long list (only visible rows are rendered).

#### 11.2.1. The message-level search screen

A separate full screen (`screens/search.rs`, `ActiveScreen::Search`), opened from the
chat list's content mode with **`Ctrl+G`** — or straight from the chat by typing
**`/search <text>`** (§11.7), which collapses the three-key journey (`Esc`,
`Ctrl+F`, `Ctrl+G`) into one line and is the only route in a host that keeps
those keys; the sort order is then the chat list's default, there being no open
list to inherit one from. Stage 1 answers *"which chats mention
this?"*; this screen answers *"where exactly, and take me there."*

- **Grouped by chat**, not ranked: a chat header (title + its number of hits), then
  that chat's matching messages **in chat order** (their real position in the
  conversation, which only the orchestrator can resolve); chats **in whatever order
  the chat list is currently showing them**, so its `Tab` sort toggle carries over
  rather than the results quietly using a different one. This sidesteps ranking entirely — the
  trigram index's `bm25` is measurably usable but a weak proxy for relevance —
  and it reads well when one chat holds many hits,
  which is the common case (a common word matched 163 messages across 50 chats on a
  real 171-chat corpus).
- **Subagent transcripts are groups of their own, under their parent's**
  ([§9.3.2](#932-call_subagent); docs/research/subagent-chats.md §3.9). The
  index (`cache.db`, §5.2) marks a transcript's messages with the run's id
  (`messages.sub_id`, `CACHE_SCHEMA` 2 — the file rebuilds itself), indexed
  under the parent's file so the bookkeeping never sees a second level; every
  query that names a conversation then treats a transcript as one —
  `COALESCE(sub_id, chat_id)` is the conversation id in the `Ctrl+F` id set,
  in the tools' scope (§9.11) and in the grouping here. Results are grouped
  by `(chat, transcript)`: the chat's own hits first, then one group per
  matched transcript **in call order** (the list's tree, in the results), its
  header indented with a `└` and no blank line before it. A chat none of
  whose *own* messages match still heads its transcripts' groups — as a
  "0 matches" header navigation steps over — so a transcript is never shown
  orphaned. `Enter` on a transcript's hit opens the **transcript** (read-only,
  §11.3) on that message.
- **Parked branches are groups too, when the person asks for them**
  ([11.7](#117-keybindings-preliminary); docs/research/chat-branches.md §10.3).
  A setting of the app, **off by default** — *Search in parked branches*
  (`interface.search_parked_branches`; Settings → Interface → Behavior): with it
  on, the search by content also finds the messages of a chat's parked branches —
  what followed a message the person forked at, the replies they had regenerated,
  the exchanges they took back. It is the app's and not a profile's: the search it
  widens crosses the profiles' chats, as the list does. It is the person's search
  only — what the assistant may find in a branch is a switch among a profile's
  tools ([9.17](#917-parked-branches-branch_read-and-branch_search)).
  - **The index holds the parked messages whatever the setting says**, in tables
    of their own ([§5.2](#52-data-storage)), so the switch acts at once, both
    ways. A row knows its chat and its message, not its place in the tree: which
    branch a message is in, that branch's address and its place in `/branch`'s
    order are resolved by the orchestrator from the chat it holds, as a hit's
    position in its conversation is.
  - **A branch's hits are a group under the chat's**, after the chat's own hits
    and its transcripts', in the order `/branch` lists the branches: the header
    branched with `└` and reading `branch 6/1 · a regenerated reply · 2026-11-18`
    — the address `/branch` and the assistant's tools use (`5/1 > 7/1` for a
    branch inside another, `0/1` for a detached one, which is marked), what
    parked it, the day. A chat none of whose own messages match heads its
    branches as it heads its transcripts. The parked search has a cap of its own,
    and the "showing N of M" line counts both.
  - **`Enter` on such a hit opens the chat on its line and switches nothing.**
    The feed is put where the branch leaves the line — on the message that
    carries the variants mark; for a branch inside another, where the outermost
    branch on its way to the line leaves — and a note names the branch and says
    how to bring it in front: `/branch N K` for a branch that continues from the
    line, the list `/branch` opens for one inside another. A detached branch has
    no place on the line: the chat opens all the same and the note says the
    branch is kept in the chat's file and cannot be brought back. The footer's
    `Enter` hint says "open where the branch leaves" while such a hit is
    selected. A search is a look, and a look changes nothing in the chat: which
    variant the conversation continues from stays what the person set.
  - **A hit is opened by where its message stands at that moment**
    (`Chat::parked_place`), not by the group it was drawn in: the results are a
    snapshot, and a branch may have been switched since.
- **What a tool returned is found only when the person asks for it.** A tool's
  result is a message of its own (role `tool`), and the index holds its text like
  any other's — so a note the assistant reads in every chat (`note_read`, the
  self-model's notes) made every chat a match for any word in that note. A setting
  of the app, **off by default** — *Search in tool results*
  (`interface.search_tool_results`; Settings → Interface → Behavior, beside the
  parked branches'): off, every query of the person's search — the list's filter,
  this screen and its count, "open at the first match", the parked tables too —
  leaves the rows of role `tool` out (`ToolResults::Exclude`); on, they are hits,
  shown `tool · date` with the result's own words as the snippet.
  - **A filter at query time, not at indexing**, as the parked tails': the index
    holds the rows whatever the setting says, so it acts at once, both ways, with
    nothing rebuilt.
  - **`Enter` on such a hit opens the round that called the tool**: the feed draws
    a result inside that round's card and has no block of its own for it, so a
    jump to the result's id landed at the chat's tail. The hit carries the id of
    the assistant message right before the run of results it stands in.
  - **Thoughts are not indexed at all**, either way (`message.text` only —
    [docs/research/chat-content-search.md](docs/research/chat-content-search.md)
    §7, fork F3), nor are a call's arguments.
  - **The person's search only.** The assistant's searches (`chat_search`,
    `history_search`, [§9.11](#911-cross-chat-search-chat_search-and-chat_read))
    read tool results always: a long conversation is mostly tool output, and
    reaching it after a compaction is what `history_search` is for.
- **One hit** = a muted `role · date` prefix plus a **snippet** — an excerpt of the
  message centred on the first match, with the matched spans drawn in the accent
  color. Snippets are built in Rust from the text the index already stores, not by
  SQLite's `snippet()`: we need byte offsets to highlight, and under a trigram
  tokenizer the budget counts 3-grams rather than words (64 "tokens" yields ~70
  characters, against a documented ceiling this build silently exceeds). A message
  FTS5 matched whose text does not literally contain the token — possible under
  trigram — yields the head of the text with no highlights rather than an empty
  snippet.
- **A cap of 200 hits** with an honest *"showing N of M"* line; the true total comes
  from a separate count, since the rows only equal the total below the cap.
- **Navigation** is over hits, so chat headers are skipped by construction rather
  than by a filter: `↑`/`↓`, `PageUp`/`PageDown` (a fixed step, as in the chat list),
  `Home`/`End`. **`Enter`** opens the chat with the feed on that message
  (`AppCommand::OpenChatAt`, [§11.3](#113-the-message-feed)); **`Esc`** returns to
  the chat list **still searching for the same query**, so the search that got you
  there isn't thrown away; `Ctrl+Q`/`F10` quit.
- **`Esc` in a chat opened from a hit comes back to these results**, not to the chat
  list — you drilled down from them and are most likely working through the hits, so
  going back retraces the step you took. It is dropped once you *work* in that
  chat rather than read it (§11.3) — the same rule a followed `chat://`
  reference obeys, because it is the same back-stack. The results come back **whole** (the same
  selection and scroll position), because the screen itself is stashed rather than the
  query: re-running the search would lose exactly what you want back. It is one step
  deep and consumed on use — the next `Esc`, now from the results, goes on to the chat
  list as it always did — and it is forgotten as soon as a *different* chat is opened
  by any ordinary route (picking one in the list, `Ctrl+N`, a clone, restoring the last
  chat at startup). Re-activating the *same* chat (a regeneration, `Ctrl+E`, a repeat
  jump) is not leaving it and keeps the way back. The status bar's `Esc` hint says
  which of the three it currently means ([§11.7](#117-keybindings-preliminary)) —
  the third being the conversation a `chat://` reference was followed from
  ([§11.3](#113-the-message-feed)).
- **The query is highlighted inside the message you land on** (`chat_search::match_ranges`),
  so the feed and the results list agree on what matched — they share one matcher, hence
  one notion of a match. The highlight is applied **post-render**, by matching the text
  that was actually drawn and re-splitting its spans; mapping *source* byte offsets
  through the renderer is what is infeasible, and this never asks that question.
  Source offsets do not survive because `normalize_delimiters` rewrites the string before
  parsing, and LaTeX substitution, mermaid replacement, table re-layout, syntect→ANSI, two
  wrapping passes and rail prepending each independently destroy the correspondence; an
  assistant bubble is also rendered as several disjoint markdown fragments split by
  tool-call offsets. See
  [docs/history/chat-search-stage2.md](docs/history/chat-search-stage2.md) §1.4 and
  fork S3(b).
  Three properties follow from matching what is on screen, and they are the honest
  reading of the feature:
  - **Approximate by construction** — content the renderer *transformed* no longer
    contains the query as text and is not found: text pulled into a LaTeX formula and
    substituted into unicode, or a mermaid diagram drawn in place of its source.
  - **It over-highlights relative to the index** — "thoughts" and tool cards are
    highlighted although only `message.text` is indexed (§11.2, fork F3 of stage 1). So
    *highlighted* does not mean *this is what matched*; the word is genuinely on screen,
    which is why it is left in. The **role header is excluded** — otherwise a plain
    search for "assistant" would light up every assistant bubble it marked.
  - **Only the jumped-to message** is highlighted, never the rest of the feed:
    the query travels with the focus as one value, so a stale query cannot outlive its
    target, and highlighting every occurrence chat-wide would be noise nobody asked for.
- Like the other screens it knows nothing about `app` (FSD) and answers with a
  `SearchIntent`; the orchestrator owns the index and the chats and hands over a
  finished snapshot (`AppEvent::MessageSearchResults`). Where `Esc` goes *back* to is
  app-layer knowledge too — the chat screen only signals "go back" and never learns
  that a search exists (see [docs/architecture.md](docs/architecture.md) §10).

### 11.3. The message feed

- **An empty feed** invites a message — unless the chat server reports
  `NotConfigured` (no URL, no binary and no downloaded build), and then it lists
  the ways to connect a model instead: a cloud provider through the settings
  (`Ctrl+P` or `/settings` → Model/server), an Ollama or LM Studio already on
  the computer through `/local`, a local build through `mindfork llama setup`
  plus a GGUF, and `mindfork demo`. The send error names the settings the same
  way. The screen starts at `Connecting`, so a configured install never flashes
  the routes before the first status arrives
  ([docs/research/public-release-readiness.md](docs/research/public-release-readiness.md) §3.2).
- **A local server, found and offered.** At the start, a chat whose engine is
  `NotConfigured` looks at this computer's own ports in the background — Ollama
  on `11434` (`/api/tags`, its models' `capabilities`; `/api/ps` for which is
  loaded), LM Studio on `1234` (`/api/v1/models`, each model's `type` and loaded
  instances), each with a 1 s connect and 3 s total timeout and each told by a
  field only it sends — and offers what answers as the *Local servers* list: one
  row per server and chat model, a loaded one first, each saying whether the
  model is loaded and which embedder the pick brings. `Enter` writes
  `engine.mode = external`, the server's `/v1` URL and the model through the
  settings' own path (saved atomically, the engine raised as any external one);
  with the embedder still `NotConfigured`, the same pick sets it to the same
  server's embedder — a loaded one, then `bge-m3` by name, then the first listed
  — with no input convention chosen; an embedder already configured is never
  replaced. `Esc` changes nothing, and the next start asks again while nothing
  is configured. `/local` looks whenever it is typed, whatever is configured,
  and says so when nothing answered (naming both ports) or a server holds no
  chat model. A configured engine that does not answer is `Disconnected`, not
  `NotConfigured`, and is not looked past. The look is the supervisor's
  (`ServerSupervisor::find_local_servers`), so the tests answer it instead of the
  machine ([docs/research/local-servers.md](docs/research/local-servers.md),
  stage 2).
- Incremental streaming of the assistant's latest response (the text and the "thoughts" stream separately).
- **A tool call's card opens the moment the call starts**, marked *running…*
  where its result will go, and is completed in place when the result arrives
  (`AppEvent::ToolCallStarted` → `ToolCall`, matched by the call's id). A long
  call — a subagent run, a project build, a `python_exec` — is therefore
  visible where it happens, not only as a status-bar chip, and a turn inside
  one never looks idle. The cards of a concurrent segment
  ([6.3](#63-client-side-agentic-loop)) open together, before any member
  runs, and may close out of order — each as its own result lands — exactly
  as the parallel group's do ([9.3.2](#932-call_subagent)). A control call
  and a call discarded by a rewrite open no card, as before; a subagent's own calls stay in its transcript; a turn
  that ends mid-call (cancelled, timed out) clears the mark.
- **Collapsible blocks**: "thoughts" (CoT, `Ctrl+T`) and tool calls (`Ctrl+O`).
  Both are **collapsed by default** — the feed is scanned for the reply, and
  reasoning/tool plumbing is detail you ask for. Collapsing a tool call keeps its
  header (`⚒ name(args)` — *what* ran, plus a short scalar argument as the
  one-line summary the presenter puts there) and folds away the argument and
  result blocks; the header then carries the same pill the collapsed "thoughts"
  block uses — marker, label and the key that opens it. A call with nothing to
  hide (no arguments, no result yet) gets no pill. The pill is **one piece**:
  it follows the header's last row when it fits there and otherwise takes the
  next row whole, aligned under the name — it is never split at its spaces
  with the keycap alone on a row. The "images returned" chip (§9.10) is placed
  by the same rule.
  **Expanded, the card is a different presentation, not a longer one**: the
  header carries the tool's **name alone**, every argument is enumerated below as
  one `key: value` line each (untruncated; arrays/objects as compact JSON — the
  header can carry neither), then a gap row, then the result. The gap **keeps the
  `│` gutter** rather than being blank — a blank row would cut the card in two. A value that
  cannot share a line with its key — code, a large or multiline string — goes
  under a `key:` label as its own block, so `python_exec`'s code keeps its
  highlighting and still says which argument it is. Field order is the **tool's
  own** — its schema order, from a table in the presenter (`FIELD_ORDER`), for
  the tools where that differs from the alphabetical order a `serde_json::Map`
  iterates in; the wire format does not preserve the model's own order, and
  alphabetical put `call_subagent`'s request above the persona it was addressed
  to. An argument the table does not name (a schema that grew, an MCP tool) is
  listed after the ones it does, alphabetically. The same order applies to the
  compact header. The detail level is [`ArgDetail`] on the presenter — the
  dangerous-tool confirmation popup (§9.8) stays `Compact`, being a decision
  prompt rather than a viewer. It is sized by the rows its content actually
  takes once wrapped, not by the lines it holds: the two part company as soon as
  one wraps — the `files` line does at two named files — and counting lines
  clipped the bottom row off, which is the code being approved.
  **The state is stored per chat** (`Chat.feed_view`, the [`Chat::draft`
  playbook](#117-input-box)): the toggle returns the new state as an intent, the
  orchestrator writes it to the active chat with the save debounce and **without
  touching `modified_at`** (folding a block away isn't a change to the
  conversation), and hands it back in `AppEvent::ChatActivated`. So one chat can
  be read with everything expanded while another stays compact, and the choice
  survives a restart. Both flags are part of the feed's render-cache key.
  **One block alone, by the mouse**
  ([docs/research/block-fold-and-partial-copy.md](docs/research/block-fold-and-partial-copy.md)):
  - **The target** is a block's marker and pill as drawn: the thoughts'
    `▸ thoughts · N lines · Ctrl+T` or `▾ thoughts`, a card's `▸ details · Ctrl+O`
    or, expanded, the `▾ details` pill its header ends on (with no keycap, as the
    expanded thoughts have none; a card with nothing to fold has neither), the
    compaction divider's marker and label (not the rule filling its row).
  - **What it does.** A click — on the release, with no drag — folds or unfolds
    that block and no other. Every click toggles once, so a double click on a pill
    is two toggles and takes no word; a drag from a pill selects; the rest of a
    header is ordinary feed text. The click ends a selection. The pill stays on
    the row it was clicked on: the click ends the feed's following its tail, and
    only the clicked block is rebuilt.
  - **Exceptions.** The reply being written has no stored messages yet, so its
    pills take no click until it lands. Then the turn's rows as stored
    (`AppEvent::TurnLanded`, a `/continue`'s resumed message first) give the
    bubbles that showed it their ids and their cards their keys. They are paired
    from the end by role, and a bubble whose cards disagree in number is redrawn
    as stored. There is no key for one block: `Ctrl+T`/`Ctrl+O` keep folding
    every block of their kind.
  - **The state is the flags plus exceptions** (`FeedView::flipped`): the blocks
    a click set opposite to their kind's flag, each named by what the chat file
    holds (`FoldKey`):
    - the thoughts by their bubble's first message;
    - a card by its message and its index in that message's `tool_calls` (not the
      call's wire id: the Gemini client synthesizes `name-index`, which repeats
      between rounds);
    - the summary by its boundary message.
  - **A whole-feed toggle forgets its kind's exceptions**, so after `Ctrl+T` or
    `Ctrl+O` every block of the kind is in the new state, and the set stays short.
  - **Storage.** The set is stored as `feed_view.flipped`, an additive field
    skipped when empty. It is pruned at activation of keys whose message the chat
    holds neither on its line nor in a branch — a reply the assistant rewrote; a
    block folded in what `Ctrl+E` or `Ctrl+R` parked keeps its fold. A transcript's exceptions are its
    parent's, as its flags are, and a clone keeps them. It is read **entry by
    entry**: an entry this version cannot read, such as a kind of block a later
    version adds, is dropped with a line in the log, and the chat still reads. A
    strict read would leave the whole chat out of the list in silence. So a new
    kind needs no schema step.
  - **Rendering.** A block's own fold state rides its cache entry, not the cache
    key, so a click rebuilds the one block.
- **Tool cards** (`⚒ name(…)`) show arguments/results meaningfully rather than as raw JSON: a presenter (`features/tools/present.rs`) produces a compact header (`name(value)`/`name(k=v, …)`) and blocks — `python_exec` draws a highlighted Python code block and a console (stdout/stderr/exit code in separate colors), `fs_read`/`fs_write` — content highlighted by the path's extension, prose tools (`web_search`/`fetch_url`/`rag_search`/`note_recall`) — markdown, short arguments — inline. Knowledge about tools lives in the tools layer; `message_feed` stays generic, reusing `markdown::highlight_code`. A card gets a **rail extension underneath it** (the colored `▌` gutter continues under the result) regardless of whether assistant text follows — so the rail doesn't cut off at the result when the call ends the turn.
- A per-message Markdown toggle.
- **Role headers** (`✦ ASSISTANT` / `❯ YOU`) show the profile's **custom names** when set
  (`Profile.character_names`, §10): the name is uppercased to match the header's style
  (Unicode-aware), an unset field keeps the interface language's label. The names are
  resolved from the profile and pushed to the screen by the orchestrator
  (`AppEvent::CharacterNames`) on chat activation and after a profile edit, so a rename
  applies to the open chat at once; they take part in the feed's render-cache key.
- **The model's name next to the assistant's header** — off by default, the
  `interface.show_model_name` toggle (§11.6). It is read from the **message's
  own** metadata snapshot (`MessageMetadata.model`, §5.1), not from the current
  settings: a conversation reopened after switching providers still says which
  model wrote each answer, which is the only reason the line is worth a row at
  all. A message stored without the snapshot — or in a mode that names no model
  (a managed server with no GGUF path yet) — shows nothing, and its header is
  byte-for-byte the one drawn before the setting existed. The name rides the
  header rather than a line of its own (it is an attribute of the bubble, and a
  second row would be spent on every assistant message) and is drawn **muted and
  unbolded**, like the "thoughts" pill: it answers an occasional question and
  must not compete with the role. A **stitched** bubble (§9.3 rounds merged into
  one block) keeps the first round's answer — one bubble, one header, one name.
- **`edited` on the header of a message whose text was edited** (`/edit`, §11.7) —
  read from `Message.edited_at` (§5.1), on the person's header and the assistant's
  alike, a stitched bubble's when any of its rounds was edited. It is drawn muted
  after the role, **ahead of** the model's name or a voice note's mark, joined by a
  dot (`edited · gemma-4-31b-it`): the row's share below cuts the model's name first,
  and the word that says the replies under it answered another text outlives it.
  Chrome, like the model's name: a selection and a copy do not take it.
  The **live** bubble carries it from the turn's start:
  `AppEvent::GenerationStarted` names the model, resolved from the same single
  read that the finished message's metadata gets, so the header cannot change
  under the reader when the turn ends, and a follow-up bubble opened mid-turn
  (§9.3) gets the same name. The flag is part of the feed's render-cache key —
  the name is baked into the cached header line.
- **Where the name comes from in `external` mode** — from the server, when
  settings do not say. The "Model (opt.)" field (§11.6) is optional and normally
  blank, which used to leave both this pill and the title's caption empty for the
  commonest local setup of all. The engine is now **asked**
  (`EngineBackend::model_id`, §6.1): `GET /v1/models` when it lists exactly one
  model, then llama.cpp's `/props` (`model_alias`, then `model_path`). Ordering
  and silence are both deliberate — the catalogue is the standard endpoint and the
  *public* one (an `--api-key` server answers it without a key, while `/props`
  returns `401`), and a catalogue listing **several** models is not guessed at,
  because there the request's own `model` field picks one and the answer is
  therefore already in settings. The question is asked once per applied engine
  (re-asked when readiness flips), never per turn, and only when the
  configuration cannot name a model: **a name the user typed always wins**.
  Nothing is written back to `settings.json`. A reported *file* is shortened by
  `gguf::display_id` the way a managed GGUF path is (`D:\LLM\GGUF\gemma-4-31B_q4_0-it.gguf`
  → `gemma-4-31B_q4_0-it`); an org-qualified id (`meta-llama/Llama-3-8B`) is left
  alone. An engine that cannot say still shows nothing. See
  docs/research/external-model-name.md.
- **A message's number at the right end of its row** — `#12`, muted and
  unbolded like the model's name, always shown (no setting;
  [docs/research/chat-branches.md](docs/research/chat-branches.md) §3.5, the
  first stage of the branches track, whose commands will take it).
  - **What is counted:** the messages of the conversation as the feed draws
    them — the rule of the chat card's count ([11.2](#112-the-chat-list-an-overlay))
    and of `/copy first|last N` (`entities::chat::visible_rows`): the person's
    and the assistant's bubbles, the rounds of one reply as one, and a note row
    a stored message stands behind (a task notification, a director's line in a
    dialogue transcript). The screen's own notes and a transcript's persona are
    not messages and take neither a number nor a place in the count
    (`FeedMessage::is_numbered`). So the last number in a chat opened from the
    list is the count on its card. The echo of a sent message and the reply
    being written take the next numbers at once.
  - **Where:** at the end of the header's row, one column short of the panel's
    edge (`NUMBER_MARGIN`), so it does not touch the border or the scrollbar. A
    numbered note has no header: the number ends its own first row, and a first
    row its text fills is wrapped narrower to leave it room.
  - **The row is shared role-first:** the role's name is whole, the number has
    its place, and the model's name (or a voice note's mark, either behind
    `edited`) gets what is left —
    whole, cut with its "…", or, with fewer than four columns, not drawn. A row
    the role's name fills has no number and is the header drawn before numbers
    existed; so is a note in a panel too narrow to leave its text eight columns
    beside the number.
  - **The number is chrome,** like the rail: `RowFact::tail` names the columns a
    row ends with that a selection never paints and a copy never takes, and the
    in-feed search does not light or count it (`highlight_block_tail`).
  - **The render cache:** a number is a property of a block's place, not of its
    message, so it is checked beside the fingerprint (`CachedBlock::number`) —
    a block is rebuilt when the count of messages above it changes, and no
    other.
- **A variants mark before the number** — `‹2/3› #11` — on the first bubble of
  the line's continuation at a place where other continuations are parked as
  branches ([11.7](#117-keybindings-preliminary),
  [docs/research/chat-branches.md](docs/research/chat-branches.md) §3.7): this
  bubble is variant 2 of the 3 that continue from the message before it. The
  variants of a place are ordered by their first message's time, so a figure
  means the same before and after any switch. The mark and the number are one
  tag: one tail of the row (`RowFact::tail`), checked in the render cache beside
  the number (`CachedBlock::variant`), so a fork or a switch rebuilds the blocks
  whose mark changed and no other. The marks come with the chat's branches
  (`AppEvent::Branches`) at every activation, and again when the line grows in a
  chat that has branches — a message sent, a turn landed — since the line's own
  continuation gets its mark with its first message.
  - **With the mouse captured the tag takes clicks**, answered against the last
    drawn frame like a pill's (`MessageFeed::tap_at`): an arrow of the mark
    switches the message to the neighbouring variant, and does nothing at
    either end of the variants; **a click on a number writes that number, and
    nothing else, into the command in the input box** when that command takes a
    message's number (`UiCommand::takes_message_number` — `/fork`, `/branch`, `/edit`),
    as its first argument: where there is none, or in place of the one there.
    Nothing runs until `Enter`. With anything else in the box — nothing, a
    message being typed, another command — a number is not a control and the
    click is the feed's own.
- **The header's row is shared title-first.** The chat's title and the model
  caption stand on the feed's top border, and the title is owed half that row —
  or all of itself, when it is shorter. The caption is shown in the widest form
  that leaves that much: whole, then without a managed model's context size
  (`gemma-4-12B-it-Q5_K_M` for `gemma-4-12B-it-Q5_K_M · 16k ctx`), then not at
  all. Where the row has room for both, a long title is the one cut, with its
  "…", as before. The caption used to be whole at any width and the title got
  what was left: a 45-column window showed five letters of the title beside a
  33-column model name, and a 30-column one no title and a caption clipped
  from its left (`widgets/message_feed.rs::fit_header`).
- **The token counter stands on the bottom border**, at its right corner — a row
  it has to itself ([11.1](#111-screens-and-navigation) for what it counts). It
  used to be a chip in the status bar's pill, and the widest one: at `tokens: 14587
  (reasoning 10 · cache 91%)` it took a third of a 120-column row and cost the
  corner block its hints for the length of every turn (user's request,
  2026-10-19). Bright while the turn runs, muted after it, as in the pill. It is
  fitted to the row the way the caption is — whole, then without its notes, then
  not at all, never a cut number (`widgets/message_feed.rs::fit_counter`) — and
  the scrollbar on the right border leaves the corner row alone. The text comes
  from one type for both places (`widgets/token_counter.rs`), so the border and
  the pill a short window moves it to ([11.1.1](#1111-small-windows)) cannot word
  one turn two ways.
- Contextual message actions: copy thoughts/message/the whole chat; **edit in place** (both user and assistant — a direct requirement); regenerate; delete last.
- **Scrolling**: `PageUp`/`PageDown` (by `PAGE_SCROLL` lines) and the **mouse wheel** (by `WHEEL_ROWS` lines, `shared::mouse`), with automatic "tail-following" when scrolled to the bottom. Terminal mouse capture is decided by a **setting**, `interface.mouse` (Settings → Interface → Behavior, *Mouse*; [docs/research/mouse-always-captured.md](docs/research/mouse-always-captured.md)): `app`, the default, captures it — the wheel scrolls, the app selects text itself (below) — and the terminal's own selection stays available with its modifier: `Shift` in most terminals, `Option` in iTerm2, `Fn` in Terminal.app (Windows Terminal's two catches: `Shift`+right click pastes, and its copy of a `Shift` selection joins the lines — `Ctrl+Shift+C` keeps them). `terminal` leaves the mouse with the terminal and its native selection — for a terminal with no modifier around capture (VS Code on macOS by default), a screen reader, or a terminal whose reports misbehave. **The legacy terminal mode keeps the mouse with the terminal** whatever the setting says: conhost has no modifier around capture. There is no switch for the session any more: `Ctrl+W`, its status-bar light (`mouse: select`/`mouse: scroll`) and `/mouse` were removed with the default's flip (§5.7 of the research) — the key a browser tab closes the tab on, and a light that only explained a mode the app no longer has; `mindfork keys` keeps its own `Ctrl+W`, the diagnostic's switch. Capture **follows the frame in front**: on wherever the app holds the mouse — every screen and the help dialog answer it since stage 3 (below) — and off on the "window too small" notice, which answers nothing. What is asked for is **button and drag reports in SGR** (`?1000h ?1002h ?1006h`, `shared::mouse::EnableMouseReports`) — not crossterm's `EnableMouseCapture`, which adds every movement (`?1003h`) and the rxvt encoding; on Windows the console is asked through its input mode, and the movement it reports regardless is dropped by the input reader. The wheel and selection share one terminal mouse-reporting mechanism, so "wheel only" can't be enabled separately.
- **Where the feed stands once a chat is activated** — said by the route that
  asked, as a landing sent with the activation (`FeedLanding`,
  [docs/research/feed-landing.md](docs/research/feed-landing.md)). An activation
  used to have two outcomes — a search hit's message, or the last row — so a
  variant switch, a followed reference and the way back from one all sent the
  reader to the bottom.
  - **The tail**, following it: a chat picked in the list, a new one, a clone,
    the last chat at startup — and a rebuild after the line's tail was cut
    (`Ctrl+E`, `Ctrl+R`, `/fork`), where the cut is the new end.
  - **The first row**: the conversation a `chat://` reference names (below), a
    subagent transcript that is not running (below), a swapped greeting
    (`/greeting`).
  - **A message, marked**: a search hit (*Jumping to a message*, below).
  - **A message, shown**: the first message of a variant that was just switched
    to (`/branch N K`, an arrow of the mark, the branches list). **The feed does
    not move when that message's header is on the screen** — the arrows that
    were clicked stay under the pointer, so the variants can be clicked through
    — and the header is brought to the view's first row when it is not. The feed
    does not scroll past its end: a variant shorter than the one it replaces, at
    the feed's last rows, moves the header down once, and from there it stays.
    Nothing is marked; the mark on the header says which variant is on the line.
  - **A place**: the row the reader was on, for the way back from a followed
    reference (below).
  - **A hold**: nothing of the person's is touched. The chat that is open got
    rows by itself — a background run's result, a follow-up come due, rows from
    the messenger, a woken reply that chose silence — and its feed is rebuilt to
    show them (`Orchestrator::refresh`). A feed that follows its tail still
    does; one that does not keeps the rows it shows, by the place read before
    the rebuild. The in-feed search stays open on its query, a selection and a
    jump's mark stay, an open list stays, the token counter keeps the last
    turn's figures, and the input box is not touched. These deliveries used to
    be ordinary activations: a reader was sent to the last row, the search was
    closed, and the box was reloaded under the cursor.
  - **The input box is loaded from a chat's draft when the chat changes**, and
    by no activation of the chat that is already open — a hold, a variant
    switch, a regeneration, a take-back. The box is where that draft is
    written; the stored copy is its own text a tick older, and loading it back
    moved the cursor to the end, emptied the undo history and could overwrite
    a keystroke not sent yet.

  A landing ends the feed's following its tail **when it is asked for**, not in
  the frame that applies it: the note that often comes right behind an
  activation (which variant is on the line, which parked branch a hit is in)
  would otherwise scroll a following feed to its end and drop the landing.
- **Who may scroll to the tail** — split by *who asked*. **User-initiated** actions go
  to the bottom unconditionally: activating a chat by an ordinary route (a
  landing above says otherwise for the rest), sending a message, starting a
  generation. You did it; you want to see the result.
  **Content arriving on its own** — a tool card, a service note, the next round's
  bubble after a follow-up or rewrite, what a hold delivers (above), and **a turn
  the app started on a notice** (`AppEvent::GenerationStarted::woken`: nobody
  pressed anything, so its bubble is not a reason to move) — only scrolls **if the
  view was already following the tail**: a reader who has scrolled away (or jumped
  to a message) must not be yanked back. Scrolling to the last line resumes
  following.
- **Jumping to a message** (`AppCommand::OpenChatAt` from the search screen, §11.2.1):
  the chat is activated and the feed is positioned on that message, whose rail is
  drawn in the accent color — "this is where you landed" — and **the searched query is
  highlighted inside that message** (the accent color, the same one the results list
  uses; approximate, and only that message — see [§11.2.1](#1121-the-message-level-search-screen)).
  The **mark survives
  scrolling** (that is the point: you read around the hit and can still see it) and is
  dropped only when the chat changes or another jump replaces it; the view is yours
  as soon as you scroll. The highlight moves as one with the mark
  (both set by the jump, both dropped with it), so a query left over from a previous
  jump cannot light up the wrong message. **The view lands with the match on the
  screen**: on the message's first row when the first highlighted match is on that
  screenful, and otherwise with that match a third of the view down — in a message
  taller than the window the word that was searched for used to be below the fold. A
  match that is not drawn (folded away, or text the renderer transformed) leaves the
  message's first row. A message the feed
  doesn't show (a `Tool`/`System` one) is a no-op and the chat simply opens at the tail.
- **A rewrap keeps what is on the screen.** A resize, a theme, `Ctrl+T`, `Ctrl+O`, a
  new compaction boundary give every block other rows, and the feed's scroll is a row
  number. A feed at its tail stays at its tail. Anywhere else the view is put back on
  **the line that was on its first row**, found by what that line says: another width
  breaks a line into other pieces and leaves its text the text it was, so the line is
  found again exactly, whatever was laid out anew above it, and a window dragged by
  its edge through every width comes back to the row it left. A line that cannot be
  told any more — a table's row at a width that lays the table out differently, a
  diagram redrawn — falls back to the same share of the way through its block. This
  used to hold for a jump alone, and only until the first manual scroll: a reader who
  had scrolled anywhere was shown some other message by a resize or a fold
  ([docs/research/feed-landing.md](docs/research/feed-landing.md) §3.8).
- **A subagent transcript opened from the list is read-only** ([§9.3.2](#932-call_subagent),
  docs/research/subagent-chats.md §3.8). It looks like a chat with a system
  message: the persona the parent composed is drawn **first, as a system bubble**
  (headed by the profile's system name, else `SYSTEM`; muted rail) — the one
  thing a reader of a transcript wants first, and a chat never shows. **A
  transcript that is not running opens on that first row** — it is read, not
  watched — while a running one opens at its tail and follows it; a search hit
  inside either still opens on the hit. The
  instruction's header is the **parent persona** (the profile's assistant name,
  else the assistant label — it wrote the instruction), the replies' header the
  subagent's `name`, else `SUBAGENT`; both resolved at activation, so a profile
  rename shows at once. The input box is titled *read-only · commands only* and a
  quiet status-bar chip says *transcript*. **Sending refuses with a note** that
  names the parent and the way a transcript goes away (and leaves the line in
  the box); so do `Ctrl+R`/`/regen`, `Ctrl+E`/`/takeback`, `Ctrl+U`/`/impersonate`,
  `/compact`, `/file`, `/story`, `/image`, `/project` and `/clone`. What works is what
  makes sense in a transcript: `/copy` and `F5`, `/rename`, `/export`, `/search`,
  `/find`, `/links` and `Ctrl+L`, `/tts`, `/chats` and `Esc`, `Ctrl+T`/`Ctrl+O`
  (the collapse state is the **parent's** — the transcript is part of it),
  `/new`, `/settings`, `/help`. The orchestrator fails closed by construction
  on everything else: the active id is the transcript's, and no chat of the
  list has it. The transcript is remembered as the last open one and restored
  at the next start like a chat. **A running transcript** opens the same way
  with the rounds filed so far and grows as the next ones file (the feed is
  rebuilt from every message so far, so rounds stitch exactly as they will once
  landed; the scroll follows the tail only if it already did) **and streams
  between them**: the subagent's text and thoughts arrive token by token into
  a bubble seeded with the round so far, its own tool calls open running cards,
  and the counter shows the run's own tokens; the subagent chip stays in the
  status bar, the parent's stream never reaches this feed, the run's end
  closes the bubble, and `Esc` is navigation here — cancelling the turn is the
  parent's `Esc`.
- **`chat://` references** ([§9.11](#911-cross-chat-search-chat_search-and-chat_read)).
  An address for a conversation of the **current profile** — a chat or one of
  its subagent transcripts — is drawn in the link style wherever it appears in the feed — an assistant's answer, a user's
  message, a tool card, "thoughts" — and **`Ctrl+L`** opens a picker of the
  ones this chat holds (newest first, deduplicated, title + date), `Enter`
  follows the chosen one. **With mouse capture on (the default), a
  left click on the address follows it too** — the first thing in the feed that
  is clickable at all. A click is a press and a release with no drag between
  them, and the address is followed **on the release**, so a drag that starts on
  one is a drag — it selects the address instead. The
  key is the route that always works: the *Mouse* setting can leave the mouse
  with the terminal, where no click reaches the app (capture was off by default
  when this was built, which is why the key came first). Following an address
  is a chat switch — an address names a conversation, not a message — and the
  conversation **opens at its first row**: it is there to be read, from its
  start. **`Esc` retraces it**, back to the conversation the reference was
  followed from **and to the row the feed was on** (`Back::Link::place`, read
  from the frame last drawn: the message on the view's first row and the row
  inside it) — the reference that was followed is where it was left, and the
  feed follows its tail again only if it was at its last row. What the feed
  does not keep across any chat switch is its notes: they are not messages of
  the chat. That is the same one-deep, consumed-on-use back-stack the search screen
  uses (§11.2.1), and it is dropped by either of two things: **leaving** for a
  different chat by an ordinary route (picking one in the list, `Ctrl+N`, a
  clone), or **arriving** — working in the chat you drilled into. Sending a
  message, regenerating, taking back an exchange, `/compact` and attaching or
  removing a file all mean you are no longer just looking, and an `Esc` that
  then teleported you out would be a trap of its own; reading, folding blocks,
  typing without sending and staging an image for the next message do not. A
  chain of followed references steps back one conversation and no further, and
  the status bar says where `Esc` currently goes.
  Three properties are decided rather than incidental:
  - **Only a reference that resolves is drawn as one.** The address book is
    the current profile's non-hidden chats (the open one included), derived
    from the chat-list snapshot the screen already keeps; an unknown id, or
    one belonging to **another profile** (§9.5), stays plain text. So the user
    is never offered a door onto nothing, and the profile boundary needs no
    separate enforcement in the UI.
  - **Recognition runs in the block builder, before the wrap**, and its result
    is part of the render cache (the address book's fingerprint rides
    `CacheKey`, like `role_names`). An address is 15 columns, so a narrow panel
    splits it across rows, where the post-render matching used by in-feed
    search would no longer see it whole. Both forms are recognised: a bare
    `chat://<id>` and the markdown `[Title](chat://<id>)` the descriptions ask
    for, which the renderer draws as `Title (chat://<id>)`.
  - **The two degenerate cases are told apart** — a chat with no references at
    all says what a reference looks like instead of opening an empty list, and
    a reference back to the open conversation says so instead of quietly doing
    nothing. Clicking one behaves the same way, with the same words.
  - **The click map is rebuilt from the rows actually drawn**, each frame, in
    absolute terminal cells, and covers only the viewport: that is the one
    point where the wrap, the scroll and the panel's origin have all been
    applied, so no stored assumption about them can go stale, and the cost is
    bounded by the screen rather than by the conversation. A feed that has not
    been drawn has no map and reports no links. One consequence is stated
    rather than hidden: an address the wrap **split across two rows** is styled
    but not clickable — half an address is not an address — and `Ctrl+L`
    remains the route that always works.
- **The mouse on every other screen** (with capture on; [docs/research/mouse-always-captured.md](docs/research/mouse-always-captured.md) §5.8, F11–F12). The runtime hands a report to the frame in front as it hands a key — the help dialog first (modal: its wheel scrolls it, nothing reaches the screen under it), then the screen — and an intent a screen gives is run as a key's is. A popup — the settings' editor, choice, model picker and field search; the chat's pickers (links, local servers, spelling, emoji, profiles) and its feed search bar — takes the mouse alone while it is open, as it takes the keys; a press outside it does nothing, `Esc` closes it. **The wheel** (`WHEEL_ROWS` = 3 rows a notch) scrolls the panel under the pointer, not the focused one, and focuses nothing; in a list with a selected row the window moves and **the selection stays where it is, pushed along by the edge it would leave** — it never leaves the screen, so the next arrow moves it from where it is seen; a push is a selection like any other (a new settings section starts at its first field). A selected item taller than the window — a long insight on the self-model screen, a long snippet among the search hits — is scrolled through rather than jumped over: the window may stand anywhere inside it (`ui::follow_item`), while a selection the keys move onto it still shows its top. A view without a selection — the help, an opened note, a diff, a version's detail — simply scrolls. **A click on a row** selects it and focuses its pane (the settings' menu or fields, the changes screen's files; a click in the diff focuses the diff); **a double click on the same row is `Enter` there** — it opens a chat, a note, a hit or a run's transcript, edits, toggles or chooses a field, picks from a popup. A row the keys skip — a settings group header, a search group's chat header, a self-model decoration, a tasks section header — takes no click. **A click on a tab opens it**: a settings subsection (the focus then on the tab strip, where `←`/`→` leave it) or a help tab; on a help strip too narrow for every tab, a `…` opens the nearest tab hidden on its side (`ui::TabHits`, recorded where the strip is drawn). A press while a question waits for its key (a revert, a delete, a cancel, the self-model's clear) answers it the way any other key does. **The fields** — the chat list's rename, the settings' editor, field search and model filter, the self-model's editor, the notes' editor and search, the feed's search bar — take the chat box's grammar: a press places the cursor, a drag selects, clamped to the field, a double and a triple press take a word and a line, and a drag held past a multiline field's edge scrolls it (`FieldGesture`). The chat list's search line is not a field (a string with a caret at its end) and takes no click. The geometry is the last draw's: `ListScroll` records the rows it drew one item a row into (`item_at`, `wheel`, `on_mouse`), a list drawn line by line from an offset records a `RowList` of its items' rows (`RowSpan`s), and the click count is the chat's one `ClickCounter`, since one screen is in front at a time.
- **A selection in read-only text** (with capture on; research F13, stage 3c): the help dialog's content (every tab, *About* included), an opened note, the changes screen's diff and an opened version of the self-model's history take a drag that selects **what they show** — the visible cells of that one panel, read back from the drawn buffer (`shared::cell_selection::CellSelection`), from the press to the pointer in reading order, clamped to the panel. The highlight is the selection backdrop, as in the feed. `Ctrl+C` copies it and keeps it: each row's cells, its trailing blanks trimmed, the rows joined by `\n` — no soft-wrap join and no scrolling under a drag, the cheap form F13 chose; a wide glyph is in when either of its cells is. A press anywhere drops it, and so does any change to what the panel shows — a scroll, a tab, a resize, another file — since each draw's rows are compared with the last. A copy from the help shows the chip on the frame's last row, over the dimmed screen.
- **Mouse in the input box** (with capture on — the *Mouse* setting): a left click places the cursor, a drag selects text (the cursor snaps to a grapheme-cluster boundary), a double click takes a word and a triple the line. See §11.5.
- **The feed's own text selection** (with capture on; [docs/research/mouse-always-captured.md](docs/research/mouse-always-captured.md) §5.3–§5.4). A left **drag** in the feed selects, from the press to the pointer, replacing the selection before it; a press alone changes nothing. A **double click** takes the word under the pointer (a run of one class — letters and digits, punctuation, or whitespace — the input box's word boundaries), a **triple** the logical line, and a drag after either grows by that unit — on a row's text only: beside it (past its last glyph, a blank row, the rail) a double or a triple click is a plain click. The selection is **confined to the panel** its press was in: past the feed's side the pointer is on its edge column, and held above or below its rows the feed **scrolls a row per tick** (`AUTOSCROLL_STEP` = 50 ms — the terminal reports nothing while the pointer rests, so the loop's tick drives it) while the selection follows. **One selection is on the screen at a time**: the feed's starting ends the input box's, and a press in the box ends the feed's. **What ends it**: a click in the feed anywhere but **on its highlight** — the empty cells beside the rows it spans included, though they lie between its ends (a click on the highlight keeps it) — a move of the input box's cursor, typed or pasted text, a click in the box — **not** `Esc`, which keeps its meanings, and **never a copy**. `Ctrl+C` copies it and leaves it in place; the right and the middle button do nothing (a terminal in a browser tab opens its menu there). **No feed selection while the assistant answers**: a selection standing when a reply starts is dropped, and until the reply ends a drag in the feed selects nothing — the feed scrolls itself then, and markdown re-forms the text as it streams; a `chat://` click still follows and the wheel still scrolls. **What drops it besides**: every rewrap of the feed — a resize, the theme, `Ctrl+T`/`Ctrl+O`, the language, role names, a jump's marker, the address book, the compaction boundary, the feed's render settings — and a regenerate or a take-back that rebuilds or removes a block it covers; a message or a note appended below keeps it, since a point is (block, row, column). **The highlight** is the selection backdrop (`Palette::selection`; in the monochrome mode the mark the frame's last pass keeps as reverse video), painted over the drawn frame outside the block cache — a selection costs no re-render — from the content's first column, past the rail, to each row's last glyph. **What is copied is what is drawn**: rendered markdown — no `**`, a code block without its fences, a table in box-drawing characters — less the rail; the rows a wrap made of one line joined back into it, the lines by `\n`, the whitespace that ends a line (a code block's padding) trimmed; a wide glyph is in when either of its cells is. Each cached block keeps a **row fact** beside every row — the rail's width and whether the row continues the line above (`widgets/feed_selection.rs`), made where the row is wrapped — and every row a block holds is a row as drawn, the compaction divider included: `render` no longer wraps a block's rows a second time. The source of a whole conversation is `F5` / `/copy`. **A prefix drawn as text is chrome too** (stage 2b): a quote's `> ` (per level), the `│ ` gutter of the thoughts and of the compaction summary, a tool card's `│ `/`└ ` gutters, indent and header icon are neither painted nor copied, and the rows their builders wrapped themselves — a quote's in the monochrome mode, a card's long lines, a code block's on its background — are joined back like the feed's own. Every line a builder makes carries a `LineMark` (`shared::markdown`: the prefix's width, whether it continues the line above, and for a code block's rows — trimmed and padded to square the background off — how many spaces the trim took at the break, which a copy puts back after dropping the padding); the block's wrap turns marks into row facts (`RowFact::of_piece`).
- **Full redraw for emoji in the feed**: on legacy terminals, lines with emoji leave "hanging" artifacts, so a full per-cell redraw is requested by **two** events — scrolling the feed and **the feed's content changing** (a response streaming, a note added, `Ctrl+T`; flagged by the feed's own mutators — **before** rendering, so the artifact doesn't flash for even one frame: a bad frame can't be hidden behind synchronized output, since conhost ignores mode 2026). The gate is glyphs in the risk group (`is_risky_glyph`: VS16, ZWJ clusters, skin tone, supplementary pictographs, BMP emoji of width 2); CJK is deliberately excluded (terminals render ideographs consistently). **Known limitation**: a wide glyph's background can end up painted only halfway — `ratatui` resets the trailing cell to the default style and doesn't send it in the diff, and the terminal doesn't set the second half's attribute itself; this can only be fixed upstream. The redraw mechanism is `shared/ui.rs::prime_full_redraw` (a marker written into the buffer + `swap_buffers` with no screen output; `terminal.clear()` won't do — its `ESC[2J` causes flicker). The marker is a **space + the `HIDDEN` modifier**, not a placeholder character: a space matches the content of a wide glyph's trailing cell, so `ratatui` won't send it to the terminal. Otherwise their workaround for VS16 kicks in ("send the trailing cell too"), and the `crossterm` backend tracks position by cell number without accounting for glyph width (`x == last.x + 1` → no `MoveTo`) — the trailing cell would print one column to the right and shift the rest of the row (an adjacent wide glyph goes dark, the right border drifts). `HIDDEN` isn't otherwise used in the interface, which is pinned by a test.

#### 11.3.1. In-feed search (`Ctrl+F`)

Search inside the **open chat** — the browser's "find on this page", as opposed to
`Ctrl+G`'s cross-chat search ([§11.2.1](#1121-the-message-level-search-screen)).
Design record: [docs/history/in-feed-search.md](docs/history/in-feed-search.md).

- Opened with **`Ctrl+F`**, or by typing **`/find [text]`** — the route for hosts
  that keep `Ctrl+F` (VS Code binds it to the terminal's own find, §11.7). With
  text, the query is seeded before the field opens, so one line both opens the
  search and lands on the first match.
- The **key** is deliberately not `/`: the chat's input box is
  always focused, and `/` in an empty box is exactly how a command starts
  (`/rag`, `/file`, `/tts`, `/reindex`), so a `/` trigger would make command entry
  impossible — and gating it on an empty box does not help, because that *is* the
  command-entry gesture. `/find` is that same reasoning arriving at the other
  end: the whole word is a command, where the bare `/` could not be.
- The query field **stands in for the input box** while open, rather than taking a
  layout row of its own: a fifth constraint would shrink the feed, change the wrap
  width, and rewrap the whole chat on open *and* close. The message being written
  is untouched, and the query is remembered for a repeat `Ctrl+F` in the same chat.
- **Every** match in the chat is highlighted (unlike a jump from `Ctrl+G`, which
  marks one message), with a `match n of total` counter — a common word matches
  200–300 times in a single chat, so the count is not decoration.
- `Enter`/`↓` next, `Shift+Enter`/`↑` previous, wrapping around at the ends; `Esc`
  closes and clears the highlight. Stepping lands on the **line** the match is on,
  not the start of its message: the largest real message is 38,782 characters, so
  message-granular stepping would leave the viewport unmoved. That row is
  **re-derived every render, never stored** — which is what lets it survive a
  rewrap. A jump from [§11.2.1](#1121-the-message-level-search-screen) lands on
  its match by the same rule: the row is found by the frame that highlights it.
- Matching runs over **what is drawn**, which is what lets the counter equal the
  highlights. Two honest consequences: it also finds words inside "thoughts" and
  tool cards, which the full-text index deliberately does not cover, so
  *highlighted* does not mean *this is what the index matched*; and it cannot find
  text the renderer reshaped (a LaTeX formula turned into unicode, a mermaid
  diagram replacing its source) or deliberately does not show (HTML attribute
  names and values, §11.4) — the same boundary as the jump highlight. **Measured**
  on the real corpus rather than assumed: 65 of 186 805 searchable words (0.035%),
  across 20 messages of 1213 — and they are LaTeX command names (`rightarrow`),
  mermaid syntax and hex colours, and markup tokens, none of which anyone searches
  for. That measurement is why threading source ranges through the renderer to
  close the remainder was **rejected**, not deferred.
- The search closes when the chat is re-activated (`Ctrl+E`, `Ctrl+R`, a rewrite
  round, a jump from the results screen all rebuild the feed and renumber it).

### 11.4. Markdown, CoT and tool blocks, LaTeX

> Implementation: **our own renderer on `pulldown-cmark`** (`shared/markdown.rs`),
> see [ADR 0003](docs/decisions/0003-own-markdown-renderer.md). `tui-markdown`
> (ADR 0001) was dropped: it doesn't support tables and math, and ignores the theme.

- Markdown rendering is our own walker over `pulldown-cmark` events (`render(input,
  width, palette)`). Text only (no graphics) — important for JupyterLab terminal
  compatibility. Colors come from the theme (`Palette`); code-block highlighting is
  `syntect`, whose theme **is itself built from the same `Palette`**
  (`build_code_theme`: scopes → semantic roles, text/comments — gray, scaled by
  background lightness `Palette.dark`), so highlighting stays consistent with
  dark/light/auto.
- **Which languages highlight.** syntect's bundled set is a snapshot of Sublime
  Text's defaults — 75 syntaxes, missing most of what a model actually tags a block
  with. So real `.sublime-syntax` grammars for 22 more languages (Zig, TypeScript,
  TOML, Dockerfile, PowerShell, Swift, Kotlin, SCSS/Sass, GraphQL, Terraform, Elixir,
  Solidity, Julia, Nix, Dart, Protobuf, CMake, nginx, Vue, Svelte, Nim) are
  **vendored** in `syntaxes/`
  and compiled into the binary's syntax dump at build time (`build.rs`); each is
  pinned to an upstream commit with its licence in `syntaxes/SOURCES.md`, refreshed
  by `python tools/fetch_syntaxes.py`. A label the set still doesn't know is mapped
  to a close relative where one exists (`canonical_lang`: `jsx → js`, `tsx → ts`,
  `hcl → tf`, `v → go`, `jsonc → json`, …) — partial highlighting beats grey text — and otherwise falls back
  to the unhighlighted rectangle below. See docs/history/vendored-syntaxes.md.
- The full typical LLM markdown output is supported: headings, lists, blockquotes,
  inline/block code with highlighting, links (autolinks `<url>` don't duplicate the
  URL), images (alt text + URL), **tables** (native box-drawing rendering with
  "water-fill" smart column layout for the panel width; cell content wraps by word,
  and if space is tight — a horizontal clip with "…"; `<br>` inside a cell — a line
  break; optional **horizontal separators between body rows** `├─┼─┤` —
  the `interface.table_row_separators` setting, a toggle in the "Interface" section,
  off by default (a compact look, with a separator only under the header); enabling
  it gives a "grid" look). A code block's info string (` ```rust,no_run `)
  resolves the language from the first token; `---` stretches across the panel width.
- **A code block with no highlighting is a rectangle.** Such a block (no language, or
  one syntect doesn't know — ` ```text `) is drawn on a reverse-video background, and
  that background used to follow the ragged right edge of each line. Its rows —
  fences included, they are the rectangle's top and bottom edge — are now padded to
  one width: the **block's own** (its widest line **plus one blank column** on the
  right, so the text doesn't run into the background's hard edge), capped by the
  panel and not stretched to it, the same rule tables follow. There is deliberately
  no matching column on the left: the code's own indentation stays aligned with the
  fence markers and the surrounding prose. A line longer than the panel is
  wrapped **by the renderer**, so the block stays square instead of leaving a ragged
  tail row for the feed's re-wrap to produce (and that re-wrap becomes a no-op, as it
  already is for tables). The fences' `DIM` sits on their span rather than on the
  line, so the padding takes the background without the dimming and the edges match
  the body. A **highlighted** block is deliberately left alone: the syntect pipeline
  only carries foreground color (`build_code_theme`), so it has no background — there
  is no rectangle to square off.
- **That background is a setting** — `interface.code_block_background`, a choice in
  the "Interface" section: **`inverted`** (default) is the reversed rectangle above;
  **`normal`** draws no background at all — the text in the code colour a
  highlighted block gives unscoped text (`code_text`), between its `DIM` fences, so
  an unhighlighted block looks like a highlighted one without the colours, and
  nothing is padded, since there is no rectangle to square off. It covers both roads
  to that look — a block in no known language and a ```` ```mermaid ```` block shown
  as its source — and so the moment the setting exists for: a diagram's source
  **while it streams** (below), which on the inverted background is a bright block
  that a moment later becomes a diagram with no background. The animated demo is
  drawn with `normal` for that reason ([docs/research/demo-reel.md](docs/research/demo-reel.md)
  §10). Inert where there is nothing to choose: a highlighted block, and the
  monochrome mode (§11.6), where the block is its fences either way. Read leniently:
  a value this version does not know reads as `inverted` and is logged, rather than
  failing the file (§12.2).
- **Raw HTML**: *inline* HTML (`<strong>x</strong>` inside a paragraph) has always
  rendered its text, because pulldown-cmark delivers that text as ordinary `Text`
  events. A **block** of raw HTML does not — it arrives as opaque chunks — and used
  to be dropped whole, so a pasted `<table>` rendered as *nothing at all*, prose
  included. Now its **text** is shown (`shared/markdown/html.rs`): tags stripped,
  `<script>`/`<style>` content dropped (it is not prose), entities decoded,
  whitespace collapsed, block elements ending the line and table cells separating
  words, `<img>` printing alt + URL exactly like a markdown image. Deliberately not
  the markup itself (a 30-row table would become a wall of tags) and not a
  reconstructed table (a much larger feature that would still need this fallback);
  attribute names and values are markup and stay off screen. Not an HTML parser —
  no tree is built, so malformed markup degrades into text rather than an error.
- **Mermaid diagrams** (` ```mermaid ` blocks) are rendered as text graphics
  (the `mermaid-text` crate ≥ 0.58.0 — 0.56.1 carries our own upstream multi-byte
  fix, and up to 0.57.0 a flowchart box holding a lone `/` or `\` panicked, which
  closed the app; [research doc](docs/research/mermaid-ascii-rendering.md)) — the
  `interface.render_mermaid` setting, a toggle in the "Interface" section, **on by
  default**. The rule is a **hard fallback rather than clipping** (a diagram with
  cut-off arrows is unreadable, unlike a clipped table): only a whitelist of
  flowchart/sequence diagrams is rendered, and only when it fits entirely within the
  panel width (the crate's `max_width` is only a post-check hint); any failure
  (garbage from the model, a truncated stream, another type, overflow) prints the
  source as a code block **byte-for-byte identical to the toggle being off** — the
  worst case equals prior behavior. In compat mode (§11.6) the diagram is drawn with
  ASCII glyphs. **Streaming without flicker**: a block with an unclosed fence (the
  server is still writing the diagram) is shown as source — fence closure is checked
  against the source itself (CommonMark extends an unclosed fence to the end of the
  document, so at the parser-event level truncation is indistinguishable from a
  complete block, and a valid-looking partial fragment would otherwise render as a
  partial diagram); once the closing fence arrives, the feed cache recomputes the
  message and swaps the source for the diagram — a single "source → diagram"
  transition per block.
- **Unicode approximation of LaTeX — only inside math delimiters**
  (`$…$`/`$$…$$`; the `\(…\)`/`\[…\]` forms are normalized to these; code spans and
  fences `` ``` ``/`~~~` are skipped). The parser strips the delimiters. Substitutions: arrows,
  relations/operators, Greek letters (incl. `\var…`), fractions (`\frac`/`\dfrac`/
  `\tfrac`→`a/b`), `\binom{n}{k}→C(n, k)`, roots (`\sqrt{x}→√(x)`, `\sqrt[3]{x}→∛(x)`),
  fonts (`\mathbb{R}→ℝ`, `\mathcal`/`\mathfrak`; BMP only), text wrappers
  and accents (`\text`/`\vec`/`\overset`/…→content/base argument), operator
  names (`\log`/`\sin`/…→as a word), `\left`/`\right` (stripped, an "empty" delimiter
  `.` is swallowed), `\pmod{n}→(mod n)`, letter and numeric super/subscripts
  (`x^2→x²`, `x_i→xᵢ`, `x^T→xᵀ`; an unmappable group → `^(…)`/`_(…)`).
  **Environments** `\begin{aligned}…\end{aligned}` (and `cases`/`pmatrix`/…) are stripped:
  `\\` — a line break (a real one in block `$$…$$`, "; " in inline math), `&`
  (alignment) is removed, boilerplate `\label{…}`/`\hline`/… is dropped. An unrecognized
  brace command **keeps its braces** (`\boxed{x}` stays readable, isn't run together).
  "Bare" commands outside the delimiters are **left untouched**; price ranges
  `$5-$10` aren't swallowed by the math extension. Full LaTeX and image rendering are
  **not implemented**.
- **`highlight_code(code, lang, palette)`** — highlights a code block **without the
  surrounding ` ``` `** and without wrapping, using the same theme-consistent palette
  (`build_code_theme`) as fenced blocks. Used by the feed's tool cards (§11.3) for
  tool arguments/results (`python_exec`, `fs_read`/`fs_write`); an unrecognized
  language → plain text with no highlighting.
- **The renderer knows nothing about the search highlight** (§11.2.1): a jump's query
  is applied by the feed *on top of* the rendered lines, matching their text and
  re-splitting their spans — no `highlight_ranges` threaded through `writer.rs`/
  `latex.rs`/`table.rs`/the mermaid path, which is what keeps it cheap. It is applied
  **before** the feed's wrap, since `wrap::wrap_line` carries per-character styles
  through. The flip side is stated in §11.2.1: everything this section *transforms* —
  LaTeX substituted into unicode, a mermaid diagram drawn in place of its source — no
  longer contains the query as text, so the highlight will not find it.

### 11.5. Input and editing, spellcheck

- **Input/editing**: a **custom multiline widget** (`widgets/input_box.rs`, [ADR 0001](docs/decisions/0001-ui-crates-ratatui-030.md)) — for a new message and for editing existing messages in place. Off-the-shelf crates (`tui-textarea`/`ratatui-textarea`) are incompatible with ratatui 0.30 and don't support highlighting arbitrary ranges — hence a custom widget.
- **The input box's height** follows its text, counted in wrapped rows: from one row up to **`interface.input_max_rows`** (Settings → Interface → Appearance, *Input box height*; `6` by default — the value that was hard-coded before the setting, `1–50`, an entry outside the range is clamped rather than refused, and a hand-edited `settings.json` is bounded the same way when read). Past the ceiling the text scrolls inside the box, which keeps the cursor in view and draws a scrollbar on its right border. The ceiling is a wish, not a guarantee: the box — border included — **never takes more than half the window**, and a bare box, in a window too short for its border, no more than a third ([11.1.1](#1111-small-windows)). Without that cap the layout would honour any ceiling at the feed's expense: a 20-row window with a ceiling of 50 was measured to leave the chat one visible line. And it takes no more than the feed's minimum rows, the banner and the status bar leave — the chat's rows are arithmetic, not the layout solver's ([11.1.1](#1111-small-windows)). The default is unchanged on any window of 16 rows or more; the impersonation preview (§11.8), which stands in the same row, follows the same rule, and a changed setting applies at once (`screens/chat/render.rs::input_height`).
  - The `spellbook` engine (Hunspell dictionaries from the `dictionaries/` directory at the data root; in non-portable mode — with a fallback lookup in the portable layout `data/dictionaries/` next to the binary, where an installer/package puts them).
  - **The data root's `dictionaries/` is created at startup when it is missing** (`Paths::ensure_dirs`), with a `README.txt` in it written in the interface language: the `*.aff` + `*.dic` naming convention, where ready-made dictionaries are published, and that a dictionary added under a bundled one's name replaces it. Under a `system`/`path` install the bundled dictionaries sit next to the binary — a program folder the user should not write into — so without this the data root had no `dictionaries/` at all and adding one had no obvious place. The file is written **only** on creating the directory, so deleting or editing it sticks and a portable install (where the directory arrives with the dictionaries in it) is left untouched; it is not a dictionary, the loader reads `*.aff`/`*.dic` pairs and ignores everything else.
  - A word is correct if accepted by **at least one** active dictionary (support for mixed ru/en text).
  - Segmentation — our own letter-run scanner (accounting for apostrophes/hyphens); checking runs in the background (`tokio`) with a ~300 ms debounce.
  - **A combining mark belongs to the letter before it, and is not a spelling.** `U+0300–U+036F` (the Combining Diacritical Marks block) counts as in-word, so a stressed `И́стинно` — the sign every Russian source uses, and what `Alt+0769` types — is one word rather than `И` plus `стинно`; and a word that fails as typed is looked up once more with its marks removed. `char::is_alphabetic` is false for every one of those marks, so without the rule a letter run ended at the stress and the check went **wrong in both directions**: correct text underlined (`чуде́сный ве́чер` drew three underlines), and a real error hidden whenever both halves happened to be words (`за́мок` passed as `за` + `мок`). The order matters — as typed first — so `en_GB`'s precomposed `café` (`U+00E9`) is answered by its own entry; the fallback is safe because the three bundled `.dic` files hold **zero** combining marks, so it can only accept what the first lookup rejected. The mark is ignored, never the spelling under it: `харашо́` is still flagged, as the whole word, once. Suggestions are asked for the unmarked word (no entry carries a mark to match), so a correction lands unstressed; "add to dictionary" stores the unmarked form, and one add therefore covers every placement of the stress. The same rule repairs a `ё` typed decomposed (`е` + `U+0308`, as pasted from a macOS-authored source). Stress **placement** is not validated — `мол́око` is as correct as `мо́локо`; that needs an accentuated dictionary. `е`/`ё` needs nothing of its own: the bundled `ru_RU` accepts the `е` spelling of every one of its 7347 `ё` stems, while still flagging the hypercorrections (`афёра`, `опёка`) — see [docs/research/spellcheck-stress-marks.md](docs/research/spellcheck-stress-marks.md). <!-- cyrillic-ok: the examples are the evidence -->
  - **URLs and email addresses are skipped whole** (`features/spellcheck/segment.rs`): an address isn't prose, and its host and path fragments would otherwise be underlined word by word — noise on exactly the text a user pastes rather than types. Recognized by a heuristic over four shapes: an explicit scheme (`https://…`, matched anywhere in the token, so `(https://x)` counts), a `www.` prefix, a bare domain (`example.com/path?q=1`, `example.com:8080`) and an address (`user@example.com`, `Name.Surname+tag@mail.example.co.uk`, with an optional `mailto:`) — with surrounding punctuation trimmed. A bare domain additionally has to be **lowercase ASCII**: that restriction is what keeps a run-on sentence (`end.Next` and its Cyrillic equivalent — a missing space after a period, a common typo) from reading as a domain and silently switching the check off for it. After an `@` the shape is already unambiguous, so there the host may be written in any case. A bare `@` isn't enough: a mention (`@username`) has no domain and stays checkable. The skip is in segmentation, so it covers both the underlining and the suggestions popup (`Ctrl+G`); file paths are not covered.
  - **Rendering errors in the TUI**: incorrect words are highlighted with a style (`UNDERLINED`/color) in the input area; a **suggestion popup** (a hotkey on the word under the cursor) offers options from `Suggester` + an "Add to dictionary" item.
  - A personal dictionary — `personal_dictionary.txt` (global), grown at runtime (`Dictionary::add`).
  - **Rendering underlines** — solved by our own input widget ([ADR 0001](docs/decisions/0001-ui-crates-ratatui-030.md)): errors are drawn per-span with `UNDERLINED`/color over our own `InputBox`, with no dependency on a third-party diagnostics API.
- **Cursor navigation over a wrapped line**: `↑/↓` move by **visual row** (a
  wrapped line's parts are separate rows), keeping the column across short rows
  (goal-column). `Home`/`End` act on the visual row first, and **pressing them
  again** — when the cursor is already at that stop — goes on to the whole
  **logical** line (the rule of large editors: the row is what you see, the line
  is what you edited). `Home` has one more stop ahead of those, the one editors
  call "smart home": **the first non-whitespace character**, so an indented line
  is entered at its text rather than at its indentation. The full ladder, nearest
  first: the row's text → the row's start → the line's text (only when that lies
  *before* the row's start, i.e. from a later row of a wrapped line — otherwise
  it is already the row's own text stop) → the line's start; stops that coincide
  collapse, so an unindented line keeps exactly the two steps. `End` has two
  stops (the row's end, then the line's) — trailing whitespace is not a thing
  worth a stop. The step is chosen by the cursor's **position** rather than by
  counting presses: no state to reset in the many other places that move the
  cursor, and it also does the useful thing when the cursor reached a stop by
  typing. The last stop stays put (the whole text is `Ctrl+Home`/`Ctrl+End`); a
  row that is entirely whitespace has no text stop. In **single-line** mode
  (settings fields, chat rename) `Home`/`End` always span the whole value — a
  path or URL that starts with an accidental space is easier to fix from column
  0. Before the first render the wrapping isn't known (the width comes from the
  last render), so everything falls back to the logical line.
- **Word-wise movement and deletion** (`Ctrl+←/→`, with `Shift` — selection;
  `Ctrl+Backspace/Delete`; `Alt` does the same, as Option does on a Mac, where
  macOS takes `Ctrl+←/→` for its Spaces — and `Alt+b`/`Alt+f`, which
  Terminal.app sends for Option+←/→, move by words too; an `Alt`+character is a
  meta-prefixed key and is never typed — docs/research/macos.md §4.4) go by
  **three classes** of character: whitespace,
  word characters (letters, digits and `_`) and everything else that is drawn
  — punctuation, symbols, emoji. A press skips whitespace and then the **one
  run** it meets, a word or a run of punctuation: `Ctrl+←` lands at that run's
  start, `Ctrl+→` past its end. So from the end of `test1, test2,` the stops
  leftward are *before the comma* (the end of `test2`), *before `test2`*,
  *before the first comma*, *the line's start*; however many marks stand
  together (`test2?!..`), they are one stop. The rule is the one code editors
  use. Until 2026-09-28 there were two classes — whitespace or not — so
  punctuation travelled with its word, and the end of a word that a comma
  follows, the place a sentence is most often amended at, was reachable only
  character by character. All four keys share the one definition
  (`widgets/input_box.rs::word_left`/`word_right`): deleting by word removes
  exactly what moving by word would have crossed. A **grapheme cluster** is
  classified by its first character, so what rides on a base never ends a run —
  `char::is_alphanumeric` is false for a stress mark (`U+0301`), and a
  per-scalar rule would stop the cursor between a letter and its mark, inside a
  cluster. This is deliberately **not** spellcheck's segmentation (above): there
  an apostrophe or a hyphen between letters is part of the word, digits are not
  letters and a URL is skipped whole — that answers what is looked up in a
  dictionary, this answers where the cursor stops, so `well-known` is one
  checked word and three stops. Movement crosses a line boundary as its own
  step (the end of the previous line, the start of the next); deletion there
  joins the lines, as the plain key does.
- **Emoji picker popup** (`Ctrl+B`): a grid of popular emoji, arrow-key navigation, `Enter` inserts the selected one into the input box at the cursor (safe for multi-scalar clusters like `❤️`/`👍🏽`), `Esc` closes it; the popup remembers the last choice. Any action in the popup (moving the selection or closing it) requests a **full redraw** from the loop: a wide emoji occupies two cells, and when the glyph leaves its spot, `ratatui`'s per-cell diff doesn't repaint its **trailing** cell (in both buffers it's a default space), and the terminal doesn't clear the second half of a wide glyph itself — a "hanging" fragment was left on screen (visible via the selection background). The full redraw uses the same "sentinel buffer" technique as scrolling the feed with VS16 emoji (§11.3) — it rewrites every cell without `ESC[2J`, i.e. without flicker. **The popup's own emoji set is kept free of VS16 clusters** (`❤️`/`✌️` were replaced with `💖`/`🤞`; the "exactly 2 columns, no U+FE0F" invariant is pinned by a gate test): for VS16, `ratatui` additionally sends the glyph's trailing cell to the terminal, and the `crossterm` backend tracks position by cell number without accounting for its width — that trailing write happens without a `MoveTo`, lands one column to the right, and shifts the rest of the row (an adjacent wide emoji goes dark, the popup's border drifts). Under a full redraw, where "changed" cells are all of them, this shows up on every frame.
- **Line breaks on unix terminals**: the legacy encoding sends the same CR for both `Shift+Enter` and `Enter`, so on a "bare" terminal a line break was unavailable. On unix, `runtime` enables the **kitty keyboard protocol** at the `DISAMBIGUATE_ESCAPE_CODES` level (`crossterm::event::PushKeyboardEnhancementFlags`) if the terminal supports it (`supports_keyboard_enhancement()`) — then modifiers on special keys (`Enter`/arrows/…) are reported, `Shift+Enter` is distinguishable from `Enter`, and `Shift`+arrows from plain arrows (bringing keyboard selection to life). Flags are cleared on exit and in the panic hook. Printable input and a lone `Shift`+character aren't touched by the protocol (text comes through as-is) → the layout-independent Ctrl-shortcut parsing and typing `?`/emoji don't regress. Not needed on Windows (the Console API reports modifiers). For terminals **without** the protocol — **`Alt+Enter`** gives the same line break (it arrives as `Enter`+`ALT` via the meta-prefix `ESC`, recognized even on legacy terminals); and **`Ctrl+J`** — a line feed, which crossterm reads as `Ctrl+J` in raw mode, so every terminal delivers it; all three are accepted in every multiline field (chat, the system message/greeting in settings, the self-model editor, a note's text) through one predicate, `shared::keys::is_line_break`. **The footer names the chord that this terminal can deliver**, not the one we would prefer: `shared::keys::newline_chord(NewlineKey::Auto)` answers `Shift+Enter` when a modified `Enter` is reportable (Windows, or a unix terminal that took the protocol push), `Alt+Enter` when it is not, and `Ctrl+J` in macOS's Terminal.app (`TERM_PROGRAM=Apple_Terminal`), where Option is not Meta by default and `Alt+Enter` is a bare CR too (docs/research/macos.md §4.4); `app/runtime` records the answer once, next to the push decision, and the two footer strings (`ui.chat.input.idle`, `ui.editor.multiline_footer`) interpolate it as `{newline}`. The terminal that made this necessary is **Konsole**: its default keytab answers `Shift+Return` with `\EOM` (SS3 `M`), crossterm's unix parser has no arm for that final byte and its `Err` branch clears the buffer, so the keypress yields no event at all — and no released Konsole (≤ 26.04) answers `CSI ? u`, so the protocol cannot rescue it either. See [docs/journal/ui-input.md](docs/journal/ui-input.md), "the line-break hint names the chord the terminal can deliver". **The answer can be overruled** — `interface.newline_key` (Settings → Interface → Behavior, *Line break key*): `auto` (the default, the guess above; its row reads `auto (Alt+Enter)`, the chord it stands for), `Shift+Enter`, `Alt+Enter`, `Ctrl+Enter` or `Ctrl+J`. The guess is about the terminal the app talks to, and that is not always the one the person types into: **Windows Terminal over SSH** to a unix host answers no kitty protocol before 1.25, so the guess is `Alt+Enter` — which Windows Terminal keeps for toggling full screen, and so never passes on. A chosen key is named by every footer as it is, deliverable here or not, and **adds to the fallbacks rather than replacing them**: `Shift+Enter`, `Alt+Enter` and `Ctrl+J` break the line whatever is chosen (`is_line_break(key, chosen)`), so a hand used to one of them never sends a half-written message. The one chord a choice adds is `Ctrl+Enter`: chosen, it breaks the line (reported as such on Windows and under the kitty protocol; Windows Terminal 1.24 over SSH sends it as a line feed, which is `Ctrl+J` and breaks the line under any choice — measured); under any other choice it sends, as it always has — a bare CR on a legacy xterm-like terminal, where it cannot be told from `Enter` at all. The chat screen reads the choice from its settings snapshot, the settings screen from the configuration being edited (a key chosen a row up applies to the next editor opened), `F3` and the notes take it when they open, and `mindfork keys` reads it from the raw `settings.json` (`NewlineKey::from_settings_json`), naming it as the settings' choice. **A choice the terminal sends as a bare `Enter` is marked, not refused**: measured on Windows Terminal 1.24 over SSH, `Shift+Enter` arrives as the CR a bare `Enter` sends — the app cannot tell the two apart, and a footer naming it promises a send. Where the guess itself knows this (`shared::keys::sent_as_enter`: `Shift+Enter` when no modified `Enter` is reported, `Alt+Enter` in Terminal.app), the settings row and its menu read `Shift+Enter (this terminal sends it as Enter)`; the choice is kept, because the same settings serve a terminal that delivers the chord, and the footer names it as chosen. `Ctrl+Enter` is never marked: a legacy xterm sends it as CR, Windows Terminal as LF, and nothing here tells the two apart. The value is read leniently (an unknown one is `auto`, with a line in the log), so a key a later version adds does not fail the file.
- **`mindfork keys`** shows each key as the app receives it, for checking a
  terminal ([docs/research/macos.md](docs/research/macos.md) §13.4, §13.9).
  - **Setup and reading.** The terminal is put into the app's own key modes
    (`runtime::enable_key_modes`). Input is read in the app's own batches
    (`runtime::read_batch` + `chunk_batch`): presses only — no key releases,
    no pointer movement with no button held — and a burst of text keys counts
    as one paste.
  - **Each line** is the event as crossterm reports it, plus what the chat's
    input box does with it. The outcome is sketched on a box that starts every
    key from `one two |three` (`|` the cursor, `«…»` a selection, `⏎` a line
    break). The sketch runs through the real `InputBox::on_key` and
    `keys::is_line_break`.
  - **The header** names the OS and the terminal's variables (`TERM_PROGRAM`,
    `TERM_PROGRAM_VERSION`, `TERM`, `COLORTERM`, `WT_SESSION`), whether the
    kitty protocol was answered, and the line break the footer names.
  - **Keys and output.** `Ctrl+Q` or `F10` quits, and `Ctrl+W` switches mouse
    capture. `--output FILE` also writes the lines into a new file; an existing
    one is refused.
  - **No side effects.** It creates no data root and no log.
- **The editing mode** (`/edit N`, `↑` in an empty box — §11.7;
  [docs/research/message-edit.md](docs/research/message-edit.md)): the input box
  becomes a message's editor, as in a messenger.
  - **Two boxes, two histories.** The box being typed in is set aside whole — its
    text, cursor, selection, undo and redo history — and the edit gets a box of its
    own whose history starts at the message's text (`std::mem::replace`). `Ctrl+Z`
    stops at that text; `Enter` (keep) and `Esc` (cancel) both give the set-aside box
    back exactly. The message's text is never the chat's draft: the draft flush reads
    the set-aside box, and what is typed while the editor is on its way stays the
    draft's.
  - **What says so.** The title reads `editing #N · {line break} newline · Enter keep
    · Esc cancel` (`editing #N, the reply's last part` for a reply of several rounds);
    a box drawn without a border shows the tag `editing #N`. The border and the title
    are drawn in the accent colour, the feed marks the message's rail, and the status
    bar's `Esc` hint reads *cancel edit*.
  - **What is held.** A command typed in the mode is text. Keys that would leave the
    chat or change it — `Ctrl+N`, `Ctrl+P`, `Ctrl+R`, `Ctrl+E`, `Ctrl+U`, `Ctrl+L`,
    `F3`, `F4`, `F7`, `Alt+V`, a picture pasted, a click on a `chat://` reference or a
    variant's `‹2/3›` — are answered on the status bar's transient chip (*finish the
    edit first*), which the feed's position cannot hide; the bar leaves `Ctrl+N` and
    `Ctrl+P` out of its hints meanwhile. A click on `#N` writes nothing. Quitting
    quits, the edit not kept.
  - **What ends it.** A turn that starts by itself (a follow-up, the messenger) leaves
    the mode open and `Enter` says a reply is being written; another chat activated by
    the app ends the mode first and gives the box back.

- **Completing a command** ([docs/research/command-completion.md](docs/research/command-completion.md);
  `features/command_completion.rs`, `screens/chat/completion.rs`,
  `widgets/command_list.rs`). With `/` as the box's first character, a list of commands
  stands on the feed's last rows — up to eight, scrolling, as wide as the feed, which is
  neither resized nor dimmed — and the rest of the highlighted word after the cursor,
  muted. After the command the list has its subcommands, then the things it may name.
  - **`Enter` runs a line that is whole and completes one that is not; one press never
    does both.** A line is whole when a parser takes it without an error and its last
    word is not an unfinished one of a closed set; free text is always whole. Nothing is
    highlighted in a whole line, so a command typed whole runs on the press it always ran
    on, with a trailing space too. The list's legend says which it will be — *Enter
    complete* or *Enter run* — and the box's title gives its keys up to it meanwhile.
  - **The other keys.** `↑`/`↓` move the highlight, and a row moved to is what `Enter`
    writes in a whole line as well; `Tab`, and `→` at the text's end, complete and never
    run; `Esc` closes the list — the next one is the chat's — and leaves a line that is
    sent as a message, until the box no longer starts with `/` or `Tab` asks for the list.
    A click highlights a row, a double click is `Enter` there. Every other key does what
    it did.
  - **What matches.** A whole name, alone; else its beginning, then a part of it (from two
    letters on); else its letters in order (from three); else its beginning by the keys of
    the Russian layout; else a word of the row's own words or of the part of the
    description the list shows, in another grammatical form too. Within a tier the rows
    stand in the help tab's order. Beside free text (`/system`) the known words
    are offered by their beginnings alone, and nothing is highlighted.
  - **A command that cannot run now** — in a sub-agent transcript, while a reply is being
    written — stays in the list muted, with the reason for a description. **A word that is
    no command** gets one row that says so: the line would go to the model.
  - **One catalogue** (`features/command_catalog.rs`): a row per command and subcommand
    with its label, description and what may follow it. The help's *Commands* tab and the
    list are both drawn from it, and its tests hold it to the parsers: every row runs or
    waits for an argument as it says, every word of a usage line has a row.
  - **Where there is no room** — a feed under six rows, a window of seven or less — the
    list is not drawn and only the rest of the word is; `↑`/`↓` and the choosing go with
    it. The list never raises the window the chat needs (§11.1.1). The monochrome mode has
    no colour to tell the rest of the word by, so it is not drawn there.
  - **Two keys in one batch** read as a paste (above); with a command in the box a run of
    `Enter` is one `Enter` — the second would act on a line no frame has shown — and a
    `Tab` after letters completes. A paste the terminal reports as one is never keys.
  - **What a command names** (`features/command_values.rs`): the chat's files for `/file
    view|save|open|remove`, its stories, the knowledge base's sources, the profiles and the
    personas, the pictures waiting to be sent, the messages and the branches, the
    sub-agents at work. Everything after the command's words is the name, spaces and all,
    and the list is titled with the command's syntax.
    - **What is written reaches that thing alone**: its name, and its `#N` where the
      command would find another one by that name too. A name typed to its end is whole,
      though a longer one begins with it, and so is a number: its row stays in the list,
      the last look at what is about to be acted on. A beginning is completed, where
      `/new` and `/profile delete` used to take it.
    - **Found by** the tiers above over the name; a message, a branch and a sub-agent also
      by the words they say. A file the command would refuse is not offered (a picture to
      `/file remove`, an archive to `/file view`); a kind of `/tasks stop` that is not
      running is muted.
    - **`/story view|save` and `/subagents stop` with several to choose from** are not
      whole without a name. With none of a kind there is one muted row that says so.
    - **A folder of sources** is offered after them: `/rag remove <folder>` takes
      everything under it, and the row says how many that is.
    - **The files, the stories and the sources are the orchestrator's**
      (`AppCommand::CommandValues`): asked for once, when the family's word is typed, and
      again when one comes or goes; the answer names its chat. Until it is here the list
      is what it is for free text.
  - **A path** (`features/command_paths.rs`) — of `/file attach`, `/image attach`, `/rag
    add`, `/project attach`, and the one `/file save`, `/story save` and `/export` write
    to. What is typed up to the last separator is the folder, nothing typed the one the
    application was started in; the list is what that folder holds **for the command**:
    folders first, then any file, the pictures or the documents, with their sizes — and
    folders alone where the command takes a folder or writes a new file.
    - **Taking a folder enters it.** It is written with its separator, the one already
      typed, and nothing before it is changed. Where a folder is what the command takes
      (`/rag add`, `/project attach`, a place to write to) the line is whole at every step
      and `Tab` or `↓` go deeper; to `/file attach` a folder is a beginning.
    - **The path of a `save`** is completed only by the beginning of a folder's name: any
      other is a new file's, and runs.
    - **Listed only by their beginnings**: hidden entries (a dot, the attribute of Windows),
      `..`, and from an empty path `~` and the drives. **Not listed**: what the command's
      own parser would hand on as another path, what is neither a file nor a folder, the
      entries past 10 000.
    - **A row in the list's place** says that there is no such folder, that it cannot be
      read, that it has nothing for the command, or that it is being read.
    - **Read off the interface's thread and the orchestrator's loop**
      (`AppCommand::ReadFolder` → `AppEvent::FolderRead`), one folder at a time, when the
      path enters it. The frame waits for the answer up to 30 ms, so that the list does not
      close between two folders. **On Windows a path that names a server** (`\\host\…`) is
      never read before the line runs: asking a server signs the person in to it.
    - **`~`** is the home folder to all of these commands, not to the list alone
      (`paths::typed_path`), and a path keeps the spacing it was typed with.

### 11.6. The settings screen

Sections (a left-hand menu with a field count). Within a section, fields are laid out into
**semantic groups** (a group header `Group ────`, not navigable); values are
aligned in **one shared column across the whole section** — sized off the section's
longest label, with a floor and a cap: every group's values sit on one vertical line,
and an overly long label doesn't drag the column away — it raises it to the cap at most
and is itself clipped with `…` there, so the vertical holds unconditionally. Static
labels stay shorter than the cap (extra context moves into the group header); the ones
that reach it are data the app does not name — an MCP tool id `mcp__<server>__<tool>`
in the profile's tool list, an env-var name in a server's row — where the clipped tail
is still read out beside the value (the inline hint carries the bare tool name) and in
the hint panel below. Below the list — a **hint panel**:
the selected field's full value (paths/URLs, truncated with `…` in the list) + a description hint.
Its height is that of the **longest hint across the whole catalog** — every section and
subsection, not just the one on screen (bounded above — an MCP tool's description is
arbitrary server text — and below by the three rows it has always had): a hint clipped
mid-sentence is unreadable, a height following the *selected* field would shift the list
on every step, and a per-section height resized the panel on every section switch — one
terminal size and locale, one panel height. The full value shares the panel and gives way
to the hint (it is also visible in the list row; the hint is only here); whatever the
panel still cannot show whole — the preview of a huge value, a hint in a window smaller
than even the reserved rows — ends with a visible `…` rather than stopping as if the
text ended there.
Sections with **subsections** (Model/Sampling/Profiles) show them as a **tab strip** above the
fields (a pinned row `Assistant │ Impersonation │ …`, `←/→` switches the active
tab) — not as a row-field in the list. The hotkey footer is **contextual** (in "Profiles"
it adds `Ctrl+N`/`Ctrl+D`). **Field search `/`** — an overlay with a flat listing across
every section/subsection (matching against label/group/description; a breadcrumb "Section ·
Subsection › Group › Field  value"), `↑/↓` to select, `Enter` — jump to the field (switching
section and subsection), `Esc` — cancel.

- **Model/server** — a tab strip **Assistant │ Impersonation │ Embeddings │ Speech │
  Recognition** (the first three the app's servers, mirroring the status-bar chips; the
  speech slot is §11.9's, the recognition slot — what hears a voice note from the
  messenger — §11.13's); on the right of the section
  header — a **status chip** for the active subsection's server (`● ready` / `◐ connecting…`
  / `✕ not configured` / no connection with a reason): tweak the engine and see the effect
  without leaving to the chat. Mode (managed/external/openai/gemini/claude/grok/deepseek/openrouter —
  eight values in that order, for the popup and for `←/→` alike; impersonation
  has `shared` ahead of them); for managed —
  the *Server* group (the `llama-server` binary, host, port), *Model* (GGUF `-m`,
  context `-c`, `--jinja`), *Performance* (`-ngl`, *Batch (-b)* — empty is
  auto, 256 on a CPU-only host and on a Mac ([3.4](#34-managing-the-server-lifecycle)) —
  FlashAttn, `--no-mmap`),
  *Speculative decoding* (`--spec-type` + draft-model fields), *Advanced* (*Extra
  arguments* — raw `llama-server` arguments appended to the line, a flag one of the
  fields above writes or one of the kinds [3.4](#34-managing-the-server-lifecycle)
  lists refused with the editor left open; the embedder's managed section ends with
  the same field); for external —
  *Server* (URL, "Model (opt.)", the key fields; a URL whose **host** is
  `openrouter.ai` or a subdomain of it — a path or a query that merely mentions
  the name is somebody else's server — carries a hint that the gateway has a
  mode of its own, and nothing is moved for the user:
  [docs/research/openrouter-mode.md](docs/research/openrouter-mode.md), fork F12); for cloud —
  *Provider* (model, the key, API-key-env, base URL, and in the `openrouter`
  mode the attribution switch described below); and, in every mode of the
  assistant's engine, *Parallel sessions* — the section's `sessions`, how many
  request streams a turn may keep open at once (1 by default, so the main
  agent and its subagents take turns; managed launches `-np N --kv-unified`
  above 1, [§3.4](#34-managing-the-server-lifecycle), and a stream that
  would not fit the shared pool next to the open ones waits for room,
  [6.3](#63-client-side-agentic-loop) — the hint says so; the app's own
  background requests take the budget's silent lane, one at a time, whatever
  the count, and yield it to a stream of the turn's that would not fit
  beside them); for a managed or
  external `llama-server` the field's hint also says how many slots the server
  itself reports (`total_slots` on `/props`) — a hint, never the value. Beside
  it, *Parallel tool calls* — the section's `concurrent_calls`, how many of one
  reply's concurrent-marked tool calls run at once
  ([6.3](#63-client-side-agentic-loop)): **1** on managed and external (the
  sequential round, unchanged until raised) and **4** on the clouds, the
  gateway among them,
  routed to the active mode's section exactly as `sessions` is. Its hint
  reads *"How many tool calls of one reply run at once when they are reads;
  1 — one after another, as before. Only tools that change nothing and hold
  nothing run together — writers, commands, plugins and sub-agents keep their
  turn — and the results are recorded in the assistant's order. A fetch_url
  page summary counts against Sessions."*, followed by *"Tools that may run
  together: …"* naming the marked tools from the catalog — derived from the
  mark, so the hint cannot advertise what the rule keeps sequential. The
  impersonation and embeddings tabs have neither field: only the assistant's
  engine runs subagents or a tool round. The external **"Model (opt.)"** field
  is genuinely optional but not decorative: it is **sent as the request's `model`**,
  which is what a multi-model endpoint routes on (llama.cpp's router mode,
  LM Studio, LiteLLM, OpenRouter refuse a request without it), while a
  single-model `llama-server` ignores it. Left blank it sends no `model` key at
  all, and the app asks the server for the name instead (§11.3). The **Embeddings** tab is the dedicated
  embedding server for RAG/memory (mode + parameters). **Changing the model = restarting
  the server** — with a debounce (~1.2 s of quiet): a burst of quick edits to engine
  fields is coalesced into a single restart with the final values; the config saves
  right away. The restart is decided against what the server is **actually
  running**, not against the previous edit — so an edit and its undo (`Ctrl+Z`)
  cost nothing, while a genuine change still restarts.

  **Picking a model from the provider's own catalogue.** `Enter` on a model row —
  the assistant's, impersonation's or the embedder's, in the `openrouter`
  mode the speech slot's, and the video group's where the gateway is its
  provider (both below) — asks the provider what it
  serves and offers the list, with a filter line; its **first row is always "type
  a name by hand"**, the editor the field has always had, so no failure of the
  catalogue can trap the user in a list. The request goes out on that keypress and
  nowhere else (the app fetches no catalogue nobody asked for), the answer is kept
  for the visit to the screen, and `Ctrl+R` asks again. What the list shows is the
  **provider's own claim where it makes one** — Gemini's
  `supportedGenerationMethods`, xAI's `/v1/language-models`, Anthropic's chat-only
  catalogue — and **everything it lists where it makes none** (OpenAI publishes no
  capability field at all, nor does a `llama-server`), newest first where a
  creation date is published, with the entries the endpoint marks as retiring
  saying so: a claim the catalogue did not make is never invented, and a filter of
  our own would age exactly as a hint naming `gpt-4o` did. Where the endpoint said
  nothing, the list is **ordered** by what a name suggests — the models that look
  like image, audio or embedding ones sink to the bottom of a chat row's list, and
  the embedder's row gets the mirror — but **nothing is removed**: a guess of ours
  may cost a scroll, never a model that cannot be chosen. A pick is written
  **verbatim**, because on a multi-model endpoint that id is what selects the
  model; the one exception is Gemini's `models/` prefix, which the client appends
  itself. Managed mode has no picker — its row is a GGUF path on this machine — and
  where there is no list (no key, no answer, a body that is not a catalogue) the
  row is exactly what it has always been and says why
  ([docs/research/model-picker.md](docs/research/model-picker.md)).

  **The OpenRouter gateway's catalogue** is the one that says what a model *is*,
  and the one that needs no key. The source depends on the slot and on the key:
  the assistant's and impersonation's rows read **`/models/user`** when a key is
  configured — the account's own list, narrowed by the privacy and provider
  settings made there — and the public **`/models`** when none is, which makes
  this the one cloud whose picker opens before a key is entered; the embedder's
  row reads **`/embeddings/models`**. The base is the section's base URL where
  one is set. The role is the endpoint's claim
  (`architecture.output_modalities`: `text` → chat, `embeddings` → embedding),
  entries are newest first, an `expiration_date` is the "retiring" mark, and
  **`:batch` slugs are left out** — the gateway's Batch API under a model's name,
  which the endpoint itself refuses for chat (`404 … cannot be used with the
  chat/completions endpoint`), so leaving them out narrows on its claim and not
  on ours. A row shows the id and then the entry's **facts** in the order a
  choice is made in — does it fit, what does it cost, can it act: the context
  window (`200K`, `1.05M`, rounded **down**, since it is a ceiling somebody will
  plan against), the price of a million tokens in and out (`free` where both are
  zero; no price where the gateway publishes none, or `-1`, its "it depends"),
  and `no tools` for an entry that lists its parameters without `tools` — this
  application is driven by tools, so such a model chats and does nothing else.
  The facts take the place of the published name, which on this gateway repeats
  the id; the name is still what the filter searches
  ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §3.2, fork F7).

  **The Speech tab in the `openrouter` mode** shows, in this order, *Model*,
  *Voice*, *User voice*, *OpenRouter API key*, *OpenRouter API key (env)*, *Base
  URL (opt.)* and *Name the app to OpenRouter*, then *Speech rate* and the three
  behaviour toggles every speech mode has
  ([11.9](#119-speaking-messages-aloud-tts)). There is **no *Instructions* row**
  in this mode — OpenAI and Gemini keep theirs: `instructions` is not a field of
  the gateway's speech route, which drops it with a `200` like any unknown key,
  so the value is never sent and a row for it would offer what no request
  carries. The *Speech rate* hint says, in every mode, that the rate is sent only
  where supported **and that a model may ignore it**.

  **It is the one speech mode with a list behind its rows.** `Enter` on *Model*
  lists the gateway's speech models — the first list the speech slot has ever
  had. The request is `GET {base}/models/user?output_modalities=speech` when a
  key is available, the account's own list, and the public
  `GET {base}/models?output_modalities=speech` when none is (measured: the same
  21 entries either way), so this picker too opens before a key is entered; the
  rest is every picker's — "type a name by hand" first, the answer kept for the
  visit, `Ctrl+R` asks again. A row shows the model's slug and **`voices: N`**
  where the model lists voices, and **neither a price nor a window**: the
  catalogue publishes a price without its unit, and the unit differs by model —
  measured, 50 characters spoken by `x-ai/grok-voice-tts-1.0` cost 50 × its
  `pricing.prompt`, a price per *character*, while Gemini's speech entries are
  priced per token — so "per 1M tokens" beside it would be the application's
  claim, and for most models a wrong one. `Enter` on *Voice* and on *User voice*
  lists **the voices of the model the *Model* row names** (`supported_voices`),
  out of the **same answer**: a voice belongs to a model, so one request serves
  all three rows for the visit. A model that lists no voice, or a name typed by
  hand that the list does not hold, has nothing to pick from, and there `Enter`
  opens the ordinary text editor. In the other three speech modes nothing
  changed — the *Model* and *Voice* rows are text fields: OpenAI's catalogue says
  nothing about what a model does, Gemini's native list calls its speech models
  chat models, and an external server is asked for one model or for none. The
  `external` speech mode's URL row, when its address is the gateway's (the host
  rule above), carries a hint **of its own**: speech through it needs the mode —
  an external server is asked for WAV, which OpenRouter refuses. The other
  slots' hint says their `external` section keeps working as it is, which for
  speech would be false
  ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §13,
  forks F7 and F12).

  **Name the app to OpenRouter** (`openrouter.attribution`, on by default) is a
  switch in the *Provider* group of every tab whose mode is `openrouter` — **one**
  field under five tabs, the Speech and Recognition tabs among them, and once more at the end of
  the Tools section's video group while its provider is `openrouter` — because
  it is the provider's and not a slot's. On,
  every request to the gateway — chat, embeddings, speech, a video, the key
  check, the question about the model and the picker's lists — carries
  `HTTP-Referer:
  https://mindfork.io` and `X-OpenRouter-Title: mindfork`: the application's
  site and its name, by which the gateway counts its public rankings, and
  nothing about the user. Off, neither header is sent by any of them. Changing the
  switch re-applies the slots that speak to the gateway and no others — a managed
  `llama-server` is not reloaded over a header it never sends — and the speech
  slot has nothing to re-apply: the client the next `/tts` builds reads the
  switch as it stands. The video client is built with the tool registry, so
  while the video slot speaks to the gateway a change of the switch rebuilds the
  registry (below). It is a switch at
  all because it is the one thing this application says about itself to a
  provider ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md),
  fork F5; [PRIVACY.md](PRIVACY.md) §3.1).
- **Sampling** (a tab strip Assistant/Impersonation): parameters by group —
  *Basics* (temperature, top-k/p, max_tokens, seed), *Dynamic temperature*,
  *Diversity* (min-p, top-n-sigma, typical-p, adaptive-p, XTC), *Repeat penalties*,
  *DRY (anti-repeat)*, *Mirostat*, *Sampler order*, *Reasoning* (thinking,
  reasoning_effort). In a cloud mode, parameters unsupported by the provider are
  hidden; in the `openrouter` mode what remains is narrowed once more, to what the
  chosen model's catalogue entry lists ([8.1](#81-mapping-onto-the-openai-compatible-api)).
- **Tools**: only gates/parameters for tools — *Agentic loop*
  (`max_tool_rounds`, the subagent's per-reply token cap, whole-run time
  limit and parallel runs — `subagent_max_tokens`, `subagent_run_timeout_secs`,
  `subagent_parallel`; the background runs — `subagent_background`,
  `subagent_background_wake`, `subagent_background_max`), *Web search*,
  *Python* (a switch + the path), *Video (YouTube)* (who watches, and with
  what — below), *Image generation* (below), *Files* (access + a sandbox
  directory), and last *Story writing (experimental)* — `story`, off, then *Story:
  writer* (`story_writer`: the chat's model, or a cloud) and, for a cloud, its model —
  `Enter` lists the provider's chat models —, that provider's API key and, under
  `openrouter`, *Name the app to OpenRouter*; then `story_run_timeout_secs`, `story_budget_tokens` and `story_budget_usd`
  ([9.16](#916-the-story-tools-fabula-experimental)).

  **The *Image generation* group** ([9.15](#915-drawing-a-picture-image_generate))
  opens with its switch, off, then *Provider* (`image_gen.provider`), and the rows
  under it are that provider's: *Model*, *Quality* (OpenAI: `low` … `max`, `auto`;
  xAI: `low`, `medium`, `auto`) or *Size* (Gemini and the gateway: `512`, `1K`,
  `2K`, `4K`), *Show the picture to the model*, *Pictures per turn*, the provider's
  API key and its variable — and, under `openrouter`, *Name the app to
  OpenRouter*. Each provider keeps its own model, quality and variable across a
  switch. Under `openrouter`, `Enter` on *Model* lists **the gateway's models that
  draw** (`GET {base}/images/models`, public, the same list with a key): newest
  first, a row the model's slug alone — the list publishes no price, which is
  behind one request per model — marked *new pictures only* where its entry takes
  no picture to change, and the six models that answer in SVG alone left out on
  their own entry's word. The rest is every picker's: "type a name by hand"
  first, the answer kept for the visit, `Ctrl+R` asks again. OpenAI's, Gemini's
  and xAI's *Model* rows stay text fields.

  **The *Video (YouTube)* group** opens with *Provider* (`video.provider`:
  `gemini` or `openrouter`, [9.9](#99-watching-a-youtube-video-youtube_watch)),
  and the rows under it are that provider's. With `gemini`: *Provider*, *Model*,
  *Input resolution*, *Max video length (min)*, *Gemini API key*, *Gemini API
  key (env, opt.)*. With `openrouter`: *Provider*, *Model*, *Max video length
  (min)*, *OpenRouter API key*, *OpenRouter API key (env, opt.)*, *Name the app
  to OpenRouter*. There is **no *Input resolution* row through the gateway** —
  it carries none. The *Model* row and the row of the key's variable read and
  write the section of the provider chosen, the key row addresses the key of
  whoever watches, and the hints of the model row and of the ceiling row are the
  provider's own: through the gateway the ceiling's says that the whole video is
  measured, even when a segment is asked for.

  **`Enter` on its *Model* row lists the models that take video** — through the
  gateway only; with `gemini` the row is the text field it was, since Gemini's
  own catalogue says nothing of video. Without a key the request is the public
  `GET {base}/models?input_modalities=video` (85 entries, 72 once the `:batch`
  twins are left out). With a key it is the account's whole list,
  `GET {base}/models/user` — which, measured, **does not take that filter**: 461
  entries came back, not 85 — narrowed by the application by the
  `architecture.input_modalities` each entry publishes (70 on the measuring
  account). That is still the provider's claim, applied here because its filter
  was not; an entry that lists no inputs at all is silence, and stays. **The
  Gemini family opens the list** (`google/gemini…`, aliases `~google/gemini…`
  included) and the rest follow in the gateway's order: that only Gemini takes a
  YouTube *link* — the others go to download it and refuse
  (`qwen/qwen3.6-flash`: `400 "Missing Content-Length of multimodal url"`,
  `google/gemma-4-31b-it`: `Invalid image URL: content_type='text/html'`) — is
  this project's measurement, which may **order** a list and never **narrow**
  it. A row shows the window and the price per 1M tokens, as a chat model's row
  does, and does **not** mark a model that takes no tools: a model that watches
  is asked to describe, not to act. The rest is every picker's — "type a name by
  hand" first, the answer kept for the visit, `Ctrl+R` asks again.

  **What rebuilds the video client.** It lives in the tool registry, so the
  registry is rebuilt by what the client is built from: any change of `video`, a
  change of the key of the provider that watches, and — while the slot speaks to
  the gateway — a change of `openrouter.attribution`
  ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §14,
  forks F7 and F10).
- **Memory**: *Knowledge base (RAG)* (chunk/overlap/cap sizes), *Notes*
  (auto-consolidation, "about self" observations in `note_recall`), *Self-model*
  (insight storage/injection, description target size, auto-reflection, the maintenance
  protocol).
- **Profiles** (a tab strip Assistant/Impersonation): CRUD (`Ctrl+N`/`Ctrl+D`;
  from the chat, **`/profile new|delete`** reaches the same two commands for a
  host that claims those keys, and always confirms a deletion — §11.7);
  profile picker, name,
  the *Persona* group (system message, greeting, the role names, the profile's
  *Voice* under the speech mode in force, §11.9), the *Companion* group — one
  switch per companion feature, each off by default (§10: *Time of messages*,
  §6.2; *Notes in the prompt* and *Earlier conversations in the prompt*, §6.6;
  *Follow-ups* with the quiet hours and the day's cap, §9.3.6; *Notify me*,
  §11.12; *Speak replies*, §11.9) — and **tool toggles grouped by
  meaning** (`features/tools/meta.rs`: Introspection / Memory and Knowledge /
  Outside World / Files / Utilities / Subagent / Conversation Control /
  Self-Model) with a short inline description and an "on/total" count in the group
  header. A built-in tool whose switch is a consent says what it lets the assistant
  reach in the bottom panel (`branch_read` and `branch_search`, [9.17](#917-parked-branches-branch_read-and-branch_search)).
  A tool that's **disabled by a global gate** (web/python/files) but
  enabled in the profile is marked in the warning color with a "disabled
  globally" hint — honestly showing that it's unavailable to the model.
- **Interface**: the *Appearance* group (**colour mode** and theme — see below,
  **legacy-terminal compatibility** — see below, table row separators, Mermaid diagrams,
  **the background of an unhighlighted code block** — `code_block_background`,
  inverted by default, §11.4, **the model's name next to the
  assistant's header** — `show_model_name`, off by default, §11.3, **the token
  counter's two notes** — `show_reasoning_tokens` and `show_cache_share`, both on by
  default, §11.1, §11.3, **the input box's
  height** — `input_max_rows`, 6 rows by default, §11.5, OSC 52 clipboard,
  **which end the self-model screen lists observations from** —
  `self_model_note_order`, newest first by default, [§17.7](#177-ui--the-self-model-screen-f3)),
  *Spelling* (spellcheck on/off, dictionary selection), *Behavior*
  (**the mouse** — `mouse`, `app` | `terminal`, `app` by default,
  the legacy terminal mode keeping it with the terminal and the row saying so,
  §11.3; **the line-break key** — `newline_key`, auto by default, §11.5; confirming
  `Ctrl+R`/`Ctrl+E`; **search in parked branches** — `search_parked_branches`, off
  by default, §11.2.1; **search in tool results** — `search_tool_results`, off by
  default, §11.2.1; **automatic chat titling** — after the user's
  message / after the assistant's reply (default) / off, §11.2), *Conversation
  copy (F5)* (what's included), *Notifications* (the terminal escape — OSC 777
  by default, OSC 9 or off — the bell, a ntfy topic and its token, whether the
  message's words go along; [§11.12](#1112-notifications)).

**Navigation** (a two-level focus: the section menu ↔ the field pane). In one
sentence: *the arrows change, `Enter` goes in, `Esc` goes out, `Tab` switches section.*
`Enter` is the **only** way into the field pane (`→` deliberately doesn't enter);
`Esc` is the only way out of it and always means "one level up" — from the field
pane back to the sections, from the sections out of the screen (the field editor,
the `Choice` popup and the `/` overlay already close into the pane the same way).
Inside the pane `←/→` mean exactly one thing — change the value or switch the
subsection tab — and never move focus. `Tab`/`BackTab` switch the section and
**preserve** the current focus (the field index resets). Rationale: while `→`
entered the pane, users built the model "`←` leaves it", but `←` has to cycle a
`Choice` value — and the first fields of most sections are `Choice` (the server
mode, the theme), so the intended return keystroke silently changed a setting that
is saved at once and restarts the server. The hotkey footer is **focus-contextual**
— that's where the model is stated. Inside the pane it is **field-contextual**
too, by the rule in [§11.1](#111-screens-and-navigation): `←→` is shown on a
`Choice`, `Space` on a `Toggle`, and `Del` only where a reset would change
something (never on profile/user data, and not on a row already at its default —
the same three branches, in the same order, that the reset itself takes). Which pane holds the focus is shown by a marker
in each title (`▸` on the sections, `◆` on the parameters): the glyph is always
drawn and only its **colour** moves — green for the pane that has the focus, muted
for the other. See docs/history/settings-navigation.md.

**Field editing.** For `Choice` toggle fields, `←/→` quickly cycles the value, while
`Enter` opens a **list popup** of every option (important for `--spec-type`,
modes, themes, the profile picker). Text/numeric fields are edited in an editor
(`Enter` commits) with **validation**: an invalid number (letters) doesn't close the
editor — the label turns red with a hint; a fix or `Esc` close it. An accent-colored
**`•` marker** on the left flags a field whose value differs from the default;
**`Del`** resets a field to its default (profile fields aren't affected).

**Undoing an edit** (`Ctrl+Z`, redo `Ctrl+Y`). Every commit is applied and saved
at once, so the screen keeps a stack of the edits made during **this visit** (it
is rebuilt on each `Ctrl+P`) and `Ctrl+Z` puts the previous value back, re-emitting
the same intent the edit produced. A run of edits to the *same* field is one step
(cycling past the value you wanted comes back in one press), and the cursor
**jumps to the field it reverted**, switching section and subsection if needed —
otherwise reverting a change made elsewhere would be invisible. Inside an open
field editor the same two keys stay the editor's own text undo. Not undoable, by
nature: an **API key** (the screen never holds it), **creating/deleting an
assistant profile** (owned by the orchestrator; deletion cascades over the
profile's chats) and **confirming an MCP catalog** (a trust decision, §9.6) — all
of them deliberate actions behind their own keys. Impersonation personas live in
the config, so their creation/deletion *is* undoable. See
docs/history/settings-undo.md.

**Colour mode** (`interface.theme_mode`: `system` by default, `full`, `mono`;
docs/history/theme-modes.md). One level above the theme — *whose colours the screen is
drawn in*.

- **`system`** — the app draws foregrounds and the terminal supplies the
  background. This is what the app has always done, and everything under
  **Theme** below describes it.
- **`full`** — the app paints its own background and text colour, so the
  contrast is the theme's to guarantee whatever the terminal is set to.
  `interface.full_theme` names the theme: `dark` (default) or `light`. Each is
  the system mode's palette of that name on the **canvas** it was tuned against
  (`#0f1115`, `#fafafc` — `shared/theme.rs::CANVAS_DARK`/`CANVAS_LIGHT`), so a
  full-mode screen is the README's screenshot of it, which was rendered on that
  same canvas. A theme of the user's own is a file — **User themes** below.
- **`mono`** — monochrome: no colours and no text attributes, the terminal's
  own two colours and nothing else. No theme applies. Described under
  **Monochrome** below; it is also the mode **`NO_COLOR`** starts the app in.

*How the canvas gets there.* Widgets do not know about it: they draw
foregrounds, as in the system mode. `shared/ui.rs::paint_canvas` walks the
**finished** frame — the last thing `app/runtime::compose_frame` does, after the
screen and after the help dialog — and gives every cell whose background is
still the terminal's default the canvas, and every cell whose foreground is the
theme's text colour. A pass rather than a base style under each widget, because
a base style is forgotten: a popup's `Clear` resets its cells, the logo and
highlighted code never ask the palette. In the system mode the palette has no
canvas (`Palette::canvas == Color::Reset`) and the frame is left byte for byte.

*Contrast is a gate, not a claim.* A test holds the built-in palettes to floors
on the canvas **and** on the selection backdrop, since any row can be the
selected one: body text 7:1, every other text role and the two code greys 4.5:1,
the focused border 3:1 against the canvas. The plain border and the backdrop
itself are outside the floors on purpose — a backdrop at 3:1 would leave no room
for 4.5:1 text on it, and the selected row is marked by its `▌` rail.

*The settings' shape.* `theme_mode` is **optional** and is written only when a
mode other than the default was chosen, so "not chosen" survives a save and a
default may later depend on the environment. It is read **leniently**: a value
this version does not know (a mode from a newer one) reads as not chosen and is
logged — `settings.json` is loaded as a whole, and a value that failed the parse
would cost every other setting. That is also why the modes are a field of their
own and not new values of `theme`. `full_theme` is a name for the same reason: a
theme this version does not have is kept in the file, listed in its row, and
drawn as `dark`.

*When the canvas changes* — the first full-mode frame, another theme, another
mode, a resized terminal — the terminal is erased **with the new canvas as the
current background** and the frame is repainted in full (`app/runtime`,
`erase_to_canvas`). A cell that no frame ever writes keeps the colour the last
erase gave it, and there is one behind every wide glyph: ratatui leaves a wide
glyph's trailing cell out of the diff, so its colour is the terminal's to
decide. Measured on Windows 11's console host, the terminal gives it the
glyph's colours and the erase changes nothing; it is the guard for one that
does not (docs/history/theme-modes.md §8). The erase is the one the project otherwise
avoids (§4.4.1); it is kept to these rare moments.

*In the settings*, *Appearance* opens with **Colour mode**, and the **Theme**
row under it is the theme of the mode in effect — `auto`/`dark`/`light` in the
system mode, the full themes in the full one, and **no row** in the monochrome
one. Two fields behind one label, so each mode remembers its own choice. Both
apply live.

**Monochrome** (`interface.theme_mode = mono`, docs/history/theme-modes.md §9). For a
terminal that renders attributes badly, an e-ink panel, a screen reader's
review cursor — and for `NO_COLOR`.

*What reaches the terminal.* No foreground, no background, and no attribute:
not bold, dim, italic, underline or strikethrough. **Reverse video is kept for
two things** — a **text selection** in an input box and a **search match** (in
the feed, and in the snippets of the search screen) — because those have no
glyph to fall back on, reverse video is not a colour, and every terminal
renders it. Misspelled words are not marked in this mode; the suggestions for
the word under the cursor still open.

*How.* `shared/ui.rs::strip_styles` is the second pass over the **finished**
frame (`finish_frame` runs it after `paint_canvas`; each is a no-op outside its
mode): every cell's colours become the terminal's default and its attributes
are dropped. Attributes never went through the palette — widgets set them
directly — and the logo and highlighted code bring colours of their own, so a
pass is the one place that cannot miss any. Reverse video is **asked for by
name**: a widget draws a selection or a match on `MONO_MARK`
(`Palette::selection`, `Palette::search_match`), a background no palette uses,
and the pass turns exactly those cells into reversed ones. A `reversed()` a
widget set by hand — a popup's selected row, an unhighlighted code block — is
stripped like everything else.

*What styling alone used to say is said in text.* `Palette::mono` is the flag
the widgets read; everywhere below, every other mode draws what it always drew.

| Where | In the monochrome mode |
|---|---|
| A list popup whose selected row was reverse video alone — the profile picker, the `chat://` picker, the settings field search | `› ` before the selected row, the others indented by as much (`ui::mark_selected`); the choice and model popups had it already |
| The emoji picker's selected cell | `[😀]` in the cell's own four columns |
| The active tab — the help dialog, the settings subsections | `[Tab]`, the strip column for column the same |
| A keycap in any hint bar | `[Enter]` instead of the pill, the same width |
| Whose message a feed row belongs to, once its header scrolled away | the rail's shape: `▌` user, `║` assistant, `│` system and notes |
| The message a jump landed on | the rail `█` |
| A `chat://` address that opens a chat | `<chat://1a2b3c4d>`; one that opens nothing stays as written |
| Thoughts, the compaction summary, a block quote | their `│ ` / `> ` on **every** wrapped row, not only the first |
| Markdown bold, italic, strikethrough, inline code | the markers the parser took off: `**…**`, `*…*`, `~~…~~`, `` `…` `` |
| An unhighlighted code block | its fences; no reversed rectangle |
| The open chat in the chat list | the filled dot `●`; every other chat has `○` |
| A chat listed only as the parent of a matching transcript | its title in parentheses |
| The file whose diff is shown, while the diff pane has the focus | `›` before it |
| Whether `Enter` will run the input as a command | the word *command* in the input box's title |
| The input box's placeholder | not drawn |

All the glyphs are WGL4, so the mode combines with the legacy-terminal
compatibility below.

*`NO_COLOR`* ([no-color.org](https://no-color.org)). Set to anything but an
empty string, the variable makes monochrome the mode **nobody chose**:
`theme_mode` absent from `settings.json` then reads as `mono` instead of
`system`. A mode chosen in the settings wins over the variable, as the
convention says — including `system`, which under `NO_COLOR` is a choice and is
written. The row stores the environment's mode as absence, so `Del` on it goes
back to following the environment. The variable is read once, at start-up
(`config::set_environment_mode`).

*Colour depth* (`shared/colour_depth.rs`). The themes are 24-bit RGB, and a
terminal without 24-bit colour misreads an RGB sequence rather than drawing a
nearby colour: Terminal.app before macOS 26 (Terminal 455.1 on macOS 15) never
painted the `full` canvas, left its light text on white and coloured a row
bright green (docs/research/macos.md §14.4). Where `TERM_PROGRAM` is
`Apple_Terminal` and `COLORTERM` is neither `truecolor` nor `24bit`, the last
pass of `ui::finish_frame` gives every RGB colour of the finished frame —
foreground, background, underline — as the nearest of the xterm palette's 256
(the 6×6×6 cube or the grey ramp; the first 16 are never chosen, a terminal's
theme redefines them), and the canvas erase uses the same index. Every mode and
theme applies; nothing is stored. The rule is narrow on purpose: Terminal on
macOS 26 sets `truecolor`, and a general "no `COLORTERM`, no RGB" would take
colour from terminals that draw RGB without saying so, Windows' console host
among them. Read once, at start-up (`colour_depth::set`); `COLORTERM=truecolor`
in the environment turns it off.

*A limit.* A search matches the **rendered** text (§11.3), and in this mode the
rendered text holds the markers: a query that spans a marker — a word whose
second half is bold — finds nothing in the feed.

**User themes** (`data/themes/<name>.json`, docs/history/theme-modes.md §10;
`shared/user_theme.rs`). A theme of the **full** mode is a file; its name is
the file's stem, `interface.full_theme` holds it, and the Theme row lists the
user's themes by name after the built-in ones. One JSON object, a colour per
role, every colour `#rrggbb`:

```json
{ "canvas": "#002b36", "text": "#93a1a1", "accent": "#b58900" }
```

| Role | What it colours | Held to |
|---|---|---|
| `canvas` | the background the app paints — **required** | — |
| `text` | body text | 7:1 |
| `muted` | secondary text, hint descriptions | 4.5:1 |
| `user`, `assistant`, `tool` | the role rails and what is drawn in a role's colour | 4.5:1 |
| `user_soft`, `assistant_soft`, `tool_soft` | the role headers, a tool's name | 4.5:1 |
| `success`, `warning`, `error`, `accent` | states, and the accent of headings, links and matches | 4.5:1 |
| `keycap_fg`, `keycap_danger` | the text of a key in a hint bar, and of a dangerous one | 4.5:1 |
| `code_text`, `code_comment` | plain text and comments in highlighted code | 4.5:1 |
| `border_focus` | the border of the focused panel | 3:1, on the canvas |
| `border` | the border of any other panel | — |
| `keycap_bg` | the pill under a key — and **the backdrop of every selected row** | — |

A text role is measured on the canvas **and** on the backdrop, since any row
can be the selected one. Syntax colours are not roles: highlighting derives
from `accent`, `success`, `warning`, `user` and `assistant`.

*What the file leaves out is fitted* (the user's decision, 2026-09-27). The
theme's polarity is its canvas's — dark when white stands out against it more
than black does — and picks the built-in theme the missing roles start from. A
missing **text** role is that theme's colour, moved along OKLab lightness, hue
and chroma kept, by the smallest amount that clears its floor on both grounds;
a colour that already clears is taken as it is. The two roles with no floor —
the backdrop and the plain border — keep the built-in theme's **distance** from
its canvas instead: the user's canvas, moved in lightness by as much, in its
own hue. The backdrop is settled first, because the text is fitted against it.

*What the file names is never altered.* A named colour below its floor is
reported and drawn as written.

*What a file gets wrong.* No `canvas`, or one that is not a colour: not a
theme. A key that is no role's name: reported and ignored (one that starts
with `_` is the author's own and is not read). A value that is not a colour:
reported, and the role fitted. `dark.json`/`light.json`: reported and skipped
— the built-in names are taken. A name is letters, digits, `-` and `_`, 32 at
most. A file that is not a theme is skipped and the rest still load.

*When.* The directory is read once, at start-up, into a process-wide registry
(`user_theme::init`, from `launch_tui`); a changed file is read at the next
start. A stored name nothing answers to draws as `dark`, is logged once, stays
in `settings.json` and is listed in its row, last.

*The report* (`ThemeReport`) is per role: the colour, where it came from — the
file, the built-in theme as it was, fitted, derived from the canvas — its
contrast on each ground, its floor, whether it clears. Each theme's shortfalls
go to the log at start-up, one line per theme. Two commands, neither of which
starts the TUI:

- `mindfork themes check [NAME|FILE]` prints the table — a theme of
  `data/themes/` by name, any file by path, every theme with no argument — and
  exits with `1` when a theme has something to say.
- `mindfork themes export NAME -o FILE` writes a theme out whole, every role
  named: a built-in one as a template, a user's one as fitted. A built-in
  theme exported and read back is that theme exactly. An existing file is not
  overwritten.

`themes/` is one of the directories a backup packs and a restore replaces
([§12.3](#123-backup-and-deletion)).

**Theme** (`interface.theme`: `auto` by default, `dark`, `light`) — the
**system** mode's. `dark` and `light` are fixed palettes and ignore the
terminal: every colour in them is absolute. **`auto` follows the
terminal**, in two distinct ways. Its role colours are *named ANSI*, so their
shades are whatever the terminal's own palette says — that half has always
adapted. The rest cannot be expressed in named ANSI and needs to know the
background's polarity: the light/dark greys `build_code_theme` gives every code
block (§11.4), and the "keycap"/**selection backdrop** every selected row in the
app is drawn on. Those follow the background the terminal reports.

**Asking for it** — OSC 11 (`shared/osc11.rs`, docs/terminal-background-detection.md):
the app writes `ESC ] 11 ; ? BEL` at start-up and reads back `ESC ] 11 ; rgb:…`,
classifying by WCAG relative luminance. Measured: Windows Terminal, VS Code,
JupyterLab, a plain SSH session and tmux all answer; **legacy conhost never
does**, and no console mode changes that. A terminal that stays silent falls
back to **dark** — which is what the one confirmed silent host is, so the
fallback is right where it fires rather than merely conservative.

The reply's **terminator is read as either BEL or ST**, and that is
load-bearing: every host but tmux answers with ST although the query asks with
BEL, and tmux answers with BEL — accepting one and not the other loses either
tmux or everything else. The query is also sent **unwrapped** even under a
multiplexer, which is what makes tmux work rather than a limitation tolerated:
passthrough is output-only, carrying the query out but not the reply back, so a
wrapped query measures the wrapper. Asked plainly, tmux answers for itself in
well under a millisecond, reporting the background of the terminal it is running
inside. The reply's cost is hidden rather than
waited on — the query goes out before storage is opened and is collected once
the UI is up (JupyterLab needs ~380 ms cold, because its reply round-trips to a
browser). Windows does the exchange in one step before the UI exists, because
the reply only arrives as VT bytes under a console mode `crossterm` neither sets
nor expects to find. `MINDFORK_TERMINAL_BG=dark|light|off` forces the outcome or
skips the query — for tests, containers, and a terminal that answers wrongly;
choosing `dark`/`light` in settings is the user-facing opt-out.

Deliberately, only the polarity-dependent values move: on a light terminal the
role colours stay named ANSI, because a terminal themed light supplies its own
legible shades and that adaptivity is what `auto` is for — picking `light` is
what asks for the tuned light palette instead.

**Legacy-terminal compatibility mode** (`interface.terminal_compat`, off by
default). Older emulators (Windows 10's conhost, etc.) can't do emoji or some
Unicode characters — "tofu" squares are drawn instead of icons, and the `DIM`
modifier is ignored. When enabled, the interface switches to a safe glyph set
(`shared/theme.rs::GlyphSet`, targeting WGL4/ASCII: the standard console font
repertoire of Consolas/Lucida Console): `✦ ASSISTANT` →
`* ASSISTANT`, `❯` → `>`, the tool card's `⚒` → `#`, "thoughts" `▸/▾` → `►/▼`, statuses
`◐/✕` → `○/×`, `✓/✗/⚠` → `√/×/!`, a Braille spinner → ASCII `|/-\`, rounded borders
(`╭╮╰╯`) → straight ones, popup background dimming — a muted color rather than `DIM`.
Glyphs from WGL4 (`●`, `▌` rails, table box-drawing, the `█` scrollbar, arrows, `…`)
aren't replaced. Applies live (the palette is rebuilt from a `Settings` event);
emoji in message **content** aren't touched (that's data, not styling).

**Interface language** (`interface.language`, the "Interface language" field in the
"Interface" section, a Choice ru/en; `Ru` by default, from `defaults.json` on a fresh
install). Axis B of the multilingual support (docs/history/i18n-ui.md): text for
**people** (the status bar, feed — role headers/pills, settings, the chat list,
popups/help, the self-model screen, UI errors, the `F5` export) is read from the
selected language's `ui.*` bundle. **Independent of the agent language**
(`Profile.language`, axis A): a Russian UI + English-speaking agents is a legitimate
combination; there's no inheritance between the axes. Applied live (screens/widgets
get an `&'static Locale` together with the palette from the `Settings` event; every
language in the selector is shown in its own name). Tool results and the self-model
rendering in the feed/`F3` follow the **agent's** language (axis A) — they're
primarily for the model. Tool labels in the profile toggles
(`ui.tool.label.*`/`ui.tool.group.*`, resolved in the settings layer) and displayed
server-unavailability reasons (`ui.err.server.*`) are also localized; only the
technical engine probe errors (`shared/api/managed.rs` — the provider layer) remain
in Russian.

**Field editing**: text/numeric fields are edited in a popup editor
(`Enter` opens it, `Enter` commits, `Esc` cancels). A field's value is logically
**a single line** (a URL, a path, a number), so the editor works in
**single-line mode** `InputBox` (`set_single_line`): no word wrap, with
**horizontal scrolling** (a long value "slides off" to the left, the cursor is always
visible), `↑/↓` disabled, `Home/End` — to the start/end of the whole value,
line breaks on paste collapse into a space. **Exception — the profile's system
message**: it's multiline by nature, so it's edited in a **large multiline popup**
with long-line wrapping, where `Shift+Enter` inserts a line break and `Enter`
commits (like in the chat input box, see [11.5](#115-input-and-editing-spellcheck)).

**A field that holds one path** completes it as the chat completes a command's path
(§11.5, a folder at a time, the same reader and matcher;
docs/research/settings-path-completion.md). The fourteen fields: the three binaries,
the three models, the two projectors and the two draft models of `llama-server`, Python,
the file tools' folder, an MCP server's command and the import's file; not the argument
lines (`extra_args`, an MCP server's arguments), whose paths sit inside a command line.

- **What is listed** goes by the field: folders first, then the GGUF files a model's field
  takes — a split model by its first part only, with its parts there and their size
  together (`3 parts · 61.2 GB`, `1 of 2 parts …` when one is missing), a projector marked
  by its `mmproj` name — the programs (`PATHEXT` on Windows, the executable bit elsewhere,
  less the shared libraries), the `.json` files of the import, and folders alone for the
  file tools' folder. A file not listed is still taken typed to its end.
- **Where it starts.** An empty field lists the places: the folder of the setting beside
  it (the model's, for its projector and its draft; the assistant's, for the other slots'
  model and binary), the folder Claude Desktop keeps its config in (the import), `~/`,
  and the drives or `/`. Never the folder the application was started in: a relative path
  would be read from wherever the next start happens to be. **A bare name** (`npx`,
  `python3`) or a relative path gets no list; it is saved as before.
- **The list stands under the strip**, over it where only there it fits, else on the side
  with more room; a window with no room for it keeps the rest of the name after the
  cursor. The strip's title gives way to the list's legend.
- **The keys**: `↑`/`↓` choose; `Tab` — and `→` at the text's end — completes by the
  highlighted row and never saves; **`Enter` completes a path that is not whole and saves
  one that is**, never both in one press (an empty field is whole: the default); `Esc`
  closes the list, which stays closed while the editor is open (`Tab` opens it again),
  and the next `Esc` closes the editor. A click highlights a row, a double click is
  `Enter` there, the wheel scrolls it.
- **A name nothing in the folder is called** is said so in one muted row, *`Enter` saves
  it as typed*: a warning, not a refusal — the drive may be out.
- **Saved** trimmed, without the quotes it was pasted in, and with `~` written out as the
  home folder, which none of the settings' readers knows (`~name` stays a name).

**The "API Key" field** (the Model/Impersonation/Embeddings/Speech subsections, in
every mode that can need a key — the clouds and `external`; a managed server is a
local process and shows none) — a special case of a text field: its **value is a
status** ("configured (this computer)" / "not set"), not a secret. `Enter` opens an
**empty** editor in **masked mode** `InputBox` (`set_mask`: characters are drawn as
`•`, selection isn't sent to the clipboard, the field is single-line) — a saved key
can't be shown, and editing enters a new one; `Del` removes it. Every field that holds a
secret works so — the web-search key, a bot's token, the backup password — because one
list says which they are (`SettingsScreen::secret_field_key`). Committing sends a
`SetSecret` intent (not into the working config copy): the orchestrator encrypts the
key with a machine-bound key and stores it in `AppConfig::api_keys` as a record for
**this** machine, so the settings file stays portable — on another machine the key is
entered again, and it's read back when returning here.

Which key a row addresses follows the subsection's **mode**. A **cloud** key is
**shared** across chat, impersonation, embeddings and speech for one provider — enter
it once (the OpenRouter gateway's too, across the same four slots: each has the
`openrouter` mode) — and the video slot reads the same key of whichever
provider it names, Gemini or the gateway (§9.9). An **external** key belongs to that **one slot**: the four `external`
subsections hold four independent URLs (the common setup is a cloud gateway for chat
beside a local `llama-server` for embeddings), so one shared key would send a
gateway's token to localhost. In external mode the key is also **optional** — a local
server needs none, and then no authorization is sent at all. Either way the adjacent
"API key (env)" field remains a fallback (an environment variable name; used if no key
is entered).

**The row says whose key it is** wherever the provider is determined: a cloud row
carries the provider's name ("OpenAI API key", "Gemini API key (env)"), and so do the
two slots outside the "Model" section — the web-search key, whose provider the
feature fixes (Tavily, §9.3.1), and the video one, which is the shared key of
the provider that watches ("Gemini API key" or "OpenRouter API key", by
`video.provider` — `VideoSettings::secret_key()`, §9.9). Without it a row cannot say
which secret it addresses: one key is shared across a provider's chat, impersonation,
embeddings and speech, and those four slots may point at four different providers at
once. An `external` row keeps the plain label — behind a URL the user typed there is
no provider to name. Keys never appear in the `Settings` snapshot — only "configured" flags
(`secrets_present`). If the machine doesn't support encryption (Linux with no
`machine-id`), the field shows "unavailable on this system" and the env path
remains. See `shared::secrets`, docs/research/api-key-storage.md,
docs/history/external-api-key.md.

### 11.7. Keybindings (preliminary)

| Key | Action |
|---|---|
| `Enter` | send the message (configurable: `Enter`/`Ctrl+Enter`) |
| `Shift+Enter` / `Alt+Enter` / `Ctrl+J` | line break in the input box (`Alt+Enter` — a fallback for terminals without the kitty protocol; `Ctrl+J`, a line feed, arrives from every terminal and is the one Terminal.app delivers by default); `Ctrl+Enter` too when it is the chosen key (`interface.newline_key`, §11.5), and the footers name the chosen one |
| `Shift+←/→/↑/↓`, `Shift+Home/End` | select text (`Ctrl+Shift+←/→` — by word) |
| `Ctrl+A` | select all text in the input box |
| `Ctrl+C` | copy the selection — the feed's or the input box's — to the clipboard, leaving it selected (no-op without a selection) |
| `Ctrl+X` | cut the selection to the clipboard |
| `Ctrl+V` | paste from the clipboard (as one chunk, multiline, without sending); an image on the clipboard is staged instead (§9.10) |
| `Alt+V` | stage the clipboard's image — `/image paste` by key, for terminals that keep `Ctrl+V` for their own paste (Windows Terminal; §9.10) |
| `Esc` | go back: the chat-list overlay (the same key closes it) — or **the search results**, if the chat was opened from a hit (§11.2.1), or **the conversation a `chat://` reference was followed from** (§11.3); the status bar's hint says which · cancel generation · cancel a message's edit (§11.5) |
| `Ctrl+Q` / `F10` | quit the application (also from the chat-list overlay) |
| `/exit` / `/quit` | quit the application by typed command — the route no terminal can intercept (see below) |
| `Ctrl+N` | new chat (profile picker) |
| `Ctrl+P` | the settings screen |
| `Ctrl+F` | in a chat: in-feed search (§11.3.1); in the chat list: switch the search between titles and message content (§11.2) |
| `Ctrl+G` | in the chat list (content mode): the message-level search screen — `Enter` opens the chat at the message (§11.2.1). In the input box — spellcheck suggestions |
| `F2` | rename the chat |
| `F5` | copy the entire chat conversation to the clipboard (the active chat / the one selected in the list) |
| `F6` | on the open transcript of a **background** subagent run: stop the run (§9.3.2; `/subagents stop [n]` is the typed route). Anywhere else the key does nothing and is not advertised |
| `F7` | the tasks screen: every sub-agent and dialogue run across every chat — running with its position, landed with its outcome — and the app's own background work (§11.10; `/tasks` is the typed route). There: `Enter` opens a run's transcript, `P` its chat, `F6` stops a running background run or one of the app's own tasks (`/tasks stop <kind>` is the typed route to the latter); on a companion's follow-up (§9.3.6) `Enter` or `P` opens its conversation and `Del` twice cancels it |
| `Ctrl+R` | in a chat: regenerate the last response — the replaced one stays as a variant (§11.7); in the chat list: ask the model to title the selected chat (§11.2) |
| `Ctrl+U` | write a message as the user (impersonation, §11.8) |
| `Ctrl+E` | take back the last exchange: the text is returned to the input box, the exchange stays as a branch (§11.7) |
| `Tab` (a command being typed) | complete it from the list over the box; `Enter` completes too and runs the command once it is whole, `↑`/`↓` choose, `Esc` closes the list (§11.5) |
| `Tab` (a settings field that holds a path) | complete the path from the list under the editor; `Enter` completes too and saves it once it is whole, `↑`/`↓` choose, `Esc` closes the list and the next one the editor (§11.6) |
| `↑` (empty input box) | edit the person's last message in place (`/edit N` for any other; §11.5, §11.7) |
| `/tts [N\|all\|stop\|pause\|resume]` | speak the chat's messages / stop / pause / resume (§11.9) |
| `Ctrl+K` | clear all text in the input box (undo it — `Ctrl+Z`) |
| `Ctrl+Z` / `Ctrl+Y` | undo / redo an input-box edit (coalesced snapshots) |
| `Ctrl+←`/`Ctrl+→` | move the cursor by word (across line boundaries); a run of punctuation is a stop of its own (§11.5) |
| `Ctrl+Backspace`/`Ctrl+Delete` | delete the word — or the run of punctuation — left/right of the cursor |
| `Home`/`End` | a ladder of stops (§11.5): `Home` — the row's text, its start, then the whole line's; `End` — the row's end, then the line's |
| `Ctrl+Home`/`Ctrl+End` | move the cursor to the start/end of the input box's text |
| `Ctrl+T` | collapse/expand "thoughts" in the feed (per chat, §11.3) |
| `Ctrl+O` | in a chat: collapse/expand tool calls in the feed — the header stays, the arguments/result fold away (per chat, §11.3); in the chat list: fold/unfold the selected chat's subagent transcripts (per chat, collapsed by default, §11.2 — `/subagents` is the typed route) |
| click/drag with the mouse in the box | place the cursor / select text (with capture on) |
| drag with the mouse in the feed | select the feed's text — held past its edge, the feed scrolls (with capture on; not while the assistant answers) |
| double / triple click, in the feed or the box | select a word / the line (with capture on) |
| click on a `chat://` reference in the feed | follow it, on the release (with capture on; `Ctrl+L` is the route that needs no mouse) |
| wheel over a list or a text view, on any screen | scroll it; a selected row stays, pushed along by the edge it would leave (with capture on) |
| click / double click on a row, on any screen | select it and focus its pane / do what `Enter` does there (with capture on) |
| `Shift`+drag (`Option` in iTerm2, `Fn` in Terminal.app) | the terminal's own selection, with capture on |
| `Ctrl+B` | the emoji picker popup (inserted into the input box at the cursor; remembers the last choice) |
| `Ctrl+L` | follow a `chat://` reference the assistant wrote: a picker of the conversations this chat links to, `Enter` opens (§11.3) |
| `PageUp`/`PageDown` / mouse wheel | scroll the feed |
| `e` (on a message) | edit the message |
| click on a block's `▸`/`▾` pill | collapse/expand that **single** block — the thoughts, a tool call, the compaction summary; by the mouse only, no key (docs/research/block-fold-and-partial-copy.md) |
| `F1` | the help/"about" dialog (tabbed, see below) |

**The help/"about" dialog (`F1`)** — a modal popup in the KDE/Qt style:
a logo lockup in the header, a tab strip, and scrollable content for the active
tab with a scrollbar. Tabs (in the order shown): **"About"** (the brand name and
description, then the facts — version, build date (`YYYY-MM-DD`, UTC; stamped in by
`build.rs` and shown in **release builds only** — cargo does not re-run a build script
when `src/` changes, so a development binary would carry the date of whenever
`dictionaries/`/`assets/`/`syntaxes/` last moved, and a missing row beats a wrong date;
`SOURCE_DATE_EPOCH` overrides the stamp for reproducible builds), license (the SPDX id
from `Cargo.toml`; the full
text is its own tab), build target (`std::env::consts` — the OS and architecture the
binary was built for, so a report names the actual build), the links — the website
`mindfork.io`, the crate, the repository — and the author; laid out as the same
**leader table** the "Components" tab uses, one value column anchored against the
mirrored right margin, because a value column left-aligned one step past the widest
label left the right ~30 columns of a wide dialog empty; and under the facts a
**Locations** group — the program's folder, the data root with the mode that chose it
(portable, the standard folder, a custom folder: `defaults.json`'s `mode`, in the
installer's words) and its `logs/` — what a user who keeps track of their files asks
first, and on a rented pod whether the data is on the volume. Full paths, never `~`: the
row is pasted into a file manager or a shell; a relative custom root is shown absolute,
against the working directory every file under it resolves against. A leader table of its
own under a section header, since a path is wider than any fact and sharing their column
would push every value left; a path that leaves its label fewer than three dots puts every
path of the group on its own line under its label, wrapped and never elided — a cut path is
no use to someone about to `cd` into it. The demo — `mindfork demo` and the generated
captures — shows a **made-up** set instead, an installed copy's folders on that platform for
a user called `demo`: its real root is a throwaway folder under the real user's name, and a
screenshot of the tab is meant to carry neither; user's decision 2026-10-09),
**"Hotkeys"** (this table, presented as per-screen sections — below), **"Commands"** (input-box commands `/rag …`/
`/tts …` — kept out of the keybindings list so it doesn't clutter it), **"License"** (the MIT text),
**"Legal"** (two documents, one after the other, separated by a rule: `DISCLAIMER.md` — what the
author does not answer for when the model that writes every word on screen was chosen and
downloaded by the user: generated output, third-party models and providers, the tools a model can
invoke, cloud egress — and then `PRIVACY.md`, what the program keeps on the machine, what leaves it
and under which setting of the user's, and what reaches the author (nothing). **One tab, not two**,
for the width reason below — and named after what it holds, since a tab called "Disclaimer"
carrying a privacy policy is a tab nobody would look in for one),
**"Components"** (third-party dependencies — **name, version, license**; the list is checked
against `Cargo.toml` (names) and `Cargo.lock` (versions) by `shared::credits` gate tests;
the tab is laid out as **leader tables** (the geometry shared with "About"): the name on the left margin, the version and
license columns aligned under each other against the mirrored right margin, and the run
between bridged by a dotted leader in the dialog's dimmest color — the tab's natural width
is well under the dialog's, and a left-hugging table left the right half empty, while
centering it was rejected because nothing else in the app centers text).
Opens on the "Hotkeys" tab (`F1` — the familiar help key), and on
reopening — on the **last-selected** tab (remembered). Navigation:
`Tab`/`←→` — switch tabs, `↑↓`/`PgUp`/`PgDn`/`Home` — scroll the active tab, `Esc`
(or `F1` again) — close, `Ctrl+Q`/`F10` — quit. The dialog **follows the
terminal between bounds** — 76–96 columns × 34–44 rows of content — one size for
every tab, so the window doesn't "jump" on switching: the maximum caps line length
for readability on a wide screen, and below the minimum the dialog is clamped to
the screen instead of shrinking further (a hard degradation). The logo is drawn only
when there's enough height/width (a hard degradation, docs/branding.md §5); the license
text wraps by word to the dialog's width, and the "Legal" tab's two documents — markdown at the
source — go through our own renderer (ADR 0003), with wrapped list items hung under their marker.
The "License"/"Legal"/"Components" tabs' data comes straight from
`shared/credits.rs`, bypassing the locale bundles — "Components" because it is language-neutral
(names/versions/SPDX), the two legal tabs because they are whole **documents**: `ru` shows the
translations under `docs/legal/` and every other language (an external bundle included) the
authoritative English original, chosen by
`credits::license_text`/`disclaimer_text`/`privacy_text`. The
translations are unofficial and say so in their own first paragraph — the English text governs, and
a locale bundle cannot bring legal text of its own. A separate pair of tabs for them was never an
option: the `ru` strip already measures exactly the dialog's minimum width (below).
The **disclaimer and the policy are their own tab, not a tail on "License"**: the `LICENSE` file
must stay byte-identical to the canonical MIT text or the `MIT` SPDX identifier we publish stops
being truthful and license scanners start reporting "Other" (a `shared::credits` gate test holds
that line). Within that tab they are one scroll rather than a mode: both open with their own `#`
heading, so the boundary is visible without a second scroll position to remember. The strip's labels are width-budgeted — a `screens::chat` gate test checks that
it fits the dialog's **minimum** width in **every** bundled locale, since the tab that
overflows is the rightmost one and would be silently truncated for one language only.
The **"Hotkeys" tab is a list of per-screen sections**
([help-hotkeys-context.md](docs/history/help-hotkeys-context.md)): "Globally", then the chat,
the chat list, the settings, the self-model, the changes and the message-search screens,
each under a localized header (`ui.help.sec.*`) whose title also names the route to the
screen ("Settings (Ctrl+P)"). A key is listed once per screen where it does something, so
a chord with two meanings is two short rows in two sections rather than one row with an
"in the chat list: …" clause written per locale — and the screens whose keys the flat
list used to omit entirely (settings, self-model, changes, search) each have a section.
The section for the screen the dialog was opened from carries a **"you are here"
marker** (`ui.help.here`) on its header. **`F1` opens the dialog from every screen** —
routed at the runtime level, above the active screen's own keys, so it works inside
sub-modes too — and the dialog is drawn over that screen; `Esc` returns to it exactly as
it was, and `Ctrl+Q`/`F10` still quit through it. Opened anywhere but the chat, the
dialog forces the "Hotkeys" tab **scrolled so the opener's section header is the top
row** (the anchor is computed at render, where wrapping is known, and consumed once — the
user's own scrolling then sticks); the chat keeps the remembered last tab, its section
sitting right under the short "Globally" block anyway. `/help` is the chat's own
route to the same dialog. **`?` is not a help key** — it was `F1`'s alias while
the dialog belonged to the chat screen, and it survived the move as a key that
worked on one screen out of six, and there only on an empty input box: everywhere
else (the list's filter, the settings' search, any box with text in it) it is the
character being typed. A key advertised as global that works in one place is worse
than no key, so the row reads `F1` alone, and the dialog no longer closes on `?`
either. Each screen owns its section's
table **next to its key handler**, and the app layer composes the tab — the one place
that knows every screen exists ([help-hotkeys-context.md](docs/history/help-hotkeys-context.md)
§6). Related entries within a section still
sit in **groups separated by a blank line** (a break carries no text and needs no locale
key); the "Commands" tab stays one headerless table with the same groups. Command labels
(`/…`) are colored as commands only on the "Commands" tab — the hotkeys tab draws every
label as a keycap, so the settings screen's `/` (find a setting) reads as the key it is.
The **rows of both tabs are width-budgeted like the strip**, and for the same reason:
the tabs are plain `Paragraph`s with no wrapping of their own, so a description longer
than the dialog simply lost its tail mid-word — in `ru` while looking fine in `en`, or
the other way round. Every description starts in the **same column** — one past the
tab's widest label, measured per tab and per locale in display columns, since the labels
differ in width between languages and a fixed constant would be wrong for one of them. A
long description **wraps, hung under that shared column**, and a gate test asserts every
row of both tabs — the section headers included — fits at both bounds of the dialog's
width range in every bundled locale, with a second test pinning the one-column alignment
itself.
Wrapping rather than shortening, because the alternative is writing the help twice: once
short enough for `en` and once for whichever locale the label is widest in.
The popup's title is `mindfork v<version>` (the brand name `credits::APP_NAME` — also the
binary/command's name, while the Cargo package stays `mindfork-rs`, see
[binary-rename.md](docs/research/binary-rename.md)); the same text is set as the
**terminal window's title** at startup (`SetTitle`, Windows).

Ctrl-shortcuts are layout-independent: a character is normalized to the "physical"
Latin key (`shared/keys.rs::hotkey_char`), so `Ctrl+Q` (quit) works even under an
active Cyrillic layout (where the physical Q key delivers a Cyrillic `Ctrl` combo).
On **Windows** the physical key is resolved through the keyboard layout itself
(`VkKeyScanExW` → `MapVirtualKeyExW` → scan code → the letter at that position on
QWERTY) — the exact inverse of the lookup the terminal layer used to produce the
character, so **any installed layout** works (Greek, Hebrew, Georgian, Bulgarian
BDS/phonetic, …) without per-language data. A static JCUKEN table stays as the
fallback: on unix (where a terminal application cannot query the layout) and on
Windows when the active layout is undeterminable (conhost). ASCII characters are
never remapped by position — on Latin layouts (AZERTY/QWERTZ/Dvorak) a shortcut
belongs to the key *labeled* with that letter. Details and the platform matrix —
[docs/research/layout-independent-hotkeys.md](docs/research/layout-independent-hotkeys.md).

**Selection/copy/undo/quit** (see [docs/history/input-selection-undo-mouse.md](docs/history/input-selection-undo-mouse.md)).
Selection and **undo/redo** live inside the `InputBox` widget itself — available in every
input field (chat, chat renaming, settings fields, the self-model editor). Clipboard
copy/cut (`Ctrl+C`/`Ctrl+X`) is a UI-layer side effect (`runtime` via
`arboard`, the text is already at the UI, the orchestrator isn't involved), wired up in
**every field** — the chat box and the feed's search bar, the chat list's rename, the
settings' editor, field search and model filter, the self-model's editor, the notes'
editor and search (stage 3a of [docs/research/mouse-always-captured.md](docs/research/mouse-always-captured.md)
§5.8; until then only the chat box copied, and a selection made with `Shift` anywhere
else was a dead end). The widget answers the two keys with `InputBox::clipboard_key` —
the text goes up as each screen's copy intent, and the runtime asks one question of
every screen's intent (`AnyIntent::clipboard_text`), so a copy is routed the same way
wherever it was made. A masked field (an API key, the backup password) copies nothing
and its cut removes nothing. In the feed's search bar a query with nothing selected
leaves `Ctrl+C` to the feed's selection, still drawn behind the bar.
**Undo/redo** (`Ctrl+Z`/`Ctrl+Y`) — a stack of `(lines, cursor)` snapshots with coalescing:
consecutive edits of the same class (typing/deleting) merge into one undo unit
(typing breaks at a space — word-granular), navigation/selection/a structural edit
(a line break, a paste) start a new one; a programmatic text replacement (`set_text`,
sending) clears the history. **`Ctrl+K`** clears the box (one of the undo units — undone by
`Ctrl+Z`; the previous toggle semantics were removed). **Quit moved from `Ctrl+C` to
`Ctrl+Q` + `F10`** (freeing `Ctrl+C` for copying): `Ctrl+Q` is reliable in raw mode (crossterm
strips XON/XOFF flow control), `F10` is a second option in case the terminal/DE
intercepts `Ctrl+Q` (`F10` itself opens the emulator's menu on some Linux DEs, but
can be disabled — the two keys back each other up).

**`/exit` and `/quit` — the third route out.** The two keys back each other up only
until a host claims *both*, and VS Code's integrated terminal does exactly that (its
own `Ctrl+Q` chord, `F10` as the debugger's "step over"): the app then has no
advertised way out at all, and the pair of keys is what the help overlay teaches. A
slash command is ordinary typed text and reaches the app whatever the host binds, so
it is the route that cannot be taken away — the same argument that put `/image paste`
next to `Ctrl+V` ([§9.10](#910-images-in-a-message-image-attach)). **Two spellings, not one**:
`/exit` and `/quit` are the words every REPL, shell and database client answers to,
and someone looking for the way out types whichever they already know instead of
opening the help they are trying to leave. Both behave exactly like the keys: they
quit during generation too, and a stray argument (`/exit now`) leaves a note naming
both the bare command and the keys rather than going out to the model — a mistyped
quit must not read as a refusal to quit. The command clears the input box before
quitting, and the loop flushes that final draft, so the box does not come back next
launch holding the command used to leave it.

**Every action has a typed route as well as a chord** (`features/ui_command.rs`,
`screens/chat/commands.rs`; [docs/history/command-only-control.md](docs/history/command-only-control.md)).
`/exit` generalized: a terminal embedded in a host loses whole chords before
crossterm sees them — VS Code's integrated terminal claims `Ctrl+P`, `Ctrl+E`,
`Ctrl+F`, `Ctrl+K`, `F1`, `F3`, `F5` and both quit keys through its default
`commandsToSkipShell`, and a browser tab reserves `Ctrl+N`/`Ctrl+T`/`Ctrl+W`,
the last of which **closes the tab the session runs in**. Typing survives every
host, so the interface is fully operable by commands plus the safe key subset
(printable characters, `Enter`, `Esc`, `Backspace`/`Delete`, `Tab`, the arrows,
`Home`/`End`, `PageUp`/`PageDown`, `Shift`+arrows). Thirty-one commands:
`/settings` `/local` `/self` `/chats` `/changes` `/tasks [stop <kind>|all]` `/notes` `/help` · `/new [profile]`
`/rename [title]` `/autotitle` `/clone` `/copy [first|last [N]]` `/regen`·`/retry` `/continue`
`/takeback` `/fork [N]` `/branch [N K]` `/edit [N]` `/impersonate [text]` `/greeting [N]` `/system [text|reset|clear]` `/bridge [pair|unpair]` `/stop` · `/find [text]` `/search <text>`
`/links` · `/thoughts` `/toolcalls` `/subagents [expand|collapse|stop [n]]`
`/emoji` (`/mouse` went with `Ctrl+W`, §11.3).
Load-bearing properties:

- **A command is its key.** Each one reaches the action through the *same*
  handler the chord uses (`handle_ctrl_shortcut`, or the chord's own intent), so
  the two cannot grow two semantics — the `confirm_destructive_keys` popup
  applies to a typed `/regen` exactly as to `Ctrl+R`.
- **A command answers where a key may stay silent.** A chord that does nothing
  costs a keypress; a typed command that vanishes reads as a refusal, so every
  precondition (nothing generating for `/stop`, a turn running for `/regen`, no
  chat open for `/copy`, the settings snapshot not yet arrived) leaves a
  localized note naming a route that works (§4 of docs/lessons.md).
- **`Esc`'s three meanings split in two**: `/stop` always cancels the turn,
  `/chats` always opens the list.
- **Bare `/rename` hands the current title back as an editable command line**
  rather than opening a popup: the box is where a command is typed and is empty
  by definition at that moment, and it teaches the syntax by example.
- **One registry, not nineteen parser modules** — each command is an exact word
  plus at most one free-text argument, so copied parsers would be the sliding
  self-duplication the gate keeps catching; commands with real syntax
  (`/file`, `/image`, `/rag`, `/tts`) keep their own modules. A closed-set
  word may carry **one token** behind it (`/subagents stop 2`, `/tasks stop
  reflection`) — the parser closes over the word, the runner over the token;
  free text behind a word is what earns a module (`/profile`). The **help tab's
  rows and the completion's are the catalogue's** (`features/command_catalog.rs`,
  §11.5), which reads the registry, so a command cannot exist undiscoverable.
- **Not commands: text editing.** A command is typed *in* the box, so it cannot
  operate on the box's contents; the safe keys cover editing in every host, and
  `Ctrl+Z`/`Ctrl+K`/`Ctrl+C` stay conveniences.

**Stage 2 — the two actions inside other screens.** Profile CRUD lived only
behind `Ctrl+N`/`Ctrl+D` in the settings screen's "Profiles" section
([§11.6](#116-the-settings-screen)) and clearing the self-model only behind
`Ctrl+K` twice in its screen ([§17.7](#177-ui--the-self-model-screen-f3)) —
both unreachable from a host that claims those keys, and a physical-key
alternate (`Insert`) fails on a Mac client keyboard, which is what a browser
terminal is often driven from. Hence `/profile list · /profile new [name] ·
/profile delete <name>` and `/self clear`:

- `/profile` keeps a **parser of its own** (`features/profile_command.rs`),
  being the one typed route with a subcommand *and* an argument — the line the
  registry draws. `/self` instead gained a closed-set argument
  (`Arity::Subcommand`), so an unknown word is reported by the parser rather
  than by whoever runs the command.
- **Both destructive routes always confirm**, where the keys they mirror do not
  (`Ctrl+D` deletes the selected row outright). Deliberate: the screen shows you
  the profile you are deleting, while a typed prefix can resolve to one you did
  not picture, so the popup is what puts the target — and the number of
  conversations hidden with it — back in front of you. This is independent of
  `interface.confirm_destructive_keys`, which is about the two chat-level keys,
  and the commands therefore set the popup directly instead of going through
  `trigger_destructive`.
- **The outcome is reported by the orchestrator**, not by the command: from the
  settings screen the new (or vanished) row is the answer, but a chat has no
  profile list on screen, and a command that appears to do nothing reads as a
  refusal. Emitting it where the write happens means the claim is only made on
  success — and both routes answer alike.
- `/profile delete` refuses the **last** profile before asking, rather than
  posing a question the orchestrator would then decline; `/self clear` refuses
  with no chat open, the model belonging to the active profile.

**Stage 3 — the texts, the personas, and the title**
([docs/history/commands-stage3.md](docs/history/commands-stage3.md)). A live
pass in a JupyterLab terminal found the next layer of chord-only actions:
`Ctrl+R` (browser: reload) guarded the model-written title, the settings
screen's `Ctrl+N`/`Ctrl+D` guarded the impersonation-profile list exactly as
they had guarded the assistant profiles, and the three free-text fields (the
profile's system message and greeting, the persona's system message) had no
route but the settings editors. Hence `/autotitle` (a registry row —
[§11.2](#112-the-chat-list-an-overlay)), `/profile system [text|clear]` ·
`/profile greeting [text|clear]`, and the persona family
`/impersonation list · new [name] · delete <name> · use <name|default> ·
system [text|clear]` (`features/impersonation_command.rs`, on the `/profile`
module's shape — [§11.8](#118-impersonation-writing-a-message-as-the-user)).
The stage's own decisions:

- **A bare text subcommand hands the current value back** as an editable
  command line (`/profile system` → `/profile system <current…>`) — the
  `/rename` pattern, multi-line values included (the parser keeps internal
  newlines); an *empty* value answers with the syntax that sets one instead,
  since an empty prefill teaches nothing. The reserved word **`clear`**
  removes a value (fork F3; a literal text "clear" stays settable in
  settings), and **`default`** on `/impersonation use` unlinks — the settings
  choice's "not set" option.
- **The notes state each edit's scope honestly**: the profile's system
  message and greeting are copied into a chat at creation, so those two say
  which conversations take the edit — new ones, and for the system message
  the profile's chats not yet begun ([§10](#10-ai-companion-profiles)) — and
  the system message's names `/system reset` for one already under way; a
  persona edit is resolved live at `Ctrl+U`
  time, so its note says the *next* impersonation writes as it.
- **The commands commit through the settings screen's own paths** —
  `UpdateProfile` for the profile fields and the persona link,
  `UpdateConfig` (a working copy of the settings snapshot) for the persona
  list — so validation, persistence and the re-emitted snapshots are shared,
  and the screen answers `settings loading` until the first snapshot arrives.
  The outcome note is the command's own and is worded as fact; a failed save
  still reports through the orchestrator's error path, which is the same
  order the settings screen's editors show.
- `/impersonation delete` **always confirms**, the `/profile delete` rule: a
  typed prefix can resolve to a persona the user did not picture, and its
  system message is unrecoverable. `/impersonation new` deliberately does
  **not** link what it created (fork F4 — several assistant profiles can
  share one persona); the note names `/impersonation use <name>` as the next
  step.

**`/system [text|reset|clear]` — the open chat's own system message**
([§10](#10-ai-companion-profiles)). A registry row with one free-text argument
(`features::profile_command::chat_system_edit` reads it: `reset` and `clear`
reserved only as the whole argument, newlines kept). The orchestrator owns the
chat and answers every form — bare with a `RestoreInput` of `/system <text>`
(the screen does not hold the text), an empty one with the syntax that sets
it, an edit with a note saying what the next reply reads — and leaves
`modified_at` alone: the text is not conversation content. The screen refuses
an edit while a turn runs (its next round would read the text mid-change, and
the model's own `set_system_message` lands at the round's end); showing is
allowed. Added in 0.26.2 with the pristine-chat rule, after a persona written
into the settings was ignored by the open chat.

**`/export [md|json] [path]` writes the conversation to a file**
(`features/export_command.rs`, `chat_export::to_import_json`;
[docs/history/chat-export-file.md](docs/history/chat-export-file.md)). The route
out that needs no clipboard at all — which is the only route in JupyterLab's
terminal, where the escape below is dropped and the pty is server-side anyway.

- **Markdown is byte-for-byte what `F5` copies.** One formatter, so the file and
  the clipboard cannot drift; the extension is honest because the *content* is
  Markdown already — that is how models write, and what the feed renders. It
  honours `config.copy`, so "what a copy includes" means one thing.
- **JSON is a `mindfork-import` v1 document** ([import-format.md](docs/import-format.md))
  carrying explicit ids, so `mindfork import` puts it back onto the *same*
  chat — export and import are a round trip. The format has nowhere to put tool
  calls, and every JSON export's note says so rather than leaving it to be
  discovered.
- **Where it lands**: a path as given, or `<date>-<slug>.<ext>` generated from
  the title — both relative to the **current working directory**, and the note
  answers with the absolute path. An **existing file is refused**, never
  overwritten. Empty conversations are refused too, as `F5` already does.
- Attachments and images are not included; the chat list's own selection has no
  export route yet (it has `F5`).
- **A chat's copy or export does not carry its subagent transcripts**
  ([§9.3.2](#932-call_subagent)): Markdown includes a `call_subagent` card's
  *result* text under `copy_tool_results` — the subagent's final reply and the
  transcript's address — and the JSON document has nowhere for tool calls at
  all. A transcript is copied or exported from its own row (`F5`) or its own
  read-only view (`/copy`, `/export`), where it is a conversation like any
  other.

**A copy has two halves: the local clipboard and the terminal's** (OSC 52,
`shared/osc52.rs`; [docs/history/osc52-clipboard.md](docs/history/osc52-clipboard.md)).
`arboard` writes the clipboard of the machine the *process* runs on — over SSH
the wrong one, and on a headless box none at all (its constructor fails, and the
copy used to report only an error). OSC 52 hands the text to the terminal the
user is sitting at, travelling the same pipe the drawing does. Both copy routes
(`Ctrl+C`/`Ctrl+X` on a selection, `F5`/`/copy` on a conversation) funnel through
one writer, so they cannot disagree. Governed by
**`interface.clipboard_osc52`** ("Interface" section): `auto` (the default — only
when the session looks remote, `SSH_TTY`/`SSH_CONNECTION`, or the local clipboard
failed), `always` (for a remote session the environment does not advertise — a
container, a web terminal), `off` (a terminal that renders an unknown OSC as
text). What the protocol forces:

- **Nothing comes back.** There is no acknowledgement and no way to ask whether
  the terminal supports the sequence — the query form of OSC 52 *is* the
  clipboard-read path terminals disable as a leak vector. So the note says the
  text was **sent**, never that it arrived, and names the possibility that the
  terminal ignored it — **and names `/export` as the route that does not depend
  on the terminal at all**, JupyterLab's being the one known to drop the escape.
  Found live: without that clause the note described the situation and left the
  user nowhere to go, which is the defect class of docs/lessons.md §4 recurring
  inside the feature that documented it.
- **A ceiling of 74 994 bytes** (the 100 000-byte sequence limit, less the header
  and base64). Past it nothing is sent and the note says so: a silently truncated
  conversation looks complete, which is the worse failure. The local clipboard
  still has the text when it worked, the note says which, and it points at
  `/export` for the copy that was too big to send.
- **tmux** gets DCS passthrough with the inner escapes doubled; **screen** is
  deliberately unsupported (a different wrapper plus 768-byte chunking, for a
  shrinking audience — it degrades to the previous behaviour).
- Support is uneven and undetectable: yes on alacritty, kitty, konsole, mintty,
  Windows Terminal, wezterm, foot, iTerm2 and VS Code's terminal (1.93+); **no**
  on GNOME Terminal, Terminal.app, URxvt, Termux; opt-in on xterm and st. Note
  that **JupyterLab does not support it** — it embeds xterm.js without the
  clipboard addon — so the browser-terminal case that first raised this is
  exactly the one it cannot serve.
- **Where the outcome is said.** On the chat, a **chip at the end of the status
  bar** for `COPY_CHIP_FOR` = 4 s — `copied`, `copied (OSC 52)`, the two "too
  big" verdicts and a failure, the last two in the error colour — for a
  selection's `Ctrl+C`/`Ctrl+X` and a conversation's `F5`/`/copy` alike
  (`CopyReport::chip`, the note's verdicts in a few words; a failure's cause also
  goes to the log). Where the bar's row is full the chip costs a hint, never a
  row ([11.1](#111-screens-and-navigation)). **A send over OSC 52 reads as a copy, naming the protocol**
  (the owner's decision, 2026-11-15): over SSH it is every copy, and "sent,
  unconfirmed — /export" on each `Ctrl+C` in a terminal that took the text every
  time was noise. The protocol named is the clue where a terminal drops it; the
  route for that case, `/export`, is the manual's and the chat list's longer
  note's. The two "too big" verdicts, which the app knows went nowhere, keep it. Never a note
  in the feed: a note scrolled the feed, and one pushed while a reply streamed
  split the reply in two (docs/research/mouse-always-captured.md F10). The chat
  list keeps the whole sentence on its notice line (`CopyReport::message`) for a
  conversation's copy. **A field's copy on the other screens** — which have no chat
  status bar — is the same chip, drawn at the right end of the frame's last row (the
  screen's footer) over the hints there, for the same 4 s (`ui::render_copy_chip`);
  the chat list's rename included, whose notice line words a whole conversation.
  **`Ctrl+C` leaves the selection in place**, as a text field in a GUI does; a
  move of the cursor or typed text ends it, and `Ctrl+X` removes what it cut.

**Mouse in the input box** (stage D). With mouse capture on (the *Mouse* setting, §11.3), a left
click places the cursor in the chat input box, and a drag grows the selection (the cursor
snaps to a grapheme-cluster boundary, so it doesn't land in the middle of an emoji). The widget
remembers the area of its last render and inverts the wrap layout
(screen coordinates → a position in the text); a click below the last row → the end of the text,
a click right of a row's end → the end of that row. Click/drag never change the content (don't wake
the spellcheck debounce/draft save) and don't bump the wrap cache's revision. **A drag never leaves the
box** (docs/research/mouse-always-captured.md §5.5): past its side the pointer is on the edge column;
held above or below the text it puts the cursor a visual row past the visible ones — the box scrolls
toward it, a row per tick while the pointer rests — or, with no row there, at the text's start or end.
A **double click** takes the run under the pointer by the box's own word boundaries (the classes
`Ctrl+←/→` stops at — `shared::wrap::run_at`), a **triple** the logical line, and a drag after either
grows by that unit; the presses are counted on one cell within `MULTI_CLICK` = 500 ms
(`shared::mouse::ClickCounter` — crossterm reports presses, not clicks). A press in the box ends the
feed's selection, and the feed's drag ends the box's (§11.3).

**What `Ctrl+E` and `Ctrl+R` do with what they cut.** Taking the last exchange back
(`Ctrl+E`) and regenerating the last reply (`Ctrl+R`) take the conversation's end off the
line, and **both keep it as a branch of the chat** (below;
[docs/research/chat-branches.md](docs/research/chat-branches.md) §3.10):

- **`Ctrl+R`** parks the reply being replaced — with its rounds' tool messages — under
  the cause `regenerate`. The new reply is the next variant of that place and carries the
  mark on its header (`‹2/2›`, [11.3](#113-the-message-feed)); `‹` returns to the old one.
  While the new reply is being written the old one stands at the line's end, and the
  note that says so (below) is **not** drawn between the question and its new answer: a
  turn that starts right under it takes its place. A regeneration that lands nothing
  leaves the line on the question, and the note is said then.
- **`Ctrl+E`** parks the exchange — the person's message and what answered it — under
  the cause `takeback`. It is `/fork N` at the person's last message: the text returns to
  the input box, in front of whatever the box holds, and the note names the way back.
- The input box's draft stays in the box; a branch keeps none.
- **Reflection's signal moved with them.** A reply regenerated and an exchange taken back
  are read as indirect evidence that a reply did not land
  ([17.6](#176-auto-reflection-background)): `behavior_markers` counts the tails parked under those two
  causes since reflection last ran. A reply the person **switched back to** is on the
  line again and leaves no record — going back to a reply is not that sign — and a fork
  or a switch is never one.

**The `Chat.deleted` archive** (an array of `DeletedExchange { deleted_at, messages,
draft, cause }` in the chat file) is where the two keys put what they removed up to
version 0.27. It now grows by one thing only: a reply the assistant itself replaced
(`rewrite_current_message`, [9.3.3](#933-conversation-control-tools)) — the replaced text was its
own draft, not a continuation the person may return to. Records an earlier version
wrote stay where they are, with no place on the line; they are still counted by
`behavior_markers`, by their own `cause`. New entries are prepended; there is no
restoration via the UI — the collection exists only for **manual** JSON editing — and
the field is only serialized when non-empty (`skip_serializing_if`).

**Branches: a fork at a chosen message (`/fork`, `/branch`).** A conversation can be
continued from a message in its middle, and what followed is kept as a branch of the
same chat ([docs/research/chat-branches.md](docs/research/chat-branches.md)).

- **The chat stays a line.** `Chat.messages` is the conversation in front of the
  person, as it always was; `Chat.branches` holds the tails that left it, each anchored
  to the last message it shares with the line it left
  ([5.1](#51-core-entities-entities)). The tails with one anchor, and whatever continues
  past it where it stands, are the **variants** of that place; a variant is named by
  its first message. Nothing that reads `messages` knows of the branches — the request,
  compression, reflection, the feed, search, export and the tools go on reading a
  linear conversation.
- **`/fork N`** continues the conversation from message N (the number a message
  shows, [11.3](#113-the-message-feed)). One rule decides the cut: **after a fork the
  next thing in the conversation is the person's message.** At a reply of the assistant
  the cut is after it, its tool results included; at the person's own message the cut
  is before it and its text returns to the input box, to be written again — a
  take-back at any depth; at a note row (a task notification, a director's line) the
  cut is before it. The number is resolved **on the screen**, to the id of a message
  the numbered bubble carries, so what the person sees as `#N` is what is acted on; a
  sent message's echo carries its id from its first frame (`AppEvent::UserMessage`).
  `/fork` bare opens a list of the conversation's messages to pick from. A fork with
  nothing after it, a number the feed does not show, a turn running and a chat not
  open are each answered.
- **`/branch`** lists the parked tails in tree order — a tail, then the tails that
  continue from inside it — each with the number and the variant it would have on the
  line, its first line, its size and when it was last written to; `Enter` switches.
  **`/branch N K`** switches message N to its variant K, the figures the mark on the
  message shows.
- **A switch** puts a parked tail back on the line and parks what it displaces. A
  parked tail is the line as it was left, so returning to it restores the conversation
  to its last message. A tail that continues from inside another parked tail is reached
  through it: the outer one is brought in first and split around the inner.
- **A fork at the line's end has no bubble to carry a mark** — the line stops on the
  message the tail continues from — so the screen says it in a note that names the way
  back (`/branch N K`), derived from the branches and so drawn whenever the chat is
  opened in that state. The branches are sent again whenever the line moved, grew or a
  turn ended with nothing, so the note is said **once where it stands**: one that
  already stands among the screen's notes after the last message is not repeated. It
  is not said **while a turn is being written** in the chat — the line's end is about
  to move, and a note under a streaming bubble would split the reply in two; the
  branches that follow the turn's end say it, if it is still true.
- **To the rest of the app a fork and a switch are the truncation it already handles.**
  The feed is rebuilt; a background run whose record left the line is cancelled and
  lands on the parked copy; a pending follow-up planned in what left is cancelled; a
  block folded in a parked tail keeps its fold; the full-text index holds the line.
  A parked tail keeps the rolling summary and the reflection watermark in force when
  it left, and gets them back: a summary whose boundary left with the tail describes
  what the line no longer holds and goes with it ([6.7](#67-history-compression-rolling-summary)),
  and the watermark is lowered to the cut, so the new line is reflected on from there.
- **The assistant reads the line.** The request is built from `messages`,
  `history_read`/`history_search` cover the line's compressed part,
  `chat_search`/`chat_read` the other chats' lines
  ([9.11](#911-cross-chat-search-chat_search-and-chat_read)). Nothing about a fork
  enters the prompt. A parked tail is reached by two tools — `branch_read`, which
  lists the tails and reads one, and `branch_search`, which finds the one that says
  a word — each of which a profile has only when the person switched it on; with
  the reader on, a read of a line says that branches stand beside it
  ([9.17](#917-parked-branches-branch_read-and-branch_search)).
- **The person's search finds a branch when asked to.** `F5`, `/copy`, `/export`
  and `Ctrl+F` in a chat take the conversation in front of the person. The search
  by content — the chat list's filter, `Ctrl+G`, `/search` — does too, until
  *Search in parked branches* is switched on in the settings; then a match in a
  parked branch is shown as that branch's, and opening it opens the chat on its
  line and names the branch ([11.2.1](#1121-the-message-level-search-screen)).
- **A fork forks the conversation, not the world.** Notes, the self-model, the chat's
  files and the attached project are as they are.
- **`Ctrl+E` and `Ctrl+R` park what they cut** (above), by the operation a fork uses
  (`Chat::park_tail`): a tail that continued from the exchange is then reached through
  it. A greeting is not swapped (`/greeting`) in a chat that has a branch.
- **Ignored where a take-back is**: while a reply is being generated, while a
  messenger's turn holds the chat, and on a sub-agent transcript.

**Editing a message in place (`/edit`).** A message's text is changed where it stands —
nothing under it is removed and no branch is made
([docs/research/message-edit.md](docs/research/message-edit.md)).

- **`/edit N`** opens message N in the input box, which becomes its editor
  ([11.5](#115-input-and-editing-spellcheck)); `/edit` bare lists the person's
  messages and the replies with text, the person's last selected; `↑` in an empty box
  opens the person's last message. The number is resolved on the screen, as `/fork`'s
  is; the stored message is chosen by the orchestrator (`Chat::edit_target`): the
  person's bubble edits its message, a reply **its last round that has text** — its
  tool calls, results and thoughts are not part of an edit. A reply with no text and a
  note row are refused.
- **`Enter` keeps the text** (`Chat::edit_message`): trimmed, as a sent message is;
  the same text and an empty one on a message without a picture write nothing and say
  so. The message gets `edited_at` ([5.1](#51-core-entities-entities)) and the feed
  marks its header ([11.3](#113-the-message-feed)); an assistant message loses its
  `thought_signature`, which signed what the model wrote. The old text is not kept.
  The feed is rebuilt landing on the message (`FeedLanding::Reveal`).
- **The note says what the edit did not change**: that the reply under the person's
  last message answered the earlier text (`Ctrl+R` writes it again, the old reply kept
  as a variant), and that a message inside the part folded into the rolling summary
  ([6.7](#67-history-compression-rolling-summary)) reaches the model through a summary
  written before the edit. The summary is not rewritten.
- **The request reads the line as it now stands**; nothing about an edit enters it.
  The full-text index replaces the message's row.
- **Ignored where a fork is**: while a reply is being generated, while a messenger's
  turn holds the chat, on a sub-agent transcript. A turn that starts by itself while
  the editor is open (a follow-up, the messenger) leaves it open; `Enter` then says a
  reply is being written. A refusal that reaches the orchestrator after such a start
  sends the text back, and the editor opens again on it.

**Confirming `Ctrl+E`/`Ctrl+R` (configurable).** Both operations take what is
written off the conversation — as a branch, so the question is about a key pressed
by accident, not about a loss. They can be protected with a confirmation: the
`interface.confirm_destructive_keys` setting (*Confirm regenerate / take back* in the
"Interface" section, off by default; the field keeps the name it had while the keys
discarded). With the setting on, `Ctrl+R`/`Ctrl+E` don't fire immediately but
open a modal "Confirm" popup (`Enter` — yes, `Esc` — no; `Ctrl+Q`/`F10` still
quit the application through the popup; other keys are ignored, and the popup stays
open). With the setting off — the previous instant behavior. Both operations are still
ignored while generation is running. The popup's state (`ConfirmAction`) lives in
the chat screen; the intent (`RegenerateLast`/`DeleteLastExchange`) is only issued on `Enter`.

### 11.8. Impersonation (writing a message as the user)

`Ctrl+U` makes the model write the next message **as the user** into the input
box. The request-building algorithm:

- the chat's system message (the assistant's persona) is replaced with the
  **impersonation profile's** system message — the user persona the chat's assistant
  profile points at (`Profile.impersonation_profile_id` →
  `AppConfig.impersonation_profiles`); no reference, a dangling id (the persona was
  deleted), or an empty message → a shared default;
- in the history, **user ↔ assistant roles are swapped**, and system/tool messages and
  empty ones are dropped (there are no tools in this mode); the swapped list is then
  made to **alternate, open with a user turn and end with one**: adjacent same-role
  turns merge with a blank line; a leading assistant turn that another turn follows — the
  human's opening line, since nearly every chat is the user's to open — moves into the
  persona as one sentence (`prompt.first_message`); a **trailing** assistant turn — the
  person's last message, unanswered — moves there too (`prompt.impersonation.last`), so
  the model writes the person's next message. Left as a turn it read as a prefill:
  Gemini and Claude from 4.6 refused it with a `400`, Claude 4.5 answered with nothing,
  and llama.cpp handed the message back. An **empty chat** gets one user turn, a stage
  direction (`prompt.impersonation.start`, *"(The dialogue has not started yet. Write
  your first message.)"*) — Gemini and Anthropic refuse a request with no turn, and
  Gemma 3 drops a persona that no user turn carries. A chat that is **one unanswered
  message** of the person's is not impersonated: it waits for the assistant's reply, and
  the note says so and names `/regen` (`ui.impersonation.awaits_reply`;
  [docs/research/greeting-and-impersonation-shapes.md](docs/research/greeting-and-impersonation-shapes.md),
  2026-12-21). Gemma 3's chat template refuses a
  conversation that opens with an assistant turn or repeats a role (`Conversation
  roles must alternate`, a `400` before any prefill) and delivers the system prompt
  only inside a leading user turn — without one the persona never reaches the model;
  Gemma 4's, Qwen's and the three clouds accept the natural shape, and measured on
  both Gemma templates the folded shape gives the same reply for five tokens more
  ([docs/research/gemma-impersonation.md](docs/research/gemma-impersonation.md) §2.1, §3);
- the history is the **compacted** one (§6.7): a folded prefix is replaced by the
  rolling summary block, so impersonation cannot hit the context ceiling a
  regular turn is already protected from. The block is built with the "no
  read-back tools" wording, since this mode carries none. Note the shape it
  produces: a cut always lands on a `User` message, which the swap turns into a
  leading assistant turn — accepted by Anthropic, native Gemini and OpenAI
  Responses (measured 2026-08-08), refused by Gemma 3's template, and folded into
  the persona by the rule above (2026-09-09); the tail still ends on `user`, which matters
  because a *trailing* assistant turn reads as a prefill and the model would
  continue it instead of writing the next message;
- sampling comes from the "Impersonation" subsection (`AppConfig.impersonation_sampling`),
  but reasoning is **forced off** within it (`reasoning_budget=0`): the mode
  discards "thoughts", and for models with thinking "baked" into the chat template, otherwise
  the entire token budget goes into `reasoning_content` and the reply comes back empty
  (cf. §8).

**The impersonation server** (`AppConfig.impersonation_engine`) has three modes
(`ImpersonationMode`): `shared` — the same server as the assistant's (managed or
external), but with impersonation sampling, and on the budget's silent lane —
one of the app's own requests, waiting for room beside a turn or a run,
and never displaced by one — the preview is the user's own request
([6.3](#63-client-side-agentic-loop)), and its prompt — the whole conversation with
the roles swapped under its own system, processed cold, the largest a session
makes (measured: 10 642 tokens where the fresh chat's first turn had 4349, and a
second impersonation right after 4 — the cache's) — is timed by the engine and
offered to the slow-prefill rule of [3.4](#34-managing-the-server-lifecycle) after
`ImpersonationFinished`, on this shared server only, since a separate
impersonation server has a batch and a session of its own the rule does not know
([docs/research/oneshot-samples.md](docs/research/oneshot-samples.md) §3.1); `managed` — a separate `llama-server`
child process; `external` — a separate remote OpenAI-compatible server.

**UI:** while it's being written, the input box is hidden, and in its place is a
non-editable **streaming preview** of the reply with a spinner (`widgets/impersonation_preview`).
Once finished (unless cancelled with `Esc`), the text is placed into the input box; on
cancellation the box keeps its original text. If the input box wasn't empty, its text is passed as a
**seed** — the model is asked to continue what's there (outputting only the continuation), and
the preview shows the seed + the generated continuation.

**Impersonation profiles** (the user personas) are a list of their own —
`AppConfig.impersonation_profiles` (`{id, name, system_message}`), stored in
`settings.json` next to the rest of the globally-configured impersonation
(`impersonation_engine`, `impersonation_sampling`) rather than in `profiles.json`.
An assistant profile references one by id, so "who the assistant is" and "who I am
in this conversation" travel together; several assistant profiles may share one
persona. Deleting a persona doesn't touch the referencing profiles — a dangling
reference simply reads as "not set". The legacy per-profile field
`Profile.impersonation_system_message` is migrated once at startup into a named
persona ("«profile name» (impersonation)") and linked; the field itself stays on
disk (nothing reads it any more).

**Settings** (§11.6): the "Model/server", "Sampling", and "Profiles" sections get
an "Assistant"/"Impersonation" subsection selector. The two "Profiles" subsections
edit **different lists**: "Assistant" — the AI-interlocutor profiles (plus the
"Impersonation profile" field choosing the persona), "Impersonation" — the personas
themselves (selector, name, system message; no tools). `Ctrl+N`/`Ctrl+D` create/delete
in whichever list the active subsection shows.

**The typed routes** ([§11.7](#117-keybindings-preliminary), stage 3): the
persona list and the link are also operable from the chat's input box —
`/impersonation list` (the active profile's persona marked),
`/impersonation new [name]` (created unlinked, the settings `Ctrl+N` parity),
`/impersonation delete <name>` (always confirmed; referencing profiles fall
back to the default text), `/impersonation use <name|default>` (the link on
the active chat's profile; `default` — unset), and
`/impersonation system [text|clear]` (the linked persona's text; bare hands
the current text back for editing, `clear` falls back to the shared default).
Every edit commits through the settings screen's own save paths and applies to
the **next** impersonation — the persona is resolved live at `Ctrl+U` time.

---

### 11.9. Speaking messages aloud (TTS)

Chat messages can be **spoken aloud** with an input-box command
([docs/research/tts.md](docs/research/tts.md); the main engine is OpenAI TTS,
decision 2026-07-23):

```
/tts            speak the last message
/tts N          speak the last N messages (user and model)
/tts all        speak the entire chat conversation
/tts stop       stop playback (drop the queue)
/tts pause      pause (keep the queue)
/tts resume     resume a paused playback
```

**Different voices per role.** If the active mode has a separate "User voice"
(`user_voice`) set and it differs from the assistant's voice, a multi-message
speak-out (`/tts all`, `/tts N`) reads the user's lines in that voice and the assistant's
in the main voice. Implemented with **two engines** of the same provider (the voice is baked into
the client at construction); the role travels through the pipeline (`build_utterances`/`chunk_utterances`
carry `(MessageRole, String)`), and the task picks an engine per chunk's role. With an empty `user_voice`,
everything is read in one voice. Independent of the "Speak roles" toggle
(that one adds spoken prefixes; the voices differ acoustically).

**Pause/resume.** `/tts pause` pauses playback, **keeping the
queue** (unlike `stop`, which drops it), `/tts resume` — resumes it.
Implemented with `rodio::Player::pause`/`play`: the device is opened by the handler and
shared with the background task via an `Arc<Playback>` (`Send+Sync`), so pausing
applies **instantly**. While paused, the queue isn't drained → synthesizing ahead
naturally holds itself back, and the task doesn't finish until playback resumes. Useful for long
text (`/tts all`).

**What gets spoken.** A message = a `user`/`assistant` one with non-empty text (system and
tool messages are skipped — the same rules as for the `F5` conversation copy),
in chronological order. "Thoughts" (CoT) are never spoken: they live
in the separate `Message.thoughts` field. "Speakable" text is extracted from markdown
(`shared/markdown/speak.rs::speakable_text` — a second consumer of the
`pulldown-cmark` events, ADR 0003): code blocks, ` ```mermaid ` diagrams, tables, and
block formulas ($$…$$) are **skipped with a brief spoken note** ("code block
skipped"), inline code is read as text, inline math is converted to unicode
(`latex_to_unicode`), and a link is read as its text only (the URL is omitted). Notes and
optional role prefixes ("User." / "Assistant.") are in **the profile's language**
(axis A, [docs/history/i18n.md](docs/history/i18n.md)): this is spoken content, not UI chrome.

**The provider** (`AppConfig.tts`, the "Speech" tab in the "Model" section, §11.6) —
an independent "server slot", like embeddings (ADR 0002): Anthropic has
no TTS at all, so speech is configured separately from the chat engine. Modes
(`TtsMode`), in the order the *Mode* row cycles through them: `openai` (default,
`POST {base}/audio/speech`, model
`gpt-4o-mini-tts`, voice `onyx` — both verified with a live spike), `gemini` (native
`generateContent` with `responseModalities:["AUDIO"]`, model
`gemini-2.5-flash-preview-tts`, voice `Kore`), `openrouter` — the OpenRouter
gateway's speech route, described below — and `external` — any third-party
OpenAI-compatible TTS server (for offline/non-OpenAI users; a local managed
sidecar is groundwork). The cloud API key is **shared** with chat (ADR 0008) — no need to
re-enter it; if unconfigured → the command replies with a clear hint. For `gpt-4o-mini-tts`
speed is set **in words** in the "Instructions" field (this model effectively
ignores the `speed` parameter). Behavior settings: "Speak roles" (applies to
**every** command variant), "Interrupt on chat switch" (on), and "Interrupt on
generation" (off).

**The `openrouter` mode** (stage 3 of the track of
[3.4](#34-managing-the-server-lifecycle)) has a section of its own,
`tts.openrouter` — `model_name`, `voice`, `user_voice`, `api_key_env`, `url` —
with **no default model and no default voice**: a default that names a model
ages, and the gateway's list is one keypress away
([11.6](#116-the-settings-screen)). Until a model is chosen `/tts` says speech is
not configured, in the "set a model" words every mode has. The section's type
is the cloud one OpenAI and Gemini use, so it carries `instructions` too; in
this mode that field is **never sent** and has no settings row, not being a
field of the gateway's speech route. The key is the provider's one stored key —
the one the chat, impersonation and embedder slots use in their `openrouter`
mode (ADR 0008) — or the environment variable the section names in
`api_key_env`, which is thereby one of the named key variables a model-driven
child process starts without ([9.12](#912-the-code-workspace-project-and-the-code_-tools)).
**The key is not checked ahead of time**, unlike in the other three slots
([3.4](#34-managing-the-server-lifecycle)): there is no engine, no status chip
and nothing that is applied, so a refused key is said by the first request.

The client is the one OpenAI and `external` use (`OpenAiTts`, a constructor per
mode: `cloud`, `external`, `gateway`). It sends `POST {base}/audio/speech` with
`{model, input, voice?, response_format, speed?}` and the key as a bearer
token; the base is `https://openrouter.ai/api/v1` unless the section's base URL
says otherwise, `voice` is sent only when set and `speed` only when it differs
from 1.0, and the two attribution headers travel under the provider-wide switch
(§11.6). What differs from the other two modes is how the audio format is
arrived at:

- **The format is negotiated.** Measured on 2026-09-29 over the gateway's 21
  speech models, no audio format is taken by all of them — `pcm` by 19, `mp3` by
  18 — and the route takes only those two: `wav` is refused by the gateway's own
  schema with a `400`, whichever model is named. So the client asks for `pcm`
  first (raw samples need no decoder), and on a `400` whose body names
  `response_format` it asks **once** for the other format. A refusal about
  anything else is not retried.
- **The answer is remembered per model, for the session** (`FormatMemo`). Speech
  clients are stateless and built per `/tts` command, so the memo is held by the
  orchestrator and handed to each client (`Orchestrator::speech_gateway()` →
  `GatewaySpeech`); the assistant's-voice engine and the user's-voice engine of
  one command share it. What is remembered is what the gateway **did**, both
  ways: a model that stops taking the remembered format costs one refused
  request and is remembered the new way.
- **What came back is read from its label.** `Content-Type:
  audio/pcm;rate=44100;channels=1` (or `audio/L16…`) is raw signed 16-bit
  little-endian samples at the rate and the channel count the label names —
  measured: 24 kHz for most, 44.1 kHz for Fish Audio's four models, a 32 kHz MP3
  from MiniMax, and one model, ByteDance's, answering raw samples in **stereo**.
  A raw label that names no rate is taken for 24 kHz mono, and that is logged.
  Any other label is a container handed to the decoder, and no label at all is
  what was asked for. The label decides and the body is **never sniffed**: raw
  PCM may begin with `0xFFFF`, which is an MP3 frame sync to anything that
  sniffs.
- **A refusal is said in the gateway's own sentence** — `error.message` out of
  its JSON: `TTS: status 400 Bad Request: An explicit voice is required for this
  TTS provider.`, `TTS: status 401 Unauthorized: User not found.` It reaches the
  chat as the localized "speech synthesis failed: …" note every mode has.
- **A voice** is required by most of the gateway's speech models (the `400`
  above), while a few — Fish Audio's — list none and speak without. The
  application does not refuse up front when none is set; the gateway's sentence
  says what is missing.
- **`speed`** is sent as for every provider, but a model may ignore it:
  measured, Gemini and Grok through the gateway produce the same length of audio
  at 0.5, 1.0 and 2.0.

Measurements and the forks:
[docs/research/openrouter-mode.md](docs/research/openrouter-mode.md) §4.4, §13.

**A container is decoded without gapless trimming**, in every mode that plays
one (`shared/tts/playback.rs::decoder`) — a defect the gateway's models exposed
and that was never the gateway's. Gapless playback trims what the first frame's
`Info` tag says the encoder added and counts the frames by the same tag, and a
speech server writes that tag before it knows how long the stream will be.
Measured on the MP3 of the twelve gateway models that answer one: MiniMax's tag
counts **zero** frames, and the demuxer subtracted the encoder's delay from zero
— a panic (integer overflow) in a build that checks for it; Kokoro's counts half
of them, and its sentence stopped at 2.35 s of 4.78 s. Untrimmed, a clip keeps
the encoder's few dozen milliseconds of padding (48 and 66 ms on the two clips
whose tags were true). An `external` server is covered by the same fix: any
server that streams an MP3 can write such a tag.

**Execution.** The orchestrator (the owner of `Chat`) takes a **snapshot** of the conversation
at the moment of the command — so the command also works during generation — and starts
a cancellable background task. The text is cut into chunks
([docs/research/tts-pauses.md](docs/research/tts-pauses.md)): a message's blocks — paragraphs,
headings, list items, the note of a skipped code block — are **packed together**, sentence by
sentence, a line break kept where a block ends, so a heading travels with its paragraph and a
list's items go together; a chunk is closed before the sentence that would take it past its
**soft size** — 200 characters for the run's first chunk (the first sound waits for all of it),
300 for the second, 400 from then on. A sentence longer than that goes whole; only the provider's
hard limit (OpenAI 4096, Gemini/OpenRouter/External 2000 characters) cuts inside one. Messages
are never packed together (a boundary, and maybe another voice). The task runs as a
**pipeline**: chunks are synthesized one after another while the earlier ones play, for as long
as less than **40 s of sound** is queued — enough to hide the next chunk's synthesis even at the
slowest throughput measured, and no more paid for than a stop could throw away. Through 0.22.0
the look-ahead was one *clip* and a reply went as one request per block: a heading's two seconds
could not hide the next paragraph's twenty of synthesis, and the reply fell silent in the middle.
**A stalled request is asked again**: once a chunk's request has run longer than the sound
that was queued when it began — and at least 10 s, or every run's first chunk would go twice —
the same chunk is asked for a second time and the first answer that is not a refusal is kept;
the other request is dropped, closing its connection. Never a third; a refusal waits for the
other request, and both refused is the later refusal. One request took 153 s where 3–15 s is
usual — a two-minute silence the look-ahead could not hide. Speech nobody waits for (a Telegram
voice note, sent whole) keeps one request per chunk.
Every chunk leaves a line in the log — characters, synthesis time, sound, the sound queued when
it began, and the **silence** the listener heard before it (read from the queue running dry, so
`/tts pause` is not one) and whether it was asked twice; a second request is logged when it
goes, and so is which of the two answered; and every run a summary: chunks, sound, the first sound's latency, the audible silences
(≥ 250 ms), the chunks asked twice and whether it was stopped. Playback — a `rodio` queue inside the
process; when no audio device is available (headless/CI/no sound card) → a "audio unavailable"
note, not a panic. Contract: `AppCommand::Tts(TtsScope)`/`TtsStop`,
`AppEvent::TtsActive(bool)`.

**Stopping** is centralized in one orchestrator helper (`tts_cancel`): a new `/tts`
command interrupts the previous one; `/tts stop` stops manually; **per setting** —
switching chats and starting generation; **unconditionally** (an invariant, not a
setting) — taking an exchange back (`Ctrl+E`), regenerating (`Ctrl+R`), a fork or a
switch of branches, and deleting a chat: the text being spoken may have just left the
conversation. While synthesis/playback is in progress,
a quiet "♪ speaking" chip is shown in the status bar.

**A companion's own voice, and replies spoken as they land**
([docs/research/companion-platform.md](docs/research/companion-platform.md) C7 (a), the
owner's F10 (a)). A profile may have a voice of its own — `Profile.voices`, a map from
the speech mode to a voice name, since a voice is a provider's name (`onyx` is OpenAI's,
`Kore` Gemini's) and one chosen under one mode means nothing under another; settings →
"Profiles" → the "Persona" group, *Voice (mode)*, which edits the voice of the mode in
force and, in the `openrouter` mode, lists the speech model's voices as the Speech tab's
row does. Every speech of that profile's chats takes it — `/tts` too — in place of the
mode's assistant voice (`TtsSettings::with_voice`); the user's voice is the settings'; a
mode without one speaks in the settings' voice. Written to `profiles.json` only once one
is set, so no schema step. **Speak replies** (`companion.speak_replies`, a companion
switch, off by default) speaks each reply as it lands in the **open** conversation — the
same road as `/tts` on that one message (`Orchestrator::speak_landed_reply`, called at
the end of `handle_done`): the turn's last assistant message, when it has words and was
neither stopped (`Cancelled`) nor broken (`Error`); not a `/continue`, which would say the
reply again from its start, nor a woken turn's silence; a woken turn's reply in the open
conversation is spoken like any other, and one in a conversation not in view is not
spoken over the one that is. It interrupts what is being spoken, and the stop points
above apply. A failure to set speech up (no key, no URL, no sound device) is said once
and then kept quiet until the settings or a profile change, or speech works again —
every reply would repeat it; a `/tts` the person types always answers. A reply with
nothing to say aloud — a code block alone — is passed over in silence. Spoken when the
reply has landed, not while it streams: the pipeline takes its chunks from a finished
text. Live **GO**: two companions, one in a voice of its own, each reply spoken unasked —
a recording speech server heard each asked in its own voice, and the gateway's
`minimax/speech-2.8-turbo` spoke them in two of its voices, 3/3 each.

---

### 11.10. The tasks screen (F7)

**Everything the app is doing in the background, on one surface** (`F7`, or
`/tasks`; [docs/research/tasks-screen.md](docs/research/tasks-screen.md), every
fork at its recommendation, the user's decisions of 2026-09-06). Three surfaces
reported background work before it, and each answered a different question
badly once more than one run was out: the chat list nests a run under its
parent — one chat at a time, and with no position ([11.2](#112-the-chat-list-an-overlay));
the status bar counts them (*"in background: 2"*); the transcript shows one run
in full. The screen answers the question those left open — *what is the machine
doing for me right now, and where did the last thing land* — in two sections:

- **Runs** — every sub-agent and dialogue run of every chat the list shows,
  cross-profile like the list itself: the ones in flight first (newest first),
  then the landed ones (newest first, the most recent **50** with a counted
  "…and n more" line). A row is the state glyph, the run's title, its parent
  chat, its **position** while it runs (`round 3 · fs_read`, `line 5`,
  `director`; *starting* before the first round) or its **outcome** once landed
  (the chat list's words — cancelled, timed out, failed, round limit,
  unfinished, interrupted — plus *completed*), the elapsed time (`4:12`,
  rendered from `created_at`; nothing is stored) or the finish clock, and its
  tokens. A run in flight is either a child of the turn in flight or a
  background seat ([9.3.2](#93-tools-and-the-agentic-loop)); both are listed —
  a screen whose premise is that nothing the app does is hidden cannot omit
  the run the chat list shows as running — and they differ in one key (below).
- **Follow-ups** — shown only while there are any: the pending follow-ups a
  companion planned ([9.3.6](#936-follow-ups-the-companion-plans)), soonest
  first, cross-profile like the runs — the local time it is due, what about, and
  the conversation it returns to, *paused* while its profile has the switch off.
  `Enter` or `P` opens the conversation; `Del` asks, and a second `Del` cancels
  (`AppCommand::CancelFollowup`) — any other key forgets the question.
- **The app's own work** — the four silent tasks (reflection, notes
  consolidation, self-model consolidation, history compaction), each
  *running*, *waiting* or *idle*: *waiting* is a slot taken with no stream
  open — behind another of the app's requests on the budget's silent lane,
  or waiting for room beside a turn, or displaced by one and waiting to be
  made again ([6.3](#63-client-side-agentic-loop)); read off the budget,
  never stored. There is no last-run time and no last
  outcome, by decision (the research's fork F2).

**Keys**, under [11.2](#112-the-chat-list-an-overlay)'s rule that the footer
names only what works on the **selected** row: `↑↓`/`PageUp`/`PageDown`/
`Home`/`End` select; `Enter` opens the selected run's transcript, read-only,
through the ordinary activation; `P` opens its parent chat; `F6` stops a
**running background** run through the very command `/subagents stop` sends
— not offered on a landed run, nor on a child of the turn in flight, whose
seat that command does not know (such a run ends with its turn, by `Esc` in
the chat) — and **stops a silent task** on a row that is *running* or
*waiting* (`AppCommand::StopBackgroundTask`; **`/tasks stop <kind>`** is the
typed route — the words `reflection · notes · self · compact`, bare `stop`
taking the only running task, listing them by word when several run and
answering with a note when none does, **`all`** taking every running one in
one note and one intent the runtime fans out into this command once per
kind, the running state read off the chat screen's own status-bar flags,
the task named in the note with this screen's words;
[docs/research/tasks-stop-command.md](docs/research/tasks-stop-command.md),
[tasks-stop-all.md](docs/research/tasks-stop-all.md)):
the slot's token is cancelled and the task
lands as *cancelled* — its failure streak untouched, the window it advanced
at spawn **given back** when none of its calls had written to the
profile's memory (a stop postpones: the ordinary cadence makes the same
window due again at the next landing; a round of reads consumes nothing)
and kept once one has (a window written into is never read twice;
[docs/research/stop-refunds-window.md](docs/research/stop-refunds-window.md),
[acted-by-effect.md](docs/research/acted-by-effect.md);
a quit of the app applies the same rule before its exit flush — listening
for the cancelled task's own landing, as long as it takes by default or
up to the limit set in *Tools*, then deciding by its state —
[quit-waits-for-the-landing.md](docs/research/quit-waits-for-the-landing.md),
[quit-settle-roll-and-cap.md](docs/research/quit-settle-roll-and-cap.md),
[quit-refunds-window.md](docs/research/quit-refunds-window.md)),
`SelfModelChanged` still announced for
the two self-model kinds since a partial run may have written — and the
row reads *idle* on the next snapshot; a `/compact` the user typed answers
its stop with one notice, an automatic roll stops quietly and is planned
again at the next landing if the conversation is still over the threshold
([docs/research/stop-silent-task.md](docs/research/stop-silent-task.md));
`Esc` goes back; `F1` is the runtime's. A silent task's row offers neither
`Enter` nor `P`, and `F6` only while it runs. Opening a transcript or a parent chat from here **stashes
the screen as the way back** (`Back::Tasks`, the third way down beside a
search hit and a followed reference, [11.3](#113-the-message-feed)): `Esc` in
that chat returns to the task list — re-asked, since runs may have moved
meanwhile — rather than to the chat list, and the status bar's `Esc` hint says
so.

**Data.** A purpose-built snapshot, `AppEvent::TaskList` (fork F4): the
orchestrator builds every row off what it already holds — the mirrors of the
runs in flight and the records on the chats, through `Chat::children()`, so a
run whose exchange was taken back is on the screen no more than in the
conversation — and sends it in reply to `AppCommand::RequestTasks` and,
unasked, whenever the rows may have changed: on every chat-list emit (the two
projections share their sources), on a run's position step, on a silent task's
begin and end. The screen opens on the key, waiting, and asks; an unasked
snapshot only ever refreshes an open screen (or the one stashed behind a chat)
and never opens one — it would steal whatever the user was reading. The
position is what the orchestrator did not have before: the report the
status-bar chip gets straight from the task (`SubagentProgress`) now also
travels to the orchestrator as a progress step (`TurnProgress::ChildProgress`)
and is stored on the run's mirror (fork F3), so a background run's position
outlives whichever screen happens to be open. The status bar's count and the
screen's running rows are one predicate (`BackgroundRun::is_out`), pinned by
test. While a run is out the screen repaints once a second so the elapsed
column moves — and while a silent task runs it re-asks for the rows on that
tick, since *waiting* flips inside the task; a list that is all landed and
idle repaints on input alone (fork F5).
Nothing is stored for the screen's sake: closing the app forgets the ordering,
not the runs.

### 11.11. The notes screen (`/notes`)

The assistant's notes about the person and their world, made readable and
editable by the person ([docs/research/companion-platform.md](docs/research/companion-platform.md)
C3; `screens/notes.rs`). Before it a person could not see what the companion
remembered about them, nor make it forget; with *Notes in the prompt* (§6.6) a
note now steers a conversation unasked, so the two came in one stage (research
§7: no memory the person cannot read). No chord — typed only, like `/local`.

- **The list** — every note of the active chat's profile, newest change first:
  a mark, the note's age (`(5d)`), its text on one line, its tags. The profile's
  `@self` observations are not here (they are the self-model's, `F3`), and
  neither is a superseded note.
- **What this conversation was shown** — the panel's first lines say whether
  this conversation's prompt carries notes and how many, marking them `◆` in the
  list (or that none was near enough to its opening, or that *Notes in the
  prompt* is off for the profile), and list the self-model's observations it
  carries. They are picked exactly as a turn picks them — the same switches,
  query and memory cut (`notes_for_prompt`, `injection_recent`) — so the view
  answers "why did it bring that up?".
- **`Enter`** opens a note: when it was written and last changed (local date and
  time), its tags, its whole text, its links to other notes (`→ supports: …`, an
  observation marked) and the notes it replaced (`note_supersede`,
  `note_merge`) — kept as its trace, hidden everywhere else. `↑/↓` scroll it,
  `Esc` returns to the list.
- **`E`** edits the text in a multiline editor (an emptied text saves nothing);
  the note is re-embedded, so its search and its pick follow the new words.
  **`T`** edits the tags, comma-separated; the reserved `@self` is never shown,
  and dropped if typed, so a note cannot be turned into an observation.
  **`Del`** asks — `Del` again deletes the note outright, with its vector, its
  source citations and its links; any other key keeps it. All three act on the
  selected note or the opened one.
- **`/`** (or `.`, the same key under a Russian layout) searches the notes'
  text and tags as you type; `Enter` keeps the search, `Esc` drops it. `Esc` on
  the list drops a search in force before it closes the screen.

The screen is a projection: it opens at once, says it is reading, and asks
(`AppCommand::RequestNotes`); the orchestrator answers with a `NotesView` from a
task, since picking what the prompt carries embeds the opening. Every edit is
`AppCommand::EditNote` and is answered with a fresh snapshot, so the screen shows
what was stored. An edit cannot reach an `@self` note, whatever id it names. A
reply that arrives while another screen is in front is dropped — it never opens
the screen.

### 11.12. Notifications

**What.** When a companion with *Notify me* on (`Profile.companion.notify`, off by
default, §10) writes unasked and the person is not looking, the app says so
outside itself ([docs/research/companion-platform.md](docs/research/companion-platform.md)
C5 (a); the owner's F6 (a)): a woken turn's reply ([9.3.6](#936-follow-ups-the-companion-plans),
§9.3.2) landed while the terminal's window is **not known to be in focus**, or a
follow-up come due in a conversation the person is not in — whatever the focus,
since they are elsewhere in the app or away from it. A reply in the open
conversation of a focused terminal sends nothing.

**Focus.** The runtime asks the terminal for focus reports (`EnableFocusChange`,
lifted on exit and in the panic hook) and hands each to the orchestrator
(`AppCommand::TerminalFocus`). A terminal that never reports leaves the person
"not looking" — a notification too many rather than one missed; inside tmux the
reports need `set -g focus-events on` (measured, tmux 3.8: a switch to another tmux
window reports focus lost, and so does the terminal's window losing focus). Measured
on Linux, every terminal below reports focus changes; WezTerm does not report the
focus a window opens with, and kitty on Wayland misses the first change after its
window opens — until then the person counts as not looking.

**How** (`settings.json` → `notifications`, settings → *Interface* →
*Notifications*; `shared::notify`):

- **The terminal escape** (`escape`): `osc777` (the default —
  `ESC ] 777 ; notify ; title ; body BEL`, which Ghostty, WezTerm, kitty and
  foot show, and Windows Terminal from Preview 1.26 (2026-10-02) only with
  `compatibility.allowOSC777` on in its profile — 1.24 and 1.25 ignore it, which the
  owner's look on 1.24 found; measured on Preview 1.26.2734.0 with the window
  minimized: a toast with the title and body as sent, and none without the
  setting), `osc9` (`ESC ] 9 ; text BEL` — iTerm2; kitty, WezTerm, Ghostty and foot
  show it too, as one line: the whole text as the title, or under Ghostty's name) or
  `off`. One, never both: a terminal that knows both would show two. A
  terminal that knows neither drops it — measured on the Windows console with VT
  processing on, as the app runs it: all four shapes left nothing on screen.
  Measured on Linux (Arch's packages; X11 under Xvfb and Wayland under a headless
  sway, a session bus, dunst): WezTerm 20260716, Ghostty 1.3.1 and kitty 0.49.2 hand
  OSC 777 to the desktop's notification service with the title and body as sent,
  whether their window is unfocused, focused, minimized or hidden. foot 1.28.0
  (Wayland) does too, but holds it while its own window is focused
  (`desktop-notifications.inhibit-when-focused`, on by default) — a notification from
  another tmux window in a focused foot among them; `inhibit-when-focused=no`
  delivers it. rxvt-unicode 9.31 shows neither escape: 777 is the number its perl
  extensions answer to, and none for `notify` ships with it. Inside
  tmux the escape is wrapped in DCS passthrough, as OSC 52's is, and reaches the
  terminal only with `allow-passthrough all`: with `on`, tmux passes it from a pane
  on screen only and drops it while the person is in another tmux window — the case
  a notification exists for (measured, tmux 3.8; the docs had said `on`). Read
  leniently, like the code-block background: a value a newer version adds reads as
  the default.
- **The bell** (`bell`, on): `BEL` after the escape — what tmux marks the window
  with and passes on with no setting at all, the reason it is on by default. What a
  terminal does with it is its own setting: Windows Terminal plays a sound by
  default, flashes the taskbar button with `"bellStyle": "all"` (or `"taskbar"`), and
  from Preview 1.26 shows a desktop notification with `"bellStyle": "notification"` —
  *"Activity in tab «…»"*, none of the app's words; with that and
  `compatibility.allowOSC777` both on, one toast arrives, the escape's (measured).
  rxvt-unicode makes it a desktop notification with its own `bell-command`
  extension — `URxvt.perl-ext-common: default,bell-command` and
  `URxvt.bell-command: notify-send "rxvt-unicode" "bell"` in `~/.Xdefaults`
  (measured: one per bell in every window state, and through tmux with no setting;
  the same two lines given with `-xrm` did not fire).
- **ntfy** (`ntfy_url`, empty by default): a `POST` of the body to the topic's URL,
  the title in its `title` query parameter (UTF-8 where a header is not), the
  token — a stored secret, `SecretKey::NtfyToken`, never in `settings.json` — as a
  bearer. Sent from a task with a 15-second timeout; a failure is logged and told
  once a session, naming the setting.
- **The words** (`with_text`, off): the title is the profile's name and the app's;
  the body is *"Wrote to you in «chat»"* or *"Has something for you in «chat»"*,
  in the interface's language — the start of the message only when this is on. A
  public topic is readable by whoever knows its name, and the settings say so.

Every field is cleaned before it is sent: control characters (an escape's own
terminators among them) and line breaks become spaces, the title cannot carry the
`;` that would end it early, and each is cut at 200 characters. The log says what
was sent and what was held because the person was looking (`notification sent`,
`notification held`), so a notification that never appeared can be told from one
that was never sent.

### 11.13. The messenger bridge

**What.** A profile with *Messenger bridge* on (`Profile.companion.bridge`, off by
default, §10) and a bot token is reachable from Telegram while the app runs
([ADR 0013](docs/decisions/0013-messenger-bridge.md);
[docs/research/companion-platform.md](docs/research/companion-platform.md) C5 (b); the
owner's F6 (a) and the ADR's D1–D5). One bot per profile (D4): the person makes it with
Telegram's @BotFather and sets its token in settings → *Profiles* → *Companion* →
*Telegram bot token* — a stored secret (`SecretKey::BridgeToken(profile)`, bound to the
machine, never in `profiles.json`). The app polls the bot (`getUpdates`, long polling:
every call outbound, nothing listens) from the moment the switch and the token are both
there until either goes, the profile is deleted or the app quits
(`app/orchestrator/bridge_task.rs`).

**Who.** One account per profile, paired by a one-time code. `/bridge pair` in a chat of
the profile shows eight characters, good for ten minutes, and a link
`https://t.me/<bot>?start=<code>` that sends them in one tap; the sender's Telegram user
id — which never changes, unlike a name — becomes `Profile.bridge.account`, its
`@name` kept beside it for the settings. A message from any other account is dropped,
unanswered and unkept, with one log line and no content. `/bridge unpair` forgets the
account; `/bridge` alone says the state — the bot, the account, the conversation. Only
private chats are read, never a group, a channel or another bot. A forwarded message
reaches the model as *"Forwarded from <name>:"* with the text quoted under it — shown,
never asked.

**Where it lands.** The profile's bridged conversation (`Profile.bridge.chat`, D2): made
by the first message, marked unread in the list while it is not open, openable like any
chat. `/new` in Telegram makes the next and sends its greeting; the previous stays in the
list. What the person types into it at the terminal is answered at the terminal.

**The turn** (D1, `app/orchestrator/bridge.rs`). A message from the phone runs in a
**seat** of its own beside the terminal's turn, under the shared session budget (§11.6,
*Sessions*): with one session the two take turns between requests. A chat never has two
turns — what arrives while its turn runs waits, and one turn answers it all when that
lands. The landing is the terminal's: title, compaction, reflection, the language-model
history, follow-ups. The seat's stream reaches the screen only while its chat is open,
from a mirror a late opening resumes; typing into that chat waits for it (the text goes
back to the box), `Esc` stops it, as `/stop` in Telegram does, and switching chats does
not. Its tools (D3): the profile's set less every tool marked dangerous — `python_exec`,
`fs_write`, the workspace's editing and command tools, every MCP tool — whatever
`confirm_dangerous` says, since nobody at the terminal can answer a popup; a sub-agent
inherits the reduced set. The terminal does not speak a seat's reply (§11.9).

**What Telegram shows** (D5 (b)): *typing…* (`sendChatAction`, sent again every four
seconds) while the turn runs, then the reply whole (`shared/markdown/telegram.rs`):
markdown as Telegram's HTML subset — bold, italic, strikethrough, code, code blocks,
links, quotes; a heading bold, a list a line per item, a table a monospaced block — cut
between top-level blocks into messages of at most 4096 characters, a block longer than
that by lines, and sent again as plain text if Telegram refuses the markup. Thoughts and
tool cards stay at the terminal. A stopped reply ends *stopped*; a turn with no words
says why; a silence (§9.3.6) says nothing. The messenger's commands: `/new`, `/stop`, and
`/start` — with a code, the pairing; bare, a hello; any other is answered with the list.
A sticker, an audio file, a round video or a file that is not an image is answered *"I
read text, pictures and voice messages here; other files not yet."*

**Pictures.** A photo, an image sent as a file (`image/*`) or an album reaches the model
on the person's message, its caption as the words — the way `/image attach` puts an
image on the next message (§9.10). The bot's poller fetches it (`getFile`, then the
download) **before** the message goes up, so a photo and the question sent after it
arrive in order; and only the paired account's — the orchestrator keeps the poller told
who that is, so a stranger's pictures are never downloaded. Each is prepared as an
attached image is (`features/image_prepare.rs`: png or jpeg, downscaled to
`images.downscale_px`), within `images.max_bytes` and a bot's 20 MB, at most
`images.max_count` to a message; an album — one message per picture, the same
`media_group_id` — is gathered back into one. A picture that does not make it is said to
the phone in a line: too large (with both sizes), not an image this app reads, more than
a message takes, or the download's own error; its caption is still answered. A forwarded
picture's caption is quoted like a forwarded text. A model that takes no images reads
the marker that says so (§9.10) and tells the person. A change of the image settings
starts the bots again.

**Voice notes** (stage C; the owner's D6–D9). A voice note (`voice`, OGG/Opus) from the
paired account is fetched by the poller as a picture is — before the message goes up,
so it and what follows arrive in order — and heard there by the **speech-recognition
slot** (`settings.json` → `stt`; settings → *Model/server* → *Recognition*;
`shared/stt/`): `openai` (OpenAI's `/audio/transcriptions`, default model
`gpt-transcribe`), `openrouter` (the gateway's route, no default model — the picker lists
its transcription models, `?output_modalities=transcription`) or `external` (any server
with that API: vLLM, speaches, LocalAI, whisper.cpp's server — a key of its own). A cloud
mode reads the provider's stored key, shared with chat (ADR 0008); the orchestrator keeps
every bot told of the settings as they stand (a `watch`), so an edit needs no restart.
The note goes as Telegram sent it; a server that refuses it (`400`, `415`, `422`) is sent
it once more as 16 kHz WAV, decoded in process (`shared/voice_note.rs`: `opus-rs`, a
pure-Rust port of libopus, and `ogg`), and that server is remembered as one that wants
WAV for the session. No language is named unless `stt.language` is set: the recogniser
detects it, and Telegram's `language_code` — the client's language, not the note's — is
never used, since a wrong hint made Whisper translate the note
([research §3.8](docs/research/companion-platform.md)). The transcript is the person's
message (D7 (a)), marked as spoken (`Message.voice`, the note's length; additive, ADR
0006 F12): the feed shows *voice message 0:12* beside the person's header, the model reads
the words under *(A voice message, transcribed by speech recognition — a word may be
misheard.)*, in the profile's language, and the recording is not kept. A caption follows
the transcript; a forwarded note is quoted as a forwarded text is. A note that is not
heard is said to the phone in a line — recognition not set up, too large, the download's
error, the recogniser's refusal, nothing heard — and, when it is the settings' or the
recogniser's doing, told once in the terminal until the settings or a key change; its
caption is still answered. A stranger's note is never downloaded.

**Answered by voice** (D8 (b), D9 (a)). While the profile speaks its replies
(`speak_replies`, §11.9), a turn that answers a voice note — the person's last message
one, and the turn not woken by the app — sends its reply as text at once, then, with
*recording a voice message…* shown, as a voice note (`sendVoice`): synthesised as the
terminal would speak it (§11.9 — code blocks passed over, the profile's voice under the
speech mode), every chunk made mono at one rate, and written once as OGG/Opus at 48 kHz,
whatever the speech mode answered in. A typed message, a follow-up, a background result,
a stopped reply: text only. A reply with nothing to say aloud goes as text alone; a
synthesis or a `sendVoice` that fails costs the voice note only, said once in the
terminal.

**Pictures it drew** (docs/history/image-generation.md F9, stage 2). A turn from the
phone may draw (§9.15 — `image_generate` is not dangerous). Its words go first, whole,
as any reply's; then each picture the turn drew goes as a photo (`sendPhoto`), in the
order drawn, with *sending a photo…* shown while it goes up and the chat's file name
under it (`image-3.png`) — the name a change can be asked for by. However the turn
ended: a picture the provider drew was paid for and is kept. The original goes as it is
when Telegram takes it as a photo — PNG or JPEG, at most 10 MB, width and height
together at most 10 000 px; anything else goes as a JPEG copy at most 2560 px on its
longer side (`features/bridge/telegram.rs`), since Telegram recompresses every photo to
JPEG either way, and the original stays in the chat's files. A photo that does not go —
Telegram's refusal, a network still down after the retries, a file that cannot be read —
is said to the phone in a line naming the file and the reason, and in the terminal. A
picture a turn at the terminal draws stays at the terminal, as its words do.

**Unasked.** A follow-up come due in the bridged chat (§9.3.6), or a background run's
result there (§9.3.2), wakes a seat at once, the chat unopened, and the reply goes to
the phone — within the follow-ups' own quiet hours and day's cap. The bots start before
the follow-ups that fell due while the app was closed are delivered, so those reach the
phone too.

**Failures**, each said once in the terminal: a refused token (`401`) stops that bot
until a new token is set; another program polling the bot, or a webhook set on it
(`409`), is named in Telegram's words and the bridge goes on trying every thirty
seconds; a reply that did not reach Telegram is said with its reason and stays in the
conversation; network errors retry with a back-off, quietly. A message that arrives
while the engine is not ready is told so, and answered when it is.

**Privacy** (ADR 0013, rule 4). A bot chat is encrypted between each party and
Telegram's servers, not end to end: Telegram can read every message and every picture
the bot sends. A voice note is
heard by the recognition slot's provider too. The switch's description says both before
it is on. The history stays on this machine. A fork
(`/profile fork`) and a carried companion (`mindfork companion export`) take neither
the bot nor the paired account; a deleted profile's token is removed.

**Server.** Telegram's own Bot API, unless `settings.json` → `bridge.telegram_api`
names a self-hosted `telegram-bot-api` (not on the settings screen).

## 12. Configuration, portability, migration

### 12.1. Configuration

- `settings.json` (serde) with a `schema_version` field for future migrations.
- Profiles — `profiles.json`; chats — `chats/{id}.json`; notes/RAG — `data.db`; the personal dictionary — `personal_dictionary.txt`; dictionaries — `dictionaries/`; backups — `backups/`. All in the **data directory**, portable by default — the `data/` subdirectory next to the binary (keeping data separate from build/service files/caches). Logs — `logs/` there as well.
- **Installation defaults** are set by a `defaults.json` file next to the binary (`Defaults` = `DataLocation` + `default_language`): the storage mode (`mode`/`path`: `portable` → `data/` next to the binary; `system` → the standard OS folder via the `directories` crate; `path` → a custom directory) **and** the scaffold language for new profiles (`default_language`: `ru`/`en`, axis A — [docs/history/i18n.md](docs/history/i18n.md); an installer will fill this in based on the user's choice). The file always sits next to the binary (outside the data directory) — it's about the installation. No file / an empty one → portable mode + language `ru`; for backward compatibility the old `location.json` (storage mode only) is read; a corrupt JSON file → startup fails. No file beside a binary **cargo installed** (listed in `../.crates2.json`) with no `data/` beside it yet → the `system` mode instead ([§5.2](#52-data-storage)).

### 12.2. Schema versioning and migration

**The JSON migration framework** ([ADR 0006](docs/decisions/0006-data-schema-versioning.md), release-engineering.md §3.4). A clean Value-level framework — `shared/storage/schema.rs` (version constants, `JsonArtifact` = `current` + `detect` + a `Step` chain, an `Assessment` verdict); file I/O, gates, the pre-migration backup, and control-parsing — `features/data_migration.rs::run`, called from `main.rs` before opening storage (both the TUI and the CLI `import` path). The orchestration lives in `features` (not `shared`), since the pre-migration backup is `features::backup`, and `shared` can't depend on `features` (FSD).

- **Version detection is structural** (the format doesn't change today): `settings.json` — by the `schema_version` field (absent → 1); `profiles.json` — a bare array → 1, otherwise the `schema_version` field; `chats/<id>.json` — by the `v` field (absent → 1; not written while the schema is 1) — zero churn on existing files.
- **Timing — eager on startup**: `run` builds a plan (files with a version `< current`); if the plan is non-empty → **one** pre-migration backup (`backups/pre-migrate-<date>.zip`, its manifest recording the schemas before the step — [§12.3](#123-backup-and-deletion)) before any write (failure → the migration is aborted, data untouched) → the `Step` chain → **control-parsing** into a typed struct (if the migrated data doesn't parse → refuse, the file isn't rewritten; the refusal is for a step's fault, so a chat file is planned only when it holds a chat — one that is not a JSON object, or parses as a chat neither before its steps nor after them, such as `{}` or a note saved into `chats/`, is skipped with a warning and left on disk like a corrupt one, and the start goes on) → an atomic write of the migrated `Value` (temp+rename+`.bak`). While every schema is 1, the plan is always empty (the path is dormant, covered by a test on a synthetic artifact).
- **Downgrade guard**: a file version newer than the application → startup refuses with a localized message (silent corruption is worse than a refusal).
- **Typed gate**: a `settings.json` or `profiles.json` at the current version is parsed by the gate into its **typed** structure, not only as untyped JSON. A value the structure refuses — a misspelt enum value, one a newer version wrote (an additive change bumps no schema, so the downgrade guard does not see it), a wrong type — refuses the start with a localized message that carries the file and serde's own error: the value, the values that would have been accepted, the line and column. Nothing is written. Read with a fallback to the defaults, such a file used to cost every setting and every stored key, and then — at the first save, which happens at start-up — the file itself ([docs/research/settings-typed-parse.md](docs/research/settings-typed-parse.md)). Hence the rule for every reader of `settings.json`: **a failed parse is never answered with the defaults.** The start, `import` and `llama remove` refuse (the last names `--force` as the way round); `backup`, `restore` and `stats` take the two values they need from the raw JSON ([§12.3](#123-backup-and-deletion)); the CLI's language is read from the raw JSON too, so the refusal is printed in the language the file names. A field meant to outlive its own enum is read leniently by a reader of its own (`interface.theme_mode`, §11.6; `interface.code_block_background`, §11.4; `interface.newline_key`, §11.5) and passes the gate — the gate decides nothing itself. A chat file that does not parse is still skipped with a warning and left on disk.
- **Bump policy**: an additive change (a field with `#[serde(default)]`, a table/column with a default) — no bump; a breaking change (a rename/move/semantic change/removal) — bump the constant + a migration step + a golden fixture of the old format + a CHANGELOG entry (the "Data" section). **A new value of an existing enum is breaking**, though nothing in the file moves: an older binary fails the parse of the whole file on a value it does not know, so the bump is what makes its refusal the downgrade guard's — "created by a newer version" — instead of the typed gate's unknown variant, or, before the gate existed, a silent reset (`SETTINGS_SCHEMA` 3→4 below).
- **SQLite** (`data.db`): the schema version is `PRAGMA user_version` (`DB_SCHEMA = 1`), a version-aware runner in `db/mod.rs::migrate`. The idempotent `baseline_ddl` (`CREATE … IF NOT EXISTS`) runs **every time** — this way new tables/indexes are added to existing databases **without** bumping the version (additive DDL and `user_version` are independent; `user_version` only tracks breaking steps). A fresh/existing database with `user_version = 0` is stamped with version 1 (not a data migration — no backup needed). Breaking steps (`DB_STEPS`, currently empty) run **each in its own transaction together with the `user_version` update** (a full rollback on error). A downgrade (`user_version` newer than the application) — startup refuses. The downgrade guard and the decision about a **shared** pre-migration backup (whether JSON **or** the DB needs migrating) are coordinated with JSON in a single `data_migration::run` step before storage is opened; the actual DB migration happens later, in `Db::open`. At that moment the DB isn't open yet (quiescent) → its files in the shared zip backup are consistent without a separate SQLite backup API.

**Import from external applications** (a one-time operation, not to be confused with schema migration):

- **The neutral exchange format `mindfork-import`** ([docs/import-format.md](docs/import-format.md), stage 1 of the "plugins" track — [docs/research/plugin-system.md §5](docs/research/plugin-system.md)): an external (possibly private) **converter** reads the source application's format and emits one JSON file (profiles + chats + optional global sampling/interface settings); the application imports it via the `mindfork import <file>` command (`features/import.rs`). Knowledge of non-public source applications (LameLLaMA) lives in the converters, not in the monolith. Properties: **idempotency** (deterministic UUIDv5s derived from stable `key`s; an optional explicit `id` — continuity with what was previously imported), strictness about structure (a wrong `format`/duplicate keys/a reference to a missing profile/an unknown role/a message without `text` → a clear error, which names a `content` key standing in for `text`) with tolerance for extension (unknown fields are ignored), a downgrade guard on `version`, tolerance for a BOM. Source settings are applied partially (only the fields that are set). The former `import-lamellama` command (an importer baked into the monolith) has been **removed** — its role is now played by the "converter → `import`" pair.

**The first real step** (2026-08-23): `SETTINGS_SCHEMA` 1→2 — when the subagent gained tools ([§9.3.2](#932-call_subagent)) its one-request timeout `tools.subagent_timeout_secs` became the whole-run `subagent_run_timeout_secs` (600 s) and the per-reply cap's default rose to 4096; the step renames the key, drops a value left at the old default (so the new one applies) and carries a changed value over. **`CHAT_SCHEMA` 1→2** (the same track, next stage): every old `call_subagent` record — in `messages` and in the `deleted` archive alike — gets a transcript synthesized from what it already holds (the persona and the message from `arguments`, the reply from `result`, the reply's time from the `Tool` message that answered the call; a record with no result becomes an instruction with no reply and no outcome), under a deterministic id (`Uuid::new_v5` over chat id + call id, so a restored backup migrates to the same `chat://` addresses), and the file is stamped `v = 2` — which `Chat` now **writes on every save**, so a migrated file is never handed to the step again. Nothing existing is removed or rewritten: the migrated file is a superset of the old one. **`CHAT_SCHEMA` 2→3** stamps the version an older binary refuses politely once a file may carry a dialogue run ([§9.13](#913-the-directed-dialogue-run_dialogue)) — no shape change. **`CHAT_SCHEMA` 3→4** repairs data the removed title cap had already cut: a **run** title of exactly the old 100 characters, not the user's own (`renamed_manually`), is rewritten with what `initial_title` would have produced had the cap never existed — the persona's name, else the first line of the instruction, which the run still holds as its first `User` message ([§11.2](#112-the-chat-list-an-overlay)). The re-derivation must **start with** the stored title, so the step can only ever give a title its tail back, never replace one; a chat's own title (model-written or typed) has no source to re-derive from and is left alone, and so is a dialogue's `A ↔ B`, whose labels may be a localized default a `shared` step cannot reproduce. Idempotent by construction: a restored title is no longer the cap's length. **`SETTINGS_SCHEMA` 2→3** (2026-09-18) raises the default reply budget from 2048 to 16384: that number covers the model's **reasoning** as well wherever a provider bills it that way, and 2048 predates all of them — measured on `gemini-2.5-pro` with thinking on, 1697 tokens of thinking left 347 for the answer and the reply came back cut, while the same question at 16384 finished on its own ([docs/research/robustness-and-defaults.md](docs/research/robustness-and-defaults.md) F5). A value left at the old default is **rewritten**, a value the user typed is kept; unlike the 1→2 step this writes the number rather than dropping the key, because `SamplingConfig::default()` has no limit of its own and a dropped key would mean *no cap*, which is a different decision. **`SETTINGS_SCHEMA` 3→4** (2026-09-29) **changes nothing in the file but the version.** 4 is the first schema in which a slot's `mode` — the assistant's, impersonation's, the embedder's, and the speech slot's `tts.mode` ([11.9](#119-speaking-messages-aloud-tts)) — may read `"openrouter"` ([3.4](#34-managing-the-server-lifecycle)), and a mode is a strict enum: a binary that does not know the value fails the parse of the whole file. What such a binary then did depended on its age — 0.12.0 refuses to start, naming an unknown variant; 0.11.2 and earlier fell back to the defaults in silence and wrote them over the file, stored keys included. With the version raised, every older binary that has the downgrade guard refuses **before** it reads a value, and says why: the data was created by a newer version. The step stamps the version **whether or not any slot uses the new mode** — a file stamped only once it held the value would be readable by an older binary until the day the mode was selected, and then not, with nothing about the application having changed that day. A pre-migration backup is made as for every migration, and it is the way back. Nothing is moved into the new mode: an `external` section that holds the gateway's URL is still `external` after the step, and the new sections read as their defaults (`openrouter.attribution` on; `tts.openrouter` empty, with no model and no voice). The speech slot's mode came with a later stage of the same track and **has no step of its own**: it is one more slot whose mode may name the gateway, which is what 4 already says, and no build with schema 4 had been released when it was added. The video slot's selector, which came with the track's last stage, **owes no step in any release**: `video.provider` and the section `video.openrouter` are new fields beside the ones a file has always held, not a new value of an existing enum ([9.9](#99-watching-a-youtube-video-youtube_watch)). A file written before them reads as Gemini with its model where it was, and an older build ignores fields it does not know — so `settings.json` stays at schema 4. Chats (`metadata.mode`) and `data.db` (`llm_history.mode`) carry the same value and need no bump of their own, since an older binary never gets past `settings.json` ([docs/research/openrouter-mode.md](docs/research/openrouter-mode.md), fork F3). `profiles.json` stays at 1. **`SETTINGS_SCHEMA` 4→5 and `CHAT_SCHEMA` 4→5** (2026-10-01) are the same kind of step, for the same reason: **nothing in a file changes but the version**, and 5 is the first schema in which a reasoning effort may read `"max"` ([8.1](#81-mapping-onto-the-openai-compatible-api)). The effort is a strict enum and it is stored in three kinds of file — `settings.json` (the assistant's and impersonation's sampling), a profile's `default_sampling`, and a chat file, where it sits in the chat's `sampling_override`, in a sub-agent run's, and in the `metadata.sampling` of **every reply**, the record of what the reply was generated with. The value was added with no step, and what 0.13.0 does with it was then measured on the binary, one file at a time: `settings.json` and `profiles.json` holding it are each a refusal to start that names an unknown variant, and a chat file holding it is **skipped** — the rule that keeps one damaged file from blocking the start — so the application started and the chat was missing from its list, with one line in the log; `stats` counted it all the same. With both versions raised, 0.13.0 refuses the root before it parses a value, and says the data was created by a newer version. Both steps stamp **every** file, whether or not it holds the value. The chat step is the one that departs from the `openrouter` precedent above, where the chats rode on the settings' stamp: for a root downgraded in place the settings still answer first, and the chat stamp is for the file that arrives without them — a `chats/` folder copied by hand into an older version's root — where the alternative is the silent skip; measured, 0.13.0 refuses such a root naming the chat file. `profiles.json` **takes no step**: the start reads `settings.json` first, so the refusal is made there before a profile is parsed, and a step would have been the first change of that file's shape — a bare array has nowhere to carry a version — bought for a refusal already made. Nothing is moved to the new value. What would have caught the omission is now in the build: the storage module's tests name, in a `match` with no wildcard arm, the schema each value of the scale arrived in, so a new variant does not compile until its author answers that question. **`SETTINGS_SCHEMA` 5→6** (2026-10-18) is a value step again, the shape of 2→3: a `self_model.prompt_cap` of **exactly** 1200, the default through 0.9.4, is rewritten to 4000, the default since 0.9.5 ([§17.5](#175-parameters-settings)). An existing file had kept its stored number when the default rose, so an installation from before it that never touched the setting was still at 1200, where a mature profile shows 7% of one observation and one trait ([docs/history/self-model-observations.md](docs/history/self-model-observations.md) §3.4). Any other value is kept, because a small cap is a real choice on a small local window; a 1200 chosen on purpose cannot be told from the default and is raised too — the price 2→3 paid for 2048, accepted by the owner on 2026-10-18 (fork B′ there). Both numbers are frozen in the step, and the value is written, not dropped, so the step describes one transition whatever the default becomes. **`SETTINGS_SCHEMA` 6→7 and `CHAT_SCHEMA` 5→6** (2026-10-19) are stamps again, for the `deepseek` mode ([docs/history/deepseek-mode.md](docs/history/deepseek-mode.md), D1): a slot's mode may read `"deepseek"`, and so may the `metadata.mode` every reply records. Nothing in either file moves and nobody is moved to the new mode. The chat files take the stamp for the reason `max` gave them one: one reply in the new mode is enough for 0.20.0 to skip a chat file that arrives without its settings, in silence. The storage module's ledger names `ServerMode` in the chat files beside the settings, `openrouter` at the 4 the chats had when 0.13.0 first wrote it. **`CHAT_SCHEMA` 6→7** (2026-10-29) is a stamp too: a stored file's `origin` may read `"generated"`, a picture `image_generate` drew ([9.15](#915-drawing-a-picture-image_generate)), and one such file is enough for 0.22.0 to skip a chat in silence. Nothing moves. The settings take no step: the picture slot is a section of its own, `image_gen`, which an older reader skips whole — and its `provider` may read `grok` with no step either, the value having come before the first release that writes the section. A message image may carry `file_id`, the stored file it is a copy of (`/image generate`), written only when it is one: an older reader ignores the field and lists the pair as two items, which costs a refusal by a shared name and no data — no step. **`CHAT_SCHEMA` 7→8** (2026-11-02) is a stamp as well: a run's `kind` may read `"story"`, a chapter of a story written in the background ([9.16](#916-the-story-tools-fabula-experimental)), and the kind is a strict enum, as the dialogue's 2→3 found, so one such run is enough for 0.23.1 to skip a chat in silence. Nothing moves. The settings take no step: the story's switch, time limit and budget are fields of `tools` an older reader ignores. **`CHAT_SCHEMA` 8→9** (2026-11-18) is a stamp of another kind: no enum gained a value an older reader fails on. 9 is the first schema in which a chat file may hold `branches`, the tails of the conversation that are off the line ([11.7](#117-keybindings-preliminary), [docs/research/chat-branches.md](docs/research/chat-branches.md) §3.2). The field is additive in shape — a new key with a default, written only when non-empty — and takes a step all the same, for what an older binary does with a file that holds it: it parses the file, skips the key it does not know, shows the line, and **writes the file back without the branches** at its first save, which a typed draft is enough to cause. Whole stretches of conversation the person meant to return to would be gone with no refusal and no line in the log. Stamped, the file is refused by its version before it is parsed. Every file is stamped, whether or not it has a branch. The settings take no step. A parked tail's `cause` is a strict enum new with the field, its four values named at 9 in the storage module's ledger. **A step that changes messages visits every list of them** through one walker (`chat_steps::message_lists_mut`): the line, the parked branches' tails and the archive's — the two steps that walk messages (1→2, 3→4) go through it, and a later one cannot visit two of the three by following their example.

### 12.3. Backup and deletion

- **Soft delete is mandatory** (`is_hidden`; cascading profile→chats→notes/RAG). A chat's stories go with it: a story counts as deleted while its chat is hidden, which is read from the chat and never stored twice, and its files stay ([docs/history/fabula.md](docs/history/fabula.md) §6, T4).
- A chat-file backup on save (atomic write-rename).
- **Backing up/restoring all data** — a TUI-free CLI (`features/backup.rs`): `mindfork backup [-o FILE] [-c 0..9] [-p PASSWORD]` (zips the data directory: `chats/`, `dictionaries/`, `locales/`, `themes/`, `files/`, `workspace/`, `stories/`, `mcp/` (the MCP servers' approved catalogs, §9.6), `data.db`, `profiles.json`, `settings.json`, `personal_dictionary.txt`, every `*.bak`, and `tools.fs_root` if it's inside the data directory; excluding `backups/`/`logs/`/`story-logs/`/`defaults.json`/`location.json`; compression level 0–9) and `mindfork restore <archive> [-p PASSWORD]`. The directory list is **one constant** for both halves — what a backup packs is what a restore clears — so a directory cannot be packed and then survive a restore, or be cleared and never come back. Two of them hold bytes nothing can recompute: `files/`, what `python_exec` saved for a chat ([§9.7](#97-chat-file-attachments-file-attach)), and `workspace/`, the pre-image of every file the assistant edited in a chat's project ([§9.12](#912-the-code-workspace-project-and-the-code_-tools)) — without the latter a restored chat can still show what changed but no longer put it back. `stories/` holds each chat's Fabula stories, `stories/<chat-id>/<story-id>.db`, packed as they lie: a story is written only through its database actor, under the default rollback journal, and the commands hold the lock. Each story's call log, `story-logs/<chat-id>/<story-id>.db`, is in neither half by the owner's decision ([docs/research/fabula-engine.md](docs/research/fabula-engine.md) §15): it is kept for replay and is the bulk of a story's bytes. A restore can therefore put back a story behind its log, so the story's next run is numbered past the last run of either file, and a chapter's budget counts only the calls of runs the story knows. The commands take the single-instance lock (protecting `data.db` from a race). **Restore is transactional**: archive validation (anti-zip-slip) before any destructive action → if data exists, an automatic pre-restore copy into `backups/` → clearing → unpacking; if unpacking fails — roll back to the pre-restore copy. The outcome is reported to the console. An archive the app names itself (`<prefix>-<date>-<time>.zip`, to the second) never takes a name that exists: a taken one gets `-2`, `-3`…. Before that, restoring the pre-restore copy in the second it was made wrote the new copy over it, and unpacked that.
- **The archive can be password-protected.** The password comes either from `--password` on `backup`/`restore` or from the settings ("Data" section), where it is stored **encrypted and bound to this machine**, exactly like a cloud API key ([ADR 0008](docs/decisions/0008-api-key-storage.md)); the argument wins over the setting, an empty value means "no password". The stored password and `tools.fs_root` are read from the **raw JSON** of `settings.json`, not through the typed configuration: a settings file the app refuses to start on ([§12.2](#122-schema-versioning-and-migration)) is exactly the one its owner wants a backup of before repairing it, and that backup must not come out in plaintext because one unrelated value failed the parse. When the file cannot give them at all — it is not JSON — the command runs without them and says that the stored password is unavailable. With one set, every data entry is encrypted with **WinZip AES-256** (`manifest.json` deliberately stays readable — it holds no user data, so the "backup from a newer version" warning still works without the password), and the archive remains openable by 7-Zip/WinZip. Restore accepts an encrypted **and** an unencrypted archive with no mode switch: the zip layer discards a password an entry doesn't need. A missing or wrong password is refused **before** anything is deleted — the password is verified when an entry is opened, so the pre-flight validation above covers it; on an interactive terminal `restore` prompts for it (up to three attempts) instead of failing, which is the case when restoring an archive from another machine. The copies the app makes on its own — the pre-restore copy and the pre-migration backup ([§12.2](#122-schema-versioning-and-migration)) — are encrypted too, so the setting has no exception that quietly writes a plaintext copy of everything. **What it does not protect** ([docs/history/backup-password.md](docs/history/backup-password.md) §2): entry names, sizes and the directory structure stay visible (ZIP AES encrypts content only); the key derivation is fixed by the format at PBKDF2-HMAC-SHA1/1000, which is weak against offline brute force of a short password — hence the hint asking for a passphrase; and a password known only to a dead machine makes its archives unreadable, so it has to be recorded elsewhere.
- **Packing and unpacking run on a pool of threads, at a level the settings hold** ([docs/research/backup-speed.md](docs/research/backup-speed.md)). Both used to be one loop on one core, and most of a restore was not the unpacking but the level-9 pre-restore copy before it. A worker compresses — and encrypts — one entry whole into a zip of its own, and the writer appends it raw (`raw_copy_file`) in the order entries finish, the manifest last; unpacking gives every worker its own handle on the archive. The archive is the same standard zip, so older builds and other tools read it as before; only the order of its entries changes. The database's compaction is the pool's first job, so the chats are packed while it runs. An entry of 8 MiB or more waits for the writer in a scratch file beside the archive rather than in memory, so memory is bounded by the pool, not by the data root. Two settings in the "Data" section, both additive (`backup` in `settings.json`): **`backup.compression`**, 0–9 and **6** by default — level 9 compressed no better than 6 on a real-shaped root and took ~20 % longer — which `mindfork backup` uses unless `-c` names another, and which the pre-restore copy and the pre-migration backup always use; and **`backup.threads`**, `0` — every core, and any other number never more than the machine's cores. The backup commands read both from the raw JSON, like the password, and a value that is not a whole number is that value's default. Measured on a 110 MB root of 482 files, 4 cores: `backup` 4.5 s → 1.1 s, `restore` over existing data 5.9 s → 2.0 s.
- **A big entry is compressed on many threads** (`features/backup/chunked.rs`, [docs/research/backup-big-entry.md](docs/research/backup-big-entry.md) F1). The pool gives an entry one thread, and a database of a few hundred megabytes was most of a backup. An entry of 16 MiB up to 4 GiB, compressed at all, is cut into 1 MiB chunks, each deflated on a worker and ended with a sync flush — joined in order, one ordinary deflate stream, +0.16 % in size. `zip` cannot take a stream compressed elsewhere into an encrypted entry, so the writer assembles the entry itself, as the chunks land, into a zip of one entry in a scratch file and appends that raw: with a password the body is WinZip AE-2 exactly as `zip` writes it — a random salt, PBKDF2-HMAC-SHA1 × 1000, AES-256-CTR, an HMAC-SHA1 tag — and a plain entry carries the CRC combined from the chunks'. The database's compacted copy is made before the pool starts, so its chunks are read straight from memory. Readers see the same archive: the `zip` crate (and so every older build), `pyzipper` and Info-ZIP read it. Measured on a 352 MB root with a 285 MB database, 4 cores: `backup` 11.0 s → 2.95 s, `restore` over existing data 34.6 s → 4.0 s across the three stages of that research.
- **Every entry carries its file's date** (`features/backup/dates.rs`). Until 0.24.0 every entry was dated 1980-01-01 00:00 — the zip format's default, written by a `zip` built without a time feature — and 7-Zip showed that. An entry is now written with its file's modification time (the compacted database with the newest of the database's files, the manifest with the time it was written), and a restore gives each file its date back; `data.db` carries the restore's time only when the restore compacts it in place — when the archive's database has free pages or a `-wal` beside it; one this app packed has neither, so it keeps its date. Each entry carries the date twice: the **DOS** date-time (local time, rounded down to an even second), which every reader shows, and the extended timestamp (`UT`, Unix seconds in UTC), which 7-Zip and Info-ZIP read first — the big entry's hand-written headers (`chunked`) included. A restore reads `UT` first, so a file gets its time back to the second, in whatever time zone it is restored. A backup written by 0.25.0–0.28.1 lost `UT` in the pool's raw copy (`zip` before 9.6, [zip-rs/zip2#1285](https://github.com/zip-rs/zip2/issues/1285)) everywhere but the manifest, so it restores the DOS date, as it did; a restore reads the 1980 default as no date, so a file from an archive older still is dated when it is restored.
- **Both commands narrate what they are doing.** Packing or unpacking a real data root takes seconds (compaction, then a few hundred entries), and a command that prints nothing until it is finished is indistinguishable from one that has hung — most of all right after the `restore` password prompt, where the echo-less input leaves the user unsure it was taken at all. So each phase announces itself **before** it runs (checking the archive → the pre-restore copy → compacting → packing → clearing → unpacking), and the two entry loops count themselves out (`N of M`, no more often than twice a second, so a small data root still finishes in silence). Keystrokes typed while the command was working are **discarded** on the way out (`features/terminal_input.rs`): they were typed at us, and without that the shell inherits them on exit and replays them as its own command line — which is what an impatient `Enter` at the password prompt used to do.
- **The database is compacted on both paths.** `data.db` accumulates free pages (deleted notes, `/rag remove`d chunks, an attachment index dropped with its chat) that SQLite never returns to the file system on its own. A backup packs a `VACUUM INTO` copy instead of the live file — smaller, and self-contained, so the `-wal`/`-shm` sidecars are folded in rather than packed. The copy is made **in memory** (SQLite's `memdb`, then handed over without a copy) when the database is at most the smaller of 1 GiB and an eighth of the machine's memory — the copy peaks at about twice the database, so its peak stays within a quarter — and through a scratch file beside the archive otherwise, or when that fails: the same bytes either way, and writing that file was most of a big database's compaction (4.06 s for 285 MB against 0.24 s in memory, [docs/research/backup-big-entry.md](docs/research/backup-big-entry.md) F2); a restore compacts what it unpacked **when there is anything to give back** — free pages its header counts (offset 36, read with no SQLite open), or a `-wal` beside it — which is what an archive made before this existed (or by another tool) needs. An archive this app wrote holds the compacted copy, so its restore skips the step: an in-place `VACUUM` rewrites the whole file twice, 8 s for 285 MB with nothing to free ([docs/research/backup-big-entry.md](docs/research/backup-big-entry.md) F3). Both are **best effort**: a file that isn't a readable database is packed / left raw, because a backup that happens is worth more than a compact one. The backup path never modifies the source — it is refused before SQLite ever opens it if the header isn't a database's, and opened read-only otherwise; both guards are there because opening a database can make SQLite delete a stale sidecar next to it.
- **The manifest says what the archive holds.** Every archive carries a `manifest.json` ([ADR 0006](docs/decisions/0006-data-schema-versioning.md) §11) — the version of the app that wrote it, the schema of each kind of file (`settings`, `profiles`, `chat`, `db`, `story`) and the time — unencrypted, and not unpacked by a restore. `restore` reads it before it starts and warns when the archive holds a kind at a schema newer than the running build reads, naming the file, both schemas and the version that wrote it; the data is intact either way, and the start-up downgrade guard ([§12.2](#122-schema-versioning-and-migration)) decides. The schemas are **read from the files packed**, by the start-up's own detection, not taken from the writing build: `settings.json` and `profiles.json` as detected, the **newest** of `chats/*.json` (a reader older than one chat refuses that file; a `.bak` is not counted), and the `user_version` in the header of the database file packed — read from its bytes, since opening the live file through SQLite is not free — and of the newest story; a kind with no file, or one that does not parse, is `0`. A backup can hold files no start has migrated yet, and the build's numbers then claimed a newer version than the data: the **pre-migration backup**, which holds the files before the step and is the copy that goes back to the previous release — 0.22.0 warned on 0.23.0's, then read all 278 chats in it (docs/journal/release.md, "Release 0.23.0") — a `backup` run by a new version before its first start, and the pre-restore copy of a root restored and not yet opened. `app_version` still names the build that wrote the archive. The manifest's shape only grows: `story` came with the stories, a manifest without it reads as holding none, and an older reader ignores it, as 0.23.1 was measured to (docs/journal/stories.md).

### 12.4. A summary of the data: `mindfork stats`

The data is portable and travels between machines as backup archives
([§12.3](#123-backup-and-deletion)), so a user with three or four copies needs to
ask, without opening each one, **which copy is the newest** — and whether an older
one holds something the newest lacks. `mindfork stats [ARCHIVE] [-p PASSWORD]
[--json]` (`features/data_stats.rs`, [docs/history/data-stats.md](docs/history/data-stats.md))
prints, for the live data or for a backup archive:

- the **last message** and the **last change** (the newest `modified_at` — it moves
  on a rename or a deletion too), in **UTC**, so that the outputs of several machines
  compare as text;
- profiles and chats, each with its soft-deleted part;
- **messages, counted as the chat list counts them** — the bubbles the feed draws
  ([§11.2](#112-the-chat-list-an-overlay)), through the same rule
  (`visible_row_count`), with the part that sits in deleted chats and the raw number
  of stored rows next to it; **deleted messages** — the `deleted[]` archive: the
  replies the assistant rewrote, and what `Ctrl+E`/`Ctrl+R` removed up to 0.27
  ([§11.7](#117-keybindings-preliminary));
- attached files, stored files, images, distinct **projects** and the chats they are
  attached to, sub-agent runs and their messages (not part of the message total, as
  they are not part of the list's);
- from `data.db`: notes with the superseded ones, note links, the newest note change,
  knowledge-base sources and chunks, self-models; and the sizes of both halves;
- **stories**, when there are any: each `stories/<chat-id>/<story-id>.db`, read the way
  `data.db` is, with the part in deleted chats (a story is deleted while its chat is
  hidden), chapters and the accepted ones, and questions waiting for an answer; a story
  under a chat this copy holds no readable file of is named. The size line adds the
  stories, and in the live data the call logs, which no backup holds.

Three rules carry it:

- **It only reads.** The command is answered before the data root's directories and
  the log file are created, takes no single-instance lock and runs no migration; the
  database is opened read-only, behind the same header check the backup uses. So it
  is safe next to a running app, on a read-only medium, and on a machine with no data
  at all — which stays without any, and is told so rather than shown a table of
  zeros. **Nothing of an archive is unpacked**: chats are parsed from the zip entries
  and the database is loaded into memory, so no decrypted byte of an encrypted backup
  reaches the disk. The summary is deliberately **not** written into `manifest.json`
  instead: the manifest is unencrypted by contract, and these numbers are user data.
- **It reads whatever is there.** Chat files go through a projection naming only the
  counted fields, all defaulted, so a file from an older schema counts without being
  migrated and one from a newer schema counts with a note that the numbers may be
  incomplete. An unreadable chat file is named and left out; an unreadable database
  costs the database rows and nothing else.
- **An archive's password is settled exactly as `restore` settles it** — `--password`,
  else the one stored in the settings, else a prompt — by the same function. The prompt
  is written to stderr, so `--json > file` stays clean. When the password that fails is
  the *stored* one, the refusal says so and names `--password`, instead of calling
  wrong a password the user never typed; `restore` says the same.

`--json` prints the same figures as a **snapshot**: plus one row per chat (id,
profile, title, deleted, created/modified, message counts, last message, and the ids
of its messages), a row per note, knowledge-base source and self-model (key, time,
content digest), a row per story (its chat, its id, and a key and a digest for each of its
rows), when it was taken, and a `format` field that versions the shape. It
holds ids, titles and digests — never message text — and is a few hundred kilobytes
where the archive is tens of megabytes, which makes it the cheap way to carry a
copy's shape to another machine.

The summary also prints a **fingerprint**: sixteen hex digits over exactly what a
comparison treats as a copy's identity, so that *equal fingerprints mean the
comparison below would say "identical"*. Two machines can be checked by reading one
line on each.

**Comparing two copies — `--compare <OTHER>`.** `<OTHER>` is a snapshot or a backup
archive of the other copy (which one is read from the file's first bytes, not its
name); "here" is whatever the command would summarize — the live data, or the
positional archive, so two archives compare too. The output is a **verdict** — the
copies are identical · they hold the same messages and differ in details · this copy
holds everything the other has · the other holds everything this one has · each
holds something the other lacks — then a count line per family and the lists behind
every non-zero count. The rules:

- **A chat is compared by the ids of its messages — live, deleted and parked in
  branches, together** — never by its counts or dates. If every id the other side holds is held here too, this
  side is *ahead*; if each side holds an id the other lacks, the chat *diverged* —
  continued on two machines from one base, which `(count, last message)` reports as
  "newer there" while losing what was written here. A false "this copy has
  everything" is the one answer the command must never give: it is the answer a user
  deletes the other copy on. A rewritten reply keeps its id in `deleted[]` and a
  regenerated one in `branches[]` (in `deleted[]` in a file written up to 0.27);
  nothing prunes either, so regenerating reads as *ahead*, not as a divergence. A fork moves messages from the line into `branches[]` without
  dropping one ([11.7](#117-keybindings-preliminary)), so a copy that forked and
  went another way is *ahead* too, and a copy that lost a branch is behind by what
  the branch held. `/continue` is the one operation that changes a message under its id
  ([§6.4](#64-cancellation-regeneration-continuation-deletion)); it only appends, so the longer text is
  the later one.
- **The same ids with a different title, deleted mark, attachment or stored-file
  count, live/deleted split, or split between the line and the branches are
  *details***, listed with what differs. The summary counts the messages in
  branches on a line of its own, never among the chat's messages; a chat with no
  branch has the identity it had before branches existed, so its copy's fingerprint
  does not move with the update. Which side
  changed later is said only when `modified_at` differs — a rename does not move it,
  and the output does not pretend to know.
- **Notes, knowledge-base sources and self-models are edited in place** and have no
  such history: they are lined up by key, told apart by a content digest (for a note,
  over its tags and what superseded it too) and ordered by their own timestamp. Equal
  times with different content count for **both** sides — the verdict errs towards
  "each has something", never towards "this one has everything".
- **A story is lined up by its chat's id and its own, and compared by its rows.**
  Every table of a story is append-only and its ids are derived from position, so two
  copies share the rows written before they parted and a row never changes after: a
  side holding every row of the other's is *ahead*. Ids alone would not do, since two
  machines continuing one story write the same ids with different content; a digest
  per row tells them apart, and one id under two contents makes the story *diverged*.
  A witness belongs to its event's row, and a step counts once done, without its time.
  A copy with no stories keeps the fingerprint the version before stories gave it.
- **What could not be compared is said before the verdict**: an unreadable chat file
  or story file on either side, or a database that could not be read — which leaves the
  three database families uncompared rather than reading as "no notes". A snapshot
  made before stories says nothing about them: it is compared all the same, and when
  the side that was read holds stories, the caveat says the other side's were not
  compared.
- A snapshot from before the ids existed (`format` 1) is **refused with the way out**
  rather than compared coarsely; one from a newer format is refused pointing at the
  update. A snapshot redirected by Windows PowerShell (UTF-16 with a byte-order mark)
  is read.
- With two archives one `--password` is tried on both; an archive it does not open is
  asked for by name. The exit code is 0 for any comparison that completed — here 1
  means the command failed.
- **There is no merge.** The command ends by saying which copy is safe to keep and
  what keeping only one would lose.

**`--self-model`** prints something else: the self-model's timeline
([§17.9](#179-the-self-models-history)), as JSON — for every profile, its name, each
version of its self-model with who wrote it (the kind, the model, its mode, the
conversation), its observations with what superseded them, and the language models it
talked to; and the title of every conversation a version names. It reads the way the
summary does — the live data or an archive, nothing created, migrated or unpacked, a
table an older copy lacks read as empty, the rows written out as stored — but unlike a
snapshot it **holds the text**: it is the record a researcher reads, and it goes to
stdout, so where it lands is the person's choice. It takes no `--compare`.

### 12.5. Carrying one companion: `mindfork companion export|import`

A backup carries everything and a restore replaces everything ([§12.3](#123-backup-and-deletion));
moving **one** companion to a fresh machine — a rented pod, a laptop — without the rest
of the data directory is its own command
([docs/research/companion-platform.md](docs/research/companion-platform.md) C8 (b)).
`mindfork companion export <PROFILE> [-o FILE] [-p PASSWORD]` writes the profile named
(its name, the unambiguous start of it, or its id) into a zip of three entries:

- `companion.json` — what the archive is (`kind: mindfork-companion`), its format, the
  app and schema versions, when. **Unencrypted and free of user data**, like a backup's
  manifest, so "this is a companion" and "this is from a newer version" are said
  before a password is asked for;
- `profile.json` — the profile, every setting;
- `memory.db` — a SQLite database of the app's own schema holding that profile's
  memory alone: its notes with their links, scars and citations, its knowledge base's
  sources and chunks, its self-model and every version of it, its language-model
  history. It is built and read by the fork's copy across files
  (`Db::profile_copy_from`, the source attached read-only), the same set a fork copies
  ([§10](#10-ai-companion-profiles)).

**No vectors travel**: the other machine may run another embedder, and an embedding
generation is a number only its own database can read. The notes are embedded again
on the next semantic path, as any note missing its vector is; the knowledge base's
chunks arrive with their text and **wait for `/reindex`**, marked stale so its search
refuses rather than answers from nothing. Nor do the chats — a companion is carried to
start anew; its conversations are the backup's — nor anything a chat owns. The data
entries are encrypted with the backup's machinery when a password is given (the
stored backup password by default, as for `backup`), and the export says whether the
archive is encrypted. It only reads the data, so it takes no single-instance lock and
runs beside the app; it refuses to write over a file.

`mindfork companion import <ARCHIVE> [-p PASSWORD]` adds it **as a new profile**,
under a new id — importing twice gives two companions that share a past, as a fork
does, and an import can never overwrite one already there. It holds the
single-instance lock, migrates the data first as `import` does, settles the password
as `restore` does, writes the profile and takes it back if the memory cannot be
copied, and says what to do next (`/reindex`, when a knowledge base came). A backup
archive is refused by name — it is restored with `restore` — as is an archive from a
newer format or schema. Live **GO**: a companion exported encrypted from one data root
and imported into a fresh one knew the person in its first conversation there —
Gemma 4 31B 3/3, Qwen 3.8 27B 2/2.

---

## 13. Security

### 13.1. Generation robustness

- Deliberately modest requirements: don't build elaborate prompt-injection protection. It's enough that: generation doesn't stop on EOS text ([section 7](#7-eos-and-stop-token-handling)); tool calls are syntactically valid (constrained generation on the server).
- RAG/notes/web content is fed in as data; web/Python are behind global switches.

### 13.2. Python execution

`python_exec` — **our own implementation** with two modes ([ADR 0005](docs/decisions/0005-python-sandbox-wasmer.md)); the `tools.python_enabled` master switch (**off** by default — a deliberate opt-in) gates the tool entirely regardless of mode:

- **The Wasmer sandbox** (default) — code runs isolated in **WASIX** via a `wasmer` sidecar process (the binary sits next to the app, in `data/sandbox/`, installed by `mindfork sandbox setup`). The guest **can't see the host filesystem** (only a mounted per-call job directory with the script and `out/`; CPython and the packages run from one packed image, `packed-sandbox.webc`, whose `site-packages` volume takes a write in memory and drops it with the call — `wasmer` has no read-only mount, and a mounted directory let one call plant a `sitecustomize.py` that the next one ran; an install from before the image is refused with the command that packs it; and `sandbox setup` **starts a freshly packed image before installing it**, so a build that does not run fails the command instead of replacing a sandbox that works — the order is pack, start, install, ADR 0005 §5; every `wasmer` step it runs has a time limit — ten minutes to unpack or build, thirty for the 61.7 MB download — so a registry that stalls fails the command, naming the step, instead of hanging it), **network access is a toggle** (`python_net_enabled`; without it there are physically no sockets, and the runtime's own prompt about the missing flag is taken out of the guest's stdout so the model reads its program's output rather than an instruction it cannot follow). That network is **public-only**: `wasmer`'s rule list denies the same ranges `shared::net::is_public` denies — loopback, private, link-local and the rest, from one CIDR list a test holds against the predicate — so sandboxed code cannot reach this machine's own services or the LAN, which a bare `--net` allowed (measured: a request from the guest arrived at a server on the host). `tools.web_allow_private`, the switch that already means "the model may reach private addresses", lifts it for both the web tools and the sandbox, and the tool's description says which of the three states is in force ([docs/research/safe-defaults.md](docs/research/safe-defaults.md) D4, N4). Packages are pre-installed from a pinned lock list (numpy, pandas, sympy, networkx, requests, beautifulsoup4, lxml, feedparser, pyyaml, regex, openpyxl, pypdf, tabulate, pillow, matplotlib), and `sandbox setup` run again replaces the ones the list has since moved to another version; the tool description names every one of them. Two WASIX shims run ahead of every script: `setsockopt` for the HTTP clients, and `MPLCONFIGDIR` + `text.hinting: default` for matplotlib (the guest has no `HOME`, and matplotlib's default autohinting traps in this FreeType build). Interruption is a **process kill** (Python runs in-process inside wasmer/V8); a **timeout** + a "one task at a time" gate. Doesn't require Python on the machine. Cross-platform (Windows/Linux/macOS). **Every call is a fresh sandbox** — the job directory is created per run and dropped afterwards, and the guest's `/tmp` dies with the process, so neither variables nor files survive between calls. The tool description says so explicitly: it is the model that pays for the assumption otherwise (measured — a 16 MB download written to `/tmp` in one call, gone by the next, then fetched again). **Its one way out is `/w/out`** ([docs/history/sandbox-file-exchange.md](docs/history/sandbox-file-exchange.md)): after the process exits — whatever the exit code, but not after a timeout, when a file may be half-written — the regular files directly in `out/` are collected in name order (10 files, 25 MB each, 50 MB per call; a link is never followed, and a folder, a link or anything past a cap is skipped and named in the result, the first twenty by name and the rest counted — the caps bound what is collected, and this bounds what is said about it; a collection that itself fails names what `out/` held as unreadable and logs why, rather than reporting that the call saved nothing) and stored with the chat (§9.7). A PNG or JPEG among them is shown to the model when `tools.python_images` is on (§9.10). **Its way in is `/w/in`**: the files a call names in its optional `files` argument — the chat's attachments (as their extracted text), its stored files and the images its messages carry, numbered exactly as `/file list` numbers them for the user — are copied there before the run, under names the system prompt states in advance, so the model can write `/w/in/<name>` into code it sends before any result exists. They are **copies**: the guest may overwrite one and nothing follows from it, and only `/w/out` comes back. So a later call reads what an earlier one saved by naming it, and a workbook or a PDF the user attached reaches the code the same way (§9.7). A handle that reaches nothing, a name two files share, a listed file whose copy is gone, or an argument that is not a list of names at all refuses the call **before** it runs, naming the valid handles — a script that asked for four files and got three would answer confidently from three. So is a call naming more than twenty files, or more than 100 MB of them in all — checked against the sizes the chat records, before anything is copied — with the numbers and the way through: save what one call makes to the output folder and name that in a later call. No single file of the chat is refused by it, attachments stopping at 32 MB. In a chat with no files at all, an unknown handle is refused saying so, not with an empty list. A single name **without** its list is taken rather than refused, being the one shape whose intent is not in doubt; one reading serves the call and the confirmation popup both, so the set stated and the set staged cannot differ. The argument is offered in **both** modes: Local runs in a job directory of its own ([ADR 0005](docs/decisions/0005-python-sandbox-wasmer.md) §3).
- **The local interpreter** — running code in a **separate process** of the system Python (the path is in settings; a venv is recommended), capturing stdout/stderr, a **timeout**, output truncation. **No OS-level sandbox** (the code runs on the user's own machine) — hence the sandbox being the default mode. The **file exchange is the same** ([docs/history/sandbox-file-exchange.md](docs/history/sandbox-file-exchange.md) F11): a job directory per call holds the script beside `in/` and `out/` and is the process's working directory, so the files a call names in `files` are copied into `in/` before it runs and what it writes to `out/` is collected under the same caps and stored with the chat. The model is told the folders in the form this mode uses — `in/` and `out/` rather than `/w/in` and `/w/out` — and, since bare relative names read as anything but folders, that the call runs in a fresh working directory holding the two, to read `in/<name>` and save `out/<name>` (gpt-oss read and wrote the working directory itself without it); the schema, the refusals and the result section are the sandbox's. In both modes a file or folder the code leaves in the job directory beside `in/` and `out/` — on the host a bare `open('summary.txt', 'w')`, in the guest anything written to `/w` — is not collected, and the result names it with the path that would have kept it (`… — not kept: written beside out, not into it …; save it as out/summary.txt`); dot-names and `__pycache__` are left out. What the job directory is **not** here is a boundary: the code reaches whatever the user reaches, the network included, so this mode has no network switch to honour.
- **Sandbox resource limits:** a timeout (CPU) + wasm32 (~4 GB of address space) + a "one task" gate + an **optional hard RAM cap** (`tools.python_wasm_memory_mb`, off by default). The RAM cap is **Windows-only** (a Job Object; exceeding it kills the process, protecting the host from OOM; a minimum of ~1024 MB); not applied on Unix (rlimit is unreliable with V8). Local mode has a cap of its own (`tools.python_local_memory_mb`, off by default, Windows only, through the same Job Object) — its own field because the floors are far apart, ~1024 MB for the sandbox and tens of MB for native CPython. Past it the interpreter is refused the memory, so the script sees a `MemoryError` rather than being killed, and a process the script starts is capped the same way. It is a guard, not isolation: the job is assigned just after the spawn. Local mode has no "one task" gate — that gate refuses a concurrent call rather than queueing it. The tool's contract (`python_exec`, `{ code, files }`) doesn't depend on the mode/implementation.

### 13.3. Subagent and recursion

- `call_subagent` runs as a nested turn with the turn's tools **minus itself** — a loop below the top refuses the name whatever the set says, so there is no recursion; every dangerous call inside the run goes through the same confirmation as outside ([9.8](#98-confirmation-for-dangerous-tool-calls)); the run is bounded by `max_tool_rounds`, a per-reply token cap and a whole-run time limit ([9.3.2](#932-call_subagent)).

### 13.4. Privacy

- All data is local (JSON + SQLite), in `data/` beside the binary. **Every outbound address is one the user configured or a tool they switched on** — the engine (loopback in managed mode, the URL or cloud provider otherwise), the embedder, TTS, MCP subprocesses, and the web tools with their search engines; there is no telemetry, update check or catalog fetch of any kind, and nothing reaches the author. The full inventory, written from the code rather than from this paragraph, is [PRIVACY.md](PRIVACY.md) — which also names the awkward corners (a cloud embedder sees `web_search` result text; `youtube_watch` hands a URL to Gemini, or to the OpenRouter gateway where that is the video provider; a request through the OpenRouter gateway is processed by the gateway **and** by the provider it routes to). **The one thing the application says about itself to a provider** is the OpenRouter mode's attribution — two headers naming the application, never the user, on by default and behind a switch ([11.6](#116-the-settings-screen)). Notes/RAG isolation by profile is an invariant.
- **Untrusted content reaching the model.** Text from outside the conversation
  (an attached file, a fetched page, a tool result) is fenced and framed as DATA
  rather than instructions ([§9.7](#97-chat-file-attachments-file-attach)). An
  **image has no such analogue**: instructions can be painted into pixels, the
  fence idea does not apply, and the feed shows a chip rather than the picture —
  so the user cannot see what the model was shown. For an image the *user*
  attached that is their own doing; for one an **MCP server** returns it is a
  third party's, which is why `tools.mcp_images` exists as a switch separate from
  enabling the server ([§9.10](#910-images-in-a-message-image-attach)). The
  mitigation otherwise is the existing one: MCP tools are off by default, gated
  twice, and count as dangerous for the confirmation prompt
  ([§9.8](#98-confirmation-for-dangerous-tool-calls)).

---

## 14. Testing strategy

Idiomatic for Rust: `cargo test`, unit tests next to the code (`#[cfg(test)]`), integration tests in `tests/`. The architecture is designed to be testable: the orchestrator — with no UI and no model; tools — with no server; storage — on temp files and in-memory SQLite.

### 14.1. Principles

- **Unit tests require no inference server, GPU, or network.** Everything that depends on the engine is hidden behind the `EngineBackend` trait; tests use a mock/replay implementation.
- Async tests — `#[tokio::test]`; time (debounces/timeouts) — `tokio::time::pause`.
- Tests against a real inference server are marked `#[ignore]`, run manually (a URL/path via an environment variable; verified on Gemma 4 E4B-it via `llama-server`).
- Tests are written along the way, stage by stage, not as one final phase.

### 14.2. Coverage by layer

| Layer | What's covered |
|---|---|
| `entities` | Serde round-trip of every entity; `schema_version`; domain-model invariants. |
| `shared/api` (the engine) | Parsing "thoughts" (`<think>` and the reasoning field) from a stream of chunks, including tags split across a chunk boundary; mapping `SamplingConfig` → request parameters (dropping unsupported ones); no string stops by default ([section 7](#7-eos-and-stop-token-handling)). |
| `features/tools` | Every tool against a mock `Storage`/mock engine: result correctness, returning `effects` (rather than mutating state), JSON schema validity; `call_subagent` — no tools/history, limits. |
| `shared/storage` | Repositories on `tempfile` and in-memory SQLite; **isolation by `profile_id`** (negative tests); soft delete and cascading; write-rename atomicity; sqlite-vec kNN on small vectors. |
| `app/orchestrator` | **The most important block**: the `Idle/Generating/Cancelling` state machine; race scenarios (spamming Send, Stop→Send, dropping chunks by stale `generation_id`, deleting a chat mid-generation); the client-side agentic loop and applying `effects`; `max_tool_rounds`; sampling priorities; building the `ToolContext` snapshot; the "delete last" logic (returning text to the input box, prepending). |
| `features/spellcheck` | `check`/`suggest` on en_US and ru_RU; segmentation (apostrophes/hyphens, mixed text); multiple dictionaries; the personal dictionary. |
| `screens`/`widgets` | Pure view-model logic: applying a sequence of `AppEvent`s to a projection (including a "stale" `generation_id`); markdown/LaTeX-substitution rendering; collapsed/expanded blocks. Optional — `ratatui` snapshot tests via `TestBackend`/a buffer. |

### 14.3. Integration tests

- **Replay without a model**: the `EngineBackend` trait lets us record a real server's event stream into a JSON fixture and deterministically replay it in orchestrator/UI tests (end-to-end scenarios: message → stream → tool call → effect → final → save; regeneration; cancellation).
- **With a real server** (`#[ignore]`): loading the model, streaming, cancelling mid-generation; **anti-self-truncation** (a prompt provoking `<|im_end|>`/`<end_of_turn>` output — generation doesn't stop); a full agentic cycle with a test tool respecting `max_tool_rounds`; `call_subagent` with no recursion; a prefix-caching smoke test (the second turn is faster). Run on Gemma and Qwen.
- **Storage/migration**: a full lifecycle on a temp directory (create a profile→chat→messages→notes/RAG→hide→reopen); the importer (fixtures of old formats; idempotency).
- **TUI** (optional): `ratatui::TestBackend` to verify screen rendering against fixture projections.

### 14.4. CI

- On every push: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace` (unit + integration, no server). The primary runner is **Windows**; Linux is secondary.
- Tests against a real server aren't run in CI — manually before closing stages M1, M5, M6, M8.

---

## 15. Implementation stages and readiness criteria

| Stage | Content | Readiness criterion |
|---|---|---|
| **M0. Scaffold** | The FSD module structure, `tokio`, the `ratatui` loop, the entry point, single-instance, file logging | `cargo build`; an empty TUI launches; shuts down cleanly (terminal restored) |
| **M1. Inference** | `shared/api`: managed launch of `llama-server`, the OpenAI client, streaming, cancellation, parsing "thoughts" | Chatting with Qwen with no tools works in a minimal TUI; Stop interrupts generation |
| **M2. Domain + storage** | `entities`, `shared/storage` (JSON chats/profiles, SQLite) | CRUD for chats/profiles; data saves/loads; soft delete |
| **M3. Chat UI** | Screens/widgets: the chat list (search, 2 sort modes, renaming), the feed (markdown, thoughts, tool blocks, scrolling), our own input widget, spellcheck | The full chat loop works in the TUI; chat operations; spelling errors are visible, suggestions work (en+ru) |
| **M4. Profiles + isolation** | `Profile` with an id, chat linkage, notes/rag isolation, a greeting | A chat is created from a profile; data is isolated by `profile_id` |
| **M5. Tools (basic)** | Registry, the client-side agentic loop, notes + RAG (+ embeddings on demand) + introspection (sampling/system_message/time) | The assistant saves/retrieves notes and knowledge, changes the system message and sampling; tool blocks in the UI |
| **M6. call_subagent** | A subagent with no nesting and with limits | The model calls the subagent, gets a string result; no recursion |
| **M7. Web + Python** | Our own web search (DuckDuckGo + content extraction) + Python (subprocess) | Search and code execution are behind switches; Python is off by default on Windows |
| **M8. Settings screen** | All sections, profile CRUD, server/model management | Settings and `llama-server` launch parameters are editable; changing the model restarts the server |
| **M9. Gemma + polish** | Verifying Gemma 3/4 (templates/EOS/tool-calling/"thoughts"), themes, migration, backups, a release build | Chat and tools work on Gemma the same as on Qwen; old data imports; a release for Windows and Linux |

### 15.1. Cross-cutting quality criteria

- Correct stopping on Gemma and Qwen; no self-truncation on EOS text.
- Notes/RAG isolation by profile is confirmed by tests.
- Cancelling generation never leaves the application/terminal in an inconsistent state.
- `call_subagent` never causes recursion and stays within its limits.
- The ownership invariant: `Chat` has one owner (the orchestrator); tools read a snapshot and return effects — a deadlock is impossible by construction.
- Fast user actions (spamming Send/Stop/Regenerate, switching/deleting chats mid-stream) don't cause races — covered by orchestrator tests (no UI, no model).

---

## 16. Accepted decisions and open questions

### 16.1. Accepted decisions

| # | Question | Decision | Sections |
|---|---|---|---|
| 1 | Engine integration form | **A local OpenAI-compatible server** (a managed subprocess by default + an external mode); HTTP communication; **a client-side agentic loop**. **Server: llama.cpp `llama-server`** (`xinfer` was the original plan — rejected as too raw on Gemma 4; external works with any OpenAI server). | [3.2](#32-the-engine-as-a-local-server-not-an-embedded-sdk), [6.3](#63-client-side-agentic-loop), [install.md §3](docs/install.md) |
| 2 | UI | A TUI on `ratatui` 0.30 + `crossterm`; input/editing — a **custom widget** (ADR 0001); markdown — a **custom renderer** on `pulldown-cmark` (tables + theming, text only) + unicode-LaTeX (ADR 0003); scrolling — `tui-scrollview`. | [11](#11-tui-interface-and-interaction), [ADR 0001](docs/decisions/0001-ui-crates-ratatui-030.md), [ADR 0003](docs/decisions/0003-own-markdown-renderer.md) |
| 3 | Architectural style | An **FSD-inspired** modular structure in a single binary crate; the backend core in `shared/api` and `shared/storage` behind traits; a split into workspace crates is possible later. | [4](#4-solution-architecture-fsd-inspired) |
| 4 | Embeddings (RAG) | A **dedicated** embedding server (a separate port), the `/v1/embeddings` endpoint; in managed mode — the same `llama-server` with `--embeddings`. No second ML stack in our own process. (ADR 0002.) | [6.1](#61-the-engine-layer-sharedapi), [9.3](#93-tool-roster) |
| 5 | The web tool | **Our own** implementation: DuckDuckGo (`reqwest`) + readable-content extraction. (The engine provides no built-in search.) | [9.3.1](#931-the-web-tool-our-own-implementation) |
| 6 | The Python tool | **Our own** subprocess executor; off by default on Windows (no OS sandbox). | [13.2](#132-python-execution) |
| 7 | EOS/stop | Stopping by token id (server-side); **no string stops for EOS text**. | [7](#7-eos-and-stop-token-handling) |
| 8 | `Chat`/tool ownership | One owner — the orchestrator; tools read a snapshot and return `ToolOutcome.effects` (no `ChatEffect` channel needed — a simplification, since the loop is client-side). | [4.4.2](#442-chat-ownership-and-tools-a-simplification-vs-attempt-1) |
| 9 | UI ↔ backend state | A unidirectional flow; the orchestrator is the source of truth and the sole writer; `generation_id` guards against stale events; a state machine. | [4.4](#44-execution-flows-and-ui--backend-state) |
| 10 | Vector storage | SQLite + sqlite-vec. | [5.2](#52-data-storage) |
| 11 | `max_tool_rounds` | **8** by default, configurable. | [6.3](#63-client-side-agentic-loop) |
| 12 | Data location | `data/` next to the binary by default (portable); `defaults.json` → an OS folder/directory + the profiles' scaffold language; a CLI backup/restore. | [5.2](#52-data-storage) |
| 13 | Soft delete | Mandatory (`is_hidden`, cascading). | [12.3](#123-backup-and-deletion) |
| 14 | Spellcheck | `spellbook` (en_US/en_GB/ru_RU) + our own TUI indication/popup; a personal dictionary. | [11.5](#115-input-and-editing-spellcheck) |
| 15 | LoRA | Deferred. | [1.5](#15-what-is-dropped--not-carried-over) |
| 16 | The self-model (SelfModel) | A per-profile "self-model" for the agent (a description/goals/model of the companion/narrative) in SQLite; optional tools (off by default), a compact injection into the system prompt, background auto-reflection, the `F3` edit screen. Mutators write **directly** to `Storage` (not through `ChatEffect`). No numeric "strengths"/"severity" — contradictions are recorded as prose in the narrative. | [17](#17-self-model-selfmodel), [docs/self-model-mvp.md](docs/history/self-model-mvp.md) |

### 16.2. Open questions (to be settled during implementation)

- ✅ **The engine protocol** — **closed**: the standard OpenAI-compatible one (`/v1/chat/completions` SSE, `/v1/embeddings`), which llama.cpp `llama-server` speaks. Sampling fields — a reduced set ([8.1](#81-mapping-onto-the-openai-compatible-api)); reasoning via `delta.reasoning_content` (`--reasoning-format`); tool calls are parsed by the server (`finish_reason="tool_calls"`); readiness — polling `/health`. Startup — [install.md §3](docs/install.md).
- ✅ **Embeddings** — **closed**: a **dedicated** embedding server on a separate port ([ADR 0002](docs/decisions/0002-embeddings-dedicated-server.md)); the dimensionality is fixed from the first response and stored in the sqlite-vec schema. If not configured, RAG returns a clear error.
- ✅ **Spellcheck rendering / choosing the input widget** — **closed** ([ADR 0001](docs/decisions/0001-ui-crates-ratatui-030.md)): `tui-textarea`/`ratatui-textarea` are incompatible with ratatui 0.30 → a custom input widget, we draw underlines ourselves (per-span `UNDERLINED`).
- ✅ **The markdown crate** — **closed** ([ADR 0003](docs/decisions/0003-own-markdown-renderer.md)): `ratatui-markdown`/`tui-markdown` don't give tables/math and ignore the theme → a custom renderer on `pulldown-cmark`.
- **`spellbook` quality on ru_RU** (complex affix rules) — verified in M3 (works).
- **Distributing the inference server** (`llama-server`): document installation/the binary path; decide whether to ship it alongside the application. M8.
- **The quality of "self-awareness"**: empirically test the `call_subagent` and `set_system_message` hypothesis on Gemma/Qwen. M6/M9. ✅ **Developed post-M9** — the self-model ([§17](#17-self-model-selfmodel)): verified on live Gemma 4 12B/31B (the model maintains its own view of itself/the user, cross-chat recall, background auto-reflection).

---

## 17. Self-model (SelfModel)

An extension of the "self-awareness" thread ([§1.2](#12-goals) item 6, `call_subagent`, introspection):
a per-profile **representation the agent holds of itself**, maintained by the model itself and
influencing its subsequent responses. Implemented post-M9 in stages (a probe → Tier 2/3);
the detailed plan and decisions — [docs/self-model-mvp.md](docs/history/self-model-mvp.md), the log —
[docs/journal/self-model.md](docs/journal/self-model.md). **Optional, and off by default.**

**Why this way:** small local models fill richly-typed
structures poorly (numeric "belief strengths", contradiction `severity`, contradiction
detect/resolve machinery all produce meaningless numbers and noise). So the model is deliberately
**minimal and human-readable**: free text + simple lists; contradictions
are recorded as prose in the narrative rather than as a separate type.

### 17.1. Composition and location

The `SelfModel` entity (`entities/self_model.rs`), one instance per profile:

- `summary` — free-form "about me" text (who I am, what I value, how I behave);
- `goals: Vec<Goal>` — goals (`id`, `description`, `status`: `Active`/`Completed`/
  `Abandoned`); only active ones are rendered/counted as "informative";
- `user_model` — a representation of the companion (`perceived_traits`,
  `current_interests` — lists; `relationship_dynamic` — text);
- `narrative: Vec<NarrativeSegment>` — short dated insights/observations (including
  noticed contradictions — as prose), append-only with a cap.

**Isolation by `profile_id`** — same as notes/RAG ([§9.5](#95-per-profile-isolation)).

### 17.2. Storage

A `self_models(profile_id PK, data JSON, version, updated_at)` table in SQLite
([§5.2](#52-data-storage)). Created with `CREATE TABLE IF NOT EXISTS` — no migration
needed, old DBs read fine. Storage maintains `version` (incremented on every upsert), and
keeps every version, with who wrote it, in `self_model_versions` ([§17.9](#179-the-self-models-history)).

### 17.3. Tools

The SelfModel tool group (optional: **not** in `default_tool_ids`, present in
`all_tool_ids` → profile toggles, off by default):

| Tool | Purpose |
|---|---|
| `get_self_model` | Read the current state of the self-model |
| `reflect` | Return the current model + a self-reflection rubric (no write; an "entry point") |
| `update_self_model` | The self-description + goals (add/complete/abandon) |
| `update_user_model` | The companion's traits/interests/relationship dynamic — short, stable dispositions and lasting interests, not places, dates, plans or events |
| `add_insight` | Record an observation into the narrative — memory about the companion itself: what it understood, how it changed, contradictions it noticed (as prose), episodes between the two; a fact about the interlocutor is not one, even learned as news (it is a note); notes at or above the same threshold are listed apart — an observation that only restates one is merged into it, an own conclusion about it is kept and linked; observations at or above the write-gate similarity (the `note_save` gate's threshold) are shown after the write, with the hint to merge a repeat (`note_merge`) |

**Where a fact about the interlocutor goes** ([docs/history/memory-routing.md](docs/history/memory-routing.md)).
Observations are the companion's memory about itself; a fact about the person or their world —
one that would still be true if the companion did not exist — is a note. The maintenance protocol
(`selfmodel.policy_core`, in the turn's prompt and in the background reflection and
self-consolidation prompts) says what an observation is not; the route itself —
`selfmodel.policy_notes` (facts → `note_save`, with tags) and `selfmodel.policy_recall`
(look facts up with `note_recall` before answering about the person's life) — is added to the
**turn's** protocol only when the request offers that tool (`NoteRoutes::offered`), because the
background passes do not offer `note_save` and a rule naming an absent tool is a dead end.
The write gates look across kinds: each lists the other kind's close items apart from its
own, under a lead line saying where the fact belongs. `note_merge` keeps the union of its
sources' tags, except that a merge which includes a regular note is a regular note (`@self`
dropped) — what a note and an observation share is a fact about the interlocutor; a merge
of observations stays an observation.

**A departure from the tool contract ([§9.2](#92-the-tool-contract)):** SelfModel
is per-profile data in SQLite, so the mutator tools **write directly**
through `ctx.storage` (like `note_save`), rather than returning `ToolOutcome.effects`.
`ChatEffect` exists only for mutating `Chat`; `SelfModel` isn't `Chat`, so the
"sole owner of `Chat`" invariant ([§4.4.2](#442-chat-ownership-and-tools-a-simplification-vs-attempt-1))
isn't affected.

### 17.4. Injection into the system prompt

At the start of a turn, the orchestrator reads the profile's model snapshot and **compactly**
injects it into the `system` prompt (rendering active goals, the description, the model of the
companion, and a few observations: those nearest the chat's subject and the latest one, or the
latest ones). Gate: the profile enabled `get_self_model` (opt-in). This way
the model "remembers" itself and the user without an explicit tool call — this is the
main mechanism of value (verified through cross-chat recall).

**Every section has its own budget** — a share of `prompt_cap` (description 40%,
goals 20%, interlocutor 20%, observations 20%) plus whatever earlier sections did
not use. A share is a *ceiling*, so a bloated description or a long trait list
cannot starve what comes after it; unused room flows forward, so a short section
makes the next one richer. Lists lose **whole items** rather than being cut
mid-item and report how many were dropped ("… +N more"), because a trait cut in
half reads as a different trait and the count tells the model it is seeing a
part. **The observations come last and pay for the labels.** The budgets count
content, not the block's header, the captions and the separators, so the
observations' room is their share plus the carry less every label, their own
header included, measured on the text as rendered. The block then fits
`prompt_cap` without its last cut, by character, which stays as a backstop for a
cap too small for the sections above. **The observations share their room**
among the `narrative_in_prompt` picks by water-filling: a pick shorter than its
share keeps its length, what it leaves goes to the longer ones, and each of those
is cut to its share at a word boundary, ending in "…". An observation's
beginning reads as its beginning, where half a trait reads as another trait.
When a share would fall under 160 characters, fewer picks are shown and the
marker counts the rest; the lead alone is cut to whatever room is left. On a
mature profile at the default cap, all three picks now show in 139 of 139 chats,
from 2, with 56% of their text, from 45%
([docs/history/self-model-observations.md](docs/history/self-model-observations.md)
§3.5, B0 + B (d)). The full picture is always one `get_self_model` away — that read
(`render_full`) is deliberately untruncated. Before this, only the description
was bounded and the rest was a queue: measured on a real profile, the description
and goals consumed the entire budget and **neither the interlocutor model nor the
observations were injected at all**, while the injected text told the model that
observations "surface by relevance". See
[docs/history/self-model-injection-budget.md](docs/history/self-model-injection-budget.md).

**The observations are picked by the chat's opening.** The query is the first
user message with any text, or the summary while one is in force. It is not the
latest message: the section's floor means its top pick always renders, and the
block ends `system`, so a pick that moved with each message re-prefilled the
whole prompt on most turns ([6.6](#66-kv-cache-and-prefix-caching);
[docs/research/prompt-caching.md](docs/research/prompt-caching.md) §2.2, F1 (e1)).
The `@self` notes are ranked alone, so notes about the user cannot crowd them out
of the candidates. **The pick has a floor**: when the observation nearest the
opening clears a cosine of 0.50 (in bge-m3's scale, mapped for another embedder
like the other similarity gates), the nearest ones lead and the freshest
observation is guaranteed a place, under the header *"Observations nearest this
conversation, then the latest:"*. The picks after the lead need not clear the
floor. Otherwise the chat takes the latest observations, under *"Latest
observations:"*, and so it does with no user text yet, with no embedder, and
with one place in the prompt, which the freshest observation takes anyway. Read
blind on the dev profile's openings, no lead under 0.50 bore on its chat (0 of
51); the floor buys no relevance below it, only a header that is true of what it
heads, where "Recent observations" had stood over picks a median of 104 days
old. The arm is decided on the opening too, so it holds every turn with the pick;
the latest observations move when one is written or revised
([docs/history/self-model-observations.md](docs/history/self-model-observations.md)
§4–§5, F (b), H (c)).

### 17.5. Parameters (settings)

`config.self_model: SelfModelSettings` (all under `#[serde(default)]` — no migration needed):

- `max_narrative` — the cap on stored insights (older ones are evicted);
- `narrative_in_prompt` — how many observations go into the prompt (those nearest the chat's
  subject and the latest one, or the latest ones, §17.4); they share the section's room;
- `prompt_cap` — the character cap for the compact injection (protecting the context window),
  split between the sections as described in §17.4; default **4000** (raised from 1200 in 0.9.5,
  which measurement showed too tight for a mature self-model). An existing `settings.json` keeps
  its own stored value — except exactly the old default: the schema step `SETTINGS_SCHEMA` 5→6
  ([§12.2](#122-schema-versioning-and-migration)) rewrites a stored 1200 to 4000, because at 1200
  a mature profile shows 7% of one observation and one trait
  ([docs/history/self-model-observations.md](docs/history/self-model-observations.md) §3.4;
  the owner's decision of 2026-10-18, §6 B′). Any other value is a choice and stays, a small cap
  for a small local window above all;
- `auto_reflect_every` — the auto-reflection period (0 — off).

`SelfModelParams::from_settings` sanitizes it (at least 1 insight; no more in the prompt
than stored; a readable minimum character count). Edited in the "Memory" section of the settings
screen ([§11.6](#116-the-settings-screen)).

### 17.6. Auto-reflection (background)

When `auto_reflect_every > 0`, every N assistant replies a background task
(`orchestrator/reflection.rs`) asks the model to review the recent conversation and **update its own**
"self-model" itself. Unlike auto-titling ([§11.2](#112-the-chat-list-an-overlay))
this is a **mini agentic loop**: the reflection is given the SelfModel tools, and the loop executes
their calls (writing to `Storage`); up to 6 rounds, with a timeout. The chat/feed **aren't mutated**,
nothing is streamed to the UI — the reflection is silent. Gates: the feature is enabled, the profile enabled
the tools, a reflection isn't already running (one at a time), the server is `Ready`, there's enough conversation. The digest it reads is the window's conversation plus the window's **behavioural signals** (`behavior_markers`): how many replies the person regenerated and how many exchanges they took back since the last reflection — the tails parked under those causes ([§11.7](#117-keybindings-preliminary)), together with the records the same keys left in `Chat.deleted` up to 0.27 — and, apart from those, how many replies the assistant itself rewrote. A reply the person switched back to is on the line again and is not counted; a fork and a switch never are. Its rounds stream on the session budget's **silent lane** ([§6.3](#63-client-side-agentic-loop)): one of the app's own requests at a time, each round priced and waiting for room beside a turn rather than overfilling the pool with it. A round displaced by a turn is made again with the same request (at most three times, then it holds), and the task's time limit runs over its streaming and tools, not over its waits ([docs/research/silent-preemption.md](docs/research/silent-preemption.md) §4.4–§4.5). A reflection **stopped** from the tasks screen ([§11.10](#1110-the-tasks-screen-f7)) lands as cancelled: the streak untouched, `SelfModelChanged` still announced for what a partial run may have written, and the window it advanced at spawn **given back** — the watermark and stamp restored and saved — when none of its calls had **written** to the profile's memory, so the same replies are reflected on at the next landing; a round that only looked (`get_self_model`, a recall, a note's neighbours) consumes nothing, and once a call has written the advance stands, since its observations from that window are already in the store and a window read twice would write them twice ([docs/research/stop-refunds-window.md](docs/research/stop-refunds-window.md); the fact is the writer's own report, `ToolOutcome.wrote`, [docs/research/acted-by-effect.md](docs/research/acted-by-effect.md)). The two consolidations' counters follow the same rule, added back rather than restored, since the landings during the run were real. **Quitting the app** mid-reflection follows it too, and by the same path: the quit cancels the task and then **listens for its landing** a little longer — a cancelled loop lands on its own, at once from a wait or a stream, and when its round of tools finishes otherwise — so the stop's own decision is made from the loop's exact fact; the roll is heard on its own channel the same way; how long the quit waits is the user's — `tools.quit_settle_secs`, a *Tools* setting beside the other time limits: **no limit by default**, so a task caught mid-tool finishes (each task is bounded by its own run time limit), a number the cap in seconds, zero deciding at once — and a task that has not landed by the cap is decided by where it stands — idle given back, a round of tools still running or a call that wrote kept ([docs/research/quit-waits-for-the-landing.md](docs/research/quit-waits-for-the-landing.md), [quit-settle-roll-and-cap.md](docs/research/quit-settle-roll-and-cap.md), [quit-refunds-window.md](docs/research/quit-refunds-window.md), [acted-by-effect.md](docs/research/acted-by-effect.md) §3.2). Each loop's landing also carries the engine's own timing of its largest prompt — the first round's: its instructions, its tool schemas and the digest, processed cold and whole where a warm server's turns process tens of tokens; or a page summary a tool of a round asked for, [docs/research/page-summary-usage.md](docs/research/page-summary-usage.md) §3.2 — and offers it, whatever the outcome, to the slow-prefill rule of [§3.4](#34-managing-the-server-lifecycle) at the one landing every silent task shares, the roll's included ([docs/research/loop-timings.md](docs/research/loop-timings.md)).

### 17.7. UI — the self-model screen (`F3`)

A full-screen screen (`screens/self_model.rs`), opened from the chat with **`F3`**
or by typing **`/self`** (§11.7 — VS Code binds `F3` to its terminal's find-next) —
for viewing and **manual editing**:

- the self-description (a multiline editor), goals (add / rename / `Space`
  to change the status / `Del` to delete), the model of the companion (traits/interests as a comma-
  separated list, the relationship dynamic), deleting insights (`Del`), clearing the whole model
  (`Ctrl+K` twice — with confirmation; **`/self clear`** from the chat is the
  same wipe behind the same confirmation, §11.7) — the model's history goes with it
  (§17.9); **`H`** opens that history (§17.9);
- **two named halves, then the observations.** The screen opens with an
  **"Assistant"** header over the self-description and the goals, and heads the
  traits/interests/relationship with **"User"**; where the profile sets a name
  for a side (`character_names`, §5.1) that name replaces the label, so the
  screen and the feed's role headers call the two parties the same thing. The
  names are the **profile's** — not the active chat's, which a subagent
  transcript re-labels for the run (§11.3) — so they ride the `SelfModelView`
  snapshot rather than the chat screen. A blank row separates every section from
  the next (the summary from the goals, each of the user half's three fields, a
  header from what it heads) and every observation from the one below it: these
  values are prose the model writes, and stacked flush they read as one
  paragraph. Headers and blank rows are the same `Decoration` row kind the
  cursor skips, so the selection opens on the self-description, never on the
  header above it;
- **the observations are ordered by their own date**, newest first by default:
  the narrative grows at its end, and what the assistant noticed last is what a
  person opens the screen for — putting it under the header saves scrolling past
  the whole history. `interface.self_model_note_order` ("Interface" section,
  [§11.6](#116-the-settings-screen)) flips it to oldest first, for reading the
  narrative forward as the story of how the self-model got here. The sort key is
  the row's own `created_at` — the date the row shows — deliberately **not** the
  order the snapshot arrives in: that one is `updated_at`-descending (it is what
  caps the list by recency, `self_model.max_narrative`), so a revised observation
  would otherwise jump to the top under a date saying it belongs further down.
  The setting is read when the screen opens; it changes display only, never what
  the model is told or what the cap keeps;
- **the footer names only what the selected row answers** ([§11.1](#111-screens-and-navigation)):
  three of these keys act on the row the cursor stands on and do nothing on the
  others, so the hint row is built from the same value the key handler
  dispatches on. `Enter` appears on the six editable rows — worded *add a goal*
  on the "add a goal" row — and **not on an observation**, which is deleted and
  never edited; `Space` appears on a goal; `Del` on a goal or an observation.
  `↑↓`, `Ctrl+K`, `F1`, `Esc` and `Ctrl+Q` are unconditional: they are about the
  screen or the whole model, not the selection. The clear confirmation takes the
  footer's place as a single line;
- navigation `↑↓`/`Home`/`End`, `Enter` — edit, `Esc` — close, `Ctrl+Q`/`F10` — quit.
  Both panes scroll by the rule in [§11.2](#112-the-chat-list-an-overlay) (the window follows the
  selection, it is not dragged by it). The field pane additionally keeps **one
  row of context** around the selection: its group headers are rows the
  selection skips over, so without it the header of the group you are standing
  in scrolls out of sight.

The list is drawn manually by visual rows (not with the `List` widget): a long
multiline value wraps by word, and an item that doesn't fully fit in the
remaining height is shown **partially** (its top part is visible) rather than skipped
(scrolling keeps the selected row visible, pinning a long item to the top).

The orchestrator owns the data: `F3` → `RequestSelfModel` → the reply `SelfModelView`
(a snapshot, plus the profile's role names) opens the screen; edits →
`SelfModelIntent::Edit` → `AppCommand::UpdateSelfModel` → the orchestrator applies it
(`apply_edit`), saves it, and **re-emits** `SelfModelView` — the open screen updates in
place (the selection is preserved). Every emit goes through one
`emit_self_model_view(pid)`, so no path can send a snapshot without its names. FSD
is respected: the screen doesn't know about `app`/`Storage`.

### 17.8. Status

Implemented and verified on live **Gemma 4 12B (Q8_0)** and **31B (QAT q4)**: the model
calls `update_*`/`add_insight` on its own, builds up a representation of itself and
the companion, recalls it in a new chat under the same profile (via the injection), while
background auto-reflection updates the model with no explicit request. Possible further directions —
ranking/configurability of the narrative and deeper metacognitive tools —
are deliberately deferred (see "out of MVP scope" in [docs/self-model-mvp.md](docs/history/self-model-mvp.md)).

### 17.9. The self-model's history

The model is a snapshot written in place (§17.2), and "how did this self change, and
under which model" is the question a researcher of agency asks first
([docs/research/companion-platform.md](docs/research/companion-platform.md) C9). So
**every write is also kept as a version**: `self_model_versions(rowid, profile_id,
version, data, written_at, author, model, mode, chat_id)` beside `self_models`, the row
inserted in the same savepoint that bumps `version` — the two never disagree, and a
write that fails leaves neither. A version holds the self-description, the goals and the
model of the user; the observations are `@self` notes ([§17.1](#171-composition-and-location))
and keep their own history — their dates, and what superseded them.

- **Who wrote a version is recorded when it is written**, not derived afterwards: a
  turn's tool call (`turn` — the turn's model name and engine mode, and its chat), a
  background reflection's (`background`, with the chat it reflected over), the person on
  `F3` (`person`), or the app's own housekeeping — moving the old narrative into notes
  (`app`). The profile's language-model history ([§9.14](#914-the-language-model-tools-get_llm_name-and-get_llm_history))
  says which model answered the profile when; a reflection or a person's edit falls
  between its records. A turn sent before the engine has said what it runs knows no
  name and records none.
- **A version found without a record** — written before the history was kept, or by an
  older build — is recorded as `unknown` by the next write, before that write replaces
  it; until then the history ends at it. The dev profile's model, at version 81 when the
  history began, became its first version.
- **Every version, not one a day**: a version is written only when a write changed
  something, and the dev profile's 81 would have been about 7 KB of JSON each.
- **Clearing the model clears its history** (`Ctrl+K` twice on `F3`, `/self clear`):
  what is cleared is forgotten, and the next write starts the count from 1. A copy is
  one `mindfork stats --self-model` — or one backup — away.

**On `F3`, `H` opens the history**: newest first, each version with its date and time,
who wrote it, and the parts of the model it changed from the version before; in a fork
([§10](#10-ai-companion-profiles)), a line marks where it began, above the versions it
shares with the profile it came from. `Enter`
opens one: the author in full — the model and its mode, and the conversation by its
title; for a version with no recorded author, the model the profile was talking to at
the time, said as only that — then each change (goals matched by id, so a reworded goal
reads as reworded; list items matched as text) and the model as it was, under the
profile's names. `←`/`→` step to the older or newer version, `Esc` goes back to the
list and then to the fields. The view is read-only — a record, not an undo: going back
to an old version is the next edit of the fields, and that edit is a version too. A
change while it stands, a reflection's, refreshes it.

**`mindfork stats --self-model [ARCHIVE]`** prints the whole timeline as JSON
([§12.4](#124-a-summary-of-the-data-mindfork-stats)).

Live **GO** (docs/journal/self-model.md): a real model's tool calls recorded under its
name and chat, a reflection's as background, the person's edit last — Gemma 4 31B
three times and Qwen 3.8 27B twice.

---

*The document is the engineering specification for `mindfork-rs` (the source of truth for "what" and "why"). The engine — llama.cpp `llama-server` (the OpenAI protocol); the UI crates and the markdown renderer are detailed in ADR 0001/0003. The up-to-date implementation status is in [CLAUDE.md](CLAUDE.md).*
