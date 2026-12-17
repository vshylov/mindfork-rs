//! A text shown in the feed for reading — `/file view`, `/story view` — and the line of a
//! `save`, which names something and may say where it goes
//! (docs/research/file-view-and-story-text.md §3). Pure: the orchestrator finds the text,
//! the chat screen draws it.

use crate::entities::attachment::{excerpt, handle_number};

/// How much of a text the feed takes, in the estimator's tokens (UTF-8 bytes / 4, so
/// 400 KB): the beginning up to it is shown, and the rest is named with the command that
/// writes it out.
///
/// The feed walks every block's rows on each frame and scrolls by a `u16` of them, so a
/// file of megabytes cannot go in whole. Measured on a debug build
/// (docs/research/file-view-and-story-text.md §3.1): at 400 KB a frame costs 11 ms and the
/// first one, which renders the text, 0.12 s for markdown and 1.3 s for highlighted code.
pub const VIEW_TOKENS: usize = 100_000;

/// And how many of its lines: a file of one-character lines is short in bytes and long in
/// rows.
pub const VIEW_LINES: usize = 10_000;

/// How a viewed text is drawn, by what its name says it is (fork F3a).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ViewKind {
    /// Rendered, as a reply is.
    Markdown,
    /// Highlighted as `lang`.
    Code { lang: String },
    /// As it stands, its line breaks kept.
    Plain,
}

impl ViewKind {
    /// What a file called `name` is drawn as. Only an extension decides: a page's title is
    /// an attachment's name too, and one called `Go` is not a program.
    pub fn of_name(name: &str) -> Self {
        let ext = std::path::Path::new(name)
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_ascii_lowercase);
        match ext.as_deref() {
            Some("md" | "markdown") => Self::Markdown,
            Some(ext) if crate::shared::markdown::highlights(ext) => {
                Self::Code { lang: ext.into() }
            }
            _ => Self::Plain,
        }
    }
}

/// A text for the feed to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileView {
    /// What is shown, whatever it is called now: showing the same thing again moves its
    /// block instead of adding a copy.
    pub key: String,
    /// The name its header carries.
    pub name: String,
    /// What the header says after the name: the size, the chapters there are.
    pub detail: String,
    pub text: String,
    pub kind: ViewKind,
    /// The text goes on past what is shown ([`VIEW_TOKENS`], [`VIEW_LINES`]): the command that writes all
    /// of it, which is the way to the rest.
    pub cut: Option<String>,
}

impl FileView {
    /// `text` as the feed can draw it: cut on a line to what it takes, line endings
    /// made one, a tab four spaces, and the characters a terminal would act on left out.
    /// `save` — the command that writes the whole text out.
    pub fn new(
        key: String,
        name: String,
        detail: String,
        text: &str,
        kind: ViewKind,
        save: String,
    ) -> Self {
        let shown = first_lines(excerpt(text, VIEW_TOKENS), VIEW_LINES);
        Self {
            key,
            name,
            detail,
            text: drawable(shown),
            kind,
            cut: (shown.len() < text.len()).then_some(save),
        }
    }
}

/// The first `lines` lines of `text`, the break after the last of them included.
fn first_lines(text: &str, lines: usize) -> &str {
    match text.match_indices('\n').nth(lines.saturating_sub(1)) {
        Some((at, _)) => &text[..=at],
        None => text,
    }
}

fn drawable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push('\n');
            }
            '\n' => out.push('\n'),
            '\t' => out.push_str("    "),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// What the line of a `save` says: the thing it names, and where to write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveLine {
    pub target: String,
    /// `None` — under its own name, in the folder the application was started in.
    pub path: Option<String>,
}

/// Splits the line after `save` into the thing it names and the path. Both may hold
/// spaces, so the line cannot say where one ends — what it may name can: `names` answers
/// whether a text reaches anything (docs/research/file-view-and-story-text.md §3.2).
///
/// 1. A quoted first part is the name, when it is one.
/// 2. `#N`, or `N` alone, is the name whether or not there is such a number: the refusal
///    then answers with the numbers there are.
/// 3. Otherwise the longest run of leading words that names something.
///
/// `None` — nothing at the line's start names anything.
pub fn split_save(line: &str, names: impl Fn(&str) -> bool) -> Option<SaveLine> {
    let (target, rest) = split_name(line.trim(), names)?;
    Some(SaveLine {
        target,
        path: whole_path(rest),
    })
}

/// The name a line starts with, by the rules of [`split_save`], and what follows it as
/// typed. `line` starts with its first word.
pub fn split_name(line: &str, names: impl Fn(&str) -> bool) -> Option<(String, &str)> {
    if line.starts_with(['"', '\'']) {
        // What is in the quotes is one thing, whatever its words are: `"2 parts.md"` is
        // not the second file.
        let (quoted, rest) = quoted_head(line)?;
        return names(quoted).then(|| (quoted.to_string(), rest));
    }
    // Where each word ends, so that the path keeps its own spacing.
    let ends: Vec<usize> = line
        .split_whitespace()
        .map(|word| word.as_ptr() as usize - line.as_ptr() as usize + word.len())
        .collect();
    let first = &line[..*ends.first()?];
    if handle_number(first).is_some() {
        return Some((first.to_string(), &line[first.len()..]));
    }
    ends.iter().rev().find_map(|&end| {
        let head = line[..end].split_whitespace().collect::<Vec<_>>().join(" ");
        names(&head).then(|| (head, &line[end..]))
    })
}

/// The path a line that names nothing is: all of it, without its quotes.
pub fn whole_path(line: &str) -> Option<String> {
    crate::features::slash::argument(&[line])
}

/// The text inside the quotes a line opens with, and what follows them.
fn quoted_head(line: &str) -> Option<(&str, &str)> {
    let quote = line.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    line[1..].split_once(quote)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_s_extension_decides_how_it_is_drawn() {
        for (name, kind) in [
            ("простой-турист — глава 1.md", ViewKind::Markdown),
            ("NOTES.MARKDOWN", ViewKind::Markdown),
            ("main.RS", ViewKind::Code { lang: "rs".into() }),
            (
                "totals.json",
                ViewKind::Code {
                    lang: "json".into(),
                },
            ),
            ("memo.txt", ViewKind::Plain),
            ("report.pdf", ViewKind::Plain),
            // A fetched page's title, and a language's name with no extension.
            ("Vectors — V Documentation", ViewKind::Plain),
            ("Go", ViewKind::Plain),
            ("Version 2. The end", ViewKind::Plain),
        ] {
            assert_eq!(ViewKind::of_name(name), kind, "{name}");
        }
    }

    fn view(text: &str) -> FileView {
        let save = "/file save #1".into();
        FileView::new(
            "k".into(),
            "n".into(),
            "d".into(),
            text,
            ViewKind::Plain,
            save,
        )
    }

    #[test]
    fn a_viewed_text_holds_nothing_a_terminal_acts_on() {
        let shown = view("a\r\nb\rc\n\td\x1b[31me\u{7}\0");
        assert_eq!(shown.text, "a\nb\nc\n    d[31me");
        assert_eq!(shown.cut, None);
    }

    #[test]
    fn a_text_over_the_cap_is_cut_on_a_line_and_says_so() {
        let line = format!("{}\n", "двадцать букв тексту ".repeat(10));
        let text = line.repeat(VIEW_TOKENS * 4 / line.len() + 10);
        let shown = view(&text);
        assert_eq!(shown.cut.as_deref(), Some("/file save #1"));
        assert!(shown.text.len() <= VIEW_TOKENS * 4);
        assert!(shown.text.len() > VIEW_TOKENS * 4 - 2 * line.len());
        assert!(shown.text.ends_with('\n'), "the cut falls between lines");
        assert!(text.starts_with(&shown.text));
    }

    #[test]
    fn a_text_of_short_lines_is_cut_by_their_number() {
        let shown = view(&"1\n".repeat(VIEW_LINES + 1));
        assert_eq!(shown.text.lines().count(), VIEW_LINES);
        assert!(shown.cut.is_some());
        let whole = view(&"1\n".repeat(VIEW_LINES));
        assert_eq!(whole.text.lines().count(), VIEW_LINES);
        assert_eq!(whole.cut, None);
    }

    /// The files of a chat with a story in it, and one whose name is the beginning of
    /// another's.
    fn names(target: &str) -> bool {
        [
            "простой-турист — глава 1.md",
            "простой-турист — глава 2.md",
            "notes",
            "notes of may",
        ]
        .contains(&target)
    }

    fn split(line: &str) -> Option<(String, Option<String>)> {
        split_save(line, names).map(|l| (l.target, l.path))
    }

    fn says(target: &str, path: Option<&str>) -> Option<(String, Option<String>)> {
        Some((target.to_string(), path.map(str::to_string)))
    }

    #[test]
    fn a_save_line_splits_where_the_name_ends() {
        let chapter = "простой-турист — глава 1.md";
        // The name alone, and the name with a path, spaces and all.
        assert_eq!(split(chapter), says(chapter, None));
        assert_eq!(
            split(&format!("{chapter} D:\\Мои  рассказы\\глава.md")),
            says(chapter, Some("D:\\Мои  рассказы\\глава.md"))
        );
        // Quoted, both halves or either.
        assert_eq!(
            split(&format!("\"{chapter}\" \"out dir/a.md\"")),
            says(chapter, Some("out dir/a.md"))
        );
        assert_eq!(
            split(&format!("'{chapter}' a.md")),
            says(chapter, Some("a.md"))
        );
        // The longest name wins over the one it begins with.
        assert_eq!(
            split("notes of may x.md"),
            says("notes of may", Some("x.md"))
        );
        assert_eq!(split("notes of june.md"), says("notes", Some("of june.md")));
    }

    #[test]
    fn a_number_is_the_name_whether_or_not_there_is_such_a_file() {
        assert_eq!(split("#2 a b.md"), says("#2", Some("a b.md")));
        assert_eq!(split("2"), says("2", None));
        assert_eq!(split("#40 a.md"), says("#40", Some("a.md")));
    }

    #[test]
    fn a_line_that_names_nothing_is_not_split() {
        for line in [
            "",
            "   ",
            "other.md a.md",
            "\"no such\" a.md",
            "\"unclosed",
            "\"2 parts.md\"",
        ] {
            assert_eq!(split(line), None, "{line:?}");
        }
        assert_eq!(
            whole_path(" \"my story.md\" ").as_deref(),
            Some("my story.md")
        );
        assert_eq!(whole_path("  "), None);
    }
}
