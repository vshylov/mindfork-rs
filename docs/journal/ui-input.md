# Journal — UI: the input box and keyboard

The `InputBox` widget and everything typed into it: editing and navigation, selection/undo/mouse, clipboard and paste, spellcheck, emoji, and layout-independent hotkeys.

**Reference documents for this area:** architecture.md §10, spec.md §11.5

Entries are verbatim and in chronological order, moved here from the CLAUDE.md
journal (see [docs/history/documentation-refactor.md](../history/documentation-refactor.md)). They record what was done,
why, what was measured and what was rejected — the reasoning behind the code, not
its current shape. For the current shape read the reference documents named above;
for the traps that recur across areas read [lessons.md](../lessons.md).

## Entries (57)

- Post-M9: fast multiline clipboard paste (done)
- Post-M9: `↑/↓` navigation by visual row of a wrapped line (done)
- Post-M9: clearing the input box with undo (`Ctrl+K`) (done)
- Post-M9: manual chat rename in a single-line `InputBox` (done)
- Post-M9: emoji paste from clipboard (cluster width + clipboard recovery) (done)
- Post-M9: emoji picker popup (`Ctrl+B`) (done)
- Post-M9: InputBox refinements (clusters/spellcheck/navigation) (done)
- Post-M9: InputBox — a wrap cache + streaming cluster-boundary search (item 7) (done)
- Post-M9: InputBox — text selection (track "selection/undo/mouse", stage A of items 8–10) (done)
- Post-M9: InputBox — copy/cut + moving Quit (track "selection/undo/mouse", stage B of items 8–10) (done)
- Post-M9: InputBox — undo/redo (track "selection/undo/mouse", stage C of items 8–10) (done)
- Post-M9: InputBox — mouse in the field (track "selection/undo/mouse", stage D of items 8–10) (done)
- Post-M9: line breaks on unix terminals — the kitty protocol + Alt+Enter (audit item 11) (done)
- Post-M9: InputBox — API hygiene (audit items 12–15) (done)
- Post-M9: spellcheck popup — selection style now matches the rest of the lists (done)
- Post-M9: universal layout-independent hotkeys — stage 1, Windows (done)
- Post-M9: universal layout-independent hotkeys — stage 3, upstream crossterm (submitted)
- Post-M9: spellcheck skips URLs and email addresses (done)
- Post-M9: `Home`/`End` as a ladder of stops (done)
- Post-M9: pasting an image from the clipboard (done)
- Post-M9: `/exit` and `/quit` — a typed route out (done)
- Post-M9: command-only control — stage 1 (typed routes for the chords) (done)
- Post-M9: command-only control — stage 2 (`/profile`, `/self clear`) (done)
- Post-M9: OSC 52 — copying to the client's clipboard (done)
- Post-M9: `/project` is highlighted while it is typed (done)
- Post-M9: OSC 52 — the note that did not close the door (done)
- Post-M9: the draft flush lags the intent — a spent command resurfaces in the box (done)
- Post-M9: the restored message and the draft are separated by a blank line (done)
- Post-M9: the line-break hint names the chord the terminal can deliver (done)
- Post-M9: a stress mark is part of the word (done)
- Post-M9: the input box's height is a setting (done)
- Post-M9: `Ctrl+←/→` stop at punctuation (done)
- Post-M9: keys a Mac delivers — `Alt` for words, `Ctrl+J` for a line break (done)
- Post-M9: AltGr text on Windows is typed (done)
- Post-M9: `mindfork keys` — each key as the app receives it (done)
- Post-M9: the keys on a real Mac (done)
- Post-M9: the line-break key is a setting (done)
- Post-M9: pasting a copied picture file, and the paste over SSH (done)
- Post-M9: a name for a pasted image (done)
- Post-M9: the clipboard on Wayland, read directly (done)
- Post-M9: the clipboard on GNOME and KDE, and a paste refused for a clipboard that will not open (done)
- Post-M9: `Alt+V` — the image paste by key where the terminal keeps `Ctrl+V` (done)
- Post-M9: the input reader under a stream of mouse reports (done)
- Post-M9: the *Mouse* setting — capture that follows the screen, the click on the release, the copy chip (done)
- Post-M9: a copy over OSC 52 reads as a copy (done)
- Post-M9: the feed's own text selection (done)
- Post-M9: the app holds the mouse by default; `Ctrl+W` is gone (done)
- Post-M9: a copy leaves the prefixes drawn as text out (done)
- Post-M9: `Ctrl+C` and `Ctrl+X` in every field (done)
- Post-M9: the mouse on every screen (done)
- Post-M9: a selection in read-only text — the mouse track complete (done)
- Post-M9: `/copy first N` and `/copy last N`; one label per reply (done)
- Post-M9: `/edit N` — a message edited in place, in the input box's own mode (done)
- Post-M9: completing a command while it is typed — stage 1 (done)
- Post-M9: completing a command while it is typed — stage 2, what it names (done)
- Post-M9: completing a command while it is typed — stage 3, paths on the disk (done)
- Post-M9: a completion test that failed on the name of its temporary folder (done)

### Post-M9: fast multiline clipboard paste (done)
- **Symptom**: a large clipboard paste lagged in Windows Terminal, and a line break
  inside it was treated as `Enter` (= send the message). **Cause**: the terminal sent
  the paste **character by character** as regular keypresses, so the `run_loop`
  loop did a `terminal.draw` per character (slow), and `\n`/`\r` arrived as
  `KeyCode::Enter` → send.
- **A key nuance — bracketed paste does NOT work on Windows**: `Event::Paste` in
  crossterm 0.29 is emitted **only by the unix parser** (`src/event/sys/unix/parse.rs`);
  on Windows input is read via the Console API (`ReadConsoleInput`), and bracketed
  paste mode (`ESC[?2004h`) is useless — paste events arrive as regular `KeyEvent`s
  (interleaved with `KeyEventKind::Release`, at that). So a bare `EnableBracketedPaste`
  isn't enough — batching is needed in the loop.
- **Fix — batching events in `run_loop`** (`app/runtime.rs`): in one tick we drain
  **all** available events (`event::poll(Duration::ZERO)` in a loop), then
  `process_input_batch` coalesces consecutive "text" keypresses into a paste. This
  fixes both problems: one repaint per batch (not per character), and `Enter`
  **inside a run** → a line break, not a send.
  - `collect_press` drops "release"/repeat key events (the app ignores them anyway,
    and they would break up the character run on Windows).
  - `paste_char`: a text key without Ctrl/Alt → a character (`Enter→'\r'`, `Tab→'\t'`,
    `Char(c)→c`); everything else (arrows, shortcuts) breaks the run.
  - `chunk_batch` (pure, testable): a run of text keys of length **≥2** →
    `Chunk::Paste(String)`; a run of 1 (regular typing / a single `Enter`) — a regular
    event, so `Enter`-sends aren't broken. A human physically can't type 2+
    keys within one zero-timeout drain — so ≥2 reliably means a paste.
  - On unix `EnableBracketedPaste` is kept (under `#[cfg(unix)]`) — there a clean
    `Event::Paste` arrives, which the same `process_input_batch` handles as a `Chunk`.
- **Collecting the paste "tail" across console-chunk boundaries** (`PASTE_BURST`/`PASTE_GAP`):
  a large paste (thousands of characters) arrives in the Windows console buffer in
  **several chunks**, and the loop drains them over different iterations. At a chunk
  boundary the character run broke → if a chunk happened to end exactly on a lone
  `Enter`, it slipped through as a send (a bug: ~6900 characters went in as a paste, then
  one `Enter` fired as a send). Fix: if a single zero-timeout drain gathered a burst
  (`batch.len() ≥ PASTE_BURST=2`), we chase the paste's tail via
  `while event::poll(PASTE_GAP=20ms)` — while events keep arriving less than 20ms
  apart, we treat them as one paste (real human typing has pauses >>20ms). This way the
  whole paste is collected into ONE batch with no internal boundaries, and no more
  lone `Enter`s appear on the seams.
- **`InputBox::insert_str(&str)`** (`widgets/input_box.rs`): insertion at the cursor
  position in one pass (the line tail is cut off, the text is split on `\n` into
  logical lines, the tail is glued to the last one, the cursor lands at the end of what
  was inserted). `normalize_paste`: `\r\n`/`\r` → `\n` (so CRLF from the clipboard — whether
  it's `Enter`+`\n` or `\r\n` — collapses into one line break), `\t` → 4 spaces. No
  per-character loop → a large paste doesn't lag.
- **Routing**: a paste (coalesced or unix `Paste`) → on the settings screen goes to the
  active field editor (`SettingsScreen::handle_paste` → `editor.input.insert_str`,
  useful for the model path), otherwise — `ChatScreen::handle_paste` → the chat's input
  box. In the chat it respects modality (help/suggestions popup/overlays with single-line
  fields → no-op) and **never sends** a message, even with line breaks inside;
  `mark_input_changed` kicks off the spellcheck debounce. Added to the help overlay
  (`F1`/`?`, `Ctrl+V`).

### Post-M9: `↑/↓` navigation by visual row of a wrapped line (done)
- **The `↑/↓` arrows in the input box now move by visual row**, not by logical
  lines: if a long line wraps across several rows, `↑/↓` move the
  cursor between its parts (previously they'd jump across a whole logical line to the
  neighboring one). The column is preserved where possible. **Root cause of the bug**:
  `move_up`/`move_down` (`widgets/input_box.rs`) worked in terms of `self.row` (a
  logical line), while wrapping into visual rows (`wrap::wrap_ranges`) is only computed
  at render time against the width `view_w` — `on_key` has no width available.
- **Fix**: the widget caches the width of the last render (`InputBox.last_width`,
  set in `render`); `move_up`/`move_down` build visual rows
  (`visual_rows`) at that width, take the cursor's visual position (`cursor_visual`)
  and move it to the neighboring row via `col_for_visual` (the nearest column by
  width in columns, stepping one character back on a soft wrap — otherwise a
  position `== end` would land at the start of the next row, `is_soft`). Before the
  first render (`last_width == 0`) — a fallback to the logical transition (`move_up_logical`/
  `move_down_logical`). `↑` on the top visual row / `↓` on the bottom one — a no-op.
  Rendering in the loop happens before key handling, so the width is always current.
- **`Home`/`End` — by visual row**: `Home` → the start of the current visual row,
  `End` → its end (`move_home`/`move_end`). On a soft wrap, `End` lands on the
  last position of the row (via the same `col_for_visual`/`is_soft`), not sliding into
  the start of the next one. Before the first render — the whole logical line (fallback).
- **Goal column**: a run of `↑/↓` keeps the original column (`InputBox.goal_col`,
  in columns) when passing through short rows — like in large editors.
  Remembered on the first vertical move, reset by **any** other cursor
  move/edit (`move_left`/`move_right`/`move_home`/`move_end`, `insert_char`/
  `insert_newline`/`insert_str`/`backspace`/`delete`, `replace_range`/`set_text`/
  `clear` — reset inside those methods themselves, to also cover paths that bypass
  `on_key`: pasting, suggestions, draft loading). See spec §11.5.

### Post-M9: clearing the input box with undo (`Ctrl+K`) (done)
- **`Ctrl+K` deletes all text in the input box**; pressing it again **restores what
  was deleted**, provided nothing was typed after the deletion (a toggle). The logic
  lives in the `InputBox` widget itself (`widgets/input_box.rs::clear_or_restore`): a
  `cleared: Option<String>` buffer holds the deleted text; a non-empty field →
  remember and clear it; an empty field with a live buffer → restore it (cursor at
  the end). **Any text input** (`insert_char`/`insert_newline`/`insert_str`/`replace_range`/
  `set_text`, and also an explicit `clear()` on send) invalidates the buffer to
  `None`, so it can only be restored right after the deletion; cursor movement and
  no-op backspace/delete on an empty field don't touch the buffer (restore survives
  them).
- **Wiring**: `screens/chat.rs::handle_key` — a `'k'` branch in the Ctrl match
  (layout-independent via `shared/keys`, physical K = `Ctrl+л`) calls
  `input.clear_or_restore()` + `mark_input_changed()` (draft persistence +
  a spellcheck recheck). No orchestrator command needed (purely local
  input state). Added to the help overlay (`F1`/`?`) and the keybinding table in spec
  §11.5.

### Post-M9: manual chat rename in a single-line `InputBox` (done)
- **The rename field (`F2` in the chat list) switched from a hand-rolled
  character-by-character buffer to a single-line `InputBox`** (`set_single_line`, like
  editable settings fields). This gave it, "for free": **spellcheck**
  (underlining errors), **word-wise navigation/deletion** (`Ctrl+←/→`,
  `Ctrl+Backspace/Delete`), `Ctrl+Home/End`, **clear/restore `Ctrl+K`**, clipboard
  paste, and horizontal scrolling of a long name. Previously the `Vec<char>` buffer
  only supported character-by-character movement/editing.
- **`widgets/chat_list.rs`**: `Mode::Rename` now holds a `Box<InputBox>` (+ a
  `spell_dirty` flag) instead of `Vec<char>`/`cursor`; `on_key_rename` handles only
  `Esc`/`Enter`/`Ctrl+K` (layout-independent, `shared/keys`), everything else is handled by
  `InputBox` itself. The manual `render_rename` function was removed — the field renders via
  `input.render(...)` (its own rounded border + `❯` + a real cursor). New
  methods `handle_paste` and `recheck_rename_spelling(&SpellChecker) -> bool`. `render`
  became `&mut self` (`InputBox::render` requires `&mut`).
- **The spellchecker isn't duplicated**: the owner is the chat screen (`ChatScreen::spellchecker()
  -> Option<&SpellChecker>`); the loop in `app/runtime.rs`, when the list is open, lends
  it to the list screen (`ChatListScreen::recheck_spelling`) — the `screen`/`active`
  fields are separate, so an immutable borrow of the checker coexists with a mutable borrow of the list.
  No debounce (a name is short — recomputing on the `spell_dirty` flag is cheap). Clipboard
  paste for the list is routed into the rename field
  (`process_input_batch`). **A suggestion popup (`Ctrl+G`) for rename was NOT
  added** — only underlining (by agreement).

### Post-M9: emoji paste from clipboard (cluster width + clipboard recovery) (done)
- **Two independent bugs with emoji in the input box**, both only inside the application (in a bare
  terminal emoji paste fine and the cursor is correct — the terminal manages the caret itself):
  - **(B) Cursor "drifts" on BMP-emoji clusters** (`❤️` = `❤` U+2764 +
    a selector U+FE0F; `👍🏽` = an emoji + a skin-tone modifier). Cause: width was computed
    character-by-character via `unicode-width`, which gives `❤`=1, `U+FE0F`=0 (total 1), while
    the terminal draws the cluster at width **2** → the cursor landed in the middle of the emoji, text
    after it — one column to the left. `👍🏽` was measured as 4 instead of 2.
  - **(A) Supplementary-plane emoji (`😊` U+1F60A, `🥹`) don't paste at all.**
    Cause — a **crossterm 0.29 limitation on Windows**: clipboard paste arrives as
    ordinary console key events, and such emoji are encoded as a UTF-16 surrogate pair;
    console key-down/key-up records break the pair assembly in crossterm
    (`event/sys/windows/parse.rs`: the surrogate is handled without accounting for `key_down`), and
    the character is lost **before** our layer. BMP characters (letters, `❤`, `U+FE0F`) pass through.
- **Fix (B1) — width accounting for the emoji cluster** (`shared/wrap.rs`): a new
  `width_at(chars, i)` — a causal (only looking at the previous character) width for character
  `i`: a `U+FE0F` selector brings the preceding "text" character up to 2 columns
  (`2 − prev_width`); a skin-tone modifier (`U+1F3FB..U+1F3FF`) gives 0 (the base
  is already 2). `display_width` now sums `width_at`, and incremental consumers
  (`wrap_ranges`; `col_at_width`/`col_for_visual`/single-line rendering in `input_box`;
  truncation with "…" in `chat_list`/`markdown`) were switched from `char_width` to `width_at` —
  otherwise wrapping/cursor would diverge from `display_width` at a cluster boundary. `char_width`
  is kept as the context-independent base. Improves both the feed (`message_feed`) and tables.
- **Fix (B2) — cursor/deletion by grapheme cluster** (`shared/wrap.rs`
  `prev_boundary`/`next_boundary` via `unicode-segmentation`, UAX #29; `input_box`
  `move_left`/`move_right`/`backspace`/`delete`): the cursor and deletion moved by Unicode
  scalars, and `❤️`/`👍🏽` are **two** scalars (base + variant selector/modifier). Symptoms:
  `←`/`Backspace` through `👍🏽` required two presses (after the first, `👍` remained);
  through `❤️` the cursor first jumped to the middle; `Delete` at the start of a line left
  an "orphaned" variant selector/modifier → phantom glyphs and broken spellcheck
  underlines. Now movement/deletion take a whole cluster: `prev_boundary`/
  `next_boundary` give the boundary left/right of a position. A lone scalar emoji (`😊`)
  — a normal ±1 boundary (one press, as before).
- **Fix (A) — reconciling paste against the clipboard** (`app/runtime.rs`, Windows only):
  `Chunk::Paste` (reconstructed from key events) is checked against the clipboard via a pure
  `paste_projection_matches`: from the clipboard content, code points > U+FFFF are dropped (exactly the ones
  the console loses), both sides are normalized on `\r\n`/`\r`/`\t` — if they match, it's the
  same paste and the **full** clipboard text (with emoji) is used; otherwise (the clipboard is stale/it's not the
  same paste/unavailable) — the reconstruction (without emoji, but with no risk of pasting someone else's data).
  Safe in any outcome: if emoji are already present in the reconstruction — the projection won't
  match and the reconstruction stays; an empty reconstruction never matches. `read_clipboard_
  text` lazily creates an `arboard::Clipboard` (the same slot as `F5` copy).
  `reconcile_paste` on non-Windows is the identity function (there a correct `Event::Paste` arrives).
- **Residual limitation**: a paste consisting **entirely** of supplementary-plane emoji
  (with no BMP character at all) leaves no key events at all → neither `Chunk::Paste`
  nor another reconciliation trigger fires → it won't paste (nothing to latch onto). Emoji **inside text**
  (the common case, "hi 😊") are recovered. A full fix would require
  patching the console-reading layer (patching/forking crossterm or a custom `InputRecord` reader).

### Post-M9: emoji picker popup (`Ctrl+B`) (done)
- **`Ctrl+B` opens a popup grid of popular emoji** in the chat window; the chosen one
  is inserted into the input box **at the cursor**. The widget `widgets/emoji_picker.rs`
  (`EmojiPickerState` + `EmojiPickerAction`) is FSD-self-contained (`screens →
  widgets`): it only holds the selection index, and responds to key presses with an action
  (`None`/`Cancel`/`Pick`). The `EMOJIS` list is fixed (44 emoji, 4 rows of
  `COLS=11`); the grid width was chosen so that the popup's bottom hint fits
  in full. Navigation `←↑↓→` over the grid (clamped), `Enter` — insert, `Esc` —
  close. The selected cell uses a dark `palette.keycap_bg` background (like the selected
  chat-list row; a reversed style gave a light background that washed out the colored glyph).
- **Insertion** via `InputBox::insert_str` — safe for multi-scalar emoji
  (`❤️`, `👍🏽`; cursor/deletion by grapheme clusters is already correct, see above).
- **Remembers the last choice**: `ChatScreen.emoji_last` holds the index; opening goes
  through `EmojiPickerState::with_selected(idx)` (clamped), closing (both `Enter` and
  `Esc`) saves the current selection back. While the popup is open the input box loses
  focus, `handle_paste`/`handle_mouse` are no-ops (like the spellcheck popup); it's drawn
  on top with a dimmed background (`dim_background`). `Ctrl+B` is layout-independent
  (`shared/keys`, physical B = `Ctrl+и`), added to the help overlay (`F1`/`?`), the
  README/spec §11.5 keybinding tables. Pure widget tests (navigation/clamping/`with_selected`/
  render-without-panic) and screen plumbing (insertion at the cursor, remembering the choice,
  cancellation).

### Post-M9: InputBox refinements (clusters/spellcheck/navigation) (done)
- Six targeted fixes to the `widgets/input_box.rs` widget (+ the shared `shared/wrap.rs`) from
  an audit — correctness with no user-behavior change; branch
  `feat/input-box-refinements`. See spec §11.5–11.6, ADR 0001.
- **(1) Cursor snaps to a cluster boundary at `↑/↓`/`End`** (`col_for_visual`): the
  target visual column could land **between an emoji base and its variation
  selector** (`❤️` = ❤ + U+FE0F, widths 1+1) — the cursor sat in the middle of the
  cluster, and the next `insert`/`backspace` would split it (an orphaned selector — the
  same class of bug already fixed for `←/→`). Now `col_for_visual` snaps down to a
  cluster boundary (a new `wrap::snap_boundary` — the largest boundary `≤ col`); for ASCII the
  snap is a no-op (boundaries are everywhere).
- **(2) A hard break of a long word doesn't cut a cluster** (`wrap::wrap_ranges`): when
  wrapping a word longer than the width, the break point could cut `❤️` or a **flag**
  (a pair of regional indicators) across rows (the second scalar "drifted" to the start
  of the next row). A new `hard_break` shifts the break to a cluster boundary while
  guaranteeing progress (≥1 cluster, otherwise `wrap_ranges` would loop). **Fast path**:
  the snap only kicks in when the character at the break is a VS16 or a regional
  indicator (otherwise `return i` with no boundary scanning) — wrapping long ASCII/Cyrillic
  "words" stays O(n), not O(n²). A shared module → improves `message_feed` for free too.
- **(3) A hard invariant for single-line mode** (`set_single_line`): the contract
  "call before `set_text`" was only documented; enabling it on already-multiline
  content had `render_single_line` take `lines[0]`, and `col` could point past its
  length → **a panic on the slice**. Now the setter, at `on=true`, collapses the lines
  into one via a space and clamps the cursor (all current callers are disciplined —
  this is a defensive path).
- **(4) Aligning `hscroll` to a character boundary** (`render_single_line`): with a wide
  glyph (CJK/emoji) on the left, the slice could start "in the middle" of a character, and
  `hscroll` (in columns) wouldn't match the real width of the hidden prefix — **the cursor
  was drawn a column to the right** of its actual position. After `col_at_width` we round
  `hscroll` to the `display_width` of that prefix (guaranteeing `≤ cursor_vw` → the cursor
  is visible).
- **(5) Syncing spellcheck underlines with edits** (`edit_misspelled`): error ranges
  (`misspelled`, row/character coordinates) used to be updated only externally with a
  ~300ms debounce, so structural edits (a line break, joining lines, deleting a word)
  drew stale ranges on the new text (half of a neighboring word underlined, ranges from
  "someone else's" line after a join). Now the mutators sync
  `misspelled` in place: `edit_misspelled(row, at, removed, inserted)` — ranges
  to the left aren't touched, ranges to the right shift by the delta, ranges that
  intersect the edit are reset (underlines stay put between recheck passes). Joining/
  wrapping lines resets the affected rows and syncs the `Vec`'s length; `set_text`/`insert_str`
  (paste) reset everything — the recheck rebuilds it. This also closed a latent bug:
  `set_text` previously **didn't** reset `misspelled` (stale underlines from the prior chat).
- **(6) `on_key` distinguishes an edit from a move** (`KeyOutcome { Edited, Moved, Ignored }`
  instead of `bool`): the chat screen marked the input "dirty" (spellcheck debounce +
  a disk `SetDraft`) on **any** handled key, including arrows/Home/End — pure
  navigation needlessly woke the recheck and sent a draft command. Now `mark_input_changed`
  is only called on `.edited()` (chat/input, chat_list rename); redrawing on
  cursor movement didn't suffer (the `runtime` loop marks `dirty` on any terminal
  event regardless of intent). A companion method `handled()` — `#[allow(dead_code)]`
  (needed by tests, paired with `edited()`). Three call sites that ignored the result
  (settings apply/search, self_model) are untouched.
- **Tests**: wrap (`snap_boundary`; a hard break keeps ❤️/a flag together); input_box
  (the `col_for_visual`/`↑` snap past the middle of a cluster; `set_single_line` on
  multiline content — joining without a panic; `hscroll` at a character boundary with CJK;
  `edit_misspelled` — right/left shift, reset on an edit inside the word, sync on
  wrapping/joining, cleared on `set_text`/paste; `on_key` returns Edited/Moved/Ignored + the helpers).
  **903 unit tests green** (+15), 33 `#[ignore]`, clippy `-D warnings`/fmt clean.
  A pure widget refinement (no engine).
- **Groundwork** (from the same audit, not included): text selection (Shift+arrows/Ctrl+A +
  copy), undo/redo (generalizing the `Ctrl+K` buffer), mouse click in the field (cursor
  position), `Shift+Enter` on a "bare" unix terminal (kitty keyboard protocol),
  a view-model for the 6-arg `render`, deduplicating `Ctrl+K` across five screens. The widths of ZWJ
  families and flags remain a deliberate boundary (cursor/navigation by clusters are
  correct — only the width diverges; terminals render them differently).

### Post-M9: InputBox — a wrap cache + streaming cluster-boundary search (item 7) (done)
- Eliminating repeated O(n) recomputes and extra allocations per frame/keystroke (item 7
  of the same audit). Behavior unchanged — a micro-optimization; branch
  `feat/input-box-refinements`.
- **(7a) A visual-row cache** (`widgets/input_box.rs`): `visual_rows` (wrapping,
  O(n) over characters) was built 2–3 times per frame — the field height via `content_rows`
  (the screen), `render` itself, `↑/↓`/`Home`/`End` navigation. Now a cache `rows_cache`
  `(width, revision, rows)`: a `revision` counter is bumped by the `touch()` helper in every
  mutator of `lines` (navigation doesn't call it), `rows_cached(width)` only recomputes the
  wrap on a width/content change. Wrapping is now computed **once** per frame (was 2), and holding
  an arrow key computes it **zero** times (the cache survives navigation). The three
  consumers that go on to mutate `self` (render, `move_*`) take a `.to_vec()`
  copy (a cheap memcpy of the result vs. an O(n) wrap); `content_rows` became
  `&mut self` and returns `.len()` from the cache (the caller in `chat/render.rs` switched from
  `match &self.impersonation` to `if let` — the `else` branch needs `&mut self.input`,
  the fields don't overlap). Type aliases `VisualRow`/`RowCache` (otherwise clippy's
  `type_complexity` fires on the nested tuple).
- **(7b) Streaming cluster-boundary search** (`shared/wrap.rs`): `prev_boundary`/
  `next_boundary`/`snap_boundary` used to build **the entire** boundary `Vec` via
  `cluster_boundaries` just to take one neighbor (called on every `←/→`/Backspace).
  Rewritten as a streaming pass over graphemes with early exit (the first boundary `≥/> col` or
  advancing until `≤ col`) — one fewer heap allocation and no tail scan; the semantics unchanged
  (existing tests `snap_boundary_lands_on_cluster_start`/
  `grapheme_boundaries_group_emoji_clusters` stay green). `cluster_boundaries` removed.
- **(7c) A cheap guard for `input_is_command`** (`screens/chat/input.rs`):
  checked every frame and allocated the entire `text()` + parsed it. A command always
  starts with `/` (the first non-whitespace character), so first — a new
  `InputBox::first_non_whitespace()` (a streaming pass over characters, no allocation), and only when
  it returns `Some('/')` is `text()` built and `rag_command::parse` called. For regular input
  (letters/Cyrillic) the full text is no longer built.
- **Tests**: cache invalidation across **all** mutators (`row_cache_invalidates_on_every_
  mutator` — compares `rows_cached` against a fresh `visual_rows`, catches a forgotten
  `touch()`); the invariant "navigation doesn't bump the revision, an edit does";
  `first_non_whitespace`. **906 unit tests green** (+3), 33 `#[ignore]`, clippy
  `-D warnings`/fmt clean. A pure widget optimization (no engine).

### Post-M9: InputBox — text selection (track "selection/undo/mouse", stage A of items 8–10) (done)
- The first of four stages in the "selection/undo/mouse" track
  ([docs/history/input-selection-undo-mouse.md](../../docs/history/input-selection-undo-mouse.md), stage A);
  branch `feat/input-selection`. **Widget only** `widgets/input_box.rs` (+ tests) —
  selection is now available to **all five** `InputBox` consumers (chat, chat
  rename, settings fields, the self-model editor, search) via the shared `on_key`. Copying/
  cutting to the clipboard is stage B (a consumer side effect); here the widget only
  tracks selection and exposes `selected_text()`.
- **The selection model** — an `anchor: Option<(usize,usize)>` field (the anchor; the cursor —
  the existing `row/col`; the selection `[anchor, cursor]`, normalized in
  `selection_span` lexicographically). Methods: `has_selection`/`selected_text` (pub,
  for stage B — `#[allow(dead_code)]` for now), `set_anchor_if_none`/`clear_selection`/
  `select_all`, `delete_selection() -> bool` (joins multi-line content + syncs
  `misspelled`, item 5), `row_selection` (a row-local range for highlighting).
- **Keys** (`on_key`): `Shift`+navigation grows the selection (sets the anchor before
  moving), plain navigation clears it; `Ctrl+Shift`+`←/→` — by word; `Ctrl+A`
  (layout-independent via `physical_char`) — select all. Navigation was factored into a
  table `navigation(code, ctrl) -> Option<fn(&mut InputBox)>`, so the anchor logic
  applies uniformly to every direction with no duplicated branches.
- **Replacing/deleting a selection — inside the mutators themselves** (not `on_key`): `insert_char`/
  `insert_newline`/`insert_str` begin with `delete_selection()`, `backspace`/`delete`/
  `delete_word_*` begin with `if delete_selection() { return }`. So **paste**,
  `Shift+Enter`, and the emoji popup (`Ctrl+B`) also replace a selection, not just
  typing via `on_key`. `replace_range` (spellcheck suggestion) doesn't touch the
  selection (it targets a specific range).
- **Clearing the selection on an edit — centralized in `touch()`**: any edit to `lines`
  bumps the revision (the item-7 cache) **and** clears `anchor` (after an edit the anchor
  would point to stale coordinates). Navigation doesn't call `touch()` — it manages
  `anchor` itself. `delete_selection` clears `anchor` before `touch` (a double reset is harmless).
- **Invariants preserved**: extending the selection is `KeyOutcome::Moved` (doesn't wake
  the spellcheck debounce/`SetDraft`) and **doesn't bump the revision** (the item-7 wrap
  cache survives selection — the geometry doesn't change); replacing a selection is `Edited`.
  Highlighting — `styled_line` was rewritten (a per-character composition: spellcheck
  underline + **the selection background** `palette.keycap_bg` + command coloring); the
  background works in compat mode too (a color, not a glyph) — theme.rs untouched (`keycap_bg`
  is reused).
- **Tests**: `Shift`+arrow grows/plain clears; `Ctrl+A`/`Ctrl+Shift+→`;
  replacing the selection by typing; `Backspace`/`Delete` delete the whole selection; a multi-line
  delete joins + syncs `misspelled`; `Shift` navigation is `Moved`+revision
  unchanged, an edit is `Edited`+revision grows; the render carries the `keycap_bg`
  background (TestBackend); paste replaces the selection. **915 unit tests green** (+9), 33 `#[ignore]`, clippy
  `-D warnings`/fmt clean. No live run needed (a TUI widget, covered by
  TestBackend); spec §11.5/the help overlay/the status bar will be updated in stage B (copy +
  moving Quit from `Ctrl+C`→`Ctrl+Q`/`F10` — that's when the feature becomes user-complete).

### Post-M9: InputBox — copy/cut + moving Quit (track "selection/undo/mouse", stage B of items 8–10) (done)
- The second stage of the "selection/undo/mouse" track
  ([docs/history/input-selection-undo-mouse.md](../../docs/history/input-selection-undo-mouse.md), stage B);
  branch `feat/input-clipboard`. Builds on stage A (selection). Decision points resolved
  by the user: `Ctrl+C` copies / `Ctrl+X` cuts; **Quit moves from
  `Ctrl+C` to `Ctrl+Q` + `F10`** (`Ctrl+C` freed up); `Ctrl+K` is replaced by shared
  undo — groundwork for stage C.
- **Moving Quit — across all four screens** (a coordinated edit, step B.0):
  `Ctrl+C → *Intent::Quit` lived in the chat screen (the main match plus the
  impersonation and confirmation-popup branches), the chat list (`widgets/chat_list`), settings
  (`settings/apply`), and the self-model screen (`self_model`). Everywhere it was replaced with `Ctrl+Q` (physical
  `q` via `physical_char`, layout-independent) **plus** `F10` (a second option — in case a
  terminal/DE intercepts `Ctrl+Q`). Hints updated: the status bar's `Ctrl+Q quit`, the help
  overlay and the list/settings help lines — `Ctrl+Q`/`F10`.
- **`Ctrl+Q` compatibility** (verified by reasoning): historically XON (resume) for
  flow-control XON/XOFF, but the application runs in **raw mode** (crossterm's `enable_raw_mode`
  clears `IXON`), so the terminal driver doesn't intercept it — it reaches the
  application (Linux/Windows). `F10` guards against rare interceptions (a multiplexer/DE);
  `F10` opens the emulator's menu in some Linux DEs, but that's dismissible — the keys
  cover for each other.
- **Copy/cut** (`screens/chat/input.rs`): `Ctrl+C` with a selection →
  `ChatIntent::CopyToClipboard(selected)` + clearing the selection (`clear_selection`); with no
  selection — a no-op (not quit). `Ctrl+X` → the same intent + `delete_selection()` +
  `mark_input_changed()`. The widget exposed `has_selection`/`selected_text`/`clear_selection`
  (made `pub`).
- **Side-effect wiring** (`app/runtime`): a new intent
  `ChatIntent::CopyToClipboard(String)` (modeled on `SetMouseCapture` — executed by
  `runtime`, not the orchestrator: the text is already at the UI). Intercepted **in
  `process_input_batch`** (which already has the `arboard` slot; `dispatch` lacks it and `screen`
  is immutable there) → `write_clipboard`; success is silent, a failure (headless Linux with no X11) —
  a `push_error` note in the feed. In `dispatch` — a defensive arm (never reached).
- **Coverage — chat-first** (Fork 6): selection + delete/replace work in all five
  consumers (stage A), but clipboard `Ctrl+C`/`Ctrl+X` are wired only in the chat's
  input box for now. In the list/settings/self-model screens `Ctrl+C` is freed up (a no-op) —
  wiring copy there is groundwork.
- **Docs**: spec §11.5 (explaining selection/copy/moving Quit) and §11.7
  (the key table: `Shift`+navigation/`Ctrl+A`/`Ctrl+C`/`Ctrl+X`; Quit `Ctrl+Q`/`F10`),
  README (the key table) updated; `Ctrl+K` unchanged for now (undo — stage C).
- **Tests**: chat (`Ctrl+C` copies the selection → `CopyToClipboard`, clears the selection,
  text unchanged; `Ctrl+X` cuts → the text shrinks; `Ctrl+C` with no selection — a no-op;
  `Ctrl+Q`/`F10` quit; impersonation/the confirmation popup — quit via `Ctrl+Q`/`F10`);
  chat list/settings/self-model (`Ctrl+Q`/`F10` → Quit, `Ctrl+C` is no longer quit);
  layout (`Ctrl+й` physical Q → quit). The former `ctrl_c_quits*` tests were renamed/
  rewritten. **916 unit tests green** (+1 net; 6 rewritten), 33 `#[ignore]`,
  clippy `-D warnings`/fmt clean. A live run is the track's final manual step.

### Post-M9: InputBox — undo/redo (track "selection/undo/mouse", stage C of items 8–10) (done)
- The third stage of the "selection/undo/mouse" track
  ([docs/history/input-selection-undo-mouse.md](../../docs/history/input-selection-undo-mouse.md), stage C);
  branch `feat/input-undo`. **Widget only** `widgets/input_box.rs` + consumers
  (replacing `Ctrl+K`). A shared undo model across **all five** `InputBox` consumers.
- **Model — a stack of snapshots** `(lines, cursor)` with coalescing (not operational
  records — simpler and provably correct; the field is short). Fields `undo`/`redo: Vec<Snapshot>`,
  `last_edit_kind: Option<EditKind>` (`Insert`/`Delete`/`Structural`), a ceiling
  `UNDO_CAP=200`. `record_undo(kind)` at the start of every mutator writes a snapshot **before**
  the edit; coalescing: consecutive edits of the same class (except `Structural`) merge
  into a single unit; **a typing run breaks on whitespace** (word-granular — `insert_char` on
  whitespace clears `last_edit_kind`); navigation/selection (the `on_key` nav branch,
  `select_all`) break coalescing → the edit after them is a new unit; any edit
  clears `redo`.
- **`undo()`/`redo()`** (`Ctrl+Z`/`Ctrl+Y` in `on_key`, layout-independent):
  restore a snapshot (a shared `restore` — lines+cursor, clearing selection/highlighting,
  invalidating the item-7 cache), pushing the current state onto the opposite stack. They only
  return `Edited` when something actually changed (otherwise `Moved` — a no-op on an empty stack).
- **Consumer boundaries**: `set_text`/`clear` (a programmatic replacement — loading
  someone else's draft, sending, `restore_input`) **clear the history** (`Ctrl+Z` shouldn't
  resurrect someone else's context). `clear_undoable` (`Ctrl+K`) — writes a snapshot and
  clears the content, **without** touching the history → `Ctrl+Z` brings it back.
- **`Ctrl+K` → a special case of undo** (a user decision): the previous toggle semantics
  (`cleared`/`clear_or_restore`) were **removed**; `Ctrl+K` clears, `Ctrl+Z` restores.
  The consumers (chat/rename/settings/search/self-model) were switched from
  `clear_or_restore()` to `clear_undoable()`; `Ctrl+Z`/`Ctrl+Y` reach `on_key`
  through their `_` branch.
- **Replacing/deleting a selection — a single undo unit**: `delete_selection` was split into a
  public one (`Ctrl+X` cut — writes a snapshot + deletes) and a private `remove_selection`
  (no snapshot) — mutators (`insert_char`/`backspace`/…) write **their own** snapshot and
  call `remove_selection`, so "type/delete over a selection" undoes as a whole. A no-op
  at a boundary (`Backspace` at the start / `Delete` at the end with no selection) — no unit recorded.
- **Invariants preserved**: undo/redo go through `touch()` (invalidating the item-7 cache +
  clearing the selection); with tool delegation (`delete_word_left`→`backspace`), the double
  `record_undo(Delete)` **coalesces** — no extra snapshot.
- **Docs**: spec §11.5/§11.7, README, the help overlay (`Ctrl+Z`/`Ctrl+Y`, `Ctrl+K`).
- **Tests**: a typing run = a single unit + redo; a word-granular break on whitespace; navigation
  breaks coalescing; `insert_str` — its own unit; an edit clears redo; `set_text`
  clears the history; `Ctrl+K`→`Ctrl+Z`; a no-op undo/redo → `Moved`; `UNDO_CAP` evicts;
  undoing a selection replacement. The previous 6 `cleared`/`clear_or_restore` tests were replaced;
  consumer tests (chat_list rename, settings editor) — via `Ctrl+K`→`Ctrl+Z`.
  **920 unit tests green** (+4 net), 33 `#[ignore]`, clippy `-D warnings`/fmt
  clean. A live run — the track's final manual step (stage D — mouse — remains).

### Post-M9: InputBox — mouse in the field (track "selection/undo/mouse", stage D of items 8–10) (done)
- The final stage of the "selection/undo/mouse" track
  ([docs/history/input-selection-undo-mouse.md](../../docs/history/input-selection-undo-mouse.md), stage D);
  branch `feat/input-mouse` (off `feat/input-undo`). Builds on stage A (dragging grows the
  selection). Left-clicking in the **chat's** input box places the cursor, dragging —
  selects. **Only with mouse capture (`Ctrl+W`)** (otherwise crossterm gets no mouse
  events — native terminal selection takes over); there's no separate toggle, it's the
  same capture used for the wheel.
- **Widget** `widgets/input_box.rs`: a new field `last_area: Option<Rect>` (the inner
  text area of the last render, after the border and the `❯` column) — set in `render`
  before the single/multiline branch (the same `inner` feeds `render_single_line`). A private
  `place_cursor_at(mx,my) -> bool` — **the inverse of wrap layout** (screen
  coordinates → a text position): multiline `vrow = (my−area.y)+scroll`, `vcol =
  mx−area.x`, takes `rows_cached(last_width)` (the item-7 cache!), inside a row the
  logical column comes from `col_for_visual` (which already handles "past the end → the
  end of the row" + a soft-wrap rollback + **snapping to a cluster boundary**, item 1);
  a click below the last row → the end of the text; single-line —
  `col_at_width(hscroll+vcol)`+snap. Public
  `mouse_press` (places the cursor + `anchor = cursor` → starts an empty selection) and
  `mouse_drag` (moves the cursor, `anchor` stays → the selection grows).
- **Invariants preserved**: a click/drag only moves the cursor/selection → `place_cursor_at`
  **doesn't** call `touch()` (the item-7 wrap-cache revision doesn't grow — the geometry doesn't change)
  and **doesn't** wake `mark_input_changed` (no `SetDraft`/spellcheck debounce); it resets
  `last_edit_kind` (a click breaks undo coalescing, like navigation). Redraw is provided by the
  `runtime` loop (`dirty` on any terminal event).
- **Screen** `screens/chat/input.rs::handle_mouse`: alongside the previous `ScrollUp/ScrollDown`,
  added `Down(MouseButton::Left)` → `input.mouse_press` and `Drag(Left)` →
  `input.mouse_drag`, **gated on `impersonation.is_none()`** (during impersonation the
  field is hidden, `last_area` is stale). The previous overlay/help/popup guard is preserved;
  a click outside the input area (into the feed) is a no-op (feed selection — "deferred beyond M3").
  `MouseButton` was added to the `chat/mod.rs` import.
- **Coverage — chat-first** (like stage B): mouse-in-field was wired only for the main
  chat input box (`runtime` only forwards `Event::Mouse` when `active.is_chat()`); other
  `InputBox` consumers (rename/settings/self-model) don't get mouse forwarding — groundwork.
- **Groundwork** (not in stage D): double/triple click (word/line — crossterm doesn't give it
  directly, would need its own time-based detector), autoscroll on dragging to an edge, mouse-in-field
  in non-chat consumers, feed selection.
- **Docs**: spec §11.3 (click/drag — new consumers of `Ctrl+W` capture) and §11.5, README,
  the help overlay (`F1`/`?`), the design plan (all A–D done).
- **Tests**: the widget (`place_cursor_at` — mapping a click to a position, past the end → the end of the
  row, below → the end of the text, snapping to the ❤️ cluster, outside the area/before a render → a no-op;
  `mouse_press`+`mouse_drag` build a selection, a click with no drag is empty, a drag through
  soft wrap follows logical coordinates); the screen (`handle_mouse`: `Down`+`Drag` in
  the field build a selection via `last_area_for_test`; a click into the feed doesn't move the cursor).
  **931 unit tests green** (+11), 33 `#[ignore]`, clippy `-D warnings`/fmt clean.
  A live run (click/drag on a real terminal) — the final manual step for the whole
  track (A–D). **The "selection/undo/mouse" track (stages A–D) is complete.**

### Post-M9: line breaks on unix terminals — the kitty protocol + Alt+Enter (audit item 11) (done)
- Closed **audit item 11** of InputBox (groundwork from docs/history/input-selection-undo-mouse.md §9):
  on a "bare" unix terminal, the legacy encoding sends the **same** CR for both
  `Shift+Enter` and `Enter`, so line breaks in the input box weren't available there at all
  (Windows unaffected — the Console API reports modifiers). A runtime-layer issue, not the widget.
- **Enabling the kitty keyboard protocol** (`app/runtime/mod.rs`, `#[cfg(unix)]` next to
  bracketed paste): if the terminal supports it (`crossterm::terminal::
  supports_keyboard_enhancement()`), we push `PushKeyboardEnhancementFlags(
  DISAMBIGUATE_ESCAPE_CODES)` — the terminal starts reporting modifiers for special keys,
  and `Shift+Enter` becomes **distinguishable** from `Enter` (and `Shift`+arrows — from bare
  arrows, which as a bonus enables keyboard-driven selection from stage A). We pop it
  (`PopKeyboardEnhancementFlags`) on exit and in the panic hook (harmless on an empty stack).
  **The `disambiguate` level was chosen deliberately** — it does NOT affect regular typing or
  a lone `Shift`+character (text arrives as-is): `?` (Shift+/) still comes in as a plain
  `Char('?')`+`NONE`, emoji input, and layout-independent parsing of Ctrl shortcuts
  (`shared::keys::physical_char`, Cyrillic) don't regress (unlike
  `REPORT_ALL_KEYS`/`REPORT_EVENT_TYPES`, which would introduce release events and escaping for
  every key). On Windows the block under `#[cfg(unix)]` doesn't compile (imports are also
  cfg-gated — no unused warning).
- **`Alt+Enter` — a fallback line break** for terminals **without** the protocol: `Alt+Enter`
  arrives as `Enter`+`ALT` via the ESC meta prefix and is recognized even on legacy
  terminals (unlike the indistinguishable `Shift+Enter`). Adopted in **all three**
  multiline fields: chat (`screens/chat/input.rs`), a profile's system message/greeting
  (`screens/settings/apply.rs`, only `editor.multiline`), the self-model editor
  (`screens/self_model.rs`). The match was widened from `(Enter, SHIFT)` to
  `(Enter, m) if m.intersects(SHIFT | ALT)` — a bare `Enter` still sends/
  commits. On Windows `Alt+Enter` is often intercepted by the emulator (full screen) — but
  `Shift+Enter` still works there, so the overlap is harmless.
- **Docs**: spec §11.5 (the protocol + `Alt+Enter`) and §11.7 (the key table), README,
  the help overlay (`F1`/`?`: "Shift+Enter / Alt+Enter — line break"),
  docs/history/input-selection-undo-mouse.md §9 (groundwork closed).
- **Tests**: chat (`shift_and_alt_enter_insert_newline_not_send` — both insert a break,
  a bare Enter still sends the whole multiline input), settings
  (`alt_enter_also_inserts_newline_in_multiline_editor`), self-model
  (`alt_enter_inserts_newline_in_editor`). The wrap cache/selection unaffected.
  **934 unit tests green** (+3), 33 `#[ignore]`, clippy `-D warnings`/fmt clean.
  A live run of the kitty protocol on a real unix terminal (not reproducible on
  Windows) — the final manual step.

### Post-M9: InputBox — API hygiene (audit items 12–15) (done)
- The final part of the InputBox audit: four "API hygiene" items — a clean refactor/
  documentation with no user-behavior change. Branch `feat/input-box-hygiene`.
- **(12) `RenderOpts` instead of six positional arguments + a configurable placeholder**
  (`widgets/input_box.rs`, a precedent — `StatusModel`, SOLID stage 4a): `render(frame,
  area, opts: RenderOpts, palette)` — `RenderOpts { title, focused, command, placeholder }`
  (the palette is separate, like `StatusModel`). The placeholder for an empty, unfocused field
  used to be **hardcoded** ("type a message…") right into the generic widget — semantically
  foreign for settings/rename/search fields (they were only saved by always being
  `focused`, so the placeholder never rendered). A constructor `RenderOpts::focused(title)` —
  the typical case of modal fields (no placeholder/command highlighting); the chat screen passes
  the full literal with computed `focused`/`command` and its own placeholder. All five
  callers (chat/rename/settings editor/search/self-model) updated.
- **(13) `Ctrl+K` no longer duplicated across five screens**: clearing the field (`clear_undoable`,
  returned by `Ctrl+Z`) is already handled by `InputBox` itself in `on_key` (added in stage C
  undo). Removed **five** duplicate branches in consumers (chat `input.rs`, chat_list's
  `on_key_rename`, settings `apply.rs`/`search.rs`, the self-model editor) — `Ctrl+K`
  now falls through to their shared `_` path in `on_key`, where the needed side effects already exist
  (`mark_input_changed`/`spell_dirty` via `.edited()`; `editor.error = None`;
  `search_filter()`). Byte-for-byte behavior; a now-unused `let
  ctrl` in `on_key_rename` was also removed. Only one `Ctrl+K` branch remains — clearing the
  entire self-model with confirmation (`self_model.rs`'s non-editor path) — a different
  semantics, not clearing a field.
- **(14) The two definitions of "word" documented as a known divergence** (`word_left_col`):
  word navigation/deletion (`Ctrl+←/→`, `Ctrl+Backspace/Delete`) go by the
  whitespace/non-whitespace class (punctuation is part of the word), while spellcheck
  segments by its own rules (`features/spellcheck/segment.rs`, punctuation is a separate
  class). A deliberate simplification (as in large editors); no need to reconcile.
- **(15) The ZWJ/flag-width boundary documented** (a module doc in `shared/wrap.rs`):
  `width_at` handles VS16 and the skin-tone modifier, but ZWJ families (`👨‍👩‍👧`) and flags
  are measured by scalars — there's no "correct" answer (terminals render them
  differently). Cursor/navigation go by grapheme clusters (UAX #29) — only the width diverges.
- **Tests**: `placeholder_is_configurable_on_unfocused_empty_field` (the placeholder is drawn
  from `RenderOpts`, not hardcoded); the previous consumer tests for `Ctrl+K`→`Ctrl+Z` (chat_list
  rename, settings editor) stay green through the delegated path. **935 unit tests green**
  (+1), 33 `#[ignore]`, clippy `-D warnings`/fmt clean. A pure hygiene pass (no engine).
  **The InputBox audit (items 1–15) is complete.**

### Post-M9: spellcheck popup — selection style now matches the rest of the lists (done)
- **Symptom** (branch `fix/suggest-popup-selection-style`): the spellcheck
  suggestion popup (`Ctrl+G`) highlighted the selected item by **inverting
  the whole line** (`highlight_style(Style::new().reversed())`) and with no
  rail, while every other list in the app had long since settled on a
  different style: **a soft backdrop** `bg(palette.keycap_bg)` + **a green
  rail `▌`** (`palette.success`) on the selected line — the chat list
  (`widgets/chat_list.rs`, `item_line`), the settings screen's section
  menu and fields (`screens/settings/render.rs` + `render_field_line`),
  the "self-model" screen (`screens/self_model.rs`). The popup stood out
  from the rest.
- **Why this style, not reverse video** (the reasoning was already
  recorded for the settings section menu and carried over into the new
  code): `reversed()` swaps `fg↔bg` **per span independently** — the rail
  `▌` (a left half-block) ends up smeared over ~1.5 columns, and different
  spans of the line get different backgrounds. A uniform backdrop
  `keycap_bg` + a rail on top of it read cleanly.
- **The fix** (`screens/chat/popups.rs::render_suggest`): items are built
  via `.enumerate()`, the selected one gets a rail prefix `▌ ` in
  `success` color, the others get a matching-width indent (the text
  doesn't "jump" as the selection moves); `highlight_style` →
  `Style::new().bg(palette.keycap_bg)`. The selection index
  (`popup.selected.min(len-1)`) is computed once and reused for the
  `ListState`. `▌` is WGL4 — conhost compatibility mode still needs no
  substitution (like the feed's role rails and the `█` scrollbar).
- **A comment was tightened along the way** in `handle_suggest_key`: the
  full redraw fallback when closing the popup used to be justified by the
  selected line carrying `REVERSED`. The `keycap_bg` backdrop is, for
  ratatui 0.1.2, just as "visible on an empty cell" a style
  (`bg != Reset`, see architecture §4), so the mechanics are unchanged,
  but the wording now matches the fact.
- **Tests**: `suggest_popup_selection_matches_other_lists` (rendered in
  `TestBackend`: the rail is present and green, the backdrop is
  `keycap_bg`, no cell of the selected line is reversed).
  **Mutation-tested** — reverting to `.reversed()` fails it. **1180 unit
  tests green** (+1), 53 `#[ignore]`, clippy `-D warnings`/fmt clean. **No
  live run needed** (pure UI without engine or memory involved, covered
  by `TestBackend`).

### Post-M9: universal layout-independent hotkeys — stage 1, Windows (done)
- **Problem**: `Ctrl+<letter>` shortcuts were layout-independent for exactly
  **one** layout — `shared/keys.rs::physical_char` was a hardcoded table for the
  standard Russian JCUKEN. Under Greek/Hebrew/Georgian/Bulgarian/Armenian/Thai/
  Turkish/… the character passed through unchanged, the match against `'q'`/`'l'`
  failed, and every shortcut was dead. Research —
  [docs/research/layout-independent-hotkeys.md](../../docs/research/layout-independent-hotkeys.md),
  decision points R1–R5 accepted by the user per the recommendations 2026-07-24;
  branch `feat/universal-hotkeys-win`.
- **Key insight (from crossterm's own source)**: on Windows the character we
  receive is not raw input — for `Ctrl+<letter>` the console delivers a C0 code,
  and crossterm *computes* the character itself via
  `ToUnicodeEx(vk, active layout)` (`event/sys/windows/parse.rs::get_char_for_key`),
  discarding the VK/scan code. So the character can be **inverted with the mirror
  API**: `VkKeyScanExW(ch, hkl)` → VK → `MapVirtualKeyExW(vk, MAPVK_VK_TO_VSC, hkl)`
  → **scan code** → one static "Set 1 scan code → QWERTY" table (~47 entries,
  a hardware standard, one table for all languages forever). That's the whole
  mechanism: **no per-language data**, covers every installed layout including
  ones that don't exist yet. The static tables approach was rejected as the
  mechanism (§4A of the research): one script ≠ one layout (Bulgarian BDS vs
  Phonetic, Armenian East/West, Arabic 101/102 — a char-keyed table can't know
  the user's national variant; the OS can).
- **Tier ladder** (`hotkey_char(&KeyEvent) -> Option<char>`, the new single entry
  point): (0) **ASCII short-circuits** — never remapped by position, so on
  AZERTY/QWERTZ/Dvorak a shortcut still belongs to the key *labeled* with that
  letter (previous behavior, and what users expect); (1) Windows, **active
  layout** (`GetForegroundWindow`→`GetWindowThreadProcessId`→`GetKeyboardLayout`,
  mirroring crossterm) — the *exact* inverse, authoritative, also handles
  non-standard geometries like Russian Typewriter; (2) the static **JCUKEN**
  table; (3) Windows, **installed layouts** (`GetKeyboardLayoutList`) for
  characters the table doesn't know; (4) pass-through.
- **Why the table sits BETWEEN the two Windows tiers** (deviation from the
  research sketch, which put all WinAPI first): under conhost the foreground
  window's layout can't be queried (crossterm documents this) → tier 1 returns
  `None`, and probing installed layouts becomes a **guess** — with both Russian
  and Serbian installed the same letter sits on different keys, so the guess
  could regress today's Russian-on-conhost users. Keeping the known-good table
  ahead of the guess makes the change **strictly non-regressive**.
- **Call-site sweep**: 9 sites in 6 files (`screens/chat/{input,popups}.rs`,
  `screens/settings/apply.rs`, `screens/self_model.rs`, `widgets/chat_list.rs`,
  `widgets/input_box.rs`) moved from `keys::physical_char(c)` (inside a manual
  `if let KeyCode::Char(c)`) to `keys::hotkey_char(&key)`. The `KeyEvent`-shaped
  signature is deliberate: the future unix tier (below) arrives as a **field on
  the event**, so that upgrade is a one-file change instead of a second sweep.
  `physical_char` became a `#[cfg(test)]` pure core (table + lowercase);
  `is_slash_key` unchanged (both `/` and `.` are ASCII → not remapped, R4 defer).
- **Dependencies**: `windows-sys` (already direct — Job Object, DPAPI) gained
  `Win32_UI_Input_KeyboardAndMouse` + `Win32_UI_WindowsAndMessaging`. No new
  crates. Code lives behind `#[cfg(windows)] mod win_layout` in `shared/keys.rs`
  (precedent — `shared/secrets.rs::dpapi`, `shared/sandbox.rs`).
- **Unix is a separate mechanism, not a gap in this one**: the kitty keyboard
  protocol already carries the answer — the **base layout key** ("the key
  corresponding to the physical key in the standard PC-101 layout") of the
  `REPORT_ALTERNATE_KEYS` (0b100) enhancement — but **crossterm 0.29 parses only
  the shifted alternate and drops it** ([crossterm#968](https://github.com/crossterm-rs/crossterm/issues/968),
  open, no PR), so pushing the flag today gains nothing. Plan: contribute
  upstream (precedent — mermaid-text #29/#30 → 0.56.1), then prefer
  `base_layout_code`; recorded in docs/roadmap.md. Note the irony found during
  research: on kitty-protocol terminals our existing `DISAMBIGUATE` push
  *replaces* the terminal's own legacy fallback with faithful layout reporting —
  the **VTE family** (GNOME Terminal & co., which hasn't shipped the protocol)
  falls back to the Latin group itself and works for every language with no
  effort on our side.
- **Tests**: pure (table lookups, `hotkey_char` reads character keys only, ASCII
  pass-through, unknown characters); the **scan-code table** gate (letter rows +
  digits/punctuation + non-character keys like Esc/Tab/Space → `None`); and two
  OS-path tests that are machine-independent by construction — Latin letters
  resolve through installed layouts to *distinct* ASCII keys (true on QWERTY,
  AZERTY, QWERTZ alike), and a **self-calibrating cross-check**: if the standard
  Russian layout is installed (probed via a sentinel), the OS lookup must agree
  with the static table on all 26 characters, otherwise the test announces a skip
  (CI has no Russian layout; a Typewriter-only machine would legitimately
  disagree). **1273 unit tests green** (+6), 58 `#[ignore]`, clippy
  `-D warnings`/fmt/`cyrillic_scan` clean.
- **Live run — GO** (this machine, real Windows layouts, temporary diagnostic
  test removed afterward): the full OS pipeline resolved `д`→`l`, `й`→`q`,
  `ф`→`a`, `я`→`z` through **both** the active and the installed-layout tiers,
  agreeing with the static table; the self-calibrating cross-check ran (not
  skipped) over all 26 characters. **Bonus found in the run**: the resolver also
  fixes characters the table never had *within Russian* — `ю`→`.`, `ж`→`;`,
  `э`→`'`, `б`→`,`, `х`→`[` sit on punctuation keys, outside the 26 letter
  positions, so those `Ctrl` combos were dead before. Greek/Hebrew/Turkish
  characters returned `None` (those layouts aren't installed here) and correctly
  fell through to pass-through. A full interactive TUI check under a switched
  layout needs a real terminal — left to the user.

### Post-M9: universal layout-independent hotkeys — stage 3, upstream crossterm (submitted)
- **Stage 3** of the track (research
  [docs/research/layout-independent-hotkeys.md](../../docs/research/layout-independent-hotkeys.md) §4 C,
  fork R2): the unix half of layout independence isn't ours to write — the kitty
  keyboard protocol already carries the **base layout key** ("the key
  corresponding to the physical key in the standard PC-101 key layout"), but
  crossterm 0.29 parses only the shifted alternate and drops it
  ([#968](https://github.com/crossterm-rs/crossterm/issues/968), open since Feb
  2025, **zero comments**, no competing PR). So the work was an upstream
  contribution — precedent: mermaid-text #29/#30 → 0.56.1.
- **Patch** (submitted as
  [crossterm#1074](https://github.com/crossterm-rs/crossterm/pull/1074),
  +137/−15): the `CSI u` parser reads **both** alternates positionally — which
  also fixes a latent bug, since any alternate may be empty
  (`CSI 1076::108;5u`) and the old `codepoints.next()`, reached only under
  SHIFT, would then hand out the wrong slot; the base layout key is exposed as
  `KeyEvent::base_layout_code: Option<KeyCode>` (mirroring the existing
  enhancement-gated `kind`/`state` fields) plus a `with_base_layout_code`
  builder.
- **The one design decision**: the field takes **no part in
  `PartialEq`/`Hash`**. It describes the same key press rather than identifying
  it, and including it would silently break the ubiquitous
  `event == KeyEvent::new(KeyCode::Char('c'), CONTROL)` comparison for every
  application the moment it enables `REPORT_ALTERNATE_KEYS` — making the feature
  unusable. crossterm's manual impls destructure `KeyEvent` exhaustively, so
  this is an explicit `base_layout_code: _`. (Derived `PartialOrd`/`Ord` do
  include it, inconsistent with `Eq` — but they already disagree via
  `normalize_case`; pre-existing wart left alone, offered to the maintainers.)
- **Verification without a local unix toolchain**: no WSL at first, so the patch
  was checked by `cargo check --target x86_64-unknown-linux-gnu` locally +
  a throwaway workflow in our own repo (GitHub blocks Actions on forks until
  enabled by hand) that clones the patched fork and runs its suite on ubuntu.
  A local "just un-cfg the unix parser on Windows" attempt was **abandoned** —
  it cascaded into un-gating `InternalEvent` variants and then broke exhaustive
  matches in the Windows code, i.e. each hack lowered the fidelity of what was
  being tested. After the user installed WSL (**Ubuntu 24.04**, chosen to match
  `ubuntu-latest` in both CIs), everything was re-run natively: **119 crossterm
  tests green**, fmt/clippy clean, and — the load-bearing detail — **all
  pre-existing tests passed unchanged**, which is what makes "equality is
  untouched" concrete rather than asserted.
- **End-to-end spike caught a design error** (§4 C.2): our tree with
  `[patch.crates-io] crossterm = { path = … }` + the tier-0 branch, run on
  Linux. The base layout key must **not** be honoured for an ASCII character —
  on AZERTY the key labelled `A` sits at the US `Q` position, so it arrives as
  `Char('a')` with base layout key `q`, and taking it unconditionally would turn
  `Ctrl+A` (select all) into `Ctrl+Q` (**quit**) for every AZERTY user. Tier 0
  therefore belongs **after** the ASCII short-circuit — the same rule that
  protects Latin layouts in the Windows tier. Spike results: Greek `λ`, Hebrew
  `ק`, Cyrillic `д` resolve through the protocol to `l`/`e`/`l`; AZERTY `a`/`q`
  stays `a`; without the enhancement the table still answers. Our full suite on
  Linux: **1271 passed** (the delta from 1273 on Windows is exactly the
  `#[cfg(windows)]` tests), clippy `-D warnings` clean. The spike is
  deliberately **not committed** (it cannot build without the patched
  crossterm) — the research doc is its durable form.
- **Our side stays put until an upstream release** (bump → push
  `REPORT_ALTERNATE_KEYS` → add the tier-0 branch; no call-site changes thanks
  to the `KeyEvent`-shaped `hotkey_char` from stage 1). Timing caveat recorded
  in the roadmap: crossterm merges PRs regularly, but **the last crates.io
  release was 0.29 in April 2025** — the release, not the review, is the long
  pole. No unit-test count change in this repo (docs only).

### Post-M9: spellcheck skips URLs and email addresses (done)

- **Asked for directly**: the input box's spellcheck shouldn't touch URLs — and,
  once that landed, email addresses too. It was underlining a pasted link word by
  word — `github`, `vshylov`, `mindfork`, `blob` — i.e. the loudest noise lands
  on exactly the text a user *pastes* rather than types, and none of it is
  correctable. Branch `fix/spellcheck-skip-urls` (a simple task by AGENTS.md §1:
  one module, no cross-layer contract, no new dependency — no design doc).
- **The fix goes in segmentation, and that's the whole reason it is small.**
  `segment::words` has exactly two callers, both in `SpellChecker`
  (`misspellings` for the underlines, `misspelled_word_at` for the `Ctrl+G`
  popup), so skipping a link there covers both with no second rule to keep in
  sync — and the `chat_list` rename field, which shares the checker, comes
  along for free. `words` skips a link span whole rather than filtering
  afterwards, so no word can even start inside one; spans are
  whitespace-delimited and words never contain whitespace, so a word is always
  entirely inside or entirely outside one, and the character offsets after a
  link still address the original line (pinned by a test — those offsets are
  what draws the underline).
- **Four shapes, deliberately a heuristic and not a parser**: an explicit
  scheme (matched *anywhere* in the token, so `(https://x)` counts without
  trimming games), a `www.` prefix, a bare domain — the last one because
  `github.com/foo` is what people actually paste — and an email address.
  Surrounding punctuation is trimmed, so a trailing sentence period, `«…»` or
  `<user@example.com>` doesn't hide the link.
- **The load-bearing detail is the restriction on bare domains: lowercase
  ASCII.** Without it, a missing space after a period reads as a domain —
  `end.Next`, and its far more common Cyrillic equivalent — and the check would
  switch itself off for a genuine typo, silently. Requiring lowercase ASCII
  labels rules out both (the Cyrillic case by script, the English one by the
  capital that follows a period), while `example.com` and `sub.example.co.uk`
  still match. A digits-only last label (`3.14`) is not a TLD, so version
  numbers are unaffected. Filenames like `main.rs` do read as domains — that
  is a bonus rather than a cost: a filename isn't prose either.
- **The `@` inverts that restriction, which is why emails got their own
  branch rather than being folded into the domain rule.** An address is
  unambiguous by shape — there is no run-on sentence containing an `@` — so the
  host may be written in any case (`Vladimir.Shylov@Outlook.COM`), where a bare
  domain may not; the two cases are carried by a `DomainCase` parameter rather
  than by two copies of the label check. The local part keeps its own case and
  allows the characters people actually use (`._%+-'`), an optional `mailto:` is
  stripped, and the split is at the **last** `@`. Conversely, a bare `@` is not
  enough: `@username` has no domain, so a mention stays checkable.
- **Scope**: file paths are *not* covered — widening further would be a
  different feature. Neither are internationalized (non-ASCII) domains; the
  lowercase-ASCII rule is what buys the run-on-sentence guard.
- **Tests**: the four shapes skipped and the prose around them still checked;
  punctuation around a link; the run-on-sentence guard in both scripts plus a
  dotted abbreviation and `3.14`; a mention and a domain-less `a@b` staying
  checkable; offsets surviving a skipped link; and, in `check.rs`, that a URL is
  neither underlined nor offered suggestions. **Mutation-tested**: forcing
  `is_link_token` to `false` fails exactly the four URL tests, and forcing
  `is_email` to `false` fails exactly the email one — while the two negative
  guards stay green in both runs, as scope pins should. **1756 unit tests
  green** (+7), 73 `#[ignore]`, clippy `-D warnings`/fmt/`cyrillic_scan`/
  `link_check` clean.
- **A live run isn't required** (AGENTS.md §3): pure text segmentation inside
  one feature module — no engine, memory, tool or provider path is touched.
- Docs: spec §11.5 (the rule and its boundary; the same bullet also corrected a
  stale claim that segmentation uses `unicode-segmentation` — it has been our
  own scanner since M3).

### Post-M9: `Home`/`End` as a ladder of stops (done)

- **Asked for directly**: `End` moved to the end of the row a wrapped line was
  broken into, and there was no way short of `Ctrl+End` — which leaves for the
  end of the *whole text* — to reach the end of the line itself; same for
  `Home`. Then, on the same branch, **`Home` was asked to stop at the first
  non-whitespace character first** ("smart home"). Branch
  `feat/input-home-end-toggle` (a simple task by AGENTS.md §1: one widget, no
  cross-layer contract, no new dependency — no design doc).
- **The steps are told apart by the cursor's position, not by counting
  presses.** `move_home`/`move_end` compute the ladder of stops and hand out
  **the next one after where the cursor already is** (the first stop if it is at
  none). Stateless, so nothing has to be reset by the many other things that
  move the cursor (typing, paste, undo, a mouse click, `activate_chat`) — a
  press counter would need clearing at every one of them, and forgetting one is
  a silent bug. It also does the useful thing when the cursor reached a stop
  **by typing** rather than by `Home`, which is the common case at the end of a
  line; that is the rule large editors use.
- **The `Home` ladder, and why the third stop is conditional**
  (`home_stops`): the row's first non-blank → the row's start → **the line's**
  first non-blank → the line's start, deduplicated by value. The line-level text
  stop is only included when it lies **before** the row's start, i.e. on the way
  left from a later row of a wrapped line: on the line's first row it is already
  the row's own text stop, and in the pathological case of indentation wider
  than the field it would make `Home` jump *forward*. With the guard every case
  came out sane, checked by probing the real stop lists rather than by reasoning
  alone — an unindented line collapses to the two steps it had before, an
  indented wrapped line gets three from its bottom row.
- **The other boundaries coincide where you would expect them to**, so no case
  needs a special branch: on a line's last visual row the row end *is* the line
  end, so `End`'s second step is simply a no-op there. `End` deliberately gets
  **no** trailing-whitespace stop (nobody indents the right margin), and
  `single_line` mode keeps `Home` at column 0 — a settings path that starts with
  an accidental space is easier to fix from there than from its text.
- **A whitespace-only row has nothing to skip to**, so `first_non_blank` yields
  the range's start and the stop collapses instead of throwing the cursor to the
  far end of the blanks.
- **The line-level steps stop at their own line** — they use
  `self.lines[self.row]`, never the visual-row table, so they cannot run past a
  real `\n` into a neighbouring line (pinned by its own test, since a wrapped
  line's row table spans the whole text).
- **A pre-existing invariant kept the change small**: `col_for_visual` already
  rolls back off a soft wrap (`is_soft`), so the first `End` never yields a
  position that renders at the start of the *next* row — which is what makes
  "already at a stop" a well-defined comparison.
- **Tests**: the full ladder in both directions (row → line → a further press
  staying put), the "stays on its own logical line" guard, the indented line
  (including `Home` pressed from *inside* the indentation), the indented wrapped
  line's three-step ladder, and the all-blank row; the existing
  `home_end_act_on_visual_row` is unchanged and still green — an unindented
  line's first press behaves exactly as before. **Mutation-tested**: dropping
  the row-text stop, the line-text stop, the blank-row fallback or either
  toggle fails exactly its own test(s) and nothing else. **1792 unit tests
  green** (+5), 75 `#[ignore]`, clippy `-D warnings`/fmt/`cyrillic_scan`/
  `link_check` clean.
- **A live run isn't required** (AGENTS.md §3): cursor movement inside one
  widget — no engine, memory, tool or provider path is touched.

### Post-M9: pasting an image from the clipboard (done)

**What.** `/image paste` and `Ctrl+V` stage the image sitting on the system clipboard, so
a screenshot never has to be saved to a file first. The last deferred item of the
multimodality track (spec §9.10).

**The finding that shaped it: `Ctrl+V` alone cannot work.** The app has never had a
`Ctrl+V` handler — pasting works because the *terminal* injects the clipboard text, which
unix delivers as a bracketed-paste event and Windows as a run of ordinary key events that
`chunk_batch` reassembles. An image produces **no text**, so the terminal injects nothing
and the app sees nothing at all. Windows Terminal compounds it by binding `Ctrl+V` to its
own paste and never forwarding the key. This is the same shape as the known
supplementary-plane limitation recorded in this file: a paste that yields no key events
cannot be observed. Hence two routes, and the **command** is the reliable one:
`/image paste` works in every terminal and is what the help overlay names; `Ctrl+V` is a
convenience where the key is forwarded at all.

**Key decisions.**

- **`Ctrl+V` with no image on the clipboard pastes text.** The help overlay has always
  advertised `Ctrl+V — paste`, and until now that was a statement about the terminal
  rather than about the app. On a terminal that forwards the key it was simply false.
  Making the handler fall back to text makes the promise true where it can be, and costs
  nothing where the terminal handles it first. A typed `/image paste` deliberately does
  **not** fall back: the user asked for an image, so an absent one is reported, naming
  `/image attach` as the route that does not involve the clipboard.
- **The clipboard is read in `runtime`**, not in the orchestrator — the same arrangement
  `Ctrl+C` uses, since only `runtime` holds the `arboard` client. The orchestrator is
  handed pixels (`AppCommand::ImagePaste(Box<ClipboardImage>)`) rather than a request to
  go and look, which also keeps it testable without a clipboard at all: the integration
  tests feed RGBA directly.
- **Un-encoded across the channel, encoded on the blocking pool.** arboard hands over raw
  RGBA (it normalizes `CF_DIB` / `image/png` / `NSImage` itself, so there is no container
  to sniff). Encoding a screenshot costs tens of milliseconds and the clipboard is read on
  the **input thread**, so the png is produced where every other image already is.
- **Always png**, unlike a file, where a photographic source becomes jpeg. The dominant
  clipboard image in a terminal is a screenshot and jpeg artifacts on small text are the
  expensive failure; the size that would argue for jpeg is already bounded by the same
  downscale every image gets.
- **A synthetic name and a colliding-proof source.** No file exists, so a pasted image
  takes the first free `clipboard*.png` and a `clipboard:<uuid>` source. Dedupe is by
  source, so a constant one would have made a second screenshot silently replace the
  first — the failure that would cost the user the thing they had just copied.
- **`arboard`'s `image-data` feature is now on.** The comment that turned it off cited the
  `image` crate it pulls; that crate has been a direct dependency since stage 1 of this
  track, so the original cost argument had expired.

**Tests.** Unit: `prepare_rgba` (raw RGBA to png, opaque input still png, downscale,
and every mismatched-buffer case refused rather than reinterpreted at a guessed stride —
including a size whose byte count overflows); the parser (`/image paste`, and a gate that
the usage line names every subcommand in both locales); the chat screen (both routes
produce an intent and differ only in the text fallback; the command is highlighted while
typing); the orchestrator (a paste stages and travels with the message, two pastes get
distinct names, a malformed buffer is refused with *its own* message — asserted through
the locale key, since the fixture runs in `ru`).

**Smoke — GO** (2026-08-13, Windows 11): `clipboard_image_round_trip`, `#[ignore]` because
it clobbers the developer's real clipboard, puts a 64x32 image on the system clipboard,
reads it back and encodes it — size preserved, colours intact (asserted as ">100 distinct
colours" rather than byte equality, since a platform may composite or reorder channels),
3045 bytes of png out. That is the check the roadmap asked for when it deferred this: only
a real clipboard can show the feature is actually wired on the platform.

**A live model run is not required** (AGENTS.md §3): this changes where an image's pixels
come from, not what is sent — the request path, the wire formats and the staging are the
ones stage 1 and 2 already covered live.

### Post-M9: `/exit` and `/quit` — a typed route out (done)

- **Why.** Quitting has had two keys since the selection/undo track moved it off
  `Ctrl+C`: `Ctrl+Q`, with `F10` as the second option "in case the terminal/DE
  intercepts `Ctrl+Q`" (spec §11.7). That pairing assumes a host claims at most one
  of them. VS Code's integrated terminal claims **both** — `Ctrl+Q` is an editor
  chord, `F10` is the debugger's "step over" — and there the app has no advertised
  exit at all, since the help overlay teaches exactly those two keys. A slash
  command is ordinary typed text and reaches the app whatever the host binds, so it
  is the one route that cannot be taken away. Same argument, already made once in
  this project: `/image paste` exists next to `Ctrl+V` because Windows Terminal
  keeps that key (spec §9.10).
- **Two spellings, not one.** `/exit` and `/quit` are what every REPL, shell and
  database client answers to; someone hunting for the way out types whichever they
  already know rather than opening the help they are trying to leave. Kept as one
  `ALIASES` table so the parser, the help label and the tests cannot drift — the
  test that pins the label iterates the table rather than repeating the strings.
- **It quits mid-answer, like the keys.** The check sits after the command chain
  but *before* `handle_enter`'s `generating` gate, which is what holds ordinary
  messages back. The test carries its control arm (`/exit please` during generation
  → `None`), so the assertion is about the command rather than about a gate that
  might simply not be there.
- **The trap this actually had: the command would come back as the draft.** Every
  keystroke sends `SetDraft`, so by the time `Enter` arrives the orchestrator has
  already been told the box holds `/exit`, and `AppCommand::Quit` writes it to the
  chat — the next launch would greet the user with the command they used to leave.
  Clearing the box is not enough on its own: `run_loop` reads the draft at the
  **top** of the iteration, and the tick that quits breaks out at the bottom, so the
  clearing edit is never picked up. One flush after the loop (before the caller's
  `AppCommand::Quit`, which the channel keeps ordered behind it) closes it. Found by
  reading the loop rather than by running it — the symptom only shows up on the
  *next* launch, which is the kind a live pass tends to walk past.
- **It is highlighted while being typed**, like every other command:
  `input_is_command` gained the parser, so the box turns the whole line the
  command colour and stops spellchecking it (spec §11.5). Two things fall out of
  reusing the parser rather than matching a prefix: a *malformed* `/exit now` is
  still highlighted — it is a command, not prose, and the highlight going away
  mid-typo would be a lie — while `/exiting` and "how do I quit vim?" stay plain
  text, which is exactly what happens to them on `Enter`. What the box shows and
  what `Enter` does come from the same function, so they cannot disagree.
- **A stray argument leaves a note, not silence.** `/exit now` reports instead of
  going out to the model, as `/reindex` and `/compact` do — and here the silence
  would read as "the app refused to quit". The message names the bare command *and*
  the two keys, so a mistyped quit still ends with a route (lessons §4); a gate test
  asserts both are present in every bundled locale. The message quotes the spelling
  the user typed, never the other one, which would read as a different command
  having been recognized.
- **Sizing the help row.** The commands tab is a fixed-width strip (76 columns) with
  no wrap, so a long description is silently clipped — and the first wording was
  89 columns in `ru`, where the label already costs 15. Measured both locales
  against the existing rows and shortened to fit inside the table's current
  envelope. (The hotkeys tab already overflows — `Ctrl+F` is 89 columns in `en` —
  which is a pre-existing clip, not this change's.)

**Tests** (+11). The parser: every alias bare, padded and upper-cased, driven off
`ALIASES`; trailing arguments rejected for both; the error names the typed spelling
and the argument and not the other spelling; neighbouring commands, longer words
that merely start with one (`/exits`, `/quitter`) and plain prose (`how do I quit
vim?`) all fall through as messages; the per-locale gate. The chat screen: both
spellings produce `Quit` and hand back an **empty** draft; quitting during
generation with its control arm; a mistyped quit notes and does not send; text that
only resembles the command is sent; and the highlight — both spellings, a malformed
one, `/exiting` and prose, all driven off `ALIASES`. The help overlay: the row is
present, last, and renders with its localized description, with the label checked
against `ALIASES`.

**A live model run is not required** (AGENTS.md §3): this is input-box parsing and
UI routing — nothing on the engine, memory or tool paths. The one thing unit tests
cannot reach is the flush itself, which lives in `run_loop` (no TTY under test):
the screen-level test asserts the empty draft is handed back, and that it *reaches*
the orchestrator wants a real terminal — type `/exit` with text in the box, relaunch,
and the box should be empty.

### Post-M9: command-only control — stage 1 (typed routes for the chords) (done)

- **Why.** `/exit` existed because VS Code's integrated terminal claims *both*
  advertised quit keys. That argument was never specific to quitting: measured
  against VS Code's own `DEFAULT_COMMANDS_TO_SKIP_SHELL` (read from
  `src/vs/workbench/contrib/terminal/common/terminal.ts`, `main` as of
  2026-08-14) the host also takes `Ctrl+P`, `Ctrl+E`, `Ctrl+F`, `Ctrl+K`, `F1`,
  `F3`, `F5` and `F10`, so the settings screen, in-feed search, take-back,
  copy-conversation, the self-model screen and the help dialog were **all
  unreachable there**. In a browser tab (JupyterLab) the loss is different and
  worse: `Ctrl+N`/`Ctrl+T` never arrive, and `Ctrl+W` **closes the tab the
  session runs in**. The design doc is
  [docs/history/command-only-control.md](../history/command-only-control.md);
  all seven forks were decided by the user on 2026-08-14 (the recommendations).
- **The invariant that made the scope small.** "No hotkeys" cannot mean "no
  keys" — typing is keys. What every host forwards is the printable characters,
  `Enter`, `Esc`, `Backspace`/`Delete`, `Tab`, the arrows, `Home`/`End`,
  `PageUp`/`PageDown` and `Shift`+arrows; what dies is the chord class. Since
  every `Esc` chain already terminates at the chat screen, and the chat screen is
  where the input box lives, "safe keys navigate, commands act" covers the whole
  application with no third mechanism — which is why fork F1 rejected a
  leader-key command mode on every screen as redundant.
- **A command is its key, by construction.** Every arm of `run_ui_command` calls
  the *same* handler the chord uses (`handle_ctrl_shortcut`, promoted to
  `pub(super)` for this, or the chord's own intent) rather than re-deriving the
  action. That is what makes the confirmation popup, the `generating` gate and
  the per-chat feed-collapse state apply identically to `/regen` and `Ctrl+R`
  without a second code path to keep in step. The test asserts it the same way:
  two identical screens, one typed and one pressed, must return the same intent.
- **What a command adds is a voice.** A chord that does nothing costs a
  keypress; a typed command that vanishes reads as the app refusing (lessons §4).
  So each precondition answers: nothing to cancel for `/stop`, a turn in flight
  for `/regen`·`/takeback`·`/impersonate`, no chat for `/copy`·`/clone`·`/rename`,
  no settings snapshot yet for `/settings` — each naming a route that works.
  **A test found the one place I had written the silence anyway**: `/rename`
  began `let id = self.active_chat?`, and `?` on a `None` swallowed the refusal.
  The defect class this track exists to remove, reintroduced inside it.
- **`Esc`'s overload split in two.** `Esc` means cancel-the-turn *or* go-back
  depending on state; `/stop` is always the first and `/chats` always the second
  (fork F6). Cheap — two registry rows — and it removes the one place where the
  safe-key route was ambiguous rather than absent.
- **One registry, not nineteen sibling modules.** Each command is an exact word
  plus at most one free-text argument, so nineteen copies of `exit_command.rs`
  would have been precisely the sliding self-duplication the gate keeps catching
  (lessons §2, five recurrences). Commands with real syntax — subcommands, flags,
  `#N` targets — keep their own modules; **the design doc had promised separate
  parsers for the five argument-taking commands and that was wrong**: measured
  against `file_command`, none of them has any syntax to explain.
- **The table itself is a duplication hazard, and was measured against the
  lesson rather than hoped about.** Nineteen five-line `Spec { … }` literals is
  ~95 identically shaped lines — the shape that scored 16.1% on 50 rows. A
  `const fn row(…)` collapses each to one line; `rustfmt` then exploded them
  back to seven lines each, so the table carries `#[rustfmt::skip]` (the
  precedent is `widgets/logo.rs`). ~19 lines instead of ~95, and it reads as a
  table. The Sonar snippet analyzer could not pre-check this — it has no Rust
  language — so the number came from the PR analysis: **0.0% duplication on new
  code** against the 3% bar, with every new-code rating A and no new issues.
  Worth recording as the counter-case to the lesson's four failures: the shape
  that scored 16.1% at 50 struct-literal rows scores nothing at 19 one-line
  ones, so collapsing the row is a sufficient fix on its own.
- **Bare `/rename` prefills instead of opening a popup** — a deviation from the
  design doc, recorded here. The box is where a command is typed and holds
  nothing else at that moment, so handing back `/rename <current title>` for
  editing needs no new modal, no new key routing and no new render path, and it
  teaches the syntax by example. It is also the one command whose *answer* is
  text in the box, which its test carves out of the "every command clears the
  box" rule.
- **The help tab is derived, not restated.** `popups::command_rows()` composes
  the parser-owning commands, then the registry's rows, then the way out — so a
  command cannot exist without a help row. `/exit` moved into a one-row tail
  const so the registry can be inserted in front of it without the quit row
  moving off the end. Consequence worth noting: the tab is now taller than the
  dialog, so `commands_tab_text()` reads it in **two passes** (unscrolled, then
  scrolled past the end) — a one-pass helper would have silently stopped
  asserting about everything below the fold.
- **Not commands, deliberately: text editing.** A command is typed *in* the box,
  so it cannot act on the box's contents — `/undo` would destroy the object it
  operates on. The safe keys cover editing in every host. Profile CRUD
  (`Ctrl+N`/`Ctrl+D` in the settings screen) and clearing the self-model
  (`Ctrl+K` twice) stay chord-only; fork F5 put them in stage 2 as
  `/profile new|delete` and `/self clear`, since a Mac client keyboard has no
  `Insert` to offer as an in-screen alternate.

**Tests** (+23, 2222 → 2245 green). The parser, driven off the registry: every
alias bare, padded and upper-cased; the registry's own hygiene (no word claimed
twice, every label shows every spelling it accepts, the label's brackets agree
with the arity); a bare word rejecting arguments and naming the typed spelling
only; a required argument asked for with the help label as its usage line; the
argument being the whole remainder, spaces included; neighbouring commands,
near-words and prose falling through; the per-locale error gate. The screen: the
command-versus-chord agreement table (fixed ids in the harness, or every intent
carrying one would differ); every command clearing the box and handing back an
empty draft; highlighting for every alias and malformed variant; each blocked
command naming itself and `/stop`; `/stop` versus `/chats` mid-turn with `Esc` as
the control; the confirmation popup for both destructive commands; `/search` and
bare `/search`; `/find` seeding the query; `/rename` both ways and its length
ceiling; `/new` exact, prefix, ambiguous and missing; text that only resembles a
command still being sent; no command being a silent no-op; commands not firing
through a modal. Mutation-tested in three places — a delegation replaced by
`None`, the box not cleared, the required-argument check disabled — each caught
(the third by three tests).

**A live model run is not required** (AGENTS.md §3): this is input parsing and
UI routing, with nothing on the engine, memory or tool paths — every new intent
maps onto an `AppCommand` the chat list already sent. What unit tests cannot
reach is the claim that motivated the track, since it is about *hosts*: the
acceptance pass is manual, in a real VS Code integrated terminal and a real
JupyterLab terminal, exercising each tier-1 command and operating every modal
screen with safe keys only.

### Post-M9: command-only control — stage 2 (`/profile`, `/self clear`) (done)

- **What was left.** Stage 1 covered the chat screen; two actions still existed
  only as chords *inside* another screen — profile CRUD (`Ctrl+N`/`Ctrl+D` in
  the settings screen's "Profiles" section) and clearing the self-model
  (`Ctrl+K` twice). Fork F5 chose commands over in-screen alternates because a
  physical-key alternate such as `Insert` is missing from a Mac client keyboard,
  and a browser terminal is reached from whatever machine the user is sitting
  at. Stage 1 verified live in VS Code's integrated terminal by the user before
  this stage started.
- **Where the design doc was wrong, found by reading the code.** It said
  deletion cascades were "already confirmed today". They are not: `Ctrl+D` in
  the settings screen issues `DeleteProfile` outright. So the confirmation is
  **new**, and it is a deliberate break from "a command is its key" — the one in
  the whole track. The justification is asymmetry of information, not caution
  for its own sake: the screen shows the row it is about to delete, while
  a shortened `/profile delete <name>` resolves a *prefix* and can land on a
  profile the user did not picture. The popup names the profile and how many conversations go
  with it, which is exactly what the screen's selection was doing.
  (lessons §3 — "treat a recorded rationale as a claim with a date on it".)
- **Where the confirmation lives, and a dead method that proved it.** I first
  routed the new actions through `trigger_destructive` and gave `ConfirmAction`
  an `always_confirms()` predicate. Then the commands turned out to set
  `self.confirm` directly — the predicate was never called. Rather than reroute,
  the *difference* was the answer: these two differ from the destructive keys in
  **both** respects (they always ask, and generation does not gate them, since
  the keys they mirror are not gated either), so two call sites are honest where
  one funnel with two booleans would not be. The method came out; the type's doc
  comment carries the distinction.
- **`/profile` earns a module, `/self` does not.** The registry's own rule from
  stage 1 is that a command with real syntax gets a parser file. `/profile` has
  a subcommand *plus* a free-text name — the first typed route to cross that
  line — so `features/profile_command.rs`. `/self clear` is a single word from a
  closed set, which became `Arity::Subcommand(&["clear"])` in the registry: the
  parser normalizes the word and reports an unknown one *itself*, because a
  command with two places to explain itself grows two wordings.
- **The outcome is reported by the owner, not by the command.** `/profile new`
  in a chat has no profile list on screen to serve as the answer, and a command
  that appears to do nothing reads as a refusal (lessons §4). The first draft
  pushed a local note — which would have lied on the two paths where
  `handle_create_profile` fails (an empty name, a storage error). Emitting
  `AppEvent::Notice` from the orchestrator instead means the claim is only made
  when the write succeeded, and it fixes the *key* route too: `Ctrl+N` in the
  settings screen now also says what happened.
- **Refusals that come before the question.** `/profile delete` checks the
  last-profile rule itself instead of asking a question whose "yes" the
  orchestrator would then decline; `/self clear` refuses with no chat open,
  since the model belongs to the active profile and the orchestrator would
  silently drop the edit (the same `?`-shaped silence stage 1's lesson is about,
  avoided here by looking for it).
- **One resolver for two commands.** `/new <profile>` and `/profile delete
  <name>` both name a profile, so the exact-then-unambiguous-prefix rule and its
  candidate-listing note are now a single `resolve_profile`, parameterized only
  by the *route* it suggests (a whole bundle key, never a built one — lessons
  §7). Budgeting for that seam at design time is the duplication lesson applied
  before the gate rather than after it.
- **`tf` caught the wording split.** Moving the route into a `{route}`
  placeholder while the templates still spelled `/new` into the sentence failed
  immediately — `tf` asserts on arguments the template does not use. The
  assertion is what made a two-locale edit safe.

**Tests** (+13, 2245 → 2258 green). The parser: every subcommand in any case and
padding; a name keeping its spaces and losing its quotes; missing and unknown
subcommands reported with the offender quoted; near-words falling through; the
per-locale gate. The screen: `/profile list` naming the profiles and marking the
open chat's; `/profile new` matching the settings screen's default name; delete
always confirming with the profile and chat count in the question, and `Esc`
answering no; the last profile refused before the question; the shared resolver
used by both callers with each keeping its own suggested route; `/self clear`
confirming and reaching the same edit, bare `/self` still opening the screen, an
unknown word reported, and no chat open refused; highlighting for the whole
family. Mutation-tested in two places — deleting without asking, and dropping
the active-chat guard — both caught.

**A live model run is not required** (AGENTS.md §3): UI routing and two
orchestrator commands that already existed, with no engine, memory or tool path
touched. The acceptance pass is the same manual one as stage 1, plus: create a
profile from a chat and see the notice, delete it and see the question naming
its conversations.

### Post-M9: OSC 52 — copying to the client's clipboard (done)

- **Why.** `arboard` writes the clipboard of the machine the *process* runs on.
  Over SSH that is the wrong machine; on a headless box there is no clipboard at
  all and the constructor fails, so `/copy` there produced nothing but an error.
  OSC 52 hands the text to the terminal the user is actually sitting at, over the
  same pipe the drawing takes. Design doc:
  [docs/history/osc52-clipboard.md](../history/osc52-clipboard.md), all forks
  decided by the user on 2026-08-15 (the recommendations).
- **The roadmap item's premise was wrong, and the research is what found it.**
  I had written that item myself, three days earlier, with **JupyterLab** as the
  motivating case. Measured against the sources: JupyterLab's terminal package
  depends on `addon-fit`, `addon-search`, `addon-web-links` and `addon-webgl`,
  and its `widget.ts` registers OSC 8 and nothing else — xterm.js ignores OSC 52
  unless the host loads `@xterm/addon-clipboard`, so **the escape is dropped**.
  The mirror image: VS Code *does* load that addon (`xtermTerminal.ts`, both
  directions wired to its clipboard service) but usually runs the pty locally,
  where `arboard` was already right. The beneficiary list inverted — what
  survives is plain SSH and VS Code's remote modes — and the feature is still
  worth having, because on headless SSH the alternative is not "the wrong
  clipboard" but "no copy at all". Recorded as a second recurrence of the
  read-the-code-before-designing lesson.
- **A fallback, not a replacement** (fork F1a). The local write happens first and
  always: it costs nothing when it works, and its failure is one of the two
  signals that the terminal's clipboard is the one that matters. The other signal
  is `SSH_TTY`/`SSH_CONNECTION`. Terminal support itself is **not** detectable —
  the only query is the OSC 52 *read* form, which is the leak vector terminals
  disable and which we refuse to use — so `always` exists for the remote sessions
  the environment does not advertise (containers, web terminals) and `off` for a
  terminal that renders an unknown OSC as text.
- **The protocol acknowledges nothing, so neither does the note.** Three outcomes
  get three wordings (fork F4): the plain local copy keeps the old sentence; a
  sent sequence says *sent*, and says the terminal does not confirm it, so a user
  whose terminal silently ignored it knows what happened; over the ceiling
  nothing is sent and the note says where the text did go. Getting this wrong in
  the friendly direction — one cheerful "copied" — would be the project's
  recurring defect in its purest form.
- **The ceiling is 74 994 bytes and the copy is refused past it** (fork F3). The
  100 000-byte sequence limit less the header and base64. Real terminals are
  worse (kitty rejected over 6 138 bytes, tabby fails near 1 KB), but truncating
  everyone to the worst of them would be worse than falling back to the local
  clipboard — and a silently halved conversation *looks complete*, which is the
  failure mode worth engineering against. The corpus makes this concrete: single
  messages of 38 KB exist, so a whole conversation passes the ceiling routinely.
- **tmux yes, screen no** (fork F5). tmux needs DCS passthrough with every inner
  escape doubled — a wrapper that forgets the doubling ends the passthrough early
  and sprays base64 across the screen, which is why the test asserts the exact
  bytes. `screen` needs a different wrapper *and* 768-byte chunking; unsupported,
  and it degrades to exactly today's behaviour.
- **A surviving mutation that was right, and one that was my own fault.** The
  first "mutation" I wrote was `if false { … } else if tmux { … }` — which changes
  nothing, so its survival proved nothing (lessons §2: read a surviving mutation
  twice). The real one, dropping the escape doubling, was caught. But a genuine
  survivor followed: removing the ceiling check from `copy_text` changed real
  behaviour — an oversize copy would report the cheerful wording — and **every
  test passed**, because `copy_text` needs a real clipboard and a real stdout and
  so had no test at all. Extracting the decision into a pure `plan_terminal`
  (skip / too large / send) put the rule under a table test and killed the
  mutation. The general shape: when a function mixes a decision with two side
  effects, the decision is what the tests can reach.
- **The settings screenshots had to be regenerated**, since the "Interface"
  section grew a row. Per lessons §1 the font was verified first by re-rendering
  an *unchanged* frame and checking it came back byte-identical — it did, so the
  four settings images differ only by the new row. (Also learned: the script
  refuses an `--out` outside the repository, which is the path-confinement rule
  from the SonarQube lesson doing its job.)

**Tests** (+10, 2258 → 2268 green). The sequence's exact bytes for ASCII,
multi-byte UTF-8 and empty; the tmux wrapper with its doubled escapes; the
ceiling at the boundary and counted in bytes rather than characters; `write_to`
reporting what it did and writing *nothing* when it refuses; the emit-decision
matrix over mode × remote × local-failure; the default being the quiet one; the
plan matrix including "a skip never becomes a size report"; the three note
wordings, each distinguishable, plus the per-locale gate; the settings field
cycling auto → always → off and back. Mutation-tested in three places, one of
which exposed the untested seam described above.

**A live model run is not required** (AGENTS.md §3) — no engine, memory or tool
path is touched. What unit tests cannot reach is the claim itself, since it is
about terminals: the acceptance pass needs **two machines** — SSH from a laptop
into a headless box, `/copy` there, paste locally — and is worth repeating under
tmux and once in VS Code Remote-SSH.

### Post-M9: `/project` is highlighted while it is typed (done)

**What.** `/project …` was the one command family the input box did not colour:
typing `/project attach .` looked like an ordinary message all the way to
`Enter`, which then attached the project. It was also spellchecked as prose —
the same predicate gates both — so a path or a slot name could pick up red
underlines under a line that was never going to be sent anywhere.

**Why it happened.** There are two lists of the command parsers, and they are
kept by hand. One is the dispatch chain in `ChatScreen::submit` (`try_rag_command`
→ `try_reindex_command` → … → `try_exit_command`); the other is the pure
predicate `input_is_command`, which the renderer asks every frame for the
`warning` style and which `maybe_recheck_spelling` asks to skip the dictionary.
The code-workspace track added `/project` to the chain and to nothing else, and
because the chain is what makes the command *work*, every test and every live
run of that track passed. Nothing reads the two lists together, so the drift was
invisible from inside the code — it is visible only on screen, in the colour of a
line nobody asserted about.

**The fix** is one arm, placed at the same position in the predicate that
`try_project_command` occupies in the chain — between `/file` and `/image` — so
the two read as the same list rather than as two sets that happen to agree. The
doc comment now says out loud that they are the same parsers in the same order,
and names this defect, because the next command added will face exactly the same
fork.

**What was deliberately not done: unifying the two lists.** The obvious repair is
to make the chain the single source of truth and derive the predicate from it.
The chain cannot serve as one: each `try_*` is `&mut self`, clears the box,
pushes a note on a syntax error and returns an intent — asking it "is this a
command?" would run all of that on every keystroke, on every frame. The other
direction (a registry row per family, the way `ui_command::COMMANDS` already
works) is a real refactor of eleven parsers, three of which are in the chain
precisely *because* they take a subcommand plus an argument and did not fit a
registry row (`/profile`, `/export`, `/project` itself). That is a track, not a
bug fix; what this change buys instead is a test that fails when the lists drift
again, which is the property the refactor would have provided.

**Tests** (+1, 2437 → 2438 green). One table over every command family the chain
dispatches — `/rag`, `/reindex`, `/compact`, `/file`, `/project` (attach, status
and a `<slot>-cmd` line), `/image`, `/tts`, the registry, `/profile`, `/export`,
`/exit` — asserting for each that it is highlighted *and* that it never leaves as
a message; a malformed member of a family (`/project`, `/project nonsense`,
`/rag`) is still a command and not prose, since the box and `Enter` read it
through the same parser; and the near-words (`/projects`, `/project-attach`,
`how do I attach a project?`) stay plain text. The test was run against the
unfixed predicate first and fails there on `/project attach .` — a guard nobody
has watched fail is only a guard by assertion.

**A live model run is not required** (AGENTS.md §3): no engine, memory or tool
path is touched, and the change is a pure predicate over text the user typed.

### Post-M9: OSC 52 — the note that did not close the door (done)

- **Found live, in the host the feature was researched against.** A `/copy` in
  JupyterLab's terminal produced the honest note — *"sent to your terminal's
  clipboard (OSC 52). The terminal does not confirm it — if nothing pasted, your
  terminal may not support the sequence."* — and nothing was on the clipboard,
  exactly as the research said would happen there (xterm.js without
  `@xterm/addon-clipboard`, journal entry above). The behaviour was correct; the
  **message** was not, because it stopped at describing the dead end.
- **The fix is one clause, and the lesson is the fifth instance of §4.** Every
  message where the clipboard may not have delivered — the sent-to-terminal note
  and both too-large notes — now names `/export`, which writes the conversation
  to a file and depends on no terminal at all. JupyterLab is named outright: it
  is the one host known to drop the escape, and being told which terminal you
  are fighting is worth a clause. What makes this instance sharper than the
  earlier four is that the note was *carefully hedged and entirely true* — "may
  not support" is accurate, and useless. Hedging is not a route.
- **The irony worth recording**: `/export` was built one track later precisely
  for this host, and the note that most needed to point at it was written before
  it existed and never revisited. When a later feature answers an earlier
  feature's dead end, the earlier feature's messages are part of the change.

**Tests** (+1). A gate over every bundled locale: each of the three outcomes
where the clipboard may not have delivered names `/export`, with the ordinary
local copy as the control — it worked, so a route there would be noise on every
`F5`. The existing wording test's phrase assertion moved with the text.

**A live model run is not required** (AGENTS.md §3) — locale text and one test.
The live evidence is the screenshot that started this: the terminal that dropped
the escape now gets told what to do instead.

### Post-M9: the draft flush lags the intent — a spent command resurfaces in the box (done)

- **Found live, in the JupyterLab pass that opened the stage-3 track**
  (docs/history/commands-stage3.md): after a `/takeback` the box read
  `Please tell me about OpenAI./takeback` — the restored message with the spent
  command glued on. Deterministic under default settings, and one mechanism
  covered four commands. Every keystroke marks the draft dirty; the loop
  flushes it as `SetDraft` at the **top of the next iteration**, while a key's
  intent is dispatched at the **bottom of this one** (`handle_input_tick`). So
  the channel order was always `SetDraft("/takeback")` → the intent →
  `SetDraft("")`, and every handler reading `chat.draft` between the last two
  saw the spent command: `handle_delete_last` recorded it as the recovery
  draft and re-loaded it into the box via `activate()`'s `ChatActivated`
  (then `RestoreInput` prepended the deleted message — the screenshot);
  `handle_regenerate` re-loaded it the same way; `handle_clone` copied it
  into the clone; `handle_new_chat` left it as the old chat's saved draft
  forever, the late `SetDraft("")` landing on the newly active chat.
- **Why the popup hid it**: with `confirm_destructive_keys` on, the
  confirmation round trip gives the flush time to land — which is why the
  defect survived the stage-1 tests, whose confirmation case was the one that
  passed. The setting is off by default.
- **The fix is one seam**: `runtime`'s key and mouse paths flush the pending
  draft **before** dispatching the intent the screen returned
  (`flush_draft` in `input.rs`). The orchestrator then applies `SetDraft("")`
  first, and every reader above sees the truth; the same seam repairs the
  chord-path edge (keystrokes and `Ctrl+E` in one batch recorded a stale
  recovery draft) and puts a chat-switch draft on the chat it belongs to.
  Rejected alternative — clearing `chat.draft` inside `handle_delete_last` —
  fixes one reader and leaves `/regen`, `/clone` and `/new` wrong.
- **One adjacent nit**: `RestoreInput` prepended with no separator
  (`{text}{existing}`), so on the chord path the restored message fused with
  half-typed text mid-word. One space is inserted when neither boundary has
  its own; the existing trailing-space fixture stays byte-identical.

**Tests** (+2, and one extended). A runtime test drives `/takeback` through
`process_input_batch` key by key and pins the **order** — the empty `SetDraft`
must immediately precede `DeleteLastExchange` (re-ordering the flush after the
dispatch goes red); the `restore_input` test gains the no-boundary-whitespace
case. The registry-wide "clears the box and hands an empty draft back" test
already covered the screen half.

**A live model run is not required** (AGENTS.md §3) — pure UI/runtime routing.
The live evidence is the screenshot that started it.

### Post-M9: the restored message and the draft are separated by a blank line (done)

- **What.** Deleting the last exchange (`Ctrl+E` / `/takeback`) returns the
  user's message to the input box, prepending it to whatever is already
  typed. The glue was **one space** (the nit fixed in the entry above), which
  is right for a word boundary and wrong for what this actually is: two
  separate utterances. Typing a next question, then taking the previous
  exchange back, produced one run-on paragraph. The separator is now a **blank
  line** (`{restored}\n\n{draft}`) whenever the draft is non-empty.
- **Exactly one blank line, whatever the halves bring.** The restored text is
  `trim_end`-ed and the draft's leading newlines are dropped, so a message that
  ended in a newline or a draft that started with one still yields a single
  empty line between them — the joint is normalized rather than concatenated.
  A restored message that is blank (whitespace only) leaves the draft
  byte-identical; an empty box is still simply filled, untrimmed.
- **Where it lives.** `ChatScreen::restore_input`
  ([src/screens/chat/feed.rs](../../src/screens/chat/feed.rs)) — the one seam
  every `AppEvent::RestoreInput` goes through (delete-last, and the takeback
  paths that share it), so the orchestrator needed no change. spec §6.4 records
  the separator.

**Tests** (one extended). The `restore_input` fixture now pins the blank line on
both the trailing-space and the no-boundary-whitespace cases, and gains the
whitespace-only restored message that must leave the draft alone. 2548 unit
tests green.

**A live model run is not required** (AGENTS.md §3) — pure UI.

### Post-M9: the line-break hint names the chord the terminal can deliver (done)

- **Symptom** (reported from KDE Konsole): `Shift+Enter` in the input box does
  **nothing** — not a line break, and not the send that a "bare" terminal would
  give. **Cause**, in three parts, none of them in our key handler:
  1. Konsole's default keytab maps `Shift+Return` to `\EOM` — SS3 `M`, the
     keypad Enter (`data/keyboard-layouts/default.keytab`, `key Return+Shift`);
     unchanged in every release, and it is the keytab a new profile gets.
  2. crossterm 0.29's SS3 arm knows `A B C D H F` and `P–S` only; anything else
     returns `Err`, and `Parser::advance`'s `Err` branch does
     `self.buffer.clear()` — so the three bytes are **deleted**, and the app is
     handed no event whatsoever. That is why the symptom is silence rather than
     a stray `Esc` or a send.
  3. The kitty protocol, which would have made the keytab irrelevant, is not
     available: no released Konsole answers `CSI ? u`. `src/KittyKeyMap.h`,
     `handleKittyKeyboardQuery` and the profile property `KittyKeyboardEnabled`
     (default `true`) exist only on `master` — absent from every tag through
     `v26.04.0` — so `supports_keyboard_enhancement()` is correctly `false` and
     `runtime` pushes nothing. Konsole's kitty *graphics* and *notifications*,
     which it has had for years, are different protocols; that is what the
     wrong `konsole(22.12+)` line in
     [layout-independent-hotkeys.md](../research/layout-independent-hotkeys.md)
     §3.3 conflated (corrected there, with the evidence).
- **Measured, not assumed.** Four byte strings fed through a pty into
  crossterm 0.29: `ESC O M` → *no event*; `\r` → `Enter`; `ESC \r` → `Enter`+`ALT`
  (this is what Konsole sends for `Alt+Enter`: `Vt102Emulation::sendKeyEvent`
  prepends `\033` when no keytab entry claims the modifier); `ESC [ 13;2u` →
  `Enter`+`SHIFT`. So the app's existing `Alt+Enter` fallback (audit item 11)
  already works there — and a user who prefers the chord can point Konsole's
  keytab at `\E[13;2u`, which crossterm reads as `Shift+Enter`.
- **What changed.** Nothing in what the app *accepts* — both chords were, and
  remain, handled everywhere a line break is (chat, the settings editor, the
  self-model editor). What changed is what it **claims**: the input box's idle
  footer and the multiline editors' footer now interpolate
  `shared::keys::newline_chord()`, which answers `Shift+Enter` where a modified
  `Enter` is reportable and `Alt+Enter` where it is not. `app/runtime` sets the
  flag once, right where it decides whether to push `DISAMBIGUATE_ESCAPE_CODES`
  (and unconditionally `true` on Windows, where the Console API reports
  modifiers itself). Unset — tests, and any path with no terminal behind it —
  reads as `Shift+Enter`, which is why the committed demo dumps do not drift.
- **Why a global rather than a threaded parameter.** Same shape, and the same
  reason, as `theme::detected_background`: one immutable fact about the terminal
  the process is attached to, read from render paths that run every frame. The
  choice itself is a pure `chord_for(bool)` so it can be tested without touching
  the `OnceLock` — a test that `set`s it would re-label the UI for the whole
  test binary.
- **Deliberately left alone**: the in-feed search counter
  (`ui.chat.search.counter`) still names `Shift+Enter`, because it names `↑`
  beside it — the alternative is already on screen, and it works everywhere.

**Tests** (+2, `shared/keys`): the chord follows the flag in both directions,
and the default with the flag unset is the historical `Shift+Enter` (the
assertion that keeps the screenshot dumps and every other test stable). 2717
unit tests green on Linux — below CLAUDE.md's headline count, which is measured
on Windows where the `#[cfg(windows)]` tests also run.

**A live model run is not required** (AGENTS.md §3) — pure UI wording plus a
startup flag. The evidence that matters here is terminal-side, and both
directions were run: the app driven on a real pty that stays **silent** to
`CSI ? u` (Konsole's situation) draws `Alt+Enter newline` in the footer, and
the same binary on a pty that **answers** `\E[?1u\E[?62;c` draws
`Shift+Enter newline`. Plus the pty probe of crossterm's parser and Konsole's
own keytab, recorded above.

### Post-M9: a stress mark is part of the word (done)

<!-- cyrillic-ok:start — the entry is about checking Russian spelling: every
     Cyrillic run below is a word put through the dictionary or a segmenter's
     output. The prose is English. -->

- **Symptom** (reported with a screenshot, branch `fix/spellcheck-stress-marks`):
  `И́стинно так` typed into the input box, and `стинно` underlined while `И` is
  not. **Cause — one predicate.** `segment::words` grows a word while
  `chars[i].is_alphabetic()`, and `U+0301 COMBINING ACUTE ACCENT` — the sign
  every Russian source uses for stress, what `Alt+0769` types and what a paste
  from Wikipedia/Wiktionary carries — is category `Mn`, for which
  `char::is_alphabetic` is **false**. The word was cut in two at its stress and
  the halves looked up separately.
- **The check was wrong in both directions**, measured against the shipped
  `ru_RU`/`en_US` pair before touching anything:
  `чуде́сный ве́чер` → words `чуде` `сный` `ве` `чер`, three underlines under
  correct text; `О́зеро Байка́л` → a lone underline under `л`; and the quiet
  half — `за́мок` passed as `за` + `мок`, `хорошо́` as `хорошо` + nothing, so an
  error **disappeared** whenever both halves happened to be words. On
  `харашо́ напи́сано` the one genuine typo was underlined among two false ones.
  Not "noisy on stressed text": off for it.
- **Two predicates and a fallback**, no new dependency and no setting.
  `segment::is_mark` — the Combining Diacritical Marks block `U+0300–U+036F`
  and only it — makes a mark in-word (a word still *starts* at a letter, so an
  orphaned mark begins nothing); `segment::strip_marks` returns the word without
  its marks, or `None` when it has none, so an ordinary word allocates nothing;
  `check_word` looks the word up **as typed first**, then stripped. The run loop
  moved out into `segment::word_end` beside `words`: the added `||` took `words`
  to a cognitive complexity of 16 against the 15 allowed (Sonar `rust:S3776` on
  the PR — the gate itself passed), and "find the end of this run" and "walk the
  line" read better apart anyway.
- **Why the fallback is safe, and why the order.** The three bundled `.dic`
  files hold **zero** combining marks (counted), so a stripped lookup can only
  accept what the marked one rejected — never the reverse. Their accented
  entries are *precomposed*: `en_GB`'s `café` is `U+00E9`, one character, which
  `strip_marks` does not touch — and the as-typed-first order is what keeps that
  entry answering for its own word instead of `en_US`'s `cafe`. The mark is
  ignored, not the spelling under it: `харашо́` → `харашо` → still flagged, as
  the whole word, once.
- **`е`/`ё` needed nothing, and that is a measurement, not an assumption.** The
  `ru_RU` list carries 7347 stems spelled with `ё`; each one's `ё`→`е` spelling
  was put through the dictionary and **0 of 7347** were rejected. Meanwhile the
  reverse is *not* ignored — `афёра`, `опёка`, `гренадёр` are correctly flagged.
  So the data already does the one thing that helps and still catches the
  hypercorrections; a `ё`→`е` fallback of our own would only have broken the
  second half (user's decision, 2026-09-11, fork F5). One `ё` case *was* broken
  and this fixes it for free: `ё` typed decomposed (`е` + `U+0308`, as pasted
  from a macOS-authored source) was cut in two exactly like a stress, and the
  strip lands it on the `е` spelling, which by the count above is always
  accepted.
- **The rest of the input box already agreed.** `wrap::prev_boundary`/
  `next_boundary` move by grapheme cluster and `width_at` gives a mark 0
  columns, so `←`/`Backspace` already treated `И́` as one unit and the cursor
  already could not sit between a letter and its mark. The segmenter was the
  only layer that disagreed — nothing in rendering, wrapping or the popup's
  `replace_range` needed a line: a range that grew by a zero-width character
  still underlines and still replaces the right text.
- **Suggestions and the personal dictionary** follow from the same fact that no
  entry carries a mark: `suggest` asks about the unmarked word (a marked
  spelling has nothing to match against) and the replacement lands unstressed;
  `add_to_personal` stores the unmarked form, so adding `И́стинно` covers
  `Исти́нно` and every other placement, and the file stays a word list a person
  can edit (forks F3/F4).
- **Deliberately not done**: the spacing acute as a stress sign (measured:
  `мо´локо` splits today, `моˊлоко` with `U+02CA` stays whole and is rejected —
  both are rare conventions, and `´` is a quote elsewhere); precomposed Cyrillic
  grave (`всѐ` `U+0450`, `ѝли` `U+045D` — single characters the strip cannot
  reach); a Latin vowel inside a Cyrillic word (`мóлоко` — a homoglyph
  question); validating **where** the stress falls (`мол́око` is as correct as
  `мо́локо` — that needs an accentuated dictionary); and `ё`-restoration.

**Tests** (+11): `segment` — a marked word stays whole (`И́стинно так`,
`по-мо́ему`, a trailing `хорошо́`, a decomposed `ё` and a decomposed `café`), its
range covers the mark, an orphaned mark starts no word, `strip_marks` returns
`None` when there is nothing to strip and leaves a precomposed `café` alone;
`check` — the mark neither fails a word nor rescues a typo, a stressed word is
underlined whole or not at all, suggestions equal those for the unmarked word, a
personal word is stored stripped and every other placement is then correct;
`dict` — the same against the **shipped** `ru_RU`, beside
`the_bundled_dictionaries_load_and_answer` and for its reason (the rule rests on
a property of the data, so a dictionary swapped for a different upstream must
not be able to take it away quietly); `input_box` — a misspelling range keeps
the mark inside its underlined span, never orphaning it into one of its own;
`screens/chat` — the reported line typed into the chat input draws no underline
while `харашо́` still does. **3043 unit tests green, 156 `#[ignore]`**, clippy
`-D warnings`/fmt clean.

**A live model run is not required** (AGENTS.md §3) — spellcheck touches no
engine, no memory and no tool. The evidence is the measurement above, taken
against the real dictionaries with `spellbook` 0.4.2, plus the screen-level test
that reproduces the reported line end to end.

Design and every measurement:
[docs/research/spellcheck-stress-marks.md](../research/spellcheck-stress-marks.md).

<!-- cyrillic-ok:end -->

### Post-M9: the input box's height is a setting (done)
- **Asked for**: the chat's input box stopped growing at six rows of text — a
  constant in `screens/chat/render.rs` (`content_lines.clamp(1, 6) + 2`) — and a
  long message was edited through a six-row slot. Now
  **`interface.input_max_rows`** (Settings → Interface → Appearance, *Input box
  height*), `6` by default so nothing moves for anyone who does not touch it.
- **The widget needed nothing.** `InputBox` already scrolled over visual rows,
  kept the cursor in view and drew a scrollbar on its right border once the text
  outgrew the area; the ceiling was purely the chat layout's number. So the
  change is a config field, a settings row and one function,
  `render.rs::input_height`, which the impersonation preview (the same row) also
  goes through.
- **User's decision** (2026-09-26): the ceiling counts **rows**, not a share of
  the window (it is what the constant was, and a person thinks of it that way);
  range `1–50`, an entry outside it **clamped** rather than refused (the
  `CompactThreshold` precedent) — `0` would leave a box with no text row;
  `InterfaceSettings::input_rows_ceiling` bounds a hand-edited `settings.json`
  the same way when read, and the settings row shows that effective value.
- **Plus an implicit cap: never more than half the window**, border included.
  Measured before adding it, not assumed: the feed's `Constraint::Min(3)`
  outranks the `Length`s of the input and the status bar in ratatui-core 0.1.2
  (`MIN_SIZE_GE` = `STRONG`×100 against `LENGTH_SIZE_EQ` = `STRONG`×10), and with
  the cap removed a 20-row window under a ceiling of 50 gave the input 15 rows
  (13 of text) and the feed exactly its minimum — one visible line of chat; the
  status bar survived in that measurement, but which `Length` yields once even
  that is not enough is the solver's call. With the cap the box stops at 10 rows
  there. The cap binds the default only below 16 rows (`16 / 2 − 2 = 6`), where
  the six-row box already took half the window or more.
- **The screenshot drift gate went red, as it should**: the settings menu counts
  a section's fields, and "Interface" went 15 → 16 in the Model/server and Tools
  captures. Regenerated per lessons §1 — the site's woff2 faces written out as
  TTFs, the *old* dumps re-rendered first and checked byte-identical against the
  committed images, then the four new dumps rendered.

**Tests** (+5): `config` — the default is 6 on a fresh config and under an old
`interface` section, and `input_rows_ceiling` clamps `0`/`u16::MAX`/a JSON `0`;
`settings` — the row is a described `Int`, commits `12`, clamps `0` → 1 and
`1000` → 50, and shows the effective value; `screens/chat` — `input_height`
across ceilings and window sizes (the default unchanged on every window from 16
to 80 rows), the rendered box's text rows follow the setting (6 before any
settings snapshot, 12 after one), and a ceiling of 50 on a 20-row window leaves
the box at half the window with the status bar drawn under it and the feed
above its minimum — mutation-checked: with the cap disabled it fails on 13 text
rows. **3463 unit tests green, 202 `#[ignore]`**, clippy `-D warnings`/fmt clean.

**A live model run is not required** (AGENTS.md §3) — pure layout, no engine,
memory or tool. The rendered chat and settings screens were looked at once
through `TestBackend` (lessons §2: a text assertion does not see composition).

### Post-M9: `Ctrl+←/→` stop at punctuation (done)
- **Asked for**: from the end of `test1, test2,` a `Ctrl+←` went straight to
  the start of `test2`. Wanted: the first press stops *before the comma* — the
  end of the word — and the second before `test2`; several marks in a row are
  passed as one, to the end of the word.
- **Cause**: word-wise movement knew two classes, whitespace and everything
  else (`word_left_col`/`word_right_col`), so punctuation was part of the word
  it touched. The audit's item 14 had written that down as a known
  simplification; this entry is where it stopped being one. The end of a word
  that a comma follows — where a sentence is most often amended — was reachable
  only character by character.
- **Now three classes** (`CharClass`): whitespace, word characters (letters,
  digits, `_`) and everything else that is drawn — punctuation, symbols, emoji.
  A press skips whitespace, then the **one run** it meets. The line is cut into
  runs once (`class_runs`) and both directions read the same cut: `word_left`
  answers the start of the run the character before the cursor is in,
  `word_right` the end of the run the character under it is in. The reported
  line gives `12 → 7 → 5 → 0` leftward and `5 → 6 → 12 → 13` rightward.
- **A cluster is classified by its first character.** `char::is_alphanumeric`
  is false for a stress mark (`U+0301`), a variation selector and a skin-tone
  modifier alike, so a per-scalar rule would have made the mark a one-character
  punctuation run and stopped the cursor between a letter and its mark — inside
  a grapheme cluster, where the next edit splits it (the defect class of the
  "InputBox refinements" entry). `wrap::cluster_starts` lists the cluster
  starts in one pass: asking `prev_boundary` per cluster rebuilds the string
  each time, which is quadratic over a long run of one class (a pasted blob).
- **User's decision** (2026-09-28) — the request named movement only, so these
  were taken as the conventional answers, said in the PR, and **confirmed by
  the user** after trying the build:
  - *Deletion and selection follow.* `Ctrl+Backspace/Delete` and
    `Ctrl+Shift+←/→` go through the same two functions, so deleting by word
    removes exactly what moving by word would have crossed. Leaving deletion on
    the old rule would have given the app two definitions of a word on
    neighbouring keys.
  - *No in-word connectors.* A hyphen or an apostrophe between letters is a
    stop (`well-known` — three), the code-editor rule, and what the request
    describes: punctuation is a run of its own. Spellcheck keeps such a word
    whole, for its own reason — it is one dictionary entry.
  - *`_` and digits are word characters* — `test1` in the request is one word,
    and an identifier should be.
- **Every `InputBox` gets it**: the chat's box, the rename field, the settings
  editors, search, the self-model editor — they share the widget, and none of
  them has word keys of its own.

**Tests** (+10): `widgets/input_box` — the reported line leftward and its
mirror rightward; a run of marks as one stop, and punctuation against
punctuation (`("`); whitespace skipped before either kind of run, with leading
and trailing whitespace ending at the line's own bounds; digits and `_` inside
a word; a stress mark not ending its word, and emoji — a run of them as one
stop, a keycap (a digit carrying `U+FE0F` and `U+20E3`) never entered;
`Ctrl+Shift+←` selecting up to the same stop; deletion sharing the stops in
both directions. `shared/wrap` — `cluster_starts`. The ladders are asserted
whole, through `on_key`, by a helper that presses until the cursor stops.
**Mutation-checked**: with `class_runs` classifying per scalar the stress-mark
and the emoji tests fail. The first version of the emoji test did **not** — a
heart with its selector and a thumbs-up with a skin tone are four scalars of
one class, so a per-scalar rule cuts the same runs; it is the keycap, whose
base is a word character and whose riders are not, that tells the rules apart.
**3602 unit tests green, 202 `#[ignore]`**, clippy `-D warnings`/fmt clean.

**A live model run is not required** (AGENTS.md §3) — pure input handling, no
engine, memory or tool.

### Post-M9: keys a Mac delivers — `Alt` for words, `Ctrl+J` for a line break (done)

**Why.** Stage 1b of the macOS track (docs/research/macos.md §4.4, fork F5 —
the owner's choice, 2026-10-04: chords that work in every terminal rather than
terminal settings to document). On a Mac, word movement is Option+←/→: macOS
takes `Ctrl+←/→` for switching Spaces before the terminal sees them. Terminal.app
sends Option+←/→ as `ESC b`/`ESC f` — readline's word motions — which crossterm
reports as `Alt+b`/`Alt+f`, and the input box typed every character without
`Ctrl`: the probe measured a `b` and an `f` landing in the message. And
Terminal.app has no line break the footer could name: no kitty protocol, so
`Shift+Enter` is not reported, and Option is not Meta by default, so `Alt+Enter`
is a bare CR.

**What.**
- `Alt+←/→` move by words as `Ctrl+←/→` do (`Shift` selects), and so do
  `Alt+b`/`Alt+f`; `Alt+Backspace/Delete` delete a word. Only `←/→` are
  upgraded — `Alt+Home` or `Alt+↑` stay what they were.
- An `Alt`+character is never typed: it is a meta-prefixed key. A character
  composed with Option on a Mac, or with AltGr on Linux, arrives without the
  modifier and is typed as before; a Windows Alt code arrives as a key
  *release*, which the runtime already drops.
- `Ctrl+J` breaks the line in all three multi-line fields (the chat, the
  settings' multi-line editor, the self-model editor), through one predicate,
  `keys::is_line_break`, where each had its own `SHIFT | ALT` test. A line feed
  is what every terminal delivers for it: in raw mode crossterm reads LF as
  `Ctrl+J`. It is read by its physical key, as every shortcut is.
- The footer names `Ctrl+J` in Terminal.app (`TERM_PROGRAM=Apple_Terminal`)
  when no modified `Enter` is reported; elsewhere it still names `Shift+Enter`
  or `Alt+Enter`. The help lists `Shift+Enter / Alt+Enter / Ctrl+J`,
  `Ctrl/Alt+←/→` and `Ctrl/Alt+Backspace/Delete`.

**Left for the rented Mac** (macos.md §6.2): whether Terminal.app's
`Shift+Enter` is distinguishable after all (sources disagree), what Ghostty's
`CSI 27;2;13~` becomes in crossterm, and Home/End and Page Up/Down, which
Terminal.app may keep for its own scrolling.

**Seen, not touched.** On Windows, a character typed with AltGr arrives with
`CONTROL | ALT`, and the input box does not type a `Ctrl` character — so AltGr
text may never have been typable there. Not this change (it was so before); a
task of its own, to be measured first.

**Tests:** +4 unit tests and three line-break tests extended with `Ctrl+J` —
**3902 unit tests green, 257 `#[ignore]`**; fmt / clippy / `cyrillic_scan.py`
clean; on macOS through CI. No live run: input handling, no engine, memory or
tool behaviour involved.

### Post-M9: AltGr text on Windows is typed (done)

**What.** Found while teaching the input box a Mac's keys (the entry above):
Windows reports **AltGr as Ctrl+Alt** — the right Alt, and a left Ctrl it
synthesizes — and crossterm passes the character on with `CONTROL | ALT`. The
input box types no `Ctrl` character, so every character typed with AltGr was
dropped: `@`, `{`, `[` and `€` on a German keyboard, `ą` and `ł` on a Polish
one, `₽` on the Russian one. The chat list's search line sent it to its Ctrl
shortcuts, and the CLI's password prompt dropped it — a password with an `@`
typed on a German keyboard came out wrong in silence.

**Measured first.** `tools/console_probe.py --scenario altgr` (new) injects
AltGr+8 into a hidden console the way the console reports it — the ruble sign
with `LEFT_CTRL | RIGHT_ALT` — on this machine, where the Russian layout makes
`₽` with Ctrl+Alt on the 8 key (`VkKeyScanExW` shift state 6). On `main`:
**FAIL** — the input box read `price`, the sign gone. The control arm, a
`Ctrl+Alt+A` the console gives no character for, typed nothing; `Ctrl+K` still
cleared the box.

**What changed.** One predicate, `keys::is_altgr_text`: a character with Ctrl
and Alt is text when an installed layout makes it with Ctrl+Alt
(`VkKeyScanExW`, Shift allowed for a Shift+AltGr level). A real `Ctrl+Alt+A`
arrives as the key's own letter — crossterm looks it up when the console gives
none — which no layout makes that way, so a shortcut stays a shortcut. Off
Windows it is always false: AltGr is composed by the terminal there, and the
character arrives with no modifier. The input box types such a key before
anything takes it for a shortcut; the chat list's search skips its Ctrl
shortcuts for it; the password prompt keeps it. The probe after: **all checks
passed** — `price ₽` in the box, `₽` in the chat list's search, the control arm
still typing nothing.

**Tests:** +4 — the decision with the lookup stubbed; the lookup against the
machine's layouts (no Latin letter is AltGr; `₽` is, where Russian is
installed — skipped on CI's en-US); and the input box and the password prompt
typing AltGr text, through `keys::pretend_altgr`, a test-only seam that makes
a character AltGr on any OS (the first push left those branches covered on no
runner, and Sonar's new-code coverage at 79.5 %). The password prompt's per-key
decision moved into `password_key` for it. **3906 unit tests green, 257
`#[ignore]`**;
fmt / clippy / `cyrillic_scan.py` clean. No live run: input handling only.

### Post-M9: `mindfork keys` — each key as the app receives it (done)

**Why.** Stage 3 of the macOS track is a day on a rented Mac
(docs/research/macos.md §13), and fork F7 — the owner's choice, 2026-10-06 —
was a key echo shipped in the app. What a terminal does with a chord is the open
question on that day's list, and "the key did nothing" does not say whether the
terminal kept it, sent something crossterm drops, or sent something the app
reads differently. Every tester with a terminal not on the list brings the same
question.

**What.**
- `mindfork keys [--output FILE]` puts the terminal into the modes the app
  reads keys in. That setup is `runtime::enable_key_modes` now, moved out of
  `run` so the two cannot drift apart: bracketed paste and the kitty push on
  unix, and the line-break chord recorded. Input is read the way the app reads
  it:
  - `runtime::read_batch` (moved out of the loop's tick);
  - presses only;
  - then `chunk_batch`, so a Windows paste prints as one line, not one line per
    character.
- Each line pairs the event, as crossterm reports it (`Alt+'b'`,
  `Shift+Enter`, `Ctrl+'j'`), with what the chat's input box does with it. The
  box starts every key from `one two |three` and runs the real
  `InputBox::on_key` and the chat's own `keys::is_line_break`:
  - a word move gives `one |two three`;
  - a character move gives `one two| three`;
  - a line break gives `one two ⏎|three`;
  - `Enter` sends;
  - a `Ctrl` chord is named by the physical letter the app matched;
  - an `Alt`+letter does nothing.
- The header names:
  - the version;
  - the OS and the variables a terminal names itself by (`TERM_PROGRAM`,
    `TERM_PROGRAM_VERSION`, `TERM`, `COLORTERM`, `WT_SESSION`);
  - whether the kitty protocol was answered;
  - the line break the footer would name.
- As in the app, `Ctrl+Q` or `F10` quits and `Ctrl+W` switches mouse capture.
- `--output` writes the same lines into a new file. An existing file is
  refused, so the next terminal's record does not overwrite this one.
- Like `stats`, it creates nothing: no data root and no log. Without a terminal
  on stdout it refuses with code 2 and its own line.
- `InputBox::selection_span` is public, for the sketch.

**Live run.** Windows console host, `console_probe --scenario keys` (new):
**18/18**.
- The header: the box, `Shift+Enter`, and the kitty protocol not asked.
- Nine chords:
  - `←` moves one character; `Alt+←` and `Ctrl+←` move one word;
  - `Shift+Enter`, `Alt+Enter` and `Ctrl+J` break the line;
  - `Enter` sends;
  - `x` is typed and `Alt+x` is not.
- `Ctrl+W` turns mouse capture on and off.
- A burst of 12 keys is echoed as one paste.
- `Ctrl+Q` exits with code 0.
- The file holds the header, every line and the quit.

A second run came with the Russian layout active on the machine. The console
reported `Ctrl+J` as `Ctrl+'о'` and `Ctrl+W` as `Ctrl+'ц'`, and the echo showed
exactly that. The outcomes were still the line break and the mouse switch: the
app's layout-independent match, visible. The scenario now matches a `Ctrl`
chord by its outcome, not by its letter, and passed 18/18 under that layout.

The macOS half is left for the rented day.

**Coverage.** Sonar's gate counted 78.8 % of the new code covered, against a
floor of 80 %. Two changes brought it up:
- The echo's loop is `echo_loop` over any batch source and writer, and is
  tested with scripted batches.
- `read_batch` reads over a seam, `read_batch_from`. Its drain, its chase of a
  burst's tail and the dropping of releases are tested for the first time.

What remains untested is the terminal itself: raw mode, the key modes and the
restore guard.

**Tests:** +17 unit tests (13 in `app/key_echo.rs`, 2 in `features/cli.rs`,
2 in `app/runtime`) and the launch-gate test extended. **3979 unit tests green,
257 `#[ignore]`**; fmt and clippy are clean.

### Post-M9: the keys on a real Mac (done)

**Why.** `shared/keys.rs`'s answers for a Mac were read from documents and runner
probes, never from a Mac's keyboard. On the rented day (docs/research/macos.md
§14.3) `mindfork keys` recorded every chord in Terminal.app (macOS 26 and 15),
iTerm2 3.7.3 and Ghostty 1.3.1. The chords were posted on the Mac through
System Events, as its own keyboard posts them, because VNC from a PC has no
Option key.

**What it showed.**
- **The footer is right in all three:** *Ctrl+J* in Terminal.app, *Shift+Enter*
  in iTerm2 and Ghostty, which both answer the kitty query.
- **Terminal.app:**
  - Shift+Enter and Option+Enter arrive as a bare Enter (a send);
  - Option+←/→ arrive as Alt+b/f and move by words;
  - Option+Backspace is a plain Backspace;
  - Home, End and Page never reach the app; with Shift they arrive without
    the Shift.
- **iTerm2:** everything arrives except Shift+Page Up/Down, which it keeps.
- **Ghostty** sends Option as Alt, so Option+X is Alt+X, not `≈`. It also sends
  Cmd+→ as **Ctrl+E**, which deletes the last exchange without a question,
  and Cmd+Backspace as Ctrl+U. Defect D1: the owner kept the keys, since a
  short message and the deletion matter more than moving in the input box;
  install.md names the confirmation and Ghostty's `unbind` lines.
- **The Russian layout:** letters arrive Cyrillic. A Ctrl+letter arrives as
  the Latin letter in Terminal.app and as the Cyrillic one in iTerm2 and
  Ghostty, and the app read each by its physical key: the static table holds
  on a Mac. The spellcheck underlines misspelt Russian.
- A two-line Cmd+V is one paste everywhere; a PNG on the clipboard pasted with
  Ctrl+V became an attachment.

No code changed here; the documents changed (install.md, the manual).

### Post-M9: the line-break key is a setting (done)

- **Asked for**: over SSH from Windows to a Linux host, the input box's footer
  named `Alt+Enter` — and Windows Terminal keeps `Alt+Enter` for itself, to
  toggle full screen, so the advertised key cannot be pressed. The guess is
  right about the terminal the app talks to: Windows Terminal before 1.25 answers
  no kitty protocol over SSH (1.25's release notes list it, #19817; the owner's
  check on 1.25 below agrees), so
  `newline_chord()` correctly says a modified `Enter` cannot be delivered. It is
  the person, not the remote terminal, who knows which chords their own terminal
  keeps. Now **`interface.newline_key`** (Settings → Interface → Behavior, *Line
  break key*): `auto` (default — the guess, unchanged), `Shift+Enter`,
  `Alt+Enter`, `Ctrl+Enter`, `Ctrl+J`.
- **User's decisions** (2026-11-06): (1) a chosen key **adds to the fallbacks**
  rather than replacing them — `Shift+Enter`, `Alt+Enter` and `Ctrl+J` break the
  line under every choice. The rejected alternative, "only the chosen key",
  would have sent a half-written message on a hand used to the old chord: an
  unclaimed `Enter`+modifier falls through to the send. (2) The set includes
  **`Ctrl+Enter`**, the one chord a choice makes break the line; under any other
  choice it still sends, as it did before (a habit from other apps, where
  `Ctrl+Enter` sends, is left alone).
- **What a choice changes**: the chord every footer names (`newline_chord(chosen)`
  — the choice as it is, the guess only under `auto`), and `Ctrl+Enter`'s
  meaning (`is_line_break(key, chosen)`). The row's `auto` reads
  `auto (Alt+Enter)` — what it stands for in this terminal, not only who decides.
- **Threaded, not a global**, unlike `MODIFIED_ENTER_REPORTED`: that one is an
  immutable fact about the terminal; this is a setting that changes while the
  app runs, and a process-wide value cannot be set from a test without
  re-labelling every other test's UI. The chat reads it from its settings
  snapshot (`ChatScreen::newline_key`), the settings screen from the config being
  edited (a key chosen a row up applies to the next editor), `F3` and the notes
  take it at open time (`with_newline_key`, beside `note_order`), and
  `mindfork keys` reads it from the raw `settings.json`
  (`NewlineKey::from_settings_json`, the `try_settings_language` shape: the echo
  creates and refuses nothing), naming it "as chosen in the settings".
- **Read leniently from its first release** (`lenient_newline_key`, lessons §8):
  the set will grow if another terminal teaches us a chord, and an unknown value
  reads as `auto` with a line in the log instead of failing the file. Its ledger
  in `stored_enums_tests.rs` names schema 7 — it came with a field of its own,
  which an older reader skips whole.
- **Measured by the owner** on Windows Terminal 1.24.12741.0 over SSH to the
  droplet: under `auto` the footer named `Alt+Enter`, and `Ctrl+Enter` and
  `Ctrl+J` broke the line — Windows Terminal sends `Ctrl+Enter` as LF, which is
  `Ctrl+J`, so it breaks the line under any choice there. With `Shift+Enter`
  chosen the footer named it and the key **sent the message**: without the kitty
  protocol Windows Terminal sends it as the CR a bare `Enter` sends, and no
  setting can tell the two apart on the app's side.
- **So a choice the terminal sends as `Enter` is marked** — user's decision
  (2026-11-06), over refusing it in such a session (the same settings serve a
  terminal that delivers it, and a remapped keytab or `sendInput` binding can
  deliver it even without the protocol). `shared::keys::sent_as_enter` holds
  what the guess already rests on: `Shift+Enter` where no modified `Enter` is
  reported, `Alt+Enter` in Terminal.app (Option is not Meta by default,
  measured on the rented Mac). The row and its menu read `Shift+Enter (this
  terminal sends it as Enter)`, the hint explains it, and the choice is kept.
  `Ctrl+Enter` is never marked: CR from a legacy xterm, LF from Windows
  Terminal, and nothing here tells which. The hint was checked against the
  tallest one (lessons §5): at every width from 30 to 240, in both locales, it
  never sets the panel's height.
- **Live check by the owner**, the built branch over SSH to the droplet: on
  Windows Terminal 1.24 the row read `Shift+Enter (this terminal sends it as
  Enter)` and the hint fit its panel; after updating to **1.25** the same row
  read a plain `Shift+Enter` — the terminal answered the kitty query, so a
  modified `Enter` is reported there and nothing is marked — and `Shift+Enter`
  broke the line in the input box.
- **The help row** stays `Shift+Enter / Alt+Enter / Ctrl+J` (a static table);
  its description now says `Ctrl+Enter` joins them when chosen.
- **The screenshot drift gate went red, as it should**: the settings menu counts
  a section's fields, and "Interface" went 25 → 26 in the Model/server and Tools
  dumps (regenerated). The images could not simply be re-rendered here: the
  committed PNGs are Windows renders, and on Linux the fallback icon `⚙` comes
  from another face — with the site's woff2 faces as TTFs (lessons §1) the *old*
  dumps rendered byte-identical SVGs but PNGs that differ in that icon's box
  alone. So only the change was carried over: each new PNG is the committed one
  with the pixels where the new Linux render differs from the old Linux render
  (the digit's 13×15 px box) taken from the new render — checked disjoint from
  the icon's box, the result differing from the committed image in that box
  alone and from the new Linux render in the icon's box alone. The SVGs are the
  new renders as they are.

**Tests** (+17): `config` — the default and an old file read `auto`, a
choice survives a save, six foreign values read as `auto` without costing the
file, names/chords/cycle pinned, the raw-JSON reader agrees with the typed one;
`keys` — under every choice the three fallbacks break and a bare `Enter` sends,
`Ctrl+Enter` breaks only under its own choice, each named chord is one the
predicate accepts, and the `sent_as_enter` table (nothing marked where a
modified `Enter` is reported, `Shift+Enter` on a bare terminal, `Alt+Enter` too
in Terminal.app, `auto`'s own chord never); `screens/chat` — `Ctrl+Enter` sends under `auto` and breaks
once chosen, the fallback still breaks, the footer names `Ctrl+J` when chosen;
`settings` — the row (the `ru` `auto (Shift+Enter)` in a test binary), the marked
label in both locales, its full cycle, and
the multi-line editor following a key chosen a row up (footer included);
`self_model`, `notes` — `Ctrl+Enter` commits under `auto` and breaks once passed
in; `key_echo` — the outcome and the header follow the choice; `main` — the raw
reader beside a typo the typed parse rejects. **4819 unit tests green,
329 `#[ignore]`**, clippy `-D warnings`/fmt clean.

**A live model run is not required** (AGENTS.md §3) — keys and a settings row,
no engine, memory or tool. The rendered chat, settings and `F3` frames were
read through `TestBackend`.

### Post-M9: pasting a copied picture file, and the paste over SSH (done)

**What.** Stage 1 of [pasted-image-names.md](../research/pasted-image-names.md) (forks
A1 and A2, the owner's decision of 2026-11-08): a picture file copied in a file manager
is pasted — staged as `/image attach <path>` stages it — and an empty `/image paste`
over SSH says that the clipboard is the remote machine's. Stage 2, the names, is next.

**Why — measured before** (research §3.1, Windows 11, arboard 3.7.0): *Copy* on a file
in Explorer puts `CF_HDROP` on the clipboard; `get_image` failed on it while
`get().file_list()` returned the path, and `/image paste` told the person who had just
copied a picture that there was none. Over SSH the clipboard the app reads is the remote
machine's — on a pod there is none — and the same refusal asked them to copy again.

**Key decisions.**

- **Pixels, then files, then text.** Files come before `Ctrl+V`'s text fallback because a
  Linux file manager offers a copied file's path as text too, and a copied picture must
  be staged rather than pasted as its path.
- **A picture is judged by its extension before anything is read**
  (`image_prepare::has_image_extension`, the list of the decoders compiled in). A wrong
  "no" costs nothing — `Ctrl+V` pastes text as it did; a wrong "yes" is refused by the
  decoder, which judges the bytes. A copied file that is not a picture leaves `Ctrl+V`
  alone and is **named** by `/image paste`, which points at `/file attach`; in a mixed
  selection the pictures are staged and the rest named once, by the runtime, before the
  staging notes.
- **One command for the selection** (`AppCommand::ImagePasteFiles`): the per-message cap
  is applied to the batch, and what does not fit is said once. Sent as one attach per
  file, every file would pass the early cap check, since none has landed yet.
- **The cap is checked again where an image lands.** Found while designing the batch:
  stagings in flight together each pass the early check before any lands, so before this
  an attach typed while a paste still encoded could take a message past
  `images.max_count`. A copy that replaces one already staged (same source) takes no new
  slot.
- **"Far" is SSH without a forwarded display** — `osc52::session_looks_remote()` and, on
  Linux, neither `DISPLAY` nor `WAYLAND_DISPLAY` (under `ssh -X` arboard talks to the
  person's own display server, and the clipboard is theirs). Only the typed command
  says it; `Ctrl+V` stays a paste.
- **`ImageSource::File` holds a `PathBuf`**, so a path off the clipboard never takes a
  round trip through a lossy string.
- **The clipboard is read through a seam** (`PasteSource`, implemented by the runtime's
  arboard slot), so `paste_from_clipboard`'s routing is tested over a clipboard the test
  makes. The PR's first analysis failed Sonar's gate at **68.9 %** coverage on new code:
  the routing was reachable only through a real clipboard, and the new `#[ignore]`
  round trip sat in the inline `mod tests`, where CI never runs it — the trap #720 met.
  Both real-clipboard round trips now live in `runtime/clipboard/tests/live.rs`, which
  `cargo llvm-cov` leaves out; measured locally the PR's new lines are then 92 % covered.
- The key-reference gate read `notes.txt` in a new test as a bundle key (the `notes.`
  prefix) — docs/lessons.md §7's collision, again; the fixture became `letter.txt`.

**Tests** (+16, +1 `#[ignore]`): `image_prepare` — the extension judged by the decoders we
have (`heic`, `tiff`, a dotfile, `archive.png.zip` are not pictures); `runtime::clipboard`
— the "far" rule (SSH with and without a forwarded display), copied files split keeping
their order, the names a note shows (three, then `…`), each reason a typed paste finds
nothing worded in both locales with its route; the orchestrator — copied pictures staged
under their own names with their paths as sources, a batch past the cap staging what
fits and saying the rest once, a batch with no room refused before any work, and the cap
at landing for stagings that raced past the early check (a bare orchestrator, since
through the loop the race is timing), a batch with no chat open; `runtime` — the paste's
routing over a fake clipboard: pixels first and nothing else asked, copied pictures
staged together with the rest named once and their paths never pasted as text (both
routes), pictures alone leaving no note, `Ctrl+V` over non-pictures still pasting text,
each reason a typed paste finds nothing; and the system clipboard read through the seam,
read-only, empty where it cannot be opened. **4734 unit tests green, 315 `#[ignore]`**
(on the tree merged with `main`), clippy `-D warnings`/fmt clean.

**Live check — GO** (2026-11-08, Windows 11, the real clipboard; the owner's clipboard
saved first and put back): `clipboard_file_list_round_trip` (new, `#[ignore]`, `runtime/clipboard/tests/live.rs`) puts a
picture and a text file on the clipboard as a file list — `get_image` finds nothing,
the list comes back, one staged and one named — and `clipboard_image_round_trip` still
passes. Then `mindfork demo` driven in a hidden console (`tools/console_probe.py`'s
`Session` from a scratch script), `/image paste` typed in four cases: two pictures and a
text file (both pictures staged under their names, the 3840-pixel photo downscaled to
1568, the text file named once); a text file alone (named, `/file attach` offered); an
empty clipboard (today's message); an empty clipboard with `SSH_CONNECTION` set (the new
message). `Ctrl+V` was not driven: the inbox console handles that key itself, and past
the key the route is the same function.

**A live model run is not required** (AGENTS.md §3): no engine, memory or tool is
touched — the staging path is the attach's.

### Post-M9: a name for a pasted image (done)

**What.** Stage 2 of [pasted-image-names.md](../research/pasted-image-names.md) (forks
F1–F9, the owner's decision of 2026-11-08, every one as recommended). With
`images.name_pasted` on — Settings → Images → *Name pasted images*, **off** by default —
the chat's own engine names a pasted picture, which becomes `clipboard/<slug>.png`; a
send right after the paste waits for the name, at most 10 s; `/image paste <name>` names
it by hand; and every pasted name is unique in its chat, with the switch on or off.

**Key decisions.**

- **The chat's own engine, asked at paste, one attempt** (F1, F2). The request is the
  one the research measured — a fixed English system message (F3), the image as the one
  content part, the automatic title's muted sampling — in the silent lane, yielding to a
  turn that needs its room. A failure of any kind is a log line and the image keeps
  `clipboard.png` (F9).
- **The wait parks the turn before it is built** (F4). The turn's request, the label
  before each image and the chat's list of files in the system prompt are all rendered
  from the chat when the turn starts. Waiting *inside* the turn and patching the label
  was weighed and dropped: the pinned list of files and its `/w/in` names would keep the
  old name, and a withheld image's marker names it too. So `handle_send` reserves the
  turn — `GenerationStarted` sent, the state machine begun, so the screen shows it, `Esc`
  stops it and nothing starts beside it — and `start_generation` builds it under that id
  once the names land or 10 s pass. `Esc` and a chat switch end a parked turn with no
  request (`unpark_if_cancelled` after both places a turn is cancelled).
- **One board decides whether a name may still land** (`features::image_name::NameBoard`):
  `Pending` → `Named` only while the image waits; a turn that stops waiting settles the
  rest, so a late name is dropped rather than rewriting a label the model has read.
- **`Shape::Name` in the session budget**, priced with the image's tokens as a floor and
  never recorded: the text estimate cannot see an image, so its exact-to-estimate ratio
  would be the picture's size, not the tokenizer's density — and recorded under the
  title's kind it would have priced every later title by it.
- **The slug is the only part of the answer kept**: `a–z`, `0–9` and single hyphens for
  the model's name, any letters for a typed one; at most five words and 48 characters;
  quotes and a trailing image extension stripped first (an answer in backticks hid its
  `.png` in the first draft — a test caught it).
- **`clipboard/` stays a prefix, not a folder** (F5): `/image remove`, `/file remove` and
  `files` also take the part after it (`message_image::short_name`), which is what
  `/w/in` calls the file. **Unique across the chat** (F6): the first free
  `clipboard*.png` used to be looked up among the *staged* images only, so a chat with
  several sent pastes held several `clipboard.png` that no command could name.
- The settings row shifted the settings dumps' section counter (Memory 25 → 26):
  regenerated; the renderer reproduced the old dumps pixel for pixel first.

**Tests** (+18, +1 `#[ignore]`): `image_name` — answers to slugs, hostile and empty
answers, typed names keeping their letters, the thoughts fallback, the prefix, the first
free number, the request's muted shape, the board landing a name only while awaited;
the orchestrator — a pasted image taking the model's name in the list and the next
turn's label, nothing asked with the switch off, a send right after a paste reserved at
once and built after the name, a name past the wait dropped (virtual time), `Esc` while
parked ending the turn with no request, a typed name used and a blank one refused,
names unique across the chat, removal by the short name; the settings switch off by
default; `MessageImage` matching its short name. **4752 unit tests green, 316
`#[ignore]`**, clippy `-D warnings`/fmt clean.

**Live — GO** (2026-11-08, `a_pasted_image_is_named_live`: the app's settings screen
pasted, a message sent at once):

| Engine | Name | Named after the send | First token |
|---|---|---|---|
| Gemma 4 E2B Q8_0 + projector, llama.cpp b12191, RTX 4090 | `clipboard/model-server-settings.png` | 0.54 s | 0.91 s |
| Gemma 4 31B Q4_0 + projector, same stack | `clipboard/llm-server-settings.png` | 1.03 s | 3.76 s |
| Claude Haiku 5.5 through OpenRouter | `clipboard/llama-server-settings-panel.png` | 1.53 s | 4.64 s |

Each turn streamed only after its image was named.

### Post-M9: the clipboard on Wayland, read directly (done)

**What.** arboard's `wayland-data-control` feature is on: on Linux the app reads and
writes a Wayland session's clipboard through the compositor's data-control protocol,
and falls back to X11 where the compositor offers none. The roadmap item the
pasted-image track left (the clipboard with no XWayland), measured at the owner's ask
and turned on at the owner's decision (2026-11-09); the numbers are in
[pasted-image-names.md](../research/pasted-image-names.md) §3.3.

**Why — measured first** (Docker, Arch, headless sway 1.12; a checker making the
paste's arboard calls, built both ways): with no XWayland the shipped build could not
open the clipboard at all — no pasted picture, no copied file, no local copy, only OSC
52; **and with XWayland** a picture a Wayland app copied (`wl-copy`) never reached it,
since wlroots syncs the selection into X only towards a focused X window and an app in
a terminal has none. With the feature every case read the picture and the file list.

**Key decisions.**

- **No new system library**: `wl-clipboard-rs` and `wayland-client` are pure Rust —
  the same `libc`/`libgcc_s` under `ldd`, a run in a bare `ubuntu:24.04` with no
  `libwayland`, an instant fall-back when no compositor answers. So nothing changes
  for a pod, an installer or a package's dependencies.
- **One supply-chain catch**: the lock first took `wayland-scanner` 0.31.10, whose
  `quick-xml` 0.39.4 carries RUSTSEC-2026-0194/-0195 — a build-time parser, but the
  audit job would have failed on it. `cargo update -p wayland-scanner …` took 0.31.11
  with `quick-xml` 0.41; `cargo deny check` — advisories, bans, licences, sources — is
  clean. Thirteen crates arrive, all MIT or MIT/Apache-2.0; `tree_magic_mini`'s
  `with-gpl-data` stays off.
- **Copying, said rather than worked around**: text the app copies is served by the
  app, so a session with no clipboard manager loses it once the app quits — arboard's
  X11 behaviour already. Before, such a session could not copy locally, and the OSC 52
  fallback left the text with the terminal.

**Tests.** No unit test can see a compositor; the count is unchanged (**4752 green,
316 `#[ignore]`**). **Live — GO**: the app's own test binary, built for Linux in
`rust:1.96.0-bookworm`, run in a Wayland session with no XWayland, in sway with
XWayland and in plain X11 (Xvfb): both real-clipboard round trips
(`clipboard_image_round_trip`, `clipboard_file_list_round_trip`) and the clipboard unit
tests pass in all three — and with `--nocapture` the round trips printed their results
rather than a skip, which a session with no clipboard would have shown
(docs/lessons.md §6). Windows' gates are untouched by a Linux-only feature and green.

### Post-M9: the clipboard on GNOME and KDE, and a paste refused for a clipboard that will not open (done)

**What.** The two desktops [pasted-image-names.md](../research/pasted-image-names.md)
§3.3 left unmeasured, measured at the owner's ask (2026-11-09; §3.4), and the one
defect they turned up, fixed: a `/image paste` whose clipboard would not open was told
the clipboard held no image and asked to copy one.

**Measured** (Docker, the compositors headless — KWin 6.8.2 and 5.27.11, mutter 51.1
and 46.2, from Arch and Ubuntu 24.04; `wl-copy` and `xclip` playing the apps; the app's
test binary built for Linux): the current build pastes a Wayland app's picture and a
copied file, and copies, on all four. Plasma is read over data-control — 6.8 offers
only `ext-data-control-v1`, 5.27 the wlr one — and had sway's gap before the previous
entry: KWin, too, syncs into X only towards a focused X window. GNOME offers no
data-control at all, and arboard's X11 fallback works there because mutter bridges
the selection with no focus; mutter also keeps copied text after the app quits. GNOME
with XWayland turned off has no clipboard for a program in a terminal.

**Key decisions.**

- **Ask once more, at the refusal.** Four readers fold an open failure into "nothing
  there", which is right for routing. The refusal now asks `PasteSource::unreachable`,
  which tries `arboard::Clipboard::new()` again and keeps the error — cheap where it
  fails (no display: at once), asked only once everything else came back empty, so the
  paste's order is untouched and `Ctrl+V` stays silent: the terminal has already
  pasted what it could.
- **The session speaks before arboard.** On Linux arboard's error is the X11
  fallback's, "X11 server connection timed out", naming a server the person may never
  have had. No display variable at all is `NoDisplay` — a pod's web terminal, which is
  not SSH, so the distance did not speak either — pointed at copying the file over and
  at an address; Wayland alone with a compositor answering on its socket is `NoBridge`,
  named as GNOME without XWayland; a `WAYLAND_DISPLAY` nobody answers on (an old tmux)
  or an X server that refuses is quoted in arboard's words. The socket check is what
  keeps a stale variable from being blamed on GNOME.
- **SSH first, still**: over SSH the clipboard fails to open too, and the distance is
  the better reason.

**Tests.** Five unit tests new or extended — the refusal's six cases in both locales,
the session's reading of a closed clipboard, libwayland's socket rule, a socket that
answers only while something listens (Unix), the routing through the paste seam — and
the read-only `clipboard_refusal_in_this_session`, `#[ignore]`: **4755 green, 317
`#[ignore]`**. **Live — GO**: the Linux test binary in eleven sessions of the stand.
Wherever the clipboard opened — KWin and mutter with XWayland, KWin without — both
round trips ran and the refusal kept the old words; mutter 51.1 and 46.2 with no
XWayland gave `NoBridge`; no display at all gave `NoDisplay`; a stale `WAYLAND_DISPLAY`
and mutter's XWayland without `XAUTHORITY` gave arboard's words.

### Post-M9: `Alt+V` — the image paste by key where the terminal keeps `Ctrl+V` (done)

**What.** The owner reported on 2026-11-13 that pasting a picture did nothing on
Windows: a picture copied in Paint.NET, then a screenshot (PrintScreen, a region
selected), and `Ctrl+V` in the input box each time. `Alt+V` now stages the clipboard's
image in every terminal.

**Measured, before any code.** The clipboard held `PNG`, `CF_DIBV5`, `Bitmap` and
`CF_DIB`, and no text. The read-only `clipboard_refusal_in_this_session` read it through
arboard as 1407×232, so the reader was fine and `/image paste` worked. Windows Terminal
1.25.2733 had `ctrl+v` bound to its own `paste` (the owner's `settings.json`, and the
defaults besides). It looks for text, finds none in a picture, and sends the app
nothing. This is the gap the entry *pasting an image from the clipboard* above already
recorded. The fix it chose was a command, which a person has to know about, and the
key everyone presses did nothing at all. Claude Code and Cursor's CLI hit the same wall
on Windows, and Alt+V is the convention there. Windows Terminal's `defaults.json`
binds no `alt+<letter>`.

**Key decisions** (by the agent, on the owner's go-ahead for the change).

- **`Alt+V` is `/image paste`, not a second `Ctrl+V`.** It stages a picture or picture
  files, and with neither it refuses in the command's words, naming `/image attach`. It
  never pastes text. Someone who presses the image key over text learns why nothing was
  staged, where a text paste would hide the mistake. `Ctrl+V` keeps its text fallback.
- **One predicate, two readers.** `shared::keys::is_image_paste_chord` is asked by
  the chat screen and by `mindfork keys`, so the echo cannot name a chord the chat does
  not take. It reads the physical key, as every `Ctrl` shortcut does (`Alt+м` on the
  Russian layout). It refuses anything with `Ctrl`, because `Ctrl+Alt` on Windows is
  AltGr, which types text.
- **The draft is left alone.** A picture is staged *for* the message being written, so
  the chord neither types `v` (an `Alt`+letter never did) nor clears the box, unlike the
  typed command.
- **The help names both keys.** The `Ctrl+V` row now says it pastes an image when
  there is one, which it has done since the clipboard-image entry while its row still
  said "paste text".

**Tests.** Unit: the chord (with and without `Shift`; not `Ctrl+V`, `Ctrl+Alt+V`, a
bare `v` or `Alt` on another letter), the chat screen (`Alt+V` gives the command's
intent and keeps the draft), and `mindfork keys` naming it: **4815 green, 318
`#[ignore]`**. **Live — GO** (Windows 11, the Windows console, `tools/console_probe.py
--scenario image-paste`, new). With a 64×32 picture on the real clipboard, `Alt+V`
attached `clipboard.png` (64×32, ~6 tok) and the draft stayed `look`. With text on the
clipboard, `Alt+V` refused and named `/image attach`, and an injected `Ctrl+V` pasted
the text. The scenario keeps what the person had copied and puts it back: the owner's
1407×232 screenshot came back, as a bitmap. **Control arm, red:** the same scenario on
a build without the chat screen's arm failed both `Alt+V` checks. `--scenario keys`
echoes `Alt+'v'` as `the shortcut Alt+V`. The probe injects into a console, which
tests the app but not which chords the terminal lets through. The owner closed that
gap on 2026-11-13: in **Windows Terminal** itself, `Alt+V` staged the clipboard's
picture, both with *Name pasted images* on (the chat's model named it) and with it off.

- **Merged** — PR 952, by the owner, 2026-11-13 17:38:21Z, merge commit `131bf8ac`.
  - CI was green in all nine checks. Tests took 3 min 50 s on Ubuntu, 5 min 17 s on
    macOS and 5 min 06 s on Windows; the Windows-only clippy took 5 min 21 s and the
    lints 1 min 33 s.
  - SonarCloud's gate passed: no new issues, no hotspots, 100.0% of the new code
    covered, 0.0% duplicated. The first analysis had raised one S1192, a chord spelt
    four times in the probe, and `e4eb8aba` named it once.
  - **Not released yet**: `Alt+V` waits in `CHANGELOG.md`'s `[Unreleased]` beside 949's
    help line and 950's token counter, and `v0.26.2` is still the newest release.

### Post-M9: the input reader under a stream of mouse reports (done)

**What.** Stage 1's first half of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) §5.2),
a fix that stands alone and needs no fork: it repairs today's scroll mode (`Ctrl+W`)
and is the ground permanent capture will stand on. The research measured both defects
in a pty on 2026-11-14 (§3): two mouse reports reaching one read — a slow frame, or
packets bunched on an SSH link — took the drain for a Windows paste, whose tail-chase
the pointer's stream kept going until it rested (no frame meanwhile, a typed key drawn
~0.65 s late); and every movement with no button held was a frame that changed nothing.

**Key decisions** (§5.2, decided with the research).
- **The paste detector counts keys only.** A drain is a paste candidate when it holds
  two key presses (`PASTE_BURST`); the chase ends once no key — press or release, since a
  Windows paste arrives as down/up pairs — has come for `PASTE_GAP` = 20 ms. Mouse
  reports arriving meanwhile are collected and never keep it alive. The chase used to be
  `while poll(PASTE_GAP)`, a gap between *any* two events; it is now a deadline from the
  last key, so the reader needs a clock.
- **`read_batch_from` reads an `EventSource`** — `read`, `poll`, `now` — instead of
  two closures: crossterm's reader in the app (`TerminalEvents`), and in the tests a
  `Wire` that hands out scripted events on a virtual clock, so an 800 ms stream is a
  test that takes no time. `handle_input_tick` takes the source too.
- **`MouseEventKind::Moved` is dropped in `collect_press`**, beside key releases.
  Nothing in the app answers a hover, and the Windows console reports every movement
  whatever mode is asked for (§4.6). A movement with a button held is a `Drag` and stays.
- **A tick whose batch ends up empty draws no frame** — the change-driven loop's rule
  (spec §4.4.1) applied to what is left after the drop, not to what the terminal sent.
- `mindfork keys` reads through the same `read_batch`, so it shows no movement either:
  it shows what the app receives.

**Measured, after** — the research's probe (`mindfork demo` in a pty, 120×36, capture
on by `Ctrl+W`, SGR reports at a fixed interval, frames counted by their
`ESC[?2026h`), the before in §3's table:

| Stream | Reports per read | Before | After |
|---|---|---|---|
| left drag, 100, every 8 ms | 1 | 100 frames | 100 frames |
| plain motion, 100, every 8 ms | 1 | 100 frames | **0** |
| wheel, 60, every 10 ms | 1 | 60 frames | 60 frames |
| left drag, 50 pairs, every 16 ms | 2 | **0** during, 1 after | **50** during |
| plain motion, 50 pairs | 2 | 0 during, 1 after | 0 |
| wheel, 30 pairs, every 20 ms | 2 | 0 during, 1 after | **30** during |
| plain motion pairs, `a` typed at 160 ms | 2 | `a` drawn ~0.65 s late | first frame **0 ms** after the key, three runs — the same as `a` alone |

**Tests.** Unit, on the `Wire`: two reports per read for 800 ms are 51 batches, each
handed out the moment it arrived (the regression of §3); a key typed into that stream is
in the batch of its own read, at 160 ms; a real paste's chase ends `PASTE_GAP` after its
last key though reports go on every 8 ms; a paste in console chunks with a release
between them is one batch; a movement with no button never reaches a batch while a
press, a drag, a release of the button and the wheel do; a tick of dropped events marks
nothing dirty, a tick with the wheel does; the terminal's own source keeps the process
clock and answers a zero-wait poll at once, with a terminal or none. **Control arm,
red:** with the old rule (the drain's every event counted, the chase renewed by any
event) the three stream tests fail. **4851 green, 317 `#[ignore]`** on Linux (this
change adds no `#[ignore]`). No live run in the AGENTS.md §3 sense — no engine, memory
or tool path; the pty probe above is the live check of the reader.

### Post-M9: the *Mouse* setting — capture that follows the screen, the click on the release, the copy chip (done)

**What.** Stage 1's second half of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) §5.1,
§5.6; forks decided by the owner on 2026-11-14). Its sibling, the input path (§5.2), has
an entry of its own, *the input reader under a stream of mouse reports*. Nothing changes
for a user who touches no setting except the copy's feedback and `Ctrl+C`: the default
stays `terminal` until stage 2 brings the feed its selection.

**Key decisions.**
- **`interface.mouse` = `app` | `terminal`** (F1), read leniently like every setting
  that may grow; *Settings → Interface → Behavior*, first row. `terminal` by default
  for now, so a release between the stages changes nothing. **The legacy terminal mode
  vetoes capture** (`InterfaceSettings::mouse_captured`): conhost has no modifier around
  it. The row keeps the choice and says `app (off in the legacy terminal mode)`, the way
  the line-break row marks a chord the terminal sends as `Enter`.
- **`Ctrl+W` stays, for the session**, until stage 2 removes it with the setting's
  default flipped. A snapshot resets the session's flag only when the setting's verdict
  changes, so a save of another field keeps a flip. `ChatIntent::SetMouseCapture` is
  gone: the chat states a wish (`mouse_capture`), and the loop asks the terminal.
- **Capture follows the frame in front** (F7): `mouse_wanted` — the chat in front, no
  help dialog, no "too small" notice — goes to `MouseCapture::change` before every
  frame, and only a change reaches `ask_mouse`, so a tick costs nothing. The list, settings, the
  self-model viewer and the rest keep the terminal's own selection until stage 3 gives
  them a mouse. This also changes `Ctrl+W` today: capture used to stay on across
  screens that dropped every report.
- **Buttons and drags in SGR only** — `shared::mouse::EnableMouseReports`,
  `?1000h ?1002h ?1006h` — not crossterm's `EnableMouseCapture` with `?1003h` and
  `?1015h`. On Windows the command delegates to crossterm's console mode; no console mode
  gives buttons alone, so the reader's drop of movement (the entry above) does the rest.
  `mindfork keys` asks for the same, so it echoes what the chat receives.
- **A `chat://` address is followed on the release** (F8) of a click — a press and a
  release with no drag between them (`MousePress { dragged }`). A drag that starts on an
  address will select it once the feed has a selection. A release with no press of its
  own, the right and the middle button do nothing (F3).
- **The copy's outcome is a chip at the end of the status bar for 4 s** (F10). This
  covers the selection's `Ctrl+C`/`Ctrl+X` and the conversation's `F5`/`/copy` on the
  chat. The chat list keeps its notice line, which has room for the sentence. The chip
  is `CopyReport::chip`: the note's verdicts in a few words, so a chip fits beside the
  others. The research had planned the note's own wording, but that is a paragraph.
  Every dead end still names `/export` (lessons §4), and a failure's cause goes to the
  log. A plain copy, silent before, now says `copied`. The loop asks `expire_copy_chip`
  each tick and draws one frame when the chip goes. The latent defect the research
  noted — an OSC 52 note pushed during a stream split the reply — goes with the note.
- **`Ctrl+C` leaves the field's selection in place** (F2, second round); `Ctrl+X` cuts
  as before.

**Screenshots.** The Interface section's row count in the settings frames went 26 → 27.
The four dumps were regenerated (`dump_demo_frames`) and their pictures redrawn
(`tools/screenshots.py`). On this machine the redraw also moves a few hundred pixels of
anti-aliasing in the `⚙`/`▸` glyphs, which a fallback font draws, and in frames whose
dumps did not change. Those other pictures were left as committed.

**Tests.** The setting (default, an old file, the round trip, a newer value read as the
default without losing the file, the veto); the capture command's bytes; the reconciler
(asked once per change, the exact bytes each way) and `mouse_wanted` across the chat,
the list, the help and the notice; the setting seeding the session flag and `Ctrl+W`
surviving another field's save; the settings row (default, cycle, the veto's label, the
choice kept); the click on the release, and a drag from an address, a stray release and
the other buttons following nothing; `Ctrl+C` keeping the selection
(`ctrl_c_copies_selection_ctrl_x_cuts` rewritten for it); the chip's expiry, a newer
chip's clock, and no note in the feed; the chip as the pill's last chip, muted or in the
error colour; the chip's wording in every locale against the note's verdicts. The "no
command is a silent no-op" gate counts `/mouse`'s flip as visible. The request's bytes
are checked on unix only: on Windows it is the console's input mode, and the first CI
run failed there on exactly that. **4864 green, 317 `#[ignore]`** on Linux, with the
input path's tests merged in. No live run in the AGENTS.md §3 sense (no engine, memory
or tool path). How it feels in Windows Terminal over SSH and natively — the setting,
`Shift` for the terminal's selection, the chip — is the owner's check (P0 of the
research).

### Post-M9: a copy over OSC 52 reads as a copy (done)

**What.** The owner's live check of stage 1 of the mouse track, on 2026-11-15, in
Windows Terminal on Windows 11: all good natively. Over SSH to the droplet every
`Ctrl+C` showed `sent via OSC 52, unconfirmed — /export`, though the text had been
copied each time. Nothing was broken: the droplet has no clipboard, so every copy over
SSH goes through OSC 52, and its chip was the honest "sent, not confirmed" that the
OSC 52 track chose for its note (docs/history/osc52-clipboard.md F4). As a feed note it
came up rarely; as a chip, on every copy, it was the noise the chip had been meant to
avoid.

**Decision** (the owner's, 2026-11-15, from three options: this one; the full line on a
session's first send and the short one after; a plain `copied`). A send over OSC 52
reads `copied (OSC 52)`, in Russian the same words. The protocol named in it is the clue
for a terminal that drops the sequence (GNOME Terminal, Terminal.app, JupyterLab). The
route for that case, `/export`, stays in the manual's note and in the chat list's longer
notice. The two "too big" verdicts keep `/export` in the chip, since the app knows those
went nowhere. `CopyReport::message`, the chat list's sentence, is unchanged.

**Tests.** The chip test now holds a send to the plain copy's word plus the protocol,
in every locale, with no `/export`; the "too big" dead ends still name it. **4864 green,
317 `#[ignore]`** on Linux, unchanged in number. No live run needed (no engine, memory
or tool path); the owner's SSH session is the check.

### Post-M9: the feed's own text selection (done)

**What.** Stage 2 of the mouse track, its first half
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md)
§5.3–§5.6), on `feat/feed-selection`. With the *Mouse* setting at `app`, a drag in the
feed selects text, a double click takes a word and a triple the logical line, and a
drag held past the feed's top or bottom edge scrolls it. `Ctrl+C` copies what is drawn:
no rail, no padding, a wrapped paragraph as one line, rendered markdown without its
markup. The input box gets the same double and triple click, and a drag that never
leaves it: clamped to its edge, scrolling a draft taller than the box. The default stays
`terminal` and `Ctrl+W` stays. The second half — the toggle removed and the default
flipped (§5.7) — is a PR of its own, so this one can be tried with the setting at `app`
before the default changes for everyone.

**The invariant it rests on: a cached row is a drawn row.** The research's plan carried
the row facts "through `render`'s second wrap (identity today)". It was not quite
identity: the compaction divider and its summary went into the block unwrapped, and
`render` wrapped them. The block builder now wraps every row it emits to the panel's
width, the divider included. `render` draws the rows as they are and wraps only the empty
feed's placeholder. A test asserts every cached row fits the panel across widths, both
colour modes, an open fold, a tool card, a table and a diagram. With that, a selection
point is simply (block, row, column) into the cache, and the text of rows scrolled off
screen is still at hand for a copy. The screenshot dumps came out byte-identical, which
is the check that nothing drawn moved.

**Row facts.** Each cached block keeps a `RowFact` per row: the rail's width and whether
the row continues the line above. Both are made in the builder's wrap loop, the one
place that knows them. `wrap_ranges` keeps the whitespace at a soft break at the end of
the upper row, so joining a line's rows with nothing rebuilds it verbatim. The copy
trims the whitespace that ends a logical line (a code block's padding) and the trailing
newlines of a selection that ends on the separator under a message.

**Read against the drawn frame, like the click map.** `DrawnRows` keeps the last
frame's inner area, scroll and each block's first row. A press resolves against it. A
drag keeps the pointer's cell and is resolved again after every frame
(`follow_pointer`), which is what makes a wheel or an autoscroll step under a resting
pointer grow the selection. The terminal reports nothing while the pointer rests, so the
loop asks `ChatScreen::mouse_tick` every tick: the feed scrolls a row per
`AUTOSCROLL_STEP` (50 ms), and the input box moves its selection a row past the visible
ones. The highlight is painted on the buffer after the `Paragraph` and outside the block
cache, like the search highlight. It runs from past the rail to each row's last glyph,
in `Palette::selection`, which is reverse video in the monochrome mode.

**The arithmetic is apart** (`widgets/feed_selection.rs`): points, row facts, the cells
painted, the copy's text, a word and a line, and a drag grown by its press's unit. It
reads rows through a `FeedRows` trait, so it is tested on hand-made rows without a
terminal. `CharClass`/`class_runs` moved from the input box to `shared/wrap.rs`, so a
double click in the feed and one in the box share the word boundaries `Ctrl+←/→` stops
at. A press counts as the second or third of a click on one cell within 500 ms
(`shared::mouse::ClickCounter`), since crossterm reports presses, not clicks.

**The grammar, as decided** (F2, F3, F5, F6, F8, F9). A press remembers its panel
(`MousePanel`), and the drag stays there. A drag report back on the press's cell is not
a drag, since a console can report movement inside one cell. One selection is on the
screen at a time: the feed's drag ends the box's, and a press in the box ends the feed's.
A click outside the feed's selection ends it, and one inside keeps it. So does `Esc`, and
so does a copy. A cursor move (any key the box handled) and typed or pasted text
(`mark_input_changed`) end it. A reply starting drops it (`set_selectable(!generating)`
before the feed is drawn), and until the reply ends a drag or a double click in the feed
selects nothing. The wheel and a reference's click still work then. What else drops it
is whatever makes rows anew: a `CacheKey` change, a rebuilt or removed block it covers,
a chat switch. A block of a new chat that happened to match by fingerprint would
otherwise keep it, so activation clears it explicitly.

**Found in the owner's live check (2026-11-15), fixed before the merge.** Ending the
selection with a click on empty space was erratic in every terminal tried (Windows
Terminal over SSH and natively, conhost, VS Code), and it seemed to come with scrolling.
The cause was the test for "a click inside keeps it". It asked whether the clicked point
lay between the selection's ends in reading order, and that span holds the empty cells
beside every row the selection crosses. A long selection, the kind a scroll makes, kept
itself on most clicks beside it; a short one did not, which is what tied it to scrolling.
A pty probe reproduced it: a four-row selection survived clicks beside row 2, after the
start on row 1 and before the text of row 4. "Inside" is now the highlight
(`selection_holds` asks `painted_on`), and the release ends the selection on any click
off it, whatever the click count. The neighbouring trap went with it. A second click on
the same empty cell within 500 ms counted as a double click and selected the row's last
word, so a hurried "click again" produced a new selection. A double or a triple click
beside the text (`content_cols`) is now a plain click.

**Not yet:** a quote's `> `, the thoughts' gutter and a tool card's indent are drawn on
every row of their lines, so a copy keeps them and breaks those lines at the panel's
width. That is stage 2b, which needs the markdown writer to report the same two facts.

**Tests.** The arithmetic on rows: a wrapped paragraph as one line, a code block without
its padding or rail, blocks kept apart, a wide glyph taken by either half, the highlight
skipping the rail and the padding, a table as drawn, a word, a line, a drag grown by
words. The feed on `TestBackend`: a drag both ways over a wrapped paragraph, a code
block through markdown, the highlight's cells in both colour modes and from the rail,
dropped by a resize, `Ctrl+T`, `Ctrl+O` and the theme, kept by a message appended below,
dropped by its block rewritten or taken back but not by another block's, a double and a
triple press, an autoscroll that copies every one of thirty messages it passed (Claude
Code #83961) and stops at the top, nothing selectable while a reply streams, every
cached row fitting the panel. The box: a drag clamped at each edge, a tall draft scrolled
to its end, a word, a run-wise drag and a line. The chat: `Ctrl+C` copying the feed's
selection twice and keeping it, `Esc` and the right button keeping it, no intent from a
drag or a release (opencode #51056), each thing that ends it, the feed and the field
never both selected, double and triple clicks timed in both panels, a reply dropping the
selection with the wheel and a reference still working, the tick's autoscroll in the feed
and in the box, a key ending a drag but keeping its selection, a chat switch. The OSC 52 case of §7 (a send told as such) is the
chip's, decided otherwise by the owner on 2026-11-15. With the live check's fix: only the highlight holding a click, a row's text, a double click beside it selecting nothing, a click beside a long selection's middle row and its double. **4902 green, 317 `#[ignore]`** on
Linux. No live run in the AGENTS.md §3 sense (no engine, memory or tool path). How it
feels in Windows Terminal over SSH and natively, in conhost, VS Code's terminal and the
web demo — and a selection with Cyrillic and emoji pasted into Notepad — is the owner's
check (research §7).

**A pty run on the droplet** (`mindfork demo`, 100×30, no clipboard, so a copy goes out
as OSC 52): a drag over a 27-character phrase of the scripted reply painted exactly
those 27 cells; `Ctrl+C` wrote an OSC 52 sequence that decodes to the phrase, and the
chip read `copied (OSC 52)`; a click two rows up cleared the highlight; a double click
copied the word under it.

### Post-M9: the app holds the mouse by default; `Ctrl+W` is gone (done)

**What.** Stage 2's second half of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) §5.7,
F1), on `feat/mouse-app-default`, after the feed got its own selection. `MouseMode`'s
default is `App`: a `settings.json` without the field (every released one) reads as the
app holding the mouse in the chat. A file that holds `"mouse": "terminal"` keeps it.
Only builds of `main` since stage 1 wrote the field, so that is the owner's own file, if
anyone's. `Ctrl+W` and `/mouse` are removed (`UiCommand::Mouse` with them), and so is
the session flag that a settings snapshot used to reset only when the setting's verdict
changed. `ChatScreen::mouse_capture` is now the setting's verdict through the legacy
terminal mode's veto, and `false` until the first snapshot. `mindfork keys` keeps its
own `Ctrl+W`: it is the diagnostic that shows what a terminal sends with capture and
without.

**The status bar's light went with the key.** The `mouse: select`/`mouse: scroll` cell
was the widest of the bar's hints, and in scroll mode it was pinned ahead of `F1` in the
accent colour as the mode's indicator. With no mode to show, the hint list is the five
fixed keys (`HELP_IDX` 1 → 0, `STOP_IDX` 6 → 5, the keep order without a pinned
variant). A generating pill at 120 columns now keeps all five hints in its corner where
it used to shed two. The hint grid's `accent` cell and `Palette::hint_highlight_value`
existed only for that light, and are removed rather than left as an option nobody
passes.

**What replaced it in words.** The help overlay names the terminal's own selection on a
row of its own (`Shift+drag`; `Option` in iTerm2, `Fn` in Terminal.app). The manual
names the terminals with `Shift` and Windows Terminal's two catches: `Shift`+right click
pastes, and its copy of a `Shift` selection joins the lines while `Ctrl+Shift+C` keeps
them. It also says when to choose `terminal`: VS Code on macOS, a screen reader. The
setting's hint says the same, at the height it had. The web demo's page stops offering
`/mouse` for the key a browser tab keeps.

**A typed `/mouse` now goes to the model as a message**, like any `/…` that is not a
command. That is the registry's rule (the input box's title marks a command as it is
typed, and does not mark this one); a refusal kept for one removed command was not part
of F1.

**Tests.** The setting's default and an old file read as `app`, a stored `terminal`
round-trips, and a newer value reads as the default. The chat holds the mouse from the
first snapshot, the legacy mode vetoes it, `terminal` releases it, and `Ctrl+W` changes
nothing. The settings row starts at `app`. The bar's shedding is rewritten for five hints
(synthetic widths: all five in one row, then as a 3×2 block, new chat shed first, the
wide settings hint passed over for new chat, `F1` alone, nothing below `F1`'s cell), and
the keep order is pinned without a mouse entry. The three tests of the light and the
toggle's own test are gone. **4898 green, 317 `#[ignore]`** on Linux. The chat
screenshots (`chat-dark-en`, `chat-light-en`) were regenerated; their status bar lost
the cell.

**A pty run on the droplet** (`mindfork demo`, default settings): the terminal is asked
for `?1000h ?1002h ?1006h` at start with no key pressed; `Ctrl+W` writes no mode at all;
a drag and `Ctrl+C` copy `double the window` over OSC 52 with the chip
`copied (OSC 52)`; the status bar reads `F1 help · Esc chats · Ctrl+N new · Ctrl+P
settings` with no `mouse:` cell. How it feels where the owner works is the owner's
check (research §7).

### Post-M9: a copy leaves the prefixes drawn as text out (done)

**What.** Stage 2b of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) §5.4),
on `feat/feed-selection-prefixes`. Some chrome in the feed is drawn as text on each row
of its lines: a quote's `> `, the `│ ` gutter of the thoughts and of the compaction
summary, and a tool card's `│ `/`└ ` gutters, its indent and the header's icon. A copy
took all of them, and where a builder had wrapped a line itself, the copy broke it at the
panel's width. That happens for a quote in the monochrome mode and for a card's long
result. All of this is now chrome to the copy and the highlight, and those rows are
joined back like the feed's own.

**How the facts travel.** The feed already kept a `RowFact` per row, made in the
block's wrap loop, but the loop sees a bare `Line`. The builders that draw a prefix now
say so as they push, with a `LineMark`: the prefix's width and whether the line
continues the one above. The marks come from two places:
- The markdown `Writer` keeps a `marks` vector in step with its lines at every place
  that adds one: `push_line` (the quote's width), the highlighted code, a table, the
  monochrome splice of a quote's rows, and `pad_code_block`. `render_marked` returns
  both, and `render_with` keeps its signature.
- The feed's builders push through a `Body` (lines + marks) instead of a
  `Vec<Line>`. Its push sites are `push_gutter_line`, `push_wrapped`,
  `push_gutter_lines` (the gutter plus a rendered line's own prefix on its first row),
  `push_trailing` and the card's gap row.

`RowFact::of_piece` turns a mark into the facts of the pieces the block's wrap makes of
the line. The first piece starts past the rail plus the prefix; a later piece starts at
the rail, since the wrap does not repeat a prefix.

**A trap found by the first test.** Recognising a prefix by its text was rejected at
once: a code line can start with `│ `. The other trap was in the data. `pad_code_block`
wraps an unhighlighted code block's long lines itself, then trims each row's trailing
whitespace and pads it to the block's width, to square the background off. A row it made
continues the line, but the space the wrap broke at is gone and the row ends in padding.
So a mark has `glue: Option<u8>`. `None` joins the rows as they are, because the feed's
wrap keeps the break's whitespace on the upper row. `Some(n)` trims the upper row's
padding and puts back the `n` spaces the trim took. Without it, an unlabelled
`cargo test --bin mindfork -- feed_selection --nocapture` came back as
`--bin mindfork  -- feed_selection          --nocapture`. A list's `- ` and `1. ` stay in
a copy: they are the list's content, not chrome.

**Tests.** The writer's marks: a quote per level, the monochrome rows continuing, a code
block's wrapped rows and their glue rebuilding the line. The join: padding dropped,
spaces put back, a feed-wrapped row joined as it is. The feed, copied whole on
`TestBackend`: a quote in both colour modes, thoughts in both, a tool card (no `│ `,
`└ ` or icon, its result as one line), a wrapped code line with its spaces, the
compaction summary, and a quote's `>` not painted. **4908 green, 317 `#[ignore]`** on
Linux; the screenshot dumps are unchanged. **A pty run** (`mindfork demo`) copied the
scripted `note_save` card as `note_save` / `content: …` / blank / `Note saved (id=…)`,
with no gutter, corner or icon. No live run in the AGENTS.md §3 sense.

### Post-M9: `Ctrl+C` and `Ctrl+X` in every field (done)

**What.** Stage 3a of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) §5.8),
on `feat/field-copy`. Planning stage 3 found that only the chat's box copied. The
selection track (stage B,
[docs/history/input-selection-undo-mouse.md](../history/input-selection-undo-mouse.md)
§5.2) gave every `InputBox` a selection. It wired the clipboard into the chat box alone
and left the other consumers "for later, with the same pattern". So `Shift` selected text
in the rename, the settings' editors, the self-model's and the notes' editors and the
search bars, and nothing could copy it: `on_key` swallowed `Ctrl+C`. Stage 3b's mouse
selection in those fields would have been the same dead end, so this comes first.

**How.** The widget still has no clipboard. `InputBox::clipboard_key` answers the two
keys with a `Clip`:
- `Copy(text)` keeps the selection (F2);
- `Cut(text)` removes the text undoably, and the caller marks it as an edit (spellcheck,
  validation, the filter);
- `Nothing` means there was no selection, or the field is masked. A cut in a masked
  field removes nothing, since nothing may reach the clipboard.

The keys are layout-independent and not AltGr text, like every shortcut in the widget.
The chat box's own `Ctrl+C`/`Ctrl+X` now go through `copy`/`cut` too. Each screen turns
the text into its own intent (`ChatListIntent::CopyText`, `SettingsIntent::CopyText`,
`SelfModelIntent::CopyText`, `NotesIntent::CopyText`). The runtime asks one question of
every intent, `AnyIntent::clipboard_text`, so a copy is routed the same way wherever it
was made: `copy_text`, then F10's chip. On the chat it is the status bar's. On every
other screen `compose_frame` draws it at the right end of the frame's last row, over the
footer's hints, since those screens have no chat status bar.

**Two smaller decisions.** In the feed's search bar, when nothing is selected in the
query, `Ctrl+C` copies the feed's selection, which is still drawn behind the bar. `Ctrl+X`
only ever cuts the query. And the help's *Globally* section gains `Ctrl+C / Ctrl+X`: the
keys now mean the same thing in every field.

**Tests.** The widget's keys: copy kept, cut undone, nothing without a selection, a
masked field, AltGr text, the Russian layout. Each screen's fields: the rename (the
spelling recheck flagged), the settings' editor (an error cleared by a cut), field search
(a cut re-filters), the model filter, a secret's editor copying nothing, the self-model's
editor, the notes' editor and search (a copy leaves the list, a cut widens it), the
feed's search bar. The runtime: every screen's copy is a clipboard text, and the chip is
drawn on the settings screen's footer. A copy through the pipeline would open the real
clipboard, which belongs to the `#[ignore]` round trips. **4919 green.** No live run in
the AGENTS.md §3 sense (no engine, memory or tool path).

**A pty run caught one wording.** The first cut sent a field's copy through
`deliver_clipboard`, the path a conversation's `F5` takes, which on the chat list puts
the whole sentence on the list's notice line. A rename's copy, run in a pty with no
clipboard (`mindfork demo`, `F2`, `Ctrl+A`, `Ctrl+C`), read *"Conversation sent to your
terminal's clipboard (OSC 52)…"* — about a title. A field's copy is the chip now, on the
list as everywhere else. The notice line keeps the conversation's copy. The same run
decoded the OSC 52 sequences: the settings' field search sent its Russian query whole and the
chip read `copied (OSC 52)` on the footer's last row; the rename sent the title.

### Post-M9: the mouse on every screen (done)

**What.** Stage 3b of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) §5.8,
F11–F12), on `feat/mouse-everywhere`, stacked on 3a. Before it, the mouse reached the
chat alone, and the other screens left it with the terminal (F7). Now every screen and
the help dialog answer it, and capture is on everywhere but the "window too small"
notice.
- **Routing.** `handle_mouse_event` gives a report to the help dialog first: modal,
  its wheel scrolls it. Otherwise `ActiveScreen::handle_mouse` gives it to the screen in
  front, and the intent goes through `run_intent`, the tail of `handle_key_event`
  factored out for both. Every screen but the chat takes the click count from the chat's
  `ClickCounter` (`count_click`), since one screen is in front at a time.
- **The wheel (F11)** scrolls the panel under the pointer, and the selection stays,
  pushed along by the edge it would leave.
- **A click (F12)** selects a row and focuses its pane. A double click sends `Enter` to
  the screen's own key handler, so it does exactly what the key does.
- **A popup takes the mouse alone**, as it takes the keys: the settings' editor, choice,
  model picker and search; the chat's link, server, spelling, emoji and profile pickers;
  the feed's search bar, whose wheel still scrolls the feed.

**Two shapes of list.** The lists on `ListScroll` draw one item a row through ratatui's
`List`. The helper now records where it drew: the area, the first row, the length and
the view. That is enough for `item_at`, `wheel` (with the padding of a list drawn with
`scroll_padding`) and `on_mouse`, the wheel-and-press every picker shares.

The lists drawn line by line from an offset — the self-model, the search hits, the
tasks, the notes, the changed files — record a `RowList` instead. It holds their items'
`RowSpan`s, each id the screen's own, and a row no span covers (a header, a decoration)
takes no click and no push. `RowList::wheel` is given the screen's own follow rule
(`keep_visible`, or `follow_item`), and pushes the selection to the nearest item that
rule holds at the new scroll. So the next draw leaves the window where the wheel put
it: the rule that keeps the selection in view did not have to change. Changing it was
fork F11's option (c), and it is the rule that recurred as a defect in eight lists.

**A long item is scrolled through.** The self-model's and the search screen's two copies
of `adjust_scroll` pinned a selected item taller than the window to its top on every
draw, so the wheel could never move inside a long insight. They are now one function,
`ui::follow_item`, which keeps a window that stands inside a selected tall item. A
selection the keys move onto one still shows its top: the window can be inside an item
only if the wheel put it there.

**A trap the pty caught, and a lesson.** The settings' menu has a title over a right
border alone. The title takes the first row, while the call passed the whole height as
`view_h`. Every unit test of a click on a section passed, and in a pty (`mindfork demo`,
SGR reports) the click picked the section below. The tests found the cell to click
through the same `item_at` they tested. The fix: the menu passes the rows its items get,
and the first row is the rows beyond `view_h`, rounded up (a title alone, or two
borders). A new test reads each shape's row text back from the buffer, and with the old
rounding it is red. docs/lessons.md §5 has the lesson.

**Tests.**
- The helpers: a click on the drawn row in every shape; the wheel's push and padding;
  the ends of a list; a list that fits does not move; `RowList`'s gaps, ids and both
  rules; a tall item scrolled through; `row_spans`; `FieldGesture`, including the tick's
  autoscroll.
- Each screen on `TestBackend`:
  - the chat list's wheel, click and double click, and a rename that keeps the mouse
    from the list;
  - the settings' menu, a field, a header taking none, a choice opened and picked by
    double clicks, the field pane's wheel landing on fields, the editor's drag;
  - the self-model's long insight, decoration and double-click edit;
  - the search hits' header;
  - the changes screen's panes and the cancelled revert;
  - the tasks' wheel and the transcript opened;
  - the notes' double-click open and note scroll;
  - the link picker, the emoji grid, the feed search bar.
- The runtime: the help's wheel, a click through the pipeline to the settings, the
  capture rule.

**4941 green.** **The pty run** (`mindfork demo`, SGR reports) showed capture on at
start, the chat list's click selecting and its double click opening the chat, the
settings' click on *Interface* (after the fix), and the help scrolled by the wheel. No
live run in the AGENTS.md §3 sense.

**The owner's live check: tabs.** Everything worked except clicks on the tabs, in the
settings and in the help. F12 had named rows, and a strip of tabs is no list, so neither
took a click. Now each strip records a `ui::TabHits`, each tab's columns on its row,
where it is drawn. A click on a settings subsection opens it, with the focus on the
strip where `←`/`→` leave it. A click on a help tab opens it, and on a strip too narrow
for every tab a `…` opens the nearest tab hidden on its side. The tests read the clicked
cell back from the buffer and find the tab's label there (docs/lessons.md §5). A pty run
opened *Impersonation* and *Commands* by a click. **4944 green.**

### Post-M9: a selection in read-only text — the mouse track complete (done)

**What.** Stage 3c of the mouse track
([docs/research/mouse-always-captured.md](../research/mouse-always-captured.md) F13),
on `feat/read-only-selection`, stacked on 3b. With the mouse captured on every screen,
text nobody edits had no selection at all. The terminal's own needs a modifier, takes
the borders with the text, and conhost has none. The owner chose the cheap form: a
selection over the visible cells of one panel. It covers:
- the help dialog's content, every tab, *About* included;
- an opened note;
- the changes screen's diff;
- an opened version of the self-model's history.

**How.** `shared::cell_selection::CellSelection` reads the panel back from the drawn
buffer instead of from its model:
- **Record.** Right after the panel draws, `record` takes each cell's symbol. ratatui
  draws a wide glyph's trailing cell as a blank, so the cell after a two-column glyph is
  recorded empty, and a selection starting on that half steps back onto the glyph.
- **Highlight.** `record` paints the selection backdrop the feed uses, so the monochrome
  pass keeps it as reverse video.
- **Dropped when the text changes.** A scroll, a tab, a resize or another file puts
  other text under the selection. Each draw's rows are compared with the last, and a
  difference drops it, so no screen has to remember to.
- **Grammar.** A press starts a gesture and drops any selection standing; a drag
  selects to the pointer, clamped to the panel; the release ends the gesture.
- **Copy.** `Ctrl+C` hands up each row's cells with their trailing blanks trimmed,
  joined by `\n`, as the screen's `CopyText`; the help hands it up as
  `HelpKeyOutcome::Copy`. The selection stays.
- **The chip.** It is drawn after the help dialog when one is open, so a copy from the
  help is said over the dimmed screen.

**Tests.** The selection itself: a forward and a backward drag, the clamp, a press
alone, new text dropping it, a wide glyph at the start. And each panel: the help's
content copied and kept until a scroll drops it, an opened note, the diff focused and
copied across rows, the history's version opened by a double click and its text copied.
**4951 green**, with 3b's tab fix merged in. **The pty run** (`mindfork demo`, the help's *Shortcuts* tab): a drag
over a row copied `select text` over OSC 52, and the chip read `copied (OSC 52)` on the
last row. No live run in the AGENTS.md §3 sense.

**The track is complete.** Stage 1 built the input path and the *Mouse* setting. Stage 2
built the feed's own selection and flipped the default, so `Ctrl+W` is gone. Stage 2b
left the prefixes out of a copy. Stage 3 added copy in every field, the mouse on every
screen and this selection.

### Post-M9: `/copy first N` and `/copy last N`; one label per reply (done)

**What.** Stage 1 of
[docs/research/block-fold-and-partial-copy.md](../research/block-fold-and-partial-copy.md),
on `feat/copy-first-last`. The roadmap's per-message copy was narrowed by the owner: the
mouse copies text, and a part of a conversation is copied by command. `/copy first N`
and `/copy last N` take the first or last N messages, as the feed draws them, in the whole
copy's format without the title (forks F1, F3). A bare `first` or `last` means one (F4).

**Found on the way (F2).** The formatter walked stored messages, and an agentic reply is
one message per round. A reply that said "Let me check" before its call therefore copied
as two `Assistant:` blocks, though the feed draws one bubble. Every copy now writes one
label per drawn reply: `F5`, `/copy`, the excerpt and a Markdown `/export`. Each round's
thoughts, text and calls follow in the order the round made them.

**How.**
- **One rule for a bubble.** `entities::chat::visible_row_count` already counted the
  feed's bubbles for the chat card, pinned to `FeedMessage::from_messages` by an existing
  agreement test. It became `visible_row_ranges` / `visible_rows`, the bubbles as
  message ranges, and the count is their length. So N on the command and "N msg" on the
  card count the same thing, with no third statement of the rule.
- **The formatter.** `chat_export::format_range(title, messages, CopyRange, …)` formats
  each bubble and drops one that copies empty under `config.copy` (a reply of calls only,
  with calls off; a note row). It then takes all, the first n or the last n, and returns
  `Copied { text, messages }`. `format_conversation`, which `/export` calls, is its
  `All`.
- **The route.** The registry's `/copy` row is now `Arity::Subcommand(["first","last"])`.
  The screen reads the count: from 1; `0`, a non-number or a second token is a note
  (`ui.cmd.copy_bad_count`). `ChatIntent::CopyChat` and `AppCommand::CopyChat` carry a
  `CopyRange`; `F5` and the chat list send `All`. An excerpt comes back as
  `AppEvent::CopyExcerpt { text, messages }`.
- **The confirmation.** `CopyReport::chip_of` and `message_of` name the count where the
  copy went somewhere: `messages copied: 3`, or `… (OSC 52)`. The count comes after a
  label because the bundles have no plural rules. A copy that went nowhere reads as any
  copy does.

**Tests.**
- The bubbles as ranges: a stray tool row, rounds, `new_bubble`, a note row; the count
  equals their length at every prefix.
- A reply's rounds under one label, with results copied and without.
- First and last, N past the end, empty bubbles not counted, no title, `First(0)`.
- The orchestrator's excerpt with its count, for a chat and a transcript.
- The screen's grammar, including the errors and no chat open.
- The counted chip and note in every locale.

**4957 green.**

**The pty run** (`mindfork demo`, OSC 52 decoded):
- `/copy last 2` copied the last question and its answer, and the chip read
  `messages copied: 2 (OSC 52)`;
- `/copy first` copied the first question;
- `/copy last 0` copied nothing and said so in the feed;
- `/copy last 99` copied all six messages without the title;
- `/copy` kept the title, with one label for each of the two replies.

No live run in the AGENTS.md §3 sense: the engine is not touched.

### Post-M9: `/edit N` — a message edited in place, in the input box's own mode (done)

**What.** [docs/research/message-edit.md](../research/message-edit.md), on
`feat/message-edit`; the owner's idea of 2026-11-18 (chat-branches.md §5.2, F2). A
message's text is changed where it stands, for a typo: nothing under it is cut, parked
or regenerated, and no branch is made. `/edit N` (or `/edit` for a list) opens message
N in the input box, in an editing mode as messengers have it (F1). `↑` in an empty box
opens the person's last message (F5). `Enter` keeps the text, `Esc` gives the box back.
The person's messages and the assistant's replies can be edited; a reply of several
rounds edits its last round that has text, and a note row is refused (F2). The old text
is not kept; the header says `edited` (F3). A message inside the part folded into the
summary is edited, and the note says the summary still holds what it said before (F4).

**The owner's condition on F1 — the undo history.** The mode does not put text into the
person's box: it **swaps boxes**. `std::mem::replace` sets the person's `InputBox` aside
whole, with its text, cursor, selection and both histories, and the edit gets a new box
whose history starts at the message's text. The swap back on `Enter` and on `Esc`
returns it unchanged. Every reader of `self.input` therefore acts on the edit while the
mode is open and on the draft when it is not, without a branch of its own. The design
named six properties of the swap. Each is a test, run on twin screens, one that edited
and one that did not:
`Ctrl+Z` stops at the message's text, `Esc` and `Enter` give back the draft and its
history exactly, the redo stacks do not meet, the message's text never becomes the
chat's draft (`mark_input_changed` leaves `draft_dirty` alone in the mode,
`take_dirty_draft` reads the set-aside box), and what is typed while the orchestrator's
answer is on its way stays the draft's.

**How.**
- **Entity.** `Message.edited_at: Option<DateTime<Utc>>` is additive
  (`skip_serializing_if`, ADR 0006): an older build drops the mark and nothing else, so
  no schema step. `entities/chat_edit.rs` holds `Chat::edit_target` (which stored message
  a bubble's edit changes) and `Chat::edit_message`. `edit_message` trims the text as a
  sent message is trimmed, refuses the same text and an empty one on a message with no
  picture, and clears an assistant message's `thought_signature`, which signed what the
  model wrote.
- **Orchestrator** (`app/orchestrator/message_edit.rs`). `EditOpen` answers
  `AppEvent::OpenEdit { chat, target }`, or a note: gone, a note row, no text. It is
  silent while a turn runs or a messenger holds the seat. `EditMessage` writes, marks
  the chat dirty and re-lands the feed with `FeedLanding::Reveal`. The note follows,
  with its two clauses where they apply: under the summary, and "the reply under it
  answered the earlier text — `Ctrl+R` writes it again". A refusal that arrives after a
  turn has started sends the person's text back, and the mode opens again on it.
- **Screen** (`screens/chat/edit.rs`). The mode is `Option<MessageEdit { message,
  number, part, draft }>`. The title says `editing #N · … · Esc cancel`; a bare box shows
  the tag `editing #N`. The border is drawn in the accent colour
  (`RenderOpts.accent`), the feed marks the message's rail, and the bar's `Esc` reads
  *cancel edit*. A command typed in the mode is text. Keys that would leave the chat or
  change it are held: `Ctrl+N/P/R/E/U/L`, `F3`, `F4`, `F7`, `Alt+V`, a picture pasted,
  a click on a `chat://` reference or a variant's `‹2/3›`. A turn started by something
  else (a follow-up, the messenger) keeps the mode, and `Enter` waits for it to end.
  Another chat activated by the app ends the mode first.
- **The feed's mark** stands before the model's name: `edited · gemma-4-31b-it`. On a
  narrow row the model's name is cut first.

**Found by the pty run.** The held keys' answer was a feed note, appended at the
feed's end. In the mode the feed stands on the edited message, seldom the last, so the
note was written out of sight and `Ctrl+N` seemed to do nothing. The answers moved to
the status bar's transient chip, the copy's. The run also showed the bar still
offering `Ctrl+N new` and `Ctrl+P settings`, keys the mode holds. `HELD_IN_EDIT`
leaves them out of the hints while the mode is open, and the width they free goes to
the hints that stay (docs/lessons.md §4, deriving a label). A second run showed the
chip still saying *finish the edit first* for its four seconds after `Esc`, over the
draft's box: a chip the mode put up (`CopyChip::of_edit`) now goes when the mode ends,
and a copy's outcome keeps its time.

**Tests.**
- The entity on every arm: each role, several rounds and none, the same text, a trailing
  newline counted as the same, empty with and without a picture, gone, the signature,
  the mark on disk.
- The orchestrator's conditions and notes, the summary and `Ctrl+R` clauses, the busy
  refusal returning the text, and the full-text index holding the new text, not the old.
- The screen: the six swap properties, the list and the numbers, read-only, each
  condition of `↑`, the title, the part and the bare tag, the accent border. Every
  `Ctrl+letter` is classified as held or working. A turn keeps the mode, an activation
  ends it, the restored message lands in the draft.
- The runtime's paste: a picture refused, text pasted, the draft untouched.
- The feed's mark and its width order; the bar's `Esc` and its hidden hints.

**5269 green, 328 ignored.**

**Live GO** — `an_edited_message_is_what_the_model_reads_e2e_live`, Gemini API key:
- `gemma-4-31b-it` (16 s) and `gemini-3.8-flash` (12 s) both answered the control with
  `HERON-17`, the edited message's code with `ZANZIBAR-42` (the old one absent), and
  the edited reply's colour with *vermilion*.
- On Gemini 3.8 Flash the reply carried a thought signature, which the edit cleared;
  the next turn was accepted.

**The pty run** (`mindfork demo`, 120×40 and 60×9):
- `↑` opened #3 with the accent border and *cancel edit* on the bar.
- Six `Ctrl+Z` stayed on the message's text.
- `Ctrl+N` answered on the bar and kept the mode.
- A two-line edit was kept and the header read `YOU  edited`. `Ctrl+Z` after it brought
  the demo's draft back.
- `/edit 2` opened the reply and `Esc` gave the empty box back.
- At 60×9 the tag read `editing #3`.

**The owner's look** in Windows Terminal (2026-12-15): `↑` in an empty box, a
multi-line edit, `Ctrl+Z` in the mode and after it, `Ctrl+N` held, `Esc` over an
unfinished draft — everything works.

### Post-M9: completing a command while it is typed — stage 1 (done)
**What.** `/` in the message box opens a list of commands on the feed's last rows, and the
rest of the highlighted one stands muted after the cursor. `Enter` completes a line that is
not whole and runs one that is; `Tab` completes and never runs; `Esc` closes the list, and
leaves the line a message. The subcommands are completed as the commands are. The values
(profiles, the chat's files) and disk paths are stages 2 and 3. Design, forks and what the
build changed: [docs/research/command-completion.md](../research/command-completion.md).

**`Enter` was decided twice.** The owner first chose that it run the highlighted command at
once, then, with the design written, that it complete first. What the first needed is why:
33 beginnings fit more than one command, and in the help tab's order `/re` would have run
`/reindex` and `/co` `/compact`. Making that safe took an order of its own and a list of
places where no row may be highlighted; with two presses both went, and the rule is one
sentence.

**Whole is the parsers' word.** `command_catalog::classify` asks the thirteen parsers what
a line is, and the completion adds one thing: a word of a closed set that the command, not
its parser, closes (`/tasks stop ref` parses). So a command typed whole runs on the press it
ran on before. A test types **every** command and subcommand, with and without a trailing
space, with the list open and with it closed by `Esc`, and compares the intent, the box and
the notes.

**One catalogue.** The commands were written down in four places, two of which had drifted
(`/project`, above). `features/command_catalog.rs` has a row for each, reads the registry
rather than repeating it, and is what the help's *Commands* tab and the list are drawn
from; `input_is_command` and the transcript's refusals ask it too. The parsers stay as they
are, and the tests hold the rows to them: each runs, or waits for an argument, as it says,
and each word of a usage line has a row. The tab's 74 rows were compared before and after:
the same, in the same order. What no test sees is a subcommand added to a parser and left
out of its usage line as well; `/story list` is one, accepted and named nowhere.

**Asked for, not kept.** The offer is computed where it is needed. A stored one would have to
be dropped at every place that changes the box or puts something in front of it, and the
cost is a string comparison over a hundred rows, only while the box starts with `/`.

**Two presses in one batch.** `Enter`, `Enter` is now how a command is finished and run, and
two keys read in one batch are a paste to `chunk_batch`: two line breaks in the box. While
a command is in the box a run of `Enter` is one `Enter`, since the second would act on a line
no frame has shown. A `Tab` after letters is the key too, where it typed four spaces.

**Found by running the binary** (`mindfork demo` in the console probe's hidden console,
100×30 and 60×9): the box's title said *Enter send* one row under the list's *Enter
complete*, so the title now gives way to the list; and one label stood out of its column.
Both were invisible to tests that asserted on what each part says.

**Tests** (+43): the rule as a table, and over every beginning of every word; the tiers, the
Russian layout, a word in another grammatical form; the keys, the mouse, the colours, the
whole frame in both languages, a window too short for the list, the monochrome mode; the
commands refused during a reply against the code that refuses them; the batch through the
runtime. Ten mutations, each caught. **5349 green, 336 ignored.**

**No live run**: the engine, the memory and the tools are not touched. The owner's look in
a real Windows console, on a chat of their own: works, and a wide glyph under the list (the
`⚒` of a tool's row) is whole again when the list uncovers it.

### Post-M9: completing a command while it is typed — stage 2, what it names (done)
**What.** The list goes on from the command to the thing it names: the chat's files for
`/file view|save|open|remove`, its stories, the knowledge base's sources, the profiles and
the personas, the pictures waiting to be sent, the messages for `/fork` and `/edit`, the
branches, the sub-agents at work; a kind of `/tasks stop` that is not running is muted.
`Enter` does with a name what it does with a command (fork F3): writes it out, and runs the
line on the next press. Design and what the build changed:
[docs/research/command-completion.md](../research/command-completion.md) §3.11, §8.

**The list must not promise what the command refuses.** So a value is checked against the
command's own resolver when it is built: its name is written where that name reaches it
alone, its `#N` otherwise. Two files called `notes.md` are written `#1` and `#2`; a name
with two spaces in a row has no other way, since the parsers join words with one; and
`2 parts.md` goes into `/file save` in quotes, where bare it is file 2 and a path. The
design had every name with a space in quotes there, and `split_save` does not need it.

**A beginning that is also a whole thing.** `/rag remove d:\docs` names a folder and is the
beginning of every file in it. Completed to the first file, the folder could not be named;
run without a word, a beginning would remove a folder. The folders with two sources or more
are rows themselves, after the sources, so the folder typed to its end stands alone in the
list with the count of what goes with it.

**Asked for early, kept briefly.** The files, the stories and the sources are the
orchestrator's. It is asked when the family's word is typed (`/file`), not at the argument,
so the answer is there by the time it is drawn, and again when a file, a chapter or a source
comes or goes. One answer holds the values of every command of the family, is built on the
blocking pool, names its chat, and goes when the box holds something else.

**Measured, and two things changed for it** (a debug build, 120×40). In a chat of 2000
messages `/fork ` cost 13 ms an offer, and a frame asks for four: 69 ms a frame against 16
without the list. 5000 sources cost 108 ms, most of it rows nobody sees. Now a frame is drawn
from one offer, and the rows that cannot be in view are left blank: 25 ms each.

**Changed for who used it**: `/new wri` and the three other commands that took a part of a
name at once complete it first. The tests of that rule in the commands close the list
before `Enter`; the rule itself stays, for a line typed with the list closed.

**Tests** (+28): what is written against the resolvers, over the names that break it; the
rule as a table and over every beginning of a name; asking once, again and about another
chat; the answers of the orchestrator; a long list at both ends and after a jump between
them. Seventeen mutations: fifteen caught at first, and a check added for each of the other
two (a path after a name that a longer one begins with; a late answer about another chat).
**5377 green, 336 ignored.**

**By running the binary** (`mindfork demo` in the console probe's hidden console, 110×32
and 60×9, three real files attached): the list, the two presses, a name in quotes, a
number's row, the messages, an empty knowledge base. **No live run**: the engine, the
memory and the tools are not touched. The owner's look, in a run of their own: works as it
should.

### Post-M9: completing a command while it is typed — stage 3, paths on the disk (done)
**What.** The list goes down the disk: after `/file attach`, `/image attach`, `/rag add` and
`/project attach`, and for the place `/file save`, `/story save` and `/export` write to, it
shows one folder at a time with what the command can take from it. Taking a folder enters it.
The rule of `Enter` is the same: a path that is there runs, the beginning of one is
completed. Design and what the build changed:
[docs/research/command-completion.md](../research/command-completion.md) §3.12, §9.

**The list must not promise what the command refuses**, again. Each name of a folder is put
through the command's own parser, and that found a defect of the parsers: they joined the
words of a path with one space, so a file with two in a row could not be attached by any
command. They keep the line's spacing now (`slash::path`). `~` was the other promise: a list
that opens the home folder over commands that look for a folder called `~` would lie, so the
commands read it (`paths::typed_path`).

**A server is not asked while a line is typed.** On Windows `\\host\share` is opened by
signing in to `host`, so a list that looks into any path as it is typed would send the
person's credentials to whatever address they paste. A path that starts with two separators
is left to the person, and the command asks the server when it is run.

**The flicker that was designed out.** A folder is known only when the path enters it, and
its answer came a tick later: the list closed for 50 ms at every step and the feed showed
through. The frame now waits for the folder up to 30 ms, with the keyboard read meanwhile; a
drive that is slower gets a row that says it is being read.

**Rejected**: reading the folders ahead of the highlight (a read for every `↓`); watching the
folder for changes (it is read anew when the path enters it); the drives and the home folder
in the list at once (they are no part of the folder, and their letter finds them).

**Measured** (a debug build, 120×40): 10 000 entries, the most that are read, take 120 ms to
read and 22 ms a frame; 1000 take 5 ms a frame.

**Tests** (+30): what is listed for each command and that its parser is given that path; the
rule of `Enter` as a table; a name in another case, which is whole on two systems and
completed on the third; a folder that is missing, empty, or still being read; asking once,
for one folder; the frame that waits and for how long. Thirty-three mutations: four survived
at first (a drive's letter taken for a whole path, the cursor back in the name, the closing
quote, a folder read for a refused command), and each has a check now. **5407 green, 336
ignored.**

**Found by reading the code again, not by a test**: `/rag add docs/ -r` beside a file called
`check-results.md` was completed to that file, since `-r` is a part of its name. The flag
ends the path now.

**By running the binary** (`mindfork demo` in the console probe's hidden console, 110×32 and
60×12, on real folders): down into a folder and a file attached; pictures alone for an
image; the home folder; a drive by its letter; a missing folder; a server left alone; a file
with two spaces attached. The screen read every few milliseconds over two steps down a path:
the list stands through both. **No live run**: the engine, the memory and the tools are not
touched. On Linux and macOS it has not been run by hand: the tests for their names, links
and letter case are CI's. The owner's look, in a run of their own: works.

### Post-M9: a completion test that failed on the name of its temporary folder (done)

- **The symptom**: `the_folder_a_save_writes_into_is_completed` (`screens/chat/completion_paths_tests.rs`)
  red on Windows on 2026-12-23, in #1065, which changes no Rust, and green when the job was
  run again. Branch `fix/completion-test-temp-name`.
- **The cause is in the test.** It built the line it expected with `line.replace("dr", "drafts/")`,
  and the line holds the path of a temporary folder: that day `.tmpFdrlNf`. The app had
  completed the path correctly; the expected line had `drafts/` inside the folder's name as
  well. `tempfile` draws six characters out of 62, so `dr` comes up in about one run in 770,
  on any system.
- **The fix is the form the table above it in the file already has**: a row holds the whole
  expected line with `{}` for the folder, and the folder is put in last. Both of the test's
  tables, `/file save` and `/story save`: the second had the same replacement and had not
  been reached.
- **Measured**: with `TMPDIR` in a folder named `dr-tmp` the old test fails every time and
  the new one passes. The rest of the suite passes with `dr` in the temporary path too. The
  folder has to be a short one: `a_socket_answers_only_while_something_listens` and
  `a_link_is_what_it_leads_to` bind a Unix socket in theirs, whose path is limited to 108
  bytes, and under a `TMPDIR` of 114 both fail for that alone. A search of the test
  functions that use a temporary folder, for a replacement, a split or an absence check on a
  literal of up to four characters, found no other that reads the folder's name.
- 5440 unit tests green, 331 `#[ignore]` on Linux — none added. Test code only: no CHANGELOG
  entry (AGENTS.md §4) and no live run (AGENTS.md §3). Lessons §2.
