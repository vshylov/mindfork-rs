//! What a command being typed may name, for the list over the input box: the chat's files,
//! its stories, the profile's knowledge base (docs/research/command-completion.md §3.11,
//! spec §11.5).
//!
//! The loop gives what it owns and goes on: the values are built on the blocking pool,
//! where a story's database may be waited for, and the answer names the chat it is about.
//! Nothing is reported when there is no answer: the list then says what it said before.
//!
//! The folder a path is being typed in is read the same way (§3.12 there): it is the disk's
//! and no chat's, and a drive may take its time.

use super::Orchestrator;
use super::story_text::{Shelf, state};
use crate::app::events::AppEvent;
use crate::features::command_catalog::Row;
use crate::features::command_paths;
use crate::features::command_values::{self as values, Answer, Asked};

impl Orchestrator {
    /// Answers the list about a folder of the disk.
    pub(super) fn handle_read_folder(&self, command: &'static Row, folder: String) {
        let (tx, loc) = (self.evt_tx.clone(), self.ui_locale());
        tokio::task::spawn_blocking(move || {
            let found = command_paths::read(command, &folder, loc).into();
            let _ = tx.send(AppEvent::FolderRead {
                command,
                folder,
                found,
            });
        });
    }

    /// Answers the list about the open chat.
    pub(super) fn handle_command_values(&self, asked: Asked) {
        let chat = self
            .active_id
            .and_then(|id| self.chats.iter().find(|c| c.id == id));
        let Some(chat) = chat else { return };
        let (id, loc) = (chat.id, self.ui_locale());
        let storage = self.storage.clone();
        let tx = self.evt_tx.clone();
        let answer = move |answer: Answer| {
            let _ = tx.send(AppEvent::CommandValues { chat: id, answer });
        };
        match asked {
            Asked::Files => {
                let (items, _) = self.chat_file_list(id);
                tokio::task::spawn_blocking(move || answer(values::files(&items)));
            }
            Asked::Stories => {
                let shelf = Shelf::of(chat, storage);
                tokio::task::spawn_blocking(move || {
                    answer(values::stories(&shelf.stories(), |story| state(story, loc)));
                });
            }
            Asked::Sources => {
                let profile = chat.profile_id;
                tokio::task::spawn_blocking(move || match storage.db().rag_list_sources(profile) {
                    Ok(infos) => answer(values::sources(&infos, loc)),
                    Err(err) => {
                        tracing::warn!(error = %err, "command values: sources not read");
                    }
                });
            }
        }
    }
}
