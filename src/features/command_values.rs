//! The values a command takes that the application has: the chat's files for `/file view`,
//! the profiles for `/new`, the messages for `/fork` (docs/research/command-completion.md
//! §3.11, spec §11.5). What they are, what each is called and what is written for it; which
//! of them fits what is typed is [`super::command_completion`]'s.
//!
//! One rule holds them to the commands: **what is written reaches that thing alone**. A
//! value goes by its name where the command, given the name, finds this one and no other,
//! and by its number where it does not — asked of the command's own resolver when the
//! values are built, not guessed here.
//!
//! The chat screen has some of the things and builds their values itself; the files, the
//! stories and the knowledge base are the orchestrator's, which is asked for a family's at
//! once ([`Asked`]).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use crate::entities::attachment::{Resolved, format_bytes, name_is_shared, resolve_handle};
use crate::entities::message_image::{ImageInfo, short_name};
use crate::entities::rag::RagSourceInfo;
use crate::shared::i18n::Locale;
use crate::shared::keys;

use super::chat_inputs::{self, ChatInput};
use super::command_catalog::Row;
use super::file_view::split_save;
use super::rag_command::{self, RagCommand};
use super::story::whole::Whole;

/// What a command names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Profile,
    Persona,
    /// A picture waiting for the next message.
    Staged,
    /// A message, by its number.
    Message,
    /// A message an edit takes.
    Editable,
    /// A variant of a message, by two numbers.
    Branch,
    /// A sub-agent at work in the background.
    Run,
    File(FileUse),
    Story {
        saved: bool,
    },
    /// A source of the knowledge base, or a folder of them.
    Source,
    /// The format of an export: words alone, with a path beside them or in their place.
    Format,
}

/// What a `/file` command does with the file: not each of them takes every file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileUse {
    View,
    Save,
    Open,
    Remove,
}

impl FileUse {
    const ALL: [Self; 4] = [Self::View, Self::Save, Self::Open, Self::Remove];

    /// Whether the command takes this one. Where only its bytes can say, it does: the
    /// command answers for it.
    fn takes(self, item: &ChatInput) -> bool {
        match self {
            Self::Save => true,
            // A picture stays with the message that carries it.
            Self::Remove => !item.is_image(),
            // An attachment is shown by the text read out of it, whatever its original is.
            Self::View => {
                !item.is_image() && (item.attachment.is_some() || may_be_text(&item.mime))
            }
            // A pasted picture's source is the clipboard, a fetched page's an address.
            Self::Open => item.file.is_some() || Path::new(&item.source).is_absolute(),
        }
    }
}

/// Whether a stored file of this type can hold text. An unknown type can.
fn may_be_text(mime: &str) -> bool {
    mime == "image/svg+xml"
        || !(mime.starts_with("image/")
            || mime.starts_with("application/vnd.openxmlformats")
            || matches!(mime, "application/pdf" | "application/zip"))
}

impl Kind {
    /// What the command of `row` names, when the application knows the things it may name.
    pub fn of(row: &Row) -> Option<Self> {
        Some(match row.line {
            "/new" | "/profile delete" => Self::Profile,
            "/impersonation use" | "/impersonation delete" => Self::Persona,
            "/image remove" => Self::Staged,
            "/fork" => Self::Message,
            "/edit" => Self::Editable,
            "/branch" => Self::Branch,
            "/subagents stop" => Self::Run,
            "/file view" => Self::File(FileUse::View),
            "/file save" => Self::File(FileUse::Save),
            "/file open" => Self::File(FileUse::Open),
            "/file remove" => Self::File(FileUse::Remove),
            "/story view" => Self::Story { saved: false },
            "/story save" => Self::Story { saved: true },
            "/rag remove" => Self::Source,
            "/export" => Self::Format,
            _ => return None,
        })
    }
}

/// What the orchestrator is asked for: the values of every command of one family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Files,
    Stories,
    Sources,
}

impl Asked {
    /// What a line typed as far as its first word will need.
    pub fn of_line(line: &str) -> Option<Self> {
        match line.split_whitespace().next()?.to_lowercase().as_str() {
            "/file" => Some(Self::Files),
            "/story" => Some(Self::Stories),
            "/rag" => Some(Self::Sources),
            _ => None,
        }
    }
}

/// The orchestrator's answer: what each command of the family may name.
pub type Answer = Vec<(Kind, Choices)>;

/// Whether a path may stand beside the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PathBeside {
    #[default]
    No,
    /// After it: `/file save <name> [path]`.
    After,
    /// After it or in its place: `/story save [name] [path]`.
    Instead,
}

/// What a command may name now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choices {
    pub values: Vec<Arc<Value>>,
    /// The command would answer its bare form with *which one*.
    pub needed: bool,
    pub path: PathBeside,
}

impl Choices {
    /// Nothing the application has to name, and a path in the place of it.
    pub fn a_path() -> Self {
        Self {
            path: PathBeside::Instead,
            ..Self::default()
        }
    }

    fn new(values: impl IntoIterator<Item = Value>) -> Self {
        Self {
            values: values.into_iter().map(Arc::new).collect(),
            ..Self::default()
        }
    }

    /// Whether one of the things is called `text`, whole.
    pub fn is_called(&self, text: &str) -> bool {
        self.values.iter().any(|value| value.is_called(text))
    }

    /// The same, for a command that cannot choose among several by itself.
    fn which_one(self) -> Self {
        Self {
            needed: self.values.len() > 1,
            ..self
        }
    }
}

/// One thing a command may name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Value {
    /// What taking it writes.
    pub written: String,
    /// How the list shows it.
    pub label: String,
    /// What the list says of it.
    pub detail: String,
    /// What it is found by.
    pub names: Vec<Name>,
    /// What the list says of it is the person's text, and finds it when no name does: a
    /// message by a word of it.
    pub told: bool,
}

/// One of the things a value is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    /// In lower case, a character for a character of the label's.
    pub letters: Vec<char>,
    /// Where it stands in the label, in characters; `None` — it is not in it.
    pub at: Option<usize>,
    /// Typed to its end, it is this value to the command and no other.
    pub reaches: bool,
}

/// `text` as names and what is typed are compared.
pub fn letters(text: &str) -> Vec<char> {
    text.chars().map(keys::lowercase).collect()
}

impl Name {
    fn new(text: &str, at: Option<usize>, reaches: bool) -> Self {
        Self {
            letters: letters(text),
            at,
            reaches,
        }
    }
}

impl Value {
    /// Whether `text` is one of its names, whole.
    pub fn is_called(&self, text: &str) -> bool {
        let typed = letters(text);
        self.names.iter().any(|name| name.letters == typed)
    }

    /// A thing called by its name alone.
    fn named(name: &str, reaches: bool, detail: String) -> Self {
        Self {
            written: name.to_string(),
            label: shown(name),
            detail,
            names: vec![Name::new(name, Some(0), reaches)],
            told: false,
        }
    }

    /// An entry of a folder: `written` is the path to it, `name` what it is found by.
    /// `whole` — the name typed to its end is what the command takes.
    pub fn path(name: &str, label: String, written: String, whole: bool, detail: String) -> Self {
        Self {
            written,
            label,
            detail,
            names: vec![Name::new(name, Some(0), whole)],
            told: false,
        }
    }

    /// The `number`-th thing of a list, which answers to its name and to its number.
    /// `reaches` — whether the command, given a text, takes this one and no other.
    fn numbered(number: usize, name: &str, detail: String, reaches: impl Fn(&str) -> bool) -> Self {
        let handle = format!("#{number}");
        let at = handle.chars().count() + 1;
        let by_name = reaches(name);
        // A name the command reads as something else when it stands bare: `2 parts.md` is
        // the second file and a path.
        let quoted = format!("\"{name}\"");
        let by_quoted = !by_name && reaches(&quoted);
        let mut names = vec![Name::new(name, Some(at), by_name || by_quoted)];
        if let Some(short) = short_name(name) {
            let before = name.chars().count() - short.chars().count();
            names.push(Name::new(short, Some(at + before), reaches(short)));
        }
        names.push(Name::new(&handle, Some(0), true));
        // A bare number is a name first and a place in the list after that.
        let digits = number.to_string();
        let by_digits = reaches(&digits);
        if by_digits {
            names.push(Name::new(&digits, Some(1), true));
        }
        Self {
            label: format!("{handle} {}", shown(name)),
            written: if by_name {
                name.to_string()
            } else if by_quoted {
                quoted
            } else {
                handle
            },
            detail,
            names,
            told: false,
        }
    }

    /// A thing the command takes by a number alone, found by what it says besides.
    pub fn by_number(written: String, label: String, detail: String) -> Self {
        let at = label.find(&written).map(|i| label[..i].chars().count());
        let mut names = vec![Name::new(&written, at, true)];
        if written != label {
            names.push(Name::new(&label, Some(0), false));
        }
        Self {
            written,
            label,
            detail,
            names,
            told: true,
        }
    }
}

/// A name on one row of the screen.
pub fn shown(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// `text` as the parsers hand an argument on: its words joined with one space.
fn joined(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Things with names alone, each with what to say of it.
pub fn named(items: &[(&str, &str)]) -> Choices {
    Choices::new(items.iter().enumerate().map(|(i, (name, detail))| {
        let alone = !name_is_shared(items, i, |(name, _)| name);
        Value::named(name, alone, (*detail).to_string())
    }))
}

/// Things with numbers alone, in their order.
pub fn counted(values: impl IntoIterator<Item = Value>) -> Choices {
    Choices::new(values)
}

/// Sub-agents at work: a bare `/subagents stop` stops the only one, and asks about several.
pub fn runs(titles: &[String]) -> Choices {
    Choices::new(titles.iter().enumerate().map(|(i, title)| {
        let number = (i + 1).to_string();
        let label = format!("#{number}");
        Value::by_number(number, label, shown(title))
    }))
    .which_one()
}

/// The size of a thing, and where it is from when another one has its name.
fn size_and_source(bytes: usize, source: Option<&str>) -> String {
    match source {
        Some(source) => format!("{} — {}", format_bytes(bytes), shown(source)),
        None => format_bytes(bytes),
    }
}

/// The pictures waiting for the next message, as `/image remove` takes them.
pub fn staged(items: &[ImageInfo]) -> Choices {
    Choices::new(items.iter().enumerate().map(|(i, item)| {
        let source =
            name_is_shared(items, i, |other| other.name.as_str()).then_some(item.source.as_str());
        let detail = size_and_source(item.bytes, source);
        Value::numbered(i + 1, &item.name, detail, |text| {
            resolve_handle(items, &joined(text), ImageInfo::matches) == Resolved::One(i)
        })
    }))
}

/// The chat's files, for every `/file` command that names one.
pub fn files(items: &[ChatInput]) -> Answer {
    let resolve = |text: &str| chat_inputs::resolve(items, text);
    let handled = file_values(items, |text, at| {
        resolve(&joined(text)) == Resolved::One(at)
    });
    let saved = file_values(items, |text, at| saves(text, resolve, at));
    let choices = |used: FileUse| {
        let (values, path) = match used {
            FileUse::Save => (&saved, PathBeside::After),
            _ => (&handled, PathBeside::No),
        };
        let taken = items
            .iter()
            .zip(values)
            .filter(|(item, _)| used.takes(item));
        Choices {
            values: taken.map(|(_, value)| value.clone()).collect(),
            needed: false,
            path,
        }
    };
    FileUse::ALL
        .into_iter()
        .map(|used| (Kind::File(used), choices(used)))
        .collect()
}

/// A value per file. `reaches` — whether the command, given a text, takes the file at a
/// place in the list and no other.
fn file_values(items: &[ChatInput], reaches: impl Fn(&str, usize) -> bool) -> Vec<Arc<Value>> {
    let value = |(i, item): (usize, &ChatInput)| {
        let source =
            name_is_shared(items, i, |other| other.name.as_str()).then_some(item.source.as_str());
        let detail = size_and_source(item.bytes as usize, source);
        Arc::new(Value::numbered(item.handle, &item.name, detail, |text| {
            reaches(text, i)
        }))
    };
    items.iter().enumerate().map(value).collect()
}

/// Whether the line after a `save` names the thing at `at` and no path.
fn saves(line: &str, resolve: impl Fn(&str) -> Resolved, at: usize) -> bool {
    split_save(line, |text| resolve(text) != Resolved::Nothing)
        .is_some_and(|said| said.path.is_none() && resolve(&said.target) == Resolved::One(at))
}

/// The chat's stories, for the commands that name one. `state` — what the list of them
/// says of each.
pub fn stories(stories: &[Whole], state: impl Fn(&Whole) -> String) -> Answer {
    let resolve = |text: &str| resolve_handle(stories, text, Whole::matches);
    [false, true]
        .into_iter()
        .map(|saved| {
            let values = stories.iter().enumerate().map(|(i, story)| {
                Value::numbered(i + 1, story.name(), state(story), |text| {
                    if saved {
                        saves(text, resolve, i)
                    } else {
                        resolve(&joined(text)) == Resolved::One(i)
                    }
                })
            });
            let choices = Choices {
                path: if saved {
                    PathBeside::Instead
                } else {
                    PathBeside::No
                },
                ..Choices::new(values).which_one()
            };
            (Kind::Story { saved }, choices)
        })
        .collect()
}

/// The sources of the knowledge base, then the folders that hold several: `/rag remove`
/// takes either, and a folder goes with everything under it.
pub fn sources(infos: &[RagSourceInfo], loc: &Locale) -> Answer {
    let mut under: BTreeMap<&str, usize> = BTreeMap::new();
    for info in infos {
        for folder in folders(&info.source) {
            *under.entry(folder).or_default() += 1;
        }
    }
    let files = infos.iter().map(|info| {
        let chunks = info.chunks.to_string();
        path_value(
            &info.source,
            loc.tf("ui.complete.source", &[("chunks", &chunks)]),
            loc,
        )
    });
    let folders = under.iter().filter(|(_, held)| **held > 1);
    let folders = folders.map(|(folder, held)| {
        let held = held.to_string();
        path_value(
            folder,
            loc.tf("ui.complete.folder", &[("sources", &held)]),
            loc,
        )
    });
    vec![(Kind::Source, Choices::new(files.chain(folders)))]
}

/// A path, found by either separator.
fn path_value(path: &str, detail: String, loc: &Locale) -> Value {
    let said = rag_command::parse(&format!("/rag remove {path}"), loc);
    let reaches = matches!(said, Some(Ok(RagCommand::Delete { path: read })) if read == path);
    let mut value = Value::named(path, reaches, detail);
    if path.contains('\\') {
        value
            .names
            .push(Name::new(&path.replace('\\', "/"), Some(0), reaches));
    }
    value
}

/// The folders `source` is under, the outermost first: what stands before each separator,
/// but for the root of a disk and the scheme of an address.
fn folders(source: &str) -> impl Iterator<Item = &str> {
    source
        .char_indices()
        .filter(|(_, c)| matches!(c, '/' | '\\'))
        .map(|(at, _)| &source[..at])
        .filter(|folder| !folder.is_empty() && !folder.ends_with([':', '/', '\\']))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::command_catalog as catalog;
    use crate::shared::i18n::{Lang, locale};

    /// A folder whose paths are absolute on this platform.
    const ROOT: &str = if cfg!(windows) { "C:/docs" } else { "/docs" };

    fn file(handle: usize, name: &str, mime: &str) -> ChatInput {
        ChatInput {
            id: uuid::Uuid::from_u128(handle as u128),
            handle,
            name: name.into(),
            source: format!("{ROOT}/{handle}/{name}"),
            staged: name.into(),
            bytes: 2048,
            mime: mime.into(),
            attachment: Some(handle - 1),
            file: None,
            image: None,
        }
    }

    fn written(choices: &Choices) -> Vec<&str> {
        choices.values.iter().map(|v| v.written.as_str()).collect()
    }

    fn of(answer: &Answer, kind: Kind) -> &Choices {
        let found = answer.iter().find(|(k, _)| *k == kind);
        &found.unwrap_or_else(|| panic!("no {kind:?}")).1
    }

    /// The rule of the module, over the names that break it: what is written is taken by
    /// the command's own resolver as this file and no other.
    #[test]
    fn what_is_written_reaches_that_file_alone() {
        let names = [
            "report.pdf",
            "annual report.pdf",
            "notes.md",
            "Notes.md",
            "two  spaces.txt",
            "2 parts.md",
            "7",
            "\"quoted\"",
            "line\nbreak.txt",
        ];
        let items: Vec<ChatInput> = names
            .iter()
            .enumerate()
            .map(|(i, name)| file(i + 1, name, "text/plain"))
            .collect();
        let answer = files(&items);
        for used in FileUse::ALL {
            let choices = of(&answer, Kind::File(used));
            assert_eq!(choices.values.len(), items.len(), "{used:?}");
            for (i, value) in choices.values.iter().enumerate() {
                let resolve = |t: &str| chat_inputs::resolve(&items, t);
                let taken = if used == FileUse::Save {
                    saves(&value.written, resolve, i)
                } else {
                    resolve(&joined(&value.written)) == Resolved::One(i)
                };
                assert!(taken, "{used:?}: {:?} of {:?}", value.written, names[i]);
            }
        }
        let shown = written(of(&answer, Kind::File(FileUse::View)));
        assert_eq!(
            shown,
            [
                "report.pdf",
                "annual report.pdf",
                "#3",
                "#4",
                "#5",
                "2 parts.md",
                "7",
                "#8",
                "#9"
            ]
        );
        let saved = written(of(&answer, Kind::File(FileUse::Save)));
        // A number and a path is what it would read without the quotes.
        assert_eq!(saved[5], "\"2 parts.md\"");
        assert_eq!(
            saved[1], "annual report.pdf",
            "no quotes where none are needed"
        );
        // `7` is the seventh file's name, and its number: the list's own rule.
        let seventh = &of(&answer, Kind::File(FileUse::View)).values[6];
        assert!(seventh.is_called("7") && seventh.is_called("#7"));
        assert!(!shown.iter().any(|w| w.contains('\n')));
    }

    /// A command is offered the files it would not refuse.
    #[test]
    fn a_command_is_offered_the_files_it_takes() {
        let stored = |handle: usize, name: &str, mime: &str| ChatInput {
            attachment: None,
            file: Some(name.into()),
            ..file(handle, name, mime)
        };
        let items = [
            // A document attached with its original: its text is what is shown.
            ChatInput {
                file: Some("report.pdf".into()),
                ..file(1, "report.pdf", "application/pdf")
            },
            // A fetched page has no file to open.
            ChatInput {
                source: "https://example.org/page".into(),
                ..file(2, "A page", "text/plain")
            },
            stored(3, "chart.png", "image/png"),
            stored(4, "drawing.svg", "image/svg+xml"),
            stored(5, "build.log2", "application/octet-stream"),
            stored(6, "all.zip", "application/zip"),
            ChatInput {
                attachment: None,
                image: Some(0),
                source: "clipboard:1".into(),
                ..file(7, "clipboard/sunset.png", "image/png")
            },
        ];
        let answer = files(&items);
        let handles = |used| -> Vec<String> {
            let values = &of(&answer, Kind::File(used)).values;
            let handle = |v: &Arc<Value>| v.label.split(' ').next().unwrap_or("").to_string();
            values.iter().map(handle).collect()
        };
        assert_eq!(handles(FileUse::Save).len(), 7);
        assert_eq!(handles(FileUse::View), ["#1", "#2", "#4", "#5"]);
        assert_eq!(
            handles(FileUse::Remove),
            ["#1", "#2", "#3", "#4", "#5", "#6"]
        );
        let opens = handles(FileUse::Open);
        assert!(!opens.contains(&"#2".into()) && !opens.contains(&"#7".into()));
        assert!(opens.contains(&"#1".into()) && opens.contains(&"#6".into()));
        // A pasted picture answers to its name without the prefix.
        let pasted = &of(&answer, Kind::File(FileUse::Save)).values[6];
        assert!(pasted.is_called("sunset.png"));
        assert_eq!(pasted.names[1].at, Some("#7 clipboard/".len()));
    }

    #[test]
    fn a_shared_name_says_where_each_is_from() {
        let items = [
            file(1, "notes.md", "text/markdown"),
            file(2, "notes.md", "text/markdown"),
            file(3, "other.md", "text/markdown"),
        ];
        let answer = files(&items);
        let view = of(&answer, Kind::File(FileUse::View));
        assert_eq!(written(view), ["#1", "#2", "other.md"]);
        assert!(view.values[1].detail.contains("docs/2/notes.md"));
        assert!(!view.values[2].detail.contains("/docs"));
        assert!(!view.values[0].names[0].reaches, "the name is two files");
    }

    #[test]
    fn several_stories_need_a_name_and_one_does_not() {
        let whole = |id: &str, title: &str| Whole {
            chat: "c".into(),
            id: id.into(),
            title: Some(title.into()),
            chapters: BTreeMap::new(),
            planned: None,
            waiting: None,
        };
        let two = [whole("a", "Простой турист"), whole("b", "The tide")];
        let answer = stories(&two, |s| format!("state of {}", s.id));
        for saved in [false, true] {
            let choices = of(&answer, Kind::Story { saved });
            assert_eq!(written(choices), ["Простой турист", "The tide"]);
            assert!(choices.needed);
            assert_eq!(choices.values[1].detail, "state of b");
            assert_eq!(choices.path == PathBeside::Instead, saved);
        }
        let answer = stories(&two[..1], |_| String::new());
        assert!(!of(&answer, Kind::Story { saved: false }).needed);
    }

    /// A folder is offered after the sources, when it holds several.
    #[test]
    fn the_folders_of_a_knowledge_base_follow_its_sources() {
        let info = |source: &str| RagSourceInfo {
            source: source.into(),
            chunks: 3,
            created_at: chrono::Utc::now(),
        };
        let infos = [
            info("d:\\docs\\a.md"),
            info("d:\\docs\\sub\\b.md"),
            info("https://example.org/page"),
            info("Meeting notes"),
        ];
        let answer = sources(&infos, locale(Lang::En));
        let choices = of(&answer, Kind::Source);
        assert_eq!(
            written(choices),
            [
                "d:\\docs\\a.md",
                "d:\\docs\\sub\\b.md",
                "https://example.org/page",
                "Meeting notes",
                "d:\\docs"
            ]
        );
        assert!(choices.values[0].detail.contains('3'));
        assert!(choices.values[4].detail.contains('2'));
        assert!(choices.values[0].is_called("D:/Docs/a.md"));

        // Typed to its end it is that source, unless the command would read another path.
        let reaches = |path: &str| {
            let answer = sources(&[info(path)], locale(Lang::En));
            of(&answer, Kind::Source).values[0].names[0].reaches
        };
        assert!(reaches("d:\\docs\\two  spaces.md"));
        assert!(!reaches("d:\\docs\\a -r b.md"));
        assert!(!reaches("/docs/quote'"));
    }

    #[test]
    fn the_outermost_folder_is_not_a_disk_or_a_scheme() {
        let of = |source: &'static str| folders(source).collect::<Vec<_>>();
        assert_eq!(of("d:\\docs\\a.md"), ["d:\\docs"]);
        assert_eq!(of("/data/sub/a.md"), ["/data", "/data/sub"]);
        assert_eq!(of("https://example.org/a"), ["https://example.org"]);
        assert_eq!(of("\\\\host\\share\\a"), ["\\\\host", "\\\\host\\share"]);
        assert!(of("notes").is_empty());
    }

    /// The kinds name rows the catalogue has, and what the orchestrator is asked for is
    /// known from the first word of the line.
    #[test]
    fn every_kind_is_a_row_of_the_catalogue() {
        let mut kinds = Vec::new();
        for row in catalog::list_rows() {
            let Some(kind) = Kind::of(row) else { continue };
            let asked = matches!(kind, Kind::File(_) | Kind::Story { .. } | Kind::Source);
            assert_eq!(Asked::of_line(row.line).is_some(), asked, "{}", row.line);
            assert!(
                matches!(row.tail, catalog::Tail::Text { .. }),
                "{}",
                row.line
            );
            kinds.push(kind);
        }
        assert_eq!(kinds.len(), 17, "{kinds:?}");
        assert_eq!(Asked::of_line("  /FILE view"), Some(Asked::Files));
        for text in ["", "/files", "/settings", "a /file"] {
            assert_eq!(Asked::of_line(text), None, "{text:?}");
        }
    }
}
