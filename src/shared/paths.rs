//! User-data location and installation defaults. Default — portable mode:
//! data lives in a `data/` subdirectory next to the executable (the
//! subdirectory separates data from build tooling files/caches, especially in
//! dev — `target/debug/data/`). A `defaults.json` marker file next to the
//! binary can switch storage to a standard OS folder or an arbitrary
//! directory **and** set the agent-scaffold language for new profiles
//! (`default_language`, axis A — docs/history/i18n.md; an installer will fill
//! it in from the user's choice at install time). For backward compatibility
//! the old `location.json` marker (storage mode only) is also read. A binary
//! `cargo install` put in place has no marker and is started in the standard
//! OS folder instead, unless a `data/` is already beside it
//! ([`Defaults::for_binary`]). See spec §5.2 (data location) and §12.1.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::shared::i18n::{Lang, Locale};

/// Name of the installation-defaults file (always lives next to the binary, not in `data/`).
pub const DEFAULTS_MARKER: &str = "defaults.json";

/// Legacy marker-file name (storage mode only) — read for backward
/// compatibility if `defaults.json` is absent.
pub const LEGACY_LOCATION_MARKER: &str = "location.json";

/// Data subdirectory in portable mode (next to the binary).
pub const PORTABLE_DATA_SUBDIR: &str = "data";

/// The invitation file [`Paths::ensure_dirs`] leaves in a freshly created
/// `dictionaries/`. Not a dictionary: the loader reads `*.aff`/`*.dic` pairs and
/// ignores everything else (`features/spellcheck/dict.rs`).
pub const DICTIONARIES_README: &str = "README.txt";

/// A path as a person types it after a command: `~` is their home folder, as in every
/// shell. `~name`, another person's, is a name like any other.
pub fn typed_path(path: &str) -> PathBuf {
    let home = || directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf());
    under_home(path, home).unwrap_or_else(|| PathBuf::from(path))
}

/// `path` with its `~` written out; `None` — it has none, or there is no home.
fn under_home(path: &str, home: impl Fn() -> Option<PathBuf>) -> Option<PathBuf> {
    let rest = path.strip_prefix('~')?;
    if rest.is_empty() {
        return home();
    }
    let inside = rest.strip_prefix(std::path::is_separator)?;
    Some(home()?.join(inside.trim_start_matches(std::path::is_separator)))
}

/// Storage mode for user data, set by the `defaults.json` defaults file next
/// to the executable (the `mode` field, plus `path` for `path`). No/empty
/// marker → [`DataLocation::Portable`] (backward compatibility: existing
/// installs keep data next to the binary) — or [`DataLocation::System`] for a
/// binary cargo installed, when nothing is beside it yet
/// ([`Defaults::for_binary`]).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum DataLocation {
    /// Data next to the executable (a portable install).
    #[default]
    Portable,
    /// Data in the user's standard OS folder (Windows
    /// `%APPDATA%\mindfork-rs\data`, Linux `~/.local/share/mindfork-rs`, macOS
    /// `~/Library/Application Support/mindfork-rs`).
    System,
    /// Data in an arbitrary user-specified directory.
    Path { path: String },
}

impl DataLocation {
    /// Root data directory for this mode. `exe_dir` — the binary's directory
    /// (in portable mode the root = `exe_dir/data`).
    pub fn root_dir(&self, exe_dir: &Path) -> Result<PathBuf> {
        match self {
            Self::Portable => Ok(exe_dir.join(PORTABLE_DATA_SUBDIR)),
            Self::System => {
                // English context: this error occurs in `Paths::resolve` before
                // the CLI language is known (docs/history/i18n-cli.md §7 — the
                // "before the language is known" boundary).
                // Deliberately the project id `mindfork-rs`, NOT the binary name
                // (`mindfork`, credits::APP_NAME): this string keys the existing
                // per-user data folder, and following the rename would strand
                // that data (docs/research/binary-rename.md §3).
                let dirs = directories::ProjectDirs::from("", "", "mindfork-rs")
                    .context("cannot determine the standard OS data folder")?;
                Ok(dirs.data_dir().to_path_buf())
            }
            Self::Path { path } => {
                let trimmed = path.trim();
                anyhow::ensure!(
                    !trimmed.is_empty(),
                    "in \"path\" mode the {DEFAULTS_MARKER} file must specify a non-empty path"
                );
                Ok(PathBuf::from(trimmed))
            }
        }
    }
}

/// Installation defaults from the `defaults.json` file next to the binary:
/// data storage mode (`mode`/`path`, flat — compatible with the old
/// `location.json`) **and** the agent-scaffold language for new profiles
/// (`default_language`, axis A — docs/history/i18n.md). Filled in by the
/// installer (or by hand). Missing fields → defaults (portable, language
/// detected from the OS locale — see [`Paths::resolve`]).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Defaults {
    /// Storage mode (flat in JSON: `mode`/`path` at the top level — byte-compatible
    /// with the previous `location.json`).
    #[serde(flatten, default)]
    pub location: DataLocation,
    /// The language the **first** profile (bootstrap) and new profiles are
    /// created in, **and** the interface language on a fresh install. Not the
    /// model's reply language. `Some(..)` — explicitly set by the installer
    /// (Windows); `None` (the field is absent — e.g. a deb/rpm package writes
    /// only `{"mode":"system"}`, installers.md §4.3) → [`Paths::resolve`]
    /// detects the language from the OS locale. See docs/history/i18n.md.
    #[serde(default)]
    pub default_language: Option<Lang>,
}

/// Drops a leading UTF-8 BOM (`EF BB BF`), if present. Installers and editors
/// (Inno's Pascal helpers, some Windows editors) may write `defaults.json`
/// with a BOM — `serde_json::from_slice` fails on it. Precedents for dropping
/// it in this project: `rag_ingest::read_text`, the LameLLaMA importer.
fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)
}

impl Defaults {
    /// The installation defaults of the binary named `exe_name` in `exe_dir`.
    ///
    /// A marker beside it decides whenever there is one ([`Defaults::read_marker`]),
    /// an empty one included. Without one the data root is portable — as it has
    /// always been — with one exception: a binary **cargo installed**
    /// ([`installed_by_cargo`]) gets the standard OS folder, as the packages and
    /// the installer give it. `cargo install` puts only the executable in
    /// `~/.cargo/bin`, so no marker can arrive with it, and a portable root there
    /// is a `data/` among the toolchain's binaries that `cargo uninstall` leaves
    /// behind.
    ///
    /// **Unless a `data/` is already beside the binary** — every cargo install
    /// before this one made it there, and a start that looked elsewhere would
    /// show an empty app over the user's chats. So it stays in use until the
    /// user moves it (docs/install.md §1); anything at that path counts, and so
    /// does a path that cannot be checked — the cost of keeping the old root is
    /// a folder in the wrong place, the cost of leaving it is the data.
    pub fn for_binary(exe_dir: &Path, exe_name: &OsStr) -> Result<Self> {
        if let Some(defaults) = Self::read_marker(exe_dir)? {
            return Ok(defaults);
        }
        let portable_root_exists =
            !matches!(exe_dir.join(PORTABLE_DATA_SUBDIR).try_exists(), Ok(false));
        let location = if !portable_root_exists && installed_by_cargo(exe_dir, exe_name) {
            DataLocation::System
        } else {
            DataLocation::Portable
        };
        Ok(Self {
            location,
            default_language: None,
        })
    }

    /// Reads the marker next to the binary: `defaults.json` first, falling back
    /// to the legacy `location.json` (storage mode only; language = `None`) if
    /// absent. Neither present → `None`; an empty file → the defaults. A
    /// corrupt JSON is an **error** (not a silent fallback), so a typo doesn't
    /// quietly redirect to the wrong empty dataset. A leading UTF-8 BOM is
    /// dropped ([`strip_bom`]).
    fn read_marker(exe_dir: &Path) -> Result<Option<Self>> {
        let primary = exe_dir.join(DEFAULTS_MARKER);
        let marker = if primary.exists() {
            primary
        } else {
            exe_dir.join(LEGACY_LOCATION_MARKER)
        };
        // English contexts: the marker is read from `Paths::resolve` before the
        // CLI language is known (docs/history/i18n-cli.md §7 — the "before the
        // language is known" boundary).
        match std::fs::read(&marker) {
            Ok(bytes) => {
                let bytes = strip_bom(&bytes);
                if bytes.iter().all(u8::is_ascii_whitespace) {
                    Ok(Some(Self::default()))
                } else {
                    serde_json::from_slice(bytes)
                        .map(Some)
                        .with_context(|| format!("parsing defaults file {}", marker.display()))
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("reading defaults file {}", marker.display())),
        }
    }
}

/// The record cargo keeps in an install root, beside its `bin/`: every package
/// `cargo install` put there (crates.io, `--git`, `--path`; cargo-binstall
/// writes it too), with the file names of the binaries it installed.
const CARGO_INSTALL_RECORD: &str = ".crates2.json";

/// The part of [`CARGO_INSTALL_RECORD`] read here; cargo's other fields are
/// ignored. Measured with cargo 1.96: `{"installs":{"<pkg> <ver> (<source>)":
/// {"bins":["<name>"],…}}}`.
#[derive(Deserialize)]
struct CargoInstalls {
    #[serde(default)]
    installs: std::collections::HashMap<String, CargoInstall>,
}

#[derive(Deserialize)]
struct CargoInstall {
    #[serde(default)]
    bins: Vec<String>,
}

/// Whether cargo installed the binary `exe_name` in `exe_dir`: the directory is
/// an install root's `bin/` and the root's [`CARGO_INSTALL_RECORD`] lists the
/// file. The names there carry the platform's suffix — cargo's `exe_names`
/// appends `EXE_SUFFIX`, so `mindfork.exe` on Windows — and Windows compares
/// them without case, as its file system does.
///
/// Anything unexpected answers `false` — a missing or unreadable record, one
/// that does not parse, a binary it does not list (an archive unpacked into
/// `~/.cargo/bin` by hand is not cargo's) — and `false` is the portable root
/// every version before this one used.
fn installed_by_cargo(exe_dir: &Path, exe_name: &OsStr) -> bool {
    let same = |a: &str, b: &str| {
        if cfg!(windows) {
            a.eq_ignore_ascii_case(b)
        } else {
            a == b
        }
    };
    let (Some(dir_name), Some(root), Some(exe_name)) = (
        exe_dir.file_name().and_then(OsStr::to_str),
        exe_dir.parent(),
        exe_name.to_str(),
    ) else {
        return false;
    };
    if !same(dir_name, "bin") {
        return false;
    }
    let Ok(bytes) = std::fs::read(root.join(CARGO_INSTALL_RECORD)) else {
        return false;
    };
    serde_json::from_slice::<CargoInstalls>(&bytes).is_ok_and(|record| {
        record
            .installs
            .values()
            .flat_map(|install| &install.bins)
            .any(|bin| same(bin, exe_name))
    })
}

/// A set of paths to application data, computed from the root directory.
///
/// In production the root is the executable's directory (portable mode); in
/// tests a temp directory is used via [`Paths::with_root`]. Also carries the
/// scaffold language of new profiles (`default_language`) from `defaults.json`.
#[derive(Debug, Clone)]
pub struct Paths {
    root: PathBuf,
    default_language: Lang,
    /// The executable's directory — on unix the real path, the symlink target
    /// (`/usr/bin/…` → `/usr/lib/<pkg>/…`; [`exe_location`]). Needed to find read-only
    /// resources placed next to the binary (dictionaries, installers.md §4.2) when the
    /// data root isn't portable (`system`/`path`). `None` in tests (`with_root`).
    exe_dir: Option<PathBuf>,
    /// A sandbox directory other than `<root>/sandbox`: a live test pointing a temporary
    /// data root at a provisioned sandbox (docs/history/sandbox-file-exchange.md §11 S13). Only
    /// `Paths::with_sandbox_dir`, a test helper, sets it.
    sandbox_override: Option<PathBuf>,
    /// How the data root was chosen — kept for [`Paths::locations`], which
    /// names it beside the root. [`DataLocation::Portable`] under `with_root`.
    location: DataLocation,
}

/// Where the program and its data are, as the help dialog's "About" tab shows
/// them (spec §11.7): the binary's directory, the data root with the mode that
/// chose it, and the logs. Computed once at launch ([`Paths::locations`]); the
/// demo shows a made-up set instead (`features::demo::locations`), so a
/// screenshot carries no one's real folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locations {
    /// The binary's directory — `None` when unknown (tests), and then no row.
    pub program: Option<PathBuf>,
    /// The data root.
    pub data: PathBuf,
    /// How the data root was chosen (`defaults.json`'s `mode`).
    pub storage: DataLocation,
    /// The log directory, `logs/` under the data root.
    pub logs: PathBuf,
}

impl Paths {
    /// Computes the data root and defaults from the `defaults.json` file next
    /// to the binary (fallback — the legacy `location.json`; neither — portable,
    /// or the OS folder for a cargo install, [`Defaults::for_binary`]) **without
    /// creating directories** — for the CLI's early "peek" phase, where the
    /// language/root must be known before parsing arguments, but `--help`
    /// mustn't touch disk (docs/history/i18n-cli.md §3.2). Scaffold/interface
    /// language: explicit from `defaults.json` (`Some`) or detected from the
    /// OS locale (`None` — a fresh install, installers.md §4.3). Creating
    /// directories is separate — [`Paths::ensure_dirs`].
    pub fn resolve() -> Result<Self> {
        let exe = std::env::current_exe().context("cannot resolve current executable path")?;
        let (exe_dir, exe_name) = exe_location(exe)?;

        let defaults = Defaults::for_binary(&exe_dir, &exe_name)?;
        let root = defaults.location.root_dir(&exe_dir)?;
        let mut paths = Self::with_root(root);
        paths.default_language = defaults
            .default_language
            .unwrap_or_else(crate::shared::i18n::detect_os_language);
        paths.exe_dir = Some(exe_dir);
        paths.location = defaults.location;
        Ok(paths)
    }

    /// Creates the data directories (root + the external-locales and
    /// dictionaries directories). Called before working with data (not for
    /// `--help`/`--version`). Idempotent. The localized error context is added
    /// by the caller (`main`) — here a raw io error propagates outward.
    ///
    /// `loc` is the locale the invitation file in a freshly created
    /// `dictionaries/` is written in ([`Paths::seed_dictionaries_dir`]).
    pub fn ensure_dirs(&self, loc: &Locale) -> Result<()> {
        std::fs::create_dir_all(&self.root)?;
        Self::restrict_to_owner(&self.root);
        // The external-locales directory is created for discoverability (an
        // empty directory signals "put files here"); creation errors aren't
        // escalated — external locales are optional, built-in bundles work
        // without them.
        let _ = std::fs::create_dir_all(self.locales_dir());
        // The same for the themes: optional, and an empty directory is how a
        // user finds where a theme goes.
        let _ = std::fs::create_dir_all(self.themes_dir());
        self.seed_dictionaries_dir(loc);
        Ok(())
    }

    /// Creates `dictionaries/` under the data root when it is missing, with a
    /// `README.txt` in it inviting the user to add their own Hunspell pairs.
    ///
    /// **Why it has to exist at all.** Where the shipped dictionaries land
    /// depends on the storage mode: portable puts them in this very directory,
    /// while `system`/`path` leaves them next to the binary
    /// ([`Paths::bundled_dictionaries_dir`], installers.md §4.2) — the install
    /// folder (`…\AppData\Local\Programs\mindfork-rs` on Windows), which is
    /// the right place for files the installer put there and the wrong place
    /// for the user's own, since an update or an uninstall owns it. Under a
    /// system install the data root then had **no** `dictionaries/` at all, so
    /// there was nowhere obvious to add one. The
    /// empty directory is the same discoverability argument as `locales/`
    /// above; the file in it is what a directory alone cannot say — the file
    /// naming convention, and that the shipped dictionaries stay loaded.
    ///
    /// **Only when the directory is missing entirely**, never into one that
    /// already exists: after the first launch the file is the user's — deleting
    /// it has to stick, and an edited copy must not be overwritten on the next
    /// start. Which also means a portable install (where the directory arrives
    /// with the dictionaries in it) is left exactly as it was.
    ///
    /// Failures are not escalated, for the same reason as `locales/`: the
    /// bundled dictionaries load either way, and a startup that dies over an
    /// unwritable hint would be worse than the hint being missing.
    fn seed_dictionaries_dir(&self, loc: &Locale) {
        let dir = self.dictionaries_dir();
        if dir.exists() || std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let text = loc.t("dictionaries.readme");
        // Platform line endings: this file exists to be opened in whatever
        // editor the OS puts in front of the user, and on Windows that is still
        // Notepad's world. The bundles hold plain `\n`.
        #[cfg(windows)]
        let text = text.replace('\n', "\r\n");
        let _ = std::fs::write(dir.join(DICTIONARIES_README), text.as_bytes());
    }

    /// Creates a path set from an arbitrary root (used in tests). The
    /// scaffold language of new profiles is the default (`ru`); the binary's
    /// directory is unknown (`None`).
    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            default_language: Lang::default(),
            exe_dir: None,
            sandbox_override: None,
            location: DataLocation::default(),
        }
    }

    /// The locations the "About" tab shows ([`Locations`]). The data root is
    /// made absolute: a `path` mode may name a relative directory, which every
    /// file the app opens resolves against the working directory, and a row
    /// reading `my-data` would not say which one. Lexical only
    /// (`std::path::absolute`): no symlink is followed and nothing is touched;
    /// a root it cannot resolve is shown as given.
    pub fn locations(&self) -> Locations {
        let absolute = |path: PathBuf| std::path::absolute(&path).unwrap_or(path);
        Locations {
            program: self.exe_dir.clone(),
            data: absolute(self.root.clone()),
            storage: self.location.clone(),
            logs: absolute(self.log_dir()),
        }
    }

    /// Overrides the default language (tests only). [`Paths::with_root`] uses
    /// `Lang::default()`, which is the same value `AppConfig` deserializes to —
    /// so a test asserting that a language was *seeded* from here would pass
    /// even with the seeding removed. This makes such a test able to fail.
    #[cfg(test)]
    pub fn with_default_language(mut self, lang: Lang) -> Self {
        self.default_language = lang;
        self
    }

    /// Points the sandbox at `dir` rather than `<root>/sandbox` (tests only): a live smoke
    /// runs the real registry over a temporary data root and a provisioned sandbox —
    /// copying one is 250 MB, and reading an environment variable inside the registry
    /// would be test plumbing in production code.
    #[cfg(test)]
    pub fn with_sandbox_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.sandbox_override = Some(dir.into());
        self
    }

    /// Root data directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The agent-scaffold language for new profiles (from `defaults.json`,
    /// axis A). Bootstrap of the first profile and profile creation take it.
    /// See docs/history/i18n.md.
    pub fn default_language(&self) -> Lang {
        self.default_language
    }

    /// Global configuration (`settings.json`).
    pub fn settings_file(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    /// Profile list (`profiles.json`).
    pub fn profiles_file(&self) -> PathBuf {
        self.root.join("profiles.json")
    }

    /// Directory with chat files (`chats/`).
    pub fn chats_dir(&self) -> PathBuf {
        self.root.join("chats")
    }

    /// A specific chat's file (`chats/{id}.json`).
    pub fn chat_file(&self, chat_id: &str) -> PathBuf {
        self.chats_dir().join(format!("{chat_id}.json"))
    }

    /// Notes and RAG database (`data.db`).
    pub fn data_db(&self) -> PathBuf {
        self.root.join("data.db")
    }

    /// Change journals of chats' code workspaces (`workspace/<chat-id>/`,
    /// spec §9.12). Under the app's data root rather than inside the user's
    /// project: bookkeeping scattered through a checkout would show up in their
    /// own `git status`. Backed up with the rest of the data root — a baseline
    /// is the one thing this track stores that cannot be recomputed.
    pub fn workspace_dir(&self) -> PathBuf {
        self.root.join("workspace")
    }

    /// The MCP servers' approved tool catalogs (`mcp/<server>.json`): the text the
    /// person confirmed, kept so a changed catalog can be compared with it tool by
    /// tool (docs/research/mcp-2026.md §9, F1). Packed by `features::backup`.
    pub fn mcp_dir(&self) -> PathBuf {
        self.root.join("mcp")
    }

    /// Files stored with chats (`files/<chat-id>/`): what `python_exec` saved to
    /// `/w/out`, kept for the user (docs/history/sandbox-file-exchange.md, spec §9.7). User data
    /// that cannot be recomputed, so `features::backup` packs it.
    pub fn files_dir(&self) -> PathBuf {
        self.root.join("files")
    }

    /// The chats' stories (`stories/<chat-id>/<story-id>.db`, docs/history/fabula.md §6
    /// T5): each a Fabula database under its chat's id, as `files/<chat-id>/`
    /// is. User data, so `features::backup` packs it; a story counts as deleted
    /// while its chat is hidden (T4).
    pub fn stories_dir(&self) -> PathBuf {
        self.root.join("stories")
    }

    /// The stories' call logs (`story-logs/<chat-id>/<story-id>.db`): every
    /// model call, for replay. Outside backups by the owner's decision
    /// (docs/research/fabula-engine.md §15): a restore neither packs nor
    /// clears it.
    pub fn story_logs_dir(&self) -> PathBuf {
        self.root.join("story-logs")
    }

    /// The database of story `story_id` in chat `chat_id`.
    pub fn story_db(&self, chat_id: &str, story_id: &str) -> PathBuf {
        self.stories_dir()
            .join(chat_id)
            .join(format!("{story_id}.db"))
    }

    /// The call log of story `story_id` in chat `chat_id`.
    pub fn story_log(&self, chat_id: &str, story_id: &str) -> PathBuf {
        self.story_logs_dir()
            .join(chat_id)
            .join(format!("{story_id}.db"))
    }

    /// The disposable search cache (`cache.db`) — a full-text index over chat
    /// content. Derived data: deleting it is a supported repair, and
    /// `features/backup.rs` leaves it out of archives by construction (its
    /// include list is an allowlist). See
    /// docs/research/chat-content-search.md §2.
    pub fn cache_db(&self) -> PathBuf {
        self.root.join("cache.db")
    }

    /// Hunspell dictionaries directory (`dictionaries/`) under the data root.
    pub fn dictionaries_dir(&self) -> PathBuf {
        self.root.join("dictionaries")
    }

    /// Fallback dictionaries directory in the **portable layout next to the
    /// binary** (`<exe_dir>/data/dictionaries`) — a source of read-only
    /// resources placed by the installer/package when the data root isn't
    /// portable (`system`/`path`) and it has no dictionaries. In portable mode
    /// coincides with [`Self::dictionaries_dir`] (the fallback adds nothing — dupes
    /// are filtered by name). `None` when the binary's directory is unknown
    /// (tests). See installers.md §4.2 / P1.
    pub fn bundled_dictionaries_dir(&self) -> Option<PathBuf> {
        self.exe_dir
            .as_ref()
            .map(|d| d.join(PORTABLE_DATA_SUBDIR).join("dictionaries"))
    }

    /// The application binary's own directory. `None` when it is unknown
    /// (`with_root`, i.e. tests). Used to look for read-only resources placed
    /// beside the executable — the dictionaries above, and a `llama-server`
    /// unpacked next to the app (spec §3.4).
    pub fn exe_dir(&self) -> Option<&Path> {
        self.exe_dir.as_deref()
    }

    /// The data root, for the owner only (`0700`), on **every** start rather than only at
    /// creation: measured on Ubuntu 24.04, the default umask makes it `0755` and
    /// `settings.json` `0644`, so what an older version created is what needs tightening
    /// (docs/research/safe-defaults.md D8). One `chmod` on the root closes every file
    /// beneath it, since reaching them needs `x` here. A failure is ignored — a root on a
    /// filesystem without Unix modes (a mounted share) still has to work.
    #[cfg(unix)]
    fn restrict_to_owner(dir: &Path) {
        use std::os::unix::fs::PermissionsExt;
        if let Err(err) = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)) {
            tracing::debug!(path = %dir.display(), %err, "could not restrict the data root");
        }
    }

    /// Windows has no mode bits to set: a per-user data root there is already covered by
    /// the profile's ACL, and DPAPI keeps the secrets machine- and user-bound (ADR 0008).
    #[cfg(not(unix))]
    fn restrict_to_owner(_dir: &Path) {}

    /// The directories no file or code tool may read or write: the data root and
    /// the binary's own directory, where `defaults.json` decides the data root.
    /// Writing either is code execution at the next launch (an MCP server in
    /// `settings.json`, a replaced binary); reading the data root reaches every
    /// stored key and every other conversation past the opt-ins that guard them
    /// (docs/research/safe-defaults.md D2).
    pub fn app_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.root.clone()];
        dirs.extend(self.exe_dir.clone());
        dirs
    }

    /// External-locales directory (`locales/`): `<code>.json` overrides the
    /// built-in bundle of the same language or adds a new language without
    /// rebuilding (axis A/B, Tier 3 — docs/history/i18n-external-locales.md).
    /// Loaded once at startup.
    pub fn locales_dir(&self) -> PathBuf {
        self.root.join("locales")
    }

    /// The user's themes (`themes/`): `<name>.json` is a theme of the full
    /// colour mode, listed in settings by its name (spec §11.6,
    /// docs/history/theme-modes.md §10). Read once at startup.
    pub fn themes_dir(&self) -> PathBuf {
        self.root.join("themes")
    }

    /// Spellcheck personal dictionary (`personal_dictionary.txt`).
    pub fn personal_dictionary(&self) -> PathBuf {
        self.root.join("personal_dictionary.txt")
    }

    /// Log directory (`logs/`).
    pub fn log_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    /// Where the CUDA driver keeps the kernels it compiles for the managed
    /// `llama-server`s (`cuda-cache/`) — given to them as `CUDA_CACHE_PATH`
    /// unless the environment names one (spec §3.4).
    ///
    /// Derived data: deleting it costs one compile on the next start. A card
    /// the llama.cpp build has no kernels of its own for compiles them from
    /// PTX at every start without a cache — about 60 s on a B200, measured —
    /// and the driver's default cache (`~/.nv/ComputeCache`) is on a
    /// container's disk, which a rented pod clears at every stop; the data
    /// root is on its volume. Like `llama/`, it is outside `features::backup`'s
    /// allow-list: neither packed nor removed by a restore.
    pub fn cuda_cache_dir(&self) -> PathBuf {
        self.root.join("cuda-cache")
    }

    /// Backups directory (`backups/`).
    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    /// Python sandbox directory (`sandbox/`): the `wasmer` binary,
    /// `python.webc`, `site-packages/`. Populated by `mindfork sandbox setup`
    /// (Phase 2).
    pub fn sandbox_dir(&self) -> PathBuf {
        self.sandbox_override
            .clone()
            .unwrap_or_else(|| self.root.join("sandbox"))
    }

    /// Downloaded llama.cpp builds (`llama/`), one directory per install named
    /// `<backend>-<tag>` (`cuda-12.4-b10883`). Populated by `mindfork llama
    /// setup` — see [docs/research/llama-cpp-download.md](../../docs/research/llama-cpp-download.md)
    /// §4.3 and spec §3.4.
    ///
    /// Like `sandbox/`, it holds re-downloadable assets rather than user data:
    /// `features::backup` works off an allow-list, so this directory is neither
    /// packed into an archive nor removed by a restore.
    pub fn llama_dir(&self) -> PathBuf {
        self.root.join("llama")
    }
}

/// The directory the binary really lives in, and its file name, for the path
/// `current_exe` gave.
///
/// On Linux that path is `/proc/self/exe` — already the symlink's target. On
/// macOS it is the path the binary was **started by**, so through
/// `/usr/local/bin/mindfork` or a Homebrew `bin/` link the portable data root,
/// `defaults.json` and the dictionaries were looked for beside the link
/// (measured, docs/research/macos.md §4.3). Resolved on every unix; not on
/// Windows, where `canonicalize` returns a `\\?\` verbatim path and
/// `current_exe` already names the file itself. The name is the real file's
/// too: it is what cargo's install record lists ([`installed_by_cargo`]).
fn exe_location(exe: PathBuf) -> Result<(PathBuf, OsString)> {
    #[cfg(unix)]
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let dir = exe
        .parent()
        .context("cannot determine executable directory")?;
    let name = exe
        .file_name()
        .context("cannot determine executable name")?;
    Ok((dir.to_path_buf(), name.to_os_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tilde_is_the_home_folder() {
        let home = || Some(PathBuf::from("home"));
        let of = |path: &str| under_home(path, home);
        assert_eq!(of("~"), Some("home".into()));
        assert_eq!(of("~/a b/c.md"), Some(Path::new("home").join("a b/c.md")));
        assert_eq!(of("~/"), Some(Path::new("home").join("")));
        // A second separator does not make the rest a path from the root.
        assert_eq!(of("~//etc"), Some(Path::new("home").join("etc")));
        for name in ["~anna/notes", "a/~/b", "notes~", ""] {
            assert_eq!(of(name), None, "{name:?}");
            assert_eq!(typed_path(name), PathBuf::from(name));
        }
        assert_eq!(under_home("~/a", || None), None, "nowhere to go");
        assert!(typed_path("~/a").is_absolute());
    }

    #[test]
    fn files_live_under_root() {
        let p = Paths::with_root("data-root");
        assert!(p.settings_file().ends_with("settings.json"));
        assert!(p.profiles_file().ends_with("profiles.json"));
        assert!(p.data_db().ends_with("data.db"));
        assert!(p.personal_dictionary().ends_with("personal_dictionary.txt"));
        assert!(p.chats_dir().ends_with("chats"));
        assert!(p.dictionaries_dir().ends_with("dictionaries"));
        assert!(p.log_dir().ends_with("logs"));
        assert!(p.cuda_cache_dir().ends_with("cuda-cache"));
    }

    #[test]
    fn chat_file_is_named_by_id_under_chats_dir() {
        let p = Paths::with_root("data-root");
        let f = p.chat_file("abc123");
        assert!(f.ends_with("abc123.json"));
        assert_eq!(f.parent(), Some(p.chats_dir().as_path()));
    }

    /// A story and its call log sit under their chat's id, in two directories
    /// of their own: the first goes into backups and the second does not
    /// (docs/history/fabula.md §6, T5).
    #[test]
    fn a_story_and_its_call_log_are_named_by_their_chat_and_their_id() {
        let p = Paths::with_root("data-root");
        let db = p.story_db("chat", "story");
        assert_eq!(db, Path::new("data-root/stories/chat/story.db"));
        let log = p.story_log("chat", "story");
        assert_eq!(log, Path::new("data-root/story-logs/chat/story.db"));
        assert_eq!(
            db.parent().unwrap().parent(),
            Some(p.stories_dir().as_path())
        );
        assert_eq!(
            log.parent().unwrap().parent(),
            Some(p.story_logs_dir().as_path())
        );
    }

    #[test]
    fn root_is_preserved() {
        let p = Paths::with_root("some/root");
        assert_eq!(p.root(), Path::new("some/root"));
    }

    /// The "About" tab's locations (spec §11.7): a relative root is shown
    /// absolute — against the working directory, the same base every file the
    /// app opens under it resolves against — the logs are the root's own
    /// `logs/`, and a path set with no binary behind it names no program.
    #[test]
    fn locations_are_absolute_and_name_the_mode() {
        let p = Paths::with_root("some/root");
        let at = p.locations();
        assert!(
            at.data.is_absolute(),
            "a relative root shown as given: {at:?}"
        );
        assert_eq!(at.data, std::env::current_dir().unwrap().join("some/root"));
        assert_eq!(at.logs, at.data.join("logs"));
        assert_eq!(at.program, None);
        assert_eq!(at.storage, DataLocation::Portable);

        // An absolute root is kept as it is.
        let root = std::env::temp_dir().join("mindfork-locations");
        assert_eq!(Paths::with_root(&root).locations().data, root);
    }

    #[test]
    fn cache_db_under_root_next_to_data_db() {
        // The search index is a *second* database at the root, not a sibling of
        // `data.db` inside it — that separation is what lets it be deleted (and
        // excluded from backups) without touching user content (research §2).
        let p = Paths::with_root("data-root");
        assert!(p.cache_db().ends_with("cache.db"));
        assert_eq!(p.cache_db().parent(), Some(p.root()));
        assert_ne!(p.cache_db(), p.data_db());
    }

    #[test]
    fn backups_dir_under_root() {
        let p = Paths::with_root("data-root");
        assert!(p.backups_dir().ends_with("backups"));
        assert_eq!(p.backups_dir().parent(), Some(p.root()));
    }

    #[test]
    fn themes_dir_under_root() {
        let p = Paths::with_root(PathBuf::from("/tmp/mindfork"));
        assert!(p.themes_dir().ends_with("themes"));
        assert_eq!(p.themes_dir().parent(), Some(p.root()));
    }

    /// The two directories a user puts files of their own into are there to
    /// be found, empty, from the first run.
    #[test]
    fn the_directories_for_a_users_files_are_created_empty() {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths::with_root(dir.path().join("data"));
        p.ensure_dirs(crate::shared::i18n::locale(crate::shared::i18n::Lang::En))
            .unwrap();
        for made in [p.themes_dir(), p.locales_dir()] {
            assert!(made.is_dir(), "{}", made.display());
            assert_eq!(std::fs::read_dir(&made).unwrap().count(), 0);
        }
    }

    #[test]
    fn locales_dir_under_root() {
        let p = Paths::with_root("data-root");
        assert!(p.locales_dir().ends_with("locales"));
        assert_eq!(p.locales_dir().parent(), Some(p.root()));
    }

    /// The installed file's name: what cargo's record lists for it.
    const EXE: &str = if cfg!(windows) {
        "mindfork.exe"
    } else {
        "mindfork"
    };

    /// What a binary named [`EXE`] in `dir` starts with.
    fn read(dir: &Path) -> Result<Defaults> {
        Defaults::for_binary(dir, OsStr::new(EXE))
    }

    /// An install root as `cargo install --root <root>` leaves it: the binary in
    /// `bin/` and the record beside `bin/`, listing `bins` (the shape measured
    /// with cargo 1.96, `CargoInstalls`). Returns `bin/`.
    fn cargo_root(dir: &tempfile::TempDir, bins: &[&str]) -> PathBuf {
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(EXE), b"").unwrap();
        let record = serde_json::json!({ "installs": {
            "mindfork 0.26.0 (registry+https://github.com/rust-lang/crates.io-index)": {
                "version_req": null, "bins": bins, "features": [], "all_features": false,
                "no_default_features": false, "profile": "release",
            },
            "ripgrep 15.1.0 (registry+https://github.com/rust-lang/crates.io-index)": {
                "bins": [if cfg!(windows) { "rg.exe" } else { "rg" }],
            },
        }});
        std::fs::write(
            dir.path().join(CARGO_INSTALL_RECORD),
            serde_json::to_vec(&record).unwrap(),
        )
        .unwrap();
        bin
    }

    #[test]
    fn a_binary_cargo_installed_keeps_its_data_in_the_os_folder() {
        let dir = tempfile::tempdir().unwrap();
        let bin = cargo_root(&dir, &[EXE]);
        let d = read(&bin).unwrap();
        assert_eq!(d.location, DataLocation::System);
        // The language is still the OS locale's, as for any install with no marker.
        assert_eq!(d.default_language, None);
    }

    /// Every cargo install before this one made `~/.cargo/bin/data`; a start
    /// that moved to the OS folder would show an empty app over those chats.
    #[test]
    fn a_cargo_install_with_data_beside_it_keeps_using_it() {
        let dir = tempfile::tempdir().unwrap();
        let bin = cargo_root(&dir, &[EXE]);
        std::fs::create_dir_all(bin.join(PORTABLE_DATA_SUBDIR)).unwrap();
        assert_eq!(read(&bin).unwrap().location, DataLocation::Portable);
    }

    /// The marker decides over the record, `portable` included — the way to keep
    /// a cargo install's data beside it.
    #[test]
    fn a_marker_beside_a_cargo_install_decides() {
        let dir = tempfile::tempdir().unwrap();
        let bin = cargo_root(&dir, &[EXE]);
        std::fs::write(bin.join(DEFAULTS_MARKER), r#"{"mode":"portable"}"#).unwrap();
        assert_eq!(read(&bin).unwrap().location, DataLocation::Portable);
        // An empty one is a marker too: the defaults, which are portable.
        std::fs::write(bin.join(DEFAULTS_MARKER), "").unwrap();
        assert_eq!(read(&bin).unwrap().location, DataLocation::Portable);
    }

    /// A record that does not list this binary — another crate's, or an archive
    /// unpacked into `~/.cargo/bin` by hand — is not a cargo install of it.
    #[test]
    fn a_binary_the_record_does_not_list_is_portable() {
        let dir = tempfile::tempdir().unwrap();
        let bin = cargo_root(&dir, &["mindfork-other"]);
        assert_eq!(read(&bin).unwrap().location, DataLocation::Portable);
    }

    #[test]
    fn a_record_that_does_not_parse_is_portable() {
        let dir = tempfile::tempdir().unwrap();
        let bin = cargo_root(&dir, &[EXE]);
        std::fs::write(dir.path().join(CARGO_INSTALL_RECORD), "{ not json").unwrap();
        assert_eq!(read(&bin).unwrap().location, DataLocation::Portable);
    }

    /// cargo installs into `<root>/bin` only; a binary elsewhere in a directory
    /// that holds a record is not one of its installs.
    #[test]
    fn a_binary_outside_bin_is_portable() {
        let dir = tempfile::tempdir().unwrap();
        cargo_root(&dir, &[EXE]);
        let tools = dir.path().join("tools");
        std::fs::create_dir_all(&tools).unwrap();
        std::fs::write(tools.join(EXE), b"").unwrap();
        assert_eq!(read(&tools).unwrap().location, DataLocation::Portable);
    }

    /// The record's names are compared as the file system compares them:
    /// without case on Windows, exactly elsewhere.
    #[test]
    fn a_name_differing_only_in_case_matches_on_windows_only() {
        let dir = tempfile::tempdir().unwrap();
        let bin = cargo_root(&dir, &[&EXE.to_uppercase()]);
        assert_eq!(installed_by_cargo(&bin, OsStr::new(EXE)), cfg!(windows));
    }

    #[test]
    fn missing_marker_is_portable() {
        let dir = tempfile::tempdir().unwrap();
        let loc = read(dir.path()).unwrap().location;
        assert_eq!(loc, DataLocation::Portable);
        // Portable mode: root = the `data/` subdirectory next to the binary.
        assert_eq!(
            loc.root_dir(dir.path()).unwrap(),
            dir.path().join(PORTABLE_DATA_SUBDIR)
        );
    }

    #[test]
    fn whitespace_marker_is_portable() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DEFAULTS_MARKER), "  \n\t").unwrap();
        assert_eq!(read(dir.path()).unwrap().location, DataLocation::Portable);
    }

    #[test]
    fn portable_and_path_modes_round_trip() {
        for (json, expect) in [
            (r#"{"mode":"portable"}"#, DataLocation::Portable),
            (r#"{"mode":"system"}"#, DataLocation::System),
            (
                r#"{"mode":"path","path":"D:\\data"}"#,
                DataLocation::Path {
                    path: "D:\\data".into(),
                },
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join(DEFAULTS_MARKER), json).unwrap();
            assert_eq!(read(dir.path()).unwrap().location, expect);
        }
    }

    #[test]
    fn explicit_path_mode_resolves_to_that_path() {
        let loc = DataLocation::Path {
            path: "  custom/data/dir  ".into(),
        };
        // The path is trimmed; the binary's directory is ignored.
        assert_eq!(
            loc.root_dir(Path::new("/exe")).unwrap(),
            PathBuf::from("custom/data/dir")
        );
    }

    #[test]
    fn empty_path_mode_errors() {
        let loc = DataLocation::Path { path: "   ".into() };
        assert!(loc.root_dir(Path::new("/exe")).is_err());
    }

    #[test]
    fn corrupted_marker_errors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DEFAULTS_MARKER), "{ not valid json").unwrap();
        assert!(read(dir.path()).is_err());
    }

    #[test]
    fn system_mode_root_mentions_app() {
        // We don't assert the exact path (OS/user-dependent), but it must
        // point to the application's directory.
        let root = DataLocation::System.root_dir(Path::new("/exe")).unwrap();
        assert!(root.to_string_lossy().contains("mindfork-rs"));
    }

    #[test]
    fn defaults_reads_storage_and_language() {
        // defaults.json carries the storage mode (flat) + the scaffold language.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(DEFAULTS_MARKER),
            r#"{"mode":"path","path":"D:\\data","default_language":"en"}"#,
        )
        .unwrap();
        let d = read(dir.path()).unwrap();
        assert_eq!(
            d.location,
            DataLocation::Path {
                path: "D:\\data".into()
            }
        );
        assert_eq!(d.default_language, Some(Lang::En));
    }

    #[test]
    fn defaults_missing_has_no_explicit_language() {
        // No file → defaults: portable + language unset (detected from the OS locale).
        let dir = tempfile::tempdir().unwrap();
        let d = read(dir.path()).unwrap();
        assert_eq!(d, Defaults::default());
        assert_eq!(d.location, DataLocation::Portable);
        assert_eq!(d.default_language, None);
    }

    #[test]
    fn defaults_without_language_field_is_none() {
        // A package writes only the mode (installers.md §4.3) → language None → detected from the locale.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DEFAULTS_MARKER), r#"{"mode":"system"}"#).unwrap();
        let d = read(dir.path()).unwrap();
        assert_eq!(d.location, DataLocation::System);
        assert_eq!(d.default_language, None);
    }

    #[test]
    fn defaults_falls_back_to_legacy_location_marker() {
        // No defaults.json → the old location.json is read (mode only; language None).
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(LEGACY_LOCATION_MARKER),
            r#"{"mode":"system"}"#,
        )
        .unwrap();
        let d = read(dir.path()).unwrap();
        assert_eq!(d.location, DataLocation::System);
        assert_eq!(d.default_language, None);
    }

    #[test]
    fn defaults_json_takes_precedence_over_legacy() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(DEFAULTS_MARKER),
            r#"{"mode":"portable","default_language":"en"}"#,
        )
        .unwrap();
        std::fs::write(
            dir.path().join(LEGACY_LOCATION_MARKER),
            r#"{"mode":"system"}"#,
        )
        .unwrap();
        let d = read(dir.path()).unwrap();
        assert_eq!(d.location, DataLocation::Portable);
        assert_eq!(d.default_language, Some(Lang::En));
    }

    #[test]
    fn defaults_tolerates_utf8_bom() {
        // An installer/editor might write the file with a BOM — must not crash startup (P3).
        let dir = tempfile::tempdir().unwrap();
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(br#"{"mode":"system","default_language":"en"}"#);
        std::fs::write(dir.path().join(DEFAULTS_MARKER), bytes).unwrap();
        let d = read(dir.path()).unwrap();
        assert_eq!(d.location, DataLocation::System);
        assert_eq!(d.default_language, Some(Lang::En));
    }

    #[test]
    fn defaults_corrupted_errors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(DEFAULTS_MARKER), "{ bad json").unwrap();
        assert!(read(dir.path()).is_err());
    }

    #[test]
    fn with_root_defaults_to_ru_language() {
        assert_eq!(Paths::with_root("r").default_language(), Lang::Ru);
    }

    #[test]
    fn with_root_has_no_bundled_dictionaries() {
        // The binary's directory is unknown in the test constructor → no fallback dictionaries.
        assert_eq!(Paths::with_root("r").bundled_dictionaries_dir(), None);
    }

    /// A `Paths` over a not-yet-existing root inside a temp directory — what a
    /// first launch under `system`/`path` storage actually sees.
    fn fresh_root(dir: &tempfile::TempDir) -> Paths {
        Paths::with_root(dir.path().join("data"))
    }

    /// The data root is the owner's alone, and **every** start tightens it: a root an
    /// older version created under the default umask is `0755`, which on a shared home
    /// (the project's own lab image has one at `2770`) is every group member's read of
    /// the chats and the encrypted keys (docs/research/safe-defaults.md D8).
    /// A binary started through a symlink has its data beside the real file,
    /// not beside the link — `install.sh`'s `/usr/local/bin` link and a
    /// Homebrew `bin/` link both start it that way.
    #[cfg(unix)]
    #[test]
    fn a_symlinked_binary_keeps_its_data_beside_the_real_file() {
        let dir = tempfile::tempdir().unwrap();
        let (real, links) = (dir.path().join("app"), dir.path().join("bin"));
        std::fs::create_dir_all(&real).unwrap();
        std::fs::create_dir_all(&links).unwrap();
        std::fs::write(real.join("mindfork"), b"").unwrap();
        std::os::unix::fs::symlink(real.join("mindfork"), links.join("mindfork")).unwrap();

        let (got, name) = exe_location(links.join("mindfork")).unwrap();
        assert_eq!(got, std::fs::canonicalize(&real).unwrap());
        assert_eq!(name, "mindfork");
    }

    #[cfg(unix)]
    #[test]
    fn ensure_dirs_restricts_an_existing_root_to_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

        Paths::with_root(&root)
            .ensure_dirs(crate::shared::i18n::locale(Lang::En))
            .unwrap();

        let mode = std::fs::metadata(&root).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "the root stayed readable to others: {mode:o}");
    }

    #[test]
    fn ensure_dirs_creates_a_dictionaries_directory_with_an_invitation() {
        // Under a system install the shipped dictionaries live next to the
        // binary, so without this the data root had no `dictionaries/` at all
        // and the user had nowhere to put their own.
        let dir = tempfile::tempdir().unwrap();
        let paths = fresh_root(&dir);
        paths
            .ensure_dirs(crate::shared::i18n::locale(Lang::En))
            .unwrap();

        let readme = paths.dictionaries_dir().join(DICTIONARIES_README);
        let text = std::fs::read_to_string(&readme).unwrap();
        // The invitation names the convention the loader actually reads
        // (`features/spellcheck/dict.rs`): a `*.aff` + `*.dic` pair.
        assert!(text.contains(".aff") && text.contains(".dic"), "{text}");
    }

    #[test]
    fn the_invitation_is_written_in_the_given_language() {
        // The language is the caller's (`main`: the settings language, or
        // `default_language` from defaults.json on a fresh install) — the file
        // is the first thing an installed build says about dictionaries.
        let mut texts = Vec::new();
        for lang in [Lang::En, Lang::Ru] {
            let dir = tempfile::tempdir().unwrap();
            let paths = fresh_root(&dir);
            paths
                .ensure_dirs(crate::shared::i18n::locale(lang))
                .unwrap();
            texts.push(
                std::fs::read_to_string(paths.dictionaries_dir().join(DICTIONARIES_README))
                    .unwrap(),
            );
        }
        assert_ne!(texts[0], texts[1]);
        assert!(!texts[0].chars().any(|c| ('а'..='я').contains(&c)));
        assert!(texts[1].chars().any(|c| ('а'..='я').contains(&c)));
    }

    #[test]
    fn an_existing_dictionaries_directory_is_left_alone() {
        // A portable install arrives with the directory already full; writing
        // into it would drop a file next to dictionaries that are not ours.
        let dir = tempfile::tempdir().unwrap();
        let paths = fresh_root(&dir);
        std::fs::create_dir_all(paths.dictionaries_dir()).unwrap();
        paths
            .ensure_dirs(crate::shared::i18n::locale(Lang::En))
            .unwrap();
        assert!(!paths.dictionaries_dir().join(DICTIONARIES_README).exists());
    }

    #[test]
    fn a_deleted_invitation_stays_deleted() {
        // After the first launch the file is the user's: the directory exists,
        // so no later start writes into it again.
        let dir = tempfile::tempdir().unwrap();
        let paths = fresh_root(&dir);
        let loc = crate::shared::i18n::locale(Lang::En);
        paths.ensure_dirs(loc).unwrap();
        let readme = paths.dictionaries_dir().join(DICTIONARIES_README);
        std::fs::remove_file(&readme).unwrap();

        paths.ensure_dirs(loc).unwrap();
        assert!(!readme.exists());
    }
}
