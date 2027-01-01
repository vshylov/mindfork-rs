# Research: one index for a file attached to several chats

**Status:** built (2027-01-01, `feat/attachment-index-sharing`). The owner chose the forks of
§3 on 2027-01-01, before the code; those of §5 are the agent's, open to the owner's review.

## 1. The question

A file attached to a chat is cut into fragments, embedded and indexed
([file-attachments.md](../file-attachments.md) §4.5). The index belonged to the pair
*chat + attachment*, so the same file attached to a second chat, or to the same chat again,
was embedded and stored from nothing. Can that be avoided?

## 2. Measured

On a copy of the development machine's `data.db`: 12 chats with an index, 23 attachments, 1282
fragments, `bge-m3` (1024 numbers a vector).

**Time.** The embedder is local and runs on a 4-vCPU machine: 48 fragments of 800 characters
took 21.6 s, **450 ms a fragment**. The 1441-fragment collection of
[journal/rag.md](../journal/rag.md) would take about eleven minutes there, each time.

**Space.** The repeats were not the larger half:

| Storage | The whole database |
| --- | --- |
| as it was: `vec0`, partitioned by chat | 54.0 MB |
| the same, `chunk_size=64` | 9.8 MB |
| the vector as a column of an ordinary table | 8.7 MB |
| the same, each text stored once | **7.4 MB** |
| no attachment vectors at all | 3.4 MB |

- **`vec0` sets aside room for 1024 vectors in every partition**, and the partition was the
  chat: 4 MB for each chat with an indexed file, however small. Fifty megabytes held five of
  vectors.
- **What one file repeated cost**: 54 of its 55 fragments stood in two chats.

**What a shared vector is worth.** The same text embedded in another batch came back within
0.019 (L2) of the first vector; neighbouring fragments of one document are 0.90 apart. A stored
vector answers as a new one would.

**What to share: the file or the fragment.** With the application's own chunker, on four
documents of this repository:

| The change | Fragments that stay the same |
| --- | --- |
| a paragraph put in at one third | 98.5–99.7 % |
| a paragraph added at the end | 99.6–99.8 % |
| one word | 99.6–99.8 % |

The chunker falls back into step within a few fragments. A hash of the file would share none of
this; a hash of the fragment shares nearly all.

**Search.** The median of 15 runs, ten nearest, in memory:

| Fragments in the chat | `vec0` | an ordinary table, `vec_distance_L2` |
| --- | --- | --- |
| 60 | 0.17 ms | 0.07 ms |
| 1441 | 0.86 ms | 1.26 ms |
| 10 000 | 6.96 ms | 12.5 ms |

`vec0` has no index either: it reads every vector of the partition. Embedding the query costs
far more than both.

## 3. What the owner decided

| Fork | Decided |
| --- | --- |
| What is shared | **The fragment**: its text and vector are stored once, by the hash of the text, and a chat's index holds references |
| The knowledge base (`/rag add`) | **Not now.** It has logic of its own, and its partition is the profile, so it does not pay 4 MB a chat |
| The text in the chat files, the originals in `files/` | **Stay as they are.** A chat file is complete without the others (F3 of the attachments' plan) |
| A deleted chat's index | **Goes with the chat.** The specification (§12.3) said so, the code did not do it |

## 4. How it works

Three tables in `data.db`, in place of `attachment_documents` and `attachment_vectors`:

- **`fragments`** — `hash` (SHA-256 of the text, unique), the text, the vector, its embedding
  generation. It knows nothing of chats.
- **`attachment_index`** — one row for an attachment of a chat, with its name.
- **`attachment_fragments`** — which fragments that index is made of.

**Indexing** links first and embeds second: every fragment already stored with a vector of the
current generation is linked in one transaction, and only the rest go to the embedder. The one
request an index always makes is the check before it. That check is also what notices a changed
embedding model ([spec](../../spec.md) §9.3.4), so it has to come before a stored vector is
taken for a current one.

**Search** reads the chat's own links, so another chat's text cannot come back. That is the
isolation the partition gave, and the limit `k` still counts only this chat's fragments.

**A fragment lives while an index refers to it.** Removing a file removes its links, and what
nothing refers to is swept. The sweep after a file is attached again waits for the new index:
run earlier it would throw away what that index is about to link.

**A fragment a file repeats is one fragment.** Five web pages and articles of the 23
attachments had repeated ones, 171 in all, and each copy took a place among the nearest.

**`/reindex`** embeds a fragment once, however many chats hold it. Nothing else of it changes.

## 5. The agent's forks

- **A1. An ordinary table, not `vec0` with a small `chunk_size`.** A fragment shared by chats has
  no one partition. It also ends the fixed width: vectors of two sizes may stand side by side
  while `/reindex` works.
- **A2. No schema step.** `DB_SCHEMA` stays 1. A step would make an older build refuse the
  database; without one it starts, finds no attachment index, and its `/reindex` builds one from
  the chat files. Nothing is lost, because the index is derived. What an older build writes is
  carried over at the next start of a newer one.
- **A3. The old index is carried over, not rebuilt**, at the first start, in one transaction. If
  that fails the application starts all the same, without the index, and says so in the log.
- **A4. The file is compacted once, after the move**, when that gives back 4 MB and a quarter
  of it. SQLite keeps freed pages in the file, so 54 MB would have stayed 54 MB.
- **A5. A copied chat takes its index along.** The copy has the same attachments and had no
  index until `/reindex`. An index still being built was not copied, since half of one would
  have looked whole; since §8 it is, and is finished in the copy as well.
- **A6. Removing a file stops its indexing.** The rows used to go on being written for a file no
  longer there, for minutes on a processor.

- **A7. A removal spares what has not landed.** An attachment a running turn made is indexed
  before its chat lists it. A removal of another file used to delete what was written of it;
  now that would have stopped its indexing.

## 6. What is not here

- **Sharing with the knowledge base.** `fragments` has nothing of attachments in it, so
  `/rag add` could link to it too.
- **Finishing an index the application was closed on.** Its rows were taken for the whole file,
  as before. Done since: §8.

## 7. What came of it

**The move**, on copies:

| Database | Before | After | The first start |
| --- | --- | --- | --- |
| the development machine's, 1282 rows | 54.0 MB | 7.1 MB | 1.0 s |
| the same multiplied, 11 538 rows in 108 chats | 475 MB | 54 MB | 9.3 s |

Debug builds, on a network disk. Every later start pays under a millisecond. The application
says nothing while it moves the index, as it says nothing of its other migrations.

**The answers are the same.** 300 searches over the real database, old and new: the five nearest
were the same set in 296, against the old answer with its repeats taken out. In the other four
the distances differ by at most 0.022, the noise of §2. Before, repeats held 146 of the 1500
places.

**Live: GO**, `bge-m3` on the processor and Gemma 4 31B through OpenRouter
(`a_file_in_a_second_chat_is_searchable_at_once_live`): the first chat's index took 21.1 s, the
second's 0.45 s with all 7 fragments stored already; the first chat was deleted, and the model
found the place in the second with one `attachment_search`. `attachment_search_e2e_live` is green.

**The application itself**, in a terminal on a copy of the real data: a file of 55 fragments that
two chats held was attached to a new one and searchable in half a second, with not one fragment
added. 0.32.3 then opened the same database and left it whole.

## 8. An index left part-way

The same day (`fix/interrupted-attachment-index`). **Reproduced** on an empty data root: the
application was killed at 16 fragments of 344. The next start said nothing, the index stayed at
16, `attachment_search` covered the beginning of the file and did not say so, and `/reindex`
answered "vectors rebuilt: 0". Nothing recorded how many fragments there should have been, and
every question was "has it any?".

**What the owner decided** (2027-01-01):

| Fork | Decided |
| --- | --- |
| Who finishes it | **The application, by itself**, when the embedder is ready. The person has asked for this file to be indexed already |
| Which chats | **All of them**, one file at a time, the open chat's first. A follow-up and a message from the phone search chats nobody has open |
| Files attached with no embedder, which have no index at all | **Not touched**: `/reindex`, as before. The first embedder a person sets up, a paid one perhaps, must not start on everything they ever attached |

**How it works.**

- `attachment_index.total` is the number of fragments the file was cut into, written before the
  first of them. The index is whole when it has that many. The table had been in no release, so
  the column is simply part of it.
- **The embedder becoming ready** is what starts the work: the start of the application, a
  change of the settings, a server that came back. What is stored is linked and only the rest is
  embedded (§4), so a restart costs what was not done.
- **The search says what it did not see**: "its search index is not finished — it holds 16 of 344
  fragments", beside the line for an index being built, and it waits for the second only.
- **`/reindex`** builds what is missing and finishes what is not whole, and passes by what is
  being built at that moment.

**The agent's forks.**

- **B1. An index of 0.32 is measured once.** It came without a number. Its file is cut again, with
  no embedder, and compared: a part of the fragments and nothing else means it was interrupted.
  All 23 on the development machine were whole, to the fragment; cutting their texts took 45 ms.
  If the chunking settings have changed since, the fragments differ, nothing can be told, and it
  is taken for whole.
- **B2. Nothing is written in the feed.** The file may be any chat's, and a note goes to the open
  one. The banner shows the progress; what could not be finished, the search says.
- **B3. A file that fails does not stop the others.** The next start tries it again.
- **B4. `/reindex` builds the missing ones after the attachments' re-embedding**, not first. They
  share fragments since §4: built first, they took some out of the queue already counted, and the
  banner ended short of its total.

**What came of it: GO**, the application in a terminal with the real `bge-m3`, on an empty data
root. Killed at 16 fragments of 72 and started again, it showed "fragments 16/72" in the banner
with nothing asked of it, and reached 72 of 72 in 52 seconds; `/reindex` then had nothing to do.
Killed before the first fragment, it did the same from nought.
