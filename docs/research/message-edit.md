# Research: editing a message in place (`/edit N`)

**Status:** design (2026-12-15), written before any code, as AGENTS.md §1 asks. The
command is the owner's idea of 2026-11-18, defined then and recorded in
[chat-branches.md](chat-branches.md) §5.2 (F2) and §8: *a message's text is changed
where it stands — nothing under it is removed and no branch is made; for a typo.*
**Forks F1–F4 decided by the owner on 2026-12-15** (§4): F1 against the
recommendation — the input box's own editing mode, as messengers have it, *provided
its undo history holds up*, which §2.4 and §3.3 examine; F2–F4 as recommended. Fork
F5 (§4), which that decision raised, **decided by the owner the same day, as
recommended**: `↑` in an empty box edits the person's last message. **Built** the
same day (`feat/message-edit`): the six properties of §3.3 hold, each a test; live
**GO** on Gemma 4 31B and Gemini 3.8 Flash; a pty run of the built binary found that
an answer written to the feed is not seen while the mode stands on its message, and
the answers moved to the status bar. §9 records where the build left the design. **The
owner looked at it in Windows Terminal the same day**: everything works.

## 1. Summary

- **`/edit N` puts the text of message N into the input box, in an editing mode;
  `Enter` writes it back, `Esc` gives the box back as it was.** Nothing is cut,
  parked or regenerated: the line keeps its length, its numbers and its variants.
  It is not `/fork N`, which writes the person's message again and keeps what
  followed as a branch.
- **The box the person was typing in is set aside whole** — its text, cursor,
  selection and its undo and redo history — and the edit gets a box of its own,
  whose history starts at the message's text. The two histories never meet, and the
  message's text never becomes the chat's draft (§3.3). That is the owner's
  condition on F1.
- **The number is resolved on the screen, the target in the orchestrator** — the
  `/fork` route: the screen sends the id the numbered bubble carries, the
  orchestrator decides which stored message that bubble's text lives in and sends
  its text back to open the mode (§3.4).
- **What reads a message's text was examined** — the roadmap left three questions
  open (§2.3). The request reads it as it stands; the full-text index's diff
  already replaces a row whose text changed; a rolling summary that covers the
  message keeps what it said (F4); the cached prefix of the next request ends at the
  edited message, once.
- **One stage, one pull request.** It changes what the model is sent, so a live
  smoke checks that the edited text is what the model reads (§6).

## 2. What the code does today

### 2.1 A message's number, and the command that takes one

The feed numbers its bubbles (`#N` at the end of a header's row, spec §11.3); the
number is a depth, stable under anything that happens past it
([chat-branches.md](chat-branches.md) §3.5). `/fork N` resolves it **on the screen**
(`ChatScreen::fork_at_number`, `screens/chat/commands.rs`): `numbered_item` finds the
bubble, and the intent carries `message_ids.first()` — the id of the bubble's first
stored message. A bubble the screen drew and the chat did not keep yet answers
`ui.branch.not_stored`; a number the feed does not show answers `ui.branch.bad_number`
with the valid range. The orchestrator (`handle_fork_at`, `app/orchestrator/branches.rs`)
ignores the command while a turn runs, while the messenger's turn holds the open chat
(`seat_holds_open_chat`) and on a transcript, whose id is not in the chat list.

A command whose first argument is a message's number says so in the registry
(`UiCommand::takes_message_number`, `features/ui_command.rs`), and a click on `#N`
writes the number into such a command (chat-branches.md §3.7, F4).

`/fork` bare opens a list of the line's messages (`open_fork_picker`,
`screens/chat/popups.rs`) on the shared `RowPickerState`.

### 2.2 What a bubble holds

`FeedMessage::from_messages` merges an assistant turn's rounds into one bubble: each
round's text joined by a blank line, its tool cards placed at text offsets, its
thoughts joined, every round's id appended to `message_ids`. A bubble of the person
is one `User` message. A note row with a stored message is one `System` message (a
task notification, a director's line). A follow-up written with
`send_followup_message` (`new_bubble`) is a bubble, and a number, of its own.

So a reply of several rounds has several texts, in several stored messages, with
tool calls between them — and the bubble's text is a join that cannot be split back.

### 2.3 What reads a message's text

| What | How it reads | What an edit does to it |
|---|---|---|
| The request (`app/orchestrator/request.rs`) | `chat.messages`, built anew for every round | sends the edited text from the next request on |
| The provider's prompt cache | a prefix match | the next request reads from the edited message on (llama.cpp's slot keeps the prefix before it; OpenAI, Gemini and the gateway miss from that point); the turn after is whole again |
| Gemini's text signature (`Message::thought_signature`) | resent with the reply's text on every later turn; recommended, not enforced | signs text the model no longer said — dropped by the edit (§3.5) |
| The full-text index (`cache.db`) | `(message_id, text_hash)` per chat; "text is the only field that can change under a stable id" (`index_chat`) | the next save's diff deletes the row and inserts the new one — nothing to build, a test to add |
| The rolling summary (`Chat.compaction`, spec §6.7) | written once from the folded messages; a roll folds more, it never re-reads the old range | keeps what it said of the old text (F4) |
| `history_read`, `history_search` | the line's folded part, from the chat | read the edited text |
| Reflection (`reflected_upto`) and what it wrote | read once, up to the watermark | the self-model's observations and notes stay as they were |
| Parked tails (`Chat.branches`) | anchored by id | unchanged: an edit is of the line, and a tail continues from the message whatever its text |
| Export, `/copy`, `F5`, the chat card's preview | `chat.messages` | the edited text |
| The messenger (ADR 0013) | a reply sent to the phone is the phone's | not changed there |

### 2.4 The input box, its undo history and the draft

The owner's condition on F1 is about these, so they are read here first.

- **The history is the box's own.** `InputBox` (`widgets/input_box.rs`) holds its
  undo and redo stacks (`undo`, `redo`, `last_edit_kind`, capped at `UNDO_CAP`)
  beside its lines, cursor, selection anchor, scroll and spelling ranges. Nothing
  outside the struct keeps a history of the field.
- **A text put in by the program empties the history.** `set_text` ("loading someone
  else's chat draft, restore_input") and `clear` ("after sending … `Ctrl+Z`
  shouldn't resurrect the previous context") clear both stacks; `clear_undoable`
  (`Ctrl+K`) keeps them.
- **A typed command takes the box with its history.** `try_ui_command` clears the
  box (`clear`) before it runs, so a command never greets the person on the next
  launch (journal ui-input.md, `/exit`). Whatever stood in the box before the
  command was typed is gone by then — today, for every command.
- **The draft is the box, sent a tick late.** An edit sets `draft_dirty`
  (`mark_input_changed`); `flush_draft` (`app/runtime/input.rs`) sends
  `SetDraft(self.input.text())` before any intent is dispatched — the seam
  docs/lessons.md §4 ("a lazily-synced state") put there after four handlers read a
  spent command.
- **A chat's draft is loaded only when the chat changes**: `activate_chat` calls
  `set_text(draft)` when the id differs, and a rebuild of the same chat leaves the
  box alone (docs/research/feed-landing.md §3.6).
- **What reads the box besides typing:** `input_is_command` (the colour, the
  spellcheck's skip), `handle_enter` (the command parsers, then `Send`), a click on
  `#N` (`with_message_number`), the spelling suggestions (`Ctrl+G`), the emoji picker
  (`Ctrl+B`), the paste routing, the mouse's selection, the title and the status
  bar's `Esc` hint.
- **`↑` in an empty box moves nothing**: `move_up` returns on the top row, and the
  chat screen gives the key no meaning beyond the one every handled key has — it
  ends the feed's selection.

## 3. Design

### 3.1 The command

A row of the registry, `/edit`, `Arity::Optional`, label `ui.help.k.edit`
(`/edit [N]`), on the help overlay's "Commands" tab beside `/fork` and `/branch`, and
in `takes_message_number`, so a click on `#N` writes the number into it.

- `/edit N` — the editing mode for message N.
- `/edit` bare — the list of the line's messages, `/fork`'s list with its own title,
  the selection on the **person's last message** (the commonest typo is in what was
  just sent). The list holds only the bubbles an edit can take (F2), so a pick is
  never refused.
- Refused with a note, as `/fork` is: a turn running (`busy_note`), no chat open, a
  transcript, a number the feed does not show, a bubble not stored yet.
- `↑` in an empty box opens the person's last message (F5).

### 3.2 The editing mode

The input box stands where it stands and becomes the editor, as in a messenger:

- **The title** says what is edited and how it ends: `editing #7 · {newline}
  newline · Enter keep · Esc cancel` (`editing #7, the reply's last part · …` for a
  part, §3.4). In a box drawn without a border (a small window, spec §11.1.1) the tag
  is `editing #7`, the one word the colour cannot replace. The border is drawn in the
  accent colour, so the mode is seen before the title is read.
- **The feed shows the message** when the mode opens — `reveal_message`, not moved
  where the message's first row is on the screen — with its rail marked as a
  search hit's is (`focus_message` with no query). The mark goes when the mode ends.
- **The status bar's `Esc` hint** says *cancel the edit*. It is derived from the
  same state the key handler reads, so a third meaning of `Esc` joins the label the
  way the turn's did (docs/lessons.md §4, "deriving a label").
- **Keys.** Everything that edits the box works as it does in the box: typing,
  the newline key, `Ctrl+Z`/`Ctrl+Y`, `Ctrl+K`, the selection, the clipboard,
  `Ctrl+G` (spelling suggestions) and `Ctrl+B` (emoji), which already act on
  `self.input`. Scrolling the feed and folding its blocks work. `Enter` keeps the
  text; `Esc` cancels. A command typed in the mode is text: `Enter` never runs one,
  and the box is not coloured or spell-skipped as a command.
- **What would leave the chat or change it is held** — `Ctrl+N`, `Ctrl+R`,
  `Ctrl+E`, `Ctrl+U`, `Ctrl+L` and a click on a `chat://` reference or a variant's
  `‹2/3›`, `Ctrl+P`, `F3`, `F4`, `F7`, `Alt+V`, and a picture pasted with `Ctrl+V` —
  each answered on the status bar (§9): *finish the edit first — `Enter` keeps it,
  `Esc` cancels it* (a picture: *an edit changes the text; the picture can go with
  the next message*). A click on
  `#N` writes nothing: the box holds a message, not a command. Quitting quits; the
  edit is not kept, as `Esc` would not keep it.
- **A turn that starts in the chat while the mode is open** (a follow-up coming due,
  a turn from the messenger) does not end it: `Enter` then answers that a reply is
  being written and keeps the mode, so nothing typed is lost.
- **Another chat activated by the app** while the mode is open (no key the mode
  takes can do it — the path is guarded anyway) ends the mode first, the box given
  back, and then loads that chat's draft as today.

### 3.3 The box set aside, and the two histories

The mode is a field of the chat screen,

```rust
struct MessageEdit {
    message: Uuid,   // the stored message the text lives in
    number: u32,     // what the title says
    part: bool,      // a part of a longer reply
    draft: InputBox, // the person's box, set aside whole
}
```

and it opens by **swapping boxes**, not by putting text into the person's:

```rust
let mut editor = InputBox::new();
editor.set_text(&text); // the history starts here, empty
let draft = std::mem::replace(&mut self.input, editor);
```

It ends by swapping back (`self.input = edit.draft`), on `Enter` and on `Esc` alike;
the edit's box, with its history, is dropped. Every reader of §2.4 that acts on
`self.input` — the suggestions, the emoji, the paste, the mouse, the cursor —
therefore acts on the edit while it is open and on the draft when it is not, without
a branch of its own. What this guarantees, each a test:

1. **`Ctrl+Z` in the mode stops at the message's text.** The edit's box starts with
   an empty history, so undoing every change made in the mode gives the text the
   mode opened with, and one more `Ctrl+Z` changes nothing — the draft, or the
   `/edit 7` that opened the mode, never comes into the box.
2. **`Esc` gives the box back exactly**: its text, cursor, selection and scroll; and
   its history — the `Ctrl+Z` after `Esc` undoes the draft's own last change, as it
   would have before `/edit`.
3. **`Enter` does the same**, and the kept text is not in the draft's history:
   `Ctrl+Z` after `Enter` never brings the edited text into the box.
4. **The redo stack** of either box is untouched by the other: a `Ctrl+Y` after the
   mode ends redoes only the draft's own undone change.
5. **The message's text is never the chat's draft.** While the mode is open,
   `mark_input_changed` does not set `draft_dirty`, and `take_dirty_draft` reads the
   set-aside box — so a draft change still waiting to be flushed when the mode
   opened (the gap between `/edit 7` and the orchestrator's answer) is flushed as
   the draft's text, and nothing typed in the mode reaches `SetDraft`. A launch
   after a quit in the mode shows the draft, not the message.
6. **What is typed while the answer is on its way stays the draft's.** The mode
   opens on the orchestrator's answer (§3.4), a tick or more after `Enter`; a
   character typed in between is in the box that is set aside, and comes back with
   it.

What the swap does not change: a typed command still clears the box, with its
history, before it runs (§2.4) — so a draft that stood in the box before `/edit 7`
was typed over it is gone, as it is before any command today. Only a route that
needs no typing could keep one, and F5's `↑` opens only in an empty box. The set-aside
box matters for the answer's gap (6) and for every route that does not type.

### 3.4 Which message a bubble's edit changes

The screen sends the bubble's first id (`ChatIntent::EditOpen(id)`, as `/fork`
does); the orchestrator walks the line from it with `visible_rows`, which gives the
bubble's range of stored messages, and picks the target:

- the person's bubble — its `User` message;
- a reply — the **last of its rounds that has text** (F2). Its tool calls, their
  results and every round's thoughts are not part of the edit. A reply with no text
  at all (its rounds only called tools) is refused: there is nothing to edit;
- a note row — refused (F2): it is the app's record of what happened.

It answers `AppEvent::OpenEdit { chat, target }`, the target an
`entities::chat_edit::EditTarget { message, number, text, part }` — the target's
id, its text, and whether it is a part of a longer reply, which the title then
says. The text comes from the chat, not from the feed: what the feed shows is a
projection, and the chat is the truth. The screen opens the mode on that answer if
the chat it names is still the open one.

### 3.5 The edit

`AppCommand::EditMessage { message, text }`, handled in
`app/orchestrator/message_edit.rs` (beside the fork's module), under the fork's conditions (idle, no
messenger seat on the chat, a chat of the list). In `entities::chat`, one operation
`Chat::edit_message(id, text, now) -> Result<Edited, EditError>`:

- the message is found on the line by id; gone — `EditError::Gone`;
- the text is trimmed, as a sent message is;
- the same text — `EditError::Unchanged`: nothing is written;
- a text left empty on a message with no image — `EditError::Empty` (§3.7);
- otherwise the text is replaced, `edited_at` set (F3), and on an assistant
  message the text's `thought_signature` cleared: it signed what the model wrote.

Then `mark_dirty`, and the feed is rebuilt with `FeedLanding::Reveal { message }`,
the landing made for "content that has just changed under the person": the feed
does not move while the message's first row is on the screen. The chat list is
re-sent (its card's preview may be this message). Background runs and follow-ups
are not looked at: nothing left the line.

The screen ends the mode on `Enter` and sends the command; a refusal that reaches
the orchestrator anyway (a turn started between the screen's check and the command)
comes back with the text, and the mode opens again on it — the person's words are
not lost to a race.

`AppCommand::works_on_the_open_chat` takes the edit (it changes what the
conversation stores) and leaves the opening alone (it only reads).

### 3.6 The mark

A message that was edited carries `edited_at: Option<DateTime<Utc>>` (F3), an
additive field (`#[serde(default, skip_serializing_if = "Option::is_none")]`, ADR 0006
F12): an older build reads the chat and drops the mark on its next save, losing
nothing else. No schema step. The feed draws `edited` muted on the header's row,
after the role, as the model's name and the voice mark are drawn; it is chrome, so
a selection and a copy do not take it (`RowFact`), and it is the first thing the row
sheds when narrow (spec §11.3's order: the role and the number are owed their place).

Nothing about an edit enters the request: the model reads the conversation as it now
stands.

### 3.7 What the person is told

Each answer closes the door (docs/lessons.md §4):

- **Done:** `Message #N edited.` And when it is so:
  - under the summary (F4): the model reads this part of the conversation through a
    summary written before the edit, and the edited text only when it reads the
    history itself;
  - the person's last message, with a reply under it: the reply answered the earlier
    text, and `Ctrl+R` (`/regen`) writes it again — the old one kept as a variant.
- **Unchanged:** `Message #N is unchanged.`
- **Empty:** a message cannot be left without text or a picture; `/fork N` takes it
  and what follows off the line, kept as a branch.
- **Gone:** the message left the line meanwhile — `ui.branch.message_gone`'s
  wording, its own key.

## 4. Forks

### F1 — where the text is edited

- (a) A popup editor over the feed, as the notes, the self-model and the settings
  have. The input box and the draft in it are not touched.
- (b) The input box, filled with `/edit N <text>` — the `/system` and `/rename`
  pattern. A prefix deleted by accident sends the text as a new message.
- (c) An editing mode of the input box, as messengers do it.
- Recommended: (a).
- **Owner's decision, 2026-12-15: (c)** — *"as in messengers; but check that the
  undo history will not suffer."* Checked in §2.4: the history is the box's own, so
  the mode swaps boxes rather than texts, and the six properties of §3.3 are its
  tests.

### F2 — which messages can be edited

- (a) The person's only.
- (b) **The person's and the assistant's**: a reply's text, in a reply of several
  rounds the last round that has text, said in the title (§3.4).
- (c) (b), and the note rows (a task notification, a director's line).
- Recommended: (b). An edited reply is the reply the model reads as its own on the
  next turn — the way to correct a fact a reply got wrong without regenerating it.
  A note row is the app's record of what happened, not anyone's words.
- **Owner's decision, 2026-12-15: (b).**

### F3 — what is kept of the text that was replaced

- (a) **Nothing; the message carries a mark** — `edited_at`, drawn `edited` on its
  header (§3.6). Additive, no schema step.
- (b) The mark, and the earlier texts on the message, to be recovered by hand.
- (c) The earlier text in `chat.deleted` under a new cause — a new value of a stored
  enum, chats 9 → 10 (docs/lessons.md §8).
- (d) Nothing, and no mark.
- Recommended: (a). A key or a password pasted into a message by mistake is
  removed from the file by the edit that removes it; the mark keeps the record
  honest — the replies under an edited message answered something else.
- **Owner's decision, 2026-12-15: (a).**

### F4 — a message inside the part folded into the summary

- (a) **Edited; the summary is left as it is**, and the note says so (§3.7).
- (b) Refused.
- (c) Edited, and the summary dropped, to be written anew.
- Recommended: (a).
- **Owner's decision, 2026-12-15: (a).**

### F5 — `↑` in an empty box (raised by F1)

The messenger convention the owner chose the mode from has a key with it: `↑` in an
empty box edits the person's last message (Telegram, Slack, Discord). The key does
nothing in an empty box today (§2.4), so it is free.

- (a) **`↑` in an empty box opens the mode on the person's last message on the
  line**, where the box is the chat's (not a transcript), no list or popup is open
  and no reply is being written — then the key does what it does today, nothing. A
  box holding anything, even a space, keeps `↑` as the cursor's key. A row in the
  chat's help section and in spec §11.7.
- (b) No key; `/edit` is the route.
- Recommended: **(a)** — the mode's own convention, and the one route that needs no
  typing, so the box set aside is never a command.
- **Owner's decision, 2026-12-15: (a).**

### Decided without a fork

- `/edit` bare is a list, as `/fork` bare is — the route a narrow window needs,
  where numbers are not drawn — with the selection on the person's last message.
- Refused while a turn runs, as every command that changes the line is (spec §11.7).
- Images, tool calls, thoughts, the timestamp and the voice mark of a message are
  not changed: an edit is of its text.
- The edit is the line's only. A parked tail's message has no number; switch to it
  first.

## 5. Where the mode reaches

The mode is a second meaning of the input box, and docs/lessons.md §4 records what
that costs when a reader is missed ("a flag that means two things"). Every reader
of §2.4 gets a test in the mode: `handle_enter` (no command, no send), the
command colouring and the spellcheck's skip, the click on `#N`, the paste of a
picture, the held keys, the title, the status bar's `Esc`, the draft flush, the
activation of another chat.

## 6. Stage, tests and the live check

One stage, `feat/message-edit`, one pull request.

**Unit tests**, beside the code: `Chat::edit_message` on every arm (each role,
a reply of several rounds and of none, unchanged, empty with and without an image,
gone, the signature cleared, `edited_at` set); the registry row, `takes_message_number`
and a click's number; the screen's resolution and refusals; the six properties of
§3.3, each on its own; the readers of §5; a turn starting while the mode is open,
and the text returned on a refusal; the orchestrator's conditions and notes,
including the summary and the `Ctrl+R` arms; the full-text index holding the new
text and not the old; the feed's mark and its width order; a chat with `edited_at`
read by today's reader and written back unchanged; F5's key and each of its
conditions.

**Live smoke** `an_edited_message_is_what_the_model_reads_e2e_live`, in the
`branches_live` manner: a fact planted, a control asking for it; the person's message
edited to another value and the fact asked again — the answer must hold the edited
value and not the old one; an assistant reply edited, a turn after it — no refusal
from the provider (the cleared signature, on Gemini), and the next answer built on
the edited reply. The first turn after the edit logs its cache share. Run on Gemini
(Gemma 4 31B and a Gemini model) through the cloud keys.

**A pty run** of the built binary (`mindfork demo`, pyte): the mode opened by
`/edit N` and by `↑`, a multi-line edit kept, `Ctrl+Z` stopping at the message's
text, `Esc` giving the draft back with its history, the mark on the header, the feed
not moved. The owner's look in Windows Terminal follows, as for every change of the
input box.

## 7. Risks

- **Two fields named `text`.** A reply's bubble text is a join; the edit's target is
  one stored message's. Every test of a several-round reply asserts the other
  rounds unchanged.
- **A reader of the box missed.** §5 lists them; a new one added later reads
  `self.input` and gets the edit while the mode is open, which is right for an
  editing action and wrong for anything that sends or stores. The draft flush is
  the one of those, and it reads the set-aside box by construction.
- **The width of the header's row.** One more muted word competes with the model's
  name and the number; the order in §3.6 is tested at the narrow widths spec §11.1.1
  names.

## 8. Out of scope

- Editing a message from the messenger, and changing a message already delivered
  to the phone.
- An edit history to browse, and restoring an earlier text.
- Regenerating every reply under an edited message, or offering to: `Ctrl+R` covers
  the last, `/fork N` every other.
- Editing a parked tail's message in place.
- Keeping a draft that a typed command replaces — true of every command today
  (§3.3).

## 9. As built (2026-12-15)

Where the build left the design, and why:

- **The answers to a held key go to the status bar** (§3.2 said a note). The pty run
  found the note unseen: while the mode is open the feed stands on the edited
  message, which is seldom the last, and a note is appended at the feed's end, out of
  sight. The answer is the bar's transient chip, the one a copy's outcome uses; it is
  on the screen whatever the feed shows. A picture pasted in the mode is answered the
  same way. The mode's answer goes when the mode ends; a second pty run had found it
  standing its four seconds after `Esc`, over the draft's box.
- **The bar offers none of the keys the mode holds.** `Ctrl+N` and `Ctrl+P` leave its
  hints while the mode is open, and the width they free goes to the hints that stay
  (`HELD_IN_EDIT` in `widgets/status_bar.rs`). A hint for a key that answers "finish
  the edit first" is the derived-label trap of docs/lessons.md §4.
- **`F2` is not in the held list.** It is not a key of the chat screen.
- **The mark stands before the model's name** (§3.6 said after the role, as the
  model's name is). The model's name is the longer and the first to be cut on a narrow
  row, so `edited` is drawn ahead of it and outlives it: `ASSISTANT  edited ·
  gemma-4-31b-it`.
- **The outcome notes are written at the feed's end**, as a variant switch's is
  (feed-landing.md §3.3), with the feed landed on the message (`Reveal`); an empty
  edit's refusal names the message's number.
- **The handler has a module of its own**, `app/orchestrator/message_edit.rs`, and
  the entity's operations `entities/chat_edit.rs`; the fork's files were long enough.

**The live smoke** `an_edited_message_is_what_the_model_reads_e2e_live`
(`MINDFORK_EDIT_LIVE=1`, the Gemini key; `MINDFORK_EDIT_GEMINI_MODEL` picks the model):

| Model | Control | Person's message edited | Reply edited, then asked | Time |
|---|---|---|---|---|
| `gemma-4-31b-it` | `HERON-17` | `ZANZIBAR-42`, `HERON-17` absent | `Blue` → `Vermilion.` → *vermilion* | 16 s |
| `gemini-3.8-flash` | `HERON-17` | `ZANZIBAR-42`, `HERON-17` absent | `Blue` → `Vermilion.` → *vermilion* | 12 s |

On Gemini 3.8 Flash the reply `Blue` carried a thought signature; the edit cleared it
and the next turn was accepted. The cache share was 0 on every turn of both runs: the
prompts are far below the provider's implicit-cache minimum, so the run says nothing
about the prefix (§2.3) either way.

**The pty run** (`mindfork demo`, 120×40 and 60×9): `↑` in the empty box opened
`editing #3 · … · Esc cancel` on the message's text, the border in the accent colour,
the bar's `Esc` reading *cancel edit*, and the feed moved only because #3's first row
was off the screen; six `Ctrl+Z` stayed on the message's text; `Ctrl+N` answered on
the bar and kept the mode; a two-line edit was kept and the header read `YOU  edited`;
the box came back empty and `Ctrl+Z` brought the demo's draft back; `/edit 2` opened
the reply and `Esc` gave the empty box back. At 60×9 the box has no border and its tag
read `editing #3`.
