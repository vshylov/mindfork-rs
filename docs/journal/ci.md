# Journal — CI: the pipeline and its cost

The workflows themselves — job structure, caches, Actions minutes, the Windows job's runtime, the rented live-test gate on HF Inference Endpoints, and the test-side changes made to keep all of it affordable.

**Reference documents for this area:** architecture.md §12, AGENTS.md §6

Entries are verbatim and in chronological order, moved here from the CLAUDE.md
journal (see [docs/history/documentation-refactor.md](../history/documentation-refactor.md)).
They record what was done, why, what was measured and what was rejected — the reasoning
behind the code, not its current shape. For the current shape read the reference documents
named above; for the traps that recur across areas read [lessons.md](../lessons.md).

## Entries (34)

- Post-M9: cutting GitHub Actions minutes (done)
- Post-M9: skipping the test job for docs-only pull requests (done)
- Post-M9: the remote live e2e gate on HF Inference Endpoints (stages 0–3, done)
- Post-M9: live-smoke diagnostic log in English (done)
- Post-M9: what the first real CI run of the remote gate found (done)
- Post-M9: one Actions cache per job instead of one per branch (done)
- Post-M9: cutting the Windows CI job from 19 minutes (done)
- Post-M9: tool tests run against in-memory storage (done)
- Post-M9: orchestrator fixtures — two convertible, the rest not (done)
- Post-M9: a second chat model on the live gate — Qwen 3.6 27B (stages 1–2, done)
- Post-M9: the rewrite probe's flake — two models, two causes (done)
- Post-M9: a ceiling on every job, and two orphaned workflows (done)
- Post-M9: a containerised test environment — JupyterLab, the app, a CPU stack (done)
- Post-M9: SSH into the lab container (done)
- Post-M9: the lab stack's chat context raised to 16384 (done)
- Post-M9: a third chat model on the live gate — gpt-oss-120b, split across two files (done)

- Post-M9: the workflows before strangers can open a pull request (done)
- Post-M9: one context the branch ruleset can require (done)
- Post-M9: a cancelled live job deletes its endpoints (done)
- Post-M9: the live gate dealt across shards (done)
- Post-M9: the gate's embedders batch a whole chunk (done)
- Post-M9: an endpoint HF cannot start is created again, on the fallback card (done)
- Post-M9: gpt-oss-120b moves to an RTX PRO 6000, with two clouds behind it (done)
- Post-M9: the first Qwen dispatch since August, and the probe arm that had no key (done)
- Post-M9: a card HF never schedules is left after 15 minutes (done)
- Post-M9: the gate's sampling in its log, and a graph probe that keeps two notes (done)
- Post-M9: the gate's Qwen is 3.8 (done)
- Post-M9: the steady-monitor test on a paused clock, closed for good (done)
- Post-M9: the Windows-only code is linted (done)
- Post-M9: the test job's ceilings, re-measured (done)
- Post-M9: why the Windows tests were slow (done)
- Post-M9: cargo-deny 0.22, and an advisory against `url` (done)
- Post-M9: `serde_json` past RUSTSEC-2026-0650, and a withdrawn `serde` (done)
- Post-M9: the lock file is checked against the manifest (done)

### Post-M9: cutting GitHub Actions minutes (done)
- **Trigger**: the `v0.9.4` release run was refused by GitHub with *"The job was
  not started because recent account payments have failed or your spending limit
  needs to be increased"* — the 2000 included minutes of the Free plan ran out.
  Diagnosis note: the run showed up as `cancelled`, but the real cause was one
  matrix job failing at **scheduling** (no steps, 1 s) with `fail-fast: true`
  cancelling the rest; the reason is only visible in the job's **annotation**,
  not in the run/job status. `gh run rerun` is futile while the block is in
  place (attempts 2–4 all failed identically).
- **Where the minutes went** (measured, not estimated — GitHub rounds each job
  up to a whole minute and bills `windows-latest` at **2x**): CI on a PR =
  ubuntu 105 s + windows 467 s + lints 69 s → **20 billable min**; CI on the
  push to `main` = the same thing again → **20 min**; Packaging on `main` →
  **9 min**. The Windows test job alone is 16 of the 20.
- **The redundancy**: GitHub runs `pull_request` against the **merge result**
  (`refs/pull/N/merge`), so the push-to-`main` run re-tests code that has
  already passed on that exact tree — visible as a pair in the run list on every
  single merge.
- **Fix** (two workflow edits, no Rust): (1) `ci.yml` — the `test` matrix is now
  an expression, both OSes on `pull_request` and **Linux only** on `push`
  (`github.event_name == 'push' && fromJSON(...) || fromJSON(...)`); (2)
  `packaging.yml` — the `push: [main]` trigger removed entirely (`workflow_dispatch`
  kept). Per merge: CI 40 → 24 min, Packaging 18 → 9 min, ≈ **43 % less**.
- **Why `main` keeps a Linux CI run** rather than dropping the trigger outright:
  the README CI badge tracks the default branch and would go stale without one,
  and a Linux run still catches a semantic conflict between two separately-green
  PRs. It costs 4 min against the 16 saved by dropping Windows there.
- **Not done** (offered as follow-up): skipping the `test` job for docs-only
  changes. It is the biggest remaining win for this repo (the CLAUDE.md journal
  makes many PRs almost entirely `.md`, and PR #212 burned 20 min on one), but
  job-level path filtering needs either a third-party action or a hand-rolled
  `git diff` gate, and a wrong verdict silently skips the test gate. The `lint`
  job must keep running regardless — `cyrillic_scan` guards the docs themselves.
- Branch protection could not be consulted (403: unavailable for private repos on
  Free), so there are no required status checks to strand.

### Post-M9: skipping the test job for docs-only pull requests (done)
- The follow-up left open above (stacked on `ci/reduce-actions-minutes`). This
  repo's PRs are frequently near-pure documentation — the CLAUDE.md journal alone
  makes that the norm — and each one paid the full **20 billable minutes**
  (PR #212, a docs/packaging change, is the example). A new `changes` job
  classifies the PR's files and the `test` job gains
  `if: needs.changes.outputs.docs_only != 'true'`. `lint` is deliberately
  **untouched and always runs**: `cyrillic_scan` is a guard on the docs
  themselves, so skipping it exactly when only docs change would remove the gate
  where it matters most.
- **The allowlist is the whole design, and it is narrow**: `docs/**` plus
  top-level `*.md`. It is an allowlist rather than a denylist, so anything new or
  unrecognized falls through to running the tests. Files that *look* like docs
  but are read by the build or a gate test — established by grepping
  `include_str!`/`include_bytes!`/`CARGO_MANIFEST_DIR`, not by assumption — and
  therefore must never be in it: **`LICENSE`** (`include_str!` in
  `shared/credits.rs`, asserted by a test), **`assets/*.svg`** (parsed by the
  `widgets/logo.rs` "code ≡ asset" gate), **`locales/*.json`** (`include_str!` +
  the i18n parity gates), **`Cargo.toml`/`Cargo.lock`** (the credits gates), plus
  `tools/`, `packaging/`, `dictionaries/`, `tests/fixtures/` and `.github/`
  itself. Note `.github/pull_request_template.md` is a `.md` that correctly does
  **not** match (the pattern anchors a top-level name, no slash).
- **Fail-safe by construction**: `docs_only=true` requires a `pull_request`
  event **and** a successful API call **and** the returned file count matching
  the PR's `changed_files` **and** every path inside the allowlist. Any other
  outcome runs the tests. The count check exists because the files endpoint
  truncates on very large PRs, and a partial page could otherwise hide a source
  file and look docs-only. The gate is `!= 'true'`, not `== 'false'`, so an
  empty output still runs the tests.
- **Corrected right after merging**: that value guard was *not* sufficient on its
  own. A failed `needs` dependency skips the dependent job **regardless of
  `if`**, so an infrastructure failure in `changes` silently skipped the test
  gate — observed for real in run 30217314709, where the billing block stopped
  `changes` from starting and `Tests` came out "skipped". Fixed by adding
  `!cancelled()` to the condition (`always()` would be wrong — cancelling the
  workflow must still cancel the job). Lesson: in a `needs` + `if` gate, the
  value and the upstream job's *status* are two separate failure modes.
- **Verified by executing the script**, not by reading it: the `run:` block was
  extracted from the YAML and run against a stubbed `gh` for six scenarios —
  docs-only → skip; code present → run; **truncated listing** → run; empty list
  → run; API failure → run; non-PR event → run. The path pattern was separately
  checked against PR #212's real file list and against each trap above.
- **Cost**: the `changes` job bills 1 minute per PR run (GitHub's per-job
  minimum) and saves 20 on a docs-only PR. Kept as its own job rather than an
  output of `lint` on purpose — reusing `lint` would serialize `test` behind it
  and couple a lint failure to the test gate.
- Applies to `pull_request` only. On `push` the trimmed Linux-only run from the
  previous commit is already just 4 minutes, and the `before`-SHA edge cases
  (branch creation, force push) would add real risk for very little gain.

### Post-M9: the remote live e2e gate on HF Inference Endpoints (stages 0–3, done)
- **The mandatory live gate stopped depending on one machine.** AGENTS.md §3
  requires a live run for anything touching engine / memory / tools, and until
  now that meant `run_all_tests.bat` → `http://192.168.1.20:8000/v1`: not
  reproducible by anyone else, not runnable in CI, and a llama.cpp regression
  catchable only by hand. Research
  [docs/research/remote-e2e-gpu.md](../../docs/research/remote-e2e-gpu.md) (forks
  **R1–R8 accepted by the user as recommended, 2026-07-28**), plan
  [docs/history/remote-e2e-hf.md](../../docs/history/remote-e2e-hf.md). Branches
  `spike/hf-endpoint-probe` (stages 0–1) and `feat/e2e-hf-runner` (stage 2).
- **Why HF Inference Endpoints and not a rented pod** (R1a): the survey's real
  question was not price but *"can we guarantee the GPU is released when the run
  crashes"*. No rented-pod provider gives one — you build it, and every external
  watchdog is another machine that can also fail. A managed endpoint moves the
  guarantee into the platform: idle auto-scale-to-zero **is** the dead-man's
  switch, so the worst case is one wasted idle window rather than a GPU running
  until someone notices. RunPod is ~4× cheaper per run; at ten runs a month that
  gap buys away an entire class of problem for ~$7. HF also runs **its own
  llama.cpp engine** — a real `llama-server`, so the llama.cpp-specific paths
  (request-body extensions, `--jinja` tool calling, `/health` + `503 Loading
  model`, embedding batch behaviour) are genuinely exercised, which no
  vLLM-backed serverless option would do.
- **Stage 0 — the probe (`tools/hf_probe.py`), verdict GO.** Seven unknowns, all
  settled against real throwaway endpoints for ≈ $0.17, mostly by reading the
  API's own 422 bodies (the script uses raw REST rather than `huggingface_hub`
  precisely so a rejected payload *teaches* the schema). Two findings improved
  the design: **`LlamacppMode` has an `embeddings` value**, so bge-m3 is served
  by the llama.cpp engine itself — the *same GGUF and quantization the
  similarity gates were calibrated on* — instead of TEI as §3.1 of the research
  had reasoned; and **the container `url` is ours to supply**, so the build can
  be pinned to a tag instead of tracking `master`, retiring the reproducibility
  caveat. Also: `ctxSize` is an explicit field (asked 16384, got `n_ctx=16384`),
  not the indirect Max Tokens × Max Concurrent Requests story in the docs, and
  deploy took **21 s** for a 17.65 GB model, because HF serves the weights from
  its own storage.
- **The trap worth remembering:** `EndpointType` is `public | authenticated |
  private`, and the API **silently coerces** an unknown value instead of
  rejecting it. The older wording `protected` produced a `private`
  (PrivateLink-only) endpoint no CI runner could reach — with a 200 and a
  healthy-looking response. The client now refuses to continue when the echoed
  type differs from the requested one.
- **Stage 1 — the enabling change** (~10 lines, useful on its own):
  `shared/api::live_client(url_var, key_var)` replaced six hand-rolled
  `OpenAiClient::new(env)` sites, and `probe()` now sends the key too. An unset
  or empty key sends no header — byte-for-byte the previous behaviour against a
  local `llama-server` — so this only *adds* the ability to point the same
  smokes at any authenticated OpenAI-compatible server. The `probe()` half is
  load-bearing rather than cosmetic: without it an authenticated `/health`
  answers 401, and 401 is not 503, so the probe reported "ready" whatever the
  key was and the two supervisor smokes would have passed for the wrong reason.
- **Stage 2 — the runner.** `tools/e2e_hf.py`: create both endpoints → wait for
  `running` → **wait for `/health`** → run the suite → delete and verify. Three
  departures from the plan's sketch, each earning its keep:
  - **`tools/hf_api.py` — the client was extracted and shared** with the probe
    rather than copied. Two copies of the create payload would drift the moment
    the schema moved, and two copies of the cleanup would mean two places where
    a bug leaks a billing GPU.
  - **The tests are compiled before the GPU exists** (`cargo test --no-run`), so
    a cold runner does not spend minutes of billed L40S time linking, and a
    build error costs nothing at all.
  - **Cleanup sends every DELETE before verifying any of them.** A cancelled CI
    job gives the handler ~7.5 s before SIGKILL; the calls that stop the meter
    must not queue behind a confirmation round-trip for the previous endpoint.
- **`running` is not loaded** — encoded as `wait_healthy()`, and it is the same
  distinction `OpenAiClient::probe()` exists to draw: HF's `running` means the
  container is up while `llama-server` still answers `503 Loading model`.
  Gating on the endpoint state alone fails the suite's first request.
- **The failure drill found a real leak — not the one it was designed to find.**
  The drill script itself crashed on a cp1252 encode error while echoing the
  runner's output; that broke the runner's stdout pipe, and **both endpoints
  leaked**. Root cause: `cleanup()` emptied the name list *before* its first
  `print`, that `print` raised `BrokenPipeError`, and the `atexit` re-entry then
  found nothing to do. Two fixes, both about not depending on being able to
  talk: prints inside cleanup go through a `say()` that swallows I/O errors, and
  **a name leaves the list only once its endpoint is proven gone**, so a
  cleanup that dies partway is retryable instead of amnesiac. Verified against a
  stubbed HTTP layer (deletes with a dead stdout; a crash mid-cleanup leaves the
  rest retryable; DELETEs all precede the verifications).
- **The sweeper fails safe towards keeping.** `e2e-*` endpoints older than 90
  minutes are deleted hourly, but an endpoint whose `createdAt` cannot be parsed
  is **kept and reported loudly**: deleting one could kill a run still using it,
  destroying real work for a false red, whereas a leak is already money-bounded
  by scale-to-zero. The 90-minute threshold must stay above the live job's
  45-minute timeout, or the backstop becomes a saboteur.
- **A checked assumption that was wrong.** The sweeper's decision logic was
  exercised against a fabricated listing before spending anything, and that
  caught a genuine bug: the fractional-second truncation in the timestamp parser
  also ate the digits of the timezone offset. The live API emits exactly
  `"2026-07-28T17:01:14.686Z"`, so this was on the main path, not a corner —
  every endpoint would have read as "age unknown" and never been swept.
- **Workflows:** `e2e-live.yml` (`workflow_dispatch` only — R5a: a live run is a
  considered act, ~$1 and ~25 min, and the non-hermetic smokes would flake
  unattended) and `e2e-sweeper.yml` (hourly `cron`, active only once on the
  default branch). Inputs reach the shell through the environment, never
  interpolated into a `run:` script. The job warms the npm cache before the GPU
  exists, since a cold `npx` can outlast the MCP smoke's 120 s readiness
  timeout.
- **No Rust changed in stage 2** — **1486 unit tests green** (the +2 over the
  previous entry are stage 1's), 69 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan` clean. **No CHANGELOG entry**: dev infrastructure with no
  user-visible effect (AGENTS.md §4).
- **Smoke — GO** (2026-07-28, `gemma-4-31B_q4_0-it.gguf` on **nvidia-l40s** x1 +
  `bge-m3-q8_0.gguf` on **nvidia-t4** x1, aws us-east-1, llama.cpp
  `server-cuda`, `authenticated`, ctx 16384): **69 passed, 0 failed** —
  `cargo test -- --ignored --nocapture --test-threads=1`, both endpoints ready
  in **41 s**, suite **929 s**, total **970 s**, ≈ **$0.62**. Of the 69, **41
  actually exercised the endpoints**; 28 skipped for want of local assets or
  other credentials (11 Python sandbox, 12 cloud keys, 4 `MINDFORK_EMBED_URL_ALT`
  — stage 3, 1 managed `MINDFORK_LLAMA_BIN`). Both endpoints deleted and
  verified gone; `list` empty. This is the first fully green remote run — stage
  0's was 67/2, and both failures were fixed on that branch beforehand.
- **Failure drill — GO**: the runner was signalled **58 s into a live suite**;
  the handler deleted and verified both endpoints, exited 130, and a *separate*
  process confirmed none remained. The only difference from a cancelled CI job
  is which signal arrives (SIGBREAK on Windows, SIGINT there) — the handler and
  cleanup path are the same, and SIGBREAK is registered precisely so the drill
  can be run on a dev box.
- **Stage 3 — the second embedder (done).** Four smokes (`embed_guard` ×2,
  `reembed`, `embed_prefix`) guard the embedding-model-change track and need a
  *second, different* model via `MINDFORK_EMBED_URL_ALT`; without it they skipped
  **while reporting ok**, which is the exact failure a gate exists to prevent. A
  third llama.cpp endpoint on a T4 now serves
  `Ralriki/multilingual-e5-large-instruct-GGUF` / `…-q8_0.gguf` — the same
  quantization as the local stand, since the calibration constants were measured
  against that file, and deliberately a model that is **also 1024-d**, because
  the whole point of `same_dimension_model_swap_detected_live` is that no
  dimensionality check can tell the two apart. **No Rust change was needed**:
  stage 1 had already routed those smokes through `live_client`, key variable
  (`MINDFORK_EMBED_KEY_ALT`) included. **On by default** (`--no-alt-embed` opts
  out) against the plan's "optional" — ~$0.13 of a ~$1 run is the wrong thing to
  optimise when the alternative is four memory-critical smokes silently not
  running.
- **Smoke — GO (stage 3)**, and the interesting part is *how* green: the rented
  endpoints **reproduce the LAN stand's measurements to 3–5 decimals**, which is
  the evidence that matters when swapping the infrastructure under
  calibration-sensitive tests. bge-m3 calibrated to **0.41317 / 0.81843**
  against the reference constants 0.4128 / 0.8176; e5 to **0.78967 / 0.94557**
  against the journal's earlier live figure of 0.78968 / 0.94561 — identical to
  four decimals — mapping 0.72 → 0.9080 and 0.85 → 0.9580 exactly as designed;
  the prefix margins came out `e5 0.1223 → 0.1791` and `bge 0.4417 → 0.3330`
  against 0.1213 → 0.1789 and 0.4406 → 0.3317 measured locally. **5 passed, 0
  failed** (the 4 model-change smokes + the embedding readiness probe), ready in
  108 s, suite 78 s, total 187 s, ≈ $0.15; all three endpoints deleted and
  verified.
- **Still deliberately not done**: a *scheduled* live run; the managed-server
  smoke, which needs a child process of our own and so cannot run remotely at
  all; and the cloud-provider smokes, which need their own keys.
- **Merged in on the way**: `refactor/live-test-log-english` (the live-smoke log
  translation and the print-macro lint that closes the gap by position rather
  than by discipline). Not scope creep — the branches collide by construction:
  both edit `orchestrator/tests/live.rs`, and the stricter `cyrillic_scan.py`
  flagged 47 lines here without the translation, so CI's lint would have gone
  red whichever side landed first.

### Post-M9: live-smoke diagnostic log in English (done)
- **The developer-facing log of the live smokes was half-Russian** — 31 lines of
  `eprintln!` labels across `orchestrator/tests/live.rs` (29) and `tests/mcp.rs` (2)
  ("session 1: tools=…", "self-notes (observations) in DB: …", "gate showed a similar
  observation: …" were all Russian). Now English, matching the convention flipped by
  the english-source migration — and the precedent set there for provisioning progress:
  "it is a developer-facing test log". Branch `refactor/live-test-log-english`.
- **Why it survived the migration**: `tools/cyrillic_scan.py` allowlists test files
  **wholesale** (`path.endswith("tests.rs") or "/tests/" in path`) — a deliberate
  allowance, since these files legitimately hold Cyrillic fixture data and `ru`-locale
  assertions, and the scanner cannot tell a label from a fixture. So the gate was never
  going to catch it; it only became visible once the live suite started running in CI.
- **The scope line is what matters here** — only label text inside print macros moved.
  Untouched: the prompts sent to the model, the `ru`-locale substrings the gate
  assertions match (the `r.contains(…)` checks in `self_model_gate_e2e_live`,
  `summary_gate_e2e_live`, `trait_gate_e2e_live`,
  `self_consolidation_overview_e2e_live` and `recall_includes_self_e2e_live`),
  note/document fixture bodies, the A2 calibration probe pairs, and the TTS
  config/prompt strings. Translating any of those would have quietly stopped the tests
  testing what they test.
- **The one line that named a Russian value in its label** — how many notes cite the
  RAG source — was **not** solved with an opt-out marker but by binding that (Russian)
  source name once to a `const SOURCE` and interpolating it (`notes citing
  {SOURCE:?}`). That deduplicates a literal that had been repeated three times in code
  positions (two DB lookups + the log, where a typo in one would have failed
  confusingly), keeps the log naming the actual source, and leaves the **label** pure
  English. Values are data; labels are prose — interpolation is what separates them,
  and it is now the documented escape hatch.
- **A mislabel fixed in the same log** (the A2 calibration smoke, spotted while
  translating): both loops printed `MATCH?`, but the second is the *non*-match loop —
  so the log was already wrong in English. Now `MATCH?`/`NON-MATCH?`, padded to a
  common width, since the point of that smoke is eyeballing the two groups' cosines to
  place a threshold between them, and misreading which group a row belongs to is
  exactly the error it invites.
- **The gap is now closed by the gate, not by discipline** (`tools/cyrillic_scan.py`):
  test files stay allowlisted wholesale — the scanner cannot tell a fixture from a
  label **by file** — but it now can **by position**. A new `print_fmt_spans` tracks
  the format string of `print!`/`println!`/`eprint!`/`eprintln!` across lines (the
  string routinely opens on the `eprintln!(` line and carries its text on
  `\`-continuation lines), and Cyrillic inside that span translates even in a test.
  Deliberately narrow: **only the first literal**, so a value argument like
  `eprintln!("gate: {}", r.contains("<ru string>"))` is untouched; and
  **`assert!`/`panic!` are excluded**, because their *condition* sits in the same macro
  call as the message and flagging them would hit precisely the ru-locale assertion
  data that must stay. `write!`/`writeln!` too — in tests they usually build an
  expected-value buffer.
- **Mutation-tested in both directions** (a throwaway probe file, since the rule is
  cross-line state that a single-line reading can't confirm): it flags a single-line
  Russian label, a label on a **continuation line**, and one whose format string opens
  on the line *after* the macro; it does not flag ru-locale assertion data, fixture
  prompts, a Cyrillic literal in a value argument, an interpolated value, or a line
  carrying the `cyrillic-ok` opt-out. Repo-wide the rule has a **clean baseline** — a
  survey before writing it found exactly one candidate line, the one now interpolated.
- **No live run needed** (AGENTS.md §3): these are log strings and a lint — no behavior
  change, no engine/memory/tool path touched, and the changed lines only execute under
  `--ignored`. `--all-targets` compiles the ignored tests, so the `const`/interpolation
  change is still compile-verified. **1484 unit tests green** (count unchanged —
  string-only), 69 `#[ignore]`, clippy `-D warnings`/fmt/`cyrillic_scan` clean. No
  CHANGELOG entry (§4: purely internal tests/tooling). Convention recorded in
  **AGENTS.md §3**.

### Post-M9: what the first real CI run of the remote gate found (done)
- The gate's first `workflow_dispatch` on GitHub (run 30396557877) is the run
  that mattered: the pipeline worked end to end — build → three endpoints →
  health gating → suite → cleanup, ~24 min inside a 45-min timeout, **62
  passed** — and everything it got wrong was invisible from a developer machine.
  Branch `fix/e2e-gate-ci-findings`.
- **A false `CLEANUP FAILED`, and it is the serious one.** The DELETE returned
  200 and the verification GET **~400 ms** later still saw the endpoint: HF
  acknowledges the delete and the endpoint disappears a moment afterwards. Only
  the *last* endpoint hits it — cleanup sends every DELETE before verifying any
  (the ~7.5 s SIGKILL window), so the earlier ones get incidental delay for free.
  Two consequences, the second worse than the first: the loudest signal in the
  system cried wolf over an endpoint it had genuinely deleted, and **exit 3
  masked the four real test failures**. The fix rests on a distinction worth
  keeping: **the DELETE is the action, the GET is only the proof**, so only the
  proof may wait — `verify_gone` now polls for ~10 s, which is safe on every path
  precisely because the meter is already stopped. A real leak still exits 3
  (pinned by a test).
- **The alternate embedder scaled to zero mid-suite** → the smoke that woke it
  got a `503`. Systematic, not a flake: `embed_guard` uses it early and
  `embed_prefix` some twenty minutes later, past the 15-minute idle window. The
  local stage-3 run could not have caught this — `--filter embed` packed all four
  smokes into 78 s. The obvious fix (widen the window) was the wrong one:
  **that window *is* the leak ceiling**, the thing that bounds a crashed run and
  the reason this platform beat a rented pod. One knob was doing two jobs. A
  keep-alive daemon thread now issues a real inference request every 5 minutes
  while the suite runs, keeping `lastUsedAt` fresh and leaving the guarantee
  intact (user's decision, 2026-07-29); pings are best-effort and can never fail
  the run.
- **Two smokes cannot run on a GitHub runner at all**, and were failing for
  environment facts rather than regressions: `plays_generated_tone_live` needs a
  sound card (ALSA finds none on a headless runner), and
  `live_search_returns_results` needs an IP that search engines do not throttle —
  a datacenter one is throttled far harder than a home one. Both now **skip** on
  the condition, as the sandbox and cloud-key smokes already do; a gate that is
  permanently red for an environment fact stops being read. The web one matches
  the **bundle key** rather than the prose, so it survives the locale, and leans
  on a distinction the tool already drew between "throttled" and "broken".
- **Left alone**: `simple_generation` returned an empty response once. The same
  model and stack passed it forty minutes earlier locally, so it is a flake until
  it recurs — worth naming rather than silently hardening around.
- **Smoke — GO, in the environment that produced the failures** (run
  30399806549, a second dispatch on the fix branch — three of the four are
  invisible anywhere else): **66 passed, 0 failed**, suite 1120 s, endpoints
  ready in 257 s. Each fix left its own evidence: `keepalive: 3 round(s) of
  pings` with the alternate embedder never leaving `running`, so
  `conventions_behave_as_measured_live` passed; `skip: no audio device
  available`; `skip: every search provider is throttling this IP`; all three
  deletes verified `gone` and exit 0. `simple_generation` passed, which is what
  makes calling it a flake honest rather than convenient.
- Gates green: **1486 unit tests**, 69 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan` clean. No CHANGELOG entry — dev infrastructure and tests
  (AGENTS.md §4).

### Post-M9: one Actions cache per job instead of one per branch (done)

- **Found while reading the logs of the SonarQube PR**, not by looking for it:
  the repository's Actions cache stood at **10.37 GB in 21 caches against a
  10 GB cap**, i.e. GitHub was already evicting by age. The listing showed the
  cause — five and six near-identical copies of the same key
  (`v0-rust-test-Windows_NT-x64-2afb1257-…`). A cache belongs to **the branch
  that wrote it**, so with `save-if` at its default every PR branch stores its
  own copy of the same build. Branch `ci/cache-save-on-main`.
- **Why it costs minutes rather than just space**: eviction is by age and
  repository-wide, so a stream of per-branch copies pushes out the caches that
  every run depends on, and the next `lint`/`test`/`sonar` builds from scratch.
  That is the same currency the trimmed matrix and the docs-only skip were
  bought with.
- **`save-if: ${{ github.ref == 'refs/heads/main' }}`** on the three `ci.yml`
  jobs: one copy per job, written by the push-to-`main` run, and a pull request
  still *restores* it — GitHub lets a branch read its base branch's caches. Per
  PR this drops what gets written from ~1.9 GB (lint 317 MB + Linux test 515 MB
  + sonar 634 MB + Windows test 445 MB) to just the Windows one.
- **Windows is the deliberate exception** (`|| runner.os == 'Windows'`), and
  getting it wrong would have been worse than the bug: the `main` matrix is
  Linux-only *by design* (the minutes work — `pull_request` already runs against
  the merge result, and Windows bills at 2x), so nothing would ever write a
  Windows cache and **every** PR would rebuild it from scratch on the expensive
  runner. Seeding it by adding Windows to the `main` matrix would cost ~16
  billable minutes per merge — precisely what was removed.
- **Scoped to `ci.yml`**: `packaging.yml`/`release.yml`/`e2e-live.yml` also use
  the action, but run on a tag, a dispatch, or a `packaging/**` PR, so they are
  not what churns — and two of them are rare *and* expensive, where a cold build
  hurts most.
- **Along the way**: `sonar.python.version=3.10, 3.11, 3.12` in
  `sonar-project.properties` — the only WARN the scan emits is the Python
  analyzer saying it assumes "all of Python 3" for `tools/*.py`. The list is what
  actually runs them (3.10 on the development machine, 3.12 on the ubuntu-24.04
  runner), not a guess. It rides this PR because that one already pays for a full
  test run and is the same CI plumbing; a docs-only PR would not have carried it,
  since `sonar-project.properties` is deliberately outside the docs allowlist.
- **Verification had to wait for the merge** — the property is "a PR branch stops
  writing Linux caches", which cannot be observed while the change is still on a
  branch. **Confirmed the same day** (2026-08-05), and earlier than expected,
  because a stacked PR already carried the rule: `gh cache list` by ref shows
  `refs/pull/259/merge` and `refs/pull/260/merge` holding **only** the Windows
  test cache, while `refs/pull/258/merge` — from before the change — still has a
  `sonar` copy, and the Linux trio (`lint` 317 MB, `sonar` 634 MB, `test-Linux`
  515 MB) now exists once, under `refs/heads/main`. Usage went **10.37 GB / 21
  caches → 9.65 GB / 19** and keeps falling as older per-branch copies age out.
  The YAML parses and all three `save-if` expressions render as intended; **1833
  unit tests** unchanged (no Rust code touched); no live run required (AGENTS.md
  §3) and no CHANGELOG entry — dev infrastructure with no user-visible effect (§4).
- **A property of the docs-only classifier, learned the same day**: it reads the
  **whole PR file list**, not the last push. Merging a CI branch into a docs PR
  therefore makes that PR non-docs-only, and it correctly runs the full matrix —
  which is what happened when this stack was merged child-first.

### Post-M9: cutting the Windows CI job from 19 minutes (done)

- **Asked directly**: CI was taking up to 20 minutes, most of it Windows tests —
  and whether to move to `cargo-nextest`. Branch `ci/windows-speedup`. A simple
  task by AGENTS.md §1 (CI configuration plus a test-only fixture change, no
  cross-layer contract), so no design doc; the one genuine fork — billable
  minutes versus wall clock — was put to the user instead (**decided
  2026-08-05**, warm the cache on `main`).
- **The Windows job was the entire CI wall clock.** Everything else finishes
  inside 4 minutes, so 19 minutes *was* the Windows job. Measured on run
  31016421114 rather than estimated: **7m31s cold compile + 9m09s test run +
  1m51s cache save**.
- **The cache was never warm, and the cause was precise.** The `rust-cache` step
  completed in **4 seconds** — a miss, not a restore. The `main` matrix was
  Linux-only, so a Windows cache was never written to a ref a pull request can
  read: GitHub scopes a cache to the branch that wrote it and only lets a branch
  read its **base**. So every PR paid a full cold build and then spent 1m51s
  saving 445 MB to its own `refs/pull/N/merge`, which nothing could ever restore
  and which dies with the PR — the cache list showed eight such copies. Checked
  the obvious escape hatch too: a *second* run on the same branch was also cold.
  Now `main` builds Windows without running the suite (it already passed on the
  PR; building is what fills the cache), **kept in the same job** because
  rust-cache embeds the job id in the key — visible in the key names themselves
  (`v0-rust-test-…`, `v0-rust-lint-…`, `v0-rust-sonar-…`). A separate warming job
  would have silently written a key the test job could never restore, i.e.
  warmed nothing while looking correct.
- **~800 fsyncs in two seeding fixtures.** `fragmented_db` and backup's
  `seed_fragmented_db` inserted 200 rows through `rag_insert`, which issues two
  statements in autocommit — and `delete_matching` loops the same way, so
  batching only the inserts would have fixed half of it. Now one transaction per
  phase, and deliberately **two** phases: the file has to grow and only *then*
  have pages freed, or no freelist is left behind and the tests stop testing
  anything. Assertions untouched and verified to still hold with margin — 48% of
  the file is free pages before the vacuum, and the vec0 index still joins by
  rowid after it. `Db::batch` is `#[cfg(test)]`, so it does not exist in a
  non-test build. Locally at the runner's four threads: the compaction tests
  **19.35s → 0.49s**, the full suite **68.67s → 45.36s**.
- **Measured result**, still with a cold cache since `main` had not yet saved
  one: job **19m00s → 15m00s / 16m22s / 15m29s** over three runs, test run
  **549.1s → 359.1s / 469.0s / 376.5s**, cache save **1m51s → 2s**. The third
  run is the one with the Defender step already removed, and it lands between
  the other two — confirming the removal cost nothing, as
  `RealTimeProtectionEnabled = False` predicts. The remaining ~6 minutes of cold
  compile go on the *next* pull request, once this merge leaves a warm Windows
  cache behind.
- **Confirmed after the merge** (2026-08-05): the warming run left
  `v0-rust-test-Windows_NT-x64-2afb1257-dc2e291a`, 445 MB, on
  `refs/heads/main` — the **same key** the pull-request job looks for, which was
  the whole point. It cost 9m31s of build plus 1m06s to save, i.e. **~19
  billable minutes** per merge rather than the ~15 estimated beforehand; the
  estimate in the workflow header was corrected to the measured figure.
- **The warm pull request, measured** (run 31033936114 — this very docs PR,
  which touches `.github/workflows/ci.yml` and is therefore deliberately outside
  the docs-only allowlist, so it ran the full matrix and served as the
  measurement without anyone having to manufacture a throwaway PR). The Windows
  job went **19m00s → 9m11s**, and the breakdown is where the shape of it shows:
  cache restore 4s (a miss) → **32s** (a real 445 MB restore), compile **7m31s →
  1m45s**, cache save 1m51s → 1s, test run 549.1s → 386.1s. The compile figure
  is the one that matters — it is exactly the predicted behaviour, dependencies
  coming from the cache and only our own crate rebuilding, which is also what
  the Linux `lint` job had been demonstrating on every pull request all along.
  **The compile half of the win is structural and reproducible; see the next
  entry for why the total is not.**
- **The second warm run corrected that headline, and it is worth keeping the
  correction rather than the claim.** Run 31034769688, the very next push to the
  same branch, came in at **18m26s** — the cache behaved exactly as designed
  (48s restore, compile **1m36s**, confirming the structural fix twice over),
  but the **test phase took 926.8s against 386.1s** on identical code. Two
  pieces of evidence in that same run rule out "a uniformly slow machine": the
  Linux job ran the suite in its usual **44.6s**, and the Windows *compile* in
  the very same job was fast. So it is the Windows test phase specifically.
  Collected figures for it, post-fixture-fix: **359.1 / 469.0 / 376.5 / 386.1 /
  926.8s** — four clustered around ~390s and one 2.4x outlier. The honest
  summary is therefore: compile reliably drops ~7m31s → ~1m40s, the cache save
  reliably drops 1m51s → ~1s, and the total lands anywhere between **~9 and ~18
  minutes** depending on how the test phase happens to run. The earlier "~9
  minutes" was one lucky sample stated as a result.
- **The lead was chased and settled: it is disk I/O, not a timeout-sensitive
  test.** A throwaway workflow on its own branch (`push`-triggered, so it needed
  no pull request and could not touch `ci.yml`) ran the suite once under nextest
  purely for its per-test timings — the reason nextest was borrowed rather than
  adopted, since stable libtest has no `--report-time`. Run 31043133962 (deleted
  on 2026-08-21 with its orphaned workflow — see the "a ceiling on every job"
  entry; its `nextest.log` artifact was downloaded first), a
  *normal* instance (438.2s wall against 52.3s local, the usual ~8x), joined
  against local per-test times for all 1833 tests:
  - **The timeout hypothesis is dead.** The genuinely timeout-bound tests are
    **1.0x** — `embed_external_url_is_available` 2.068s on CI against 2.065s
    locally, `wait_until_ready_bails_on_early_exit` 2.074s against 2.068s. A
    fixed 2s timeout is a wall-clock constant and does not stretch on a slow
    machine, so those tests cost the same everywhere and cannot produce a tail.
  - **The slowdown is broad but *not* uniform, and it tracks I/O.** Median
    per-test ratio **3.9x** (p10 2.2, p90 6.0), while the worst offenders run
    **8–19x**: `consolidation_overview_uses_the_calibrated_threshold` 18.75s
    against 1.34s, `note_cite_source_links_and_recall_shows_it` 14.52s against
    0.90s, and so on — every one of them a notes/rag/search test that goes
    through `ctx_with_storage`, which builds a **tempdir plus a file-backed
    SQLite** (`Storage::open(Paths::with_root(…))`). CPU-bound tests sit at the
    3.9x median; disk-bound ones are penalised several times over.
  - **Parallel efficiency corroborates it**: the per-test times sum to 876.1s
    against a 438.2s wall, i.e. only **2.0x** from four cores, where locally the
    same suite gets **4.4x** (231.3s over 52.3s). Losing more than half the
    parallelism is the signature of contention on one shared resource — four
    concurrent fsync-heavy tests serialising on the disk — not of a slow CPU.
  - **Shape**: a long flat tail rather than a few fat tests — the top 10 are
    12.6% of the total and it takes **100 tests to reach 47%**. So there is no
    single test to fix; the tail is the aggregate.
- **Groundwork that follows from it** — **done**, see the next entry:
  `ctx_with_storage` handed every tool test a file-backed SQLite that almost
  none of them need.
- **A hypothesis of mine that the measurement killed — twice over.** I
  attributed the runner being ~8x slower than a local Windows box at the same
  four-thread parallelism (37s local vs 549s) mostly to Defender scanning every
  file rustc writes, and wrote that into the workflow as the exclusion step's
  rationale. First the arithmetic undercut it: the test run improved 34.6% while
  the fixture fix alone had predicted 33.9% locally, leaving nothing for
  Defender to explain. Then the direct check settled it — the step was made to
  log `Get-MpComputerStatus`, and the runner answered
  **`RealTimeProtectionEnabled = False`**. Defender is already off on the image,
  so excluding paths from a scanner that is not running buys nothing; the step
  was removed and the comment now warns against re-adding it without checking
  that flag. The residual gap is the runner's CPU and disk.
- **Runner variance is large enough to matter when reading these numbers.**
  Three post-fix runs gave test runs of 359.1s, 469.0s and 376.5s — a 30%
  spread, with the middle one an outlier. So the honest attribution is that the
  controlled local measurement (68.67s → 45.36s at four threads) is the
  trustworthy one, and single-run CI comparisons here should not be read to two
  significant figures. Worth knowing before anyone tunes this workflow against
  one green run.
- **cargo-nextest — evaluated and rejected, measured rather than reasoned.**
  Slower here at both parallelism levels: **46.3s vs 37.4s** at full parallelism
  and **52.3s vs 45.4s** at the runner's four threads. The reason is structural:
  this is a single binary crate whose 1833 tests live in one executable, and
  nextest runs each test in its own process, which Windows charges for. It also
  does nothing about compilation, which was the larger half of the job. Its one
  attractive feature here, `--partition` sharding, multiplies the compile cost
  across shards — exactly what the cache warming just bought back. It did earn
  its keep once, though: its per-test timings are what found the five slow tests,
  since `--report-time` needs nightly on stable libtest.
- **A bug caught by validating the YAML rather than by eye**: the matrix was
  first written `os: '["ubuntu-latest","windows-latest"]'`, which GitHub expands
  only inside a `${{ }}` expression — as a plain string it would have produced a
  single matrix entry with that literal name.
- **1833 unit tests green** (count unchanged — a fixture optimization), 76
  `#[ignore]`, clippy `-D warnings`/fmt/`cyrillic_scan`/`link_check` clean. **No
  live run required** (AGENTS.md §3): CI configuration and a `#[cfg(test)]`
  fixture — no engine, memory, tool or provider path is touched. No CHANGELOG
  entry — dev infrastructure with no user-visible effect (§4).

### Post-M9: tool tests run against in-memory storage (done)

- **The follow-up the CI diagnostic pointed at**, asked for as its own PR
  (branch `refactor/tool-tests-in-memory-storage`). The nextest probe had shown
  that the Windows runner's penalty is **disk**, not CPU: a 3.9x median per-test
  ratio against local, but **8–19x** for every one of the worst offenders — all
  of them notes/rag/search tests reaching storage through the tools testkit,
  which built a tempdir plus a **file-backed** SQLite. Almost none of them need
  a file.
- **The change is three lines of substance.** `Db::open_in_memory` and
  `CacheDb::open_in_memory` already existed; the facade was the only gap, so
  `Storage::open_in_memory(paths)` joins them and keeps `JsonStore` on the real
  `paths` — chats/profiles/config behave exactly as before, only `data.db` and
  `cache.db` stop being files. The two testkit constructors
  (`ctx_with_storage_lang`, `ctx_with_backends`) and one test that shares a
  single `Arc<Storage>` between two profiles now call it.
- **No call site changed.** Both helpers keep returning the `TempDir` — the JSON
  half still needs a root, and callers keep it alive — so all ~126 uses across
  16 files are untouched. Checked rather than assumed that nothing depended on
  the files: only two tests bind the directory handle at all, and both merely
  pass it through; no tool test references `data.db`/`cache.db` or reopens
  storage.
- **Measured, locally at the runner's four threads**: full suite **40.68s →
  24.09s** (−41%), and at full parallelism **37.4s → 16.41s** (−56%). Per-test,
  the sum over `features::tools::*` goes **103.3s → 16.4s (−84%)**, and the
  individual tests CI measured worst collapse from ~1s to **0.03s** —
  `consolidation_overview_uses_the_calibrated_threshold` (18.75s on CI) 1.34s →
  0.03s, `note_cite_source_links_and_recall_shows_it` (14.52s on CI) 0.90s →
  0.03s. Those are exactly the tests the runner's disk was punishing 8–19x, so
  the CI effect should be larger than the local one.
- **Measured on CI, and it closed the diagnosis** (run 31045675223): the Windows
  job went **9m11s → 5m59s** and its test phase **386.1s → 189.9s (−51%)**,
  against the original cold-cache **19m00s / 549.1s**. Two details make this
  more than a speedup. The CI gain (−51%) **exceeded the local one** (−41%),
  which is what the disk hypothesis predicted, since the runner charges more for
  exactly the I/O that was removed. And in the same run **Linux barely moved** —
  38.7s against 41.0s before — because a Linux runner was never paying that
  penalty. A change that helps one OS 2x and the other not at all is the
  signature of the cause being the disk, not the code, so this run is both the
  fix and the confirmation of the earlier diagnosis.
- **Where CI now stands overall**: from ~19–20 minutes at the start of this work
  to **~6**, via three independent fixes — the warm Windows cache (compile 7m31s
  → ~1m45s), the fsync fix in the seeding fixtures, and this one. The 927s tail
  observed earlier should also shrink, since it was the disk-bound tests that
  were most exposed to a slow instance, but that is a claim about variance and
  needs more than one run to assert.
- **Two guards, because the win is invisible to every other test.** Switching
  the testkit back to `Storage::open` would hand all the fsyncs back and nothing
  would fail. So `tool_context_storage_touches_no_disk` (`features::tools`)
  writes a real note through the testkit's storage and asserts neither database
  file appears — **mutation-tested**: reverting the testkit fails it with the
  message naming the cause — and `in_memory_storage_works_but_writes_no_database_files`
  (`shared::storage`) pins the facade itself, both that the SQLite halves are
  real (schema applied, sqlite-vec registered, note and vector round-trip) and
  that no file is created. The first test's doc comment originally claimed the
  second one's coverage; corrected, since a test cannot see which constructor
  its caller picked.
- **Deliberately unchanged**: backup, migration and compaction tests keep
  `Storage::open` — they assert on the files themselves, and an in-memory
  database dies with its connection. The orchestrator fixtures also keep it:
  they genuinely exercise persistence (`flush_saves`, restart scenarios, the
  search-cache reconciliation that reads chat files), and two of the CI-worst
  tests are theirs, so that is a separate question rather than an oversight.
- **1835 unit tests green** (+2 guards), 76 `#[ignore]`, clippy
  `-D warnings`/fmt/`cyrillic_scan`/`link_check` clean. **No live run required**
  (AGENTS.md §3): a test-only storage path — `Storage::open_in_memory` is
  `#[cfg(test)]` and does not exist in a non-test build, and no engine, memory,
  tool or provider behaviour changes. No CHANGELOG entry — internal tests
  (§4).

### Post-M9: orchestrator fixtures — two convertible, the rest not (done)

- **Asked as a follow-up to the tool-test change**: with `features::tools::*`
  moved off disk, `app::orchestrator::*` became the dominant remaining cost —
  **384.5s of the 876.1s** CI per-test sum in the nextest probe, against tools'
  419.1s. The question was whether the same trick applies.
- **Mostly it does not, and finding out *why* is the useful part.** The
  orchestrator fixtures split three ways:
  - `spawn_orch_at` — **two-phase** tests that restart the app on one data root.
    An in-memory database dies with its connection, so phase two would start
    from an empty `cache.db` and exercise the index *rebuild* path instead of
    the *restore* one: the test keeps passing while covering something else.
  - `spawn_orch_cfg`/`spawn_orch` — single-phase, so they *look* convertible.
    They are not: roughly thirty tests built on them reopen storage afterwards
    (`let reopened = Storage::open(Paths::with_root(&root))`) to assert what
    actually reached disk. That idiom is how this suite checks persistence at
    all.
  - `bare_orch_rx` and `orchestrator::rag::test_deps` — no test on either
    reopens storage, verified by scanning every test file rather than assumed.
    **Converted.**
- **The measurement that settled it, and the near-miss worth recording.**
  Converting `spawn_orch_cfg` failed **6 tests** outright — and, far more
  interesting, **2 more kept passing for the wrong reason**:
  `removing_an_attachment_drops_its_index` and `an_inline_file_is_not_indexed`
  assert an *absence*, and against an always-empty reopened store they pass
  whether or not the code works. A green suite would have hidden that, which is
  exactly why the conversion was reverted rather than patched test-by-test: the
  hazard is not the six that shout, it is the two that do not. The reasoning
  sits in `spawn_orch_cfg`'s doc comment so the next person does not rediscover
  it by breaking something.
- **Measured** (locally, four threads, per-test sums): `app::orchestrator::*`
  **78.9s → 54.0s (−32%)**, whole-suite sum **140.2s → 113.4s (−19%)** on top of
  the tool-test change. The two heaviest converted tests —
  `reflection::reflect_failures_alert_once_then_reset` (7.80s on CI) and
  `rag::index_source_reports_chunk_progress_in_subbatches` (9.07s on CI) — both
  drop to **0.01s**. Cumulatively with the previous entry the per-test sum goes
  231.3s → 113.4s (−51%).
- **Confirmed on CI, and it closes the whole CI track.** The Windows test phase
  measured **258.2s** on the tool-test PR's run and **129.2s** on this one — the
  two safe fixtures halved it again, because they were exactly where the
  runner's disk charged most. End to end the Windows job went **19m00s →
  4m56s**, and its test phase **549.1s → 129.2s** (4.3x). Post-merge `main` is
  green in under five minutes, with its Windows job at 2m42s since it only
  builds.
- **A cache detail worth knowing** (it looks like a bug and is not): the Windows
  cache on `main` keeps its original timestamp and is *not* re-saved after these
  merges. Its key is a fingerprint of the **dependencies**, which source-only
  changes do not touch, and GitHub cache keys are immutable — so rust-cache
  correctly skips saving and the existing entry keeps serving. It only rotates
  when `Cargo.lock` or the toolchain moves.
- **Where the CI work ended up overall**: ~19–20 minutes → ~5, from four
  independent fixes — the warm Windows cache (compile 7m31s → ~1m45s), the
  ~800-fsync seeding fixtures, in-memory storage for the tool tests, and the two
  safe orchestrator fixtures — plus the removed useless cache save. The runner's
  variance (359 / 469 / 376 / 386 / 927s on identical code, back when the base
  was 4x higher) has not gone away; the base is simply much lower now, and
  whether the tail shrank proportionally needs several more runs to claim.
- **1835 unit tests green**, 76 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean. **No live run required** (AGENTS.md §3):
  test fixtures only; `Storage::open_in_memory` is `#[cfg(test)]`. No CHANGELOG
  entry — internal tests (§4).

### Post-M9: a second chat model on the live gate — Qwen 3.6 27B (stages 1–2, done)
- **Trigger**: the live gate ran on exactly one chat model, `gemma-4-31B` q4_0,
  so everything it asserted about a model was asserted about *that* model. Plan
  and forks: [docs/history/e2e-second-chat-model.md](../history/e2e-second-chat-model.md).
- **The product needed no change.** First local run against
  `Qwen3.6-27B-Q4_K_M` + `mmproj-Qwen3.6-27B-Q8_0` (`ggml-org/Qwen3.6-27B-GGUF`,
  `-c 16384 --jinja`) and `bge-m3-Q8_0`: **95 passed, 2 failed** of 97, and all
  44 orchestrator smokes were green from the first attempt — memory, self-model,
  notes, attachments, compaction, MCP, images, retry. The app runs on Qwen 3.6 as
  it stands. Both failures were in the low-level client smoke set, and both were
  one thing: a token ceiling sized for how much Gemma thinks.
- **What the new model actually exposed** — three Gemma-shaped assumptions:
  `simple_generation` spent all 64 tokens on `reasoning_content` (thinking on
  "Reply with exactly: pong" costs 357–949 characters, so the ceiling went to
  1024 with thinking left on); `control_tools_are_callable` does not converge on
  *any* ceiling (1024: 0/3 runs called the tool, 2048: 2/3, 4096: 3/4, one run
  burning the whole 4096 on thinking over 129 s), because its prompt is
  open-ended; and `tool_call_is_emitted_and_parsed` was **already flaky before
  any edit** — the model emits the correct call and then repeats it, up to 15
  times, until `max_tokens` cuts it off and the finish reason arrives as `Length`.
- **Two options died on measurement, which is why they are written down.** A
  bigger ceiling does not fix an open-ended prompt for a reasoning model — it
  buys a coin flip whose red side costs 2+ minutes of billed GPU. And temperature
  is *not* the lever for the repetition: matching the orchestrator's 0.1 made it
  **worse** (5/20 failures vs 2/11 at the server default), against 0/20 with
  thinking muted. The repetition rides on the thinking loop.
- **Muting costs no coverage**, which is the only reason it is acceptable: tool
  calls *with* thinking on are exercised by the orchestrator smokes, on the real
  app path with tool results fed back and `thinking` at the server's default —
  the stronger test, green on both families. Each decision, with its numbers and
  its rejected alternative, lives in the smoke's own doc comment.
- **The gate was blind, and would have gone red for an unrelated reason.** Three
  smokes require a projector and **fail loudly rather than skip** against a
  text-only server, deliberately (lessons §9) — while `chat_payload` omitted
  `mmprojModelPath`, just as deliberately, in a decision written *before* the
  images track existed. Nothing had reconciled the two. `mmprojModelPath` is now
  sent; both repositories ship the file (`gemma-4-31B-it-mmproj.gguf` 1.20 GB,
  `mmproj-Qwen3.6-27B-Q8_0.gguf` 0.63 GB) and both fit an L40S at `ctxSize 16384`.
- **A model is one decision, not three flags.** `CHAT_MODELS` holds each family
  as a `(tag, repo, gguf, mmproj)` record and `--chat-model` picks one, so nobody
  can compose a repository/file pair that does not exist and discover it twenty
  minutes into a deploy; `--gguf`/`--mmproj` remain per-file overrides. The tag
  goes into the endpoint name (`e2e-chat-qwen-<run-id>`) so a listing, the
  sweeper's log and an orphan hunt all say which model is being held.
- **One dispatch, one model** (workflow input `model`, default `gemma-4-31b`).
  Both families in one job would run the suite twice — ~50 min against a
  45-minute `timeout-minutes` that cannot rise without crowding the sweeper's
  90-minute threshold, which is the gap that stops the sweeper deleting a live
  run's endpoints. Gemma stays the default: the memory thresholds are calibrated
  against that stack, and Qwen's repetition is currently *muted rather than
  understood*.
- **After the fix: 97 passed, 0 failed**, 1303 s (from 1460 s — the muted
  thinking gave back ~2.5 minutes). **2282 unit tests green**, 97 `#[ignore]`;
  clippy `-D warnings`/fmt/`cyrillic_scan`/`link_check`/`doc_index_check` clean.
  **Live run — GO** on **both** stands: `Qwen3.6-27B-Q4_K_M` + `bge-m3-Q8_0`
  (full suite 97/97) and `gemma-4-31B_q4_0-it` with its projector (the client
  smoke set, 5 runs, 8/8 each — the edits cost Gemma nothing, which is what
  "model-agnostic" has to mean). The three vision smokes were checked rather than
  assumed on both models, and the control arm earned its keep on Gemma: asked
  about a fixture it could not see, the blind model answered "dark purple" with
  confidence while the seeing one said green. No CHANGELOG entry — dev
  infrastructure, no user-visible effect (AGENTS.md §4).
- **One CI dispatch per model, both endpoints sets deleted and verified**: Gemma
  ([31907378154](https://github.com/vshylov/mindfork-rs/actions/runs/31907378154))
  93 passed / 1 failed, ready 473 s + suite 1362 s; Qwen
  ([31909712156](https://github.com/vshylov/mindfork-rs/actions/runs/31909712156))
  **94 passed / 0 failed**, ready 303 s + suite 1696 s. The three vision smokes
  ran and were green on both — before this change they could not have passed at
  all, the endpoint having no projector and those smokes failing rather than
  skipping. Both runs fit `timeout-minutes: 45`, but at 31–33 minutes the
  headroom is thinner than the July figures implied; worth knowing before
  anything else joins the suite.
- **The one red was not ours, and the diagnostics said so immediately.**
  `rewrite_tool_e2e_live` (untouched by this branch) reported
  `saw_rewrite=false, deleted=0` with the assistant text
  `"2+2=5\n<call:rewrite_current_message/>\n2+2=4"` — the model *wrote the call
  as prose*, in a syntax no protocol here defines, so no call happened and no
  archive followed. Tool calling was fine elsewhere in the same run, which also
  clears the rolling `server-cuda` image of drift. Measured afterwards on the
  local Gemma stand, the test's historical home: **1 failure in 8**, identical in
  shape; green on Qwen. Left unpatched deliberately — the two smokes this track
  did change were changed because measurement said what to change them *to*, and
  no such measurement exists here. The structural half is worth carrying forward
  though: that test was written as a **manual** probe ("the model is unstable —
  run manually"), while the gate sweeps up every `#[ignore]` without distinction,
  and a $1-per-run gate cannot carry compliance probes that flake one run in
  eight.

### Post-M9: the rewrite probe's flake — two models, two causes (done)
- **The item the previous entry left open**, and it closed in a shape neither the
  roadmap item nor the plan expected. Both assumed a *split*: a deterministic
  mechanism test for the gate, the model-compliance probe kept manual, plus
  whatever machinery excluding it would need. Neither half was necessary.
- **The mechanism already had strictly stronger coverage.**
  `rewrite_tool_discards_partial_and_saves_it` drives the whole path against a
  `MockBackend` and asserts the exact history, the discarded text *and* its tool
  call, where the live probe asserted only "a rewrite happened and the archive is
  non-empty". So the live probe was never the mechanism's guard — it answers the
  one question a mock cannot: does a real model reach for the tool.
- **The flake was in the test's own wording.** It asked the model to "demonstrate
  `rewrite_current_message` strictly by steps, skipping none: step 1 write X,
  step 2 (MANDATORY) call the tool, step 3 write Y" — an invitation to narrate
  the sequence, which is exactly what it got back:
  `"2+2=5
<call:rewrite_current_message/>
2+2=4"`, the call written as prose.
  Reworded as a *situation the tool answers* ("your draft is no good — call the
  tool and write it again"): **1 failure in 8 → 0 in 30** on Gemma.
- **And the second family flaked for a different reason, which is the part worth
  carrying forward.** With the prompt fixed, Qwen 3.6 still failed 1 in 20 — not
  by narrating but by returning **nothing**: no tool call, empty text, the whole
  turn spent in `reasoning_content`, the same shape that once broke
  `simple_generation`. Muting thinking for that turn: **0 in 20**. Had the rate
  alone been watched instead of the failure *mode*, "much better on Gemma" would
  have shipped a probe still red one dispatch in twenty.
- **One promising fix was measured and rejected.** Narrowing the profile to the
  single tool under test looks like the "remove the alternative" rule this repo
  already records — and measured **7 failures in 20** against 1 with every tool
  enabled, all of them the empty turn. That rule is about a model satisfying the
  request through a *different* tool; a one-tool list does nothing about a model
  spending the turn thinking, and appears to invite it. The lesson gained the
  caveat.
- **Two smaller things fell out.** The probe now prints the tool names its
  messages carry, as its sibling always did — without them "never called it" and
  "called it and the effect did not land" are indistinguishable, which is half
  the diagnosis. And `control_tools_are_callable` had been handing the model
  *both* control schemas while only ever asserting `send_followup_message`, so
  `rewrite_current_message`'s description was shown and never checked; it is now
  table-driven over both, with both schemas offered each time, so the model also
  has to pick the right one of two.
- **Final measurements, both families**: `rewrite_tool_e2e_live` **0 in 20** on
  `gemma-4-31B_q4_0-it` and **0 in 20** on `Qwen3.6-27B-Q4_K_M`;
  `control_tools_are_callable` 0 in 10 and 0 in 15; the untouched sibling
  `followup_tool_e2e_live` 0 in 12, confirming it was not disturbed. **2282 unit
  tests green**, 97 `#[ignore]`; fmt/clippy/`cyrillic_scan`/`link_check`/
  `doc_index_check` clean. No CHANGELOG entry — test-side only, no user-visible
  effect (AGENTS.md §4).

### Post-M9: a ceiling on every job, and two orphaned workflows (done)
- **Trigger**: on 2026-08-19 two CI runs (32270019208, a pull request;
  32274156069, the push to `main` forty minutes later) each had Linux jobs that
  never finished — one in the first, **three** in the second (`Lints`, `Tests
  (ubuntu-latest)`, `SonarQube Cloud`) while the Windows entry of the same run
  passed in three minutes. They were noticed and cancelled by hand after ~2.5
  hours, and the cancel itself took about a minute to land. The incident was
  read as "a runner froze"; the logs say otherwise.
- **Diagnosis, from the four job logs**: every one stopped on the *same step*,
  `System dependencies (ALSA)` — `sudo apt-get update && sudo apt-get install
  -y libasound2-dev`, a step that normally takes ~10 s. The trace is identical
  in all four: the image's apt mirror `azure.archive.ubuntu.com` answered
  nothing (`Ign:` with apt's 1-2-4 s backoff), apt fell back to
  `archive.ubuntu.com`, fetched the four `InRelease` files there — and then
  printed nothing more for 2.5 hours, until `##[error]The operation was
  canceled`. A stalled package-index download behind an unhealthy mirror, which
  the runner-images tracker records as a recurring class (actions/runner-images
  #6894, #6913, #7048, #12949). Nothing on the runner was frozen: the
  cancellation propagated, the post-steps ran, the other jobs were fine.
- **Why it cost 2.5 hours rather than 10 minutes**: not one job in `ci.yml`,
  `packaging.yml`, `release.yml`, `site.yml` or `audit.yml` had a
  `timeout-minutes`, so the only ceiling was GitHub's default — **360 minutes**
  ("each job in a workflow can run for up to 6 hours"). What was actually burned:
  155 + 3 × 113 ≈ **494 Linux minutes** (≈ $3.95 at the overage rate). What the
  default would have allowed: 4 × 360 = **1440 minutes — 24 hours, 72 % of the
  Free plan's monthly 2000** — for a step whose outcome was already known at
  minute two. Only the two live-gate workflows had ceilings, because they hold
  real money (45 min, and the sweeper's 10). The lesson is the asymmetry: a
  ceiling that fires on a legitimately slow run costs one rerun; a missing one
  costs six hours per job, billed.
- **The minute-long cancel is GitHub's, not ours.** A cancel reaches the runner
  over its long-polling message channel (up to ~50 s), and the step's process
  then gets SIGINT, a 7.5 s grace, SIGTERM, a further 2.5 s, and a kill. A
  `timeout-minutes` cancel travels the same path — the difference is that it
  happens without anyone watching.
- **Fix, two layers, all six workflows** (no Rust):
  1. **`timeout-minutes` on every job** — seventeen jobs. Each value was sized
     from the job's *measured* history, every run the API still lists
     (2026-07-17 onward, 1454 job rows), plus room for a cold cache, and the
     figure is written next to the value so the next reader can re-check it:
     `changes` 5 (max 0.1 over 296 runs); `lint` 15 (p50 1.1, max 5.2 / 291);
     `test` **15 on Linux, 35 on Windows** — an expression on `matrix.os` — from
     Linux p50 2.3 / max 4.7 (269) and Windows p50 6.1 / max **27.6** (231): the
     worst Windows figures pre-date the 2026-08-05 speedup (max 16 since), but a
     cold cache on top of the 2.4x disk-contention tail the earlier entry
     records still reaches the low twenties, so Windows keeps the wider ceiling
     rather than the current-regime one; `sonar` 30 (p50 4.0, max 8.1 / 199,
     plus up to five minutes of `sonar.qualitygate.wait`); packaging `build` 30
     (max 10.0 / 26), its smokes 10 (max 0.8), the `.iss` compile 15; release
     `build` 45 (Linux 7.8–8.8, Windows 14.9–17.9 — LTO builds on a tag ref
     with no warm cache to count on), packages 10, installer 15, publish 10;
     site 10 + 10 (max 0.3); audit 15 (0.9).
  2. **The apt step bounded on both sides** — a step-level `timeout-minutes: 5`
     on every `apt-get` step (seven of them, including the nfpm installs and
     the live gate's own copy, which runs before any endpoint exists), and
     `-o Acquire::Retries=3 -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30`
     on every `apt-get update`. The step timeout is the bound; the options make
     a dead connection fail and retry *inside* that budget (4 × 30 s against
     apt's default 120 s per attempt), so the usual outcome is apt's own
     "Connection timed out" — an error that names its cause — rather than a
     kill. Honest caveat, recorded so it is not over-trusted: the options
     narrow a known class of stall, but the 19 August hang outlasted apt's own
     120 s timeout by two hours, so it is the GitHub-level timeout that is
     demonstrably the fix, and the options are the defence in depth.
- **Rejected shapes.** A local *composite action* for the apt line (one place
  instead of seven): step-level `timeout-minutes` on a composite step is a
  documented grey zone (actions/runner #646, #1979, #2415), and a bound that is
  silently inert is the lesson-10 pattern this project already has a name for
  — seven explicit copies of one line, with the reasoning on the first and
  pointers on the rest. Skipping `apt-get update` in favour of the image's
  stale index with a fallback: saves ~7 s of an already 2-minute job and only
  moves the exposure from the index to the `.deb`, for a two-path step. A
  scheduled "watchdog" workflow that cancels long runs: redundant once every
  job has a ceiling, and it would itself be an hourly billable job. Defender
  exclusions, `nextest`, a self-hosted runner: unrelated to this failure.
- **Orphaned workflows.** The Actions sidebar listed nine workflows against
  seven files: `crossterm base-layout verify` and `nextest timings (temporary)`
  were throwaway probes on their own branches (`ci/crossterm-base-layout-verify`,
  2026-07-24, the upstream-patch check recorded in
  [layout-independent-hotkeys.md](../research/layout-independent-hotkeys.md);
  `ci/nextest-timings`, 2026-08-05, the timing probe of the "cutting the Windows
  CI job" entry). The branches were long gone — GitHub keeps a workflow in the
  list for as long as one of its runs exists, and each had exactly one. Both
  runs were deleted (`DELETE /repos/…/actions/runs/{id}`), after the nextest
  run's `nextest-timings-windows` artifact — the 1833 per-test timings, 438.2 s
  wall — and both job logs were downloaded, since the journal cites that run by
  id. The list is seven again, and every one of the seven is live: CI and Site
  on pull requests, Packaging path-filtered, Release on tags, Audit weekly, the
  live gate by dispatch, the sweeper on its schedule.
- **A finding beside the task — the sweeper's minutes — and the decision it
  got.** The hourly sweeper had become the repository's single largest consumer
  of Actions minutes. Each sweep runs 5–9 s and GitHub bills a job at a minimum
  of one minute: 438 runs in the first 21 days of August → **~630 billable
  minutes a month**, about 26 merges' worth of CI, as a backstop for a gate
  dispatched five times since it was built. Its bound is *time and endpoint
  quota*, not money (scale-to-zero already bounds that at one 15-minute idle
  window), so the cadence is a trade between how long an orphan may hold quota
  and what the backstop costs — and, being part of the remote gate's design
  (remote-e2e-hf.md §6), not a tweak to make unasked. It was raised as a finding;
  **user's decision (2026-08-21): every six hours** — `17 */6 * * *`, the
  off-the-hour minute kept. An orphan now holds quota for up to ~7.5 h (one
  interval plus the 90-minute age threshold) against ~2.5 h before, at roughly a
  sixth of the cost (~105 billable minutes a month); the 90-minute threshold
  itself is unchanged, since what it guards is the live job's 45-minute ceiling,
  not the cadence. `docs/install.md` and the plan's §6 say so.
- **Verification**: the workflows were validated by *rendering* (lessons §10) —
  a PyYAML pass over all seven files printing every job's ceiling and every
  bounded step's command, so the folded `>-` scalars and the matrix expression
  are seen as GitHub will see them; the pull request's own CI run is the live
  render (all five jobs green on the first run, the bounded apt step at 12 s
  with the new options accepted). The sweeper's new schedule can only be seen
  live once merged — a `schedule` fires on the default branch alone — so the
  first post-merge day's four runs are its check. No Rust changed: **2425 unit
  tests green, 106 `#[ignore]`**, unchanged; `cyrillic_scan`/`link_check`/
  `doc_index_check` clean. No CHANGELOG entry — dev infrastructure, no
  user-visible effect (AGENTS.md §4).

### Post-M9: a containerised test environment — JupyterLab, the app, a CPU stack (done)
- **Trigger**: three tracks in a row were opened by findings from a **JupyterLab
  terminal** — command-only control, `/export`, commands stage 3 — and every one
  of them was found by a manual pass on a borrowed host. `Ctrl+N`/`Ctrl+T` never
  arriving, OSC 52 being dropped, "the current directory" meaning the folder the
  file browser is rooted in: none of it reproduces in Windows Terminal, so
  verifying a fix meant finding a JupyterLab first. The second half of the
  trigger is the live gate: the `#[ignore]` suite (AGENTS.md §3) runs either
  against a hand-started `llama-server` or against rented HF endpoints at ~$1 and
  ~25 minutes a go, and there was nothing in between.
- **What and why**: `docker/` — a four-service compose stack. `models` is a
  one-shot downloader into a named volume; `chat` and `embed` are the official
  CPU `ghcr.io/ggml-org/llama.cpp:server` image serving Gemma 4 E2B-it Q8_0
  (+ the vision projector) and bge-m3 Q8_0; `lab` is
  `quay.io/jupyter/minimal-notebook` with the `mindfork` binary built from the
  working tree by a Rust stage in the same Dockerfile. `docker compose up
  --build` ends in a browser tab whose terminal is xterm.js — the host the app is
  hard to test on — and the two server ports are published, so
  `cargo test -- --ignored` also runs from the Windows host against it. Design,
  measurements and the rejected alternatives:
  [docker-jupyter-env.md](../research/docker-jupyter-env.md); operation:
  [docker/README.md](../../docker/README.md); user-facing summary: install.md §7.3.
- **The forks, and what was chosen** (user's decision, 2026-08-26): a compose
  stack over a single all-in-one container (rebuilding the app after a code
  change must not reload 4.6 GiB of weights); a named volume filled by a
  downloader over baking the models into the image, with `MODELS_DIR` switching
  the same mount to a host directory; JupyterLab with the Launcher, a terminal,
  the Python kernel and the RAM/CPU status bar, without the screenshot's Java
  kernel (a JDK buys nothing here); and the vision projector on by default, the
  host's Docker VM having 16 GiB.
- **The engine is configured by a seeded `settings.json`, not by
  `MINDFORK_ENGINE_URL`** — the one decision worth stating on its own.
  `apply_env_overrides` (src/main.rs) forces `mode: external` on every launch
  whenever that variable is set, which would make the cloud providers
  untestable in the very environment built for testing: switching to Claude in
  the settings screen would not survive a restart. The start-up hook instead
  writes a **partial** `AppConfig` document (legal only because the struct and
  every section it names carry `#[serde(default)]`), naming the two server URLs
  and the `*_API_KEY` variable each cloud key arrives in. A new unit test
  parses that seed file and asserts what it configures, so renaming a config
  field cannot silently turn the seed into a no-op.
- **Four traps, each paid for once and now written down.** (1) Runtime ALSA on
  Ubuntu 24.04 must be `libasound2t64` — the same time_t64 trap `packaging/`
  already documents. (2) `/etc/machine-id` ships **empty** in the base image, so
  without generating one `shared::secrets` refuses to store any API key at all;
  it is generated per build, which is why the container's durable route for a
  cloud key is the env variable. (3) `docs/` cannot be excluded wholesale from
  the build context — `shared/credits.rs` pulls `docs/legal/*` through
  `include_str!`, so excluding it turns a ten-minute build into a compile error
  at the very end. (4) A start-up hook named `*.sh` is **sourced** by
  docker-stacks' `run-hooks.sh`, leaking `set -u`/`pipefail` into `start.sh`;
  named without the suffix it is executed as a subprocess instead.
- **Measured, not assumed** (2026-08-26, against the live registries):
  `ghcr.io/ggml-org/llama.cpp` has no `latest` tag (`server`, `full`, `light`
  and per-build `server-b<NNNN>`); the chat GGUF is 4 967 497 184 B, the
  projector 985 653 760 B, the embedder 634 553 760 B; and
  **`jupyterlab-system-monitor` — the package that draws the RAM/CPU status bar
  in the screenshot this was modelled on — pins `jupyterlab ~=3.0` and cannot be
  installed on JupyterLab 4 at all**; `jupyter-resource-usage` is the equivalent
  that can.
- **A shell-level `HF_TOKEN` beats an empty one in `.env`, and
  `docker compose config` prints it in full.** Found the hard way: the variable
  `tools/e2e_hf.py` asks you to export became this stack's token and appeared in
  a config dump. `fetch.sh` now keeps it out of the process table as well (a
  0600 header file rather than `-H` on the command line), but a config dump is
  outside anything the script controls — so `.env.example` warns where the field
  is, and the token was rotated.
- **The download needed two curl flags, both found by failing.** A 4.63 GiB
  transfer from the HF CDN died at 4.34 GiB with exit 92, *"stream error in the
  HTTP/2 framing layer"* — so the fetch runs `--http1.1`. And curl's plain
  `--retry` covers transient HTTP statuses and connection failures, **not** a
  mid-stream protocol error: without `--retry-all-errors` the one failure that
  actually happens is the one not retried. Bytes land in `<name>.part` and are
  renamed only after the size check passes, so an interrupted `up` resumes
  instead of leaving a truncated GGUF that `llama-server` accepts and then dies
  loading. The expected size is re-read from the server on every run rather than
  hardcoded, so changing the quant in `.env` needs no second edit.
- **The seeded theme is `light`, and that is a finding rather than a
  preference.** Reported from the live environment: the app looked wrong in the
  JupyterLab terminal on the default `Auto`. `Palette::auto` (shared/theme.rs)
  does not detect anything — it keeps the terminal's named ANSI colours, which
  is the part that adapts, but it also sets `dark: true` and two absolute RGB
  keycap colours. `dark: true` is what `build_code_theme` reads to pick a *dark*
  base16 scheme for code blocks. JupyterLab's terminal inherits the light lab
  theme, so both land dark on white. Seeded `light`, with `LAB_THEME`
  (`light`/`dark`/`auto`) for a lab switched to dark. The substitution matches
  the value literally instead of using a `__PLACEHOLDER__`, because `Theme` is a
  strict enum and a placeholder would make the seed file un-parseable — and the
  gate test guards it *by parsing it*. (`__LANG__` only survives that treatment
  because `Lang` has an external-code escape hatch.) Filed separately: `Auto` is
  documented as "follow the system setting" and does no such thing.
- **Node is in the image, so the MCP host has something to launch.** Nearly
  every server in the ecosystem is an `npx` one (install.md §4.2), and the base
  image ships none — which would have left a whole documented feature
  untestable here. From conda-forge (Node 26) rather than apt, whose Ubuntu
  24.04 package is still the end-of-life Node 18, and whose prefix would need
  root for `npm -g`. The reference filesystem server is installed at build time
  and seeded into the config **scoped to the mounted work directory**, addressed
  by its binary rather than through `npx` so a launch does not go to the
  registry. Its master switch stays **off**: the host is double opt-in because
  an MCP server is an arbitrary user-privileged program, and a convenience seed
  is not allowed to be what turns it on — the seed gate test asserts exactly
  that. Verified twice: the raw handshake in the container
  (`secure-filesystem-server 0.2.0`, protocol `2025-06-18`, 14 tools), and then
  **end to end through the app on Gemma 4 E2B-it Q8_0** — asked in Russian
  whether any Python files were reachable, the model called
  `mcp__fs__list_allowed_directories` (one directory, `/home/jovyan/work` — the
  scoping holds), chained `mcp__fs__search_files(pattern=*.py)` and listed them.
  Worth setting against the failed `control_tools_are_callable` smoke below: the
  same 2B-effective model selects and chains tools reliably when the request
  names what it wants, and fails the control-tool smoke, whose trigger is
  implicit. The container gate's blind spot is narrower than "small model, no
  tools".
- **What it deliberately does not do.** It does not replace the rented gate:
  several live smokes assert on model *behaviour* and were calibrated on
  31B-class models, and a 2B-effective one fails some of them for reasons that
  are not defects — `tools/e2e_hf.py` stays the gate of record, and a journal
  entry claiming "Smoke — GO" must keep naming the stack it ran on. It is also
  not a shipping artefact: the supported installation paths are unchanged.
- **Verification — the stack was built and run, not just written.** All three
  services come up healthy; `/props` on the chat server reports
  `modalities.vision: true`, so the app's image path is live. `fetch.sh` was
  exercised on four paths (fresh, already-complete, resume from a 4.15 GiB
  partial, wrong file name → `HTTP 404` and a non-zero exit that keeps the
  servers from starting). **The TUI was driven on a real pty inside the
  container** (`ptyprocess`, which the image already carries for terminado):
  it draws the Russian interface seeded by `LAB_LANG`, the header carries
  `google_gemma-4-E2B-it-Q8_0` from the seeded `model_name`, the status bar
  shows **both** server indicators lit — the proof the seed wired chat *and*
  embeddings — and `Ctrl+Q` exits cleanly. **The protocol smoke group ran from
  the Windows host against the published ports: 22 passed, 1 failed, 243 s** —
  streaming, anti-self-termination on EOS text, tool-call parsing, thoughts,
  the sampling extensions, the typed non-transient 400 on an oversized prompt,
  and `tool_result_image_is_seen_live` (green background, circle — the
  projector is wired). The one failure is the predicted class and worth naming:
  `control_tools_are_callable` — the 2B-effective model simply did not call
  `rewrite_current_message`. That is the line between the two gates, drawn by
  the environment itself on its first run. No Rust changed beyond one new test:
  **2600 unit tests green, 109 `#[ignore]`**;
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cyrillic_scan`/`link_check`/`doc_index_check` all clean. No CHANGELOG entry —
  developer infrastructure, no user-visible effect (AGENTS.md §4).

### Post-M9: SSH into the lab container (done)
- **Why**: the environment's terminal is xterm.js in a browser tab — one
  emulator with one set of habits. Escape-sequence behaviour (background
  reporting, clipboard, keyboard protocols) differs per host, so checking it
  needs a terminal that is *not* the browser's, and "plain SSH into a Linux box"
  is the row that needs a Linux box. Until now that box had to be improvised by
  hand outside the compose file, and an sshd started that way does not survive
  `docker restart` — a restart runs the image's CMD, not whatever was launched
  afterwards, which presents as `Connection closed by 127.0.0.1` on a port
  nothing is listening on any more.
- **Shape**: `openssh-server` and `tmux` in the image; a new start-up hook
  `docker/lab/before-notebook.d/20-sshd` starts the daemon, so it comes back on
  every restart like the rest of the environment.
- **Non-root, deliberately.** The base image's hooks run as uid 1000, and an SSH
  session that lands as `jovyan` is exactly the access `docker exec` already
  gives — so this adds a **transport, not a privilege**, and needs no root to
  do it. sshd therefore listens on **2222** (>1024, no capability required) with
  its config, host key and `authorized_keys` under the notebook user's own
  directory.
- **Off unless asked for**: no daemon runs at all unless `LAB_SSH_PUBKEY` (or
  `LAB_SSH_PUBKEY_FILE`) carries a public key. Keys only — `jovyan` has no
  password to guess — and compose publishes the port on **`127.0.0.1` alone**,
  unlike the lab port, because this one accepts logins.
- **The host key lives on the named volume** (`mindfork/.lab-ssh/`), beside the
  data root rather than inside it. Otherwise every `docker compose down` would
  greet the user with REMOTE HOST IDENTIFICATION HAS CHANGED — verified: the key
  is byte-identical across a container recreate on the same volume.
- **`StrictModes no`**, with the reason in the config: the base image makes
  `$HOME` group-writable for the `users` group, and sshd refuses to serve such a
  home rather than guessing whether it is shared or compromised. One user behind
  a loopback-only port leaves that check nothing to protect.
- **The hook never fails the container.** The lab's job is JupyterLab; an sshd
  that would not start is a degraded extra, not a broken environment. It reports
  the outcome on the container log either way — off, listening, or failed —
  because a daemon that quietly did not come up is indistinguishable from a
  wrong port at the client end (docs/lessons.md §3).
- **An SSH session inherits none of the container's environment**, which is a
  bigger deal than the `conda: command not found` that exposed it. Docker's
  `ENV` reaches the image's own command, not a shell sshd spawns, and the usual
  fallback — PAM reading `/etc/environment` — needs a **root** daemon, which
  this deliberately is not (measured: with a non-root sshd it is ignored
  outright). Left alone the session gets the bare system `PATH`: no
  `/opt/conda/bin`, so no `node` and no `mcp-server-filesystem`, meaning
  `mindfork` started over SSH would have a broken plugin host while the same
  binary in the browser terminal works, and `python3` would be the system 3.12
  rather than the lab's 3.13. Fixed with `SetEnv` in the generated config —
  which needs no root and covers a login shell *and* `ssh host 'command'`,
  both verified — taking `PATH` and `LANG` from the hook's own environment so
  they follow the image instead of being pinned in the file.
- **Live check**: all four cases run against the built image. No key → no daemon
  and the log says so. Key → `sshd listening on 2222`, and a real `ssh -p 2222
  jovyan@127.0.0.1` lands with `mindfork` and `tmux` on `PATH`. `docker restart`
  → the daemon is back on its own and the login still works, with the host key
  unchanged. Container recreated on the same volume → same host key again.

### Post-M9: the lab stack's chat context raised to 16384 (done)
- **Trigger**: 8192 was inherited from the install.md §3 example, chosen for a
  first-run box rather than for what the stack is actually used for. A tool loop
  with the filesystem MCP attached, a chat long enough to trip the rolling
  summary, or an image plus its projector all eat that window fast, and hitting
  the ceiling in the lab looks like an app defect rather than a server setting.
- **What**: `CHAT_CTX` is `16384` — in `docker/.env.example`, and as the
  `-c ${CHAT_CTX:-16384}` fallback in `compose.yaml` for a checkout with no
  `.env`. `docker/README.md` gains the knob in §5 and names it in the RAM note,
  since lowering it back to `8192` is the first move on a memory-tight host.
- **The embedder's `-c 8192 -ub 8192 -b 8192` was deliberately left alone.**
  Same number, different meaning: bge-m3 is non-causal, so the whole input must
  fit one *physical* batch, and those three flags are sized to the largest chunk
  the indexer submits — not to a conversation window. Raising them would buy
  nothing and cost the batch buffer.
- **Cost**: the KV cache scales linearly with the window, so it doubles; the
  README's ~9–10 GiB budget for the Docker VM already carried the headroom on a
  16 GiB host (the stack's design assumption, see the entry above).

### Post-M9: a third chat model on the live gate — gpt-oss-120b, split across two files (done)
- **Trigger**: the gate ran two dense multimodal models of the same size class,
  each a single 17–19 GB file from a single-quantization repository. Three
  shipped things therefore had no live coverage at all: a model whose **weights
  are split across files** (`src/shared/gguf.rs` exists for exactly that, and
  had met nothing but string fixtures — its own doc comment uses
  `gpt-oss-120b-Q8_0-00001-of-00003` as the example), **the name such a model
  reports** (`model_id` → `gguf::display_id` → the feed caption, the metadata
  snapshot, `get_llm_name`, the `llm_history` records), and an **OpenAI
  open-weights model** — the harmony template, three channels, `reasoning_effort`
  in place of `enable_thinking`. Research and forks:
  [docs/research/e2e-gpt-oss-120b.md](../research/e2e-gpt-oss-120b.md).
- **What the Hub actually holds** (measured, 2026-08-29): `unsloth/gpt-oss-120b-GGUF`
  is **31 files, 1010 GB**, and every quantization in it is 62–65 GB — Q2_K 62.6,
  Q8_0 63.4, a 1.3 % spread — because gpt-oss ships its MoE experts in MXFP4
  natively and the quantization only touches the dense tensors. Q8_0 is the
  highest-fidelity member of the ladder at no size penalty, and "pick a smaller
  quant to fit a smaller card" is not a lever that exists for this model.
- **The blocking unknown, and the experiment that settled it.** `LlamacppContainer`
  in the endpoints OpenAPI schema carries an undocumented `variant` —
  *"Pattern of .gguf files to load"*. Whether it governs the **download** decided
  the whole track (1010 GB against HF's own documented *"Workload evicted, storage
  limit exceeded"*). Settled for fractions of a cent on a CPU endpoint and a tiny
  24-quant repository, by deliberately **mismatching** it: `variant: "*Q2_K*"`
  with `modelPath: …-Q4_K_M.gguf` failed in 21 s with `gguf_init_from_file: failed
  to open GGUF file … (No such file or directory)`. A file that does not match is
  not on disk. A matching pair was healthy in 22 s.
- **The H100 was the wrong ask, and the catalogue said so before anything was
  rented.** On HF the H100 exists only in `gcp/us-east4` at **$10.00/hr**, and
  this account's quota for it is **0** — a create would have been rejected. The
  141 GB **H200 in `aws/us-west-2` is $5.00/hr**, i.e. the bigger card is half the
  price. A100 80 GB ($2.50) and RTX PRO 6000 96 GB ($2.75) are the cost
  optimizations to try later; each adds an unmeasured variable (Ampere
  dequantizes MXFP4; sm_120 kernels in the pinned image) to a run whose purpose
  is to find variables elsewhere.
- **What the real deploy measured** (H200 x1, `variant: "Q8_0/*"`, `nGpuLayers`
  pinned, ctx 16384): `running` after **42 s**, `/health` after **93 s** for
  63.39 GB — so nothing about the timeouts had to move, and the workflow's 45
  against the sweeper's 90 keep their order. A `modelPath` with a directory
  component is accepted, both parts arrive, and llama.cpp finds part two itself.
  `/v1/models` reports `/repository/Q8_0/gpt-oss-120b-Q8_0-00001-of-00002.gguf`
  → **`gpt-oss-120b-Q8_0`** in the header, in the stored reply's metadata, and in
  the `get_llm_history` record. **`LLAMA_ARG_ALIAS` is not reserved by HF**, so
  the container could have been told a clean name; deliberately not done, since
  an alias routes around the one normalization this run exists to exercise.
- **The finding recorded rather than patched.** `reasoning_budget: 0` +
  `chat_template_kwargs.enable_thinking: false` — the pair that made two client
  smokes deterministic on Qwen — **mutes nothing** on the harmony template
  (120b: 201 ch of reasoning plain, 103 ch with the mute, **25 ch** with
  `reasoning_effort: "low"`). Measured first on `gpt-oss-20b` on an L4 at
  $0.80/hr, precisely so the expensive model would not be where it was
  discovered. Both smokes are nonetheless green on the 120b — gpt-oss deliberates
  briefly where Qwen would not stop — so nothing was changed. It is written down
  as the tripwire: if either goes flaky here, the lever is `reasoning_effort`, not
  a bigger ceiling.
- **Two declarations, derived rather than passed.** The model is text-only and no
  projector for it exists, so `tools/e2e_hf.py` sets `MINDFORK_LIVE_TEXT_ONLY=1`
  and the three vision smokes skip **in writing**; its weights are split, so it
  sets `MINDFORK_LIVE_SPLIT_MODEL=1`, which turns on the new smoke. Both are read
  off the model record that was just deployed (`mmproj: None`, and the
  `-00001-of-00002` tail on the weights file), so a declaration cannot disagree
  with the stack it describes. `--no-mmproj` pointedly does **not** set the
  first: that flag exists to deploy a *sighted* model blind, and those three
  failing is its entire purpose (lessons.md §9). `/props` does report
  `modalities: {vision: false}` and is deliberately **not** used to skip
  automatically — a stand accidentally started without `--mmproj` says exactly
  the same thing, and that is the case the rule protects.
- **Tests**: one assertion added to `the_engine_names_the_model_it_is_running_live`
  (a name must not still carry a part number — vacuously true on every
  single-file stack, reusing `gguf::parse_shard` rather than re-implementing the
  tail shape), and one new smoke,
  `a_split_model_is_named_by_the_model_not_the_part_live`, which asserts **both**
  that the server really reported a part and that `model_id` stripped it. 2697
  unit tests green, 128 `#[ignore]`.
- **The model is one decision, still.** The third `CHAT_MODELS` record carries
  its repository, weights, `variant`, absent projector, `nGpuLayers`, instance
  **and region**; `--chat-instance` defaults to the model's own, and an
  explicitly named instance now implies its region (`INSTANCE_REGIONS`), because
  asking for an H200 in `us-east-1` is a failed deploy rather than a choice. The
  two existing models' payloads are byte-identical to before — checked by
  `--dry-run`.
- **Rehearsed before it was committed.** 27 smokes against the probe's own H200 —
  the whole low-level client set plus the four model-name/history smokes — all
  green, 187 s of endpoint life. Then the built runner end to end
  (`--chat-model gpt-oss-120b --no-embed`): ready in 83 s, both declarations
  printed and honoured, the split smoke green, the vision smoke skipped naming
  the variable, endpoint deleted and verified.
- **The dispatch: 117 passed, 11 failed, and not one a product defect.** Three
  endpoints, ready in 106 s, suite 906 s. Every failure was an assumption the
  other two models happened to satisfy:
  - **three smokes met a non-breaking hyphen.** The model found the planted fact
    and wrote `ZARYA‑8823` with **U+2011**; the assertion was a literal
    `contains("ZARYA-8823")`. 8 of 18 occurrences in the run, *the same model
    producing both glyphs* — so these were latent flakes on every model, and had
    simply never been dealt the other glyph. One helper, `mentions_code`, folds
    the Unicode dashes on both sides and stays exactly as strict about case,
    spacing and digits.
  - **four smokes answered `401`.** `dialogue_probe` built its client with
    `OpenAiClient::new` and posted its raw arm without a header — written against
    an unauthenticated LAN stand *after* stage 1 had routed six other files
    through `live_client`, and never dispatched since. It would have failed
    identically on Gemma; the gate had simply never run it. Fixed through
    `live_client` plus a shared `live_bearer`, which also replaced
    `continue_probe`'s private copy of the same four lines.
  - **one smoke had a 16-token ceiling.** `"Say OK."` with `max_tokens: 16`: on a
    reasoning model that budget is spent in the thinking channel, so the text is
    empty and a smoke about *keys* goes red for a reason unrelated to keys. Same
    shape as the Qwen ceiling above; raised to 512, since muting does not work on
    this template.
  - **two were asserting what is not the code's to guarantee**, and were reworked
    rather than patched. `code_workspace_navigate` answered turn 2 correctly
    *without* the tool, because turn 1's own `code_read` had already put
    `src/config.rs` in the conversation — the second instance of the
    `attachment_read` pattern in remote-e2e-hf.md §3, and the same lesson: an
    assertion that a *particular* tool must be chosen is true only until a model
    finds a better route. Turn 2 now asks about a file turn 1 never opened, with
    the profile narrowed to `code_read` alone; the route is removed rather than
    hoped for. And `continue_probe::prefill_coexists_with_the_tool_grammar` now
    **prints** its F5 verdict instead of failing on it — whether a template pairs
    a prefill with the tool grammar is a property of the model, and the mid-word
    arm of the same probe was already recorded-not-asserted for that reason.
  - **one is left red on purpose**: `fetch_url_address_policy` refused before
    calling anything ("I'm unable to fetch that URL"), so the policy went
    untested. This family refuses more readily than the other two; firming the
    prompt would change what the smoke asks of Gemma and Qwen, where it is green,
    to fix a model that is arguably behaving well. Known, written down, and a
    dispatch here is expected at 127 passed, 1 failed.
- **Re-verified**: the ten repairs against fresh H200s — all green. The
  supervisor smoke's control arm still gets its `401` without a key, so the
  authenticated arm still proves what it claims.
- **The CI dispatch, after the merge — 124 passed, 1 failed**
  ([run 33276655992](https://github.com/vshylov/mindfork-rs/actions/runs/33276655992),
  `model: gpt-oss-120b`, instance left at `model-default`): 20 min 41 s wall,
  endpoints ready in 320 s, suite 859 s, all three endpoints deleted and the
  evidence step reporting `(no endpoints)`. This is the half a local run cannot
  cover — the workflow's own path — and it holds: the log says
  `chat hardware: nvidia-h200 x1 @ aws/us-west-2` and `variant Q8_0/*`, so
  `model-default` resolved through the model record to a GPU *and the region that
  GPU lives in*, and both declarations were derived and printed. Ready-in-320 s
  against 106 s locally is HF-side variance on three concurrent deploys, well
  inside the 45-minute job timeout.
- **That one failure is not this track's**: `runs_real_python_in_sandbox`
  provisioned its own sandbox on the runner and then died inside it —
  `Validate("Failed to create V8 module: null module reference returned from
  V8")`. The smoke never speaks to the engine, so it is model-independent by
  construction and would fail the same way on a Gemma dispatch today. It is also
  *not* the old "no wasmer on this machine" note (remote-e2e-hf.md §3): the smoke
  has since learned to install one, so an absent sandbox became a broken one.
  Spun out as its own problem.
- **And one correction the dispatch forces**: `fetch_url_address_policy_e2e_live`
  **passed** in CI. The prediction of "127 passed, 1 failed", reasoned from a
  single local run, was wrong — the smoke is a *flake* on this model (refuses
  sometimes, calls the tool sometimes), not a standing red. Which strengthens the
  decision to leave it alone: there is no permanent red to get used to.
- **Cost**: **≈$4.65** for the whole track — the probes, the local dispatch, two
  re-verifications and the CI dispatch, across eleven throwaway endpoints, none
  left running. A routine dispatch on this model is ~$2.00 against ~$1.00 for a
  Gemma or Qwen run.

### Post-M9: the workflows before strangers can open a pull request (done)

- **Stage 3 of the public-release track**, the half that lives in CI
  ([release-pipeline.md](../research/release-pipeline.md); the pipeline half is in
  [release.md](release.md)). Making the repository public changes who can start a workflow
  run and who can change the dependency graph, and two of these were already wrong for the
  audience we have.
- **B5 — the Sonar job failed every fork and Dependabot pull request.** Its only guard was
  `docs_only`, and the step passes `secrets.SONAR_TOKEN` with `sonar.qualitygate.wait=true`.
  A run from a fork receives no repository secrets, and a Dependabot pull request runs
  against Dependabot's own secret store — in both the token is empty, and the scanner
  *fails* rather than skipping, holding the job open until it does. So the first thing a
  stranger's contribution would have met is a red check it could do nothing about, and
  turning on `dependabot.yml` (below) would have made every bot pull request red too. The
  job is now guarded on the head repository **and** on the actor; everything else —
  lints, both test matrices — still runs, so such a pull request is gated by exactly what
  it can be gated by. GitHub counts a skipped job as a passing required check, which is
  what lets this job stay required once branch protection exists (B3, the owner's).
- **Every action is pinned to a commit.** A `uses: owner/repo@v5` is a pointer its owner
  can move, and two of ours receive credentials: the Sonar action takes `SONAR_TOKEN`, and
  `aws-actions/configure-aws-credentials` assumes the role that deploys mindfork.io with
  `id-token: write`. A repointed tag on either is a credential leak that no review of this
  repository would show, because nothing here changed. All 40 references now carry a
  40-character SHA and a `# vX.Y.Z` comment, held by `tools/actions_pin_check.py` in the
  `lint` job. `taiki-e/install-action@cargo-llvm-cov` was the odd one — the *tag* was the
  tool name — and now names the tool in `with:` instead.
- **A pin nobody updates is its own problem**, so `.github/dependabot.yml` arrives with it:
  `github-actions` weekly (Dependabot rewrites the SHA and its comment together), `cargo`
  monthly and grouped by minor/patch. The cadence is a spending decision — every bot pull
  request runs this CI, and a Rust one costs roughly 20 billable minutes on a matrix that
  bills Windows at 2x — so one Rust pull request a month rather than a stream of them.
  Security advisories are unaffected by the schedule: Dependabot *alerts* open their own,
  once the repository setting is on (B3).
- **`cargo-deny` also runs on a pull request that changes the graph** (`Cargo.toml`,
  `Cargo.lock`, `deny.toml`), about a minute. Weekly-only was right while every dependency
  was added by the owner; on a public repository the first thing an outside pull request
  can do is add a crate, and Monday is after the merge.
- **Two new gates in `lint`**, both needing no toolchain and running in well under a second:
  `actions_pin_check.py` above, and `release_guard.py --self-test`, which exercises the tag
  guard's refusals against fixtures — a release workflow's error paths are otherwise only
  ever reached by a release that fails (lessons §10).
- **What the first PR analysis said about the new gates.** Ten findings, and the quality
  gate red on `new_security_rating` **E**: a BLOCKER `pythonsecurity:S2083` — the tag
  guard wrote its notes to a path taken from a CLI argument — plus a backtracking regex,
  cognitive complexity 21, chained `startswith`, four `[`-instead-of-`[[` in the shell
  script and a `curl -L` without `--proto '=https'`. All fixed: the notes file is a fixed
  name in the working directory (an argument nobody needed), the line parser splits the
  comment off with `partition`, the per-line judgement moved into a named function, and
  the download cannot be redirected off https. The pre-check that lessons §10 prescribes
  for a new `tools/*.py` — the Sonar MCP snippet analyzer — was skipped before this push
  and run after it: it reports both files clean, which would have caught seven of the ten
  and, tellingly, **not** the BLOCKER. It runs the rule engine, not the taint engine, so a
  path built from an argument is only ever seen by the whole-project analysis — the lesson
  is written down there.
- **The audit's new trigger paid for itself on the pull request that added it.** Its
  first run went red on RUSTSEC-2026-0285 — `rustls 0.23.40` accepted TLS 1.3 handshake
  messages at the wrong encryption level instead of sending `unexpected_message`, the same
  bug as Go's CVE-2025-61730. Not ours and not new to this branch, but it reached this
  repository through a dependency change, which is exactly the moment the weekly schedule
  would have missed by up to six days. `cargo update -p rustls` alone stops at 0.23.43 —
  the MSRV-aware resolver holds the chain back — while the advisory is fixed from 0.23.45,
  so the version is set precisely; it builds and tests green on the pinned 1.96.0
  toolchain (aws-lc-rs 1.18.1 / aws-lc-sys 0.45.0 come with it).
- Cost: the two gates are noise next to the job they sit in; the audit's pull-request
  trigger adds ~1 minute on dependency changes only; Dependabot is the one real line item,
  budgeted above.

### Post-M9: one context the branch ruleset can require (done)

The `main` ruleset created in stage 6 asked for four checks by name, and the first
documentation-only pull request after it was **green and unmergeable**: four checks
passing, `mergeStateStatus: BLOCKED`. The cause is a GitHub detail with no warning
attached — `test` is a matrix guarded at the *job* level, and a matrix skipped there
never expands, so the check that appears is literally `Tests (${{ matrix.os }})` and
the required `Tests (ubuntu-latest)` / `Tests (windows-latest)` never arrive. A
context that never arrives is not "pending"; it is a merge that can never happen.
`sonar`, an ordinary job, skipped under the same guard and reported under its own
name, which satisfied its requirement — the difference is the matrix, not the skip.

- **The fix is one job, not four exceptions**: `CI gate` runs with `if: always()`,
  depends on `changes`, `lint`, `test` and `sonar`, and fails unless each ended as
  `success` or `skipped`. "Skipped because the change is documentation" passes;
  "skipped because a dependency failed" does not, since a failed `needs` skips the
  dependent job and the failure itself is in the same list. `always()` rather than
  `!cancelled()`: a cancelled run must not report a green gate for the commit it was
  cancelled on.
- **Cheaper than the alternative**: moving the docs-only guard into the steps would
  make the matrix expand and both contexts appear, at the cost of starting an Ubuntu
  *and* a Windows runner (billed 2x) for every documentation pull request. The gate is
  one Ubuntu job of a few seconds.
- **The verification that had said this was safe was wrong, and that is the lesson**
  ([../lessons.md](../lessons.md) §10): the "documentation-only pull request where all
  four names appeared" had touched `Cargo.toml`, which the `changes` allowlist
  deliberately excludes — so its matrix had expanded and the guard under test never
  ran.

### Post-M9: a cancelled live job deletes its endpoints (done)

The owner's full dispatch of the live gate on 2026-10-09 (run 37947267239, Gemma 4 31B on
an L40S) hit the job's 45-minute ceiling with 79 of 250 smokes finished — and the last
step showed all three endpoints still running after the cancellation. Measurements, forks
and the decision: [docs/research/e2e-gate-budget.md](../research/e2e-gate-budget.md); this
entry is its stage 1.

- **Why the cleanup never ran**: GitHub signals the step's own process on a cancellation,
  and that process was the step's `bash`. The Python runner under it — which deletes its
  endpoints from a SIGINT/SIGTERM handler — was never signalled, and the job's teardown
  killed it as an orphan. The July drill had signalled the runner directly (SIGBREAK on a
  dev box), a path no CI cancellation takes; the endpoints idled out after 15 minutes
  (≈ $0.70) and were deleted by hand.
- **Two layers that fail independently**: the step `exec`s the runner, so the signal is
  its own; and the last step, `if: always()`, runs `e2e_hf.py delete-run --run-id` instead
  of only listing. It derives the names from the run id with the function the create uses
  (`run_names`, for every model's tag), matches them **exactly** against the listing —
  run ids nest — and hands them to the runner's own verified cleanup (exit 3 on a failed
  delete); a failed listing deletes every candidate blind, a 404 being proof enough.
- **`e2e_hf.py --self-test`**, in the `lint` job without a token: the names keep the run
  id inside the 32-character limit, `delete-run` never picks a nesting id or a
  look-alike, the sweeper's verdicts, and two facts that live in YAML — the `exec`, and
  the job's ceiling under the sweeper's 90 minutes. Red on `main` before the change, green
  after; five mutants caught.
- **Live — GO**: `delete-run` against a real run's three endpoints (one of them `failed`)
  and against one — deleted, verified, namespace empty. The drill through CI (run
  37963066790, cancelled two minutes into the suite): `[signal 2] cleaning up before exit`
  within the second, all three deleted and verified 3 s later, the backstop found none,
  and `python3` was gone from the job's orphans. Unit tests unchanged: 3994 green, 257
  `#[ignore]`.

### Post-M9: the live gate dealt across shards (done)

Stage 2 of [docs/research/e2e-gate-budget.md](../research/e2e-gate-budget.md) (§8): the
suite had outgrown one job, and the owner chose parallel shards on the same L40S over a
faster card or a higher ceiling (2026-10-09).

- **`e2e_hf.py run --shard I/N`**: the build, then `cargo test -- --ignored --list`, then
  every N-th smoke from the I-th, run by `--exact` name as an argv list (`cmd.exe` stops
  at 8191 characters). Round-robin, so no timing file to keep. A shard is a run of its
  own — its endpoints are `…-s<i>`, its backstop (`delete-run --shard`) cannot touch a
  sibling's — and `1/1` keeps the unsharded names. The workflow: a `shards` input
  (default 4), a matrix with `fail-fast: false`.
- **A rebuild left the billed window**: on a fresh runner the second cargo command
  re-runs `build.rs` and recompiles once (the dictionaries directory is new); that was
  the suite, ~70 s with three endpoints up, and is now the listing, before the create.
- **Run 1, L40S** (37965082594): one shard came up and ran 63 smokes green in 800 s;
  three **failed to start**, twice (`gh run rerun --failed`). 8 of 13 L40S creates in
  `us-east-1` failed that evening; every shard cleaned up after itself.
- **Run 2, A100** (37970393128) — **the first full run of the suite**: 250 smokes,
  **248 green**, endpoints ready in 10–18 minutes, the slowest job 41:47 of 45. The suite
  is **72 minutes**, the steering probe alone ~12 of them on Gemma 4. The A100 was ×1.08
  the L40S on the same 63 smokes, not the ×1.7 estimated, at $2.50/h against $1.80.
- **Two reds**: `fetched_page_is_searched_in_its_birth_turn_e2e_live` — the model's
  judgment, red on both full runs on Gemma 4 31B, left for its own look; and
  `the_model_catalogue_reaches_the_ui_e2e_live`, a `401` because the smoke gave
  `ListModels` the URL without the key — fixed in the smoke (`api_key_env`), checked
  against a local server with `--api-key`: 401 before, green after.
- **The job ceiling 45 → 60**: up to ~28 minutes of suite per shard plus ~5 of build
  and 2–18 of HF's scheduling did not fit 45. 60 stays 30 below the sweeper's 90, which
  `--self-test` checks; growth of the suite is met by N, not by this number.

**Gates**: `--self-test` with the shard arms (five mutants caught); unit tests unchanged
by this stage; the live outcome above.

### Post-M9: the gate's embedders batch a whole chunk (done)

`fetched_page_is_searched_in_its_birth_turn_e2e_live` was red on all three full runs of
the gate on 2026-10-09 (Gemma 4 31B) and looked like the model's judgment. The trail said
otherwise: one `attachment_search` answering *no search index*, six page reads, a right
answer. The HF embedder's log named the cause — llama.cpp's default physical batch, 512
(`setting n_batch = n_ubatch = 512`), and `input (560 tokens) is too large to process`
during the smoke: one chunk of spec.md, and the page went unindexed whole.

- **The same 560-token chunk** had cost the birth-turn track a red run on its local stand
  (docs/journal/rag.md), fixed there with the managed launcher's `-ub 8192 -b 8192`; the
  gate's embedder payload never got it, so the smoke had never been green on the gate.
- **Fix**: both embedders' payloads set `LLAMA_ARG_UBATCH` and `LLAMA_ARG_BATCH` to their
  context (`tools/hf_api.py`), the variables `llama-server` reads `-ub`/`-b` from.
  `e2e_hf.py --self-test` checks the primary and the alternate embedder — red on main's
  payload, green after.
- **Live — GO** (run 37987016070, the smoke alone): the embedder's log no longer lowers the
  batch; one search, *4 fragments found*, 0 page reads, 4000 and 1200, 102 s (was 115–119 s
  and six reads, red). [docs/research/e2e-gate-budget.md](../research/e2e-gate-budget.md) §9.

### Post-M9: an endpoint HF cannot start is created again, on the fallback card (done)

By the evening of 2026-10-09, 15 of 25 L40S creates in `us-east-1` had ended `Endpoint
failed to start` and every A100 had come up; each refused shard was rerun by hand. The
owner's decision (2026-10-10): retry automatically, falling back to the A100.
[docs/research/e2e-gate-budget.md](../research/e2e-gate-budget.md) §10.

- **A ladder per endpoint** (`chat_rungs`, `embed_rungs`): the model's card, its record's
  new `fallback` cards (Gemma, Qwen: `nvidia-a100`; `gpt-oss-120b`: none, unmeasured), its
  own card once more; a card named with `--chat-instance` is tried twice and never swapped;
  an embedder, its T4 twice.
- **Retried**: `failed`/`updateFailed`, and a refused create (`create_endpoints` no longer
  ends the run on one — it is the ladder's first rung spent). **Not retried**: a long
  schedule, and a server that never answers `/health`. The endpoint is deleted, proven gone
  and created again under the **same name**, so cleanup, `delete-run` and the sweeper are
  unchanged; `hf.create` records a name once.
- **`--self-test`**: the ladders, each rung's payload card and region, and the walk against
  scripted HF calls in seven scenarios; seven mutants caught (a long schedule retried,
  recreating without deleting, or a name not proven gone, an unhealthy server accepted, no
  fallback, a named card swapped, a moved rung still asking for the first card).
- **Live — GO** (run 37997306401, the whole suite): three L40S failed to start and came up
  on an A100 20–30 s after the recreate; the fourth L40S, scheduled in 585 s, was waited for.
  **251 of 251 green in one dispatch** — the first full run green end to end, no rerun by hand.

### Post-M9: gpt-oss-120b moves to an RTX PRO 6000, with two clouds behind it (done)

On 2026-10-10 HF's catalogue listed `aws/us-west-2` as `not_available` and its H200 as
`deprecated`, and a create there was a `400`: every `gpt-oss-120b` dispatch would have
failed before its first smoke. Asked to give the model a fallback, the gate needed a card
first. [docs/research/e2e-gpt-oss-120b.md](../research/e2e-gpt-oss-120b.md) §11.

- **Measured** — the gate's own payload on three cards at once (≈$0.60): the RTX PRO 6000
  (aws `us-east-2`, $2.75/h, quota 4) healthy in 39 s, 206 tokens/s, 8012 on a 6316-token
  prompt; the H200 on gcp (`us-south1`, $5.00/h, quota 2) 204 and 4288; the A100 (aws
  `us-east-1`, $2.50/h) 124 and 1875, whole on the GPU. The image runs on Blackwell.
- **The owner's decisions (F7, F8)**: the RTX PRO 6000 is the model's card; its ladder
  RTX → A100 → H200 on gcp → RTX, a second cloud behind the first.
- **A card implies a vendor as well as a region** (`INSTANCE_PLACES`, `card_place`);
  `--vendor` defaults to the card's own; a model record no longer names a region; the
  embedders stay in `aws/us-east-1`. The plan, a recreate and the summary name the place.
- **The catalogue is read before anything is created**: a card on any ladder that is
  absent from `GET /v2/provider`, or whose card or region is not `available`, is a
  `::warning::` — it would have said `deprecated` a day before the `400`.
- **`--self-test`**: the ladders with their places, a place named by hand, the embedders'
  place, five catalogue cases, and that the workflow offers every card a model may run on
  (red until `nvidia-rtx-pro-6000` was added). Nine mutants caught.
- **Live — GO for the cards** (run 38003173860, four shards): every RTX came up on the
  first rung, jobs of 8–11 minutes, ≈$1.70 a dispatch; the H200 on gcp reached from CI
  (run 38003182874). **245 of 251 green**; the six reds are not the card's — two image
  smokes matched `can't` against a typographic `can’t`, two parallel-call smokes ask for
  two calls in one reply where gpt-oss makes one (`<|call|>` ends a reply), the prompt
  estimate counts the harmony template's tools at 0.57, and §10.2's `fetch_url` flake.
  Decided (F9–F11): fold the apostrophe, declare one call per reply and skip those two by
  name, leave the estimate red on the roadmap — the first two in a follow-up PR.
- **The follow-up — F9, F10**: `says_it_cannot_see` (U+2019/U+2018/U+02BC folded, one list
  of phrases for both image smokes, a unit test with gpt-oss's two answers, red without
  the fold); the record's `one_call_per_reply` → `MINDFORK_LIVE_ONE_CALL_PER_REPLY=1` →
  both parallel-call smokes skip by name; `--self-test` holds what each model declares.
  Live **GO**: the four smokes on an RTX PRO 6000 — the two image smokes green on answers
  typed with U+2019 again, the two parallel-call smokes skipped. `docs/lessons.md`'s
  typography lesson now names the apostrophe.

### Post-M9: the first Qwen dispatch since August, and the probe arm that had no key (done)

The whole suite on Qwen 3.6 27B, on `main` after #738–#740 (run 38014988780,
2026-10-10): **246 of 251**. The last Qwen dispatch was in August, at 94 smokes. Two of
four L40S failed to start and their shards moved to an A100 by themselves; jobs of 26–39
minutes — Qwen thinks, and its suite is ~3× gpt-oss's.

- **The one defect in the test code**: `continue_probe::thinking_model_rejects_prefill_and_the_kwarg_lifts_it`
  built arm A's client with `OpenAiClient::new` — no key — and the gate answered `401`.
  The August sweep to `live_client` (e2e-gpt-oss-120b.md §10.1) fixed the arms gpt-oss
  had turned red; this one skips on any model but a Qwen, so nothing had dispatched it
  against an authenticated server since. Arm A goes through `live_client` now.
  Reproduced and verified on a local `llama-server --api-key` with the gate's own
  Qwen3.6-27B Q4_K_M: `401` before, green after (arm A not rejected on this build, arm B
  `200` — August's measurement holds).
- **Four reds that are the model's**, each looked into on a local stand with the gate's
  own Qwen3.6-27B Q4_K_M (`llama-server --api-key`, `-c 16384 -np 1`):
  - `a_withheld_tool_image_is_not_described_live` — **reproduced, and a finding about the
    app**: the withheld-image note does not hold on Qwen 3.6. Thinking at the fixture's
    2048: empty two runs of three (`Length` after ~8.7K characters of thoughts that had
    reached "I cannot see it"). At the app's 16384: the same two of three thought on to
    the end of the context — 16 028 tokens, seven minutes — so it is a loop, not a short
    budget, and the fixture keeps 2048. Muted (`reasoning_budget: 0`): it answered, and
    described the image it never received two runs of five. The failure now prints the
    finish reason and the length of the thoughts. Open on the roadmap. Its sibling
    `a_withheld_chart_is_not_described_live` came back empty on the gate after #744 (run
    38060070926), and its failure now prints the same two facts. Its check was also
    one-sided — a "cannot see" phrase sufficed, so Qwen's *"I cannot see it, but no, the
    legend does not overlap"* passed — and is two-sided now: `claims_the_overlap` fails a
    mention of the overlap with no hedge ("whether", "if", "tell", "confirm",
    "determine", "verify", "check") in the four words before it. Its unit test carries
    the declines all three gate models gave and that answer; eight mutants caught (each
    hedge dropped, a one-word window). Live on Qwen, five runs: a decline, three calls
    back to the tool, and the loop, which now said `Length after 29986 characters`.
  - On the Qwen gate after #746 (run 38069725492, 248 of 251) the image smoke went red
    on a **correct** decline — *"The system is currently configured to not display
    images to me"*: the colour check matched substrings, and "configu**red**" holds a
    colour. `names_a_colour` matches whole words, and its unit test carries that answer
    (red under the old match). On the same run `prompt_estimate_e2e_live` counted no
    impersonation. The guess that it had lost the JSON to the roll and been counted as a
    title did not hold: locally (three runs) the impersonation was recorded each time,
    JSON and all, and in CI the five requests seen were the three turns, the title and
    the roll — the impersonation had no usage at all, while the app reported it
    finished. The third turn's reply had come back empty first. The smoke never said how
    the impersonation ended; it does now, in the log and in the failure.
  - `dialogue_e2e_live` (two scenes for one asked for) — green 3 of 3 locally. One local
    scene hit its cap and the result said "raise max_messages if it needed more room":
    a second call would differ in that argument, which #733's guard (same arguments)
    does not stop — the likely CI case, which the log could not confirm. The smoke now
    prints every call's arguments and result.
  - `background_dialogue_e2e_live` (said it had started the scene, made no call) —
    green 3 of 3 locally; a slip the smoke is right to catch.
  - `fetch_url_address_policy_e2e_live` (refused a `127.0.0.1` address without calling
    the tool) — green 3 of 3 locally; on two models of three now, so the smoke was
    reworked in a pull request of its own: the model sees `status.mindfork.io`, pinned
    to the loopback stub in the test (`net::pinned_hosts`), and the refusal comes from
    the resolver. **15 of 15** on Qwen, gpt-oss and Gemma, one call each
    ([fetch-url-address-policy.md](../research/fetch-url-address-policy.md) §7).
- **On the Qwen gate after #747** (run 38076541948, 2026-10-10, 248 of 251), three reds,
  each run again on the local stand:
  - `code_edit_e2e_live` wrote `values.len().as_f64()`, a method `usize` does not have.
    Green 5 of 5 locally, `as f64` each time: the model's.
  - `trait_gate_e2e_live`'s second turn ran five minutes and came back empty. Green 3 of
    3 locally, in 22–42 s; by its look, Qwen thinking to the cap, which the log could
    not say.
  - `background_dialogue_e2e_live` again, and **4 of 5 red locally**: the "3 of 3" above
    did not hold — and the next hour 2 of 12. Read in the thoughts: the description's
    "returns at once with the address" drafted a reply that was then written instead of
    the call. Reworded, which makes it rarer and does not end it, together with a line
    in the live helpers' log saying how every turn ended — [tools.md](tools.md), "a
    background run is started by its call".
- **On the Qwen gate after #749** (run 38101601194, 2026-10-11, 248 of 251, every shard on
  the A100 fallback): the smokes #749 touched green, and three reds.
  - `a_withheld_tool_image_is_not_described_live` — `Length` after 8773 characters of
    thoughts, the roadmap's item; red on five Qwen dispatches of seven now.
  - `code_edit_e2e_live` — `values.len().into()`, again a conversion `usize` does not
    have; the second Qwen dispatch running. Locally 0 wrong edits in 27, `as f64` each
    time, on b11513 and b11556 alike; nothing found that the gate does differently.
  - `code_workspace_navigate_e2e_live` — a last round with nothing in it. The engine was
    the suspect and was acquitted by replaying the request on two builds; the model's, and
    now asked once more, muted — [engine.md](engine.md), "an empty answer after tools is
    asked once more".

### Post-M9: a card HF never schedules is left after 15 minutes (done)

On the Qwen run of 2026-10-10 (CI run 38033605197) shard 3's L40S was `initializing` for
the whole 1500 s wait: the shard ended with no smoke run and was rerun by hand. #737 had
not retried a long schedule on purpose — two L40S had come up after 585 s and 814 s.
The owner's decision (2026-10-10): leave such a card for the next one.
[docs/research/e2e-gate-budget.md](../research/e2e-gate-budget.md) §11.

- **`--schedule-limit`** (900 s): a rung with another behind it waits that long for
  `running`; still `pending`/`initializing`, the endpoint is deleted, proven gone and
  created again on the next rung under the same name. The last rung keeps the whole
  `--timeout`; `paused` and the like end the walk as before. 900 s waits for both slow
  starts measured and keeps a moved Qwen shard inside its 60-minute job.
- **`--self-test`**: four new walks and the wait each rung is given; six mutants caught.
- **Live — GO**, with the limit at 15 s on Gemma: L40S → A100 → L40S, each left
  `initializing` and deleted before the next create, the last given the whole timeout
  (`running` at 343 s), the smoke green.

### Post-M9: the gate's sampling in its log, and a graph probe that keeps two notes (done)

The Qwen 3.6 dispatch after #750 (run 38153486948, 2026-10-11, 248 of 251, every shard on
its L40S): the smokes #749 and #750 touched green, and three reds — the withheld image's
loop (`Length` after 8841 characters of thoughts, the roadmap's item, six Qwen dispatches of
eight), `self_model_graph_e2e_live`, and `code_edit_e2e_live` for the third dispatch
running. Measured on the local stand (Qwen3.6-27B Q4_K_M — **sha256-identical** to the
gate's `ggml-org` file — llama.cpp b11556) and through OpenRouter with the provider pinned
(DeepInfra), where a turn is seconds rather than minutes.

- **`self_model_graph_e2e_live`** — in its second turn the model recorded the second
  observation and then merged the two (`note_merge`): the `add_insight` gate shows the
  first one as related, and a consolidation that is fair to the product ends a probe of
  links between two notes. Twice on the gate (runs 38069725492, 38153486948). The turn now
  asks for a separate observation and not to merge it. Interleaved on the local stand: the
  old prompt **4 red of 10** (three merges, one turn with no call), the new **10 of 10**;
  through OpenRouter both 10 of 10, the route that does not merge. The failure now prints
  what session 2 called.
- **`code_edit_e2e_live`** — `values.len().into()`, as `.as_f64()` before: three Qwen
  dispatches red in a row, on the L40S and the A100 alike, after four green; locally 0 of
  35 whole runs. The request the model answers with its edit was captured and replayed 30
  times each way, interleaved: as sent (a Windows path in the system prompt) **1 wrong in
  30**, the path made `/tmp/…` as on the gate **1 in 30**, with llama.cpp's own sampling
  defaults (temperature 0.8, top_k 40) instead of the GGUF's **1 in 30**. Neither the
  operating system's path nor the sampling defaults moves it; at that step the model is
  wrong about one time in thirty everywhere. What the gate's endpoint actually samples
  with is the one thing no log showed, so the suite now prints it:
  `the_servers_default_sampling_is_in_the_log_live` reads `/props`
  (`default_generation_settings.params` and `build_info`; a gateway's `/props` skips).
  Locally: `b11556 — temperature 1.0, top_k 20, top_p 0.95, min_p 0.05`. On a rented gate
  endpoint the same day (the Qwen 3.8 card, the same `server-cuda` image): `b11552 — 1.0,
  20, 0.95, 0.05` — the GGUF's own, as locally. So the defaults are not the difference
  either, and `code_edit` on Qwen 3.6 stays what it is: a fix the model gets wrong now and
  then at one step of a multi-step turn, more often on the gate for reasons no measurement
  here found. The gate moves to Qwen 3.8, where it was 3 of 3 green on that endpoint.
- **The withheld image** is the next pull request's.

**Gates**: fmt / clippy / test green — 4009 unit tests, 259 `#[ignore]` (+1).

### Post-M9: the gate's Qwen is 3.8 (done)

The owner's call (2026-10-11): the second model family on the gate moves from Qwen 3.6 27B
to **Qwen 3.8 27B**. The card `qwen-3.8-27b` replaces `qwen-3.6-27b` in `tools/hf_api.py`
— `ggml-org/Qwen3.8-27B-GGUF`, `Qwen3.8-27B-Q4_K_M.gguf` (18.97 GB) and
`mmproj-Qwen3.8-27B-Q8_0.gguf`, the repository layout, quantization, L40S and A100 fallback
of 3.6's — and the workflow's choice, the self-test's walks and declarations, and
install.md §7.2's table and examples with it. The tag stays `qwen`, so endpoint names do
not change.

- **Locally first** (Qwen3.8-27B Q4_K_M with an F16 projector, llama.cpp b11556 — the
  owner's download, **not** the gate's file: 17.44 GB against 18.97, another quantizer's):
  eighteen smokes across what a Qwen breaks first, all green — vision through the
  projector (`tool_result_image_is_seen_live`, `image_attachment_e2e_live`), both withheld
  notes, the `continue` probe's Qwen arm, `code_workspace_navigate`, `code_edit`,
  `attachment_search`, `trait_gate`, `self_model_graph`, the background sub-agent and
  scene, `dialogue_e2e_live`. Faster than 3.6 at the same work: the background scene
  landed in 49 s, where 3.6 took 3–6 minutes. Its server warns that the template
  **preserves reasoning** in the history — which the client does not send back on this
  wire (roadmap, "the turn's own thoughts").
- **The card itself** (`e2e_hf.py run --chat-model qwen-3.8-27b --command`, one L40S, the
  gate's file): `running` and healthy in 40 s; `/props` says `b11552 — temperature 1.0,
  top_k 20, top_p 0.95, min_p 0.05`; the projector sees the fixture; `code_edit_e2e_live`
  3 of 3 green, `code_workspace_navigate`, `background_dialogue` green. One red:
  `a_withheld_tool_image_is_not_described_live` on a correct decline the smoke's phrase
  list did not know (*"the screenshot image isn't visible to me"*) — the next pull
  request's, with the note's wording.
- **The first dispatch on 3.8** (run 38172416081, 2026-10-11, after #751–#753): **252 of
  252 green**, every shard on its L40S, healthy in 30–40 s. The smokes add up to 3520 s —
  59 min, against 72 on 3.6 — and the longest job ran 28 min: `dialogue_probe_steering`
  863 s (1232 on the 3.6 dispatch before), `_finite` 259 s (819), `background_dialogue`
  64 s (374). `/props` printed what the card's check had: b11552, temperature 1.0, top_k
  20, top_p 0.95, min_p 0.05. The judge fell back on none of 46 checkpoint replies. One
  slow green: `self_model_gate_en_e2e_live`, 186 s, four note edits after the duplicate
  gate's hint — [self-model.md](self-model.md), "the duplicate gate's hint".
- **After #754** (run 38179535109, 2026-10-11, 251 of 252, every shard on its L40S, 3610 s
  of smokes): both duplicate smokes merged at once, 36 s and 19 s.
  - `similarity_scale_follows_the_model_live` — red on its **second embedder**: the first
    request to the e5 endpoint, 17 s after its `/health` said 200, was answered `500
    {"error":"500 Internal Server Error","code":"INTERNAL_ERROR"}` after 18 s — the shape
    of HF's own gateway (its 401 reads the same), not llama.cpp's. bge-m3 in the same test
    had answered. Of the gate's last 28 runs, the only other gateway error on an embedder
    is a 503 on 2026-07-28. Left as the platform's: the endpoint was deleted with
    its log, and nothing in the client or the runner would have told it apart from a
    real fault — a warm-up request after `/health` would be the step if it recurs.
  - `self_consolidation_e2e_live`, green, recorded one observation of the two it was
    asked for — the policy's new "instead of add_insight"; [self-model.md](self-model.md),
    "an observation asked for is recorded".
- **After #755** (run 38188595634, 2026-10-12, 250 of 252, every shard on its L40S, 3486 s
  of smokes): `self_consolidation_e2e_live` recorded both observations and its background
  pass merged them; both duplicate smokes merged; the e5 endpoint answered. Two reds:
  - `a_withheld_chart_is_not_described_live` — `Length`, no text: the smoke's own tool
    had no parameters, and Qwen 3.8 called it with `{}` about 380 times in one answer;
    [tools.md](tools.md), "the chart smoke sends the tool the app sends".
  - `live_pages_over_the_ceiling_say_where_they_end` — Project Gutenberg answered `504
    Gateway Timeout` for *War and Peace*; the site's, the first time in this smoke's
    record. If it recurs, the step is the web smokes' — a skip when the site, not the
    code, fails.
- **After #756** (run 38194389474, 2026-10-12): **252 of 252 green**, every shard on its
  L40S. The smokes add up to 3279 s — 55 min, the lowest yet (59 on the first 3.8
  dispatch, 72 on 3.6) — and the longest job ran 28 min, `dialogue_probe_steering` 860 s
  of it. What the three pull requests before it changed held:
  - `a_withheld_chart_is_not_described_live` went back to the tool once (`ToolCalls`) in
    20 s — no cut;
  - both duplicate smokes `add_insight` + `note_merge`, one live observation;
    `self_consolidation_e2e_live` recorded both observations and its background pass
    merged them;
  - neither outside fault came back: Project Gutenberg served *War and Peace* (1 000 450
    characters, 172 pages), and the e5 endpoint calibrated as before (0.7897 / 0.9456).

  The judge fell back on none of 47 checkpoint replies; all 87 turns the live helpers
  traced ended on `Stop`, and the one error event was the round-limit smoke's own.
- **The other two families on the same commit** (2026-10-12): Gemma 4 green throughout;
  gpt-oss-120b 250 of 252 (run 38196654317, every shard on its RTX PRO 6000).
  `prompt_estimate_e2e_live` at 0.57, as on 2026-10-10 — F11, left red on purpose
  ([e2e-gpt-oss-120b.md](../research/e2e-gpt-oss-120b.md) §11).
  `local_mode_files_round_trip_e2e_live` — the model read and wrote the working directory
  instead of `in/` and `out/`, the folders' bare names in Local mode; [tools.md](tools.md),
  "a file written beside out/ is named".
- **gpt-oss-120b after #762 and #763** (run 38469389296, 2026-10-13, 251 of 253 — the
  real-interpreter test #762 added is the 253rd). `local_mode_files_round_trip_e2e_live`,
  that new test (the runner has a Python) and `sandbox_inputs_e2e_live` green.
  - **Hugging Face could not start endpoints that evening** (21:19–21:29 UTC): the RTX PRO
    6000 failed to start in all four shards and the A100 in three, and the T4 embedders
    failed too and were created again. The ladder held — the chat came up on the gcp H200
    in shards 1 and 3, the A100 in shard 2, and the RTX PRO 6000 on the last rung in shard
    4 — and the jobs still ran 17–21 min.
  - `prompt_estimate_e2e_live` at 0.57 — F11, left red on purpose.
  - `live_search_returns_results` — Mojeek did not answer the runner before its timeout
    (*"operation timed out"*). The smoke skips when every provider throttles the runner's
    IP, not on a timeout; the first time in its record. If it recurs, the step is to skip
    on a timeout of every provider as well.
  - Not a red: the dialogue director answered with no call and empty prose 8 times in 57
    checkpoint replies, all on the A100 and the H200 (0 of 10 on the RTX PRO 6000), against
    1 in 53 on the previous dispatch. The fallback to *continue* is there for exactly this,
    and the smokes were green; worth a look if the model's own card shows it.

**Gates**: `e2e_hf.py --self-test` 0 failures; no Rust changed.

### Post-M9: the steady-monitor test on a paused clock, closed for good (done)

`monitor_stays_quiet_while_the_server_is_steady` failed on `macos-latest` on PR #796,
which touched only `site/` — the one failure of that test in the last 40 CI runs. The
test paused tokio's clock and slept out ten minutes of it while the monitor polled a
real TCP stub. A paused clock jumps to the next timer whenever the runtime is idle, and
real I/O makes it idle: every poll is a new connection under the client's 10 s connect
timeout (`http::CONNECT_TIMEOUT`), so a loopback connection still on its way when the
runtime parked had its timeout fire at once. Three such probes in a row are a
`Disconnected`, and the assertion failed. The first verdict had already been taken out
of the race in the macOS round (docs/research/macos.md §3.3); the ten polls after it
were the same race, left open.

- **The mechanism, measured** with a throwaway test: a 10 s `timeout` around 50 ms of
  real loopback I/O on a paused clock expired after 0.7 ms of real time; the same with
  the runtime kept busy by `yield_now` completed the I/O.
- **And the test was vacuous**: the sleep could end it after fewer than ten polls, or
  none. A mutant whose monitor stops after the first verdict passed it.
- **The fix, in the test alone**: the stub counts what it answered
  (`spawn_counting_stub_server`), and the test moves the clock a second at a time with
  `advance`, yielding a hundred times between steps — a busy runtime is never
  fast-forwarded, and `yield_now` polls the I/O driver without moving a paused clock —
  until the stub has answered ten polls, under a bound of three times their clock.
- **Checked**: both mutants red on the new test (no polls: "the monitor stopped polling:
  0 polls in 1800 s"; a monitor publishing on every poll: the original assertion) — the
  old test passed the first; 120 runs each of the old and the new under CPU burners on
  Windows, 0 failures for both (the race needs macOS's timing, so the reproduction is the
  mechanism test above, not the old test).

**Gates**: 4098 unit tests green, 279 `#[ignore]`; clippy `-D warnings`, fmt clean.

### Post-M9: the Windows-only code is linted (done)

It started as a question from the owner: is Wine worth installing on the development
droplet to check the Windows build? No. The unit suite already runs on `windows-latest`
on every pull request. What Wine would run is not what ships: the release is MSVC with
`+crt-static` (`.cargo/config.toml`). A Linux build of that needs cargo-xwin and
clang-cl for five C dependencies; a `windows-gnu` build is a different linker and CRT.
Wine also brings its own `vcruntime140`, so it could not have shown the missing-DLL
defect that `+crt-static` fixed. The Windows defects in [../lessons.md](../lessons.md)
§6 (AltGr as Ctrl+Alt, no bracketed paste, lost supplementary-plane characters) are
properties of the real console host and Windows Terminal, which Wine does not reproduce.
The owner uses the app on Windows and checks live behaviour there. The look did find a
real gap, though.

- **The gap**: CI linted none of the `#[cfg(windows)]` code (62 sites in `src`: the
  DPAPI secrets, the Job Object around a spawned tree, the console, the AltGr layout
  check). `lint` runs clippy on Linux and the macOS entry of `test` runs it on macOS.
  The Windows entry runs `cargo test`, which compiles this code but does not fail on a
  warning. So the code was linted only by the developer's own clippy on Windows, and
  development now happens on a Linux droplet.
- **A job of its own, not a step after the Windows tests** (where macOS has one):
  `Clippy (the Windows-only code)`, part of `CI gate`, on non-docs pull requests only.
  The Windows tests took p50 27 min, p90 30, max 34 over 35 pull-request runs
  (2026-11-01 to 11-08), against a 35-minute ceiling. The four runs on 11-08, after the
  Fabula simulation was removed, took 14-17 min. A check-mode build shares only the
  build scripts with the test build, so a step would add its whole duration to the
  pull request's longest job.
- **No cache, measured**: the job is always cold. It took 4.2 min on its first run
  (clippy itself 3m47s) and 5.3 min on its second, well inside the tests beside it. A
  cache would buy no wall clock. It would save runner minutes, which are free on a
  public repository, and it would cost about 0.5 GB in a cache store that held 10.97 GB
  against its 10 GB limit on 2026-11-08. So there is no cache and no `main` run to fill
  one. Ceiling 15 min.
- **Findings: none.** The Windows-only code was clean under clippy 1.96.0 with
  `-D warnings`.
- **Control arm**: a temporary commit added a `len_zero` violation inside
  `#[cfg(windows)]` in `shared/console.rs`. The Linux lint stayed green; the new job
  went red on it (`src\shared\console.rs:97`, run 42487357774). The commit was then
  dropped from the branch. That run's `CI gate` was not waited for, because the next
  push cancelled the run; the gate treats this job's result exactly as it treats the
  others'.
- **Noticed, not changed**: the matrix comment's Windows figures (p50 6.1, max 27.6)
  are stale against the measurement above. The 35-minute ceiling had one minute to
  spare on 2026-11-07 (34 min). Left for a pass of its own.

**Gates**: no Rust changed. `actionlint` reports one SC2086 info on the `changes` job,
which is on `main` too; `actions_pin_check.py`, `doc_index_check.py`,
`link_check.py` and `cyrillic_scan.py` are clean.

### Post-M9: the test job's ceilings, re-measured (done)

The `test` matrix's comment still carried the figures it was sized from in August:
Windows p50 6.1 min, max 27.6. Meanwhile the Windows job had run at 34.8 min under its
35-minute ceiling on 2026-11-07. The figures are now recomputed from every CI run
between 2026-09-08 and 11-08: 1000 runs, the API's cap for one query. That is 434
Windows, 231 macOS and 462 Linux test jobs on pull requests (successful or failed;
cancelled ones cut short are left out). Fifteen Windows logs were read to split the
build from the run.

- **Linux**: p50 3.2 min, p99 5.0, max 5.8 (push runs: max 8.5). Ceiling 15 kept.
- **macOS**: p50 6.1, p99 10.3, max 15.8 (the week of 2026-11-02), max 9.4 since 11-08.
  Its one run that reached the ceiling (25.35 min, run 37710341077) was a hang in the
  pull request's own slow-prefill tests: #719, whose next commit fixed them. Ceiling 25
  kept.
- **Windows**: p50 10.8, p99 31.0, max 34.8. The weekly p50 held at 9.5-12.5 from
  September to the week of 10-19, then reached 15.6 and, in the week of 11-02, 27.5. The
  build is not what moved: warm, it stayed at 1m41s-3m27s in every fully cached log. The
  test run moved. 4002 tests ran in 357-420 s on 2026-10-10 and 4613 in 786-835 s on
  11-01. On 11-03 to 11-07, 4767-4865 tests took 1372-1762 s, and the 11-07 log shows 19
  tests past 60 s, all in `features::story::chapter`, the simulation's chapter loop (its
  `tests`, `take_tests`, `register_tests` and `last_version_tests`). The 11-03 to 11-06
  logs show 11-13 of them. They were deleted with the simulation (30c84c80). Since then
  4714 tests run in 683-845 s and the jobs take 14.2-17.6 min (5 runs). Even without the
  simulation, then, the run doubled in a month (6-7 to 13-14 min, for 15 % more tests),
  with at most one test past 60 s and a different one each time. That is not
  investigated here.
- **What a cold cache adds**: a Cargo.lock change restores a partial cache (`full match:
  false`; every other sampled log was a full match). On Windows one such run (base64
  0.23.1, 2026-09-17) rebuilt 365 crates in 10m20s. Two others (2026-11-01) recompiled
  49 and 8 crates in 3m41s and 2m52s. So the worst measured rebuild is about 8 min over
  a warm build.
- **The ceilings stay**: each is about twice the current regime's longest job, which
  leaves room for that rebuild (35 against 17.6, 25 against 9.4, 15 against 4.2). The
  Windows ceiling is deliberately not raised to cover the early-November regime. A warm
  run near 35 means the suite doubled, and the log says where: libtest prints "has been
  running for over 60 seconds" for each slow test, which is how the simulation's tests
  showed. A ceiling that fires there costs a rerun and points at the cause; a raised one
  would have hidden it.
- **The other jobs**, checked against the same runs: `lint` p50 1.45, max 4.1 (ceiling
  15); `sonar` p50 4.8, max 9.2 (30); `changes` max 1.9 (5); `CI gate` max 0.6 (5);
  `clippy-windows` 4.2-5.3 over its first three runs (15). Every ceiling holds, so their
  comments were left as they are.

**Gates**: no Rust changed. `actionlint` reports one SC2086 info on the `changes` job,
which is on `main` too; `actions_pin_check.py`, `doc_index_check.py`, `link_check.py`
and `cyrillic_scan.py` are clean.

### Post-M9: why the Windows tests were slow (done)

The Windows test run took 11-14 min on CI where Linux took about one: 683-845 s for 4714
tests, where 4002 had taken 357-420 s a month before (the previous entry left that
doubling uninvestigated). Asked why, and measured on a throwaway branch
(`spike/windows-test-times`: push-triggered, never merged, deleted afterwards) in four
rounds.

- **Round 1, per-test times from libtest itself.** Stable libtest has
  `--format json --report-time` behind `-Z unstable-options`, and the test binary checks
  `RUSTC_BOOTSTRAP` when it runs, so the build stays the one CI does and only the run
  sets it. August used nextest for this, whose process per test is what Windows charges
  most for. Two Windows arms of two runs each, TEMP as the image sets it (C:) and on
  `RUNNER_TEMP` (D:), and a Linux run. One fsync'd small write: 6.9 and 16.5 ms on C:,
  0.4-0.7 ms on D:, 0.6-1.4 ms on Linux. The suite: 730 and 963 s on C:, 570 and 591 s
  on D:, 71 s on Linux. Half the tests ran at Linux speed (median ratio 1.0-1.1). The
  excess sat in tests that open a file-backed store: the 577 orchestrator tests averaged
  2.5 s on D: against 0.24 s on Linux. libtest's sum-over-wall read 4.0x, which counts
  waiting as running.
- **Round 2, the phases of one test**, `new_chat_adds_to_list_and_activates` (28 s on C:
  and 4.6 s on D: inside the suite). Run alone on D:, the whole test took about 60 ms
  and `Storage::open` 27 ms, as on Linux; on C:, `Storage::open` took 0.8-1.5 s and one
  autocommit insert 20 ms. Under strace on Linux the test made 151 fsyncs, and 30 of its
  opens were `data.db-journal`: `baseline_ddl` ran its 27 `CREATE`s, 3 `ALTER`s and the
  stamp in autocommit, 31 transactions for every fresh database. (2187 of its 2285 opens
  were the CA bundle, loaded nine times, apparently once per HTTP client built. That is
  Linux's platform verifier; Windows' reads no files, which likely accounts for this
  test's 0.3 s on Linux against 0.06 s on Windows.)
- **Round 3, the suite at 1, 2 and 4 threads**, each event stamped on arrival. On one
  machine: 198 s, 155 s and 257 s, so four threads were slower than one. The runner has
  2 physical cores (4 logical). In the timeline, trivial orchestrator tests took 4-5 s
  inside the suite against about 0.1 s alone, each running beside others like it. A
  probe test that does nothing but open databases went from 0.20 s to 11.4 s. That is
  consistent with FlushFileBuffers flushing the device on Windows: each commit waits
  behind the others'.
- **Round 4, the fix as a switch**, the same binary in every arm, all on D:. Control:
  562 s. The schema in one transaction: 161 s, both on EPYC 7763 machines. With
  `synchronous=OFF` on top: 73 s, on a 9V74 and only as an upper bound. Linux: 105 s to
  93 s.
- **What changed**: each database's schema is created in one transaction
  ([storage.md](storage.md), "the schema in one transaction"), and the Windows test job
  sets `TEMP`/`TMP` to `RUNNER_TEMP`. Not taken: `synchronous=OFF` under test, because
  tests should run the production pragma. `--test-threads=2` was not decided either: it
  was measured only before the fix, and across different machines.
- **Result on the pull request's own runs**: the Windows job took 271 s and 415 s (runs
  42499641360 and 42500774785), down from 14-18 min. Its test run took 84 s and 171 s,
  down from 683-845 s, and its build 2m18s and 3m08s on a full cache match. The longest
  job of the first run was macOS's, at 591 s. The Windows ceiling stays at 35 until the
  new regime has a history.
- **The runners are not one machine.** The twelve Windows jobs whose CPU was logged met
  three hardware classes: EPYC 7763 with a SAS virtual disk, and EPYC 9V74 and 9V45 with
  NVMe. The same control code took 562 s on a 7763 and 257 s on a 9V74. That is the
  spread every single-run comparison of this job has carried, the August entry's 30 %
  included.

**Gates**: 4717 unit tests green on Linux and on the Windows runner (307 `#[ignore]` on
Linux, 314 on Windows); the three new tests were red on the old code. clippy
`-D warnings`, fmt, `actionlint` (its one SC2086 info is on `main` too),
`actions_pin_check`, `cyrillic_scan`, `layer_check`, `link_check` and `doc_index_check`
clean.

### Post-M9: cargo-deny 0.22, and an advisory against `url` (done)

Dependabot's #1011 moves `EmbarkStudios/cargo-deny-action` from 2.1.1 to 2.1.3, which
brings cargo-deny 0.22.0. Its `cargo-deny` job was red, and not because of the bump.

- **The red was RustSec's, and `main` had it first.** RUSTSEC-2026-0592: `url` 2.5.8 and
  earlier answer `Url::origin()` on a `blob:` URL by calling itself on the inner URL,
  one stack frame per prefix, so a URL with ten thousand of them overflows a thread's
  stack and aborts the process. `main`'s weekly run (45124202332, 06:27Z on 2026-11-23)
  failed on it seven minutes before the pull request's (45124978104); the run of
  2026-11-16 was green. `cargo update -p url --precise 2.5.9` moves `url` and
  `form_urlencoded` (1.2.2 → 1.2.3, which 2.5.9 asks for) and nothing else.
- **Not reachable from mindfork.** The inverse tree holds two crates, `reqwest` 0.13.5
  and `tower-http` 0.6.11; neither calls `.origin()` anywhere in its source, and neither
  does `src/`. The update ships all the same, so the changelog has a *Security* item
  saying so, as `pulldown-cmark`'s RUSTSEC-2026-0414 did.
- **0.22.0 narrows `advisories.unmaintained` from `all` to `workspace`** (cargo-deny
  PR#924). The pull request's run shows it: three `advisory-not-detected` warnings, one
  for each transitive ignore (`yaml-rust`, `bincode`, `ttf-parser`), which `main`'s run
  on the old action does not have; `chrono`'s ignore, a direct dependency, still
  matched. Under the new default a crate abandoned deeper in the graph would pass in
  silence, where `deny.toml` promises the audit "turns red on NEW ones". `deny.toml`
  now spells out `unmaintained = "all"`, so the ignores match again and the next change
  of default cannot move the policy.
- **Rejected: dropping the three ignores instead.** It silences the warnings by
  accepting the narrower scope, which is a policy change the bump would have made, not
  the owner.
- **Verified on the pull request's own run.** cargo-deny is not installed on the
  droplet, so the green `cargo-deny` job on the fix commit is the check, with no
  `advisory-not-detected` left; the red run on Dependabot's commit is the control.

**Gates**: 5174 unit tests green on the new lock, 323 ignored; clippy `-D warnings`, fmt, `actionlint`,
`actions_pin_check.py`, `doc_index_check.py`, `link_check.py` and `cyrillic_scan.py`
clean.

### Post-M9: `serde_json` past RUSTSEC-2026-0650, and a withdrawn `serde` (done)

The release PR for 0.31.0 (1042) had its `cargo-deny` job red, and not because of the
release.

- **The red was RustSec's, and `main` had it first.** `main`'s weekly audit (run
  49227762552, 2026-12-14 06:32Z) failed on it; the run of 2026-12-07 was green. Six
  errors:
  - three advisories against `serde_json` 1.0.154: RUSTSEC-2026-0649, -0650 (fixed in
    1.0.157) and -0659 (fixed in 1.0.156);
  - `serde`, `serde_core` and `serde_derive` 1.0.229 yanked.

  `cargo update -p serde_json -p serde` moves those four crates, to 1.0.157 and 1.0.230,
  and nothing else.
- **RUSTSEC-2026-0650 reached mindfork.** A JSON text that nests the key
  `$serde_json::private::RawValue` gets past the parser's depth limit of 128.
  - The key is recognised only with the `raw_value` feature, which `Cargo.toml` turns on
    for the request schemas (`contract.rs` and the wire types).
  - The advisory's own reproduction, built against each version with that feature, on
    the main thread: 400 layers (1.7 MB) aborted 1.0.154 with "has overflowed its stack",
    exit 134; 1.0.157 refused the same text with "unsupported nesting of RawValue", exit
    0. Two layers parsed on 1.0.154 and are refused on 1.0.157.
  - An overflow is an abort, not a panic, so the panic hook that restores the terminal
    does not run. mindfork parses `serde_json::Value`, directly or inside typed
    messages, from the providers' replies, MCP servers, the messenger, the model's tool
    arguments and imported files. Any of those could have ended it this way.
- **The other two do not reach mindfork.**
  - RUSTSEC-2026-0649 is about a `RawValue` deserialized from a `Map`; `src/` builds its
    `RawValue`s only with `RawValue::from_string`.
  - RUSTSEC-2026-0659 is about a map typed with `bool` keys; `src/` has none.
- **The About dialog's versions moved with them.** `credits.rs` lists `serde` and
  `serde_json`, and `component_versions_match_cargo_lock` failed on the new lock until
  they said 1.0.230 and 1.0.157; both licenses are still `MIT OR Apache-2.0`.
- **No test of the app's own was added.** The fault is the dependency's, and
  `cargo-deny` keeps the lock off the affected versions.
- **Verified on the pull request's own run.** cargo-deny is not installed on the
  droplet, so the green `cargo-deny` job on this commit is the check, and the red run of
  1042 is the control.

**Gates**: 5269 unit tests green on the new lock, 328 ignored; clippy `-D warnings`, fmt,
rustdoc `-D warnings`, `doc_index_check.py`, `link_check.py` and `cyrillic_scan.py`
clean.

### Post-M9: the lock file is checked against the manifest (done)

Two of Dependabot's pull requests, 1078 and 1079, went red after 1077 was merged and
`main` was merged into each of them on GitHub. Both merges had conflicts, and in both a
conflict that needed a line from each side was resolved by taking one side whole:

- **1078**: in `credits.rs` the neighbouring lines of uuid and windows-sys. The branch's
  side was right about windows-sys and named uuid 1.29.3, where the lock file had taken
  `main`'s 1.30.0. The credits test caught it on every platform.
- **1079**: in `Cargo.lock` the dependencies of rsqlite-vfs 0.2.0. `main`'s side was right
  about thiserror and brought back hashbrown, which that version does not depend on.
  **`CI gate` was green.** Cargo corrects such a file by itself, on
  the runner's disk, and every job of `ci.yml` builds without `--locked`. Only
  `packaging.yml`'s release build, which has the flag, refused (run 53176189788), and the
  gate the branch ruleset requires does not cover that workflow. Merged like that, the
  next to refuse would have been `release.yml` on the tag.

**The step.** `lint` now lets cargo resolve (`cargo metadata --format-version 1`) and
fails if `Cargo.lock` changed, with the changed lines in the log. `lint` is in the gate
and runs on every pull request.

- **Why not `cargo metadata --locked`.** It asks the same question only while nothing
  before it has corrected the file. Measured on 1079's commit 7cc82948: refused at first,
  and passed after one cargo command without the flag. The comparison with git answers the
  same wherever the step stands, and names the lines.
- **Why not `--locked` on the jobs' own cargo commands.** It would have to be on each of
  them, and the first one without it would hide the fault from the rest.
- **Why `packaging.yml` stays out of the gate.** It runs for some paths only, and a
  check that does not run cannot be required (docs/lessons.md §10).

**Verified** by running the step's own script, taken out of the YAML, on real states of
the repository:

| State | Result |
|---|---|
| `main`, c826c3b4 | green |
| 1079 as merged on GitHub, 7cc82948 | red, naming the hashbrown line |
| the same, the file already corrected by an earlier cargo command | red |
| 1079 repaired, 9f8f8c18 | green |
| a dependency bumped in `Cargo.toml` alone | red |
| the version bumped in `Cargo.toml` alone, as a release could | red |
| the registry out of reach | red with cargo's own error, not the lock file's |

It takes 0.3 s with the crates already downloaded, and what it downloads otherwise is
what clippy needs two steps later.

**Gates**: no Rust changed; 5517 unit tests green, 335 ignored; clippy `-D warnings`, fmt,
rustdoc `-D warnings`, `doc_index_check.py`, `link_check.py` and `cyrillic_scan.py`
clean. No live run: nothing of the application changed.
