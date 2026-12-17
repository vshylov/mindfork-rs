//! A story of a chat as one text (docs/research/file-view-and-story-text.md §3.3–§3.4): its
//! chapters gathered from where they are kept, its title, and what there is to say about it.
//!
//! Two places hold a chapter and each misses a case. The chat's **attachments** are what the
//! person was given, and one is gone once it is taken out of the chat to save context. The
//! story's **database** keeps every chapter, but only under the chat the story was written
//! in: a clone of that chat has the attachments alone. So the attachments come first and the
//! database fills in what is missing.

use std::collections::BTreeMap;

use crate::entities::attachment::Attachment;
use crate::entities::chat_file::same_name;
use crate::entities::message::Message;
use crate::features::tools::story::{STORY_CREATE_ID, attachment_source};
use crate::shared::storage::story::StoryText;

use super::conversation::story_id;

/// A chat's story with the chapters there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Whole {
    /// The chat it was written in, as its chapters' sources name it.
    pub chat: String,
    pub id: String,
    /// As the person knows it; `None` where the chat does not say.
    pub title: Option<String>,
    /// The chapters by number.
    pub chapters: BTreeMap<u32, String>,
    /// How many its arc plans, where the database is here to say.
    pub planned: Option<u32>,
    /// The chapter that waits for the person's word.
    pub waiting: Option<u32>,
}

impl Whole {
    fn new(chat: &str, id: &str) -> Self {
        Self {
            chat: chat.to_owned(),
            id: id.to_owned(),
            title: None,
            chapters: BTreeMap::new(),
            planned: None,
            waiting: None,
        }
    }

    /// What the story is called: its title, or the id its files carry.
    pub fn name(&self) -> &str {
        self.title.as_deref().unwrap_or(&self.id)
    }

    /// Whether a name typed by the person is this story's.
    pub fn matches(&self, target: &str) -> bool {
        same_name(&self.id, target) || self.title.as_deref().is_some_and(|t| same_name(t, target))
    }

    /// The whole text in markdown: the title, then the chapters in order, each under its
    /// own heading or, when it has none, its number.
    pub fn markdown(&self) -> String {
        let mut parts = Vec::new();
        if let Some(title) = &self.title {
            parts.push(format!("# {title}"));
        }
        for (n, text) in &self.chapters {
            let text = text.trim();
            if !text.starts_with('#') {
                parts.push(format!("## {n}"));
            }
            parts.push(text.to_owned());
        }
        format!("{}\n", parts.join("\n\n"))
    }

    /// The numbers of the chapters there are, runs of them joined: `1–3, 5`.
    pub fn chapter_numbers(&self) -> String {
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for &n in self.chapters.keys() {
            match runs.last_mut() {
                Some((_, last)) if *last + 1 == n => *last = n,
                _ => runs.push((n, n)),
            }
        }
        let said = runs.into_iter().map(|(first, last)| {
            if first == last {
                first.to_string()
            } else {
                format!("{first}–{last}")
            }
        });
        said.collect::<Vec<_>>().join(", ")
    }
}

/// The stories whose chapters are attached to a chat.
pub fn attached(attachments: &[Attachment]) -> Vec<Whole> {
    let mut stories = Vec::new();
    for attachment in attachments {
        if let Some((chat, id, n)) = chapter_of(&attachment.source) {
            let story = entry(&mut stories, chat, id);
            story.chapters.insert(n, attachment.text.clone());
        }
    }
    stories
}

/// The story `id` of `chat` among `stories`, added when it is not there.
fn entry<'a>(stories: &'a mut Vec<Whole>, chat: &str, id: &str) -> &'a mut Whole {
    let found = stories.iter().position(|s| s.chat == chat && s.id == id);
    let at = found.unwrap_or_else(|| {
        stories.push(Whole::new(chat, id));
        stories.len() - 1
    });
    &mut stories[at]
}

/// The chat, the story and the chapter a source names, when it is a chapter's.
fn chapter_of(source: &str) -> Option<(&str, &str, u32)> {
    let mut parts = source.strip_prefix("story://")?.splitn(3, '/');
    let (chat, id, rest) = (parts.next()?, parts.next()?, parts.next()?);
    let n = rest.strip_prefix("chapter/")?.parse().ok()?;
    // Only what the landing itself writes: a source that merely resembles one is not ours.
    (attachment_source(chat, id, n) == source).then_some((chat, id, n))
}

/// Adds what story `id` of `chat` keeps in its database: the chapters that are not attached,
/// and how far it has come.
pub fn add_stored(stories: &mut Vec<Whole>, chat: &str, id: &str, stored: StoryText) {
    let story = entry(stories, chat, id);
    story.planned = Some(stored.planned);
    for chapter in stored.chapters {
        if !chapter.accepted {
            story.waiting = Some(chapter.number);
        }
        story.chapters.entry(chapter.number).or_insert(chapter.text);
    }
}

/// Puts the stories in order and gives each its title: the one the chat's own
/// `story_create` call carried, which is where a title is said and the only place it is
/// kept. `messages` — the chat's, oldest first.
pub fn name_all(stories: &mut [Whole], messages: &[Message]) {
    stories.sort_by(|a, b| (&a.id, &a.chat).cmp(&(&b.id, &b.chat)));
    let titles: Vec<String> = messages
        .iter()
        .rev()
        .flat_map(|m| m.tool_calls.iter().rev())
        .filter(|call| call.name == STORY_CREATE_ID)
        .filter_map(|call| title_in(&call.arguments))
        .collect();
    for story in stories {
        story.title = titles.iter().find(|t| is_id_of(&story.id, t)).cloned();
    }
}

/// The title a `story_create` call gave, beside the canon or, as some models write it,
/// inside.
fn title_in(arguments: &serde_json::Value) -> Option<String> {
    [arguments.get("title"), arguments.pointer("/canon/title")]
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .map(str::trim)
        .find(|t| !t.is_empty())
        .map(str::to_owned)
}

/// Whether a story titled `title` got the id `id`: the one made of it, or that with the
/// number a taken one is given.
fn is_id_of(id: &str, title: &str) -> bool {
    let made = story_id(title, |_| false);
    id.strip_prefix(&made).is_some_and(|rest| {
        rest.is_empty()
            || rest
                .strip_prefix('-')
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

#[cfg(test)]
#[path = "whole_tests.rs"]
mod tests;
