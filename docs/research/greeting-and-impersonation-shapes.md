# Research: a conversation's edges — the greeting's turn, impersonation's tail, an empty chat

**Status:** design (2026-12-21), written before any code, as AGENTS.md §1 asks. Stage 0
(§2) measured the same day. **Forks F1–F4 (§6) decided by the owner the same day, every
one as recommended** (the owner's decision, 2026-12-21: "all as recommended"). **Built**
the same day (`fix/greeting-and-impersonation-shapes`); live **GO** on Gemma 3 4B and
Gemma 4 E2B (llama.cpp), `gemini-helium` and `claude-sonnet-5-5`, the control red on
`main` (§10).

## 1. Why, precisely

The owner's question, after `/continue` was withdrawn on Gemini (docs/journal/engine.md,
"`/continue` no longer offered on Gemini"): a profile's greeting makes a conversation
whose only message is the assistant's — does the greeting meet the same refusal on the
new models?

It does not. The refusal is of a request that **ends** with the model's turn. A greeting
chat sends nothing until the person writes, so every request it makes opens with the
greeting and ends with the person: `system + [assistant(greeting), user, …]`. Every
cloud model measured takes that shape (§2.1), and no path sends a request that ends on the
greeting (§3.2).

Looking for it found four shapes at a conversation's edges that something does refuse:

1. **A greeting chat on Gemma 3.** Gemma 3's chat template refuses a conversation that
   opens with an assistant turn (`Conversation roles must alternate`, a `400` before any
   prefill). That was measured on 2026-09-09 for impersonation, which folds such a turn
   into its persona since then (docs/research/gemma-impersonation.md). The ordinary turn
   was never given the fold, and a greeting chat's ordinary turn is that shape: on
   Gemma 3, a profile with a greeting gets a `400` on every message. Re-measured today
   on the current llama.cpp build.
2. **Impersonation when the last message is the person's, unanswered.** The swap turns
   it into a trailing assistant turn, which spec §11.8 keeps on purpose ("the model
   continues it"). It is the shape `/continue` sends: Gemini (every current model),
   Claude 4.6 and later, and Mistral refuse it with a `400`; Claude 4.5 answers with
   nothing; llama.cpp hands the person's own message back verbatim (Gemma 3 and 4). The
   case arises whenever a reply failed or was cancelled before its first word, since an
   empty reply is not kept (`finalize_message`). A greeting chat whose first message got
   no reply is one.
3. **Impersonation in an empty chat** — no greeting, no message: the request is a system
   prompt alone. Gemini (`contents is not specified`) and Anthropic, every model
   (`messages: at least one message is required`), refuse it; on Gemma 3 the persona
   never reaches the model (4 tokens of prompt). `Ctrl+U` on a fresh chat — "write my
   opening line", with or without a typed beginning — fails on both clouds.
4. **Two user turns in a row on an OpenAI-compatible engine.** A reply that failed
   before its first word leaves the person's message unanswered; the next message stands
   right after it. The Gemini and Anthropic wires merge adjacent same-role messages; the
   OpenAI-compatible wire sends both, and Gemma 3 refuses them. Each refusal leaves one
   more unanswered message, so a chat on Gemma 3 stays stuck until a message is deleted.

None of the four is new with a model release, as the `/continue` defect was: 1 and 4 are
Gemma 3's template, 3 is the API contract of two clouds. Only 2 grew with the prefill
withdrawals.

## 2. What is there

### 2.1 Measured (stage 0)

One request per model and shape, made directly on each API (the app's wire shapes, not the
app), 2026-12-21. The scripts are not kept in the repository. llama.cpp is build
`075e6c75d` (2026-12-19), `--jinja`, `-c 8192`, temperature 0: Gemma 4 E2B Q8_0
(`google_gemma-4-E2B-it-Q8_0.gguf`) and Gemma 3 4B Q4_K_M
(`ggml-org/gemma-3-4b-it-GGUF`, sha256 `882e8d2d…a0863`), whose embedded template is
Google's: the system folds into the first turn (`first_user_prefix if loop.first`), and
line 19 raises on the parity of every turn after it.

**The greeting's ordinary turn as it is sent today**, `system + [assistant(greeting),
user]`:

| where | models | answer |
|---|---|---|
| Gemini API | `gemini-2.5-flash`, `-2.5-pro`, `-3-flash-preview`, `-3.1-pro-preview`, `-3.5-flash`, `-3.8-flash`, `gemini-4-neon`, `-argon`, `-carbon`, `-hydrogen`, `-helium`, `gemini-helium`, `gemini-flash-latest`, `gemma-4-31b-it` | 200, all |
| Anthropic | `claude-haiku-4-5`, `-opus-4-5`, `-opus-4-6`, `-sonnet-4-6`, `-sonnet-5`, `-opus-5`, `-fable-5-2`, `-haiku-5-5`, `-sonnet-5-5`, `-opus-5-5` | 200, all |
| OpenRouter | `openai/gpt-6.3-astra`, `gpt-6.2-sol-pro`, `x-ai/grok-4.7`, `grok-4.3`, `deepseek/deepseek-v4.1-flash`, `qwen/qwen4-35b-a3b`, `qwen4-max`, `mistralai/mistral-large-4-0`, `moonshotai/kimi-k3`, `z-ai/glm-5.4`, `minimax/minimax-m4`, `meta-llama/llama-4-maverick`, `google/gemini-helium`, `anthropic/claude-sonnet-5.5` | 200, all ¹ |
| llama.cpp | Gemma 4 E2B | 200 |
| | **Gemma 3 4B** | **400**, the template's `raise_exception` (line 19) |

¹ Mistral Large 4's content came back empty, and so did Medium 3.5's: the reasoning
spent the budget. A control with no greeting did the same, and a retry with the greeting
answered — the shape is not the cause.

**A trailing assistant turn** — `[assistant]` alone, and `[user, assistant]` (what the
swap makes of a greeting and an unanswered message):

| where | refused (`400`) | taken |
|---|---|---|
| Gemini API | 2.5-flash/pro, 3.5-flash, 3.8-flash, the five Gemini 4, `gemini-helium`, `gemini-flash-latest`: *"Requests ending with a model turn are not supported."* | `3-flash-preview`, `3.1-pro-preview` (an empty reply), `gemma-4-31b-it` |
| Anthropic | 4.6 to 5.5, every model: *"This model does not support assistant message prefill. The conversation must end with a user message."* | 4.5 (Haiku, Opus) |
| OpenRouter | Mistral (*"Assistant message prefix is not enabled"*), `google/gemini-helium`, `anthropic/claude-sonnet-5.5` | OpenAI, Grok, Qwen, Kimi, GLM, MiniMax answer with a new message; DeepSeek with garbage; Llama 4 repeats the partial |

**The candidates.** Persona *"You are Mara, the keeper of the Grey Rock lighthouse"*; the
greeting *"Kettle's on. Sit, Alex."*; impersonation's persona the default
(`prompt.impersonation.default`). The fold is one paragraph appended to the system prompt:
for the greeting, `prompt.impersonation.opening`'s *"Your first message in this dialogue
was:"* and the text; for the unanswered message, *"Your last message in this dialogue,
still unanswered, was:"* and the text.

(A) The greeting's turn, the fold against the natural shape. Two questions test that
the greeting reached the model: *"what did you just call me?"* (Alex) and, after one
exchange, *"what was on the stove when I came in?"* (the kettle):

| model | natural: 200? | fold: 200? | Alex — natural / fold | kettle — natural / fold |
|---|---|---|---|---|
| `gemini-helium` | yes | yes | yes / yes | yes / yes |
| `gemini-3.8-flash` | yes | yes | yes / *"I thought of someone else"* | yes / yes |
| `gemini-2.5-flash` | yes | yes | yes / yes | broth / soup |
| `claude-sonnet-5-5` | yes | yes | *"a slip, I don't know your name"* / yes | yes / yes |
| `claude-haiku-5-5` | yes | yes | yes / yes | yes / yes |
| `claude-opus-4-5` | yes | yes | yes / yes | stew / yes |
| Gemma 4 E2B | yes | yes | yes / yes | brine / stew |
| Gemma 3 4B | **no** | yes | — / *"Keeper"* | — / chamomile |

One sample per cell: the two shapes are equal within the noise. Prompt cost of the fold:
+5 to +9 tokens on Gemini and Gemma 4; on Anthropic the fold came out 5–9 tokens
*cheaper* than the turn it replaces.

(B) Impersonation, the person's message unanswered after the greeting:

| model | today (trailing turn) | the tail folded (`[user(greeting)]`) |
|---|---|---|
| `gemini-helium`, `-3.8-flash`, `-2.5-flash` | 400 | 200, the person's voice (*"Thanks, Mara…"*) |
| `claude-sonnet-5-5`, `-haiku-5-5` | 400 | 200, the person's voice |
| `claude-opus-4-5` | 200, empty | 200, the person's voice |
| Gemma 4 E2B, Gemma 3 4B | 200, **the person's message verbatim** | 200, *"That sounds lovely, thank you."* (thanks for the tea) |

(C) When the list holds no turn: an empty chat, or a lone unanswered message once its
fold has taken it. A system prompt alone, against one localized stage direction as the
single user turn — *"(The dialogue has not started yet. Write your first message.)"*,
and *"(No reply yet. Write your next message.)"* after the fold:

| model | the lone message folded, no turn left (an empty chat is refused the same) | empty chat + direction | lone message folded + direction |
|---|---|---|---|
| Gemini ×2 (helium, 2.5-flash) | 400 | 200, an opening line | 200; 2.5-flash in the **recipient's** voice (*"how much do I owe you?"*) |
| Claude ×2 (sonnet-5.5, opus-4.5) | 400 | 200, an opening line | 200, the person's voice |
| OpenRouter: GPT-6.3, Qwen 4, Grok 4.7, DeepSeek v4.1 | 200 (Qwen in the recipient's voice) | 200, an opening line | 200, the person's voice |
| Gemma 4 E2B | 200, the recipient's voice | 200, *"Hey there, what's up?"* | 200, the person's voice |
| Gemma 3 4B | 200, **4 tokens**: persona lost, a CSV tutorial | 200, 62 tokens, *"That's interesting."* | 200, the **recipient's** voice |

(D) Two user turns in a row on Gemma 3 4B: **400** (line 19); merged with a blank line:
200, an answer to both.

### 2.2 The code

- **The ordinary turn** — `build_request_in` (`app/orchestrator/request.rs`): the persona,
  then the compaction, attachment, file, workspace and earlier-chats blocks, in order of
  volatility (spec §6.6); `api_messages` maps the line from the compaction cut,
  notifications merged into the user turn that follows. Nothing looks at the first or the
  last role. A greeting is `Message::assistant` placed by `Orchestrator::new_chat_value`
  (`mod.rs`), its macros substituted once.
- **The wires.** Gemini's `build_contents` and Anthropic's `build_messages` merge adjacent
  same-role messages; `openai/wire.rs` (every OpenAI-compatible engine, the gateways
  included) and the Responses wire send them as given.
- **Impersonation** — `build_impersonation_request` (`impersonation.rs`): the swap
  (`swap_role_message`), then `alternate_for_template` merges same-role neighbours and folds
  a leading assistant turn that a user turn follows into the persona
  (`prompt.impersonation.opening`); a lone assistant turn is kept; the seed is a hint in the
  system. `handle_impersonate` sends whatever comes out, an empty list included.
- **An unanswered message.** `finalize_message` (`generation.rs`) keeps no message for a
  round with no text and no thoughts, so a reply that failed or was cancelled before its
  first word leaves the person's message last. `/regen` redoes it ("nothing to park — the
  reply never arrived — is still a regeneration").

### 2.3 The paths that could end on the greeting

None sends a request that ends with it:

- `/continue` asks `supports_continuation` first — refused before a request on Gemini,
  Claude ≥ 4.6, OpenAI, Grok and every gateway route but Anthropic ≤ 4.5. Where it is
  offered, it extends the greeting: a greeting carries no finish mark and reads as a
  message stored before the marks existed. Harmless, and not this track's.
- `/regen` on a chat that holds only its greeting is a no-op
  (`regenerate_without_user_message_is_noop`).
- `Ctrl+U` swaps the greeting into a user turn.
- A follow-up's wake ends with its notice, a user-side row.
- The title, the reflection, the consolidations and the compaction send one user message
  of their own.

## 3. Design

### 3.1 The ordinary turn opens with a user turn (defect 1)

In `build_request_in`, after the line is mapped: when the first wire message is an
assistant turn of plain text — no tool calls, no images — it leaves the list and joins the
system prompt as one localized paragraph, *"Your first message in this dialogue was:"* and
the text, **right after the persona**, ahead of every other block. The greeting is there
for the chat's whole life, until a compaction cut folds it into the summary, so the
paragraph is as stable as the persona and the prompt's prefix holds (spec §6.6). The
sentence is the one impersonation folds with; one key serves both.

A leading assistant turn that carries calls or images stays a turn: a call without its
result would break the pairing every wire checks, and the case needs an imported or edited
chat to arise.

### 3.2 Impersonation's tail is folded too (defect 2)

`alternate_for_template` gains the mirror of its opening rule: a **trailing** assistant
turn — the person's last message, unanswered — leaves the list and joins the persona as
*"Your last message in this dialogue, still unanswered, was:"* and the text, after the
opening's paragraph and the user hint, before the seed's hint. The list then ends on the
assistant's last line, swapped into a user turn, and the model writes the person's next
message. Measured: the person's voice on every cloud (§2.1 B), where the shape today is a
`400`, an empty reply, or the person's message handed back verbatim.

### 3.3 Impersonation never sends an empty list (defect 3)

After the folds, an empty list is one of two chats:

- **an empty chat** — the person asks for their opening line, often with its beginning
  typed. The list gets one user turn, a localized stage direction, *"(The dialogue has not
  started yet. Write your first message.)"*: the persona reaches Gemma 3, and both clouds
  take it (§2.1 C);
- **a chat of one unanswered message** (no greeting). What it waits for is the
  assistant's reply. See F3.

### 3.4 Adjacent same-role turns merge on the OpenAI-compatible wire (defect 4)

`openai/wire.rs` merges what the other two wires already merge: adjacent `user` messages
— texts joined with a blank line, images in order — and adjacent `assistant` messages when
neither carries tool calls. A notification already merges into its user turn upstream
(`api_messages`). The Responses wire is OpenAI's own server and has no template: left
alone.

## 4. What changes in the numbers

Gemma 3: a greeting chat answers where every turn was a `400`; a chat whose reply once
failed takes the next message. Elsewhere, a greeting chat's prompt is the same text in one
fewer turn (+5 to +9 tokens on Gemini and llama.cpp, fewer on Anthropic); an existing
greeting chat misses the prompt cache once, on its first turn after the update.
`Ctrl+U` answers on every engine where it answered `400`, an empty string or the person's
own words.

## 5. Difficult spots

- **The compaction cut** lands on a user message, so a compacted line never opens with
  the greeting: no fold, and the summary holds the greeting. Impersonation's opening fold
  works as before.
- **Branches.** A line forked at the greeting (`/fork 1`) opens with it like the chat
  does; the fold is the request's, the stored line is untouched.
- **Time rows** (spec §6.2) date the person's messages only; a greeting has none to lose.
- **The tests that pin today's shapes** are rewritten to pin the folds:
  `build_request_puts_system_aside_and_maps_roles` counts two wire messages for a
  greeting chat, and the impersonation tests that keep a lone assistant turn.
- **The bridge** (Telegram) and a follow-up's wake build through `build_request` and
  inherit 3.1 with nothing of their own.

## 6. Forks

The owner's decision (2026-12-21): F1 (a), F2 (a), F3 (c), F4 (a).

- **F1. Where the greeting's turn is folded.**
  (a) **For every provider** *(recommended — one shape, measured equal on the clouds
  (§2.1 A), and it covers Gemma 3 wherever it is served: llama.cpp runs its Jinja
  template, and so would vLLM and LM Studio or a gateway's route — not measured here)*.
  (b) Only for a local OpenAI-compatible engine (`managed`, `external` without a
  catalogue) — the clouds keep the natural shape; Gemma 3 behind a gateway is not covered.
  (c) Only where the engine's template is read (`/props` of a `llama-server`) and refuses —
  exact, but only llama.cpp publishes its template.
  (d) Not folded; Gemma 3 with a greeting documented as unsupported.
- **F2. Impersonation's unanswered tail.**
  (a) **Folded into the persona, for every provider** *(recommended — the one shape that
  answered everywhere, in the person's voice)*.
  (b) Refused up front where the engine does not continue, as `/continue` is — llama.cpp
  keeps handing the message back verbatim.
  (c) Folded only where the engine does not continue — two shapes for one defect.
- **F3. An impersonation list with no turn left.**
  (a) A stage direction in both cases: the empty chat's (*"…not started yet…"*), and the
  lone message's (*"(No reply yet. Write your next message.)"*) after its fold.
  (b) Refused with a note in both cases.
  (c) **The empty chat gets the direction; a chat of one unanswered message is refused
  with a note that names `/regen`** *(recommended — an opening line is what `Ctrl+U` on a
  fresh chat is for, and every engine but Gemma 3 4B wrote one; the lone message waits for the
  assistant's reply, and two of ten models wrote that reply instead of the person's next
  message)*.
- **F4. Adjacent same-role turns.**
  (a) **Merged on the OpenAI-compatible wire, as the other two wires merge**
  *(recommended — the rule lives where Gemini's and Anthropic's live, and the gateways
  get it too)*.
  (b) Merged in the orchestrator (`api_messages`) for every wire — the Responses wire
  changes as well, for no engine that needs it.
  (c) Not in this track.

## 7. Tests and the live run

- **Unit.** The ordinary turn: a greeting folded after the persona and ahead of the
  attachments' block, the list opening with the person; a leading turn with tool calls kept;
  a compacted line unchanged; a chat with no greeting byte for byte as before.
  Impersonation: the tail folded, with and without a greeting and a seed; an empty chat's
  direction; a lone unanswered message refused (F3 c). The OpenAI wire: two users merged
  (texts and images), two assistants with calls not merged, a tool result untouched.
- **Live (`#[ignore]`).** A greeting chat's turn through the app on Gemma 3 4B and
  Gemma 4 E2B on the droplet's llama.cpp, and on `gemini-helium` and `claude-sonnet-5-5`
  (`character_card_live` already opens a chat with its greeting); impersonation's
  unanswered tail and an empty chat on the same four; a failed turn followed by a second
  message on Gemma 3. GO: no `400`, an answer in the right voice, the greeting's content
  known (*Alex*). Control: today's shapes red on Gemma 3 and on both clouds.

## 8. Not in this track

- `/continue` on a lone greeting extends it where continuation is offered (§2.3).
- Tool calls on Gemma 3's template, which has no tool role (llama.cpp's polyfill renders
  them; the dialogue's director already keeps its history to text,
  docs/research/dialogue-director-history.md).
- An impersonation server's own template beyond the shapes above.

## 9. Documentation touch list (AGENTS.md §4)

spec §6.6 (the greeting's paragraph in the system order), §11.8 (impersonation's tail, the
empty chat, the refusal); architecture §6 (the request's shape at its edges, the wires'
merge); the manual's `Ctrl+U` row (the refusal); CHANGELOG (Fixed); docs/journal/engine.md;
docs/lessons.md (a template's rule found in one request builder holds for every builder
that sends the same line).

## 10. Built, and the live run

As designed, with two names settled in the build: the opening's sentence is one key,
`prompt.first_message` (renamed from `prompt.impersonation.opening`), read by both folds;
and the lone message's refusal is `AwaitsReply`, returned by `alternate_for_template` and
`build_impersonation_request` and said by `handle_impersonate`
(`ui.impersonation.awaits_reply`). A silent-lane test that impersonated a lone message
gained its reply.

`conversation_edges_live.rs` runs the four chats through the orchestrator as the screen
drives it — `conversation_edges_e2e_live` on `MINDFORK_ENGINE_URL`,
`conversation_edges_cloud_e2e_live` with `MINDFORK_EDGES_LIVE=gemini|claude`:

| engine | greeting's turn | `Ctrl+U`, unanswered | `Ctrl+U`, empty chat | after an unanswered message |
|---|---|---|---|---|
| Gemma 3 4B | answered (the name not recalled) | *"That smells good."* | an opening line | answered |
| Gemma 4 E2B | answered, *Alex* | *"That sounds lovely, thank you."* | *"How are you doing today?"* | answered |
| `gemini-helium` | answered, *Alex* | *"Thanks. Smells good in here. Busy morning?"* | an opening line | answered |
| `claude-sonnet-5-5` | answered, *Alex* | the person setting the fish down | an opening line | answered |
| **control: `main`**, Gemma 3 4B | **400** | empty | **a Python tutorial** (persona lost) | **400** |
| **control: `main`**, Gemini, Claude | answered | **error** | **error** | answered |
