//! The paths of the disk in the list over the box: what `Enter` does at each step down a
//! path, what is said of a folder that has nothing to show, when a folder is asked for
//! (docs/research/command-completion.md §3.12). What a folder holds for a command is tested
//! beside it, in `features::command_paths`.

#![cfg(test)]

use std::fs;

use super::completion_tests::{WINDOW, chat, frame, has, press, typed};
use super::*;
use crate::entities::subagent::ChildView;
use crate::features::chat_inputs::ChatInput;
use crate::features::command_completion::{Item, Offer};
use crate::features::command_paths::{self, PathFor};
use crate::features::command_values::{self as values};
use crate::features::export_command::ExportFormat;
use crate::features::story::whole::Whole;

const OPEN: Uuid = Uuid::from_u128(1);

/// A folder with other folders in it, and its path with a separator after it. The paths
/// are typed with `/`, which both systems read.
fn tree() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    for folder in ["docs", "docs/deep", "drafts", ".hidden", "empty"] {
        fs::create_dir(dir.path().join(folder)).unwrap();
    }
    for file in [
        "docs/one.md",
        "document.md",
        "photo",
        "photo.png",
        "annual report.pdf",
        "docs/check-results.md",
        ".env",
    ] {
        fs::write(dir.path().join(file), "text").unwrap();
    }
    let root = format!("{}/", dir.path().display()).replace('\\', "/");
    (dir, root)
}

/// Answers what the screen asks of the disk, as the orchestrator does.
fn answer(s: &mut ChatScreen) {
    while let Some((row, folder)) = s.take_folder_request() {
        let found = command_paths::read(PathFor::Command(row), &folder, s.loc);
        s.set_folder(row, folder, found.into());
    }
}

fn retype(s: &mut ChatScreen, line: &str) {
    s.input.clear();
    s.input.insert_str(line);
    s.mark_input_changed();
    answer(s);
}

/// What `Enter` leaves in the box, or that it ran the line.
fn entered(s: &mut ChatScreen, line: &str) -> Result<String, Option<ChatIntent>> {
    retype(s, line);
    let ran = press(s, KeyCode::Enter);
    answer(s);
    match ran {
        None if !s.input.is_empty() => Ok(s.input.text()),
        ran => Err(ran),
    }
}

fn labels(s: &ChatScreen) -> Vec<String> {
    match s.offer() {
        Some(Offer::Rows(rows)) => rows
            .hits
            .iter()
            .map(|hit| match &hit.item {
                Item::Value(value) => value.label.clone(),
                Item::Command(row) => row.line.to_string(),
            })
            .collect(),
        other => panic!("{:?}: {other:?}", s.input.text()),
    }
}

/// The table of research §3.12: a beginning is completed, whatever the command, and a path
/// that is there runs.
#[test]
fn a_path_is_completed_until_it_is_one_the_command_takes() {
    let (_dir, root) = tree();
    let mut s = chat(WINDOW);
    for (line, left) in [
        // A folder is the way to a file, and no file: typed to its end, it is entered.
        ("/file attach {}doc", Some("/file attach {}docs/")),
        ("/file attach {}docs", Some("/file attach {}docs/")),
        ("/file attach {}docs/", Some("/file attach {}docs/deep/")),
        ("/file attach {}docs/o", Some("/file attach {}docs/one.md")),
        ("/file attach {}docs/one.md", None),
        ("/file attach {}document.md", None),
        (
            "/file attach {}report",
            Some("/file attach {}annual report.pdf"),
        ),
        (
            "/file attach {}annual re",
            Some("/file attach {}annual report.pdf"),
        ),
        ("/file attach {}nothing", None),
        // What is hidden is found by its beginning, and by no part of it.
        ("/file attach {}.e", Some("/file attach {}.env")),
        ("/file attach {}hid", None),
        ("/file attach {}docs/..", Some("/file attach {}docs/../")),
        // A picture, though its name says nothing of it.
        ("/image attach {}pho", Some("/image attach {}photo.png")),
        ("/image attach {}photo", None),
        // To these a folder is a path already, with its separator and without.
        ("/rag add {}doc", Some("/rag add {}docs/")),
        ("/rag add {}docs", None),
        ("/rag add {}docs/", None),
        ("/rag add -r {}doc", Some("/rag add -r {}docs/")),
        // The flag is a flag, though a file there has it in its name.
        ("/rag add {}docs/ -r", None),
        ("/rag add {}docs/ --recursive", None),
        ("/rag add {}docs -r", None),
        ("/project attach {}dr", Some("/project attach {}drafts/")),
        ("/project attach {}docs", None),
        ("/project attach {}docs/", None),
        ("/project attach {}docs/.", None),
        ("/project attach {}docs/..", None),
        ("/project attach .", None),
        ("/project attach ..", None),
        // The quote a path is pasted with stays where it is.
        (
            "/file attach \"{}annual",
            Some("/file attach \"{}annual report.pdf"),
        ),
        ("/file attach \"{}annual report.pdf\"", None),
        // A file that is there is refused by an export, so only a folder is in the way.
        ("/export {}doc", Some("/export {}docs/")),
        ("/export {}document.md", None),
        ("/export {}docs", None),
        ("/export md {}dr", Some("/export md {}drafts/")),
        ("/export md {}raf", None),
        ("/export md {}docs/new.md", None),
    ] {
        let line = line.replace("{}", &root);
        match (entered(&mut s, &line), left) {
            (Ok(now), Some(left)) => assert_eq!(now, left.replace("{}", &root), "{line:?}"),
            (Err(Some(_)), None) => {}
            (other, _) => panic!("{line:?}: {other:?}"),
        }
    }
}

/// A name in another case is the folder where the system opens it, and is completed to its
/// own where it does not.
#[test]
fn a_name_in_another_case_is_what_the_system_makes_of_it() {
    let (_dir, root) = tree();
    let mut s = chat(WINDOW);
    let after = entered(&mut s, &format!("/project attach {root}DOCS"));
    if cfg!(any(windows, target_os = "macos")) {
        assert!(matches!(after, Err(Some(_))), "{after:?}");
    } else {
        assert_eq!(after, Ok(format!("/project attach {root}docs/")));
    }
}

/// The command reads a name and a path in `drafts of may`, where a story is called
/// `drafts`: the folder called so cannot be named without its own.
#[test]
fn a_folder_the_command_would_read_as_a_name_is_not_offered() {
    let mut s = chat(WINDOW);
    let story = Whole {
        chat: "c".into(),
        id: "a".into(),
        title: Some("drafts".into()),
        chapters: Default::default(),
        planned: None,
        waiting: None,
    };
    s.set_command_values(OPEN, values::stories(&[story], |_| String::new()));
    s.input.insert_str("/story save dr");
    let (row, folder) = s.take_folder_request().expect("the folder of the path");
    let named = |name: &str| {
        let path = format!("{name}/");
        let value = values::Value::path(name, path.clone(), path, true, String::new());
        std::sync::Arc::new(value)
    };
    let found = command_paths::Folder {
        values: vec![named("drafts of may"), named("drawings")],
        ..Default::default()
    };
    s.set_folder(row, folder, std::sync::Arc::new(Ok(found)));
    assert_eq!(labels(&s), ["#1 drafts", "drawings/"]);
}

/// Down the tree by `Enter` alone, to the file, and then once more to take it.
#[test]
fn a_file_is_reached_folder_by_folder() {
    let (_dir, root) = tree();
    let mut s = chat(WINDOW);
    retype(&mut s, &format!("/file attach {root}doc"));
    for _ in 0..2 {
        assert_eq!(press(&mut s, KeyCode::Enter), None);
        answer(&mut s);
    }
    // The folder's first entry is another folder; the file is one row below.
    assert_eq!(s.input.text(), format!("/file attach {root}docs/deep/"));
    retype(&mut s, &format!("/file attach {root}docs/"));
    assert_eq!(labels(&s), ["deep/", "check-results.md", "one.md"]);
    press(&mut s, KeyCode::Down);
    press(&mut s, KeyCode::Down);
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::FileAttach {
            path: format!("{root}docs/one.md")
        })
    );
    // `Tab` goes into the first folder of a line that is whole as it stands.
    retype(&mut s, &format!("/project attach {root}docs/"));
    assert_eq!(press(&mut s, KeyCode::Tab), None);
    assert_eq!(s.input.text(), format!("/project attach {root}docs/deep/"));
}

/// Pasted in quotes, the path keeps its row: the last look at what is about to be taken.
#[test]
fn a_path_in_quotes_is_read_without_them() {
    let (_dir, root) = tree();
    let mut s = chat(WINDOW);
    for line in [
        "\"{}annual report.pdf\"",
        "'{}annual report.pdf' ",
        "\"{}annu",
    ] {
        let line = line.replace("{}", &root);
        retype(&mut s, &format!("/file attach {line}"));
        assert_eq!(labels(&s), ["annual report.pdf"], "{line}");
    }
}

/// A drive's letter is the folder the drive happens to be in, so it is never a whole path:
/// it is completed to the root.
#[cfg(windows)]
#[test]
fn a_drive_is_completed_to_its_root() {
    let here = std::env::current_dir().unwrap();
    let drive = here.to_string_lossy()[..2].to_string();
    let mut s = chat(WINDOW);
    for command in ["/file attach", "/project attach", "/export md"] {
        let line = format!("{command} {}", drive.to_lowercase());
        assert_eq!(entered(&mut s, &line), Ok(format!("{command} {drive}\\")));
    }
}

/// The path of a `save` comes after the name, and the name may be left out of `/story save`.
#[test]
fn the_folder_a_save_writes_into_is_completed() {
    let (_dir, root) = tree();
    let mut s = chat(WINDOW);
    let file = ChatInput {
        id: Uuid::from_u128(7),
        handle: 1,
        name: "my notes.md".into(),
        source: format!("{root}my notes.md"),
        staged: "my notes.md".into(),
        bytes: 10,
        mime: "text/markdown".into(),
        attachment: Some(0),
        file: None,
        image: None,
    };
    s.set_command_values(OPEN, values::files(&[file]));
    // With the cursor back in the name, the path after it is not what is being typed.
    retype(&mut s, &format!("/file save my notes.md {root}dr"));
    assert_eq!(labels(&s), ["drafts/"]);
    for _ in 0..format!(" notes.md {root}dr").chars().count() {
        press(&mut s, KeyCode::Left);
    }
    assert_eq!(s.offer(), None);
    for (line, left) in [
        (
            "/file save my notes.md {}dr",
            Some("/file save my notes.md {}drafts/"),
        ),
        ("/file save #1 {}dr", Some("/file save #1 {}drafts/")),
        ("/file save 1 \"{}dr", Some("/file save 1 \"{}drafts/")),
        ("/file save my notes.md {}drafts/", None),
        ("/file save my notes.md {}out.md", None),
    ] {
        let line = line.replace("{}", &root);
        match (entered(&mut s, &line), left) {
            (Ok(now), Some(left)) => assert_eq!(now, left.replace("{}", &root), "{line:?}"),
            (Err(Some(ChatIntent::FileSave { .. })), None) => {}
            (other, _) => panic!("{line:?}: {other:?}"),
        }
    }
    let story = |title: &str| Whole {
        chat: "c".into(),
        id: title.into(),
        title: Some(title.into()),
        chapters: Default::default(),
        planned: None,
        waiting: None,
    };
    let tales = [story("The tide")];
    s.set_command_values(OPEN, values::stories(&tales, |_| String::new()));
    for (line, left) in [
        ("/story save {}dr", Some("/story save {}drafts/")),
        (
            "/story save The tide {}dr",
            Some("/story save The tide {}drafts/"),
        ),
        ("/story save {}drafts/", None),
        ("/story save {}out.md", None),
    ] {
        let line = line.replace("{}", &root);
        match (entered(&mut s, &line), left) {
            (Ok(now), Some(left)) => assert_eq!(now, left.replace("{}", &root), "{line:?}"),
            (Err(Some(_)), None) => {}
            (other, _) => panic!("{line:?}: {other:?}"),
        }
    }
}

/// In the place of a name both are offered, the names first; and a name typed to its end
/// is that name, whatever folders begin with it.
#[test]
fn a_name_and_a_folder_may_begin_alike() {
    // The folder the tests run in is the repository: it has `src` and `spec.md` in it.
    let mut s = chat(WINDOW);
    let story = |title: &str| Whole {
        chat: "c".into(),
        id: title.into(),
        title: Some(title.into()),
        chapters: Default::default(),
        planned: None,
        waiting: None,
    };
    let tales = [story("srebro"), story("doc")];
    s.set_command_values(OPEN, values::stories(&tales, |_| String::new()));
    retype(&mut s, "/story save sr");
    let sep = std::path::MAIN_SEPARATOR;
    assert_eq!(labels(&s), ["#1 srebro".to_string(), format!("src{sep}")]);
    retype(&mut s, "/story save doc");
    assert_eq!(labels(&s), ["#2 doc"]);
    assert!(matches!(entered(&mut s, "/story save doc"), Err(Some(_))));
    // Nothing typed yet: the names alone, the question the command would ask.
    retype(&mut s, "/story save ");
    assert_eq!(labels(&s), ["#1 srebro", "#2 doc"]);

    // The formats of an export are its names.
    retype(&mut s, "/export ");
    assert_eq!(labels(&s), ["/export md", "/export json"]);
    assert_eq!(entered(&mut s, "/export m"), Ok("/export md ".into()));
    assert_eq!(
        entered(&mut s, "/export sr"),
        Ok(format!("/export src{sep}"))
    );
    assert!(matches!(
        entered(&mut s, "/export md"),
        Err(Some(ChatIntent::ExportChat {
            format: ExportFormat::Markdown,
            path: None,
            ..
        }))
    ));
}

/// What the list says of a folder it has no rows for, and that the line still runs.
#[test]
fn a_folder_with_nothing_to_show_says_so() {
    let (_dir, root) = tree();
    let mut s = chat(WINDOW);
    for (line, key) in [
        ("/file attach {}nowhere/", "ui.complete.no_folder"),
        ("/export {}nowhere/x", "ui.complete.no_folder"),
        ("/file attach {}empty/", "ui.complete.folder_empty"),
        ("/rag add {}empty/", "ui.complete.folder_empty"),
        // A folder is what it wants, and this one is it.
        ("/project attach {}empty/", "ui.help.project_attach"),
        ("/export md {}empty/", "ui.complete.export_md"),
    ] {
        let line = line.replace("{}", &root);
        retype(&mut s, &line);
        let drawn = frame(&mut s, (160, 30));
        assert!(has(&drawn, s.loc.t(key)), "{line:?}: {drawn:#?}");
        assert!(press(&mut s, KeyCode::Enter).is_some(), "{line:?}");
    }
    // Until the disk has answered.
    s.input.clear();
    typed(&mut s, "/file attach ");
    let drawn = frame(&mut s, WINDOW);
    assert!(
        has(&drawn, s.loc.t("ui.complete.folder_reading")),
        "{drawn:#?}"
    );
}

/// The list: the names alone, a folder with its separator, the size of a file, the
/// command's syntax over them.
#[test]
fn the_list_shows_names_and_sizes() {
    let (_dir, root) = tree();
    let mut s = chat((100, 30));
    retype(&mut s, &format!("/file attach {root}"));
    let drawn = frame(&mut s, (100, 30));
    let title = s.loc.t("ui.help.k.file_attach");
    assert!(
        drawn
            .iter()
            .any(|r| r.starts_with('╭') && r.contains(title)),
        "{drawn:#?}"
    );
    assert!(has(&drawn, "▌ docs/"), "{drawn:#?}");
    let file = drawn.iter().find(|r| r.contains("annual report.pdf"));
    assert!(file.is_some_and(|r| r.contains("4 B")), "{drawn:#?}");
    assert!(!has(&drawn, ".env"), "{drawn:#?}");
    // What is left of the name stands after the cursor.
    retype(&mut s, &format!("/file attach {root}docs/O"));
    assert_eq!(s.completion_rest(), "ne.md");
}

/// A folder is asked for once, when the path enters it; what is read of one that is no
/// longer typed is dropped; and nothing is asked for a list that is not open.
#[test]
fn a_folder_is_asked_for_when_the_path_enters_it() {
    let mut s = chat(WINDOW);
    let asked = |s: &mut ChatScreen| {
        let wanted = s.take_folder_request();
        wanted.map(|(row, folder)| (row.line, folder))
    };
    typed(&mut s, "/file attach");
    assert_eq!(asked(&mut s), None);
    assert!(!s.folder_is_awaited());
    typed(&mut s, " ");
    assert_eq!(asked(&mut s), Some(("/file attach", String::new())));
    assert!(s.folder_is_awaited());
    typed(&mut s, "a");
    assert_eq!(asked(&mut s), None, "asked already");
    let row = catalog_row("/file attach");
    let found = || std::sync::Arc::new(Ok(command_paths::Folder::default()));
    s.set_folder(row, "other/".into(), found());
    assert!(s.folder_is_awaited(), "an answer about another folder");
    s.set_folder(catalog_row("/rag add"), String::new(), found());
    assert!(s.folder_is_awaited(), "an answer for another command");
    s.set_folder(row, String::new(), found());
    assert!(!s.folder_is_awaited());
    assert_eq!(s.offer(), None, "there is nothing that begins so");

    typed(&mut s, "b/");
    assert_eq!(asked(&mut s), Some(("/file attach", "ab/".into())));
    assert!(s.folder_is_awaited(), "what was read is another folder's");

    // Closed, the list asks for nothing; opened again, it asks.
    press(&mut s, KeyCode::Esc);
    typed(&mut s, "c/");
    assert_eq!(asked(&mut s), None);
    press(&mut s, KeyCode::Tab);
    assert_eq!(asked(&mut s), Some(("/file attach", "ab/c/".into())));

    for line in ["a message/", "/file view a/", "/rename a/b", "/settings"] {
        s.input.clear();
        typed(&mut s, line);
        assert_eq!(asked(&mut s), None, "{line}");
        assert!(!s.folder_is_awaited());
    }
    // An address is not a folder.
    s.input.clear();
    typed(&mut s, "/image attach https://example.org/");
    assert_eq!(asked(&mut s), None);
    assert_eq!(s.offer(), None);
}

fn catalog_row(line: &str) -> &'static crate::features::command_catalog::Row {
    crate::features::command_catalog::find(line).unwrap()
}

/// A sub-agent's transcript takes no files, and no folder is read for a command that would
/// be refused there.
#[test]
fn a_command_that_cannot_run_reads_no_folder() {
    let mut s = chat(WINDOW);
    s.set_child_view(Some(ChildView {
        parent: OPEN,
        parent_title: "A chat".into(),
        system_message: "persona".into(),
    }));
    for (line, asks) in [
        ("/file attach", false),
        ("/project attach", false),
        // A transcript is copied out like any conversation.
        ("/export", true),
    ] {
        s.input.clear();
        typed(&mut s, &format!("{line} x"));
        assert_eq!(s.take_folder_request().is_some(), asks, "{line}");
    }
}
