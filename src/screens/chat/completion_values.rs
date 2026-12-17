//! Chat screen — what the command being typed may name (docs/research/command-completion.md
//! §3.11–§3.12, spec §11.5): the things the screen has, the orchestrator's answer about the
//! ones it has not, and the folder a path is being typed in. Part of the [`super`] module.

use std::sync::Arc;

use super::commands::TASK_KINDS;
use super::popups::first_line;
use super::*;
use crate::features::command_catalog::Row;
use crate::features::command_completion::{Knows, folder_of};
use crate::features::command_paths::{Found, Look};
use crate::features::command_values::{self as values, Answer, Asked, Choices, Kind, Value};

/// How much of a message the list reads: what it can show, and what it is found by.
const PREVIEW_CHARS: usize = 200;

/// What the orchestrator was asked for, and what it said.
#[derive(Debug, Default)]
pub(super) struct Known {
    /// The chat the question was about; `None` — it is to be asked again.
    asked: Option<(Uuid, Asked)>,
    /// The last answer about that chat. It stays in use while a newer one is on its way.
    answer: Option<(Uuid, Answer)>,
    /// The folder a path is being typed in, and the command that takes the path; what was
    /// read there, once it was.
    folder: Option<(&'static Row, String)>,
    read: Option<Arc<Found>>,
}

#[cfg(test)]
impl Known {
    /// Nothing asked and nothing answered.
    pub(super) fn is_empty(&self) -> bool {
        self.asked.is_none() && self.answer.is_none() && self.folder.is_none()
    }
}

impl Knows for ChatScreen {
    fn choices(&self, row: &'static Row) -> Option<Choices> {
        self.choices_of(row)
    }

    fn folder(&self, row: &'static Row, folder: &str) -> Option<Look> {
        if row.refused(self.read_only(), self.generating).is_some() {
            return None;
        }
        let known = &self.completion.known;
        let same = known.folder.as_ref();
        let read = known.read.clone();
        let read = read.filter(|_| same.is_some_and(|(of, at)| *of == row && at == folder));
        Some(read.map_or(Look::Reading, Look::Read))
    }
}

impl ChatScreen {
    /// What the orchestrator is to be asked for now, once: the values of the command family
    /// whose word stands in the box. The loop sends it (`AppCommand::CommandValues`).
    pub fn take_values_request(&mut self) -> Option<Asked> {
        let wanted = self.values_wanted();
        if wanted.is_none() {
            self.completion.known.answer = None;
        }
        if self.completion.known.asked == wanted {
            return None;
        }
        self.completion.known.asked = wanted;
        wanted.map(|(_, asked)| asked)
    }

    fn values_wanted(&self) -> Option<(Uuid, Asked)> {
        // A transcript has nothing of its own.
        if !self.box_may_hold_a_command() || self.read_only() {
            return None;
        }
        Some((self.active_chat?, Asked::of_line(&self.input.text())?))
    }

    /// The draft's box alone holds one, and on one line.
    fn box_may_hold_a_command(&self) -> bool {
        self.input.first_non_whitespace() == Some('/')
            && self.input.line_count() == 1
            && self.edit.is_none()
    }

    /// The folder to be read now, once: the one a path is being typed in. The loop sends it
    /// (`AppCommand::ReadFolder`).
    pub fn take_folder_request(&mut self) -> Option<(&'static Row, String)> {
        let wanted = self.folder_wanted();
        if self.completion.known.folder == wanted {
            return None;
        }
        self.completion.known.read = None;
        self.completion.known.folder = wanted.clone();
        wanted
    }

    fn folder_wanted(&self) -> Option<(&'static Row, String)> {
        if !self.box_may_hold_a_command() || self.completion.is_dismissed() {
            return None;
        }
        let (row, folder) = folder_of(&self.input.text(), self)?;
        let runs = row.refused(self.read_only(), self.generating).is_none();
        runs.then_some((row, folder))
    }

    /// Whether the folder asked for is still being read.
    pub fn folder_is_awaited(&self) -> bool {
        self.completion.known.folder.is_some() && self.completion.known.read.is_none()
    }

    /// What was read; nothing is done with a folder that is no longer typed.
    pub fn set_folder(&mut self, row: &'static Row, folder: String, found: Arc<Found>) {
        if self.completion.known.folder == Some((row, folder)) {
            self.completion.known.read = Some(found);
        }
    }

    /// The orchestrator's answer; one about a chat that is no longer open is dropped.
    pub fn set_command_values(&mut self, chat: Uuid, answer: Answer) {
        if self.active_chat == Some(chat) {
            self.completion.known.answer = Some((chat, answer));
        }
    }

    /// A file, a chapter or a source came or went: what was answered is asked for again.
    pub(super) fn command_values_changed(&mut self) {
        self.completion.known.asked = None;
    }

    /// What the command of `row` may name now. `None` — nothing of the application's, or
    /// the answer is not here yet, or the command cannot run now, which its row says.
    fn choices_of(&self, row: &'static Row) -> Option<Choices> {
        let kind = Kind::of(row)?;
        if row.refused(self.read_only(), self.generating).is_some() {
            return None;
        }
        match kind {
            Kind::Profile => Some(self.profile_choices()),
            Kind::Persona => Some(self.persona_choices()),
            Kind::Staged => Some(values::staged(&self.staged_images)),
            Kind::Message => Some(values::counted(self.message_values(|_| true))),
            Kind::Editable => Some(values::counted(self.message_values(takes_an_edit))),
            Kind::Branch => Some(values::counted(self.branch_values())),
            Kind::Run => self.run_choices(),
            Kind::Format => Some(Choices::a_path()),
            Kind::File(_) | Kind::Story { .. } | Kind::Source => {
                let (chat, answer) = self.completion.known.answer.as_ref()?;
                let found = answer.iter().find(|(of, _)| *of == kind)?;
                (self.active_chat == Some(*chat)).then(|| found.1.clone())
            }
        }
    }

    /// Why a word of `/tasks stop` has nothing to stop (a `ui.*` key).
    pub(super) fn nothing_to_stop(&self, row: &Row) -> Option<&'static str> {
        let word = row.line.strip_prefix("/tasks stop ")?;
        let running = match TASK_KINDS.iter().find(|(kind, _)| *kind == word) {
            Some((_, kind)) => self.task_running(*kind),
            None => TASK_KINDS.iter().any(|(_, kind)| self.task_running(*kind)),
        };
        (!running).then_some("ui.complete.not_running")
    }

    fn profile_choices(&self) -> Choices {
        let open = self
            .active_chat
            .and_then(|id| self.chats.iter().find(|c| c.id == id))
            .map(|c| c.profile_id);
        self.names(self.profiles.iter().map(|p| (p.id, p.name.as_str())), open)
    }

    fn persona_choices(&self) -> Choices {
        let personas = self.personas();
        let linked = self
            .active_full_profile()
            .ok()
            .and_then(|p| p.impersonation_profile_id);
        self.names(
            personas.iter().map(|(id, name)| (*id, name.as_str())),
            linked,
        )
    }

    /// Things with names, the one this chat uses marked.
    fn names<'a>(
        &self,
        items: impl Iterator<Item = (Uuid, &'a str)>,
        used: Option<Uuid>,
    ) -> Choices {
        let mark = |id| {
            if Some(id) == used {
                self.loc.t("ui.complete.in_use")
            } else {
                ""
            }
        };
        let items: Vec<(&str, &str)> = items.map(|(id, name)| (name, mark(id))).collect();
        values::named(&items)
    }

    /// The messages `takes` lets through, as `/fork` and `/edit` typed bare list them.
    fn message_values(&self, takes: impl Fn(&FeedMessage) -> bool) -> Vec<Value> {
        let glyphs = self.palette.glyphs();
        numbered_items(&self.feed)
            .filter(|(_, item)| takes(item))
            .map(|(number, item)| {
                let who = match item.role {
                    FeedRole::User => glyphs.user_icon,
                    FeedRole::Assistant => glyphs.assistant_icon,
                    FeedRole::System | FeedRole::Note | FeedRole::File => glyphs.system_icon,
                };
                let said = first_line(&item.text)
                    .or_else(|| item.tools.first().map(|t| t.name.as_str()))
                    .unwrap_or("…");
                let end = said
                    .char_indices()
                    .nth(PREVIEW_CHARS)
                    .map_or(said.len(), |(i, _)| i);
                let detail = format!("{who} {}", &said[..end]);
                Value::by_number(number.to_string(), format!("#{number}"), detail)
            })
            .collect()
    }

    /// The variants `/branch N K` reaches: the tails that leave the line itself.
    fn branch_values(&self) -> Vec<Value> {
        let on_the_line = |b: &&BranchInfo| b.depth == 0 && !b.detached;
        let parked = self.branches.parked.iter().filter(on_the_line);
        parked
            .map(|b| {
                Value::by_number(
                    format!("{} {}", b.number, b.variant),
                    format!("#{} ‹{}/{}›", b.number, b.variant, b.of),
                    b.preview.clone(),
                )
            })
            .collect()
    }

    /// The background runs `/subagents stop` chooses among. An open transcript is the run
    /// it stops, so there it has nothing to name.
    fn run_choices(&self) -> Option<Choices> {
        if self.read_only() {
            return None;
        }
        let titles: Vec<String> = self
            .runs_out(self.active_chat?)
            .into_iter()
            .map(|(_, title)| title)
            .collect();
        Some(values::runs(&titles))
    }
}

/// The bubbles an edit takes: the person's, and the replies that have text
/// (docs/research/message-edit.md F2).
pub(super) fn takes_an_edit(item: &FeedMessage) -> bool {
    match item.role {
        FeedRole::User => true,
        FeedRole::Assistant => !item.text.trim().is_empty(),
        FeedRole::System | FeedRole::Note | FeedRole::File => false,
    }
}
