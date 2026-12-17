//! Orchestrator tests — a chat's file shown in the feed and written to disk
//! (docs/research/file-view-and-story-text.md §3.1–§3.2): what a handle is shown as, what
//! is refused and with which way on, what is written for each kind of item and where.
//! Part of the [`super`] module (fixtures in mod.rs).

use super::files::{PNG, drain, failure, open_chat};
use super::*;
use crate::app::orchestrator::files_out::{Source, WriteOut};
use crate::entities::attachment::{AttachMode, Attachment};
use crate::entities::chat_file::{ChatFile, FileOrigin};
use crate::entities::message_image::MessageImage;
use crate::features::file_command::FileProgress;
use crate::features::file_view::{FileView, ViewKind};

const CHAPTER: &str = "простой-турист — глава 1.md";

fn attach(orch: &mut Orchestrator, chat_id: Uuid, name: &str, text: &str) {
    let source = format!("/somewhere/{name}");
    let attachment = Attachment::new(name, source, text.into(), text.len(), AttachMode::Inline);
    let chat = orch.chats.iter_mut().find(|c| c.id == chat_id).unwrap();
    chat.attachments.push(attachment);
}

/// A file a call stored: its bytes in the chat's folder and its listing.
fn keep(orch: &mut Orchestrator, chat_id: Uuid, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let dir = orch.stored_files_dir(chat_id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), bytes).unwrap();
    let chat = orch.chats.iter_mut().find(|c| c.id == chat_id).unwrap();
    chat.files
        .push(ChatFile::new(name, FileOrigin::Sandbox, bytes));
    dir.join(name)
}

fn show_picture(orch: &mut Orchestrator, chat_id: Uuid, data: &str) {
    let mut message = Message::user("look");
    let image = MessageImage::new("shot.png", "clipboard:9f", "image/png", 1, 1, data.into());
    message.images.push(image);
    let chat = orch.chats.iter_mut().find(|c| c.id == chat_id).unwrap();
    chat.messages.push(message);
}

fn viewed(events: Vec<AppEvent>) -> FileView {
    let mut events = events.into_iter();
    events
        .find_map(|e| match e {
            AppEvent::FileProgress(FileProgress::Viewed(view)) => Some(view),
            _ => None,
        })
        .expect("a text to show")
}

/// Views `target`, whose text is read off the loop, and lands what comes back.
async fn view_stored(
    orch: &mut Orchestrator,
    rx: &mut UnboundedReceiver<AppEvent>,
    target: &str,
) -> Vec<AppEvent> {
    let (open_tx, mut open_rx) = unbounded_channel();
    orch.open_tx = open_tx;
    orch.handle_file_view(target.into());
    let res = tokio::time::timeout(Duration::from_secs(10), open_rx.recv())
        .await
        .expect("the work ends")
        .expect("an outcome");
    orch.handle_open_result(res);
    drain(rx)
}

#[test]
fn an_attachment_is_shown_as_what_its_name_says_it_is() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    attach(&mut orch, chat_id, CHAPTER, "## One\n\nText.");
    attach(&mut orch, chat_id, "main.rs", "fn main() {}");
    // A document whose original is kept: the text read out of it, whatever its extension.
    attach(&mut orch, chat_id, "page.html", "The readable text.");
    let original = ChatFile::new("page.html", FileOrigin::Attached, b"<html>");
    let chat = orch.chats.iter_mut().find(|c| c.id == chat_id).unwrap();
    chat.attachments[2].file_id = Some(original.id);
    chat.files.push(original);

    for (target, name, text, kind) in [
        (CHAPTER, CHAPTER, "## One\n\nText.", ViewKind::Markdown),
        (
            "#2",
            "main.rs",
            "fn main() {}",
            ViewKind::Code { lang: "rs".into() },
        ),
        ("3", "page.html", "The readable text.", ViewKind::Plain),
    ] {
        orch.handle_file_view(target.into());
        let view = viewed(drain(&mut rx));
        assert_eq!((view.name.as_str(), view.text.as_str()), (name, text));
        assert_eq!(view.kind, kind, "{target}");
        assert_eq!(view.cut, None);
    }
}

/// A text the feed does not take whole names its own number in the way to the rest.
#[test]
fn a_long_attachment_is_cut_and_names_its_save() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    attach(&mut orch, chat_id, "a.txt", "short");
    let long = "line\n".repeat(crate::features::file_view::VIEW_LINES + 5);
    attach(&mut orch, chat_id, "b.txt", &long);
    orch.handle_file_view("b.txt".into());
    let view = viewed(drain(&mut rx));
    assert_eq!(view.cut.as_deref(), Some("/file save #2"));
}

#[tokio::test]
async fn a_stored_text_is_read_in_its_own_encoding_and_a_binary_is_refused_with_a_way_on() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    let prose = "Это обычный текст на русском языке, записанный в старой кодировке.";
    let (cp1251, _, _) = encoding_rs::WINDOWS_1251.encode(prose);
    keep(&mut orch, chat_id, "old.csv", &cp1251);
    // A picture's bytes as they are: its header holds zeros, which no text does.
    let png = [PNG, b"\0\0\0\rIHDR\0\0"].concat();
    keep(&mut orch, chat_id, "chart.png", &png);

    let view = viewed(view_stored(&mut orch, &mut rx, "old.csv").await);
    assert_eq!(view.text, prose);

    let msg = failure(view_stored(&mut orch, &mut rx, "#2").await).expect("a refusal");
    assert!(
        msg.contains("/file open #2") && msg.contains("/file save #2"),
        "{msg}"
    );

    // The copy is gone from the folder: said, and not as "not text".
    std::fs::remove_file(orch.stored_files_dir(chat_id).join("old.csv")).unwrap();
    let msg = failure(view_stored(&mut orch, &mut rx, "old.csv").await).expect("a refusal");
    assert!(
        msg.contains("old.csv") && !msg.contains("/file open"),
        "{msg}"
    );
}

#[test]
fn a_picture_is_refused_and_an_unknown_name_points_at_the_list() {
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    show_picture(&mut orch, chat_id, "AAAA");
    orch.handle_file_view("shot.png".into());
    let msg = failure(drain(&mut rx)).expect("a refusal");
    assert!(msg.contains("/file save #1"), "{msg}");

    assert_eq!(orch.plan_save("nothing.md a.md"), None);
    let msg = failure(drain(&mut rx)).expect("a refusal");
    assert!(
        msg.contains("nothing.md") && msg.contains("/file list"),
        "{msg}"
    );
    assert_eq!(orch.plan_save("#7 a.md"), None);
    let msg = failure(drain(&mut rx)).expect("a refusal");
    assert!(msg.contains("#7") && msg.contains("#1"), "{msg}");
}

/// What each kind of item is written from, and the name it gets when the path gives none.
#[test]
fn a_save_plans_the_bytes_the_chat_keeps() {
    let (_dir, mut orch, _rx) = bare_orch_rx();
    let chat_id = open_chat(&mut orch);
    attach(&mut orch, chat_id, CHAPTER, "## One");
    attach(&mut orch, chat_id, "A page: its title", "The page.");
    let copy = keep(&mut orch, chat_id, "chart.png", PNG);
    show_picture(&mut orch, chat_id, "AAAA");

    let plan = |line: &str| {
        let out = orch.plan_save(line).expect("planned");
        (out.source, out.file_name, out.path)
    };
    assert_eq!(
        plan(&format!("{CHAPTER} out dir/one.md")),
        (
            Source::Text("## One".into()),
            CHAPTER.into(),
            Some("out dir/one.md".into())
        )
    );
    let (source, file_name, path) = plan("#2");
    assert_eq!(source, Source::Text("The page.".into()));
    assert_eq!(path, None);
    assert!(
        file_name.ends_with(".txt") && !file_name.contains(':'),
        "a name a file system takes: {file_name}"
    );
    assert_eq!(plan("chart.png").0, Source::Copy(copy));
    assert_eq!(plan("#4").0, Source::Picture("AAAA".into()));
}

fn text_out(path: Option<String>) -> WriteOut {
    WriteOut {
        name: "Глава".into(),
        file_name: "глава.md".into(),
        source: Source::Text("текст".into()),
        path,
        detail: None,
    }
}

fn run(out: WriteOut) -> FileProgress {
    out.run(crate::shared::i18n::locale(crate::shared::i18n::Lang::En))
}

#[test]
fn a_save_goes_where_it_was_told_and_never_over_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name).display().to_string();

    let FileProgress::Written { name, path, .. } = run(text_out(Some(at("a.md")))) else {
        panic!("written");
    };
    assert_eq!(name, "Глава");
    assert!(std::path::Path::new(&path).is_absolute(), "{path}");
    assert_eq!(std::fs::read_to_string(at("a.md")).unwrap(), "текст");

    // A folder takes the file under its own name.
    assert!(matches!(
        run(text_out(Some(dir.path().display().to_string()))),
        FileProgress::Written { .. }
    ));
    assert_eq!(std::fs::read_to_string(at("глава.md")).unwrap(), "текст");

    // What is there stays.
    std::fs::write(at("mine.md"), "mine").unwrap();
    for taken in [at("mine.md"), dir.path().display().to_string()] {
        let FileProgress::Failed(msg) = run(text_out(Some(taken))) else {
            panic!("refused");
        };
        assert!(msg.contains("already exists"), "{msg}");
    }
    assert_eq!(std::fs::read_to_string(at("mine.md")).unwrap(), "mine");

    // No such folder: said as that.
    for missing in [at("no/such/a.md"), at("no/such/")] {
        let FileProgress::Failed(msg) = run(text_out(Some(missing))) else {
            panic!("refused");
        };
        assert!(msg.contains("no such folder"), "{msg}");
    }

    // `~` is the home folder: the refusal names the place looked at.
    let FileProgress::Failed(msg) = run(text_out(Some("~/no-such-folder-here/a.md".into()))) else {
        panic!("refused");
    };
    let home = directories::BaseDirs::new().expect("a home folder");
    let looked_at = home.home_dir().join("no-such-folder-here");
    let looked_at = looked_at.display().to_string();
    assert!(msg.contains(&looked_at), "{msg}");
}

#[test]
fn a_copy_and_a_picture_are_written_byte_for_byte() {
    use base64::Engine as _;
    let dir = tempfile::tempdir().unwrap();
    let from = dir.path().join("kept.png");
    std::fs::write(&from, PNG).unwrap();
    crate::shared::os_open::set_zone(&from, crate::shared::os_open::FROM_ELSEWHERE).unwrap();
    let encoded = base64::engine::general_purpose::STANDARD.encode(PNG);
    for (name, source) in [
        ("copy.png", Source::Copy(from.clone())),
        ("picture.png", Source::Picture(encoded)),
    ] {
        let to = dir.path().join(name);
        let mut out = text_out(Some(to.display().to_string()));
        out.source = source;
        assert!(matches!(run(out), FileProgress::Written { .. }), "{name}");
        assert_eq!(std::fs::read(&to).unwrap(), PNG, "{name}");
    }
    // The mark of a download goes with the copy.
    assert_eq!(
        crate::shared::os_open::zone_of(&dir.path().join("copy.png")),
        crate::shared::os_open::zone_of(&from)
    );

    let mut gone = text_out(Some(dir.path().join("b.png").display().to_string()));
    gone.source = Source::Copy(dir.path().join("no.png"));
    let FileProgress::Failed(msg) = run(gone) else {
        panic!("refused");
    };
    assert!(msg.contains("could not read"), "{msg}");
    assert!(!dir.path().join("b.png").exists());
}

/// A write is answered wherever the person is by then: its path is the whole answer.
#[test]
fn a_written_file_is_noted_in_another_chat_too() {
    use crate::app::orchestrator::attachments::OpenResult;
    let (_dir, mut orch, mut rx) = bare_orch_rx();
    let asked_in = open_chat(&mut orch);
    open_chat(&mut orch);
    orch.handle_open_result(OpenResult {
        chat_id: asked_in,
        progress: FileProgress::Written {
            name: "a".into(),
            path: "/a".into(),
            detail: None,
        },
    });
    assert_eq!(drain(&mut rx).len(), 1);
}
