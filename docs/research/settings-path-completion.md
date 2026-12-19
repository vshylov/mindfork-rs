# Research: completing a path on the settings screen

**Status:** research (2026-12-19), written before any code, as AGENTS.md §1 asks. The
request is the owner's: *research whether the file paths on the settings screen can be
completed, by the pattern of the commands' completion*
([command-completion.md](command-completion.md), whose stage 3 completes the paths after
`/file attach` and the rest). **The forks of §4 decided by the owner the same day**: F1 (a),
the list under the strip and over it where the height is short; **F2 (b)**, `Esc` closes the
list first, as in the chat; F3, F4, F5 and F6 (a), as recommended. §3 is written to them.
**Built** the same day in two stages (`refactor/disk-paths-asker`,
`feat/settings-path-completion`); §7 records where the build left the design. **The owner's
look** in Windows Terminal, the same day: works well.

## 1. Summary

- **It can be done, and most of it is built already.** Stage 3 of the commands' completion
  reads one folder at a time off the interface's thread, hides what is hidden, leaves the
  network alone, knows the case rules of three systems, matches in tiers, draws the list
  and the muted rest of the name. What ties it to the chat is narrow: the reader and the
  matcher take a *command* — a catalogue row — where a settings field has none, and the
  answer to a folder read is routed to the chat screen alone (§2.3).
- **Fourteen fields hold one path** (§2.1): the three `llama-server` binaries, the seven
  GGUF files, the Python interpreter, the file tools' folder, the MCP server's command and
  the MCP import. Four more hold a command line with paths inside it; they are left out
  (F6).
- **The list stands under the editor's strip**, the way the field search stands its
  results under its query line on this screen, and over it where the height is short
  (F1). The keys are the chat's: `↑`/`↓`, `Tab`, `→`, `Enter` that completes a path that is
  not whole and saves one that is, and `Esc` that closes the list before the editor (F2).
- **Two things differ from the commands, and both because a setting is kept.** A command
  runs once, from the folder the application was started in; a setting is read at every
  start, from whatever folder that start was made in, and none of the fourteen reads `~`.
  So the list writes no relative path (an empty field offers *places*, F4), and a `~` is
  written out when the field is saved (F3).
- **Nothing stored changes shape**: no schema step, no setting. The engine, the memory and
  the tools are untouched unless F3 (b) is chosen, so no live run is required.
- **Cost**: two pull requests — the reader and the matcher freed of the command row (a
  refactor, no change in behaviour), then the list on the settings screen. About the size
  of the commands' stage 3.

## 2. What the code does today

### 2.1 The fields that hold a path

| Fields (`FieldId`) | Setting | Names | Read as |
|---|---|---|---|
| `XBinary`, `IxBinary`, `EBinary` | `*.managed.binary` | `llama-server` | empty — the newest `mindfork llama setup` install; a bare name — beside the application, else the system's `PATH`; a path — as given (`resolve_binary`, `features/llama_setup`) |
| `XModel`, `IxModel`, `EModel` | `*.managed.model_path` | a GGUF; a split model by its first part | as given; refused before the launch when it is not a file (`preflight_model`, `shared/api/managed.rs`) |
| `XMmproj`, `IxMmproj` | `*.managed.mmproj` | the projector GGUF, *the second half of the same download* (the field's own comment) | as given; refused when not a file |
| `XDraftModel`, `IxDraftModel` | `*.managed.draft_model` | the draft or MTP GGUF | as given; refused when not a file |
| `TPythonPath` | `tools.python_path` | an interpreter | empty — `python` from `PATH`; a bare name — from `PATH` |
| `TFsRoot` | `tools.fs_root` | a folder | as given, then made canonical: it has to exist (`features/tools/fs.rs`) |
| `McpCommand` | `mcp.servers[i].command` | a server's program | a bare name as a shell finds it, `PATHEXT` on Windows (`resolve_command`, `shared/mcp.rs`); `npx` and `uvx` are the usual values |
| `McpImport` | none: the editor opens empty, and `Enter` imports | another client's JSON config | read by the orchestrator (`handle_import_mcp_servers`) |

Two properties hold for all fourteen, and the design rests on them:

- **None reads `~`.** `~/models/x.gguf` is handed to `Path::new` and to `llama-server` as
  it stands; the launch is refused with *model not found*. The commands learned `~` in
  stage 3 (`shared::paths::typed_path`); the settings did not.
- **A relative path is read from the folder the application was started in, at every
  start.** No launch sets a working folder (`managed.rs` and the supervisor never call
  `current_dir`), so `models/x.gguf` saved today is a different file — or none — when the
  application is next started from another folder.

And every one of the fourteen names a thing that exists, except a bare program name, which
is found by the system.

Four more fields hold a command line with paths inside it: `McpArgs` (`"D:/my work"` in its
own description) and the three `extra_args` (`--lora`, `--chat-template-file`). They have
parsers of their own (`parse_args`, `llama_args::check`).

### 2.2 The editor

`Enter` on a text field opens a single-line strip in the middle of the screen
(`render_editor_popup`, `screens/settings/render.rs`: 60 % of the width, at least 30
columns, three rows). In it (`handle_editor_key`, `apply.rs`):

| Key | Today |
|---|---|
| `Enter` | validates and saves; an error keeps the strip open with the reason in its title |
| `Esc` | closes it, nothing saved |
| `Tab` | nothing (the box ignores it) |
| `↑` / `↓` | nothing: one row of text |
| `→` at the text's end | nothing |
| `Ctrl+Z` / `Ctrl+Y` | the box's own undo; outside the strip — the screen's undo of a saved value |

A saved value is one undo step (`pre_edit_snapshot`, `record_edit`): a key that saves
nothing records nothing, so a completion cannot leave a step behind.

**The precedent on this screen** is the field search (`/`, `render_search`): a query line
with its results under it, in one frame.

### 2.3 What the commands' completion has, and what of it is a command's

| Piece | Where | Bound to a command |
|---|---|---|
| Splitting a path at its last separator; no server (`\\host`) and no `d:notes` read on Windows | `command_paths::split` | no |
| Reading a folder: links followed, pipes skipped, hidden entries apart, folders first, 10 000 entries at most, `..`, `~` and the drives as ways out | `command_paths::read` | **yes**: takes `&'static Row`, for what is listed (`PathUse::of(row)`) and to ask the command's parser whether it is given each path (`Place::is_given`) |
| A name in another case, by system | `command_paths::is_named` | no |
| The tiers of a match, the order, whole or not | `command_completion::{path, inside, fitting}` | **yes**: private, and `Offer::{Rows, Nothing, Argument}` name a row |
| The question and the answer | `AppCommand::ReadFolder`, `AppEvent::FolderRead`, `handle_read_folder` | **yes**: they carry the row, and the answer goes to the chat screen (`dispatch.rs`) |
| The frame held up to 30 ms for the answer | `frame_waits_for_folder` (`app/runtime`) | **yes**: asks the chat screen |
| The list | `widgets::command_list` | no: generic rows, drawn on the last rows of a given area |
| The muted rest of the name | `RenderOpts::rest` (`widgets::input_box`) | no |
| The highlight, the keys, the mouse | `screens/chat/completion.rs` | the chat's own; the settings get theirs |

## 3. Design

### 3.1 What is drawn

```
┌ Settings ──────────────────────────────────────────────────────────────┐
│ Model/server   │ Assistant · Impersonation · Embeddings                │
│                │                                                       │
│   ╭ edit · Enter ok · Esc cancel ───────────────────────────────────╮  │
│   │ ~/work/GGUF/goo▌gle_gemma-4-E2B-it-Q8_0.gguf                    │  │
│   ╰─────────────────────────────────────────────────────────────────╯  │
│   ╭ ~/work/GGUF/ ───────────────────────────────────────────────────╮  │
│   │▌ google_gemma-4-E2B-it-Q8_0.gguf                         4.6 GB │  │
│   ╰ ↑↓ choose · Enter complete · Esc close ─────────────────────────╯  │
│                │                                                       │
└────────────────────────────────────────────────────────────────────────┘
```

**The list is as wide as the strip and stands under it** (F1), up to eight rows, scrolled
by `ListScroll`. Its title is the folder being listed, cut in its middle where it is long;
its legend says what `Enter` does now — *complete* or *save* — as the chat's says
*complete* or *run*. The muted rest of the highlighted name stands after the cursor, under
the chat's conditions: the cursor at the text's end, nothing selected, a match from the
beginning, and not in the monochrome mode.

**A row** is a name, a folder's with its separator, and beside a file its size. Two kinds
of GGUF row say more:

- **a split model is one row**, its first part, with the count and the size of all the parts
  (`shared::gguf::parse_shard`): llama.cpp refuses any other part, so the others are not
  listed — *what the command would refuse is not offered* (command-completion.md §3.11);
- **a projector is marked** — a name with `mmproj` in it, llama.cpp's convention — in the
  seven GGUF fields alike. It is marked and not hidden or moved: a name is a convention,
  not a rule.

**The size needs a unit it does not have.** `format_bytes` (`entities/attachment.rs`) stops
at megabytes, so the model of the sketch, 4 967 497 184 bytes, would read *4737.3 MB*. It
gets gigabytes, which the chat's list of a big file gains as well.

### 3.2 What is listed, per field

| Fields | Listed | Whole |
|---|---|---|
| the seven GGUF | folders, `*.gguf` | a file |
| the three binaries, the interpreter, the MCP command | folders, programs: on Windows by `PATHEXT`; elsewhere by the executable bit, less the shared libraries (`.so`, `.so.N`, `.dylib`) | a file |
| the MCP import | folders, `*.json` | a file |
| the file tools' folder | folders | a folder, at every step |

**The shared libraries are measured, not guessed**: llama.cpp's own `build/bin` on the
development machine holds 73 entries, every one with the executable bit, and 26 of them are
shared libraries (`libggml-base.so.1` and the like).

**A file the list does not know is still whole when typed to its end**, as a picture
without an extension is to `/image attach`: a model saved without `.gguf`, an interpreter
of another name. The reader keeps such names apart (`Folder::unlisted`).

**The folder field is whole at each step**, as `/project attach` is: nothing is highlighted
by itself, `Enter` saves, `↓` or `Tab` go deeper.

### 3.3 Where it starts

The chat starts a path in the folder the application was started in, because that is where
the command reads it from. A setting is read from wherever the *next* start is made, so
the list never writes a relative path, and an **empty field offers places** (F4):

| Place | For |
|---|---|
| the folder of the neighbouring setting, as it is stored | the projector and the draft: the model's folder; the other slots' model and binary: the assistant's |
| another client's config folder that exists: `%APPDATA%\Claude`, `~/.config/Claude`, `~/Library/Application Support/Claude` | the MCP import (the folders its description names) |
| the home folder, `~/` | every field |
| the drives (Windows), `/` (elsewhere) | every field |

Taking a place writes it with its separator and lists what is in it, as taking a folder
does. **An empty field is whole**: empty is a value (*the default*, *the newest install*,
*`python` from `PATH`*), so nothing is highlighted, `Enter` saves it empty as today, and
`↓` chooses a place.

**A name that is not a path gets no list**: no separator, and no `~`, `.` or drive at its
start. In a program field it is the system's to find — `npx`, `python3`, `llama-server`
beside the application (F5). In the others it is a relative path, which is the person's to
type and is saved as typed, as today.

The editor opens with the stored value, so a field that has one opens in its folder: the
list shows the file as whole, deleting back to a separator lists that folder, and `Ctrl+K`
empties the strip and brings the places back.

### 3.4 The keys

| Key | With the list open |
|---|---|
| `↓` / `↑` | move the highlight; into a list with nothing highlighted from the end nearer the strip |
| `Tab`, `→` at the text's end | complete by the highlighted row, or by the first when none is; never save |
| `Enter` | completes a path that is not whole, saves one that is: §3.5 |
| `Esc` | closes the list; the next one closes the editor (F2) |
| a click on a row | highlights it; a double click is `Enter` (spec §11.3) |
| the wheel over the list | scrolls it |

**Closed with `Esc`, the list stays closed** for as long as the editor is open, and `Enter`
saves the line as it stands: that is the way to save a beginning as typed, as in the chat.
`Tab` opens it again. Where the list is not drawn — a bare program name, a window with no
room for it — `Esc` closes the editor at once, as the chat's `Esc` goes to the chat when the
list is not seen.

### 3.5 What `Enter` does

The chat's rule, unchanged: **`Enter` saves a path that is whole and completes one that is
not; one press never does both.**

| In the strip | Highlighted | `Enter` |
|---|---|---|
| *(empty)* | none: whole | saves it empty — the default, as today |
| `~/work/GGUF/goo` | `google_gemma-4-E2B-it-Q8_0.gguf` | writes the name; the next one saves |
| `~/work/GGUF/google_gemma-4-E2B-it-Q8_0.gguf` | none: whole | saves |
| `~/wo` | `work/` | writes `~/work/` and lists it |
| `~/work/` in a GGUF field | its first row | writes that row: a folder is the way to a file |
| `~/work/` in the file tools' folder | none: whole | saves |
| `python3` | no list | saves, as today |
| `~/work/GGUF/nope.gguf` | one muted row: §3.6 | saves as typed |
| `~/work/GGUF/goo`, then `Esc` | the list closed | saves `~/work/GGUF/goo` as typed |

**`Enter` pressed by habit walks down the first rows**: `~/wo`, `Enter`, `Enter`, `Enter`
ends on a file, in view, and saves only on the next press. The chat accepted the same for
`/file attach`; here the step is also undone by `Ctrl+Z`.

**A path is saved as it is written**, with a separator at the end where it was taken as a
folder; `tools.fs_root` reads `~/sandbox/` and `~/sandbox` alike.

### 3.6 A name nothing is called

In the chat a name no row fits closes the list: what follows a command may be anything. In
these fields it may not — every one of them names a thing that exists (§2.1) — so where the
folder is read and the name fits nothing in it, one muted row says so: *nothing here is
called so; `Enter` saves it as typed*. That is the answer to a typo before the engine is
restarted with it, where today the answer is a failed launch in the status bar
(docs/lessons.md §3: a setting's typo found far from the setting). It warns and does not
refuse: the drive may be out, the file may come later.

A folder that is not there, cannot be read, or has nothing for the field gets the chat's
muted rows (`ui.complete.no_folder`, …), with the wording of the last fitted to a field.

### 3.7 `~`

A `~` in the strip — written by the list or typed — is **written out when the field is
saved** (F3): `~/work/GGUF/x.gguf` is stored as `/home/<name>/work/GGUF/x.gguf`, which every
reader of the setting understands. The field shows the stored value afterwards, so what is
kept is in view. `~name`, another person's, stays a name, as in `typed_path`. The quotes a
path was pasted in go too — the opening one even when it is not closed (§7).

### 3.8 Reading the folder

As in the chat (command-completion.md §3.12), and by the same code: `AppCommand::ReadFolder`
→ the blocking pool → `AppEvent::FolderRead`; the frame waits for the answer up to 30 ms,
then the list says it is reading; an answer about a folder that is no longer typed — or
for a settings screen that has been closed — is dropped. What changes is **who asked**: the
question names a command's row or a settings field's kind (§3.11), and the answer goes back
to the chat screen or to the settings screen by it.

A server (`\\host\share`) is not read while a path is typed, here as there: asking one for
a folder signs the person in to it, and pasting a line into a field must not.

### 3.9 Small windows

The list needs five rows: its border and three names. It stands under the strip where there
are five, over it where there are not, and is left out — the rest of the name alone —
where neither side has them. On a 24-row window there are ten rows under the strip; on the
smallest the screen is drawn at (46×12, `min_size`) there are about four on each side,
the frame's border counted, so there the rest of the name is all. The list is drawn into what there is and never raises the
*window too small* notice (docs/lessons.md §5, *a state that a key can put the user into*).
Below forty columns the sizes go and the names stay.

### 3.10 Two keys in one batch

On Windows two text keys read in one batch are taken for a paste (`chunk_batch`); a `Tab`
among them would reach the field as text, and two `Enter`s would save what no frame has
shown. The chat reads such a batch as keys while its list is open (`keys_of_batch`,
command-completion.md §3.10); the settings screen gets the same reading under the same
conditions, through `ActiveScreen`, where today only the chat is asked.

### 3.11 The code

By the layers of architecture.md §3:

- **`features/command_paths.rs`** — the reader takes **who asks** instead of a row:
  `PathFor::Command(&'static Row)` or `PathFor::Field(FieldPath)`, where `FieldPath` is the
  kind of §3.2 (`Gguf`, `Program`, `Json`, `Folder`) — a type of `features`, since `FieldId`
  belongs to the screen. A field is given every path that has no control character and no
  space at either end (`apply_text` trims). The split-model and projector rows of §3.1 are
  the `Gguf` kind's.
- **`features/command_completion.rs`** — what of a folder fits what is typed becomes a
  function of the path alone, with no row and no line around it; the command's offer wraps
  it as it does today.
- **`widgets/command_list.rs`** — drawn at the top of an area as well as at its bottom.
- **`app`** — the question and the answer carry `PathFor`; `dispatch.rs` gives the answer to
  the screen that asked; the runtime asks the open settings screen for its folder and holds
  its frame, as it does the chat's.
- **`screens/settings/paths.rs`**, new — the highlight, the keys, the mouse, the places of
  §3.3, the `~` of §3.7, drawing. The settings help (`HELP_SECTION`) gets the keys of §3.4.

## 4. Forks

**F1 — where the list stands.** **Decided by the owner (2026-12-19): (a)** — under the
strip, and over it where the height under it is short.

- **(a) Under the strip, in a frame of its own; over it where the room is short** —
  *recommended.* The first row is next to the text, as in a drop-down, and the field
  search lays out its results the same way on this screen.
- (b) Over the strip, as in the chat. The widget as it is; but the strip is in the middle
  of the screen, not at its bottom, and the nearest row would be the last.
- (c) A larger popup holding the field and the list, the background dimmed — the field
  search's own look. One frame instead of two, and a second look for one thing beside the
  chat's.

**F2 — `Esc` with the list open.** **Decided by the owner (2026-12-19): (b).**

- (a) Closes the editor, as today — *recommended.* The list is the editor's part, not a
  layer over it; one press cancels, as on every text field of the screen. A beginning is
  saved as typed by `↑` from the first row (§3.4).
- **(b) Closes the list; the next one closes the editor, as in the chat.** Every path field
  opens with its list, so every cancel there would take two presses.

**F3 — `~`.** **Decided by the owner (2026-12-19): (a).**

- **(a) Written out when the field is saved** — *recommended.* The screen's own business:
  nothing that reads the settings changes, and a `~` typed by hand works too.
- (b) Every reader learns `~` (`typed_path` in the managed launch and its preflight,
  `resolve_binary`, the file tools, the interpreter, the MCP command and import — seven
  places). `settings.json` would carry `~/…` from one machine to another; the engine is
  touched, so a live run.
- (c) The list does not offer `~`: the home folder is a place written by its whole path.
  A `~` typed by hand fails at the launch, as today.

**F4 — an empty field.** **Decided by the owner (2026-12-19): (a).**

- **(a) The places of §3.3** — *recommended.* The projector is found next to the model in
  one step, and no relative path is written.
- (b) The folder the application was started in, as after a command. One rule for both
  screens; and the name written is relative, found only when the application is started
  from that folder again.
- (c) The home folder's content at once. One step fewer for most; the projector's folder is
  as far away as any.

**F5 — a bare name in a program field** (`np`, `pyth`). **Decided by the owner (2026-12-19):
(a).**

- **(a) No list: the name is the system's to find**, as today — *recommended for this
  track.*
- (b) The programs on `PATH`, as a shell completes a command's word. The one that helps the
  MCP command (`npx`, `uvx`, `node`, `docker`); but it is a read of every folder of `PATH`
  merged — 1150 entries in `/usr/bin` alone on the development machine — and on Windows
  `PATHEXT` besides. A stage of its own if wanted.

**F6 — which fields.** **Decided by the owner (2026-12-19): (a).**

- **(a) The fourteen of one path** — *recommended.*
- (b) Also the paths inside the four command lines (`McpArgs`, the three `extra_args`): the
  word under the cursor completed as a shell does, asked of their own parsers whether a
  name with a space or a quote is given. A stage of its own, after (a).

## 5. What is not in it

- **A tree or a file manager.** One folder at a time, as in the chat; `Tab` by `Tab` is the
  way down.
- **The paths used before.** A history would be a stored thing, and the stored value is in
  the strip already.
- **Reading a GGUF's header** to tell a projector from a model (`general.architecture`):
  a read of every file in the folder, perhaps over the network, for what the name says
  nearly always.
- **Refusing a path that is not there.** §3.6 warns; a drive that is out today may be in
  tomorrow.
- **Watching a folder for changes.** It is read anew when the path enters it, as in the
  chat.
- **A relative path made absolute when saved.** It is the person's; the list only does not
  write one. That such a path is read from the launch folder is a property of the readers,
  worth a line in the manual, not this track's.
- **The other screens.** The notes and the self-model editors hold no paths.

## 6. Plan

Two stages, each with a branch and a pull request of its own.

1. **`refactor/disk-paths-asker`** — the reader, the matcher, the question and the answer
   freed of the command row (§3.11, the first three items, and `app`). No change in
   behaviour: the chat's tests pass unchanged, the listing tests of `command_paths` keep
   their expectations.
2. **`feat/settings-path-completion`** — §3.1–§3.10 on the settings screen, `~` written out
   when saved (F3), the help rows, two bundles.

**Tests**, beside the code:

- what each kind lists, a folder with one of everything (the `tree()` fixture of
  `command_paths`, plus a split model, a projector, a shared library, a `.json`);
- the table of §3.5, a case per row, and that `Enter` on a beginning records no undo step;
- the places of §3.3 for each field, with and without the neighbouring setting;
- `~` written out on save and kept by `~name`;
- a folder answer for a closed screen and for a folder no longer typed is dropped;
- two keys in one batch on the settings screen (§3.10);
- the whole frame at the small-window gate's sizes, both locales, the monochrome mode, the
  list under and over the strip.

**By eye.** A pty run of the built binary (`mindfork demo`, the settings opened, a real
folder of models), and the owner's look in Windows Terminal: the list covers the field pane
and the description panel, whose rows may hold wide glyphs (docs/lessons.md §5). **No live
run** with F3 (a): the engine, the memory and the tools are not touched.

**Documents**: spec §11.6 (the settings) and §11.7 (the keys), architecture §10, the
manual's settings chapter, the settings help rows, CHANGELOG, the journal entry
(`docs/journal/ui-screens.md`).

## 7. Where the build left the design

- **An empty field asks for a folder too**: the folder `""`, which `read` answers for a
  field with the places (§3.3), off the interface's thread like any other — the
  config folder of the import is asked whether it is there. The neighbouring setting's
  folder is the screen's to add, from its working copy of the config.
- **A list of one or two rows is drawn.** The smallest height a list is worth (§3.9) is
  for a list that is cut; one muted row needs three, and the first build refused it in
  every window.
- **The rest of a name had never been drawn in a single-line box**: the widget's
  single-line path, which every settings editor takes, did not read `rest`. Found by the
  first small-window test, fixed in the widget (`SingleLine`).
- **An opening quote is dropped on save even when nothing closes it.** The list completes
  past the quote and leaves it standing, so `"/m/gem`, `Enter`, `Enter` would have saved a
  quote; one a name ends with, that nothing opened, stays.
- **`Esc` closes the list when it is seen** — drawn, or the rest of a name after the
  cursor in a window with no room for the list — as the chat's `seen` does; §3.4's "where
  the list is not drawn" is the case with neither.
- **Sizes past a gigabyte in GB** (§3.1) for every list and the chat's files alike:
  `format_bytes` is one function.
