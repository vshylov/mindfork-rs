//! Chat screen — completing a command while it is typed: the highlight, the keys, the
//! mouse (docs/research/command-completion.md, spec §11.5). Part of the [`super`] module.
//!
//! What the line could become is [`crate::features::command_completion`]'s, what it looks
//! like is [`crate::widgets::command_list`]'s. Nothing here is modal: the cursor stays in
//! the box, and a key the list has no use for goes where it went without it.
//!
//! The offer is asked for whenever it is needed rather than kept: it is a function of the
//! box and of what stands in front of it, and a copy would have to be dropped at every one
//! of the places that change either.

use super::completion_values::Known;
use super::*;
use crate::features::command_catalog::Row;
use crate::features::command_completion::{self, Hit, Item, Offer, Rows};
use crate::widgets::command_list::{self, CommandRow, Frames};

/// What the list remembers between two keys.
#[derive(Debug, Default)]
pub(super) struct Completion {
    /// Closed with `Esc`, until the box no longer starts with `/` or `Tab` asks for it.
    dismissed: bool,
    /// The row the person moved the highlight to, and the text it was moved over: typing
    /// on gives the highlight back to the first row.
    moved: Option<(String, usize)>,
    scroll: ListScroll,
    /// The values the orchestrator was asked for (research §3.11).
    pub(super) known: Known,
    /// The offer of the frame being drawn. Four of its parts ask, and in a long chat the
    /// messages `/fork` names are many to go through.
    of_frame: Option<Option<Offer>>,
    /// The rows of the screen the list took in the last frame; `0` — it was not drawn.
    drawn: u16,
    /// The rows of the feed in the last frame: whether there is room for a list is known
    /// before the next one by the window of this one.
    feed_h: u16,
}

impl Completion {
    /// Closed by the person: nothing is asked for a list that is not open.
    pub(super) fn is_dismissed(&self) -> bool {
        self.dismissed
    }
}

/// The list as it is drawn.
struct View<'a> {
    rows: Vec<CommandRow<'a>>,
    highlighted: Option<usize>,
    title: String,
    /// What the keys do now (a `ui.*` key).
    legend: &'static str,
}

impl ChatScreen {
    /// What the list has to say about the box now; `None` — it is closed.
    pub(super) fn offer(&self) -> Option<Offer> {
        match &self.completion.of_frame {
            Some(offer) => offer.clone(),
            None => self.offer_now(),
        }
    }

    /// Nothing changes the box while a frame is drawn, so it is drawn from one offer.
    pub(super) fn hold_the_offer(&mut self) {
        self.completion.of_frame = None;
        self.completion.of_frame = Some(self.offer_now());
    }

    pub(super) fn release_the_offer(&mut self) {
        self.completion.of_frame = None;
    }

    fn offer_now(&self) -> Option<Offer> {
        if self.completion.dismissed
            || self.edit.is_some()
            || self.box_is_covered()
            || self.input.first_non_whitespace() != Some('/')
            || self.input.line_count() != 1
            || self.input.has_selection()
        {
            return None;
        }
        let offer =
            command_completion::offer(&self.input.text(), self.input.cursor().1, self.loc, self)?;
        // A transcript sends nothing, so "`Enter` sends it" is not true there.
        let unsent = matches!(offer, Offer::Unknown { .. }) && self.read_only();
        (!unsent).then_some(offer)
    }

    /// Whether something stands in front of the box and takes its keys: a popup, the
    /// in-feed search, the impersonation preview.
    pub(super) fn box_is_covered(&self) -> bool {
        self.search.is_some() || self.impersonation.is_some() || self.popup_is_open()
    }

    /// The row highlighted in `rows`: the one the person moved to, else the first of a line
    /// that is not whole.
    fn highlighted(&self, rows: &Rows) -> Option<usize> {
        match &self.completion.moved {
            Some((text, row)) if *text == self.input.text() => {
                Some((*row).min(rows.hits.len().saturating_sub(1)))
            }
            _ => rows.highlighted(),
        }
    }

    /// Whether the last frame had room for the list. Without it there is only the rest of
    /// the word after the cursor, and the keys that are about the list are the chat's.
    fn list_has_room(&self) -> bool {
        command_list::height(1, self.completion.feed_h) > 0
    }

    /// Whether the list is over the box with a command in it, so that its legend, and not
    /// the box's title, says what `Enter` does.
    pub(super) fn list_says_the_keys(&self) -> bool {
        self.list_has_room()
            && matches!(
                self.offer(),
                Some(Offer::Rows(_) | Offer::Argument { .. } | Offer::Nothing { .. })
            )
    }

    /// The rest of the highlighted word, drawn after the cursor. Nothing in the monochrome
    /// mode, which has no colour to tell it from what was typed.
    pub(super) fn completion_rest(&self) -> String {
        if self.palette.mono {
            return String::new();
        }
        match self.offer() {
            Some(Offer::Rows(rows)) if self.cursor_is_at_the_end() => self
                .highlighted(&rows)
                .map(|row| rows.rest(row).to_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    }

    fn cursor_is_at_the_end(&self) -> bool {
        self.input
            .line_strings()
            .first()
            .is_some_and(|line| self.input.cursor() == (0, line.chars().count()))
    }

    /// Whether `Enter` will not send what stands in the box: it is a command, or the list
    /// would complete it into one. What the box colours, the spellcheck skips and the
    /// monochrome mode says with a word (spec §11.5).
    pub(super) fn line_is_command(&self) -> bool {
        self.input_is_command() || matches!(self.offer(), Some(Offer::Rows(_)))
    }

    /// The keys of the list. `None` — the key is not the list's, and goes on as it would
    /// without one; `Enter` on a whole line among them, which is how a command runs.
    pub(super) fn handle_completion_key(&mut self, key: KeyEvent) -> Option<Option<ChatIntent>> {
        if !key.modifiers.is_empty() {
            return None;
        }
        if key.code == KeyCode::Tab && self.completion.dismissed {
            self.completion.dismissed = false;
            if self.offer().is_some() {
                return Some(None);
            }
        }
        let offer = self.offer()?;
        let seen = self.list_has_room() || !self.completion_rest().is_empty();
        if key.code == KeyCode::Esc && seen {
            self.completion.dismissed = true;
            self.completion.moved = None;
            return Some(None);
        }
        let taken = match offer {
            Offer::Rows(rows) => self.row_key(key.code, &rows),
            // `Tab` asks for a completion there is none of.
            _ => key.code == KeyCode::Tab,
        };
        taken.then_some(None)
    }

    /// A key over the list's rows; `false` — the rows have no use for it.
    fn row_key(&mut self, key: KeyCode, rows: &Rows) -> bool {
        let last = rows.hits.len().saturating_sub(1);
        let at = self.highlighted(rows);
        match key {
            KeyCode::Up if self.list_has_room() => {
                // Into a list with nothing highlighted from the end that is nearer the box.
                self.move_highlight(at.map_or(last, |i| i.saturating_sub(1)));
            }
            KeyCode::Down if self.list_has_room() => {
                self.move_highlight(at.map_or(0, |i| (i + 1).min(last)));
            }
            KeyCode::Tab => {
                self.take_row(rows, at.unwrap_or(0));
            }
            KeyCode::Right if !self.completion_rest().is_empty() => {
                self.take_row(rows, at.unwrap_or(0));
            }
            // Completes, and does no more: the line it leaves is run by the next press.
            KeyCode::Enter => return at.is_some_and(|i| self.take_row(rows, i)),
            _ => return false,
        }
        true
    }

    fn move_highlight(&mut self, row: usize) {
        self.completion.moved = Some((self.input.text(), row));
    }

    /// Writes row `row` into the box in place of the word being typed — one undo unit.
    /// `false` when it stands there already.
    fn take_row(&mut self, rows: &Rows, row: usize) -> bool {
        let Some(written) = rows.written(row) else {
            return false;
        };
        let line = self.input.text();
        let kept: String = line.chars().take(rows.start).collect();
        if format!("{kept}{written}") == line {
            return false;
        }
        self.input
            .replace_range(0, rows.start, line.chars().count(), &written);
        self.completion.moved = None;
        self.completion.scroll = ListScroll::default();
        self.mark_input_changed();
        true
    }

    /// The box changed: closed with `Esc`, the list stays closed for the command it was
    /// closed on and no longer.
    pub(super) fn completion_follows_the_box(&mut self) {
        if self.input.first_non_whitespace() != Some('/') {
            self.completion.dismissed = false;
            self.completion.moved = None;
        }
    }

    /// The mouse over the list: the wheel scrolls it, a press highlights a row, a double
    /// press is `Enter` there (spec §11.3). `None` — the pointer is elsewhere, or a gesture
    /// that began elsewhere is passing over.
    pub(super) fn completion_mouse(
        &mut self,
        mouse: MouseEvent,
        unit: SelectUnit,
    ) -> Option<Option<ChatIntent>> {
        if self.completion.drawn == 0
            || self.mouse_press.is_some()
            || !self.completion.scroll.holds(mouse.column, mouse.row)
        {
            return None;
        }
        let Some(Offer::Rows(rows)) = self.offer() else {
            return Some(None);
        };
        let highlighted = self.highlighted(&rows);
        let mut row = highlighted.unwrap_or(0);
        let pressed = self.completion.scroll.on_mouse(mouse, &mut row);
        // The wheel over a list with nothing highlighted only scrolls it.
        if pressed || highlighted.is_some() {
            self.move_highlight(row);
        }
        if pressed && unit == SelectUnit::Word {
            return Some(self.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)));
        }
        Some(None)
    }

    /// What two keys read in one batch were, when they were keys and not a paste
    /// (research §3.10): the text to put into the box, and the key after it. On Windows a
    /// paste arrives as key presses, so a batch of two reads as one
    /// (`app::runtime::input`); the box knows better while a command is typed in it.
    ///
    /// A run of `Enter` is one: the second would act on a line no frame has shown yet, and
    /// seeing it is what the second press is for.
    pub fn keys_of_batch<'a>(&self, text: &'a str) -> Option<(&'a str, KeyCode)> {
        if text.chars().all(|c| c == '\r') {
            return self.offer().map(|_| ("", KeyCode::Enter));
        }
        let typed = text.strip_suffix('\t')?;
        let first = self
            .input
            .first_non_whitespace()
            .or_else(|| typed.chars().next());
        let command = first == Some('/')
            && self.edit.is_none()
            && !self.box_is_covered()
            && !typed.contains(['\r', '\n', '\t']);
        command.then_some((typed, KeyCode::Tab))
    }

    /// The rows the list shows now, with what stands on its borders.
    fn completion_view<'a>(&self, offer: &'a Offer) -> View<'a> {
        let commands = || self.loc.t("ui.complete.title").to_string();
        match offer {
            Offer::Rows(rows) => {
                let highlighted = self.highlighted(rows);
                View {
                    rows: rows.hits.iter().map(|hit| self.hit_row(hit)).collect(),
                    highlighted,
                    title: rows
                        .of
                        .map_or_else(commands, |row| row.list_label(self.loc)),
                    legend: if highlighted.is_some() {
                        "ui.complete.legend_complete"
                    } else {
                        "ui.complete.legend_run"
                    },
                }
            }
            Offer::Argument { row, whole } | Offer::Nothing { row, whole, .. } => {
                let mut only = self.command_row(row);
                if let Offer::Nothing { why, .. } = offer {
                    only.muted = true;
                    only.description = self.loc.t(why).into();
                }
                View {
                    rows: vec![only],
                    highlighted: None,
                    title: commands(),
                    legend: if *whole {
                        "ui.complete.legend_run"
                    } else {
                        "ui.complete.legend_argument"
                    },
                }
            }
            Offer::Unknown { word } => View {
                rows: vec![CommandRow {
                    label: self.loc.tf("ui.complete.unknown", &[("word", word)]).into(),
                    muted: true,
                    ..CommandRow::default()
                }],
                highlighted: None,
                title: commands(),
                legend: "ui.complete.legend_send",
            },
        }
    }

    /// A row of something that fits: the matched letters are in its label.
    fn hit_row<'a>(&self, hit: &'a Hit) -> CommandRow<'a> {
        let row = match &hit.item {
            Item::Command(row) => self.command_row(row),
            Item::Value(value) => CommandRow {
                label: value.label.as_str().into(),
                description: value.detail.as_str().into(),
                verbatim: true,
                ..CommandRow::default()
            },
        };
        CommandRow {
            accents: hit.accents(&row.label),
            ..row
        }
    }

    /// A command's row, with the reason in place of the description where it cannot run
    /// now (research §3.6).
    fn command_row(&self, row: &Row) -> CommandRow<'static> {
        let why = row
            .refused(self.read_only(), self.generating)
            .or_else(|| self.nothing_to_stop(row));
        CommandRow {
            label: row.list_label(self.loc).into(),
            muted: why.is_some(),
            description: match why {
                Some(why) => self.loc.t(why).into(),
                None => row.description(self.loc).into(),
            },
            ..CommandRow::default()
        }
    }

    /// Whether the list will take other rows of the screen than it did in the last frame.
    /// Then the next one is drawn whole: the list covers the feed and uncovers it, and the
    /// cell diff leaves half of a wide glyph behind on the terminals that do not clear it
    /// themselves ([`Self::request_full_redraw`]).
    pub(super) fn completion_moves(&self) -> bool {
        let rows = match self.offer() {
            Some(Offer::Rows(rows)) => rows.hits.len(),
            Some(_) => 1,
            None => 0,
        };
        command_list::height(rows, self.completion.feed_h) != self.completion.drawn
    }

    /// The screen cell row `row` was drawn on, for tests that click it.
    #[cfg(test)]
    pub(super) fn completion_cell(&self, row: usize) -> Option<(u16, u16)> {
        self.completion.scroll.cell_of(row)
    }

    /// Draws the list over the last rows of `feed`.
    pub(super) fn render_completion(&mut self, frame: &mut Frame, feed: Rect) {
        self.completion.feed_h = feed.height;
        self.completion.drawn = 0;
        let Some(offer) = self.offer() else {
            return;
        };
        let view = self.completion_view(&offer);
        self.completion.drawn = command_list::height(view.rows.len(), feed.height);
        command_list::render(
            frame,
            feed,
            &view.rows,
            view.highlighted,
            &Frames {
                title: &view.title,
                legend: self.loc.t(view.legend),
            },
            &mut self.completion.scroll,
            &self.palette,
        );
    }
}
