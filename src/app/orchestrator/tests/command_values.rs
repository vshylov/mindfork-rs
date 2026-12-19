//! Orchestrator tests — what the commands of a family may name in the open chat, and what a
//! folder of the disk has for one (docs/research/command-completion.md §3.11–§3.12): the answer is the chat's own list, with the
//! numbers `/file list` shows, and names the chat it is about. Part of the [`super`] module.

use super::files::open_chat;
use super::*;
use crate::entities::attachment::{AttachMode, Attachment};
use crate::entities::chat_file::{ChatFile, FileOrigin};
use crate::entities::message_image::MessageImage;
use crate::features::command_values::{Answer, Asked, FileUse, Kind};
use crate::features::tools::story::attachment_source;

/// Asks, and waits for what comes back from off the loop.
async fn asked(
    orch: &Orchestrator,
    rx: &mut UnboundedReceiver<AppEvent>,
    what: Asked,
) -> (Uuid, Answer) {
    orch.handle_command_values(what);
    let answered = wait_for(rx, |e| matches!(e, AppEvent::CommandValues { .. })).await;
    match answered {
        Some(AppEvent::CommandValues { chat, answer }) => (chat, answer),
        other => panic!("no answer: {other:?}"),
    }
}

fn shown(answer: &Answer, kind: Kind) -> Vec<(String, String)> {
    let (_, choices) = answer
        .iter()
        .find(|(k, _)| *k == kind)
        .unwrap_or_else(|| panic!("no {kind:?}"));
    let one = |v: &std::sync::Arc<crate::features::command_values::Value>| {
        (v.label.clone(), v.written.clone())
    };
    choices.values.iter().map(one).collect()
}

fn pair(label: &str, written: &str) -> (String, String) {
    (label.into(), written.into())
}

#[tokio::test]
async fn the_files_are_answered_with_the_numbers_of_the_one_list() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    let chat = orch.chats.iter_mut().find(|c| c.id == chat_id).unwrap();
    let attachment = |name: &str, source: &str| {
        Attachment::new(
            name,
            source.to_string(),
            "text".into(),
            4,
            AttachMode::Inline,
        )
    };
    chat.attachments.push(attachment("notes.md", "/a/notes.md"));
    chat.attachments.push(attachment("notes.md", "/b/notes.md"));
    chat.files
        .push(ChatFile::new("chart.csv", FileOrigin::Sandbox, b"a,b"));
    let mut message = Message::user("look");
    let picture = MessageImage::new("shot.png", "clipboard:9f", "image/png", 1, 1, "AAAA".into());
    message.images.push(picture);
    chat.messages.push(message);

    let (about, answer) = asked(&orch, &mut rx, Asked::Files).await;
    assert_eq!(about, chat_id);
    let all = [
        pair("#1 notes.md", "#1"),
        pair("#2 notes.md", "#2"),
        pair("#3 chart.csv", "chart.csv"),
        pair("#4 shot.png", "shot.png"),
    ];
    assert_eq!(shown(&answer, Kind::File(FileUse::Save)), all);
    assert_eq!(shown(&answer, Kind::File(FileUse::View)), all[..3]);
    assert_eq!(shown(&answer, Kind::File(FileUse::Remove)), all[..3]);

    // The numbers are the command's: what the list writes, the command finds.
    let (items, _) = orch.chat_file_list(chat_id);
    for (at, (_, written)) in all.iter().enumerate() {
        let found = orch.resolve_file_handle(&items, written).expect("one file");
        assert_eq!(found.handle, at + 1, "{written}");
    }
}

#[tokio::test]
async fn the_stories_are_answered_as_the_list_of_them_says() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    for (id, chapter) in [("harbour", 1), ("harbour", 2), ("tide", 1)] {
        let source = attachment_source(&chat_id.to_string(), id, chapter);
        let text = format!("## {chapter}");
        let attachment = Attachment::new("a chapter", source, text, 4, AttachMode::Inline);
        orch.chats[0].attachments.push(attachment);
    }
    let (_, answer) = asked(&orch, &mut rx, Asked::Stories).await;
    let both = [pair("#1 harbour", "harbour"), pair("#2 tide", "tide")];
    assert_eq!(shown(&answer, Kind::Story { saved: false }), both);
    assert_eq!(shown(&answer, Kind::Story { saved: true }), both);
    let detail = &answer[0].1.values[0].detail;
    assert!(detail.contains("1–2"), "{detail}");
    assert!(answer[0].1.needed);
}

/// The knowledge base is the profile's of the open chat, and with no chat open nothing is
/// answered.
#[tokio::test]
async fn the_sources_are_those_of_the_chats_profile() {
    use crate::entities::rag::RagDocument;
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    orch.handle_command_values(Asked::Sources);
    assert!(rx.try_recv().is_err(), "no chat, no answer");

    open_chat(&mut orch);
    let profile = orch.chats[0].profile_id;
    for (of, source) in [
        (profile, "/docs/a.md"),
        (profile, "/docs/b.md"),
        (Uuid::new_v4(), "/theirs/c.md"),
    ] {
        let document = RagDocument::new(of, source, "text", vec![1.0, 0.0]);
        orch.storage.db().rag_insert(&document).unwrap();
    }
    let (_, answer) = asked(&orch, &mut rx, Asked::Sources).await;
    let written: Vec<String> = shown(&answer, Kind::Source)
        .into_iter()
        .map(|(_, written)| written)
        .collect();
    assert_eq!(written, ["/docs/a.md", "/docs/b.md", "/docs"]);
}

/// A folder is the disk's and no chat's: it is answered with none open, and names the
/// command and the folder it is about.
#[tokio::test]
async fn a_folder_is_read_for_the_command_that_asked() {
    use crate::features::command_paths::{Closed, PathFor};
    let (dir, orch, mut rx) = bare_orch_rx();
    std::fs::create_dir(dir.path().join("books")).unwrap();
    std::fs::write(dir.path().join("a.md"), "text").unwrap();
    let root = format!("{}/", dir.path().display());
    let row = |line: &str| crate::features::command_catalog::find(line).unwrap();
    let mut read = async |line: &str, folder: &str| {
        orch.handle_read_folder(PathFor::Command(row(line)), folder.to_string());
        let answered = wait_for(&mut rx, |e| matches!(e, AppEvent::FolderRead { .. })).await;
        let Some(AppEvent::FolderRead {
            asker: PathFor::Command(command),
            folder: of,
            found,
        }) = answered
        else {
            panic!("no answer");
        };
        assert_eq!((command.line, of.as_str()), (line, folder));
        found
    };
    let labels = |found: &crate::features::command_paths::Found| -> Vec<String> {
        let values = &found.as_ref().expect("a folder").values;
        values.iter().map(|v| v.label.clone()).collect()
    };
    let attach = read("/file attach", &root).await;
    assert!(labels(&attach).contains(&"books/".to_string()));
    assert!(labels(&attach).contains(&"a.md".to_string()));
    let project = read("/project attach", &root).await;
    assert!(!labels(&project).contains(&"a.md".to_string()));
    let missing = read("/rag add", &format!("{root}gone/")).await;
    assert_eq!(*missing, Err(Closed::Missing));
}
