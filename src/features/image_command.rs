//! Parses the image slash-commands in the input box (`/image attach <path>`,
//! `/image remove <name|#N>`, `/image list`, `/image paste`, `/image generate
//! [ratio] <description>`). Pure, testable logic, mirroring
//! [`super::file_command`]: the chat screen calls it on send, a recognized command turns
//! into an intent, and an unrecognized string goes out as an ordinary message. Error
//! messages are in the interface language (axis B) — the caller passes its `Locale`.
//!
//! The surface deliberately matches `/file` — same verbs, same `#N` addressing, same
//! tri-state parse contract — but the **semantics differ**, and the messages say so: an
//! image is staged for the *next message* rather than pinned to the chat, so `remove`
//! only reaches something not yet sent (fork F1,
//! docs/research/multimodal-images.md).
//!
//! [`ImageProgress`] also lives here, in the `features` layer, so both `app` (emits
//! events) and `screens` (renders notes) can use it without breaking FSD's dependency
//! direction — the arrangement [`FileProgress`](super::file_command::FileProgress) uses.
//!
//! See spec §9.10.

use crate::entities::message_image::ImageInfo;
use crate::shared::i18n::Locale;
use crate::shared::image_gen::{Aspect, Spent};

/// A recognized `/image` command.
#[derive(Debug, Clone, PartialEq)]
pub enum ImageCommand {
    /// Stage an image for the next message.
    Attach { path: String },
    /// Unstage one by display name, path, or `#N` position.
    Remove { target: String },
    /// Show what is staged for the next message.
    List,
    /// Stage the image currently on the system clipboard.
    ///
    /// A command rather than only a hotkey because a hotkey cannot be relied on: the
    /// terminal, not the app, decides whether `Ctrl+V` is ever delivered — Windows
    /// Terminal binds it to its own paste and swallows it, and with an image on the
    /// clipboard there is no text to inject, so the app would see nothing at all. This
    /// route works everywhere. See spec §9.10.
    ///
    /// `name` is the person's own name for the picture (`/image paste <name>`,
    /// docs/research/pasted-image-names.md F7): free, on every engine, and with naming
    /// off — it becomes `clipboard/<name>.png`.
    Paste { name: Option<String> },
    /// Draw a picture with the picture slot's provider, keep it in the chat's
    /// files and stage it for the next message — the person's own road to the
    /// slot, with no model and no round (spec §9.15,
    /// docs/history/image-generation.md §6.5). A ratio the tool offers may lead
    /// the description: `/image generate 16:9 a fox in the snow`.
    Generate { prompt: String, aspect: Aspect },
}

/// Outcome of an `/image` command, for the feed note / status chip.
#[derive(Debug, Clone, PartialEq)]
pub enum ImageProgress {
    /// An image was staged: its card + how many are now staged.
    Attached { info: ImageInfo, staged: usize },
    /// An image was unstaged; `source` is set when another staged image had its name, so
    /// the note can say which one went.
    Removed {
        name: String,
        source: Option<String>,
    },
    /// The staged list (`/image list`); empty — nothing staged.
    Listed { items: Vec<ImageInfo> },
    /// A pasted image took the name the chat's model gave it
    /// (docs/research/pasted-image-names.md): `from` the name it was staged under.
    Named { from: String, to: String },
    /// The image was staged, but the engine could not say whether it takes images.
    /// Not an error — attaching optimistically is the deliberate choice for an engine
    /// that has no `/props` (fork F4); the note tells the user where they will find out.
    VisionUnknown,
    /// The command failed (no such file, undecodable content, cap reached, an engine
    /// that reports no vision support…).
    Failed(String),
    /// `/image generate` reached the provider: a picture takes ten to thirty
    /// seconds, and the note says something is under way.
    Drawing { provider: String },
    /// The provider drew: the original kept in the chat's files as `#handle file`
    /// and a copy staged — `info` is the staged copy's card, `staged` how many
    /// wait for the next message.
    Drawn {
        provider: String,
        drawn: DrawnFile,
        info: ImageInfo,
        staged: usize,
    },
    /// The provider drew and the original is kept, but nothing was staged: `why`
    /// says why, already in the interface language (an engine that takes no
    /// images).
    Kept {
        provider: String,
        drawn: DrawnFile,
        why: String,
    },
    /// The provider would not draw it — its words, and what it charged for the
    /// refusal where it says (xAI charges one).
    Refused {
        provider: String,
        reason: String,
        spent: Spent,
    },
}

/// A drawn picture as the chat's files keep it: what the notes of
/// [`ImageProgress::Drawn`] and [`ImageProgress::Kept`] say about the original.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnFile {
    pub name: String,
    /// The `#N` `/file list` shows it under.
    pub handle: usize,
    pub width: u32,
    pub height: u32,
    pub bytes: usize,
    /// What the provider said the picture cost.
    pub spent: Spent,
}

/// Tries to parse an input string as an `/image` command.
///
/// - `None` — not an `/image` command: send it as a regular message.
/// - `Some(Ok(cmd))` — a correct command.
/// - `Some(Err(msg))` — an `/image` command with a syntax error (localized).
pub fn parse(input: &str, loc: &Locale) -> Option<Result<ImageCommand, String>> {
    let mut tokens = input.split_whitespace();
    let first = tokens.next()?;
    if !first.eq_ignore_ascii_case("/image") {
        return None;
    }
    let Some(sub) = tokens.next() else {
        return Some(Err(loc.tf(
            "ui.image.err.missing_subcommand",
            &[("usage", loc.t("ui.image.usage"))],
        )));
    };
    let rest: Vec<&str> = tokens.collect();

    if sub.eq_ignore_ascii_case("attach") {
        match crate::features::slash::path(input, 2) {
            Some(path) => Some(Ok(ImageCommand::Attach { path })),
            None => Some(Err(loc.tf(
                "ui.image.err.missing_path",
                &[("usage", loc.t("ui.image.usage"))],
            ))),
        }
    } else if sub.eq_ignore_ascii_case("remove") {
        // `remove`, never `delete` — same wording rule as `/file` and `/rag`: nothing is
        // taken off disk, and a user who reads it otherwise loses a file.
        match argument(&rest) {
            Some(target) => Some(Ok(ImageCommand::Remove { target })),
            None => Some(Err(loc.tf(
                "ui.image.err.missing_target",
                &[("usage", loc.t("ui.image.usage"))],
            ))),
        }
    } else if sub.eq_ignore_ascii_case("list") {
        Some(Ok(ImageCommand::List))
    } else if sub.eq_ignore_ascii_case("paste") {
        Some(Ok(ImageCommand::Paste {
            name: argument(&rest),
        }))
    } else if sub.eq_ignore_ascii_case("generate") {
        // The description is taken as typed — its line breaks and spacing are
        // the person's — after the two words before it.
        let after = |text: &str, word: &str| text.trim_start()[word.len()..].to_string();
        let described = after(&after(input, first), sub).trim().to_string();
        let (aspect, prompt) = match described.split_once(char::is_whitespace) {
            Some((head, rest)) if Aspect::parse(head).is_some() => {
                (Aspect::parse(head).unwrap_or_default(), rest.trim())
            }
            _ if Aspect::parse(&described).is_some() => (Aspect::default(), ""),
            _ => (Aspect::default(), described.as_str()),
        };
        if prompt.is_empty() {
            return Some(Err(loc.tf(
                "ui.image.err.missing_prompt",
                &[("usage", loc.t("ui.image.usage"))],
            )));
        }
        Some(Ok(ImageCommand::Generate {
            prompt: prompt.to_string(),
            aspect,
        }))
    } else {
        Some(Err(loc.tf(
            "ui.image.err.unknown_subcommand",
            &[("sub", sub), ("usage", loc.t("ui.image.usage"))],
        )))
    }
}

/// Joins the tokens after the subcommand into one argument: a path or name may contain
/// spaces, and surrounding quotes are stripped. `None` — nothing left.
fn argument(tokens: &[&str]) -> Option<String> {
    let joined = tokens.join(" ");
    let arg = joined.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    (!arg.is_empty()).then(|| arg.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn en() -> &'static Locale {
        crate::shared::i18n::locale(crate::shared::i18n::Lang::En)
    }

    #[test]
    fn non_image_input_is_none() {
        assert!(parse("hello", en()).is_none());
        assert!(parse("", en()).is_none());
        // A neighbouring command must not be swallowed.
        assert!(parse("/file attach a.txt", en()).is_none());
        // Nor a longer word starting with the same prefix.
        assert!(parse("/images list", en()).is_none());
    }

    #[test]
    fn parses_attach_with_path() {
        assert_eq!(
            parse("/image attach D:\\pics\\a.png", en()),
            Some(Ok(ImageCommand::Attach {
                path: "D:\\pics\\a.png".into()
            }))
        );
    }

    #[test]
    fn path_with_spaces_and_quotes() {
        assert_eq!(
            parse("/image attach \"C:\\my pics\\a b.png\"", en()),
            Some(Ok(ImageCommand::Attach {
                path: "C:\\my pics\\a b.png".into()
            }))
        );
        // Unquoted, spaces and all — the tokens are rejoined.
        assert_eq!(
            parse("/image attach C:\\my pics\\a b.png", en()),
            Some(Ok(ImageCommand::Attach {
                path: "C:\\my pics\\a b.png".into()
            }))
        );
    }

    #[test]
    fn command_is_case_insensitive() {
        assert_eq!(parse("/IMAGE LIST", en()), Some(Ok(ImageCommand::List)));
        assert_eq!(
            parse("/Image Remove #1", en()),
            Some(Ok(ImageCommand::Remove {
                target: "#1".into()
            }))
        );
    }

    #[test]
    fn parses_paste_with_and_without_a_name() {
        let bare = Some(Ok(ImageCommand::Paste { name: None }));
        assert_eq!(parse("/image paste", en()), bare);
        assert_eq!(parse("/IMAGE PASTE", en()), bare);
        assert_eq!(parse("/image paste   ", en()), bare);
        // The rest of the line is the person's name for the picture, as typed
        // (docs/research/pasted-image-names.md F7); the slug is made later.
        assert_eq!(
            parse("/image paste Sunset over the lake", en()),
            Some(Ok(ImageCommand::Paste {
                name: Some("Sunset over the lake".into())
            }))
        );
    }

    /// The usage line is what an error hands the user, so every subcommand has to be in
    /// it — a route that exists but is never mentioned may as well not.
    #[test]
    fn the_usage_line_names_every_subcommand() {
        for &lang in crate::shared::i18n::Lang::ALL {
            let usage = crate::shared::i18n::locale(lang).t("ui.image.usage");
            for sub in ["attach", "remove", "list", "paste", "generate"] {
                assert!(usage.contains(sub), "{lang:?} usage omits {sub}: {usage}");
            }
        }
    }

    /// The description is taken as typed, line breaks included; a ratio the
    /// tool offers may lead it, and anything else that looks like one is part
    /// of the description.
    #[test]
    fn generate_takes_the_description_and_a_leading_ratio() {
        let generate = |prompt: &str, aspect| {
            Some(Ok(ImageCommand::Generate {
                prompt: prompt.into(),
                aspect,
            }))
        };
        assert_eq!(
            parse("/image generate a red fox in the snow", en()),
            generate("a red fox in the snow", Aspect::Square)
        );
        assert_eq!(
            parse(
                "  /Image  GENERATE   16:9  a fox,
  at dusk  ",
                en()
            ),
            generate(
                "a fox,
  at dusk",
                Aspect::Wide
            )
        );
        assert_eq!(
            parse("/image generate 4:3 a fox", en()),
            generate("4:3 a fox", Aspect::Square),
            "not a shape the tool offers: part of the description"
        );
        assert_eq!(
            parse(
                "/image generate 9:16
the tall one",
                en()
            ),
            generate("the tall one", Aspect::Tall)
        );
        for empty in [
            "/image generate",
            "/image generate   ",
            "/image generate 16:9",
        ] {
            assert!(matches!(parse(empty, en()), Some(Err(_))), "{empty:?}");
        }
    }

    #[test]
    fn delete_is_not_a_command() {
        // Only `remove`: `/image delete` must not silently do something.
        let Some(Err(msg)) = parse("/image delete a.png", en()) else {
            panic!("expected a syntax error");
        };
        assert!(
            msg.contains("delete"),
            "the message should name what was typed: {msg}"
        );
    }

    #[test]
    fn errors_on_missing_parts() {
        assert!(matches!(parse("/image", en()), Some(Err(_))));
        assert!(matches!(parse("/image attach", en()), Some(Err(_))));
        assert!(matches!(parse("/image remove", en()), Some(Err(_))));
        assert!(matches!(parse("/image attach \"\"", en()), Some(Err(_))));
    }

    /// Per-locale coverage (i18n gate discipline, docs/history/i18n-ui.md §3.5): every
    /// error path renders under EVERY built-in language with no unsubstituted `{…}` and,
    /// for `en`, with no Cyrillic leaking through.
    #[test]
    fn errors_are_localized_for_all_langs() {
        for &lang in crate::shared::i18n::Lang::ALL {
            let loc = crate::shared::i18n::locale(lang);
            for input in [
                "/image",
                "/image attach",
                "/image remove",
                "/image purge x",
                "/image generate",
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
        }
    }
}
