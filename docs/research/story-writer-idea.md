# Research: what the story's writer is given, and when it stops

**Status:** built (2026-12-30, `feat/story-writer-idea`). The owner chose the four changes
of §1 from the measurements of §2 (2026-12-29); the forks of §3–§5 are the agent's, taken as
recommended and open to the owner's review. §6 is the live run, §7 what was measured and
left out.

The request is the owner's: how to make the story tools write better. They attached two
stories of one idea of theirs — one written by Claude Opus 5.5 in the Claude app in one pass
(1,777 words), one of three chapters written with the story tools on `gemini-4-hydrogen`
(4,726 words) — and then the chat the second was written in. What the idea is stays out of
this document.

## 1. Summary

- **The writer reads the idea in the person's own words**, beside the canon (§3).
- **What the person adds when they approve the canon reaches the writer** (§3): it was
  recorded, and reached no chapter.
- **A revision that comes back unchanged is read afresh**, by an editor who has none of the
  session's critiques; if that changes nothing either, the chapter is done (§4).
- **A title gives nothing away** (§5).

Nothing stored changes shape: no schema step, no new field in a table.

## 2. What was measured

### 2.1 The owner's story, from its database

- **The canon lost a third of the idea.** The idea is a message of 3,600 characters. Of
  fifteen details counted in it — lines the hero says, gestures, images — five were in
  neither the canon, nor any chapter's draft, nor the finished text: four of the hero's lines
  and a gesture, which the chapter contradicts. The story Opus wrote from the message itself
  has all five. The writer had seen only the canon.
- **The words at the approval were dropped.** The owner approved the canon with a
  correction to how the hero looks. The Listener
  recorded it, the assistant said it was taken into account, and `advance` read notes from the
  chapters' checkpoints alone, so chapter 1 was written without it.
- **The session stopped moving.** Of the 72 revisions of the three chapters 50 were the
  version before, letter for letter: 8, 6 and 9 different texts in 25 versions each. The
  three sessions cost 2.80, 2.74 and 2.72 million tokens. On Haiku 5.5, over M3's 36
  sessions, 59 of 843 revisions repeated the version before, in 21 sessions.
- **A title told the ending.** The last chapter was named after what it reveals; in the
  copy the owner sent it has another name.

### 2.2 Whether the rounds help

The late rounds looked wasteful, and the first advice was to cut them to six or eight. M3's
36 B0 sessions were on the droplet with every version, so versions of one session were
judged against each other: M3's instructions word for word, two judges (Claude Sonnet 5.6
and GPT-6.2 Sol at a medium effort), both orders, a vote only where they agree. $9.49.

| The last version against | won | lost | tied | one-sided p |
| --- | --- | --- | --- | --- |
| the draft | 25 | 3 | 8 | 0.00001 |
| version 4 | 26 | 3 | 7 | 0.00001 |
| version 8 | 22 | 10 | 4 | 0.025 |

So the advice was wrong. On Haiku every stretch of rounds is worth something, the plot most
(+0.8 to +1.3 a judge against the draft and version 4, the prose +0.1 to +0.7), and what is
wasted is a round that changes nothing — which is a thing to detect, not a number to lower.

### 2.3 Whether the session helps, and what the model accounts for

The owner's idea was written six more times on `gemini-4-hydrogen` — three times in one
pass from the message, three by a rewritten writer (three treatments to choose from, a
shorter form, a critique that first says what to keep and may say *done*) — and judged by
`gemini-4-argon` and `gemini-4-carbon`, both orders. The readings are few, and of one idea
and one story of the engine's:

| | readings |
| --- | --- |
| the engine's story against one pass | 12 : 0 |
| the engine's story against the rewritten writer | 12 : 0 |
| the rewritten writer against one pass | 36 : 0 |
| Opus's story against the engine's | 4 : 0 |
| Opus's story against the rewritten writer | 12 : 0 |

- The session is worth having, and a part of the distance to Opus is the model's.
- The judges are not paid by the word: Opus's story is under two fifths of the engine's in length.
- **The rewritten writer lost to the engine it was meant to replace.** The judges called it
  a synopsis that stops at its last line. So the engine is changed one thing at a time, each
  against the engine as it stands (§7), and this change is the parts that lost information
  or paid for nothing, not the craft.

## 3. The idea beside the canon

**What the writer is given.** In the system prompt, after the canon: the person's messages
and files, each under its own mark; what they are for — the canon is what was approved and
holds where the two differ, and what it leaves out is still the person's, to be given its
place in the scene and not recited; then what was said at the approval, for every chapter.
The critique counts what the person wrote and the chapter lacks among its faults. "Not
recited" is §2.3's: the rewritten writer, told to keep every line, pasted them in.

- **Who picks the words.** (a) The orchestrator, by rule *(taken)*: the person's rows up to
  the moment the canon was put to them, and the files they attached. (b) `story_create` gains
  a parameter the assistant fills: it would retype thousands of characters, and an account
  is what lost them. (c) A model's call that picks the messages: a call that can pick wrong,
  for chats where the idea is a few messages among others. The writer is told instead that a
  message about something else is not the story's.
- **What is theirs.** A file from a path. A page, a transcript and a chapter are attachments
  too and carry a link or a scheme of their own as the source; notifications are never the
  person's.
- **A chat with several stories.** The idea starts after the last of the *other* stories
  went out for its first run: what came before that was said of that one. (b) After the last
  `story_create`: an abandoned draft under another title would cut the idea off.
- **Where it is kept.** (a) In the approval's evidence, `idea` beside `messages` *(taken)*:
  the column is JSON the engine owns, an older build reads past the key, and a story approved
  before has none. (b) A table: a schema step for a story file, for the same data. (c) Not
  kept, read from the chat at every run: an edited or removed message would change the prompt
  between a chapter's calls.
- **How much.** It rides on every turn. 24,000 characters are kept — the messages first, the
  newest first, the files in what is left — and at most an eighth of the window is shown, so
  a model with 8,192 tokens is not filled by it.

## 4. A version that comes back unchanged

The session holds every critique and every version, and on `gemini-4-hydrogen` it settles: the
critique says again what it said, and the revision copies the text. So after a writing turn
that gives back the version it was asked to revise, spaces at the ends aside, the next turns
**open the session again** from the chapter's ask and that version. The next critique is
asked of an editor who opens the chapter for the first time, and has nothing before it but the
ask and the text. If the revision after it is the same text a third time, the session ends as
`Settled` and the checkpoint asks about it.

- **At a repeat.** (a) A fresh reading, then the end *(taken)*. (b) The end at once: the
  cheapest, and it leaves what a new reader sees. (c) Go on to 24, as before: what was
  measured in §2.1.
- **What counts as a repeat.** (a) The same text *(taken)*. (b) Nearly the same: a
  threshold, and on Haiku versions that differ by a tenth are still worth their round (§2.2).
- **The state is still the call log.** Where the session opens is read from the replies
  (`opens_at`), so a run killed anywhere resumes the same way, with no new address and no
  mark. A session that opens again has its window back: the turns behind it are not sent.

## 5. The title

The rules of the prose and the critique each gain a clause: a title does not give away what
the chapter keeps back. The writer has the whole arc, so it knows what the title spoils.

## 6. The live run: GO

Three stories of the owner's idea on `gemini-4-hydrogen` through the native client
(2026-12-30), each from their canon, their messages before it, what was said at its approval
and the wishes left for chapters 2 and 3, every chapter accepted as it landed
(`story_run_live_writes_a_story_from_an_idea`). $14.3 at the list price.

| | the owner's story | the three new ones |
| --- | --- | --- |
| details of the idea in the text, of 15 | 10 | 14, 14, 14 |
| revisions that repeat the version before | 50 of 72 | 31 of 216 |
| tokens a story | 8.26 million | 3.9, 4.3 and 3.9 million |
| the last chapter's title gives the ending away | yes | no, no, no |

- **The fresh reading sets the text moving again.** Each of the nine chapters came back
  unchanged, first at version 4 to 15, and every fresh reading was followed by a revision
  that changed something: no session settled, and all nine wrote their 24 revisions. So the
  end §4 gives a session was not seen live, only in the unit tests.
- **The rounds after it are worth their cost.** Judged as in §2.3, the version a chapter ended
  on was preferred to the one it first came back at in 32 readings of 36: 14 votes of 18,
  none against it, 4 split. That is the answer to ending at the first repeat, too (§4 (b)).
- **Half the tokens** for the same number of calls: a session that opens again leaves its
  history behind. A chapter took 10 to 14 minutes, about as long as the owner's.
- **Against the owner's story, not settled.** The new ones were chosen in 7 readings of 12: 2
  votes for them, 1 against, 3 split. The ratings moved in the prose (7.1 to 7.9) and the
  surprise (6.8 to 7.9), not in the plot (7.9 and 7.7) or the characters (7.6 and 7.8), and
  several of the reasons name the old title.
- **Against Opus's story, none of 12.** The idea reaches the page now; what is left is §7's.

The judging of this section cost $6.19, the whole investigation $36.4.

## 7. Measured and left out

- **The writer's craft.** Named by the comparison with Opus's story, and not changed here,
  since §2.3's rewrite of all of it at once lost: almost nine lines of dialogue in ten carry
  a remark on how they are said, against one in two; the rule that a talk is never told in
  summary forbids what the better story does well; the critique looks for faults alone, and
  in one of M3's sessions it had a line of the draft's taken out as a joke the chapter does
  not need; every chapter is 1,200 to 2,500 words whatever its matter. Each is a change to be
  judged on its own ([roadmap.md](../roadmap.md)).
- **A model for the writer apart from the chat's.** The largest distance measured here is
  between models. The engine on a stronger model was not run here; §8 did.
- **`temperature` on Gemini 4.** The writer sends 0.8. Google's documentation says that Gemini
  4 deprecates the sampling parameters and that a later model may refuse them; it is the
  client's matter for every request, not the story's.

## 8. The same engine on Claude Opus 5.6

2026-12-30, after the merge, at the owner's request: §6's story once more, the same
canon, idea and wishes, on `claude-opus-5-6` over Anthropic's own wire. One story, 129
calls, 47 minutes, $11.5 with the prompt cache marked by hand; the same calls list at $40
without it, which is why the marks were built next ([prompt-caching.md](prompt-caching.md)
§9). Chapters 2 and 3 ended on the window the test sets, 131,072 tokens, at versions 21 and
20; one revision of 63 repeated the version before.

Judged as in §2.3, both orders, by the two Gemini models:

| The story by the engine on Opus 5.6 against | readings |
| --- | --- |
| the owner's by Opus 5.5 in one pass | 4 : 0 |
| the engine's three on `gemini-4-hydrogen` (§6) | 12 : 0 |
| the owner's first from the engine | 4 : 0 |
| three by Opus 5.6 in one pass | 12 : 0 |

- **It is not the model alone.** One pass of the same model lost to the engine 12 to 0, and
  one of those lost to the owner's Opus 5.5 story 0 to 4, which the engine's beat.
- **The owner's reading** agrees: noticeably stronger than the stories written on Gemini,
  "another level".
- One story of one idea. The probe cost $15.6.
