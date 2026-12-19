//! The paths on the disk a command takes — `/file attach`, `/rag add`, the folder a `save`
//! writes into — as the list over the input box has them
//! (docs/research/command-completion.md §3.12, spec §11.5): which folder is being typed,
//! and what there is in it for the command. Which of that fits what is typed is
//! [`super::command_completion`]'s.
//!
//! What asks is named by [`PathFor`], so that the answer goes back to it: a command's row
//! today, and a setting that holds a path once the settings screen has the list too
//! (docs/research/settings-path-completion.md §3.11).
//!
//! One folder is read at a time and off the interface's thread ([`read`] may wait for a
//! network drive), and nothing that names a server is read at all before the person has
//! run the line ([`split`]).

use std::cmp::Reverse;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{self, MAIN_SEPARATOR, Path};
use std::sync::Arc;

use crate::entities::attachment::format_bytes;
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

    /// Whether a file called so is listed.
    fn lists(self, name: &Path) -> bool {
        match self {
            Self::File => true,
            Self::Picture => has_image_extension(name),
            Self::Document => rag_ingest::is_supported(name),
            Self::Folder | Self::Into => false,
        }
    }
}

/// What a folder is read for: what is listed from it, and whose the answer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathFor {
    /// The path a command takes, its catalogue row.
    Command(&'static Row),
}

impl PathFor {
    /// What is done with the path, and so what is listed for it. `None` — nothing: the row
    /// takes no path.
    pub fn used(self) -> Option<PathUse> {
        match self {
            Self::Command(row) => PathUse::of(row),
        }
    }

    /// Whether `path`, typed where the path goes, is given as it stands: asked of the
    /// command's own parser, which takes the quotes off and reads `-r` as a flag.
    fn is_given(self, path: &str, loc: &Locale) -> bool {
        match self {
            Self::Command(row) => command_is_given(row, path, loc),
        }
    }
}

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
    for entry in entries.take(most).flatten() {
        match place.entry(&entry) {
            Some(Entry::Listed(value, order)) => listed.push((order, value)),
            Some(Entry::Unlisted(name)) => found.unlisted.push(name),
            None => {}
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
        if meta.is_file() && !self.used.lists(Path::new(name)) {
            let may_be_one = self.used == PathUse::Picture;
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
        let size = usize::try_from(meta.len()).unwrap_or(usize::MAX);
        self.row_of(name, name.to_string(), true, format_bytes(size))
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
}
