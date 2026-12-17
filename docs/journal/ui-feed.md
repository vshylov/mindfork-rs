# Journal — UI: feed, rendering and the terminal

The message feed and everything drawn into it: the markdown renderer, syntax highlighting, Mermaid, tool cards, the status bar, themes and compatibility mode, plus the terminal-level fights (wide glyphs, redraw, synchronized output).

**Reference documents for this area:** architecture.md §10, spec.md §11.3–§11.4

Entries are verbatim and in chronological order, moved here from the CLAUDE.md
journal (see [docs/history/documentation-refactor.md](../history/documentation-refactor.md)). They record what was done,
why, what was measured and what was rejected — the reasoning behind the code, not
its current shape. For the current shape read the reference documents named above;
for the traps that recur across areas read [lessons.md](../lessons.md).

## Entries (65)

- Post-M9: mouse-wheel feed scrolling (done)
- Post-M9: own markdown renderer (tables + LaTeX + theme) (done)
- Post-M9: repaint-on-change (cursor-blink fix) (done)
- Post-M9: inline tool blocks in the feed + call-text wrapping (done)
- Post-M9: a token counter in the status bar during generation (done)
- Post-M9: TUI redesign (palette, role rails, pills, "keycaps") (done)
- Post-M9: status bar — pill top-left, hotkey grid right (done)
- Post-M9: role-rail color independent of line style (done)
- Post-M9: dim background under popups (done)
- Post-M9: configurable conversation-copy composition (`F5`) (done)
- Post-M9: scrolling with VS16 emoji without flicker (done)
- Post-M9: compact status chips for all servers in the status bar (done)
- Post-M9: scrollbars (feed, input, settings, help, chat list) (done)
- Post-M9: compatibility mode for old terminals (done)
- Post-M9: improved tool-call view (code highlighting, console, compact header) (done)
- Post-M9: markdown-render refinements (LaTeX + writer + feed cache) (done)
- Post-M9: synchronized output (DEC 2026) — fixing the "jumping cursor" (done)
- Post-M9: horizontal row separators for Markdown tables (done)
- Post-M9: rendering Mermaid diagrams in the feed (done)
- Post-M9: Mermaid — source until the closing fence (fix for streaming flicker) (done)
- Post-M9: emoji popup — a "hanging" selection ghost after closing (done)
- Post-M9: ratatui-core/crossterm update 0.1.1 → 0.1.2 (done)
- Post-M9: a full redraw on screen switch and in the input box with VS16 (done)
- Post-M9: in-feed text search (`Ctrl+F`) (done)
- Post-M9: raw HTML blocks render their text (and S3(c) measured, then rejected) (done)
- Post-M9: an unhighlighted code block is drawn as a rectangle (done)
- Post-M9: Zig code blocks are highlighted (done)
- Post-M9: vendored syntax grammars for 19 languages (done)
- Post-M9: collapsible tool calls, and the collapse state per chat (done)
- Post-M9: navigable `chat://` references in the feed (done)
- Post-M9: `Esc` retraces a followed `chat://` reference (done)
- Post-M9: the model's name on the assistant's header (done)
- Post-M9: the indexing banner fits its row, the collapsed pill wraps whole (done)
- Post-M9: a tool card lists its arguments in the tool's own order (done)
- Post-M9: a tool call's card opens when the call starts (done)
- Post-M9: `Theme::Auto` follows the terminal, over OSC 11 (done)
- Post-M9: a busy status line stops stacking the hotkeys into a column (done)
- Post-M9: the status bar's hints never leave the corner — shed, don't wrap (done)
- Post-M9: mid-turn the `Esc` hint says "cancel" (done)
- Post-M9: the bar's hint grid becomes everyone's (done)
- Post-M9: the confirmation popup shows the code it is asking about (done)
- Post-M9: the spinner leaves the terminal a quiet gap (done)
- Post-M9: colour modes — the full mode (done)
- Post-M9: the full colour mode, measured in a console — and a probe to measure with (done)
- Post-M9: colour modes — the monochrome mode, and `NO_COLOR` (done)
- Post-M9: colour modes — themes of the user's own (done)
- Post-M9: a window too small for the frame says so (done)
- Post-M9: the chat sheds its chrome one piece at a time (done)
- Post-M9: the colour modes on a real Mac (done)
- Post-M9: Terminal.app before macOS 26 gets its 256 colours (done)
- Post-M9: the background of an unhighlighted code block is a setting (done)
- Post-M9: the token counter moves to the feed's bottom border, its notes become settings (done)
- Post-M9: the hero screenshot shows the token counter in its place (done)
- Post-M9: notifications for someone not looking — companion stage 3, C5 (a) (done)
- Post-M9: Windows Terminal shows OSC 777 only from Preview 1.26, opt-in — a correction (done)
- Post-M9: inside tmux a notification needs `allow-passthrough all` — WezTerm, Ghostty and tmux measured (done)
- Post-M9: kitty, foot, rxvt-unicode and a Wayland session — the rest of the terminals measured (done)
- Post-M9: one block folded by a click on its pill, kept in the chat (done)
- Post-M9: the status bar's height is the bar at rest's — a chip that comes and goes costs a hint (done)
- Post-M9: a reply written in this session folds too (done)
- Post-M9: a message's number at the right end of its row (done)
- Post-M9: where the feed stands after an activation — a variant switch, a reference, the way back (done)
- Post-M9: what arrives in the open chat by itself touches nothing of the person's (done)
- Post-M9: a rewrap keeps the line on the view's first row, and a search hit lands on its match (done)
- Post-M9: a chat's file read in the feed, and saved to disk (done)

### Post-M9: mouse-wheel feed scrolling (done)
- **The mouse wheel scrolls the feed** on par with `PageUp/PageDown`. `ratatui::init()`
  doesn't enable mouse capture, so crossterm wasn't delivering wheel events — that's the
  crux of the fix. `runtime.rs` handles `Event::Mouse`, `ChatScreen::handle_mouse` maps
  `ScrollUp/ScrollDown` → `MessageFeed::scroll_up/scroll_down` (`WHEEL_SCROLL=3`
  lines); a no-op when an overlay/popup/help is open.
- **Mouse capture is a toggle, `Ctrl+W`** (**off** by default). Reason: the wheel and
  native text selection share the same terminal mouse-reporting mechanism —
  "wheel only, leave selection alone" can't be split out technically. Off → native
  mouse selection works; on → the wheel scrolls the feed, selection stays
  available with `Shift` held (Windows Terminal and most terminals support that).
  The toggle: `ChatIntent::SetMouseCapture(bool)` → `runtime::dispatch` sends
  `Enable/DisableMouseCapture` (a purely terminal side effect; the screen doesn't know
  about the terminal, per FSD). Capture is **always** released on exit and in the
  panic hook (the terminal doesn't stay in mouse mode after a panic). `Ctrl+M` is
  unusable for the toggle — the terminal reports it as `Enter`; `Ctrl+W` was chosen
  instead (W=wheel), layout-independent (`shared/keys`).
- The current mode is shown in the **status bar** (`mouse: scroll/select (Ctrl+W)`);
  added to the help overlay (`F1`/`?`). In "scroll" mode **the word "scroll"**
  is highlighted with the `accent` color (like markdown headings in the feed) —
  `Palette::hint_highlight_value` colors the value after the colon (the label with `:`
  stays dim; split by `:`, not by space — correct for
  multi-word values under localization); in "select" mode the whole description is
  dim.

### Post-M9: own markdown renderer (tables + LaTeX + theme) (done)
- **`shared/markdown.rs` was rewritten** from `tui-markdown` to an own walker over
  `pulldown-cmark` 0.13 events → [ADR 0003](../../docs/decisions/0003-own-markdown-renderer.md).
  Reason: `tui-markdown` didn't support tables and math and ignored the theme.
  Signature: `render(input, width, palette) -> Text<'static>` (`message_feed`
  passes the panel width and palette). The `tui-markdown` dependency is removed;
  direct `pulldown-cmark`, `syntect`, `ansi-to-tui` are added.
- **Theme**: colors (headings/links/list markers) come from `Palette` (previously the
  feed ignored dark/light). Code-block highlighting — `syntect` + `ansi-to-tui`,
  **the syntect theme is built from `Palette`** (`build_code_theme`): scopes → roles
  (keyword→accent, string→success, number→warning, function→user, type→assistant),
  text/comments — gray based on background lightness (the `Palette.dark` flag: Auto/Dark→dark,
  Light→light); named ANSI colors are converted to RGB (Campbell). Themes are cached by
  palette (`Box::leak` — there are only so many palettes, `HighlightLines<'static>`). It used
  to be hardcoded to `base16-ocean.dark`, disconnected from the theme (closes an ADR 0003
  gap).
- **Delimiter-scoped LaTeX** (modeled on the .NET `LaTeXConverter`): `normalize_delimiters`
  converts `\(…\)`→`$…$`, `\[…\]`→`$$…$$` (skipping code spans/blocks), a parser with
  `ENABLE_MATH` yields `InlineMath`/`DisplayMath`, and only their content goes through
  `latex_to_unicode` — the parser strips the dollar signs (no "$→$"), no false positives
  in prose/code. **Behavior change:** "bare" commands outside `$…$` (`\alpha`, `x^2`)
  are no longer converted. The converter is extended: `\frac{a}{b}`→`a/b`, `\sqrt{x}`→
  `√(x)`, `\pmod{n}`→`(mod n)`, text/font wrappers and accents
  (`\text/\mathrm/\mathbb/\vec/\hat/\overline/…`) → their content, operator-name
  functions (`\log/\sin/\cos/\lim/\max/\gcd/…`) → the word without `\` (the main
  gap fixed — `\log` in "O(n \log n)"), size modifiers for delimiters
  (`\left/\right/\big/\Big/…`) are stripped, spacing commands, `\{ \}` protection, dropping
  grouping braces, dozens of symbols.
- **Tables** (`ENABLE_TABLES`): cells accumulate in `TableBuilder`; on close —
  a box-drawing layout fit to the panel width. Column widths are "water-fill"
  (`fit_columns`): narrow ones keep their natural width, the rest split the remainder
  evenly with a readable minimum floor (`MIN_COL`/`MAX_MIN`). Cell content is word-wrapped
  (reuses `shared::wrap`), row height = the max rows among
  cells, alignment from markup, header in bold. If the minimums don't fit —
  natural width + horizontal clipping with "…". A table is guaranteed to be ≤ the width
  → a second wrap pass in `message_feed` is safe. Horizontal scroll instead of clipping — future work.

### Post-M9: repaint-on-change (cursor-blink fix) (done)
- **The `app/runtime.rs` loop only paints on change** (a `dirty` flag), not every tick.
  Previously `terminal.draw` was called unconditionally every iteration (~20/s,
  `TICK=50ms` period): whenever the input box was focused, every frame called
  `frame.set_cursor_position`, and `ratatui` after `draw` always sends "show +
  move cursor" even with an empty buffer diff. Windows Terminal resets the cursor's
  blink phase on every move → the cursor blinked more often and unevenly (CPU stayed
  ~0% since the diff was empty). Now `dirty` is raised on: an applied orchestrator
  event, a terminal event (input/mouse/**resize** — previously hidden by the
  unconditional repaint, now handled explicitly), a dictionary reload,
  a spellcheck-highlight recompute. There are no timer-driven animations in rendering, so
  idle ticks don't need to repaint.
- **The debounced spellcheck recheck was moved into the loop.** `maybe_recheck_spelling`
  (`screens/chat.rs`) — a deferred, timer-based action (300ms debounce): previously it
  was only invoked by `render`, and `render` ran every tick. With repaint-on-change,
  once the last keypress's events are gone → highlighting never appeared (visible
  only if dictionaries exist). Fix: the loop body still runs every tick anyway
  (the `poll` timeout), so it's the loop that calls `maybe_recheck_spelling` (now `pub`,
  returns `bool` — whether it recomputed), raising `dirty` **only** when the highlighting
  actually changed. So the loop, not render ticks, ensures the debounce wakeup, and there
  are no extra frames (with cursor repositioning) while idle.

### Post-M9: inline tool blocks in the feed + call-text wrapping (done)
- **Tool blocks are drawn at the call site, not in a "header"** (`widgets/message_feed.rs`):
  `FeedToolCall` got a `text_offset` field (a byte offset into `FeedMessage::
  text` — how much of the reply text had been generated BEFORE the call). `build_lines`
  for the assistant (`push_assistant_body`) splits the text by calls' `text_offset` into
  markdown fragments and inserts the tool block between them: `text-before-the-call → 🔧 block →
  text-after`. Previously `push_tools` ran BEFORE the body — all calls hung above the reply.
- **Call arguments and results are wrapped, not truncated**: `truncate`/
  `.take(6)` removed; `push_tool` via a new `push_wrapped` (gutter prefixes `  🔧 `/`  │ `,
  wrapping to visual width via `shared::wrap`, continuation alignment) lays out long
  `arguments`/`result` across several rows in full. The feed already does a second
  `wrap::wrap_line` pass, but lines are already ≤ the width → a no-op.
- **Agentic-loop round stitching** (`FeedMessage::from_messages`): on chat reload,
  consecutive round assistant messages (with the in-between tool
  messages in history dropped) merge into one "Assistant:" block with inline calls;
  each round's `text_offset` is shifted by the accumulated length.
  `screens/chat.rs::push_tool_call` sets `text_offset = last.text.len()`;
  `activate_chat` builds the feed via `from_messages`.
- **The live stream matches a reload byte-for-byte**: round texts in live mode used
  to be concatenated with no separator, while `from_messages` inserts `\n\n`
  (thoughts — `\n`). Flags `pending_text_sep`/`pending_thoughts_sep` on `ChatScreen`
  are set when a tool is called and consumed by the very first text/thoughts chunk of
  the next round, inserting the same separator (if the accumulated text is non-empty).
  Reset in `begin_generation`. Covered by a test
  `live_stream_with_tool_matches_reload` (live == `from_messages`).

### Post-M9: a token counter in the status bar during generation (done)
- **A combined counter** (`tokens: 1290`): the whole conversation's (prompt) tokens
  **plus** the current/last reply's tokens, as one number. Visible **right at
  the start** (`~1234`, reply still 0), not "counting up from 1"; during
  generation the number grows live (bright, accent), afterward — dim (the turn's
  final result) until the next generation.
- **The conversation is an `~` estimate, then an exact number**. The server only
  sends the exact `prompt_tokens` at the end of a turn (with `usage`), so until
  then a client-side **estimate** is shown
  (`shared/tokens.rs::estimate_prompt`, a "UTF-8 bytes / 4" heuristic: Latin
  ≈4 chars/token, Cyrillic ≈2 — close to Gemma/Qwen BPE) marked with a `~`.
  `start_generation` emits the estimate right after `GenerationStarted`
  (`TokenUsage{completion:0, context:Some(est), context_exact:false}`); when
  `usage` arrives it's replaced with the exact `prompt_tokens` (`context_exact:true`, the
  `~` is removed).
- **The reply has two sources**: (1) a live approximation from the count of streamed
  deltas (`Text`/`Thoughts`) — with llama-server one delta ≈ one token, works with any
  server; (2) the exact `completion_tokens` from `usage`. The request asks for usage via
  a new `stream_options.include_usage=true` field (`wire.rs`, only while streaming);
  `ChatCompletionChunk.usage` → `Usage{prompt_tokens,completion_tokens}` → the client
  emits `ChatChunk::Usage(TokenUsage)` (a new enum variant) **before** parsing
  `choices` (a usage chunk has empty `choices`) and before `Finished`.
- **Flow**: `stream_round` (`orchestrator/generation.rs`) sends
  `AppEvent::TokenUsage{generation_id, completion, context:None, ..}` on every delta with
  an accumulated count `base_tokens + streamed` (doesn't touch the conversation —
  `context:None` keeps the estimate); on `ChatChunk::Usage` — the exact `completion`+`context`.
  The reply counter **accumulates across agentic-loop rounds** (`total_tokens` +=
  `RoundOutput.tokens`, where `tokens` = usage if present, otherwise the delta count).
  `runtime.rs` → `ChatScreen::set_token_usage` (gated by `generation_id`; the context is
  updated only when `Some`); fields `gen_tokens`/`gen_context`/`gen_context_exact` are
  reset in `begin_generation`. `status_bar::render` draws `tokens: [~]<conversation+reply>`
  as a single number (`~` while the conversation figure is an estimate); hidden when
  `tokens==0 && context==None`.
- An external/strict OpenAI server will either support `stream_options` (exact count)
  or ignore it (leaving the conversation estimate and the live reply approximation) —
  graceful degradation.

### Post-M9: TUI redesign (palette, role rails, pills, "keycaps") (done)
- **Goal**: dramatically refresh the interface per a finished mockup
  (`docs/redesign/TUI Redesign.dc.html`). Style: calm **rounded** borders,
  colored message **role rails**, status "pills", a quiet hotkey line with
  "keycap"-styled labels. Translating the mockup into ratatui — not pixel-perfect, but
  per its own "RATATUI IMPLEMENTATION" note (Block + rounded borders, `▌` rails,
  `Style::fg`, reversed keycap spans — all in 256 colors).
- **`shared/theme.rs` — the palette extended** with structural roles on top of the previous
  ones (`user/assistant/tool/success/warning/error/accent`): `*_soft` (light variants
  of role headers), `text`, `muted`, `border`/`border_focus`, `keycap_fg`/
  `keycap_bg`. Exact shades of the **dark** theme — taken from the mockup (oklch → sRGB, computed
  during development). **Auto** (default) — named ANSI (adapts to the
  terminal) + neutral grays for structure; **Light** — darkened. Helpers:
  `panel(title, focused)` (a rounded `Block` with a title), `keycap(label)`,
  `hint(key, desc)`, `pill(label, color)`, `border_style(focused)`, `muted_style`.
  (Unused `warning_style`/`error_style` removed.) The palette is still `Hash`
  (the syntect-theme cache key in `markdown.rs`).
- **`widgets/message_feed.rs`**: every message gets a **colored gutter rail**
  `▌` by role (content is built at width `width − 2`, wrapped, the rail is prepended
  to each visual row → `prepend_rail`); role headers in caps with an icon
  (`✦ ASSISTANT` / `❯ YOU`, `role_header`); "thoughts" collapse into a **pill**
  (`▸ thoughts · N para. · [Ctrl+T]`); a tool card — `⚒  name(args)` (two spaces
  after the emoji — it's 2 columns wide) + the result on the `└` gutter. Feed title: on the left
  `◆ <chat>`, on the right meta `model · Nk ctx` (`ChatScreen::model_meta` from the settings
  snapshot).
- **`widgets/input_box.rs`**: a rounded border + a focus color, a `❯` prompt
  column on the left (width `PROMPT_W`; the inner input area is shifted right, the test helper
  `render_at` accounts for this).
- **`widgets/status_bar.rs`**: server status shown as a **pill** (`● server: …` colored by
  status), separators `│`, hotkeys via `keycap`+`hint`. Substrings `ready`/
  `generating`/`tokens:`/`mouse:` kept (tests).
- **`screens/settings.rs`**: the main panel and hints — via `panel`/`keycap`;
  the section menu with a rail on the active section; field values colored by type
  (`render_field_line` takes the palette: a toggle — green/muted, a choice —
  blue, a dash — border color).
- **`widgets/chat_list.rs`**: a fullscreen rounded panel "▤ Chats" (+count on the
  right); **a search line inside a border** with a "`/` key" on the right; list rows — a dot
  (green for the active one), title and count, **right-aligned**
  (truncation with `…`, `truncate_to_width`), selection — a soft backdrop + a green rail on
  the selected row; a **hotkey status line at the bottom** laid out as a **neat grid**
  (`status_lines`: max columns to fit the width, columns line up vertically;
  `Del` — a red "key"). **Rename (F2)** — a separate input field with a
  **real cursor** (`render_rename` + `set_cursor_position`, horizontal
  scroll; `Mode::Rename` holds a `buffer: Vec<char>` + `cursor`, supports
  `←/→`/`Home`/`End`/`Backspace`/`Delete`/mid-string insert), the search line is hidden while
  editing. `profile_list.rs`/`impersonation_preview.rs`, the help and
  spellcheck overlays — also on rounded panels.
- **Width-2 emoji glyphs** (`⚒`/`⚙`/`⌨`) `unicode-width` counts as 1 → the following
  space got overwritten; after them we add **two** spaces (otherwise they merge with the text).
- The default theme stayed **Auto** (the redesign's structure is visible everywhere; the mockup's exact
  shades — the **dark** theme in settings). Unit tests updated to match the new
  look (finding tool blocks by name, rail-aware empty lines, `↑/↓` navigation accounting for the
  prompt column). Gate green.

### Post-M9: status bar — pill top-left, hotkey grid right (done)
- **Symptom**: on wrap, hotkeys went into a separate grid **under** the status line, and
  "`Ctrl+W  mouse: selection`" landed right under "`● server: ready`" — the two left
  columns merged and visually competed.
- **Fix** (`widgets/status_bar.rs`, `lines`/`grid_layout`/`right_grid`): the status
  pill (server + generation + token counter) stays on the left on the **top** line,
  and hotkeys are laid out as a **neat grid, right-aligned**, and **share
  the top line** with the pill. When everything fits — one line: pill on the left, hotkeys
  on the right (with a visible gap between them). When it doesn't fit — hotkeys wrap DOWN
  as a grid **whose columns line up vertically** (as in the chat list window), and the
  partial (wrapped) row is right-aligned — its keys land **exactly under
  the columns of the row above** (e.g. `Ctrl+C exit` exactly under `Ctrl+P settings`, padded
  out to the column width), so the left/middle part of the window is empty and doesn't draw attention.
- **Layout** (`grid_layout`): cells are filled row-by-row, left-to-right/top-to-
  bottom, but the incomplete bottom row takes the **rightmost** columns (`empty_lead`
  empty columns at the start); column widths — the max over the cells actually placed in
  that column (including the wrapped one), the total block width + leading indent =
  the full width → the block hugs the right. **Choosing the number of columns**: the max number of
  columns (→ the fewest rows) at which the pill can share the top line with the
  block (`state_w + GAP + block_width(cols) ≤ width`). A narrow fallback (even one column doesn't fit next to
  the pill): the pill on its own top line, the grid right-aligned below it.
  `height()`/`render()` and their call sites in `screens/chat.rs` unchanged (same signature).
  The old inline path and the left-side grid (`palette.hotkey_grid`) in the status bar are no longer
  used (the palette's grid helper remains for the chat-list overlay). Tests: a single
  line with edges flush; wrapping with the pill on the top line and `Ctrl+C` exactly under the
  `Ctrl+P` column (rendered in `TestBackend`, comparing positions in characters).

### Post-M9: role-rail color independent of line style (done)
- **Symptom**: a message's vertical role rail (`▌`) on the left looked a different
  color (dimmed) next to divider lines `───` and horizontal table
  borders.
- **Cause**: `markdown` sets `.add_modifier(Modifier::DIM)` on these lines at the
  **line level** (`line.style`, see `shared/markdown.rs` `rule`/`border_line`), and
  `message_feed::prepend_rail` copied `line.style` onto the whole output line, including
  the rail span. The rail span only overrode `fg` (not modifiers), so the
  line-level `DIM` leaked onto it too.
- **Fix** (`widgets/message_feed.rs::prepend_rail`): the line-level style is now
  **folded into the content spans** (`line.style.patch(span.style)`), while `out.style`
  is reset to the default. Content looks identical to before (same resulting
  span styles), but the rail is now its own span with its single `fg` and
  no longer inherits any line-level modifiers (a general fix — not only for
  the current `DIM`). Regression test `rail_is_not_dimmed_next_to_table_borders`.

### Post-M9: dim background under popups (done)
- **Symptom**: popups over the screen only cleared their own area (`Clear`), and the background
  behind them stayed at full brightness and visually blended with the popup, hurting
  readability.
- **Fix**: a helper `shared/ui.rs::dim_background(frame)` applies `Modifier::DIM`
  to **all** cells of the screen buffer; called **before** `Clear`+rendering the popup.
  `Clear` then resets the popup's cells to the default (undimmed) style — so
  only the background gets dimmed, while the popup itself stays bright. The `DIM` effect is
  terminal-dependent (Windows Terminal supports it). Lives in `shared` (FSD: `screens → shared`) so it can
  be reused across screens.
- **Where applied**: the help overlay (`F1`/`?`) and the spellcheck-suggestion popup (`Ctrl+G`)
  in `screens/chat.rs`; the large multi-line editor for a profile's system message/greeting
  in `screens/settings.rs` (only `editor.multiline` — compact single-line
  field-edit strips are edited in place and don't dim the background). Fullscreen
  overlays (profile picker, chat list, settings) don't dim the background — they already
  occupy the whole screen.

### Post-M9: configurable conversation-copy composition (`F5`) (done)
- **Copying a chat's conversation to the clipboard (`F5`) became configurable**: a new
  section `AppConfig.copy: CopySettings` (`copy_thoughts`/`copy_tool_calls`/`copy_tool_results`,
  `#[serde(default)]` → old `settings.json` without migration; all flags off
  **by default** — the previous "message text only" behavior). By choice,
  "thoughts" (CoT, before the text), tool-call parameters (name + arguments)
  and their results are added to the assistant block.
- **`features/chat_export.rs::format_conversation` takes `&CopySettings`**:
  the optional blocks are drawn from `Message.tool_calls` (name/`arguments`/`result`) —
  separate tool messages are still skipped (avoiding duplication). Tool block:
  a `[Tool: name]` header (printed when either of the two flags is on) +
  `Arguments: {json}` / `Result: …`. "Thoughts" — a `[Thoughts]` block. An assistant
  message with no text but with tool calls is included if the corresponding option
  is enabled (otherwise skipped, as before). Pure logic — the orchestrator
  (`chats.rs::handle_copy_chat`) passes `&self.config.copy`.
- **UI**: three toggles in the "Interface" section of settings (`FieldId::ICopyThoughts`/
  `ICopyToolCalls`/`ICopyToolResults`) with description tooltips (`field_description`).
- **Tests**: chat_export (by default text only; "thoughts" before the text; parameters/
  results under a shared header; a message made only of tool calls); config (defaults
  off). **631 tests green**, clippy/fmt clean.

### Post-M9: scrolling with VS16 emoji without flicker (done)
- **A full feed redraw when scrolling with "drifting" VS16 emoji (`🕸️`/`🗂️`)
  no longer flickers.** Previously `app/runtime.rs` called `terminal.clear()`, which sends
  a screen-clear escape `ESC[2J` — the screen blanks for a moment (flicker). The point of the redraw is to
  wipe "hanging" artifacts: conhost/Command Prompt draw a VS16 cluster wider
  than ratatui's model, content drifts, and the per-cell diff doesn't reach the drifted character.
  Every cell needs to be explicitly rewritten, including spaces in empty spots.
- **A dead end (important)**: "lightening" `clear()` down to a plain back-buffer reset
  (`swap_buffers`) is NOT ALLOWED — then the diff compares "empty → frame" and **skips
  space cells** (they equal the empty back buffer): empty spots don't get
  redrawn, the old content/artifact stays visible (visually, a "mush" of
  overlaid text). The diff only emits cells that DIFFER.
- **Fix**: make the back buffer differ from **any** real cell. We fill
  the current buffer with a sentinel character `"\0"` (`current_buffer_mut().content`; such
  a character never occurs in real content) and move it into the back buffer via
  `swap_buffers()` — **without** flushing to the screen (flush isn't called). Then the next `draw`
  diffs "`\0` → the real frame": every cell differs (spaces too) → ratatui
  rewrites the whole screen cell-by-cell, **without** `ESC[2J` (no flicker) and with spaces in
  empty spots. The internal swap inside `draw` restores the invariant "back buffer =
  screen"; the `"\0"` itself never reaches the screen. The trigger is unchanged (`take_feed_scrolled`:
  VS16 is present and a scroll happened). The intra-line drift caused by a wide emoji is inherent to the
  terminal (the same as with the old `clear()`), not a regression. Real conhost behavior
  isn't caught by unit tests (TestBackend) — verified on a live terminal.

### Post-M9: compact status chips for all servers in the status bar (done)
- **The status bar showed one server** (chat) as a single pill `● server: ready`,
  whereas there are now several servers: chat, **embeddings**, **impersonation**. Now —
  a cluster of compact **chips** (glyph + label), one per active server.
- **Data model**: a new snapshot `ServerStatuses { chat, embed, impersonation }`
  (`shared/server.rs`); the event `AppEvent::ServerStatus` now carries it instead of a single
  `ServerStatus`. The orchestrator emits the snapshot on **any** status change:
  the chat background probe (`status_rx`), the impersonation probe (`imp_status_rx` — previously its
  status never reached the UI at all), and settings changes (`apply_chat/embed/impersonation_
  settings` via the `emit_server_status` helper). `EngineManager` got
  `embed_status` + a `statuses()` method; `apply_chat` no longer returns a status
  (it's read via `statuses()`).
- **The embeddings status wasn't tracked before** (`apply_embed` is lazy, no probe):
  `EmbedSetup` got a `status` field — `Ready` for a real embedder,
  `NotConfigured` for `UnavailableEmbedder`. There's no embeddings probe → the chip is binary
  (configured/hidden); a real probe is groundwork.
- **Render** (`widgets/status_bar.rs`): a glyph encodes the status — `●` ready (success),
  `◐` connecting (warning), `✕` no connection (error) / not configured (warning). **Chat
  is always shown** and, on disconnect, carries the reason (`✕ chat: no connection: <why>`) — it
  blocks generation; **embeddings/impersonation** — chips `emb`/`imp` shown **only
  when configured** (`NotConfigured`, including impersonation in `shared` mode → the chip hidden),
  without the reason text (compact). Glyphs are 1 column wide (no emoji) — the layout of the
  status line/hotkey grid doesn't "shift". The `Palette::pill` helper was removed (its role now
  belongs to the local `chat_chip`/`secondary_chip`/`chip` with different glyphs).
- **Tests**: chips are visible only for configured servers (impersonation in `shared` mode/
  embeddings off → hidden); glyph color follows status; earlier layout/token/
  mouse tests were ported to `ServerStatuses` (the grid-wrap width was tuned for the shorter
  chip). **671 tests green**, clippy/fmt clean.

### Post-M9: scrollbars (feed, input, settings, help, chat list) (done)
- **Shared helper `shared/ui.rs::render_scrollbar`**: a vertical scrollbar
  (ratatui `Scrollbar`) in the right-hand column of the given area; **a no-op
  when the content fits** (`total ≤ viewport`) — it stays quiet on short
  content. Drawn **over the panel's right border line**
  (`area.inner(Margin::new(0, 1))` — corners intact), doesn't take width away
  from the content → line wrap/scroll math is unchanged. The track uses the
  border color (the `focused` parameter says which color the border under the
  bar was drawn in: normal/focused), the thumb `█` uses the `text` color
  (readable on both). **A ratatui subtlety**: `ScrollbarState::content_length`
  is the number of **scroll positions** (`total − viewport + 1`), not rows;
  with `content_length = total` the thumb wouldn't reach the bottom at full
  scroll (see the comment in the helper).
- **Chat feed** (`widgets/message_feed.rs`): the bar sits on the right border
  when content overflows, position — `self.scroll` (clamping unchanged).
- **Input box** (`widgets/input_box.rs`, multiline mode): the bar appears when
  `vrows > visible_rows` (the field has hit its height cap and is scrolling);
  single-line mode is unaffected (it scrolls horizontally there).
- **Settings screen** (`screens/settings.rs::render_fields`): the bar sits over
  the screen's right border (column `list_area.right()` — the border line:
  `fields_area` reaches right up to the inner panel), below the section title
  line; position — the actual `ListState::offset()` after the list is
  rendered.
- **Help popup** (`F1`/`?`, `screens/chat.rs`): the key list now **scrolls** on
  a short terminal — `↑↓`/`PgUp`/`PgDn` scroll it (`ChatScreen.help_scroll`,
  clamped in `render_help` — the popup's height is only known there); any
  other key closes it (as before). `List` was replaced with a `Paragraph`
  using `scroll`; the bar sits on the popup's right border; a caption at the
  bottom when content overflows — "↑↓ scroll · Esc — close".
- **Chat list** (`widgets/chat_list.rs`): the bar sits over the right border of
  the "▤ Chats" panel on the list rows (the search line and hotkey grid are
  unaffected); position — the list's offset after rendering.
- **Tests**: the helper (the bar only appears on overflow; the thumb sits at
  the top initially and at the bottom on a full scroll; a zero-size area is a
  no-op); one test per feed/input/settings/chat list (the "█" thumb in the
  border column appears only on overflow); help (arrows scroll and don't
  close, reopening resets the scroll, an "overscroll" is clamped on render,
  the thumb appears on a short terminal). **744 tests green**, clippy/fmt
  clean.

### Post-M9: compatibility mode for old terminals (done)
- **Toggle `interface.terminal_compat`** (settings "Interface" section,
  `FieldId::ICompat`, **off** by default; `#[serde(default)]` → old
  `settings.json` files without migration): older emulators (Windows 10
  conhost, etc.) render emoji and rare Unicode characters as "tofu" boxes and
  ignore `DIM` — the mode switches the UI over to a safe glyph set. See
  spec §11.6.
- **`GlyphSet`** (`shared/theme.rs`): all decorative UI glyphs are gathered
  into one struct with two statics — `UNICODE_GLYPHS` (the previous redesign
  look) and `COMPAT_GLYPHS`. **The compat set targets WGL4** (Windows fonts'
  base repertoire: Consolas/Lucida Console) plus ASCII: `✦→*`, `❯→>` (role
  headers, the input prompt), `⚒→#` (the tool card; the prefix/continuation
  count-width matches in both sets), `▸/▾→►/▼` (the "thoughts" pill,
  "Sections"), `◆→♦` (titles), `▤→≡` (chat list), `⚙/⌨→#` (settings/help
  panels), `✓/✗/⚠→√/×/!` (operation statuses, `F3` goals), `◐/✕→○/×` (server
  chips; **the ready glyph `●` is not replaced** — it's already in WGL4),
  `⟳→»` (generation), `✻→*` (background task), `⌕/▏→?/│` (the search bar),
  `➕→+` (the spellcheck popup), the Braille spinner → ASCII `|/-\` (the RAG
  banner, impersonation), rounded borders (`BorderType::Rounded`, arc segments
  `╭╮╰╯`) → straight ones. WGL4-safe glyphs (`▌` rails, `│`/`└` gutters,
  markdown table box-drawing, the `█` scrollbar, `…`, arrows, `‹›`, `·`, `☺`)
  are deliberately left alone. Emoji in message **content** (and the `Ctrl+B`
  popup) aren't replaced — that's data, not chrome.
- **Wired through the palette** (minimal ripple): `Palette` gained a
  `compat: bool` field (+ builder `with_compat`, method `glyphs() ->
  &'static GlyphSet`) — the palette is already threaded through every render
  function, like the `dark` flag. `panel()` picks the border type from the
  set. Widgets/screens read glyphs from `palette.glyphs()`; spinner
  duplication (consts in `chat.rs`/`impersonation_preview.rs`) is gone —
  frames now live in `GlyphSet.spinner`. Rebuilding the palette with the flag
  — `ChatScreen::set_settings`, `SettingsScreen::palette()` (a helper),
  `runtime::apply_event` (for an open chat list/`F3`) — applied on the fly
  from the `Settings` event.
- **`dim_background(frame, palette)`** (`shared/ui.rs`): conhost doesn't
  support SGR `DIM`, so in compat mode the background under popups is dimmed
  **by color** — the fg of every cell → `palette.muted` + `BOLD` removed (in
  a 16-color mapping it would give a "bright" variant and undo the dimming);
  the normal mode keeps the previous `DIM`.
- **Tests**: theme (sets switch via the flag; the compat set has no glyphs
  needing replacement, the spinner is ASCII; tool-prefix count-widths match,
  the input prompt is 2 columns); ui (compat dimming colors the fg instead of
  DIM); message_feed (compat feed without emoji: `* ASSISTANT`/`> YOU`/
  `# note_save`/`► thoughts`); status_bar (compat chips `○/×`, `» generating`,
  `* reflection`, `●` stays); settings (the toggle in the "Interface" section,
  saving + the working-copy palette, the field description); config (default
  off, roundtrip). **751 tests green** (+7), clippy/fmt clean.
- **Groundwork**: auto-detecting an old terminal on first launch (a heuristic
  over `WT_SESSION`/`TERM_PROGRAM` on Windows) — currently manual toggling
  only.

### Post-M9: improved tool-call view (code highlighting, console, compact header) (done)
- **Tool cards in the feed used to show raw JSON**: the header `⚒ name({"code":"...\n..."})`
  (multi-line Python code collapsed into a JSON string with `\n` escapes), the result —
  as flat `muted` text. Now arguments/results render meaningfully, with
  code highlighting and colored console output for `python_exec`.
- **A clean presenter** `features/tools/present.rs` (no ratatui, testable):
  `present(name, arguments, result) → ToolPresentation` with a `header_suffix` + `ToolBlock`
  blocks (`Code{lang,text}`/`Console{stdout,stderr,exit}`/`Markdown`/`Plain`).
  Knowledge about tools lives in the tools layer; the `message_feed` widget stays generic and
  just renders the blocks. `arguments` is parsed from a JSON string; on failure — graceful
  degradation to the previous inline view. Rules: `python_exec` → code as a `python`
  block + a console; `fs_write`/`fs_read` → content highlighted by the extension of
  `path`; a large text field (multiline/>100 chars) → a separate block, short scalars → the header
  (`name(value)` / `name(k=v, …)`, truncated to 100 chars); prose tools
  (`web_search`/`fetch_url`/`rag_search`/`note_recall`) → a markdown result. Tool
  names are string literals (a stable wire protocol).
- **A new helper `shared::markdown::highlight_code(code, lang, palette)`** — syntect
  highlighting of a code block **without the enclosing ` ``` `** and without wrapping, using the
  same theme-consistent palette (`build_code_theme`) as fenced blocks; an unrecognized
  language (`resolve_syntax` missed) → lines colored `text` (not reversed — more readable
  for non-strictly-code arguments); a trailing empty line is stripped.
- **Card rendering** (`message_feed::push_tool`/`push_block`/`push_console`/
  `push_gutter_lines`): `Code` — via `highlight_code` on a `│ ` gutter; `Console` —
  stdout colored `text`, **stderr — `error`**, the exit code — `warning`, sections on
  `└ `/`│ `; `Markdown` — via `markdown::render`; `Plain` — as before. The `│`/`└`
  gutters are WGL4-safe (compatibility mode); highlighting degrades to plain
  text. `parse_console` parses `python::format_output`'s output by label
  lines (`stdout:`/`stderr:`/`exit code:`), tolerant of empty lines inside
  sections; a non-our-format output ("(empty output, success)", launch errors) → `Plain`.
- **Fix for the rail indent after a card**: when a tool call is the last element of a
  message (the result = the end of a turn, typical for `python_exec`), the following
  indent used to get only the **railless** inter-message separator, and the colored `▌`
  rail was cut off at the result; for tools followed by more assistant text, the
  indent was railed. Now every card is followed by a railed empty line
  (`ensure_blank_line` after `push_tool`); `build_lines` no longer adds the railless
  separator if the body already ends with an empty line (avoiding a double gap).
  The indent after a card is now the same everywhere (as the last element / followed
  by text / between two calls).
- **Invariants**: FSD (`widgets → features → shared`), `FeedToolCall` unchanged,
  live streaming and reload go through the same presenter. **Tests**: the presenter (17 —
  python/fs/generic/console/truncation/invalid JSON), `highlight_code` (no fences +
  RGB; fallback with no language), card rendering (RGB code highlighting, stderr colored as
  error), the rail indent (`tool_last_in_message_keeps_railed_trailing_blank`). **827 tests
  green** (+19), 26 `#[ignore]`, clippy/fmt clean. Docs: spec §11.3–11.4,
  architecture.md §8.

### Post-M9: markdown-render refinements (LaTeX + writer + feed cache) (done)
- Six focused stages per the plan
  [docs/history/markdown-refinements.md](../../docs/history/markdown-refinements.md) (branch
  `feat/markdown-refinements`, one commit per stage): event-walker defects, gaps in the
  unicode approximation of LaTeX on real LLM output, false positives of the
  math extension, and no render cache in the feed. Only `shared/markdown/`
  (writer/latex/code/mod) + `widgets/message_feed.rs`; the external surface
  (`render`/`render_with`/`highlight_code`) unchanged. See [ADR 0003](../../docs/decisions/0003-own-markdown-renderer.md),
  spec §11.4.
- **Stage 1 — writer defects** (`writer.rs`): `$$…$$` no longer double-skips before a
  formula (the first line is placed into the already-open empty paragraph line via
  `push_span`); DisplayMath inside a table cell stays **inside the cell** (lines joined with "; "),
  no longer leaks above the table; an autolink `<url>`/email doesn't duplicate the URL (`LinkType` —
  the link is no longer remembered); a syntect/ansi highlighting error → a flat line, not
  lost content (a shared `highlight_line_or_plain`); `<br>` → a line break (inside a
  cell — a space); a code block's info string (` ```rust,no_run `) resolves the syntax by the first
  token; `---` stretches to the panel width; images print alt text + the URL (a separate
  `image` field).
- **Stage 2 — degrading unknowns gracefully + symbol tables** (`latex.rs`): unrecognized
  brace commands **keep their braces** (`LBRACE`/`RBRACE` sentinels) — `\binom{n}{k}`
  stays readable, `\boxed{x}` stays as-is instead of collapsing into `\binomnk`; fraction
  variants `\dfrac`/`\tfrac`/`\cfrac` → aliases of `\frac`; `\binom{n}{k}→C(n, k)`; `\sqrt[3]{x}→∛(x)`,
  `\sqrt[n]{x}→ⁿ√(x)`; `\left.`/`\right.` — swallow the "invisible" delimiter dot;
  `\overset`/`\underset`/`\stackrel` → the base (second) argument; +text wrappers
  (`texttt`/`emph`/`mbox`/`overbrace`/…); ~50 new symbols (⟨⟩ ⌊⌋ ≅ ⊢ ∖ ↪ variant-
  Greek letters ⋃ †), `\backslash→\`; `normalize_delimiters` — `~~~` fences and an
  unclosed short `` ` `` (per CommonMark it's literal — formulas are normalized
  afterward; an unclosed `` ``` `` — verbatim to the end); a recursion-depth ceiling
  (stack protection).
- **Stage 3 — letter subscripts/superscripts, `\mathbb`, a bracket fallback** (`latex.rs`):
  letter super-/subscripts (`x_i→xᵢ`, `a_n→aₙ`, `x^T→xᵀ`, `\sum_{i=1}^{n}→∑ᵢ₌₁ⁿ` — the
  full available set of Unicode modifiers); an unmappable group keeps its
  grouping (`x^{q+}→x^(q+)`, previously lost the braces); `\mathbb{R}→ℝ`, `\mathcal{L}→ℒ`,
  `\mathfrak{C}→ℭ` (BMP only — supplementary-plane isn't used, terminals render it unevenly).
- **Stage 4 — environments and formula mode** (`latex.rs` + `writer.rs`) — the most
  valuable one for quality (`\begin{aligned}…\end{aligned}` — the main source of "mush"):
  `MathMode` (Inline/Display) + two wrappers `latex_to_unicode`/`_display` (DisplayMath calls
  display); `strip_environments` drops `\begin{…}`/`\end{…}` (+ array/tabular colspecs),
  `\\` → a line break (Display) / "; " (Inline), `&` (alignment) is removed,
  `\label{…}`/`\hline`/`\notag`/… is removed, `\&` → a literal `&`; real source
  line breaks (without `\\`) don't break the formula; `collapse_spaces` (dropping `&`/`\hline`
  doesn't leave double spaces); inline output has no `\n` (a ratatui span). **Behavior
  change**: `\\` is now a line separator, not a literal `\`.
- **Stage 5 — a price heuristic** (`writer.rs`): `$5-$10`/`$5/$7` (pulldown returns
  `InlineMath("5-"/"5/")`) are no longer swallowed by the math extension — content made
  only of digits/signs and ending in a separator (`-`/`–`/`/`) is printed as the literal
  `$…$`; legitimate `$3.14$`/`$2+2$`/`$x^2$`/`$n$` are unaffected.
- **Stage 6 — a feed render cache** (`message_feed.rs`) — the biggest systemic CPU win,
  orthogonal to the renderer: `build_lines` is called on every dirty frame
  (streaming — up to ~20/s, every scroll step) and used to re-run markdown+syntect over
  **the whole** history. A `CachedBlock{fingerprint,lines}` cache keyed by message position; the
  `CacheKey{width,palette,show_thoughts}` key (a change → resets the whole cache);
  the fingerprint (an std hash of all `FeedMessage` fields) is compared per block —
  a streaming/changed one is recomputed, the rest come from the cache; truncating the history
  (`Ctrl+E`/regen) drops the tail; `build_message_block` — a pure function computing one
  message's contribution (the rail + a trailing separator). Golden equivalence between a
  warm cache and a fresh render, checked by tests.
- Three existing tests were deliberately changed (plan §9): `\\` semantics
  (`escaped_backslash_and_brace`), `x^{ab}→xᵃᵇ`, `\mathbb{R}→ℝ`. **888 unit tests
  green** (+~35), 33 `#[ignore]`, clippy `-D warnings`/fmt clean. No live run
  needed (a pure render module with no engine; the feed is an interactive TUI, covered
  by golden tests).

### Post-M9: synchronized output (DEC 2026) — fixing the "jumping cursor" (done)
- **Symptom**: while a response was streaming, the cursor would jump between the input
  box and the token counter in the status bar; while RAG indexing ran in the
  background — between the input box and the banner spinner (at the frame rate,
  ~20/s). Dirty repaint (the earlier cursor-blink fix) doesn't cure this: during
  streaming/animation frames legitimately come often.
- **Cause** (traced through ratatui 0.30.1 / crossterm 0.29 source): the terminal's
  hardware cursor = the write position. ratatui writes the frame diff with the cursor
  **visible** (`apply_buffer_with_cursor`: first `flush()`es the diff, only then
  `show_cursor` +
  `set_cursor_position`), and for `CrosstermBackend` both cursor methods are
  `execute!` (an immediate flush), i.e. the tail of the frame **by construction**
  goes to the terminal as separate writes; a large diff is also chopped up by stdout's
  small buffer (`LineWriter`, ~1 KiB). Windows Terminal renders asynchronously (ConPTY) and
  would show an intermediate state: the cursor at the last cell written by the
  diff. The diff is written top-to-bottom by row, and the status bar is at the bottom of the screen →
  during generation the "last cell" is the token counter; in an RAG animation frame
  only the spinner changes. The observation matches the mechanics exactly.
- **Fix** (`app/runtime/mod.rs::run_loop`): every frame is now wrapped in
  synchronized output — `execute!(BeginSynchronizedUpdate)` (CSI `?2026h`)
  before `terminal.draw`, `execute!(EndSynchronizedUpdate)` (CSI `?2026l`) after.
  The terminal buffers everything in between and applies the frame **atomically** —
  intermediate states (the cursor on the counter/spinner) are physically never shown. A draw
  error is now propagated **after** the mode is lifted (the match arms no longer carry
  `?` — a shared `drawn?` after the ESU), so the terminal doesn't stay in buffering mode;
  `?2026l` is also emitted in the panic hook and on exit (a panic inside `draw` can
  happen between h/l — otherwise the frame would remain frozen until the terminal's timeout;
  DECRST of an unset mode is a
  no-op). Bonus: the full-feed repaint during VS16 scrolling (the `\0` sentinel) also
  became atomic on terminals that support this.
- **Compatibility**: Windows Terminal ≥ 1.18 (2023), kitty/alacritty/wezterm/foot/
  iTerm2/Ghostty/konsole/tmux 3.4+ — support it; conhost (compat mode)
  ignores the unknown private mode — graceful degradation (the jump remains, as
  before, no worse). On Windows the commands are declared ANSI-safe, crossterm's winapi
  fallback — a no-op. **Residual behavior**: ratatui unconditionally sends `show`+`MoveTo` every
  frame, and WT resets the blink phase on every move → during active streaming the
  cursor in the input box looks "solid" (doesn't blink). This is the previous
  behavior minus the jumps; unfixable without bypassing ratatui's draw cycle.
- **No tests, deliberately**: BSU/ESU go straight to real stdout, bypassing
  `TestBackend`; the effect itself is terminal-emulator behavior. Verification — a live run on WT
  (a long streaming response + `/rag add` of a large folder) and a look at conhost
  ("no worse than before"). **935 unit tests green** (count unchanged), 33
  `#[ignore]`, clippy `-D warnings`/fmt clean. Docs: spec §4.4.1, architecture §4.

### Post-M9: horizontal row separators for Markdown tables (done)
- **Tables in the feed gained optional horizontal separators between the
  body rows** (`├───┼───┤`, a "grid" look — easier to track a row across a
  wide table). Setting `interface.table_row_separators`
  (a container `#[serde(default)]` → old `settings.json`s need no migration),
  **off by default** (a compact look — a separator only below the
  header); enabling it gives a "grid" look. A toggle "Table row separators" —
  in the "Appearance" group of the "Interface" section (`FieldId::ITableSeparators`,
  with a description hint; in `field_spec` — a plain Toggle).
- **Wired via `markdown::RenderOpts`** (a precedent — `RenderOpts` on
  `InputBox`): the renderer gained a behavior-flag struct
  `{ soft_break_as_newline, table_row_separators }` — `render_with(input, width,
  palette, opts)` takes it instead of the previous positional soft-break
  bool; a 3-arg `render` facade (default flags) remains for the module's tests
  (`#[allow(dead_code)]` with a comment — the feed's production paths pass the flags
  explicitly). `Writer` carries the flag as a field (like `soft_break_as_newline`);
  `render_table` gained a `row_separators` parameter and inserts a
  `border_line(Mid)` **between** body rows (still `└─┴─┘` at the
  bottom after the last one; clipping a narrow table also clips the separators, the "≤ panel
  width" invariant holds).
- **The feed**: a field `MessageFeed.table_row_separators` (default `false` — mirroring
  the config default) + a setter `set_table_row_separators`; the flag joined the render
  **cache key** (`CacheKey`) — toggling the setting resets the cache and
  redraws the tables. Wired through all three markdown paths of the feed: assistant
  response fragments, user messages (alongside `soft_break_as_newline`),
  markdown blocks inside tool cards. `ChatScreen::set_settings` passes the setting from
  the snapshot (like the palette/confirm flag) — applies on the fly, no restart needed.
- **Tests**: table (a single `├…┤` under the header by default; with the flag —
  separators between rows and not after the last one; a single-row table
  looks the same as without the flag; the width invariant with the flag at 24–80 columns, including clipping);
  message_feed (the setting works + a value change invalidates the cache); settings
  (the toggle is in the "Interface" section, toggling it saves the config, a description
  is present); config (default on, round-trip with it off). Docs: spec §11.4.
  **947 unit tests green** (+6), 33 `#[ignore]`, clippy `-D warnings`/fmt
  clean.

### Post-M9: rendering Mermaid diagrams in the feed (done)
- **` ```mermaid `-blocks in the feed render as text graphics** (crate
  `mermaid-text` ≥ 0.56.1; two net-new dependencies — `mermaid-text` + `ascii-dag`)
  instead of printing the source. Getting to the feature was a three-step move: a **probe**
  (2026-07-14, verdict NO-GO on 0.56.0 — a panic on Cyrillic sequence diagrams + silent corruption of
  flowchart labels, byte offsets treated as character ones;
  [docs/research/mermaid-ascii-rendering.md](../../docs/research/mermaid-ascii-rendering.md)) →
  **an upstream fix, ours** (a bug report
  [leboiko/markdown-reader#29](https://github.com/leboiko/markdown-reader/issues/29) +
  a ready-made [PR #30](https://github.com/leboiko/markdown-reader/pull/30) with three fixes and
  regression tests; the maintainer did a full audit off our "broader note", closed
  3 more spots of the same class, and shipped 0.56.1) → **a re-probe** (0 panics on
  a 31-case corpus, the corruption gone) → implementation per the validated plan §4.
- **Key rule — a hard fallback instead of clipping** (clipping with "…" is fine for tables, a
  cut-off diagram is unreadable): only the whitelist renders
  (**flowchart/sequence** per `detect`; pie/gantt/class/state are ugly as text) and only
  what fits the panel width entirely (**our post-check**: the crate's `max_width` is a soft
  hint, sequence diagrams ignore it; the feed's "line ≤ width" invariant is hard, otherwise
  a second wrap pass would break the panel borders). Any failure (garbage/a truncated stream/a type outside the
  whitelist/overflow) → the source, as a code block, **byte-for-byte identical to the disabled-
  toggle render** (the golden test `mermaid_fallback_matches_disabled_render` compares
  whole `Line`s, styles included). Worst case = the previous behavior.
- **Implementation** (modeled on `TableBuilder`): `Writer.mermaid: Option<(info, src)>`
  — `start_codeblock`, when the flag is on and `lang=="mermaid"`, buffers the block (the fence
  isn't printed), `text()` accumulates the source verbatim (resilient to it being split across
  events), `end_codeblock` decides: `mermaid::render_mermaid_block` (a new submodule
  `shared/markdown/mermaid.rs`) or `emit_fenced_source` (the fallback, matching the old
  unhighlighted look: reverse video + DIM fences with the full info string ` ```mermaid title=x `).
  The compat palette (`palette.compat`) → `render_ascii_with_width` (ASCII glyphs, for conhost).
  Streaming: an unfinished block doesn't parse → the source; once finished, the feed's cache
  recomputes the message and swaps in the diagram. **We deliberately don't catch upstream
  panics** (`catch_unwind`): the app's panic hook restores the terminal on any
  panic, including a caught one — "catch and continue" would leave the TUI broken;
  we rely on the 0.56.1 audit + the narrow whitelist (recorded in the module doc).
- **Wiring**: `RenderOpts.render_mermaid` (Default=false — tests/tool cards see no
  behavior change); the feed threads through **the whole `RenderOpts`** instead of the bare
  `table_row_separators: bool` via `build_message_block`/`push_body`/
  `push_assistant_body`/`push_markdown_fragment`/`push_tool`/`push_block` (a future
  flag won't touch signatures again; `soft_break_as_newline` gets added to `push_body` for
  the user just as before). `MessageFeed.render_mermaid` + `set_render_mermaid` +
  a field in `CacheKey` (toggling the setting invalidates the cache); `ChatScreen::set_settings`
  threads it from the snapshot. The config `interface.render_mermaid` (`#[serde(default)]`
  on the container → old `settings.json` files without migration), **on by default** —
  the fallback makes enabling it safe. A "Mermaid diagrams" toggle in the "Appearance"
  group of the "Interface" section (`FieldId::IMermaid`, described in both locale
  bundles — the i18n gates covered it automatically).
- **Tests**: the mermaid module (a sequence/Cyrillic flowchart with no corruption; fallbacks —
  a narrow width/outside the whitelist/garbage/a truncated stream; ASCII in the compat palette; the width budget at
  60/90/120); writer (a diagram instead of the source + a 4-scenario golden fallback +
  the flag off + Cyrillic); the feed (the toggle + cache invalidation); settings
  (the toggle persists the config + the description); config (default-on). **1090 unit tests
  green** (+13), 48 `#[ignore]`, clippy `-D warnings`/fmt clean; the new crates' licenses
  (MIT; MIT OR Apache-2.0) are in the `deny.toml` allowlist. **No live engine run
  required** (a pure render module without the engine/memory — a precedent from
  markdown-refinements); the crate's behavior on real LLM diagrams was verified by
  the probe (a 31-case corpus, including 17 real ones from architecture.md).
- **Groundwork**: extending the whitelist (state/class/er — once their text render becomes
  readable). `max_width` as a hard budget — **closed**: our upstream feature request #32
  was implemented in 0.57.0 (`RenderOptions::max_width_strict` → `Error::TooWide`);
  we upgraded to 0.57.0 but did NOT adopt the strict mode — our post-check via
  `display_width` is more precise (accounts for CJK/emoji, matches the wrap in `message_feed`),
  and `render_with_width` already tightens the gaps to the width.

### Post-M9: Mermaid — source until the closing fence (fix for streaming flicker) (done)
- **Symptom**: during a streamed response a ```mermaid block "flickered" — as
  chunks arrived, the feed alternately rendered a stub as a diagram and reverted
  to the source. **Cause**: CommonMark (pulldown-cmark) stretches an unclosed
  fence to the end of the document, so from the parser's events an in-progress
  streamed block is indistinguishable from a complete one, and a syntactically
  valid stub (`flowchart LR\n A --> B` with no tail) successfully rendered as a
  partial diagram. The claim in spec §11.4 that "an incomplete block doesn't
  parse → source" relied on the stub failing to parse — but it often does
  parse. Branch `fix/mermaid-stream-fallback`.
- **Fix** (`shared/markdown/`): fence closure is checked **against the
  source**. `render_with` switched to `Parser::into_offset_iter()`;
  `Writer::run(src, iter)` calls a new `fenced_block_is_closed(src, range)`
  before every `Start(CodeBlock)` (only when mermaid rendering is enabled) — a
  `Start(Tag)` range covers the whole element: a block followed by more text
  in the document is closed by construction; for a block running to EOF, the
  range's last line must be a closing fence (the same fence character
  `` ` ``/`~`, no shorter than the opener; blockquote prefix/indent trimmed).
  The result is a `Writer.codeblock_closed` field; the mermaid branch of
  `start_codeblock` buffers the block only when the fence is closed, otherwise
  — the regular source path (byte-for-byte identical to the toggle-off render,
  the prior golden invariant). The check is deliberately simple: a false
  "closed" on an edge case would only trigger an attempted render with the
  standard fallback.
- **No plumbing through the screen/events is needed**: the feed's cache already
  recomputes a streaming message by fingerprint — once the closing fence
  arrives, the block is recomputed and the source is swapped for the diagram;
  exactly **one "source → diagram" transition per block** (closure is a
  property of the block, not of the end of the message: a closed diagram
  renders even while the message's tail is still streaming). Bonus: a block
  whose model forgot the closing fence forever stays source (consistent with
  the hard-fallback philosophy).
- **Tests**: writer (`mermaid_unclosed_fence_streams_as_source` — golden: 6
  truncation shapes, including a valid stub, a tilde fence, and "closer shorter
  than the opener", byte-for-byte equal to the disabled render;
  `mermaid_closed_fence_renders_even_while_tail_streams`); feed
  (`streamed_mermaid_stays_source_until_fence_closes` — simulating streaming
  across two chunks through the cache). **1128 unit tests green** (+3), 50
  `#[ignore]`, clippy `-D warnings`/fmt clean. No live run needed (a pure
  render module without an engine — precedent mermaid-render/
  markdown-refinements); behavior covered by golden tests. Docs: spec §11.4,
  CHANGELOG (Fixed).

### Post-M9: emoji popup — a "hanging" selection ghost after closing (done)
- **Symptom** (branch `fix/emoji-picker-residue`): after closing the emoji
  popup (`Ctrl+B`), a ~1-column-wide colored rectangle (background
  `keycap_bg`) lingered at the previously selected cell, surviving
  subsequent redraws.
- **Cause found empirically** (a probe against real `Buffer::diff` in
  ratatui 0.30.1, not a guess): a wide emoji occupies **two** cells — its
  own (the glyph) and a **trailing** one that ratatui resets to the default
  (`" "`, the default style). When the popup closes, the frame "popup →
  empty" produces updates for cells `x` (the glyph) and `x+2` (the space to
  the right), but **not for `x+1`**: in both buffers it's the default
  space, so the diff considers it unchanged and doesn't send it to the
  terminal. conhost/Command Prompt itself doesn't clear a wide glyph's
  second half when the first half is overwritten → a piece of it stays on
  screen. It's visible only where the cell had a **background** — hence
  exactly the selected grid cell "glowed", not the whole popup.
- **Fix** — reused a mechanism already present in the project for a
  flicker-free full redraw (the buffer sentinel `"\0"` + `swap_buffers`,
  set up for "drifting" VS16 emoji when scrolling the feed): a probe
  confirmed that with the sentinel, diff emits **every** cell, including
  the trailing one. `ChatScreen` gained a flag `full_redraw` +
  `request_full_redraw()`; `handle_emoji_key` requests a redraw for **any**
  action in the popup — not just closing, but also shifting the selection
  via arrows too (the highlight likewise drifts off the previous cell,
  leaving the same artifact). Opening the popup requires no redraw (the
  glyph goes nowhere).
- **Generalizing the flag without losing the original source**: the
  `app/runtime` loop switched from `take_feed_scrolled()` to
  `take_full_redraw()`, which unconditionally pulls in **both** sources
  (not via `||` — `take_feed_scrolled` must reset the feed widget's
  internal state regardless of the second request); the previous VS16 path
  is additionally pinned by an assertion in an existing test.
- **Tests**: screen behavior (`emoji_picker_actions_request_full_redraw` —
  closing via `Enter`/`Esc` and shifting the selection request a redraw,
  the flag is consumed exactly once, opening — no request;
  **mutation-tested**: removing `request_full_redraw()` fails the test) +
  **a root-cause canary**
  (`wide_glyph_trailing_cell_is_not_repainted_by_plain_diff` in
  `widgets/emoji_picker`): pins that a plain diff skips the trailing cell
  while the sentinel repaints it; the test failing would mean upstream
  fixed this on its own and the workaround could be reconsidered. **1169
  unit tests green** (+2), 53 `#[ignore]`, clippy `-D warnings`/fmt clean.
  No live engine run **needed** (a pure UI fix, no engine/memory involved);
  visual verification on conhost is left to the user.
- **A related case closed at the user's request: the spellcheck suggestion
  popup (`Ctrl+G`).** First **verified by a probe**, rather than "just in
  case": the hypothesis was that there was no defect since `List` applies
  highlighting via `buf.set_style(row_area, …)` **after** rendering the
  content — seemingly covering the trailing cell too. The probe showed the
  opposite: the glyph `➕` = `mod=ITALIC | REVERSED`, while its **trailing
  cell** is `mod=NONE`, and it isn't repainted on close. So the class is
  the same as with emoji (the highlight doesn't reach the trailing cell),
  and a fix was needed. Added `request_full_redraw()` to
  `handle_suggest_key` — **more precise than for emoji**: only when an
  action actually changes something (`Esc`/`Enter`/`↑`/`↓`), other keys
  (`_ => return`) don't request a redraw. Test
  `suggest_popup_actions_request_full_redraw` (shifting the selection /
  both closing paths request it, a no-op key doesn't; **mutation-tested**).
  `➕` isn't VS16 (U+2795), so the row shift seen with `❤️` doesn't occur
  here.
- **A second iteration, based on a user report (same branch): VS16
  clusters removed from the popup list.** A full redraw uncovered an
  adjacent defect: after moving the selection through the grid, `🔥` would
  disappear and the frame "broke" in two spots (rows 3 and 4 — exactly
  where `✌️` and `❤️` sat). **Mechanics** (confirmed by a probe against
  real `Buffer::diff` + reading the backend, not by guesswork): for a VS16
  cluster, `ratatui` **deliberately** emits the glyph's trailing cell (a
  workaround for terminals that don't clear the second half), and
  `CrosstermBackend::draw` tracks `last_pos` **by cell number, without
  accounting for glyph width** (`x == p.x + 1` → no `MoveTo`) — the
  trailing cell prints one column to the right, and the rest of the row
  drifts: the following wide emoji gets its right half overwritten
  (conhost blanks the whole glyph → `🔥` disappeared), and the frame gets
  pushed outward. Without the sentinel the trailing cell wasn't emitted at
  all (the glyph didn't change: space → space), which is why the defect
  only surfaced after the first iteration. **Fix at the source**:
  `✌️`→`🤞`, `❤️`→`💖` (supplementary-plane characters, honest 2 columns, no
  trailing cells produced); the rest of the set untouched. Widths were
  checked programmatically (`unicode-width` 0.2 counts a VS16 cluster as 2
  — the grid model was consistent, the bug is specifically in terminal
  output).
- **Two gates for the invariant** (both **mutation-tested** by
  reintroducing `❤️` into the list): `emoji_list_is_width2_without_vs16` —
  a direct one (width 2, no U+FE0F, a message suggesting a replacement) and
  `sentinel_repaint_never_writes_into_second_half_of_wide_glyph` —
  behavioral and terminal-agnostic: during a full redraw, no diff update
  targets the second half of a wide glyph. **1174 unit tests green** (+7
  over `main`), 53 `#[ignore]`.
- **Third iteration: the same defect found and fixed in the feed — at the
  sentinel level.** Checking a deferred risk (at the user's request): the
  feed's long-standing scrolling path uses the same technique and is
  triggered **specifically when VS16 is present**. A probe against a real
  feed frame (40 lines with `🗂️`): during a **normal** scroll — **0**
  updates into the second half of a wide glyph, **via the sentinel — 6**,
  exactly matching the number of VS16 cells in the frame. So the row shift
  in the feed was being triggered by the sentinel itself.
- **A fix at the mechanism, not the content** (unlike the emoji list): the
  sentinel was factored out into a named `shared/ui.rs::prime_full_redraw`
  and redesigned — instead of the symbol `"\0"`, a cell gets **a space +
  the `HIDDEN` marker modifier**. The space matches the content of a wide
  glyph's trailing cell (which `ratatui` resets to default), so the
  condition for emitting the trailing cell
  (`prev.symbol() != next.symbol()`) no longer triggers — no shift; while
  the modifier difference preserves full redraw coverage. `HIDDEN` is
  unused elsewhere in the UI (the palette works with
  `DIM`/`BOLD`/`ITALIC`/`UNDERLINED`/`REVERSED`) — pinned by test
  `sentinel_modifier_is_unused_by_ui`. Measurement: **1194 out of 1200**
  cells repainted, the uncovered ones are exactly 6 trailing halves (they're
  already covered by the glyph itself — no need to write there).
- **The gate moved to the mechanism**:
  `prime_full_redraw_repaints_all_but_wide_glyph_tails` (`shared/ui.rs`) on
  a synthetic frame with VS16 checks both properties — (1) no update
  targets the second half of a wide glyph, (2) no gaps in the repaint (the
  only uncovered cells are trailing ones). **Mutation-tested**: reverting
  the sentinel to `"\0"` fails it with a precise message. Emoji popup tests
  switched over to the real helper instead of their own copy of the
  sentinel. **1177 unit tests green** (+10 over `main`), 53 `#[ignore]`.
- **Fourth iteration: the full-redraw trigger extended from scrolling to a
  change in feed content.** A detailed conhost run by the user (a chat
  about the mechanics of emoji — VS16, ZWJ families, surrogate pairs)
  showed: artifacts show up on **streaming output** and on **adding a
  note** (`F5` "Conversation copied…", with the feed scrolling down at the
  time), while **scrolling fixes them**. The cause is systemic: only
  scrolling was requesting a full redraw (`take_feed_scrolled`), while
  `scroll_to_bottom` didn't raise the flag at all — a content change had
  no trigger.
- **How "change" is defined (the outcome of the second attempt)**: the flag
  is set by the feed's **own mutators** (`ChatScreen::mark_feed_changed` in
  `activate_chat`/`push_*`/`continue_`/`rewrite_assistant`/`Ctrl+T`). The
  first attempt defined a change **based on render** (a miss in the feed's
  block cache) — it worked, but was one frame late: an artifact would
  still **flash** ("defects appear for a split second and vanish" per the
  user's report). A bad frame can't be hidden behind synchronized output —
  on conhost, where the problem lives, mode 2026 is ignored. So we
  determine it **before** the render: `take_full_redraw()` in the loop sees
  the flag already raised, and the bad frame never gets drawn. The
  render-time plumbing (`MessageFeed.content_changed`) and the "catch-up"
  frame in the loop were removed.
- **The risk flag is cached** (`ChatScreen.feed_has_risky`) and only
  accumulates: edits always touch the last block, so `mark_feed_changed`
  checks it, while `activate_chat` (a full feed replacement) recomputes
  from scratch — otherwise scanning the whole feed on every streamed chunk
  would be O(the entire chat's text). Over-estimating is safe (an extra
  redraw isn't visible, a missed one leaves an artifact).
- **The risk of this approach is closed by a gate**
  `every_feed_mutator_marks_content_change`: it runs **all** feed mutators
  (+`Ctrl+T`) and requires a redraw request — a forgotten call would
  reintroduce the flash. **Mutation-tested** (removing the call in
  `push_chunk` fails the test with the mutator's name in the message).
- **The detector was expanded** from VS16 to a risk group
  (`feed::is_risky_glyph`): VS16, **ZWJ** (`👨‍👩‍👧` — on the screenshots
  it's precisely these that produce the worst mess), skin-tone modifiers,
  supplementary-plane pictographs (`😀`), width-2 BMP emoji (`✅`/`⭐`).
  **CJK is deliberately excluded** — terminals render ideographs
  consistently, no point triggering a full redraw for them on every chunk.
  Cost: streaming text with emoji makes every frame a full redraw (plain
  text — unchanged from before).
- **Not closed: "the background inverts on half a glyph"** (the report's
  third symptom). The mechanics differ and **lie upstream**: `ratatui`
  resets a wide glyph's trailing cell to the **default style** (confirmed
  by a probe: the glyph cell has `bg=Red`, the trailing cell has
  `bg=Reset`) and omits it from the diff, while conhost never sets the
  attribute of the second half itself — half the glyph keeps the old
  background. A full redraw doesn't fix this (the cell simply isn't
  emitted). It'd need to be fixed either in `ratatui` (having the trailing
  cell inherit the glyph's style) or in `ratatui-crossterm` (tracking
  `last_pos` with glyph width in mind — then emitting the trailing cell
  would stop shifting the row and become safe). A candidate for an
  upstream PR; there's precedent (mermaid-text #29/#30).
- **Consequence**: replacing `❤️`/`✌️` → `💖`/`🤞` in the popup is now
  **not strictly required** (the shift is fixed by the sentinel), but stays
  as defense in depth — VS16 clusters in a fixed-width grid remain a
  fragile class, and the list gate pins this.

### Post-M9: ratatui-core/crossterm update 0.1.1 → 0.1.2 (done)
- **A dependency update along with a review of the workarounds** from the
  previous PR (#189, emoji artifacts on conhost); branch
  `chore/ratatui-0.1.2`. Forks confirmed by the user on 2026-07-20 (narrow
  the redraw down to closing; keep the VS16 emoji replacement).
- **The 0.1.2 release's scope is exactly one functional change** (checked
  against the crates' source, not the release notes): `ratatui-core/src/
  buffer/diff.rs`; `backend.rs` — doc changes only (mentions of Termina),
  while **`ratatui-crossterm` is byte-for-byte identical to 0.1.1**. Hence
  the narrow regression surface.
- **What exactly 0.1.2 fixes** (ratatui#2585, restored `invalidated` in
  diff): a wide glyph's trailing cell is now emitted **when**
  `previous_width > cell_width` **AND** "the style is visible on an empty
  cell" (`bg != Reset` or `REVERSED`/`UNDERLINED`/`SLOW_BLINK`/
  `RAPID_BLINK`/`CROSSED_OUT`). I.e. it closes exactly **our** observed
  defect — the selection-backdrop ghost when **closing** the popup.
- **What's NOT fixed** (verified by probes against `Buffer::diff`, not
  assumption):
  1. **Unstyled trailing cells** — in the emoji popup's grid, 43 of 44
     glyphs go without emitting a trailing cell (`styled emitted=1
     missed=0 | unstyled emitted=0 missed=43`).
  2. **Shifting the selection** — the glyph stays wide, the condition
     `previous_width > cell_width` doesn't hold, no trailing cell is sent
     (confirmed both on the emoji popup and on `➕ add to dictionary`:
     `ITALIC|REVERSED` → `tail_close=true tail_move=false`).
  3. **The backend's `last_pos` ignoring glyph width** (ratatui#2651, the
     row shift) — the source wasn't touched at all.
- **A key finding that changed the plan** (the task assumed the popups'
  redraw could be removed entirely): for **shifting the selection**, a
  full redraw provably **accomplishes nothing** — the sentinel must skip a
  wide glyph's trailing cell (otherwise the backend would print half of it
  without `MoveTo` and shift the row, per item 3), so it was a no-op there
  from the start; the backdrop is actually cleared by the glyph itself
  being reprinted via a plain diff. So the redraw request was **narrowed
  to closing** the popups (emoji and spelling), not removed and not kept
  for every action. It stays for item 1 (unstyled trailing cells), which
  upstream doesn't cover.
- **The canary was rewritten to match the new boundary** (the old
  `wide_glyph_trailing_cell_is_not_repainted_by_plain_diff` was failing —
  by design, since it was set up for "upstream fixed it itself"):
  `upstream_repaints_styled_tail_on_close_but_not_on_selection_move` pins
  **both** sides — (A) upstream sends a styled trailing cell on close
  (fails if upstream regresses), (B) it doesn't on a shift (fails once
  upstream also fixes that case → then the workaround should be removed),
  plus that the sentinel recovers the trailing cell on close and
  **doesn't** touch it on a shift.
- **Left unchanged** (with justification): `prime_full_redraw` and its
  "space + `HIDDEN`" design — the invariant "never write into the second
  half of a wide glyph" rests on the unfixed #2651 and became **more**
  important, not less; `mark_feed_changed` + `is_risky_glyph` — the feed's
  text is unstyled (`bg = Reset`), the 0.1.2 fix doesn't apply to it;
  replacing VS16 emoji (`💖`/`🤞`) and the
  `emoji_list_is_width2_without_vs16` gate — defense in depth, while #2651
  remains open.
- Popup tests were rewritten under the narrowed contract and
  **mutation-tested in both directions** (bringing back the redraw on
  shift → the shift assertion fails; removing it from close → the close
  assertion fails). **1177 unit tests green** (count unchanged), 53
  `#[ignore]`, clippy `-D warnings`/fmt clean. Docs: architecture.md §4
  (the boundary with upstream + issue numbers), CHANGELOG (`[Unreleased]`
  wording aligned to the actual mechanics — the mention of "moving across
  the grid" removed).
- **No live engine run needed** (rendering, no engine/memory involved). **A
  manual regression pass on conhost was run by the user**: popups
  (emoji/spelling), Mermaid, and the feed stream — clean, narrowing the
  redraw introduced no regressions. A separate defect of the same class
  was found (below).

### Post-M9: a full redraw on screen switch and in the input box with VS16 (done)
- **Symptom** (a manual conhost regression pass after the ratatui update):
  in a feed with `❤️`, switching to the chat list / `F3` and **back** would
  add an extra space after the emoji; it went away on scroll. Same branch
  `chore/ratatui-0.1.2`.
- **Cause — the VS16 branch of diff + the unfixed ratatui#2651**
  (reproduced by a probe against `Buffer::diff`, all three observations
  matching the report): for a VS16 cluster, ratatui emits the trailing
  cell **when its symbol has changed**. Within a single screen, feed edits
  don't touch the trailing cell (`same_screen=false` — which is why the
  bug wasn't visible during normal use), but on **returning from another
  screen** it held a foreign symbol (`switch=true`) → the trailing cell is
  sent to the terminal, the backend prints it with no `MoveTo` (position
  is tracked by cell number, without glyph width) → the rest of the row
  drifts right. Scrolling "fixed" it because it requests a full redraw,
  while the sentinel **doesn't** send the trailing cell (`sentinel=false`)
  — exactly the property for which it's built as "space + `HIDDEN`".
- **Fix — a full redraw on SCREEN SWITCH** (`app/runtime/mod.rs`),
  centralized: `prime_full_redraw` was hoisted above the `match`, out of
  the `ActiveScreen::Chat` arm; the condition is `requested || switched`,
  where `switched` = a change in `std::mem::discriminant(&active)` **as
  observed after rendering** (switching "there and back" between frames
  changes nothing visually). A one-place fix instead of 8+
  `*active = ActiveScreen::…` sites; covers any direction and any screen
  (VS16 can appear both in a chat title in the list, and in the `F3`
  narrative). The chat's flag is only pulled while the chat is active
  (otherwise it would be lost).
- **The same class was found and closed in the input box** (via probing,
  not reported by the user): an edit **to the left of** `❤️`, immediately
  followed by a non-space character, moves the glyph onto a foreign cell
  → the trailing cell gets emitted → the row shifts. `mark_input_changed`
  now requests a full redraw when the field contains a risk-group glyph;
  the check is streaming — a new `InputBox::any_char(pred)` (the caller
  supplies the predicate, the widget doesn't know about upper layers —
  FSD), avoiding building `text()` on every edit. For ordinary text — a
  no-op.
- **Tests**: `shared::ui::screen_switch_emits_vs16_tail_without_full_redraw`
  pins the mechanics (a screen switch sends the trailing cell; an edit
  within a screen — doesn't; the sentinel — doesn't) and explains why a
  screen switch must go through a full redraw;
  `input_with_risky_glyph_requests_full_redraw` — the field's behavior
  (mutation-tested). **1179 unit tests green** (+2), 53 `#[ignore]`,
  clippy `-D warnings`/fmt clean.
- **What remains upstream**: half the background of wide glyphs (the
  trailing cell carries the default style, and conhost never sets its
  attribute) — not fixable locally, the cell is marked `skip` and doesn't
  reach the diff. Same root as ratatui#2651; would be fixed either by
  having the trailing cell inherit the glyph's style, or by tracking
  `last_pos` with width in mind (then trailing-cell emission would stop
  shifting the row and become safe).

### Post-M9: in-feed text search (`Ctrl+F`) (done)
- Closes the roadmap's last search item ([plan](../../docs/history/in-feed-search.md),
  forks **F1–F6 decided by the user 2026-07-29**, all as recommended). Two
  stages: **3a** moved the highlight out of the block cache, **3b** built the
  mode. Done by hand rather than delegated — five consecutive agent runs died on
  transient API 529s.
- **The investigation invalidated the roadmap's own wording, before any code.**
  Both `docs/roadmap.md` and stage 2's fork S5 specified this as "`/`-search".
  `/` is **unimplementable** here: the chat's input box is always focused, and
  typing `/` into an empty box is exactly the gesture that starts a command
  (`/rag`, `/file`, `/tts`, `/reindex`). Gating on empty input does not rescue it
  — that *is* the command-entry gesture. The settings screen can use `/` only
  because it has a top-level state with no focused editor, which
  `keys::is_slash_key` documents as its precondition; the chat never has one. So
  `Ctrl+F`, and both documents were corrected rather than left standing.
- **Stage 3a — the query left `CacheKey`, and that was the bulk of the work.**
  Highlighting every match instead of one is a one-line change; the cost was that
  the query was part of the cache key, and a key mismatch clears every block. For
  an incremental field that meant re-running markdown + syntect + LaTeX + mermaid
  + table layout over the whole chat **on every keystroke** — up to 70 blocks and
  260 K characters. Measured after moving it out: a query change costs **17 ms**,
  a normal warm frame, against **39 ms** for a rebuild. One rebuild per jump
  remains and should — the marker changes the rail colour, which is baked in.
  - The header exclusion had to be rebuilt: it worked by slicing an index into the
    *unwrapped* body, meaningless post-cache. `CachedBlock` now records how many
    **output** rows the header took, counted while the block is built — normally
    one, but a long custom role name can wrap it, so counting output rows is the
    only stable answer. Mutation-tested.
  - **I predicted a bug that does not exist.** Excluding the rail span from the
    match text looked necessary; the mutation **survived**, because
    `highlight_line` derives its offsets from the same concatenation it matches
    over, so including the rail shifts both consistently and the output is
    byte-identical. The parameter was dropped — an untestable precaution is worse
    than none — and the reasoning lives at the call site.
  - Five stage-2 tests moved from asserting on `feed.cache[..]` to asserting on the
    lines handed to the renderer. Not a behaviour change: the cache is query-free
    by design now, and reaching into it was reading an implementation detail. One
    asserted the exact property this stage inverts and was rewritten.
- **Stage 3b — next/prev goes to the matched line, not the message.** The feed
  could only scroll to a block's first row, and stage 2's fork S6 had refused to
  *store* an intra-block offset because a rewrap changes a block's height. Here it
  is **derived every frame** instead, riding the same wrap-accumulating loop the
  jump uses, so S6's objection does not apply. Not a nicety: the largest real
  message is **38,782 characters**, so message-granular stepping would leave the
  viewport unmoved — the test asserts the scroll row moves, not the match index.
- **The counter is asserted equal to the number of highlighted occurrences**, so
  the two cannot drift. It exists because a common word matches **200–300 times in
  a single chat** (measured) — for calibration, the cross-chat screen caps at 200
  hits across *all* chats. Matching runs over what is drawn (fork F2), which is
  what makes that equality possible; the honest costs are that it also covers
  thoughts and tool cards, which the index does not, and misses text the renderer
  reshaped.
- **Three things that fail silently, all tested.** Fast typing arrives as one
  coalesced paste and would have landed in the message being written, so the field
  has its own paste target. `activate_chat` renumbers the feed under any open
  search (`Ctrl+E`, `Ctrl+R`, a rewrite round, a cross-chat jump all funnel
  through it), so the search closes there. And the field stands in for the input
  box rather than taking a layout row, because a fifth constraint would shrink the
  feed and rewrap the chat on open *and* close.
- **Two process lessons, both mine.** A `python` patch script that asserts on one
  pair mid-batch and dies **writes nothing**, silently losing the whole batch — it
  cost a lost early return in `handle_key`, found by a test rather than by eye. And
  **`cargo clippy … | tail` discards the exit code** (the pipeline reports `tail`'s),
  so a `&&` chain sails past a failing gate; that is how a commit landed with
  clippy red. Verified by exit code afterwards and the commit rewritten.
- **1615 unit tests green** (+11), 69 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean. **No live run required** (AGENTS.md §3): TUI
  rendering and pure matching, no engine, memory or provider protocol.
- **Still open**: highlighting a match the renderer transformed (needs
  `highlight_ranges` threaded through the renderer — stage 2's fork S3(c));
  `cache.db` holding chat-list summaries to remove the ~94 ms startup parse.

### Post-M9: raw HTML blocks render their text (and S3(c) measured, then rejected) (done)

- **Started as the deferred fork S3(c)** — highlight a match the renderer
  transformed (docs/history/in-feed-search.md, stage 2 §1.4) — and the
  measurement redirected it. Branch `docs/feed-highlight-transformed`.
- **Measured exhaustively rather than by guessing queries**: for every message in
  the dev corpus, every alphanumeric run of ≥3 characters in the *source* (what
  the index can match) checked against the *rendered* output (what the feed can
  highlight). Result: **88 of 186 805 words (0.047%)**, across **20 messages of
  1213**. The words settle it — `rightarrow` (the LaTeX command name, not the `→`
  actually on screen), `e0f2fe` (a hex colour in a mermaid `style` line), `graph
  lr`, `500px`, `td`. Nobody searches for those, and the prose around them
  highlights fine. So S3(c) — reworking `writer`/`latex`/`table`/`code` and the
  mermaid path to carry source ranges — was **rejected, not deferred**, and
  recorded as such in the plan (§5) and the roadmap. Along the way a hunch of mine
  was checked and killed: a soft wrap does **not** break a match, because
  `find_matches` matches each query token independently and a token never contains
  whitespace.
- **What the measurement found instead**: 68 of the 88 came from one message and a
  *different* defect. Block-level raw HTML was dropped by the renderer — prose
  included — so it was **invisible in the feed**, not merely unhighlightable.
  Verified directly rather than inferred: `<table><tr><td>visible prose
  here</td></tr></table>` renders to `""`, while inline `<strong>bold</strong>`
  renders fine, because pulldown-cmark delivers inline HTML's inner text as `Text`
  events and a block's as nothing at all. The old code comment ("text between tags
  arrives as `Text`") was right for inline and wrong for blocks.
- **The fix** (new `shared/markdown/html.rs`, the `latex.rs` precedent): the block
  is accumulated whole — a tag can straddle two `Html` chunks — and converted once
  at `TagEnd::HtmlBlock` by a small state machine. Tags stripped;
  `<script>`/`<style>` **content dropped** (otherwise "strip the tags" would dump
  CSS into the conversation — the one way the fix could be worse than the bug);
  entities decoded, unknown ones left visible; whitespace collapsed; block elements
  end the line and `<td>`/`<th>` separate words, so a row reads as one line;
  `<img>` prints alt + URL **exactly as `Writer::end_image` does** for a markdown
  image, so the same picture reads the same either way. Not the markup verbatim (a
  30-row table would become a wall of tags) and not a rebuilt table (a far larger
  feature that would still need this fallback). Not an HTML parser either — no tree
  is built, so malformed markup degrades into text rather than an error.
- **Not reusing `web::extract_readable`**, which does the same job for RAG and
  `fetch_url`: it lives in `features`, which `shared` may not depend on (FSD), and
  pulling `scraper` into the renderer to strip tags is heavy for the job.
- **A pre-existing behaviour deliberately preserved**: a lone `<br>` is an HTML
  *block*, so it now goes through the buffer — `is_break_only` keeps it producing
  the blank line it always did. The buffering arm sits **before** `is_br` on
  purpose: a `<br>` line inside a larger block belongs in the buffer, in order,
  not pushed out ahead of it.
- **A test of mine that was wrong, and was fixed rather than the code**: it
  asserted HTML-block lines fit the panel width. The writer does not wrap
  paragraphs — the feed does — so the assertion was inventing a promise. Replaced
  with the invariant that actually matters: no span carries a raw newline (the
  source is full of them, and one surviving would break the feed's row math).
- **Correcting my own estimate**: I expected this to close 77% of the highlight
  gap. Re-measured after the fix, it closes **26%** — 88 → **65** words. The 23
  recovered are prose (`milestones`, `methodically`, `matters`); what remains from
  that message is attribute names and values (`frameborder`, `background`,
  `500px`), which the converter drops **by design** — they are markup, and showing
  them would be the wrong fix.
- **Verified on the real message**, not only on fixtures: the corpus's one
  HTML-carrying message (1574 characters previously swallowed) now renders its
  table as prose rows, decodes `&amp;` into "What & Why", prints the image as
  "Clarity - With Specflow (clarity.svg)", and leaks no `<td`, `background-color`
  or `500px`.
- **1632 unit tests green** (+17), 69 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean. **A live run is not required** (AGENTS.md
  §3): this is the markdown renderer — no engine, memory, tool or provider
  protocol is touched. Docs: spec §11.4 (raw HTML) and §11.3.1 (the highlight
  boundary, now with the measured number), architecture §3 (the module map, which
  was also missing `mermaid.rs`), CHANGELOG, roadmap, and the plan's §5.

### Post-M9: an unhighlighted code block is drawn as a rectangle (done)

- **Reported from a screenshot**: a ` ```text ` block's background followed the
  ragged right edge of every line, so the block read as a stack of bars of
  differing length rather than one panel. Asked for explicitly: the rectangle
  should be **sized to the text, not stretched across the panel** — the rule
  tables already follow. Branch `fix/code-block-rectangle` (a simple task by
  AGENTS.md §1: one module, no cross-layer contract, no new dependency — no
  design doc).
- **Which blocks this is about, and why it is not all of them.** A code block's
  background is `code_style()` = `REVERSED`, pushed onto the line-style stack —
  and **only on the unhighlighted path** (no language, or one syntect doesn't
  know, which is what ` ```text ` is). A **highlighted** block has no background
  at all: the pipeline `as_24_bit_terminal_escaped(.., false)` carries only
  foreground color (ADR 0003). So there is nothing to square off there, and
  padding it would be invisible weight — deliberately left alone, pinned by
  `highlighted_block_is_left_ragged` so the scope decision is a test rather than
  a comment. The visual asymmetry between the two kinds of block predates this
  and is a separate question.
- **The width is known only at the end**, so the block is squared off at
  `end_codeblock`: `Writer.code_start` records the index of the opening fence in
  `lines` (set on the unhighlighted branch only), and `code::pad_code_block`
  takes the rows from there, measures them and pads each with a raw space span.
  Raw on purpose — the background comes from the **line** style, so the padding
  picks it up on its own.
- **One blank column on the right** (`CODE_RIGHT_PAD`, added after the first
  live look at the result — flush text against the background's hard edge reads
  as abrupt). Deliberately asymmetric: a matching column on the left would shift
  the code out of alignment with the fence markers and the surrounding prose.
  Rows are wrapped to `width - CODE_RIGHT_PAD` rather than to `width`, so the
  column survives the one case where the cap would eat it — a block whose text
  fills the panel, i.e. exactly where the edge is tightest. The price is that
  such a line wraps one column earlier; the alternative (keep the column only
  when it happens to fit) would give wide blocks a different look from narrow
  ones, which is the raggedness this whole change is about.
- **Rows are wrapped by the renderer, not left to the feed.** A code line longer
  than the panel would otherwise be split later and its tail would stay ragged
  inside an otherwise rectangular block. Wrapping here makes the feed's re-wrap a
  no-op (every row ≤ `width`) — exactly the invariant tables already rely on. The
  block's width is then `min(widest row, panel)`: after a word-wrap the widest
  row is often narrower than the panel (a 180-column line at panel 20 wraps to
  17), and that is correct — the rectangle follows the content.
- **`trim_row_trailing_ws` is reused from the table code** for a reason that bit
  tables first: `wrap_ranges` "spills" a word-boundary space past the row's edge,
  which would inflate the measured width and defeat the padding. Trailing spaces
  are meaningless in a code block (leading ones — indentation — are not).
- **The fences' `DIM` moved from the line onto its span** (`fence_line`). It had
  to: the padding takes the *line* style, so a line-level `DIM` would make the
  rectangle's top and bottom edges a different shade from its body. Visually
  identical for the fence text itself (the line style is folded into the spans on
  render). Mutation-tested — restoring the line-level `DIM` fails
  `rectangle_padding_is_not_dimmed` and nothing else.
- **A blank line inside the block becomes a full row of the rectangle** rather
  than a gap in it — it falls out of the same padding, and is pinned separately
  because it is the case a reader notices first.
- **Tests**: the rectangle (all rows one width, that width the block's own and
  below the panel, and the rows really carry the background); a blank line filled;
  the blank right column (at a comfortable panel and at one exactly as wide as the
  block's longest line, plus "exactly one column, not a margin"); a long line
  wrapped into the rectangle at four panel widths; the padding not dimmed; the
  highlighted block left ragged. The existing "content not glued to the fence"
  test now compares trimmed text — its point is the *content*, not the trailing
  background. **Mutation-tested**: removing the `pad_code_block` call fails four
  of the new tests **and** the golden `mermaid_fallback_matches_disabled_render`
  (the mermaid fallback pads through `emit_fenced_source`, so the two paths would
  diverge); `CODE_RIGHT_PAD = 0` fails the column test alone — while
  `highlighted_block_is_left_ragged` stays green through both, as a scope pin
  should. **1681 unit tests green** (+6), 70 `#[ignore]`, clippy
  `-D warnings`/fmt/`cyrillic_scan`/`link_check` clean.
- **A live run isn't required** (AGENTS.md §3): this is the markdown renderer —
  no engine, memory, tool or provider path is touched (the precedent set by
  markdown-refinements and the mermaid work). The result was nonetheless checked
  against the **actual block from the report** (a rendered dump: 11 rows, all 44
  columns wide, every one carrying `REVERSED`).

### Post-M9: Zig code blocks are highlighted (done)

- **Reported from a screenshot**: a ` ```zig ` block rendered as flat text on the
  reverse-video rectangle while the ` ```rust ` block above it was coloured.
  Branch `fix/zig-code-highlighting` (a simple task by AGENTS.md §1: one table
  entry, no cross-layer contract, no new dependency — no design doc).
- **Cause, confirmed by probing the bundle rather than by reading the alias
  table**: `SyntaxSet::load_defaults_newlines` carries **75** syntaxes — the
  Sublime Text defaults — and Zig is not among them. So `resolve_syntax("zig")`
  returns `None` and `start_codeblock` takes the *unhighlighted* branch, which is
  exactly the reverse-video rectangle the previous entry squared off. Nothing was
  broken by that change: an unrecognized language has always landed there.
- **The same probe answered the wider question the report implies**: of ~60
  labels models commonly emit, **36 do not resolve** — `toml`, `dockerfile`,
  `powershell`, `swift`, `scss`, `graphql`, `terraform`, `asm`, `julia`,
  `solidity` and the rest. Zig is one instance of a standing limit, not a
  regression, and the doc comment now states the bundle's size and names Zig
  among the gaps.
- **Which grammar to borrow was measured, not guessed** (the table already has
  the pattern — `typescript → js`, `kotlin → java`): a representative Zig snippet
  was highlighted through the C, C++, Go, Java, JS and Rust grammars and the
  spans compared. **Rust wins**: it colours `const`/`pub`/`fn`, the call name,
  the numeric type names (`u8`/`usize` — spelled as in Rust), numbers, strings
  with `\n` escapes, `//` comments and the operators, missing only
  `try`/`defer`/`var`. Go is the runner-up and the interesting one — it is alone
  in catching `var`/`defer`, but loses `pub`/`fn`/the types **and** paints
  `while` with the function colour, i.e. it is actively misleading where Rust is
  merely silent. C++ catches `try` and little else.
- **Tests**: `zig`/`Zig` added to `language_aliases_resolve_to_syntax`, plus
  `zig_block_is_highlighted` — a behavioural test asserting the *symptom*, that
  the block carries RGB foreground colours and **no** `REVERSED` line style, so
  it pins the path taken rather than the table lookup. **Mutation-tested**:
  removing the alias fails it with the rendered rectangle in the message.
  **1682 unit tests green** (+1), 70 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean.
- **A live run isn't required** (AGENTS.md §3): this is the markdown renderer —
  no engine, memory, tool or provider path is touched (the precedent set by
  markdown-refinements and the previous code-block entry).
- **Groundwork**: real grammars for the missing languages. syntect can load
  `.sublime-syntax` YAML at runtime (the `yaml-load` feature is on by default),
  so vendoring a few definitions and extending the set once in the `LazyLock`
  would give true Zig/TOML/Dockerfile highlighting — an asset to license and
  maintain, and a separate track from this one-line fix.

### Post-M9: vendored syntax grammars for 19 languages (done)

- **Asked for right after the Zig fix**, which had closed the symptom with an
  approximation and named the real fix as groundwork. Plan with forks F1–F5 —
  [docs/history/vendored-syntaxes.md](../../docs/history/vendored-syntaxes.md)
  (**user's decision, 2026-07-31**, all four questions as recommended: the
  curated set, vendored files with a manifest, a build-time dump, no user
  overlay yet). Branch `feat/vendored-syntaxes`, stacked on the Zig fix (they
  collide by construction — this deletes the alias that fix added).
- **Everything load-bearing was probed against real grammars before any
  code**, and two of the findings decided the design:
  - **syntect loads only `.sublime-syntax`** — there is no `.tmLanguage`
    syntax loader (`plist-load` is for *themes*), which disqualifies several
    obvious upstreams (`PowerShell/EditorSyntax`,
    `Microsoft/TypeScript-Sublime-Plugin`, `wmertens/sublime-nix`).
  - **`extends:` is unsupported**, so every grammar must be self-contained.
    That is what rules out cherry-picking from the current `sublimehq/Packages`
    — its `TypeScript`/`TSX` extend `JavaScript` and fail to load, as does
    `alexlouden`'s `HCL`. Measured, not assumed: each produced its own error.
- **Cost, measured in release** — the number that chose F3: assembling the set
  at runtime is **130 ms** (24 unlink + 105 build) on the first code block,
  while a prebuilt **uncompressed** dump loads in **0.55 ms** — indistinguishable
  from the 0.57 ms the app already paid for syntect's defaults. The compressed
  form is 4.1 ms for 45 KiB less, so uncompressed wins; it is the same trade
  syntect makes for its own assets.
- **`build.rs` assembles the dump, and a grammar that fails to load fails the
  build.** That is not a slogan — it fired on the first run: the **Swift**
  grammar was rejected over a subroutine call (`\g<1>`). The cause was my own
  optimisation: I had given the build-dependency `regex-fancy`, reasoning that
  a dump stores regex *source* so the engine cannot matter. It does — loading a
  grammar **compiles** its regexes, so the build is also what validates them,
  and fancy-regex rejects what oniguruma accepts. The build-dep now uses
  `regex-onig`, the runtime's engine; validating with a different one would
  reject working grammars and could accept broken ones.
- **The set: 19 grammars** (Zig, TypeScript, TOML, Dockerfile, PowerShell,
  Swift, Kotlin, SCSS, Sass, GraphQL, Terraform, Elixir, Solidity, Julia, Nix,
  Dart, Protobuf, CMake, nginx) in `syntaxes/`, each pinned in `SOURCES.md` to
  an upstream repository, commit and licence, with the licence text vendored
  next to it. `tools/fetch_syntaxes.py` re-fetches from those pins;
  `--check` reports drift and is **not** in CI (it needs network — the
  grammars are vendored precisely so the build does not).
  `sharkdp/bat`'s `.gitmodules` was the shortlist source (a curated,
  syntect-verified list), and three files come from bat's own converted copies
  where no self-contained upstream exists — with the **original** author's
  licence recorded, not bat's.
- **The alias table had to be pruned, and that is a rule, not a cleanup**:
  `resolve_syntax` tries the canonical token first, so while `zig → rs`
  remained, the vendored Zig grammar was **never reached** — measured, `zig`
  still highlighted as Rust after the grammar was added. `typescript → js` and
  `kotlin → java` went the same way. What is left maps only what no grammar
  answers (`docker`, `pwsh`, `hcl`, `proto3`, `jsx`, `tsx`).
- **Binary size: +181 KiB**, measured on the release binary (20 397 056 →
  20 582 400). Worth recording because I had claimed the opposite in a code
  comment — that dropping syntect's `default-syntaxes` would make the binary
  *smaller* — and the measurement refuted it: under LTO the linker already
  drops the unused dumps. The feature is still off (it is genuinely dead
  weight), but the comment now states the measured number.
- **Attribution**: the "Components" tab (`F1`) gained a grammars section, built
  by **parsing the manifest** (`include_str!`) rather than duplicating it into
  a static list — drift is then impossible by construction, which beats a gate
  test that merely detects it. The gate that remains checks what a parser
  cannot: that every vendored file has a manifest row, and every row a licence
  text on disk.
- **Tests**: `vendored_grammars_resolve_by_their_own_label` (27 labels, the
  point being that a vendored grammar needs no alias);
  `dump_carries_the_vendored_grammars` (the dump is the bundled 75 **plus**
  every file — a guard against the build silently degrading to defaults);
  `grammar_manifest_matches_the_vendored_files`; the Components tab scrolled to
  its last page. **All three gates were mutation-tested** — re-adding `zig → rs`
  fails the first, deleting a grammar file fails the other two.
  **1686 unit tests green** (+4), 70 `#[ignore]`, clippy `-D warnings`/fmt/
  `cyrillic_scan`/`link_check` clean.
- **A live run isn't required** (AGENTS.md §3): the markdown renderer and a
  build step — no engine, memory, tool or provider path is touched. What
  replaces it here is that the build itself validates every grammar with the
  runtime's own regex engine, and the resolution tests assert the exact grammar
  each label reaches.
- **A process lesson worth recording**: `git checkout <file>` to undo a
  scripted measurement mutation reverted **all** uncommitted work in those two
  files, not just the mutation — Cargo.toml's feature trim and code.rs's whole
  change had to be redone from context. Back up the file, or apply the mutation
  as a patch you can reverse.
- **Follow-up, same branch: Vue, Svelte, Nim, V, JSONC** (asked for right after
  the track landed). Three vendored — the set is now **22** — and the other two
  answered by measurement rather than by adding files:
  - **V could not be vendored, and that is a licensing fact, not a preference**:
    the only `.sublime-syntax` for V that exists
    (`elliotchance/vlang-sublime`) has **no licence file and no statement in its
    README**, i.e. all rights reserved. §5 of the plan says such a candidate is
    dropped, so the label maps to **Go** — measured the best of go/rust/c on real
    V code (it shares `:=`, `import`, `struct`, the primitive type names,
    single-quoted strings, `//`). Rust catches `pub`/`fn`/`mut` but reads `'` as
    a lifetime and **mangles V's default string form** — worse than three plain
    keywords. Recorded in `syntaxes/SOURCES.md` under "not vendored".
  - **JSONC needed no grammar at all**: the bundled JSON grammar already
    highlights `//` and `/* */` as comments (measured), so `jsonc`/`json5` → `json`
    is exact rather than approximate. Worth checking before adding a file.
  - **Svelte repeated the SCSS lesson** — `master` fails to load on
    sublime-syntax v2 features, bat's pinned commit works. Vue's grammar lives
    on the `new` branch under a filename with a space (`Vue Component`), which
    is why `fetch_syntaxes.py` now quotes the path.
- **The follow-up produced the gate the original stages lacked**:
  `every_syntax_can_highlight_without_panicking`. Vue and Svelte embed other
  languages by scope, and an unresolved reference is **invisible at load time** —
  it surfaces only while parsing, where a panic would kill the app (we
  deliberately do not `catch_unwind`, see the mermaid module). Highlighting a
  mixed markup/script/style snippet through **every** syntax in the set closes
  that gap; all 100 pass, and Vue/Svelte/Nim were additionally eyeballed —
  embedded JS and CSS inside `<script>`/`<style>` really do highlight.
  **1687 unit tests green** (+1), gates clean.

### Post-M9: collapsible tool calls, and the collapse state per chat (done)

- **Asked for directly**: tool calls should fold away the way "thoughts" already
  do, be **collapsed by default**, and the collapsed/expanded state should be
  remembered **per chat** — for both kinds of block. Plan with forks C1–C3 —
  [docs/history/feed-collapse.md](../history/feed-collapse.md) (**user's decision, 2026-08-03**,
  both questions as recommended). Behaviour — spec §11.3. Branch
  `feat/feed-collapse`.
- **Reading the code decided the shape and made it small.** Per-chat UI state
  already has a playbook — `Chat.draft` (spec §11.7): a field on `Chat`
  (`#[serde(default)]`, **no migration**), an `AppCommand`, a field in
  `ChatActivated`, written with the save debounce and **without touching
  `modified_at`**. Everything here follows it, so the per-chat half needed no new
  mechanism, only a second traveller on an existing road.
- **One place it deliberately departs from that playbook**: the toggle returns
  `ChatIntent::SetFeedView` **straight from `handle_key`** instead of raising a
  dirty flag the loop picks up. `draft_dirty`/`take_dirty_draft` exists because
  typing is continuous and must not send a command per keystroke; a `Ctrl+O` press
  is discrete, so the flag machinery would be ceremony.
- **`FeedView { thoughts, tools }`, a named type rather than two bools** (C1): it
  travels through a command, an event, a chat field and the feed's render-cache
  key — a bare `(bool, bool)` is exactly the pair that gets swapped by accident.
  `Copy + Eq + Hash`, both `false` = collapsed, and
  `skip_serializing_if = "FeedView::is_default"` so a chat nobody expanded
  anything in writes no new key at all.
- **`Ctrl+O` for tools** (C2, `Ctrl+T` being taken). The candidates were narrowed
  by what the terminal itself claims — `Ctrl+I` is Tab, `Ctrl+H` Backspace,
  `Ctrl+M`/`Ctrl+J` Enter — leaving `o`/`l`/`d` free in both the chat screen and
  `InputBox::on_key`. `Ctrl+L` carries "clear screen" from shells and `Ctrl+D`
  reads as EOF on unix, so `Ctrl+O` ("output"), which has no prior meaning.
  Layout-independent through `keys::hotkey_char`, as every other Ctrl shortcut.
- **What a collapsed call looks like** (C3): the card's **header stays**
  (`⚒ name(args)` — *what* ran is the informative half) and only the argument and
  result blocks fold away; the header then carries the same pill the collapsed
  thoughts block uses (marker, label, keycap), appended to its **last row** rather
  than pushed as a line of its own, so a call is one line collapsed and one line
  of header expanded. Overflowing the width is safe — `build_message_block` wraps
  every body line afterwards. A call with **nothing to hide** (no arguments, no
  result yet) gets no pill, mirroring `push_thoughts` on empty thoughts: promising
  something behind a pill that hides nothing is the small lie this project keeps
  finding and closing.
- **A test of mine was wrong about the code, and the code was right.**
  `tool_card_is_collapsed_by_default` first asserted that a short argument
  disappears — it doesn't: the presenter (`features/tools/present.rs`) puts a
  short scalar into the **header suffix** (`note_save(секрет)`) and only <!-- cyrillic-ok -->
  multi-line/long values into a block. That is the collapsed card's one-line
  summary working as designed, so the assertion moved to a multi-line
  `python_exec` argument, which is genuinely a block.
- **Tests**: collapsed by default (header kept, arguments and result gone, pill
  present, **exactly one row per call**), the toggle revealing them and hiding
  them again (and dropping the pill when expanded — the `⚒` header is the marker
  then), no pill when there is nothing to reveal, the pill localized across every
  built-in locale; the two keys reporting the whole new view and staying
  independent (plus `Ctrl+щ`, the physical `O`); activation applying the chat's
  stored state; and at the orchestrator level the write rules (flagged for saving,
  `modified_at` untouched, an identical state a no-op) plus a full round trip
  through the real `run` loop — expand in chat A, a new chat B opens collapsed,
  switching back restores A, and the choice is still on disk after a restart. The
  existing `cache_matches_fresh_render` gained the tools flag, so the cache is
  checked against all four combinations, and the entity has its own serde test for
  the no-migration claim, and one pinning both formerly-hardcoded labels across
  locales, plus nine for the expanded layout. **1833 unit tests green**
  (+19), 76
  `#[ignore]`, clippy `-D warnings`/fmt/`cyrillic_scan`/`link_check`/i18n gates
  clean.
- **All seven load-bearing behaviours were mutation-tested** — never collapsing,
  dropping the "nothing to hide" guard, taking the state out of the cache key,
  bumping `modified_at`, activation ignoring the stored state, the key not
  reporting it back, and dropping `skip_serializing_if` — each fails its own test
  and only that one. (One mutation landed on the *first* `if !expanded` in the
  file, which is `push_thoughts` — so the thoughts tests got audited for free.)
- **A live run isn't required** (AGENTS.md §3): rendering, key handling and a
  per-chat field — no engine, memory, tool or provider path is touched. Two
  things were nonetheless checked against reality rather than reasoned about: the
  collapsed and expanded forms were **dumped side by side and read** before the
  tests were written (which is what showed the pill sits on the header rather
  than needing a line of its own), and a throwaway probe ran **all 182 chat files
  of the real dev data root** through the new type — every one loads as collapsed
  and writes back **without** a `feed_view` key, i.e. the additive claim holds on
  actual user data, not just on a fixture.
- **The `git checkout <file>` trap bit for a third time** (already recorded twice
  in this journal): reverting a mutation that way discarded the *whole*
  uncommitted change in `input.rs`, not just the mutated line, and the suite
  stayed red until it was re-applied by hand. Back the file up first — `cp` — or
  commit before mutating.
- **Two unlocalized strings found next door and fixed on the user's say-so**
  (they were spotted here and first recorded as groundwork; the user asked for
  them in the same change): the **expanded** thoughts label
  (`format!("{} мысли", …)`, while the collapsed pill correctly used <!-- cyrillic-ok -->
  `ui.feed.thoughts`) and the console exit-code label in `push_console`
  (`"код возврата: {code}"`). Both showed Russian under an `en` interface. <!-- cyrillic-ok -->
  - **The exit-code label got its own key rather than reusing
    `python.console.exit`**: that one is **axis A** — the label the *model* reads
    inside the tool result, written in the profile's language — while the feed
    re-renders it for the *human* after `present::parse_console` has stripped it,
    which is **axis B**. Same text today, different axis, so a Russian interface
    reading an English-profile chat now says "код возврата: 3" rather than <!-- cyrillic-ok -->
    inheriting the agent's language. New key `ui.feed.exit_code`; `push_block`/
    `push_console` gained the locale to reach it.
  - **Why the gate missed them, checked rather than assumed**: `cyrillic_scan.py`
    sets `in_test` on the first `#[cfg(test)]` it sees and **never unsets it**,
    and `message_feed.rs` has `#[cfg(test)]` **test accessors** at line ~564 — so
    every production line below them was scanned as test code, where Cyrillic in
    code position is legitimate fixture data. The strings are fixed; the
    scanner's blind spot is recorded in the roadmap (an attribute on a single
    item shouldn't mean "the rest of the file is tests").
  - Pinned by `expanded_thoughts_and_exit_code_are_localized`, which renders an
    **English-profile tool result under a Russian interface** and vice versa, and
    asserts no Cyrillic leaks into an `en` feed. Mutation-tested: restoring
    either literal fails it.
- **The collapsed pill reads like the thoughts pill** (asked for after the first
  live look): `▸ детали · Ctrl+O` against `▸ мысли · 9 стр. · Ctrl+T` — the <!-- cyrillic-ok -->
  separator is explicit here, since the thoughts pill gets its own from inside
  `ui.feed.thoughts_lines` and this pill has no count to show. The first
  mutation run **survived** — nothing asserted the separator — so
  `tool_card_is_collapsed_by_default` gained the assertion, which then failed
  under the same mutation.
- **An expanded card is a different presentation, not a longer one** (fork C4,
  the layout specified by the user after the same live look; collapsed
  unchanged): the tool's **name alone** in the header, every argument enumerated
  below one per line, a gap row, then the result. The gap **keeps the card's `│`
  gutter** (a second round of feedback): drawn blank it read as the end of the
  card rather than as a break inside it. `│` is WGL4, so compatibility mode
  needs no substitution — it is already the card's gutter.
  - **Why it was needed**: the header is a *title* — `truncate_header` flattens
    whitespace and cuts at `HEADER_MAX_CHARS = 100`, and `scalar_str` drops
    anything that is not a scalar. So a long query ended in `…` and an
    **array/object argument never appeared at all, in either mode**. That second
    half was the more interesting find: `set_sampling`'s `samplers`/
    `dry_sequence_breakers` and any MCP tool with structured arguments were
    simply invisible.
  - **`ArgDetail::{Compact, Full}` on the presenter**, split into
    `compact_args`/`full_args` rather than one function with a flag threaded
    through it — they are genuinely different presentations. It belongs there and
    not in the widget: which field is code, which is large, what may be folded
    into a header is knowledge `features/tools/present.rs` already owns, and the
    widget stays generic (spec §11.3).
  - **A value that cannot share a line with its key** — code, a large or
    multiline string — goes under a `key:` label as its own block, so
    `python_exec`'s code keeps its highlighting *and* is still named. Field order
    is `serde_json::Map`'s (alphabetical): the wire format does not preserve the
    model's own order for us, and stability is what matters for something read
    repeatedly. The doc comment says so, after checking `Cargo.toml` for
    `preserve_order` rather than assuming arrival order.
  - **My first attempt was conditional** — keep the compact header, and add the
    missing detail only when it truncated or dropped something. The user replaced
    it with the layout above, and was right: the conditional version made a
    card's structure depend on how long its values happened to be, so two
    neighbouring calls could look different for no visible reason.
  - The confirmation popup (§9.8) keeps `Compact` — a decision prompt, not a
    viewer, which is the decision the journal already recorded for it.
  - The existing presenter tests describe the compact form, so they got a
    **shadowing `present`** in `mod tests` (the `calc`/`datetime` precedent) —
    zero call-site churn, and `Full` has its own seven.
  - **A probe over realistic calls came before the tests**, and it corrected two
    fixtures I would otherwise have written wrong: a truncation needs **two**
    medium values whose join overflows (any single scalar over the ceiling is
    `is_big` and becomes a block instead, so a lone long value never reaches the
    truncation), and one widget test anchored on "the first row containing `1`",
    which the argument listing now matches before the result does.
  - Five mutations, each failing only its own test: `Full` falling back to the
    compact header, the gap row removed, the gap appearing with no arguments, a
    code argument losing its label, and the gap drawn blank instead of guttered.
  - One more sloppy anchor caught by its own failure: the gap test first looked
    for "the row after the last argument" by name, but the listing is
    **alphabetical**, so the name it picked was the *first* argument. Anchored on
    the result row instead.

### Post-M9: navigable `chat://` references in the feed (done)
- **The idea arrived from a live run, not from a design.** With the cross-chat
  pair enabled (spec §9.11), grok-4.6 started citing conversations as
  `chat://<short-id>` — a scheme nothing in the repository mints or mentions,
  invented out of the bracketed address `chat_search` printed. The roadmap item
  that followed asked only for the second half ("recognize the reference and
  resolve it"); the code survey moved its centre of gravity, and the design
  ([chat-uri-links.md](../research/chat-uri-links.md)) is in two halves because
  of it. Forks F1/F3/F4/F7 decided by the user 2026-08-14, F2/F5/F6 carried
  their recommendation.
- **What the survey found, and why the first half exists.** Three gaps, none of
  them where the roadmap looked:
  - Nothing taught the scheme, so the feature rested on one model's habit. A
    different model writes `[a1b2c3d4]`, "chat 3", or the title — and the
    renderer would light up nothing at all.
  - A **bare** `chat://…` is not even styled: the parser runs without GFM
    autolinks (`ENABLE_STRIKETHROUGH|TASKLISTS|MATH|TABLES`), so only the
    markdown form `[Title](chat://id)` got colour, and only on the URL suffix
    `end_link` appends. There is no `Link` span kind and no source→screen offset
    map — the latter structurally unobtainable, as the feed's own doc comment
    records.
  - A click in the feed is a no-op, and mouse capture (`Ctrl+W`) is **off by
    default** because turning it on costs native terminal selection. So the
    "clicking it goes nowhere" in the roadmap was understating it: clicking
    anything in the feed goes nowhere, and a click could not be the way in.
  - Plus a latent defect the first half had to fix on its way past:
    `chat_read("chat://a1b2c3d4")` failed **its own scheme** — `resolve` stripped
    only `-` before the hex test, so the address fell through the id rung into
    title matching and answered "unknown". Teaching the model to write `chat://`
    without this would have made every round trip fail.
- **One address, one producer.** `features/chat_links.rs` holds the scheme:
  `uri`/`short_id` mint it, `hex_needle` reads it back (scheme stripped,
  dashes dropped, 4–32 hex — the floor is half a short id, below which
  "cafe"-shaped words shadow titles), `resolve_prefix` resolves it, `find_refs`
  scans rendered text. `chat_search`/`chat_read` now print `chat://a1b2c3d4`
  instead of `[a1b2c3d4]` (fork F7) and their descriptions ask the model to cite
  that form **when it mentions a conversation to the user** — "as needed", not
  as decoration. Teaching costs nothing while the pair is off: a disabled tool
  is not advertised at all.
- **Detection runs in the block builder, before the wrap** (fork F3). The
  obvious home was the post-render pass the in-feed search highlight uses, and
  it has a hole this feature would fall into: an address is 15 columns
  (`chat://` + 8 hex), a narrow panel splits it across rows, and that pass
  matches per line. Building it earlier also puts the result in the cache, which
  is correct here and wrong for search: whether a reference is a link is a
  property of the content and the address book, not of a query being typed. So
  the address book's fingerprint joins `CacheKey` — the `role_names` precedent —
  while the search query stays deliberately out of it.
- **Only what resolves is drawn as a link.** The address book is the current
  profile's non-hidden chats, the open one included, derived from the chat-list
  snapshot the screen already keeps (`ChatSummary` gained `profile_id`, fork
  F5) rather than from an event of its own — so the profile boundary cannot
  drift from the list the user is looking at. An unknown id, or another
  profile's, stays plain text. That single rule answers the roadmap's open
  question ("what should a reference to another profile's chat do") and keeps
  the UI from ever offering a door onto nothing (lessons §4).
- **`Ctrl+L`, not a click** (fork F4). The picker lists the conversations the
  chat links to — read from the block cache, so it is exactly what is drawn —
  newest block first, deduplicated, title + date, modelled on the profile
  picker. The mouse is stage 2. The two degenerate cases are told apart: no
  references at all says what a reference *looks like* rather than opening an
  empty list, and a reference back to the open conversation says so rather than
  doing nothing. Following one is `AppCommand::SwitchChat` — an address names a
  conversation, not a message — so the search back-stack needs no new variant
  (fork F6 recorded the alternative if a live run says otherwise).
- **A shared seam rather than a second copy**: `highlight_line`'s span
  re-splitting became `restyle_ranges(line, text, ranges, patch)`, and the link
  pass supplies its own patch (accent + `UNDERLINED`). One mechanism, two
  callers — the shape the Sonar duplication gate has punished three times in
  this repo when it was not done up front (lessons §2).
- **Tests**: 11 on the scheme (both forms, case, trailing punctuation and the
  markdown form's closing paren, a full uuid, non-ASCII neighbours, another
  scheme left alone, unresolvable → nothing), 6 on the feed (styling, the
  narrow-panel case that motivates F3, dedup/order, cache invalidation, plain
  text for an unknown id), 4 on the picker, 5 on the screen (the `Ctrl+L`
  flows, the profile boundary, the picker closing on a chat switch), 2 on the
  tools (round-tripping the scheme, every printed address carrying it). Suite
  **2181 → 2209**.
- **Stage 2 — the click** (same branch, at the user's call). `MessageFeed`
  still stores no `Rect`: the click map is **derived in `render`, from the rows
  about to be drawn, for the viewport only**, in absolute terminal cells. That
  is the one point where the second wrap, the scroll and the panel's origin have
  all been applied, so nothing stored can go stale — and it sidesteps the
  `InputBox::last_area` shape the design had pencilled in, which would have had
  to re-derive all three at click time. Cost is bounded by the screen (tens of
  rows), not the conversation; a test pins the map at absolute column 3 (border
  + rail), which is exactly the off-by-two that would otherwise ship unnoticed.
  `handle_mouse` now returns an `Option<ChatIntent>` — it had returned `()`
  since the mouse existed, because nothing in the feed had ever been actionable
  — and the reference is tried before the input box, which cannot compete: they
  own disjoint areas and `mouse_press` already answers `false` outside its own.
  One degradation is stated rather than hidden: an address the wrap split
  across two rows is styled but not clickable, and `Ctrl+L` stays the route that
  always works. **No live run** (AGENTS.md §3): pure UI, no engine, memory or
  tool path touched. +7 tests, suite **2209 → 2216**.
- **Smoke — GO** (gemma-4-31B q4_0 + bge-m3 via llama-server, the user's live
  stack). "The model uses the format" is a behavioural claim no unit test can
  settle, so the §9.11 go/no-go was extended: the answer must now also carry a
  `chat://` address that `find_refs` resolves to the seeded conversation
  (`narrow_profile_to` returns the bootstrap chat id, so the assertion is exact
  rather than "not the current one"), and the prompt asks *which* conversation
  the fact came from instead of "answer with the code alone", which suppressed
  the citation by construction. The model called `chat_search` once and answered
  with the seeded code plus the conversation named as `chat://cd1d3e13` — the
  address form, unprompted beyond the tool descriptions, on a **local** model
  rather than the one that invented the scheme. That is the evidence the first half needed: the habit was
  transferable, and teaching it is what makes it so. Full orchestrator e2e
  regression (the change touches every turn's tool descriptions and the feed's
  build path) — **34/34 in 827 s**, no repeats needed.

### Post-M9: `Esc` retraces a followed `chat://` reference (done)
- **Fork F6 of the reference track, reopened by use.** It shipped as (a) — no
  back-stack, `Esc` keeps meaning "the chat list" — with the note that a live
  run was the honest judge and that losing the way back might read as a trap.
  It did, so (b) is now in: `Esc` after following a reference goes back to the
  conversation it was followed from
  ([chat-uri-links.md](../research/chat-uri-links.md) F6, spec §11.3).
- **One back-stack, not two.** The obvious cheap route was a second
  `Option<Uuid>` beside `SearchReturn`, and it would have created the question
  "which one wins" at every site that reads or clears either. Instead
  `SearchReturn` became `Back`, an enum of the two ways *down* — `Search`
  stashes the live results screen (there is selection and scroll to lose),
  `Link` stashes only the origin chat's id (a chat reopens from storage in
  full) — with one `chat()` accessor naming what both lead out of. Everything
  above it then stayed as it was: one clearing funnel, one `esc_target`, one
  `Esc` arm.
- **The clearing rule needed no change, and that is the point.**
  `clear_back_if_left` tests "a *different* chat was activated", and a followed
  reference is stashed in `dispatch` **before** the switch command is sent, so
  the activation that follows names the chat the stash points out of and leaves
  it alone. Order is what makes that true — which is exactly why the push
  cannot move into `apply_event`, and the comment says so.
- **Replacing beats keeping both.** Following a reference out of a chat that
  was itself opened from a search hit overwrites the stash. That is not a loss:
  before this change the switch discarded the hits outright
  (`clear_back_if_left` fires on any different chat), so `Esc` there went to the
  chat list either way — now it goes back one conversation. Pinned by a test,
  because the reasoning is easy to re-derive wrongly.
- **One deep, deliberately.** A → B → C steps back to B and no further, the
  same shape the search half has always had. A true stack has to answer what an
  ordinary chat switch does to its *middle*, and nothing has asked for that yet
  — recorded in the roadmap rather than guessed at.
- **The status bar gained a third `EscTarget`** (`PreviousChat`,
  `ui.status.hotkey.back_chat`), still **derived** in the draw path rather than
  mirrored into a flag — so "the bar says where `Esc` goes" stays true by
  construction with three targets exactly as it was with two.
- **Two corrections straight from use**, the same evening:
  - **"to chat" was a bad hint.** The status bar says where `Esc` goes, and for
    this target it said *to the conversation* — which distinguishes nothing for
    someone already sitting in one. Now `back` (and its Russian equivalent). The
    search target keeps `to search`, and the asymmetry is the point: results are
    a place you can name, the previous chat is only a direction.
  - **Leaving was not the only way to stop needing a way back — arriving is the
    other.** The stack was dropped when the user opened a *different* chat, so
    it survived sending a message, regenerating, taking back an exchange: an
    `Esc` several minutes and several turns later would silently teleport them
    out of the conversation they had settled into. Now
    `AppCommand::works_on_the_open_chat` drops it in `dispatch`, before the
    command is sent. The predicate is an **exhaustive match on `AppCommand`**,
    not a list of the interesting variants — a new command cannot join the enum
    unclassified, because the compiler asks. That is the honest version of the
    "enumerating routes by hand rots silently" warning the leaving funnel
    already carries.
  - The line drawn: *starts a turn or changes what the conversation stores*
    (send, regenerate, impersonate, `Ctrl+E`, `/compact`, `/file attach|remove`)
    ends the way back; reading, folding blocks and staging an image for the
    **next** message — turn-scoped, never stored — do not. The draft needed no
    thought: it never reaches `dispatch` at all, since the loop polls
    `take_dirty_draft` and sends `SetDraft` itself.
  - **Applied to the search half too**, deliberately: one back-stack, one
    meaning of "you have arrived". It changes behaviour that shipped in the
    chat-search track, and it is the better behaviour — the results screen has
    no business reappearing under someone who has been working in the chat for
    ten turns.
- **Tests**: 6 new (the round trip and its status hint, the ordinary switch
  dropping the way back while a re-activation keeps it, a reference replacing a
  stashed result screen, the seven arriving commands, the boundary cases that
  keep it, and the search half obeying the same rule), plus the two existing
  back-stack tests updated to the enum. Suite **2216 → 2222**. **No live run**
  (AGENTS.md §3): pure UI, no engine, memory or tool path touched.
- **Sonar round — the duplication gate's fifth recurrence, and the first caused
  by fixtures rather than code**: **19.8%** new-code duplication against the 3%
  bar, the worst score yet, entirely inside `runtime/tests.rs`. Six tests of one
  back-stack, each spelling out the five locals `dispatch`/`apply_event` take and
  the same three-step "arrive here" prologue; nothing was copied from older code,
  the copies were of each other, written minutes apart. Fixed with a seam rather
  than suppression, as every previous recurrence was: a `Harness` struct owning
  the loop's state with one method per step (`apply`, `dispatch`,
  `follow_a_reference`, `arrive_from_a_search_hit`), which collapses each
  prologue to two lines and costs no test a word of what it asserts. Test count
  unchanged at 2222. The generalization is now in lessons §2: **if the third test
  starts the same way as the first two, that opening is a fixture, not a test.**

### Post-M9: the model's name on the assistant's header (done)
- **What and why.** The feed said *who* answered (`✦ ASSISTANT`, or the
  profile's custom name) but never *what* answered. The information was already
  on disk and had been since M9: every assistant message stores a metadata
  snapshot of the turn — engine mode, sampling, and `model` — and nothing read
  the last field. A new `interface.show_model_name` toggle (Settings →
  Interface → Appearance, **off** by default) draws it next to the header, muted
  and unbolded like the "thoughts" pill.
- **The source is the message, not the settings** — the decision the whole
  feature turns on. Reading the *current* `engine.active_model_name()` would
  have been one line and no new field on `FeedMessage`, and it would have been
  wrong for the only case that makes the line worth a row: reopen a conversation
  after switching provider, and every bubble would claim the model selected now.
  Reading `MessageMetadata.model` costs a field and pays for itself the first
  time someone compares two models in one chat. It also decides the failure
  mode: a message stored before the snapshot existed, or written in a mode that
  names no model (a managed server with no GGUF path yet), shows **nothing** —
  and its header is byte-for-byte the one drawn before the setting existed,
  which is what makes turning the toggle on safe on an old corpus.
- **The live bubble had to be answered separately, and is the reason an event
  changed.** The streaming bubble is pushed by the screen from literals and
  never goes through `FeedMessage::from_messages` — the in-flight reply has no
  domain message yet, so it would have carried no name until the next chat
  activation, and the header would have *changed under the reader* the moment
  the turn ended. `AppEvent::GenerationStarted` now carries the model, resolved
  by a **single** read of `active_model_name()` that also feeds
  `GenSpawn.model_name` — so the header cannot name a different model than the
  one the stored message will claim. The screen keeps it in `gen_model` rather
  than only on the bubble, because a turn can open more bubbles than one:
  `send_followup_message` starts a second mid-turn, written by the same model.
- **Stitching keeps the first round's answer.** An agentic-loop round that
  produced only tool calls never becomes a message at all, so a merged bubble
  can legitimately fold in a round with no metadata; taking the last non-empty
  answer would let a late round blank out the name already on screen. One
  bubble, one header, one name.
- **Cache discipline** (the trap this widget has bitten on before): the name is
  baked into the cached header line, so the flag joins `CacheKey` and the name
  joins `message_fingerprint`. Without the second, the streaming bubble's block
  would survive into the next activation and keep the name it was drawn with.
- **Tests**: 5 new (the setting gating the name and resetting the cache; a
  message without a name rendering identically with the setting on and off; the
  name read from metadata and surviving round stitching; the turn's streaming
  bubbles carrying it, including the follow-up; the settings toggle). Suite
  **2299 → 2304**. The four committed settings-screen frame dumps were
  regenerated — the Interface section's field count moved 3 → 4. **No live run**
  (AGENTS.md §3): pure UI, no engine, memory or tool path touched — the one
  non-UI edit adds a field to an event the orchestrator already had the value
  for.

### Post-M9: the indexing banner fits its row, the collapsed pill wraps whole (done)
- **What and why.** Two rendering defects, both from the same attachment-heavy
  conversation. The `RAG:` banner (one row above the input box, shared by
  `/rag add` and the `/file attach` index) was a bare `Line` in a one-row area,
  so ratatui **clipped** it at the right edge — and a web page's title as the
  attachment name pushed the `fragments 64/128` counter, the only part of the
  banner that moves, off the screen. And the collapsed tool card's pill
  (`▸ details · Ctrl+O`) was appended to the header's last row whatever room
  was left, then re-wrapped with everything else by `build_message_block` —
  whose wrap breaks at spaces, so a long `web_search` header ended its row with
  `▸ details ·` and the keycap alone opened the next, under the `⚒` icon, where
  it read as a stray label.
- **The banner keeps its parts apart.** The fix is not a tail truncation — that
  would cut exactly the counter the banner exists to show. `RagBanner` now
  stores `before / name / location / after` instead of one string, and the
  renderer fits them into the columns left after the spinner prefix
  (`RagBanner::fit`): the **location** (`from <dir>`, `/rag add` only — a
  detail; the event carries the file's full parent path, which is as long as
  any name) goes first and whole; then the **name** is shortened in the
  *middle*, because both ends of a name carry meaning (`report.pdf`'s head
  says what it is, its tail the extension; a page title's head identifies it);
  and only when the fixed text alone overflows is the tail cut with a marker —
  the one case in which the counter can be lost, and still better than the
  widget's silent clip. With room to spare the parts joined are byte-for-byte
  what `tf` produced before, which a test pins.
- **How the name is kept apart from a localized template.** The template
  (`ui.file.indexing`: `… for {name} — fragments {done}/{total}`) is
  interpolated with U+FFFC — the OBJECT REPLACEMENT CHARACTER, a stand-in for
  an object in text — in the name's slot and split on it afterwards. The name
  itself is never in the string being split, so a name containing the marker
  cannot confuse it, and a template without the slot (a broken external
  locale) yields exactly what `tf` would have: the text with no name. No new
  i18n API for one consumer. The `{location}` slot of `ui.rag.indexing` is
  filled with nothing and the location carried as its own part; the chunk
  suffix is appended to `after`.
- **The pill is measured before it is appended.** `push_trailing` measures
  the header's last row against the wrap width `push_tool` already has — the
  same width `build_message_block` wraps at, so a fit measured there is a fit
  here — and either appends the group or pushes it **whole** on a continuation
  row under `tool_cont`, aligned with a wrapped header row rather than with the
  icon. The images chip (`# N image(s) returned`) was appended the same way and
  now goes through the same seam, so the pill then measures against the chip's
  row and joins it when it fits. Rejected: gluing the pill with no-break
  spaces so the wrapper would treat it as one word — `char::is_whitespace`
  is true for U+00A0, so the wrapper would need a special case, and the pill
  would land at column 0 of the next row, under the icon, instead of under the
  name.
- **A small promotion.** `truncate_to_width` moved from a private helper of
  `chat_list` to `shared::wrap`, where it sits beside the new `elide_middle`
  and `str_width`; the chat list calls the shared one, unchanged.
- **Tests**: 12 new — `wrap` (tail truncation, middle elision with an odd
  budget, emoji clusters kept whole around the marker), the feed (the pill
  moving whole at 60 columns and staying on the header row at 80; the chip
  following the same rule), the banner (parts reassembling to the interpolated
  text, the name shortened with the counters intact across widths, the
  location dropped before the name is touched, the tail cut when even the
  fixed text overflows, the spinner phase surviving an update) and one
  screen-level render that reads the banner's buffer row and asserts it ends
  with `64/128`. Both load-bearing lines were mutation-tested: "always fits"
  in `push_trailing` fails two of the three feed tests, and "always the full
  text" in `fit` fails all four banner tests. Suite **2425 → 2437**. **No
  live run** (AGENTS.md §3): pure UI, no engine, memory or tool path touched;
  the real render was checked by eye at 60/80/100 columns.

### Post-M9: a tool card lists its arguments in the tool's own order (done)
- **The report was about one card, the cause was in every card.** With
  `call_subagent` expanded, the feed showed `message:` above `system_message:` —
  the request before the persona it was addressed to. Nothing in the subagent
  tool decides that: `full_args` iterated the parsed arguments, and a
  `serde_json::Map` without the `preserve_order` feature is a `BTreeMap`, so the
  listing was alphabetical. `message` sorts before `system_message`, and the same
  sort put `code_edit`'s `new_string` above the `path` it edits, `fs_write`'s
  `append` above both, and `note_revise`'s `content` above the `id` it revises.
- **What the alphabetical order was chosen for still holds**, and is why the fix
  is a table rather than a switch: the wire format does not preserve the order
  the model wrote the arguments in (the deltas arrive as a JSON *string*, and it
  is parsed into a `BTreeMap`), so "as the model sent it" is not available at
  all. `preserve_order` would only make the map keep whatever order the parse
  saw — and it is a crate-wide feature, so it would also reorder every
  config/profile/chat file the JSON storage writes. Rejected on both counts.
- **`FIELD_ORDER` in `features/tools/present.rs`**: tool name → its schema's
  field order, for the 18 tools where that differs from alphabetical. It belongs
  next to `code_field` and `PROSE_RESULT_TOOLS` — per-tool knowledge addressed by
  string literal is what this module already is (the names are a stable wire
  protocol; the model reads them too). One helper, `ordered_fields`, is used by
  all three iteration sites (`full_args`, `scalar_pairs`, `big_string_block`), so
  the expanded listing, the compact header and the choice of *which* large field
  becomes the block cannot drift apart.
- **A tool the table does not name keeps the old behaviour** — an MCP tool above
  all, whose name is not knowable here — and so does an argument it does not
  name: listed after the ones it does, alphabetically. A schema that grows a
  field never loses it from the card.
- **The drift guard is the interesting test.** The table addresses tools and
  fields by literal, where a rename would silently do nothing, so
  `field_order_matches_the_registry_schemas` builds `standard_registry` and
  asserts every entry names a registered tool and **exactly** its schema's
  properties — set equality, not inclusion, so a tool that gains an argument
  fails the test until the table says where it goes. The order itself is the one
  thing the schema cannot tell us back: `json!` builds a `BTreeMap` too, which is
  also why declaring the order in `Tool::parameters` was never an option.
- **Two existing expectations changed and one moved**: the `note_link` and
  `fetch_url` presenter tests spelled out the alphabetical order and now spell
  out the schema's, and the feed's `expanding_a_card_shows_the_request_in_full`
  asserted the collapsed header dropped the URL's tail — with `url` first it is
  the `focus` value that falls off the end, so the assertion anchors on that
  instead. All three are the intended change, not collateral: the header lists
  arguments in the same order as the listing under it.
- **Tests**: 4 new (the schema order for `call_subagent`, an unlisted argument
  kept after the listed ones, an unlisted tool still alphabetical, the registry
  drift guard). Suite **2443 → 2447**. **No live run** (AGENTS.md §3): pure UI,
  the presenter is a pure layer and no engine, memory or tool path is touched.

### Post-M9: a tool call's card opens when the call starts (done)

- **What**: the last item of the sub-agent track's stage 2
  ([docs/history/subagent-live.md](../history/subagent-live.md) §3.7, fork
  F7 — its own PR, because it is a general tool-card feature). A tool call's
  card goes into the bubble **before** the call runs, marked *running…*, and
  the result completes that card in place. Spec §11.3; architecture §6.
- **How**: `AppEvent::ToolCallStarted { generation_id, call_id, name,
  arguments }` from `execute_call` right before `resolve_call_result`, under
  the same `!is_control && !rewrite` gate as the card itself and through the
  loop's sink — so a sub-agent's calls stay out of the parent's feed, like
  the rest of its stream. `AppEvent::ToolCall` gained `call_id`;
  `FeedToolCall` gained `call_id: Option<String>` and `running: bool`
  (`None`/`false` for a card built from a stored message — nothing will
  complete it). `push_tool_call_started` pushes the running card (making the
  streaming bubble if the round has no text yet); `push_tool_call` completes
  the running card with that id, else pushes as before. The render adds a
  muted italic `busy running…` chip under the header in both modes (the
  images chip's shape); `running` is in the block cache's hash, so the
  completion repaints. `finish_generation` clears any card still running —
  a cancel mid-call must not read *running…* forever.
- **Not done**: the plan's idea of the sub-agent card showing the run's title
  and `chat://` address while running — the screen has no run to read them
  from until the call returns, and the arguments (`name`, `message`) already
  say what is running. The address becomes a link when the card completes.
- **Tests**: 2505 green (+1, and two asserts added): the screen's card
  lifecycle (started → running chip rendered → completed in place, a result
  with no started card pushed, a turn ending mid-call clearing the mark, a
  stale generation opening nothing); the delegation test pins one
  `ToolCallStarted` for the parent's `call_subagent` under the same call id,
  before its `ToolCall`, and none for the child's `current_time`. **No live
  run** (AGENTS.md §3): a feed-side change — the event rides the path every
  tool call already takes, and the live sub-agent smoke of #362 covers it.
- **Track closed**: the stage-2 plan moved to `docs/history/`, its links
  re-pointed (`link_check.py`), CLAUDE.md's track line and the roadmap
  updated.

### Post-M9: `Theme::Auto` follows the terminal, over OSC 11 (done)
- **Symptom**: in a JupyterLab terminal on the light lab theme (white
  background) the **default** theme drew dark "keycap" pills and dark-tuned
  syntax highlighting on white. Found while building the containerised
  environment, which worked around it by seeding `interface.theme = "light"`
  (`docker/lab/settings.seed.json`, knob `LAB_THEME`) — a fix for one container
  and nobody else. **That workaround is removed here**: the seed is `auto`
  again, and `docker/.env.example` and `docker/README.md` §5 — which argued at
  length that light was "on purpose, and not a workaround", on reasoning
  detection falsifies — now describe what `auto` actually does. Docs that
  explain behaviour have to move with it, or `main` contradicts itself for as
  long as they lag. The seed's guard test in `config.rs` moved too, and is
  load-bearing: the start-up hook substitutes the theme by matching its value
  *literally*, so that assertion is what keeps the default from drifting away
  from the `sed` pattern unnoticed.
- **What `Auto` actually was**: documented as "Follow the system setting";
  `Palette::auto()` detected nothing at all. Most of it genuinely adapts — the
  role colours are named ANSI, `text` is `Color::Reset` — but two things were
  absolute: `dark: true`, and the `keycap_fg`/`keycap_bg`/`keycap_danger` trio,
  the latter with an in-code comment acknowledging "Auto is already counted as a
  dark theme".
- **The wider half, and the reason it hurt**: `dark` has exactly **one** live
  consumer (`build_code_theme`; the `shot.rs` branch is dead for `Auto` by its
  own comment). `keycap_bg`, whose doc comment said "hotkey line", turned out to
  be the **selection backdrop across eight surfaces** — chat list, search,
  self-model, settings rows and fields, emoji picker, help dialog, chat popups,
  markdown keycap spans. So on a light terminal it was not dark pills in one
  line, it was *every selected row rendering as a dark bar on white*. That doc
  comment is now corrected in place.
- **It was also a drift from `Auto`'s own design**: the TUI-redesign entry above
  specifies `Auto` as "named ANSI (adapts to the terminal) + **neutral grays**
  for structure". `Color::Rgb(36, 39, 45)` is not a neutral grey.
- **Measured before deciding** (the OSC 52 precedent — the spec said one thing
  and JupyterLab did another): `tools/osc11_probe.py` writes `ESC ] 11 ; ? BEL`,
  reads the reply under a deadline, parses every component width X11 allows and
  reports luminance. Run by hand in each host:

  | Host | Answers? | Background | Cold | Warm |
  |---|---|---|---|---|
  | Windows Terminal | yes | `#0c0c0c` | 16 ms | 15–16 ms |
  | VS Code 1.134.0 | yes | `#191a1b` | 31 ms | 16 ms |
  | JupyterLab (xterm.js 4.6.3) | yes | `#ffffff` | **382 ms** | 1–34 ms |
  | SSH → container, from WT | yes | `#0c0c0c` | 23 ms | 32 ms |
  | Windows conhost | **no** | — | timeout | timeout |
  | tmux 3.4 (unwrapped) | yes | `#0c0c0c` | 0.3 ms | 0.1 ms |

- **What the numbers forced, not just what they decided**:
  - **The terminator has to be read as either.** Every host but tmux answers
    with **ST** though asked with BEL; tmux answers with **BEL**. Taking one and
    not the other loses either tmux or all five other hosts.
  - JupyterLab's **382 ms cold** (the reply round-trips over a websocket to the
    browser) is why the query is not waited on: it is emitted in `launch_tui`
    before `Storage::open` and collected in `app::runtime::run` after
    `ratatui::init()`, so the wait hides behind work that had to happen anyway.
    A synchronous "ask, sleep, read" would have put that on every startup.
  - conhost is a **clean negative**: the probe's `ENABLE_VIRTUAL_TERMINAL_INPUT`
    was accepted there and nothing came back, so no console mode fixes it.
  - The fallback is **safe where it fires**: the one confirmed silent host has a
    dark background and cannot be themed light, so "assume dark" is the right
    answer there, not merely a conservative one.
- **A false negative caught in the act**: the first JupyterLab run reported
  `no-answer` on all four queries. Wrong — the pty had been created through the
  REST API with no browser attached, and the emulator that answers is xterm.js
  *in the page*. The server log (no `terminals/websocket/N`) is what caught it.
  Recorded in lessons.md §3, with the tmux passthrough trap beside it.
- **`shared/osc11.rs`** copies `osc52.rs`'s split — the query is a constant, the
  reply is parsed from bytes, the verdict is arithmetic, and the caller does the
  IO — so the corpus of replies recorded above is unit-testable with no
  terminal. The IO half is platform-split: unix keeps the query in flight behind
  a `Pending` whose `Drop` restores raw mode if the process dies between the two
  phases; Windows does the whole exchange up front, because the reply only
  arrives as VT bytes under `ENABLE_VIRTUAL_TERMINAL_INPUT`, which crossterm
  neither sets nor expects to find and which must not outlive the query
  (affordable there: 16–31 ms, and the slow host is not a Windows host).
  `windows-sys` gained the `Win32_System_Console`/`Win32_System_Threading`
  features — no new crate.
- **Threading it in**: a process-wide `OnceLock` in `theme.rs`
  (`set_detected_background`), read by `Palette::auto()`. Every existing
  `Palette::for_theme` call site is untouched — `screens/settings/render.rs`
  calls it *per frame* — and because the value is fixed for the process, the
  `Hash` that keys the syntect theme cache stays stable. `Palette::auto_with` is
  the test seam, since a `OnceLock` cannot be set twice in one test binary.
- **Forks (design plan §5, user's decisions 2026-08-26)**: (F1) only `dark` and
  the keycap trio follow the background — the role colours stay named ANSI even
  on a light terminal, so `Auto` keeps adapting and does not collapse into
  `Light`; wanting the tuned light palette is what picking `Light` is for.
  (F2) the platform split above. (F3) `MINDFORK_TERMINAL_BG=dark|light|off` as
  the only escape hatch — no settings row, because choosing `dark`/`light`
  already is one. The settings screen did gain a **description** for the theme
  field (en/ru), since a one-word choice label cannot say what `auto` follows.
- **Tests**: 2614 green (+14), 109 `#[ignore]` unchanged. The parser over the
  replies actually recorded from each host plus every allowed component width
  and the `#rrggbb` form; the luminance verdicts; and the palette itself —
  detected-light borrows `light()`'s keycaps and drops `dark`, detected-dark and
  *undetected* are byte-identical to the old palette (the fallback regression
  guard), and detected-light keeps `Color::Cyan`/`Color::Reset` and is
  `assert_ne!` against `Palette::light()`, which pins F1. `code.rs` pins the
  consequence users see: under a detected-light `Auto` the code-block greys are
  the light ones. The reply **reader** is tested too, which it could not be
  while it existed twice: SonarQube flagged the unix and Windows copies as
  duplication, and hoisting the state machine into one function over a byte
  closure is what made it reachable from a test. It now pins both terminators,
  the byte cap, and the safety property the module turns on — silence costs
  nothing and a stray keystroke costs exactly one byte.
- **Two defects the implementation itself turned up**:
  - *The budget bounds waiting, not looking.* `read_byte` used to refuse to poll
    once the deadline had passed — but the budget runs from the moment the query
    was written, and the work in between (storage, migrations, a pre-migration
    backup zip) can outlast it. The reply would then be sitting in the buffer
    and get thrown away. It now always polls, with a zero timeout when the
    budget is spent.
  - *A silent outcome cannot be diagnosed.* Only success was logged, so "no
    reply", "never asked" and "the code did not run" were one indistinguishable
    outcome in the log — and the first live run hit exactly that wall. It now
    ends in **one `INFO` line**, `terminal background resolved`, carrying the
    polarity, whether it was detected, and which of the four sources decided it
    (the terminal, no answer, forced, or not asked). `INFO` rather than `DEBUG`
    deliberately: it is a once-per-startup decision that colours the whole UI,
    taken invisibly, and whose answer depends on which terminal the user happens
    to be sitting in — the thing a support log should already contain rather
    than have to ask for.
- **Live run** (a UI track, so no engine smoke — this is the run that matters).
  The real binary in a real **light JupyterLab**, in the lab image built from
  this working tree, driven by *typing* into the browser's terminal:

  ```
  INFO mindfork::shared::osc11: terminal background resolved
       background=Light detected=true source="reported by the terminal"
  INFO mindfork: mindfork exited cleanly
  ```

  The opposite polarity was **not** obtained in JupyterLab: three attempts to
  repaint its terminal dark (the lab theme, then the terminal plugin's own
  `theme` setting, via `overrides.json`) left xterm.js still reporting
  `#ffffff`, so the run kept re-measuring the light case. That is a limit of the
  harness rather than a gap in the path — the dark verdict is covered by the
  bare-pty fallback run below and by unit tests over the backgrounds actually
  measured from Windows Terminal (`#0c0c0c`) and VS Code (`#191a1b`).

  On Windows, both branches of `resolve` were run against the real binary:
  `background=Light detected=true source="forced by MINDFORK_TERMINAL_BG"`, and
  `not a terminal on both ends — not asking` with no override. And on a bare pty
  with no emulator behind it, the fallback path logged
  `no reply — falling back to dark budget_ms=500 waited_ms=499`, which is the
  two-phase timing doing exactly what it was designed to do: the wait had been
  overlapped with opening storage, and only the remainder was spent.
- **What the live check cost, and the trap worth keeping**: driving a TUI in a
  JupyterLab terminal from `.bashrc` does not work, and fails *silently*. A
  process started during shell initialisation is not in the terminal's
  foreground process group, so the first `tcsetattr` — raw mode, whether ours or
  `ratatui`'s — raises `SIGTTOU` and **stops** the process. It looks exactly
  like a hang: four log lines and nothing more. Wrapping it in `script` moves the
  problem up one level rather than solving it. What works is *typing* the command
  in, over Jupyter's terminal websocket, so it runs as an ordinary interactive
  foreground job — which is also how a user runs it.
- **tmux, measured last and closing the matrix**: asked *unwrapped*, tmux 3.4
  answers in **0.1–0.3 ms** with the background of the terminal the SSH session
  was opened from — three orders of magnitude faster than any other host,
  because nothing round-trips: it answers from what it already knows, having
  queried the outer terminal itself. Wrapped queries stay silent with
  `allow-passthrough` both off and on, exactly as output-only passthrough
  predicts. So sending the query unwrapped is what *makes* tmux work rather than
  a limitation tolerated, and the one case where the dark fallback would have
  been wrong — a tmux session inside a light terminal — does not arise. conhost
  is the only silent host, and the safe one to be.

### Post-M9: a busy status line stops stacking the hotkeys into a column (done)
- **Symptom**: mid-turn — generating, a token counter carrying thoughts, files
  attached — the status pill ran ~85 columns wide, and the hint grid was offered
  whatever was left of the line: at a 120-column window, 32. One column fits in
  32, so the six hints became **six rows** — a status bar eating a sixth of the
  screen in a window where those same six hints fit on one line with 13 columns
  to spare. The quiet bar (one chip) was always fine, which is why this only
  surfaces while a turn runs.
- **Cause** (`widgets/status_bar.rs`, `lines`): the column count was picked
  *only* out of the width left beside the pill (`state_w + GAP + block ≤ width`),
  and the "pill on a line of its own" branch was reached only when not even one
  column fit there. Sharing the top row was therefore preferred without limit —
  five extra rows still counted as "it fits".
- **Fix** (`top_row_cols`): both layouts are laid out and the shorter one wins.
  Sharing costs the grid `state_w + GAP` of width; below the pill it gets the
  full width, so a grid that was one column wide beside a busy pill is six
  columns wide under it. On a tie the pill keeps the top row — the established
  look — unless it is already past `STATE_SHARE_MAX_PCT` (60%) of the width,
  where the hints read better as one wide grid of their own. The threshold is
  the user's, and it only ever decides ties: a layout that saves a line wins
  whatever share the pill takes (that case is real — when both grids come out
  the same depth, the pill is free).
- **The invariant it buys**, and the test that states it: a fuller pill costs the
  bar **at most one row** over an empty one — at every width 40..=240 and in
  every language. It holds by construction: the below layout is `1 + rows at full
  width`, and no layout the quiet pill gets can have fewer rows than the grid at
  full width. Before the fix a busy pill cost five.
- **Measured** (ru, the screenshot's state): at 120 columns 6 lines → 2; at 100
  columns 6 → 3 (two grid rows are all that fits under the pill either way).
  Where nothing was wrong nothing moved: a quiet bar at 160 is one line, and at
  100 still wraps with the pill on the top row and `Ctrl+Q` landing exactly under
  the `Ctrl+P` column — the older layout test, unchanged.
- **Tests**: `top_row_cols` on synthetic cell widths (quiet pill, the crowded
  screenshot, both tie directions, and crowded-but-saves-a-line), the screenshot
  state rendered in `TestBackend` at 120 columns, and the "at most one row" sweep
  over widths × languages. Pure UI — no live run needed. 2701 green.

### Post-M9: the status bar's hints never leave the corner — shed, don't wrap (done)
- **Symptom** (the day after the entry above): its fix kept the bar short by
  moving the hints onto a **full-width row below** the pill whenever that was
  shorter — and at the commonest window widths it always was. A generating
  pill of 63 columns at a 120-column window (`chat`+`emb` chips, the
  generation chip, a token counter with thoughts) left the grid 54: two
  columns beside (3 rows) against one wide row below (2) — so every turn
  planted a 107-column wall of keycaps starting under the server chips, and
  the turn ending teleported them back beside the pill. The 60% threshold the
  user saw in the code never fired: it only ever decided ties, and this was
  not a tie. Within one PR the threshold had already been dropped ("a tie
  sends the hints down") and reverted six minutes later — a sign the fork was
  between two arrangements neither of which read well, not between tie rules.
- **The fork, and the user's decision (2026-08-30)**: may the bar *hide*
  hints when space is tight, or must every hint always be visible somewhere,
  paying rows for it? Options laid out with rendered mockups: (A) a corner
  block of at most two rows that sheds hints by priority; (B) = A plus
  merging the generation chip into the token counter (`⟳ токены: N…`) so the <!-- cyrillic-ok -->
  busy pill loses 17 columns exactly when it is fattest; (C) never hide —
  the corner block grows to 3–4 rows instead. Chosen: **A**, plain. B was
  offered and not taken; C rejected — it re-opens the same question at narrow
  widths and pays rows for hints a running turn does not need.
- **The rule** (`widgets/status_bar.rs`): the grid-below layout is deleted;
  `top_row_cols` and the threshold with it. The hints are always a
  right-aligned grid beside the pill, at most `HINT_ROWS_MAX = 2` rows deep
  (the reference look is the quiet pill's 3×2 grid; deeper reads as the old
  stacked column). When the pill leaves too little width, `trim_to_fit` walks
  `keep_order` — `F1` (the door to the full per-screen list every hidden hint
  is still on), `Esc` (its label carries `EscTarget` state), `Ctrl+Q`,
  `Ctrl+W`, `Ctrl+P`, `Ctrl+N`; scroll mode pins `Ctrl+W` first, a mode
  light, not a hint — and keeps every hint whose addition still fits. A
  too-wide cell is **passed over, not a lock-out** (the narrow `Ctrl+N` can
  return where the wide mouse toggle shed), and a block that lost `F1` is
  refused outright. Degenerate fallback — a pill so wide not even `F1` fits
  beside it: `F1` alone on a row below, the sole remnant of the old layout.
- **The invariant it buys**, and the sweep that states it: the bar is never
  taller than two rows — quiet, generating, scroll mode, disconnect reasons,
  every language, widths 12..=240 — and `F1` is present at every width that
  can hold its cell. The previous invariant ("a fuller pill costs at most one
  row") is subsumed. Within a turn the pill only grows, so hints shed
  monotonically — no flicker — and return when the turn's chips leave.
- **Where it shows** (ru, 120 columns): the generating pill keeps `Ctrl+W`,
  `F1`, `Esc`, `Ctrl+Q` as a 2×2 corner block on its own rows; the busiest
  pill (attachments too, 85 columns) keeps `F1`/`Esc`/`Ctrl+N`/`Ctrl+Q`; the
  quiet bar is byte-identical to before (the 3×2 reference grid), and the
  settings screen's `hotkey_lines` — full-width, no pill to crowd it —
  deliberately keeps wrapping and never sheds.
- **Tests**: `trim_to_fit` on the ru cell widths (fit, shed, pass-over,
  the F1-anchor refusal, the scroll pin), the keep-order↔hotkey-list mapping
  pin, the two screenshot states rendered in `TestBackend` at 120 columns
  (column-exact alignment asserts), the F1-alone fallback at 96, and the
  two-rows-and-F1 sweep over widths × languages × states. The demo-dump
  drift gate passed untouched — the en hints fit at the capture width. Pure
  UI — no live run needed. 2721 green (+4).

### Post-M9: mid-turn the `Esc` hint says "cancel" (done)
- **Symptom.** The bar's `Esc` hint answers *where back goes* — "chats", "to
  search", "back" — and kept answering it while a turn ran, one row under an
  input box titled "generation… `Esc` cancel". Mid-turn `Esc` does not go back
  at all: `handle_plain_key` cancels the generation and stays put. So for the
  length of every turn the two hints on screen contradicted each other, and the
  one that was wrong was the one the bar exists to be right about — the same
  drift the `EscTarget` mechanism was built to prevent, arriving through the
  axis it did not model. The surrounding text already told the whole story: the
  `F1` row says "the chat list (or back where you came from) · cancel
  generation", README says "the status bar says which", and `/stop` and
  `/chats` exist *because* the key is overloaded mid-turn.
- **Decided: fix it.** The alternative — "acceptable as-is, the input box
  already says it" — was rejected: redundancy is cheap, a contradiction is not,
  and spec §11.1's own rule for this hint is that it is true of every frame by
  construction.
- **Not a fourth `EscTarget`.** The obvious shape was a `Cancel` variant, and it
  would have been a variant its only producer could never build:
  `runtime::esc_target` derives the enum from the navigation back-stack, which
  knows nothing about turns, so the screen would have had to override it anyway.
  Instead `status_bar::esc_hint_key` reads both halves off the one per-frame
  `StatusModel` — the same snapshot the generation chip and the input title are
  drawn from — in the key handler's own order of precedence: running turn
  first, target otherwise. `EscTarget` stays "where back goes", one meaning per
  type, and the label mirrors the key's `if generating` rather than restating it.
- **The word: "cancel"/"отмена", not "stop"/"стоп".** One key answered by three <!-- cyrillic-ok -->
  surfaces should be answered in one word, and the input box and the `F1` row
  had already picked this one. `stop` is a column narrower in en and would have
  made the change free (below), but it would have bought that column by
  introducing a second word for one action — the shape of the defect being
  fixed.
- **The width cost, measured** rather than argued, since the corner block sheds
  hints when the pill crowds it: over widths 40..=220 × both mouse modes × a
  light and a heavy mid-turn pill, the shed set is **identical** in Russian
  ("отмена" 6 vs "чаты" 4 — the `Esc` cell is never its column's widest, the <!-- cyrillic-ok -->
  14-column `Ctrl+N`/`Ctrl+Q` are), and in English differs at **three exact
  widths** (busy pill 102 and — in scroll mode — 127; light pill 45 and 70),
  where the block is one column short of the wider cell and loses one more
  hint. Those are knife-edge widths at which the corner is already down to one
  to three hints of six, all of them on the `F1` list. The spec's older wording
  note ("costs a whole extra row at common widths") was corrected with it: since
  the shed rule, a longer label costs a hint, not a row.
- **Out of scope, deliberately: overlays.** A tool-confirmation popup takes
  `Esc` to mean "decline" *while the turn runs*, and the emoji/suggestion/
  confirm popups shadow it too. The bar has never known about overlays (no
  popup state reaches `StatusModel`, and a widget below `screens` should not
  learn it), and each of those says what `Esc` does in its own text — the
  popup's option list literally reads "Esc — decline". The persistent state
  lasting whole minutes is the one worth a label.
- **Tests**: one new (`esc_hint_says_cancel_while_a_turn_runs`) — rendered
  through `TestBackend` at 120 columns, it pins the swap against all three
  navigation targets, that it is not sticky (the target is back the moment the
  turn ends), and that the bar's label is the word the input box's title
  already uses, so the two cannot drift apart. The busy-pill shedding test's
  fixture is a generating one, so its top-row assertion now anchors on the
  cancel label — the corner block itself was unchanged. Pure UI — no live run
  needed (AGENTS.md §3). 2722 green (+1).

### Post-M9: the bar's hint grid becomes everyone's (done)

**What.** The geometry the last two entries built for the status bar — cells
filled row-by-row with an **incomplete bottom row right-aligned under the
columns above**, the block hugging the right edge — moved out of
`widgets/status_bar.rs` into `shared::ui`, and is now what draws every screen's
footer too. `status_bar::hotkey_lines` (the settings screen's copy) is gone, and
so is `Palette::hotkey_grid` (the left-aligned one the chat list, search, `F3`
and `F4` used). The reasoning, the audit and the forks belong to the screens'
side of the change:
[ui-screens.md](ui-screens.md) — *one hint grid, and footers that name only the
keys that work*, and
[docs/history/status-hints-unified.md](../history/status-hints-unified.md).

**What changed on this side.** Nothing the bar renders: `lines` still picks its
own column count (`corner_cols`, capped at `HINT_ROWS_MAX`), still sheds through
`trim_to_fit`/`keep_order`, and still puts the pill on the top row — that is the
half of the layout the pill's competition for width makes chat-specific, and it
stayed here. What left is the half that was never chat-specific:
`grid_layout` → `ui::hint_grid_layout`, `widest_grid` → `ui::widest_hint_grid`,
`right_grid` → `ui::render_hint_grid` (which took the pill as an optional `lead`
and the mouse-mode light as an optional `accent`), and the cell-width formula.
`hotkey_list` grew the third tuple field every other hint list carries — the
`danger` flag — always `false` here, since nothing on this bar is destructive;
in exchange the bar would now draw a red keycap correctly if it ever gained one.

**Why it is worth an entry here at all.** The bar's own history is the argument
the screens' change rests on: right alignment was adopted here because a
left-aligned block "merged and visually competed" with the indicators on its
left, and the bottom row was pulled right because a wrapped row reads as a
column when it lands under the columns above and as a floating group when it
does not. Neither observation was ever about the pill. Leaving two
implementations of it was what let four screens keep the arrangement this bar
had already rejected.

**Tests**: the bar's own are unchanged and green, including the two that measure
character positions (`wrapped_grid_is_right_aligned_with_pill_on_top_line`,
`the_bar_never_exceeds_two_rows_and_keeps_f1`) — which is the point: the
extraction had to be invisible here. `hotkey_lines_wraps_and_right_aligns` moved
to `shared::ui` as `a_footer_is_right_aligned_and_wraps`, alongside new tests
for the shared geometry. Pure UI — no live run needed (AGENTS.md §3).

### Post-M9: the confirmation popup shows the code it is asking about (done)

Tier 2 of the review pass over the merged file-exchange track. `render_tool_confirm` sized
itself `body.len() + 2` while rendering with `Wrap { trim: false }` — logical lines against
rendered rows. They agree only while nothing wraps, and the line the same track added is
exactly the one that wraps: `files` names each resolved file with its size, so two ordinary
names pass the popup's 70 columns. The popup then drew one row short and the row it lost was
the last — the code. A user pressing Enter was consenting to a call whose code was partly or
wholly off screen, in the one dialog that exists so that cannot happen.

The track's own fixture demonstrated it and did not notice: 87 characters at width 70, four
body lines, area height 6, five rows needed. The test asserted that the file and network
strings appear and stopped there, so the gate was green over it.

**`Paragraph::line_count`**, which is ratatui's own count over ratatui's own word wrapping
and already includes the block's two border rows. Counting it here by hand is the one thing
worth refusing: it would be a second implementation of word wrapping whose only job is to
agree with the first, and every disagreement is a consent given to something the user could
not see. Word wrapping is not `ceil(width / columns)` either — a word that does not fit is
pushed whole to the next row, so an estimate can be short by several rows on a line of
ordinary prose.

The cost is one **unstable** feature flag: `ratatui/unstable-rendered-line-info`. Taken
deliberately, and the trade is recorded in `Cargo.toml` beside it — the version is pinned,
so a change to the API can only arrive with a deliberate upgrade and the compiler catches it
at that moment, which is a better failure than a popup that silently hides what it asks
about.

**Tests.** A second render test over the real `TestBackend` buffer: three named files, which
wraps the `files` line, and the code carries a marker the assertion looks for. It fails with
the sizing reverted — checked, not assumed. The premise is asserted too (the three files are
on screen), so a popup that stopped wrapping could not make it pass vacuously. Unit: 3182
green, 173 ignored. **No live run**: pure UI, and the assertion is over the buffer a terminal
would print.

### Post-M9: the spinner leaves the terminal a quiet gap (done)

Reported from Windows Terminal with a screenshot: while an attachment was being indexed,
hovering the line *under* a link in the feed underlined that line and raised the terminal's
own tooltip, `Invalid URI — Ctrl+Click to follow link`. Only during indexing.

**Whose tooltip.** Not ours: the app emits no OSC 8 anywhere, so a link in the feed is styled
text and nothing more. The underline on hover and the tooltip are Windows Terminal's
"automatically detect URLs", which scans the visible text with a regex and keeps the matches'
positions in an interval tree. Read in its source (`main`): the tree is rebuilt in
`ControlCore`'s `outputIdle` callback, a `throttled_func` with `delay = 100ms, debounce =
true`, which every write re-arms (`_connectionOutputHandler`); and on hover
`Terminal::GetHyperlinkAtBufferPosition` returns `GetPlainText(start, stop)` over the
**stored** interval — whatever text stands there now. Prose with spaces fails `Uri` parsing,
hence `Invalid URI`.

**Why only while indexing.** The banner takes a row (`banner_h`), the feed is one row shorter
and, stuck to the bottom, moves up by one; and while a spinner ran the loop drew a frame on
every 50 ms tick (`spinner_frame_needed`), each with at least the synchronized-output markers
and ratatui's cursor show and move, even when the glyph had not changed — it changed every
second frame. Output never paused for 100 ms, so the tree kept the positions from before the
banner appeared: exactly one row below each link. Once indexing ends the loop goes quiet and
the terminal catches up 100 ms later, which is why it read as intermittent. The terminal is
the one keeping a position it knows may be stale; what kept it stale was us.

**The fix is the write rate, not the terminal.** `shared::ui::Spinner` makes the glyph a
function of time — one step per `SPINNER_STEP` = 200 ms — and records the step it last drew;
`ChatScreen::spinner_due` asks the banner's and the impersonation preview's spinner, and the
loop repaints an idle chat only when a glyph would change. A frame lands on the first tick
after a step's boundary, so frames come 150–250 ms apart and every gap outlasts the debounce.
A `const _: () = assert!` beside `TICK` ties the two (`SPINNER_STEP - TICK > 100 ms`), and it
does refuse a 150 ms step at compile time (checked). The frame counter this replaces had a
second defect it shared the cure with: it advanced per frame drawn, so the spin sped up while
the user typed or a reply streamed. Both spinners stay in their old slots; `is_rag_active` and
`is_impersonating` survive for the tests only.

Rejected: **OSC 8 for our own links** — the terminal would carry the URI in the cell's
attributes and could not drift from the text, but that is the terminal-dependent feature
docs/research/chat-uri-links.md already set aside, and it would leave every other detected
URL (a path, an address in prose) as stale as before. **Throttling the progress repaints** —
the events come once per 16-chunk embedding batch (`EMBED_BATCH_CHUNKS`), far apart, so the
spinner was the whole write rate.

**Tests.** `shared::ui`: the glyph steps with time and not with frames, and is due only at a
step's boundary — including a frame drawn late in its step, which is due again at the next
boundary rather than a whole step later. `app::runtime`: through the loop's own
`spinner_frame_needed`, with frames drawn by the screen's real `render`, a drawn spinner asks
for no frame, a progress update keeps it quiet, and the impersonation preview behaves alike.
Six mutations — the loop repainting whenever a spinner exists (the old behaviour), `glyph`
not recording, each render bypassing the clock, `update` restarting the spinner, a shorter
step — each killed. Unit: 3411 green, 197 ignored. **No live run** in the engine sense: pure
UI and terminal I/O. What stands in for one is a look in Windows Terminal — hover a link while
an index is being built — which the app cannot take from an agent's shell (no TTY): taken by the
reporter on the same chat with the banner up (`322/1447`), **GO** — the underline sits on the
link itself.

### Post-M9: colour modes — the full mode (done)

Stage 1 of the colour-modes track ([docs/history/theme-modes.md](../history/theme-modes.md)), branch
`feat/theme-modes-full`. Asked for by the user on 2026-09-27: three ways of drawing the
interface — the one the app has (*system*), one with no colours and no attributes
(*monochrome*), one where the app paints its own background and text colour (*full*) — and
themes of the user's own for the last. This stage is the framework and the full mode.

**User's decisions, 2026-09-27** — all four forks as recommended. **A**: monochrome drops
colours and attributes, reverse video kept for a text selection and a search match only.
**B**: the shipped `dark`/`light` are retuned and shared by both modes rather than kept and
duplicated. **C**: `NO_COLOR` starts the app in monochrome when no mode was chosen. **D**: a
user theme that names some roles gets the rest fitted to the contrast floors, and a colour
it names is never altered. A and C are stage 2's, D is stage 3's; B is this one.

**What the code looked like.** Every role colour already went through `Palette`; what did
not was the logo's two brand colours, highlighted code (built from the palette, emitted as
24-bit ANSI) and every text attribute — 57 places set one directly. A palette was built in
three places and a frame drawn in one. Nothing painted a background under the text: in the
committed dumps 0.8–12.9 % of a frame's cells carry one, all of it `keycap_bg`.

**The mechanism is a pass over the finished frame**, `shared::ui::paint_canvas`: a cell whose
background is still `Reset` gets the palette's canvas, one whose foreground is gets its text
colour, and a colour a widget chose is left alone. `Palette` gained one field, `canvas`
(`Reset` — the terminal's own — in the system mode, where the pass returns at once). It runs
last in `app/runtime::compose_frame`, after the screen and after the help dialog. Rejected: **a
base style under every widget** — `Clear` resets a popup's cells, the logo and highlighted
code never ask the palette, and the next widget would have to remember; the pass cannot be
forgotten, and `dim_background` was already the same walk. Rejected: **asking the terminal to
change its own background** (OSC 11) — Windows Terminal learned to reset it (OSC 111) only in
April 2025 (microsoft/terminal PR 18767), and an app that died in between would leave the
user's terminal repainted.

**The settings' shape was decided by a defect found on the way.** `settings.json` is read with
`load_config().unwrap_or_default()`, and the start-up gate parses a current-version file only
as untyped JSON — so one value the binary cannot parse replaces the whole configuration with
defaults, in silence. A new value of `Theme` would have done that to every older binary that
met it. So: `interface.theme` is untouched; `interface.theme_mode` is a new **optional** field,
written only when chosen (absent = the default, which is what lets stage 2's default depend on
`NO_COLOR` without overriding a choice) and read **leniently** (`lenient_theme_mode`: an
unknown value is "not chosen" plus a line in the log); `interface.full_theme` is a **name**, so
a theme this binary does not have is kept in the file, listed in its row and drawn as `dark`.
No schema step. `mindfork setup --set interface.theme_mode=…` is strict where the file is
lenient, and refuses a wrong mode as a wrong *value* naming the right ones — the round trip
alone would have called it an unknown key. The defect itself is out of this track's scope and
was handed on as a task of its own.

**Measured: the shipped palettes against their canvases** (WCAG 2.x; canvas / selection
backdrop, since any row can be the selected one). `dark`: `text` 11.74 / 9.66, `muted` 5.00 /
**4.12**, `keycap_fg` 5.43 / **4.47**, code comments 4.78 / **3.94**. `light`: `text` 15.65 /
12.34, `muted` 4.52 / **3.57**, `assistant` 4.93 / **3.89**, `tool` 4.67 / **3.68**, `tool_soft`
5.12 / **4.04**, code comments 4.89 / **3.86**. Body text was fine; what fell under 4.5:1 was
secondary text on a selected row, and in `light` two role colours. Each was moved along OKLab
lightness, hue and chroma kept, just far enough to clear 4.5:1 on both grounds — three roles of
sixteen in `dark`, seven in `light`, the largest move 0.054. `light`'s `user` was the named
ANSI blue, the one colour of a "fixed" palette that a terminal chose; it is `#0037da` now, the
blue Windows Terminal draws for it. The floors are a test —
`built_in_palettes_clear_the_contrast_floors`, and `code_greys_clear_the_contrast_floor` next
to the greys: body text 7:1,
every other text role 4.5:1, the focused border 3:1. The plain border (1.66) and the backdrop
against the canvas (1.22) are outside them on purpose — a backdrop at 3:1 leaves no room for
4.5:1 text on it, and the selected row has its `▌` rail. **There is no "optimal" contrast to
aim at**: body text in palettes people pick for being easy on the eyes runs from 4.13:1
(Solarized Light) to 13.36:1 (Dracula), so the app holds floors and leaves the rest to themes.

**The full mode is the screenshots.** The canvases are the ones the palettes were tuned
against, until now test-only constants of the capture pipeline (`CANVAS_DARK`/`CANVAS_LIGHT`).
A test draws all five captured screens in both modes and holds the full-mode frame to the
system-mode one cell for cell — same text, same attributes, same colour wherever a widget chose
one, the canvas or the text colour wherever the terminal used to. So the capture set stays in
the system mode and needed no dumps of the full one.

**When the canvas changes** — the first full-mode frame, another theme or mode, a resize — the
terminal is erased with the new canvas as the current background, then repainted in full.
ratatui leaves a wide glyph's trailing cell out of the diff, and conhost does not repaint it
with the glyph (ratatui issue 2652; fixed upstream 2026-09-03, 0.30.2 is still the newest
release), so such a cell keeps whatever the last erase gave it; without this, in the full mode
that is the terminal's own background behind every emoji. Not `terminal.clear()` — it asks the
terminal for the cursor's position first, a round trip — but the three sequences written by
hand (`set_background`, `ERASE_SCREEN`, `RESET_STYLE`) plus the sentinel redraw; on a resize,
ratatui's own `autoresize`, called early so that *its* erase runs with the canvas current.
`canvas_repaint` is the decision, apart from the terminal it is carried out on. The frame's
palette is the one of the screen **in front** (`front_palette`): the settings screen draws from
its working copy, and with the chat's palette under it a mode picked there would have shown
its colours one frame before its background.

**Settings.** *Appearance* opens with **Colour mode**; the **Theme** row under it is one label
over two fields (`ITheme`, `IFullTheme`), so each mode remembers its choice. A row that exists
only under a non-default mode had no counterpart in the default config and would have gone
without its `•` and its `Del`: `default_fields` now adds the rows the default config shows
*under the current mode*, while the mode's own row keeps the plain default. A stored theme name
nothing answers to is listed last, and leaving it — either way, or from the popup — takes it
off the list.

**The screenshots moved**, as fork B said they would: ten dumps, twenty images. The diff of the
dumps is the retuned colours and one character — the section menu's `Interface 16` became `17`;
no row moved, the hint panel kept its height. The renderer was first checked against the
committed images from the committed dumps: 20 of 20 byte-identical.

**Tests.** `shared::config`: a file without a mode reads as system; a mode is written only when
chosen and the default goes back to absence; five foreign values of `theme_mode` leave the rest
of the file intact, with `theme` — a plain enum — as the control that does fail.
`shared::theme`: the system mode is `for_theme` exactly; the full mode is the shared palette
plus its canvas and nothing else; every colour of a full palette is absolute; the floors.
`shared::ui`: the pass leaves a system frame alone, fills only what was at the default, and
catches a popup `Clear`ed over a painted frame; the erase's exact bytes. `app::runtime`: a
composed frame — chat or settings in front, help open or not, both themes — has no cell left
to the terminal, with the system mode as the control; the erase decision; the frame's palette.
`screens::settings`: the two rows, the reset, the stray name. `features::provision`: the mode
from the command line. Ten mutations — the pass not called, the pass run before the help
dialog, foregrounds not filled, no default row for the full theme, the default mode pinned
instead of absent, `light`'s old `muted`, the old comment greys, the settings screen's canvas
taken from the chat, a resize not noticed, the lenient reader made strict — each killed.
Unit: 3491 green, 202 ignored.

**No live run** in the engine sense: pure UI and terminal I/O. What stands in for one is a look
in real terminals, which the app cannot take from an agent's shell (no TTY) — the checklist is
§8 of the plan, and it is this stage's **go/no-go**: Windows Terminal, conhost, one Linux
terminal. Two things in it are hypotheses until then — that the erase is enough for conhost's
wide glyphs, and that the terminal's cursor stays visible on a canvas it did not choose.

### Post-M9: the full colour mode, measured in a console — and a probe to measure with (done)

The entry before this one left two things as hypotheses, because the app cannot be started
from an agent's shell: that the full mode paints a real terminal to its edges, and that
erasing the terminal to the canvas is what keeps the cells behind wide glyphs the right
colour. Both were measured the same day, on the same branch.

**How.** `tools/console_probe.py`: the app is started in a **new, hidden console**
(`CREATE_NEW_CONSOLE` with `SW_HIDE` — the inbox console host, nothing on the desktop, no
hand-off to Windows Terminal), the probe attaches to it (`AttachConsole`), injects key events
(`WriteConsoleInputW`, one key at a time — a burst is read as a paste) and reads the active
screen buffer back (`ReadConsoleOutputW`): characters and attributes, cell by cell. A wide
glyph's second cell carries `COMMON_LVB_TRAILING_BYTE`, so the cells ratatui never writes can
be picked out by the console's own account. Host: the inbox console host of Windows 11 Pro,
build 26200.

**What it can see.** Colours come back as the nearest of the 16 legacy colours, which decides
the scenario: the *light* theme, whose canvas reads as white (15) against the console's black
(0). The selection backdrop reads as white too and the dark canvas as black, so neither can be
told from its surroundings; a hidden console does not resize (`SetConsoleWindowInfo` returns
success and the window stays 120x30), so a resize is not exercised; and surrogate pairs
injected as key events are not taken as input — emoji go in through the app's own picker.

**Measured** (`mindfork demo`, 120x30, 3600 cells):

| Step | Cells not painted | Wide glyphs | Trailing cells off their glyph's background |
|---|---|---|---|
| launched, system mode | all on the console's own | — | — |
| Settings → Colour mode `full`, Theme `light` | 0 | — | — |
| the chat | 0 | — | — |
| the emoji picker over it | 0 | 44 | 0 |
| its selection moved | 0 | 44 | 0 |
| the picker closed | 0 | — | — |
| the help dialog | 0 | — | — |
| Colour mode back to `system` | all on the console's own | — | — |

And the case the erase was written for — cells that no frame has ever written: a scratch copy
of the binary with its own data root, started **already in** `full`/`light`, with three CJK
characters and two emoji restored into the input box from the saved draft, so that the wide
glyphs are in the very first frame. Five wide glyphs, five trailing cells on the canvas.

**The control arm is the finding.** The same first frame from a build with the erase taken
out (`erase_to_canvas` replaced by `Ok(())`): five trailing cells on the canvas all the same.
This console host gives a wide glyph's trailing cell the glyph's colours when it prints the
glyph, so the erase changes nothing on it. That corrects the entry above and an older one: "the
cell behind a wide glyph keeps the background it had" is not what this host does to a glyph it
prints — the half-background this project has seen on a selected row is the *style-only*
change of ratatui issue 2652, which this probe cannot see (backdrop and canvas read as one
colour).

**Kept anyway, and said to be a guard.** The mechanism is real — ratatui leaves those cells to
the terminal — and the host this project supports explicitly and could not measure is Windows
10's console. The erase costs one `ED 2` per change of canvas, inside the synchronized update,
and on a resize it is ratatui's own erase made a moment earlier. Spec §11.6 and the plan (§8)
now say "measured: changes nothing on Windows 11's console host; a guard for one that does not
colour the cell", instead of naming a defect it fixes.

**The probe stays in the repository**, next to `tools/osc11_probe.py`: a spike tool, run by
hand after `cargo build`, not in CI (it needs Windows and a built binary). Two scenarios,
`full-mode` and `first-frame`; exit code 0/1/2 — passed, a check failed, cannot run here. It is
the first way this project has of running the TUI without a person at a terminal, and the two
stages still ahead — monochrome, where the question is "is any attribute left on any cell",
and user themes — can ask their questions through it.

**Still a look, not a measurement**: Windows Terminal and a Linux terminal (neither is a
console buffer the API reads), the dark theme, a resize, the cursor's visibility on a canvas
the terminal did not choose, and the margin around the grid. The checklist is §8 of the plan.

Unit tests unchanged: 3493 green, 202 ignored.

### Post-M9: colour modes — the monochrome mode, and `NO_COLOR` (done)

Stage 2 of the colour-modes track ([docs/history/theme-modes.md](../history/theme-modes.md) §9), branch
`feat/theme-modes-mono`; stage 1 was merged as PR 634. Forks A and C of the plan are this
stage's, both decided by the user on 2026-09-27: monochrome drops colours **and** attributes,
with reverse video kept for a text selection and a search match only; `NO_COLOR` starts the
app in it when no mode was chosen.

**The mechanism is the second pass over the finished frame.** `shared::ui::strip_styles`:
every cell's foreground, background and underline colour become the terminal's default and
its attributes are dropped. `finish_frame` runs `paint_canvas` and then it, and is what
`compose_frame` ends with; each pass is a no-op outside its mode. A pass rather than a
palette of "no colours" because attributes never went through the palette — 57 places set
one directly — and the logo and highlighted code bring colours of their own.

**Reverse video is asked for by name, not kept.** The obvious rule — strip everything but
`REVERSED` — would have kept the reverse video five popups mark their selected row with and
the reversed rectangle of an unhighlighted code block, and made each of those widgets, and
the next one written, responsible for knowing the mode. Instead a selection and a search
match are drawn **on `MONO_MARK`** (`Palette::selection`, `Palette::search_match`), a
background no palette has — an indexed colour, where palettes are named ANSI or RGB and
highlighted code is RGB — and the pass turns a cell on that background into a reversed one.
Rejected with it: a marker attribute (`SLOW_BLINK` as "keep me") — a frame that missed the
pass would blink. `the_mark_is_a_colour_no_palette_has` holds the premise.

**A pass only removes.** Twenty-two places said something by styling alone (the inventory of
stage 1, plan §9.3 for the list), and stripping them silently would have been the defect
class of lessons §4 in a new medium. Each got a glyph, read off `palette.mono`, in the
columns it already had where that was possible: a list popup's `› ` (ratatui's own
`highlight_symbol`, through `ui::mark_selected`), `[😀]` in the emoji cell's four columns,
`[Tab]` for the padding of ` Tab `, `●` among `○` in the chat list, `(title)` for a chat that
is only context, `<chat://…>` for an address that resolves, the word *command* in the input
box's title, and the markdown markers the parser takes off — `**`, `*`, `~~`, the backtick —
put back. Struck-out text that read as stated would have said the opposite of what was
written. Every other mode draws what it drew: the drift gate over the committed dumps stayed
green through the whole stage, and no screenshot was regenerated.

**Three places wrap ahead of the feed**, so that a prefix can be on every row
(`wrap::wrap_hanging`): a thought and the compaction summary on their `│ ` gutter
(`push_gutter_line`), and a quote on its `> ` (`markdown::Writer::finish`). Muted italic was
what told a wrapped row of a thought from the reply under it. The quote is wrapped over the
finished list of lines, by index, last to first — which holds because in this mode nothing
re-lays the lines out: `pad_code_block`, the one thing that does, squares off a background
the mode does not have and is not called.

**Beyond the list**: keycaps are `[Enter]` instead of a pill (a key and its description were
told apart by the number of spaces between them); the feed's rail says whose row it is by
shape — `▌` user, `║` assistant, `│` system and notes, `█` the message a jump landed on —
since its colour was all that said it once the header had scrolled away.

**`NO_COLOR`.** `ThemeMode::for_environment` (set to anything but an empty string →
monochrome), recorded once at start-up in a process-wide `OnceLock`
(`config::set_environment_mode`, from `launch_tui`, so the demo honours it too).
`InterfaceSettings::mode()` resolves "not chosen" against it and `set_mode()` stores a mode
equal to it as absence — so under the variable `system` is a choice and is written, and `Del`
on the row goes back to following the environment. The tests take `mode_under`/
`set_mode_under`: a `OnceLock` cannot hold two values in one test binary, and a suite that
read the real environment would pass or fail by the shell it was run from.

**Found by the live check: the variable was never being ignored.** The probe's control arm —
with `NO_COLOR=1`, choose `system` in settings, the frame must be coloured — came back with
two colour pairs where that screen has six. crossterm honours `NO_COLOR` on its own
(`Colored::ansi_color_disabled`): it writes no colour, and `SetColors` becomes `ESC[;m`, a
reset of every attribute. ratatui's backend sets a cell's attributes before its colours, so
under the variable the app had been drawing with no colour **and** without whichever bold
shared a cell with a colour change — on the settings screen the group headers kept theirs
(same colour as the border before them, no colour change) and the active section's title
lost it — with nothing in their place. The roadmap had carried "`NO_COLOR` is ignored" since
the public-release audit. Fix: the colour mode decides what crossterm may write, per frame —
`force_color_output(!palette.mono)`, `app/runtime::set_colour_output`.

**Measured** (`tools/console_probe.py`, the new scenarios `mono` and `no-color`; the inbox
console host of Windows 11 Pro 26200, `mindfork demo`, 3600 cells). In the monochrome mode
every cell carries the console's default attributes — on the settings screen, the chat, under
the help dialog and the emoji picker (44 wide glyphs) — and two characters selected in the
input box are the only reverse video on the screen, gone again with the selection. With
`NO_COLOR=1` the very first frame is bare and the settings row reads `monochrome`; with
`system` chosen there the frame has its six colour pairs — **two before the fix**. `NO_COLOR=`
(empty) and no variable at all both start coloured. The control for the finding, the build
before this stage on the same settings screen: six colour pairs and 19 bold cells without the
variable, no colour and 10 bold cells with it. The probe's own first run failed on exactly 44
cells — the console marks the *leading* half of a wide glyph too (`0x0100`), which a check
for "default attributes" has to mask along with the trailing one. Both stage 1 scenarios were
run again and read as before.

**Left open** (plan §9.5): a search for a word that a marker splits finds nothing in this
mode (the feed matches rendered text, and `mar**ker**` does not contain `marker`); the hanging
gutter is the monochrome mode's only, though every mode could have it — that changes the wrap
of those rows everywhere and is a decision for the eye.

**Tests**: 3534 unit tests green, 202 ignored (+41). 65 mutants, every one killed — two only
after tests were written for them (a marker that did not open its own line, reachable only
next to a block formula or in a tight list item after a code block; the quoted lines wrapped
first to last, visible only with two quoted paragraphs that both wrap). The mutation run
itself is the other lesson of the stage: stopped for being slow, the rewrite-and-restore script
left `paint_canvas` where `finish_frame` had been; the rest were run switched at run time
behind `crate::mutant(N)`, built once (lessons §2).


### Post-M9: colour modes — themes of the user's own (done)

Stage 3 of the colour-modes track ([docs/history/theme-modes.md](../history/theme-modes.md) §10), branch
`feat/theme-modes-user-themes`; stages 1 and 2 were merged as PR 634 and PR 635. Fork D of
the plan is this stage's, decided by the user on 2026-09-27: a theme that names only some
roles gets the rest fitted to the contrast floors, and a colour it names is never altered.
With it the track is done.

**A theme is a file, `data/themes/<name>.json`** — flat JSON, a colour per role, `#rrggbb`,
only `canvas` required. The shape is the external locales' (`shared/i18n.rs`): scanned once at
start-up into a process-wide registry, a file that is not a theme reported and skipped, the
rest still loading. `Palette::full(name)` asks the registry after the built-in names, and
nothing downstream knows where a palette came from — the pass paints a user's canvas as it
paints `dark`'s. The built-in names are **taken**: `dark.json` is reported and skipped, where a
locale file of a built-in code overrides it. A locale override changes words; a `dark` that a
file could replace would make "the `dark` theme" — in a bug report, in the manual — mean
something else on every machine that has such a file.

**The palette's colours are listed once**, `user_theme::ROLES`: what a file's keys are read by,
what a report lists, what an export writes, and — through `text_roles()` — what the floor test
of the built-in palettes measures. `code_text` and `code_comment` became roles for this: they
were two greys picked by polarity inside the markdown renderer, right for the two canvases they
were tuned on. On Solarized's `#002b36` the comment grey is 4.35:1 on the canvas and 3.24:1 on
a selected row.

**The fit** (`oklab::fit`): a missing text role starts as the built-in theme's colour — `dark`
for a dark canvas, `light` for a light one, by which of white and black stands out more — and
is moved along OKLab lightness, hue and chroma kept, in steps of 0.002, to the first value
that clears its floor on the canvas and on the backdrop. A colour that clears is not touched:
on the built-in canvases the fit moves nothing, which a test holds. It is the arithmetic the
built-in palettes were retuned with by hand in stage 1, and
`the_fit_finds_what_the_built_in_palettes_were_retuned_to` checks that it finds those colours
— five of them, each within two steps of a channel.

**Out of gamut, the chroma gives way.** The first version clipped the channels, as the
hand-retuning script had. A saturated blue at lightness 1 then came out `#8eefff`, not white:
a tint kept at the top of the scale, and with it a ceiling on the contrast a fit can reach —
invisible while every colour fitted was a grey or near one. `Oklab::to_rgb` now finds the
largest share of the chroma that is in gamut, so lightness holds and the ends of the scale are
white and black.

**Where the stage departs from the letter of fork D**: the two roles that are not text. The
fork says a missing role is "moved along lightness until it clears the floors", and the
selection backdrop and the plain border have no floor (a backdrop at 3:1 leaves no room for
4.5:1 text on it) — so the rule leaves them exactly where the built-in theme has them. The
dark theme's backdrop on Solarized's base: **1.04:1**, a selected row that cannot be seen.
They keep the built-in theme's *distance* from its canvas instead — the user's canvas, moved
in lightness by as much, in its own hue: 1.34:1 there, where the built-in pair is 1.22:1. The
backdrop is settled first, named or derived, because every text role is fitted against it.

**What the fit did is a value**, `ThemeReport`: per role the colour, where it came from
(named, built-in as it was, fitted, derived), its contrast on each ground, its floor, whether
it clears. The start-up log gets one line per theme that has something to say;
**`mindfork themes check [NAME|FILE]`** prints the table and exits with `1` — the loop for
whoever writes a theme, without starting the app. **`mindfork themes export NAME -o FILE`**
writes a theme whole; an exported built-in theme read back is that theme exactly. The export
is written by hand rather than through a JSON map, which sorts its keys and would put `accent`
before the canvas everything else is chosen for.

**Tests cannot set a process-wide `OnceLock` twice**, and a registry set once for the test
binary would show every settings test the same user themes — the row's options are asserted
exactly. The seam is `user_theme::with_registry`, a thread-local override `registry()`
consults first (test-only): the harness runs each test on a thread of its own, so a test sees
the themes it brought and no other does. Rejected: threading a registry through
`Palette::for_interface` and the settings screen — the settings rows are `fn` pointers over
`AppConfig`, with no screen state to carry one.

**Around it**: `themes/` joined the backup's one list of directories (packed, cleared on
restore, restored); `Paths::ensure_dirs` creates it, empty; PRIVACY.md names it.

**Measured** (`tools/console_probe.py --scenario user-theme`, the inbox console host of
Windows 11 Pro 26200): a copy of the binary started with `data/themes/probe.json` holding
`{"canvas": "#f4ecd8"}` and the settings naming it — 3600 of 3600 cells off the console's own
background in the first frame and on the settings screen, whose Theme row reads `probe`; the
log has one line, for the `broken.json` put next to it, and none for the theme. The control,
the same run with the file taken away: all 3600 cells on the dark canvas, the row still
reading `probe`. This is the one part no unit test reaches — that `launch_tui` reads the
directory before the first palette is built. The probe's own check had to change on the way:
"every cell is the canvas's colour" is true of the light theme, whose backdrop reads as white
too, and false of a sepia one, whose backdrop comes back as yellow.

**Left open** (plan §10.6): a theme file is read at start-up only; a theme for the system
mode, where the app cannot know the background it would be held against; other tools' theme
formats; syntax colours of their own. The track's plan moves to `docs/history/` next, in a
branch of its own.

**Tests**: 3578 unit tests green, 202 ignored (+44). 36 mutants, every one killed — one only
after a test was written for it: the direction a fit tries first, which decides nothing unless
a floor can be cleared both ways, as it can on a ground in the middle of the scale (black on
mid grey is 5.3:1, white 3.9:1). Run switched at run time behind `crate::mutant(N)`, built
once, the tree fingerprinted before and after (lessons §2). All five scenarios of the console
probe pass on this build.

### Post-M9: a window too small for the frame says so (done)

Stage 1 of the small-terminal track
([docs/research/small-terminal.md](../research/small-terminal.md); branch
`feat/small-terminal-floor`). Reported with three screenshots of 0.13.0 in Windows Terminal:
the chat at 57×5 with the input's prompt standing on the status bar, the settings at 45×6,
the chat list at 45×2. The forks were decided by the user on 2026-09-30, each at the
recommendation — the chat sheds its chrome (stage 2), only quit under the placeholder,
bounded footers (stage 3), a minimum per screen. This stage is the floor under all of it:
**no frame is drawn with parts missing**.

**What the research measured first**, through the real `compose_frame` on a `TestBackend`:
131 502 frames from 0×0 to 100×30 and not one panic — the defect was wrong frames, not
crashes — and three mechanisms behind all of them. The chat's rows were left to the layout
solver, which shortens whichever `Length` it likes when `[Min(3), Length, Length, Length]`
does not add up; `InputBox::render` drew its prompt at `Block::inner` of a box with no inner
row, which is a rectangle on the row **below** the box; and the other screens' footers wrap
and never shed (13 rows of legend on a 57-column `ru` chat list). Found on the way and not
about tiny windows at all: the tool confirmation's key legend is 69 columns in `ru`, so in
any narrower window the key that runs the call was cut off at the border's corner.

**What was built.**

- **A minimum per layer, and a notice below it.** `shared::ui::MinSize`; every screen has a
  `min_size`, and the chat's counts the popup open over it (`ChatScreen::popup_needs`).
  `app/runtime::too_small` takes the larger of the active screen's and the help dialog's;
  `compose_frame` draws `ui::render_too_small` instead of the frame — the size the window
  is, the one it needs, the keys that work; a line that does not fit is left out, never cut
  — and returns which keys it named. The numbers are in the research §7.1: the chat 20×9,
  which is the layout at its tallest and is pinned to that sum by a `const` assert.
- **The keys under the notice** (`route_batch`, split off the tick that reads the terminal
  so that it has a test): a quit key quits; everything else is dropped.
- **The input box draws inside its rectangle**: no text cell — the border and nothing else,
  no cursor, no click map.
- **`Prompt`** — a modal question as tall as its wrapped text (`Paragraph::line_count`,
  ratatui's own wrap), its legend on the border while `legend_width` fits and the last
  lines of the body when it does not. The tool confirmation, the destructive confirmation
  and the changes screen's revert are all one; `confirm_popup` became `confirm_prompt`,
  because a screen now also has to say what window the question needs.
- **The pickers are never narrower than their legend**: the profile picker's was cut in
  every window under 82 columns, the `chat://` picker's under 70 in `ru` — a width that was
  a share of the window with a floor below the text it had to carry.
- **The feed's header is shared title-first** (`fit_header`, `FeedCaption`): the title is
  owed half the row or all of itself, and the caption sheds its context size, then itself.
- **The chat's rows are arithmetic** (`chat_areas`), the input box the one cut back.

**Decisions on the way.**

- **`Esc` under the notice — F2 refined, by the live run.** As decided, only quit worked.
  Then the console probe opened the settings in a 45×12 window — which fits the chat and
  not the settings' 46 columns — and the notice went up with no resize and no key to take
  it down: the way back was to enlarge the window or end the session. So one `Esc` a batch
  reaches the layer in front, **while there is one** (the help, a popup, a screen over the
  chat); it closes, declines or goes back and never confirms or sends. In a window too
  small for the chat itself nothing but quit works, as decided: `Esc` there would cancel a
  turn unseen. The notice's last line names whichever applies.
- **A minimum is a constant, or a function of the window's width — never of content.** The
  chat's 9 rows hold the banner and the status bar's second row whether or not they are
  up; an 8-row window therefore gets the notice although an idle chat would fit it. A
  minimum that followed them would flicker with every turn (lessons §5, the two
  alternating layouts). Stage 2 makes the number 3 and the question moot.
- **The other screens' minimums promise little until stage 3.** Their footers still wrap
  without shedding, so a panel at its minimum can be squeezed to the three rows
  `screen_chrome` guarantees. The gate holds those screens to a border with a row inside
  it and says why; stage 3 tightens it.
- **Seven legends, not every hint.** The `title_bottom` family — the keys that answer a
  popup — is made whole. The hints in an input box's *title* (the settings' editors) are
  left; what else stage 1 leaves is listed in the research §7.3, the cursor that blinks
  through the help dialog among it.

**The gate** (`app/runtime/small_window_tests.rs`): twenty states — every screen, every
popup of the chat, the chat at its tallest — at 459 window sizes, in both languages,
through `compose_frame`, one thread a state (1.8 s in a debug build). Each frame is the
notice (nothing of the screen on it, no cursor) or the screen whole (what the case names is
on it, the cursor inside the frame or hidden), and each state has to be seen both ways.

**Mutation**: 39 mutants behind `crate::mutant(N)`, built once a pass, the tree restored
from the saved text and checked clean after each of the four passes. 38 were killed at
once. One survived and was the most useful of them: the cap on the input box's rows could
be removed and nothing failed, because ratatui's solver happens to shorten that same
`Length` first — today, and its documentation calls the result of constraints that cannot
all hold "non-deterministic". A guard whose effect the library produces by itself is not
tested by anything; the cap became `chat_areas`, where the rows are arithmetic and the
same mutant is killed by two tests. Two guards no bundled locale can distinguish were not
mutated — the suggestion popup and the emoji picker are already wider than their `en` and
`ru` legends.

**Live run — GO.** `python tools/console_probe.py --scenario small-window` on the inbox
console host of Windows 11 Pro 26200, the debug build: 27 checks, all passed — the notice
at 57×5 with no key but `Ctrl+Q` doing anything, the chat whole at 57×9, and at 45×12 the
settings and the emoji picker putting the notice up and `Esc` bringing the chat back cell
for cell, the full repaint no unit test reaches. The probe learnt to start a console at a
size (`mode con` as its first command): a hidden console does not resize under the app.
Pure UI otherwise — no engine, no storage.

**Tests**: 3772 unit tests green, 236 ignored (+21). The screenshot dumps are
unchanged: nothing moves at the sizes they are taken at.

### Post-M9: the chat sheds its chrome one piece at a time (done)

Stage 2 of the small-terminal track
([docs/research/small-terminal.md](../research/small-terminal.md) §8; branch
`feat/small-terminal-ladder`). Stage 1 put a notice under the chat below 20×9; the user's
choice at fork F1 was (b), a chat that gives up its chrome in a fixed order and is drawn
down to three rows. The reported 57×5 — the window that had the input's prompt standing on
the status bar — is four rows of the conversation over `❯` now.

**The ladder** is one function of the window's height, `ChatChrome::at(rows)`: the status
bar's ceiling in rows (two from eleven rows, one from six, none below), whether the input
box has its border (from ten), whether the feed has (from eight). Nothing else in the chat
reads the height; `render` builds the rest from it — the input's `RenderOpts` before the
layout, since the rows a draft wraps into depend on the frame; `input_height` with its
border flag; `status_bar::height` with the ceiling; `chat_areas` with the feed's minimum;
the feed's `FeedFrame`. The order is the research's argument: the status row outlives both
borders, because its one row carries the engine's state and the turn's. What the shape
depends on is the window's rows alone — the draft and the banner still take theirs, but
the frame around them does not move with the token counter (§4.3 of the research; lessons
§5, "two alternating layouts are the noise"). Measured: a one-row draft keeps four rows of
the conversation at every step from ten rows down to five, and nothing changes from eleven
up — the screenshot dumps and their drift gate are untouched.

**Three widgets learnt to draw bare.** `InputBox` with `RenderOpts::bare`: its rows of
text behind the prompt, no border, no scrollbar, and the title — where there is one — as a
muted tag at the right end of the first row whose columns come off **every** row, so the
text wraps the same on each and `content_rows` measures the height the widget draws
(`RenderOpts::text_width` is the one function on both sides, the way `PROMPT_W` already
was). `MessageFeed` with `FeedFrame::Bare`: rows wrapped to the full width, no title, no
scrollbar — and the tail it follows is the last line of text rather than the separator row
under the last message, which in a four-row feed was a row of nothing. The impersonation
preview with `Preview::bare`: the bare box's shape, its spinner in the prompt column. What
a border's title said was placed or given up on one rule — nothing the user acts on may go
unsaid where something else can say it: the idle key hint and *generating… Esc cancel* are
given up (`F1` has the keys; the status bar says *generating* while it has a row), the
in-feed search's counter is the tag (`3/12`, `0/0` — a new key `ui.chat.search.tag`), the
monochrome mode's *command* word is the tag too. The table is research §8.2.

**The status bar within its rows, and the pill within the row.** `height` takes the
ceiling and `render` reads it off its area, so a one-row area gets a one-row bar — the
corner block one row deep, shedding to it, and the degenerate `F1` row below the pill does
not exist — never the top row of a two-row grid. The pill was stage 1's leftover: clipped
at the window's edge with no mark, and under 63 columns in `ru` the chip that fell off a
generating pill was the token counter, cut mid-number. It is fitted now at every height
(`fit_pill`): `state_spans` became `state_chips`, each chip carrying the join drawn before
it, and the pill is the longest prefix that ends inside the row — a prefix, so within a
turn chips leave from the tail one by one and none jumps left — with the chat chip alone
cut with a mark rather than left out. The room a shed chip leaves is a corner, which `F1`
takes. Truncating chips instead was rejected: a cut chip still reads as a number.

**The gate** states the ladder as the table it is — not read off `ChatChrome` — and holds
every chat frame to it at its height: the feed's border from eight rows, the input's `│❯`
from ten and `❯` below, the status bar under the input within the rows allowed, the cursor
on the input's rows. Twenty states × 459 sizes × two languages as before; the impersonation
case now also checks the spinner in the prompt column. The reported-windows test draws
the chat at 57×5 and the notice at 57×2 (`20×3`).

**Mutation**: 31 mutants behind `crate::mutant(N)`, built once, the tree restored from the
saved text — every threshold of the ladder, the feed's minimum, the bare draft's share,
the bar's ceiling in each of its three readers, the pill's prefix rule and its cut, each
bare form and its scrollbar, the tag's width and its drawing, the feed's tail, each
title's fate. 28 killed at once. Two survivors were tests owed and now written — a bare
box drawing a scrollbar (no border column, so the last column is text), a bare preview
without its spinner — and both are killed. The third was `height` clamping its result to
the ceiling `lines_within` already keeps: a guard no test could fail, removed (lessons §5).

**Live run — GO.** `python tools/console_probe.py --scenario small-window` on the inbox
console host of Windows 11 Pro 26200, the debug build: **57 checks, all passed** — the
notice at 57×2 with `20×3` and only quit; the reported 57×5 as four rows of the
conversation over `❯`, the row above the prompt text and not padding, a typed word landing
on the prompt's row (the demo chat carries a draft of several rows, and at five rows the
bare box is the one row the cursor is on); the ladder step by step at 57×10, ×9, ×8, ×7,
×6, each console started at its size; and 45×12 with the settings and the emoji picker as
in stage 1 — the picker's own minimum is what the notice names now (`46×6`), the chat's
nine rows no longer standing over it. `full-mode`, `mono` and `first-frame` re-run, all
pass. Pure UI — no engine, no storage.

**Tests**: 3781 unit tests green, 236 ignored (+9).

### Post-M9: the colour modes on a real Mac (done)

**Why.** Terminal.app has 24-bit colour only since macOS 26 (docs/research/macos.md
§4.5); how the RGB themes look on an older one was the question the rented day
kept for its last hour (§14.4).

**Measured.**
- **Terminal.app 470.2 on macOS 26** sets `COLORTERM=truecolor` and draws
  everything:
  - `full` in the dark and the light theme, the canvas painted, applied at once;
  - `mono`, and `NO_COLOR=1` starting in `mono`;
  - the box drawing, the diagram and `Mₖᵥ` clean.
- **Terminal.app 455.1 on macOS 15** sets no `COLORTERM`:
  - **`full` is unreadable.** The canvas is not painted, so the dark theme's
    light text sits on white, and the bottom row comes out bright green, an
    RGB sequence's numbers read as attributes.
  - `system`, the default, is fine.
- **Small windows:** 24×6 keeps the feed, the input and the status row. At
  20×2 (Terminal.app narrows no further than 20 columns) the notice reads *needs
  20×3*, and Ctrl+Q quits.

**Next.** Defect D2: the 256-colour pass §4.5 named, taken where
`TERM_PROGRAM=Apple_Terminal` comes without `COLORTERM=truecolor`. Until then
install.md says to keep `system` there.

### Post-M9: Terminal.app before macOS 26 gets its 256 colours (done)

**Symptom.** On the rented Mac (docs/research/macos.md §14.4, defect D2),
Terminal 455.1 on macOS 15 drew the `full` mode unreadable. The canvas was never
painted, the dark theme's light text sat on white, and the bottom row came out
bright green `(0,162,10)`: an RGB sequence's numbers read as plain attributes.
That Terminal sets no `COLORTERM`; Terminal on macOS 26 sets `truecolor`.

**Fix.** `shared/colour_depth.rs`:
- `ColourDepth::for_environment` names `Ansi256` for `TERM_PROGRAM=Apple_Terminal`
  without `COLORTERM=truecolor`/`24bit`, and `TrueColour` everywhere else. It
  is read once in `main` and set process-wide, like `NO_COLOR`'s mode.
- `nearest_256` picks the nearer of the 6×6×6 cube's colour and the grey ramp's.
  The first 16 are never chosen, since a terminal's theme redefines them.
- `reduce` is the last pass of `ui::finish_frame`, after the canvas and the
  monochrome strip, so every mode and theme and every colour a widget, the logo
  or highlighted code brought goes out as an index.
- `ui::set_background` sends the canvas erase as `48;5;n`, so the cells a frame
  never writes agree with the ones it does.

**Decisions.**
- **A narrow rule.** "No `COLORTERM`, no RGB" would take colour from terminals
  that draw RGB without saying so, Windows' console host among them.
  `COLORTERM=truecolor` turns the pass off.
- **A pass, not a palette.** The themes stay RGB, and nothing is stored.
- **What is not covered.** Over SSH, `TERM_PROGRAM` does not travel, so a
  remote mindfork in an old Terminal.app still sends RGB.

**Live** on the host's macOS 15 (Terminal 455.1), the branch's build:
- The demo's `full` dark: canvas `(18,18,18)` (index 233), the footer
  `(31,31,31)`, the table headers coloured, no green row.
- `full` light: canvas white, headers purple.
- **Control:** the same build with `COLORTERM=truecolor` (so RGB) gave back
  the defect: canvas `(255,255,255)`, footer `(0,162,10)`.

**Tests:** +7 (6 in `colour_depth`, 1 in `ui`). **3986 unit tests green, 257
`#[ignore]`**; fmt and clippy are clean.

### Post-M9: the background of an unhighlighted code block is a setting (done)

**Why.** The owner's review of the animated demo: the flowchart streams in as its
source until its block closes, and an unhighlighted code block was always drawn in
reverse video — so the reel showed a bright block of mermaid source that a moment
later became a diagram with no background. Asked for: a setting with a normal and
an inverted background, inverted for the app's users by default, normal for the
reel (docs/research/demo-reel.md §10).

**What.**
- `interface.code_block_background` (`shared/config.rs::CodeBlockBackground`):
  `inverted` (default) or `normal`. Read by `lenient_code_block_background`, the
  `theme_mode` shape — a value a newer version adds reads as `inverted` with a line
  in the log instead of failing the file (lessons §8: a setting that may grow is
  lenient from its first release), so no schema step.
- The renderer (`shared/markdown`): `RenderOpts::code_block_background`, its
  `Default` the inverted one, so every caller that does not choose draws what it
  drew. `Writer::plain_code_style` gives the normal background `code_text` — the
  colour a highlighted block gives text no scope claims — and
  `plain_code_has_background` decides `pad_code_block` for both roads to the look
  (an unknown language, a mermaid block shown as its source). No rectangle, no
  padding: a normal block's rows are its source's.
- The feed threads it like `render_mermaid` — a field, a setter the chat screen
  calls from `set_settings`, a member of the cache key — and the user's message
  takes it too (its `opts` are the feed's).
- Settings → Interface → Appearance, *Code block background*, after *Mermaid
  diagrams*; `en` and `ru`. Its hint is 287 characters (`ru` 293) against the
  tallest one's 694 (`sub_background`, `ru` 758), so the panel does not grow.
- The reel: `CODE_BACKGROUND = Normal`, given to the director; `reel` is `play`
  with it. The stills keep the default — none holds an unhighlighted block.

**Decisions.**
- **A choice of two values, not a switch** — the owner named the two; a
  `Choice` row says which it is (`‹ inverted ›`), where a toggle would say only
  `[x]` against a label that has to carry the meaning.
- **`normal` is the highlighted block's look**, not the tool card's `palette.text`:
  the point is that a block with no grammar reads like one with a grammar and no
  colours.
- **The monochrome mode is untouched** — it had no background to choose already.

**Live.** `mindfork demo` in a hidden console (`tools/console_probe.py`'s
`Session`): a fenced block with no language, typed and sent — its three rows
reversed; Settings → Interface, the row cycled to `normal`, `Esc` twice — the same
three rows with no reversed cell, at once; exit 0. The row and its hint read
whole at 120×30. The reels rendered and looked at frame by frame: the source
streams in like the `bash` block above it, and the diagram replaces it without a
flash.

**Screenshots.** The four `settings-*` dumps move by the Interface section's
field count (17 → 18) and nothing else; the old dumps re-rendered byte-identical
first (8/8), then the four PNGs and SVGs regenerated.

**Mutation check.** 12 mutants behind a run-time switch, one build: the normal
style replaced by the reverse, the padding decided without the setting (twice),
the option not handed to the writer, the feed's options and its cache key
dropping it, the chat screen not threading it, the reel's constant, the lenient
reader's fallback, the settings cycle, the code colour — all 12 killed, each by
the test written for it; the chat screen's threading only by the reel's test, the
one that goes through `set_settings`.

**Tests:** +10 (3 in `config`, 4 in `markdown::writer`, 1 each in
`message_feed`, the settings screen and `demo_reel`). **4031 unit tests green,
260 `#[ignore]`**; fmt and clippy are clean. A live run against an engine is not
needed — a renderer setting, no engine, memory or tool path.

### Post-M9: the token counter moves to the feed's bottom border, its notes become settings (done)

**Why.** The owner's screenshot (2026-10-19): `tokens: 14587 (reasoning 10 · cache
91%)` was the widest chip in the status pill — a third of a 120-column row — and,
mid-turn, the reason the corner block shed its hints. Asked for: the counter on the
feed's frame at the bottom right corner (the top right already holds the model), and
the reasoning and cache notes switchable, both on by default.

**What.**
- `widgets/token_counter.rs` — one `TokenCounter` (the turn's figures, `generating`,
  and `CounterNotes`) for both places that draw it: `forms` gives the full form and
  the bare total (the notes are what a narrow row gives up), `style` is accent while
  the turn runs and muted after. The text, `cache_share` and their tests moved here
  from `status_bar.rs`; the bundle keys stay `ui.status.tokens*`.
- The feed: `FeedFrame::Bordered` carries `counter`; `render_border` puts it in a
  right-aligned `title_bottom`, fitted by `fit_counter` (whole, then without notes,
  then not at all — never a cut number). The scrollbar is drawn on the right border
  with the corner rows excluded, so the two never meet. `render_border` lost its
  unused `&self` to stay within clippy's argument count.
- The status bar: the five counter fields of `StatusModel` became
  `counter: Option<TokenCounter>`, which the pill draws when handed one.
- The chat screen: `ChatScreen::token_counter` assembles it once per call, reading
  the notes from the settings snapshot (`CounterNotes::default` before it arrives);
  `status_model` takes the frame's `ChatChrome` and hands the pill the counter only
  under a chrome with no feed border — six and seven rows (spec §11.1.1). One or the
  other carries it, never both.
- `interface.show_reasoning_tokens`, `interface.show_cache_share` — booleans,
  `#[serde(default)]` true, so an old file reads both on and an older binary ignores
  them; no schema step. Settings → Interface → Appearance, after *Model name in the
  feed*; `en` and `ru`.

**Decisions** (the owner asked for the outcome; the forks were small and were taken
by the agent, recorded here).
- **Two toggles, not one** — the request named both notes; one each costs a row and
  lets a reader who watches the cache keep it without the reasoning.
- **A bare feed hands the counter to the pill** rather than losing it: at six and
  seven rows the bar still has its row, and the counter was there before.
- **Narrow: notes first, then the counter** — the caption's rule on the other border
  (`fit_header`), with the row to itself, so nothing is owed a share.
- **Nothing else moved**: the counter keeps its words, its `~` and its colours.

**Live.** `mindfork demo` in a hidden console (`tools/console_probe.py`'s `Session`,
a scratch script): at 120×30 the demo reply's `tokens: 512 (reasoning 16)` stands
once, on the feed's bottom border above the input box, with no counter in the status
bar; *Reasoning in the token counter* toggled off in Settings → Interface — the
border reads `tokens: 512`, and back on; at 120×7 the feed is bare and the counter
is in the status bar, once; exit 0 both times — 12/12 checks. The rendered frames
read by eye at 120×20, 120×7 and 40×14 (the 40-column border shows `tokens: 14587`
without its notes). In Windows Terminal the owner saw it mid-turn on a real
`gpt-6.1-sol` chat — `tokens: 14646 (reasoning 15 · cache 0%)` bright on the
feed's corner, the status bar back to six hints beside the pill — and approved
it (2026-10-19).

**Screenshots.** The four `settings-*` dumps move by the Interface section's field
count (18 → 20) and nothing else — the chat still shows no counter at rest; the old
dumps re-rendered byte-identical first (8/8), then the PNGs and SVGs regenerated.

**Mutation check.** 14 mutants behind a run-time switch, one build: each note
ignoring its setting, the settings read into the wrong note, no narrow form, the
style inverted, the fit ignoring its padding, the border or the pill never drawing
it, the pill always carrying it, the screen handing the border none or ignoring the
settings, the cache default off, the cache row flipping the reasoning setting or
showing the wrong state — all 14 killed. The swapped-notes mutant was found
uncovered before the run, and a test was written for it first.

**Tests:** +5 net (+5 `token_counter`, +1 each in `message_feed`, the chat screen
and the settings screen; four counter tests left `status_bar` with the code and one
pill test took their place). **4103 unit tests green, 279 `#[ignore]`**; fmt and
clippy are clean. A live run against an engine is not needed — a rendering and
settings change, no engine, memory or tool path.

### Post-M9: the hero screenshot shows the token counter in its place (done)

The counter moved to the feed's bottom border (the entry above), and the owner asked for
the screenshots to show it. They could not: the hero shot activates the showcase chat
and runs no turn, and activation clears the counter, so neither the status bar nor the
border had ever carried it in a screenshot. That is why the move left the chat dumps
alone and the drift gate green — only the four `settings-*` dumps moved, by a field
count. The animated demo plays a turn and shows the counter; it is drawn from each
release's tag by `release.yml`.

- **The hero now shows the chat after its last reply.** `ChatScreen::show_finished_turn_usage`
  (`#[cfg(test)]`) sets the figures a finished turn keeps, and `demo_shots::chat_frame`
  passes the fixture's: a conversation of 9 184 tokens, a reply of 612 with 48 of
  reasoning, 8 960 read from the cache. The border reads `tokens: 9796 (reasoning 48 ·
  cache 97%)`, muted, at its right corner.
- **Pinned** by `the_hero_shows_the_counter_on_the_feeds_bottom_border`: on the row above
  the input box, and not in the status bar.
- **The images**: the committed `chat-*` dumps re-rendered byte-identical first (4 of 4,
  PNG and SVG), then the two regenerated with the four images. The other screens did not
  move.

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan`, `link_check`,
`doc_index_check` clean. A screenshot-fixture change: no live run.

### Post-M9: notifications for someone not looking — companion stage 3, C5 (a) (done)

**What.** The second half of the companion track's stage 3
([docs/research/companion-platform.md](../research/companion-platform.md) C5 (a),
§9; spec §11.12), stacked on the follow-ups: a companion with *Notify me* on
(`companion.notify`, off by default) makes itself known when it writes unasked and
the person is not looking — a terminal escape the terminal turns into a desktop
notification, the bell, and a push to a ntfy topic. The owner's F6 (a):
notifications now, the messenger bridge a track of its own.

**When.** A woken turn's reply that landed while the terminal is not known to be in
focus, and a follow-up come due in a conversation the person is not in, whatever
the focus. The runtime now asks for focus reports (`EnableFocusChange`, lifted on
exit and in the panic hook) and passes them on (`AppCommand::TerminalFocus`); a
terminal that never reports leaves the person "not looking" — one notification too
many beats one missed, and the feature is opt-in and its triggers capped.

**Key decisions (the agent's, inside F6 (a)).**
- **One escape, never two**: OSC 777 by default — Ghostty, WezTerm, foot,
  rxvt-unicode (not as shipped — a later entry), and Windows Terminal (read here as "since its June 2026 change",
  [microsoft/terminal#7718](https://github.com/microsoft/terminal/issues/7718); in
  fact from Preview 1.26 and opt-in — the next entry) — or OSC 9 for iTerm2 and kitty
  (kitty shows OSC 777 too, and better — a later entry). A
  terminal that knows both would show two. OSC 9's text leads with the title, so
  it never begins with a digit that Windows Terminal would read as a ConEmu
  sub-command.
- **The bell is on by default**: inside tmux an escape needs `allow-passthrough on`
  (`all`, in fact — the entry on tmux below; wrapped in DCS passthrough as OSC 52's is), while the bell is marked on the
  window and passed on with no setting — the pod-in-tmux case this audience lives in.
- **ntfy, with the token in the key store** (`SecretKey::NtfyToken`): a `POST` of the
  body, the title in the `title` query parameter (UTF-8 where a header is not),
  15-second timeout, a failure logged and told once a session.
- **Only who wrote and where, by default** (`with_text` off): a public topic is
  readable by whoever knows its name, and the settings say so before a topic is set.
- **Settings once, switch per profile**: how a notification travels is the person's
  (settings → *Interface* → *Notifications*, `settings.json` → `notifications`);
  whether a companion sends one is the profile's, like every companion feature.
  `NotifyEscape` is read leniently (a newer value reads as the default) and is in
  the stored-enum ledger at schema 7, having arrived with a field of its own.

**Measured.** No model reads anything new, so there is no probe and no live smoke:
the bytes are pinned by tests, and a push by a listener of the tests' own — no
outside service was posted to. What a terminal does with the bytes was checked on
the one at hand: the Windows console, with VT processing on as the app runs it,
showed nothing of OSC 777, OSC 9, the bell or the tmux-wrapped form; with VT
processing off it prints them — not a state the app is in. Whether a desktop
notification appears in Windows Terminal, WezTerm or a tmux on a pod is a look for
a person.

**Tests.** The escapes' exact bytes (OSC 777, OSC 9, off with and without the bell,
the tmux wrap, fields cleaned and cut), the lenient read, the push URL, the push
itself and a refused one against a local listener; the orchestrator — a woken reply
notifies with no focus report, sends nothing in focus or with the switch off, a
follow-up waiting elsewhere notifies in focus, and a push reaches the topic with its
title and, when asked, the words; focus events reach the orchestrator; the
settings rows (the escape cycles, the bell and the words toggle, the topic is text,
the token a secret that never reaches the config). Screenshot dumps
`settings-model-*`/`settings-tools-*` regenerated.

**Gates**: 4199 unit tests green, 289 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check` clean. No live run:
nothing a model reads changed (above).

### Post-M9: Windows Terminal shows OSC 777 only from Preview 1.26, opt-in — a correction (done)

**What.** The owner's first look at *Notify me*, the day it merged: a follow-up came
due in a conversation left open, the woken reply landed — and Windows Terminal, its
window minimized, showed no notification. The previous entry had read OSC 777 support
off the closed issue ([microsoft/terminal#7718](https://github.com/microsoft/terminal/issues/7718),
merged in June by [#20012](https://github.com/microsoft/terminal/pull/20012)); the
releases say otherwise. It ships first in **Windows Terminal Preview 1.26.2734.0**
(2026-10-02), **off by default** — `compatibility.allowOSC777` in a profile turns it
on, after a bug bash asked for that — with, beside it, `"bellStyle": "notification"`
for a desktop notification on the bell. Stable 1.25.2733.0 and the 1.24.12741.0 on
this machine have neither. The app sent the right bytes to a terminal that does not
read them.

**Measured.** The rest of the path, in a real Windows Terminal 1.24 window (a probe
reading input the way crossterm 0.29 does — raw mode, `CSI ? 1004 h`, console records —
while a script minimized and restored the window): a focus-in record at start,
**focus lost** 4.1 s in as the window minimized, **focus gained** as it came back. So
the conversation-in-a-minimized-window case is "not looking", as designed; crossterm
turns those records into `FocusGained`/`FocusLost`. The log of the owner's run has
`follow-ups delivered` at 21:27:00Z and nothing after it about a notification,
because nothing logged one.

**Changed.**
- Every claim corrected: spec §11.12, the manual, the CHANGELOG's unreleased entry,
  the escape's settings hint (en, ru), `shared::notify`'s docs, the research's C5
  line. Each names Preview 1.26 and the profile setting, and says 1.24 and 1.25
  ignore it.
- **The bell, for Windows Terminal as it is**: the manual, the spec and the bell's
  hint say `"bellStyle": "all"` (or `"taskbar"`) flashes the taskbar button — a sign
  that stays on a minimized window, in every version; the default only plays a sound.
- **The log says what left**: `notification sent` (kind, escape, bell, whether a
  push, the focus as known) and `notification held: the person is looking`; a focus
  change at debug. The next "nothing appeared" is read from the log.

**Measured on Preview 1.26** (installed beside the stable one at the owner's
go-ahead: the release's `msixbundle`, Microsoft-signed; the shared `wt` alias still
opens 1.24). The same probe, the window minimized, wrote the app's own bytes — OSC
777 with the ru locale's title and body, then the bell — and a script captured the
corner where Windows shows a toast; Windows' notification store was read back for
the terminal's entries only. Four arms:

| `allowOSC777` | `bellStyle` | Toast |
|---|---|---|
| unset (default) | default | none — the control |
| `true` | default | **the title and body as sent** — the ru locale's *Companion · mindfork* / *Wrote to you in «probe B»*, Cyrillic intact |
| unset | `notification` | "Windows Terminal Preview" / "Activity in tab "mf-notify-C"" |
| `true` | `notification` | one — the escape's; the bell's is not added |

So on Windows Terminal the escape is the notification worth turning on, and the bell
as a notification says only which tab; the docs say both. Preview is left with
`compatibility.allowOSC777` on in its profile defaults.

**The log, tested.** `notification sent` and `notification held` are asserted by a
test that captures the orchestrator's log on its own thread (a woken reply with no
focus report: `kind="reply" escape="osc777" bell=true push=false focused=None`; in
focus with the conversation open: held, and the focus report at debug). Each of the
three lines removed in turn turns the test red. It came out of SonarCloud's coverage
gate: a field of a `tracing` call is evaluated only when something listens, so the
log lines were uncovered until a test listened. The test passed alone and read an
empty log beside the module's other tests: with one scoped subscriber alive, `tracing`
lets the first thread to reach a line decide for all, and theirs had none. A second
subscriber kept alive fixes it (lessons §2); the module ran green five times in a row
with it, red on the first run without.

**Gates**: 4200 unit tests green, 289 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check` clean; no screenshot
dump holds either hint. No live run: nothing a model reads changed.

### Post-M9: inside tmux a notification needs `allow-passthrough all` — WezTerm, Ghostty and tmux measured (done)

**What.** The owner asked for the look the stage had left open — the Linux terminals
and tmux — in Docker on this machine. An image from `archlinux:base` and Arch's own
packages: Xvfb, openbox, a session bus, dunst as the notification service; WezTerm
20260716-195552, Ghostty 1.3.1, tmux 3.8. A probe in each terminal reads input as
crossterm does (raw mode, `CSI ? 1004 h`) and, on a trigger, writes the app's own
bytes — `notify::sequence`: OSC 777 with the ru locale's title and body, then the
bell, wrapped in DCS passthrough when `$TMUX` is set. Kept per arm: `dbus-monitor`
on `org.freedesktop.Notifications`, a screenshot, the probe's focus log. tmux was
also read on the wire: a pty playing the outer terminal recorded what tmux forwards.

**Measured — the terminals.** Both hand the escape to the notification service with
the title and body as sent, Cyrillic intact, in every window state; neither holds it
back while focused — the app does that itself (spec §11.12).

| Terminal | Its window | `Notify` calls | Focus report to the app |
|---|---|---|---|
| WezTerm | another window active | 1 | lost |
| WezTerm | focused | 1 | none (stays focused) |
| WezTerm | minimized | 1 | lost |
| Ghostty | another window active | 1 | lost |
| Ghostty | focused | 1 | none (stays focused) |
| Ghostty | minimized | 1 | lost |

**Measured — tmux 3.8**, every row on the wire, the last three also in WezTerm and
in Ghostty with the same result:

| `~/.tmux.conf` | The app's tmux window | Escape forwarded | Bell | Focus report |
|---|---|---|---|---|
| nothing | on screen | no | yes, the window marked `!` | none |
| `allow-passthrough on`, `focus-events on` (what the docs advised) | on screen | yes | yes | lost with the terminal's focus |
| the same | **another tmux window on screen** | **no — zero `Notify`** | yes | lost on the switch |
| `allow-passthrough all`, `focus-events on` | another tmux window on screen | yes | yes | lost on the switch |

The app did its part in every row: it learned the person was not looking and wrote
the wrapped escape. tmux dropped it — `on` passes a passthrough from a pane on screen
only, `all` from any — and a person in another tmux window is exactly who a
notification is for. The advice had been checked against the visible pane, the
state that is easiest to set up.

**Changed.** Docs only: the manual (§3), install.md's pod-in-tmux paragraph, spec
§11.12 (with both measurements), the escape's settings hint (en, ru),
`shared::notify`'s docs, the CHANGELOG's unreleased entry and the research's C5 line
now say `allow-passthrough all`, and why not `on`. The bell's role stands, measured:
tmux passes it on with no setting. A lesson in §3.

**Not done.** foot and rxvt-unicode (OSC 777) and kitty (OSC 9) were not run, nor a
Wayland session (run next, at the owner's ask — the following entry); the probe's bytes are the app's by construction, not by a run of the
app. The image (`mf-notify-lx`, 2.8 GB) and its scripts stayed outside the repository.

**Gates**: 4200 unit tests green, 289 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check` clean; no screenshot
dump holds the hint. No live run: nothing a model reads changed.

### Post-M9: kitty, foot, rxvt-unicode and a Wayland session — the rest of the terminals measured (done)

**What.** The owner asked to close the direction: foot, rxvt-unicode, kitty (OSC 9)
and a Wayland session. The same stand grew a layer — foot 1.28.0, rxvt-unicode 9.31,
kitty 0.49.2, sway 1.12 with grim, wtype, from Arch's repos — and a second driver: sway
on its headless backend (pixman, no XWayland, `--cap-add SYS_NICE`, which its binary's
file capability needs inside a container), focus moved with `swaymsg`, a window hidden
in the scratchpad, `grim` for the screenshot. The same probe now writes either escape,
each the app's bytes. Every negative arm ran beside a positive control in the same
container.

**The stand's own trap.** The headless backend has no input devices, so its seat has
no keyboard and no window ever gets keyboard focus: foot reported "focus out" at
start and never "in", and showed a notification in its "focused" arm — a terminal
that thinks it is never focused. A virtual keyboard held open (`wtype -s 3600000`)
gives the seat one; from then on foot reported in and out on every move, and held
the focused arm's notification, as its setting says. The arms before that fix were
thrown away.

**Measured — the escapes**, one `Notify` per arm on the session bus or none:

| Terminal | Display | OSC 777 | OSC 9 | Focused window |
|---|---|---|---|---|
| WezTerm 20260716 | X11, Wayland | title and body as sent | one line, as the title | shown |
| Ghostty 1.3.1 | X11, Wayland | title and body as sent | one line, under "Ghostty" | shown |
| kitty 0.49.2 | X11, Wayland | title and body as sent | one line, as the title | shown |
| foot 1.28.0 | Wayland | title and body as sent | one line, as the title | **held** (`inhibit-when-focused`) |
| rxvt-unicode 9.31 | X11 | **none** | **none** | — |

Every OSC 777 "shown" held for an unfocused, a focused and a minimized (X11) or
hidden (Wayland) window alike; OSC 9 ran unfocused in each, and kitty's in all three. Through tmux with `allow-passthrough all`, the app's tmux
window not on screen: kitty showed it (X11 with either escape, Wayland with OSC 777);
foot held it,
its own window being focused, and with `-o desktop-notifications.inhibit-when-focused=no`
showed it.

**rxvt-unicode.** It took both escapes in silence: nothing drawn, nothing on the bus,
the focus reports working. OSC 777 is the number its perl extensions answer to, and
of the 25 it ships none handles `notify` — the escape is named after urxvt without
urxvt showing it. Its `bell-command` extension can turn the bell into a notification:
given with `-xrm`, it never fired, not even for `touch`; a probe extension of our own
proved the bell reaches the perl hook; in `~/.Xdefaults`
(`URxvt.perl-ext-common: default,bell-command`, `URxvt.bell-command: notify-send ...`)
it fired — one notification per bell, in every window state, and through tmux with
nothing set. Its text is the command's, not the app's.

**Measured — focus.** With a window opened, moved away from, back and away again:

| Terminal | X11 | Wayland |
|---|---|---|
| WezTerm | out, in, out | out, in, out |
| Ghostty | in, out, in, out | in, out, in, out |
| kitty | out, in, out | in, out — the first move away is not reported |
| foot | — | in, out, in, out |
| rxvt-unicode | out, in, out | — |

WezTerm does not report the focus a window opens with; kitty on Wayland never told
itself it was focused at first (its `--debug-input` log: the first change is to
unfocused, and nothing reached the child), and reports every change after one round
trip. Neither loses a notification: focus unknown counts as not looking.

**Changed.** Docs only: OSC 777's list is Ghostty, WezTerm, kitty, foot (and Windows
Terminal from Preview 1.26); OSC 9 is iTerm2's, the others running it into one line;
rxvt-unicode is off the list, with its `bell-command` lines in the manual and spec;
foot's hold while focused and the setting that lifts it; the two focus quirks in spec
§11.12. In `shared::notify`'s docs, the escape's hint (en, ru), the CHANGELOG entry
and research C5 likewise. A note on a §3 lesson.

**Not done.** iTerm2 (OSC 9's own) needs a Mac; the desktops ran dunst under sway
and openbox, not GNOME's or KDE's notification services. The image
(`mf-notify-lx3`) and scripts stay outside the repository.

**Gates**: 4200 unit tests green, 289 `#[ignore]`; clippy `-D warnings`, fmt,
`cyrillic_scan`, `link_check`, `doc_index_check`, `layer_check` clean; no screenshot
dump holds the hint. No live run: nothing a model reads changed.

### Post-M9: one block folded by a click on its pill, kept in the chat (done)

**What.** Stage 2 of
[docs/research/block-fold-and-partial-copy.md](../research/block-fold-and-partial-copy.md),
on `feat/block-fold`. `Ctrl+T` and `Ctrl+O` folded every block of their kind and nothing
folded one. Now a click on a block's marker and pill folds that block alone (F5): the
thoughts, a tool card or the compaction summary. The owner decided there is no key for it
(D3) and that the state is kept in the chat file (D4). An expanded card had no pill to
click, so it now ends its header on `▾ details` (F5b).

**State: flags plus exceptions.** `FeedView` keeps its two flags and gains `flipped`,
the blocks a click set opposite to their kind's flag. A block is expanded when the flag
is on or the block is flipped, not both. A whole-feed toggle forgets its kind's flips, so
"fold all" still means all and the set is empty after every toggle. `FoldKey` names a
block by what the file holds:
- the thoughts by the bubble's first message;
- a card by its message and its index in `tool_calls`. The wire id would not do: the
  Gemini client synthesizes `name-index`, which repeats between rounds;
- the summary by its boundary message.

The set is stored additively (skipped when empty, no schema step) and travels the route
the flags already took: `SetFeedView`, `ChatActivated`. Dead keys are pruned at activation
against the chat's messages, its transcripts' and the rounds the running turn has filed.
A transcript's flips are its parent's, and a clone keeps them, since its messages keep
their ids.

**Rendering.** The render-cache key keeps the two flags only. A block's own fold state
(`fold_state`, hashed) rides its cache entry, so a click rebuilds that block, not the
feed. A test pins this: the other block's rows stay the same allocation. The pills are
found the way references are:
- `push_thoughts`, `push_tool` and `push_compaction_boundary` mark their pill's spans on
  the `Body`; `push_trailing` now says where its group landed.
- The block's wrap turns the marks into columns. They are measured before the
  references are styled, which splits spans but never changes a width. A line a very
  narrow panel wrapped gives each of its rows whole.
- `render` maps the visible pills to cells, and `fold_at` answers a click against the
  last frame.

**The click.**
- It acts on the release, with no drag. A drag from a pill selects.
- A press on a pill takes no word, so a double click is two toggles.
- The click ends a selection.
- It ends the feed's following its tail, so the pill stays on the row it was clicked
  on. Where the content becomes shorter than the view, the clamp moves it.
- The reply being written has no message ids and takes no click.

**Tests.**
- **The state:** flips against flags, a toggle forgetting its kind's, the prune, the
  serde shape and its stable order.
- **The feed**, with each pill found by reading the drawn buffer back (lessons §5):
  - every kind of pill, collapsed and expanded, in the full and monochrome glyphs;
  - the header beside a pill, the rail and the rule are not targets;
  - only the clicked block is rebuilt;
  - the pill stays on its row;
  - a pill moved to its own row by a narrow panel is still the target;
  - an empty card has no pill, and the reply being written takes no click.
- **The screen:** a click reports the view with the flip; a double click is two toggles
  and selects nothing; a drag selects and folds nothing; `Ctrl+O` after a click.
- **The orchestrator:** stored without touching `modified_at`; pruned at activation, the
  event carrying the pruned view and the chat saved; a clone keeps the set.
- **A control run:** pills shifted three columns made three tests fail.

**4967 green.** The demo's captures expand tool calls, so the chat pictures were redrawn
for the new pill in a commit of their own.

**The pty run** (`mindfork demo`, SGR clicks, the screen read with pyte):
- a click on the card's `▾ details` folded it; the collapsed pill no longer fit beside
  the header's argument summary and took the next row;
- a second click opened it again;
- the thinking pill folded and unfolded on its row;
- a click on the tool's name did nothing;
- `Ctrl+O` after a click folded every card, and a second `Ctrl+O` opened them all.

No live run in the AGENTS.md §3 sense: no engine path is touched.

### Post-M9: the status bar's height is the bar at rest's — a chip that comes and goes costs a hint (done)

**What.** On `fix/status-bar-steady-height`. The owner, from a pair of screenshots: a
copy took the chat's status bar from one row to two for a few seconds, and "for a second
I think I pressed something wrong". At about 120 columns, two server chips and three
attached files (34 columns), a gap of 3 and the five Russian hints (80) fit one row,
117. The Russian `copied` chip added 16 with its separator. The corner block went 4+1,
the bar grew a row, and the input box and the whole feed moved up a row, then back when
`COPY_CHIP_FOR` ran out.

**Why it happened.** The 2026-08-30 rule caps the corner block at two rows and sheds
hints past that, but the bar's height was still what the live line needed, one row or
two. `ChatChrome` caps the rows by the window's height; the rows actually taken followed
the pill. The same jump hid in every turn at that width (the generation chip +17, the
`Esc` label's *cancel* +2 → 136), and came with no key pressed when background work or
speech began.

**The fork, put to the owner** (2026-11-16):
1. the height is the bar at rest's, and a transient chip sheds hints within it;
2. always two rows with a fixed 3+2 hint grid: nothing moves, but the feed loses a row
   for good;
3. move only `copied` to the feed's bottom border: the turn's jump stays.

**User's decision:** option 1.

**The change.**
- `StatusModel::at_rest` is the snapshot without the chips that come and go by
  themselves: `generating` (and so the `Esc` label), `counter`, `background`,
  `speaking`, `copy`.
- What remains changes only by the user's hand or a server's state: the server chips,
  attachments, staged images, read-only, the background run's `F6`.
- It destructures every field, so a new field does not compile until it is classified.
- `status_bar::height` reads the bar at rest. `render` already laid the live bar out
  within its area, so the transient chip sheds through the existing `trim_to_fit`.

**The cost, stated in spec §11.1.**
- In the screenshot's state, a copy hides `Ctrl+N` for four seconds, and a turn hides
  it for the turn.
- Where the rest needs one row, a pill so full that not even `F1` fits beside it shows
  no hint until it empties. The `F1`-alone row is the two-row bar's.

**Tests.**
- Two geometry tests fixed the old behaviour (a busy and a generating pill at 120
  columns in two rows). They now render into an explicit two-row area: the geometry is
  still real wherever a rest needs two rows.
- Three new tests:
  - the screenshot's state keeps one row with the copy chip on it, and `Ctrl+N` gives
    way;
  - a sweep over both languages, widths 12–240, one or two rows, four rests and the
    transient chips one at a time and all together: the reserved height never moves
    and the live bar fits within it;
  - at the screen level, widths 40–200: a copy changes nothing above the bar's rows.
- **A control run:** with `height` reading the live model again, all three fail.
- The screenshot dumps' drift gate is unchanged: no picture is mid-turn.

**4970 green.**

**The pty run** (`mindfork demo`, read with pyte):
- At 100 columns, `F5` put `copied (OSC 52)` on the bar: only the last row changed, and
  `Ctrl+N` stepped aside for four seconds.
- A scripted turn kept the input box's top border on row 26 throughout.
- **Control** (the old rule, same binary otherwise): the copy changed 26 of the 30 rows,
  with the bar on two and the feed shifted a row, and the turn moved the border
  26 → 25 → 26.

No live run in the AGENTS.md §3 sense: a pure UI change, no engine path is touched. How it
looks in Windows Terminal is the owner's check.

### Post-M9: a reply written in this session folds too (done)

**What.** A fix on `fix/fold-new-reply`, after #976. The owner reported (2026-11-16) that
a click on a pill sometimes stopped working, and that a double click took a word instead.
It reproduced on a fresh chat: ask, read the reply, scroll up, click its thoughts.

**Why.** The fold names a block by the stored messages' ids, and the feed streams a turn
without them. The design said the ids arrive "when the turn ends and the chat is drawn
from stored messages", and nothing does that: the screen keeps the streamed bubble until
the chat is activated again. So a reply written in the session drew its pills with no key
until the chat was reopened. That is why it worked after a restart and in chats opened
from the list. Every test built its feed from stored messages. The lesson is in
docs/lessons.md §3.

**The fix.**
- `handle_done` notes where the turn's rows begin in the chat: a `/continue`'s resumed
  message, which its first round folds into, or the first row pushed. After pushing, it
  sends the rows as they are in the chat as `AppEvent::TurnLanded { chat_id, messages }`.
- `ChatScreen::key_landed_turn` ignores another chat's landing. It projects the rows with
  `FeedMessage::from_messages` and pairs the people's and the assistant's bubbles from the
  end by role, skipping the screen's notes and stopping at the first mismatch.
- Each paired bubble takes the stored ids and its cards' keys. A bubble whose cards
  disagree in number is replaced by the stored projection, which is what an activation
  would draw.
- The block's fold state already hashes whether a part has a key, so the bubble is
  rebuilt with its pills.

**Tests.**
- The screen: a streamed turn's pill takes no click, another chat's landing changes
  nothing, the landed one folds its card and its thoughts and keeps the question; a
  bubble that disagrees is drawn as stored.
- The orchestrator: the first turn's rows, then a `/continue`'s, are the resumed message
  with its id kept.
- The runtime, end to end through `apply_event`: the events of a turn, then `TurnLanded`,
  then a click that folds the card.
- **A control run:** the dispatch arm made a no-op, and the end-to-end test failed.

**4974 green.**

**The pty run** (`mindfork demo`): send a question, let the demo engine answer, scroll to
the reply's `▾ thinking`, click.
- On `main` the clicks did nothing: the report, reproduced.
- With the fix the thinking folded, and a click on the pill opened it again.
- The pill moved down a row after folding. The reply is the chat's last, so the shorter
  feed was clamped to the view: §3.4's known case, and the reason a second click in the
  same cell hit the role header.

### Post-M9: a message's number at the right end of its row (done)

**What.** Stage 1 of [docs/research/chat-branches.md](../research/chat-branches.md), on
`feat/message-numbers`. Every message of a conversation carries its number, `#12`, muted,
at the right end of its header's row. It is the handle the track's commands will take
(`/fork N`, stage 2), and it is already what `/copy last N` counts. Always shown, with no
setting (the owner's decision D3), and one column short of the panel's edge, so it does
not touch the border or the scrollbar on it (the owner's, during the stage).

**What is counted.** The messages of the conversation as the feed draws them
(`FeedMessage::is_numbered`): the person's and the assistant's bubbles and a note row a
stored message stands behind — a task notification, a director's line. The screen's own
notes and a transcript's persona take no number and no place in the count. Over a feed
projected from stored messages that is every item, so the numbers are the ranks of
`entities::chat::visible_rows` and the last one is the count on the chat's card; a test
holds the two together at every prefix of the history the card's own test walks.

**Where a number is made.** The feed counts its items each frame (`numbers`) and hands
each block its number. The research's first draft put a field on `FeedMessage`, filled by
`from_messages`. Five places build a feed item outside that projection — the echo, the
reply being written, a follow-up bubble, a bubble re-opened after a note, the landed
turn's re-keying, which projects the turn's rows alone — and each would have had to know
the count. Counting where the list is whole needs none of them to.

A live feed can be ahead of the chat: a bubble the screen drew and the chat did not keep
— the echo of a refused send, a reply a note split in two that a reload stitches into
one — takes a number until the chat is opened again. That existed before as a difference
in shape; the number makes it visible. So stage 2's commands will resolve N on the
screen, to the id of the message the numbered bubble carries, and not send the number
(research §3.6).

**The row.**
- A header's row is shared role-first (`header_room`, `role_header`): the role's name
  whole, then the number, then the model's name or a voice note's mark — whole, cut with
  its "…", or, with fewer than four columns left, not drawn.
- A row the role's name fills has no number, and is byte for byte the header drawn
  before numbers.
- A numbered note has no header, so the number ends its own first row. A first row the
  text fills is wrapped again, narrower by the number's place; in a panel that would
  leave the text fewer than eight columns the note keeps the row and has no number.

**The wrap's whitespace.** `wrap::wrap_ranges` keeps the whitespace it broke at on the
upper row and lets it run past the edge, and a copy joins the rows back by it. So
`push_number` measures the row's text without it (`text_cols`), takes it off
(`trim_row_end`) and redraws it as the first of the padding, where it stays the row's
content: the tail starts after it. Measured the plain way, a full first row "had no room"
with its last column blank. Recorded in docs/lessons.md §5.

**Chrome.** `RowFact` named the chrome a row starts with (`lead`). It gained `tail`, the
columns a row ends with that are not its text: the number and the padding before it. The
selection's arithmetic reads a row's content through one function (`content`): past the
lead, before the tail. A selection is not painted on a number, a copy does not hold it,
and a double click on it is a plain click, as beside any row's text. The
in-feed search takes the number's span off a row before it looks for the query, so a
query of its digits neither lights it nor counts as a match.

**The cache.** A number is a property of a block's place, not of its message: it stays
out of the fingerprint and rides the cache entry beside it (`CachedBlock::number`,
`BlockPlace`). A block is rebuilt when the count of messages above it changes, and no
other block is.

**Tests** (ten new):
- **The count:** the numbers equal `visible_rows`' ranks at every prefix; the screen's
  notes and a persona take none, the echo and the reply being written do.
- **The row:** the number's column and the row's tail; the header with no number
  unchanged; the model's name whole, cut and dropped by width; a row too narrow, equal
  to the unnumbered one.
- **A note:** numbered on its first row; a full first row rewrapped, and the copy still
  the text as written; the screen's own note untouched.
- **The selection:** a tail is not painted, not copied, not a word.
- **The search:** one match, the number's style as it was — and a control that names no
  tail and finds two.
- **The cache:** the same message at the same index under another count is redrawn.
- **The screen:** a live turn goes on from the stored numbers, a pushed note takes none.
- **A control run:** the cache's check of the number and the row's tail taken out made
  four tests fail.

**4985 green**, clippy and fmt clean. Pure UI: no live run against a model is due. The
demo's chat pictures were redrawn (two dumps, their PNG and SVG); no other picture's dump
moved.

**The pty run** (`mindfork demo`, the screen read with pyte, 100×46):
- the showcase chat's four messages carry `#1`–`#4`, each a column short of the border;
- `Enter` sends the draft: the echo is `#5` and the reply being written `#6` from its
  first frame.

**The owner's look** (Windows Terminal over SSH, the Russian interface, a real chat with
the model's name on the header): the numbers read well as they are.

### Post-M9: where the feed stands after an activation — a variant switch, a reference, the way back (done)

**Stage 1 of [docs/research/feed-landing.md](../research/feed-landing.md)**
(`feat/feed-landing`). The owner reported three cases of the feed going to its last
row while the person looked elsewhere: a variant switch, a followed `chat://`
reference, and the way back from one.

**The cause** was one for all three. Every opening and every rebuild ends in
`ChatScreen::activate_chat`, which could be given a message to stand on — only a search
hit sent one — or called `scroll_to_bottom()`. None of the three was a decision: the
orchestrator held the variant's first message and did not pass it, a reference was "an
ordinary switch", and the way back's stash kept the chat's id with a comment that no
screen state could be lost.

**The value.** `entities::feed_landing::FeedLanding` replaces the optional `FeedFocus`
on `AppEvent::ChatActivated`: `Tail`, `Top`, `Jump { message, query }` (what `FeedFocus`
was), `Reveal { message }`, `Place(FeedPlace)`. `Orchestrator::activate_at` is the
funnel; `activate` is that with the tail. A landing the feed cannot honour is the tail.

| Route | Landing |
|---|---|
| the list, `Ctrl+N`, a clone, startup; `/fork`, `Ctrl+E`, `Ctrl+R` | `Tail` |
| a search hit | `Jump` |
| a variant switch | `Reveal` of the variant's first message |
| a followed reference (`AppCommand::OpenChat`) | `Top` |
| `Esc` back from it (`AppCommand::OpenChat`) | `Place`, read when it was followed |
| a transcript that is not running, asked for at the tail (the owner's D2) | `Top` |
| `/greeting` | `Top` |

**The widget** (`MessageFeed`). `pending_focus: Option<usize>` became `pending:
Option<Pending>` — a row of a block, or a reveal — still turned into a scroll row inside
`render` and nowhere else.
- `scroll_to_top`.
- `place(messages)`: the view's first row in the frame last drawn (`DrawnRows`), as the
  first message id of its bubble and the row inside its block. A note, a transcript's
  persona and the reply being written are not places; the next bubble with an id stands
  in at its row 0.
- `restore_place`: that row again, clamped to the block, the view tied to the message
  from there (`anchor`), nothing marked. S6's objection to a row inside a block was to
  storing one across a rewrap; this applies it once.
- `reveal_message(messages, id, held)`: the view put back on `held`, and left there when
  that shows the bubble's first row; the bubble's first row on the view's first
  otherwise.

**The screen** reads its place **before** it replaces the feed when the chat is the one
already open, and hands it to the reveal. `ChatScreen::feed_place` is what the runtime
reads for the stash: `Back::Link` gained `place`.

**What the pty run found.** The first build passed its tests and changed nothing in
the app. The orchestrator sends a note right behind a switch's activation, both events
are applied before a frame, and a note scrolls a feed that follows its tail to its end
— which dropped the pending reveal. The screen's tests applied one event and drew.
`MessageFeed::land` now ends the following as it takes a request. The same sequence was
already wrong on `main` for a search hit in a parked branch (a jump, then the note
naming the branch): opened from a feed at its tail, it landed at the tail. Recorded in
docs/lessons.md §2.

**The feed does not scroll past its end**, so two cases keep a move: a variant shorter
than the one it replaces, at the feed's last rows, moves the header down once (and it
stays from then on); a header in the last screenful cannot be the view's first row.
Recorded in the research, §3.3; not built around.

**Tests** (19 new):
- **The widget:** the first row, and a feed that fits following again; a place brings
  back the same frame, a row inside a block included; a place at the tail follows
  again; a row past the block's end is its last row; a note is not a place; a reveal
  leaves a header on the screen where it is, brings one above or below the view to the
  first row, and does so when the held row is gone.
- **The screen:** `Top`, `Place` and `Reveal` each by the frame they draw; a reveal
  holds nothing of another chat's view; a note between the activation and the frame
  cancels no landing — `Jump`, `Reveal`, `Place`, `Top`.
- **The orchestrator:** a switch reveals its variant, a fork and a take-back show the
  tail, a refused switch rebuilds nothing; `OpenChat` carries its landing, re-emits for
  the open chat unless it is the tail; a finished transcript opens at `Top`, a running
  one at `Tail`, a hit inside one is still a jump; a swapped greeting at `Top`.
- **The runtime:** the stash keeps the row, `Esc` sends it back, and the frame that was
  left is the frame returned to.
- **A control run:** every landing but a jump sent to the tail, as before the change —
  the six screen and runtime tests fail.

**5123 green**, clippy and fmt clean. Pure UI: no live run against a model is due.

**The pty run** (`mindfork demo`, SGR clicks and the wheel, the screen read with pyte,
100×40), 16 checks of 16:
- a reply regenerated, then `‹` and `›` clicked three times: after the first click (a
  shorter variant, at the tail) the header stays on its row;
- scrolled away from the tail, a click on either arrow leaves the header on its row
  and the rows above it as they were;
- `/branch 6 2` typed with the header off the screen brings it onto the screen;
- a reference followed from a feed scrolled away from its tail, then `Esc`: the feed's
  rows are the rows that were left; the bar says `Esc back`, then `Esc chats`;
- a reference to a long conversation opens it with `#1` on the feed's first row;
- in a 14-row window the demo's finished transcript opens on its `SYSTEM` bubble.

**Not built here:** what arrives in the open chat by itself still rebuilds the feed
through an ordinary activation — the tail, the input box reloaded (research §2.2). That
is stage 2.

**The owner's look** (Windows Terminal over SSH, the Russian interface, real chats,
2026-11-19): a variant switched by its arrows, a reference followed and `Esc` back, a
finished transcript opened — everything works as it should. F1 stands as built: the
feed does not move when the switched message's header is on the screen.

### Post-M9: what arrives in the open chat by itself touches nothing of the person's (done)

**Stage 2 of [docs/research/feed-landing.md](../research/feed-landing.md)**
(`feat/feed-refresh`, stacked on stage 1). Found while the owner's three cases were
looked into, and decided into the track (D1).

**The defect.** `activate` was the only way to show the open chat's new rows, so six
places that are not the person opening anything called it: a background run's result
(`deliver_notification`), a follow-up come due (`deliver_due_followups`), rows from
the messenger (`push_bridged`), a messenger's turn landed (`land_seat_reply`), and a
woken reply that chose silence (`handle_done`, twice). Each got what an opening gets:
the feed's last row wherever the person was reading, the in-feed search closed, the
selection and a jump's mark dropped, the open list closed, and the input box reloaded
from the stored draft — the cursor at the end, the undo history empty. The turn the
assistant then starts on the notice scrolled to the bottom once more, "because you
pressed send".

**A refresh.** `FeedLanding::Hold`, sent by `Orchestrator::refresh` from those six
places. `ChatScreen::activate_chat` answers a hold for the chat already open by
rebuilding the feed and returning:
- **the view**: a feed at its tail still follows it; one that is not gets back the
  place read before the rebuild (`restore_place`), so a note above the view that the
  rebuild dropped takes no row of it;
- **a jump's mark**: found again by message id (`MessageFeed::marked`/`remark`);
- **the in-feed search, the selection, the open lists, the token counter**: not
  touched. The search's matches are derived every frame, so its count takes in what
  arrived; the widget drops a selection only where its blocks were rebuilt;
- a landing no frame has drawn yet is left to its frame.

A hold for a chat that is not the open one is the tail.

**The input box** is loaded from `draft` only when the chat **changes** — for every
landing, not the hold alone. A variant switch, a regeneration and a take-back rebuild
the feed under a box the person may be typing in, and the stored draft is that box's
own text a tick older.

**A woken turn.** `AppEvent::GenerationStarted` gained `woken`.
`begin_woken_generation` opens the same bubble and scrolls to it only if the feed was
following. A regenerated woken reply is still shown: the rebuild before it asks for
the tail.

**Tests** (9 new):
- **The screen:** a refresh leaves a reader's rows where they are, with and without a
  note above the view; a feed at its tail shows what arrived; the search (its count
  one higher), the mark, the box's text, cursor and undo survive a refresh that
  carries another draft; the box is loaded by no activation of the open chat and by
  every change of chat; a woken turn's start does not end a reader's place and a
  turn asked for does.
- **The orchestrator:** a follow-up due in the open conversation — after the
  start-up's activation every one is a hold, for a reply and for silence, and the
  turn is woken, the next typed one is not; a background run's result the same;
  `refresh` itself.
- **The runtime:** the woken start through `apply_event`, the frame unchanged.
- **A control run:** the refresh, the box's rule and the woken scroll each undone —
  four screen tests fail.

The bridge's two sites (`push_bridged`, `land_seat_reply`) are the same call as the
tested four and have no test of their own: reaching them takes a live bot.

**5132 green**, clippy and fmt clean. Pure UI: no live run against a model is due.

**The pty run** (`mindfork demo`, 100×40): six letters typed, the cursor moved two
back, an arrow of the variants mark clicked — the next letter lands where the cursor
was, and `Ctrl+Z` takes it out. Stage 1's 16 checks still pass. Nothing in the demo
delivers rows by itself, so the refresh is covered by the tests above.

**The owner's look** (Windows Terminal over SSH, `gpt-6.1-sol`, 2026-11-19): reading
the middle of a conversation with text typed in the box while the assistant ran a
dialogue of two characters and wrote its reply. The feed did not go to its last row
while the dialogue was being generated, nor when the reply was complete. A background
run's result and a follow-up landing under a reader were not among what was looked at.

### Post-M9: a rewrap keeps the line on the view's first row, and a search hit lands on its match (done)

**Stage 3 of [docs/research/feed-landing.md](../research/feed-landing.md)**
(`feat/feed-rewrap`, stacked on stage 2), the two forks the owner decided after looking
at stages 1 and 2. **The track is complete.**

**F2 — a rewrap keeps what is on the screen.** The feed's scroll is a row number, and a
resize, a theme, `Ctrl+T`, `Ctrl+O`, a setting or a new compaction boundary gives every
block other rows. The view was kept through that for a search hit alone, by an index
the jump left behind (`anchor`) and the first manual scroll released: a reader who had
scrolled anywhere was shown some other message. Now `render` puts the view back on what
the frame last drawn had on its first row, for anyone not at the tail. `anchor` is gone.

**What names that row — three tries, two of them failed by the pty run** (research
§3.8):
1. **A share of the block's rows.** A row off at a step. A window dragged by its edge
   is rewrapped at every width, so the error walks: back from 44 columns to 100 the
   view stood a row above where it left.
2. **The number of the logical line** the row is a piece of. Exact — until a table
   above it is laid out in other rows at another width, which the demo's second
   message has.
3. **What the line says**: a hash of its glyphs, whitespace apart
   (`feed_selection::ink`), with which of the block's lines that say the same it is and
   the row's place among the line's pieces (`TopLine`). A wrap breaks a line at
   whitespace and moves no glyph. A blank row is named by the next line under it that
   says something; the separator by its distance from the block's end. The share is the
   fallback for a line that cannot be told any more.

**The cost.** Reading every row of a 913-row block is 2.5 ms beside its 10 ms build
(release, a 40K-character reply). The lines are made per block on first use
(`CachedBlock::said`, a `OnceCell`) and a frame records its top line only when the feed
is not following its tail, so a reply streaming at the tail pays nothing. A row with no
tail is read without measuring it.

**F3 — a search hit lands on its match** (`Pending::Hit`). A jump with a query asks for
the block; the frame that highlights the query knows the match rows. The first match on
the screenful that starts with the message: the message from its start, as before.
Below it: the match a third of the view down. Not drawn at all: the message's start.

**Tests** (12 new):
- **The widget:** a resize keeps the message a reader scrolled to, there and back;
  thoughts unfolded above the view move the view down with its message; a rewrap moves
  neither the tail nor a feed opened at its start after another conversation's frame;
  the share of a block (`rewrapped_row`); a row found again by what its line says —
  at another width, with a fold opened above, among lines that say the same, and not
  found where it says something else; a block's lines say the same at two widths;
  **a window dragged through 38 widths three times keeps one line on its first row at
  every one of them**; a hit deep in a long message lands a third of the view down; a
  hit near the start, a query that matches nothing and no query show the message from
  its start.
- **`feed_selection`:** what a row says is its glyphs — the rail, the tail, padding and
  the break's whitespace are not part of it, and both ways of reading a row agree.
- **The screen:** `Ctrl+T` twice and two resizes keep a reader's message; a search hit
  opens with its match on the screen.
- **Control runs:** with the keeping and the hit landing off, four widget tests fail.
  The drag test's first form passed with the line mapping off — one-line messages, where
  the share happens to be exact — and was rewritten around a paragraph over short
  lines; in that form it fails at the first step (58 columns) without the mapping.

**5144 green**, clippy and fmt clean. Pure UI: no live run against a model is due.

**The pty run** (`mindfork demo`, the window resized through the pty, 18 checks of 18):
- `/search cache rule`, `Enter` on the hit: the chat opens with the match on the screen,
  where the message's first row is 28 rows above it;
- scrolled into the middle, the window taken to 60, 44 and back to 100 columns: the
  first row is the same line at each, and the row it was at 100;
- **48 widths in a row, there and back twice**: the first row is still the row it was;
- `Ctrl+T` twice and `Ctrl+O` twice: the next message below is the same one each time,
  and the first row is the row it was.
Stage 1's 16 checks still pass.

**The owner's look** (Windows Terminal over SSH, 2026-11-20):
- **A window dragged by its edge**, scrolled into the middle of a long chat: the
  feature works. The first row twitched a little during the drag — and so did the
  panel's top border, which is why the owner took it for the terminal's own behaviour.
  It is: the border's row does not depend on the scroll, so nothing in the feed's
  mapping can move it. Between a resize and the app's repaint the terminal shows the
  old frame rewrapped by itself. Checked after the look by a pty run one column at a
  time, 99 → 50 → 100: in each of the 100 frames the app drew, the feed's first row was
  the same line, and back at 100 columns it was the row it had been.
- **`Ctrl+T` and `Ctrl+O`** in the middle of a chat: works perfectly.
- **A search hit** deep in a long reply: works perfectly.

### Post-M9: a chat's file read in the feed, and saved to disk (done)

2026-12-17. Asked for by the owner after the first real story written with the story tools:
a chapter lands as an attachment with no file behind it, so `/file open` refused it, and
nothing else showed it or wrote it out. Design and forks:
[docs/research/file-view-and-story-text.md](../research/file-view-and-story-text.md)
(F1, F3, F4 the owner's, as recommended). The second half, the story as one text, is in
[stories.md](stories.md).

**What was done.**

- **`/file view <name|#N>`** — a feed item of its own role, `FeedRole::File`: a header
  with the name and size, the body by the name's extension (markdown, code, plain), the
  view on its first row. Not stored, not sent, not numbered.
- **`/file save <name|#N> [path]`** — the chat's copy byte for byte, or the text where
  that is all there is; `create_new`, so never over a file; the absolute path in the note.
- Both read the disk off the loop and answer through `/file open`'s channel.

**Decisions.**

- **The block has an id of its own.** A refresh rebuilds the feed from stored messages, and
  a background run landing in the open chat is one — exactly what a chat with a story has.
  The viewed items are taken out with the message each stands under and put back, and the
  reader's row is found by the block's id.
- **Above a reply being written**, not under it: under the streaming bubble the next chunk
  opens a second one (docs/lessons.md §5).
- **The line of a `save` is split where the list is known.** The chapters' names hold
  spaces and so do paths. Quotes, else `#N`, else the longest run of leading words that
  names a file.
- **The cap is measured.** On a debug build 400 KB costs 11 ms a frame and 0.12 s
  (markdown) to 1.3 s (highlighted code) once; 10,000 lines bound the rows, since the feed
  scrolls by a `u16` of them.

**Found by looking at the real story.** With every test green, the owner's chat was drawn
through the commands, and `/story save` after `/story view` changed nothing on the screen:
its note stood under 400 rows. The same had always been true of `/file list` for anyone who
had scrolled up. An answer the person acts on takes the feed to itself now
(`push_answer`); a save keeps the reader's place and is said on the status bar.

**Checked.** 25 mutants over both halves, one build (`MF_MUTANT`): 24 killed at first; the
survivor, a reader's row found by the block's id, needed a note *above* the block for the
rows to shift, and the refresh test has one now. The built binary in a hidden console
(`mindfork demo`): a 55 KB text attached, viewed from its first row, paged, saved byte for
byte with `saved: …` on the bar, the second save refused in view. 5306 tests green. The
commands are the person's and reach no model: no live run is due for this half.

**The owner's look** (Windows Terminal, 2026-12-17, the real story): both commands work. One
change asked for and made: a blank row under the block's header, which ran together with
the heading the text itself opens with.
