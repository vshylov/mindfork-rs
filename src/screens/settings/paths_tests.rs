//! The list under the editor of a field that holds a path: what `Enter`, `Tab`, `Esc` and
//! the arrows do at each step down a path, what is said where nothing fits, where the list
//! stands, and how the path is saved (docs/research/settings-path-completion.md §3). What a
//! folder holds for a setting is tested beside it, in `features::command_paths`.

use std::fs;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

use super::paths::{Said, list_area, path_use, saved_path};
use super::*;
use crate::features::command_paths::{self, PathFor, PathUse};
use crate::shared::config::ThemeMode;
use crate::shared::i18n::Lang;
use crate::shared::mouse::SelectUnit;

const WIDTH: u16 = 80;
const HEIGHT: u16 = 24;

/// The screen in English, which the texts below are.
fn screen() -> SettingsScreen {
    let profile = Profile::new("Base", "You are an assistant.");
    let mut config = AppConfig::default();
    config.interface.language = Lang::En;
    SettingsScreen::new(config, vec![profile], vec![])
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// A folder of models, and its path with a separator after it. Typed with `/`, which both
/// systems read.
fn models() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("sub")).unwrap();
    for file in [
        "gemma.gguf",
        "mmproj-gemma.gguf",
        "sub/inner.gguf",
        "readme.txt",
    ] {
        fs::write(dir.path().join(file), "1234").unwrap();
    }
    let root = format!("{}/", dir.path().display()).replace('\\', "/");
    (dir, root)
}

/// Answers what the screen asks of the disk, as the orchestrator does.
fn answer(s: &mut SettingsScreen) {
    while let Some((used, folder)) = s.take_folder_request() {
        let found = command_paths::read(PathFor::Field(used), &folder, s.loc());
        s.set_folder(used, folder, found.into());
    }
}

/// Draws the screen in a window of `width` × `height`; what it shows, row by row.
fn draw_in(s: &mut SettingsScreen, width: u16, height: u16) -> String {
    let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
    term.draw(|f| s.render(f)).unwrap();
    let buf = term.backend().buffer();
    (0..height)
        .map(|y| (0..width).map(|x| buf[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn draw(s: &mut SettingsScreen) -> String {
    draw_in(s, WIDTH, HEIGHT)
}

/// The screen with the editor of `id` open on `text`, its folder read and drawn.
fn edit(id: FieldId, text: &str) -> SettingsScreen {
    let mut s = screen();
    // Some fields open empty whatever they hold: the text is typed.
    s.open_text_editor(id, "");
    s.handle_paste(text);
    answer(&mut s);
    draw(&mut s);
    s
}

/// A key, then what follows it: the folder read and a frame drawn.
fn press(s: &mut SettingsScreen, code: KeyCode) -> Option<SettingsIntent> {
    let intent = s.handle_key(key(code));
    answer(s);
    draw(s);
    intent
}

fn type_in(s: &mut SettingsScreen, text: &str) {
    for c in text.chars() {
        s.handle_key(key(KeyCode::Char(c)));
    }
    answer(s);
    draw(s);
}

fn text(s: &SettingsScreen) -> String {
    s.editor.as_ref().expect("the editor is open").input.text()
}

fn rows(s: &SettingsScreen) -> Vec<String> {
    match s.path_said() {
        Some(Said::Rows { rows, .. }) => (0..rows.hits.len())
            .filter_map(|i| rows.written(i))
            .collect(),
        other => panic!("no rows: {other:?}"),
    }
}

/// The `ui.*` key of the one muted row, when the list has nothing to choose.
fn nothing(s: &SettingsScreen) -> Option<&'static str> {
    match s.path_said() {
        Some(Said::Nothing { why, .. }) => Some(why),
        _ => None,
    }
}

/// The fourteen fields of research §2.1, and none of those that hold a command line.
#[test]
fn the_fields_that_hold_one_path_have_a_list() {
    use FieldId::*;
    let with = [
        XBinary,
        IxBinary,
        EBinary,
        XModel,
        IxModel,
        EModel,
        XMmproj,
        IxMmproj,
        XDraftModel,
        IxDraftModel,
        TPythonPath,
        TFsRoot,
        McpCommand,
        McpImport,
    ];
    assert!(with.iter().all(|id| path_use(*id).is_some()));
    assert_eq!(path_use(TFsRoot), Some(PathUse::Folder));
    assert_eq!(path_use(McpImport), Some(PathUse::Config));
    for id in [McpArgs, XExtraArgs, IxExtraArgs, EExtraArgs, PName] {
        assert_eq!(path_use(id), None, "{id:?}");
    }
}

/// `Enter` completes a name begun, and saves only on the next press (research §3.5).
#[test]
fn enter_completes_a_name_and_the_next_one_saves() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("{root}gem"));
    // The projector is found by a part of its name, after the beginning.
    let found = [
        format!("{root}gemma.gguf"),
        format!("{root}mmproj-gemma.gguf"),
    ];
    assert_eq!(rows(&s), found);
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(text(&s), format!("{root}gemma.gguf"));
    assert!(matches!(
        press(&mut s, KeyCode::Enter),
        Some(SettingsIntent::SaveConfig(_))
    ));
    assert!(s.editor.is_none());
    let saved = s.config.engine.managed.model_path.as_deref();
    assert_eq!(saved, Some(format!("{root}gemma.gguf").as_str()));
}

/// A folder is entered and read; in a model's field its first row is the next step, in
/// the file tools' it is the path itself.
#[test]
fn a_folder_is_a_step_or_the_path() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("{root}su"));
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(text(&s), format!("{root}sub/"));
    assert_eq!(rows(&s), [format!("{root}sub/inner.gguf")]);
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(text(&s), format!("{root}sub/inner.gguf"));

    let mut s = edit(FieldId::TFsRoot, &format!("{root}sub/"));
    // Nothing in it is a folder: nothing to choose, and the path is whole.
    assert!(s.path_said().is_none());
    assert!(press(&mut s, KeyCode::Enter).is_some());
    let saved = s.config.tools.fs_root.as_deref();
    assert_eq!(saved, Some(format!("{root}sub/").as_str()));
}

/// An empty field is the default, and `Enter` keeps it so; the list says where to look.
#[test]
fn an_empty_field_offers_the_places_and_saves_empty() {
    let mut s = edit(FieldId::XModel, "");
    let home = format!("~{}", std::path::MAIN_SEPARATOR);
    assert!(rows(&s).contains(&home), "{:?}", rows(&s));
    let shown = draw(&mut s);
    assert!(shown.contains("Where to look"), "{shown}");
    assert!(shown.contains("Enter save"), "{shown}");
    assert!(press(&mut s, KeyCode::Enter).is_some());
    assert_eq!(s.config.engine.managed.model_path, None);
}

/// The folder of the setting beside this one comes first among the places, and a relative
/// one does not.
#[test]
fn the_neighbours_folder_is_the_first_place() {
    let mut s = screen();
    s.config.engine.managed.model_path = Some("/m/models/gemma.gguf".into());
    s.open_text_editor(FieldId::XMmproj, "");
    answer(&mut s);
    assert_eq!(rows(&s)[0], "/m/models/");
    let shown = draw(&mut s);
    assert!(shown.contains("where the model is"), "{shown}");

    s.config.engine.managed.model_path = Some("models/gemma.gguf".into());
    s.open_text_editor(FieldId::XMmproj, "");
    answer(&mut s);
    assert!(!rows(&s).iter().any(|r| r.starts_with("models")));
}

/// A program the system finds by its name gets no list, and is saved as before.
#[test]
fn a_bare_name_has_no_list() {
    let mut s = edit(FieldId::XBinary, "llama-server");
    assert!(s.path_said().is_none());
    assert_eq!(s.path_list_drawn(), 0);
    assert!(s.take_folder_request().is_none());
    assert!(press(&mut s, KeyCode::Enter).is_some());
    let saved = s.config.engine.managed.binary.as_deref();
    assert_eq!(saved, Some("llama-server"));
    // Where no list is seen `Esc` closes the editor at once.
    let mut s = edit(FieldId::XBinary, "llama-server");
    assert_eq!(press(&mut s, KeyCode::Esc), None);
    assert!(s.editor.is_none());
}

/// A name nothing in the folder is called is said so, and saved as typed (research §3.6).
#[test]
fn a_name_nothing_is_called_is_said_and_saved_as_typed() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("{root}nope.gguf"));
    assert_eq!(nothing(&s), Some("ui.complete.not_called"));
    let shown = draw(&mut s);
    assert!(shown.contains("nothing here is called so"), "{shown}");
    assert!(press(&mut s, KeyCode::Enter).is_some());
    let saved = s.config.engine.managed.model_path.as_deref();
    assert_eq!(saved, Some(format!("{root}nope.gguf").as_str()));

    let s = edit(FieldId::XModel, &format!("{root}absent/"));
    assert_eq!(nothing(&s), Some("ui.complete.no_folder"));
    let s = edit(FieldId::McpImport, &format!("{root}sub/"));
    assert_eq!(nothing(&s), Some("ui.complete.setting_folder_empty"));
}

/// The first `Esc` closes the list, and it stays closed: `Enter` saves the beginning as
/// typed. `Tab` opens it again; with it closed the next `Esc` closes the editor (F2 (b)).
#[test]
fn esc_closes_the_list_first() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("{root}gem"));
    assert!(s.path_list_drawn() > 0);
    assert_eq!(press(&mut s, KeyCode::Esc), None);
    assert!(s.editor.is_some() && s.path_said().is_none());
    assert_eq!(s.path_list_drawn(), 0);
    type_in(&mut s, "m");
    assert!(s.path_said().is_none(), "typing does not open it");
    assert_eq!(press(&mut s, KeyCode::Tab), None);
    assert_eq!(rows(&s)[0], format!("{root}gemma.gguf"));
    assert_eq!(press(&mut s, KeyCode::Esc), None);
    assert!(press(&mut s, KeyCode::Enter).is_some());
    let saved = s.config.engine.managed.model_path.as_deref();
    assert_eq!(saved, Some(format!("{root}gemm").as_str()));

    let mut s = edit(FieldId::XModel, &format!("{root}gem"));
    press(&mut s, KeyCode::Esc);
    press(&mut s, KeyCode::Esc);
    assert!(s.editor.is_none());
}

/// The arrows move the highlight, `Tab` takes it; into a list with nothing highlighted
/// `↑` comes from the end nearer the strip.
#[test]
fn the_arrows_choose_and_tab_takes() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &root);
    assert_eq!(
        rows(&s)[..3],
        [
            format!("{root}sub/"),
            format!("{root}gemma.gguf"),
            format!("{root}mmproj-gemma.gguf")
        ]
    );
    press(&mut s, KeyCode::Up);
    press(&mut s, KeyCode::Down);
    press(&mut s, KeyCode::Down);
    assert_eq!(press(&mut s, KeyCode::Tab), None);
    assert_eq!(text(&s), format!("{root}mmproj-gemma.gguf"));
    let shown = draw(&mut s);
    assert!(shown.contains("projector · 4 B"), "{shown}");

    let mut s = edit(FieldId::XModel, "");
    // The places: an empty field is whole, and nothing is highlighted.
    let places = rows(&s);
    press(&mut s, KeyCode::Up);
    assert_eq!(press(&mut s, KeyCode::Enter), None);
    assert_eq!(Some(&text(&s)), places.last());
}

/// The rest of the highlighted name stands after the cursor, and `→` takes it; not in the
/// monochrome mode, nor with the cursor inside the text.
#[test]
fn the_rest_of_a_name_stands_after_the_cursor() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("{root}gem"));
    let strip = Rect::new(0, 10, WIDTH, 3);
    let inner = Rect::new(0, 1, WIDTH, HEIGHT - 2);
    assert_eq!(s.path_layout(strip, inner).rest, "ma.gguf");
    assert_eq!(press(&mut s, KeyCode::Right), None);
    assert_eq!(text(&s), format!("{root}gemma.gguf"));

    let mut s = edit(FieldId::XModel, &format!("{root}gem"));
    press(&mut s, KeyCode::Left);
    assert_eq!(s.path_layout(strip, inner).rest, "");
    s.config.interface.set_mode(ThemeMode::Mono);
    press(&mut s, KeyCode::End);
    assert_eq!(s.path_layout(strip, inner).rest, "");
}

/// A completion is one step of the editor's undo, and no step of the settings'.
#[test]
fn a_completion_is_undone_in_one_step() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("{root}gem"));
    press(&mut s, KeyCode::Enter);
    let undo = KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL);
    s.handle_key(undo);
    assert_eq!(text(&s), format!("{root}gem"));
    // Nothing was saved, so the settings have nothing to undo once the editor is closed.
    press(&mut s, KeyCode::Esc);
    press(&mut s, KeyCode::Esc);
    assert!(s.editor.is_none());
    assert_eq!(s.handle_key(undo), None);
    assert_eq!(s.config.engine.managed.model_path, None);
}

/// A path pasted in quotes is followed past them and saved without them; `~` is written
/// out (research §3.7).
#[test]
fn a_path_is_saved_unquoted_with_its_home_written_out() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &format!("\"{root}gem"));
    press(&mut s, KeyCode::Enter);
    assert_eq!(text(&s), format!("\"{root}gemma.gguf"));
    assert!(press(&mut s, KeyCode::Enter).is_some());
    let saved = s.config.engine.managed.model_path.as_deref();
    assert_eq!(saved, Some(format!("{root}gemma.gguf").as_str()));

    let home = crate::shared::paths::typed_path("~/x.gguf");
    let home = home.to_string_lossy();
    for (typed, kept) in [
        ("  '/m/a b.gguf' ", "/m/a b.gguf"),
        ("\"/m/a.gguf\"", "/m/a.gguf"),
        ("\"/m/a.gguf", "/m/a.gguf"),
        ("/m/end'", "/m/end'"),
        ("'~/x.gguf'", &home),
        ("~/x.gguf", &home),
        ("~other/x", "~other/x"),
        ("llama-server", "llama-server"),
        ("", ""),
    ] {
        assert_eq!(saved_path(typed), kept, "{typed:?}");
    }
}

/// A press on a row highlights it, a double press is `Enter` there, the wheel scrolls.
#[test]
fn the_mouse_chooses_a_row() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &root);
    let (column, row) = s.path_cell(2).expect("the third row is drawn");
    let at = |kind| MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    };
    let down = MouseEventKind::Down(MouseButton::Left);
    assert_eq!(s.handle_mouse(at(down), SelectUnit::Char), None);
    assert_eq!(text(&s), root, "a press only highlights");
    assert_eq!(s.handle_mouse(at(down), SelectUnit::Word), None);
    assert_eq!(text(&s), format!("{root}mmproj-gemma.gguf"));
}

/// The list stands under the strip where it fits, over it where only there it does, else
/// on the side with more room; nowhere in less than its smallest height.
#[test]
fn the_list_stands_where_it_fits() {
    let at = |inner_h: u16, strip_y: u16, rows: usize| {
        let inner = Rect::new(0, 1, 80, inner_h);
        list_area(Rect::new(10, strip_y, 40, 3), inner, rows).map(|r| (r.y, r.height))
    };
    assert_eq!(at(21, 10, 3), Some((13, 5)), "under");
    assert_eq!(at(21, 15, 3), Some((10, 5)), "over");
    assert_eq!(at(21, 13, 20), Some((3, 10)), "over, whole");
    assert_eq!(at(21, 10, 20), Some((13, 9)), "under, cut: a tie");
    assert_eq!(at(20, 10, 20), Some((1, 9)), "over, cut");
    assert_eq!(at(21, 10, 1), Some((13, 3)), "one row");
    let (strip, small) = (Rect::new(0, 2, 80, 3), Rect::new(0, 0, 80, 8));
    assert_eq!(list_area(strip, small, 1), Some(Rect::new(0, 5, 80, 3)));
    assert_eq!(list_area(strip, small, 3), None, "cut too short");
}

/// In a window with no room for the list only the rest of a name is drawn: `Esc` closes
/// it, and the next one the editor. One muted row is drawn where a cut list is not.
#[test]
fn a_small_window_has_the_rest_of_a_name() {
    let (_dir, root) = models();
    let mut s = edit(FieldId::XModel, &root);
    draw_in(&mut s, 80, 12);
    assert_eq!(s.path_list_drawn(), 0);
    let shown = draw_in(&mut s, 80, 12);
    // The strip scrolls a long folder (macOS's temporary ones) and cuts the rest at its
    // end: as much of `sub/` as fits stands right after what was typed.
    let strip = shown
        .split('│')
        .find_map(|cell| cell.strip_prefix('❯'))
        .expect("the strip")
        .trim_end();
    let rest = ["/s", "/su", "/sub", "/sub/"];
    assert!(rest.iter().any(|r| strip.ends_with(r)), "{shown}");
    s.handle_key(key(KeyCode::Esc));
    assert!(s.editor.is_some());
    s.handle_key(key(KeyCode::Esc));
    assert!(s.editor.is_none());

    let mut s = edit(FieldId::XModel, &format!("{root}nope.gguf"));
    draw_in(&mut s, 80, 12);
    assert_eq!(s.path_list_drawn(), 3);
}

/// An answer for a folder no longer typed is dropped; the frame waits for the one asked.
#[test]
fn only_the_folder_typed_is_taken() {
    let (_dir, root) = models();
    let mut s = screen();
    s.open_text_editor(FieldId::XModel, &format!("{root}gem"));
    let (used, folder) = s.take_folder_request().expect("a folder");
    assert_eq!((used, folder.as_str()), (PathUse::Gguf, root.as_str()));
    assert!(s.folder_is_awaited());
    assert_eq!(nothing(&s), Some("ui.complete.folder_reading"));
    assert!(s.take_folder_request().is_none(), "asked once");
    let found = command_paths::read(PathFor::Field(used), "/elsewhere/", s.loc());
    s.set_folder(used, "/elsewhere/".into(), found.into());
    assert!(s.folder_is_awaited());
    let found = command_paths::read(PathFor::Field(PathUse::Program), &folder, s.loc());
    s.set_folder(PathUse::Program, folder.clone(), found.into());
    assert!(s.folder_is_awaited(), "another field's answer");
    let found = command_paths::read(PathFor::Field(used), &folder, s.loc());
    s.set_folder(used, folder.clone(), found.into());
    assert!(!s.folder_is_awaited());
    assert_eq!(rows(&s)[0], format!("{root}gemma.gguf"));
    // An answer for an editor that has been closed.
    s.handle_key(key(KeyCode::Esc));
    s.handle_key(key(KeyCode::Esc));
    let found = command_paths::read(PathFor::Field(used), &folder, s.loc());
    s.set_folder(used, folder, found.into());
    assert!(s.editor.is_none() && !s.folder_is_awaited());
}

/// The whole frame with the list, at the sizes of the small-window gate and in a large
/// window, in both locales and in the monochrome mode: drawn inside the panel, over the
/// footer never.
#[test]
fn the_list_is_drawn_inside_the_panel_at_every_size() {
    let (_dir, root) = models();
    let min = screen().min_size();
    for (width, height) in [(min.width, min.height), (80, 14), (80, 24), (160, 50)] {
        for language in [Lang::En, Lang::Ru] {
            for mono in [false, true] {
                let mut s = edit(FieldId::XModel, &root);
                s.config.interface.language = language;
                if mono {
                    s.config.interface.set_mode(ThemeMode::Mono);
                }
                let at = format!("{width}x{height} {language:?} mono={mono}");
                let shown = draw_in(&mut s, width, height);
                let drawn = s.path_list_drawn();
                if drawn > 0 {
                    let (_, row) = s.path_cell(0).expect("the first row");
                    assert!(row > 0 && row + 3 < height, "{at}\n{shown}");
                }
                if height >= 24 {
                    assert!(drawn > 0, "{at}\n{shown}");
                    assert!(shown.contains("mmproj-gemma.gguf"), "{at}\n{shown}");
                }
            }
        }
    }
}

/// Two keys read in one batch are keys where the list is open (research §3.10).
#[test]
fn two_keys_in_one_batch_are_keys() {
    let (_dir, root) = models();
    let s = edit(FieldId::XModel, &format!("{root}gem"));
    assert_eq!(s.keys_of_batch("ma\t"), Some(("ma", KeyCode::Tab)));
    assert_eq!(s.keys_of_batch("\r\r"), Some(("", KeyCode::Enter)));
    assert_eq!(s.keys_of_batch("a\nb\t"), None);
    assert_eq!(s.keys_of_batch("ma"), None);
    let s = edit(FieldId::XBinary, "llama-server");
    assert_eq!(s.keys_of_batch("x\t"), None);
}
