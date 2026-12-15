//! A message's text changed where it stands — `/edit N`
//! (docs/research/message-edit.md §3.4–§3.5, spec §11.7).
//!
//! Not a fork: nothing is cut, parked or regenerated. The line keeps its
//! length, its numbers and its variants, and only one stored message's `text`
//! changes. Which message that is takes a rule, because a bubble is not a
//! message: a reply of several rounds is several stored messages, its texts
//! joined in the feed with tool cards between them, and the join cannot be
//! split back ([`Chat::edit_target`]).
//!
//! Both functions are pure; the orchestrator, which owns the chat, says what
//! happened and rebuilds the feed (`app/orchestrator/message_edit.rs`).

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::entities::chat::{Chat, visible_message_count, visible_rows};
use crate::entities::message::MessageRole;

/// What an edit of a bubble changes: the stored message its text lives in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditTarget {
    /// The stored message whose `text` the edit replaces.
    pub message: Uuid,
    /// The bubble's number on the line — what its header shows.
    pub number: u32,
    /// The text the edit starts from.
    pub text: String,
    /// The text is one of several a reply holds (its last that has any), which
    /// the editing mode's title says.
    pub part: bool,
}

/// Why a bubble cannot be edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditRefusal {
    /// The line shows no such message.
    Gone,
    /// A note row — a task notification, a director's line — is the app's
    /// record of what happened, not anyone's words (research F2). `number` —
    /// the row's, for the answer.
    NoteRow { number: u32 },
    /// A reply whose rounds only called tools: there is no text to edit.
    NoText { number: u32 },
}

/// Why an edit wrote nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditError {
    /// The message is not on the line, or is not one an edit takes.
    Gone,
    /// The text is the one it already has.
    Unchanged { number: u32 },
    /// The text would leave the message with nothing in it — no text, and no
    /// picture that could stand alone. `reply` — the message is the
    /// assistant's, whose way off the line is not the person's.
    Empty { number: u32, reply: bool },
}

/// What an edit did, for the note that says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edited {
    /// The bubble's number on the line.
    pub number: u32,
    /// Where the message stands in `messages` — the orchestrator tells from it
    /// whether a rolling summary covers it (research F4).
    pub index: usize,
    /// The person's last message with a reply under it: that reply answered
    /// the earlier text, and `Ctrl+R` writes it again.
    pub answered_last: bool,
}

impl Chat {
    /// The message an edit of the bubble that shows `message` changes
    /// (research §3.4): the person's bubble — its message; a reply — the last
    /// of its rounds that has text, its tool calls, their results and every
    /// round's thoughts left out of it; a note row — none.
    pub fn edit_target(&self, message: Uuid) -> Result<EditTarget, EditRefusal> {
        let at = self
            .messages
            .iter()
            .position(|m| m.id == message)
            .ok_or(EditRefusal::Gone)?;
        let bubble = visible_rows(&self.messages)
            .into_iter()
            .find(|r| r.contains(&at))
            .ok_or(EditRefusal::Gone)?;
        let number = bubble_number(self, bubble.start);
        let first = &self.messages[bubble.start];
        match first.role {
            MessageRole::User => Ok(EditTarget {
                message: first.id,
                number,
                text: first.text.clone(),
                part: false,
            }),
            MessageRole::Assistant => {
                let rounds = &self.messages[bubble.clone()];
                let with_text = |m: &&crate::entities::message::Message| {
                    m.role == MessageRole::Assistant && !m.text.trim().is_empty()
                };
                let target = rounds
                    .iter()
                    .rev()
                    .find(with_text)
                    .ok_or(EditRefusal::NoText { number })?;
                Ok(EditTarget {
                    message: target.id,
                    number,
                    text: target.text.clone(),
                    part: rounds.iter().filter(with_text).count() > 1,
                })
            }
            MessageRole::System | MessageRole::Tool => Err(EditRefusal::NoteRow { number }),
        }
    }

    /// Replaces the text of the line's message `message` (research §3.5): the
    /// moment is marked (`edited_at`), and an assistant message's text
    /// signature is cleared — it signed what the model wrote, which is gone.
    /// Nothing else of the message changes: its images, tool calls, thoughts,
    /// time and voice mark are not the edit's.
    ///
    /// The text is kept trimmed, as a message sent is; one that differs from
    /// the stored text only at its ends is the same text (a reply a model
    /// began with a line break, opened and kept as it was, is unchanged).
    pub fn edit_message(
        &mut self,
        message: Uuid,
        text: String,
        now: DateTime<Utc>,
    ) -> Result<Edited, EditError> {
        let index = self
            .messages
            .iter()
            .position(|m| m.id == message)
            .ok_or(EditError::Gone)?;
        let bubble = visible_rows(&self.messages)
            .into_iter()
            .find(|r| r.contains(&index))
            .ok_or(EditError::Gone)?;
        let answered_last = self.is_answered_last(index);
        let number = bubble_number(self, bubble.start);
        let m = &mut self.messages[index];
        if !matches!(m.role, MessageRole::User | MessageRole::Assistant) {
            return Err(EditError::Gone);
        }
        let text = text.trim();
        if m.text.trim() == text {
            return Err(EditError::Unchanged { number });
        }
        // A picture of the person's can stand without words; a reply cannot.
        let reply = m.role == MessageRole::Assistant;
        let stands_alone = !reply && !m.images.is_empty();
        if text.is_empty() && !stands_alone {
            return Err(EditError::Empty { number, reply });
        }
        m.text = text.to_string();
        m.edited_at = Some(now);
        if m.role == MessageRole::Assistant {
            m.thought_signature = None;
        }
        Ok(Edited {
            number,
            index,
            answered_last,
        })
    }

    /// Whether `messages[index]` is the person's last message and something
    /// follows it — the reply that `Ctrl+R` would write again.
    fn is_answered_last(&self, index: usize) -> bool {
        let last_user = self
            .messages
            .iter()
            .rposition(|m| m.role == MessageRole::User);
        last_user == Some(index) && index + 1 < self.messages.len()
    }
}

/// The number the feed shows on the bubble that starts at `start`.
fn bubble_number(chat: &Chat, start: usize) -> u32 {
    u32::try_from(visible_message_count(&chat.messages[..start]) + 1).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::message::{Message, ToolCallRecord};
    use crate::entities::message_image::MessageImage;
    use crate::entities::profile::Profile;
    use chrono::TimeZone;

    fn at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 15, 9, 0, 0).unwrap()
    }

    fn chat(messages: Vec<Message>) -> Chat {
        let mut chat = Chat::from_profile(&Profile::new("P", "sys"), "t");
        chat.messages = messages;
        chat
    }

    fn call(id: &str) -> ToolCallRecord {
        ToolCallRecord {
            id: id.into(),
            name: "web_search".into(),
            arguments: serde_json::json!({}),
            result: Some("found".into()),
            thought_signature: None,
            images: 0,
            subagent: None,
        }
    }

    fn tool_result(id: &str) -> Message {
        let mut m = Message::new(MessageRole::Tool, "found");
        m.tool_call_id = Some(id.into());
        m
    }

    /// `q1 a1 q2 [round(text, call) result round(call) result round(text)]`:
    /// the second reply is one bubble of five stored messages, two of whose
    /// rounds have text.
    fn with_a_long_reply() -> Chat {
        let mut first = Message::new(MessageRole::Assistant, "Looking it up.");
        first.tool_calls = vec![call("c1")];
        let mut second = Message::new(MessageRole::Assistant, "");
        second.tool_calls = vec![call("c2")];
        chat(vec![
            Message::user("q1"),
            Message::new(MessageRole::Assistant, "a1"),
            Message::user("q2"),
            first,
            tool_result("c1"),
            second,
            tool_result("c2"),
            Message::new(MessageRole::Assistant, "The answer."),
        ])
    }

    #[test]
    fn the_persons_bubble_edits_its_message() {
        let c = with_a_long_reply();
        let target = c.edit_target(c.messages[2].id).unwrap();
        assert_eq!(target.message, c.messages[2].id);
        assert_eq!((target.number, target.text.as_str()), (3, "q2"));
        assert!(!target.part);
    }

    /// A reply of several rounds: the last round with text, whichever of the
    /// bubble's messages the screen sent — and the edit says it is a part.
    #[test]
    fn a_long_reply_edits_its_last_round_with_text() {
        let c = with_a_long_reply();
        for sent in 3..8 {
            let target = c.edit_target(c.messages[sent].id).unwrap();
            assert_eq!(target.message, c.messages[7].id, "sent {sent}");
            assert_eq!(target.number, 4);
            assert_eq!(target.text, "The answer.");
            assert!(target.part);
        }
    }

    /// One round with text among rounds that only called tools is the whole of
    /// the reply's words, not a part of them.
    #[test]
    fn a_reply_with_one_text_is_not_a_part() {
        let mut c = with_a_long_reply();
        c.messages[3].text.clear();
        let target = c.edit_target(c.messages[3].id).unwrap();
        assert_eq!(target.message, c.messages[7].id);
        assert!(!target.part);
    }

    #[test]
    fn a_reply_with_no_text_and_a_note_row_are_refused() {
        let mut c = with_a_long_reply();
        c.messages[3].text.clear();
        c.messages[7].text = "  ".into();
        assert_eq!(
            c.edit_target(c.messages[5].id),
            Err(EditRefusal::NoText { number: 4 })
        );
        let note = Message::notification(Uuid::new_v4(), "The run finished.");
        let id = note.id;
        c.messages.push(note);
        assert_eq!(c.edit_target(id), Err(EditRefusal::NoteRow { number: 5 }));
        assert_eq!(c.edit_target(Uuid::new_v4()), Err(EditRefusal::Gone));
    }

    /// The edit replaces one message's text and marks it; every other message,
    /// and every other field of this one, is as it was.
    #[test]
    fn an_edit_replaces_the_text_and_nothing_else() {
        let mut c = with_a_long_reply();
        let before = c.messages.clone();
        let id = c.messages[7].id;
        c.messages[7].thought_signature = Some("SIG".into());
        c.messages[7].thoughts = Some("thinking".into());
        let edited = c
            .edit_message(id, "\nThe right answer.\n\n".into(), at())
            .unwrap();
        assert_eq!(edited.number, 4);
        assert_eq!(edited.index, 7);
        let m = &c.messages[7];
        assert_eq!(m.text, "The right answer.", "kept trimmed, as a send is");
        assert_eq!(m.edited_at, Some(at()));
        assert_eq!(m.thought_signature, None, "it signed the old text");
        assert_eq!(m.thoughts.as_deref(), Some("thinking"));
        assert_eq!(m.timestamp, before[7].timestamp);
        assert_eq!(c.messages.len(), before.len());
        for (i, (now, was)) in c.messages.iter().zip(&before).enumerate() {
            if i != 7 {
                assert_eq!(now, was, "message {i}");
            }
        }
        assert!(c.branches.is_empty(), "nothing parked");
    }

    #[test]
    fn the_persons_message_keeps_its_images_and_signature_rules() {
        let mut c = with_a_long_reply();
        c.messages[2].images = vec![MessageImage::new(
            "cat.png",
            "clipboard",
            "image/png",
            1,
            1,
            String::new(),
        )];
        let id = c.messages[2].id;
        // A picture stands without words.
        c.edit_message(id, String::new(), at()).unwrap();
        assert_eq!(c.messages[2].text, "");
        assert_eq!(c.messages[2].images.len(), 1);
    }

    #[test]
    fn unchanged_empty_and_gone_write_nothing() {
        let mut c = with_a_long_reply();
        let before = c.messages.clone();
        let q = c.messages[2].id;
        let a = c.messages[7].id;
        assert_eq!(
            c.edit_message(q, "q2".into(), at()),
            Err(EditError::Unchanged { number: 3 })
        );
        // The ends are not the text: a box kept with a line break after it,
        // or a reply a model began with one, is the same message.
        assert_eq!(
            c.edit_message(q, "q2\n".into(), at()),
            Err(EditError::Unchanged { number: 3 })
        );
        assert_eq!(
            c.edit_message(q, " \n".into(), at()),
            Err(EditError::Empty {
                number: 3,
                reply: false
            })
        );
        assert_eq!(
            c.edit_message(a, String::new(), at()),
            Err(EditError::Empty {
                number: 4,
                reply: true
            })
        );
        let tool = c.messages[4].id;
        assert_eq!(c.edit_message(tool, "x".into(), at()), Err(EditError::Gone));
        assert_eq!(
            c.edit_message(Uuid::new_v4(), "x".into(), at()),
            Err(EditError::Gone)
        );
        assert_eq!(c.messages, before);
    }

    /// The `Ctrl+R` arm of the note: the person's last message, answered.
    #[test]
    fn the_last_answered_message_of_the_person_is_told() {
        let mut c = with_a_long_reply();
        let last = c.messages[2].id;
        let earlier = c.messages[0].id;
        assert!(
            c.edit_message(last, "q2!".into(), at())
                .unwrap()
                .answered_last
        );
        assert!(
            !c.edit_message(earlier, "q1!".into(), at())
                .unwrap()
                .answered_last
        );
        // Unanswered: the last message of the line is the person's.
        c.messages.push(Message::user("q3"));
        let q3 = c.messages[8].id;
        assert!(
            !c.edit_message(q3, "q3!".into(), at())
                .unwrap()
                .answered_last
        );
        // A reply is never the person's last message.
        let a1 = c.messages[1].id;
        assert!(
            !c.edit_message(a1, "a1!".into(), at())
                .unwrap()
                .answered_last
        );
    }

    /// The mark is additive: a message never edited serializes without it, and
    /// a file written before the field existed reads as never edited.
    #[test]
    fn the_mark_is_additive_on_disk() {
        let m = Message::user("hi");
        let json = serde_json::to_value(&m).unwrap();
        assert!(json.get("edited_at").is_none());
        let back: Message = serde_json::from_value(json).unwrap();
        assert_eq!(back.edited_at, None);
        let mut c = chat(vec![m]);
        let id = c.messages[0].id;
        c.edit_message(id, "hello".into(), at()).unwrap();
        let json = serde_json::to_value(&c.messages[0]).unwrap();
        assert_eq!(json["edited_at"], serde_json::json!("2026-12-15T09:00:00Z"));
        let back: Message = serde_json::from_value(json).unwrap();
        assert_eq!(back, c.messages[0]);
    }
}
