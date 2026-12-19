//! The list of commands over the input box while one is typed
//! (docs/research/command-completion.md §3.1, spec §11.5), and of the paths under a
//! settings field's editor (docs/research/settings-path-completion.md §3.1).
//!
//! Not a popup: it takes no keys and no focus, dims nothing and asks for no room of its
//! own — it is drawn over the feed's last rows, or not at all where the feed is too short
//! ([`height`]); on the settings screen in the rows a caller found for it ([`render_in`]).
//! What its rows are and which one is highlighted is the screen's
//! (`screens::chat::completion`, `screens::settings::paths`).

use std::borrow::Cow;

use ratatui::Frame;
use ratatui::layout::{Margin, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, List, ListItem};

use crate::features::command_completion::brief;
use crate::shared::theme::Palette;
use crate::shared::ui::{ListScroll, fit_title, render_scrollbar};
use crate::shared::wrap;

/// The most rows of commands shown at once; the rest scroll.
const ROWS_MAX: u16 = 8;

/// The rows of commands the list is worth opening for, and the feed it needs for them: the
/// three, the border, and one row of the conversation left above.
const ROWS_MIN: u16 = 3;
const FEED_MIN: u16 = ROWS_MIN + BORDER + 1;
const BORDER: u16 = 2;

/// The columns of the rail before a row: the highlighted one's mark, or its indent.
const RAIL: usize = 2;

/// The widest label the column of descriptions is moved for. A longer one pushes its own
/// description alone (docs/lessons.md §5, one wide label in an aligned table). A third of
/// a wide list, where every row is in view; in one that scrolls the widest label is
/// usually out of it, and a column moved for it would stand far from the rows that are.
fn label_max(rows: usize, inner: usize) -> usize {
    if rows > usize::from(ROWS_MAX) {
        LABEL_MAX
    } else {
        LABEL_MAX.max(inner / 3)
    }
}
const LABEL_MAX: usize = 24;

/// Between a label and its description.
const GAP: usize = 2;

/// The narrowest list that has descriptions at all.
const DESCRIBED_FROM: usize = 40;

/// One row as it is drawn.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandRow<'a> {
    pub label: Cow<'a, str>,
    /// The characters of the label the typed letters matched.
    pub accents: Vec<usize>,
    /// The whole description: the list shows what fits of it.
    pub description: Cow<'a, str>,
    /// The command cannot run now: the row is muted and `description` is the reason.
    pub muted: bool,
    /// Not the application's words but the person's: a file's name, a message. The label
    /// is cut in its middle, where it is neither the folder nor the file, and the
    /// description at its end, since its first clause says no more than another.
    pub verbatim: bool,
}

/// What the list is drawn with, besides its rows.
pub struct Frames<'a> {
    pub title: &'a str,
    /// What the keys do now: on the bottom border.
    pub legend: &'a str,
}

/// The rows of the screen the list takes for `rows` commands over a feed `feed_h` rows
/// tall — `0`, not drawn: the feed has no room to spare.
pub fn height(rows: usize, feed_h: u16) -> u16 {
    if rows == 0 || feed_h < FEED_MIN {
        return 0;
    }
    wanted(rows).min(feed_h - 1)
}

/// The rows of the screen a list of `rows` takes where it has all it wants.
pub fn wanted(rows: usize) -> u16 {
    let rows = u16::try_from(rows).unwrap_or(ROWS_MAX).min(ROWS_MAX);
    rows + BORDER
}

/// The fewest rows of the screen a list is worth drawing in: its border and three rows.
pub const SMALLEST: u16 = ROWS_MIN + BORDER;

/// Draws the list on the last rows of `feed`. Its border stands where the feed's would:
/// the two are as wide, so the list reads as a panel between the conversation and the box
/// rather than a window over them.
pub fn render(
    frame: &mut Frame,
    feed: Rect,
    rows: &[CommandRow<'_>],
    highlighted: Option<usize>,
    frames: &Frames<'_>,
    scroll: &mut ListScroll,
    palette: &Palette,
) {
    let h = height(rows.len(), feed.height);
    if h == 0 {
        return;
    }
    let area = Rect {
        y: feed.bottom() - h,
        height: h,
        ..feed
    };
    render_in(frame, area, rows, highlighted, frames, scroll, palette);
}

/// Draws the list in all of `area`, which a caller has found room for: its border, and the
/// rows that fit inside it.
pub fn render_in(
    frame: &mut Frame,
    area: Rect,
    rows: &[CommandRow<'_>],
    highlighted: Option<usize>,
    frames: &Frames<'_>,
    scroll: &mut ListScroll,
    palette: &Palette,
) {
    let h = area.height;
    if h <= BORDER || rows.is_empty() {
        return;
    }
    frame.render_widget(Clear, area);
    let on_border = usize::from(area.width.saturating_sub(4));
    let block = palette
        .panel(fit_title(frames.title, on_border), true)
        .title_bottom(Line::from(Span::styled(
            format!(" {} ", fit_title(frames.legend, on_border)),
            palette.muted_style(),
        )));
    let inner = usize::from(area.width.saturating_sub(BORDER));
    let label_w = rows
        .iter()
        .map(|r| wrap::str_width(&r.label))
        .filter(|w| *w <= label_max(rows.len(), inner))
        .max()
        .unwrap_or(LABEL_MAX);
    let view_h = usize::from(h - BORDER);
    // A knowledge base has thousands of sources, and every frame draws eight of them: the
    // rows that cannot be in view are left blank.
    let offset = scroll.offset().min(rows.len().saturating_sub(view_h));
    let near = |i: usize, of: usize| i.abs_diff(of) <= view_h;
    let items: Vec<ListItem> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            if near(i, offset) || highlighted.is_some_and(|at| near(i, at)) {
                ListItem::new(line(row, highlighted == Some(i), label_w, inner, palette))
            } else {
                ListItem::new("")
            }
        })
        .collect();
    let list = List::new(items)
        .block(block)
        .highlight_style(Style::new().bg(palette.keycap_bg));
    scroll.render(frame, list, area, rows.len(), view_h, highlighted);
    let bar = area.inner(Margin::new(0, 1));
    let shown = usize::from(bar.height);
    render_scrollbar(
        frame,
        bar,
        rows.len(),
        shown,
        scroll.offset(),
        true,
        palette,
    );
}

/// One row: the rail, the label with its matched letters, the description.
fn line(
    row: &CommandRow<'_>,
    highlighted: bool,
    label_w: usize,
    inner: usize,
    palette: &Palette,
) -> Line<'static> {
    // The rail is a glyph, so the monochrome mode has its mark of the highlighted row in it.
    let rail = match (highlighted, palette.selected_mark()) {
        (true, Some(mark)) => Span::raw(mark),
        (true, None) => Span::styled("▌ ", Style::new().fg(palette.success)),
        (false, _) => Span::raw(" ".repeat(RAIL)),
    };
    let room = inner.saturating_sub(RAIL);
    let label = if row.verbatim {
        wrap::elide_middle(&row.label, room)
    } else {
        wrap::truncate_to_width(&row.label, room).0
    };
    let used = wrap::str_width(&label);
    // A label cut in its middle has its letters elsewhere.
    let whole = label == row.label;
    let base = if row.muted {
        palette.muted_style()
    } else {
        Style::new().fg(palette.text)
    };
    let mut spans = vec![rail];
    for (i, c) in label.chars().enumerate() {
        let style = if whole && row.accents.contains(&i) && !row.muted {
            palette.accent_style()
        } else {
            base
        };
        spans.push(Span::styled(c.to_string(), style));
    }
    if inner < DESCRIBED_FROM {
        return Line::from(spans);
    }
    let pad = label_w.saturating_sub(used) + GAP;
    let left = room.saturating_sub(used + pad);
    spans.push(Span::raw(" ".repeat(pad)));
    spans.push(Span::styled(
        if row.verbatim {
            wrap::truncate_to_width(&row.description, left).0
        } else {
            fit_description(&row.description, left)
        },
        palette.muted_style(),
    ));
    Line::from(spans)
}

/// What a description shows in `width` columns: the whole where it fits, its first clause
/// where it does not, and that cut with its "…" if it has to be (fork F4).
fn fit_description(description: &str, width: usize) -> String {
    if wrap::str_width(description) <= width {
        return description.to_string();
    }
    wrap::truncate_to_width(brief(description), width).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    const FRAMES: Frames<'static> = Frames {
        title: "Commands",
        legend: "Enter complete · Esc close",
    };

    fn rows(n: usize) -> Vec<CommandRow<'static>> {
        (1..=n)
            .map(|i| CommandRow {
                label: format!("/command{i}").into(),
                description: format!("what {i} does; and more about it").into(),
                ..CommandRow::default()
            })
            .collect()
    }

    fn screen(
        rows: &[CommandRow<'_>],
        highlighted: Option<usize>,
        (w, h): (u16, u16),
        palette: &Palette,
    ) -> Vec<String> {
        let mut scroll = ListScroll::default();
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| {
            render(
                f,
                f.area(),
                rows,
                highlighted,
                &FRAMES,
                &mut scroll,
                palette,
            )
        })
        .unwrap();
        let buf = term.backend().buffer().clone();
        (0..h)
            .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect())
            .collect()
    }

    #[test]
    fn it_takes_its_rows_and_leaves_the_feed_one() {
        for (rows, feed, h) in [
            (0, 40, 0),
            (1, 40, 3),
            (3, 40, 5),
            (43, 40, 10),
            (43, 7, 6),
            (3, 6, 5),
            (3, 5, 0),
            (1, 0, 0),
        ] {
            assert_eq!(height(rows, feed), h, "{rows} rows over {feed}");
        }
    }

    #[test]
    fn it_stands_on_the_feeds_last_rows() {
        let drawn = screen(&rows(2), Some(0), (60, 12), &Palette::default());
        assert!(drawn[..8].iter().all(|r| r.trim().is_empty()), "{drawn:?}");
        assert!(drawn[8].contains("Commands"), "{drawn:?}");
        assert!(drawn[9].starts_with("│▌ /command1"), "{drawn:?}");
        assert!(drawn[10].starts_with("│  /command2"), "{drawn:?}");
        assert!(drawn[11].contains("Enter complete"), "{drawn:?}");
    }

    /// The descriptions share a column, which one long label does not move.
    #[test]
    fn a_long_label_pushes_its_own_description_alone() {
        let mut rows = rows(2);
        rows[1].label = "/a-command [with|a|long|set|of|many|words]".into();
        let drawn = screen(&rows, None, (90, 8), &Palette::default());
        let at = |r: &str| wrap::str_width(&r[..r.find("what").expect("a description")]);
        let short = drawn.iter().find(|r| r.contains("/command1")).unwrap();
        let long = drawn.iter().find(|r| r.contains("/a-command")).unwrap();
        assert_eq!(at(short), 1 + RAIL + "/command1".len() + GAP, "{drawn:?}");
        assert!(at(long) > at(short));
        assert!(long.contains("what 2 does; and more"), "{long:?}");
    }

    #[test]
    fn a_description_is_whole_or_its_first_clause_or_cut() {
        let text = "copy the conversation to the clipboard (F5); first N, last N";
        assert_eq!(fit_description(text, 80), text);
        assert_eq!(
            fit_description(text, 50),
            "copy the conversation to the clipboard"
        );
        let cut = fit_description(text, 20);
        assert!(cut.ends_with('…') && wrap::str_width(&cut) <= 20, "{cut:?}");
        // A narrow list has the labels alone.
        let drawn = screen(&rows(1), None, (38, 8), &Palette::default());
        assert!(drawn.iter().any(|r| r.contains("/command1")), "{drawn:?}");
        assert!(drawn.iter().all(|r| !r.contains("what")), "{drawn:?}");
    }

    /// Styling is stripped from a monochrome frame, so the highlighted row has a glyph.
    #[test]
    fn the_monochrome_mode_marks_the_highlighted_row() {
        let drawn = screen(&rows(2), Some(1), (60, 12), &Palette::mono());
        assert!(drawn[10].contains("› /command2"), "{drawn:?}");
        assert!(!drawn[9].contains('›'), "{drawn:?}");
    }

    /// A window moved from one end of a long list to the other by the highlight, and kept
    /// there once nothing is highlighted: no row of it is blank in either frame.
    #[test]
    fn a_long_list_is_drawn_where_it_jumps_to() {
        let rows = rows(500);
        let mut scroll = ListScroll::default();
        let mut term = Terminal::new(TestBackend::new(60, 20)).unwrap();
        for (highlighted, first) in [(Some(499), 493), (None, 493), (Some(3), 4), (None, 4)] {
            term.draw(|f| {
                let palette = Palette::default();
                render(
                    f,
                    f.area(),
                    &rows,
                    highlighted,
                    &FRAMES,
                    &mut scroll,
                    &palette,
                )
            })
            .unwrap();
            let buf = term.backend().buffer();
            for (i, y) in (11..19).enumerate() {
                let row: String = (0..60).map(|x| buf[(x, y)].symbol()).collect();
                let label = format!("/command{} ", first + i);
                assert!(row.contains(&label), "{highlighted:?}: {label} in {row:?}");
            }
        }
    }

    #[test]
    fn the_highlight_scrolls_into_view() {
        let drawn = screen(&rows(20), Some(15), (60, 20), &Palette::default());
        assert!(
            drawn.iter().any(|r| r.contains("▌ /command16")),
            "{drawn:?}"
        );
        assert!(drawn.iter().all(|r| !r.contains("/command1 ")), "{drawn:?}");
        assert!(
            drawn.iter().any(|r| r.ends_with('█')),
            "a scrollbar: {drawn:?}"
        );
        // Wherever a long list stands, the rows in view are drawn: none is the blank one a
        // row out of it is given.
        for at in [None, Some(0), Some(7), Some(8), Some(250), Some(499)] {
            let drawn = screen(&rows(500), at, (60, 20), &Palette::default());
            let shown = drawn.iter().filter(|r| r.contains("/command")).count();
            assert_eq!(shown, usize::from(ROWS_MAX), "{at:?}: {drawn:?}");
        }
        let short = screen(&rows(3), None, (60, 20), &Palette::default());
        assert!(short.iter().all(|r| !r.ends_with('█')), "{short:?}");
    }
}
