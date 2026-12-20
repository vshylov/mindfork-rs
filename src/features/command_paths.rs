//! The paths on the disk a command takes — `/file attach`, `/rag add`, the folder a `save`
//! writes into — as the list over the input box has them
//! (docs/research/command-completion.md §3.12, spec §11.5): which folder is being typed,
//! and what there is in it for the command. Which of that fits what is typed is
//! [`super::command_completion`]'s.
//!
//! What asks is named by [`PathFor`], so that the answer goes back to it: a command's row,
//! or a setting that holds a path, under its editor on the settings screen
//! (docs/research/settings-path-completion.md §3.2–§3.3). A setting is read at every start,
//! from whatever folder that start was made in, so it is offered no relative path: where
//! nothing is typed it gets [`places`] in the place of the folder the application was
//! started in.
//!
//! One folder is read at a time and off the interface's thread ([`read`] may wait for a
//! network drive), and nothing that names a server is read at all before the person has
//! run the line ([`split`]).

use std::cmp::Reverse;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{self, MAIN_SEPARATOR, Path};
use std::sync::Arc;

use crate::entities::attachment::format_bytes;
use crate::shared::gguf;
use crate::shared::i18n::Locale;
use crate::shared::paths::typed_path;

use super::command_catalog::Row;
use super::command_values::{Value, shown};
use super::export_command;
use super::file_command::{self, FileCommand};
use super::file_view::whole_path;
use super::image_command::{self, ImageCommand};
use super::image_prepare::has_image_extension;
use super::project_command::{self, ProjectCommand};
use super::rag_command::{self, RagCommand};
use super::rag_ingest;

/// The most entries read from one folder. A name past them is typed by hand.
const ENTRIES_MAX: usize = 10_000;

/// What a command does with the path, and so what is listed for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathUse {
    /// Takes any file.
    File,
    /// Takes a picture, judged by its bytes: the list goes by the extension.
    Picture,
    /// Takes a document, judged by its extension, or a folder of them.
    Document,
    /// Takes a folder.
    Folder,
    /// Writes a new file: into a folder, or under a name that nothing has yet.
    Into,
    /// A setting's model weights or projector: a GGUF file, a split one by its first part.
    Gguf,
    /// A setting's program to start: `llama-server`, an interpreter, an MCP server.
    Program,
    /// A setting's config of another client, the MCP import: a JSON file.
    Config,
}

impl PathUse {
    /// What the command of `row` does with a path, when it takes one.
    pub fn of(row: &Row) -> Option<Self> {
        Some(match row.line {
            "/file attach" => Self::File,
            "/image attach" => Self::Picture,
            "/rag add" => Self::Document,
            "/project attach" => Self::Folder,
            "/file save" | "/story save" | "/export" | "/export md" | "/export json" => Self::Into,
            _ => return None,
        })
    }

    /// Whether a folder is what the command wants, and not only the way to a file.
    pub fn takes_folders(self) -> bool {
        matches!(self, Self::Document | Self::Folder | Self::Into)
    }

    /// Whether the file `name`, which is `meta`, is listed.
    fn lists(self, name: &str, meta: &Metadata) -> bool {
        let path = Path::new(name);
        match self {
            Self::File => true,
            Self::Picture => has_image_extension(path),
            Self::Document => rag_ingest::is_supported(path),
            Self::Folder | Self::Into => false,
            Self::Gguf => is_first_gguf(name),
            Self::Program => is_program(name, meta),
            Self::Config => has_extension(name, "json"),
        }
    }

    /// Whether a file the list does not know may be taken all the same, typed to its end:
    /// the command or the setting does not go by its name.
    fn takes_unlisted(self) -> bool {
        matches!(
            self,
            Self::Picture | Self::Gguf | Self::Program | Self::Config
        )
    }
}

fn has_extension(name: &str, extension: &str) -> bool {
    let ext = Path::new(name).extension().and_then(OsStr::to_str);
    ext.is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
}

/// A GGUF that `llama-server` is given: a split model's first part, or one of a single file
/// (`shared::gguf`). The other parts are refused by llama.cpp.
fn is_first_gguf(name: &str) -> bool {
    if !has_extension(name, "gguf") {
        return false;
    }
    gguf::parse_shard(name).is_none_or(|shard| shard.index == 1)
}

/// Whether a name is a projector's, by llama.cpp's convention: `mmproj-<model>.gguf`. A
/// convention and not a rule, so it marks the row and hides nothing.
fn is_projector(name: &str) -> bool {
    name.to_lowercase().contains("mmproj")
}

/// A program, by what the system starts: on Windows an extension of `PATHEXT`.
#[cfg(windows)]
fn is_program(name: &str, _: &Metadata) -> bool {
    let exts = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
    let ext = Path::new(name).extension().and_then(OsStr::to_str);
    ext.is_some_and(|ext| {
        exts.split(';')
            .filter_map(|e| e.strip_prefix('.'))
            .any(|e| e.eq_ignore_ascii_case(ext))
    })
}

/// A program, by what the system starts: elsewhere the executable bit, less the shared
/// libraries, which carry it too (all 26 in llama.cpp's own `build/bin`).
#[cfg(not(windows))]
fn is_program(name: &str, meta: &Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0 && !is_shared_library(name)
}

/// `libggml.so`, `libggml.so.1.3.0`, `libggml.dylib`.
#[cfg_attr(windows, allow(dead_code))] // the Windows `is_program` goes by `PATHEXT`
fn is_shared_library(name: &str) -> bool {
    let versioned = name
        .rsplit_once(".so.")
        .is_some_and(|(_, v)| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.'));
    name.ends_with(".so") || name.ends_with(".dylib") || versioned
}

/// What a folder is read for: what is listed from it, and whose the answer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathFor {
    /// The path a command takes, its catalogue row.
    Command(&'static Row),
    /// The path a setting holds, by what is done with it.
    Field(PathUse),
}

impl PathFor {
    /// What is done with the path, and so what is listed for it. `None` — nothing: the row
    /// takes no path.
    pub fn used(self) -> Option<PathUse> {
        match self {
            Self::Command(row) => PathUse::of(row),
            Self::Field(used) => Some(used),
        }
    }

    /// Whether `path`, typed where the path goes, is given as it stands: asked of the
    /// command's own parser, which takes the quotes off and reads `-r` as a flag. A setting
    /// is saved trimmed, and without the quotes it was pasted in.
    fn is_given(self, path: &str, loc: &Locale) -> bool {
        match self {
            Self::Command(row) => command_is_given(row, path, loc),
            Self::Field(_) => path.trim() == path && !path.ends_with(QUOTES),
        }
    }
}

/// The quotes a path is pasted in.
const QUOTES: [char; 2] = ['"', '\''];

/// Whether the command of `row`, with `path` typed after it, is given that path.
fn command_is_given(row: &Row, path: &str, loc: &Locale) -> bool {
    let line = format!("{} {path}", row.line);
    let read = match row.line {
        "/file attach" => match file_command::parse(&line, loc) {
            Some(Ok(FileCommand::Attach { path })) => Some(path),
            _ => None,
        },
        "/image attach" => match image_command::parse(&line, loc) {
            Some(Ok(ImageCommand::Attach { path })) => Some(path),
            _ => None,
        },
        "/project attach" => match project_command::parse(&line, loc) {
            Some(Ok(ProjectCommand::Attach { path })) => Some(path),
            _ => None,
        },
        "/rag add" => match rag_command::parse(&line, loc) {
            Some(Ok(RagCommand::Add { path, .. })) => Some(path),
            _ => None,
        },
        "/export" | "/export md" | "/export json" => match export_command::parse(&line, loc) {
            Some(Ok(said)) => said.path,
            _ => None,
        },
        // After the name of what is saved.
        _ => whole_path(path),
    };
    read.as_deref() == Some(path)
}

/// `typed` as the folder it is in, with its separator, and the beginning of a name there.
/// `None` — nothing is to be read for it:
///
/// - an address, which `/image attach` takes in the place of a path;
/// - on Windows, a path that starts with two separators: it names a server, and asking one
///   for a folder signs the person in to it, which typing or pasting a line must not do;
/// - on Windows, a path from the folder a drive happens to be in (`d:notes`).
pub fn split(used: PathUse, typed: &str) -> Option<(&str, &str)> {
    let says = |scheme: &str| {
        let head = typed.get(..scheme.len());
        head.is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    };
    let address = used == PathUse::Picture && (says("http:") || says("https:"));
    if address || (cfg!(windows) && (names_a_server(typed) || is_from_a_drive(typed))) {
        return None;
    }
    let name = typed.rfind(path::is_separator).map_or(0, |at| at + 1);
    Some(typed.split_at(name))
}

fn names_a_server(typed: &str) -> bool {
    typed
        .chars()
        .take_while(|c| matches!(c, '/' | '\\'))
        .count()
        > 1
}

fn is_from_a_drive(typed: &str) -> bool {
    let mut chars = typed.chars();
    let drive = chars.next().is_some_and(|c| c.is_ascii_alphabetic()) && chars.next() == Some(':');
    drive && chars.next().is_some_and(|c| !matches!(c, '/' | '\\'))
}

/// Whether `typed` is the name of `entry` to the file system: in any case where it opens
/// the same file in any, and in its own where it would open none.
pub fn is_named(entry: &str, typed: &str) -> bool {
    if cfg!(any(windows, target_os = "macos")) {
        entry.to_lowercase() == typed.to_lowercase()
    } else {
        entry == typed
    }
}

/// What a folder has for a command.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Folder {
    /// The folders, then the files.
    pub values: Vec<Arc<Value>>,
    /// What is shown only once its beginning is typed: the hidden entries, the folder
    /// above, the home folder and the drives.
    pub hidden: Vec<Arc<Value>>,
    /// The files that are not listed and may be taken all the same.
    pub unlisted: Vec<String>,
}

/// Why a folder has nothing to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closed {
    Missing,
    Unreadable,
}

impl Closed {
    /// What the list says of it (a `ui.*` key).
    pub fn why(self) -> &'static str {
        match self {
            Self::Missing => "ui.complete.no_folder",
            Self::Unreadable => "ui.complete.folder_closed",
        }
    }
}

/// A folder as it was read.
pub type Found = Result<Folder, Closed>;

/// What is known of a folder now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Look {
    Reading,
    Read(Arc<Found>),
}

/// Reads `folder`, as [`split`] has it, for what `asker` is. Blocking, and for as long as
/// the drive takes.
pub fn read(asker: PathFor, folder: &str, loc: &Locale) -> Found {
    read_at_most(ENTRIES_MAX, asker, folder, loc)
}

fn read_at_most(most: usize, asker: PathFor, folder: &str, loc: &Locale) -> Found {
    let Some(used) = asker.used() else {
        return Err(Closed::Missing);
    };
    if matches!(asker, PathFor::Field(_)) && folder.is_empty() {
        return Ok(places(used, loc));
    }
    let here = if folder.is_empty() { "." } else { folder };
    let entries = fs::read_dir(typed_path(here)).map_err(|err| match err.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory | ErrorKind::InvalidFilename => {
            Closed::Missing
        }
        _ => Closed::Unreadable,
    })?;
    let place = Place {
        asker,
        used,
        folder,
        separator: folder.chars().next_back().unwrap_or(MAIN_SEPARATOR),
        loc,
    };
    let mut listed = Vec::new();
    let mut found = Folder::default();
    let mut parts = Parts::default();
    for entry in entries.take(most).flatten() {
        if used == PathUse::Gguf {
            parts.count(&entry);
        }
        match place.entry(&entry) {
            Some(Entry::Listed(value, order)) => listed.push((order, value)),
            Some(Entry::Unlisted(name)) => found.unlisted.push(name),
            None => {}
        }
    }
    if used == PathUse::Gguf {
        for (_, value) in &mut listed {
            if let Some(detail) = parts.detail(&value.written, loc) {
                Arc::make_mut(value).detail = detail;
            }
        }
    }
    listed.sort_by(|(a, _), (b, _)| a.cmp(b));
    for (order, value) in listed {
        let list = if order.hidden {
            &mut found.hidden
        } else {
            &mut found.values
        };
        list.push(value);
    }
    found.hidden.extend(place.ways_out());
    Ok(found)
}

#[cfg(windows)]
fn has_the_hidden_mark(meta: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0
}

#[cfg(not(windows))]
fn has_the_hidden_mark(_: &Metadata) -> bool {
    false
}

/// An entry of a folder, to the command the folder is read for.
enum Entry {
    Listed(Arc<Value>, Order),
    /// Not one the list knows for the command's, though the command may take it.
    Unlisted(String),
}

/// Where an entry stands in the list, by its fields in turn.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Order {
    hidden: bool,
    folders_first: Reverse<bool>,
    name: String,
}

/// The folder being read and what it is read for.
struct Place<'a> {
    asker: PathFor,
    used: PathUse,
    folder: &'a str,
    /// The one typed, or the system's.
    separator: char,
    loc: &'a Locale,
}

impl Place<'_> {
    /// What `entry` is. `None` — nothing for this command, or nothing that can be typed.
    fn entry(&self, entry: &fs::DirEntry) -> Option<Entry> {
        let name = entry.file_name();
        let name = name.to_str()?;
        let own = entry.metadata().ok()?;
        let hidden = name.starts_with('.') || has_the_hidden_mark(&own);
        // A link is what it leads to.
        let meta = if own.is_symlink() {
            fs::metadata(entry.path()).ok()?
        } else {
            own
        };
        // Neither a file nor a folder: reading a pipe would not end.
        if !meta.is_dir() && !meta.is_file() {
            return None;
        }
        if meta.is_file() && !self.used.lists(name, &meta) {
            let may_be_one = self.used.takes_unlisted();
            return may_be_one.then(|| Entry::Unlisted(name.to_string()));
        }
        let order = Order {
            hidden,
            folders_first: Reverse(meta.is_dir()),
            name: name.to_lowercase(),
        };
        Some(Entry::Listed(self.value(name, &meta)?, order))
    }

    /// The row of an entry. `None` — the command would be given another path for it.
    fn value(&self, name: &str, meta: &Metadata) -> Option<Arc<Value>> {
        if meta.is_dir() {
            return self.folder(name, name, self.used.takes_folders());
        }
        let size = format_bytes(usize::try_from(meta.len()).unwrap_or(usize::MAX));
        let detail = if self.used == PathUse::Gguf && is_projector(name) {
            self.loc.tf("ui.complete.projector", &[("size", &size)])
        } else {
            size
        };
        self.row_of(name, name.to_string(), true, detail)
    }

    /// A folder, written with its separator so that what is in it comes next. `whole` —
    /// its name typed without one is the command's path already.
    fn folder(&self, name: &str, written: &str, whole: bool) -> Option<Arc<Value>> {
        let written = format!("{written}{}", self.separator);
        self.row_of(name, written, whole, String::new())
    }

    fn row_of(
        &self,
        name: &str,
        written: String,
        whole: bool,
        detail: String,
    ) -> Option<Arc<Value>> {
        let path = format!("{}{written}", self.folder);
        let given = !path.contains(char::is_control) && self.asker.is_given(&path, self.loc);
        given.then(|| Arc::new(Value::path(name, shown(&written), path, whole, detail)))
    }

    /// The ways to another place: the folder above, and where nothing is typed yet the home
    /// folder and the drives.
    fn ways_out(&self) -> Vec<Arc<Value>> {
        let whole = self.used.takes_folders();
        let mut ways = vec![self.folder("..", "..", whole)];
        if self.folder.is_empty() {
            ways.push(self.folder("~", "~", whole));
            // A drive's letter alone is the folder the drive happens to be in.
            let drives = drives().into_iter().map(|drive| format!("{drive}:"));
            ways.extend(drives.map(|drive| self.folder(&drive, &drive, false)));
        }
        ways.into_iter().flatten().collect()
    }
}

/// The parts of the split models in a folder, by the path of each model's first part: how
/// many are there, and their size together.
#[derive(Default)]
struct Parts(HashMap<String, (u32, u64)>);

impl Parts {
    fn count(&mut self, entry: &fs::DirEntry) {
        let name = entry.file_name();
        let Some(shard) = name.to_str().and_then(gguf::parse_shard) else {
            return;
        };
        let size = fs::metadata(entry.path()).map_or(0, |meta| meta.len());
        let (count, sum) = self.0.entry(shard.first()).or_default();
        *count += 1;
        *sum += size;
    }

    /// What the row of a split model's first part says: its parts, and how much they are
    /// together; how many are missing, which the launch would refuse. `None` — one file.
    fn detail(&self, written: &str, loc: &Locale) -> Option<String> {
        let name = written.rsplit(path::is_separator).next()?;
        let shard = gguf::parse_shard(name)?;
        let (count, sum) = self.0.get(&shard.first())?;
        let size = format_bytes(usize::try_from(*sum).unwrap_or(usize::MAX));
        let total = shard.total.to_string();
        Some(if *count < shard.total {
            let count = count.to_string();
            let args = [
                ("count", count.as_str()),
                ("total", &total),
                ("size", &size),
            ];
            loc.tf("ui.complete.gguf_parts_missing", &args)
        } else {
            loc.tf(
                "ui.complete.gguf_parts",
                &[("total", &total), ("size", &size)],
            )
        })
    }
}

/// Where a setting's path may start when nothing is typed: the folder another client keeps
/// its config in (for the MCP import, where there is one), the home folder, and the drives
/// or the root. Never the folder the application was started in, which a setting would be
/// read from at the next start whatever folder that is
/// (docs/research/settings-path-completion.md §3.3). Blocking: the config folder is asked
/// whether it is there.
pub fn places(used: PathUse, loc: &Locale) -> Folder {
    let whole = used.takes_folders();
    let place = |name: &str, written: String, detail: &str| {
        let label = shown(&written);
        Arc::new(Value::path(
            name,
            label,
            written,
            whole,
            loc.t(detail).into(),
        ))
    };
    let mut values = Vec::new();
    let dirs = directories::BaseDirs::new();
    if used == PathUse::Config
        && let Some(dirs) = &dirs
    {
        let config = dirs.config_dir().join("Claude");
        if config.is_dir() {
            let written = under_home(&config, dirs.home_dir());
            values.push(place(&written, written.clone(), "ui.complete.place_claude"));
        }
    }
    values.push(place(
        "~",
        format!("~{MAIN_SEPARATOR}"),
        "ui.complete.place_home",
    ));
    let drives = drives();
    if drives.is_empty() {
        values.push(place("/", "/".into(), "ui.complete.place_root"));
    }
    for drive in drives {
        let name = format!("{drive}:");
        values.push(place(
            &name,
            format!("{name}{MAIN_SEPARATOR}"),
            "ui.complete.place_drive",
        ));
    }
    Folder {
        values,
        ..Folder::default()
    }
}

/// `path` as a folder to write, with `~` for the home folder it is in and a separator after
/// it.
fn under_home(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(inside) => format!("~{MAIN_SEPARATOR}{}{MAIN_SEPARATOR}", inside.display()),
        Err(_) => format!("{}{MAIN_SEPARATOR}", path.display()),
    }
}

/// The letters of the drives there are.
#[cfg(windows)]
fn drives() -> Vec<char> {
    // SAFETY: takes nothing and returns a mask of the letters in use.
    let mask = unsafe { windows_sys::Win32::Storage::FileSystem::GetLogicalDrives() };
    ('A'..='Z')
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, letter)| letter)
        .collect()
}

#[cfg(not(windows))]
fn drives() -> Vec<char> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::command_catalog as catalog;
    use crate::shared::i18n::{Lang, locale};

    fn row(line: &str) -> &'static Row {
        catalog::find(line).unwrap_or_else(|| panic!("no {line:?}"))
    }

    fn command(line: &str) -> PathFor {
        PathFor::Command(row(line))
    }

    /// A folder with one of everything, and its path with a separator after it.
    fn tree() -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["docs", "Archive", ".git", "end'"] {
            fs::create_dir(dir.path().join(folder)).unwrap();
        }
        for file in [
            "report.pdf",
            "Notes.md",
            "two  spaces.md",
            "a -r b.md",
            "quote'",
            "photo.PNG",
            "photo",
            "main.rs",
            ".env",
        ] {
            fs::write(dir.path().join(file), "12345").unwrap();
        }
        let path = format!("{}{MAIN_SEPARATOR}", dir.path().display());
        (dir, path)
    }

    fn labels(values: &[Arc<Value>]) -> Vec<String> {
        let label = |v: &Arc<Value>| v.label.replace(MAIN_SEPARATOR, "/");
        values.iter().map(label).collect()
    }

    fn listed(line: &str, folder: &str) -> Vec<String> {
        labels(
            &read(command(line), folder, locale(Lang::En))
                .unwrap()
                .values,
        )
    }

    /// Each command is shown what it takes, folders first, and nothing that its parser
    /// would hand on as another path.
    #[test]
    fn a_folder_is_listed_by_what_the_command_takes() {
        let (_dir, path) = tree();
        let folders = ["Archive/", "docs/", "end'/"];
        let with = |files: &[&str]| -> Vec<String> {
            folders.iter().chain(files).map(|s| s.to_string()).collect()
        };
        assert_eq!(
            listed("/file attach", &path),
            with(&[
                "a -r b.md",
                "main.rs",
                "Notes.md",
                "photo",
                "photo.PNG",
                "report.pdf",
                "two  spaces.md"
            ])
        );
        assert_eq!(listed("/image attach", &path), with(&["photo.PNG"]));
        assert_eq!(
            listed("/rag add", &path),
            with(&["Notes.md", "report.pdf", "two  spaces.md"])
        );
        for line in [
            "/project attach",
            "/file save",
            "/story save",
            "/export",
            "/export md",
        ] {
            assert_eq!(listed(line, &path), folders, "{line}");
        }
    }

    /// What is written is the folder as typed and the name, and the command's parser hands
    /// that very path on.
    #[test]
    fn what_is_written_is_the_path_the_command_is_given() {
        let (_dir, path) = tree();
        // Both separators are the person's on Windows.
        let slashed = path.replace('\\', "/");
        for typed in [&path, &slashed] {
            let found = read(command("/file attach"), typed, locale(Lang::En)).unwrap();
            for value in found.values.iter().chain(&found.hidden) {
                assert!(value.written.starts_with(typed.as_str()), "{value:?}");
                let line = format!("/file attach {}", value.written);
                assert_eq!(
                    file_command::parse(&line, locale(Lang::En)),
                    Some(Ok(FileCommand::Attach {
                        path: value.written.clone()
                    }))
                );
                assert!(typed_path(&value.written).exists(), "{value:?}");
            }
            let separator = typed.chars().next_back().unwrap();
            assert!(found.values[0].written.ends_with(separator));
            assert_eq!(found.values[0].detail, "");
            assert_eq!(found.values[3].detail, "5 B");
        }
    }

    /// What is out of sight until it is asked for, and the pictures without an extension,
    /// which the command may take though the list does not know them.
    #[test]
    fn hidden_entries_and_unknown_pictures_are_kept_apart() {
        let (_dir, path) = tree();
        let found = read(command("/image attach"), &path, locale(Lang::En)).unwrap();
        assert_eq!(labels(&found.hidden), [".git/", "../"]);
        assert!(found.unlisted.contains(&"photo".to_string()), "{found:?}");
        let found = read(command("/file attach"), &path, locale(Lang::En)).unwrap();
        assert_eq!(labels(&found.hidden), [".git/", ".env", "../"]);
        assert!(found.unlisted.is_empty(), "{found:?}");
    }

    /// Nothing typed is the folder the commands read a relative path from, and from there
    /// lead the ways to the others.
    #[test]
    fn nothing_typed_is_the_folder_the_application_was_started_in() {
        let found = read(command("/file attach"), "", locale(Lang::En)).unwrap();
        // The tests are run in the repository.
        assert!(labels(&found.values).contains(&"Cargo.toml".to_string()));
        let hidden = labels(&found.hidden);
        assert!(hidden.contains(&"../".into()) && hidden.contains(&"~/".into()));
        assert_eq!(hidden.iter().any(|l| l.ends_with(":/")), cfg!(windows));
        let home = read(command("/file attach"), "~/", locale(Lang::En)).unwrap();
        let above = |v: &Arc<Value>| v.written == "~/../";
        assert!(home.hidden.iter().any(above), "{:?}", home.hidden);
    }

    #[test]
    fn a_folder_that_cannot_be_shown_says_why() {
        let (_dir, path) = tree();
        for missing in ["nowhere/", "report.pdf/"] {
            let found = read(
                command("/file attach"),
                &format!("{path}{missing}"),
                locale(Lang::En),
            );
            assert_eq!(found, Err(Closed::Missing), "{missing}");
        }
        for closed in [Closed::Missing, Closed::Unreadable] {
            for lang in [Lang::En, Lang::Ru] {
                assert_ne!(locale(lang).t(closed.why()), closed.why());
            }
        }
    }

    /// A folder with more entries than are read is read to the limit and no further.
    #[test]
    fn a_folder_is_read_to_its_limit() {
        let (_dir, path) = tree();
        let read = |most| read_at_most(most, command("/file attach"), &path, locale(Lang::En));
        let count = |found: Found| {
            let found = found.unwrap();
            let above = 1;
            found.values.len() + found.hidden.len() - above
        };
        assert!(count(read(4)) <= 4, "in whatever order the system has them");
        // All but the one that the command would read without its quote.
        assert_eq!(count(read(ENTRIES_MAX)), 12);
    }

    #[test]
    fn a_path_is_split_at_its_last_separator() {
        for (typed, folder, name) in [
            ("", "", ""),
            ("rep", "", "rep"),
            ("docs/", "docs/", ""),
            ("/a b/c d", "/a b/", "c d"),
            ("~/x", "~/", "x"),
            ("..", "", ".."),
        ] {
            assert_eq!(
                split(PathUse::File, typed),
                Some((folder, name)),
                "{typed:?}"
            );
        }
        // Only `/image attach` takes an address.
        assert_eq!(split(PathUse::Picture, "HTTPS://example.org/a.png"), None);
        assert_eq!(split(PathUse::Picture, "http"), Some(("", "http")));
        assert!(split(PathUse::File, "https://example.org/a.png").is_some());
    }

    /// A name in another case opens the file on two of the systems and nothing on the third.
    #[test]
    fn a_name_is_the_systems() {
        let folds = cfg!(any(windows, target_os = "macos"));
        assert!(is_named("Docs", "Docs"));
        assert_eq!(is_named("Docs", "docs"), folds);
        assert!(!is_named("Docs", "Doc"));
    }

    #[cfg(windows)]
    #[test]
    fn a_server_is_not_asked_and_a_drive_is_entered_from_its_root() {
        for server in [r"\\", r"\\host\share\a", "//host/share/a", r"\\?\C:\x"] {
            assert_eq!(split(PathUse::File, server), None, "{server}");
        }
        assert_eq!(split(PathUse::File, "d:notes"), None);
        assert_eq!(split(PathUse::File, "d:"), Some(("", "d:")));
        assert_eq!(split(PathUse::File, r"d:\n"), Some((r"d:\", "n")));
        assert_eq!(split(PathUse::File, r"\n"), Some((r"\", "n")));
    }

    #[cfg(windows)]
    #[test]
    fn the_hidden_mark_of_windows_hides_too() {
        use std::os::windows::fs::OpenOptionsExt;
        let (dir, path) = tree();
        let marked = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .attributes(0x2)
            .open(dir.path().join("desktop.ini"));
        drop(marked.unwrap());
        let found = read(command("/file attach"), &path, locale(Lang::En)).unwrap();
        assert!(!labels(&found.values).contains(&"desktop.ini".into()));
        assert!(labels(&found.hidden).contains(&"desktop.ini".into()));
    }

    /// A link to a folder is a folder, one to nothing is not shown, and neither is a thing
    /// that is neither a file nor a folder.
    #[cfg(unix)]
    #[test]
    fn a_link_is_what_it_leads_to() {
        use std::os::unix::fs::symlink;
        let (dir, path) = tree();
        symlink(dir.path().join("docs"), dir.path().join("link")).unwrap();
        symlink(dir.path().join("gone"), dir.path().join("dangling")).unwrap();
        let _socket = std::os::unix::net::UnixListener::bind(dir.path().join("socket")).unwrap();
        let shown = listed("/file attach", &path);
        assert!(shown.contains(&"link/".to_string()), "{shown:?}");
        for name in ["dangling", "socket"] {
            assert!(!shown.iter().any(|l| l.starts_with(name)), "{shown:?}");
        }
    }

    /// The uses name rows the catalogue has, each of which takes free text.
    #[test]
    fn every_use_is_a_row_of_the_catalogue() {
        let rows: Vec<&Row> = catalog::list_rows()
            .filter(|row| PathUse::of(row).is_some())
            .collect();
        assert_eq!(rows.len(), 9, "{rows:?}");
        for row in rows {
            assert!(
                matches!(row.tail, catalog::Tail::Text { .. }),
                "{}",
                row.line
            );
        }
    }

    /// A setting's folder, with something for each of the settings that hold a path.
    fn setting_tree() -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        let file = |name: &str, bytes: usize, program: bool| {
            let at = dir.path().join(name);
            fs::write(&at, vec![0u8; bytes]).unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = if program { 0o755 } else { 0o644 };
                fs::set_permissions(&at, fs::Permissions::from_mode(mode)).unwrap();
            }
            #[cfg(not(unix))]
            let _ = program;
        };
        for (name, bytes) in [
            ("big-00001-of-00003.gguf", 10),
            ("big-00002-of-00003.gguf", 20),
            ("big-00003-of-00003.gguf", 30),
            ("half-00001-of-00002.gguf", 5),
            ("gemma.GGUF", 7),
            ("mmproj-gemma-f16.gguf", 3),
            ("readme.txt", 1),
            ("claude_desktop_config.json", 2),
        ] {
            file(name, bytes, false);
        }
        file("llama-server", 4, true);
        file("llama-server.exe", 4, false);
        for library in ["libggml.so", "libggml-base.so.0.9.1", "libmtmd.dylib"] {
            file(library, 4, true);
        }
        let path = format!("{}{MAIN_SEPARATOR}", dir.path().display());
        (dir, path)
    }

    fn of_setting(used: PathUse, folder: &str) -> Folder {
        read(PathFor::Field(used), folder, locale(Lang::En)).unwrap()
    }

    /// A model's field lists the models llama.cpp is pointed at — a split one by its first
    /// part, with the parts there are — and a projector says it is one.
    #[test]
    fn a_models_field_lists_the_first_parts() {
        let (_dir, path) = setting_tree();
        let found = of_setting(PathUse::Gguf, &path);
        assert_eq!(
            labels(&found.values),
            [
                "sub/",
                "big-00001-of-00003.gguf",
                "gemma.GGUF",
                "half-00001-of-00002.gguf",
                "mmproj-gemma-f16.gguf"
            ]
        );
        let details: Vec<&str> = found.values.iter().map(|v| v.detail.as_str()).collect();
        assert_eq!(
            details,
            [
                "",
                "3 parts · 60 B",
                "7 B",
                "1 of 2 parts · 5 B",
                "projector · 3 B"
            ]
        );
        // The other parts may be typed all the same: llama.cpp refuses them, the field does
        // not.
        assert!(
            found
                .unlisted
                .contains(&"big-00002-of-00003.gguf".to_string())
        );
        assert_eq!(labels(&found.hidden), ["../"]);
    }

    /// A program's field lists what the system starts, and not the libraries beside it.
    #[test]
    fn a_programs_field_lists_the_programs() {
        let (_dir, path) = setting_tree();
        let program = if cfg!(windows) {
            "llama-server.exe"
        } else {
            "llama-server"
        };
        assert_eq!(
            labels(&of_setting(PathUse::Program, &path).values),
            ["sub/", program]
        );
        let config = of_setting(PathUse::Config, &path);
        assert_eq!(
            labels(&config.values),
            ["sub/", "claude_desktop_config.json"]
        );
    }

    #[test]
    fn a_shared_library_is_known_by_its_name() {
        for (name, library) in [
            ("libggml.so", true),
            ("libggml-base.so.0", true),
            ("libggml-base.so.0.9.1", true),
            ("libmtmd.dylib", true),
            ("llama-server", false),
            ("libfoo.so.", false),
            ("readme.so.txt", false),
            ("so", false),
        ] {
            assert_eq!(is_shared_library(name), library, "{name}");
        }
    }

    /// An empty field starts from the places, never from the folder the application was
    /// started in; a setting is given a path as it is saved, trimmed and unquoted.
    #[test]
    fn an_empty_field_starts_from_the_places() {
        let found = of_setting(PathUse::Gguf, "");
        let written: Vec<&str> = found.values.iter().map(|v| v.written.as_str()).collect();
        assert!(
            written.contains(&format!("~{MAIN_SEPARATOR}").as_str()),
            "{written:?}"
        );
        assert_eq!(written.contains(&"/"), !cfg!(windows), "{written:?}");
        assert!(!labels(&found.values).contains(&"Cargo.toml".to_string()));
        assert!(found.hidden.is_empty() && found.unlisted.is_empty());
        let field = PathFor::Field(PathUse::Gguf);
        let loc = locale(Lang::En);
        assert!(field.is_given("/m/a b.gguf", loc));
        for not in [" /m/a.gguf", "/m/a.gguf ", "/m/a'", "/m/a\""] {
            assert!(!field.is_given(not, loc), "{not:?}");
        }
    }

    #[test]
    fn a_folder_in_the_home_folder_is_written_from_it() {
        let home = Path::new("home");
        let s = MAIN_SEPARATOR;
        let claude = home.join(".config").join("Claude");
        assert_eq!(
            under_home(&claude, home),
            format!("~{s}.config{s}Claude{s}")
        );
        assert_eq!(
            under_home(Path::new("elsewhere"), home),
            format!("elsewhere{s}")
        );
    }
}
