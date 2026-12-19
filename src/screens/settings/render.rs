//! Settings screen — rendering: the section menu, the subsection tab strip, the field
//! list, the Choice popup, and the search overlay. Part of the [super] module; split
//! out of the settings.rs monolith (see docs/history/refactoring-god-objects.md).

use super::helpers::*;
use super::*;

/// The section menu's width, and the narrowest the field pane beside it is
/// laid out — the two halves of the screen, and of its minimum window
/// ([`SettingsScreen::min_size`]).
const MENU_WIDTH: u16 = 24;
const FIELDS_MIN_WIDTH: u16 = 20;

impl SettingsScreen {
    // ---------- rendering ----------

    /// The palette from the working config copy: the colour mode, its theme and
    /// the terminal compatibility mode. Public for the render loop, which
    /// paints the canvas under this screen from the same palette the screen
    /// draws with (`app/runtime`, spec §11.6).
    pub fn palette(&self) -> Palette {
        Palette::for_interface(&self.config.interface)
    }

    /// The interface locale from the working config copy (axis B, docs/i18n-ui.md).
    pub(super) fn loc(&self) -> &'static crate::shared::i18n::Locale {
        crate::shared::i18n::locale(self.config.interface.language)
    }

    /// The smallest window the settings are drawn in (spec §11.1.1). The
    /// width is the layout's own arithmetic — the section menu's 24 columns,
    /// the 20 the field pane refuses to go below, the border; under it the
    /// menu is squeezed to a few letters. The height holds the menu — its
    /// title and its eight sections — inside the border, over a row of key
    /// hints; the footer takes more rows only where the window has them to
    /// spare (`shared::ui::footer_rows`).
    pub fn min_size(&self) -> MinSize {
        MinSize::new(MENU_WIDTH + FIELDS_MIN_WIDTH + 2, 12)
    }

    pub fn render(&mut self, frame: &mut Frame) {
        let palette = self.palette();
        let loc = self.loc();
        // The fields built from the **default** config, once per frame: the
        // `•` "modified" marker needs them, and so does the footer, which hides
        // `Del reset` on a row already at its default. Building them costs a
        // whole throwaway screen (`default_fields`), so the two consumers share
        // one build rather than taking one each.
        let defaults = self.default_fields();
        let hints = self.footer_hints(&defaults);
        // The hotkey line — below the panel (outside the border), right-aligned
        // and wrapping to as many rows as it needs, through the one hint grid
        // every screen's footer uses (`shared::ui::screen_chrome`).
        let chrome = screen_chrome(
            frame,
            &palette,
            format!(
                "{}{}",
                palette.glyphs().settings_icon,
                loc.t("ui.settings.ui.title")
            ),
            None,
            &hints,
            self.min_size(),
        );
        let (inner, status_area, hotkeys) = (chrome.inner, chrome.status, chrome.hotkeys);
        let area = frame.area();
        frame.render_widget(Paragraph::new(hotkeys), status_area);

        let [menu_area, fields_area] = Layout::horizontal([
            Constraint::Length(MENU_WIDTH),
            Constraint::Min(FIELDS_MIN_WIDTH),
        ])
        .areas(inner);

        // Section counters are tied to the selected modes (from the search index) —
        // the sum matches the number of fields in search.
        let counts = self.section_counts();
        self.render_menu(frame, menu_area, &counts);
        self.render_fields(frame, fields_area, &defaults);

        // The editor on top — with a real cursor (`InputBox::render` requires `&mut`).
        self.render_editor_popup(frame, area, inner, &palette);

        // The Choice-field picker popup — on top (the editor/choice are closed while
        // searching).
        if self.choice.is_some() {
            self.render_choice(frame, area, &palette);
        }

        // The model picker — above the fields, below the search overlay, like the
        // Choice popup it sits next to.
        if self.picker.is_some() {
            self.render_picker(frame, area, &palette);
        }

        // The review of an MCP server's held tools — over the fields, like the
        // picker (docs/research/mcp-2026.md §9, S3b).
        if self.review.is_some() {
            self.render_review(frame, inner, &palette);
        }

        // The field-search overlay — on top of everything (the editor is closed while
        // searching).
        if self.search.is_some() {
            self.render_search(frame, area, &palette);
        }
    }

    /// The contextual footer's hotkey hints for the current focus, section and
    /// selected field.
    ///
    /// Contextual footer. The hints differ **by focus** — that's what teaches the
    /// navigation model, which is otherwise undiscoverable: on the sections only
    /// Enter goes in, and inside the pane the arrows only change a value while Esc
    /// steps back out. Section-specific extras (Profiles: create/delete) are
    /// appended in both states. See docs/history/settings-navigation.md §5.1.
    ///
    /// Inside the pane the three value keys are also **per field**, because
    /// `handle_fields_key` is: `←→` only cycles a `Choice`, `Space` only flips a
    /// `Toggle`, and `Del` resets only where `reset_field` has something to do
    /// (never on profile/user data, and not on a row already at its default).
    /// A key that would be a no-op is not advertised — spec §11.2,
    /// docs/history/status-hints-unified.md §2.2.
    fn footer_hints(&self, defaults: &[FieldRow]) -> Vec<(&'static str, &'static str, bool)> {
        let loc = self.loc();
        let on_menu = self.focus == Focus::Menu;
        let mut hints: Vec<(&'static str, &'static str, bool)> = if on_menu {
            vec![
                ("Tab/↑↓", loc.t("ui.settings.hint.section"), false),
                ("Enter", loc.t("ui.settings.hint.enter_fields"), false),
                ("/", loc.t("ui.settings.hint.search"), false),
                ("Ctrl+Z/Y", loc.t("ui.settings.hint.undo"), false),
            ]
        } else {
            let fields = self.fields();
            let field = fields.get(self.field_idx);
            let mut hints = vec![("↑↓", loc.t("ui.settings.hint.fields"), false)];
            if matches!(field.map(|f| &f.kind), Some(FieldKind::Choice(_))) {
                hints.push(("←→", loc.t("ui.settings.hint.choose"), false));
            }
            hints.push(("Enter", loc.t("ui.settings.hint.edit"), false));
            if matches!(field.map(|f| &f.kind), Some(FieldKind::Toggle(_))) {
                hints.push(("Space", loc.t("ui.settings.hint.toggle"), false));
            }
            if field.is_some_and(|f| self.reset_changes_something(f, defaults)) {
                hints.push(("Del", loc.t("ui.settings.hint.reset"), false));
            }
            hints.extend([
                ("Tab", loc.t("ui.settings.hint.section"), false),
                ("/", loc.t("ui.settings.hint.search"), false),
                ("Ctrl+Z/Y", loc.t("ui.settings.hint.undo"), false),
            ]);
            hints
        };
        if matches!(self.section(), Section::Profiles | Section::Plugins) {
            hints.push(("Ctrl+N", loc.t("ui.settings.hint.new"), false));
            hints.push(("Ctrl+D", loc.t("ui.settings.hint.delete"), true));
        }
        hints.push(("F1", loc.t("ui.settings.hint.help"), false));
        hints.push((
            "Esc",
            if on_menu {
                loc.t("ui.settings.hint.close")
            } else {
                loc.t("ui.settings.hint.to_sections")
            },
            false,
        ));
        hints.push(("Ctrl+Q", loc.t("ui.settings.hint.quit"), false));
        hints
    }

    /// Whether `Del` on this row would change anything — the read-only twin of
    /// [`SettingsScreen::reset_field`], following the same three branches in the
    /// same order: a secret row resets when a secret is stored, user data never
    /// resets, and a config row resets only while its value differs from the
    /// default one. `defaults` is the per-frame [`SettingsScreen::default_fields`]
    /// build, shared with the `•` marker.
    fn reset_changes_something(&self, f: &FieldRow, defaults: &[FieldRow]) -> bool {
        if let Some(key) = self.secret_field_key(f.id) {
            return self.secret_present(Some(&key));
        }
        if is_profile_field(f.id) {
            return false;
        }
        let loc = self.loc();
        defaults
            .iter()
            .find(|d| d.id == f.id)
            .is_some_and(|d| value_text(&d.kind, loc) != value_text(&f.kind, loc))
    }

    /// Draws the field editor popup, when one is open (a no-op otherwise), and under it
    /// the list of a field that holds a path (docs/research/settings-path-completion.md
    /// §3.1) — in `inner`, the panel's rows.
    fn render_editor_popup(
        &mut self,
        frame: &mut Frame,
        area: Rect,
        inner: Rect,
        palette: &Palette,
    ) {
        let loc = self.loc();
        let newline_key = self.config.interface.newline_key;
        let Some(multiline) = self.editor.as_ref().map(|e| e.multiline) else {
            return;
        };
        let popup = if multiline {
            centered_rect(80, 40, multiline_popup_height(area), area)
        } else {
            centered_rect(60, 30, 3, area)
        };
        let paths = self.path_layout(popup, inner);
        let Some(editor) = self.editor.as_mut() else {
            return;
        };
        // System message/greeting — a large multiline popup with
        // wrapping; other fields — a compact single-line strip. On a validation
        // error the title carries a red message and the editor doesn't close.
        let err = editor.error.clone();
        let base_title = if editor.multiline {
            loc.tf(
                "ui.editor.multiline_footer",
                &[("newline", crate::shared::keys::newline_chord(newline_key))],
            )
        } else if paths.is_drawn() {
            // The list's legend says what `Enter` and `Esc` do now.
            loc.t("ui.settings.ui.editor_bare").to_string()
        } else {
            loc.t("ui.settings.ui.editor_single").to_string()
        };
        let title = match err {
            Some(e) => format!(
                "{} {e} {}",
                palette.glyphs().warn,
                loc.t("ui.settings.ui.esc_cancel")
            ),
            None => base_title,
        };
        // A large multiline popup (system message/greeting)
        // dims the background so it doesn't blend in; compact single-line strips —
        // don't (an in-place edit).
        if editor.multiline {
            dim_background(frame, palette);
        }
        frame.render_widget(Clear, popup);
        let opts = RenderOpts {
            rest: &paths.rest,
            ..RenderOpts::focused(&title)
        };
        editor.input.render(frame, popup, opts, palette);
        self.render_path_list(frame, paths);
    }

    /// Draws the Choice-field picker popup: the option list, the current one marked.
    pub(super) fn render_choice(&mut self, frame: &mut Frame, area: Rect, palette: &Palette) {
        let st = self.choice.as_ref().unwrap();
        // Height = the number of options + a border, but no taller than the screen;
        // width by the longest label (with margin), centered.
        let want_h = (st.options.len() as u16 + 2).min(area.height.max(3));
        let want_w = st
            .options
            .iter()
            .map(|o| o.chars().count())
            .max()
            .unwrap_or(4) as u16
            + 8;
        let popup = centered_rect_wh(want_w.max(24), want_h.max(3), area);
        dim_background(frame, palette);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = st
            .options
            .iter()
            .enumerate()
            .map(|(i, o)| {
                let mark = if i == st.selected { "› " } else { "  " };
                ListItem::new(Line::from(vec![
                    Span::styled(mark, Style::new().fg(palette.accent)),
                    Span::styled(o.clone(), Style::new().fg(palette.text)),
                ]))
            })
            .collect();
        let block = palette
            .panel(self.loc().t("ui.settings.ui.choice_title"), true)
            .border_style(palette.border_style(true));
        let list = List::new(items)
            .block(block)
            .highlight_style(Style::new().reversed());
        // The popup is sized to its options but capped at the screen, so a long
        // option set scrolls — and the position has to survive the frame.
        let (len, selected) = (st.options.len(), st.selected);
        self.choice.as_mut().unwrap().scroll.render(
            frame,
            list,
            popup,
            len,
            popup.height.saturating_sub(2) as usize, // the panel's borders
            Some(selected),
        );
    }

    /// Draws the model picker: the filter line, then the provider's models —
    /// with "type a name by hand" always the first row, so no failure of the
    /// catalogue can trap the user in a list
    /// ([docs/research/model-picker.md](../../../docs/research/model-picker.md) F1).
    pub(super) fn render_picker(&mut self, frame: &mut Frame, area: Rect, palette: &Palette) {
        let loc = self.loc();
        let popup = centered_rect(72, 50, (area.height * 3 / 4).max(8), area);
        dim_background(frame, palette);
        frame.render_widget(Clear, popup);

        let [input_area, list_area] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(popup);

        // The rows, and the note under the filter — built before the input takes
        // a mutable borrow.
        let st = self.picker.as_ref().unwrap();
        let (status, selected, shown, total) = (
            st.status.clone(),
            st.selected,
            st.results.len(),
            st.all.len(),
        );
        let list_title = if super::picker::is_voice_row(st.field) {
            "ui.settings.ui.voices_list"
        } else {
            "ui.settings.ui.models_list"
        };
        let mut rows: Vec<String> = vec![loc.t("ui.settings.models.by_hand").to_string()];
        rows.extend(
            st.results
                .iter()
                .filter_map(|&i| st.all.get(i))
                .map(|m| self.picker_label(m)),
        );
        let note = match &status {
            super::picker::PickerStatus::Fetching => {
                loc.t("ui.settings.models.fetching").to_string()
            }
            super::picker::PickerStatus::Failed(err) => match err {
                crate::shared::api::catalogue::CatalogueError::Refused(status) => {
                    loc.tf(err.message_key(), &[("status", &status.to_string())])
                }
                _ => loc.t(err.message_key()).to_string(),
            },
            super::picker::PickerStatus::Listed if total == 0 => {
                loc.t("ui.settings.models.none").to_string()
            }
            // The count is the honest answer to "is this everything?" — a filter
            // that hides 120 of 132 should say so.
            super::picker::PickerStatus::Listed => loc.tf(
                "ui.settings.models.count",
                &[("shown", &shown.to_string()), ("total", &total.to_string())],
            ),
        };

        let title = format!("{} · {}", loc.t("ui.settings.ui.models_title"), note);
        self.picker.as_mut().unwrap().input.render(
            frame,
            input_area,
            RenderOpts::focused(&title),
            palette,
        );

        let items: Vec<ListItem> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let mark = if i == selected { "› " } else { "  " };
                // The "by hand" row is the way out, not a model — it reads as a
                // command, in the accent the rest of the screen uses for those.
                let colour = if i == 0 { palette.accent } else { palette.text };
                ListItem::new(Line::from(vec![
                    Span::styled(mark, Style::new().fg(palette.accent)),
                    Span::styled(row.clone(), Style::new().fg(colour)),
                ]))
            })
            .collect();
        let block = palette
            .panel(loc.t(list_title), true)
            .border_style(palette.border_style(true));
        let list = List::new(items)
            .block(block)
            .highlight_style(Style::new().reversed());
        let len = rows.len();
        self.picker.as_mut().unwrap().scroll.render(
            frame,
            list,
            list_area,
            len,
            list_area.height.saturating_sub(2) as usize,
            Some(selected),
        );
    }

    /// Draws the search overlay: the query line + the filtered results.
    pub(super) fn render_search(&mut self, frame: &mut Frame, area: Rect, palette: &Palette) {
        let loc = self.loc();
        let popup = centered_rect(72, 50, (area.height * 3 / 4).max(8), area);
        dim_background(frame, palette);
        frame.render_widget(Clear, popup);

        let [input_area, list_area] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(popup);

        // A snapshot for the list (select/results) before mutably borrowing input.
        let (results, all_len, selected): (Vec<(String, String)>, usize, usize) = {
            let s = self.search.as_ref().unwrap();
            let rows = s
                .results
                .iter()
                .map(|&ai| {
                    let h = &s.all[ai];
                    (h.crumb.clone(), h.value.clone())
                })
                .collect();
            (rows, s.all.len(), s.selected)
        };

        let title = loc.tf(
            "ui.settings.ui.search_title",
            &[
                ("found", &results.len().to_string()),
                ("total", &all_len.to_string()),
            ],
        );
        self.search.as_mut().unwrap().input.render(
            frame,
            input_area,
            RenderOpts::focused(&title),
            palette,
        );

        // The results list: "breadcrumb   value" (the value muted). The
        // selection's marker (the monochrome mode) is a column of every row.
        let mark_w = palette.selected_mark().map_or(0, label_width);
        let inner_w = (list_area.width.saturating_sub(2) as usize).saturating_sub(mark_w);
        let items: Vec<ListItem> = if results.is_empty() {
            vec![ListItem::new(Line::styled(
                loc.t("ui.settings.ui.nothing_found"),
                palette.muted_style(),
            ))]
        } else {
            results
                .iter()
                .map(|(crumb, value)| {
                    let vw = if value.is_empty() {
                        0
                    } else {
                        (value.chars().count() + 2).min(inner_w / 2)
                    };
                    let (crumb_s, cw) = truncate_to_width(crumb, inner_w.saturating_sub(vw + 1));
                    let mut spans = vec![Span::styled(crumb_s, Style::new().fg(palette.text))];
                    if vw > 0 {
                        let (vs, _) = truncate_to_width(value, inner_w.saturating_sub(cw + 2));
                        spans.push(Span::raw("  "));
                        spans.push(Span::styled(vs, palette.muted_style()));
                    }
                    ListItem::new(Line::from(spans))
                })
                .collect()
        };
        let block = palette
            .panel(loc.t("ui.settings.ui.search_footer"), false)
            .border_style(palette.border_style(true));
        let rows = items.len();
        // Reverse video is all that says which result is selected; the choice
        // and model popups above carry a `›` of their own in every mode.
        let list = mark_selected(
            List::new(items)
                .block(block)
                .highlight_style(Style::new().reversed()),
            palette,
        );
        // The whole settings index can be in this list, so it scrolls in earnest.
        let view_h = list_area.height.saturating_sub(2) as usize; // the panel's borders
        let st = self.search.as_mut().unwrap();
        st.scroll.render(
            frame,
            list,
            list_area,
            rows,
            view_h,
            (!results.is_empty()).then_some(selected),
        );
        let offset = st.scroll.offset();

        // A scrollbar on the panel's right border, when there are more results than the visible height.
        if list_area.height > 2 {
            let bar = Rect {
                x: list_area.x,
                y: list_area.y + 1,
                width: list_area.width,
                height: list_area.height - 2,
            };
            render_scrollbar(
                frame,
                bar,
                results.len(),
                bar.height as usize,
                offset,
                true,
                palette,
            );
        }
    }

    /// The number of editable parameters in a section (for the counter in the left menu).
    ///
    /// Tied to the **currently selected mode** of each server's engine/provider
    /// (managed/external/cloud), and taken from the same index as search
    /// ([`Self::build_search_index`]) — so the sum of section counters matches the
    /// number of fields in search. Fields of all subsections (tab strips) are
    /// enumerated for their current modes; the subsection selector — a navigation
    /// tab, not a parameter — doesn't count (`collect_hits` skips it).
    ///
    /// Test-only — rendering uses [`Self::section_counts`] (one pass over the index
    /// for all sections).
    #[cfg(test)]
    pub(super) fn section_field_count(&self, s: Section) -> usize {
        let target = SECTIONS.iter().position(|&x| x == s).unwrap_or(0);
        self.build_search_index()
            .iter()
            .filter(|h| h.section_idx == target)
            .count()
    }

    /// Parameter counters for all sections in [`SECTIONS`] order, tied to the
    /// selected modes. Derived from the search index ([`Self::build_search_index`])
    /// in one pass — so the sum of section counters is identically equal to the
    /// number of fields in search (the same source of truth).
    pub(super) fn section_counts(&self) -> Vec<usize> {
        let mut counts = vec![0usize; SECTIONS.len()];
        for h in self.build_search_index() {
            if let Some(c) = counts.get_mut(h.section_idx) {
                *c += 1;
            }
        }
        counts
    }

    pub(super) fn render_menu(&mut self, frame: &mut Frame, area: Rect, counts: &[usize]) {
        let palette = self.palette();
        let loc = self.loc();
        let focused = self.focus == Focus::Menu;
        // Width for the menu row's content (minus the right border) — for right-aligning
        // the field counter.
        let inner_w = area.width.saturating_sub(1) as usize;
        // The active section is marked by a colored rail and a bold title regardless
        // of focus; keyboard selection is highlighted by List's highlight.
        let items: Vec<ListItem> = SECTIONS
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let active = i == self.section_idx;
                let bar = if active {
                    Span::styled("▌ ", Style::new().fg(palette.success))
                } else {
                    Span::styled("  ", Style::new())
                };
                let title = if active {
                    Span::styled(s.title(loc), Style::new().fg(palette.text).bold())
                } else {
                    Span::styled(s.title(loc), palette.muted_style())
                };
                // The section's field counter, right-aligned in the menu.
                let count = counts.get(i).copied().unwrap_or(0).to_string();
                let used = 2 + label_width(s.title(loc)) + count.chars().count();
                let pad = inner_w.saturating_sub(used).max(1);
                ListItem::new(Line::from(vec![
                    bar,
                    title,
                    Span::raw(" ".repeat(pad)),
                    Span::styled(count, palette.muted_style()),
                ]))
            })
            .collect();
        let block = Block::default()
            .borders(Borders::RIGHT)
            .border_style(palette.border_style(false))
            // The marker is always present — only its colour tracks the focus. It used
            // to appear and disappear, which flickered and shifted the title text.
            .title(Line::from(vec![
                Span::styled(
                    format!(" {} ", palette.glyphs().collapsed),
                    focus_marker_style(focused, &palette),
                ),
                Span::styled(
                    format!("{} ", loc.t("ui.settings.ui.sections")),
                    palette.muted_style(),
                ),
            ]));
        // Selection — a soft backdrop (as in the chat list), not inverting the whole
        // row: reverse video would swap fg↔bg per span independently, which would smear
        // the green rail `▌` over ~1.5 columns (the glyph is a left half-block), and
        // different spans would get different backgrounds (rail/title/counter each their
        // own). A uniform `keycap_bg` + a green rail on top reads cleanly.
        let hl = if focused {
            Style::new().bg(palette.keycap_bg)
        } else {
            Style::new()
        };
        let list = List::new(items).block(block).highlight_style(hl);
        // Only the right border is drawn, but the title takes the first row: the
        // sections are drawn into the rows below it (the mouse finds them there —
        // a click a row off once picked the next section).
        let (len, selected) = (SECTIONS.len(), self.section_idx);
        let view_h = area.height.saturating_sub(1) as usize;
        self.menu_scroll
            .render(frame, list, area, len, view_h, Some(selected));
    }

    /// The server-status chip for the "Model" section's active subsection (assistant →
    /// chat, impersonation → impersonation, embeddings → embeddings).
    pub(super) fn model_server_chip(&self, palette: &Palette) -> Vec<Span<'static>> {
        let loc = self.loc();
        let (status, label) = match self.model_sub {
            ModelTab::Assistant => (&self.statuses.chat, loc.t("ui.settings.chip.chat")),
            ModelTab::Impersonation => (
                &self.statuses.impersonation,
                loc.t("ui.settings.chip.impersonation"),
            ),
            ModelTab::Embeddings => (&self.statuses.embed, loc.t("ui.settings.chip.embeddings")),
            // Speech has no server/probe: clients are stateless, built per call
            // (docs/research/tts.md §8) — there's nothing for a chip to show.
            // Nor has recognition, for the same reason (ADR 0013, stage C).
            ModelTab::Tts | ModelTab::Stt => return Vec::new(),
        };
        server_status_chip(status, label, loc, palette)
    }

    /// The subsection tab strip for the current section: (tab labels, active one).
    /// `None` — a section with no subsections.
    pub(super) fn subsection_tabs(&self) -> Option<(Vec<&'static str>, usize)> {
        let loc = self.loc();
        match self.section() {
            Section::Model => Some((model_tab_labels(loc), self.model_sub as usize)),
            Section::Sampling => Some((sub_tab_labels(loc), self.sampling_sub as usize)),
            Section::Profiles => Some((sub_tab_labels(loc), self.profile_sub as usize)),
            _ => None,
        }
    }

    pub(super) fn render_fields(&mut self, frame: &mut Frame, area: Rect, defaults: &[FieldRow]) {
        let fields = self.fields();
        let focused = self.focus == Focus::Fields;
        let focused_field = focused.then(|| fields.get(self.field_idx)).flatten();
        let palette = self.palette();

        // The subsection selector (if present in the current field set) is drawn not as
        // a list row but as a tab strip above it. Its position is needed for "focus on tabs".
        let sub_pos = fields.iter().position(|f| is_subsection(f.id));
        let tabs = sub_pos.and(self.subsection_tabs());

        // Header: the section title (always) + a tab strip (if there are subsections).
        let head_h: u16 = 1 + if tabs.is_some() { 1 } else { 0 };
        let desc_h = self.desc_panel_height(&fields, area, head_h);
        let [head_area, list_area, desc_area] = Layout::vertical([
            Constraint::Length(head_h),
            Constraint::Min(1),
            Constraint::Length(desc_h),
        ])
        .areas(area);

        let on_tabs = focused && sub_pos == Some(self.field_idx);
        self.render_fields_header(frame, head_area, focused, on_tabs, tabs, &palette);

        let inner_w = list_area.width as usize;
        let (items, select, rows) =
            self.build_field_items(&fields, defaults, focused, inner_w, &palette);
        let total = items.len();
        self.fields_rows = rows;

        // Selection — a soft backdrop (as in the section menu and the chat list), not
        // inverting the whole row; the selected row's green rail is added in
        // `render_field_line`.
        let hl = if focused {
            Style::new().bg(palette.keycap_bg)
        } else {
            Style::new()
        };
        let list = List::new(items)
            .block(Block::default().borders(Borders::NONE))
            // A group header is a row the selection skips over, so without a row
            // of context the header of the group you are standing in scrolls out
            // — including at the very top of the pane, where the window would
            // then stop one row short of the beginning.
            .scroll_padding(1)
            .highlight_style(hl);
        // The pane's own list — no block, so it draws into every row of its area.
        self.fields_scroll.render(
            frame,
            list,
            list_area,
            total,
            list_area.height as usize,
            select,
        );

        // A scrollbar when there are more elements than the visible height. Drawn over
        // the settings screen's right border: `fields_area` reaches exactly to it (the
        // panel's inner area), so the `list_area.right()` column IS the border line.
        // The title/tab strip now live in a separate header (not in the list) → the bar
        // spans the full height of `list_area`. Content length — the FULL element count
        // (group headers are rows too).
        if list_area.height > 0 {
            let bar = Rect {
                width: list_area.width + 1,
                ..list_area
            };
            render_scrollbar(
                frame,
                bar,
                total,
                list_area.height as usize,
                self.fields_scroll.offset(),
                true, // the settings screen's border is drawn in the focus color
                &palette,
            );
        }

        self.render_desc_panel(frame, desc_area, desc_h, focused_field, &palette);
    }

    /// The bottom description panel's height for this field set (`0` — no fields).
    fn desc_panel_height(&self, fields: &[FieldRow], area: Rect, head_h: u16) -> u16 {
        // The bottom panel (value+description) is always reserved when there are
        // fields, and its height is the longest hint of EVERY field set the screen
        // can show — not just this section's. A hint clipped mid-sentence is
        // unreadable; a per-field height would shift the list on every step; and a
        // per-section height (the previous rule) resized the panel on every Tab —
        // measuring the whole catalog makes the height one constant for the
        // terminal size and locale, so switching sections doesn't jerk the layout.
        // The ceiling keeps the list from being squeezed out by a wall of text (an
        // MCP tool's description is arbitrary server text).
        if fields.is_empty() {
            0
        } else {
            // The cap subtracts the tallest header (HEAD_MAX_ROWS), not this
            // section's real one: a section-dependent cap would give tabbed and
            // untabbed sections different heights in a small terminal — the very
            // jump the catalog-wide measure exists to remove.
            let cap = HINT_MAX_ROWS.min((area.height as usize).saturating_sub(HEAD_MAX_ROWS) / 3);
            let rows = self.max_hint_rows(area.width as usize, cap) as u16;
            // +1 for the top border; never take the last row away from the list.
            (rows + 1).min(area.height.saturating_sub(head_h + 1))
        }
    }

    /// The hint panel's content rows at this width: the longest hint across all
    /// sections and subsections, within the shared floor/cap ([`hint_panel_rows`]).
    fn max_hint_rows(&self, width: usize, cap: usize) -> usize {
        let mut all: Vec<FieldRow> = Vec::new();
        self.visit_field_sets(&mut |_, _, _, _, mut fields| all.append(&mut fields));
        hint_panel_rows(&all, width, cap, self.loc())
    }

    /// Draws the field pane's header: the section title with its focus marker, the
    /// "Model" section's server-status chip, and the subsection tab strip.
    fn render_fields_header(
        &mut self,
        frame: &mut Frame,
        head_area: Rect,
        focused: bool,
        on_tabs: bool,
        tabs: Option<(Vec<&'static str>, usize)>,
        palette: &Palette,
    ) {
        let loc = self.loc();
        let mut title_spans = vec![
            // The counterpart of the section menu's `▸`: same rule, opposite pane.
            Span::styled(
                format!(" {} ", palette.glyphs().title_marker),
                focus_marker_style(focused, palette),
            ),
            Span::styled(
                format!("{} ", self.section().title(loc)),
                Style::new().fg(palette.text).bold(),
            ),
        ];
        // The "Model/server" section: the active subsection's server-status chip on the
        // right — edit the engine and see the effect (connecting → ready) without leaving to chat.
        if self.section() == Section::Model {
            let chip = self.model_server_chip(palette);
            let used_left: usize = title_spans.iter().map(|s| span_width(s)).sum();
            let used_right: usize = chip.iter().map(|s| span_width(s)).sum();
            let head_w = head_area.width as usize;
            // The room right of the title, the row's last column kept free.
            let room = head_w.saturating_sub(used_left + 1);
            if used_right < room {
                title_spans.push(Span::raw(" ".repeat(room - used_right)));
                title_spans.extend(chip);
            } else {
                // Cut, not dropped: the longest chip is a refused launch's reason —
                // a port another program holds, a model file that is not there —
                // and this is the one place an embedder's reason is shown.
                title_spans.extend(crate::widgets::status_bar::cut_chip(chip, room));
            }
        }
        let mut head_lines = vec![Line::from(title_spans)];
        self.sub_tabs.clear();
        if let Some((labels, active)) = tabs {
            let strip = tab_strip_line(&labels, active, on_tabs, palette);
            // The strip's spans: a lead space, then each tab with a separator
            // between two — tab `t` is span `2t + 1`.
            let n = labels.len();
            self.sub_tabs
                .record(head_area.x, head_area.y + 1, &strip, |i| {
                    (i % 2 == 1 && i / 2 < n).then_some(i / 2)
                });
            head_lines.push(strip);
        }
        frame.render_widget(Paragraph::new(head_lines), head_area);
    }

    /// Builds the field list's rows (group headers included) and the selected row's
    /// position among them, for highlight/scroll.
    fn build_field_items(
        &self,
        fields: &[FieldRow],
        default_fields: &[FieldRow],
        focused: bool,
        inner_w: usize,
        palette: &Palette,
    ) -> (Vec<ListItem<'static>>, Option<usize>, Vec<Option<usize>>) {
        let loc = self.loc();
        // A single value column across the WHOLE section (`section_label_col`): values
        // and inline hints of all groups line up on one vertical (a per-group column
        // "sawtoothed" — each group had its own stop). An overlong label raises the
        // column no further than `LABEL_CAP` and is clipped there, so a dynamic label
        // (an MCP tool id) cannot bend the vertical. This is also where we count the
        // group's toggles (on/total) for the header counter.
        let label_col = section_label_col(fields);
        let group_toggles = group_toggle_counts(fields);

        // Build the elements: a group header is inserted at the transition to a new
        // non-empty group; `select` — the selected field's position among the elements
        // (headers included) for highlight/scroll. We skip the subsection selector
        // (it's a tab strip): while the cursor is on it, the list has no highlight.
        let mut items: Vec<ListItem> = Vec::with_capacity(fields.len() + 8);
        let mut select: Option<usize> = None;
        // The field each row shows (`None` — a header), for the mouse.
        let mut rows: Vec<Option<usize>> = Vec::with_capacity(fields.len() + 8);
        let mut prev_group: Option<&str> = None;
        for (i, f) in fields.iter().enumerate() {
            if is_subsection(f.id) {
                continue;
            }
            if !f.group.is_empty() && prev_group != Some(f.group) {
                // The "on/total" counter — only for groups with ≥2 toggles (there it's
                // informative; for a single toggle it would duplicate the visible [x]).
                let count = group_toggles
                    .get(f.group)
                    .copied()
                    .filter(|&(_, total)| total >= 2);
                items.push(ListItem::new(header_line(f.group, count, inner_w, palette)));
                rows.push(None);
            }
            prev_group = Some(f.group);
            if focused && i == self.field_idx {
                select = Some(items.len());
            }
            // User data (profiles and impersonation personas) has no "default value"
            // to deviate from — comparing it against a default config would mark, say,
            // a chosen impersonation persona as "modified" simply because the default
            // config has no personas at all.
            let modified = !is_profile_field(f.id)
                && default_fields
                    .iter()
                    .find(|d| d.id == f.id)
                    .map(|d| value_text(&d.kind, loc) != value_text(&f.kind, loc))
                    .unwrap_or(false);
            // Width for the value: minus the marker(2)+label+indent and the right margin.
            // The label never runs past the column — a longer one is clipped there
            // (`render_field_line`) — so every row's value gets the same width.
            let value_w = inner_w.saturating_sub(label_col + 4);
            items.push(ListItem::new(render_field_line(
                f,
                label_col,
                value_w,
                modified,
                focused && i == self.field_idx,
                palette,
            )));
            rows.push(Some(i));
        }
        (items, select, rows)
    }

    /// The bottom panel: the full value of the selected text field (whole paths,
    /// truncated with "…" in the list) + a description hint.
    fn render_desc_panel(
        &self,
        frame: &mut Frame,
        desc_area: Rect,
        desc_h: u16,
        focused_field: Option<&FieldRow>,
        palette: &Palette,
    ) {
        if desc_h <= 1 {
            return;
        }
        let content_h = desc_h as usize - 1;
        let w = desc_area.width as usize;
        // The hint has first claim on the panel — the height was reserved for it.
        let mut hint: Vec<Line<'static>> = Vec::new();
        if let Some(f) = focused_field {
            if let Some(text) = f.description.as_deref() {
                hint.extend(wrap_text(text, palette.muted_style(), w));
            }
            // An expanded explanation for a flagged row, when the row has one
            // (a globally-disabled tool) — so the honest gate is
            // understandable, not just "⊘". Driven by the note rather than by
            // `warn`: that flag is raised for several unrelated reasons.
            if let Some(note) = f.warn_note.as_deref() {
                hint.extend(wrap_text(note, Style::new().fg(palette.warning), w));
            }
        }
        // The cap can still cut a hint (arbitrary MCP text, a tiny terminal):
        // end the last visible line with "…" instead of stopping mid-sentence.
        if hint.len() > content_h {
            hint.truncate(content_h);
            ellipsize_last(&mut hint, w);
        }
        let mut lines: Vec<Line<'static>> = Vec::new();
        if let Some(f) = focused_field
            && let FieldKind::Text(v) = &f.kind
        {
            let shown = v.trim();
            // Show the full value only for "long" fields (paths, URLs, the
            // system message) — in the list they're truncated with "…". Short
            // values (numbers, host) are already fully visible in the list, no need to duplicate.
            let long = crate::shared::wrap::display_width(&shown.chars().collect::<Vec<_>>()) > 32;
            if !shown.is_empty() && shown != "—" && long {
                // The preview fills what the hint leaves and never grows the
                // panel — the value is also in the list row above, the hint is
                // only here. A value that doesn't fit ends with a visible "…".
                lines = value_preview(
                    shown,
                    content_h.saturating_sub(hint.len()),
                    w,
                    Style::new().fg(palette.text),
                );
            }
        }
        lines.extend(hint);
        // Pre-wrapped above (`Wrap` can't be measured before layout), so every
        // line already fits — no re-wrap here.
        let para = Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(palette.border_style(false)),
        );
        frame.render_widget(para, desc_area);
    }
}

/// Counts each group's toggles as `(on, total)` — for the "N/M" counter in the
/// group header.
fn group_toggle_counts(fields: &[FieldRow]) -> HashMap<&'static str, (usize, usize)> {
    let mut group_toggles: HashMap<&'static str, (usize, usize)> = HashMap::new();
    for f in fields {
        if is_subsection(f.id) {
            continue;
        }
        if let FieldKind::Toggle(on) = f.kind {
            let e = group_toggles.entry(f.group).or_insert((0, 0));
            e.1 += 1;
            if on {
                e.0 += 1;
            }
        }
    }
    group_toggles
}
