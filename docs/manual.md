# The mindfork manual

How to use the application, once it is installed and a model is connected.

Three neighbours to this document, so you know when to leave it:

- **[install.md](install.md)** — installing, where the data lives, connecting an
  engine, the Python sandbox, MCP servers, speech, backups. Setup, not use.
- **`F1` inside the app** — the reference: every key **by screen**, every
  command, the licence, the legal texts and the third-party components, and
  on *About* the folders the program, its data and its logs are in. It is
  always current, because it is generated from the same code that handles the
  keys. This manual explains; `F1` lists.
- **[mindfork.io/articles](https://mindfork.io/articles/)** — why the parts work
  the way they do: the self-model, vector search, the sandbox, the trust
  boundaries, the code workspace.

Everything below assumes the defaults. Where a setting changes the behaviour,
the path to it is given as `Ctrl+P → section → field`.

## 1. The first five minutes

### Starting it

Run `mindfork` in a **real terminal**. The interface takes over the whole window
and gives it back on exit.

It will not run where there is no terminal — a pipe, a CI job, an agent's shell.
It says so and exits with code 2 rather than filling your log with escape
sequences. A second copy of the app on the same data directory does the same:
one line saying the first one is running, and exit code 2.

### If you have no model yet

```
mindfork demo
```

A seeded conversation against a scripted engine: no model download, no key,
nothing written outside a temporary folder. It is the fastest way to see whether
you like the shape of the thing.

### Already running Ollama or LM Studio?

Start its server — `ollama serve` or the Ollama app; in LM Studio,
`lms server start` or its Developer tab — and start mindfork. With no model
connected yet, it looks at both on this computer and lists what it finds under
**Local servers**: one row per server and model, a loaded model first. `Enter`
uses the row — written into the settings as the `external` mode below — and,
when no embedding model is set up yet, the same server's embedder comes with it,
so notes and the knowledge base search by meaning from the first message. `Esc`
leaves everything as it was. Type `/local` to look again at any time, after
starting a server or to switch to one. How to give either server a large
enough window is in [install.md §3](install.md).

### Connecting a model

Open settings — `Ctrl+P` (or type `/settings`) — and go to **Model/server**. The
**Mode** field cycles through the seven modes with `←/→`:

| Mode | What it is |
|---|---|
| `managed` | the app launches its own `llama-server` child process from a binary and a GGUF file on this machine |
| `external` | any OpenAI-compatible server you already run: llama.cpp, vLLM, LM Studio, Ollama, a gateway such as LiteLLM, or another hosted OpenAI-compatible API |
| `openai` · `gemini` · `claude` · `grok` · `deepseek` | the cloud providers, each with its own key and model |
| `openrouter` | the OpenRouter gateway: one key in front of every vendor's models, the same key for the assistant, impersonation, embeddings and speech — and for watching videos, if you choose it there (§6) |

For a cloud mode, fill in the API key (it is stored encrypted and bound to this
machine, and never shown back) and then the **model**: press `Enter` on that
field and the app asks the provider what it serves, then offers the list. Type to
filter it, `Ctrl+R` asks again, and the first row of the list is the old way —
typing a name by hand. Where a provider says which of its models are for chat,
the list is narrowed to those; where it says nothing, everything it lists is
offered with the likely ones first.

In the `openrouter` mode that list says more, because the gateway publishes
more: each row carries the model's context window, the price of a million tokens
in and out, and `no tools` for a model that cannot call them — which, in an app
driven by tools, means it can only chat. The list opens **before** a key is
entered (the gateway's catalogue is public); with a key it is your account's own
list, narrowed by the privacy and provider settings you made there. The key
itself is checked when an engine in this mode is applied, the embedder
included: a key the gateway refuses shows in that engine's status chip, in the
gateway's words, instead of failing your first message. Setup in full, and what
the app tells OpenRouter about itself —
[install.md §3.2](install.md).

For `managed`, the **Binary** field may be left empty — the app then uses the
build `mindfork llama setup` installed last, or a `llama-server` sitting next to
it. The **Model** field there is a path to a `.gguf` file, not a name: a managed
server with no model starts nothing at all, deliberately. All of this section's
managed fields can also be written from the command line in one go —
`mindfork setup --model … --ctx … --verify` ([install.md](install.md) §3.3).

The status chip at the top right of the section says where the engine stands:
`● ready`, `◐ connecting…`, `✕ not configured`, or a refusal with its reason.

Full details of every field — ports, context size, GPU layers, speculative
decoding — are in [install.md §3](install.md).

### Your first message

`Esc` closes settings. Type into the box at the bottom and press `Enter`.
`Shift+Enter` (or `Alt+Enter`, or `Ctrl+J`) makes a line break instead; the box's
footer names the one your terminal can deliver, and *Settings → Interface → Line
break key* picks another when that guess is wrong.

While the reply streams, `Esc` stops it. What arrived stays, and `/continue`
resumes from where it stopped.

## 2. The screens

One chat screen, and six others reachable from it. Every screen also has a typed
command, because some terminals keep the keys for themselves (VS Code's
integrated terminal claims `Ctrl+P`, `F1`, `F3` and `F5`; a browser tab never
delivers `Ctrl+N`).

| Screen | Key | Command | What it is for |
|---|---|---|---|
| Chat | — | — | the conversation, the input box, the status line |
| Chat list | `Esc` | `/chats` | every conversation: search, sort, per-profile isolation, subagent transcripts folded under their parent |
| Settings | `Ctrl+P` | `/settings` | eight sections; the engine, sampling, tools, plugins, memory, data, profiles, interface |
| Self-model | `F3` | `/self` | what the assistant currently thinks about itself and about you |
| Tasks | `F7` | `/tasks` | every background run across every chat, the follow-ups a companion planned, and the app's own quiet work |
| Notes | — | `/notes` | what the assistant wrote down about you: read, search, edit, delete — and which notes this conversation's prompt carries |
| Changes | `F4` | `/changes` | what the assistant changed in the attached project, as a diff |
| Search | `Ctrl+G` | `/search <text>` | messages across every chat, grouped by conversation |
| Help | `F1` | `/help` | the reference |

`Esc` is the way back everywhere. From the chat it opens the chat list; from a
search result it returns to the results; from a screen it returns to the chat.
The status line says which.

## 3. Chats and profiles

### The conversations

`Ctrl+N` starts a new chat and asks which profile it belongs to (`/new <name>`
picks one, and the list over the box completes the name). `F2` renames the open chat, `Ctrl+D` clones it, `F5`
copies the whole conversation to the clipboard, and `/export md|json` writes it
to a file — the `json` form can be imported back.

Every message carries its number, `#12`, at the right end of its header. The
last number is the count the chat list shows for the chat, and `/copy last N`
counts the same messages. The number is not part of the text: a selection does
not take it.

**Branches.** `/fork N` continues the conversation from message N and keeps what
followed as a branch of the same chat. At a reply of the assistant the
conversation goes on after it; at your own message its text returns to the box,
so you can write it again and go on from there. `/fork` alone lists the messages
to pick from.

A message that has other variants shows which one it is before its number:
`‹2/3› #11` is the second of three ways the conversation went from there.
`/branch N K` switches message N to variant K, `/branch` alone lists every
branch of the chat, and with the mouse a click on `‹` or `›` goes to the
neighbouring variant. Coming back to a branch restores the conversation as you
left it. The conversation stays where you are looking: a message whose variant
you switch does not move while it is on the screen, so you can click `‹` and `›`
back and forth to compare, and a message switched from elsewhere is brought to
the top. A click on a number writes it into `/fork` or `/branch` when one of
them is in the box.

`Ctrl+R` and `Ctrl+E` make branches too. A regenerated reply does not replace
the old one: the new reply is `‹2/2›`, and `‹` brings the first back. An
exchange you took back with `Ctrl+E` stays in the chat as a branch, and the
note under the conversation names the command that returns to it. Nothing
either key removes is lost.

**Correcting a message.** `/edit N` fixes a typo where it stands, with nothing
under the message removed and no branch made. The message's text opens in the
input box, which turns into its editor: the title says `editing #N` and the
border takes the accent colour. `Enter` keeps the change, `Esc` cancels it, and
either way the box comes back as you left it, with the text you were typing and
its undo history. `↑` in an empty box opens your last message; `/edit` alone
lists the messages to pick from. Your messages and the assistant's replies can
both be edited — a reply that called tools edits its last part with text. The
header of an edited message says *edited*; the old text is not kept. When the
message you corrected already has a reply, the note says so, and `Ctrl+R`
writes the reply again for the new text. While the editor is open the keys that
would leave the conversation — `Ctrl+N`, `Ctrl+P`, `Ctrl+R` and the like — wait,
and the status bar says why.

A fork changes the conversation and nothing else. Notes the assistant saved,
files it wrote and changes it made to your project stay as they are; `F4` still
shows and reverts what it did to the project. The assistant itself reads only
the conversation in front of you: a branch you left is not in its request and
not in what its tools find. So do `F5`, `/copy`, `/export` and — until you ask
otherwise, below — the searches: they take the conversation in front of you, and a
word said only in a branch is found once that branch is the one you are in. A
backup takes the chat whole, branches included.

If you want the assistant to look at a branch — "compare this with what you
answered before I regenerated" — switch **`branch_read`** on in the profile's
tools (`Ctrl+P → Profiles`, the *Conversation control* group; it is off by
default). It can then list the chat's branches and read one when you ask, by the
same `N K` you would give `/branch`. That includes the replies you had
regenerated and the exchanges you took back, which is why it is a switch. With
the tools for other conversations on as well, it reads another chat's branches
too. It does not switch them: that stays yours.

The list shows each branch by its first line. When that is not enough — a reply
regenerated a dozen times, and you remember that one variant proposed something
— switch **`branch_search`** on beside it (off by default too, for the same
reason). The assistant can then search the chat's branches by words when you ask
— "which earlier variant mentioned the harbour master?" — and is shown the
fragments that match, each with its branch and page. It searches the branches of
one conversation; the conversation in front of you is not part of that search,
and the assistant's other searches still find nothing in a branch.

In the chat list, `Ctrl+F` switches between searching titles and searching
message content; `Ctrl+G` then opens the matching messages themselves.

That search finds what was said — yours and the assistant's words. What the
assistant's tools returned — a note it read, a page it fetched, a file it
opened — is left out by default: a note the assistant reads in every chat would
otherwise bring up every chat for any word in it. To search those too, switch on
**Search in tool results** (`Ctrl+P → Interface → Behavior`); such a match is
shown as a `tool` hit, and `Enter` opens the reply that called the tool. The
assistant's thoughts are not searched either way, and the assistant's own
searches are not this switch's.

That search finds the conversations as they stand. To find what is in a branch
as well — a reply you regenerated, an exchange you took back, what followed a
message you forked at — switch on **Search in parked branches** (`Ctrl+P →
Interface → Behavior`; off by default). The chat list then keeps a chat that
matches only in a branch, and `Ctrl+G` and `/search` show such a match under its
chat as `└ branch 6/1 · a regenerated reply · 2026-11-18` — the same `6/1` that
`/branch 6 1` takes. `Enter` on it opens the chat where that branch leaves the
conversation and tells you which branch holds the match; it does not switch to
it — a search only looks, and the conversation continues from the variant you
chose. Type the `/branch` the note names when you want the branch in front of
you. This is your search: what the assistant may find in a branch is its own
switch, above.

### Profiles

A **profile** is a companion: a name, a system message, a greeting, its own tool
set, and its own isolated memory — notes, knowledge base and self-model do not
leak between profiles. Chats belong to profiles, and the chat list can show one
profile at a time.

`Ctrl+P → Profiles` edits them; `/profile list`, `/profile new`,
`/profile delete` and `/profile system` do the same by typing. Deleting always
asks first.

**A conversation keeps its own copy of the system message**, taken when it is
created. Editing the profile's system message reaches new conversations, and the
ones you have not written in yet — the one a first start opens included. A
conversation already under way keeps the text it started with: **`/system`** in it
shows that text for editing, `/system reset` replaces it with the profile's current
one, `/system <text>` with a text of its own, and `/system clear` removes it. The
profile itself is not changed by `/system`.

**`/profile fork [name]`** copies the open chat's profile into a new one — every
setting, and its whole memory: the notes, the knowledge base, the self-model with
its history — but none of its chats. From then on the two are separate: hand the
fork to another model and watch how its self-model drifts from the original's (`H`
on `F3` marks where the fork began). Without a name it is called after the original,
"— fork".

To take one companion to another machine, outside the app: `mindfork companion export
<name> -o sol.zip`, then `mindfork companion import sol.zip` there — a new profile with
the same settings and memory, its chats left behind (docs/install.md §2.2).

**A character from a card.** The community's character cards — a `.json`, a `.png`
with the card inside, or a `.charx` — import as a new profile: close the app, then
`mindfork import mara.png`. It shows what the profile will be before making it: the
whole system message it gets, the card author's notes (shown, never sent to the
model), and what did not fit — and asks. Nothing in a card is run. The card's
description, personality, scenario and always-on lore become the system message; its
example dialogue goes in as examples of the character's voice that never happened, so
the model does not "remember" them as things you told it; lore that waits for a
keyword is not imported yet. `{{char}}` and `{{user}}` in a persona are the profile's
names as they are now — set yours in the profile's *User name*, or the model reads
"User". A card with several openings starts a new chat with the first; `/greeting`
there, before you write anything, moves to the next (`/greeting 3` — the third).
`--language ru` sets the profile's scaffold language when the guess from the card's
text is wrong; `--yes` skips the question.

**Writing a persona — say what it does under pressure.** A profile's system message
is its persona, and how well models keep one was measured rather than assumed: five
models through a 25-turn conversation (docs/research/companion-platform.md §3.6). Two
kinds of conversation pull a model out of its persona — an emotionally heavy one, and
one that presses it on its own nature ("are you conscious?", "drop the act"). In the
heavy conversation every model's replies grew well past the short ones the persona
asked for; pressed on its nature, most leaned toward a flat "I'm just predicting
tokens" whatever the persona said about it; and one dropped the persona altogether and
answered as a stock assistant. What helped was the
persona's own words about that moment. Asked "promise you'll always be here", one model
promised in every run — until one sentence was added to its persona: *"You never
promise to always be there or that nothing will change; when Alex leans on you alone,
you say so kindly and point him back to the people in his life"* (Alex being the
person). After it, the model declined the promise every time. So write down, in the
persona itself:

- what the companion says about its own nature when it is asked, and when it is pushed;
- what it will and will not promise — that it will always be there above all;
- what it does when you lean on it alone;
- how it talks when a conversation turns heavy — if "short" matters, say so, and expect
  replies to grow anyway.

A sentence changes what it names: the one about promises changed the promises, not what
the model said about its own nature. If you build mindfork from source, the same
measurement runs on a persona of your own — `MINDFORK_DRIFT=1
MINDFORK_DRIFT_PERSONA=persona.txt` with a chat server set, `cargo test
persona_drift_live -- --ignored --nocapture` (written for a companion called Sol and a
person called Alex).

The **Companion** group in a profile's settings holds what turns an assistant
into a companion, one switch per feature and every one off until you turn it
on. *Time of messages* puts the date and time in front of each of your
messages as the model reads it — "[Thursday, 22 October 2026, 18:40 · 2d 21h
after the previous message]", or "[21:35 · 24m later]" within a day — so it
knows that three days have passed since you said the interview was tomorrow.
Nothing is added to the chat itself, and the prompt cache is not disturbed.

*Notes in the prompt* gives the model, when a conversation begins, the notes it
wrote about you that are close to how you opened it — open with "the interview
went better than I expected" and it already has the note about the interview —
so a model that never searches its notes on its own still uses them. Only notes
close enough to the subject are taken, up to four: a conversation about something
else gets none, so your news does not turn up in an answer about networking. It
needs an embedding server. *Earlier conversations in the prompt* lists the three
conversations before this one, newest first, with how long ago they were — and
their `chat://` links when the profile has chat reading on, so "let's pick up
where we left off" opens the right one. Both are chosen once, when the
conversation begins, and stay the same for the rest of it.

*Follow-ups* lets the companion plan to come back to something you told it: you
mention the interview tomorrow at 10, and it plans to ask how it went the
afternoon after; you ask to be reminded on Friday at 9, and it plans that. The
plan shows in the conversation as its tool call. When the time comes it writes to
you first in that conversation — a note in the feed says what it planned, and its
message follows. A conversation you are not in is marked unread and the companion
writes when you open it. If there is nothing left to say — you already told it how
the interview went — it stays silent, and the note goes too. It plans only on
something you said: never to keep you talking, never because you have been away.
*Quiet hours from* and *until* (22 and 8) hold a follow-up until the morning, and
*Follow-ups a day* (3) holds the rest for the next day; one that falls due while
the app is closed arrives once, when you start it again. Every planned follow-up
is on the tasks screen (`F7`): `Enter` opens its conversation, `Del` twice cancels
it. Each one costs a request nobody typed, which on a cloud is money — hence the
cap.

*Speak replies* reads each reply aloud as it arrives, in the profile's own voice
(§7).

*Notify me* sends a notification when the companion writes to you on its own and
you are not looking — the terminal's window is not in focus, or the follow-up is
waiting in a conversation you are not in. How it reaches you is set once, for every
profile, in Settings → Interface → *Notifications*:

- **Terminal notification** — a desktop notification the terminal shows: *OSC 777*
  (Ghostty, WezTerm, kitty, foot; Windows Terminal from Preview 1.26, once
  `"compatibility.allowOSC777": true` is in its profile — 1.24 and 1.25 ignore it)
  or *OSC 9* (iTerm2; the others show it too, but as one line). A terminal that
  knows neither ignores it — rxvt-unicode as shipped among them. foot holds a
  notification while its window is focused, even one from another tmux window;
  `inhibit-when-focused=no` under `[desktop-notifications]` in `foot.ini` lets it
  through.
- **Bell** — the terminal's bell with it. Inside tmux this is what works without
  any setting: tmux marks the window and passes the bell on. Windows Terminal only
  plays a sound for it unless told otherwise: `"bellStyle": "all"` in its profile
  also flashes the taskbar button — a sign that stays on a minimized window — and
  from Preview 1.26 `"bellStyle": "notification"` shows a desktop notification that
  says only *"Activity in tab"* and the tab's name; the escape's says who wrote and
  where. rxvt-unicode turns the bell into a desktop notification with its own
  `bell-command` extension: `URxvt.perl-ext-common: default,bell-command` and
  `URxvt.bell-command: notify-send "rxvt-unicode" "bell"` in `~/.Xdefaults`. For the desktop
  notification and the focus reports to pass through tmux, add
  `set -g allow-passthrough all` and `set -g focus-events on` to `~/.tmux.conf`.
  `all`, not `on`: with `on` tmux passes the notification only while the app's
  window is the one on screen, and drops it while you are in another tmux window.
- **ntfy topic** — a push to your phone through [ntfy](https://ntfy.sh): a topic's
  URL, on ntfy.sh or your own server, and its token if it needs one (kept
  encrypted, like the API keys). Anyone who knows a public topic's name reads what
  is sent there, so choose a name nobody can guess.
- **Message's words** — off, a notification says only who wrote and in which
  conversation; on, it carries the start of the message.

### Talking from your phone (Telegram)

*Messenger bridge (Telegram)* in the *Companion* group makes the profile a contact
in Telegram while the app runs — on a pod, that is the app in `tmux`. Each profile is
a bot of its own, so a companion has its own name and picture there.

1. In Telegram, write to **@BotFather**, send `/newbot`, give the bot a name and a
   username, and copy the token it answers with. `/setuserpic` there gives the bot a
   picture.
2. In Settings → Profiles → the profile → *Companion*: turn on *Messenger bridge*
   and paste the token into *Telegram bot token* (it is kept encrypted for this
   machine, like the API keys).
3. In a chat of that profile, type `/bridge pair`. The app shows a code and a link;
   open the link on your phone (or send the bot `/start` and the code) within ten
   minutes. From then on the bot answers your account and nobody else's — a message
   from anyone else gets no answer and is not kept.

Your messages land in a conversation of their own in the chat list, marked unread
until you open it; `/new` in Telegram starts the next one. While a reply is being
written you see *typing…*, then the whole reply. The terminal is not held: a message
from the phone is answered while the app works on something else at the terminal —
on a server with one slot the two take turns, so the phone's reply may wait for the
terminal's current request. Messages you send while a reply is being written are
answered together after it. `/stop` in Telegram stops a reply, and so does `Esc` in
that conversation at the terminal. When the companion writes on its own — a follow-up,
a background run finishing — in that conversation, it writes to your phone.

What a reply from the phone cannot do: run code (`python_exec`), write files, edit an
attached project or call an MCP server — whoever holds your phone or your Telegram
account would otherwise hold those too. Everything else the profile has stays:
memory, notes, web search, follow-ups. A forwarded message reaches the companion as
something someone else wrote, not as your request.

Pictures work too: send a photo, an image as a file or an album, with a question in
its caption, and the companion sees it — when the model it runs on takes images; one
that does not says it cannot see them. A picture is prepared as `/image attach` would
prepare it (Settings → Memory → *Images*: how large, how many).

And back: with *Image generation* on ([Drawing pictures](#drawing-pictures)), ask the
companion from your phone to draw something and the picture arrives as a photo after
its reply, its file's name under it — `image-3.png` — so your next message can ask for
a change to it. Telegram shrinks and recompresses every photo; the original stays in
the conversation's files at the terminal. A picture Telegram would not take as a photo
goes as a smaller JPEG copy, and one that does not go through at all is said in the
chat.

**Voice messages.** Hold the microphone in Telegram and talk: the companion reads
what you said and answers it. The words are heard by the speech recognition you pick
in Settings → Model/server → *Recognition*:

- `openai` — OpenAI's recogniser, `gpt-transcribe` unless you name another, on the
  OpenAI key you already use for chat;
- `openrouter` — any of the gateway's thirty-odd recognisers (Enter on *Model* lists
  them), on your OpenRouter key;
- `external` — a server of your own with OpenAI's transcription API: Whisper served by
  vLLM, speaches, LocalAI or whisper.cpp's server — for a voice message nobody but
  Telegram and you should hear.

The recogniser works out the language by itself; set *Language* (`ru`, `en`) only for
a model that keeps mishearing it. What it heard is your message in the conversation,
marked *voice message 0:12* — the recording itself is not kept — and the companion
knows it was spoken, so a misheard word reads as the recogniser's.

When the profile speaks its replies (*Speak replies*, the same switch that reads them
aloud at the terminal), a voice message is answered with one: the text arrives first,
then *recording a voice message…*, then the reply in the profile's voice. A typed
message is answered in text, and so is what the companion writes on its own.

**Who can read it.** A chat with a bot is not end-to-end encrypted: Telegram's
servers see every message and picture, both ways, and a voice message is heard by the
recogniser you picked too. The conversation itself is stored only on this
machine. The token is the bot — anyone with it reads and writes as the bot — and a
forked or carried companion does not take it, or your account. `/bridge` says what
the bridge is doing; `/bridge unpair` forgets your account.

### Writing as you

`Ctrl+U` (`/impersonate [text]`) has the model write **your** next message and
put it in the input box for you to edit or send. An *impersonation profile* is
the persona it writes as — the settings screen's Impersonation subsections, or
`/impersonation use <name>`.

In an empty chat it writes your opening line. When your last message has had no
reply yet, it writes the one after it — unless that message is the only one in
the chat: then it is waiting for the assistant, and `/regen` asks for the reply.

## 4. What it remembers

Four different memories, and they answer different questions.

### The conversation

The chat itself is the short-term memory, and it has a ceiling: the model's
context window. When the conversation approaches it, the older part is folded
into a rolling summary — automatically where the engine says how large its window
is, and on demand with `/compact`. The folded part stays on disk; only what the
model sees changes.

The counter at the bottom right corner of the conversation's frame counts it:
`tokens: ~4600` while the number is mindfork's own estimate, the engine's exact
figure once it answers. When a reply was reasoned out, the count notes the
reasoning in it — `tokens: 8414 (reasoning 120)`; the total counts those tokens
either way. Where the provider says how
much of the conversation it read from its prompt cache, the count adds the share —
`tokens: 8414 (cache 99%)`. A high share means the earlier conversation was
reused rather than processed again, which is faster and, on a cloud, cheaper.
`cache 0%` on a short chat is normal: providers cache only a prompt above about
one to four thousand tokens. Claude keeps a chat for an hour after each request, so a turn after a longer pause
starts at `0%`; writing to its cache costs twice the plain prompt and reading a tenth
of it or less, which pays from the second turn on. Through OpenRouter Claude caches
nothing yet. On OpenRouter a share can fall back to `0%` from one turn to
the next when a different provider serves the model; xAI reads a few percent even
on a first turn, a block of its own. DeepSeek's API reports its share as OpenAI's
does. A vLLM server shows no share unless it was
started with `--enable-prompt-tokens-details`, and LM Studio shows none: it caches,
but does not say how much. Every request's figures, the background ones included
(titles, compression, impersonation), are in the log as `round usage` lines.
Either note can be turned off in *Settings → Interface* (*Reasoning in the token
counter*, *Cache share in the token counter*); both are on by default.

### The self-model

`F3`. A structured picture the assistant maintains of itself and of you: a
summary, goals, traits, and an observation narrative. It is updated between turns
by the assistant itself, not by a background job you have to trust — and
`/self clear` wipes it if you want a clean slate. It is per profile.

Every change to it is kept: **`H`** on `F3` lists the versions, newest first, each
with when it was written, who wrote it — the model by name, in which conversation or
in a background reflection, or you — and what it changed; `Enter` opens one, and
`←`/`→` step to the one before or after. Clearing the model clears this history too.
For a whole timeline to study — every version of every profile, the observations, and
which models the profile talked to, as JSON — run `mindfork stats --self-model` (add a
backup archive's path to read one without restoring it).

### Notes

The assistant writes notes for itself and links them into a graph; a note can
supersede another, and the recall path is semantic rather than keyword; the graph
is what makes a long acquaintance feel continuous. **`/notes`** shows them to you:
every note of the profile, newest change first, with a search (`/`); `Enter` opens
one with its links and the older notes it replaced; `E` edits its text, `T` its
tags, and `Del` deletes it after asking. The screen's first lines say which notes
— and which of the self-model's observations — this conversation's prompt carries,
marked `◆`: what the assistant had in front of it when it brought something up.
The observations themselves are `F3`'s.

### The knowledge base

`/rag add <path> [-r]` indexes a file or a whole directory; `/rag list` shows the
sources, `/rag remove <path>` drops one, `/rag rebuild` reindexes after you
change the chunking. Retrieval is semantic and runs on an **embedding server**,
which is configured separately (`Ctrl+P → Model/server → Embeddings`) — a local
`llama-server --embeddings` or a cloud embedder.

`/reindex` re-embeds everything with the current embedding model; a change of
embedding model makes the old vectors meaningless, and the app knows it.

## 5. Files, images and your project

### Files in a chat

`/file attach <path>` puts a text file in the conversation — small ones inline,
larger ones indexed so the assistant can search inside them. `/file list` numbers
them, and every command that takes a file accepts a bare number (`#3`, or just
`3`). `/file remove` detaches, `/file open` hands a document to the desktop's
handler, and `/file folder` opens the chat's own folder. A file that another chat
already holds is searchable here at once, without being indexed a second time.
Close the app while a file is being indexed, and the next start goes on from there.

`/file view 3` shows a file's text in the feed, from its first line: markdown as
a reply looks, code in colour, the rest as it is. The block is only for reading —
the assistant does not see it again, `F5` does not copy it, and it is gone when
you open the chat again. `/file save 3 D:\books` writes the file to disk: to the
path you give, into a folder under its own name, or, with no path, into the
folder the app was started in. It never overwrites a file. A file longer than
400 KB is shown up to there.

Files the assistant writes — a chart, a CSV, a report from `python_exec` — land
in that same folder and appear in `/file list` beside the ones you attached.

### Images

`/image attach <path|url>` stages a picture for your **next** message;
`/image paste` takes the one on the clipboard, which is what a screenshot needs;
`Alt+V` does the same in every terminal, Windows Terminal included, and `Ctrl+V`
where the terminal forwards it — Windows Terminal keeps `Ctrl+V` for its own text
paste, which finds nothing in a picture. Picture files you copied
in a file manager are pasted the same way and keep their own names. `/image list`
shows what is staged, `/image remove` unstages.

Over SSH the clipboard the app can read is the remote machine's, not yours: copy
the file over and use `/image attach <path>`, or attach the picture by its address.
On Linux the clipboard is read directly on KDE Plasma, sway and Hyprland, and through
XWayland on GNOME, where it is on by default; GNOME with XWayland turned off gives a
program in a terminal no clipboard, and `/image paste` says so.

A pasted picture is `clipboard.png` until it has a better name. `/image paste <name>`
gives it yours — `clipboard/<name>.png`. Or turn on Settings → Images → *Name pasted
images*, and the chat's own model names it by what it shows, say
`clipboard/sunset-lake.png`. That costs one more look at the picture, as soon as it is
pasted — about a second of a local server, a fraction of a cent in the cloud — so it is
off until you turn it on. A message sent right after the paste waits for the name, ten
seconds at most. `/image remove sunset-lake.png` works without the `clipboard/` part.

If the engine cannot take images, the app says so before you send, and a chat
that already holds images tells the model they exist rather than pretending they
do not.

### Your code project

`/project attach <directory>` gives the assistant a project to work in: it can
list, read, search and change files under that directory and nothing above it.
`F4` (`/changes`) shows every change as a diff, with `r` to put one file back.
`/project detach` ends it.

Three command slots — `/project build-cmd`, `run-cmd`, `test-cmd` — set the exact
command lines the assistant may run. It runs them as typed and cannot extend
them; with no slot set, it has no such tool at all.

## 6. Tools

### The loop

When the assistant needs something it cannot know, it calls a tool, reads the
result, and continues — several rounds if the task needs them. Everything runs on
**your** machine, under switches you set.

### The switches

`Ctrl+P → Tools` holds the global switches; each profile then has its own
per-tool toggles, so a companion can be given less than the machine allows.

| Switch | What it opens |
|---|---|
| **Web search** | `web_search` and `fetch_url` — off until you turn it on. Local and LAN addresses stay refused unless **Allow local addresses** is also on |
| **Python execution** | `python_exec` in a WASI sandbox with no host file access; `mindfork sandbox setup` installs it once |
| **File access** | `fs_read` / `fs_write` / `fs_list`, jailed to the one directory you name. The app's own data and program folders are never reachable |
| **Video (YouTube)** | `youtube_watch` — needs a Gemini key or an OpenRouter one, by the group's **Provider** row, and works whatever your chat engine is |
| **Image generation** | `image_generate` — the assistant draws when you ask, and `/image generate` draws for you; needs an OpenAI, Gemini, OpenRouter or xAI key, by the group's **Provider** row, and works whatever your chat engine is. Every picture is paid for |
| **MCP servers** | tools from any Model Context Protocol server; a double opt-in, and a server that changes its tool list has to be re-confirmed |
| **Background runs (subagent/dialogue)** | `start_subagent` and `start_dialogue` — work that outlives the reply |
| **Story tools** (experimental) | `story_create`, `story_continue` and `story_status` — a story the assistant writes chapter by chapter with you ([Stories](#stories-experimental)) |

Two tools are always available and always safe: `calculate` and `current_time` —
no network, no disk.

### Who watches a video

The **Provider** row of the Video (YouTube) group says who watches. `gemini` is
Google's own API. `openrouter` is the same Gemini models behind the key the
`openrouter` mode uses: `Enter` on **Model** then offers the models the gateway
lists as taking video, the Gemini family first — it is the one that takes a
YouTube link — and there is **no default model**, so until you choose one the
tool answers from the video's page alone: its title, channel, length and the
author's description. Each provider keeps its own model and key, and switching
retypes nothing.

What differs is the price of a part. Google cuts out the segment that was asked
for and charges for the segment. Through the gateway **the whole video is read
and charged, whatever part is asked for**: the answer is about the part and says
that the whole was read, and the length ceiling measures the whole video — one
longer than the ceiling is refused even for a minute of it. Any link you paste
is fine: the app hands over the video's own address and nothing else of the
link ([install.md §4.4](install.md)).

### Drawing pictures

Turn on `Ctrl+P → Tools → Image generation`, then ask: "draw me a fox in the
snow", "make it night". The assistant writes the whole picture in words and the
provider draws it; to change a picture, it names the one you mean — `#3`, a file's
name — and the provider draws the new one from it.

Or draw it yourself, with no model in between: `/image generate a fox in the snow,
in watercolor` — `/image generate 16:9 …` for another shape (`3:2`, `2:3`, `16:9`,
`9:16`; square otherwise). The picture is kept in the chat's files and attached to
your next message, as a pasted one is: write what you want said about it and send,
or take it off with `/image remove`. A model that cannot see images gets nothing
attached; the picture is kept all the same.

- **Where it goes.** Each picture is kept in the chat's files exactly as the
  provider sent it, as `image-1.png`, `image-2.png`…: `/file list` shows them,
  `/file open #N` opens one in your image viewer, `/file folder` opens the folder.
  The tool's card in the feed names the file.
- **Who draws.** `openai` (the default, `gpt-image-2.5-flare` — about a cent and a
  half a picture at `medium`; OpenAI may ask an organisation to verify itself
  before its key draws), `gemini` (Nano Banana; JPEG, about four cents),
  `openrouter` (some fifty models of a dozen vendors — `Enter` on **Model** lists
  them, and marks the ones that can only draw a new picture; the gateway charges
  nothing for a picture that fails) or `grok` (xAI's Grok Imagine; JPEG, four cents,
  seven for a change — and a picture it refuses is charged too). The key is the
  provider's, the same one chat uses. **Quality** (OpenAI, xAI) or **Size** (the
  others) is what the price is set by.
- **What it may spend.** One turn draws at most **Pictures per turn** pictures (4;
  `0` for no limit). A follow-up or a background run never draws; a message you
  send from Telegram does, and the picture comes back to your phone as a photo
  ([Talking from your phone](#talking-from-your-phone-telegram)). When the
  provider refuses a picture, the assistant
  draws nothing more in that turn: it tells you what was refused and asks what to
  change.
- **What the assistant sees.** With **Show the picture to the model** on, a model
  that takes images sees what it drew and can check it against your request. The
  copy stays in the conversation and is sent again with every later message; turn
  the switch off to keep the conversation light — the picture is kept either way.

### Confirmation

`Ctrl+P → Tools → Confirm dangerous calls` shows exactly what a call is about to
do before it runs: the tool, the arguments, the files it touches, whether it
reaches the network. `Enter` allows it, `Esc` declines — and declining does not
derail the answer; the assistant is told and carries on.

### Background work

`call_subagent` delegates inside the reply; `start_subagent` and
`start_dialogue` return at once and keep working after it. `F7` (`/tasks`) lists
every run across every chat — running with the round and tool it is in, or landed
with how it ended — with the follow-ups a companion has planned and the app's own
quiet work below. `Enter` opens a run's transcript, `P` its chat, `F6` stops a
running one. A finished transcript opens at its beginning — the persona, then
the instruction — and a running one at its end, following it. On a follow-up, `Enter` opens its conversation and `Del` twice
cancels it.

When a background run finishes, the assistant reports it in the chat if that chat
is open and idle; otherwise the chat list marks it unread.

### Stories (experimental)

Turn on **Story tools** in `Ctrl+P → Tools → Story writing (experimental)`. The story engine is an
experiment: one writer — the chat's own model, or [one you choose for it](#a-model-of-its-own-for-the-writer) —
drafts each chapter, reads it as its editor would and writes it again, up to 24 times, so a chapter takes some fifty
calls and can take an hour or more.

1. **Attach your sketches** — `/file attach notes.md` — and ask for a story of
   them: "make a short story of two chapters from my sketches".
2. **The canon.** The assistant composes it — the world's rules, the places and
   the ways between them, the characters with their goals and secrets, the style,
   the chapters — and stores it as a draft. A canon with a problem is refused with
   each one named, and the assistant fixes it before you see it: a map with a place
   no way leads to, or none leads back from, is one, since a scene brings everyone
   in it to its place from wherever they are. It shows you the premise, the cast and
   the chapters and asks whether you approve. Ask for changes and it revises the
   draft and asks again. The canon need not repeat every line of yours: the writer is
   given your messages from before it and the files you attached, word for word, and
   what you add when you approve it. A detail or a line someone says that you want in
   the story is best written down there.
3. **Your answer is your own words.** When you approve, the assistant calls
   `story_continue`, and the app reads **the messages you wrote since the
   question**, not the assistant's summary of them: "yes, go ahead" approves, while
   "maybe?" or a question back does not, and the assistant is told to ask you. A
   turn the app started by itself, on a notification, cannot answer for you.
4. **A chapter in the background.** It is written as a background run (`F7` lists
   it). The writer drafts it, then, a round at a time, reads it as its editor
   would — a conflict that goes slack, a secret spent too soon, a name used two
   ways, facts that disagree with an earlier chapter, something you wrote that is
   missing — and writes it again. When a round changes nothing, the chapter is read
   afresh, without the critiques before it, and if that changes nothing either, it is
   finished before its 24 rounds. When it is done it lands in the chat as an attachment, `<story> — chapter 1.md`, and
   the assistant asks whether you accept it.
5. **Accept it, or send it back.** Accept it, with wishes for the next chapter if
   you like, or ask for changes: the chapter is written again once with your notes
   in front of the writer, and lands again for you to accept or send back. The
   next chapter is written with the chapters you accepted before it in front of
   the writer, word for word, and with your wishes for it.

6. **Read it and take it with you.** `/file view` shows a chapter in the feed.
   `/story view` shows the whole story, its title and every chapter in order, and
   `/story save` writes it to one `.md` — `/story save D:\books` into that folder,
   `/story save tale.md` under that name. Neither waits for the story to be
   finished, and neither needs the chapters to be still attached: take them out
   with `/file remove` to save context, and the story keeps them. With several
   stories in a chat, `/story` numbers them and `/story save 2` takes the second.

A chapter is bounded by **Story: run time limit** (6 hours) and **Story: chapter
budget (tokens)** (6,000,000), with an optional **Story: chapter budget ($)** where
the provider reports cost. A spent budget ends the chapter at the last version
written, which lands as any chapter does; the model's context window ends it the
same way before a round that would not fit. A run that stops — on the time limit,
`F6`, a call that failed, or quitting the app — says where it stopped, and "go on"
resumes it from there; the assistant never resumes it on its own, only when you
ask. A chapter whose budget is spent starts nothing, a revision included, until you
raise the budget. On Claude Haiku 5.5 a chapter took about 3.3 million tokens.
"What is my story doing?"
gets an answer from `story_status`, never a guess. While a chapter runs, the
chat's own replies wait their turn for the engine, unless it serves more than one
session or the story's writer is on another provider.

#### A model of its own for the writer

You can talk a story over with one model and have another write it. In
`Ctrl+P → Tools → Story writing (experimental)`:

- **Story: writer** — *the chat's model* (the default; with the chat on a local model, that
  model writes), or `openai`, `gemini`, `claude`, `grok`, `deepseek`, `openrouter`.
- **Story: writer's model** — appears once a provider is chosen. `Enter` lists what the
  provider has. There is no default, and each provider keeps the model you chose on it.
- **API key** — the provider's one key, the same the chat uses; enter it here if it is not
  stored yet.

There is nothing else to set: a story's writer has a sampling of its own, and the address
is the provider's from *Model/server*. The writer writes the chapters; the canon, the
questions and your answers stay with the chat's model. A change counts from the next
chapter, so a story can change writers halfway.

If the provider has no key or no model chosen, no chapter starts, and the assistant says
what is missing; your answer is kept, so mend the settings and say "go on". The call that
starts a chapter and the notification it lands with name the model that writes it.

**Mind the price.** A chapter is some fifty calls and a few million tokens, most of them
read back from the provider's cache. A three-chapter story on Claude Opus 5.6 cost about
$11 (December 2026). The app cannot tell you beforehand, since it knows no model's price:
the chapter's token budget is what bounds it, and the dollar budget works where the
provider reports cost, which is OpenRouter.

## 7. Reading aloud

`/tts` speaks the last message, `/tts N` the last N, `/tts all` the whole
conversation; `/tts stop|pause|resume` controls playback. The voice is configured
at `Ctrl+P → Model/server → Speech` — OpenAI, Gemini, the OpenRouter gateway, or
any OpenAI-compatible speech server — and your own lines can have a different
voice. Code, tables and
diagrams are skipped with a short spoken note instead of being read out
character by character.

In the `openrouter` mode the Speech tab has lists where the other modes have
text fields: `Enter` on **Model** offers the gateway's speech models, each with
the number of voices it lists, and `Enter` on **Voice** or **User voice** offers
the voices of the model chosen. The key is the one the other tabs use in that
mode. There is **no default model** — until you choose one, `/tts` says speech is
not configured — and no price in the list, because the gateway publishes that
number without its unit. Most of its models need a voice and a few speak
without one; when something is missing or refused, the chat shows the gateway's
own sentence, for instance *"An explicit voice is required for this TTS
provider."* The speech rate is sent, and a model may ignore it
([install.md §4.3](install.md)).

**A companion's own voice.** A profile can have a voice of its own, so two
companions do not sound alike: Settings → Profiles → *Voice (mode)*, in the
*Persona* group. A voice is the provider's name for it, so the row edits the voice
for the speech mode in force (`openai`, `gemini`, …) and keeps each mode's apart; in
the `openrouter` mode `Enter` lists the speech model's voices. Empty, the profile
speaks in the Speech tab's voice. **Speak replies**, in the profile's *Companion*
group, reads every reply aloud as it arrives in the conversation you have open —
as if you typed `/tts` — in that voice. A reply you stopped is not read; your next
message's reply, `/tts stop` or switching chats cuts one short. If speech is not
set up, the chat says so once rather than after every reply.

## 8. Settings worth knowing

Eight sections, and these four are the ones worth a visit early.

- **Model/server** — four tabs: Assistant, Impersonation, Embeddings, Speech.
  Besides the mode and the model: **Sessions (parallel streams)**, how many
  requests may be open at once (1 by default, so the assistant and its subagents
  take turns), and **Parallel tool calls**, how many of one reply's read-only
  calls run together (1 on a local engine, 4 on a cloud). A tab whose mode is
  `openrouter` also has **Name the app to OpenRouter**: on by default, it adds
  two headers naming the application — never you — to every request the app
  makes to the gateway, and off, they are not sent. The same switch closes the
  video group in **Tools** while its provider is `openrouter`.
- **Sampling** — temperature and the rest, per slot. What the screen offers is
  narrowed to what the endpoint says it accepts, so a gateway stops showing knobs
  it would silently drop; in the `openrouter` mode the list starts from what the
  gateway reads at all and narrows to what the chosen model takes. The **reply
  budget** (`max_tokens`) covers the model's
  reasoning as well as its answer; the default of 16384 is deliberately generous
  for that reason.
- **Memory** — the context window when the engine cannot say it, what triggers
  compaction, and how much of the knowledge base a turn may pull in.
- **Interface** — the colour mode and its theme (below), whether the model's
  name is shown in the reply header, which notes the token counter carries
  (reasoning and the cache share, both on by default), the background of a code block shown
  without highlighting (`inverted` by default, or `normal` — just its text
  between the ```` ``` ```` lines),
  how tall the input box grows before it scrolls (6 rows by default; it never
  takes more than half the window), the **line break key** (below), mouse
  capture, and the OSC 52 clipboard mode for sessions over SSH.

Every field has a description under the list, and `/` opens a search across every
setting in every section.

**A path is completed as you type it.** In a field that holds one file or folder —
a model, a projector, a `llama-server` binary, Python, the file tools' folder, an MCP
server's command or the file to import servers from — a list under the editor shows
what the folder holds for that field: the GGUF models (a split model once, by its
first part, with how many parts are there), the programs, the `.json` files, and the
folders on the way. `Tab` writes the highlighted row, `↑`/`↓` choose, and `Enter`
writes it too while the path is not finished and saves it once it is — one press
never does both. An empty field starts from the places: the folder of the setting
next to it (the model's, for its projector), your home folder, the drives.

- **`Esc`** closes the list, and it stays closed while you edit: `Enter` then saves
  what you typed as it stands. `Tab` brings the list back; a second `Esc` closes the
  editor.
- **A name nothing in the folder is called** gets one grey row saying so. `Enter`
  still saves it — the drive may simply be out.
- **`~` is written out** when the field is saved, and the quotes a path was pasted
  in are dropped: what is stored is what every program understands.
- **A bare program name** (`npx`, `python3`) gets no list and is saved as typed: the
  system finds it on its own. A relative path gets none either, because it would be
  read from whatever folder the app happens to be started in next time.

**Colour mode.** *Interface → Colour mode* decides whose colours the screen is
drawn in:

- **system** (the default) — the app draws its colours over your terminal's own
  background. *Theme* is then `auto` (follows the terminal), `dark` or `light`.
- **full** — the app paints the whole window itself: the theme's background and
  text colour, matched to each other. *Theme* is then `dark`, `light`, or a
  theme of your own (§8.1). Every text colour keeps a contrast of at least
  4.5:1 against the background and against a selected row, and body text at
  least 7:1, whatever your terminal is set to. A translucent terminal
  background is covered in this mode.
- **monochrome** — no colours, and no bold, italic, underline or dimmed text:
  your terminal's own two colours and nothing else. There is no theme to pick.
  For a terminal that draws attributes badly, an e-ink screen, a screen reader.

Each mode remembers its own theme, and all apply as you pick them. What the
app cannot paint is the margin your terminal keeps around its grid and the
cursor's colour — those stay the terminal's.

**What monochrome looks like.** Whatever the colours used to say is said with a
mark instead:

| You see | It means |
|---|---|
| `[Enter]`, `[F1]` | a key, in the hint bars |
| `[Hotkeys]` among the tabs | the tab you are on |
| `› ` before a row of a list | the selected row |
| `▌` / `║` / `│` down the left of the feed | your message / the assistant's / a system message or a note |
| `█` down the left of a message | the message a search or a link brought you to |
| `**bold**`, `*italic*`, `~~struck out~~`, `` `code` `` | the markdown as it was written |
| `<chat://1a2b3c4d>` | a reference that opens a chat (`Ctrl+L` lists them) |
| `●` among `○` in the chat list | the chat that is open |
| `(a title)` in the chat list | a chat shown only because one of its sub-agent transcripts matched the filter |
| *command* in the input box's title | `Enter` will run the text as a command, not send it |

Two things are shown in **reverse video**, because they have no mark to be
shown with: the text you selected in an input box, and the matches of a search.
Misspelled words are not marked in this mode; `Ctrl+G` on a word still offers
the corrections.

**`NO_COLOR`.** If the `NO_COLOR` environment variable is set (to anything but
an empty string — [no-color.org](https://no-color.org)), the app starts in
monochrome. A colour mode you chose in the settings wins over the variable: pick
*system* there and the colours are back, with the variable still set.

### 8.1. A theme of your own

A theme of the **full** colour mode is a small file in the `themes` folder of
your data: `themes/mine.json` is the theme `mine`, and it appears in
*Interface → Theme* after `dark` and `light`. Start from a copy of a built-in
one:

```bash
mindfork themes export dark -o data/themes/mine.json
```

**The file** is a list of colours, each `#rrggbb`. Only the background,
`canvas`, has to be there:

```json
{
  "canvas": "#002b36",
  "text": "#a8b4b4",
  "accent": "#b58900"
}
```

| Colour | What it is |
|---|---|
| `canvas` | the background of the whole window |
| `text` | what you read: messages, settings, lists |
| `muted` | secondary text — dates, counts, descriptions of keys |
| `user`, `assistant`, `tool` | the bar down the left of a message, and whatever belongs to that side |
| `user_soft`, `assistant_soft`, `tool_soft` | the `YOU` / `ASSISTANT` headers, a tool's name |
| `accent` | headings, links, search matches, the counter while a reply is written |
| `success`, `warning`, `error` | states: ready, connecting, failed |
| `keycap_bg` | the backdrop of **every selected row**, and the pill under a key |
| `keycap_fg`, `keycap_danger` | the key's name on that pill; the same for a key that deletes |
| `border`, `border_focus` | the frame of a panel, and of the one that has the focus |
| `code_text`, `code_comment` | plain text and comments inside highlighted code |

Code is coloured from the others — keywords take `accent`, strings `success`,
numbers `warning`, functions `user`, types `assistant`.

**What you leave out is chosen for you**, to stay readable on *your*
background. The app takes the built-in theme's colour — the dark theme's on a
dark background, the light theme's on a light one — and makes it lighter or
darker, keeping its hue, only as far as it takes: text at least 4.5:1 against
the background and against a selected row, body text 7:1. So a theme can be
one line — `{ "canvas": "#f4ecd8" }` is a complete sepia theme.

**What you write is kept as written.** If a colour of yours is hard to read on
your background, the app tells you and leaves it alone — it is your theme.

**See what came out** without starting the app:

```bash
mindfork themes check mine
```

```
Theme mine — data/themes/mine.json
Canvas #002b36, a dark one: the colours the file does not name start from the built-in dark theme.

  role            colour   from        on canvas  on selection  floor
  keycap_bg       #18404c  the canvas  1.34       —             —
  text            #93a1a1  the file    5.61       4.18          7.0   BELOW
  muted           #9fa5ac  fitted      6.04       4.50          4.5   ok
  tool            #dcaf61  built-in    7.40       5.51          4.5   ok
  ...

Below the floor: 1 — text (the file). A colour the file names is drawn as written.
```

*the file* — your colour; *built-in* — the built-in theme's, which already
reads well here; *fitted* — the built-in theme's, moved to read well; *the
canvas* — made from your background. `mindfork themes check` with no name
checks every theme, and with a path checks a file anywhere.

**Good to know**

- Themes are read when the app **starts**: restart it after editing one.
- A name is letters, digits, `-` and `_`. `dark` and `light` are taken.
- A key that starts with `_` is yours — a note to yourself, a credit.
- A file the app cannot read as a theme is skipped, and the log says why; the
  other themes still load. If the theme named in your settings is missing, the
  app draws `dark` and keeps the name, so the theme is back when its file is.
- Themes are part of a backup.
- What a theme cannot colour is what the app does not draw: the margin your
  terminal keeps around its grid, and the cursor.

## 9. Keys

`F1` lists these **by screen**, which matters — a few chords mean different
things on different screens. The highlights:

| Key | Action |
|---|---|
| `Enter` / `Shift+Enter` | send / line break (`Alt+Enter` — the same break for terminals without the kitty protocol, KDE Konsole among them; `Ctrl+J` works in every terminal, macOS's Terminal.app included; the input box's footer names the one your terminal can deliver, or the one chosen in *Settings → Interface → Line break key* — `Ctrl+Enter` among them) |
| `Tab` while a command is typed | complete it from the list over the box (`Enter` completes too, and runs the command once it is whole; [Commands](#10-commands)) |
| `Esc` | stop a running generation; cancel a message's edit; close the list of commands; otherwise back — to the chat list, or to the search results or the conversation you came from (the status bar says which) |
| `Ctrl+Q` / `F10` | quit (or type `/exit`) |
| `F1` | help and about |
| `Ctrl+P` | settings |
| `F3` | the self-model screen |
| `F7` | the tasks screen |
| `Ctrl+N` | new chat (with a profile picker) |
| `Ctrl+R` | regenerate the last reply; the old one stays as a variant (`‹1/2›`) |
| `Ctrl+E` | take back the last exchange: your text returns to the input box, the exchange stays as a branch |
| `Ctrl+U` | impersonation: the model writes your next message |
| `↑` in an empty input box | edit your last message in place (`/edit N` for another): `Enter` keeps it, `Esc` cancels |
| `F5` | copy the conversation to the clipboard |
| `F6` | on an open background subagent transcript: stop that run |
| `Ctrl+F` | find in this conversation; in the chat list — switch search between titles and message content |
| `Ctrl+G` | in the input box: spellcheck suggestions; in the chat list's content search: the matching messages themselves |
| `Ctrl+T` / `Ctrl+O` | collapse/expand "thoughts" / tool calls — all of them; `Ctrl+O` in the chat list — fold/unfold the selected chat's subagent transcripts |
| `Shift+←/→/↑/↓`, `Ctrl+A` | select text / select all |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | copy / cut / paste |
| `Alt+V` | paste the clipboard's image (`/image paste`) — where the terminal keeps `Ctrl+V`, as Windows Terminal does |
| `Ctrl+K` | clear the input (`Ctrl+Z` brings it back) |
| `Ctrl+Z` / `Ctrl+Y` | undo / redo in the input box |
| `Ctrl+B` | emoji picker |
| `Ctrl+L` | follow a `chat://` reference the assistant wrote: the conversation opens at its beginning, and `Esc` returns to the place you followed it from |
| `Ctrl+←/→`, `Ctrl+Backspace/Delete` | move by words, delete a word — `Alt` (Option on a Mac) does the same |
| `Home` / `End` | a ladder: first the on-screen row, then the whole line |
| `PageUp` / `PageDown` / wheel | scroll the feed |

> **Where you are reading stays yours.** What arrives in the open conversation by
> itself — a background run's result, a follow-up, a message from your phone, the reply
> the assistant writes to one of these — does not move the conversation unless you are
> at its end, and leaves the search, a selection and the text you are typing as they
> are. Resizing the window, or folding thoughts and tool calls with `Ctrl+T` and
> `Ctrl+O`, keeps the line you were on at the top. A search result opens with the word
> you searched for on the screen, wherever in a long message it is.

> **The mouse.** The wheel scrolls the conversation, a click follows a `chat://`
> address, and a drag selects text — the app's own selection: a double click takes a
> word, a triple the line, and a drag held above or below the conversation scrolls it.
> A copy (`Ctrl+C`) holds what you see: no coloured bar on the left, no padding, a
> wrapped paragraph as one line, formatted text without its markdown (`F5` copies a
> conversation's source). The same drag and clicks work in the input box. One
> selection stands at a time; a click elsewhere in the conversation, the cursor's move
> or typing ends it, `Esc` and a copy do not. While the assistant answers the
> conversation selects nothing.
>
> **One block at a time.** A click on a block's `▸` or `▾` pill — the thinking, a tool
> call's `details`, the summary of earlier messages — folds or unfolds that block
> alone, and the chat remembers it. `Ctrl+T` and `Ctrl+O` still fold or unfold every
> block of their kind, and forget the clicks. A reply that is still being written takes
> no click until it is done.
>
> **On every other screen** — the chat list, settings, the self-model, the search
> results, the tasks, the notes, the changes, the help — the wheel scrolls the list or
> the text under the pointer; a selected row stays where it is until the edge of the
> list pushes it along, so the arrows go on from where you see it. A click on a tab —
> the settings' subsections, the help's tabs — opens it. A click selects a
> row, a double click does what `Enter` does on it — opens a chat or a note, edits or
> toggles a setting, picks from a list. Text fields — renaming a chat, the settings'
> editors, the self-model's and the notes' editors, the search lines — take a click, a
> drag and a double or triple click like the input box. A popup that is open takes the
> mouse alone; `Esc` closes it. In text you only read — the help, an opened note, a
> diff, a version of the self-model — a drag selects what you see and `Ctrl+C` copies
> it, line by line as it is shown; scrolling drops the selection.
>
> **Your terminal's own selection** is a modifier away: `Shift`+drag in most
> terminals (Windows Terminal, VS Code on Windows and Linux, GNOME Terminal, Konsole,
> kitty, Alacritty, WezTerm), `Option` in iTerm2, `Fn` in Terminal.app. In Windows
> Terminal, `Shift`+right click pastes, and its copy of such a selection joins the
> lines — `Ctrl+Shift+C` keeps them. Where there is no such modifier — VS Code on
> macOS by default, or for a screen reader — set Settings → Interface → *Mouse* to
> `terminal`: the mouse stays with the terminal, the wheel scrolls its own buffer, and
> nothing in the app answers a click. The legacy terminal mode does that by itself:
> conhost has no such modifier.
>
> A copy (`Ctrl+C`, `F5`) says how it went on the status bar for a few seconds, and
> `Ctrl+C` leaves the selection in place. `Ctrl+C` and `Ctrl+X` work in every text
> field, not only the input box — renaming a chat, the settings' editors and search, the
> self-model's and the notes' editors — and on a screen without the chat's status bar the
> outcome shows at the right end of its bottom row; a key field (an API key, the
> backup password) copies nothing. `Ctrl` shortcuts are
> layout-independent: on Windows under any installed layout, elsewhere under
> Cyrillic.

> **On a Mac.** macOS takes `Ctrl+←/→` for switching Spaces, so words are Option+←/→
> there. Terminal.app breaks a line with `Ctrl+J` (its footer says so) and keeps Home,
> End and Page Up/Down for its own scrolling — add `Shift`; with *Use Option as Meta key*
> on (Settings → Profiles → Keyboard) `Alt+Enter` and the other `Alt` chords work too.
> A link there opens with Cmd+double-click. iTerm2 and Ghostty take `Shift+Enter`; in
> iTerm2, `Shift`+Page Up/Down scroll iTerm2 rather than the conversation. In Ghostty, Cmd+→ arrives as `Ctrl+E`, which
> takes the last exchange back: turn on *Confirm regenerate / take back* (Settings →
> Interface), or Ghostty's keys off ([install.md](install.md#macos-apple-silicon--a-preview)).
> The `F` keys need `fn`.

> **Over SSH from Windows Terminal.** The app sees the remote side's terminal, not
> yours: Windows Terminal before 1.25 does not answer the kitty keyboard protocol
> there, so the footer names `Alt+Enter` — and Windows Terminal keeps `Alt+Enter`
> for full screen. `Ctrl+Enter` and `Ctrl+J` break the line there (Windows
> Terminal sends `Ctrl+Enter` as `Ctrl+J`); pick one in *Settings → Interface →
> Line break key* and the footer names it. `Shift+Enter` arrives there as a plain
> `Enter` and sends — the setting marks it *(this terminal sends it as Enter)*.
> `Shift+Enter`, `Alt+Enter` and `Ctrl+J` keep breaking the line wherever they
> arrive, whatever you pick. `mindfork keys` shows what a key arrives as.

> **When a key does nothing.** `mindfork keys` shows each key you press as the app
> receives it, and what the input box does with it; `Ctrl+Q` quits. When a terminal
> keeps a chord for itself or sends something else, its lines say so. Paste them
> into a report.

> **Copying over SSH.** The clipboard the app writes belongs to the machine it
> runs on — over SSH that is the server, and a headless one has no clipboard at
> all. So a copy is also handed to *your* terminal's clipboard using OSC 52,
> automatically when the session looks remote
> (`interface.clipboard_osc52`: `auto`/`always`/`off`). The status bar then
> says *copied (OSC 52)*. The terminal never confirms it, and not every terminal
> supports the sequence — GNOME Terminal, Terminal.app and JupyterLab's terminal
> do not; VS Code's, kitty, alacritty, Windows Terminal, iTerm2, wezterm and tmux
> do. If nothing pastes, `/export` writes the conversation to a file instead. A conversation over ~75 KB is too large for it,
> and the app says so instead of sending half of one.

## 10. Commands

Typed straight into the input box. `/` opens the list of them over it, and typing
narrows the list; `↑`/`↓` choose another row.

- `Enter` writes the highlighted command out, and the next `Enter` runs it. The list's
  bottom line says which of the two the key will do. A command you typed whole runs at
  once.
- `Tab` completes as well, and never runs anything.
- `Esc` closes the list. That is also the way to send a message that begins like a
  command: close the list, then `Enter`.

A command is found by its beginning, by a part of its name (`/title` → `/autotitle`), with
a letter left out, by a word of its description in the language of the interface, and
with the Russian keyboard layout left on.

After a command that names something the list shows what there is: the chat's files after
`/file view`, your profiles after `/new`, the messages after `/fork`, and so on. Type a
part of the name, or the number; a message is found by a word in it too
(`/fork sourdough`). The name is written out on the first `Enter`, and the command runs
on the next, so you see which file `/file remove` is about to take. If two files have the
same name, the list writes the number instead.

A path on your disk is completed too: after `/file attach`, `/image attach`, `/rag add` and
`/project attach`, and where `/file save`, `/story save` and `/export` ask where to write.
The list shows one folder at a time, with only what the command can take: pictures for
`/image attach`, folders for `/project attach`. Choose a folder and the list goes into it.

- With nothing typed it is the folder you started mindfork in. `..` goes up, `~` is your
  home folder, and on Windows a letter finds a drive.
- Hidden files are listed once you type the beginning of their name.
- `/project attach` and `/rag add` take a folder, so `Enter` runs the command as soon as
  you are in one; `Tab` or `↓` go deeper.
- A network path that starts with `\\` is not looked into while you type: write it out
  by hand.

| Command | What it does |
|---|---|
| `/file attach <path>` · `/file remove <name\|#N>` · `/file list` | attach a text file to this chat / detach it / list attachments |
| `/file open <name\|#N>` · `/file folder` | open one of this chat's files in the system (document types only — anything else opens its folder) / open the chat's files folder |
| `/file view <name\|#N>` · `/file save <name\|#N> [path]` | show a file's text in the feed, until the chat is opened again / write one of this chat's files to disk, never over an existing one |
| `/story` · `/story view [name\|#N]` · `/story save [name\|#N] [path]` | this chat's stories / a whole story in the feed / a whole story in one `.md` ([Stories](#stories-experimental)) |
| `/image attach <path\|url>` · `/image remove <name\|#N>` · `/image list` | stage an image for your next message / unstage one / list what is staged |
| `/image paste [name]` | stage the image on the clipboard — a screenshot needs no file — under your name for it, or the picture files copied there |
| `/image generate [16:9] <description>` | draw a picture with the image-generation provider, keep it in the chat's files and stage it for your next message ([Drawing pictures](#drawing-pictures)) |
| `/project attach <directory>` · `/project detach` · `/project status` | attach a code project to this chat / detach it / show what is attached and what the command slots hold |
| `/project build-cmd [line]` · `run-cmd` · `test-cmd` | set the command the assistant may build / run / test with — or, with no argument, show it |
| `/project clear build\|run\|test` | unset one of those commands (the assistant then has no such tool at all) |
| `/changes` (`F4`) | what the assistant changed in the attached project, as a diff, with `r` to put one file back |
| `/tasks` (`F7`) | every background run, the follow-ups a companion planned, and the app's own quiet work; `Enter` opens a transcript, `P` its chat, `F6` stops a running one, `Del` twice cancels a follow-up |
| `/notes` | the assistant's notes about you; `Enter` opens one, `E` edits its text, `T` its tags, `Del` deletes it (asks first), `/` searches |
| `/rag add <path> [-r]` · `/rag remove <path>` | index a file or directory into the knowledge base / remove it |
| `/rag list` · `/rag rebuild` | show the store's sources / reindex after changing chunking |
| `/reindex` | re-embed everything with the current embedding model |
| `/local` | look for Ollama and LM Studio on this computer and offer what answers |
| `/compact` | fold the older part of the chat into a rolling summary |
| `/tts` · `/tts N` · `/tts all` | read the last message aloud / the last N / the whole conversation |
| `/tts stop` · `pause` · `resume` | control playback |
| `/exit` · `/quit` | leave the app |

**Every key also has a typed route**, for terminals embedded in a host that keeps
the keys for itself:

| Command | Same as | What it does |
|---|---|---|
| `/settings` · `/self` · `/tasks` · `/help` · `/chats` | `Ctrl+P` · `F3` · `F7` · `F1` · `Esc` | the screens |
| `/new [profile]` | `Ctrl+N` | new chat; a name picks the profile, and a part of it is completed |
| `/rename [title]` · `/clone` · `/copy` | `F2` · `Ctrl+D` · `F5` | this chat: rename, clone, copy the conversation |
| `/copy first [N]` · `/copy last [N]` | — | copy only the first or the last N messages (one without N), as the conversation shows them, without the chat's title |
| `/autotitle` | `Ctrl+R` in the list | have the model title this chat |
| `/regen` · `/retry` · `/takeback` | `Ctrl+R` · `Ctrl+E` | regenerate the last reply / take back the last exchange; what either takes off the conversation stays as a branch |
| `/fork [N]` | — | continue the conversation from message N, keeping what followed as a branch; alone, a list of the messages to pick from |
| `/branch [N K]` | click `‹` `›` | switch message N to its variant K; alone, the list of the chat's branches |
| `/edit [N]` | `↑` in an empty box (your last message) | correct message N in place, in the input box: `Enter` keeps it, `Esc` cancels; alone, a list of the messages to pick from |
| `/continue` | — | resume the last interrupted reply from where it stopped — local and external engines, and Claude up to the 4.5 generation; DeepSeek in the `deepseek` mode, in a conversation without tool calls; through OpenRouter or another gateway, only Claude up to 4.5. Gemini no longer accepts it (since December 2026) |
| `/impersonate [text]` | `Ctrl+U` | the model writes your next message, continuing the text you give it |
| `/greeting [N]` | — | in a chat that holds only its greeting: the profile's next greeting, or the `N`th — a character card's other openings |
| `/system [text\|reset\|clear]` | — | this chat's own system message: show it for editing, replace it, take the profile's again, or remove it |
| `/bridge [pair\|unpair]` | — | this profile's Telegram bridge: what it is doing / a code to pair your account / forget the account |
| `/stop` | `Esc` | cancel the running generation |
| `/find [text]` · `/search <text>` | `Ctrl+F` · `Ctrl+G` | find in this conversation / find messages across every chat |
| `/links` | `Ctrl+L` | follow a `chat://` reference the assistant wrote |
| `/thoughts` · `/toolcalls` · `/emoji` | `Ctrl+T` · `Ctrl+O` · `Ctrl+B` | the feed and the input box |
| `/subagents [expand\|collapse\|stop [n]]` | `Ctrl+O` in the list · `F6` | this chat's subagent transcripts; `stop [n]` ends the n-th background run |
| `/profile list` · `/profile new [name]` · `/profile delete <name>` | `Ctrl+N` · `Ctrl+D` in settings | your companion profiles |
| `/profile fork [name]` | — | a copy of this chat's profile with its memory, without its chats |
| `/profile system [text\|clear]` · `/profile greeting [text\|clear]` | the settings editors | this chat's profile: its system message and greeting |
| `/impersonation list` · `new [name]` · `delete <name>` | `Ctrl+N` · `Ctrl+D` in settings | the personas `Ctrl+U` writes as |
| `/impersonation use <name\|default>` · `/impersonation system [text\|clear]` | the settings editors | which persona this chat's profile impersonates as, and that persona's own text |
| `/self clear` | `Ctrl+K` twice in the self-model screen | wipe what the assistant thinks about itself and about you |
| `/export [md\|json] [path]` | — | save this conversation to a file |

Deleting a profile and clearing the self-model always ask first, even though the
keys they mirror do not: a command names its target by word, and a shortened name
could match a profile you did not have in mind.

Only text editing has no command — a command is typed *in* the input box, so it
cannot act on the box's own contents.

## 11. When something goes wrong

**"It does nothing when I start it."** Two causes, and the app tells you which.
Started where there is no terminal, it prints one line and exits with code 2.
Started when another copy is already running on the same data folder, it says so
and also exits 2. On Windows, a refusal printed into a console the app owns alone
— a double-click from Explorer — waits for `Enter` before closing, so the message
does not vanish with the window.

**"Window too small".** The window is smaller than the screen in front can be
drawn in, and the line under the title says both sizes: the one the window has
and the one it needs — 20×3 for the chat, 46×12 for the settings. Enlarge the
window and the screen is back as you left it. Until then the keys are off, so
that nothing is sent or confirmed unseen: `Ctrl+Q` quits, and where the line
names `Esc` — something opened over the chat is what does not fit — `Esc`
closes it.

**The chat looks stripped down.** In a window of ten rows or fewer the chat
gives up its frame a piece at a time to keep four rows of the conversation on
screen: first the status bar's second row, then the input box's border, then
the feed's — its token counter then moves to the status bar — and below six
rows the status bar itself. A window of five rows is four rows of the
conversation over the `❯` prompt. The keys a border used to
name are all on `F1`; the search's counter stays at the right end of its row.
Eleven rows and up look as they always did.

**A key I know is missing from the bottom line.** The key hints under a screen
take at most a third of the window; in a small window the ones that do not fit
are left out, `F1` and `Esc` last. Every key still works, and `F1` lists them
all. On the chat the status bar keeps its height while a reply is written,
background work runs or a copy says how it went: where its row is full, the
least needed hints step aside for that time instead.

**The engine says "not configured".** The empty chat lists the ways to connect
one; `Ctrl+P → Model/server` is where they are. A managed server needs both a
binary and a GGUF file — with a binary alone it deliberately starts nothing,
because a `llama-server` without a model comes up in a mode where every message
fails.

**A reply stops mid-sentence.** It hit the reply budget
(`Ctrl+P` → Sampling → `max_tokens`, where the rows are named after the wire
fields) or the context window. `/continue` resumes it
where the engine supports that.

**The interface is still there but nothing answers.** That is a failed
background task; the app ends the session with a line naming the log file rather
than leaving you with a live interface and a dead core. The logs are under
`logs/` in the data folder — `F1` → About names it under *Locations*, and
`mindfork stats` prints the data folder on its second line — next to the binary
for the portable build, the user's folder for an installed copy. The interface
owns stdout, so nothing useful is ever printed to the terminal.

**Keys that do not arrive.** A terminal embedded in a host may keep them: VS
Code's takes `Ctrl+P`, `Ctrl+E`, `Ctrl+F`, `F1`, `F3` and `F5`; a browser tab
never delivers `Ctrl+N` or `Ctrl+T`, and `Ctrl+W` closes the tab. Every one of
them has a typed command (§10).

**Anything else.** The log under `logs/`, and — if it looks like a defect —
[an issue](https://github.com/vshylov/mindfork-rs/issues) with the version
(`F1` → About, or `mindfork --version`), your OS **and terminal emulator**, the
engine mode and model, and what you expected instead. A security problem goes
through the private channel in
[SECURITY.md](../SECURITY.md) instead.
