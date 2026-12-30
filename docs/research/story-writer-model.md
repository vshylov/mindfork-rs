# Research: a model of its own for a story's writer

**Status:** built (2026-12-30, `feat/story-writer-model`). The owner chose §2's shape on
2026-12-30, before the code; the forks of §4 are the agent's, taken as recommended and open to
the owner's review.

## 1. Why

A story's chapters were written by the chat's own model. On the owner's idea the same engine on
Claude Opus 5.6 was preferred in all 32 readings, to one pass of the same model and to the
engine on `gemini-4-hydrogen` alike, and the owner called it another level
([story-writer-idea.md](story-writer-idea.md) §8). Talking a story over with such a model costs
many times what the talk needs, and a person on a local model has no such writer at all.

The owner's doubt was the settings: there are eight engine modes, local servers with a page of
launch options, and sampling. The impersonation engine shows what a full second engine takes:
22 rows, a sampling page and a server of its own.

## 2. What the owner decided

| Fork | Decided |
| --- | --- |
| Where it is chosen | **In the settings, for every story** — two rows in *Tools → Story writing*: *Writer* and *Writer's model*. Not in the profile, not per story |
| What *Writer* offers | **The chat's model** (the default), or a cloud: OpenAI, Gemini, Claude, Grok, DeepSeek, OpenRouter |
| Local models | **Only as the chat's.** With the chat on a local model the default writes on it. No second managed server — it needs memory for a second model — and no external one, until someone asks |
| Sampling | **None to set.** The writer's is fixed in the code (`run::writer_sampling`: a medium effort, 32,000 tokens a reply, temperature 0.8 where a wire takes one), and every story measured was written with it |
| The price | **Not shown beforehand**: the application knows no model's price. The started line and the landing name the model; the chapter's token budget bounds the spend, the dollar budget where the provider reports cost |
| No model or no key | **Nothing starts, and the reason is said.** Never the chat's model in its place: the person would wait for one level and be given another |

## 3. How it works

- **The setting** is `tools.story_writer`: `mode` (`shared`, or a cloud) and `models`, a model
  per cloud, so that a switch loses none. A new field with an enum of its own, which an older
  build skips whole: no schema step.
- **The rest is the provider's.** The key is the provider's one stored key (ADR 0008); the
  address and the variable a key may come from are those of the provider's section under
  *Model/server → Assistant*, which the settings keep whichever mode the chat is in.
- **Resolved with the turn** (`features/story/writer.rs`): `Writer::Chat`, `Own` or `Missing`,
  in the parameters the turn snapshots, and only while the story tools are on. The client is
  built when the run starts, by the factory the chat's engine uses (`shared/api/cloud.rs`,
  taken out of the supervisor so that `features` may call it), under the same retries.
- **What the writer does**: the chapters, every draft, critique and revision of them. The
  canon and the questions are the chat's assistant's, and the chat's model still reads the
  person's answer.
- **A chapter on another model.** The setting is read when a run starts, so a change counts
  from the next chapter — or from where a stopped one goes on, since a session is rebuilt from
  the call log as plain text, with nothing of a provider's in it.

## 4. The agent's forks

- **W1. A third row, the key's — while a cloud is chosen.** A provider's key can be entered only
  where a slot is set to that provider, so a person whose chat is local would have had nowhere
  to put it: what the video and the picture slots met before. It is the same one key, and under
  OpenRouter the gateway's own switch follows, as in every group that speaks to it. *Rejected*:
  sending the person to *Model/server* to switch the chat over and back.
- **W2. When a missing writer is said: after the answer is read, as a spent budget is.** The
  person's approval is kept, and "go on" starts the chapter once the settings are mended.
  Accepting the last chapter and asking for a change to the canon need no writer and are not
  refused for one. *Rejected*: refusing first, which would block both.
- **W3. Whose request budget.** A writer on the provider the chat is on shares the chat's
  session budget: `sessions` is what the person says their account allows. On another provider
  it has that section's, one budget for every story there — so a chapter no longer holds up a
  chat on a local server, and the chat no longer waits its turn with the writer.
- **W4. The window.** `compaction.context_tokens` and a managed server's `-c` are the chat
  model's. A writer of its own is asked for its window, and where its wire does not say, the
  session's default stands: 131,072 tokens, the one the Opus story was written under.
- **W5. No default model.** A default that names a model ages
  ([model-picker.md](model-picker.md) §1), and here it would also spend money no one chose to.

## 5. What is not here

A writer per story or per profile; an external or a managed server for the writer; sampling;
the price. Each is on demand.

## 6. Live: GO

`story_chat_live_story` with `MINDFORK_FABULA_WRITER`: a chat on one provider composes the
canon from sketches and has it approved, and the first chapter is written on another, all by
the settings alone. A chapter's budget of 150,000 tokens ended each early.

| The chat | The writer | Calls by the writer | Landed |
| --- | --- | --- | --- |
| `gemini-4-hydrogen` | `claude-haiku-5-5` on Claude | 10 | version 5 |
| `claude-haiku-5-5` | `gemini-4-hydrogen` on Gemini | 12 | version 6 |
| `claude-haiku-5-5` | `google/gemma-4-31b-it` on OpenRouter | 18, $0.04 | version 9 |

In each the call log has the chapter under the writer's model alone and the person's reply
read by the chat's; the started line and the landing name the writer.

**What the run with no key found.** The variable the script named was set, and empty.
`resolve_api_key` took that for a key, so the run started and came back with the provider's
`401`. The chat's engine had the same: `Ready` until its first message. An empty variable is
no key now, for every slot that function serves. With that
mended two chats, on Haiku and on `gemini-4-hydrogen`, were run again with the writer's key
left empty: no chapter started, both assistants said that the writer is set to Claude and has
no key, and "go on" got the same answer, the approval kept.

Not run live, for want of a key on the machine: OpenAI, Grok and DeepSeek. Their clients are
the ones the chat's engine is built with, by the same factory.
