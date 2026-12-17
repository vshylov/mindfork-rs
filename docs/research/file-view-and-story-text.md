# Research: reading a chat's file in the feed, saving it to disk, and a story as one text

**Status:** design (2026-12-17), written before any code, as AGENTS.md §1 asks.
**Forks F1, F3 and F4 (§4) decided by the owner the same day, as recommended**: the
commands over the story, a file drawn by its kind, a path that may be left out. F2 and F5
follow the recommendation. **Built** the same day (`feat/file-view-and-story-save`); live
**GO** on `gemini-4-hydrogen` and Gemma 4 31B. §7 records where the build left the design.

The request is the owner's, after the first real story written with the story tools
(three chapters, 31 thousand characters, 2026-12-17):

- a written chapter is attached to the chat as a file, and there is **no way to read it**
  in the application;
- a finished story **stays in chapters**: nowhere is it one text;
- a chapter **cannot be saved to disk**, so the person cannot join them by hand either.

The owner proposed `/file view <name|#N>` (the text shown in the feed, temporarily) and
`/file save <name|#N> path`, and left one question open: a tool that makes one file of
the chapters, or — *if the chapters are marked as belonging to a story* — commands like
those two for the story itself.

## 1. Summary

- **`/file view <name|#N>`** draws the file's text in the feed as a block of its own and
  stands the feed on its **first** row. It is the screen's, not the conversation's: it is
  not stored, not sent to the model, not copied with the chat.
- **`/file save <name|#N> [path]`** writes the file out: the bytes the chat keeps, or the
  text where the text is all there is. It never overwrites.
- **The chapters are marked.** A chapter's attachment carries
  `story://<chat>/<story>/chapter/<n>` as its source, and the story's database keeps every
  accepted version. So the story gets **`/story view`** and **`/story save`**, and a bare
  **`/story`** that lists the chat's stories (F1).
- **The assistant is told** that these exist, in the three results that say a story is
  finished, so that "give me the whole story" has an answer (F5).
- Nothing stored changes shape: no schema step, no new field.

## 2. What the code does today

### 2.1 A chapter in the chat

A story run lands each chapter as an ordinary attachment (`story_runs.rs`,
`StorySpec::land`; spec §9.16): the text is a snapshot in the chat file, the name is
`<story> — chapter <n>.md`, the source is `story://…`. A revised version replaces the one
before it, since re-attaching a source replaces it.

Measured on the owner's chat: the three attachments equal the three **accepted** versions
of the database byte for byte (chapters 1 and 2 at version 25 of 25, chapter 3 at 26).

### 2.2 What the person can do with it

| Command | On a chapter |
|---|---|
| `/file list` | names it |
| `/file open` | refuses: *there is nothing to open … `story://…` is not a file on this machine* — true, and a dead end (docs/lessons.md §4) |
| `/file folder` | opens the stored files' folder; a chapter is not in it |
| `/export` | writes the conversation; a chapter is not in a message |

The one route that works today is asking the assistant to join the chapters with
`python_exec` (an attachment can be named in `files`, and `/w/out` comes back as a stored
file). It needs the Python tool, a round of the model, and the person knowing to ask.

`features/story/export.rs` already joins a story's chapters into one markdown text. Only
the evaluation runner calls it.

### 2.3 What a note in the feed does

`push_note` appends a `FeedRole::Note`: dim plain text, no header, at the feed's end; a
feed that follows its tail scrolls to its **last** row. Three things follow for a text of
some hundred rows:

- the person would land at the chapter's end and scroll back to its beginning;
- markdown would be shown as source — every chapter opens with `## …`;
- a refresh of the open chat (`FeedLanding::Hold`: a background run's result, a follow-up,
  rows from the messenger) rebuilds the feed from stored messages, so the note would
  **vanish under the reader**. A chapter is ten minutes of reading, and a background run is
  exactly what a chat with a story has.

And a note pushed while a reply streams splits the reply in two (docs/lessons.md §5).

## 3. Design

### 3.1 `/file view`

**What can be viewed** is what is text:

- an attachment — its text snapshot, which for a PDF or a Word document is the extracted
  text, the same the model reads;
- a stored file whose bytes are text (a `.csv` or a `.py` a call wrote), read in its own
  encoding, as `/file attach` reads one.

An image or a binary is refused with the two commands that do work: `/file open` and
`/file save`.

**The block** is a feed item of its own role, `FeedRole::File`: a header with the file's
name and size, the muted rail of a note, and the body by its kind —

- `.md` / `.markdown`: rendered, as a reply is;
- a name whose extension the highlighter knows: a code block in that language;
- anything else: plain text, its line breaks kept.

It is not numbered (it is not a message), `F5` and `/copy` do not take it, and text is
selected in it and found by `Ctrl+F` like any other.

**Where it stands.** At the feed's end, the view on its first row. While a reply is being
written, above the streaming bubble, so the reply is not split. Viewing the same file
again moves the one block instead of adding a copy.

**How long it lives.** Until the chat is left or opened again, and it **survives a
refresh**: the rebuild puts each block back after the message it stood under, and the view
stays on the row it was on.

**How much.** A cap, with the rest named: the view shows the beginning and says how much
is not shown and that `/file save` writes it whole. The feed's scroll is a `u16` of rows,
and every frame walks them, so a file of megabytes cannot go in. Measured on a debug
build, a panel 100 columns wide (the release build is faster):

| Text | First frame, markdown | First frame, code | Every later frame | Rows |
|---|---|---|---|---|
| 60 KB (the owner's story) | 57 ms | 126 ms | 2.4 ms | 985–1,354 |
| 120 KB | 107 ms | 291 ms | 3.9 ms | 2,185–2,835 |
| 240 KB | 116 ms | 683 ms | 5–7 ms | 3,059–5,830 |
| 400 KB | 123 ms | 1.3 s | 6–11 ms | 3,059–9,438 |

The cap is **400 KB** — some 200 thousand Cyrillic letters, seven of the owner's stories —
and **10,000 lines**, for a file of short ones.

### 3.2 `/file save`

**What is written:**

| Item | Bytes |
|---|---|
| a stored file; an attached document that kept its original | the chat's copy |
| a text attachment | the snapshot, UTF-8 |
| an image of a message | the picture as the chat holds it |

**Where.** The path as typed, relative to the folder the application was started in, as
`/export` resolves one. An existing folder — the file goes into it under its own name. The
note answers with the absolute path.

**Never overwrites**: `create_new`, so nothing that raced is lost, and a refusal names the
path. The mark of a download (`Zone.Identifier`) goes with a file a call wrote and with a
downloaded original, as everywhere a copy is made (docs/lessons.md §6).

**The line is ambiguous by itself**: both the name and the path may hold spaces, and the
chapter names do. The parser takes the tail whole; the split is made where the list is
known:

1. a quoted first part is the file;
2. `#N` or `N` is the file;
3. otherwise the longest run of leading words that names a file is the file.

What is left is the path.

### 3.3 `/story`

- `/story` — the chat's stories, numbered: the title, the chapters there are, and how many
  the arc plans.
- `/story view [name|#N]` — the whole text in the feed, the block of §3.1.
- `/story save [name|#N] [path]` — the whole text in one `.md`.

With one story in the chat its name is not needed, and that is the usual chat. With
several, a bare command lists them instead of guessing.

**The text**: `# <title>`, then every chapter in order, each under its own heading.

**The title** is not stored with the story — its id is made from it. It is read from the
chat's own `story_create` call; where that is gone (an imported or forked chat), the text
has no first heading and the file is named by the id.

**Not finished is said, not refused**: chapters 1–2 of 3, or a last chapter not accepted
yet. The note says so beside the path.

The commands read what exists, so they do not depend on the *Story tools* switch.

### 3.4 Where the chapters come from (F2)

Two places hold them, and each misses a case:

- **the attachments** are gone when the person takes a chapter out of the chat with
  `/file remove` to save context — likely right after the story is finished;
- **the database** belongs to the chat the story was written in; a clone of that chat has
  the attachments and no database of its own.

So the chapters are the attachments', and the database fills in the ones that are not
attached: the accepted version, or the one the last checkpoint asked about — never a draft
the person was not shown. The read is the read-only one `story_status` uses, safe while a
run writes.

## 4. Forks

**F1 — how the chapters become one text.**

- **(a) Commands over the story: `/story view`, `/story save`** — *recommended.* Works now,
  for stories already written; costs no tokens; the text is the chapters' own, not a
  model's retelling. One new word to learn.
- (b) A tool for the assistant that joins files into a new one. Asked in words, and useful
  beyond stories; but it needs a turn of the model for a job with no judgement in it, adds
  a schema to every request, and the result still has to be read and saved by (a)'s
  commands.
- (c) The whole text kept in the chat's files by itself when the last chapter is accepted.
  Nothing to learn, and `/file open` works on it; but nothing for a story under way or for
  one finished before the change, and the same text is then in the chat twice.

**F2 — where the text is read from**: the attachments, the database filling the gaps
(§3.4) — *recommended*; or one of the two alone.

**F3 — how a viewed file looks.**

- **(a) By its kind** (§3.1): markdown rendered, code highlighted, the rest plain —
  *recommended.*
- (b) Always as source, as it stands in the file.

**F4 — the path of a `save`.**

- **(a) Optional**: without one the file goes, under its own name, into the folder the
  application was started in — *recommended*, the rule of `/export`.
- (b) Required: a line without a path is refused with the usage.

**F5 — telling the assistant.** The results that say a story is finished
(`story_continue`, `story_status`, the landing) name `/story view` and `/story save` as
the person's commands — *recommended*; otherwise the model, asked for the whole story,
pages through the chapters and retypes them.

## 5. What is not in it

- **A path with `~`** is not expanded, as in `/export` and `/file attach`.
- **Formats other than markdown** (`.docx`, `.epub`) — no consumer yet.
- **A tool that joins files** — F1 (b); `python_exec` covers the general case today.

## 6. Plan

One branch, two commits, one pull request: the second is small and built on the first.

1. `/file view`, `/file save`: the parser, the split, `FeedRole::File`, the landing, the
   refresh; the cap, measured (§3.1).
2. `/story`: the gathering, the title, the three commands, F5's results.

Tests beside the code. Live run: a chat with a finished story, the assistant asked how to
get it as one file — the answer names `/story save` and does not retype the chapters. Then
the real chat's copy, through the built binary.

## 7. Where the build left the design

- **An answer is made to be seen** (not in the design). Drawn over the owner's real story,
  `/story save` after `/story view` changed nothing on the screen: its note stood under
  400 rows. A refusal and a list take the feed to themselves; a save keeps the reader's
  place and is said on the status bar
  ([docs/journal/ui-feed.md](../journal/ui-feed.md)).
- **F5 needed the tool's description too.** With the results alone, Gemma 4 31B asked for
  the whole story in a chat where it was finished earlier made no call and retyped the
  chapters, 4 of 4. Two sentences in `story_status`'s description made it 0 of 8
  ([docs/journal/stories.md](../journal/stories.md)).
- **A chapter's notification names `/file view`.** The note *attached* is wiped by the
  refresh that shows the notification, so the notification is where the way to read a
  chapter is said.
- **A blank row under the block's header** (the owner's look in Windows Terminal,
  2026-12-17; the rest works as designed). A chapter opens with a heading of its own in the
  header's colour, and the two read as one.
