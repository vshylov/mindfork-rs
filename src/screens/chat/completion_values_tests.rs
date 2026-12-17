//! The values a command takes, on the screen: what the list offers for them, what `Enter`
//! does with a name, when the orchestrator is asked (docs/research/command-completion.md
//! §3.4, §3.11). How a value is written so that it reaches one thing is tested beside it,
//! in `features::command_values`.

#![cfg(test)]

use super::completion_tests::{WINDOW, chat, frame, has, press, typed};
use super::*;
use crate::entities::chat_branch::LineMark;
use crate::entities::message::MessageRole;
use crate::entities::rag::RagSourceInfo;
use crate::features::chat_inputs::ChatInput;
use crate::features::command_completion::{Item, Offer};
use crate::features::command_values::{self as values, Asked};
use crate::features::file_command::FileProgress;
use crate::features::story::whole::Whole;
use crate::shared::config::ImpersonationProfile;

/// The chat [`chat`] opens.
const OPEN: Uuid = Uuid::from_u128(1);

fn file(handle: usize, name: &str) -> ChatInput {
    ChatInput {
        id: Uuid::from_u128(handle as u128),
        handle,
        name: name.into(),
        // Absolute on this platform, as an attached file's source is.
        source: if cfg!(windows) {
            format!("C:\\docs\\{name}")
        } else {
            format!("/docs/{name}")
        },
        staged: name.into(),
        bytes: 2048,
        mime: "text/markdown".into(),
        attachment: Some(handle - 1),
        file: None,
        image: None,
    }
}

/// A chat that was told of its files.
fn with_files(names: &[&str]) -> ChatScreen {
    let mut s = chat(WINDOW);
    let items: Vec<ChatInput> = names
        .iter()
        .enumerate()
        .map(|(i, name)| file(i + 1, name))
        .collect();
    s.set_command_values(OPEN, values::files(&items));
    s
}

fn source(path: &str) -> RagSourceInfo {
    RagSourceInfo {
        source: path.into(),
        chunks: 4,
        created_at: chrono::Utc::now(),
    }
}

fn profiles(s: &mut ChatScreen, names: &[&str]) {
    s.set_profile_list(
        names
            .iter()
            .enumerate()
            .map(|(i, name)| ProfileSummary {
                id: Uuid::from_u128(100 + i as u128),
                name: (*name).into(),
            })
            .collect(),
    );
}

fn retype(s: &mut ChatScreen, line: &str) {
    s.input.clear();
    typed(s, line);
}

/// What `Enter` leaves in the box, or that it ran the line.
fn entered(s: &mut ChatScreen, line: &str) -> Result<String, Option<ChatIntent>> {
    retype(s, line);
    match press(s, KeyCode::Enter) {
        None if !s.input.is_empty() => Ok(s.input.text()),
        ran => Err(ran),
    }
}

/// The table of research §3.4 for names: a beginning is completed, a name or a number typed
/// to its end runs, and what fits nothing runs as it was typed and is answered by the
/// command.
#[test]
fn a_name_is_completed_and_a_whole_one_runs() {
    let mut s = with_files(&["report.pdf", "annual report.pdf", "notes.md", "notes.md"]);
    let view = |target: &str| {
        Err(Some(ChatIntent::FileView {
            target: target.into(),
        }))
    };
    let left = |line: &str| Ok(line.to_string());
    for (line, then) in [
        ("/file view rep", left("/file view report.pdf")),
        ("/file view annual re", left("/file view annual report.pdf")),
        ("/file view ual", left("/file view annual report.pdf")),
        ("/file view \"annual", left("/file view annual report.pdf")),
        ("/file view REPORT.PDF", view("REPORT.PDF")),
        ("/file view annual report.pdf", view("annual report.pdf")),
        ("/file view 2", view("2")),
        ("/file view #2", view("#2")),
        // Two files are called so: the first is written by its number.
        ("/file view notes.md", left("/file view #3")),
        ("/file view zzz", view("zzz")),
        // Nothing typed yet, and the command needs a name.
        ("/file view ", left("/file view report.pdf")),
        // A path may follow.
        ("/file save rep", left("/file save report.pdf ")),
    ] {
        assert_eq!(entered(&mut s, line), then, "{line:?}");
    }
    // The design's own case: two presses by habit name the file and remove nothing.
    retype(&mut s, "/file rem");
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(s.input.text(), "/file remove report.pdf");
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::FileRemove {
            target: "report.pdf".into()
        })
    );
}

/// No beginning of any name is whole, whatever the command: the property stage 1 has for
/// the commands' own words.
#[test]
fn no_beginning_of_a_name_runs_anything() {
    let names = ["summary of the year.md", "план на лето.txt"];
    let mut s = with_files(&names);
    for command in ["view", "open", "remove", "save"] {
        for name in names {
            for end in 1..name.chars().count() {
                let part: String = name.chars().take(end).collect();
                let line = format!("/file {command} {part}");
                let after = entered(&mut s, &line);
                let expected = format!("/file {command} {name}");
                assert_eq!(
                    after.as_deref().map(str::trim_end),
                    Ok(expected.as_str()),
                    "{line:?}"
                );
            }
        }
    }
}

/// `/file save` reads a path after the name: in a folder with no others in it there is no
/// list while one is typed, and the name alone says that one may follow.
#[test]
fn a_path_after_the_name_is_left_to_the_person() {
    let mut s = with_files(&["report.pdf", "2 parts.md"]);
    retype(&mut s, "/file save report.pdf ");
    let (row, folder) = s.take_folder_request().expect("the folder of the path");
    let empty = crate::features::command_paths::Folder::default();
    s.set_folder(row, folder, std::sync::Arc::new(Ok(empty)));
    assert!(
        matches!(s.offer(), Some(Offer::Argument { whole: true, .. })),
        "{:?}",
        s.offer()
    );
    typed(&mut s, "out");
    assert_eq!(s.offer(), None);
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::FileSave {
            line: "report.pdf out".into()
        })
    );
    // The command reads a name and a path, though a longer name begins so.
    let mut two = with_files(&["report", "report final.pdf"]);
    assert_eq!(
        entered(&mut two, "/file save report fin"),
        Err(Some(ChatIntent::FileSave {
            line: "report fin".into()
        }))
    );
    // A name that would read as a number and a path is written in quotes, and stays whole.
    assert_eq!(
        entered(&mut s, "/file save parts"),
        Ok("/file save \"2 parts.md\" ".into())
    );
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::FileSave {
            line: "\"2 parts.md\"".into()
        })
    );
}

/// The list says whose values they are, names each with its number, and keeps the one that
/// is about to be acted on.
#[test]
fn the_list_shows_the_files_under_the_commands_syntax() {
    let mut s = with_files(&["report.pdf", "annual report.pdf", "notes.md"]);
    retype(&mut s, "/file view rep");
    let drawn = frame(&mut s, WINDOW);
    let title = s.loc.t("ui.help.k.file_view");
    assert!(
        drawn
            .iter()
            .any(|r| r.starts_with('╭') && r.contains(title)),
        "{drawn:#?}"
    );
    assert!(has(&drawn, "▌ #1 report.pdf"), "{drawn:#?}");
    assert!(has(&drawn, "#2 annual report.pdf"), "{drawn:#?}");
    assert!(!has(&drawn, "notes.md"), "{drawn:#?}");
    assert_eq!(s.completion_rest(), "ort.pdf");

    // A number shows what it is the number of.
    retype(&mut s, "/file remove 3");
    let drawn = frame(&mut s, WINDOW);
    assert!(has(&drawn, "#3 notes.md"), "{drawn:#?}");
    assert!(!has(&drawn, "report.pdf"), "{drawn:#?}");
    assert!(has(&drawn, s.loc.t("ui.complete.legend_run")), "{drawn:#?}");
}

/// The letters that matched are accented where they stand in the label, number included.
#[test]
fn the_matched_letters_of_a_name_are_accented() {
    let mut s = with_files(&["report.pdf", "annual report.pdf"]);
    for (line, accented) in [
        ("/file view rep", "rep"),
        ("/file view #2", "#2"),
        ("/file view 2", "2"),
    ] {
        retype(&mut s, line);
        let Some(Offer::Rows(rows)) = s.offer() else {
            panic!("{line:?}: {:?}", s.offer());
        };
        let Item::Value(value) = &rows.hits[0].item else {
            panic!("a value");
        };
        let letters: Vec<char> = value.label.chars().collect();
        let at = rows.hits[0].accents(&value.label);
        let drawn: String = at.into_iter().map(|i| letters[i]).collect();
        assert_eq!(drawn, accented, "{line:?}");
    }
}

/// The orchestrator is asked once for a family, as soon as its word is typed; again when a
/// file comes or goes; and about another chat anew.
#[test]
fn the_orchestrator_is_asked_once_and_again_when_something_changed() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/fil");
    assert_eq!(s.take_values_request(), None);
    typed(&mut s, "e");
    assert_eq!(s.take_values_request(), Some(Asked::Files));
    typed(&mut s, " view re");
    assert_eq!(s.take_values_request(), None, "asked already");

    // Until the answer comes the line is what it was without one.
    assert_eq!(s.offer(), None);
    s.set_command_values(Uuid::from_u128(9), values::files(&[file(1, "report.pdf")]));
    assert_eq!(s.offer(), None, "an answer about another chat");
    s.set_command_values(OPEN, values::files(&[file(1, "report.pdf")]));
    assert!(matches!(s.offer(), Some(Offer::Rows(_))));
    s.set_command_values(Uuid::from_u128(9), values::files(&[]));
    assert!(
        matches!(s.offer(), Some(Offer::Rows(_))),
        "a late answer about another chat takes nothing away"
    );

    s.set_file_progress(FileProgress::Saved {
        names: vec!["chart.png".into()],
        dir: "/files".into(),
    });
    assert!(s.offer().is_some(), "the old answer serves until the new");
    assert_eq!(s.take_values_request(), Some(Asked::Files));
    s.set_attachments(Vec::new());
    assert_eq!(s.take_values_request(), Some(Asked::Files));
    assert_eq!(s.take_values_request(), None);

    retype(&mut s, "/rag remove ");
    assert_eq!(s.take_values_request(), Some(Asked::Sources));
    retype(&mut s, "a message");
    assert_eq!(s.take_values_request(), None);
    assert!(s.completion.known.is_empty(), "nothing is kept for later");

    // The draft of a chat may be a command already.
    retype(&mut s, "/story ");
    assert_eq!(s.take_values_request(), Some(Asked::Stories));
    s.active_chat = Some(Uuid::from_u128(2));
    assert_eq!(s.take_values_request(), Some(Asked::Stories));
}

/// A chat without files says so in the list's one row, before anything is run.
#[test]
fn a_command_with_nothing_to_name_says_so() {
    let mut s = with_files(&[]);
    retype(&mut s, "/file view ");
    assert!(matches!(s.offer(), Some(Offer::Nothing { .. })));
    let drawn = frame(&mut s, WINDOW);
    assert!(has(&drawn, s.loc.t("ui.complete.nothing")), "{drawn:#?}");
    assert!(has(&drawn, s.loc.t("ui.help.k.file_view")), "{drawn:#?}");
    // `Enter` is the usage, as it was.
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert!(s.input.is_empty());
}

#[test]
fn a_story_is_named_where_there_are_several() {
    let story = |id: &str, title: &str| Whole {
        chat: "c".into(),
        id: id.into(),
        title: Some(title.into()),
        chapters: Default::default(),
        planned: None,
        waiting: None,
    };
    let (one, two) = (story("a", "The tide"), story("b", "The harbour"));
    let mut s = chat(WINDOW);
    s.set_command_values(OPEN, values::stories(&[one.clone(), two], |_| "x".into()));
    assert_eq!(
        entered(&mut s, "/story view "),
        Ok("/story view The tide".into())
    );
    assert_eq!(
        entered(&mut s, "/story save the h"),
        Ok("/story save The harbour ".into())
    );
    // Beside a path a name is known by its beginning alone: this is a path.
    assert!(matches!(entered(&mut s, "/story save tide"), Err(Some(_))));

    // The only one needs no name.
    s.set_command_values(OPEN, values::stories(&[one], |_| "x".into()));
    assert!(matches!(entered(&mut s, "/story view "), Err(Some(_))));
}

/// A folder of the knowledge base typed to its end is the folder, and the row says how much
/// goes with it; with a separator after it, it is the beginning of what is inside.
#[test]
fn a_folder_of_sources_is_named_whole() {
    let mut s = chat(WINDOW);
    let infos = [
        source("/docs/a.md"),
        source("/docs/b.md"),
        source("/other/c.md"),
    ];
    s.set_command_values(OPEN, values::sources(&infos, s.loc));
    retype(&mut s, "/rag remove /docs");
    let drawn = frame(&mut s, WINDOW);
    let said = s.loc.tf("ui.complete.folder", &[("sources", "2")]);
    assert!(has(&drawn, &said), "{drawn:#?}");
    assert!(!has(&drawn, "a.md"), "{drawn:#?}");
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::RagDelete {
            path: "/docs".into()
        })
    );
    for (line, left) in [
        ("/rag remove /docs/", "/rag remove /docs/a.md"),
        ("/rag remove /doc", "/rag remove /docs/a.md"),
        ("/rag remove c.md", "/rag remove /other/c.md"),
    ] {
        assert_eq!(entered(&mut s, line), Ok(left.into()), "{line:?}");
    }
}

#[test]
fn a_profile_is_completed_by_its_name() {
    let mut s = chat(WINDOW);
    profiles(&mut s, &["Joyce", "Writer", "Writer's friend"]);
    // Bare, the command chooses as it did.
    assert!(entered(&mut s, "/new ").is_err());
    s.profile_overlay = None;
    assert_eq!(entered(&mut s, "/new wri"), Ok("/new Writer".into()));
    // A whole name is whole though a longer one begins with it.
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::NewChat {
            profile_id: Some(Uuid::from_u128(101))
        })
    );
    // The Russian layout left on: the keys of `joy`.
    assert_eq!(entered(&mut s, "/new ощн"), Ok("/new Joyce".into()));
    assert_eq!(
        entered(&mut s, "/profile delete friend"),
        Ok("/profile delete Writer's friend".into())
    );
}

/// The personas, and the word that stands for none of them.
#[test]
fn a_persona_or_the_default_is_named() {
    let mut s = chat(WINDOW);
    let config = AppConfig {
        impersonation_profiles: ["Critic", "Dreamer"]
            .into_iter()
            .map(|name| ImpersonationProfile::new(name, ""))
            .collect(),
        ..AppConfig::default()
    };
    s.set_settings(config, vec![], vec![], Default::default(), vec![]);
    for (line, left) in [
        ("/impersonation use cr", "/impersonation use Critic"),
        ("/impersonation use de", "/impersonation use default"),
        ("/impersonation delete dr", "/impersonation delete Dreamer"),
    ] {
        assert_eq!(entered(&mut s, line), Ok(left.into()), "{line:?}");
    }
}

/// A message is found by what it says, and written by the number the command takes.
#[test]
fn a_message_is_found_by_its_words() {
    let mut s = chat(WINDOW);
    let sourdough = Message::user("how long does the Sourdough rise?\nand then?");
    let id = sourdough.id;
    s.activate_chat(
        OPEN,
        "A chat".into(),
        &[
            Message::user("hello"),
            Message::assistant("hello yourself"),
            sourdough,
        ],
        "",
        FeedView::default(),
        crate::entities::feed_landing::FeedLanding::Tail,
        None,
    );
    assert_eq!(entered(&mut s, "/fork sourd"), Ok("/fork 3".into()));
    let drawn = frame(&mut s, WINDOW);
    assert!(
        has(&drawn, "how long does the Sourdough rise?"),
        "{drawn:#?}"
    );
    assert_eq!(press(&mut s, KeyCode::Enter), Some(ChatIntent::ForkAt(id)));
    // Bare, the picker opens as it did; a number typed with its sign loses it.
    assert!(entered(&mut s, "/fork ").is_err());
    s.branch_popup = None;
    assert_eq!(entered(&mut s, "/edit #3"), Ok("/edit 3".into()));
    // During a reply the row says why, and offers none.
    s.generating = true;
    retype(&mut s, "/fork ");
    assert!(matches!(s.offer(), Some(Offer::Argument { .. })));
}

#[test]
fn a_branch_is_completed_to_both_of_its_figures() {
    let mut s = chat(WINDOW);
    let parked = |first: u128, number, variant| BranchInfo {
        first: Uuid::from_u128(first),
        number,
        variant,
        of: 3,
        bubbles: 2,
        role: MessageRole::User,
        preview: format!("went {variant}"),
        at: chrono::Utc::now(),
        depth: 0,
        at_end: false,
        detached: false,
    };
    let mut nested = parked(33, 5, 1);
    nested.depth = 1;
    s.set_branches(BranchView {
        marks: Vec::<LineMark>::new(),
        parked: vec![parked(31, 3, 2), parked(32, 3, 3), nested],
    });
    assert_eq!(entered(&mut s, "/branch 3"), Ok("/branch 3 2".into()));
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::SwitchBranch(Uuid::from_u128(31)))
    );
    retype(&mut s, "/branch ");
    let Some(Offer::Rows(rows)) = s.offer() else {
        panic!("{:?}", s.offer());
    };
    assert_eq!(
        rows.hits.len(),
        2,
        "a tail inside a tail has no such figures"
    );
}

/// `/tasks stop` keeps its closed set and mutes what is not running.
#[test]
fn a_task_that_is_not_running_says_so() {
    let mut s = chat(WINDOW);
    s.compacting = true;
    retype(&mut s, "/tasks stop ");
    let drawn = frame(&mut s, WINDOW);
    let why = s.loc.t("ui.complete.not_running");
    let row = |word: &str| {
        drawn
            .iter()
            .find(|r| r.contains(&format!("/tasks stop {word}")))
            .unwrap_or_else(|| panic!("no {word}: {drawn:#?}"))
    };
    for word in ["reflection", "notes", "self"] {
        assert!(row(word).contains(why), "{}", row(word));
    }
    for word in ["compact", "all"] {
        assert!(!row(word).contains(why), "{}", row(word));
    }
}

/// A long path is cut in its middle: its end is the file.
#[test]
fn a_path_wider_than_the_list_keeps_its_end() {
    let mut s = chat((60, 30));
    let path = format!("/{}/the-file.md", "folder/".repeat(12));
    s.set_command_values(OPEN, values::sources(&[source(&path)], s.loc));
    retype(&mut s, "/rag remove ");
    let drawn = frame(&mut s, (60, 30));
    let row = drawn.iter().find(|r| r.contains("▌ /folder")).unwrap();
    assert!(row.contains('…') && row.contains("the-file.md"), "{row}");
}
