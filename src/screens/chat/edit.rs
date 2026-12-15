//! Chat screen — the editing mode of the input box: `/edit N`, `↑` in an empty
//! box (docs/research/message-edit.md §3.2–§3.3, spec §11.5, §11.7). Part of the
//! [`super`] module.
//!
//! A stored message's text stands in the input box and is edited there, as in
//! a messenger. The mode opens by **swapping boxes**, not by putting the text
//! into the person's: the draft's box is set aside whole — its text, cursor,
//! selection and its own undo and redo history — and an editor box takes its
//! place, its history starting at the message's text. Every reader that acts on
//! `self.input` (the suggestions, the emoji, the paste, the mouse, the cursor)
//! acts on the edit while it is open and on the draft when it is not. The
//! readers that send or store are the ones the mode has to answer for
//! (research §5): the draft flush, the command colouring, `Enter`.

use super::*;
use crate::entities::chat_edit::EditTarget;

/// The `Ctrl` chords held while the mode is open: each would leave the chat or
/// change it (research §3.2). The rest are the box's own, or work as they do
/// out of the mode (quit, copy, cut, paste, find, spelling, emoji, folds).
const HELD_CHORDS: &[char] = &['p', 'n', 'r', 'e', 'u', 'l'];

/// The editing mode: which message the box holds, and the person's own box,
/// set aside until the mode ends.
pub(super) struct MessageEdit {
    /// The stored message whose text the box holds.
    message: Uuid,
    /// The bubble's number, which the title says.
    number: u32,
    /// The text is a part of a longer reply (research §3.4).
    part: bool,
    /// The draft's box, set aside whole.
    draft: InputBox,
}

impl ChatScreen {
    /// Opens the mode on the orchestrator's answer to an `EditOpen`
    /// (`AppEvent::OpenEdit`): the message's text in a box of its own, the
    /// draft's set aside. Only for the chat still open, and not over the
    /// impersonation preview, which hides the box. An answer that comes while
    /// the mode is open replaces the edit — the draft stays set aside.
    pub fn open_edit(&mut self, chat: Uuid, target: EditTarget) {
        if self.active_chat != Some(chat) || self.read_only() || self.impersonation.is_some() {
            return;
        }
        // A spelling list points into the box it was opened on.
        self.suggest = None;
        let mut editor = InputBox::new();
        // The history starts here, empty: undo stops at the message's text.
        editor.set_text(&target.text);
        let draft = std::mem::replace(&mut self.input, editor);
        let draft = match self.edit.take() {
            // The box being replaced was an editor: the draft is the one set
            // aside before it.
            Some(earlier) => earlier.draft,
            None => draft,
        };
        self.edit = Some(MessageEdit {
            message: target.message,
            number: target.number,
            part: target.part,
            draft,
        });
        // The feed shows the message where it can without moving, and marks it.
        let held = self.feed_place();
        self.feed_view
            .reveal_message(&self.feed, target.message, held);
        self.feed_view.mark_message(&self.feed, target.message);
        self.feed_view.clear_selection();
        self.spell_dirty = true;
        self.last_edit = None;
    }

    /// Ends the mode and gives the draft's box back exactly as it was set
    /// aside. Returns the message and the text the box held, for `Enter` to
    /// keep; `None` when the mode was not open.
    pub(super) fn close_edit(&mut self) -> Option<(Uuid, String)> {
        let edit = self.edit.take()?;
        let editor = std::mem::replace(&mut self.input, edit.draft);
        self.suggest = None;
        self.feed_view.unmark();
        self.spell_dirty = true;
        self.last_edit = None;
        if self.copy_chip.as_ref().is_some_and(|chip| chip.of_edit) {
            self.copy_chip = None;
        }
        Some((edit.message, editor.text()))
    }

    /// The stored message the editing mode holds, when it is open.
    pub(super) fn editing_message(&self) -> Option<Uuid> {
        self.edit.as_ref().map(|e| e.message)
    }

    /// Whether the input box holds a stored message being edited. The runtime
    /// asks it before a picture is pasted (`Ctrl+V`).
    pub fn is_editing(&self) -> bool {
        self.edit.is_some()
    }

    /// The draft's box, wherever it is now: the input box, or the one the
    /// mode set aside.
    pub(super) fn draft_box(&self) -> &InputBox {
        self.edit.as_ref().map_or(&self.input, |e| &e.draft)
    }

    /// [`Self::draft_box`], to write to. A change made here is the draft's:
    /// the caller marks it dirty ([`Self::mark_draft_changed`]).
    pub(super) fn draft_box_mut(&mut self) -> &mut InputBox {
        match &mut self.edit {
            Some(edit) => &mut edit.draft,
            None => &mut self.input,
        }
    }

    /// The draft changed in its box: in the mode, where the box in front is
    /// the edit's, only the draft's flush is due; out of it, everything an
    /// edit of the box starts ([`Self::mark_input_changed`]).
    pub(super) fn mark_draft_changed(&mut self) {
        if self.edit.is_some() {
            self.draft_dirty = true;
        } else {
            self.mark_input_changed();
        }
    }

    /// The input box's title in the mode: what is edited and how it ends —
    /// or, in a box drawn without a border, the tag that says the mode
    /// (research §3.2). `None` out of the mode.
    pub(super) fn edit_title(&self, bordered: bool) -> Option<String> {
        let edit = self.edit.as_ref()?;
        let number = edit.number.to_string();
        if !bordered {
            return Some(
                self.loc
                    .tf("ui.chat.input.editing_tag", &[("number", &number)]),
            );
        }
        let what = if edit.part {
            self.loc
                .tf("ui.chat.input.editing_part", &[("number", &number)])
        } else {
            self.loc
                .tf("ui.chat.input.editing_tag", &[("number", &number)])
        };
        let how = if self.generating {
            self.loc.t("ui.chat.input.editing_busy").to_string()
        } else {
            self.loc.tf(
                "ui.chat.input.editing",
                &[(
                    "newline",
                    crate::shared::keys::newline_chord(self.newline_key()),
                )],
            )
        };
        Some(format!("{what} · {how}"))
    }

    /// A key in the mode — after the popups, which take theirs first.
    /// `Some(result)` when the mode answered it (the value is what
    /// [`Self::handle_key`] returns); `None` for a key that works as it does
    /// out of the mode, the box's own included.
    pub(super) fn handle_edit_key(&mut self, key: KeyEvent) -> Option<Option<ChatIntent>> {
        self.edit.as_ref()?;
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && let Some(physical) = keys::hotkey_char(&key)
        {
            return HELD_CHORDS
                .contains(&physical)
                .then(|| self.hold_for_edit("ui.edit.held"));
        }
        if keys::is_image_paste_chord(&key) {
            return Some(self.hold_for_edit("ui.edit.no_picture"));
        }
        if keys::is_line_break(&key, self.newline_key()) {
            return None;
        }
        match key.code {
            KeyCode::Esc => {
                self.close_edit();
                Some(None)
            }
            // A reply being written: the box stays, and the title says why
            // `Enter` waits. A note would split the reply being streamed
            // (docs/lessons.md, "a feed note that arrives while a reply streams").
            KeyCode::Enter if self.generating => Some(None),
            KeyCode::Enter => {
                let (message, text) = self.close_edit()?;
                Some(Some(ChatIntent::EditMessage { message, text }))
            }
            KeyCode::F(3) | KeyCode::F(4) | KeyCode::F(7) => {
                Some(self.hold_for_edit("ui.edit.held"))
            }
            _ => None,
        }
    }

    /// A picture pasted in the mode (`Ctrl+V` with one on the clipboard): the
    /// runtime reads the clipboard, and asks this to say why nothing was
    /// staged.
    pub fn refuse_picture_in_edit(&mut self) {
        self.hold_for_edit("ui.edit.no_picture");
    }

    /// The answer to what the mode holds: the two ways out (`held`) or where
    /// a picture goes (`no_picture`), on the status bar for a few seconds —
    /// the slot a copy's outcome takes. Not a note in the feed: the view
    /// stands on the message being edited, away from the feed's end where a
    /// note goes, and a note pushed while a reply streams splits it
    /// (docs/lessons.md, "a feed note that arrives while a reply streams").
    pub(super) fn hold_for_edit(&mut self, key: &'static str) -> Option<ChatIntent> {
        self.show_copy_outcome(self.loc.t(key).to_string(), false);
        if let Some(chip) = self.copy_chip.as_mut() {
            chip.of_edit = true;
        }
        None
    }

    /// `↑` in an empty box (research F5): the editing mode on the person's
    /// last message on the line — where the box is the chat's, nothing is
    /// open over it and no reply is being written. `None` everywhere else,
    /// and the key does what it does in the box: nothing in an empty one.
    pub(super) fn edit_last_on_up(&self, key: KeyEvent) -> Option<ChatIntent> {
        if key.code != KeyCode::Up
            || key.modifiers != KeyModifiers::NONE
            || self.edit.is_some()
            || !self.input.is_empty()
            || self.read_only()
            || self.generating
            || self.active_chat.is_none()
        {
            return None;
        }
        self.feed
            .iter()
            .rev()
            .find(|m| m.role == FeedRole::User)
            .and_then(|m| m.message_ids.first().copied())
            .map(ChatIntent::EditOpen)
    }
}
