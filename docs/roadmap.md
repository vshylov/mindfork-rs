# Roadmap

> What may come next, what is waiting on something outside the repository, and
> what was considered and deliberately left out — with the reason. Finished work
> does not stay here: what was done, why, and what was measured lives in
> [docs/journal/](journal/) (by subsystem) and [docs/history/](history/), and
> [CHANGELOG.md](../CHANGELOG.md) says what each release changed. The
> [closed list](#closed) at the end is an index of pointers, nothing more.

## How to read this file

Every open item is one bullet, tagged with why it is still open:

| Tag | Meaning |
|---|---|
| **idea** | nobody has asked for it yet; ideas are of equal weight, unprioritized |
| **deferred** | designed or measured, and consciously put off — the bullet says what would bring it back |
| **blocked** | waits on something outside this repository: an upstream release, an approval, a plan |
| **on demand** | small and understood; built the day someone hits the wall |

A track (multi-stage work with a design doc) sits here only while it is open.
When it finishes it moves to [Closed](#closed) as one line, and whatever it left
open stays above as bullets of its own — a finished track's leftovers are where
most new items come from. An item that was measured and turned down goes to
[Decided against](#decided-against), so that it is not re-proposed without new
evidence. Adding or closing an item is part of every task's documentation step
([AGENTS.md §4](../AGENTS.md)).

## Most valuable next

The last two code tracks — small windows, and the reasoning effort a model
does not have — closed on 2026-09-30 and 2026-10-01 and ship together in
0.14.0 ([Closed](#closed)); what the first left is listed in its research's
§9.4, and the second left nothing open. Before them, the OpenRouter mode
shipped whole in 0.13.0; what it left on demand is under *Engine and
providers* below.

The tracks this section carried before — the first public release, images,
retry/backoff, the prompt-caching measurement, the attachment birth turn,
colour modes with user themes, the OpenRouter mode, small windows, the
effort tiers and Fabula — have all closed
([Closed](#closed)); the lists below are an idea bank of equal weight.

## Open

### Engine and providers

- **The turn's own thoughts on the OpenAI-compatible wire** — **idea**, measured once.
  A round's thoughts go back to Anthropic and Responses with its tool calls
  (`ThinkingBlock`), but on the OpenAI-compatible wire as nothing, so a llama.cpp model
  sees its earlier rounds this turn with an empty think block. On the one Qwen 3.6
  request where it mattered, carrying them as `reasoning_content` took empty answers
  from 5 in 100 to 0 in 100 (p ≈ 0.03). A change to every request after a turn's
  first tool round — context spent, and each template's handling (Gemma's, gpt-oss's
  analysis channel) to measure, with the A/B the research used
  ([empty-round-after-tools.md](research/empty-round-after-tools.md) §6). Qwen 3.8's
  template is built for it: llama.cpp starts it saying the template "supports preserving
  reasoning" (2026-10-11).
- **What the local-servers track left** — **idea**, each small
  ([local-servers.md](research/local-servers.md) §6): the settings' model list
  offers the chat slot LM Studio's embedding models too, which `/api/v1/models`
  could leave out — it says which they are; an input convention for nomic's `search_query:` /
  `search_document:`, measured against no prefix; the overflow message's "Run
  /compact" when the last message alone does not fit, where folding the rest
  cannot help — on every server.
- **Provider bridges — what remains.** The "any OpenAI-compatible endpoint"
  pattern (external + LiteLLM/OpenRouter) is documented in install.md §3,
  with the key such a gateway needs ([external-api-key.md](history/external-api-key.md))
  and the model name it routes on ([external-model-name.md](research/external-model-name.md));
  the OpenRouter review is closed. Left:
  - **on demand** — a **managed custom command**: the supervisor launching an
    arbitrary sidecar proxy ([plugin-system.md §6](research/plugin-system.md)).
  - **on demand** — **`input_type` on the gateway's embeddings**: a field for
    query-versus-document that two of eight measured models honour; the
    prefixes the app has cover the rest
    ([openrouter-mode.md §4.3](research/openrouter-mode.md), F8). The rest of
    "embeddings through a gateway" is closed by the mode's second stage.
  - **on demand** — **a part of a video through the gateway.** It carries no
    segment bounds — four spellings tried — so the whole video is read and
    charged and the part is named in words; Google's own API cuts the part and
    charges for it. To be looked at again when the gateway carries them
    ([openrouter-mode.md §4.5, §14](research/openrouter-mode.md)).
  - **on demand** — **OpenRouter's own request knobs** (`provider` routing, the
    `models` fallback, `transforms`, attribution headers, `usage.cost`) —
    deliberately not exposed
    ([openrouter-external.md §6](research/openrouter-external.md)). `provider`
    routing is the one with a measured use: a routed provider that misses its
    model's tool template, whose special tokens then end the turn as reply text
    (§8.1 there). Where each would go in a mode of its own:
    [openrouter-mode.md](research/openrouter-mode.md), F5 and F11.
  - **deferred** — **xAI's server-side Live Search / X Search**, and the
    Responses route as the cheap way to xAI-only features
    ([grok-xai-provider.md §5](research/grok-xai-provider.md), F1 and F6).
- **An embedder context setting** — **on demand**. The managed embedder's
  context is the hardcoded `DEFAULT_CONTEXT_SIZE` in `supervisor.rs`
  ([cloud-provisioning.md §9](research/cloud-provisioning.md)). Reachable
  since 2026-09-26 as `-c N` in the embedder's *Extra arguments*
  ([managed-extra-args.md](research/managed-extra-args.md)) — the last
  occurrence wins, and upstream has deprecated repeating a flag, so a field of
  its own is still the lasting answer.
- **Raw arguments — leftovers** ([managed-extra-args.md](research/managed-extra-args.md);
  closed 2026-09-26) — **on demand**, each: the refusal table is read from one
  llama.cpp build and a rename upstream quietly turns a refusal into "the last
  occurrence wins" until `the_table_matches_the_binary_live` is run against the
  new build; a `MINDFORK_LLAMA_ARGS` variable for the dev launch, which
  `setup --set` covers today.
- **Configurable health-check cadence** — **on demand**. The monitor's intervals
  (`HEALTHY_POLL` 60 s / `RECHECK_POLL` 5 s), the failure streak (3) and the
  relaunch budget (3 per 5 min; the MCP host keeps its own copy) are constants.
  If a setup appears where they are wrong (a very slow link, a deliberately
  flaky server), they go in the "Model" section next to the engine fields.
- **The batch on the settings screen** — **idea**. The measured prefill
  throughput shown beside the Batch (`-b`) field, and setting the batch for the
  user (F4b) — [slow-prefill-detection.md §7](research/slow-prefill-detection.md).
- **On-the-fly model switching** — **idea**. A quick selector in the chat,
  without a settings-section restart. The settings screen already asks the
  provider what it serves (`Enter` on a model row, 0.10.0,
  [model-picker.md](research/model-picker.md)); the Video model row is not
  covered by it yet.
- **The Gemma stack's slow prefill** — **deferred, one measurement short**.
  ~50 tok/s on b10791 with the projector, against ~2200 tok/s for Qwen on the
  same line; the same model without the projector on a rented L40S prefills at
  ~2 100 tok/s ([parallel-subagents.md §3.7](research/parallel-subagents.md)),
  so it is the projector or the Windows CUDA build, not the model's path. The
  LAN line without `-mm` is the one remaining check.
- **Admission by budget — leftovers** (§8 of
  [admission-by-budget.md](research/admission-by-budget.md); the track is
  closed) — **on demand**, each: the external shape typed, a `pool` field for a
  split server (F4b); a "waiting for room" label on the status chip and the
  transcript row (F6b — the tasks screen already says *waiting* for the app's
  own tasks); `--kv-unified-per-slot` as a managed option (F7b — reachable
  now through *Extra arguments*, without the app knowing the per-slot limit);
  a retry that
  re-enters `acquire` instead of waiting on a timer (the honest fix is the
  estimate); a per-client test of an error object arriving after a text delta,
  for the Anthropic and Gemini in-stream envelopes; the parked-set bound of the
  RAM prompt cache.
- **Retry/backoff — leftovers** ([cloud-retry-backoff.md](research/cloud-retry-backoff.md);
  the track is closed) — **deferred**: the same policy for the **other HTTP
  callers** (F9) — embeddings above all, since `/reindex` re-embeds hundreds of
  chunks and one `429` voids a batch, plus TTS and `youtube_watch`; each has its
  own degradation story, so none is broken, they simply do not recover. And
  **quota-vs-rate `429` discrimination** (F5): a billing-flavoured `429` costs
  two short waits before the body is shown; a marker blacklist in the
  `OVERFLOW_MARKERS` shape would skip them — left out until the wasted seconds
  bite.
- **API keys — storage extensions** (ADR 0008) — **idea**. An OS keychain as an
  additional `scheme`; UI management of other machines' entries ("forget this
  computer"); an explicit cleanup of MCP secrets orphaned by a rename or delete
  — deliberately not collected today (spec §9.6,
  [mcp-server-editor.md](history/mcp-server-editor.md) S4(b)).
- **Provisioning — optional measurements and the wider box** — **on demand**.
  `tools/pod_probe.sh` on an A100/H100 for the JIT (measured on a B200 instead:
  `cuda-13.4` needs a driver at least as new as itself and aborted on 13.2;
  `cuda-12.8` compiles for about 60 s a start, 35 s once cached — an 8.0/9.0
  card is the same mechanism), a network volume's read
  speed, `machine-id` across a stop
  ([cloud-provisioning.md §8](research/cloud-provisioning.md), stage 2); and,
  from its §9, Vulkan in containers, source builds, a CUDA build of our own.

### Context and tokens

- **Prompt caching** — **deferred** (user's decision 2026-08-08; the contracts,
  three live measurements and the decision points are in
  [prompt-caching.md](research/prompt-caching.md)). Caching is automatic on
  llama.cpp, OpenAI and Gemini and opt-in only on Anthropic, which caches
  nothing today. The gain hinges on a stable prefix, and our volatile block
  sits at the end of `system` — measured, a change to it costs the whole
  conversation (llama.cpp 0% vs 99% reuse; OpenAI 0% vs 81%; Anthropic a
  2304-token write per turn vs none). Relocating the block is
  [decided against](#decided-against). Still available and layout-independent:
  Anthropic breakpoints (the head alone is worth ~5k tokens a turn) and
  `prompt_cache_key`. The instrument they need now exists: the token counter
  shows each request's cache share ([cached-tokens.md](research/cached-tokens.md)).
  The promising way to the rest is a **stable observation selection** rather
  than a relocation (§5 F1(e) there) — untested.
  **Re-opened and decided 2026-10-18.** The counter's first
  release check found the prefix missed on most turns, and has since 2026-08-08:
  the section budgets made the top observation always render, and its per-turn
  pick changes (6 of 8 follow-ups). Each miss costs about 9× the prompt on OpenAI
  6.1 and 7–14× the prefill locally (§2.2 there). User's decision: F1 (e1),
  picking by the chat's opening, behind a probe; (e2) on no-go. **Built, probe
  GO**: the prefix holds on 8 of 8 follow-ups. **Anthropic's marks are built**
  (2026-12-30, §9 there): a chat asks for an hour, a run for five minutes. What
  remains: Claude through OpenRouter, whose route caches nothing for it either, and
  `prompt_cache_key`.
- **DeepSeek's API — leftovers** ([deepseek-mode.md](history/deepseek-mode.md);
  the mode of its own is built, both stages, 2026-10-19: the key, the picker, the
  window and the image input from DeepSeek's list, the thinking switch typed from
  the first request, and `/continue` by the beta prefix completion in a
  conversation without tool calls) — **on demand**: `external`'s reading of
  `context_window`, which still waits until the catalogue's "answered" signal is
  split from the gateway's behaviours ([deepseek-api.md](research/deepseek-api.md)
  F3); passing `reasoning_content` back across tool rounds, which DeepSeek's docs
  require and its API does not enforce (deepseek-mode.md §2.5); the balance as a
  key check before `Ready`.
- **History compression — leftovers** ([history-compression.md](research/history-compression.md),
  spec §6.7; the track is closed) — **deferred**: a **semantic index over the
  folded range** — sub-decision S11 chose the full-text index the app already
  keeps and recorded the embedding variant as the answer if a live run ever
  shows lexical misses; **learning the window from the 400 body** (S3) is
  redundant with `/props`, since the body shape that carries `n_ctx` is
  llama.cpp's own. (The estimate's blind spot for `req.tools`, once listed
  here, was found and fixed on 2026-09-09 —
  [roll-usage-calibration.md §2.1](research/roll-usage-calibration.md).)
- **The prompt estimate on gpt-oss** — **on demand**. The estimate counts the tool
  schemas as the JSON the request carries; gpt-oss's harmony template renders them
  far more compactly, so a prose turn with 24 tools counts 0.57 of its estimate
  (Gemma and Qwen: 0.75–1.25) — the safe side, a compaction that comes early.
  `prompt_estimate_e2e_live` stays red on that model until the estimate knows the
  template (*user's decision, 2026-10-10*;
  [e2e-gpt-oss-120b.md](research/e2e-gpt-oss-120b.md) §11).

### Tools and MCP

- **A story's cost: a character's memory window and Anthropic's cache** — **deferred** to the
  Fabula track ([fabula.md](history/fabula.md) §5): G2 on Claude Sonnet 5.5 (PR 9) read 14 million
  prompt tokens with no cache read, and a character's call grew threefold from the first
  chapter to the second, since it carries every reflection it ever wrote. What would bring it
  forward: the long form (M4), or a chapter's price on a cloud model. *The characters are
  gone with the simulation, and Anthropic's cache is read since 2026-12-30
  ([prompt-caching.md](research/prompt-caching.md) §9).*
- **More of a story's writer to choose** — **on demand**
  ([research/story-writer-model.md](research/story-writer-model.md) §5). The writer has a
  model of its own since 2026-12-30, one for every story and on a cloud. Left out by the
  owner's choice: a writer per story or per profile, an external server for it, its
  sampling, and a price beforehand, which would need prices the application does not have.
- **A story writer's craft, one change at a time** — **idea**
  ([research/story-writer-idea.md](research/story-writer-idea.md) §7). To be judged each
  against the engine as it stands, since a writer rewritten whole lost to it 0 to 12: the
  critique naming first what must survive a revision; a talk told in summary where that is
  sharper than its lines, which the prose's rules forbid; fewer gestures on lines of
  dialogue; a chapter's length and an arc's chapters set by the material, not 1,200 to 2,500
  words and two or three chapters; the canon given a narrator, a tone and an ending.
- **What the withheld-image notes leave on Qwen 3.6** — **on demand**. The notes for
  `tools.mcp_images` off were reworded on 2026-10-11 — "You cannot see…", "this is not an
  error, and another call will not change it" — and now hold on Qwen 3.8, Gemma 4 and
  gpt-oss-120b every time measured, and on Qwen 3.6 through a cloud route (20 of 20). On
  the gate's own Qwen 3.6 Q4 at the image smoke's 2048-token cap the model still doubts the
  note as an injected test error and thinks to the cap about one time in four (9 → 5 of
  20). The gate runs Qwen 3.8 now; what would end it on 3.6 is the turn's, not the
  wording's — the thinking budget of a turn that only has to say "I cannot see it"
  ([tools.md](journal/tools.md), "the withheld-image notes hold on Qwen").
- **A background run said to be started and never started, on Qwen 3.6** — **on
  demand**. Asked for a background scene and something to answer now, Qwen 3.6 plans
  the `start_dialogue` call in its thoughts, then writes the reply — "the scene is
  running", at times with a `chat://` address of its own — and stops without the call.
  The descriptions now say only the call starts the run and comes before any text of
  the reply: 9 of 40 → 1 of 20, interleaved; gpt-oss-120b and Gemma 4 never miss it.
  `background_dialogue_e2e_live` stays red on that model now and then. What would end
  it is the app's, not the wording's — e.g. telling the model, in one more round, that
  its reply names a run its turn never started
  ([tools.md](journal/tools.md), "a background run is started by its call").
- **MCP host — groundwork.** The core is done (spec §9.6,
  [ADR 0007](decisions/0007-plugins-mcp-host-import-format.md): double opt-in,
  TOFU pinning, statuses in settings, the server editor); the client is stdio
  and tools-only. Checked against revision 2026-07-28 on 2026-11-29: over stdio
  the reference SDKs still serve our handshake; embedded resources, resource links
  and structured-only results now reach the model, and a server's stderr reason its
  status ([mcp-2026.md](research/mcp-2026.md), stage 1); an edit restarts only the
  server it changed (stage 2, 2026-11-30); a changed catalog holds only the tools that
  changed and names them, and a window shows their old and new text before the
  confirmation (stages 3a–3b, 2026-11-30). **idea**, each, ranked in that document's
  §6: tools grouped by server
  in the profile, with a switch per server and the schemas' token cost;
  `notifications/tools/list_changed` (live re-listing through the pin); the
  server's `instructions` into the system prompt; Streamable HTTP on 2026-07-28 (a
  bearer token first, OAuth later); elicitation as a form; resources and prompts.
  Beyond it: deferred schemas ("tool search") for the context budget with many
  servers; a per-server tool-count ceiling; audio result blocks (images are done —
  [mcp-tool-images.md](research/mcp-tool-images.md)); a WASM sandbox for untrusted
  tools; localization of the client's wire errors (a technical layer today).
- **Concurrent tools — what §8 left** ([concurrent-tools.md](research/concurrent-tools.md),
  [ADR 0012](decisions/0012-concurrent-tool-calls.md); the track is closed) —
  **deferred**: `web_search` in the marked set, after a measured probe of three
  concurrent searches on the keyless chain or per provider (Tavily first; F4
  there); MCP tools on `readOnlyHint` only as a per-server opt-in the user
  types, never the server's word alone (§4.9 there); `youtube_watch` once a
  marked tool with an effect has exercised the effect ordering, `note_recall`
  once the vector backfill leaves the read path or becomes a single flight.
- **Sub-agents and dialogues — leftovers** (the tracks are closed) — **idea**,
  each: notifications across profiles, and a searchable history of runs beyond
  the tasks screen's cap ([background-subagents.md §8](research/background-subagents.md),
  [tasks-screen.md §8](research/tasks-screen.md)); a "stop all" key on the
  tasks screen ([tasks-stop-all.md §7](research/tasks-stop-all.md)); a roll
  that re-plans against the conversation at its retry
  ([silent-preemption.md §8](research/silent-preemption.md)); dialogue
  participants with tools (ADR 0011 F4), `Message.author` as the growth path
  past two participants, the director editing an arbitrary earlier message,
  and a director's pre-brief before the first line — leaning no
  ([two-agent-dialogue.md §8](research/two-agent-dialogue.md),
  [background-dialogues.md §8](research/background-dialogues.md)). Per-speaker
  voices over a dialogue transcript are under Speech; a parent's JSON export
  not carrying its transcripts is under Chats, search and data.
- **Web search — the keyed providers** — **deferred**. Serper and the cloud
  providers' server-side search tools; SearXNG was not adopted and its design
  stays on record ([web-search-keyed-providers.md §7](research/web-search-keyed-providers.md),
  F2).
- **`fetch_url` — tables in rich extraction** — **deferred**. Headings and code
  blocks survive ([fetch-url-fidelity.md](history/fetch-url-fidelity.md));
  tables need a layout decision, Markdown table vs flattened rows. (A persistent
  scratch directory for `python_exec`, once listed here, was met another way:
  files a call saves to `/w/out` stay with the chat and go back in via `files`
  — [sandbox-file-exchange.md](history/sandbox-file-exchange.md); a directory
  shared across calls is out of scope there, §1.1 D4.)
- **A newer Wasmer for the Python sandbox** — **blocked** on a release that carries a
  newer V8. We run its V8 backend, and 7.6.0 embeds the build 7.2.0 has (11.9.7); what
  the releases between fixed is in compilers we do not use, for a download a quarter
  larger. Upstream merged a new V8 on 2026-11-11 and reverted it the next day (2026-12-25,
  [tools.md](journal/tools.md)). Moving the pin also means teaching `sandbox setup` to
  replace an installed `wasmer`: today it asks only whether one is there.
- **Fixed native packages for the sandbox** — **blocked** on the WASIX index. pillow
  11.3 (56 known advisories) and lxml 6.0 (one) are the newest builds it has
  (2026-12-25); so are numpy, pandas and matplotlib, each behind PyPI. An index that
  gains a build is a row in `WHEEL_LOCK`.
- **The sandbox's network: plain `http://` to an off-machine host fails under
  `--net`** while HTTPS works — **deferred**
  ([safe-defaults.md §7](research/safe-defaults.md)).
- **YouTube — leftovers** ([youtube-integration.md](research/youtube-integration.md),
  spec §9.9; both stages are closed) — **deferred**: **cross-chat caching** of
  an expensive watch (R8b) — within one chat a follow-up is free, the result is
  in the history; only a *different* chat re-pays, and `cache.db` is the wrong
  home, being disposable by design; a transcript path that needs **no cloud
  key** (R7) — everything free is PoToken-gated, so this means a paid captions
  vendor or a `yt-dlp` sidecar; **default-model rot** — the default moved from
  `gemini-2.5-flash-lite` (a 404 for new users) to `gemini-3.5-flash`, and
  whatever ships as the default eventually stops existing; the settings picker
  does not cover the Video row yet; **a frame rate** — *Input resolution* is read
  by the 2.5 generation alone, in every spelling (measured 2026-09-30), and what
  the default model does read is `video_metadata.fps`: 66 tokens a frame and 25
  a second for the sound, so half the frames is a third less of a long video.
  Google's own API only — the gateway carries none
  ([openrouter-mode.md §15](research/openrouter-mode.md)).

### Memory, notes and RAG

- **vec0 for notes and observations as their count grows** — **deferred**
  (premature optimization, decision 2026-07). Cosine is brute-force in Rust
  (`db::cosine`, `note_search_semantic`); for tens to hundreds of notes that is
  single-digit ms per `note_recall`, and up to thousands still cheap. vec0 would
  speed up only the **query path**, not the O(n²) consolidation, and needs a
  schema migration for a stable integer rowid (notes have a `TEXT` uuid PK).
  Revisit once the note count actually grows into the thousands; plan ready —
  [notes-vec0.md](notes-vec0.md).
- **Re-chunking attachments after a chunking change** — **deferred**. A model
  change needs no walk over the chats — `/reindex` re-embeds from the chunk
  text the DB already holds — but a change of chunk parameters still would
  ([embedding-model-change-reindex.md](research/embedding-model-change-reindex.md)).
- **The knowledge base on the shared fragments** — **on demand** (the owner's choice,
  2027-01-01, [attachment-index-sharing.md](research/attachment-index-sharing.md) §3, §6).
  A file both attached to a chat and added by `/rag add` is embedded twice. `fragments`
  knows nothing of attachments, so a base could refer to it as a chat does.
- **An attachment's index the application was closed on** — **idea**. The fragments
  written before the exit are taken for the whole file: the search covers a part and
  does not say so, and `/reindex` passes the file by. Recording how many fragments the
  index should have would tell the two apart, and what is stored already would not be
  embedded again.
- **A platform for a companion** — an open track: the owner picked the forks on
  2026-10-21 ([companion-platform.md](research/companion-platform.md) §8) — every
  feature a profile switch, off by default; time and memory first. **Stage 1 built**:
  a dated row on every user message (derived from the timestamps, *Time of
  messages*) and `get_last_user_message_time` reporting the previous message — each
  of three models probed had misread either a three-day gap or a twenty-five-minute
  one, and the rows settled both. **Stage 2 built**: the notes nearest the
  conversation's opening and the three earlier conversations in the prompt (*Notes in
  the prompt*, *Earlier conversations in the prompt*) — relevance alone, since a
  "latest notes" fallback carried the person's news into unrelated answers on five
  models of five (§3.4) — and the notes screen, `/notes`, where the person reads,
  edits and deletes them and sees which ones a conversation carries. **Stage 3,
  first half, built**: follow-ups the companion plans (*Follow-ups*) — it comes back
  to what the person said when the time comes, may stay silent without a trace, and
  is held by quiet hours and a daily cap that are on from the start (§3.5) — and
  the notification that reaches someone not looking (*Notify me*: the terminal's
  escape and bell, a ntfy push). **Stage 4 built**: the research instruments — every
  self-model version kept with its author, `/profile fork` and `mindfork companion
  export|import`, and a persona-drift smoke whose measurement (§3.6) decided F11 (a):
  nothing built against drift, the manual's advice instead. **Stage 5, first half,
  built**: character cards — `mindfork import` reads JSON, PNG and CHARX cards into a
  new profile, its example dialogue a block whose other side is a nameless visitor,
  since with the person's name there one model of five took the examples for its
  shared past (§3.7). **Stage 5, second half, built**: a voice of the profile's
  own, per speech mode, and *Speak replies*, which reads each reply aloud as it
  lands. **Stage 6**: the bridge's ADR (0013) accepted, and **stage B built** — a
  profile reachable from Telegram through a bot of its own, a turn from the phone in a
  seat beside the terminal's, without the dangerous tools; checked on real Telegram
  by the owner; pictures from the phone after it; **stage C built** — voice notes
  heard by a speech-recognition slot of its own, a voice note answered by one. Next:
  Matrix. Twelve candidates in six stages.

### Feed and rendering

- **Syntax grammars — a user overlay and more languages.** 22 grammars are
  vendored ([vendored-syntaxes.md](history/vendored-syntaxes.md)), which covers
  what a model usually tags a block with; the rest of the long tail (Fortran,
  COBOL, Vala, Haxe, …) is one manifest row plus one file each — **on demand**.
  **V** is **blocked** on licensing: its only grammar has none, so the label
  maps to Go. A user dropping a grammar into `data/syntaxes/`, the way external
  locales work, is **deferred** by the same plan (F5): the overlay would parse
  and re-link at runtime, paying back the ~130 ms the build-time dump removes,
  so it needs its own measurement. Unexplored: replacing the base bundle with
  the current `sublimehq/Packages` (198 syntaxes, newer versions of what we
  ship).
- **Horizontal scroll for wide tables** — **idea**, instead of the clip with
  `…`; groundwork from [ADR 0003](decisions/0003-own-markdown-renderer.md).
- **Mermaid — whitelist expansion** — **deferred**. flowchart and sequence
  render ([mermaid-ascii-rendering.md](research/mermaid-ascii-rendering.md));
  stateDiagram, class and er are candidates once their text rendering reads
  well. The upstream groundwork this item used to carry is done: `max_width` as
  a hard budget shipped in `mermaid-text` 0.57.0 (`max_width_strict`, from our
  feature request), and the app keeps its own width check on purpose.
- **Wide glyphs on conhost: the half-background** — **blocked on a ratatui
  release**, and the block has moved. Both issues we filed are fixed on
  upstream `main`: [ratatui#2651](https://github.com/ratatui/ratatui/issues/2651)
  (`last_pos` ignoring a glyph's width, so a write after a wide glyph drifted
  a column) by PR #2721, merged 2026-08-24 for the 0.30.3 milestone, and
  [ratatui#2652](https://github.com/ratatui/ratatui/issues/2652) (the trailing
  cell of a wide glyph never repainted on a style-only change, so the old
  background stayed in its second half; not VS16-specific, `😀` too) by
  PR #2743, merged 2026-09-03. The newest release is still 0.30.2
  (2026-06-19), the one in `Cargo.lock`. Once 0.30.3 ships: bump, re-run the
  byte-level probes on conhost, and remove the workarounds #2651 forced — the
  full redraw on screen switch and popup close, and the VS16 emoji swap in the
  grid (mechanics in `shared::ui` and `widgets::emoji_picker`, whose canary
  test asserts the upstream defect and will fail when the fix arrives).
- **Rendering images in the feed** — **idea**. kitty/sixel/iTerm2, or a
  halfblock renderer over the decoded pixels; today a sent image leaves no mark
  in the message, and the only chips are for images waiting to be sent and on
  a tool's card ([multimodal-images.md §5](research/multimodal-images.md),
  spec §9.10). Image generation would make it worth more
  ([image-generation.md](history/image-generation.md) F8).
- **A question before `/project detach`** — **idea**. It removes the journal of what the
  assistant changed in the project, and with it the way to put a file back on the changes
  screen; the note it leaves does not say so
  ([command-completion.md](research/command-completion.md) §5).
- **`/edit` — leftovers** ([message-edit.md](research/message-edit.md) §8; the
  track is closed) — **idea**: an edit's history to browse and an earlier text
  restored; an edit made from the messenger; a parked tail's message edited where
  it stands (today: switch to it first); every reply under an edited message
  written again (today `Ctrl+R` does the last, `/fork N` the rest).
- **Regeneration with variations** — **idea**. Not just `Ctrl+R`/`/regen` with
  the same request: different sampling, or several response variants generated
  at once. The replaced reply is kept as a variant to return to already (`‹1/2›`,
  the track above).
- **`chat://` addresses — leftovers** ([chat-uri-links.md](research/chat-uri-links.md),
  spec §9.11, §11.3; the track is closed) — **deferred**: message- and
  page-level addresses (`chat://<id>/p3`) — `chat_search` names the page,
  `HistoryView::locate` maps a page back to a message and `OpenChatAt` takes a
  message uuid, so a hit could open exactly where it matched; left out until the
  address format has proved itself without a path component. A back-stack
  deeper than one step — a chain A → B → C steps back to B and no further, the
  shape the search half has always had; a true stack would have to answer what
  an ordinary chat switch does to its *middle*, which nothing has asked for.
  An address split across two rendered rows is styled but not clickable
  (`Ctrl+L` still follows it) — carrying link identity through the wrap is a
  span-metadata problem ratatui gives no room for. Other organs' schemes
  (`note://`, `attachment://`) — until there is a second live consumer.
- **Colour modes and user themes — leftovers** (the track is closed,
  [theme-modes.md](history/theme-modes.md)) — **idea**, apart from the first.
  **A look in Windows Terminal and one Linux terminal**, by the checklist in §8
  of the plan, is what a probe of the console host cannot give, and is still
  owed. Pending that look, from stage 1: the margin a terminal keeps around its
  grid and the cursor's colour, neither of which is a cell the app can paint; a
  softer light canvas. From stage 2 (plan §9.5): a search in the feed for a
  word that emphasis splits finds nothing in the monochrome mode; the hanging
  gutter of thoughts and quotes is the monochrome mode's only — every mode
  could have it. From stage 3 (plan §10.6): a theme file is read at start-up
  only — picking up a change without a restart; a theme for the system mode;
  reading other tools' theme formats; syntax colours of their own.

### Input, keys and the terminal

- **Layout-independent hotkeys on unix beyond Cyrillic** — **blocked on an
  upstream release**. The kitty keyboard protocol carries the answer (the *base
  layout key* of the "report alternate keys" enhancement), but crossterm 0.29
  parses only the shifted alternate and drops it
  ([#968](https://github.com/crossterm-rs/crossterm/issues/968)). The parsing
  + API patch is written, verified on Linux and submitted as
  [crossterm#1074](https://github.com/crossterm-rs/crossterm/pull/1074) — still
  open as of 2026-09-25, and crossterm's last release is 0.29.0 of 2025-04-05,
  so this may sit for a while. Once it ships: bump, push
  `REPORT_ALTERNATE_KEYS` alongside `DISAMBIGUATE_ESCAPE_CODES` in
  `app/runtime/mod.rs`, add the tier-0 branch in `shared/keys.rs` **after** the
  ASCII short-circuit (the AZERTY case in the research) — no call-site changes.
  Windows already works on every layout (stage 1); VTE-family terminals need
  nothing. [layout-independent-hotkeys.md](research/layout-independent-hotkeys.md).
- **Custom key bindings** — **idea**. Every chord is hardcoded and nothing in
  the settings describes one (the M8-era "custom layout" field is gone). No
  longer the answer to a host stealing keys — the typed routes are
  ([command-only-control.md](history/command-only-control.md)) — so this is a
  convenience for power users rather than an accessibility gap.
- **A clipboard for JupyterLab's terminal** — **blocked upstream**. It embeds
  xterm.js *without* `@xterm/addon-clipboard`, so it drops OSC 52
  ([osc52-clipboard.md](history/osc52-clipboard.md)); nothing the app can send
  fixes that. `/export` is the route that works there, and the copy's message
  points at it.
- **`terminal_compat` on legacy conhost** — **deferred**. Whether the switch
  could be detected rather than set is a question with no measurement yet
  ([robustness-and-defaults.md §1](research/robustness-and-defaults.md)).

### Chats, search and data

- **Search in parked branches** — **done** (2026-11-19, two stages;
  [chat-branches.md](research/chat-branches.md) §10). The assistant's:
  `branch_search`, an optional tool beside `branch_read`, off by default, scans
  one conversation's tails with no index. The person's: *Search in parked
  branches*, a setting, off, with which the search by content (`Ctrl+G`,
  `/search`, the chat list's filter) also finds parked messages; a hit opens
  the chat on its line where the branch leaves it and names the branch, and
  switches nothing. **Left as ideas by the same track:** removing a branch; a
  mark of branches on the chat card; a read-only view of a parked branch, so
  that a hit could be read in place without a switch; `Ctrl+F` in a chat
  counting the matches its branches hold.
- **Importing chats exported from ChatGPT, Claude, Gemini, Grok and DeepSeek**
  — **idea**, researched 2026-10-25, forks decided by the owner the same day
  ([cloud-chat-import.md](research/cloud-chat-import.md) §7). The decisions:
  - **Built-in readers** behind `mindfork import`, which recognizes the source
    by content and writes nothing before a preview.
  - **The branch the person last saw**, with the rest counted.
  - **A profile per source**, with `--profile` for any other.
  - **Images inline**, and other files as the chat's files.
  - **Imported chats reflected on** like any other.
  - **No import filters.**
  - **The order:** ChatGPT and Claude first.

  Next is a probe on the owner's exports from all five services. None of the
  five formats is documented, and ChatGPT's changed roughly every two months in
  2026.
- **Merging two copies of the data** — **idea**. `mindfork stats --compare`
  says what each copy holds that the other lacks and deliberately stops there
  (G8, [data-stats.md §5](history/data-stats.md), spec §12.4): a chat file
  names a profile and may own `files/` and `workspace/` directories and an
  attachment index, so carrying one by hand is not a promised path. A `merge`
  would be the track that makes it one — additive only (a chat or note that
  exists on one side), with a diverged chat left for the user. Smaller and
  **on demand**: `stats` pointed at an arbitrary data directory, and per-profile
  breakdowns (§3 there).
- **Folders or tags for chats**, **pinning** important ones at the top of the
  list, **prompt templates / snippets** for frequently used system messages or
  seeds — **idea**, each; none has a field yet.
- **Widening what chat search indexes, and ranking** — **idea**. The index
  covers message text of every role — tool results included, since each is a
  `Tool`-role message, and sub-agent transcripts since 0.9.8 — but not thoughts,
  tool-call arguments or attachments; the index is disposable, so widening it
  costs a rebuild rather than a migration. Ranking is the other open question:
  nothing ranks today, the search screen groups by chat precisely to sidestep
  it, and the research measured trigram's `bm25` as a weak though non-degenerate
  proxy. Both pay twice now: the assistant-facing `chat_search`/`chat_read` pair
  reads the same index and inherits the same limits
  ([cross-chat-search-tool.md](research/cross-chat-search-tool.md), spec §9.11;
  [chat-search-stage2.md](history/chat-search-stage2.md) F3).
- **`cache.db` for chat-list summaries — a lazy orchestrator** — **deferred by
  measurement** (2026-07-30, [chat-content-search.md §9.1](research/chat-content-search.md)).
  The chat list is built by parsing every `chats/*.json` at startup: **36.5 ms
  in release** and ≈ 7 MB resident on the dev corpus (171 chats, 1540 messages,
  14 MB of JSON). The parse feeds `Orchestrator.chats: Vec<Chat>`, which holds
  every chat's full history, so removing it means making the orchestrator
  **lazy** — a multi-stage track through the "sole owner of `Chat`" invariant,
  with one structural obstacle (`search.rs::group_hits`) and a clean way past
  it (store the message's position in the index). Cost and payoff both grow
  linearly: ×10 is ~365 ms and ~70 MB. Revisit at ~1000 chats, or a release
  parse over ~300 ms. A cloud-history import would cross that line at once:
  one ChatGPT account of 2,808 conversations is 155 MB of JSON
  ([cloud-chat-import.md](research/cloud-chat-import.md) §5, F9).
- **`/export json` carries no tool calls and no sub-agent transcripts** —
  **deferred**. The `mindfork-import` v1 document has no place for them; every
  such export says so, and `md` keeps everything
  ([chat-export-file.md](history/chat-export-file.md)).
- **`MINDFORK_BACKUP_PASSWORD`** for scripted or CI backups — **deferred** (F7
  of [backup-password.md](history/backup-password.md)): trivial to add, left
  out so there is one fewer place a password can come from.

### Speech

- **Message playback (TTS) — groundwork.** The `/tts` stage shipped on
  2026-07-23 (OpenAI `gpt-4o-mini-tts`, Gemini and any OpenAI-compatible server;
  the Markdown speech extractor, the `rodio` player, a "Playback" tab —
  [tts.md §13](research/tts.md), [ADR 0009](decisions/0009-tts-speech-synthesis.md)).
  **idea**, each: a **local engine** (vosk-tts with a Russian frontend of our
  own, a managed sidecar `mindfork tts setup` on the ADR 0005 pattern — for an
  offline audience; ElevenLabs/Azure skipped, they need their own signup);
  stitching chunks across speech-block boundaries; SSE streaming within a
  chunk; an audio cache; voice selection by message language (today by role);
  native Gemini multi-speaker (one request, several voices — today two
  requests, which works on every provider) and per-speaker voices over a
  dialogue transcript; OS TTS.
- **Voice input (STT)** — **half built**: a speech-recognition slot exists
  (Settings → Model/server → *Recognition*, ADR 0013 stage C) and hears voice notes
  from the messenger. Speaking into the terminal — a key that records from the
  microphone (`cpal`, which `rodio` already pulls in) — is the half left
  (research companion-platform.md C7 (b)).

### Localization

- **Hot-reload of external locales** — **deferred**. Editing
  `data/locales/*.json` applies on restart (the registry is `&'static`-leaked,
  a repeat `init` is ignored); reloading live needs a different ownership model
  ([i18n-external-locales.md](history/i18n-external-locales.md)).

### First run, setup and distribution

- **A first-run wizard in the TUI** — **idea**, a track of its own: provider →
  key → model, with `mindfork setup` as what it would call
  ([public-release-readiness.md §3.4](research/public-release-readiness.md)
  F2(b), [cloud-provisioning.md §9](research/cloud-provisioning.md)).
- **Windows code signing** — **blocked on reputation**. Designed end to end
  ([code-signing.md](research/code-signing.md): SignPath Foundation, the
  metadata fixed in stages 2–5, the site's policy pages), and the site's policy
  page says "not signed yet". The application (stage 7) is gated on SignPath's
  mandatory *Reputation* field, not on our readiness — the order decided on
  2026-09-02 (F2 there) is public repository → a public release → an article →
  stars, downloads and discussion accumulate → apply; weeks, not days. Stage 8
  is then the two signing requests in `release.yml`. The site's IP allowlist
  (stage 6) came off on the day of the first public release, so nothing on our
  side stands before the application. Countable places that feed the field:
  crates.io (done), an AUR package and a winget manifest — the next two items.
- **winget manifest** — **deferred**: pointing at the portable zip until the
  setup executable is signed ([installers.md §5.4](history/installers.md)).
- **AUR `mindfork-rs-bin`** — **blocked on the AUR's registration**, closed
  since before 2026-10-04 ([package-managers.md §4](research/package-managers.md)):
  the package is built and checked by every release (`aur.yml`) and stops short of
  the push; an account, a key in `AUR_SSH_PRIVATE_KEY` and one dispatch publish it,
  and the user-facing docs gain the line then.
  A source package (`mindfork-rs`, built with cargo) — **on demand**.
- **A Scoop manifest** — **done** (2026-10-03): `vshylov/scoop-bucket`, updated by
  its Excavator. ScoopInstaller's Extras — **deferred** until the project meets
  its notability bar.
- **macOS** — **a preview in 0.15.0** ([macos.md](research/macos.md)): Apple
  Silicon only; stage 1 (stored secrets, the single-instance lock, a symlinked
  binary, the keys, macOS in CI) and stage 2 (the release's `aarch64-macos`
  archive, `install.sh` on a Mac, the `vshylov/homebrew-tap` tap) shipped.
  Stage 3, a day on a rented Mac (AWS `mac-m4.metal`, macOS 26 and 15), done
  on 2026-10-07 (macos.md §14); every finding of it is closed (§14.7), and
  0.18.0 carries the fixes. **Open:** the call for testers, deferred (the owner,
  2026-10-08); signing and notarization on demand (fork F4).
- **MSI for GPO/Intune** — **on demand**.
- **GPG signing of the Linux packages** — **idea**
  ([code-signing.md §6.4](research/code-signing.md), out of scope there).
- **Auto-update** — **idea**: self-update, musl-static and Linux arm64 builds
  (the matrix is x86_64 glibc Linux, Windows and Apple Silicon macOS;
  `install.sh` refuses anything else), a "new version is available" notice in
  the TUI. Two things to know
  first: [PRIVACY.md](../PRIVACY.md) promises no update check and no version
  ping, so a notice changes the policy; and on Linux re-running `install.sh`
  already upgrades in place. Groundwork from
  [release-engineering.md §5](history/release-engineering.md).
- **docs.rs shows no documentation** — **deferred**. The crate has no library
  target; the `documentation` field points at the manual, which is what the
  crates.io page links.
- **Small windows** — **done** (2026-09-30, three stages; 0.14.0): a window below
  what the frame in front needs gets a notice instead of a frame with parts
  missing, a question is asked whole or not at all, the chat sheds its chrome
  in a fixed order down to three rows, and a screen's footer takes a third of
  the window at most (spec §11.1.1,
  [small-terminal.md](research/small-terminal.md); this also closed the
  audit's "terminal too small" message). What the track leaves is listed in
  the research's §9.4.
- **Small things from the public-release audit** — **on demand**
  ([public-release-readiness.md §2.4](research/public-release-readiness.md),
  "nice to have"): a port-in-use
  diagnosis for the managed server (only `setup --verify` refuses a busy port
  today); per-release debuginfo; the commit hash in `--version`; a demo
  recording (now generated from code by every release,
  [demo-reel.md](research/demo-reel.md)); `linguist-vendored` for the vendored grammars; a warning that
  restoring a stranger's backup restores its MCP commands; MCP stdout lines read
  unbounded; the site's CSP header and the Download button's contrast;
  `generation.rs`'s size as a contributor barrier.

### Website

- **An interactive demo in the browser** — an open track; the route is the
  owner's (2026-11-10): the release's own binary, built for 32-bit x86, in an
  emulator in the visitor's tab — nothing changes in the application and the
  site stays static. Stage 1, the probe, is built and measured: 21.5 MB on a
  click, the first frame about 4 s later on a 50 Mbit/s line, a typed character
  12 ms after its key — and **GO** from the owner in Chrome, Firefox and Edge.
  Stage 2 is built: the guest is Alpine's pinned kernel and an initramfs
  written here, the page's terminal takes the window's size, the licence list is
  a manifest read out of the files themselves, and `release.yml` builds the whole
  as one asset, `mindfork-webdemo.tar` — its steps tried on pull requests by
  `web-demo.yml`; rehearsed on `v0.25.0-rc1`, **GO**. Stage 3 is built: the
  page at `/try/` in the site's own templates and styles, the deploy taking the
  asset from the newest release that carries one. **Live since 0.26.0**
  (2026-11-11): [mindfork.io/try/](https://mindfork.io/try/) runs that release's
  demo. The owner's run in Chrome is done and what it found is fixed. Left:
  Firefox and Safari on the site's page, the application's light theme in the
  terminal, a Russian page
  ([web-demo.md §12–§14](research/web-demo.md)).
- **A Russian version of the site** — **deferred**, on F4's own terms
  ([mindfork-io-website.md §8](research/mindfork-io-website.md), S4).
- **CloudFront's flat-rate plan with WAF** — **deferred** until traffic asks
  for it (§3.2 and §7 F1(b) there).

### Testing, CI and quality

- **Live `#[ignore]` smokes in CI.** The llama.cpp set runs on the rented gate
  by hand ([remote-e2e-hf.md](history/remote-e2e-hf.md)); a scheduled run is
  [decided against](#decided-against). **blocked** — the cloud-key smokes need
  their own credentials, which no workflow holds; the Python-sandbox and
  managed-server smokes need local assets and a child process of our own, so
  they cannot run remotely at all.
- **Remote gate: chat-free runs** — **on demand**. `run` always creates the
  L40S chat endpoint, even for a filter that only exercises the embedders
  (~$0.10 wasted per such iteration); the probe has `--embed-only`, the runner
  has `--no-embed` but no `--no-chat`. Minor — the full gate always needs chat.
- **Off `chrono`, which is unmaintained** — **deferred**. RustSec declared it
  unmaintained on 2026-11-20 (RUSTSEC-2026-0543, no safe upgrade), and `deny.toml`
  ignores the advisory with that reason, as it does ttf-parser's. It is not a small
  swap: every stored timestamp is a `DateTime<Utc>` through chrono's serde, in some
  130 files, and `mermaid-text` depends on it too. Moving to `jiff` or `time` means
  showing that the timestamps in settings, chats and the database read the same both
  ways, and what an older release makes of what the new one writes (AGENTS.md §6's
  rubric). What would bring it forward: a vulnerability advisory against chrono, or
  a build that breaks on it.
- **Hot-path benchmarks** — **idea**. Feed rendering (markdown + syntect
  cache), line wrapping, brute-force memory cosine — a performance regression
  detector; there is no `benches/` yet.
- **SonarQube Cloud — leftovers** — **deferred**. The gate is blocking
  (2026-08-05) and runs the custom "Sonar way without new-code coverage"
  (2026-08-06); the badge landed on 2026-09-19, once the project was public.
  Folding the coverage run into the Linux `test` job would buy wall clock only
  once `sonar` is on the critical path — measured, its median is ~4 min against
  the Windows job's ~6 (down from 19 before the fixture work). Also unreviewed:
  the project's **New Code definition**, which scopes the issue and duplication
  checks.
- **Coverage is measured but not enforced** — **deferred**. Dropping
  `new_coverage` from the gate closed a structural false alarm, at the price
  that a genuinely untested new feature can pass. Two things would restore
  enforcement without the false alarm, neither cheap enough to do on spec:
  running the `#[ignore]` live suite under instrumentation (it needs a real
  engine, so the honest home is the remote runner, not every PR), and a
  coverage view that separates "untestable here" from "untested" instead of
  folding both into one percentage.

## Decided against

Measured or reasoned through, and turned down. Each line says what would reopen
it; re-proposing one without that repeats a day of work whose answer is written
down.

- **The cache write on the status bar** (2026-10-18, fork F7 of
  [cached-tokens.md §9.3](research/cached-tokens.md)). `cache 0%` already says a
  miss; a write that is billed was measured only on OpenAI's 5.6+ (every gateway
  route wrote 0, xAI reports none, and vLLM's write is a local one that costs
  nothing); and the bar sheds chips on a narrow window. The figure stays in the log's `round usage` line. Reopen if a
  provider bills writes that the read share does not reveal.

- **A semantic index over the attached project** (2026-08-21, fork F4 of the
  code workspace, [code-workspace.md §7.9](history/code-workspace.md)). A probe
  indexed this repository and answered eight user-vocabulary questions beside
  `code_grep`; across 48 turns per arm the index could not be shown to improve
  correctness or reduce rounds, and the sign of the difference depended on how
  an unusable turn was counted. Not "never" — **not on this evidence**. Reopens
  with a judge-graded measurement at n≈80 per arm instead of a keyword grader,
  or a corpus with sparse comments, where `code_grep` has far less to match on.
- **Moving the volatile self-model block after the conversation** — the change
  the prompt-caching numbers argue for (2026-08-08, standing since 2026-07-03;
  [prompt-caching.md](research/prompt-caching.md)). Many models read data
  appended to a *user* message as part of the user's request, and that
  behavioural risk in the self-model track outweighs a bounded token saving.
  What stays possible without it is the "Prompt caching" item above.
- **`cargo-nextest`** (2026-08-05, measured). Slower than `cargo test` on
  Windows — 46.3 s against 37.4 s at full parallelism, 52.3 s against 45.4 s at
  the runner's four threads — because the crate's tests (1833 at the time) live
  in one executable and nextest runs each in its own process, which Windows
  charges for; it does nothing about compilation, the larger half of the Windows
  job, and its `--partition` sharding multiplies the compile cost that the cache
  warming had just bought back. Revisit only if the crate is ever split, or the
  suite grows enough that sharding beats a warm single build.
- **A scheduled live run of the `#[ignore]` suite** (R5a,
  [remote-e2e-hf.md](history/remote-e2e-hf.md)). Every run costs ~$1, and the
  non-hermetic smokes would flake unattended — which is how a nightly gate stops
  being read. The gate runs by hand, before the PR that needs it.
- **In-feed search on `/`** ([in-feed-search.md](history/in-feed-search.md)).
  Unimplementable: the chat's input box is always focused and `/` in an empty
  box is exactly how a command starts, so gating on empty input does not rescue
  it. `Ctrl+F` is the key.
- **Threading source ranges through the renderer**, so in-feed search would
  also match text the renderer transformed (fork S3(c), rejected 2026-07-30,
  [in-feed-search.md §5](history/in-feed-search.md)). Measured: 65 words of
  186 805 (0.035%), all LaTeX command names, mermaid syntax and markup tokens.
- **Narrowing the tool profile to the one tool under test in the compliance
  probes** ([lessons.md §9](lessons.md)). It looked like the "remove the
  alternative" rule and measured 7 failures in 20; the fix was the probes'
  wording (0 in 20 on both model families).
- **Echoing `reasoning_details` back to a gateway**
  ([openrouter-external.md](research/openrouter-external.md)). Measured: a
  garbage signature is a `400` through the gateway and direct, and sending no
  blocks never is — there is nothing to build.
- **A model download stream of our own** (fork F4 of the provisioning track,
  closed 2026-09-22, [cloud-provisioning.md](research/cloud-provisioning.md)).
  `hf download` brings a 34 GB pair in minutes where a `curl` of the `resolve`
  link took hours; a stream of ours would be that stream. install.md §3.4
  documents the command instead.
- **An outer encrypted container for backups** (ChaCha20-Poly1305 + Argon2id;
  fork F1 of [backup-password.md](history/backup-password.md)). It would hide
  the archive's file names and sizes and replace the zip format's fixed
  PBKDF2-HMAC-SHA1/1000, at the price of opening the archive in 7-Zip by hand.
  Reopens only if someone needs to hide *which* chats exist rather than what is
  in them.
- **Localized CLI subcommand and flag names.** Part of the protocol —
  translating `backup` into the interface language is bad practice, especially
  with an English source. Likewise **grammar-aware pluralization**: the plain
  `tf` is number-neutral by design, and real grammar is only needed on axis B
  if a language with complex plurals shows up.
- **`Retry-After` as an HTTP-date** — read as "no hint": no provider we speak
  to sends that form, so parsing it would be code with no caller
  ([cloud-retry-backoff.md](research/cloud-retry-backoff.md)).

## Closed

An index, newest first — one line per track, with the release that shipped it
and where its story is told. What a track left open is a bullet above, under
its area.

- **A chat's file read in the feed and saved to disk, and a story as one text** —
  unreleased (2026-12-17): `/file view`, `/file save`, `/story view`, `/story save`, the
  forks the owner's. Left out: other formats than markdown (`.docx`, `.epub`), and a path
  with `~`. [file-view-and-story-text.md](research/file-view-and-story-text.md).
- **Editing a message in place (`/edit N`)** — unreleased (2026-12-15), one stage.
  The owner's idea of 2026-11-18: a message's text, the person's or a reply's, is
  corrected where it stands, nothing under it removed and no branch made. The input
  box becomes the message's editor — the box being typed in set aside whole, with
  its undo history, the owner's condition; `↑` in an empty box edits the last
  message. Live GO, Gemma 4 31B and Gemini 3.8 Flash
  ([message-edit.md](research/message-edit.md),
  [journal/ui-input.md](journal/ui-input.md)).

- **Branches inside a chat** — unreleased (2026-11-19), research and four stages. A
  fork at a chosen message as a tree inside the chat: the chat stays a line, with
  the tails that left it kept beside it. Messages are numbered on their headers,
  `/fork N` forks at one and `/branch` switches; `Ctrl+R` and `Ctrl+E` keep what
  they cut — a regenerated reply is a variant of its message, an exchange taken
  back a branch to return to; and an optional tool, `branch_read`, lets the
  assistant read a branch when asked, with a read of a line saying that branches
  stand beside it; a second, `branch_search`, finds the branch that says a word,
  and a setting lets the person's own search find what is in a branch.
  Live GO on every stage
  ([chat-branches.md](research/chat-branches.md),
  [ADR 0015](decisions/0015-chat-branches.md),
  [journal/storage.md](journal/storage.md), [journal/tools.md](journal/tools.md)).

- **One block folded, part of a chat copied** — unreleased (2026-11-15), research and
  two stages: what the roadmap's per-message collapse and copy had left once the
  mouse track was done. A click on a block's pill folds the thoughts, a tool card or
  the summary alone, kept in the chat as exceptions a whole-feed toggle forgets;
  `/copy first|last [N]` copies part of a conversation, and every copy labels a reply
  once ([block-fold-and-partial-copy.md](research/block-fold-and-partial-copy.md),
  [journal/ui-feed.md](journal/ui-feed.md), [journal/ui-input.md](journal/ui-input.md)).
- **The app's own mouse** — unreleased (2026-11-15), research and stages 1–3c: the
  selection half of the per-message collapse and copy. Capture is always on and
  `Ctrl+W` is gone; the feed has a selection of its own, copied as drawn; `Ctrl+C`
  and `Ctrl+X` work in every field; the wheel and clicks work on every screen;
  read-only text selects its visible cells
  ([mouse-always-captured.md](research/mouse-always-captured.md),
  [journal/ui-input.md](journal/ui-input.md)).
- **Where a fact about the person goes — notes or observations** — unreleased
  (2026-11-14), a design, a probe and two stages. On a live profile 7 of 10 facts
  about the person had been written as the companion's own observations: the
  self-model's protocol routed them there and never named `note_save`. One test
  question now decides — would it still be true if the companion did not exist? —
  with the route to the note tools added only when a turn offers them; the write
  gates look across kinds, a merge with a note is a note, and notes name the person.
  Facts kept out of observations 2/18 → 18/18 (Gemma 4 31B), 13/18 → 18/18
  (Gemini); live GO on both through the cloud. Facts filed as observations before it
  stay where they are, by decision ([memory-routing.md](history/memory-routing.md),
  [notes.md](journal/notes.md)).
- **A name for a pasted image** — unreleased (2026-11-08), research and two pull
  requests. A picture file copied in a file manager is pasted, and over SSH the
  refusal names the distance; with Settings → Images → *Name pasted images* on (off
  by default), the chat's own engine names a pasted picture `clipboard/<slug>.png`,
  a send waits for the name up to 10 s, `/image paste <name>` names it by hand, and
  every pasted name is unique in its chat. Live GO on Gemma 4 E2B and 31B and on
  Claude Haiku 5.5 through OpenRouter. What it left — the clipboard on Wayland — was
  measured and turned on the next day: arboard's `wayland-data-control`
  ([pasted-image-names.md](research/pasted-image-names.md) §3.3,
  [ui-input.md](journal/ui-input.md)).
- **Fabula, a story engine used from the chat** — unreleased (2026-11-08), sixteen
  pull requests: a story composed with the person and written chapter by chapter in the
  background, every answer the person's own words. Its simulation — characters, a World
  Master, an Author picking among branches, reviewers — lost to one writer in one session
  in M3's blind judging by three models: F won 3 of 36 pairs against that writer and 3
  against A1, and A1 won 5 of 36 against it. By the decision rule the track stopped: the
  long form was not built, the story tools run that writer, behind `tools.story` and off,
  and the simulation is removed (tag `fabula/f-final`). The hidden runner and the judging
  stay for a later comparison. [fabula.md](history/fabula.md) §4, §6 T25–T28.

- **Image generation by cloud models** — unreleased (2026-10-30), a probe and three
  stages, every fork the owner's: a slot of its own (OpenAI by default, Gemini, the
  OpenRouter gateway, xAI), off until turned on; `image_generate` with editing, the
  original a `generated` chat file (chats 6 → 7), a ceiling per turn and a stop
  after a refusal; a picture drawn from Telegram back to the phone as a photo; the
  gateway's picture models in the picker; `/image generate` for the person. Live GO
  on every provider and on Gemma 4 and Qwen 3.8. Local generation is out of scope,
  the owner's decision; pixels in the feed is its own idea, under *Feed and
  rendering*. [image-generation.md](history/image-generation.md) §11–§14.

- **Gemma 4's JSON after a tool's picture** — unreleased (2026-10-29): on
  llama.cpp a picture inside a tool result — a chart, a screenshot — turned Gemma
  4's replies to English requests into `{"action": …, "action_input": …}`; every
  OpenAI-compatible endpoint now gets a tool's pictures re-homed into a user
  message behind a language-free `tool → name:` label (17 of 21 → 0 of 21).
  Found by the image-generation probe:
  [image-generation.md](history/image-generation.md) §11.3, §11.5.

- **The self-model's observations: their room, a floor, their header** —
  unreleased (2026-10-18), three pull requests: a stored `prompt_cap` of 1200
  raised to 4000; the section's room counting the labels and shared among the
  picks, all three of which now show on a mature profile; a 0.50 floor on the
  lead, under which a chat takes the latest observations, with a header per arm.
  [self-model-observations.md](history/self-model-observations.md).
- **The cache share in the token counter** — 0.19.0 (2026-10-18): every
  wire's cache read reaches the bar as `cache 99%`, a miss as `0%`; Gemini's
  omitted zero read as one, Anthropic's prompt summed whole; a probe first,
  then a live GO on every wire. [cached-tokens.md](research/cached-tokens.md).
- **Local servers** — 0.17.0 (2026-10-06), two stages: LM Studio run live and
  known by name — its window read, its silent cut of a conversation's middle
  told, each note in its server's words; then the engineless chat offering a
  local Ollama or LM Studio, with its embedder, and `/local`.
  [local-servers.md](research/local-servers.md).
- **A prompt the server cut** — 0.16.1 (2026-10-06): Ollama's two silent cuts
  measured, each round of an external server judged against a lower bound of
  what it held, a cut turn folded even with no window known and said once.
  [prompt-cut-detection.md](research/prompt-cut-detection.md).
- **Ollama's window** — 0.16.0 (2026-10-05): the README's recipe run live, the
  slow-prefill note kept to a llama-server, the window read from `/api/ps`
  after the first turn, a window too small for the conversation said once.
  [ollama-window.md](research/ollama-window.md).
- **The animated demo** — 0.15.0 (2026-10-05), three stages: a turn played
  through the runtime's own path and drawn to GIF and WebP by
  `tools/demo_reel.py`; every release draws it, in a dark and a light look and
  in Russian, and mindfork.io plays it. [demo-reel.md](research/demo-reel.md).
- **A reasoning effort a model does not have** — 0.14.0 (2026-10-02), two
  stages and four fixes beside them: a refused effort is asked once more as
  the nearest the model lists, and remembered; `max` is the scale's top, real
  on OpenAI and Claude, `xhigh` on Grok, `high` on Gemini; Grok's efforts are
  read from xAI's own list; the Claude 4.5 generation thinks within a budget.
  `max` is a stored value, so `settings.json` and the chat files went 4 → 5.
  [effort-tiers.md](research/effort-tiers.md), spec §8.1, §12.2.
- **Small windows** — 0.14.0 (2026-10-02), three stages: a notice below what
  the frame in front needs, the chat shedding its chrome down to 20×3, a
  screen's footer held to a third of the window — and the titles, tabs and
  the cursor a narrow window used to get wrong.
  [small-terminal.md](research/small-terminal.md), spec §11.1.1.
- **OpenRouter as a provider of its own** — 0.13.0 (2026-09-30), four stages: `openrouter`
  is a mode beside `external` in chat and impersonation — one key, the
  gateway's dialect, the key checked before the first message, a model list
  with the window and the price; embeddings, whose batch cap and retry became
  every embedder's; speech, with the audio format settled per model, and a
  player that no longer trusts a streamed clip's first frame; and a YouTube
  video, where an answer that counted no video tokens is an error.
  [openrouter-mode.md](research/openrouter-mode.md), spec §3.4, §9.9, §11.6, §11.9.
- **Colour modes and user themes** — 0.12.0 (2026-09-28), three stages:
  the *full* mode, where the app paints its own canvas and the built-in `dark`
  and `light` are held to contrast floors; the *monochrome* mode, with
  `NO_COLOR` starting the app in it; and themes of the user's own,
  `data/themes/<name>.json`, fitted to the same floors (`mindfork themes
  export|check`). Was "a theme from a color configuration".
  [theme-modes.md](history/theme-modes.md), spec §11.6.
- **An attachment in its birth turn** — 0.11.2 (2026-09-26), two stages:
  a fetched page no longer promises a search it cannot have and a cut says where
  it ends (ceiling 1 000 000), then its index starts at the end of the round and a
  search waits for it — the birth turn finds §17.5 of the spec with one search.
  [attachment-birth-turn.md](research/attachment-birth-turn.md), spec §9.3.1, §9.7.
- **Raw `llama-server` arguments in managed settings** — 0.11.2
  (2026-09-26): an *Extra arguments* field in each managed section, the
  flags that break the app or arm the server refused, the child's `LLAMA_*`
  side door closed, and a refused launch said in llama.cpp's words.
  [managed-extra-args.md](research/managed-extra-args.md), spec §3.4.
- **One command from a bare GPU box to a chat** — 0.11.0–0.11.1 (2026-09-21/22):
  `mindfork setup`, `install.sh` as an attested release asset, and the README's
  line run on a RunPod pod end to end (`ready in 4 s — context 131072`).
  [cloud-provisioning.md](research/cloud-provisioning.md), install.md §1,
  §3.3–§3.4.
- **`mindfork stats` and `--compare`** — 0.10.2 (2026-09-20): a read-only
  summary of the live data or a backup archive, and a comparison by message
  ids. [data-stats.md](history/data-stats.md), spec §12.4.
- **Publishing to crates.io as `mindfork`** — 0.10.1 (2026-09-19; the current
  release is there too): the GitHub release publishes it (`crates-io.yml`),
  not a hand. [binary-rename.md §10](research/binary-rename.md).
- **Required checks** — 2026-09-19: the `main` ruleset requires one context,
  `CI gate`, which covers Lints, Tests and SonarQube Cloud (requiring the test
  jobs by name had made a docs-only PR unmergeable). journal/ci.md, "one
  context the branch ruleset can require".
- **The first public release** — 0.10.0 (2026-09-18), the flip on 2026-09-19,
  six stages: the first minute of a stranger's run, safe defaults for the file
  tools, the release pipeline, robustness and the shipped defaults, the model
  picker, the documents a stranger meets, and the flip itself (9 229 blobs and
  582 pull requests scanned for credentials, zero found).
  [public-release-readiness.md §5](research/public-release-readiness.md),
  [safe-defaults.md](research/safe-defaults.md),
  [release-pipeline.md](research/release-pipeline.md),
  [robustness-and-defaults.md](research/robustness-and-defaults.md),
  [model-picker.md](research/model-picker.md),
  [public-documents.md](research/public-documents.md).
- **Images on an engine that takes none** — 0.10.0, two stages: the gateway's
  catalogue says whether the model sees images, and a chat already holding one
  goes on working after a switch to such an engine.
  [gateway-vision-catalogue.md](research/gateway-vision-catalogue.md),
  [history-images-no-vision.md](research/history-images-no-vision.md), spec §9.10.
- **`external` against OpenRouter** — 0.10.0, a review and three tracks: the
  gateway's thoughts and its thinking switch, the context window and the
  honest sampling list from the catalogue, a tool's images re-homed and
  `/continue` gated by the routed vendor.
  [openrouter-external.md](research/openrouter-external.md),
  [gateway-capabilities.md](history/gateway-capabilities.md),
  [gateway-images-and-continue.md](history/gateway-images-and-continue.md),
  [gateway-thinking-switch.md](history/gateway-thinking-switch.md).
- **A reply the content filter stopped says so** — 0.10.0.
  [content-filter-finish.md](research/content-filter-finish.md), spec §6.4.
- **Sandbox file exchange** — 0.9.9–0.10.0, five stages: files into, out of
  and between `python_exec` calls. [sandbox-file-exchange.md](history/sandbox-file-exchange.md).
- **`/continue`** — 0.9.9: an interrupted reply resumes in place via assistant
  prefill where the provider allows it, and refuses with the route that works
  where not. [continue-generation.md](research/continue-generation.md).
- **Background sub-agents, the tasks screen and the silent tasks** — 0.9.9
  (2026-09-05…08): `start_subagent` and `start_dialogue`, the `F7`/`/tasks`
  screen, `F6` and `/tasks stop <kind>`, the app-wide session budget with its
  silent lane, the silent stream yielding to the turn, the batch on a CPU-only
  host. [background-subagents.md](research/background-subagents.md),
  [background-dialogues.md](research/background-dialogues.md),
  [tasks-screen.md](research/tasks-screen.md),
  [stop-silent-task.md](research/stop-silent-task.md),
  [tasks-stop-command.md](research/tasks-stop-command.md),
  [tasks-stop-all.md](research/tasks-stop-all.md),
  [silent-tasks-budget.md](research/silent-tasks-budget.md),
  [silent-preemption.md](research/silent-preemption.md),
  [cpu-batch.md](research/cpu-batch.md).
- **Parallel sub-agents, concurrent ordinary tools, admission by budget** —
  0.9.9 (2026-09-04): `sessions` per engine section and the session semaphore;
  the round's read-only calls run at once (`Tool::concurrent()`); every stream
  reserves its estimate against the unified KV pool.
  [parallel-subagents.md](research/parallel-subagents.md),
  [concurrent-tools.md](research/concurrent-tools.md),
  [admission-by-budget.md](research/admission-by-budget.md),
  [ADR 0010](decisions/0010-subagent-nested-turn.md),
  [ADR 0012](decisions/0012-concurrent-tool-calls.md).
- **The two-agent dialogue** — 0.9.9: `run_dialogue`, a directed scene as a
  scripted multi-context run. [two-agent-dialogue.md](research/two-agent-dialogue.md),
  [ADR 0011](decisions/0011-dialogue-directed-run.md), spec §9.13.
- **Images from MCP tools** — 0.9.6. [mcp-tool-images.md](research/mcp-tool-images.md).
- **Subagent chats** — 0.9.8 (2026-08-27), 8 PRs: `call_subagent` as a nested
  turn with the agent's tools, the transcript on the call's record, in the
  list, in search, and streamed while it runs.
  [subagent-chats.md](research/subagent-chats.md),
  [subagent-live.md](history/subagent-live.md).
- **Model-compliance probes vs the live gate** — the flake was in the probes'
  own wording, not in the mechanism; 0 in 20 on both model families, and no
  exclusion mechanism was built. journal/ci.md, [lessons.md §9](lessons.md).
- **Export a conversation to a file** — 0.9.7: `/export [md|json] [path]`.
  [chat-export-file.md](history/chat-export-file.md), spec §11.7.
- **OSC 52 — copying to the client's clipboard** — 0.9.7.
  [osc52-clipboard.md](history/osc52-clipboard.md), spec §11.7.
- **Command-only control** — 0.9.7, two stages: every chord has a typed route.
  [command-only-control.md](history/command-only-control.md), spec §11.7.
- **Navigable `chat://` references** — 0.9.7, two stages.
  [chat-uri-links.md](research/chat-uri-links.md), spec §9.11, §11.3.
- **The cross-chat search tools** (`chat_search`/`chat_read`) — 0.9.7.
  [cross-chat-search-tool.md](research/cross-chat-search-tool.md), spec §9.11.
- **The external server's key, and the model name it routes on** — 0.9.7 and
  0.9.9. [external-api-key.md](history/external-api-key.md),
  [external-model-name.md](research/external-model-name.md).
- **Images in a message** — 0.9.6 (2026-08-13), two stages plus clipboard paste
  and attach by URL. [multimodal-images.md](research/multimodal-images.md),
  [image-url-attach.md](research/image-url-attach.md), spec §9.10.
- **`fetch_url` — an address policy** — 0.9.6 (2026-08-13), and it covers
  `web_search`'s page fetches too.
  [fetch-url-address-policy.md](research/fetch-url-address-policy.md), spec §9.3.
- **Retry/backoff on cloud errors** — 0.9.6 (2026-08-12), two stages.
  [cloud-retry-backoff.md](research/cloud-retry-backoff.md), spec §6.8.
- **History compression / rolling summary** — 0.9.5 (2026-08-09), stages 0–3.
  [history-compression.md](research/history-compression.md), spec §6.7.
- **YouTube: what a video says and shows, and the words as a chat attachment**
  — 0.9.5, two stages. [youtube-integration.md](research/youtube-integration.md),
  [youtube-transcript.md](history/youtube-transcript.md), spec §9.9.
- **Page fidelity for `fetch_url`** — 0.9.5.
  [fetch-url-fidelity.md](history/fetch-url-fidelity.md), spec §9.3.1.
- **Password-protected backups** — 0.9.5.
  [backup-password.md](history/backup-password.md), spec §12.3.
- **Confirmation for dangerous tools** — 0.9.5.
  [tool-confirmation.md](history/tool-confirmation.md), spec §9.8.
- **The MCP server editor** — 0.9.5, two stages.
  [mcp-server-editor.md](history/mcp-server-editor.md), spec §9.6.
- **In-feed text search (`Ctrl+F`)** — 0.9.5.
  [in-feed-search.md](history/in-feed-search.md).
- **Chat content search** — 0.9.5, two stages, on the disposable `cache.db`.
  [chat-content-search.md](research/chat-content-search.md),
  [chat-search-stage2.md](history/chat-search-stage2.md).
- **Embedding-model change** — 0.9.5, stages 1–3: the canary vector,
  `/reindex`, similarity gates calibrated per model.
  [embedding-model-change-reindex.md](research/embedding-model-change-reindex.md),
  spec §9.3.4.
- **The remote live e2e gate** — stages 0–3: `tools/e2e_hf.py` rents the stack
  on HF Inference Endpoints and verifies the deletion.
  [remote-e2e-hf.md](history/remote-e2e-hf.md),
  [remote-e2e-gpu.md](research/remote-e2e-gpu.md).
- **The code workspace** — the project attached to a chat.
  [code-workspace.md](history/code-workspace.md), spec §9.12.
- **Message playback (TTS)** — 0.9.2–0.9.3 (2026-07-23): `/tts` on the OpenAI,
  Gemini and external engines. [tts.md §13](research/tts.md),
  [ADR 0009](decisions/0009-tts-speech-synthesis.md).
- **Earlier**: the English source ([english-source-migration.md](history/english-source-migration.md));
  API keys in settings ([ADR 0008](decisions/0008-api-key-storage.md),
  [api-key-storage.md](research/api-key-storage.md)); self-model consolidation
  ([self-model-consolidation.md](history/self-model-consolidation.md)); RAG
  sources and retrieval ([rag-sources-retrieval.md](history/rag-sources-retrieval.md));
  plugins / MCP host and the import format
  ([ADR 0007](decisions/0007-plugins-mcp-host-import-format.md),
  [import-format.md](import-format.md)); installers
  ([installers.md](history/installers.md)); release engineering
  ([release-engineering.md](history/release-engineering.md)); multilingualism
  ([i18n.md](history/i18n.md) and its neighbours); OS-locale language
  detection (`i18n::detect_os_language`); Mermaid rendering
  ([mermaid-ascii-rendering.md](research/mermaid-ascii-rendering.md)).
