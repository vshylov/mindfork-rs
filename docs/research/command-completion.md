# Research: completing a command while it is typed

**Status:** design (2026-12-17), written before any code, as AGENTS.md §1 asks. The
request is the owner's: *how could the completion of a command be done beautifully in
the application*. **Fork F2 (§4) decided by the owner the same day, twice**: first that
`Enter` runs the highlighted command at once, then, on reading this document, that it
**completes the command first and runs it on the next press**. §3.4 is written to the
second decision; F2 keeps what was measured about the first. **F1, F3, F4 and F5 decided by
the owner the same day, as recommended.** **All three stages built** the same day
(`feat/command-completion`, `feat/command-completion-values`,
`feat/command-completion-paths`); §7, §8 and §9 record where the build left the design.

## 1. Summary

- **Typing `/` in the message box opens a list of commands above the box, and the rest of
  the highlighted one stands after the cursor in a muted colour.** Typing narrows the
  list. It is not a popup: the cursor stays in the box and every key but six does what it
  did.
- **After the command comes its argument, in the same list**: the subcommands of `/file`,
  then — in stage 2 — the values the app knows: the profiles for `/new`, the files for
  `/file view`, the running tasks for `/tasks stop`.
- **`Enter` completes a line that is not whole and runs one that is. One press never does
  both** (§3.4), so nothing runs that has not stood in the box, whole, in front of the
  person. A command typed whole runs on one press, as today.
- **`Tab` completes and never runs; `Esc` closes the list** and nothing else.
- **The commands get one catalogue.** They are written down in four places today, and the
  completion would be the fifth. The help tab and the list are both drawn from it (§3.8).
- Nothing stored changes shape: no schema step, no setting.

## 2. What the code does today

### 2.1 The commands

There are 43 commands under 45 spellings (`/regen`·`/retry`, `/exit`·`/quit`), in two
kinds:

- **31 in the registry** (`COMMANDS`, `features/ui_command.rs`): the spellings, the
  arity, a label and a description per row. The arity already names a closed set of
  subcommands where there is one (`Arity::Subcommand`);
- **12 with a parser of their own** (`/file`, `/image`, `/project`, `/story`, `/rag`,
  `/reindex`, `/compact`, `/tts`, `/export`, `/profile`, `/impersonation`, `/exit`). Their
  subcommands exist only as `if` chains inside the parsers.

What a command is, is written down in four places:

| Place | What it holds |
|---|---|
| `ChatScreen::COMMAND_PARSERS` (`screens/chat/input.rs`) | what `Enter` runs |
| `input_is_command` (same file) | what the box colours and the spellcheck skips |
| `HELP_COMMANDS` + the registry (`widgets/help_dialog.rs`) | the 74 rows of the help's *Commands* tab |
| `BLOCKED` in `try_read_only_refusal` | what a sub-agent transcript refuses |

The first two have drifted once already: `/project` ran and was not coloured
([docs/journal/ui-input.md](../journal/ui-input.md), *`/project` is highlighted while it
is typed*). That entry left the unification for a track of its own.

### 2.2 What `Enter` does with a line that starts with `/`

- A command that parses runs, and the box is cleared.
- A command with a wrong or a missing argument leaves a note with the usage.
- **Anything else goes to the model as a message.** `/setings` is sent, in silence. The
  only sign is the colour: the line is not yellow.

The last is right for `/etc/hosts is empty`, and a surprise for a typo.

### 2.3 The keys

| Key | In the chat today | With a command in the box |
|---|---|---|
| `Tab` | nothing (the box ignores it) | free |
| `↑`/`↓` | the cursor by visual rows; `↑` in an **empty** box edits the last message | one row of text, nothing to move over |
| `→` at the text's end | nothing | free |
| `Enter` | runs the command | see §3.4 |
| `Esc` | cancels the reply, or opens the chat list | see §3.3 |
| `PageUp`/`PageDown`, the wheel | scroll the feed | stay |

`Tab`, the arrows, `Enter` and `Esc` belong to the subset every host delivers (spec
§11.7), so the completion works in VS Code's terminal and in a browser tab.

### 2.4 What the descriptions look like

The help tab wraps a description; a list has one row for it. Measured on the two bundles,
74 rows each: half of the descriptions are longer than 50 characters, the longest is 227
(`en`) and 233 (`ru`). With a label column of 24 and the borders, fitted in:

| Window | Room | Whole, `en` / `ru` | Its first clause, `en` / `ru` |
|---|---|---|---|
| 80 | 50 | 38 / 37 | 67 / 69 |
| 100 | 70 | 54 / 54 | 72 / 72 |
| 120 | 90 | 60 / 61 | 74 / 74 |

The first clause is the text up to the first `;`, ` — `, `:` or ` (`.

## 3. Design

### 3.1 What is drawn

```
│  …the conversation…                                              │
│╭ Commands ──────────────────────────────────────────────────────╮│
││▌ /settings         settings screen (Ctrl+P)                    ││
││  /self [clear]     self-model: view and edit (F3)              ││
││  /search <text>    find messages across all chats              ││
│╰ ↑↓ choose · Enter complete · Esc close ────────────────────────╯│
╭──────────────────────────────────────────────────────────────────╮
│❯ /se▌ttings                                                      │
╰──────────────────────────────────────────────────────────────────╯
```

After `Enter`:

```
│╭ Commands ──────────────────────────────────────────────────────╮│
││  /settings         settings screen (Ctrl+P)                    ││
│╰ Enter run · Esc close ─────────────────────────────────────────╯│
╭──────────────────────────────────────────────────────────────────╮
│❯ /settings▌                                                      │
╰──────────────────────────────────────────────────────────────────╯
```

**The legend says what `Enter` will do now**: *complete* while the line is not whole, *run*
once it is. With two meanings on one key, that word is what tells them apart; a whole
command therefore keeps its row, which is also the last look at what is about to run.

**The list** stands on the box's upper edge, over the feed's last rows. The feed is not
resized, so it neither moves nor rewraps; nothing is dimmed, since the feed is still in
use. It has up to eight rows and scrolls (`ListScroll`, the one implementation the
`list_scroll_check` gate asks for). The label is the help tab's, the letters that matched
in the accent colour.

**The rest of the word** — the *ghost* — is what `Tab` would write, in the muted colour,
from the cursor to the end of the row at most. It is drawn when the cursor is at the
text's end, nothing is selected, and the match is a beginning. It is not text: it is not
in the draft, not copied, not counted in the box's height. The monochrome mode has no
colour to tell it from what was typed, so there it is not drawn.

**The colour of the line.** Yellow has one meaning today: *`Enter` will not send this*
(spec §11.5). It keeps it: while the list has rows `Enter` sends nothing, so the line is
yellow from the `/` on, and goes back to plain where nothing matches. The monochrome mode
says the same with its word in the title.

**A description that does not fit** — F4.

### 3.2 When it is open

The list is open while all of these hold:

- the box holds one logical line, its first character that is not a space is `/`, and the
  cursor is in the command's word or in an argument the catalogue can complete;
- the box is the draft's — not a message being edited (`/edit`), where `/` is text;
- no popup, no in-feed search, no impersonation preview is in front;
- the person has not closed it with `Esc`.

Closed with `Esc`, it stays closed until the box no longer starts with `/`, and `Enter`
does what it does today: that is how a message that happens to begin like a command — `/se`
itself — is sent. `Tab` opens the list again.

**Nothing matches.** A word of letters and hyphens that is no command's beginning gets one
muted row instead of a list: *there is no such command; `Enter` sends the line to the
model*. That answers the typo of §2.2. A word with another `/`, a dot or a digit in it is
a path or something else of the person's, and gets nothing.

### 3.3 The keys

| Key | What it does while the list is open |
|---|---|
| `↑` / `↓` | move the highlight |
| `Enter` | completes the line, or runs it when it is whole: §3.4 |
| `Tab` | completes by the highlighted row, or by the first when none is. Never runs anything |
| `→` at the text's end | the same as `Tab`, as in shells that show a ghost |
| `Esc` | closes the list. The next `Esc` is the chat's, as before |
| a click on a row | highlights it; a double click is `Enter` (the rule of every list, spec §11.3) |

The wheel over the list scrolls the list. Every other key goes where it went.

`Esc` during a reply closes the list first and cancels on the second press. That is what
every popup does now.

### 3.4 What `Enter` does

**`Enter` runs the line when it is whole and completes it when it is not. One press never
does both.**

*Completing* writes the highlighted row into the box: the word, and a space where an
argument follows — then the list of that argument opens.

**A line is whole** when a parser takes it without an error, and its argument is not a name
the list could still complete. A name typed to its end is whole even where a longer one
begins with it, and so is a number. Free text is always whole: what may stand there is
anything, so nothing in it is unfinished.

**What is highlighted.** In a line that is not whole, the first row, by itself. In a whole
one, nothing: there is nothing to complete. `↓` highlights a row in either, and then
`Enter` writes that row — moving to a row is choosing it.

| Line | Highlighted | `Enter` |
|---|---|---|
| `/se` | `/settings` | writes `/settings`; the next one opens the settings |
| `/copy` | none: whole | copies the conversation, as today |
| `/copy ` | none: whole | the same, not *first* |
| `/copy f` | `first` | writes `/copy first` (today: an error) |
| `/file` | `/file` | writes `/file ` and opens its subcommands (today: the usage) |
| `/file remove rep` | `report.pdf` | writes the name; the next one removes the file |
| `/file view 3` | none: `3` is a file's number, whole | shows the file, as today |
| `/system re` | none: free text | sets that text, as today; `reset` is taken with `Tab` or `↓` |
| `/` | the first row | writes it (today: sends `/` to the model) |

Three properties follow, and each is a test (§6):

- **a command typed whole takes the presses it takes today**, with or without a trailing
  space;
- **a beginning never runs anything**, whatever the order of the rows;
- **`Enter` pressed twice by habit is safe with an argument**: `/file rem`, `Enter`,
  `Enter` ends at `/file remove report.pdf`, the name in view and nothing removed.

**The price.** A line typed in part takes one press more than it might. And one line that
runs today takes a second press from stage 2 on: `/new wri`, where a beginning of a
profile's name is accepted already (`resolve_named`, `screens/chat/commands.rs`). F3 is
about that.

**Two presses read in one batch** are one `Enter`: §3.10.

### 3.5 What matches, and in what order

A word is looked for in tiers; a row stands in the first tier that takes it:

1. the whole word;
2. its beginning: `/se`;
3. a part of it, from two letters on: `/title` finds `/autotitle`;
4. its letters in order, from three letters on: `/setings` finds `/settings`;
5. the beginning of a word of the description, from three letters on: the Russian word for
   *settings* finds `/settings`. The command words are not localized (docs/roadmap.md), so
   this is the way to a command for someone who does not know its English name.

A command with two spellings is one row, and the spelling that matched is the one written:
`/ret` gives `/retry`, not `/regen`.

**The wrong layout.** A word typed in the Russian layout is also looked for by its keys
(`jcuken_key`, `shared/keys.rs`), in tiers 1 and 2. A line that is taken is written in
Latin letters. The `/` itself has to be there: the same key without `Shift` types a dot,
and a dot starts ordinary text.

**Within a tier the rows stand in the help tab's order**, which is also the order of a bare
`/`: one order to learn. It decides only which row is nearest, not what runs (§3.4). No
order is better by the count of letters: in the help tab's, the alphabetical one and the
shortest first alike, a command becomes the first row after 2.3 letters on average.

### 3.6 A command that cannot run now

The row stays, muted, with the reason in place of the description: *not in a sub-agent
transcript*, *not while a reply is being written*. Hiding it would read as *there is no
such command*. It is completed like any other, and answers with today's note when it is
run.

Both reasons are known to the screen. The first is `BLOCKED`, which moves into the
catalogue as a flag; the second is a flag too, held to the code by a test: every command
with it, run during a reply, answers with the note and no intent, and every command
without it does not. A refusal that depends on the argument (`/system` with a text) is left
to the note.

### 3.7 The arguments

**Stage 1 — words.** The subcommands, from the catalogue. Where a command takes free text
(`/rename`, `/find`), the list is one row that cannot be taken — its label and its
description — until the first letter of the text.

**Stage 2 — values the app has:**

| Command | The values | Where they are |
|---|---|---|
| `/new`, `/profile delete` | the profiles | on the screen (`profiles`) |
| `/impersonation use`, `delete` | the personas | on the screen (the settings snapshot) |
| `/image remove` | the staged images | on the screen (`staged_images`) |
| `/fork`, `/edit`, `/branch` | the messages, as the bare command lists them | on the screen (the feed, `branches`) |
| `/tasks stop`, `/subagents stop` | what is running | on the screen |
| `/file view`, `save`, `open`, `remove` | the attachments, the stored files, the images | **the orchestrator**: the screen has the attachments alone, and `#N` counts all three |
| `/story view`, `save` | the chat's stories | **the orchestrator** |
| `/rag remove` | the sources | **the orchestrator** |

How these are read, matched, written and kept fresh is §3.11.

**Stage 3 — paths on the disk**, for `/file attach`, `/image attach`, `/rag add`,
`/project attach` and the path of a `save`. A folder is read off the interface's thread —
a network drive that does not answer would otherwise stop the application — one folder at
a time, and `Tab` on a folder goes into it.

### 3.8 One catalogue

`features/command_catalog.rs` — a row per thing the help names:

```rust
pub struct Row {
    /// The words from the start: `["/file", "attach"]`.
    path: &'static [Word],       // a word with its other spellings
    /// What follows: nothing, a closed set, a known value, free text — and whether it
    /// may be left out.
    tail: Tail,
    label: &'static str,         // as in the help today
    description: &'static str,
    unavailable: Unavailable,    // §3.6: in a transcript, during a reply
}
```

- The registry's 31 rows are read **from** `COMMANDS`, not repeated. The rest are written
  here, and `HELP_COMMANDS` goes: the help tab draws the catalogue.
- Six families have no row of their own (`/file`, `/image`, `/project`, `/rag`,
  `/profile`, `/impersonation`) and need one for the list of words: six descriptions in
  two bundles. The help tab does not show these.
- **The parsers stay.** Twelve rewritten parsers are a refactor of their own (AGENTS.md
  §2), and the list does not need it. What binds them to the catalogue is a test: every
  row, with its argument filled in, is claimed by a parser without an error and never goes
  out as a message.
- What the test cannot see is a subcommand added to a parser and to nothing else. The
  usage strings name the subcommands, so a second test reads the words out of them and
  looks for each in the catalogue.

Three more pieces, by the layers of architecture.md §3: the matching and the order are
pure (`features/command_completion.rs`), the list is a widget (`widgets/`), and the chat
screen holds the state and the keys (`screens/chat/completion.rs`).

### 3.9 Small windows

The list needs five rows: its border and three commands. A feed with fewer than six
rows — a window of seven or less — gets the ghost alone. The list is not a popup for
`min_size`: it takes what there is and never puts the *window too small* notice up, or
typing `/` could replace the chat with it (docs/lessons.md §5, *a state that a key can put
the user into*). Below forty columns the descriptions go and the labels stay.

### 3.10 Two keys in one batch

On Windows a paste arrives as key presses, so two text keys read in one batch are taken
for a paste (`chunk_batch`, `app/runtime/input.rs`): a `Tab` among them is four spaces to
the box, an `Enter` a line break. A person is slower than a frame, but packets bunched up
on an SSH link are not. Two cases matter here:

- `/se` and `Tab` would become `/se` and four spaces;
- **`Enter`, `Enter` — now the ordinary way to finish a command and run it — would become
  two line breaks in the box.**

`chunk_batch` stays as it is: a batch of a real paste may end on an indent, and it cannot
tell. The chat can, because it knows the list is open. With the list open:

- a text without a line break whose only tab is its last character is that text, then the
  key;
- a run of nothing but `Enter` is **one** `Enter`. The second would act on a line no frame
  has shown yet, and seeing it is what the second press is for. The *window too small*
  notice keeps the same rule for `Esc` (`route_batch`, same file).

A paste the terminal reports as one (`Event::Paste`, on unix) is never read as keys.

An `Enter` glued to a letter still puts a line break into the box, as today. It is not part
of this track.

### 3.11 The values (stage 2)

Written before stage 2's code, 2026-12-17. F3 (a) decides what `Enter` does with a name;
this is the rest.

**The argument is everything after the command's words**, not its last word: a file is
called *annual report.pdf*. The list is titled with the command's own syntax
(`/file save <name|#N> [path]`), which is what a person looks for at that point.

**What is written reaches that thing alone.** A value is written by its name where the
command, given that name, finds this one and no other, and by its `#N` where it does not:
two files called `notes.md`, a name with two spaces in a row (the parsers join words with
one). The question is put to the command's own resolver (`chat_inputs::resolve`,
`split_save`) when the values are built, so the list cannot promise what the command
refuses. Names with spaces need **no quotes** in `/file save`: it takes the longest run of
words that names something. One kind does, a name that starts with a number
(`2 parts.md` reads as file 2 and a path), and gets them.

**Whole** is a name or a number typed to its end. `3` is a file's number, so it is whole,
and the list keeps the row of file 3: the last look at what is about to be removed.

**Found by** the tiers of §3.5 over the name, and by the words of what the thing says:
`/fork sourdough` finds the message that mentions it and writes its number. Letters left out
are allowed only a little (a run of letters a third longer than the typed ones), since in a
long name any few letters stand in order somewhere.

**What the command would refuse is not offered.** `/file remove` takes no picture out of
its message, `/file view` shows no archive, `/file open` opens no address. A number of
such a file typed by hand is answered by the command, as today. Two closed sets stay
whole and mute what cannot be stopped now, as §3.6 has it: the kinds of `/tasks stop`.

**Where the command cannot choose by itself**, its bare form is not whole: `/story view `
in a chat with two stories answers today with *which one*, and the list is that question
already asked. The same for `/subagents stop ` with two runs out.

**A path in the place of the name.** `/story save out.md` writes the chat's only story, so
beside a path names are offered by their beginnings alone, as words are beside free text.
Once a name is typed whole and something follows it, the list is gone: that is stage 3's.

**A folder of the knowledge base.** `/rag remove d:\docs` removes everything under it, and
that text is also the beginning of every file there. Were it completed to the first file,
the folder could not be named; were it whole without a word, a beginning would remove a
folder. So the folders that hold two sources or more are values themselves, after the
sources, with their count: typed to its end, the folder stands alone in the list and says
how much goes with it.

**Asked for when the family's word is typed** (`/file`, `/story`, `/rag`), not at the
argument: by the time the argument is reached the answer is there, and the list does not
open twice. `AppCommand::CommandValues`, answered by one event with the values of every
command of the family, built off the interface's thread; the stories and the sources are
read off the orchestrator's loop too. The answer names its chat. It is dropped when the box
no longer holds the family's word, and asked for again when a file, a chapter or a source
comes or goes. Until it is there the list says what it said in stage 1.

**Nothing to choose from** is one muted row that says so.

### 3.12 The paths (stage 3)

Written before stage 3's code, 2026-12-17. The rule of §3.4 is not touched: a path is a
name the list knows, so its beginning is completed and a whole one runs.

| Command | What is listed | Whole is |
|---|---|---|
| `/file attach` | folders and files | a file |
| `/image attach` | folders and pictures, by the extensions the application decodes | a file |
| `/rag add` | folders and documents, by the extensions it indexes | a file or a folder |
| `/project attach` | folders | a folder |
| `/file save <name>`, `/story save`, `/export` — the path | folders: an existing file is refused | anything but the beginning of a folder's name |

**One folder at a time.** What is typed up to the last separator is the folder, as typed;
what follows is the beginning of a name in it. Nothing typed is the folder the application
was started in, which is where the commands read a relative path from. A row is a name, a
folder's with its separator, folders first; what is written is the folder as typed and the
name, so nothing already in the box changes under the hand — neither the case of `d:\` nor
a `/` typed on Windows. The size stands beside a file.

**Into a folder and no further.** Taking a folder writes it with its separator, and the list
shows what is in it: `Tab` by `Tab` down the tree. `/project attach` and `/rag add` take a
folder, so there the line is whole at each step: nothing is highlighted by itself, `Enter`
runs, and `↓` or `Tab` go deeper. To `/file attach` a folder is a beginning.

**A folder is not read on the interface's thread**, nor on the orchestrator's loop: a
network drive may not answer for a minute. `AppCommand::ReadFolder` → the blocking pool →
`AppEvent::FolderRead`, which names the command and the folder it is about; an answer to
what is no longer typed is dropped. The frame after the question waits for the answer up to
30 ms: a local folder is read in less, and the list would close and open again at every
step otherwise. After that the list says it is reading.

**Nothing on the network is read before `Enter`.** A path that starts with two separators
on Windows names a server, and asking it for a folder signs the person in to it. Pasting a
line must not do that. Such a path is typed by hand, as today; a drive letter mapped to a
share is the person's own and is read.

**What is not listed**:

- **a hidden entry** — a dot before the name, or the attribute on Windows — until its
  beginning is typed; the same holds for `..`, for `~` and for the drives;
- **what the command cannot be given.** Each row is put through the command's own parser,
  as in §3.11: a name that ends in a quote loses it there, `-r` in a name is a flag to
  `/rag add`. Two spaces in a row used to be lost in every one of these commands, which is
  a defect of theirs and not a name nobody has: the parsers keep the line's spacing now;
- **what is neither a file nor a folder**: reading a pipe would not end.

A picture without an extension is not listed, and typed to its end it is whole all the same:
the list guesses by the extension, `/image attach` reads the bytes.

**The folder that is not there** gets one muted row that says so, the typo's answer before
`Enter`; so does one that cannot be read, and one with nothing in it for the command.

**`~` is the home folder** — in the commands too, which took it for a name until now. A
list that opens `~/` over commands that refuse it would promise what they do not do, and
no path is typed more often on Linux and macOS.

**The case.** Names are matched in any case. A name typed to its end in another case is
whole on Windows and macOS, where it opens the same file, and is completed to its own on
Linux, where it opens none.

**The most entries read from one folder is 10 000.** A name past them is typed by hand.

## 4. Forks

**F1 — where the list stands.** **Decided by the owner (2026-12-17): (a).**

- **(a) Over the feed's last rows, on the box's edge, the keys left to the box** —
  *recommended.* Nothing moves, and the eye stays where the typing is.
- (b) A row of the layout of its own between the feed and the box. Nothing is covered, but
  the feed shrinks and grows with every letter.
- (c) A palette in the middle of the screen, with a field of its own and a key to open it.
  Considered and left in [command-only-control.md](../history/command-only-control.md) §5
  (F1 (b)): one more input surface beside the box that takes commands already.

**F2 — `Enter` on a command typed in part.** **Decided by the owner (2026-12-17): (b)**,
after (a) the same day — *it has more minuses than pluses*.

- (a) Runs the highlighted command at once. One press less; and then the order of the rows
  decides what runs. 33 beginnings fit more than one command, and the first row of five of
  them, in the help tab's order, acts at once: `/re` would run `/reindex`, `/co` would run
  `/compact`, `/t` would start reading aloud, `/e` and `/ex` would write a file. No order
  was free of it: alphabetical and the shortest first gave six each, and putting the
  commands that act last left two. Every exception it needed — which rows may be
  highlighted, which commands come last — was one more thing to learn.
- **(b) Completes it; the next `Enter` runs it.**

**F3 — the same for an argument** (§3.4). **Decided by the owner (2026-12-17): (a).**

- **(a) A name the list knows is completed as a command is** — *recommended*: one rule for
  the whole line. `/file remove rep` becomes the file's name before anything is removed.
  `/new wri` takes a press more than today.
- (b) `Enter` completes the command's words alone; a name is completed by `Tab` or after
  `↓`, and a line with a name in it runs as it was typed. `/new wri` stays as it is;
  `/file remove rep` answers that there is no such file, and the box is empty.

**F4 — a description that does not fit its row** (§2.4). **Decided by the owner
(2026-12-17): (a).**

- **(a) Its first clause, and that cut with "…" if it has to be** — *recommended.* At 80
  columns 67–69 of the 74 end as a sentence; the whole text is in the help.
- (b) The whole text of the highlighted row under the list, two or three rows more. More
  of the feed is covered, and the list changes its height with every `↓`.
- (c) A short text of its own for every command: 74 strings in two bundles to keep in step
  with the long ones.

**F5 — how far a match goes** (§3.5). **Decided by the owner (2026-12-17): (a).**

- **(a) All five tiers** — *recommended.* A guess costs nothing now: it is written into the
  box, where it is read before it runs.
- (b) The beginnings only. Nothing is ever found by a guess, and neither the typo nor the
  Russian word finds anything.

## 5. What is not in it

- **A localized command word.** The words are protocol, like the flags of the command
  line (docs/roadmap.md); tier 5 is the way to them.
- **The most used first.** The order would change under the hand.
- **Anything outside a command** — names of people, `#N` in a message, the next word of a
  sentence.
- **A setting to turn it off.** `Esc` closes the list, and a message rarely starts with
  `/`. If it gets in the way, the setting is one line to add.
- **The other screens.** Commands are typed in the chat alone.
- **A question before `/project detach`.** It removes the journal of what the assistant
  changed (`handle_project_detach`, `app/orchestrator/workspace.rs`), and with it the
  changes screen's way to put a file back; its note does not say so. Found while looking at
  what one press could run. With F2 (b) the completion makes it no easier to run by
  accident, so it is a matter of its own.

## 6. Plan

Three stages, each with a branch and a pull request of its own.

1. **The catalogue and the list**: §3.1–§3.6, the words of §3.7, §3.8–§3.10. Two commits:
   the catalogue with the help tab drawn from it, the tab unchanged to the character; then
   the completion.
2. **The values** (§3.7, stage 2): those on the screen first, then the three the
   orchestrator is asked for.
3. **The paths** (§3.7, stage 3).

**Tests**, beside the code:

- the rule of §3.4 as a table, a case per row;
- **every** command and subcommand, whole and with a trailing space: `Enter` with the list
  open gives the intent it gives without it, except where the usage was the answer;
- **every** beginning shorter than a word: `Enter` gives no intent, and the box holds a
  longer line;
- two `Enter` in one batch complete and do not run (§3.10);
- the catalogue against the parsers and the usage strings (§3.8);
- the whole frame at the sizes of the small-window gate, both locales, the monochrome mode.

**By eye.** The engine, the memory and the tools are not touched, so no live smoke is
required for stage 1; a pty run of the built binary and the owner's look in Windows
Terminal are. To look at there: the list covers rows of the feed that may hold wide
glyphs, and uncovers them as it narrows — the case that leaves half a glyph behind
(docs/lessons.md §5). **Stage 1 looked at by the owner** (2026-12-17, a real Windows
console): works, the wide glyphs under the list included. **Stage 2 looked at by the
owner** the same day: works as it should. **Stage 3** the day after: works.

**Documents**: spec §11.5 (the box), §11.7 (the keys), architecture §10, the manual, the
README's keys, the help's *Shortcuts* tab for the six keys, CHANGELOG, the journal entry.

## 7. Where the build left the design (stage 1)

- **The words of a closed set have descriptions of their own.** §3.8 foresaw six, for the
  families; but `/copy first` under *copy the conversation to the clipboard* is a wrong
  line. Thirty-one descriptions in all, the six among them, and eight strings for the list
  itself, in two bundles.
- **The tiers are not shown together.** A whole name stands alone, a beginning with the
  parts under it, and the looser tiers only where nothing closer fits: a list that mixes
  them shows rows nobody can explain.
- **A description's word is known in another form.** The Russian description of
  `/settings` holds the word in the genitive plural, so the dictionary form is not its
  beginning. Up to a third of the typed letters may differ at the end. Rows that name the
  word earliest come first: with the catalogue's order alone, the word for *chats* put
  `/file` before `/chats`.
- **The row's own words are read in that tier too**: `/paste` finds `/image paste`.
- **The list completes the last word of the line only.** Sent back to the command's word
  of `/rename some title`, the cursor would open a list over a line that is finished.
- **The box's title gives way to the list's legend.** The first run of the built binary
  had *Enter complete* on the list's border and *Enter send* on the box's, one row under
  it.
- **The list is as wide as the feed and stands on its border**, rather than inside it as
  §3.1 draws it: three panels of one width, and no slivers of the feed at its sides.
- **The label column is a third of the list where all rows are in view**, and 24 columns
  where they scroll: at 100 columns `/file save <name|#N> [path]` stood out of the column
  by five.
- **One commit, not two**: without the completion the catalogue has functions nobody
  calls, which the lint refuses. The help tab's 74 rows were compared before and after and
  are the same, in the same order.

## 8. Where the build left the design (stage 2)

- **The offer is kept for the length of a frame.** Stage 1 asked for it wherever it was
  needed, at the price of a string comparison over a hundred rows. The messages of a long
  chat are thousands, and four parts of a frame ask; nothing changes the box while a frame
  is drawn, so it is drawn from one.
- **Only the rows near the window are drawn**, the rest of a long list being blank items:
  5000 sources cost 108 ms a frame, most of it rows nobody sees.
- **A value's label is cut in its middle** and its description at the end, where a
  command's are cut at the end and after the first clause. The end of a path is the file,
  and the first clause of somebody's message is not a summary of it.
- **The profile and the persona of the open chat are marked** in the list, as `/profile
  list` marks them.
- **A bare number is a place in the list only where no file is called that**, the rule of
  `resolve_handle_by`: the test over the names that break things has a file named `7`.
- **During a reply** a command that cannot run then has no values: its row says why, as in
  stage 1.

## 9. Where the build left the design (stage 3)

- **The beginning of a folder's name is completed in the path of a `save` too.** §3.4 has
  free text always whole, and a new file may be called anything. But a press that writes a
  file called `Exp` beside the folder `Exports` is the one this track was made against. A
  folder is offered there by its beginning alone, so a name that is nobody's beginning runs
  on one press.
- **So `/export m` is completed to `/export md`**, where stage 1 ran it as a file called
  `m`: the formats are names with a path in their place, as the stories of `/story save`.
- **Beside a name the folders come with the first letter.** The bare `/story save ` and
  `/export ` list their names alone: the question there is *which story*, not *where*.
- **A quote a path is pasted with stays in the box**, and what is completed goes after it.
  The commands take it off, closed or not.
- **The frame is held rather than the question asked early.** Stage 2 asks at the family's
  word; a folder is known only when the path enters it. Holding the frame for 30 ms needs
  nothing read ahead: 1000 entries are read in 12 ms by a debug build, 10 000 in 120.
- **A folder with no folders in it says nothing of that to `/project attach` and to a
  `save`**: it is the path itself there, and the row is the command's own.
- **The flag after a path ends it.** `/rag add docs/ -r` is a line to run, though a file in
  `docs` has `-r` in its name.
