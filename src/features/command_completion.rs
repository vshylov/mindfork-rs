//! Completing a command while it is typed: what the line in the box could become, and
//! whether it is whole already (docs/research/command-completion.md §3.4–§3.5, §3.11–§3.12,
//! spec §11.5). Pure: the chat screen keeps the highlight and the keys
//! (`screens::chat::completion`), the list is drawn by `widgets::command_list`.
//!
//! One rule carries it: **`Enter` runs a line that is whole and completes one that is
//! not, and one press never does both.** [`Rows::whole`] is that question, asked of the
//! parsers ([`catalog::classify`]) rather than answered here a second time — so a
//! command typed whole runs on the press it ran on before there was a list.

use std::sync::Arc;

use crate::shared::i18n::Locale;
use crate::shared::keys;

use super::command_catalog::{self as catalog, Reading, Row, Tail};
use super::command_paths::{self as paths, Folder, Look, PathUse};
use super::command_values::{Choices, Kind, Name, PathBeside, Value, letters};
use super::file_view::split_name;
use super::rag_command::is_flag;

/// What the application knows of the things a command takes.
pub trait Knows {
    /// What the command of `row` may name now; `None` — the application does not know, or
    /// not yet.
    fn choices(&self, row: &'static Row) -> Option<Choices>;

    /// What it has read of `folder` for the command of `row`; `None` — it reads none for
    /// this command now.
    fn folder(&self, _row: &'static Row, _folder: &str) -> Option<Look> {
        None
    }
}

impl<F: Fn(&'static Row) -> Option<Choices>> Knows for F {
    fn choices(&self, row: &'static Row) -> Option<Choices> {
        self(row)
    }
}

/// What the list has to say about a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer {
    /// Words the line could go on with.
    Rows(Rows),
    /// The command takes an argument only the person knows: its label and description,
    /// until the first letter of it.
    Argument { row: &'static Row, whole: bool },
    /// There is nothing to choose from: the command names one of the things the application
    /// has and it has none, or the folder has nothing for it. `why` — a `ui.*` key.
    Nothing {
        row: &'static Row,
        why: &'static str,
        whole: bool,
    },
    /// A word that looks like a command and is none.
    Unknown { word: String },
}

/// The rows that fit what is being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rows {
    pub hits: Vec<Hit>,
    /// The line runs as it stands, so nothing is highlighted by itself.
    pub whole: bool,
    /// Where what is being typed starts, in characters of the line.
    pub start: usize,
    /// The command whose values these are; `None` — they are words of the command line.
    pub of: Option<&'static Row>,
    typed: String,
}

/// What a row of the list stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Command(&'static Row),
    Value(Arc<Value>),
}

/// One row that fits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub item: Item,
    /// The spelling that matched, for a command that has several.
    spelling: &'static str,
    /// The characters the typed ones matched: of the spelling, or of the value's label.
    matched: Vec<usize>,
    /// Typed to its end.
    exact: bool,
    /// Something may follow it, so taking it writes a space too.
    more: bool,
}

impl Hit {
    /// What taking the row writes in place of what is being typed.
    fn written(&self) -> &str {
        match &self.item {
            Item::Command(_) => self.spelling,
            Item::Value(value) => &value.written,
        }
    }

    /// The characters of the row's `label` that matched, for the list to colour.
    pub fn accents(&self, label: &str) -> Vec<usize> {
        let Item::Command(row) = self.item else {
            return self.matched.clone();
        };
        // The row's own word stands at the end of its line, and the label starts with the
        // line; another spelling (`/retry`) is wherever the label has it.
        let at = if self.spelling == row.word() && label.starts_with(row.line) {
            Some(row.line.len() - self.spelling.len())
        } else {
            label.find(self.spelling)
        };
        let Some(at) = at else {
            return Vec::new();
        };
        let before = label[..at].chars().count();
        self.matched.iter().map(|i| before + i).collect()
    }
}

impl Rows {
    /// The row highlighted before the person has moved to one: the first, where the line
    /// is not whole.
    pub fn highlighted(&self) -> Option<usize> {
        (!self.whole && !self.hits.is_empty()).then_some(0)
    }

    /// What taking row `i` writes from [`Self::start`] on: the word, and a space where an
    /// argument may follow.
    pub fn written(&self, i: usize) -> Option<String> {
        let hit = self.hits.get(i)?;
        Some(if hit.more {
            format!("{} ", hit.written())
        } else {
            hit.written().to_string()
        })
    }

    /// The rest of row `i` after the part typed — what stands after the cursor in a muted
    /// colour. Empty where the match is not a beginning.
    pub fn rest(&self, i: usize) -> &str {
        self.hits
            .get(i)
            .and_then(|hit| after_beginning(hit.written(), &self.typed))
            .unwrap_or_default()
    }
}

/// What follows `beginning` in `text`, in any case.
fn after_beginning<'a>(text: &'a str, beginning: &str) -> Option<&'a str> {
    let mut rest = text.chars();
    for c in beginning.chars() {
        if rest.next().map(keys::lowercase) != Some(keys::lowercase(c)) {
            return None;
        }
    }
    Some(rest.as_str())
}

/// What `line`, with the cursor at character `cursor`, could become. `None` — it is not a
/// command line, or the cursor is not in its last word, or nothing is known of what comes
/// there.
pub fn offer(line: &str, cursor: usize, loc: &Locale, app: &dyn Knows) -> Option<Offer> {
    if !line.trim_start().starts_with('/') {
        return None;
    }
    let runs = || catalog::classify(line, loc) == Reading::Runs;
    if let Some((row, start)) = takes_a_thing(line)
        && cursor >= start
    {
        let choices = app.choices(row);
        let place = place_of_path(line, row, start, choices.as_ref());
        let look = place.as_ref().and_then(|place| place.look(app));
        match (choices, place) {
            (_, Some(place)) if !place.instead => {
                return (cursor >= place.path.start)
                    .then(|| path(place, look, runs()))
                    .flatten();
            }
            (Some(choices), place) => {
                let typed = line.chars().skip(start).collect();
                let beside = place.zip(look);
                return value(row, typed, start, &choices, beside, runs(), loc);
            }
            (None, _) => {}
        }
    }
    let chars: Vec<char> = line.chars().collect();
    let cursor = cursor.min(chars.len());
    let start = chars[..cursor]
        .iter()
        .rposition(|c| c.is_whitespace())
        .map_or(0, |i| i + 1);
    let end = chars[cursor..]
        .iter()
        .position(|c| c.is_whitespace())
        .map_or(chars.len(), |i| cursor + i);
    if chars[end..].iter().any(|c| !c.is_whitespace()) {
        return None;
    }
    let typed: String = chars[start..end].iter().collect();
    let before: String = chars[..start].iter().collect();
    if before.trim().is_empty() {
        command_word(typed, start, runs(), loc)
    } else {
        argument(&before, typed, start, runs(), loc)
    }
}

/// The folder `line` needs read for the path being typed in it, and the command that takes
/// the path.
pub fn folder_of(line: &str, app: &dyn Knows) -> Option<(&'static Row, String)> {
    if !line.trim_start().starts_with('/') {
        return None;
    }
    let (row, start) = takes_a_thing(line)?;
    let place = place_of_path(line, row, start, app.choices(row).as_ref())?;
    let (folder, _) = place.path.split()?;
    Some((row, folder.to_string()))
}

/// The command of `line` that names one of the application's things or takes a path, with a
/// space typed after it, and where what follows it starts, in characters.
fn takes_a_thing(line: &str) -> Option<(&'static Row, usize)> {
    let mut found = None;
    let mut end = 0;
    while let Some(word) = line[end..].split_whitespace().next() {
        end = word.as_ptr() as usize - line.as_ptr() as usize + word.len();
        // The words of a command come first: one that is not ends them.
        let Some(row) = catalog::find(&line[..end]) else {
            break;
        };
        let takes = Kind::of(row).is_some() || PathUse::of(row).is_some();
        if end < line.len() && takes {
            let spaces = line[end..].chars().take_while(|c| c.is_whitespace());
            found = Some((row, line[..end].chars().count() + spaces.count()));
        }
    }
    found
}

/// The command's own word is being typed.
fn command_word(typed: String, start: usize, runs: bool, loc: &Locale) -> Option<Offer> {
    let word = typed.strip_prefix('/')?.to_lowercase();
    // A path (`/etc/hosts`) or a name with a figure in it is not a command misspelt.
    let spoken = word.chars().all(|c| c.is_alphabetic() || c == '-');
    let commands: Vec<Item> = catalog::under("").map(Item::Command).collect();
    let mut hits = fitting(&word, &commands, Depth::Parts);
    if hits.is_empty() && spoken {
        hits = described(&word, catalog::list_rows(), |r| r.line, loc);
    }
    if !hits.is_empty() {
        return Some(Offer::Rows(Rows {
            hits,
            whole: runs,
            start,
            of: None,
            typed,
        }));
    }
    spoken.then_some(Offer::Unknown { word: typed })
}

/// A word after the command is being typed; `before` is what stands before it.
fn argument(before: &str, typed: String, start: usize, runs: bool, loc: &Locale) -> Option<Offer> {
    let row = catalog::find(before)?;
    let closed = match row.tail {
        Tail::End => return None,
        Tail::Word { .. } => true,
        Tail::Text { .. } => false,
    };
    let words: Vec<Item> = catalog::under(row.line).map(Item::Command).collect();
    if words.is_empty() {
        return typed
            .is_empty()
            .then_some(Offer::Argument { row, whole: runs });
    }
    let word = typed.to_lowercase();
    // Beside free text the known words are offered by their beginnings alone: anything
    // looser would keep a list open over somebody's sentence.
    let depth = if closed {
        Depth::Parts
    } else {
        Depth::Beginnings
    };
    let mut hits = fitting(&word, &words, depth);
    if hits.is_empty() && closed {
        hits = described(&word, catalog::under(row.line), Row::word, loc);
    }
    if hits.is_empty() {
        return None;
    }
    // A word of a closed set is whole when it is one of the set, whatever the parser says:
    // some sets are closed by the command itself (`/tasks stop <kind>`). Free text is
    // always whole.
    let unfinished = closed && !word.is_empty() && !hits.iter().any(|h| h.exact);
    Some(Offer::Rows(Rows {
        hits,
        whole: runs && !unfinished,
        start,
        of: None,
        typed,
    }))
}

/// One of the application's things is being named: everything after the command's words is
/// its name, spaces and all (research §3.11).
fn value(
    row: &'static Row,
    typed: String,
    start: usize,
    choices: &Choices,
    beside: Option<(Place, Look)>,
    runs: bool,
    loc: &Locale,
) -> Option<Offer> {
    let word = typed.trim().trim_matches(QUOTES).trim().to_lowercase();
    let words = catalog::under(row.line);
    if choices.values.is_empty() && words.count() == 0 {
        return word.is_empty().then_some(Offer::Nothing {
            row,
            why: "ui.complete.nothing",
            whole: runs,
        });
    }
    let mut hits = naming(&word, row, choices, loc);
    let mut unfinished = if word.is_empty() {
        choices.needed
    } else {
        // A name two things share is never one of them, and there may be no other to write.
        !hits
            .iter()
            .any(|h| h.exact || h.written().to_lowercase() == word)
    };
    if let Some((place, Look::Read(found))) = &beside
        && let Ok(folder) = found.as_ref()
        && unfinished
    {
        let mut inside = place.path.rows(folder);
        // A name and a path, to the command: `drafts of may` where a thing is called `drafts`.
        inside
            .hits
            .retain(|hit| split_name(hit.written(), |t| choices.is_called(t)).is_none());
        unfinished = !inside.whole;
        hits.append(&mut inside.hits);
    }
    if hits.is_empty() {
        // In a folder that is named it is a path, and the folder has something to say.
        return beside
            .filter(|(place, _)| (place.path.split()).is_some_and(|(folder, _)| !folder.is_empty()))
            .and_then(|(place, look)| path(place, Some(look), runs));
    }
    Some(Offer::Rows(Rows {
        hits,
        whole: runs && !unfinished,
        start,
        of: Some(row),
        typed,
    }))
}

const QUOTES: [char; 2] = ['"', '\''];

/// A path being typed, apart from what takes it: what is listed for it, and where in the
/// line it stands (research §3.12). A command's path is one, and so is the text of a
/// setting that holds a path (docs/research/settings-path-completion.md §3.11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedPath {
    used: PathUse,
    /// Where it starts, in characters of the line; past the quote it opens with.
    start: usize,
    /// The path as far as it is typed.
    typed: String,
}

impl TypedPath {
    /// The text of a settings field that holds a path, as the list under its editor follows
    /// it (docs/research/settings-path-completion.md §3.3): nothing typed, which the places
    /// answer, or a path from the root, the home folder or a drive, past the spaces and the
    /// quote it may be pasted with. `None` — a name the list does not follow: a program the
    /// system finds by it (`npx`), or a path from the folder the application was started
    /// in, which the setting would be read from at whatever start comes next.
    pub fn in_field(used: PathUse, text: &str) -> Option<Self> {
        let path = text.trim_start();
        let path = path.strip_prefix(QUOTES).unwrap_or(path);
        let mut chars = path.chars();
        let first = chars.next();
        let drive = cfg!(windows)
            && first.is_some_and(|c| c.is_ascii_alphabetic())
            && chars.next() == Some(':');
        let followed = match first {
            None => true,
            Some(c) => c == '~' || std::path::is_separator(c) || drive,
        };
        followed.then(|| Self {
            used,
            start: text.chars().count() - path.chars().count(),
            typed: path.to_string(),
        })
    }

    /// Nothing is typed of the path.
    pub fn is_empty(&self) -> bool {
        self.typed.is_empty()
    }

    /// The folder to read for the path, with its separator, and the beginning of a name in
    /// it. `None` — nothing is read for it ([`paths::split`]).
    pub fn split(&self) -> Option<(&str, &str)> {
        paths::split(self.used, &self.typed)
    }

    /// The beginning of a name in the folder, without what the command takes off its end;
    /// empty — the folder's own path ends what is typed.
    pub fn name(&self) -> &str {
        let name = self.split().map_or("", |(_, name)| name);
        name.trim().trim_end_matches(QUOTES).trim_end()
    }

    /// What of `folder` fits the path, the rows of no command. [`Rows::whole`] — the path is
    /// taken as it stands; no hits — nothing in the folder fits.
    pub fn rows(&self, folder: &Folder) -> Rows {
        let name = self.name();
        let word = name.to_lowercase();
        let begun = letters(&word);
        let hidden = folder.hidden.iter().filter(|value| {
            let begins = |name: &Name| name.letters.starts_with(&begun);
            !begun.is_empty() && value.names.iter().any(begins)
        });
        let items: Vec<Item> = folder
            .values
            .iter()
            .chain(hidden)
            .cloned()
            .map(Item::Value)
            .collect();
        // A new file may be called anything, and only the beginning of a folder is in its way.
        let depth = if self.used == PathUse::Into {
            Depth::Beginnings
        } else {
            Depth::Parts
        };
        let hits = fitting(&word, &items, depth);
        let named = |hit: &Hit| {
            let entry = hit.written().trim_end_matches(std::path::is_separator);
            let entry = entry.rsplit(std::path::is_separator).next();
            hit.exact && entry.is_some_and(|entry| paths::is_named(entry, name))
        };
        let whole = match name {
            // The folder itself, with its separator or as the dot that stands for it.
            "" | "." => self.used.takes_folders(),
            _ => hits.iter().any(named) || folder.unlisted.iter().any(|n| paths::is_named(n, name)),
        };
        Rows {
            hits,
            whole,
            start: self.start,
            of: None,
            typed: self.typed.clone(),
        }
    }
}

/// Where a command's path stands in the line.
struct Place {
    row: &'static Row,
    path: TypedPath,
    /// A name may stand here as well: what is typed may be the beginning of either.
    instead: bool,
}

/// Where the path of the command of `row` is, when it is one that is being typed. `start` —
/// where what follows the command's words starts; `choices` — what it may name before the
/// path.
fn place_of_path(
    line: &str,
    row: &'static Row,
    start: usize,
    choices: Option<&Choices>,
) -> Option<Place> {
    let used = PathUse::of(row)?;
    let at = line
        .char_indices()
        .nth(start)
        .map_or(line.len(), |(i, _)| i);
    let typed = &line[at..];
    let (skipped, instead) = match choices {
        Some(choices) => match after_the_name(typed, choices) {
            Some(after) => (after, false),
            None if choices.path == PathBeside::Instead && !typed.is_empty() => (0, true),
            None => return None,
        },
        // A name comes first, and what there is to name is not known yet.
        None if Kind::of(row).is_some() => return None,
        // The flag after a path ends it: what stands there now is no beginning of a name.
        None if used == PathUse::Document
            && typed.split_whitespace().last().is_some_and(is_flag) =>
        {
            return None;
        }
        None => (flags(typed, used), false),
    };
    let quote = usize::from(!instead && typed[skipped..].starts_with(QUOTES));
    let typed = &typed[skipped + quote..];
    let path = TypedPath {
        used,
        start: line[..line.len() - typed.len()].chars().count(),
        typed: typed.to_string(),
    };
    Some(Place { row, path, instead })
}

/// Where the path starts after a name typed to its end, in bytes: a space stands between
/// them.
fn after_the_name(typed: &str, choices: &Choices) -> Option<usize> {
    if choices.path == PathBeside::No || choices.values.is_empty() {
        return None;
    }
    let (_, rest) = split_name(typed, |t| choices.is_called(t))?;
    (!rest.is_empty()).then(|| typed.len() - rest.trim_start().len())
}

/// How much of `typed` the flags before a path take, in bytes.
fn flags(typed: &str, used: PathUse) -> usize {
    let mut rest = typed;
    while used == PathUse::Document
        && let Some((word, after)) = rest.split_once(char::is_whitespace)
        && is_flag(word)
    {
        rest = after.trim_start();
    }
    typed.len() - rest.len()
}

impl Place {
    fn look(&self, app: &dyn Knows) -> Option<Look> {
        let (folder, _) = self.path.split()?;
        app.folder(self.row, folder)
    }
}

/// A path is being typed, and nothing but a path may stand there (research §3.12).
fn path(place: Place, look: Option<Look>, runs: bool) -> Option<Offer> {
    let row = place.row;
    let Some(look) = look else {
        let waits = place.path.typed.is_empty();
        return waits.then_some(Offer::Argument { row, whole: runs });
    };
    let nothing = |why| Offer::Nothing {
        row,
        why,
        whole: runs,
    };
    let found = match look {
        Look::Reading => return Some(nothing("ui.complete.folder_reading")),
        Look::Read(found) => found,
    };
    let folder = match found.as_ref() {
        Ok(folder) => folder,
        Err(closed) => return Some(nothing(closed.why())),
    };
    let rows = place.path.rows(folder);
    if rows.hits.is_empty() {
        // The folder is the path itself to these two, and having none in it is no lack.
        let itself = matches!(place.path.used, PathUse::Folder | PathUse::Into);
        return match place.path.name() {
            "" if itself => Some(Offer::Argument { row, whole: runs }),
            "" => Some(nothing("ui.complete.folder_empty")),
            _ => None,
        };
    }
    Some(Offer::Rows(Rows {
        whole: runs && rows.whole,
        of: Some(row),
        ..rows
    }))
}

/// The things `word` fits, and the known words beside them: by their names, then by what
/// they say.
fn naming(word: &str, row: &'static Row, choices: &Choices, loc: &Locale) -> Vec<Hit> {
    let mut items: Vec<Item> = choices.values.iter().cloned().map(Item::Value).collect();
    items.extend(catalog::under(row.line).map(Item::Command));
    // In the place of the name there may be a path, and a path is free text.
    let free = choices.path == PathBeside::Instead;
    let depth = if free {
        Depth::Beginnings
    } else {
        Depth::Parts
    };
    let mut hits = fitting(word, &items, depth);
    if hits.is_empty() && !free {
        hits = telling(word, &choices.values);
    }
    if hits.is_empty() && !free {
        hits = described(word, catalog::under(row.line), Row::word, loc);
    }
    for hit in &mut hits {
        hit.more |= choices.path != PathBeside::No;
    }
    hits
}

/// How loosely a word may match.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Depth {
    Beginnings,
    Parts,
}

/// How a word fits a name, the closest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    Whole,
    Beginning,
    Part,
    Letters,
}

/// From how many letters a part of a name is looked for, and letters with gaps between
/// them: fewer would fit half of the commands.
const PART_LETTERS: usize = 2;
const LOOSE_LETTERS: usize = 3;

/// The items `word` fits, in their order within a tier. A whole name stands alone; letters
/// with gaps are tried only when nothing closer fits, and the keys of another layout only
/// after them.
fn fitting(word: &str, items: &[Item], depth: Depth) -> Vec<Hit> {
    let by = |word: &str, loosest: Fit| -> Vec<Hit> {
        let word = letters(word);
        let mut found: Vec<(Fit, Hit)> = items
            .iter()
            .filter_map(|item| fit_item(&word, item))
            .filter(|(fit, _)| *fit <= loosest)
            .collect();
        found.sort_by_key(|(fit, _)| *fit);
        let keep = match found.first() {
            Some((Fit::Whole, _)) => Fit::Whole,
            Some((Fit::Letters, _)) => Fit::Letters,
            _ => Fit::Part,
        };
        found
            .into_iter()
            .filter(|(fit, _)| *fit <= keep)
            .map(|(_, hit)| hit)
            .collect()
    };
    let loosest = match depth {
        Depth::Beginnings => Fit::Beginning,
        Depth::Parts => Fit::Letters,
    };
    let hits = by(word, loosest);
    if !hits.is_empty() {
        return hits;
    }
    keys::latin_keys(word)
        .map(|word| by(&word, Fit::Beginning))
        .unwrap_or_default()
}

/// The closest fit of `word` among what the item is called.
fn fit_item(word: &[char], item: &Item) -> Option<(Fit, Hit)> {
    let hit = |fit, spelling, matched| Hit {
        item: item.clone(),
        spelling,
        matched,
        exact: fit == Fit::Whole,
        more: matches!(item, Item::Command(row) if row.tail != Tail::End),
    };
    let closest = match item {
        Item::Command(row) => std::iter::once(row.word())
            .chain(row.also.iter().copied())
            .filter_map(|name| {
                // The slash of a command is not a letter of it.
                let bare = name.trim_start_matches('/');
                let slash = name.len() - bare.len();
                let (fit, matched) = fit(word, &letters(bare))?;
                Some((fit, name, matched.map(|i| slash + i).collect()))
            })
            .min_by_key(|(fit, ..)| *fit),
        Item::Value(value) => value
            .names
            .iter()
            .filter_map(|name| {
                let (fit, matched) = fit(word, &name.letters)?;
                let matched: Vec<usize> = matched.collect();
                let fit = match fit {
                    // Typed to its end, and not the only thing called so.
                    Fit::Whole if !name.reaches => Fit::Beginning,
                    Fit::Letters if !are_together(&matched) => return None,
                    fit => fit,
                };
                let shown = name
                    .at
                    .map(|at| matched.into_iter().map(|i| at + i).collect());
                Some((fit, "", shown.unwrap_or_default()))
            })
            .min_by_key(|(fit, ..)| *fit),
    };
    closest.map(|(fit, spelling, matched)| (fit, hit(fit, spelling, matched)))
}

/// Whether letters found with gaps between them still read as one word with a few left out.
/// In a name as long as a path any three letters stand in order somewhere.
fn are_together(matched: &[usize]) -> bool {
    let span = matched.last().map_or(0, |last| last + 1 - matched[0]);
    span <= matched.len() + (matched.len() / 3).max(1)
}

/// How `word` fits `name`, and which characters of `name` it took.
fn fit(word: &[char], name: &[char]) -> Option<(Fit, std::vec::IntoIter<usize>)> {
    let run = |at: usize| (at..at + word.len()).collect::<Vec<_>>().into_iter();
    if name.starts_with(word) {
        let fit = if word.len() == name.len() {
            Fit::Whole
        } else {
            Fit::Beginning
        };
        return Some((fit, run(0)));
    }
    if word.len() >= PART_LETTERS
        && let Some(at) = name.windows(word.len()).position(|part| part == word)
    {
        return Some((Fit::Part, run(at)));
    }
    if word.len() < LOOSE_LETTERS || word.first() != name.first() {
        return None;
    }
    let mut rest = name.iter().enumerate();
    let matched: Option<Vec<usize>> = word
        .iter()
        .map(|c| rest.by_ref().find(|(_, l)| *l == c).map(|(i, _)| i))
        .collect();
    matched.map(|m| (Fit::Letters, m.into_iter()))
}

/// The values whose text says `word`, in their order: a message by a word of it.
fn telling(word: &str, values: &[Arc<Value>]) -> Vec<Hit> {
    if word.chars().count() < LOOSE_LETTERS {
        return Vec::new();
    }
    let says = |text: &str| {
        let text = text.to_lowercase();
        text.contains(word) || words_of(&text).any(|w| same_word(word, w))
    };
    values
        .iter()
        .filter(|value| value.told && says(&value.detail))
        .map(|value| Hit {
            item: Item::Value(value.clone()),
            spelling: "",
            matched: Vec::new(),
            exact: false,
            more: false,
        })
        .collect()
}

fn words_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
}

/// The rows that name `word`, or another form of it ([`same_word`]), in their description
/// or among their own words: the way to a command for someone who does not know its English
/// name, or knows only the subcommand's (`/paste`). The rows that name it earliest come
/// first — they are the ones about it. Only the part of the description the list shows is
/// read, so the reason a row is there can be seen.
fn described(
    word: &str,
    rows: impl Iterator<Item = &'static Row>,
    written: fn(&Row) -> &'static str,
    loc: &Locale,
) -> Vec<Hit> {
    if word.chars().count() < LOOSE_LETTERS {
        return Vec::new();
    }
    let mut found: Vec<(usize, Hit)> = rows
        .filter_map(|row| {
            let text = format!("{} {}", row.line, brief(row.description(loc))).to_lowercase();
            let at = words_of(&text).position(|w| same_word(word, w))?;
            let hit = Hit {
                item: Item::Command(row),
                spelling: written(row),
                matched: Vec::new(),
                exact: false,
                more: row.tail != Tail::End,
            };
            Some((at, hit))
        })
        .collect();
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, hit)| hit).collect()
}

/// Whether `typed` is a beginning of `word` or another form of it: the same letters from
/// the start, up to a third of the typed ones left for an ending. A person types a word as
/// a dictionary has it, and a description in Russian holds it in the case its sentence
/// needs — *settings* stands there as a genitive plural.
fn same_word(typed: &str, word: &str) -> bool {
    let shared = typed
        .chars()
        .zip(word.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let letters = typed.chars().count();
    shared >= LOOSE_LETTERS && letters - shared <= letters / 3
}

/// The first clause of a description: what the list shows where the whole does not fit
/// (fork F4).
pub fn brief(description: &str) -> &str {
    [";", " — ", ":", " ("]
        .iter()
        .filter_map(|mark| description.find(mark))
        .filter(|at| *at > 0)
        .min()
        .map_or(description, |at| &description[..at])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::i18n::{Lang, locale};

    /// The offer for `line` with the cursor at its end, where the application knows none
    /// of the things a command names.
    fn at_end(line: &str) -> Option<Offer> {
        offer(line, line.chars().count(), locale(Lang::Ru), &|_| None)
    }

    fn row(hit: &Hit) -> &'static Row {
        match &hit.item {
            Item::Command(row) => row,
            Item::Value(value) => panic!("a value: {value:?}"),
        }
    }

    fn rows(line: &str) -> Rows {
        match at_end(line) {
            Some(Offer::Rows(rows)) => rows,
            other => panic!("{line:?}: {other:?}"),
        }
    }

    /// The lines the rows would leave in the box.
    fn lines(line: &str) -> Vec<String> {
        let rows = rows(line);
        (0..rows.hits.len())
            .map(|i| taken(line, &rows, i))
            .collect()
    }

    fn taken(line: &str, rows: &Rows, i: usize) -> String {
        let kept: String = line.chars().take(rows.start).collect();
        kept + &rows.written(i).expect("a row")
    }

    /// The table of research §3.4: what is highlighted and what taking it writes, or that
    /// the line is whole.
    #[test]
    fn a_line_is_completed_until_it_is_whole() {
        for (line, completed) in [
            ("/", Some("/file ")),
            ("/se", Some("/settings")),
            ("/settings", None),
            ("/copy", None),
            ("/copy ", None),
            ("/copy f", Some("/copy first ")),
            ("/copy first", None),
            ("/file", Some("/file ")),
            ("/file ", Some("/file attach ")),
            ("/file attach", Some("/file attach ")),
            ("/project clear ", Some("/project clear build")),
            ("/project clear b", Some("/project clear build")),
            ("/tasks stop ref", Some("/tasks stop reflection")),
            ("/tasks stop notes", None),
            ("/system re", None),
            ("/export m", None),
            ("/tts s", Some("/tts stop")),
            ("/ret", Some("/retry")),
            ("/retry", None),
            ("/search", Some("/search ")),
            ("  /SE", Some("  /settings")),
            ("/FILE re", Some("/FILE remove ")),
        ] {
            let rows = rows(line);
            assert_eq!(
                rows.highlighted().map(|i| taken(line, &rows, i)).as_deref(),
                completed,
                "{line:?}"
            );
            assert_eq!(rows.whole, completed.is_none(), "{line:?}");
        }
    }

    /// A beginning of a word never reads as a whole line — whatever the word, and so
    /// `Enter` on it never runs anything. Beside free text a beginning *is* text.
    #[test]
    fn no_beginning_of_a_word_is_whole() {
        let mut seen = 0;
        for row in catalog::list_rows() {
            let closed = row
                .line
                .rsplit_once(' ')
                .and_then(|(before, _)| catalog::find(before))
                .is_none_or(|parent| matches!(parent.tail, Tail::Word { .. }));
            if !closed {
                continue;
            }
            let kept = row.line.len() - row.word().len();
            let first = kept + usize::from(kept == 0) + 1;
            for end in first..row.line.len() {
                let line = &row.line[..end];
                let found = rows(line);
                assert!(!found.whole, "{line:?}");
                assert!(
                    taken(line, &found, 0).len() > line.len(),
                    "{line:?} is not completed"
                );
                assert!(
                    found.hits.iter().any(|h| self::row(h).line == row.line),
                    "{line:?} does not offer {:?}",
                    row.line
                );
                seen += 1;
            }
        }
        assert!(seen > 300, "{seen} beginnings");
    }

    /// And a word typed to its end is completed no further: it is whole, or waits for the
    /// argument it cannot do without.
    #[test]
    fn a_word_typed_to_its_end_is_whole_or_waits_for_its_argument() {
        for row in catalog::list_rows() {
            let found = rows(row.line);
            let waits = matches!(
                row.tail,
                Tail::Word { needed: true } | Tail::Text { needed: true }
            );
            assert_eq!(found.whole, !waits, "{:?}", row.line);
            assert_eq!(found.hits.len(), 1, "{:?} stands alone", row.line);
            if waits {
                assert_eq!(taken(row.line, &found, 0), format!("{} ", row.line));
            }
        }
    }

    /// The tiers of research §3.5, the closest alone or first.
    #[test]
    fn a_word_is_found_by_its_beginning_its_part_its_letters_or_its_description() {
        assert_eq!(lines("/se"), ["/settings", "/self ", "/search "]);
        assert_eq!(lines("/title"), ["/autotitle"]);
        assert_eq!(lines("/setings"), ["/settings"]);
        // By the description, in the form a dictionary has the word in as in the one the
        // description needs.
        for word in ["/настро", "/настройки", "/настроек"] {
            assert_eq!(
                lines(word).first().map(String::as_str),
                Some("/settings"),
                "{word}"
            );
        }
        // The row that is about the word comes before the ones that mention it.
        for (word, line) in [
            ("/чаты", "/chats"),
            ("/новый", "/new "),
            ("/файл", "/file "),
            ("/профиль", "/profile "),
            ("/paste", "/image paste "),
        ] {
            assert_eq!(
                lines(word).first().map(String::as_str),
                Some(line),
                "{word}"
            );
        }
    }

    #[test]
    fn the_russian_layout_left_on_is_read_by_its_keys() {
        assert_eq!(lines("/ыуе"), ["/settings"]);
        assert_eq!(lines("/file ыфм"), ["/file save "]);
        // It is not a beginning on the screen, so nothing stands after the cursor.
        assert_eq!(rows("/ыуе").rest(0), "");
    }

    #[test]
    fn the_rest_of_the_word_stands_after_the_cursor() {
        for (line, rest) in [
            ("/", "file"),
            ("/se", "ttings"),
            ("/SE", "ttings"),
            ("/file ", "attach"),
            ("/file re", "move"),
            ("/settings", ""),
            ("/title", ""),
        ] {
            assert_eq!(rows(line).rest(0), rest, "{line:?}");
        }
    }

    /// What is not a command line, and what is not its last word, gets nothing.
    #[test]
    fn nothing_is_offered_where_nothing_is_known() {
        for line in [
            "",
            "se",
            "a question about /settings",
            "/etc/hosts",
            "/settings2",
            "/settings now",
            "/rename A title",
            "/system be kind",
            "/fork 7",
            "/nonsense more",
        ] {
            assert_eq!(at_end(line), None, "{line:?}");
        }
        let loc = locale(Lang::Ru);
        let offer = |line, cursor| offer(line, cursor, loc, &|_| None);
        assert_eq!(offer("/file attach x", 3), None, "not the last word");
        assert!(offer("/settings", 3).is_some(), "inside the last word");
    }

    #[test]
    fn a_word_that_is_no_command_is_said_and_free_text_is_waited_for() {
        assert_eq!(
            at_end("/qqq"),
            Some(Offer::Unknown {
                word: "/qqq".into()
            })
        );
        for (line, whole) in [("/rename ", true), ("/search ", false), ("/fork ", true)] {
            let Some(Offer::Argument { whole: is, .. }) = at_end(line) else {
                panic!("{line:?}: {:?}", at_end(line));
            };
            assert_eq!(is, whole, "{line:?}");
        }
    }

    #[test]
    fn the_matched_letters_are_found_in_the_label() {
        let loc = locale(Lang::En);
        for (line, label, accented) in [
            ("/se", "/settings", "se"),
            ("/title", "/autotitle", "title"),
            ("/file re", "/file remove <name|#N>", "re"),
            ("/ret", "/regen · /retry", "ret"),
            ("/setings", "/settings", "setings"),
        ] {
            let hit = rows(line).hits[0].clone();
            assert_eq!(row(&hit).list_label(loc), label);
            let letters: Vec<char> = label.chars().collect();
            let drawn: String = hit.accents(label).into_iter().map(|i| letters[i]).collect();
            assert_eq!(drawn, accented, "{line:?}");
        }
    }

    /// The lines `/new` could become with these profiles, the cursor at character `cursor`.
    fn new_chat(line: &str, cursor: usize, names: &[&str]) -> Option<Vec<String>> {
        let items: Vec<(&str, &str)> = names.iter().map(|n| (*n, "")).collect();
        let choices = |_: &'static Row| Some(super::super::command_values::named(&items));
        match offer(line, cursor, locale(Lang::En), &choices)? {
            Offer::Rows(rows) => Some(
                (0..rows.hits.len())
                    .map(|i| taken(line, &rows, i))
                    .collect(),
            ),
            other => panic!("{line:?}: {other:?}"),
        }
    }

    /// Everything after the command is the name: a space does not end it, and the cursor may
    /// stand anywhere in it, though not before it.
    #[test]
    fn a_name_with_spaces_is_one_argument() {
        let names = ["Мастер и Маргарита", "Writer"];
        let line = "  /NEW мастер и ";
        let whole = "  /NEW Мастер и Маргарита";
        let end = line.chars().count();
        for cursor in [7, end] {
            let lines = new_chat(line, cursor, &names);
            assert_eq!(lines, Some(vec![whole.to_string()]), "at {cursor}");
        }
        assert_eq!(new_chat(line, 3, &names), None, "in the command's own word");

        let items = [(names[0], "")];
        let choices = |_: &'static Row| Some(super::super::command_values::named(&items));
        let Some(Offer::Rows(rows)) = offer(line, end, locale(Lang::En), &choices) else {
            panic!("a name");
        };
        assert_eq!(rows.rest(0), "Маргарита", "after the space typed");
    }

    /// In a long name some letters always stand in order, so few may be left out between
    /// the ones typed.
    #[test]
    fn a_name_is_not_found_by_letters_far_apart() {
        let names = ["Writer", "documents of the archive"];
        for (typed, found) in [
            ("wrter", Some("/new Writer")),
            ("docments", Some("/new documents of the archive")),
            ("dota", None),
            ("doe", None),
        ] {
            let line = format!("/new {typed}");
            let lines = new_chat(&line, line.len(), &names);
            let found = found.map(|f| vec![f.to_string()]);
            assert_eq!(lines, found, "{typed}");
        }
    }

    #[test]
    fn a_word_is_known_in_another_form() {
        for (typed, word, same) in [
            ("заметки", "заметок", true),
            ("чаты", "чатов", true),
            ("файл", "файлы", true),
            ("hello", "help", false),
            ("setup", "settings", false),
            ("се", "себя", false),
        ] {
            assert_eq!(same_word(typed, word), same, "{typed} / {word}");
        }
    }

    #[test]
    fn a_brief_is_the_first_clause() {
        for (text, first) in [
            ("settings screen (Ctrl+P)", "settings screen"),
            ("the bridge: bare — its state; pair", "the bridge"),
            ("copy it; first N", "copy it"),
            ("find messages", "find messages"),
            ("(nothing before it)", "(nothing before it)"),
        ] {
            assert_eq!(brief(text), first);
        }
    }

    /// A setting's path is followed from the root, the home folder or a drive, past the
    /// spaces and the quote it is pasted with; a bare name is not.
    #[test]
    fn a_settings_path_is_followed_from_where_it_is_absolute() {
        let field = |text: &str| TypedPath::in_field(PathUse::Gguf, text);
        let empty = field("").unwrap();
        assert!(empty.is_empty());
        assert_eq!(empty.split(), Some(("", "")));
        let quoted = field("  \"~/work/goo").unwrap();
        assert_eq!((quoted.start, quoted.typed.as_str()), (3, "~/work/goo"));
        assert_eq!(quoted.split(), Some(("~/work/", "goo")));
        assert_eq!(quoted.name(), "goo");
        assert_eq!(field("/usr/").unwrap().name(), "");
        assert_eq!(field("'/opt/a b.gguf'").unwrap().name(), "a b.gguf");
        for bare in ["npx", "models/x.gguf", "./x.gguf", "x"] {
            assert!(field(bare).is_none(), "{bare}");
        }
        assert_eq!(field("C:\\models").is_some(), cfg!(windows));
    }

    /// The rows of a setting's folder are no command's, and start where its path does.
    #[test]
    fn a_settings_path_is_matched_as_a_commands() {
        let value = |name: &str, whole| {
            let written = format!("/m/{name}");
            Arc::new(Value::path(
                name,
                name.into(),
                written,
                whole,
                String::new(),
            ))
        };
        let folder = Folder {
            values: vec![value("GGUF/", false), value("gemma.gguf", true)],
            ..Folder::default()
        };
        let typed = TypedPath::in_field(PathUse::Gguf, " /m/gem").unwrap();
        let rows = typed.rows(&folder);
        assert_eq!((rows.start, rows.whole), (1, false));
        assert!(rows.of.is_none());
        assert_eq!(rows.rest(0), "ma.gguf");
        assert_eq!(rows.written(0).as_deref(), Some("/m/gemma.gguf"));
        let whole = TypedPath::in_field(PathUse::Gguf, "/m/gemma.gguf").unwrap();
        assert!(whole.rows(&folder).whole);
        // A folder is the way to a model, and the folder of the file tools the path itself.
        let folder_only = TypedPath::in_field(PathUse::Gguf, "/m/").unwrap();
        assert!(!folder_only.rows(&folder).whole);
        let root = TypedPath::in_field(PathUse::Folder, "/m/").unwrap();
        assert!(root.rows(&folder).whole);
    }
}
