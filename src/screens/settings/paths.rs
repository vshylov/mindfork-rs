//! Settings screen — completing a path while a field that holds one is edited: the list
//! under the editor's strip, its keys, its mouse
//! (docs/research/settings-path-completion.md, spec §11.6). Part of the [`super`] module.
//!
//! The list is the commands' own (docs/research/command-completion.md §3.12): one folder at
//! a time, read off the interface's thread, matched by the same tiers
//! ([`TypedPath::rows`]) and drawn by the same widget ([`command_list`]). What is the
//! settings' own: the fields it is for ([`path_use`]), the places an empty field starts from
//! ([`SettingsScreen::path_folder`]), and a path saved with its `~` written out
//! ([`saved_path`]).

use std::sync::Arc;

use ratatui::crossterm::event::MouseEvent;

use super::*;
use crate::features::command_completion::{Item, Rows, TypedPath};
use crate::features::command_paths::{Folder, Found, PathUse};
use crate::features::command_values::{Value, shown};
use crate::shared::mouse::SelectUnit;
use crate::widgets::command_list::{self, CommandRow, Frames};

/// What a settings field that holds a path does with it (research §3.2); `None` — the field
/// holds no path, or one inside a command line (F6).
pub(super) fn path_use(id: FieldId) -> Option<PathUse> {
    use FieldId::*;
    Some(match id {
        XBinary | IxBinary | EBinary | TPythonPath | McpCommand => PathUse::Program,
        XModel | IxModel | EModel | XMmproj | IxMmproj | XDraftModel | IxDraftModel => {
            PathUse::Gguf
        }
        McpImport => PathUse::Config,
        TFsRoot => PathUse::Folder,
        _ => return None,
    })
}

/// The text of a path field as it is saved (research §3.7): trimmed, without the quotes it
/// was pasted in, and with `~` written out as the home folder, which none of the settings'
/// readers knows. `~name`, another person's, stays a name, as in `typed_path`.
///
/// The quote a path opens with goes whether or not it is closed: the list completes a
/// path after it, and leaves it open. One a name ends with stays, when none opened it.
pub(super) fn saved_path(text: &str) -> String {
    let text = text.trim();
    let unquoted = ['"', '\'']
        .iter()
        .find_map(|q| {
            let inside = text.strip_prefix(*q)?;
            Some(inside.strip_suffix(*q).unwrap_or(inside))
        })
        .unwrap_or(text)
        .trim();
    if !unquoted.starts_with('~') {
        return unquoted.to_string();
    }
    crate::shared::paths::typed_path(unquoted)
        .to_string_lossy()
        .into_owned()
}

/// What the list under an editor remembers between two keys. It lives in the editor, so
/// it goes when the editor does.
#[derive(Debug)]
pub(super) struct PathList {
    used: PathUse,
    /// Closed with `Esc`, until `Tab` asks for it (F2 (b)).
    dismissed: bool,
    /// The row the person moved the highlight to, and the text it was moved over: typing on
    /// gives the highlight back to the first row.
    moved: Option<(String, usize)>,
    scroll: ListScroll,
    /// The folder asked for, and what was read there once it was.
    asked: Option<String>,
    read: Option<Arc<Found>>,
    /// The rows of the screen the list took in the last frame; `0` — it was not drawn.
    drawn: u16,
}

impl PathList {
    pub(super) fn new(used: PathUse) -> Self {
        Self {
            used,
            dismissed: false,
            moved: None,
            scroll: ListScroll::default(),
            asked: None,
            read: None,
            drawn: 0,
        }
    }
}

/// What the list says of the editor's text.
#[derive(Debug, Clone)]
pub(super) enum Said {
    /// The names that fit, and where the folder they are in starts.
    Rows { rows: Rows, folder: String },
    /// One muted row: why there is nothing to choose (a `ui.*` key).
    Nothing { why: &'static str, folder: String },
}

impl Said {
    fn folder(&self) -> &str {
        match self {
            Self::Rows { folder, .. } | Self::Nothing { folder, .. } => folder,
        }
    }
}

/// The list as it is drawn.
struct View {
    rows: Vec<CommandRow<'static>>,
    highlighted: Option<usize>,
    title: String,
    /// What the keys do now (a `ui.*` key).
    legend: &'static str,
}

/// Where the list stands for `rows` rows (fork F1): under the strip where all of them fit,
/// over it where only there they do, else on the side with more room — if that side has
/// the fewest rows a cut list is worth. `None` — the rest of the name alone.
pub(super) fn list_area(strip: Rect, inner: Rect, rows: usize) -> Option<Rect> {
    let wanted = command_list::wanted(rows);
    let below = inner.bottom().saturating_sub(strip.bottom());
    let above = strip.y.saturating_sub(inner.y);
    let (under, height) = if below >= wanted {
        (true, wanted)
    } else if above >= wanted {
        (false, wanted)
    } else if below >= above {
        (true, below)
    } else {
        (false, above)
    };
    // A list of one row is whole in three; one cut is worth its smallest height.
    if height < command_list::SMALLEST.min(wanted) {
        return None;
    }
    let y = if under {
        strip.bottom()
    } else {
        strip.y - height
    };
    Some(Rect { y, height, ..strip })
}

impl SettingsScreen {
    /// The list of the open editor, when its field holds a path.
    fn path_list(&self) -> Option<&PathList> {
        self.editor.as_ref()?.paths.as_ref()
    }

    /// The path being typed, as the list follows it; `None` — no list: the field holds no
    /// path, the list was closed, or the text is a name the list does not follow.
    fn typed_path(&self) -> Option<TypedPath> {
        let editor = self.editor.as_ref()?;
        let list = editor.paths.as_ref()?;
        if list.dismissed || editor.input.has_selection() {
            return None;
        }
        TypedPath::in_field(list.used, &editor.input.text())
    }

    /// What the list says now; `None` — it is closed.
    pub(super) fn path_said(&self) -> Option<Said> {
        let list = self.path_list()?;
        let typed = self.typed_path()?;
        let (folder, _) = typed.split()?;
        let folder = folder.to_string();
        let found = match (&list.asked, &list.read) {
            (Some(asked), Some(read)) if *asked == folder => read.clone(),
            _ => {
                let why = "ui.complete.folder_reading";
                return Some(Said::Nothing { why, folder });
            }
        };
        let read = match found.as_ref() {
            Ok(read) => read,
            Err(closed) => {
                let why = closed.why();
                return Some(Said::Nothing { why, folder });
            }
        };
        let mut rows = if folder.is_empty() {
            typed.rows(&self.path_folder(read))
        } else {
            typed.rows(read)
        };
        // An empty field is a value: the default (research §3.3).
        rows.whole |= typed.is_empty();
        if rows.hits.is_empty() {
            let why = match typed.name() {
                // A folder with no folders in it is the path itself.
                "" if list.used == PathUse::Folder => return None,
                "" => "ui.complete.setting_folder_empty",
                _ => "ui.complete.not_called",
            };
            return Some(Said::Nothing { why, folder });
        }
        Some(Said::Rows { rows, folder })
    }

    /// The places read for an empty field, with the folder of the setting next to this one
    /// first (research §3.3).
    fn path_folder(&self, places: &Folder) -> Folder {
        let mut folder = Folder {
            values: places.values.clone(),
            ..Folder::default()
        };
        let Some((near, detail)) = self.editor.as_ref().and_then(|e| self.neighbour(e.field))
        else {
            return folder;
        };
        if folder.values.iter().any(|v| v.written == near) {
            return folder;
        }
        let used = self.path_list().map_or(PathUse::Folder, |l| l.used);
        let detail = self.loc().t(detail).to_string();
        let value = Value::path(
            &near,
            shown(&near),
            near.clone(),
            used.takes_folders(),
            detail,
        );
        folder.values.insert(0, Arc::new(value));
        folder
    }

    /// The folder of the setting next to `id`, as it is stored, and what the list says of
    /// it: the model's, for its projector and its draft; the assistant's, for the other
    /// slots' model and binary. `None` — there is none, or it is a relative path, which the
    /// list does not write.
    fn neighbour(&self, id: FieldId) -> Option<(String, &'static str)> {
        use FieldId::*;
        let (x, ix, e) = (
            &self.config.engine.managed,
            &self.config.impersonation_engine.managed,
            &self.config.embed.managed,
        );
        let (value, detail) = match id {
            XMmproj | XDraftModel => (x.model_path.as_deref(), "ui.complete.place_model"),
            IxMmproj | IxDraftModel => (
                ix.model_path.as_deref().or(x.model_path.as_deref()),
                "ui.complete.place_model",
            ),
            IxModel | EModel => (x.model_path.as_deref(), "ui.complete.place_models"),
            XModel => (
                ix.model_path.as_deref().or(e.model_path.as_deref()),
                "ui.complete.place_models",
            ),
            IxBinary | EBinary => (x.binary.as_deref(), "ui.complete.place_binary"),
            XBinary => (
                ix.binary.as_deref().or(e.binary.as_deref()),
                "ui.complete.place_binary",
            ),
            _ => return None,
        };
        let value = value?.trim();
        let folder = &value[..value.rfind(std::path::is_separator)? + 1];
        let absolute = TypedPath::in_field(PathUse::Folder, folder)?;
        (!absolute.is_empty()).then(|| (folder.to_string(), detail))
    }

    /// The row `rows` highlights: the one the person moved to, else the first of a path
    /// that is not whole.
    fn path_highlighted(&self, rows: &Rows) -> Option<usize> {
        let editor = self.editor.as_ref()?;
        match &editor.paths.as_ref()?.moved {
            Some((text, row)) if *text == editor.input.text() => {
                Some((*row).min(rows.hits.len().saturating_sub(1)))
            }
            _ => rows.highlighted(),
        }
    }

    /// The rest of the highlighted name, drawn after the cursor. Nothing in the monochrome
    /// mode, which has no colour to tell it from what was typed.
    fn path_rest(&self, said: Option<&Said>) -> String {
        match said {
            Some(Said::Rows { rows, .. }) => self.rest_of(rows),
            _ => String::new(),
        }
    }

    fn rest_of(&self, rows: &Rows) -> String {
        let Some(editor) = self.editor.as_ref() else {
            return String::new();
        };
        let at_end = editor.input.cursor().1 == editor.input.text().chars().count();
        if self.palette().mono || !at_end {
            return String::new();
        }
        self.path_highlighted(rows)
            .map(|row| rows.rest(row).to_string())
            .unwrap_or_default()
    }

    /// Whether the list is in view: drawn in the last frame, or the rest of a name after the
    /// cursor. `Esc` closes it then, and the editor otherwise.
    fn path_list_seen(&self, said: Option<&Said>) -> bool {
        self.path_list().is_some_and(|list| list.drawn > 0) || !self.path_rest(said).is_empty()
    }

    /// The keys of the list under the editor; `true` — the key was the list's. A key it has
    /// no use for goes to the editor as it went without one: `Enter` on a whole path among
    /// them, which saves it.
    pub(super) fn path_key(&mut self, key: &KeyEvent) -> bool {
        if !key.modifiers.is_empty() {
            return false;
        }
        let Some(list) = self.path_list() else {
            return false;
        };
        if key.code == KeyCode::Tab && list.dismissed {
            if let Some(list) = self.path_list_mut() {
                list.dismissed = false;
            }
            return true;
        }
        let said = self.path_said();
        if key.code == KeyCode::Esc && self.path_list_seen(said.as_ref()) {
            if let Some(list) = self.path_list_mut() {
                list.dismissed = true;
                list.moved = None;
            }
            return true;
        }
        match said {
            Some(Said::Rows { rows, .. }) => self.path_row_key(key.code, &rows),
            // `Tab` asks for a completion there is none of; the editor has no use for it.
            Some(Said::Nothing { .. }) | None => key.code == KeyCode::Tab,
        }
    }

    fn path_list_mut(&mut self) -> Option<&mut PathList> {
        self.editor.as_mut()?.paths.as_mut()
    }

    /// A key over the list's rows; `false` — the rows have no use for it.
    fn path_row_key(&mut self, key: KeyCode, rows: &Rows) -> bool {
        let last = rows.hits.len().saturating_sub(1);
        let at = self.path_highlighted(rows);
        let drawn = self.path_list().is_some_and(|list| list.drawn > 0);
        match key {
            // Into a list with nothing highlighted from the end nearer the strip.
            KeyCode::Up if drawn => {
                self.move_path_highlight(at.map_or(last, |i| i.saturating_sub(1)))
            }
            KeyCode::Down if drawn => self.move_path_highlight(at.map_or(0, |i| (i + 1).min(last))),
            KeyCode::Tab => {
                self.take_path_row(rows, at.unwrap_or(0));
            }
            KeyCode::Right if !self.rest_of(rows).is_empty() => {
                self.take_path_row(rows, at.unwrap_or(0));
            }
            // Completes, and does no more: the path it leaves is saved by the next press.
            KeyCode::Enter => return at.is_some_and(|i| self.take_path_row(rows, i)),
            _ => return false,
        }
        true
    }

    fn move_path_highlight(&mut self, row: usize) {
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        let text = editor.input.text();
        if let Some(list) = editor.paths.as_mut() {
            list.moved = Some((text, row));
        }
    }

    /// Writes row `row` into the editor in place of the name being typed — one undo unit.
    /// `false` when it stands there already.
    fn take_path_row(&mut self, rows: &Rows, row: usize) -> bool {
        let Some(written) = rows.written(row) else {
            return false;
        };
        let Some(editor) = self.editor.as_mut() else {
            return false;
        };
        let text = editor.input.text();
        let kept: String = text.chars().take(rows.start).collect();
        if format!("{kept}{written}") == text {
            return false;
        }
        let end = text.chars().count();
        editor.input.replace_range(0, rows.start, end, &written);
        editor.error = None;
        if let Some(list) = editor.paths.as_mut() {
            list.moved = None;
            list.scroll = ListScroll::default();
        }
        true
    }

    /// The folder to be read now, once: the one the path is being typed in, or the places
    /// of an empty field. The loop sends it (`AppCommand::ReadFolder`).
    pub fn take_folder_request(&mut self) -> Option<(PathUse, String)> {
        let wanted = self.typed_path().and_then(|typed| {
            let (folder, _) = typed.split()?;
            Some(folder.to_string())
        });
        let list = self.path_list_mut()?;
        if list.asked == wanted {
            return None;
        }
        list.read = None;
        list.asked = wanted.clone();
        Some((list.used, wanted?))
    }

    /// Whether the folder asked for is still being read.
    pub fn folder_is_awaited(&self) -> bool {
        self.path_list()
            .is_some_and(|list| list.asked.is_some() && list.read.is_none())
    }

    /// What was read; nothing is done with a folder that is no longer typed, nor with one
    /// asked for by an editor that has been closed.
    pub fn set_folder(&mut self, used: PathUse, folder: String, found: Arc<Found>) {
        if let Some(list) = self.path_list_mut()
            && list.used == used
            && list.asked.as_ref() == Some(&folder)
        {
            list.read = Some(found);
        }
    }

    /// What two keys read in one batch were, when they were keys and not a paste
    /// (research §3.10): the text to put into the editor, and the key after it. On Windows
    /// a paste arrives as key presses, so a batch of two reads as one
    /// (`app::runtime::input`); the editor knows better while its list is open.
    ///
    /// A run of `Enter` is one: the second would act on a path no frame has shown yet.
    pub fn keys_of_batch<'a>(&self, text: &'a str) -> Option<(&'a str, KeyCode)> {
        self.typed_path()?;
        if !text.is_empty() && text.chars().all(|c| c == '\r') {
            return Some(("", KeyCode::Enter));
        }
        let typed = text.strip_suffix('\t')?;
        (!typed.contains(['\r', '\n', '\t'])).then_some((typed, KeyCode::Tab))
    }

    /// The mouse over the list: the wheel scrolls it, a press highlights a row, a double
    /// press is `Enter` there (spec §11.3). `None` — the pointer is elsewhere.
    pub(super) fn path_mouse(
        &mut self,
        mouse: MouseEvent,
        unit: SelectUnit,
    ) -> Option<Option<SettingsIntent>> {
        let list = self.path_list()?;
        if list.drawn == 0 || !list.scroll.holds(mouse.column, mouse.row) {
            return None;
        }
        let Some(Said::Rows { rows, .. }) = self.path_said() else {
            return Some(None);
        };
        let highlighted = self.path_highlighted(&rows);
        let mut row = highlighted.unwrap_or(0);
        let pressed = self.path_list_mut()?.scroll.on_mouse(mouse, &mut row);
        // The wheel over a list with nothing highlighted only scrolls it.
        if pressed || highlighted.is_some() {
            self.move_path_highlight(row);
        }
        if pressed && unit == SelectUnit::Word {
            let enter = KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE);
            return Some(self.handle_key(enter));
        }
        Some(None)
    }

    /// What the list draws and where, worked out before the strip is: the strip's title
    /// gives way to the list's legend where the list is drawn. `strip` — where the editor
    /// stands, `inner` — the panel it stands in.
    pub(super) fn path_layout(&self, strip: Rect, inner: Rect) -> PathLayout {
        let said = self.path_said();
        let rest = self.path_rest(said.as_ref());
        let view = said.as_ref().map(|said| self.path_view(said));
        let area = view
            .as_ref()
            .and_then(|view| list_area(strip, inner, view.rows.len()));
        PathLayout {
            rest,
            drawn: view.zip(area),
        }
    }

    /// The rows the list shows, with what stands on its borders.
    fn path_view(&self, said: &Said) -> View {
        let loc = self.loc();
        let folder = said.folder();
        let title = if folder.is_empty() {
            loc.t("ui.complete.places").to_string()
        } else {
            shown(folder)
        };
        match said {
            Said::Rows { rows, .. } => {
                let highlighted = self.path_highlighted(rows);
                let rows = rows
                    .hits
                    .iter()
                    .filter_map(|hit| {
                        let Item::Value(value) = &hit.item else {
                            return None;
                        };
                        Some(CommandRow {
                            accents: hit.accents(&value.label),
                            label: value.label.clone().into(),
                            description: value.detail.clone().into(),
                            verbatim: true,
                            ..CommandRow::default()
                        })
                    })
                    .collect();
                View {
                    rows,
                    highlighted,
                    title,
                    legend: if highlighted.is_some() {
                        "ui.complete.legend_complete"
                    } else {
                        "ui.complete.legend_save"
                    },
                }
            }
            Said::Nothing { why, .. } => View {
                rows: vec![CommandRow {
                    label: loc.t(why).to_string().into(),
                    muted: true,
                    ..CommandRow::default()
                }],
                highlighted: None,
                title,
                legend: "ui.complete.legend_save",
            },
        }
    }

    /// Draws the list where [`Self::path_layout`] put it, and remembers whether it was.
    pub(super) fn render_path_list(&mut self, frame: &mut Frame, layout: PathLayout) {
        let palette = self.palette();
        let loc = self.loc();
        let Some(list) = self.path_list_mut() else {
            return;
        };
        list.drawn = 0;
        let Some((view, area)) = layout.drawn else {
            return;
        };
        list.drawn = area.height;
        let on_border = usize::from(area.width.saturating_sub(4));
        let title = crate::shared::wrap::elide_middle(&view.title, on_border);
        command_list::render_in(
            frame,
            area,
            &view.rows,
            view.highlighted,
            &Frames {
                title: &title,
                legend: loc.t(view.legend),
            },
            &mut list.scroll,
            &palette,
        );
    }

    /// The screen cell row `row` of the list was drawn on, for tests that click it.
    #[cfg(test)]
    pub(super) fn path_cell(&self, row: usize) -> Option<(u16, u16)> {
        self.path_list()?.scroll.cell_of(row)
    }

    /// The rows the list took in the last frame, for tests.
    #[cfg(test)]
    pub(super) fn path_list_drawn(&self) -> u16 {
        self.path_list().map_or(0, |list| list.drawn)
    }

    /// Opens the editor of the model's path with `text` in it, for the tests of the loop
    /// that answers its list.
    #[cfg(test)]
    pub fn edit_model_path(&mut self, text: &str) {
        self.open_text_editor(FieldId::XModel, text);
    }

    /// The text of the open editor, for the same tests.
    #[cfg(test)]
    pub fn edited_text(&self) -> Option<String> {
        Some(self.editor.as_ref()?.input.text())
    }
}

/// What the list under the editor draws in a frame, and the rest of the name after the
/// cursor.
pub(super) struct PathLayout {
    pub(super) rest: String,
    drawn: Option<(View, Rect)>,
}

impl PathLayout {
    /// Whether the list is drawn, so that its legend, not the strip's title, says the keys.
    pub(super) fn is_drawn(&self) -> bool {
        self.drawn.is_some()
    }
}
