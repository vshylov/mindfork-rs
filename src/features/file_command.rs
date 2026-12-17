//! Parses chat file-attachment slash-commands in the input box
//! (`/file attach <path>`, `/file remove <name|#N>`, `/file list`,
//! `/file view <name|#N>`, `/file save <name|#N> [path]`,
//! `/file open <name|#N>`, `/file folder`). Pure,
//! testable logic: the chat screen calls it on send; a recognized command turns
//! into an intent, while an unrecognized string goes out as a regular message.
//! Error messages are localized in the interface language (axis B) — the caller
//! passes its `Locale`.
//!
//! [`FileProgress`] also lives here — the command-outcome type, defined in the
//! `features` layer so both `app` (emits events) and `screens` (renders notes)
//! can use it without breaking FSD's dependency direction (the same arrangement
//! as [`RagProgress`](super::rag_ingest::RagProgress)).
//!
//! See docs/file-attachments.md, spec §9.7.

use crate::entities::attachment::{AttachMode, AttachmentInfo};
use crate::features::file_view::FileView;
use crate::shared::i18n::Locale;

/// A recognized `/file` command.
#[derive(Debug, Clone, PartialEq)]
pub enum FileCommand {
    /// Attach a file to the current chat.
    Attach { path: String },
    /// Remove an attachment by display name, path, or `#N` position.
    Remove { target: String },
    /// Show what is attached to the current chat.
    List,
    /// Open one of the chat's files in the OS, by the handle `/file list` shows
    /// (fork F9, docs/history/sandbox-file-exchange.md §13 U1).
    Open { target: String },
    /// Open the chat's stored-files folder in the OS (`/file folder`).
    Folder,
    /// Show a file's text in the feed (docs/research/file-view-and-story-text.md §3.1).
    View { target: String },
    /// Write one of the chat's files to disk (§3.2). The line after `save` as typed: the
    /// name and the path may both hold spaces, and only the chat's list says where one
    /// ends ([`split_save`](crate::features::file_view::split_save)).
    Save { line: String },
}

/// Outcome of a `/file` command, for the feed note / status.
#[derive(Debug, Clone, PartialEq)]
pub enum FileProgress {
    /// A file was attached: its card + the chat's new inline total.
    Attached {
        info: AttachmentInfo,
        total_tokens: usize,
        /// The encoding the file was read in, when it was not UTF-8 — the note names it
        /// (docs/research/local-file-encoding.md F4b).
        read_as: Option<&'static str>,
    },
    /// An attachment was removed; `source` is set when another attachment had its name,
    /// so the note can say which one went.
    Removed {
        name: String,
        source: Option<String>,
    },
    /// A stored file's listing was dropped and our copy of it deleted
    /// (docs/history/sandbox-file-exchange.md §11 S11).
    RemovedStored { name: String },
    /// An attached document that kept its original went as one item: the attachment and
    /// our copy of the file, never the user's own (fork F8a, §12 T9).
    RemovedPair { name: String },
    /// Files a tool stored landed in the chat: their names and the folder they are in
    /// (§11 S7).
    Saved { names: Vec<String>, dir: String },
    /// `/file attach` kept the user's own file with the chat because its text is not the
    /// file — a binary (fork F8a, §12 T9). No attachment was made: the note says what can
    /// read it instead.
    StoredFile {
        name: String,
        bytes: u64,
        mime: String,
        dir: String,
    },
    /// The chat's files as one numbered list (`/file list`): attachments, then the stored
    /// files no attachment links, then the images its messages carry — the numbering
    /// `/file remove` takes and `python_exec` names (docs/history/sandbox-file-exchange.md §12 T2).
    /// All three empty — nothing attached, stored or shown. `dir` is the stored files'
    /// folder.
    Listed {
        items: Vec<AttachmentInfo>,
        stored: Vec<StoredInfo>,
        images: Vec<crate::entities::message_image::ImageInfo>,
        dir: String,
    },
    /// A file was handed to the desktop's handler (`/file open`, fork F9). The path is
    /// printed too, always: a launch that fails on the way is then one copy away from
    /// working (§13 U6).
    Opened { name: String, path: String },
    /// A folder was opened: the chat's own (`/file folder`), or — when `instead_of` is
    /// set — the folder of a file whose type is not one a handler may run (§13 U3).
    OpenedFolder {
        path: String,
        instead_of: Option<OpenedInstead>,
    },
    /// A text to show in the feed (`/file view`, `/story view`).
    Viewed(FileView),
    /// Something of the chat's was written to disk (`/file save`, `/story save`). `path` is
    /// absolute: a relative one answers "where?" with the question again.
    /// `detail` — what the reader should know about what was written, where there is
    /// something: a story that is not finished.
    Written {
        name: String,
        path: String,
        detail: Option<String>,
    },
    /// The chat's stories, numbered as `/story view` and `/story save` take them
    /// (docs/research/file-view-and-story-text.md §3.3).
    Stories(Vec<StoryLine>),
    /// Building the semantic index over a by-reference file is under way
    /// (a banner with a spinner; `done`/`total` are chunks).
    Indexing {
        name: String,
        done: usize,
        total: usize,
    },
    /// Building a file's index ended — the banner goes. Its outcome note
    /// ([`Self::Indexed`] / [`Self::IndexSkipped`]) may come later: for a file a
    /// tool attached mid-turn it is held until the file lands, so it never splits
    /// the streaming reply (docs/research/attachment-birth-turn.md G3).
    IndexEnded { name: String },
    /// The semantic index for a file is ready — `attachment_search` can reach it.
    Indexed { name: String, chunks: usize },
    /// No index was built (no embedder configured, or a write failed). Not an
    /// error: the pinned block and `attachment_read` keep working in full.
    IndexSkipped { name: String, reason: String },
    /// The command failed (no such file, undecodable content, no active chat…).
    Failed(String),
}

/// One story of `/story`'s list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoryLine {
    pub name: String,
    /// Which of its chapters there are, and what it waits for.
    pub state: String,
}

/// The file a folder stood in for ([`FileProgress::OpenedFolder`]), and who put it there.
///
/// The reason a type is refused is the same for everyone — the allowlist is by type — but
/// what the note may honestly *say* is not: "a file the assistant wrote could run under
/// its handler" is the reason for a call's `run.bat`, and untrue of a `.py` the user
/// attached themselves.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenedInstead {
    pub name: String,
    /// Written by a `python_exec` call — stored from `/w/out`, or adopted from the folder
    /// as one. `false` for the user's own file: an attachment, its kept original, an image.
    pub by_a_call: bool,
}

/// A stored file as `/file list` shows it (docs/history/sandbox-file-exchange.md §11 S11).
#[derive(Debug, Clone, PartialEq)]
pub struct StoredInfo {
    pub name: String,
    pub bytes: u64,
    pub mime: String,
    /// The chat lists a file its folder no longer holds.
    pub missing: bool,
}

/// Tries to parse an input string as a `/file` command.
///
/// - `None` — the string isn't a `/file` command (doesn't start with `/file`):
///   it should be sent as a regular message.
/// - `Some(Ok(cmd))` — a correct command.
/// - `Some(Err(msg))` — a `/file` command with a syntax error (a localized hint
///   in `msg`).
pub fn parse(input: &str, loc: &Locale) -> Option<Result<FileCommand, String>> {
    let mut tokens = input.split_whitespace();
    let first = tokens.next()?;
    if !first.eq_ignore_ascii_case("/file") {
        return None;
    }
    let Some(sub) = tokens.next() else {
        return Some(Err(loc.tf(
            "ui.file.err.missing_subcommand",
            &[("usage", loc.t("ui.file.usage"))],
        )));
    };
    let rest: Vec<&str> = tokens.collect();

    if sub.eq_ignore_ascii_case("attach") {
        match crate::features::slash::path(input, 2) {
            Some(path) => Some(Ok(FileCommand::Attach { path })),
            None => Some(Err(loc.tf(
                "ui.file.err.missing_path",
                &[("usage", loc.t("ui.file.usage"))],
            ))),
        }
    } else if sub.eq_ignore_ascii_case("remove") {
        // Only `remove`, never `delete` — the same wording decision RAG made
        // after users worried a command would delete the file from disk.
        match argument(&rest) {
            Some(target) => Some(Ok(FileCommand::Remove { target })),
            None => Some(Err(loc.tf(
                "ui.file.err.missing_target",
                &[("usage", loc.t("ui.file.usage"))],
            ))),
        }
    } else if sub.eq_ignore_ascii_case("list") {
        Some(Ok(FileCommand::List))
    } else if sub.eq_ignore_ascii_case("open") {
        // An argument's absence must not quietly change the target into the folder
        // (fork F9): `/file folder` is the command for that.
        match argument(&rest) {
            Some(target) => Some(Ok(FileCommand::Open { target })),
            None => Some(Err(loc.tf(
                "ui.file.err.missing_target",
                &[("usage", loc.t("ui.file.usage"))],
            ))),
        }
    } else if sub.eq_ignore_ascii_case("folder") {
        Some(Ok(FileCommand::Folder))
    } else if sub.eq_ignore_ascii_case("view") {
        Some(match argument(&rest) {
            Some(target) => Ok(FileCommand::View { target }),
            None => Err(missing_target(loc)),
        })
    } else if sub.eq_ignore_ascii_case("save") {
        let line = crate::features::slash::tail(input, 2);
        Some(match argument(&rest) {
            Some(_) => Ok(FileCommand::Save { line: line.into() }),
            None => Err(missing_target(loc)),
        })
    } else {
        Some(Err(loc.tf(
            "ui.file.err.unknown_subcommand",
            &[("sub", sub), ("usage", loc.t("ui.file.usage"))],
        )))
    }
}

fn missing_target(loc: &Locale) -> String {
    loc.tf(
        "ui.file.err.missing_target",
        &[("usage", loc.t("ui.file.usage"))],
    )
}

/// Joins the tokens after the subcommand into one argument: a path or name may
/// contain spaces, and surrounding quotes are stripped. `None` — nothing left.
fn argument(tokens: &[&str]) -> Option<String> {
    let joined = tokens.join(" ");
    let arg = joined.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    (!arg.is_empty()).then(|| arg.to_string())
}

/// A short human label for the attachment's mode (localized).
pub fn mode_label(mode: AttachMode, loc: &'static Locale) -> &'static str {
    match mode {
        AttachMode::Inline => loc.t("ui.file.mode.inline"),
        AttachMode::ByReference => loc.t("ui.file.mode.by_reference"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A reference locale (ru) for parse tests — the exact wording isn't
    /// asserted here (see `errors_are_localized_for_all_langs`), only the
    /// Ok/Err shape.
    fn ru() -> &'static Locale {
        crate::shared::i18n::locale(crate::shared::i18n::Lang::Ru)
    }

    fn attach(path: &str) -> Option<Result<FileCommand, String>> {
        Some(Ok(FileCommand::Attach { path: path.into() }))
    }

    #[test]
    fn non_file_input_is_none() {
        assert_eq!(parse("regular message", ru()), None);
        assert_eq!(parse("/rag add x", ru()), None);
        assert_eq!(parse("", ru()), None);
    }

    #[test]
    fn parses_attach_with_path() {
        assert_eq!(
            parse("/file attach d:\\dir\\notes.md", ru()),
            attach("d:\\dir\\notes.md")
        );
    }

    #[test]
    fn path_with_spaces_and_quotes() {
        assert_eq!(
            parse("/file attach C:\\Program Files\\a.txt", ru()),
            attach("C:\\Program Files\\a.txt")
        );
        assert_eq!(
            parse("/file attach \"d:\\my docs\\a.txt\"", ru()),
            attach("d:\\my docs\\a.txt")
        );
    }

    #[test]
    fn command_is_case_insensitive() {
        assert_eq!(parse("/FILE ATTACH d:\\x.txt", ru()), attach("d:\\x.txt"));
        assert_eq!(parse("/File List", ru()), Some(Ok(FileCommand::List)));
    }

    #[test]
    fn parses_remove_and_list() {
        assert_eq!(
            parse("/file remove notes.md", ru()),
            Some(Ok(FileCommand::Remove {
                target: "notes.md".into()
            }))
        );
        assert_eq!(
            parse("/file remove #2", ru()),
            Some(Ok(FileCommand::Remove {
                target: "#2".into()
            }))
        );
        assert_eq!(parse("/file list", ru()), Some(Ok(FileCommand::List)));
        // Extra tokens after `list` are ignored (it takes no argument).
        assert_eq!(
            parse("/file list everything", ru()),
            Some(Ok(FileCommand::List))
        );
    }

    #[test]
    fn parses_open_and_folder() {
        assert_eq!(
            parse("/file open #3", ru()),
            Some(Ok(FileCommand::Open {
                target: "#3".into()
            }))
        );
        assert_eq!(
            parse("/FILE Open \"my chart.png\"", ru()),
            Some(Ok(FileCommand::Open {
                target: "my chart.png".into()
            }))
        );
        assert_eq!(parse("/file folder", ru()), Some(Ok(FileCommand::Folder)));
        // `open` with nothing to open is an error, not the folder (fork F9).
        assert!(matches!(parse("/file open", ru()), Some(Err(_))));
    }

    #[test]
    fn parses_view_and_save() {
        assert_eq!(
            parse("/file view \"my notes.md\"", ru()),
            Some(Ok(FileCommand::View {
                target: "my notes.md".into()
            }))
        );
        // The line of a `save` is kept as typed, its quotes and its spacing: where the
        // name ends is the chat's to say.
        assert_eq!(
            parse("  /FILE  Save   #1  \"D:\\my  dir\\a.md\" ", ru()),
            Some(Ok(FileCommand::Save {
                line: "#1  \"D:\\my  dir\\a.md\"".into()
            }))
        );
        for empty in ["/file view", "/file save", "/file save \"\""] {
            assert!(matches!(parse(empty, ru()), Some(Err(_))), "{empty}");
        }
    }

    #[test]
    fn delete_is_not_a_command() {
        // `delete` is deliberately unsupported (see the parser's comment).
        assert!(matches!(parse("/file delete a.txt", ru()), Some(Err(_))));
    }

    #[test]
    fn errors_on_missing_parts() {
        assert!(matches!(parse("/file", ru()), Some(Err(_))));
        assert!(matches!(parse("/file attach", ru()), Some(Err(_))));
        assert!(matches!(parse("/file remove", ru()), Some(Err(_))));
        assert!(matches!(parse("/file purge x", ru()), Some(Err(_))));
    }

    /// Per-locale coverage (i18n gate discipline, docs/history/i18n-ui.md §3.5):
    /// every error path renders under EVERY built-in language with no
    /// unsubstituted `{…}` and, for `en`, with no Cyrillic leaking through from
    /// the ru default.
    #[test]
    fn errors_are_localized_for_all_langs() {
        for &lang in crate::shared::i18n::Lang::ALL {
            let loc = crate::shared::i18n::locale(lang);
            for input in [
                "/file",
                "/file attach",
                "/file remove",
                "/file open",
                "/file view",
                "/file save",
                "/file purge x",
            ] {
                let Some(Err(msg)) = parse(input, loc) else {
                    panic!("expected a syntax error for {input:?} in {lang:?}");
                };
                assert!(
                    !msg.contains('{') && !msg.contains('}'),
                    "unsubstituted placeholder in {lang:?}: {msg}"
                );
                if lang == crate::shared::i18n::Lang::En {
                    assert!(
                        !msg.chars().any(|c| ('\u{0400}'..='\u{04FF}').contains(&c)),
                        "Cyrillic leaked into the en message: {msg}"
                    );
                }
            }
            // Mode labels are localized too.
            for mode in [AttachMode::Inline, AttachMode::ByReference] {
                assert!(!mode_label(mode, loc).is_empty());
            }
        }
    }
}
