//! Parses the `/story` slash-command — a chat's stories as whole texts
//! (docs/research/file-view-and-story-text.md §3.3, spec §9.16). Pure, like
//! [`super::file_command`]; which story a line names is the orchestrator's to say, since it
//! alone has the list.
//!
//! The story tools are the assistant's and these are the person's: they read what is
//! written, start nothing and change nothing, so they do not ask whether the tools are on.

use super::slash::{Head, argument, head};
use crate::shared::i18n::Locale;

/// A recognized `/story` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoryCommand {
    /// The chat's stories: `/story`, `/story list`.
    List,
    /// The whole text in the feed. `None` — the chat's only story.
    View { target: Option<String> },
    /// The whole text in a file. The line after `save` as typed, possibly empty: a name, a
    /// path, both or neither ([`split_save`](super::file_view::split_save)).
    Save { line: String },
}

/// `None` — not a `/story` command; `Some(Err)` — one with a subcommand there is not.
pub fn parse(input: &str, loc: &Locale) -> Option<Result<StoryCommand, String>> {
    let (sub, rest) = match head(input, "story")? {
        Head::Bare => return Some(Ok(StoryCommand::List)),
        Head::Sub { sub, rest } => (sub, rest),
    };
    Some(match sub.to_ascii_lowercase().as_str() {
        "list" => Ok(StoryCommand::List),
        "view" => Ok(StoryCommand::View {
            target: argument(&rest),
        }),
        "save" => Ok(StoryCommand::Save {
            line: super::slash::tail(input, 2).to_string(),
        }),
        _ => Err(loc.tf(
            "ui.story.err.unknown_subcommand",
            &[("sub", sub), ("usage", loc.t("ui.story.usage"))],
        )),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::i18n::{Lang, locale};

    fn ok(input: &str) -> StoryCommand {
        parse(input, locale(Lang::Ru))
            .unwrap_or_else(|| panic!("{input:?} was not recognized"))
            .unwrap_or_else(|e| panic!("{input:?} did not parse: {e}"))
    }

    #[test]
    fn the_grammar() {
        let save = |line: &str| StoryCommand::Save { line: line.into() };
        let view = |target: Option<&str>| StoryCommand::View {
            target: target.map(str::to_string),
        };
        for (input, command) in [
            ("/story", StoryCommand::List),
            ("  /STORY List ", StoryCommand::List),
            ("/story view", view(None)),
            ("/story view #2", view(Some("#2"))),
            (
                "/story view \"Простой турист\"",
                view(Some("Простой турист")),
            ),
            ("/story save", save("")),
            (
                "/story Save  Простой турист  D:\\мои  книги ",
                save("Простой турист  D:\\мои  книги"),
            ),
        ] {
            assert_eq!(ok(input), command, "{input:?}");
        }
        for text in ["/stories", "tell me a /story", "story view", ""] {
            assert_eq!(parse(text, locale(Lang::Ru)), None, "{text:?}");
        }
    }

    #[test]
    fn an_unknown_subcommand_is_answered_in_every_language() {
        for &lang in Lang::ALL {
            let Some(Err(msg)) = parse("/story print", locale(lang)) else {
                panic!("a report in {lang:?}");
            };
            assert!(!msg.contains(['{', '}']), "{msg}");
            assert!(
                msg.contains("print") && msg.contains("/story save"),
                "{msg}"
            );
        }
    }
}
