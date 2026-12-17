//! The catalogue of the typed commands: every command and subcommand once, with the
//! label and the description the person reads and what may follow it.
//!
//! Two things are drawn from it: the help's "Commands" tab
//! (`widgets::help_dialog::command_rows`) and the completion of a command while it is
//! typed ([`super::command_completion`]). Before it the commands were written down in
//! four places, and two of them had drifted once (docs/research/command-completion.md
//! §2.1, §3.8).
//!
//! **It does not parse.** What a line *is* stays with the parsers, which
//! [`classify`] asks in the order `Enter` dispatches them; the catalogue only names what
//! they take. The tests at the bottom hold the two together: every row, its argument
//! filled in, is taken by a parser without an error, and every subcommand a usage line
//! names has a row.
//!
//! The registry's commands are read from [`super::ui_command::COMMANDS`], not repeated.

use std::sync::OnceLock;

use crate::shared::i18n::Locale;

use super::ui_command::{Arity, COMMANDS};

/// What may follow a row's words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    /// Nothing.
    End,
    /// One of the words the catalogue has under this row, and nothing else.
    Word { needed: bool },
    /// Anything: a path, a name, a title, a number. The words the catalogue has under
    /// this row (`/system reset`) are offered beside it.
    Text { needed: bool },
}

/// Where a row is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// The help tab and the list.
    Both,
    /// The list alone: a family's own word (`/file`), and a word its command's row in
    /// the help already describes (`/self clear`).
    List,
    /// The help tab alone: a command the help lists twice, once beside what it is about.
    Help,
}

/// One command or subcommand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    /// The words from the start, as they are written into the box: `/file attach`.
    pub line: &'static str,
    /// The other spellings of the same command (`/retry` of `/regen`).
    pub also: &'static [&'static str],
    /// The label the help shows: a literal, or a `ui.*` key where it names an argument.
    label: &'static str,
    /// The description (a `ui.*` key).
    description: &'static str,
    pub tail: Tail,
    place: Place,
}

impl Row {
    /// The label and the description as the help table takes them.
    pub fn help(&self) -> (&'static str, &'static str) {
        (self.label, self.description)
    }

    /// The last of the row's words: what completing it writes.
    pub fn word(&self) -> &'static str {
        self.line.rsplit(' ').next().unwrap_or(self.line)
    }

    /// The label the list shows: the row's own words and the arguments its help label
    /// names. The help gives one row to neighbours that read together
    /// (`/tts pause · resume`, `/project build-cmd`); the list gives each its own.
    pub fn list_label(&self, loc: &Locale) -> String {
        let label = if self.label.starts_with("ui.") {
            loc.t(self.label)
        } else {
            self.label
        };
        if !self.also.is_empty() {
            return label.to_string();
        }
        match label.find(['<', '[']) {
            Some(at) => format!("{} {}", self.line, &label[at..]),
            None => self.line.to_string(),
        }
    }

    /// The description, in the interface language.
    pub fn description<'a>(&self, loc: &'a Locale) -> &'a str {
        loc.t(self.description)
    }

    /// The command this row belongs to: its first word.
    fn head(&self) -> &'static str {
        self.line.split(' ').next().unwrap_or(self.line)
    }

    /// Why the command cannot run now (a `ui.*` key); `None` — it can. Both refusals are
    /// also the code's, with a note; here they are said before the command is run.
    pub fn refused(&self, transcript: bool, replying: bool) -> Option<&'static str> {
        if transcript && refused_in_transcript(self.head()) {
            return Some("ui.complete.not_in_transcript");
        }
        (replying && NOT_DURING_REPLY.contains(&self.head()))
            .then_some("ui.complete.not_during_reply")
    }
}

/// The commands a sub-agent transcript refuses — those that would change the
/// conversation or its environment (spec §11.2).
const NOT_IN_TRANSCRIPT: &[&str] = &[
    "/compact",
    "/continue",
    "/file",
    "/image",
    "/project",
    "/story",
    "/regen",
    "/retry",
    "/takeback",
    "/fork",
    "/branch",
    "/edit",
    "/impersonate",
    "/clone",
];

/// The commands that answer *not while a reply is being written* whatever their argument.
const NOT_DURING_REPLY: &[&str] = &[
    "/regen",
    "/takeback",
    "/fork",
    "/branch",
    "/edit",
    "/continue",
    "/impersonate",
];

/// Whether an open sub-agent transcript refuses the command `head` (lower case, with
/// its slash).
pub fn refused_in_transcript(head: &str) -> bool {
    NOT_IN_TRANSCRIPT.contains(&head)
}

/// What a line typed into the box is to `Enter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// Not a command: it is sent.
    Message,
    /// A command, with a word or an argument missing or wrong: a note answers it.
    Malformed,
    /// A command that runs as it stands.
    Runs,
}

/// Asks every parser, in the order the chat dispatches them
/// (`ChatScreen::COMMAND_PARSERS`), what `line` is. One pure list for everything that
/// has to know before `Enter`: the colour of the box, the spellcheck, the completion.
pub fn classify(line: &str, loc: &Locale) -> Reading {
    fn of<T, E>(parsed: Option<Result<T, E>>) -> Option<bool> {
        parsed.map(|p| p.is_ok())
    }
    let runs = of(super::rag_command::parse(line, loc))
        .or_else(|| of(super::reindex_command::parse(line, loc)))
        .or_else(|| of(super::compact_command::parse(line, loc)))
        .or_else(|| of(super::project_command::parse(line, loc)))
        .or_else(|| of(super::file_command::parse(line, loc)))
        .or_else(|| of(super::story_command::parse(line, loc)))
        .or_else(|| of(super::image_command::parse(line, loc)))
        .or_else(|| of(super::tts_command::parse(line)))
        .or_else(|| of(super::ui_command::parse(line, loc)))
        .or_else(|| of(super::profile_command::parse(line, loc)))
        .or_else(|| of(super::impersonation_command::parse(line, loc)))
        .or_else(|| of(super::export_command::parse(line, loc)))
        .or_else(|| of(super::exit_command::parse(line, loc)));
    match runs {
        None => Reading::Message,
        Some(false) => Reading::Malformed,
        Some(true) => Reading::Runs,
    }
}

const WORD: Tail = Tail::Word { needed: true };
const WORD_OR_NOT: Tail = Tail::Word { needed: false };
const TEXT: Tail = Tail::Text { needed: true };
const TEXT_OR_NOT: Tail = Tail::Text { needed: false };

/// A row of the help tab and of the list.
const fn row(
    line: &'static str,
    label: &'static str,
    description: &'static str,
    tail: Tail,
) -> Row {
    Row {
        line,
        also: &[],
        label,
        description,
        tail,
        place: Place::Both,
    }
}

/// A row of the list alone.
const fn word(
    line: &'static str,
    label: &'static str,
    description: &'static str,
    tail: Tail,
) -> Row {
    Row {
        place: Place::List,
        ..row(line, label, description, tail)
    }
}

/// The commands with parsers of their own, in the help tab's order: attachments first —
/// they are what a person reaches for while writing a message (docs/file-attachments.md
/// §4.8). The registry's follow ([`rows`]), and the way out closes the list.
///
/// Hand-aligned like the registry, and for its reason: a table reads as a table.
#[rustfmt::skip]
const OWN: &[Row] = &[
    word("/file", "/file", "ui.complete.file", WORD),
    row("/file attach", "ui.help.k.file_attach", "ui.help.file_attach", TEXT),
    row("/file remove", "ui.help.k.file_remove", "ui.help.file_remove", TEXT),
    row("/file list", "/file list", "ui.help.file_list", Tail::End),
    row("/file view", "ui.help.k.file_view", "ui.help.file_view", TEXT),
    row("/file save", "ui.help.k.file_save", "ui.help.file_save", TEXT),
    row("/file open", "ui.help.k.file_open", "ui.help.file_open", TEXT),
    row("/file folder", "/file folder", "ui.help.file_folder", Tail::End),
    // Images sit right after the files: the same verbs and the same `#N` addressing, but
    // staged for the **next message** rather than pinned to the chat — the descriptions
    // carry that difference (spec §9.10).
    word("/image", "/image", "ui.complete.image", WORD),
    row("/image attach", "ui.help.k.image_attach", "ui.help.image_attach", TEXT),
    row("/image remove", "ui.help.k.image_remove", "ui.help.image_remove", TEXT),
    row("/image list", "/image list", "ui.help.image_list", Tail::End),
    // Listed as a command, not only as `Ctrl+V`: whether that key ever reaches the app is
    // the terminal's decision (Windows Terminal binds it to its own paste), and an image on
    // the clipboard produces no text for the terminal to inject.
    row("/image paste", "ui.help.k.image_paste", "ui.help.image_paste", TEXT_OR_NOT),
    // The person's own road to the picture slot (spec §9.15): what it draws is staged like
    // a pasted picture, and kept in the chat's files besides.
    row("/image generate", "ui.help.k.image_generate", "ui.help.image_generate", TEXT),
    // A project is the third thing attached to *this chat*, after files and images — and
    // the only one the assistant reaches through tools rather than the prompt (spec §9.12).
    word("/project", "/project", "ui.complete.project", WORD),
    row("/project attach", "ui.help.k.project_attach", "ui.help.project_attach", TEXT),
    row("/project detach", "/project detach", "ui.help.project_detach", Tail::End),
    row("/project status", "/project status", "ui.help.project_status", Tail::End),
    // The command slots: a project the assistant can only read is half the feature, and
    // these are the only way to give it the other half. One row of the help for the three.
    row("/project build-cmd", "ui.help.k.project_cmd", "ui.help.project_cmd", TEXT_OR_NOT),
    word("/project run-cmd", "ui.help.k.project_cmd", "ui.complete.project_run", TEXT_OR_NOT),
    word("/project test-cmd", "ui.help.k.project_cmd", "ui.complete.project_test", TEXT_OR_NOT),
    row("/project clear", "ui.help.k.project_clear", "ui.help.project_clear", WORD),
    word("/project clear build", "/project clear build", "ui.complete.clear_build", Tail::End),
    word("/project clear run", "/project clear run", "ui.complete.clear_run", Tail::End),
    word("/project clear test", "/project clear test", "ui.complete.clear_test", Tail::End),
    // The other half of what the editing tools promise: they change a file without asking,
    // and this is where the user sees what changed and puts any of it back (spec §9.12).
    // The command itself is the registry's.
    Row { place: Place::Help, ..row("/changes", "/changes", "ui.help.changes", Tail::End) },
    // A story the assistant wrote here is the chat's too, kept in chapters; these are it as
    // one text (spec §9.16).
    row("/story", "/story", "ui.help.story", WORD_OR_NOT),
    row("/story view", "ui.help.k.story_view", "ui.help.story_view", TEXT_OR_NOT),
    row("/story save", "ui.help.k.story_save", "ui.help.story_save", TEXT_OR_NOT),
    word("/rag", "/rag", "ui.complete.rag", WORD),
    row("/rag add", "ui.help.k.rag_add", "ui.help.rag_add", TEXT),
    row("/rag remove", "ui.help.k.rag_remove", "ui.help.rag_remove", TEXT),
    row("/rag list", "/rag list", "ui.help.rag_list", Tail::End),
    row("/rag rebuild", "/rag rebuild", "ui.help.rag_rebuild", Tail::End),
    // Sits next to the knowledge-base commands, but is deliberately top-level: it re-embeds
    // notes, attachments and every profile's base at once.
    row("/reindex", "/reindex", "ui.help.reindex", Tail::End),
    // Chat-scoped, unlike the two above — but still top-level, and it belongs with the
    // other "housekeeping" commands rather than among the attachments.
    row("/compact", "/compact", "ui.help.compact", Tail::End),
    row("/tts", "ui.help.k.tts", "ui.help.tts", TEXT_OR_NOT),
    row("/tts stop", "/tts stop", "ui.help.tts_stop", Tail::End),
    row("/tts pause", "/tts pause · resume", "ui.help.tts_pause", Tail::End),
    word("/tts resume", "/tts resume", "ui.complete.tts_resume", Tail::End),
    word("/tts all", "/tts all", "ui.complete.tts_all", Tail::End),
    // The profile family closes this table because the registry's rows follow it, and "the
    // screens" (`/settings`, `/self`) is where profiles belong — the two groups end up
    // adjacent. `/profile` keeps a parser of its own: a subcommand *and* an argument.
    row("/export", "ui.help.k.export", "ui.help.cmd_export", TEXT_OR_NOT),
    word("/export md", "/export md", "ui.complete.export_md", TEXT_OR_NOT),
    word("/export json", "/export json", "ui.complete.export_json", TEXT_OR_NOT),
    word("/profile", "/profile", "ui.complete.profile", WORD),
    row("/profile list", "/profile list", "ui.help.cmd_profile_list", Tail::End),
    row("/profile new", "ui.help.k.profile_new", "ui.help.cmd_profile_new", TEXT_OR_NOT),
    row("/profile fork", "ui.help.k.profile_fork", "ui.help.cmd_profile_fork", TEXT_OR_NOT),
    row("/profile delete", "ui.help.k.profile_delete", "ui.help.cmd_profile_delete", TEXT),
    // The profile's two text fields (stage 3) — editable without the settings screen, the
    // reserved word `clear` removing a value.
    row("/profile system", "ui.help.k.profile_system", "ui.help.cmd_profile_system", TEXT_OR_NOT),
    word("/profile system clear", "/profile system clear", "ui.complete.profile_system_clear", Tail::End),
    row("/profile greeting", "ui.help.k.profile_greeting", "ui.help.cmd_profile_greeting", TEXT_OR_NOT),
    word("/profile greeting clear", "/profile greeting clear", "ui.complete.profile_greeting_clear", Tail::End),
    // The impersonation profiles (the user personas, spec §11.8) — the same family one list
    // over, `/impersonation use` being the link the assistant profile keeps
    // (docs/history/commands-stage3.md §3.3).
    word("/impersonation", "/impersonation", "ui.complete.impersonation", WORD),
    row("/impersonation list", "/impersonation list", "ui.help.cmd_imp_list", Tail::End),
    row("/impersonation new", "ui.help.k.imp_new", "ui.help.cmd_imp_new", TEXT_OR_NOT),
    row("/impersonation delete", "ui.help.k.imp_delete", "ui.help.cmd_imp_delete", TEXT),
    row("/impersonation use", "ui.help.k.imp_use", "ui.help.cmd_imp_use", TEXT),
    word("/impersonation use default", "/impersonation use default", "ui.complete.imp_default", Tail::End),
    row("/impersonation system", "ui.help.k.imp_system", "ui.help.cmd_imp_system", TEXT_OR_NOT),
    word("/impersonation system clear", "/impersonation system clear", "ui.complete.imp_clear", Tail::End),
];

/// The words the registry's commands take, each with a description of its own: the
/// registry names the closed sets ([`Arity::Subcommand`]) and describes the command as a
/// whole. The words of `/tasks stop` are the screen's table
/// (`screens::chat::commands::TASK_KINDS`), held to these by a test there.
#[rustfmt::skip]
const REGISTRY_WORDS: &[Row] = &[
    word("/self clear", "/self clear", "ui.complete.self_clear", Tail::End),
    word("/tasks stop", "/tasks stop", "ui.complete.tasks_stop", WORD_OR_NOT),
    word("/tasks stop reflection", "/tasks stop reflection", "ui.tasks.app.reflection", Tail::End),
    word("/tasks stop notes", "/tasks stop notes", "ui.tasks.app.consolidation", Tail::End),
    word("/tasks stop self", "/tasks stop self", "ui.tasks.app.self_consolidation", Tail::End),
    word("/tasks stop compact", "/tasks stop compact", "ui.tasks.app.compaction", Tail::End),
    word("/tasks stop all", "/tasks stop all", "ui.complete.tasks_stop_all", Tail::End),
    word("/copy first", "/copy first [N]", "ui.complete.copy_first", TEXT_OR_NOT),
    word("/copy last", "/copy last [N]", "ui.complete.copy_last", TEXT_OR_NOT),
    word("/system reset", "/system reset", "ui.complete.system_reset", Tail::End),
    word("/system clear", "/system clear", "ui.complete.system_clear", Tail::End),
    word("/bridge pair", "/bridge pair", "ui.complete.bridge_pair", Tail::End),
    word("/bridge unpair", "/bridge unpair", "ui.complete.bridge_unpair", Tail::End),
    word("/subagents expand", "/subagents expand", "ui.complete.subagents_expand", Tail::End),
    word("/subagents collapse", "/subagents collapse", "ui.complete.subagents_collapse", Tail::End),
    word("/subagents stop", "/subagents stop [n]", "ui.complete.subagents_stop", TEXT_OR_NOT),
];

/// The way out closes the list, whatever stands in front of it: the typed route for
/// terminals that keep `Ctrl+Q` and `F10` for themselves (VS Code's integrated one binds
/// both). Same reasoning as `/image paste`.
const WAY_OUT: Row = Row {
    also: &["/quit"],
    ..row("/exit", "/exit · /quit", "ui.help.exit", Tail::End)
};

/// Every row, in the order the help and the list show them.
pub fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let registry = COMMANDS.iter().map(|spec| Row {
            line: spec.aliases[0],
            also: &spec.aliases[1..],
            label: spec.label,
            description: spec.description,
            tail: match spec.arity {
                Arity::None => Tail::End,
                Arity::Optional => TEXT_OR_NOT,
                Arity::Required => TEXT,
                Arity::Subcommand(_) => WORD_OR_NOT,
            },
            place: Place::Both,
        });
        OWN.iter()
            .copied()
            .chain(registry)
            .chain(REGISTRY_WORDS.iter().copied())
            .chain(std::iter::once(WAY_OUT))
            .collect()
    })
}

/// The help tab's rows.
pub fn help_rows() -> impl Iterator<Item = &'static Row> {
    rows().iter().filter(|r| r.place != Place::List)
}

/// The list's rows.
pub fn list_rows() -> impl Iterator<Item = &'static Row> {
    rows().iter().filter(|r| r.place != Place::Help)
}

/// The rows one word past `line`; the commands themselves for an empty one.
pub fn under(line: &str) -> impl Iterator<Item = &'static Row> {
    list_rows().filter(move |r| {
        let word = if line.is_empty() {
            Some(r.line)
        } else {
            r.line
                .strip_prefix(line)
                .and_then(|rest| rest.strip_prefix(' '))
        };
        word.is_some_and(|w| !w.contains(' '))
    })
}

/// The row whose words `line` is, in any spelling and case, whatever the spacing.
pub fn find(line: &str) -> Option<&'static Row> {
    let words: Vec<String> = line.split_whitespace().map(str::to_lowercase).collect();
    let (head, rest) = words.split_first()?;
    let command = list_rows().find(|r| r.line == head || r.also.contains(&head.as_str()))?;
    if rest.is_empty() {
        return Some(command);
    }
    let line = format!("{} {}", command.line, rest.join(" "));
    list_rows().find(|r| r.line == line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::i18n::{Lang, locale};

    /// `row` with an argument where it needs one, as a person would finish it.
    fn filled(row: &Row) -> String {
        match row.tail {
            Tail::End | Tail::Word { needed: false } | Tail::Text { needed: false } => {
                row.line.to_string()
            }
            Tail::Text { needed: true } => format!("{} something", row.line),
            Tail::Word { needed: true } => under(row.line)
                .next()
                .map(filled)
                .unwrap_or_else(|| panic!("{} needs a word and the catalogue has none", row.line)),
        }
    }

    /// The catalogue against the parsers: what it offers runs, in every spelling — and a
    /// row that says it needs an argument is refused without one, so the list neither
    /// promises a line that answers with the usage nor waits for a word nobody needs.
    #[test]
    fn every_row_is_taken_by_a_parser() {
        for &lang in Lang::ALL {
            let loc = locale(lang);
            for row in rows() {
                let line = filled(row);
                assert_eq!(classify(&line, loc), Reading::Runs, "{line:?} ({lang:?})");
                let needs = matches!(
                    row.tail,
                    Tail::Word { needed: true } | Tail::Text { needed: true }
                );
                let bare = if needs {
                    Reading::Malformed
                } else {
                    Reading::Runs
                };
                assert_eq!(classify(row.line, loc), bare, "{:?} bare", row.line);
                for also in row.also {
                    assert_eq!(classify(also, loc), bare, "{also:?}");
                }
            }
        }
    }

    /// A closed set is closed: a word the catalogue does not have under the row is
    /// refused by the parser. Where the parser takes any word and the command answers
    /// for it (`/tasks stop <kind>`), the set is the command's to close.
    #[test]
    fn a_closed_set_is_closed_in_the_parser_too() {
        let loc = locale(Lang::En);
        for row in list_rows().filter(|r| matches!(r.tail, Tail::Word { .. })) {
            assert!(under(row.line).next().is_some(), "{}: no words", row.line);
            if row.line == "/tasks stop" {
                continue;
            }
            let line = format!("{} nonsense", row.line);
            assert_eq!(classify(&line, loc), Reading::Malformed, "{line:?}");
        }
    }

    /// The other direction, as far as it can be seen: a subcommand added to a parser and
    /// to nothing else is at least in its usage line, which names them all.
    #[test]
    fn every_word_a_usage_line_names_has_a_row() {
        let loc = locale(Lang::En);
        let mut seen = 0;
        for (head, usage) in [
            ("/file", "ui.file.usage"),
            ("/image", "ui.image.usage"),
            ("/project", "ui.project.usage"),
            ("/story", "ui.story.usage"),
            ("/rag", "ui.rag.usage"),
            ("/profile", "ui.profile.usage"),
            ("/impersonation", "ui.imp.usage"),
        ] {
            let usage = loc.t(usage);
            let usage = usage.strip_prefix("usage: ").unwrap_or(usage);
            for part in usage.split([' ', '|']).map(str::trim) {
                let word =
                    !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c == '-');
                // A flag, and the slots of `clear`, which have a row under it.
                if !word || part.starts_with('-') {
                    continue;
                }
                let known = list_rows()
                    .any(|r| r.line.starts_with(head) && r.line.split(' ').any(|w| w == part));
                assert!(
                    known,
                    "{head}: the usage names {part:?}, the catalogue does not"
                );
                seen += 1;
            }
        }
        assert!(seen > 30, "the usage lines were not read: {seen} words");
    }

    /// The registry's closed sets are the words listed under its rows.
    #[test]
    fn the_registrys_words_are_the_ones_listed() {
        for spec in COMMANDS {
            let listed: Vec<&str> = under(spec.aliases[0]).map(Row::word).collect();
            match spec.arity {
                Arity::Subcommand(words) => assert_eq!(listed, words, "{}", spec.aliases[0]),
                // The reserved words of a command that takes a text.
                _ if spec.aliases[0] == "/system" => assert_eq!(listed, ["reset", "clear"]),
                _ => assert!(listed.is_empty(), "{}: {listed:?}", spec.aliases[0]),
            }
        }
    }

    /// No line stands in the catalogue twice for one reader, and the flags name commands
    /// that exist.
    #[test]
    fn the_rows_are_single_and_the_flags_name_commands() {
        let mut lines: Vec<&str> = list_rows().map(|r| r.line).collect();
        let all = lines.len();
        lines.sort_unstable();
        lines.dedup();
        assert_eq!(lines.len(), all, "a line listed twice");
        for head in NOT_IN_TRANSCRIPT.iter().chain(NOT_DURING_REPLY) {
            assert!(find(head).is_some(), "{head} is no command");
        }
    }

    /// The list names each command by its own words, whatever the help puts in one row.
    #[test]
    fn a_label_is_the_rows_own_words_and_the_helps_arguments() {
        let loc = locale(Lang::En);
        for (line, label) in [
            ("/file", "/file"),
            ("/file view", "/file view <name|#N>"),
            ("/rag add", "/rag add <path> [-r]"),
            ("/project test-cmd", "/project test-cmd [line]"),
            ("/project clear", "/project clear"),
            ("/tts pause", "/tts pause"),
            ("/tts", "/tts [N|all]"),
            ("/regen", "/regen · /retry"),
            ("/quit", "/exit · /quit"),
            ("/copy last", "/copy last [N]"),
        ] {
            let row = find(line).unwrap_or_else(|| panic!("no row for {line}"));
            assert_eq!(row.list_label(loc), label, "{line}");
        }
    }

    #[test]
    fn a_row_is_found_by_its_words_in_any_case_and_spacing() {
        assert_eq!(
            find(" /FILE  Attach ").map(|r| r.line),
            Some("/file attach")
        );
        assert_eq!(find("/retry").map(|r| r.line), Some("/regen"));
        for text in [
            "",
            "/",
            "/files",
            "/file nonsense",
            "file attach",
            "/retry now",
        ] {
            assert_eq!(find(text), None, "{text:?}");
        }
    }
}
