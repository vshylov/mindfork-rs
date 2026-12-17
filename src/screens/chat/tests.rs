//! Tests for the chat screen (via handle_key/render). See mod.rs.

use super::render::ChatChrome;
use super::*;
use crate::entities::feed_landing::{FeedLanding, FeedPlace};
use crate::entities::message::MessageRole;

fn gen_id() -> Uuid {
    Uuid::new_v4()
}

/// A jump request onto `message` with nothing to highlight (the shape most of
/// these tests care about — they assert the scroll/marker, not the highlight).
fn focus_on(message: Uuid) -> FeedLanding {
    FeedLanding::Jump {
        message,
        query: String::new(),
    }
}

/// A status snapshot with a ready chat server (embeddings/impersonation not configured).
fn ready_statuses() -> ServerStatuses {
    ServerStatuses {
        chat: ServerStatus::Ready,
        embed: ServerStatus::NotConfigured,
        impersonation: ServerStatus::NotConfigured,
    }
}

#[test]
fn chunk_after_midgen_note_goes_to_new_assistant_bubble() {
    // Regression: a note (AppEvent::Error about the round limit) mid-generation
    // used to make `last` a note, and the subsequent stream of the final reply got
    // appended into it (plain text, no markdown). Now a chunk opens a new bubble.
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.push_user_message("собери отзывы".into());
    s.begin_generation(id, None);
    // The assistant called a tool (the assistant bubble is text-empty)...
    s.push_tool_call(
        id,
        "c1".into(),
        "web_search".into(),
        "{}".into(),
        "результаты".into(),
        0,
    );
    // ...the limit is reached — a note goes into the feed.
    s.push_error("Достигнут лимит раундов инструментов (8) — свожу итог.");
    // The forced synthesis streams the final reply.
    s.push_chunk(id, "## Итог\n\n**Вывод**.");
    s.finish_generation(id, FinishReason::Stop, false);

    // The note is a separate element; the final text is in the assistant bubble (markdown),
    // not in the note.
    let notes: Vec<_> = s.feed.iter().filter(|m| m.role == FeedRole::Note).collect();
    assert_eq!(notes.len(), 1, "expected exactly one note about the limit");
    assert!(
        !notes[0].text.contains("## Итог"),
        "the final text must not end up in the note: {:?}",
        notes[0].text
    );
    let last = s.feed.last().unwrap();
    assert_eq!(last.role, FeedRole::Assistant);
    assert_eq!(last.text, "## Итог\n\n**Вывод**.");
    assert!(!last.streaming);
}

#[test]
fn streaming_sequence_builds_feed() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.push_user_message("hi".into());
    s.begin_generation(id, None);
    s.push_thoughts(id, "hmm");
    s.push_chunk(id, "Hel");
    s.push_chunk(id, "lo");
    s.finish_generation(id, FinishReason::Stop, false);

    assert_eq!(s.feed.len(), 2);
    assert_eq!(s.feed[0].role, FeedRole::User);
    assert_eq!(s.feed[1].role, FeedRole::Assistant);
    assert_eq!(s.feed[1].text, "Hello");
    assert_eq!(s.feed[1].thoughts, "hmm");
    assert!(!s.feed[1].streaming);
    assert!(!s.generating);
}

#[test]
fn live_stream_with_tool_matches_reload() {
    use crate::entities::message::{Message, ToolCallRecord};

    // Live: round-1 text → a tool call → round-2 text (final).
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.push_chunk(id, "Ищу погоду.");
    s.push_tool_call(
        id,
        "c1".into(),
        "web_search".into(),
        "{\"q\":\"погода\"}".into(),
        "ясно".into(),
        0,
    );
    s.push_chunk(id, "Сейчас ясно.");
    s.finish_generation(id, FinishReason::Stop, false);

    let live = s.feed.last().unwrap().clone();
    assert_eq!(live.text, "Ищу погоду.\n\nСейчас ясно.");
    assert_eq!(live.tools.len(), 1);
    assert_eq!(live.tools[0].text_offset, "Ищу погоду.".len());

    // Reload: the same rounds as domain messages (assistant+tool / assistant).
    let mut r1 = Message::assistant("Ищу погоду.");
    r1.tool_calls = vec![ToolCallRecord {
        thought_signature: None,
        images: 0,
        id: "c1".into(),
        name: "web_search".into(),
        arguments: serde_json::json!({"q": "погода"}),
        result: Some("ясно".into()),
        subagent: None,
    }];
    let tool_msg = {
        let mut m = Message::new(MessageRole::Tool, "ясно");
        m.tool_call_id = Some("c1".into());
        m.tool_name = Some("web_search".into());
        m
    };
    let r2 = Message::assistant("Сейчас ясно.");
    let reload = FeedMessage::from_messages(&[r1, tool_msg, r2]);

    // One merged assistant block, the same text and the same call offset.
    assert_eq!(reload.len(), 1);
    assert_eq!(reload[0].text, live.text);
    assert_eq!(reload[0].tools.len(), 1);
    assert_eq!(reload[0].tools[0].text_offset, live.tools[0].text_offset);
}

#[test]
fn live_followup_makes_two_bubbles_matching_reload() {
    use crate::entities::message::{Message, ToolCallRecord};

    // Live: text 1 → followup → text 2.
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.push_chunk(id, "Первое сообщение.");
    s.continue_assistant(id);
    s.push_chunk(id, "Второе сообщение.");
    s.finish_generation(id, FinishReason::Stop, false);

    // Two separate assistant bubbles.
    let bubbles: Vec<&FeedMessage> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Assistant)
        .collect();
    assert_eq!(bubbles.len(), 2);
    assert_eq!(bubbles[0].text, "Первое сообщение.");
    assert_eq!(bubbles[1].text, "Второе сообщение.");

    // Reload: A1 (with a control call) → tool → A2 (new_bubble).
    let mut a1 = Message::assistant("Первое сообщение.");
    a1.tool_calls = vec![ToolCallRecord {
        thought_signature: None,
        images: 0,
        id: "c1".into(),
        name: "send_followup_message".into(),
        arguments: serde_json::json!({}),
        result: Some("ок".into()),
        subagent: None,
    }];
    let tool_msg = {
        let mut m = Message::new(MessageRole::Tool, "ок");
        m.tool_call_id = Some("c1".into());
        m.tool_name = Some("send_followup_message".into());
        m
    };
    let mut a2 = Message::assistant("Второе сообщение.");
    a2.new_bubble = true;
    let reload = FeedMessage::from_messages(&[a1, tool_msg, a2]);
    assert_eq!(reload.len(), 2);
    assert_eq!(reload[0].text, bubbles[0].text);
    assert_eq!(reload[1].text, bubbles[1].text);
}

/// The live bubble names the model from the moment the turn starts — the same
/// name the stored message will carry — so the header does not change under the
/// reader when generation ends. Every bubble the turn opens gets it, including
/// the one `send_followup_message` starts mid-turn. See spec §11.3.
#[test]
fn the_streaming_bubbles_of_a_turn_carry_its_model() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, Some("gemma-4-31b".into()));
    s.push_chunk(id, "Первое сообщение.");
    s.continue_assistant(id);
    s.push_chunk(id, "Второе сообщение.");

    let bubbles: Vec<&FeedMessage> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Assistant)
        .collect();
    assert_eq!(bubbles.len(), 2);
    assert!(
        bubbles
            .iter()
            .all(|b| b.model.as_deref() == Some("gemma-4-31b"))
    );

    // A mode that names no model leaves the header exactly as it was before the
    // feature existed.
    let next = gen_id();
    s.begin_generation(next, None);
    assert!(s.feed.last().unwrap().model.is_none());
}

/// A live turn goes on from the stored conversation's numbers: the echo and
/// the reply being written take the next two, and a note the screen pushed
/// between them takes none (docs/research/chat-branches.md §3.5).
#[test]
fn a_live_turn_continues_the_feeds_numbers() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[
            Message::user("первый вопрос"),
            Message::assistant("первый ответ"),
        ],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.push_user_message("второй вопрос".into());
    s.push_note("заметка экрана");
    let id = gen_id();
    s.begin_generation(id, None);
    s.push_chunk(id, "второй ответ");

    let rows = screen_rows(&mut s, 60, 24);
    let row_with = |text: &str| {
        rows.iter()
            .find(|r| r.contains(text))
            .unwrap_or_else(|| panic!("{text:?} is not on the screen: {rows:?}"))
    };
    for n in 1..=4 {
        row_with(&format!("#{n}"));
    }
    assert!(!rows.iter().any(|r| r.contains("#5")), "{rows:?}");
    assert!(!row_with("заметка экрана").contains('#'));
    // The numbers are on the headers' rows, not beside the text.
    assert!(!row_with("второй ответ").contains('#'));
}

#[test]
fn live_rewrite_discards_partial_text() {
    // Live: partial incorrect text → rewrite → the rewritten reply.
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.push_chunk(id, "Непра");
    s.push_chunk(id, "вильный ответ.");
    s.rewrite_assistant(id);
    s.push_chunk(id, "Правильный ответ.");
    s.finish_generation(id, FinishReason::Stop, false);

    // Exactly one assistant bubble with the rewritten text (the partial one is discarded).
    let bubbles: Vec<&FeedMessage> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Assistant)
        .collect();
    assert_eq!(bubbles.len(), 1);
    assert_eq!(bubbles[0].text, "Правильный ответ.");
}

#[test]
fn ignores_chunks_from_stale_generation() {
    let mut s = ChatScreen::new();
    let current = gen_id();
    let stale = gen_id();
    s.begin_generation(current, None);
    s.push_chunk(stale, "ghost");
    s.push_chunk(current, "real");
    assert_eq!(s.feed[0].text, "real");
}

#[test]
fn cancelled_finish_adds_note() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.finish_generation(id, FinishReason::Cancelled, false);
    assert!(s.feed.iter().any(|i| i.role == FeedRole::Note));
    assert!(!s.generating);
}

#[test]
fn activate_chat_rebuilds_feed_and_resets_gen() {
    let mut s = ChatScreen::new();
    let prev = gen_id();
    s.begin_generation(prev, None); // as if a generation was running
    s.set_token_usage(prev, 42, Some(123), true, Some(7), Some(100)); // the previous chat's token counter
    let id = gen_id();
    let messages = vec![
        Message::new(MessageRole::System, "sys"),
        Message::user("привет"),
        Message::assistant("здравствуйте"),
    ];
    s.activate_chat(
        id,
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert_eq!(s.active_chat, Some(id));
    assert!(!s.generating);
    assert!(s.current_gen.is_none());
    // the previous chat's token counter is cleared (otherwise it would linger in the status bar)
    assert_eq!(s.gen_tokens, 0);
    assert!(s.gen_context.is_none());
    assert!(!s.gen_context_exact);
    assert_eq!(s.gen_cached, None, "the cache figure goes with the counter");
    // a system entry in the list draws as a note row (a dialogue transcript's
    // director intervention, spec §9.13) — three rows, not two
    assert_eq!(s.feed.len(), 3);
}

/// The cache figure describes the same request as the conversation count, so it
/// moves with it (docs/research/cached-tokens.md §4.4): set with an exact
/// `context`, left alone by a reply-only update, cleared by the next request's
/// estimate — never a stale share of a different number.
#[test]
fn the_cache_figure_moves_with_the_context() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.set_token_usage(id, 0, Some(100), false, None, None);
    assert_eq!(s.gen_cached, None, "an estimate has no cache figure");
    s.set_token_usage(id, 5, Some(120), true, Some(3), Some(90));
    assert_eq!((s.gen_context, s.gen_cached), (Some(120), Some(90)));
    s.set_token_usage(id, 6, None, false, None, None);
    assert_eq!(
        (s.gen_context, s.gen_cached),
        (Some(120), Some(90)),
        "a reply delta leaves both"
    );
    s.set_token_usage(id, 6, Some(130), false, None, None);
    assert_eq!(
        (s.gen_context, s.gen_cached),
        (Some(130), None),
        "the next estimate clears it"
    );
    // A stale generation's event changes nothing.
    s.set_token_usage(gen_id(), 9, Some(999), true, None, Some(999));
    assert_eq!(s.gen_cached, None);
}

/// The counter's place follows the chrome (spec §11.1.1, §11.3): the feed's
/// bottom border at its right corner while the feed has a border, the status
/// bar's pill where a short window takes the border away — one of the two,
/// never both. Its notes follow the settings (spec §11.6).
#[test]
fn the_counter_rides_the_feed_border_or_the_pill() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let messages = [Message::user("привет")];
    s.activate_chat(
        id,
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.begin_generation(id, None);
    s.set_token_usage(id, 10, Some(14577), true, Some(10), Some(13300));
    let counter_rows = |rows: &[String]| -> Vec<usize> {
        (0..rows.len())
            .filter(|&i| rows[i].contains("14587"))
            .collect()
    };

    // A tall window: on the feed's bottom border, at its right corner.
    let rows = screen_rows(&mut s, 120, 20);
    let at = counter_rows(&rows);
    assert_eq!(at.len(), 1, "{rows:#?}");
    let border = &rows[at[0]];
    assert!(
        border.starts_with('╰') && border.ends_with(" токены: 14587 (рассужд. 10 · кэш 91%) ╯"),
        "{border}"
    );
    assert!(at[0] < rows.len() - 4, "above the input box: {rows:#?}");

    // A seven-row window has a bare feed: the pill carries the counter.
    let rows = screen_rows(&mut s, 120, 7);
    assert_eq!(counter_rows(&rows), [6], "{rows:#?}");
    assert!(rows[6].contains("│  токены: 14587 (рассужд. 10 · кэш 91%)"));

    // The notes off in the settings: the bare total, in either place.
    let mut cfg = AppConfig::default();
    cfg.interface.show_reasoning_tokens = false;
    cfg.interface.show_cache_share = false;
    s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    let rows = screen_rows(&mut s, 120, 20);
    let at = counter_rows(&rows);
    assert!(
        rows[at[0]].ends_with("─ токены: 14587 ╯"),
        "{}",
        rows[at[0]]
    );
    let rows = screen_rows(&mut s, 120, 7);
    assert!(!rows[6].contains("рассужд") && !rows[6].contains("кэш"));
}

/// A jump from a search hit (`AppCommand::OpenChatAt`): the feed opens on the
/// requested message instead of the tail, and the message is marked.
/// See docs/history/chat-search-stage2.md §3.
#[test]
fn activate_chat_with_focus_puts_the_feed_on_that_message() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut s = ChatScreen::new();
    let messages: Vec<Message> = (0..12)
        .map(|i| Message::user(format!("реплика-{i}")))
        .collect();
    let target = messages[8].id;
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        focus_on(target),
        None,
    );
    assert!(s.feed_view.awaits_frame(), "the jump waits for its frame");
    assert_eq!(s.feed_view.marker(), Some(8));
    // The jump itself is applied by the next render — the row only exists there
    // (§1.1), so `follow` is still on until a frame is drawn.
    let mut term = Terminal::new(TestBackend::new(40, 14)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    assert!(!s.feed_view.is_following(), "a jump leaves the tail");
    let dump = format!("{:?}", term.backend().buffer());
    assert!(dump.contains("реплика-8"), "{dump}");

    // Without a focus — the usual tail.
    let mut s = ChatScreen::new();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(!s.feed_view.awaits_frame());
    assert_eq!(s.feed_view.marker(), None);
    term.draw(|f| s.render(f)).unwrap();
    assert!(s.feed_view.is_following());
    let dump = format!("{:?}", term.backend().buffer());
    assert!(dump.contains("реплика-11"), "the tail: {dump}");
}

/// The query rides the jump all the way into the feed, so the searched word is
/// highlighted inside the message the view lands on (fork S3(b)); an ordinary
/// activation — a plain switch, a new chat, bootstrap — highlights nothing.
#[test]
fn activate_chat_carries_the_highlight_query_only_on_a_jump() {
    let mut s = ChatScreen::new();
    let messages: Vec<Message> = (0..4)
        .map(|i| Message::user(format!("реплика-{i} про маркер")))
        .collect();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Jump {
            message: messages[2].id,
            query: "маркер".into(),
        },
        None,
    );
    assert_eq!(s.feed_view.marker(), Some(2));
    assert_eq!(s.feed_view.highlight(), Some("маркер"));

    // A plain activation must also clear the previous jump's query, or it would
    // light up whatever now sits at that index.
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert_eq!(s.feed_view.marker(), None);
    assert_eq!(s.feed_view.highlight(), None);
}

/// A focus request must never survive into the wrong chat: an id the newly
/// activated chat doesn't contain falls back to the tail, and both the anchor
/// and the marker left over from the previous chat are dropped. (The marker
/// outlives a manual scroll on purpose, so a chat switch is the one place that
/// has to clear it explicitly — this is the test that pins it.)
#[test]
fn focus_from_another_chat_falls_back_to_the_tail() {
    let mut s = ChatScreen::new();
    let first: Vec<Message> = (0..12)
        .map(|i| Message::user(format!("первый-{i}")))
        .collect();
    let stale = first[8].id;
    s.activate_chat(
        gen_id(),
        "Первый".into(),
        &first,
        "",
        FeedView::default(),
        focus_on(stale),
        None,
    );
    assert_eq!(s.feed_view.marker(), Some(8));

    let second: Vec<Message> = (0..12)
        .map(|i| Message::user(format!("второй-{i}")))
        .collect();
    s.activate_chat(
        gen_id(),
        "Второй".into(),
        &second,
        "",
        FeedView::default(),
        focus_on(stale),
        None,
    );
    assert!(
        !s.feed_view.awaits_frame(),
        "an id from another chat must not move anything here"
    );
    assert_eq!(
        s.feed_view.marker(),
        None,
        "and the previous chat's marker must not leak in"
    );
    assert!(
        s.feed_view.is_following(),
        "and the view falls back to the tail"
    );
}

/// Twelve short messages, more than a 14-row window shows.
fn replies(tag: &str) -> Vec<Message> {
    (0..12)
        .map(|i| Message::user(format!("{tag}-{i}")))
        .collect()
}

/// Opens `messages` as the chat `id` with the feed where `landing` says.
fn open_at(s: &mut ChatScreen, id: Uuid, messages: &[Message], landing: FeedLanding) {
    s.activate_chat(
        id,
        "Чат".into(),
        messages,
        "",
        FeedView::default(),
        landing,
        None,
    );
}

/// The screen row that shows `needle`, in a 40x14 frame.
fn row_of(s: &mut ChatScreen, needle: &str) -> Option<usize> {
    screen_rows(s, 40, 14)
        .iter()
        .position(|r| r.contains(needle))
}

/// A followed reference opens the conversation it names at its first row
/// (docs/research/feed-landing.md §3.2): it is read from its start, and the
/// feed does not follow its tail.
#[test]
fn a_landing_on_top_opens_the_chat_at_its_first_row() {
    let mut s = ChatScreen::new();
    let messages = replies("реплика");
    open_at(&mut s, gen_id(), &messages, FeedLanding::Top);
    let rows = screen_rows(&mut s, 40, 14);
    assert!(
        rows.iter().any(|r| r.contains("реплика-0")),
        "the first message is on the screen: {rows:?}"
    );
    assert!(
        !rows.iter().any(|r| r.contains("реплика-11")),
        "and the last is below it: {rows:?}"
    );
    assert!(!s.feed_view.is_following());
    assert_eq!(s.feed_view.marker(), None, "nothing is marked");
}

/// The way back (research §3.5): the place read before another conversation
/// was opened brings the same frame back, where an ordinary opening would
/// show the tail and lose the reference that was followed.
#[test]
fn a_place_read_before_leaving_brings_the_frame_back() {
    let mut s = ChatScreen::new();
    let (here, there) = (gen_id(), gen_id());
    let messages = replies("здесь");
    open_at(&mut s, here, &messages, FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    assert_eq!(
        s.feed_place(),
        s.feed_place(),
        "reading a place moves nothing"
    );
    s.feed_view.scroll_up(11);
    let left = screen_rows(&mut s, 40, 14);
    assert!(
        !left.iter().any(|r| r.contains("здесь-11")),
        "precondition: the tail is off the screen: {left:?}"
    );
    let place = s.feed_place().expect("a message is on the first row");

    open_at(&mut s, there, &replies("там"), FeedLanding::Top);
    screen_rows(&mut s, 40, 14);
    open_at(&mut s, here, &messages, FeedLanding::Place(place));
    assert_eq!(screen_rows(&mut s, 40, 14), left);
    assert!(!s.feed_view.is_following());

    // A place whose message the chat no longer shows is the tail.
    let gone = FeedPlace {
        message: Uuid::new_v4(),
        row: 2,
    };
    open_at(&mut s, here, &messages, FeedLanding::Place(gone));
    screen_rows(&mut s, 40, 14);
    assert!(s.feed_view.is_following());
}

/// A variant switch rebuilds the open chat with another message in a bubble's
/// place (research §3.3). The bubble is on the screen, so the frame does not
/// move: the row that showed the old variant shows the new one — where an
/// activation used to send the feed to its last row.
#[test]
fn a_reveal_of_a_bubble_on_the_screen_does_not_move_the_feed() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let mut messages = replies("реплика");
    open_at(&mut s, id, &messages, FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_up(11);
    // The lowest bubble on the screen that has another above it. The trailing
    // space keeps the label numbered 1 from matching the one numbered 11.
    let shown: Vec<usize> = (0..12)
        .filter(|i| row_of(&mut s, &format!("реплика-{i} ")).is_some())
        .collect();
    assert!(shown.len() >= 2, "precondition: two bubbles on the screen");
    let k = *shown.last().unwrap();
    let at = row_of(&mut s, &format!("реплика-{k} ")).unwrap();
    let neighbour = format!("реплика-{} ", k - 1);
    let above = row_of(&mut s, &neighbour).unwrap();
    assert!(k < 11, "precondition: scrolled away from the tail");

    // The line from that message on is another variant's, and longer.
    messages.truncate(k);
    let variant = Message::user("вариант-2");
    let first = variant.id;
    messages.push(variant);
    messages.extend(replies("дальше"));
    open_at(
        &mut s,
        id,
        &messages,
        FeedLanding::Reveal { message: first },
    );

    assert_eq!(
        row_of(&mut s, "вариант-2"),
        Some(at),
        "on the row it replaced"
    );
    assert_eq!(
        row_of(&mut s, &neighbour),
        Some(above),
        "what is above stands"
    );
    assert!(!s.feed_view.is_following());
    assert_eq!(s.feed_view.marker(), None, "the mark on the header says it");
}

/// The same switch typed from the tail (`/branch N K`): the bubble is far
/// above the view, so it is brought to the view's first row.
#[test]
fn a_reveal_of_a_bubble_off_the_screen_brings_it_to_the_first_row() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let mut messages = replies("реплика");
    open_at(&mut s, id, &messages, FeedLanding::Tail);
    assert_eq!(
        row_of(&mut s, "реплика-2"),
        None,
        "precondition: off the screen"
    );

    messages.truncate(2);
    let variant = Message::user("вариант-2");
    let first = variant.id;
    messages.push(variant);
    messages.extend(replies("дальше"));
    open_at(
        &mut s,
        id,
        &messages,
        FeedLanding::Reveal { message: first },
    );

    let rows = screen_rows(&mut s, 40, 14);
    assert_eq!(
        s.feed_place(),
        Some(FeedPlace {
            message: first,
            row: 0
        }),
        "{rows:?}"
    );
    assert!(rows.iter().any(|r| r.contains("вариант-2")), "{rows:?}");
}

/// A landing is asked for by an activation and applied by the next frame, and
/// a note often arrives between the two: a switch says which variant is on
/// the line, a search hit in a parked branch names the branch. The feed was
/// following its tail when the activation came, and a note scrolls a
/// following feed to its end — which used to drop the landing before any
/// frame had drawn it. Asking for a landing ends the following.
#[test]
fn a_note_after_the_activation_does_not_cancel_the_landing() {
    let id = gen_id();
    let messages = replies("реплика");
    let target = messages[3].id;
    let place = FeedPlace {
        message: target,
        row: 0,
    };
    for landing in [
        focus_on(target),
        FeedLanding::Reveal { message: target },
        FeedLanding::Place(place),
        FeedLanding::Top,
    ] {
        let mut s = ChatScreen::new();
        open_at(&mut s, id, &messages, FeedLanding::Tail);
        screen_rows(&mut s, 40, 14);
        assert!(s.feed_view.is_following(), "precondition: at the tail");

        open_at(&mut s, id, &messages, landing.clone());
        s.push_note("заметка");
        let rows = screen_rows(&mut s, 40, 14);
        assert!(
            !s.feed_view.is_following(),
            "{landing:?}: the note sent the feed to its tail"
        );
        let wanted = if landing == FeedLanding::Top {
            "реплика-0 "
        } else {
            "реплика-3 "
        };
        assert!(
            rows.iter().any(|r| r.contains(wanted)),
            "{landing:?}: {rows:?}"
        );
    }
}

/// The feed's rows of a 40x14 frame, less the border column the scrollbar's
/// thumb is drawn on: a feed that grew has a shorter thumb.
fn feed_body(s: &mut ChatScreen) -> Vec<String> {
    screen_rows(s, 40, 14)
        .iter()
        .map(|r| r.chars().take(39).collect())
        .collect()
}

/// What arrives in the open chat by itself — a background run's result, a
/// follow-up, rows from the messenger — is delivered by a rebuild of the
/// feed (docs/research/feed-landing.md §2.2, §3.6). A reader elsewhere in the
/// conversation keeps the rows they are reading, where the rebuild used to
/// send them to the last row; and a note above those rows, which a rebuild
/// drops, does not shift them.
#[test]
fn a_refresh_leaves_a_reader_on_the_rows_they_are_reading() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let mut messages = replies("реплика");
    open_at(&mut s, id, &messages, FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_up(14);
    let reading = feed_body(&mut s);
    assert!(!s.feed_view.is_following(), "precondition: scrolled away");

    messages.push(Message::assistant("пришло само"));
    open_at(&mut s, id, &messages, FeedLanding::Hold);
    assert_eq!(feed_body(&mut s), reading, "the rows did not move");
    assert!(!s.feed_view.is_following());
    assert!(
        s.feed.iter().any(|m| m.text == "пришло само"),
        "and the feed holds what arrived"
    );

    // The same with a note standing above the view when the rows arrive: the
    // rebuild drops it, and the rows under the reader stay where they are.
    let mut s = ChatScreen::new();
    let mut messages = replies("реплика");
    open_at(&mut s, id, &messages[..2], FeedLanding::Tail);
    s.push_note("заметка");
    for m in &messages[2..] {
        s.echo_user_message(m.text.clone(), Some(m.id));
    }
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_up(6);
    let reading = feed_body(&mut s);
    assert!(
        !reading.iter().any(|r| r.contains("заметка")),
        "precondition: the note is above the view: {reading:?}"
    );
    messages.push(Message::assistant("пришло само"));
    open_at(&mut s, id, &messages, FeedLanding::Hold);
    assert_eq!(
        feed_body(&mut s),
        reading,
        "the note took no row of the view"
    );
}

/// A chapter as `/file view` sends it: a heading and more lines than a 40x14 frame has.
fn chapter() -> crate::features::file_view::FileView {
    let body: Vec<String> = (0..30).map(|i| format!("Абзац-{i} главы.")).collect();
    crate::features::file_view::FileView::new(
        "story://c/s/chapter/1".into(),
        "глава 1.md".into(),
        "20.0 KB".into(),
        &format!(
            "## Жёлтый пуховик\n\n**Дождь** шёл.\n\n{}",
            body.join("\n\n")
        ),
        crate::features::file_view::ViewKind::Markdown,
        "/file save #1".into(),
    )
}

fn viewed(s: &ChatScreen) -> Vec<usize> {
    let is_file = |(_, m): &(usize, &FeedMessage)| m.role == FeedRole::File;
    s.feed
        .iter()
        .enumerate()
        .filter(is_file)
        .map(|(at, _)| at)
        .collect()
}

/// `/file view` (docs/research/file-view-and-story-text.md §3.1): the text is read from
/// its beginning, so the view stands on the block's first row — its header — and not at
/// the feed's end, where a note would have left it. Markdown is rendered, and the block is
/// no message: it takes no number.
#[test]
fn a_viewed_file_is_read_from_its_first_row() {
    let mut s = ChatScreen::new();
    let messages = replies("реплика");
    open_at(&mut s, gen_id(), &messages, FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    s.set_file_progress(crate::features::file_command::FileProgress::Viewed(
        chapter(),
    ));
    let rows = screen_rows(&mut s, 40, 14);
    let header = rows
        .iter()
        .position(|r| r.contains("глава 1.md") && r.contains("20.0 KB"));
    assert_eq!(header, Some(1), "right under the panel's border: {rows:?}");
    // The block's header and the text's own heading are two things: a row between them.
    let inside = |row: &str| row.chars().filter(|c| c.is_alphanumeric()).count();
    assert_eq!(
        inside(&rows[2]),
        0,
        "a blank row under the header: {rows:?}"
    );
    assert!(rows[3].contains("Жёлтый пуховик"), "{rows:?}");
    assert!(
        rows.iter()
            .any(|r| r.contains("Дождь шёл") && !r.contains('*')),
        "rendered, not shown as source: {rows:?}"
    );
    assert!(rows.iter().any(|r| r.contains("Абзац-0")), "{rows:?}");
    assert!(!s.feed_view.is_following());
    assert_eq!(
        last_number(&s.feed) as usize,
        messages.len(),
        "not a message of the conversation"
    );
}

/// The same file again is the same block, moved to the feed's end — and a jump's mark
/// stays on its message when the block leaves from above it.
#[test]
fn viewing_a_file_again_moves_its_block() {
    let mut s = ChatScreen::new();
    let messages = replies("реплика");
    let id = gen_id();
    open_at(&mut s, id, &messages[..4], FeedLanding::Tail);
    s.show_file(chapter());
    for m in &messages[4..] {
        s.echo_user_message(m.text.clone(), Some(m.id));
    }
    assert_eq!(viewed(&s), [4]);
    s.feed_view.focus_message(&s.feed, messages[6].id, None);
    s.show_file(chapter());
    assert_eq!(viewed(&s), [messages.len()], "one block, at the end");
    assert_eq!(
        s.feed_view.marked(&s.feed),
        Some(messages[6].id),
        "the mark followed its message"
    );
    // Another file is a block of its own.
    let mut other = chapter();
    other.key = "story://c/s/chapter/2".into();
    s.show_file(other);
    assert_eq!(viewed(&s), [messages.len(), messages.len() + 1]);
}

/// While a reply is being written the block goes above it: under the streaming bubble it
/// would end the feed, and the next chunk would open a second bubble.
#[test]
fn a_file_viewed_under_a_reply_does_not_split_it() {
    let mut s = ChatScreen::new();
    open_at(&mut s, gen_id(), &replies("реплика"), FeedLanding::Tail);
    let turn = gen_id();
    s.begin_generation(turn, None);
    s.push_chunk(turn, "Начало ");
    let bubbles = s.feed.len();
    s.show_file(chapter());
    s.push_chunk(turn, "и конец.");
    assert_eq!(s.feed.len(), bubbles + 1, "one block came, no bubble did");
    assert_eq!(s.feed.last().unwrap().text, "Начало и конец.");
    assert_eq!(viewed(&s), [bubbles - 1]);
    let rows = screen_rows(&mut s, 40, 14);
    assert!(rows[1].contains("глава 1.md"), "{rows:?}");
}

/// A background run lands in the open chat while its chapter is being read: the feed is
/// rebuilt from the stored messages, the block is put back under the message it stood
/// under, and the reader stays on their row. Opening the chat again is what ends it.
#[test]
fn a_viewed_file_survives_a_refresh_and_leaves_with_the_chat() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let mut messages = replies("реплика");
    open_at(&mut s, id, &messages, FeedLanding::Tail);
    // The refresh drops this note, and every row under it moves up: the reader's row is
    // found by the block it is in, not by its number.
    s.push_note("заметка");
    s.show_file(chapter());
    let mut second = chapter();
    second.key = "story://c/s/chapter/2".into();
    s.show_file(second);
    s.show_file(chapter());
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_down(10);
    let reading = feed_body(&mut s);
    assert!(
        reading.iter().any(|r| r.contains("Абзац-5")),
        "precondition: inside the text: {reading:?}"
    );

    messages.push(Message::assistant("пришло само"));
    open_at(&mut s, id, &messages, FeedLanding::Hold);
    assert_eq!(feed_body(&mut s), reading, "the rows did not move");
    let at = messages.len() - 1;
    assert_eq!(viewed(&s), [at, at + 1], "above what arrived");
    let keys: Vec<&str> = s
        .feed
        .iter()
        .filter_map(|m| m.viewed.as_ref().map(|v| v.key.as_str()))
        .collect();
    assert_eq!(
        keys,
        ["story://c/s/chapter/2", "story://c/s/chapter/1"],
        "in the order they stood"
    );

    open_at(&mut s, id, &messages, FeedLanding::Tail);
    assert!(viewed(&s).is_empty(), "the chat opened again");
}

/// A text viewed in a chat with no message yet stands above the first one that comes.
#[test]
fn a_file_viewed_in_an_empty_chat_stays_above_the_first_message() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    open_at(&mut s, id, &[], FeedLanding::Tail);
    s.show_file(chapter());
    open_at(&mut s, id, &replies("реплика"), FeedLanding::Hold);
    assert_eq!(viewed(&s), [0]);
}

/// With a chapter open for reading, the feed's end is far below the view. A save leaves the
/// reader where they are and is said on the status bar; an answer they have to act on — a
/// refusal, a list — is what the feed goes to. Found on the owner's real story: the note
/// was written, and nothing on the screen changed.
#[test]
fn an_answer_under_a_viewed_file_is_seen() {
    use crate::features::file_command::FileProgress;
    let reading = || {
        let mut s = ChatScreen::new();
        open_at(&mut s, gen_id(), &[], FeedLanding::Tail);
        s.show_file(chapter());
        screen_rows(&mut s, 60, 14);
        s
    };
    let written = || FileProgress::Written {
        name: "Простой турист".into(),
        path: "/книги/турист.md".into(),
        detail: None,
    };
    let mut s = reading();
    let before = screen_rows(&mut s, 60, 14)[..8].to_vec();
    s.set_file_progress(written());
    let rows = screen_rows(&mut s, 60, 14);
    assert_eq!(rows[..8], before, "the reader keeps their place");
    let said = s.copy_outcome().expect("said on the status bar");
    assert_eq!(said, ("сохранено: Простой турист", false));

    for answer in [
        FileProgress::Failed("уже существует".into()),
        FileProgress::Stories(Vec::new()),
        FileProgress::Listed {
            items: Vec::new(),
            stored: Vec::new(),
            images: Vec::new(),
            dir: String::new(),
        },
    ] {
        let mut s = reading();
        s.set_file_progress(answer);
        let said = s.feed.last().unwrap().text.clone();
        let rows = screen_rows(&mut s, 60, 14).join("\n");
        let head: String = said.chars().take(20).collect();
        assert!(
            rows.contains(&head),
            "{said:?} is not on the screen:\n{rows}"
        );
    }

    // At the feed's end the note is in view, and the bar has nothing to add.
    let mut s = ChatScreen::new();
    open_at(&mut s, gen_id(), &replies("реплика"), FeedLanding::Tail);
    screen_rows(&mut s, 60, 14);
    s.set_file_progress(written());
    assert_eq!(s.copy_outcome(), None);
}

/// `/story` reaches the orchestrator whatever it asks, its list is one numbered note, and
/// a subcommand there is not is answered on the spot.
#[test]
fn a_story_command_is_sent_and_its_list_is_numbered() {
    use crate::features::file_command::{FileProgress, StoryLine};
    use crate::features::story_command::StoryCommand;
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    type_str(&mut s, "/story save сказка.md");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::Story(StoryCommand::Save {
            line: "сказка.md".into()
        }))
    );
    type_str(&mut s, "/story print");
    let sent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(sent, None);
    assert!(s.feed.last().unwrap().text.contains("/story view"));

    let line = |name: &str, state: &str| StoryLine {
        name: name.into(),
        state: state.into(),
    };
    s.set_file_progress(FileProgress::Stories(vec![
        line("Простой турист", "главы: 1–3 из 3"),
        line("harbour", "главы: 1"),
    ]));
    let note = &s.feed.last().unwrap().text;
    assert!(
        note.contains("#1 Простой турист — главы: 1–3 из 3") && note.contains("#2 harbour"),
        "{note}"
    );
    s.set_file_progress(FileProgress::Written {
        name: "Простой турист".into(),
        path: "/книги/турист.md".into(),
        detail: Some("главы: 1–3 из 3".into()),
    });
    let note = &s.feed.last().unwrap().text;
    assert!(
        note.contains("/книги/турист.md") && note.contains("из 3"),
        "{note}"
    );
}

/// A text longer than the feed takes ends on the command that writes all of it.
#[test]
fn a_cut_text_names_the_way_to_the_rest() {
    let mut s = ChatScreen::new();
    open_at(&mut s, gen_id(), &[], FeedLanding::Tail);
    let mut long = chapter();
    long.kind = crate::features::file_view::ViewKind::Plain;
    long.cut = Some("/file save #1".into());
    s.show_file(long);
    s.feed_view.scroll_to_bottom();
    let rows = screen_rows(&mut s, 40, 14).join("\n");
    assert!(rows.contains("/file save #1"), "{rows}");
}

/// A feed that follows its tail still does after a refresh, and shows what
/// arrived.
#[test]
fn a_refresh_of_a_feed_at_its_tail_shows_what_arrived() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let mut messages = replies("реплика");
    open_at(&mut s, id, &messages, FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);

    messages.push(Message::assistant("пришло само"));
    open_at(&mut s, id, &messages, FeedLanding::Hold);
    let rows = screen_rows(&mut s, 40, 14);
    assert!(s.feed_view.is_following());
    assert!(rows.iter().any(|r| r.contains("пришло само")), "{rows:?}");
}

/// A refresh touches nothing of the person's: the in-feed search stays open
/// on its query, a jump's mark stays on its message, and the input box keeps
/// its text, its cursor and its undo history — whatever draft the activation
/// carries (research §3.6). An activation of the same chat used to close the
/// search, drop the mark and reload the box.
#[test]
fn a_refresh_keeps_the_search_the_mark_and_the_input_box() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    let mut messages = replies("реплика");
    let marked = messages[4].id;
    open_at(&mut s, id, &messages, focus_on(marked));
    screen_rows(&mut s, 40, 14);
    assert_eq!(s.feed_view.marker(), Some(4));

    // A message being typed, the cursor in its middle.
    for c in "черновик".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    s.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    s.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    let cursor = s.input.cursor();
    // The search opened over it.
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    for c in "реплика".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    screen_rows(&mut s, 40, 14);
    let matches = s.feed_view.match_position().map(|(_, of)| of);
    assert_eq!(matches, Some(12), "precondition: a match in every message");

    messages.push(Message::assistant("реплика сама"));
    s.activate_chat(
        id,
        "Чат".into(),
        &messages,
        "черн",
        FeedView::default(),
        FeedLanding::Hold,
        None,
    );
    screen_rows(&mut s, 40, 14);

    assert!(s.search.is_some(), "the search field is still open");
    assert_eq!(
        s.feed_view.match_position().map(|(_, of)| of),
        Some(13),
        "and counts what arrived"
    );
    assert_eq!(s.feed_view.marker(), Some(4), "the mark is on its message");
    assert_eq!(s.input.text(), "черновик", "not the stored draft");
    assert_eq!(s.input.cursor(), cursor, "the cursor where it was");
    assert!(s.input.undo(), "the undo history is the box's own");
}

/// The input box is loaded from a chat's draft **when the chat changes**, and
/// by no activation of the chat that is already open — a regeneration, a
/// variant switch, a take-back all rebuild the feed under a box the person
/// may be typing in.
#[test]
fn the_input_box_is_loaded_only_when_the_chat_changes() {
    let mut s = ChatScreen::new();
    let (here, there) = (gen_id(), gen_id());
    let messages = replies("реплика");
    let open = |s: &mut ChatScreen, id: Uuid, draft: &str, landing: FeedLanding| {
        s.activate_chat(
            id,
            "Чат".into(),
            &messages,
            draft,
            FeedView::default(),
            landing,
            None,
        );
    };
    open(&mut s, here, "первый", FeedLanding::Tail);
    assert_eq!(
        s.input.text(),
        "первый",
        "a chat that opens brings its draft"
    );

    s.handle_key(KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE));
    s.handle_key(KeyEvent::new(KeyCode::Home, KeyModifiers::NONE));
    let cursor = s.input.cursor();
    for landing in [
        FeedLanding::Tail,
        FeedLanding::Top,
        FeedLanding::Reveal {
            message: messages[3].id,
        },
        FeedLanding::Hold,
    ] {
        open(&mut s, here, "устарело", landing.clone());
        assert_eq!(s.input.text(), "первый!", "{landing:?}");
        assert_eq!(s.input.cursor(), cursor, "{landing:?}");
    }

    open(&mut s, there, "второй", FeedLanding::Tail);
    assert_eq!(s.input.text(), "второй", "another chat's draft is loaded");
    // A hold for a chat that was not the open one has nothing to hold.
    open(&mut s, here, "снова первый", FeedLanding::Hold);
    assert_eq!(s.input.text(), "снова первый");
    assert!(s.feed_view.is_following(), "and it opens at its tail");
}

/// A turn the app started on a notice scrolls into view only for a feed that
/// was following its tail; a turn the person asked for always does
/// (research §3.6).
#[test]
fn a_woken_turn_does_not_take_a_reader_to_the_tail() {
    let mut s = ChatScreen::new();
    open_at(&mut s, gen_id(), &replies("реплика"), FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_up(12);
    screen_rows(&mut s, 40, 14);

    s.begin_woken_generation(gen_id(), None);
    assert!(
        !s.feed_view.is_following(),
        "a reader stays where they read"
    );
    assert!(s.generating, "the turn is running all the same");

    s.begin_generation(gen_id(), None);
    assert!(s.feed_view.is_following(), "a turn asked for is shown");

    s.begin_woken_generation(gen_id(), None);
    assert!(
        s.feed_view.is_following(),
        "and a feed at its tail follows it"
    );
}

/// `Ctrl+T` reshapes every block, and a reader scrolled into the middle of a
/// conversation stays on the message they were reading
/// (docs/research/feed-landing.md, fork F2) — where the feed used to keep its
/// row number, and so showed whatever message that row became.
#[test]
fn ctrl_t_keeps_a_reader_on_the_message_they_were_reading() {
    let mut s = ChatScreen::new();
    let messages: Vec<Message> = (0..10)
        .map(|i| {
            let mut m = Message::assistant(format!("ответ-{i}"));
            m.thoughts = Some("мысль ".repeat(40));
            m
        })
        .collect();
    open_at(&mut s, gen_id(), &messages, FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_up(9);
    screen_rows(&mut s, 40, 14);
    let reading = s.feed_place().expect("a message is on the first row");

    for _ in 0..2 {
        s.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL));
        screen_rows(&mut s, 40, 14);
        assert_eq!(s.feed_place().map(|p| p.message), Some(reading.message));
    }
    // A window made narrower, then wider again: the same.
    for width in [28, 60] {
        screen_rows(&mut s, width, 14);
        assert_eq!(s.feed_place().map(|p| p.message), Some(reading.message));
    }
}

/// A search hit opens the chat with the **match** on the screen (research
/// fork F3): in a message taller than the window it used to open on the
/// message's first row, the word below the fold.
#[test]
fn a_search_hit_opens_with_its_match_on_the_screen() {
    let mut s = ChatScreen::new();
    let mut messages = replies("реплика");
    let long = Message::assistant(format!(
        "{} жемчуг {}",
        "вода ".repeat(150),
        "вода ".repeat(30)
    ));
    let hit = long.id;
    messages[6] = long;
    open_at(
        &mut s,
        gen_id(),
        &messages,
        FeedLanding::Jump {
            message: hit,
            query: "жемчуг".into(),
        },
    );
    let rows = screen_rows(&mut s, 40, 14);
    assert!(
        rows.iter().any(|r| r.contains("жемчуг")),
        "the match is on the screen: {rows:?}"
    );
    let place = s.feed_place().unwrap();
    assert_eq!(place.message, hit);
    assert!(place.row > 0, "not the message's first row");
    assert_eq!(s.feed_view.marker(), Some(6), "and the message is marked");
}

/// The view's first row held for a reveal is the **open chat's**: a reveal
/// that arrives with another chat's activation has nothing to hold, and the
/// bubble goes to the first row.
#[test]
fn a_reveal_holds_nothing_of_another_chats_view() {
    let mut s = ChatScreen::new();
    open_at(&mut s, gen_id(), &replies("первый"), FeedLanding::Tail);
    screen_rows(&mut s, 40, 14);
    s.feed_view.scroll_up(11);
    screen_rows(&mut s, 40, 14);

    let second = replies("второй");
    let first = second[9].id;
    open_at(
        &mut s,
        gen_id(),
        &second,
        FeedLanding::Reveal { message: first },
    );
    screen_rows(&mut s, 40, 14);
    assert_eq!(
        s.feed_place(),
        Some(FeedPlace {
            message: first,
            row: 0
        })
    );
}

/// The yank split (docs/history/chat-search-stage2.md §1.3, §4): after the user has
/// scrolled away, content that arrives on its own leaves the view alone, while
/// user-initiated content still goes to the tail.
#[test]
fn arriving_content_does_not_yank_a_scrolled_away_reader() {
    let id = gen_id();
    let mut s = ChatScreen::new();
    s.push_user_message("вопрос".into());
    s.begin_generation(id, None);
    s.feed_view.scroll_up(5); // the user scrolled up to read
    assert!(!s.feed_view.is_following());

    // Arrives on its own — the position is kept.
    s.push_tool_call(
        id,
        "c1".into(),
        "web_search".into(),
        "{}".into(),
        "ок".into(),
        0,
    );
    assert!(!s.feed_view.is_following(), "a tool card must not yank");
    s.push_note("заметка");
    assert!(!s.feed_view.is_following(), "a note must not yank");
    s.continue_assistant(id);
    assert!(!s.feed_view.is_following(), "a followup must not yank");
    s.rewrite_assistant(id);
    assert!(!s.feed_view.is_following(), "a rewrite must not yank");

    // User-initiated — back to the tail.
    s.push_user_message("ещё".into());
    assert!(s.feed_view.is_following(), "sending goes to the tail");

    // While already following, all of them keep following.
    let id2 = gen_id();
    s.begin_generation(id2, None);
    assert!(s.feed_view.is_following());
    s.push_tool_call(
        id2,
        "c1".into(),
        "web_search".into(),
        "{}".into(),
        "ок".into(),
        0,
    );
    s.push_note("ещё заметка");
    assert!(s.feed_view.is_following());
}

#[test]
fn feed_scroll_requests_clear_only_with_vs16_emoji() {
    // Scrolling a feed with plain text doesn't require a full redraw (no flicker),
    // while with a VS16 emoji (`🗂️`) it does (wipes a "hanging" artifact on conhost).
    let id = gen_id();

    let mut clean = ChatScreen::new();
    clean.activate_chat(
        id,
        "Чат".into(),
        &[Message::assistant("обычный текст")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    clean.handle_key(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
    assert!(
        !clean.take_feed_scrolled(),
        "plain text needs no full redraw"
    );
    // the flag is taken exactly once
    assert!(!clean.take_feed_scrolled());

    let mut emoji = ChatScreen::new();
    emoji.activate_chat(
        id,
        "Чат".into(),
        &[Message::assistant("## 🗂️ Хэш")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    emoji.handle_key(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
    assert!(
        emoji.take_feed_scrolled(),
        "a VS16 emoji needs a full redraw"
    );
    // no repeated request without a new scroll
    assert!(!emoji.take_feed_scrolled());

    // The loop takes the flag via the generalized `take_full_redraw` — the feed source is
    // included (otherwise the VS16-artifact fix would silently break when a second source is added).
    emoji.handle_key(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
    assert!(
        emoji.take_full_redraw(),
        "scrolling the feed with VS16 is part of take_full_redraw"
    );
    assert!(!emoji.take_full_redraw());
}

#[test]
fn enter_sends_when_idle_and_nonempty() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    for c in "привет".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(intent, Some(ChatIntent::Send("привет".into())));
    // the field is cleared
    assert!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .is_none()
    );
}

#[test]
fn shift_alt_enter_and_ctrl_j_insert_newline_not_send() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    for c in "ab".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    // Shift+Enter — a line break, not a send.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT)),
        None
    );
    for c in "cd".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    // Alt+Enter — the same break (a fallback for terminals with no kitty protocol).
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)),
        None
    );
    for c in "ef".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    // Ctrl+J — a line feed, the break Terminal.app delivers.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL)),
        None
    );
    for c in "gh".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    assert_eq!(s.input.text(), "ab\ncd\nef\ngh");
    // A bare Enter still sends the whole multiline input.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::Send("ab\ncd\nef\ngh".into()))
    );
}

/// `interface.newline_key` (spec §11.5): `Ctrl+Enter` sends until it is the
/// chosen key, then breaks the line — and the fallbacks keep breaking it.
#[test]
fn ctrl_enter_breaks_the_line_once_it_is_the_chosen_key() {
    use crate::shared::config::NewlineKey;
    let ctrl_enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL);
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    for c in "ab".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    // The default: `Ctrl+Enter` sends, as it always has.
    assert_eq!(
        s.handle_key(ctrl_enter),
        Some(ChatIntent::Send("ab".into()))
    );

    let mut cfg = AppConfig::default();
    cfg.interface.newline_key = NewlineKey::CtrlEnter;
    s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    assert_eq!(s.newline_key(), NewlineKey::CtrlEnter);
    for c in "cd".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    assert_eq!(s.handle_key(ctrl_enter), None);
    s.handle_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE));
    // A fallback still breaks the line under the choice.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)),
        None
    );
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE));
    assert_eq!(s.input.text(), "cd\ne\nf");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::Send("cd\ne\nf".into()))
    );
}

/// The input box's footer names the chosen key — `Alt+Enter` is what the
/// terminal guess says over SSH from Windows Terminal, which keeps that chord
/// for itself (spec §11.5).
#[test]
fn the_input_footer_names_the_chosen_newline_key() {
    use crate::shared::config::NewlineKey;
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    // Unset in a test binary, the terminal's answer is the historical wording.
    let rows = screen_rows(&mut s, 120, 20).join("\n");
    assert!(rows.contains("Shift+Enter перенос"), "{rows}");
    let mut cfg = AppConfig::default();
    cfg.interface.newline_key = NewlineKey::CtrlJ;
    s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    let rows = screen_rows(&mut s, 120, 20).join("\n");
    assert!(rows.contains("Ctrl+J перенос"), "{rows}");
    assert!(!rows.contains("Shift+Enter"), "{rows}");
}

#[test]
fn activate_chat_loads_draft_without_marking_dirty() {
    let mut s = ChatScreen::new();
    // Activating a chat with a saved draft loads it into the input box...
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[],
        "недописанный текст",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert_eq!(s.input.text(), "недописанный текст");
    // ...but doesn't mark the draft "dirty" (otherwise it would be sent right back).
    assert_eq!(s.take_dirty_draft(), None);
    // Switching to a chat with no draft clears the input box.
    s.activate_chat(
        gen_id(),
        "Новый".into(),
        &[],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(s.input.is_empty());
    assert_eq!(s.take_dirty_draft(), None);
}

#[test]
fn typing_marks_draft_dirty_and_take_returns_text_once() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "черновик");
    // The first take returns the typed text...
    assert_eq!(s.take_dirty_draft(), Some("черновик".into()));
    // ...a repeat — None, until the input changes again.
    assert_eq!(s.take_dirty_draft(), None);
}

#[test]
fn sending_clears_draft_to_empty() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    type_str(&mut s, "вопрос");
    let _ = s.take_dirty_draft(); // took the draft while typing
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(intent, Some(ChatIntent::Send("вопрос".into())));
    // Sending cleared the field — the draft became empty (the UI will send SetDraft("")).
    assert_eq!(s.take_dirty_draft(), Some(String::new()));
}

#[test]
fn restore_input_sets_when_empty_and_prepends_when_not() {
    let mut s = ChatScreen::new();
    // An empty field is simply filled.
    s.restore_input("вопрос".into());
    assert_eq!(s.input.text(), "вопрос");
    // Non-empty — the text is prepended, the existing input is kept, and a blank
    // line separates the restored message from the draft (spec §11.7).
    s.input.clear();
    type_str(&mut s, "хвост");
    s.restore_input("голова ".into());
    assert_eq!(s.input.text(), "голова\n\nхвост");
    // The separator is exactly one blank line, whatever whitespace the two
    // sides brought with them.
    s.input.clear();
    type_str(&mut s, "хвост");
    s.restore_input("голова".into());
    assert_eq!(s.input.text(), "голова\n\nхвост");
    // A blank restored message leaves the draft exactly as typed.
    s.input.clear();
    type_str(&mut s, "хвост");
    s.restore_input("   ".into());
    assert_eq!(s.input.text(), "хвост");
}

#[test]
fn ctrl_u_emits_impersonate_with_input_seed() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "начало");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
        Some(ChatIntent::Impersonate {
            seed: "начало".into()
        })
    );
    // Suppressed during generation.
    s.begin_generation(gen_id(), None);
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)),
        None
    );
}

#[test]
fn impersonation_stream_then_stop_commits_text_to_input() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "Я "); // the seed
    let id = gen_id();
    s.begin_impersonation(id);
    assert!(s.is_impersonating());
    s.push_impersonation_chunk(id, "хочу узнать про Rust");
    s.finish_impersonation(id, FinishReason::Stop);
    assert!(!s.is_impersonating());
    // The reply text (seed + generated) — in the input box.
    assert_eq!(s.input.text(), "Я хочу узнать про Rust");
}

#[test]
fn impersonation_cancel_keeps_seed_and_discards_generated() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "черновик");
    let id = gen_id();
    s.begin_impersonation(id);
    s.push_impersonation_chunk(id, " дополнение");
    // Esc during impersonation — the cancel intent.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Some(ChatIntent::CancelImpersonation)
    );
    // Cancellation (Cancelled) discards the generated part — the field keeps the seed.
    s.finish_impersonation(id, FinishReason::Cancelled);
    assert!(!s.is_impersonating());
    assert_eq!(s.input.text(), "черновик");
}

#[test]
fn impersonation_timeout_keeps_partial_text() {
    // An impersonation timeout arrives as `Length` (not `Cancelled`) — the truncated
    // reply must be kept in the field, not vanish.
    let mut s = ChatScreen::new();
    type_str(&mut s, "Я ");
    let id = gen_id();
    s.begin_impersonation(id);
    s.push_impersonation_chunk(id, "хочу узнать про");
    s.finish_impersonation(id, FinishReason::Length);
    assert!(!s.is_impersonating());
    assert_eq!(s.input.text(), "Я хочу узнать про");
}

/// A draft the provider's filter stopped is kept like a length-cut one, and the
/// feed says why it is a fragment (docs/research/content-filter-finish.md).
#[test]
fn impersonation_stopped_by_the_filter_keeps_the_draft_and_says_why() {
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    let mut s = ChatScreen::new();
    type_str(&mut s, "I ");
    let id = gen_id();
    s.begin_impersonation(id);
    s.push_impersonation_chunk(id, "want to ask about");
    s.finish_impersonation(id, FinishReason::Filtered);
    assert!(!s.is_impersonating());
    assert_eq!(s.input.text(), "I want to ask about");
    let last = s.feed.last().expect("a note");
    assert_eq!(last.role, FeedRole::Note);
    assert_eq!(last.text, loc.t("ui.err.impersonation_filtered"));
}

#[test]
fn keys_ignored_during_impersonation_except_cancel_quit() {
    let mut s = ChatScreen::new();
    s.begin_impersonation(gen_id());
    // A regular key isn't typed into the field (the field is hidden).
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        None
    );
    // Ctrl+Q / F10 still quit (quit moved off Ctrl+C).
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
        Some(ChatIntent::Quit)
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE)),
        Some(ChatIntent::Quit)
    );
}

#[test]
fn render_during_impersonation_does_not_panic() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_impersonation(id);
    s.push_impersonation_chunk(id, "текст реплики");
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
}

/// The screen threads the chat server's status into the feed: only a reported
/// `NotConfigured` brings the setup routes, and the screen's own starting status
/// (`Connecting`) does not — a configured install must not flash them on launch
/// (docs/research/public-release-readiness.md §3.2).
#[test]
fn setup_routes_follow_the_reported_chat_status() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let drawn = |s: &mut ChatScreen| {
        let mut term = Terminal::new(TestBackend::new(240, 20)).unwrap();
        term.draw(|f| s.render(f)).unwrap();
        let buf = term.backend().buffer().clone();
        buf.content().iter().map(|c| c.symbol()).collect::<String>()
    };
    let mut s = ChatScreen::new();
    assert!(
        !drawn(&mut s).contains("mindfork demo"),
        "shown before any status"
    );

    s.set_server_status(ServerStatuses {
        chat: ServerStatus::NotConfigured,
        ..ready_statuses()
    });
    assert!(drawn(&mut s).contains("mindfork demo"));

    s.set_server_status(ready_statuses());
    assert!(
        !drawn(&mut s).contains("mindfork demo"),
        "kept after an engine was set"
    );
}

#[test]
fn ctrl_r_and_e_emit_intents_when_idle() {
    let mut s = ChatScreen::new();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
        Some(ChatIntent::RegenerateLast)
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL)),
        Some(ChatIntent::DeleteLastExchange)
    );
}

#[test]
fn ctrl_r_and_e_suppressed_while_generating() {
    let mut s = ChatScreen::new();
    s.begin_generation(gen_id(), None);
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
        None
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL)),
        None
    );
}

/// Turns on `Ctrl+R`/`Ctrl+E` confirmation via a settings snapshot.
fn with_confirm() -> ChatScreen {
    let mut s = ChatScreen::new();
    let mut cfg = AppConfig::default();
    cfg.interface.confirm_destructive_keys = true;
    s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    s
}

#[test]
fn ctrl_r_with_confirm_opens_popup_then_enter_confirms() {
    let mut s = with_confirm();
    // The first press doesn't yield an intent — it opens the confirmation popup.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
        None
    );
    assert_eq!(s.confirm, Some(ConfirmAction::Regenerate));
    // Enter confirms and closes the popup.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::RegenerateLast)
    );
    assert_eq!(s.confirm, None);
}

#[test]
fn ctrl_e_with_confirm_esc_cancels() {
    let mut s = with_confirm();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL)),
        None
    );
    assert_eq!(s.confirm, Some(ConfirmAction::DeleteExchange));
    // Esc cancels — the popup closes, no intent.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        None
    );
    assert_eq!(s.confirm, None);
}

#[test]
fn confirm_popup_ignores_other_keys() {
    let mut s = with_confirm();
    s.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL));
    // An arbitrary key doesn't close the popup and isn't typed into the input box.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
        None
    );
    assert_eq!(s.confirm, Some(ConfirmAction::Regenerate));
    assert!(s.input.is_empty());
}

#[test]
fn ctrl_q_breaks_through_confirm_popup_to_quit() {
    let mut s = with_confirm();
    s.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL));
    assert_eq!(s.confirm, Some(ConfirmAction::Regenerate));
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
        Some(ChatIntent::Quit)
    );
    assert_eq!(s.confirm, None);
}

/// The chat's rows are arithmetic (spec §11.1.1): whatever the banner, the
/// draft and the status bar ask for, the four areas tile the window top to
/// bottom with no row in two of them — and from the chat's minimum window up
/// each part has the rows it needs, the input box being the one cut back.
#[test]
fn the_chats_areas_tile_the_window_and_the_input_gives_way() {
    use super::render::{CHAT_MIN_SIZE, chat_areas};
    for height in 0..=40u16 {
        let chrome = ChatChrome::at(height);
        let (feed_min, input_min) = (
            if chrome.feed_border { 3 } else { 1 },
            if chrome.input_border { 3 } else { 1 },
        );
        for banner in [0u16, 1] {
            for status in 0..=chrome.status_rows {
                for wanted in input_min..=12u16 {
                    let at =
                        format!("{height} rows, banner {banner}, status {status}, input {wanted}");
                    let window = Rect::new(0, 0, 57, height);
                    let [feed, b, input, s] = chat_areas(window, chrome, banner, wanted, status);
                    // Top to bottom, edge to edge, nothing shared.
                    assert_eq!(feed.y, 0, "{at}");
                    assert_eq!(feed.bottom(), b.y, "{at}");
                    assert_eq!(b.bottom(), input.y, "{at}");
                    assert_eq!(input.bottom(), s.y, "{at}");
                    assert_eq!(s.bottom(), height, "{at}");
                    for part in [feed, b, input, s] {
                        assert_eq!((part.x, part.width), (0, 57), "{at}");
                    }
                    if height < CHAT_MIN_SIZE.height {
                        continue;
                    }
                    assert_eq!((b.height, s.height), (banner, status), "{at}");
                    assert!(feed.height >= feed_min, "{at}: the feed keeps its rows");
                    assert!(
                        input.height >= input_min,
                        "{at}: the box keeps a row of text"
                    );
                    assert!(input.height <= wanted, "{at}");
                    // The box is cut back only as far as the feed's minimum
                    // requires — a draft gets every row that is really free.
                    let free = height - feed_min - banner - status;
                    assert_eq!(input.height, wanted.min(free), "{at}");
                }
            }
        }
    }
}

/// The ladder of spec §11.1.1: what the chat keeps at each height, and the
/// four rows of the conversation it buys — a one-row draft, no banner, a
/// status bar that fits its row.
#[test]
fn the_chat_sheds_its_chrome_one_piece_at_a_time() {
    use super::render::{chat_areas, input_height};
    // (rows, status rows allowed, input bordered, feed bordered, rows of the
    // conversation on screen)
    let ladder = [
        (40, 2, true, true, 33),
        (11, 2, true, true, 4),
        (10, 1, true, true, 4),
        (9, 1, false, true, 5),
        (8, 1, false, true, 4),
        (7, 1, false, false, 5),
        (6, 1, false, false, 4),
        (5, 0, false, false, 4),
        (4, 0, false, false, 3),
        (3, 0, false, false, 2),
    ];
    for (rows, status, input_border, feed_border, conversation) in ladder {
        let chrome = ChatChrome::at(rows);
        assert_eq!(
            (chrome.status_rows, chrome.input_border, chrome.feed_border),
            (status, input_border, feed_border),
            "{rows} rows"
        );
        let input_h = input_height(1, 6, rows, chrome.input_border);
        let [feed, _, input, bar] =
            chat_areas(Rect::new(0, 0, 57, rows), chrome, 0, input_h, status);
        let inside = feed.height - if feed_border { 2 } else { 0 };
        assert_eq!(inside, conversation, "{rows} rows: the conversation's rows");
        assert_eq!(
            input.height,
            if input_border { 3 } else { 1 },
            "{rows} rows"
        );
        assert_eq!(bar.height, status, "{rows} rows");
    }
    // Eleven rows and up is the layout as it always was: seven rows of
    // chrome, and the conversation gets every row past them.
    for rows in 11..=40u16 {
        assert_eq!(ChatChrome::at(rows), ChatChrome::at(11), "{rows} rows");
    }
}

/// A popup raises the window the chat needs (spec §11.1.1): a list to its key
/// legend, a question to the rows it wraps into at the window's width.
#[test]
fn an_open_popup_raises_the_chats_minimum_window() {
    use crate::shared::ui::MinSize;
    let area = Rect::new(0, 0, 20, 9);
    let mut s = with_confirm();
    assert_eq!(s.min_size(area), MinSize::new(20, 3), "the chat alone");

    // A question with a long name in it wraps past the chat's three rows.
    s.confirm = Some(ConfirmAction::DeleteProfile {
        id: Uuid::new_v4(),
        name: "a profile with a name as long as a sentence, and then some".into(),
        chats: 12,
    });
    let need = s.min_size(area);
    assert_eq!(need.width, 20);
    assert!(need.height > 9, "{need:?}");
    // In a wider window the same question is shorter, and still taller than
    // the chat's own three rows: the question is the floor.
    let wide = s.min_size(Rect::new(0, 0, 80, 24));
    assert!(
        wide.width == 20 && wide.height > 3 && wide.height < need.height,
        "{wide:?}"
    );
    s.confirm = None;

    // A picker needs its key legend whole: wider than the chat's 20 columns.
    s.emoji = Some(EmojiPickerState::new());
    let need = s.min_size(area);
    assert!(need.width >= 46 && need.height > 3, "{need:?}");
}

#[test]
fn ctrl_r_and_e_emit_directly_without_confirm() {
    // By default (with no settings snapshot) confirmation is off.
    let mut s = ChatScreen::new();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::CONTROL)),
        Some(ChatIntent::RegenerateLast)
    );
    assert_eq!(s.confirm, None);
}

// ---------- the dangerous-tool confirmation popup (spec §9.8) ----------

/// The ids the loop parked the call under. They must come back untouched — a
/// reply landing on the wrong turn or the wrong call is what the orchestrator
/// drops on the other side.
const TOOL_CALL_ID: &str = "call-7";

/// A screen with the dangerous-tool popup open, as [`ChatScreen::request_tool_confirm`]
/// opens it. Deliberately **not** generating: the tests below pin the popup's own
/// logic, while `tool_confirm_is_answerable_while_generating` pins the routing
/// order that makes it usable at all.
fn with_tool_confirm() -> (ChatScreen, Uuid) {
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.request_tool_confirm(
        id,
        TOOL_CALL_ID.into(),
        "python_exec".into(),
        r#"{"code":"print(1)"}"#.into(),
        None,
    );
    (s, id)
}

/// The intent the popup must emit for `decision`, carrying the ids back.
fn confirmed(id: Uuid, decision: ToolDecision) -> Option<ChatIntent> {
    Some(ChatIntent::ConfirmTool {
        generation_id: id,
        call_id: TOOL_CALL_ID.into(),
        decision,
    })
}

#[test]
fn tool_confirm_enter_allows_the_call_and_closes_the_popup() {
    let (mut s, id) = with_tool_confirm();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        confirmed(id, ToolDecision::Allow)
    );
    assert_eq!(s.tool_confirm, None);
}

#[test]
fn tool_confirm_a_allows_the_tool_for_the_rest_of_the_turn() {
    let (mut s, id) = with_tool_confirm();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE)),
        confirmed(id, ToolDecision::AllowForTurn)
    );
    assert_eq!(s.tool_confirm, None);
}

/// Layout-independent, like every other letter shortcut: physical A is `ф` on a
/// Russian layout (see shared::keys).
#[test]
fn tool_confirm_a_works_under_a_cyrillic_layout() {
    let (mut s, id) = with_tool_confirm();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('ф'), KeyModifiers::NONE)),
        confirmed(id, ToolDecision::AllowForTurn),
        "ф (physical A) — allow for the turn"
    );
}

/// Declining is **not** cancelling the turn: the loop carries on with the
/// refusal, and a second `Esc` — now that the popup is gone — cancels as it
/// always did.
#[test]
fn tool_confirm_esc_declines_without_cancelling_the_turn() {
    let (mut s, id) = with_tool_confirm();
    s.begin_generation(id, None);
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        confirmed(id, ToolDecision::Deny)
    );
    assert_eq!(s.tool_confirm, None);
    // Only now does Esc mean "cancel".
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Some(ChatIntent::Cancel)
    );
}

#[test]
fn tool_confirm_ignores_other_keys_and_stays_open() {
    let (mut s, _) = with_tool_confirm();
    for key in [
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
    ] {
        assert_eq!(s.handle_key(key), None, "{key:?} must be ignored");
        assert!(s.tool_confirm.is_some(), "the popup stays open");
    }
    assert!(s.input.is_empty(), "and nothing is typed into the message");
}

#[test]
fn ctrl_q_and_f10_break_through_the_tool_confirm_popup() {
    let (mut s, _) = with_tool_confirm();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
        Some(ChatIntent::Quit)
    );
    assert_eq!(s.tool_confirm, None);

    let (mut s, _) = with_tool_confirm();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE)),
        Some(ChatIntent::Quit)
    );
    assert_eq!(s.tool_confirm, None);
}

/// The point of the feature: the popup is open **during** the turn — the loop is
/// parked on it. Without the routing order in `handle_key` (the popup checked
/// before the generation gate) `Enter` would be swallowed and `Esc` would cancel
/// the turn instead of answering.
#[test]
fn tool_confirm_is_answerable_while_generating() {
    let (mut s, id) = with_tool_confirm();
    s.begin_generation(id, None);
    assert!(s.generating);
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        confirmed(id, ToolDecision::Allow)
    );
    assert!(s.generating, "answering doesn't end the turn");
}

/// The call is formatted through `features::tools::present` — the same
/// formatting the feed uses afterwards (fork F7) — so the user decides on
/// readable code, not on a JSON blob.
#[test]
fn tool_confirm_popup_shows_the_call_as_code_with_the_three_options() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.request_tool_confirm(
        id,
        TOOL_CALL_ID.into(),
        "python_exec".into(),
        r#"{"code": "print(1)\nprint(2)"}"#.into(),
        None,
    );
    let mut term = Terminal::new(TestBackend::new(90, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    // Rows joined by hand rather than `format!("{:?}", buffer)`: the buffer's
    // Debug prints rows inside quotes **without escaping** the ones in the
    // content, so a `"` assertion against it can never match — and the "no raw
    // JSON" check below is exactly such an assertion.
    let buf = term.backend().buffer();
    let mut text = String::new();
    for y in buf.area.top()..buf.area.bottom() {
        for x in buf.area.left()..buf.area.right() {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }

    assert!(text.contains("python_exec"), "the tool name: {text}");
    // The code arrives as lines — each statement on a row of its own, and no
    // trace of the JSON it was extracted from.
    assert!(text.contains("print(1)"), "{text}");
    assert!(text.contains("print(2)"), "{text}");
    assert!(
        !text
            .lines()
            .any(|l| l.contains("print(1)") && l.contains("print(2)")),
        "the two statements belong on separate lines: {text}"
    );
    assert!(
        !text.contains("\"code\""),
        "the raw JSON must not be shown: {text}"
    );
    // The footer spells out all three answers.
    for option in [
        "Enter — выполнить",
        "A — разрешить до конца хода",
        "Esc — отклонить",
    ] {
        assert!(text.contains(option), "missing the \"{option}\" option");
    }
}

/// The popup states what a `python_exec` call would hand the sandbox, and whether that
/// sandbox has the network (docs/history/sandbox-file-exchange.md §12 T6). The compact view of the
/// arguments drops arrays outright — which this test also pins — so `files`, the argument
/// that decides what leaves the chat, would otherwise not be shown at all.
#[test]
fn the_confirm_popup_names_the_files_going_in_and_the_network() {
    use crate::features::chat_inputs::{ConfirmFile, ConfirmInputs};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.request_tool_confirm(
        id,
        TOOL_CALL_ID.into(),
        "python_exec".into(),
        // `r##"…"##`: the handle `"#9"` carries the sequence that would close a
        // single-hash raw string early.
        r##"{"code": "print(1)", "files": ["sales.xlsx", "#9"]}"##.into(),
        Some(ConfirmInputs {
            files: vec![
                ConfirmFile {
                    handle: "sales.xlsx".into(),
                    resolved: Some(("sales.xlsx".into(), 18_432)),
                },
                ConfirmFile {
                    handle: "#9".into(),
                    resolved: None,
                },
            ],
            net: false,
            over_cap: None,
        }),
    );
    let mut term = Terminal::new(TestBackend::new(90, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer();
    let mut text = String::new();
    for y in buf.area.top()..buf.area.bottom() {
        for x in buf.area.left()..buf.area.right() {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }

    // The file that is going in, with the size the copy will cost.
    assert!(text.contains("sales.xlsx"), "{text}");
    assert!(text.contains("18.0 KB"), "{text}");
    // A handle that reaches nothing is named as such, not shown as a file.
    assert!(text.contains("#9"), "{text}");
    // The other half of the decision.
    assert!(text.contains("сеть"), "{text}");
    // The premise: the argument itself never reaches the popup's own rendering.
    assert!(
        !text.contains("\"files\""),
        "the compact view shows no arrays: {text}"
    );
}

/// A call over the per-call cap is refused before it runs (§12 T8), and the popup says so
/// before the user is asked to consent — above the files, which a long list pushes down.
#[test]
fn the_confirm_popup_says_a_call_over_the_files_cap_will_be_refused() {
    use crate::features::chat_inputs::{ConfirmFile, ConfirmInputs, MAX_INPUT_FILES};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    let count = MAX_INPUT_FILES + 1;
    s.request_tool_confirm(
        id,
        TOOL_CALL_ID.into(),
        "python_exec".into(),
        r#"{"code": "print(1)", "files": []}"#.into(),
        Some(ConfirmInputs {
            files: (1..=count)
                .map(|n| ConfirmFile {
                    handle: format!("#{n}"),
                    resolved: Some((format!("export-{n:02}.csv"), 18_432)),
                })
                .collect(),
            net: false,
            over_cap: Some((count, 18_432 * count as u64)),
        }),
    );
    let mut term = Terminal::new(TestBackend::new(90, 30)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer();
    let rows: Vec<String> = (buf.area.top()..buf.area.bottom())
        .map(|y| {
            (buf.area.left()..buf.area.right())
                .map(|x| buf[(x, y)].symbol())
                .collect()
        })
        .collect();
    let text = rows.join("\n");

    let warned = rows.iter().position(|row| row.contains("сверх лимита"));
    let listed = rows.iter().position(|row| row.contains("export-01.csv"));
    assert!(warned.is_some(), "the cap is not stated: {text}");
    assert!(text.contains("отклонён"), "{text}");
    assert!(
        warned < listed,
        "the cap has to be said before the files: {text}"
    );
}

/// The popup exists so the user reads the code before consenting to it — so the code has
/// to be **on screen**. It is rendered with `Wrap`, and sizing it by the lines it holds
/// rather than the rows they take clipped the bottom one the moment any line wrapped. The
/// `files` line does that at two named files, which is the popup's own subject.
#[test]
fn the_confirm_popup_shows_the_code_when_the_files_line_wraps() {
    use crate::features::chat_inputs::{ConfirmFile, ConfirmInputs};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    // Long enough that the line cannot fit the popup's 70 columns — three files with sizes
    // is an ordinary call, not a contrived one.
    let files = [
        "quarterly-report-2026.xlsx",
        "customers-export.csv",
        "notes.md",
    ];
    s.request_tool_confirm(
        id,
        TOOL_CALL_ID.into(),
        "python_exec".into(),
        r#"{"code": "print(MARKER)", "files": ["a", "b", "c"]}"#.into(),
        Some(ConfirmInputs {
            files: files
                .iter()
                .map(|name| ConfirmFile {
                    handle: (*name).into(),
                    resolved: Some(((*name).into(), 18_432)),
                })
                .collect(),
            net: false,
            over_cap: None,
        }),
    );
    let mut term = Terminal::new(TestBackend::new(90, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer();
    let mut text = String::new();
    for y in buf.area.top()..buf.area.bottom() {
        for x in buf.area.left()..buf.area.right() {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }

    // The premise: the files line really is longer than the popup is wide, so it wraps and
    // the two counts disagree. Without it the test would pass on a popup that never wrapped.
    assert!(
        files.iter().all(|f| text.contains(f)),
        "the files going in are the subject of the popup: {text}"
    );
    assert!(
        text.contains("print(MARKER)"),
        "the code being approved was clipped off the bottom: {text}"
    );
}

#[test]
fn esc_opens_chat_list_else_cancels_generation() {
    let mut s = ChatScreen::new();
    // With no generation running, Esc asks to open the chat-list screen (`app` creates it).
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Some(ChatIntent::OpenChatList)
    );
    // During generation, Esc first cancels it.
    s.begin_generation(gen_id(), None);
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Some(ChatIntent::Cancel)
    );
}

#[test]
fn ctrl_q_and_f10_quit_from_chat() {
    let mut s = ChatScreen::new();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
        Some(ChatIntent::Quit)
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE)),
        Some(ChatIntent::Quit)
    );
    // Ctrl+C with no selection — a no-op (freed up for copying, not quitting).
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        None
    );
}

#[test]
fn ctrl_c_copies_selection_ctrl_x_cuts() {
    let mut s = ChatScreen::new();
    s.input.set_text("hello world");
    s.input
        .on_key(KeyEvent::new(KeyCode::Home, KeyModifiers::CONTROL)); // cursor to the start
    for _ in 0..5 {
        s.input
            .on_key(KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT)); // select "hello"
    }
    // Ctrl+C → an intent to write the selection to the clipboard; the selection
    // stays, as in a GUI field (research F2), and the text is intact.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        Some(ChatIntent::CopyToClipboard("hello".into()))
    );
    assert_eq!(s.input.selected_text().as_deref(), Some("hello"));
    assert_eq!(s.input.text(), "hello world");
    // Grow it by the next 5 characters (" worl") and cut — the text shrinks.
    for _ in 0..5 {
        s.input
            .on_key(KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT));
    }
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL)),
        Some(ChatIntent::CopyToClipboard("hello worl".into()))
    );
    assert_eq!(s.input.text(), "d");
}

/// `?` is a character, not a hotkey — on an empty box as much as on a full
/// one. It opened the help while it was the chat's alias for `F1`, which made
/// it a key that worked on one screen out of six, and on an empty box at that;
/// the help is `F1` (routed above every screen) or `/help` (spec §11.7).
#[test]
fn question_mark_is_typed_never_a_help_key() {
    let mut s = ChatScreen::new();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE)),
        None
    );
    assert_eq!(s.input.text(), "?");
    type_str(&mut s, "abc");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE)),
        None
    );
    assert_eq!(s.input.text(), "?abc?");
}

#[test]
fn settings_event_updates_theme_palette() {
    use crate::shared::config::Theme;
    let mut s = ChatScreen::new();
    assert_eq!(s.palette, Palette::for_theme(Theme::Auto));
    let mut cfg = AppConfig::default();
    cfg.interface.theme = Theme::Dark;
    s.set_settings(cfg, vec![], Vec::new(), Default::default(), Vec::new());
    assert_eq!(s.palette, Palette::for_theme(Theme::Dark));
}

#[test]
fn ctrl_p_opens_settings_only_with_snapshot() {
    let mut s = ChatScreen::new();
    // Without a settings snapshot — Ctrl+P does nothing.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
        None
    );
    s.set_settings(
        AppConfig::default(),
        vec![Profile::new("P", "sys")],
        Vec::new(),
        Default::default(),
        Vec::new(),
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
        Some(ChatIntent::OpenSettings)
    );
}

#[test]
fn ctrl_shortcuts_work_under_cyrillic_layout() {
    // Under a Cyrillic layout physical keys report Cyrillic characters: Ctrl+з (physical P),
    // Ctrl+й (physical Q) — the shortcuts must still fire.
    let mut s = ChatScreen::new();
    s.set_settings(
        AppConfig::default(),
        vec![Profile::new("P", "sys")],
        Vec::new(),
        Default::default(),
        Vec::new(),
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('з'), KeyModifiers::CONTROL)),
        Some(ChatIntent::OpenSettings),
        "Ctrl+з (physical P) opens settings"
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('й'), KeyModifiers::CONTROL)),
        Some(ChatIntent::Quit),
        "Ctrl+й (physical Q) — quit"
    );
}

#[test]
fn rename_chat_updates_title_bar_of_active_chat() {
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.activate_chat(
        id,
        "Старое".into(),
        &[],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.rename_chat(id, "Новое".into());
    assert_eq!(s.title, "Новое");
    // A foreign chat doesn't touch the active chat's header.
    s.rename_chat(gen_id(), "Постороннее".into());
    assert_eq!(s.title, "Новое");
}

#[test]
fn f5_copies_active_chat_in_main_window() {
    let mut s = ChatScreen::new();
    // With no active chat, F5 — a no-op.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)),
        None
    );
    let id = gen_id();
    s.activate_chat(
        id,
        "Чат".into(),
        &[],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)),
        Some(ChatIntent::CopyChat {
            id,
            range: CopyRange::All
        })
    );
}

#[test]
fn late_list_op_results_fall_to_feed() {
    // When the list screen is closed, late results of list operations (copy/
    // auto-title) `app` puts into the feed as a note via push_note/push_error.
    let mut s = ChatScreen::new();
    s.push_note("Переписка скопирована в буфер обмена");
    s.push_error("не удалось");
    assert_eq!(
        s.feed.iter().filter(|m| m.role == FeedRole::Note).count(),
        2
    );
}

fn wheel(kind: MouseEventKind) -> MouseEvent {
    MouseEvent {
        kind,
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    }
}

fn mouse_at(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn mouse_click_and_drag_in_input_build_selection() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::MouseButton;
    let mut s = ChatScreen::new();
    type_str(&mut s, "hello world");
    // Render so the input box remembers its area (last_area).
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let area = s
        .input
        .last_area_for_test()
        .expect("the field has been rendered");
    // A click at the start of the field — the cursor goes there, no selection yet.
    s.handle_mouse(mouse_at(
        MouseEventKind::Down(MouseButton::Left),
        area.x,
        area.y,
    ));
    assert_eq!(s.input.cursor(), (0, 0));
    assert!(!s.input.has_selection());
    // Dragging right by 5 columns grows the "hello" selection.
    s.handle_mouse(mouse_at(
        MouseEventKind::Drag(MouseButton::Left),
        area.x + 5,
        area.y,
    ));
    assert!(s.input.has_selection());
    assert_eq!(s.input.selected_text().as_deref(), Some("hello"));
}

#[test]
fn mouse_click_outside_input_does_not_move_cursor() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::MouseButton;
    let mut s = ChatScreen::new();
    type_str(&mut s, "hello");
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    // A click into the feed (top of the screen, outside the input box) — the field's cursor doesn't move.
    s.handle_mouse(mouse_at(MouseEventKind::Down(MouseButton::Left), 0, 0));
    assert_eq!(s.input.cursor(), (0, 5)); // the cursor stayed at the end of the text
    assert!(!s.input.has_selection());
}

#[test]
fn mouse_wheel_up_scrolls_feed_and_disables_follow() {
    let mut s = ChatScreen::new();
    assert!(s.feed_view.is_following());
    s.handle_mouse(wheel(MouseEventKind::ScrollUp));
    assert!(
        !s.feed_view.is_following(),
        "scrolling up disables tail-following"
    );
}

/// A click on a tool card's pill folds that card alone and reports the view,
/// the flip in it, for the orchestrator to store
/// (docs/research/block-fold-and-partial-copy.md §3.4); a double click is two
/// toggles and selects nothing; a drag from the pill selects and folds
/// nothing; `Ctrl+O` after it brings every card to one state.
#[test]
fn a_click_on_a_pill_folds_that_block_and_reports_the_view() {
    use crate::entities::chat::FoldKey;
    use crate::entities::message::ToolCallRecord;
    use ratatui::crossterm::event::MouseButton;
    use std::time::Duration;
    let mut answer = Message::assistant("готово");
    answer.tool_calls = vec![ToolCallRecord {
        id: "c1".into(),
        name: "web_search".into(),
        arguments: serde_json::json!({"query": "x"}),
        result: Some("found it".into()),
        thought_signature: None,
        images: 0,
        subagent: None,
    }];
    let key = FoldKey::Tool {
        message: answer.id,
        call: 0,
    };
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[Message::user("вопрос"), answer],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(70, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let (c, r) = screen_cell(&term, "▸ детали");
    let left = MouseButton::Left;
    let t0 = Instant::now();
    let ms = Duration::from_millis;
    let click_at = |s: &mut ChatScreen, at: Instant| {
        s.handle_mouse_at(mouse_at(MouseEventKind::Down(left), c, r), at);
        s.handle_mouse_at(mouse_at(MouseEventKind::Up(left), c, r), at)
    };
    let Some(ChatIntent::SetFeedView(view)) = click_at(&mut s, t0) else {
        panic!("a click on the pill reports the view");
    };
    assert_eq!(view.flipped, std::collections::BTreeSet::from([key]));
    term.draw(|f| s.render(f)).unwrap();
    assert!(screen_cell(&term, "found it").1 > r, "the card opened");
    // The second click of a double click folds it back, and takes no word.
    // The expanded header drops its argument summary, so the pill moves left
    // on its row — the clicked cell is still on it.
    let (c2, r2) = screen_cell(&term, "▾ детали");
    assert_eq!(r2, r, "the pill stayed on the row it was clicked on");
    assert!(
        (c2..c2 + 8).contains(&c),
        "the clicked cell is on the open pill"
    );
    let Some(ChatIntent::SetFeedView(view)) = click_at(&mut s, t0 + ms(150)) else {
        panic!("the second click toggles too");
    };
    assert!(view.flipped.is_empty());
    assert!(
        !s.feed_view.has_selection(),
        "a double click on a pill selects nothing"
    );
    // A drag from the pill selects; its release is no click.
    term.draw(|f| s.render(f)).unwrap();
    drag(&mut s, (c, r), (c + 4, r));
    assert!(s.feed_view.has_selection());
    assert!(
        s.feed_view.view().flipped.is_empty(),
        "the drag folded nothing"
    );
    // `Ctrl+O` after a click: every card to one state, the flip forgotten.
    term.draw(|f| s.render(f)).unwrap();
    click_at(&mut s, t0 + ms(5000));
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL)),
        Some(ChatIntent::SetFeedView(FeedView {
            tools: true,
            ..FeedView::default()
        }))
    );
}

/// A stored assistant message with thoughts and `calls` web searches — what a
/// turn lands in the chat.
fn landed_answer(calls: usize) -> Message {
    use crate::entities::message::ToolCallRecord;
    let mut answer = Message::assistant("готово");
    answer.thoughts = Some("думаю".into());
    answer.tool_calls = (0..calls)
        .map(|i| ToolCallRecord {
            id: format!("c{i}"),
            name: format!("web_search_{i}"),
            arguments: serde_json::json!({"query": "x"}),
            result: Some("found it".into()),
            thought_signature: None,
            images: 0,
            subagent: None,
        })
        .collect();
    answer
}

/// A screen that streamed a turn — a question, thoughts, one tool call, the
/// reply — and ended it, as a reply written in this session leaves the feed.
fn streamed_turn(chat: Uuid) -> ChatScreen {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    s.activate_chat(
        chat,
        "Чат".into(),
        &[],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.push_user_message("вопрос".into());
    let turn = gen_id();
    s.begin_generation(turn, None);
    s.push_thoughts(turn, "думаю");
    s.push_tool_call(
        turn,
        "c0".into(),
        "web_search_0".into(),
        "{\"query\":\"x\"}".into(),
        "found it".into(),
        0,
    );
    s.push_chunk(turn, "готово");
    s.finish_generation(turn, FinishReason::Stop, false);
    s
}

/// The owner's report (2026-11-16): a reply written in this session did not
/// fold by a click — the feed streams a turn without the stored messages'
/// ids, and nothing gave them to it before the chat was opened again. Now the
/// landed rows (`TurnLanded`) give its bubble the ids and its cards their keys
/// (docs/research/block-fold-and-partial-copy.md §3.2); a landing in another
/// chat changes nothing here.
#[test]
fn a_reply_written_here_folds_once_it_lands() {
    use crate::entities::chat::FoldKey;
    let chat = gen_id();
    let mut s = streamed_turn(chat);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(70, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let (c, r) = screen_cell(&term, "▸ детали");
    assert_eq!(click(&mut s, c, r), None, "the premise: not landed, no key");

    let answer = landed_answer(1);
    s.key_landed_turn(gen_id(), std::slice::from_ref(&answer));
    term.draw(|f| s.render(f)).unwrap();
    assert_eq!(click(&mut s, c, r), None, "another chat's landing");

    s.key_landed_turn(chat, std::slice::from_ref(&answer));
    term.draw(|f| s.render(f)).unwrap();
    let (c, r) = screen_cell(&term, "▸ детали");
    let Some(ChatIntent::SetFeedView(view)) = click(&mut s, c, r) else {
        panic!("the landed card folds by its pill");
    };
    let card = FoldKey::Tool {
        message: answer.id,
        call: 0,
    };
    assert_eq!(view.flipped, std::collections::BTreeSet::from([card]));
    term.draw(|f| s.render(f)).unwrap();
    let (c, r) = screen_cell(&term, "▸ мысли");
    let Some(ChatIntent::SetFeedView(view)) = click(&mut s, c, r) else {
        panic!("and so do its thoughts");
    };
    assert!(view.flipped.contains(&FoldKey::Thoughts(answer.id)));
    assert!(s.feed_texts().contains(&"вопрос"), "the question is kept");
}

/// A bubble whose cards do not match the landed ones in number takes the
/// stored bubble whole — what opening the chat again would draw.
#[test]
fn a_landed_bubble_that_disagrees_is_drawn_as_stored() {
    let chat = gen_id();
    let mut s = streamed_turn(chat);
    s.key_landed_turn(chat, &[landed_answer(2)]);
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(70, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    screen_cell(&term, "web_search_1");
}

#[test]
fn ctrl_t_and_ctrl_o_report_the_new_collapse_state() {
    // Both toggles are independent and both report the whole view back, so the
    // orchestrator can store it on the chat (spec §11.3, docs/history/feed-collapse.md).
    let mut s = ChatScreen::new();
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL)),
        Some(ChatIntent::SetFeedView(FeedView {
            thoughts: true,
            tools: false,
            ..FeedView::default()
        }))
    );
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL)),
        Some(ChatIntent::SetFeedView(FeedView {
            thoughts: true,
            tools: true,
            ..FeedView::default()
        }))
    );
    // ...and back, one at a time.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL)),
        Some(ChatIntent::SetFeedView(FeedView {
            thoughts: false,
            tools: true,
            ..FeedView::default()
        }))
    );
    // Layout-independent: Ctrl+щ is the physical O.
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('щ'), KeyModifiers::CONTROL)),
        Some(ChatIntent::SetFeedView(FeedView::default()))
    );
}

#[test]
fn activating_a_chat_applies_its_stored_collapse_state() {
    // The state belongs to the chat, so switching to one that had things
    // expanded shows them expanded — without a keypress.
    let mut s = ChatScreen::new();
    let expanded = FeedView {
        thoughts: true,
        tools: true,
        ..FeedView::default()
    };
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[],
        "",
        expanded.clone(),
        FeedLanding::Tail,
        None,
    );
    assert_eq!(s.feed_view.view(), expanded);
    // ...and switching to a chat that never expanded anything collapses again.
    s.activate_chat(
        gen_id(),
        "Другой".into(),
        &[],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert_eq!(s.feed_view.view(), FeedView::default());
}

/// The mouse is the setting's (`interface.mouse`, through the legacy
/// terminal mode's veto): the chat holds it under `app` once a snapshot says
/// so, and nowhere else. `Ctrl+W`, the session's switch until the mouse became
/// a setting (docs/research/mouse-always-captured.md §5.7), touches nothing.
#[test]
fn the_mouse_follows_the_setting_and_ctrl_w_is_gone() {
    use crate::shared::config::{AppConfig, MouseMode};
    let mut s = ChatScreen::new();
    assert!(
        !s.mouse_capture(),
        "nothing is captured before the settings arrive"
    );
    let snapshot = |s: &mut ChatScreen, mouse, terminal_compat| {
        let mut config = AppConfig::default();
        config.interface.mouse = mouse;
        config.interface.terminal_compat = terminal_compat;
        s.set_settings(config, vec![], vec![], Default::default(), vec![]);
    };
    s.set_settings(
        AppConfig::default(),
        vec![],
        vec![],
        Default::default(),
        vec![],
    );
    assert!(s.mouse_capture(), "the default: the chat holds the mouse");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL)),
        None
    );
    assert!(s.mouse_capture(), "Ctrl+W switches nothing");
    snapshot(&mut s, MouseMode::App, true);
    assert!(
        !s.mouse_capture(),
        "the legacy terminal mode vetoes capture"
    );
    snapshot(&mut s, MouseMode::App, false);
    assert!(s.mouse_capture(), "the veto lifted: the setting again");
    snapshot(&mut s, MouseMode::Terminal, false);
    assert!(!s.mouse_capture(), "terminal: no capture");
}

/// A copy's selection stays selected (research F2): `Ctrl+C` hands out the
/// text and leaves the anchor where it was; `Ctrl+X` still removes what it cut.
#[test]
fn ctrl_c_keeps_the_fields_selection() {
    let mut s = ChatScreen::new();
    s.input.insert_str("hello world");
    s.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL));
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert_eq!(
        s.handle_key(ctrl_c),
        Some(ChatIntent::CopyToClipboard("hello world".into()))
    );
    assert_eq!(s.input.selected_text().as_deref(), Some("hello world"));
    // Copied twice — the same text twice: nothing about the field changed.
    assert_eq!(
        s.handle_key(ctrl_c),
        Some(ChatIntent::CopyToClipboard("hello world".into()))
    );
    // A move of the cursor ends it, as in any field.
    s.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    assert!(!s.input.has_selection());
    assert_eq!(s.handle_key(ctrl_c), None);
    // And the cut still cuts.
    s.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL));
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL)),
        Some(ChatIntent::CopyToClipboard("hello world".into()))
    );
    assert_eq!(s.input.text(), "");
}

/// A copy's outcome stays on the status bar for `COPY_CHIP_FOR` and goes on
/// the first tick past it — a frame then, none before; a newer outcome
/// replaces the one showing, its own clock with it.
#[test]
fn a_copys_outcome_leaves_the_status_bar_when_its_time_is_up() {
    use std::time::{Duration, Instant};
    let mut s = ChatScreen::new();
    let t0 = Instant::now();
    assert_eq!(s.copy_outcome(), None);
    assert!(!s.expire_copy_chip(t0), "nothing showing, nothing to draw");
    s.show_copy_outcome_at("copied".into(), false, t0);
    assert_eq!(s.copy_outcome(), Some(("copied", false)));
    let later = t0 + Duration::from_secs(3);
    assert!(!s.expire_copy_chip(later));
    s.show_copy_outcome_at("not copied: no X11".into(), true, later);
    assert!(
        !s.expire_copy_chip(t0 + COPY_CHIP_FOR),
        "the newer one's clock"
    );
    assert_eq!(s.copy_outcome(), Some(("not copied: no X11", true)));
    assert!(s.expire_copy_chip(later + COPY_CHIP_FOR));
    assert_eq!(s.copy_outcome(), None);
    assert!(
        !s.expire_copy_chip(later + COPY_CHIP_FOR),
        "gone once, drawn once"
    );
    assert!(s.feed.is_empty(), "never a note in the feed");
}

/// A copy's outcome moves nothing above the status bar (2026-11-16): at every
/// width the feed and the input box stand where they stood without it. Where
/// the hints filled the bar's one row, the chip used to take a second one —
/// the input box up a row for four seconds — and now costs a hint instead.
#[test]
fn a_copys_outcome_moves_nothing_above_the_status_bar() {
    const H: u16 = 20;
    let mut s = ChatScreen::new();
    s.input.insert_str("draft");
    let copied = s.loc.t("ui.status.copy.copied").to_string();
    let mut shed = 0usize;
    for w in 40..=200u16 {
        s.copy_chip = None;
        let before = screen_rows(&mut s, w, H);
        s.show_copy_outcome(copied.clone(), false);
        let after = screen_rows(&mut s, w, H);
        // The bar is at most two rows; everything above them is the feed's
        // and the input box's, and a bar that grew would have moved it.
        let above = usize::from(H) - 2;
        assert_eq!(before[..above], after[..above], "w={w}");
        let prompt = |rows: &[String]| rows.iter().position(|r| r.contains("draft"));
        assert_eq!(prompt(&before), prompt(&after), "w={w}");
        let bar = |rows: &[String]| rows[above..].join("\n");
        if bar(&before).contains("Ctrl+N") && !bar(&after).contains("Ctrl+N") {
            shed += 1;
        }
    }
    assert!(
        shed > 0,
        "the sweep reaches widths where the chip costs a hint"
    );
}

#[test]
fn mouse_wheel_ignored_while_overlay_open() {
    let mut s = ChatScreen::new();
    // The emoji picker stands in for any chat-owned popup (the help dialog,
    // which this test used to open, is the runtime's overlay now).
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    assert!(s.emoji.is_some());
    s.handle_mouse(wheel(MouseEventKind::ScrollUp));
    assert!(
        s.feed_view.is_following(),
        "with a popup open, the wheel doesn't touch the feed"
    );
}

fn mk_checker() -> SpellChecker {
    let dict = spellbook::Dictionary::new("SET UTF-8\n", "2\nhello\nworld\n").unwrap();
    SpellChecker::new(vec![dict], std::collections::HashSet::new(), None)
}

fn type_str(s: &mut ChatScreen, text: &str) {
    for c in text.chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
}

#[test]
fn input_with_risky_glyph_requests_full_redraw() {
    // An edit LEFT of a VS16 emoji in the input box moves it onto a foreign symbol's spot:
    // the diff sends the trailing half, the backend prints it with no `MoveTo` and the row drifts
    // right (ratatui#2651, mechanics in `shared::ui`). So a field with such a glyph
    // is drawn with a full redraw; with plain text — it isn't.
    let mut s = ChatScreen::new();
    type_str(&mut s, "hello");
    assert!(!s.take_full_redraw(), "plain text needs no full redraw");

    type_str(&mut s, "\u{2764}\u{FE0F}");
    assert!(s.take_full_redraw(), "a field with ❤️ needs a full redraw");

    // And subsequent edits do too — the glyph is still in the field.
    type_str(&mut s, "x");
    assert!(
        s.take_full_redraw(),
        "an edit while the glyph is live — too"
    );

    // Clearing the field lifts the requirement.
    s.handle_key(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::CONTROL));
    s.take_full_redraw();
    type_str(&mut s, "plain");
    assert!(
        !s.take_full_redraw(),
        "after clearing, plain text needs no redraw"
    );
}

#[test]
fn ctrl_g_opens_suggestions_for_misspelled_word() {
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo"); // cursor at the end of the misspelled word
    s.handle_key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL));
    assert!(s.suggest.is_some());
    // the last item — "add to dictionary"
    let items = &s.suggest.as_ref().unwrap().items;
    assert_eq!(items.last(), Some(&SuggestItem::AddToDictionary));
}

#[test]
fn applying_suggestion_replaces_word() {
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo");
    s.open_suggestions();
    // the first item — the "hello" suggestion; Enter applies it
    assert_eq!(
        s.suggest.as_ref().unwrap().items.first(),
        Some(&SuggestItem::Replace("hello".into()))
    );
    s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(s.suggest.is_none());
    assert_eq!(s.input.text(), "hello");
}

#[test]
fn add_to_dictionary_clears_the_error() {
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo");
    s.open_suggestions();
    let last = s.suggest.as_ref().unwrap().items.len() - 1;
    // navigate to "add to dictionary" and apply it
    for _ in 0..last {
        s.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    }
    s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(s.suggest.is_none());
    // the word is now in the personal dictionary — no longer an error
    assert!(
        s.spell
            .as_ref()
            .unwrap()
            .misspelled_word_at("helo", 2)
            .is_none()
    );
}

#[test]
fn esc_closes_suggestions_without_quitting() {
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo");
    s.open_suggestions();
    assert!(s.suggest.is_some());
    let intent = s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(intent, None);
    assert!(s.suggest.is_none());
}

#[test]
fn render_with_suggestions_does_not_panic() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo");
    s.open_suggestions();
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
}

#[test]
fn suggest_popup_selection_matches_other_lists() {
    // Selection in the spellcheck popup — like in the chat list, settings, and the "self-
    // model" screen: a soft `keycap_bg` backdrop + a green `▌` rail, not a reversed line.
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Modifier;
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo");
    s.open_suggestions();
    let palette = s.palette;
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer();

    let rail = (0..buf.area.height)
        .flat_map(|y| (0..buf.area.width).map(move |x| (x, y)))
        .find(|&(x, y)| buf[(x, y)].symbol() == "▌")
        .expect("the popup's selected line must have a `▌` rail");
    let cell = &buf[rail];
    assert_eq!(cell.style().fg, Some(palette.success), "the rail is green");
    assert_eq!(
        cell.style().bg,
        Some(palette.keycap_bg),
        "the selection is a keycap_bg backdrop"
    );
    // The selected line must not be reversed (reverse video would swap fg↔bg per span).
    let (_, row) = rail;
    for x in 0..buf.area.width {
        assert!(
            !buf[(x, row)]
                .style()
                .add_modifier
                .contains(Modifier::REVERSED),
            "the selected line must not be reversed"
        );
    }
}

#[test]
fn ctrl_b_opens_emoji_picker_and_enter_inserts_at_cursor() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "ab");
    // cursor between 'a' and 'b'
    s.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    // Ctrl+B opens the popup (also under a Cyrillic layout: Ctrl+и → physical B).
    s.handle_key(KeyEvent::new(KeyCode::Char('и'), KeyModifiers::CONTROL));
    assert!(s.emoji.is_some());
    // Enter inserts the first emoji at the cursor and closes the popup.
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(intent, None);
    assert!(s.emoji.is_none());
    assert_eq!(s.input.text(), "a😀b");
}

#[test]
fn emoji_picker_remembers_last_selection() {
    let mut s = ChatScreen::new();
    // Open it, shift the selection, and insert.
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    s.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
    s.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
    s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(s.emoji.is_none());
    // Reopening restores the previous selection (index 2).
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    assert_eq!(s.emoji.as_ref().unwrap().selected(), 2);
}

#[test]
fn esc_closes_emoji_picker_without_quitting() {
    let mut s = ChatScreen::new();
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    assert!(s.emoji.is_some());
    let intent = s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(intent, None);
    assert!(s.emoji.is_none());
    assert!(s.input.is_empty(), "no emoji is inserted on cancel");
}

#[test]
fn risky_glyph_detector_covers_emoji_classes_but_not_plain_text() {
    use super::feed::is_risky_glyph;
    // Risk classes: VS16, ZWJ, skin tone, supplementary-plane pictographs, width-2 BMP emoji.
    for c in [
        '\u{FE0F}',
        '\u{200D}',
        '\u{1F3FD}',
        '😀',
        '🔥',
        '✅',
        '⭐',
        '✨',
    ] {
        assert!(is_risky_glyph(c), "{c:?} must be considered risky");
    }
    // Plain text, punctuation, typography, and CJK — not risky (otherwise a full redraw
    // would run for every chunk of Chinese/Japanese text for no benefit).
    for c in ['a', 'я', ' ', '·', '—', '→', '│', '█', '中', 'あ'] {
        assert!(!is_risky_glyph(c), "{c:?} must not be considered risky");
    }
}

#[test]
fn feed_content_change_requests_full_redraw_only_with_risky_glyphs() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    // Artifacts on legacy terminals appeared on a content CHANGE (streaming,
    // a note added), and only scrolling used to "fix" them — it was the sole
    // trigger for a full redraw. Now a feed change is a trigger too.
    let draw = |s: &mut ChatScreen, term: &mut Terminal<TestBackend>| {
        term.draw(|f| s.render(f)).unwrap();
    };

    // Plain text: streaming doesn't require a full redraw.
    let mut plain = ChatScreen::new();
    let mut term = Terminal::new(TestBackend::new(60, 16)).unwrap();
    let id = gen_id();
    plain.begin_generation(id, None);
    plain.push_chunk(id, "обычный текст");
    draw(&mut plain, &mut term);
    assert!(
        !plain.take_full_redraw(),
        "with plain text a feed change needs no redraw"
    );

    // Emoji in the feed: streaming requires it.
    let mut emoji = ChatScreen::new();
    let id = gen_id();
    emoji.begin_generation(id, None);
    emoji.push_chunk(id, "смотри: 😀");
    assert!(
        emoji.take_full_redraw(),
        "a feed change with emoji requests a redraw — BEFORE rendering, so the artifact doesn't flash even for one frame"
    );
    assert!(!emoji.take_full_redraw(), "the flag is taken exactly once");

    // Redrawing again with no changes — the request isn't reissued (otherwise the loop
    // would redraw the whole screen forever).
    draw(&mut emoji, &mut term);
    assert!(
        !emoji.take_full_redraw(),
        "with no content change a redraw isn't needed"
    );

    // A note added to the feed (F5 "Conversation copied...") is also a content change.
    emoji.push_note("Переписка скопирована в буфер обмена");
    draw(&mut emoji, &mut term);
    assert!(emoji.take_full_redraw(), "an added note requests a redraw");
}

#[test]
fn every_feed_mutator_marks_content_change() {
    // A gate for the "mutators set the flag" approach: a forgotten `mark_feed_changed` call
    // would bring back a flashing artifact on legacy terminals. The feed contains an
    // emoji from the very start, so ANY change must request a full redraw.
    let mut s = ChatScreen::new();
    let id = gen_id();

    s.activate_chat(
        id,
        "Чат".into(),
        &[Message::assistant("привет 😀")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(s.take_full_redraw(), "activate_chat");

    s.push_user_message("вопрос".into());
    assert!(s.take_full_redraw(), "push_user_message");

    s.begin_generation(id, None);
    assert!(s.take_full_redraw(), "begin_generation");

    s.push_chunk(id, "ответ");
    assert!(s.take_full_redraw(), "push_chunk");

    s.push_thoughts(id, "мысль");
    assert!(s.take_full_redraw(), "push_thoughts");

    s.push_tool_call(
        id,
        "c1".into(),
        "web_search".into(),
        "{}".into(),
        "ок".into(),
        0,
    );
    assert!(s.take_full_redraw(), "push_tool_call");

    s.continue_assistant(id);
    assert!(s.take_full_redraw(), "continue_assistant");

    s.rewrite_assistant(id);
    assert!(s.take_full_redraw(), "rewrite_assistant");

    s.push_note("заметка");
    assert!(s.take_full_redraw(), "push_note");

    s.push_error("ошибка");
    assert!(s.take_full_redraw(), "push_error");

    // Collapsing "thoughts" (`Ctrl+T`) recomputes all blocks — also a change.
    s.handle_key(KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL));
    assert!(s.take_full_redraw(), "Ctrl+T (collapsing thoughts)");

    // A compaction adds a divider above a block — a content change like any other.
    s.set_compaction(Some((gen_id(), "ранее обсудили X".into())));
    assert!(s.take_full_redraw(), "set_compaction");
}

#[test]
fn suggest_popup_actions_request_full_redraw() {
    // The same class as the emoji popup: the "➕ add to dictionary" item carries a wide
    // glyph. On CLOSING the popup, the diff sends its trailing cell only for a styled
    // line, so we take out insurance via a full redraw; on a selection shift it wouldn't
    // help anyway (the sentinel skips a wide glyph's tail, ratatui#2651).
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    type_str(&mut s, "helo");
    s.open_suggestions();
    assert!(s.suggest.is_some(), "the suggestion popup opened");
    s.take_full_redraw(); // reset the flag left over from typing

    // A selection shift does NOT require a redraw: the glyph stays wide, the sentinel is
    // required to skip its tail (ratatui#2651) — reprinting the glyph clears the highlight.
    s.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    assert!(!s.take_full_redraw(), "a selection shift needs no redraw");

    // A key that doesn't change the popup doesn't request a redraw.
    s.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    assert!(!s.take_full_redraw(), "a no-op key needs no redraw");

    // Closing via cancel (`Esc`).
    s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(s.suggest.is_none());
    assert!(
        s.take_full_redraw(),
        "cancelling closes the popup → a redraw"
    );

    // Closing by applying a suggestion (`Enter`).
    s.open_suggestions();
    s.take_full_redraw();
    s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(s.suggest.is_none());
    assert!(
        s.take_full_redraw(),
        "applying it closes the popup → a redraw"
    );
}

#[test]
fn emoji_picker_actions_request_full_redraw() {
    // A wide emoji glyph leaves a "hanging" trailing half on conhost when it
    // DISAPPEARS from the screen: the diff doesn't send trailing cells of unstyled grid
    // glyphs (a canary pinning the boundary of the upstream fix — in `widgets::emoji_picker`).
    // So a full redraw is requested by closing the popup — but not by a selection
    // shift, where the glyph stays wide and the sentinel skips its tail (ratatui#2651).
    let mut s = ChatScreen::new();
    assert!(
        !s.take_full_redraw(),
        "with no popup, a redraw isn't needed"
    );

    // Opening it by itself doesn't require a redraw — the glyph doesn't leave anywhere.
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    assert!(!s.take_full_redraw(), "opening the popup needs no redraw");

    // A selection shift does NOT require a redraw: the glyph stays wide, the sentinel is
    // required to skip its tail (ratatui#2651) — reprinting the glyph clears the backdrop.
    s.handle_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));
    assert!(!s.take_full_redraw(), "a selection shift needs no redraw");

    // Closing via insertion (`Enter`).
    s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(s.emoji.is_none());
    assert!(
        s.take_full_redraw(),
        "inserting closes the popup → a redraw"
    );
    assert!(!s.take_full_redraw(), "the flag is taken exactly once");

    // Closing via cancel (`Esc`).
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    s.take_full_redraw();
    s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(s.emoji.is_none());
    assert!(
        s.take_full_redraw(),
        "cancelling closes the popup → a redraw"
    );
}

#[test]
fn render_with_emoji_picker_does_not_panic() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut s = ChatScreen::new();
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
}

#[test]
fn rag_command_intercepted_on_enter() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    type_str(&mut s, "/rag add d:\\docs -r");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(
        intent,
        Some(ChatIntent::RagAdd {
            path: "d:\\docs".into(),
            recursive: true,
        })
    );
    assert!(s.input.is_empty(), "the field is cleared after the command");
}

#[test]
fn invalid_rag_command_shows_note_and_does_not_send() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    type_str(&mut s, "/rag nonsense");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(intent, None, "an invalid command isn't sent");
    assert!(s.feed.iter().any(|m| m.role == FeedRole::Note));
}

#[test]
fn file_command_intercepted_on_enter() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    // A path with spaces (quoted) — the whole thing is one argument.
    type_str(&mut s, "/file attach \"d:\\my docs\\notes.md\"");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(
        intent,
        Some(ChatIntent::FileAttach {
            path: "d:\\my docs\\notes.md".into(),
        })
    );
    assert!(s.input.is_empty(), "the field is cleared after the command");

    type_str(&mut s, "/file remove #2");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::FileRemove {
            target: "#2".into()
        })
    );
    type_str(&mut s, "/file list");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::FileList)
    );
    type_str(&mut s, "/file view 1");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::FileView { target: "1".into() })
    );
    type_str(&mut s, "/file save глава 1.md  d:\\мои  книги");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::FileSave {
            line: "глава 1.md  d:\\мои  книги".into()
        })
    );
}

#[test]
fn invalid_file_command_shows_note_and_does_not_send() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    // The space: without it the first `Enter` writes one and waits for the path.
    type_str(&mut s, "/file attach ");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(intent, None, "an invalid command isn't sent as a message");
    // Errors go into the feed as a service note (there is no separate error role).
    assert!(s.feed.iter().any(|m| m.role == FeedRole::Note));
}

#[test]
fn attachment_chip_shows_count_and_standing_cost() {
    use crate::entities::attachment::{AttachMode, AttachmentInfo};
    let mut s = ChatScreen::new();
    assert_eq!(s.attachments_hint(), None, "no chip without attachments");

    s.set_attachments(vec![
        AttachmentInfo {
            name: "a.md".into(),
            source: "/tmp/a.md".into(),
            bytes: 4096,
            est_tokens: 1200,
            prompt_tokens: 1200,
            mode: AttachMode::Inline,
            has_original: false,
        },
        // A by-reference file contributes only its excerpt, so it must not be
        // counted at full weight in the standing cost.
        AttachmentInfo {
            name: "big.log".into(),
            source: "/tmp/big.log".into(),
            bytes: 900_000,
            est_tokens: 200_000,
            // Only the excerpt is actually re-sent every turn.
            prompt_tokens: 300,
            mode: AttachMode::ByReference,
            has_original: false,
        },
    ]);
    let hint = s.attachments_hint().expect("a chip with attachments");
    assert!(hint.contains('2'), "the count of files: {hint}");
    // The real per-request cost: the inline file in full (1200) plus the
    // by-reference excerpt (300) — not its whole 200k, and not zero either.
    assert!(hint.contains("1.5k"), "the standing cost: {hint}");
    assert!(
        !hint.contains("200k"),
        "a by-reference file must not be counted at full weight: {hint}"
    );
}

#[test]
fn file_list_note_numbers_items_for_removal() {
    use crate::entities::attachment::{AttachMode, AttachmentInfo};
    use crate::features::file_command::FileProgress;
    let mut s = ChatScreen::new();
    s.set_file_progress(FileProgress::Listed {
        stored: Vec::new(),
        images: Vec::new(),
        dir: String::new(),
        items: vec![AttachmentInfo {
            name: "notes.md".into(),
            source: "/tmp/notes.md".into(),
            bytes: 2048,
            est_tokens: 400,
            prompt_tokens: 400,
            mode: AttachMode::Inline,
            has_original: false,
        }],
    });
    let note = s
        .feed
        .iter()
        .find(|m| m.role == FeedRole::Note)
        .expect("a note in the feed");
    // The `#N` handle is what `/file remove #N` accepts.
    assert!(note.text.contains("#1"), "{}", note.text);
    assert!(note.text.contains("notes.md"), "{}", note.text);
}

/// The two notes `/file open` leaves (fork F9, §13 U3/U6): the file opened, or its
/// folder standing in for a type no handler may run — and the path in both, which is
/// what makes a launch that failed on the way recoverable. And when the folder stood in,
/// the reason given depends on whose file it was: the assistant's writing is a reason only
/// for a file the assistant wrote.
#[test]
fn the_open_notes_name_the_path_and_say_when_the_folder_stood_in() {
    use crate::features::file_command::{FileProgress, OpenedInstead};
    let mut s = ChatScreen::new();
    s.set_file_progress(FileProgress::Opened {
        name: "chart.png".into(),
        path: "/data/files/c1/chart.png".into(),
    });
    s.set_file_progress(FileProgress::OpenedFolder {
        path: "/data/files/c1".into(),
        instead_of: Some(OpenedInstead {
            name: "run.bat".into(),
            by_a_call: true,
        }),
    });
    s.set_file_progress(FileProgress::OpenedFolder {
        path: "/data/files/c1".into(),
        instead_of: None,
    });
    s.set_file_progress(FileProgress::OpenedFolder {
        path: "/home/me".into(),
        instead_of: Some(OpenedInstead {
            name: "script.py".into(),
            by_a_call: false,
        }),
    });
    let notes: Vec<&str> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Note)
        .map(|m| m.text.as_str())
        .collect();
    assert_eq!(notes.len(), 4, "{notes:?}");
    assert!(
        notes[0].contains("chart.png") && notes[0].contains("/data/files/c1/chart.png"),
        "{}",
        notes[0]
    );
    // The fallback has to be readable as a fallback, not as "the file opened".
    assert!(
        notes[1].contains("run.bat") && notes[1].contains("/data/files/c1"),
        "{}",
        notes[1]
    );
    assert!(!notes[2].contains("run.bat"), "{}", notes[2]);
    assert!(notes[2].contains("/data/files/c1"), "{}", notes[2]);
    // Whose file it was picks the reason. Compared whole, through the bundle, so the test
    // holds in any interface language and cannot pass on a shared prefix.
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    let args = |name, path| [("name", name), ("path", path)];
    assert_eq!(
        notes[1],
        loc.tf(
            "ui.file.opened_folder_instead",
            &args("run.bat", "/data/files/c1")
        )
    );
    assert_eq!(
        notes[3],
        loc.tf(
            "ui.file.opened_folder_instead_own",
            &args("script.py", "/home/me")
        )
    );
}

/// A staged-image card for the tests — `est_tokens` is what the chip and the
/// listing actually add up, so it is set explicitly rather than derived.
fn image_info(
    name: &str,
    bytes: usize,
    est_tokens: usize,
) -> crate::entities::message_image::ImageInfo {
    crate::entities::message_image::ImageInfo {
        name: name.into(),
        source: format!("D:\\pics\\{name}"),
        mime: "image/png".into(),
        width: 800,
        height: 600,
        bytes,
        est_tokens,
    }
}

/// docs/research/remove-by-shared-name.md F2a: the two lines of a shared name carry the
/// source `/file remove` accepts, a unique name's line is as it was, and a removal note
/// names the source only when it was given one.
#[test]
fn a_shared_file_name_is_told_apart_by_its_source() {
    use crate::entities::attachment::{AttachMode, AttachmentInfo};
    use crate::features::file_command::FileProgress;
    let note = |progress: FileProgress| {
        let mut s = ChatScreen::new();
        s.set_file_progress(progress);
        let note = s.feed.iter().find(|m| m.role == FeedRole::Note);
        note.expect("a note in the feed").text.clone()
    };
    let info = |name: &str, source: &str| AttachmentInfo {
        name: name.into(),
        source: source.into(),
        bytes: 13,
        est_tokens: 4,
        prompt_tokens: 4,
        mode: AttachMode::Inline,
        has_original: false,
    };
    let list = note(FileProgress::Listed {
        stored: Vec::new(),
        images: Vec::new(),
        dir: String::new(),
        items: vec![
            info("notes.md", "D:\\a\\notes.md"),
            info("Notes.md", "D:\\b\\notes.md"),
            info("todo.txt", "D:\\a\\todo.txt"),
        ],
    });
    assert!(
        list.contains("D:\\a\\notes.md") && list.contains("D:\\b\\notes.md"),
        "{list}"
    );
    assert!(!list.contains("D:\\a\\todo.txt"), "{list}");

    let removed = note(FileProgress::Removed {
        name: "notes.md".into(),
        source: Some("D:\\b\\notes.md".into()),
    });
    assert!(removed.contains("D:\\b\\notes.md"), "{removed}");
    let removed = note(FileProgress::Removed {
        name: "todo.txt".into(),
        source: None,
    });
    assert!(!removed.contains("D:\\"), "{removed}");
}

#[test]
fn a_shared_image_name_is_told_apart_by_its_source() {
    use crate::features::image_command::ImageProgress;
    let note = |progress: ImageProgress| {
        let mut s = ChatScreen::new();
        s.set_image_progress(progress);
        let note = s.feed.iter().find(|m| m.role == FeedRole::Note);
        note.expect("a note in the feed").text.clone()
    };
    let mut first = image_info("chart.png", 120_000, 1200);
    first.source = "D:\\a\\chart.png".into();
    let mut second = image_info("chart.png", 4096, 400);
    second.source = "D:\\b\\chart.png".into();
    let list = note(ImageProgress::Listed {
        items: vec![first, second, image_info("photo.jpg", 4096, 400)],
    });
    assert!(
        list.contains("D:\\a\\chart.png") && list.contains("D:\\b\\chart.png"),
        "{list}"
    );
    assert!(!list.contains("D:\\pics\\photo.jpg"), "{list}");

    let removed = note(ImageProgress::Removed {
        name: "chart.png".into(),
        source: Some("D:\\b\\chart.png".into()),
    });
    assert!(removed.contains("D:\\b\\chart.png"), "{removed}");
    let removed = note(ImageProgress::Removed {
        name: "photo.jpg".into(),
        source: None,
    });
    assert!(!removed.contains("D:\\"), "{removed}");
}

#[test]
fn image_command_intercepted_on_enter() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    // A path with spaces (quoted) — the whole thing is one argument.
    type_str(&mut s, "/image attach \"d:\\my pics\\chart 1.png\"");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(
        intent,
        Some(ChatIntent::ImageAttach {
            path: "d:\\my pics\\chart 1.png".into(),
        })
    );
    assert!(s.input.is_empty(), "the field is cleared after the command");
    assert!(
        !s.feed.iter().any(|m| m.role == FeedRole::User),
        "a command must not go out as a message"
    );

    type_str(&mut s, "/image remove #2");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::ImageRemove {
            target: "#2".into()
        })
    );
    type_str(&mut s, "/image list");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::ImageList)
    );
    assert!(!s.feed.iter().any(|m| m.role == FeedRole::User));
}

/// The two ways to paste an image differ in exactly one thing, and it is the thing that
/// matters: `Ctrl+V` must still paste **text** when the clipboard holds no image (that is
/// what the help overlay has always promised the key does), while a typed `/image paste`
/// must not silently turn into a text paste — the user asked for an image.
#[test]
fn both_paste_routes_produce_an_intent_and_differ_only_in_the_text_fallback() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());

    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL)),
        Some(ChatIntent::PasteImage {
            text_fallback: true,
            name: None,
        }),
        "Ctrl+V keeps working as a text paste when there is no image"
    );

    type_str(&mut s, "/image paste");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::PasteImage {
            text_fallback: false,
            name: None,
        })
    );
    assert!(s.input.is_empty(), "the field is cleared after the command");
    assert!(
        !s.feed.iter().any(|m| m.role == FeedRole::User),
        "a command must not go out as a message"
    );
}

/// `Alt+V` is `/image paste` by key — the route for a terminal that keeps `Ctrl+V`
/// (Windows Terminal): the same intent as the typed command, never a text paste, and
/// it leaves what is being written alone, since a picture is staged *for* that message.
#[test]
fn alt_v_is_the_image_paste_command_by_key_and_keeps_the_draft() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    type_str(&mut s, "look at this");
    for modifiers in [KeyModifiers::ALT, KeyModifiers::ALT | KeyModifiers::SHIFT] {
        let c = if modifiers.contains(KeyModifiers::SHIFT) {
            'V'
        } else {
            'v'
        };
        assert_eq!(
            s.handle_key(KeyEvent::new(KeyCode::Char(c), modifiers)),
            Some(ChatIntent::PasteImage {
                text_fallback: false,
                name: None,
            }),
            "{modifiers:?}"
        );
    }
    assert_eq!(
        s.input.text(),
        "look at this",
        "nothing typed, nothing cleared"
    );
}

/// `/image paste` is a command like the others, so the input box must highlight it and
/// skip spellcheck on it — otherwise it reads as a misspelled sentence while being typed.
#[test]
fn image_paste_is_recognized_as_a_command_while_typing() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    type_str(&mut s, "/image paste");
    assert!(s.input_is_command());
}

#[test]
fn invalid_image_command_shows_note_and_does_not_send() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    // The space: without it the first `Enter` writes one and waits for the path.
    type_str(&mut s, "/image attach ");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(intent, None, "an invalid command isn't sent as a message");
    // Errors go into the feed as a service note (there is no separate error role).
    assert!(s.feed.iter().any(|m| m.role == FeedRole::Note));
    assert!(!s.feed.iter().any(|m| m.role == FeedRole::User));
}

#[test]
fn image_input_is_recognized_as_command() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "/image attach a.png");
    assert!(
        s.input_is_command(),
        "the input box highlights it and skips spellcheck"
    );
    // A malformed one is recognized too — it's still a command, not prose.
    s.input.clear();
    type_str(&mut s, "/image");
    assert!(s.input_is_command());
    // Prose that merely mentions the word isn't.
    s.input.clear();
    type_str(&mut s, "look at the image below");
    assert!(!s.input_is_command());
}

#[test]
fn staged_image_chip_shows_count_and_standing_cost() {
    let mut s = ChatScreen::new();
    assert_eq!(
        s.staged_images_hint(),
        None,
        "no chip without staged images"
    );

    s.set_staged_images(vec![
        image_info("chart.png", 120_000, 1200),
        image_info("photo.jpg", 300_000, 300),
    ]);
    let hint = s.staged_images_hint().expect("a chip with staged images");
    assert!(hint.contains('2'), "the count of images: {hint}");
    // The cost of the next turn: both images together (1200 + 300).
    assert!(hint.contains("1.5k"), "the cost of the next send: {hint}");
    // Sending clears the staging — the chip goes with it (the orchestrator
    // reports an empty set), unlike the attachments chip which stays.
    s.set_staged_images(Vec::new());
    assert_eq!(s.staged_images_hint(), None, "the chip goes with the send");
}

#[test]
fn image_list_note_numbers_items_for_removal() {
    use crate::features::image_command::ImageProgress;
    let mut s = ChatScreen::new();
    s.set_image_progress(ImageProgress::Listed {
        items: vec![
            image_info("chart.png", 120_000, 1200),
            image_info("photo.jpg", 4096, 400),
        ],
    });
    let note = s
        .feed
        .iter()
        .find(|m| m.role == FeedRole::Note)
        .expect("a note in the feed");
    // The `#N` handles are what `/image remove #N` accepts, in listing order.
    assert!(note.text.contains("#1 chart.png"), "{}", note.text);
    assert!(note.text.contains("#2 photo.jpg"), "{}", note.text);
    let first = note.text.find("#1").unwrap();
    let second = note.text.find("#2").unwrap();
    assert!(
        first < second,
        "numbering follows the listing: {}",
        note.text
    );
}

#[test]
fn empty_image_list_says_sent_images_are_not_staged() {
    use crate::features::image_command::ImageProgress;
    let mut s = ChatScreen::new();
    s.set_image_progress(ImageProgress::Listed { items: Vec::new() });
    let note = s
        .feed
        .iter()
        .find(|m| m.role == FeedRole::Note)
        .expect("a note in the feed");
    // The empty listing is not "you have no images" — it has to distinguish
    // staged-for-the-next-message from already sent, or `/image remove` looks
    // broken to whoever wants an image out of the conversation.
    assert_eq!(note.text, s.loc.t("ui.image.list_empty"), "{}", note.text);
}

#[test]
fn rag_progress_banner_lifecycle() {
    let mut s = ChatScreen::new();
    assert!(!s.is_rag_active());
    s.set_rag_progress(RagProgress::Started { total: 3 });
    assert!(s.is_rag_active());
    // The file has just started (chunks_total=0) — no chunk suffix in the banner.
    s.set_rag_progress(RagProgress::Indexing {
        index: 1,
        total: 3,
        name: "a.txt".into(),
        dir: "d:\\docs".into(),
        chunks_done: 0,
        chunks_total: 0,
    });
    assert!(s.is_rag_active());
    assert!(
        !s.rag.as_ref().unwrap().text().contains("чанки"),
        "with no chunks_total there must be no chunk suffix: {:?}",
        s.rag.as_ref().unwrap().text()
    );
    // Chunk progress (chunks_total>0) — the banner carries the chunk counter.
    s.set_rag_progress(RagProgress::Indexing {
        index: 1,
        total: 3,
        name: "a.txt".into(),
        dir: "d:\\docs".into(),
        chunks_done: 16,
        chunks_total: 42,
    });
    let banner = s.rag.as_ref().unwrap().text();
    assert!(
        banner.contains("16") && banner.contains("42"),
        "the banner must show chunks 16/42: {banner:?}"
    );
    s.set_rag_progress(RagProgress::Finished {
        files: 3,
        chunks: 9,
        errors: 0,
        cancelled: false,
    });
    assert!(!s.is_rag_active(), "the banner clears on completion");
    assert!(
        s.feed
            .iter()
            .any(|m| m.role == FeedRole::Note && m.text.contains("завершена"))
    );
}

#[test]
fn rag_banner_row_keeps_the_counters_on_a_narrow_screen() {
    use crate::features::file_command::FileProgress;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    // The screenshot case: an attachment whose name is a web page's title,
    // indexed on a screen narrower than the banner's text. The widget used to
    // clip the row at the edge, and the counters — the only part that moves —
    // were the part that fell off.
    let mut s = ChatScreen::new();
    s.set_file_progress(FileProgress::Indexing {
        name: "GitHub - openai/gpt-oss: gpt-oss-120b and gpt-oss-20b are two open-weight models"
            .into(),
        done: 64,
        total: 128,
    });
    let mut term = Terminal::new(TestBackend::new(90, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let rows: Vec<String> = (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
        })
        .collect();
    let banner = rows
        .iter()
        .find(|r| r.contains("RAG:"))
        .unwrap_or_else(|| panic!("the banner row: {rows:#?}"));
    assert!(
        banner.trim_end().ends_with("64/128"),
        "the counters end the row: {banner:?}"
    );
    assert!(
        banner.contains('…') && banner.contains("GitHub"),
        "the name gave way, from the middle: {banner:?}"
    );
}

#[test]
fn command_input_is_not_spellchecked() {
    let mut s = ChatScreen::new();
    s.set_spellchecker(mk_checker());
    // Plain text with an error → checked (underlines are present).
    type_str(&mut s, "helo");
    s.last_edit = None; // lift the debounce so the recheck runs immediately
    assert!(s.maybe_recheck_spelling());
    assert!(!s.input.misspelled_is_empty(), "plain text is spellchecked");
    // Turn the line into a command — spellcheck is lifted.
    s.input.clear();
    type_str(&mut s, "/rag add helo");
    s.last_edit = None;
    assert!(s.input_is_command());
    assert!(s.maybe_recheck_spelling());
    assert!(
        s.input.misspelled_is_empty(),
        "a command isn't spellchecked"
    );
}

/// The reported symptom, end to end (docs/research/spellcheck-stress-marks.md):
/// a stressed line typed into the chat input draws no underline. Read against
/// the **shipped** `ru_RU` rather than a fixture — the point is what the user
/// sees, and the debounce is lifted so the recheck runs on the spot.
#[test]
fn a_stressed_russian_line_is_not_underlined() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("dictionaries");
    let checker = crate::features::spellcheck::dict::load(
        &dir,
        None,
        &dir.join("does-not-exist.txt"),
        true,
        &["ru_RU".to_string()],
    );
    let mut s = ChatScreen::new();
    s.set_spellchecker(checker);
    type_str(&mut s, "И\u{301}стинно так");
    s.last_edit = None;
    assert!(s.maybe_recheck_spelling());
    assert!(
        s.input.misspelled_is_empty(),
        "a stressed word is not an error"
    );
    // …and the check is still on: a typo under a stress is still a typo.
    s.input.clear();
    type_str(&mut s, "харашо\u{301}");
    s.last_edit = None;
    assert!(s.maybe_recheck_spelling());
    assert!(!s.input.misspelled_is_empty(), "the typo is still flagged");
}

#[test]
fn rag_remove_command_intercepted_on_enter() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "/rag remove d:\\dir\\file.txt");
    let intent = s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(
        intent,
        Some(ChatIntent::RagDelete {
            path: "d:\\dir\\file.txt".into(),
        })
    );
    assert!(s.input.is_empty());
}

#[test]
fn rag_removed_progress_pushes_note() {
    let mut s = ChatScreen::new();
    s.set_rag_progress(RagProgress::Removed { chunks: 5 });
    assert!(
        s.feed
            .iter()
            .any(|m| m.role == FeedRole::Note && m.text.contains("удалено фрагментов: 5"))
    );
    // Zero — a clear "nothing found" note.
    s.set_rag_progress(RagProgress::Removed { chunks: 0 });
    assert!(
        s.feed
            .iter()
            .any(|m| m.role == FeedRole::Note && m.text.contains("ничего не найдено"))
    );
}

#[test]
fn rag_list_and_rebuild_commands_intercepted_on_enter() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "/rag list");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::RagList)
    );
    assert!(s.input.is_empty());

    type_str(&mut s, "/rag rebuild");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::RagRebuild)
    );
}

#[test]
fn rag_listed_progress_pushes_note() {
    use crate::entities::rag::RagSourceInfo;
    let mut s = ChatScreen::new();
    // An empty knowledge base — a clear note.
    s.set_rag_progress(RagProgress::Listed { sources: vec![] });
    assert!(
        s.feed
            .iter()
            .any(|m| m.role == FeedRole::Note && m.text.contains("база знаний пуста"))
    );
    // With sources — a chunk counter and the source name.
    s.set_rag_progress(RagProgress::Listed {
        sources: vec![RagSourceInfo {
            source: "spec.md".into(),
            chunks: 42,
            created_at: chrono::Utc::now(),
        }],
    });
    assert!(
        s.feed.iter().any(|m| m.role == FeedRole::Note
            && m.text.contains("spec.md")
            && m.text.contains("42"))
    );
}

#[test]
fn rag_failure_pushes_error_note() {
    let mut s = ChatScreen::new();
    s.set_rag_progress(RagProgress::Failed("эмбеддер недоступен".into()));
    assert!(!s.is_rag_active());
    assert!(
        s.feed
            .iter()
            .any(|m| m.role == FeedRole::Note && m.text.contains("эмбеддер недоступен"))
    );
}

#[test]
fn render_does_not_panic() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut s = ChatScreen::new();
    s.push_user_message("привет".into());
    let id = gen_id();
    s.begin_generation(id, None);
    s.push_chunk(id, "# Ответ\n\nтекст");
    let mut term = Terminal::new(TestBackend::new(50, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
}

/// In-feed search must never touch the message being written — that is the whole
/// reason it lives in its own field (docs/history/in-feed-search.md §3, fork F3).
#[test]
fn ctrl_f_opens_feed_search_and_esc_closes_it_leaving_the_message_alone() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "недописанное сообщение");

    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL)),
        None
    );
    assert!(s.search.is_some(), "Ctrl+F opens the search field");
    type_str(&mut s, "маркер");
    assert_eq!(
        s.input.text(),
        "недописанное сообщение",
        "typing a query must not reach the message box"
    );

    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        None
    );
    assert!(s.search.is_none(), "Esc closes it");
    assert_eq!(
        s.input.text(),
        "недописанное сообщение",
        "and leaves the message"
    );
}

/// Layout-independent, like every other Ctrl shortcut: physical F is `Ctrl+а`
/// on a Russian layout.
#[test]
fn ctrl_f_opens_feed_search_under_a_cyrillic_layout() {
    let mut s = ChatScreen::new();
    s.handle_key(KeyEvent::new(KeyCode::Char('а'), KeyModifiers::CONTROL));
    assert!(s.search.is_some());
}

/// **The trap that slow manual testing cannot see** (§1.5): a run of characters
/// arrives as one coalesced paste, and without its own target it would land in
/// the message the user was writing.
#[test]
fn fast_typing_reaches_the_search_field_not_the_message() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "черновик");
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));

    s.handle_paste("быстрый набор");
    assert_eq!(
        s.search.as_ref().map(|f| f.text()),
        Some("быстрый набор".to_string()),
        "a coalesced paste belongs to the search field while it is open"
    );
    assert_eq!(s.input.text(), "черновик", "and must not touch the message");
}

/// `Ctrl+E`/`Ctrl+R`/a rewrite round/a cross-chat jump all funnel through
/// `activate_chat`, which renumbers the feed — so a search left open would point
/// at messages that moved (§1.5).
#[test]
fn activating_a_chat_closes_the_search() {
    let mut s = ChatScreen::new();
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    type_str(&mut s, "маркер");
    assert!(s.search.is_some());

    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(
        s.search.is_none(),
        "the search must not survive a feed rebuild"
    );
}

/// Reopening resumes the query, so a second `Ctrl+F` continues rather than
/// starting over (fork F5) — but only within the same chat.
#[test]
fn reopening_the_search_resumes_the_query() {
    let mut s = ChatScreen::new();
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    type_str(&mut s, "маркер");
    s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    assert_eq!(
        s.search.as_ref().map(|f| f.text()),
        Some("маркер".to_string())
    );
}

// ---------- history compaction (spec §6.7) ----------

/// The divider's localized label — how the boundary is found in a rendered feed.
fn compacted_label() -> &'static str {
    crate::shared::i18n::locale(crate::shared::i18n::Lang::default()).t("ui.feed.compacted")
}

/// Renders the screen and returns its rows as strings.
fn screen_rows(s: &mut ChatScreen, w: u16, h: u16) -> Vec<String> {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer().clone();
    let area = buf.area;
    (area.top()..area.bottom())
        .map(|y| {
            (area.left()..area.right())
                .map(|x| buf[(x, y)].symbol())
                .collect()
        })
        .collect()
}

/// Activation carries the chat's boundary into the feed: the compaction is a
/// per-chat rendering input, so switching chats has to bring it along or a
/// summary would linger from the previous one.
#[test]
fn activation_carries_the_compaction_boundary() {
    let messages: Vec<Message> = (0..4)
        .map(|i| Message::user(format!("реплика-{i}")))
        .collect();
    let boundary = messages[2].id;
    let mut s = ChatScreen::new();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        Some((boundary, "ранее обсудили X".into())),
    );
    let rows = screen_rows(&mut s, 60, 24);
    assert!(
        rows.iter().any(|r| r.contains(compacted_label())),
        "the divider must be drawn for the activated chat: {rows:?}"
    );

    // Switching to a chat with nothing folded takes it away again.
    s.activate_chat(
        gen_id(),
        "Другой".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let rows = screen_rows(&mut s, 60, 24);
    assert!(
        !rows.iter().any(|r| r.contains(compacted_label())),
        "the previous chat's boundary must not linger: {rows:?}"
    );
}

/// A live compaction (`AppEvent::Compacted`) reaches the feed without a
/// reactivation — the boundary appears on the chat the user is looking at.
#[test]
fn a_live_compaction_reaches_the_feed() {
    let messages: Vec<Message> = (0..4)
        .map(|i| Message::user(format!("реплика-{i}")))
        .collect();
    let boundary = messages[2].id;
    let mut s = ChatScreen::new();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(
        !screen_rows(&mut s, 60, 24)
            .iter()
            .any(|r| r.contains(compacted_label()))
    );

    s.set_compaction(Some((boundary, "ранее обсудили X".into())));
    let rows = screen_rows(&mut s, 60, 24);
    assert!(
        rows.iter().any(|r| r.contains(compacted_label())),
        "the divider must appear without reactivating the chat: {rows:?}"
    );
}

/// The quiet background indicator joins the same `·`-separated list the other
/// background tasks use — they can run at the same time, so it must compose
/// rather than replace.
#[test]
fn compaction_shows_a_quiet_background_indicator() {
    let mut s = ChatScreen::new();
    assert_eq!(s.background_hint(), None);

    s.set_compacting(true);
    let hint = s.background_hint().expect("the indicator must be shown");
    assert_eq!(hint, s.loc().t("ui.chat.bg.compact"));

    // Composes with a concurrent task rather than replacing it.
    s.set_reflecting(true);
    let hint = s.background_hint().unwrap();
    assert!(hint.contains(s.loc().t("ui.chat.bg.reflect")), "{hint}");
    assert!(hint.contains(s.loc().t("ui.chat.bg.compact")), "{hint}");
    assert!(hint.contains(" · "), "{hint}");

    s.set_compacting(false);
    let hint = s.background_hint().unwrap();
    assert!(!hint.contains(s.loc().t("ui.chat.bg.compact")), "{hint}");
}

/// The retry chip (spec §6.8): it carries the numbers, it composes with the
/// background tasks, and — the part that matters — it cannot outlive the wait it
/// describes.
#[test]
fn the_retry_chip_shows_the_numbers_and_is_cleared_by_what_ends_the_wait() {
    let mut s = ChatScreen::new();
    let gen_id = Uuid::new_v4();
    s.begin_generation(gen_id, None);
    assert_eq!(s.background_hint(), None);

    s.set_retrying(gen_id, 2, 3, 4);
    let hint = s.background_hint().expect("the chip must be shown");
    for part in ["2", "3", "4"] {
        assert!(
            hint.contains(part),
            "the numbers must reach the chip: {hint}"
        );
    }

    // Composes with a concurrent background task rather than replacing it.
    s.set_reflecting(true);
    let hint = s.background_hint().unwrap();
    assert!(hint.contains(s.loc().t("ui.chat.bg.reflect")), "{hint}");
    assert!(hint.contains(" · "), "{hint}");

    // Content ends the wait, so the chip goes.
    s.push_chunk(gen_id, "answer");
    let hint = s.background_hint().unwrap();
    assert!(
        !hint.contains('4'),
        "content must clear the chip, leaving only the background task: {hint}"
    );

    // And so does the turn finishing, from the other direction.
    s.set_retrying(gen_id, 3, 3, 2);
    assert!(s.background_hint().unwrap().contains('3'));
    s.finish_generation(gen_id, FinishReason::Error, false);
    let hint = s.background_hint().unwrap();
    assert!(
        !hint.contains('3'),
        "a finished turn must not leave a chip behind: {hint}"
    );
}

/// The running card (spec §11.3, docs/subagent-live.md §3.7): a started call
/// is a card at once, saying *running…* where the result goes; the result
/// completes that card in place rather than adding a second; a result with
/// no started card still gets one; and a turn that ends with a card still
/// running clears the mark.
#[test]
fn a_started_call_is_a_running_card_completed_in_place() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut s = ChatScreen::new();
    let id = gen_id();
    s.begin_generation(id, None);
    s.push_chunk(id, "Делегирую.");
    s.push_tool_call_started(
        id,
        "c1".into(),
        "call_subagent".into(),
        "{\"name\":\"Критик\",\"message\":\"оцени\"}".into(),
    );
    let card = &s.feed.last().unwrap().tools;
    assert_eq!(card.len(), 1);
    assert!(card[0].running && card[0].result.is_empty());
    let mut term = Terminal::new(TestBackend::new(80, 20)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let dumped = format!("{:?}", term.backend().buffer());
    assert!(
        dumped.contains(s.loc().t("ui.feed.tool_running")),
        "{dumped}"
    );

    s.push_tool_call(
        id,
        "c1".into(),
        "call_subagent".into(),
        "{}".into(),
        "слабо".into(),
        0,
    );
    let card = &s.feed.last().unwrap().tools;
    assert_eq!(card.len(), 1, "completed in place, not added");
    assert!(!card[0].running);
    assert_eq!(card[0].result, "слабо");

    // No started card for this id — a plain push, as before.
    s.push_tool_call(
        id,
        "c2".into(),
        "web_search".into(),
        "{}".into(),
        "ок".into(),
        0,
    );
    assert_eq!(s.feed.last().unwrap().tools.len(), 2);

    // The turn ends mid-call: nothing stays running.
    s.push_tool_call_started(id, "c3".into(), "python_exec".into(), "{}".into());
    assert!(s.feed.last().unwrap().tools[2].running);
    s.finish_generation(id, FinishReason::Cancelled, false);
    let bubble = |s: &ChatScreen| {
        s.feed
            .iter()
            .rev()
            .find(|m| m.role == FeedRole::Assistant)
            .unwrap()
            .tools
            .clone()
    };
    assert!(bubble(&s).iter().all(|t| !t.running));

    // A stale generation opens nothing.
    s.push_tool_call_started(gen_id(), "c9".into(), "web_search".into(), "{}".into());
    assert_eq!(bubble(&s).len(), 3);
}

/// The running transcript on screen (docs/subagent-live.md §3.4): a filed
/// round rebuilds the feed stitched as a landed transcript would be, only for
/// the open transcript; the chip survives on the transcript through
/// `live_turn` while the parent's chunks do not land in it; and a finish of
/// that turn clears the chip without touching the feed.
#[test]
fn a_running_transcript_grows_by_rounds_and_keeps_the_chip_but_not_the_stream() {
    use crate::entities::subagent::{ChildView, SubagentProgress};
    let mut s = ChatScreen::new();
    let run_id = Uuid::new_v4();
    let generation = Uuid::new_v4();
    let stream = Uuid::new_v4();
    s.set_child_view(Some(ChildView {
        parent: Uuid::new_v4(),
        parent_title: "Родитель".into(),
        system_message: "persona".into(),
    }));
    s.activate_chat(
        run_id,
        "Критик".into(),
        &[Message::user("задание")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.set_live_turn(Some(Box::new(crate::entities::live_turn::LiveTurn {
        role: MessageRole::Assistant,
        turn: generation,
        stream,
        partial: Some(crate::entities::live_turn::LivePartial {
            text: "начало".into(),
            thoughts: String::new(),
            tools: Vec::new(),
        }),
        continues: false,
        background: false,
    })));
    assert!(s.generating, "a transcript streams its own run");
    assert!(
        s.feed.last().unwrap().streaming && s.feed.last().unwrap().text == "начало",
        "seeded with the round so far"
    );

    s.set_subagent_progress(
        generation,
        Uuid::new_v4(),
        Some(SubagentProgress {
            kind: crate::entities::subagent::RunProgressKind::Subagent,
            name: "Критик".into(),
            round: 2,
            tool: None,
        }),
    );
    assert!(s.background_hint().unwrap().contains("Критик"));

    // The parent's chunk is not for this feed; the run's own is.
    s.push_chunk(generation, "текст родителя");
    assert!(!s.feed.iter().any(|m| m.text.contains("текст родителя")));
    s.push_chunk(stream, " и дальше");
    assert_eq!(s.feed.last().unwrap().text, "начало и дальше");

    // A filed round: assistant + tool, then the next assistant — one bubble.
    let mut a = Message::assistant("");
    a.tool_calls = vec![crate::entities::subagent::SubagentRun::fixture("x", &["y"]).on_record()];
    s.grow_transcript(run_id, &[a, Message::assistant("вывод")]);
    let bubbles: Vec<_> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Assistant)
        .collect();
    assert_eq!(bubbles.len(), 1, "rounds stitch into one bubble");
    assert!(bubbles[0].text.contains("вывод"));
    assert_eq!(bubbles[0].tools.len(), 1);
    assert_eq!(s.feed[0].role, FeedRole::System, "the persona stays on top");

    // Another conversation's round is ignored.
    s.grow_transcript(Uuid::new_v4(), &[Message::assistant("чужое")]);
    assert!(!s.feed.iter().any(|m| m.text.contains("чужое")));

    // The run's stream ends: its bubble closes and the chip goes (the run is
    // over — the turn's own clearing event usually precedes this anyway).
    s.finish_generation(stream, FinishReason::Stop, false);
    assert!(!s.generating);
    assert!(s.background_hint().is_none());
    assert!(!s.feed.iter().any(|m| m.role == FeedRole::Note));
}

/// A dialogue's line streams on its speaker's side (spec §9.13, stage 2):
/// a `LiveTurn` opened mid-line seeds a bubble of that side, the next line's
/// `TranscriptLine` retargets the stream, and a stale generation is ignored.
#[test]
fn a_dialogue_line_streams_on_its_speakers_side() {
    use crate::entities::subagent::ChildView;
    let mut s = ChatScreen::new();
    let run_id = Uuid::new_v4();
    let stream = Uuid::new_v4();
    s.set_child_view(Some(ChildView {
        parent: Uuid::new_v4(),
        parent_title: "Родитель".into(),
        system_message: "personas".into(),
    }));
    s.activate_chat(
        run_id,
        "Mara ↔ Jonas".into(),
        &[Message::assistant("Your espresso!")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    // Opened mid-line: participant b is speaking — the seeded partial is a
    // **user-side** streaming bubble.
    s.set_live_turn(Some(Box::new(crate::entities::live_turn::LiveTurn {
        turn: Uuid::new_v4(),
        stream,
        role: MessageRole::User,
        partial: Some(crate::entities::live_turn::LivePartial {
            text: "hmm".into(),
            thoughts: String::new(),
            tools: Vec::new(),
        }),
        continues: false,
        background: false,
    })));
    let last = s.feed.last().unwrap();
    assert_eq!(
        last.role,
        FeedRole::User,
        "b's line streams on the user side"
    );
    assert!(last.streaming && last.text == "hmm");
    s.push_chunk(stream, ", that is a latte");
    assert_eq!(s.feed.last().unwrap().text, "hmm, that is a latte");

    // The line files; the next one is a's — the stream retargets.
    s.grow_transcript(run_id, &[Message::user("hmm, that is a latte")]);
    s.set_transcript_line(stream, MessageRole::Assistant);
    s.push_chunk(stream, "So sorry!");
    let last = s.feed.last().unwrap();
    assert_eq!(last.role, FeedRole::Assistant, "a's line is assistant-side");
    assert_eq!(last.text, "So sorry!");

    // A stale generation's line marker changes nothing.
    s.set_transcript_line(Uuid::new_v4(), MessageRole::User);
    s.push_chunk(stream, " Remaking it.");
    assert_eq!(s.feed.last().unwrap().role, FeedRole::Assistant);
}

/// A running dialogue edited its transcript (`reset_transcript`, spec §9.13):
/// the feed is rebuilt from the replacement — the persona bubble stays on
/// top, the discarded line is gone — and a foreign id is ignored.
#[test]
fn reset_transcript_replaces_the_feed_in_place() {
    use crate::entities::subagent::ChildView;
    let mut s = ChatScreen::new();
    let run_id = Uuid::new_v4();
    s.set_child_view(Some(ChildView {
        parent: Uuid::new_v4(),
        parent_title: "Родитель".into(),
        system_message: "personas".into(),
    }));
    s.activate_chat(
        run_id,
        "Сцена".into(),
        &[
            Message::assistant("открывающая"),
            Message::user("плохая реплика"),
        ],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let replaced = vec![
        Message::assistant("открывающая"),
        Message::new(MessageRole::System, "Режиссёр попросил переписать"),
    ];
    s.reset_transcript(run_id, &replaced);
    assert!(!s.feed.iter().any(|m| m.text.contains("плохая")));
    assert_eq!(s.feed[0].role, FeedRole::System, "the persona stays on top");
    assert!(s.feed.iter().any(|m| m.role == FeedRole::Note));

    s.reset_transcript(Uuid::new_v4(), &[Message::user("чужое")]);
    assert!(!s.feed.iter().any(|m| m.text.contains("чужое")));
}

/// The dialogue chip's wordings (spec §9.13): the line being written and the
/// director judging the scene — keyed by the progress kind.
#[test]
fn the_dialogue_chip_names_the_line_and_the_director() {
    use crate::entities::subagent::{RunProgressKind, SubagentProgress};
    let mut s = ChatScreen::new();
    let generation = gen_id();
    s.begin_generation(generation, None);
    s.set_subagent_progress(
        generation,
        Uuid::new_v4(),
        Some(SubagentProgress {
            name: "Mara ↔ Jonas".into(),
            round: 3,
            tool: None,
            kind: RunProgressKind::DialogueLine,
        }),
    );
    let hint = s.background_hint().unwrap();
    assert!(
        hint.contains("Mara ↔ Jonas") && hint.contains('3'),
        "{hint}"
    );
    s.set_subagent_progress(
        generation,
        Uuid::new_v4(),
        Some(SubagentProgress {
            name: "Mara ↔ Jonas".into(),
            round: 3,
            tool: None,
            kind: RunProgressKind::DialogueDirector,
        }),
    );
    let hint = s.background_hint().unwrap();
    assert!(
        hint.contains("режиссёр") || hint.contains("director"),
        "{hint}"
    );
}

/// Back on the running turn's chat (docs/subagent-live.md §3.5): `live_turn`
/// restores the generation, so the stream and the chip resume into its feed.
#[test]
fn returning_to_the_running_chat_resumes_its_generation() {
    let mut s = ChatScreen::new();
    let chat = Uuid::new_v4();
    let generation = Uuid::new_v4();
    s.set_child_view(None);
    s.activate_chat(
        chat,
        "Чат".into(),
        &[Message::user("вопрос")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.set_live_turn(Some(Box::new(crate::entities::live_turn::LiveTurn {
        role: MessageRole::Assistant,
        turn: generation,
        stream: generation,
        partial: Some(crate::entities::live_turn::LivePartial {
            text: "Смотрю".into(),
            thoughts: "план".into(),
            tools: vec![
                crate::entities::live_turn::LiveTool {
                    call_id: "c1".into(),
                    name: "web_search".into(),
                    arguments: "{}".into(),
                    result: Some(("ок".into(), 0)),
                },
                crate::entities::live_turn::LiveTool {
                    call_id: "c2".into(),
                    name: "call_subagent".into(),
                    arguments: "{}".into(),
                    result: None,
                },
            ],
        }),
        continues: false,
        background: false,
    })));
    assert!(s.generating);
    // The seed: one streaming bubble with the text, the thoughts and both
    // cards — the answered one complete, the other still running.
    let bubble = s.feed.last().unwrap();
    assert!(bubble.streaming);
    assert_eq!(bubble.text, "Смотрю");
    assert_eq!(bubble.thoughts, "план");
    assert_eq!(bubble.tools.len(), 2);
    assert!(!bubble.tools[0].running && bubble.tools[0].result == "ок");
    assert!(bubble.tools[1].running);
    // …and the rest of the stream continues into it: the card completes in
    // place, the text goes on.
    s.push_tool_call(
        generation,
        "c2".into(),
        "call_subagent".into(),
        "{}".into(),
        "итог".into(),
        0,
    );
    assert!(!s.feed.last().unwrap().tools[1].running);
    s.push_chunk(generation, "продолжение");
    assert!(s.feed.iter().any(|m| m.text.contains("продолжение")));
    s.finish_generation(generation, FinishReason::Stop, false);
    assert!(!s.generating);
}

/// The sub-agent chip (spec §9.3.2): worded from the raw progress, the tool
/// named when inside one, composing with the background tasks, cleared by
/// the run's end and by the turn's end, and dropped for a stale generation.
#[test]
fn the_subagent_chip_follows_the_run_and_cannot_outlive_the_turn() {
    use crate::entities::subagent::SubagentProgress;
    let mut s = ChatScreen::new();
    let gen_id = Uuid::new_v4();
    let run = Uuid::new_v4();
    s.begin_generation(gen_id, None);
    let at = |round: u32, tool: Option<&str>| {
        Some(SubagentProgress {
            kind: crate::entities::subagent::RunProgressKind::Subagent,
            name: "Критик".into(),
            round,
            tool: tool.map(str::to_string),
        })
    };

    s.set_subagent_progress(gen_id, run, at(1, None));
    let hint = s.background_hint().expect("the chip must be shown");
    assert!(hint.contains("Критик") && hint.contains('1'), "{hint}");
    s.set_subagent_progress(gen_id, run, at(2, Some("web_search")));
    let hint = s.background_hint().unwrap();
    assert!(hint.contains("web_search") && hint.contains('2'), "{hint}");

    s.set_reflecting(true);
    let hint = s.background_hint().unwrap();
    assert!(
        hint.contains(s.loc().t("ui.chat.bg.reflect")) && hint.contains("Критик"),
        "{hint}"
    );

    // The run ended; the turn goes on.
    s.set_subagent_progress(gen_id, run, None);
    assert!(!s.background_hint().unwrap().contains("Критик"));

    // The turn ends with a run still reported — the chip goes with it.
    s.set_subagent_progress(gen_id, run, at(3, None));
    s.finish_generation(gen_id, FinishReason::Cancelled, false);
    assert!(!s.background_hint().unwrap().contains("Критик"));

    // A stale generation's chip is dropped.
    s.begin_generation(Uuid::new_v4(), None);
    s.set_subagent_progress(gen_id, run, at(1, None));
    assert!(!s.background_hint().unwrap().contains("Критик"));
}

/// A chip from a turn the user has already cancelled must not appear on the next
/// one — the same staleness rule every streamed event follows (spec §4.4).
#[test]
fn a_retry_chip_from_a_stale_generation_is_dropped() {
    let mut s = ChatScreen::new();
    let current = Uuid::new_v4();
    s.begin_generation(current, None);

    s.set_retrying(Uuid::new_v4(), 2, 3, 9);
    assert_eq!(
        s.background_hint(),
        None,
        "a chip for another generation must be ignored"
    );
}

// ---------- the quit commands (`/exit`, `/quit`, spec §11.7) ----------

/// Both spellings quit from the input box — the third route out, for terminals
/// that keep `Ctrl+Q` and `F10` for themselves.
#[test]
fn exit_commands_quit_from_the_input_box() {
    for cmd in crate::features::exit_command::ALIASES {
        let mut s = ChatScreen::new();
        type_str(&mut s, cmd);
        assert_eq!(
            s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Some(ChatIntent::Quit),
            "{cmd}"
        );
        // The command must not survive as the chat's draft: it is cleared here,
        // and `app::runtime::run_loop` flushes this last state on its way out.
        assert!(s.input.is_empty(), "{cmd} left text in the box");
        assert!(
            s.take_dirty_draft().is_some_and(|d| d.is_empty()),
            "{cmd} must hand an empty draft back for saving"
        );
    }
}

/// Quitting during generation works, exactly as `Ctrl+Q`/`F10` do — the command
/// is checked before the `generating` gate that holds back ordinary messages.
#[test]
fn exit_command_quits_while_generating() {
    let mut s = ChatScreen::new();
    s.begin_generation(gen_id(), None);
    type_str(&mut s, "/exit");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::Quit)
    );

    // The control: an ordinary message IS held back while generating, so the
    // assertion above is about the command and not about a missing gate.
    let mut s = ChatScreen::new();
    s.begin_generation(gen_id(), None);
    type_str(&mut s, "/exit please");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        None
    );
}

/// A mistyped quit leaves a note instead of quitting — and instead of going out
/// to the model, which is what an unrecognized `/…` line would do.
#[test]
fn a_mistyped_quit_command_notes_and_does_not_send() {
    let mut s = ChatScreen::new();
    type_str(&mut s, "/quit now");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        None,
        "a malformed command is neither sent nor obeyed"
    );
    let note = s
        .feed
        .iter()
        .rev()
        .find(|m| m.role == FeedRole::Note)
        .expect("a note explaining the syntax");
    // The note has to close the door (docs/lessons.md §4): it names the route
    // that does work, not only the mistake.
    assert!(note.text.contains("/quit"), "{}", note.text);
    assert!(note.text.contains("Ctrl+Q"), "{}", note.text);
}

/// The words themselves are ordinary things to say to a model, and a longer
/// command that merely starts with one is not a quit command either.
#[test]
fn text_that_only_resembles_a_quit_command_is_sent() {
    for text in ["exit", "how do I quit vim?", "/exits are closed"] {
        let mut s = ChatScreen::new();
        type_str(&mut s, text);
        assert_eq!(
            s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
            Some(ChatIntent::Send(text.to_string())),
            "{text}"
        );
    }
}

// ---------- `chat://` references (spec §11.3) ----------

/// A chat card for the address book the screen keeps.
fn card(id: Uuid, profile: Uuid, title: &str) -> ChatSummary {
    let mut c = ChatSummary::fixture(title);
    c.id = id;
    c.profile_id = profile;
    c.message_count = 1;
    c
}

/// Puts `s` on `here` with `others` also in the list, all of one profile, and
/// an assistant reply citing every id in `cited`.
fn screen_citing(here: Uuid, others: &[Uuid], cited: &[Uuid]) -> ChatScreen {
    let profile = Uuid::new_v4();
    let mut s = ChatScreen::new();
    let mut list = vec![card(here, profile, "Текущий")];
    list.extend(
        others
            .iter()
            .enumerate()
            .map(|(i, id)| card(*id, profile, &format!("Прошлый {i}"))),
    );
    let text = cited
        .iter()
        .map(|id| crate::features::chat_links::uri(*id))
        .collect::<Vec<_>>()
        .join(" и ");
    s.activate_chat(
        here,
        "Текущий".into(),
        &[Message::assistant(format!("см. {text}"))],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    // After activation, as it arrives in practice: the orchestrator emits the
    // list on its own schedule.
    s.set_chat_list(list);
    s
}

/// The cache the picker reads is only built by a render, so every test that
/// asks for references draws a frame first — the same constraint the jump obeys.
fn draw(s: &mut ChatScreen) {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut term = Terminal::new(TestBackend::new(60, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
}

/// `Ctrl+L` opens the picker on the cited conversation, and `Enter` follows it.
#[test]
fn ctrl_l_follows_a_cited_conversation() {
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    draw(&mut s);

    assert_eq!(s.handle_key(ctrl('l')), None, "the picker opens in place");
    assert!(s.chat_links.is_some());
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::OpenChatLink(other))
    );
    assert!(s.chat_links.is_none(), "the picker closes on a pick");
}

/// Nothing to follow is not an empty list — it says what a reference looks
/// like (docs/lessons.md §4).
#[test]
fn ctrl_l_with_no_references_explains_instead_of_opening() {
    let mut s = screen_citing(gen_id(), &[], &[]);
    draw(&mut s);

    assert_eq!(s.handle_key(ctrl('l')), None);
    assert!(s.chat_links.is_none(), "an empty popup is not opened");
    let note = s
        .feed
        .iter()
        .rev()
        .find(|m| m.role == FeedRole::Note)
        .expect("a note about references");
    assert!(note.text.contains("chat://"), "{}", note.text);
}

/// A reference back to the open conversation is listed (the model wrote it)
/// but following it says where you already are instead of switching.
#[test]
fn a_reference_to_the_open_chat_says_so() {
    let here = gen_id();
    let mut s = screen_citing(here, &[], &[here]);
    draw(&mut s);

    s.handle_key(ctrl('l'));
    assert!(s.chat_links.is_some(), "the open chat is still offered");
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        None,
        "no switch to the chat we are on"
    );
    let note = s
        .feed
        .iter()
        .rev()
        .find(|m| m.role == FeedRole::Note)
        .expect("a note saying we are already here");
    assert!(!note.text.is_empty());
}

/// The profile boundary (spec §9.5) holds in the feed too: an address for
/// another companion's conversation resolves to nothing, so it is neither
/// drawn as a link nor offered.
#[test]
fn another_profiles_conversation_is_not_a_reference() {
    let (here, foreign) = (gen_id(), gen_id());
    let mut s = ChatScreen::new();
    s.activate_chat(
        here,
        "Текущий".into(),
        &[Message::assistant(format!(
            "см. {}",
            crate::features::chat_links::uri(foreign)
        ))],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.set_chat_list(vec![
        card(here, Uuid::new_v4(), "Текущий"),
        card(foreign, Uuid::new_v4(), "Чужой профиль"),
    ]);
    draw(&mut s);

    assert!(s.feed_view.chat_links().is_empty());
    assert_eq!(s.handle_key(ctrl('l')), None);
    assert!(s.chat_links.is_none());
}

/// Switching chats must not leave the previous conversation's picker open.
#[test]
fn switching_chats_closes_the_picker() {
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    draw(&mut s);
    s.handle_key(ctrl('l'));
    assert!(s.chat_links.is_some());

    s.activate_chat(
        other,
        "Прошлый".into(),
        &[Message::user("привет")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(s.chat_links.is_none());
}

/// A left click as the terminal reports it: the press, then the release at
/// the same cell. The press answers nothing — a click is known only on the
/// release (research F8) — and the release's answer is returned.
fn click(s: &mut ChatScreen, column: u16, row: u16) -> Option<ChatIntent> {
    use ratatui::crossterm::event::MouseButton;
    assert_eq!(
        s.handle_mouse(mouse_at(
            MouseEventKind::Down(MouseButton::Left),
            column,
            row
        )),
        None,
        "a press follows nothing"
    );
    s.handle_mouse(mouse_at(MouseEventKind::Up(MouseButton::Left), column, row))
}

/// Stage 2 (spec §11.3): a left click on a drawn `chat://` address follows it
/// — on the release (research F8) — and a click a column past it is ordinary
/// feed again.
#[test]
fn a_click_on_a_chat_reference_opens_that_conversation() {
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    draw(&mut s);
    let at = s
        .feed_view
        .link_hit_for_test(0)
        .expect("the address is drawn");

    assert_eq!(
        click(&mut s, at.0, at.1),
        Some(ChatIntent::OpenChatLink(other))
    );
    assert_eq!(
        click(&mut s, at.2, at.1),
        None,
        "the cell past the address is not the address"
    );
}

/// A drag that starts on an address is not a click: its release follows
/// nothing, so that once the feed has a selection the drag can select the
/// address instead (research F8). Nor does a release with no press before it
/// — the press landed while the terminal still had the mouse.
#[test]
fn a_drag_from_a_chat_reference_does_not_follow_it() {
    use ratatui::crossterm::event::MouseButton;
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    draw(&mut s);
    let at = s
        .feed_view
        .link_hit_for_test(0)
        .expect("the address is drawn");
    let left = MouseButton::Left;

    assert_eq!(
        s.handle_mouse(mouse_at(MouseEventKind::Down(left), at.0, at.1)),
        None
    );
    assert_eq!(
        s.handle_mouse(mouse_at(MouseEventKind::Drag(left), at.0 + 1, at.1)),
        None
    );
    assert_eq!(
        s.handle_mouse(mouse_at(MouseEventKind::Drag(left), at.0, at.1)),
        None,
        "back on the cell it started from"
    );
    assert_eq!(
        s.handle_mouse(mouse_at(MouseEventKind::Up(left), at.0, at.1)),
        None,
        "the end of a drag is not a click"
    );
    assert_eq!(
        s.handle_mouse(mouse_at(MouseEventKind::Up(left), at.0, at.1)),
        None,
        "a release with no press of its own"
    );
    // The right and the middle button do nothing (research F3).
    for button in [MouseButton::Right, MouseButton::Middle] {
        assert_eq!(
            s.handle_mouse(mouse_at(MouseEventKind::Down(button), at.0, at.1)),
            None
        );
        assert_eq!(
            s.handle_mouse(mouse_at(MouseEventKind::Up(button), at.0, at.1)),
            None
        );
    }
    // And a click after all that still follows it.
    assert_eq!(
        click(&mut s, at.0, at.1),
        Some(ChatIntent::OpenChatLink(other))
    );
}

/// Clicking a reference back to the open conversation says so rather than
/// switching — the same rule (and wording) the picker follows.
#[test]
fn clicking_a_reference_to_the_open_chat_says_so() {
    let here = gen_id();
    let mut s = screen_citing(here, &[], &[here]);
    draw(&mut s);
    let at = s
        .feed_view
        .link_hit_for_test(0)
        .expect("the address is drawn");

    assert_eq!(click(&mut s, at.0, at.1), None);
    assert!(
        s.feed
            .iter()
            .rev()
            .any(|m| m.role == FeedRole::Note && !m.text.is_empty()),
        "a note instead of a silent no-op"
    );
}

/// The click must not reach the feed while an overlay owns the screen — and the
/// reference picker is now one of them.
#[test]
fn a_click_is_ignored_while_the_picker_is_open() {
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    draw(&mut s);
    let at = s
        .feed_view
        .link_hit_for_test(0)
        .expect("the address is drawn");
    s.handle_key(ctrl('l'));
    assert!(s.chat_links.is_some());

    assert_eq!(click(&mut s, at.0, at.1), None);
}

// ---------- typed routes for the chords (docs/history/command-only-control.md) ----------

use crate::features::ui_command::{self, Arity, UiCommand};

/// A chat screen driven the way a user drives it — type a line, press `Enter` —
/// with the state the typed routes need: an open chat, two profiles and a
/// settings snapshot.
///
/// A harness rather than a prologue per test: six tests spelling out the same
/// four setup lines is the sliding self-duplication the gate keeps catching
/// (docs/lessons.md §2, where the previous recurrence was exactly this shape).
struct Cmd {
    s: ChatScreen,
    chat: Uuid,
}

impl Cmd {
    /// A furnished screen: the common case. The ids are **fixed** rather than
    /// fresh, so two screens built here are genuinely identical — the
    /// command-versus-chord comparison below is between two of them, and random
    /// ids would make every intent that carries one differ.
    fn new() -> Self {
        let mut s = ChatScreen::new();
        let chat = Uuid::from_u128(1);
        s.activate_chat(
            chat,
            "Про космос".into(),
            &[Message::user("привет")],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        s.set_profile_list(vec![
            ProfileSummary {
                id: Uuid::from_u128(2),
                name: "Гайя".into(),
            },
            ProfileSummary {
                id: Uuid::from_u128(3),
                name: "Гелиос".into(),
            },
        ]);
        s.set_settings(
            AppConfig::default(),
            vec![Profile::new("P", "sys")],
            Vec::new(),
            Default::default(),
            Vec::new(),
        );
        Self { s, chat }
    }

    /// A bare screen: no chat, no profiles, no settings snapshot yet — the state
    /// the app is in for the first moments after launch.
    fn bare() -> Self {
        Self {
            s: ChatScreen::new(),
            chat: Uuid::nil(),
        }
    }

    /// Types a command line and presses `Enter`.
    fn run(&mut self, line: &str) -> Option<ChatIntent> {
        type_str(&mut self.s, line);
        self.s
            .handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
    }

    /// The same with the list of names closed first: `Enter` on the beginning of a name
    /// completes it otherwise (docs/research/command-completion.md §3.4), and what the
    /// command itself makes of a beginning is what is asked here.
    fn run_as_typed(&mut self, line: &str) -> Option<ChatIntent> {
        type_str(&mut self.s, line);
        self.key(KeyCode::Esc);
        self.key(KeyCode::Enter)
    }

    fn ctrl(&mut self, c: char) -> Option<ChatIntent> {
        self.s
            .handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
    }

    fn key(&mut self, code: KeyCode) -> Option<ChatIntent> {
        self.s.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    /// The last note in the feed (the answer a refused command leaves).
    fn last_note(&self) -> String {
        self.s
            .feed
            .iter()
            .rev()
            .find(|m| m.role == FeedRole::Note)
            .map(|m| m.text.clone())
            .unwrap_or_default()
    }
}

/// The heart of the track: a command reaches the action through the very
/// handler its chord uses, so the two cannot grow two behaviours. Each pair is
/// run on two identical screens and must produce the same intent — and, where
/// the effect is in-screen rather than an intent, the same visible state.
#[test]
fn every_command_agrees_with_the_chord_it_mirrors() {
    let ctrl_pairs = [
        ("/settings", 'p'),
        ("/regen", 'r'),
        ("/takeback", 'e'),
        ("/new", 'n'),
        ("/thoughts", 't'),
        ("/toolcalls", 'o'),
        ("/links", 'l'),
    ];
    for (line, chord) in ctrl_pairs {
        let (mut typed, mut pressed) = (Cmd::new(), Cmd::new());
        assert_eq!(
            typed.run(line),
            pressed.ctrl(chord),
            "{line} and Ctrl+{chord} disagree"
        );
    }
    // The function keys, and `Esc` for the chat list.
    for (line, code) in [
        ("/self", KeyCode::F(3)),
        ("/copy", KeyCode::F(5)),
        ("/chats", KeyCode::Esc),
    ] {
        let (mut typed, mut pressed) = (Cmd::new(), Cmd::new());
        assert_eq!(
            typed.run(line),
            pressed.key(code),
            "{line} and {code:?} disagree"
        );
    }
    // `/help` has no chord to compare against: `F1` never reaches the screen
    // (the runtime routes it above every screen and owns the overlay), and the
    // chat's `?` is gone — so the typed route is checked against the intent the
    // runtime opens the overlay on.
    let mut typed = Cmd::new();
    assert_eq!(typed.run("/help"), Some(ChatIntent::OpenHelp));
    // In-screen effects have no intent to compare, so compare the state each
    // route leaves behind.
    let (mut typed, mut pressed) = (Cmd::new(), Cmd::new());
    assert_eq!(typed.run("/emoji"), None);
    pressed.ctrl('b');
    assert_eq!(typed.s.emoji.is_some(), pressed.s.emoji.is_some());
    let (mut typed, mut pressed) = (Cmd::new(), Cmd::new());
    assert_eq!(typed.run("/find"), None);
    pressed.ctrl('f');
    assert_eq!(typed.s.search.is_some(), pressed.s.search.is_some());
}

/// `/copy first|last [N]` (docs/research/block-fold-and-partial-copy.md §3.6):
/// the word in any case, N from 1, a bare word meaning one (F4); a zero, a
/// non-number, a second number and an unknown word are said, not sent.
#[test]
fn copy_takes_the_first_or_last_messages() {
    let mut c = Cmd::new();
    let id = c.chat;
    for (line, range) in [
        ("/copy last 3", CopyRange::Last(3)),
        ("/copy LAST 3", CopyRange::Last(3)),
        ("/copy first 2", CopyRange::First(2)),
        ("/copy last", CopyRange::Last(1)),
        ("/copy first", CopyRange::First(1)),
        ("/copy", CopyRange::All),
    ] {
        assert_eq!(
            c.run(line),
            Some(ChatIntent::CopyChat { id, range }),
            "{line}"
        );
    }
    for (line, said) in [
        ("/copy last 0", "«0»"),
        ("/copy first два", "«два»"),
        ("/copy last 2 3", "«2 3»"),
    ] {
        assert_eq!(c.run(line), None, "{line}");
        assert!(c.last_note().contains(said), "{line}: {}", c.last_note());
        assert!(c.s.input.is_empty(), "{line} stays in the box");
    }
    assert_eq!(c.run("/copy middle 2"), None);
    assert!(c.last_note().contains("middle"), "{}", c.last_note());
    let mut bare = Cmd::bare();
    assert_eq!(bare.run("/copy last 2"), None, "no chat, nothing to copy");
}

/// Every command clears the input box and hands an **empty** draft back, or the
/// next launch would greet the user with the command they typed (the `/exit`
/// trap, journal ui-input.md). Driven off the registry, so a new row is covered
/// the moment it is added.
#[test]
fn every_command_clears_the_box_and_the_draft() {
    for spec in ui_command::COMMANDS {
        let mut c = Cmd::new();
        let line = match spec.arity {
            Arity::Required => format!("{} что-нибудь", spec.aliases[0]),
            _ => spec.aliases[0].to_string(),
        };
        c.run(&line);
        // `/rename` bare deliberately hands the current title back for editing;
        // it is the one command whose answer IS text in the box.
        if spec.command == UiCommand::Rename {
            continue;
        }
        assert!(c.s.input.is_empty(), "{line} left text in the box");
        assert!(
            c.s.take_dirty_draft().is_some_and(|d| d.is_empty()),
            "{line} must hand an empty draft back for saving"
        );
    }
}

/// Every registry command is highlighted while it is being typed — including a
/// malformed one, which is a command and not prose. What the box shows and what
/// `Enter` does come from the same parser, so they cannot disagree.
#[test]
fn commands_are_highlighted_as_they_are_typed() {
    for spec in ui_command::COMMANDS {
        for alias in spec.aliases {
            let mut c = Cmd::new();
            type_str(&mut c.s, alias);
            assert!(c.s.input_is_command(), "{alias} is not highlighted");
            // …and with a stray argument, which is still a command.
            type_str(&mut c.s, " nonsense");
            assert!(
                c.s.input_is_command(),
                "{alias} with an argument is not highlighted"
            );
        }
    }
    // A longer word that merely starts with a command name is prose, exactly as
    // it is on `Enter`.
    for text in ["/settings2", "/newest", "how do I stop this?"] {
        let mut c = Cmd::new();
        type_str(&mut c.s, text);
        assert!(!c.s.input_is_command(), "{text} must stay plain text");
    }
}

/// A command blocked by state answers; a chord in the same state is silent. That
/// asymmetry is the point (docs/lessons.md §4) — and each note has to name a
/// route out, so the answer is not a dead end.
#[test]
fn a_blocked_command_says_so_and_names_a_route() {
    // Nothing is generating: `/stop` has nothing to cancel.
    let mut c = Cmd::new();
    assert_eq!(c.run("/stop"), None);
    assert!(!c.last_note().is_empty(), "/stop said nothing");

    // A turn is running: the destructive pair and impersonation are held back —
    // by the command, with an answer, where the chord just no-ops.
    for line in ["/regen", "/retry", "/takeback", "/impersonate"] {
        let mut c = Cmd::new();
        c.s.begin_generation(gen_id(), None);
        assert_eq!(c.run(line), None, "{line} must not fire mid-turn");
        let note = c.last_note();
        assert!(note.contains(line), "{line}: the note must name it: {note}");
        assert!(
            note.contains("/stop"),
            "{line}: the note must name the way out: {note}"
        );
    }

    // No chat open yet: the chat-scoped commands say so instead of doing nothing.
    for line in ["/copy", "/clone", "/rename Новое"] {
        let mut c = Cmd::bare();
        assert_eq!(c.run(line), None, "{line} without a chat");
        assert!(!c.last_note().is_empty(), "{line} said nothing");
    }

    // The settings snapshot has not arrived yet (the first moments after launch).
    let mut c = Cmd::bare();
    assert_eq!(c.run("/settings"), None);
    assert!(!c.last_note().is_empty(), "/settings said nothing");
}

/// `/stop` is the explicit half of `Esc`: it cancels a running turn, while
/// `/chats` is the other half and opens the list whatever the turn is doing.
#[test]
fn stop_cancels_a_turn_and_chats_never_does() {
    let mut c = Cmd::new();
    c.s.begin_generation(gen_id(), None);
    assert_eq!(c.run("/stop"), Some(ChatIntent::Cancel));

    let mut c = Cmd::new();
    c.s.begin_generation(gen_id(), None);
    assert_eq!(c.run("/chats"), Some(ChatIntent::OpenChatList));
    // The control: `Esc` in that same state cancels instead — which is the
    // overload the two commands exist to resolve.
    let mut c = Cmd::new();
    c.s.begin_generation(gen_id(), None);
    assert_eq!(c.key(KeyCode::Esc), Some(ChatIntent::Cancel));
}

/// The confirmation popup belongs to the operation, not to the key: with
/// `confirm_destructive_keys` on, a typed `/regen` opens it too, and the intent
/// is only issued on `Enter`.
#[test]
fn a_typed_takeback_honours_the_confirmation_setting() {
    for (line, expected) in [
        ("/regen", ChatIntent::RegenerateLast),
        ("/takeback", ChatIntent::DeleteLastExchange),
    ] {
        let mut c = Cmd::new();
        let mut cfg = AppConfig::default();
        cfg.interface.confirm_destructive_keys = true;
        c.s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
        assert_eq!(c.run(line), None, "{line} must ask first");
        assert!(c.s.confirm.is_some(), "{line} did not open the popup");
        assert_eq!(
            c.key(KeyCode::Enter),
            Some(expected),
            "{line} was not confirmed"
        );
    }
}

/// `/search <text>` goes straight to the message-level results screen — the
/// two-step journey (`Esc`, `Ctrl+F`, `Ctrl+G`) collapsed into one line. Bare, it
/// teaches its own syntax rather than opening an empty screen (fork F4).
#[test]
fn search_asks_the_orchestrator_and_bare_search_teaches_the_syntax() {
    let mut c = Cmd::new();
    assert_eq!(
        c.run("/search про космос"),
        Some(ChatIntent::SearchMessages {
            query: "про космос".into()
        })
    );

    let mut c = Cmd::new();
    assert_eq!(c.run("/search "), None);
    assert!(
        c.last_note().contains("/search"),
        "the usage line: {}",
        c.last_note()
    );
}

/// `/find <text>` seeds the in-feed query, so one line opens the search *and*
/// lands on a match.
#[test]
fn find_with_text_seeds_the_query() {
    let mut c = Cmd::new();
    assert_eq!(c.run("/find привет"), None);
    assert!(c.s.search.is_some(), "the search field is not open");
    assert_eq!(c.s.search_last, "привет");
}

/// `/rename <title>` renames the open chat. Bare, it hands the current title
/// back as an editable command line — the box is where a command is typed, so
/// the title is edited there rather than in a popup of its own.
#[test]
fn rename_takes_a_title_or_offers_the_current_one() {
    let mut c = Cmd::new();
    let chat = c.chat;
    assert_eq!(
        c.run("/rename Космос и мы"),
        Some(ChatIntent::RenameChat {
            id: chat,
            title: "Космос и мы".into()
        })
    );

    let mut c = Cmd::new();
    assert_eq!(c.run("/rename"), None);
    assert_eq!(c.s.input.text(), "/rename Про космос");
    // Pressing Enter on what it offered renames to the same title — a no-op
    // rename, not a crash and not a message going out to the model.
    let chat = c.chat;
    assert_eq!(
        c.s.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some(ChatIntent::RenameChat {
            id: chat,
            title: "Про космос".into()
        })
    );
}

/// A long title is stored whole — the two routes to a title agree that the cut
/// belongs to whichever surface draws it, in columns and with a marker
/// (spec §11.2, the user's decision of 2026-09-06).
#[test]
fn a_renamed_title_is_kept_whole() {
    let mut c = Cmd::new();
    let long = "я".repeat(140);
    let Some(ChatIntent::RenameChat { title, .. }) = c.run(&format!("/rename {long}")) else {
        panic!("expected a rename");
    };
    assert_eq!(title, long);
}

/// `/new <profile>`: an exact name, then an unambiguous prefix (fork F3). A miss
/// and an ambiguity both name the candidates and the bare-`/new` route.
#[test]
fn new_chat_resolves_a_profile_name_or_says_why_not() {
    let mut c = Cmd::new();
    let expected = c.s.profiles[0].id;
    assert_eq!(
        c.run("/new гайя"), // exact, case-insensitively
        Some(ChatIntent::NewChat {
            profile_id: Some(expected)
        })
    );

    let mut c = Cmd::new();
    let helios = c.s.profiles[1].id;
    assert_eq!(
        c.run_as_typed("/new гел"), // an unambiguous prefix
        Some(ChatIntent::NewChat {
            profile_id: Some(helios)
        })
    );

    // Ambiguous: both profile names share their first letter, so a one-letter
    // prefix matches them both — the note lists the candidates.
    let mut c = Cmd::new();
    assert_eq!(c.run_as_typed("/new г"), None);
    let note = c.last_note();
    assert!(note.contains("Гайя") && note.contains("Гелиос"), "{note}");
    assert!(note.contains("/new"), "the route back: {note}");

    // A miss: the note lists what there is.
    let mut c = Cmd::new();
    assert_eq!(c.run("/new Прометей"), None);
    let note = c.last_note();
    assert!(note.contains("Гайя"), "{note}");

    // Bare `/new` with several profiles opens the picker, exactly as `Ctrl+N`.
    let mut c = Cmd::new();
    assert_eq!(c.run("/new"), None);
    assert!(c.s.profile_overlay.is_some(), "the picker did not open");
}

/// The registry does not swallow ordinary text: a message that merely looks like
/// a command still goes out to the model.
#[test]
fn text_that_only_resembles_a_command_is_sent() {
    for text in ["/settings2", "how do I /stop it?", "стоп"] {
        let mut c = Cmd::new();
        assert_eq!(
            c.run(text),
            Some(ChatIntent::Send(text.into())),
            "{text} must go out as a message"
        );
    }
}

/// Every registry command is answered by the screen — no row can be added
/// without deciding what it does. A command that neither returns an intent nor
/// changes anything visible would be exactly the silence this track exists to
/// remove.
#[test]
fn no_command_is_a_silent_no_op() {
    for spec in ui_command::COMMANDS {
        let mut c = Cmd::new();
        let line = match spec.arity {
            Arity::Required => format!("{} космос", spec.aliases[0]),
            _ => spec.aliases[0].to_string(),
        };
        let intent = c.run(&line);
        let visible = c.s.emoji.is_some()
            || c.s.search.is_some()
            || c.s.profile_overlay.is_some()
            || c.s.chat_links.is_some()
            || !c.last_note().is_empty()
            || !c.s.input.is_empty()
            // `/mouse` flips the session's capture, which the runtime applies
            // and the status bar names — no intent of its own any more.
            || c.s.mouse_capture();
        assert!(
            intent.is_some() || visible,
            "{:?} ({line}) did nothing at all",
            spec.command
        );
    }
}

/// A modal owns the keyboard while it is open, so a command typed "through" one
/// cannot fire. This pins the routing order rather than the commands themselves.
/// The in-feed search field stands in for any chat-owned modal (the help
/// dialog, which this test used to open, is the runtime's overlay now — its
/// modality is pinned in the runtime's tests): it owns every typed character,
/// so the command line lands in the query, never in the parser.
#[test]
fn commands_do_not_fire_through_a_modal() {
    let mut c = Cmd::new();
    c.s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    assert!(c.s.search.is_some());
    assert_eq!(c.run("/settings"), None, "a modal must keep the keyboard");
    assert!(c.s.search.is_some(), "the search field closed unexpectedly");
    assert!(
        c.s.input.is_empty(),
        "the command line leaked into the input box"
    );
}

/// The registry's `UiCommand` variants are all reachable from the table — a
/// variant nobody can type would be dead weight, and one claimed twice would
/// shadow the second row.
#[test]
fn every_ui_command_variant_has_exactly_one_row() {
    let mut seen: Vec<UiCommand> = Vec::new();
    for spec in ui_command::COMMANDS {
        assert!(
            !seen.contains(&spec.command),
            "{:?} has two rows",
            spec.command
        );
        seen.push(spec.command);
    }
    assert_eq!(seen.len(), ui_command::COMMANDS.len());
}

// ---------- stage 2: the screens' own leftovers (/profile, /self clear) ----------

/// `/profile list` answers from the snapshot the screen already holds, and marks
/// the open chat's own profile — the question behind it is usually "which one am
/// I talking to?".
#[test]
fn profile_list_names_them_and_marks_the_active_one() {
    let mut c = Cmd::new();
    // The open chat belongs to the first profile.
    c.s.set_chat_list(vec![card(c.chat, Uuid::from_u128(2), "Про космос")]);
    assert_eq!(c.run("/profile list"), None);
    let note = c.last_note();
    assert!(note.contains("Гайя") && note.contains("Гелиос"), "{note}");
    let marker = c.s.palette.glyphs().title_marker;
    assert!(
        note.contains(&format!("{marker} Гайя")),
        "the open chat's profile is not marked: {note}"
    );
    assert!(
        !note.contains(&format!("{marker} Гелиос")),
        "only one profile is the active one: {note}"
    );
}

/// `/profile new` creates through the same command the settings screen's
/// `Ctrl+N` sends, with the same default name; a given name is used verbatim.
/// The persona stays empty either way — that is the settings screen's job, and
/// the orchestrator's notice is what says so.
#[test]
fn profile_new_matches_the_settings_screen_default() {
    let mut c = Cmd::new();
    let default_name = c.s.loc.t("ui.settings.new_profile_name").to_string();
    assert_eq!(
        c.run("/profile new"),
        Some(ChatIntent::CreateProfile { name: default_name })
    );

    let mut c = Cmd::new();
    assert_eq!(
        c.run("/profile new Дневной помощник"),
        Some(ChatIntent::CreateProfile {
            name: "Дневной помощник".into()
        })
    );
}

/// Deleting a profile **always** asks, unlike the key it mirrors: a typed name
/// can resolve to a profile the user did not picture, where the settings screen
/// shows the row it is about to delete. The question names the profile and how
/// many conversations go with it.
#[test]
fn profile_delete_always_confirms_and_names_what_goes() {
    let mut c = Cmd::new();
    c.s.set_chat_list(vec![
        card(c.chat, Uuid::from_u128(2), "Про космос"),
        card(Uuid::from_u128(9), Uuid::from_u128(2), "Второй"),
    ]);
    // The setting that gates the two chat-level keys is OFF here — this popup
    // is not governed by it.
    assert!(!c.s.confirm_destructive);
    assert_eq!(c.run("/profile delete Гайя"), None, "it must ask first");
    let text = confirm_popup_text(&mut c.s);
    assert!(text.contains("Гайя"), "the profile is named: {text}");
    assert!(text.contains('2'), "the chat count is stated: {text}");
    // Answering yes sends the same command `Ctrl+D` sends.
    assert_eq!(
        c.key(KeyCode::Enter),
        Some(ChatIntent::DeleteProfile(Uuid::from_u128(2)))
    );

    // …and `Esc` answers no: nothing is sent and the popup closes.
    let mut c = Cmd::new();
    c.run("/profile delete Гайя");
    assert_eq!(c.key(KeyCode::Esc), None);
    assert!(c.s.confirm.is_none(), "the popup stayed open");
}

/// The last profile cannot go — there would be nothing to create chats from. The
/// orchestrator refuses too, but asking a question whose "yes" is then declined
/// is a worse way to say it.
#[test]
fn deleting_the_only_profile_is_refused_before_it_asks() {
    let mut c = Cmd::new();
    c.s.set_profile_list(vec![ProfileSummary {
        id: Uuid::from_u128(2),
        name: "Гайя".into(),
    }]);
    assert_eq!(c.run("/profile delete Гайя"), None);
    assert!(c.s.confirm.is_none(), "it must not ask");
    assert!(!c.last_note().is_empty(), "it said nothing");
    assert!(
        c.last_note().contains("/profile new"),
        "the note must name the way out: {}",
        c.last_note()
    );
}

/// A name that matches nothing or several profiles is answered by the **shared**
/// resolver, so `/profile delete` and `/new` agree on the prefix rule — but each
/// names the route that fits the command that was typed.
#[test]
fn profile_delete_uses_the_shared_name_resolver() {
    let mut c = Cmd::new();
    assert_eq!(
        c.run_as_typed("/profile delete гел"),
        None,
        "an unambiguous prefix"
    );
    assert!(
        matches!(&c.s.confirm, Some(ConfirmAction::DeleteProfile { name, .. }) if name == "Гелиос"),
        "the prefix must resolve like /new does"
    );

    let mut c = Cmd::new();
    assert_eq!(c.run_as_typed("/profile delete г"), None);
    assert!(c.s.confirm.is_none(), "an ambiguous name must not ask");
    let note = c.last_note();
    assert!(note.contains("Гайя") && note.contains("Гелиос"), "{note}");
    assert!(
        note.contains("/profile list"),
        "the route fits the typed command: {note}"
    );

    // The other caller keeps its own route.
    let mut c = Cmd::new();
    c.run_as_typed("/new г");
    assert!(
        c.last_note().contains("/new"),
        "/new keeps the picker route: {}",
        c.last_note()
    );
}

/// `/self clear` mirrors `Ctrl+K` twice in the self-model screen — a
/// confirmation there, a confirmation here — and reaches the same edit.
#[test]
fn self_clear_confirms_and_sends_the_same_edit() {
    let mut c = Cmd::new();
    assert_eq!(c.run("/self clear"), None, "it must ask first");
    assert!(c.s.confirm.is_some());
    assert_eq!(c.key(KeyCode::Enter), Some(ChatIntent::ClearSelfModel));

    // Bare `/self` still opens the screen — the subcommand did not shadow it.
    let mut c = Cmd::new();
    assert_eq!(c.run("/self"), Some(ChatIntent::OpenSelfModel));

    // An unknown word is reported by the parser, with the usage line.
    let mut c = Cmd::new();
    assert_eq!(c.run("/self wipe"), None);
    assert!(
        c.last_note().contains("/self"),
        "the usage line: {}",
        c.last_note()
    );

    // The model belongs to the active profile: with no chat open the
    // orchestrator would drop the edit, so the command says so instead.
    let mut c = Cmd::bare();
    assert_eq!(c.run("/self clear"), None);
    assert!(c.s.confirm.is_none(), "nothing to clear, nothing to ask");
    assert!(!c.last_note().is_empty(), "/self clear said nothing");
}

/// The stage-2 commands are highlighted while typed and never leak to the model,
/// exactly like the registry's.
#[test]
fn profile_commands_are_highlighted_and_never_sent() {
    for text in [
        "/profile",
        "/profile list",
        "/profile new Гайя",
        "/profile delete Гайя",
        "/profile renam x",
    ] {
        let mut c = Cmd::new();
        type_str(&mut c.s, text);
        assert!(c.s.input_is_command(), "{text} is not highlighted");
        let mut c = Cmd::new();
        assert!(
            !matches!(c.run(text), Some(ChatIntent::Send(_))),
            "{text} must not go out as a message"
        );
    }
    // Near-words stay prose.
    for text in ["/profiles", "/profile-new"] {
        let mut c = Cmd::new();
        type_str(&mut c.s, text);
        assert!(!c.s.input_is_command(), "{text} must stay plain text");
    }
}

/// Every command family the input chain dispatches is highlighted while it is
/// being typed. One line per family rather than per form: what this guards is
/// the *drift* between the dispatch chain in `submit` and the predicate the
/// renderer asks — `/project` was dispatched but not highlighted, so the command
/// worked and looked like prose the whole time it was typed.
#[test]
fn every_command_family_is_highlighted_as_it_is_typed() {
    for text in [
        "/rag list",
        "/reindex",
        "/compact",
        "/file attach x.txt",
        "/file view #1",
        "/file save #1 a.md",
        "/story",
        "/story save",
        "/project attach .",
        "/project status",
        "/project test-cmd cargo test",
        "/image list",
        "/tts off",
        "/settings",
        "/profile list",
        "/export md",
        "/exit",
    ] {
        let mut c = Cmd::new();
        type_str(&mut c.s, text);
        assert!(c.s.input_is_command(), "{text} is not highlighted");
        let mut c = Cmd::new();
        assert!(
            !matches!(c.run(text), Some(ChatIntent::Send(_))),
            "{text} must not go out as a message"
        );
    }
    // A malformed member of a family is still a command, not prose — the box and
    // `Enter` read it through the same parser.
    for text in ["/project", "/project nonsense", "/rag"] {
        let mut c = Cmd::new();
        type_str(&mut c.s, text);
        assert!(c.s.input_is_command(), "{text} is not highlighted");
    }
    // Near-words stay prose.
    for text in ["/projects", "/project-attach", "how do I attach a project?"] {
        let mut c = Cmd::new();
        type_str(&mut c.s, text);
        assert!(!c.s.input_is_command(), "{text} must stay plain text");
    }
}

/// The confirmation popup, rendered to text — the question has to be readable,
/// not merely present (the popup wraps at 56 columns).
fn confirm_popup_text(s: &mut ChatScreen) -> String {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer();
    let mut out = String::new();
    for y in buf.area.top()..buf.area.bottom() {
        for x in buf.area.left()..buf.area.right() {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

/// A sub-agent transcript opens read-only (spec §11.2, docs/research/subagent-chats.md
/// §3.8): the persona heads the feed as a system bubble, sending and every
/// chat-changing chord and command refuse with a note that names the parent,
/// the commands that make sense in a transcript still work, and a transcript's
/// `chat://` address resolves.
mod read_only_transcript {
    use super::*;
    use crate::entities::chat::{ChatSummary, ChildSummary};
    use crate::entities::subagent::ChildView;

    fn transcript() -> Cmd {
        let mut c = Cmd::new();
        let child = Uuid::from_u128(77);
        c.s.set_child_view(Some(ChildView {
            parent: c.chat,
            parent_title: "Про космос".into(),
            system_message: "Ты — критик.".into(),
        }));
        c.s.activate_chat(
            child,
            "Критик".into(),
            &[Message::user("Оцени X."), Message::assistant("X слаб.")],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        c.chat = child;
        c
    }

    #[test]
    fn opens_with_the_persona_as_a_system_bubble() {
        let c = transcript();
        assert!(c.s.read_only());
        assert_eq!(c.s.feed[0].role, FeedRole::System);
        assert_eq!(c.s.feed[0].text, "Ты — критик.");
        assert_eq!(c.s.feed[1].role, FeedRole::User);
        assert_eq!(c.s.feed.len(), 3);
        // A chat, by contrast, never shows its system message.
        let plain = Cmd::new();
        assert!(!plain.s.read_only());
        assert!(plain.s.feed.iter().all(|m| m.role != FeedRole::System));
    }

    #[test]
    fn sending_is_refused_with_a_note_and_the_text_stays() {
        let mut c = transcript();
        assert_eq!(c.run("привет"), None);
        let note = c.last_note();
        assert!(note.contains("Про космос"), "{note}");
        assert_eq!(c.s.input.text(), "привет", "the line is not swallowed");
    }

    #[test]
    fn chat_changing_chords_and_commands_refuse_with_the_note() {
        for ch in ['r', 'e', 'u'] {
            let mut c = transcript();
            assert_eq!(c.ctrl(ch), None, "Ctrl+{ch}");
            assert!(
                c.last_note().contains("Про космос"),
                "Ctrl+{ch} said nothing"
            );
            assert!(
                c.s.confirm.is_none(),
                "Ctrl+{ch} must not open a confirmation"
            );
        }
        for line in [
            "/regen",
            "/takeback",
            "/impersonate",
            "/clone",
            "/compact",
            "/file attach x.txt",
            "/story view",
            "/image attach x.png",
            "/project attach .",
        ] {
            let mut c = transcript();
            assert_eq!(c.run(line), None, "{line}");
            assert!(c.last_note().contains("Про космос"), "{line} said nothing");
            assert!(c.s.input.is_empty(), "{line} stays in the box");
        }
    }

    #[test]
    fn the_transcript_commands_still_work() {
        let mut c = transcript();
        let id = c.chat;
        assert_eq!(
            c.run("/copy"),
            Some(ChatIntent::CopyChat {
                id,
                range: CopyRange::All
            })
        );
        assert_eq!(
            c.run("/copy last 2"),
            Some(ChatIntent::CopyChat {
                id,
                range: CopyRange::Last(2)
            })
        );
        assert!(matches!(
            c.run("/rename Критик X"),
            Some(ChatIntent::RenameChat { id: r, title }) if r == id && title == "Критик X"
        ));
        assert!(matches!(
            c.run("/export md"),
            Some(ChatIntent::ExportChat { id: e, .. }) if e == id
        ));
        assert!(matches!(
            c.run("/search слаб"),
            Some(ChatIntent::SearchMessages { .. })
        ));
        assert_eq!(c.run("/chats"), Some(ChatIntent::OpenChatList));
        assert_eq!(c.key(KeyCode::Esc), Some(ChatIntent::OpenChatList));
    }

    #[test]
    fn status_and_input_title_say_read_only() {
        let c = transcript();
        let model = c.s.status_model(ChatChrome::at(40), None, None, None);
        assert!(model.read_only);
        assert!(
            !Cmd::new()
                .s
                .status_model(ChatChrome::at(40), None, None, None)
                .read_only
        );
    }

    #[test]
    fn a_transcript_address_resolves_from_the_list_snapshot() {
        let mut c = Cmd::new();
        let child_id = Uuid::from_u128(77);
        c.s.set_chat_list(vec![ChatSummary {
            id: c.chat,
            profile_id: Uuid::from_u128(2),
            title: "Про космос".into(),
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            message_count: 1,
            children: vec![ChildSummary {
                id: child_id,
                title: "Критик".into(),
                created_at: chrono::Utc::now(),
                finished_at: None,
                message_count: 2,
                outcome: None,
                running: false,
                background: false,
            }],
            children_expanded: false,
            unread: false,
        }]);
        let card = c.s.summary_card(child_id).expect("the transcript's card");
        assert_eq!(card.title, "Критик");
        assert_eq!(card.profile_id, Uuid::from_u128(2));
        assert!(c.s.feed_view.known_chats().contains(&child_id));
    }
}

/// The open transcript of a run out in the **background** (spec §9.3.2,
/// §11.2): the screen streams it like a turn child's, but there is no turn
/// behind it — `Esc` goes back to the list and leaves the run out, `F6` stops
/// it through the `/subagents stop` route, and both the key and its footer
/// hint exist only while the run streams.
mod background_transcript {
    use super::*;
    use crate::entities::chat::ChildSummary;
    use crate::entities::live_turn::{LivePartial, LiveTurn};
    use crate::entities::subagent::ChildView;

    const RUN: u128 = 77;
    const STREAM: u128 = 88;

    /// A streaming transcript under the open chat — a background run's when
    /// `background`, a turn child's otherwise. The list snapshot carries the
    /// run as `running` the way the orchestrator reports it, which is where
    /// the stop route resolves the id.
    fn streaming(background: bool) -> Cmd {
        let mut c = Cmd::new();
        let run = Uuid::from_u128(RUN);
        let mut chat = card(c.chat, Uuid::from_u128(2), "Про космос");
        chat.children = vec![ChildSummary {
            id: run,
            title: "Критик".into(),
            created_at: chrono::Utc::now(),
            finished_at: None,
            message_count: 1,
            outcome: None,
            running: true,
            background,
        }];
        chat.children_expanded = true;
        c.s.set_chat_list(vec![chat]);
        c.s.set_child_view(Some(ChildView {
            parent: c.chat,
            parent_title: "Про космос".into(),
            system_message: "Ты — критик.".into(),
        }));
        c.s.activate_chat(
            run,
            "Критик".into(),
            &[Message::user("Оцени X.")],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        c.s.set_live_turn(Some(Box::new(LiveTurn {
            turn: Uuid::new_v4(),
            stream: Uuid::from_u128(STREAM),
            role: MessageRole::Assistant,
            partial: Some(LivePartial::default()),
            continues: false,
            background,
        })));
        c.chat = run;
        c
    }

    #[test]
    fn esc_goes_back_and_f6_stops_the_run() {
        let mut c = streaming(true);
        assert!(c.s.generating, "the run's stream is live in this feed");
        let model = c.s.status_model(ChatChrome::at(40), None, None, None);
        assert!(model.background_run && model.read_only);
        assert_eq!(c.key(KeyCode::Esc), Some(ChatIntent::OpenChatList));
        assert_eq!(
            c.key(KeyCode::F(6)),
            Some(ChatIntent::StopSubagentRun {
                id: Uuid::from_u128(RUN)
            })
        );
        assert!(c.last_note().contains("Критик"), "{}", c.last_note());
    }

    #[test]
    fn once_the_run_ends_the_key_stops_nothing_and_the_hint_goes() {
        let mut c = streaming(true);
        c.s.finish_generation(Uuid::from_u128(STREAM), FinishReason::Cancelled, false);
        assert!(!c.s.generating);
        assert!(
            !c.s.status_model(ChatChrome::at(40), None, None, None)
                .background_run
        );
        assert_eq!(c.key(KeyCode::F(6)), None);
        assert_eq!(c.key(KeyCode::Esc), Some(ChatIntent::OpenChatList));
    }

    /// A turn child's transcript is the turn's: `Esc` cancels it, as on the
    /// parent, and the stop key is not there.
    #[test]
    fn a_turn_childs_transcript_keeps_esc_as_cancel_and_has_no_stop_key() {
        let mut c = streaming(false);
        assert!(c.s.generating);
        assert!(
            !c.s.status_model(ChatChrome::at(40), None, None, None)
                .background_run
        );
        assert_eq!(c.key(KeyCode::Esc), Some(ChatIntent::Cancel));
        assert_eq!(c.key(KeyCode::F(6)), None);
    }

    #[test]
    fn f6_on_a_chat_does_nothing_idle_or_generating() {
        let mut c = Cmd::new();
        assert_eq!(c.key(KeyCode::F(6)), None);
        c.s.begin_generation(gen_id(), None);
        assert!(
            !c.s.status_model(ChatChrome::at(40), None, None, None)
                .background_run
        );
        assert_eq!(c.key(KeyCode::F(6)), None);
        assert_eq!(c.key(KeyCode::Esc), Some(ChatIntent::Cancel));
    }

    /// The rendered footer says what the keys do here — `F6` and a
    /// navigation `Esc` — and drops the stop hint the moment the run ends
    /// (spec §11.2: an advertised key that is a no-op is worse than none).
    #[test]
    fn the_footer_advertises_f6_only_while_the_run_streams() {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut c = streaming(true);
        c.s.set_server_status(ready_statuses());
        let mut term = Terminal::new(TestBackend::new(160, 20)).unwrap();
        let text = |c: &mut Cmd, term: &mut Terminal<TestBackend>| {
            term.draw(|f| c.s.render(f)).unwrap();
            let buf = term.backend().buffer();
            (0..buf.area.height)
                .map(|y| {
                    (0..buf.area.width)
                        .map(|x| buf[(x, y)].symbol().to_string())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let live = text(&mut c, &mut term);
        assert!(live.contains("F6"), "{live}");
        assert!(
            live.contains(c.s.loc.t("ui.status.hotkey.stop_run")),
            "{live}"
        );
        assert!(
            !live.contains(c.s.loc.t("ui.status.hotkey.cancel")),
            "{live}"
        );
        c.s.finish_generation(Uuid::from_u128(STREAM), FinishReason::Stop, false);
        let ended = text(&mut c, &mut term);
        assert!(!ended.contains("F6"), "{ended}");
    }
}

/// Stage 3 of the command-only track (docs/history/commands-stage3.md): `/autotitle`,
/// the `/profile` text subcommands, and the `/impersonation` family.
mod stage3_commands {
    use super::*;
    use crate::features::profiles::ProfileEdit;
    use crate::shared::config::ImpersonationProfile;

    /// [`Cmd::new`] plus the state the stage-3 commands read: the open chat is
    /// in the list and belongs to a full profile the settings snapshot
    /// carries, and the config holds two personas — the first one linked.
    fn staffed() -> Cmd {
        let mut c = Cmd::new();
        let mut gaia = Profile::new("Гайя", "Ты — Гайя.");
        gaia.id = Uuid::from_u128(2);
        gaia.greeting = Some("Привет!".into());
        gaia.impersonation_profile_id = Some(Uuid::from_u128(10));
        let mut helios = Profile::new("Гелиос", "");
        helios.id = Uuid::from_u128(3);
        let cfg = AppConfig {
            impersonation_profiles: vec![
                ImpersonationProfile {
                    id: Uuid::from_u128(10),
                    name: "Владимир".into(),
                    system_message: "Ты — Владимир.".into(),
                },
                ImpersonationProfile {
                    id: Uuid::from_u128(11),
                    name: "Вера".into(),
                    system_message: String::new(),
                },
            ],
            ..Default::default()
        };
        c.s.set_settings(
            cfg,
            vec![gaia, helios],
            Vec::new(),
            Default::default(),
            Vec::new(),
        );
        c.s.set_chat_list(vec![card(c.chat, Uuid::from_u128(2), "Про космос")]);
        c
    }

    /// The same screen with the chat on the *other* profile — no greeting, an
    /// empty system message, no persona linked.
    fn staffed_on_helios() -> Cmd {
        let mut c = staffed();
        let chat = Uuid::from_u128(5);
        c.s.set_chat_list(vec![card(chat, Uuid::from_u128(3), "Второй")]);
        c.s.activate_chat(
            chat,
            "Второй".into(),
            &[],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        c.chat = chat;
        c
    }

    #[test]
    fn autotitle_asks_the_model_and_answers_without_a_chat() {
        let mut c = Cmd::new();
        let chat = c.chat;
        assert_eq!(c.run("/autotitle"), Some(ChatIntent::AutoTitleChat(chat)));
        // The task takes seconds; a silent wait would read as a refusal.
        assert!(!c.last_note().is_empty(), "/autotitle said nothing");

        let mut c = Cmd::bare();
        assert_eq!(c.run("/autotitle"), None);
        assert!(!c.last_note().is_empty(), "no-chat /autotitle said nothing");
    }

    #[test]
    fn profile_text_commands_edit_the_active_profile() {
        // Set / clear, both fields; the intent goes to the chat's profile and
        // the note names it.
        let cases: [(&str, ProfileEdit); 4] = [
            (
                "/profile system Ты — Гея 2.0.",
                ProfileEdit {
                    system_message: Some("Ты — Гея 2.0.".into()),
                    ..Default::default()
                },
            ),
            (
                "/profile system clear",
                ProfileEdit {
                    system_message: Some(String::new()),
                    ..Default::default()
                },
            ),
            (
                "/profile greeting Здравствуй!",
                ProfileEdit {
                    greeting: Some(Some("Здравствуй!".into())),
                    ..Default::default()
                },
            ),
            (
                "/profile greeting clear",
                ProfileEdit {
                    greeting: Some(None),
                    ..Default::default()
                },
            ),
        ];
        for (line, expected) in cases {
            let mut c = staffed();
            let Some(ChatIntent::UpdateProfile { id, edit }) = c.run(line) else {
                panic!("{line}: expected an UpdateProfile intent");
            };
            assert_eq!(id, Uuid::from_u128(2), "{line}: the chat's profile");
            assert_eq!(*edit, expected, "{line}");
            assert!(c.last_note().contains("Гайя"), "{line}: {}", c.last_note());
            assert!(c.s.input.is_empty(), "{line} left text in the box");
        }
    }

    #[test]
    fn bare_profile_text_prefills_the_current_value_or_teaches() {
        let mut c = staffed();
        assert_eq!(c.run("/profile system"), None);
        assert_eq!(c.s.input.text(), "/profile system Ты — Гайя.");

        let mut c = staffed();
        assert_eq!(c.run("/profile greeting"), None);
        assert_eq!(c.s.input.text(), "/profile greeting Привет!");

        // Nothing set: an empty prefill would teach nothing — the note names
        // the syntax that sets one instead.
        let mut c = staffed_on_helios();
        assert_eq!(c.run("/profile system"), None);
        let note = c.last_note();
        assert!(note.contains("/profile system"), "{note}");
        assert!(c.s.input.is_empty());

        let mut c = staffed_on_helios();
        assert_eq!(c.run("/profile greeting"), None);
        assert!(c.last_note().contains("/profile greeting"));
    }

    #[test]
    fn profile_text_without_a_chat_or_snapshot_answers() {
        let mut c = Cmd::bare();
        assert_eq!(c.run("/profile system Текст"), None);
        assert!(!c.last_note().is_empty(), "no-chat edit said nothing");

        // `Cmd::new` has no chat-list snapshot, so the profile is unknowable.
        let mut c = Cmd::new();
        assert_eq!(c.run("/profile greeting Текст"), None);
        assert!(!c.last_note().is_empty());
    }

    #[test]
    fn impersonation_list_marks_the_used_persona() {
        let mut c = staffed();
        assert_eq!(c.run("/impersonation list"), None);
        let note = c.last_note();
        let marker = c.s.palette.glyphs().title_marker;
        assert!(
            note.contains(&format!("{marker} Владимир")),
            "the linked persona is marked: {note}"
        );
        assert!(note.contains("Вера"), "{note}");

        // No personas at all → the route that creates one, not an empty list.
        let mut c = Cmd::new();
        assert_eq!(c.run("/impersonation list"), None);
        assert!(
            c.last_note().contains("/impersonation new"),
            "{}",
            c.last_note()
        );
    }

    #[test]
    fn impersonation_new_creates_and_names_the_next_steps() {
        let mut c = staffed();
        let Some(ChatIntent::UpdateConfig(config)) = c.run("/impersonation new Тень") else {
            panic!("expected an UpdateConfig intent");
        };
        let created = config.impersonation_profiles.last().unwrap();
        assert_eq!(config.impersonation_profiles.len(), 3);
        assert_eq!(created.name, "Тень");
        assert!(created.system_message.is_empty());
        let note = c.last_note();
        assert!(note.contains("/impersonation use"), "the next step: {note}");
        assert!(
            note.contains("/impersonation system"),
            "the next step: {note}"
        );

        // The default name — the settings screen's `Ctrl+N` one.
        let mut c = staffed();
        let Some(ChatIntent::UpdateConfig(config)) = c.run("/impersonation new") else {
            panic!("expected an UpdateConfig intent");
        };
        let name = &config.impersonation_profiles.last().unwrap().name;
        assert_eq!(name, c.s.loc.t("ui.settings.new_profile_name"));

        // Before the snapshot arrives, the command answers instead of acting.
        let mut c = Cmd::bare();
        assert_eq!(c.run("/impersonation new Тень"), None);
        assert!(!c.last_note().is_empty());
    }

    #[test]
    fn impersonation_delete_always_confirms_and_enter_commits() {
        let mut c = staffed();
        assert_eq!(c.run_as_typed("/impersonation delete Влад"), None);
        assert!(
            matches!(
                &c.s.confirm,
                Some(ConfirmAction::DeleteImpersonation { id, name })
                    if *id == Uuid::from_u128(10) && name == "Владимир"
            ),
            "the prefix resolves and the popup opens"
        );
        let Some(ChatIntent::UpdateConfig(config)) = c.key(KeyCode::Enter) else {
            panic!("Enter must commit the deletion");
        };
        let left: Vec<&str> = config
            .impersonation_profiles
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(left, ["Вера"]);
        assert!(c.last_note().contains("Владимир"), "{}", c.last_note());

        // Esc declines — nothing changes and nothing is sent.
        let mut c = staffed();
        assert_eq!(c.run("/impersonation delete Вера"), None);
        assert_eq!(c.key(KeyCode::Esc), None);
        assert!(c.s.confirm.is_none());
    }

    #[test]
    fn impersonation_use_links_and_default_unlinks() {
        let mut c = staffed();
        let Some(ChatIntent::UpdateProfile { id, edit }) = c.run("/impersonation use Вера")
        else {
            panic!("expected an UpdateProfile intent");
        };
        assert_eq!(id, Uuid::from_u128(2));
        assert_eq!(
            edit.impersonation_profile_id,
            Some(Some(Uuid::from_u128(11)))
        );

        let mut c = staffed();
        let Some(ChatIntent::UpdateProfile { edit, .. }) = c.run("/impersonation use default")
        else {
            panic!("expected an UpdateProfile intent");
        };
        assert_eq!(edit.impersonation_profile_id, Some(None));

        // A miss lists what there is and the route that shows it.
        let mut c = staffed();
        assert_eq!(c.run("/impersonation use Прометей"), None);
        let note = c.last_note();
        assert!(note.contains("Владимир") && note.contains("Вера"), "{note}");
        assert!(note.contains("/impersonation list"), "{note}");
    }

    #[test]
    fn impersonation_system_edits_the_linked_persona() {
        let mut c = staffed();
        let Some(ChatIntent::UpdateConfig(config)) = c.run("/impersonation system Новый текст")
        else {
            panic!("expected an UpdateConfig intent");
        };
        assert_eq!(
            config.impersonation_profiles[0].system_message,
            "Новый текст"
        );
        assert!(c.last_note().contains("Владимир"), "{}", c.last_note());

        // Bare — the current text comes back as an editable command line.
        let mut c = staffed();
        assert_eq!(c.run("/impersonation system"), None);
        assert_eq!(c.s.input.text(), "/impersonation system Ты — Владимир.");

        // `clear` empties it — impersonation falls back to the default text.
        let mut c = staffed();
        let Some(ChatIntent::UpdateConfig(config)) = c.run("/impersonation system clear") else {
            panic!("expected an UpdateConfig intent");
        };
        assert!(config.impersonation_profiles[0].system_message.is_empty());

        // No persona linked: the note names both routes that give the profile
        // one, instead of editing something invisible.
        let mut c = staffed_on_helios();
        assert_eq!(c.run("/impersonation system Текст"), None);
        let note = c.last_note();
        assert!(note.contains("/impersonation use"), "{note}");
        assert!(note.contains("/impersonation new"), "{note}");
    }

    /// The box and the highlighting: the family clears the box like every other
    /// command, and is colored as a command while typed — including malformed
    /// spellings, which are commands and not prose.
    #[test]
    fn impersonation_commands_clear_the_box_and_highlight() {
        for line in [
            "/impersonation list",
            "/impersonation new Тень",
            "/impersonation use Вера",
            "/impersonation system Текст",
            "/profile system Текст",
            "/profile greeting Текст",
        ] {
            let mut c = staffed();
            c.run(line);
            assert!(c.s.input.is_empty(), "{line} left text in the box");
            assert!(
                c.s.take_dirty_draft().is_some_and(|d| d.is_empty()),
                "{line} must hand an empty draft back"
            );
        }
        for text in [
            "/impersonation list",
            "/impersonation renam x",
            "/profile system",
            "/profile greeting clear",
        ] {
            let mut c = staffed();
            type_str(&mut c.s, text);
            assert!(c.s.input_is_command(), "{text} is not highlighted");
        }
        // Near-words stay prose, exactly as they are on Enter.
        let mut c = staffed();
        type_str(&mut c.s, "/impersonations list");
        assert!(!c.s.input_is_command());
    }

    /// `/system` edits the open chat's own system message (spec §10): every
    /// form becomes the orchestrator's intent — the screen does not hold the
    /// text — and the box is left empty for the answer to land in.
    #[test]
    fn system_command_edits_the_open_chat() {
        use crate::features::profile_command::ChatSystemEdit;
        for (line, expected) in [
            ("/system", ChatSystemEdit::Show),
            ("/system reset", ChatSystemEdit::Reset),
            ("/system CLEAR", ChatSystemEdit::Clear),
            (
                "/system Ты — Гея.\nОтвечай кратко.",
                ChatSystemEdit::Set("Ты — Гея.\nОтвечай кратко.".into()),
            ),
        ] {
            let mut c = staffed();
            assert_eq!(
                c.run(line),
                Some(ChatIntent::ChatSystem(expected)),
                "{line}"
            );
            assert!(c.s.input.is_empty(), "{line} left text in the box");
        }
    }

    /// The refusals the screen can see end with a route: no chat open, and a
    /// turn running — where showing the text is still allowed, since it
    /// changes nothing.
    #[test]
    fn system_command_refuses_without_a_chat_and_mid_turn() {
        use crate::features::profile_command::ChatSystemEdit;
        let mut c = Cmd::bare();
        assert_eq!(c.run("/system Текст"), None);
        assert!(c.last_note().contains("/new"), "{}", c.last_note());

        let mut c = staffed();
        c.s.generating = true;
        assert_eq!(c.run("/system Текст"), None);
        let note = c.last_note();
        assert!(
            note.contains("/system"),
            "the typed command is named: {note}"
        );
        assert_eq!(
            c.run("/system"),
            Some(ChatIntent::ChatSystem(ChatSystemEdit::Show)),
            "showing reads only, so a running turn does not stop it"
        );
    }
}

/// `/subagents` (spec §11.2): the chat list's `Ctrl+O` for the open chat —
/// flips the stored fold and answers **which way and where**, since the rows
/// it moves live on another screen.
mod subagents_command {
    use super::*;
    use crate::entities::chat::ChildSummary;
    use crate::entities::subagent::ChildView;
    use crate::entities::subagent::SubagentRun;

    /// [`Cmd::new`] with the open chat in the list snapshot, carrying one
    /// transcript and the given stored fold.
    fn with_transcript(expanded: bool) -> Cmd {
        let mut c = Cmd::new();
        let mut chat = card(c.chat, Uuid::from_u128(2), "Про космос");
        chat.children = vec![ChildSummary::of(&SubagentRun::fixture(
            "Критик",
            &["Оцени X.", "X слаб."],
        ))];
        chat.children_expanded = expanded;
        c.s.set_chat_list(vec![chat]);
        c
    }

    #[test]
    fn subagents_toggles_the_stored_fold_and_says_which_way() {
        let mut c = with_transcript(false);
        let chat = c.chat;
        assert_eq!(
            c.run("/subagents"),
            Some(ChatIntent::SetChildrenExpanded {
                id: chat,
                expanded: true
            })
        );
        assert_eq!(c.last_note(), c.s.loc.t("ui.cmd.subagents_expanded"));

        let mut c = with_transcript(true);
        let chat = c.chat;
        assert_eq!(
            c.run("/subagents"),
            Some(ChatIntent::SetChildrenExpanded {
                id: chat,
                expanded: false
            })
        );
        assert_eq!(c.last_note(), c.s.loc.t("ui.cmd.subagents_collapsed"));
        assert!(c.s.input.is_empty(), "the command must clear the box");
    }

    /// The two words set the state outright — the hand that knows what it
    /// wants without checking first. Idempotent: `expand` on an expanded chat
    /// still answers, and the orchestrator no-ops on the equal value.
    #[test]
    fn explicit_subcommands_set_the_state_outright() {
        let mut c = with_transcript(true);
        let chat = c.chat;
        assert_eq!(
            c.run("/subagents expand"),
            Some(ChatIntent::SetChildrenExpanded {
                id: chat,
                expanded: true
            })
        );
        assert_eq!(c.last_note(), c.s.loc.t("ui.cmd.subagents_expanded"));

        let mut c = with_transcript(false);
        let chat = c.chat;
        assert_eq!(
            c.run("/subagents collapse"),
            Some(ChatIntent::SetChildrenExpanded {
                id: chat,
                expanded: false
            })
        );
        // A word outside the set is the parser's to report, with the usage
        // line — not silence, and not a message sent to the model.
        let mut c = with_transcript(false);
        assert_eq!(c.run("/subagents wide"), None);
        let note = c.last_note();
        assert!(note.contains("wide"), "{note}");
        assert!(note.contains("/subagents"), "{note}");
    }

    #[test]
    fn subagents_works_from_an_open_transcript_and_folds_the_parent() {
        // Read-only refuses what would change the conversation; folding the
        // parent's list changes neither, so the typed route stays open — and
        // the state it flips is the parent's.
        let mut c = with_transcript(true);
        let parent = c.chat;
        let child = c.s.chats[0].children[0].id;
        c.s.set_child_view(Some(ChildView {
            parent,
            parent_title: "Про космос".into(),
            system_message: "Ты — критик.".into(),
        }));
        c.s.activate_chat(
            child,
            "Критик".into(),
            &[],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        c.chat = child;
        assert!(c.s.read_only());
        assert_eq!(
            c.run("/subagents"),
            Some(ChatIntent::SetChildrenExpanded {
                id: parent,
                expanded: false
            })
        );
    }

    #[test]
    fn subagents_without_transcripts_or_chat_answers() {
        // A chat with none: the note says where the rows come from, instead
        // of toggling something invisible (docs/lessons.md §4).
        let mut c = Cmd::new();
        c.s.set_chat_list(vec![card(c.chat, Uuid::from_u128(2), "Про космос")]);
        assert_eq!(c.run("/subagents"), None);
        assert_eq!(c.last_note(), c.s.loc.t("ui.cmd.subagents_none"));

        // Before the list snapshot arrives the answer is the same — the
        // screen knows of no transcripts to fold.
        let mut c = Cmd::new();
        assert_eq!(c.run("/subagents"), None);
        assert_eq!(c.last_note(), c.s.loc.t("ui.cmd.subagents_none"));

        // No chat at all.
        let mut c = Cmd::bare();
        assert_eq!(c.run("/subagents"), None);
        assert_eq!(c.last_note(), c.s.loc.t("ui.cmd.no_chat"));
    }
}

// ---------- /continue on the screen (spec §6.4) ----------

/// A continuation streams into the bubble it resumes: same bubble, no
/// separator, mid-word seam intact — the `"\n\n"` round-stitching must not
/// fire between the partial and its continuation.
#[test]
fn continuation_streams_into_the_resumed_bubble() {
    let mut s = ChatScreen::new();
    let id = Uuid::new_v4();
    let messages = vec![Message::user("вопрос"), Message::assistant("Нача")];
    s.activate_chat(
        id,
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let g = gen_id();
    s.begin_continuation(g, None);
    s.push_chunk(g, "ло");
    let assistants: Vec<_> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Assistant)
        .collect();
    assert_eq!(assistants.len(), 1, "no second bubble may open");
    assert_eq!(assistants[0].text, "Начало", "joined with no separator");
    assert!(assistants[0].streaming);
}

/// A note that landed after the partial (the "cut short" explanation) moves
/// above the resumed reply rather than splitting it: the bubble is re-opened
/// **past** the note, and the stream lands in the bubble, not the note.
#[test]
fn continuation_reopens_the_bubble_past_a_trailing_note() {
    let mut s = ChatScreen::new();
    let id = Uuid::new_v4();
    let messages = vec![Message::user("вопрос"), Message::assistant("Нача")];
    s.activate_chat(
        id,
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.push_note("ответ оборван");
    let g = gen_id();
    s.begin_continuation(g, None);
    s.push_chunk(g, "ло");
    let last = s.feed.last().unwrap();
    assert_eq!(last.role, FeedRole::Assistant);
    assert_eq!(last.text, "Начало");
    assert!(
        s.feed.iter().any(|m| m.role == FeedRole::Note),
        "the note stays, above the reply it described"
    );
}

/// The `Length` notes exist at all only since `/continue` made them actionable
/// (spec §6.4), and each names the route that works in the current mode
/// (fork F9): the resuming one when the mode can resume, the regenerating one
/// when it cannot.
#[test]
fn a_length_cut_gets_the_note_its_mode_deserves() {
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    for (continuable, key) in [
        (true, "ui.err.reply_truncated_continuable"),
        (false, "ui.err.reply_truncated"),
    ] {
        let mut s = ChatScreen::new();
        let g = gen_id();
        s.begin_generation(g, None);
        s.push_chunk(g, "полответа");
        s.finish_generation(g, FinishReason::Length, continuable);
        let last = s.feed.last().unwrap();
        assert_eq!(last.role, FeedRole::Note);
        assert_eq!(last.text, loc.t(key), "continuable={continuable}");
    }
}

/// A reply the provider's content filter stopped used to end with nothing on screen
/// saying so — the fragment read as a complete answer. It keeps the fragment and
/// gains one note, whatever `continuable` claims: resuming meets the same filter
/// (docs/research/content-filter-finish.md).
#[test]
fn a_filtered_reply_keeps_its_fragment_and_says_why() {
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    for continuable in [false, true] {
        let mut s = ChatScreen::new();
        let g = gen_id();
        s.begin_generation(g, None);
        s.push_chunk(g, "The first half");
        s.finish_generation(g, FinishReason::Filtered, continuable);
        let n = s.feed.len();
        assert_eq!(s.feed[n - 1].role, FeedRole::Note);
        assert_eq!(
            s.feed[n - 1].text,
            loc.t("ui.err.reply_filtered"),
            "continuable={continuable}"
        );
        assert_eq!(s.feed[n - 2].role, FeedRole::Assistant);
        assert_eq!(s.feed[n - 2].text, "The first half");
    }
}

/// The cancel note names `/continue` only when it would actually work.
#[test]
fn the_cancel_note_names_continue_only_when_it_works() {
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
    for (continuable, key) in [
        (true, "ui.chat.gen_cancelled_continuable"),
        (false, "ui.chat.gen_cancelled"),
    ] {
        let mut s = ChatScreen::new();
        let g = gen_id();
        s.begin_generation(g, None);
        s.push_chunk(g, "полотв");
        s.finish_generation(g, FinishReason::Cancelled, continuable);
        assert_eq!(
            s.feed.last().unwrap().text,
            loc.t(key),
            "continuable={continuable}"
        );
    }
}

/// A mid-continuation switch away and back: the rebuilt feed seeds the live
/// partial **into** the bubble being continued (`LiveTurn::continues`), not
/// into a bubble of its own.
#[test]
fn a_rebuild_mid_continuation_appends_the_partial_into_the_seed_bubble() {
    let mut s = ChatScreen::new();
    let id = Uuid::new_v4();
    let generation = gen_id();
    let messages = vec![Message::user("вопрос"), Message::assistant("Нача")];
    s.activate_chat(
        id,
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.set_live_turn(Some(Box::new(crate::entities::live_turn::LiveTurn {
        role: MessageRole::Assistant,
        turn: generation,
        stream: generation,
        partial: Some(crate::entities::live_turn::LivePartial {
            text: "ло".into(),
            thoughts: String::new(),
            tools: Vec::new(),
        }),
        continues: true,
        background: false,
    })));
    assert!(s.generating);
    let assistants: Vec<_> = s
        .feed
        .iter()
        .filter(|m| m.role == FeedRole::Assistant)
        .collect();
    assert_eq!(assistants.len(), 1, "the partial joins the seed bubble");
    assert_eq!(assistants[0].text, "Начало");
    assert!(assistants[0].streaming);
}

/// The title's caption in `external` mode: a name in settings wins, a blank
/// field falls back to what the engine said it is running
/// (`AppEvent::EngineModel`), and neither still means no caption at all — the
/// header drawn before the engine was ever asked
/// (docs/research/external-model-name.md §4).
#[test]
fn the_caption_prefers_settings_and_falls_back_to_the_engine() {
    use crate::shared::config::{AppConfig, ServerMode};
    let settings = |s: &mut ChatScreen, named: Option<&str>| {
        let mut cfg = AppConfig::default();
        cfg.engine.mode = ServerMode::External;
        cfg.engine.external.url = Some("http://127.0.0.1:8000/v1".into());
        cfg.engine.external.model_name = named.map(String::from);
        s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    };

    let mut s = ChatScreen::new();
    settings(&mut s, None);
    assert_eq!(
        s.model_meta().full(),
        "",
        "nothing configured, nothing discovered"
    );

    s.set_engine_model(Some("gemma-4-31B_q4_0-it".into()));
    assert_eq!(s.model_meta().full(), "gemma-4-31B_q4_0-it");

    settings(&mut s, Some("qwen-3.6-27b"));
    assert_eq!(
        s.model_meta().full(),
        "qwen-3.6-27b",
        "a name the user typed outranks the server's opinion"
    );

    // The engine was replaced: the caption is cleared at once rather than
    // keeping the previous server's model.
    settings(&mut s, None);
    s.set_engine_model(None);
    assert_eq!(s.model_meta().full(), "");
}

/// Several runs at once (spec §9.3.2): the chip counts them and names the
/// latest report; a run's `None` drops its line; one run left is one line.
#[test]
fn the_chip_counts_several_running_runs_and_names_the_latest() {
    use crate::entities::subagent::{RunProgressKind, SubagentProgress};
    let mut s = ChatScreen::new();
    let generation = gen_id();
    s.begin_generation(generation, None);
    let at = |name: &str| {
        Some(SubagentProgress {
            kind: RunProgressKind::Subagent,
            name: name.into(),
            round: 1,
            tool: None,
        })
    };
    let (a, b) = (gen_id(), gen_id());
    s.set_subagent_progress(generation, a, at("Критик"));
    let one = s.background_hint().unwrap();
    assert!(one.contains("Критик") && !one.contains('2'), "{one}");
    s.set_subagent_progress(generation, b, at("Поэт"));
    let two = s.background_hint().unwrap();
    assert!(
        two.contains('2') && two.contains("Поэт") && !two.contains("Критик"),
        "{two}"
    );
    // A's next report makes it the latest again.
    s.set_subagent_progress(generation, a, at("Критик"));
    let again = s.background_hint().unwrap();
    assert!(again.contains('2') && again.contains("Критик"), "{again}");
    // B ends: one line, no count.
    s.set_subagent_progress(generation, b, None);
    let back = s.background_hint().unwrap();
    assert!(back.contains("Критик") && !back.contains("Поэт"), "{back}");
    s.set_subagent_progress(generation, a, None);
    assert!(!s.background_hint().unwrap_or_default().contains("Критик"));
}

// ---------- /tasks stop <kind>: the typed route to F6 on a task row ----------

/// `/tasks [stop <kind>]` (docs/research/tasks-stop-command.md §3.2): the
/// named task ends in the very intent the tasks screen's `F6` sends when the
/// screen's own flag says it is running, and every other shape leaves a note
/// that names a route — the idle task, no word while several run, a word the
/// command does not know. The note names the task with the tasks screen's
/// word for it, in the interface language.
mod tasks_stop {
    use super::*;
    use crate::entities::task::BackgroundKind;
    use crate::shared::i18n::{Lang, locale};

    fn set_running(c: &mut Cmd, kind: BackgroundKind, on: bool) {
        match kind {
            BackgroundKind::Reflection => c.s.set_reflecting(on),
            BackgroundKind::Consolidation => c.s.set_consolidating(on),
            BackgroundKind::SelfConsolidation => c.s.set_self_consolidating(on),
            BackgroundKind::Compaction => c.s.set_compacting(on),
        }
    }

    #[test]
    fn bare_tasks_is_still_the_screen() {
        let mut c = Cmd::new();
        assert_eq!(c.run("/tasks"), Some(ChatIntent::OpenTasks));
    }

    #[test]
    fn a_running_kind_is_stopped_and_named() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Reflection, true);
        assert_eq!(
            c.run("/tasks stop reflection"),
            Some(ChatIntent::StopBackgroundTasks {
                kinds: vec![BackgroundKind::Reflection]
            })
        );
        let note = c.last_note();
        assert!(
            note.contains(c.s.loc.t("ui.tasks.app.reflection")),
            "the note names the task: {note}"
        );
    }

    /// Each word reaches its kind, whatever the case it was typed in.
    #[test]
    fn every_word_maps_to_its_kind_without_case() {
        for (word, kind) in [
            ("reflection", BackgroundKind::Reflection),
            ("NOTES", BackgroundKind::Consolidation),
            ("Self", BackgroundKind::SelfConsolidation),
            ("compact", BackgroundKind::Compaction),
        ] {
            let mut c = Cmd::new();
            set_running(&mut c, kind, true);
            assert_eq!(
                c.run(&format!("/tasks stop {word}")),
                Some(ChatIntent::StopBackgroundTasks { kinds: vec![kind] }),
                "word {word:?}"
            );
        }
    }

    /// An idle task is not "stopped": the note says so and names the screen
    /// that shows what is running (docs/lessons.md §4).
    #[test]
    fn an_idle_kind_is_refused_with_the_route() {
        let mut c = Cmd::new();
        assert_eq!(c.run("/tasks stop compact"), None);
        let note = c.last_note();
        assert!(
            note.contains(c.s.loc.t("ui.tasks.app.compaction")) && note.contains("/tasks"),
            "{note}"
        );
    }

    /// Bare `stop` mirrors `/subagents stop`: the only running task is the one.
    #[test]
    fn bare_stop_takes_the_only_running_task() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Compaction, true);
        assert_eq!(
            c.run("/tasks stop"),
            Some(ChatIntent::StopBackgroundTasks {
                kinds: vec![BackgroundKind::Compaction]
            })
        );
    }

    /// …and with several running it lists their words, so the answer is the
    /// next command rather than a guess.
    #[test]
    fn bare_stop_with_several_running_lists_their_words() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Reflection, true);
        set_running(&mut c, BackgroundKind::Compaction, true);
        assert_eq!(c.run("/tasks stop"), None);
        let note = c.last_note();
        assert!(
            note.contains("/tasks stop")
                && note.contains("reflection")
                && note.contains("compact")
                && !note.contains("notes"),
            "{note}"
        );
    }

    #[test]
    fn bare_stop_with_none_running_says_so() {
        let mut c = Cmd::new();
        assert_eq!(c.run("/tasks stop"), None);
        let note = c.last_note();
        assert!(note.contains("/tasks"), "{note}");
    }

    /// A word outside the set is answered with the whole set.
    #[test]
    fn an_unknown_word_names_the_four() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Reflection, true);
        assert_eq!(c.run("/tasks stop foo"), None);
        let note = c.last_note();
        for word in ["foo", "reflection", "notes", "self", "compact"] {
            assert!(note.contains(word), "{word:?} missing from: {note}");
        }
    }

    /// The tasks are the app's, not a chat's: the route works with no chat
    /// open, as `/tasks` itself does.
    #[test]
    fn the_route_needs_no_open_chat() {
        let mut c = Cmd::bare();
        set_running(&mut c, BackgroundKind::Consolidation, true);
        assert_eq!(
            c.run("/tasks stop notes"),
            Some(ChatIntent::StopBackgroundTasks {
                kinds: vec![BackgroundKind::Consolidation]
            })
        );
    }

    /// Per-locale gate (docs/history/i18n-ui.md §3.5): every note renders under
    /// every bundled language with no placeholder left, and each names a route.
    #[test]
    fn every_note_renders_in_both_locales() {
        for &lang in Lang::ALL {
            let loc = locale(lang);
            for (key, args) in [
                ("ui.cmd.tasks_stopping", vec![("task", "x")]),
                ("ui.cmd.tasks_stopping_all", vec![("tasks", "x")]),
                ("ui.cmd.tasks_not_running", vec![("task", "x")]),
                ("ui.cmd.tasks_none_running", vec![]),
                ("ui.cmd.tasks_stop_which", vec![("kinds", "a · b")]),
                (
                    "ui.cmd.tasks_bad_kind",
                    vec![("arg", "foo"), ("kinds", "a · b")],
                ),
            ] {
                let text = loc.tf(key, &args);
                assert!(
                    !text.contains('{') && !text.contains('}'),
                    "unsubstituted placeholder in {lang:?} {key}: {text}"
                );
                if !key.starts_with("ui.cmd.tasks_stopping") {
                    assert!(
                        text.contains("/tasks"),
                        "{lang:?} {key} names no route: {text}"
                    );
                }
            }
            assert!(loc.t("ui.help.k.tasks").starts_with("/tasks [stop"));
        }
    }

    // ---- /tasks stop all (docs/research/tasks-stop-all.md) ----

    /// `all` takes every running task in the table's order, in one intent,
    /// and one note names them all by the tasks screen's words.
    #[test]
    fn all_stops_every_running_task_in_the_tables_order() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Compaction, true);
        set_running(&mut c, BackgroundKind::Reflection, true);
        assert_eq!(
            c.run("/tasks stop all"),
            Some(ChatIntent::StopBackgroundTasks {
                kinds: vec![BackgroundKind::Reflection, BackgroundKind::Compaction]
            })
        );
        let note = c.last_note();
        let loc = c.s.loc;
        assert!(
            note.contains(loc.t("ui.tasks.app.reflection"))
                && note.contains(loc.t("ui.tasks.app.compaction"))
                && !note.contains(loc.t("ui.tasks.app.consolidation")),
            "{note}"
        );
    }

    /// `all` with one task running is the same path with one name; the word
    /// is matched without case.
    #[test]
    fn all_with_one_running_names_that_one() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Consolidation, true);
        assert_eq!(
            c.run("/tasks stop ALL"),
            Some(ChatIntent::StopBackgroundTasks {
                kinds: vec![BackgroundKind::Consolidation]
            })
        );
        let note = c.last_note();
        assert!(
            note.contains(c.s.loc.t("ui.tasks.app.consolidation")),
            "{note}"
        );
    }

    #[test]
    fn all_with_none_running_says_so() {
        let mut c = Cmd::new();
        assert_eq!(c.run("/tasks stop all"), None);
        let note = c.last_note();
        assert!(note.contains("/tasks"), "{note}");
    }

    /// The two notes that list the kinds name `all` as the route for the whole
    /// set (lessons §4: an answer that lists the choices and omits the one that
    /// takes them all is a dead end).
    #[test]
    fn the_kind_notes_name_all() {
        let mut c = Cmd::new();
        set_running(&mut c, BackgroundKind::Reflection, true);
        set_running(&mut c, BackgroundKind::Compaction, true);
        assert_eq!(c.run("/tasks stop"), None);
        assert!(c.last_note().contains("all"), "{}", c.last_note());
        assert_eq!(c.run("/tasks stop foo"), None);
        assert!(c.last_note().contains("all"), "{}", c.last_note());
    }
}

/// The input row's height (spec §11.5): the text grows the box up to the
/// `interface.input_max_rows` ceiling, and never past half the window.
#[test]
fn input_height_follows_the_ceiling_within_half_the_window() {
    use super::render::input_height;
    let bordered = |rows, ceiling, screen_h| input_height(rows, ceiling, screen_h, true);
    // Text rows plus the two border rows.
    assert_eq!(bordered(0, 6, 40), 3, "an empty box is one row high");
    assert_eq!(bordered(1, 6, 40), 3);
    assert_eq!(bordered(6, 6, 40), 8);
    assert_eq!(bordered(30, 6, 40), 8, "past the ceiling the text scrolls");
    assert_eq!(bordered(30, 12, 40), 14);
    // Half the window, border included: 24 rows leave 10 for text.
    assert_eq!(bordered(30, 50, 24), 12);
    assert_eq!(bordered(3, 50, 24), 5, "the cap bounds, it does not pad");
    // The default is what it always was on any window of 16 rows or more.
    for screen_h in 16..=80 {
        assert_eq!(bordered(30, 6, screen_h), 8, "{screen_h} rows");
    }
    // A window too small for even that keeps one text row.
    assert_eq!(bordered(30, 6, 5), 3);
    assert_eq!(bordered(30, 6, 0), 3);
    // A ceiling of 0 cannot reach here through the config's clamp, but the
    // function does not rely on it.
    assert_eq!(bordered(30, 0, 40), 3);
}

/// A bare input row (spec §11.1.1) has no border rows to add, and a draft of
/// several rows takes at most a third of the window: in a window that short
/// every row it takes is a row of the conversation.
#[test]
fn a_bare_input_row_takes_at_most_a_third_of_the_window() {
    use super::render::input_height;
    let bare = |rows, ceiling, screen_h| input_height(rows, ceiling, screen_h, false);
    assert_eq!(bare(0, 6, 9), 1, "an empty row is one row");
    assert_eq!(bare(1, 6, 9), 1);
    assert_eq!(bare(2, 6, 9), 2);
    assert_eq!(bare(30, 6, 9), 3, "a third of nine rows");
    assert_eq!(bare(30, 6, 8), 2);
    assert_eq!(bare(30, 6, 6), 2);
    assert_eq!(
        bare(30, 6, 5),
        1,
        "three to five rows: one, whatever the draft"
    );
    assert_eq!(bare(30, 6, 3), 1);
    assert_eq!(bare(30, 2, 9), 2, "the setting still bounds it");
    assert_eq!(bare(30, 0, 9), 1);
    assert_eq!(bare(30, 6, 0), 1);
}

/// The ceiling reaches the rendered box: the text rows the box shows are the
/// setting's, not the old hard-coded six — and without a settings snapshot the
/// default applies.
#[test]
fn input_box_grows_to_the_configured_ceiling() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let text = (1..=30)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    let text_rows = |s: &mut ChatScreen| {
        let mut term = Terminal::new(TestBackend::new(90, 40)).unwrap();
        term.draw(|f| s.render(f)).unwrap();
        s.input
            .last_area_for_test()
            .expect("the box rendered")
            .height
    };

    let mut s = ChatScreen::new();
    s.input.set_text(&text);
    assert_eq!(text_rows(&mut s), 6, "the default, before any settings");

    let mut cfg = AppConfig::default();
    cfg.interface.input_max_rows = 12;
    s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    assert_eq!(text_rows(&mut s), 12);
}

/// A ceiling taller than the window must not squeeze the feed out: the feed's
/// `Constraint::Min(3)` outranks the `Length`s in ratatui's solver, so without
/// the half-window cap the input took everything but the feed's minimum — one
/// visible line of chat (measured on this very window: 13 text rows of 20).
/// Here the box stops at half the window, and the status bar and the feed both
/// keep their rows.
#[test]
fn a_huge_input_ceiling_leaves_the_feed_and_status_bar_in_view() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut s = ChatScreen::new();
    let mut cfg = AppConfig::default();
    cfg.interface.input_max_rows = crate::shared::config::INPUT_MAX_ROWS_LIMIT;
    s.set_settings(cfg, Vec::new(), Vec::new(), Default::default(), Vec::new());
    let text = (1..=80)
        .map(|i| format!("line {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    s.input.set_text(&text);

    let (w, h) = (90u16, 20u16);
    let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let inner = s.input.last_area_for_test().expect("the box rendered");
    assert_eq!(inner.height, h / 2 - 2, "half the window, border included");
    // The box's bottom border is not the window's last row: something — the
    // status bar — is drawn below it.
    let bottom_border = inner.y + inner.height;
    assert!(bottom_border < h - 1, "the status bar was squeezed out");
    let buf = term.backend().buffer();
    let row = |y: u16| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(
        (bottom_border + 1..h).any(|y| !row(y).trim().is_empty()),
        "nothing under the input box:\n{}",
        (0..h).map(row).collect::<Vec<_>>().join("\n")
    );
    // ...and the feed — everything above the box's top border — keeps more
    // than its three-row minimum (a border, one line of chat, a border).
    let feed_rows = inner.y - 1;
    assert!(feed_rows > 3, "the feed was squeezed to {feed_rows} rows");
}

/// Whether `Enter` will run the text as a command is said by the text's
/// colour — a `/…` that is not a command goes to the model as a message. In
/// the monochrome mode the input box's title says it (spec §11.5, §11.6).
#[test]
fn the_input_title_names_a_command_in_the_monochrome_mode() {
    let word =
        crate::shared::i18n::locale(crate::shared::i18n::Lang::Ru).t("ui.chat.input.command");
    let title_row = |s: &mut ChatScreen| -> String {
        screen_rows(s, 100, 30)
            .into_iter()
            .rev()
            .find(|r| r.contains("Enter"))
            .expect("the input box's title")
    };
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    s.palette = Palette::mono();

    type_str(&mut s, "/help");
    assert!(s.input_is_command());
    assert!(title_row(&mut s).contains(word), "{}", title_row(&mut s));

    // Not a command, slash or no slash: no word.
    s.input.clear();
    type_str(&mut s, "/nosuchcommand at all");
    assert!(!s.input_is_command(), "the premise");
    assert!(!title_row(&mut s).contains(word), "{}", title_row(&mut s));

    // Every other mode says it with the colour, and the title is as it was.
    s.input.clear();
    s.palette = Palette::default();
    type_str(&mut s, "/help");
    assert!(s.input_is_command());
    assert!(!title_row(&mut s).contains(word), "{}", title_row(&mut s));
}

/// A bare input row (spec §11.1.1) has no border for the key hints, and they
/// are given up — `F1` lists them, the status bar says *generating* while it
/// has a row — except the one word colour cannot replace: in the monochrome
/// mode a command is still named, as the row's tag.
#[test]
fn a_bare_input_row_gives_up_its_hints_and_keeps_the_command_word() {
    let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::Ru);
    let word = loc.t("ui.chat.input.command");
    let prompt_row = |s: &mut ChatScreen, h: u16| -> String {
        screen_rows(s, 57, h)
            .into_iter()
            .find(|r| r.starts_with("❯") || r.starts_with("│❯"))
            .expect("the input's row")
    };
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());

    // Generating: on the border the title names `Esc`; the bare row says
    // nothing of it, and the bar's chip says *generating*.
    let turn = gen_id();
    s.begin_generation(turn, None);
    s.push_chunk(turn, "a reply");
    let title = "генерация… Esc отмена";
    let rows = screen_rows(&mut s, 57, 12);
    assert!(rows.iter().any(|r| r.contains(title)), "{rows:?}");
    let rows = screen_rows(&mut s, 57, 7);
    assert!(!rows.iter().any(|r| r.contains(title)), "{rows:?}");
    assert!(
        rows[5].starts_with("❯ ") && rows[6].contains("генерация"),
        "{rows:?}"
    );
    assert_eq!(prompt_row(&mut s, 7).trim_end(), "❯");

    // A command in the monochrome mode: the word is the tag of the bare row,
    // and in colour it is the colour's to say, so no tag.
    s.finish_generation(turn, FinishReason::Stop, false);
    s.palette = Palette::mono();
    type_str(&mut s, "/help");
    assert!(s.input_is_command(), "the premise");
    let row = prompt_row(&mut s, 7);
    assert!(
        row.starts_with("❯ /help") && row.trim_end().ends_with(word),
        "{row:?}"
    );
    s.palette = Palette::default();
    let row = prompt_row(&mut s, 7);
    assert!(!row.contains(word), "{row:?}");
}

/// The in-feed search's bare row (spec §11.1.1) carries the counter alone,
/// as its tag — `n/total` — where the border used to carry the counter and
/// the keys.
#[test]
fn the_bare_search_row_tags_its_counter() {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[
            Message::user("первое про маркер"),
            Message::assistant("второе про маркер и снова маркер"),
        ],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    type_str(&mut s, "маркер");
    // The matches are counted by a render; the next frame shows the count.
    let _ = screen_rows(&mut s, 57, 12);
    let rows = screen_rows(&mut s, 57, 12);
    assert!(
        rows.iter().any(|r| r.contains("совпадение 1 из 3")),
        "{rows:?}"
    );

    let rows = screen_rows(&mut s, 57, 5);
    assert!(
        rows[4].starts_with("❯ маркер ") && rows[4].ends_with(" 1/3"),
        "{rows:?}"
    );
    assert!(!rows.iter().any(|r| r.contains("совпадение")), "{rows:?}");

    // Nothing found: `0/0`.
    s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    s.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
    for _ in 0..6 {
        s.handle_key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE));
    }
    type_str(&mut s, "ничего");
    let _ = screen_rows(&mut s, 57, 5);
    let rows = screen_rows(&mut s, 57, 5);
    assert!(rows[4].trim_end().ends_with("0/0"), "{rows:?}");
}

/// The *Local servers* list (docs/research/local-servers.md, stage 2): `/local`
/// asks the orchestrator to look; a list it sends takes the keys — `Enter`
/// picks the selected row, `Esc` closes and changes nothing, and `Ctrl+Q`
/// punches through, since the list opens unasked at the start. An empty list
/// is never opened.
#[test]
fn the_local_servers_list_picks_closes_and_lets_quit_through() {
    use crate::shared::api::ServerKind;
    use crate::shared::api::local_servers::LocalOffer;
    let offers = || {
        vec![
            LocalOffer {
                server: ServerKind::LmStudio,
                url: "http://127.0.0.1:1234/v1".into(),
                model: "google_gemma-4-e4b-it".into(),
                loaded: true,
                embedder: None,
            },
            LocalOffer {
                server: ServerKind::Ollama,
                url: "http://127.0.0.1:11434/v1".into(),
                model: "gemma4:e4b".into(),
                loaded: false,
                embedder: None,
            },
        ]
    };
    let mut c = Cmd::new();
    assert_eq!(c.run("/local"), Some(ChatIntent::FindLocalServers));

    c.s.offer_local_servers(offers());
    assert_eq!(c.key(KeyCode::Down), None);
    assert_eq!(
        c.key(KeyCode::Enter),
        Some(ChatIntent::UseLocalServer(offers()[1].clone()))
    );
    assert!(c.s.local_servers.is_none(), "a pick closes the list");

    c.s.offer_local_servers(offers());
    assert_eq!(c.key(KeyCode::Esc), None);
    assert!(c.s.local_servers.is_none(), "Esc closes it");

    c.s.offer_local_servers(offers());
    assert_eq!(c.ctrl('q'), Some(ChatIntent::Quit));

    c.s.offer_local_servers(Vec::new());
    assert!(
        c.s.local_servers.is_none(),
        "nothing to offer, nothing opened"
    );
}

/// The list takes the mouse as the other pickers do
/// (docs/research/mouse-always-captured.md F12): a click on a row selects it and
/// picks nothing, its double picks it as `Enter` does, and a double click beside
/// the rows picks nothing. Found untested by a mutant that made any double click,
/// and any click on a row, a pick (docs/research/cargo-mutants.md §5.2).
#[test]
fn a_double_click_in_the_local_servers_list_picks_its_row() {
    use crate::shared::api::ServerKind;
    use crate::shared::api::local_servers::LocalOffer;
    use ratatui::crossterm::event::MouseButton;
    use std::time::{Duration, Instant};
    let offer = |server, url: &str, model: &str| LocalOffer {
        server,
        url: url.into(),
        model: model.into(),
        loaded: false,
        embedder: None,
    };
    let offers = || {
        vec![
            offer(ServerKind::LmStudio, "http://127.0.0.1:1234/v1", "gemma-4"),
            offer(
                ServerKind::Ollama,
                "http://127.0.0.1:11434/v1",
                "gemma4:e4b",
            ),
        ]
    };
    let mut s = ChatScreen::new();
    s.offer_local_servers(offers());
    draw(&mut s);
    let (c, r) = s
        .local_servers
        .as_ref()
        .unwrap()
        .cell_of(1)
        .expect("the list's second row");
    let press = |x, y| mouse_at(MouseEventKind::Down(MouseButton::Left), x, y);
    let t0 = Instant::now();
    let soon = Duration::from_millis(100);

    assert_eq!(s.handle_mouse_at(press(0, 0), t0), None);
    assert_eq!(s.handle_mouse_at(press(0, 0), t0 + soon), None);
    assert!(
        s.local_servers.is_some(),
        "a double click beside the rows picks nothing"
    );

    let t1 = t0 + Duration::from_secs(2);
    assert_eq!(s.handle_mouse_at(press(c, r), t1), None);
    assert!(s.local_servers.is_some(), "one click selects");
    assert_eq!(
        s.handle_mouse_at(press(c, r), t1 + soon),
        Some(ChatIntent::UseLocalServer(offers()[1].clone()))
    );
    assert!(s.local_servers.is_none(), "a pick closes the list");
}

/// `/greeting [N]` (spec §10): bare — the next greeting; a number — that one;
/// anything else, and a screen with no chat, answered in the feed.
mod greeting_command {
    use super::*;

    #[test]
    fn bare_and_numbered_reach_the_orchestrator() {
        let mut c = Cmd::new();
        assert_eq!(
            c.run("/greeting"),
            Some(ChatIntent::Greeting { pick: None })
        );
        assert_eq!(
            c.run("/GREETING 3"),
            Some(ChatIntent::Greeting { pick: Some(3) })
        );
    }

    #[test]
    fn a_word_or_zero_is_answered_and_no_chat_says_so() {
        let mut c = Cmd::new();
        for bad in ["/greeting next", "/greeting 0", "/greeting -1"] {
            assert_eq!(c.run(bad), None, "{bad}");
            let note = c.last_note();
            assert!(note.contains("/greeting"), "{bad}: {note}");
        }
        let mut bare = Cmd::bare();
        assert_eq!(bare.run("/greeting"), None);
        assert!(!bare.last_note().is_empty());
    }
}

// ---------- the feed's selection (docs/research/mouse-always-captured.md §5.3) ----------

/// A chat with one exchange, drawn at 60×16, and the terminal it is drawn in.
fn selection_screen(draft: &str) -> (ChatScreen, ratatui::Terminal<ratatui::backend::TestBackend>) {
    let mut s = ChatScreen::new();
    s.set_server_status(ready_statuses());
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[
            Message::user("first question"),
            Message::assistant("an answer worth copying"),
        ],
        draft,
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(60, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    (s, term)
}

/// The screen cell where `needle` first appears (text without wide glyphs).
fn screen_cell(
    term: &ratatui::Terminal<ratatui::backend::TestBackend>,
    needle: &str,
) -> (u16, u16) {
    let buf = term.backend().buffer();
    for y in 0..buf.area.height {
        let text: String = (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
        if let Some(at) = text.find(needle) {
            return (text[..at].chars().count() as u16, y);
        }
    }
    panic!("{needle:?} is not on screen");
}

/// A left drag from `from` to `to` and its release; every answer the screen
/// gave on the way — none of them may be a copy (research §4.5, opencode
/// #51056: a copy per report).
///
/// Each drag is a second after the one before it on a clock of its own, so
/// two drags from one cell are two gestures, not a double click.
fn drag(s: &mut ChatScreen, from: (u16, u16), to: (u16, u16)) {
    use ratatui::crossterm::event::MouseButton;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SECONDS: AtomicU64 = AtomicU64::new(0);
    let at =
        Instant::now() + std::time::Duration::from_secs(SECONDS.fetch_add(1, Ordering::Relaxed));
    let left = MouseButton::Left;
    for (kind, (c, r)) in [
        (MouseEventKind::Down(left), from),
        (MouseEventKind::Drag(left), to),
        (MouseEventKind::Up(left), to),
    ] {
        assert_eq!(
            s.handle_mouse_at(mouse_at(kind, c, r), at),
            None,
            "{kind:?}"
        );
    }
}

/// Selects "answer worth" in the feed.
fn select_in_feed(s: &mut ChatScreen, term: &ratatui::Terminal<ratatui::backend::TestBackend>) {
    let (c, r) = screen_cell(term, "answer worth");
    drag(s, (c, r), (c + 11, r));
    assert_eq!(s.feed_view.selected_text().as_deref(), Some("answer worth"));
}

/// The feed's search bar answers `Ctrl+C`/`Ctrl+X` with the query's selection
/// (docs/research/mouse-always-captured.md §5.8); with nothing selected in the
/// query, `Ctrl+C` copies the feed's selection, still drawn behind the bar. A
/// cut is an edit of the query: the matches follow it, and the chat remembers it.
#[test]
fn the_feed_search_copies_its_query_or_else_the_feeds_selection() {
    let (mut s, term) = selection_screen("");
    select_in_feed(&mut s, &term);
    s.handle_key(ctrl('f'));
    assert!(s.search.is_some());
    assert_eq!(
        s.handle_key(ctrl('c')),
        Some(ChatIntent::CopyToClipboard("answer worth".into())),
        "the query has no selection: the feed's"
    );
    assert_eq!(
        s.handle_key(ctrl('x')),
        None,
        "a cut takes only the query's"
    );
    for c in "worth".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    s.handle_key(ctrl('a'));
    assert_eq!(
        s.handle_key(ctrl('c')),
        Some(ChatIntent::CopyToClipboard("worth".into()))
    );
    assert_eq!(
        s.handle_key(ctrl('x')),
        Some(ChatIntent::CopyToClipboard("worth".into()))
    );
    assert_eq!(s.search.as_ref().unwrap().text(), "");
    assert_eq!(s.search_last, "", "the chat remembers the query as cut");
}

/// `Ctrl+C` copies the feed's selection once per press, never on the drag or
/// the release, and leaves it in place — as does `Esc` (research F2, F6).
#[test]
fn a_drag_in_the_feed_selects_and_ctrl_c_copies_it_and_keeps_it() {
    let (mut s, term) = selection_screen("");
    select_in_feed(&mut s, &term);
    for _ in 0..2 {
        assert_eq!(
            s.handle_key(ctrl('c')),
            Some(ChatIntent::CopyToClipboard("answer worth".into()))
        );
    }
    assert_eq!(
        s.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
        Some(ChatIntent::OpenChatList)
    );
    assert!(s.feed_view.has_selection(), "Esc keeps it");
    // A right click does nothing, to the selection either (F3).
    use ratatui::crossterm::event::MouseButton;
    let (c, r) = screen_cell(&term, "first");
    s.handle_mouse(mouse_at(MouseEventKind::Down(MouseButton::Right), c, r));
    s.handle_mouse(mouse_at(MouseEventKind::Up(MouseButton::Right), c, r));
    assert!(s.feed_view.has_selection(), "the right button");
}

/// What ends the feed's selection: a click in the feed outside it, a move of
/// the input box's cursor, typed text, a click in the field (research F6) — and
/// what keeps it: a click inside it.
#[test]
fn the_feeds_selection_ends_on_a_click_outside_a_move_or_typing() {
    let (mut s, term) = selection_screen("draft");
    let (c, r) = screen_cell(&term, "answer worth");
    let (q, qr) = screen_cell(&term, "question");

    select_in_feed(&mut s, &term);
    assert_eq!(click(&mut s, c + 3, r), None);
    assert!(s.feed_view.has_selection(), "a click inside it");
    // Not a double click: another cell.
    assert_eq!(click(&mut s, q, qr), None);
    assert!(!s.feed_view.has_selection(), "a click outside it");

    let cases: [(&str, KeyEvent); 3] = [
        ("an arrow", KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
        ("Home", KeyEvent::new(KeyCode::Home, KeyModifiers::NONE)),
        (
            "typed text",
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
        ),
    ];
    for (what, key) in cases {
        select_in_feed(&mut s, &term);
        s.handle_key(key);
        assert!(!s.feed_view.has_selection(), "{what}");
    }
    select_in_feed(&mut s, &term);
    s.handle_paste("pasted");
    assert!(!s.feed_view.has_selection(), "a paste");

    select_in_feed(&mut s, &term);
    let area = s.input.text_area().expect("the field is drawn");
    click(&mut s, area.x, area.y);
    assert!(!s.feed_view.has_selection(), "a click in the field");
}

/// One selection on the screen at a time (§5.3): the feed's starting ends the
/// field's, the field's the feed's, and `Ctrl+C` copies whichever there is.
#[test]
fn the_feed_and_the_field_never_hold_a_selection_at_once() {
    let (mut s, term) = selection_screen("hello world");
    let area = s.input.text_area().expect("the field is drawn");
    drag(&mut s, (area.x, area.y), (area.x + 5, area.y));
    assert_eq!(s.input.selected_text().as_deref(), Some("hello"));
    assert_eq!(
        s.handle_key(ctrl('c')),
        Some(ChatIntent::CopyToClipboard("hello".into()))
    );

    select_in_feed(&mut s, &term);
    assert!(
        !s.input.has_selection(),
        "the feed's drag ended the field's"
    );
    assert_eq!(
        s.handle_key(ctrl('c')),
        Some(ChatIntent::CopyToClipboard("answer worth".into()))
    );
    assert_eq!(s.handle_key(ctrl('x')), None, "the feed is not cut");

    drag(&mut s, (area.x + 6, area.y), (area.x + 11, area.y));
    assert!(
        !s.feed_view.has_selection(),
        "the field's press ended the feed's"
    );
    assert_eq!(s.input.selected_text().as_deref(), Some("world"));
}

/// A double click takes the word, a triple the line — in the feed and in the
/// field alike, counted on the same cell within the double-click time; a
/// slower second press is a first one again.
#[test]
fn a_double_and_a_triple_click_take_a_word_and_a_line() {
    use ratatui::crossterm::event::MouseButton;
    use std::time::Duration;
    let (mut s, term) = selection_screen("say hello, world");
    let t0 = Instant::now();
    let ms = Duration::from_millis;
    let left = MouseButton::Left;
    let press_release = |s: &mut ChatScreen, (c, r): (u16, u16), at: Instant| {
        s.handle_mouse_at(mouse_at(MouseEventKind::Down(left), c, r), at);
        s.handle_mouse_at(mouse_at(MouseEventKind::Up(left), c, r), at);
    };
    let (c, r) = screen_cell(&term, "worth");
    press_release(&mut s, (c + 1, r), t0);
    press_release(&mut s, (c + 1, r), t0 + ms(150));
    assert_eq!(s.feed_view.selected_text().as_deref(), Some("worth"));
    press_release(&mut s, (c + 1, r), t0 + ms(300));
    assert_eq!(
        s.feed_view.selected_text().as_deref(),
        Some("an answer worth copying")
    );

    let area = s.input.text_area().expect("the field is drawn");
    let at = (area.x + 5, area.y);
    press_release(&mut s, at, t0 + ms(1000));
    press_release(&mut s, at, t0 + ms(1100));
    assert_eq!(s.input.selected_text().as_deref(), Some("hello"));
    assert!(!s.feed_view.has_selection());
    press_release(&mut s, at, t0 + ms(1200));
    assert_eq!(s.input.selected_text().as_deref(), Some("say hello, world"));
    // Too slow: a single click, which places the cursor.
    press_release(&mut s, at, t0 + ms(3000));
    press_release(&mut s, at, t0 + ms(4000));
    assert!(!s.input.has_selection());
}

/// When the assistant starts answering the feed's selection goes, and until
/// it ends a drag in the feed selects nothing — the wheel still scrolls and a
/// reference still follows (research F6).
#[test]
fn a_reply_drops_the_feeds_selection_and_none_is_made_while_it_streams() {
    use ratatui::crossterm::event::MouseButton;
    let (mut s, mut term) = selection_screen("");
    select_in_feed(&mut s, &term);
    let id = gen_id();
    s.begin_generation(id, None);
    term.draw(|f| s.render(f)).unwrap();
    assert!(!s.feed_view.has_selection(), "dropped as the reply starts");

    let (c, r) = screen_cell(&term, "answer worth");
    drag(&mut s, (c, r), (c + 6, r));
    assert!(!s.feed_view.has_selection(), "a drag selects nothing");
    let left = MouseButton::Left;
    let at = Instant::now();
    s.handle_mouse_at(mouse_at(MouseEventKind::Down(left), c, r), at);
    s.handle_mouse_at(mouse_at(MouseEventKind::Up(left), c, r), at);
    s.handle_mouse_at(mouse_at(MouseEventKind::Down(left), c, r), at);
    assert!(!s.feed_view.has_selection(), "nor a double click");
    s.handle_mouse_at(mouse_at(MouseEventKind::Up(left), c, r), at);
    assert_eq!(s.handle_key(ctrl('c')), None, "nothing to copy");
    s.handle_mouse(wheel(MouseEventKind::ScrollUp));
    assert!(!s.feed_view.is_following(), "the wheel still scrolls");

    s.finish_generation(id, FinishReason::Stop, false);
    term.draw(|f| s.render(f)).unwrap();
    select_in_feed(&mut s, &term);
}

/// A reference still follows on a click while the assistant answers.
#[test]
fn a_reference_follows_while_the_assistant_answers() {
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    s.begin_generation(gen_id(), None);
    draw(&mut s);
    let at = s
        .feed_view
        .link_hit_for_test(0)
        .expect("the address is drawn");
    assert_eq!(
        click(&mut s, at.0, at.1),
        Some(ChatIntent::OpenChatLink(other))
    );
}

/// A drag held above the feed scrolls it a row per tick while the pointer
/// rests there — the terminal reports nothing then — and the tick stops when
/// the button is released.
#[test]
fn a_drag_held_past_the_feed_scrolls_it_on_the_tick() {
    use ratatui::crossterm::event::MouseButton;
    let mut s = ChatScreen::new();
    let messages: Vec<Message> = (0..20)
        .map(|i| Message::user(format!("line-{i}")))
        .collect();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(60, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let (c, r) = screen_cell(&term, "line-19");
    let left = MouseButton::Left;
    s.handle_mouse(mouse_at(MouseEventKind::Down(left), c + 6, r));
    s.handle_mouse(mouse_at(MouseEventKind::Drag(left), c, 0));
    let now = Instant::now();
    let before = s.feed_view.scroll_row();
    assert!(s.mouse_tick(now));
    assert!(!s.mouse_tick(now), "a row a step, no faster");
    term.draw(|f| s.render(f)).unwrap();
    assert!(s.mouse_tick(now + AUTOSCROLL_STEP));
    term.draw(|f| s.render(f)).unwrap();
    assert_eq!(s.feed_view.scroll_row(), before - 2);
    s.handle_mouse(mouse_at(MouseEventKind::Up(left), c, 0));
    assert!(!s.mouse_tick(now + AUTOSCROLL_STEP * 2), "released");
    let text = s.feed_view.selected_text().unwrap();
    assert!(text.ends_with("line-19"), "{text}");
}

/// A drag held above a draft taller than the input box moves its selection a
/// row up per tick, and the box scrolls after it.
#[test]
fn a_drag_held_past_the_input_box_scrolls_the_draft_on_the_tick() {
    use ratatui::crossterm::event::MouseButton;
    let draft: Vec<String> = (0..30).map(|i| format!("d{i}")).collect();
    let (mut s, mut term) = selection_screen(&draft.join("\n"));
    let area = s.input.text_area().expect("the field is drawn");
    let left = MouseButton::Left;
    s.handle_mouse(mouse_at(MouseEventKind::Down(left), area.x + 1, area.y + 1));
    let (row, _) = s.input.cursor();
    s.handle_mouse(mouse_at(MouseEventKind::Drag(left), area.x, area.y - 1));
    let now = Instant::now();
    term.draw(|f| s.render(f)).unwrap();
    assert!(s.mouse_tick(now));
    assert!(!s.mouse_tick(now), "a row a step, no faster");
    term.draw(|f| s.render(f)).unwrap();
    assert!(s.mouse_tick(now + AUTOSCROLL_STEP));
    assert!(
        s.input.cursor().0 < row - 2,
        "{:?} from {row}",
        s.input.cursor()
    );
    assert!(s.input.has_selection());
    // Inside the box the tick does nothing; the drag does.
    s.handle_mouse(mouse_at(MouseEventKind::Drag(left), area.x, area.y));
    assert!(!s.mouse_tick(now + AUTOSCROLL_STEP * 3));
}

/// A key ends a drag under way — it may take the chat out of the front, and
/// the release would never come — and keeps what the drag selected.
#[test]
fn a_key_ends_a_drag_but_keeps_its_selection() {
    use ratatui::crossterm::event::MouseButton;
    let mut s = ChatScreen::new();
    let messages: Vec<Message> = (0..20)
        .map(|i| Message::user(format!("line-{i}")))
        .collect();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &messages,
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(60, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let (c, r) = screen_cell(&term, "line-19");
    let left = MouseButton::Left;
    s.handle_mouse(mouse_at(MouseEventKind::Down(left), c + 6, r));
    s.handle_mouse(mouse_at(MouseEventKind::Drag(left), c, 0));
    assert!(s.feed_view.has_selection());
    s.handle_key(KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE));
    assert!(
        !s.mouse_tick(Instant::now()),
        "no autoscroll without a gesture"
    );
    assert!(s.feed_view.has_selection(), "the selection stays");
}

/// A click beside the text ends the selection even between its ends: the
/// empty cells next to a middle row of a long selection kept it, in every
/// terminal the owner tried (2026-11-15). A fast second click there — the
/// first one's double — selects nothing either.
#[test]
fn a_click_beside_a_long_selections_rows_ends_it() {
    use ratatui::crossterm::event::MouseButton;
    use std::time::Duration;
    let mut s = ChatScreen::new();
    s.activate_chat(
        gen_id(),
        "Чат".into(),
        &[Message::assistant(
            "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu",
        )],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(30, 16)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let (c0, r0) = screen_cell(&term, "alpha");
    let (c1, r1) = screen_cell(&term, "mu");
    assert!(r1 >= r0 + 2, "the premise: three rows or more");
    drag(&mut s, (c0, r0), (c1 + 1, r1));
    assert!(s.feed_view.has_selection());
    term.draw(|f| s.render(f)).unwrap();
    // The panel's last column of a middle row: nothing drawn there.
    let beside = (28, r0 + 1);
    let left = MouseButton::Left;
    let t0 = Instant::now();
    s.handle_mouse_at(mouse_at(MouseEventKind::Down(left), beside.0, beside.1), t0);
    s.handle_mouse_at(mouse_at(MouseEventKind::Up(left), beside.0, beside.1), t0);
    assert!(!s.feed_view.has_selection(), "a click beside a middle row");
    let again = t0 + Duration::from_millis(150);
    s.handle_mouse_at(
        mouse_at(MouseEventKind::Down(left), beside.0, beside.1),
        again,
    );
    s.handle_mouse_at(
        mouse_at(MouseEventKind::Up(left), beside.0, beside.1),
        again,
    );
    assert!(!s.feed_view.has_selection(), "its double selects nothing");
}

/// Switching chats drops a selection — it named the previous chat's rows.
#[test]
fn switching_chats_drops_the_feeds_selection() {
    let (mut s, term) = selection_screen("");
    select_in_feed(&mut s, &term);
    s.activate_chat(
        gen_id(),
        "Другой".into(),
        &[
            Message::user("first question"),
            Message::assistant("an answer worth copying"),
        ],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    assert!(!s.feed_view.has_selection());
}

/// A picker over the chat takes the mouse alone (docs/research/mouse-always-captured.md
/// §5.8): a double click on a cited conversation follows it, as `Enter` does,
/// and the wheel scrolls nothing under it.
#[test]
fn a_double_click_in_the_link_picker_follows_the_conversation() {
    use ratatui::crossterm::event::MouseButton;
    let (here, other) = (gen_id(), gen_id());
    let mut s = screen_citing(here, &[other], &[other]);
    draw(&mut s);
    s.handle_key(ctrl('l'));
    draw(&mut s);
    let picker = s.chat_links.as_ref().unwrap();
    let (c, r) = picker.cell_of(0).expect("the picker's first row");
    let press = mouse_at(MouseEventKind::Down(MouseButton::Left), c, r);
    let t0 = std::time::Instant::now();
    assert_eq!(s.handle_mouse_at(press, t0), None);
    assert!(s.chat_links.is_some(), "one click selects");
    assert_eq!(
        s.handle_mouse_at(press, t0 + std::time::Duration::from_millis(100)),
        Some(ChatIntent::OpenChatLink(other))
    );
    assert!(s.chat_links.is_none());
}

/// A double click on an emoji inserts it, as `Enter` does; a click off the
/// grid picks nothing.
#[test]
fn a_double_click_on_an_emoji_inserts_it() {
    use ratatui::crossterm::event::MouseButton;
    let mut s = ChatScreen::new();
    s.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL));
    draw(&mut s);
    let grid = s.emoji.as_ref().unwrap().grid_area().expect("drawn");
    let press = |x, y| mouse_at(MouseEventKind::Down(MouseButton::Left), x, y);
    let t0 = std::time::Instant::now();
    s.handle_mouse_at(press(0, 0), t0);
    assert!(s.emoji.is_some(), "off the grid: nothing");
    s.handle_mouse_at(
        press(grid.x + 5, grid.y),
        t0 + std::time::Duration::from_secs(1),
    );
    s.handle_mouse_at(
        press(grid.x + 5, grid.y),
        t0 + std::time::Duration::from_millis(1100),
    );
    assert!(s.emoji.is_none(), "inserted and closed");
    assert_eq!(s.input.text(), "😃", "the second emoji of the first row");
}

/// The feed's search bar takes a press, a drag and a release in its query —
/// the selection `Ctrl+C` copies — and the wheel under it still scrolls the
/// feed (§5.8).
#[test]
fn the_feed_search_bar_takes_a_drag_and_the_wheel_scrolls_the_feed() {
    use ratatui::crossterm::event::MouseButton;
    let (mut s, mut term) = selection_screen("");
    s.handle_key(ctrl('f'));
    for c in "answer".chars() {
        s.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    term.draw(|f| s.render(f)).unwrap();
    let area = s
        .search
        .as_ref()
        .unwrap()
        .text_area()
        .expect("the bar is drawn");
    let left = MouseButton::Left;
    let t0 = std::time::Instant::now();
    s.handle_mouse_at(mouse_at(MouseEventKind::Down(left), area.x, area.y), t0);
    s.handle_mouse_at(mouse_at(MouseEventKind::Drag(left), area.x + 3, area.y), t0);
    s.handle_mouse_at(mouse_at(MouseEventKind::Up(left), area.x + 3, area.y), t0);
    assert_eq!(
        s.handle_key(ctrl('c')),
        Some(ChatIntent::CopyToClipboard("ans".into()))
    );
    assert!(s.feed_view.is_following());
    s.handle_mouse_at(mouse_at(MouseEventKind::ScrollUp, 5, 3), t0);
    assert!(!s.feed_view.is_following(), "the wheel scrolled the feed");
}

/// `/fork` and `/branch` (docs/research/chat-branches.md §3.6): the number is
/// resolved on the screen, to the message the numbered bubble carries.
mod branch_commands {
    use super::*;
    use crate::entities::chat_branch::{BranchInfo, BranchView, LineMark};
    use crate::entities::message::MessageRole;

    /// `q1 a1 q2 a2`, opened from the list: the four messages have their ids.
    fn talk() -> (Cmd, Vec<Uuid>) {
        let mut c = Cmd::new();
        let messages = [
            Message::user("q1"),
            Message::assistant("a1"),
            Message::user("q2"),
            Message::assistant("a2"),
        ];
        let ids = messages.iter().map(|m| m.id).collect();
        c.s.activate_chat(
            c.chat,
            "Про космос".into(),
            &messages,
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        (c, ids)
    }

    fn parked(first: Uuid, number: u32, variant: u16, of: u16) -> BranchInfo {
        BranchInfo {
            first,
            number,
            variant,
            of,
            bubbles: 2,
            role: MessageRole::User,
            preview: format!("variant {variant} of #{number}"),
            at: chrono::Utc::now(),
            depth: 0,
            at_end: false,
            detached: false,
        }
    }

    /// `/fork N` sends the id of the message the bubble `#N` shows — whatever
    /// it is; where the cut falls is the orchestrator's.
    #[test]
    fn fork_names_the_message_its_number_shows() {
        let (mut c, ids) = talk();
        assert_eq!(c.run("/fork 2"), Some(ChatIntent::ForkAt(ids[1])));
        assert_eq!(c.run("/fork 3"), Some(ChatIntent::ForkAt(ids[2])));
        assert_eq!(c.s.input.text(), "", "the command leaves the box");
    }

    /// A number the feed does not show is answered with the numbers there are;
    /// so is a word. A bubble with no stored message yet — the echo of a
    /// message being answered — says that, and names its number.
    #[test]
    fn fork_answers_a_number_it_cannot_take() {
        let (mut c, _ids) = talk();
        let loc = c.s.loc;
        for typed in ["0", "5", "two", "-1"] {
            assert_eq!(c.run(&format!("/fork {typed}")), None, "{typed}");
            assert_eq!(
                c.last_note(),
                loc.tf("ui.branch.bad_number", &[("arg", typed), ("last", "4")]),
                "{typed}"
            );
        }
        c.s.push_user_message("q3".into());
        assert_eq!(c.run("/fork 5"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.branch.not_stored", &[("number", "5")])
        );

        // No chat at all, and a turn running.
        let mut bare = Cmd::bare();
        assert_eq!(bare.run("/fork 1"), None);
        assert_eq!(bare.last_note(), loc.t("ui.cmd.no_chat"));
        let (mut c, _) = talk();
        c.s.begin_generation(gen_id(), None);
        assert_eq!(c.run("/fork 2"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.cmd.generating", &[("cmd", "/fork")])
        );
    }

    /// A message sent in this session is forked at like one opened from the
    /// list: its echo carries the stored message's id from its first frame.
    #[test]
    fn fork_takes_a_message_sent_in_this_session() {
        let (mut c, _ids) = talk();
        let sent = Uuid::from_u128(55);
        c.s.echo_user_message("q3".into(), Some(sent));
        assert_eq!(c.run("/fork 5"), Some(ChatIntent::ForkAt(sent)));
    }

    /// Bare `/fork` lists the conversation's messages by number, opened on
    /// the last; `Enter` forks at the selected one, `Esc` closes.
    #[test]
    fn bare_fork_lists_the_messages_to_pick_from() {
        let (mut c, ids) = talk();
        assert_eq!(c.run("/fork"), None);
        let popup = c.s.branch_popup.as_ref().expect("the list is open");
        assert_eq!(popup.picker.selected(), 3, "on the last message");
        let rows = screen_rows(&mut c.s, 70, 20);
        for (n, text) in [(1, "q1"), (2, "a1"), (3, "q2"), (4, "a2")] {
            assert!(
                rows.iter()
                    .any(|r| r.contains(&format!("#{n} ")) && r.contains(text)),
                "#{n}: {rows:?}"
            );
        }

        c.key(KeyCode::Up);
        assert_eq!(c.key(KeyCode::Enter), Some(ChatIntent::ForkAt(ids[2])));
        assert!(c.s.branch_popup.is_none(), "a pick closes the list");

        c.run("/fork");
        assert_eq!(c.key(KeyCode::Esc), None);
        assert!(c.s.branch_popup.is_none());
    }

    /// `/branch N K` switches message N to the parked variant K; the line's
    /// own variant, a figure the place does not have, a message with no
    /// variants and a malformed line are each answered.
    #[test]
    fn branch_switches_a_message_to_a_variant_by_its_figures() {
        let (mut c, ids) = talk();
        let loc = c.s.loc;
        let (second, third) = (Uuid::from_u128(22), Uuid::from_u128(23));
        // Message #3 on the line is variant 1 of 3; two more are parked.
        c.s.set_branches(BranchView {
            marks: vec![LineMark {
                message: ids[2],
                variant: 1,
                of: 3,
            }],
            parked: vec![parked(second, 3, 2, 3), parked(third, 3, 3, 3)],
        });

        assert_eq!(c.run("/branch 3 2"), Some(ChatIntent::SwitchBranch(second)));
        assert_eq!(c.run("/branch 3 3"), Some(ChatIntent::SwitchBranch(third)));

        assert_eq!(c.run("/branch 3 1"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.branch.already", &[("number", "3"), ("variant", "1")])
        );
        assert_eq!(c.run("/branch 3 4"), None);
        assert_eq!(
            c.last_note(),
            loc.tf(
                "ui.branch.bad_variant",
                &[("number", "3"), ("of", "3"), ("arg", "4")]
            )
        );
        assert_eq!(c.run("/branch 2 1"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.branch.no_variants", &[("number", "2")])
        );
        for line in ["/branch 3", "/branch three 2", "/branch 3 2 1"] {
            assert_eq!(c.run_as_typed(line), None, "{line}");
            assert_eq!(c.last_note(), loc.t("ui.branch.usage"), "{line}");
        }
    }

    /// Bare `/branch` lists the parked tails with their figures and switches
    /// to the one picked; with none it says how a branch is made.
    #[test]
    fn bare_branch_lists_the_parked_tails() {
        let (mut c, _ids) = talk();
        let loc = c.s.loc;
        assert_eq!(c.run("/branch"), None);
        assert!(c.s.branch_popup.is_none(), "nothing to list");
        assert_eq!(c.last_note(), loc.t("ui.branch.none"));

        let (outer, inner) = (Uuid::from_u128(31), Uuid::from_u128(32));
        let mut nested = parked(inner, 5, 1, 2);
        nested.depth = 1;
        c.s.set_branches(BranchView {
            marks: Vec::new(),
            parked: vec![parked(outer, 3, 2, 2), nested],
        });
        assert_eq!(c.run("/branch"), None);
        let rows = screen_rows(&mut c.s, 80, 20);
        let outer_row = rows
            .iter()
            .find(|r| r.contains("#3 ‹2/2›"))
            .unwrap_or_else(|| panic!("{rows:?}"));
        let inner_row = rows
            .iter()
            .find(|r| r.contains("#5 ‹1/2›"))
            .unwrap_or_else(|| panic!("{rows:?}"));
        assert!(outer_row.contains("variant 2 of #3"), "{outer_row:?}");
        // The tail that continues from inside the first stands under it,
        // indented. Columns, not bytes: the feed under the popup differs from
        // row to row.
        let column =
            |row: &str, tag: &str| crate::shared::wrap::str_width(&row[..row.find(tag).unwrap()]);
        assert!(
            column(inner_row, "#5") > column(outer_row, "#3"),
            "{rows:?}"
        );

        c.key(KeyCode::Down);
        assert_eq!(c.key(KeyCode::Enter), Some(ChatIntent::SwitchBranch(inner)));
        assert!(c.s.branch_popup.is_none());
    }

    /// A tail parked at the line's end has no bubble to carry a mark, so the
    /// screen says it in a note that names the way back — once per
    /// activation, with the figures the tail has.
    #[test]
    fn a_fork_at_the_lines_end_is_said_in_a_note() {
        let (mut c, _ids) = talk();
        let loc = c.s.loc;
        let mut tail = parked(Uuid::from_u128(41), 5, 1, 1);
        tail.at_end = true;
        tail.bubbles = 6;
        c.s.set_branches(BranchView {
            marks: Vec::new(),
            parked: vec![tail.clone()],
        });
        assert_eq!(
            c.last_note(),
            loc.tf(
                "ui.branch.note_one",
                &[("count", "6"), ("number", "5"), ("variant", "1")]
            )
        );

        let mut other = parked(Uuid::from_u128(42), 5, 2, 2);
        other.at_end = true;
        c.s.set_branches(BranchView {
            marks: Vec::new(),
            parked: vec![tail, other],
        });
        assert_eq!(
            c.last_note(),
            loc.tf("ui.branch.note_many", &[("count", "2")])
        );
    }

    /// A transcript is read-only: both commands are refused there with the
    /// note that names the parent, like `/takeback`.
    #[test]
    fn a_transcript_takes_neither_command() {
        let mut c = Cmd::new();
        c.s.set_child_view(Some(crate::entities::subagent::ChildView {
            parent: c.chat,
            parent_title: "Про космос".into(),
            system_message: "Ты — критик.".into(),
        }));
        c.s.activate_chat(
            Uuid::from_u128(77),
            "Критик".into(),
            &[Message::user("Оцени X."), Message::assistant("X слаб.")],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        for line in ["/fork 1", "/branch"] {
            let before = c.s.feed.len();
            assert_eq!(c.run(line), None, "{line}");
            assert_eq!(c.s.feed.len(), before + 1, "{line}: refused with a note");
            assert!(c.s.branch_popup.is_none(), "{line}");
        }
    }

    /// The screen drawn, and the cell a piece of the message `#number`'s tag
    /// is drawn on.
    fn tag_cell(c: &mut Cmd, number: u32, piece: &str) -> (u16, u16) {
        let rows = screen_rows(&mut c.s, 70, 24);
        let tag = format!("#{number} ");
        let (y, row) = rows
            .iter()
            .enumerate()
            .find(|(_, r)| r.contains(&tag))
            .unwrap_or_else(|| panic!("#{number} is not drawn: {rows:?}"));
        let at = row
            .find(piece)
            .unwrap_or_else(|| panic!("{piece:?} in {row:?}"));
        (crate::shared::wrap::str_width(&row[..at]) as u16, y as u16)
    }

    /// The note for a tail parked at the line's end is said once where it
    /// stands: the branches are sent again whenever the line moved or a turn
    /// ended, and an error said since does not make the note new.
    #[test]
    fn the_note_of_a_tail_at_the_lines_end_is_said_once() {
        let (mut c, _ids) = talk();
        let loc = c.s.loc;
        let at_end = || BranchView {
            marks: Vec::new(),
            parked: vec![BranchInfo {
                at_end: true,
                ..parked(Uuid::from_u128(31), 5, 1, 1)
            }],
        };
        let note = loc.tf(
            "ui.branch.note_one",
            &[("count", "2"), ("number", "5"), ("variant", "1")],
        );
        let said = |c: &Cmd| c.s.feed.iter().filter(|m| m.text == note).count();

        c.s.set_branches(at_end());
        assert_eq!(c.last_note(), note);
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 1, "the same branches, sent again");
        c.s.push_error("engine is busy");
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 1, "the note still stands under the error");
        c.s.show_file(chapter());
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 1, "and above a text opened for reading");

        // The line continued past it: the place has a bubble and a mark now,
        // and the note above the bubble is left as it was said.
        c.s.push_user_message("q3".into());
        c.s.set_branches(BranchView::default());
        assert_eq!(said(&c), 1);
        // A later tail at the new end is another place: said under it.
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 2);
        assert_eq!(c.last_note(), note);
    }

    /// `Ctrl+R` parks the reply it replaces, and for the moment the new one is
    /// being written that reply stands at the line's end. The turn that starts
    /// right under the note takes its place — the reply will carry the mark —
    /// so no note stands between a question and its new answer. A turn that
    /// landed nothing leaves the line on the question, and the note is said
    /// again. A note with the person's message under it is not at the turn's
    /// start, and stays.
    #[test]
    fn a_turn_that_starts_under_the_branch_note_takes_its_place() {
        let (mut c, _ids) = talk();
        let loc = c.s.loc;
        let at_end = || BranchView {
            marks: Vec::new(),
            parked: vec![BranchInfo {
                at_end: true,
                bubbles: 1,
                ..parked(Uuid::from_u128(31), 4, 1, 1)
            }],
        };
        let note = loc.tf(
            "ui.branch.note_one",
            &[("count", "1"), ("number", "4"), ("variant", "1")],
        );
        let said = |c: &Cmd| c.s.feed.iter().filter(|m| m.text == note).count();

        // The regeneration: the feed is rebuilt, the branches say the old
        // reply is parked at the end, and the turn starts.
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 1);
        let turn = gen_id();
        c.s.begin_generation(turn, None);
        assert_eq!(said(&c), 0, "the reply being written is that place");
        let last = c.s.feed.last().unwrap();
        assert!(last.role == FeedRole::Assistant && last.streaming);

        // The engine failed before a word: the error is said, the turn ends,
        // and the branches sent after it say the note again.
        c.s.push_error("engine is busy");
        c.s.finish_generation(turn, FinishReason::Error, false);
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 1);
        assert_eq!(c.last_note(), note);

        // `/fork` at the person's message, then the message written again:
        // the note is above the echo, not at the turn's start.
        c.s.push_user_message("q3".into());
        c.s.begin_generation(gen_id(), None);
        assert_eq!(said(&c), 1);
    }

    /// The chat re-opened in the middle of a regeneration: the replaced reply
    /// is parked at the line's end and the new one is half written. A note
    /// pushed then would end the feed under the streaming bubble, and the next
    /// chunk would open a second bubble below it — one reply in two pieces. So
    /// nothing is said while a turn is being written here; the branches that
    /// follow the turn's end say it, if it is still true.
    #[test]
    fn the_branch_note_is_not_said_under_a_reply_being_written() {
        let (mut c, _ids) = talk();
        let loc = c.s.loc;
        let at_end = || BranchView {
            marks: Vec::new(),
            parked: vec![BranchInfo {
                at_end: true,
                bubbles: 1,
                ..parked(Uuid::from_u128(31), 4, 1, 1)
            }],
        };
        let note = loc.tf(
            "ui.branch.note_one",
            &[("count", "1"), ("number", "4"), ("variant", "1")],
        );
        let said = |c: &Cmd| c.s.feed.iter().filter(|m| m.text == note).count();

        let turn = gen_id();
        c.s.begin_generation(turn, None);
        c.s.push_chunk(turn, "half of");
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 0);
        c.s.push_chunk(turn, " the reply");
        let bubbles = |c: &Cmd| {
            c.s.feed
                .iter()
                .filter(|m| m.role == FeedRole::Assistant && m.streaming)
                .count()
        };
        assert_eq!(bubbles(&c), 1, "the reply is one bubble");
        assert_eq!(c.s.feed.last().unwrap().text, "half of the reply");
        // The parked reply is still what `/branch` lists and switches to.
        assert_eq!(c.s.branches.parked.len(), 1);

        // The turn ended with nothing stored: the line is where it was.
        c.s.finish_generation(turn, FinishReason::Error, false);
        c.s.set_branches(at_end());
        assert_eq!(said(&c), 1);
        assert_eq!(c.last_note(), note);
    }

    /// A click on an arrow of a message's variants mark switches it to the
    /// neighbouring variant; at the first variant `‹` has nowhere to go; while
    /// a reply is being written the click is answered like the command.
    #[test]
    fn a_click_on_a_marks_arrow_switches_the_variant() {
        let (mut c, ids) = talk();
        let loc = c.s.loc;
        let (second, third) = (Uuid::from_u128(22), Uuid::from_u128(23));
        c.s.set_branches(BranchView {
            marks: vec![LineMark {
                message: ids[2],
                variant: 1,
                of: 3,
            }],
            parked: vec![parked(second, 3, 2, 3), parked(third, 3, 3, 3)],
        });

        let (x, y) = tag_cell(&mut c, 3, "›");
        assert_eq!(
            click(&mut c.s, x, y),
            Some(ChatIntent::SwitchBranch(second))
        );
        let (x, y) = tag_cell(&mut c, 3, "‹");
        let notes = c.s.feed.len();
        assert_eq!(click(&mut c.s, x, y), None, "nothing before the first");
        assert_eq!(c.s.feed.len(), notes, "and nothing said");

        c.s.begin_generation(gen_id(), None);
        let (x, y) = tag_cell(&mut c, 3, "›");
        assert_eq!(click(&mut c.s, x, y), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.cmd.generating", &[("cmd", "/branch")])
        );
    }

    /// A click on a message's number writes it into the command in the input
    /// box when that command takes one — and only then: with a message being
    /// typed, another command or nothing in the box, the number is not a
    /// control and the box is left alone. Nothing runs until `Enter`.
    #[test]
    fn a_click_on_a_number_writes_it_into_a_command_that_takes_one() {
        let (mut c, ids) = talk();
        for (typed, expected) in [
            ("/fork", "/fork 2"),
            ("/fork 4", "/fork 2"),
            ("/branch", "/branch 2"),
            ("/branch 3 1", "/branch 2 1"),
            // Not a command that takes a message's number: left as typed.
            ("/copy last", "/copy last"),
            ("see message", "see message"),
            ("", ""),
        ] {
            c.s.input.set_text(typed);
            let (x, y) = tag_cell(&mut c, 2, "#2");
            assert_eq!(click(&mut c.s, x, y), None, "{typed:?}: nothing runs");
            assert_eq!(c.s.input.text(), expected, "{typed:?}");
        }

        // `Enter` then runs the command the click completed.
        c.s.input.set_text("");
        type_str(&mut c.s, "/fork");
        let (x, y) = tag_cell(&mut c, 2, "#2");
        click(&mut c.s, x, y);
        assert_eq!(c.key(KeyCode::Enter), Some(ChatIntent::ForkAt(ids[1])));
    }

    /// The list answers the mouse like every list over the chat: a click
    /// selects a row and a double click is its `Enter`.
    #[test]
    fn a_double_click_in_the_list_picks_its_row() {
        use ratatui::crossterm::event::MouseButton;
        let (mut c, ids) = talk();
        c.run("/fork");
        screen_rows(&mut c.s, 70, 24);
        let (x, y) =
            c.s.branch_popup
                .as_ref()
                .and_then(|p| p.picker.cell_of(1))
                .expect("the second row is drawn");
        let t0 = std::time::Instant::now();
        let down = mouse_at(MouseEventKind::Down(MouseButton::Left), x + 2, y);
        assert_eq!(c.s.handle_mouse_at(down, t0), None);
        assert_eq!(
            c.s.branch_popup.as_ref().map(|p| p.picker.selected()),
            Some(1),
            "a click selects"
        );
        assert_eq!(
            c.s.handle_mouse_at(down, t0 + std::time::Duration::from_millis(120)),
            Some(ChatIntent::ForkAt(ids[1]))
        );
        assert!(c.s.branch_popup.is_none());
    }
}

/// `/edit N` and its mode in the input box (docs/research/message-edit.md
/// §3.1–§3.3, §5): the six properties of the boxes' swap, each on its own, and
/// every reader of the box the mode answers for.
mod message_edit {
    use super::*;
    use crate::entities::chat_edit::EditTarget;

    /// `q1 a1 q2 a2`, opened from the list.
    fn talk() -> (Cmd, Vec<Uuid>) {
        let mut c = Cmd::new();
        let messages = [
            Message::user("q1"),
            Message::assistant("a1"),
            Message::user("q2"),
            Message::assistant("a2"),
        ];
        let ids = messages.iter().map(|m| m.id).collect();
        c.s.activate_chat(
            c.chat,
            "Про космос".into(),
            &messages,
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        (c, ids)
    }

    /// The orchestrator's answer to an `EditOpen` of bubble #3 (`q2`).
    fn open_q2(c: &mut Cmd, ids: &[Uuid]) {
        let chat = c.chat;
        c.s.open_edit(
            chat,
            EditTarget {
                message: ids[2],
                number: 3,
                text: "q2".into(),
                part: false,
            },
        );
    }

    fn undo(c: &mut Cmd) -> String {
        c.ctrl('z');
        c.s.input.text()
    }

    fn redo(c: &mut Cmd) -> String {
        c.ctrl('y');
        c.s.input.text()
    }

    fn held(c: &Cmd) -> String {
        c.s.loc.t("ui.edit.held").to_string()
    }

    /// What the status bar's chip says now — where a held key is answered.
    fn chip(c: &Cmd) -> String {
        c.s.copy_outcome()
            .map(|(t, _)| t.to_string())
            .unwrap_or_default()
    }

    /// `/edit N` asks for the message the bubble `#N` shows; the mode opens on
    /// the orchestrator's answer, not before it. Refusals as `/fork`'s.
    #[test]
    fn edit_asks_for_the_message_its_number_shows() {
        let (mut c, ids) = talk();
        let loc = c.s.loc;
        assert_eq!(c.run("/edit 3"), Some(ChatIntent::EditOpen(ids[2])));
        assert_eq!(c.run("/edit 2"), Some(ChatIntent::EditOpen(ids[1])));
        assert!(!c.s.is_editing(), "the mode opens on the answer");
        assert_eq!(c.s.input.text(), "", "the command leaves the box");

        assert_eq!(c.run("/edit 9"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.branch.bad_number", &[("arg", "9"), ("last", "4")])
        );
        c.s.push_user_message("q3".into());
        assert_eq!(c.run("/edit 5"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.branch.not_stored", &[("number", "5")])
        );

        let mut bare = Cmd::bare();
        assert_eq!(bare.run("/edit 1"), None);
        assert_eq!(bare.last_note(), loc.t("ui.cmd.no_chat"));
        let (mut c, _) = talk();
        c.s.begin_generation(gen_id(), None);
        assert_eq!(c.run("/edit 1"), None);
        assert_eq!(
            c.last_note(),
            loc.tf("ui.cmd.generating", &[("cmd", "/edit")])
        );
    }

    /// Bare `/edit` lists only what an edit takes — the person's bubbles and
    /// the replies with text — on the person's last message.
    #[test]
    fn bare_edit_lists_what_an_edit_takes() {
        let mut c = Cmd::new();
        let mut silent = Message::assistant("");
        silent.tool_calls = vec![crate::entities::message::ToolCallRecord {
            id: "c1".into(),
            name: "web_search".into(),
            arguments: serde_json::json!({}),
            result: Some("r".into()),
            thought_signature: None,
            images: 0,
            subagent: None,
        }];
        let messages = [
            Message::user("q1"),
            Message::assistant("a1"),
            Message::user("q2"),
            silent,
        ];
        let ids: Vec<Uuid> = messages.iter().map(|m| m.id).collect();
        c.s.activate_chat(
            c.chat,
            "t".into(),
            &messages,
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        assert_eq!(c.run("/edit"), None);
        let popup = c.s.branch_popup.as_ref().expect("the list is open");
        assert_eq!(popup.picks.len(), 3, "the reply with no text is left out");
        assert_eq!(popup.picker.selected(), 2, "on the person's last message");
        assert_eq!(c.key(KeyCode::Enter), Some(ChatIntent::EditOpen(ids[2])));
        assert!(c.s.branch_popup.is_none());

        c.run("/edit");
        c.key(KeyCode::Up);
        assert_eq!(c.key(KeyCode::Enter), Some(ChatIntent::EditOpen(ids[1])));
    }

    /// The answer opens the mode: the message's text in the box, the bubble
    /// marked, the title and the status bar's `Esc` saying so. An answer for a
    /// chat no longer open is dropped.
    #[test]
    fn the_answer_opens_the_mode_on_the_messages_text() {
        let (mut c, ids) = talk();
        c.s.open_edit(
            Uuid::from_u128(999),
            EditTarget {
                message: ids[2],
                number: 3,
                text: "q2".into(),
                part: false,
            },
        );
        assert!(!c.s.is_editing(), "another chat's answer");

        open_q2(&mut c, &ids);
        assert!(c.s.is_editing());
        assert_eq!(c.s.input.text(), "q2");
        assert_eq!(c.s.feed_view.marker(), Some(2), "the bubble is marked");
        let model = c.s.status_model(ChatChrome::at(40), None, None, None);
        assert!(model.editing);
        let loc = c.s.loc;
        let rows = screen_rows(&mut c.s, 100, 24).join("\n");
        let tag = loc.tf("ui.chat.input.editing_tag", &[("number", "3")]);
        assert!(rows.contains(&tag), "{rows}");
        assert!(
            rows.contains(loc.t("ui.status.hotkey.cancel_edit")),
            "{rows}"
        );

        c.key(KeyCode::Esc);
        assert!(!c.s.is_editing());
        assert_eq!(c.s.feed_view.marker(), None, "the mark goes with the mode");
    }

    /// Property 1: undo in the mode stops at the message's text — the draft,
    /// or the command that opened the mode, never comes into the box.
    #[test]
    fn undo_in_the_mode_stops_at_the_messages_text() {
        let (mut c, ids) = talk();
        type_str(&mut c.s, "my draft");
        open_q2(&mut c, &ids);
        type_str(&mut c.s, " and more words");
        for _ in 0..10 {
            undo(&mut c);
        }
        assert_eq!(c.s.input.text(), "q2");
        assert_eq!(undo(&mut c), "q2");
    }

    /// Two screens fed the same keys, one of them through an edit in between.
    fn twins() -> (Cmd, Cmd, Vec<Uuid>) {
        let (mut a, ids) = talk();
        let (mut b, ids_b) = talk();
        // The same ids, so the screens are the same screen.
        b.s.activate_chat(
            b.chat,
            "Про космос".into(),
            &[],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        let _ = ids_b;
        for s in [&mut a.s, &mut b.s] {
            type_str(s, "alpha beta gamma");
            s.handle_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
        }
        (a, b, ids)
    }

    /// Property 2: `Esc` gives the box back exactly — text, cursor, and the
    /// history: the undo after it undoes the draft's own last change.
    #[test]
    fn esc_gives_the_box_back_with_its_history() {
        let (mut a, mut b, ids) = twins();
        open_q2(&mut a, &ids);
        type_str(&mut a.s, " edited");
        undo(&mut a);
        a.key(KeyCode::Esc);
        assert_eq!(a.s.input.text(), b.s.input.text());
        assert_eq!(a.s.input.cursor(), b.s.input.cursor());
        for _ in 0..4 {
            assert_eq!(undo(&mut a), undo(&mut b));
        }
        for _ in 0..4 {
            assert_eq!(redo(&mut a), redo(&mut b));
        }
    }

    /// Property 3: `Enter` does the same, and the kept text is in neither
    /// history: no undo after it brings the edited text into the box.
    #[test]
    fn enter_keeps_the_text_out_of_the_drafts_history() {
        let (mut a, mut b, ids) = twins();
        open_q2(&mut a, &ids);
        type_str(&mut a.s, " fixed");
        assert_eq!(
            a.key(KeyCode::Enter),
            Some(ChatIntent::EditMessage {
                message: ids[2],
                text: "q2 fixed".into(),
            })
        );
        assert!(!a.s.is_editing());
        assert_eq!(a.s.input.text(), b.s.input.text());
        for _ in 0..5 {
            let (x, y) = (undo(&mut a), undo(&mut b));
            assert_eq!(x, y);
            assert!(!x.contains("q2"), "{x:?}");
        }
    }

    /// Property 4: each box's redo is its own — a redo after the mode redoes
    /// only the draft's undone change.
    #[test]
    fn redo_is_each_boxs_own() {
        let (mut a, mut b, ids) = twins();
        undo(&mut a);
        undo(&mut b);
        open_q2(&mut a, &ids);
        type_str(&mut a.s, " x");
        undo(&mut a);
        redo(&mut a);
        undo(&mut a);
        a.key(KeyCode::Esc);
        assert_eq!(redo(&mut a), redo(&mut b));
        assert_eq!(a.s.input.text(), "alpha beta gamma");
    }

    /// Property 5: the message's text is never the chat's draft. A draft
    /// change waiting to be flushed when the mode opened is flushed as the
    /// draft's text; what is typed in the mode is never flushed.
    #[test]
    fn the_message_is_never_the_draft() {
        let (mut c, ids) = talk();
        type_str(&mut c.s, "my draft");
        open_q2(&mut c, &ids);
        assert_eq!(c.s.take_dirty_draft().as_deref(), Some("my draft"));
        type_str(&mut c.s, " edited");
        assert_eq!(c.s.take_dirty_draft(), None);
        c.key(KeyCode::Esc);
        assert_eq!(c.s.take_dirty_draft(), None, "the draft did not change");
    }

    /// Property 6: what is typed while the answer is on its way is the
    /// draft's, and comes back with it.
    #[test]
    fn what_is_typed_before_the_answer_stays_the_drafts() {
        let (mut c, ids) = talk();
        assert_eq!(c.run("/edit 3"), Some(ChatIntent::EditOpen(ids[2])));
        type_str(&mut c.s, "late");
        open_q2(&mut c, &ids);
        assert_eq!(c.s.input.text(), "q2");
        c.key(KeyCode::Esc);
        assert_eq!(c.s.input.text(), "late");
    }

    /// A message in the box is text: `Enter` keeps a `/command` as the
    /// message's words, and the box is neither coloured nor spell-skipped as
    /// a command.
    #[test]
    fn a_command_in_the_mode_is_text() {
        let (mut c, ids) = talk();
        open_q2(&mut c, &ids);
        c.ctrl('a');
        type_str(&mut c.s, "/regen");
        assert!(!c.s.input_is_command());
        assert_eq!(
            c.key(KeyCode::Enter),
            Some(ChatIntent::EditMessage {
                message: ids[2],
                text: "/regen".into(),
            })
        );
    }

    /// A click on a message's number writes nothing into a message; a click
    /// on a variants arrow, which would change the line, is held.
    #[test]
    fn a_number_click_writes_nothing_and_an_arrow_is_held() {
        let (mut c, ids) = talk();
        open_q2(&mut c, &ids);
        assert_eq!(c.s.tapped(Tap::Number(1)), None);
        assert_eq!(c.s.input.text(), "q2");
        assert_eq!(
            c.s.tapped(Tap::Variant {
                message: ids[2],
                step: 1
            }),
            Some(None)
        );
        assert_eq!(chip(&c), held(&c));
    }

    /// The mode's answer on the status bar goes when the mode ends: *finish
    /// the edit first* over the draft's box would say what is no longer true
    /// (found by the pty run: it stood four seconds after `Esc`).
    #[test]
    fn the_modes_answer_goes_with_the_mode_and_a_copys_stays() {
        let (mut c, ids) = talk();
        open_q2(&mut c, &ids);
        c.ctrl('n');
        assert_eq!(chip(&c), held(&c));
        c.key(KeyCode::Esc);
        assert!(!c.s.is_editing());
        assert_eq!(
            c.s.copy_outcome(),
            None,
            "finish the edit first, over the draft's box"
        );

        // A copy's outcome is not the mode's: it keeps its few seconds.
        open_q2(&mut c, &ids);
        c.s.show_copy_outcome("copied".into(), false);
        c.key(KeyCode::Esc);
        assert_eq!(c.s.copy_outcome(), Some(("copied", false)));
    }

    /// What would leave the chat or change it is held, answered on the status
    /// bar with both ways out — never in the feed, whose end the view is away
    /// from; the box and the mode stay as they were.
    #[test]
    fn what_would_leave_or_change_the_chat_is_held() {
        let (mut c, ids) = talk();
        open_q2(&mut c, &ids);
        for chord in ['p', 'n', 'r', 'e', 'u', 'l'] {
            let before = c.s.feed.len();
            c.s.copy_chip = None;
            assert_eq!(c.ctrl(chord), None, "Ctrl+{chord}");
            assert_eq!(c.s.feed.len(), before, "Ctrl+{chord}: not in the feed");
            assert_eq!(chip(&c), held(&c), "Ctrl+{chord}");
            assert!(c.s.is_editing(), "Ctrl+{chord}");
            assert!(c.s.confirm.is_none() && c.s.profile_overlay.is_none());
            assert!(c.s.chat_links.is_none());
        }
        for f in [3, 4, 7] {
            c.s.copy_chip = None;
            assert_eq!(c.key(KeyCode::F(f)), None, "F{f}");
            assert_eq!(chip(&c), held(&c), "F{f}");
        }
        let alt_v = KeyEvent::new(KeyCode::Char('v'), KeyModifiers::ALT);
        assert_eq!(c.s.handle_key(alt_v), None);
        assert_eq!(chip(&c), c.s.loc.t("ui.edit.no_picture"));
        assert_eq!(c.s.input.text(), "q2");
        assert!(c.s.is_editing());

        // What works as ever: a fold, the feed's search, quitting.
        assert!(matches!(c.ctrl('t'), Some(ChatIntent::SetFeedView(_))));
        c.ctrl('f');
        assert!(c.s.search.is_some());
        c.key(KeyCode::Esc);
        assert!(
            c.s.search.is_none() && c.s.is_editing(),
            "Esc closed the search"
        );
        assert_eq!(c.ctrl('q'), Some(ChatIntent::Quit));
    }

    /// Every chord the chat claims is either held in the mode or works as
    /// ever — a new chord does not pass until it is one or the other.
    #[test]
    fn every_chord_of_the_chat_is_classified_for_the_mode() {
        const WORKS: &[char] = &['q', 'c', 'x', 'v', 'f', 'g', 'b', 't', 'o'];
        for chord in 'a'..='z' {
            let (mut probe, _) = talk();
            if probe.s.handle_ctrl_shortcut(chord).is_none() || WORKS.contains(&chord) {
                continue;
            }
            let (mut c, ids) = talk();
            open_q2(&mut c, &ids);
            c.ctrl(chord);
            assert_eq!(
                chip(&c),
                held(&c),
                "Ctrl+{chord} is neither held nor listed"
            );
        }
    }

    /// A turn that starts in the chat while the mode is open (a follow-up, a
    /// turn from the phone) does not end it: `Enter` waits, the title says
    /// why, and nothing is pushed into the feed under the reply.
    #[test]
    fn a_turn_keeps_the_mode_and_enter_waits() {
        let (mut c, ids) = talk();
        open_q2(&mut c, &ids);
        c.s.begin_woken_generation(gen_id(), None);
        type_str(&mut c.s, "!");
        assert_eq!(c.key(KeyCode::Enter), None);
        assert!(c.s.is_editing());
        assert_eq!(c.s.input.text(), "q2!");
        let feed = c.s.feed.len();
        c.ctrl('n');
        assert_eq!(c.s.feed.len(), feed, "a note would split the reply");
        assert_eq!(chip(&c), held(&c), "answered on the status bar");
        let title = c.s.edit_title(true).unwrap();
        assert!(
            title.contains(c.s.loc.t("ui.chat.input.editing_busy")),
            "{title}"
        );
        let model = c.s.status_model(ChatChrome::at(40), None, None, None);
        assert!(model.generating && model.editing);
        assert_eq!(
            c.key(KeyCode::Esc),
            None,
            "Esc cancels the edit, not the turn"
        );
        assert!(!c.s.is_editing());
    }

    /// Another chat activated ends the mode first and loads that chat's draft
    /// into the person's box; the open chat rebuilt keeps the mode and its mark.
    #[test]
    fn an_activation_ends_or_keeps_the_mode() {
        let (mut c, ids) = talk();
        type_str(&mut c.s, "mine");
        open_q2(&mut c, &ids);
        let messages = [
            Message::user("q1"),
            Message::assistant("a1"),
            Message::user("q2"),
            Message::assistant("a2"),
        ];
        // The open chat, rebuilt with a landing: the mode and its mark stay.
        let mut same = messages.clone();
        for (m, id) in same.iter_mut().zip(&ids) {
            m.id = *id;
        }
        let chat = c.chat;
        c.s.activate_chat(
            chat,
            "Про космос".into(),
            &same,
            "ignored",
            FeedView::default(),
            FeedLanding::Reveal { message: ids[0] },
            None,
        );
        assert!(c.s.is_editing());
        assert_eq!(c.s.input.text(), "q2");
        assert_eq!(c.s.feed_view.marker(), Some(2));

        c.s.activate_chat(
            Uuid::from_u128(500),
            "другой".into(),
            &messages,
            "theirs",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        assert!(!c.s.is_editing());
        assert_eq!(c.s.input.text(), "theirs");
    }

    /// Text returned to the box while the mode is open goes to the draft.
    #[test]
    fn restored_text_goes_to_the_draft() {
        let (mut c, ids) = talk();
        type_str(&mut c.s, "draft");
        c.s.take_dirty_draft();
        open_q2(&mut c, &ids);
        c.s.restore_input("back".into());
        assert_eq!(c.s.input.text(), "q2");
        assert_eq!(
            c.s.take_dirty_draft().as_deref(),
            Some("back\n\ndraft"),
            "the draft changed, and is flushed"
        );
        c.key(KeyCode::Esc);
        assert_eq!(c.s.input.text(), "back\n\ndraft");
    }

    /// `↑` in an empty box opens the person's last message, where the box is
    /// the chat's, nothing is open over it and no reply is being written.
    #[test]
    fn up_in_an_empty_box_edits_the_persons_last_message() {
        let (mut c, ids) = talk();
        assert_eq!(c.key(KeyCode::Up), Some(ChatIntent::EditOpen(ids[2])));

        // Not with anything in the box, a space included.
        type_str(&mut c.s, " ");
        assert_eq!(c.key(KeyCode::Up), None);
        c.key(KeyCode::Backspace);

        // Not with a modifier: Shift+↑ selects.
        let shift_up = KeyEvent::new(KeyCode::Up, KeyModifiers::SHIFT);
        assert_eq!(c.s.handle_key(shift_up), None);

        // Not over a list: the key moves its selection.
        c.run("/fork");
        assert_eq!(c.key(KeyCode::Up), None);
        assert!(c.s.branch_popup.is_some());
        c.key(KeyCode::Esc);

        // Not in the mode: the key is the box's.
        open_q2(&mut c, &ids);
        assert_eq!(c.key(KeyCode::Up), None);
        c.key(KeyCode::Esc);

        // Not while a reply is being written.
        c.s.begin_generation(gen_id(), None);
        assert_eq!(c.key(KeyCode::Up), None);
    }

    /// A read-only transcript refuses `/edit`, opens no mode on `↑`, and drops
    /// an answer that would open one.
    #[test]
    fn a_transcript_takes_no_edit() {
        let (mut c, ids) = talk();
        let child = Uuid::from_u128(77);
        c.s.set_child_view(Some(crate::entities::subagent::ChildView {
            parent: c.chat,
            parent_title: "Про космос".into(),
            system_message: "Ты — критик.".into(),
        }));
        c.s.activate_chat(
            child,
            "Критик".into(),
            &[Message::user("Оцени X."), Message::assistant("X слаб.")],
            "",
            FeedView::default(),
            FeedLanding::Tail,
            None,
        );
        c.chat = child;
        assert_eq!(c.run("/edit 1"), None);
        assert!(c.last_note().contains("/edit"), "{}", c.last_note());
        assert_eq!(c.key(KeyCode::Up), None);
        open_q2(&mut c, &ids);
        assert!(!c.s.is_editing());
    }

    /// The title says a reply's part, and a box drawn without a border says
    /// the mode in its tag.
    #[test]
    fn the_title_says_a_part_and_the_bare_tag_says_the_mode() {
        let (mut c, ids) = talk();
        let chat = c.chat;
        c.s.open_edit(
            chat,
            EditTarget {
                message: ids[3],
                number: 4,
                text: "a2".into(),
                part: true,
            },
        );
        let loc = c.s.loc;
        let title = c.s.edit_title(true).unwrap();
        assert!(
            title.starts_with(&loc.tf("ui.chat.input.editing_part", &[("number", "4")])),
            "{title}"
        );
        assert_eq!(
            c.s.edit_title(false).unwrap(),
            loc.tf("ui.chat.input.editing_tag", &[("number", "4")])
        );
        // The border is drawn in the accent colour.
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut term = Terminal::new(TestBackend::new(100, 24)).unwrap();
        term.draw(|f| c.s.render(f)).unwrap();
        let buf = term.backend().buffer().clone();
        let row = (0..24)
            .find(|&y| {
                (0..100)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
                    .contains(&loc.tf("ui.chat.input.editing_tag", &[("number", "4")]))
            })
            .expect("the title is drawn");
        assert_eq!(buf[(0, row)].fg, c.s.palette.accent, "the border's corner");
    }
}
