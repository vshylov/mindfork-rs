//! The completion of a command on the screen: the keys, the colour, the frame
//! (docs/research/command-completion.md §3.2–§3.4, §3.9–§3.10). What fits a line is tested
//! beside it, in `features::command_completion`.

#![cfg(test)]

use ratatui::Terminal;
use ratatui::backend::TestBackend;

use super::*;
use crate::entities::feed_landing::FeedLanding;
use crate::features::command_catalog::{self as catalog, Tail};
use crate::shared::i18n::Lang;

pub(super) fn press(s: &mut ChatScreen, code: KeyCode) -> Option<ChatIntent> {
    s.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
}

pub(super) fn typed(s: &mut ChatScreen, text: &str) {
    for c in text.chars() {
        press(s, KeyCode::Char(c));
    }
}

/// A chat with a few messages, as it stands after a frame of `size`.
pub(super) fn chat(size: (u16, u16)) -> ChatScreen {
    let mut s = ChatScreen::new();
    let messages: Vec<Message> = (0..12)
        .map(|i| Message::user(format!("message number {i}")))
        .collect();
    s.activate_chat(
        Uuid::from_u128(1),
        "A chat".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    frame(&mut s, size);
    s
}

pub(super) const WINDOW: (u16, u16) = (80, 30);

/// The frame's rows.
pub(super) fn frame(s: &mut ChatScreen, (w, h): (u16, u16)) -> Vec<String> {
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer().clone();
    (0..h)
        .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

pub(super) fn has(rows: &[String], text: &str) -> bool {
    rows.iter().any(|r| r.contains(text))
}

/// The owner's rule (fork F2): the first `Enter` completes, the second runs.
#[test]
fn enter_completes_and_the_next_enter_runs() {
    let mut s = chat(WINDOW);
    typed(&mut s, "a draft");
    s.input.clear();
    typed(&mut s, "/not");
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(s.input.text(), "/notes");
    assert_eq!(press(&mut s, KeyCode::Enter), Some(ChatIntent::OpenNotes));
    assert!(s.input.is_empty());

    // One undo gives the typed beginning back.
    typed(&mut s, "/not");
    press(&mut s, KeyCode::Enter);
    s.handle_key(KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    assert_eq!(s.input.text(), "/not");
}

/// A command typed whole takes the presses it took before there was a list, with a
/// trailing space or without: what the list would answer differently, it does not touch.
#[test]
fn a_command_typed_whole_runs_as_it_did_without_the_list() {
    let mut seen = 0;
    for row in catalog::list_rows() {
        let waits = matches!(
            row.tail,
            Tail::Word { needed: true } | Tail::Text { needed: true }
        );
        for line in [row.line.to_string(), format!("{} ", row.line)] {
            let run = |dismissed: bool| {
                let mut s = chat(WINDOW);
                typed(&mut s, &line);
                if dismissed {
                    press(&mut s, KeyCode::Esc);
                }
                let before = s.feed.len();
                let intent = press(&mut s, KeyCode::Enter);
                (intent, s.input.text(), s.feed.len() - before)
            };
            let (with, without) = (run(false), run(true));
            if waits && (!line.ends_with(' ') || matches!(row.tail, Tail::Word { .. })) {
                // The usage was the answer; now the line waits for its argument.
                assert_eq!(with.0, None, "{line:?}");
                assert!(with.1.starts_with(row.line), "{line:?} left {:?}", with.1);
            } else if line.trim_end() == "/impersonation use" {
                assert_eq!(with.0, None, "{line:?}");
            } else {
                assert_eq!(with, without, "{line:?}");
            }
            seen += 1;
        }
    }
    assert!(seen > 150, "{seen} lines");
}

/// Whatever the beginning and whatever the order of the rows, `Enter` on it runs nothing
/// and sends nothing.
#[test]
fn enter_on_a_beginning_never_runs_anything() {
    for row in catalog::under("") {
        for end in 1..row.line.len() {
            let mut s = chat(WINDOW);
            let line = &row.line[..end];
            typed(&mut s, line);
            assert_eq!(press(&mut s, KeyCode::Enter), None, "{line:?}");
            assert!(s.input.text().len() > line.len(), "{line:?}");
        }
    }
}

#[test]
fn tab_completes_and_never_runs() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/fi");
    assert_eq!(press(&mut s, KeyCode::Tab), None);
    assert_eq!(s.input.text(), "/file ");
    press(&mut s, KeyCode::Tab);
    assert_eq!(s.input.text(), "/file attach ");
    // Nothing is known of a path; the key does nothing, and types nothing.
    press(&mut s, KeyCode::Tab);
    assert_eq!(s.input.text(), "/file attach ");

    // On a whole command it writes nothing and runs nothing.
    s.input.clear();
    typed(&mut s, "/notes");
    assert_eq!(press(&mut s, KeyCode::Tab), None);
    assert_eq!(s.input.text(), "/notes");
}

#[test]
fn the_arrows_choose_the_row_enter_writes() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/se");
    press(&mut s, KeyCode::Down);
    press(&mut s, KeyCode::Down);
    press(&mut s, KeyCode::Down);
    press(&mut s, KeyCode::Enter);
    assert_eq!(s.input.text(), "/search ", "the last row, and no further");

    // Moving to a row is choosing it, in a line that is whole too.
    s.input.clear();
    typed(&mut s, "/copy ");
    press(&mut s, KeyCode::Up);
    press(&mut s, KeyCode::Enter);
    assert_eq!(s.input.text(), "/copy last ");

    // Typing on gives the highlight back to the first row.
    s.input.clear();
    typed(&mut s, "/s");
    press(&mut s, KeyCode::Down);
    typed(&mut s, "e");
    press(&mut s, KeyCode::Enter);
    assert_eq!(s.input.text(), "/settings");
}

#[test]
fn right_takes_the_word_drawn_after_the_cursor() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/set");
    assert_eq!(s.completion_rest(), "tings");
    press(&mut s, KeyCode::Left);
    assert_eq!(s.completion_rest(), "", "the cursor is inside the word");
    press(&mut s, KeyCode::Right);
    assert_eq!(s.input.text(), "/set", "that press only moved the cursor");
    press(&mut s, KeyCode::Right);
    assert_eq!(s.input.text(), "/settings");
}

/// `Esc` is the list's once, then the chat's; and closing the list is the way to send a
/// message that begins like a command.
#[test]
fn esc_closes_the_list_and_leaves_the_line_a_message() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/se");
    assert_eq!(press(&mut s, KeyCode::Esc), None);
    assert!(s.offer().is_none());
    assert!(!s.line_is_command(), "it will be sent, and looks it");
    // Typing on does not open it again; `Tab` does.
    typed(&mut s, "t");
    assert!(s.offer().is_none());
    press(&mut s, KeyCode::Tab);
    assert!(s.offer().is_some());
    assert_eq!(s.input.text(), "/set", "the press only opened the list");

    press(&mut s, KeyCode::Esc);
    assert_eq!(press(&mut s, KeyCode::Esc), Some(ChatIntent::OpenChatList));
    assert_eq!(
        press(&mut s, KeyCode::Enter),
        Some(ChatIntent::Send("/set".into()))
    );
    // The next command has its list.
    typed(&mut s, "/se");
    assert!(s.offer().is_some());
}

#[test]
fn the_line_is_coloured_where_enter_will_not_send_it() {
    let mut s = chat(WINDOW);
    for (line, command) in [
        ("/", true),
        ("/se", true),
        ("/settings", true),
        ("/file nonsense", true),
        ("/qqq", false),
        ("/etc/hosts", false),
        ("a question", false),
    ] {
        s.input.clear();
        typed(&mut s, line);
        assert_eq!(s.line_is_command(), command, "{line:?}");
    }
}

/// The colours on the screen: what was typed as a command is, what is not typed yet muted.
#[test]
fn the_typed_part_and_the_rest_of_the_word_have_their_colours() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/se");
    let mut term = Terminal::new(TestBackend::new(WINDOW.0, WINDOW.1)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let cursor = term.get_cursor_position().unwrap();
    let buf = term.backend().buffer();
    let cell = |dx: i32| &buf[((i32::from(cursor.x) + dx) as u16, cursor.y)];
    assert_eq!((cell(-1).symbol(), cell(0).symbol()), ("e", "t"));
    assert_eq!(cell(-1).fg, s.palette.warning);
    assert_eq!(cell(0).fg, s.palette.muted);
}

/// The list in the whole frame, in both languages: over the feed's last rows, as wide as
/// it, the box under it untouched.
#[test]
fn the_list_stands_on_the_box_and_moves_nothing() {
    for &lang in Lang::ALL {
        let mut s = chat(WINDOW);
        s.loc = locale(lang);
        let before = frame(&mut s, WINDOW);
        typed(&mut s, "/se");
        let after = frame(&mut s, WINDOW);
        let title = s.loc.t("ui.complete.title");
        let top = after
            .iter()
            .position(|r| r.contains(title) && r.starts_with('╭'))
            .unwrap_or_else(|| panic!("no list: {after:#?}"));
        assert_eq!(after[..top], before[..top], "the feed above it moved");
        assert!(after[top + 1].contains("/settings"), "{after:#?}");
        let legend = &after[top + 4];
        assert!(
            legend.contains("Enter") && legend.contains("Esc"),
            "{legend}"
        );
        assert!(
            after[top + 5].starts_with('╭'),
            "the box is next: {after:#?}"
        );
        let boxed = &after[top + 5];
        assert!(boxed.contains(s.loc.t("ui.chat.input.command")), "{boxed}");
        assert!(!boxed.contains("Enter"), "the list says the keys: {boxed}");
        assert!(after[top + 6].contains("/settings"), "the rest of the word");

        // Whole, the command keeps its row, and the legend has the other verb.
        press(&mut s, KeyCode::Enter);
        let whole = frame(&mut s, WINDOW);
        assert!(has(&whole, s.loc.t("ui.complete.legend_run")), "{whole:#?}");
    }
}

/// Below six rows of feed there is no list, the keys that are about it are the chat's, and
/// completing goes by the word after the cursor. Typing `/` never asks for a larger window.
#[test]
fn a_window_too_short_for_the_list_has_the_rest_of_the_word() {
    let small = (40, 7);
    let mut s = chat(small);
    let area = Rect::new(0, 0, small.0, small.1);
    let needs = s.min_size(area);
    typed(&mut s, "/se");
    let drawn = frame(&mut s, small);
    assert!(!has(&drawn, "/self"), "{drawn:#?}");
    assert!(has(&drawn, "/settings"), "{drawn:#?}");
    assert_eq!(s.min_size(area), needs);
    press(&mut s, KeyCode::Down);
    press(&mut s, KeyCode::Enter);
    assert_eq!(s.input.text(), "/settings", "no row was chosen unseen");

    // One row more of the window than the bare chrome leaves, and it is there.
    let mut s = chat((40, 8));
    typed(&mut s, "/se");
    assert!(has(&frame(&mut s, (40, 8)), "/self"));
}

/// The monochrome mode strips colour from the finished frame, so nothing is drawn after
/// the cursor there, the box says *command* and the highlighted row has its mark.
#[test]
fn the_monochrome_mode_says_it_with_glyphs() {
    let mut s = chat(WINDOW);
    s.palette = Palette::mono();
    typed(&mut s, "/se");
    let drawn = frame(&mut s, WINDOW);
    assert!(has(&drawn, "› /settings"), "{drawn:#?}");
    assert!(has(&drawn, s.loc.t("ui.chat.input.command")), "{drawn:#?}");
    let typed_row = drawn.iter().rfind(|r| r.contains("/se")).unwrap();
    assert!(!typed_row.contains("/settings"), "{typed_row}");
}

/// Two keys bunched into one batch are keys while a command is typed: a `Tab` after the
/// letters it completes, and a double `Enter` — which is one, since the line the first
/// leaves has not been seen.
#[test]
fn keys_bunched_into_one_batch_are_still_keys() {
    let mut s = chat(WINDOW);
    assert_eq!(s.keys_of_batch("/se\t"), Some(("/se", KeyCode::Tab)));
    assert_eq!(s.keys_of_batch("\r\r"), None, "no command in the box");
    assert_eq!(s.keys_of_batch("a\tb"), None);
    assert_eq!(s.keys_of_batch("code\t"), None, "not a command line");
    typed(&mut s, "/s");
    assert_eq!(s.keys_of_batch("e\t"), Some(("e", KeyCode::Tab)));
    assert_eq!(s.keys_of_batch("\r\r"), Some(("", KeyCode::Enter)));
    for paste in ["e\r\n\t", "a\tb\t", "se\r"] {
        assert_eq!(s.keys_of_batch(paste), None, "{paste:?} is a paste");
    }
}

/// A command this conversation refuses now says so in its row, before it is run.
#[test]
fn a_command_that_cannot_run_now_says_why() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/reg");
    s.generating = true;
    let why = s.loc.t("ui.complete.not_during_reply");
    assert!(has(&frame(&mut s, WINDOW), why));
    s.generating = false;
    assert!(!has(&frame(&mut s, WINDOW), why));
}

/// The flag against the code: during a reply these commands answer with a note and no
/// intent, and no other command that runs bare does.
#[test]
fn the_commands_refused_during_a_reply_are_the_ones_marked() {
    for row in catalog::under("") {
        let mut s = chat(WINDOW);
        s.generating = true;
        typed(&mut s, row.line);
        press(&mut s, KeyCode::Esc);
        let before = s.feed.len();
        let intent = press(&mut s, KeyCode::Enter);
        let busy = s.loc.tf("ui.cmd.generating", &[("cmd", row.line)]);
        let refused = intent.is_none()
            && s.feed.len() > before
            && s.feed.last().is_some_and(|m| m.text == busy);
        assert_eq!(row.refused(false, true).is_some(), refused, "{}", row.line);
    }
}

#[test]
fn the_mouse_chooses_a_row_and_a_double_click_completes_by_it() {
    let mut s = chat(WINDOW);
    typed(&mut s, "/se");
    frame(&mut s, WINDOW);
    let (column, row) = s.completion_cell(2).expect("the third row is drawn");
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    };
    let now = Instant::now();
    assert_eq!(s.handle_mouse_at(click, now), None);
    assert_eq!(s.input.text(), "/se", "a click only highlights");
    assert_eq!(s.handle_mouse_at(click, now), None);
    assert_eq!(s.input.text(), "/search ");
}

/// The list covers the feed and uncovers it, so the frame in which it takes other rows of
/// the screen is drawn whole; one in which it does not is not.
#[test]
fn a_frame_is_drawn_whole_when_the_list_moves() {
    let mut s = chat(WINDOW);
    s.take_full_redraw();
    let mut redraws = Vec::new();
    for c in "/sett".chars() {
        press(&mut s, KeyCode::Char(c));
        redraws.push(s.take_full_redraw());
        frame(&mut s, WINDOW);
    }
    // Eight rows, then seven, then the three of `/se`, then one — and one still.
    assert_eq!(redraws, [true, true, true, true, false]);
    press(&mut s, KeyCode::Esc);
    assert!(s.take_full_redraw(), "closed");
    frame(&mut s, WINDOW);
    assert!(!s.take_full_redraw());
}
