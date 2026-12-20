//! Runtime tests (input batching, chunk_batch). See mod.rs.

use super::*;
use crate::entities::chat::FeedView;
use crate::features::chat_search_sort::SortMode;
use crate::shared::config::NoteOrder;

fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

/// A terminal on a virtual clock, for [`read_batch_from`]: each event arrives
/// at its offset from the start. `poll` answers whether the next one arrives
/// within the wait, moving the clock to it — or past the whole wait; `read`
/// hands the next one out, waiting for it. The waits `poll` was asked for are
/// kept.
struct Wire {
    start: Instant,
    clock: Duration,
    events: std::collections::VecDeque<(Duration, Event)>,
    waits: Vec<Duration>,
}

impl Wire {
    fn new(events: Vec<(u64, Event)>) -> Self {
        Self {
            start: Instant::now(),
            clock: Duration::ZERO,
            events: events
                .into_iter()
                .map(|(ms, event)| (Duration::from_millis(ms), event))
                .collect(),
            waits: Vec::new(),
        }
    }

    /// Every batch the wire yields, each with the time it was handed out.
    fn batches(mut self) -> Vec<(Duration, Vec<Event>)> {
        let mut out = Vec::new();
        while !self.events.is_empty() {
            let left = self.events.len();
            let batch = read_batch_from(&mut self).unwrap();
            // A batch that took nothing would be read again for ever.
            assert!(self.events.len() < left, "a batch takes an event");
            out.push((self.clock, batch));
        }
        out
    }
}

impl EventSource for Wire {
    fn read(&mut self) -> Result<Event> {
        let (at, event) = self.events.pop_front().expect("read past the script");
        self.clock = self.clock.max(at);
        Ok(event)
    }

    fn poll(&mut self, wait: Duration) -> Result<bool> {
        self.waits.push(wait);
        match self.events.front() {
            Some((at, _)) if *at <= self.clock + wait => {
                self.clock = self.clock.max(*at);
                Ok(true)
            }
            _ => {
                self.clock += wait;
                Ok(false)
            }
        }
    }

    fn now(&self) -> Instant {
        self.start + self.clock
    }
}

/// The terminal's own source, where a test can reach it: its clock is the
/// process's monotonic one, and a poll with no wait answers at once — with a
/// terminal or none (CI has none, and the answer is then an error) — so the
/// drain's `poll(ZERO)` can never stall a tick.
#[test]
fn the_terminals_source_keeps_the_clock_and_never_waits_on_a_zero_poll() {
    let before = Instant::now();
    let now = TerminalEvents.now();
    assert!(before <= now && now <= Instant::now());
    let started = Instant::now();
    let _ = TerminalEvents.poll(Duration::ZERO);
    assert!(started.elapsed() < Duration::from_secs(1));
}

fn mouse(kind: MouseEventKind, column: u16) -> Event {
    Event::Mouse(ratatui::crossterm::event::MouseEvent {
        kind,
        column,
        row: 5,
        modifiers: KeyModifiers::NONE,
    })
}

fn drag(column: u16) -> Event {
    mouse(
        MouseEventKind::Drag(ratatui::crossterm::event::MouseButton::Left),
        column,
    )
}

/// One key with nothing behind it is a batch of one, and no tail is chased.
#[test]
fn a_lone_key_is_a_batch_of_one() {
    let mut wire = Wire::new(vec![(0, key(KeyCode::Char('a')))]);
    assert_eq!(
        read_batch_from(&mut wire).unwrap(),
        vec![key(KeyCode::Char('a'))]
    );
    assert_eq!(wire.waits, vec![Duration::ZERO]);
}

/// A burst — two keys in one drain — has its tail chased until no key has
/// arrived for `PASTE_GAP`, so a paste split across console chunks is still
/// one batch; a key's release is dropped on the way, and keeps the chase alive.
#[test]
fn a_burst_has_its_tail_chased_and_releases_dropped() {
    let mut released = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE);
    released.kind = KeyEventKind::Release;
    let batches = Wire::new(vec![
        (0, key(KeyCode::Char('a'))),
        (0, key(KeyCode::Char('b'))),
        // The next console chunk, 15 ms on.
        (15, key(KeyCode::Char('c'))),
        (30, Event::Key(released)),
        (45, key(KeyCode::Enter)),
        (60, key(KeyCode::Char('d'))),
    ])
    .batches();
    assert_eq!(
        batches,
        vec![(
            // The last key at 60 ms, and a gap with none.
            Duration::from_millis(60) + PASTE_GAP,
            vec![
                key(KeyCode::Char('a')),
                key(KeyCode::Char('b')),
                key(KeyCode::Char('c')),
                key(KeyCode::Enter),
                key(KeyCode::Char('d')),
            ]
        )]
    );
}

/// The regression of docs/research/mouse-always-captured.md §3: two drag
/// reports per read, 16 ms apart, for 800 ms. Counted as a paste's burst, the
/// pair started a chase the stream kept alive to its end — one batch, one
/// frame, after the pointer rested. Now each read is a batch of its own,
/// handed out the moment it arrived.
#[test]
fn two_reports_per_read_are_a_batch_each() {
    let mut events = Vec::new();
    for step in 0..=50u16 {
        let at = u64::from(step) * 16;
        events.push((at, drag(step)));
        events.push((at, drag(step + 100)));
    }
    let batches = Wire::new(events).batches();
    assert_eq!(batches.len(), 51);
    for (step, (at, batch)) in (0u16..).zip(&batches) {
        assert_eq!(*at, Duration::from_millis(u64::from(step) * 16));
        assert_eq!(batch, &vec![drag(step), drag(step + 100)]);
    }
}

/// A key typed while the reports stream is handed out with the read it came
/// in — not ~0.65 s later, at the stream's end (§3's measured delay).
#[test]
fn a_key_typed_during_a_stream_of_reports_is_not_held() {
    let mut events = Vec::new();
    for step in 0..=50u16 {
        let at = u64::from(step) * 16;
        events.push((at, drag(step)));
        if step == 10 {
            events.push((at, key(KeyCode::Char('a'))));
        }
        events.push((at, drag(step + 100)));
    }
    let batches = Wire::new(events).batches();
    let (at, batch) = batches
        .iter()
        .find(|(_, batch)| batch.contains(&key(KeyCode::Char('a'))))
        .expect("the key was read");
    assert_eq!(*at, Duration::from_millis(160));
    assert_eq!(batch, &vec![drag(10), key(KeyCode::Char('a')), drag(110)]);
}

/// A real paste's chase collects the reports that arrive meanwhile, but they
/// do not keep it alive: it ends a `PASTE_GAP` after the last key, though the
/// reports go on every 8 ms for most of a second.
#[test]
fn reports_do_not_keep_a_pastes_chase_alive() {
    let mut events = vec![(0, key(KeyCode::Char('a'))), (0, key(KeyCode::Char('b')))];
    for step in 1..=100u16 {
        events.push((u64::from(step) * 8, drag(step)));
    }
    let batches = Wire::new(events).batches();
    let (at, first) = &batches[0];
    assert_eq!(*at, PASTE_GAP);
    assert_eq!(
        first,
        &vec![
            key(KeyCode::Char('a')),
            key(KeyCode::Char('b')),
            drag(1),
            drag(2),
        ]
    );
    // The rest of the stream is a report a batch, each at its own time.
    assert_eq!(batches.len(), 1 + 98);
    assert!(batches[1..].iter().all(|(_, batch)| batch.len() == 1));
}

/// A movement with no button held never reaches the batch — nothing answers a
/// hover, and each one was a frame; a drag, a press and the wheel do.
#[test]
fn a_movement_with_no_button_is_dropped() {
    let left = ratatui::crossterm::event::MouseButton::Left;
    let batches = Wire::new(vec![
        (0, mouse(MouseEventKind::Moved, 1)),
        (0, mouse(MouseEventKind::Moved, 2)),
        (8, mouse(MouseEventKind::Down(left), 2)),
        (16, drag(3)),
        (24, mouse(MouseEventKind::Up(left), 3)),
        (32, mouse(MouseEventKind::ScrollDown, 3)),
    ])
    .batches();
    let kept: Vec<Event> = batches.into_iter().flat_map(|(_, batch)| batch).collect();
    assert_eq!(
        kept,
        vec![
            mouse(MouseEventKind::Down(left), 2),
            drag(3),
            mouse(MouseEventKind::Up(left), 3),
            mouse(MouseEventKind::ScrollDown, 3),
        ]
    );
}

/// A tick whose events were all dropped — movements, a key's release — draws
/// no frame: it would only move the cursor, whose blink Windows Terminal
/// restarts on every move (spec §4.4.1). A tick with a kept event does.
#[test]
fn a_tick_of_dropped_events_marks_nothing_dirty() {
    let mut screen = ChatScreen::new();
    let mut active = ActiveScreen::Chat;
    let mut help = HelpOverlay::new(crate::features::demo::locations());
    let mut back = None;
    let mut clip = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut released = KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE);
    released.kind = KeyEventKind::Release;
    let mut tick = |wire: &mut Wire| {
        let mut dirty = false;
        let quit = handle_input_tick(
            wire,
            &mut screen,
            &mut active,
            &mut help,
            &mut back,
            &cmd_tx,
            &mut clip,
            &mut dirty,
            None,
            TICK,
        )
        .unwrap();
        assert!(!quit);
        dirty
    };
    let mut idle = Wire::new(vec![
        (0, mouse(MouseEventKind::Moved, 1)),
        (0, Event::Key(released)),
        (8, mouse(MouseEventKind::Moved, 2)),
    ]);
    assert!(!tick(&mut idle), "a hover and a release draw nothing");
    assert!(!tick(&mut idle));
    let mut wheel = Wire::new(vec![(0, mouse(MouseEventKind::ScrollUp, 1))]);
    assert!(tick(&mut wheel), "the wheel is a frame");
    let mut quiet = Wire::new(vec![]);
    assert!(!tick(&mut quiet), "a tick with no event at all");
}

/// A frame waits for the folder a path has just entered, and for a slow drive no longer
/// than it takes to notice (docs/research/command-completion.md §3.12).
#[test]
fn a_frame_waits_for_a_folder_and_not_for_long() {
    let mut h = Harness::new();
    h.apply(chat_activated(uuid::Uuid::new_v4()));
    h.drain_commands();
    let at_once = Duration::from_millis(1);
    assert!(
        sent_by_the_loop(&mut h, false).is_empty(),
        "nothing typed, nothing asked"
    );
    assert!(
        !frame_waits_for_folder(&h.screen, &h.active, at_once),
        "none is asked"
    );
    for c in "/file attach ".chars() {
        h.screen
            .handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    let sent = sent_by_the_loop(&mut h, true);
    assert!(
        sent.iter()
            .any(|c| matches!(c, AppCommand::SetDraft(d) if d == "/file attach ")),
        "the draft"
    );
    assert!(
        sent.iter().any(|c| matches!(
            c,
            AppCommand::CommandValues(crate::features::command_values::Asked::Files)
        )),
        "the chat's files"
    );
    let (asker, folder) = the_folder_asked(sent);
    assert!(matches!(asker, PathFor::Command(_)), "the command's");
    assert!(frame_waits_for_folder(&h.screen, &h.active, at_once));
    assert!(!frame_waits_for_folder(&h.screen, &h.active, FOLDER_WAIT));
    let found = crate::features::command_paths::read(asker, &folder, h.screen.loc());
    h.apply(AppEvent::FolderRead {
        asker,
        folder,
        found: found.into(),
    });
    assert!(
        !frame_waits_for_folder(&h.screen, &h.active, at_once),
        "it is here"
    );
}

/// What the loop sends of the screens' requests between frames
/// ([`send_screen_requests`]), checked to say whether a folder was among them — the
/// frame waits for one — and to be sent once: a second pass sends nothing.
fn sent_by_the_loop(h: &mut Harness, folder: bool) -> Vec<AppCommand> {
    assert_eq!(
        send_screen_requests(&mut h.screen, &mut h.active, &h.cmd_tx),
        folder,
        "a folder asked"
    );
    let sent = std::iter::from_fn(|| h.next_command()).collect();
    assert!(
        !send_screen_requests(&mut h.screen, &mut h.active, &h.cmd_tx),
        "nothing new to ask"
    );
    assert!(h.next_command().is_none(), "sent once");
    sent
}

/// The one folder among what the loop sent.
fn the_folder_asked(sent: Vec<AppCommand>) -> (PathFor, String) {
    let mut folders = sent.into_iter().filter_map(|c| match c {
        AppCommand::ReadFolder { asker, folder } => Some((asker, folder)),
        _ => None,
    });
    let asked = folders.next().expect("a folder");
    assert!(folders.next().is_none(), "one folder");
    asked
}

/// A settings field's folder is asked of the orchestrator as a command's is, the frame
/// waits for it, and the answer reaches the field's list; two keys read in one batch are
/// keys under it (docs/research/settings-path-completion.md §3.8, §3.10).
#[test]
fn a_settings_path_is_answered_through_the_loop() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("gemma.gguf"), "1").unwrap();
    let root = format!("{}/", dir.path().display()).replace('\\', "/");
    let mut h = Harness::new();
    let config = crate::shared::config::AppConfig::default();
    let mut settings = SettingsScreen::new(config, Vec::new(), Vec::new());
    settings.edit_model_path(&format!("{root}ge"));
    h.active = ActiveScreen::Settings(Box::new(settings));
    let at_once = Duration::from_millis(1);
    let (asker, folder) = the_folder_asked(sent_by_the_loop(&mut h, true));
    assert!(matches!(asker, PathFor::Field(_)), "the field's");
    assert_eq!(folder, root);
    assert!(frame_waits_for_folder(&h.screen, &h.active, at_once));
    let found = crate::features::command_paths::read(asker, &folder, h.screen.loc());
    h.apply(AppEvent::FolderRead {
        asker,
        folder,
        found: found.into(),
    });
    assert!(
        !frame_waits_for_folder(&h.screen, &h.active, at_once),
        "it is here"
    );
    h.feed_batch(&[KeyCode::Char('m'), KeyCode::Tab]);
    let ActiveScreen::Settings(settings) = &h.active else {
        unreachable!()
    };
    let text = settings.edited_text();
    assert_eq!(
        text,
        Some(format!("{root}gemma.gguf")),
        "completed, not a paste"
    );
}

#[cfg(windows)]
#[test]
fn paste_projection_matches_restores_supplementary_emoji() {
    // The clipboard "hello 😊 world", with the console's lost emoji, reconstructs as
    // "hello  world" (😊 > U+FFFF dropped out) — the projection matches → we take the clipboard.
    assert!(paste_projection_matches("hello 😊 world", "hello  world"));
    // ❤ (U+2764) and the U+FE0F selector — BMP, pass through and stay in the reconstruction.
    assert!(paste_projection_matches("ok ❤\u{FE0F}", "ok ❤\u{FE0F}"));
    // Line breaks are normalized (the clipboard's \n ↔ the reconstruction's \r from Enter).
    assert!(paste_projection_matches("a😊\nb", "a\rb"));
}

#[cfg(windows)]
#[test]
fn paste_projection_rejects_unrelated_clipboard() {
    // A stale/unrelated clipboard doesn't match the reconstruction → we DON'T substitute it.
    assert!(!paste_projection_matches("совсем другое", "hello  world"));
    // An empty reconstruction never matches (no signal that it's the same paste).
    assert!(!paste_projection_matches("😊", ""));
}

#[test]
fn chunk_batch_coalesces_text_run_with_newline() {
    // A run "a Enter b" (as a paste of "a\nb" would arrive on Windows) → one paste;
    // Enter inside the run becomes a line break ('\r' collapses on insertion).
    let batch = vec![
        key(KeyCode::Char('a')),
        key(KeyCode::Enter),
        key(KeyCode::Char('b')),
    ];
    let chunks = chunk_batch(batch);
    assert_eq!(chunks.len(), 1);
    match &chunks[0] {
        Chunk::Paste(s) => assert_eq!(s, "a\rb"),
        _ => panic!("expected a coalesced paste"),
    }
}

#[test]
fn chunk_batch_keeps_multiple_newlines_in_one_paste() {
    // A run with several Enters inside (a multiline paste) → one paste,
    // every Enter is a line break, none of them slips through as a send.
    let batch = vec![
        key(KeyCode::Char('a')),
        key(KeyCode::Enter),
        key(KeyCode::Char('b')),
        key(KeyCode::Enter),
        key(KeyCode::Char('c')),
    ];
    let chunks = chunk_batch(batch);
    assert_eq!(chunks.len(), 1);
    assert!(matches!(&chunks[0], Chunk::Paste(s) if s == "a\rb\rc"));
}

#[test]
fn chunk_batch_single_enter_stays_event() {
    // A single Enter is a send, NOT a paste.
    let chunks = chunk_batch(vec![key(KeyCode::Enter)]);
    assert_eq!(chunks.len(), 1);
    assert!(matches!(chunks[0], Chunk::Event(_)));
}

#[test]
fn chunk_batch_single_char_stays_event() {
    let chunks = chunk_batch(vec![key(KeyCode::Char('x'))]);
    assert_eq!(chunks.len(), 1);
    assert!(matches!(chunks[0], Chunk::Event(_)));
}

#[test]
fn chunk_batch_splits_run_on_arrow() {
    // An arrow breaks the run: "ab" (a paste) + an arrow (an event) + "cd" (a paste).
    let batch = vec![
        key(KeyCode::Char('a')),
        key(KeyCode::Char('b')),
        key(KeyCode::Left),
        key(KeyCode::Char('c')),
        key(KeyCode::Char('d')),
    ];
    let chunks = chunk_batch(batch);
    assert_eq!(chunks.len(), 3);
    assert!(matches!(&chunks[0], Chunk::Paste(s) if s == "ab"));
    assert!(matches!(chunks[1], Chunk::Event(_)));
    assert!(matches!(&chunks[2], Chunk::Paste(s) if s == "cd"));
}

#[test]
fn paste_char_maps_and_filters() {
    assert_eq!(
        paste_char(&KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
        Some('q')
    );
    assert_eq!(
        paste_char(&KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        Some('\r')
    );
    assert_eq!(
        paste_char(&KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
        Some('\t')
    );
    // Ctrl/Alt combinations aren't part of a paste (Ctrl+V, Alt+… are shortcuts).
    assert_eq!(
        paste_char(&KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL)),
        None
    );
    assert_eq!(
        paste_char(&KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)),
        None
    );
}

#[test]
fn collect_press_drops_release_events() {
    let mut batch = Vec::new();
    collect_press(&mut batch, key(KeyCode::Char('a')));
    // A key "release" is dropped (otherwise it would break the paste run).
    let release = Event::Key(KeyEvent::new_with_kind(
        KeyCode::Char('a'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    ));
    collect_press(&mut batch, release);
    assert_eq!(batch.len(), 1);
}

#[test]
fn spell_loader_reloads_only_on_change() {
    let dir = tempfile::tempdir().unwrap();
    let mut loader = SpellLoader::new(dir.path().to_path_buf(), None, dir.path().join("p.txt"));

    loader.maybe_reload(true, &[]);
    assert_eq!(loader.generation, 1);
    loader.maybe_reload(true, &[]); // the same settings — no reload
    assert_eq!(loader.generation, 1);
    loader.maybe_reload(false, &[]); // turned off — a reload
    assert_eq!(loader.generation, 2);
    loader.maybe_reload(true, &["en_US".to_string()]); // a different selection — a reload
    assert_eq!(loader.generation, 3);

    // Wait for the last load's ready checker (an empty directory → disabled).
    let mut got = None;
    for _ in 0..300 {
        if let Some(c) = loader.poll() {
            got = Some(c);
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(got.is_some(), "the background load didn't finish");
    assert!(!got.unwrap().is_enabled());
}

#[test]
fn open_self_model_requests_snapshot_without_opening() {
    // `OpenSelfModel` sends a request to the orchestrator and does NOT open the screen right away —
    // it opens on the reply `SelfModelView` event.
    let screen = ChatScreen::new();
    let mut active = ActiveScreen::Chat;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let quit = dispatch(
        ChatIntent::OpenSelfModel,
        &cmd_tx,
        &screen,
        &mut active,
        &mut back,
    );
    assert!(!quit);
    assert!(matches!(active, ActiveScreen::Chat));
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::RequestSelfModel)
    ));
}

#[test]
fn self_model_view_event_opens_screen() {
    let mut screen = ChatScreen::new();
    let mut active = ActiveScreen::Chat;
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut m = crate::entities::self_model::SelfModel::new(uuid::Uuid::new_v4());
    m.summary = "о себе".into();
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::SelfModelView {
            model: Box::new(Some(m)),
            names: Default::default(),
        },
    );
    assert!(matches!(active, ActiveScreen::SelfModel(_)));
}

#[test]
fn self_model_changed_refreshes_open_screen_only() {
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();

    // The `F3` screen is closed → SelfModelChanged sends nothing.
    let mut active = ActiveScreen::Chat;
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::SelfModelChanged,
    );
    assert!(cmd_rx.try_recv().is_err());

    // The `F3` screen is open → re-request the snapshot.
    let mut active = ActiveScreen::SelfModel(Box::new(SelfModelScreen::new(
        None,
        Default::default(),
        screen.palette(),
        screen.loc(),
        NoteOrder::default(),
    )));
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::SelfModelChanged,
    );
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::RequestSelfModel)
    ));

    // BackgroundTask sets the indicator flag on the chat screen (doesn't panic).
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::BackgroundTask {
            kind: BackgroundKind::Reflection,
            active: true,
        },
    );
}

/// Renders a chat-list screen and returns the buffer dump.
#[cfg(test)]
fn list_dump(list: &mut crate::screens::chat_list::ChatListScreen) -> String {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    term.draw(|f| list.render(f)).unwrap();
    format!("{:?}", term.backend().buffer())
}

#[cfg(test)]
fn summary(title: &str) -> crate::entities::chat::ChatSummary {
    crate::entities::chat::ChatSummary::fixture(title)
}

#[test]
fn chat_search_results_reach_an_open_list_and_are_ignored_when_it_is_closed() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let chats = vec![summary("Альфа"), summary("Бета")];

    // The list is open and in content mode: the results filter it.
    let mut active = ActiveScreen::ChatList(Box::new(ChatListScreen::new(
        chats.clone(),
        None,
        screen.palette(),
        screen.loc(),
    )));
    if let ActiveScreen::ChatList(list) = &mut active {
        // `Ctrl+F` also asks for a search — the other half of the round-trip.
        let intent = list.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
        assert_eq!(intent, Some(ChatListIntent::SearchContent(String::new())));
        dispatch_chat_list(intent.unwrap(), &cmd_tx, &mut screen, &mut active);
    }
    assert!(matches!(cmd_rx.try_recv(), Ok(AppCommand::SearchChats(q)) if q.is_empty()));

    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::ChatSearchResults {
            query: "нечто".into(),
            chat_ids: Some(vec![]),
        },
    );
    if let ActiveScreen::ChatList(list) = &mut active {
        let dump = list_dump(list);
        assert!(
            !dump.contains("Альфа"),
            "the list should be filtered: {dump}"
        );
    } else {
        panic!("the list must stay open");
    }

    // With the list closed the event is dropped — and, crucially, leaves no
    // residue: a list opened afterwards is unfiltered.
    let mut active = ActiveScreen::Chat;
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::ChatSearchResults {
            query: "нечто".into(),
            chat_ids: Some(vec![]),
        },
    );
    assert!(matches!(active, ActiveScreen::Chat), "no screen was opened");

    let mut fresh = ChatListScreen::new(chats, None, screen.palette(), screen.loc());
    let dump = list_dump(&mut fresh);
    assert!(dump.contains("Альфа"), "{dump}");
}

// ---- stage 2b: the message-level search screen ----

#[cfg(test)]
fn message_results() -> AppEvent {
    use crate::features::chat_search::{SearchGroup, SearchHit, build_snippet};
    AppEvent::MessageSearchResults {
        query: "маркер".into(),
        groups: vec![SearchGroup {
            parent: None,
            branch: None,
            chat_id: uuid::Uuid::new_v4(),
            title: "Найденный чат".into(),
            hits: vec![SearchHit {
                message_id: uuid::Uuid::new_v4(),
                role: "user".into(),
                ts: "2026-07-29T10:00:00+00:00".into(),
                snippet: build_snippet("сообщение про маркер", "маркер", 160),
            }],
        }],
        total: 1,
    }
}

/// The full `Ctrl+G` round-trip: the chat list asks, the orchestrator answers,
/// and the reply — not the key press — is what opens the screen (the same shape
/// as `RequestSelfModel`/`SelfModelView`, because the index lives over there).
#[test]
fn ctrl_g_in_content_mode_opens_the_message_search_screen() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::ChatList(Box::new(ChatListScreen::new(
        vec![summary("Альфа")],
        None,
        screen.palette(),
        screen.loc(),
    )));

    let ctrl = |c: char| KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL);
    if let ActiveScreen::ChatList(list) = &mut active {
        list.handle_key(ctrl('f')); // into content mode
        list.handle_key(KeyEvent::new(KeyCode::Char('м'), KeyModifiers::NONE));
        let intent = list.handle_key(ctrl('g'));
        assert_eq!(
            intent,
            Some(ChatListIntent::SearchMessages {
                query: "м".into(),
                sort: SortMode::Modified,
            })
        );
        dispatch_chat_list(intent.unwrap(), &cmd_tx, &mut screen, &mut active);
    }
    // The command goes out; the list is still on screen (nothing to show yet).
    let mut sent = Vec::new();
    while let Ok(c) = cmd_rx.try_recv() {
        sent.push(c);
    }
    assert!(
        sent.iter()
            .any(|c| matches!(c, AppCommand::SearchMessages { query, .. } if query == "м")),
        "{sent:?}"
    );
    assert!(matches!(active, ActiveScreen::ChatList(_)));

    // The reply opens it.
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        message_results(),
    );
    assert!(matches!(active, ActiveScreen::Search(_)));

    // A later reply refreshes it in place rather than stacking a second one.
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        message_results(),
    );
    assert!(matches!(active, ActiveScreen::Search(_)));
}

/// `Enter` on a hit is stage 2a's jump: the chat opens on that message and the
/// results close, exactly as `Switch` closes the chat list — **when the chat
/// arrives**, so the previous one is never shown in between.
#[test]
fn opening_a_hit_jumps_to_the_message_and_leaves_the_results() {
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        message_results(),
    );

    let (chat, message) = match &mut active {
        ActiveScreen::Search(search) => {
            let intent = search.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
            match intent {
                Some(crate::screens::search::SearchIntent::OpenHit {
                    chat,
                    message,
                    query,
                }) => {
                    // The screen is the last place that knows which query these
                    // results answer, so the intent has to carry it (fork S3(b)).
                    assert_eq!(query, "маркер");
                    assert!(!dispatch_any(
                        AnyIntent::Search(crate::screens::search::SearchIntent::OpenHit {
                            chat,
                            message,
                            query
                        }),
                        &cmd_tx,
                        &mut screen,
                        &mut active,
                        &mut back,
                    ));
                    (chat, message)
                }
                other => panic!("expected OpenHit, got {other:?}"),
            }
        }
        _ => panic!("the screen must be open"),
    };

    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::OpenChatAt { chat: c, message: m, query })
            if c == chat && m == message && query == "маркер"
    ));
    assert!(
        matches!(active, ActiveScreen::Search(_)),
        "the chat screen still holds the previous chat — the results stay"
    );
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        chat_activated(chat),
    );
    assert!(matches!(active, ActiveScreen::Chat), "the results close");
}

/// `Esc` goes back to the chat list **still searching for the same query** —
/// dropping the user into a blank title-mode list would throw away the search
/// that got them here. The results are refetched by the usual round-trip.
#[test]
fn esc_from_the_results_returns_to_the_list_still_searching() {
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        message_results(),
    );

    let quit = dispatch_any(
        AnyIntent::Search(crate::screens::search::SearchIntent::Close),
        &cmd_tx,
        &mut screen,
        &mut active,
        &mut back,
    );
    assert!(!quit);
    match &mut active {
        ActiveScreen::ChatList(list) => {
            let dump = list_dump(list);
            assert!(dump.contains("маркер"), "the query must come back: {dump}");
        }
        _ => panic!("expected the chat list"),
    }
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::SearchChats(q)) if q == "маркер"
    ));
}

/// The silent-match-site trap (docs/history/chat-search-stage2.md §1.6): a new screen
/// is only as safe as the arms that *replace* the active one. `SelfModelView`
/// is the stealer — its `_ =>` arm would swap a results list the user is
/// reading for an unrelated snapshot — and the `Settings` broadcast is the one
/// that must reach it, or the theme and UI language would never update.
#[test]
fn the_search_screen_survives_settings_and_self_model_events() {
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        message_results(),
    );
    assert!(matches!(active, ActiveScreen::Search(_)));

    // A late self-model snapshot must not replace it.
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::SelfModelView {
            model: Box::new(None),
            names: Default::default(),
        },
    );
    assert!(
        matches!(active, ActiveScreen::Search(_)),
        "the results were stolen by an unrelated event"
    );

    // The settings broadcast reaches it: switching the UI language to English
    // must be visible on the screen.
    let mut config = crate::shared::config::AppConfig::default();
    config.interface.language = crate::shared::i18n::Lang::En;
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::Settings {
            config: Box::new(config),
            profiles: Vec::new(),
            language_locked: Vec::new(),
            mcp: Default::default(),
            secrets_present: Vec::new(),
        },
    );
    match &mut active {
        ActiveScreen::Search(search) => {
            use ratatui::Terminal;
            use ratatui::backend::TestBackend;
            let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
            term.draw(|f| search.render(f)).unwrap();
            let dump = format!("{:?}", term.backend().buffer());
            assert!(
                dump.contains("Matching messages"),
                "the locale broadcast must reach the screen: {dump}"
            );
        }
        _ => panic!("the screen must still be open"),
    }
}

/// The names reach the chat screen's feed even while another screen is on top
/// (the event is applied to the chat unconditionally, like `ChatList`).
#[test]
fn character_names_event_reaches_the_feed() {
    use crate::entities::message::Message;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::SelfModel(Box::new(SelfModelScreen::new(
        None,
        Default::default(),
        screen.palette(),
        screen.loc(),
        NoteOrder::default(),
    )));
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::CharacterNames(crate::entities::profile::CharacterNames {
            user: "Gaia".into(),
            assistant: String::new(),
            system: String::new(),
        }),
    );

    screen.activate_chat(
        uuid::Uuid::new_v4(),
        "chat".into(),
        &[Message::user("hi")],
        "",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    let mut term = Terminal::new(TestBackend::new(60, 12)).unwrap();
    term.draw(|f| screen.render(f)).unwrap();
    let dump = format!("{:?}", term.backend().buffer());
    assert!(dump.contains("GAIA"), "{dump}");
}

/// The transcript's persona bubble is built by `activate_chat` from the child
/// view, so the view must be applied **before** it (its documented contract).
/// The screen-level tests call the pair by hand in the right order — only an
/// event-level test can catch the dispatch applying them backwards: a
/// transcript opening without its persona, and the chat opened *next*
/// inheriting one that is not its own.
#[test]
fn a_transcript_opens_with_its_persona_and_the_next_chat_does_not_inherit_it() {
    use crate::app::events::ChildView;
    use crate::entities::message::Message;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    let dump = |screen: &mut ChatScreen| {
        let mut term = Terminal::new(TestBackend::new(60, 20)).unwrap();
        term.draw(|f| screen.render(f)).unwrap();
        format!("{:?}", term.backend().buffer())
    };

    // Opening a transcript straight from a chat (the view was `None` so far).
    let parent = uuid::Uuid::new_v4();
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::ChatActivated {
            id: uuid::Uuid::new_v4(),
            title: "Critic".into(),
            messages: vec![Message::user("the task")],
            draft: String::new(),
            feed_view: FeedView::default(),
            landing: FeedLanding::Tail,
            compaction: None,
            child: Some(ChildView {
                parent,
                parent_title: "Space".into(),
                system_message: "Critic persona".into(),
            }),
            live_turn: None,
        },
    );
    assert!(screen.read_only());
    // The persona text alone, not the role header: the header is a locale
    // string, and how the bubble is headed is the screen tests' business —
    // this test is only about the event applying the view in time.
    let on_transcript = dump(&mut screen);
    assert!(
        on_transcript.contains("Critic persona"),
        "the persona must head the transcript's feed: {on_transcript}"
    );

    // Back to the parent: its feed must not inherit the transcript's persona.
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        chat_activated(parent),
    );
    assert!(!screen.read_only());
    let on_parent = dump(&mut screen);
    assert!(
        !on_parent.contains("Critic persona"),
        "a chat never shows a system bubble: {on_parent}"
    );
}

// ---- the way back from a chat opened out of the search results ----

/// A results snapshot with **known** ids, so a test can activate the very chat a
/// jump targets — and a different one.
#[cfg(test)]
fn message_results_for(chat: uuid::Uuid, messages: &[uuid::Uuid]) -> AppEvent {
    use crate::features::chat_search::{SearchGroup, SearchHit, build_snippet};
    AppEvent::MessageSearchResults {
        query: "маркер".into(),
        groups: vec![SearchGroup {
            parent: None,
            branch: None,
            chat_id: chat,
            title: "Найденный чат".into(),
            hits: messages
                .iter()
                .map(|id| SearchHit {
                    message_id: *id,
                    role: "user".into(),
                    ts: "2026-07-29T10:00:00+00:00".into(),
                    snippet: build_snippet("сообщение про маркер", "маркер", 160),
                })
                .collect(),
        }],
        total: messages.len(),
    }
}

/// What the orchestrator answers with, whatever route opened the chat.
#[cfg(test)]
fn chat_activated(id: uuid::Uuid) -> AppEvent {
    AppEvent::ChatActivated {
        id,
        title: "чат".into(),
        messages: Vec::new(),
        draft: String::new(),
        feed_view: FeedView::default(),
        landing: FeedLanding::Tail,
        compaction: None,
        child: None,
        live_turn: None,
    }
}

/// Opens the results, moves the selection down one, and opens that hit — the
/// real path, key presses included, **through the activation the jump asks
/// for**: the results give way, and are stashed, when the chat arrives and not
/// before. Returns the chat it jumped into.
#[cfg(test)]
fn jump_to_second_hit(
    screen: &mut ChatScreen,
    active: &mut ActiveScreen,
    back: &mut Option<Back>,
    clip: &mut Option<arboard::Clipboard>,
    cmd_tx: &UnboundedSender<AppCommand>,
) -> uuid::Uuid {
    let chat = uuid::Uuid::new_v4();
    let hits = [uuid::Uuid::new_v4(), uuid::Uuid::new_v4()];
    apply_event(
        screen,
        active,
        back,
        clip,
        cmd_tx,
        message_results_for(chat, &hits),
    );
    let intent = match active {
        ActiveScreen::Search(search) => {
            search.handle_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
            search.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        }
        _ => panic!("the results must be open"),
    };
    assert!(
        matches!(intent, Some(SearchIntent::OpenHit { .. })),
        "expected OpenHit, got {intent:?}"
    );
    dispatch_any(
        AnyIntent::Search(intent.unwrap()),
        cmd_tx,
        screen,
        active,
        back,
    );
    assert!(
        matches!(active, ActiveScreen::Search(_)),
        "the results stay until the chat is there"
    );
    apply_event(screen, active, back, clip, cmd_tx, chat_activated(chat));
    chat
}

/// Opening a hit **stashes the live screen** rather than dropping it: the
/// selection and scroll are what makes coming back worth anything, and
/// re-running the query would lose both.
#[test]
fn opening_a_hit_stashes_the_live_results_for_the_way_back() {
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;

    let chat = jump_to_second_hit(&mut screen, &mut active, &mut back, &mut clip, &cmd_tx);

    assert!(matches!(active, ActiveScreen::Chat), "the results give way");
    let ret = back.as_ref().expect("the results must be stashed");
    assert_eq!(
        ret.chat(),
        chat,
        "the stash remembers where the jump landed"
    );
    match ret {
        Back::Search { screen, .. } => {
            assert_eq!(screen.selected(), 1, "with the selection intact")
        }
        Back::Link { .. } | Back::Tasks { .. } => panic!("a hit stashes the results, not a chat"),
    }
}

/// The defect this fixes: `Esc` in a chat reached from a hit goes **one step
/// back — to the results**, selection and all, so the user can keep working
/// through the hits. The *next* `Esc` goes on to the chat list, as it always
/// did.
#[test]
fn esc_after_a_jump_returns_to_the_results_then_on_to_the_chat_list() {
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;

    let chat = jump_to_second_hit(&mut screen, &mut active, &mut back, &mut clip, &cmd_tx);
    // The activation the jump itself asked for — it must not read as leaving.
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        chat_activated(chat),
    );
    assert!(
        back.is_some(),
        "the jump's own activation kept the way back"
    );

    dispatch(
        ChatIntent::OpenChatList,
        &cmd_tx,
        &screen,
        &mut active,
        &mut back,
    );
    match &active {
        ActiveScreen::Search(search) => assert_eq!(
            search.selected(),
            1,
            "the same results came back, not a fresh search"
        ),
        _ => panic!("expected the results screen"),
    }
    assert!(
        back.is_none(),
        "the way back is one step deep, and consumed"
    );

    // And the second `Esc` behaves exactly as it did before.
    dispatch_any(
        AnyIntent::Search(SearchIntent::Close),
        &cmd_tx,
        &mut screen,
        &mut active,
        &mut back,
    );
    assert!(matches!(active, ActiveScreen::ChatList(_)));
}

/// `Esc` resolves against the stash, not against how the chat was reached — the
/// chat screen cannot know either (FSD), it only ever says "go back".
#[test]
fn esc_honours_a_stashed_result_screen() {
    let screen = ChatScreen::new();
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    let mut back = Some(Back::Search {
        screen: Box::new(SearchScreen::new(
            "маркер".into(),
            Vec::new(),
            0,
            screen.palette(),
            screen.loc(),
        )),
        chat: uuid::Uuid::new_v4(),
    });

    dispatch(
        ChatIntent::OpenChatList,
        &cmd_tx,
        &screen,
        &mut active,
        &mut back,
    );
    assert!(matches!(active, ActiveScreen::Search(_)));
    assert!(back.is_none());
}

/// A chat reached the ordinary way has nothing behind it — `Esc` opens the chat
/// list, unchanged.
#[test]
fn esc_in_a_chat_reached_normally_opens_the_chat_list() {
    let screen = ChatScreen::new();
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    let mut back = None;

    dispatch(
        ChatIntent::OpenChatList,
        &cmd_tx,
        &screen,
        &mut active,
        &mut back,
    );
    assert!(matches!(active, ActiveScreen::ChatList(_)));
}

/// The whole risk of the feature: a stale stash must never resurrect results for
/// a chat the user reached another way. Two routes, both funnelling through
/// `ChatActivated`.
#[test]
fn a_stale_return_is_forgotten_when_another_chat_is_opened() {
    // Route 1 — picking a chat in the list (`Enter`).
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;
    jump_to_second_hit(&mut screen, &mut active, &mut back, &mut clip, &cmd_tx);
    let other = uuid::Uuid::new_v4();
    dispatch_chat_list(
        ChatListIntent::Switch(other),
        &cmd_tx,
        &mut screen,
        &mut active,
    );
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        chat_activated(other),
    );
    assert!(
        back.is_none(),
        "another chat means the results are behind us"
    );
    dispatch(
        ChatIntent::OpenChatList,
        &cmd_tx,
        &screen,
        &mut active,
        &mut back,
    );
    assert!(
        matches!(active, ActiveScreen::ChatList(_)),
        "`Esc` must not resurrect stale results"
    );

    // Route 2 — `Ctrl+N` from the chat (a brand-new chat is still another chat).
    let mut active = ActiveScreen::Chat;
    let mut back = None;
    jump_to_second_hit(&mut screen, &mut active, &mut back, &mut clip, &cmd_tx);
    let intent = screen.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
    assert_eq!(intent, Some(ChatIntent::NewChat { profile_id: None }));
    dispatch(intent.unwrap(), &cmd_tx, &screen, &mut active, &mut back);
    let fresh = uuid::Uuid::new_v4();
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        chat_activated(fresh),
    );
    assert!(back.is_none());
    dispatch(
        ChatIntent::OpenChatList,
        &cmd_tx,
        &screen,
        &mut active,
        &mut back,
    );
    assert!(matches!(active, ActiveScreen::ChatList(_)));
}

/// The counterpart that makes the "a *different* chat" test meaningful:
/// re-activating the **same** chat (regeneration, deleting an exchange, a repeat
/// jump) rebuilds the feed without leaving it, so the way back survives.
#[test]
fn re_activating_the_same_chat_keeps_the_way_back() {
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;

    let chat = jump_to_second_hit(&mut screen, &mut active, &mut back, &mut clip, &cmd_tx);
    for _ in 0..2 {
        apply_event(
            &mut screen,
            &mut active,
            &mut back,
            &mut clip,
            &cmd_tx,
            chat_activated(chat),
        );
    }
    assert!(back.is_some(), "a feed rebuild is not leaving the chat");
}

/// The status bar is the only on-screen answer to "where does `Esc` go", and
/// this is the flow where getting it wrong surprised someone. The hint is
/// **derived** from the back-stack every frame, so it cannot drift from the key:
/// stashed → the results label, cleared → the chats label.
#[test]
fn the_status_bar_esc_hint_follows_the_stashed_results() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let chats =
        crate::shared::i18n::locale(crate::shared::i18n::Lang::Ru).t("ui.status.hotkey.chats");
    let results =
        crate::shared::i18n::locale(crate::shared::i18n::Lang::Ru).t("ui.status.hotkey.results");

    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut active = ActiveScreen::Chat;

    // What the loop does before every frame.
    let bar = |screen: &mut ChatScreen, back: &Option<Back>| {
        screen.set_esc_target(esc_target(back));
        let mut term = Terminal::new(TestBackend::new(100, 20)).unwrap();
        term.draw(|f| screen.render(f)).unwrap();
        format!("{:?}", term.backend().buffer())
    };

    jump_to_second_hit(&mut screen, &mut active, &mut back, &mut clip, &cmd_tx);
    let dump = bar(&mut screen, &back);
    assert!(dump.contains(results), "the way back must be advertised");
    assert!(!dump.contains(chats), "{dump}");

    // Leaving for another chat clears the stash — and the hint follows.
    let other = uuid::Uuid::new_v4();
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        chat_activated(other),
    );
    let dump = bar(&mut screen, &back);
    assert!(dump.contains(chats), "{dump}");
    assert!(
        !dump.contains(results),
        "a stale hint would point at results that are gone"
    );
}

// ---------- completing a command (docs/research/command-completion.md §3.10) ----------

/// Two keys in one batch read as a paste, and `Enter`, `Enter` is the ordinary way to
/// finish a command and run it. The second is dropped: no frame has shown the line the
/// first one left. A `Tab` glued to a letter completes rather than typing four spaces —
/// and with no command in the box both are the paste they always were.
#[test]
fn keys_bunched_into_one_batch_complete_a_command() {
    let mut h = Harness::new();
    for c in ['/', 'e', 'x', 'i'] {
        h.feed(Event::Key(KeyEvent::new(
            KeyCode::Char(c),
            KeyModifiers::NONE,
        )));
    }
    assert!(!h.feed_batch(&[KeyCode::Enter, KeyCode::Enter]), "no quit");
    assert_eq!(h.screen.input_text(), "/exit");
    assert!(h.feed_batch(&[KeyCode::Enter]), "seen now, and it quits");

    let mut h = Harness::new();
    h.feed_batch(&[
        KeyCode::Char('/'),
        KeyCode::Char('n'),
        KeyCode::Char('o'),
        KeyCode::Tab,
    ]);
    assert_eq!(h.screen.input_text(), "/notes");

    let mut h = Harness::new();
    h.feed_batch(&[KeyCode::Char('a'), KeyCode::Tab]);
    h.feed_batch(&[KeyCode::Enter, KeyCode::Enter]);
    assert_eq!(h.screen.input_text(), "a    \n\n", "a paste stays a paste");
}

// ---------- following a `chat://` reference (spec §11.3, fork F6) ----------

/// The runtime loop's state, owned in one place: `dispatch` and `apply_event`
/// each take four or five of these, and spelling them out per test is what made
/// the reference tests near-copies of one another (docs/lessons.md §2 — the
/// duplication gate's fifth recurrence, this time in fixtures written here).
struct Harness {
    screen: ChatScreen,
    active: ActiveScreen,
    help: HelpOverlay,
    back: Option<Back>,
    clip: Option<arboard::Clipboard>,
    cmd_tx: UnboundedSender<AppCommand>,
    cmd_rx: tokio::sync::mpsc::UnboundedReceiver<AppCommand>,
}

impl Harness {
    fn new() -> Self {
        let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
        Self {
            screen: ChatScreen::new(),
            active: ActiveScreen::Chat,
            help: HelpOverlay::new(crate::features::demo::locations()),
            back: None,
            clip: None,
            cmd_tx,
            cmd_rx,
        }
    }

    /// One event through the input pipeline (a single-event batch); returns
    /// `true` when quitting was requested.
    fn feed(&mut self, ev: Event) -> bool {
        process_input_batch(
            vec![ev],
            &mut self.screen,
            &mut self.active,
            &mut self.help,
            &mut self.back,
            &self.cmd_tx,
            &mut self.clip,
        )
    }

    /// Several keys read in one batch, as a slow frame or an SSH link delivers them.
    fn feed_batch(&mut self, keys: &[KeyCode]) -> bool {
        process_input_batch(
            keys.iter()
                .map(|code| Event::Key(KeyEvent::new(*code, KeyModifiers::NONE)))
                .collect(),
            &mut self.screen,
            &mut self.active,
            &mut self.help,
            &mut self.back,
            &self.cmd_tx,
            &mut self.clip,
        )
    }

    fn apply(&mut self, event: AppEvent) {
        apply_event(
            &mut self.screen,
            &mut self.active,
            &mut self.back,
            &mut self.clip,
            &self.cmd_tx,
            event,
        );
    }

    fn dispatch(&mut self, intent: ChatIntent) {
        dispatch(
            intent,
            &self.cmd_tx,
            &self.screen,
            &mut self.active,
            &mut self.back,
        );
    }

    /// The next command the loop sent, if any (the queue is drained as read).
    fn next_command(&mut self) -> Option<AppCommand> {
        self.cmd_rx.try_recv().ok()
    }

    fn drain_commands(&mut self) {
        while self.cmd_rx.try_recv().is_ok() {}
    }

    /// Opens the results and jumps into the second hit, through the
    /// activation that jump asks for. Returns the chat it landed in.
    fn arrive_from_a_search_hit(&mut self) -> uuid::Uuid {
        jump_to_second_hit(
            &mut self.screen,
            &mut self.active,
            &mut self.back,
            &mut self.clip,
            &self.cmd_tx,
        )
    }

    /// Reads `origin`, follows a `chat://` reference to `target`, and applies
    /// the activation the switch asks for — the state every test below starts
    /// from. Returns `(origin, target)`.
    fn follow_a_reference(&mut self) -> (uuid::Uuid, uuid::Uuid) {
        let (origin, target) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        self.apply(chat_activated(origin));
        self.dispatch(ChatIntent::OpenChatLink(target));
        self.apply(chat_activated(target));
        (origin, target)
    }
}

/// `Esc` after following a reference goes back to the conversation it was
/// followed **from**, not to the chat list — the user drilled down exactly as
/// they do from a search hit. The next `Esc` goes on to the list, as it always
/// did.
#[test]
fn esc_after_following_a_reference_returns_to_the_previous_chat() {
    let mut h = Harness::new();
    let (origin, target) = h.follow_a_reference();

    assert!(
        matches!(
            h.next_command(),
            Some(AppCommand::OpenChat { chat, landing: FeedLanding::Top }) if chat == target
        ),
        "the conversation a reference names is opened at its first row"
    );
    assert!(
        h.back.is_some(),
        "the switch's own activation is not leaving"
    );
    assert_eq!(
        esc_target(&h.back),
        EscTarget::PreviousChat,
        "and the bar says so"
    );

    h.dispatch(ChatIntent::OpenChatList);
    assert!(
        matches!(
            h.next_command(),
            // No frame was drawn here, so there was no row to keep: the tail.
            Some(AppCommand::OpenChat { chat, landing: FeedLanding::Tail }) if chat == origin
        ),
        "back to where the reference was followed from"
    );
    assert!(
        matches!(h.active, ActiveScreen::Chat),
        "we stay in the chat"
    );
    assert!(h.back.is_none(), "one step deep, and consumed");
    assert_eq!(esc_target(&h.back), EscTarget::ChatList);

    // The next `Esc` opens the chat list, exactly as it always did.
    h.dispatch(ChatIntent::OpenChatList);
    assert!(matches!(h.active, ActiveScreen::ChatList(_)));
}

/// The way back keeps **where** in the conversation the reference was
/// followed (docs/research/feed-landing.md §3.5): the row the feed was on is
/// read when the reference is followed, sent back with `Esc`, and the frame
/// the person left is the frame they return to — the reference under their
/// eyes, where the feed used to come back at its last row.
#[test]
fn the_way_back_from_a_reference_is_the_row_it_was_followed_from() {
    let mut h = Harness::new();
    let (origin, target) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
    use crate::entities::message::Message;
    let messages: Vec<Message> = (0..40)
        .map(|i| Message::user(format!("реплика-{i}")))
        .collect();
    let open = |landing: FeedLanding| AppEvent::ChatActivated {
        id: origin,
        title: "чат".into(),
        messages: messages.clone(),
        draft: String::new(),
        feed_view: FeedView::default(),
        landing,
        compaction: None,
        child: None,
        live_turn: None,
    };
    // The chat screen's frame, as text.
    let frame = |h: &mut Harness| {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        term.draw(|f| h.screen.render(f)).unwrap();
        format!("{:?}", term.backend().buffer())
    };
    h.apply(open(FeedLanding::Tail));
    let tail = frame(&mut h);
    h.feed(Event::Key(KeyEvent::new(
        KeyCode::PageUp,
        KeyModifiers::NONE,
    )));
    let left = frame(&mut h);
    assert_ne!(left, tail, "precondition: the feed is scrolled away");
    h.drain_commands();

    h.dispatch(ChatIntent::OpenChatLink(target));
    let Some(Back::Link {
        place: Some(place), ..
    }) = &h.back
    else {
        panic!("the stash keeps the row the feed was on");
    };
    let place = *place;
    h.drain_commands();
    h.apply(chat_activated(target));

    h.dispatch(ChatIntent::OpenChatList);
    let landing = match h.next_command() {
        Some(AppCommand::OpenChat { chat, landing }) if chat == origin => landing,
        other => panic!("back to the chat the reference was followed from: {other:?}"),
    };
    assert_eq!(landing, FeedLanding::Place(place));
    h.apply(open(landing));
    assert_eq!(frame(&mut h), left, "the frame that was left");
}

/// A turn the app started on a notice reaches the screen as one nobody asked
/// for (`AppEvent::GenerationStarted::woken`): a reader elsewhere in the
/// conversation keeps their rows, where every turn's start used to send the
/// feed to its last row. A turn that was asked for still does
/// (docs/research/feed-landing.md §3.6).
#[test]
fn a_woken_turns_start_leaves_a_reader_where_they_are() {
    use crate::entities::message::Message;
    let mut h = Harness::new();
    let chat = uuid::Uuid::new_v4();
    let messages: Vec<Message> = (0..40)
        .map(|i| Message::user(format!("реплика-{i}")))
        .collect();
    h.apply(AppEvent::ChatActivated {
        id: chat,
        title: "чат".into(),
        messages,
        draft: String::new(),
        feed_view: FeedView::default(),
        landing: FeedLanding::Tail,
        compaction: None,
        child: None,
        live_turn: None,
    });
    // The feed's rows, less the border column the scrollbar is drawn on.
    let rows = |h: &mut Harness| -> Vec<String> {
        let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        term.draw(|f| h.screen.render(f)).unwrap();
        let buf = term.backend().buffer().clone();
        (1..18)
            .map(|y| (0..79).map(|x| buf[(x, y)].symbol()).collect())
            .collect()
    };
    let tail = rows(&mut h);
    h.feed(Event::Key(KeyEvent::new(
        KeyCode::PageUp,
        KeyModifiers::NONE,
    )));
    let reading = rows(&mut h);
    assert_ne!(reading, tail, "precondition: scrolled away from the tail");

    let started = |woken: bool| AppEvent::GenerationStarted {
        generation_id: uuid::Uuid::new_v4(),
        model: None,
        continuation: false,
        woken,
    };
    h.apply(started(true));
    assert_eq!(rows(&mut h), reading, "a woken turn moved nothing");

    h.apply(started(false));
    assert_ne!(rows(&mut h), reading, "a turn asked for is shown");
}

/// Leaving by an ordinary route drops the way back — the same funnel and the
/// same rule the search half obeys.
#[test]
fn an_ordinary_chat_switch_drops_the_reference_way_back() {
    let mut h = Harness::new();
    let (_, target) = h.follow_a_reference();

    // Re-activating the *same* chat (a regeneration, `Ctrl+E`) is not leaving.
    h.apply(chat_activated(target));
    assert!(h.back.is_some());

    // Picking a third chat in the list is.
    h.apply(chat_activated(uuid::Uuid::new_v4()));
    assert!(h.back.is_none(), "no longer where we came from");
}

/// Following a reference out of a chat opened from a search hit replaces the
/// stash rather than keeping both: the most recent step down is the one `Esc`
/// undoes. Before this the hits were simply discarded by the switch, so this is
/// strictly more than was there.
#[test]
fn following_a_reference_replaces_a_stashed_result_screen() {
    let mut h = Harness::new();
    let from_hit = h.arrive_from_a_search_hit();
    assert!(matches!(h.back, Some(Back::Search { .. })));
    h.drain_commands();

    let target = uuid::Uuid::new_v4();
    h.dispatch(ChatIntent::OpenChatLink(target));
    match &h.back {
        Some(Back::Link { origin, chat, .. }) => {
            assert_eq!(*origin, from_hit, "back to the chat the hit opened");
            assert_eq!(*chat, target);
        }
        _ => panic!("the reference owns the way back now"),
    }
}

/// A way back is for someone *looking* at the chat they drilled into. Working
/// in it — sending, regenerating, taking back an exchange, compacting,
/// attaching a file — means they have arrived, and `Esc` goes back to meaning
/// "the chat list".
#[test]
fn working_in_the_chat_you_arrived_at_drops_the_way_back() {
    for intent in [
        ChatIntent::Send("привет".into()),
        ChatIntent::RegenerateLast,
        ChatIntent::DeleteLastExchange,
        ChatIntent::Impersonate {
            seed: String::new(),
        },
        ChatIntent::Compact,
        ChatIntent::FileAttach {
            path: "заметки.txt".into(),
        },
        ChatIntent::FileRemove {
            target: "#1".into(),
        },
    ] {
        let mut h = Harness::new();
        h.follow_a_reference();
        assert!(h.back.is_some(), "{intent:?}: still just looking");

        h.dispatch(intent.clone());
        assert!(h.back.is_none(), "{intent:?} must drop the way back");
        assert_eq!(esc_target(&h.back), EscTarget::ChatList);
    }
}

/// …and the boundary: reading and looking are not arriving. Staging an image is
/// turn-scoped and never stored, so it is on this side too. The draft is absent
/// because it never reaches `dispatch` at all — the loop polls
/// `take_dirty_draft` and sends `SetDraft` itself, so typing without sending
/// cannot drop the way back by construction.
#[test]
fn reading_and_looking_keep_the_way_back() {
    for intent in [
        ChatIntent::SetFeedView(FeedView::default()),
        ChatIntent::FileList,
        ChatIntent::ImageAttach {
            path: "снимок.png".into(),
        },
        ChatIntent::ImageList,
        ChatIntent::Cancel,
    ] {
        let mut h = Harness::new();
        h.follow_a_reference();

        h.dispatch(intent.clone());
        assert!(h.back.is_some(), "{intent:?} must keep the way back");
    }
}

/// A typed command's intent must reach the orchestrator **after** the draft
/// flush that empties the box. The loop's own flush runs at the top of the
/// *next* iteration — one step behind the intent — and every handler that read
/// `chat.draft` in between saw the spent command: `/takeback` glued it onto the
/// restored message, `/regen` re-loaded it into the box via `ChatActivated`,
/// `/clone` copied it into the clone, and `/new` left it as the old chat's
/// saved draft. The pre-dispatch flush in `handle_key_event` is the one seam
/// that closes the class (docs/history/commands-stage3.md §2); this test pins the
/// order, so re-ordering the flush after the dispatch goes red.
#[test]
fn a_command_intent_is_preceded_by_the_empty_draft_flush() {
    let mut h = Harness::new();
    h.apply(chat_activated(uuid::Uuid::new_v4()));
    h.drain_commands();

    // One event per batch: a burst of key events in a single batch is taken
    // for a paste and coalesced into text, which never sends.
    for c in "/takeback".chars() {
        h.feed(Event::Key(KeyEvent::new(
            KeyCode::Char(c),
            KeyModifiers::NONE,
        )));
    }
    h.feed(key(KeyCode::Enter));

    let mut got = Vec::new();
    while let Some(cmd) = h.next_command() {
        got.push(cmd);
    }
    let delete = got
        .iter()
        .position(|c| matches!(c, AppCommand::DeleteLastExchange))
        .expect("the takeback command was dispatched");
    assert!(delete > 0, "nothing preceded the intent: {got:?}");
    assert!(
        matches!(&got[delete - 1], AppCommand::SetDraft(d) if d.is_empty()),
        "the empty draft flush must land right before the intent: {got:?}"
    );
}

/// The same rule holds for the search half — one back-stack, one meaning of
/// "you have arrived", so the results are not restored under someone who has
/// started working in the chat a hit opened.
#[test]
fn working_after_a_search_jump_drops_the_results_too() {
    let mut h = Harness::new();
    h.arrive_from_a_search_hit();
    assert!(matches!(h.back, Some(Back::Search { .. })));

    h.dispatch(ChatIntent::Send("продолжим здесь".into()));
    assert!(h.back.is_none());

    // `Esc` now opens the chat list, as it does from any ordinary chat.
    h.dispatch(ChatIntent::OpenChatList);
    assert!(matches!(h.active, ActiveScreen::ChatList(_)));
}

/// `F1` opens the help over any screen — routed above the active screen's
/// handler, which keeps no `F1` arm of its own — and while the dialog is open
/// the keys belong to it (spec §11.7, docs/history/help-hotkeys-context.md stage 2).
#[test]
fn f1_opens_the_help_over_any_screen_and_owns_the_keys() {
    let mut h = Harness::new();
    // From the chat: the remembered (default) tab, chat context.
    h.feed(key(KeyCode::F(1)));
    let state = h.help.open.as_ref().expect("the dialog opened");
    assert_eq!(
        (state.tab, state.context),
        (HelpTab::Hotkeys, HelpContext::Chat)
    );
    // While open, keys go to the dialog: a character neither closes it nor
    // lands in the chat's input box (the draft never goes dirty).
    h.feed(key(KeyCode::Char('x')));
    assert!(
        h.help.open.is_some(),
        "a stray key must not close the dialog"
    );
    assert!(
        h.screen.take_dirty_draft().is_none(),
        "input leaked under the dialog"
    );
    // Esc closes it, back to the covered screen.
    h.feed(key(KeyCode::Esc));
    assert!(h.help.open.is_none());

    // From a non-chat screen: "Shortcuts" is forced and the context is that
    // screen's — the anchor itself is consumed at render and pinned in
    // `widgets::help_dialog::tests::a_non_chat_open_lands_on_its_section`.
    h.active = ActiveScreen::SelfModel(Box::new(SelfModelScreen::new(
        None,
        Default::default(),
        Palette::default(),
        h.screen.loc(),
        NoteOrder::default(),
    )));
    h.feed(key(KeyCode::F(1)));
    let state = h.help.open.as_ref().expect("the dialog opened over F3");
    assert_eq!(
        (state.tab, state.context),
        (HelpTab::Hotkeys, HelpContext::SelfModel)
    );
}

/// The dialog remembers its tab between chat-side opens, and the quit keys
/// punch through it — the behavior the chat guaranteed while it owned the
/// dialog, now pinned at the runtime that took it over.
#[test]
fn the_help_remembers_its_tab_and_quit_punches_through() {
    let mut h = Harness::new();
    h.feed(key(KeyCode::F(1)));
    h.feed(key(KeyCode::Tab)); // Hotkeys → Commands
    h.feed(key(KeyCode::Esc));
    assert!(h.help.open.is_none());
    h.feed(key(KeyCode::F(1)));
    assert_eq!(h.help.open.as_ref().unwrap().tab, HelpTab::Commands);
    assert!(
        h.feed(Event::Key(KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::CONTROL
        ))),
        "Ctrl+Q must quit through the open dialog"
    );
}

/// The chat's `/help` reaches the overlay as `ChatIntent::OpenHelp` — one
/// dialog, opened with the chat's context. `?` is typed into the box instead:
/// it was `F1`'s chat-only alias and is no longer a help key (spec §11.7).
#[test]
fn the_chats_typed_help_opens_the_overlay() {
    let mut typed = Harness::new();
    typed.feed(key(KeyCode::Char('?')));
    assert!(
        typed.help.open.is_none(),
        "`?` is a character, not a help key"
    );
    // A fresh box: `?` is now sitting in the one above, and a command is only
    // a command at the start of the line.
    let mut h = Harness::new();
    for c in "/help".chars() {
        h.feed(key(KeyCode::Char(c)));
    }
    h.feed(key(KeyCode::Enter));
    let state = h.help.open.as_ref().expect("`/help` opened the dialog");
    assert_eq!(state.context, HelpContext::Chat);
}

/// While the dialog is open a paste acts on nothing: there is no paste target
/// — the rule the chat applied while it owned it. (Its wheel scrolls the
/// dialog: `the_help_dialog_takes_the_wheel_and_nothing_else`.)
#[test]
fn a_paste_is_inert_under_the_open_help() {
    let mut h = Harness::new();
    h.feed(key(KeyCode::F(1)));
    h.feed(Event::Paste("stray".into()));
    h.feed(key(KeyCode::Esc));
    assert!(
        h.screen.take_dirty_draft().is_none(),
        "the paste leaked into the input box under the dialog"
    );
}

// ---- the composed "Shortcuts" sections (docs/history/help-hotkeys-context.md §6) ----
//
// The section tables live next to the key handlers they document; the app
// composes them, so the whole-tab gates live here — the one layer that can
// see every screen's table at once. The commands tab's twin gates stay in
// `widgets::help_dialog`, next to its own data.

use crate::widgets::help_dialog::{HELP_MIN_WIDTH, hotkeys_tab, render_help};

/// The `ru` locale — what the ported gates ran under while the chat owned the
/// dialog.
fn ru() -> &'static crate::shared::i18n::Locale {
    crate::shared::i18n::locale(crate::shared::i18n::Lang::Ru)
}

/// Every screen owns exactly one section, and exactly one section is the
/// context-free "Everywhere" block. [`help_context`]'s exhaustive match makes
/// the compiler ask about a new screen; this closes the loop to the table.
#[test]
fn help_sections_cover_every_context() {
    for context in [
        HelpContext::Chat,
        HelpContext::ChatList,
        HelpContext::Settings,
        HelpContext::SelfModel,
        HelpContext::Changes,
        HelpContext::Search,
        HelpContext::Tasks,
    ] {
        assert_eq!(
            HELP_SECTIONS
                .iter()
                .filter(|s| s.context == Some(context))
                .count(),
            1,
            "{context:?} must own exactly one section"
        );
    }
    assert_eq!(
        HELP_SECTIONS.iter().filter(|s| s.context.is_none()).count(),
        1,
        "one \"Everywhere\" section"
    );
}

/// The hotkeys half of `widgets::help_dialog`'s width gate: no row of the
/// sectioned tab — headers included — may run past the dialog in ANY bundled
/// locale at either bound of the adaptive width range (docs/lessons.md §7).
#[test]
fn the_hotkeys_sections_fit_the_dialog_in_every_locale() {
    use crate::widgets::help_dialog::HELP_MAX_WIDTH;
    let palette = Palette::default();
    for w in [HELP_MIN_WIDTH as usize, HELP_MAX_WIDTH as usize] {
        for &lang in crate::shared::i18n::Lang::ALL {
            let loc = crate::shared::i18n::locale(lang);
            let (lines, _) = hotkeys_tab(&HELP_SECTIONS, HelpContext::Chat, &palette, loc, w);
            for line in lines {
                let width: usize = line.spans.iter().map(|s| span_cols(s)).sum();
                assert!(
                    width <= w,
                    "hotkeys row is {width} columns wide, the dialog is {w} ({lang:?}): {}",
                    line.spans
                        .iter()
                        .map(|s| s.content.as_ref())
                        .collect::<String>()
                );
            }
        }
    }
}

/// A span's width in terminal columns (the widget's private helper, restated
/// for the gates that moved up here with the composed sections).
fn span_cols(span: &ratatui::text::Span<'_>) -> usize {
    crate::shared::wrap::display_width(&span.content.chars().collect::<Vec<_>>())
}

/// The hotkeys half of the one-column gate: every description — and every
/// wrapped continuation — starts in the same column across ALL sections;
/// headers end in a rule, not a description, and are skipped.
#[test]
fn hotkeys_descriptions_share_one_column() {
    use crate::widgets::help_dialog::HELP_MAX_WIDTH;
    let palette = Palette::default();
    for &lang in crate::shared::i18n::Lang::ALL {
        let loc = crate::shared::i18n::locale(lang);
        let (lines, _) = hotkeys_tab(
            &HELP_SECTIONS,
            HelpContext::Chat,
            &palette,
            loc,
            HELP_MAX_WIDTH as usize,
        );
        let starts: Vec<usize> = lines
            .iter()
            .filter(|l| l.spans.iter().any(|s| !s.content.trim().is_empty()))
            .filter(|l| !l.spans.iter().any(|s| s.content.contains('─')))
            .map(|l| l.spans[..l.spans.len() - 1].iter().map(span_cols).sum())
            .collect();
        assert!(!starts.is_empty(), "no rows rendered ({lang:?})");
        assert!(
            starts.iter().all(|s| s == &starts[0]),
            "descriptions start at {starts:?} ({lang:?}) — not one column"
        );
    }
}

/// The sections' half of the opener contract (the commands tab's half lives
/// in `widgets::help_dialog`): every opener names exactly one row of its own
/// section, never the first; rendered, the tab's blanks are the leading
/// spacer, one break per later section and one per opener — and each opener's
/// break sits immediately before its row, looked up inside its own section's
/// slice, since key labels repeat across sections ("Esc", "Enter") while
/// headers do not.
#[test]
fn section_openers_open_real_rows() {
    let palette = Palette::default();
    let loc = ru();
    let is_blank = |l: &ratatui::text::Line<'_>| -> bool {
        l.spans.iter().all(|s| s.content.trim().is_empty())
    };

    for section in HELP_SECTIONS {
        assert!(
            !section.rows.is_empty(),
            "{}: an empty section",
            section.title
        );
        for opener in section.openers {
            assert_eq!(
                section.rows.iter().filter(|(k, _)| k == opener).count(),
                1,
                "{}: opener {opener:?} must name exactly one row",
                section.title
            );
        }
        assert!(
            !section.openers.contains(&section.rows[0].0),
            "{}: the first row cannot open a group",
            section.title
        );
    }

    let (lines, _) = hotkeys_tab(
        &HELP_SECTIONS,
        HelpContext::Chat,
        &palette,
        loc,
        HELP_MIN_WIDTH as usize,
    );
    let openers_total: usize = HELP_SECTIONS.iter().map(|s| s.openers.len()).sum();
    assert_eq!(
        lines.iter().filter(|l| is_blank(l)).count(),
        1 + (HELP_SECTIONS.len() - 1) + openers_total,
        "the leading spacer + section breaks + openers"
    );

    let header_at: Vec<usize> = HELP_SECTIONS
        .iter()
        .map(|s| {
            lines
                .iter()
                .position(|l| l.spans.iter().any(|sp| sp.content.trim() == loc.t(s.title)))
                .unwrap_or_else(|| panic!("{}: header is not rendered", s.title))
        })
        .collect();
    for (i, section) in HELP_SECTIONS.iter().enumerate() {
        let end = header_at.get(i + 1).copied().unwrap_or(lines.len());
        for opener in section.openers {
            let label = loc.t(opener);
            let at = lines[header_at[i]..end]
                .iter()
                .position(|l| l.spans.iter().any(|s| s.content.trim() == label))
                .map(|p| header_at[i] + p)
                .unwrap_or_else(|| panic!("{}: opener {opener:?} is not rendered", section.title));
            assert!(
                is_blank(&lines[at - 1]),
                "{}: no blank line before opener {opener:?}",
                section.title
            );
        }
    }
}

/// Fork F1: the section for the screen the dialog was opened from — and only
/// it — carries the "you are here" marker, next to its own title. Pinned for
/// two contexts so the marker provably follows the context.
#[test]
fn the_invoking_screens_section_is_marked() {
    let palette = Palette::default();
    for &lang in crate::shared::i18n::Lang::ALL {
        let loc = crate::shared::i18n::locale(lang);
        let here = loc.t("ui.help.here");
        for (context, title) in [
            (HelpContext::Chat, "ui.help.sec.chat"),
            (HelpContext::Settings, "ui.help.sec.settings"),
        ] {
            let (lines, anchor) = hotkeys_tab(
                &HELP_SECTIONS,
                context,
                &palette,
                loc,
                HELP_MIN_WIDTH as usize,
            );
            let marked: Vec<&ratatui::text::Line<'_>> = lines
                .iter()
                .filter(|l| l.spans.iter().any(|s| s.content.contains(here)))
                .collect();
            assert_eq!(marked.len(), 1, "one marker per dialog ({lang:?})");
            assert!(
                marked[0]
                    .spans
                    .iter()
                    .any(|s| s.content.trim() == loc.t(title)),
                "the marker must sit on the {title} header ({lang:?}): {:?}",
                marked[0]
            );
            // …and the anchor points exactly at that header row.
            assert!(
                std::ptr::eq(&lines[anchor], marked[0]),
                "the anchor must be the marked header's row"
            );
        }
    }
}

/// Fork F2, rendered end to end over the real sections: opened from a
/// non-chat screen the dialog lands on "Shortcuts" with that section's marked
/// header as the top content row, and the anchor is consumed once — the
/// user's own scrolling then sticks.
#[test]
fn a_non_chat_open_lands_on_its_section() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let loc = ru();
    let palette = Palette::default();
    let mut state = HelpState::open_at(HelpContext::Settings);
    let render = |state: &mut HelpState| -> String {
        let mut term = Terminal::new(TestBackend::new(90, 40)).unwrap();
        term.draw(|f| {
            render_help(
                f,
                state,
                &HELP_SECTIONS,
                &crate::features::demo::locations(),
                &palette,
                loc,
            )
        })
        .unwrap();
        let buf = term.backend().buffer();
        let mut out = String::new();
        for y in buf.area.top()..buf.area.bottom() {
            for x in buf.area.left()..buf.area.right() {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    };
    let text = render(&mut state);
    assert!(state.scroll > 0, "the anchor scrolled the tab");
    assert!(
        text.contains(loc.t("ui.help.sec.settings")),
        "the settings header is not visible: {text}"
    );
    assert!(
        text.contains(loc.t("ui.help.here")),
        "the marker is not visible: {text}"
    );
    assert!(
        !text.contains(loc.t("ui.help.sec.global")),
        "the sections above the anchor must be scrolled past: {text}"
    );
    // One-shot: the user's scroll survives the next frame.
    state.scroll = 3;
    let _ = render(&mut state);
    assert_eq!(state.scroll, 3, "the anchor re-fired on a later render");

    // The tab shows the real sections' content — a chat row — while the
    // commands stay on their own tab (their gate lives with the widget).
    let mut top = HelpState::open(HelpTab::Hotkeys);
    let hotkeys = render(&mut top);
    assert!(
        hotkeys.contains("отправить сообщение"),
        "missing a key description: {hotkeys}"
    );
    assert!(
        !hotkeys.contains("/rag add"),
        "commands must not be on the hotkeys tab"
    );
}

// ---- the tasks screen (spec §11.10, docs/research/tasks-screen.md §7) ----

/// A snapshot holding one run and no silent tasks.
fn task_list_with(run: crate::app::events::TaskRun) -> AppEvent {
    AppEvent::TaskList(Box::new(TaskList {
        runs: vec![run],
        more_landed: 0,
        app: Vec::new(),
        followups: Vec::new(),
    }))
}

impl Harness {
    /// Every command the loop has sent so far, drained.
    fn commands(&mut self) -> Vec<AppCommand> {
        let mut out = Vec::new();
        while let Ok(c) = self.cmd_rx.try_recv() {
            out.push(c);
        }
        out
    }

    /// Renders the active screen and returns the buffer as one string.
    fn dump(&mut self) -> String {
        use ratatui::Terminal;
        use ratatui::backend::TestBackend;
        let mut term = Terminal::new(TestBackend::new(80, 24)).unwrap();
        match &mut self.active {
            ActiveScreen::Tasks(tasks) => term.draw(|f| tasks.render(f)).unwrap(),
            other => panic!("not the tasks screen: {:?}", std::mem::discriminant(other)),
        };
        format!("{:?}", term.backend().buffer())
    }
}

/// `F7` and `/tasks` are one route (spec §11.7): both open the screen at
/// once — waiting — and ask the orchestrator for its rows.
#[test]
fn f7_and_slash_tasks_open_the_tasks_screen_and_ask_for_its_rows() {
    let mut h = Harness::new();
    h.feed(key(KeyCode::F(7)));
    assert!(matches!(h.active, ActiveScreen::Tasks(_)));
    assert!(matches!(h.next_command(), Some(AppCommand::RequestTasks)));
    assert!(
        h.dump().contains(&ru().t("ui.tasks.loading")[..10]),
        "waiting for the rows"
    );
    h.feed(key(KeyCode::Esc));
    assert!(matches!(h.active, ActiveScreen::Chat));

    for c in "/tasks".chars() {
        h.feed(key(KeyCode::Char(c)));
    }
    h.feed(key(KeyCode::Enter));
    assert!(matches!(h.active, ActiveScreen::Tasks(_)));
    let sent = h.commands();
    assert!(
        sent.iter().any(|c| matches!(c, AppCommand::RequestTasks)),
        "{sent:?}"
    );
}

/// The snapshot is sent unasked on every change, so it may only ever
/// **refresh** a tasks screen — never open one over whatever the user is
/// reading (the silent-match-site rule, docs/history/chat-search-stage2.md §1.6).
#[test]
fn an_unasked_task_list_refreshes_the_screen_but_never_opens_it() {
    let mut h = Harness::new();
    h.apply(AppEvent::TaskList(Box::default()));
    assert!(matches!(h.active, ActiveScreen::Chat), "opened by an event");

    h.dispatch(ChatIntent::OpenTasks);
    let run = crate::app::events::TaskRun::fixture("Критик");
    h.apply(task_list_with(run));
    assert!(
        h.dump().contains("Критик"),
        "the reply filled the open screen in"
    );
}

/// The tasks screen is only as safe as the arms that replace the active
/// one: a stale self-model snapshot or change set must not steal it, and the
/// settings broadcast has to reach it or its language would freeze.
#[test]
fn the_tasks_screen_survives_stale_replies_and_takes_the_settings_broadcast() {
    let mut h = Harness::new();
    h.dispatch(ChatIntent::OpenTasks);
    h.apply(AppEvent::SelfModelView {
        model: Box::new(None),
        names: Default::default(),
    });
    assert!(
        matches!(h.active, ActiveScreen::Tasks(_)),
        "stolen by a self-model reply"
    );
    h.apply(AppEvent::WorkspaceChanges(Box::default()));
    assert!(
        matches!(h.active, ActiveScreen::Tasks(_)),
        "stolen by a change set"
    );

    let mut config = crate::shared::config::AppConfig::default();
    config.interface.language = crate::shared::i18n::Lang::En;
    h.apply(AppEvent::Settings {
        config: Box::new(config),
        profiles: Vec::new(),
        language_locked: Vec::new(),
        mcp: Default::default(),
        secrets_present: Vec::new(),
    });
    let dump = h.dump();
    assert!(
        dump.contains("Tasks"),
        "the locale broadcast must reach the screen: {dump}"
    );
}

/// `Enter` on a run opens its transcript by an ordinary switch and stashes
/// the screen as the way back: `Esc` in that chat returns to the **task
/// list**, re-asked, not to the chat list. `P` (the parent chat) stashes the
/// same way, and leaving for a third chat drops it like every other way back.
#[test]
fn esc_from_a_chat_opened_from_the_tasks_screen_returns_to_it() {
    let mut h = Harness::new();
    h.dispatch(ChatIntent::OpenTasks);
    h.drain_commands();
    let run = crate::app::events::TaskRun::fixture("Критик");
    let (run_id, parent) = (run.id, run.parent);
    h.apply(task_list_with(run.clone()));

    h.feed(key(KeyCode::Enter));
    assert!(matches!(h.next_command(), Some(AppCommand::SwitchChat(id)) if id == run_id));
    assert!(
        matches!(h.active, ActiveScreen::Tasks(_)) && h.back.is_none(),
        "the screen stays, unstashed, until the transcript is there"
    );
    h.apply(chat_activated(run_id));
    assert!(matches!(h.active, ActiveScreen::Chat));
    assert!(matches!(&h.back, Some(Back::Tasks { chat, .. }) if *chat == run_id));
    assert_eq!(esc_target(&h.back), EscTarget::Tasks, "and the bar says so");
    h.apply(chat_activated(run_id));
    assert!(
        h.back.is_some(),
        "a re-activation of the same chat is not leaving"
    );
    // A snapshot arriving meanwhile reaches the stashed screen too.
    h.apply(AppEvent::TaskList(Box::default()));

    h.dispatch(ChatIntent::OpenChatList);
    assert!(
        matches!(h.active, ActiveScreen::Tasks(_)),
        "back to the task list"
    );
    assert!(
        matches!(h.next_command(), Some(AppCommand::RequestTasks)),
        "asked afresh"
    );
    assert!(h.back.is_none(), "one step deep, and consumed");
    assert!(
        !h.dump().contains("Критик"),
        "the stashed screen took the snapshot that arrived while it was behind"
    );

    h.apply(task_list_with(run));
    h.feed(key(KeyCode::Char('p')));
    assert!(matches!(h.next_command(), Some(AppCommand::SwitchChat(id)) if id == parent));
    h.apply(chat_activated(parent));
    assert!(matches!(&h.back, Some(Back::Tasks { chat, .. }) if *chat == parent));
    h.apply(chat_activated(uuid::Uuid::new_v4()));
    assert!(h.back.is_none(), "no longer where we came from");
}

/// The chat **already open** is the one switch the orchestrator does not
/// answer (`switch_to` — a no-op), so waiting for it would wait forever: the
/// tasks screen gives way, and is stashed, at once.
#[test]
fn the_tasks_screen_does_not_wait_for_the_chat_that_is_already_open() {
    let mut h = Harness::new();
    let run = crate::app::events::TaskRun::fixture("Критик");
    let run_id = run.id;
    h.apply(chat_activated(run_id));
    h.dispatch(ChatIntent::OpenTasks);
    h.apply(task_list_with(run));
    h.drain_commands();

    h.feed(key(KeyCode::Enter));
    assert!(matches!(h.active, ActiveScreen::Chat));
    assert!(matches!(&h.back, Some(Back::Tasks { chat, .. }) if *chat == run_id));
}

/// `F6` on a running background run sends the very command `/subagents
/// stop` sends, and the screen stays: the run's end refreshes it.
#[test]
fn f6_on_the_tasks_screen_stops_the_run_and_stays() {
    let mut h = Harness::new();
    h.dispatch(ChatIntent::OpenTasks);
    h.drain_commands();
    let run = crate::app::events::TaskRun::fixture("Критик");
    let run_id = run.id;
    h.apply(task_list_with(run));
    h.feed(key(KeyCode::F(6)));
    assert!(matches!(h.next_command(), Some(AppCommand::StopSubagentRun { id }) if id == run_id));
    assert!(matches!(h.active, ActiveScreen::Tasks(_)));
}

/// `F6` on a task row of the tasks screen becomes the stop command for that
/// kind (docs/research/stop-silent-task.md §3.2), and the screen stays open:
/// the row goes idle on the next snapshot, which is the feedback.
#[test]
fn a_task_stop_intent_becomes_the_stop_command() {
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut screen = ChatScreen::new();
    let mut active = ActiveScreen::Tasks(Box::new(TasksScreen::new(
        Palette::default(),
        crate::shared::i18n::locale(crate::shared::i18n::Lang::En),
    )));
    let mut back = None;
    let quit = dispatch_any(
        AnyIntent::Tasks(crate::screens::tasks::TasksIntent::StopTask(
            BackgroundKind::Compaction,
        )),
        &cmd_tx,
        &mut screen,
        &mut active,
        &mut back,
    );
    assert!(!quit);
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::StopBackgroundTask {
            kind: BackgroundKind::Compaction
        })
    ));
    assert!(
        matches!(active, ActiveScreen::Tasks(_)),
        "the screen stays open"
    );
}

/// `/tasks stop <kind>` ends in the very command `F6` on the task's row sends
/// (docs/research/tasks-stop-command.md §3.2): the chat screen resolved the
/// kind and answered, the runtime maps one to one and switches nothing.
#[test]
fn a_typed_task_stop_becomes_the_stop_command() {
    let mut h = Harness::new();
    h.drain_commands();
    h.dispatch(ChatIntent::StopBackgroundTasks {
        kinds: vec![BackgroundKind::Reflection],
    });
    assert!(matches!(
        h.next_command(),
        Some(AppCommand::StopBackgroundTask {
            kind: BackgroundKind::Reflection
        })
    ));
    assert!(h.next_command().is_none(), "one kind, one command");
    assert!(matches!(h.active, ActiveScreen::Chat));
}

/// `/tasks stop all` names several kinds in one intent, and the runtime sends
/// the same command once per kind, in the order named
/// (docs/research/tasks-stop-all.md §3.2) — the orchestrator sees nothing it
/// did not see from `F6` pressed on each row.
#[test]
fn a_typed_stop_of_several_tasks_fans_out_into_one_command_each() {
    let mut h = Harness::new();
    h.drain_commands();
    h.dispatch(ChatIntent::StopBackgroundTasks {
        kinds: vec![BackgroundKind::Reflection, BackgroundKind::Compaction],
    });
    assert!(matches!(
        h.next_command(),
        Some(AppCommand::StopBackgroundTask {
            kind: BackgroundKind::Reflection
        })
    ));
    assert!(matches!(
        h.next_command(),
        Some(AppCommand::StopBackgroundTask {
            kind: BackgroundKind::Compaction
        })
    ));
    assert!(h.next_command().is_none());
    assert!(matches!(h.active, ActiveScreen::Chat));
}

// ---- a chat asked for from the list arrives in one frame (spec §11.2) ----

impl Harness {
    /// A chat is open and the list is in front of it, holding one **other**
    /// chat with the selection on it. Returns `(open, other)`.
    fn list_over_an_open_chat(&mut self) -> (uuid::Uuid, uuid::Uuid) {
        let chats = vec![summary("Бета")];
        let (open, other) = (uuid::Uuid::new_v4(), chats[0].id);
        self.apply(AppEvent::ChatList(chats));
        self.apply(chat_activated(open));
        self.dispatch(ChatIntent::OpenChatList);
        self.drain_commands();
        (open, other)
    }

    fn list_dump(&mut self) -> String {
        match &mut self.active {
            ActiveScreen::ChatList(list) => list_dump(list),
            other => panic!("not the chat list: {:?}", std::mem::discriminant(other)),
        }
    }
}

/// The defect: `Enter` in the list put the chat screen in front at once, while
/// it still held the **previous** chat — the answer is applied a tick later, so
/// a whole frame of the wrong conversation was drawn in between. The list now
/// stays until the chat it asked for is on the chat screen.
#[test]
fn the_list_stays_in_front_until_the_chat_it_asked_for_arrives() {
    let mut h = Harness::new();
    let (open, other) = h.list_over_an_open_chat();

    h.feed(key(KeyCode::Enter));
    assert!(matches!(h.next_command(), Some(AppCommand::SwitchChat(id)) if id == other));
    assert_eq!(
        h.screen.active_chat(),
        Some(open),
        "what the chat screen would have drawn is the previous chat"
    );
    assert!(
        matches!(h.active, ActiveScreen::ChatList(_)),
        "so the list stays in front"
    );

    // Somebody else's activation in the meantime is not the answer.
    h.apply(chat_activated(uuid::Uuid::new_v4()));
    assert!(matches!(h.active, ActiveScreen::ChatList(_)));

    h.apply(chat_activated(other));
    assert!(matches!(h.active, ActiveScreen::Chat));
    assert_eq!(h.screen.active_chat(), Some(other));
}

/// A switch to the chat **already open** is a no-op the orchestrator does not
/// answer (`switch_to`), so there is nothing to wait for — and nothing wrong on
/// the chat screen to hide. The list closes at once, as it always did; the same
/// goes for opening that chat at its first match, whose answer is not promised
/// (nothing may match).
#[test]
fn the_list_closes_at_once_for_the_chat_that_is_already_open() {
    let mut h = Harness::new();
    let chats = vec![summary("Альфа")];
    let open = chats[0].id;
    h.apply(AppEvent::ChatList(chats));
    h.apply(chat_activated(open));

    h.dispatch(ChatIntent::OpenChatList);
    h.feed(key(KeyCode::Enter));
    assert!(matches!(h.next_command(), Some(AppCommand::SwitchChat(id)) if id == open));
    assert!(matches!(h.active, ActiveScreen::Chat));

    h.dispatch(ChatIntent::OpenChatList);
    dispatch_any(
        AnyIntent::List(ChatListIntent::OpenFirstMatch {
            chat: open,
            query: "маркер".into(),
        }),
        &h.cmd_tx,
        &mut h.screen,
        &mut h.active,
        &mut h.back,
    );
    assert!(matches!(h.active, ActiveScreen::Chat));
}

/// Opening a chat at its first match is the same round trip as a plain switch.
#[test]
fn opening_at_the_first_match_waits_for_the_chat_too() {
    let mut h = Harness::new();
    let (_, other) = h.list_over_an_open_chat();
    dispatch_any(
        AnyIntent::List(ChatListIntent::OpenFirstMatch {
            chat: other,
            query: "маркер".into(),
        }),
        &h.cmd_tx,
        &mut h.screen,
        &mut h.active,
        &mut h.back,
    );
    assert!(matches!(
        h.next_command(),
        Some(AppCommand::OpenChatAtFirstMatch { chat, .. }) if chat == other
    ));
    assert!(matches!(h.active, ActiveScreen::ChatList(_)));
    h.apply(chat_activated(other));
    assert!(matches!(h.active, ActiveScreen::Chat));
}

/// `Ctrl+N` and `Ctrl+D` ask for a chat that does not exist yet, so its id
/// cannot be waited for: whatever activates next is taken to be it.
#[test]
fn a_created_chat_is_waited_for_without_its_id() {
    for ask in [KeyCode::Char('n'), KeyCode::Char('d')] {
        let mut h = Harness::new();
        h.list_over_an_open_chat();
        h.feed(Event::Key(KeyEvent::new(ask, KeyModifiers::CONTROL)));
        assert!(
            matches!(
                h.next_command(),
                Some(AppCommand::NewChat { .. } | AppCommand::CloneChat(_))
            ),
            "{ask:?}"
        );
        assert!(matches!(h.active, ActiveScreen::ChatList(_)), "{ask:?}");
        h.apply(chat_activated(uuid::Uuid::new_v4()));
        assert!(matches!(h.active, ActiveScreen::Chat), "{ask:?}");
    }
}

/// A refused clone is answered with `ChatListError`, not an activation. It
/// lands in the list's own status area — the list is still in front — and ends
/// the wait: left set, it would close the list on the next unrelated
/// activation (deleting the active chat activates its neighbour).
#[test]
fn a_refusal_lands_in_the_list_and_ends_the_wait() {
    let mut h = Harness::new();
    h.list_over_an_open_chat();
    h.feed(Event::Key(KeyEvent::new(
        KeyCode::Char('d'),
        KeyModifiers::CONTROL,
    )));

    h.apply(AppEvent::ChatListError("нельзя клонировать".into()));
    assert!(h.list_dump().contains("нельзя клонировать"));

    h.apply(chat_activated(uuid::Uuid::new_v4()));
    assert!(
        matches!(h.active, ActiveScreen::ChatList(_)),
        "an unrelated activation closed a list that was no longer waiting"
    );
}

/// A wait that is never answered (the chat vanished under a stale list) must
/// not outlive the user's attention: any further key ends it, and the late
/// answer then only moves the list's active marker.
#[test]
fn a_key_after_asking_ends_the_wait() {
    let mut h = Harness::new();
    let (_, other) = h.list_over_an_open_chat();
    h.feed(key(KeyCode::Enter));
    h.feed(key(KeyCode::Down));
    h.apply(chat_activated(other));
    assert!(matches!(h.active, ActiveScreen::ChatList(_)));
}

// ------- A dead orchestrator ends the session (robustness-and-defaults.md D1) -------

#[test]
fn an_empty_queue_is_an_idle_tick_and_a_full_one_is_dirty() {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AppEvent>();
    let mut seen = 0;
    assert!(matches!(drain_events(&mut rx, |_| seen += 1), Drain::Idle));
    assert_eq!(seen, 0, "an empty queue applies nothing");

    tx.send(AppEvent::Error("one".into())).unwrap();
    tx.send(AppEvent::Error("two".into())).unwrap();
    assert!(matches!(
        drain_events(&mut rx, |_| seen += 1),
        Drain::Applied
    ));
    assert_eq!(seen, 2, "the whole queue is drained in one pass");
}

#[test]
fn a_closed_queue_reports_the_backend_gone_after_applying_what_is_left() {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AppEvent>();
    tx.send(AppEvent::Error("the last word".into())).unwrap();
    // The sender is what the orchestrator task owns; dropping it is what its death
    // looks like from here.
    drop(tx);
    let mut seen = 0;
    assert!(matches!(
        drain_events(&mut rx, |_| seen += 1),
        Drain::BackendGone
    ));
    assert_eq!(
        seen, 1,
        "an event queued before the task died is still applied — the screen stays correct"
    );
}

/// A spinner asks the loop for a frame only when its glyph changes, never on
/// every tick: drawing each tick kept Windows Terminal from ever going quiet,
/// and a link it underlines stayed on the row it held before the indexing
/// banner moved the feed (see `SPINNER_STEP`). Asked through the loop's own
/// predicate, with the frame drawn by the screen's real `render`.
#[test]
fn a_drawn_spinner_asks_for_no_frame_until_its_glyph_changes() {
    use crate::features::file_command::FileProgress;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let chat = ActiveScreen::Chat;
    let mut screen = ChatScreen::new();
    let mut term = Terminal::new(TestBackend::new(60, 12)).unwrap();
    assert!(
        !spinner_frame_needed(&chat, &screen),
        "no spinner, no frame"
    );
    let indexing = |done| FileProgress::Indexing {
        name: "a.pdf".into(),
        done,
        total: 69,
    };
    screen.set_file_progress(indexing(16));
    assert!(
        spinner_frame_needed(&chat, &screen),
        "the first frame is due"
    );
    term.draw(|f| screen.render(f)).unwrap();
    assert!(
        !spinner_frame_needed(&chat, &screen),
        "the frame just drawn shows this step's glyph — an idle tick writes nothing"
    );
    // A progress update keeps the spinner, so it asks for no frame of its own
    // (the event makes the frame dirty by itself).
    screen.set_file_progress(indexing(32));
    assert!(!spinner_frame_needed(&chat, &screen));
    screen.set_file_progress(FileProgress::Indexed {
        name: "a.pdf".into(),
        chunks: 69,
    });
    assert!(!spinner_frame_needed(&chat, &screen), "the banner is gone");
    // The impersonation preview's spinner is asked the same way.
    screen.begin_impersonation(Uuid::new_v4());
    assert!(spinner_frame_needed(&chat, &screen));
    term.draw(|f| screen.render(f)).unwrap();
    assert!(!spinner_frame_needed(&chat, &screen));
}

/// Drawing the whole help — every tab, every section, every built-in locale —
/// resolves nothing into a slug. The literal keycaps (`F1`, `Ctrl+Q / F10`,
/// `/file list`) used to be looked up as locale keys: shown right, since the
/// slug *is* the label, but each logged "key missing from every bundle" the
/// first time the dialog was drawn — 47 lines in one session's log.
#[test]
fn the_help_looks_up_no_missing_key() {
    use crate::widgets::help_dialog::{HelpState, HelpTab, render_help};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let palette = Palette::default();
    let _ = crate::shared::i18n::take_missed_keys();
    for &lang in crate::shared::i18n::Lang::ALL {
        let loc = crate::shared::i18n::locale(lang);
        for tab in HelpTab::ALL {
            let mut state = HelpState::open(tab);
            let mut term = Terminal::new(TestBackend::new(120, 60)).unwrap();
            term.draw(|f| {
                render_help(
                    f,
                    &mut state,
                    &HELP_SECTIONS,
                    &crate::features::demo::locations(),
                    &palette,
                    loc,
                )
            })
            .unwrap();
            assert_eq!(
                crate::shared::i18n::take_missed_keys(),
                Vec::<String>::new(),
                "{lang:?}, {tab:?}: labels looked up as missing keys"
            );
        }
    }
}

/// When a frame erases the terminal to its canvas (the full colour mode,
/// docs/history/theme-modes.md §4.6) — and, as importantly, when it does not: the
/// system mode must never pay an erase, and neither must a frame whose canvas
/// is already under it.
#[test]
fn the_terminal_is_erased_only_when_its_canvas_changes() {
    use crate::shared::theme::{CANVAS_DARK, CANVAS_LIGHT};
    let own = Color::Reset;

    // The system mode, resized or not: ratatui's own handling is the right one.
    assert_eq!(canvas_repaint(own, own, false), CanvasRepaint::None);
    assert_eq!(canvas_repaint(own, own, true), CanvasRepaint::None);

    // The first full-mode frame, another theme, and back to the system mode.
    assert_eq!(
        canvas_repaint(own, CANVAS_DARK, false),
        CanvasRepaint::Erase
    );
    assert_eq!(
        canvas_repaint(CANVAS_DARK, CANVAS_LIGHT, false),
        CanvasRepaint::Erase
    );
    assert_eq!(
        canvas_repaint(CANVAS_LIGHT, own, false),
        CanvasRepaint::Erase
    );

    // The same canvas as the frame before: the ordinary diff.
    assert_eq!(
        canvas_repaint(CANVAS_DARK, CANVAS_DARK, false),
        CanvasRepaint::None
    );

    // A resize under a canvas is ratatui's erase, made with the canvas
    // current — whether or not the canvas changed in the same frame.
    assert_eq!(
        canvas_repaint(CANVAS_DARK, CANVAS_DARK, true),
        CanvasRepaint::Resize
    );
    assert_eq!(
        canvas_repaint(CANVAS_DARK, CANVAS_LIGHT, true),
        CanvasRepaint::Resize
    );
    // Leaving the full mode in the frame that also resized: the terminal's own
    // background is current already, so it is a plain change.
    assert_eq!(canvas_repaint(CANVAS_DARK, own, true), CanvasRepaint::Erase);
}

/// The settings screen is drawn with its working copy, so the canvas under it
/// has to come from the same place — or a mode picked there would show its
/// colours one frame before its background.
#[test]
fn the_frame_palette_is_the_one_the_screen_in_front_draws_with() {
    use crate::shared::config::{AppConfig, ThemeMode};
    let chat = ChatScreen::new();
    assert_eq!(front_palette(&ActiveScreen::Chat, &chat), chat.palette());

    let mut config = AppConfig::default();
    config.interface.set_mode(ThemeMode::Full);
    config.interface.full_theme = "light".into();
    let settings = ActiveScreen::Settings(Box::new(SettingsScreen::new(
        config,
        Vec::new(),
        Vec::new(),
    )));
    let front = front_palette(&settings, &chat);
    assert_eq!(front, Palette::full("light"));
    assert_ne!(front, chat.palette(), "the chat has not heard yet");
}

/// A frame as the render loop composes it, for the interface settings given:
/// the chat screen (or the settings screen) with the help dialog over it when
/// asked, drawn into a test terminal.
fn composed(
    interface: crate::shared::config::InterfaceSettings,
    settings_in_front: bool,
    help_open: bool,
) -> ratatui::buffer::Buffer {
    composed_at(interface, settings_in_front, help_open, (100, 30))
}

/// [`composed`], in a window of `size` columns and rows.
fn composed_at(
    interface: crate::shared::config::InterfaceSettings,
    settings_in_front: bool,
    help_open: bool,
    size: (u16, u16),
) -> ratatui::buffer::Buffer {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let config = crate::shared::config::AppConfig {
        interface,
        ..Default::default()
    };
    let mut screen = ChatScreen::new();
    screen.set_settings(
        config.clone(),
        Vec::new(),
        Vec::new(),
        Default::default(),
        Vec::new(),
    );
    let mut active = if settings_in_front {
        ActiveScreen::Settings(Box::new(SettingsScreen::new(
            config,
            Vec::new(),
            Vec::new(),
        )))
    } else {
        ActiveScreen::Chat
    };
    let mut help = HelpOverlay::new(crate::features::demo::locations());
    if help_open {
        help.open_for(help_context(&active));
    }
    let palette = front_palette(&active, &screen);
    let mut term = Terminal::new(TestBackend::new(size.0, size.1)).unwrap();
    term.draw(|frame| {
        compose_frame(frame, &mut screen, &mut active, &mut help, &palette);
    })
    .unwrap();
    term.backend().buffer().clone()
}

/// In the full colour mode no cell of a composed frame is left to the terminal
/// — under a plain screen, under the settings screen, and under the help
/// dialog, whose `Clear` resets its area *after* the screen was drawn. The
/// system mode is the control: there the same frames do leave cells to it.
#[test]
fn a_composed_frame_is_painted_to_its_edges_in_the_full_mode() {
    use crate::shared::config::{InterfaceSettings, ThemeMode};
    use crate::shared::theme::{CANVAS_DARK, CANVAS_LIGHT};

    let full = |theme: &str| {
        let mut i = InterfaceSettings {
            full_theme: theme.to_string(),
            ..Default::default()
        };
        i.set_mode(ThemeMode::Full);
        i
    };
    for (theme, canvas) in [("dark", CANVAS_DARK), ("light", CANVAS_LIGHT)] {
        for (settings_in_front, help_open) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let at = format!("{theme}, settings={settings_in_front}, help={help_open}");
            let buf = composed(full(theme), settings_in_front, help_open);
            let bare = buf
                .content
                .iter()
                .filter(|c| c.bg == Color::Reset || c.fg == Color::Reset)
                .count();
            assert_eq!(bare, 0, "{at}: cells left to the terminal");
            // Most of any frame is plain canvas — so the canvas is the one
            // that was asked for, not merely "some colour".
            let on_canvas = buf.content.iter().filter(|c| c.bg == canvas).count();
            assert!(on_canvas * 2 > buf.content.len(), "{at}: {on_canvas}");

            let system = composed(InterfaceSettings::default(), settings_in_front, help_open);
            assert!(
                system.content.iter().any(|c| c.bg == Color::Reset),
                "{at}: the control — the system mode paints no canvas"
            );
        }
    }
}

/// The "window too small" notice (spec §11.1.1) is a frame like any other to
/// the two passes: in the full mode every cell of it is on the canvas — the
/// cells around three centred lines are the ones nothing draws — and in the
/// monochrome mode its bold title carries no attribute.
#[test]
fn the_too_small_notice_goes_through_the_colour_mode_passes() {
    use crate::shared::config::{InterfaceSettings, ThemeMode};
    use crate::shared::theme::CANVAS_DARK;
    use ratatui::style::Modifier;

    let mode = |mode: ThemeMode| {
        let mut i = InterfaceSettings {
            full_theme: "dark".to_string(),
            ..Default::default()
        };
        i.set_mode(mode);
        i
    };
    let text = |buf: &ratatui::buffer::Buffer| -> String {
        buf.content.iter().map(|c| c.symbol()).collect()
    };
    // A window too small for the chat: the notice, not the screen.
    let size = (57, 2);

    let full = composed_at(mode(ThemeMode::Full), false, false, size);
    assert!(text(&full).contains("57×2"), "{}", text(&full));
    assert!(
        full.content
            .iter()
            .all(|c| c.bg == CANVAS_DARK && c.fg != Color::Reset),
        "every cell of the notice is painted"
    );

    let mono = composed_at(mode(ThemeMode::Mono), false, false, size);
    assert!(text(&mono).contains("57×2"));
    assert!(
        mono.content.iter().all(|c| c.fg == Color::Reset
            && c.bg == Color::Reset
            && c.modifier == Modifier::empty()),
        "no cell of the notice is styled"
    );

    // The control: in the system mode the title is bold and nothing is painted.
    let system = composed_at(InterfaceSettings::default(), false, false, size);
    assert!(
        system
            .content
            .iter()
            .any(|c| c.modifier.contains(Modifier::BOLD))
    );
    assert!(system.content.iter().all(|c| c.bg == Color::Reset));
}

/// In the monochrome mode no cell of a composed frame carries a colour or an
/// attribute — under a plain screen, under the settings screen, and under
/// the help dialog, which dims what is behind it and draws its active tab on
/// a backdrop. The pass runs after all of them (spec §11.6).
#[test]
fn a_composed_frame_has_no_styling_in_the_monochrome_mode() {
    use crate::shared::config::{InterfaceSettings, ThemeMode};
    use ratatui::style::Modifier;

    let mono = || {
        let mut i = InterfaceSettings::default();
        i.set_mode(ThemeMode::Mono);
        i
    };
    for (settings_in_front, help_open) in
        [(false, false), (false, true), (true, false), (true, true)]
    {
        let at = format!("settings={settings_in_front}, help={help_open}");
        let buf = composed(mono(), settings_in_front, help_open);
        for cell in &buf.content {
            assert_eq!(
                (cell.fg, cell.bg, cell.modifier),
                (Color::Reset, Color::Reset, Modifier::empty()),
                "{at}: {:?}",
                cell.symbol()
            );
        }
        // The help dialog's open tab — a backdrop otherwise — is the one in
        // brackets; the keycaps around it are bracketed too, so it is looked
        // for by name.
        let text = crate::shared::ui::tests::buffer_rows(&buf).join("\n");
        let loc = crate::shared::i18n::locale(crate::shared::i18n::Lang::default());
        let bracketed = crate::widgets::help_dialog::HelpTab::ALL
            .iter()
            .filter(|tab| text.contains(&format!("[{}]", loc.t(tab.label_key()))))
            .count();
        assert_eq!(bracketed, usize::from(help_open), "{at}\n{text}");

        // The control, and the reason the pass exists: the same frame in the
        // system mode is styled throughout — and says the same things.
        let system = composed(InterfaceSettings::default(), settings_in_front, help_open);
        let styled = system
            .content
            .iter()
            .filter(|c| c.fg != Color::Reset || c.bg != Color::Reset || !c.modifier.is_empty())
            .count();
        assert!(styled > 100, "{at}: {styled}");
    }
}

/// crossterm honours `NO_COLOR` by itself — no colour, and an attribute reset
/// in place of each colour change. The colour mode decides instead: a mode
/// chosen in settings wins over the variable, and that has to reach the
/// terminal. Measured live by `tools/console_probe.py --scenario no-color`;
/// here, that the switch follows the palette, both ways.
#[test]
fn what_crossterm_may_write_is_the_colour_modes_to_say() {
    use ratatui::crossterm::style::Colored;
    let disabled = Colored::ansi_color_disabled_memoized;

    set_colour_output(&Palette::mono());
    assert!(disabled(), "the monochrome mode writes no colour");
    for palette in [
        Palette::default(),
        Palette::full("dark"),
        Palette::full("light"),
    ] {
        set_colour_output(&palette);
        assert!(!disabled(), "a colour mode writes its colours");
        // …whatever was the case before it, the environment included.
        set_colour_output(&Palette::mono());
        assert!(disabled());
        set_colour_output(&palette);
        assert!(!disabled());
    }
}

/// A theme of the user's is painted like a built-in one: to the edges, on its
/// own canvas, under the screen and under the help dialog — the pass knows
/// palettes, not where one came from.
#[test]
fn a_users_theme_is_painted_to_the_edges() {
    use crate::shared::config::{InterfaceSettings, ThemeMode};
    use crate::shared::user_theme::{Registry, parse, with_registry};

    let registry = Registry::of([parse("sepia", r##"{"canvas": "#f4ecd8"}"##).unwrap()]);
    let canvas = Color::Rgb(0xf4, 0xec, 0xd8);
    with_registry(registry, || {
        let sepia = || {
            let mut i = InterfaceSettings {
                full_theme: "sepia".to_string(),
                ..Default::default()
            };
            i.set_mode(ThemeMode::Full);
            i
        };
        for (settings_in_front, help_open) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let at = format!("settings={settings_in_front}, help={help_open}");
            let buf = composed(sepia(), settings_in_front, help_open);
            let bare = buf
                .content
                .iter()
                .filter(|c| c.bg == Color::Reset || c.fg == Color::Reset)
                .count();
            assert_eq!(bare, 0, "{at}: cells left to the terminal");
            let on_canvas = buf.content.iter().filter(|c| c.bg == canvas).count();
            assert!(on_canvas * 2 > buf.content.len(), "{at}: {on_canvas}");
        }
    });
}

/// The terminal's focus reports reach the orchestrator — a notification asks
/// them before it is sent (spec §11.12) — and change nothing on screen.
#[test]
fn focus_reports_reach_the_orchestrator() {
    let mut h = Harness::new();
    h.drain_commands();
    assert!(!h.feed(Event::FocusLost));
    assert!(!h.feed(Event::FocusGained));
    let focus: Vec<bool> = h
        .commands()
        .into_iter()
        .filter_map(|c| match c {
            AppCommand::TerminalFocus(f) => Some(f),
            _ => None,
        })
        .collect();
    assert_eq!(focus, [false, true]);
}

/// `H` on the `F3` screen asks the orchestrator for the history; the answer
/// opens it on that screen only, and a change to the model while it stands
/// refreshes both the fields and the history (spec §17.9).
#[test]
fn self_model_history_round_trip() {
    use crate::entities::self_model_history::SelfModelHistoryView;
    let mut screen = ChatScreen::new();
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, mut cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let quit = dispatch_self_model(SelfModelIntent::History, &cmd_tx, &mut ActiveScreen::Chat);
    assert!(!quit);
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::RequestSelfModelHistory)
    ));

    // A late answer with the screen closed opens nothing.
    let mut active = ActiveScreen::Chat;
    let history = || AppEvent::SelfModelHistory(Box::<SelfModelHistoryView>::default());
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        history(),
    );
    assert!(matches!(active, ActiveScreen::Chat));

    let mut active = ActiveScreen::SelfModel(Box::new(SelfModelScreen::new(
        None,
        Default::default(),
        screen.palette(),
        screen.loc(),
        NoteOrder::default(),
    )));
    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        history(),
    );
    let ActiveScreen::SelfModel(view) = &active else {
        panic!("the F3 screen closed");
    };
    assert!(view.history_open());

    apply_event(
        &mut screen,
        &mut active,
        &mut back,
        &mut clip,
        &cmd_tx,
        AppEvent::SelfModelChanged,
    );
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::RequestSelfModel)
    ));
    assert!(matches!(
        cmd_rx.try_recv(),
        Ok(AppCommand::RequestSelfModelHistory)
    ));
}

// ---- the paste's routing (docs/research/pasted-image-names.md A1, A2) ----
//
// Driven through `paste_from_clipboard` itself, over a clipboard of the test's own
// making: the system clipboard is shared and, on a headless box, absent. Its own round
// trips live in `clipboard/tests/live.rs`.

/// A clipboard that holds what the test put on it and records what the paste asked.
#[derive(Default)]
struct FakeClipboard {
    image: Option<(u32, u32, Vec<u8>)>,
    files: Vec<std::path::PathBuf>,
    text: Option<String>,
    far: bool,
    unreachable: Option<Unreachable>,
    asked: Vec<&'static str>,
}

impl PasteSource for FakeClipboard {
    fn image(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        self.asked.push("image");
        self.image.take()
    }
    fn files(&mut self) -> Vec<std::path::PathBuf> {
        self.asked.push("files");
        std::mem::take(&mut self.files)
    }
    fn text(&mut self) -> Option<String> {
        self.asked.push("text");
        self.text.take()
    }
    fn far(&self) -> bool {
        self.far
    }
    fn unreachable(&mut self) -> Option<Unreachable> {
        self.asked.push("unreachable");
        self.unreachable.clone()
    }
}

fn paths(names: &[&str]) -> Vec<std::path::PathBuf> {
    names.iter().map(std::path::PathBuf::from).collect()
}

impl Harness {
    /// One paste: `Ctrl+V` when `text_fallback`, a typed `/image paste` otherwise.
    fn paste(&mut self, clip: &mut FakeClipboard, text_fallback: bool) {
        paste_from_clipboard(
            text_fallback,
            None,
            &mut self.screen,
            &mut self.active,
            &self.cmd_tx,
            clip,
        );
    }

    fn feed_has(&self, text: &str) -> bool {
        self.screen.feed_texts().iter().any(|t| t.contains(text))
    }
}

/// Pixels win: a screenshot copied from a browser often comes with files or text beside
/// it, and the picture is what paste meant. Nothing else is even asked.
#[test]
fn a_paste_takes_pixels_first_and_asks_nothing_else() {
    let mut h = Harness::new();
    let mut clip = FakeClipboard {
        image: Some((2, 1, vec![0; 8])),
        files: paths(&["a.png"]),
        text: Some("alt text".into()),
        ..Default::default()
    };
    h.paste(&mut clip, true);
    assert!(matches!(h.next_command(), Some(AppCommand::ImagePaste(i)) if i.width == 2));
    assert!(h.next_command().is_none());
    assert_eq!(clip.asked, ["image"]);
}

/// Copied picture files are staged as one command, in their order; the files beside
/// them that are not pictures are named once — and the text a file manager offers
/// beside them (their paths) is never pasted, for either route.
#[test]
fn copied_pictures_are_staged_together_and_the_rest_named_once() {
    for text_fallback in [true, false] {
        let mut h = Harness::new();
        let mut clip = FakeClipboard {
            files: paths(&["a.png", "letter.txt", "b.JPG"]),
            text: Some("a.png letter.txt b.JPG".into()),
            ..Default::default()
        };
        h.paste(&mut clip, text_fallback);
        match h.next_command() {
            Some(AppCommand::ImagePasteFiles { paths: got }) => {
                assert_eq!(got, paths(&["a.png", "b.JPG"]));
            }
            other => panic!("expected the pictures staged, got {other:?}"),
        }
        assert!(h.next_command().is_none());
        let loc = h.screen.loc();
        let note = loc.tf(
            "ui.image.paste_files_skipped",
            &[("n", "1"), ("files", "letter.txt")],
        );
        assert!(h.feed_has(&note), "the left-out file is named: {note}");
        assert_eq!(clip.asked, ["image", "files"], "text is never read");
        assert!(h.screen.take_dirty_draft().is_none(), "no path was pasted");
    }
}

/// Pictures alone: staged, and no note — there is nothing left out to name.
#[test]
fn copied_pictures_alone_leave_no_note() {
    let mut h = Harness::new();
    let mut clip = FakeClipboard {
        files: paths(&["shot.png"]),
        ..Default::default()
    };
    h.paste(&mut clip, false);
    assert!(matches!(
        h.next_command(),
        Some(AppCommand::ImagePasteFiles { .. })
    ));
    assert!(
        h.screen.feed_texts().is_empty(),
        "{:?}",
        h.screen.feed_texts()
    );
}

/// `Ctrl+V` over files that are not pictures pastes text exactly as it always did —
/// a copied document must not turn the key into an image refusal.
#[test]
fn ctrl_v_over_files_that_are_not_pictures_still_pastes_text() {
    let mut h = Harness::new();
    let mut clip = FakeClipboard {
        files: paths(&["letter.txt"]),
        text: Some("hello".into()),
        ..Default::default()
    };
    h.paste(&mut clip, true);
    assert!(h.next_command().is_none());
    assert_eq!(clip.asked, ["image", "files", "text"]);
    assert!(
        h.screen
            .take_dirty_draft()
            .is_some_and(|d| d.contains("hello")),
        "the text went into the input box"
    );
    assert!(
        h.screen.feed_texts().is_empty(),
        "no refusal for a key that pastes"
    );
}

/// A message being edited is text: a picture pasted into it — pixels or picture
/// files — is not staged, and the note says where it can go; text pastes into the
/// edit, as ever (docs/research/message-edit.md §3.2).
#[test]
fn a_picture_pasted_into_an_edit_is_refused_and_text_pastes() {
    use crate::entities::chat_edit::EditTarget;
    use crate::entities::message::Message;
    let mut h = Harness::new();
    let chat = Uuid::from_u128(1);
    let q = Message::user("q");
    let id = q.id;
    h.screen.activate_chat(
        chat,
        "t".into(),
        &[q],
        "draft",
        FeedView::default(),
        FeedLanding::Tail,
        None,
    );
    h.screen.open_edit(
        chat,
        EditTarget {
            message: id,
            number: 1,
            text: "q".into(),
            part: false,
        },
    );
    let refusal = h.screen.loc().t("ui.edit.no_picture").to_string();
    for mut clip in [
        FakeClipboard {
            image: Some((2, 1, vec![0; 8])),
            ..Default::default()
        },
        FakeClipboard {
            files: paths(&["a.png"]),
            ..Default::default()
        },
    ] {
        h.paste(&mut clip, true);
        assert!(h.next_command().is_none(), "nothing staged");
        assert_eq!(
            h.screen.copy_outcome().map(|(t, _)| t),
            Some(refusal.as_str()),
            "said on the status bar"
        );
    }
    let mut clip = FakeClipboard {
        text: Some("!".into()),
        ..Default::default()
    };
    h.paste(&mut clip, true);
    assert_eq!(h.screen.input_text(), "q!");
    assert!(
        h.screen.take_dirty_draft().is_none(),
        "the edit is not the draft"
    );
}

/// A typed `/image paste` that finds nothing says why: files that are not pictures by
/// name, a clipboard on another machine by the distance, an empty one as before. Text
/// is never read for it.
#[test]
fn a_typed_paste_that_finds_nothing_says_why() {
    let cases: [(&[&str], bool, &str); 3] = [
        (&["letter.txt"], true, "ui.err.image_clipboard_not_image"),
        (&[], true, "ui.err.image_clipboard_remote"),
        (&[], false, "ui.err.image_no_clipboard"),
    ];
    for (files, far, key) in cases {
        let mut h = Harness::new();
        let mut clip = FakeClipboard {
            files: paths(files),
            text: Some("never read".into()),
            far,
            ..Default::default()
        };
        h.paste(&mut clip, false);
        assert!(h.next_command().is_none(), "{key}");
        let loc = h.screen.loc();
        let expected = if files.is_empty() {
            loc.t(key).to_string()
        } else {
            loc.tf(key, &[("files", "letter.txt")])
        };
        assert!(h.feed_has(&expected), "{key}: {:?}", h.screen.feed_texts());
        assert_eq!(clip.asked, ["image", "files", "unreachable"], "{key}");
    }
}

/// A clipboard that would not open is refused as one, not as an empty clipboard: "copy
/// one" is no advice to a person whose copy the app cannot reach. `Ctrl+V` over it stays
/// silent — the terminal has already pasted whatever it could, and only a typed
/// `/image paste` asks why.
#[test]
fn a_typed_paste_says_when_the_clipboard_would_not_open() {
    let cases = [
        (Unreachable::NoDisplay, "ui.err.image_clipboard_no_display"),
        (Unreachable::NoBridge, "ui.err.image_clipboard_no_bridge"),
        (
            Unreachable::Failed("no display".into()),
            "ui.err.image_clipboard_unreachable",
        ),
    ];
    for (unreachable, key) in cases {
        let mut h = Harness::new();
        let mut clip = FakeClipboard {
            unreachable: Some(unreachable.clone()),
            ..Default::default()
        };
        h.paste(&mut clip, false);
        assert!(h.next_command().is_none(), "{key}");
        let loc = h.screen.loc();
        let expected = match &unreachable {
            Unreachable::Failed(err) => loc.tf(key, &[("err", err)]),
            Unreachable::NoDisplay | Unreachable::NoBridge => loc.t(key).to_string(),
        };
        assert!(h.feed_has(&expected), "{key}: {:?}", h.screen.feed_texts());
        assert!(
            !h.feed_has(loc.t("ui.err.image_no_clipboard")),
            "{key}: not called empty"
        );

        let mut h = Harness::new();
        let mut clip = FakeClipboard {
            unreachable: Some(unreachable),
            ..Default::default()
        };
        h.paste(&mut clip, true);
        assert!(h.next_command().is_none(), "{key}");
        assert!(h.screen.feed_texts().is_empty(), "Ctrl+V refuses nothing");
        assert_eq!(clip.asked, ["image", "files", "text"], "{key}");
    }
}

/// The mouse is asked for once per change of the wish — off at start, as the
/// terminal is — never once a tick.
#[test]
fn the_mouse_is_asked_for_once_per_change() {
    let mut mouse = MouseCapture::default();
    assert_eq!(
        mouse.change(false),
        None,
        "off at start, as the terminal is"
    );
    assert_eq!(mouse.change(true), Some(true));
    assert_eq!(mouse.change(true), None, "asked once, not once a tick");
    assert_eq!(mouse.change(false), Some(false));
    assert_eq!(mouse.change(false), None);
}

/// The request's exact bytes each way: buttons, drags and SGR on (`?1003h`,
/// every movement, never); crossterm's modes off. Unix only — on Windows the
/// request is the console's input mode, not bytes.
#[cfg(not(windows))]
#[test]
fn the_mouse_request_is_buttons_and_drags_on_and_everything_off() {
    let mut out = Vec::new();
    ask_mouse(true, &mut out).unwrap();
    assert_eq!(out, crate::shared::mouse::MOUSE_REPORTS_ON.as_bytes());
    out.clear();
    ask_mouse(false, &mut out).unwrap();
    let off = String::from_utf8(out).unwrap();
    for mode in ["?1006l", "?1002l", "?1000l"] {
        assert!(off.contains(mode), "{off:?} lifts {mode}");
    }
    assert!(!off.contains("1003h"));
}

/// Capture follows the frame in front (research F7, §5.8): on wherever the app
/// holds the mouse — every screen and the help dialog answer it since stage 3
/// — but not on the "window too small" notice, which answers nothing.
#[test]
fn the_mouse_is_wanted_wherever_the_app_holds_it_but_on_the_notice() {
    use crate::shared::config::{AppConfig, MouseMode};
    let mut screen = ChatScreen::new();
    assert!(
        !mouse_wanted(&screen, None),
        "before the first settings snapshot, the terminal keeps it"
    );
    let mut config = AppConfig::default();
    config.interface.mouse = MouseMode::App;
    screen.set_settings(config.clone(), vec![], vec![], Default::default(), vec![]);
    assert!(mouse_wanted(&screen, None));
    assert!(!mouse_wanted(&screen, Some(WayOut::Quit)));
    assert!(!mouse_wanted(&screen, Some(WayOut::EscOrQuit)));
    config.interface.mouse = MouseMode::Terminal;
    screen.set_settings(config, vec![], vec![], Default::default(), vec![]);
    assert!(!mouse_wanted(&screen, None), "the setting gives it back");
}

/// A copy made in another screen's field is said on that screen's footer — it
/// has no chat status bar — at the right end of the last row, for as long as
/// the chip lasts (docs/research/mouse-always-captured.md §5.8, F10).
#[test]
fn a_copys_chip_is_drawn_on_another_screens_footer() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    let config = crate::shared::config::AppConfig::default();
    let mut screen = ChatScreen::new();
    let mut active = ActiveScreen::Settings(Box::new(SettingsScreen::new(
        config,
        Vec::new(),
        Vec::new(),
    )));
    let mut help = HelpOverlay::new(crate::features::demo::locations());
    let palette = front_palette(&active, &screen);
    let mut draw = |screen: &mut ChatScreen| {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        term.draw(|frame| {
            compose_frame(frame, screen, &mut active, &mut help, &palette);
        })
        .unwrap();
        let buf = term.backend().buffer().clone();
        (0..100u16)
            .map(|x| buf[(x, 29)].symbol().to_string())
            .collect::<String>()
    };
    assert!(!draw(&mut screen).contains("copied (test)"));
    screen.show_copy_outcome("copied (test)".into(), false);
    let last = draw(&mut screen);
    assert!(last.ends_with(" copied (test) "), "{last:?}");
}

/// Every screen's field copy is one question to the runtime
/// ([`AnyIntent::clipboard_text`]), so each is routed the same way: the chat's
/// box and search, the rename, the settings' fields, the self-model's editor,
/// the notes' fields — and nothing else is taken for one.
#[test]
fn every_screens_copy_is_a_clipboard_text() {
    let t = || "x".to_string();
    for intent in [
        AnyIntent::Chat(ChatIntent::CopyToClipboard(t())),
        AnyIntent::List(ChatListIntent::CopyText(t())),
        AnyIntent::Settings(SettingsIntent::CopyText(t())),
        AnyIntent::SelfModel(SelfModelIntent::CopyText(t())),
        AnyIntent::Notes(NotesIntent::CopyText(t())),
    ] {
        assert_eq!(intent.clipboard_text(), Some("x"));
    }
    assert_eq!(AnyIntent::Chat(ChatIntent::Quit).clipboard_text(), None);
    assert_eq!(
        AnyIntent::List(ChatListIntent::Copy(uuid::Uuid::nil())).clipboard_text(),
        None,
        "a whole conversation's copy goes through the orchestrator"
    );
}

/// The help dialog is modal for the mouse too (docs/research/mouse-always-captured.md
/// §5.8): its wheel scrolls it, and nothing — a click either — reaches the
/// screen under it.
#[test]
fn the_help_dialog_takes_the_wheel_and_nothing_else() {
    let mut h = Harness::new();
    h.feed(key(KeyCode::F(1)));
    h.feed(mouse(MouseEventKind::ScrollDown, 10));
    h.feed(mouse(MouseEventKind::ScrollDown, 10));
    assert_eq!(h.help.open.as_ref().unwrap().scroll, 6, "two notches");
    h.feed(mouse(MouseEventKind::ScrollUp, 10));
    assert_eq!(h.help.open.as_ref().unwrap().scroll, 3);
}

/// The mouse reaches the screen in front, as the keys do (§5.8): a click on a
/// section of the settings screen selects it, through the same pipeline.
#[test]
fn a_click_reaches_the_settings_screen_through_the_pipeline() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{MouseButton, MouseEvent};
    let mut h = Harness::new();
    let config = crate::shared::config::AppConfig::default();
    h.active = ActiveScreen::Settings(Box::new(SettingsScreen::new(
        config,
        Vec::new(),
        Vec::new(),
    )));
    let palette = front_palette(&h.active, &h.screen);
    let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
    term.draw(|frame| {
        compose_frame(frame, &mut h.screen, &mut h.active, &mut h.help, &palette);
    })
    .unwrap();
    let ActiveScreen::Settings(settings) = &h.active else {
        unreachable!()
    };
    let before = settings.section_index();
    let (column, row) = settings.menu_cell(before + 2).expect("the menu is drawn");
    h.feed(Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    let ActiveScreen::Settings(settings) = &h.active else {
        unreachable!()
    };
    assert_eq!(settings.section_index(), before + 2);
}

/// A click on one of the help's tabs opens it, through the pipeline (F12).
#[test]
fn a_click_on_a_help_tab_opens_it() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{MouseButton, MouseEvent};
    let mut h = Harness::new();
    h.feed(key(KeyCode::F(1)));
    let palette = front_palette(&h.active, &h.screen);
    let mut term = Terminal::new(TestBackend::new(110, 34)).unwrap();
    term.draw(|frame| {
        compose_frame(frame, &mut h.screen, &mut h.active, &mut h.help, &palette);
    })
    .unwrap();
    let state = h.help.open.as_ref().unwrap();
    let legal = HelpTab::ALL
        .iter()
        .position(|&t| t == HelpTab::Legal)
        .unwrap();
    let (column, row) = state.tabs.cell_of(legal).expect("the strip is drawn");
    h.feed(Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }));
    assert_eq!(h.help.open.as_ref().unwrap().tab, HelpTab::Legal);
}

/// The owner's report (2026-11-16) through the runtime's own path: a turn
/// streamed into the open chat and landed. `TurnLanded` reaches the screen,
/// the reply's bubble takes the stored ids, and a click on its card's pill
/// folds that card — before the event the pill took no click
/// (docs/research/block-fold-and-partial-copy.md §3.2).
#[test]
fn a_landed_turn_makes_the_reply_just_written_foldable() {
    use crate::entities::chat::FoldKey;
    use crate::entities::message::{Message, ToolCallRecord};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

    let mut screen = ChatScreen::new();
    let mut active = ActiveScreen::Chat;
    let mut clip = None;
    let mut back = None;
    let (cmd_tx, _cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut apply = |screen: &mut ChatScreen, event: AppEvent| {
        apply_event(screen, &mut active, &mut back, &mut clip, &cmd_tx, event);
    };
    let (chat, turn) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
    let question = Message::user("вопрос");
    apply(
        &mut screen,
        AppEvent::ChatActivated {
            id: chat,
            title: "Чат".into(),
            messages: vec![question],
            draft: String::new(),
            feed_view: FeedView::default(),
            landing: FeedLanding::Tail,
            compaction: None,
            child: None,
            live_turn: None,
        },
    );
    for event in [
        AppEvent::GenerationStarted {
            generation_id: turn,
            model: None,
            continuation: false,
            woken: false,
        },
        AppEvent::ToolCall {
            generation_id: turn,
            call_id: "c0".into(),
            name: "web_search".into(),
            arguments: "{\"query\":\"x\"}".into(),
            result: "found it".into(),
            images: 0,
        },
        AppEvent::Chunk {
            generation_id: turn,
            text: "готово".into(),
        },
        AppEvent::Finished {
            generation_id: turn,
            reason: crate::shared::api::FinishReason::Stop,
            continuable: false,
        },
    ] {
        apply(&mut screen, event);
    }
    let mut term = Terminal::new(TestBackend::new(70, 20)).unwrap();
    let pill = |term: &Terminal<TestBackend>| {
        let buf = term.backend().buffer();
        (0..buf.area.height)
            .find_map(|y| {
                let row: String = (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
                row.find("▸ детали")
                    .map(|at| (row[..at].chars().count() as u16, y))
            })
            .expect("the card's pill is drawn")
    };
    let click = |screen: &mut ChatScreen, (column, row): (u16, u16)| {
        let at = |kind| MouseEvent {
            kind,
            column,
            row,
            modifiers: ratatui::crossterm::event::KeyModifiers::NONE,
        };
        screen.handle_mouse(at(MouseEventKind::Down(MouseButton::Left)));
        screen.handle_mouse(at(MouseEventKind::Up(MouseButton::Left)))
    };
    term.draw(|f| screen.render(f)).unwrap();
    let at = pill(&term);
    assert_eq!(
        click(&mut screen, at),
        None,
        "the premise: no key before landing"
    );

    let mut answer = Message::assistant("готово");
    answer.tool_calls = vec![ToolCallRecord {
        id: "c0".into(),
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
    apply(
        &mut screen,
        AppEvent::TurnLanded {
            chat_id: chat,
            messages: vec![answer],
        },
    );
    term.draw(|f| screen.render(f)).unwrap();
    let Some(ChatIntent::SetFeedView(view)) = click(&mut screen, pill(&term)) else {
        panic!("the landed card folds by its pill");
    };
    assert!(view.flipped.contains(&key));
}
