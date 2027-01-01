# Changelog

All notable changes to the project are tracked in this file.

Format based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
the project follows [semantic versioning](https://semver.org/).

Sections: **Added** (new functionality), **Changed** (to existing functionality),
**Fixed** (bugs), **Removed**, **Data** (storage formats and migrations — most
important to users: an update should never lose data), **Security**.

Detailed engineering history lives in the [docs/journal/](docs/journal/) log,
split by subsystem.

## [Unreleased]

### Added

- **A model of its own for a story's writer.** Talk a story over with the model you chat
  with, a local one included, and have another write its chapters: choose the provider and
  the model in *Settings → Tools → Story writing*. The key is the provider's one key, and
  there is nothing else to set. Until a model and a key are there no chapter starts, and
  the assistant says what is missing. The default is the chat's model, as before.

### Changed

- **Long chats with Claude cost several times less.** mindfork now asks Anthropic to keep
  the conversation in its prompt cache, for an hour after each request, so a turn pays in
  full only for what is new. Replaying one person's chats, the prompts cost about a
  quarter of what they did. The token counter shows it as `cache 99%`. Stories,
  sub-agents and dialogues on Claude gain the same way. A chat of a single turn costs more
  than before, up to twice its prompt, since writing to the cache is billed above it.
- **A story's writer reads your idea in your own words.** The canon the assistant makes
  of it left lines and details out, and the writer saw only the canon. It is now also
  given your messages from before the canon and the files you attached, word for word.
- **A chapter no longer spends its rounds repeating itself.** When a revision comes back
  the same, the chapter is read by an editor who has not seen the earlier critiques, and
  goes on from there; if that changes nothing either, it is done. On Gemini 4 Hydrogen two
  revisions in three used to repeat the one before, now one in seven, and a story took half
  the tokens.
- **A chapter's title no longer gives away its ending**: the writer and its critique are
  both told to keep what the chapter keeps back out of it.
- **A file is indexed once, however many chats it is attached to.** Attach a file that
  another chat already has, and it is searchable within a second instead of being indexed
  from nothing. An edited file attached again indexes only what changed.
- **The search index of attached files takes several times less space.** Every chat with
  an indexed file took at least 4 MB of `data.db`, however small the file: one database of
  54 MB became 7 MB.
- **A search over attached files no longer returns the same passage twice** when a file
  repeats it, so its place goes to another.

### Fixed

- **Deleting a chat deletes the search index of its files**, which used to stay in
  `data.db`. The indexes of chats deleted earlier go at the first start.
- **A copied chat can search its files.** It said they had no index until `/reindex`.
- **Removing a file stops its indexing** instead of letting it run to the end.
- **A file whose indexing was interrupted is finished.** Close the app while a file is being
  indexed, and only its beginning could be searched from then on: nothing said so, and
  `/reindex` passed the file by. The next start now goes on from where it stopped, in every
  chat, and until it is done the assistant is told how much of the file it has searched.
  Files interrupted in earlier versions are found too.
- **An API key variable that is set but empty counts as no key.** The settings name the
  variable, and the app took nothing for a key: it said the engine was ready, and the first
  request came back with the provider's `401`.
- **What you add when you approve a story's canon reaches the writer.** It was recorded,
  and the assistant said it was taken into account, but no chapter was written with it.
- **The Tavily key's editor opens empty and hides what you type**, as every other key's
  does. It opened on the words "set (this computer)" or "not set", and showed the key as
  it was typed. `Enter` with those words in the field stored them as the key: if web
  search stopped using Tavily after that, enter the key again.
- **`Del` on the spellcheck dictionaries goes back to all of them.** It saved the word
  "(all)" as the name of a dictionary, and the spellcheck went silent.

### Data

- **The search index of attached files is moved at the first start**, and `data.db` is
  compacted once. It took a second on a database of 54 MB and nine on one of 475 MB.
  Nothing is indexed again. An older version still opens the database, but finds no index
  of attached files: its `/reindex` builds one from the chats.

### Security

- **A server could break a reply by opening it with a byte order mark.** The parser of
  streamed replies crashes on one (RUSTSEC-2026-0733, with no fixed version yet), though the
  format allows it. mindfork now takes the mark off first, for every provider, and the reply
  is read whole.

## [0.32.3] — 2026-12-25

**A released Python in the sandbox, and newer packages.** The sandbox ran a release
candidate of Python 3.13.0. It now runs Python 3.13.15, with thirteen packages updated
and their known vulnerabilities closed. Updating the app does not touch the sandbox you
have: run `mindfork sandbox setup` once to get all of it. Nothing else changes, and
going back to 0.32.2 needs no backup restored.

### Changed

- **The Python sandbox runs CPython 3.13.15**, with OpenSSL 3.6.3 and SQLite 3.53. Until
  now it ran a release candidate of 3.13.0, from September 2024: the package it came in
  was numbered 3.13.5. Run `mindfork sandbox setup` to get it, a download of 62 MB. One
  difference shows: Python's own HTML parser now takes what is inside an `<iframe>` as
  text, as browsers do.
- **Newer packages in the Python sandbox.** Thirteen of its packages move to their
  current versions, among them pypdf 7, urllib3, soupsieve, certifi's certificates and
  the time zone data. Run `mindfork sandbox setup` to get them; until then the sandbox
  you have goes on working. One difference shows: a CSS selector in BeautifulSoup no
  longer finds what is inside an HTML `<template>`, as in a browser.

### Fixed

- **`mindfork sandbox setup` updates the packages of a sandbox you already have.** It
  skipped every package whose folder was there, whatever its version, so a version a
  release moved never reached an installed sandbox, and `--force` unpacked the new one
  over the old one's files. It now compares versions, downloads only what changed and
  removes the old version first.

### Data

- **No data upgrade.** Nothing new is stored: the settings stay at schema 7 and the
  chats at 9, and the search index is not rebuilt. Only the sandbox's own folder,
  `sandbox/` in the data folder, changes, and only when you run `mindfork sandbox setup`.
- **Going back to 0.32.2 needs no backup restored.** This was checked with the
  published 0.32.2 on one data folder. 0.32.2 runs Python in the sandbox this version
  sets up, and this version in 0.32.2's. If you run `mindfork sandbox setup` with
  0.32.2, it puts the old Python back beside the newer packages, and that works too.

### Security

- **Known vulnerabilities closed in the sandbox's packages**: 22 in pypdf, 4 in
  soupsieve, 3 in urllib3, and a root certificate certifi has since dropped. Most let
  a crafted file or page take up time or memory. Run `mindfork sandbox setup` to get
  the fixes.

## [0.32.2] — 2026-12-21

**A greeting chat on Gemma 3, and `Ctrl+U` on the newer clouds.** A profile with a
greeting got an error on every message on Gemma 3, and `Ctrl+U` failed on Gemini and
Claude in an empty chat and when your last message had no reply. All of these work now,
and every other model answers as before. Nothing is migrated, and going back to 0.32.1
needs no backup restored.

### Fixed

- **A profile with a greeting works on Gemma 3.** A chat that opens with the
  assistant's greeting got an error on every message on Gemma 3, whose chat template
  refuses a conversation that starts with the model. The greeting now goes to the model
  beside the profile's instructions, and every other model answers as before.
- **A chat on Gemma 3 no longer gets stuck after a failed reply.** When a reply failed
  before its first word, the next message stood right after the unanswered one, and
  Gemma 3 refused the two in a row, each time leaving one more. They now go as one.
- **`Ctrl+U` when your last message has no reply yet.** Gemini and Claude 4.6 or later
  answered it with an error, Claude 4.5 with nothing, and a local model handed your own
  message back. It now writes your next message everywhere. In a chat that is only one
  unanswered message, it says the message is waiting for a reply and names `/regen`.
- **`Ctrl+U` in an empty chat** — no greeting, nothing written yet — failed on Gemini
  and Claude, and on Gemma 3 lost the persona it writes as. It now writes your opening
  line, continuing what you have typed.

### Data

- **No data upgrade.** Nothing new is stored: the settings stay at schema 7 and the
  chats at 9, and the search index is not rebuilt. What changed is only how a request is
  put together from what is stored.
- **Going back to 0.32.1 needs no backup restored.** This was checked with the
  published 0.32.1 on one data folder, on Gemma 3. In a chat that opens with a greeting,
  0.32.1 showed the template's error, and the message stayed without a reply. 0.32.2 then
  answered the next message in the same chat. 0.32.1 opened what 0.32.2 wrote with
  every message and wrote nothing, and both versions print the same counts and
  fingerprint.
- **A translation of your own** in `data/locales/` that overrides
  `prompt.impersonation.opening` needs that key renamed to `prompt.first_message`. Under
  the old name it now overrides nothing, and the log says so at start.

## [0.32.1] — 2026-12-20

**`/continue` is no longer offered on Gemini.** Google's API stopped resuming a cut
reply, so on Gemini the command ended in an error. Now nothing offers it there, and
`/continue` says so and names `/regen`. The new `gemini-helium` was checked with the app
and needs nothing else. Nothing is migrated, and going back to 0.32.0 needs no backup
restored.

### Fixed

- **`/continue` is no longer offered on Gemini.** Google's API stopped resuming a cut
  reply: every current Gemini, `gemini-helium` and Gemini 4 among them, answers the
  request with an error, directly and through OpenRouter alike. The note under a reply
  cut on Gemini no longer names `/continue`, and `/continue` itself says it cannot
  resume there and names `/regen`.

### Data

- **No data upgrade.** Nothing new is stored: the settings stay at schema 7 and the
  chats at 9, and the search index is not rebuilt.
- **Going back to 0.32.0 needs no backup restored.** This was checked with the
  published 0.32.0 on one data folder. A Gemini reply this version cut and stored opens
  in 0.32.0 with every message, and nothing is written. Both versions print the same
  counts and fingerprint. 0.32.0's own `/continue` on that reply still ends in Gemini's
  error, and writes nothing either.

## [0.32.0] — 2026-12-19

**Commands complete while you type them.** `/` opens the list of commands over the
input box, and what a command names is completed the same way: the chat's files, your
profiles, the messages, the stories, and paths on your disk a folder at a time. The
settings complete a path too, and store it with its `~` written out. A chat's file is
read in the feed and saved to disk, and a story is read and saved as one text. Nothing
is migrated, and going back to 0.31.0 needs no backup restored.

### Added

- **A command completes while you type it.** `/` in the message box opens the list of
  commands over it, with what each does, and the rest of the highlighted one stands
  after the cursor. Typing narrows it, `↑`/`↓` choose, and `Enter` writes the command
  out; the next `Enter` runs it. `Tab` completes too and never runs anything, `Esc`
  closes the list. Subcommands are completed the same way (`/file`, `/project`,
  `/tasks stop`). A command is also found by a part of its name, with a letter left out,
  by a word of its description in your language, and with the Russian layout left on. A
  command typed whole runs on one press, as before. A word that is no command says so
  before it is sent to the model.
- **What a command names is completed too.** After `/file view`, `/file remove` and the
  like the list shows the chat's files with their numbers; after `/new` your profiles,
  after `/fork` and `/edit` the messages, which are found by a word in them as well; the
  same for stories, the sources of the knowledge base, impersonation profiles, branches,
  pictures not sent yet and sub-agents at work. `Enter` writes the name out and the next
  one runs the command, so what `/file remove` is about to take stands in front of you.
- **Paths on your disk are completed, folder by folder.** After `/file attach`,
  `/image attach`, `/rag add` and `/project attach`, and for the place `/file save`,
  `/story save` and `/export` write to, the list shows what a folder has for the command:
  pictures for an image, folders for a project, sizes beside the files. Choosing a folder
  goes into it; a folder that is not there is said before you press `Enter`. Network paths
  (`\\server\…`) are not looked into while you type.
- **`~` is your home folder** in every command that takes a path.
- **A file of the chat is read in the feed, and saved to disk.** `/file view <name|#N>`
  shows its text from the first line — markdown rendered, code highlighted — as a block
  that is not part of the conversation and goes when the chat is opened again.
  `/file save <name|#N> [path]` writes any of the chat's files out, a chapter of a story
  included; with no path it goes into the folder the app was started in. A file that is
  already there is never overwritten.
- **A story as one text.** `/story` lists the stories written in the chat, `/story view`
  shows one whole in the feed, `/story save [path]` writes it to one `.md` under its
  title, every chapter word for word. It works for stories already written, for one that
  is not finished yet, and after its chapters were taken out of the chat. The assistant
  knows the commands and names them when you ask for the whole story.
- **Paths are completed in the settings too.** A field that holds a model, a projector, a
  `llama-server` binary, Python, the file tools' folder, an MCP server's command or the
  file to import servers from shows a list under its editor: the GGUF models of a folder
  (a split model once, with how many of its parts are there), the programs, the `.json`
  files, and the folders on the way. `Tab` writes the highlighted row, `Enter` writes it
  while the path is not finished and saves it once it is, `Esc` closes the list. An empty
  field starts from the folder of the setting next to it, your home folder and the drives;
  a name nothing in the folder is called is said so before it is saved.

### Changed

- **A path saved in the settings has its `~` written out**, and the quotes it was pasted
  in are dropped: `~/models/x.gguf` is stored as the full path, which `llama-server`,
  Python and an MCP server all understand. Before, the `~` was kept and nothing read it.
- **Sizes past a gigabyte are shown in GB** — `4.6 GB` rather than `4737.3 MB` — in the
  chat's files and the completion lists.
- **A part of a profile's name is completed before it is acted on.** `/new wri`,
  `/profile delete wri`, `/impersonation use` and `/impersonation delete` took the part at
  once; now the first `Enter` writes the name out and the second runs the command.

### Fixed

- **A file with two spaces in a row in its name can be attached.** `/file attach`,
  `/image attach`, `/project attach` and `/rag add|remove` read the path with one of them
  lost and answered that there is no such file.
- **The answer to `/file list`, and a `/file` command's refusal, are seen wherever the
  feed stands.** They were written at the feed's end, out of sight of someone who had
  scrolled up to read.

### Data

- **No data upgrade.** The settings stay at schema 7 and the chats at 9, and the search
  index is not rebuilt. Nothing new is stored: the completion lists keep nothing, and a
  file or a story shown in the feed is not saved with the chat.
- **A path saved in the settings now holds the full path** where it was typed with `~`.
  A path an earlier version saved with `~` is shown and kept as it is until the field is
  saved again.
- **Going back to 0.31.0 needs no backup restored.** This was checked with the published
  0.31.0 and this version, taking turns on one data folder: this version opens a `~`
  path 0.31.0 saved without writing anything, and 0.31.0 reads the full path this
  version saved and shows it, again without writing anything.

## [0.31.0] — 2026-12-15

**A message is corrected where it stands.** `/edit N` opens a message's text in the
input box, and `Enter` keeps the change: nothing under the message is removed and no
branch is made. `mindfork import` now refuses a file that puts the text under
`content`, where it used to store every message empty. The JSON parser is updated
past an advisory that let a crafted reply close the app. Nothing is migrated, and
going back to 0.30.0 needs no backup restored.

### Added

- **`/edit N` corrects a message where it stands.** The message's text opens in the
  input box, which becomes its editor: `Enter` keeps the change, `Esc` gives the box
  back as it was, the text you were typing and its undo history included. Nothing under
  the message is removed and no branch is made. `/edit` alone lists the messages, and
  `↑` in an empty box opens your last one. Both your messages and the assistant's
  replies can be edited; a reply that called tools edits its last part with text. An
  edited message says *edited* on its header, and the old text is not kept. When the
  message you edited already has a reply, the note says so: `Ctrl+R` writes the reply
  again for the new text.

### Fixed

- **`mindfork import` refuses a message without text instead of storing it empty.**
  A file whose messages put their text under `content` — as OpenAI's chat format
  does — imported every message empty, and the command still said *Import
  complete*. Such a file is now refused before anything is written, with the chat
  and the message named and a note that this format calls the field `text`. A
  message with `"text": ""` is still imported, and files made by `/export json`
  are not affected.

### Data

- **No data upgrade.** The settings stay at schema 7 and the chats at 9, and the
  search index is not rebuilt.
- **One new field**: `edited_at` on a message of a chat, the time its text was last
  edited. It is written only for an edited message, so a chat with no edited message
  is stored as before.
- **Going back to 0.30.0 needs no backup restored.** This was checked with the
  published 0.30.0 and this version, taking turns on one data folder:
  - 0.30.0 opens a chat with an edited message and shows the new text, without the
    *edited* mark. Its search finds the new text and not the old, from the index this
    version updated.
  - Opening and reading the chat writes nothing. The first time 0.30.0 saves that
    chat — one letter typed in its input box is enough — it drops the mark, and this
    version then shows the message unmarked. The edited text stays.
  - Each version restores the other's backups with no warning, the mark included.

### Security

- **The JSON parser is updated** (`serde_json` 1.0.157), past three advisories
  published after 0.30.0. One of them applied to mindfork: RUSTSEC-2026-0650. A JSON
  text that nests serde_json's private raw-value key could get past the parser's depth
  limit and overflow the stack, which ends the program at once, without the usual
  restoring of the terminal. mindfork reads JSON from the providers, MCP servers, the
  messenger and the files you import, so any of them could have closed it this way. The
  other two, RUSTSEC-2026-0649 (a raw value read from a map) and RUSTSEC-2026-0659 (a
  map with `bool` keys), describe code mindfork does not have. `serde` 1.0.229, which
  the build used, was withdrawn by its authors and is replaced by 1.0.230.

## [0.30.0] — 2026-12-03

**The search finds what was said, and a diagram no longer closes the app.** A search by
content leaves out what the assistant's tools returned, so a note it reads in every chat
no longer makes every chat a match; a new setting brings tool results back. A reply with
a flowchart whose box holds only a slash used to make mindfork exit as soon as it was
shown. Nothing is migrated, and going back to 0.29.0 needs no backup restored.

### Added

- **Search in tool results** (*Settings → Interface → Behavior*, off by default). With
  it on, the search by content — the chat list's filter, `Ctrl+G` and `/search` — also
  finds what the assistant's tools returned: a note it read, a page it fetched. Such a
  match opens on the reply that called the tool, where until now it opened the chat at
  its end.

### Changed

- **The search by content finds what was said, not what a tool returned.** A note the
  assistant reads in every chat made every chat a match for any word in that note. Now
  such text is left out unless *Search in tool results* is on. The assistant's thoughts
  were never searched, and its own searches still read tool results.

### Fixed

- **A diagram with a box holding only a slash no longer closes the app.** A mermaid
  flowchart with a box such as `A[/]` or `B[\]` made mindfork exit with an error as
  soon as the chat holding it was shown — at the start too, since the last chat opens
  by itself. The box is now drawn with its slash in it. The fix is the diagram
  library's, `mermaid-text` 0.58.0.

### Data

- **No data upgrade.** The settings stay at schema 7 and the chats at 9. The search
  index (`cache.db`) stays at its schema 3 and is not rebuilt.
- **A new setting**, `interface.search_tool_results`; a file without it reads as off,
  so after the update a search leaves tool results out until you turn it on.
- **Going back to 0.29.0 needs no backup restored.** This was checked with the
  published 0.29.0 and this version, taking turns on one data folder:
  - 0.29.0 starts, leaves the setting in the file, and searches tool results whatever
    it says, as before.
  - The setting is dropped from `settings.json` the first time 0.29.0 saves its
    settings, and this version then reads it as off.
  - Each version restores the other's backups, with no warning, and each uses the
    search index the other built.

## [0.29.0] — 2026-11-30

**MCP servers: you see what changed in a tool before you approve it, and an edit
restarts one server.** When an update changes a tool, only that tool is held, and a
window shows what changed in its text before you confirm. Editing one server no longer
restarts the others. What a tool returns reaches the model whole, and a server that
fails to start says why. Nothing is migrated, and going back to 0.28.2 needs no backup
restored.

### Added

- **A changed MCP tool is shown before you approve it.** Enter on a server whose tools
  are held opens a window with the changes marked in each tool's text — added words
  underlined, removed ones struck out, its arguments line by line — and Enter there
  confirms; until now a changed catalog could only be approved without seeing it.

### Changed

- **An MCP server update holds only the tools it changed, and says which.** When a
  server's tool catalog changed after an update, all of its tools stopped until you
  confirmed the new catalog — blind, with nothing saying what had changed. Now a tool
  whose description or arguments changed is held until you confirm, the server's row
  names it and the panel says how it changed, and the server's other tools keep
  working. A tool the update only adds is not held: it stays off in your profiles until
  you switch it on, where its description is shown. A change of the schema's dialect
  identifier alone no longer counts as a change.

### Fixed

- **Editing one MCP server leaves the others running.** Any change in the Plugins
  settings — one server's command, a variable, a stored secret, a timeout — used to
  restart every server, and a tool call running on another one for more than a few
  seconds was cut off. Now only the server whose launch changed is restarted; a new
  call timeout or result limit takes effect without a restart at all, and a server that
  is down stays down until you reconnect or edit it.
- **What an MCP tool returns reaches the model whole.** A file's contents returned as an
  embedded resource, a link to a resource, and a result given only as structured data
  used to arrive as `[resource content omitted]`, `[resource_link content omitted]` or
  nothing at all, so the model answered with the placeholders. It now gets the text
  under its address, the link's address and name, and the data as JSON.
- **A tool that asks for your input says why it cannot.** When an MCP server asked
  mindfork a question in the middle of a call, the model was told "method not found"
  and took the tool for missing; the error now says mindfork cannot ask you for input
  there and that calling again will not help.
- **An MCP server that fails to start says why.** Its row in the Plugins settings used
  to read "connection closed by the server"; it now ends with the line the server
  printed as it died — a missing token, a package that does not exist — and the last
  lines it printed go to the log. A server printing non-UTF-8 or long non-Latin lines
  on stderr can no longer stall.

### Data

- **The approved MCP catalogs are kept in `mcp/`** in the data directory, one file per
  server, and backups include them. Nothing existing is migrated: the settings stay at
  schema 7 and the chats at 9. A server approved before this version keeps its old
  check until its catalog is next seen unchanged, and its text is recorded then. If the
  catalog has changed by then, all of the server's tools are held, and the window shows
  their text as it is now.
- **Going back to 0.28.2 needs no backup restored.** This was checked with the published
  0.28.2 and this version, taking turns on one data folder. 0.28.2 does not read `mcp/`
  and checks a server's whole catalog, as it always did. It takes a catalog this
  version approved, added tools included, and holds all of a server's tools when one of
  them has changed and you have not confirmed it.
- **A change confirmed in 0.28.2 is held once more by this version**, because 0.28.2
  does not update the text kept in `mcp/`. The window shows that change; confirm it
  there.
- **Backups restore in both directions**, with no warning. 0.28.2 restores a backup made
  by this version with its `mcp/`. A backup made by 0.28.2 has no `mcp/`, so restoring
  one with this version removes the folder — the copy made before the restore keeps it
  — and the servers are recorded again as above.

## [0.28.2] — 2026-11-25

**A backup keeps every file's time to the second.** A restore dated each file from the
zip's old DOS field, local time in two-second steps, so a backup restored in another
time zone moved every file by the difference. Every entry of a backup now also carries
the exact time in UTC. The URL parser is updated past a security advisory that did not
reach the app. Nothing is migrated, and going back to 0.28.1 needs no backup restored.

### Fixed

- **A backup keeps every file's time to the second.** A restore gave each file the
  date its archive entry kept in the zip's old DOS field — local time, rounded down to
  an even second — so a backup restored in another time zone moved every file by the
  difference. The exact UTC time is now kept in every entry, the big ones included
  (`zip` 9.8.2). Backups made by 0.25.0–0.28.1 restore as they did.

### Data

- **A backup's entries carry one more field, and nothing is migrated**: the extended
  timestamp (`UT`), the file's time in UTC, in each entry's local and central header.
  The settings stay at schema 7 and the chats at 9.
- **Going back to 0.28.1 needs no backup restored.** This was checked with 0.28.1,
  built from its tag, on a copy of a 324 MB data folder. 0.28.1 reads an encrypted
  backup made by this version with the same counts and fingerprint, and restores it with
  every file's time to the second, in another time zone too. This version restores a
  backup made by 0.28.1 as before, from the DOS date.

### Security

- **The URL parser the network requests use is updated** (`url` 2.5.9), past
  RUSTSEC-2026-0592: asking a deeply nested `blob:` URL for its origin could overflow
  the stack and end the program. Neither mindfork nor the HTTP client it uses ever
  asks a URL for its origin, so it was not affected.

## [0.28.1] — 2026-11-21

**Gemini 4 and Gemma 4 think as they are asked to, and a reply Gemini throws away is
told.** The Gemini mode asked every model after Gemini 3 in the terms of Gemini 2.5:
Gemma 4 refused them, so every turn with thoughts on ended in an error, and Gemini 4
went on thinking at length where a turn asked it not to. Gemini's earlier replies now
go back to it with their reasoning signatures, and a reply it discards as malformed
leaves a note in the feed instead of an empty turn. One field is added to a chat file;
nothing is migrated, and going back to 0.28.0 needs no backup restored.

### Fixed

- **Gemini 4 and Gemma 4 are asked to think in the terms they take.** In the Gemini
  mode every model newer than Gemini 3 was sent the thinking budget of Gemini 2.5: the
  four Gemini 4 models took it as an old setting, so a muted turn such as the title
  still thought at length, and Gemma 4 refused it, so every turn with thoughts on
  ended in an error. Every model after 2.5 is now asked in thinking levels, and a
  level a model does not have is asked again as one it does.
- **Gemini gets its earlier replies back with their reasoning signatures.** Gemini
  signs a reply's reasoning, and Google recommends sending the signature back with
  the conversation, because the reasoning can suffer without it. A reply without tool
  calls lost its signature. It is now kept in the chat and sent with every later turn.
- **A reply Gemini throws away as malformed is told, not a silent empty turn.** Gemini
  can think a reply through and then discard it as malformed (`MALFORMED_RESPONSE`),
  sending no text. The turn ended with nothing on screen and no reason given, and its
  thoughts were gone after a restart. Now the feed says what happened and that
  `Ctrl+R` generates it again, and the thoughts stay in the chat.

### Data

- **One field is new, and nothing is migrated**: `thought_signature` on an assistant
  message of a chat, the signature of a Gemini reply. The settings stay at schema 7 and
  the chats at 9.
- **Going back to 0.28.0 needs no backup restored.** This was checked with the
  published 0.28.0 on a chat this version had written with Gemini, a signed reply in
  it. 0.28.0 opens it with every message and changes nothing in the data. A reply from
  0.28.0 saves the chat without the signature, every earlier message otherwise as it
  was. This version then answers in that chat as before. `mindfork stats` prints the
  same counts and fingerprint from both versions.

## [0.28.0] — 2026-11-20

**Branches: go back to any message and keep what followed.** `/fork N` continues a
conversation from message N and keeps the rest as a branch of the same chat;
`Ctrl+R` and `Ctrl+E` keep what they replace the same way. A message with other
variants says so on its header, `‹2/3› #11`, and `‹`/`›` switch between them.
Every message shows its number.

The conversation also stays where you are reading. A resize, a reply arriving in the
background, a `chat://` reference followed and `Esc` back no longer move you. The
chats move to schema 9: going back to 0.27.0 means restoring the backup made before
the step.

### Added

- **Messages are numbered.** Every message of a conversation shows its number, `#12`,
  at the right end of its header — the last one is the count the chat list shows for
  the chat, and `/copy last N` counts the same messages. The number is not part of the
  text: a selection does not take it and a copy does not hold it. The model's name
  beside the assistant's header gives way to it in a narrow window.
- **Branches: continue a conversation from any message.** `/fork N` goes back to
  message N and keeps what followed as a branch of the same chat — nothing is lost and
  nothing is copied. At a reply of the assistant the conversation continues after it;
  at your own message its text returns to the box, to be written again. `/fork` alone
  lists the messages to pick from.
- **Switch between branches.** A message that has other variants shows which one it
  is before its number, `‹2/3› #11`. `/branch N K` switches message N to variant K,
  `/branch` alone lists every branch, and with the mouse a click on `‹` or `›` goes to
  the neighbouring variant. Coming back to a branch restores the conversation as you
  left it. The conversation stays where you are looking: the message you switch does
  not move while it is on the screen, so the variants can be clicked through.
- **A click on a message's number writes it into `/fork` or `/branch`** when one of
  them is in the box, and nothing runs until `Enter`.
- The assistant reads the conversation in front of you: a branch you left is not in
  its request and not in what its tools find. What it did outside the conversation —
  notes, files, changes to your project — stays as it is.
- **The assistant can read a branch when you ask it to.** A new optional tool,
  `branch_read`, lists a chat's branches and reads one — "compare this with what you
  answered before I regenerated". It is **off by default**, a switch among the
  profile's tools (Settings → Profiles → *Conversation control*), because a branch is
  also a reply you had regenerated or an exchange you took back; the switch says so.
  With it on, the assistant is also told when a conversation it reads has branches;
  with it off, it is told nothing about them. With the tools for other conversations
  on, it reads another chat's branches too.
- **The assistant can search a chat's branches when you ask it to.** A second
  optional tool, `branch_search`, finds the branch that says a word — "which earlier
  variant mentioned the harbour master?" — where the list of branches shows only
  each one's first line. It is **off by default**, a switch of its own beside
  `branch_read`, for the same reason. It searches the branches of one conversation
  and never the conversation in front of you; the assistant's other searches still
  find nothing in a branch.
- **Your own search can find what is in a branch.** A new setting, **Search in
  parked branches** (Settings → Interface → Behavior), **off by default**. With it
  on, the search by content — the chat list's filter, `Ctrl+G`, `/search` — also
  finds messages in a chat's branches: a reply you regenerated, an exchange you took
  back, what followed a message you forked at. Such a match is shown under its chat
  as a branch, named as `/branch` names it (`6/1`). `Enter` opens the chat where that
  branch leaves the conversation and says which branch holds the match — nothing is
  switched; `/branch 6 1` brings it in front of you. The search index (`cache.db`)
  is rebuilt once at the first start, by itself.
- **`mindfork stats` counts the messages kept in branches**, on a line of its own, and
  `--compare` tells a fork from a loss: a copy where you forked and went another way is
  *ahead*, a copy missing a branch is behind by what the branch held. A copy with no
  branches keeps the fingerprint it had.

### Changed

- **A `chat://` reference opens the conversation at its beginning**, where it opened at
  its end. **`Esc` returns to the place you followed it from** — the reference is on
  the screen where you left it, not somewhere above the last message.
- **A finished sub-agent transcript opens at its beginning**: the persona and the
  instruction first. A running one still opens at its end and follows it.
- A greeting swapped with `/greeting` is shown from its first line.
- **A search result opens with its match on the screen.** In a message longer than the
  window the conversation used to open at the message's first line, with the word you
  searched for somewhere below.
- **`Ctrl+R` keeps the reply it replaces.** A regenerated reply is a new variant of
  the same message — `‹2/2›` on its header — and `‹` brings the previous one back;
  `/branch` lists them all. Before, the old reply went into an archive in the chat's
  file that nothing in the app could show or return.
- **`Ctrl+E` keeps the exchange it takes back**, as a branch of the chat. Your text
  still returns to the input box, and a note under the conversation names the command
  that returns to the exchange.
- The setting that asks before these two keys is now *Confirm regenerate / take back*
  (it is still off by default), and its questions say what is kept.
- **Self-reflection reads the same signals from the branches**: a reply regenerated and
  an exchange taken back still tell it that a reply did not land. A reply you went back
  to is no longer counted as one.

### Fixed

- **What arrives in the open conversation by itself no longer takes your place.** A
  background run's result, a follow-up, a message from the messenger, and the reply
  the assistant starts on any of them used to scroll the conversation to its end
  wherever you were reading, close the search in it and the open list, and reset the
  input box: the cursor jumped to the end and `Ctrl+Z` forgot what you had typed. Now
  the conversation moves only if you are at its end, and the rest is left alone.
- Switching a variant, regenerating a reply or taking an exchange back no longer
  resets the cursor and the undo history of the text you are typing.
- **Resizing the window no longer loses your place.** Scrolled into the middle of a
  conversation, a resize — or `Ctrl+T`, `Ctrl+O`, a theme — used to leave you on some
  other message, because the lines above were wrapped anew. The line at the top of the
  window now stays there, through any number of resizes.

### Data

- **Chat files move to schema 9** for the branches a chat may now hold. Without the
  step, 0.27.0 would open such a chat and show its conversation, then drop its branches
  the first time it saved the file. With the version stamped it refuses the data as a
  newer version's instead. The step changes nothing in a file but its version, and the
  start backs every chat up first (`backups/pre-migrate-….zip`), as for every step.
- **Replies regenerated and exchanges taken back before this version stay where they
  were**, in the chat file's archive, which the app does not show. They do not become
  branches.
- **A new setting**, `interface.search_parked_branches`; a file without it reads as off.
  **The search index** (`cache.db`) moves to its schema 3. It is derived data, rebuilt by
  itself at the first start — and by 0.27.0 again if you go back.
- **Going back to 0.27.0 means restoring the backup made before the step.** This was
  checked with the published 0.27.0, on data it had written itself: two chats, beside
  the sample chat files of every earlier schema.
  - This version starts on it and stamps all nine chat files 9, making one
    `pre-migrate-….zip`. `mindfork stats` prints the same counts and fingerprint as
    before the step.
  - After a fork, 0.27.0 stops at start with *"Data (…) was created by a newer version
    of mindfork (schema 9, supported 8)"*, naming a chat file, and changes nothing in
    the data.
  - 0.27.0 restores the pre-migration backup with no warning, in place or into an empty
    folder, and starts on it. What you wrote since, branches included, is not in it.

## [0.27.0] — 2026-11-16

**The mouse works on every screen.** The app now takes the mouse itself:
- the wheel scrolls whatever is under the pointer;
- a click selects a row or opens a tab, a double click does what `Enter` does;
- a drag selects text. In the conversation the copy is what you see: no coloured bar,
  no markdown, a wrapped paragraph as one line.

`Ctrl+C` and `Ctrl+X` work in every text field, and `Ctrl+W` is gone. A click on a
block's `▸`/`▾` pill folds that block alone, and the chat remembers it. `/copy first N`
and `/copy last N` copy part of a conversation. Two new things are stored, the *Mouse*
setting and the blocks you folded; going back to 0.26.4 needs no backup restored.

### Added

- **The app holds the mouse**, and a *Mouse* setting (Settings → Interface
  → Behavior) says so: `app`, the default — the wheel scrolls the conversation, a drag
  selects, a click follows a `chat://` link — while your terminal's own selection is a
  modifier away (`Shift` in most terminals, `Option` in iTerm2, `Fn` in Terminal.app);
  `terminal` leaves the mouse with the terminal, for one without such a modifier (VS
  Code on macOS) or a screen reader. The legacy terminal mode keeps the mouse with the
  terminal.
- **Select text in the conversation with the mouse**: drag
  to select, double-click for a word, triple-click for the line; hold the drag above or
  below the conversation and it scrolls. `Ctrl+C` copies what you see — without the
  coloured bar on the left or the padding, a wrapped paragraph as one line, formatted
  text without its markdown, a quote without its `>` and a tool card or the thinking
  without the lines along their edge. The message box gets the same double and triple click, and
  a drag past its edge scrolls a long draft. Nothing is selectable in the conversation
  while the assistant answers.
- **The mouse works on every screen** — the chat list, settings, the self-model, the
  search results, the tasks, the notes, the changes and the help: the wheel scrolls
  whatever is under the pointer, keeping a selected row in view rather than moving it;
  a click selects a row or opens a tab, a double click does what `Enter` does; text fields take
  clicks, drags and double and triple clicks like the message box. The popups over the
  chat — the link, emoji, spelling and profile pickers, the conversation's search bar —
  take it too. In text you only read — the help, an opened note, a diff, a version of
  the self-model — a drag selects what is shown and `Ctrl+C` copies it.
- **`Ctrl+C` and `Ctrl+X` work in every text field** — renaming a chat, the settings'
  editors, search and model filter, the self-model's and the notes' editors and the
  notes' search, the conversation's search bar — where a selection could be made but
  not copied. On a screen without the chat's status bar the outcome shows at the right
  end of the bottom row. A key field copies nothing.
- **Fold one block at a time with the mouse**: a click on the `▸`/`▾` pill of the
  thinking, a tool call or the summary of earlier messages folds or unfolds that block
  alone, and the chat remembers it. `Ctrl+T` and `Ctrl+O` still fold every block of
  their kind. An expanded tool call now ends its header on a `▾ details` pill to click.
- **`/copy first N` and `/copy last N` copy part of a conversation**: the first or the
  last N messages as the conversation shows them (one without N), in the format of the
  whole copy but without the chat's title. The status bar says how many were copied.

### Changed

- **A copy of a conversation labels each reply once.** A reply the assistant built over
  several rounds of tool calls used to copy as two or three `Assistant:` blocks; it now
  copies as the one reply the conversation shows — in `F5`, `/copy` and a Markdown
  `/export` alike.
- **A copy says how it went on the status bar** for a few seconds — copied, copied
  through your terminal (OSC 52) over SSH, too big, failed — instead of a line in the
  conversation, which scrolled it and could split a reply being written. A plain copy
  now says "copied" too.
- **`Ctrl+C` leaves the selection in the message box selected**, as text fields usually
  do; moving the cursor or typing ends it.
- **A click on a `chat://` link follows it when the button is released**, so a drag that
  starts on a link no longer opens it.
- **With the mouse given to the app, only clicks and drags are reported** — no longer
  every movement of the pointer.

### Removed

- **`Ctrl+W`, `/mouse` and the `mouse:` light on the status bar.** There is no mouse
  mode to switch any more: the setting decides, and `Ctrl+W` is also the key a browser
  tab closes the tab on. The status bar's hints get the space back.

### Fixed

- **The screen no longer freezes while the mouse moves** with the app holding it (the
  `Ctrl+W` scroll mode of earlier versions).
  When the terminal delivered two mouse reports at once — common over SSH, or in a long
  chat — the app took them for the start of a paste and waited for the mouse to stop:
  a wheel spin or a drag drew nothing until then, and a key typed meanwhile appeared
  about half a second late. Moving the mouse without a button pressed no longer redraws
  the screen at all.
- **The chat no longer jumps a row when a copy says "copied"**, nor at the start and
  end of a reply or when background work begins. Where the key hints just fitted on the
  status bar's one row, any of these took the bar to a second row and moved the message
  box and the whole conversation up and back down a few seconds later. The bar now keeps
  its height, and the least needed hint steps aside meanwhile (`F1` lists them all).

### Data

- **No data upgrade.** The settings stay at schema 7 and the chats at 8, and nothing is
  migrated at the first start.
- **Two fields are new**: the settings' `interface.mouse` and a chat's
  `feed_view.flipped`, the blocks folded by a click.
- **Going back to 0.26.4 needs no backup restored.** This was checked with 0.26.4 built
  from its tag, on data this version wrote. It starts and opens the chat.
  - The *Mouse* setting is dropped from `settings.json` at 0.26.4's first save, and this
    version then reads it as `app`.
  - The folded blocks stay in the chat file until 0.26.4 saves that chat, which forgets
    them.

## [0.26.4] — 2026-11-14

**What the companion learns about you goes into its notes, and a search no longer comes
back empty over one word.** With the self-model tools on, facts about you mostly went
into the companion's observations about itself; they now go into notes, and one already
filed as an observation is offered for merging into the note. Saving a note no longer
lists unrelated ones as duplicates, and a search of other conversations leaves out a
word found nowhere instead of finding nothing. Nothing in your data moves to a new
format.

### Changed

- **The companion files what it learns about you as notes, not as its own observations.**
  With the self-model tools on, a fact about you — a move, your work, a plan, a view —
  mostly went into the companion's observations about itself, where note search does
  not look by default and where it crowded out the companion's own history. Its rules
  now ask one question — would this still be true if the companion did not exist? — and
  send such facts to tagged notes, and observations keep what it understood about
  itself. Measured on two models: facts kept out of observations went from 2 and 13 of
  18 to 18 of 18. Notes saved earlier stay where they are.
- **A fact found filed among the companion's observations is folded into its note.**
  When a note is saved, observations holding the same fact are now listed beside the
  similar notes, and merging an observation into a note gives a note — before, a merge
  turned the note into an observation. A merge of observations stays an observation.
  Notes are written as statements that name who they are about ("Anna moved to Porto",
  not "Moved to Porto"), so a restated fact is recognised and the note still makes
  sense when read later.

### Fixed

- **A saved note or observation no longer lists unrelated ones as "a possible
  duplicate".** `note_save` and `add_insight` always showed the three nearest notes,
  however far: in one conversation every one of nine such items was on a merely
  neighbouring topic, under a hint to merge them. Now a note is shown only when it is
  close enough to be a repeat or a conflicting version of the same fact, and a real
  duplicate is no longer pushed out of the list by notes of the other kind.
- **Searching other conversations or the folded-away history no longer answers
  "nothing" because of one word.** Every word has to occur in one message, so a word
  that appears nowhere emptied the whole result. Such a word is now left out and
  named, and the rest is searched in the same call; when every word occurs but never
  together, the answer says how many messages each one has.
- **Two-letter words are searched** — `AI`, `C#` and the like, as whole words. They
  used to be ignored, so a query made only of them was refused.

### Data

- **No data upgrade.** No stored file changes shape: the settings stay at schema 7 and
  the chats at 8, nothing is migrated at the first start, and going back to 0.26.3
  needs no backup restored — checked with 0.26.3 built from its tag on notes this
  version wrote, an observation merged into a note included.

## [0.26.3] — 2026-11-13

**A picture pasted in Windows Terminal, and a token counter that holds on Gemini.**
Windows Terminal keeps `Ctrl+V` for its own text paste, so a copied picture never
reached the app; `Alt+V` now pastes it, in every terminal. A Gemini turn that thinks
no longer misstates its tokens, nor crashes a development build. Nothing in your data
moves to a new format.

### Added

- **`Alt+V` pastes the clipboard's image.** Windows Terminal keeps `Ctrl+V` for its
  own text paste, so a screenshot or a picture copied in an editor never reached the
  app and the key did nothing. `Alt+V` does what `/image paste` does, in every
  terminal and under any keyboard layout.

### Fixed

- **The help's line for `/profile system` says which conversations take the edit.** It
  said "applies to new conversations"; since 0.26.2 the ones not yet begun take it too,
  and it now names `/system` for a conversation already under way.
- **The token counter on a Gemini turn that thinks.** A development build crashed as
  soon as Gemini's thoughts came in more than one piece, and a release build showed a
  wrong count of the reply and a reasoning note several times too large. The counter
  now climbs with the reply, counts the thoughts as part of it, and shows the turn's
  real figures when it ends.

### Data

- **No data upgrade.** No stored file changes shape: the settings stay at schema 7 and
  the chats at 8, nothing is migrated at the first start, and going back to 0.26.2
  needs no backup restored — checked with 0.26.2 built from its tag on data this
  version wrote, a Gemini conversation and a picture pasted with `Alt+V` included.

## [0.26.2] — 2026-11-13

**A persona written into the settings reaches the chat you go back to.** The chat the
first start opens kept the default system message after you wrote a persona into the
profile, so its replies ignored it. A conversation you have not written in yet now
takes the profile's new text, and `/system` shows or changes the system message of one
already under way. Nothing in your data moves to a new format.

### Added

- **`/system` edits the open conversation's own system message.** Bare, it puts the
  text into the input box for editing; `/system <text>` replaces it, `/system reset`
  takes the profile's current one, `/system clear` removes it. The profile is left as
  it is.

### Fixed

- **A persona written into the settings now reaches the chat you go back to.** A
  conversation keeps its own copy of the profile's system message, and an edit
  reached only conversations created after it — so the chat a first start opens,
  still empty, answered by the default text and ignored the persona. A conversation
  you have not written in yet now takes the edit; one already under way keeps its
  text, and the settings row and `/profile system` say so, naming `/system reset`.

### Data

- **No data upgrade.** No stored file changes shape: the settings stay at schema 7 and
  the chats at 8, nothing is migrated at the first start, and going back to 0.26.1
  needs no backup restored — checked with the published 0.26.1 on data this version
  wrote, a conversation whose system message `/system clear` emptied included.

## [0.26.1] — 2026-11-12

**A cargo install keeps its data in your user folder.** `cargo install mindfork` now
puts a new data folder where the packages and the installer do, not among the
toolchain's programs in `~/.cargo/bin`; a folder already there stays in use. A build
with a Rust newer than 1.96 no longer prints a warning. Nothing in your data moves to
a new format.

### Changed

- **`cargo install mindfork` keeps the data in your user folder.** A fresh cargo
  install used to make its data folder beside the binary, in `~/.cargo/bin/data`, among
  the toolchain's programs, where `cargo uninstall` left it behind. It now uses the
  same folder as the packages and the installer: `%APPDATA%\mindfork-rs\data` on
  Windows, `~/.local/share/mindfork-rs` on Linux, `~/Library/Application
  Support/mindfork-rs` on a Mac. **A data folder already beside the binary stays in
  use** — nothing moves by itself; to move it, close mindfork and move the folder
  there ([install.md](docs/install.md) §1). A `defaults.json` beside the binary still
  decides, and `{"mode":"portable"}` in it keeps the data beside the binary.

### Fixed

- **`cargo install mindfork` with a Rust newer than 1.96 builds without a warning.**
  It printed one deprecation warning for mindfork's own code; nothing else changed.

### Data

- **No data upgrade.** No stored file changes shape: the settings stay at schema 7 and
  the chats at 8, nothing is migrated at the first start, and going back to 0.26.0
  needs no backup restored.
- **Going back to 0.26.0 on a cargo install whose data is in the user folder**: 0.26.0
  looks for it beside the binary and would start empty. A `defaults.json` beside the
  binary holding `{ "mode": "system" }` points 0.26.0 at the same folder — checked with
  the published 0.26.0.

## [0.26.0] — 2026-11-11

**The interface in a browser tab.** [mindfork.io/try/](https://mindfork.io/try/) runs
`mindfork demo` — the program itself, in an emulated PC, with scripted replies and no
model behind it — so the interface can be tried with nothing installed; the same demo
is one of this release's files. The app now starts on a system with no certificate
bundle, and the screenshots and the animation lost the lines across their bars. Nothing
in your data moves to a new format.

### Added

- **A release carries a demo for the browser.** `mindfork-webdemo.tar` is that
  release's `mindfork demo`, saved while running inside an x86 emulator that a web
  page restores in a tab: unpack it into an empty folder, serve the folder
  (`python -m http.server --directory <folder>`), open it and press **Start**. It is
  a demo of the interface with scripted replies, not a session with a real model.
- **The interface in a browser tab: [mindfork.io/try/](https://mindfork.io/try/).**
  The site runs that demo — the program itself in an emulated PC, with scripted
  replies and no model behind it; nothing to install, nothing you type leaving the
  tab. This is the first release that carries the demo: the page shows it once the
  release is published, and said it was on its way until then.

### Fixed

- **The demo's companion is English in the settings too.** `mindfork demo` showed
  Russian as the *Framework language* of a profile whose system message, notes and
  self-model are English; it now names the language the profile is in.
- **The screenshots and the animation: solid bars without lines across them.** The
  accent bar down a message and a scrollbar's thumb showed a thin line of the
  background between every two rows — in the README's pictures, on mindfork.io and
  in each release's animated demo. They are drawn whole now.
- **`install.sh` on Arch no longer installs onto a system it has not upgraded.** When
  ALSA's or OpenMP's library was missing, the script refreshed pacman's package lists
  and installed that one package — a partial upgrade, which Arch does not support and
  which can break what is installed on the day a library moves on. It now installs
  from the lists the system already has, and when that fails names the line that
  upgrades the system and installs the package: `sudo pacman -Syu alsa-lib`.
- **mindfork starts on a system with no CA certificates.** In a minimal container
  with no certificate bundle the app — `mindfork demo` included — ended at start
  with a panic about a TLS client. It now starts: a local server over plain HTTP
  works as before, and an HTTPS request fails when it is made, with a certificate
  error.

### Data

- **No data upgrade.** No stored file changes shape: the settings stay at schema 7 and
  the chats at 8, nothing is migrated at the first start, and going back to 0.25.0
  needs no backup restored.

## [0.25.0] — 2026-11-09

**Faster backups, and pictures pasted by name.** A backup and a restore now use every
core: on a 352 MB data folder a backup takes three seconds where it took eleven, and a
restore over existing data four where it took 35 — and the files in a backup keep their
dates. A pasted picture can be named by what it shows, a copied picture file can be
pasted, and the clipboard works on Wayland desktops. Nothing in your data moves to a new
format.

### Added

- **Pasted pictures can have names that say what they show.** With Settings → Images →
  *Name pasted images* on (it is off by default), the chat's model names a pasted
  picture by its content — `clipboard/sunset-lake.png` instead of `clipboard.png`. It
  costs one more look at the picture at the moment you paste it: about a second on a
  local server, a fraction of a cent in the cloud. A message sent right after the paste
  waits for the name, at most 10 seconds. `/image paste <name>` names a picture
  yourself, for free, with the setting on or off.
- **Every pasted picture in a chat has a name of its own.** A picture pasted after one
  already sent is `clipboard-2.png` rather than a second `clipboard.png`, so each can be
  named in `/file list` and given to the assistant's Python by name; `/image remove`
  also accepts a pasted picture's name without its `clipboard/` part.
- **A copied picture file can be pasted.** Copy a picture in Explorer, Finder or a
  Linux file manager, then `/image paste` (or `Ctrl+V` where the terminal passes it
  on): it is attached under its own name, as `/image attach <path>` would. Several
  copied pictures are attached together, up to the per-message limit; copied files
  that are not pictures are named and left out.

### Changed

- **Backups and restores are three to four times faster.** Packing and unpacking now
  use every core instead of one: on four cores a backup of a 110 MB data folder takes
  about a second instead of four and a half, and a restore over existing data two
  seconds instead of six. The archive is the same zip — older versions and 7-Zip open
  it as before.
- **A large database is compressed on every core.** It used to be compressed on one,
  and was most of a backup's time; now it is cut into pieces compressed side by side,
  encrypted the same way when there is a password, and the archive is the same zip any
  version and 7-Zip open. On a 352 MB data folder with a 285 MB database a backup
  takes three seconds where it took eleven, and a restore over existing data four
  where it took 35.
- **Backing up a large database no longer writes a copy of it to disk first.** The
  database is compacted in memory when it fits — at most 1 GB, and an eighth of the
  computer's memory — and packed from there; on a 352 MB data folder with a 285 MB
  database a backup took seven seconds instead of eleven.
- **Restoring a large database no longer rewrites it for nothing.** A backup already
  holds the database compacted, so a restore of one no longer compacts it again; on a
  352 MB data folder with a 285 MB database a restore into an empty folder took under
  a second instead of nine, and one over existing data twelve seconds instead of 35.
  Backups have held the database compacted since 0.9.5, so older versions' archives
  skip the step too; a database that has space to give back, as one packed by hand or
  by another tool may, is still compacted.
- **The backup's compression level and thread count are settings.** Settings → Data
  has *Compression level* (6 by default, where it was 9 — on real data 9 made no
  smaller archive and took a fifth longer) and *Threads* (0 — all cores; never more
  than the computer has). `mindfork backup -c` still overrides the level for one run;
  the copies the app makes before a restore and before a data upgrade use the setting.
- **The story settings no longer share a word with the chat's history.** In Russian
  the story engine's group, its rows, its tool labels in the feed and the `mindfork
  stats` labels said *istoriya*, the word the interface already uses for a
  conversation's history, so *Istoriya: chapter budget* read as a setting of the
  chat's history; they now say *rasskaz*, the everyday word for a written story. In
  English the group is *Story writing (experimental)*, beside *Image generation*; the
  *Story tools* toggle keeps its name.

### Fixed

- **Files in a backup keep their dates.** Every file in a backup archive was dated
  1980-01-01 — in 7-Zip and any other tool that shows it; now each carries its own
  modification time, and a restore gives the files their dates back. An archive made
  by an earlier version restores as before, its files dated at the restore.
- **The clipboard works on Wayland desktops.** On a session with no XWayland the app
  had no clipboard at all — no pasted picture, no local copy — and on KDE Plasma, sway,
  Hyprland and other wlroots desktops a picture copied by a Wayland app (a browser, a
  screenshot tool) could not be pasted even with XWayland running. GNOME was not
  affected. The app now talks
  to the Wayland clipboard directly, and falls back to the old way where the desktop
  offers no such access. Nothing new needs to be installed.
- **`/image paste` says when there is no clipboard to read**, instead of asking you
  to copy the image again: a session with no display (a pod's web terminal), GNOME
  with XWayland turned off, or a clipboard that fails to open, with the reason.
- **`/image paste` over SSH says why the clipboard is empty.** The clipboard the app
  reads there is the remote machine's, not the one you copied to; instead of asking
  you to copy the image again, the message now says so and points at `/image attach`
  with a copied file or an address.

### Data

- **No data upgrade.** Every file keeps its format — the settings at schema 7, the
  chats at 8 — so nothing is migrated at the first start, and going back to 0.24.0
  needs no backup restored.
- **Backups are the same zip as before.** Checked with the published 0.24.0: it reads
  (`mindfork stats`) and restores an archive this version made — with a password and
  without, its 49 MB database packed in pieces — and comes back with the same
  fingerprint and the same database rows; this version restores 0.24.0's archives the
  same way. 0.24.0 dates the restored files at the restore, as it always did. With a
  password, an archive's entry dates are now readable without it, as its entry names
  and sizes already were.
- `settings.json` gains `images.name_pasted` and a `backup` section (`compression`,
  `threads`). An addition: nothing is migrated. 0.24.0 starts on the file but does not
  keep them: when it next saves the settings they are gone, and back on this version
  they read as their defaults — off, level 6, every core.
- **A pasted picture's name** — `clipboard/sunset-lake.png`, `clipboard-2.png` — is
  stored in the chat file as any picture's name is; 0.24.0 reads a chat holding them
  and counts both pictures.
- **A database's tables are created in one transaction**, `data.db`'s and
  `cache.db`'s: on a slow disk a new database opens in about a hundredth of a second
  where it took a third, a failure partway leaves no half-made schema, and a newer
  version's database is refused with nothing written to it.

## [0.24.0] — 2026-11-08

**Stories.** The assistant can write a story with you, chapter by chapter. Give it your
sketches and it composes the story's canon — the world, its places, the characters with
their goals and secrets, the chapters — and nothing is written until you approve it in
your own words. Each chapter is written in the background, read as an editor would and
written again, and lands in the chat with a question for you. It is experimental and off
by default. The line-break key is now a setting, thinking turned off now reaches Claude,
and a restore no longer writes over the copy it is restoring.

### Added (experimental)

- **Stories written from the chat.** With Settings → Tools → *Stories (experimental)*
  on, attach your sketches of a story (`/file attach`) and ask the assistant to make a
  story of them: it composes the canon — the world's rules, the places, the characters
  with their goals and secrets, the style, the chapters — and stores it with
  `story_create`, which refuses a canon with a problem and names each one — a map with
  a place no way leads to, or none back from, among them. Nothing runs
  until you approve the canon, and every answer the story waits for — the canon, each
  chapter — is your own words: when the assistant calls `story_continue`, the app reads
  the messages you wrote since the question, never the assistant's summary of them, and
  a hedge or a question back approves nothing. The chapter is then written in the
  background and lands in the chat with its question. While a question waits, the
  assistant is reminded of it on every turn.
- **A chapter written, read and written again.** One writer — the chat's own model —
  drafts each chapter, reads it as its editor would (a conflict that goes slack, a secret
  spent too soon, a name used two ways, facts that disagree with an earlier chapter) and
  writes it again, up to 24 times, with the chapters you accepted before it in front of
  it. At its checkpoint you accept it, with wishes for the next chapter if you like, or
  ask for changes, and it is written once more with your notes. In a blind judging by
  three models this writer's stories were preferred to those of the engine the story
  tools were first built on, characters acting each scene out under a world that ruled on
  it, so that engine is not in the tools.
- **A story chapter written in the background.** Under Settings → Tools → *Stories
  (experimental)* — off by default — the story engine's runs go out as background tasks
  the way a background sub-agent's do: each takes the story from where it stands to its
  next pause on the chat's own model, takes a background slot, and lands in the chat.
  The chapter arrives as an attachment, and a task notification carries the question for
  you. A run is bounded by a time limit (6 hours) and the chapter's budget (6,000,000
  tokens; a dollar cap where the provider reports cost): a spent budget, or the model's
  context window, ends the chapter at its last version written. A run stopped, timed out
  or cut short by quitting says where it stopped and resumes there, but only when you
  ask: the assistant, woken by its notification, says where it stopped and asks you.
  `story_status` tells the assistant where each story of the chat stands.

### Added

- **The line-break key is a setting.** *Settings → Interface → Line break key*:
  `auto` (as before — the key your terminal can deliver), `Shift+Enter`, `Alt+Enter`,
  `Ctrl+Enter` or `Ctrl+J`. The chosen key is the one the input box and the editors
  name, and `Ctrl+Enter` breaks the line once chosen (otherwise it still sends). Over
  SSH from Windows Terminal the app used to name `Alt+Enter`, which Windows Terminal
  keeps for full screen: `Ctrl+Enter` or `Ctrl+J` work there, and `Shift+Enter`, which
  arrives there as a plain `Enter`, is marked as such in the setting. `Shift+Enter`,
  `Alt+Enter` and `Ctrl+J` keep breaking the line whatever is chosen.

### Fixed

- **Thinking off reaches Claude.** With thinking turned off, Claude Haiku 5.5, Sonnet
  5.5, Opus 5.5 and Fable 5.1 still thought before every answer: the request left the
  thinking field out, and the 5.5 generation thinks when it is absent. A turn with
  thinking off now asks for it off in the shape each model takes: Haiku 5.5 does not
  think at all, Sonnet 5.5 not before its answer, and Opus 5.5 and Fable 5.1, which
  always think, think at their lowest effort. The turns the app runs for itself — titles,
  summaries, a re-asked empty reply — are muted the same way.
- **A restore no longer writes over the copy it is restoring.** `restore` first saves the
  current data as `backups/pre-restore-<date>-<time>.zip`, named to the second. Restoring
  that copy within the second it was made gave the new copy the same name: it was written
  over the archive about to be unpacked, and the data the copy kept was lost. A name that
  is taken now gets `-2`, `-3` and so on, for every archive the app names itself.
- **A file in `chats/` that holds no chat no longer stops the start.** A valid JSON file
  there that is not a chat — `{}`, a list, a note saved into the folder — refused every
  start with *"Migrating … produced an unparseable result … This is a migration bug"*,
  and a list could crash it. Such a file is now skipped with a line in the log and left
  as it is, as a damaged chat file always was, and the start migrates the rest.

### Data

- **Chat files move to schema 8** for the record a story's run leaves in its chat:
  0.23.1 would skip a chat holding one without a word, and with the new version
  stamped it refuses the data as a newer version's instead. The step changes nothing
  in a file but its version, and the start backs every chat up first, as for every
  step.
- **Checked with the published 0.23.1.** On data this version wrote, it stops at start
  with *"Data (…) was created by a newer version of mindfork (schema 8, supported 7)"*,
  naming the chat file, and changes nothing. To go back, restore the backup made before
  the step (`backups/pre-migrate-….zip`) with 0.23.1: it restores it with no warning
  and reads every chat in it — what you wrote since is not in it. A backup this version
  makes is restored by 0.23.1 with a warning that names the chat files' schema 8, and
  then refused at start.
- **Backups carry stories.** A backup now packs `stories/`, where the story tools
  (experimental) keep each chat's stories, and its `manifest.json` records
  their format. Each story's call log, `story-logs/`, stays out, as `logs/` does: a
  restore neither packs nor clears it. `mindfork stats` counts the stories, counts one
  as deleted while its chat is, and compares two copies of a story by what each holds.
  Data without stories backs up, restores and keeps its fingerprint as before.
  **Going back to 0.23.x after writing stories:** restoring the pre-migration backup
  leaves `stories/` as it is, since 0.23.x does not know it, and that version's own
  backups leave it out. Back on this version, `mindfork stats` names such stories as
  under a chat the data holds no file of.
- `settings.json` gains `interface.newline_key` — `auto`, `shift_enter`, `alt_enter`,
  `ctrl_enter` or `ctrl_j`. An addition: nothing is migrated, and a value a version
  does not know reads as `auto` rather than costing the file. An older version starts
  on the file but does not keep the field: when it next saves the settings, the choice
  is gone and the key is `auto` again.

## [0.23.1] — 2026-10-31

**A backup says what it holds.** The backup made before a data upgrade no longer
warns the version before the upgrade against its own data: every backup now records
the format of the files it packs, not of the version that made it, and a warning that
is due names the files that are newer.

### Fixed

- **A false warning on the way back to the previous version.** Restoring the backup
  made before a data upgrade (`backups/pre-migrate-….zip`) with the version before the
  upgrade warned that the copy came from a newer version and might be refused — and
  then read every chat in it. Every backup now records the format of the data it holds
  rather than of the version that made it, so the version it is meant for restores it
  without a word. The same goes for `mindfork backup` run by a new version before its
  first start, and for the copy `restore` makes of data restored but not yet opened. A
  backup 0.23.0 already made still warns, harmlessly. When the warning is due, it now
  names the files that are newer and their format numbers.

### Data

- **A backup's `manifest.json` keeps its shape**: the same four format numbers, now
  those of the files it packs — for the chats, the newest of them — rather than of the
  version that wrote it. Nothing is migrated. Checked with the published 0.23.0 and
  0.22.0: 0.23.0 restores a backup this version made and starts on it, with the same
  chats; 0.22.0 restores the backup this version makes before upgrading 0.22.0's data
  with no warning and every chat in it — where the one 0.23.0 makes of the same data
  still warns.

## [0.23.0] — 2026-10-30

**Pictures.** The assistant can draw: ask for a picture, or for a change to one the
chat already has, and it is drawn by OpenAI, Gemini, xAI or one of OpenRouter's
picture models — whatever model you chat with, a local one included.
`/image generate` draws one for you, with no model in between, and a picture asked
for from Telegram comes back to the phone. It is off by default, since every picture
is paid for. Spoken replies no longer fall silent in the middle, and Gemma 4 no longer
answers in JSON after a tool's picture.

### Added

- **The assistant can draw.** With *Image generation* switched on (Settings →
  Tools), ask for a picture — or for a change to one the chat already has — and the
  assistant draws it with OpenAI, Gemini or any of some sixty models behind an
  OpenRouter key, whatever model you chat with, a local one included. The picture is
  kept in the chat's files as the provider sent it — `/file list`, `/file open #N` —
  and the assistant is shown a copy, so a model that sees can check it against what
  you asked. Off by default, since every picture is paid for: one turn draws at most
  four (a setting; `0` for no limit), follow-ups and background runs never draw, and
  after the provider refuses a picture the assistant draws nothing more in that turn
  and asks you what to change. OpenAI's `gpt-image-2.5-flare` is the default, at
  about a cent and a half a picture.
- **Pictures drawn from Telegram come back to the phone.** Ask the companion for a
  picture through its Telegram bot and it arrives as a photo after the reply's
  words, named as the chat's file it is kept as, so the next message can ask for a
  change to it. A picture larger than Telegram takes as a photo is sent as a smaller
  copy; the original stays in the chat's files. A photo that does not go through is
  said in the chat and at the terminal.
- **`/image generate` draws a picture for you.** `/image generate a fox in the snow`
  — or `/image generate 16:9 …` for another shape — has the image-generation
  provider draw it, with no model in between: the picture is kept in the chat's
  files and attached to your next message, like a pasted one. It needs *Image
  generation* switched on, as the assistant's drawing does.
- **xAI draws too.** `grok` joins the image-generation providers — xAI's Grok
  Imagine, about four cents a picture; a picture it refuses is charged too, and the
  assistant is told what it cost.
- **OpenRouter's picture models in the model list.** With OpenRouter drawing,
  `Enter` on the *Model* row lists the gateway's models that draw, marking the ones
  that can only draw a new picture, not change one.

### Fixed

- **Long silences in the middle of a spoken reply.** A reply read aloud could fall
  silent for ten or twenty seconds after a heading, a list or a code block: every
  block went to the speech provider on its own, and the paragraph after a short
  block was only started when that block began to play. Blocks are now packed
  together — a heading with its paragraph, a list's items together — and speech is
  made up to forty seconds ahead, so the reply plays through, and the first sound
  comes as soon as before or sooner. The log now shows every piece's timings and any
  silence the listener heard.
- **Minutes of silence when the speech provider stalls.** A request to the provider
  can hang — one took two and a half minutes where a few seconds is usual — and the
  reply went quiet until it answered. A piece that is late is now asked for a second
  time, and whichever answer comes first is played; the extra request is paid for only
  when a piece stalls, and the log says when it happened.
- **Gemma 4 answering in JSON after a tool's picture.** On llama.cpp, when a tool
  returned a picture — a chart from the Python sandbox, a screenshot from a plugin —
  Gemma 4 could answer an English request with a block of JSON
  (`{"action": "text", "action_input": "…"}`) instead of a reply, most often when
  the reply had little to say about the picture. Every OpenAI-compatible server now
  gets a tool's picture in a message of its own after the result, as gateways
  already did, and the picture is labelled by the tool that made it rather than in
  the profile's language, which kept replies to English requests from coming back
  in Russian.

### Security

- **The Markdown parser is updated** (`pulldown-cmark` 0.13.6), past
  RUSTSEC-2026-0414: a document with wiki links could make it do exponentially much
  work. mindfork never turns wiki links on, so it was not affected.

### Data

- **The chat files move to schema 7.** A file kept in a chat may now be a picture
  the assistant drew, and 0.22.0 would skip a chat holding one without a word; with
  the new version stamped, it refuses the data as a newer version's instead. Nothing
  in a chat file changes but the stamp, and a backup is made before it is written.
  `settings.json` gains the `image_gen` section and takes no step: an older version
  ignores the section, and drops it when it saves its settings.
- **Checked with 0.22.0** built from its tag. On data this version wrote, it stops
  at start with *"Data (…) was created by a newer version of mindfork (schema 7,
  supported 6)"*, naming the chat file, and changes nothing. To go back, restore the backup made
  before the step (`backups/pre-migrate-….zip`) with 0.22.0: it warns that the copy
  comes from a newer version, then reads every chat in it — what you wrote since is
  not in it.

## [0.22.0] — 2026-10-24

**A platform for a companion.** A profile can now be a companion: it knows when you
last spoke, has your notes and your earlier conversations from the first message,
comes back to you on its own — within quiet hours and a cap a day — and tells you so
when you are not looking. It keeps every version of its self-model with who wrote it,
can be forked and carried to another machine, can be made from a character card,
speaks in a voice of its own, and answers from your phone through Telegram — text,
pictures and voice messages. Every one of these is a switch of the profile, off by
default: an assistant profile, and a fresh install, work as before.

### Added

- **The time of messages, for a companion.** A profile can now tell the model when
  each of your messages was written — "[Thursday, 22 October 2026, 18:40 · 2d 21h
  after the previous message]", or "[21:35 · 24m later]" within a day — so it knows
  that three days have passed since you said the interview was tomorrow, and that
  twenty-five minutes have not. Settings → Profiles → *Companion* → *Time of
  messages*; off by default, since a plain assistant has no use for it. The rows are
  worked out from the messages' own times when the request is built: nothing is
  added to your chats, and the prompt cache is not disturbed.
- **What a companion knows about you, from the first message.** Two more switches
  in Settings → Profiles → *Companion*, both off by default. *Notes in the prompt*
  puts the notes the assistant wrote about you that are close to how a conversation
  opens — "The interview went better than I expected" brings the note about the
  interview and its SQL exercise — so a model that never searches its notes still
  knows; a conversation about something else gets none. *Earlier conversations in
  the prompt* lists the three conversations before this one, with links the model
  can open when chat reading is on, so "let's pick up where we left off" works.
  Both are chosen once, when the conversation begins, so the prompt cache holds.
- **`/notes` — the notes the assistant keeps about you, in front of you.** Every
  note of the profile, newest first, with a search; open one to see its links and
  the older notes it replaced, edit its text or tags, or delete it (it asks
  first). The screen's first lines say which notes and observations this
  conversation's prompt carries — so "why did it bring that up?" has an answer.
- **A companion that comes back.** With *Follow-ups* on (Settings → Profiles →
  *Companion*, off by default), the assistant can plan to return to something you
  told it — "how did the interview go?" the afternoon after, or the reminder you
  asked for on Friday at 9 — and writes to you first when the time comes. A
  conversation you are not in waits until you open it. It plans only on what you
  said, never to keep you talking; it may decide there is nothing to say, and then
  nothing appears. Quiet hours (22 to 8) and a cap of three a day are on from the
  start and can be changed; every planned follow-up is listed on the tasks screen
  (`F7`), where `Del` twice cancels it.
- **Word from your companion when you are not looking.** *Notify me* (Settings →
  Profiles → *Companion*, off by default) sends a notification when it writes to
  you on its own while the terminal is not in focus, or has something for you in a
  conversation you are not in: a desktop notification through the terminal (OSC
  777 — Ghostty, WezTerm, kitty, foot, and Windows Terminal from Preview 1.26 with
  `compatibility.allowOSC777` on; or OSC 9 — iTerm2; inside tmux with
  `set -g allow-passthrough all`), the terminal's bell,
  which tmux passes on and Windows Terminal's `"bellStyle": "all"` shows on the
  taskbar, and — if you give it a topic — a push to
  your phone through ntfy. By default only who wrote and where is sent, never what
  was said. Settings → Interface → *Notifications*.
- **The self-model's history.** Every change to the self-model is now kept, with who
  made it — the model by name, in which conversation or in a background reflection,
  or you. `H` on the self-model screen (`F3`) lists the versions with what each one
  changed; `Enter` opens one, `←`/`→` step through them.
  `mindfork stats --self-model` prints the whole timeline as JSON — every version, the
  observations, and the models the profile talked to — from your data or from a
  backup archive.
- **Fork a companion.** `/profile fork [name]` copies the open chat's profile into a
  new one — its settings and its whole memory: notes, knowledge base, the self-model
  and its history — without its chats. The two go their own ways from there: give
  the fork another model and compare how each one's self-model changes; the
  self-model's history marks where the fork began.
- **Carry a companion to another machine.** `mindfork companion export <name>` writes
  one companion — its profile, notes, knowledge base and self-model with its history,
  without its chats — into an archive, encrypted with a password if you give one;
  `mindfork companion import <archive>` adds it there as a new profile. The search
  index is rebuilt on arrival: the notes by themselves, the knowledge base with
  `/reindex`.
- **Character cards.** `mindfork import` now also reads the community's character
  cards — a `.json`, a `.png` with the card inside, or a `.charx` — as a new profile.
  It shows the system message the profile will get, the card author's notes and what
  did not fit before it asks to create it; nothing in a card is run. The example
  dialogue goes in as examples of the character's voice that never happened, so the
  model does not take them for things you told it; lore that waits for a keyword is
  not imported yet. A card with several openings starts a chat with the first, and
  `/greeting` moves to the next before you write anything.
- **`{{char}}` and `{{user}}` in a persona.** A profile's system message may use the
  card macros — `{{char}}` and `{{user}}` become the profile's names as they are now,
  so renaming applies to old chats too, and `{{random:a,b}}` picks once per chat.
- **A voice for each companion, and replies read aloud as they arrive.** A profile
  can have a voice of its own (Settings → Profiles → *Voice*), kept per speech mode
  since voices are each provider's own — so two companions no longer sound the same,
  in `/tts` as well. *Speak replies* (Settings → Profiles → *Companion*, off by
  default) reads every reply in the open conversation aloud as it arrives, in that
  voice.
- **Talk to a companion from your phone, through Telegram.** *Messenger bridge* in
  Settings → Profiles → *Companion* (off by default) makes the profile a Telegram bot
  of its own while the app runs: make the bot with @BotFather, paste its token, type
  `/bridge pair` and open the link on your phone. Your messages get a conversation of
  their own, answered while the terminal does something else; *typing…*, then the
  whole reply; `/new` and `/stop` in Telegram. A follow-up the companion planned in
  that conversation now reaches your phone. Only your account is answered, and a
  reply from the phone cannot run code, write files, edit a project or call an MCP
  server. A chat with a bot is not end-to-end encrypted — Telegram can read it; the
  settings say so before it is on. Photos, images sent as files and albums reach the
  companion with their captions, prepared as `/image attach` prepares them.
- **Voice messages from the phone, and replies in voice.** Talk to the companion in
  Telegram: what you said is heard by the speech recognition you pick in Settings →
  Model/server → *Recognition* — OpenAI (`gpt-transcribe` by default), any of
  OpenRouter's recognisers, or a server of your own such as Whisper on vLLM — and
  answered; the conversation keeps the words, marked as a voice message, not the
  recording. When the profile speaks its replies, a voice message is answered with one,
  in the profile's voice, after the text. Voice messages are read and written in the
  app itself — nothing to install.

### Changed

- **Clearing the self-model also clears its history** (`Ctrl+K` twice on `F3`, or
  `/self clear`), and its version count starts again from 1.

### Fixed

- **`get_last_user_message_time` said "7s ago" on every turn.** It reported the
  message you had just sent, so a model that asked how long it had been since you
  last wrote was told that no time had passed. It now reports your previous message
  and the gap between the two.
- **`mindfork import` could write the profiles while the app was open**, and the app
  then wrote its own copy over them. It now refuses to run until the app is closed,
  as `restore` does.

### Security

- **Four advisories published after 0.21.0 no longer apply.** The bundled root
  certificates no longer trust the distrusted emSign intermediates
  (`webpki-root-certs` 1.0.11, RUSTSEC-2026-0383), the certificate verifier refuses
  them too (`rustls-webpki` 0.103.16, RUSTSEC-2026-0382), and `tokio` 1.54.1 and
  `ctutils` 0.4.5 take two more (RUSTSEC-2026-0386, -0385).

### Data

No schema step: everything below is a new field, section or table, which an older
version skips. Checked with 0.21.0 on a copy of data this version wrote, holding every
kind below and 272 chats: it reads all of it, and the one file it rewrites is
`settings.json`, which it saves at start.

- **`settings.json` gains two sections**, always written: `notifications` (the
  terminal's escape, the bell, a ntfy topic) and `stt` (speech recognition). 0.21.0
  drops both when it saves its settings, which it does at start; this version then
  writes them back at their defaults, so a choice made in them does not survive a trip
  to 0.21.0 and back. `bridge.telegram_api` (a self-hosted Bot API server) is written
  only when set. A ntfy token, a bot's token and a recognition server's key are kept
  with the API keys, encrypted for this machine — 0.21.0 keeps them as they are.
- **`data.db` gains two tables**: `followups`, the follow-ups a companion planned,
  and `self_model_versions`, the self-model's history. An older version ignores both.
  The self-model you already have becomes the history's first version the next time
  it is written.
- **`profiles.json`**: a profile's companion switches (`companion`), its own voices
  (`voices`), where a fork came from (`forked_from`), a card's other greetings
  (`alternate_greetings`) and its messenger pairing (`bridge`) — each written only when
  set, so a profile that uses none of them is written as before. An older version
  reads such a profile, but drops them the next time it saves the profiles.
- **The chat files**: a follow-up coming due is a notice row (`followup`), which an
  older version reads as a background run's notice; a message that came as a voice
  note carries its length (`voice`), which an older version drops if it saves that
  chat.

## [0.21.0] — 2026-10-19

**DeepSeek as a provider of its own.** The `deepseek` mode reads what DeepSeek
publishes about each model — the context window and whether it takes images —
sends its thinking switch in its own spelling, and resumes a cut reply with
`/continue`. Measuring it found the `external` route to the same API failing or
doubling `/continue` there and `deepseek-v4-pro` dropping images without a word.
The token counter moves from the status line to the conversation's frame.

### Added

- **DeepSeek as a provider of its own.** Pick the `deepseek` mode ("Model/server"
  → "Mode"), paste a key from `platform.deepseek.com`, and choose
  `deepseek-flash` or `deepseek-v4-pro` from the list DeepSeek publishes, which
  shows each model's window. The mode knows what the `external` route to the same
  API could not: the context window (1 048 576 tokens), so a long chat is
  compressed before it overflows; which model takes images — `deepseek-v4-pro`
  does not, and answered an image it was sent as if there were none, so the
  app now keeps it back and says so; and DeepSeek's own thinking switch, sent
  right from the first request. The sampling settings offer only what DeepSeek
  reads. It works for the assistant and for impersonation; DeepSeek has no
  embeddings, so a knowledge base needs another embedder.
- **`/continue` on DeepSeek.** In the `deepseek` mode an interrupted reply resumes
  from where it stopped, through DeepSeek's prefix completion. It does so in a
  conversation without tool calls, the only kind DeepSeek continues; in one with
  them, `/continue` says so and `/regen` regenerates the reply.
- **The token counter's notes can be turned off.** *Settings → Interface* has
  *Reasoning in the token counter* and *Cache share in the token counter*; with
  either off, the counter leaves that note out — `(reasoning 120)`, `(cache 97%)`.
  Both are on by default, so the counter reads as before until you change them.

### Changed

- **The token counter moved to the bottom right corner of the conversation's
  frame.** `tokens: 14587 (reasoning 10 · cache 91%)` used to be the widest item
  in the status line and pushed key hints out of it for the length of every
  turn; the frame's bottom edge holds it with room to spare. In a window too
  narrow for it the notes go first, then the counter — never a cut number. In a
  window under eight rows, where the conversation has no frame, it stays in the
  status line.

### Fixed

- **`/continue` no longer fails or doubles a reply on DeepSeek's API.** DeepSeek
  does not continue a cut reply: with thinking on it refused the request with an
  error, and with thinking off it answered with a new reply from the beginning,
  which the app glued onto the part already written. `/continue` is now refused
  in the `external` mode at `https://api.deepseek.com`, with a note that says why
  and points to the `deepseek` mode, which resumes it.

### Data

- **`settings.json` 6 → 7 and the chat files 5 → 6**: the version is all that
  changes, so that the version before this one refuses settings that name the
  `deepseek` mode — and a chat with a reply written in it — as a newer version's
  data, rather than as a broken file or by leaving the chat out of its list.
  Nothing in either file moves; as with every schema change, the files are
  backed up before they are stamped.

## [0.20.0] — 2026-10-18

**A conversation is reused from turn to turn.** The cache share 0.19.0 put on
the status bar showed that most turns reused nothing: the self-model's
observations were picked afresh for every message, which changed the start of
the prompt. They are now picked by what the chat opened with, so from the second
turn on the counter reads `cache 94%`–`99%` where it read `0%`. Every
observation picked now fits into the prompt, an old installation's 1200-character
limit for the self-model is raised to today's 4000, and DeepSeek's own API works
in the `external` mode.

### Changed

- **The self-model says how it picked the observations it brings into the
  prompt.** They were headed "Recent observations", though most were months old
  and chosen as the nearest to the chat's subject. When one is close enough to
  what the chat opened with, they are now headed as the nearest to the
  conversation and the latest; otherwise the chat gets the latest observations,
  under that header, rather than an unrelated one presented as fitting. The
  description of *Insights into prompt* says the same.
- **The log records the cache of every request, not only the conversation's.** A
  title, a history compression, an impersonation, a page summary and a
  background task each leave a `round usage` line with how much of their prompt
  the provider read from its cache — a compression re-sends the whole
  conversation, so a miss there is the costliest one. A vLLM server's cache
  writes are read as well.

### Fixed

- **DeepSeek's own API works in the `external` mode.** It refused every request
  with a `422`, because the thinking switch went out in llama.cpp's spelling
  (`true` or `false`) and DeepSeek reads it as an object. The first refusal now
  teaches the app DeepSeek's spelling, and the request is sent again in it. The
  switch keeps its meaning, so titles, history compression and impersonation do
  not reason there. Its prompt cache shows on the status bar as any other
  provider's does.
- **A conversation is reused from turn to turn again.** The few observations the
  self-model brings into the prompt were chosen afresh for every new message,
  which changed the start of the prompt on most turns, so the provider read the
  whole conversation from scratch each time. On OpenAI that also billed a cache
  write for all of it, about nine times the input of a reused turn. They are now
  chosen by what the chat opened with, and stay the same while you talk. From
  the second turn on, the token counter reads `cache 94%`–`99%` where it read
  `cache 0%` (measured on a local Gemma 4).
- **The assistant sees all the observations picked for a conversation.** On a
  mature self-model the prompt held one of the three in most chats, because an
  observation went in only whole. They now share the section's room, each shown
  from its beginning and cut at a word if it must be, and the prompt's limit no
  longer cuts the last one off mid-word.

### Data

- **`settings.json` 5 → 6**: an installation begun on 0.9.0–0.9.4 that never
  changed the self-model's *Injection limit* ("Memory" → "Self-model") is still
  at that version's 1200 characters, where a grown self-model brings a fragment
  of one observation and one thing it knows about you into the conversation.
  A stored 1200 is raised to today's 4000; any other value, a smaller one chosen
  for a small local window included, is kept. As with every schema change, the
  file is backed up before it is migrated, and an older version refuses settings
  this one has written, saying a newer version made them.

## [0.19.0] — 2026-10-18

**See how much of a conversation was reused.** A provider keeps the start of a
conversation it has already read and serves it again on the next turn instead of
processing it anew — faster, and on a cloud cheaper. The token counter now says how
much of the prompt came from there: `cache 99%` on a warm turn, `cache 0%` when
nothing was reused, so a conversation processed from scratch on every turn no
longer goes unnoticed. `MINDFORK_MODEL` now starts a local engine on its own, and
the zip library is updated past three advisories.

### Added

- **The token counter shows how much the provider read from its cache** —
  `tokens: 8414 (cache 99%)` — wherever the provider reports it, so a
  conversation that is processed again from scratch on every turn is visible
  rather than silent.

### Fixed

- **`MINDFORK_MODEL` works on its own.** Naming a model in the environment now
  starts the local llama-server without `MINDFORK_LLAMA_BIN` as well — the
  binary installed by `mindfork llama setup` is found by itself — and
  `MINDFORK_EMBED_MODEL` does the same for the embedder. Before, both were
  ignored unless the binary was named too.

### Security

- **The library that reads and writes zip archives is updated** (zip 9.0.5),
  past three advisories about unpacking an archive: set-user-ID bits kept, and
  links that point outside the folder. None of them reaches mindfork's own
  unpacking — backups, llama.cpp downloads and the Python sandbox's packages are
  unpacked by mindfork's own code, which never creates a link — but the first
  had a twin there: on Linux and macOS, a llama.cpp build downloaded as a zip
  kept the permission bits its archive named, set-user-ID included. Those bits
  are now dropped.

## [0.18.3] — 2026-10-16

**A plain code block can be quiet.** A code block with no highlighting can now
be drawn without its reversed background — the way a highlighted block looks —
and the animated demo is drawn that way, so the diagram in it no longer flashes
up as a bright block of source before it appears. The default is unchanged.

### Added

- **The background of a plain code block is a setting.** Settings → Interface →
  *Code block background*: a code block with no highlighting — no language, or
  one the app does not know — is drawn `inverted` (a solid block in reversed
  colours, the default, as before) or `normal` (its text between the ```` ``` ````
  lines, the way a highlighted block looks). The animated demo now uses `normal`,
  so a diagram's source no longer flashes up as a bright block before it is drawn.

### Data

- `settings.json` gains `interface.code_block_background` — `inverted` or
  `normal`. An addition: nothing is migrated, and a value a version does not know
  reads as `inverted` rather than costing the file. An older version starts on
  the file but does not keep the field: 0.18.2 rewrites the settings while it
  runs, without it, so after a trip back to 0.18.2 the choice is `inverted` again.

### Security

- **The TLS library every network request goes through is updated** (rustls
  0.23.46), past four advisories. One reaches mindfork: someone on the network
  between you and a server could make later connections to that server fall back
  from post-quantum to classical key exchange. No key or authentication is
  broken — what is lost is the protection against traffic recorded now being
  decrypted later by a quantum computer. The other three are in parts of the
  library mindfork does not use.

## [0.18.2] — 2026-10-14

**What a tool tells the model is what happened.** Nine fixes found by running
the live tests on three model families — Gemma 4, Qwen and gpt-oss. A tool's
answer now says what actually happened — a scene already staged, an image that
was not shown, a note already written, a file saved where nothing keeps it, a
call that arrived broken — so a turn ends in an answer, not in code, silence, a
made-up link or the same call again and again.

### Fixed

- **A turn that runs out of tool rounds ends in an answer, not in code.** When
  the round limit was reached, some local models — Gemma 4 among them — wrote
  their next tool call out as text, and that raw `<|tool_call>…` was the reply.
  The last round now tells the model the tools are gone, and it answers in
  words, in your language.
- **A staged dialogue runs once.** Without the chat-reading tool in the profile,
  a model could stage the same scene again and again — nine times in one turn —
  looking for lines it had no way to read. The result now says where the scene's
  lines are and that staging it again would not show them, and the same scene is
  not staged twice in a turn.
- **Fewer background scenes that were said to start and never did.** Some
  local models — Qwen 3.6 among them — could reply that a background scene or
  sub-agent was running, with a `chat://` link they made up, and never start
  it. The tools now tell the model that only the call starts the run, and to
  give you the link its result names. On Qwen 3.6 this makes it rarer, but does
  not end it; Gemma 4 now names the run it started, with its link.
- **A turn that used tools no longer ends in silence.** Now and then a local
  model — Qwen 3.6 among them — looked something up and then said nothing, and
  the reply stopped at "first I'll look at the project…". Such an empty answer is
  now asked for once more, with thinking off, and the answer it gives is the
  one you see.
- **With images from servers turned off, the assistant says it cannot see them.**
  Some models — Qwen 3.6 and gpt-oss among them — described a screenshot or
  judged a chart they were never shown, or got stuck deciding whether to. The
  note they get now says plainly that they cannot see the image, that this is
  not an error, and that calling the tool again will not change it.
- **An observation or note that repeats an earlier one is folded into it.** After
  the assistant recorded something it already knew, the hint it got told it to
  rewrite the old entry "instead of a new entry" — but the new one was already
  there. Some models rewrote the old one beside the copy and kept both, or took a
  long detour of several edits to undo it. The hint now says the entry is already
  recorded and that a repeat is merged with the one it repeats.
- **Python on your own interpreter finds the chat's files and keeps what it saves.**
  In the local mode, gpt-oss read the files it had asked for from the wrong folder
  and saved its results where nothing is kept — then said they were saved. The tool
  now says the code runs in a working folder that holds `in` and `out`, and a file
  written beside `out` instead of into it is named in the result, with the path that
  would have kept it, in the sandbox as well.
- **gpt-oss tool calls through OpenRouter arrive whole.** One of the providers
  OpenRouter routes gpt-oss to, Nebius, sends the last piece of a call's arguments as
  if it began a second call. That piece was dropped, so the call came in cut short
  and the tool refused it — again and again, until the turn ran out of rounds. The
  piece is now joined to the call it ends.
- **A tool call that arrives broken is said to be broken, and nothing runs on it.**
  When a call's arguments came in cut short, the app treated them as empty: the tool
  ran with nothing in it, or answered that something was missing — and the model was
  told something untrue about the call it had made. Such a call is now answered
  plainly — its arguments were not valid JSON, nothing was run, send it again.

## [0.18.1] — 2026-10-09

**Where everything is.** `F1` → About now names the folders mindfork uses —
the program's, the data's and the logs' — with the full paths, so a log to
attach to a report or a data folder to back up is one look away.

### Added

- **`F1` → About shows where everything is:** the program's folder, the data
  folder and how it was chosen (portable, the standard folder or a folder of
  your own), and the logs. The paths are full, ready to paste into a file
  manager or a shell. `mindfork demo` shows made-up folders instead, so a
  screenshot of it carries none of yours.

## [0.18.0] — 2026-10-08

**A day on a real Mac.** 0.15.0 brought mindfork to macOS, built and tested on
CI runners with no screen. This release was run for a day on a Mac mini (M4)
with macOS 26 and 15: the installs, Metal, Ollama and LM Studio, and three
terminals key by key. What it found is fixed here, and `mindfork keys` turns a
key that does nothing into a line a report can carry.

### Added

- **`mindfork keys`** shows each key you press as mindfork receives it, and
  what the input box does with it. If a key does not do what the manual says,
  the lines show what your terminal sent instead; paste them into a report. It
  was made for checking terminals on a Mac, and works in any terminal.

### Changed

- **On a Mac, the local engine stops a cancelled request four times sooner.**
  With the Batch field empty, mindfork's own llama-server on a Mac now runs
  with `-b 256 -ub 256`, as it already did on a CPU-only computer: a request
  stopped mid-prompt held the engine for about 4 s and now for about 1 s,
  measured on an M4, for 1 % of prompt speed. The note that used to advise
  this change after the first turn is gone there.

### Fixed

- **The full colour mode is readable in Terminal.app before macOS 26.** That
  Terminal has no 24-bit colour and misread the themes' colours: the dark
  background was never painted, its light text sat on white, and a row came out
  bright green. mindfork now draws there in the 256 colours it has, chosen
  nearest to the theme's; every other terminal is unchanged.
- **LM Studio's MLX models: a message too long for the window says so.** Their
  refusal was shown as a bare generation error; it now reads as the
  conversation no longer fitting, with the way out (`/compact`, or a new chat)
  and the server's own words, as on every other server.
- **`install.sh --from` with an archive a browser downloaded on a Mac.** The
  script used to start the quarantined binary to check it, which put macOS's
  question on the screen and waited there; it now installs it without starting
  it and says how to clear the mark. A `.tar` that Safari left in place of the
  `.tar.gz` is refused with the `curl` line that fetches the checked one.

## [0.17.0] — 2026-10-06

**Ollama and LM Studio, found and offered.** Start mindfork with no model set up
and it looks for a local Ollama or LM Studio, lists what they serve, and
connects the one you pick with `Enter` — its embedding model too, when none is
set up. LM Studio joins Ollama as a server mindfork knows: its window is read,
and its silent cut of a long conversation is told.

### Added

- **LM Studio is a server mindfork knows.** It reads the window LM Studio runs
  your model with, so a long conversation is folded into a summary before LM
  Studio cuts it — and LM Studio does cut in silence: a conversation over its
  window loses its whole middle, everything between the first message and the
  last. A conversation it cut anyway is told, with the model's Context Length
  and the `lms` line that raises it.
- **A local Ollama or LM Studio is offered when nothing is connected.** Start
  mindfork with no model set up and it looks for both on your computer: what
  answers is listed, and `Enter` connects it — with that server's embedding
  model too, when none is set up, so notes and the knowledge base search by
  meaning from the first message. `/local` looks again whenever you type it.

### Changed

- **The notes about a server's window speak of that server.** Ollama's name
  `OLLAMA_CONTEXT_LENGTH` and its app's slider, LM Studio's its Context Length,
  and those of any other server name no product, where every one named Ollama's.

## [0.16.1] — 2026-10-06

**When Ollama cuts the prompt, you are told.** Ollama answers a prompt longer
than its window with a reply instead of an error, and reports the cut size.
mindfork now tells such a cut, says once that the reply was made without part
of the conversation, and folds the conversation into a summary when it can.

### Added

- **A prompt the server cut in silence is told.** Ollama answers a prompt
  longer than its window with a reply instead of an error: it drops the
  conversation's oldest messages, and when the last message alone does not fit
  beside the instructions, it cuts the prompt to half the window from the
  start, the instructions first. mindfork now tells it from the size the server
  reports against the size of the chat's previous request, says once in the
  feed that the reply was made without part of the conversation, and folds the
  conversation into a summary if there is anything to fold — even before the
  window is known — after which `/regen` asks again. Only an external server
  is judged: llama-server and the cloud providers refuse such a prompt.

### Fixed

- **The window-too-small note described Ollama's cut wrongly.** It said Ollama
  cuts a prompt over its window from the start, the system message first; it
  does that only when the last message alone does not fit, and otherwise drops
  the oldest messages. The note, the install guide, the README and
  mindfork.io's install page say both now.

## [0.16.0] — 2026-10-05

**Ollama, with nothing to keep in step.** mindfork reads the context window of
an Ollama server from Ollama, so a long conversation is folded into a summary
before Ollama would cut the prompt, and a window too small for the
conversation is said once. Against Ollama, the first reply no longer ends in
advice meant for llama-server.

### Added

- **The context window of an Ollama server is read from Ollama.** mindfork asks
  its `/api/ps` for the window it loaded the model with, after the first turn
  has loaded it, so automatic compaction folds a long conversation into a
  summary before Ollama cuts the prompt — which it does in silence, the system
  message first. Before, the window had to be typed into the settings, the
  same number as Ollama's.
- **A window too small for the conversation is said once.** On an external
  server, when a turn ends near the window's end with nothing earlier left to
  fold, the feed says so, with the window, the prompt and how to raise
  Ollama's (`OLLAMA_CONTEXT_LENGTH`, or the context slider in its app). Ollama
  gives a model 4096 tokens on a GPU under 24 GB, and mindfork's first turn
  takes about 3500 of them.

### Fixed

- **Against Ollama, the first reply no longer ends in advice meant for
  llama-server.** Ollama runs llama.cpp inside and now reports its timings, the
  first of them with the model's load in it. So mindfork read a slow server
  and told it to launch with `-b 256 -ub 256`, a flag Ollama does not take. The
  advice now goes only to an external server that is a llama-server.

## [0.15.0] — 2026-10-05

**On a Mac, and in your package manager.** mindfork comes to macOS on Apple
Silicon as a preview — through Homebrew or the same install line as on Linux,
with stored keys and llama.cpp's Metal build — and to Windows through Scoop.
Every release now draws an animated demo from its own interface. Option and Alt
move by words in every terminal, `Ctrl+J` breaks a line where nothing else can,
and on Windows text typed with AltGr is no longer lost.

### Added

- **macOS on Apple Silicon — a preview.** Each release now carries
  `mindfork-rs-vX.Y.Z-aarch64-macos.tar.gz`: install it with `brew install
  vshylov/tap/mindfork`, or with the same `curl … | sh` line as on Linux. Stored
  API keys work there, keyed to the Mac's hardware; local models run through
  llama.cpp's Metal build (`mindfork llama setup --backend metal`). Built and
  tested on GitHub's Apple Silicon runners; not yet on a Mac with a screen.

- **Keys that work on a Mac, and in every terminal.** `Alt+←/→` (Option on a
  Mac, where macOS keeps `Ctrl+←/→` for its Spaces) move by words and
  `Alt+Backspace/Delete` delete one, as `Ctrl` does; `Ctrl+J` breaks a line in
  any terminal, and in macOS's Terminal.app the input box names it. An
  `Alt`+letter no longer types the letter — Terminal.app's Option+←/→ arrive as
  one, and typed a `b` or an `f` into the message.

- **Scoop.** On Windows, `scoop bucket add mindfork
  https://github.com/vshylov/scoop-bucket` and `scoop install mindfork/mindfork`:
  the release's archive with its hash checked and your data kept in `%APPDATA%`,
  so an update leaves it alone; the bucket picks up a new release by itself.

- **An animated demo of the app, in every release.** A 25-second animation of a
  turn — a question typed, the thoughts, a note saved, a table and a flowchart
  streamed in, then the assistant's self-model — drawn from the release's own
  interface rather than captured by hand, in a dark and a light look and in
  Russian (`mindfork-demo-*.gif` and `.webp` among the release's files, covered
  by its checksums). mindfork.io plays it on its home page.

### Fixed

- **Text typed with AltGr on Windows.** Windows reports AltGr as Ctrl+Alt, and
  every character typed with it was dropped — `@` and `€` on a German keyboard,
  `ą` on a Polish one, `₽` on the Russian one — in the input box, the chat list's
  search and the password prompt. They are typed now; a real `Ctrl+Alt`
  combination still types nothing.

- **A file manager's own files are not taken for a chat's files.** Opening a
  chat's folder (`/file folder`) in Finder leaves a `.DS_Store` there, which the
  next start adopted as a file the chat had lost; dot-files are left alone now.

- **Counts that read right at one.** The folded thoughts said "thinking · 1
  lines"; it is "lines: 1" now, and the same goes for the chat list's dialogs,
  the server's slots in the settings and in `mindfork setup --verify`, the
  compaction notice, the re-index hint, the tasks screen's "more" line and the
  file-limit warning. In Russian, the tasks line, the re-index hint and the MCP
  restart message no longer pair a number with the wrong case.

## [0.14.1] — 2026-10-02

**A rented GPU box that starts, or says why not.** On a RunPod B200 the
README's line ended with neither server working and a status that blamed the
model: the `cuda-13` build of llama.cpp was newer than the pod's driver and
died while warming up, the embedding server was taken for the pod's own nginx
on port 8001, and both were relaunched over and over. A server that dies now
shows the error it logged — naming the `cuda-12` build where the driver is too
old — a port another program holds is refused, and a crash gets its three
restarts. On a bare Linux image `install.sh` installs the OpenMP runtime
llama.cpp needs, and the GPU kernels a server compiles are kept with the data,
which saves about a minute of every start on a B200. Nothing stored changes.

### Changed
- **The GPU kernels a local server compiles are kept with the app's data**
  (`cuda-cache/`). On a card the llama.cpp build has no kernels of its own for
  — a B200, an H100 — every start used to compile them again on a rented pod,
  since the driver's own cache sits on the disk a stop clears: about a minute of
  each start on a B200. A `CUDA_CACHE_PATH` you set yourself still wins.

### Fixed
- **llama.cpp on a bare Linux image.** Its Linux builds need OpenMP's runtime
  (`libgomp1`), which a minimal image such as `ubuntu:24.04` does not have.
  `install.sh` now installs it when the line installs llama.cpp;
  `mindfork llama setup` no longer installs a build that cannot start (it was
  shown with the loader's error as its version), and names the missing library
  and its package instead; and a local server that cannot load a library says
  which, instead of *corrupt GGUF or out of memory?*.
- **A local server that stops says why.** When `llama-server` dies while starting,
  the status now carries the error it logged — not *corrupt GGUF or out of
  memory?* — and for a llama.cpp build made for a newer CUDA than the GPU driver
  (seen on a B200 with the `cuda-13` build) it names the way out: the `cuda-12`
  build, or a newer driver.
- **A port another program holds is no longer mistaken for the server.** The app
  does not start a local server there: it says the port is taken and where to
  change it. On RunPod, whose own nginx holds 8001, the embedding server used to
  show as ready while it was restarted over and over.
- **A server that keeps crashing gets its three restarts**, not two cut short
  each time by a second launch, and a server that could not be started at all is
  not restarted until its settings change.
- **A long server status is cut, not hidden**, in the settings' Model/server
  section — the one place the embedding server's reason is shown.

## [0.14.0] — 2026-10-02

**A window of any size, and one reasoning effort for every model.** A window
too small for the screen in front says so instead of drawing a frame with parts
missing, and the chat gives up its chrome one piece at a time and is still a
chat at three rows. The reasoning effort is one setting for every model: a
value a model does not have becomes the nearest it has, with a new top tier,
`max`. With it, the models a setting of the app's own had stopped answer
again — Claude Haiku 4.5, Sonnet 4.5 and Opus 4.5, three of Grok's, and titles
on `gpt-6.1-sol` and Gemini 3.7 and 3.8 Flash. `settings.json` and the chat
files move to version 5.

### Added
- **A `max` reasoning effort.** The top tier OpenAI and Claude models now have
  is in the settings and in `set_sampling`, after `xhigh`. On a model or a
  provider without it the nearest tier is used — `xhigh` on Grok and on the
  older GPT models, `high` on Gemini.
- **A window too small says so.** Shrunk below what the screen in front can be
  drawn in, the app shows one line — *Window too small*, the size the window
  is and the size it needs — instead of a frame with parts missing. While it
  is up the keys do nothing but quit, so `Enter` cannot answer a question that
  is not on the screen; `Esc` also works when what does not fit is something
  opened over the chat — a picker, the help, the settings — and closes it.
  The chat needs 20×3, the settings 46×12.
- **The chat fits a small window by giving up its chrome, one piece at a
  time.** Nothing changes in a window of eleven rows or more. Below that the
  status bar keeps one row, then the input box loses its border, then the
  feed, then the status row goes — so a window of five rows is four rows of
  the conversation over the `❯` prompt, and three rows are still a chat. The
  key hints a border carried are on `F1`; the search's counter stays on its
  row (`3/12`).
- **A screen's key legend takes a third of the window at most.** In a narrow
  window the legend under the chat list, the settings and the other screens
  wrapped without end — 13 rows of a 14-row window for the chat list in
  Russian, leaving one chat above it. Past a third of the window it now
  leaves hints out, keeping `F1` (which lists them all) and `Esc` first. At
  80×24 nothing changes.

### Changed
- **`xhigh` on Claude is `xhigh`.** It was sent as `high`, from before the
  API had the tier. A chat set to `xhigh` on Opus 4.7 or newer now reasons
  deeper than it did, at that tier's price; Sonnet 4.6 and Opus 4.6, which
  have no such tier, keep getting `high`.

### Fixed
- **Grok no longer reasons where it was asked not to.** A chat's title, the
  history summary, a message written on your behalf and a page's retelling ask
  the model not to reason. On Grok that request was dropped, so each of them
  reasoned at the model's default depth — `high` on Grok 4.5, 4.6 and 4.7. The
  app now reads what xAI says each model takes: Grok 4.3 is switched off for
  those requests, which answer in under a second instead of three or four, and
  the newer models are asked for `low`.
- **The thinking switch works on Grok.** Set to off with no reasoning effort
  chosen, it now asks for the same; it did nothing there before.
- **A reasoning effort no longer breaks the Grok models that take none.**
  `grok-build-0.1` (`grok-code-fast-1`) and the two `grok-4.20` models refuse
  the setting itself, so with any effort chosen every message to them was an
  error. They are now asked again without it.
- **A Grok model named by an alias has its context size.** With a name like
  `grok-4.5-latest` the app found no entry for the model in xAI's list.
- **Claude Haiku 4.5, Sonnet 4.5 and Opus 4.5 answer again with thinking on.**
  Thinking is on by default, and those three have no "adaptive" thinking — the
  only form the app asked for — so every message to them was an error. They are
  now asked to think within a token budget taken from the reasoning effort:
  1024 for `low`, 8192 for `medium` or none, 24576 for `high` and above, and
  never more than half the reply limit.
- **Chats get their titles again on an OpenAI model that cannot switch its
  reasoning off.** `gpt-6.1-sol` refuses the request the app makes for a
  title — and for the history summary, a message written on your behalf, a
  page's retelling and a directed dialogue's checkpoints — because those ask
  the model not to reason, and it has no such setting; `gpt-6-sol` has. On
  such a model they are now asked with the lowest reasoning effort it offers.
- **The same on Gemini 3.7 Flash and 3.8 Flash.** Those two refuse the lowest
  thinking level the app asks a title for, so on them titles, the history
  summary and the other background requests failed. They are now asked for
  the next level up.
- **`youtube_watch` with Gemini 3.7 Flash or 3.8 Flash as the video model.**
  The same refusal met every video request on those two; the default video
  model was not affected. The request is made again at the next level up.
- **A reasoning effort the model does not have no longer fails the turn.** The
  effort is one setting for every model, and OpenAI's models each take a
  different part of the scale — `minimal` is refused by most of them, `xhigh`
  by some — so a value chosen for one model made every message to another an
  error. The nearest value the model does take is used instead.
- **The input box no longer draws over the status bar.** In a window of seven
  rows or fewer the box lost its row of text and its prompt and cursor landed
  on the row below — the status bar, or outside the terminal.
- **The status bar is no longer clipped at the edge.** In a narrow window the
  bar was cut with no mark, and what fell off during a turn was the token
  counter, mid-number. It now shows every indicator whole that fits and
  leaves out the rest from the right; the chat server's is always there.
- **A tool confirmation always shows the keys that answer it.** Its legend is
  wider than a narrow window — 69 columns in Russian — and the key that runs
  the call was cut off at the corner. The keys now move into the box when the
  border cannot hold them, and the box is as tall as its text.
- **The profile and `chat://` pickers show their whole key legend.** It was
  cut at the corner in any window narrower than 82 columns.
- **The chat's title is no longer squeezed out by the model's name.** In a
  narrow window the header gives the title its share first; the model caption
  drops its context size, then itself.
- **No cursor blinks through a tool confirmation**, nor through the help (`F1`)
  — over the chat's input, a rename field or a settings editor alike.
- **A box's title is no longer cut off at its corner.** In a narrow window an
  editor's key hints were cut mid-word, and the in-feed search's counter lost
  everything after its number. A title that does not fit now
  drops whole hints, keeping the one for `Esc` and the box's own name or
  count.
- **A screen's two titles no longer run into each other.** The message search
  and the changes screen drew their count over their title in a narrow
  window; the count now makes room or steps aside.
- **The help's tabs stay whole in a narrow window.** Below 78 columns the last
  tabs were cut at the edge, and the one you were on could be off the screen;
  now the tabs around it are shown, `…` where others are hidden.

### Data
- **`settings.json` 4 → 5, and the chat files 4 → 5**: `max` becomes a value
  of the reasoning effort, which is kept in the settings, in a profile's
  defaults and in every chat — in its own sampling and beside each reply made
  under it. Nothing is rewritten — both steps stamp the version, because a
  version that does not know the value cannot read the file that holds it:
  0.13.0 would refuse such settings, and would leave a chat that holds the
  value out of its list without saying so. As with every schema change, the
  data is backed up before it is migrated; an older version refuses data this
  one has written, saying a newer version made it, and that backup is the way
  back. `profiles.json` stays at version 1.

## [0.13.0] — 2026-09-30

**OpenRouter is a mode of its own.** One key for the assistant, impersonation,
the embedder, speech and YouTube video, beside the four clouds and a server of
your own: a model list that shows each model's context window and price, a key
checked before the first message, and a switch for the headers that name the
app. With it, fixes for every setup: a message read aloud no longer stops half
way, an edit of the embedding settings no longer switches the embedder's checks
off until the restart, and a change of engine no longer leaves the previous
one's context window in charge. `settings.json` moves to version 4.

### Added
- **OpenRouter is a mode of its own.** Settings → Model/server → *Mode* →
  `openrouter` — for the assistant, for impersonation and for the embedder. The
  gateway's section sits beside `external`, so a local server's address and the
  gateway's key are both kept: moving between a local model and OpenRouter is
  the *Mode* row and nothing else, and one stored key serves every slot that
  uses the gateway. `external` pointed at `openrouter.ai` keeps working as it
  did, and its address row now says that the mode exists.
- **The model list shows what a model is.** In the `openrouter` mode `Enter` on
  the model row lists the gateway's catalogue with each model's context window,
  its price per million tokens in and out — an embedding model has the one —
  and *no tools* where the gateway says the model takes none. With a key the list is the models your account's
  privacy settings allow; the entries that cannot answer a chat request are
  left out.
- **A key the gateway refuses is said before the first message.** The key is
  checked once when the mode is applied — for the assistant, for impersonation
  and for the embedder alike — and a refused one is the status line, in
  OpenRouter's own words, not a `401` on your first question. (The embedder's
  status holds nothing back: a memory search made on a refused key is still
  made, and answered by the refusal. The difference is that you were told.)
- **A cloud embedder tries again.** A rate limit, an overloaded provider or a
  lost connection no longer fails an indexing run or a memory search at once:
  the request is repeated, up to three attempts, as a chat turn's is. For
  OpenAI, Gemini and OpenRouter; a server of your own is asked once, as
  before.
- **"Thinking: off" on a model that cannot stop thinking.** Some models refuse
  a request to switch reasoning off. Through the gateway such a model is asked
  for the lowest effort it lists instead — measured on Gemini 3.5 Flash, that
  is no reasoning tokens at all.
- **A switch for naming the app to OpenRouter.** Requests to the gateway carry
  two headers that name this application — its site and its name — which
  OpenRouter counts its public app rankings by. They say nothing about you.
  Settings → Model/server → *Name the app to OpenRouter*; on by default, off —
  the headers are not sent.

- **Speech through OpenRouter.** Settings → Model/server → Speech → *Mode* →
  `openrouter`: `/tts` reads messages aloud through the gateway's speech
  models — some twenty, of a dozen vendors — on the key the other slots use.
  `Enter` on the model row lists them, with the number of voices each has, and
  `Enter` on a voice row lists the voices of the model you chose. There is no
  default model: choose one. The audio format and the sample rate are the
  model's own and differ between models; the app settles them with the gateway
  and there is nothing to set. `external` pointed at `openrouter.ai` could never
  speak — the gateway refuses the format an external server is asked for — and
  its address row now says that the mode exists.

- **A YouTube video through OpenRouter.** Settings → Tools → Video (YouTube) →
  *Provider* → `openrouter`: `youtube_watch` watches through the Gemini models
  behind an OpenRouter key, for a setup whose one key is the gateway's. `Enter`
  on the model row lists the models that take video, the Gemini family first —
  it is the one that takes a YouTube link. Through the gateway the whole video
  is read and charged even when a part of it is asked for: the ceiling on a
  video's length measures the whole video there, and the answer says that the
  whole of it was read. Google's own API stays the default, and the cheaper
  way to look at a part of a long video. An answer that came back without the
  video having been read is refused rather than shown.

### Changed
- A reply that came through OpenRouter records, in the chat file, which
  provider served it and what it cost. Nothing shows them yet.

### Fixed
- **A message read aloud could stop half way, or not start.** A speech server
  that streams an MP3 writes the clip's length into its first frame before it
  knows it, and the player believed the number: one model's sentence ended at
  2.35 s of 4.78, and another's count of zero was an error inside the player.
  The clip is played to its end now, whatever its first frame says. For every
  speech mode that plays a container — a server of your own included.
- **A long text could not be added to the knowledge base on a Gemini
  embedder.** `rag_add` sent every chunk of a text in one request, and Gemini
  refuses the hundred-and-first — on Google's own endpoint and through a
  gateway alike. Every embedding request is at most 64 texts now, on every
  embedder; a longer one is sent in parts.
- **An edit of the embedding settings switched two things off until the
  restart**: the `query:`/`passage:` markers of the model's input convention,
  and the check that the stored vectors belong to the model now answering. A
  change of the embedding model made in the settings therefore went unnoticed
  until the next start, and searches ran against another model's vectors. Both
  now follow every change, and a relaunched local embedding server too.
- **The first knowledge-base search after a change of the embedding model
  returned passages ranked by the wrong model**, with the notice of the change
  beside them. It refuses, like every search after it, until `/reindex`.
- **A settings edit could leave the previous engine's facts in charge.**
  Changing the mode from one reachable engine to another — a local server to a
  cloud, say — kept the context window and the list of sampling fields of the
  engine before it, so compaction fired by the wrong window until the restart.
  The engine is asked again on every applied change.

### Data
- **`settings.json` 3 → 4**: `openrouter` becomes a value of the mode rows —
  the three engines' and speech's — with a section of its own in each, the
  video settings name their provider and hold a section for the gateway, and a
  top-level `openrouter` block holds the attribution switch. Nothing is rewritten — the
  step stamps the version, because a version that does not know the value
  refuses the whole file rather than reading the rest of it. As with every
  schema change, the file is backed up before it is migrated; an older version
  refuses a file this one has written, and that backup is the way back.

## [0.12.0] — 2026-09-28

**The app can paint its own window, and a theme can be yours.** Three ways of
drawing the interface now: the one it has always had, one where the app paints
its own background and text colour with every colour held to a contrast floor,
and one with no colours at all — for a terminal that draws attributes badly, an
e-ink screen, a screen reader, or a `NO_COLOR` in your environment. A theme is a
file with only the background in it, and the colours you leave out are fitted to
stay readable on it. And one misspelt value in `settings.json` no longer costs
every setting, the stored API keys included: the app refuses to start and names
the value and the line instead.

### Added
- **A full colour mode.** Settings → Interface → *Colour mode* → `full`: the app
  paints the whole window itself — its own background and its own text colour —
  instead of drawing over whatever background the terminal has. Two themes,
  `dark` and `light`, each with colours matched to its background: every text
  colour keeps a contrast of at least 4.5:1, on the background and on a selected
  row alike, and body text at least 7:1. The default, `system`, is what the app
  has always done, and each mode remembers its own theme.
- **A monochrome mode, and `NO_COLOR`.** Settings → Interface → *Colour mode* →
  `monochrome`: no colours and no bold, italic or underline — the terminal's own
  two colours, for a terminal that draws attributes badly, an e-ink screen, a
  screen reader. What the colours said is said with marks instead: keys are
  `[Enter]`, the tab you are on is `[Hotkeys]`, the selected row of a list has
  `›` before it, the feed's left bar tells your messages from the assistant's by
  its shape, markdown keeps its `**` and its backticks, and the open chat is the
  one filled dot in the list. Only selected text and the matches of a search are
  inverted. With the `NO_COLOR` environment variable set the app starts in this
  mode; a colour mode chosen in the settings wins over the variable.
- **Themes of your own.** A theme of the full colour mode is a file,
  `data/themes/<name>.json`, listed in Settings → Interface → *Theme* by its
  name. Only the background has to be in it: the colours you leave out are
  chosen to stay readable on *your* background — the built-in theme's colour,
  made lighter or darker only as far as it takes — and the colours you write
  are kept exactly as written. `mindfork themes export dark -o FILE` writes a
  template; `mindfork themes check` shows every colour of a theme, where it
  came from and its contrast, without starting the app. Themes are read at
  start-up and are part of a backup.
- **The input box's height is a setting.** Settings → Interface → *Input box
  height*: how many rows of text the box grows to before it scrolls, from 1 to
  50 — 6 by default, as before. However high it is set, the box never takes more
  than half the window, so the conversation above it stays in view.

### Changed
- **The `dark` and `light` themes are a shade more legible.** Secondary text,
  the key labels in the footer and comments in code were under 4.5:1 on a
  selected row; in `light`, so were the assistant's and the tools' colours. Each
  moved just far enough to clear it — the hues are the same. `light` also drew
  the user's colour in whatever blue the terminal had; it is now one fixed blue,
  like every other colour of a fixed theme.
- **`Ctrl+←`/`Ctrl+→` stop at punctuation.** Moving by word used to carry the
  punctuation along with the word: from the end of `test1, test2,` one press
  went straight to the start of `test2`. Now the first press stops before the
  comma — at the end of the word — and the next one before `test2`; several
  marks in a row (`?!..`) are passed in one step. `Ctrl+Shift+←/→` selects and
  `Ctrl+Backspace`/`Ctrl+Delete` delete by the same stops, in every text field
  of the app.

### Fixed
- **Settings no longer mark a default value as changed.** With the interface in
  English, every setting whose value is a word — the theme, the search provider,
  the Python mode, the auto-title — carried the `•` "changed" marker at its
  default, and `Del` on it did nothing. The marker now means what it says, and
  `Del` resets.
- **One unreadable value in `settings.json` no longer costs all the settings.**
  A settings file with a misspelt value (`"theme": "drak"`), a number where text
  belongs, or a value written by a newer version used to start the app on the
  defaults without a word — and the defaults were then saved over the file,
  stored API keys included. The app now refuses to start instead: it names the
  file, the value, the values it would have accepted and the line, and changes
  nothing. `profiles.json` is checked the same way.
- **A backup stays encrypted when the settings cannot be read in full.** With
  such a file the stored backup password read as "none", and `mindfork backup`
  wrote the archive unencrypted. `backup`, `restore` and `stats` now find the
  password in the file regardless — so a settings file the app refuses to start
  on can still be backed up first — and say so when they cannot.
- **`mindfork llama remove` no longer removes a build it could not check.** With
  a settings file it could not read, a build the settings point at was removed
  without `--force`. It is refused now, and `--force` is the way round.

### Data
- `settings.json` gains `interface.theme_mode` (written only once a mode is
  chosen) and `interface.full_theme`. Both are additions: nothing is migrated,
  and an older version reading the file ignores them. `theme_mode` takes
  `system`, `full` or `mono`; a value a version does not know reads as "not
  chosen" rather than costing the file.
- A new folder in the data root, `themes/`, created empty. It is packed into a
  backup and replaced by a restore, like `locales/`.

## [0.11.2] — 2026-09-26

**A bigger model on a smaller card, and a long page read whole.** The managed
`llama-server` now takes the arguments the settings have no field for — measured,
`--n-cpu-moe 20` brings a 26B mixture-of-experts model down from 17.3 GB of video
memory to 8.4 GB. And a page the assistant fetches arrives whole up to a million
characters and can be searched in the same reply: asked about the last chapter of
an 81-page specification, the assistant finds it with one search instead of
guessing its way through the pages.

### Added
- **Extra arguments for the managed `llama-server`.** Each managed section —
  the assistant's, impersonation's and the embedder's — ends with an *Extra
  arguments* field: anything llama.cpp takes that the settings have no field
  for, added to the end of the launch line. A large mixture-of-experts model
  now fits a smaller card without leaving managed mode — measured, `--n-cpu-moe
  20` took gemma-4-26B-A4B from 17.3 GB of VRAM to 8.4 GB. A flag one of the
  section's own fields sets is refused with the field named, and so are flags
  that would lock the app out of its own server, give the server a shell for
  whoever reaches its port (`--tools`, `--agent`) or have it download models
  (`-hf`) — for those, run `llama-server` yourself in external mode.

### Changed
- **A fetched page can be up to 1 000 000 characters** (was 400 000), so a long
  specification — this project's own among them — now arrives whole.
- **`mindfork setup --verify` says how to move a busy port.** When something
  else already listens where a server would — on RunPod that is the image's own
  `nginx` on 8001, the embedding server's default — the refusal now ends with
  the `--set` that moves that server's port.

### Fixed
- **A page the assistant just fetched can be searched in the same reply.** Its
  search index used to be built only after the reply, so the search answered
  "no index was built" and the assistant guessed its way through the pages. The
  index now starts as soon as the page is attached and a search waits for it —
  asked about the last chapter of an 81-page page, the assistant finds it with
  one search. Without an embedding server the page is offered for reading only.
  A search also names the files it could not look at, or only partly, and why.
  The same for a YouTube transcript; a file attached with `/file attach` and
  asked about at once is waited for too. The "searchable" note now comes after
  "attached" and no longer splits a reply in two.
- **A page cut at the size limit says where it ends.** The assistant is told
  the section the text stops in, how much was left out when that is known, and
  that nothing can fetch the rest; the attachment itself carries the cut at the
  top and a marker where the text stops, instead of breaking off mid-word.
- **A Markdown page (`text/markdown`) can be fetched.** It used to fail with
  "no readable text"; a plain-text page is also no longer described as
  "extracted from HTML".
- **Double spaces in the Russian hint of the Batch field** are gone.
- **A managed server that will not start says why.** When `llama-server`
  refuses its arguments, the status now shows its own message — *"refused to
  start: error: invalid argument: …"* — instead of guessing at a corrupt model
  or a lack of memory.
- **`LLAMA_API_KEY` in your environment no longer locks the app out of its own
  server.** The managed servers inherited it, came up reporting ready, and
  refused every request. They no longer receive it, nor the other llama.cpp
  variables for the options the new field refuses.
- **Links no longer underline the wrong line while a file is indexed.** In
  Windows Terminal, hovering the line under a link during indexing underlined
  that line and showed `Invalid URI`: the indexing spinner redrew the screen so
  often that the terminal never updated where the links were. The spinner now
  redraws only when its glyph changes, and turns at an even pace.

## [0.11.1] — 2026-09-22

**The install script works on a rented pod.** 0.11.0's line failed on RunPod
before it had unpacked a single file; the first real run found it, and this
release carries the one-flag fix and the test that would have caught it. With
the archive unpacked by hand, the rest of the line — llama.cpp with CUDA, the
sandbox, a 31B model verified at a 131k context — ran on that pod as designed.

### Fixed
- **`install.sh` failed on RunPod** — and on any container that runs as root
  without the right to change file owners. The archive records the CI runner's
  user, `tar` run as root tried to restore it, and every file was refused. The
  script no longer asks for it (the files are yours), and the test suite now has
  that shape of container in it.

## [0.11.0] — 2026-09-21

**From a bare Linux machine to a local model that answers, in one line.** A new
command installs the Python sandbox and llama.cpp and writes the model, its
projector, the embedding model and the context into the settings — checked
before anything is downloaded, and started once to prove it loads; an install
script puts the app itself on the machine first. Written for a rented GPU box
that is new at every stop, and just as good on a desktop. And `llama setup` can
install CUDA builds on Linux, which it had been refusing.

### Added
- **`mindfork setup` — a working local engine from one command.** For a machine
  that is new every time (a rented GPU box, a container), and any other:
  `mindfork setup --sandbox --llama cuda-12 --model … --mmproj … --embed-model …
  --ctx 32768 --verify` installs the Python sandbox and llama.cpp, writes the
  model, projector, embedding model and context into the settings and switches
  the engine to managed mode — no settings screen in between. Paths and keys are
  checked before anything is downloaded; a step that fails does not stop the
  others, and running the same line again repeats only what is missing.
  `--set engine.managed.sessions=4` reaches any other setting, and `--verify`
  starts the servers once and reports how long they took to load, the context,
  whether the model takes images — or why it did not start.
- **An install script for Linux, and a recipe for a rented GPU box.** `curl -fsSL
  …/releases/latest/download/install.sh | sh` unpacks the portable build, checks
  it against the release's checksums, installs the one system library a bare
  image lacks, and can hand the rest of the line to `mindfork setup`. It is safe
  to run again: on RunPod, where a stopped pod loses everything outside
  `/workspace`, the same line puts back what is missing in seconds
  (docs/install.md §1, §3.4).
- **`mindfork llama setup --backend cuda-12` — a backend family.** llama.cpp
  renames its CUDA builds whenever it moves to the next toolkit (`cuda-13.3`
  became `cuda-13.4` inside two weeks), so a command you had saved stopped
  working. A family installs the one build of it on offer; one that fits two
  backends (`cuda`, `sycl`) is refused and both are named.

### Fixed
- **`mindfork llama setup` refused every CUDA build on Linux.** llama.cpp has
  published CUDA builds for Linux since mid-September 2026, but the command
  looked for their runtime archive under the name the Windows one has, found
  nothing, listed the backend as "no CUDA runtime published" and would not
  install it.
- **The installed llama.cpp's version read as a log line.** Recent builds print
  a log line ahead of their version, so `llama setup` showed that line instead —
  and the check that the binary you got is the build you asked for stopped
  checking, without saying so. The version is found by what it says now, and a
  binary that names no build number is reported as such.
- **`llama setup` could pick a half-uploaded build.** With no `--build`, it
  takes the newest build that actually has the backend you named, complete,
  instead of the newest with anything in it.

## [0.10.2] — 2026-09-20

**For data that lives on more than one computer.** A new command says which copy
is the newest and what each one holds that the other lacks — without restoring or
changing anything — and opening a chat no longer flashes the one you were leaving.

### Added
- **`mindfork stats` — which copy of your data is the newest.** With the data on
  several computers, one command now prints when the last message was written,
  how many chats and messages there are (and how many are deleted), the attached
  files, images, projects, notes and the knowledge base — for the data on this
  computer, or for a backup archive without restoring it
  (`mindfork stats copy.zip`, with `--password` for an encrypted one). It only
  reads: nothing is created or unpacked, so it is safe while the app is open, and
  an encrypted archive is never written out decrypted. The summary ends with a
  fingerprint: two computers that print the same one hold identical data.
- **`mindfork stats --compare` — what each copy holds that the other lacks.** The
  newest copy is not always the most complete one. Take a snapshot on the other
  computer (`mindfork stats --json > laptop.json`, a small file with no message
  text in it) or use a backup archive of it, and `--compare` prints a verdict —
  identical, this copy has everything, the other has everything, or each holds
  something — and the lists behind it: chats only here, only there, continued
  here or there, and **diverged** (one chat continued on both computers). Chats
  are compared by the ids of their messages, not by counts or dates, so a chat
  continued on two machines is never reported as merely "newer there".

### Changed
- **`restore` asks for the password on stderr**, so redirecting a command's output
  no longer hides the question. And when the password that fails is the one saved
  in the settings, the message says that and points at `--password`, instead of
  "wrong backup password" for a password you never typed.

### Fixed
- **Opening a chat no longer flashes the previous one.** Picking a chat in the
  chat list showed the conversation you were leaving for a fraction of a second
  before the one you asked for. The list now stays on screen until the chat is
  ready, so the switch is a single step — and the same goes for a new chat, a
  clone, a search hit and a run opened from the tasks screen. A clone that is
  refused now says so in the list instead of in the chat behind it.

## [0.10.1] — 2026-09-19

**The first release that also goes to a package registry.** Nothing on screen
changed; what did is where the program can be installed from, and one line in
your shell profile if you read its logs.

### Added
- **`cargo install mindfork`.** The package is published to
  [crates.io](https://crates.io/crates/mindfork) as `mindfork` — the repository
  keeps its `-rs`, which says "written in Rust". It builds from source and
  installs the binary alone, so the spellcheck dictionaries are not part of it
  and the portable data directory lands next to the installed executable;
  [docs/install.md](docs/install.md) §1 says what that means and how to change
  it. The prebuilt archives, the Linux packages and the Windows installer carry
  the dictionaries and every licence text, and remain the recommended way in.

### Changed
- **The log filter is `mindfork`, not `mindfork_rs`.** `MINDFORK_LOG` takes
  crate names, and the crate was renamed for the registry — so a filter written
  as `MINDFORK_LOG=mindfork_rs=debug` no longer names anything in this program,
  and the lines it used to turn on stay off. Write
  `MINDFORK_LOG=mindfork=debug`.
- **The crypto stack that encrypts stored API keys moved up a generation**
  (`sha2` 0.10 → 0.11 with `hkdf`/`hmac` to match, on Linux). The derived key is
  byte-for-byte the one the old crates produced — pinned by a test against a
  vector measured on them — so keys stored by an earlier version keep opening.

## [0.10.0] — 2026-09-18

**The first public release.** Everything before this shipped to a handful of
people who knew where to look; this is the one a stranger downloads. Most of the
work behind it is invisible on screen and only shows up when something would
otherwise have gone wrong: a Windows binary that starts on a clean machine, file
tools that cannot reach outside the folder you give them, a sandbox with no route
to your own network, the licence of every dependency travelling with every
download, and a release that is checked against this changelog before it is
built. What you *will* notice: you now pick a model from the provider's own list
instead of typing its name, a thinking model's answer is no longer cut off in the
middle, and there is a manual.

### Added
- **A manual.** [docs/manual.md](docs/manual.md) is the document the project did
  not have: how the app is actually used — the screens and how to move between
  them, what it remembers and where each memory lives, files and images and an
  attached code project, the tools and what each switch opens, the settings worth
  knowing early, the full list of keys and commands, and what to do when
  something goes wrong. [docs/README.md](docs/README.md) is the index over it and
  everything else.
- **Pick the model from a list, instead of typing its name.** `Enter` on a model
  field in settings — the assistant's, impersonation's or the embedder's — asks
  the provider what it serves and shows the list, with a filter line to type into
  and `Ctrl+R` to ask again; the first row of the list is still "type a name by
  hand". Where a provider says what a model is for, the list is narrowed to it
  (Gemini, xAI and Anthropic do; the embedder's list then holds embedding models
  only); where it says nothing, everything it lists is offered — ordered so that
  the ones whose names look like image, audio or embedding models sit at the
  bottom rather than the top, newest first within each group, with the models the
  provider is retiring marked. Nothing is ever hidden: whatever the provider
  lists can be chosen. Nothing is requested until you open the list,
  and if there is no list to show — no key yet, no answer, an address that serves
  no catalogue — the field works exactly as before and says why. The hint on those
  fields has stopped naming example models: it points at the list instead, which
  cannot go out of date.
- **The Windows installer can put `mindfork` on `PATH`.** A box on the "Additional
  tasks" page, **off** by default: with it, `mindfork llama setup` and the other
  commands the app suggests work from any terminal instead of only from the install
  folder. It is added once however many times you upgrade, and removed when you
  uninstall.
- **Every download now carries the licences of what it is built from.** The archives, the
  Linux packages and the Windows installer include `THIRD-PARTY-NOTICES.md` — the licence
  text of every Rust package the binary is built from, generated for that exact release —
  and the licences of the vendored syntax grammars under `licenses/syntaxes/`. The `deb`,
  `rpm` and Arch packages also carry the privacy policy, which until now only the archives
  and the installer had.

- **A gateway's own catalogue now configures the app.** Point `external` mode at a
  service that publishes one (OpenRouter and the like) and two things stop being
  your job: long chats are compacted automatically, measured against the window
  the catalogue gives for the model you named — before, that number had to be
  typed in or nothing was ever folded — and the sampling settings show only the
  parameters that endpoint actually takes, instead of the full local-model set of
  which it silently drops half. The same narrowing reaches the assistant's own
  `set_sampling` and the per-message record of what was applied. A typed context
  window still wins, and nothing changes against a local server, which publishes
  no catalogue.
- **A fresh install says how to connect a model.** An empty chat with no model
  configured lists the ways to start — a cloud provider in the settings (`Ctrl+P` or
  `/settings`), a local llama.cpp build through `mindfork llama setup`, or
  `mindfork demo` to look around — and sending a message there points at the settings
  instead of answering "LLM server is not configured".

### Fixed
- **A managed server would not start with "No mmap" ticked.** llama.cpp replaced
  `--no-mmap` with `--load-mode` and then removed the old flag entirely, so any
  current build — including the one `mindfork llama setup` installs — refused to
  launch with `error: invalid argument: --no-mmap`. The app now asks the binary
  which spelling it takes and sends that one, so the box works both on a current
  llama.cpp and on an older one you already have. The setting's row is labelled
  "No mmap" rather than by a flag name that depends on the build.
- **A thinking model's answer is no longer cut off in the middle.** The reply limit
  counts the model's own reasoning on every provider that charges for it that way,
  and the shipped limit of 2048 tokens was set before any of them did: measured on
  Gemini 2.5 Pro, a school arithmetic question spent 1697 tokens thinking, left 347
  for the answer, and the reply ended mid-explanation. The default is now 16384 —
  a limit you typed yourself is kept as it is.
- **A local model server is no longer started without a model.** With a llama.cpp
  build installed and no GGUF chosen, the app started the server anyway; it came up
  in a mode that answers "ready" while refusing every message, and could have
  downloaded a model from the internet on its own. It now says the model is not
  configured, and points at the setting — the same guidance an empty chat shows.
- **The app no longer keeps running after the part that answers has stopped.** If
  that part failed, the interface stayed up, accepted messages and answered none of
  them, for as long as you kept trying. It now closes with one line saying so and
  where the log is; what was written before the failure is saved.
- **A startup error no longer disappears with its own window.** Double-clicked from
  Explorer, mindfork gets a console that Windows closes the instant the program
  exits — so "another copy is already running", a broken settings file or a data
  folder that cannot be opened flashed by unread. In that window the program now
  waits for Enter. Started from a terminal, nothing changes.
- **On a clean Windows the app now starts.** The binary needed `VCRUNTIME140.dll`, part of
  the Visual C++ redistributable — a library Windows does not include and the installer
  did not bring — so on a machine that had never installed a C++ application it failed
  with a missing-DLL dialog before showing anything. The runtime is now built into the
  binary, which costs it 365 KB.

- **Starting mindfork without a terminal no longer hangs.** With its output redirected
  to a file or a pipe, or with no console, the app filled that output with screen codes
  and waited for keys forever. It now says it needs a terminal and exits with code 2,
  creating nothing; `mindfork demo` the same.
- **A failed chat search no longer writes what you searched for into the log**, which
  the privacy policy says never holds message text.
- **A chart from `python_exec` is no longer described to the model as shown when it was
  not.** On a model that cannot see images — a local server without its projector, or a
  text-only model behind a gateway — the chart's line in the result said it was shown
  while a note below said it was not. The line now says it was not shown and why; on a
  model that sees, it reads as before.
- **A chat with images keeps working after a switch to a model that cannot see them.**
  An image stays in the chat's history and was sent again on every turn, so once the
  model changed to one without vision — a local server started without its projector,
  or a text-only model behind a gateway — every message in that chat failed with
  "image input is not supported" or "No endpoints found that support image input". The
  images now go as a note telling the model it cannot see them, so it says so instead
  of guessing, and the chat mentions once that they were not sent. They are still in
  the chat and reach the model again after switching back to one that sees.
- **A text-only model behind a gateway no longer breaks a chat with an image.** In
  `external` mode against a service that publishes a catalogue (OpenRouter and the
  like), an image sent to a model that cannot see one was refused with "No endpoints
  found that support image input" — and, since the image stays in the chat's history,
  so was every later message in that chat. That includes a chart from `python_exec`,
  with nothing attached by hand. The app now reads from the catalogue whether the model
  takes images: `/image attach` refuses up front and says to pick a vision model, and a
  tool's picture is kept back with a note telling the model it has not seen it. For a
  model that does take images, attaching one no longer warns that the engine cannot say.
- **A reply the provider's content filter stopped now says so.** OpenAI, Anthropic,
  Gemini, OpenRouter and other OpenAI-compatible servers each report when their
  moderation cut a reply short, and the app showed the fragment as a finished answer
  — or, with OpenAI, as a reply that hit the length limit, suggesting `/continue`,
  which only meets the same filter again. The fragment is kept with a note saying
  why it ends there; impersonation says the same under the draft, and a subagent
  tells the assistant that delegated to it. Gemini's English "did not produce a
  response" line no longer lands inside the reply itself.
- **The thinking switch works through a gateway.** In `external` mode against a
  service that publishes a catalogue (OpenRouter and the like), turning thinking on
  did nothing unless a reasoning effort was also chosen, and turning it off did not
  stop a model that reasons by default — the gateway never read the field the app
  sent. It now receives the switch in its own spelling. Thinking is on in the default
  settings, so models there that reason only when asked (Claude Haiku 4.5, Sonnet 4.6,
  Gemma 4) now **do** reason — and spend the tokens — unless you switch it off. A model
  that must always reason is not asked to stop, and a local server is unchanged.
- **`/file open 1` works.** The number `/file list` shows can now be typed with or
  without its `#` — in `/file open`, `/file remove` and `/image remove` — where before
  a bare `1` was refused as "not attached" and only the file's name worked. A number
  no file has is answered with the numbers there are, and a file actually named `1`
  is still reached by that name.
- **A chart or screenshot from a tool reaches the model through a gateway.** On
  OpenRouter and similar services some providers refused a request whose tool
  result carried a picture, and some quietly dropped the picture — after which
  the model described an image it had never seen. Where the app is talking to a
  gateway, a tool's pictures now travel in a message of their own right after the
  tool's result, which every provider measured reads. A local server is sent
  exactly what it was before.
- **`/continue` no longer corrupts a reply through a gateway.** Through OpenRouter
  and similar services most models do not resume a partial reply — they start the
  answer over — and the app stored that new answer glued onto the old fragment
  (`…the capital of France isThe capital of France is Paris.`), with no error. On a
  gateway `/continue` now resumes only the models measured to continue there
  (Claude up to the 4.5 generation, Gemini) and says so for the rest, pointing at
  `/regen`; the note after an interrupted reply no longer offers `/continue` where
  it would refuse. A local server, which publishes no catalogue, is unaffected.
- **Auto-titles, compaction and impersonation work on a gateway whose model always
  reasons.** Those three run with reasoning turned off — and a service that cannot
  turn it off (OpenRouter with DeepSeek R1, for one) answered them with an error,
  so a chat never got its title, long conversations were never compacted and
  `Ctrl+U` did nothing, while ordinary replies kept working and nothing said why.
  The app now asks again without that setting and remembers the answer for that
  server. Nothing changes against a local server, which accepts the request.
- **A gateway's "thoughts" reach the feed.** Connecting `external` mode to a
  cloud gateway (OpenRouter and the services that copy its API) meant a
  reasoning model answered with its thinking invisible: the app looked for the
  field name a local server uses, the gateway sends its own, and the difference
  was silent — a model that thinks and a model that does not looked exactly the
  same. Both names are now read. Nothing changes for a local `llama-server`.

### Changed
- **The README is a front page again** — a third of its former length: what the
  app is, the screenshots, how to install it and connect a model, and links out.
  The keys and commands moved into the manual, where they are no longer competing
  with an introduction.
- **A second copy of mindfork exits with an error code** (2, the code it already
  uses when it refuses to start) instead of reporting success.
- **An interface language you add yourself falls back to English** for anything it
  does not translate. It used to fall back to Russian, from the days when the
  program's own texts were written in Russian; the translation template
  `mindfork locales export` writes is English for the same reason.

- **Setting up a gateway in `external` mode is written down** (install.md §3):
  the model name a gateway requires, the context window you have to type in
  yourself — without it long chats are not compacted automatically — and which
  of the sampling settings actually survive the trip.
- **`mindfork llama setup` sends no credentials.** A `GITHUB_TOKEN` in the environment
  used to be sent to GitHub; it is no longer read, since the privacy policy promises no
  variable is read for a key you did not name. Behind a shared address GitHub's limit of
  60 requests an hour can refuse the command — it resets within the hour.
- **The privacy policy now matches what the app does.** It was missing the llama.cpp
  download, the `/props` and `/models` requests the Grok cloud receives, several things
  sent to the embedding service, the pages `fetch_url` attaches whole, the environment an
  MCP server inherits, what a backup contains and the working folder of a Python run —
  each written from the code, in English and Russian, in the installer and on the site.
- **The file tools need a folder to work in.** `fs_read`, `fs_write` and `fs_list` used
  to reach the whole disk while the sandbox directory was empty; now they refuse until it
  is set, and tell the assistant which setting that is. If you had them on with the row
  empty, set it (Ctrl+P → Tools → Sandbox directory); `C:\` or `/` still gives the whole
  disk, as a choice rather than a default.
- **With confirmation on, a background sub-agent is not given dangerous tools.** It used
  to run them without asking, since no one is there to ask; now it plans without them.
- **`python_exec` says when its network is off.** The runtime's own prompt about the
  missing flag used to land in the output as if the script had printed it; the result now
  says the network is off, where the setting is, and what to do instead.

### Data

- **`settings.json` 2 → 3**: the default reply limit rises from 2048 to 16384
  (above). A limit left at the old default is raised; one you set yourself is left
  alone. As with every schema change, the file is backed up before it is migrated.

### Security
- **A TLS flaw in the library every network request goes through is fixed.** The TLS
  stack accepted handshake messages sent at the wrong encryption level instead of
  closing the connection, so a server could send in plain text what must be
  encrypted. Nobody on the network could alter or complete a handshake with it, and
  the fix is an updated dependency (rustls).
- **Two flaws in the XML parser that reads DOCX files are fixed** (`/rag add` on a `.docx`),
  and a withdrawn version of a cryptography package no longer goes into the build.
- **What builds a release is pinned and verified.** The package builder for the Linux
  packages used to be downloaded from an unsigned repository at whatever version it served
  that day, and every build step was named by a tag its author can repoint. Both are now
  fixed versions checked against a hash, and a release is published as a draft after its
  version has been checked against the source — so what you download is what this
  repository's code says it is.

- **The Python sandbox's network no longer reaches this machine.** Code the model runs
  could open connections to services on your own computer and to your local network — a
  router's page, a database, a company wiki — because the sandbox was given the host's
  network whole. It now reaches public addresses only, refusing the same ranges the web
  tools refuse; `tools.web_allow_private` lifts both, as before. Downloading data from the
  internet still works.
- **Code the model writes runs without your API keys.** The local Python interpreter and
  the code workspace's build and test commands started with the whole environment, so any
  key exported in the shell that launched mindfork was readable by a script the model
  wrote, or by a build script it had just edited. Those variables are now removed for
  those two; `llama-server` and MCP servers, which you chose to run, are unchanged.
- **On Linux your data folder is yours alone.** It was created with the system default,
  which usually lets every other account on the machine read your chats and the encrypted
  keys. The folder is set to owner-only at every start, including folders older versions
  created, and new files are written the same way.
- **A page `fetch_url` retrieves is read under a size ceiling** (32 MB), counted as it
  arrives, so a model-chosen address cannot fill memory with a multi-gigabyte download. A
  page past it is refused with a message saying so.
- **The assistant's file and project tools can no longer reach mindfork's own folders.**
  A file tool given a whole drive, or a project that contains the data folder, could read
  every stored key and conversation, or rewrite the settings so that something would run
  at the next start. Those folders are now refused whatever the tools were given.
- **A symbolic link can no longer carry a write out of the allowed folder.** A link whose
  target did not exist passed the folder check by its own name, and the write followed it
  outside — say, a cloned repository's link into an autostart folder.
- **The project tools no longer write under `.git/`**, where a hook would run at your
  next commit. Reading there still works.

## [0.9.9] — 2026-09-13

### Added

- **A memory limit for the local Python interpreter** — in Settings, the Python group in local mode now has a per-process memory limit (Windows only). A script that tries to take more gets a `MemoryError` instead of the machine's memory, and so does any process it starts. Off by default, and separate from the sandbox's limit, since the sandbox needs about a gigabyte just to start.

- **The local-interpreter mode exchanges files too.** Running Python on your own machine
  instead of in the sandbox used to mean the assistant's code could neither read this
  chat's files nor save anything for you. It now works exactly as the sandbox does: the
  call names the files it needs, each is copied in before the code runs, and what the code
  saves comes back into the chat's files and into `/file list`. Nothing else changes about
  the mode — it is still your machine, with your permissions and your network.

- **Opening a chat's file in the system**: `/file open <name|#N>` opens one of the files
  `/file list` shows — an attachment, a file the assistant saved, an image of the
  conversation — in whatever application the system uses for it, and `/file folder` opens
  the chat's files folder. Only document types (images, pdf, csv, txt, md, json, xlsx,
  docx) open directly; anything else — a script, a shortcut, an HTML page the assistant
  wrote — opens the folder it sits in instead, so nothing the assistant produced can run
  by being opened. The path is always printed, so a file the system will not open is a
  copy-paste away.

- **Files into the Python sandbox.** The assistant's code can now read this
  chat's files: it names them in the call, by the number `/file list` shows or by
  name, and each is copied into the sandbox before the code runs. Attachments go
  in as their text, stored files and pictures as themselves. The copies are the
  sandbox's own — changing one changes nothing here, and only what the code saves
  to `/w/out` comes back — so a chart or a table one call made is readable by the
  next. `/file attach` now also **keeps the file itself**: a workbook, a zip or
  any other binary is no longer refused (it is kept with the chat, and only code
  can read it), and a PDF, DOCX or web page keeps its original beside the text
  the assistant reads; the two are one entry in `/file list`, and removing it
  removes both — never your own file. `/file list` also shows the chat's
  pictures, with the same numbers the assistant uses. When *Confirm dangerous
  tool calls* is on, the confirmation now states which files would go into the
  sandbox, their sizes and whether it has network access.

- **Files out of the Python sandbox.** What the code saves directly into
  `/w/out` — a matplotlib chart, a CSV, a workbook — is kept with the chat, in
  `data/files/<chat-id>/`, and the call's card shows the folder and every file. A
  PNG or JPEG is also shown to the model, so it can check the chart it drew;
  *Show charts to the model* under Settings → Tools → Python turns that off. Up to
  10 files and 50 MB a call; a file of a name already saved gets a numbered copy
  rather than overwriting the first. `/file list` shows stored files after the
  attachments, `/file remove` deletes them, and backups include them.

- **More packages in the Python sandbox.** `mindfork sandbox setup` now also
  installs sympy (symbolic maths), networkx (graphs), lxml, pyyaml, regex,
  feedparser, openpyxl and pypdf (reading Excel and PDF files), tabulate
  (Markdown tables from pandas), pillow and matplotlib — about 28 MB more to
  download. An existing sandbox gets them by running `mindfork sandbox setup`
  again, which fetches only what is missing. matplotlib is installed and draws
  correctly.

- **`mindfork llama remove <id>`** deletes a downloaded engine build from
  `data/llama/` — by the name `mindfork llama installed` prints, or by a
  bare backend name while only one build of it is installed. If the
  settings point at that build the command refuses and says which fields
  do, so it cannot quietly leave them aiming at nothing; `--force` deletes
  anyway. It then reports how much was freed and what an empty
  *llama-server binary* field resolves to now. There is deliberately no
  `--all` and no automatic prune.

- **The engine binary is found, not just typed.** The *llama-server binary*
  field may now be left empty: the app takes the build `mindfork llama
  setup` installed last, or a `llama-server` sitting next to the
  application — so downloading one, or unpacking a llama.cpp archive beside
  `mindfork`, is enough to run in managed mode with nothing to type. A bare
  name like `llama-server` is looked for beside the application and then in
  `PATH`; a path you actually typed is used exactly as written. The same
  applies to the impersonation server and the embedder, which run the same
  binary.

- **The engine, downloaded.** `mindfork llama backends` lists the
  llama.cpp `llama-server` builds published for your OS and architecture —
  `cpu`, `vulkan`, `cuda-13.3`, `rocm-10.0`, … — with their download sizes,
  and `mindfork llama setup --backend <id>` fetches one into
  `data/llama/<backend>-<tag>/`. Every file is checked against the sha256
  the release publishes, an interrupted download resumes instead of
  starting over, and a CUDA build brings the CUDA runtime with it (without
  it the backend does not load and the server quietly runs on the CPU).
  When it is unpacked the command runs the binary and reports the build
  number and the compute devices it found, so a GPU backend with a missing
  driver says so instead of pretending. `--build <tag>` pins a build,
  `mindfork llama installed` shows what is on disk, and several builds can
  live side by side. The list of backends is read out of the release, so
  one that upstream adds or renames appears without an app update.
  `--set-binary` puts the path into the settings for you once the install
  succeeds — the assistant's engine always, the impersonation engine and
  the embedding server only if they had no path of their own; the engine
  mode is never switched behind your back.

- **A note when the server processes prompts slowly.** A local
  `llama-server` looks at its queue only between batches of prompt tokens,
  so a background request stopped or displaced during its prompt holds its
  slot for a whole batch — tens of seconds on a CPU. The app now reads the
  server's own timing of every prompt — the history compression's
  request, the background reflection and consolidation runs, a page
  summary a tool asked for, the automatic title and, on the shared
  engine, impersonation (whose prompt is the whole conversation, processed
  afresh) included,
  the prompts a server that kept its cache still processes whole — and, once per server session, says in the feed how
  fast prompts are processed, how long such a hold would be, and the one
  change to make: the *Batch (-b)* setting for a managed
  server, `-b 256 -ub 256` on the launch line for an external one. Nothing
  is said on a GPU host, on the clouds, or where the batch is already
  small.

- **A limit on how long quitting waits for background work.** *Tools* →
  *Quit: wait for background work (s)*: empty — wait until every task has
  landed (each has its own run time limit); a number — at most that many
  seconds; `0` — leave at once.

- **`/tasks stop <kind>`.** The typed route to stopping one of the app's own
  background tasks — `reflection`, `notes`, `self` or `compact` — for a
  terminal where `F6` on the tasks screen never arrives. Bare `/tasks stop`
  stops the only task running; with several running it lists them, with none
  it says so; `/tasks stop all` stops every one running. `/tasks` on its own
  still opens the screen.

- **A batch setting for the managed server.** *Performance* → *Batch (-b)*:
  how many prompt tokens `llama-server` processes per pass. Empty means
  auto — 256 when *GPU layers* is 0, the server's default otherwise; a
  number is passed as is. Changing it restarts the server.

- **Stop the app's own background task.** On the tasks screen (`F7`) `F6`
  now also stops one of the app's own tasks — a reflection, a consolidation,
  a history compaction — when its row says *running* or *waiting*, not only
  a background run. The task lands as cancelled: nothing it already wrote is
  undone, it is not counted as a failure, and the next scheduled one runs as
  usual; a `/compact` you asked for answers with a short notice.

- **A tasks screen.** `F7` (or `/tasks`) shows everything the app is doing
  in the background on one screen: every sub-agent and dialogue run across
  all your chats — the ones running, with the round and tool they are in and
  how long they have been out, then the ones that landed, with how they
  ended — and the app's own quiet work (reflection, consolidation, history
  compaction) as running or idle. `Enter` opens a run's transcript, `P` its
  chat, `F6` stops a running background run, and `Esc` from a chat opened
  there brings you back to the list.

- **Dialogues in the background.** The same switch that offers background
  sub-agents now also offers `start_dialogue`: the assistant stages a
  directed scene between two personas, gets its `chat://` address at once,
  and keeps talking to you while the scene plays out — its closing result
  arrives later as a task notification, exactly as a background sub-agent's
  does. The transcript is a row of the chat list while it runs and streams
  line by line if you open it, `F6` there stops it (as does
  `/subagents stop [n]`), and the cap counts scenes and sub-agents together.
  The director reads the conversation as it was when you asked for the
  scene. The setting is now called "Background runs (subagent/dialogue)".

- **Sub-agents in the background.** Switch on "Subagent: background runs"
  in Settings → Tools and the assistant gains `start_subagent`: a
  delegation that returns at once — the assistant keeps answering you while
  the sub-agent works, past the end of its own reply — and whose result
  arrives later as a **task notification** in the chat, worded for the
  assistant to read; when the chat is open and idle the assistant replies
  to it by itself ("Subagent: report background runs", on by default),
  otherwise the note waits for your next message. The run is a row of the
  chat list while it is out and its transcript opens as it streams;
  `Esc` stops your reply and not the run — `/subagents stop [n]` does, as
  does `F6` on the run's own open transcript, where `Esc` just takes you
  back; taking back the exchange that started it, or quitting, ends it and
  says so on its transcript. A result that arrives while you are looking
  somewhere else marks its chat **unread** in the chat list until you open
  it, so nothing waits for you unannounced. A background run never asks you to confirm a
  tool call: switch off the tools you would not let run unattended. Up to
  "Subagent: background runs at once" (2) may be out at a time; the
  status bar shows how many.
- **Several sub-agents at once.** When the assistant delegates several
  tasks in one reply — several `call_subagent` calls at once, the way Claude
  Code fans out its agents — they now run **in parallel**: "Subagent:
  parallel runs" in Settings → Tools says how many at a time (**1** by
  default, so nothing changes until you raise it), each run is its own row
  under the chat while it runs, the status bar counts them, and their
  results land in the order the assistant asked. Their streams share the
  engine's sessions (below): with one session they take turns round by
  round, with more they stream together. Above 1 the tool's description
  tells the model it may delegate several tasks in one reply — measured to
  make even a small model do so every time.
- **Parallel tool calls.** The reads and page fetches the assistant issues in
  one reply — two files, three pages — now run **at once** on a cloud engine
  (4 at a time by default); a local engine keeps the round one call after
  another until the new "Parallel tool calls" setting, beside "Sessions" on
  the engine's Model tab, is raised. Only tools that change nothing run
  together, and the results land in the assistant's order.
- **A "Parallel sessions" setting for the assistant's engine.** Every engine
  mode (managed, external, and each cloud provider) has its own `sessions`
  — how many request streams the app may keep open against that engine at
  once. It is **1** by default, and then nothing changes: the assistant and
  its sub-agents take turns as before. Above 1 a managed `llama-server` is
  launched with `-np N --kv-unified` (N slots sharing the one context pool
  `-c` sizes — no extra memory), and the field's hint shows how many slots
  the running server reports. Measured on one RTX 4090: two sessions gain
  little on a 31B, four gain 2.9× on Qwen 3.6 27B.

- **The spellcheck dictionaries now say where they come from — and carry their
  licences.** They are somebody else's work, redistributed with the program, and
  until now nothing in the release said whose or under what terms. Each
  dictionary's origin, version and licence is recorded in
  `dictionaries/SOURCES.md`, and the licence texts are installed next to the
  dictionaries themselves (`data/dictionaries/licenses/`) in every archive,
  package and install.

- **The privacy policy is readable in the app.** `F1` → the tab that used to be
  "Disclaimer" is now **"Legal"** and carries both documents — the disclaimer
  first, then the policy, in the interface language. One tab rather than two
  because the tab strip has no room for a seventh, and renamed because a tab
  called "Disclaimer" holding a privacy policy is a tab nobody looks in for one.

- **A privacy policy, and the installer shows it.** `PRIVACY.md` says what the
  program keeps on your machine, what leaves it and which setting of yours has
  to be on first, and what reaches the author — which is nothing. The Windows
  installer now has a page for it, after the disclaimer, in the language the
  wizard is running in; the file is installed next to the program and ships in
  the release archives, with a Russian translation beside the two the project
  already had.

- **A place of your own for spellcheck dictionaries.** In an installed (not
  portable) build the dictionaries that come with mindfork live next to the
  program, in a folder you are not meant to write to — so the data folder now
  gets its own `dictionaries/` at startup, with a short `README.txt` in your
  language: which two files a dictionary is (`<name>.aff` + `<name>.dic`),
  where ready-made ones are published, and that a dictionary you add under the
  name of a bundled one replaces it. The file is written once, when the folder
  is created: delete it or edit it and it stays that way.

- **The assistant can name its language model — and tell you when it changed.**
  Two new tools, on by default: `get_llm_name` answers "which model are you?"
  with the model actually generating the reply (or says honestly that the
  engine does not report a name), and `get_llm_history` lists the profile's
  dated history of model changes — recorded automatically after each exchange
  whose model differs from the last recorded one. The names are deliberately
  distinct from the `get_self_model` family: the LLM is not the assistant's
  stored personality. **The history does not start blank**: on first launch
  after the update, a profile that has none is filled from the conversations
  already on disk — every stored reply records the model that wrote it, so the
  history goes back as far as your chats do, with the real dates.

- **A dialogue of two personas, staged and directed by the assistant**
  (`run_dialogue`). Ask for a scene and the assistant composes two characters,
  writes the opening line, and directs the dialogue as it unfolds — sending a
  character private stage directions, asking for a retake, rewriting a line
  outright — and stops it when the scene reaches its ending. The script shows
  as a child chat under the conversation, each side under its character's
  name, with the director's interventions visible as notes; the assistant's
  reply carries the transcript's `chat://` address. One engine session, one
  request at a time — no extra VRAM on a local model; a new "Dialogue: run
  time limit" setting bounds a runaway scene (30 minutes by default).
  **The open transcript is live**: each line streams in token by token on its
  speaker's side, a director's retake or rewrite updates the view in place,
  and the status bar shows which line is being written — or that the director
  is judging the scene — while the dialogue runs.

- **The self-model screen (`F3`) can be read from either end.** A new setting,
  *Interface → Self-model: observations*, chooses whether the observation list
  starts from the newest or the oldest one. Newest first is the default — what
  the assistant noticed last is usually what you opened the screen for.

- **`/continue` — resume an interrupted reply from where it stopped.** A reply
  cut by `Esc`, by a connection failure, or by the length/context limit can now
  be continued in place: the model picks up exactly at the cut, the text grows
  inside the same message, and a turn interrupted between tool calls resumes
  its tool loop. Works on the local/managed and external (llama.cpp/vLLM)
  engines, on Gemini, and on Claude models up to the 4.5 generation; the
  providers that cannot resume a partial reply (OpenAI, Grok, current Claude
  models) are told apart, and the command says so instead of guessing. The
  notes shown for a cancelled or cut-short
  reply now name `/continue` where it applies — and a reply that hit the
  length limit finally gets a note at all, instead of stopping mid-sentence in
  silence.

- **An external server's model is named on screen, even when you did not name
  it.** Connect to a `llama-server` (or vLLM, LM Studio, a gateway) by URL and
  leave the "Model (opt.)" field blank, and the app now asks the server what it
  is running: the name appears next to the chat title and is recorded on every
  reply, so `Ctrl+P` → Interface → "Model name in the feed" finally has something to
  show in this mode. A file path is shortened to the model's name
  (`D:\GGUF\gemma-4-31B_q4_0-it.gguf` → `gemma-4-31B_q4_0-it`); a name you typed
  yourself always wins; a server that cannot say leaves the caption empty, as
  before.

### Changed

- **An API-key field says whose key it is.** Every row that holds a key now
  names its provider — *OpenAI API key*, *Gemini API key (env)*, *Tavily API
  key (env, opt.)* — in the cloud modes of *Model/server*, *Impersonation*,
  *Memory → embeddings* and *Speech*, and in the *Web search* and *Video*
  groups of *Tools*. One key serves everything that provider does, and the
  four slots can be set to four different providers at once, so a row reading
  just *API key* never said which one it was for. In *external* mode there is
  no provider to name and the field is unchanged.

- **A stopped background task no longer skips what it was about to read.**
  Stopping a reflection or a consolidation (`F6` on the tasks screen,
  `/tasks stop`) before it had done anything gives its window back: the
  same replies are reflected on, or the notes consolidated, after the next
  reply, as if the task had never started. A task stopped after it had
  already written something keeps its place, so nothing is written twice;
  one that had only looked — read its self-model, searched the notes —
  gives the window back. Quitting the app while one runs follows the same
  rule: the next launch picks the task up where it was interrupted — and
  if the task was in the middle of a tool call, the app waits for it to
  finish so the decision is exact: as long as it takes by default, or at
  most the limit set in *Tools* → *Quit: wait for background work*. A
  history compaction that had just finished when you quit is kept rather
  than dropped, and quitting during one no longer pauses.

- **A CPU-only host's server now runs a smaller batch.** With *GPU layers*
  at 0 the app launches `llama-server` with `-b 256 -ub 256`. The server
  looks at its queue between batches, so a background request the app
  cancels while it is still reading its prompt — a compaction or reflection
  your message displaced, a task you stopped from the tasks screen — used
  to hold its slot for the whole default batch (measured: 23 s); now for
  6.5 s, at about a seventh slower prompt processing. A GPU host at its
  defaults is untouched.

- **Your message no longer waits for the app's own request.** When one of
  the app's background requests — a history compaction, a reflection, a
  title — is streaming and your message would not fit beside it on the
  server, the app now cancels that request and makes it again after your
  reply, instead of holding your message until the request ends — what
  remains is the server finishing the batch it is processing (measured: a
  message that waited 46 s on a CPU-only server now waits about 24 s, one
  that waited 5.6 s on a GPU under two). A request yields at most three
  times, then finishes; the impersonation
  preview (`Ctrl+U`) is never cancelled this way. The background tasks'
  time limits no longer count the time they spent waiting for the server.

- **The app's own background requests run one at a time.** The automatic
  title, reflection, the two consolidations, history compaction and
  impersonation on the shared engine now take turns rather than opening
  together after a reply, and each waits for room in the server's context
  pool beside your reply or a background run. The tasks screen (`F7`) says
  which of them is *waiting*.

<!-- cyrillic-ok:start (the ru interface strings this entry is about) -->

- **The tasks screen's Russian section header.** «ПРОГОНЫ» — a literal
  rendering of "RUNS" — now reads «СУБАГЕНТЫ И ДИАЛОГИ», which is what the
  section actually lists.

<!-- cyrillic-ok:end -->

- **Parallel sessions never overfill the server's context pool.** Above one
  session a managed `llama-server` shares one context pool between the
  streams the app keeps open, and when they outgrew it together the server
  ended *every* running conversation at once — two sub-agents dying with
  "Context size has been exceeded" after a minute of visible progress. Now
  every stream reserves what it will occupy (its prompt, corrected by the
  exact sizes the server has already reported in this reply, plus its reply
  cap) and a stream that would not fit waits for room instead. Nothing
  changes at one session, on the clouds, or on an external server that does
  not report its slots; the *Parallel sessions* hint says "waits" where it
  said "fails".
- **A newer British dictionary.** `en_GB` moves from the 2018 word list to the
  current one from its author (V 4.0.9): about 14 000 more stems, so fewer
  correct words get underlined. It is the same variant as before — both
  *organise* and *organize* are accepted — and it now states its licence
  (LGPL v3 or later) in the file itself, with the full text installed beside it.

- **The key hints at the bottom of every screen now sit in the same place, and
  name only the keys that work.** They line up flush with the right edge on the
  chat list, the settings, self-model, changes and search screens, the way the
  chat screen's already did — the four that used to start at the left and fray
  at the right no longer do. And each screen's hints follow what you have
  selected: on the self-model screen (`F3`) an observation no longer offers
  "Enter edit" (observations are deleted, not edited) and `Space` shows only on
  a goal; on the changes screen (`F4`) `↑↓` says *file* or *scroll the diff*
  depending on which pane you are in, and `R` is offered only on a file that can
  actually be put back; in the settings `←→`, `Space` and `Del` appear on the
  fields they apply to. `F1` — which opens the full key list from anywhere — is
  now among the hints on every screen, along with `Ctrl+Q` on the two screens
  that quit without saying so.

- **The self-model screen (`F3`) reads as two named halves.** The
  self-description and the goals now sit under an **"Assistant"** header, and
  the traits, interests and relationship under **"User"** — where you have
  given the assistant or yourself a name in the profile settings, the screen
  uses that name instead of the label, matching the names over the messages in
  the chat. Blank lines now separate every section, and every observation from
  the next, so the model's own prose no longer runs together into one block.

- **The chat list counts messages the way the conversation reads.** The row's
  `N msg` is now the number of messages you see when you open the chat — your
  questions and the assistant's replies. It used to count every stored row,
  including each tool call's result and each round of an agentic loop, so a
  chat with one question and one tool-assisted answer could say "34 msg".
  Subagent transcript rows count the same way.

- **The Russian settings screen names spellchecking in Russian.** The toggle
  under *Орфография* now reads *Проверять орфографию* instead of the <!-- cyrillic-ok -->
  transliterated *Спелл-чек*. The English label is unchanged. <!-- cyrillic-ok -->

- **One word for a subagent, in both languages.** Each interface spelled it
  more than one way, and two spellings could show on the same screen: the role
  header over a subagent's reply disagreed with the label on the tool card that
  started it, and the settings screen with both — three ways in Russian, two in
  English. The unhyphenated spelling now stands everywhere: the feed's role
  header, the transcript rows in the chat list, `/subagents`, the settings
  fields, and the tool descriptions the assistant itself reads, which now match
  the name of the tool they describe.

### Fixed

- **Attaching a large document no longer holds up the app while its copy is written** — `/file attach` keeps the original of a PDF, a workbook or another binary with the chat, and hashing, writing and syncing that copy (up to 32 MB) ran on the loop that handles every command: about a tenth of a second on a fast disk, and as long as a slow or network disk takes. It now happens with the read, in the background.
- **A script's output can no longer pose as the tool's own sections in a result card** — a line such as `files:` or `stderr:` printed by a Python script or a build command opened a section of the card, so the output could show a list of "saved files" that were never saved, or turn the rest of itself red as errors; an ordinary YAML `files:` key did it by accident. Results now say how many lines each section holds, and the card takes exactly those. Results saved before this are shown as before.
- **A Python call can no longer copy a chat's whole file store into one run** — a call may name at most twenty of the chat's files, 100 MB in all; past that it is refused before anything is copied, with the numbers and a way to split the work — and the confirmation popup says so before you approve such a call. And in a chat with no files, naming one is refused with a plain "this chat has no files" instead of a list that ended on its own heading.
- **`sandbox setup` no longer hangs on a stalled step, and a saved chart is not silently lost** — each `wasmer` step the setup runs now has a time limit (ten minutes to unpack or build, thirty for the Python package download), past which the command stops and says which step it was. When collecting the files a Python call saved went wrong, the call reported that it had saved nothing; it now names those files as unreadable and logs the failure.
- **`/file open` says whose file it is, and its note stays in its chat** — a `.py` you attached yourself opened its folder with a note blaming “a file the assistant wrote”; it now says only that the type does not open from here. The note about a launch landed in whichever chat was open when the desktop answered; a success now stays with the chat it was asked in, and a failure is still shown. A stored file's name read back from the chat file is also checked before it is opened, as every other path into the chat's folder already was.
- **The "show charts" switch is shown in local Python mode too** — `tools.python_images` decides whether an image the code saved goes back to the model, and the local interpreter collects its output folder exactly as the sandbox does; the settings row, written when the flag meant nothing there, appeared only in sandbox mode. Off and switched to local, the charts were withheld with nowhere to see why.
- **One name means one file, outside ASCII too** — a handle typed as a name folded case over ASCII only, so a Cyrillic file name typed in lower case did not reach the file the listing had just shown; the listing's own “two items share this name” check folded the same narrow way. Both now fold over Unicode, as the chat's folder always did. Beside them: a very long name whose start is blank no longer survives shortening as an empty name, and an image a tool returns is numbered against the chat rather than the call — two rounds each drawing a chart produced two `tool-image-1.png`, which the model could then not name.

- **A stalled engine can no longer freeze a reply that produced a picture.** Before
  sending an image to the model the app asks the server whether it accepts images — a
  question with no time limit, asked again for every picture in the reply, and one that
  `Esc` could not interrupt. It is now asked once per reply, gives up after five seconds,
  and ends with the rest of the turn when you cancel.

- **Running Python on your own machine no longer reports a finished script as timed out.**
  If the code started a background process, the call waited for that process instead of
  the script — then gave up after the time limit and threw away everything the script had
  printed. It now waits for the script itself.

- **Temporary copies of a chat's files are cleaned up even after a crash.** Each call
  copies the files it needs into a temporary folder; if the app was killed, or something
  the code started was still holding that folder, it stayed on disk indefinitely. Anything
  left over for more than a day is now removed.

- **Naming one file for the code no longer silently names none.** When the assistant asked
  for a single file by name — without wrapping it in a list — nothing was copied in and
  nothing was said: the code then failed to find the file and the assistant tried the same
  thing again. A single name is now accepted, and an argument that makes no sense as file
  names is refused with an explanation instead of being ignored.

- **A run that produced thousands of files no longer floods the conversation.** Everything
  a call could not keep was listed one line per file, with no limit, in a result that then
  rode along in every later request. The first twenty are named and the rest counted.

- **A spreadsheet is no longer mistaken for a picture.** A file whose first characters
  happened to be `BM` — a CSV whose first column is `BMI`, say — was listed as an image,
  kept from the assistant as text, and then failed to display anyway, with two notes
  contradicting each other. Two letters are no longer enough to call something an image.

- **A file name can no longer rewrite itself on screen.** Invisible marks that reverse the
  text after them let a name the assistant chose be shown as something else entirely — a
  program displayed as a document. Those marks are now stripped from stored file names, as
  other forbidden characters already were.

- **The confirmation popup no longer hides the code it is asking you to approve.** When
  the line listing the files going into a call was long enough to wrap — two named files
  is enough — the popup drew one row short and the row it lost was the code itself. It is
  now sized by what it actually draws.

- **"Attach it again" now actually brings a lost file back.** When a chat's copy of a file
  went missing from its folder — a pruned data directory, a half-finished sync — the list
  marked it missing and the assistant refused to use it, telling you to attach the file
  again. Doing that did nothing: the name and the contents matched what was already listed,
  so nothing was written and the next attempt refused all the same. Offering the same file
  again now puts the copy back, and the assistant says so when its own code re-creates one.

- **A failed `sandbox setup` no longer costs you the sandbox you had.** The new Python
  image was put in place first and only then started, so a build that would not run left
  you with a broken sandbox *and* without the working one it replaced — while the app went
  on reporting Python as ready and every attempt to run code failed. The freshly built
  image is now started before it replaces anything: if it does not run, the command says so
  and your existing sandbox is untouched. A build that times out now says that, instead of
  failing with an empty message.

- **A file's number stays that file's for the whole reply.** The assistant is told your
  files as a numbered list before it starts working — `#1`, `#2`, `#3`. If something was
  added while it worked (a page it fetched, a chart it saved), the numbering underneath
  shifted, and a `#2` it had been given could quietly become a different file: the code ran
  against the wrong one, or against a name that no longer existed. Numbers now belong to
  the file they were given for until the reply ends, and anything new gets a number of its
  own after them.

- **Every "you weren't shown this image" note now says it in words that work.** The same
  measurement was run against the rest of them — the notes for a model that takes no
  images, for a picture too large to show, for charts held back by the Python settings or
  by the four-per-call cap, and for an SVG. Where the polite wording left the assistant
  describing a picture it had never seen, it now tells it plainly not to; the SVG note
  still points at saving a PNG instead, because there that is the useful thing to do.

- **A picture a plugin held back is now said out loud — in words that work.** With "Let
  servers send images" off, an image a server's tool returned was dropped in silence: the
  assistant got a result that looked complete and went on to describe a screenshot it had
  never seen. The result now says how many images were held back and tells the assistant
  to say it cannot see them. Measured on a local model, the polite version of that
  sentence changed nothing at all — the assistant invented a description just as often as
  with no note — so the wording is the blunt one.

- **A backup now carries the code workspaces too.** The change journal of a chat's attached
  project — the original of every file the assistant edited, which is what "revert" puts
  back — was left out of `mindfork backup`, so a restored chat could still show what had
  changed but no longer undo it. `workspace/` is packed and restored with the rest of the
  data now.

- **An image a tool returns but the model does not get is now said so.** An MCP
  server's image that was too large or would not decode vanished without a word,
  and a model without vision was sent a tool's images anyway; now neither is sent,
  and the tool's result tells the model it has not seen them.

- **`/file remove` and `/image remove` no longer guess between two items of
  one name.** With `notes.md` attached from two different folders,
  `/file remove notes.md` removed whichever came first and said only
  "notes.md", while `/file list` showed two identical lines. A shared name now
  removes nothing and lists each item's number and path to choose from; the
  listing shows the path wherever a name is shared, and the removal note says
  which one went. `/image remove` behaves the same way.
- **A web page attached to the chat is named after the page, not its site.**
  A long page the assistant reads is attached under a name, and on some sites
  that name was the site's own on every page: every article of an old magazine
  archive carried the archive's banner, every chapter of the Rust Book "The
  Rust Programming Language", every post of some blogs the blog's name — with
  a second page from the site told apart only by a file name tacked on. The
  name now comes from what the page says about itself in two places at once,
  so each page is named by its own title.
- **Files in an older encoding are read — and edited — as they are.** A text
  file saved in windows-1251, KOI8-R or cp866, or as Notepad's "Unicode",
  reached the assistant with every Russian letter replaced by `�` — when it
  read the file and in the project tools — could not be found by its words,
  and was refused by `/file attach` and `/rag add`. Worse, an edit the
  assistant made in an attached project **rewrote the whole file**: every
  letter it did not touch became `�` on disk, while the changes screen showed
  a single changed line. Files are now read in their own encoding (for a
  short file the interface language helps guess it); the project tools and
  the attach note say which encoding when it is not UTF-8; an edit is written
  back in the file's own encoding, and refused with nothing written when that
  encoding cannot hold the new text; and the changes screen no longer calls a
  changed file unchanged. A file an earlier edit damaged stays on that chat's
  changes screen, where `r` puts back the original.
- **Pages in an older encoding are readable.** Reading a web page and web
  search took every page for UTF-8 whatever it declared, so a page in
  windows-1251, KOI8-R, Shift_JIS or GBK — common on older sites — came
  back with every letter replaced by `�`: in the answer, in the attachment
  a long page becomes, and in that attachment's search index, which left
  the assistant fetching the page again some other way. A page is now read
  in the encoding its server or the page itself declares; a site that moved
  to UTF-8 but kept its old declaration is still read correctly; and a page
  that declares nothing is recognised from its text. A page the server
  compressed without being asked is unpacked instead of arriving as noise.
  An attachment already garbled this way stays garbled — fetch the page
  again.
- **Spellcheck no longer stumbles over a stress mark.** A word carrying
  one — `Alt+0769`, or text pasted from Wikipedia, a dictionary or a
  grammar reference — was cut in two at the mark and each half judged
  on its own, so correct text was underlined (up to three underlines on
  a two-word phrase) and, when both halves happened to be words, a real
  error vanished instead. A mark now belongs to the letter it sits on,
  and a word that fails as typed is checked once more without its
  marks: stressed text is left alone, a genuine typo is still
  underlined — as the whole word, once — and the suggestions popup
  offers corrections for the word rather than for its tail. "Add to
  dictionary" stores the word without the mark, so one add covers every
  placement of the stress. The same fix covers a `ё` that arrives
  written as `е` plus a separate diaeresis.
- **A directed dialogue on Gemma 3 failed at its second checkpoint.**
  The director's memory of its earlier verdicts was kept as tool calls
  with an acknowledgement, which Gemma 3's chat template renders as two
  user turns in a row and refuses ("roles must alternate") — so every
  scene longer than one exchange ended with an engine error. The
  director now remembers its verdicts as its own words; on every other
  model the verdicts are the same.
- **Impersonation on Gemma 3.** `Ctrl+U` answered with an engine error on
  every chat you had opened yourself: the request swaps the roles of the
  conversation, so it began with an assistant turn, which Gemma 3's chat
  template refuses ("roles must alternate"); two of your messages in a
  row were refused the same way. The conversation sent now alternates on
  every model — your opening line travels in the persona's instructions,
  consecutive messages of one side are one turn — and where it already
  worked the reply is the same.
- **A page summary on a thinking model came back empty.** `fetch_url`'s
  summary let the model think, and a model that thinks by default spent
  the whole reply on thoughts and answered with nothing — the page's text
  came back under "summary unavailable", or an attached page with no
  summary at all. The summary now runs with thinking off, like the
  automatic title and the history compression.
- **A page summary's reservation is corrected like every other request's.**
  A page's text — an API's JSON, a source file, an English article —
  counts more tokens than the app's estimate says, and the summary's
  request was the one kind that never reported its exact count, so its
  share of a shared context was reserved a quarter under on such pages.
  It reports now, and the server's timing of its prompt counts for the
  slow-prompt note like a turn's.
- **A background request no longer resets the correction a turn taught
  the budget.** The size the app reserves for a request beside others on
  a shared context is corrected by the last exact count the server gave —
  and one correction served every kind of request, so a short background
  request over prose (a chat's title, a compression roll) could reset the
  correction a turn carrying a large tool result had just recorded, and
  the next turn was reserved a quarter under its size. Each kind of
  request now keeps its own correction; the automatic title and
  impersonation report theirs too.
- **The conversation's token estimate counts the tool schemas.** The `~`
  figure shown before the server's exact count, and the size the app
  reserves for a request beside others on a shared context, had counted
  the messages and not the tool schemas — the largest part of a request
  with tools: a fresh chat read about 85 tokens where the server counted
  4358. Both now count the schemas as they are sent; the estimate lands a
  tenth over the exact count instead of a fiftieth under, and a
  compression roll — which carries no tools — is reserved at its own size
  rather than nine times it.
- **A compaction or a reflection beside a running reply could end both.** At
  the default of one session a local `llama-server` runs four slots over
  one context pool, and the app's background requests landed on them
  outside the guard that keeps sub-agents from overfilling it — a history
  compaction fires exactly when the conversation is at its largest, so the
  next reply and the compaction could exceed the pool together and the
  server ended both ("Context size has been exceeded"), the compaction
  failing silently. The guard now covers every request the app makes.
- A failed history compaction was reported with the title generator's
  wording ("Title generation error"); it now says the summary request failed.

- **A tool round on OpenAI no longer fails when the model reasons in
  stages.** gpt-5.6 often returns two to five reasoning items in one reply;
  the app sent them back fused into one, which OpenAI rejected
  (`invalid_encrypted_content`), so a sub-agent that had just made its
  searches ended with "the engine failed" and the assistant had to run it
  again — the same shape could end a tool round in the main chat. Every
  reasoning item now goes back as itself, in order.

- **The "Sessions (parallel streams)" hint now says what it does not do.**
  Raising it alone never made the sub-agents of one reply run together —
  that number is "Subagent: parallel runs" in Settings → Tools, which
  stayed at 1 while the hint's "1 (default): they take turns" read as if
  sessions were the switch. The hint now names the second field and its
  default, and says to raise both.

- **A long chat or run title no longer ends mid-word.** Every title was cut
  to 100 characters when it was stored, without a mark to say so — so a
  sub-agent run named after the first line of its instruction read as its own
  full name, and on a maximized window the tasks screen showed it cut with
  half the row still empty. Titles are no longer shortened when they are
  stored: what does not fit is cut where it is drawn, to the columns that
  screen actually has, and always ends in "…". Two places that used to clip a
  long title silently now cut it the same way: the chat panel's top border
  (the model caption keeps its corner) and the chat-reference picker (the
  date keeps its place). Titles already on disk are repaired on the next
  start where the text is recoverable — see **Data**.

- **A server error inside an open stream no longer passes for a finished
  reply.** When `llama-server` (or an OpenAI-compatible proxy) put an error
  object into an already-open stream — its "Context size has been
  exceeded." to every running conversation, for one — the reply simply
  stopped, cut mid-word, and was recorded as complete; a sub-agent's parent
  read the fragment as the answer. The error now ends the reply as an
  error, with the note on screen and, where nothing had been delivered yet,
  the retry that was always meant to run.
- **The program's own name, as Windows shows it.** `mindfork.exe` announced
  itself as `mindfork-rs` — the package name — everywhere Windows reads a file's
  properties: Task Manager, Explorer's details, the "unknown publisher" dialog.
  It now says `mindfork`, like everything else, and carries the author and the
  copyright it was missing. The installer, in turn, had been shipping a version
  of `0.0.0.0`; it now carries the real one.

- **In KDE Konsole the input box promised a key the terminal cannot send.** The
  footer said "Shift+Enter newline", but Konsole maps that combination to a
  sequence the app never receives — pressing it did nothing at all. The line
  break itself has always had a second chord, `Alt+Enter`, which works there;
  the footer (and the same footer in the settings and self-model editors) now
  names whichever of the two your terminal can actually deliver. Nothing
  changed for terminals that do support `Shift+Enter` — Windows, and any unix
  terminal speaking the kitty keyboard protocol. If you would rather keep the
  chord in Konsole, point its keytab at `\E[13;2u` for `Return+Shift`.

- **The self-model screen listed its observations oldest first.** The `F3`
  screen showed the oldest observation directly under the "Observations"
  header, so seeing the most recent one meant scrolling past the whole
  narrative. The list now starts with the newest (and the new setting above
  flips it back if you prefer reading the narrative forward).

- **The status bar's `Esc` hint now says "cancel" while a reply is generating.**
  `Esc` cancels a running generation and only goes back — to the chat list, the
  search results or the conversation you came from — once it has finished, but
  the bar kept naming the destination for the whole turn, one row under an input
  box that says "generation… Esc cancel". The two hints agree now, and the
  destination comes back the moment the turn ends.

- **The status bar no longer stacks the key hints into a column.** While a turn
  was running, a status line full of indicators (generation, the token counter,
  attached files) left the hints too little room and pushed them one per line —
  up to six rows of status bar in a window where they fit on one. The hints now
  stay a compact block in the bar's right corner, at most two rows tall: when
  the indicators leave it too little room, the block temporarily hides its
  least important hints instead of wrapping — every hidden shortcut is still on
  the `F1` help — and shows them again once the turn's indicators go. The bar
  never grows past two rows, and hints never land under the indicators.

- **The Python sandbox installs and runs again.** `mindfork sandbox setup`
  fetched the Python package without a version, and a build published in the
  Wasmer registry on 18–21 August 2026 cannot be compiled by the runtime the
  app pins — so a sandbox installed after that date could not run Python at all,
  failing with a compile error the moment a script was executed. The package is
  now pinned to an exact version. An **already installed** sandbox was never
  affected; if you installed one in that window, re-run
  `mindfork sandbox setup --force`.

- **The external server's "Model (opt.)" field is now actually sent to it.** It
  had never left the settings file, which made every multi-model endpoint
  unusable in `external` mode — `llama-server` in router mode, LM Studio,
  LiteLLM and OpenRouter all pick the model from that field and refuse a request
  without it. The chat, impersonation and embedding sections all send it now.
  A blank field still sends nothing, so a single-model local server is
  unaffected.

### Data

- Chats gain an optional list of stored files, and the data folder a `files/`
  directory beside `chats/`. Older chat files read unchanged, with no migration.

- **Chat files: `CHAT_SCHEMA` 3 → 4.** A sub-agent run whose title the old
  100-character limit had cut gets the rest of it back, re-derived from the
  instruction the run still holds — so runs from before this version read
  the same way as new ones. Only a title that is exactly 100 characters, was
  not renamed by you, and matches the start of that instruction is touched;
  chat titles and dialogue titles are left as they are. As with every
  migration, the app makes a full backup before writing anything.

- Chat files move to schema **v3** (a version stamp, no shape change): a chat
  may now carry a dialogue transcript, and an older mindfork refuses such a
  file with a clear message instead of failing to read it. Existing chats are
  re-stamped at first launch through the usual backup-then-migrate path.

### Security

- **A workbook or document the assistant wrote opens in Protected View** — on Windows, an
  Excel workbook or Word document saved by `python_exec` opened as a trusted local file.
  Files the code writes now carry the same mark as a download, so Office opens them in
  Protected View whether you use `/file open` or the folder. A CSV is not covered: Excel
  opens a marked CSV normally unless its setting for untrusted text files is on, and what
  keeps a formula in one from starting a program is Excel's own DDE setting, off by
  default. An attached document's copy keeps the mark of the file it came from, and
  restoring a backup marks its stored files.
- **The Python sandbox's packages can no longer be changed from inside it.** The
  sandbox mounted its package directory writable, so code run in one call could
  leave a file there that then ran inside every later call, in every chat.
  `mindfork sandbox setup` now packs Python and its packages into one image the
  code cannot alter. **An existing sandbox stops running code until you run
  `mindfork sandbox setup` again**: it packs what is already downloaded, in
  seconds, and the tool names that command when it refuses.

- **The web tools are now off until you turn them on.** `web_search`,
  `fetch_url` and `youtube_watch` used to be enabled in a fresh installation.
  Everything else mindfork connects to is an address you chose — your model
  server, your embedder, your MCP servers — but the search engines behind
  `web_search` are picked by the app, and the query it sends is built from your
  conversation. Now nothing goes to them until you switch the tools on in
  Settings → Tools. An existing installation keeps whatever your settings
  already say.

- **A search key is only used where you put it.** The app no longer assumes the
  environment variable `TAVILY_API_KEY`: if a key for a paid search provider was
  sitting in your environment for some other program, mindfork could route
  searches through it — and spend its credits — without you deciding anything
  here. Name the variable in Settings → Tools, or enter the key there, and it
  works as before.

- **The Python sandbox's largest download is now checked too.** `mindfork
  sandbox setup` verified every file it downloaded itself against a pinned
  checksum, except the Python distribution, which `wasmer` fetches on its
  behalf. That file is now verified as well, and one that does not match is
  replaced instead of used.

## [0.9.8] — 2026-08-27

### Added

- **The build date on the "About" tab.** `F1` → "About" now shows, right under
  the version, the day the copy you are running was built (`2026-08-27`, UTC) —
  so a bug report can name a build the version number alone cannot tell apart.
  The row appears in released builds; a build you made yourself from source in
  development mode does not show it, because the date there could be older than
  the code and a wrong date is worse than none.

- **Web search can use a provider with an API key.** The free search engines
  throttle automated requests hard — measured, they answer about twice in a row
  before blocking, and the block lasts far longer than a conversation — which is
  why a long chain of searches used to fall apart. Settings → Tools → Web search
  now takes an API key for **Tavily** — 1000 searches a month, no card needed.
  Enter one and the assistant searches through Tavily first; the free engines
  stay as the fallback, so nothing changes if you enter no key at all. You can
  also point the app at an environment variable instead (`TAVILY_API_KEY`), or
  turn the key off for search entirely. Search results now say which service
  answered.

- **Sub-agent transcripts fold under their chat.** The chat list now keeps a
  chat's transcript rows collapsed by default, with a muted `▸ n` beside the
  count saying how many it holds; `Ctrl+O` in the list unfolds/refolds the
  selected chat's (on a transcript row — its parent's), and `/subagents` typed
  in the chat does the same for the open conversation (bare — a toggle;
  `expand`/`collapse` set it outright). The choice is remembered per chat, and
  a search still surfaces a matching transcript under its collapsed chat.

- **The sub-agent has the assistant's tools.** `call_subagent` no longer asks
  one tool-less question: the sub-agent runs as a nested turn with the same
  tools the assistant has in this chat (except creating sub-agents, reading
  the folded history and the self-model), over the same attached files and
  project, under the persona the assistant composes — with an optional `name`
  for it. A dangerous call inside the run asks you exactly as outside. Its
  whole transcript is kept on the call inside this chat (the list, a read-only
  view and search follow in the next stages), and the assistant gets the
  sub-agent's final reply plus the transcript's `chat://` address.
- **Sub-agent transcripts in the chat list.** Each delegation shows as a row
  nested under the chat that made it (`└`), in call order, with a mark when the
  run did not complete. It opens like a chat — the sub-agent's persona on top as
  a system message, the instruction headed by your assistant's name, the replies
  by the sub-agent's — but read-only: sending and anything that would change a
  conversation refuse and point you to the parent chat; renaming (`F2`,
  `/rename`, `Ctrl+R` for a model-written title), copying, exporting, searching
  and speaking work. `Del` and `Ctrl+D` refuse on a transcript — it goes away
  with the exchange that made it (`Ctrl+E`/`Ctrl+R` in the parent) or with the
  parent. The `chat://` address a sub-agent's result carries is now a link.
- **Sub-agent transcripts are searchable.** The chat list's content search
  (`Ctrl+F`) finds text said inside a delegation and shows the transcript's
  row under its chat; `Enter` on that row opens the transcript on its first
  match. The message-level results (`Ctrl+G`) group a transcript's hits
  under its chat's header with a `└`, and `Enter` opens the transcript on the
  message. With the optional `chat_search`/`chat_read` tools on, the
  assistant can search and read sub-agent transcripts of this profile's
  conversations too — including this chat's own — each labelled as the
  transcript of its conversation and reachable by its `chat://` address.
- **You can see a sub-agent working.** While the assistant waits on a
  delegation the status bar shows a quiet chip — the sub-agent's name, the
  round it is on and the tool it is using — instead of a bare "generating"
  for minutes.
- **Coming back to a chat mid-reply shows the reply so far.** Step into a
  running sub-agent's transcript and back, and the chat shows everything the
  assistant has written in the current round — text, thoughts, the tool calls
  it opened — and keeps streaming into it, instead of catching up only when
  the reply lands.
- **A sub-agent's transcript streams while you watch.** Open a running
  delegation and the sub-agent's reply arrives word by word, its thoughts and
  tool calls included, with its own token counter — and opening it mid-reply
  shows what it has written so far rather than starting from the next round.
- **A tool call shows up the moment it starts.** The card for a tool call
  appears in the reply as soon as the assistant makes the call, marked
  *running…* where the result will go, and fills in when the result arrives —
  so a long call (a sub-agent run, a project build, a Python script) is
  visible where it happens rather than only as a status-bar chip.
- **A sub-agent's transcript is there while it runs.** The moment the
  assistant delegates, the transcript appears in the chat list under the chat,
  marked *running*, its message count growing round by round. Open it to read
  what the sub-agent has done so far — it grows as you watch — and go back to
  the chat: moving between the two no longer cancels the turn (any other chat
  switch still does). Renaming it while it runs keeps your title.
- **Sub-agent transcripts name themselves.** With automatic titling on
  (either setting), a finished delegation gets a model-written title the
  moment it lands, like a new chat does; a title you gave it by hand is
  kept. The demo (`mindfork demo`) now includes one such transcript.

- **The licence and the disclaimer in Russian** — with the interface language
  set to Russian, the `F1` → "Licence"/"Disclaimer" tabs and the Windows
  installer's two legal pages show a Russian text instead of an English one.
  The translations are unofficial and say so in their first paragraph: the
  English originals are the texts that have legal force. Both travel with the
  product, next to the originals, in the archives, the Linux packages and the
  installed folder.
- **See what the assistant changed in your project, and undo it** — `F4` (or
  `/changes`) opens a screen listing every file it touched, with the changes
  shown as a diff against the file as it was before it was first touched.
  `r` puts one file back the way it was, after asking; a file the assistant
  created is removed instead. Files it could not diff — binary, very large, or
  deleted since — say so rather than showing nothing.
- **The assistant can build, run and test the attached project** — through
  command lines you type: `/project build-cmd cargo build`, and the same for
  `run-cmd` and `test-cmd` (`/project clear build|run|test` removes one, and
  `/project status` shows all three). It runs them exactly as written and can
  never change one, add a flag to it or compose a command of its own; a slot you
  have not filled gives it no such tool at all. A command that outruns its time
  limit is stopped together with everything it started, and whatever it printed
  by then still comes back. Pipelines and redirects are not run — the refusal
  says so when you set the line, and points at wrapping the steps in a script.
  New settings under Tools → Workspace: the command time limit, how much output
  reaches the model, and how many rounds one answer may spend inside the project.
- **The assistant can change the attached project** — it edits a file by
  replacing an exact fragment, or writes a file whole. Every file's previous
  content is saved before it is first touched, so a coming release can show the
  changes and put them back; a change that cannot be saved that way is refused
  rather than made. Turn on "confirm dangerous tool calls" in settings to approve
  each change before it happens. Reading and editing the project no longer spend
  the tool-call limit — a fix takes as many steps as it takes.
- **A code project can be attached to a chat** — `/project attach <directory>`,
  `/project detach`, `/project status`. With a project attached the assistant
  can see its structure, read its files (with line numbers) and search them by
  regular expression, all confined to that directory and honouring
  `.gitignore`. Attaching is the whole permission: with no project attached
  nothing changes about what the assistant can reach, and the tools are not
  even offered to it. Editing, build/run/test commands and a changes screen
  come in the following stages.
- **The app says so when it starts without its database.** `data.db` holds the
  notes, the self-model, the knowledge base and the search index over files
  attached to chats — and copying a data folder to another machine without it
  used to be silent: the conversations were all there and the assistant
  remembered nothing about them, with no explanation. Now a launch that finds
  chats but no `data.db` writes a warning to the log and opens with one note in
  the feed saying what is empty, what survived (the conversations and the text
  of their attachments) and how to get the rest back — put the file next to
  `chats/`, or restore a backup. A first launch, having no chats either, stays
  quiet as before.
- **`/autotitle` — the model-written title as a typed command.** The action
  lived only behind `Ctrl+R` in the chat list, and in a browser tab that key
  reloads the page. The command titles the open conversation; failures land as
  a note in the chat when the list is not there to show them.
- **The impersonation profiles are operable by commands.** `/impersonation
  list · new [name] · delete <name> · use <name|default> · system
  [text|clear]` — the user personas `Ctrl+U` writes as, until now editable
  only in settings behind `Ctrl+N`/`Ctrl+D`, which a browser tab keeps for
  itself. Deleting always asks first; `use default` returns the profile to
  the shared text.
- **The profile's texts are editable from the input box.** `/profile system
  [text|clear]` and `/profile greeting [text|clear]` edit the open chat's
  profile — bare, the current text comes back as an editable command line;
  `clear` removes it. Both apply to new conversations with that profile, and
  the notes say so.

### Changed

- **The confirmation setting is named after what it guards.** Interface →
  Behavior read "Confirm Ctrl+R / Ctrl+E" — the chords it intercepts rather than
  what it protects, and its description spelled both out again. It now reads
  "Confirm regenerate / delete" and says in full what it asks before:
  regenerating the last reply and deleting the last exchange, both of which
  throw away text that is already written. The keys stay where they are already
  listed — the help (`F1`) and the README — so renaming one no longer leaves a
  setting pointing at a chord that moved.

- **The help lists keys by screen, and `F1` works everywhere.** The shortcuts
  tab is now sections — globally · chat · chat list · settings · self-model
  · changes · found messages. A key that means different things on different
  screens (`Ctrl+O`, `Ctrl+F`, `Ctrl+R`…) is one short row per screen instead
  of one row trying to say both, and the settings, self-model, changes and
  search screens' keys are listed at all for the first time. `F1` now opens
  the help from **any** screen — not just the chat — landing right on the
  section of the screen you were on, marked *you are here*; `Esc` puts you
  back exactly where you were.
- **The help is `F1` (or `/help`) — `?` is just a character now.** The
  shortcuts tab used to advertise `F1 / ?`, but `?` only ever opened the help
  on the chat screen, and there only with an empty input box: in the chat
  list's filter, the settings' search or any box with text in it, it typed a
  question mark. A key listed as global that works in one place out of six is
  worse than no key, so it is gone — from the input handler, from the open
  dialog (which no longer closes on it) and from the help's own table. `F1`
  opens the help from anywhere, `/help` types the same.

- **The command is `mindfork` now.** The binary lost the `-rs` suffix — that
  stays the project's name: type `mindfork` (`mindfork demo`, `mindfork
  sandbox setup`, …), the Linux packages symlink `/usr/bin/mindfork` and the
  application-menu entry says *mindfork*, and the Windows installer installs
  `mindfork.exe` with matching shortcuts. Where your data lives, the package
  names and the archive names are unchanged.
- **`/reindex` now also rebuilds an attached file's search index when it is
  missing entirely.** Before, it re-embedded vectors that already existed, which
  is what an embedding-model change leaves behind — but an index can be gone
  altogether: copy a data folder to another machine without `data.db` and the
  conversations arrive with every attached file's text and no index over any of
  it. Since that text lives in the chat itself, nothing needs re-attaching:
  `/reindex` walks the chats and rebuilds the missing indexes from it, so search
  over an attached file works again even when the original file is on the other
  machine. Files small enough to be sent whole are untouched, as always, and so
  are deleted conversations.

- **A model split across several GGUF files.** Large models are published as
  parts (`…-00001-of-00003.gguf`, `…-00002-of-00003.gguf`, …); point the GGUF
  setting at the **first** part, with the rest beside it, and the server loads
  them as one model — as it always could, but the two ways of getting it wrong
  are now caught before launch instead of showing up as a server that quietly
  exits. Pointing at a later part says which file to use, and a part missing
  from the directory (an interrupted download) is named. Such a model is also
  called by its own name in the interface — `gpt-oss-120b-Q8_0`, not
  `gpt-oss-120b-Q8_0-00001-of-00003`.
- **The sub-agent's limits.** The whole run — every model round and tool call —
  is bounded by a new *Subagent: run time limit* (600 s by default), replacing
  the one-request timeout; the per-reply token cap's default rises to 4096;
  the round budget is `max_tool_rounds`, as for the assistant itself.
- **An expanded tool card lists the call's arguments in the tool's own order.**
  Before, they were sorted alphabetically, which read as scrambled: a subagent
  call showed the request above the instruction it was sent with, and a file
  edit showed the replacement text above the file's path. Every card now follows
  the order the tool declares its arguments in, and the collapsed one-line header
  follows the same order.
- **The Windows installer is a 64-bit program now.** It installs exactly what it
  installed before, but it refuses a system that cannot run mindfork before
  the wizard opens rather than on a page inside it — the program is 64-bit only,
  and now so is its installer. The download grows by about 0.7 MB. The wizard's
  title bar also drops the word "version" before the number, following the
  installer toolkit's own change.
- **The "About" tab of the help dialog (`F1`) reads across the full width.**
  Its values now line up in one column against the right edge, with dotted
  leaders bridging the gap — the layout the "Components" tab already uses —
  instead of hugging the left half of the window. Two rows joined them: the
  app's license and the build target (operating system and CPU architecture).

### Fixed

- **Plugin (MCP) tool switches line up with the rest again.** A tool served by
  an MCP server carries its full name in the profile's tool list
  (`mcp__<server>__<tool>`), and one longer than the column pushed its own `[x]`
  a step to the right — in a list of a dozen such tools the checkboxes came out
  ragged. The name is now trimmed with `…` at the column instead, so every
  switch in the section sits on one vertical line; the short tool name still
  stands beside it, and its full description is in the panel below.

- **The `auto` theme really follows your terminal now.** It always took its role
  colours from the terminal's palette, but two things it could not express that
  way — the shading of code blocks and the backdrop every selected row is drawn
  on — were fixed to dark regardless. On a light terminal (a JupyterLab terminal
  on the light lab theme, most visibly) that meant dark-tuned syntax colours and
  a dark bar on white wherever something was selected. The app now asks the
  terminal for its background colour at start-up and matches both to it.
  Terminals that answer include Windows Terminal, VS Code's, JupyterLab's, a
  plain SSH session and tmux; the legacy Windows console does not answer and is
  treated as dark, which is what it is. Nothing waits on the reply — the question goes
  out before the app opens its storage. Set `MINDFORK_TERMINAL_BG` to `dark`,
  `light` or `off` to override it, or just pick `dark`/`light` in settings.

- **Web search said "no results" when it had actually been blocked.** Search
  engines cut off traffic that looks automated, and one of them now serves that
  block as an ordinary-looking page — which the app read as "the web has nothing
  on this" and reported to the assistant as an empty result. The assistant would
  then stop searching and answer from memory. A block is now recognised for what
  it is, and the assistant is told the search is temporarily unavailable so it
  can try again. Searching *for* captchas and anti-bot topics still works.
- **Repeated searches in one answer no longer retry a provider that just blocked
  them.** When the assistant runs several searches in a row, the ones after the
  first used to start over with the provider that had already refused, wasting
  seconds on every call. A provider that blocked is now tried last for a few
  minutes — but never dropped, so nothing is silently left unsearched.

- **A fresh install can change the profile's framework language.** The empty
  chat the first launch creates counted as the profile's data, so the
  "Framework language" field was born locked — and deleting that chat only
  created another. An untouched chat no longer locks the language: while a
  profile has no conversations, no «self-model» and no notes, the language can
  be switched, and the untouched defaults follow it — the profile's name and
  system message, the empty chat's title. Anything you wrote yourself (a
  renamed chat, your own system message) stays exactly as you typed it; the
  first real message locks the language as before.

- **A taken-back message no longer runs into what you were typing.**
  Deleting the last exchange (`Ctrl+E`, `/takeback`) returns your message to
  the input box; if something was already typed there, the two are now
  separated by an empty line instead of a single space.

- **Lists scroll the same way up as they do down.** Moving the selection up
  with `↑` scrolled the whole list on every press, keeping the selection pinned
  to the bottom row; now it walks up to the top visible row first, and only then
  does the list scroll — the mirror image of `↓`. Fixed in the chat list, in the
  settings screen's section menu, field pane and field search (`/`), and in the
  profile, reference (`Ctrl+L`) and spellcheck popups. The settings field pane
  also keeps a row of context around the selection, so the group header you are
  standing under stays visible.

- **A typed command no longer resurfaces in the input box after doing its
  job.** `/takeback` glued itself onto the restored message ("your text/takeback"),
  `/regen` came back into the box, a `/clone`'d chat opened holding `/clone`,
  and the chat `/new` was typed in kept it as a saved draft — all one defect:
  the box's cleared draft reached the orchestrator one step after the command
  itself. The draft is now flushed first. The restored message also gets a
  separating space when text was already in the box, instead of fusing with it
  mid-word.

- **When a copy cannot reach your clipboard, the app now says what will.** In a
  browser terminal such as JupyterLab's, the OSC 52 sequence a copy sends is
  silently dropped — and the note said only that the terminal "may not support"
  it, leaving nowhere to go. Every such message now points at `/export`, which
  writes the conversation to a file and works everywhere; the JupyterLab case is
  named outright, since that is the terminal known to drop it. The same applies
  to a conversation too large for the sequence.

- **`/project` commands are highlighted as you type them, like every other
  command.** A line starting with `/project` stayed the colour of an ordinary
  message right up to `Enter` — and was spellchecked as prose, so a path or a
  slot name could pick up red underlines under a line that was never going to be
  sent to the model. It is now coloured from the first recognised word, exactly
  like `/rag`, `/file`, `/image` and the rest.
- **Attaching a different project no longer mixes up the change list.** A chat's
  record of what the assistant changed is now dropped the moment you attach
  another directory. Before, it survived until the assistant's next edit — so
  `F4` could list the previous project's files against the new one's directory,
  and reverting a file the two projects both have (`Cargo.toml`, `README.md`)
  wrote the previous project's contents into it. Re-attaching the same directory
  keeps the change list, as before.
- **The settings hint panel keeps one height everywhere.** The description
  panel under the field list is now sized to the longest hint of the whole
  settings catalog rather than the current section's, so switching sections no
  longer resizes it by several rows on every Tab. Text the panel still cannot
  show whole — the preview of a long system message, a hint in a very small
  window — now ends with a visible `…` instead of stopping mid-word as if the
  text simply ended there.
- **The cloud "Model" field describes itself again.** Its hint had been
  silently replaced by the "Model name in the feed" toggle's text (a duplicated
  translation key — JSON keeps the later entry); the two fields have their own
  keys now, and a new gate keeps duplicate keys out of the bundles.
- **The indexing banner keeps its counter on screen.** While a file or an
  attachment is being indexed, the `RAG:` row above the input box used to be cut
  off at the right edge, and a long name — a web page's title, a deep folder —
  took the `64/128` progress with it. The row now fits the window: the folder
  is left out first, then the name is shortened in the middle (`GitHub - open…
  weight models`), and the counter always stays.
- **The collapsed tool call's `▸ details · Ctrl+O` no longer breaks in two.**
  When it did not fit after a long call header, the label stayed on one row and
  the key landed alone on the next, under the icon. It now moves to the next
  row whole, aligned under the call's name; the "images returned" chip does the
  same.

### Data

- **Chat files schema 1 → 2** (migrated automatically on the first start, after
  the same pre-migration backup): every sub-agent call made by the old
  tool-less `call_subagent` gets a transcript reconstructed from what the call
  already stored — the persona, the question and the reply — so old
  delegations appear as child chats like new ones. Nothing is removed: a
  migrated file is the old file plus the transcripts, and it now records its
  schema version. An older build refuses to open migrated data rather than
  misread it — restore the pre-migration backup to go back.
- **`settings.json` schema 1 → 2** (migrated automatically on the first start,
  after a pre-migration backup): `tools.subagent_timeout_secs` becomes
  `tools.subagent_run_timeout_secs`. A value left at the old default (60)
  takes the new default (600); a value you changed is carried over. A
  `subagent_max_tokens` left at the old default (1024) takes the new one
  (4096). Chat files are unchanged: a sub-agent's transcript is a new,
  optional field on the tool call that made it, and older files read as
  before.

## [0.9.7] — 2026-08-17

### Added

- **The model's name can be shown in the feed.** A new "Model name in the feed"
  toggle in Settings → Interface prints the model that wrote each reply next to
  the `✦ ASSISTANT` header, in the same muted grey as the "thoughts" block. The
  name comes from the message itself, so a conversation reopened after switching
  providers still says which model actually answered — and a reply saved before
  the app recorded that shows nothing. Off by default.

- **New chats name themselves.** After the first reply the model writes the
  conversation a short title — no more lists full of "New chat". On by default;
  a setting (Interface → Behavior) moves it to right after your first message
  (the way cloud chat UIs do it) or turns it off. A chat you renamed yourself
  is never touched, and `Ctrl+R` in the chat list still asks for a fresh title
  whenever you want one.

- **An external server's API key can be entered in settings.** Connecting to a
  server that requires authorization — a gateway such as LiteLLM or OpenRouter, or
  a `llama-server` started with `--api-key` — no longer means setting an
  environment variable first: the `external` mode now has the same "API key"
  field the cloud modes have, stored encrypted and bound to this computer, never
  shown back. It is optional (a local server needs none, and then nothing is
  sent), the "API key (env)" field stays as the fallback for CI and scripts, and
  each `external` tab — Assistant, Impersonation, Embeddings, Speech — keeps its
  own key, because those are four independent servers.

- **`/export` saves a conversation to a file.** `/export` writes it next to
  wherever you started the app, naming the file after the chat and the date;
  `/export path/to/name.md` puts it where you say. Two formats: **md** — exactly
  what `F5` copies — and **json**, which `mindfork-rs import` can read back onto
  the same chat (it carries no tool calls, and the app says so when you use it).
  An existing file is never overwritten. This is also the way out of a browser
  terminal such as JupyterLab's, where the clipboard cannot reach your machine
  at all.

- **Copying works over SSH.** The clipboard the app writes belongs to the
  machine it runs on, so over SSH a copy went to the server — and on a headless
  server, where there is no clipboard at all, it simply failed. A copy is now
  also handed to the clipboard of the machine **your terminal** runs on (OSC 52),
  automatically when the session looks remote; the new "Clipboard over the
  terminal" setting under "Interface" makes that `always` or `off`. Terminals do
  not confirm receiving it, so the app says the text was *sent* rather than
  promising it arrived, and a conversation too large for the sequence (~75 KB)
  is reported instead of being quietly cut in half. Not every terminal supports
  it — GNOME Terminal, Terminal.app and JupyterLab's terminal do not.

- **Every action now has a typed command, not just a key.** In a terminal
  embedded in something else — VS Code's integrated terminal, a JupyterLab
  terminal in a browser tab — the host takes many key combinations for itself
  before the app ever sees them, and some of the app's features were simply
  unreachable there. Nineteen new commands cover the rest of the interface the
  way `/exit` already covered quitting: `/settings`, `/self`, `/chats`,
  `/help`, `/new [profile]`, `/rename [title]`, `/clone`, `/copy`, `/regen`
  (`/retry`), `/takeback`, `/impersonate [text]`, `/stop`, `/find [text]`,
  `/search <text>`, `/links`, `/thoughts`, `/toolcalls`, `/mouse` and `/emoji`.
  Each does exactly what its key does, confirmation prompts included — and,
  unlike a key, a command that cannot run right now says why and tells you what
  will work. `/search` also goes straight to the message search that used to
  take three keys to reach. The keys are unchanged.

  The two actions that lived inside other screens followed: **`/profile list`**,
  **`/profile new [name]`** and **`/profile delete <name>`** (the settings
  screen's `Ctrl+N`/`Ctrl+D`), and **`/self clear`** (`Ctrl+K` twice in the
  self-model screen). Both destructive ones always ask first — a command names
  its target by word, and a shortened name could match a profile you did not
  have in mind — and creating or deleting a profile now leaves a note saying
  what happened, whichever route you took.

- **Links to conversations.** When the assistant mentions another of your
  conversations it now writes its address as `chat://<id>`, and the feed draws
  that as a link. **`Ctrl+L`** lists the conversations the open chat links to
  and opens the one you pick — and with mouse capture on (`Ctrl+W`) you can
  simply click a link, the first thing in the feed that is clickable at all.
  **`Esc` takes you back** to the conversation you came from, the way it already
  does after opening a search hit — the status bar says where it currently goes.
  The way back lasts as long as you are *reading*: start working in the chat you
  arrived at (send, regenerate, take back an exchange, `/compact`, attach a
  file) and `Esc` goes back to meaning "the chat list", so it can never
  teleport you out of a conversation you have settled into. The same now applies
  after opening a search hit. Only addresses that really lead somewhere — a
  conversation of the current companion — are drawn as links, so a link is
  never a dead end; the rest stays ordinary text. (Requires the cross-chat
  tools below to be enabled — they are what hands the assistant the addresses.)

- **The assistant can search your other chats — if you let it.** Two new
  tools, `chat_search` and `chat_read`, let the model find and read what other
  conversations of the same profile said (message text only), for questions
  like "we discussed this in another chat". Both are **off by default** and
  not even shown to the model until you enable them per profile in settings →
  Tools; the current conversation, hidden chats and other profiles stay out
  of reach.
- **`/exit` and `/quit` leave the app.** Until now the only ways out were `Ctrl+Q`
  and `F10`, and some terminals keep both keys for themselves — VS Code's
  integrated terminal binds `Ctrl+Q` to the editor and `F10` to the debugger, which
  left no advertised way out at all. A typed command reaches the app whatever the
  host binds. Either spelling works, both quit mid-answer just like the keys, and
  the commands are listed in `F1` → "Commands".

### Changed

- **The `F1` help window looks after its own layout.** The window now grows with
  the terminal (between its old 76×34 and a readable cap of 96×44) instead of
  always taking the small fixed size; in the "Hotkeys" and "Commands" tabs every
  description starts in the same column, wrapped lines hang under that column,
  and related entries sit in small groups with a breathing line between them.
  The "Components" tab lays its tables out like a table of contents — name on
  the left, version and license aligned to the right edge, a faint dotted
  leader between — instead of leaving the right half of the window empty.

### Fixed

- **The `F1` help no longer cuts its descriptions off.** In the "Hotkeys" and
  "Commands" tabs a line too long for the window simply lost its tail mid-word —
  `/image paste` ended at "works in every termin". Long descriptions now wrap onto
  the next line, indented under the text they continue.

## [0.9.6] — 2026-08-13

### Added

- **The Windows installer now shows the license and the disclaimer.** The wizard
  opens with the MIT license (accept it to continue) and then the disclaimer —
  what the models may say and do, what the tools may do on your machine, and what
  leaves it for a cloud provider. It is the same text as the app's `F1` →
  "Disclaimer" tab and the `DISCLAIMER.md` installed next to the program; both
  texts stay in English in the Russian wizard.

- **The assistant can no longer be talked into fetching your local network.**
  `fetch_url` and the pages `web_search` reads now refuse addresses that are not
  on the public internet — your own machine, your LAN, and the address cloud
  providers keep their credentials behind. It matters because the links the
  assistant follows usually come from a page it just read, and such a page can
  ask it to open something on your side of the router. If you *do* want one
  reachable — a wiki or a dashboard on your network — there is a new switch in
  settings → Tools: **Allow local addresses**, off by default. Attaching an image
  by address (`/image attach <url>`), which you type yourself, is unaffected, and
  so is the engine address in settings.

- **You can show the model a picture.** `/image attach <path>` puts an image on
  your next message, `/image paste` takes one straight off the clipboard (so a
  screenshot needs no file at all — `Ctrl+V` does it too, in terminals that let
  the key through; Windows Terminal keeps it for its own paste, which is why the
  command exists), `/image list` shows what is waiting, and
  `/image remove <name|#N>` takes one back off. It works with a local
  vision-capable model (start `llama-server` with a projector — the new
  "Vision projector (--mmproj)" setting, or `MINDFORK_MMPROJ`) and with **all
  four cloud providers** — OpenAI, Claude, Gemini and Grok. png, jpeg, webp, gif
  and bmp are accepted and converted to what the providers take; a large image is
  shrunk once, when you attach it, so it does not cost you upload and tokens on
  every later turn. The status bar shows what is staged and roughly what it will
  cost. If the engine says it cannot see images, the attach is refused up front
  and tells you what to change instead of failing later.

- **An image can be attached by its web address.** `/image attach https://…`
  downloads the picture and stages it for your next message, the same as a file —
  useful when the image is in a browser rather than on disk. The image itself is
  stored in the conversation, so it keeps working later even if the link stops
  working, and it reaches every provider, including the ones that accept no
  remote addresses. An address that serves a page rather than a picture says so,
  and names what to attach instead.

- **A tool's screenshot now reaches the model.** When an MCP server's tool
  returns an image, it is shown to the model instead of the old
  "[image content omitted]" note — so a screenshot or a chart a plugin produces
  can actually be looked at. The tool block in the feed says how many images came
  back. At most four per result (the rest are counted out loud, not dropped
  quietly), and each is shrunk to the same limits your own attachments get. New
  switch in settings → "Plugins": **Let servers send images**, on by default —
  turn it off if you would rather no third-party picture reached the model, since
  instructions can be painted into pixels where you would not see them.

- **A blip on a cloud provider no longer costs you the turn.** When a provider
  rate-limits or sheds load (`429`, `5xx`, Claude's "overloaded"), the request
  is retried automatically — three attempts, waiting about a second and then
  two, honouring the provider's own `Retry-After` when it sends one. The status
  bar says which attempt is running and how long the wait is, and `Esc` cuts it
  short. This matters most in a long turn: one blip on the eighth tool round
  used to throw away the whole turn's work. Retries stop as soon as the answer
  starts arriving, so nothing you have already read is ever re-generated and no
  tool runs twice; a provider asking for more than 30 seconds is reported
  instead of hidden behind a spinner. Applies to the cloud providers and to
  "external" servers (a proxy or gateway); a locally managed `llama-server` is
  still recovered by the existing health monitor.

- **Demo mode — try the app without a model.** `mindfork demo` boots the real
  TUI on sample data with a scripted engine: a showcase conversation (a table,
  a flowchart drawn in the terminal, a tool call), a filled chat list, a
  living self-model on `F3`, and streamed canned replies that say plainly what
  they are. No server, no API key; nothing outside a temporary folder is
  touched, and the folder is removed on exit. The feed header honestly labels
  the engine `demo (mock engine)`; a real engine connects any time in settings
  (`Ctrl+P`).

### Fixed

- **A reply that gets cut off now says so.** When the engine failed *after* the
  answer had started arriving — an overloaded cloud provider, a dropped
  connection — generation simply stopped: the half-written reply stayed on
  screen with nothing indicating it was a fragment, and on Claude such a
  truncation was indistinguishable from a finished answer. Every provider's
  mid-answer failure is now reported in the feed, with what the provider said
  and a pointer to `Ctrl+R`; what did arrive is still kept.
- **`Esc` interrupts a request that is still connecting.** The engine clients
  had no connect timeout and ignored cancellation until the first bytes of the
  reply arrived, so a wrong port or a silently dropping firewall left the chat
  generating forever with no way back.
- **A network failure now shows the reason.** "Connection refused" and friends
  were replaced by the bare request URL before reaching the screen.

## [0.9.5] — 2026-08-09

### Added

- **Grok (xAI) as a model provider.** Alongside a local model, OpenAI, Gemini and
  Claude, you can now point mindfork at xAI's Grok models: settings (`Ctrl+P`) →
  "Model/server" → "Mode" → `grok`, then a model name (`grok-4.5`, `grok-4.3`,
  `grok-4.20`…) and an API key from [console.x.ai](https://console.x.ai/). The key
  is entered in settings and stored encrypted for this computer, exactly like the
  other providers', and one key serves chat, impersonation and embeddings.
  Reasoning ("thoughts") and tool calling work as with the other clouds; the
  sampling section shows only the parameters xAI actually honours (temperature,
  top-p, seed, token limit and the reasoning depth) instead of ones it would
  reject or ignore. Note that xAI, like Anthropic, offers no embedding models —
  under a `grok` engine the knowledge base needs an embedder from somewhere else
  (a local server, OpenAI or Gemini) in the same section's "Embeddings" tab.

- **A disclaimer about what the models can say and do** — a new `DISCLAIMER.md`,
  readable in the app on the `F1` → "Disclaimer" tab and shipped in the archives,
  packages and installer next to the license. The app carries no model of its own:
  every word on screen is written by a model you chose and downloaded, it may be
  wrong or harmful, and nothing here filters or moderates it. The notice spells out
  what that means for warranty and liability, for the tools a model can run on your
  machine, and for what leaves it when you use a cloud provider. The MIT license
  itself is unchanged — the disclaimer supplements it and takes nothing away.
  The Russian label of the `F1` hotkeys tab was shortened to make room for the
  new tab.

- **History compression (`/compact`).** A long conversation eventually stops fitting
  the model's context window — the engine then refuses the request outright. The
  older part of a chat can now be folded into a rolling summary that is sent in
  place of those messages. **Nothing is deleted**: the feed, search and export still
  show the whole conversation; only what the request carries changes, and the feed
  marks the boundary with a divider you can unfold (together with the "thoughts"
  blocks, `Ctrl+T`) to read the summary. On by default where it can act, and fully
  switchable off in settings → "Memory" → "Context" — off, the whole history is sent
  exactly as before. It also **happens by itself**: once a conversation reaches a
  share of the model's context window (75% by default, adjustable there), the older
  part is folded in the background while you keep typing. The window is worked out
  on its own — from a managed server's own setting, or by asking a llama.cpp server
  — and you can state it yourself for a model that cannot be asked. And if the
  window fills up anyway, the error now says what to do about it instead of showing
  the server's raw reply. Finally, **a summary is no longer the end of the story**:
  what it had to leave out is still reachable, because the assistant can read the
  folded part back page by page and search it by words — so asking about a detail
  from the beginning of a long conversation gets an answer from the actual messages
  rather than a guess. The search needs no embedding server, and the page size is in
  the same settings group. **Writing a message as the user** (`Ctrl+U`) sends the
  same folded conversation, so it no longer runs into the ceiling the rest of the
  chat is already protected from.
- **The Windows installer can set up the Python sandbox for you.** A new
  *Install the Python sandbox and enable Python execution* checkbox on the
  "Additional tasks" page (off by default) installs it during the installation and
  switches the `python_exec` tool on, instead of leaving you to run
  `mindfork-rs sandbox setup` and find the setting yourself. It downloads about
  300 MB and takes a few minutes, with the progress visible in a console window;
  if it fails, the installation still succeeds and the tool stays off — it is
  never enabled without a working sandbox. The Linux packages don't offer this —
  they install as root, while the sandbox belongs to your user account, so run the
  command yourself after installing.
- **`mindfork-rs sandbox setup --enable-python`** does the same from the command
  line: install the sandbox, then turn Python execution on — but only if the
  install succeeded. Without the flag the setting is left untouched.
- **Tool calls in the feed fold away, like "thoughts".** `Ctrl+O` collapses and
  expands them; collapsed, a call keeps its header — the tool's name and a short
  argument — so you still see *what* ran, while the arguments and the result move
  out of the way. **Collapsed is the new default**, so a turn full of tool work
  reads as the reply it produced. The collapsed/expanded choice for both kinds of
  block (`Ctrl+T` — "thoughts", `Ctrl+O` — tool calls) is now remembered **for
  each chat separately** and survives a restart: one conversation can be read with
  everything open while another stays compact. **Expanded, the call is laid out
  properly**: the tool's name on the header line, every argument listed under it
  one per line, a gap, then the result. The header line has always been a
  summary — it cuts a long value at a hundred characters and cannot show a list
  or a nested value at all — so a request could not be read in full anywhere.
- **MCP servers are configured in the settings window.** A new **"Plugins"**
  section holds the master switch, the server list and its editor: `Ctrl+N` adds
  a server, the fields below set its command line and environment, `Ctrl+D`
  deletes it — no more hand-editing `settings.json` (which still works and is the
  same data). A server added here starts switched off, so nothing is launched
  while you are still typing its command, and an identifier that would make the
  server invisible is refused as you enter it.
- **An MCP server's token can be entered in the app.** List the variables the
  server needs by name (`GITHUB_TOKEN, SLACK_TOKEN`) and a row appears for each:
  press `Enter` and type the value into a masked field, `Del` deletes it. The
  value is encrypted with a key belonging to **this computer** and never appears in the settings file — the
  same storage the cloud API keys and the backup password use, so copying the
  configuration elsewhere is still safe (on another computer you enter the value
  again). Scripted setups are unaffected: the server inherits the application's
  own environment, so a variable you already set in the system reaches it
  without being listed at all. Previously a hosted server (GitHub, Slack, …)
  meant setting a system variable and restarting the application.
- **A configuration from another MCP client can be imported.** "Import from a
  file" in the "Plugins" section takes the path of a `mcpServers` JSON —
  Claude Desktop's `claude_desktop_config.json` and the clients that share its
  shape. Imported servers arrive **switched off** so nothing starts unreviewed,
  their tokens are stored encrypted for this computer rather than written to the
  settings file, a server whose name is already taken is skipped (so importing
  twice changes nothing), and entries this application cannot run — the ones
  that connect over the network rather than as a program — are reported instead
  of quietly disappearing.
- **One MCP server config now works on every platform.** The launch command is
  resolved the way a shell resolves it, so `"command": "npx"` no longer has to be
  written as `cmd /c npx …` on Windows — configs can be copied between machines
  and between operating systems as they are. Existing `cmd /c …` configs keep
  working.
- **A stuck MCP server can be reconnected from settings.** `Enter` on a server's
  row confirms a changed tool catalog as before — and, when there is nothing to
  confirm, restarts the server. Previously a server that had crashed too often
  could only be brought back by restarting the application.

- **The assistant can watch a YouTube video** — the new `youtube_watch` tool
  tells what is **said and shown** in it, with timestamps, and `focus` narrows
  that to your question. It needs a Gemini API key, but **not** a Gemini chat:
  the tool calls Gemini itself, so this works with a local model or with Claude
  just the same (Gemini is currently the only provider that accepts video at
  all). Long videos are refused with a suggestion to ask for a segment —
  watching is billed per second of footage — and the ceiling, the model and the
  frame-sampling detail live in settings → "Tools" → "Video". Without a key the
  tool still returns the title, channel, length and the author's description,
  and says plainly that it could not watch. Only public videos.
- **A YouTube link is no longer a dead end for `fetch_url`.** It used to answer
  "failed to extract readable text" (a watch page carries none); now it returns
  the same free metadata and points at `youtube_watch`.
- **`youtube_watch` can bring back the words, not just a description.** Pass
  `transcript: true` and the assistant also gets a transcript of the speech with
  timestamps. If it is short, it comes straight back in the answer; if it is
  large, it is **attached to the chat** (it shows up in `/file list`, and the
  assistant reads it page by page or searches it by meaning) instead of filling
  the conversation. The transcript costs exactly as much as watching — it is the
  same request — so it is not requested by default. Timestamps are always counted
  from the start of the video, even when you asked for a segment.

- **Backups can be password-protected.** Give a password with
  `mindfork backup --password …`, or set it once in settings → "Data" → "Backup
  password" and every copy is encrypted with it — including the ones the app
  makes by itself before a restore or a data-format update. The archive uses
  standard AES-256, so 7-Zip or WinZip still open it with the password if you
  ever need the files without the application. Restoring accepts an encrypted
  copy *and* an old unencrypted one, with nothing to switch; a wrong password is
  refused before anything is replaced, and in a terminal `mindfork restore`
  simply asks for it. The stored password is encrypted and tied to this
  computer, just like a cloud API key — so **write it down somewhere else**: it
  does not move to another machine, and without it an encrypted copy cannot be
  restored. Use a long passphrase (the zip format's password protection is weak
  against a short one), and note that file names and sizes inside the archive
  stay visible — it is their contents that are encrypted.

- **`Ctrl+Z` on the settings screen takes an edit back** (and `Ctrl+Y` re-applies
  it). Settings are saved the moment you change them, so until now a wrong
  keystroke was final — you had to remember what it was and set it back by hand.
  Now one press restores the previous value, and the cursor **jumps to the field
  it just reverted**, so you can see what changed even if it was in another
  section. Cycling a switch past the value you wanted comes back in a single
  press, not one per step. Undo covers what you can edit in a visit to the
  screen; while a text field is open for editing, `Ctrl+Z` still undoes your
  typing, as before. A few things stay outside it by nature: an API key (the app
  never keeps it in the screen), creating or deleting a profile, and confirming
  an MCP server's tool list.

- **Ask before a tool does something outside the app.** A new switch in settings
  → Tools → "Confirm dangerous calls" (off by default) makes the assistant stop
  and show you the call before it runs Python, writes a file, or calls an MCP
  server's tool: you see the code or the path it is about to use. `Enter` runs
  it, `A` runs it and stops asking about that tool until the answer is finished,
  `Esc` declines — declining does not throw away the answer, the assistant is
  told and carries on. Reading files, searching the web and the assistant's own
  notes are never asked about.

- **Search inside the conversation you have open** — `Ctrl+F` in a chat finds text
  in that chat: every match is highlighted at once, a counter shows which one you
  are on out of how many, `Enter` (or `↓`) steps to the next and `Shift+Enter`
  (or `↑`) back, `Esc` closes. Stepping lands on the **line** the match is on, not
  at the top of the message, which matters in a long answer. The message you were
  writing is left completely alone, and the query is remembered if you reopen the
  search in the same chat. Two things worth knowing: the search looks at what is
  actually drawn, so it also finds words inside "thoughts" and tool cards, and it
  cannot find text the renderer has reshaped (a formula, a diagram).

- **Search inside chats, not just their titles** — `Ctrl+F` in the chat list
  (`Esc`) switches the search box between titles and **message text**; the list
  narrows to the chats containing a match, ordered by the sort you already chose.
  Matching is by fragment, so part of a word finds the whole one and `C++`
  searches for itself; words shorter than three characters are ignored, and
  "thoughts" and tool calls are not searched. The index is a separate `cache.db`
  next to your data, filled in the background — deleting it is a safe repair (it
  is rebuilt on the next launch), and it is deliberately not part of backups.
  From there you can go on to the **messages themselves**: `Ctrl+G` opens a
  full-screen list of every matching message, grouped by chat, each shown with an
  excerpt around the match (highlighted), who wrote it and when. `Enter` on a hit
  opens that chat **right at that message**, which is marked in the feed so you
  can see where you landed, with **the word you searched for highlighted inside
  it** — the highlight marks what is actually drawn on screen, so it can also
  land in that message's thoughts or a tool card, and it will not find text the
  renderer transformed (a formula, a diagram). `Esc` from there goes **back to
  the results**, exactly as you left them — same selection, same scroll — so you
  can work through the hits one at a time; a further `Esc` goes on to the chat
  list with the search still running, and the status bar's `Esc` hint says which
  of the two it currently means. `Enter` on a chat in content mode also opens it
  at its first matching message now, instead of at the end of the conversation. A
  very broad query is capped at 200 hits, and the header says "showing N of M"
  rather than quietly truncating.

- **Input prefixes for the embedding model** — a new "Input prefixes" setting in
  the Embeddings tab (Model section): `none` (default), `e5`, `e5-instruct`. Some
  embedding families expect each input marked with its role (`query: ` /
  `passage: `); others, including the default bge-m3, expect bare text and score
  *worse* with a marker — so nothing is applied unless you select it, and when a
  model change is detected whose name looks like an e5, the notice simply says
  which convention it suggests. On a 40-document test the prefixes changed no
  ranking on e5 but widened the gap between a relevant and an irrelevant
  passage — most noticeably in the near-tie cases. Switching the setting counts
  as a change of embedding model: memory rebuilds itself, and `/reindex` is
  offered for the knowledge base.

- **Attaching text files to a chat** — three new input-box commands:
  `/file attach <path>` adds a file to the current chat, `/file remove <name|#N>`
  takes it away, `/file list` shows what is attached (they head the "Commands"
  tab of the help dialog, `F1`). An attached file's text is passed to the model
  with every message of that chat, so it can be asked about at any point in the
  conversation — and removing it genuinely takes it out of what the model sees.
  Attachable: any text file (source code, configs, logs — anything valid UTF-8),
  plus `.html`, `.pdf` and `.docx`, whose text is extracted the same way `/rag
  add` does it. A file's content is snapshotted when attached, so the
  conversation stays coherent even if the file later changes or is deleted.
  A large file is **not refused**: it is attached "by reference" — the prompt
  gets its name, size and the beginning, and the model reads the rest page by
  page on demand, so even a multi-megabyte file can be worked through without
  flooding the context. Such a large file is also indexed for **semantic search**
  in the background, so instead of paging through hundreds of pages the model can
  jump straight to the place it needs — the index belongs to that one chat and
  never mixes with the profile's knowledge base (`/rag add`). Indexing needs an
  embedding server; without one it is simply skipped, with a note, and everything
  else keeps working. Budgets are in the settings "Memory" section
  ("Attachments" group), and the status bar shows a `§ files: N (~tokens)` chip
  with what the attachments actually cost per message.
- **Changing the embedding model is now noticed and reported.** Vectors stored by
  one embedding model are meaningless to another, so on the first use of a new
  one the app says so and sets aside everything the previous model indexed —
  without deleting any of it. Memory (notes and self-observations) rebuilds
  itself as you keep using it; the search indexes of attached files and the
  knowledge base — your own data — are restored by `/reindex`, and until the
  knowledge base is rebuilt, search over it says plainly that it cannot compare
  its vectors. The check does not rely on the vector size, so it also catches a
  swap between two models of the same size and a model file replaced in place. On
  a first run there is nothing to compare against, so nothing is reported and
  nothing is touched.
- **`/reindex`** — a new input-box command that rebuilds every stored vector with
  the current embedding model in one pass: memory, the search indexes of attached
  files and **every** profile's knowledge base (one embedding server serves them
  all, so a model change affects them all at once). It re-embeds the text already
  stored, so it needs no source files on disk, repairs old entries whose file is
  long gone, and brings the search indexes of attached files back without
  re-attaching each one. Runs in the background with a progress banner and is safe
  to interrupt — whatever it has already rebuilt stays rebuilt, and running it
  again continues from there. Listed in the "Commands" tab of the help dialog
  (`F1`).

### Changed

- **A fetched page keeps its code examples.** `fetch_url` used to hand the
  assistant prose only — section headings and every code block were dropped
  before it ever saw the page. On documentation that is not a cosmetic loss:
  each "here is an example:" led nowhere, so the assistant concluded the page had
  arrived damaged and went looking for the source elsewhere, spending several
  tool calls on it. Headings and code (fenced, with the language) now come
  through in their place in the text.
- **A page too large for one answer is attached to the chat instead of being
  cut.** It arrives as an ordinary attachment — visible in `/file list`, read
  page by page and searchable by meaning — so nothing is lost and the assistant
  can reach the parts a summary skipped. Previously such a page was silently
  truncated mid-word with nothing saying so, which made a long page
  indistinguishable from a complete one. A ceiling still exists for genuinely
  enormous pages, and reaching it is now stated in the answer. Such an
  attachment is named after the page's own heading rather than the browser tab
  title — many documentation sites give every page the same tab title, which
  would have left two attached pages sharing one name and the assistant reading
  whichever came first. If two attachments do end up sharing a name, reading one
  by that name now says so instead of picking one.
- **`Home` and `End` reach further with each press.** In the input box they
  still go to the start/end of the row you see on screen — but pressing the same
  key again, when the cursor is already there, now goes on to the whole line you
  typed. Previously a line broken across several rows by word wrap could only be
  traversed with `Ctrl+Home`/`Ctrl+End`, which jump to the ends of the entire
  text. `Home` also stops at the **first non-space character** before the line's
  very beginning, so an indented line is entered at its text.

- **Code blocks without highlighting are drawn as a neat rectangle.** Their
  background used to follow the ragged right edge of the text, so a block read
  as a stack of bars of differing length. Now every row of the block — the
  ` ``` ` fences included — is filled to one width, blank lines inside it too,
  with a blank column along the right edge so the text doesn't run into it.
  The block is sized to its own content and does not stretch across the panel
  (the same rule tables follow); a line too long for the panel is wrapped into
  the rectangle instead of leaving a ragged tail.

- **Moving around the settings screen no longer changes settings by accident.**
  `→` used to step from the section list into the parameters, so `→` and then `←`
  looked like the way in and back out — but `←` on a switch changes its value, and
  the first parameter of most sections is a switch (the server mode, the theme).
  The way back was a silent edit, applied at once and restarting the server. Now
  the model is: **the arrows change a value, `Enter` goes into the parameters,
  `Esc` goes back out** (a second `Esc` closes the screen), and `Tab` switches
  section without moving your focus. The hotkey line at the bottom now changes
  with your focus, so it always says what `Enter` and `Esc` will do, and each of
  the two panes has a marker in its title that turns green when it is the one
  listening to you. Note the two habits that change: `→` no longer enters the
  parameters, and leaving the screen from inside them takes two `Esc` presses.

- **`mindfork backup` and `mindfork restore` now compact the database.** `data.db`
  holds on to the space freed by deleted notes, `/rag remove` and chats whose
  attachment index went away — a backup now packs a compacted copy of it (a
  smaller archive), and a restore compacts what it unpacked, including archives
  made by older versions. A file that can't be read as a database is copied
  as-is, so an unreadable one still gets backed up; the backup never modifies
  the data it is copying.

- **Content arriving on its own no longer drags the feed back to the bottom.**
  If you have scrolled up to re-read something, a tool card, a service note or
  the assistant's next message landing mid-turn now leaves your position alone —
  previously anything arriving snapped the view straight back to the end, which
  made reading during a long answer nearly impossible. What *you* start still
  scrolls to the bottom, as it should: sending a message, opening a chat,
  starting a generation. Scrolling back down to the last line resumes following
  the tail as before.

- A change of the embedding model no longer discards anything: memory and the
  search indexes of attached files are set aside and re-embedded from the text
  already stored, rather than being dropped and rebuilt from scratch. So nothing
  has to be re-attached, and switching **back** to the previous model costs
  nothing at all.
- Switching to an embedding model with a different vector size (via
  `/rag rebuild`) still rebuilds the search index of files attached to chats from
  scratch — it was built by the previous model. Re-attaching a file rebuilds it,
  and so does `/reindex`; reading a file page by page is unaffected.

### Fixed

- **The assistant's model of *you* was not reaching it.** The self-model block the
  assistant carries into every conversation is assembled from four parts — its
  self-description, its active goals, what it has concluded about you, and its
  recent observations — but only the description had a size limit, so on a
  mature profile the description and goals used up the whole block and **the
  other two were silently dropped**. Measured on real data: everything the
  assistant had recorded about the interlocutor, and every observation it had
  written about itself, never left the database. Each part now gets its own share
  of the space, and what one part does not use goes to the next; when a list has
  to be shortened it drops whole entries and says how many are hidden, instead of
  cutting one in half. The assistant can still read the whole thing at any time —
  that view was never truncated. The default size of the block was also raised
  (1200 → 4000 characters), which mostly matters for a self-model that has grown;
  an existing installation keeps its own setting, in "Memory" → "Self-model".

- **The token counter now shows the real number, not an estimate.** With a
  llama.cpp server the exact count it reports arrived a moment *after* the reply
  ended, and was being discarded — so the counter kept showing its own `~`
  approximation, which is off by well over half on some kinds of text.
- **Two labels in the feed ignored the interface language** and were always
  Russian: the heading above an **expanded** "thoughts" block, and the exit-code
  line under a `python_exec` console.
- **Web search no longer reports "nothing found" when it was actually blocked.**
  One of the search engines serves its "prove you are human" page with an
  ordinary success status, so it counted as a normal answer that happened to
  contain no results — and that suppressed the honest "every search engine is
  refusing us right now" message. The assistant was told the web knows nothing
  about the subject and, quite reasonably, went off inventing ways around it.
- **The assistant is told that Python code does not carry over between calls.**
  Each `python_exec` call gets a fresh sandbox: files written by one call —
  `/tmp` included — are gone by the next. Nothing said so, so the assistant would
  download a large file in one call and find it missing in the next, then
  download it again.
- **`backup` and `restore` no longer look like they have hung.** Packing or
  unpacking real data takes seconds, and until now the commands printed nothing
  until it was all over — hardest to read right after `restore` asks for the
  password, where nothing is echoed either, so there is no sign the password was
  taken. Each step now says what it is doing before it does it (checking the
  archive, saving the previous data, clearing, restoring, compacting the
  database), and packing/unpacking counts its files as it goes.
- **Keys pressed while `backup`/`restore` was working no longer land in the
  shell.** They used to sit in the terminal's buffer untouched and be replayed as
  commands the moment the program exited — pressing `Enter` a few times while
  waiting produced a few stray prompts afterwards. They are discarded on the way
  out: they were typed at mindfork, not at the shell.
- **The settings panel no longer explains the wrong thing.** The line about a
  tool being "disabled by a global switch" used to appear under **any** row
  flagged for attention — an MCP server whose tool catalog had changed, or an
  environment variable whose source is missing — where it is about neither that
  row nor anything the user can act on. It now shows only for a tool that really
  is gated, and names the section that holds the switch: the MCP master toggle
  lives in "Plugins", not "Tools".
- **Appending to a file could silently lose what was appended.** `fs_write` with
  `append` did not flush before closing the file, so the text sometimes never
  reached disk — the file simply stayed as it was.
- **An MCP server's status no longer hides that its tools are switched off.** The
  row now reads `ready · tools: 14 · in profile: 0` and points at the "Profiles"
  section: a server can be running while the model sees none of its tools, because
  they are enabled per profile — previously the row just said "ready", and the only
  way to find out was to ask the assistant and be told it has no such tool.

- **Spellcheck no longer underlines links and email addresses.** A URL
  (`https://…`, `www.…`, a bare `example.com/path`) or an address
  (`user@example.com`, `mailto:` and all) in the input box is skipped whole, so
  its host and path fragments are not flagged word by word, and the suggestions
  popup (`Ctrl+G`) stays quiet inside one. Prose around it is checked as
  before — including a missing space after a period (`end.Next`), which is still
  a typo and not a domain, and a mention like `@username`.
- **A Gemini key can now be entered where `youtube_watch` is configured.**
  The "Model" section only offers a key field for a slot that is actually set to
  that cloud, so with a local or OpenAI setup there was nowhere to enter a Gemini
  key — and the video tool needs one whatever the chat engine is. The "Video"
  group in "Tools" now has its own "API key" row, stored on this computer like
  any other key; it is the same shared Gemini key, so entering it here also
  configures Gemini chat and embeddings.
- **`youtube_watch` no longer sends the assistant hunting for a workaround.**
  When video understanding is not configured (or the provider fails), the
  answer now says plainly that the video's content cannot be obtained any other
  way — captions, downloading and web search are all dead ends — so the model
  answers from what it has instead of spending several tool calls trying to
  scrape subtitles, install packages or find `yt-dlp`.

- **A setting's hint is no longer cut off mid-sentence.** The panel at the
  bottom of the settings screen had room for three lines, and longer hints — the
  API key, MCP servers, speculative decoding — simply ran past it, with the part
  that explained what to actually do left unread. The panel is now as tall as
  the longest hint in the section needs, and stays that height while you step
  through its fields, so the list underneath doesn't shift about.
- **Zig code blocks are highlighted — and twenty-one other languages with them.**
  A ` ```zig ` block came out as flat text on a grey background, and so did
  `toml`, `dockerfile`, `powershell`, `swift`, `typescript`, `kotlin`, `scss`,
  `sass`, `graphql`, `terraform`, `elixir`, `solidity`, `julia`, `nix`, `dart`,
  `protobuf`, `cmake`, `nginx`, `vue`, `svelte` and `nim`: the syntax set the
  app shipped with covers only what Sublime Text's defaults did, and none of
  these were in it. Real grammars for all twenty-two now ship with the app.
  `jsonc`/`json5` and `v` highlight too, through the closest grammar the app
  has. Nothing to configure, and startup is no slower — the grammars are
  compiled in when the app is built.
- **Editing a server setting and taking it back no longer reloads the model for
  nothing.** A change and its undo both asked for a restart, and the app then
  restarted the server with the settings it was already running — on a local
  model that means unloading and reloading a multi-gigabyte file. The app now
  compares against what each server is actually running, so a restart only
  happens when something really differs. The same applies to MCP servers, where
  a needless re-apply killed and respawned their processes.

- **Pasted HTML no longer disappears from the conversation.** A message containing
  a block of raw HTML — a table copied out of a README, an answer a model wrote in
  HTML — rendered as an empty space: the whole block, prose and all, was dropped.
  Its text is now shown (tags stripped, cells reading across the line, `&amp;` and
  friends decoded, an `<img>` showing its alt text and address). Style sheets and
  scripts stay hidden, as does the markup itself — those are not part of what was
  written.

- **A server that starts after the app is now picked up on its own.** The
  readiness check ran once and then stopped, so starting the app before
  `llama-server` — the ordinary order of things for a local setup — left
  generation refused even after the server had finished coming up, until the app
  was restarted or an engine setting was touched. Servers are now re-checked
  continuously: every minute while healthy, every five seconds while unavailable,
  so a server that comes back is noticed within seconds and simply starts working.
  The same applies in reverse — a machine that goes down no longer keeps a green
  indicator. To avoid a nervous indicator, an available server is only reported as
  unavailable after three checks in a row fail, while a single successful check
  restores it immediately.

- **A managed server whose process dies is now reported instantly and restarted.**
  When the app launches `llama-server` itself and that process dies (a corrupt
  model file, out of memory), this is now noticed in a fraction of a second rather
  than on the next check, and the server is relaunched automatically — up to three
  times in five minutes, after which it is left alone and reported as unavailable,
  so a model that cannot load doesn't spin in an endless restart loop. A server
  running elsewhere is never restarted by the app — it isn't ours to restart — but
  it is watched, and it recovers by itself once it comes back.

- The embeddings indicator no longer reports "ready" for a server that cannot be
  reached. Its status was derived from the settings alone — a filled-in address
  was enough to light the chip green — so an embedding server on a machine that
  was switched off, or simply not running, still looked healthy, and the problem
  only surfaced later as an error from the first search over memory or the
  knowledge base. The app now checks the server the same way it already checked
  the chat server: the chip shows "connecting…" while the check runs, then either
  "ready" or the reason it is unavailable (the settings window spells the reason
  out). A cloud embedding provider has nothing to wait for and stays ready
  immediately, as before.

- Search over memory, the knowledge base and attached files no longer degrades
  in silence after the embedding model changes. Nothing ever re-embedded an
  existing note, so recall kept matching new queries against vectors from the old
  model; with a model of a different vector size it returned arbitrary notes
  outright, and the duplicate checks that keep memory from bloating stopped
  firing altogether. Knowledge-base search now refuses plainly, naming
  `/reindex`, instead of answering from vectors it cannot compare.
- The checks that decide when two pieces of memory say the same thing — duplicate
  notes and observations, near-identical traits — now follow the embedding model
  in use instead of being tuned to one particular model. Every model rates
  similarity on its own scale, so after a model change a fixed cut-off can drift
  into "nothing is ever a duplicate" or, just as bad, "everything is": on one of
  the models tested, memory would have been told that entirely unrelated traits
  meant the same thing. The app now measures the new model's scale once, when it
  first notices it, and shifts the cut-offs to match. Nothing changes for a setup
  that has not changed models, and if the measurement fails the previous
  behaviour is kept.
- Knowledge-base search results (`rag_search`) are readable again: found
  fragments are numbered and set apart from one another, and their text is shown
  exactly as it is in the source. Previously a fragment several lines long ran
  into the next one, and a heading inside a fragment was rendered as a heading of
  the reply itself, tearing the result apart — which happened with practically
  every `.md` file, since each of its fragments starts with its section heading.

### Security

- An MCP server's token, whether typed in or imported from another client's
  configuration, is stored the way the cloud API keys are: encrypted with a key
  belonging to this computer, never written to the settings file in the clear
  and never shown in the interface. An imported configuration therefore does not
  turn its literal tokens into plaintext on your disk. The same limitation
  applies as for the API keys — this protects the file, not against programs
  running under your own account.

## [0.9.4] — 2026-07-26

### Added

- **beautifulsoup4 in the Python sandbox** — `mindfork-rs sandbox setup` now also
  installs BeautifulSoup (with `soupsieve` for CSS selectors), so sandboxed code
  can parse HTML — a natural companion to the already-available `requests`. An
  existing sandbox picks it up by re-running the same command; everything already
  installed is skipped.

- **Custom names for the user and the assistant** — two new fields in the
  settings "Profiles" section ("Persona" group). When set, the name replaces the
  role headers in the chat feed (in caps: `GAIA` instead of `YOU`) and the labels
  when copying the conversation with `F5` (`Gaia:` instead of `User:`). Both are
  empty by default, which keeps the usual labels in the interface language; the
  names apply to the profile's existing chats immediately, so they can be changed
  at any time.

- **Impersonation profiles** — the user personas the model writes a message as
  (`Ctrl+U`) are now a list of their own, each with its own name and system
  message, instead of a single text field buried on the assistant profile. The
  "Impersonation" subsection of the settings "Profiles" section now edits exactly
  that list (`Ctrl+N` — create, `Ctrl+D` — delete), and an assistant profile picks
  which persona its chats use via the new "Impersonation profile" field. Several
  assistant profiles can share one persona; not choosing one keeps the previous
  behaviour (a shared default text).

### Changed

- **The project site `mindfork.io`** is now carried by the package metadata as
  well: the Windows installer shows it as the publisher link in "Apps &
  features" (support and updates there now point at GitHub issues and releases
  respectively), and the Linux packages use it for `Homepage:`/`URL:`. Every
  GitHub Release page also gains a footer linking the site and the install guide
  as of that release. The site itself is not up yet — the repository stays the
  live destination for issues and downloads.

### Fixed

- **A newly created profile is now selectable right away.** `Ctrl+N` in the
  settings "Profiles" section created the profile, but the settings screen never
  learned about it — it couldn't be selected or edited until the app was
  restarted. The new profile is now delivered to the screen and selected
  automatically; deleting a profile likewise refreshes the list immediately.
- **Ctrl shortcuts now work under any keyboard layout on Windows** — previously
  only the standard Russian one was handled (via a built-in table), so under a
  Greek, Hebrew, Georgian, Bulgarian, Armenian, … layout `Ctrl+Q`, `Ctrl+P` and
  the rest simply did nothing. The physical key is now resolved through the
  layout itself, which also covers the Russian letters sitting on punctuation
  keys (which the table never had) and non-standard variants such as Russian
  Typewriter. On Linux, Cyrillic works as before, plus whatever the terminal
  itself handles (the GNOME Terminal family copes with every layout on its own).

### Data

- Role names (`Profile.character_names`) used to be seeded with placeholder values
  that nothing ever displayed. Now that they are shown, those seeds are cleared once
  at startup, so the feed and the `F5` export keep using the interface language's
  labels; a name you chose yourself is left alone. New profiles start with the fields
  empty. No schema-version bump.
- The legacy impersonation system message stored on an assistant profile
  (`Profile.impersonation_system_message`) is migrated once at startup into a named
  impersonation profile ("«profile name» (impersonation)") and linked back. The
  migration is idempotent and the old field is left on disk untouched, so nothing is
  lost and a downgrade still finds its data. No schema-version bump (the new fields
  are additive).

## [0.9.3] — 2026-07-24

### Changed

- **The help dialog (`F1`/`?`) was redesigned in KDE/Qt style** — instead of one
  long hotkey list, it's now a modal window with a logo in the header and tabs:
  **"About"** (author, version, links to the site/repository/crate), **"Shortcuts"**,
  **"Commands"** (the `/rag …`/`/tts …` commands, split out of the shortcuts list),
  **"License"** (MIT text), and **"Components"** (third-party dependencies with
  versions and licenses). Switching tabs — `Tab`/`←→`, scrolling — `↑↓`/`PgUp`/`PgDn`,
  closing — `Esc`; the last open tab is remembered. The window and dialog title is
  `mindfork v<version>`.
- **The project's source language is now English** — all documentation, code
  comments and internal diagnostics were translated from Russian, in
  preparation for going open source. This is not an i18n rollback: user-facing
  text stays localizable, and Russian remains a fully supported interface and
  agent language.
- **New profiles get English default character names** ("You"/"Assistant"/
  "System") instead of Russian ones. Existing profiles keep their stored names
  (no migration), and the names stay editable in the profile settings.

### Fixed

- **Several user-facing strings ignored the selected language** and always
  appeared in Russian: server connection errors, `/rag` command errors and the
  usage hint, the "conversation copied" confirmation, agentic-loop notices
  (tool disabled, time limit, round limit), the interlocutor description used
  for impersonation, and the Python-mode labels in the settings. All of them
  now follow the interface or agent language, as appropriate.
- **A failed `fs_read` was rendered as a highlighted code block** in the feed
  for profiles in any language other than Russian — the failure was detected by
  matching Russian text.

## [0.9.2] — 2026-07-23

### Added

- **Chat message text-to-speech (TTS)** — the `/tts` command in the input box:
  `/tts` reads the last message aloud, `/tts N` — the last N, `/tts all` — the
  whole conversation, `/tts stop` — stops it, `/tts pause`/`/tts resume` — pause
  and resume (handy for long text). A separate voice can be set for the user —
  then `/tts all` reads the user's and the assistant's lines in different voices.
  Code blocks, mermaid diagrams, tables, and formulas are not read aloud — a short
  note ("code block skipped") is spoken instead; "thoughts" and tool calls are
  never voiced at all. The provider is chosen separately from the chat engine, on
  the new "Speech" tab of the "Model" section: the OpenAI cloud (default,
  `gpt-4o-mini-tts`, voice `onyx`), the Gemini cloud, or any third-party
  OpenAI-compatible TTS server; the cloud API key is the same one already entered
  for chat. The same tab holds the voice, tone instructions, speed, and behavior
  (voice roles; stop on chat switch / on generation start). Playback is pipelined
  (the next chunk is synthesized while the current one plays). While speech is
  playing, a "♪ speaking" icon is shown in the status bar. If there's no sound
  card (e.g. an SSH session), the app reports this and keeps working.
- **Entering API keys directly in settings** — environment variables are no
  longer required. In the cloud modes (OpenAI / Gemini / Claude) a new "API key"
  field appeared: `Enter` opens a masked input (characters shown as `•`), `Del`
  removes the key. The field only shows a status — "set (this computer)" or
  "not set"; a stored key can't be viewed or copied, editing it means re-entering
  it. One key serves chat, impersonation, and embeddings for a given provider. The
  previous approach — the "API key (env)" field with an environment-variable name —
  remains as a fallback and is used when no key has been entered.
- **Application icon on Windows**: `mindfork-rs.exe` now carries its own icon —
  visible in Explorer, the taskbar, Alt+Tab, and shortcuts. The installer got the
  same icon and a logo in the wizard header.
- **Application-menu entry on Linux**: the packages (deb/rpm/pkg.tar.zst) install
  a `.desktop` file and theme icons, so mindfork-rs shows up in the menu with an
  icon (launches in a terminal).
- **Logo in the help dialog**: the help overlay (`F1`) shows the mindfork mark
  using terminal glyphs — the glyph and the word `mindfork` side by side, in the
  header above the hotkey list. It's drawn only when the window is large enough
  to fit both the mark and the whole list.

### Data

- **Stored API keys in `settings.json`**: keys entered in the app go into a new
  `api_keys` section — **encrypted and tied to this computer**. The settings file
  can still be moved between machines: on a new one the keys need to be re-entered,
  and moving back to the original machine makes them readable again. The format is
  extended without a migration — old settings are read as-is.

### Security

- The key is stored in the config only in encrypted form (Windows — the system
  DPAPI, Linux — a key derived from the machine identifier) and is never shown in
  the UI: a copy of the settings file, a backup, or cloud sync does not expose the
  key. This scheme does not protect against programs running under your own
  account on the same computer — the same limitation browser password managers
  have.

### Changed

- **The terminal window title on Windows** now shows the program name —
  "mindfork" (visible in the taskbar and Alt+Tab).
- **Unified selection style in the spellcheck suggestions popup (`Ctrl+G`)**: the
  selected option is no longer highlighted by inverting the whole line — it's now
  highlighted the same way as in the chat list, settings, and the self-model
  screen: a soft background with a green bar on the left.

### Fixed

- **The emoji popup (`Ctrl+B`) no longer leaves a mark on screen**: after closing
  the window, a colored "leftover" remained where the selected emoji had been —
  half of a wide glyph that the terminal didn't clear. Such a frame is now
  redrawn in full, without flicker.
- **Stray space after `❤️` when returning from the chat list / self-model screen
  (`F3`)**: a feed line with such an emoji would drift one column to the right
  and only straighten out after scrolling. Switching screens now redraws the
  frame in full. The same drift could appear in the input box when editing text
  to the left of an emoji — also fixed.
- **Emoji feed artifacts during streaming**: while a reply with emoji was
  streaming (and after adding a note — e.g. "Conversation copied to clipboard"
  via `F5`), leftover pieces of the previous frame stuck around on older
  terminals and disappeared only after scrolling. Now a feed content change also
  triggers a full redraw, not just scrolling.
- **Scrolling a feed with emoji like `🗂️`/`🕸️` no longer shifts lines**: during a
  full redraw, the tail of such a line used to drift one column to the right —
  a neighboring wide emoji could vanish and the feed's right border could shift.
  The full redraw was reworked so it no longer touches the second half of a wide
  glyph.
- **The spellcheck suggestions popup (`Ctrl+G`) no longer leaves a highlight
  trace**: the "➕ Add to dictionary" item could keep half of its selection
  background after the popup closed — the same defect as in the emoji popup.
- **Emoji popup: rows no longer drift**: two emoji in the grid (`❤️`, `✌️`) took
  up an extra terminal column beyond what was accounted for, which could make a
  neighboring emoji disappear and shift the popup's border. They were replaced
  with the equal-width `💖` and `🤞`; the rest of the set is unchanged.

## [0.9.1] — 2026-07-18

### Added

- **RAG indexes HTML** (`.html`/`.htm`): readable text is extracted from the page
  (article paragraphs, without nav/header/footer/scripts) and added to the
  knowledge base alongside `.txt`/`.md` via the `/rag add` command. No new
  dependencies.
- **RAG indexes PDF and DOCX** (`.pdf`/`.docx`): plain text is extracted from the
  document and added to the knowledge base via `/rag add` (a scanned/image-only
  PDF with no text layer yields nothing — that's expected). DOCX is parsed with
  existing tooling; a pure-Rust `pdf-extract` dependency was added for PDF.
- **Chunk-level RAG indexing progress**: when adding a large file, the banner now
  shows "chunks N/M" and advances as embedding proceeds, instead of freezing
  until the whole file is done (embedding now runs in size-limited batches).
- **RAG search removes duplicates across sources**: if the same passage was
  indexed from different files, it's shown only once in search results (the
  model doesn't get a repeat). Relevance order is preserved.
- **Self-model auto-consolidation ("sleep")**: every N assistant replies, a
  background task tidies up the self-model on its own — merges duplicate
  observations, shrinks an oversized description, links contradictions (the
  model silently calls its own tools; the chat is untouched). A separate
  "Auto-consolidation (every N)" toggle lives in the "Memory" → "Self-model"
  section (0 — off, by default; only works in profiles with self-model tools
  enabled). A quiet "self sleep" indicator shows in the status bar while it
  runs. During consolidation/reflection the model also sees where a paragraph of
  its self-description semantically duplicates an already-recorded observation,
  so it can move the repeat into an observation or merge the description with
  it. It also keeps the interlocutor's interest list "current" by dropping ones
  that haven't been confirmed in a while.
- **Plugins: MCP server tools** — connect external tools from the Model Context
  Protocol ecosystem (files, git, GitHub, databases, …) without rebuilding the
  app: servers are described in `settings.json` (the `mcp` section), their tools
  are enabled via profile toggles grouped under "Plugins (MCP)"; server statuses
  and full tool descriptions are visible in settings. Cancelling with Esc is no
  longer blocked by a long call to any tool. See
  [docs/install.md §4.2](docs/install.md).
- **Import from other apps**: the `mindfork import <file>` command reads the
  documented, neutral [mindfork-import](docs/import-format.md) format (JSON with
  profiles and chats). The file is produced by an external converter from the
  source app's format; the import is idempotent (running it again updates the
  same profiles/chats instead of creating duplicates), and a file from a newer
  format version is rejected.
- **Mermaid diagrams in the feed**: ` ```mermaid ` blocks (flowchart and
  sequence) render as text art instead of printing the source. On any failure —
  broken syntax, a diagram too wide, an unsupported type — the block falls back
  to showing the source, as before. The "Mermaid diagrams" toggle is in the
  "Interface" section (on by default); in old-terminal compatibility mode the
  diagram is drawn with ASCII glyphs.
- Official release builds for **Windows** and **Linux** are published on GitHub
  Releases (archives with the binary and docs, plus a `sha256sums.txt` checksum
  file).
- **Spellcheck dictionaries** (`data/dictionaries/`) were added to the release
  archives — spellcheck works out of the box after extraction.
- **Auto-detecting the interface language from the OS locale** on a fresh
  install with no `settings.json`/`defaults.json` (a bare portable archive, a
  deb/rpm package): a Russian locale → Russian UI, otherwise English. An
  explicitly set language (in `settings.json` or `defaults.json`) still takes
  priority.
- **Linux packages**: releases now ship `deb` (Debian/Ubuntu), `rpm` (Fedora),
  and `pkg.tar.zst` (Arch). They install the app system-wide (data goes to the
  standard OS user folder); dictionaries are picked up from the install
  directory.
- **Windows installer** (`setup.exe`, Inno Setup): a per-user install requiring
  no administrator rights, a wizard for choosing the app language and data
  location, a bilingual UI (Russian/English). The installer is unsigned
  (SmartScreen will warn).

### Changed

- Spellcheck now also finds dictionaries in the **portable layout next to the
  binary** (`data/dictionaries/`), not only in the data directory. With a system
  install (data in the user's folder), dictionaries placed next to the program
  are now picked up — previously spellcheck silently didn't work in that mode.
- The install-defaults file `defaults.json` is now read correctly even with a
  UTF-8 BOM (an installer or an editor may add one) — startup no longer fails
  because of the byte-order mark.

### Fixed

- Mermaid diagrams no longer **flicker while a reply is streaming**: until the
  server finishes the block (no closing ` ``` ` yet), it's shown as source, and
  only then rendered as a diagram — previously a partially received block would
  alternate between rendering as a truncated diagram and falling back to source
  on every chunk.
- A corrupted `settings.json` is no longer silently overwritten with defaults —
  the app reports an error instead of losing the file.
- A single corrupted chat file no longer blocks startup: it's skipped with a
  warning logged, and stays on disk for manual recovery.

### Removed

- The `import-lamellama` command: LameLLaMA import is now handled by an external
  converter that emits a mindfork-import file, plus the `import` command
  (running the old command prints a hint about the replacement). Previously
  imported data is unaffected.

### Data

- The schemas of stored data (`settings.json`, `profiles.json`, `chats/*.json`,
  and the `data.db` SQLite database) are now versioned, and the app checks their
  compatibility on startup. A migration framework is now in place: future format
  changes will update the data automatically (DB migrations run in
  transactions — an interrupted update won't leave the database in a partial
  state), and a backup is created before migrating.
- Data created by a **newer** version of mindfork is no longer read "as best it
  can": the app will report that you need to update or restore a backup
  (protection against silent corruption when rolling back to an older version).
- A schema-version manifest was added to backups; when restoring a backup made
  by a newer app version, `mindfork restore` prints a warning.

### Security

- MCP servers are enabled via a **double opt-in** (a master switch, off by
  default, plus a per-tool toggle in the profile); a server's tool catalog is
  **pinned on first approval** — if a server changes its tool set/descriptions
  after an update, they're unavailable to the model until reconfirmed
  (protection against tool substitution). Secrets are passed to servers only as
  environment-variable names; `.bat`/`.cmd` commands are forbidden (BatBadBut).
- Updated `anyhow` to 1.0.103 (fixes RUSTSEC-2026-0190 — unsoundness in
  `Error::downcast_mut`). Added a weekly dependency audit (`cargo-deny`).

## [0.9.0] — 2026-07-15

First tracked release. The project completed the entire M0–M9 plan plus
extensive post-M9 work; below is a summary of features by track (detailed
history is in the [docs/journal/](docs/journal/) log).

### Added

- **Chat with local and cloud models.** Local Gemma 3/4 and Qwen 3.5/3.6 via
  llama.cpp `llama-server` (managed subprocess or external), plus cloud APIs:
  OpenAI (Responses), Google Gemini (native `generateContent`), and Anthropic
  (Claude, Messages) — a single mode selector, the key stored as an
  env-variable name.
- **Isolated profiles**, multi-chat, input-box drafts, chat auto-naming,
  regenerate/delete/edit of the last exchange, copying the conversation (`F5`).
- **Client-side agentic loop with tools**: introspection (editing the system
  message and sampling), notes, RAG (a knowledge base with `/rag` commands),
  web search, `fetch_url`, a calculator, date/time, files, a sub-agent,
  "thoughts" (CoT).
- **Agent self-model** (`F3`): self-description, goals, a user model, an
  observation narrative; manual editing + auto-reflection. **Notes
  connectivity**: semantic search, a link graph, supersession with a "scar",
  consolidation ("sleep"), cross-organ links (notes ↔ observations ↔ RAG).
- **Impersonation** (`Ctrl+U`) — the model writes a line on the user's behalf.
- **Python sandbox** (Wasmer/WASIX) for `python_exec` with isolation; assets
  are installed with `mindfork sandbox setup` (numpy/pandas/requests out of the
  box).
- **Multi-language support**: agent language (prompts/tools), interface
  language, external locales (`data/locales/*.json`) and new languages without
  a rebuild; all CLI text lives in locale bundles.
- **UI**: a custom markdown renderer (tables, LaTeX, code highlighting), a
  custom multiline input box (selection, undo/redo, mouse, emoji), themes
  (auto/dark/light), an old-terminal compatibility mode, spellcheck,
  scrollbars, a settings screen with field groups and search.
- **CLI**: backup/restore (`backup`/`restore`), import from LameLLaMA (.NET),
  locale-bundle export.
- **CI** (GitHub Actions): lint + tests on Linux and Windows; a pinned
  toolchain.

### Data

- Storage: JSON (config/profiles/chats, atomic writes + `.bak`) and SQLite
  (notes/RAG/self-model, sqlite-vec, per-profile isolation). Schema format is
  v1; schema versioning and migrations are formalized in later releases.

[Unreleased]: https://github.com/vshylov/mindfork-rs/compare/v0.32.3...HEAD
[0.32.3]: https://github.com/vshylov/mindfork-rs/compare/v0.32.2...v0.32.3
[0.32.2]: https://github.com/vshylov/mindfork-rs/compare/v0.32.1...v0.32.2
[0.32.1]: https://github.com/vshylov/mindfork-rs/compare/v0.32.0...v0.32.1
[0.32.0]: https://github.com/vshylov/mindfork-rs/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/vshylov/mindfork-rs/compare/v0.30.0...v0.31.0
[0.30.0]: https://github.com/vshylov/mindfork-rs/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/vshylov/mindfork-rs/compare/v0.28.2...v0.29.0
[0.28.2]: https://github.com/vshylov/mindfork-rs/compare/v0.28.1...v0.28.2
[0.28.1]: https://github.com/vshylov/mindfork-rs/compare/v0.28.0...v0.28.1
[0.28.0]: https://github.com/vshylov/mindfork-rs/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/vshylov/mindfork-rs/compare/v0.26.4...v0.27.0
[0.26.4]: https://github.com/vshylov/mindfork-rs/compare/v0.26.3...v0.26.4
[0.26.3]: https://github.com/vshylov/mindfork-rs/compare/v0.26.2...v0.26.3
[0.26.2]: https://github.com/vshylov/mindfork-rs/compare/v0.26.1...v0.26.2
[0.26.1]: https://github.com/vshylov/mindfork-rs/compare/v0.26.0...v0.26.1
[0.26.0]: https://github.com/vshylov/mindfork-rs/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/vshylov/mindfork-rs/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/vshylov/mindfork-rs/compare/v0.23.1...v0.24.0
[0.23.1]: https://github.com/vshylov/mindfork-rs/compare/v0.23.0...v0.23.1
[0.23.0]: https://github.com/vshylov/mindfork-rs/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/vshylov/mindfork-rs/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/vshylov/mindfork-rs/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/vshylov/mindfork-rs/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/vshylov/mindfork-rs/compare/v0.18.3...v0.19.0
[0.18.3]: https://github.com/vshylov/mindfork-rs/compare/v0.18.2...v0.18.3
[0.18.2]: https://github.com/vshylov/mindfork-rs/compare/v0.18.1...v0.18.2
[0.18.1]: https://github.com/vshylov/mindfork-rs/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/vshylov/mindfork-rs/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/vshylov/mindfork-rs/compare/v0.16.1...v0.17.0
[0.16.1]: https://github.com/vshylov/mindfork-rs/compare/v0.16.0...v0.16.1
[0.16.0]: https://github.com/vshylov/mindfork-rs/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/vshylov/mindfork-rs/compare/v0.14.1...v0.15.0
[0.14.1]: https://github.com/vshylov/mindfork-rs/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/vshylov/mindfork-rs/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/vshylov/mindfork-rs/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/vshylov/mindfork-rs/compare/v0.11.2...v0.12.0
[0.11.2]: https://github.com/vshylov/mindfork-rs/compare/v0.11.1...v0.11.2
[0.11.1]: https://github.com/vshylov/mindfork-rs/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/vshylov/mindfork-rs/compare/v0.10.2...v0.11.0
[0.10.2]: https://github.com/vshylov/mindfork-rs/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/vshylov/mindfork-rs/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/vshylov/mindfork-rs/compare/v0.9.9...v0.10.0
[0.9.9]: https://github.com/vshylov/mindfork-rs/compare/v0.9.8...v0.9.9
[0.9.8]: https://github.com/vshylov/mindfork-rs/compare/v0.9.7...v0.9.8
[0.9.7]: https://github.com/vshylov/mindfork-rs/compare/v0.9.6...v0.9.7
[0.9.6]: https://github.com/vshylov/mindfork-rs/compare/v0.9.5...v0.9.6
[0.9.5]: https://github.com/vshylov/mindfork-rs/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/vshylov/mindfork-rs/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/vshylov/mindfork-rs/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/vshylov/mindfork-rs/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/vshylov/mindfork-rs/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/vshylov/mindfork-rs/releases/tag/v0.9.0
