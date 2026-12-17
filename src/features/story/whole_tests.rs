//! Tests of a story gathered into one text (docs/research/file-view-and-story-text.md
//! §3.3–§3.4).

use serde_json::json;

use super::{Whole, add_stored, attached, name_all};
use crate::entities::attachment::{AttachMode, Attachment};
use crate::entities::message::Message;
use crate::features::tools::story::{STORY_CREATE_ID, attachment_source};
use crate::shared::storage::story::{GivenChapter, StoryText};

const CHAT: &str = "372cc1fb";

fn chapter(chat: &str, id: &str, n: u32, text: &str) -> Attachment {
    let source = attachment_source(chat, id, n);
    let name = format!("{id} — глава {n}.md");
    Attachment::new(name, source, text.into(), text.len(), AttachMode::Inline)
}

fn given(number: u32, text: &str, accepted: bool) -> GivenChapter {
    GivenChapter {
        number,
        text: text.into(),
        accepted,
    }
}

fn created(arguments: serde_json::Value) -> Message {
    let mut message = Message::assistant("");
    let call = json!({"id": "c0", "name": STORY_CREATE_ID, "arguments": arguments});
    message.tool_calls = vec![serde_json::from_value(call).unwrap()];
    message
}

#[test]
fn chapters_are_gathered_by_their_source_whatever_their_order() {
    let file = Attachment::new("a.md", "/tmp/a.md", "x".into(), 1, AttachMode::Inline);
    let mut odd = chapter(CHAT, "турист", 4, "x");
    odd.source = format!("story://{CHAT}/турист/chapter/04");
    let stories = attached(&[
        chapter(CHAT, "турист", 10, "ten"),
        file,
        chapter(CHAT, "турист", 2, "two"),
        chapter(CHAT, "other", 1, "one"),
        odd,
        chapter("another-chat", "турист", 1, "a clone's"),
    ]);
    let said: Vec<(&str, &str, Vec<u32>)> = stories
        .iter()
        .map(|s| {
            (
                s.chat.as_str(),
                s.id.as_str(),
                s.chapters.keys().copied().collect(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (CHAT, "турист", vec![2, 10]),
            (CHAT, "other", vec![1]),
            ("another-chat", "турист", vec![1]),
        ],
        "chapter 10 after 2, and nothing that is not a chapter"
    );
}

/// A chapter taken out of the chat to save context is still the story's; one that is
/// attached is the text the person was given, whatever the database holds.
#[test]
fn the_database_fills_in_the_chapters_that_are_not_attached() {
    let mut stories = attached(&[chapter(CHAT, "t", 2, "attached two")]);
    let stored = StoryText {
        planned: 4,
        chapters: vec![
            given(1, "stored one", true),
            given(2, "stored two", true),
            given(3, "stored three", false),
        ],
    };
    add_stored(&mut stories, CHAT, "t", stored);
    let [story] = stories.as_slice() else {
        panic!("one story: {stories:?}");
    };
    let texts: Vec<&str> = story.chapters.values().map(String::as_str).collect();
    assert_eq!(texts, ["stored one", "attached two", "stored three"]);
    assert_eq!((story.planned, story.waiting), (Some(4), Some(3)));

    // A story none of whose chapters is attached is there too.
    let empty = StoryText {
        planned: 2,
        chapters: Vec::new(),
    };
    add_stored(&mut stories, CHAT, "new", empty);
    assert_eq!(stories.len(), 2);
    assert!(stories[1].chapters.is_empty());
}

#[test]
fn a_title_is_the_one_the_story_was_created_with() {
    let mut stories = attached(&[
        chapter(CHAT, "простой-турист", 1, "x"),
        chapter(CHAT, "простой-турист-2", 1, "x"),
        chapter(CHAT, "harbour", 1, "x"),
        chapter(CHAT, "простой-туристка", 1, "x"),
    ]);
    let messages = [
        created(json!({"title": " Простой турист ", "canon": {}})),
        created(json!({"canon": {"title": "Harbour"}})),
        // A revision of a draft names its story and carries no title.
        created(json!({"story": "harbour", "canon": {}})),
        Message::user("Простой туристка"),
    ];
    name_all(&mut stories, &messages);
    let said: Vec<(&str, Option<&str>)> = stories
        .iter()
        .map(|s| (s.id.as_str(), s.title.as_deref()))
        .collect();
    assert_eq!(
        said,
        [
            ("harbour", Some("Harbour")),
            ("простой-турист", Some("Простой турист")),
            ("простой-турист-2", Some("Простой турист")),
            ("простой-туристка", None),
        ]
    );
    assert_eq!(stories[3].name(), "простой-туристка");
    assert!(stories[1].matches("ПРОСТОЙ ТУРИСТ") && stories[1].matches("простой-турист"));
    assert!(!stories[3].matches("Простой турист"));
}

#[test]
fn the_text_is_the_title_and_the_chapters_under_their_headings() {
    let mut stories = attached(&[
        chapter(CHAT, "t", 1, "## Жёлтый пуховик\n\nДождь.\n\n"),
        chapter(CHAT, "t", 2, "  No heading.\n"),
    ]);
    assert_eq!(
        stories[0].markdown(),
        "## Жёлтый пуховик\n\nДождь.\n\n## 2\n\nNo heading.\n"
    );
    stories[0].title = Some("Простой турист".into());
    assert!(
        stories[0]
            .markdown()
            .starts_with("# Простой турист\n\n## Жёлтый пуховик\n\n")
    );
}

#[test]
fn chapter_numbers_join_their_runs() {
    let mut story = Whole::new(CHAT, "t");
    assert_eq!(story.chapter_numbers(), "");
    for n in [1, 2, 3, 5, 8, 9] {
        story.chapters.insert(n, String::new());
    }
    assert_eq!(story.chapter_numbers(), "1–3, 5, 8–9");
}
