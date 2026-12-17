//! Orchestrator tests — a chat's stories as whole texts (`/story`,
//! docs/research/file-view-and-story-text.md §3.3–§3.4): gathered from the chat and the
//! story's own database, picked by what the line names, shown and written out.
//! Part of the [`super`] module (fixtures in mod.rs).

use std::time::Duration;

use super::files::{drain, failure, open_chat};
use super::*;
use crate::app::orchestrator::files_out::Source;
use crate::app::orchestrator::story_text::{Shelf, answer, save};
use crate::entities::attachment::{AttachMode, Attachment};
use crate::features::file_command::FileProgress;
use crate::features::story::run::tests::{approved, at_checkpoint, write_story};
use crate::features::story::whole::Whole;
use crate::features::story_command::StoryCommand;
use crate::features::tools::story::attachment_source;
use crate::shared::i18n::{Lang, Locale, locale};

fn en() -> &'static Locale {
    locale(Lang::En)
}

fn story(id: &str, title: Option<&str>, chapters: &[u32]) -> Whole {
    Whole {
        chat: "c".into(),
        id: id.into(),
        title: title.map(str::to_string),
        chapters: chapters
            .iter()
            .map(|&n| (n, format!("## Chapter {n}\n\nText {n}.")))
            .collect(),
        planned: None,
        waiting: None,
    }
}

fn view(target: Option<&str>) -> StoryCommand {
    StoryCommand::View {
        target: target.map(str::to_string),
    }
}

fn refused(stories: &[Whole], command: &StoryCommand) -> String {
    match answer(stories, command, en()) {
        FileProgress::Failed(msg) => msg,
        other => panic!("refused, not {other:?}"),
    }
}

/// The story at its first checkpoint, through the command as the loop runs it: the
/// database says how many chapters are planned and that this one waits, and the chapter is
/// read from there though nothing is attached.
#[tokio::test]
async fn a_story_is_read_from_its_database_when_its_chapters_left_the_chat() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    orch.config.interface.language = Lang::En;
    let chat = open_chat(&mut orch);
    let json = orch.storage.json();
    let (db, log) = (
        json.story_db(&chat.to_string(), "the-harbour"),
        json.story_log(&chat.to_string(), "the-harbour"),
    );
    write_story(&db, &log, at_checkpoint).await;
    let (open_tx, mut open_rx) = unbounded_channel();
    orch.open_tx = open_tx;

    orch.handle_story(view(None));
    let res = tokio::time::timeout(Duration::from_secs(10), open_rx.recv())
        .await
        .expect("the read ends")
        .expect("an outcome");
    orch.handle_open_result(res);
    let shown = drain(&mut rx).into_iter().find_map(|e| match e {
        AppEvent::FileProgress(FileProgress::Viewed(view)) => Some(view),
        _ => None,
    });
    let shown = shown.expect("the story");
    assert_eq!(shown.text, "## One\n\nThe ferry never came.\n");
    assert_eq!(
        shown.name, "the-harbour",
        "no call in the chat says a title"
    );
    assert!(
        shown.detail.contains("1 of") && shown.detail.contains("chapter 1 is not accepted yet"),
        "{}",
        shown.detail
    );
}

/// A clone of the chat has the chapters and no database under its own id; a canon with no
/// chapter yet is listed and has nothing to show.
#[tokio::test]
async fn a_clone_reads_its_attachments_and_a_canon_has_nothing_to_show() {
    let (_dir, mut orch, _rx) = bare_orch_rx();
    let chat = open_chat(&mut orch);
    let json = orch.storage.json();
    let (db, log) = (
        json.story_db(&chat.to_string(), "fresh"),
        json.story_log(&chat.to_string(), "fresh"),
    );
    write_story(&db, &log, approved).await;
    let source = attachment_source("the-original-chat", "t", 1);
    let text = "## One".to_string();
    let attachment = Attachment::new("t — 1.md", source, text, 6, AttachMode::Inline);
    orch.chats[0].attachments.push(attachment);

    let stories = Shelf::of(&orch.chats[0], orch.storage.clone()).stories();
    let ids: Vec<&str> = stories.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["fresh", "t"]);
    assert_eq!(stories[1].planned, None);

    let FileProgress::Stories(lines) = answer(&stories, &StoryCommand::List, en()) else {
        panic!("a list");
    };
    let said: Vec<&str> = lines.iter().map(|l| l.state.as_str()).collect();
    assert_eq!(said, ["no chapter is written yet", "chapters: 1"]);
    let msg = refused(&stories, &view(Some("fresh")));
    assert!(msg.contains("fresh") && msg.contains("no chapter"), "{msg}");
}

#[test]
fn the_only_story_needs_no_name_and_several_ask_which() {
    let one = [story("tourist", Some("The tourist"), &[1, 2])];
    for target in [
        None,
        Some("#1"),
        Some("1"),
        Some("the TOURIST"),
        Some("tourist"),
    ] {
        let FileProgress::Viewed(shown) = answer(&one, &view(target), en()) else {
            panic!("shown for {target:?}");
        };
        assert_eq!(shown.name, "The tourist");
        assert!(shown.text.starts_with("# The tourist\n\n## Chapter 1"));
        assert!(
            shown.detail.starts_with("chapters: 1–2 · "),
            "{}",
            shown.detail
        );
    }

    let two = [
        story("harbour", None, &[1]),
        story("tourist", Some("The tourist"), &[1]),
    ];
    let msg = refused(&two, &view(None));
    assert!(
        msg.contains("#1 harbour") && msg.contains("#2 The tourist (tourist)"),
        "{msg}"
    );
    let msg = refused(&two, &view(Some("ferry")));
    assert!(msg.contains("ferry") && msg.contains("#1–#2"), "{msg}");
    assert!(refused(&two, &view(Some("#0"))).contains("#0"));
    // Two stories of one title are told apart by their ids.
    let same = [
        story("tourist", Some("The tourist"), &[1]),
        story("tourist-2", Some("The tourist"), &[1]),
    ];
    let msg = refused(&same, &view(Some("The tourist")));
    assert!(
        msg.contains("(tourist)") && msg.contains("(tourist-2)"),
        "{msg}"
    );

    for command in [StoryCommand::List, view(None)] {
        assert!(refused(&[], &command).contains("no story"));
    }
}

/// A long story ends on the command that writes all of it — by its number where the bare
/// one would ask which.
#[test]
fn a_story_too_long_for_the_feed_names_its_save() {
    let mut long = story("tourist", None, &[1]);
    let text = "line\n".repeat(crate::features::file_view::VIEW_LINES + 5);
    long.chapters.insert(1, text);
    let cut = |stories: &[Whole], target: &str| match answer(stories, &view(Some(target)), en()) {
        FileProgress::Viewed(shown) => shown.cut,
        other => panic!("shown, not {other:?}"),
    };
    assert_eq!(
        cut(std::slice::from_ref(&long), "tourist").as_deref(),
        Some("/story save")
    );
    let two = [story("harbour", None, &[1]), long];
    assert_eq!(cut(&two, "tourist").as_deref(), Some("/story save #2"));
}

#[test]
fn a_save_line_is_a_story_a_path_both_or_neither() {
    let one = [story("tourist", Some("The: tourist"), &[1])];
    let plan = |stories: &[Whole], line: &str| {
        let out = save(stories, line, en()).expect("planned");
        assert_eq!(out.source, Source::Text(stories[0].markdown()));
        (out.file_name, out.path)
    };
    let (file_name, path) = plan(&one, "");
    assert!(
        file_name.ends_with("tourist.md") && !file_name.contains(':'),
        "a name a file system takes: {file_name}"
    );
    assert_eq!(path, None);
    for (line, path) in [
        ("my tales/a b.md", Some("my tales/a b.md")),
        ("\"my tales/a b.md\"", Some("my tales/a b.md")),
        ("\"2 parts.md\"", Some("2 parts.md")),
        ("#1 a.md", Some("a.md")),
        ("The: tourist a.md", Some("a.md")),
        ("tourist", None),
    ] {
        assert_eq!(plan(&one, line).1.as_deref(), path, "{line:?}");
    }

    let two = [one[0].clone(), story("harbour", None, &[1])];
    assert_eq!(plan(&two, "tourist a.md").1.as_deref(), Some("a.md"));
    let asked = save(&two, "a.md", en()).expect_err("which one?");
    assert!(asked.contains("#2 harbour"), "{asked}");
}

#[test]
fn a_saved_story_says_where_it_is_and_what_is_in_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut unfinished = story("tourist", Some("The tourist"), &[1, 2]);
    unfinished.planned = Some(3);
    unfinished.waiting = Some(2);
    let line = dir.path().display().to_string();
    let said = answer(
        std::slice::from_ref(&unfinished),
        &StoryCommand::Save { line },
        en(),
    );
    let FileProgress::Written { name, path, detail } = said else {
        panic!("written, not {said:?}");
    };
    assert_eq!(name, "The tourist");
    assert!(path.ends_with("The tourist.md"), "{path}");
    assert_eq!(
        detail.as_deref(),
        Some("chapters: 1–2 of 3, chapter 2 is not accepted yet")
    );
    let written = std::fs::read_to_string(dir.path().join("The tourist.md")).unwrap();
    assert_eq!(written, unfinished.markdown());
}

#[test]
fn a_story_command_with_no_chat_open_is_answered() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    orch.handle_story(StoryCommand::List);
    assert!(failure(drain(&mut rx)).is_some());
}
