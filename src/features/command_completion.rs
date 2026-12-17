//! Completing a command while it is typed: what the line in the box could become, and
//! whether it is whole already (docs/research/command-completion.md §3.4–§3.5, spec
//! §11.5). Pure: the chat screen keeps the highlight and the keys
//! (`screens::chat::completion`), the list is drawn by `widgets::command_list`.
//!
//! One rule carries it: **`Enter` runs a line that is whole and completes one that is
//! not, and one press never does both.** [`Rows::whole`] is that question, asked of the
//! parsers ([`catalog::classify`]) rather than answered here a second time — so a
//! command typed whole runs on the press it ran on before there was a list.

use crate::shared::i18n::Locale;
use crate::shared::keys;

use super::command_catalog::{self as catalog, Reading, Row, Tail};

/// What the list has to say about a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer {
    /// Words the line could go on with.
    Rows(Rows),
    /// The command takes an argument only the person knows: its label and description,
    /// until the first letter of it.
    Argument { row: &'static Row, whole: bool },
    /// A word that looks like a command and is none.
    Unknown { word: String },
}

/// The rows that fit the word being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rows {
    pub hits: Vec<Hit>,
    /// The line runs as it stands, so nothing is highlighted by itself.
    pub whole: bool,
    /// Where the word being typed starts, in characters of the line.
    pub start: usize,
    typed: String,
}

/// One row that fits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub row: &'static Row,
    /// What taking the row writes in place of the word being typed.
    written: &'static str,
    /// The characters of `written` the typed ones matched.
    matched: Vec<usize>,
}

impl Hit {
    /// The characters of the row's `label` that matched, for the list to colour.
    pub fn accents(&self, label: &str) -> Vec<usize> {
        // The row's own word stands at the end of its line, and the label starts with the
        // line; another spelling (`/retry`) is wherever the label has it.
        let at = if self.written == self.row.word() && label.starts_with(self.row.line) {
            Some(self.row.line.len() - self.written.len())
        } else {
            label.find(self.written)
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
        Some(if hit.row.tail == Tail::End {
            hit.written.to_string()
        } else {
            format!("{} ", hit.written)
        })
    }

    /// The rest of row `i`'s word after the part typed — what stands after the cursor in a
    /// muted colour. Empty where the match is not a beginning.
    pub fn rest(&self, i: usize) -> &'static str {
        self.hits
            .get(i)
            .and_then(|hit| hit.written.strip_prefix(self.typed.to_lowercase().as_str()))
            .unwrap_or_default()
    }
}

/// What `line`, with the cursor at character `cursor`, could become. `None` — it is not a
/// command line, or the cursor is not in its last word, or nothing is known of what comes
/// there.
pub fn offer(line: &str, cursor: usize, loc: &Locale) -> Option<Offer> {
    if !line.trim_start().starts_with('/') {
        return None;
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
    let runs = catalog::classify(line, loc) == Reading::Runs;
    if before.trim().is_empty() {
        command_word(typed, start, runs, loc)
    } else {
        argument(&before, typed, start, runs, loc)
    }
}

/// The command's own word is being typed.
fn command_word(typed: String, start: usize, runs: bool, loc: &Locale) -> Option<Offer> {
    let word = typed.strip_prefix('/')?.to_lowercase();
    // A path (`/etc/hosts`) or a name with a figure in it is not a command misspelt.
    let spoken = word.chars().all(|c| c.is_alphabetic() || c == '-');
    let mut hits = fitting(&word, catalog::under("").collect(), Depth::Parts);
    if hits.is_empty() && spoken {
        hits = described(&word, catalog::list_rows(), |r| r.line, loc);
    }
    if !hits.is_empty() {
        return Some(Offer::Rows(Rows {
            hits,
            whole: runs,
            start,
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
    let words: Vec<&'static Row> = catalog::under(row.line).collect();
    if words.is_empty() {
        return typed
            .is_empty()
            .then_some(Offer::Argument { row, whole: runs });
    }
    let word = typed.to_lowercase();
    // Beside free text the known words are offered by their beginnings alone: anything
    // looser would keep a list open over somebody's sentence.
    let mut hits = fitting(
        &word,
        words.clone(),
        if closed {
            Depth::Parts
        } else {
            Depth::Beginnings
        },
    );
    if hits.is_empty() && closed {
        hits = described(&word, words.into_iter(), Row::word, loc);
    }
    if hits.is_empty() {
        return None;
    }
    // A word of a closed set is whole when it is one of the set, whatever the parser says:
    // some sets are closed by the command itself (`/tasks stop <kind>`). Free text is
    // always whole.
    let unfinished = closed && !word.is_empty() && !hits.iter().any(|h| h.written == word);
    Some(Offer::Rows(Rows {
        hits,
        whole: runs && !unfinished,
        start,
        typed,
    }))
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

/// The rows `word` fits, in the catalogue's order within a tier. A whole name stands
/// alone; letters with gaps are tried only when nothing closer fits, and the keys of
/// another layout only after them.
fn fitting(word: &str, rows: Vec<&'static Row>, depth: Depth) -> Vec<Hit> {
    let by = |word: &str, loosest: Fit| -> Vec<Hit> {
        let mut found: Vec<(Fit, Hit)> = rows
            .iter()
            .filter_map(|row| fit_row(word, row))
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

/// The closest fit of `word` among the row's spellings.
fn fit_row(word: &str, row: &'static Row) -> Option<(Fit, Hit)> {
    std::iter::once(row.word())
        .chain(row.also.iter().copied())
        .filter_map(|name| {
            let (fit, matched) = fit(word, name)?;
            Some((
                fit,
                Hit {
                    row,
                    written: name,
                    matched,
                },
            ))
        })
        .min_by_key(|(fit, _)| *fit)
}

/// How `word` fits `name`, and which characters of `name` it took. The slash of a command
/// is not a letter of it. Names are ASCII, so a byte is a character.
fn fit(word: &str, name: &str) -> Option<(Fit, Vec<usize>)> {
    let letters = name.trim_start_matches('/');
    let slash = name.len() - letters.len();
    let run = |at: usize| (slash + at..slash + at + word.len()).collect();
    if word == letters {
        return Some((Fit::Whole, run(0)));
    }
    if letters.starts_with(word) {
        return Some((Fit::Beginning, run(0)));
    }
    if word.len() >= PART_LETTERS
        && let Some(at) = letters.find(word)
    {
        return Some((Fit::Part, run(at)));
    }
    if word.len() < LOOSE_LETTERS || word.chars().next() != letters.chars().next() {
        return None;
    }
    let mut rest = letters.char_indices();
    let matched: Option<Vec<usize>> = word
        .chars()
        .map(|c| rest.by_ref().find(|(_, l)| *l == c).map(|(i, _)| slash + i))
        .collect();
    matched.map(|m| (Fit::Letters, m))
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
            let at = text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .position(|w| same_word(word, w))?;
            let hit = Hit {
                row,
                written: written(row),
                matched: Vec::new(),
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

    /// The offer for `line` with the cursor at its end.
    fn at_end(line: &str) -> Option<Offer> {
        offer(line, line.chars().count(), locale(Lang::Ru))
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
                    found.hits.iter().any(|h| h.row.line == row.line),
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
        assert_eq!(offer("/file attach x", 3, loc), None, "not the last word");
        assert!(offer("/settings", 3, loc).is_some(), "inside the last word");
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
            assert_eq!(hit.row.list_label(loc), label);
            let letters: Vec<char> = label.chars().collect();
            let drawn: String = hit.accents(label).into_iter().map(|i| letters[i]).collect();
            assert_eq!(drawn, accented, "{line:?}");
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
}
