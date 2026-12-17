//! A chat's stories as whole texts (`/story`, `/story view`, `/story save`) —
//! docs/research/file-view-and-story-text.md §3.3–§3.4, spec §9.16.
//!
//! What is attached is read on the loop, which owns the chat; the stories' databases are
//! read off it — a read may wait out a run's write — and the outcome comes back as a file's
//! does ([`super::files_out`]).

use std::sync::Arc;

use uuid::Uuid;

use super::Orchestrator;
use super::files_out::{Source, WriteOut};
use crate::entities::attachment::{Resolved, format_bytes, handle_range, resolve_handle_by};
use crate::entities::chat::Chat;
use crate::entities::chat_file::sanitize_name;
use crate::entities::message::Message;
use crate::features::file_command::{FileProgress, StoryLine};
use crate::features::file_view::{FileView, ViewKind, split_save, whole_path};
use crate::features::story::whole::{self, Whole};
use crate::features::story_command::StoryCommand;
use crate::features::tools::story::story_ids;
use crate::shared::i18n::Locale;
use crate::shared::storage::Storage;
use crate::shared::storage::story::story_text_of;

impl Orchestrator {
    /// Answers a `/story` command about the open chat.
    pub(super) fn handle_story(&mut self, command: StoryCommand) {
        let chat = self
            .active_id
            .and_then(|id| self.chats.iter().find(|c| c.id == id));
        let Some(chat) = chat else {
            self.fail_file(self.ui_locale().t("ui.err.file_no_active_chat"));
            return;
        };
        let shelf = Shelf::of(chat, self.storage.clone());
        let loc = self.ui_locale();
        self.off_the_loop(chat.id, move || answer(&shelf.stories(), &command, loc));
    }
}

/// What the loop hands over: everything of the chat a story is put together from.
pub(super) struct Shelf {
    chat: Uuid,
    attached: Vec<Whole>,
    /// The messages that carry calls — where the titles are.
    calls: Vec<Message>,
    storage: Arc<Storage>,
}

impl Shelf {
    pub(super) fn of(chat: &Chat, storage: Arc<Storage>) -> Self {
        let with_calls = chat.messages.iter().filter(|m| !m.tool_calls.is_empty());
        Self {
            chat: chat.id,
            attached: whole::attached(&chat.attachments),
            calls: with_calls.cloned().collect(),
            storage,
        }
    }

    /// The chat's stories, in order. Blocking.
    pub(super) fn stories(self) -> Vec<Whole> {
        let json = self.storage.json();
        let chat = self.chat.to_string();
        let mut stories = self.attached;
        for id in story_ids(&json.chat_stories_dir(&chat)) {
            match story_text_of(&json.story_db(&chat, &id), &json.story_log(&chat, &id)) {
                Ok(stored) => whole::add_stored(&mut stories, &chat, &id, stored),
                // What is attached is still the story; what cannot be read is said where a
                // story's state is asked, by `story_status`.
                Err(err) => tracing::warn!(story = %id, error = %err, "story text: not read"),
            }
        }
        whole::name_all(&mut stories, &self.calls);
        stories
    }
}

/// The answer to `command` over the chat's `stories`. Writes the file of a `save`.
pub(super) fn answer(
    stories: &[Whole],
    command: &StoryCommand,
    loc: &'static Locale,
) -> FileProgress {
    if stories.is_empty() {
        return FileProgress::Failed(loc.t("ui.story.err.none").to_string());
    }
    let answered = match command {
        StoryCommand::List => Ok(FileProgress::Stories(lines(stories, loc))),
        StoryCommand::View { target } => {
            pick(stories, target.as_deref(), loc).map(|at| view(stories, at, loc))
        }
        StoryCommand::Save { line } => save(stories, line, loc).map(|out| out.run(loc)),
    };
    answered.unwrap_or_else(FileProgress::Failed)
}

fn lines(stories: &[Whole], loc: &'static Locale) -> Vec<StoryLine> {
    let line = |story: &Whole| StoryLine {
        name: story.name().to_string(),
        state: state(story, loc),
    };
    stories.iter().map(line).collect()
}

/// Which chapters there are, of how many, and the one that waits.
pub(super) fn state(story: &Whole, loc: &'static Locale) -> String {
    if story.chapters.is_empty() {
        return loc.t("ui.story.no_chapters").to_string();
    }
    let numbers = story.chapter_numbers();
    let mut said = match story.planned {
        Some(planned) => loc.tf(
            "ui.story.chapters_of",
            &[("numbers", &numbers), ("planned", &planned.to_string())],
        ),
        None => loc.tf("ui.story.chapters", &[("numbers", &numbers)]),
    };
    if let Some(waiting) = story.waiting {
        let number = waiting.to_string();
        said.push_str(&loc.tf("ui.story.waiting", &[("number", &number)]));
    }
    said
}

fn view(stories: &[Whole], at: usize, loc: &'static Locale) -> FileProgress {
    let story = &stories[at];
    let text = story.markdown();
    let save = if stories.len() == 1 {
        "/story save".to_string()
    } else {
        format!("/story save #{}", at + 1)
    };
    FileProgress::Viewed(FileView::new(
        format!("story://{}/{}", story.chat, story.id),
        story.name().to_string(),
        format!("{} · {}", state(story, loc), format_bytes(text.len())),
        &text,
        ViewKind::Markdown,
        save,
    ))
}

/// What `/story save <line>` writes — the story it names, or the chat's only one — and
/// where the rest of the line says.
pub(super) fn save(
    stories: &[Whole],
    line: &str,
    loc: &'static Locale,
) -> Result<WriteOut, String> {
    let (target, path) = match split_save(line, |t| resolve(stories, t) != Resolved::Nothing) {
        Some(said) => (Some(said.target), said.path),
        // Nothing in it is a story of this chat, so all of it is the path.
        None => (None, whole_path(line)),
    };
    let story = &stories[pick(stories, target.as_deref(), loc)?];
    let file_name = format!("{}.md", story.name());
    Ok(WriteOut {
        name: story.name().to_string(),
        // An id is safe as a file name everywhere; a title may hold nothing a name is made of.
        file_name: sanitize_name(&file_name).unwrap_or_else(|| format!("{}.md", story.id)),
        source: Source::Text(story.markdown()),
        path,
        detail: Some(state(story, loc)),
    })
}

fn resolve(stories: &[Whole], target: &str) -> Resolved {
    resolve_handle_by(stories, target, Whole::matches, |n| {
        n.checked_sub(1).filter(|&at| at < stories.len())
    })
}

/// The story a command means — the one it names, or the only one there is — with a chapter
/// to show; otherwise why there is none, with the names that would do.
fn pick(stories: &[Whole], target: Option<&str>, loc: &'static Locale) -> Result<usize, String> {
    let names = |at: &mut dyn Iterator<Item = usize>| -> String {
        at.map(|i| format!("\n• #{} {} ({})", i + 1, stories[i].name(), stories[i].id))
            .collect()
    };
    let at = match target.map(|t| (t, resolve(stories, t))) {
        Some((_, Resolved::One(at))) => at,
        Some((_, Resolved::Shared(hits))) => {
            let these = names(&mut hits.into_iter());
            return Err(loc.tf("ui.story.err.which", &[("stories", &these)]));
        }
        Some((target, Resolved::Nothing)) => {
            let range = handle_range(stories.len());
            let all = names(&mut (0..stories.len()));
            return Err(loc.tf(
                "ui.story.err.unknown",
                &[("target", target), ("range", &range), ("stories", &all)],
            ));
        }
        None if stories.len() == 1 => 0,
        None => {
            let all = names(&mut (0..stories.len()));
            return Err(loc.tf("ui.story.err.which", &[("stories", &all)]));
        }
    };
    if stories[at].chapters.is_empty() {
        let name = stories[at].name();
        return Err(loc.tf("ui.story.err.no_chapters", &[("name", name)]));
    }
    Ok(at)
}
