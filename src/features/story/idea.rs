//! The idea a story is made from, in the person's own words
//! (docs/research/story-writer-idea.md §3).
//!
//! The canon is the chat model's account of what the person described, and an
//! account drops lines: of fifteen details of the first story written for a
//! person, five were in neither the canon nor the chapters. So the writer is
//! given the words themselves beside the canon — the person's messages and the
//! files they attached before the canon was put to them, and what they said
//! when they approved it.
//!
//! - **Lifted, never retold.** The orchestrator takes the rows and the files
//!   from the chat ([`IdeaPart`]); no model picks or rewords them.
//! - **Kept with the approval.** They are part of its evidence
//!   ([`EVIDENCE_KEY`]), so a story file has no new shape and a story approved
//!   before this reads as having none.
//! - **Bounded.** The whole of it rides on every turn of every chapter's
//!   session, so it is clipped when it is kept ([`KEPT_CHARS`]) and again to
//!   the model's window ([`section`]).

use serde::{Deserialize, Serialize};

use crate::entities::story::Resolution;

/// One message of the person's, or one file they attached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdeaPart {
    /// The file's name; none for a message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Its words, verbatim.
    pub text: String,
}

/// Where the parts are kept in the approval's evidence.
pub const EVIDENCE_KEY: &str = "idea";

/// The most characters kept of an idea: several times a detailed synopsis,
/// and some ten thousand tokens of Russian.
pub const KEPT_CHARS: usize = 24_000;

/// The least left of a part worth keeping of it.
const LEAST_CHARS: usize = 80;

/// `parts` within `room` characters, in the order given. The messages take the
/// room first, the newest first, since a later one corrects an earlier one;
/// the files share what they leave. A part the room ends in is cut there and
/// marked with `…`, and what gets no room is left out.
pub fn clipped(parts: Vec<IdeaPart>, room: usize) -> Vec<IdeaPart> {
    let mut left = room;
    let mut kept: Vec<Option<IdeaPart>> = parts.iter().map(|_| None).collect();
    let messages = (0..parts.len()).rev().filter(|&i| parts[i].file.is_none());
    let files = (0..parts.len()).filter(|&i| parts[i].file.is_some());
    for i in messages.chain(files) {
        let text = parts[i].text.trim();
        let size = text.chars().count();
        let text = if size <= left {
            left -= size;
            text.to_owned()
        } else if left >= LEAST_CHARS {
            let cut: String = text.chars().take(left).collect();
            left = 0;
            format!("{}…", cut.trim_end())
        } else {
            continue;
        };
        if !text.is_empty() {
            kept[i] = Some(IdeaPart {
                file: parts[i].file.clone(),
                text,
            });
        }
    }
    kept.into_iter().flatten().collect()
}

/// The parts kept in an approval's evidence; empty for a story approved
/// before they were.
fn parts_of(approval: &Resolution) -> Vec<IdeaPart> {
    approval
        .evidence
        .get(EVIDENCE_KEY)
        .and_then(|parts| serde_json::from_value(parts.clone()).ok())
        .unwrap_or_default()
}

/// What the writer is told of `approval`: the person's own words before the
/// canon, within an eighth of a `window` of tokens, and what was said when
/// they approved it. `None` when there is neither.
///
/// The canon holds where the two differ: it is what they approved, after the
/// words it was made from.
pub fn section(approval: &Resolution, window: u64) -> Option<String> {
    // Two characters a token, as Cyrillic is estimated (`shared::tokens`).
    let room = usize::try_from(window / 4).unwrap_or(usize::MAX);
    let parts = clipped(parts_of(approval), room);
    let mut out = String::new();
    if !parts.is_empty() {
        out.push_str(
            "The person whose story this is described it in their own words, and the canon was \
             made from them:\n",
        );
        for part in &parts {
            match &part.file {
                Some(name) => {
                    out.push_str(&format!(
                        "\n<file name=\"{name}\">\n{}\n</file>\n",
                        part.text
                    ));
                }
                None => out.push_str(&format!("\n<message>\n{}\n</message>\n", part.text)),
            }
        }
        out.push_str(
            "\nThe canon is what they approved: where the two differ, it holds. What they wrote \
             and the canon leaves out is still theirs — a line someone says, a gesture, a thing \
             seen, a joke, the tone. Give each its place in the chapter it belongs to, as part of \
             the scene, not recited. A later message outweighs an earlier one, and a message \
             about something else is not the story's.",
        );
    }
    let notes = approval.notes.trim();
    if !notes.is_empty() {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&format!(
            "What was said when they approved the canon; it holds for every chapter:\n{notes}"
        ));
    }
    (!out.is_empty()).then_some(out)
}

#[cfg(test)]
#[path = "idea_tests.rs"]
mod tests;
