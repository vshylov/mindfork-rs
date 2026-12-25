# Journal — Releases, packaging and branding

Getting the built product to a user: version and schema discipline, the release pipeline, Linux packages and the Windows installer, and the brand assets that ship with them.

**Reference documents for this area:** architecture.md §12, AGENTS.md §6

Entries are verbatim and in chronological order, moved here from the CLAUDE.md
journal (see [docs/history/documentation-refactor.md](../history/documentation-refactor.md)).
They record what was done, why, what was measured and what was rejected — the reasoning
behind the code, not its current shape. For the current shape read the reference documents
named above; for the traps that recur across areas read [lessons.md](../lessons.md).

## Entries (108)

- Post-M9: release engineering — stage 1 (CI pipeline + toolchain pin + license) (done)
- Post-M9: release engineering — stage 2 (version 0.9.0 + CHANGELOG + showing the version) (done)
- Post-M9: release engineering — stage 3 (schema versions + JSON migrations) (done)
- Post-M9: release engineering — stage 4 (SQLite schema migrations) (done)
- Post-M9: release engineering — stage 5 (release pipeline + backup manifest) (done)
- Post-M9: release engineering — stage 6 (cargo-deny) + dictionaries in the release (done)
- Post-M9: installers — research + stage 1 (code prerequisites) (done)
- Post-M9: installers — stage 2 (Linux packages deb/rpm/pkg.tar.zst) (done)
- Post-M9: installers — stage 3 (Windows installer, Inno Setup) (done)
- Release 0.9.1 (prepared)
- Post-M9: branding — logo and wordmark (stages 1–4) (done)
- Post-M9: branding — TUI wordmark, a lockup instead of a bare glyph (done)
- Post-M9: the mindfork.io site URL in project metadata (done)
- Post-M9: the Windows installer can provision the Python sandbox (done)
- Release 0.9.5 (prepared)
- Post-M9: demo screenshots — stage 1 (fixture, frame dumps, raster tool) (done)
- Post-M9: demo screenshots — stage 2 (the full set, the drift gate, README embeds) (done)
- Post-M9: demo screenshots — stage 3 (the interactive `mindfork demo`) (done)
- Post-M9: demo screenshots — stage 4 (SVG writer for mindfork.io) (done)
- Post-M9: demo screenshots — a uniform gallery and a richer hero (done)
- Post-M9: demo screenshots — the canvas padding measured in cells (done)
- Post-M9: the Windows installer shows the license and the disclaimer (done)
- Release 0.9.7 (prepared)
- Post-M9: the installer's legal pages speak Russian (done)
- Post-M9: the Windows installer moves to Inno Setup 7 (done)
- Post-M9: the binary/command renamed to `mindfork` (done)
- Release 0.9.8 (prepared)
- Post-M9: `artwork/` renamed to `assets/` (done)
- Post-M9: the dictionaries are copied more than once (done)
- Post-M9: a place for the user's own dictionaries (done)
- Post-M9: the release metadata — one product, one name, measured on both artifacts (done)
- Post-M9: the privacy policy in the wizard, the archive and the third translation (done)
- Post-M9: the dictionaries get a provenance record — and their licences (done)
- Post-M9: en_GB updated to V 4.0.9 — the licence stated, in the file itself (done)
- Release 0.9.9 (prepared)
- Post-M9: public release readiness — the audit and stage 1 (done)
- Post-M9: public release readiness — stage 3, the release pipeline (done)
- Post-M9: public release readiness — stage 4a, the ways a first run ends badly (done)
- Post-M9: public release readiness — stage 5a, the documents a stranger meets (done)
- Post-M9: public release readiness — stage 5c, the release pull request (done)
- Post-M9: the Cargo package becomes `mindfork` (done)
- Post-M9: public release readiness — stage 6, the flip (done)
- Post-M9: crates.io — the publish becomes a button the owner presses (done)
- Release 0.10.1 (prepared)
- Release 0.10.2 (prepared)
- Post-M9: the README's screenshots are the dark ones (done)
- Post-M9: `install.sh` — the release installs itself on a bare Linux box (done)
- Release 0.11.0 (prepared)
- Post-M9: `install.sh` failed on the first real pod — root without CAP_CHOWN (done)
- Release 0.11.1 (prepared)
- Release 0.11.2 (prepared)
- Release 0.12.0 (prepared)
- Release 0.13.0 (prepared)
- Release 0.14.0 (prepared)
- Release 0.14.1 (prepared)
- Post-M9: the animated demo — stage 1 (a reel played through the runtime, GIF and WebP) (done)
- Post-M9: the animated demo — stage 2 (drawn by the release, played by the site) (done)
- Post-M9: the animated demo — stage 3 (the Russian reel) (done)
- Post-M9: Scoop and the AUR — two package managers before winget (done)
- Post-M9: the demo's `note_save` card is a call the real tool could answer (done)
- Post-M9: macOS stage 1a — what a Mac needs to run right (done)
- Post-M9: macOS stage 2 — the release, `install.sh` and a Homebrew tap (done)
- Release 0.15.0 (prepared)
- Post-M9: the README leads with the self-model and plays the animation (done)
- Release 0.16.0 (prepared)
- Release 0.16.1 (prepared)
- Release 0.17.0 (prepared)
- Post-M9: macOS stage 3 — the rented day's tools (done)
- Post-M9: macOS stage 3 — the rented day (done)
- Post-M9: `install.sh --from` and a browser's download on a Mac (done)
- Post-M9: the rented Mac day's last findings — two documents, two tests (done)
- Release 0.18.0 (prepared)
- Post-M9: the release notes a local tag check writes are ignored (done)
- Post-M9: the macOS probe branch, frozen as a tag (done)
- Release 0.18.1 (prepared)
- Release 0.18.2 (prepared)
- Release 0.18.3 (prepared)
- Release 0.19.0 (prepared)
- Release 0.20.0 (prepared)
- Release 0.21.0 (prepared)
- Post-M9: Pillow 13 for the demo reel — a Python of the job's own (done)
- Release 0.22.0 (prepared)
- Release 0.23.0 (prepared)
- Release 0.23.1 (prepared)
- Post-M9: the screenshots' search icon on Linux — DejaVu Sans Mono as a fallback (done)
- Release 0.24.0 (prepared)
- Release 0.25.0 (prepared)
- Post-M9: the demo's profile is in the language of its content (done)
- Post-M9: block elements drawn as parts of their cells — the stills and the animation without lines in their bars (done)
- Release 0.26.0 (prepared)
- Post-M9: a crates.io build with a newer Rust without a deprecation warning (done)
- Release 0.26.1 (prepared)
- Release 0.26.2 (prepared)
- Release 0.26.3 (prepared)
- Release 0.26.4 (prepared)
- Release 0.27.0 (prepared)
- Release 0.28.0 (prepared)
- Release 0.28.1 (prepared)
- Release 0.28.2 (prepared)
- Post-M9: the web demo's ALSA pin moved to 0.5 — a superseded build loses its mirrors (done)
- Release 0.29.0 (prepared)
- Release 0.30.0 (prepared)
- Release 0.31.0 (prepared)
- Release 0.32.0 (prepared)
- Release 0.32.1 (prepared)
- Post-M9: every pinned download of the web demo gets a mirror (done)
- Release 0.32.2 (prepared)
- Release 0.32.3 (prepared)

### Post-M9: release engineering — stage 1 (CI pipeline + toolchain pin + license) (done)
- **The first stage of the "release engineering" track** (design plan
  [docs/history/release-engineering.md](../../docs/history/release-engineering.md), decision points confirmed by the
  user 2026-07-15; branch `feat/ci-pipeline`): versioning, changelog,
  CI, and data-schema versioning/migrations. Stage 1 closes out **CI** — before this,
  the `fmt`/`clippy -D warnings`/`test` gates relied on nothing but agent discipline, and
  **the Linux build wasn't checked at all** (development happens on Windows).
- **`.github/workflows/ci.yml`**: a `lint` job (ubuntu — `cargo fmt --check` +
  `cargo clippy --all-targets -- -D warnings`) and a `test` job (a matrix of
  `ubuntu-latest` + `windows-latest` — `cargo test`). `#[ignore]` smokes
  (engine/network/live model) are silently skipped without the env vars — CI needs no network or a live
  server. `Swatinem/rust-cache` caching, `concurrency` with
  `cancel-in-progress` by ref, triggers `pull_request` + `push:main`.
- **`rust-toolchain.toml`** — pinned to `1.96.0` + `rustfmt`/`clippy` (F4): the
  `-D warnings` gate would suddenly break on every new stable's new lints;
  toolchain upgrades are a deliberate separate PR.
- **`LICENSE`** (MIT, the file was added — the license was declared in `Cargo.toml` but the file
  didn't exist); CI + License badges added to the README header.
- **A platform-portability scan of the tests** (subagent, a very thorough scan of
  `src/`): **0 tests are able to fail Linux CI** — the code was written with Linux in
  mind (sorting for determinism, stripping the verbatim `\\?\` prefix, paired
  `#[cfg(windows)]`/`#[cfg(not(windows))]` variants, CRLF tolerance; spawns
  in tests gated by `cfg!(windows)`, `.exe` suffixes cross-platform via
  constants). The residual risk — a latent Linux-only clippy `-D warnings` hit
  (only checkable by an actual CI run; the key `cfg(not(windows))` branches
  were checked manually — gated correctly). No live engine run required
  (CI infrastructure, engine/memory/tools unaffected).
- Local gates on Windows are green: **1049 unit tests passed, 48 `#[ignore]`**,
  clippy `-D warnings`/fmt clean. Docs: [docs/history/release-engineering.md](../../docs/history/release-engineering.md).
- **Next:** stage 2 (`feat/versioning-changelog` — bump to `0.9.0`, `CHANGELOG.md`,
  version in help/logs), stages 3–4 (JSON/SQLite migrations, ADR 0006), stage 5
  (release pipeline), optional stage 6 (`cargo-deny`).

### Post-M9: release engineering — stage 2 (version 0.9.0 + CHANGELOG + showing the version) (done)
- **Stage 2** of the "release engineering" track
  ([docs/history/release-engineering.md](../../docs/history/release-engineering.md), branch
  `feat/versioning-changelog`): app versioning and the changelog.
- **Bump `0.1.0` → `0.9.0`** (`Cargo.toml` + `Cargo.lock`): a signal of "almost 1.0".
  `1.0.0` — once the track is proven in production (CI + migrations + a release
  pipeline), at which point "data survives upgrades" becomes a contractual promise (F1).
- **`CHANGELOG.md`** (Keep a Changelog 1.1, Russian): rubrics Added/Changed/
  Fixed/Removed/**Data** (storage formats and migrations get their own
  rubric)/Security; there's always an `[Unreleased]` section; comparison links to GitHub.
  Initial fill-in — the `[0.9.0]` section = a condensed retrospective of features by
  track (with a link to the CLAUDE.md journal for detailed history; the whole journal
  isn't carried over).
- **Showing the version**: `env!("CARGO_PKG_VERSION")` (compile-time, no
  parameter threading) in the **`F1` help overlay's title** (`⌨ Hotkeys · mindfork-rs
  v0.9.0`; the popup width isn't narrower than the title) and in the **startup log** (`tracing::info!`
  `version = …` next to `root = …`). `--version` already printed `CARGO_PKG_VERSION`.
- **Changelog discipline** codified in the process: a row in **AGENTS.md
  §4** (a user-visible effect / a data-format change → an entry in
  `[Unreleased]`) + a checklist item in the **PR template**.
- Pure infrastructure/UI — **no live engine run required**. Gates green;
  no tests exist for the help title's content (verified). Docs:
  [docs/history/release-engineering.md](../../docs/history/release-engineering.md).
- **Next:** stage 3 (`feat/json-schema-migrations` — a JSON version/migration framework,
  a downgrade guard, a pre-migration backup, ADR 0006), stage 4 (SQLite `user_version`),
  stage 5 (the `release.yml` release pipeline).

### Post-M9: release engineering — stage 3 (schema versions + JSON migrations) (done)
- **Stage 3** of the "release engineering" track
  ([docs/history/release-engineering.md](../../docs/history/release-engineering.md) §3.4, F7–F12; branch
  `feat/json-schema-migrations`): versioning the schemas of saved data and a migration
  framework so a binary upgrade never loses data. **ADR 0006**.
- **Per-artifact versions** (F7): `SETTINGS_SCHEMA`/`PROFILES_SCHEMA`/`CHAT_SCHEMA`/
  `DB_SCHEMA` (all = 1) — artifacts change at different rates, one global number
  would force "migrating" untouched files. `SETTINGS_SCHEMA` is pinned to
  `config::SCHEMA_VERSION` by a test (won't drift apart).
- **The framework — `shared/storage/schema.rs`** (pure, Value-level): types `Step`/
  `JsonArtifact`/`Assessment`, version detection is **structural** (no version field → 1,
  so existing files aren't rewritten), `assess`/`apply_steps`. The registry —
  `settings/profiles/chat_artifact()` (all current=1, empty steps; the engine is "in production" with
  empty migrations). **Orchestration — `features/data_migration.rs`** (not in `shared`:
  the pre-migration backup is `features::backup`, and `shared` can't depend on
  `features`, FSD): reads files as `Value` → gates → backup → apply+control-parse+
  atomic write. `main.rs` calls `data_migration::run` before opening storage (TUI +
  the CLI `import`). A deviation from the design doc (there everything lived in `schema.rs` inside
  `Storage::open`) — for FSD and zero churn at `Storage::open`'s test sites; recorded
  in ADR 0006.
- **Downgrade guard** (F10): data from a newer app version (`detect > current`)
  → **the app refuses to start**, with a localized message (not "read it best-effort").
- **Hardened reads** (F11): a corrupt `settings.json`/`profiles.json` → the app refuses to start
  (previously — silent defaults that then overwrote the `.bak`); a corrupt `chats/<id>.json`
  → skipped with a `warn`, the file untouched (previously one corrupt file crashed the
  entire startup — hardcoded in `json.rs::load_chats`).
- **Pre-migration backup** (F9): a non-empty plan → one backup (reusing
  `backup::create_backup` → `backups/pre-migrate-<date>.zip`) before any write; a backup
  failure → the migration doesn't start. Dormant while every schema stays at 1.
- **Bump policy** codified (F12, `schema.rs` + AGENTS.md §4): additive — no
  bump (as before, `#[serde(default)]`); breaking — a bump + a step + a golden fixture +
  a CHANGELOG entry (the "Data" rubric).
- **Localization**: 5 `migrate.err.*` keys (ru+en); migration logs stay Russian (file
  logs, not localized, i18n §2.3). **Tests**: the framework against a synthetic artifact at current=2
  (assess/apply/downgrade/step-fail); the orchestrator against a tempdir (a no-op with no backup,
  downgrade→refusal, a corrupt settings→refusal, a corrupt chat→skip, a live migration+backup+write).
  **1060 unit tests green** (+11), 48 `#[ignore]`, clippy `-D warnings`/fmt clean.
  No live engine run required (storage infrastructure); **a manual run on a copy of
  real data (226+ chats) is a recommended pre-merge step**. Docs: ADR 0006,
  spec §5.2/§12, architecture §7.
- **Next:** stage 4 (`feat/db-schema-migrations` — `PRAGMA user_version` + steps in
  transactions, a shared pre-migrate moment with JSON), stage 5 (the release pipeline).

### Post-M9: release engineering — stage 4 (SQLite schema migrations) (done)
- **Stage 4** of the "release engineering" track
  ([docs/history/release-engineering.md](../../docs/history/release-engineering.md) §3.4; branch
  `feat/db-schema-migrations`): versioning and migrating the SQLite schema on top of
  stage 3's framework. **ADR 0006** (extended).
- **`PRAGMA user_version`** as the DB schema version (`DB_SCHEMA = 1`). `db/mod.rs::migrate`
  rewritten to be version-aware: (1) **additive DDL** (`CREATE … IF NOT EXISTS`, extracted into
  `baseline_ddl`) runs **every time** — this is the mechanism for adding tables/indexes to
  an existing DB without a bump (the additive policy from F12); (2) a fresh/existing DB
  (`user_version = 0`) gets stamped with baseline version **1** (not a data migration — no backup
  needed); (3) breaking **steps** (`DB_STEPS`, empty for now) are run by the runner
  `apply_db_steps` — **each in its own transaction along with the `user_version` update**,
  rolled back entirely on failure; (4) downgrade (`user_version > DB_SCHEMA`) — a protective `bail`.
- **A shared pre-migrate moment for JSON+SQLite** (no second backup): `data_migration::run`
  peeks at `db::peek_user_version` before opening storage (a downgrade guard with
  a localized message, the `data.db` file) and factors in `db::needs_step_migration` when
  deciding on a **shared** backup; the actual DB migration runs later in `Db::open`. **The SQLite backup
  API isn't needed**: at backup time the DB isn't open yet (quiescent), so zipping its files
  (`data.db`+`-wal`+`-shm`, already in `create_backup`) is consistent. A deviation from the design doc
  (which suggested `rusqlite::backup`) — justified by the quiescent state.
- **Existing DBs** (today at `user_version = 0`) get stamped with 1 on the first run
  (no backup/messages — data untouched). `DB_STEPS` is empty → no real DB migrations/
  backups yet (dormant, like JSON).
- **Tests**: baseline stamps a fresh DB with 1 + idempotency of a repeated `migrate`;
  downgrade → `bail`; `peek_user_version` (no file → 0); `needs_step_migration` (empty);
  `apply_db_steps` — a successful step commits (+a table, version 2) and a failing one **fully
  rolls back** (no table, version unchanged); `run` → refusal when the DB's `user_version`
  is from the future. **1067 unit tests green** (+7), 48 `#[ignore]`, clippy `-D warnings`/fmt
  clean. No live engine run required; **a manual run on a copy of a real `data.db`
  (stamping 0→1) is a recommended pre-merge step**. Docs: ADR 0006, spec §12.2,
  architecture §6/§7.
- **Next:** stage 5 (`feat/release-pipeline` — `release.yml` on a tag, archives+sha256,
  a schema-version manifest in the backup zip, AGENTS.md §6 "Release"), optional stage 6 (`cargo-deny`).

### Post-M9: release engineering — stage 5 (release pipeline + backup manifest) (done)
- **The final stage** of the "release engineering" track
  ([docs/history/release-engineering.md](../../docs/history/release-engineering.md) §3.5; branch
  `feat/release-pipeline`). The track is complete (stages 1–5; optional stage 6 — `cargo-deny`).
- **`.github/workflows/release.yml`** (trigger — a `v*` tag): the `build` job (a matrix of
  `windows-latest` + **`ubuntu-22.04`** — old glibc 2.35) builds `cargo build
  --release --locked` and uploads the binary as an artifact; the `release` job (ubuntu, `contents:
  write`) downloads both, **packs on Linux** (which has both `tar` and `zip` — avoiding
  Windows shell differences) into `mindfork-rs-vX.Y.Z-x86_64-{windows.zip,linux.tar.gz}`
  (the binary + README/CHANGELOG/LICENSE/install), computes `sha256sums.txt`, extracts
  the notes = the `[X.Y.Z]` section of the CHANGELOG (`awk`), `gh release create --verify-tag`.
- **A schema-version manifest in the backup zip** (`features/backup.rs`): `BackupManifest`
  (`app_version` + `SchemaVersions{settings,profiles,chat,db}` + `created_at`) is written as the
  entry `manifest.json` in every archive (`create_backup`); on unpacking it's **not
  extracted** into the root (it's metadata, not data — `extract_archive` skips it).
  `read_manifest` reads it (None — an old backup). `mindfork restore` warns
  (localized, `backup.warn.newer_manifest`) when `is_newer_than_current` — a copy from
  a newer app version (data intact; the startup downgrade guard still
  protects it).
- **AGENTS.md §6 "Release"**: a release checklist (a release PR bump+CHANGELOG → merge → the
  user tags → `release.yml` → an artifact smoke) + the condition for promoting to `1.0.0`.
- **Tests**: the manifest in the archive + `read_manifest` round-trip; `is_newer_than_current`;
  None for an archive with no manifest; restore doesn't extract the manifest into the root. **1071
  unit tests green** (+4), 48 `#[ignore]`, clippy `-D warnings`/fmt clean. Both workflow
  YAMLs valid. `release.yml` is only checkable by an actual tag (doesn't trigger on a PR)
  — **the first `v0.9.0` tag after merging** will be its live run + an artifact
  smoke. Docs: CHANGELOG, AGENTS §6, install.md.
- **Next (groundwork, out of the track):** the first `v0.9.0` tag; promotion to `1.0.0`; optional
  `cargo-deny` (stage 6); self-update/installers/musl — see release-engineering.md §5.

### Post-M9: release engineering — stage 6 (cargo-deny) + dictionaries in the release (done)
- **Optional stage 6** of the "release engineering" track (F6) + a release
  pipeline tweak; branch `feat/cargo-deny-release-dicts`.
- **`cargo-deny` dependency audit**: `deny.toml` (advisories/licenses/bans/sources)
  + `.github/workflows/audit.yml` (**weekly `cron` + `workflow_dispatch`, NOT on
  `pull_request`** → doesn't block merges, advisory mode). `EmbarkStudios/cargo-deny-action@v2`.
  Run locally (`cargo-deny 0.20.2`): licenses/bans/sources — ok (the license
  allowlist checked against the dependency graph); of the advisories, **`anyhow` (RUSTSEC-2026-0190, an unsound
  `Error::downcast_mut`) — a direct dependency, fixed by bumping `1.0.102 → 1.0.103`**
  (the floor in Cargo.toml raised); 4 unfixable transitive ones via `syntect`
  (yaml-rust/bincode unmaintained, quick-xml ×2 DoS — RUSTSEC-2024-0320/2025-0141/
  2026-0194/2026-0195) added to `ignore` with a rationale (syntect parses **its own
  built-in** syntaxes/themes, not user input → the risk doesn't materialize; revisit on a
  syntect upgrade). Principle: fix what we control, document what we ignore among the
  unfixable transitive ones. `cargo deny check` green.
- **Spellcheck dictionaries in the release**: `release.yml` puts `dictionaries/*.aff`+`*.dic`
  (`en_US`/`en_GB`/`ru_RU`, ~5 MB) into the archive as **`data/dictionaries/`** — a portable
  layout the app reads next to its binary → **spellcheck out of the box** in
  the release too (not just in dev via `build.rs`). Kicks in from the **next**
  tag onward (the published `v0.9.0` doesn't include the dictionaries — re-release if desired).
- **Clarified stale comments**: the dictionaries have **been in the repo for a while**
  (6 files checked in, no `.gitignore` entry) — comments fixed in `build.rs`, CLAUDE.md (the entry
  below), AGENTS.md §6 (archive contents). The old "not part of the repo (.gitignore)"
  comments were stale info.
- Pure infrastructure/docs + a patch-level dependency bump — **no live engine run
  required**. **1071 unit tests green** (anyhow 1.0.103 API-compatible), 48
  `#[ignore]`, clippy `-D warnings`/fmt/`cargo deny check` clean. The `audit.yml` YAML
  valid (doesn't trigger on a PR — runs via `workflow_dispatch`/`cron` after a merge).
- **The "release engineering" track is fully closed** (stages 1–6 + the v0.9.0 release +
  the plan in `docs/history/`).

### Post-M9: installers — research + stage 1 (code prerequisites) (done)
- **A new "installers" track** (the order: Windows msi/exe + Linux deb/rpm/
  pkg.tar.zst; at install time — choosing the interface language and the data
  location, see `defaults.json`; code signing left open). **Research** —
  [docs/history/installers.md](../../docs/history/installers.md) (three parallel web surveys
  based on primary sources, July 2026): Windows — **Inno Setup 6.7.x (exe)**, not MSI (every
  "special" requirement is a stock `CreateInputOptionPage`/`CreateInputDirPage`/
  `SaveStringsToUTF8File`/the official `Russian.isl`; MSI would be days-to-weeks of workarounds);
  Linux — **nfpm** (one YAML → all three formats), a layout of `/usr/lib/mindfork-rs/` +
  a symlink at `/usr/bin` (on Linux `current_exe` resolves a symlink to the real path — the app's
  path resolution works **with no code changes**); deb/rpm/pacman are non-interactive → on
  Linux the app determines the language from the OS locale. **Code signing**: without signing,
  SmartScreen reputation resets with every release, and even EV no longer gives instant reputation;
  options are — SignPath Foundation (free, public OSS), Certum Open Source
  (~€69/€29, for individuals), Azure Artifact Signing ($9.99/mo, restricted geography).
  **Decision points R1–R9 confirmed by the user 2026-07-16 per the recommendations; signing (R8)
  deferred** — the repo is private, there's no site/logo/icon (revisit when
  preparing for a public launch). Research branch — `docs/installers-research`.
- **Stage 1 "code prerequisites"** (branch `feat/installed-mode-prereqs`) — three additive
  changes preparing the app for an installed (not portable) look; no migrations
  (`#[serde(default)]`), engine/memory unaffected.
  - **P1 — a dictionary fallback next to the binary.** `dict::load` gained a parameter
    `bundled_dir: Option<&Path>`: dictionaries are looked up first in the data root (`dict_dir`),
    then in the portable layout `exe_dir/data/dictionaries` (`Paths::
    bundled_dictionaries_dir`, from a new field `Paths.exe_dir`). A pair already loaded
    from the root **isn't** reloaded from bundled (`loaded: HashSet` by base name —
    a user dictionary of the same name wins); in portable mode bundled ==
    dict_dir → the second pass is a no-op. Before, with `mode=system`/`path`, there were no
    dictionaries in the data root → spellcheck silently disabled; now bundled picks them up
    (where the installer/package puts them). Shared logic factored into `load_dir(dir, selected, loaded,
    dicts)`. Threaded through `SpellLoader`/`runtime::run`/`run_loop` → `main.rs`
    (`paths.bundled_dictionaries_dir()`).
  - **P2 — auto-detecting the language from the OS locale.** `Defaults.default_language:
    Lang` → `Option<Lang>` (`#[serde(default)]` → None when the field is absent; a deb/rpm
    package writes only `{"mode":"system"}`). `Paths::resolve` resolves
    `default_language.unwrap_or_else(i18n::detect_os_language)`; `detect_os_language`
    delegates to the pure `lang_for_locale(Option<&str>)` (the primary subtag `ru*`→Ru, else
    En; testable) over `sys_locale::get_locale()` (a new dependency `sys-locale`,
    cross-platform, pure Rust). Resolved **before** CLI parsing (the peek phase), so the
    language is always concrete → `cli_lang` simplified to `settings.unwrap_or(default_language)`
    (`defaults_present`/`Defaults::marker_present` removed, `resolve() -> Self` with no
    bool). Only changes fresh installs' behavior (previously — always Ru when the field is
    absent). Closes the roadmap groundwork item "Detect language from the OS locale".
  - **P3 — `defaults.json` tolerates a UTF-8 BOM** (`strip_bom` before the whitespace check
    and parsing — precedents `rag_ingest::read_text`, the LameLLaMA importer). An installer/
    editor could write the file with a BOM → the app would crash on startup.
- **Tests**: paths (an Option language with the field present/absent/a legacy fallback; BOM;
  `bundled_dictionaries_dir` None in `with_root`); dict (bundled supplies
  missing ones; a root dictionary wins over bundled with no duplicate); i18n
  (`lang_for_locale` — subtags/None); main (`cli_lang` — settings ∨ resolved).
  **1077 unit tests green** (+6), 48 `#[ignore]`, clippy `-D warnings`/fmt clean.
  **Live run**: engine/memory unaffected; against the real binary confirmed the
  peek phase (`--version`/`--help` localized), **BOM tolerance** (`defaults.json` with a
  BOM + `mode:system` → starts fine), and refusal on a corrupt `defaults.json` (exit code 1).
  A full TUI dictionary smoke is interactive (needs a terminal); the logic is covered
  by the unit test `bundled_dir_supplies_missing_dictionaries`.
- **Next:** stage 2 `feat/linux-packages` (nfpm → deb/rpm/archlinux + a CI install
  smoke), stage 3 `feat/windows-installer` (Inno Setup), optional stage 4 "Signing"
  (deferred). Playbook/layout/DoD — `docs/history/installers.md` §8.

### Post-M9: installers — stage 2 (Linux packages deb/rpm/pkg.tar.zst) (done)
- **Stage 2** of the "installers" track (`docs/history/installers.md` §4, §8; branch
  `feat/linux-packages`, **stacked on `feat/installed-mode-prereqs`** — the packages put
  dictionaries at `/usr/lib/mindfork-rs/data/dictionaries`, found via P1's fallback from
  stage 1). Packaging/CI only — the app's source code untouched (zero increase in
  unit tests, engine/memory unaffected).
- **`packaging/nfpm.yaml`** — one nfpm config → **three formats** (`--packager
  deb|rpm|archlinux`; nfpm handles all three, cargo Arch tooling doesn't cover it).
  Layout §4.2: the real binary at `/usr/lib/mindfork-rs/mindfork-rs` + `defaults.json`
  (`{"mode":"system"}`, `type: config|noreplace` → an edit survives an upgrade) + dictionaries
  at `/usr/lib/mindfork-rs/data/dictionaries/` + a **symlink** at `/usr/bin/mindfork-rs`
  (`type: symlink`) + docs at `/usr/share/doc/mindfork-rs/`. `defaults.json` can't
  go in `/usr/bin` (FHS); the symlink layout works **with no code changes** —
  `current_exe()` on Linux resolves `/proc/self/exe` to the real path, the app
  finds the neighboring `defaults.json`/dictionaries. Dependencies set by hand (nfpm doesn't compute them):
  deb — `libc6 (>= 2.35)`, rpm/arch — nothing (glibc is in the base; the stack is rustls +
  bundled SQLite + x11rb).
- **`packaging/linux/build-packages.sh`** — stages the binary into `dist/stage/` and runs
  nfpm three times with the conventional names (`mindfork-rs_X.Y.Z-1_amd64.deb`,
  `-X.Y.Z-1.x86_64.rpm`, `-X.Y.Z-1-x86_64.pkg.tar.zst`). One shared script for CI and local use.
- **CI**: (1) a new **`packaging.yml`** (on `pull_request`/`push:main`, touching
  `packaging/**`, + `workflow_dispatch`): the `build` job (cargo build --release → nfpm
  via the goreleaser apt repo → 3 packages as an artifact) + the `smoke` job (a matrix of
  containers `ubuntu:24.04`/`fedora:latest`/`archlinux:latest`: installs the package via its own
  package manager, checks the layout/symlink/`defaults.json`, runs `mindfork-rs
  --version` **as a regular user** — the peek phase creates no directories). This is
  the CI install smoke (validated on a PR — the only way to check nfpm/
  containers since development happens on Windows). (2) **`release.yml`** gained the job
  `linux-packages` (from the ready `bin-linux` via the same script) + `release` now
  `needs: [build, linux-packages]` and puts the packages into `dist/` (they end up in
  `sha256sums.txt` and the GitHub Release).
- **The idiomatic Arch path — groundwork**: `.pkg.tar.zst` on Releases for `pacman -U` exists; an AUR
  `mindfork-rs-bin` (PKGBUILD + .SRCINFO from Releases) — a separate small step after
  the first package release.
- **Checks**: `cargo fmt/clippy/test` unaffected (no code changes; **1077 unit tests**
  same as stage 1); the nfpm/both workflow YAML valid (structure/types `config|noreplace`/
  `symlink`/paths verified). **Live run**: nfpm and the container installs **can't be
  reproduced locally on Windows** — `packaging.yml` runs them on a PR (building packages +
  an install smoke across three distros); that's the stage's DoD verification.
- **Next:** stage 3 `feat/windows-installer` (Inno Setup), optional stage 4 "Signing"
  (deferred by the user).

### Post-M9: installers — stage 3 (Windows installer, Inno Setup) (done)
- **Stage 3** of the "installers" track (`docs/history/installers.md` §3.3, §8; branch
  `feat/windows-installer`, **linear stack on `feat/linux-packages`** — both stages
  edit `release.yml`, the linear `1→2→3` chain avoids a file conflict; builds
  on P1/P3 from stage 1: writes `defaults.json` with a UTF-8 BOM and puts dictionaries next to the binary).
  Packaging/CI only — the app's source code untouched.
- **`packaging/windows/mindfork.iss`** — Inno Setup 6.7.x, exe format (not MSI: every
  requirement is a stock Inno feature). Two **custom wizard pages**:
  "Application language" (radio buttons Russian/English, `CreateInputOptionPage(Exclusive)`) and
  "Data location" (radio buttons: the standard OS folder / portable / a custom folder
  via `CreateInputDirPage`). The choice is written to `{app}\defaults.json` at `ssPostInstall`
  (`{"mode":…,"default_language":…}`, `SaveStringsToUTF8File` — with a BOM, dropped by P3;
  Cyrillic paths in the JSON are escaped). **Not overwritten on upgrade**
  (`if not FileExists` + `ShouldSkipPage` hides both pages if `defaults.json`
  already exists). A bilingual UI: `[Languages]` en+`Russian.isl` (the official one), page
  text via `[CustomMessages]` with `ru.`/`en.` + `CustomMessage()`. Per-user, no UAC
  (`PrivilegesRequired=lowest` + `…OverridesAllowed=dialog`, `{autopf}`→
  `%LOCALAPPDATA%\Programs`); the portable option is hidden when installing per-machine
  (in Program Files you can't write data next to the exe). Dictionaries — at `{app}\data\
  dictionaries` (reserved by P1). The uninstaller cleans up only `defaults.json` +
  the installed files; user data (`%APPDATA%`/portable) is untouched.
  **The file is saved as UTF-8 with a BOM** — otherwise Inno on an en-US runner corrupts the
  Cyrillic.
- **CI**: (1) `packaging.yml` gained a `windows-installer` job (a Windows runner):
  installs Inno via choco, **compiles the `.iss` with a stub binary** — validates the
  `.iss` syntax and the Pascal `[Code]` on a PR (a real build isn't done here; locating
  `ISCC.exe` is resilient to Inno 6/7's version/path). (2) `release.yml` gained a job
  `windows-installer` (compiles the real `setup.exe` from the ready `bin-windows`);
  `release` now `needs: [build, linux-packages, windows-installer]` and puts
  the installer into `dist/` (→ `sha256sums.txt` + the GitHub Release).
- **Fix for the `{app}` crash in `ShouldSkipPage` (found via a live GUI run).** The first version
  checked for an upgrade via `ExpandConstant('{app}\defaults.json')` — but `{app}` isn't
  initialized yet at the wizard-page-display stage, and expanding it crashed **any
  interactive install** into a "Runtime error: An attempt was made to expand the
  "app" constant before it was initialized" dialog. A silent install **didn't** catch this
  (`ShouldSkipPage` isn't called during it; `CurStepChanged`/`ssPostInstall` uses
  `{app}` correctly by then) — so the bug only showed up on the GUI path. Fix: the path via
  `AddBackslash(WizardDirValue) + 'defaults.json'` (the directory field's current value,
  valid during the wizard). Lesson: **a silent install doesn't substitute for a live GUI
  run** for Inno `[Code]` that depends on `{app}`/pages.
- **Checks**: no Rust code → **1077 unit tests** as in stages 1–2, fmt clean;
  both workflow YAMLs valid. **Live run — GO** (a real **Inno Setup 6.7.3** on
  the dev machine): (1) the `.iss` **compiles** (`ISCC.exe` — the Pascal `[Code]`, all
  `[Files]`, `SourcePath` paths, Cyrillic) → `setup.exe`; (2) **the GUI wizard launches
  with no crash** — the `TWizardForm` window "Setup - mindfork-rs version 0.9.0", no Runtime
  error dialog (before the fix, that's the only thing that appeared); (3) **a silent install**
  (`/VERYSILENT /CURRENTUSER /LANG=en`) writes `defaults.json` via the wizard code — exactly
  `{"mode":"system","default_language":"en"}` (BOM `EF BB BF`, dropped by P3);
  (4) **the "custom folder" mode (`mode:path`)** verified by exercising the same `[Code]`
  (`DataPage`=custom + a Cyrillic path) → `{"mode":"path","path":"C:\\Users\\…\\
  <cyrillic-folder>\\sub","default_language":"ru"}` — **the `\`→`\\` escape** (`JsonEscape`),
  **Cyrillic** (UTF-8), `/LANG=ru`→`"ru"`; (5) **the installed binary reads** both
  `defaults.json` variants (`--version`→`0.9.0`, exit 0 → the JSON is valid, the `system`/`path`
  modes resolve — a full installer↔app round trip); (6) **an upgrade doesn't
  overwrite** `defaults.json` (a repeat install with `/LANG=ru` on top → the file stayed
  `…"default_language":"en"`); (7) **a clean uninstall** (files, the HKCU
  Uninstall registry entry, the shortcut). All test artifacts removed. (8) **A live GUI wizard + screenshots**
  (`Graphics.CopyFromScreen` over the `TWizardForm` rect): both custom pages render
  correctly in **both locales** — "Application language" (radio buttons
  Russian/English) and "Data location" (system/portable/custom
  folder), the title "Setup - mindfork-rs version 0.9.0". **Clicking GUI controls wasn't
  automated**: Inno's controls (custom VCL) aren't in the UI Automation tree, and Win32
  `SendMessage` blocks synchronously — navigation went via the Enter key (the default
  button), the `mode:path` choice was verified by exercising `[Code]` via a silent install.
- **The "installers" track — complete** (stages 1–3: research + code prerequisites +
  Linux packages + the Windows installer; the plan moved to `docs/history/installers.md`).
  Optional stage 4 "Signing" deferred by the user (private repo, no site/icon). Groundwork:
  a winget manifest (portable zip until signing), an AUR `mindfork-rs-bin`, an MSI for GPO/Intune
  if demand arises.

### Release 0.9.1 (prepared)
- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.9.1`): bumped `Cargo.toml` `0.9.0 → 0.9.1` (+
  `Cargo.lock`), `CHANGELOG.md` — `[Unreleased]` → `[0.9.1] — 2026-07-18`, a
  fresh empty `[Unreleased]` opened, comparison links updated. The `v0.9.1`
  tag is applied by the user after the merge (the agent doesn't push
  tags/`main`).
- **Packages and the installer were already wired into the release** (the
  "installers" track, stages 2–3): `release.yml` contains the
  `linux-packages` (nfpm → deb/rpm/pkg.tar.zst) and `windows-installer` (Inno
  Setup → `setup.exe`) jobs, both listed in the publishing job's `needs`,
  artifacts are copied into `dist/` and end up in `sha256sums.txt` and the
  GitHub Release. No pipeline code changes were needed — only the endpoints
  were cross-checked: the `.iss` writes to `dist/*.exe` (matching the upload
  path) and accepts `/DAppVersion`; `build-packages.sh` +
  `packaging/nfpm.yaml` are in place. **v0.9.1 is the first tag that actually
  carries the packages/installer**: they landed in the pipeline only after
  `v0.9.0` (the published 0.9.0 doesn't include them, nor the spellcheck
  dictionaries).
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D
  warnings` / `cargo test` green — **1157 unit tests, 53 `#[ignore]`**. No
  live run needed (version + docs, app code untouched). Along the way: within
  `[0.9.1]` two duplicate "Fixed" sections were merged and the section order
  brought in line with what's declared in the CHANGELOG header; the test
  count and the date in the "## Status" header were refreshed (previously
  1128/50 from 2026-07-17).

### Post-M9: branding — logo and wordmark (stages 1–4) (done)
- **A new "branding" track** (design doc [docs/branding.md](../../docs/branding.md)):
  bring the `assets/` directory to full-fledged branding — portable assets,
  a brand guide, a packaging icon, a TUI logo, a wordmark in the docs.
  Forks R1–R7 confirmed by the user on 2026-07-18: **R2** — the logo in the
  help overlay's header (`F1`), **R3** — leave the interface palette
  **untouched** (`accent` carries the meaning "activity"; the logo is drawn
  in the brand colors), **R4** — `.desktop` with `Terminal=true`; R5–R7 per
  the recommendation (no CLI banner, `assets/` is the single source,
  AppStream — future work).
- **Stage 1 `feat/brand-assets`** — assets committed to git + a wordmark
  repair. **Key finding**: all six `mindfork-wordmark*.svg` carried
  `<text class="wm">` **with no `<style>`, `font-family`, or `font-size`**
  (the classes were never defined anywhere — the stylesheet block was lost
  during export), i.e. they rendered in a default serif font. Adding
  `font-family` wouldn't have helped: a viewer (GitHub, someone else's
  browser, a Linux viewer) doesn't have the needed monospace font. **The
  text was converted to outlines** (`<path>`) — the SVGs are self-contained.
  The typeface was reconstructed from the reference `wordmark-example.png`
  by **fitting metrics** (letter boundaries → font metrics, least squares):
  **JetBrains Mono ExtraBold** (SIL OFL 1.1), size 277.7 px, tracking
  −0.035 em. The reconstruction matches the reference **pixel-for-pixel** —
  word width 1249 px and the "icon → text" gap 213 px in both, individual
  letter widths diverging ≤3 px out of ~140 (anti-aliasing); a confirming
  detail — the descender of `o`/`d` (−10 font units) predicts their bottom
  edge exactly at the measured 348 px. The font was found locally (bundled
  with PyCharm) — no download needed; the `.ttf` isn't checked into the repo
  (needed only for regeneration). Added `assets/build-wordmarks.py` (a
  generator; the palette, tracking, and lockup proportions are constants)
  and `assets/README.md` (a brand guide: palette, glyph geometry, metrics,
  usage rules). The `viewBox` values were tightened to the actual content
  (`219.9×48` instead of `340×80` etc.) — the previous values assumed a size
  twice the reference and never rendered correctly; the vertical lockup was
  redrawn (word width = 2× the icon — no reference exists for it, and at the
  horizontal proportions the composition was bottom-heavy). The wordmark was
  placed in the README header (`<picture>` + `prefers-color-scheme`,
  falling back to the light variant; wrapped in an `<h1>` with `alt`,
  keeping the heading accessible).
- **Stage 2 `feat/windows-icon`** — the `.exe` icon via the **`winresource`**
  crate (a fork of the abandoned `winres`) from a ready-made `mindfork.ico`.
  **A double gate in `build.rs` is required**: the crate is declared under
  `[target.'cfg(windows)'.build-dependencies]`, and for **build**
  dependencies `cfg` is evaluated by the **host** — on a Linux host the
  crate is absent, and referencing it wouldn't compile; hence
  `#[cfg(windows)]` gating by host (is the crate present) **plus**
  `CARGO_CFG_TARGET_OS` by target (is the icon needed). Consequence:
  cross-compiling Linux → Windows won't embed the icon — a `cargo:warning`
  is printed there (the normal path is unaffected: the release workflow
  builds Windows on a windows runner). A failure to embed doesn't break the
  build (`cargo:warning`) — the app must still build on a machine without
  the Windows SDK. `SetupIconFile` and `WizardSmallImageFile` were added to
  `.iss` (`assets/mindfork-wizard-small.png`, 138×140 — the size for the
  modern style, a white background under Inno's white header);
  `UninstallDisplayIcon` and the `[Icons]` shortcuts picked up the icon on
  their own.
- **Verified live**: `rc.exe` from the Windows SDK was found, the build
  produced no warnings; the icon was **extracted** from the built `.exe` and
  from `setup.exe` — both identical, carrying exactly the brand colors
  `#09090b`/`#5c6370`/`#c25a27`; the `.iss` compiled; the wizard was
  screenshotted (icon in the title bar + logo in the page header; the
  install was **not** actually run). **The worry "Inno 6 only accepts BMP"
  wasn't confirmed** — a test compile of both formats succeeded, PNG was
  chosen (35× lighter: 1.6 KB vs. 58 KB). `cargo deny check` —
  `advisories/bans/licenses/sources ok` (winresource pulls in 7 build-only
  crates: the toml stack + winnow). **1157 unit tests green** (count
  unchanged — the crate's own code untouched), 53 `#[ignore]`, clippy/fmt
  clean.
- **Stage 3 `feat/linux-desktop-entry`** — an application-menu entry and
  theme icons: `packaging/linux/mindfork-rs.desktop` (**`Terminal=true` is
  mandatory** — the app is a TUI, stdout is occupied by the interface;
  without it, launching from the menu would close the window instantly;
  localized `GenericName`/`Comment`/`Keywords` for ru) + `nfpm.yaml`:
  `.desktop` into `/usr/share/applications`, six raster icons into
  `hicolor/<N>x<N>/apps` and an SVG into `hicolor/scalable/apps` — all under
  the name `mindfork-rs` (must match the `Icon=` key). The `packaging.yml`
  smoke was extended with checks for the presence/content of `.desktop` and
  all icons; `desktop-file-utils` is installed on Ubuntu/Fedora so the stock
  `desktop-file-validate` **actually runs**, rather than being skipped by a
  `command -v` check. `Chat` is **deliberately absent** from the categories
  — per the spec it requires a primary `Network` category, otherwise the
  validator warns. No cache-refresh scriptlets were added: Debian (the
  `update-icon-caches` trigger) and Fedora (a file trigger on `hicolor`)
  handle it themselves. Checked as far as possible locally on Windows (the
  YAML is valid, every `src` path in `contents` exists, `.desktop` is UTF-8
  without a BOM, LF-only, a primary category is present); actual `nfpm`/
  installs in containers aren't reproducible on Windows — validated by
  `packaging.yml` on the PR.
- **Stage 4 `feat/tui-logo`** — a logo drawn in terminal cells. New
  `widgets/logo.rs`: a pair of vertical pixels is encoded as one cell (both
  halves the same color — `█`; different — `▀` with `fg`/`bg`; one — `▀`/`▄`
  **with no background**, so as not to drag in a solid backdrop). The size —
  bounded **by the ink** (x 3…13, y 2…14 → 10×12 pixels = **10 columns × 6
  rows**; the height is even, so half-blocks line up exactly), rather than
  the full 16×16 grid with empty margins. Colors — **fixed brand RGB, not
  from the palette** (R3): the logo isn't retinted by the theme. The glyphs
  `█`/`▀`/`▄` fall within WGL4 → conhost compatibility mode needs no
  separate substitution (like `█` for the scrollbar and `▌` for the rails).
  Placement — as the first content block of the help overlay (`F1`, whose
  title already carries the version → de facto an "About" screen, so no new
  key was needed), but **only when there's spare height**: the hotkey list
  is long (33 entries, a popup ~35 rows), so when there's no room the logo
  isn't drawn at all — the hotkeys aren't pushed around and no extra scroll
  appears (the same degradation as the scrollbar and Mermaid).
- **A "code ≡ asset" gate**: a test parses the `<rect>` elements from
  `assets/mindfork-icon-transparent.svg` and cross-checks them against the
  `GLYPH` table in the code — the asset and the code won't silently drift
  apart (the technique mirrors i18n key-parity and `LABEL_CAP`).
  **Mutation-tested**: editing one constant fails the test with a clear
  message. **1164 unit tests green** (+7: 5 for the widget — including "only
  WGL4 glyphs" and "every row has a stem" — and 2 for showing/hiding in the
  help screen), 53 `#[ignore]`, clippy `-D warnings`/fmt clean. No live run
  needed (pure UI, `TestBackend`).
- **The "branding" track (stages 1–4) is complete.** Future work: a large
  `WizardImageFile` for the installer's "Finished" page, AppStream metainfo
  (R7), a CLI ASCII banner (R5 — decided against).

### Post-M9: branding — TUI wordmark, a lockup instead of a bare glyph (done)
- **A refinement of stage 4 based on user feedback** (branch
  `feat/tui-lockup`): the help overlay's header (`F1`) had a **centered glyph
  with no word and no top breathing room** — it read as a standalone image
  glued to the frame. Now there's a **horizontal lockup** (glyph + the word
  `mindfork`), left-aligned, with breathing room above and below.
  Assets/packaging untouched; changes only in `widgets/logo.rs` and
  `screens/chat/popups.rs`.
- **The wordmark is a custom pixel font, not the SVG.** Reusing
  `assets/mindfork-wordmark*.svg` isn't possible: the text there **has been
  converted to outlines** (stage 1, §2 of branding.md) — there's nothing to
  rasterize them with in the terminal. So `logo.rs` gained a `#`/`.` matrix
  per letter (`WORDMARK`, 8 glyphs for the word), drawn with the same
  half-blocks as the icon. The lettering mirrors the brand (JetBrains Mono
  ExtraBold): lowercase, descenders on `d`/`f`/`k`, **2-pixel strokes** — the
  same weight as the icon's bars (its grid also uses 2-unit bars). The
  result — 52 columns × 4 rows; the lockup as a whole — **65×6**.
- **Proportions taken from the brand metrics, not eyeballed**
  (`assets/README.md`): word height = `0.5227 × S`, where `S` is the
  **icon size** (16) → ≈ 8 pixels = 4 rows vs. 6; the baseline
  (`0.7418 × S`) → the word's bottom sits **one row above** the icon's
  bottom (`WORDMARK_TOP_ROW = 1`); the gap `0.3608 × S` is measured from the
  icon's **bounding box**, but we draw only the ink (x 3…13), so in the
  terminal it comes out to `0.3608 × 16 − 3` ≈ **3 columns**. Letter
  spacing — 1 column.
- **A fix from feedback on the first version** (too much air on the right;
  `i` twice as heavy as the other letters) — **one root cause**: the
  fraction `0.5227` was taken from the icon's **ink** height (12), not the
  icon size (16), so the word came out 6 pixels tall instead of 8. At 6
  pixels, 2-pixel strokes don't fit (an x-height of 4 leaves no gap inside
  `o`/`d`), and the font ended up effectively 1-pixel wide — thin next to
  the chunky glyph; `i` was the only letter with a proper 2-pixel stem,
  hence its "double width". Fixing the height to 8 unlocked the correct
  weight: the word became ExtraBold like the brand, and along the way grew
  from 48 to 65 columns — the air on the right shrank from ~26 to ~7 columns
  (against a popup width of ~76). Both complaints closed with one fix.
- **A second fix from feedback — `f`**: its hook (ascender height) and
  crossbar (x-height) sit right next to each other, with no separating row
  left in the budget — the 2-pixel hook merged with the crossbar into a
  solid block. The hook was made **1-pixel**: it lands in the top half of
  the cell (`▀`), the bottom half is empty → a gap shows, and the crossbar
  stays at x-height, on the same row as the top bars of `n`/`o`/`r` (an
  alternative — dropping the crossbar to the middle of the x-height — would
  have preserved the hook's weight but broken the overall baseline). `f`
  was widened 5 → 6 columns so the hook could be two columns wide (`▀▀`) and
  read clearly.
- **`mind`'s color comes from the palette, and this doesn't violate R3.**
  `fork` stays the fixed brand accent (`#c25a27`), while in the brand `mind`
  is "text on dark"/"text on light" (exactly why separate `-dark`/`-light`
  variants were set up), i.e. a color derived from the background. We take
  `palette.text` → a single lockup is correct in both themes, while the
  signature colors stay on-brand. The glyphs `█`/`▀`/`▄` are WGL4, so
  conhost compatibility mode still needs no separate substitution.
- **Left alignment** on the same margin as the hotkey list (two spaces),
  plus a blank line above (breathing room from the frame) and below. The
  mark reads as a block header and shares a vertical axis with the hotkeys.
  The block grew from `LOGO_ROWS + 1` = 7 to `LOCKUP_ROWS + 2` = 8 rows.
- **The show gate was extended to width**: previously only height was
  checked. The popup width under the lockup is **deliberately not
  stretched** (the popup is sized by the hotkey list) — when `width <
  LOCKUP_COLS + margin + padding`, the mark isn't drawn at all. The same
  hard degradation as the scrollbar and Mermaid. The order of computations
  in `render_help` was reordered: width first, then the decision on the
  mark (it depends on width), then the popup height.
- **The invariant "the word fits within the glyph's height" is a `const`
  assertion**, not a test: editing the font or `WORDMARK_TOP_ROW` in a way
  that would make `lockup_lines` silently clip the word's bottom rows
  **fails the build**. The "code ≡ SVG" gate for the icon (stage 4) stays
  intact.
- **Tests**: font integrity (the word is exactly `mindfork`, matrices are
  rectangular, no empty letters, no stray characters); word size and
  separate coloring of `mind`/`fork`; the lockup doesn't touch the icon (the
  first `LOGO_COLS` columns match byte-for-byte) and places the word
  **only** in its own 3 rows; `uses_only_wgl4_block_glyphs` extended to the
  lockup; the help-screen test rewritten from "there's orange somewhere" to
  positional — the stem sits exactly on the hotkey list's margin (i.e. the
  mark is left-aligned, not centered), "fork" is to the right of the icon.
  Test trap: `Span::content.len()` is **bytes**, and block glyphs are 3
  bytes wide (measure width via `chars().count()`); and `╭` appears in the
  buffer for the chat's own panels at column 0 — the popup's corner is
  taken as the rightmost one. **1167 unit tests green** (+3), 53
  `#[ignore]`, clippy `-D warnings`/fmt clean.
- **No live run needed** (pure UI without an engine/memory; covered by
  `TestBackend`). The composition was checked against a dump of the
  rendered popup in both locales (ru/en): the word reads correctly, the
  lockup fits within the popup width with margin (65+6 vs. ~78).

### Post-M9: the mindfork.io site URL in project metadata (done)
- **The domain `mindfork.io` was registered** (2026-07-26) for a future project
  site. It was already in the `F1` "About" dialog (`credits::SITE_URL`); this
  change carries it into the places that have a genuine **"project homepage"**
  slot, where the repository URL had been standing in. Branch
  `chore/release-0.9.4` (started as `chore/site-url`).
- **Where it went**: the Windows installer's `AppPublisherURL`
  (`packaging/windows/mindfork.iss` — surfaces in "Apps & features"); nfpm's
  `homepage` (→ deb `Homepage:` / rpm `URL:` / pacman `url`); the standard
  `homepage` field in `Cargo.toml` (was absent entirely); a README badge in the
  brand accent `#c25a27`; a header line in `docs/install.md` (that file ships
  inside the packages and the Windows install directory); and a footer on every
  GitHub Release page (`release.yml`).
- **Every actionable link deliberately stayed on GitHub** — the site does not
  exist yet, so a dead link must never be the only way to get help or a
  download. The installer's other two ARP links were **split** for exactly this
  reason: `AppSupportURL` → `/issues`, and a new `AppUpdatesURL` → `/releases`
  (both previously pointed at the bare repo root).
- **An audit of the repo URL found nothing else to convert**: all remaining
  occurrences are legitimately GitHub-specific (CHANGELOG `/compare/` links, the
  CI badge, the Releases download link, `Cargo.toml`'s `repository`,
  `credits::REPO_URL`, and — in a research doc — a *different* repo, the
  crossterm fork). The one homepage slot left is **outside the codebase**:
  GitHub's own repo "Website" field (`gh repo edit --homepage`), which is the
  user's to set.
- **The crate URL was deliberately NOT added anywhere user-facing.** The name
  `mindfork` is still free (verified against the registry API — 404), but the
  package is `mindfork-rs`, so claiming it is a packaging decision, not a URL
  edit: either a full rename (which renames the binary and ripples into the
  installer, nfpm layout, `.desktop` `Exec=`, the `/usr/bin` symlink, docs and
  CI artifact names) or `name = "mindfork"` + `[[bin]] name = "mindfork-rs"`.
  Until it is published, a crates.io version badge or a `cargo install mindfork`
  line would render **broken**; recorded as a roadmap item instead.
- **Release-notes footer** (`release.yml`): the body was just the CHANGELOG
  section; it now ends with the site + the install guide **pinned to the tag**
  (so instructions travel with the release they describe). Appended after the
  empty-notes fallback, so it is present on both paths; the repo URL is built
  from `GITHUB_SERVER_URL`/`GITHUB_REPOSITORY` rather than hardcoded. The step
  also `cat`s the composed notes into the job log.
- **Verification**: the `.iss` was **compiled** with real `ISCC.exe` 6.7.3 (an
  unknown directive is a compile error — that is the meaningful check for
  `AppUpdatesURL`); the release step was simulated against the real
  `CHANGELOG.md` on both the normal and the fallback path. **Gate green**: 1294
  unit tests, 59 `#[ignore]`, clippy/fmt/`cyrillic_scan` clean. No live engine
  run needed (metadata/docs only; the sole Rust change is a doc comment).
- **A false alarm worth recording**: the first simulation appeared to show the
  CHANGELOG extraction failing and falling back to a bare `Release vX.Y.Z.`
  — a would-be significant pre-existing bug. It was an artifact of the
  reproduction: a quoted heredoc collapsed `\\[` to `\[`, turning the awk regex
  into a character class. `od -c` against the real file showed the workflow has
  the correct double backslash, and re-running with bytes extracted verbatim
  from `release.yml` produced the section correctly. **The release notes were
  never broken.**

### Post-M9: the Windows installer can provision the Python sandbox (done)

- **Asked for directly**: an optional deployment of the Wasmer sandbox during
  installation — a checkbox on Windows, and "check whether the Linux packages can
  take such a parameter; if not, leave it as is". Branch
  `feat/installer-sandbox-option`. A simple task by AGENTS.md §1 (packaging
  configuration, no cross-layer contract, no new dependency), so no design doc —
  the two genuine forks went to the user instead (**decided 2026-08-07**, both as
  recommended: the "Additional tasks" page, and a failed download must not fail
  the install).
- **Nothing in the app changed, and that is the point**: `sandbox setup` has been
  a self-contained CLI command since ADR 0005 §4, and the installed binary is a
  console app — so the installer only has to launch it. A `[Tasks]` checkbox
  (`installsandbox`, `unchecked`) gates one `[Run]` entry. **No `runhidden`**: the
  console window Windows opens for a console binary *is* the progress display for a
  multi-minute download. **`runasoriginaluser`** matters for a per-machine install
  — Setup is elevated then, while `mode: system` resolves to a per-user data
  directory, so without it the sandbox would land in the elevating admin's
  `%APPDATA%`. A non-zero exit code of a `[Run]` entry is ignored by Inno, which is
  exactly the agreed failure behaviour: the sandbox is optional and re-runnable.
- **Left off by default deliberately**, matching `tools.python_enabled=false`
  (ADR 0005 §5): "enabled but not provisioned" is worse than "not installed", and
  enabling the tool stays a deliberate step. One consequence worth knowing — Inno
  **remembers the previous install's task selection** per AppId in the registry, so
  on an upgrade the box is pre-ticked for someone who chose it before. Correct and
  cheap: `sandbox setup` is idempotent and skips assets already present.
- **The measurement overturned my assumption, and it was load-bearing.** I had
  written into the script's comment that `[Run]` runs *after*
  `CurStepChanged(ssPostInstall)` — "verified, not assumed" — and then verified it,
  with a stub `mindfork-rs.exe` that logs whether `defaults.json` exists at the
  moment it is launched. It logged **`defaults_exists=false`** while the file was
  in the installed directory afterwards: Inno processes `[Run]` entries **before**
  `ssPostInstall`. Left alone, the sandbox would have been downloaded into the
  *default* data directory rather than the one picked on the "Data location" page —
  silently, since `sandbox setup` would succeed either way. Fixed by moving the
  write to **`AfterInstall: WriteDefaults`** on the binary's `[Files]` entry (files
  are necessarily installed before `[Run]` can launch one), which is a single call
  site rather than two; the procedure's body is unchanged and its
  `if not FileExists` guard already made it idempotent.
- **Two smaller traps, both found by compiling rather than by reading**: a `{ }`
  Pascal comment containing an app constant in braces **closes early** at that
  constant's `}` (syntax error — the block comment is now `//` lines, with the
  reason recorded); and a test path containing `"` is rejected by Inno's own
  directory-field validation, so `JsonEscape`'s quote-escaping is unreachable
  defence in depth (Windows forbids `"` in a path at all).
- **Linux — genuinely infeasible, for three independent reasons**, so the packages
  are unchanged: deb/rpm/pacman install **non-interactively** (no checkbox and no
  prompt to offer — debconf has no rpm/pacman counterpart); maintainer scripts run
  **as root** while `sandbox_dir()` is `<data root>/sandbox` and the packages ship
  `mode: system`, i.e. `~/.local/share/mindfork-rs/sandbox` — root cannot provision
  it for the installing user, and there is no system-wide fallback for the sandbox
  the way there is for dictionaries (P1); and downloading ~300 MB from a postinst
  is against packaging norms and breaks offline installs. An env-var "parameter"
  (`MINDFORK_INSTALL_SANDBOX=1 apt install …`) would clear only the first
  obstacle. Documented in install.md so the question isn't re-litigated.
- **Verified against the real Inno Setup 6.7.3** on this machine (no live model
  run is required by AGENTS.md §3 — packaging configuration, no engine, memory,
  tool or provider path is touched; there is no Rust change at all, so the suite
  stands unchanged at **1835 unit tests**, 76 `#[ignore]`). Since the change moved
  the *proven* `defaults.json` path, every previously-verified behaviour was
  re-confirmed through the new call site, with the stub binary standing in for the
  real one: the task selected → `[Run]` fires with `sandbox setup` and now sees the
  finished `defaults.json`; **no task → it does not run at all** (opt-in honoured);
  an upgrade → the existing `defaults.json` is preserved (still `ru` after
  re-installing with `/LANG=en`) and the entry runs once; `/LANG=ru` → the language
  branch writes `"ru"`; the "Another folder…" branch → `mode: path` with
  backslashes escaped and a Cyrillic path intact, **and the sandbox run saw that
  custom path**, which is the whole point of the ordering fix; uninstall → clean.
  The first "no task" run was a **false failure worth recording**: it reported the
  sandbox running unasked, because an earlier test install of the same AppId was
  never uninstalled and Inno restored its remembered task selection — the retest
  from a genuinely clean registry state passed.
- **The checkbox itself was looked at, not just asserted**: the real wizard was
  driven to "Select Additional Tasks" and screenshotted in **both** locales — the
  new box sits under "Create a desktop shortcut", unchecked, reading
  *Install the Python sandbox (downloads ~300 MB)* and its Russian counterpart
  (`SandboxTask` in `[CustomMessages]`). Automating that turned up a detail worth keeping for the
  next time: Inno 6 **disables the Welcome page by default**, so the tasks page is
  three pages in, not four, and `/CURRENTUSER` is needed to skip the install-mode
  dialog that `PrivilegesRequiredOverridesAllowed=dialog` puts first.
- **Deliberately not done**: removing `<data>/sandbox/` on uninstall. It sits
  inside the data root the uninstaller promises not to touch (in portable mode,
  right next to the user's chats), and it is re-downloadable rather than ours to
  delete — noted in the script's comment so the omission reads as a decision.
- **Follow-up asked for after the first review: the checkbox now also enables the
  tool** (`tools.python_enabled`), so ticking it gives a working `python_exec`
  rather than a provisioned sandbox the user then has to go and switch on. The
  label says both, since it changes a security-relevant setting. **ADR 0005 §5
  amended** (2026-08-07) — the default and the invariant are unchanged; what moved
  is *where* the deliberate act can be taken.
- **The installer deliberately does not write it.** `python_enabled` lives in
  `settings.json` — user data, in a data root whose location only `Paths::resolve`
  knows (system/portable/path) — so writing it from Pascal would mean
  re-implementing that resolution *and* risking an existing config. Instead the CLI
  grew `sandbox setup --enable-python`, which the `[Run]` entry passes: it reuses
  the real path resolution, and because the flag is applied **past the `?`** on
  `setup(...)`, a failed download leaves the tool off — ADR 0005 §5's "enabled but
  not provisioned is worse than disabled", preserved by construction rather than by
  a comment. Long-form flag only: it changes a security-relevant setting, so it
  should be spelled out at the call site.
- **Reading the startup path first caught a trap worth recording.** `run_tui` seeds
  `interface.language` from `defaults.json` **only when `settings.json` is absent**
  (`main.rs`, axis B). So a CLI that *creates* `settings.json` during installation
  would have silently discarded the language the installer had just asked the user
  for — the wizard's own choice, lost by the step meant to help. `enable_python_tool`
  therefore mirrors that seeding, and carries the other precaution the app takes
  before writing user data: **`data_migration::run` first**, so a `settings.json`
  from a newer version is refused instead of being read leniently and saved back
  **without the fields this build cannot see** (ADR 0006 F10).
- **Mutation testing earned its keep three times over here**, and two of the three
  first attempts were *my tests being wrong*, not the code: (1) the language
  assertion was **vacuous**, because `Paths::with_root` defaults to `Ru` — the same
  value `AppConfig` deserializes to — so it passed with the seeding removed; fixed
  by a `#[cfg(test)] with_default_language` builder. (2) The "already enabled →
  don't rewrite" test compared bytes of a file this program had itself written, and
  a rewrite reproduces those bytes exactly; it only became able to fail once the
  fixture was a **hand-written minimal config** that a rewrite would expand. (3) The
  corrupt-config test never exercised the migration guard at all — `load_config`
  errors on corrupt JSON by itself; the guard's real job is the **downgrade** case,
  which is *valid* JSON, so it needed its own test. A fourth lesson, mechanical: the
  first two attempts at that mutation silently patched the **wrong call site**
  (`data_migration::run` appears three times with identical indentation), so the
  mutation must be anchored on the enclosing function signature.
- **Verified against the real binary and the real dev data root**, not only in
  tests: `--enable-python` took `python_enabled` **false → true** while leaving
  `interface.language` and `max_tool_rounds` untouched; a plain `sandbox setup` left
  it **false** (the opt-in default holds); and the run was idempotent against an
  already-provisioned sandbox. The dev config was backed up and restored.
- **Follow-up, spotted by the user while the installer was being tested**:
  English sat *second* on the "Application language" page, and now leads — matching
  the `[Languages]` order. A two-line change with a trap in it: `WriteDefaults`
  mapped `SelectedValueIndex = 0` to `'ru'`, so reordering the two `Add` calls
  alone would have **inverted the language written into defaults.json** while
  looking correct on screen. The indices are now named (`EnLangIndex`/`RuLangIndex`,
  the pattern the data-location page in the same file already used), so the order
  and the mapping can no longer drift apart. The **pre-selected** option is
  unchanged and still follows the language the wizard is running in, not the list
  order. No CHANGELOG entry — the order of two radio buttons is below what a
  release note serves.
- **Verified in both directions** (silent installs: `/LANG=ru` → `"ru"`,
  `/LANG=en` → `"en"` — the assertion that fails if the mapping inverts) and by
  looking at the page in both locales: English first, with Russian still
  pre-selected in the Russian wizard. Getting that picture needed two workarounds
  worth keeping: the session's desktop input had become unavailable, so the wizard
  was advanced with **`PostMessage(BM_CLICK)`** instead of `SendKeys` (it needs no
  focus, and unlike `SendMessage` it doesn't block), and captured with
  **`PrintWindow`** instead of `CopyFromScreen` (it renders the window straight
  into a DC, so it works with no access to the screen). Also learned the hard way:
  the options on a `CreateInputOptionPage` are **not** child radio-button windows —
  Inno owner-draws them inside one `TNewCheckListBox` — so enumerating controls
  finds nothing and a picture is the only way to read that list.

### Release 0.9.5 (prepared)
- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.9.5`): bumped `Cargo.toml` `0.9.4 → 0.9.5` (+ `Cargo.lock`),
  `CHANGELOG.md` — `[Unreleased]` → `[0.9.5] — 2026-08-09`, a fresh empty
  `[Unreleased]` opened, comparison links updated. The `v0.9.5` tag is applied by
  the user after the merge (the agent doesn't push tags/`main`).
- **MINOR, not PATCH**: while at `0.x` a MINOR carries features (AGENTS.md §6),
  and the section is dominated by them — Grok (xAI) as a fourth cloud provider,
  history compression (`/compact`, the automatic trigger, the read-back tools),
  chat file attachments and their semantic index, chat content search
  (`Ctrl+F`/`Ctrl+G`) and in-feed search, the MCP server editor with
  machine-bound env secrets and config import, `youtube_watch`,
  password-protected backups, dangerous-tool confirmation, `/reindex`, and the
  `DISCLAIMER.md` shipped with every archive and package.
- **The `[Unreleased]` section was consolidated on the way in.** It had grown
  over ~40 merged PRs into **13 rubric blocks** (Added ×4, Changed ×3, Fixed ×5,
  Security ×1); they were merged into one rubric each, in the order the CHANGELOG
  header declares (Added / Changed / Fixed / Removed / Data / Security) — the same
  clean-up the `0.9.1` release did. This is not cosmetic: `release.yml` publishes
  that section **verbatim** as the GitHub Release body (the `awk` extractor between
  `## [ver]` and the next `## [`), so a reader of the release page would otherwise
  meet "Fixed" five times. One item was also in the wrong rubric — the
  `youtube_watch` transcript, an addition sitting under "Fixed" — and moved to
  "Added" next to the tool it extends.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **1962 unit tests, 84 `#[ignore]`**; the documentation gates
  (`cyrillic_scan`, `link_check`, `doc_index_check`) green too. No live run needed
  (version + docs, app code untouched). The version in CLAUDE.md's "## Status"
  header was refreshed; the test count and date there were already current.

### Post-M9: demo screenshots — stage 1 (fixture, frame dumps, raster tool) (done)
- **The screenshot problem for the public opening**: captures of a real session
  would expose private conversations, and hand-made screenshots rot as the app
  evolves — the standing answer to rot here is a gate, not discipline. Design
  plan [docs/history/demo-screenshots.md](../history/demo-screenshots.md)
  (in `docs/` while the track ran); forks confirmed by
  the user 2026-08-10: interactive `mindfork demo` adopted as stage 3, capture
  set = chat / chat list / settings twice (Model+**Tools** — the latter added
  by the user as the best single showcase) / self-model, **Dark+Light x EN**,
  rot control = a drift-gate unit test. Branch `feat/demo-screenshots-mvp`.
- **Everything stays test-side** — the release binary gains no capture surface:
  `features/demo` is a code-generated showcase conversation (GFM table, bash
  block, Mermaid flowchart, LaTeX, expanded thoughts, a `note_save` tool card)
  with fixed ids and timestamps; `shared/shot` captures a rendered `Buffer` to
  JSON (per-cell symbol/RGB/modifiers; wide glyphs emitted once with their
  span; named-ANSI mapped to xterm values; canvas constants live next to the
  palettes in `theme.rs`); `app/demo_shots` holds the recipe (`ChatScreen`,
  `set_settings(Dark, En)`, `Ready` server statuses, `TestBackend` 116x44) and
  the `#[ignore]` regenerator writing `assets/screenshots/dumps/`.
- **`tools/screenshots.py`** (Pillow + fontTools — the `build-wordmarks.py`
  third-party precedent): glyphs are placed by grid cell, so the dump's
  geometry is authoritative and font metrics cannot drift the layout;
  JetBrains Mono is probed the wordmark script's way (system fonts, JBR
  bundles), with cmap-routed symbol fallbacks (Segoe UI Symbol/Emoji, Segoe
  UI, DejaVu); 2x supersampling; a glyph no font covers is a **named WARNING
  and exit 2**, not silent tofu. First catch: `U+1D65` (subscript v from
  `$M_{kv}$`) — in Segoe UI, absent from JetBrains Mono and Segoe UI Symbol.
- **What the render-look-adjust loop caught** (three rounds): a Mermaid branch
  draws ~17 rows tall, so the first fixture pushed the table and the thoughts
  off-frame — the conversation was recomposed until the final exchange fits
  one viewport; the status bar wraps at 110 columns and fits at 116; and a
  needle phrase (`"from the hardware"`) word-wrapped across rows, failing
  `contains` over row-joined text while perfectly visible — the joined-rows
  trap (lessons §2), needles are single-line-safe now.
- **Guards on the recipe**: determinism (two captures serialize byte-equal),
  grid coverage (every row's widths sum to the frame width), and an on-screen
  assertion for the showcase content (title, thoughts, table verdict,
  flowchart node, tool card) — a fixture edit that scrolls the subject out of
  frame fails the build instead of shipping a screenshot of nothing. The
  drift gate proper (fresh render vs committed dumps) is stage 2.
- **Tests**: 1971 unit green (+9: 4 capture, 2 fixture, 3 recipe), 85
  `#[ignore]` (84 live smokes + the new dump regenerator, which is not a live
  test — it needs no server, only deliberate invocation). **No live run**:
  capture is render-only, touching no engine/memory/tool path (AGENTS.md §3).
- **What the Sonar gate caught on the PR** (new-code security rating C → gate
  red): two `pythonsecurity:S8707` — the new *agentic workflows* path-injection
  rule: `--dumps`/`--out` flowed from argparse into `read_text`/`mkdir`
  unvalidated. Fixed by canonicalize-and-confine to the repository
  (`under_repo()`: `Path.resolve()` + `is_relative_to(REPO)` — not a
  `startswith` prefix, the partial-traversal pitfall the rule documents; the
  refusal names the path and the base). Alongside it: S3776 (`render()`
  cognitive complexity 34 → split into `cell_colors`/`draw_cell`/`render`,
  verified byte-identical output) and S1172 (a genuinely dead `size`
  parameter). The rule class is LLM-era and will meet every future
  path-taking tool script — recorded in lessons §1.

### Post-M9: demo screenshots — stage 2 (the full set, the drift gate, README embeds) (done)
- **Go received on the stage-1 hero shot** (2026-08-11 user session); branch
  `feat/demo-screenshots-set`. This stage delivers the rest of the confirmed
  matrix: chat list, settings twice (Model/server + Tools), self-model — each
  in Dark and Light, ten dumps and ten PNGs total.
- **The fixture grew organs** (`features/demo`): nine chat summaries with
  fixed dates (the showcase chat active on top), a mid-life self-model
  (summary, three goals in two states, a user model, three dated
  observations), a managed-llama.cpp `AppConfig` consistent with the hero
  conversation (same model, same 16k context), and a "Gaia" profile with the
  base tools enabled.
- **Recipes at per-screen heights** (hero 116x44; panels hug content —
  list 22, settings 30, self-model 24: empty terminal makes a poor gallery).
  The Tools section is reached by two `Tab` key events (`SECTIONS` order),
  and the showcase test pins the destination by content ("Agentic loop",
  "Wasmer sandbox"), so a section-order change cannot silently capture the
  wrong pane. First needle guess ("note_save") was wrong and instructive:
  the Tools section is global switches and parameters; per-tool toggles live
  under Profiles.
- **The drift gate** (`committed_dumps_match_the_code`, an ordinary test):
  renders the whole matrix fresh and compares byte-for-byte with the
  committed dumps; a missing file is a failure, not a skip; `\r\n` from
  git eol translation is normalized; the failure message names the first
  differing line and the two regeneration commands instead of printing two
  hundred-kilobyte JSONs at each other.
- **Raster tool**: `.ttc` collections handled (explicit face index for
  Pillow and fontTools), Yu Gothic / Noto CJK appended to the fallbacks —
  the coverage warning caught `U+FF0B` (fullwidth plus, the F3 screen's
  "add goal" affordance) covered by no Latin fallback.
- **The hero dump survived the refactor byte-identical** (capture gained a
  height parameter; `git status` stayed silent on `chat-dark-en.json`) — the
  artifact the user approved is exactly the artifact shipped.
- **README**: a theme-aware hero `<picture>` (dark/light PNGs switched by
  `prefers-color-scheme`) plus a `<details>` gallery of the other four, and
  a stated promise next to them: screenshots are generated from code and a
  gate fails the build when they drift. `assets/screenshots/README.md`
  documents the two-command regeneration.
- **Tests**: 1972 unit green (+1: the drift gate; the determinism, grid and
  showcase guards now sweep the whole matrix), 85 `#[ignore]` unchanged.
  **No live run** — render-only, no engine/memory/tool path (AGENTS.md §3).
- **What the Sonar gate caught on the PR** (new-code duplication 13% > 3%,
  zero issues): `chat_summaries()`'s eight per-chat constructor calls,
  exploded by rustfmt into identical multi-line blocks, formed a **sliding
  self-duplicate** — the same file matched itself seven lines apart over a
  49-line window. The fix is shape, not content: the rows became a
  `#[rustfmt::skip]` data table (one row per line, the canonical use of the
  attribute) mapped through a single constructor call site, leaving CPD no
  ten-line window to match. Verified value-identical the cheap way: the
  drift gate stayed green with zero dump changes.

### Post-M9: demo screenshots — stage 3 (the interactive `mindfork demo`) (done)
- **The track''s last planned stage** (design plan moved to
  [docs/history/demo-screenshots.md](../history/demo-screenshots.md) with this
  PR — the track is complete; stage 4, an SVG writer for the site, is
  deliberately deferred and recorded in the roadmap). Branch `feat/demo-mode`.
  The ask: "try the app without downloading a model" — the real TUI on seeded
  data with a scripted engine, touching nothing outside a temp folder.
- **Un-gating, minimally**: `shared/api/mock` compiles into the release binary
  now, but only `cycling` — the demo''s constructor — is un-gated;
  `scripted`/`sequence`/`cancellable` stay `#[cfg(test)]` pointwise (clippy
  itself insisted: a constructor nothing outside tests calls is dead release
  code). `MockSupervisor` stays test-only; the demo gets its own ~50-line
  `DemoSupervisor` (chat/impersonation = the scripted backend, embed =
  `MockEmbedder`, everything `Ready` synchronously) instead of inheriting
  test machinery.
- **`MockBackend::cycling(scripts, delay_ms)`**: rotates scripts endlessly
  (`sequence` runs dry into empty turns — wrong shape for a conversation) and
  paces chunks (18 ms) so streaming looks like streaming. Replies are
  **self-contained by design**: a background call (impersonation, regenerate)
  may consume a script out of turn, so no reply depends on which question
  preceded it — each says something true about the app, and the first one
  names what it is (the close-the-door rule, lessons §4).
- **Provisioning is the fixture, promoted**: `demo::provision` seeds config
  (engine `external` with model name `demo (mock engine)` — the feed header
  caption becomes the honest demo marker for free; the status-bar chip the
  plan sketched was rejected as new UI surface for one word), the "Gaia"
  profile (fixed id now, plus a greeting so a fresh chat also says what the
  demo is), the showcase chat, eight filler chats with real two-message
  excerpts (titles/dates shared with the list capture via one `ROWS` table),
  and the seeded self-model for `F3`.
- **`main` boots it before the real root is touched**: the `demo` arm branches
  ahead of `ensure_dirs`/logging, gets its own temp root
  (`%TEMP%/mindfork-demo-<pid>`), skips the single-instance guard (a demo may
  run next to the real app), data migration (the root is born current) and
  `MINDFORK_*` env overrides (the environment belongs to the real app), and
  removes the root on clean exit. The shared launch core was extracted as
  `launch_tui(paths, supervisor, apply_env, loc)` — `run_tui` and `run_demo`
  are now two thin wrappers over it.
- **Verification**: the whole loop runs headlessly in
  `orchestrator/tests/demo.rs` — a provisioned root bootstraps onto the
  showcase chat, a user message streams the self-describing reply, a second
  message gets a *different* one (cycling, not repetition). Provisioning is
  pinned complete and idempotent; CLI parsing and both help pages are tested;
  the capture drift gate stayed green throughout — the new profile fields
  (id, greeting) provably moved no pixel of the committed set. **1977 unit
  tests green (+5), 85 `#[ignore]`.** No live-model run (the engine is the
  mock by definition); the one thing only a human can judge — the demo in a
  real terminal — is the review step: `cargo run -- demo`.

### Post-M9: demo screenshots — stage 4 (SVG writer for mindfork.io) (done)

- **The deferred vector half of the screenshot pipeline** (deferred by the
  demo-screenshots plan until the site could set the sizes and themes it
  must serve; shipped with the website track's S4, branch
  `feat/screenshots-svg`). `tools/screenshots.py` gained `--format
  png|svg|both` (default both) and a `render_svg`: merged background
  rects, one `<text>` per row with a `<tspan>` per same-style run,
  classes for bold/italic/underline/strikethrough, solo middle-anchored
  tspans for wide and fallback-font cells — the vector cousin of the raster
  path's centered fallback drawing. The `<style>` is scoped under the
  root id, so a copy inlined into a page cannot leak rules into it; the
  font arrives by `@font-face` reference (`--svg-font-base`, default
  `/fonts/` — the site serves its own woff2).
- **Two measured traps.** Pillow's px-hinted `getlength("0")` said 10.0
  where the font's true advance is 9.6 (0.6 em at 16 px) — browsers lay
  glyphs out unhinted, so a grid built on 10.0 would leave every long run
  landing short of its cells; the grid now comes straight from the font
  tables (`hmtx`/`hhea`/`head`), and every multi-cell run also
  carries `textLength` as insurance against a viewer substituting a
  font with a different advance. And glyphs outside JetBrains Mono's
  coverage (`✦`, `⚒`) render from the viewer's fallback fonts — exact
  on the PNG, viewer-dependent in SVG; accepted, since the PNG remains the
  byte-exact reference.
- **Outcome**: 8–17 KB per frame against the PNGs' 100–400 KB, crisp at
  any zoom. PNG stays the README format — GitHub cannot load fonts into an
  embedded SVG. The consuming side (inlining, theme pairing) is the
  website journal's S4 entry.

### Post-M9: demo screenshots — a uniform gallery and a richer hero (done)

- **The gallery panels now share one height** (branch
  `feat/screenshot-polish`). The site's 2×2 `shot-grid` was showing four
  windows of three different heights (22/30/30/24 rows) — visibly ragged.
  The per-screen "hug the content" heights are replaced by one
  `PANEL_H = 30`, and 30 is not arbitrary: the settings **Tools** section —
  the richest capture — fills its parameter area exactly at that height, so
  any shared height had to be at least 30, and anything more re-opens the
  empty-rows problem the old constants existed to avoid.
- **The fixture was stocked to meet the height instead of padding frames
  with void.** The chat list grew from 9 to 22 dialogs — 13 new filler rows,
  each with a real two-message excerpt (`ROWS`/`ROW_BODIES` stay one
  index-aligned table), so the interactive demo's list, search and export
  gained content too, and 22 fills the 30-row list area to the last row.
  The self-model grew to five goals (two completed), three traits, three
  interests and six observations. The Model/server capture now shows
  speculative decoding configured (`draft-simple`, a 1B draft at
  `-ngld 99`) — the four draft fields fill the section's trailing rows,
  and the demo world stays coherent: the chat list holds the
  "Speculative decoding: draft models" conversation that recommends
  exactly this setup.
- **The hero got a fuller diagram and a live input box.** The two-branch
  flowchart (six bare edge rows, asymmetric slashes) became a three-branch
  context tree — `8k → Q6_K / 16k → Q5_K_M / 32k → Q4_K_M` — the same
  13 rows, but symmetric and generalizing the table above it instead of
  restating it (the LaTeX cache-rule line is now its caption). The label
  wordings were **brute-forced against `mermaid-text`**: node centering
  depends on exact label widths, and one character more ("cache headroom"
  for "KV headroom") bends the middle leg into a `┌─┘` jog — a comment in
  the fixture pins the constraint. The input box now holds a
  typed-but-unsent follow-up about the 1B draft (`INPUT_DRAFT`), seeded
  into `showcase_chat().draft` too, so `mindfork demo` opens mid-thought
  exactly like the screenshot.
- **One trap found live: the screens render dates in local time.** A
  narrative segment stamped 21:55 UTC displayed `[2026-07-31]` on the
  regenerating machine (UTC+3) but would display `[2026-07-30]` on CI
  (UTC) — the drift gate red on one side or the other. Fixture timestamps
  that reach a rendered date now stay mid-day UTC (recorded in
  lessons §2). Related: the self-model screen lists the narrative
  newest-first **by insertion**, so the vec must append in chronological
  order or the visible dates scramble.
- **The quality gate then measured the fixture's shape, and won.** The PR's
  first analysis failed on **24.7% new-code duplication (bar ≤ 3%)** with
  every literal in the file different — because Sonar's Rust CPD compares
  **normalized** tokens (`jscpd`, which compares exact tokens, reports 0%
  on the same two files), so five `goal(…)` blocks, six `segment(…)`
  blocks and 21 same-shape tuple rows are all sliding self-duplicates;
  and because the bar is a *density*, the same shapes that sailed through
  the big stage-1–3 PRs blew past 3% on this small one. The fix moved the
  bulk data out of token space entirely: the chat rows, the Q/A excerpts,
  the goals and the narrative are now four flat raw-string tables (one
  string literal = one token) parsed by `ts`/`table_lines`/`rows`/`bodies`
  — ~30 unique lines replacing ~150 structurally repeated ones — and the
  showcase-needle arrays became one-line match arms. The **drift gate is
  what made the refactor safe**: the committed dumps never changed, so
  green meant the parsed tables reproduce the old values byte for byte.

### Post-M9: demo screenshots — the canvas padding measured in cells (done)

- **The renders carried too wide a mat** (branch `fix/screenshot-padding`).
  `tools/screenshots.py` framed every capture in a flat 24 px of canvas
  background, and it read as unnatural in both places the images actually
  live: on GitHub the README embeds the PNG at `width=900` on a page whose
  background is not the app's, so the mat is a visible border; on
  mindfork.io the SVG is scaled to the width of the site's terminal chrome
  (~1.1×), so the mat grew with it and left the app's own frame floating
  inside the window.
- **The default is now one character cell** (`PAD_CELLS = 1`, ~10 px at the
  default 16 px size) — computed from the font's true advance rather than
  written as a pixel constant, so it stays proportional at any `--size`.
  `--pad` still overrides it. One cell is what a terminal leaves around its
  grid, which is the thing these images are pretending to be. The hero PNG
  goes 1150×994 → 1122×966.
- **The dumps did not change, so the drift gate stayed green** — this is a
  rendering-side change only, and the images were regenerated from the
  committed dumps (`python tools/screenshots.py`, `python
  tools/site_sync_assets.py`, `zola build`).
- **A regeneration trap worth writing down: JetBrains Mono is not installed
  on every machine that has to re-render.** The TTFs are deliberately not
  vendored, and probing found nothing here. The woff2 faces the site serves
  (`site/static/fonts/`) are the *full* family, not a subset, so
  `fontTools` (plus `brotli`) decompresses them back into TTFs for
  `--font-dir`. Proof that this is faithful and not merely plausible:
  re-rendering at the old `--pad 24` from those faces reproduced all ten
  PNGs and all ten SVGs **byte for byte**. The set uses no bold-italic
  cell, so the missing fourth face costs nothing.
- **Verification.** The whole SVG delta is the shift: every `x`/`y` moved by
  exactly −14 and the root box by −28, with the text and structure
  otherwise identical. The site was rebuilt and both the hero and the 2×2
  gallery checked in a browser.

### Post-M9: the Windows installer shows the license and the disclaimer (done)
- **The task** (user, 2026-08-13; branch `feat/installer-legal-pages`): the
  Windows wizard had no legal pages at all. `LICENSE` and `DISCLAIMER.md` were
  *installed* next to the binary — copied there since the installer's first
  version and, for the disclaimer, since the notice was written — but nothing
  ever put them in front of the person clicking through the wizard. Packaging
  only; the app's source is untouched.
- **Two pages, one acceptance** (user's decision, 2026-08-13). The MIT text goes
  on Inno's own license page, where the accept/decline radio gates `Next`; the
  disclaimer goes on the "info before install" page, read-only, `Next`
  continues. The alternative — a custom `[Code]` page with an "I have read and
  accept" checkbox — was offered and declined: the disclaimer *supplements* the
  license (that is its first sentence, and the whole reason it is a separate
  file), so making it a second contract to sign would misstate what it is.
  A third option, a short bilingual summary in `[CustomMessages]`, was declined
  for the obvious reason: a summary of a legal notice is not the notice.
- **The license page needs no copy of its own.** `LicenseFile` points straight at
  the root `LICENSE`, extension-less file and all — ISCC reads it happily, and it
  is plain ASCII with no markdown precisely because a gate test holds it that way
  (`credits::license_file_carries_nothing_but_the_mit_text`). The property that
  keeps SPDX scanners honest is the same one that makes the file directly
  displayable.
- **The disclaimer needs one, and it is generated.** `DISCLAIMER.md` is markdown;
  Inno renders text or RTF and nothing else, so pointed at the source the wizard
  would show `# Disclaimer`, `**bold**` and `[accompanying file](LICENSE)`
  verbatim. Hand-maintaining a second copy is the worse answer — the text a user
  *accepts at install time* would drift from the one in the repository, the
  release archives and the app's `F1` tab, and nothing would notice. So
  `tools/wizard_rtf.py` renders `packaging/windows/disclaimer.rtf` from the
  source, the result is committed (the installer compiles on machines with no
  Python), and `--check` runs in CI's `lint` job. It lives there rather than in
  `packaging.yml` because the change that breaks it is an edit to `DISCLAIMER.md`
  — a path `packaging.yml` does not even trigger on.
- **The converter covers the subset the file uses** — ATX headings, hard-wrapped
  paragraphs (unwrapped, so the wizard's memo wraps to its own width), `-` lists
  with a hanging indent, `---` rules, and inline bold/italic/code/links (a link
  keeps its text and drops the target, unclickable in a wizard anyway). Anything
  outside the subset passes through as literal text rather than being dropped: a
  new construct should show up in the output, not disappear from a legal notice.
  Every non-ASCII character becomes a `\uNNNN?` escape, so the RTF is pure ASCII
  — no encoding negotiation with the compiler, and nothing for `cyrillic_scan.py`
  to trip over should the source ever gain any.
- **The page is named after what it holds.** The stock "info before install" page
  calls itself "Information" and asks the user to read "important information" —
  an understatement for a notice whose closing line says not to use the software
  if you disagree with it, and it would read as a stray readme rather than the
  second half of a license → disclaimer pair. `[Messages]` overrides
  `WizardInfoBefore`/`InfoBeforeLabel` in both languages; the `ru` caption is the
  borrowed «Дисклеймер» (cyrillic-ok: the ru caption itself), the same word the
  `F1` tab settled on. The **texts
  themselves stay English in the `ru` wizard**, matching the app
  (`shared/credits.rs`): only the chrome around them is localized.
- **Live run — GO** (Inno Setup 6 on the dev machine, no live model needed — this
  is packaging): the `.iss` **compiles** with the new pages; the wizard was
  launched in **both locales** (`/CURRENTUSER /LANG=en|ru`) and screenshotted on
  each page. The license page shows the MIT text with `Next` **disabled** until
  "I accept" is chosen; the disclaimer page renders the RTF with real headings,
  bold, italics and monospaced `llama.cpp` — em dashes included, which is what
  proves the `\uNNNN?` escapes work. Nothing was installed (the wizard was killed
  after the captures) and the test `setup.exe` was deleted.
- **A GUI-automation note for the next such run:** the accept radio's `Alt+A`
  accelerator is a *different letter* in the `ru` wizard, so a run driven by
  accelerators silently stays on the license page and screenshots the wrong one.
  `Tab` into the radio group + `Up` is locale-independent. Also, `GetWindowRect`
  returns physical pixels while a DPI-unaware PowerShell process draws in scaled
  ones — a per-window capture comes out clipped; capturing the whole screen does
  not.
- **Checks**: no Rust code → **2150 unit tests** green as before, 96 `#[ignore]`;
  `fmt`/`clippy -D warnings` clean, `cyrillic_scan`/`link_check`/`doc_index_check`
  /`wizard_rtf --check` clean.

### Release 0.9.7 (prepared)
- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.9.7`): bumped `Cargo.toml` `0.9.6 → 0.9.7` (+ `Cargo.lock`),
  `CHANGELOG.md` — `[Unreleased]` → `[0.9.7] — 2026-08-17`, a fresh empty
  `[Unreleased]` opened, comparison links updated. The `v0.9.7` tag is applied by
  the user after the merge (the agent doesn't push tags/`main`).
- **MINOR, not PATCH**: while at `0.x` a MINOR carries features (AGENTS.md §6),
  and the section is seven additions against one fix — command-only control
  (nineteen typed routes plus `/profile` and `/self clear`), OSC 52 copying for
  remote sessions, `/export` to a file, the cross-chat `chat_search`/`chat_read`
  pair with navigable `chat://` references, automatic chat titling, the external
  server's API key in settings, and the model's name on the assistant's header.
  The single fix (help descriptions clipped mid-word) and the single change (the
  `F1` window's adaptive layout) are both inside the same help track.
- **The `[Unreleased]` rubrics were reordered on the way in.** The section had
  grown as `Changed` → `Added` → `Fixed`, because the help track landed last and
  opened its rubric at the top; they were put back into the order the CHANGELOG
  header declares (Added / Changed / Fixed / Removed / Data / Security). This is
  not cosmetic — `release.yml` publishes the `## [0.9.7]` section **verbatim** as
  the GitHub Release body, so the reader of the release page would otherwise meet
  a layout tweak before the seven features. No merging was needed this time: one
  rubric block each across 21 merged PRs — where `0.9.1` and `0.9.5` each had to
  collapse a dozen duplicate rubrics, the per-PR discipline held on its own.
- **No `Data` rubric**: the release adds config and entity fields
  (`interface.show_model_name`, `interface.auto_title`,
  `interface.clipboard_osc52`, `tools.chat_search`, `Chat.renamed_manually`, the
  `External` secret slots) but every one is `#[serde(default)]`, so no stored
  file changes shape and there is nothing for a user to be told about.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **2304 unit tests, 99 `#[ignore]`**; the documentation
  gates (`cyrillic_scan`, `link_check`, `doc_index_check`, `wizard_rtf --check`)
  green too. No live run needed (version + docs + site content, app code
  untouched). CLAUDE.md's "## Status" header carries the new version; its test
  count and date were already current.

### Post-M9: the installer's legal pages speak Russian (done)
- **The packaging half** of the track whose app side is in
  [ui-screens.md](ui-screens.md) ("the licence and the disclaimer in Russian");
  plan: [docs/history/legal-ru-translations.md](../history/legal-ru-translations.md).
  The `ru` wizard showed a page whose caption was already the borrowed Russian
  word and then handed the reader the English notice; both legal pages now show
  the translation.
- **Inno takes the pages per language.** `LicenseFile`/`InfoBeforeFile` are
  `[Languages]` parameters, not only `[Setup]` directives, so both moved out of
  `[Setup]` onto the language entries — one place answering "which text does this
  wizard show", rather than a default in one section and an override in another.
  The `en` wizard is byte-for-byte what it was.
- **The RTF converter grew from one pair to three.** `tools/wizard_rtf.py`'s
  `PAIRS` was written as a list because "the license page may one day want the
  same treatment" — this was the day. The Russian pages need generating for the
  markdown *and* for the encoding: every non-ASCII character becomes a `\uNNNN?`
  escape, so a page of Cyrillic reaches ISCC as pure ASCII and neither the
  compiler nor `cyrillic_scan.py` has to care. The English `LICENSE` still needs
  no copy — plain ASCII, pointed at directly. Each generated file is now stamped
  with the source it came from, since three of them share one "do not edit" note.
- **Live run — GO** (Inno Setup 6.7 on the dev machine; packaging, so no model is
  involved). The `.iss` compiles, and the wizard was launched in **both** locales
  (`/CURRENTUSER /LANG=en|ru`) and screenshotted on each legal page. The `ru`
  licence page renders the translation with the Next button disabled until the
  accept radio is chosen, and the `ru` disclaimer page renders real headings, bold and
  monospaced `llama.cpp` — which is what proves a whole document of `\uNNNN?`
  escapes survives RichEdit, not just the em dashes the English page tested.
  Nothing was installed (the wizard was killed after the captures) and the test
  `setup.exe` was deleted.
- **Two GUI-automation notes for the next such run**, on top of the earlier
  entry's (drive with `Tab`+arrows, not the accept radio's `Alt+A`, which is a
  different letter in `ru`; capture the whole screen, not the window):
  `Setup.exe` re-launches itself, so the PID `Start-Process` returns is not the
  window's — find the window, then **verify it is in the foreground before
  sending a single key**, or the keystrokes land in whatever the user has open.
  And there is no Welcome page (Inno 6 disables it under `WizardStyle=modern`),
  so the licence page is the *first* page, not the second.
- **Both translations ship**, next to the originals they translate: the release
  archives' doc set, the `.deb`/`.rpm`/`.pkg` doc directory and the installed
  folder (user's decision) — someone who read a Russian page in the wizard can
  find that text again afterwards.
- **Checks**: 2443 unit tests green, 106 `#[ignore]`; `fmt`/`clippy -D warnings`
  /`cyrillic_scan`/`link_check`/`doc_index_check`/`wizard_rtf --check` clean.

### Post-M9: the Windows installer moves to Inno Setup 7 (done)
- **The question was the compiler; the answer was the supply** (branch
  `feat/inno-setup-7`, research
  [docs/research/inno-setup-7.md](../research/inno-setup-7.md), five forks
  confirmed by the user). `packaging/windows/mindfork.iss` compiles on Inno Setup
  7.1.0 **unmodified**, zero warnings, and the installer it produces was verified
  identical to the 6.7.3 one down to the bytes of `defaults.json` — same 17-file
  tree, same 46 bytes with the BOM, same clean uninstall; the only differences
  are in the install log (extended-length paths, UTC time stamps). So nothing in
  the script forced the move.
- **What forced it was CI.** Both workflows ran `choco install innosetup`, and
  that package has been **frozen at 6.7.1 since 2026-02-17** while upstream
  shipped 6.7.2, 6.7.3, 7.0.2 and 7.1.0 — so every release so far was compiled
  two maintenance releases behind its own line, by a step that also reinstalls
  what the runner image already carries (the image installs the same chocolatey
  package). There is no 7.x on chocolatey at all. The install step had to be
  rebuilt whichever line we stayed on, which is what made 7 free.
- **The trap, found while designing and worth remembering**: chocolatey puts an
  `ISCC.exe` shim on `PATH`, and both jobs resolved the compiler with
  `Get-Command ISCC.exe`. Installing 7 without touching that would have kept
  compiling with 6.7.1 while the log said 7 was installed — a silent wrong-tool
  failure. `tools/install_inno.ps1` therefore **returns** the absolute path
  (`$env:ISCC` for later steps) and asserts `--version`, never searches for one.
- **One script, not two inline copies** (the repository's first `.ps1`): the pin
  — version, release URL, SHA-256 — lives once, because a gate compiling with a
  different Inno Setup than the release is a gate that has stopped testing the
  release. The download is the official `jrsoftware/issrc` release asset, hash
  verified before it is run; the pinned hash was checked against the real
  download. The script is idempotent, so it is also how a developer gets exactly
  the compiler CI uses.
- **The installer is now 64-bit** (`SetupArchitecture=x64`, user's decision
  against the recommendation, and for a reason the recommendation had missed).
  `ArchitecturesAllowed=x64compatible` already refused an unsupported OS — but
  from *inside* a wizard that had started, a page after the licence. A 64-bit
  setup does not start there at all: Windows declines to load the image. Cost,
  measured: 3.13 MB → 3.88 MB (+746 KB). The `Architectures*` pair stays explicit
  beside it, since it states the installation's rule rather than the compiler's.
- **Two visible consequences, both taken deliberately.** Inno 7 changed the
  `AppVerName` default, so the wizard caption lost the word "version" — accepted
  rather than pinned back with `{cm:NameAndVersion}`. And `SetupArchitecture` is
  a 7 directive, so the script is now 7-only: Inno 6 refuses it **by name**
  (*Unrecognized [Setup] section directive "SetupArchitecture"*), which is the
  right failure — a contributor on 6 is told what is missing instead of building
  a setup.exe that quietly differs from the released one.
- **Live run — GO** (Inno Setup 7.1.0 on the dev machine; packaging, so no model
  is involved). The x64 setup was silently installed and uninstalled (17 files,
  `defaults.json` byte-identical to the Inno 6 build, directory gone afterwards),
  and the **wizard was driven and screenshotted** with the technique the earlier
  entries left behind — `PostMessage(BM_CLICK)` to advance, `PrintWindow` to
  capture: the licence page in English (plain `LICENSE`) and Russian
  (`license-ru.rtf`, the escaped-Cyrillic RTF rendering intact), both custom
  Pascal pages, and the PNG header logo on a 64-bit setup binary. Nothing was
  installed by the GUI runs and their temp directories were removed.
- **Two more GUI-automation notes for the next run**: control text carries its
  **accelerator ampersand** (`I &accept the agreement`, `&Next`), so a pattern
  copied off a screenshot matches nothing; and the capturing process must call
  `SetProcessDPIAware` first, or `GetWindowRect` returns logical pixels while
  `PrintWindow` renders physical ones and the capture comes back cropped.
- **Checks**: 2443 unit tests green, 106 `#[ignore]` (no Rust code touched);
  `fmt`/`clippy -D warnings`/`cyrillic_scan`/`link_check`/`doc_index_check`
  /`wizard_rtf --check` clean, both workflow YAMLs valid.

### Post-M9: the binary/command renamed to `mindfork` (done)
- **The command is the brand now** (branch `feat/binary-rename`, research
  [docs/research/binary-rename.md](../research/binary-rename.md); user's
  decisions 2026-08-24: rename; the project/repository/package stays
  `mindfork-rs`; and — no public release having happened — a clean cut, with
  no transitional `/usr/bin/mindfork-rs` symlink and no `[InstallDelete]`
  archaeology in the installer). One Cargo stanza does the rename
  (`[[bin]] name = "mindfork"`, `path = "src/main.rs"` — an explicit `[[bin]]`
  disables autodiscovery); nothing in the repository invokes the built binary
  by name, so `cargo build/run/test` were untouched.
- **Everything else is surfaces**: the CLI usage/`--version`/guard strings
  (5 locale keys in each of en/ru), the empty-chat title fallback (now
  `credits::APP_NAME` instead of a second literal), the startup/exit log
  lines, MCP `clientInfo.name`, the sandbox download User-Agent; the Linux
  staged binary + `/usr/bin` symlink + the `.desktop` (file renamed,
  `Name`/`Exec`/`Icon`) + the hicolor icon names, with `packaging.yml`'s
  container-smoke assertions moved in step; the Inno installer
  (`AppName`/`UninstallDisplayName`/`DefaultGroupName`/shortcuts/exe);
  `release.yml`'s binary paths; and the command examples across install.md,
  import-format.md, CONTRIBUTING.md, AGENTS.md §6 and spec.md.
- **What deliberately kept the old string** — each now carries a source
  comment naming the research doc: `ProjectDirs("", "", "mindfork-rs")` (the
  existing per-user data folder), the `secrets.rs` v1 encryption constants
  (protocol inputs; "aligning" them would orphan every stored key), the
  single-instance lock id (a pre-rename build and a current one must still
  exclude each other), the Inno `AppId`/`DefaultDirName`/
  `OutputBaseFilename`, the package and artifact names, and every directory
  (`/usr/lib/mindfork-rs/` also being where the `config|noreplace`
  `defaults.json` lives). A new gate test in `credits.rs` pins
  `[[bin]] name` ≡ `APP_NAME` and the package name, so the brand constant and
  the typed command cannot drift apart.
- **Linux was the question that started the track**; the answer (research doc
  §4): no distribution packages a `mindfork` (nearest neighbour —
  MindForger's `mindforger`; checked 2026-08-24), package managers swap the
  renamed paths cleanly on upgrade, and `current_exe()` never depended on the
  file name — `/proc/self/exe` resolves the symlink to
  `/usr/lib/mindfork-rs/` whatever the binary is called. The would-be
  transition costs (user scripts spelling the old command, a stale desktop
  pin, a tarball unpacked over an old one) are all voided by the pre-release
  timing.
- **Verification**: no live engine run (engine/memory/tools untouched — the
  renamed `clientInfo`/`User-Agent` strings change no protocol);
  `target\debug\mindfork.exe --version` prints `mindfork 0.9.7`; the
  container install smokes and the `.iss` compile ride the PR's
  `packaging.yml`. **Gate green**: 2556 unit tests (one new — the name gate),
  107 `#[ignore]`; `fmt`/`clippy -D warnings`/`cyrillic_scan`/`link_check`/
  `doc_index_check` clean.

### Release 0.9.8 (prepared)
- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.9.8`): bumped `Cargo.toml` `0.9.7 → 0.9.8` (+ `Cargo.lock`),
  `CHANGELOG.md` — `[Unreleased]` → `[0.9.8] — 2026-08-27`, a fresh empty
  `[Unreleased]` opened, comparison links updated. The `v0.9.8` tag is applied
  by the user after the merge (the agent doesn't push tags/`main`).
- **What the section carries**: the two big tracks — the code workspace
  (`/project attach` through the typed build/run/test command lines and the
  `F4` changes screen) and the sub-agent chats (the sub-agent with the agent's
  tools; transcripts as nested, searchable, auto-titled conversations, live
  while they run) — plus Tavily-backed web search, the `mindfork` binary
  rename, the `auto` theme's OSC 11 detection, per-screen `F1` help, the
  Russian legal texts, split-GGUF support, the stage-3 commands, and a wave of
  fixes.
- **The `[Unreleased]` rubrics were reordered on the way in**: the section had
  grown as Added → Changed → Data → Fixed, and `release.yml` publishes the
  `## [0.9.8]` section verbatim as the GitHub Release body — so Data was moved
  behind Fixed to match the order the CHANGELOG header declares (Added /
  Changed / Fixed / Removed / Data / Security). No rubric merging was needed:
  one block of each across all the merged PRs.
- **The first release whose `Data` rubric describes real migrations**: chat
  files 1 → 2 (transcripts reconstructed for old sub-agent calls) and
  `settings.json` 1 → 2 (the sub-agent run-timeout rename and the raised token
  default) — the first production work for the migration framework from
  release-engineering stages 3–4. 0.9.0's `Data` text described the storage
  format; every release since had no rubric at all.
- **Site refreshed with the release** (reasoning in [website.md](website.md)):
  the 0.9.8 release post, the landing grid grown 9 → 12, the hero line, the
  fetch panel's `tools` row, and the at-a-glance article's loop section.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings`
  / `cargo test` green — **2616 unit tests, 109 `#[ignore]`**; the
  documentation gates (`cyrillic_scan`, `link_check`, `doc_index_check`,
  `list_scroll_check`, `wizard_rtf --check`) green too. No live run needed
  (version + docs + site content, app code untouched). CLAUDE.md's "## Status"
  header carries the new version (its test count and date were already
  current); README's project-status paragraph moves `v0.9.7` / 2304 / 99 →
  `v0.9.8` / 2616 / 109.

### Post-M9: `artwork/` renamed to `assets/` (done)
- **Why**: the directory had outgrown its name. It started as logo sources — the
  icon, the wordmarks, `mindfork.ico`, the generator and the brand guide — and
  since the demo-screenshots track it also carries `screenshots/`: the rendered
  PNG/SVG and the JSON frame dumps behind them. A `fontTools` script and a set of
  serialized terminal frames are not artwork, and the repository's own prose had
  already stopped calling them that — `.gitignore` says "brand assets mirrored
  from …", the mirror script is `tools/site_sync_assets.py`, `.dockerignore`
  calls the directory "a Windows-only build input". `assets/` is the word the
  repo was using; the directory name just hadn't caught up.
- **`media/` was proposed and rejected**: it means images/audio/video, which
  excludes `build-wordmarks.py` and `screenshots/dumps/*.json`, and in *this*
  repository a top-level `media/` reads as runtime media — the app attaches
  images to messages (spec §9.10). A `brand/` was rejected for the opposite
  reason: product screenshots are not brand assets, and splitting them out would
  have made the rename a restructuring.
- **The rename is a build change, not a docs change.** The directory is an input
  to three build systems, so a prose-only sweep would have left `cargo test`
  green and the installer broken: `build.rs` (`rerun-if-changed` plus the
  `winresource` icon embed), `packaging/nfpm.yaml` (six hicolor PNGs and the
  scalable SVG), `packaging/windows/mindfork.iss` (`SetupIconFile`,
  `WizardSmallImageFile` — the two backslash paths), `site.yml`'s `paths:`
  trigger, `tools/site_sync_assets.py`, `tools/screenshots.py`, and the two
  `CARGO_MANIFEST_DIR` joins in `widgets/logo.rs` and `app/demo_shots.rs`.
- **`git mv` for the 50 files** so `git log --follow` keeps working, then one
  scripted rewrite of **119 references across 29 files**, with the English noun
  protected by an assertion in the script: the OFL clause in `assets/README.md`
  and `build-wordmarks.py` — permission "to create artwork and distribute the
  resulting curves" — is the word, not the path, and stays. The only identifier
  carrying the old name, `widgets::logo::tests::glyph_matches_artwork_svg`,
  became `glyph_matches_asset_svg`.
- **Journal and history prose was rewritten too**, not just the relative links
  `link_check.py` would have caught. A past entry naming a directory that no
  longer exists costs the next reader more than a rewritten record does; what the
  entries say happened is unchanged.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **2679 unit tests, 126 `#[ignore]`**, the count unmoved by
  the rename; the documentation gates (`cyrillic_scan`, `link_check`,
  `doc_index_check`, `list_scroll_check`, `wizard_rtf --check`) green, and
  `tools/site_sync_assets.py` re-run by hand mirrors its 25 files from the new
  path. No live run needed — nothing on an engine, memory or tool path is
  touched.

### Post-M9: the dictionaries are copied more than once (done)
- **The report**: `cargo run -r` does not copy `dictionaries/` into `data/`. It
  does — exactly once. `build.rs` copies the six checked-in Hunspell files into
  `target/<profile>/data/dictionaries/` so a development build has spellcheck with
  no manual step, and on a profile directory that has never been built that is
  what happens (measured: a first `cargo check --release` on a clean tree produced
  all six, ~5 MB). What it never did was copy them **again**.
- **Cause — the script's output was not one of its inputs.** Cargo re-runs a build
  script only for the paths it declares, and this one declared `dictionaries/`,
  `assets/mindfork.ico`, `syntaxes/` and `SOURCE_DATE_EPOCH`: four sources, no
  destination. Delete `target/<profile>/data` — the ordinary way to put the app
  back to a fresh install, since settings, chats, `data.db` and `logs/` all live
  there and are all disposable — and nothing brings the dictionaries back.
  Measured on 1.96.0, on this tree: `rm -rf target/release/data`, then
  `cargo check --release` — not restored. Measured on a minimal probe crate with
  the same declaration shape, because reproducing it here would have touched
  `build.rs` and re-run the script by that alone: a `src/main.rs` edit that
  recompiles the crate does not restore it, nor does a `Cargo.toml` touch; only
  touching a **declared** input does. The build then runs with spellcheck silently
  off while `dictionaries/` sits in the repository looking innocent, until one of
  those four inputs happens to move for a reason of its own.
- **The fix is the destination declared as `rerun-if-changed` too**: a declared
  path that does not exist counts as changed, so a missing `data/dictionaries` is
  itself the reason to re-run. Declared naively that is a re-run on *every* build,
  because the copy stamps "now" on the very files cargo then compares against the
  fingerprint (measured on the probe: three consecutive no-op builds, three runs).
  So the copy became conditional — a file already there with the same length and
  no older than its source is skipped, and one that is copied is given its
  source's modification time — which leaves the destination still and cargo quiet.
  After the fix, on this tree: `rm -rf target/release/data` + a no-op
  `cargo check --release` restores all six; the build after that re-runs the
  script once (the directory was recreated, 13.9 s), and the two after **that**
  finish in 0.26 s with the syntax dump's mtime unmoved — the script did not run.
- **Why one spurious re-run is worth avoiding at all**: each run of this script
  re-stamps `MINDFORK_BUILD_EPOCH`, and a changed `rustc-env` rebuilds the crate —
  in release that is LTO with a single codegen unit, minutes of work for a build
  with no source change.
- **The destination is declared only when there is something to copy** (a
  `dictionaries/` directory in the tree): a declared path that never gets created
  would re-run the script on every build for good, which is the failure the
  conditional copy exists to avoid.
- **No unit test**: `cargo test` does not run `#[cfg(test)]` inside a build script
  — a build script is not a test target — so what stands in for one is the
  measured before/after above, plus the probe crate that isolates cargo's
  freshness rules from this repository's build.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **2728 unit tests, 125 `#[ignore]`** on Linux (the 2735 /
  128 in CLAUDE.md's status header is the Windows count, which includes the
  `cfg(windows)` tests a Linux container cannot run); unmoved either way, since a
  build script has no test target. The documentation gates
  (`cyrillic_scan`, `link_check`, `doc_index_check`, `list_scroll_check`,
  `wizard_rtf --check`) green. No live run needed — nothing on an engine, memory
  or tool path is touched.

### Post-M9: a place for the user's own dictionaries (done)
- **The gap installers stage 1 left.** P1 (the entry above) made the *bundled*
  dictionaries load under a `system`/`path` install by falling back to
  `exe_dir/data/dictionaries`, and stated the rule that a dictionary of the same
  name in the data root wins. What it did not do was give the data root a
  `dictionaries/` at all. On Windows the installed layout puts the bundled ones
  under `…\AppData\Local\Programs\mindfork-rs` — the right place for files the
  installer put there and the wrong place for the user's own, since an update or
  an uninstall owns that folder — and the data
  folder simply had no such directory, so the "a user dictionary of the same name
  wins" rule had nowhere to be exercised and adding a language nobody ships meant
  guessing.
- **`Paths::ensure_dirs` now creates it and seeds it once.** The same
  discoverability argument the empty `locales/` has carried since external
  locales — an empty directory says "put files here" — plus the part a directory
  cannot say: a `README.txt` naming the `*.aff` + `*.dic` convention, pointing at
  the LibreOffice dictionary repository, and stating that a dictionary added under
  a bundled one's name replaces it.
- **Only when the directory is created**, never into one that already exists, and
  that single rule buys both halves: a portable install (where the directory
  arrives with the dictionaries already in it) is left untouched, and after the
  first launch the file is the user's — a deleted README stays deleted, an edited
  one is not overwritten on the next start. Both are tests, because "written
  once" is exactly the kind of property a later refactor turns into "written
  every time" without any visible symptom.
- **The language is the caller's locale, not `default_language` read again.**
  The requirement was the language from `defaults.json`, and on a fresh install
  that is precisely what arrives: `main` resolves the CLI language as *settings
  language → `default_language` → the OS locale*, and a fresh install has no
  `settings.json`. Taking the resolved `&Locale` instead of re-reading the field
  differs in exactly one case, and there it is the better answer: a user who has
  since switched the interface to English gets an English file rather than the
  language the installer once wrote. It also keeps `paths.rs` from reaching into
  the i18n registry on a startup path that runs before logging.
- **Platform line endings** (`\r\n` on Windows): unlike everything else the app
  writes, this file exists to be opened in whatever text editor the OS puts in
  front of the user. The bundles hold plain `\n`; the substitution is at the
  write.
- **The invitation is not a dictionary.** The loader takes `*.aff` files with a
  matching `.dic` and ignores everything else, so a `README.txt` beside real
  dictionaries is walked past — pinned by a test in `features/spellcheck/dict.rs`
  rather than left as a property of the current `load_entry`. It does ride along
  into backups, which pack `dictionaries/` whole; at ~700 bytes that is not worth
  an exclusion.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **2733 unit tests (+5), 125 `#[ignore]`** on Linux; the
  status header goes 2735 → **2740**, its Windows count carried forward by the
  same +5 (all five are platform-neutral) plus the `cfg(windows)` tests a Linux
  container cannot run. The documentation gates
  (`cyrillic_scan`, `link_check`, `doc_index_check`, `list_scroll_check`,
  `wizard_rtf --check`) green. No live run needed — nothing on an engine, memory
  or tool path is touched.

### Post-M9: the release metadata — one product, one name, measured on both artifacts (done)
- **Why now**: stage 3 of the code-signing track
  ([docs/research/code-signing.md](../research/code-signing.md) §6.2, fork F3 —
  the user chose the brand `mindfork` on 2026-09-01). SignPath pins product name
  and version through a **file metadata restriction**, so these strings stop
  being cosmetic the moment signing lands: a disagreement between the two
  artifacts becomes a rejected signing request during a release, found by the
  person waiting to approve it with a tag already pushed.
- **What the artifacts actually said** — read off the built files, not assumed:

  | Field | `mindfork.exe` before | `setup.exe` before | now |
  |---|---|---|---|
  | `ProductName` | `mindfork-rs` | `mindfork` (inherited from `AppName`) | `mindfork` |
  | `FileDescription` | `mindfork-rs` | `mindfork Setup` | `mindfork` / `mindfork Setup` |
  | `FileVersion` / `ProductVersion` | 0.9.8 | **0.0.0.0** | 0.9.8 |
  | `CompanyName` | *empty* | `Vladimir Shylov` | `Vladimir Shylov` |
  | `LegalCopyright` | *empty* | *empty* | from `LICENSE` |
  | `OriginalFilename` | *empty* | *empty* | set on both |

  Two defects, opposite in kind. `winresource` fills the resource from Cargo
  metadata unless told otherwise, so the binary announced the **package id**
  where every user-facing surface says the brand — and `FileDescription`, the
  field Windows shows as the program name in the UAC dialog and Task Manager,
  said `mindfork-rs` too. Inno, meanwhile, defaults `VersionInfoVersion` to
  `0.0.0.0` and only *inherits* the rest (`VersionInfoProductName` ← `AppName`,
  `VersionInfoCompany` ← `AppPublisher`), so the installer shipped a zero
  version and was otherwise right only by accident.
- **The copyright is read, not written twice.** `build.rs` takes the
  `Copyright (c) …` line out of `LICENSE` (with a `rerun-if-changed` on it), so
  the year cannot go stale in a signed binary. The `.iss` cannot read a file, so
  it keeps its own copy — and a gate test,
  `credits::the_installer_and_the_binary_declare_the_same_product`, holds the
  two together along with the company, the description and both version fields.
  The brand is checked three ways in the same test, because it is written in
  three places: `credits::APP_NAME` (what the app calls itself), `PRODUCT_NAME`
  in `build.rs` (what the binary declares) and `AppName`/`VersionInfoProductName`
  in the `.iss` (what the installer declares). The
  test was checked the only way a gate is worth checking: flipping the `.iss` to
  `mindfork-rs` fails it, `left: "mindfork-rs" / right: "mindfork"`.
- **Verified end to end on Windows**: the debug `.exe` re-read after the build,
  and the installer **actually compiled** with the local Inno Setup 7.1.0
  (`ISCC /DAppVersion=0.9.8 /DBinDir=…\target\debug`) and its version resource
  read back — which is also what confirms `VersionInfoOriginalFileName` is a
  directive this compiler accepts.
- **Ordering note for the signing stage**: Inno regenerates the signed
  uninstaller stub when `VersionInfo` directives change, so the stub must be
  produced *after* this stage, never before
  ([code-signing.md](../research/code-signing.md) §6.6).
- Also: `/dist/` is now git-ignored — it is the installer's `OutputDir`, and
  compiling the script by hand (which the Inno 7 doc invites) left an untracked
  4 MB executable in the tree. 2744 unit tests green, 129 `#[ignore]`.

### Post-M9: the privacy policy in the wizard, the archive and the third translation (done)
- **Stage 4 of the code-signing track** ([code-signing.md](../research/code-signing.md)
  §8.1, F7a). The policy written in stage 1 stops being a file on GitHub: the
  Windows wizard shows it after the disclaimer, the installer leaves a copy
  beside the program, and every release archive carries it. Note that after
  F8a — the web tools becoming opt-in — the page is a **choice, not a
  requirement**: with no transfer to systems the user did not specify, the
  condition that would have demanded an install-time notice no longer applies.
- **Three things the design could not see from outside Inno.**
  `CreateOutputMsgMemoPage` takes its text as an `AnsiString` and renders RTF,
  so the file has to travel *inside* the setup — a `[Files]` entry with
  `dontcopy`, pulled out at wizard time by `ExtractTemporaryFile`. Those two
  entries must sit at the **top** of `[Files]`: with `SolidCompression`,
  extracting a file means decompressing everything listed before it, so a
  temporary file near the bottom would stall the wizard behind the whole
  payload. And the per-language choice that `[Languages]` makes for the licence
  and the disclaimer has to be made in code here, because a page built in
  `[Code]` has no `[Languages]` entry of its own.
- **`tools/wizard_rtf.py` learned pipe tables** — one bullet per row, first cell
  bold, the rest as `label: value` pairs taken from the header (trailing
  punctuation stripped, so a column asking "Holds your conversations?" does not
  produce a `?:` pair). That rendering is only honest when a row is a *record*;
  `PRIVACY.md` §4 was two independent lists laid out as a two-column table, and
  a row-wise rendering would have implied a pairing that does not exist — so the
  source became two lists, which is what it always was. The rule is written down
  in the script's own docstring, next to the subset it supports.
- **Two errors in the English original, found by the translation.** §1 pointed
  at "§8 and §9" for the website and GitHub, which are §9 and §10; and §7 said
  the machine-bound encryption "protects a copied file", where what ADR 0008
  actually claims is protection *against* a settings file carried off to another
  machine. Both fixed in both languages. A translator reading for meaning is a
  better proofreader than another pass over one's own prose.
- **Verified without installing anything.** The script compiles on the local
  Inno Setup 7.1.0, which also compiles `[Code]`, so the page's Pascal is
  checked. For the rendering, both RTFs were loaded into a **real RichEdit** —
  the same control the wizard's memo page uses — off-screen through a WinForms
  probe, and captured: headings, bold/italic, monospace paths and the hanging
  indent all land, links keep their text, and the ru file's `\uNNNN` escapes
  decode to Cyrillic. The table rendering was checked the same way on a probe
  built from §2 alone.
- **Sizes**, since they end up in every download: `privacy.rtf` 23 KB,
  `privacy-ru.rtf` 114 KB (Cyrillic quadruples through `\uNNNN` escapes), both
  compressed in the setup.
- Fixed on the way: `docs/install.md` still said the licence and the disclaimer
  are "shown in English in either wizard language", which stopped being true
  when the ru translations landed; it now lists the three read-only pages in
  order. 2744 unit tests green, 129 `#[ignore]` — no Rust changed, and the
  gates that matter here are `wizard_rtf.py --check`, `link_check` and
  `cyrillic_scan`.

### Post-M9: the dictionaries get a provenance record — and their licences (done)
- **Why**: stage 5 of the code-signing track
  ([code-signing.md](../research/code-signing.md) §3.1). The vendored grammars
  next door are exemplary — `syntaxes/SOURCES.md` pins repository, commit,
  licence and vendored licence text per file — while `dictionaries/` held six
  files and no record at all. The commit that added them (`40d3b49`, 2026-06-29)
  said only "added ... dictionaries". For a signer whose condition is "no
  component that is not open source", that is the question a reviewer asks; for
  everyone else it is plain redistribution hygiene.
- **Established by matching bytes, not by memory.** Every claim in the new
  `dictionaries/SOURCES.md` was confirmed by downloading a candidate and
  comparing sha256:
  - `en_US.*` and `en_GB.*` are **byte-identical to `ropensci/hunspell`
    `inst/dict/`** — which is also what explains the stray comment
    `# Jeroen: removed numbers from WORDCHARS for R` sitting in `en_US.aff`
    (Jeroen Ooms maintains that R package);
  - that repo's own `readme.txt` names the origin — the LibreOffice **English
    dictionaries extension 2018-11.01** — and the origin confirms it: both
    `.dic` files are **byte-identical to `LibreOffice/dictionaries` `en/` at
    `605e1d1`** (2018-10-25), and `en_GB.aff`'s header says *"V 2.66,
    2018-11-01"*;
  - `ru_RU.*` are **byte-identical to `wooorm/dictionaries` `dictionaries/ru/`**
    (`index.aff`/`index.dic`), generated in turn from LibreOffice's.
- **Both `.aff` files are modified relative to the origin**, and the same way:
  `WORDCHARS 0123456789’` → `WORDCHARS ’`, plus stripped trailing whitespace on
  ~1000 lines of `en_GB.aff`. Worth recording rather than glossing: one of the
  two licences is LGPL, where stating modifications is the point.
- **Licences, which were missing entirely.** `licenses/en_US.txt` (SCOWL —
  Kevin Atkinson, with Ispell/WordNet/12dicts notices), `licenses/en_GB.txt`
  (the LGPL statement and the Bartlett/Kelk/Brown/Pinto attribution) and
  `licenses/ru_RU.txt` (BSD 3-clause style, Alexander I. Lebedev 1997–2008, plus
  a 2012 fix by László Németh). The two English ones are the upstream READMEs
  **at our vintage's commit**, not today's: master's `README_en_GB.txt` has
  grown a changelog for releases we do not ship.
- **And they now travel.** The licences were vendored *and* wired into every
  artifact that carries the dictionaries — `stage_data` in `release.yml`, an
  `nfpm.yaml` entry, a `[Files]` line in the installer — because both licences
  require the notice to accompany a redistribution, and until now three archives,
  three package formats and one installer shipped the words without them.
  `build.rs` needs no change and gets none: `copy_dir` skips subdirectories, and
  the loader only ever pairs an `.aff` with a `.dic`, so `licenses/` is invisible
  to the dev build either way.
- **One thing deliberately not done**: the `en_GB` licence is stated as "LGPL"
  with no version, because that is what the 2018 files say — upstream first
  bundled an explicit LGPL v3 text in its 2019-03-01 release. Moving to a current
  upstream would fix that *and* change the word list (upstream's `en_GB.dic` has
  grown from 996 KB to 1.2 MB), so it is a behaviour change and belongs in its
  own PR. Recorded in SOURCES.md so the next person does not have to re-derive it.
- Verified: the installer compiles on Inno 7.1.0 with the three licence files
  compressed into it, both YAML files parse, and the archive staging was
  dry-run locally. 2745 unit tests green, 129 `#[ignore]` — no Rust changed.

### Post-M9: en_GB updated to V 4.0.9 — the licence stated, in the file itself (done)
- **The follow-up `dictionaries/SOURCES.md` had written down** when the
  provenance record landed: the British dictionary's licence was *"LGPL"* with
  **no version**, because that is what the 2018-11.01 files said; upstream only
  began shipping an explicit LGPL v3 text a release later. Fixed by moving to a
  current upstream, which is a data change and therefore its own PR.
- **Taken from the author's own repository this time** —
  `marcoagpinto/aoo-mozilla-en-dict`, **V 4.0.9 (2026-09-01)**, commit
  `df5ce3e` — rather than from a packager, and **unmodified**. That is the whole
  point: the new `.aff` states its terms in its own first lines, *"Licensed
  under the GNU Lesser General Public License, version 3 or any later version"*,
  and the repository's `LICENSE` is the LGPL v3 text, vendored beside it. The
  ambiguity is gone from the file, not merely from our description of it.
- **The variant was the trap, and it is invisible until a user is told their
  spelling is wrong.** Upstream publishes three British word lists — `-ise`,
  `-ize` (Oxford), and `-ise -ize` which accepts both. Ours has always been the
  third. The obvious source for a bump, `LibreOffice/dictionaries` `en/`, has
  meanwhile moved to the **`-ise`-only** list: measured, it answers *no* to
  `organize`. Taking it would have quietly started flagging *organize* for every
  British user while looking like a routine update. Marco's `en_GB (-ise -ize)`
  is the matching list; measured before installing (`organise` yes, `organize`
  yes, `color` no).
- **`WORDCHARS` no longer needs the packager's edit.** The old file carried
  `WORDCHARS ’` instead of upstream's `WORDCHARS 0123456789’` — a change made
  for the R package. It changes nothing here: this app segments words itself
  (`spellcheck::segment`, on `char::is_alphabetic`) and hands the checker one
  word at a time, so Hunspell's own tokenization, which is what `WORDCHARS`
  governs, never runs. Which is why the upstream file could be taken verbatim —
  fewer modifications to state under a licence that asks for them.
- **A gate that would have caught all of this**:
  `the_bundled_dictionaries_load_and_answer` loads the **repository's own**
  `dictionaries/`, not a fixture, and pins one marker per plausible mistake — a
  pair that no longer loads, the wrong English variant (`organize` vs
  `organise`), a language mixed up (`colour` vs `color`), and a `.dic` that
  parsed to nothing. Every other test in that file writes its own fixture, so
  nothing noticed when the *data* changed; a swapped upstream, a wrong variant
  or an `.aff` the parser dislikes would have sailed through a green suite and
  surfaced as "spellcheck went quiet" on someone's machine. Note that the new
  `.aff` begins with a BOM, which `spellbook` turns out to accept — checked by
  running it, not by reading the parser.
- **Cost**: the word list grows from 87 455 stems to 101 294, the `.dic` from
  996 KB to 1.29 MB. It ships in every archive, package and installer, so that
  is ~300 KB before compression on each. 2746 unit tests green, 129 `#[ignore]`.

### Release 0.9.9 (prepared)
- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.9.9`): bumped `Cargo.toml` `0.9.8 → 0.9.9` (+ `Cargo.lock`),
  `CHANGELOG.md` — `[Unreleased]` → `[0.9.9] — 2026-09-13`, a fresh empty
  `[Unreleased]` opened, comparison links updated. The `v0.9.9` tag is applied
  by the user after the merge (the agent doesn't push tags/`main`).
- **What the section carries** — 147 PRs in the seventeen days since 0.9.8,
  96 items: the Python file exchange track (files into and out of the sandbox,
  the local interpreter on the same contract, `/file open`, the packed
  read-only package image, the starter packages), background runs (background
  sub-agents and dialogues, the tasks screen, `/tasks stop`, parallel runs,
  tool calls and sessions with the context-pool guard, the yielding background
  requests, the CPU batch and the slow-prompt note), the directed dialogue, the
  engine download and the resolved binary field, `/continue`, the encoding
  fixes, the security defaults (web tools off, the Tavily key, the verified
  Python download, Protected View), the privacy policy and the dictionaries'
  provenance, and a long wave of fixes.
- **The `[Unreleased]` rubrics had to be merged, not just reordered.** The
  section had grown as Fixed / Added / Changed / Security / Fixed / Data /
  Changed / Fixed — three Fixed blocks and two Changed blocks, because each
  PR added its item to a rubric block it found or opened, and a rubric opened
  at the end of the section collected the items of the PRs that followed it.
  Two items had landed under Data that way: `/continue` and the external
  server's model name (PRs #401–#404, merged right after the Data header was
  opened). `release.yml` publishes the `## [0.9.9]` section verbatim as the
  GitHub Release body, so the blocks were merged into the header's order
  (Added / Changed / Fixed / Data / Security; no Removed), newest block first
  within each rubric, and the two items moved to Added. The item texts are
  untouched: a script did the slicing, and the set of non-blank lines before
  and after was diffed and found identical.
- **The `Data` rubric**: the `files/` directory beside `chats/` (no migration),
  and chat files 2 → 3 (a stamp for dialogue transcripts) → 4 (the repair of
  titles the old 100-character limit had cut), both through the
  backup-then-migrate path.
- **Site refreshed with the release** (reasoning in [website.md](website.md)):
  the 0.9.9 release post, three landing cards extended in place, and a
  paragraph in the at-a-glance article. Zola was not run locally (not
  installed here); the site workflow's PR gate builds the site at the pinned
  0.22.1.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings`
  / `cargo test` green — **3217 unit tests, 176 `#[ignore]`**; the
  documentation gates (`cyrillic_scan`, `link_check`, `doc_index_check`,
  `list_scroll_check`, `wizard_rtf --check`, `site_legal_pages --check`) green
  too. No live run needed (version + docs + site content, app code untouched).
  CLAUDE.md's "## Status" header moves to 2026-09-13 / 0.9.9 / 3217 / 176;
  README's project-status paragraph moves `v0.9.8` / 2616 / 109 → `v0.9.9`
  / 3217 / 176.

### Post-M9: public release readiness — the audit and stage 1 (done)
- **A read-only audit before the repository goes public**, in six parallel halves
  (repository and history; public documents; CI, releases and supply chain; the
  security of the shipped defaults; first run and code robustness; website and
  branding) plus Sonar on `main`. Result, plan and forks:
  [public-release-readiness.md](../research/public-release-readiness.md). The
  headline: the code is not the problem (Sonar clean, no secret ever committed);
  the twelve blockers sit around the flip itself (the owner's settings, the order,
  old release assets shipped without the dictionaries' licences), a first minute
  that dead-ends, and a whole disk one settings switch away. Stages 2–6 are listed
  there, each to get its own forks.
- **Stage 1 — three blockers in one PR** (fork F4(a)).
  - **B8, a launch without a terminal (F1(a)).** Measured first: the debug binary
    with stdin from `/dev/null` and stdout into a file entered the alternate
    screen, wrote 4 677 bytes of escape codes, created `data/` next to itself and
    ran until `timeout` killed it at 20 s. `real_main` now refuses `Run` and `Demo`
    when stdout is not a terminal — before anything touches the disk — with one
    localized line and exit code 2. Only stdout is asked: crossterm reads keys from
    the console itself (`CONIN$` in crossterm_winapi 0.9.1, `/dev/tty` in crossterm
    0.29 when stdin is not a tty — both read in the vendored sources), so a piped
    stdin is a launch that works. Re-measured on the fixed binary: exit 2 in about a
    second, 0 bytes on stdout, no `data/`; `llama installed` redirected still works.
  - **B9, the first run (F2(a)).** While the chat server reports `NotConfigured`,
    the feed's empty placeholder lists the routes — a cloud provider through
    `Ctrl+P` or `/settings`, a local build through `mindfork llama setup` plus a
    GGUF, `mindfork demo` — and the send error names the settings instead of "LLM
    server is not configured". The screen starts at `Connecting`, so a configured
    install never flashes the routes; a screen test pins that. README: the demo in
    the first screen, a cloud model id stated as required, where a GGUF comes from.
  - **B11, PRIVACY.md (F3(b) — the user's decision, against the recommendation).**
    A line-by-line check against the code found 16 statements false, incomplete or
    stale, each re-read in the code before the text changed: "Cloud providers are
    never probed" (Grok runs on `OpenAiClient` and receives `/props` and
    `/models`), thirteen wheels (34), the llama.cpp download missing from the
    "complete list", `fetch_url`'s whole-page attachments, the environment an MCP
    server inherits, what a backup holds, the Python working folder, among others.
    `llama setup` stopped reading `GITHUB_TOKEN`, and its rate-limit message stopped
    suggesting it. Same seam, folded in: a failed chat search logged its query text
    against §6 — it now logs the length. English and Russian edited in step; the
    site page and both installer RTFs regenerated.
- **Left for a later stage, on purpose:** a managed engine that resolves a build
  but has no GGUF may start `llama-server` in its model-less router mode rather than
  fail, so what the user then sees is unmeasured — stage 4 measures it before its
  message is touched.
- **Gates**: `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` /
  `cargo test` green — **3276 unit tests, 186 `#[ignore]`** (+4: the launch
  decision, two feed placeholder tests, the screen threading the status);
  `cyrillic_scan`, `link_check`, `doc_index_check`, `wizard_rtf --check` and
  `site_legal_pages --check` green. No engine live run: startup, UI and documents
  only; the headless re-measurement stands in for B8, and the empty state in a real
  terminal is the owner's look before merge.

### Post-M9: public release readiness — stage 3, the release pipeline (done)

- **Stage 3 of the track** ([release-pipeline.md](../research/release-pipeline.md); forks
  R1–R5 decided by the user on 2026-09-17, each at its recommendation). Stages 1 and 2
  were about the first minute of a stranger's run and what an enabled tool may reach;
  this one is about **what a stranger downloads, and what produced it** — B5, B6 and B12
  of the audit plus the licence, supply-chain and dependency lines under "Should".
- **B12 — the Windows binary needed a runtime we do not ship.** Measured on the 0.9.9
  release binary: it imports `VCRUNTIME140.dll` (the Visual C++ redistributable's; a clean
  Windows does not carry it, and neither the archive nor the installer brings it) and
  eleven `api-ms-win-crt-*` stubs (the Universal CRT — a Windows component since 10, so
  those were never the problem). One DLL between a download and a machine that has never
  installed a C++ application. With `-C target-feature=+crt-static` it links, the graph's C
  dependencies (`onig`, `libsqlite3-sys`, `sqlite-vec`) pick the static runtime up through
  the `cc` crate, **neither name is imported any more**, and it costs 365 KB (+1.4 %). The
  flag lives in `.cargo/config.toml` for the msvc target rather than in the release
  workflow (fork R1), so the 3288 tests run on the linkage the artifact ships — measured
  green locally before the change was written down. The caveat is in the file: cargo does
  not merge this with a `RUSTFLAGS` set in the environment, which replaces it wholesale.
- **B6 — a tag published a live release with nothing checking it.** `gh release create`
  ran without `--draft`, and the version came from the tag with nothing comparing it to
  `Cargo.toml`; the notes came from an `awk` that silently wrote "Release vX.Y.Z." when it
  found no section. So a tag one digit off shipped binaries whose `--version` contradicted
  their own page, and a forgotten CHANGELOG rename shipped an empty one — both discovered
  by whoever downloaded it. `tools/release_guard.py` now refuses **before the first build**
  on the tag's shape, on a disagreement with `Cargo.toml`, and on a missing or empty
  CHANGELOG section; the release is created as a **draft**, so AGENTS.md §6's artifact
  smoke test happens before anyone else can see it, and publishing is the owner's click.
  A tag with a prerelease suffix (`v0.9.9-rc1`) is accepted, marked `--prerelease` and
  allowed to fall back to `[Unreleased]` — which is what makes a rehearsal of the whole
  workflow possible without inventing a version.
- **The guard's own refusals are exercised on every pull request** (`--self-test`, in
  ci.yml's `lint` job): a workflow's error paths are otherwise only ever reached by a
  release that fails, which is the worst place to find out (lessons §10).
- **`nfpm` came from an unsigned repository at an unnamed version.** Both workflows added
  `deb [trusted=yes] https://repo.goreleaser.com/apt/` — `trusted=yes` is apt being told
  not to check the signature — and installed whatever was newest, into the job that builds
  the `.deb`/`.rpm`/`.pkg.tar.zst` a stranger installs. `tools/install_nfpm.sh` pins 2.47.0
  and verifies its SHA-256, shared by `release.yml` and `packaging.yml` exactly as
  `install_inno.ps1` is, so the gate cannot validate packages built by a different tool.
  Measured in an `ubuntu:24.04` container, both runs: installs, verifies, and is idempotent
  — the first spelling looked for a `version:` line that nfpm does not print (it prints
  `GitVersion:`), and the script then rejected the copy it had just installed. A tool's
  `--version` output is a measurement, not a guess.
- **The licences travel now.** Three gaps, one shape: the spellcheck dictionaries' licences
  reached every artifact, the 22 vendored grammar licences reached none (the grammars are
  compiled into the binary, so they had no file to sit beside), no artifact carried the
  texts of the 558 locked packages, and `PRIVACY.md` was in the archives and the installer
  but **not** in the Linux packages. Now: `THIRD-PARTY-NOTICES.md` generated by `cargo
  about` from the release's own `Cargo.lock` (367 KB, 215 licence sections over 362
  packages — measured), `licenses/syntaxes/` beside it, and the policy in
  `/usr/share/doc/mindfork-rs/`. The notice file is **not committed** (`.gitignore`): it is
  derived from a lock file, and the copy that matters is the one built with the release.
  `packaging.yml` generates it too — that workflow already triggers on `Cargo.lock`, so a
  dependency whose licence the list cannot account for fails on the pull request rather
  than on the tag. `build-packages.sh` refuses to run without the file and prints the one
  command that makes it.
- **Verified in a container before the rehearsal**: the packages carry `PRIVACY.md`,
  `PRIVACY.ru.md`, `THIRD-PARTY-NOTICES.md` and all 22 grammar licences under
  `/usr/share/doc/mindfork-rs/`, and the missing-notices arm refuses with exit 1.
- **Dependencies**: `quick-xml` 0.39.4 → 0.42.0, which drops both RUSTSEC ignores from
  `deny.toml`. It turned out to be ours alone — syntect taken with `default-features =
  false` no longer pulls it through plist, so the comment pinning it "to the version
  syntect resolves" described a graph that no longer existed. The bump is a real API move
  (names and text are `str` now, `decode()` is gone in favour of `xml10_content()`), three
  call sites in `doc_extract.rs`, its six tests green. `chacha20` 0.10.1 was **yanked** and
  sat in the lock through pdf-extract → lopdf → rand; updated to 0.10.2, and `yanked` in
  `deny.toml` is now `deny` rather than `warn`.
- **The rehearsal earned its keep on the first try.** `v0.9.9-rc1` proved the parts that
  matter from the run's own artifacts — the CI-built `mindfork.exe` imports neither
  `VCRUNTIME140.dll` nor any `api-ms-win-crt-*`; the notices came out 359 KB / 215 licence
  sections and byte-identical inside the `.deb`; `/usr/share/doc/mindfork-rs/` carries the
  privacy policy and `licenses/syntaxes/`; nfpm installed as `2.47.0` with its hash
  verified — and then **the Windows installer job failed**: Inno Setup takes digits and
  dots in `VersionInfoVersion`, and the script handed it `AppVersion` = `0.9.9-rc1`. The
  prerelease mechanism meant to exercise this workflow could therefore never have reached
  the installer, which is the one artifact whose payload cannot be checked from outside.
  Fixed by deriving a numeric `NumericVersion` for the two `VersionInfo*` fields while
  `AppVersion` keeps the suffix for the user and the file name; the gate test pins both the
  fields and the derivation, and the compile was verified locally against the pinned Inno
  Setup 7.1.0 for `0.9.9-rc2` and `0.9.9` alike.
- **Rehearsal 2 — `v0.9.9-rc2`: GO.** Every job green and the page **draft and
  prerelease**; checked on the published assets: `sha256sums.txt` recomputed and matching,
  the Windows binary *inside the archive* importing neither `VCRUNTIME140.dll` nor any
  `api-ms-win-crt-*`, `THIRD-PARTY-NOTICES.md` and `PRIVACY.md` and 22 grammar licences in
  both archives and in the `.deb`, the installer compiled from a prerelease version, and
  the attestation step **skipped** because the repository is private — the guard behaving
  as designed. Not exercised, and said so rather than implied: the `[Unreleased]` fallback
  (a `## [0.9.9]` section exists, so the guard correctly preferred it) and the attestation
  itself. Full table in [release-pipeline.md](../research/release-pipeline.md) §8.
- **Gates**: fmt / clippy / test green — 3288 unit tests, 188 `#[ignore]` — plus the six
  documentation gates and the two new ones (`actions_pin_check`, `release_guard --self-test`).

### Post-M9: public release readiness — stage 4a, the ways a first run ends badly (done)

- **Stage 4a of the track** ([robustness-and-defaults.md](../research/robustness-and-defaults.md);
  forks decided by the user on 2026-09-18 — F1(a), F2(a), F5(a) at the recommendation,
  **F3(b)** and **F4(c)** against it, and the stage split into two pull requests). Stage 3
  was about what a stranger downloads; this one is about the ways the first ten minutes
  end badly that are nobody's fault but ours. The engine half — a server started without a
  model, and the reply budget — is in [engine.md](engine.md); here the rest.
- **D1 — a dead core left a live interface.** `runtime.spawn(orchestrator::run(..))`
  dropped the `JoinHandle` and the UI drained events with
  `while let Ok(event) = rx.try_recv()`, which reads a **closed** channel exactly as an
  empty one. So a panic in the orchestrator restored the terminal, killed the task, and
  left the interface running and repainting with nothing behind it: every command went
  into a channel with no reader, nothing answered, and the only way out was to quit. The
  drain is now `drain_events` → `Idle | Applied | BackendGone` — a named function because
  the loop itself needs a real terminal and this decision is the part worth a test (two:
  a queue drained in one pass, and a closed channel that still applies what was queued
  before the death). The session then ends with a localized line naming the log file and
  a non-zero exit; `main` keeps the handle, so the panic reaches the log rather than the
  alternate screen that ate it.
- **D3 — a fatal error vanished with its window.** Double-clicked from Explorer, a console
  application gets a console of its own that Windows destroys at exit, so every refusal
  printed before the interface opens flashed by unread — indistinguishable from "it does
  nothing when I click it". `GetConsoleProcessList` answers whether that is the case, and
  it was measured rather than assumed: **3** processes attached when started from a shell,
  **1** in its own console. `shared/console.rs` waits for Enter when the count is 1 **and**
  stdout is a terminal — the second condition is not a formality, since a redirected
  launch would otherwise hang a script. Verified both ways on the built binary: launched
  with a wrong flag in its own console it was still alive after four seconds; from a shell
  the same refusal printed and exited 2 immediately.
- **D4 — "already running" exited 0**, telling whatever started it that the app had run
  and finished cleanly. It is 2 now, the code the CLI already answers a wrong invocation
  and a launch without a terminal with. It is also the likeliest double-click of all — the
  user clicks the shortcut again because the first window is behind something — so it is
  one of the places D3 holds the window.
- **D5 — an external locale fell back to Russian.** `REFERENCE` was `Lang::Ru` from the
  days when the sources were Russian; with `en`/`ru` at full key parity under test it was
  invisible for the built-ins and decided exactly one thing: what a `data/locales/de.json`
  shows for a key it is missing. English now — and with it the translation template
  `mindfork locales export` writes, which is the other thing the reference decides. The
  two tests that pinned the old answer were rewritten to assert the new one, including
  that it is **not** the Russian string.
- **D6 — the installer never touched `PATH`** while the app's own guidance says to run
  `mindfork llama setup`. An optional task adds `{app}` to the user's environment (the
  machine's on an "all users" install), **unchecked by default** — the user's choice
  against the recommendation, and the cautious one: an installer that edits the
  environment unasked is a surprise. `NeedsAddPath` keeps an upgrade from appending the
  same directory twice, and an uninstall takes the entry back out by hand, because
  `uninsdeletevalue` would delete the whole `Path`. Compiled against the pinned Inno Setup
  7.1.0; the install itself is the owner's check.
- **Gates**: fmt / clippy / test green — **3294 unit tests, 188 `#[ignore]`** (+6 unit
  tests, +1 live smoke).

### Post-M9: public release readiness — stage 5a, the documents a stranger meets (done)

- **Stage 5a of the track** ([public-documents.md](../research/public-documents.md);
  forks decided by the user on 2026-09-18, all four at the recommendation: **0.10.0**
  for the first public release, a manual **in the repository**, a **deep** README trim,
  and everything on the website except a community channel). Stages 1–4 changed what the
  app does; this one changes what someone finds when they arrive.
- **There was no manual, and that was measured rather than assumed.** Three documents
  hold manual-shaped content and none of them is one: the `F1` help (About / Hotkeys /
  Commands / License / Legal / Components) is a *reference* that explains no screen; the
  README's three keymap tables are the same kind of thing; and `spec.md` §11 — 1,832
  lines — is the complete description of every screen written for implementers. The
  website's nine articles cover the *concepts*. What was missing was the task-oriented
  middle, so [manual.md](../manual.md) is that: the first five minutes, the screens, chats
  and profiles, the four different memories, files and images and the code workspace, the
  tools and what each switch opens, settings worth knowing, the keys and commands (moved
  out of the README), and what to do when something goes wrong. Its labels were taken
  from `locales/en.json` rather than from memory, so "Python execution" and "Background
  runs (subagent/dialogue)" are what the screen actually says.
- **The README is a front page again**: **43,386 → 12,278 bytes**, 691 → 256 lines. The
  keymap went to the manual, "How it's built" shrank to the three decisions that shape
  the code, Development to the gates and the two GPU-free routes, and the feature list
  from 229 lines to seven bullets. [docs/README.md](../README.md) is the human index
  `CLAUDE.md` deliberately is not — two tables, "using the app" and "working on the
  code".
- **`Cargo.toml` had six fields and needed twelve.** `description` (the one sentence,
  now also in `nfpm.yaml`, which had been omitting Grok), `keywords`, `categories`,
  `readme`, `documentation`, `rust-version` — and an `include` list, which is the part
  that was measured: `cargo package` was **700 files, 26.8 MiB, 9.0 MiB compressed**,
  carrying `docs/`, `assets/`, the website and `to_main.bat` into a crate nobody would
  build them from. With the list: **367 files, 15.4 MiB, 3.8 MiB compressed**.
- **The verification build earned its minutes twice.** `cargo package` (the real one,
  not `--no-verify`) first failed to find `docs/legal/*` — the Russian legal texts are
  `include_str!`-ed into the binary by `shared/credits.rs`, so an include list without
  them is a *build* failure, not a missing document. Then it warned
  `icon not found, .exe will ship without it`: `build.rs` embeds
  `assets/mindfork.ico`, and an `include` that drops `assets/` ships a Windows binary
  with no icon. Both are in the list now, and the lesson is in
  [lessons.md](../lessons.md) §1: an `include` is a build input list, and only a
  verification build knows what is on it.
- **The rest of the audit's §2.3 documents row**: `CODE_OF_CONDUCT.md` (the Contributor
  Covenant 2.1, downloaded rather than reconstructed, with the reporting address that
  PRIVACY.md and 1160 commits already carry); `.github/ISSUE_TEMPLATE/` — a bug form
  asking exactly what CONTRIBUTING says to include, a feature form, and a `config.yml`
  routing security to the private channel; CONTRIBUTING's *"your first build, with
  nothing installed"* — clone, `cargo test`, `cargo run -- demo`, and the statement that
  a live run is required only for engine, memory and tool work; and the README's status
  line, which had said **3217 unit tests / 176 smokes** since v0.9.9 and now says the
  true 3323 / 196.
- **Tracked leftovers gone**: `run_all_tests.bat` (it carried a LAN address),
  `to_main.bat`, and `docs/ui-design/` — 7 files and ~850 KB of a design-tool export
  with a generated third-party runtime and a Cyrillic-named HTML file. They were listed
  under stage 6, the owner's flip checklist, but removing tracked files is a pull
  request, not a checklist step.
- **No live run, stated rather than skipped** (AGENTS.md §3): prose, metadata and a
  package manifest, with no engine, memory or tool path touched. What stood in for one:
  the eight repository gates, and **`cargo package` with its verification build**, which
  is what caught both defects above.
- **Gates**: fmt / clippy / test green — **3323 unit tests, 196 `#[ignore]`** (unchanged;
  this stage adds no code).

### Post-M9: public release readiness — stage 5c, the release pull request (done)

- **The release pull request for 0.10.0** (AGENTS.md §6 step 1;
  [public-documents.md](../research/public-documents.md) fork F1(a)). The version
  question was the one fork of stage 5 that was not about prose: the project's own
  rule promotes to **1.0.0** *"once the track is proven in production (CI green on both
  OSes + migration scaffolding merged + release pipeline has shipped ≥1 release)"*, and
  the third condition is exactly the one this release satisfies rather than inherits —
  the pipeline has been rehearsed twice (`v0.9.9-rc1`, `rc2`, both drafts, both deleted)
  and has never published anything. So **0.10.0**, with 1.0.0 following once a release
  has actually shipped and the promise is earned in public rather than announced.
- **What the mechanical half changed**: `Cargo.toml` and `Cargo.lock`,
  `site/zola.toml`'s `app_version` (the version the site's overview says it describes),
  `CLAUDE.md`'s status header, `[Unreleased]` → `[0.10.0] — 2026-09-18` with a fresh
  empty `[Unreleased]`, and the comparison links.
- **The section opens with a highlights paragraph** (N8 of the design doc), because the
  release body *is* that section verbatim — `tools/release_guard.py` cuts it out of the
  file and hands it to `gh release create --notes-file`. Without one, the first public
  release page would open on `### Added`. Measured after writing it: the guard accepts
  `v0.10.0`, matches it against `Cargo.toml`, and produces **258 lines** of notes whose
  first paragraph is the highlights.
- **What the release page will say the release is**: the invisible half (a Windows binary
  that starts on a clean machine, file tools that cannot leave the folder they are given,
  a sandbox with no route to the LAN, every dependency's licence travelling with every
  download, a tag checked against this changelog before anything builds) and the visible
  half (the model picker, a thinking model's answer no longer cut in the middle, and a
  manual).
- **Gates**: fmt / clippy / test green — **3323 unit tests, 196 `#[ignore]`**; the tag
  guard run for real against the new version.

### Post-M9: the Cargo package becomes `mindfork` (done)

The crate is renamed for crates.io, where the About dialog has been pointing all
along (`credits::CRATE_URL` → `crates.io/crates/mindfork`), and the repository
keeps `mindfork-rs`. **This revises the decision of 2026-08-24**, which kept the
package name too; the user's reason for the split is that the `-rs` is a
repository name — it says the project is written in Rust and keeps it apart from
an unrelated company of the same name — while a registry has no such ambiguity to
resolve. Cargo offers no third way: it publishes strictly under `[package] name`,
so the linked URL and the package name are the same decision. Recorded in
[../research/binary-rename.md](../research/binary-rename.md) §10, where §1, §7 and
§9 are amended rather than left to contradict it.

- **Measured before deciding it was safe.** The three identifiers that name
  something already on a user's disk — the data directory
  (`ProjectDirs::from("", "", "mindfork-rs")`), the API-key crypto strings
  (`ENTROPY`, `HKDF_INFO`, `CHECK_PLAINTEXT`) and the single-instance lock id —
  are frozen literals, each with a comment saying why, and **none** is derived
  from `package.name`. So the rename moves no data and invalidates no stored key.
  The Linux package, `/usr/lib/mindfork-rs/`, the release assets and the Sonar
  project key keep the repository's name as well.
- **The one change that was not cosmetic**: `logging.rs` documents the
  `MINDFORK_LOG` filter as `mindfork_rs=debug`, and an `EnvFilter` target is the
  *crate* name — after the rename that spelling matches nothing. A stale comment
  that would have sent a user to an empty log, rather than one that merely looks
  old.
- **The gate now ties three names instead of two**:
  `assert_eq!(env!("CARGO_PKG_NAME"), APP_NAME)` in place of a literal, beside the
  existing `[[bin]] name` check. `[[bin]]` is redundant now and stays: it is what
  the gate reads, and it keeps the command from following a future package rename.
- **Verification**: `cargo publish --dry-run` — 368 files, 15.4 MiB (3.8 MiB
  compressed), the verification build of `mindfork v0.10.0` green, upload aborted
  by the dry run; fmt, clippy, **3326 unit tests**. No live run applies: a package
  name is read by Cargo and by nobody at runtime.
- **Deliberately not done here**: the publish itself (the owner's, AGENTS.md §5),
  and with it the CHANGELOG line, the README badge and `cargo install mindfork` in
  install.md. They belong to the next version bump — `v0.10.0` already tags a tree
  whose package was `mindfork-rs`, and until the crate is on the registry each of
  those lines is a promise the registry does not keep.

### Post-M9: public release readiness — stage 6, the flip (done)

The last stage of the track, and the only one that is a checklist rather than a
pull request: irreversible, outward-facing actions, taken in an order that put
every reversible check first. Full record —
[../research/public-release-readiness.md](../research/public-release-readiness.md) §5.

- **The audit came before the deletions, and both before the flip.** Every text
  blob in the object database (**9 229**, over 1 776 commits) and every piece of
  GitHub-side prose (**582** pull requests, 286 comments, 11 releases) was scanned
  for nine credential shapes: **zero hits**. The blocker's named worry — the
  Hugging Face namespace that `tools/hf_api.py` prints into every sweeper log —
  turned out to be `vshylov`, the owner's own GitHub login, so the flip disclosed
  nothing the repository URL did not. What the pass did surface was unasked for:
  222 of 582 pull requests are in Russian, and the notes of v0.9.0–v0.9.2 entirely
  so.
- **B2 was wider than B2 said.** The pre-0.9.9 release assets carried the
  spellcheck dictionaries without their licence texts — measured in the files, not
  inferred from the commit date: at v0.9.8 `en_GB.aff` had a one-line "Released
  under LGPL" and `en_US.aff`/`ru_RU.aff` had nothing. The same payload sat in
  **183 Actions artifacts** (2.8 GiB) that the blocker never mentioned and that a
  public repository serves to anyone until retention expires. Deleted: 59 assets
  (484 MiB, 8 downloads ever) and those 183 artifacts. The residue is written
  down rather than glossed: GitHub's generated source archives for those tags
  still contain the dictionaries, and removing them would mean deleting the tags.
- **Two measurements that are not in any document.** A draft release created
  *before* immutability is enabled **does** become immutable when published
  (v0.10.0: `draft=false, immutable=true`) — the docs are silent on it. And
  enabling `secret_scanning_validity_checks` or
  `secret_scanning_non_provider_patterns` returns 200 while leaving both
  `disabled`: paid features, refused without an error.
- **A new rule collided with the project's own procedure.** The `v*` tag ruleset
  forbids deleting a tag, while AGENTS.md §6 rehearses the release pipeline with a
  `v<version>-rc1` tag that is inspected and then deleted. Excluded `v*-rc*`,
  `v*-alpha*`, `v*-beta*`: release tags untouchable, rehearsals disposable.
- **B1 closed with a stranger's view**: no token, and the repository, `/releases`,
  `/releases/latest`, the API and the manual all answer; the asset downloads and
  `sha256sums.txt` names exactly the six binaries.
- **Not done here**: `cargo publish` (the owner's, at the next bump) and the
  announcement, which is its own pull request because merging it deploys the site.

### Post-M9: crates.io — the publish becomes a button the owner presses (done)

- **The registry is the one channel this project cannot take back.** A GitHub
  release is built as a draft, smoke-tested and published when it looks right,
  and a bad one can be deleted; a crate version that has been uploaded can only
  be **yanked** — the files stay downloadable, and the number never becomes free
  again. That asymmetry is the whole design of
  `.github/workflows/crates-io.yml`: it does **not** run on the `v*` tag push
  that starts `release.yml`, because between that tag and a release anyone
  should trust sits AGENTS.md §6 step 5, the artifact smoke test. It runs on
  `release: published` — the owner's own act, the one that ends that step — so
  what reaches the registry is the tree the published binaries were built from,
  and one action feeds both channels. A prerelease (the `v<version>-rc1`
  rehearsal of §6, whose tag is deleted afterwards) is excluded by the job's
  `if`.
- **And a rehearsal of its own.** `workflow_dispatch` defaults to
  `dry_run: true`: every step, including cargo's verification build of the
  packaged sources, stopping short of the upload. Turning it off publishes the
  checked-out ref — the way to put on the registry a version that has no release
  of its own to hang off. Both are the owner's press; the agent publishes
  nothing (AGENTS.md §5), which is why this stage delivers the button and not
  the crate.
- **Measured before any of it was written.** The name `mindfork` was still free
  on 2026-09-19 (`crates.io/api/v1/crates/mindfork` → 404), and
  `cargo publish --dry-run` is clean: **368 files, 15.4 MiB (3.8 MiB
  compressed)**, well inside the registry's 10 MiB limit, with the verification
  build finishing. What is in those 368 files matters more than their size:
  `dictionaries/licenses/*.txt` and `syntaxes/licenses/*.txt` are among them.
  Stage 6 deleted 59 release assets and 183 Actions artifacts precisely for
  carrying the dictionaries **without** those texts, and a crate is
  redistribution like any other — the `include` list written for the package
  rename already carried them, and this is the check that it did.
- **Three refusals before the build, not after it.** The same
  `tools/release_guard.py --tag` the release pipeline runs (on a release event
  with the release's own tag, so a tag disagreeing with `Cargo.toml` is caught
  here too; on a dispatch with a tag synthesized from the manifest, where what
  is left to check is that the CHANGELOG has a section for the version). Then a
  `404`-or-refuse question to crates.io about the exact version — placed
  *before* the toolchain and the build, so a re-run over an already-published
  version answers in seconds instead of spending the build and being refused by
  the upload. Then an empty-token check on the real path only, since the
  rehearsal needs no credential. The version itself is read by importing the
  guard's own `cargo_version`, rather than by a second parser that could drift.
- **Two small measurements behind the step bodies.** `release_guard.py --tag`
  always writes `notes.md` into the working directory — the file
  `gh release create --notes-file` is given — and this job wants the verdict,
  not the notes; it removes it. That turned out not to be load-bearing: with an
  untracked `notes.md` present, `cargo package` still packaged, because
  `Cargo.toml`'s `include` is an explicit list and `notes.md` is not in it. The
  second: the verification build needs `libasound2-dev` like every other Linux
  job here, since the package it compiles is the whole application, TTS
  playback included.
- **Every arm driven locally** before the workflow could ever run: the version
  step on a release event and on a dispatch; the guard on a matching tag and on
  `v0.9.1` (refused, naming both versions); the registry question against
  `mindfork 0.10.0` (404 → pass) and against `serde 1.0.0` (200 → refused); the
  publish step as a rehearsal, with a token, and with the token missing. The
  workflow parses, and `actions_pin_check.py` sees 41 references, all pinned.
- **Why the first publish is not 0.10.0 from `main`, and this is the
  measurement that says so.** `v0.10.0` tags a tree whose package was still
  called `mindfork-rs`; `main` is that tree plus the rename and a batch of
  Dependabot merges. Between the two locks **42 dependency versions differ**, 10
  packages appear and 3 disappear (`digest` 0.10 → 0.11, `base64` 0.22 → 0.23,
  `sha2`/`hkdf` a generation up). Publishing `0.10.0` from `main` would put on
  the registry a version that no tag matches and that no released binary was
  built from — and, unlike everything else in this pipeline, it could never be
  corrected afterwards. So the first published version rides the next release,
  and with it the things that are broken promises until the crate is really
  there: the CHANGELOG line, the README's version badge and
  `cargo install mindfork` in install.md.

### Release 0.10.1 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.10.1`): bumped `Cargo.toml` `0.10.0 → 0.10.1` (+ `Cargo.lock`),
  `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` → `[0.10.1] —
  2026-09-19`, a fresh empty `[Unreleased]` opened, comparison links updated. The
  `v0.10.1` tag is applied by the user after the merge (the agent doesn't push
  tags/`main`). Gates green: 3326 unit tests, `clippy -D warnings`, `fmt`, and
  `release_guard.py --tag v0.10.1` accepting the tag this release will carry.
- **PATCH, and the reason is worth stating**: while at `0.x` a MINOR carries
  features (§6), and this release adds none. What it adds is a **distribution
  channel** — the first tag whose publication also puts the crate on crates.io
  through `.github/workflows/crates-io.yml`. The order matters and is the whole
  point of that workflow's trigger: merge → tag → `release.yml` builds the draft
  → the artifact smoke test → the owner publishes → the crate goes up.
- **This is the release that makes three sentences true.** The README's
  `crates.io` badge, `docs/install.md` §1's `cargo install mindfork` section and
  the CHANGELOG line were deliberately withheld until the version that actually
  publishes (the `crates.io` pull request said so), because each of them is a
  promise a reader can test in one command.
- **And the install section says what `cargo install` does not give you**,
  measured rather than assumed: the dictionaries are copied *next to the binary*
  by `build.rs` at build time and `cargo install` keeps only the executable, so
  spellcheck starts off; and the default layout is portable, so the data
  directory lands in `~/.cargo/bin/data/`. Both are consequences of decisions
  taken long before the registry existed for this project, and a reader who
  meets them in the wild without warning would reasonably call them bugs.
- **The publish step's default was moved to the reversible side** before this
  release could use it. It read "rehearse when `dry_run` is `true`, otherwise
  upload", which makes an empty or malformed input fall towards the one action
  in this pipeline that cannot be taken back. It now reads "upload on a
  published release, or on a dispatch that *says* `false`" — everything else
  rehearses. Driven through all seven (event, input, token) combinations: the
  two that upload are the two that mean it. GitHub does always deliver a
  declared input's default, so this fixes no observed failure; it removes the
  need to depend on that when the cost of being wrong is a permanent version.
- **A detail confirmed from the other side.** The entry above recorded that an
  untracked `notes.md` does not make `cargo package` refuse, because
  `Cargo.toml`'s `include` is an explicit list and that file is not in it. This
  release showed the same rule the other way round: run with the version bump
  still uncommitted, `cargo publish --dry-run` stopped and named exactly
  `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md` and `README.md` — the four dirty
  files that *are* in `include`. The dry run belongs after the commit, which is
  where the workflow does it anyway (it publishes a checkout of a tag).
- **One rubric was measured and then not written.** `quinn-proto` 0.11.14 →
  0.11.18 arrived as a **security** release (three advisories), which is the kind
  of thing a CHANGELOG's `Security` section exists for. But `cargo tree -i
  quinn-proto` prints "nothing to print" — on every target and every edge kind:
  the package is an optional dependency of `reqwest` that this build never
  enables, so it sits in `Cargo.lock` and not in the binary. A `Security` line
  would have claimed a fix no user of this program ever needed. The lock entry is
  updated anyway, because a lock that lags is a lock nobody trusts.
- **What else landed since v0.10.0 and is deliberately absent from the notes**:
  the Dependabot batch as such, the `CI gate` job and the branch ruleset behind
  it, the stage-6 record and the launch post. A changelog is what a user's
  installation does differently, and none of those change it.
- **Published, and the numbers of it.** Publishing the GitHub release at
  00:12:01Z started `crates-io.yml`, and `mindfork 0.10.1` was on the registry at
  00:14:11Z: 3 941 402 bytes, MIT, one binary target, `rust-version` 1.96, not
  yanked, the declared keywords and categories intact. That run was the first
  execution of the branch no rehearsal can reach — `dry run false`, the upload
  taken, the URL printed by the last step. `cargo info mindfork` resolves it from
  the index, and the README's badge renders `v0.10.1`.
- **What the registry does not show, written down so it is not mistaken for a
  failure later**: docs.rs answers `doc_status: false`, because it builds
  documentation for a library target and this crate has none. The
  `documentation` field has always pointed at the manual, and that is the link
  the crates.io page carries.

### Release 0.10.2 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.10.2`): bumped `Cargo.toml` `0.10.1 → 0.10.2` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.10.2] — 2026-09-20` under a two-sentence lead, a fresh empty `[Unreleased]`
  opened, comparison links updated. The `v0.10.2` tag is applied by the user after
  the merge (the agent doesn't push tags/`main`). Gates green: 3379 unit tests
  (196 `#[ignore]`), `clippy -D warnings`, `fmt`, and `release_guard.py --tag
  v0.10.2` accepting the tag this release will carry — its extracted notes read
  through, since they are the text of the draft.
- **The number is the owner's, and it bends §6 knowingly.** While at `0.x` a MINOR
  carries features and a PATCH carries fixes, and `mindfork stats` is a feature;
  the request named `v0.10.2`. What argues for it: the command is read-only and
  lives entirely outside the TUI, no storage format moves (the only new format is
  the snapshot's own, `SNAPSHOT_FORMAT`, which nothing but `--compare` reads), and
  the one change on screen is a fix. Recorded so that the PATCH is not later read
  as an oversight, or as a precedent that a track is a PATCH.
- **What the release carries**: both stages of `mindfork stats`
  ([docs/history/data-stats.md](../history/data-stats.md)), `restore`'s password
  prompt on stderr with the saved-password refusal named as such, and the
  one-frame chat switch. No `Data` rubric, because there is nothing under it: no
  schema constant changed between `v0.10.1` and this commit (checked in the diff,
  not assumed), so 0.10.1 and 0.10.2 open the same files and no migration runs.
- **What else landed since v0.10.1 and is deliberately absent from the notes**:
  the site's structured data, its `Cache-Control`, IndexNow, `/llms.txt` and the
  Search Console record; the README badges; the crates.io item closing in the
  roadmap. A changelog is what a user's installation does differently, and none
  of those change it.
- **The release post ships in this pull request**, as its own commit — 0.9.9's
  shape (#548). It has a consequence worth writing down once: `site.yml` deploys
  on the merge, and the release is a draft until the artifact smoke test and the
  owner's publication, so for that window mindfork.io says "0.10.2 is out" about
  a release the releases page does not list yet — and `cargo install mindfork`,
  which the post names, lags by the few more minutes `crates-io.yml` takes after
  the publication. `app_version` has had the same window since §6 put it in the
  release PR. It is short, it is the owner's to close, and splitting the post
  into a second pull request merged after the publication is the alternative if
  it ever matters; it was not taken here.
- **`release_guard.py --tag` writes `notes.md` into the working directory** —
  right for the workflow, which reads it in the next step, and a stray untracked
  file when the guard is run by hand as the checklist's gate. Removed before the
  commit; nothing ignores it, so `git status` is what catches it.
- **This is the second release whose publication also uploads the crate.** Nothing
  about that path changed since 0.10.1 proved it: merge → tag → `release.yml`
  builds the draft → the artifact smoke test → the owner publishes →
  `crates-io.yml` uploads `mindfork 0.10.2` from the same tag.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.10.2` sat
  on the merge commit `4b30a64d`, which was `origin/main`; `release.yml` ran
  17:13:05Z → 17:28:37Z, every job green, and left a draft that was not a
  prerelease with the seven assets 0.10.1 has, each about 1 % larger. Its notes
  were the CHANGELOG's `[0.10.2]` section verbatim plus the footer. All six lines
  of `sha256sums.txt` equalled the `digest` GitHub computes per asset on upload,
  and the downloaded Windows archive hashed to the same value locally — three
  witnesses, one number. From the archive: `mindfork --version` says 0.10.2; the
  image names no `vcruntime`/`msvcp`/`api-ms-win-crt` DLL, so the static CRT of
  the release-pipeline stage holds; a launch with no terminal refuses with exit
  code 2; `stats` on the empty portable root says there is no data and creates
  nothing (the file set hashed equal before and after).
- **And the release's own feature, run by the shipped binary on real data.** A
  `defaults.json` beside the unpacked executable pointed it at the development
  data root (`mode: path`) — 233 chats, 1198 messages. Its `stats` output was
  byte-identical to the development build's, fingerprint included; names, sizes
  and modification times under the root were equal before and after both runs,
  which is "only reads" measured on the artifact rather than on the build that
  passed the tests; and a `--json` snapshot taken by the release binary (about
  300 KB, no message-text field in it) compared *identical* under both binaries.
  One trap for whoever repeats this: that root's interface language is `ru`, so
  the summary is in Russian, and a grep for "fingerprint" finding nothing is not a
  failure. The snapshot (it holds chat titles) and that `defaults.json` were
  deleted afterwards — left in place, the unpacked executable would open the real
  development data for anyone who launched it. Not done from the agent's shell:
  the interactive TUI run and the installer, which stay with the owner.
- **Published, and the numbers of it.** The owner published the release at
  17:35:51Z; it is `immutable` and the repository's latest. `crates-io.yml`
  started two seconds later, and `mindfork 0.10.2` was on the registry at
  17:38:28Z: 375 files packaged — the count the pull request's
  `cargo publish --dry-run` had predicted — 3 985 912 bytes (0.10.1 was
  3 941 402), MIT, one binary target and no library, edition 2024,
  `rust-version` 1.96, not yanked, the declared keywords and categories intact,
  both versions listed and 0.10.2 the default. The second execution of the upload
  branch, and nothing about it differed from the first.
- **`cargo info mindfork` must be asked from outside the repository.** Run in the
  checkout it answered `version: 0.10.2 (from .\)` *before* the crate had been
  uploaded — it resolves the local manifest first, so inside this repository it
  can never say anything about the registry. From another directory it resolves
  0.10.2 from the index. The 0.10.1 entry above cites the same command as
  evidence without saying where it was run; the registry API's version record is
  the witness that does not depend on the working directory.
- **The two badges do not move together.** A minute after the upload the README's
  release badge rendered `v0.10.2` and its crates.io badge still `v0.10.1`:
  shields.io's cache, not the registry, and not something to chase.
- **The window this entry predicted, measured.** The site's deploy finished at
  17:10:23Z and the release was published at 17:35:51Z, so mindfork.io said
  "0.10.2 is out" for **25 min 28 s** before the releases page agreed, and named
  `cargo install mindfork` for **28 min 05 s** before the registry had the
  version. `release.yml` itself is 15 min 32 s of it and the smoke test above most of
  the rest — so the window cannot be closed by hurrying, only by merging
  the post in a second pull request after the publication. At this project's
  traffic it has not been worth a second pull request; the number is here so the
  next release decides on a measurement rather than on a guess.

### Post-M9: the README's screenshots are the dark ones (done)

- **The shot should look like the thing it shows.** The five README captures
  were a `<picture>` pair switched by `prefers-color-scheme`, so a reader whose
  system is light saw mindfork rendered on a white terminal — a configuration
  almost nobody runs. A terminal screenshot is not a page element that should
  follow the page's theme: the console it is a picture *of* has a dark
  background in most setups, and the dark capture is the authentic one in either
  theme. The owner asked for the dark variants; the five `<picture>` blocks
  collapsed to a plain `<img>` of `*-dark-en.png` (branch
  `docs/readme-dark-screenshots`).
- **The same README is the crates.io page, and crates.io drops `srcset`.**
  Measured on the published rendering
  (`static.crates.io/readmes/mindfork/mindfork-0.10.2.html`): the renderer
  rewrites a relative `<img src>` to an absolute
  `github.com/vshylov/mindfork-rs/raw/HEAD/…?sanitize=true`, and leaves
  `<source srcset>` exactly as written. Confirmed in a dark-scheme browser on
  `crates.io/crates/mindfork`: all **six** `<picture>` images — the wordmark and
  all five screenshots — resolved to `https://crates.io/crates/assets/…` and
  reported `naturalWidth` **0**. That URL is a 404 (checked directly, both with
  and without the `/crates/` prefix), so every visitor arriving in dark mode has
  been reading a crate page with six blank images. The collapse fixes five of
  them for free: a plain `<img>` is the one element crates.io does rewrite.
- **The wordmark stays a `<picture>` and got the URL crates.io would have
  written itself.** A logo genuinely must contrast with the page under it, so
  the theme switch is right there — but its dark `<source>` now carries the
  absolute
  `https://github.com/vshylov/mindfork-rs/raw/HEAD/assets/mindfork-wordmark-dark.svg?sanitize=true`,
  the same form crates.io emits for the light `<img>`. Verified: `200`,
  `image/svg+xml`, **2606 bytes** — byte-for-byte the committed file. This is
  the one `<picture>` left in the README, and it is the one that needs to be.
- **Nothing changed in the capture pipeline.** Both themes are still generated
  and still committed: mindfork.io inlines the light **SVG**s under its own
  theme toggle, and the drift gate sweeps the whole matrix. Only which file the
  README embeds changed.
- **crates.io will keep showing the old README until the next publish.** The
  rendering is a snapshot taken at publish time — there is no re-render for a
  crate already on the registry — so the dark screenshots reach
  `crates.io/crates/mindfork` when 0.10.3 is published, and not before. The
  GitHub README changes on merge.
- **Tests**: unchanged (3379 unit green, 196 `#[ignore]`); no code was touched.
  Gates run: `link_check.py`, `doc_index_check.py`, `cyrillic_scan.py`. **No
  live run** — a documentation PR, no engine/memory/tool path (AGENTS.md §3).

### Post-M9: `install.sh` — the release installs itself on a bare Linux box (done)

- **Stage 2 of the provisioning track**
  ([cloud-provisioning.md](../research/cloud-provisioning.md) §4.4, forks F5 and
  F6). `mindfork setup` cannot put `mindfork` on a machine that does not have it,
  and on a rented pod that machine is new at every stop. `packaging/linux/install.sh`
  is that first step and nothing more: platform check, the archive, its checksum,
  the one library a bare image lacks, a link, and — after `--` — the rest of the
  line handed to `mindfork`, which is where the real work (`setup`) stays, in
  tested Rust.
- **A release asset, by the user's choice (F5)**: `releases/latest/download/install.sh`.
  `release.yml` copies it into `dist/` *before* the checksums, so it is listed in
  `sha256sums.txt` and covered by the build attestation like every other asset —
  no new root of trust: whoever can publish a release could already ship the
  binary. The site's bucket does not become a code-distribution channel.
- **What the shell is careful about.** POSIX `sh` — verified under `dash`, which
  is what a minimal image has — and one `main` called on the last line, so a
  download cut short runs nothing. The latest tag comes from the **redirect** of
  the releases page, not the API (60 requests an hour, shared by a datacenter's
  whole address). A tag is validated before it reaches a URL or a file name. The
  archive is refused unless `sha256sums.txt` lists it and agrees — the release
  writes `<hash>  ./<name>`, and the parser reads that spelling and the two
  `sha256sum` writes elsewhere. It is unpacked beside the target and the binary
  **moved** in, because `tar` over a running binary is "Text file busy" and a
  rename is not. Whether the app can start is decided by **running it**, not by
  asking a package database: the loader names `libasound.so.2`, the script
  installs the distribution's package (`libasound2t64` before `libasound2` — the
  time_t64 trap of `nfpm.yaml`, third appearance) as root or through
  passwordless `sudo`, and otherwise stops with exit code 3 and the exact
  command. A version already in place is recognised by a marker file, so the
  line a restarted pod runs downloads nothing; `DIR/data` is never touched.
- **`--from DIR` is a feature and the test seam at once**: install from files on
  disk, no network. It is what lets `packaging/linux/install_test.sh` run 25
  scenarios anywhere — every refusal as a control arm (a tampered archive, an
  unlisted one, a missing `sha256sums.txt`, two archives and no `--version`, a
  tag with shell in it), arguments after `--` arriving as five with the one that
  has a space in it whole, a re-run that unpacks nothing, an upgrade that moves
  the marker and not the data — and what lets the **release job install its own
  archive** with its own script from its own `sha256sums.txt` before the draft
  exists, requiring the tag's version back (a rehearsal tag's suffix stripped:
  the binary's version is `Cargo.toml`'s).
- **Verified locally** in a bare `ubuntu:24.04` with no network: 25/25 with a
  real Linux binary (`libasound` absent → exit 3, the `apt-get` line named),
  22/22 without one; the redirect resolves to `v0.10.2`, whose asset names are
  the ones the script builds. **In CI** (`packaging.yml`, new `install-script`
  job): five bare images — Ubuntu 24.04 and 22.04 (the `libasound2` fallback),
  Debian 12, Fedora, Arch — run the scenarios, a real install in which the
  script installs the distribution's ALSA package itself and the app answers
  `--version`, and the download of the latest published release end to end.
  `shellcheck --severity=warning` runs on both scripts.
- **In CI, as measured** (the pull request's own `packaging.yml` run): all five
  images green on the first push. Ubuntu 24.04, Ubuntu 22.04 and Fedora each
  print `passed=25 failed=0` and turn out to be bare of `libasound` — the real
  binary does not start there, the script answers exit 3 with the command. In
  the real install the script says `libasound.so.2 is missing … — installing`,
  brings in the distribution's package (`apt` on 22.04, where the `libasound2`
  fallback is the one that exists; `dnf` on Fedora), and `mindfork 0.10.2`
  answers, through the `/usr/local/bin` link too; the second run prints
  `already installed`. With no `--version` the redirect resolved to `v0.10.2`,
  the published archive was downloaded, `sha256 ok`, unpacked, and answered
  `mindfork 0.10.2`. `shellcheck` clean.
- **Rehearsal — `v0.10.2-rc1`: GO**, 2026-09-21, on the merge commit of the pull
  request (`95aa418d`, the user's tag). Every job green and the page a **draft
  prerelease**. `install.sh` (13 460 bytes) is among its eight assets and the
  first line of `sha256sums.txt`; the digest listed there, the digest of the
  downloaded asset and the digest of `packaging/linux/install.sh` at the tag are
  the same `701cecea…`. The new step printed `passed=24` — one fewer than in a
  bare image, because the runner *has* `libasound`, so the "names the library"
  arm has nothing to name — and `installed: mindfork 0.10.2 (expected: mindfork
  0.10.2)`: the rehearsal tag's suffix is stripped as designed. **The build
  attestation covers the script**: `gh attestation verify install.sh` exits 0
  with `install.sh` among the subjects, workflow `release.yml`, ref
  `refs/tags/v0.10.2-rc1` — and exits 1 on a file the release never produced,
  which is the arm that says the 0 means something (the command prints nothing
  on success; read `--format json`). Last, the draft's **own archive installed
  by the draft's own script** in a bare `ubuntu:24.04` with no network
  (`--from`): `sha256 ok`, unpacked, the marker `v0.10.2-rc1`, and the expected
  exit 3 for the missing library. The draft and the tag are the user's to delete.
- **Owed**: the pod probe, after which install.md §3.4's recipe — written from
  RunPod's documentation and from what was measured in containers — gets its
  measured numbers.
- **Gates**: no Rust changed — **3408 unit tests, 197 `#[ignore]`**, as before;
  link / source-language / index / action-pin gates green.

### Release 0.11.0 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.11.0`): bumped `Cargo.toml` `0.10.2 → 0.11.0` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.11.0] — 2026-09-21` under a lead paragraph, a fresh empty `[Unreleased]`
  opened, comparison links updated. The `v0.11.0` tag is applied by the user
  after the merge (the agent doesn't push tags/`main`). Gates green: 3408 unit
  tests (197 `#[ignore]`), `clippy -D warnings`, `fmt`, and `release_guard.py
  --tag v0.11.0` accepting the tag this release will carry — its 47 lines of
  notes read through, since they are the text of the draft (and the `notes.md`
  it drops in the working directory removed, as recorded under 0.10.2).
- **A MINOR, by §6's own rule**: while at `0.x` a MINOR carries features, and
  this one is a track — `mindfork setup`, the install script, backend families —
  with three fixes to `llama setup` beside it. The owner chose the number and
  the moment (2026-09-21).
- **Why now, before the pod probe**: `main`'s README has advertised
  `releases/latest/download/install.sh` since the install script merged, and
  that address is a **404** until a release carries the asset (measured after
  the merge — `v0.10.2` has seven assets and the script is not one of them). And
  the probe that is still owed cannot be run in full against 0.10.2 at all: that
  binary refuses CUDA on Linux, has no `setup`, and ships no script. After this
  release the probe *is* the line in the README, end to end, on a rented pod —
  the acceptance test of the whole track. Nothing in the release is worse than
  what it replaces; what the probe finds goes into 0.11.1.
- **What the release carries**: the provisioning track through stage 2
  ([cloud-provisioning.md](../research/cloud-provisioning.md)) — `mindfork
  setup` with `--set` and `--verify`, `install.sh` and install.md §1/§3.4,
  `--backend` families, and the three `llama setup` fixes (CUDA on Linux refused,
  the version read as a log line with the build check skipping in silence, a
  half-uploaded nightly picked). No `Data` rubric, because there is nothing under
  it: no schema constant and no config field changed between `v0.10.2` and this
  commit (checked in the diff, not assumed), so 0.10.2 and 0.11.0 open the same
  files and no migration runs.
- **Deliberately absent from the notes**: the site's release gate and its
  rehearsal, the README's dark screenshots, a CI action bump, the research
  documents. A changelog is what a user's installation does differently.
- **The first release with eight assets**, and the first whose `release` job
  installs its own archive with its own script before the draft exists
  (rehearsed GO on `v0.10.2-rc1`). The draft's smoke test (§6 step 5) gains the
  script's checks: one digest three ways, the attestation read with `--format
  json` and a control arm, the archive installed `--from` the downloaded assets
  in a bare container.
- **The release post ships in this pull request**, as its own commit — and for
  the first time its merge does **not** put it on the site: `site.yml` now holds
  the deploy while `Cargo.toml` names an unpublished version
  ([site-waits-for-release.md](../research/site-waits-for-release.md)). This is
  the first real hold; its timings belong in the entry that records the
  publication. The site's install page gains the one-liner in the same commit.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.11.0`
  sat on the merge commit `0c52a4bb`, which was `origin/main`; `release.yml` was
  green and left a draft that was not a prerelease, with **eight** assets — the
  seven 0.10.2 has, and `install.sh`. Its notes were the CHANGELOG's `[0.11.0]`
  section byte for byte (51 lines, compared against the guard's own extraction).
  All seven lines of `sha256sums.txt` equalled the `digest` GitHub computes per
  asset on upload, with nothing listed that is not an asset — checked without
  downloading a binary. The job's new step said `passed=24 failed=0` and
  `installed: mindfork 0.11.0 (expected: mindfork 0.11.0)`. For the script, one
  digest three ways (`701cecea…`: the list, the downloaded asset, the file at the
  tag), and `gh attestation verify` exit 0 with eight subjects, `install.sh`
  among them, `release.yml` at `refs/tags/v0.11.0` — against exit 1 for a file
  the release never produced. **Two** attestations answer for the script, not
  one: it is byte-identical to the rehearsal's, an attestation is bound to a
  digest, and the rehearsal's outlived the deletion of its draft and its tag.
  Then the draft's own archive installed by the draft's own script in a bare
  `ubuntu:24.04` with no network: `sha256 ok`, unpacked (the binary, the
  dictionaries, the licences, the documents), marker `v0.11.0`, and the expected
  exit 3 for the missing library.
- **The released Linux binary, run on Linux** — a first for this checklist, in
  the cached lab image, which has `libasound`: installed `--from` the draft's
  assets, it answers `mindfork 0.11.0`; a launch with no terminal refuses with
  exit 2; bare `setup` is help and exit 2; `setup --model … --ctx … --set …`
  writes its three settings; a mistyped `--set` key is refused by name. And
  **`llama backends` on Linux lists `cuda-12.8 727 MB (+ CUDA runtime)` and
  `cuda-13.4 562 MB (+ CUDA runtime)`** for build `b11081` — stage 0's fix,
  measured on the shipped artifact against the live release list, where 0.10.2
  printed "no CUDA runtime published". The same listing is the argument for
  families made by upstream on the day of the release: Linux CUDA 13 had been
  `cuda-13.3` that morning (`b11070`, the fixture) and was `cuda-13.4` by the
  evening, so `--llama cuda-13` kept working and `cuda-13.3` would not have;
  `--backend cuda` is refused with both candidates named. Not done: a CUDA
  *install* on Linux under a GPU (727 MB, two tarballs merged into one directory,
  `--list-devices`) — the pod probe's; and the Windows archive's headless smoke,
  the interactive TUI run and the installer, which stayed with the owner.
- **Published, and the numbers of it.** The owner published the release at
  21:44:52Z on 2026-09-21; it is the repository's latest. `crates-io.yml` started
  two seconds later and finished at 21:47:44Z; `mindfork 0.11.0` was on the
  registry at 21:47:30Z — 4 011 683 bytes (0.10.2 was 3 985 912), not yanked, the
  default version. The third execution of the upload branch, and nothing about it
  differed.
- **The address the README had been promising answered.**
  `releases/latest/download/install.sh` was a 404 from the merge of the install
  script until this publication, and a 200 after it. The README's line was then
  run as published, by an **unprivileged user** in a container — a path neither
  the scenarios nor CI had taken, since both run as root: the latest tag resolved
  from the redirect to `v0.11.0`, the archive downloaded, `sha256 ok`, unpacked,
  `not linked into /usr/local/bin (no permission). Run it as: /tmp/mf/mindfork`,
  `mindfork 0.11.0`, and the arguments after `--` handed over; the same line again
  said `already installed` and downloaded nothing.
- **The site followed by itself, for the first time with a real hold behind it** —
  3 min 37 s from the publication to the post being live, where 0.10.2's post had
  gone out 25 min 28 s *before* its release. The timings are in
  [website.md](website.md), "the site waits for the release".

### Post-M9: `install.sh` failed on the first real pod — root without CAP_CHOWN (done)

- **The first run of the README's line on a real RunPod pod, 2026-09-22, failed
  inside `tar`**: 51 lines of `Cannot change ownership to uid 1001, gid 1001:
  Operation not permitted`, then `Exiting with failure status`, and no binary.
  The download and the checksum had passed (`sha256 ok`); the archive was fine.
- **Cause, reproduced locally before the fix.** The release archive records the
  entries' owner as `runner/runner` — uid 1001, the CI runner that packed it
  (`tar -tzvf`). GNU tar run **as root** restores recorded owners by default
  (`--same-owner` is root's default; a non-root user gets `--no-same-owner`
  implicitly). A RunPod pod runs the command as root, but in a container
  **without `CAP_CHOWN`**, where every `chown` is `EPERM`. `docker run
  --cap-drop CHOWN` is the same shape: the released 0.11.0 script there prints
  49 refusals and leaves no `mindfork`; a plain `tar -x` fails the same way; and
  `tar --no-same-owner -x` succeeds with the files owned by root, which is what
  they should be. Every earlier check ran as root **with** `CAP_CHOWN` — the 25
  scenarios locally, the five CI images, the release job — or as an unprivileged
  user, for whom tar never chowns. Neither could see it; only a pod could.
- **The fix is one flag** — `tar --no-same-owner` in `unpack` — with the reason
  in a comment beside it. Nothing about the archive's owner was ever worth
  keeping: the files are the installer's to own. Verified on the **real 0.11.0
  archive** under `--cap-drop CHOWN`: `sha256 ok`, `unpacked`, the binary owned
  `0:0`, the expected exit 3 for the missing library.
- **The test now has the pod's shape, and proves it has it.** `install_test.sh`
  packs its fixtures with `--owner=1001 --group=1001 --numeric-owner`, so every
  scenario exercises a foreign owner whatever uid runs the test; and one new arm,
  under root with `capsh --drop=cap_chown`, has a **control**: a plain `tar -x`
  must be refused (exit 2) where the script must succeed — an environment that
  cannot show the difference cannot test the fix. Root without `capsh` is a
  **FAIL**, not a skip: this is the one arm that found a real defect on a real
  machine, so it does not get to be silently absent. A non-root run skips it and
  says why. `packaging.yml`'s five images gain `libcap2-bin`/`libcap`; the
  release job runs the scenarios under `sudo` so the arm runs there too.
  Measured: 28/28 on Ubuntu 24.04 and 22.04 as root with `capsh`; the FAIL arm
  fires without it; 22/22 with the skip as uid 1000.
- **Shellcheck caught four old lines while it was here** — `check … $?` after an
  `a && b` condition (SC2319), where `$?` is the condition's, not a command's.
  All four are explicit `if … then ok=0; else ok=1; fi` now. `shellcheck
  --severity=warning` is clean on both scripts.
- **What this says about the probe.** One line on one pod found what two days of
  containers could not, because the property that mattered — root without a
  capability — is one no container of ours had. The recipe in install.md §3.4 is
  unchanged: it was right, the script under it was not. **Until 0.11.1 ships,
  the README's line fails on RunPod**; the workaround is to install with a plain
  user's tar (`--no-same-owner` by hand) or to wait for the release.
- **Gates**: no Rust changed — **3408 unit tests, 197 `#[ignore]`**; 28 shell
  scenarios; link / source-language / index / action-pin gates green.
- **And the rest of the line ran on that pod.** With the archive unpacked by hand
  (`tar --no-same-owner`, `libasound2t64` installed), the owner reported that
  `./mindfork setup --sandbox --llama cuda-12 --model <Gemma 4 31B Q8_0>
  --ctx 131072 --verify` **went through without a problem** (2026-09-22). That is
  the first time any of this track has run on Linux under a GPU: the official
  llama.cpp CUDA build for Linux installed with its runtime archive (stage 0), the
  sandbox provisioned in a container, the settings written, and `--verify`
  bringing a 31B Q8_0 model up at a 131 072-token context on the card. The
  probe's remaining questions — the JIT on an 8.0/9.0 card, mmap off a network
  volume, `machine-id` across a stop — are still open, but the acceptance test of
  the track is passed everywhere except at the one flag this entry fixes.
- **And with 0.11.1 published, the line itself — nothing typed but the line.**
  The owner ran the README's command on the pod on 2026-09-22 and it went
  through end to end: `already installed` (the volume had survived), the
  sandbox provisioned (wasmer 7.2.0, Python 3.13.5, every package, the cache
  warmed, the image packed and started), llama.cpp `cuda-12.8` of `b11101`
  downloaded (161 MB) with its runtime (566 MB unpacked) — the family resolved
  to a build twenty newer than the one the docs were written against —
  `devices: CUDA0: NVIDIA RTX PRO 6000 Blackwell Server Edition (97251 MiB,
  96693 MiB free)`, three settings written, and `chat server: ready in 4 s —
  context 131072, text only, 4 slots`. That is the track's acceptance test,
  passed on the machine it was written for; install.md §3.4 now carries the
  numbers, and the research's probe is closed GO (§7).
- **The third run — vision and the embedder — found the provider's port.** With
  `--mmproj` and `--embed-model` added (2026-09-22): the chat server came up
  `takes images` — the finetune's `f16` projector fits its weights — cold after
  a pod reset in **33 s** (34 GB off the volume; 4 s warm the day before), and
  the embedder was refused: `port 8001 is already in use`. `ss -ltnp` on the pod
  named the squatter — **RunPod's own `nginx` (pid 88) on 8001**, the embedding
  server's default, on every pod of the provider. `--set embed.managed.port=8011`
  and both servers came up together. `--verify` had named the cause and not the
  way out; its refusal now ends with the `--set` that moves *that* server's port
  (`engine.managed.port` / `embed.managed.port`, chosen per server, tested per
  server and in both locales), install.md §3.4 lists the port beside the other
  RunPod facts, and the reset's cost — llama.cpp downloaded again, 727 MB,
  because `data/llama/` is on the volume only if `--dir` is — is written down.
- **The model download — closed by a measurement, not by code.** The one
  stage the research had deferred (F4's "later") was tried two ways by the
  owner on the pod: the files' `resolve/main/…` links through `curl` took
  **hours** for the 34 GB pair; `hf download <repo> --include … --local-dir
  /workspace/models`, **minutes** — the Hub's client fetches a file as parallel
  chunks through its Xet backend, where the `resolve` link is one stream.
  Every route the research had sketched for a downloader of ours (§3.4:
  `fetch.sh`'s `curl -C -`, `llama_setup`'s resumable fetch) is that one
  stream, so the measurement rejects them on their merits; and after a pod
  reset, with the files on the volume, the same `hf download` finished in
  20 s and fetched nothing — its `.cache/huggingface/` record beside the
  files, or a hash of them, says they are the ones. install.md §3.4 carries
  the command and the numbers; the research's status, F4, §3.4, §8 and §9
  record the closure; the roadmap drops the stage.

### Release 0.11.1 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.11.1`): bumped `Cargo.toml` `0.11.0 → 0.11.1` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.11.1] — 2026-09-22` under a lead paragraph, a fresh empty `[Unreleased]`
  opened, comparison links updated. The `v0.11.1` tag is applied by the user
  after the merge. Gates green: 3408 unit tests (197 `#[ignore]`), `clippy -D
  warnings`, `fmt`, `release_guard.py --tag v0.11.1` accepting the tag.
- **A PATCH, by §6's rule, and a small one on purpose.** One change since
  `v0.11.0` and it is not in Rust: `install.sh`'s `--no-same-owner`, with the
  scenario that reproduces the pod's shape. No `Data` rubric — no schema
  constant and no config field moved (the diff of `src/` against `v0.11.0` is
  empty), so 0.11.0 and 0.11.1 open the same files.
- **Why a release rather than waiting**: `releases/latest/download/install.sh`
  is the README's first line, and until this ships that line fails on the
  machine it was written for. A published release is the only way the address
  serves the fixed script.
- **The release post is short** and says the one thing: the line failed, why,
  and that it works now — with the owner's own result that the rest of the line
  ran on the pod. `app_version` moves with it; `site.yml` holds the deploy as
  it did for 0.11.0.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.11.1`
  sat on the merge commit `f77e0069`, which was `origin/main`; `release.yml` was
  green and left a draft that was not a prerelease, with eight assets. Its notes
  were the CHANGELOG's `[0.11.1]` section byte for byte (16 lines). All seven
  lines of `sha256sums.txt` equalled GitHub's own digest per asset. The job's
  install step said `passed=27` — the CAP_CHOWN arm **ran on the runner** under
  `sudo`, its control firing (a plain `tar -x` refused, the script succeeding) —
  and `installed: mindfork 0.11.1 (expected: mindfork 0.11.1)`. `install.sh` one
  digest three ways (`d0c4a156…`), `tar --no-same-owner` in the asset, attested
  (one attestation this time: the script changed), the control arm exit 1. And
  the check 0.11.0 lacked: **the draft's own archive installed by the draft's
  own script under `--cap-drop CHOWN`** — `sha256 ok`, `unpacked`, **0 chown
  refusals** where 0.11.0's script had 49, the binary owned `0:0`, marker
  `v0.11.1`, the expected exit 3 for the missing library.
- **Published, and the numbers of it.** The owner published at 12:40:10Z on
  2026-09-22; `crates-io.yml` 12:40:12Z → 12:43:01Z, `mindfork 0.11.1` on the
  registry at 12:42:55Z (4 011 922 bytes, the default version); `Site` started
  by itself two seconds after `crates.io` completed and the post was live at
  12:43:35Z — **3 min 25 s after the publication** (0.11.0: 3 min 37 s). The
  hold on the merge had shown its notice as before. From outside: the post
  answers 200, the home page's structured data says `"softwareVersion":
  "0.11.1"`.
- **The README's line, as published, in the pod's shape.** Root without
  `CAP_CHOWN` in a bare `ubuntu:24.04` with only `curl` added — the container
  that reproduced the failure — ran `curl … | sh -s -- --dir /workspace/mindfork
  -- --version`: the latest tag resolved to `v0.11.1`, `sha256 ok`, `unpacked`,
  `libasound.so.2 is missing … — installing` / `installed`, linked, `mindfork
  0.11.1`, exit 0, **0 chown refusals**; the same line again said `already
  installed`. The one thing that failed on the first pod now passes in the
  same shape; what the owner ran past it by hand (the whole `setup … --verify`
  on a 31B at 131k) is recorded above.

### Release 0.11.2 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (branch
  `chore/release-0.11.2`): bumped `Cargo.toml` `0.11.1 → 0.11.2` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.11.2] — 2026-09-26` under a lead paragraph, a fresh empty `[Unreleased]`
  opened, comparison links updated. The `v0.11.2` tag is applied by the user after
  the merge. Gates green: 3458 unit tests (202 `#[ignore]`), `clippy -D warnings`,
  `fmt`, every step of the Lints job by exit code, and `release_guard.py --tag
  v0.11.2` accepting the tag — its notes the `[0.11.2]` section (the `notes.md` it
  writes into the working tree is untracked and was removed, not committed).
- **A PATCH, as the practice has read §6.** Two tracks since `v0.11.1` — the
  managed server's extra arguments and the attachment birth turn — plus fixes: by
  the letter of §6 ("MINOR — features/tracks") that is a MINOR, but 0.9.x, 0.10.1
  and 0.10.2 all shipped `Added` under a PATCH, and the owner asked for 0.11.2.
- **No `Data` rubric.** No schema constant moved (`git diff v0.11.1 -- src` has
  none); the one new settings field, `extra_args` on the managed sections, is
  additive under the struct's `#[serde(default)]` — the F12 "no bump" case of
  [release-engineering.md](../history/release-engineering.md) — and 0.11.1 ignores it
  (no `deny_unknown_fields`), so a downgrade reads the same file.
- **The `CHANGELOG` section had two `### Changed` headings** — the `setup --verify`
  port hint had been appended under a second one after `Fixed`. Merged into one
  before the rename; the notes the release job builds are the section verbatim,
  followed by the site/install-guide footer `release_guard.py` has appended since
  2026-07-26.
- **The release post** leads with the two things that change what a user can do —
  the extra-arguments table (VRAM **and** the speed it costs: 141.8 → 28.0 tok/s at
  `--n-cpu-moe 20`, from managed-extra-args.md §7) and the page read whole and
  searched in one call (6/6) — then the smaller fixes and the unchanged data.
  `llms.txt` regenerated from its front matter; the site checked and built with the
  pinned Zola 0.23.6 after `site_sync_assets.py`. `site.yml` holds the deploy until
  the release is public, as for 0.11.0 and 0.11.1.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.11.2` sat
  on the merge commit `39fa402e`, which was `origin/main`; `release.yml` was green in
  all six jobs and left a draft that was not a prerelease, with eight assets. Its
  notes were the CHANGELOG's `[0.11.2]` section (60 lines) plus the standard footer.
  All seven lines of `sha256sums.txt` equalled GitHub's own digest per asset.
  `install.sh` was byte for byte 0.11.1's (`d0c4a156…`) — nothing in `packaging/`
  changed but the installer's two privacy pages — and the job's install step said
  `passed=27 failed=0` and `installed: mindfork 0.11.2 (expected: mindfork 0.11.2)`.
  `gh attestation verify --owner vshylov` passed for the Windows and Linux archives.
  The Windows archive's binary answered `mindfork 0.11.2` and ran `mindfork stats`
  over a copy of the development data (240 chats, 1 228 messages, a 131 MB
  `data.db`): exit 0, the copy deleted after. **Not run**: the TUI (it needs a real
  terminal) and the pod-shape install under `--cap-drop CHOWN` (no Docker daemon on
  this machine; the script unchanged, its 27 scenarios green in the job).
- **Two false alarms of the checker's own making**, for the next release: the names
  in `sha256sums.txt` carry a `./` prefix, and the notes end in the footer above —
  a comparison that ignores either reports every asset mismatched and the notes
  different. Neither was a defect in the draft.
- **Published, and the numbers of it.** The owner published at 13:47:40Z on
  2026-09-26 (immutable); `crates-io.yml` 13:47:41Z → 13:50:19Z, `mindfork 0.11.2`
  on the registry at 13:50:14Z (4 054 784 bytes, the default version); `Site`
  started by itself one second after `crates.io` completed and deployed at
  13:50:54Z — **3 min 14 s after the publication** (0.11.1: 3 min 25 s; 0.11.0:
  3 min 37 s). The hold on the merge had shown as before: "Is this version out?"
  green, the deploy skipped. From outside: the post answers 200, the home page's
  structured data says `"softwareVersion": "0.11.2"`, `/llms.txt` lists the post,
  and `releases/latest` — the README's install line — resolves to `v0.11.2`.

### Release 0.12.0 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md) (on the
  session's assigned branch, `claude/affectionate-mccarthy-gus3mq`, in the place
  of a `chore/release-0.12.0`): bumped `Cargo.toml` `0.11.2 → 0.12.0` (+
  `Cargo.lock`, one line), `site/zola.toml` `app_version`, `CHANGELOG.md` —
  `[Unreleased]` → `[0.12.0] — 2026-09-28` under a lead paragraph, a fresh empty
  `[Unreleased]` opened, comparison links updated; the closed-tracks index of
  `docs/roadmap.md` names the release on the colour-modes track. The `v0.12.0` tag
  is applied by the user after the merge. Gates green, on Linux this time: **3600
  passed, 195 `#[ignore]`** — CLAUDE.md's 3602/202 is the Windows count of PR 640,
  and the gap is the platform-gated tests (the seven Windows-only `#[ignore]`
  smokes are exactly the ignored difference) — `clippy -D warnings`, `fmt`, every
  Python step of the Lints job by exit code, and `release_guard.py --tag v0.12.0`
  accepting the tag — its notes the `[0.12.0]` section (the `notes.md` it writes
  into the working tree is untracked and was removed, not committed).
- **A MINOR, by the letter of §6 and as the owner asked** ("release 0.12"). Since
  `v0.11.2`: the colour-modes track — three stages, PRs 634–636, its plan moved to
  history in 637 — the input box's height as a setting (633), the typed settings
  gate (638), `Ctrl+←/→` at punctuation (640), and the pod probe's shell findings
  (639, no user-visible effect). The first MINOR since 0.11.0; 0.11.2 had shipped a
  track under a PATCH, and the entry above says why.
- **The `Data` rubric is filled, and no schema constant moved.**
  `config::SCHEMA_VERSION` stays 3 (`git diff 39fa402..HEAD -- src` reaches it
  only from tests); `interface.theme_mode` and `interface.full_theme` are additive
  under `#[serde(default)]` — the F12 "no bump" case of
  [release-engineering.md](../history/release-engineering.md) — and 0.11.2 ignores
  them (no `deny_unknown_fields`). Worth spelling out because of what 0.11.2 does
  with a *value* it does not know — the defect PR 638 fixed resets the file to the
  defaults: neither field is one 0.11.2 reads, and `interface.theme` keeps its
  three values (a user theme's name lives in `full_theme`), so a downgrade reads
  the file as before. The `themes/` folder is created empty and packed into a
  backup.
- **The release post** leads with what changes what a user sees — the three modes
  in a table, the contrast floors with the count of colours that moved (three in
  `dark`, seven in `light`, theme-modes.md §3.1), the probe's 3 600 cells (§8) and
  the one-line Solarized theme (§10.7) — then the typed gate with its 289-of-289
  measurement (settings-typed-parse.md), then the smaller things and the data.
  `llms.txt` regenerated from its front matter; the site checked and built with the
  pinned Zola 0.23.6 after `site_sync_assets.py` — the post renders at
  `blog/mindfork-0-12-0/`, the home page's structured data says `0.12.0`.
  `site.yml` holds the deploy until the release is public, as for 0.11.x.
- **The gates needed ALSA first.** The session's Linux container had no
  `libasound2-dev`, and `alsa-sys` — the `/tts` playback — fails its build script
  without it, before a single test runs; it is the package CI's test job installs
  and the one `docs/install.md` names for a source build. Installed, and the gates
  run after it.

### Release 0.13.0 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.13.0`: bumped `Cargo.toml` `0.12.0 → 0.13.0` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.13.0] — 2026-09-30` under a lead paragraph, a fresh empty `[Unreleased]`
  opened, comparison links updated; the closed-tracks index of `docs/roadmap.md`
  dates the OpenRouter track. The `v0.13.0` tag is applied by the user after the
  merge. Gates green, on Windows: **3751 passed, 236 `#[ignore]`**, `clippy -D
  warnings`, `fmt`, every Python gate of the Lints job by exit code, and
  `release_guard.py --tag v0.13.0` accepting the tag — its notes the `[0.13.0]`
  section, 106 lines (the `notes.md` it writes into the working tree is untracked
  and was removed, not committed).
- **A MINOR: a track shipped, whole.** Since `v0.12.0`: the OpenRouter mode — the
  research (PR 644) and its four stages, chat and impersonation (645), embeddings
  (646), speech (647) and video (649) — and the site's header naming crates.io
  (643, live since its merge). The owner's decision of 2026-09-29 was that every
  stage ships in one release, so stage 3's and stage 4's values needed no schema
  step of their own.
- **The `Data` rubric is filled, and the schema constant moved**:
  `config::SCHEMA_VERSION` 3 → 4, a step that rewrites nothing and stamps the
  version (the research's fork F3). It exists for the way back, not the way
  forward: `openrouter` is a value of four mode rows that no older version
  knows. Unstamped, 0.12.0 would refuse such a file on the value it cannot read,
  and 0.11.2 and earlier would reset the settings in silence, stored keys
  included; stamped, every older version that has the downgrade guard refuses
  with "created by a newer version" before it reads a value, whether or not the
  mode was ever chosen. The backup taken before the migration is the downgrade
  path, as for every schema step. `video.provider` and the gateway's sections
  are additive.
- **The site's texts went out ahead of the release.** PR 648 — the home page,
  three articles and the one-sentence description, which now names the gateway —
  was stacked on the track and was meant to reach `main` with the version bump:
  `site.yml` holds a deploy only while `Cargo.toml` names an unpublished version,
  and 0.12.0 is published. This branch was built on 648's for that, so that the
  texts and the bump would be one merge. 648 was merged with the stack instead
  (2026-09-29, 23:04 UTC), and the site deployed 72 seconds later: until the
  publication mindfork.io describes a mode the published version does not have,
  over structured data that says `0.12.0`. Nothing was taken back — a revert is a
  second deploy, for a gap the release closes. What the gate still holds is the
  post and `app_version`.
- **What had said "do not merge" was a paragraph.** It stood at the top of 648's
  description and of this pull request's, and in three reports; the pull request
  itself was open, green and mergeable, in a row of five that were to be merged.
  A pull request that must wait is a **draft** — the one state the merge button
  reads ([lessons.md](../lessons.md) §1).
- **Opened as a draft, and `main` merged in before it was made ready.** Against
  `main` the diff was the whole track until the stack landed. After, the branch
  and `main` had two merge bases — stage 4's tip and the site branch's, neither
  the other's ancestor — and the diff GitHub showed was still the track's 125
  files. With `main` merged into the branch the base is `main`'s tip and the
  diff is the release alone: ten files.
- **The release post** has one subject and says what it costs not to have it:
  what `external` pointed at the gateway made a user retype, and what it could
  never do (speech). Then the list's rows, the key checked before the first
  message, the three slots on the same key — with the two things a user has to
  know about video through a gateway, that the whole video is charged and that
  an answer without the video read is refused — where a request goes, the four
  fixes that are every setup's, and the data. `llms.txt` regenerated from its
  front matter; the site checked and built with the pinned Zola 0.23.6 after
  `site_sync_assets.py` — 29 pages, the post at `blog/mindfork-0-13-0/`, the home
  page's structured data says `0.13.0`. `site.yml` holds the deploy until the
  release is public.
- **Looked at before the release: the research's three adjacent findings**
  ([openrouter-mode.md](../research/openrouter-mode.md) §9, §15). Two were
  defects the track had fixed on its way; the third, the video's *Input
  resolution* doing nothing on the default model, was measured again in every
  spelling and is the provider's. Nothing was owed to the release.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.13.0` sat
  on the merge commit `a7d05357`, which was `origin/main`; `release.yml` was green in
  all six jobs and left a draft that was not a prerelease, with eight assets. Its
  notes were the CHANGELOG's `[0.13.0]` section (106 lines) plus the standard footer.
  All seven lines of `sha256sums.txt` equalled GitHub's own digest per asset, and the
  four files downloaded hashed to the same. `install.sh` was byte for byte 0.12.0's
  (`d0c4a156…`), and carries four attestations by now — one per release it shipped
  in unchanged; the job's install step said `passed=27 failed=0` and `installed:
  mindfork 0.13.0 (expected: mindfork 0.13.0)`. `gh attestation verify` passed for
  both archives and the script — eight subjects, `release.yml`, `refs/tags/v0.13.0`.
  Its control arm has to be a file the release never made, which exits 1:
  `sha256sums.txt`, tried first, is one of the eight subjects and verifies.
- **The Windows binary, without a terminal**: `mindfork 0.13.0`; a bare launch with
  no console refuses with exit 2; no name of a C runtime library in the executable;
  `stats` on the archive's own root says there is no data, and the 43 files of the
  unpacked archive are the same 43 after.
- **The schema step, on the released binary.** A release that moves
  `SCHEMA_VERSION` is checked on a file of the version before, and the repository
  has one: `settings_v3.json`, the fixture — `external` pointed at
  `openrouter.ai`, the setup the mode was built for. In a temporary root, the
  binary driven in a hidden console by `tools/console_probe.py` taken as a module:
  it started, the settings showed the mode still `external` with its address and
  its model, and it exited with 0. Read back: the file is version 4; **every value
  it held is kept**; one `pre-migrate-*.zip`, of three files, holds it as version
  3; the log names the step; the key is in neither the log nor the file. 13 checks.
  Only what writes migrates — the interface, `import`, `setup --set`, `sandbox
  setup --enable-python` — so `stats`, which the earlier releases' checks ran, could
  not have shown it.
- **The released interface, through the gateway**: `console_probe.py --exe` on the
  archive's binary, `--scenario gateway` — a chat turn, an indexed file, a message
  read aloud, the settings of the assistant, of speech and of video, and the four
  lists behind their rows: the catalogue, the speech models, a model's voices, the
  models that take video. 41 checks, about a cent.
- **The Linux archive, installed by the draft's own script, offline** (`--from`): in
  a bare `ubuntu:24.04` as root — `sha256 ok`, unpacked, exit 3 for the missing
  `libasound`, which is the pass there; the same without `CAP_CHOWN`, a rented pod's
  shape — no complaint about ownership; and in an image that has the library, as an
  unprivileged user — installed, `mindfork 0.13.0`, exit 2 for a launch with no
  terminal and for a bare `setup`, `stats` 0.
- **Not run**: the Windows installer and the three Linux packages, of which only the
  digests were compared; 0.12.0's refusal of a file this version has written, which
  needs 0.12.0's binary; the interface on real data, which is the owner's.
- **Published, and the numbers of it.** The owner published at 23:52:37Z on
  2026-09-29 (immutable); `crates-io.yml` 23:52:39Z → 23:55:21Z, `mindfork 0.13.0`
  on the registry at 23:55:17Z (4 283 055 bytes, the default version, its
  description naming the gateway); `Site` started by itself three seconds after
  `crates.io` completed and deployed at 23:56:30Z — **3 min 53 s after the
  publication**, to the second what 0.12.0 took (0.11.2: 3 min 14 s). The hold on
  the merge had shown as before: "Is this version out?" green, the deploy skipped.
  From outside: the post answers 200 and is whole, the home page's structured data
  says `"softwareVersion": "0.13.0"`, the blog's index opens with the post,
  `/llms.txt`, the feed and the sitemap list it, the install page names no other
  version, and `releases/latest` resolves to `v0.13.0`. The README's install line,
  run as written in a container as an unprivileged user without `CAP_CHOWN`:
  `mindfork v0.13.0`, `sha256 ok`, unpacked, `mindfork 0.13.0`.
- **What the early merge cost, measured.** The site's texts were live from
  23:05:19Z; the release that has the mode, from 23:52:37Z. For **47 minutes** the
  site described a mode nobody could download, and for 51 its structured data said
  0.12.0 beside it.

### Release 0.14.0 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.14.0`: bumped `Cargo.toml` `0.13.0 → 0.14.0` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.14.0] — 2026-10-02` under a lead paragraph, a fresh empty `[Unreleased]`
  opened, comparison links updated; the closed-tracks index of `docs/roadmap.md`
  gains the two tracks the release ships. The `v0.14.0` tag is applied by the
  user after the merge. Gates green, on Windows: **3856 passed, 253
  `#[ignore]`**, `clippy -D warnings`, `fmt`, every Python gate of the Lints job
  by exit code, and `release_guard.py --tag v0.14.0` accepting the tag — its
  notes the `[0.14.0]` section, 123 lines (the `notes.md` it writes into the
  working tree is untracked and was removed, not committed).
- **Asked for as 0.13.1, released as 0.14.0.** The request was a PATCH. Since
  `v0.13.0`: the small-windows track (PRs 654–656, its leftovers 657–658), the
  effort tiers (663–665) with the fixes found beside them (666–668), three
  dependency bumps (660–662) and a README badge (659). `[Unreleased]` held four
  items under *Added*, which is a MINOR by the letter of §6 — said before the
  PR was written, with 0.11.2 named as the precedent for a track under a PATCH
  — and the owner chose 0.14.0 once it was clear the release would also move
  two schema constants.
- **The `Data` rubric was empty, and that was the finding.** Filling it means
  asking of every item what it wrote to disk, and `max` — a new value of the
  reasoning effort — is written into `settings.json`, a profile's defaults and
  every chat file, beside each reply made under it. It had been merged with no
  schema step. What 0.13.0 does with such files was **measured on the 0.13.0
  binary**, built from the tag for the purpose: the settings and the profiles
  are each a refusal naming an unknown variant, and a chat holding the value is
  skipped — the application starts and the chat is not in its list. The owner
  was given three ways out and chose the steps: `SETTINGS_SCHEMA` and
  `CHAT_SCHEMA` 4 → 5, in a pull request of its own that this one is stacked on
  ([the storage journal](storage.md), PR 669). This branch was cut from that
  one's head, so the release reaches `main` only with the stamps.
- **What the release's own step should be from now on.** The check that found
  it was not in the checklist: for each new value of a stored type in
  `[Unreleased]`, the **previous** release's binary run on a file that holds
  it. A test of the current build cannot see this — today's reader reads
  today's value — and the three kinds of file fail differently, one of them in
  silence ([lessons.md](../lessons.md) §8). Building the previous tag into a
  target directory of its own took 1 min 45 s.
- **Opened as a draft**, stacked on the fix: against `main` its diff is the fix
  and the release until 669 is merged, and a pull request that must wait is a
  draft ([lessons.md](../lessons.md) §1, learned on 0.13.0). The fix branch
  holds all of `main`, so after 669's merge the two have one merge base and the
  diff is the release alone.
- **The release post** has the two subjects in the order a user meets them: the
  window — what was drawn at 57×5, the ladder, the notice with its two sizes,
  then the list of what a narrow window used to cut — and the effort: five sets
  across ten OpenAI models, the nearest value, `max`, Grok's own list with the
  measured 0.7–0.8 s against three or four; then the models that answer again,
  and the data. Every figure in it is the CHANGELOG's, the spec's or a research
  document's. `llms.txt` regenerated from its front matter; the site checked and
  built with the pinned Zola 0.23.6 after `site_sync_assets.py` — 27 pages and
  two sections, the post at `blog/mindfork-0-14-0/`, the home page's structured data says
  `0.14.0`. `site.yml` holds the deploy until the release is public.
- **Owed to the draft** (§6 step 5): this release moves a schema, so the
  released binary is run on files of the version before — the two golden
  fixtures the fix added, `settings_v4.json` and `chat_v4_effort_xhigh.json`.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.14.0` sat on
  the merge commit `e67d31b3`, which was `origin/main`; `release.yml` was green in all
  six jobs (15 min 28 s) and left a draft that was not a prerelease, with eight assets
  under the names 0.13.0's had. Its notes were the CHANGELOG's `[0.14.0]` section (123
  lines) plus the standard footer. All seven lines of `sha256sums.txt` equalled GitHub's
  own digest per asset, and the eight files downloaded hashed to the same. `install.sh`
  was byte for byte the tag's and 0.13.0's (`d0c4a156…`), and carries five attestations
  by now; the job's install step said `passed=27 failed=0` and `installed: mindfork
  0.14.0 (expected: mindfork 0.14.0)` — in the *Publish the release* job, read through
  the API with `--allow-escape-sequences`, without which the log comes back empty.
  `gh attestation verify` passed for both archives, the installer and the script — eight
  subjects, `release.yml`, `refs/tags/v0.14.0` — and a scratch file the release never
  made exits 1.
- **The Windows binary, without a terminal** — 18 checks: `mindfork 0.14.0`; a launch
  with no console refuses with exit 2; no name of a C runtime library in the executable;
  `stats` on the archive's own root says there is no data, and the 43 files of the
  unpacked archive are the same 43 after; pointed at the dev data root it prints the 20
  lines the dev build prints, and the root's names, sizes and times are untouched.
- **The schema step, on the released binary** — the check this release owed. The same 34
  checks the fix ran on its branch's build, with the archive's `mindfork.exe` in its
  place and the 0.13.0 binary built from its tag beside it. The released binary starts
  on the two golden files of the version before: `settings.json` at 5, the chat at 5,
  the efforts and the mode where they were, one `pre-migrate-*.zip` holding both at 4,
  the log naming the step; a second start migrates nothing. With `max` then chosen in
  all three files, 0.13.0 on that root: *"Data (settings.json) was created by a newer
  version of mindfork (schema 5, supported 4)"*, exit 1, nothing changed. The v5 chat
  alone in a root 0.13.0 wrote: refused, naming the chat file. And the control — the same
  chat restamped 4 — is still missing from 0.13.0's list.
- **The same step on Linux**, which the earlier releases' checks had no road to: the
  released Linux binary in the image that has `libasound`, the fixtures mounted
  read-only. `stats` leaves the files at 4; `setup --set` — a writer — stamps both at 5,
  keeps every effort and the mode, makes one backup, names the step twice in the log;
  a second write makes no second backup.
- **The released interface**: `console_probe.py --exe` on the archive's binary —
  `small-window` (83 checks: the notice, the ladder, the footers, the titles, no cursor
  under the help), `first-frame` (8) and `gateway`, through the real OpenRouter (41,
  about a cent).
- **The Linux archive, installed by the draft's own script, offline** (`--from`): in a
  bare `ubuntu:24.04` as root — `sha256 ok`, unpacked, exit 3 for the missing
  `libasound`, which is the pass there; the same without `CAP_CHOWN` — no complaint
  about ownership; and in the image that has the library, as an unprivileged user —
  installed, `mindfork 0.14.0`, exit 2 for a launch with no terminal and for a bare
  `setup`, `stats` 0.
- **What stopped the check for a while was the owner's own window.** The first run of
  the 34 came back 9 of 34: every start exited with 2, and the screen the probe read said
  *mindfork is already running on this computer*. The dev build was open in a terminal
  (it had been started while the release workflow built, and had migrated the dev data
  root on the way — its own `pre-migrate` backup is the trace). The single-instance lock
  is the machine's, so every check that starts the interface or a writer waits for that
  window to close; `mindfork demo` scenarios and everything in a container do not. A
  process list read before the first such check would have asked the question sooner.
- **Not run**: the Windows installer and the three Linux packages, of which the digests
  and the installer's attestation were compared; a version older than 0.13.0 on the
  stamped data; `cargo install mindfork`; the interface on real data, which is the
  owner's.
- **Published, and the numbers of it.** The owner published at 21:27:06Z on 2026-10-01
  (immutable) — 00:27 on the 2nd where the CHANGELOG's date is written; `crates-io.yml`
  21:27:08Z → 21:30:02Z, `mindfork 0.14.0` on the registry at 21:29:55Z (4 374 542
  bytes, the default version); `Site` started by itself two seconds after `crates.io`
  completed and deployed at 21:30:38Z — **3 min 32 s after the publication** (0.13.0:
  3 min 53 s). The hold on the merge had shown as before: "Is this version out?" green,
  the build and the deploy skipped, and for the 26 minutes between the merge and the
  publication the post answered 404 under a home page that said 0.13.0. From outside:
  the post answers 200 and is whole, the home page's structured data says
  `"softwareVersion": "0.14.0"`, the blog's index opens with the post, `/llms.txt`, the
  feed and the sitemap list it, the install page names no other version, and
  `releases/latest` resolves to `v0.14.0`. The README's install line, run as written in
  a container as an unprivileged user without `CAP_CHOWN`: `mindfork v0.14.0`, `sha256
  ok`, unpacked, `mindfork 0.14.0`.

### Release 0.14.1 (prepared)

- **A release PR** per the checklist in [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.14.1`: bumped `Cargo.toml` `0.14.0 → 0.14.1` (+ `Cargo.lock`,
  one line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.14.1] — 2026-10-02` under a lead paragraph, a fresh empty `[Unreleased]`
  opened, comparison links updated — and the version in CLAUDE.md's status
  heading. The `v0.14.1` tag is applied by the user after the merge. Gates green,
  on Windows: **3880 passed, 256 `#[ignore]`**, `clippy -D warnings`, `fmt`, every Python gate of the
  Lints job by exit code, and `release_guard.py --tag v0.14.1` accepting the tag —
  its notes the `[0.14.1]` section, 40 lines (the `notes.md` it writes into the
  working tree is untracked and was removed, not committed).
- **A PATCH by the letter of §6.** Since `v0.14.0`: a managed server's failures
  said for what they are (PR 673), what `cuda-12` costs on a B200 (674, docs),
  the CUDA kernel cache kept with the data (675) and OpenMP on a bare image
  (676), plus the release checklist's previous-binary step (671–672, docs).
  `[Unreleased]` held one item under *Changed* and five under *Fixed*, none
  under *Added*. Every one of them came out of the owner's two B200 pods
  ([cloud-provisioning.md](../research/cloud-provisioning.md) §7, the fourth
  and fifth runs) or the Docker imitation of one.
- **Why a release now**: the README's line is the road to a pod, and on a B200
  it ended with neither server working and a status that blamed the model. The
  OpenMP step reaches `releases/latest/download/install.sh` only with a
  published release — the reason 0.11.1 was cut.
- **No `Data` rubric, by measurement of what each item writes.** No schema
  constant and no stored type moved: `git diff v0.14.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty, so there is no new value for the previous
  binary to be run on. The one new thing on disk is `data/cuda-cache/`, which
  the NVIDIA driver writes: it is outside the backup's allow-list (`TOP_DIRS`),
  so a backup does not pack it and a restore does not clear it, as with
  `data/llama/`; and `v0.14.0`'s source never names it, so a downgrade leaves
  it unread.
- **The release post** follows the order the owner met it on the pod. First
  what the B200 said and what it meant — the PTX a driver can compile only from
  a CUDA no newer than itself, in one paragraph — and the four fixes. Then the
  minute back, with the fifth run's table (93 / 35 / 98 s, 134 MB), the bare
  image, and the data. Every figure is the CHANGELOG's or cloud-provisioning.md
  §7's. `llms.txt` regenerated from its front matter; the site checked and built
  with the pinned Zola 0.23.6 after `site_sync_assets.py` — 28 pages and two
  sections, the post at `blog/mindfork-0-14-1/`, the home page's structured
  data says `0.14.1`. `site.yml` holds the deploy until the release is public.
- **Owed to the draft** (§6 step 5). `install.sh` changes for the first time
  since 0.11.1, so its digest is no longer `d0c4a156…` and the job's install
  step should report ten more passes than 0.14.0's 27. The ten new scenarios
  stub `ldconfig`, `apt-get` and `sudo` on `PATH`, and `has_openmp` takes the
  first `ldconfig` it finds, so the runner's own `libgomp1` cannot answer for
  the stub. The release job's install of its own archive hands over
  `--version`, which installs no llama.cpp, so the OpenMP step does not run
  there. The draft's own archive and script on a bare `ubuntu:24.04` is the
  check the job cannot make. The Docker stand that measured PR 676 was deleted
  on 2026-10-02 and rebuilds in about six minutes.
- **The draft, checked before anyone else could see it** (§6 step 5). `v0.14.1`
  sat on the merge commit `a3eed89d`, which was `origin/main`; `release.yml` was
  green in all six jobs (16 min 12 s) and left a draft that was not a prerelease,
  with eight assets under the names 0.14.0's had. Its notes were the CHANGELOG's
  `[0.14.1]` section (40 lines) plus the standard footer. All seven lines of
  `sha256sums.txt` equalled GitHub's own digest per asset, and the eight files
  downloaded hashed to the same. `install.sh` was the tag's blob (`5d5bea88`)
  and its digest is new, `b7da088b…`. `gh attestation verify` passed for both
  archives, the installer, the script and the `.deb` — one attestation each,
  `refs/tags/v0.14.1` — and a scratch file the release never made exits 1.
- **The job's install step said `passed=38 failed=0`**, not the 37 this entry
  predicted: the OpenMP block is ten scenarios and **eleven** checks, and all
  eleven passed on the runner under `sudo`, where the system's own `libgomp1`
  is present. The CAP_CHOWN arm ran, its control firing, and `installed:
  mindfork 0.14.1 (expected: mindfork 0.14.1)`.
- **The Windows binary, without a terminal**: `mindfork 0.14.1`; a launch with
  no console refuses with exit 2; no name of a C runtime library in the
  executable; `stats` on the archive's own root says there is no data, and the
  43 files of the unpacked archive are the same 43 after. No process named
  `mindfork` was running when the checks started
  ([lessons.md](../lessons.md) §6).
- **The check the job cannot make: the draft's archive and script on a bare
  `ubuntu:24.04`**, offline for the app (`--from`), the image with `curl` and CA
  certificates added and no `libgomp1` (`ldconfig -p` counted 0).
  - Root without `CAP_CHOWN`, handing over `llama setup --backend cpu`: `sha256
    ok`, unpacked, `libasound.so.2 is missing … installed`, **`libgomp.so.1 is
    missing (llama.cpp needs it, a bare image does not carry it) — installing` /
    `installed`**, linked, then llama.cpp `b11335` installed with `version: 0.5.0-dev
    (build 11335, …)`, exit 0; the binary owned `0:0`, the marker `v0.14.1`.
  - The control, `--no-deps` on an image that has ALSA: the script printed `sudo
    apt-get install -y libgomp1` and went on; `llama setup` refused with
    *llama-server cannot start: this system has no libgomp.so.1 … The download
    is kept*, exit 1, `.tmp-cpu-b11335` left in place. After `apt-get install
    libgomp1` the same command said *…is already downloaded* and installed the
    build.
- **Not run**: the TUI on real data, which is the owner's; the Windows installer
  and the `.rpm` and Arch packages, of which the digests were compared; a
  managed server with a model on a GPU — the Docker stand with the 4090 was
  deleted before this release, and the three live runs that cover it are the
  pull requests' own.
- **Published, and the numbers of it.** The owner published at 03:30:37Z on
  2026-10-02 (immutable); `crates-io.yml` 03:30:39Z → 03:33:20Z, `mindfork
  0.14.1` on the registry at 03:33:14Z (4 393 308 bytes, the default version);
  `Site` started by itself two seconds after `crates.io` completed and deployed
  at 03:33:57Z — **3 min 20 s after the publication** (0.14.0: 3 min 32 s). The
  hold on the merge had shown as before: "Is this version out?" green, the
  build and the deploy skipped, for the 27 minutes between the merge and the
  publication. From outside: the post answers 200 with its table and four
  sections, the home page's and the install page's structured data say
  `"softwareVersion": "0.14.1"`, the blog's index, `/llms.txt`, the feed and the
  sitemap list the post, and `releases/latest` resolves to `v0.14.1`, its
  `install.sh` hashing to the draft's `b7da088b…`.
- **The README's install line, as published, on a bare image.** Root without
  `CAP_CHOWN` in `ubuntu:24.04` with `curl` added, `curl … | sh -s -- --dir
  /workspace/mindfork -- llama setup --backend cpu`: `mindfork v0.14.1`,
  downloaded, `sha256 ok`, unpacked, ALSA and OpenMP each *missing … installed*,
  linked, `mindfork 0.14.1`, llama.cpp `b11335` installed with its version, exit
  0; the same line again said `already installed`. On 0.14.0 such an image got a
  build that could not start, the loader's error printed as its version (the
  control arm of PR 676).

### Post-M9: the animated demo — stage 1 (a reel played through the runtime, GIF and WebP) (done)

- **Why** (branch `feat/demo-reel`, design [demo-reel.md](../research/demo-reel.md)):
  the README and the site showed only stills, and the owner ruled out a recording
  made by hand — the application changes every few days, and a recording
  is stale within a week. The demo-screenshots plan had left this as its optional
  stage 4 ("replaying the scripted stream frame by frame"), and the public-release
  audit as "a demo recording".
- **The director** (`app/runtime/demo_reel.rs`, test-gated like every capture):
  it holds what `run_loop` holds — the chat screen, the screen in front, the
  back-stack, the help overlay, a command channel — and plays the orchestrator's
  part. Keys go through `process_input_batch`; what the interface then asks for
  is asserted (`Enter` must send the typed question, `Ctrl+T` must store the
  fold, `F3` must request the self-model); the answer is the events the
  orchestrator emits for such a turn, through `apply_event`; every beat is a frame
  from `present` on one persistent `TestBackend`, kept with a duration on a
  virtual clock. Identical consecutive frames merge. The scenario is the showcase
  chat's own last exchange — the question typed, the thoughts and the `note_save`
  card, the table and the flowchart streaming in, the fold, `F3` — so it needed no
  new fixture.
- **The wall clock, checked before the code**: on a turn's path the only clocks
  are the indexing and impersonation banners' spinners and the spellcheck
  debounce, none of which the reel runs; the feed draws no message times. The
  determinism test held on the first run.
- **The renderer** (`tools/demo_reel.py`) reuses `screenshots.py`'s faces and
  cell drawing — the raster path split into `metrics` and `draw_row`, the ten
  committed PNGs re-rendered byte-identical after the split. Each distinct row is
  drawn once and pasted wherever it recurs (17 s for the whole reel); the GIF
  gets one palette quantized from a sample of frames and no dithering, so nothing
  flickers; the cursor is a bar where the frame placed it.
- **Measured** on the first reel: 134 frames, 21 s, 1122×966. GIF **1 137 KB**;
  lossless WebP **1 344 KB** at Pillow's default effort — larger than the GIF —
  and **955 KB** at `method=6` with `minimize_size`, 5.5 s to encode; lossy WebP
  at quality 90 was 1 756 KB — larger than lossless — and at 80, 529 KB. The site
  gets the lossless one: pixel-exact text, already below the GIF; lossy at 80 is
  the lever if size ever matters more than exactness (its artefacts not looked at).
- **Found on the way**: the folded thoughts pill reads "thinking · 1 lines" for
  a one-line block — left to a task of its own (it is an interface fix, not
  this track's).
- **The owner's review of the first GIF** (2026-10-03): the self-model too
  brief, the typing a machine's — a character every 40 ms. The self-model now
  holds 7 s, the longest frame by test; the question is typed by a `Hand`, a
  fixed-seed generator giving bursts of one to three characters a frame, a beat
  between words, now and then a pause, a longer one after a mark (its space typed
  with it). The first cut of that rhythm ran 7.2 s of typing and a 27 s reel;
  trimmed to 5.8 s and **25.5 s, 92 frames — GIF 1 090 KB, WebP 946 KB**, smaller
  than the first reel for its fewer frames.
- **Tests**: 3888 unit tests green (+8: determinism, the grid covered in every
  frame, each beat's content on screen, the cursor, the reel's length and frame
  delays, the typing's rhythm, the self-model's hold, the piece splitter), 257 `#[ignore]` (+1, the regenerator
  `dump_demo_reel`). No live run: nothing here reaches an engine — the reel
  replaces one by design.
- **Stage 2** publishes it: rendered in CI at release time, served by
  mindfork.io, embedded in the README by absolute URL.

### Post-M9: the animated demo — stage 2 (drawn by the release, played by the site) (done)

- **What** (branch `feat/demo-reel-publish`, [demo-reel.md §3.6](../research/demo-reel.md)):
  the reel stage 1 made is now drawn by every release from the tag's own interface
  and played on mindfork.io. `release.yml` gained a `demo-reel` job: the
  regenerator (both looks now — `LOOKS`, dark and light, since the site follows the
  visitor's theme) and `tools/demo_reel.py`, whose four files
  (`mindfork-demo-{dark,light}-en.{gif,webp}`) the release job copies among the
  assets **before** the checksums and the attestation.
- **Not a gate, on purpose.** `continue-on-error` on the job, and the release job's
  condition names every other job's result and not this one's — spelled out rather
  than left to how a tolerated failure reads in `needs`. A failure leaves a warning
  and a release without the files; the reel's own tests already run on every pull
  request, so what can fail here is the drawing.
- **The same faces on every machine.** `demo_reel.py` writes JetBrains Mono back out
  as TTF from the site's woff2 faces into `target/reel/fonts/` (timestamps not
  recalculated, so the files are reproducible), instead of probing the system —
  lessons §1's recipe, made the default. The fallbacks were measured in an
  `ubuntu:22.04` container: DejaVu covers six of the seven glyphs JetBrains Mono
  lacks (`✦ ⚒ ⟳ ∝ ₖ ᵥ`), not the fullwidth `＋` of the self-model's "add goal";
  WenQuanYi Micro Hei (5 MB) covers it where Noto CJK would cost sixty, so it joined
  `screenshots.py`'s `FALLBACKS`. Both looks drew in 24 s there, exit 0, the frames
  eyeballed.
- **Pinned Python**: `tools/media-requirements.txt`, Pillow 12.3.0, fontTools 4.63.0,
  Brotli 1.2.0, installed `--require-hashes` — only the CPython 3.10–3.13 wheels for
  x86_64 Linux and Windows are named. Moved by hand; Dependabot does not watch it.
- **Checked before CI could**: `actionlint` (with its shellcheck) clean on both
  workflows; the release-selection query run against the real API — empty today,
  and `v0.14.1` for its control, a query for `install.sh`.
- **The site half** is the website journal's entry of the same day.
- **Tests**: 3889 unit tests green (+1: every look plays on its own canvas, under
  the file name the release and the site look for), 257 `#[ignore]`. No live run: no
  engine is involved; the workflows run for real on the next release, whose
  `demo-reel` job and site deploy are the stage's proof.

### Post-M9: the animated demo — stage 3 (the Russian reel) (done)

- **What** (branch `feat/demo-reel-ru`, [demo-reel.md §9](../research/demo-reel.md)):
  a Russian reel, published with the others as
  `mindfork-demo-dark-ru.{gif,webp}` — 82 frames, 24.1 s; GIF 1 056 KB, WebP
  923 KB. The interface's language alone would have been half of it: the showcase
  conversation is English, so the reel takes its showcase by its language.
- **The fixture**: `features/demo/ru.rs`, test-only — the English showcase with
  its words replaced, every id, timestamp, status and the tool call's shape kept,
  so the two reels tell one story; a test pins that, and that no `zip` stopped
  short and left an English text behind.
- **The trap the English fixture warns of, hit and fenced.** The flowchart is laid
  out by its labels' widths; the first Russian labels bent the middle leg into a
  jog, caught by looking at the rendered frame. The labels are now the English
  ones' lengths to the character (17/20/19/20), and a test walks the middle leg
  from its arrow up to the decision node in every look's last answer frame —
  red on the first draft's labels (checked), green on these.
- **Russian through and through**: each beat's needles in Russian, the
  interface's own words among them, and no frame with the English showcase's
  words or labels.
- **The source-language gate is real here**: the Russian texts sit in a
  `cyrillic-ok` block; without it, and without the file's doc comment naming
  `#[cfg(test)]` (which also flips the scanner into test mode), 48 lines are
  flagged. A first control run proved nothing — the scanner reads tracked files
  only, and the file was not yet added.
- **Tests**: 3892 unit tests green (+3: the Russian fixture is the English one in
  other words, the Russian reel is Russian through and through, the flowchart's
  legs are straight in every language), 257 `#[ignore]`. No live run: no engine.

### Post-M9: Scoop and the AUR — two package managers before winget (done)

- **Why** (branch `feat/package-managers`, [package-managers.md](../research/package-managers.md)):
  to lower the friction of a first try. winget waits for a
  signed installer and the signing for reputation; Scoop takes the portable zip
  and asks for no signature, and the AUR needs only the Arch package every
  release already builds.
- **Scoop — `vshylov/scoop-bucket`**, a repository of its own (a `bucket/` here
  would make `scoop bucket add` clone 46 MB), from `ScoopInstaller/BucketTemplate`
  (its CI and Excavator, both SHA-pinned upstream), topic `scoop-bucket`. The
  manifest installs the release's zip and writes `defaults.json` with
  `{"mode": "system"}` beside the binary: Scoop gives every version a directory of
  its own, and the portable default would strand the data in the old one on the
  first update. Checked on this machine's Scoop — install (hash, script, shim,
  shortcut), `mindfork stats` naming `%APPDATA%\mindfork-rs\data`, uninstall
  clean; `checkver.ps1 -Update` from a manifest set back to 0.14.0 found 0.14.1
  and its digest in `sha256sums.txt` by Scoop's built-in rule, which reads the
  release's `./name` lines as they are. Excavator dispatched once: green, nothing
  to bump. Two things the template did not say: a repository made from it got its
  default branch as `master` (renamed to `main`), and GitHub registered only its
  CI workflow — Excavator appeared after its file was touched by a push.
- **The AUR — `mindfork-rs-bin`**: `packaging/aur/PKGBUILD.in` repackages the
  release's own `.pkg.tar.zst`, so the layout is the one `packaging.yml` already
  tests. `tools/aur_package.py` renders it per release (version from the tag, a
  prerelease refused; the digest from `sha256sums.txt`, exactly one line or a
  refusal; `--self-test` in `ci.yml`'s lint). `packaging/aur/check.sh` builds it
  in `archlinux:base-devel` as an unprivileged user, lints it with `namcap`,
  installs it and requires `mindfork --version` to name the release, then writes
  `.SRCINFO` with makepkg. Measured on 0.14.1, three rounds: namcap's error
  wanted `hicolor-icon-theme` for the icons, and it called `gcc-libs` unneeded
  where `libgcc` is what the binary links (current Arch splits them); then the
  licence link into `/usr/share/doc` dangled, because the image's `NoExtract`
  drops the docs — a copy now; then green: namcap silent, `installed: mindfork
  0.14.1`.
- **`aur.yml`** runs on `release: published` (never a prerelease) and by
  dispatch with a tag: render, check, push with `AUR_SSH_PRIVATE_KEY` — or a
  notice and a green run without it. The AUR's Ed25519 host key, taken with
  `ssh-keyscan`, matched the fingerprint the AUR publishes on its home page and
  is pinned. `packaging.yml` runs the same check on packaging pull requests,
  against the latest release.
- **Left to the owner**, since the agent creates no accounts and handles no keys:
  the AUR account, a key for CI, the secret, and the first dispatch (§4 there).
- **Then blocked (2026-10-04).** The AUR has closed new-account registration — its
  page answers `503`, "temporarily closed" during a wave of automated sign-ups, no
  queue; the owner reports it reopens only now and then, for a couple of weeks. So
  the package stays built and checked by every release and stops at the push, and
  the AUR lines came back out of install.md, the README, the site and the
  CHANGELOG — a `yay -S` answering "target not found" would be the very first
  thing an Arch user tried. Measured on the way: `pacman -U <release URL>` is no
  substitute — pacman fetches a `.sig` beside the URL, the unsigned release has
  none, and the `404` aborts the install; downloading the file first works, as
  install.md already says.
- **Checks**: `actionlint` clean on `aur.yml` and `packaging.yml` (its one finding
  in `ci.yml` is on `main` already, an intended word split); `actions_pin_check`,
  link, Cyrillic and index gates clean; `site_llms_txt --check` still matches.
  No Rust changed — 3892 unit tests as before.
- **What the Sonar gate caught on the PR** (new-code security rating C → gate
  red): two `pythonsecurity:S8707` — `--sums` and `--out` reached `read_text`
  and `mkdir` unvalidated, the trap docs/lessons.md §1 records, met a fourth
  time. Fixed the way `screenshots.py` was: `confined()` resolves
  each path and refuses it unless `is_relative_to` the repository, the base both
  workflows' paths sit in, called in `write` right before the reads and writes.
  The base is a parameter so the self-test can confine to its temporary
  directory, and the self-test now proves the guard: `--out` beside the base,
  through `..` and in a directory sharing its prefix, and `--sums` outside it,
  are refused with nothing created. Mutants: no check — five failures; a
  `startswith` prefix in its place — two (the prefix case). With it, the two
  maintainability findings the gate let through: `@SHA256@` spelt three times
  (S1192, now `VERSION_MARK`/`SHA256_MARK`) and `self_test` at complexity 22
  (S3776, now four `_check_*` parts like `indexnow.py`'s). The snippet analyzer
  is clean on the result; the taint engine is measured by the PR analysis alone.

### Post-M9: the demo's `note_save` card is a call the real tool could answer (done)

**What.** Writing the Russian reel showed that the showcase's tool card was made
up: `note_save` called with `title` and `text` and answering `Note saved: "Hardware
budget".`, where the real tool takes one required `content` (and optional `tags`)
and answers `Note saved (id=…).` (spec §9.3, `features/tools/notes/save.rs`). The
card is in the README's hero still, in `mindfork demo` and in both reels, so every
place that shows the app at work showed a call the app cannot make.

**How.** The call is built from the tool's shape: `{"content": …}`, and a result
taken from the bundle's `tool.note_save.result.saved` with a fixed id — so the
card's text is the tool's own and cannot drift from it, in English and in Russian
(`features/demo/ru.rs` uses the same two helpers). The note is written the way a
model writes one about the user ("The user's GPU has 12 GB; …"), not as a
`Title: text` pair, which as `content: Hardware budget: …` read with two colons.
`provision` seeds that note with that id, so in `mindfork demo` the id the card
names is a note the demo profile holds.

**Tests.** `the_note_save_card_is_the_real_tools_shape` reads `NoteSave`'s own
schema: every argument is a parameter, every required parameter is there, and the
result is the bundle's string naming the seeded note — both languages. The
provisioning test checks the note is there once after two runs. The reel's tool
beat now looks for the note's words and the `(id=` of the result in each language,
and the Russian reel's ban on English words covers the new text.

**Screenshots.** The card is a row shorter (one argument, not two), so the hero
still scrolls by a row: `chat-{dark,light}-en` re-rendered from fresh dumps, the
other stills byte-identical. Looked at: the card reads `content: The user's GPU has
12 GB; Gemma 4 12B at Q5_K_M with a 16k context fits it.` over `Note saved
(id=6d665f64-656d-6f5f-6e6f-746500000001).`

**Tests:** +1 unit test — **3895 unit tests green, 257 `#[ignore]`**; fmt / clippy /
`cyrillic_scan.py` clean. No live run: demo fixture and its renders; no engine,
memory or tool behaviour changed.

### Post-M9: macOS stage 1a — what a Mac needs to run right (done)

**Why.** The macOS research ([docs/research/macos.md](../research/macos.md))
built and tested the app on GitHub's Apple Silicon runners: it compiles, the TUI
runs, llama.cpp runs with Metal — and 13 tests fail, the probe and a code audit
having found what a Mac lacks. The owner took every fork as recommended
(2026-10-04). Stage 1 is the code that needs no Mac; this half is everything but
the keys, which change how every OS reads them and come next (1b).

**What.** Each measured defect, fixed where it lives (details in macos.md §10):
`platform-uuid-v1`, a secret scheme keyed by the hardware UUID from
`gethostuuid` (fork F2 — not the Keychain, which ADR 0008 rejected and which
re-asks an ad-hoc-signed binary after every update); the single-instance lock
moved from the working directory into the per-user temporary directory; the
binary's directory resolved through a symlink on every unix; dot-files no longer
adopted as a chat's lost files (Finder's `.DS_Store`); the plain Apple Silicon
build of llama.cpp named `metal`; dyld's missing-library line read — measured on
a runner first, `dyld[2653]: Library not loaded: @rpath/libggml-base.0.dylib`,
then SIGABRT; and `macos-latest` in the CI test matrix with a clippy pass, so the
macOS-only code is compiled and linted somewhere (F3).

**Two tests were the tests' fault.** The backends listing assumed the host was
not a Mac (it lists the host's OS with an x86_64 fixture and looks for Linux's
`vulkan`); it names its OS now. The two supervisor monitor tests ran on a paused
clock against a real loopback socket: a paused clock jumps to the next timer
whenever nothing is ready, and on a slow M1 VM the connection had not completed
when it looked, so the 15 s readiness deadline passed in an instant —
`Disconnected`, 1 run in 3. They wait for the first verdict in real time and
pause after it.

**Not measurable here.** `gethostuuid` and the lock's path run only on a Mac;
`Tests (macos-latest)` on this pull request is their test, with
`each_os_stores_secrets_under_its_own_scheme` pinning that a Mac has a scheme.

**Tests:** +6 unit tests (two unix-only) — **3899 unit tests green on Windows,
257 `#[ignore]`**; fmt / clippy / `cyrillic_scan.py` clean. No live run: no
engine, memory or tool behaviour changed; the secret scheme's round trip is the
existing `entry_round_trip_on_local_scheme`, now exercised on macOS by CI.

### Post-M9: macOS stage 2 — the release, `install.sh` and a Homebrew tap (done)

**Why.** Stage 2 of the macOS track ([docs/research/macos.md](../research/macos.md)
§7, §12): with stage 1 merged the app runs right on a Mac, and the release still
built none. Fork F4 (the owner's choice) ships it unnotarized, through the
channels that do not quarantine: `curl … | sh`, a Homebrew formula and `cargo
install`.

**What.** `release.yml` builds on `macos-latest` with `MACOSX_DEPLOYMENT_TARGET`
11.0 and packs `mindfork-rs-vX.Y.Z-aarch64-macos.tar.gz` in the Linux layout,
checksummed and attested with the rest; the macOS build job runs the install
script's scenarios with the binary it built. `about.toml` lists the Apple
target, so the macOS-only crates' licences travel. `install.sh` installs the
Apple Silicon build on a Mac — the machine asked rather than the shell, so
Rosetta does not mislead it; `shasum` where there is no `sha256sum`; nothing of
ALSA, glibc or OpenMP; a link into `/usr/local/bin` or `/opt/homebrew/bin`; and
a note, not a silent `xattr`, when a `--from` archive carries a browser's
quarantine. Its scenarios run on both OSes, the platform choice through stubbed
`uname`/`sysctl`, and `packaging.yml` runs them on a Mac. The Homebrew tap is a
repository of its own, `vshylov/homebrew-tap`: a formula template, `bump.py`,
and a workflow that installs and tests a new formula before it pushes it.

**Rehearsed** before any release could: the archive packed as `release.yml`
packs it, installed by `install.sh` and by the formula from a local tap on a
macOS runner (macos.md §12 has the run). The user-facing documents — install.md,
the site's install page, the README — wait for the release that carries the
archive: a Mac user reading them before it would download a release with no
macOS build, and the 0.14.1 `install.sh` that refuses a Mac.

**Tests:** no Rust changed — 3902 unit tests, 257 `#[ignore]`, as before;
`install_test.sh` 41/41 on Linux, its macOS arms on the runner; shellcheck clean
at CI's severity. No live run: packaging only.

### Release 0.15.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.15.0`: `Cargo.toml` `0.14.1 → 0.15.0` (+ `Cargo.lock`, one
  line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.15.0] — 2026-10-05` under a lead paragraph, a fresh `[Unreleased]`, the
  comparison links; the closed-tracks index of `docs/roadmap.md` gains the
  animated demo, and the macOS item says what shipped and what is open; the
  release's post for mindfork.io. A MINOR by §6: `[Unreleased]` held four items
  under *Added* (macOS, the keys, Scoop, the animated demo).
- **The macOS install documents ride with it.** They were a draft of their own
  (PR 691), held back because before this release a Mac user following them
  would reach 0.14.1 — no macOS build, and an `install.sh` that refuses a Mac.
  This branch is cut from that one's head, so one merge brings both, and the
  site, which holds its deploy while `Cargo.toml` names an unpublished version,
  publishes them with the release.
- **The `Data` rubric is empty, and was asked.** Of what `[Unreleased]` writes
  to disk, one value is new: `platform-uuid-v1`, the macOS secret scheme, in an
  entry of `settings.json`'s `api_keys`. Its field is a free-form string, not an
  enum — ADR 0008 made it one so that an unfamiliar scheme reads as another
  machine's entry, kept and not decrypted (`foreign_entries_are_ignored_and_preserved`)
  — and only a Mac writes it, where 0.14.1 never ran. Nothing else in the
  release changes a stored type.
- **Rehearsed first, GO.** `release.yml` changed in this release (the macOS
  build job and its archive, PR 690), so the whole workflow was run on a
  prerelease tag, `v0.14.1-rc1`, on `main` before this PR was merged (run
  37249230121): every job green — the macOS build in 8 min 05 s beside Linux's
  8 min 51 s and Windows' 11 min 16 s, the demo in 4 min 20 s, the publication
  in 28 s. The draft prerelease carried fifteen assets, the new one
  `mindfork-rs-v0.14.1-rc1-aarch64-macos.tar.gz` (12.3 MB). Checked by hand: its
  digest is the one `sha256sums.txt` lists; it unpacks to the Linux layout
  (dictionaries, licences, documents); the binary is a `Mach-O 64-bit arm64
  executable`; and `THIRD-PARTY-NOTICES.md` now names the crates only a Mac links
  (objc2 and its family, coreaudio-rs). The install script's scenarios passed
  with each OS's real binary — 35/35 in the macOS build job, 43/43 in the
  release job on Linux, which then installed the release's own archive and got
  `mindfork 0.14.1` back. The animated demo's frames look as they should. The
  draft and the tag were deleted afterwards.
- **The draft, checked before anyone else could see it** (§6 step 5). The owner
  merged at 01:20:20Z on 2026-10-05 and set `v0.15.0` on the merge commit
  `226a2f2a`, which was `origin/main`; `release.yml` (run 37251086216) was green
  in all eight jobs in 13 min 48 s — Windows the longest at 12 min 32 s, macOS
  5 min 43 s, the demo 3 min 38 s — and left a draft that was not a prerelease,
  with fifteen assets: 0.14.1's eight, the macOS archive and the six animation
  files. Its notes were the CHANGELOG's `[0.15.0]` section under its lead
  paragraph, 58 lines. Every file downloaded hashed to the line
  `sha256sums.txt` gives it, fourteen of fourteen.
- **The job's install steps: `passed=35 failed=0` in the macOS build and
  `passed=43 failed=0` in the publication**, each with that system's real
  binary, as the rehearsal had them; the release job then installed its own
  archive and read `installed: mindfork 0.15.0 (expected: mindfork 0.15.0)`.
- **The Windows binary, in a console** — the fix this release names for
  Windows. The zip's `mindfork.exe` says `mindfork 0.15.0`; driven through
  `console_probe.py --scenario altgr`, `AltGr+8` typed `₽` into the input box
  and into the chat list's search, `Ctrl+Alt+A` typed nothing (the control),
  `Ctrl+K` still cleared the box, and the app exited 0
  ([lessons.md](../lessons.md) §6).
- **The macOS archive**: a `Mach-O 64-bit arm64 executable`, and its
  `THIRD-PARTY-NOTICES.md` names the crates only a Mac links (objc2 and its
  family, coreaudio-rs — twelve lines). Not run here, where there is no Mac:
  the build job's install step started it, and the tap's run below installs
  it as a user would.
- **Attestations**, checked after the publication: one each, `refs/tags/v0.15.0`,
  for the three archives and the installer; a scratch file the release never
  made exits 1. `install.sh` and **all six animation files carry two** — this
  tag's and the rehearsal's `v0.14.1-rc1`: the attestation is looked up by
  digest, so the rehearsal 28 minutes earlier, on other runners and under
  another version, drew the reel byte for byte the same. That is the
  determinism [demo-reel.md](../research/demo-reel.md) designed for (a virtual
  clock, no version in a frame), measured for the first time on two release
  runs.
- **Published, and the numbers of it.** The owner published at 01:39:16Z
  (immutable). `crates-io.yml` 01:39:18Z → 01:42:02Z, `mindfork 0.15.0` on the
  registry at 01:41:57Z (4 417 864 bytes); `Site` started by itself two seconds
  after `crates.io` completed and deployed at 01:42:36Z — **3 min 20 s after the
  publication**, as for 0.14.1. The hold on the merge had shown as before: "Is
  this version out?" green, the build and the deploy skipped, for the 19
  minutes between the merge and the publication. From outside: the post answers
  200; the home page's and the install page's structured data say
  `"softwareVersion": "0.15.0"`; the blog's index, `/llms.txt`, the feed and the
  sitemap list the post; the home page names both animations, and
  `/demo/mindfork-demo-dark-en.gif` answers 200 with the release asset's
  1 161 629 bytes (`max-age=86400`); the install page carries the Homebrew
  line; `releases/latest` resolves to `v0.15.0`, its `install.sh` hashing to
  the draft's `0b66b243…`.
- **The package managers.** The Homebrew tap was run by hand at the owner's
  request, a minute after the publication (`vshylov/homebrew-tap`, run
  37252291761, 54 s), instead of waiting up to six hours for its schedule: the
  script's own arms, the formula rendered for `v0.15.0` with the digest from
  `sha256sums.txt`, then `brew install` on the runner — `48 files, 29.3MB` in the
  Cellar — and `mindfork --version` equal to `mindfork 0.15.0` before the commit
  `mindfork 0.15.0` was pushed — the first install of the macOS build outside
  `release.yml`. `aur.yml` built and checked `mindfork-rs-bin` 0.15.0 and
  stopped at its notice — no `AUR_SSH_PRIVATE_KEY`, nothing pushed. Scoop's
  Excavator had last run 26 minutes before the publication, so when this was
  written the bucket still said `0.14.1`; it picks a release up on its next run,
  within about four hours.
- **The README's install line, as published, on a bare image** — `install.sh`
  was reworked for the Mac in this release (PR 690). Root without `CAP_CHOWN` in
  `ubuntu:24.04` with `curl` added and no `libgomp1` (`ldconfig -p` counted 0),
  `curl … | sh -s -- --dir /workspace/mindfork -- llama setup --backend cpu`:
  `mindfork v0.15.0`, downloaded, `sha256 ok`, unpacked, ALSA and OpenMP each
  *missing … installed*, linked, `mindfork 0.15.0`, then llama.cpp `b11401`
  installed with its version (`build 11401`), exit 0; the files owned `0:0`. The
  same line again ended `mindfork 0.15.0` and `Done.`
- **Not run**: anything on a Mac with a screen — that is stage 3
  ([macos.md](../research/macos.md) §6.2); the TUI on real data, which is the
  owner's; the Windows installer and the `.deb`, `.rpm` and Arch packages, of
  which the digests were compared; a managed server with a model on a GPU.

### Post-M9: the README leads with the self-model and plays the animation (done)

- **Why** (branch `docs/readme-animation`): the README led with the
  category — "a terminal AI chat written in Rust" — which a dozen projects
  share, showed a still, and asked a visitor to read through four install
  routes and a paragraph on OpenRouter before the first command. The new
  order is hook → animation → install → features, and the animation could be
  embedded only once a release carried it; 0.15.0 is the first.
- **The first line is the differentiator**: "a terminal AI chat with a memory
  and a self-model", then what it runs on. The premise blockquote, which said
  it best and sat below the lead, now opens *What it does*.
- **The animation is the dark GIF, from mindfork.io, in either theme.** The
  site's deploy keeps `/demo/` at the newest release that has a reel
  ([demo-reel.md](../research/demo-reel.md) §3.6), so the README follows each
  release without a commit. Dark only, because the owner's ruling on the
  README's stills holds here too: a terminal's picture shows the terminal, not
  the page around it (the entry *the README's screenshots are the dark ones*).
  A reader who asked for less motion gets the dark still through a `<source
  media="(prefers-reduced-motion: reduce)">` with an absolute URL — the form
  crates.io leaves alone, measured in that entry. Checked before the commit:
  GitHub's renderer (`gh api markdown`) keeps the `media` attribute and routes
  the GIF through its image proxy, which answers `200 image/gif` with all
  1 161 629 bytes.
- **Install is one line per system** — the `curl` line for Linux or a Mac,
  Homebrew, Scoop — then `mindfork demo`; the installer, the packages, crates.io
  and a source build are one paragraph under them. The four stills that were
  behind *More screens* gained the chat's, which the animation replaced at the
  top.
- **What went**: the OpenRouter paragraph — every claim in it is in install.md
  §3.2–§4.4 — is now three lines and a link; "Getting started" lost its install
  step and its numbering; the project status no longer quotes a test count,
  which said 3693 while the suite had grown to 3906. One claim was wrong
  for the new install lines and was fixed: the data lives beside the binary
  only for the portable build; a package or the installer keeps it in the
  user's profile.
- **crates.io keeps the old README until the next publish** — its rendering is
  a snapshot taken at publish time. GitHub's changes on merge.

### Release 0.16.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.16.0`: `Cargo.toml` `0.15.0 → 0.16.0` (+ `Cargo.lock`, one
  line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.16.0] — 2026-10-05` under a lead paragraph, a fresh `[Unreleased]`, the
  comparison links; CLAUDE.md's status heading and a line for the Ollama track;
  the closed-tracks index of `docs/roadmap.md`; the release's post for
  mindfork.io. A MINOR by §6: `[Unreleased]` held two items under *Added* (the
  window read from Ollama, the window-too-small note) and one under *Fixed* (the
  slow-prefill advice), all three from PRs 699–701.
- **The recipe loses its typed window** — the owner's decision F2 (a) of
  [ollama-window.md](../research/ollama-window.md): the README, the site's
  install page and install.md §3 drop `--set compaction.context_tokens=16384`,
  and say instead that the app reads the window from Ollama. Held until this PR
  because the site describes the released version, and 0.15.0 cannot read it;
  install.md keeps the typed line as what 0.15.0 and earlier need.
  `console_probe.py --scenario ollama` follows: its recipe types no window, and
  `MINDFORK_OLLAMA_CONTEXT` is now the arm that types one. Run on this branch
  against a cold Ollama 0.35.1 at 16384: all twelve checks, the app's log
  saying `context_budget=16384` with none typed.
- **No `Data` rubric, by measurement.** `git diff v0.15.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty: nothing in the release writes a new value
  of a stored type, so there is nothing for the previous binary to be run on.
- **No rehearsal.** `release.yml` changed since `v0.15.0` in one line, a
  Dependabot bump of the pinned `taiki-e/install-action` (2.87.20 → 2.87.22)
  that installs `cargo-about`. The same commit of that action installs
  `cargo-llvm-cov` in CI's coverage job, which ran green on PRs 699–701 (the
  Sonar analysis reads its report), so the action itself has run; nothing in
  the jobs, the assets or their names moved.
- **The post** says what a user of Ollama meets, in the order they meet it: the
  two lines, the window read from Ollama and why it matters (the silent cut,
  the default of 4096 against a first turn of about 3500), the note, the fixed
  advice. Every figure is the CHANGELOG's, install.md §3's or the design's.
  `llms.txt` regenerated; the site checked (`--skip-external-links`, the CI's
  form) and built with the pinned Zola 0.23.6: the post in the blog's index
  and the sitemap, the home page's structured data saying `0.16.0`.
  `site.yml` holds the deploy until the release is public.
- **Gates** on Windows: **3915 unit tests, 257 `#[ignore]`**, `clippy -D
  warnings`, `fmt`, every Python gate of the Lints job, and `release_guard.py
  --tag v0.16.0` accepting the tag — its notes the `[0.16.0]` section, 28 lines
  (the `notes.md` it writes was removed, not committed).
- **A correction to the line above**: the `ollama` scenario makes twelve
  checks, not fifteen — the release PR's description said fifteen as well.
- **The draft, checked before anyone else could see it** (§6 step 5). The owner
  merged at 16:07:29Z and set `v0.16.0` on the merge commit `b0e2e8fc`, which
  was `origin/main`; `release.yml` (run 37338705559) was green in all eight
  jobs in 16 min 21 s — Windows the longest at 14 min 48 s, macOS 13 min 02 s
  (5 min 43 s for 0.15.0), the demo 4 min 13 s — and left a draft that was not a
  prerelease, with fifteen assets under 0.15.0's names. Its notes were the
  CHANGELOG's `[0.16.0]` section under its lead paragraph, 33 lines with the
  footer. Every file downloaded hashed to the line `sha256sums.txt` gives it,
  fourteen of fourteen.
- **The job's install steps: `passed=35 failed=0` in the macOS build and
  `passed=43 failed=0` in the publication**, and `installed: mindfork 0.16.0
  (expected: mindfork 0.16.0)`. `install.sh` did not change in this release:
  its digest is 0.15.0's, `0b66b243…`.
- **The released Windows binary against Ollama** — the release's own subject.
  The zip's `mindfork.exe` says `mindfork 0.16.0`; `console_probe.py --scenario
  ollama --exe` it, against a cold Ollama 0.35.1 at `OLLAMA_CONTEXT_LENGTH=16384`
  with the recipe as published (no window typed): all twelve checks — the
  reply, no launch line after either turn, `note_save` through the agentic loop,
  no window-too-small note at 16384, Ollama's models behind the model row, exit
  0 — and the app's log saying `context_budget=16384`.
- **The macOS archive**: a `Mach-O 64-bit arm64 executable`, its
  `THIRD-PARTY-NOTICES.md` naming objc2 and coreaudio-rs (twelve lines), as in
  0.15.0. Not run here, where there is no Mac.
- **Attestations**: one each, `v0.16.0`, for the three archives and the
  installer; a scratch file the release never made exits 1. **The six animation
  files are byte for byte 0.15.0's** — each digest is a line of 0.15.0's
  `sha256sums.txt`, and the attestation looked up by it lists three runs:
  `v0.14.1-rc1`, `v0.15.0` and `v0.16.0`. Nothing the reel shows changed in this
  release, and three release runs on different runners drew the same bytes.
  `install.sh` carries the same three, being the same file.
- **Published, and the numbers of it.** The owner published at 17:58:17Z
  (immutable), 1 h 51 min after the merge. `crates-io.yml` 17:58:20Z →
  18:01:08Z, `mindfork 0.16.0` on the registry at 18:01:00Z (4 423 224 bytes);
  `Site` started by itself two seconds after `crates.io` completed and deployed
  at 18:01:49Z — **3 min 32 s after the publication** (0.15.0: 3 min 20 s). The
  hold on the merge had shown as before: "Is this version out?" green, the
  build and the deploy skipped. From outside: the post answers 200; the home
  page's and the install page's structured data say `"softwareVersion":
  "0.16.0"`; the blog's index, `/llms.txt`, the feed and the sitemap list the
  post; the install page carries the recipe with no `context_tokens` in it, and
  the home page's demo line its *Two lines*; `releases/latest` resolves to
  `v0.16.0`, its `install.sh` hashing to the draft's.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin` 0.16.0
  and stopped at its notice — no key. The Homebrew tap was **not** run by hand
  this time — it publishes a commit to a public repository, and the owner did
  not ask — so it moves on its six-hour schedule; when this was written its
  formula still named `v0.15.0`. Scoop's Excavator, measured on the release
  before: 0.15.0, published at 01:39:16Z, reached the bucket at 04:56:20Z
  (`mindfork: Update to version 0.15.0`), 3 h 17 min later.
- **Not run**: anything on a Mac with a screen (stage 3 of
  [macos.md](../research/macos.md)); the TUI on real data, which is the owner's;
  the Windows installer and the `.deb`, `.rpm` and Arch packages, of which the
  digests were compared; a managed server with a model on a GPU.

### Release 0.16.1 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.16.1`: `Cargo.toml` `0.16.0 → 0.16.1` (+ `Cargo.lock`, one
  line), `site/zola.toml` `app_version`, `CHANGELOG.md` — `[Unreleased]` →
  `[0.16.1] — 2026-10-06` under a lead paragraph, a fresh `[Unreleased]`, the
  comparison links; CLAUDE.md's status heading; the closed-tracks index of
  `docs/roadmap.md`; the release's post for mindfork.io. Since `v0.16.0`: the
  cut-prompt detection (PR 705) and two PRs with no effect for a user — the
  journal of 0.16.0's publication (703) and a Sonar cleanup of
  `console_probe.py` (704).
- **A PATCH, as the owner asked, with an item under *Added*.** By the letter of
  §6 a feature is a MINOR; 0.9.x, 0.10.1, 0.10.2 and 0.11.2 shipped *Added*
  under a PATCH — the last two at the owner's request — and this one is the
  same: one item, the
  continuation of 0.16.0's Ollama track, nothing stored, and the one other
  change a fix of a note's text. Recorded so that the number is not later read
  as an oversight.
- **The README and the site's install page said the old cut.** Both described
  Ollama's cut as "the system message first", which the measurement of PR 705
  showed to be the rarer of two; install.md was corrected in that PR, these two
  wait for the release because the site describes the released version and
  the README is the crate's page. Both now name both cuts and that a cut is
  told.
- **No `Data` rubric, by measurement.** `git diff v0.16.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty: the kept requests the detection compares
  against live in memory, per session.
- **No rehearsal.** `git diff v0.16.0 -- .github/workflows packaging` is empty.
- **The post** says what an Ollama user meets: the two cuts and why only the
  second matters, what the app now does, the measured run (5210 → 2051 at 4096,
  *of at least 4357 tokens it processed 2051*) and its controls, the fixed note.
  Every figure is the design's or install.md §3's. `llms.txt` regenerated; the
  site checked (`--skip-external-links`, the CI's form) and built with the
  pinned Zola 0.23.6: the post in the blog's index and the sitemap, the home
  page's structured data saying `0.16.1`. `site.yml` holds the deploy until
  the release is public.
- **Gates** on Windows: **3936 unit tests, 257 `#[ignore]`**, `clippy -D
  warnings`, `fmt`, every Python gate of the Lints job, and `release_guard.py
  --tag v0.16.1` accepting the tag — its notes the `[0.16.1]` section, 25 lines
  (the `notes.md` it writes was removed, not committed).
- **The draft, checked before anyone else could see it** (§6 step 5). The owner
  merged and set `v0.16.1` on the merge commit `c9805193`, which was
  `origin/main`; `release.yml` (run 37386698963) was green in all eight jobs in
  12 min 37 s — Windows the longest at 11 min 24 s, macOS 9 min 21 s, the demo
  3 min 57 s — and left a draft that was not a prerelease, with fifteen assets
  under 0.16.0's names. Its notes were the CHANGELOG's `[0.16.1]` section under
  its lead paragraph, 30 lines with the footer. Every file downloaded hashed to
  the line `sha256sums.txt` gives it, fourteen of fourteen.
- **The job's install steps: `passed=35 failed=0` in the macOS build and
  `passed=43 failed=0` in the publication**, and `installed: mindfork 0.16.1
  (expected: mindfork 0.16.1)`. `install.sh` is 0.16.0's file, `0b66b243…`.
- **The released Windows binary against Ollama** — the release's own subject.
  The zip's `mindfork.exe` says `mindfork 0.16.1`. `console_probe.py --scenario
  ollama-cut --exe` it against Ollama 0.35.1 at `OLLAMA_CONTEXT_LENGTH=4096`:
  all seven checks, Ollama's log `truncating input prompt limit=2051
  prompt=5210 keep=5 new=2051`, the app's `processed=2051 held=4357` — the
  branch's figures to the token — and the note in the feed. The control,
  `--scenario ollama` at 16384: all thirteen checks, no round told as cut,
  `context_budget=16384` read with none typed.
- **The macOS archive**: a `Mach-O 64-bit arm64 executable`, its
  `THIRD-PARTY-NOTICES.md` naming objc2 and coreaudio-rs (twelve lines). Not run
  here, where there is no Mac.
- **Attestations** verify for the three archives, the installer and
  `install.sh`; a scratch file exits 1. **The six animation files are byte
  for byte 0.16.0's** — each digest is a line of 0.16.0's `sha256sums.txt`:
  nothing the reel shows changed.
- **Published, and the numbers of it.** The owner published at 23:30:18Z
  (immutable), 9 min 51 s after the draft appeared.
  `crates-io.yml` 23:30:20Z → 23:33:00Z, `mindfork 0.16.1` on the registry at
  23:32:54Z (4 434 163 bytes); `Site` started by itself two seconds after
  `crates.io` completed and deployed at 23:34:11Z — **3 min 53 s after the
  publication** (0.16.0: 3 min 32 s). The hold on the merge had shown as
  before: "Is this version out?" green, the build and the deploy skipped. From
  outside: the post answers 200; the home page's and the install page's
  structured data say `"softwareVersion": "0.16.1"`; the install page names
  both of Ollama's cuts; the blog's index, `/llms.txt`, the feed and the
  sitemap list the post; `releases/latest` resolves to `v0.16.1`, its
  `install.sh` hashing to the draft's.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin` 0.16.1
  and stopped at its notice — no key. The Homebrew tap moves on its six-hour
  schedule; when this was written its formula still named `v0.16.0`, as it took
  0.16.0 by schedule 43 min after that publication. Scoop's Excavator, measured
  on the release before: 0.16.0, published at 17:58:17Z, reached the bucket at
  20:43:56Z, 2 h 46 min later (0.15.0: 3 h 17 min).
- **Not run**: anything on a Mac with a screen; the TUI on real data, which is
  the owner's; the Windows installer and the `.deb`, `.rpm` and Arch packages,
  of which the digests were compared.

### Release 0.17.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.17.0`:
  - `Cargo.toml` `0.16.1 → 0.17.0` (+ one line of `Cargo.lock`), and the
    site's `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.17.0] — 2026-10-06` under a lead
    paragraph, a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the closed-tracks index of `docs/roadmap.md`, and what the track left, under
    *Engine and providers*;
  - the release's post for mindfork.io.

  Since `v0.16.1`: the local-servers track's two stages (PRs 708 and 709) and
  the journal of 0.16.1's publication (707).
- **A MINOR**, by the letter of §6: two items under *Added*, both features.
- **The README and the site.** Their "Already running Ollama?" becomes
  "Already running Ollama or LM Studio?": start mindfork, and `Enter` on what
  it finds. The pull line stays for an Ollama with no model. The window
  paragraph names both servers' settings and both servers' cuts. The site's
  home page names LM Studio beside Ollama.
  - **Left alone on purpose:** the social card (`tools/og_card.py`). It still
    says "llama.cpp or Ollama", which is true, and redrawing it means the owner
    uploading the social preview again.
- **No `Data` rubric, by measurement.** `git diff v0.16.1 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty. A picked server is written into fields
  `settings.json` already has (`engine.mode = external`, the URL, the model,
  and the embedder's same three), with no new value of any stored type.
- **No rehearsal.** `git diff v0.16.1 -- .github/workflows packaging` is empty.
- **The post** says what an Ollama or LM Studio user meets:
  - the list at the first start, `Enter`, the embedder that comes with it,
    `Esc`, and `/local`;
  - LM Studio's two answers to an overlong prompt, with the measured cliff
    (4044 tokens remembered, one turn more 2809 and only the first message);
  - the notes in each server's words.

  `llms.txt` is regenerated. Zola puts the post above 0.16.1's, though both are
  dated 2026-10-06.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged and set `v0.17.0` on the merge commit `20561b70`, which
    was `origin/main`.
  - `release.yml` (run 37497012868) was green in all eight jobs in
    **16 min 57 s**. Windows took the longest, 15 min 46 s (0.16.1: 11 min
    24 s); then macOS 12 min 55 s, Linux 7 min 47 s, the demo 3 min 51 s.
  - It left a draft that was not a prerelease, with fifteen assets under
    0.16.1's names. Its notes were the CHANGELOG's `[0.17.0]` section under its
    lead paragraph, 30 lines with the footer.
  - Every file downloaded hashed to the line `sha256sums.txt` gives it, fourteen
    of fourteen.
- **The job's install steps: `passed=35 failed=0` in the macOS build and
  `passed=43 failed=0` in the publication.** `install.sh` is still 0.16.0's
  file, `0b66b243…`.
- **The released Windows binary against both servers** — the release's own
  subject. The zip's `mindfork.exe` says `mindfork 0.17.0`. `console_probe.py
  --exe` it, against Ollama 0.35.1 in Docker at 4096 and LM Studio 1.1.7:
  - **`first-run`: 15/15.** The list opened by itself (`servers=2 offers=2
    asked=false`). Ollama's row answered; `/local`, then LM Studio's row, brought
    nomic, and a saved note was indexed with no embedder error.
  - **`first-run-none`, both servers stopped: 7/7.**
  - **`lmstudio`: 14/14**, `context_budget=4096 server=LmStudio`.
  - **`lmstudio-cut`** at 8192: **11/11**, `processed=6332 held=7368`.
  - **`ollama`: 13/13**, and **`ollama-cut`: 7/7**, `processed=2051 held=4357`.

  Every figure is the branches' to the token.
- **A count corrected.** `first-run` has fifteen checks; the stage-2 PR (709),
  [local-servers.md](../research/local-servers.md) §9 and the engine journal
  said fourteen. The two documents say fifteen now; the PR's text stays as it
  was merged.
- **The macOS archive** is a `Mach-O 64-bit arm64 executable`. Not run here,
  where there is no Mac.
- **Attestations** verify for the three archives, the installer and
  `install.sh`; a scratch file exits 1. **The six animation files are byte
  for byte 0.16.1's**: the reel's scripted engine is configured, so nothing it
  shows changed.
- **Published, and the numbers of it.**
  - The owner published at 17:05:59Z, 12 min 42 s after the draft appeared.
  - `crates-io.yml` ran 17:06:01Z → 17:08:24Z. `mindfork 0.17.0` was on the
    registry at 17:08:19Z, 2 min 20 s after the publication.
  - `Site` started by itself three seconds after `crates.io` completed and
    deployed at 17:09:19Z — **3 min 20 s after the publication** (0.16.1: 3 min
    53 s). The merge's run had held, as before.
  - From outside:
    - the post answers 200;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.17.0"`;
    - the install page leads with "Already running Ollama or LM Studio?";
    - the home page names LM Studio;
    - the blog's index, `/llms.txt`, the feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.17.0`, its `install.sh` hashing to the
      draft's.
- **The package managers.**
  - `aur.yml` built and checked `mindfork-rs-bin` 0.17.0, and stopped at its
    notice: there is no key.
  - The Homebrew tap and Scoop's Excavator both still named 0.16.1 at 17:09Z.
    On the release before, both took 0.16.1 within 1 h 38 min of its
    publication: the tap at 01:09:02Z, the bucket at 01:07:47Z.
- **Not run**: anything on a Mac with a screen; the TUI on real data, which is
  the owner's; the Windows installer and the `.deb`, `.rpm` and Arch packages,
  of which the digests were compared.

### Post-M9: macOS stage 3 — the rented day's tools (done)

**Why.** Stage 3 is one day on a rented Mac (docs/research/macos.md §13). An
AWS `mac-m4.metal` host is billed for 24 hours at least, so what can run
without a person at the screen should run as one command, and should be tried
before the meter starts. The plan named two tools for it (§13.4): a speech
server that needs no key, because no real key goes on a rented machine; and
the headless half of the day as a script. They are in `tools/` rather than in
a scratchpad, so they outlive the session that wrote them and are reviewed like
the rest.

**What.**
- **`tools/tts_stub.py`** answers `POST /v1/audio/speech` with a two-note
  tone:
  - `wav` (what the `external` mode asks for);
  - `pcm` at 24 kHz s16le (the OpenAI cloud's shape);
  - any other format: a 400 naming `response_format`.

  `GET /v1/models` lists one model. The tone lasts as long as the text takes to
  read, between 0.4 and 6 s, so the playback queue gets fragments of different
  lengths. It fades at each end so playback does not click, and listens on
  127.0.0.1 only.
- **`tools/mac_probe.py`** runs steps M0–M5 of §13.5:
  - M0: the host;
  - M1: the install routes, and the two terminals as casks;
  - M2: the managed engine on Metal, with `llama-bench`;
  - M3: the live gate from a checkout of `main`, against two llama-servers and
    the stub;
  - M4: Ollama's window;
  - M5: LM Studio's window and its two overflows, for each downloaded LLM.

  It writes one report and a log per command, and is shaped like
  `tools/pod_probe.sh`: no step stops the next, nothing secret is reported (the
  hardware UUID is a hash prefix), and everything lands under one directory.
  The overflows are measured against a calibration: two short requests give the
  tokens a sentence takes and the fixed overhead. A 400 is a refusal; fewer
  prompt tokens than were sent is a cut.
- **Two SSH traps, found by reading rather than on the meter.**
  - A command sent over SSH runs with the system's bare `PATH`, with none of
    Homebrew's directories, so `brew` would have been "not found". The probe
    puts them first.
  - The end of the SSH session would have taken a plain `ollama serve` down
    with it, so the server is started in a session of its own.
- Both tools' offline arms run in CI's `lint` job: `tts_stub.py --self-test`
  (15 checks, against a server on a free port) and `mac_probe.py --self-test`
  (25 checks).
- **Sonar's first pass failed the security rating** with a blocker:
  `pythonsecurity:S5131`, a reflected XSS. The stub's 404 put the request's path
  into the body, and its format refusal put the value that was asked for. The
  server listens on 127.0.0.1 only, but an error body has no reason to repeat
  the request. The value now goes into the server's own log line only, and two
  checks send markup and see that none of it comes back.

  Four lesser findings were fixed in the same pass:
  - an `except` that listed `URLError` beside `OSError`, which it derives from;
  - `step_install` was split into its three routes (complexity 18, the ceiling
    is 15);
  - a test name, `a::c`, which `python:S1313` read as an IPv6 address;
  - a base URL that built `http://` from a variable instead of the loopback
    literal, which `python:S5332` exempts.

**Live, on Windows, against the stands here.**
- **The stub** passed `tts_stub.py --self-test` 15/15. The app's own smoke of
  the external mode, `external_server_synthesizes_live`, passed against it:
  a 67 244-byte WAV.
- **The probe's M4 and M5**, against Ollama 0.35.1 in Docker and LM Studio
  1.1.7, gave back what had been measured by hand:
  - the Ollama window: 4096;
  - LM Studio's model: `format: gguf`, loaded at a 4096 window, which it
    reports;
  - 12.0 tokens a sentence, 16 of overhead;
  - one message over the window: refused with a 400 naming 6148 tokens of 4096;
  - a conversation over it: answered after a cut, 1924 prompt tokens of about
    6256 sent.
- **M0, M2 and M3** on Windows took their skip paths without an error.
- **M1–M3 proper** (Homebrew, rustup, Metal, the gate) can only run on the Mac.

**Not done.** Nothing ran on a Mac. The AWS quota for the host is still open
(a support case).

### Post-M9: macOS stage 3 — the rented day (done)

**Why.** Stages 1–2 shipped macOS as a preview tested on GitHub's runners, which
have no screen and a paravirtual GPU. What only a real Mac answers was listed
(docs/research/macos.md §6.2) and planned as one rented day (§13). It ran on
2026-10-07 on an AWS `mac-m4.metal` (M4, 24 GiB), macOS 26.7, with the last hour
on 15.8. The measurements are §14 of the research document; this entry is the
day's shape and what it changed.

**What.**
- **The headless half (`tools/mac_probe.py` M0–M5)** ran as one SSH command in
  1 h 40 min:
  - `install.sh` took 2 s; the tap 9 s; `cargo install` 3 min 8 s.
  - `setup --llama metal --verify` took 40 s; the chat server was *ready in 5 s*.
  - `llama-bench` on Gemma 4 E4B Q4_1 gave pp512 402 t/s and tg128 29.7 t/s.
  - `main`: 3977 unit tests green.
  - The live gate: 232 of 250, every failure explained and none a macOS defect
    (§14.2).
  - Ollama's window: 4096.
  - LM Studio (Bionic on a Mac): GGUF and MLX both cut a conversation over the
    window.
- **The screen half** covered everything §13.6 lists:
  - the keys in Terminal.app, iTerm2 and Ghostty, in both layouts;
  - colour and small windows;
  - the managed chat with the sandbox, the notes and Finder;
  - `.DS_Store`, the stored key, speech through the stub;
  - the single-instance lock, the clipboard, the mouse;
  - the browser's road through Gatekeeper.
- **macOS 15 without a scrub.** A root-volume replacement with the 15.8 AMI took
  6 minutes plus a boot, against up to 4.5 hours for a scrub.
- **The probe's two defects, fixed here:**
  - it unlinked `install.sh`'s link without `sudo`, although `install.sh` had
    made it with `sudo -n`, `/usr/local/bin` being root's on AWS's image;
  - under `--nocapture` it found no failed test names, which now come from
    each binary's `failures:` list (+1 self-test check).
- **The documents:**
  - install.md's macOS section now gives the browser's two *Open Anyway*s, the
    Terminal.app keys, Ghostty's Cmd+→ and the colour before macOS 26;
  - the manual's Mac note has the same keys;
  - the roadmap's macOS item says stage 3 is done.

**What was hard, and how it was done.** The owner's keyboard was a PC's,
through VNC from Windows. RealVNC Viewer cannot log into macOS 26: Apple's DH
key is 512 bytes, so it reports *key length too large*. TigerVNC can, with
`SecurityTypes=DH`. The legacy VNC password led into a frozen login window.
Windows reserves 5868–5967, so the tunnel went to 15900. Apple's server gives
no Option key from a PC, so every chord was posted on the Mac itself through
System Events (Accessibility for `sshd-keygen-wrapper`). The mouse went
through a small CoreGraphics program, and screenshots through Terminal.app,
which holds Screen Recording. Each grant was the owner's click, and each went
with the host. Real-keyboard checks of `fn` and of Option through hardware are
left to testers.

**Found** (§14.7, each to its own branch):
- **D1:** Ghostty's Cmd+→ arrives as Ctrl+E and deletes the last exchange
  without a question. Documented; the keys are kept (the owner).
- **D2:** `full` is unreadable in Terminal.app before macOS 26, which sets no
  `COLORTERM`.
- **D3:** LM Studio's MLX refusal is not recognised as an overflow.
- **D4:** `install.sh --from` misses Safari's `.tar` and waits on Gatekeeper.
- **D5:** the slow-prefill note fires on an M4 once in every server session; fixed by taking its advice by default (§14.8).
- **D6, D7:** the documents and two tests.

**Not done.** Real-keyboard checks (`fn`, Option through hardware) are left to
testers. The call for testers waits on D2.

### Post-M9: `install.sh --from` and a browser's download on a Mac (done)

**Symptom.** The rented Mac (docs/research/macos.md §14.6, defect D4) found two
faults in `--from` with what a browser leaves.
- **Safari unpacks the `.gz` itself**, so `--from ~/Downloads` found no
  `.tar.gz` and said only that.
- **A quarantined `.tar.gz` blocked the script.** It installed, printed its
  quarantine note, and then checked the binary by starting it. On a Mac with a
  screen that start is Gatekeeper's question, and the script waited on it.
  Answered with Done, the start was killed, and the script started the binary
  **again** to learn why: a second dialog, a second wait, then *the installed
  binary does not start: no output*, exit 1. CI never saw this: its runner has
  no screen, and its stand-in binary is a script.

**Fix** (`packaging/linux/install.sh`):
- **A `.tar` of the release's name is refused.** `sha256sums.txt` covers the
  `.tar.gz`, so the `.tar` cannot be checked, and nothing goes in unchecked.
  The refusal says the browser unpacked it, and gives the `curl -fLO` line for
  the `.tar.gz` of that tag, or Safari's setting to turn off.
- **A quarantined binary is not started.** No check, no `--version`, no
  hand-over: the files are unpacked and linked, the mark is named with its
  `xattr -dr` line, and a hand-over (`-- ARGS`) is refused with exit 1. The
  exception is a mark whose flags carry 0x40, which *Open Anyway* sets
  (measured: `0081` → `00c1`); that binary starts without a question and runs
  as any other. The mark stays the user's to clear, as before.

**Tests** (`install_test.sh`, +11 checks, 4 of them on every platform): on a Mac, a quarantined archive
installs without starting the binary; a hand-over to it is refused and does
not run; an approved one runs and gets the hand-over. Everywhere, a `.tar` is
refused with the tag's `curl` line and installs nothing, and the control arm,
a directory with no archive, says nothing of a browser. 44/44 on the rented
Mac's macOS 15 (with a screen) and 42/43 in `ubuntu:24.04`, where the one
failure is the CAP_CHOWN arm, which needs `capsh`, as before. `shellcheck`
adds no warning.

**Live** on macOS 15 with 0.17.0's real archive, marked as Safari marks it:
- the new script finished at once with the note, and no dialog appeared;
- with `-- --version` it refused the hand-over;
- the control, 0.17.0's own `install.sh`, raised the dialog, waited over three
  minutes, raised it again after Done, and ended *does not start*, exit 1.

### Post-M9: the rented Mac day's last findings — two documents, two tests (done)

**Why.** The last two findings of docs/research/macos.md §14.7: what the
documents still did not say (D6), and four live tests that failed on the Mac
for reasons of their own (D7).

**D6, the documents.** The stage-3 change had already given install.md and the
manual Terminal.app's `Shift` for Home/End/Page, Option+Backspace erasing a
character, and the browser's two *Open Anyway*s. This adds the rest of what
was measured: in iTerm2 Page Up/Down reach the app while `Shift`+Page scrolls
iTerm2, and in Terminal.app a link opens with Cmd+double-click, since a single
Cmd+click does nothing.

**D7, the tests:**
- **The image tests.** `image_attachment_e2e_live`, `image_url_attachment_e2e_live`
  and `a_history_image_on_an_engine_without_vision_live` looked for `blue`,
  `green`, `white` and `square`. On the Mac, Gemma 4 E4B answered right in
  the default profile's Russian (a blue field, a white square), and the tests
  failed. They now ask `names(reply, BLUE)` and the like, which accept either
  language, with Russian stems so every case ending matches. A unit test,
  `a_reply_names_a_thing_in_either_language`, holds the Mac's exact replies
  and two that must not match, so the Russian side is checked without a model.
- **The `llama_setup` tests.** They asked for a `cpu` build, which llama.cpp
  does not publish for macOS/arm64. `BASE_BACKEND` is `metal` on a Mac and
  `cpu` elsewhere, and the tests are renamed for what they ask:
  `live_the_newest_build_still_names_the_base_backend` and
  `live_install_the_base_backend_into_a_tempdir`. They moved to
  `src/features/llama_setup/tests/live.rs` as well. The PR's first Sonar run
  failed new-code coverage at 0 %: their edited lines sat in the inline
  `mod tests`, and CI never runs a test marked `#[ignore]`. `cargo llvm-cov`
  leaves files under a `tests/` directory out of its report, as it does the
  orchestrator's `tests/live.rs` (checked: the report names only
  `llama_setup.rs`).

**Live on Windows:**
- Both `llama_setup` tests passed: b11480, `cpu` among seven backends, 18 MB
  installed.
- The image tests were first run on Gemma 4 E2B with its projector, a smaller
  model than the Mac's. All three failed before any of these assertions: E2B
  replied that no image was attached, although the server described the same
  picture when asked directly. A model too small for the app's prompt, so not
  a measure of this change.
- On Gemma 4 31B Q4_0 with its projector all three passed: "The background
  colour is blue, and there is a white square in the centre.", "White",
  "Green background, white square.", and the blind engine's "I cannot see the
  image you sent."

**Tests:** +1. **3989 unit tests green, 257 `#[ignore]`**.

### Release 0.18.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.18.0`:
  - `Cargo.toml` `0.17.0 → 0.18.0` (+ one line of `Cargo.lock`), and the
    site's `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.18.0] — 2026-10-08` under a lead
    paragraph, "A day on a real Mac", a fresh `[Unreleased]`, and the
    comparison links;
  - CLAUDE.md's status heading;
  - the site's macOS install section and the release's post.

  Since `v0.17.0`: macOS stage 3 — its plan (712), `mindfork keys` (713), the
  day's tools (714), the day's results (715) and its fixes (716–720) — and the
  journal of 0.17.0's publication (711).
- **A MINOR**, by the letter of §6: `mindfork keys` is a feature under *Added*,
  and a Mac's engine launches with a different batch (*Changed*).
- **The site's install page** said macOS was "not yet on a Mac with a screen".
  It now names the day (a Mac mini, M4, macOS 26 and 15), the browser's two
  *Open Anyway*s, the line break in Terminal.app against iTerm2 and Ghostty,
  and `mindfork keys`. The README's macOS line keeps "a preview": it is one
  until testers have run it.
- **No `Data` rubric, by measurement.** `git diff v0.17.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty. Neither the colour depth nor the Mac's
  batch is stored: one is read from the environment at start, the other is
  Auto's when the field is empty.
- **The rehearsal, weighed and not proposed.** `git diff v0.17.0 --
  .github/workflows packaging` names `install.sh` and its scenarios
  (`install_test.sh`) and two `lint` steps in `ci.yml`. `release.yml` itself is
  unchanged.
  - The script's change was checked by `packaging.yml` on its own pull
    request: five bare images, the macOS runner, and the latest release's
    download.
  - It was also run live on a Mac with a screen against the 0.17.0 archive.
  - `release.yml` runs the scenarios against the release's own binary, and
    installs the release's archive with the script, before the draft exists.

  The owner may still ask for an `-rc1`.
- **The post** says what the day found:
  - what worked: the three installs and their times, Metal's ~400/~30 t/s,
    Ollama and LM Studio (Bionic) with MLX, the sandbox, notes, Finder,
    speech, a pasted image, the lock;
  - the four fixes in a user's words;
  - the keys terminal by terminal, Ghostty's Cmd+→ with its two remedies;
  - `mindfork keys` and where its lines go.

  `llms.txt` is regenerated; `zola check` and `zola build` (0.23.6) are clean,
  and the post heads the blog's index.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged and set `v0.18.0` on the merge commit `d2fe8b62`, which
    was `origin/main`.
  - `release.yml` (run 37720218300) was green in all eight jobs in
    **13 min 51 s** (0.17.0: 16 min 57 s). macOS took the longest at 11 min
    58 s, then Windows 11 min 32 s, Linux 7 min 41 s, and the demo 3 min 11 s.
  - It left a draft that was not a prerelease, with fifteen assets. Every file
    downloaded hashed to the line `sha256sums.txt` gives it, fourteen of
    fourteen.
- **The job's install steps: `passed=46 failed=0` in the macOS build and
  `passed=47 failed=0` in the publication** (0.17.0: 35 and 43, before
  `install_test.sh` grew by the D4 scenarios). The released `install.sh`
  carries D4's change.
- **The released Windows binary.** The zip's `mindfork.exe` says `mindfork
  0.18.0`. `console_probe.py --exe` it:
  - `keys` passed, so the new command works as released;
  - `full-mode` passed, so the console host keeps 24-bit colour: the
    256-colour pass is Terminal.app's alone;
  - `small-window` passed;
  - `first-run` passed against Ollama 0.35.1 in Docker and LM Studio 1.1.7.
    Its first try failed because neither stand was running: the scenario needs
    both up.
- **The macOS archive** is a Mach-O arm64 executable with its dictionaries.
  The rented Mac was terminated by then, so it was not run.
- **Attestations** verify for the three archives, the installer and
  `install.sh`; a scratch file exits 1. **The six animation files are byte for
  byte 0.17.0's**: the reel's scripted engine shows nothing this release
  changed.
- **Published, and the numbers of it.**
  - The owner published at 03:24:19Z.
  - `crates-io.yml` ran 03:24:21Z → 03:27:18Z. `mindfork 0.18.0` was on the
    registry at 03:27:11Z, 2 min 52 s after the publication.
  - `Site` started by itself two seconds after `crates.io` completed and
    deployed at 03:28:00Z — **3 min 41 s after the publication** (0.17.0:
    3 min 20 s).
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-18-0/`, where Zola drops the
      file name's date;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.18.0"`;
    - the install page names the Mac mini (M4) with macOS 26 and 15;
    - the blog's index, `/llms.txt`, the feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.18.0`, and its `install.sh` hashes to
      the draft's.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin`
  0.18.0 and stopped at its notice, because there is no key. At 03:30Z the
  Homebrew tap and Scoop's bucket still named 0.17.0; both pick a release up
  on their own schedule within hours.
- **Not run**: the released binaries on a Mac or Linux with a screen; the TUI
  on real data, which is the owner's; the Windows installer and the `.deb`,
  `.rpm` and Arch packages, beyond what their jobs install.

### Post-M9: the release notes a local tag check writes are ignored (done)

**Why.** `tools/release_guard.py --tag` writes the release's notes into the
working directory as `notes.md`, the file `release.yml` hands to `gh release
create --notes-file`. The release PR runs the same check locally (AGENTS.md
§6), so every release leaves one behind in the checkout. On 0.17.0 it was
committed with the release PR and removed by a commit of its own (5722086d).
On 0.18.0 it sat untracked in the checkout and was taken for someone else's
file; it held exactly the published notes.

**What.** `/notes.md` in `.gitignore`, with why, and one sentence in the
guard's docstring. Nothing a workflow does changes: `release.yml` reads the
file from disk, and `crates-io.yml` still removes it before `cargo publish`.

### Post-M9: the macOS probe branch, frozen as a tag (done)

**Why.** `spike/macos-probe` outlived the track it measured: never merged, it
was still a live branch, and a push to it starts its workflow, which runs a
managed `llama-server` on macOS runners. Deleted with nothing in its place, the
measurements in [macos.md](../research/macos.md) §3 and §12 would lose their
source once the run logs expire and the unreachable commits are collected.

**What.** The probe's tip (ba7bccd3) is frozen under the annotated tag
`probe/macos-stage0`, as `probe/code-search-stage5` and
`probe/sandbox-files-stage1` were; the tag names the rounds, their runs and
the verdict. The branch is deleted. The only file unique to it is
`macos-probe.yml`: its `tap/` is byte-identical to `vshylov/homebrew-tap`
today. Neither the tag nor the deletion starts a workflow — `release.yml`
listens to `v*` and the probe to a push to its branch — and none ran.
macos.md §3 and §12 point at the tag.

### Release 0.18.1 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.18.1`:
  - `Cargo.toml` `0.18.0 → 0.18.1` (+ one line of `Cargo.lock`), and the
    site's `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.18.1] — 2026-10-09` under a lead
    paragraph, "Where everything is", a fresh `[Unreleased]`, and the
    comparison links;
  - CLAUDE.md's status heading;
  - a line in the README, a paragraph on the site's install page, and the
    release's post.

  Since `v0.18.0`: the About tab's *Locations* (728), and PRs with no effect
  in the app — the journal of 0.18.0's publication (722), the bug template's
  logs and a Mac's chip (723), the deferred call for testers (724), the
  ignored `notes.md` (725), the probe branch frozen as a tag (726) and a Sonar
  cleanup of `mac_probe.py` (727).
- **A PATCH, as the owner asked, with an item under *Added*.** By the letter
  of §6 a feature is a MINOR; 0.16.1 is the latest of the precedents recorded
  there, and this one is of the same size: one item, nothing stored, no engine,
  memory or tool path touched. Recorded so that the number is not later read
  as an oversight.
- **The site's install page** named no way to find the data folder but
  `install.md`. Its *First run* now says that where the data went depends on
  the route, and that `F1` → **About** → *Locations* says which. The README,
  the crate's page, says where the data folder is by route and now that `F1` →
  About names it; both wait for the release because they describe the released
  version.
- **No `Data` rubric, by measurement.** `git diff v0.18.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty. `Paths` keeps the `DataLocation` it used
  to drop, in memory; nothing new is written.
- **No rehearsal.** `git diff v0.18.0 -- .github/workflows packaging` is empty.
- **The post** says what the group shows, row by row, which route puts the
  data where (the portable archives, the script and `cargo install` beside the
  binary; the packages, Homebrew and Scoop in the user folder; the installer
  asks — install.md §1), the rented box's question, and the demo's made-up
  folders. `llms.txt` is regenerated; `zola check --skip-external-links` and
  `zola build` (0.23.6) are clean, the post heads the blog's index, and the
  home page's and install page's structured data say `0.18.1`.
- **Gates** on Windows: **3994 unit tests, 257 `#[ignore]`**, `clippy -D
  warnings`, `fmt`, every Python gate of the Lints job, and `release_guard.py
  --tag v0.18.1` accepting the tag — its notes the `[0.18.1]` section, 11 lines
  (the `notes.md` it writes is ignored since 725, and was removed).
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged and set `v0.18.1` on the merge commit `3788f501`, which
    was `origin/main`.
  - `release.yml` (run 37866304559) was green in all eight jobs in
    **15 min 36 s** (0.18.0: 13 min 51 s). Windows took the longest at 14 min
    21 s, then macOS 13 min 41 s, Linux 5 min 53 s, and the demo 4 min 15 s.
  - It left a draft that was not a prerelease, with fifteen assets. Every file
    downloaded hashed to the line `sha256sums.txt` gives it, fourteen of
    fourteen. Its notes were the `[0.18.1]` section and the footer, 16 lines.
- **The job's install steps: `passed=46 failed=0` in the macOS build and
  `passed=47 failed=0` in the publication**, and `installed: mindfork 0.18.1
  (expected: mindfork 0.18.1)`. `install.sh` is 0.18.0's file, byte for byte.
- **The released Windows binary** — the release's own subject. The zip's
  `mindfork.exe` says `mindfork 0.18.1`. A scratch script over
  `console_probe`'s `Session` (110×52) opened `F1`, went one tab left to
  *About*, and read *Locations* in three runs, none touching the real data —
  16 checks of 16:
  - a portable copy in a temporary folder: *Program*, *Data (portable)* and
    *Logs* beside their labels with leaders, full paths, no `~`, the data root
    the program's `data\` and the logs under it;
  - a copy whose `defaults.json` names `"path": "my-data"`: *Data (custom
    folder)*, the root absolute against the working directory, and the paths,
    too wide for their labels, each on a line under its label;
  - `mindfork demo`: `C:\Users\demo\AppData\Local\Programs\mindfork-rs` and
    *Data (standard folder)* in `…\Roaming\mindfork-rs\data` — neither this
    machine's home nor the demo's scratch root on the screen.

  Every run exited with code 0. `console_probe.py --exe` passed `small-window`,
  `full-mode` and `keys`.
- **The macOS archive** is a Mach-O arm64 executable with its dictionaries,
  its `THIRD-PARTY-NOTICES.md` naming objc2 and coreaudio-rs (twelve lines).
  Not run: there is no Mac here.
- **Attestations** verify for the three archives, the installer and
  `install.sh`; a scratch file exits 1. **The six animation files are byte for
  byte 0.18.0's**: the reel never opens the help dialog.
- **Published, and the numbers of it.**
  - The owner published at 01:10:00Z (immutable), 9 min 52 s after the draft
    appeared.
  - `crates-io.yml` ran 01:10:02Z → 01:12:46Z. `mindfork 0.18.1` was on the
    registry at 01:12:41Z (4 475 385 bytes), 2 min 41 s after the
    publication.
  - `Site` started by itself two seconds after `crates.io` completed and
    deployed at 01:13:27Z — **3 min 27 s after the publication** (0.18.0:
    3 min 41 s). The hold on the merge had shown as before: "Is this version
    out?" green, the build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-18-1/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.18.1"`;
    - the install page names *Locations*;
    - the blog's index, `/llms.txt`, the feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.18.1`, and its `install.sh` hashes to
      the draft's.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin`
  0.18.1 and stopped at its notice, because there is no key. Scoop's
  Excavator (01:12:03Z) and the tap's formula bump (01:14:04Z) both ran on
  their schedules within minutes of the publication, so the bucket named
  0.18.1 at 01:12:43Z and the formula at 01:14:15Z. That was the schedules
  falling right, not a new path: 0.16.0's Scoop took 2 h 46 min.
- **Not run**: the released binaries on a Mac or Linux with a screen; the TUI
  on real data, which is the owner's; `first-run`, which needs the Ollama and
  LM Studio stands up; the Windows installer and the `.deb`, `.rpm` and Arch
  packages, beyond what their jobs install.

### Release 0.18.2 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.18.2`:
  - `Cargo.toml` `0.18.1 → 0.18.2` (+ one line of `Cargo.lock`), and the
    site's `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.18.2] — 2026-10-14` under a lead
    paragraph, "What a tool tells the model is what happened", a fresh
    `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.18.1`, the nine items under *Fixed*, from eight pull requests: a
  dialogue staged once and a round limit that ends in prose (733), a background
  run started by its call (749), an empty answer after tools asked once more
  (750), the withheld-image notes (753), the duplicate gate's hint and the
  policy beside it (754, 755), Local mode's folders and a file beside `out/`
  (762), a call's arguments split across two indices (763) and a broken call
  answered as broken (765). The rest moved no behaviour of the app: the FSD
  layer gate (731, types moved, not changed), the live gate's runner, cards,
  shards and smokes (732, 734–747, 751, 752, 756, 761), the journal's run
  records (748, 757, 764) and three Dependabot pins (758–760).
- **A PATCH**: every item is a fix, and nothing new is stored.
- **No `Data` rubric, by measurement.** `git diff v0.18.1 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` names only `entities/{task,subagent,live_turn}.rs` —
  the event payloads 731 moved down from `app::events`. None of them derives
  `Serialize` but the four already in `entities/subagent.rs` (`RunKind`,
  `Participant`, `RunOutcome`, `SubagentRun`, kept with a chat's record), and
  those are byte for byte `v0.18.1`'s.
- **No rehearsal.** `release.yml` changed only in three Dependabot pins —
  `actions/upload-artifact` 7.0.1 → 7.0.2, `actions/download-artifact` 8.0.1 →
  8.0.2, `taiki-e/install-action` 2.87.22 → 2.87.27. `packaging.yml` uses the
  same three commits and ran green on each of those pull requests (2026-10-12),
  and it runs again here, on `Cargo.toml`; nothing in the jobs, the assets or
  their names moved. 0.16.0's precedent. The owner may still ask for an `-rc1`.
- **The live gate before it.** Qwen 3.8 252 of 252 on `eb7795f6` (after 756);
  Gemma 4 green on 2026-10-12; gpt-oss-120b 251 of 253 on `fd10537b` (after 762
  and 763 — F11's estimate and a search provider's timeout). 765 came after
  them, with its unit tests and a live run of its own.
- **The post** says where the fixes came from — the live tests on three
  families, Qwen moved from 3.6 to 3.8 — then the turns that now end in an
  answer, the tools whose answers now say what happened, and gpt-oss through
  OpenRouter; that nothing in the data changes; and, for the background runs,
  that the slip is rarer on Qwen 3.6, not gone.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged and set `v0.18.2` on the merge commit `3b751edc`, which
    was `origin/main`.
  - `release.yml` (run 38483899071) was green in all eight jobs in
    **16 min 01 s** (0.18.1: 15 min 36 s). Windows took the longest at 14 min
    51 s, then macOS 12 min 49 s, Linux 8 min 13 s, and the demo 3 min 48 s.
  - It left a draft that was not a prerelease, with fifteen assets. Every file
    downloaded hashed to the line `sha256sums.txt` gives it, fourteen of
    fourteen. Its notes were the `[0.18.2]` section and the footer, 62 lines.
- **The job's install steps: `passed=46 failed=0` and `passed=47 failed=0`**,
  and `installed: mindfork 0.18.2 (expected: mindfork 0.18.2)`. `install.sh`
  is 0.18.1's file, byte for byte, and so are **the six animation files**: the
  reel touches nothing this release changed.
- **The released Windows binary.** The zip's `mindfork.exe` says `mindfork
  0.18.2`; `console_probe.py --exe` passed `first-frame`, `small-window`,
  `full-mode` and `keys`, every run exiting with code 0.
- **The release's own subject, on the released binary.** A scratch script over
  `console_probe`'s `Session` ran the zip's `mindfork.exe` in a temporary
  folder — OpenRouter mode, `openai/gpt-oss-120b` with the router's own choice
  of provider, Python on in Local mode, `sales.csv` attached with `/file attach`
  — and sent the files smoke's request. **3 of 3**: one `python_exec` each,
  reading `in/sales.csv`, the sum 4706 in the reply, and `summary.txt` kept in
  the chat's files folder — the model that, on 2026-10-12's gate, had read
  and written the working directory instead.
- **The macOS archive** is a Mach-O arm64 executable with its dictionaries,
  its `THIRD-PARTY-NOTICES.md` naming objc2 and coreaudio (twelve lines). Not
  run: there is no Mac here.
- **Attestations** verify for the three archives, the installer and
  `install.sh`; a scratch file exits 1.
- **Published, and the numbers of it.**
  - The owner published at 00:04:20Z (immutable), 25 min 20 s after the draft
    appeared.
  - `crates-io.yml` ran 00:04:22Z → 00:06:47Z. `mindfork 0.18.2` was on the
    registry at 00:06:41Z (4 497 546 bytes), 2 min 21 s after the
    publication.
  - `Site` started by itself three seconds after `crates.io` completed and
    deployed at 00:07:23Z — **3 min 03 s after the publication** (0.18.1:
    3 min 27 s). The hold on the merge had shown as before: "Is this version
    out?" green, the build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-18-2/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.18.2"`;
    - the blog's index, `/llms.txt`, the feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.18.2`, and its `install.sh` is the
      draft's.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin`
  0.18.2 and stopped at its notice, because there is no key. Scoop's
  Excavator (`20 */4`) and the tap's formula bump (`23 */6`) picked the
  release up on their own schedules: the bucket named 0.18.2 at 01:00:27Z and
  the formula at 01:01:30Z — 56 and 57 minutes after the publication. 0.18.1's
  minutes had been the schedules falling right, as that entry said.
- **Not run**: the released binaries on a Mac or Linux with a screen; the TUI
  on real data, which is the owner's; the Windows installer and the `.deb`,
  `.rpm` and Arch packages, beyond what their jobs install.

### Release 0.18.3 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch
  `chore/release-0.18.3`:
  - `Cargo.toml` `0.18.2 → 0.18.3` (+ one line of `Cargo.lock`), and the
    site's `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.18.3] — 2026-10-16` under a lead
    paragraph, "A plain code block can be quiet", a fresh `[Unreleased]`, and
    the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.18.2`: one pull request with behaviour, 768 — the background of an
  unhighlighted code block as a setting, and the animated demo drawn on the
  `normal` one; and 767, the journal of 0.18.2's publication. Asked for so that
  the demo's new look reaches the README and the site, which play the reel the
  release's `demo-reel` job draws from the tag.
- **A PATCH, as the owner asked, with an item under *Added*** — 0.18.1's
  precedent, recorded above.
- **The `Data` rubric, by measurement.** `git diff v0.18.2 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` names `config.rs` alone: a new field, not a new value of
  an existing enum, and read leniently. Measured anyway, on `v0.18.2` built from
  the tag into a target directory of its own (2 min 28 s): in a fresh portable
  folder the new binary wrote `interface.code_block_background = normal` with
  `setup --set`; 0.18.2's `setup --set` parsed the file typed, exit 0, and left it
  as it was; 0.18.2's interface, started in a hidden console
  (`tools/console_probe.py`'s `Session`), drew its first screen and quit with 0 —
  and the file it left **had no `code_block_background`**: it rewrites the
  settings while it runs, through its own types. That is every additive field's
  fate under an older version, and the first time one was written down: the
  `Data` item said "an older version ignores it", and now says that after a trip
  back to 0.18.2 the choice is `inverted` again — the post too. And the lenient
  reader, from the other side: 0.18.3 on `"tinted"` parses, exit 0.
- **No rehearsal.** Nothing under `.github/`, `packaging/` or `tools/` changed
  since `v0.18.2`; the `demo-reel` job runs the same steps on the new code.
- **`cargo-deny` went red on the PR, and not for the PR.** RustSec had published
  four advisories against `rustls 0.23.45` (RUSTSEC-2026-0346 to 0349, all fixed in
  0.23.46), and the job reads the live database — `main` would have failed the same
  way. `cargo update -p rustls`: two lines of `Cargo.lock`, nothing else moved.
  Which reach mindfork: not 0346 (a custom `ClientSessionStore`'s `Debug`), 0347
  (`EchMode::Enable`) or 0348 (the `brotli` feature — `cargo tree -e features`
  shows `aws-lc-rs`, `std`, `tls12` and no `brotli`); 0349 does in principle —
  reqwest keeps resumption on, so an active attacker could pin later connections to
  a server to classical key exchange. A *Security* item and a paragraph of the
  post say so. `cargo deny check advisories` locally: green on the new lock, and
  red with all four on the old one (the control).
- **On the draft, beyond §6's checks**: `mindfork-demo-dark-en.gif` is this
  release's subject — the flowchart's source streaming in without the reversed
  block (docs/research/demo-reel.md §10).
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged and set `v0.18.3` on the merge commit `d6ab8d70`, which
    was `origin/main`.
  - `release.yml` (run 38948064562) was green in all eight jobs in
    **15 min 57 s** (0.18.2: 16 min 01 s). macOS took the longest at 14 min
    31 s, then Windows 12 min 01 s, Linux 7 min 30 s, and the demo 4 min 25 s.
  - It left a draft that was not a prerelease, with fifteen assets. Every file
    downloaded hashed to the line `sha256sums.txt` gives it, fourteen of
    fourteen. Its notes were the `[0.18.3]` section and the footer, 36 lines.
- **The job's install steps: `passed=46 failed=0` and `passed=47 failed=0`**,
  and `installed: mindfork 0.18.3 (expected: mindfork 0.18.3)`. `install.sh`
  is 0.18.2's file, byte for byte; **the six animation files are not** — they
  are this release's subject (the dark English GIF 1 161 629 → 1 157 206 bytes,
  the five others by 1–7 KB each).
- **The released Windows binary.** The zip's `mindfork.exe` says `mindfork
  0.18.3`, and its `THIRD-PARTY-NOTICES.md` names `rustls 0.23.46`;
  `console_probe.py --exe` passed `first-frame`, `small-window`, `full-mode`
  and `keys`, every run exiting with code 0.
- **The release's subject, on the released binary and in the released
  files.** The scratch probe over `console_probe`'s `Session` ran the zip's
  `mindfork.exe demo`: a fenced block with no language, typed and sent, was
  reversed on its three rows; with *Code block background* cycled to `normal`
  the same rows had no reversed cell; exit 0. In the draft's own GIFs the
  flowchart's source is on screen in frames 75–80 of both English looks and
  66–71 of the Russian one, between dim fences like the `bash` block above it,
  and the frame after the last of them is the diagram — no reversed block in
  any of them.
- **The macOS archive** is a Mach-O arm64 executable (`cf fa ed fe`, CPU type
  `0x0100000c`) with its three dictionaries, its `THIRD-PARTY-NOTICES.md`
  naming objc2 and coreaudio (twelve lines) and `rustls 0.23.46`. Not run:
  there is no Mac here.
- **Attestations** verify for the three archives, the installer and
  `install.sh`; a scratch file exits 1.
- **Published, and the numbers of it.**
  - The owner published at 18:56:58Z (immutable), 9 min 02 s after the draft
    appeared.
  - `crates-io.yml` ran 18:57:00Z → 19:00:04Z. `mindfork 0.18.3` was on the
    registry at 18:59:09Z (4 502 950 bytes), 2 min 11 s after the
    publication.
  - `Site` started by itself two seconds after `crates.io` completed and
    deployed at 19:00:39Z — **3 min 41 s after the publication** (0.18.2:
    3 min 03 s). The hold on the merge had shown as before: "Is this version
    out?" green, the build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-18-3/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.18.3"`;
    - the blog's index, `/llms.txt`, the feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.18.3`, and its `install.sh` is the
      draft's;
    - **`mindfork.io/demo/mindfork-demo-dark-en.gif` and
      `mindfork-demo-light-en.webp` are the draft's, byte for byte** — the
      first is what the README's image points at, so the request that started
      this release (a demo without the reversed block, "everywhere") is met.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin`
  0.18.3 and stopped at its notice, because there is no key. At 19:04Z Scoop's
  bucket and the tap's formula still named 0.18.2: their schedules
  (`20 */4`, `23 */6`) next fire at 20:20Z and 00:23Z. Not waited for.
- **Not run**: the released binaries on a Mac or Linux with a screen; the TUI
  on real data, which is the owner's; the Windows installer and the `.deb`,
  `.rpm` and Arch packages, beyond what their jobs install.

### Release 0.19.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.19.0`:
  - `Cargo.toml` `0.18.3 → 0.19.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.19.0] — 2026-10-18` under a lead paragraph,
    "See how much of a conversation was reused", a fresh `[Unreleased]`, and the
    comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.18.3`: two pull requests with behaviour — 773, the provider's cache share in
  the token counter, and 774, `MINDFORK_MODEL` and `MINDFORK_EMBED_MODEL` on their own —
  and 778, `zip` 9.0.5 with the special bits dropped from what `llama setup` unpacks. The
  rest moved no behaviour of the app: the repository's numbers (771), the
  source-language gate by shape and its Sonar follow-up (775, 777),
  and the stored enums' ledger (776).
- **A MINOR**: the cache share is a feature, §6's rule for `0.x`.
- **The release is stacked on 778.** Its PR was the first to run `cargo deny check
  advisories` since three advisories against `zip` 8.6.0 were published, and went red for
  them — `main` fails the same way. A major version of a dependency, with a port and a
  hardening, is a pull request of its own; this one is a draft on top of it until it
  merges (the stacking AGENTS.md §6 names for a value with no schema step).
- **No `Data` rubric, by measurement.** `git diff v0.18.3 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` names `schema.rs` and the new `schema/stored_enums_tests.rs` —
  test code (776) — and, with 778, `backup.rs`, where only an error's and a listing's
  name for an entry changed. `TokenUsage` derives no `Serialize`: the cache share is shown
  and never stored (fork F4 of cached-tokens.md). The ledger agrees: no stored enum gained
  a value since `v0.18.3`. Archives across `zip` 8.6.0 and 9.0.5, both ways, are 778's
  measurement.
- **No rehearsal.** `release.yml` is unchanged since `v0.18.3`. `ci.yml` gained three
  `lint` steps (the source-language gate's arms, the repository metrics' arms) and
  `packaging/windows/privacy*.rtf` were regenerated from the privacy policy's new line
  (774), whose installer compile `packaging.yml` ran green on that pull request. 0.17.0's
  precedent; the owner may still ask for an `-rc1`.
- **Live runs behind it**: 773's on every wire (llama.cpp 0% → 99% → 0% on Qwen 3.8 and
  Gemma 4, OpenAI and OpenRouter 0% → 98% → 0%, Gemini and Anthropic a reported zero), and
  774's on the RTX 4090 (both servers from `MINDFORK_MODEL` and `MINDFORK_EMBED_MODEL`
  alone). The rented live gate was not run for this release.
- **The post** says what the share means, what `0%` means and when it is normal, what was
  measured per provider and why Anthropic reads `0%`; the quick start with the model alone;
  the zip update and that backups cross the versions; and that nothing in the files
  changes.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 778 (`c5050732`) and 779 (`4f06c8bd`) and set `v0.19.0` on
    `4f06c8bd`, which was `origin/main`.
  - `release.yml` (run 39080496628) was green in all eight jobs in **13 min 14 s**
    (0.18.3: 15 min 57 s). Windows took the longest at 11 min 59 s, then macOS 10 min
    36 s, Linux 6 min 12 s, and the demo 3 min 51 s.
  - It left a draft that was not a prerelease, with fifteen assets — the same set as
    0.18.3's. Its notes were the `[0.19.0]` section, compared as text. The two files
    downloaded, the Windows zip and the dark English GIF, hashed to their lines in
    `sha256sums.txt`; the other twelve were compared by GitHub's asset digests only.
- **The job's install steps: `passed=46 failed=0` and `passed=47 failed=0`**, and
  `installed: mindfork 0.19.0 (expected: mindfork 0.19.0)`. **`install.sh` and all six
  animation files are 0.18.3's, byte for byte** (the assets' digests): nothing the reel
  draws changed, and its status line already read `tokens: 2134 (reasoning 28)` — the
  scripted engine reports no cache figure, so the reel shows no share.
- **The released Windows binary.** The zip's `mindfork.exe` says `mindfork 0.19.0`, its
  `THIRD-PARTY-NOTICES.md` names `zip 9.0.5`, and its 48 entries are 0.18.3's archive's,
  name for name.
- **The release's subject, on the released binary.** A copy of the dev data root beside
  the zip's `mindfork.exe` (273 MB, without the sandbox, the backups, the logs and the
  dictionaries the archive brings), driven by `console_probe`'s `Session`: the Russian
  interface, `gpt-6.1-sol` through OpenAI, a new chat, one-word questions answered
  (`Paris`, `Rome`), exit 0, no `ERROR` line in the log. On a run whose first question
  matched the previous run's, the bar read **`токены: 9222 (кэш 99%)`**, and the log <!-- cyrillic-ok -->
  `prompt=9217 cached=Some(9214)`. The copy was deleted afterwards: it holds real chats.
- **And the counter's first catch, on the release check itself.** Within one chat, the
  second turn reused nothing: `prompt=9217 cached=0 written=9214`, then
  `prompt=9245 cached=0 written=9242` — the whole prompt written again, at OpenAI's write
  premium. A session started for it named the moving block: the self-model's
  observations, picked per turn for the latest message, break the prefix at system
  character 8685 on 6 of 8 follow-ups — prompt-caching.md §2.1's prediction, no longer
  masked by truncation on this profile; F1 is re-opened there with a recommendation
  (780, documentation only).
- **The draft's dark English GIF**: 92 frames, 25.3 s; frames 41 and 64 show the table,
  the `note_save` card, the flowchart drawn and the status line.
- **Not run this time**: `console_probe`'s `first-frame`, `small-window`, `full-mode` and
  `keys` on the zip's binary (0.18.3 ran them; nothing they cover changed), the
  attestations (the files were deleted first), the macOS archive's inspection, the
  released binaries on a Mac or Linux with a screen, and the installer and the packages
  beyond what their jobs install.
- **Published, and the numbers of it.**
  - **Published at 00:26:31Z by the agent, at the owner's explicit request** — AGENTS.md
    §6 leaves that step to the owner, and the owner said to take it. Immutable; 23 min
    30 s after the draft appeared (00:03:01Z).
  - `crates-io.yml` ran 00:26:33Z → 00:29:24Z. `mindfork 0.19.0` was on the registry at
    00:29:18Z (4 525 048 bytes), **2 min 47 s** after the publication.
  - `Site` started a second after `crates.io` completed and deployed at 00:29:59Z —
    **3 min 28 s after the publication** (0.18.3: 3 min 41 s). The hold on the merge had
    shown as before (run 39080443817): "Is this version out?" green, the build and the
    deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-19-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.19.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.19.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the draft's, byte for byte.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin` 0.19.0 and
  stopped at its notice, because there is no key. Scoop's bucket took 0.19.0 at
  01:05:38Z, 39 min after the publication. At 01:06Z the tap's formula still named
  0.18.3; its schedule (`23 */6`) next fires at 06:23Z. Not waited for.

### Release 0.20.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.20.0`:
  - `Cargo.toml` `0.19.0 → 0.20.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.20.0] — 2026-10-18` under a lead paragraph,
    "A conversation is reused from turn to turn", a fresh `[Unreleased]`, and the
    comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.19.0`, the pull requests with behaviour:
  - 782, the observations picked by the chat's opening;
  - 784, `settings.json` 5 → 6;
  - 785, the observations sharing the section's room;
  - 786, the relevance floor and the header;
  - 789, a `round usage` line per muted request and vLLM's write;
  - 790, DeepSeek's spelling of the thinking switch.

  The rest moved no behaviour: the 0.19.0 publication's journal (781), the prompt-caching
  revisit (780), the observations research and its move to `docs/history` (783, 787), and
  the cache share's docs after the release (788).
- **A MINOR**: the observations track and a schema step, §6's rule for `0.x`.
- **The `Data` rubric, by measurement**, already filled by 784, and its one item holds.
  - `git diff v0.19.0 -- src/shared/storage src/shared/config.rs src/entities
    src/features/data_migration.rs src/features/backup.rs` names the step
    (`schema.rs`, `data_migration.rs`, `config.rs`, the golden
    `fixtures/settings_v5.json`) and `entities/self_model.rs`.
  - The one new enum there, `ObservationPick`, derives no `Serialize`: it is decided per
    chat and never stored. `CHAT_SCHEMA` stays at 5, and no stored enum gained a value.
  - The step's run on two binaries is 784's: 0.19.0 built from its tag keeps its own
    file at 5, the branch migrates it to 6 with one backup, and 0.19.0 then refuses the
    migrated root as a newer version's, the file byte for byte as it was.
    Step 5 repeats the last half on the released binary.
- **No rehearsal.** `git diff v0.19.0 -- .github packaging tools/release_guard.py` is
  empty. `release_guard.py --tag v0.20.0` accepts the tag and cuts 58 lines of notes.
  `cargo deny check advisories`, against the live RustSec database: ok.
- **Live runs behind it**, from the pull requests:
  - 782: the prefix held on 8 of 8 follow-ups on Gemma 4, against 2 of 8 before;
  - 786: `system` byte-identical on 11 of 11;
  - 789: xAI, vLLM and the DeepSeek GGUF;
  - 790: DeepSeek's API on both of its models.

  The rented live gate was not run for this release.
- **The post** says what 0.19.0's counter showed on its own release check and where the
  prefix broke, how the pick is anchored now and what that measured, the three changes
  to the observations' section, the log and DeepSeek, and exactly which setting the
  schema step changes.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 791 (`36b72290`) and set `v0.20.0` on `36b72290`, which was
    `origin/main`.
  - `release.yml` (run 39164605392) was green in all eight jobs in **15 min 59 s**
    (0.19.0: 13 min 14 s). Windows took the longest at 14 min 46 s, then macOS 10 min
    25 s, Linux 8 min 53 s, and the demo 2 min 45 s.
  - It left a draft that was not a prerelease, with fifteen assets — the same set as
    0.19.0's. Its notes were the `[0.20.0]` section, compared as text. The owner
    approved two downloads, the Windows zip and the dark English GIF; both hashed to
    GitHub's digests of the assets. `sha256sums.txt` was not fetched this time, so the
    other thirteen were compared by those digests only.
- **The job's install steps: `passed=46 failed=0` and `passed=47 failed=0`**, and
  `installed: mindfork 0.20.0 (expected: mindfork 0.20.0)`. **`install.sh` and all six
  animation files are 0.19.0's, byte for byte** (the assets' digests): nothing the reel
  draws changed.
- **The released Windows binary.** The zip's `mindfork.exe` says `mindfork 0.20.0`, its
  `THIRD-PARTY-NOTICES.md` names `zip 9.0.5`, and the archive has 48 entries, as
  0.19.0's did. The names were not compared this time.
- **The release's subject, on the released binary.** The data was a copy of the dev data
  root beside the zip's `mindfork.exe`: 273 MB at `settings.json` schema 5 with a cap of
  4000, without the sandbox, the backups, the logs, the CUDA cache and the dictionaries
  the archive brings. `console_probe`'s `Session` drove the Russian interface,
  `gpt-6.1-sol` through OpenAI, in a new chat with two questions (answered `Paris` and
  `Rome`). The app exited 0, and the log has no `ERROR` line.
  - **The migration** ran at the start. It wrote one `pre-migrate-*.zip` (encrypted,
    as the root's backups are), the log names the step ("a self-model cap left at the
    0.9.4 default rises to 4000"), and the settings came out at 6. Only
    `schema_version` and `last_active_chat` differ from the original. The cap of 4000
    is kept, since only exactly 1200 is raised.
  - **The second turn read its prompt from the cache.** Turn 1 showed
    `токены: 9192 (кэш 0%)`, logged as `prompt=9187 cached=Some(0) written=Some(9184)`. <!-- cyrillic-ok -->
    Turn 2 showed **`токены: 9210 (кэш 99%)`**, logged as <!-- cyrillic-ok -->
    **`prompt=9205 cached=Some(9184) written=Some(18)`**. On 0.19.0's own release
    check, the same second turn had logged `cached=0 written=9242`. That is the
    defect this release fixes, measured on the binary that ships the fix.
  - **Back.** 0.19.0 ran on the migrated root through `mindfork import` with an empty
    import file. The binary was 784's debug build from its tag. It refuses with
    *"Data (settings.json) was created by a newer version of mindfork (schema 6,
    supported 5)"* (printed in the root's Russian) and exit 1. `settings.json` was byte
    for byte as before, and no backup was added.
  - The copy was deleted afterwards: it holds real chats.
- **The draft's dark English GIF**: 92 frames, 25.3 s; frame 64 shows the table, the
  `llama-server` line and the thinking block.
- **Not run this time**: `console_probe`'s `first-frame`, `small-window`, `full-mode` and
  `keys` on the zip's binary (nothing they cover changed), the attestations, the macOS
  archive's inspection, the archive's entry names against 0.19.0's, the released binaries
  on a Mac or Linux with a screen, and the installer and the packages beyond what their
  jobs install.
- **Published, and the numbers of it.**
  - **Published at 21:17:53Z by the agent, at the owner's explicit request** — AGENTS.md
    §6 leaves that step to the owner, and the owner said to take it. The release is
    immutable. It went out about 18 min 30 s after the draft appeared (20:59:24Z).
  - `crates-io.yml` ran 21:17:54Z → 21:20:36Z. `mindfork 0.20.0` was on the registry at
    21:20:29Z (4 543 354 bytes), **2 min 36 s** after the publication.
  - `Site` started 2 s after `crates.io` completed and deployed at 21:21:15Z —
    **3 min 22 s after the publication** (0.19.0: 3 min 28 s). The hold on the merge had
    shown as before (run 39164529185): "Is this version out?" green, the build and the
    deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-20-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.20.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.20.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the draft's, byte for byte.
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin` 0.20.0 and
  stopped at its notice, because there is no key. At 21:57Z, Scoop's bucket and the tap's
  formula still named 0.19.0. The Excavator picks a release up within four hours, and
  the tap's schedule (`23 */6`) next fires at 00:23Z. Neither was waited for.

### Release 0.21.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.21.0`:
  - `Cargo.toml` `0.20.0 → 0.21.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.21.0] — 2026-10-19` under a lead paragraph,
    "DeepSeek as a provider of its own", a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.20.0`, the pull requests with behaviour:
  - 793, the `deepseek` mode — the window and the images from its list, the thinking
    switch typed, `/continue` refused in `external` at DeepSeek's host, `settings.json`
    6 → 7 and the chat files 5 → 6;
  - 794, `/continue` in the mode, by DeepSeek's beta prefix completion;
  - 798, the token counter on the feed's bottom border, and its two notes as settings.

  The rest moved no behaviour: the 0.20.0 publication's journal (792), the plan's move to
  `docs/history` (795), the site's copy naming DeepSeek, merged ahead of the release (796),
  the steady-monitor test's paused clock (797), and the hero screenshot showing the counter
  (799, to be merged before this PR).
- **A MINOR**: a provider of its own, a moved interface element and two schema steps,
  §6's rule for `0.x`.
- **The `Data` rubric, by measurement.** The new stored value is `ServerMode::DeepSeek`
  (and `ImpersonationMode::DeepSeek`), held by `settings.json` and by every reply's
  `metadata.mode` in a chat file; 798's two interface switches are new fields with
  defaults, additive. Run on Windows 11 with 0.20.0 built from its tag into a target
  directory of its own, both binaries through `mindfork import` with an empty import file:
  - *Golden*: 0.20.0 takes a root holding the golden `settings_v6.json` and
    `chat_v5_external_deepseek.json` as its own (exit 0, schema 6 and 5).
  - *Upgrade*: the branch's build migrates it to 7 and 6, one `pre-migrate-*.zip`.
  - *Back*: 0.20.0 on the migrated root refuses, *"Data (settings.json) was created by a
    newer version of mindfork (schema 7, supported 6)"* (printed in the root's Russian),
    exit 1, both files byte for byte as they were.
  - *A chat copied without its settings*: a chat at 6 whose reply names `deepseek`, in a
    root 0.20.0 wrote — 0.20.0 refuses it by name (*"schema 6, supported 5"*), exit 1. The
    control, the same chat left at 5, passes the version gate in silence (exit 0): the
    road on which 0.20.0 would have left it out of the list.
- **No rehearsal.** `git diff v0.20.0 -- .github packaging tools/release_guard.py
  tools/demo_reel.py` holds only the two privacy RTFs, regenerated text the installer's
  compile check passed on 793. `release_guard.py --tag v0.21.0` accepts the tag and cuts
  56 lines of notes. `cargo deny check advisories`: ok. `zola build`: ok.
- **The screenshots.** 798 regenerated the four `settings-*` frames, which moved by a
  field count. The hero had never shown the counter — a static frame runs no turn — so
  799 gives it the figures a finished reply leaves, on the feed's bottom border. The
  animated demo plays a turn and is drawn by `release.yml` from the tag.
- **Live runs behind it**, from the pull requests: 793 and 794 on DeepSeek's API, both
  models, every arm GO, with a red control for `external`'s `/continue`; 798, the counter
  in a hidden Windows console at 120×30 and 120×7, 12 of 12 checks. The rented live gate
  was not run for this release.
- **The post** says why a mode when `external` worked, what the mode reads and does,
  where the counter went, and exactly what the two schema steps change.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 799 (`85a64371`) and 800 (`5be3435c`), and set `v0.21.0` on
    `5be3435c`, which was `origin/main`.
  - `release.yml` (run 39192334240) was green in all eight jobs in **12 min 05 s**
    (0.20.0: 15 min 59 s). macOS took the longest at 10 min 37 s, then Windows 9 min 47 s,
    Linux 9 min 09 s, and the demo 3 min 35 s.
  - It left a draft that was not a prerelease, with fifteen assets — the same set as
    0.20.0's. Its notes were the `[0.21.0]` section and the footer 0.20.0's carried,
    compared as text. The owner approved two downloads, the Windows zip and the dark
    English GIF; both hashed to GitHub's digests of the assets. The other thirteen were
    compared by those digests only.
- **The job's install steps: `passed=46 failed=0` and `passed=47 failed=0`**, and
  `installed: mindfork 0.21.0 (expected: mindfork 0.21.0)`. **`install.sh` is 0.20.0's,
  byte for byte**; all six animation files changed — the reel plays a turn, and the
  counter it draws moved to the feed's border (798).
- **The released Windows binary.** The zip's `mindfork.exe` says `mindfork 0.21.0`, its
  `THIRD-PARTY-NOTICES.md` names `zip 9.0.5`, the archive has 48 entries, as 0.20.0's did,
  and its `PRIVACY.md` names `api.deepseek.com`. The names were not compared.
- **The release's subject, on the released binary.** The dev data root had already been
  migrated to 7 and 6 by the branch's builds, so the check started from its own
  pre-migration backup (`pre-migrate-20261019-040510.zip`: settings at 5 — the root had
  never met 0.20.0 — and 263 chats at 5). A copy of the root (269 MB, without the sandbox,
  the backups, the logs and the CUDA cache; the dictionaries came from the archive)
  beside the zip's `mindfork.exe`; the released `mindfork restore` brought the backup back,
  with the password from the copy's settings.
  - **The migration** ran at the start (`mindfork import` with an empty import file). It
    wrote one `pre-migrate-*.zip`, and the log names the three steps: the self-model cap
    (to 6 — 4000 was kept, only exactly 1200 is raised), the `deepseek` mode (to 7), and
    263 chat stamps (to 6). Besides `schema_version`, the settings gained the `deepseek`
    sections and the two counter switches at their defaults. No `ERROR` line.
  - **A live turn.** `console_probe`'s `Session` drove the Russian interface at 120×30,
    `gpt-6.1-sol` through OpenAI, in a new chat with two questions (answered `Paris` and
    `Rome`). The counter stood on the feed's bottom border: `токены: 9190 (кэш 0%)`, then <!-- cyrillic-ok -->
    **`токены: 9208 (кэш 99%)`**; the status line did not carry it. The app exited 0. <!-- cyrillic-ok -->
  - **The status line in Russian at 120 columns takes two rows**, `Ctrl+Q` alone on the
    second. Measured against 0.20.0 on the same data (the same backup restored by 0.20.0
    into a folder of its own): the same two rows. Not this release's.
  - **Back.** 0.20.0, the debug build from its tag, on the migrated root through
    `mindfork import`: *"Data (settings.json) was created by a newer version of mindfork
    (schema 7, supported 6)"* (printed in the root's Russian), exit 1, `settings.json`
    byte for byte as before, and no backup added.
  - The copies were deleted afterwards: they held real chats.
- **A probe trap, met twice.** `Session(size=...)` starts the app as `cmd /c mode … && exe`,
  and when `close()` times out it kills the `cmd`, not the app. 0.20.0's debug build,
  migrating the 270 MB root (1 min 24 s, mostly its backup), outlived the probe and kept
  the single-instance lock; it was stopped by its PID, matched by its path.
- **The draft's dark English GIF**: 92 frames, 25.3 s; the last frame carries
  `tokens: 2134 (reasoning 28)` on the feed's bottom border.
- **Not run this time**: `console_probe`'s `first-frame`, `small-window`, `full-mode` and
  `keys` on the zip's binary, the attestations, the macOS archive's inspection, the
  archive's entry names against 0.20.0's, the released binaries on a Mac or Linux with a
  screen, and the installer and the packages beyond what their jobs install.
- **Published, and the numbers of it.**
  - **Published at 03:21:07Z by the agent, at the owner's explicit request** — AGENTS.md
    §6 leaves that step to the owner, and the owner said to take it. The release is
    immutable. It went out about 12 min 10 s after the draft appeared (03:08:57Z).
  - `crates-io.yml` ran 03:21:09Z → 03:23:26Z. `mindfork 0.21.0` was on the registry at
    03:23:19Z (4 565 436 bytes), **2 min 12 s** after the publication.
  - `Site` started 1 s after `crates.io` completed and deployed at 03:24:08Z —
    **3 min 01 s after the publication** (0.20.0: 3 min 22 s). The hold on the merge had
    shown as before (run 39192215446): "Is this version out?" green, the build and the
    deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-21-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.21.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.21.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the draft's, byte for byte;
    - the site's hero screenshot carries the counter (799).
- **The package managers.** `aur.yml` built and checked `mindfork-rs-bin` 0.21.0 and
  stopped at its notice, because there is no key. At 03:24Z, Scoop's bucket and the tap's
  formula still named 0.20.0. The Excavator picks a release up within four hours, and
  the tap's schedule (`23 */6`) next fires at 06:23Z. Neither was waited for.

### Post-M9: Pillow 13 for the demo reel — a Python of the job's own (done)

**Why.** Dependabot's security update #826 moves Pillow 12.3.0 → 13.0.0, which
closes 41 open alerts against the old version, five of them critical (#829's
Brotli 1.2.1 closes the 42nd — every open alert is in this file). Pillow 13
dropped Python 3.10 (`Requires-Python >=3.11`, no cp310 wheel). The one place
`tools/media-requirements.txt` is installed, `release.yml`'s `demo-reel` job,
ran the system `python3` of `ubuntu-22.04`, which is 3.10 — 0.21.0's job
downloaded `pillow-12.3.0-cp310-…`. Merged as it stood, the next release's pip
step would have found nothing to install. The job is `continue-on-error`, so the
release would have gone out without its animation and the site kept 0.21.0's.
The pull request's own checks were green and could not have shown it: no job on
a pull request installs that file.

**What.**
- `demo-reel` gets `actions/setup-python` v7.1.0, pinned to its commit like every
  action, with Python 3.13, before the pip step. The runner stays `ubuntu-22.04`,
  so the fallback faces the reel's glyphs were checked against do not move.
- `tools/media-requirements.txt`: the rule names CPython 3.11–3.13 wheels on
  x86_64 manylinux and Windows, plus a pure-Python wheel where one is published.
  Pillow's 83 hashes — a Dependabot pull request lists every file of the version,
  the source archive included — are cut to the six wheels the rule names, and
  fontTools' two cp310 hashes are dropped. Brotli 1.2.1 came in by #829, merged
  first with 143 hashes; `main` was merged into this branch and they are cut to
  the rule's six — each one among #829's. The header says why the job has a
  Python of its own and that a Dependabot pull request has to be cut back.
- [demo-reel.md](../research/demo-reel.md) §3.6 says which Python the job runs.
- Pillow 13's removals — saving an I-mode PNG, `fromarray`'s type-changing
  `mode`, `get_child_images` on `Image`, `Image._show`, `ImageCms`'s product
  fields, `ExifTags.IFD.Makernote` — none is used under `tools/`.

**Checked in an `ubuntu:22.04` container**, as the runner, on today's reel dumps:
- Control: `main`'s file on the system Python 3.10.12 (pip 22.0.2) installs; the
  branch's is refused — `No matching distribution found for pillow==13.0.0`,
  exit 1. That is the defect, reproduced.
- Python 3.13.17 from the archive `setup-python` downloads for ubuntu-22.04
  (`actions/python-versions`, installed by its own `setup.sh`). Three files each
  install with `--require-hashes`: `main`'s, the branch's before Brotli moved,
  and the branch's with Brotli 1.2.1 cut to the rule. With each,
  `tools/demo_reel.py` draws the three reels in 36–38 s, exit 0. Run again on the
  file as merged, after #829: the same.
- The six files are **byte-identical** across the three: Pillow 12.3.0 vs
  13.0.0, Brotli 1.2.0 vs 1.2.1 — the same 92, 82 and 92 frames, pixels and
  durations.

No Rust changed and no live stack is involved; the test count is unchanged.

### Release 0.22.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.22.0`:
  - `Cargo.toml` `0.21.0 → 0.22.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.22.0] — 2026-10-24` under a lead paragraph,
    "A platform for a companion", a **Security** section and a **Data** section filled
    by measurement, a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it;
  - **the privacy policy brought up to the release** (below);
  - `BridgeChannel` in the stored-enum ledger, under a kind of its own for
    `profiles.json` (below).

  Since `v0.21.0`, the pull requests with behaviour — the companion platform's six
  stages ([research](../research/companion-platform.md) §9):
  - 809, the time of messages, and `get_last_user_message_time` reporting the
    previous message (a fix);
  - 810 notes and earlier conversations in the prompt; 811 `/notes`;
  - 812 follow-ups; 813–814 notifications;
  - 817 the self-model's history; 818 `/profile fork`; 819 `mindfork companion
    export|import`; 820 the persona drift smoke;
  - 822 character cards and `/greeting`, and `mindfork import` refusing while the app
    runs (a fix); 823 a voice per profile and *Speak replies*;
  - 827 the Telegram bridge; 828 pictures from the phone; 830 voice notes, and five
    dependency advisories.

  The rest moved no behaviour: the 0.21.0 publication's journal (801), a probe fix
  (802), an action's pin (803), the essay and the site's copy (804–807), the research
  (808), the documentation of measured terminals (815–816), Sonar's contexts (821),
  the ADR (825), and the tools' Pillow 13 and Brotli 1.2.1 (826, 829).
- **A MINOR**: a track of features, §6's rule for `0.x`. No schema constant moved.
- **The `Data` rubric, by measurement.** Since `v0.21.0` the ledger gained two
  enums, each with a field of its own that an older reader skips whole —
  `NotifyEscape` (`notifications.escape`) and `SttMode` (`stt.mode`) — and the
  profiles gained a third, `BridgeChannel` (`bridge.channel`), which the ledger did
  not list: it has no kind for a value only `profiles.json` holds. It now has one,
  `Held::Profiles` at `PROFILES_SCHEMA`, so a second messenger — a new value of an
  existing enum — will need the file's own step. No value of an existing enum is new.
  Run on Windows 11 with 0.21.0 built from its tag into a target directory of its own,
  on a copy of the dev data root (272 chats at schema 6; settings with `stt` and
  `notifications`; a profile with `companion` and `bridge`; three voice-note rows and
  two follow-up notices; `followups` and `self_model_versions` in `data.db`), its
  second profile given `voices`, `forked_from` and `alternate_greetings` by hand:
  - *Back*: 0.21.0's `mindfork import` with an empty import file — exit 0, *"Import
    complete: 0 profiles, 0 chats"*. Its `stats --json`: 272 chats, none unreadable.
    Of the four files hashed before, it rewrote only `settings.json`: the
    `notifications` and `stt` sections are gone, every other section and the stored
    keys are byte for byte as they were. `profiles.json`, the voice-note chat and
    `data.db` are untouched.
  - *Forward*: 0.22.0 on that root — exit 0, 272 chats, none unreadable, and the two
    sections written back at their defaults. On the untouched copy, 0.22.0 reads the
    hand-written profile fields.
  - So the CHANGELOG says what a trip to 0.21.0 and back costs: the choices in those
    two sections.
- **The privacy policy was behind the release.** It said *"Nothing is ever spoken
  automatically"* — false since *Speak replies* (823) — and *"The application has no
  speech-to-text, and never sends audio anywhere"* — false since 830 — and named
  neither ntfy (813) nor Telegram (827). `PRIVACY.md` gains §3.10 *Notifications*,
  §3.11 *The messenger bridge*, §3.12 *Speech recognition*; §3.4, §2, §4, §7 and §8
  follow; the effective date is the release's. The Russian translation
  (`docs/legal/PRIVACY.ru.md`) carries the same, and the site's page and both
  installer RTFs are regenerated (`site_legal_pages.py`, `wizard_rtf.py`). Each of
  those pull requests should have brought its part; none did.
- **A rehearsal, at the owner's request** — Pillow 13 changed a great deal, and
  `git diff v0.21.0 -- .github packaging tools/release_guard.py tools/demo_reel.py`
  holds, besides an action's pin (`taiki-e/install-action` 2.87.29), the `demo-reel`
  job's own Python 3.13 for it (826) — checked in an `ubuntu:22.04` container there,
  never on the runner. `release_guard.py` accepts `v0.22.0` (158 lines of notes) and
  `v0.22.0-rc1` (a prerelease, the same notes); `cargo deny check`: ok; `zola build`:
  ok, `softwareVersion` 0.22.0.
  - The agent set `v0.22.0-rc1` on the branch head (`4404175b`) and pushed it.
    `release.yml` (run 40109460973) was green in all eight jobs in **16 min 11 s**
    (0.21.0: 12 min 05 s). Windows took the longest at 15 min 01 s, then macOS
    10 min 24 s, Linux 9 min 25 s and the demo 4 min 41 s.
  - **The demo job** installed `pillow-13.0.0`, `brotli-1.2.1` and `fonttools-4.63.0`
    on Python 3.13 and drew the six files, each within 1 % of 0.21.0's size.
  - **The draft**: a prerelease with fifteen assets, the same set as 0.21.0's; every
    downloaded file matched `sha256sums.txt`; `install.sh` is 0.21.0's byte for byte.
  - **The reels, frame by frame.** Every GIF and WebP is 1122×966: English 92 frames
    (25.3 s as GIF, 25.5 s by the WebP's ANMF durations, looping), Russian 82. The
    dark English GIF against 0.21.0's: the same 92 frame durations, and 91 frames
    identical to the pixel; frame 90 differs in the self-model screen's footer alone,
    where 817's `H history` hint now stands. Pillow 13 draws the reel as Pillow 12
    did.
  - **The Windows zip**: `mindfork.exe --version` says `mindfork 0.22.0`; 48 entries,
    as 0.21.0's; its `THIRD-PARTY-NOTICES.md` names `opus-rs` 0.1.39, `ogg` 0.9.2 and
    `tokio` 1.54.1, and its `PRIVACY.md` is the release's (effective 2026-10-24,
    §3.12).
  - The draft and the tag were deleted afterwards (`gh release delete --cleanup-tag`);
    no `v0.22*` tag or release remains.
- **The screenshots.** 830 redrew the four `settings-*` frames (the fifth tab). The
  animated demo is drawn by `release.yml` from the tag.
- **Live runs behind it**, from the pull requests: every stage GO on Gemma 4 31B and
  Qwen 3.8 27B against llama.cpp, and the probes on OpenRouter's models
  (research §3.2–§3.8); notifications seen in Windows Terminal Preview and in
  WezTerm, Ghostty, kitty, foot, urxvt and tmux; the bridge, its pictures and its
  voice notes on real Telegram by the owner. The rented live gate was not run for
  this release.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 831 (`6bee4337`, 16:39:15Z) and set `v0.22.0` on `6bee4337`,
    which was `origin/main`.
  - `release.yml` (run 40112594790) was green in all eight jobs in **14 min 17 s**
    (the rehearsal: 16 min 11 s; 0.21.0: 12 min 05 s). macOS took the longest at
    13 min 00 s, then Windows 10 min 36 s, Linux 9 min 27 s, and the demo 3 min 53 s.
  - It left a draft that was not a prerelease, with fifteen assets — the same set as
    0.21.0's. Its notes were the `[0.22.0]` section, compared as text with what
    `release_guard.py --tag v0.22.0` cuts.
  - **The six animation files and `install.sh` carry the rehearsal's digests**, so
    the reels are the ones checked frame by frame there (Pillow 13, the dark English
    GIF 0.21.0's to the pixel but for the self-model footer's `H history`).
  - **The released Windows binary.** The zip matched `sha256sums.txt`; its
    `mindfork.exe` says `mindfork 0.22.0`, and the archive has 48 entries, as 0.21.0's.
- **The release's subject, on the released binary.**
  - A copy of the dev data root (without the sandbox, the backups, the logs and the
    CUDA cache: 272 chats at schema 6, the companion's profile with its bridge, voice
    notes and follow-up notices) beside the zip's `mindfork.exe`. `mindfork import`
    with an empty import file: exit 0, no `pre-migrate-*.zip` — there is no step —
    and `settings.json`, `profiles.json` and `data.db` hash as before. `stats --json`:
    272 chats, none unreadable, the newest schema 6.
  - **Not the TUI on that copy.** Its profile has the bridge on and the owner's bot
    token, readable on this machine: a second app would poll the same bot and take
    the owner's updates (`getUpdates` confirms them). The interface was seen in
    `mindfork demo` instead, whose data is thrown away: `console_probe`'s `Session`
    drove the zip's binary to *Model/server* → *Recognition* — the fifth tab, the
    `openai` mode, `gpt-transcribe`, the *Language (opt.)* row. The app exited 0.
  - The copies were deleted afterwards: they held real chats.
  - **Seen on the way, older than this release**: the hint under the *Model/server*
    tab strip says *"Switch between assistant and impersonation settings"*, for five
    tabs.
- **Not run this time**: a live turn on the released binary, `console_probe`'s
  `first-frame`, `small-window`, `full-mode` and `keys` on the zip's binary, the
  attestations, the macOS archive's inspection, and the installer and the packages
  beyond what their jobs install.
- **Published, and the numbers of it.**
  - **Published at 16:56:50Z by the agent, at the owner's explicit request** — AGENTS.md
    §6 leaves that step to the owner, and the owner said to take it. It went out
    2 min 44 s after the draft appeared (16:54:06Z).
  - `crates-io.yml` (run 40113874196) ran 16:56:51Z → 16:59:12Z. `mindfork 0.22.0` was
    on the registry at 16:59:06Z (4 825 530 bytes), **2 min 16 s** after the
    publication.
  - `Site` (run 40114047254) started 2 s after `crates.io` completed and deployed at
    16:59:45Z — **2 min 55 s after the publication** (0.21.0: 3 min 01 s). The hold on
    the merge had shown as before (run 40112556017): "Is this version out?" green, the
    build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-22-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.22.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - the privacy page carries §3.12, *Speech recognition*;
    - `releases/latest` resolves to `v0.22.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the draft's, byte for byte.
- **The package managers.** `aur.yml` (run 40113874161) built and installed
  `mindfork-rs-bin` 0.22.0 (`installed: mindfork 0.22.0`) and stopped at its notice,
  because there is no key. At 17:00Z, Scoop's bucket and the tap's formula still named
  0.21.0. The Excavator picks a release up within four hours, and the tap's schedule
  (`23 */6`) next fires at 18:23Z. Neither was waited for.

### Release 0.23.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.23.0`:
  - `Cargo.toml` `0.22.0 → 0.23.0` (+ `Cargo.lock`), and the site's `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.23.0] — 2026-10-30` under a lead paragraph,
    "Pictures", a **Security** section and the **Data** section with what was measured
    (below), a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it;
  - the privacy policy's effective date, `2026-10-29 → 2026-10-30`: stage 3 (846)
    changed §3.13 on the 30th — xAI's address, `/image generate`, the picker's request —
    and left the date. The Russian translation carries the same; the site's page and
    both installer RTFs are regenerated;
  - `pulldown-cmark` `0.13.4 → 0.13.6`: the lock file, and the About screen's component
    list (`shared/credits.rs`), which a test holds to the lock (below).

  Since `v0.22.0`, the pull requests with behaviour:
  - 834 and 835, a spoken reply's blocks packed together with speech made forty
    seconds ahead, and a stalled speech request asked again (merged together);
  - 843, a tool's picture re-homed on every OpenAI-compatible server — Gemma 4's JSON
    replies (F11 of the image-generation track);
  - 844–846, image generation's three stages: the `image_generate` tool and its slot,
    the picture back to the phone, xAI, the gateway's picture models in the picker and
    `/image generate`.

  The rest moved no behaviour: the 0.22.0 publication's journal (832), the third
  weekly measurement (833), the cloud chat import's research (837), two actions' pins
  (838, 839), the promotion plan's removal (840), and image generation's research,
  probe and plan move (841, 842, 847).
- **A MINOR**: a track of features, §6's rule for `0.x`. One schema constant moved:
  `CHAT_SCHEMA` 6 → 7 (844).
- **A security advisory, on the release PR.** `cargo deny check` was red on `main`:
  RUSTSEC-2026-0414, `pulldown-cmark` < 0.13.5 — a document with wiki links makes the
  parser's events grow exponentially, with `ENABLE_WIKILINKS` set. mindfork's three
  parsers (`markdown/mod.rs`, `speak.rs`, `telegram.rs`) each set strikethrough, task
  lists, math and tables, never wiki links, so it was not affected. `cargo update -p
  pulldown-cmark` took 0.13.6; the floor in `Cargo.toml` stays, as with `rustls` in
  0.18.3 and the five crates of 6558739a. The first full run had one red test,
  `component_versions_match_cargo_lock`: the About screen's list still said 0.13.4.
- **The `Data` rubric, by measurement.** Since `v0.22.0` three things are stored that
  0.22.0 never wrote: the `image_gen` section of `settings.json`, with `ImageGenProvider`
  (`openai`, `gemini`, `openrouter`, `grok`) — a section new in this release, so the
  ledger names it at settings schema 7 with no step; `ChatFileKind::Generated` in a
  chat file, the reason for chat schema 7; and a staged picture's `file_id`, an
  optional field written only when set. Run on Windows 11 with 0.22.0 built from its
  tag into a target directory of its own (2 min 56 s), each binary pointed at a root by
  a `defaults.json` of mode `path` beside it, the start made by `mindfork import` with
  an empty import file, and the stored files (`settings.json`, `profiles.json`,
  `data.db`, `chats/`, `files/`) hashed before and after:
  - *Back, on what this version wrote*: a copy of the dev data root — 279 chats at 7,
    one holding a drawn picture, settings with `image_gen`. 0.22.0 refuses with
    *"Data (…\chats\00f5393c-….json) was created by a newer version of mindfork (schema
    7, supported 6)"* (printed in the root's Russian), exit 1, all 593 stored files byte
    for byte as they were. Its `stats` (exit 0) counts what it can read and says a newer
    version wrote the data.
  - *0.22.0's own data*: the pre-migration backup the stage-1 build made on 2026-10-29
    (encrypted) restored by 0.22.0 into an empty root holding a copy of the settings,
    for the password — exit 0, 278 chats at 6, fingerprint `015d8483add3e6f4`.
  - *The settings section*: that root given this version's `image_gen` section, provider
    `grok`. 0.22.0 starts (exit 0) and rewrites `settings.json` without the section; the
    other 26 sections are the same, compared one by one. Its `stats`: 278 chats, the
    same fingerprint.
  - *Forward*: this version on 0.22.0's root — exit 0, all 278 chats stamped 7, one
    `pre-migrate-*.zip`, `image_gen` written at its defaults, and `stats` with the same
    counts and fingerprint.
  - *Back, on what it migrated*: 0.22.0 refuses as above, exit 1, every stored file
    byte for byte as it was.
  - *The golden file*: `chat_v6_sandbox_file.json` dropped into 0.22.0's root — 0.22.0
    takes it (exit 0), this version steps it to 7.
- **Found on the way: a wrong warning on the road back.** Restoring that pre-migration
  backup, 0.22.0 printed *"this backup was created by a newer version of mindfork
  (0.22.0). After restoring, the current app version may refuse to open the data"* —
  and then read every chat in it. `BackupManifest::current()` records the schemas of the
  build that writes the archive, not of what the archive holds; a pre-migration backup
  holds the data before the step. So the copy made to go back to the previous version is
  the one that warns against it. It has been so since the manifest and the first schema
  step; a fix is its own pull request. The CHANGELOG's Data section says what a user
  sees: the warning, then every chat.
- **No rehearsal.** `git diff v0.22.0 -- .github packaging tools/release_guard.py
  tools/demo_reel.py` holds two actions' pins (`Swatinem/rust-cache` 2.9.3,
  `taiki-e/install-action` 2.87.31) and the two privacy RTFs — as for 0.18.2 and 0.21.0.
  `release_guard.py --tag v0.23.0` accepts the tag and cuts 84 lines of notes;
  `cargo deny check`: ok; `zola build`: ok, `softwareVersion` 0.23.0; the legal pages,
  the RTFs and `/llms.txt` match their sources.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 848 (`4ba044b9`, 22:02:03Z) and set `v0.23.0` on `4ba044b9`,
    which was `origin/main`.
  - `release.yml` (run 41135402689) was green in all eight jobs in **17 min 13 s**
    (0.22.0: 14 min 17 s). Windows took the longest at 15 min 58 s, then macOS
    14 min 12 s, Linux 9 min 45 s, and the demo 4 min 39 s.
  - It left a draft that was not a prerelease, with fifteen assets — the same set as
    0.22.0's. Every downloaded file matched `sha256sums.txt`. Its notes were the
    `[0.23.0]` section line for line, with the workflow's footer (mindfork.io, the
    install guide) below.
  - **`install.sh` and the six animation files are 0.22.0's byte for byte** — nothing
    the reel shows moved.
  - **The released archives.** The Windows zip has 48 entries, as 0.22.0's; its
    `mindfork.exe` says `mindfork 0.23.0`, its `PRIVACY.md` is effective 2026-10-30, and
    its notices name `pulldown-cmark` 0.13.6. The macOS archive's `mindfork` is a
    64-bit Mach-O for arm64, mode 0755, beside the same `PRIVACY.md`.
- **The schema step, both ways, on the released binary** — §6 step 5's rule for a
  release that moves a schema constant. The zip's `mindfork.exe` and 0.22.0 built from
  its tag, each pointed at a root by a `defaults.json` beside it, as for the rubric:
  - *On 0.22.0's own data* (the restored pre-migration backup, 278 chats at 6):
    `mindfork import` with an empty import file — exit 0, all 278 chats at 7, one
    `pre-migrate-*.zip`, `image_gen` written at its defaults; `stats`: the same counts
    and fingerprint, `015d8483add3e6f4`.
  - *0.22.0 on what it wrote*: refuses at start, *"…was created by a newer version of
    mindfork (schema 7, supported 6)"*, exit 1; all 590 stored files byte for byte as
    they were.
  - *On data at 7 already* (a copy of the dev root, 279 chats): exit 0, no backup, and
    one stored file rewritten — `settings.json`, which gained `image_gen.grok` at its
    defaults, the dev settings having been saved before stage 3. `stats`: 279 chats.
  - *The golden file*: `chat_v6_sandbox_file.json` in 0.22.0's root, stepped to 7.
  - The copies of the dev data held real chats and were deleted afterwards.
- **The interface**, in `console_probe` on the zip's binary (each scenario on data of
  its own): `first-frame`, `full-mode` and `keys` passed. `small-window` reported three
  failed checks on its first run, and their lines were not kept — the command printed
  only its last four; three runs after it passed all 83 checks.
- **Not run this time**: a live turn on the released binary, a picture drawn by it
  included; the attestations; the installer and the packages beyond what their jobs
  install.
- **Published, and the numbers of it.**
  - **Published at 22:37:58Z by the owner**, 17 min 59 s after the draft appeared
    (22:19:59Z).
  - `crates-io.yml` (run 41139407305) ran 22:38:00Z → 22:40:37Z. `mindfork 0.23.0` was
    on the registry at 22:40:32Z (4 914 194 bytes), **2 min 34 s** after the
    publication.
  - `Site` (run 41139693623) started 4 s after `crates.io` completed and deployed at
    22:41:21Z — **3 min 23 s after the publication** (0.22.0: 2 min 55 s). The hold on
    the merge had shown as before (run 41135324276): "Is this version out?" green, the
    build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-23-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.23.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - the privacy page is effective 2026-10-30;
    - `releases/latest` resolves to `v0.23.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
- **The package managers.** `aur.yml` (run 41139407263) built and installed
  `mindfork-rs-bin` 0.23.0 (`installed: mindfork 0.23.0`) and stopped at its notice,
  because there is no key. At 22:43Z, Scoop's bucket and the tap's formula still named
  0.22.0. Neither was waited for.

### Release 0.23.1 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.23.1`:
  - `Cargo.toml` `0.23.0 → 0.23.1` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.23.1] — 2026-10-31` under a lead paragraph,
    "A backup says what it holds", a **Data** section with what was measured (below),
    a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.23.0`: two pull requests with behaviour, 850 and 851 — the backup made
  before a data upgrade, then every backup, records the schemas of the files it packs
  rather than of the build that wrote it (docs/journal/storage.md, the last two
  entries) — and 849, the journal of 0.23.0's publication. Asked for by the owner so
  that the fix reaches the users who will go back from 0.23.0.
- **A PATCH**: fixes only, §6's rule for `0.x`. No schema constant moved.
- **The `Data` rubric, by measurement.** `git diff v0.23.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` names `backup.rs`, `data_migration.rs` and `db/mod.rs`: no
  new value of a stored type, and a backup's `manifest.json` keeps its four numbers
  and its shape — what changed is which numbers. Measured anyway, on Windows 11, with
  **the published binaries** this time — the Windows zips of `v0.23.0` and `v0.22.0`,
  downloaded from their releases, each matching its `sha256sums.txt` — beside a debug
  build of this branch; each binary pointed at a root by a `defaults.json` of mode
  `path`, every root holding a copy of the dev root's `settings.json` for the backup
  password:
  - *0.23.0 on this version's backup*: `mindfork backup` of a copy of the dev root
    (279 chats at 7) writes a manifest `settings 7, profiles 1, chat 7, db 1`,
    `app_version` 0.23.1. 0.23.0 restores it into an empty root with no warning, exit
    0; its `stats` and this version's on the source agree — 279 chats, fingerprint
    `b59f1ed90fe36c40`; 0.23.0 then starts on it (exit 0).
  - *0.22.0's own data*: 0.22.0 restores the stage-1 build's pre-migration backup of
    2026-10-29 (manifest `chat 7`) — the warning, *"…created by a newer version of
    mindfork (0.22.0)"*, then exit 0 and 278 chats at 6. The root is copied for the
    control.
  - *This version on it, and back*: this version starts on that root (`mindfork
    import` with an empty file) — exit 0, all 278 chats stamped 7, a `pre-migrate-*.zip`
    whose manifest says `chat 6`, `app_version` 0.23.1. 0.22.0 restores it into an
    empty root with **no warning**, exit 0: 278 chats at 6, fingerprint
    `015d8483add3e6f4`.
  - *Control*: 0.23.0 starts on the copy of the same root; its `pre-migrate-*.zip`
    says `chat 7`, and 0.22.0 restoring it warns, *"…(0.23.0)"*, as the CHANGELOG of
    0.23.0 told.
  - The copies of the dev data held real chats and were deleted afterwards.
- **No rehearsal.** `git diff v0.23.0 -- .github packaging tools` is empty.
  `release_guard.py --tag v0.23.1` accepts the tag; `cargo deny check`: ok.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 852 (`c5eadd9b`, 01:15:28Z) and set `v0.23.1` on `c5eadd9b`,
    which was `origin/main`.
  - `release.yml` (run 41154519750) was green in all eight jobs in **12 min 20 s**
    (0.23.0: 17 min 13 s). Windows took the longest at 11 min 00 s, then macOS
    10 min 30 s, Linux 10 min 03 s, and the demo 3 min 01 s.
  - It left a draft that was not a prerelease, with fifteen assets — the same set as
    0.23.0's. Every downloaded file matched `sha256sums.txt`, fourteen of fourteen. Its
    notes were the `[0.23.1]` section line for line, with the workflow's footer below
    (31 lines).
  - **`install.sh` and the six animation files are 0.23.0's byte for byte** — nothing
    the reel shows moved.
  - **The released archives.** The Windows zip has 48 entries, as 0.23.0's; its
    `mindfork.exe` says `mindfork 0.23.1`, its `PRIVACY.md` is effective 2026-10-30.
    The macOS archive's `mindfork` is a 64-bit Mach-O for arm64 (`cf fa ed fe`, CPU
    type `0x0100000c`), mode 0755. Not run: there is no Mac here.
  - **Attestations** verify for the three archives, the installer and `install.sh`; a
    scratch file exits 1.
- **The release's subject, on the released binary.** The rubric's four arms again, with
  the zip's `mindfork.exe` in place of the debug build and the same published 0.23.0
  and 0.22.0:
  - *0.23.0 on its backup*: `mindfork backup` of a fresh copy of the dev root (280
    chats now, at 7) writes `chat 7`, `app_version` 0.23.1; 0.23.0 restores it with no
    warning, and both `stats` say 280 chats, fingerprint `f1d56eef01238b43`; 0.23.0
    starts on it (exit 0).
  - *The way back*: on 0.22.0's root (its restore of the 2026-10-29 pre-migration
    backup — the old warning, 278 chats at 6), the released binary stamps all 278 chats
    7 and leaves a `pre-migrate-*.zip` saying `chat 6`; 0.22.0 restores it with **no
    warning**, 278 chats at 6, fingerprint `015d8483add3e6f4`.
  - *Control*: 0.23.0's `pre-migrate-*.zip` of the same root says `chat 7`, and 0.22.0
    warns on it.
  - The copies of the dev data held real chats and were deleted afterwards.
- **The interface**, in `console_probe` on the zip's binary (each scenario on data of
  its own): `first-frame` (8 checks), `full-mode` (13), `keys` (18) and `small-window`
  (83) passed on their first run, every output kept this time.
- **Not run this time**: a live turn on the released binary; the installer and the
  packages beyond what their jobs install.
- **Published, and the numbers of it.**
  - **Published at 01:49:03Z by the owner** (immutable), 20 min 29 s after the draft's
    assets were up (01:28:34Z).
  - `crates-io.yml` (run 41157136962) ran 01:49:05Z → 01:52:13Z. `mindfork 0.23.1` was
    on the registry at 01:52:06Z (4 918 868 bytes), **3 min 03 s** after the
    publication (0.23.0: 2 min 34 s).
  - `Site` (run 41157372775) started 2 s after `crates.io` completed and deployed at
    01:52:46Z — **3 min 43 s after the publication** (0.23.0: 3 min 23 s). The hold on
    the merge had shown as before (run 41154457165): "Is this version out?" green, the
    build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-23-1/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.23.1"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - `releases/latest` resolves to `v0.23.1`, and its `install.sh` is the draft's;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
- **The package managers.** `aur.yml` (run 41157136921) built and installed
  `mindfork-rs-bin` 0.23.1 (`installed: mindfork 0.23.1`) and stopped at its notice,
  because there is no key. At 01:53Z, Scoop's bucket and the tap's formula still named
  0.23.0; their schedules (`20 */4`, `23 */6`) next fire at 04:20Z and 06:23Z. Neither
  was waited for.

### Post-M9: the screenshots' search icon on Linux — DejaVu Sans Mono as a fallback (done)

**Why.** On an Ubuntu 24.04 machine with the fonts the release job installs
(`fonts-jetbrains-mono`, `fonts-dejavu-core`, `fonts-wqy-microhei`),
`tools/screenshots.py` printed `WARNING: no font covered: ⌕` and drew the chat
list's search icon (U+2315, `theme.rs`'s `search`) as tofu in
`chat-list-{dark,light}-en.png`. JetBrains Mono, DejaVu Sans and WenQuanYi Micro
Hei all lack it; Segoe UI Symbol has it, so the committed images — rendered on
Windows — were never wrong. On Linux only DejaVu Sans Mono covers it
(`fc-list ':charset=2315'`), and it ships in the same `fonts-dejavu-core` package
but was not in `FALLBACKS`.

**What.** `/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf` joins
`FALLBACKS`, after DejaVu Sans, so it is consulted only for what every face above
it lacks. `tools/demo_reel.py` imports the same list.

**Checked on that machine.**
- Before: the warning, and the icon a box. After: no warning, the icon drawn.
- Against the render before the change, only the icon's cell moved (a 12×17 px
  box in each of the two chat-list PNGs); the other eight PNGs and all ten SVGs
  are byte-identical, and the SVGs equal the committed ones.
- The demo reel (`dump_demo_reel`, then `tools/demo_reel.py`, exit 0 in 20 s):
  all six GIF/WebP files byte-identical with and without the change.
- The committed PNGs are not regenerated: they are the Windows renders, and the
  Linux faces differ from Segoe UI Symbol by a few hundred pixels per image on
  the other fallback icons (`▤ ⚙ ▸ ✦`).

No Rust changed and no live stack is involved; the test count is unchanged.

### Release 0.24.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.24.0`:
  - `Cargo.toml` `0.23.1 → 0.24.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.24.0] — 2026-11-08` under a lead paragraph,
    "Stories"; the **Data** section put in the order a user needs it — the schema step,
    what was measured (below), the stories in backups with the way back measured, the
    settings field — a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it;
  - the privacy policy, which had no word of stories (below): `PRIVACY.md`, its Russian
    translation, the site's page and both privacy RTFs.

  Since `v0.23.1`, the pull requests with behaviour:
  - the Fabula track (855–898): the story tools, `story_create`, `story_continue` and
    `story_status`, behind *Stories (experimental)*, off by default — PR 7 (866) put
    stories in the data, backups and `stats`, PR 8 (869) the run in the background and
    `CHAT_SCHEMA` 7 → 8, PR 15 (895) the tools on B0, and PR 16 (896) removed F, the
    simulation, once M3's judging had chosen B0 (docs/journal/stories.md);
  - 863, thinking off reaching Claude (in the simulation's pull request), and 859/864,
    the reply's schema on every wire;
  - 866's fix, a restore that wrote over the copy it was restoring;
  - 870, a file in `chats/` that holds no chat no longer stopping the start;
  - 881, the line-break key as a setting (docs/journal/ui-input.md).

  The rest moved no behaviour: the dependency groups (860–862: twelve minor and patch
  updates, `rusqlite` 0.41.1, `rodio` 0.23.0), two actions' pins (867, 868), the
  screenshots' fallback font (878), the remote dev machine's documents (877, 879), and
  the track's research, runs and judging (854, 855, 880, 884, 888–894, 897, 898).
- **A MINOR**: a track of features, §6's rule for `0.x`. One schema constant moved:
  `CHAT_SCHEMA` 7 → 8 (869); `STORY_SCHEMA` and `STORY_CALLS_SCHEMA` are new at 1, for
  files no earlier version writes.
- **The `Data` rubric, by measurement.** Since `v0.23.1` three things are stored that
  0.23.1 never wrote: `RunKind::Story` in a chat file, the reason for chat schema 8;
  `interface.newline_key` with `NewlineKey`, a field new in this release, so the ledger
  names it at settings schema 7 with no step; and `stories/` with the manifest's `story`
  number. Run on the droplet (Ubuntu 24.04) with **the published 0.23.1** — the Linux
  archive downloaded from its release, matching `sha256sums.txt` — beside a debug build
  of this branch; each binary pointed at a root by a `defaults.json` of mode `path`, the
  start made by `mindfork import` with a bare `mindfork-import` document, and the stored
  files hashed before and after. 0.23.1's own root: 0.23.1 imported a profile and five
  chats from a seed document, with the six golden chat files (v1–v7) beside them, which
  it stepped to 7 — eleven chat files at 7; `stats` counts five chats (the golden files
  belong to no profile there), fingerprint `a605ef150b3b70fe`.
  - *The settings field*: that root given `interface.newline_key = "ctrl_j"`. 0.23.1
    starts (exit 0) and rewrites `settings.json` without the field; the other 25
    sections are the same, compared one by one.
  - *Forward*: this version on 0.23.1's root — exit 0, all eleven chat files stamped 8,
    one `pre-migrate-*.zip` whose manifest says `settings 7, profiles 1, chat 7, db 1,
    story 0`, `newline_key` written as `auto`, and `stats` with the same counts and
    fingerprint.
  - *Back, on what it migrated*: 0.23.1 refuses with *"Data (…/chats/274e925c-….json)
    was created by a newer version of mindfork (schema 8, supported 7). Update the app
    or restore a backup."*, exit 1, all 26 stored files byte for byte as they were. Its
    `stats` (exit 0) counts what it can read and says a newer version wrote the data.
  - *The way back*: 0.23.1 restores that pre-migration backup into an empty root with
    **no warning**, exit 0 — eleven chat files at 7, fingerprint `a605ef150b3b70fe` —
    and starts on it (exit 0).
  - *Stories*: the fixture root of `write_a_data_root_with_stories` (`#[ignore]`) — two
    stories, one in a deleted chat, two chats at 8, and two files in `chats/` that are no
    chat. This version's `stats`: 2 stories, 1 deleted, 3 of 4 chapters accepted, one
    question waiting, fingerprint `1724073eee0657d7`; its `backup` packs both story
    files and no call log, manifest `chat 8, story 1`. 0.23.1's `stats` of the archive
    leaves the stories out, with the newer-version note; its `restore` into an empty root
    warns *"…holds data newer than this version of mindfork reads (chats/*.json: schema
    8, supported 7); it was created by version 0.24.0…"*, unpacks both story files, and
    the start then refuses as above.
  - *Going back after writing stories*: this version started on a copy of that root
    (exit 0; its log names both non-chat files as skipped, 870's fix), then 0.23.1
    restored its own pre-migration backup over it — exit 0, a `pre-restore-*.zip` first,
    and `stories/` left as it was, both files in it. 0.23.1 starts (exit 0), with its
    fingerprint `a605ef150b3b70fe`, and its `backup` holds no entry under `stories/`.
    This version on that root again: exit 0, `stats` counts the two stories and names
    both as under a chat the copy holds no readable file of. The CHANGELOG's sentence on
    the way back said 0.23.x "restores a backup with stories"; it does, and then refuses
    to start, since such a backup's chats are at 8 — so the item now says what the way
    back, the pre-migration backup, does.
  - *The droplet's dev root*, a copy (one chat at 8, `newline_key` `shift_enter`, written
    by this branch's builds): 0.23.1 refuses as above, exit 1, all 7 stored files as
    they were; this version starts on it and rewrites only `settings.bak`.
  - The copies were deleted afterwards.
- **Found on the way: the privacy policy had no word of stories.** Its §2 lists every
  file the app keeps and whether it holds your conversations, §7 what a backup holds, and
  §3 the requests the app makes that you did not type; none of them named `stories/`,
  `story-logs/` — every request and reply of a story's run, kept for replay — or a
  chapter's fifty requests in the background. Two rows, a clause in each paragraph, the
  effective date `2026-10-30 → 2026-11-08`, and the same in the Russian translation;
  `site_legal_pages.py` and `wizard_rtf.py` regenerated the site's page and the
  installer's two privacy RTFs (docs/lessons.md §1). Nothing the app sends changed: a
  story's requests go to the chat's own provider.
- **No rehearsal.** `git diff v0.23.1 -- .github packaging tools` holds two actions'
  pins (`taiki-e/install-action` 2.88.1, `SonarSource/sonarqube-scan-action` 8.4.0),
  the screenshots' fallback font, and this PR's two RTFs — as for 0.23.0.
  `release_guard.py --tag v0.24.0` accepts the tag and cuts 103 lines of notes. Not run
  here: `cargo deny check` and `zola build`, neither installed on the droplet — the
  audit and the site's build run on this PR, which touches `Cargo.toml`, `Cargo.lock`
  and `site/`, and `packaging.yml` compiles the installer with the new RTFs.
- **Tests:** 4714 unit tests green, 307 `#[ignore]` — unchanged; the release adds no
  code.
- **The draft — not checked before the publication.** The owner merged 899
  (`a73569d2`, 12:40:35Z) and set `v0.24.0` on `a73569d2`, which was `origin/main`.
  - `release.yml` (run 42481575090) was green in all eight jobs in **15 min 32 s**
    (0.23.1: 12 min 20 s). Windows took the longest at 14 min 04 s, then macOS
    11 min 04 s, Linux 10 min 45 s, and the demo 4 min 25 s.
  - The draft's assets were up at 12:58:57Z, and it was published 8 min 01 s later,
    before the agent had looked at it: §6 step 5's checks below were run on the
    **published** release, a few minutes after it went out. Nothing in them would have
    held it back; had something, the release is immutable, and the way out would have
    been a 0.24.1.
- **The published release, checked as the draft would have been.**
  - Not a prerelease, immutable, fifteen assets — the same set as 0.23.1's. Every
    downloaded file matched `sha256sums.txt`, fourteen of fourteen. Its notes are the
    `[0.24.0]` section line for line (103 lines), with the workflow's footer below.
  - **`install.sh` and the six animation files are 0.23.1's byte for byte** — nothing
    the reel shows moved.
  - **The released archives.** Linux: 49 entries, the same list as 0.23.1's; its
    `mindfork` says `mindfork 0.24.0`, and its `PRIVACY.md` and `PRIVACY.ru.md` are
    effective 2026-11-08 and name `story-logs/`. The Windows zip: 48 entries, the same
    list as 0.23.1's, its `PRIVACY.md` effective 2026-11-08. macOS: 49 entries, the same
    list; its `mindfork` is a 64-bit Mach-O for arm64 (`cf fa ed fe`, CPU type
    `0x0100000c`), mode 0755. Not run: there is no Mac here.
  - **Attestations** verify for the three archives, the installer and `install.sh`; a
    scratch file exits 1.
- **The schema step, both ways, on the released binary** (§6 step 5's rule for a release
  that moves a schema constant). The Linux archive's `mindfork` in place of the debug
  build, beside the published 0.23.1, on 0.23.1's own root of the rubric:
  - *Forward*: exit 0, all eleven chat files stamped 8, a `pre-migrate-*.zip` whose
    manifest says `settings 7, profiles 1, chat 7, db 1, story 0`, `newline_key` written
    as `auto`; `stats`: five chats, fingerprint `a605ef150b3b70fe`, as before the step.
  - *0.23.1 on what it wrote*: refuses at start, *"…created by a newer version of
    mindfork (schema 8, supported 7)…"*, exit 1; all 26 stored files byte for byte as
    they were.
  - *The way back*: 0.23.1 restores that `pre-migrate-*.zip` into an empty root with no
    warning, exit 0, fingerprint `a605ef150b3b70fe`.
  - *870's fix*: the same root with a `{}` dropped into `chats/` — 0.23.1 stops with
    *"Migrating …/notes.json produced an unparseable result … This is a migration bug"*,
    exit 1; the released binary starts (exit 0) and leaves the file as it was.
- **Not run this time**: the interface on the released binary (`console_probe` drives a
  Windows console, and this check ran on the droplet), a live turn, a story run by it;
  the installer and the packages beyond what their jobs install.
- **Published, and the numbers of it.**
  - **Published at 13:06:58Z by the owner** (immutable).
  - `crates-io.yml` (run 42483398710) ran 13:07:01Z → 13:09:40Z. `mindfork 0.24.0` was
    on the registry at 13:09:30Z (5 167 391 bytes), **2 min 32 s** after the
    publication (0.23.1: 3 min 03 s).
  - `Site` (run 42483616901) started 2 s after `crates.io` completed and deployed at
    13:10:27Z — **3 min 29 s after the publication** (0.23.1: 3 min 43 s). The hold on
    the merge had shown as before (run 42481363650): "Is this version out?" green, the
    build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-24-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.24.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - the privacy page is effective 2026-11-08 and names `story-logs/`;
    - `releases/latest` resolves to `v0.24.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
- **The package managers.** `aur.yml` (run 42483398610) built and installed
  `mindfork-rs-bin` 0.24.0 (`installed: mindfork 0.24.0`) and stopped at its notice,
  because there is no key. At 13:10Z, Scoop's bucket and the tap's formula still named
  0.23.1. Neither was waited for.

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan`, `link_check`,
`doc_index_check`, `layer_check`, `list_scroll_check`, `claude_md_chart --check`,
`wizard_rtf --check`, `site_legal_pages --check`, `site_llms_txt --check`,
`indexnow --check`, `actions_pin_check`, and the release guard's and the site gate's
self-tests clean.

### Release 0.25.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.25.0`:
  - `Cargo.toml` `0.24.0 → 0.25.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.25.0] — 2026-11-09` under a lead paragraph,
    "Faster backups, and pictures pasted by name"; a **Data** section, measured (below);
    one sentence of *Changed* corrected by the measurement; a fresh `[Unreleased]`, and
    the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it;
  - the privacy policy (below): `PRIVACY.md`, its Russian translation, the site's page
    and both privacy RTFs.

  Since `v0.24.0`, the pull requests with behaviour:
  - the pasted-image track (907–910): a copied picture file pasted and the SSH refusal
    (907), a name for a pasted image behind `images.name_pasted` (908), the Wayland
    clipboard read and written directly (909), a refusal for a clipboard that will not
    open (910) (docs/journal/ui-input.md);
  - the backup track (912–920): the pool of threads with `backup.compression` and
    `backup.threads` (912), the entries' dates (916), a restore that compacts only what
    has space to give back (918), the database compacted in memory (919), a big entry
    deflated in chunks with its AE-2 written by hand (920) (docs/journal/storage.md);
  - 903, each database's schema created in one transaction — found by the Windows
    tests' times, and with no CHANGELOG item of its own until this PR's Data section;
  - 904, the story settings in Russian as *rasskaz*.

  The rest moved no behaviour: 0.24.0's published record (900), CI (901, 902), two
  Sonar findings closed in code (905), two actions' pins (913, 914), the research and
  the Windows measurements (906, 911, 915, 917, 921, 922), and the Fabula article on
  the site (923).
- **A MINOR**: features, §6's rule for `0.x`. **No schema constant moved** — the
  manifests of a 0.24.0 backup and a 0.25.0 backup of the same root both say
  `settings 7, profiles 1, chat 8, db 1, story 0`.
- **The `Data` rubric, by measurement.** No new value of a stored enum: what 0.24.0
  never wrote is two settings fields, one settings section, a picture name with a
  slash in it, and the archive's new shape. Run on the droplet (Ubuntu 24.04) with **the
  published 0.24.0** — the Linux archive downloaded from its release, matching
  `sha256sums.txt` — beside a debug build of this branch; each binary pointed at a root
  by a `defaults.json` of mode `path`, the start made by `mindfork import` with a bare
  `mindfork-import` document, and the stored files hashed before and after. The root:
  0.24.0 imported a profile and two chats from a seed document; `stats` fingerprint
  `141111e00d3c2544`.
  - *Forward*: this version on 0.24.0's root — exit 0, no `pre-migrate-*.zip`, the chats,
    `profiles.json`, `data.db` and `cache.db` byte for byte as they were; `settings.json`
    rewritten with `backup: {compression: 6, threads: 0}` and `images.name_pasted:
    false`, nothing else in it changed, its old content as `settings.bak`.
  - *The settings back*: that root given `images.name_pasted = true` and
    `backup = {compression: 9, threads: 2}`. 0.24.0 starts (exit 0) and rewrites
    `settings.json` without `backup` and without `name_pasted`; the other 24 sections
    are the same, compared one by one. The CHANGELOG says so.
  - *A pasted picture's name*: a chat file of that root (schema 8) given a user message
    with two images named `clipboard/sunset-lake.png` and `clipboard-2.png`, sources
    `clipboard:<uuid>`, a 1×1 PNG each — the shape 908's tests pin, written by hand,
    since a paste needs a terminal. 0.24.0's `stats` counts 2 images, fingerprint
    unchanged; its start exits 0 and leaves the file byte for byte.
  - *Backups*: the root's `data.db` grown to 49.4 MB with a filler table of 12 000 rows
    (sha-256 of the rows `177b7fa78024ce2f…`), past `CHUNKED_FROM` (16 MiB), so this
    version packs it in chunks. Its `backup`, plain and with a password: 8 entries each,
    dated, 21.1 MB, 0.35 s and 0.41 s. **0.24.0**: `stats` of each archive (exit 0) —
    2 chats, 2 images, fingerprint `141111e00d3c2544`, *"Created … by mindfork 0.25.0"*,
    no newer-version note; `restore` of each into an empty root (exit 0, no warning, its
    own "Compacting the database…"); a start on each (exit 0); the same fingerprint,
    the filler's 12 000 rows with the same digest, `integrity_check` ok. The restored
    files are dated at the restore, as 0.24.0 always did.
  - *This version on 0.24.0's archive*: 0.24.0's `backup` with a password (entries dated
    1980-01-01, as the fix says); this version restores it into an empty root (exit 0),
    same fingerprint, rows and digest — and **does not** compact it again, since 0.24.0
    packed a `VACUUM INTO` copy too: no free page, no `-wal`
    (`restored_db_needs_compaction`). The *Changed* item said "archives from older
    versions … are still compacted"; backups have held the database compacted since
    0.9.5 (`741cfa36`), so the item now says older archives skip the step too, and only
    a database with space to give back is compacted.
  - *Its own archive, over existing data*: exit 0, a `pre-restore-*.zip` first, the same
    fingerprint, rows and digest, and the files given their dates back (`profiles.json`
    21:55:12, as in the source).
  - *An encrypted archive's dates*: `zipinfo` and Python's `zipfile` read each entry's
    date without the password (AE-2 encrypts the data, not the headers), as they read
    the names and sizes — a sentence the privacy policy's §7 now carries.
  - The copies were deleted afterwards.
- **Found on the way: the privacy policy had no word of naming a pasted picture.** §3.1
  lists the requests the app makes that you did not type, and §4 what is off until you
  turn it on; `images.name_pasted` is both — the picture goes to the chat's model once
  more as it is pasted — and 908 added it to neither. A clause in §3.1, a line in §4,
  "modification dates" in §7's list of what an encrypted backup leaves readable, the
  effective date `2026-11-08 → 2026-11-09`, and the same in the Russian translation —
  where the stories' rows and clauses also took 904's *rasskaz*, the word the
  interface now uses (*Instrumenty dlya rasskazov*). `site_legal_pages.py` and
  `wizard_rtf.py` regenerated the site's page and the installer's two privacy RTFs
  (docs/lessons.md §1). Nothing the app sends changed: the naming request goes to the
  chat's own provider and is off by default.
- **No rehearsal.** `git diff v0.24.0 -- .github packaging tools` holds `ci.yml` (901,
  902, 903), two actions' pins in `packaging.yml` and `release.yml`
  (`taiki-e/install-action` 2.90.2), `link_check.py` (905), and this PR's two RTFs.
  `release_guard.py --tag v0.25.0` accepts the tag and cuts 107 lines of notes.
  Not run here: `cargo deny check` and `zola build`, neither installed on the droplet —
  the audit and the site's build run on this PR, which touches `Cargo.toml`,
  `Cargo.lock` and `site/`, and `packaging.yml` compiles the installer with the new
  RTFs.
- **Tests:** 4790 unit tests green, 310 `#[ignore]` (Linux) — unchanged; the release adds
  no code. CLAUDE.md's status line said 4789 and 317, a count that had drifted from the
  storage journal's last entry (4790, 310); it now says what this run measured.
- **The draft — not checked before the publication, again.** The owner merged 924
  (`e9d03dc2`, 22:38:06Z) and set `v0.25.0` on `e9d03dc2`, which was `origin/main`.
  - `release.yml` (run 42713781347) was green in all eight jobs in **18 min 40 s**
    (0.24.0: 15 min 32 s). Windows took the longest at 17 min 29 s, then macOS
    14 min 56 s, Linux 8 min 51 s, and the demo 5 min 20 s.
  - The draft was up at 22:57:50Z and was published 23 min 34 s later, by accident and
    before the agent had looked at it. So §6 step 5's checks below ran on the
    **published** release, with a 0.25.1 as the way out had one failed. None did.
- **The published release, checked as the draft would have been.**
  - Not a prerelease, immutable, fifteen assets — the same set as 0.24.0's. Every
    downloaded file matched `sha256sums.txt`, fourteen of fourteen. Its notes are the
    `[0.25.0]` section line for line (107 lines), with the workflow's footer below.
  - **`install.sh` and the six animation files are 0.24.0's byte for byte** — nothing
    the reel shows moved.
  - **The released archives.** Linux, Windows and macOS: 49, 48 and 49 entries, the
    same lists as 0.24.0's. The Linux `mindfork` says `mindfork 0.25.0`; the Windows
    `mindfork.exe` is a PE32+ for x86-64; the macOS `mindfork` a 64-bit Mach-O for arm64
    (`cf fa ed fe`, CPU type `0x0100000c`), mode 0755. Each archive's `PRIVACY.md` is
    effective 2026-11-09 and names the pasted-picture request and an encrypted
    backup's readable dates, and so does each `PRIVACY.ru.md`. Not run: there is no Mac
    here.
  - **The packages**: the `.deb` is `mindfork-rs 0.25.0-1 amd64` and its binary says
    `mindfork 0.25.0`; the Arch package's `.PKGINFO` says `0.25.0-1 x86_64`; the `.rpm`
    is named so (no `rpm` here to read it).
  - **Attestations** verify for the three archives, the installer and `install.sh`; a
    scratch file exits 1.
- **The Data rubric again, on the released binary.** The Linux archive's `mindfork` in
  place of the debug build, beside the published 0.24.0, the same scenarios on a fresh
  root (fingerprint `7909d8c84a6fe31b`):
  - *Forward*: exit 0, no `pre-migrate-*.zip`, only `settings.json` rewritten — with
    `backup {6, 0}` and `name_pasted: false` — and its old content as `settings.bak`.
  - *The settings back*: 0.24.0 starts (exit 0) on `name_pasted = true`,
    `backup = {9, 2}` and saves without both; 24 of the 26 sections unchanged.
  - *Pasted names*: 0.24.0 counts both images, the same fingerprint, and its start
    leaves the chat file byte for byte.
  - *Backups*, `data.db` at 49.4 MB with the filler: the released `backup` plain and
    with a password, manifest `settings 7, profiles 1, chat 8, db 1, story 0`, every
    entry dated — read by `zipinfo` without the password. 0.24.0's `stats` and
    `restore` of each: exit 0, no warning; its start exit 0; the same fingerprint, the
    12 000 rows with digest `177b7fa78024ce2f`, `integrity_check` ok.
  - *0.24.0's archive*: the released binary restores it (exit 0), with no compaction
    line, the same fingerprint and rows. Its own archive over existing data: exit 0, a
    `pre-restore-*.zip` first, the same data, `profiles.json` dated 23:25:00 for a
    source of 23:25:01 (the DOS two-second step).
  - The copies were deleted afterwards.
- **The interface on the released binary**, for the first time on the droplet:
  `mindfork demo` in a pseudo-terminal of 110×34, read back with `pyte`. The demo chat
  draws — the table, the decision tree, `note_save`'s card, the input box and the
  status bar — and `Ctrl+P` → *Data* shows *Backup password*, *Compression level 6* and
  *Threads 0*. Not run: a live turn, `/image paste` (no clipboard on the droplet), the
  installer and the packages beyond what their jobs install.
- **Published, and the numbers of it.**
  - **Published at 23:21:24Z by the owner** (immutable).
  - `crates-io.yml` (run 42719788094) ran 23:21:26Z → 23:24:23Z. `mindfork 0.25.0` was
    on the registry at 23:24:18Z (5 233 806 bytes), **2 min 54 s** after the
    publication (0.24.0: 2 min 32 s).
  - `Site` (run 42720188471) started 3 s after `crates.io` completed and deployed at
    23:25:05Z — **3 min 41 s after the publication** (0.24.0: 3 min 29 s). The hold on
    the merge had shown as before (run 42713638531): "Is this version out?" green, the
    build and the deploy skipped.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-25-0/`;
    - the home page's and the install page's structured data say
      `"softwareVersion": "0.25.0"`;
    - the blog's index, `/llms.txt`, the Atom feed and the sitemap list the post;
    - the privacy page is effective 2026-11-09 and names the pasted-picture request;
    - `releases/latest` resolves to `v0.25.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
- **The package managers.** `aur.yml` (run 42719787851) built and installed
  `mindfork-rs-bin` 0.25.0 (`installed: mindfork 0.25.0`) and stopped at its notice,
  because there is no key. At 23:27Z, Scoop's bucket and the tap's formula still named
  0.24.0. Neither was waited for.

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan` (+ its
self-test), `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`,
`claude_md_chart --check`, `wizard_rtf --check`, `site_legal_pages --check`,
`site_llms_txt --check`, `indexnow --check`, `actions_pin_check`, and the release
guard's, the site gate's and the AUR renderer's self-tests clean.

### Post-M9: the demo's profile is in the language of its content (done)

- **Why** (branch `fix/demo-profile-language`). The owner, trying the web demo's probe
  (branch `spike/web-demo-v86`), opened Settings → Profiles and read Russian as the
  *Framework language*, over an English system message. It is the fixture's defect, not
  the page's: `mindfork demo` says the same in any terminal.
- **The cause.** A profile's `language` is the language of its memory — the scaffold the
  model reads, axis A of [docs/history/i18n.md](../history/i18n.md) — and its `Default`
  is Russian on purpose: that is what a `profiles.json` older than the field holds.
  `Profile::new` leaves the default, the settings' "new profile" path overrides it, and
  `features::demo::profile()` did not. The showcase is English throughout, and the
  profile is locked to its language once it has data, so the demo could not even be
  corrected from its own settings.
- **The fix** is one line in the fixture, `p.language = Lang::En`, and a test that holds
  it to the content: the profile's language is the one the seeded `note_save` card's
  result was produced in, with a control arm that a new profile's default is not it.
- **Nothing drawn changed**: the committed stills and the reel's frames pass their
  drift gates as they were — none of them shows the Profiles section.
- **Tests**: 4791 unit tests green (+1), 310 `#[ignore]`. A pure fixture change: no live
  run needed.

### Post-M9: block elements drawn as parts of their cells — the stills and the animation without lines in their bars (done)

- **Why** (branch `fix/screenshot-block-glyphs`). The owner saw thin breaks between
  the rows of solid bars — the accent bar down a message (`▌`), a scrollbar's thumb
  (`█`) — in the PNG screenshots and in the animation, the same breaks the web demo's
  terminal had ([web-demo.md §14.7](../research/web-demo.md)). The roadmap carried the
  renderer's half.
- **Measured, three places, one tool** (`tools/screenshots.py`; `tools/demo_reel.py`
  draws with its cells):
  - *The raster* (the PNGs, the GIF, the WebP). A cell is the face's metrics rounded
    to whole pixels — 19 × 43 at the default 16 px drawn twice the size — and the
    typeface draws `█` to its own line height, 42.24: it inks 42 of the cell's 43
    rows, the top one left to the background. Every bar had the line: 12 of 12 in the ten stills, a
    pixel off the bar's colour by up to 112 of 255; 691 of 691 across the three
    reels' 266 frames. Box-drawing lines do not have it — their glyphs overhang the
    cell on purpose (`│` inks rows −3 to 46) and overlap.
  - *The SVG* (the stills mindfork.io inlines). No rounding there — a row is exactly
    the face's line height — and the bars broke all the same in a browser: every row
    was a `<text>` of its own, each antialiased by itself, and two half-covered edges
    that meet between pixels let the canvas through. Headless Chromium at real
    display scales of 100 %, 125 % and 150 %: 17 of 18 bars seamed in each theme, up
    to 198 of 255 on the home page's hero at 150 % and 175 on the gallery's
    half-size pictures at 100 %.
  - *The SVG's backgrounds* had the second defect too: a `<rect>` per row, so a
    background over four rows showed three faint lines (3–7 of 255, where the
    background is some 20 from the canvas).
- **The fix.** A block element (U+2580–U+259F but the three shades, which are
  patterns) is not set from the typeface: `BLOCKS` names the parts of the cell each
  fills, in eighths. The raster fills them as rectangles whose edges fall on the same
  pixel for the part that ends there and the one that starts (`eighth`). The SVG
  writes everything of one colour as one `<path>` — backgrounds, then block elements
  over them — after joining boxes that meet along a whole side (`joined`, across and
  then down): a bar down thirty rows is one box with no edge inside it, and so is a
  background over four. To the SVG's text a block element is the space it stands in.
- **What it does not touch.** Box-drawing characters stay glyphs: measured
  continuous. The shades stay glyphs: the application draws none. The paint order of
  the SVG changed with the paths — all backgrounds, then all text, where it was row
  by row — and the browser's pictures differ from the old ones in the block cells and
  the cells with a background only (plus 24–30 px of antialiasing in the chat list's
  placeholder, whose run no longer starts with the cursor bar).
- **Verified.**
  - Stills: 12 bars, 0 with a line. The PNGs are Windows renders, so only the pixels
    the change moved were carried into them (lessons §1): they differ from the
    committed ones inside the block cells only, and from this machine's render in the
    fallback icons only.
  - Animation, played again with the current code and drawn before and after: 691
    bars in 266 frames, 0 with a line, GIF and WebP alike; nothing moved outside the
    block cells; the WebPs are 7–9 KB smaller; 20 s to draw, as before.
  - SVG, the site built twice with only the stills differing, both themes, three
    display scales: 0 bars and 0 backgrounds with a line (a bar's edge column reads
    1–3 of 255 off where the border's glyph shares the pixel).
  - Not seen: any browser but Chromium on Linux, and the owner's screen.
- **A wrong first reading, corrected.** The SVG was first called clean from one pixel
  column of one bar at two scales. Every column of every bar at three scales, and the
  gallery's reduced pictures, found it broken (lessons §3).
- **The guard.** `tools/screenshots.py --self-test`, needing Pillow and no font: each
  block element's parts against its Unicode name; a column of full blocks, of left
  halves and a row of lower halves inked to the pixel; pairs of parts that fill a
  cell between them with no pixel shared; a hidden and a reversed block; boxes joined
  across, down and around a corner; a frame's fills as paths; a block element absent
  from the text. Controls red: a block one pixel row short of its cell (seven arms),
  the full block missing from the table, boxes left unjoined. `media-tools.yml` runs
  it on pull requests that touch the media tools, with the hash-pinned packages the
  release draws with — `ci.yml`'s lint job has no Pillow.
- **When it shows.** The README's stills and the site's (a push that touches
  `assets/**` deploys the site) with the merge; the animation with the next release,
  whose `demo-reel` job draws it.
- **Tests**: no Rust changed — the unit tests and the dumps' drift gate are where they
  were. A pure tooling change: no live run needed.

### Release 0.26.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.26.0`:
  - `Cargo.toml` `0.25.0 → 0.26.0` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.26.0] — 2026-11-11` under a lead paragraph,
    "The interface in a browser tab"; the `/try/` item says this is the release that
    carries the demo, where it said "the first release that carries it"; a **Data**
    section, measured (below); a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it;
  - at the owner's word, after the first version of the PR: the privacy policy
    (`PRIVACY.md`, its Russian translation, the site's page, both privacy RTFs) and
    `install.sh` on Arch — both below.

  Since `v0.25.0`, the pull requests with behaviour:
  - the web demo track: its research and probe (926), the pipeline — the guest from
    pinned images, the manifest, the asset, the release's `web-demo` job (930) — and
    the page at `/try/` with the deploy that brings the asset (933)
    ([docs/research/web-demo.md](../research/web-demo.md),
    [website.md](website.md));
  - 928, the demo's profile in the language of its content;
  - 929, an HTTP client that builds on a system with no certificates — found by the
    web demo's guest, which has none;
  - 934, block elements drawn as parts of their cells: the stills now, the animation
    with this release.

  The rest is 0.25.0's published record (925).
- **A MINOR**: a track, §6's rule for `0.x`. **No schema constant moved** — the manifest
  of a backup this build made of an imported root says `settings 7, profiles 1,
  chat 8, db 1, story 0`, the numbers 0.25.0's entry records.
- **The `Data` rubric, by measurement.** Three commits touch `src/` since `v0.25.0`:
  the demo fixture's `p.language = Lang::En` (an existing value, in data `mindfork
  demo` seeds in a temporary folder), and `shared/net.rs` with its callers. None is
  under `src/entities` or `src/shared/storage`, and `stored_enums_tests.rs` is as
  tagged: no new value of a stored type, so there was no file for the previous
  release's binary to be run on. The section says the one thing: no data upgrade.
- **No rehearsal now — one was run for this pipeline.** `release.yml` is byte for
  byte what `v0.25.0-rc1` rehearsed (GO,
  [web-demo.md §13.6](../research/web-demo.md)); the owner deleted that draft, and
  the agent the tag at the owner's word. What the workflow *runs* changed after it,
  and each ran where it changed: `tools/web_demo/**` through `web-demo.yml` on 933's
  head (the release's own steps, 12 min, green); `tools/screenshots.py` drew the
  three reels here, and its self-test passed on the release's Python 3.13 with the
  pinned wheels (`media-tools.yml`); `packaging/` differs in `install.sh`'s Arch
  lines and the two privacy RTFs of this PR, which `packaging.yml` tries on it — the
  script's scenarios and a real install in five images, the installer compiled.
  `release_guard.py --tag v0.26.0` accepts the tag and cuts the `[0.26.0]` section
  as the notes.
- **What runs for the first time with this release: the site taking a web demo from a
  published release.** `tools/site_webdemo.py` lists the releases, downloads the
  asset, verifies its attestation under the deploy job's own token, and places it.
  Until now that road met a real release twice — none with the asset, and rc1's,
  passed over as format 1. A refusal there fails the deploy, and the post waits with
  it: nothing half-published, but nothing published either. So the draft's asset is to
  be taken down the same road by hand before the publication — downloaded, its
  attestation verified, placed, the site built around it — and the deploy watched
  after.
- **The site, built here** (Zola 0.23.6, with the local build's demo): 48 pages, the
  post at `/blog/mindfork-0-26-0/` linking `/try/`, `"softwareVersion": "0.26.0"` on
  the home and install pages, the post in the sitemap and the feed.
- **The privacy policy says what `/try/` is** — the owner's word, 2026-11-11; the
  first version of this PR left §9 alone and asked. §9 called the site static, with
  no analytics, cookies, forms or third-party embeds, and did not say that one page
  now runs a program in the visitor's tab. Two paragraphs, written from a
  measurement and not from the design: headless Chromium on the built page, **Start**
  pressed and a message typed and sent — 22 requests, every one to the page's own
  origin (and `blob:` objects the page makes for itself), no WebSocket; and before
  and after, no cookie, nothing in local or session storage, no IndexedDB database,
  no cache, no service worker. So: the demo's files come from the site's own
  origin, the emulated machine has no network, what is typed goes nowhere, nothing
  is kept in the browser, and closing or reloading the tab discards it.
  - **Found by that measurement's other half: the site does keep one thing.** The
    theme switch writes the choice to `localStorage` (`site/templates/base.html`),
    which §9 — "no cookies set by us" — never mentioned. A second paragraph says so:
    the theme, in local storage, only if the switch is used, sent nowhere.
  - Effective `2026-11-09 → 2026-11-11`; the same in the Russian translation;
    `site_legal_pages.py` and `wizard_rtf.py` regenerated the site's page and the
    installer's two privacy RTFs.
- **`install.sh` on Arch no longer refreshes the package lists** — the owner's word,
  the same day; the shape that broke `packaging.yml` (below), on a user's machine.
  When ALSA's or OpenMP's library is missing the script ran `pacman -Sy --needed
  alsa-lib` (or `gcc-libs`): lists refreshed, one package installed, the system left
  as it was. It now runs `pacman -S --noconfirm --needed …` — from the lists the
  system has, the package installs or it does not — and the line it names when it
  cannot is `sudo pacman -Syu <package>`, the system and the package in one
  transaction; a whole upgrade is the user's to start, so the script only names it.
  The refusal's reasons gained "or a system to upgrade first".
  - *Scenarios* (`install_test.sh`, 42 → 51 checks here): the OpenMP arms again with a stub
    `pacman`. The script takes the first manager it finds, and a stub cannot hide a
    real `apt-get`, so the others are taken off the PATH: a directory of links to
    everything on it but them. Asked for exactly `-S --noconfirm --needed gcc-libs`;
    never for a refresh (the control arm); a failed install goes on and names
    `pacman -Syu gcc-libs`; `--no-deps` asks nothing and names the same line.
    Against the script as it was, four of the nine arms are red.
  - *The consequence, said in `docs/install.md`*: on an Arch image whose lists are
    missing or behind the mirrors the script no longer installs the library by
    itself — it stops with exit 3 and the line. `packaging.yml`'s real install on
    `archlinux:latest` passes because its set-up step upgrades the image first,
    which is the state the script now asks for.
- **Found on the way: `packaging.yml` could not set up its Arch image.** The PR's
  first run was red in one job of twenty-three, `install.sh (archlinux:latest)`, in
  the job's own set-up step, before the script under test ran: `pacman -Sy
  --noconfirm --needed tar gzip curl libcap` ended with *"installing openssl
  (4.1.0-1) breaks dependency 'libcrypto.so=3-64' required by pacman"* — and by
  cryptsetup, libarchive, libldap, libngtcp2 and libsasl. The workflow last ran on
  0.25.0's release PR, two days before, and passed; Arch's repositories have moved
  to OpenSSL 4 since, and `-Sy` with a package is a partial upgrade: the lists
  refreshed, curl resolved against the new `openssl`, the image's own packages left
  on the old one. Both Arch steps of the workflow now run `-Syu` — the image whole,
  then the package (the package smoke's `alsa-lib` passed only because it pulls no
  `openssl`). `packaging/aur/check.sh` already did. Nothing of the release is
  involved: `release.yml` has no Arch container. **`install.sh` itself had the same
  shape on a user's machine** — first left on the roadmap as a decision about users'
  systems, then fixed here at the owner's word (above; lessons §10).
- **Tests:** 4796 unit tests green, 310 `#[ignore]` (Linux) — unchanged; the release
  adds no code. `cargo fmt --check` and `clippy -D warnings` clean. Not run here:
  `cargo deny check`, not installed on the droplet — the audit runs on this PR, which
  touches `Cargo.toml` and `Cargo.lock`.
- **The tag, and a draft without the demo.** The owner merged 935 (`6d448d97`,
  13:39:02Z) and set `v0.26.0` on it, which was `origin/main`. `release.yml` (run
  43031427548) ended green in 18 min 49 s — and **its `web-demo` job had failed**,
  which the workflow tolerates: the draft was made with fifteen assets, 0.25.0's
  set of names, and no `mindfork-webdemo.tar`.
  - *The cause.* `build_i686.sh` fetched ALSA's two i386 packages from Launchpad
    and nowhere else. curl sat on the first for 13 min 43 s — no time limit was
    set, and three retries were — and ended with exit 6: the name did not resolve.
    Measured from the droplet over the next twenty minutes: the system resolver
    answered `SERVFAIL` for `launchpad.net`, `launchpadlibrarian.net` and
    `archive.ubuntu.com`; Canonical's three name servers timed out; and
    `launchpad.net` by an address still in a public resolver's cache timed out
    too. Canonical's network was down, not this repository's pipeline.
  - *What a publication would have done*: the crate uploaded, which cannot be
    undone, and the site deployed with a post about a demo that `/try/` did not
    have. The owner was told not to publish before anything else was done.
  - *The fifteen assets, checked as §6 step 5 asks.* All fourteen files match
    `sha256sums.txt`; the notes are the `[0.26.0]` section line for line, with the
    workflow's footer. The Linux archive: 49 entries, 0.25.0's list; `mindfork
    --version` says `mindfork 0.26.0`; its `PRIVACY.md` is effective 2026-11-11 and
    names `/try/`. The Windows `mindfork.exe` is a PE32+ for x86-64 (48 entries);
    the macOS `mindfork` a Mach-O for arm64, mode 0755 (49 entries); both carry the
    new policy. The `.deb` is `mindfork-rs 0.26.0-1 amd64` and its binary says
    0.26.0; the Arch package's `.PKGINFO` says `0.26.0-1 x86_64`. `install.sh` is
    the tag's file, byte for byte, with the Arch fix. Attestations verify for the
    three archives, the installer and `install.sh` — built by `release.yml` at
    `refs/tags/v0.26.0`, commit `6d448d97` — and a scratch file exits 1.
  - *The animation.* The reels played here from the tag and drawn here are the
    release's, pixel for pixel, in all 266 frames; 691 bars, none with a line, GIF
    and WebP alike.
  - *The released binary*: a backup it makes records `settings 7, profiles 1,
    chat 8, db 1, story 0`; `mindfork demo` in a pseudo-terminal of 116×44, read
    back with `pyte`, draws the demo chat, `F1` opens "About · mindfork v0.26.0",
    `Ctrl+Q` ends it.
- **The fix: three places to fetch a pinned package from** (branch
  `fix/web-demo-package-sources`). The two files, with the pinned hashes, were on
  kernel.org's, MIT's and Princeton's mirrors and on Azure's all through the
  outage. `build_i686.sh` now tries Launchpad, then `mirrors.edge.kernel.org`,
  then `mirrors.mit.edu`; each answer is checked against the pin, each source given
  one try and a minute at most, a wrong file passed over like a missing one. Run alone
  during the outage, the script's own function took both packages from kernel.org
  in 5 s each; with a hash no file has, it passed over all three, exited 1 and left
  nothing behind. `web-demo.yml` runs the release's steps on the fix's pull request
  (lessons §10).
- **The outage reached the runners while the fix was on its pull request.** At
  13:42Z the release's jobs still had their package lists — `apt-get download`
  answered from Azure's mirror in the same second the Launchpad fetch began to hang.
  By 14:12Z, on the fix's pull request (936), `apt-get update` itself could not
  resolve `azure.archive.ubuntu.com` — a name in Canonical's zone — and every Linux
  job that installs a package timed out at its five minutes: the lint job, the Linux
  tests, the coverage job, `web-demo.yml`. So for the length of the outage no Linux
  job of this repository can pass, a re-run of the release's failed job would stop
  one step earlier than it did, and a new tag would lose its Linux build, which is a
  gate. The fix removes the Launchpad dependency; the archive's is every job's and is
  not this change's to remove. **0.26.0 waits for Canonical**: then the incomplete
  draft is deleted and the failed jobs of run 43031427548 are run again — the tag
  stays where it is — or, if Launchpad is the last to return, the fix is merged and
  the tag moved to it.
- **Canonical came back in pieces, and the tag did not have to move.** The owner's
  word was to delete the incomplete draft and run the failed jobs again; the draft
  went at 14:33Z, the tag stayed, and the jobs waited.
  - The names resolved again by 17:27Z and the archive answered; CI's Linux jobs,
    run again on the fix's pull request, had passed by 17:24Z. Launchpad itself still hung until
    about 17:48Z — which is the case the re-run could not survive, since the tag's
    script has Launchpad alone and no time limit, and a second failure would have
    made a second draft without the demo. So the release's jobs were not re-run
    while it hung; the fix's own `web-demo.yml` was, and passed in 13 min with both
    packages *"not from launchpad.net"*, *"from mirrors.edge.kernel.org"* — the
    release's steps, whole, with Launchpad down.
  - Once Launchpad had answered seven requests running — three of them the
    packages themselves, checked against their hashes —
    `gh run rerun 43031427548 --failed` (17:49:37Z): the `web-demo` job in
    12 min 21 s, the release job after it in 27 s. One draft, **sixteen assets**.
- **The second draft, checked.**
  - All fifteen files match `sha256sums.txt`; the notes are the first draft's byte
    for byte. Twelve of the first draft's fourteen files are the same bytes. The
    three archives are not — the release job packs them, and their members are
    dated 18:02 where they were 14:00 — and unpacked they are the first draft's file
    for file, 43 files each, the Linux binary the same hash. So what was checked in
    the first draft stands.
  - Attestations verify for the demo, the three archives, the installer and
    `install.sh`; the demo's says `release.yml@refs/tags/v0.26.0`, commit
    `6d448d97`.
  - **The demo down the site's own road, by hand.** `site_webdemo.fetched()` — the
    deploy's function, which downloads the asset and verifies its attestation —
    took it from the draft; `place()` put it under `webdemo/v0.26.0/`: format 2,
    application 0.26.0, the tag's commit, 12 pieces, 33 files, 24.73 MB on a press
    of Start. The site built from `main` around it (Zola 0.23.6): `/try/` with the
    demo, the home page's link, the post. In headless Chromium: the first frame
    1.07 s after the click, the WebGL renderer, a grid of 115 × 41, `F1` opening
    "About · mindfork v0.26.0", a message sent, 22 requests all to the page's own
    origin, 11 pieces in the licence list, no page error. What this does not
    exercise is the deploy job's own token and the listing of published releases:
    a draft is not listed.
  - **The archive by itself**, as §6 step 5 asks: unpacked into an empty directory
    and served, **Start** pressed — the same, at 120 × 45.
  - The same road was walked first with the asset `web-demo.yml` built on the fix's
    pull request, with the same result.
- **Published, and the site took the demo.** The owner merged the fix (936,
  `bae0646a`, 18:55:27Z) and published the draft at 18:56:41Z: not a prerelease,
  sixteen assets, `releases/latest` resolving to `v0.26.0`.
  - **crates.io**: `crates-io.yml` (run 43082528192) green in 2 min 51 s; the
    registry's newest and newest stable version is 0.26.0.
  - **The AUR**: `aur.yml` (run 43082528170) green in 1 min 15 s; the package it
    built on Arch says `installed: mindfork 0.26.0`.
  - **The site**: `site.yml` ran when `crates.io` completed (run 43082969010,
    45 seconds). The gate found the release; the deploy's two fetches — the
    animation, and **the web demo, for the first time from a published release** —
    its build, the five passes of the sync and the invalidation were all green.
    That is the road no check before the publication could walk: the job's own
    token, the list of published releases, the attestation verified there.
  - **From outside**, a minute later:
    - the home page says `"softwareVersion": "0.26.0"`, plays the release's
      animation — `mindfork-demo-dark-en.webp`, its light twin and the GIF the
      README shows are the release's files byte for byte, so the bars are whole
      there now — and carries the link "see that same demo in this browser";
    - the post answers 200 at `/blog/mindfork-0-26-0/` and is in `/llms.txt` and
      the sitemap; the privacy page is effective 2026-11-11;
    - `/try/` holds the demo, its files under `/webdemo/v0.26.0/` with
      `Cache-Control: public, max-age=31536000, immutable`, its manifest saying
      format 2, application 0.26.0, commit `6d448d97`;
    - **in a browser** (headless Chromium, the WebGL renderer): **Start**, the
      first frame 2.4 s after the click with 24.73 MB downloaded, a grid of
      115 × 41, `F1` opening "About · mindfork v0.26.0", a message sent; 22
      requests, every one to `mindfork.io`; no WebSocket; no cookie, nothing in
      local or session storage, no IndexedDB database, no cache, no service worker
      — what the privacy policy's new paragraph says, measured on the live page.
  - Not seen: any browser but Chromium on Linux; the owner's screen.
- **The web demo track is closed by this release**: the page that said the demo was
  on its way now runs it ([web-demo.md §14](../research/web-demo.md)).

### Post-M9: a crates.io build with a newer Rust without a deprecation warning (done)
- **The report** (the owner, 2026-11-12, Windows): `cargo install --git … --branch
  fix/cargo-install-data-dir mindfork` printed one warning for the crate —
  `AtomicU32::fetch_update` is deprecated, "renamed to `try_update` for consistency"
  — in `BackgroundSlots::release` (`app/orchestrator/generation.rs`).
- **Why no gate saw it**: CI, the release and `crates-io.yml` build with the pinned
  1.96.0 (`rust-toolchain.toml`, release-engineering F4), where `fetch_update` is not
  deprecated yet: `rustc 1.96.0 -D warnings` compiles it. But `cargo install` — from
  crates.io or `--git` — builds with the **user's** default toolchain: rustup picks it
  by the directory cargo runs in, and the pin inside the crate's source is not read. So
  a user on a newer stable sees warnings the pin hides; this is the one a newer
  toolchain raised in the crate.
- **The fix**: `try_update`, the same signature and semantics. It is stable on 1.96
  already — measured, `rustc +1.96.0 --edition 2024 -D warnings` compiles both and
  warns on neither — so the crate's `rust-version = "1.96"` holds.
- **No CI job on the newest stable — the owner's decision (2026-11-12).** Such a job
  would catch the next deprecation before a user does, at a build per run for warnings
  that break nothing; the owner builds the app locally on a current toolchain from time
  to time and catches them there, as this one was caught.
- **Tests**: unchanged — the decrement is covered by the story tests that see the
  slots return to 0 (`tests/story.rs`). **Gates** (rebased onto the cargo-install fix):
  4803 unit tests green, 310 `#[ignore]` (Linux); clippy `-D warnings`, fmt clean.

### Release 0.26.1 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.26.1`:
  - `Cargo.toml` `0.26.0 → 0.26.1` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.26.1] — 2026-11-12` under a lead paragraph,
    "A cargo install keeps its data in your user folder", a **Data** section (below), a
    fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the site's install page, *From crates.io*: the paragraph that told the reader to
    write `defaults.json` by hand described 0.26.0 and waited for this release (the
    storage entry "a cargo install keeps its data in the user folder"); it now names
    the user folder, says an older folder stays in use, and gives the move for the
    three systems;
  - the privacy policy (below);
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.26.0`: two pull requests with behaviour, 942 (a cargo install's data in
  the user folder, docs/journal/storage.md) and 943 (`try_update`, the entry above),
  both asked for by the owner; the rest is the site (938, 940, 941), docs (937, 939)
  and the web demo's package fetch (936). `src/shared/api/contract.rs` changed in a
  doc comment only.
- **A PATCH**: fixes only, §6's rule for `0.x`. No schema constant moved.
- **The `Data` rubric, by measurement.** `git diff v0.26.0 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty: no new value of a stored type, settings 7,
  profiles 1, chats 8, database 1. What this release changes is where a fresh cargo
  install's root is, so the way back was measured with **the published 0.26.0** — its
  Linux archive, matching `sha256sums.txt` — in a scratch install root holding a copy of
  cargo's `.crates2.json`, `XDG_DATA_HOME` in the scratch directory, `mindfork stats`
  reading the root: 0.26.0 with no marker → `bin/data`, the empty start the CHANGELOG
  warns of; with `{ "mode": "system" }` beside it → `$XDG_DATA_HOME/mindfork-rs`, the
  folder this version's build used on the same root with no marker. The CHANGELOG's
  second `Data` item says so.
- **Found on the way: the privacy policy said the data is beside the binary unless a
  `defaults.json` says otherwise** (§2), which a cargo install of this version
  contradicts. One sentence in §2, the effective date `2026-11-11 → 2026-11-12`, and the
  same in the Russian translation; `site_legal_pages.py` and `wizard_rtf.py`
  regenerated the site's page and the installer's two privacy RTFs, both `--check`ed.
  Nothing the app sends changed, so §13 asks for no CHANGELOG line.
- **No rehearsal.** `git diff v0.26.0 -- .github packaging tools` holds the web demo's
  package fetch (936: `tools/web_demo/build_i686.sh`, tried by `web-demo.yml` on its pull
  request; the job is not a gate), the `llms.txt` generator (940) and, from this PR, the
  two regenerated RTFs, which `packaging.yml` compiles into the installer here.
  `release_guard.py --tag v0.26.1` accepts the tag, its notes the `[0.26.1]` section (32
  lines). `cargo deny` is not installed on the droplet; `audit.yml` runs it on this PR, which
  touches `Cargo.toml`.
- **The site**: `zola check --skip-external-links` and `zola build` (0.23.6) are clean;
  the post heads the blog's index, its link to `install/#from-crates-io` lands on the
  section's anchor, and the home page's and install page's structured data say
  `0.26.1`.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 944 and set `v0.26.1` on the merge commit `839d2f7d`, which was
    `origin/main`.
  - `release.yml` (run 43310776799) was green in all nine jobs in **18 min 04 s**
    (21:29:40 → 21:47:44Z). Windows took the longest at 16 min 25 s, then the demo for
    the browser 12 min 39 s, Linux 11 min 57 s, macOS 7 min 38 s and the animation
    3 min 22 s. **Both non-gate jobs succeeded**, so nothing is missing from the draft.
  - It left a draft that was not a prerelease, with sixteen assets — 0.26.0's set. All
    fifteen files listed in `sha256sums.txt` match it; the notes are the `[0.26.1]`
    section line for line (32 lines), with the workflow's footer below.
  - **`install.sh` and the six animation files are 0.26.0's byte for byte** — nothing
    the reel shows moved.
  - **The archives.** Windows: 48 entries, macOS: 49, Linux: 49 — each 0.26.0's list of
    names; `PRIVACY.md` effective 2026-11-12 in all three. The Linux `mindfork` says
    `mindfork 0.26.1`; `mindfork.exe` holds the string `0.26.1` and no `0.26.0` (not
    run: no Windows here); the macOS `mindfork` is a 64-bit Mach-O for arm64, mode 0755
    (not run). The deb, rpm and pkg.tar.zst say `0.26.1-1`.
  - **Attestations** verify for the three archives, the installer, `install.sh` and
    `mindfork-webdemo.tar`; a scratch file exits 1.
  - **The release's subject on the released binary**: the Linux archive's `mindfork`
    in a scratch install root holding cargo's record, `XDG_DATA_HOME` in the scratch
    directory, `stats` reading the root — fresh → `$XDG_DATA_HOME/mindfork-rs`; a `data/`
    beside it → that `data/`; the archive as unpacked, in no record → its own `data/`.
  - **The demo for the browser**: its manifest says format 2, application 0.26.1, commit
    `839d2f7d`. Served on a free port and **Start** pressed in headless Chromium: the
    first frame 0.49 s after the click, the WebGL renderer, 120 × 45, 24.74 MB
    downloaded (the job said 24.7 MB); `F1` → "About · mindfork v0.26.1", the About
    tab's version 0.26.1 and build date 2026-11-12; a message sent with a person's
    pauses got the scripted reply; 18 requests, all to the page's own origin; no page
    error. Typed with no pause, `Enter` arrived inside the same burst and was a line
    break — the paste rule (`PASTE_GAP`, 20 ms), not a defect.
  - **A false alarm on the way, and its lesson** (docs/lessons.md §1): the first
    browser runs went to port 8765, where a preview server left since 2026-11-10 holds
    the repository's old `target/web-demo/site`; the new server's bind failed into a log,
    and the old build answered — `v0.25.0`, built 2026-11-10, for the 0.26.0 asset too.
    The draft's state, decompressed, names 0.26.1 only; the native binary's `demo` in a
    pty at 120 × 45 matched the web screen in every row but the version. Re-run on port
    8790 with the served `manifest.json` checked first: the results above.
  - Not checked: the TUI on a copy of real data (no real data here), the Windows and
    macOS binaries run.
- **Published, and what followed** (the owner, 22:22:51Z).
  - `crates-io.yml` (run 43319348401) published the crate in 3 min 01 s: crates.io's
    newest version is 0.26.1.
  - `aur.yml` (run 43319348356) built, installed and ran `mindfork-rs-bin` 0.26.1 on
    Arch and stopped before the push, `AUR_SSH_PRIVATE_KEY` not being set — as with
    0.26.0.
  - `site.yml` ran from `crates-io.yml`'s completion (run 43319837194, 22:25:58Z): the
    gate saw the release out and the deploy went, 3 min 46 s after the publication.
    Measured on mindfork.io: the post answers 200 and heads the blog, and is in
    `/llms.txt` and the sitemap; the home and install pages say `"softwareVersion":
    "0.26.1"`; the install page carries the new *From crates.io* paragraph; the privacy
    page is effective 2026-11-12 with the `cargo install` sentence; `/try/` takes its
    files from `/webdemo/v0.26.1/` (`Cache-Control: public, max-age=31536000,
    immutable`, the state the draft's size to the byte, the manifest naming
    `839d2f7d`). Driven in headless Chromium: 115 × 41 in the site's column, the first
    frame 2.17 s after the click, "About · mindfork v0.26.1", build date 2026-11-12, a
    message answered, 22 requests all to mindfork.io — 0.26.0's count — no page error.
  - Scoop and the Homebrew tap still named 0.26.0 twelve minutes after the publication;
    they pick a release up within four and six hours.

### Release 0.26.2 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.26.2`,
  asked for by the owner right after merging 946:
  - `Cargo.toml` `0.26.1 → 0.26.2` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.26.2] — 2026-11-13` under a lead paragraph,
    "A persona written into the settings reaches the chat you go back to", a **Data**
    section (below), a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.26.1`: one pull request with behaviour, 946 (a pristine chat follows the
  profile's system message, and `/system`; docs/journal/ui-screens.md), reported and
  approved by the owner; the rest is 945, the journal of 0.26.1's publication.
- **A PATCH, as the owner named it.** 946 adds a command, which §6 would count toward a
  MINOR; `/system` is the fix's own route — without it a conversation already under way
  had no way to the persona — and the owner asked for 0.26.2. No schema constant moved.
- **The `Data` rubric, by measurement.** `git diff v0.26.1 -- src/shared/storage
  src/shared/config.rs src/entities src/features/data_migration.rs
  src/features/backup.rs` is empty: no new value of a stored type, settings 7,
  profiles 1, chats 8, database 1. What 946 writes is an existing string —
  `Chat.system_message`, which a profile edit or `/system` now changes, and which
  `/system clear` empties. Measured with **the published 0.26.1** (the cargo-installed
  binary, `mindfork --version` 0.26.1) on a copy of the data root the branch's build
  wrote in 946's live run, plus a second chat whose system message was emptied as
  `/system clear` leaves it: `mindfork stats` read 1 profile, 2 chats, 12 messages, exit
  0 — nothing skipped. The CHANGELOG's `Data` item says so.
- **No rehearsal.** `git diff v0.26.1 -- .github packaging tools` is empty.
  `release_guard.py --tag v0.26.2` accepts the tag, its notes the `[0.26.2]` section (28
  lines); its and `site_release_gate.py`'s self-tests clean.
- **The site**: `zola check --skip-external-links` and `zola build` (0.23.6) are clean,
  50 pages; `site_llms_txt.py --check` matches.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 947 and set `v0.26.2` on the merge commit `eee53063`, which was
    `origin/main`.
  - `release.yml` (run 43349906633) was green in all nine jobs in **13 min 03 s**
    (02:07:43 → 02:20:46Z). The demo for the browser took the longest at 12 min 10 s,
    then macOS 11 min 45 s, Windows 11 min 08 s, Linux 9 min 50 s and the animation
    5 min 42 s. **Both non-gate jobs succeeded**, so nothing is missing from the draft.
  - It left a draft that was not a prerelease, with sixteen assets — 0.26.1's set. All
    fifteen files listed in `sha256sums.txt` match it; the notes are the `[0.26.2]`
    section, with the workflow's footer below.
  - **`install.sh` and the six animation files are 0.26.1's byte for byte** (their
    lines of the two `sha256sums.txt` are equal) — nothing the reel shows moved.
  - **The archives.** Windows: 48 entries, macOS: 49, Linux: 49 — 0.26.1's counts;
    `PRIVACY.md` still effective 2026-11-12.
  - **Attestations** verify for the three archives, the installer, `install.sh` and
    `mindfork-webdemo.tar`; a scratch file exits 1.
  - **The Windows binary on a copy of the owner's real data — run for the first time**
    (0.26.1's check had no real data and no Windows). The archive unpacked into an empty
    directory, the owner's data root copied beside it without its 1.5 GB `sandbox/`:
    managed mode, the owner's own `Ateron_Gemma-4-MoonGem-31B-Q4_0`, driven by
    `tools/console_probe.py`. `mindfork --version` and `F1` said 0.26.2; the managed
    server came up; in the very chat the defect was reported from, a bare `/system` put
    its default copy in the box, `/system reset` took the profile's persona, and the next
    reply was in the persona's voice. The probe's tree left no `llama-server` running.
  - **The demo for the browser**: its manifest says format 2, application 0.26.2, commit
    `eee53063`. Served on port 18791, free by `netstat`, and the served `manifest.json`
    `curl`ed before the browser opened (0.26.1's lesson). **Start** in the app's browser
    pane: ready 1.1 s after the click; `F1` → "About · mindfork v0.26.2", and the
    Commands tab lists `/system [text|reset|clear]`; 18 requests, all to the page's own
    origin; no console error.
  - **Found on the way.** `tar -xf C:/…` in Git Bash took the drive letter for a remote
    host (`Cannot connect to C: resolve failed`); the archive was unpacked with Python's
    `tarfile` (`filter='data'`) instead — docs/lessons.md §6. And the help's line for
    `/profile system` still says "applies to new conversations", true but short of what
    946 made it: the profile's chats not yet begun take it too. One string per locale,
    left for the next code change.
  - Not checked: the Linux and macOS binaries run (no such host here), the packages
    installed (`packaging.yml` installs them on its pull requests), a message sent in the
    web demo.
- **Published, and what followed** (the owner, 02:30:13Z).
  - `crates-io.yml` (run 43352614761) published the crate in 3 min 16 s: crates.io's
    newest version is 0.26.2.
  - `aur.yml` (run 43352614925) built, linted, installed and ran `mindfork-rs-bin`
    0.26.2 on Arch and stopped before the push, `AUR_SSH_PRIVATE_KEY` not being set — as
    with 0.26.1.
  - `site.yml` ran from `crates-io.yml`'s completion (run 43353010247, 02:33:35Z): the
    gate saw the release out and the deploy went, **4 min 00 s after the publication**.
    Measured on mindfork.io: the post answers 200 and heads the blog, and is in
    `/llms.txt` and the sitemap; the home and install pages say `"softwareVersion":
    "0.26.2"`; `/try/` takes its files from `/webdemo/v0.26.2/` (`Cache-Control: public,
    max-age=31536000, immutable`, the state the draft's size to the byte — 21 454 988 —
    the manifest naming `eee53063`). In the app's browser pane: ready 5.0 s after the
    click, "About · mindfork v0.26.2", 22 requests all to mindfork.io — 0.26.1's count —
    no console error.
  - Scoop and the Homebrew tap still named 0.26.1 five minutes after the publication;
    they pick a release up within four and six hours.

### Release 0.26.3 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.26.3`,
  asked for by the owner after merging 952:
  - `Cargo.toml` `0.26.2 → 0.26.3` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.26.3] — 2026-11-13` under a lead paragraph,
    "A picture pasted in Windows Terminal, and a token counter that holds on Gemini",
    a **Data** section (below), a fresh `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.26.2`, three pull requests with behaviour:
  - 949: the help's line for `/profile system` names the chats not yet begun;
  - 950: the token counter on a wire that reports usage on every chunk
    (docs/journal/engine.md);
  - 952: `Alt+V` pastes the clipboard's image where the terminal keeps `Ctrl+V`
    (docs/journal/ui-input.md).

  The rest is journal: 948, the publication of 0.26.2, and 951 and 953, the merges of
  950 and 952.
- **A PATCH, as the owner named it.** 952 adds a key, which §6 would count toward a
  MINOR. The key is the fix for a paste that did nothing in Windows Terminal, and the
  owner asked for 0.26.3, as 0.26.2 did for `/system`. No schema constant moved.
- **The `Data` rubric, by measurement.**
  - `git diff v0.26.2 -- src/shared/storage src/shared/config.rs src/entities
    src/features/data_migration.rs src/features/backup.rs` is empty. There is no new
    value of a stored type: settings 7, profiles 1, chats 8, database 1.
  - 950 changes a figure no file holds: a message stores `finish`, `mode`, `model` and
    `sampling`, and no token count.
  - 952 stages a picture the way `/image paste` does.
  - **Measured** with 0.26.2 built from its tag (a worktree at `v0.26.2`, a target
    directory of its own; no published binary is installed here).
  - The data came from this branch's build, driven by `tools/console_probe.py`'s
    helpers in a data root of its own: Gemini mode, `gemini-4-hydrogen`, thinking on.
    `Alt+V` staged a 64×32 picture off the real clipboard ("attached clipboard.png —
    346 B"), and the turn was sent. The reply described the gradient; the counter read
    `tokens: 4671 (reasoning 158 · cache 0%)` and the debug build did not panic.
    The chat file holds the picture in the user message's `images` and the thoughts in
    the reply.
  - `mindfork stats` from 0.26.2 and 0.26.3 printed the same: 1 profile, 1 chat,
    2 messages, 1 image, fingerprint `fa8cd4addd8f4111`, exit 0 — nothing skipped.
  - 0.26.2's TUI started on that root: it showed the chat with its reply, `● chat`,
    and exited 0.
  - The person's clipboard was saved before the run and put back after it.
- **No rehearsal.** `git diff v0.26.2 -- .github packaging` is empty. In `tools/`,
  only `console_probe.py` changed (952's `image-paste` scenario), and the release
  pipeline does not run it. `release_guard.py --tag v0.26.3` accepts the tag, and its
  notes are the `[0.26.3]` section (30 lines). Its self-tests and
  `site_release_gate.py`'s are clean.
- **The site**: `zola check --skip-external-links` and `zola build` (0.23.6) are clean.
  - The post heads the blog, ahead of 0.26.2's of the same date. Zola breaks the tie
    in its favour, as it did for 0.14.1 and 0.17.0.
  - The home and install pages say `"softwareVersion": "0.26.3"`.
  - The post is in the sitemap, and `site_llms_txt.py --check` matches.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 954 and set `v0.26.3` on the merge commit `c80cb619`, which was
    `origin/main`.
  - `release.yml` (run 43480815717) was green in all nine jobs in **17 min 45 s**
    (18:15:16 → 18:33:01Z). macOS took the longest at 16 min 26 s, then Windows
    13 min 22 s, Linux 11 min 16 s, the demo for the browser 10 min 15 s and the
    animation 3 min 36 s. **Both non-gate jobs succeeded**, so nothing is missing from
    the draft.
  - It left a draft that was not a prerelease, with sixteen assets — 0.26.2's set. All
    fifteen files listed in `sha256sums.txt` match it; the notes are the `[0.26.3]`
    section (30 lines), with the workflow's footer below.
  - **`install.sh` and the six animation files are 0.26.2's byte for byte** (their
    lines of the two `sha256sums.txt` are equal) — nothing the reel shows moved.
  - **The archives.** Windows: 48 entries, macOS: 49, Linux: 49 — 0.26.2's counts;
    `PRIVACY.md` still effective 2026-11-12.
  - **Attestations** verify for the three archives, the installer, `install.sh` and
    `mindfork-webdemo.tar`; a scratch file exits 1.
  - **The Windows binary on a copy of the owner's data.** The owner's standard data
    folder (`%APPDATA%\mindfork-rs\data`), which 0.26.2's check copied, is no longer on
    this machine, and no published binary is installed. So the copy was of the dev data
    root `target/debug/data`, where the reported crash happened, without `sandbox/`,
    `cuda-cache/`, `dictionaries/`, `locales/` and `logs/`.
    - The archive was unpacked into an empty directory with the copy beside it, and
      driven by `tools/console_probe.py`'s helpers at 160×50.
    - `mindfork --version` said 0.26.3. The interface came up in Russian, the owner's
      locale, on `gemini-4-hydrogen` (key by `api_key_env`, `GEMINI_API_KEY`), with
      the chat and embedder chips ready.
    - In the pristine chat it opens on, `Alt+V` staged a 64×32 picture off the real
      clipboard. A thinking Gemini turn about it finished, and the counter read
      14509 tokens with a reasoning note of 637 and cache 0% (in the Russian locale's
      words) — the reasoning part of the reply, not several times above it.
    - `F1` opened About on mindfork v0.26.3 (its Russian title), and the app exited 0.
    - The person's clipboard was saved first and put back. No `mindfork` or
      `llama-server` was left running.
  - **The demo for the browser**: its manifest says format 2, application 0.26.3, commit
    `c80cb619`. Served on port 18793, free by `netstat`, and the served `manifest.json`
    `curl`ed before the browser opened. **Start** in the app's browser pane: ready 1.0 s
    after the click; `F1` → "About · mindfork v0.26.3"; 17 requests, all to the page's
    own origin; no console error.
  - **Found on the way.** In the release PR's `Data` measurement, the probe's first wait
    for the reply's end looked for a word that the typed question itself contained. It
    returned at once, and the next `Esc` cancelled the turn. Both runs since wait for the
    generating status to be gone, in the interface's own language — here the owner's
    Russian (docs/lessons.md §6).
  - Not checked: the Linux and macOS binaries run (no such host here), the packages
    installed (`packaging.yml` installs them on its pull requests), a message sent in the
    web demo.
- **Published, and what followed** (the owner, 18:54:41Z).
  - `crates-io.yml` (run 43487160936) published the crate in 3 min 12 s: crates.io's
    newest version is 0.26.3.
  - `aur.yml` (run 43487160992) built, linted, installed and ran `mindfork-rs-bin`
    0.26.3 on Arch in 40 s and stopped before the push, `AUR_SSH_PRIVATE_KEY` not being
    set — as with 0.26.2.
  - `site.yml` ran from `crates-io.yml`'s completion (run 43487664623, 18:58:00Z): the
    gate saw the release out and the deploy went, **4 min 23 s after the publication**.
    - Measured on mindfork.io: the post answers 200 and heads the blog, ahead of 0.26.2's
      of the same date, and is in `/llms.txt` and the sitemap.
    - The home and install pages say `"softwareVersion": "0.26.3"`.
    - `/try/` takes its files from `/webdemo/v0.26.3/` (`Cache-Control: public,
      max-age=31536000, immutable`). The state is the draft's size to the byte —
      `state.bin.zst` 21 458 907, `v86.wasm` 2 007 347 — and the manifest names
      `c80cb619`.
    - In the app's browser pane: ready 5.0 s after the click, "About · mindfork
      v0.26.3", 21 requests all to mindfork.io, no console error.
  - Scoop and the Homebrew tap still named 0.26.2 five minutes after the publication;
    they pick a release up within four and six hours.

### Release 0.26.4 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), branch `chore/release-0.26.4`,
  asked for by the owner once the memory-routing track had closed:
  - `Cargo.toml` `0.26.3 → 0.26.4` (+ one line of `Cargo.lock`), and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.26.4] — 2026-11-14` under a lead paragraph,
    "What the companion learns about you goes into its notes, and a search no longer
    comes back empty over one word", a **Data** section (below), a fresh
    `[Unreleased]`, and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  Since `v0.26.3`, three pull requests with behaviour:
  - 956: the write gates get a threshold; the chat and history searches leave out a
    word found nowhere and search two-letter words (docs/journal/notes.md,
    docs/journal/tools.md);
  - 957: the self-model's protocol sends facts about the person to notes
    (docs/history/memory-routing.md, stage 1);
  - 958: the write gates look across kinds, a merge that includes a note is a note,
    and a note names the person (stage 2).

  The rest is documentation: 955, the publication of 0.26.3, and 959, the routing
  plan moved to `docs/history/`.
- **A PATCH, as the owner named it.** Two items are under *Changed*, the end of a
  track, which §6 would count toward a MINOR. Neither adds a tool, a setting or a key:
  they change the wording of existing tools and what their gates show. No schema
  constant moved.
- **The `Data` rubric, by measurement.**
  - `git diff v0.26.3 -- src/shared/storage src/shared/config.rs src/entities
    src/features/data_migration.rs src/features/backup.rs` touches one file,
    `storage/cache/mod.rs`. Its `scan_messages_in` only reads the disposable
    full-text index, and `CACHE_SCHEMA` stays 2. There is no new value of a stored
    type: settings 7, profiles 1, chats 8, database 1.
  - 956 and 957 write what was written before: notes and observations in `data.db`,
    in the same columns.
  - 958's merge leaves `@self` out of the merged note's tags when a source is a
    regular note. That is a tag list without one tag, not a new value.
  - **Measured** with 0.26.3 built from its tag (a worktree at `v0.26.3`, a target
    directory of its own; no published binary is installed here).
  - The data came from this branch's build. The cross-kind arm of
    `memory_routing_live.rs` (Gemini, a local bge-m3) ran twice, each data root kept
    by a local edit that was not committed. It seeds an observation holding a fact
    about the person, and the person restates the fact. In both runs the model saved
    a note, the gate listed the observation, and `note_merge` folded the two into a
    note without `@self`. Each root holds 3 notes, 2 of them superseded.
  - `mindfork stats` from 0.26.3 and 0.26.4 printed the same on both roots, apart from
    the version and the path in the heading: 1 profile, 1 chat, 2 messages, 3 notes
    (2 superseded), fingerprints `2442afec88210528` and `4eda6a7515cb3dce`, exit 0.
  - 0.26.3's TUI started on the first root, driven by `tools/console_probe.py`'s
    helpers. It showed the chat with the turn's `note_save` and `note_merge` and the
    reply, and `● chat`. `/notes` showed "All notes (1)", the merged note. It
    exited 0.
- **No rehearsal.** `git diff v0.26.3 -- .github packaging tools` is empty.
  `release_guard.py --tag v0.26.4` accepts the tag, and its notes are the `[0.26.4]`
  section (48 lines). Its self-tests and `site_release_gate.py`'s are clean.
- **The site**: `zola check --skip-external-links` and `zola build` (0.23.6) are clean.
  - The post heads the blog, ahead of 0.26.3's.
  - The home and install pages say `"softwareVersion": "0.26.4"`.
  - The post is in the sitemap, and `site_llms_txt.py --check` matches.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 960 and set `v0.26.4` on the merge commit `7d41bf49`, which was
    `origin/main`.
  - `release.yml` (run 43598178666) was green in all nine jobs in **15 min 6 s**
    (13:07:35 → 13:22:41Z). macOS took the longest at 13 min 50 s, then Windows
    13 min 19 s, Linux 11 min 11 s, the demo for the browser 10 min 39 s and the
    animation 4 min 50 s. **Both non-gate jobs succeeded**, so nothing is missing from
    the draft.
  - It left a draft that was not a prerelease, with sixteen assets — 0.26.3's set. All
    fifteen files listed in `sha256sums.txt` match it; the notes are the `[0.26.4]`
    section (48 lines), with the workflow's footer below.
  - **`install.sh` and the six animation files are 0.26.3's byte for byte** (`cmp`
    against 0.26.3's assets) — nothing the reel shows moved.
  - **The archives.** Windows: 48 entries, macOS: 49, Linux: 49 — 0.26.3's counts, and
    the Windows and Linux lists are 0.26.3's name for name; `PRIVACY.md` still effective
    2026-11-12.
  - **Attestations** verify for the three archives, the installer, the `.deb` and
    `mindfork-webdemo.tar`; a scratch file exits 1.
  - **The Windows binary on a copy of data.** No published binary is installed here.
    The copy was of the first data root the release PR's `Data` measurement kept: the
    probe's companion profile on Gemini, its chat, and the note an observation was
    merged into. Beside it ran a local bge-m3, the embedder that root names.
    - The archive was unpacked into an empty directory with the copy beside it, and
      driven by `tools/console_probe.py`'s helpers at 140×45.
    - `mindfork --version` said 0.26.4, and `mindfork stats` gave the root's
      fingerprint, `2442afec88210528`, as before.
    - The interface came up in Russian with the chat and embedder chips ready. `F1`
      opened About on mindfork v0.26.4 (its Russian title).
    - One Gemini turn asked what the companion remembers about where the person lives.
      It ended in 4.6 s: a `note_recall`, and a reply built on the merged note.
    - `/notes` listed it, "All notes (1)" (in Russian), and the app exited 0. No
      `mindfork` or `llama-server` was left running.
  - **The demo for the browser**: its manifest says format 2, application 0.26.4, commit
    `7d41bf49`. It was served on port 18794, and **Start** was pressed in the app's
    browser pane.
    - The page said ready 2.5 s after the click; its own `readyAt` was 0.77 s. The pane
      was hidden, and a screenshot timed out.
    - The terminal draws through WebGL and leaves no rows in the DOM, so `F1` was read
      from the xterm buffer the page exposes (`window.__demo.term`): "About · mindfork
      v0.26.4".
    - 17 requests went out, all to the page's own origin, and the console had no error.
  - Not checked: the Linux and macOS binaries run (no such host here), the packages
    installed (`packaging.yml` installs them on its pull requests), a message sent in the
    web demo.
- **Published, and what followed** (the owner, 13:37:45Z).
  - `crates-io.yml` (run 43600725230) published the crate in 3 min 49 s: crates.io's
    newest version is 0.26.4.
  - `aur.yml` (run 43600725163) built, linted, installed and ran `mindfork-rs-bin`
    0.26.4 on Arch in 38 s. It stopped before the push, since `AUR_SSH_PRIVATE_KEY` is
    not set — as with 0.26.3.
  - The deploy of the merge (run 43598124625) had been held: no published release under
    the tag. `site.yml` ran again from `crates-io.yml`'s completion (run 43601038461,
    13:41:38Z), the gate saw the release out, and the deploy went **4 min 34 s after
    the publication**.
    - Measured on mindfork.io: the post answers 200 and heads the blog, ahead of
      0.26.3's, and is in `/llms.txt` and the sitemap.
    - The home and install pages say `"softwareVersion": "0.26.4"`.
    - `/try/` takes its files from `/webdemo/v0.26.4/` (`Cache-Control: public,
      max-age=31536000, immutable`). They are the draft's files to the byte —
      `state.bin.zst` 21 466 321, `v86.wasm` 2 007 347 — and the manifest names
      `7d41bf49`.
    - In the app's browser pane: ready 4.7 s after the click, "About · mindfork
      v0.26.4", 21 requests all to mindfork.io, no console error.
  - Scoop and the Homebrew tap still named 0.26.3 six minutes after the publication;
    they pick a release up within four and six hours.

### Release 0.27.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.27.0`.
  The owner asked for it after testing the mouse and block-fold tracks and finding no
  bugs. It contains:
  - `Cargo.toml` `0.26.4 → 0.27.0`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.27.0] — 2026-11-16`, under the lead paragraph
    "The mouse works on every screen", with a **Data** section (below), a fresh
    `[Unreleased]` and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **The changelog reconciled.** The *Changed* item from mouse stage 1 still said "the
  other screens leave the mouse with the terminal", which stage 3b had reversed; that
  half is gone. The first *Added* item no longer says "in the chat".

  **What it ships.** Since `v0.26.4`:
  - **The mouse track:** 962 research; 963 the input path; 964 the *Mouse* setting;
    965 the copy chip; 967 `app` by default and `Ctrl+W` removed; 966 and 969 the
    feed's selection; 970 copy in every field; 971 the mouse on every screen; 972
    read-only selection.
  - **Block fold and partial copy:** 974 research; 975 `/copy first|last`; 976 the
    one-block fold; 980 its fix for a reply written in the session.
  - **Other fixes:** 977 the status bar's steady height.
  - **Pins:** two Dependabot action bumps, 978 and 979.
- **A MINOR.** Two tracks of features; no schema constant moved.
- **The `Data` rubric, by measurement.**
  - `git diff v0.26.4` over the storage paths touches `entities/chat.rs` and
    `shared/config.rs`. Two fields are new:
    - the settings' `interface.mouse`, whose `MouseMode` is read leniently;
    - a chat's `feed_view.flipped`, whose `FoldKey` carries a message id.
  - Neither enum was in the stored-enum ledger, and `FoldKey` was read strictly: a
    kind a later version added would have cost 0.27.0 the whole chat file. Fixed first,
    in a pull request of its own (981, the storage journal), which this release PR is
    stacked on.
  - **Measured** with 0.26.4 built from its tag, in a worktree with a target directory
    of its own. Each binary was pointed at one root by a `defaults.json` of mode
    `path`. The root was seeded by this version's `mindfork import`; its settings were
    given `interface.mouse = "terminal"` and its chat a view with two flipped keys.
  - **Both `mindfork stats`** printed the same counts and fingerprint,
    `30d9cb21ec61a34b`.
  - **0.26.4's TUI** started in a pty, opened the chat and showed the chat list, and
    exited 0. It rewrote `settings.json` without `interface.mouse`, and left the chat
    file byte for byte as it was.
  - **This version** on that root started and opened the chat, exit 0. It reads the
    absent field as `app`, and the two keys were still in the chat.
- **No rehearsal.** Since `v0.26.4`, `release.yml` and `packaging.yml` changed only
  by a pinned action's patch bump (979), which `packaging.yml` ran on its pull request.
  `ci.yml` had the same bump and the Sonar scan bump (978). `web-demo.yml` and the web
  demo page lost `Ctrl+W`/`/mouse` (967).
  - `release_guard.py --tag v0.27.0` accepts the tag, with the `[0.27.0]` section as
    its notes (99 lines).
  - Its self-tests, `site_release_gate.py`'s and `site_webdemo.py`'s are clean, and
    `site_llms_txt.py --check` matches.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **The draft, checked before anyone else could see it** (§6 step 5).
  - The owner merged 981, then 982, and set `v0.27.0` on the merge commit `a8215501`,
    which was `origin/main`.
  - **The run.** `release.yml` (run 43915709588) was green in all nine jobs in
    **18 min 13 s** (17:11:21 → 17:29:34Z). macOS took the longest at 16 min 51 s,
    then Windows 14 min 28 s, Linux 10 min 47 s, the demo for the browser 11 min 2 s
    and the animation 3 min 44 s. **Both non-gate jobs succeeded.**
  - **The draft** was not a prerelease and held sixteen assets, 0.26.4's set. All
    fifteen files in `sha256sums.txt` match. The notes are the `[0.27.0]` section
    with the workflow's footer below.
  - **`install.sh` is 0.26.4's byte for byte.** The six animation files changed, as
    they should: the status bar lost the `Ctrl+W` hint, and the tool card gained its
    `▾ details` pill. The last frame of `mindfork-demo-dark-en.gif` was looked at.
  - **The archives** hold 0.26.4's file names, entry for entry: Windows 48, Linux 49,
    macOS 49.
  - **Attestations** verify for the three archives, the installer, the `.deb` and
    `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
  - **The Linux binary on a copy of data.** It was unpacked into an empty directory and
    pointed by `defaults.json` at a copy of the `Data` measurement's root.
    - `--version` said 0.27.0, and `stats` gave the root's fingerprint
      `30d9cb21ec61a34b`.
    - Its TUI in a pty opened the chat, listed it and exited 0.
    - `mindfork demo` on the same binary: a question sent, the demo engine's reply,
      then a click on that reply's `▾ thinking`. It folded, and a click on the pill
      where it then stood opened it. That is 980's fix, in the released build.
  - **The demo for the browser.** Its manifest says format 2, application 0.27.0, commit
    `a8215501`. It was served locally and opened in a headless Chromium (Playwright
    in a scratch venv, its libraries from `apt-get download`; the droplet has no
    browser of its own, and the app's browser pane was not available to this session).
    - **Start** gave a machine ready 0.5 s after the click; its own `readyAt` was 0.3 s.
    - `F1` drew "About · mindfork v0.27.0", read from the xterm buffer
      (`window.__demo.term`).
    - 18 requests went out, all to the page's own origin, with no console error.
  - Not checked: the Windows and macOS binaries run (no such host here), the packages
    installed (`packaging.yml` installed them on 982), a message sent in the web demo.
- **Published, and what followed** (the owner, 17:35:21Z).
  - `crates-io.yml` (run 43919958625) published the crate in 2 min 41 s. crates.io's
    newest version is 0.27.0.
  - `aur.yml` (run 43919958543) built, linted, installed and ran `mindfork-rs-bin`
    0.27.0 on Arch in 34 s. It stopped before the push, since `AUR_SSH_PRIVATE_KEY` is
    not set — as with 0.26.4.
  - The deploy (run 43920436381, `workflow_run`) followed crates.io two seconds later.
    Its gate found 0.27.0 published, and "Deploy to mindfork.io" succeeded.
  - mindfork.io's blog heads with "mindfork 0.27.0 — the mouse on every screen", and the
    post answers 200. The home page says `"softwareVersion": "0.27.0"`.
  - mindfork.io/try/ loads `webdemo/v0.27.0/`, whose manifest names commit `a8215501`.
    In the headless Chromium it was ready 2.1 s after **Start**, `F1` said "About ·
    mindfork v0.27.0", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.28.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.28.0`.
  The owner asked for the next version's release on 2026-11-20, after the feed-landing
  track closed. It contains:
  - `Cargo.toml` `0.27.0 → 0.28.0`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.28.0] — 2026-11-20`, under the lead paragraph
    "Branches: go back to any message and keep what followed", with the **Data** section
    rewritten from the release's measurement (below), a fresh `[Unreleased]` and the
    comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.27.0`:
  - **Branches inside a chat:** 984 research; 985 the messages' numbers; 986 `/fork`,
    `/branch` and the variants mark, with `CHAT_SCHEMA` 8 → 9; 987 `Ctrl+R` and `Ctrl+E`
    as branches; 988 `branch_read`; 989 `branch_search`; 990 the person's search in
    parked branches, with `CACHE_SCHEMA` 2 → 3.
  - **Where the feed stands:** 991 every activation's landing; 992 what arrives in the
    open chat by itself; 993 a rewrap and a search hit.
  - 983, the 0.27.0 journal. No dependency or action bump.
- **A MINOR.** Two tracks of features. One schema constant moved, `CHAT_SCHEMA` 8 → 9
  (986). `CACHE_SCHEMA` 2 → 3 (990) is the disposable index's, rebuilt both ways.
- **The changelog reconciled.** The *Data* section's check was 986's, on 0.27.0 built
  from its tag; it is replaced by this release's, on the published 0.27.0. Two items are
  added: the archive's records of earlier regenerations and take-backs stay where they
  were and do not become branches (987's journal: "anchorless"), and the new setting with
  the index's step. Read through, no item of *Added*, *Changed* or *Fixed* is
  contradicted by a later stage.
- **The `Data` rubric, by measurement.**
  - `git diff v0.27.0` over the storage paths holds three new stored things:
    - a chat's `branches`, with `ParkCause`. It is in the stored-enum ledger at chat
      schema 9, and all four of its values arrive with the field;
    - the settings' `interface.search_parked_branches`, a bool;
    - `cache.db`'s schema.

    `DeletedCause` keeps its values; two of them are read and no longer written.
  - **Measured with the published 0.27.0.** That is the Linux archive kept from the
    0.27.0 draft check, whose sha256 `22b1d590…` matches the release's
    `sha256sums.txt`. It ran beside a debug build of this branch, each binary pointed at
    one root by a `defaults.json` of mode `path`, with the stored files hashed before
    and after.
  - **0.27.0's own root.** 0.27.0's `mindfork import` made a profile and two chats (four
    messages and two). The seven golden chat files (v1, v3–v8) went beside them, and
    `interface.search_parked_branches = true` into the settings.
    - 0.27.0's TUI in a pty started, exit 0. It stepped the golden files to 8 (one
      `pre-migrate` zip, set aside) and rewrote `settings.json` without the field.
    - Both binaries' `stats`: 9 chats, 22 messages, fingerprint `3d180bd21ebde878`.
  - **Forward.** This version's TUI on that root: exit 0, all nine chat files stamped 9.
    - One `pre-migrate-*.zip`, whose manifest says `settings 7, profiles 1, chat 8,
      db 1, story 0`.
    - `cache.db` was rebuilt at 3; the log says "schema is 2, this build indexes 3".
    - `stats`: the same counts and fingerprint, and "messages in branches: 0".
  - **A fork in it.** The setting turned on again and the rubric chat opened, `/fork 2`
    typed.
    - The note said what followed was kept as a branch of 2 messages, back by
      `/branch 3 1`.
    - The file holds one branch, cause `fork`, two messages.
    - `stats`: 20 messages on the line, 2 in one branch, fingerprint
      `bfc40363e2fe0e1c`. The setting was still `true` after the run.
  - **Back.** 0.27.0's TUI stops with `migrate.err.downgrade` in the root's Russian:
    *"Data (…/chats/4b2c5e1a-….json) was created by a newer version of mindfork
    (schema 9, supported 8)"*, exit 1. All 25 stored files are byte for byte as they were. Its `stats` exits 0
    with the newer-version note.
  - **The way back, in place.** 0.27.0 restores that `pre-migrate-*.zip` over the root
    with no warning, a `pre-restore-*.zip` first. The nine chat files are at 8 with no
    branches, fingerprint `3d180bd21ebde878`. Its TUI then starts, exit 0, and deletes
    and rebuilds the index: the log says "schema is 3, this build indexes 2".
  - **Into an empty root.** The same backup restores with no warning, exit 0, the same
    fingerprint, and the TUI starts, exit 0.
  - The copies stay in the session's scratchpad; nothing in them needs a fix.
- **No rehearsal.** `git diff v0.27.0 -- .github packaging tools` holds only the two
  privacy RTFs, regenerated from `PRIVACY.md` by 988 and 989. `packaging.yml` compiled
  the installer with them on both.
  - `release_guard.py --tag v0.28.0` accepts the tag, with the `[0.28.0]` section as its
    notes (126 lines).
  - Its self-tests, `site_release_gate.py`'s and `site_webdemo.py`'s are clean, and
    `site_llms_txt.py --check` matches.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **`cargo-deny` went red on the PR, and not for the PR.** RustSec had published
  RUSTSEC-2026-0543 between `main`'s last run (00:56Z, green) and this one: `chrono` is
  unmaintained, all versions, no safe upgrade, `jiff` and `time` named as alternatives.
  The job reads the live database, so `main` would fail the same way.
  - Unlike `rustls` in 0.18.3 and `pulldown-cmark` in 0.23.0 there is nothing to update
    to.
  - It is an advisory about abandonment, not a vulnerability, which is how ttf-parser's
    (RUSTSEC-2026-0192) came to be ignored. `deny.toml` ignores it the same way, with
    the reason beside it.
  - Unlike ttf-parser, chrono is a direct dependency. Every stored timestamp goes
    through its serde, in some 130 files, and `mermaid-text` pulls it as well.
    Replacing it is work of its own with a storage rubric, not a release PR's, so it is
    a roadmap item ("Off `chrono`").
  - No *Security* item in the changelog: nothing that ships changes. The red run on the
    first commit is the control; `cargo-deny` is not installed on the droplet, so the
    green one is the PR's next run.
- **Tests:** 5144 unit tests green, 321 ignored on this Linux build. The release adds no
  code; `deny.toml` and the roadmap are its only lines outside the release's own.

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan` (and its
self-test), `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`,
`claude_md_chart --check`, `wizard_rtf --check`, `site_legal_pages --check`,
`site_llms_txt --check`, `indexnow --check`, `actions_pin_check`, and the self-tests of
the release guard, the site gate, the web demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 995 (02:03:34Z) and set `v0.28.0` on the merge commit `4affefbf`,
  which was `origin/main`.
- **The run.** `release.yml` (run 44658148020) was green in all ten jobs in **18 min
  29 s** (02:04:20 → 02:22:49Z). Windows took the longest at 17 min 11 s, then macOS
  15 min 39 s, the demo for the browser 11 min 33 s, Linux 8 min 11 s and the animation
  3 min 54 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.27.0's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.28.0]` section with the
  workflow's footer below.
- **`install.sh` is 0.27.0's byte for byte.** The six animation files changed, as they
  should: the last frame of `mindfork-demo-dark-en.gif` (92 frames) shows `#3` and `#4`
  at the right end of the two headers, the messages' numbers.
- **The archives** hold 0.27.0's file names, entry for entry: Windows 48, Linux 49,
  macOS 49.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The schema step, both ways, on the released binary** (§6 step 5's rule for a release
  that moves a schema constant). The Linux archive's `mindfork` in place of the debug
  build, beside the published 0.27.0, on a copy of 0.27.0's own root of the rubric
  (hashes matching those taken before the rubric's forward step):
  - *Forward, with a fork*: the TUI in a pty, `/fork 2` in the rubric chat. All nine
    chat files stamped 9, one with a branch of two messages. One `pre-migrate-*.zip`,
    whose manifest says `app_version 0.28.0` and `chat 8`; `cache.db` at 3. `stats`:
    fingerprint `bfc40363e2fe0e1c`, the debug build's, and "messages in branches: 2
    (branches: 1)". The released binary on a copy of what it wrote starts again, exit 0.
  - *0.27.0 on what it wrote*: refuses at start, "schema 9, supported 8", exit 1; all
    25 stored files byte for byte as they were.
  - *The way back*: 0.27.0 restores that `pre-migrate-*.zip` in place with no warning,
    exit 0, fingerprint `3d180bd21ebde878`. Its TUI starts (exit 0) and leaves `cache.db`
    at 2.
  - *The golden fixtures as they are*: a root made by the released binary's `import`,
    with the seven golden chat files (v1, v3–v8) unstepped. Its TUI starts (exit 0) and
    stamps all seven 9, one `pre-migrate-*.zip`. `stats` gives fingerprint
    `c91300357726e5e0` before and after the step; 0.27.0's `stats` notes newer data.
- **Branches in the released binary's demo.** `mindfork demo` in a pty: the draft sent,
  `Ctrl+R`, and the reply's header reads `‹2/2› #6`. A click on the `‹` turns it to
  `‹1/2› #6`. Exit 0.
- **The demo for the browser.** Its manifest says format 2, application 0.28.0, commit
  `4affefbf`. It was served locally on a free port and opened in a headless Chromium (the
  0.27.0 check's Playwright venv, browser and libraries, still in that session's
  scratchpad).
  - **Start** gave a machine ready 0.7 s after the click; its own `readyAt` was 0.57 s.
  - `F1` drew "About · mindfork v0.28.0", read from the xterm buffer.
  - 18 requests went out, all to the page's own origin, with no console error.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` last installed packages on 989, built from that
  pull request's commit, since its privacy RTFs are under `packaging/`.
- **Published, and what followed** (the owner, 02:29:39Z; immutable).
  - `crates-io.yml` (run 44661188353) published the crate in 3 min 52 s. `mindfork
    0.28.0` was on the registry at 02:33:27Z (5 516 243 bytes), 3 min 48 s after the
    publication; crates.io's newest version is 0.28.0.
  - `aur.yml` (run 44661188343) built, installed and ran `mindfork-rs-bin` 0.28.0 on
    Arch in 39 s (`installed: mindfork 0.28.0`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.27.0.
  - The deploy (run 44661665625, `workflow_run`) started five seconds after crates.io
    completed. Its gate found 0.28.0 published, and "Deploy to mindfork.io" succeeded
    at 02:34:15Z, **4 min 36 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-28-0/`, and the blog heads with
      "mindfork 0.28.0 — branches inside a chat";
    - the home page says `"softwareVersion": "0.28.0"`, and `/llms.txt` lists the post;
    - `releases/latest` resolves to `v0.28.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.28.0/`, whose manifest names commit `4affefbf`.
    In the headless Chromium it was ready 2.1 s after **Start**, `F1` said "About ·
    mindfork v0.28.0", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.28.1 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.28.1`.
  The owner asked for the next version's release on 2026-11-21, after 1001 had merged.
  It contains:
  - `Cargo.toml` `0.28.0 → 0.28.1`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.28.1] — 2026-11-21`, under the lead paragraph
    "Gemini 4 and Gemma 4 think as they are asked to, and a reply Gemini throws away is
    told", with the **Data** section rewritten from the release's measurement (below), a
    fresh `[Unreleased]` and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.28.0`:
  - 997: thinking levels for every Gemini model after 2.x, and a text reply's signature
    kept as `Message::thought_signature` ([engine.md](engine.md), "Gemini 4 takes
    thinking levels");
  - 1001: a reply Gemini discards as `MALFORMED_RESPONSE` is told in the feed, its
    thoughts stored (merged 2026-11-21 00:46:53Z, `3fda6049`; [engine.md](engine.md), "a
    reply Gemini discards as malformed");
  - 1000: rustdoc warnings fail the lints on Linux, Windows and macOS, and the 59 broken
    doc links are fixed ([quality.md](quality.md));
  - 996, 998 and 999: documentation. No dependency or action bump.
- **A PATCH.** Three items under *Fixed* and one under *Data*; no setting, key, tool or
  command is added. No schema constant moved: settings 7, profiles 1, chats 9,
  database 1, `cache.db` 3.
- **The `Data` rubric, by measurement.**
  - `git diff v0.28.0` over the storage paths (`src/shared/storage`,
    `src/shared/config.rs`, `src/entities`, `data_migration.rs`, `backup.rs`) holds one
    stored thing: `Message::thought_signature`, an additive `Option<String>` that is not
    written when empty (ADR 0006 F12). The other two files there change doc comments
    only (1000). No stored enum gains a value: the `finish: error` 1001 writes is one of
    `MessageFinish`'s four since 0.9.9.
  - **Measured with the published 0.28.0.** That is the Linux archive kept from the
    0.28.0 draft check, whose sha256 `944a04b3…` matches the release's
    `sha256sums.txt`. It ran beside a debug build of this branch, each binary pointed at
    one root by a `defaults.json` of mode `path`, with the stored files hashed between
    the steps.
  - **The root.** 0.28.0's `mindfork import` made a profile and two chats (four messages
    and two). `settings.json` was then set to the Gemini mode, `gemini-4-hydrogen`, the
    key named by `api_key_env`, thoughts on. `MINDFORK_LLAMA_BIN`, set in this machine's
    environment, has to be kept from both binaries: it puts the engine back in the
    managed mode at start. The first try showed "chat: not configured" that way, and
    the root was made again.
  - **This version writes the field.** Its TUI in a pty asked one question in the
    rubric chat, and `gemini-4-hydrogen` answered. The chat file holds the reply with a
    `thought_signature` of 1368 characters. Exit 0. Both binaries' `stats` print 2
    chats, 8 messages, fingerprint `3ede7af8768ff146`, and are equal apart from the
    version.
  - **0.28.0 reads it.** Its TUI opened the chat with all six messages, twice, exit 0,
    and changed none of the stored files.
  - **0.28.0 saves it.** A question asked in 0.28.0's TUI was answered; its client asks
    Gemini 4 for a budget, which the model takes. The file it wrote holds 8 messages at
    schema 9 and no `thought_signature`. Its first six messages are the earlier file's,
    field for field, apart from the signature.
  - **This version goes on.** Its TUI answered a third question in that file. The new
    reply's signature is 2120 characters, and the two replies before it have none. Both
    `stats`: 12 messages, fingerprint `cd11a190efb59124`. No step made a
    `pre-migrate` backup.
  - The copies stay in the session's scratchpad; nothing in them needs a fix.
- **No rehearsal.** `git diff v0.28.0 -- packaging tools` is empty. Under `.github`
  only `ci.yml` (1000's rustdoc step) and the pull-request template changed, no file of
  the release pipeline.
  - `release_guard.py --tag v0.28.1` accepts the tag, with the `[0.28.1]` section as its
    notes (37 lines).
  - Its self-tests, `site_release_gate.py`'s, `site_webdemo.py`'s and
    `aur_package.py`'s are clean, and `site_llms_txt.py --check` matches.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5155 unit tests green, 323 ignored on this Linux build; the source holds
  330 `#[ignore]`. CLAUDE.md said 5153 after 1001 and now says 5155. The release adds no
  code.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1002 (14:52:39Z) and set `v0.28.1` on the merge commit `e79ce9bc`,
  which was `origin/main`.
- **The run.** `release.yml` (run 44916222319) was green in all nine jobs in **19 min
  24 s** (14:53:02 → 15:12:26Z). Windows took the longest at 18 min 6 s, then macOS
  17 min 29 s, the demo for the browser 10 min 54 s, Linux 9 min 22 s and the animation
  5 min 49 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.28.0's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.28.1]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.28.0's byte for byte** (`cmp`
  against the 0.28.0 draft's files): the fixes are in the Gemini mode, which the reel
  does not show.
- **The archives** hold 0.28.0's file names, entry for entry: Windows 48, Linux 49,
  macOS 49. `PRIVACY.md` is still effective 2026-11-19.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The Linux binary on a copy of the rubric's data** (the root after the release PR's
  last step), driven in a pty as in the rubric. Beside it ran the published 0.28.0 on a
  second copy, as the control.
  - `mindfork --version` says 0.28.1. `stats` gives the root's fingerprint,
    `cd11a190efb59124`, as before.
  - A turn on `gemini-4-hydrogen` was answered, and the reply is stored with a
    signature of 2408 characters. Exit 0.
  - **The release's main fix.** With the model set to `gemma-4-31b-it` and thoughts
    on, the released binary's turn was answered with 12 lines of thoughts. Exit 0. The
    published 0.28.0's same turn on the other copy ended in its feed with Gemini's
    `400 INVALID_ARGUMENT`, *"Thinking budget is not supported for this model"*.
- **The demo for the browser.** Its manifest says format 2, application 0.28.1, commit
  `e79ce9bc`. It was served locally on port 8790, free by `ss -ltn`, and opened in a
  headless Chromium. That used the 0.27.0 check's Playwright venv, browser and
  libraries, still in that session's scratchpad.
  - **Start** gave a machine ready 0.6 s after the click; its own `readyAt` was 0.49 s.
  - `F1` drew "About · mindfork v0.28.1", read from the xterm buffer.
  - 18 requests went out, all to the page's own origin, with no console error. The
    server was stopped after the check.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` installed packages on 1002, built from that pull
  request's commit.
- **Published, and what followed** (the owner, 18:07:10Z; immutable).
  - `crates-io.yml` (run 44933751379) published the crate in 3 min 58 s. `mindfork
    0.28.1` was on the registry at 18:11:08Z (5 525 551 bytes), 3 min 58 s after the
    publication; crates.io's newest version is 0.28.1.
  - `aur.yml` (run 44933751313) built, installed and ran `mindfork-rs-bin` 0.28.1 on
    Arch in 32 s (`installed: mindfork 0.28.1`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.28.0.
  - The deploy (run 44934123323, `workflow_run`) started four seconds after crates.io
    completed. Its gate found 0.28.1 published, and "Deploy to mindfork.io" succeeded
    at 18:11:55Z, **4 min 45 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-28-1/`, and the blog heads with
      "mindfork 0.28.1 — Gemini 4 and Gemma 4 think as they are asked to";
    - the home and install pages say `"softwareVersion": "0.28.1"`, and `/llms.txt`
      and the sitemap list the post;
    - `releases/latest` resolves to `v0.28.1`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.28.1/`, whose manifest names commit `e79ce9bc`.
    In the headless Chromium it was ready 1.7 s after **Start**, `F1` said "About ·
    mindfork v0.28.1", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.28.2 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.28.2`.
  The owner asked for the next version's release on 2026-11-25, after 1013 had merged.
  It contains:
  - `Cargo.toml` `0.28.1 → 0.28.2`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.28.2] — 2026-11-25`, under the lead paragraph
    "A backup keeps every file's time to the second", with a **Data** section written
    from the release's measurement (below), a fresh `[Unreleased]` and the comparison
    links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.28.1`:
  - 1013: `zip` 9.1.3 → 9.8.2, whose raw copy keeps the `UT` field
    (zip-rs/zip2#1285), and the big entry's hand-written headers write it too
    ([storage.md](storage.md), "`zip` 9.1.3 → 9.8.2");
  - 1011: `url` 2.5.9, past RUSTSEC-2026-0592, with the cargo-deny action's bump
    ([ci.md](ci.md));
  - 1012: the `taiki-e/install-action` pin, 2.90.3 → 2.90.6;
  - 1006, 1007, 1009 and 1010: tests only — bounded waits, and behaviours found
    unasserted by a sample of mutants ([quality.md](quality.md));
  - 1003, 1004, 1005 and 1008: documentation.
- **A PATCH.** One item under *Fixed*, one under *Security*, one under *Data*; no
  setting, key, tool or command is added. No schema constant moved: settings 7,
  profiles 1, chats 9, database 1, `cache.db` 3. Outside the tests, `git diff v0.28.1 --
  src` changes the backup's dates (`dates.rs`, `chunked.rs`, `parallel.rs`) and the
  About dialog's `zip` credit, nothing else.
- **The `Data` rubric, by measurement.**
  - `git diff v0.28.1` over the storage paths (`src/shared/storage`,
    `src/shared/config.rs`, `src/entities`, `data_migration.rs`) is empty. No stored
    enum gains a value. What this version writes differently is a backup: each entry's
    two headers carry `UT`, nine bytes more.
  - **Measured with 0.28.1 built from its tag** (`e79ce9bc`, a worktree with a target
    directory of its own, 2 min 6 s). The session had no copy of the published archive.
    Three roots, each binary pointed at its own by a `defaults.json` of mode `path`;
    `MINDFORK_LLAMA_BIN`, `MINDFORK_MODEL` and `MINDFORK_ENGINE_URL` kept from both.
  - **The root**: a copy of the dev data root without `backups/` and `logs/` — 324 MB,
    `data.db` 194 MB, so the big entry's chunked path ran. Its files were hashed before
    and after the steps and did not change.
  - **This version writes, 0.28.1 reads.** 0.28.2 made an encrypted backup (628
    entries). `mindfork stats <archive> --json` by both binaries is equal apart from the
    version and the time, fingerprint `145c3acb61ea86fe` — the live root's. 0.28.1
    restored it with `TZ=America/New_York` into an empty root: 626 files identical, and
    627 of 627 dated as their sources to the second — 0.28.1 already reads `UT` first.
    The other two: `data.db` is the archive's compacted copy, and `cache.db` is never
    backed up. `stats` on the restored root: the same fingerprint.
  - **0.28.1 writes, this version reads.** 0.28.1's backup of the same root, restored by
    0.28.2: the same fingerprint, every file identical but `data.db` — one byte against
    0.28.1's restore, offset 43, the low byte of SQLite's schema cookie — and the dates
    as before: 283 to the second and 344 not, each of the five shown a second early —
    the DOS field's even second.
  - No step made a `pre-migrate` backup. The roots, the archives and the 0.28.1 build
    were deleted: they held the dev root's chats.
- **No rehearsal.** `git diff v0.28.1 -- packaging tools` is empty. Under `.github`,
  `release.yml`, `packaging.yml`, `ci.yml`, `web-demo.yml` and `audit.yml` changed only
  by pinned actions' patch bumps (1011, 1012). `web-demo.yml` and `packaging.yml` ran
  the new `install-action` on 1012, which installs `cargo-about` as `release.yml` does.
  - `release_guard.py --tag v0.28.2` accepts the tag, with the `[0.28.2]` section as its
    notes (31 lines).
  - Its self-tests, `site_release_gate.py`'s, `site_webdemo.py`'s and
    `aur_package.py`'s are clean, and `site_llms_txt.py --check` matches.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5177 unit tests green, 323 ignored on this Linux build. The release adds no
  code.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1014 (22:59:17Z) and set `v0.28.2` on the merge commit `8104cf68`,
  which was `origin/main`.
- **The run.** `release.yml` (run 45717951283) was green in all nine jobs in **17 min
  56 s** (23:00:46 → 23:18:42Z). macOS took the longest at 16 min 35 s, then Windows
  14 min 23 s, the demo for the browser 12 min 20 s, Linux 10 min 2 s and the animation
  5 min 28 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.28.1's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.28.2]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.28.1's byte for byte** (`cmp`
  against the published 0.28.1's files, downloaded and checked against its
  `sha256sums.txt`): the fix is in the backup, which the reel does not show.
- **The archives** hold 0.28.1's file names, entry for entry: Windows 48, Linux 49,
  macOS 49. `THIRD-PARTY-NOTICES.md` names `zip` 9.8.2; `PRIVACY.md` is still effective
  2026-11-19.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The released Linux binary on a copy of the dev root** (324 MB, as in the rubric), its
  own `defaults.json` per root. `mindfork --version` says 0.28.2; `stats` gives the
  root's fingerprint, `145c3acb61ea86fe`.
  - **The release's fix.** Its encrypted backup holds 628 entries, every one with `UT`
    in its local and its central header (Python's `zipfile`). The same binary restored
    it under `TZ=America/New_York` into an empty root: 627 of 627 files dated as their
    sources to the second, and the same fingerprint. The copies were deleted.
- **The demo for the browser.** Its manifest says format 2, application 0.28.2, commit
  `8104cf68`, and its 33 files match their hashes. It was served locally on port 8790,
  free by `ss -ltn`, and `curl` read that manifest back before the browser opened it.
  - The earlier sessions' browser toolchain was gone. Installing Playwright was refused
    in auto mode until the owner allowed it in the chat; then a scratch venv
    (Playwright 1.65.2), `chromium-headless-shell` and its missing libraries by
    `apt-get download`, as the 0.27.0 check did.
  - **Start** gave a machine ready 0.6 s after the click. `F1` drew "About · mindfork
    v0.28.2", read from the xterm buffer.
  - 18 requests went out, all to the page's own origin — one of them a `blob:` URL the
    page makes, which the first version of the check script counted as foreign — and
    no console error. The server was stopped after the check.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` installed packages on 1014, built from that pull
  request's commit.
- **Published, and what followed** (the owner, 23:42:51Z; immutable).
  - `crates-io.yml` (run 45723456276) published the crate in 3 min 19 s. `mindfork
    0.28.2` was on the registry at 23:46:07Z (5 535 961 bytes), 3 min 16 s after the
    publication; crates.io's newest version is 0.28.2.
  - `aur.yml` (run 45723456247) built, installed and ran `mindfork-rs-bin` 0.28.2 on
    Arch in 33 s (`installed: mindfork 0.28.2`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.28.1.
  - The deploy (run 45723876608, `workflow_run`) started six seconds after crates.io
    completed. Its gate found 0.28.2 published, and "Deploy to mindfork.io" succeeded
    at 23:47:03Z, **4 min 12 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-28-2/`, and the blog heads with
      "mindfork 0.28.2 — a backup keeps every file's time to the second";
    - the home and install pages say `"softwareVersion": "0.28.2"`, and `/llms.txt`
      and the sitemap list the post;
    - `releases/latest` resolves to `v0.28.2`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.28.2/`, whose manifest names commit `8104cf68`.
    In the headless Chromium it was ready 2.0 s after **Start**, `F1` said "About ·
    mindfork v0.28.2", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Post-M9: the web demo's ALSA pin moved to 0.5 — a superseded build loses its mirrors (done)

Branch `fix/web-demo-alsa-pin`. The owner asked why 1019 was red: Dependabot's bump of
`taiki-e/install-action`, which runs `web-demo.yml` because it edits that file.

- **Not the bump.** The run failed twice, seven hours apart (run 46367464001, 06:36Z and
  the owner's re-run at 13:38Z), in "The 32-bit build" — before the step the bump
  changes. `build_i686.sh`: *"libasound2t64_1.2.11-1ubuntu0.3_i386.deb is at none of the
  sources"*. `packaging.yml` on the same pull request installed `cargo-about` with the
  new action.
- **Two of the three sources had gone stale together.** Ubuntu replaced
  `1.2.11-1ubuntu0.3` with `0.5` on 2026-11-26 (Launchpad's publishing record), and
  kernel.org's and MIT's mirrors answer 404 for `0.3`. They carry what the archive
  publishes today — as the script's comment said — so the fix of 0.26.0's outage had
  become Launchpad alone. The last green run, on 2026-11-23, had taken both packages
  from Launchpad in about a second each, so nothing had shown it.
- **The third was failing part of the time.** Both CI attempts gave up on Launchpad
  after 21.3 s, and `curl -s` did not say why. From the droplet, all fifteen downloads
  of a `0.3` package from Launchpad or its file store succeeded, three of them in
  22–24 s; in one, where only the file store was asked, the first byte took 21.6 s. Of
  the first two requests for the `0.5` packages, one took 23.8 s and the other was a
  **503 from `launchpadlibrarian.net` after 20.9 s**. That fits CI's 21.3 s; CI's own
  answer was not recorded, so it stays an inference.
- **The pin is `0.5` now**, for both packages. Its hashes are those of the archive's
  i386 index (`noble-updates` and `noble-security`): each suite's `InRelease` verified
  with `gpgv` against Ubuntu's archive keyring, its `Packages.xz` against that file.
  Both mirrors serve both files with these hashes. `0.5` is a security update, for
  CVE-2026-90781 (a one-byte overrun) and CVE-2026-96674 (an integer overflow) in
  alsa-lib, and the demo's machine carries this library.
- **A source passed over says why**: curl's own error (`-S`), then the status, the URL
  that gave it — after a redirect, the file store's — and the time; a file that is not
  the pinned one is called that. The order, the one try and the minute each are
  unchanged.
- **Checked on the droplet.** The script's function, run alone: both packages from
  Launchpad, then both from kernel.org with Launchpad left out; `0.3` from the mirrors
  (404 on both) and a hash no file has (*"not the pinned file"* on both) exit 1; after
  a host that does not resolve (curl 6) and one that hangs (curl 28, at 15 s) the file
  comes from kernel.org; nothing is left behind. The script up to its cargo build, in
  a root of its own, makes the sysroot from nothing in 5.3 s. shellcheck is clean. The
  build and the machine are `web-demo.yml`'s, on this pull request.
- **Left as it is.** The next ALSA update will empty the mirrors again. Keeping the
  two packages somewhere of our own would end that; it is a decision for the owner,
  since it means hosting LGPL binaries. And a desk's finished `target/web-demo/sysroot`
  is kept when the pin moves: delete it to build with the new one (the runners start
  from nothing).
- No Rust changed, so the test count is the same and no live run is needed. No
  CHANGELOG entry: the application is the same.

### Release 0.29.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.29.0`.
  The owner asked for the next version's release on 2026-11-30, after 1019 had merged.
  It contains:
  - `Cargo.toml` `0.28.2 → 0.29.0`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.29.0] — 2026-11-30`, under a lead paragraph on
    MCP servers, with the **Data** section rewritten from the release's measurement
    (below) and moved after *Fixed*, a fresh `[Unreleased]` and the comparison links;
  - CLAUDE.md's status heading;
  - the privacy policy (below): `PRIVACY.md`, its Russian translation, the site's page
    and both privacy RTFs;
  - `mcp/` in the backup's contents in install.md §2.2 and architecture §7 — install.md's
    list also lacked `files/`, `workspace/` and `stories/` — and a lesson in
    [lessons.md](../lessons.md) §8;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.28.2`:
  - the MCP track ([tools.md](tools.md), [docs/research/mcp-2026.md](../research/mcp-2026.md)):
    1016 the result shapes and the stderr reason; 1021 a restart of only the server an
    edit changed; 1022 a changed catalog that holds only the changed tools, with
    `mcp/<server>.json`; 1023 the window that shows the change;
  - 1024: the web demo's ALSA pin (above);
  - 1017, 1018, 1019 and 1020: pinned actions' bumps (`configure-aws-credentials` 6.3.1,
    `cargo-deny-action` 2.1.4, `install-action` 2.90.11, `sonarqube-scan-action` 8.5.1);
  - 1015: the 0.28.2 journal.
- **A MINOR.** The changelog has *Added* and *Changed* items. No schema constant moved:
  settings 7, profiles 1, chats 9, database 1, story 1, story calls 1, `cache.db` 3. No
  crate changed: `Cargo.lock` differs from 0.28.2's by the version alone.
- **The changelog reconciled.** The window's item said the old and new text stand
  "side by side". The window, opened in a pty, shows one text with the changes marked in
  it, and the item now says that. No other item is contradicted by a later stage.
- **The privacy policy was behind the release again.** Three statements had gone stale
  and one had never been made:
  - §6 said an MCP server's error output is logged only at a raised level. Since 1016
    `log_tail` writes its last lines (40 at most) at `warn` when a server fails to start
    or exits on its own, and the default filter is `info`;
  - §3.6 said a server that changes its tool set has to be approved again. Since 1022
    only a tool whose text changed is held, and an added one is off in the profiles;
  - §7's list of what a backup contains lacked `mcp/`;
  - §2's table had no row for `mcp/<server>.json`, which is new.

  The effective date is now 2026-11-30. The Russian translation carries the same, and
  `site_legal_pages.py` and `wizard_rtf.py` regenerated the copies.
- **The `Data` rubric, by measurement.**
  - Over the storage paths (`src/shared/storage`, `src/shared/config.rs`,
    `src/entities`, `data_migration.rs`), `git diff v0.28.2` holds only
    `JsonStore::{load,save}_mcp_catalog`. No stored enum gains a value. `catalog_hash`,
    which makes the pin, is the same function in both versions. What is new on disk is
    `mcp/<server>.json` and its `.bak`, and `mcp` in the backup's `TOP_DIRS`.
  - **Measured with the published 0.28.2**: the Linux archive kept from its draft check,
    whose sha256 `83a59123…` matches the release's `sha256sums.txt`. It ran beside a
    debug build of this branch, taken before the policy edit (that changes only text
    the binary shows). Each was pointed at one root by a `defaults.json` of mode
    `path`, with `MINDFORK_LLAMA_BIN`, `MINDFORK_MODEL`, `MINDFORK_ENGINE_URL` and
    `MINDFORK_EMBED_URL` dropped. The TUIs ran in a pty read by pyte. The stored files
    were hashed before and after every step, `logs/` and `backups/` left out.
  - **The root**: 0.28.2's `mindfork import` of one profile and two chats (six
    messages), and a Python standard-library MCP server, `srv`, whose catalog a file
    beside it picks. 0.28.2 approved `read` and `write` (pin `7e54fd83`), with no
    `mcp/`. 0.28.2's `stats` gave fingerprint `54360564425fb075` then; both versions'
    gave the same after step 1 and after step 10. Every run below exited 0, and none
    made a backup.

    | Step | Version, catalog | Result | Written |
    |---|---|---|---|
    | 1 | 0.29.0, the same | ready, 2 tools; the pin kept | `mcp/srv.json` |
    | 2 | 0.28.2, the same | ready, 2 tools | nothing |
    | 3 | 0.29.0, `copy` added | ready, 3 tools; the pin moved to `a5253bc8` | the record, the settings |
    | 4 | 0.28.2, the same | ready, 3 tools | nothing |
    | 5 | 0.29.0, `read`'s description changed | `read` held, 2 tools ready; the pin kept | nothing |
    | 6 | 0.28.2, the same | the whole server held | nothing |
    | 7 | 0.28.2, confirmed | ready, 3 tools; the pin moved to `98f433b7` | the settings; the record is now stale |
    | 8 | 0.29.0, the same | `read` held once more; the window showed the new text, and Enter confirmed it | the record; the settings saved again, unchanged |
    | 9 | 0.29.0, again | ready, 3 tools | nothing |
    | 10 | 0.28.2, the same | ready, 3 tools | nothing |

  - Step 8 is the one thing a person going back and forth will notice. It errs on the
    safe side, and the *Data* section says so.
  - **An upgrade that meets a catalog already changed.** A root restored from 0.28.2's
    backup, with pin `98f433b7` and no `mcp/`, opened by 0.29.0 with another catalog:
    all three tools held, "nothing approved to compare with" and the current text in
    the window, nothing recorded after `Esc`.
  - **Backups, encrypted.** 0.29.0's holds `mcp/srv.json` and `mcp/srv.bak` (10
    entries); 0.28.2's of the same root has neither (8). 0.29.0's manifest has the same
    schemas as above, but story 0, since the root has no story. Both versions' `stats`
    of 0.29.0's unencrypted archive give the same counts and fingerprint.
    - 0.28.2 restores 0.29.0's archive into an empty root with no warning. Every file
      is identical but `data.db`, which a backup compacts, and `cache.db`, which it
      never packs; the fingerprint is the same, and its TUI shows three tools ready.
    - Over a root with a stale `mcp/srv.json` and a foreign `mcp/other.json`, 0.28.2
      brings `srv.json` back and leaves `other.json`: it does not clear a folder it does
      not know.
    - 0.29.0 restores 0.28.2's archive with no warning. Over a root with `mcp/` it
      removes the folder, and its `pre-restore` copy holds it. The next start finds the
      pin matching, holds nothing and records the catalog.
    - A root with `read` held and unconfirmed, backed up by 0.29.0 and restored by
      0.28.2, still holds `read` when 0.29.0 opens it.
  - The roots, the archives and the scripts stay in the session's scratchpad; they hold
    only the test's data.
- **No rehearsal.** `git diff v0.28.2 -- packaging tools .github` holds this PR's two
  RTFs, `build_i686.sh` (1024) and the actions' pins.
  - The release's web-demo steps ran green on 1024, with the new ALSA pin, and on 1019,
    with the new `install-action`. `packaging.yml` ran with that action on 1019 too.
  - `site.yml` deployed `main` with the new `configure-aws-credentials` (run
    46429947065).
  - `release_guard.py --tag v0.29.0` accepts the tag, with the `[0.29.0]` section as
    its notes (68 lines).
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request, and the installer with the new RTFs to `packaging.yml`.
- **Tests:** 5219 unit tests green, 327 ignored on this Linux build. The release adds no code. The MCP smokes
  ran live on their own pull requests and were not run again here.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1025 (16:19:34Z) and set `v0.29.0` on the merge commit `8ae30f05`,
  which was `origin/main`. `site.yml` held its deploy, as it should.
- **The run.** `release.yml` (run 46460747170) was green in all nine jobs in **19 min
  3 s** (16:20:28 → 16:39:31Z). Windows took the longest at 17 min 41 s, then macOS
  14 min 57 s, the demo for the browser 13 min 30 s, Linux 7 min 36 s and the animation
  5 min 52 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.28.2's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.29.0]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.28.2's byte for byte** (`cmp` against
  the files kept from 0.28.2's draft check, which match its published sums): the reel
  does not show MCP. The English dark GIF was looked at.
- **The archives** hold 0.28.2's file names: Windows 48 entries, Linux 49, macOS 49. In
  each, `PRIVACY.md` is effective 2026-11-30, and it and its Russian translation have
  the `mcp/<server>.json` row.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The released Linux binary on a copy of the dev root**: 324 MB, 291 chats, 1 472
  messages. It says 0.29.0.
  - **The copy had to be made quiet first.** Its settings name the OpenAI engine and
    hold three stored keys, which decrypt on this machine, and its profile has the
    messenger bridge and follow-ups on. The TUI ran with `api_keys` emptied in the copy,
    and with every `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable dropped.
  - The TUI exited 0, the log had no warning or error, and no backup was made. `stats`
    gave `145c3acb61ea86fe` before and after, the fingerprint it had at 0.28.2's
    check. Only `cache.db` changed.
  - Its encrypted backup holds 628 entries. It restored it into an empty root with the
    same fingerprint: only `data.db` (compacted) and `cache.db` (never packed) differ,
    and 627 of 627 files are dated as their sources to the second. The copies were
    deleted.
- **The release's feature, on the released binary**: the rubric's held root, opened with
  the changed catalog. The row read "ready · tools: 2 · in profile: 0 · held: read". In
  the window the added sentence was green and underlined. `Esc` left `read` held;
  `Enter`, `Enter` confirmed, three tools were ready, and the record had the new text.
- **The demo for the browser.** Its manifest says format 2, application 0.29.0, commit
  `8ae30f05`, and its 33 files match their hashes. It was served locally on port 8790,
  free by `ss -ltn`, and `curl` read that manifest back before the browser opened it.
  The browser toolchain was 0.28.2's, still in its session's scratchpad.
  - **Start** gave a machine ready 0.8 s after the click. `F1` drew "About · mindfork
    v0.29.0", read from the xterm buffer.
  - 18 requests went out, none to another origin, and there was no console error. The
    server was stopped after the check.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` installed packages on 1025, built from that pull
  request's commit.
- **Published, and what followed** (the owner, 21:01:05Z; immutable).
  - `crates-io.yml` (run 46512221371) published the crate in 3 min 13 s. `mindfork
    0.29.0` was on the registry at 21:04:15Z (5 569 512 bytes), 3 min 10 s after the
    publication; crates.io's newest version is 0.29.0.
  - `aur.yml` (run 46512221690) built, installed and ran `mindfork-rs-bin` 0.29.0 on
    Arch in 35 s (`installed: mindfork 0.29.0`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.28.2.
  - The deploy (run 46512807979, `workflow_run`) started four seconds after crates.io
    completed. Its gate found 0.29.0 published, and "Deploy to mindfork.io" succeeded
    at 21:05:24Z, **4 min 19 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-29-0/`, and the blog, the home page,
      `/llms.txt` and the sitemap link it;
    - the home and install pages say `"softwareVersion": "0.29.0"`;
    - `/privacy/` is effective 2026-11-30 and has the `mcp/<server>.json` row;
    - `releases/latest` resolves to `v0.29.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.29.0/`, whose manifest names commit `8ae30f05`.
    In the headless Chromium it was ready 2.2 s after **Start**, `F1` said "About ·
    mindfork v0.29.0", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.30.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.30.0`.
  The owner asked for the next version's release on 2026-12-03, after 1029 had merged.
  It contains:
  - `Cargo.toml` `0.29.0 → 0.30.0`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.30.0] — 2026-12-03`, under a lead paragraph on
    the search and the diagram, with a *Fixed* item found at release time (below), the
    **Data** section rewritten from the release's measurement, a fresh `[Unreleased]`
    and the comparison links;
  - CLAUDE.md's status heading;
  - a test in `mermaid.rs` for the diagram that crashed 0.29.0, and the minimum
    `mermaid-text` raised to 0.58.0 in its module doc, `Cargo.toml`'s comment, spec
    §11.4 and the research doc's status; a lesson in [lessons.md](../lessons.md) §10;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.29.0`:
  - 1030: the person's search leaves tool results out, *Search in tool results* to
    bring them back, a tool hit opened at its calling round
    ([ui-screens.md](ui-screens.md));
  - 1027, 1028 and 1029: Dependabot's crate bumps — the minor-and-patch group of twelve
    (`zip` 9.9.0, `flate2` 1.1.11, `uuid` 1.29.3, `regex` 1.13.2 and others), `scraper`
    0.27 → 0.29 (with `html5ever` 0.40, `selectors` 0.41, `cssparser` 0.38) and
    `mermaid-text` 0.57 → 0.58. Each also carried the About dialog's versions and
    `pin-project-lite` 0.2.19, since 0.2.17 had been yanked and `cargo-deny` went red.
    46 crates differ in `Cargo.lock`, eleven of them only dropped from the graph;
  - 1026: the 0.29.0 journal.
- **A MINOR.** The changelog has *Added*, *Changed* and *Fixed* items. No schema
  constant moved: settings 7, profiles 1, chats 9, database 1, story 1, story calls 1,
  `cache.db` 3.
- **A crash found in a dependency's release notes.** Reading the bumps' notes for what a
  person would see, `mermaid-text` 0.58.0 said a flowchart with a lone `/` or `\` as a
  box's label "no longer panics". `mermaid.rs` deliberately does not `catch_unwind` (the
  panic hook restores the terminal), so a panic there is the app's exit.
  - **Measured on the published 0.29.0**: a root holding one chat whose reply is
    `flowchart LR / A[/] --> B[\]`, imported with `mindfork import`. The TUI opens the
    last chat by itself, and at that first start 0.29.0 exited with code 101: "panicked
    at …/mermaid-text-0.57.0/src/parser/flowchart.rs:846:29: byte range starts at 2 but
    ends at 1". This version, on the same root, drew two boxes holding `/` and `\` and
    exited 0. So a person with such a reply could not start 0.29.0 again without
    turning the diagrams off in `settings.json` by hand.
  - It became a *Fixed* item, and `a_box_holding_a_lone_slash_is_drawn` renders the
    diagram with both glyph sets. The published binary is its control; the test was not
    run against 0.57.0.
  - **Found along the way:** the seed first used `"content"` for the messages' text, as
    the rubric's seed of 0.29.0 had. `mindfork import` accepts that key and stores
    empty messages, with no warning; the format's key is `text`. Not this release's to
    change; noted for the import's owner.
- **The `Data` rubric, by measurement.**
  - Over the storage paths, `git diff v0.29.0` holds one new stored thing: the settings'
    `interface.search_tool_results`, a bool. No stored enum gains a value. `cache.db`'s
    schema stays 3: the index already stored each row's role, and the setting filters
    at query time.
  - **Measured with the published 0.29.0**: the Linux archive kept from its draft check,
    whose sha256 `c0f3a662…` matches the release's `sha256sums.txt`, beside a debug build
    of this branch. Each was pointed at one root by a `defaults.json` of mode `path`,
    with every `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable dropped. The TUIs ran in
    a pty read by pyte, one `/search` per run, and the stored files were hashed before
    and after every step, `logs/` and `backups/` left out.
  - **The root**: 0.29.0's `mindfork import` of one profile and two chats. One chat's
    file was then given a `note_read` round whose `tool` result alone says
    "quokkaberry", while the person's first message says "marmalade". `cache.db` was
    deleted so that 0.29.0 would build the index. Both versions' `stats` gave
    fingerprint `ac17cf71b5731cba`, before the steps and after step 7.

    | Step | Version, setting | `/search quokkaberry` | Written |
    |---|---|---|---|
    | 1 | 0.29.0, absent | the `tool` hit (and "marmalade" found) | `cache.db`; the chat file, edited by hand, saved again |
    | 2 | 0.30.0, absent | "Nothing found" ("marmalade" found) | `cache.db` |
    | 3 | 0.30.0, turned on in *Settings → Interface → Behavior* | the `tool` hit; `Enter` opened the chat at the `note_read(pantry)` round | `settings.json`, `.bak` |
    | 4 | 0.29.0, `true` in the file | the `tool` hit | `cache.db`; the key left in the file |
    | 5 | 0.30.0, `true` | the `tool` hit | `cache.db` |
    | 6 | 0.29.0 toggles *Table row separators* | — | `settings.json` without the key |
    | 7 | 0.30.0, absent again | "Nothing found" | `cache.db` |

  - Every run exited 0, and the log has no warning or error. The index was built once,
    by 0.29.0 ("indexed=2"); every later run of either version reconciled it with
    "unchanged=2", so neither rebuilds the other's.
  - **Backups, encrypted**, from the root with the key `true`. 0.29.0 restores 0.30.0's
    into an empty root, and 0.30.0 restores 0.29.0's, both with no warning. Each
    restored `settings.json` holds the key as it was in the source, the fingerprint is
    the same, and 0.30.0 on each finds the `tool` hit.
  - The roots and the scripts stay in the session's scratchpad; they hold only the
    test's data.
- **No rehearsal.** `git diff v0.29.0 -- .github packaging tools` is empty.
  - `release_guard.py --tag v0.30.0` accepts the tag, with the `[0.30.0]` section as its
    notes (43 lines).
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5226 unit tests green, 327 ignored on this Linux build; the one added is the
  diagram's. **The fetch path's crates changed** (`scraper` 0.29, `html5ever` 0.40), so
  its network smokes ran on the droplet: six of `fetch.rs`'s seven passed — the V docs
  page with its code, the Windows-1251 page, the spec whole, a YouTube link, a fetch
  without a summary, and the summary smoke skipped for want of an engine — and
  `live_search_returns_results` passed. `live_pages_over_the_ceiling_say_where_they_end`
  failed on its first URL, before reaching its HTML one: gutenberg.org answers 503 to
  this host for every page, its home page included (`curl`), so the refusal is the
  site's. No model takes part in this release, so no other live smoke was run.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1031 (00:56:00Z) and set `v0.30.0` on the merge commit `30ef6c7a`,
  which was `origin/main`. `site.yml` held its deploy, as it should: the gate passed and
  the build and deploy were skipped (run 47007318279).
- **The run.** `release.yml` (run 47007425780) was green in all ten jobs in **16 min
  19 s** (00:56:52 → 01:13:11Z). Windows took the longest at 15 min 6 s, then the demo
  for the browser 10 min 47 s, Linux 8 min 9 s, macOS 7 min 14 s and the animation
  5 min 8 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.29.0's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.30.0]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.29.0's byte for byte** (`cmp` against
  the files kept from 0.29.0's draft check): the reel does not show the search.
- **The archives** hold 0.29.0's file names: Windows 48 entries, Linux 49, macOS 49.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The released Linux binary on a copy of the dev root**: 402 MB, 291 chats, 1 472
  messages. It says 0.30.0.
  - The copy was made quiet first, as for 0.29.0: `api_keys` emptied (three stored
    keys, the OpenAI engine), and every `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable
    dropped.
  - The TUI exited 0, and `F1` drew the About window titled "mindfork v0.30.0" (the
    root's interface is Russian). `stats` gave
    `145c3acb61ea86fe` before and after, the fingerprint of 0.29.0's check. No stored
    file changed, no backup was made, and the log has no warning or error from the run.
  - Its encrypted backup holds 628 entries. It restored it into an empty root with the
    same fingerprint: only `data.db` (compacted) and `cache.db` (never packed) differ,
    and 627 of 627 files are dated as their sources to the second. The copies were
    deleted.
- **The release's feature, on the released binary**: a copy of the rubric's root, the
  key removed. `/search quokkaberry` said "Nothing found", while "marmalade" found the
  person's message. *Search in tool results*, toggled in Settings, wrote `true`, and
  the same search then found the `tool` hit.
- **The diagram that closed 0.29.0**, on the released binary: the chat holding
  `A[/] --> B[\]` opened by itself at the start, both boxes drawn, exit 0.
- **The demo for the browser.** Its manifest says format 2, application 0.30.0, commit
  `30ef6c7a`, and its 33 files match their hashes. It was served locally on port 8790,
  free by `ss -ltn`, and `curl` read that manifest back before the browser opened it.
  The browser toolchain was 0.28.2's, still in its session's scratchpad.
  - **Start** gave a machine ready 0.8 s after the click. `F1` drew "About · mindfork
    v0.30.0", read from the xterm buffer.
  - 18 requests went out, none to another origin, and there was no console error. The
    server was stopped after the check.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed.
- **Published, and what followed** (the owner, 01:30:11Z; immutable).
  - `crates-io.yml` (run 47012078944) published the crate in 4 min 9 s. `mindfork
    0.30.0` was on the registry at 01:34:17Z (5 574 396 bytes), 4 min 6 s after the
    publication; crates.io's newest version is 0.30.0.
  - `aur.yml` (run 47012078645) built, installed and ran `mindfork-rs-bin` 0.30.0 on
    Arch (`installed: mindfork 0.30.0`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.29.0.
  - The deploy (run 47012676686, `workflow_run`) started five seconds after crates.io
    completed. Its gate found 0.30.0 published, and "Deploy to mindfork.io" succeeded
    at 01:35:11Z, **5 min after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-30-0/`, and the blog, the home page,
      `/llms.txt` and the sitemap link it;
    - the home and install pages say `"softwareVersion": "0.30.0"`;
    - `releases/latest` resolves to `v0.30.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.30.0/`, whose manifest names commit `30ef6c7a`.
    In the headless Chromium it was ready 2.1 s after **Start**, `F1` said "About ·
    mindfork v0.30.0", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.31.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.31.0`.
  The owner asked for the next version's release on 2026-12-15, after 1041 had merged.
  It contains:
  - `Cargo.toml` `0.30.0 → 0.31.0`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.31.0] — 2026-12-15`, under a lead paragraph on
    the edit and the import, the sections in the file's order (*Added*, *Fixed*,
    *Data*), the **Data** section rewritten from the release's measurement, a fresh
    `[Unreleased]` and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it;
  - 1043 brought in by a merge commit, the release's *Security* item moved into
    `[0.31.0]` (below).

  **What it ships.** Since `v0.30.0`:
  - 1043: `serde_json` 1.0.157 past RUSTSEC-2026-0650, and `serde` 1.0.230 for a
    yanked 1.0.229 ([ci.md](ci.md));
  - 1041: `/edit N`, a message edited in place in the input box's own mode
    ([ui-input.md](ui-input.md), [message-edit.md](../research/message-edit.md));
  - 1034: `mindfork import` refuses a message whose text is under `content`, found by
    the 0.30.0 rubric ([storage.md](storage.md));
  - 1035–1038 and 1040: Dependabot's bumps of pinned actions — `taiki-e/install-action`
    2.90.11 → 2.90.19, `actions/setup-node` 7.2.0, `aws-actions/configure-aws-credentials`
    6.3.2, `EmbarkStudios/cargo-deny-action` 2.1.5;
  - 1032, 1033 and 1039: the 0.30.0 journal, a roadmap line, and Qwen4-35B-A3B through
    OpenRouter measured with no defect found.
- **A MINOR.** The changelog has *Added*, *Fixed* and *Security* items. Four crates
  changed, all by 1043: `serde`, `serde_core` and `serde_derive` 1.0.230, `serde_json`
  1.0.157. No schema constant moved: settings 7,
  profiles 1, chats 9, database 1, story 1, story calls 1, `cache.db` 3. No stored enum
  gains a value. The privacy policy needs no change: an edit stores when it was made
  and keeps no old text, and nothing new leaves the machine.
- **The `Data` rubric, by measurement.**
  - Over the storage paths, `git diff v0.30.0` holds one new stored thing:
    `Message.edited_at`, an `Option` written only when set
    (`skip_serializing_if`). The feature's PR claimed that an older build reads such a
    chat and drops the mark on its next save; it had not been run against one.
  - **Measured with the published 0.30.0**: its Linux archive downloaded from the
    release, whose sha256 `50f057ba…` matches the release's `sha256sums.txt`, beside a
    debug build of this branch. Each was pointed at one root by a `defaults.json` of
    mode `path`, with every `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable dropped.
    The TUIs ran in a pty read by pyte, and the stored files were hashed before and
    after every step, `logs/` and `backups/` left out. No model was needed: the edit
    is the person's, and the chat stayed "not configured". The roots' interface was
    Russian; the strings below are the English locale's.
  - **The root**: 0.30.0's `mindfork import` of one profile and two chats. The person's
    first message in "Pantry" says "marmalade". Both versions' `stats` gave fingerprint
    `f773dedd0c3872c1`.

    | Step | Version | What was done and seen | Written |
    |---|---|---|---|
    | 1 | 0.30.0 | `/search marmalade`: the person's message | `cache.db` (built, "indexed=2"), the first start's `settings.json`, the chat's `.bak` |
    | 2 | 0.31.0 | `/edit 1`, "marmalade" → "quokkaberry", `Enter`: *edited* on #1's header, the `ui.edit.done` note | the chat file, with `edited_at`; `cache.db` |
    | 3 | 0.30.0 | #1 shows "quokkaberry", unmarked; `/search quokkaberry` finds it, `/search marmalade` finds nothing | `cache.db`; the chat file, `edited_at` dropped |

  - **What made 0.30.0 save** was the typed `/search`: a dirty draft is flushed and the
    chat written (`handle_set_draft`). On a fresh root, edited by 0.31.0 the same way:
    0.30.0 started, went to the list with `Esc` and back with `Enter`, and quit —
    nothing written, the mark kept; 0.31.0 then drew *edited* and wrote nothing.
    0.30.0 again, one letter typed, quit: the chat file written, `edited_at` gone, the
    text still the edited one; 0.31.0 then drew #1 unmarked, the draft "x" in its box.
    So the changelog says when the mark goes: at 0.30.0's first save of that chat, one
    letter typed being enough.
  - The index: 0.31.0's edit updated it, and 0.30.0's next start reconciled
    "unchanged=2". Neither version rebuilds the other's.
  - **Backups, encrypted**, from a third root holding an edited message (fingerprint
    `0605c1ea20e1a637` before the edit, `b470479f69fd7a64` after, the same from both
    versions). 0.30.0 restores 0.31.0's into an empty root and 0.31.0 restores 0.30.0's,
    both exit 0 with no warning. Each restored chat holds `edited_at`, both versions'
    `stats` give `b470479f69fd7a64`, and 0.31.0 on each draws *edited* over the new
    text.
  - **The import's fix, on both.** A file whose message has `"content"` and no `"text"`:
    0.30.0 said "Import complete: 1 profiles, 1 chats." and stored the message as `""`;
    0.31.0 exited 1 with `chat c, message #0: the text is under "content", but this
    format names it "text" (see docs/import-format.md)`, and the root held only the
    dictionaries' README every command lays down.
  - Every TUI run exited 0, and no log of any root has a warning or an error.
  - The roots and the scripts stay in the session's scratchpad; they hold only the
    test's data.
  - **Found along the way, not changed:** the import's refusals count from 0 ("message
    #0", "chat #0"), while the feed numbers messages from #1. The new refusal follows
    `bad_role`, `no_text` and the empty-key ones, which have done so since the format
    was added.
- **A red `cargo-deny` on this PR, and `main` had it first.** The release PR's first
  run was green but for `cargo-deny`: three advisories against `serde_json` 1.0.154,
  published after 0.30.0, and `serde` 1.0.229 yanked. `main`'s weekly audit had failed
  on them on 2026-12-14. One advisory reached mindfork. RUSTSEC-2026-0650's own
  reproduction, built with the `raw_value` feature mindfork turns on, aborted 1.0.154
  with a stack overflow (exit 134), and 1.0.157 refuses the same text.
  - As with `url` in 0.28.2, the update is a pull request of its own (1043, reasoning
    in [ci.md](ci.md)), since every pull request was red on it. This one takes it by a
    merge commit, so 1043 merges first.
  - **The `Data` rubric ran on the build before the merge.** The update is a patch
    release of the JSON crates and moves no stored format; the unit tests, which hold
    every schema's golden fixtures, pass on the merged lock.
- **No rehearsal.** `git diff v0.30.0 -- packaging tools` is empty. Under `.github`,
  six workflows changed only by Dependabot's bumps of pinned actions (above);
  `release.yml` takes the `taiki-e/install-action` and `setup-node` bumps, as 0.27.0
  took one.
  - `release_guard.py --tag v0.31.0` accepts the tag, with the `[0.31.0]` section as its
    notes (57 lines, with the *Security* item).
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5269 unit tests green, 328 ignored on this Linux build, as CLAUDE.md says
  after 1041, before the merge of 1043 and after it. The feature's live smoke ran on its own PR (live **GO**, Gemini); this
  release adds no code, so no live smoke was run here.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1043 (10:52:51Z), then 1042 (10:53:05Z), and set `v0.31.0` on the
  merge commit `b724244c`, which was `origin/main`. `site.yml` held its deploy, as it
  should: the gate passed and the build and deploy were skipped (run 49523309744).
- **The run.** `release.yml` (run 49523492888) was green in all ten jobs in **19 min
  10 s** (10:54:09 → 11:13:19Z). Windows took the longest at 17 min 45 s, then macOS
  15 min 43 s, Linux 11 min 40 s, the demo for the browser 10 min 36 s and the
  animation 4 min 39 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.30.0's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.31.0]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.30.0's byte for byte** (`cmp`
  against the files of 0.30.0's release): the reel does not show the edit.
- **The archives** hold 0.30.0's file names: Windows 48 entries, Linux 49, macOS 49.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The released Linux binary on a copy of the dev root**: 324 MB without `backups/`
  and `logs/`, 291 chats. It says 0.31.0.
  - The copy was made quiet first, as for 0.30.0: `api_keys` emptied (three stored
    keys, the OpenAI engine), and every `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable
    dropped.
  - The TUI exited 0, and `F1` drew the About window titled "mindfork v0.31.0" (the
    root's interface is Russian). `stats` gave `145c3acb61ea86fe` before and after,
    the fingerprint of 0.30.0's check. No stored file changed, and the log has no
    warning or error from the run.
  - Its encrypted backup holds 628 entries. It restored it into an empty root with the
    same fingerprint: only `data.db` (compacted) and `cache.db` (never packed) differ,
    and 627 of 627 files are dated as their sources to the second. The copies were
    deleted.
- **The release's changes, on the released binary.**
  - `/edit 1` on a fresh import: the box titled for the edit of #1, the header's
    *edited* mark, the `ui.edit.done` note; the chat file holds the new text and
    `edited_at`.
  - The import of a file whose message has only `"content"`: exit 1 with the
    refusal naming the chat and message, and nothing but the dictionaries' README
    written.
  - **RUSTSEC-2026-0650 through the app itself.** A local stdio script registered as
    an MCP server answers the first request with the advisory's payload, 400 layers on
    one line. The published **0.30.0 died** at its start: "thread 'tokio-rt-worker' has
    overflowed its stack", SIGABRT. The released **0.31.0 logged** "MCP: non-JSON line
    on stdout, skipped" and ran on, and quit with exit 0. 1043's claim that a server
    could close the app this way is now measured on the app, not only on the library.
- **The demo for the browser.** Its manifest says format 2, application 0.31.0, commit
  `b724244c`, and its 33 files match their hashes. It was served locally on port 8790,
  free by `ss -ltn`, and `curl` read that manifest back before the browser opened it.
  - The browser toolchain is now installed for good, at the owner's request:
    `playwright` 1.66.0 in `~/.venv`, the headless Chromium, the eleven libraries it
    lacks and `webdemo_check.py` in `~/work/third-party/playwright/`.
  - **Start** gave a machine ready 0.1 s after the click and the page shown at 0.9 s,
    the WebGL renderer. `F1` drew "About · mindfork v0.31.0", read from the xterm
    buffer.
  - 18 requests went out, none to another origin, and there was no console error. The
    server was stopped after the check.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed.
- **Published, and what followed** (the owner, 11:34:06Z; immutable).
  - `crates-io.yml` (run 49530561367) published the crate in 3 min 33 s. `mindfork
    0.31.0` was on the registry at 11:37:35Z (5 601 480 bytes), 3 min 29 s after the
    publication; crates.io's newest version is 0.31.0.
  - `aur.yml` (run 49530561235) built, installed and ran `mindfork-rs-bin` 0.31.0 on
    Arch (`installed: mindfork 0.31.0`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.30.0.
  - The deploy (run 49531185708, `workflow_run`) started two seconds after crates.io
    completed. Its gate found 0.31.0 published, and "Deploy to mindfork.io" succeeded
    at 11:38:33Z, **4 min 27 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-31-0/`, and the blog, the home page,
      `/llms.txt` and the sitemap link it;
    - the home and install pages say `"softwareVersion": "0.31.0"`;
    - `releases/latest` resolves to `v0.31.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.31.0/`, whose manifest names commit `b724244c`.
    In the headless Chromium it was shown 2.3 s after **Start**, `F1` said "About ·
    mindfork v0.31.0", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.32.0 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.32.0`.
  The owner asked for the next version's release on 2026-12-19, after 1050 had merged.
  It contains:
  - `Cargo.toml` `0.31.0 → 0.32.0`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.32.0] — 2026-12-19`, under a lead paragraph on
    completion and on a chat's files and stories read and saved, the sections in the
    file's order (*Added*, *Changed*, *Fixed*, *Data*), the **Data** section written from
    the release's measurement, a fresh `[Unreleased]` and the comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.31.0`:
  - 1045: `/file view`, `/file save`, `/story`, `/story view` and `/story save`
    ([stories.md](stories.md),
    [file-view-and-story-text.md](../research/file-view-and-story-text.md));
  - 1046–1048: a command completed while it is typed, in three stages — the commands,
    what they name, the paths on the disk ([ui-input.md](ui-input.md),
    [command-completion.md](../research/command-completion.md));
  - 1049 and 1050: a path completed in the settings, in two stages
    ([ui-screens.md](ui-screens.md),
    [settings-path-completion.md](../research/settings-path-completion.md));
  - 1044: the 0.31.0 entry's publication.
- **A MINOR.** The changelog has *Added*, *Changed* and *Fixed* items. No crate changed:
  `Cargo.lock` differs from `v0.31.0` by mindfork's own version alone. No schema
  constant moved — `schema.rs`, `cache/mod.rs` and `config.rs` are as they were at
  `v0.31.0`: settings 7, profiles 1, chats 9, database 1, story 1, story calls 1,
  `cache.db` 3. No stored enum gains a value. The privacy policy was brought up to date by
  1045 (the line on `/file save` and `/story save`, effective 2026-12-17), the installer's
  two RTFs with it.
- **The `Data` rubric, by measurement.**
  - Over the storage paths, `git diff v0.31.0` holds no new stored type, field or value.
    `src/entities` differs by the size formatter's gigabytes and a picture's name matcher
    shared with its card; `src/shared/storage` by `story_text_of`, a reader that opens the
    story's database read-only. What changes is the form of one stored value: a settings
    field that holds a path is saved through `saved_path`, which writes `~` out and drops
    the quotes it was pasted in. The research says every reader of the setting
    understands the written-out path; no older build had been run on one.
  - **Measured with the published 0.31.0**: its Linux archive downloaded from the
    release, whose sha256 `353db335…` matches the release's `sha256sums.txt`, beside a
    debug build of this branch. Each was pointed at one root by a `defaults.json` of
    mode `path`, with every `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable dropped.
    The TUIs ran in a pty read by pyte, and the stored files were hashed before and
    after every step, `logs/` and `backups/` left out. No model was needed, and the chat
    stayed "not configured". The root's interface was Russian; the field is *Sandbox
    directory* (`tools.fs_root`) in the English locale.
  - **The root**: 0.31.0's `mindfork import` of one profile and one chat of two
    messages. Both versions' `stats` gave fingerprint `1accbcf52eca6b06`, before the steps
    and after them.

    | Step | Version | What was done and seen | Written |
    |---|---|---|---|
    | 1 | 0.31.0 | Settings → *Sandbox directory*, `~/work/GGUF` typed, `Enter` | `settings.json` holding `~/work/GGUF`; `settings.bak` |
    | 2 | 0.32.0 | the row shows `~/work/GGUF`; quit | nothing |
    | 3 | 0.32.0 | the editor opens on `~/work/GGUF`, the list `~/work/` with `GGUF/` under it; one `Enter` saves, and the row shows `/home/dev/work/GGUF` | `settings.json`, whose only difference from its `.bak` is `fs_root`; `settings.bak` |
    | 4 | 0.31.0 | the row shows `/home/dev/work/GGUF`; quit | nothing |

  - **A file read and saved stores nothing.** On 0.32.0, `/file attach` of a 39-byte
    `list.md`, then `/file view 1` drew its text in the feed and `/file save 1 <dir>/saved`
    wrote a file byte for byte the same. The chat file parsed to the same JSON before the
    two commands and after them; what was written is `cache.db` and the chat's `.bak`.
  - Backups were not exchanged between the versions: nothing a backup carries changed
    form but a path's text, which step 4 reads.
  - Every TUI run exited 0, and the root's log has no warning or error.
  - The root and the scripts stay in the session's scratchpad; they hold only the test's
    data.
- **No rehearsal.** `git diff v0.31.0 -- .github packaging tools` holds only the two
  privacy RTFs, regenerated from the policy's new line by 1045, whose installer compile
  `packaging.yml` ran green on that pull request — as for 0.21.0 and 0.23.0.
  - `release_guard.py --tag v0.32.0` accepts the tag, with the `[0.32.0]` section as its
    notes (83 lines).
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5433 unit tests green, 329 ignored on this Linux build. The features' live
  checks ran on their own pull requests; this release adds no code, so no live smoke was
  run here.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1052 (19:06:21Z) and set `v0.32.0` on the merge commit `ef13a935`,
  which was `origin/main`. `site.yml` held its deploy, as it should: the gate passed and
  the build and deploy were skipped (run 50527616081).
- **The run.** `release.yml` (run 50527724571) was green in all nine jobs in **15 min
  54 s** (19:07:28 → 19:23:22Z). macOS took the longest at 14 min 22 s, then Windows
  14 min 2 s, the demo for the browser 13 min 31 s, Linux 9 min 53 s and the animation
  5 min 53 s. **Both non-gate jobs succeeded.**
- **The draft** was not a prerelease and held sixteen assets, 0.31.0's set. All fifteen
  files in `sha256sums.txt` match. The notes are the `[0.32.0]` section, the same 83
  lines `release_guard.py` cut on the release branch, with the workflow's footer below.
- **`install.sh` and the six animation files are 0.31.0's byte for byte** (`cmp`
  against the files of 0.31.0's release): the reel does not show the completion.
- **The archives** hold 0.31.0's file names: Windows 48 entries, Linux 49, macOS 49.
- **Attestations** verify for the three archives, the installer, the `.deb`, `install.sh`
  and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The released Linux binary on a copy of the dev root**: 324 MB without `backups/`
  and `logs/`, 291 chats. It says 0.32.0.
  - The copy was made quiet first: `api_keys` emptied (three stored keys), and every
    `MINDFORK_*`, `*_API_KEY` and `*_TOKEN` variable dropped. The root's engine is now
    the managed one with the owner's Windows paths, which a Linux run cannot start.
  - The TUI exited 0, and `F1` drew the About window titled "mindfork v0.32.0" (the
    root's interface is Russian). `stats` gave `145c3acb61ea86fe` before and after,
    the fingerprint of 0.31.0's check. No stored file changed, and the log has no
    warning or error from the run.
  - Its encrypted backup holds 628 entries (1.8 s). It restored it into an empty root
    (0.3 s) with the same fingerprint: only `data.db` (compacted) and `cache.db` (never
    packed) differ, and 627 of 627 files are dated as their sources to the second. The
    copies were deleted.
- **The release's changes, on the released binary**, on a fresh import:
  - `/fi` opened the list of commands over the box, `/file` highlighted with its
    description and its rest written after the cursor;
  - `/file attach <dir>/li` listed `list.md  39 B`, `Tab` wrote it out, and two
    `Enter`s attached it; `/file view 1` drew its markdown in the feed;
  - Settings → *Sandbox directory*, `~/work/` in the editor: the list showed `GGUF/`,
    `llama.cpp/` and `third-party/`; `Esc` left the field unset.
  - Seen along the way, not changed: after `Esc` closed the list and the line was
    cleared, the feed showed the engineless chat's "Model not connected — open settings"
    note. No message was sent.
- **The demo for the browser.** Its manifest says format 2, application 0.32.0, commit
  `ef13a935`, and its 33 files match their sizes and hashes. It was served locally on
  port 8790, free by `ss -ltn`, and `curl` read that manifest back before the browser
  opened it.
  - **Start** gave a machine ready 0.2 s after the click and the page shown at 1.1 s,
    the WebGL renderer. `F1` drew "About · mindfork v0.32.0", read from the xterm
    buffer.
  - 18 requests went out, none to another origin, and there was no console error. The
    server was stopped after the check.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed.
- **Published, and what followed** (the owner, 19:30:49Z; immutable).
  - `crates-io.yml` (run 50530117969) published the crate in 3 min 16 s. `mindfork
    0.32.0` was on the registry at 19:34:02Z (5 718 564 bytes), 3 min 14 s after the
    publication; crates.io's newest version is 0.32.0.
  - `aur.yml` (run 50530117987) built, installed and ran `mindfork-rs-bin` 0.32.0 on
    Arch (`installed: mindfork 0.32.0`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set — as with 0.31.0.
  - The deploy (run 50530459837, `workflow_run`) started two seconds after crates.io
    completed. Its gate found 0.32.0 published, and "Deploy to mindfork.io" succeeded
    at 19:35:03Z, **4 min 14 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-32-0/`, and the blog, the home page,
      `/llms.txt` and the sitemap link it;
    - the home and install pages say `"softwareVersion": "0.32.0"`;
    - `releases/latest` resolves to `v0.32.0`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.32.0/`, whose manifest names commit `ef13a935`.
    In the headless Chromium it was shown 2.4 s after **Start**, `F1` said "About ·
    mindfork v0.32.0", and 22 requests went out, all to mindfork.io, with no console
    error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Release 0.32.1 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.32.1`.
  The owner asked for a release with the Gemini `/continue` fix on 2026-12-20, after
  1055 had merged. It contains:
  - `Cargo.toml` `0.32.0 → 0.32.1`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.32.1] — 2026-12-20`, under the lead paragraph
    "`/continue` is no longer offered on Gemini", with a **Data** section from the
    release's measurement (below), a fresh `[Unreleased]` and the comparison links;
  - the *Fixed* item reworded. It had said an interrupted reply on Gemini "now offers
    `/regen`", but the release's TUI run showed that the note under a cancelled reply
    is the plain "(generation cancelled)". `/regen` is named by `/continue`'s refusal.
    The engine journal's sentence is corrected the same way;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.32.0`:
  - 1055: `/continue` refused on Gemini and on `google/…` through a gateway, the live
    probe inverted to pin the refusal, and the probe file named as a test file
    ([engine.md](engine.md), "`/continue` no longer offered on Gemini");
  - 1054: the runtime loop's requests to the orchestrator as one function (Sonar
    S3776, S1612; [quality.md](quality.md)), no change in behaviour;
  - 1053: documentation. No dependency or action bump.
- **A PATCH.** One item under *Fixed*; no setting, key, tool or command is added. No
  schema constant moved: settings 7, chats 9.
- **The `Data` rubric, by measurement.**
  - `git diff v0.32.0` over the storage paths (`src/shared/storage`,
    `src/shared/config.rs`, `src/entities`, `data_migration.rs`, `backup.rs`) touches
    `config.rs` alone, and there only the continuation gate (`supports_continuation`,
    `gateway_model_continues`) and its tests. No stored field, and no value of a stored
    type. The interruption note is drawn by the screen (`push_note`), and
    `continuable` travels in an event, so neither reaches a file.
  - **Measured with the published 0.32.0.** That is the Linux archive kept from the
    0.32.0 draft check, whose sha256 `f5f76d69…` matches the release's
    `sha256sums.txt`. It ran beside a debug build of this branch, each binary pointed at
    one root by a `defaults.json` of mode `path`, with the stored files hashed between
    the steps. The harness is 0.32.0's `lib.py`, with the Gemini key let through to the
    child. The rest of the environment is stripped, `MINDFORK_LLAMA_BIN` included.
  - **The root.** 0.32.0's `mindfork import` made a profile and a chat of two messages.
    `settings.json` was set to the Gemini mode, `gemini-helium`, and the key named by
    `api_key_env`; thoughts were on by default.
  - **This version cuts a reply and refuses `/continue`.** Its TUI in a pty asked for
    80 facts about helium, waited for the twelfth line and pressed `Esc`. The note was
    the root's `ru` text of `ui.chat.gen_cancelled`, "(generation cancelled)", without
    `/continue`. Typing `/continue` drew `ui.cmd.continue_unsupported` as 1055 reworded
    it, the list of what can resume without Gemini and `/regen` named. The chat holds
    four messages, the last a
    768-character reply with `finish: cancelled`. Exit 0. Both binaries' `stats` print
    1 chat, 4 messages and fingerprint `215140d91c42ce1e`.
  - **0.32.0 reads it.** Its TUI opened the chat with the cut reply and left without
    changing any file. Exit 0.
  - **0.32.0's `/continue`, the control.** On the same cut, its feed showed Gemini's
    `400`: *"Requests ending with a model turn are not supported."* Of the stored files
    only `cache.db` changed, the derived index; the chat file is as it was. This is
    the defect the release fixes, seen in the released binary.
  - **This version goes on.** Its TUI opened the chat again and changed nothing. Both
    `stats` still print `215140d91c42ce1e`. No step made a `pre-migrate` backup.
  - The copies stay in the session's scratchpad; nothing in them needs a fix.
- **No rehearsal.** `git diff v0.32.0 -- packaging tools .github` is empty: nothing of
  the release pipeline changed.
  - `release_guard.py --tag v0.32.1` accepts the tag, with the `[0.32.1]` section as its
    notes (23 lines).
  - Its self-tests, `site_release_gate.py`'s, `site_webdemo.py`'s and
    `aur_package.py`'s are clean, and `site_llms_txt.py --check` matches.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5433 unit tests green, 329 ignored on this Linux build. CLAUDE.md's count
  is unchanged, and the release adds no code.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1056 (12:59:54Z) and set `v0.32.1` on the merge commit `42736b1d`,
  which was `origin/main`.
- **The run.** `release.yml` (run 50628472725) ran 16 min 13 s (13:01:08 →
  13:17:21Z): Windows 14 min 27 s, macOS 12 min 27 s, Linux 9 min 15 s, the
  animation 5 min 37 s. **The demo for the browser failed** at 11 min 35 s, in
  `tools/web_demo/fetch.py`: `musl-1.2.6.tar.gz` from musl.libc.org hung for two
  minutes and ended in `Errno 101`. From the droplet the host answered on port 80 and
  not on 443. The job is not a gate, so the run was green and the draft was made
  without `mindfork-webdemo.tar`.
- **The draft** was not a prerelease and held fifteen assets: 0.32.0's set without the
  web demo. All fourteen files in `sha256sums.txt` match. The notes are the `[0.32.1]`
  section with the workflow's footer below.
- **`install.sh` and the six animation files are 0.32.0's byte for byte** (`cmp`
  against the 0.32.0 draft's files): the fix is in the Gemini mode, which the reel does
  not show.
- **The archives** hold 0.32.0's file names, entry for entry: Windows 48, Linux 49,
  macOS 49.
- **Attestations** verify for the three archives, the installer, the `.deb` and
  `install.sh`, and fail on a scratch file (exit 1).
- **The Linux binary on a copy of the rubric's data** (the root after the release PR's
  last step), driven in a pty as in the rubric, with the Gemini mode on
  `gemini-helium`.
  - `mindfork --version` says 0.32.1. `stats` gives the root's fingerprint,
    `215140d91c42ce1e`, as 0.32.0's does.
  - **The release's fix.** A reply of 3805 characters cut by `Esc` got the plain
    cancelled note, and `/continue` drew the reworded refusal naming `/regen`. The
    chat holds the reply with `finish: cancelled`. Exit 0.
  - The first try waited for "12." to press `Esc`, and the chat already showed that
    from the rubric's cut reply. So `Esc` landed before the new reply's first text,
    and nothing of the reply was stored. It was run again on a fresh copy, waiting
    for a word only the new reply holds.
- **No demo for the browser to check.** The owner was offered two ways: publish
  without it, so that the site's deploy keeps the newest release that has one
  (`tools/site_webdemo.py`); or wait for musl.libc.org, delete the draft and re-run
  the failed jobs, as with 0.26.0. The owner published. The fix for the next release
  is 1057, mirrors for every pinned download of the demo.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` installed packages on 1056, built from that pull
  request's commit.
- **Published, and what followed** (the owner, 13:45:31Z).
  - `crates-io.yml` (run 50633053006) published the crate. `mindfork 0.32.1` was on
    the registry at 13:49:35Z (5 720 181 bytes), 4 min 4 s after the publication;
    crates.io's newest version is 0.32.1.
  - `aur.yml` (run 50633053057) built, installed and ran `mindfork-rs-bin` 0.32.1 on
    Arch (`installed: mindfork 0.32.1`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set.
  - The deploy (run 50633477867, `workflow_run`) started as crates.io completed. Its
    gate found 0.32.1 published, and "Deploy to mindfork.io" succeeded at 13:50:42Z,
    **5 min 11 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-32-1/`, and the blog heads with
      "mindfork 0.32.1 — /continue is no longer offered on Gemini";
    - the home and install pages say `"softwareVersion": "0.32.1"`, and `/llms.txt`
      and the sitemap list the post;
    - `releases/latest` resolves to `v0.32.1`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte.
  - mindfork.io/try/ loads `webdemo/v0.32.0/`, whose manifest says format 2,
    application 0.32.0, commit `ef13a935`. In the headless Chromium
    (`webdemo_check.py`) the machine was ready 1.6 s after **Start**, shown at 2.4 s,
    `F1` said "About · mindfork v0.32.0", and 22 requests went out, all to
    mindfork.io, with no console error.
  - Scoop and the Homebrew tap pick a release up within four and six hours; not looked
    at.

### Post-M9: every pinned download of the web demo gets a mirror (done)

- **Why** (branch `fix/web-demo-musl-mirrors`). The `web-demo` job of the 0.32.1
  release (run 50628472725) failed in `tools/web_demo/fetch.py`. Its last download,
  `musl-1.2.6.tar.gz` from musl.libc.org, hung for two minutes and ended in
  `Errno 101`. The job is not a gate, so the draft was made without
  `mindfork-webdemo.tar`, and the owner published it that way. mindfork.io/try/ keeps
  0.32.0's demo, the newest release that has one. From the droplet the host answered on
  port 80 (a redirect to HTTPS) and not on 443 for a while, then slowly over IPv4 and
  not over IPv6. This is the day of 0.26.0 again: after Launchpad was down,
  `build_i686.sh` got mirrors (936), while `fetch.py`, which downloads nine more
  pinned pieces, kept one source each.
- **The fix.** Every entry of `fetch.py` names `mirrors`, tried in order after its own
  URL by `download_pinned`. A source that errs or serves other bytes is passed over
  with its reason on stderr, the one that served the file is named, and the file is
  used only if its pinned hash (sha512 for the npm packages, sha256 for the rest)
  accepts it. A download has to end on HTTPS: urllib follows a redirect to plain HTTP
  by itself, so the final URL is checked. The timeout is a minute per wait, down from
  two, as the shell script gives each source. The mirrors, each checked on 2026-12-20 to
  serve the pinned bytes:
  - the three npm packages: `registry.npmmirror.com`;
  - the two BIOS images: jsDelivr's copy of `copy/v86` at the pinned commit;
  - Alpine's two release images: `mirror.leaseweb.com` (kernel.org's mirror was
    unreachable from the droplet, and MIT's has no 3.24 releases);
  - musl: Alpine's distfiles, which keep the source it builds musl from, and
    Debian's `orig` tarball. Debian's goes when its musl moves past 1.2.6; the pin
    moves with Alpine's image anyway.
- **`fetch.py --self-test`**, run by CI's lints beside the manifest's. Its arms use a
  stand-in for the network: the own host first; a host that is down, then one with
  another file, then the pin; none has it (a `404`, a redirect to plain HTTP, another
  file); a download ending on plain HTTP refused and one on another HTTPS host taken;
  every piece with a mirror, every source HTTPS. Seven hand mutants are each red in an
  arm: the hash check skipped; the error not caught; the reasons dropped; a mirror on
  plain HTTP; a piece without its mirror; the redirect check skipped, and inverted.
- **Live** (2026-12-20, the droplet): a full `fetch.py` into an empty directory gave
  every piece. musl.libc.org failed again during that run (`Errno 101`) and the file
  came from distfiles.alpinelinux.org. Then each of the nine mirrors alone served its
  pinned file. `web-demo.yml` runs the release's steps on this pull request.
- **Docs**: lessons.md §10 (the ALSA lesson recorded twice: a practice learned from
  one failing file belongs to every file that does the same), the web demo README's
  table, CLAUDE.md's command list. No CHANGELOG entry: nothing the user runs changes.

### Release 0.32.2 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.32.2`.
  The owner asked for a release with the conversation-edges fix on 2026-12-21, after
  1062 had merged. It contains:
  - `Cargo.toml` `0.32.1 → 0.32.2`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.32.2] — 2026-12-21`, under the lead paragraph
    "A greeting chat on Gemma 3, and `Ctrl+U` on the newer clouds", with a **Data**
    section from the release's measurement (below), a fresh `[Unreleased]` and the
    comparison links;
  - CLAUDE.md's status heading;
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.32.1`:
  - 1062: a greeting chat's turn opens with the person (`fold_opening`), `Ctrl+U`'s
    unanswered tail folded and an empty chat given a stage direction, a lone
    unanswered message refused, two turns of one role merged on the OpenAI-compatible
    wire ([engine.md](engine.md), "a conversation's edges");
  - 1057: every pinned download of the web demo has a mirror — the job that failed in
    0.32.1's release, so mindfork.io/try/ stayed on 0.32.0's demo (the entry above);
  - 1059–1061: Dependabot's action bumps — `sonarqube-scan-action` 9.0.0,
    `install-action` 2.91.3, `configure-aws-credentials` 6.3.3;
  - 1058: documentation. No crate dependency changes.
- **A PATCH.** Four items under *Fixed*, one locale key renamed
  (`prompt.impersonation.opening` → `prompt.first_message`) and three added; no setting,
  tool or command is added. No schema constant moved: settings 7, chats 9.
- **The `Data` rubric, by measurement.**
  - `git diff v0.32.1` over the storage paths (`src/shared/storage`,
    `src/shared/config.rs`, `src/entities`, `src/shared/paths.rs`, `data_migration.rs`,
    `backup.rs`) is empty. The change is how a request is built from what is stored:
    the greeting's fold, impersonation's folds and the wire's merge all act on a copy
    on its way to the engine. `AwaitsReply`'s note travels in an event.
  - **Measured with the published 0.32.1.** That is the Linux archive kept from the
    0.32.1 draft check (session `bdaa52ba-…`), whose sha256 `18231743…` matches the
    release's `sha256sums.txt`. It ran beside a debug build of this branch
    (`mindfork 0.32.2`), each binary pointed at one root by a `defaults.json` of mode
    `path`, the stored files hashed between steps — 0.32.1's harness (`lib.py`, its
    environment stripped of every `MINDFORK_*` variable and key) with a new `phase.py`.
    The engine was Gemma 3 4B Q4_K_M on the droplet's llama.cpp (`075e6c75d`), the
    root's mode `external`.
  - **The root.** 0.32.1's `mindfork import` made a profile with a system message and a
    greeting, and a chat holding the greeting alone.
  - **0.32.1 shows the defect.** Its TUI in a pty sent a message in the greeting chat;
    the feed showed llama.cpp's `400`, *"Conversation roles must alternate
    user/assistant/user/assistant/…"*. The person's message was stored with no reply.
    The run also rewrote `settings.json`, the first start after the hand edit.
  - **0.32.2 answers.** Its TUI sent a second message in the same chat — the line a
    greeting and two of the person's messages in a row, so the greeting's fold and the
    wire's merge both acted. The reply answered both messages and named *Alex*, the
    greeting's name. The chat holds four messages; `data.db` changed with the turn's
    record. `settings.json` was not touched: neither version rewrites the other's.
  - **0.32.1 reads it.** Its TUI opened the chat with all four messages and left
    without changing any file. Exit 0. Both binaries' `stats` print 1 chat, 4 messages
    and fingerprint `40b510b3798d44ce`, as after each earlier step they printed the
    same as each other. No step made a `pre-migrate` backup.
  - The server's log holds one template error, 0.32.1's. The copies stay in the
    session's scratchpad (`rub/`); nothing in them needs a fix.
  - **The renamed key** is the one thing in the data folder a person may have written
    against: an external `data/locales/<code>.json` overriding
    `prompt.impersonation.opening`. Under the old name it overrides nothing, and
    `validate_external_map` logs *"not in the reference (a typo? the key overrides
    nothing)"* at start. A line under *Data* names the new key.
- **No rehearsal.** `git diff v0.32.1 -- packaging tools .github` holds Dependabot's
  pins and 1057's `fetch.py`. The bumped `install-action` commit is the one `ci.yml`,
  `packaging.yml` and `web-demo.yml` run on every pull request, and 1057's `web-demo.yml`
  run built the demo through the release's own steps past the very failure 0.32.1 met.
  - `release_guard.py --tag v0.32.2` accepts the tag, with the `[0.32.2]` section as its
    notes (37 lines).
  - Its self-tests, `site_release_gate.py`'s, `site_webdemo.py`'s, `aur_package.py`'s and
    the web demo's `manifest.py` and `fetch.py` self-tests are clean, and
    `site_llms_txt.py --check` matches.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5440 unit tests green, 331 ignored on this Linux build. CLAUDE.md's count
  is unchanged, and the release adds no code.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement, its manifest and its downloads, and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1063 (11:19:57Z) and set `v0.32.2` on the merge commit `305f365e`,
  which was `origin/main`.
- **The run.** `release.yml` (run 50789297028) ran 15 min 31 s (11:20:34 →
  11:36:05Z): Windows 13 min 50 s, macOS 12 min 12 s, Linux 11 min 4 s, the animation
  5 min 37 s, **the demo for the browser 11 min 48 s and green**. 1057's mirror carried
  it: musl.libc.org failed again (`Errno 101`, the failure that cost 0.32.1 its demo),
  and `musl-1.2.6.tar.gz` came from distfiles.alpinelinux.org. The asset is back.
- **The draft** was not a prerelease and held sixteen assets: 0.32.0's full set. All
  fifteen files in `sha256sums.txt` match. The notes are the `[0.32.2]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.32.1's byte for byte** (`cmp`
  against the 0.32.1 draft's files): the fix is in how a request is built, which the
  reel does not show.
- **The archives** hold 0.32.1's file names, entry for entry: Windows 48, Linux 49,
  macOS 49.
- **Attestations** verify for the three archives, the installer, the `.deb`,
  `install.sh` and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The Linux binary on a copy of the rubric's data** (the root after the release PR's
  last step), driven in a pty as in the rubric, Gemma 3 4B on llama.cpp.
  - `mindfork --version` says 0.32.2.
  - **The release's fix.** A third message in the greeting chat was answered, and the
    server's log holds no template error. `Ctrl+U` then put the person's next line in
    the input box, *"I don't know about omens. Just… unsettling."* Exit 0 both times.
  - The released 0.32.1 and this binary print one fingerprint, `bab4c8c1633ee96a`
    (1 chat, 6 messages).
- **The demo for the browser.** The asset's manifest names application 0.32.2 and
  commit `305f365e`. Unpacked into an empty directory and served on port 8790,
  `webdemo_check.py` returned **GO**: shown 1.2 s after Start, the WebGL renderer,
  *"About · mindfork v0.32.2"* after `F1`, 18 requests, none to another origin, no
  console error.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` installed packages on 1063, built from that pull
  request's commit.
- **Published, and what followed** (the owner, 11:52:46Z).
  - `crates-io.yml` (run 50794631183) published the crate. `mindfork 0.32.2` was on
    the registry at 11:56:49Z (5 728 856 bytes), 4 min 3 s after the publication;
    crates.io's newest version is 0.32.2.
  - `aur.yml` (run 50794631370) built, installed and ran `mindfork-rs-bin` 0.32.2 on
    Arch (`installed: mindfork 0.32.2`). It stopped before the push, since
    `AUR_SSH_PRIVATE_KEY` is not set.
  - The deploy (run 50795298748, `workflow_run`) started as crates.io completed. Its
    gate found 0.32.2 published, and "Deploy to mindfork.io" succeeded at 11:57:44Z,
    **4 min 58 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-32-2/`, and the blog heads with
      "mindfork 0.32.2 — a greeting chat on Gemma 3, and Ctrl+U on the newer clouds";
    - the home and install pages say `"softwareVersion": "0.32.2"`, and `/llms.txt`
      and the sitemap list the post;
    - `releases/latest` resolves to `v0.32.2`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte;
    - **mindfork.io/try/ loads `webdemo/v0.32.2/`**, whose manifest says format 2,
      application 0.32.2 and commit `305f365e`. It had stayed on 0.32.0's since 0.32.1
      shipped without an asset. `webdemo_check.py` on the live page returned **GO**:
      shown 2.4 s after Start, *"About · mindfork v0.32.2"*, 22 requests, none to
      another origin, no console error.

### Release 0.32.3 (prepared)

- **A release PR** per [AGENTS.md §6](../../AGENTS.md), on branch `chore/release-0.32.3`.
  The owner asked for 0.32.3 on 2026-12-25, after merging 1067 and 1068 and checking the
  updated sandbox on Windows. It contains:
  - `Cargo.toml` `0.32.2 → 0.32.3`, one line of `Cargo.lock`, and the site's
    `app_version`;
  - `CHANGELOG.md`: `[Unreleased]` → `[0.32.3] — 2026-12-25`, under the lead paragraph
    "A released Python in the sandbox, and newer packages", with a **Data** section from
    the measurement below, a fresh `[Unreleased]` and the comparison links;
  - CLAUDE.md's status heading, and the Windows check in the sandbox's entry
    ([tools.md](tools.md));
  - the release's post, and `/llms.txt` regenerated from it.

  **What it ships.** Since `v0.32.2`:
  - 1067: thirteen of the sandbox's packages updated, and `sandbox setup` replaces a
    package at another version ([tools.md](tools.md));
  - 1068: CPython 3.13.15 in the sandbox in place of 3.13.0rc2 (the entry after it);
  - 1065, 1066: the web demo's fetch self-test split for Sonar, and a completion test
    freed of its temporary folder's name. 1064 is documentation. No crate dependency
    changes.
- **A PATCH**, the number the owner named. No setting, tool or command is added; one
  locale key is (`sandbox.setup.wheels.remove`). No schema constant moved: settings 7,
  chats 9.
- **The lead says to run `mindfork sandbox setup`**, and so does the post, above
  everything else it says: the app's update does not touch an installed sandbox, and
  nothing in the app tells the person that theirs is behind.
- **The `Data` rubric, by measurement.**
  - `git diff v0.32.2` over the storage paths (`src/shared/storage`,
    `src/shared/config.rs`, `src/entities`, `src/shared/paths.rs`, `data_migration.rs`,
    the backup) is empty, and so is `src/shared/sandbox.rs`, which runs the image. What
    differs on disk is `sandbox/`, so that is what the two versions shared.
  - **Measured with the published 0.32.2.** That is the Linux archive kept from its
    draft check (session `8fe152ef-…`), whose sha256 `5a054d4e…` matches the release's
    `sha256sums.txt`. It ran beside a debug build of this branch (`mindfork 0.32.3`),
    each pointed at one root by a `defaults.json` of mode `path`. In every turn the TUI,
    driven in a pty, asked `gemini-helium` to call `python_exec` with a line that prints
    the interpreter's release level and the versions of its libraries and five packages.
    The table is read from the stored tool results.

    | Step | Python in the image | pypdf · urllib3 · soupsieve · certifi |
    |---|---|---|
    | 0.32.2 `sandbox setup --enable-python`, its turn | 3.13.0rc2 | 6.18.1 · 2.7.0 · 2.9.1 · 2026.6.17 |
    | 0.32.3's turn, no setup | the same | the same |
    | 0.32.3 `sandbox setup` (23 s, CPython and 13 packages fetched), its turn | 3.13.15 final | 7.4.2 · 2.8.1 · 4.1.6 · 2026.11.20 |
    | 0.32.2's turn | the same | the same |
    | 0.32.2 `sandbox setup` (34 s, CPython alone), its turn | 3.13.0rc2 | the newer ones stay |
    | 0.32.3 `sandbox setup` (36 s, CPython alone), its turn | 3.13.15 final | the same |

  - Six turns of six answered, every exit 0. No package was there in two versions after
    any setup. A turn changed the chat, its `.bak` and `cache.db`; 0.32.2's first one
    after the hand edit of `settings.json` also rewrote that and `data.db`. No step made
    a `pre-migrate` backup.
  - Both binaries' `stats` print 1 chat, 14 messages and fingerprint
    `7bc25c3a24d6b4ea`.
  - **Not covered**: 0.32.2's `sandbox setup --force` over the newer packages. By its
    code it unpacks the old wheels over them, the defect 1067 fixed. `--force` of this
    version repairs that, or removing `sandbox/`.
- **No rehearsal.** `git diff v0.32.2 -- packaging tools .github` holds one file,
  `tools/web_demo/fetch.py`, whose self-test 1065 split into functions. 1065's
  `web-demo.yml` run built the demo through the release's own steps, green.
  - `release_guard.py --tag v0.32.3` accepts the tag, with the `[0.32.3]` section as its
    notes.
  - Zola is not installed on the droplet, so the site's build is left to `site.yml` on
    the pull request.
- **Tests:** 5446 unit tests green, 331 ignored on this Linux build. CLAUDE.md's count
  is unchanged, and the release adds no code.

**Gates**: unit tests green; clippy `-D warnings`, fmt, rustdoc `-D warnings`,
`cyrillic_scan` (and its self-test), `link_check`, `doc_index_check`, `layer_check`,
`list_scroll_check`, `claude_md_chart --check`, `wizard_rtf --check`,
`site_legal_pages --check`, `site_llms_txt --check`, `indexnow --check`,
`actions_pin_check`, and the self-tests of the release guard, the site gate, the web
demo's placement, its manifest and its downloads, and the AUR renderer clean.

**The draft, checked before anyone else could see it** (§6 step 5).
- The owner merged 1070 (19:37:37Z) and set `v0.32.3` on the merge commit `c6a62895`,
  which was `origin/main`.
- **The run.** `release.yml` (run 51837697987) ran 16 min 34 s (19:38:21 → 19:54:55Z),
  all green: Windows 14 min 59 s, macOS 14 min 25 s, the demo for the browser
  12 min 15 s, Linux 9 min 21 s, the animation 5 min 35 s. The
  demo's log names no source passed over, so each pinned piece came from its own site
  this time, musl.libc.org included.
- **The draft** was not a prerelease and held sixteen assets, 0.32.2's full set. All
  fifteen files in `sha256sums.txt` match. The notes are the `[0.32.3]` section with the
  workflow's footer below.
- **`install.sh` and the six animation files are 0.32.2's byte for byte** (`cmp`), and
  the three archives hold 0.32.2's file names, entry for entry.
- **Attestations** verify for the three archives, the installer, the `.deb`,
  `install.sh` and `mindfork-webdemo.tar`, and fail on a scratch file (exit 1).
- **The Linux binary on a copy of the rubric's data.** `mindfork --version` says 0.32.3.
  - Over a sandbox made wholly by the published 0.32.2, its `sandbox setup` fetched
    CPython and the thirteen packages in 23 s and left no package in two versions. The
    TUI's next turn ran `python_exec` on 3.13.15 `final` with the newer packages.
  - Over 0.32.2's CPython beside the newer packages it fetched CPython alone, 17 s, and
    the turn printed the same.
  - The published 0.32.2 and this binary print one fingerprint, `968dd9a5a2c5230b`
    (1 chat, 18 messages).
- **The demo for the browser.** The asset's manifest names application 0.32.3 and commit
  `c6a62895`. Served on port 8790, `webdemo_check.py` returned **GO**: shown 1.2 s after
  Start, the WebGL renderer, *"About · mindfork v0.32.3"* after `F1`, 18 requests, none
  to another origin, no console error.
- Not checked: the Windows and macOS binaries run (no such host here); this release's
  packages installed. `packaging.yml` installed packages on 1070, built from that pull
  request's commit.
- **Published, and what followed** (the owner, 20:06:04Z).
  - `crates-io.yml` (run 51840941769) published the crate. `mindfork 0.32.3` was on the
    registry at 20:09:51Z (5 734 090 bytes), 3 min 47 s after the publication, and is
    its newest version.
  - `aur.yml` (run 51840941833) built, installed and ran `mindfork-rs-bin` 0.32.3 on
    Arch (`installed: mindfork 0.32.3`), and stopped before the push:
    `AUR_SSH_PRIVATE_KEY` is not set.
  - The deploy (run 51841390709, `workflow_run`) started as crates.io completed. Its
    gate found 0.32.3 published, and "Deploy to mindfork.io" succeeded at 20:10:42Z,
    **4 min 38 s after the publication**.
  - From outside:
    - the post answers 200 at `/blog/mindfork-0-32-3/` and heads the blog;
    - the home and install pages say `"softwareVersion": "0.32.3"`, and `/llms.txt`
      and the sitemap list the post;
    - `releases/latest` resolves to `v0.32.3`;
    - `mindfork.io/demo/mindfork-demo-dark-en.gif` is the release's, byte for byte;
    - mindfork.io/try/ loads `webdemo/v0.32.3/`, whose manifest says format 2,
      application 0.32.3 and commit `c6a62895`. `webdemo_check.py` on the live page
      returned **GO**: shown 2.5 s after Start, *"About · mindfork v0.32.3"*, 22
      requests, none to another origin, no console error.
