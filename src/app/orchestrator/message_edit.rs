//! A message's text changed where it stands — `/edit N` and `↑` in an empty
//! box (docs/research/message-edit.md §3.4–§3.7, spec §11.7).
//!
//! The two operations are the chat's own ([`crate::entities::chat_edit`]);
//! what is here is the conditions they share with a fork, the answers each
//! refusal owes, and what the screen is told. An edit is not a truncation:
//! nothing left the line, so no background run or follow-up is looked at —
//! the feed is rebuilt on the message, the chat list re-sent, and the next
//! save's index diff replaces the row whose text changed.

use uuid::Uuid;

use crate::app::events::{AppEvent, FeedLanding};
use crate::entities::chat_edit::{EditError, EditRefusal};

use super::Orchestrator;

impl Orchestrator {
    /// Opens the editing mode on the bubble that shows `message`
    /// (research §3.4): the stored message its text lives in, sent back with
    /// that text. Ignored where a fork is — during generation, under a
    /// messenger's turn, on a transcript — which the screen answers.
    pub(super) fn handle_edit_open(&mut self, message: Uuid) {
        if !self.gen_state.is_idle() || self.seat_holds_open_chat() {
            return;
        }
        let Some(active_id) = self.active_id else {
            return;
        };
        // A transcript's id is not in the list: it fails closed here, which
        // is the read-only behaviour by construction.
        let Some(chat) = self.chats.iter().find(|c| c.id == active_id) else {
            return;
        };
        let loc = self.ui_locale();
        let refusal = match chat.edit_target(message) {
            Ok(target) => {
                let _ = self.evt_tx.send(AppEvent::OpenEdit {
                    chat: active_id,
                    target,
                });
                return;
            }
            Err(EditRefusal::Gone) => loc.t("ui.edit.gone").to_string(),
            Err(EditRefusal::NoteRow { number }) => {
                loc.tf("ui.edit.note_row", &[("number", &number.to_string())])
            }
            Err(EditRefusal::NoText { number }) => {
                loc.tf("ui.edit.no_text", &[("number", &number.to_string())])
            }
        };
        let _ = self.evt_tx.send(AppEvent::Notice(refusal));
    }

    /// Keeps an edit (research §3.5): the line's message `message` gets
    /// `text`. Where a fork would be ignored, the edit is not dropped — the
    /// mode opens again on what the person wrote, so a turn that started
    /// between the screen's check and this command loses none of it; the
    /// mode's title says why `Enter` waits (research §3.2).
    pub(super) fn handle_edit_message(&mut self, message: Uuid, text: String) {
        let Some(active_id) = self.active_id else {
            return;
        };
        if !self.gen_state.is_idle() || self.seat_holds_open_chat() {
            self.reopen_edit(active_id, message, text);
            return;
        }
        let enabled = self.config.compaction.enabled;
        let now = chrono::Utc::now();
        let outcome = {
            let Some(chat) = self.chat_mut(active_id) else {
                return;
            };
            chat.edit_message(message, text, now).map(|edited| {
                // Whether the model reads this message through a summary
                // written before the edit (research F4).
                let folded = chat
                    .compaction_view(enabled)
                    .is_some_and(|(_, upto)| edited.index < upto);
                (edited, folded)
            })
        };
        let loc = self.ui_locale();
        let note = match outcome {
            Ok((edited, folded)) => {
                self.mark_dirty(active_id);
                // The content changed under the person: the feed stands on
                // the message, not moved where it is on the screen
                // (docs/research/feed-landing.md §3.3).
                self.activate_at(active_id, FeedLanding::Reveal { message });
                self.emit_chat_list();
                let number = edited.number.to_string();
                let mut note = loc.tf("ui.edit.done", &[("number", &number)]);
                if folded {
                    note.push(' ');
                    note.push_str(loc.t("ui.edit.done_folded"));
                }
                if edited.answered_last {
                    note.push(' ');
                    note.push_str(loc.t("ui.edit.done_regen"));
                }
                note
            }
            Err(EditError::Unchanged { number }) => {
                loc.tf("ui.edit.unchanged", &[("number", &number.to_string())])
            }
            Err(EditError::Empty { number, reply }) => {
                let key = if reply {
                    "ui.edit.empty_reply"
                } else {
                    "ui.edit.empty"
                };
                loc.tf(key, &[("number", &number.to_string())])
            }
            Err(EditError::Gone) => loc.t("ui.edit.gone").to_string(),
        };
        // After the rebuild: an activation drops the screen's notes, and a
        // note sent before it would be gone (docs/lessons.md §4).
        let _ = self.evt_tx.send(AppEvent::Notice(note));
    }

    /// The editing mode opened again on `text` — an edit that could not be
    /// kept at this moment. Nothing when the message has left the line: there
    /// is nothing left to edit, and the notice says so.
    fn reopen_edit(&self, active_id: Uuid, message: Uuid, text: String) {
        let Some(chat) = self.chats.iter().find(|c| c.id == active_id) else {
            return;
        };
        match chat.edit_target(message) {
            Ok(mut target) => {
                target.text = text;
                let _ = self.evt_tx.send(AppEvent::OpenEdit {
                    chat: active_id,
                    target,
                });
            }
            Err(_) => {
                let gone = self.ui_locale().t("ui.edit.gone").to_string();
                let _ = self.evt_tx.send(AppEvent::Notice(gone));
            }
        }
    }
}
