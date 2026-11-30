# CLAUDE.md — project guide for mindfork-rs

A console (TUI) AI chat application in Rust. Local models **Gemma 3/4** and
**Qwen 3.5/3.6** via **llama.cpp `llama-server`** (an OpenAI-compatible server;
in external mode any such server works — vLLM/LM Studio/Ollama), plus the cloud
providers OpenAI, Gemini, Anthropic and xAI, and the OpenRouter gateway. UI on
**ratatui**. Platforms: Windows + Linux, macOS on Apple Silicon (a preview). Architecture — **Feature-Sliced Design
(FSD)**.

> **Engine:** originally designed around `xinfer`, which turned out too raw
> (incoherent output on Gemma 4, builds poorly on Windows) — switched to
> llama.cpp. Generic-OpenAI client (`OpenAiClient`), managed launcher
> `LlamaSupervisor`; the clouds are separate `EngineBackend` implementations.
> See [docs/install.md](docs/install.md) §3 and
> [ADR 0004](docs/decisions/0004-engine-contract-multi-provider.md).

## How to use this file

**This file is a router, not a corpus.** It is loaded in full at the start of
every session, so it stays small on purpose: orientation, the standing
decisions, and a map to everything else. The map below is the important part —
follow it to the two or three documents your task actually needs.

Two rules that follow from that:

- **Read the section, not the file.** [spec.md](spec.md) (496 KB) and
  [docs/architecture.md](docs/architecture.md) (275 KB) are chaptered reference
  documents with stable numbering; every section is cited by number from the map
  and from the code. Loading either whole spends context on twelve chapters to
  use one.
- **The engineering journal is per area.** What was done, why, what was measured
  and what was rejected lives in `docs/journal/<area>.md` — 684 entries, split by
  subsystem. Read the file for the area you are touching; grep across them when
  hunting a specific past decision.

## Document map — what to read, and when

| When you are… | Read |
|---|---|
| **starting any task** | [AGENTS.md](AGENTS.md) — the mandatory workflow (design doc → branch → live run → docs → PR) |
| looking for the **documents a user reads** | [docs/README.md](docs/README.md) — the human index; [docs/manual.md](docs/manual.md) is how the app is used, [docs/install.md](docs/install.md) how it is set up |
| **about to implement anything** | [docs/lessons.md](docs/lessons.md) — the traps that recur across areas; short, and it will save you a repeat |
| working on the **engine**, a provider, generation, sampling, compaction | architecture §5–§6 · spec §3, §6–§8 · [docs/journal/engine.md](docs/journal/engine.md) |
| working on **storage**, config, backup, migrations, secrets | architecture §7 · spec §5, §12 · [docs/journal/storage.md](docs/journal/storage.md) |
| working on a **tool**, MCP, the Python sandbox | architecture §8 · spec §9 · [docs/journal/tools.md](docs/journal/tools.md) |
| working on the **self-model** — summary, goals, traits, reflection | architecture §9 · spec §17 · [docs/journal/self-model.md](docs/journal/self-model.md) |
| working on **notes** and their graph | architecture §9 · spec §9.3 · [docs/journal/notes.md](docs/journal/notes.md) |
| working on **RAG**, chat attachments or embeddings | architecture §6–§7 · spec §9.3 (§9.3.4–§9.3.5), §9.7 · [docs/journal/rag.md](docs/journal/rag.md) |
| working on the **feed**, markdown, rendering, the terminal, small windows | architecture §10 · spec §11.1.1, §11.3–§11.4 · [docs/journal/ui-feed.md](docs/journal/ui-feed.md) |
| working on the **input box**, keys, spellcheck | architecture §10 · spec §11.5 · [docs/journal/ui-input.md](docs/journal/ui-input.md) |
| working on a **screen** — settings, chat list, search, help | architecture §10 · spec §11.6–§11.8 · [docs/journal/ui-screens.md](docs/journal/ui-screens.md) |
| working on **localization** | [docs/journal/i18n.md](docs/journal/i18n.md) · the i18n plans in `docs/history/` |
| working on **packaging, installers, releases, branding** | architecture §12 · AGENTS.md §6 · [docs/journal/release.md](docs/journal/release.md) |
| working on **CI workflows**, jobs, caches, the live-test gate | architecture §12 · AGENTS.md §6 · [docs/journal/ci.md](docs/journal/ci.md) |
| working on the **website** — mindfork.io, `site/` | [docs/research/mindfork-io-website.md](docs/research/mindfork-io-website.md) · [docs/journal/website.md](docs/journal/website.md) |
| working on **static analysis or a repository gate** | AGENTS.md §4, §6 · [docs/journal/quality.md](docs/journal/quality.md) |
| **moving code without changing behaviour** | architecture §3 · [docs/journal/refactors.md](docs/journal/refactors.md) |
| asking "how did it get this way" about M3–M9 | [docs/journal/milestones.md](docs/journal/milestones.md) · [docs/history/plan.md](docs/history/plan.md) |
| adopting an **architectural decision** | [docs/decisions/](docs/decisions/) — write a new ADR (list below) |
| **planning a track** | AGENTS.md §1 · prior art in [docs/research/](docs/research/) (pre-decision) and [docs/history/](docs/history/) (finished plans) |
| working on the **code workspace** — the project attached to a chat | architecture §8, §10 · spec §9.12 · [docs/journal/tools.md](docs/journal/tools.md) · the finished plan [docs/history/code-workspace.md](docs/history/code-workspace.md) |
| working on **branches** — a fork, a switch, the parked tails, their reader | [docs/research/chat-branches.md](docs/research/chat-branches.md) · ADR 0015 · spec §11.7, §9.17 · [docs/journal/storage.md](docs/journal/storage.md) |
| working on **Fabula**, the story engine — its database, the writer, the story tools | [docs/history/fabula.md](docs/history/fabula.md) (the plan) · [docs/research/fabula-engine.md](docs/research/fabula-engine.md) (the design) · ADR 0014 · [docs/journal/stories.md](docs/journal/stories.md) |
| installing, running, configuring the engine | [docs/install.md](docs/install.md) |
| what is left to do | [docs/roadmap.md](docs/roadmap.md) |
| what the user sees as changed | [CHANGELOG.md](CHANGELOG.md) |

**ADRs** (`docs/decisions/`): 0001 UI crates for ratatui 0.30 · 0002 dedicated
embedding server · 0003 own markdown renderer · 0004 engine contract and
multi-provider inference · 0005 Python sandbox as a `wasmer`/WASIX sidecar ·
0006 data schema versioning and migrations · 0007 plugins — MCP tool host and a
neutral import format · 0008 API keys with machine-bound encryption · 0009
message speech (TTS) · 0010 the subagent as a nested turn · 0011 the
directed dialogue as a scripted multi-context run · 0012 concurrent tool calls
in a round · 0013 the messenger bridge · 0014 the Fabula story engine · 0015
branches inside a chat.

## Key architectural decisions

- **Engine = an OpenAI-compatible HTTP server** (managed `llama-server` or any
  external one) behind the `EngineBackend` trait, with OpenAI Responses,
  Anthropic and native Gemini as sibling implementations (ADR 0004). Embedding
  as an rlib is deliberately NOT used (it drags in candle/CUDA).
- **The agentic loop is client-side** (in the orchestrator). Tools return a
  result + effects; the orchestrator (sole owner of `Chat`) applies them — no
  locks.
- **Sampling** (`SamplingConfig`, spec §8): the standard OpenAI fields plus the
  llama.cpp extensions `llama-server` accepts in the request body (dynatemp,
  min_p, top_n_sigma, typical_p, adaptive-p, repeat/DRY/XTC, mirostat, seed,
  sampler order). Every field is `Option` and is sent only when set; what a given
  provider actually accepts comes from the single source of truth
  `entities::sampling::supported_sampling_fields`.
- **EOS**: stopped by token-id on the server; the `stop` field is NOT sent
  (anti-self-cutoff).
- **"Thoughts" (CoT)**: `delta.reasoning_content` (llama.cpp), with per-provider
  equivalents; fallback — parsing `<think>` out of content.
- **Storage**: JSON (config/profiles/chats, atomic write + `.bak`) + SQLite
  (notes/RAG, sqlite-vec, isolation by `profile_id`), plus a disposable
  `cache.db` for the full-text index (delete it to rebuild — it is derived data).
- **Soft delete** everywhere (`is_hidden`, profile→chats cascade).
- **Unidirectional UI↔orchestrator flow**: `AppCommand` up, `AppEvent` down;
  `generation_id` drops stale chunks; state machine `Idle/Generating/Cancelling`.

## Structure (FSD, dependencies downward only)

`app → screens → widgets → features → {entities ⇄ shared}` — the bottom pair see
each other; gated by `tools/layer_check.py`. A binary crate.

- `src/app/` — orchestrator, events, TUI loop, tokio↔UI bridge.
- `src/entities/` — domain types (`chat`, `message`, `profile`, `note`, `rag`,
  `sampling`, `self_model`, `attachment`).
- `src/shared/api/` — the engine behind `EngineBackend` (`openai`, `anthropic`,
  `gemini`, `managed`, thoughts parser, mock).
- `src/shared/storage/` — `json` + `db` (SQLite) + the `Storage` facade.
- `src/shared/` — `config`, `paths` (portable, next to the binary), `i18n`,
  `markdown`, `logging`, `secrets`, `sandbox`, `mcp`, `error`.
- `src/{screens,widgets,features}/` — UI screens, reusable widgets, and the
  feature logic (tools, spellcheck, backup, compaction, search).

Full module map with invariants — architecture §3.

## Conventions

- Task workflow (design doc → branch → development → live run → docs → PR) —
  **[AGENTS.md](AGENTS.md)**; below are code conventions.
- Rust edition 2024. **Before every commit**: `cargo fmt`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test` — all green.
- Errors: `anyhow` in application layers, `thiserror` in library modules under
  `shared`.
- Logs — file only (`logs/`, stdout is taken by the TUI). No `println!`.
- Tests are written next to the code as it is built (`#[cfg(test)]`); anything
  needing a real server/model — `#[ignore]`, and run for real before the PR.
- **Source language is English** — comments, docs and commit messages; guarded
  in CI by `tools/cyrillic_scan.py`. User-facing text stays localizable
  (`locales/*.json`), and `ru` is a fully supported locale.
- Comments and docs reference spec/architecture sections by number.
- End commits with a trailer naming the **actual model** that wrote the code
  (AGENTS.md §5), e.g.:
  `Co-Authored-By: Claude Fable 5 <noreply@anthropic.com>`.

## Commands

```
cargo build
cargo test                         # unit tests (no server needed)
cargo clippy --all-targets -- -D warnings
cargo fmt --check
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps  # doc links resolve
cargo run                          # TUI (needs a REAL terminal — see Pitfalls)
python tools/cyrillic_scan.py      # source-language gate
python tools/cyrillic_scan.py --self-test  # ...its test-code arms, against fixtures
python tools/link_check.py         # relative-link gate
python tools/doc_index_check.py    # documentation-structure gate
python tools/list_scroll_check.py  # one implementation of a list's scroll state
python tools/layer_check.py        # FSD: a layer names only the layers below it
python tools/repo_metrics.py       # the repository's numbers: history, tests, docs, journal census
python tools/claude_md_chart.py --check  # the essay's CLAUDE.md chart matches git (--write redraws it; tools/hero.py its card)
python tools/wizard_rtf.py         # regenerate the Windows installer's disclaimer page
python tools/wizard_rtf.py --check # ...and the gate that it matches DISCLAIMER.md
python tools/site_legal_pages.py    # regenerate the site's privacy page from PRIVACY.md
python tools/site_legal_pages.py --check  # ...and its gate
python tools/indexnow.py --check   # the site's IndexNow key file (+ --self-test)
python tools/site_llms_txt.py --check  # /llms.txt matches the site content
python tools/site_release_gate.py --self-test  # the gate that holds the site's deploy for a release
python tools/actions_pin_check.py  # every workflow action is pinned to a commit
python tools/release_guard.py --self-test  # the tag guard release.yml runs, against fixtures
python tools/aur_package.py --self-test    # the AUR renderer aur.yml runs, against fixtures
python tools/web_demo/manifest.py --self-test  # the web demo manifest's readers, against fixtures
python tools/site_webdemo.py --self-test  # what the site's deploy does with the web demo's asset
python tools/screenshots.py --self-test  # the pictures' cell renderer: block elements (needs Pillow)
python tools/console_probe.py      # Windows: drive the TUI in a hidden console, read the screen back
```

Running against a real server (smoke test, llama.cpp):

```
llama-server -m gemma-4-it.gguf   --host 0.0.0.0 --port 8000 -ngl 99 -c 16384 --jinja        # chat
llama-server -m bge-m3-Q8_0.gguf  --host 0.0.0.0 --port 8001 -ngl 99 -c 16384 --embeddings   # embedder
$env:MINDFORK_ENGINE_URL="http://127.0.0.1:8000/v1"   # PowerShell; URL includes /v1
$env:MINDFORK_EMBED_URL="http://127.0.0.1:8001/v1"    # memory/RAG paths
cargo run
# All live smokes (silently skipped without the needed env var):
cargo test -- --ignored --nocapture --test-threads=1
# Memory/self-model/notes only:  cargo test e2e_live -- --ignored --nocapture --test-threads=1
```

Backend selection: `MINDFORK_ENGINE_URL` (external, any OpenAI server) OR
`MINDFORK_MODEL` GGUF (+ `MINDFORK_LLAMA_BIN`, `MINDFORK_NGL`, `MINDFORK_CTX`,
`MINDFORK_PORT`) for a managed `llama-server`. The whole live gate can also be
rented instead of hosted — `python tools/e2e_hf.py run`, see
`docs/history/remote-e2e-hf.md`.

## Status (2026-11-30, version 0.28.2)

The **M0–M9** plan is done, plus extensive post-M9 work — **5211 unit tests
green, 334 `#[ignore]`** (live smokes + real-clipboard round trips + the
screenshot-dump and demo-reel regenerators).

**This list is pointers, not summaries.** One line per track, newest first: what
it is, and where the reasoning lives. What was decided, what was measured and
what was rejected belongs in the linked document and is not repeated here — a
paragraph per track is how this section grew to 18 KB inside a file that is
loaded in full at the start of every session and is capped at 30 000 bytes by
`tools/doc_index_check.py`. A new track adds a line; a line that has stopped
being recent is dropped, not shortened.

<!-- cyrillic-ok:start -->
- **MCP against revision 2026-07-28 — stages 1–3a** (2026-11-30): over stdio the SDKs
  still serve our handshake; embedded resources, links and structured-only results
  reach the model, a server's stderr reason its status; an edit restarts only the
  server it changed; a changed catalog holds only the tools that changed, named.
  Live **GO** ([docs/research/mcp-2026.md](docs/research/mcp-2026.md)).
- **Where the feed stands — track complete** (2026-11-19, three stages): every route
  says where (`FeedLanding`, in place of a search hit's focus or the bottom) — a
  variant switch shows its message without moving the feed, a `chat://` reference
  opens at the first row, `Esc` returns to the row it was followed from, a finished
  transcript opens from its start; what arrives in the open chat by itself touches
  nothing of the person's, the input box included; a rewrap keeps the line on the
  first row, a search hit lands on its match. Pty runs **GO**
  ([docs/research/feed-landing.md](docs/research/feed-landing.md),
  [docs/journal/ui-feed.md](docs/journal/ui-feed.md)).
- **Branches inside a chat — track complete** (2026-11-19, four stages): a fork at a
  chosen message as a tree inside the chat — the line stays `chat.messages`, the tails
  that left it are kept beside it (ADR 0015; chats 8 → 9). `/fork N`, `/branch`,
  `‹2/3› #11` on a message's header, clicks; `Ctrl+R`/`Ctrl+E` park what they cut;
  `branch_read`, `branch_search` (off) read and search branches when asked; a
  setting (off) lets the person's search find them. Live **GO**, Gemma 4, Gemini
  ([docs/research/chat-branches.md](docs/research/chat-branches.md),
  [docs/journal/storage.md](docs/journal/storage.md)).
- **One block folded, part of a chat copied — track complete** (2026-11-15, two
  stages): a click on a block's pill folds it alone, kept in the chat as exceptions
  `Ctrl+T`/`Ctrl+O` forget; `/copy first|last [N]` counts the chat card's bubbles, a
  copy labels each reply once
  ([docs/research/block-fold-and-partial-copy.md](docs/research/block-fold-and-partial-copy.md),
  [docs/journal/ui-feed.md](docs/journal/ui-feed.md)).
- **The app's own mouse — track complete** (2026-11-15, stages 1–3c): capture always
  on (the *Mouse* setting, `app` by default; the legacy mode keeps the terminal's),
  `Ctrl+W` gone; the feed's own selection, copied as drawn without its chrome;
  `Ctrl+C`/`Ctrl+X` in every field; the wheel, clicks and double clicks on every screen;
  read-only text selected by its visible cells
  ([docs/research/mouse-always-captured.md](docs/research/mouse-always-captured.md),
  [docs/journal/ui-input.md](docs/journal/ui-input.md)).
- **Where a fact about the person goes — track complete** (2026-11-14, a design and
  two stages): facts about the person are notes, not observations; the protocol's
  route to the note tools only where a turn offers them; write gates across kinds, a
  merge with a note a note, notes naming the person. Facts kept out of observations
  2/18 → 18/18 (Gemma 4 31B), 13/18 → 18/18 (Gemini), live **GO**
  ([docs/history/memory-routing.md](docs/history/memory-routing.md),
  [docs/journal/notes.md](docs/journal/notes.md)).
- **The demo in a browser tab — live since 0.26.0** (2026-11-11): the release's binary built
  for 32-bit x86 and saved, running `mindfork demo`, in the v86 emulator a page restores
  it into; every piece pinned, the redistributed ones in a manifest read from the files;
  `release.yml` packs `mindfork-webdemo.tar` (not a gate; `web-demo.yml` tries it on pull
  requests); mindfork.io/try/ is the site's page around it, the deploy taking the asset
  of the newest release that has one (`tools/site_webdemo.py`)
  ([docs/research/web-demo.md](docs/research/web-demo.md) §12–§14,
  [docs/journal/website.md](docs/journal/website.md)).
- **One big file on many threads — track complete** (2026-11-09, three stages): a big
  entry deflated in chunks on the pool, its AE-2 written here; the database compacted in
  memory; a restore's needless `VACUUM` gone; optimized debug builds. 352 MB root: backup
  11.0 → 2.95 s, restore 34.6 → 4.0 s; the owner's Windows, real data: 1.6 s, 7-Zip opens
  it ([docs/research/backup-big-entry.md](docs/research/backup-big-entry.md)).
- **Backup and restore on a pool of threads** (2026-11-09): every core packs and
  unpacks (`backup.threads`, never more than the cores), at `backup.compression`
  (6 by default; the app's own copies too); a parallel zip, not 7z. 4.5 s → 1.1 s,
  restore 5.9 s → 2.0 s on 110 MB. Live **GO**; on Windows a backup of real data
  95 s → 22 s (debug build) ([docs/research/backup-speed.md](docs/research/backup-speed.md),
  [docs/journal/storage.md](docs/journal/storage.md)).
- **A name for a pasted image — track complete** (2026-11-08): a copied picture
  file is pasted, the SSH refusal names the distance; with `images.name_pasted` (off)
  the chat's engine names a paste `clipboard/<slug>.png`, a send waits for it ≤ 10 s,
  `/image paste <name>` by hand; then the Wayland clipboard read directly, GNOME and
  KDE measured, a refusal for a clipboard that will not open. Live **GO**
  ([docs/research/pasted-image-names.md](docs/research/pasted-image-names.md),
  [docs/journal/ui-input.md](docs/journal/ui-input.md)).
- **Fabula, a story engine used from the chat — track closed** (2026-11-08): G0, G1, G2
  GO; a story composed with the person and written chapter by chapter in the background,
  every answer the person's own words. Its simulation — characters, a World Master, an
  Author picking among K branches, reviewers — lost to one writer in one session in M3's
  blind judging by three models, so the tools run that writer and the simulation is
  removed, tag `fabula/f-final` ([docs/history/fabula.md](docs/history/fabula.md),
  [docs/journal/stories.md](docs/journal/stories.md)).
- **Image generation — track complete** (2026-10-30): `image_generate` over a
  slot of its own (OpenAI by default, Gemini, the gateway, xAI), off by default;
  editing, a `generated` chat file (chats 6 → 7), a ceiling per turn, a refusal ends
  the turn's drawing; back to the phone as a photo; `/image generate`. Live **GO**
  ([docs/history/image-generation.md](docs/history/image-generation.md) §12–§14).
- **A platform for a companion — stages 1–6 C** (2026-10-24): every feature
  a profile switch, off by default; dated rows; the notes and earlier conversations
  in the prompt, `/notes`; follow-ups it plans, quiet hours and a cap on, silence
  without a trace; notifications when nobody looks; every self-model version kept
  with its author (`H` on `F3`); `/profile fork`, `mindfork companion export|import`;
  persona drift measured; character cards by `mindfork import`, `/greeting`; a
  voice per profile, replies spoken as they land; reachable from Telegram — a bot
  per profile, a turn from the phone beside the terminal's, pictures and voice notes,
  a voice note answered by one (ADR 0013).
  Live **GO**, Gemma 4 and Qwen 3.8
  ([docs/research/companion-platform.md](docs/research/companion-platform.md),
  [docs/journal/tools.md](docs/journal/tools.md)).
- **The token counter on the feed's bottom border** (2026-10-19): out of the
  status pill; its reasoning and cache notes are two settings, both on by default
  ([docs/journal/ui-feed.md](docs/journal/ui-feed.md), spec §11.3).
- **DeepSeek as a mode of its own — track complete** (2026-10-19, two stages):
  window and images from its list, the thinking switch typed from the first
  request, `/continue` by the beta prefix completion where `external` failed or
  doubled a reply; settings 6 → 7, chats 5 → 6. Live **GO**, both models
  ([docs/history/deepseek-mode.md](docs/history/deepseek-mode.md)).
- **Observations picked by the chat's opening** (2026-10-18): the prompt's prefix
  now holds on 8 of 8 turns, from 2 of 8. Live **GO**
  ([docs/research/prompt-caching.md](docs/research/prompt-caching.md) §2.2).
- **The cache share in the token counter** (2026-10-17): every wire's cache read
  reaches the bar as `cache 99%`, a miss as `0%`; Gemini omits a zero, Anthropic's
  prompt is summed. Live **GO** on every wire
  ([docs/research/cached-tokens.md](docs/research/cached-tokens.md),
  [docs/journal/engine.md](docs/journal/engine.md)).
- **The live gate, sharded; a cancelled job deletes its GPUs** (2026-10-09): the whole
  suite is 72 min of smokes, dealt across four parallel jobs (`e2e_hf.py --shard`), each
  with endpoints of its own, under a 60-min ceiling; a cancellation now reaches the runner
  (`exec`) and a backstop step deletes by name. Its first full run found a dialogue staged
  nine times and a round limit answered with a raw tool call — fixed. An L40S HF cannot
  start — or has not started in 15 min — is created again on an A100; 251/251 green in
  one dispatch. HF withdrew gpt-oss-120b's H200 region: it runs on an RTX PRO 6000, an
  A100 and a gcp H200 behind it
  ([docs/research/e2e-gate-budget.md](docs/research/e2e-gate-budget.md),
  [e2e-gpt-oss-120b.md](docs/research/e2e-gpt-oss-120b.md) §11,
  [docs/journal/ci.md](docs/journal/ci.md)).
- **The FSD layer rule is gated** (2026-10-09): `screens` had imported eleven event
  payload types from `app::events` since 2026-08-23 — moved to
  `entities/{task,subagent,live_turn}.rs`, re-exported by `app/events.rs`;
  `tools/layer_check.py` (`lint`) fails a production line naming a layer above its
  own, test code and comments exempt, the bottom pair `entities`/`shared` mutual;
  27 self-test arms ([docs/research/fsd-layer-gate.md](docs/research/fsd-layer-gate.md),
  [docs/journal/quality.md](docs/journal/quality.md)).
- **LM Studio and local servers** (2026-10-06): LM Studio's window is read and its
  silent cut of a conversation's middle told, each note in its server's words; an
  engineless chat offers a local Ollama or LM Studio, `/local` on demand
  ([docs/research/local-servers.md](docs/research/local-servers.md)).
- **Ollama** (2026-10-05): the README's recipe, run live, found a slow-prefill note
  meant for llama-server (fixed) and Ollama's silent cut of an overlong prompt; its
  window is read from `/api/ps`, one too small is said once, and a prompt it cut is
  told from its `usage` ([docs/research/ollama-window.md](docs/research/ollama-window.md),
  [prompt-cut-detection.md](docs/research/prompt-cut-detection.md),
  [docs/journal/engine.md](docs/journal/engine.md)).
- **An animated demo generated from code** (2026-10-03): a ~25 s scripted turn
  played through the runtime's own path, drawn to GIF/WebP by
  `tools/demo_reel.py` in every release (English and Russian), played by mindfork.io
  ([docs/research/demo-reel.md](docs/research/demo-reel.md),
  [docs/journal/release.md](docs/journal/release.md)).
- **macOS** (a preview since 0.15.0): researched, probe GO on Apple Silicon runners,
  forks decided; stages 1–2 built — secrets, the lock, the keys, CI on macOS, the
  `aarch64-macos` archive, `install.sh`, a Homebrew tap; stage 3, a rented Mac day,
  done — defects in §14.7 ([docs/research/macos.md](docs/research/macos.md)).
- **A pod's failures say what they are** — a managed server that dies shows the
  error it logged (a CUDA build newer than the driver names `cuda-12`), a port
  another program holds is refused, one death is one relaunch. Live **GO**
  ([docs/journal/engine.md](docs/journal/engine.md), spec §3.4).
- **The `max` effort is a stored value** — added with no schema step: 0.13.0,
  measured, refuses settings that hold it and leaves a chat that holds it out of
  its list in silence. `settings.json` and the chat files are stamped 4 → 5, and
  a new effort does not compile until its schema is named. Live **GO**, control
  red (spec §12.2, [docs/journal/storage.md](docs/journal/storage.md)).
- **Grok's efforts are read from xAI's list** — `OpenAiClient::for_xai` asks
  `GET /models/{name}` (an alias resolved): a muted turn is `none` on `grok-4.3`
  and `low` on 4.5–4.7, where it was the default `high`; `max` is `xhigh`; a
  model with no list refuses the parameter and is asked again without it. Live
  **GO**, seven models
  ([docs/research/effort-tiers.md](docs/research/effort-tiers.md) §9, spec §8.1,
  [docs/journal/engine.md](docs/journal/engine.md)).
- **Thinking on the Claude 4.5 generation** — it has no adaptive mode and thinking
  is on by default, so every turn on `claude-haiku-4-5` was a `400`. The refusal is
  asked once more as `{type:"enabled", budget_tokens}`: the effort as the budget,
  half the reply's cap at most. Live **GO**, three models (spec §8.1,
  [docs/journal/engine.md](docs/journal/engine.md)).
- **Reasoning effort: the nearest tier a model has, and `max` — track complete**
  (2026-10-01, two stages). Ten OpenAI models take five different sets, and
  `gemini-3.7/3.8-flash` refuse the `minimal` a muted turn asks for — titles
  failed there and on `gpt-6.1-sol`. A refused value is asked once more as the
  nearest the refusal lists (Gemini: the level above), remembered once accepted
  (`shared/api/effort.rs`). `ReasoningEffort::Max`; Claude gets real
  `xhigh`/`max`; xAI's top is `xhigh`. Live **GO**, controls red
  ([docs/research/effort-tiers.md](docs/research/effort-tiers.md), spec §8.1,
  [docs/journal/engine.md](docs/journal/engine.md)).
- **Small windows — track complete** (2026-09-30, three stages). A window below
  what the frame in front needs gets a notice — the size it is, the size it
  needs, the keys that work — instead of a frame with parts missing; under it
  only quit works, and `Esc` where something is open over the chat. A question
  is a `Prompt`, its keys never cut. The chat sheds its chrome one piece at a
  time (`ChatChrome::at`) and keeps four rows of the conversation down to 20×3.
  A screen's footer takes a third of the window at most and sheds past it, `F1`
  and `Esc` first — the chat bar's shedding, moved into `shared::ui`. Gate: 20
  states × 459 sizes. Live **GO**, 67 checks
  ([docs/research/small-terminal.md](docs/research/small-terminal.md), spec
  §11.1.1, [docs/journal/ui-feed.md](docs/journal/ui-feed.md),
  [docs/journal/ui-screens.md](docs/journal/ui-screens.md)).
- **A settings file the typed parse refuses ends the start, not the settings** —
  one misspelt value reset the whole config, which the first save wrote over the
  file. The gate parses typed, no reader falls back to the defaults, a backup
  reads its password from the raw JSON
  ([docs/research/settings-typed-parse.md](docs/research/settings-typed-parse.md),
  spec §12.2, [docs/journal/storage.md](docs/journal/storage.md)).
- **A headless launch (no TTY) exits with code 2** and a one-line reason — the
  TUI cannot be run from an agent's shell; how it *looks* needs a real terminal
  and a person. What a console *holds* can be measured on Windows:
  `tools/console_probe.py` (docs/lessons.md §6).
- Pointwise `#[allow(dead_code)]` (with a comment) marks deliberate
  ahead-of-consumer API; there is no crate-wide allow, and adding one is not the
  fix.
- The app's data is portable: it lives next to the binary (in dev —
  `target/debug/data/`), unless `defaults.json` says otherwise.
- **Spellcheck dictionaries** (`dictionaries/*.aff` + `*.dic`) are committed to
  the repo; `build.rs` copies them into `target/<profile>/data/dictionaries/`, and
  the release workflow packs them into the archive.
- More traps — and every one that has already cost this project time —
  [docs/lessons.md](docs/lessons.md).
