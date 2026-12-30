# Journal — Fabula, the story engine

Fabula, the multi-agent story engine used from the chat: its database and event log, the
simulation (characters and the World Master), the Author's loop and its reviewers, the story
tools with their pauses, and the evaluation that decides whether the simulation stays.

**Reference documents for this area:** [docs/history/fabula.md](../history/fabula.md) (the track plan),
[docs/research/fabula-engine.md](../research/fabula-engine.md) (the design),
[ADR 0014](../decisions/0014-fabula-story-engine.md), architecture.md §3

Entries are in chronological order. They record what was done, why, what was measured and
what was rejected — the reasoning behind the code, not its current shape. For the current
shape read the reference documents named above; for the traps that recur across areas read
[lessons.md](../lessons.md).

## Entries (30)

- Post-M9: Fabula — PR 1, the story database (done)
- Post-M9: Fabula — PR 2, the model port and replay; Gate G0 GO (done)
- Post-M9: Fabula — PR 3, the reply's schema on the wire (done)
- Post-M9: Fabula — PR 4, the simulation; Gate G1 GO (done)
- Post-M9: Fabula — PR 5, the reply's schema on the cloud wires (done)
- Post-M9: Fabula — PR 6, the Author's loop (done)
- Post-M9: Fabula — PR 7, stories in mindfork's data (done)
- Post-M9: Fabula — PR 8, the story run in the background (done)
- Post-M9: Fabula — PR 9, the story driven from the chat; Gate G2 GO (done)
- Post-M9: Fabula — PR 10, a scene played again at the checkpoint (done)
- Post-M9: Fabula — PR 11, the story's register (done)
- Post-M9: Fabula — PR 12, the craft of the scenes and the lines (done)
- Post-M9: Fabula — a chapter's choices stand (done)
- Post-M9: Fabula — a map every scene can reach (done)
- Post-M9: Fabula — PR 13, M3's hidden runner and the pilot (done)
- Post-M9: Fabula — the record is material, not a text to retell (done)
- Post-M9: Fabula — Claude's calls at list price, and the rules on `villain-4` (done)
- Post-M9: Fabula — the last version checked (done)
- Post-M9: Fabula — a chapter that reaches its goal (done)
- Post-M9: Fabula — M3's full run (done)
- Post-M9: Fabula — the five F stories completed (done)
- Post-M9: Fabula — PR 14, the blind judging by three models (done)
- Post-M9: Fabula — M3's judging (done)
- Post-M9: Fabula — A1 against B0 (done)
- Post-M9: Fabula — PR 15, the story tools on B0 (done)
- Post-M9: Fabula — PR 16, F removed (done)
- Post-M9: Fabula — the story settings in the user's words (done)
- Post-M9: a story as one text — `/story view`, `/story save` (done)
- Post-M9: the writer reads the idea itself, and a fresh editor a version that repeats (done)
- Post-M9: a model of its own for a story's writer (done)

### Post-M9: Fabula — PR 1, the story database (done)

The first code of the track (docs/history/fabula.md §4, M0): the domain types, a story's database
behind one actor, and the fold of the world over a branch path. Nothing in the application
calls it yet — the background story run is PR 8 — so both new modules carry an
`allow(dead_code)` that goes when it lands, and nothing here is user-visible (no CHANGELOG
item; no released build writes a story).

- **`entities/story/`** — keys the canon fixes (`CharacterKey`, `LocationKey`, `ItemKey`,
  `SecretKey`) and ids a run derives from position (`ch1/sc2/r0/k1/e3`, `…/p4`, `run2`), never
  drawn at random, so a replayed run sends the same prompts (spec §9). `Canon` with
  `deny_unknown_fields` and `check()`, which returns every problem at once — keys (1–64
  characters, no whitespace, `/` or control characters, unique per kind without regard to
  case; an item placed twice is a repeated item key), routes (to a real place, not to
  itself, at least one tick, listed once), starts, empty names, descriptions, secrets and
  goals. `SceneSetup`, `Proposal` with the thought first, `Action`, `Visibility`, `Effect`
  (move, place, give, take, drop, reveal, injure), `NewEvent`/`Event`, `Cause`; every union
  tagged by `type`, for the schema dialect of spec §8.
- **The one gate, `WorldState::admit`.** It checks an event against the state it applies to —
  the location and every character it names exist, the living ones are at the event's
  location, time does not run back, a speech, action or movement has an actor and a world
  event has none, a whisper has addressees present — then applies the effects in order, each
  against what the earlier ones left, and computes the witnesses on the state before:
  everyone alive at the location (and at a move's destination) for a public event, the
  addressees for a whisper, the actor alone for a hidden deed; an effect's subjects perceive
  it unless it is hidden; the dead perceive nothing. `Place` exists for the time between
  scenes: only in opening and settle events, anywhere reachable along routes. `fold` replays
  a path through the same gate, so a stored event that no longer folds names itself.
- **The fold lives in `entities`, not `features`** as the plan's §3 first had it: the database
  actor runs it for every commit, so a commit's check and its append see one state with
  nothing between them, and the layer gate lets `shared` name `entities` but not `features`.
  The plan's table now says so.
- **`shared/storage/story/`** — `StoryDb` is a cloneable handle on an actor: a thread of its
  own owns the only connections to the story file and its call-log sibling; every read and
  write is a job awaited through a oneshot. The capabilities `BranchWriter`,
  `ReflectionWriter`, `AuthorWriter` and `RunLogWriter` are not `Clone`, one per store at a
  time, checked by a token on every write and given back on drop — a resumed run takes its
  branch back that way. A second open of a file already open in this process is refused; the
  same path for both files too. A branch's path is its ancestry with a limit per segment
  (the fork's `seq`, the minimum going up), so a parent that goes on after a fork does not
  leak into the child.
- **Where the build differs from the spec's sketch** (recorded in `schema.rs`'s header and in
  the spec): reads go through the actor as writes do, so the files keep the **default rollback
  journal**, not WAL — WAL's concurrent readers buy nothing behind one thread, and a backup can
  take the file as `data.db`'s is taken, with no `-wal` to handle (PR 7); **append-only
  triggers on every table but `run` and `step`** (a failed step is finished by a resume, in
  place); `event` keeps `observable` and `private` as text, its visibility and cause as JSON
  columns of their own; `canon_doc` keeps the author's order (`position`) and marks a removed
  document by a version with a null body; `llm_call.cost_usd` for T1's dollar cap; routes and
  secrets are arrays of closed objects rather than a map and plain strings. The version is
  read **before** any DDL, so a newer file is refused untouched; a file that is not a database
  is refused by its header before SQLite opens it (docs/lessons.md §8). The canon is frozen
  once the story has an event — M4's canon deltas lift that.
- **A finding for PR 2.** The test that expected `{"type":"public","to":[]}` to be refused
  failed: serde reads a stray field on a variant without fields in silence, even under
  `deny_unknown_fields` (a struct variant does refuse). A whisper-shaped reply would read as a
  public line. The test now pins that behaviour, and the rule passes to PR 2: a reply is
  validated against its closed schema before it is parsed (docs/lessons.md §8).
- **The compile-time assertion was checked against its mutant.** With an `impl Clone for
  BranchWriter` added, `cargo check` fails with E0283 at the assertion; the file was restored
  from its bytes afterwards.
- **No live run**: storage and pure logic only, no engine, model or tool path (AGENTS.md §3).
- **Tests** (+49, 4524): the canon's checks on the fixture and on a canon with every problem
  at once; the unions' tags; the gate's 21 refusal cases, witnesses for public, whispered, hidden
  and moving events, items changing hands, a reveal, death, effects in order, a fold that no
  longer folds; `UPDATE` and `DELETE` refused on the event log and on every append-only table
  (both triggers on each, none on `step`); a second writer refused for every store until the
  first is dropped; a branch never sees a sibling's events, a fork nothing its parent wrote
  after it; commits checked against their branch, their proposal's branch and their reaction's
  target; the canon read back as imported and versioned per document; the main line following
  the picks; reflections along the path; steps and calls by address, the call id an
  independently computed UUIDv5; both files stamped; a newer file and a non-database refused
  untouched.

**Gates**: 4524 unit tests green, 308 `#[ignore]`; clippy `-D warnings`, fmt, `cyrillic_scan`,
`link_check`, `doc_index_check`, `layer_check`, `list_scroll_check` clean.

### Post-M9: Fabula — PR 2, the model port and replay; Gate G0 GO (done)

M0's second half (docs/history/fabula.md §4): the model port, its two adapters, the replies'
schemas with their validator and the dialect's check, and one scene played by script, which
together let a scene be recorded against a model and replayed from its call log. All of it
sits in `features/story/` under an `allow(dead_code)` until PR 8; nothing is user-visible.

- **`LlmPort` takes a `Schema`, not a `Value`.** The crate's `serde_json` is built without
  `preserve_order`, so a `Value` sorts its keys: the `Proposal` schema built as one would reach
  the model with `action` before `private_thought`, while the order of the properties is the
  order the model writes in (spec §8). `Schema` is the dialect by construction (closed objects,
  every property required, null unions, tagged unions of closed objects; nothing to write a
  `$ref` or a bound with) and prints its own JSON in the order declared. `dialect::check` reads
  that JSON independently and names every rule broken, including more than Anthropic's 16
  unions. Turning `preserve_order` on crate-wide was rejected: it would change the bytes of
  every file and request the application writes. **For PR 3:** `ChatRequest` carries the
  schema's printed text to the wire as it is, never through a `Value` (docs/lessons.md §8).
- **Derived from the types, checked both ways.** `StorySchema` gives `Proposal`, `Action` and
  `Visibility` their schemas, with the cast and the map as enums in the canon's order. The tests
  hold every value of the type to the schema, and every instance the schema allows (one per
  enum value and union branch) to the type, by parse and round trip. A field that reads as the
  model's reasoning is avoided: `private_thought` is described as the character's inner voice,
  story content (spec §8, `reasoning_extraction`).
- **The validator runs before serde**, as PR 1's finding asked: `{"type":"public","to":[...]}`
  is refused (`$.visibility.to: is not in the schema`), every violation is reported at once, and
  an `enum` value matched in another case comes back in the schema's spelling.
- **One policy for both adapters.** `run_json` and `run_text` take their attempts from an
  `Attempts` source: a cut or a transient failure is tried once more with the same request; an
  invalid reply is repaired once, by a turn that quotes the validator; a refusal or a lasting
  failure ends the call; a cancelled one is never retried. `EngineAdapter` sends each attempt
  to the `EngineBackend` and records it — request, reply text, how it ended, tokens, cost,
  latency, thought length, the route that served it — the failures included. `ReplayAdapter`
  reads attempt N back from the call log, so a replay walks the same retries and repairs as the
  recorded call. A prompt that hashes differently from the one recorded is served all the same,
  by address, and reported as drift.
- **The fallback mechanism only.** `ChatRequest` has no output-schema field until PR 3, so
  every JSON call puts the schema in the system part (after the stable content, so a prefix
  cache keeps it), reads the reply leniently (fences and prose stepped over) and records
  `mechanism = 'fallback'`. One live call per address: a second is refused by the call log;
  how a resumed step numbers its attempts is PR 6's to decide.
- **The scripted scene.** The setup is committed as two opening events (what just happened,
  with everyone present placed at the scene; then the pressure). In round n the characters
  present propose in parallel from one view of the world, and a fixed rule stands in for M1's
  World Master: taken in the canon's order from the n-th, the first proposal the world admits
  is committed as the initiative, one it refuses keeps the world's reason, the rest lapse, and a
  wait commits nothing; two quiet rounds end the scene. A character's prompt holds its own sheet
  and secrets, the others' public descriptions and what it witnessed on its path, its own
  thoughts beside its own deeds; a test plays a hidden deed and finds it only in the actor's
  next prompt. `SceneOutcome::to_json` is the trace a replay is compared by.
- **Live, Qwen 3.8 27B on OpenRouter** (`qwen/qwen3.8-27b`, thinking off, temperature 0.8).
  Unpinned, nine calls went to five providers, and one reply, from Darkbloom, was **the schema
  itself** (1,232 tokens); the repair that quoted the validator got a valid proposal back
  (10 attempts, $0.0065). Pinned to DeepInfra through a local pass-through that adds
  `provider: {only: ["deepinfra"], allow_fallbacks: false}` (the client has no routing knob, by
  decision), two runs of nine were all valid at the first attempt. The second is the committed
  fixture: about 1,100 tokens in and 210 out a call, 4.6–8.6 s each, $0.0050 for the scene, no
  secret token in another character's prompt, and a replay identical to the recording. One
  thing for M1: Ines spoke her own secret aloud ("I was told to dim the lamp at midnight") in
  the unpinned run. Only the World Master can turn that into a `Reveal`, and the leak metric
  counts tokens, not paraphrases.
- **Gate G0: GO** — the fixture replays identically, with no drift, offline
  (`the_fixture_recorded_live_replays_identically`); a scene recorded through the engine
  adapter on a scripted model replays identically twice, with its repair and its retry; a second
  writer is refused and the not-`Clone` assertion holds (PR 1).
- **Mutation check:** ten mutants behind an environment switch, one build — the stray-key
  check, drift detection, the retry, the repair, the rule's rotation, the memory view, the
  case-insensitive enum, the private part, the dialect's closed object, the cut's status —
  every one failed a test. A test found its own false positive on the way: "pockets", which
  it took for the hidden deed, is in the schema's description of `verb`, so it now looks for
  the deed's own words.
- **Tests** (+43, 4567): the dialect's rules one by one; the schema's order, its two-way fit
  with the type, the validator's findings and the lenient read; every turn of the policy; what
  the engine adapter records for each way a stream ends, a request that cannot be opened and a
  cancelled run; the scene's rulings, its replay, drift, a missing call, the memory views;
  the live fixture's replay and its leak count, with a check that the count can see a leak.

**Gates**: 4567 unit tests green, 309 `#[ignore]`; clippy `-D warnings`, fmt, `cyrillic_scan`,
`link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`, `claude_md_chart --check`
clean.

### Post-M9: Fabula — PR 3, the reply's schema on the wire (done)

M1's first pull request (docs/history/fabula.md §4): schema-constrained decoding on the two wires
development runs on, and the engine adapter using it. Nothing the person sees changes: no
chat turn sets the field, and every request without a schema is the bytes it was.

- **`ChatRequest.output_schema`, as text.** `OutputSchema` holds the schema's printed JSON
  in a `serde_json::value::RawValue`, so it reaches the wire byte for byte (`serde_json`
  gains its `raw_value` feature, which adds no crate). PR 2's finding is why: a `Value` sorts
  its keys, and the order of the properties is the order a model writes them in. A stub
  test reads the bytes the gateway receives and finds the schema there unsorted.
- **Chat Completions:** `response_format: {type: "json_schema", json_schema: {name, strict:
  true, schema}}`, the shape llama.cpp, vLLM, xAI, OpenAI and OpenRouter read; llama.cpp
  ignores `name` and `strict`, OpenAI requires both. Through the gateway a body with a schema
  also carries `provider: {require_parameters: true}`, so no endpoint that would take the
  schema as a hint is routed to. It chooses no provider, so the decision to keep routing
  knobs out of the client stands (docs/history/gateway-images-and-continue.md §3).
- **Anthropic:** `output_config.format: {type: "json_schema", schema}` beside the effort
  (GA; the beta `output_format` is not used). `AntOutputConfig` carries both, each sent only
  when set. The two rewrites that take an effort away, thinking within a budget on the 4.5
  generation and a refused effort level, keep the format.
- **`EngineBackend::enforces_output_schema`**, the sixth question of its shape, default
  `false`. The OpenAI-compatible client answers `true`, except for DeepSeek's API (it takes
  `json_object` only) and a gateway model whose catalogue entry does not list
  `structured_outputs`; silence there is a "no". The Anthropic client answers `true`, for the
  same reason `vision` is static: no model-name list. The Responses and Gemini clients keep
  the default until PR 5. `RetryBackend` delegates it, with its test written alongside, since
  the five questions before it were each forgotten once (docs/lessons.md §9).
- **The engine adapter** asks once per adapter. It sends the schema with every JSON attempt,
  the repair included, where the backend constrains, and records `mechanism = 'schema'`;
  elsewhere it records `fallback`. **The schema stays in the prompt under both mechanisms.**
  llama.cpp's grammar shows the model no description, so the prompt is where a field's
  meaning is read; and with one prompt for both, M1 compares the decoding alone. The prompt
  hash is unchanged, so PR 2's fixture still replays without drift.
  `EngineAdapter::fallback_only` is for a managed server with a draft model, whose grammar
  crashes under `json_schema` (docs/history/fabula.md §5): the supervisor knows that, the adapter
  cannot, and PR 8 wires it. The live smoke uses it to measure one mechanism against the
  other.
- **Live: the spec's §8 probe as a smoke** (`schema_live_tests`). Each run plays the harbour
  scene's first round, three characters proposing at once, through the application's own
  clients. Arms: both mechanisms, thinking off and on; three scenes an arm, one on the local
  server. Every attempt is read back from the call log.

  | Route | First attempts | Met the schema | Clean JSON, constrained | Clean JSON, fallback | Median output tokens, off / on |
  | --- | --- | --- | --- | --- | --- |
  | Claude Haiku 5.5 | 36 | 36 | 18/18 | 18/18 | 438–493 / 230–251 |
  | Claude Sonnet 5.5 | 36 | 36 | 18/18 | 18/18 | 221–251 / 221–243 |
  | Qwen 3.8 27B, OpenRouter, DeepInfra | 34 | 34 | 16/16 | 18/18 | 207–217 / 1,078–1,182 |
  | Gemma 4 31B, OpenRouter, DeepInfra | 36 | 36 | 18/18 | **0/18** | 127–170 / 887–1,043 |
  | Qwen 3.8 27B Q4_K_M, local llama.cpp b12023 | 12 | 12 | 6/6 | 6/6 | 225–228 / 864–1,527 |

  No attempt needed a retry or a repair. Gemma's fallback replies came in code fences every
  time, as in the spec's local probe, and the lenient read took them. Under the constraint
  every reply was clean JSON. Two of Qwen's gateway calls did not return within the smoke's
  600 s bound, one scene's worth, and DeepInfra's median latency ran from 13 to 98 s that
  hour, against 4–9 s for the same route in PR 2. A call that never answers is bounded only by
  the chapter's timeout today. M1 watches for it.
- **The constraint is the provider's, not the prompt's.** A second smoke asks in words for
  the single word "hello" and sends a schema the prompt never mentions. Without the schema all
  five routes said `hello`; with it all five answered `{"mood": "calm"}`. This rules out the
  reading that the models simply followed the schema in their prompts.
- **Muting thinking takes the application's three fields.** The smoke's first local run sent
  `thinking: false` alone, and Qwen 3.8 thought about 6,000 characters a call: a template
  with thinking baked in stops only at `reasoning_budget: 0`. Both smokes now mute the way
  `app/orchestrator/title.rs` does (`thinking: false`, effort `none`, budget `0`), and PR 2's
  fixture smoke was corrected with them; its committed fixture is unaffected, since sampling
  is not part of the prompt hash (docs/lessons.md, recorded again). Through the gateway the
  same switch reached the model as `reasoning: {enabled: false}`, and thought was 0 there in
  either run.
- **On Claude the wire has no "thinking off" yet.** The 5.5 models think adaptively when
  `thinking` is not sent, and only Haiku 5.5 takes `disabled`, so the "off" arms there are
  the model's default. On Haiku 5.5 that default wrote more (438–493 tokens) than adaptive
  thinking at the lowest effort (230–251). How the characters mute it on Claude is PR 4's to
  decide (docs/history/fabula.md §4, *Thinking on Claude*).
- **Mutation check:** six mutants, one build. Each was killed:
  - the decorator's delegation;
  - DeepSeek's refusal;
  - the catalogue's `structured_outputs`;
  - the gateway's `require_parameters`;
  - the format kept when the effort goes;
  - the adapter sending the schema.

  The sources were restored and the fingerprint checked.
- **Tests** (+11, 4578; four live smokes): both wires' new shapes and the bytes as sent; requests without a schema
  unchanged; the gateway answering from its catalogue; the delegation; the adapter's schema
  on every JSON attempt and never on prose, and the fallback alone never sending it.

**Gates**: 4578 unit tests green, 313 `#[ignore]`; clippy `-D warnings`, fmt, `cyrillic_scan`,
`link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`, `claude_md_chart --check`
clean.

### Post-M9: Fabula — PR 4, the simulation; Gate G1 GO (done)

M1's second pull request (docs/history/fabula.md §4): the characters and the World Master on a
live model, a scene as K branches, each character's memory filtered by what it perceived,
and the planted secrets followed through every call.

- **The round** (spec §7):
  - *Intent*: every character present proposes at once, from one view; with p = 0.3, drawn
    from the branch's seed, one is told to break their routine.
  - *Initiative*: the World Master rules on each intent, feasible or refused with an
    in-world cause, and picks one; the engine commits it, the other feasible intents lapse,
    and a world event may follow.
  - *Reaction*: the initiative's witnesses who are still present answer it; the World
    Master rules on them in the order they happen, each held to the world the one before
    left.
  - *Reflection*: every 3 rounds, through each character's own `ReflectionWriter`.

  A scene ends at 8 rounds, after two rounds with no character's deed, when its place
  empties, or when the World Master judges its pressure resolved.
- **The World Master proposes, the engine commits.** Every event it writes passes
  `WorldState::admit` and a knowledge check before it is committed: a token in what is
  perceived needs every witness to know its secret once the effects apply, and a token in a
  thought needs the actor to know it. A refusal there is recorded with the proposal and
  counted, never repaired. A ruling that does not answer what it was asked, such as a
  character it was not asked about or an initiator whose intent it did not find feasible,
  is a slip: recorded and skipped.
- **What each role sees.**
  - A character: its own sheet, the others' public lines, the observable part of what it
    perceived (a whisper to it marked), its own thought under its own deeds, its
    reflections, and the secrets revealed to it.
  - The World Master: the rules, the map with its routes, the whole cast with their
    secrets (a reveal is its to rule on), the folded state, the scene's events with their
    witnesses, and the setup without the Author's intent. Of each proposal, the deed, its
    targets and its visibility, never the thought.

  The engine copies the proposal's thought into the event, so a thought cannot reach a
  witness through the World Master's words.
- **The contracts** (`contracts.rs`): the reflection, the ruling on the intents and the
  ruling on the reactions, derived from their types in the dialect.
  - The cause comes before the verdict, and the rulings before the event they produce.
  - No field asks for reasoning.
  - The World Master's effects leave out `place`, which is the opening's alone.
  - A canon without items or secrets drops the variants that would name one, since the
    dialect refuses an empty `enum`.
- **K branches one after another**, forked from the same tip. A branch whose call fails is
  reported failed and spares its siblings; a cancelled call stops the scene.
- **Thinking per role** (`EngineAdapter::with_role_sampling`). The characters get the mute
  (`thinking: false`, effort `none`, budget `0`), the World Master thinking at a low effort.
  On Claude the mute now reaches the model: the wire change is docs/journal/engine.md,
  *Thinking off reaches Claude*.
- **The leak audit** (`leaks.rs`) is independent of the engine's check. It reads every
  character call back from the call log and finds a planted token the caller was shown, or
  wrote, before its secret was known at that moment of the branch. The moment is ordered
  by round and phase: intent, initiative, reaction, reflection.
- **Gate G1** (`simulation_live_tests`): 20 scenes from the fixture canon, each in a story
  of its own, K = 3, at most 8 rounds. Five setups are dealt in turn: the harbour with all
  three, the warehouse, the lighthouse, the inn and the chapel, each with a pressure that
  leans on a secret.

  | Route | Scenes × K | First attempts | Schema-valid | Leaks | Reveals | Refused by the World Master | Refused by the engine | Slips | Median character reply, tokens | Spend, time |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | Claude Haiku 5.5 | 20 × 3 | 2,101 | 2,101 (100%) | 0 | 10 | 178 | 4 | 32 | 214–235 | about $1.44 at list price; 23 min, 4 scenes at once |
  | Qwen 3.8 27B, OpenRouter, DeepInfra (bf16) | 20 × 3 | 1,972 | 1,971 (99.95%) | 0 | 23 | 131 | 14 | 0 | 233–256 | $2.40; 54 min, 10 at once |
  | Gemma 4 31B, OpenRouter, DeepInfra (fp8) | 20 × 3 | 1,888 | 1,886 (99.89%) | 0 | 38 | 154 | 3 | 0 | 138–152 | $1.12; two runs, below |
  | Qwen 3.8 27B Q4_K_M, the gate's weights, local llama.cpp b12032 | 5 × 3 | 457 | 457 (100%) | 0 | 9 | 27 | 4 | 0 | 237–275 | 91 min, one scene at a time |

  - **No leak on any route, while the secrets moved.** The World Master committed 10–38
    reveals per route, and characters were shown another's secret 62–180 times on each
    route after it was revealed to them, never before. No World Master wrote a token into
    what was perceived; it paraphrased each reveal, so the engine's knowledge check never
    fired.
  - **The first attempts that missed** were three of 6,418, and every one was taken by the
    second attempt; no reply failed its schema.
    - Qwen 3.8 once, and Gemma 4 once, looped to the 4,096-token cap under the constraint:
      Qwen on synonyms in a thought, Gemma on whitespace. Gemma did the same once more in a
      scene that was cut and not scored.
    - DeepInfra once answered Gemma with an upstream `429`.
  - **The World Master's refusals.**
    - By ruling: 0 to 18 per scene.
    - By the engine: 0 to 3 per scene. The causes were an item the actor did not hold or
      that did not lie there, a character elsewhere, a move with no direct route, a move to
      where the character already was, and a whisper to oneself.
    - Slips: 32 on Haiku, all of one shape. Each was a ruling on a character who had
      proposed no deed, mostly one not in the scene at all, "refused" because absent. The
      open models made none. The prompts stay as measured; the shape is M2's to look at.
  - **Thinking off held its cost.** The median character reply was 214–275 tokens (Gemma's
    138–152), the cost model's 0.25k. The World Master thought a median of 582 characters
    a ruling on Haiku and 2,400–2,800 on the open models.
  - **The harness's bound.** The first Gemma run took 10 scenes at once through DeepInfra.
    Four of them passed the 45-minute bound in the queue, with a median of 48 s per World
    Master call there, and the run was stopped. The harness gained `_ONLY` and
    `_BOUND_SECS`, and the 14 scenes left unfinished ran again 5 at a time with a 3-hour
    bound. The six that had finished are kept; the four that were cut are kept apart,
    unscored ($0.23 of spend).

  **Gate G1: GO**, on the three development routes and on the gate's own weights.
- **Mutation check:** 15 mutants, one build. Each was killed:
  - the two knowledge checks;
  - an initiator whose intent was not feasible;
  - a move without its effect;
  - the initiator reacting to its own deed;
  - the stalemate's count;
  - a failed branch stopping its siblings;
  - a routine never broken;
  - secrets told to a character who never learned them;
  - the World Master shown a thought;
  - the audit's moments;
  - a role's own sampling;
  - on the Anthropic side: the budget's mute, Sonnet's refusal read as `between_tools`, and
    the kept shape.

  The sources were restored and the fingerprint checked.
- **Tests:** 4613 unit tests green (+35), 315 `#[ignore]` (+2: the G1 harness, the Claude
  thinking-off smoke).

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan` (and its
`--self-test`), `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`,
`claude_md_chart --check` clean.

### Post-M9: Fabula — PR 5, the reply's schema on the cloud wires (done)

M1's last pull request (docs/history/fabula.md §4): `ChatRequest.output_schema` on the two wires
PR 3 left, so that a story runs under the constraint whichever cloud the person's model is
on. Nothing the person sees changes: no chat turn sets the field, and a request without a
schema is the bytes it was.

- **Measured before written.** One request per model, by hand, with a small schema in the
  dialect (a tagged union, a nullable enum) and the "say hello" control. Responses held on
  `gpt-5-nano`, `gpt-5.4-nano`, `gpt-6-luna` and `gpt-6.1-sol`. On Gemini the two fields
  disagreed:

  | Model | `responseFormat.text` | `responseJsonSchema` | No schema |
  | --- | --- | --- | --- |
  | `gemini-3.8-flash` | the object | the object | `hello` |
  | `gemini-3.5-flash` | the object | the object | `hello` |
  | `gemini-2.5-flash` | **`hello`**, 4 of 4 | the object | `hello` |
  | `gemma-4-31b-it` (Gemini API) | the object | the object | `hello` |

  The API reference recommends `responseFormat` and marks the older fields deprecated, and
  the plan named it. 2.5 ignores it in silence, so the wire sends `responseJsonSchema`. A
  field the API stops reading would fail as a `400`; a field a model ignores fails as prose
  (docs/lessons.md §3, recorded). Both fields together were accepted too; one was kept.
- **Responses:** `text.format: {type: "json_schema", name, strict: true, schema}`, flat,
  beside `text.verbosity` in one `text` object, which goes out when either is set. The schema
  is the printed text, as on the other wires.
- **A refusal on Responses.** Under a schema a model that declines writes a `refusal`
  content part, streamed as `response.refusal.delta`, and the response still completes. The
  client used to drop those events, so a refusal would have arrived as an empty reply and
  been repaired. Now its words land as the text and the turn ends as `Filtered`, which the
  port records as refused, final (docs/research/fabula-engine.md §8). Chat Completions'
  `delta.refusal` is not read either; no development route has sent one, so it is left as
  it is.
- **Gemini:** `generationConfig` was a `serde_json::Value`, which sorts keys, so the schema
  could not go inside it. It is now `GenConfig`: the knobs as a flattened map, with
  `responseMimeType` and `responseJsonSchema` as fields of their own, the schema raw. A body
  with only a schema still gets a `generationConfig`. The refused-level rewrite works on the
  map and leaves the schema where it was.
- **`enforces_output_schema`** answers `true` on both clients, statically, as `vision` does.
  The Responses client serves OpenAI only. The Gemini client serves every model the API
  lists for `generateContent`, the Gemma 4 among them, and each one tried held.
- **One route helper for the smokes.** `schema_live_tests::Cloud` names Claude, Responses and
  Gemini by their variables (`MINDFORK_{ANTHROPIC,OPENAI,GEMINI}_KEY`,
  `MINDFORK_FABULA_{CLAUDE,OPENAI,GEMINI}_MODEL`), and `engine_route` the OpenAI-compatible
  engine. The schema smokes gained the two clouds, and the G1 harness takes the first cloud
  whose variables are set, then the engine.
- **Live: the schema probe and the control**, three scenes an arm through the application's
  clients:

  | Route | First attempts | Met the schema | Clean JSON, constrained | Clean JSON, fallback | Median output tokens, off / on |
  | --- | --- | --- | --- | --- | --- |
  | `gpt-5.4-mini` | 36 | 36 | 18/18 | 18/18 | 128–145 / 236–258 |
  | `gpt-6.1-sol` | 36 | 36 | 18/18 | 18/18 | 100–104 / 109–110 |
  | `gemini-3.8-flash` | 36 | 36 | 18/18 | 18/18 | 128–152 / 138–143 |
  | `gemini-2.5-flash` | 36 | 36 | 18/18 | 8/18 | 104–191 / 121–151 |

  No attempt needed a retry or a repair. Gemini 2.5's fallback replies came in code fences
  10 times of 18, and the lenient read took them. On `gpt-6.1-sol` and `gemini-3.8-flash` the
  "off" arm is the refusal's answer (`low` for both), so the two arms ask for the same depth
  there. Asked in words for a bare greeting, all four said `hello` without the schema and
  `{"mood": "calm"}` with it.
- **Live: a small G1** (2 scenes × 2 branches × up to 4 rounds) sent every simulation schema
  through each provider: the World Master's two rulings with their effect unions, the
  reaction and the reflection.

  | Route | Calls | First valid | Leaks | Refused by ruling / engine | Slips | Tokens in / out |
  | --- | --- | --- | --- | --- | --- | --- |
  | `gpt-5.4-mini` | 93 | 93 | 0 | 4 / 0 | 0 | 196,182 / 15,614 |
  | `gemini-3.8-flash` | 88 | 88 | 0 | 2 / 1 | 0 | 153,818 / 12,718 |

- **Finding for M2: Gemini 3.x thinks less under a schema.** The G1 run's World Master
  thought 0 characters on `gemini-3.8-flash`. One prompt ("think it through") at
  `thinkingLevel: low` with `includeThoughts`, three calls an arm: 69–98 thought tokens and no
  summary under the schema, 737–838 tokens and a summary without it. `gemini-2.5-flash` thought
  869–1,327 tokens under the schema against 1,546–1,600 without. A World Master on Gemini 3.x
  rules on a tenth of its thought, and the call log cannot show what thought there was.
  Whether its rulings suffer is M2's to measure; the fallback keeps the thought.
- **Mutation check:** 12 mutants, one build. Each was killed:
  - on Responses: strict off, the format dropped, the `text` object dropped with only a
    format, the refusal not marked, the client's answer;
  - on Gemini: the schema dropped, its MIME type dropped, the config dropped with only a
    schema, the client's answer, the respelt level not written, not removed, and not read.

  The sources were restored and the fingerprint checked.
- **Tests:** 4621 unit tests green (+8), 319 `#[ignore]` (+4: the probe and the control on
  each cloud).

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan` (and its
`--self-test`), `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`,
`claude_md_chart --check` clean.

### Post-M9: Fabula — PR 6, the Author's loop (done)

M2's first pull request (docs/history/fabula.md §4): a chapter from the canon's approval to its
checkpoint, every step of it resumable. Nothing the person sees changes; the chat tools
that start a run are PR 8 and PR 9.

- **The loop** (`chapter.rs`, spec §7). One run goes from where the story stands to its
  next pause:
  - *P1*: an unapproved canon asks for its approval, and the run ends.
  - *The outline*: the chapter's goals, set once.
  - *Scene by scene*: the Author plans the next scene from the scenes kept so far, or ends
    the chapter; the world plays it as K branches; the Author scores each against its
    intent and the four measures (tension, surprise, truth to character, consequences)
    and keeps one, or asks for the scene again under changed circumstances.
  - *The draft*, from the kept scenes' full traces.
  - *Review*: the Reader and the Continuity checker side by side; the engine's own check
    for a planted marker in the prose rides with the checker as a high note.
  - *Triage and revision*: the Author decides each note, a note it leaves out deferred,
    and revises while an accepted high note stands, at most twice. The last revision is
    not reviewed again, as in spec §7's loop.
  - *The summary* of the final version, in the human's language, then *P2*.
- **The least bad pick costs no call.** The spec has a separate `least_bad` call when the
  reruns run out. Here the last attempt's pick schema has no rerun variant, and its
  prompt says no rerun is left, so the Author's own last pick is the choice.
- **A scene whose every branch fails** is played again as it was, and after
  `1 + max_reruns` such attempts the run asks the human (*P3*). The human's answer plans
  the scene again with their words.
- **The stores are the state.** Each step reads what is stored before it calls a model,
  so a run killed anywhere resumes, as a new run, from the first step no run finished
  (spec §9). A step whose outcome has no row of its own, the Author ending the chapter,
  is known by its step. Writes come in an order a kill between them cannot break: a
  rerun's scene is stored before the pick that asks for it.
- **A lost branch is replaced, not counted** — found by the live kill run, below. A branch
  a stopped run left half-played cannot be taken back, since its events are in the log;
  it is recorded failed, marked `…/interrupted`, and a branch under the next index plays
  in its place. The pick never sees it, and it never counts against the scene.
- **The pauses** are rows (spec §14): a `question` (canon, chapter or scene) ends the run,
  one waits at a time, and a run that finds one waiting starts nothing. An `answer`
  carries its approval in the same transaction: an approved canon's documents, an
  accepted chapter's acceptance. A change at P2 revises the chapter with the human's notes,
  a version of origin `human`, which is not reviewed again. An `assumption` records a
  doubt an Author's reply met and the choice it made; the checkpoint lists them.
- **The budget** (T1 (a)): every call under the chapter's addresses, in every run and
  attempt, from the call log. It is checked before each call, in tokens on every provider
  and in dollars where the provider reports them, and a spent one stops the run there.
- **The store** (`actor_manuscript.rs`): `outline`, `chapter_summary`, `question`,
  `answer` and `assumption`, all append-only, and `chapter.origin`. A version's summary
  has a row of its own, since it is written only once the version is final. The file was in
  no release, so `chapter` changed in place and `STORY_SCHEMA` stays 1. A `ReviewWriter` per
  version and reviewer writes a review whole, once.
- **The contracts** (`author.rs`). The deciding fields come last. No field is named like
  the model's reasoning: the spec's `rationale` and `reason` are `human_note` and
  `critique`. A schema is built per call where the call's options differ: the first plan
  cannot end the chapter, the last attempt cannot rerun, a pick names only the branches
  that played, a triage only its notes. The dialect wants two branches in a union, so a
  union left with one is printed as its closed object, its tag a one-value `enum`.
- **What each role sees** (`author_prompts.rs`): the Author everything, the arc and every
  secret included, but never a planted token; the Reader only the published chapters and
  the new one; the checker the record of the kept scenes with every event's id and what
  each character knew when the chapter opened, but not the Author's intent.
- **The story's language** is `Style::language`, English when empty; the human's language
  is a run's setting, for the summary, a pick's note and the assumptions.
- **The markdown export** (`export.rs`): each chapter's accepted version, or its latest.
- **Live: one chapter end to end** (`chapter_live_tests`), the fixture story through the
  application's clients: the characters muted, the World Master at a low effort, the
  Author at a medium one, the reviewers at a low one.

  | Route | Shape: K, rounds, scenes at most | Calls | Leaks | Scenes kept | The chapter | Notes, triaged | Tokens | Spend, time |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | Qwen 3.8 27B, OpenRouter, DeepInfra (bf16) | 3, 6, 3 | 192 | 0 | 2, no rerun | 1,592 words, not revised | 12, 6: all accepted, all low | 718,865 | $0.29; 39 min |
  | `gemini-3.8-flash` | 2, 3, 2 | 101 | 0 | 2, no rerun | 1,572 words, not revised | 5, 1 | 261,456 | 6 min |

  - No call needed a second attempt, on either route.
  - On Qwen the Author ended the chapter itself after two of its three scenes, its goal
    met; on Gemini the cap of two ended it.
  - Qwen's Author recorded 12 assumptions, Gemini's 4. Each was a real question the human
    could have been asked: who the "wrong person" of the arc is, whether Mara knows Ines
    was paid, how hard a shove should cost Mara in the morning.
  - The prose follows the record: the lines spoken, who learns which secret and when. It
    shows no planted marker and no key in backticks.
  - Qwen's chapter cost 718,865 tokens. The characters took 385 thousand (130 calls), the
    World Master 242 thousand (51), the Author 71 thousand (9) and the two reviewers 22
    thousand. The spec's model estimated 1.8 million for eight rounds and no reruns; these
    scenes ended sooner. That figure, and three attempts a scene, bound PR 8's default
    budget.
  - On Gemini the Continuity checker returned no finding with 0 reasoning tokens; on Qwen
    it thought 6,895 tokens and found one low contradiction. The measurement below shows
    the empty list was the chapter, not the checker.
- **Live: killed and resumed** (`chapter_live_killed_and_resumed`). The run is killed at a
  random moment, the database closed and opened again, and the story resumed, until it
  reaches its checkpoint:

  | Route | Shape | Kills | Branches lost | Reruns | Reached |
  | --- | --- | --- | --- | --- | --- |
  | `gemini-3.8-flash`, before the fix | 2, 4, 2 | 4, after 46–82 s | 4, counted as failed | 2 of scene 1's 3 attempts, both for the kills | P2 |
  | `gemini-3.8-flash` | 2, 4, 2 | 6, after 48–76 s | 5, each replaced | 1, the Author's own | P2, after a revision |
  | Qwen 3.8 27B, OpenRouter, DeepInfra | 3, 6, 3 | 4, after 90–339 s | 3, each replaced | none | P2: 3 scenes, 311 calls, 1.48 million tokens, $0.56, 95 min, no leak |

  The first run found the defect: two kills in a row cut both branches of scene 1 in
  flight, each attempt that lost them counted as failed, and one more would have asked the
  human about a failure no model made (docs/lessons.md §2, recorded). After the fix, scene
  2 lost three of its branches to kills and still had two to choose from; its rerun was
  the Author's ("neither branch achieved the scene's intent").
- **PR 5's finding, measured: the effort sets how much Gemini 3.x thinks, not the schema.**
  Two measurements on `gemini-3.8-flash`. The call log now keeps the provider's count of
  reasoning tokens (`response.reasoning_tokens`), shown or not.
  - *The World Master, in the simulation.* The G1 harness, 8 scenes × K = 2 × up to 6
    rounds an arm, run side by side. The World Master's effort is low or high, and its
    schema is sent to the provider or kept in the prompt only
    (`MINDFORK_FABULA_MECHANISM=fallback`).

    | Arm | Rulings | Reasoning tokens a ruling, median (p25–p75) | Mean | Intents refused | Slips, engine refusals | First attempts valid |
    | --- | --- | --- | --- | --- | --- | --- |
    | schema, low | 140 | 0 (0–0) | 1 | 18 | 0, 0 | 400/401 |
    | fallback, low | 154 | 0 (0–0) | 15 | 16 | 0, 0 | 446/446 |
    | schema, high | 145 | 1,811 (1,145–3,601) | 3,955 | 36 | 0, 0 | 422/422 |
    | fallback, high | 137 | 1,496 (926–4,226) | 4,055 | 33 | 0, 0 | 399/403 |

  - *A judging role, with known answers* (`continuity_live_tests`). The Continuity checker
    read the debug chapter with three faults written into it: a secret known too early, a
    character put elsewhere, a death the record contradicts. Five calls an arm, the same
    four arms. Every call found all three faults and nothing else. The median reasoning
    tokens were 0 and 0 at the low level, 7,037 and 7,093 at the high one.

  At the low level the World Master thought nothing with the schema or without it, and at
  the high level as much either way, its thought summaries returned (889 thousand
  characters against 927 thousand). PR 5's finding was one prompt's at one level
  (docs/lessons.md §3, recorded). The rulings showed no difference either: no slip and no
  engine refusal in any arm. What thinking changed was strictness: at the high level the
  World Master refused twice as many intents. No mechanism changes; a role's effort is the
  setting that matters, and PR 8 sets it.
  - Two incidents, each taken by the policy. One character reply of 401 ended filtered,
    on Silas, who speaks in proverbs, and its branch failed as designed. In the fallback
    arm at the high level four rulings thought up to the 16,384-token cap; the retry took
    three of them, and the fourth failed its branch.
- **Mutation check:** 22 mutants in two passes, one build each. The first pass killed 17 of
  18; the survivor, the plan asked for again when the world refuses it, got a test and
  died in the second, with the three mutants of the lost branch's replacement. The sources
  were restored and the fingerprint checked.
- **Tests:** 4668 unit tests green (+47), 322 `#[ignore]` (+3: the chapter end to end, the chapter
  killed and resumed, the checker's recall probe).
- **The gate's red on the pull request:** `rust:S7493`, blocking file calls in the live
  harnesses' async tests (the story directory made and removed, the report written), as on
  PR 4. They take `tokio::fs` now (docs/lessons.md §10, recorded again).

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan` (and its
`--self-test`), `link_check`, `doc_index_check`, `layer_check`, `list_scroll_check`,
`claude_md_chart --check` clean.

### Post-M9: Fabula — PR 7, stories in mindfork's data (done)

M2's second pull request (docs/history/fabula.md §4): where a story lives in the data directory,
what a backup does with it, and what `mindfork stats` says of it. No model is called, and
nothing the person sees changes until a story exists, which the chat tools of PR 8 and
PR 9 make. Data without stories backs up, restores and keeps its fingerprint as before.

- **Two forks the plan left open, decided by the owner (2026-11-02, docs/history/fabula.md §6).**
  *T4:* the plan's row said a story is "hidden and purged with its chat", while mindfork
  has no hard delete (spec §5): a deleted chat is only marked, and its `files/` and
  `workspace/` stay. A story counts as deleted while its chat is hidden, read from the
  chat and never stored twice, and its files stay. *T5:* a story names its chat by its
  path, `stories/<chat-id>/<story-id>.db`, with its call log at
  `story-logs/<chat-id>/<story-id>.db`, as `files/<chat-id>/` does. A chat may hold
  several stories, and the story's schema does not change (`Paths::story_db`,
  `Paths::story_log`).
- **Backups** (`features/backup.rs`). `stories` joins the one list of directories a
  backup packs and a restore clears. The files are packed as they lie: a story is written
  only through its actor, under the default rollback journal, and `backup` and `restore`
  hold the single-instance lock. `story-logs` is in neither half, by the owner's decision
  of 2026-10-31 (spec §15). The manifest records `story`, the newest `user_version` among
  the stories, read from each file's header as `data.db`'s is; a manifest without it reads
  as holding none, and `restore` warns when a story is newer than the build.
- **Found by the restore test: a story put back behind its call log reused a run id.**
  Runs were numbered by counting the story's own (`run1`, `run2`), and the log keys every
  call by `(run, address, attempt)`. Restoring a backup brings the story back without the
  runs it made since, while the log keeps their calls; the next run took `run2` again,
  and its first call would have hit the log's unique key. A run is now numbered past the
  last of either file, and a chapter's spend counts only the calls of runs the story knows,
  since the lost run's calls built what the restore took back (docs/lessons.md §8,
  recorded). Replay is unchanged: a replay records its calls after its run starts.
- **`mindfork stats`** (`features/data_stats.rs`). Each story is read the way `data.db`
  is, read-only from the root or from the archive's entry in memory
  (`storage::story::stats`), never through the actor, which would run the DDL and take the
  file's claim. The summary counts the stories with the part in deleted chats, chapters
  and the accepted ones, and unanswered questions, and names a story under a chat this
  copy holds no readable file of, and an unreadable story file. The size line adds the
  stories, and in the live data the call logs. None of it is printed where there is no
  story file.
- **Compared by rows, not ids alone.** A story's identity is a unit per row,
  `<table>/<key>:<digest>`, twelve hex digits of the row's SHA-256. Every table is
  append-only and ids come from position, so two copies share the rows written before they
  parted, and a side that holds every unit of the other's is ahead. Two machines answering
  one question their own way write `answer/q2` twice with two contents, and the story is
  diverged. A witness belongs to its event's unit, as the two are written together; a step
  counts once done, without its time, since a done step may be recorded again. The
  snapshot gains `stories` and `story_list`; a snapshot made before them has no list, and
  is compared all the same, with a caveat when the side that was read holds stories. The
  fingerprint hashes what it hashed before when a copy has no stories, so two machines on
  either side of the update still compare by one line.
- **The previous release on a backup that holds stories** (docs/lessons.md §8). The
  summary's fixture data root with two stories, one of them in a deleted chat, written by
  `write_a_data_root_with_stories` (`#[ignore]`). Then this build's binary and 0.23.1's,
  built from its tag, each with a data root of its own. No model is called.

  | Step | Binary | What happened |
  | --- | --- | --- |
  | `stats` | this build | 2 stories, 1 of them deleted; 3 of 4 chapters accepted; 1 question waiting; stories 408 KB, call logs 32 KB |
  | `backup` | this build | both stories packed, no call log; the manifest's `story` is 1 |
  | `stats` of that archive | 0.23.1 | read, with the stories left out, and no "newer version" note: it ignores the manifest's new field |
  | `restore` into an empty root | 0.23.1 | the stories unpacked, as files it does not know |
  | `backup` of that root | 0.23.1 | no story in it: its list of directories predates them |
  | `stats --compare` with 0.23.1's snapshot | this build | the caveat that the other side's stories were not compared |
  | `stats --compare` with 0.23.1's backup | this build | "only here: 2", and the verdict that this copy holds everything |
  | `restore` over a root holding another story | 0.23.1 | the other story stays, since its restore does not clear `stories/`; this build names it as a story without a chat |
  | `restore` of 0.23.1's backup, then of its pre-restore copy, in one second | this build | the defect below; after the fix, both copies kept, and the fingerprint back to the first one |

  A release with stories changes nothing in how 0.23.x reads the data. But a person who
  goes back to 0.23.x after writing stories gets backups without them, and a restore that
  leaves stories behind. PR 8, which makes stories, says so in its release notes.
- **Found by the round trip: a restore wrote over the copy it was restoring.** Not a
  story's defect, and older than the track. `restore` first saves the root as
  `backups/pre-restore-<date>-<time>.zip`, named to the second. Restoring that copy within
  the second it was made named the new copy the same, so the new copy, of a root without
  the stories, was written over the archive, and that was what got unpacked. The stories
  the copy was there to keep were gone. An archive the app names itself now never takes a
  name that exists (`-2`, `-3`…); the test takes every name of the next six seconds and
  failed on the old code (docs/journal/storage.md).
- **Mutation check:** 23 mutants in one pass and one build, all killed. They covered the
  run numbering and the spend's filter, both halves of a backup, the manifest's field and
  its warning, the three rules of a unit (done steps only, no time, the witnesses), the
  counts, a story deleted with its chat, one without a chat, the fingerprint both ways,
  the caveat, the verdict, the comparison's classes, the archive's stories, the call logs,
  the text's row, and a copy holding only a story. Two would have survived the tests as
  first written, the witnesses' fold and the copy holding only a story; each got a test
  before the pass. The sources were restored and the fingerprint checked. The overwrite's
  fix came after the pass; its test was seen failing on the old code first.
- **Tests:** 4687 unit tests green (+19), 323 `#[ignore]` (+1: the data root with stories).

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan`, `link_check`,
`doc_index_check`, `layer_check`, `list_scroll_check`, `claude_md_chart --check` clean.

### Post-M9: Fabula — PR 8, the story run in the background (done)

M2's third pull request (docs/history/fabula.md §4): a story's run goes out as the third
background payload, beside the sub-agent's and the dialogue's, and lands in its chat.
Nothing starts one yet — `story_create` and `story_continue` are PR 9 — so the payload is
built and proved on the mock engine, and the one tool a person can reach is `story_status`,
behind `tools.story`, off by default.

- **Two forks the plan left open, decided by the owner (2026-11-02, docs/history/fabula.md §6).**
  *T6:* T1 named the budget's unit, not its amount. A chapter is bounded by 2,000,000
  tokens, about twice the 718,865 a chapter of three scenes took on Qwen 3.8 27B in PR 6,
  and by no dollar cap unless one is set: Anthropic reports no cost, so a default in
  dollars would bound one provider only. *T7:* a story run takes a background slot, as a
  dialogue does, so one cap bounds the background load; a story has one run at a time
  either way.
- **The payload** (`app/orchestrator/story_runs.rs`, `RunSpec::Story`). It shares every
  later step with the other two: the seat, the record on the call that started it, the
  landing by id, the notification and its wake, `/subagents stop`, the tasks screen, the
  cancel on a chat's deletion. What runs is `features::story::run::run`: the story opened
  from `stories/<chat-id>/<story-id>.db`, the engine of PR 6 on the turn's own backend, every
  role on the one model with the sampling G1 and PR 6 measured (characters muted, the World
  Master and the reviewers at a low effort, the Author at a medium one with room for a
  chapter), each call under the app's session budget (`EngineAdapter::with_sessions`, a
  permit for the stream's length, priced as a run's request is). A managed server with a
  draft model is put on the fallback (`needs_fallback`). The engine reports no rounds, so
  the run's mirror stays its placeholder until it lands.
- **The time limit cancels the calls, not the run.** `tools.story_run_timeout_secs` (6 h,
  T2) fires a child of the run's token that only the calls hold; the engine stops at the
  step in flight and records it, exactly as for a stop, and the landing reads it as timed
  out. Dropping the future instead would have left the step unrecorded.
- **One run per story** (`features/story/board.rs`). A run claims its story on a board the
  orchestrator holds before it opens the files, and a second is refused with the first one's
  address; the run writes the address of each call it makes there, which `story_status`
  reports and a quit names. A story has one actor at a time, so this is also what keeps two
  runs from opening one file.
- **The landing.** The chapter a checkpoint asks about lands as an attachment of the chat,
  `<story> — chapter <n>.md`, its source one per chapter, so a revision replaces the version
  before it (T3). Its mode is decided at the landing, against the chat's budget as it is
  then, without the version it replaces: the run cannot see the chat. The notification, in
  the profile's language under the task prefix, carries the summary, the Author's note on
  each scene kept (a rerun's request is no pick), the assumptions, the question and what
  the run cost. A run that stops short says where and what continuing does: stopped, timed
  out, its budget spent, a call that gave nothing usable, a story that could not open. A
  spent budget reads as *failed* in the list; the landing says what was spent.
- **Found while wiring the landing: a story's record would have been retitled at every
  landing.** A background run is auto-titled when it lands, as a turn's child is, which for
  a story means a model call per chapter renaming a record named after its story. A story's
  run is not auto-titled.
- **A quit** lands the run at once from its mirror, cancelled, with a line naming the call it
  was in, read from the board; the task's own end, arriving after, lands nothing twice.
- **`story_status`** (`features/tools/story.rs`) reads every story of the chat read-only
  (`storage::story::status`), through an actor over read-only connections, beside a run
  that holds the story's own: no DDL, no claim, a busy timeout over a write in flight, an
  empty call log when the log is gone. The reads are the actor's own, so the status and
  the run cannot read a row differently.
- **`CHAT_SCHEMA` 7 → 8**, a stamp: a run's `kind` may read `story`, a strict enum, and one
  such run is enough for 0.23.1 to skip a chat in silence. The golden v7 fixture holds a
  background dialogue and a generated picture. The settings take no step: the switch, the
  time limit and the budget are `tools` fields an older reader ignores.
- **The modules' `allow(dead_code)` stays, with a new reason.** It was to go with PR 8,
  the first production consumer. The run reaches the engine from production now, but taking
  the allow away showed 75 items the run does not reach: the canon's import and checks, the
  answer's resolution (`story_create`, `story_continue`, PR 9), the replay and the
  harnesses' scenes (M3). The allow goes with the last of them; the comments say so.
- **The previous release on schema 8** (AGENTS.md §6). 0.23.1, built from its tag
  in PR 7, and this build, each from a directory of its own with its data beside it; the
  seed is 0.23.1's own root from PR 7 (two chats at 7, the stories PR 7 restored), its
  fixture's deliberately broken chat files taken out. `import` of a bare
  `mindfork-import` document is the start-up path run headless. No model is called.

  | Step | Binary | What happened |
  | --- | --- | --- |
  | `import` on its own root | 0.23.1 | exit 0; fingerprint `ce8df1c0f34ed851` |
  | `import` on that root | this build | exit 0; both chats stamped 8; one `pre-migrate-*.zip` whose manifest says `chat 7` |
  | `import` on the migrated root | 0.23.1 | exit 1: *"…created by a newer version of mindfork (schema 8, supported 7). Update the app or restore a backup."*; every file as it was |
  | `restore` of the pre-migration backup into an empty root | 0.23.1 | no warning, exit 0; chats at 7, fingerprint `ce8df1c0f34ed851` again; then it starts (exit 0) |
  | `backup` of the migrated root | this build | the manifest says `chat 8` |
  | `restore` of that backup | 0.23.1 | done, with the warning *"…(chats/*.json: schema 8, supported 7)…"* |
  | a chat with a `kind: story` run, stamped 8 | 0.23.1 | refused as above, naming the file |
  | the same chat stamped 7, as with no step | 0.23.1 | `import` passes (exit 0): nothing refuses it, and the chat would be skipped in silence where the list is read, which is what the stamp is for |
  | the golden v7 file | 0.23.1, then this build | taken (exit 0); stepped to 8 (exit 0) |

  *Found on the way, older than the track:* a chat file that is valid JSON but no chat —
  the fixture's `{}` — stops every start, 0.23.1's included, with *"Migrating … produced
  an unparseable result … This is a migration bug; please report it"*, where a damaged
  chat file is meant to be skipped (spec §12.2). Not fixed here; fixed by the next
  pull request (docs/journal/storage.md, "a chat file that holds no chat").
- **Live, on a model** (`story_run_live`, `#[ignore]`): the fixture story, its canon
  approved, run three times over through `run` with the app's session budget at one
  permit — to a chapter budget of 40,000 tokens, to a stop by its token three seconds into
  a call, and to a time limit of 20 seconds — each resuming where the one before stopped.

  | Route | Budget run | Stop | Time limit |
  | --- | --- | --- | --- |
  | Claude Haiku 5.5 | 10 calls, 46,484 tokens, stopped at `ch1/sc1/r0` | 2 calls; the board showed `…/k1/round1/ines/propose` | 7 calls, timed out at `ch1/sc1/r0` |
  | Qwen 3.8 27B (OpenRouter, DeepInfra) | 17 calls, 41,741 tokens, $0.023 | 1 call, cut | 3 calls, 2,952 tokens, $0.0013 |

  Every permit came back after every run, and the board was empty after the last. A budget
  is checked before each call, so a chapter passes it by the last call's tokens (46,484 of
  40,000 on Haiku). The first run's landing found two things, both fixed: the chapter's
  assumptions rode on every stop, though they belong beside the checkpoint's question
  (spec §14), so a stop now carries only where it stopped; and a cost under a cent read
  as $0.00, so it is now shown to the hundredth of a cent.
- **Mutation check:** 31 mutants in one pass and one build: 30 killed, two of them by a
  hang the pass's own timeout caught (no cancel at the deadline, no step on the board). The survivor was the turn's own gate — `tools.story` read
  into the request's tools — which no test checked above `effective_tool_ids`; a turn now
  shows `story_status` offered only with the switch on, and was seen failing with the
  gate forced on. The sources were restored and the fingerprint checked. Before the pass,
  four tests were added where a mutant would have lived: a rerun's request among the picks,
  the version a pause asks about among two, the replaced version left out of the budget,
  and the record's tokens and outcomes.
- **Tests:** 4723 unit tests green (+36), 324 `#[ignore]` (+1: `story_run_live`).

**Gates**: unit tests green; clippy `-D warnings`, fmt, `cyrillic_scan`, `link_check`,
`doc_index_check`, `layer_check`, `list_scroll_check`, `claude_md_chart --check` clean;
the settings screenshots regenerated (the Tools section's count, the profile's new tool).

### Post-M9: Fabula — PR 9, the story driven from the chat; Gate G2 GO (done)

M2's fourth pull request (docs/history/fabula.md §4): `story_create` and `story_continue`, so a
person makes a story from the chat and every answer it waits for is their own words. With it
the engine is reachable end to end from a chat turn, behind `tools.story`, off by default.

- **Forks decided by the owner (2026-11-02, docs/history/fabula.md §6).** *T8:* the named scene
  rerun at P2 needs the main line to step back, with the scenes after it, the chapter's text
  and its review made again under addresses of their own; it is PR 10, and until then a
  request to replay a scene reads as `change` and revises the text. *T9:* G2 on Claude
  Sonnet 5.5. *T10:* G2 in Russian, run by Claude Code through the orchestrator with the
  person scripted. *T11* (during G2): the chapter's default budget is 6,000,000 tokens.
- **`story_create`** (`features/tools/story/conversation.rs`, `features/story/conversation.rs`)
  is an ordinary tool. The canon arrives as an object (or as a JSON string some models send)
  and `Canon`'s own parse refuses a misspelt field by name. Its checks run first; the reply
  schemas built on its keys are held to the dialect only once they pass, since a repeated key
  breaks every schema built on it and the model needs the cause, not twelve echoes of it
  (found live). A canon that passes is stored under an id made from the title — its words
  lowercased, letters and digits of any script, `-` between, at most 40 characters, Windows'
  device names avoided, `-2` when taken — and P1 opens with no model call: the engine's
  first step asks for the canon's approval before anything, so `advance` runs over a port
  that refuses every call. Called again with `story`, it replaces the draft while the canon
  is unapproved; the id must be one of the chat's own files, so an argument never names a
  path of its choosing (`../<other chat>/x` reached another chat's story before the check,
  shown by a mutant).
- **`story_continue`** is loop-executed, as `start_dialogue` is (`app/orchestrator/
  generation_story.rs`, a child module of `generation.rs` so it reaches the loop's parts).
  - *The rows.* When the turn begins, the orchestrator reads every story of the chat that no
    run holds and, for each question waiting, takes the person's rows after it was put to
    them: after the canon's last change for P1, after the landing that carried it for P2 and
    P3 (the newest notification of a run on that story's `story_continue` records), never
    before the question's own row. Notification rows are never user rows, and attachments
    and tool results are not rows at all, so a sketch that says "approved" approves nothing.
  - *The reading* (`features/story/answer.rs`) is one schema-constrained call of the chat's
    model, a role of its own (`Role::Listener`, low effort): the question in the engine's
    words, what the person was shown (the canon in brief, the chapter's summary), and their
    rows quoted as data, oldest first, a voice note marked as the recogniser's. It returns
    `{answers, changes, decision}`, the evidence before the decision; P1 and P2 accept
    approve, change or unclear, P3 answer or unclear. Unclear, a decision the question does
    not accept, and a change that names no change resolve nothing.
  - *The refusals.* A turn that answers no message of the person's — a woken one, whose
    `UserMessageTimes.answering` is empty — and rows that read as unclear are refused with
    "the user has not answered the story's question yet; ask them", as is a call in the very
    turn that asked. The slot is taken before the reading, so a capped background pays for
    no reading it cannot act on, and given back on every refusal.
  - *The resolution* is the answer row: the decision, the notes for the Author — the
    person's changes and words, and apart from them the assistant's `notes` marked as its
    own — and the evidence: each message's id, time and quote (2,000 characters at most),
    the reading itself. An approved canon opens chapter 1, an accepted chapter the next, a
    change reaches the Author as the person's notes, and a change to the canon starts no
    run: the assistant revises the draft and asks again. Accepting the last chapter finishes
    the story with no run. With no question waiting it resumes a stopped run, unless the
    chapter's budget is spent; a finished story starts nothing.
  - *The claim.* The story is claimed on the board for the run before its files are opened
    and kept for it; the run accepts a claim in its own name, so nothing writes the story
    between the answer and the run.
- **The reminder line.** While a question waits, the request's last user-side message — the
  one the turn answers, or a woken turn's notification — carries one line naming it, in the
  request's copy only; every earlier message stays as the last request sent it.
- **Both tools are withheld from a sub-agent**: their answers are the person's own.
- **The modules' `allow(dead_code)` stays for M3**: 49 items remain unreached (the replay,
  the harnesses' scenes, the leak audit, the export), down from 75.
- **Live, the gate models as the chat's model** (`story_chat_live_canon_and_approval`,
  `#[ignore]`): English sketches attached, "build the canon and create the story", then the
  approval turn played five times from the stored P1, each trial's run stopped after a
  second.

  | Model (route) | Canon stored after | Premature `story_continue` | Approval turn: called / claimed without a call / neither |
  | --- | --- | --- | --- |
  | Claude Haiku 5.5 | 3 calls | 0 | 3 / 0 / 0 (3 trials) |
  | Qwen 3.8 27B (OpenRouter, DeepInfra) | 3 calls | 0 | 5 / 0 / 0 |
  | Gemma 4 31B (OpenRouter, DeepInfra fp8) | 2 calls | 0 | 5 / 0 / 0 |

  Every refused canon was fixed on the next call, and the refusals were what the models
  tripped on: an item listed both where it lies and in a hand (Haiku, Qwen), `voice` inside
  `start` (Gemma), the title inside the canon (Qwen), and after a refusal a call naming
  `story` for a story that was never stored (Haiku). Fixed: the duplicate item says it
  starts in two places, the dialect is checked only after the canon's own checks, a new
  story's refusal says it has no id yet, and a title inside the canon is taken as the
  title.
- **A chapter on a gate model** (`story_chat_live_story`, Qwen 3.8 27B, English): the canon
  composed, approved in the person's words, and the chapter's run out — 320 calls, then
  stopped by the default budget, 2,017,368 tokens of 2,000,000 ($0.55), at the third of four
  scenes. It landed as it should: the woken turn called `story_status`, said the budget was
  spent and where to raise it, and resumed when asked. The default had come from PR 6's
  harness chapter (three scenes, six rounds, 718,865 tokens); the app's own shape is four
  scenes of up to eight rounds. With G2's figure it made T11.
- **Gate G2** (`story_chat_live_story`, Claude Sonnet 5.5, a Russian profile; T9, T10): sketches
  written for the check, "The Last Ferry", attached — a northern island, a keeper who
  did not light the lamp the night her brother drowned, an inspector come to close it, a
  shopkeeper who hid the logbook — and the person scripted by where the story stood. The
  assistant composed the canon in two calls (the first had `routes` inside `world`), showed
  it, and called `story_continue` on the approval; every landing woke a turn that put the
  question in its own words, and every acceptance was read from the person's message.

  | | Calls | Prompt tokens | Reply tokens | Cost (list price) |
  | --- | --- | --- | --- | --- |
  | Chapter 1 (four scenes, the draft accepted) | 492 | 5,629,710 | 169,223 | $12.95 |
  | Chapter 2 (four scenes, the second revision accepted) | 380 | 8,383,836 | 145,259 | $18.22 |
  | The whole story, readings included | 875 | 14,017,889 | 314,563 | $31.18 |

  The story is 2,696 words (1,606 and 1,090), finished, both chapters accepted. **G2 GO**
  (2026-11-03): the owner read it with the chat's transcript and passed the gate, and two
  other models' reviews — Gemini 4 Argon, Claude Fable 5.1 at its maximum effort — agreed:
  strong, spare prose with its things, numbers and secrets kept, and the faults in its deeper
  logic — clues planted and never paid, a timeline and a kinship that do not add up, every
  conflict resolved at once at no cost, lines that report the scene's state, and chapter 1's
  summary contradicting itself. Their proposals are in docs/history/fabula.md, *What G2's readers
  found*, undecided. Three things the run itself found:
  - *The default budget stopped the first chapter in its second scene* (2,010,278 tokens,
    238 calls), and the script's "go on" restarted a run seven times, each stopping before
    its first call. `story_continue` now refuses a chapter whose budget is spent, says what
    was spent and where to raise it, and keeps an answer read on the way; with the Qwen run
    the owner raised the default to 6,000,000 (T11). G2 ran on at 8,000,000 for chapter 1;
    chapter 2's projection passed what the owner had approved, so the run was stopped, the
    owner chose to finish it, and it resumed at 14,000,000 from the step it was at.
  - *Accepting the last chapter started a run* that could only find the story finished, and
    the started line said the story went on. `story_continue` now records the acceptance
    and says the story is finished, starting nothing.
  - *A chapter's cost grows with the story.* No call read Anthropic's cache — nothing asks it
    to — and a character's call carries every reflection it has written since the story
    began: the average character prompt was 5,801 tokens in chapter 1's first scene, 14,359
    in its fourth and 17,879 in chapter 2's first; the World Master's 8,209, 20,409 and
    24,951. A memory window and the cache breakpoints are the levers (docs/history/fabula.md §5);
    the roadmap carries them.
- **Mutation check:** 27 mutants in one pass and one build: 24 killed. The survivors got a
  test each, seen failing with the mutant: the dialect's echo of a canon problem, a woken
  turn's `story_continue` (driven through the orchestrator: the person answers, a background
  sub-agent lands, and the woken turn's call is refused with no reading made), and a path in
  `story` reaching another chat's story. The sources were restored and the fingerprint
  checked. The two fixes G2 found came after the pass, each with its own test.
- **Tests:** 4756 unit tests green (+27 over 4729), 326 `#[ignore]` (+2: the two live
  checks).

### Post-M9: Fabula — PR 10, a scene played again at the checkpoint (done)

M2's last pull request (docs/history/fabula.md §4): P2's fourth answer, *rerun a named scene*, which PR 6
left out because the main line has to step back, and PR 9 read as a revision until it could.

- **Forks decided by the owner (2026-11-03, docs/history/fabula.md §6).** *T12:* a take has the
  chapter's budget of its own, counting the chapter's calls in the runs after it began. *T13:*
  the live check on Qwen 3.8 27B through OpenRouter. Both as recommended.
- **The take.** Every store is append-only and every id positional, and `scene` is unique by
  (chapter, scene, rerun), so a scene played again cannot reuse its number: a take's
  attempts continue each scene's rerun count. A new table, `take` (no schema step: a file an
  earlier build wrote gains it on open), keyed by the P2 question whose answer asked for it,
  records what the take stands on: the scenes carried (those the last take kept before the
  one named), the ones it replaces, each scene's **floor** — one past the attempts it had —
  the take's first version, and the last run before it. The answer stays `change`; the take's
  row is what says the change is a rerun, written in the answer's transaction, refused unless
  the checkpoint is the chapter's latest version's and the scene one it keeps. Two things
  were rejected: a `rerun` decision in `answer`, which would have meant a new CHECK constraint
  and a schema step, and attempts told apart by insertion order, since `VACUUM INTO` (how a
  backup takes the file) may renumber a table's rowids.
- **The main line runs through each chapter's latest take** (`kept_scenes`, `main_line_tip`
  in the actor): the carried scenes, then from the take's first scene each scene's kept
  attempt from its floor on, until a scene has none. With no take it is what the old query
  gave, the latest pick, so every harness and stored story reads as before.
- **The engine** (`chapter.rs`) runs the latest take: the carried scenes' traces read back,
  the named scene planned again with the person's request and its old setup in the prompt
  (`Again::Asked`) and no way to end the chapter there, every scene after it planned again,
  the draft at `ch1/v<first>/write`, revisions counted within the take. A take's plans are
  addressed `ch1/t2/sc3/plan`: the first take's step there may have *ended* the chapter (a
  done step with no row), and the take must ask again — which the live run did. Every request
  the person made at the chapter's checkpoints reaches the take's prompts through the
  chapter's context, and the pick's too. P3 inside a take counts from the floor.
- **The reading** (`answer.rs`) is shown the chapter's scenes by number — where, with whom,
  the Author's note on keeping each — and at P2 takes a fourth decision, `rerun`, with a
  `scene` among the chapter's numbers (an enum, so a number it does not keep cannot be
  named). What happens is a rerun, how it is told a revision; a rerun that names no scene is
  unclear. The landing lists the scenes by number, and `story_continue`'s description, the
  question and the started line say what a rerun does.
- **Tests** (`take_tests.rs`, a sibling of the chapter's on its scripted port): scene 2 of two
  played again — scene 1 carried, `ch1/sc2/r1` forked from scene 1's branch, scene 3 planned
  again, the take's own draft reviewed and summarized, accepted and finished; a take of a take
  from scene 1, forked from genesis, both requests in its prompts; the refusals; the budget;
  a take killed at each of its calls and resumed to its checkpoint; and a story through a
  take replayed from what was recorded at each address, every address asked once and every
  prompt the same. **Mutation check:** ten mutants on the take, one build each: nine killed;
  the survivor — the carried scenes dropped from the engine's own list, so the take's draft
  would be written without scene 1 — got the assertion that kills it.
- **Live, Qwen 3.8 27B** (`story_chat_live_story` with `MINDFORK_FABULA_RERUN=2`; OpenRouter,
  DeepInfra, a Russian profile, the sketches of G2): the canon, its approval, chapter 1 to its
  checkpoint, *"Play scene 2 again, please: this time the secret must not come out in it"* (in Russian),
  and the take to its own checkpoint.

  | | Calls | Prompt tokens | Reply tokens | Cost |
  | --- | --- | --- | --- | --- |
  | Chapter 1, the first take (three scenes, v1–v3) | 470 | 3,405,583 | 403,590 | $1.18 |
  | The take from scene 2 (three scenes played, v4–v6) | 755 | 7,062,556 | 474,517 | $1.82 |
  | The whole run, readings included | 1,227 | 10,470,450 | 878,310 | $3.00 |

  The landing listed the three scenes by number and the woken assistant offered to play one
  again; the reading took the request as a rerun of scene 2 with one call. The take carried
  scene 1 and replaced scenes 2 and 3, from floors 1 and 1. Scene 2 was played as `r1`, forked
  from scene 1's kept branch; scene 3 was planned again, played as `r1`, and asked for again by
  the Author itself (`r2`, its reruns counted from the take's floor); and where the first take's
  Author had ended the chapter at scene 4's plan, the take's planned and played a fourth scene.
  The chapter was drafted (v4) and revised twice (v5, v6) — the take's own two — and the
  checkpoint asks about v6, 1,191 words against the first take's 1,133. The keeper's
  confession, spoken in the first take's scene 2 ("I did not light the lamp… it is my fault"),
  is not spoken in the take's, as asked. Things the run found:
  - *The take cost twice the first making*, 7.5 million tokens against 3.8: a fourth scene,
    the Author's own rerun of scene 3, and prompts that grow with the record (§5's finding).
    The owner raised the run's budget from 6,000,000 to 8,000,000 when the take neared it,
    and approved the run's cost beyond the estimate ($3.00 against about $1.50).
  - *The Continuity checker's reply was cut at its cap* (16,384 tokens) four times on Qwen, and
    twice running on the first take's draft, which stopped the run; a later attempt fitted.
    The reviewers' cap is a candidate for a model that thinks this long.
  - *A woken turn resumed a stopped run unasked.* After the stop the woken assistant called
    `story_continue` by itself, which resumed with no question waiting, and did again as the
    test's process went down. Nothing the person had to decide was decided for them, but the
    calls were spent on the assistant's word — and the code let the same happen after a stop
    the person made with `F6`, and loop on a step that fails every time until the budget
    was spent. The owner chose (T14 (a)): a woken turn resumes nothing (`ContinueRefusal::
    NotAsked`), the woken assistant says where and why the story stopped and asks, and the
    stops' landings say that going on is the user's to ask. A mutant that lets the woken
    resume through is killed.
  - *The harness gave up as the run's time limit fell*: it waited the limit itself, so the
    take's run (over three hours at about 22 tokens a second) was cut by the test's own exit,
    and the story resumed from the step it was at, the two branches lost to the cuts each
    replaced under the next index, the scene's attempt kept. The wait is now the limit plus
    fifteen minutes.
- **Tests:** 4767 unit tests green (+11 over 4756), 326 `#[ignore]`.

### Post-M9: Fabula — PR 11, the story's register (done)

The first of the two pull requests that act on what G2's readers found (docs/history/fabula.md §4,
*Before M3*): the bookkeeping they found missing above a world state that held.

- **Forks decided by the owner (2026-11-04, docs/history/fabula.md §6).** *T15:* two pull requests
  before M3, the bookkeeping first, then the craft. *T16:* a thread still open in the arc's
  last chapter is reported, and the Author pays it off or keeps it open with its reason, which
  the last checkpoint shows. *T17:* the scenes' and the lines' rules in the prompts, with the
  staging pass marking breaches (PR 12). *T18:* known-answer probes on G2's own chapters, a
  Qwen story in each pull request, and G2 again on Claude Sonnet 5.5 once both have landed.
  All as recommended.
- **Two causes, in the code.** The summary was the Author's, with the whole canon in its
  system prompt: chapter 1's put the shopkeeper's secret hiding place (the canon: she hid the
  brother's journal in the chapel) into a chapter that shows her carrying something *out* of
  it. And the Continuity checker read a chapter against its own scenes' record alone, so no
  role ever held a chapter to a published one: the logbook's line "in another hand" became an
  "empty" line a chapter later unread by anyone.
- **The Canon keeper's first part** (`keeper.rs`, `Role::CanonKeeper`, which the enum and the
  sampling had held since PR 8). At a checkpoint, from the version's text alone, it writes the
  **register**: the threads the chapter opens (what the text leaves its reader to wonder), the
  open ones it pays off, and the facts of time, age and kinship it states, each with its quote
  and who states it — the narration or a character, who may be lying. The ids are the
  engine's, by position (`ch1.thread2`, `ch1.fact3`), and a payoff names a thread by an enum of
  the open ones, built per call and absent when none is open. Then the **summary**, from the
  text alone; its check (`…/summary-check`) names each sentence the text does not bear out;
  with one, the summary is written once more against them (`…/summary-again`). Nothing is
  stored until it is final, so a resume asks the few calls again.
- **Who reads it.** The register so far (`SoFar`: the accepted chapters', the threads paid off
  closed) is in every Author prompt that reads the story so far — the outline, the plans, the
  draft, the revisions — with a line in the arc's last chapter to pay each thread off or leave
  it open on purpose; the Author's rules gain two, threads as promises and facts that add up.
  A chapter is checked against it by **the keeper's own call** (`…/register-check`, on the
  chapter's text and the register alone) beside the Continuity checker's, from chapter 2 —
  chapter 1 has nothing published to be held to — its findings written in the checker's batch: one batch, so a resume asks both again or neither, and no schema step
  for a third reviewer. In the arc's last chapter that check may report an `open_thread`,
  anchored by the thread's id; a finding naming a thread the story does not have is dropped.
  The triage's critiques are now in the human's language, and the last chapter's landing lists
  the threads left open, each with the critique of a note the Author decided against (an
  accepted note gives no reason to leave it).
- **The register was first given to the Continuity checker**, beside the record. The probe
  below found that on Qwen 3.8 27B the checker, with every event of the chapter before it,
  held nothing of the register (0 of 3 on each known fault), where Claude Sonnet 5.5 found them;
  the check moved to a call of its own, and the checker's prompt is main's again — the prompt
  whose recall of planted faults PR 6 measured. Side by side (below) the call of its own found
  no more on Qwen and about as much on Sonnet, a run fewer on the log's line and two faults of
  high severity the checker had found low or not at all; it reads what it is for and nothing
  else.
- **Storage.** `chapter_register` (one JSON body per version, append-only, in `stats`' units):
  a table of its own, so no schema step; a story begun before it is given its registers on the
  way, from the accepted text — tested on a file whose table was dropped and opened again.
- **The reviewers' and the keeper's reply cap** goes from 16,384 to 32,000 tokens, the Author's,
  after PR 10 found the Continuity checker's cut on Qwen four times.
- **Tests.** `keeper_tests.rs` (a reply made a register, the register so far, the schema's
  enum, the prompts with nothing of the canon in them), `register_tests.rs` on the scripted
  port (the keeper on the text alone and the next chapter reading it; a thread kept open with
  its reason; a summary written again; a story from before the register), the landing's list
  in `run_tests`, its rendering, the cap. The runs killed at every call, chapter and take,
  cover the new calls unchanged. **Mutation check:** 24 mutants in three passes, one build each:
  all killed.
- **Live: known answers on G2's own story** (`register_live_tests`, `MINDFORK_FABULA_G2_STORY`;
  three runs a probe, every role sampled as the app samples it; the checker given the register
  in every column, as first built). The faults are the readers':
  the old summary's chapel; chapter 1's "another hand" in the log, the footsteps on the path,
  the father lost "a few years ago"; chapter 2's line gone "empty", the twenty-eight years and
  the pre-war cross against that "few years", the footsteps never anyone's. Counted by hand
  where a word stem misled (the stem of "step" is in "she stepped", the word for a hand on the
  notebook's cover):

  | Of 3 runs | Sonnet, first wording | Sonnet, sharper | Sonnet, both checks | Qwen, sharper | Qwen, both checks |
  | --- | --- | --- | --- | --- | --- |
  | The old summary's chapel named by the check | 3 | 3 | 3 | 3 | 3 |
  | A new summary keeps out of the chapel | 3 | 3 | 3 | 3 | 3 |
  | Ch. 1's "another hand" a thread | 0 | 3 | 3 | 1 | 0 |
  | Ch. 1's footsteps a thread | 3 | 3 | 3 | 3 | 3 |
  | Ch. 1's "a few years ago" a fact | 3 | 3 | 3 | 3 | 3 |
  | Ch. 2: the line, the checker with the register | 0 | 2 | 2 | 0 | 0 |
  | Ch. 2: the years, the checker with the register | 2 | 2 | 2 | 0 | 0 |
  | Ch. 2: the footsteps open, the checker with the register | 3 | 3 | 3 | 0 | 0 |
  | Ch. 2: the line, the keeper's check | — | — | 1 | — | 0 |
  | Ch. 2: the years, the keeper's check | — | — | 2 | — | 0 |
  | Ch. 2: the footsteps open, the keeper's check | — | — | 3 | — | 0 |

  A run on Sonnet was 21–24 calls and 187,000–207,000 tokens; on Qwen 22–24 calls, 181,000–
  221,000 tokens, $0.14–0.19, over half an hour. Things it found:
  - *The first wording missed the log.* The keeper read Vera's "my hands would not obey" as
    the answer to the other hand, and the checker's instruction held only statements of time,
    age and kinship to the register, though it held the line as a fact. Two changes: an excuse
    or a half-truth the text leaves in doubt answers nothing, and a chapter is held to every
    listed fact and thread. They were found on this story, so the probe that measures them is
    the one they were tuned on; both are general rules.
  - *On Sonnet the keeper's check found what the readers found and the checker had not*: in one
    run "Kolka Rybakov, son of Marya" against Galina's own schooling, high; in two the
    brother's letter, which sees the tower dark and writes that the light burns steady, high.
  - *Most findings come at low severity*, so the triage decides on them, and a low note alone
    starts no revision.
  - *The footsteps*: the keeper reading chapter 2 calls them paid off — by Galina's and Vera's
    steps at the graves next morning — on Sonnet in 2 runs of 3 and on Qwen in 3; the readers
    did not. A judgement the register makes, and the Author reads.
  - *On Qwen 3.8 27B neither check found these faults*, at the reviewers' low effort; the
    keeper's check used the register (the ferry's three days against "two days to the ferry",
    the unlit night against "every evening for three years"), but not for these. The keeper's
    reading of the text — the summary, the threads, the facts — held on both models.
- **Live: a two-chapter story on Qwen** (`story_chat_live_story`, Qwen 3.8 27B on OpenRouter
  pinned to DeepInfra, a Russian profile, G2's sketches, the default budget, the harness's
  three-hour time limit — the app's is six):
  "The Last Ferry" again, from the sketches to the last acceptance in the chat — 2,669 words,
  both chapters accepted.

  | | Calls | Prompt tokens | Reply tokens | Cost |
  | --- | --- | --- | --- | --- |
  | Chapter 1 (four scenes, two revisions, v3 accepted) | 602 | 4,924,110 | 434,302 | $1.50 |
  | Chapter 2 (four scenes, v1 accepted) | 279 | 4,882,258 | 231,066 | $1.05 |
  | The whole story, readings included | 884 | 9,810,333 | 665,748 | $2.55 |

  Things it found:
  - *The harness's time limit stopped chapter 1 in its fourth scene*, after three hours and 492
    calls: the calls ran one at a time (their latencies sum to the wall time). The woken
    assistant said where and why the story had stopped and asked, resuming nothing (T14, seen
    live); asked, the run went on from the step it was at and reached the checkpoint 52 minutes
    later. The harness counted that stop as a chapter and ended a two-chapter script at chapter
    1: only a chapter's checkpoint counts now, and the story was taken up where it stood.
  - *The keeper's reading held.* Chapter 1's register: seven threads (the father who vanished,
    the cross with no name, the brother Galina tells Timur not to know, the order she calls dead
    paper, what lies in her storeroom, the island blind for three days, whether anyone can
    leave) and five facts. Its summary's check named "until the storm dies down" against a text
    whose wind is "not yet a storm", and the summary was written again. Chapter 2's outline, plans
    and draft carried the register and the last chapter's line, and the chapter paid off five of
    the seven: the cross is the father's grave, the brother is Artyom, the storeroom held his
    logbook, the order is answered by Timur's request to cancel it. Its summary's check found
    nothing.
  - *On Qwen the keeper's check reported no thread left open.* With the seven threads before it
    and the line asking for each one unpaid, it reported none, and one finding that was wrong (a
    feminine noun Timur writes of Vera, read as his own), which the Author rejected for the right
    reason. The landing listed the four threads the register still held open — chapter 1's two
    that are consequences more than clues, and two that chapter 2 opened (which year the cross
    bears, why he came as an inspector) — without reasons, since no note was decided; the woken
    assistant named three of them to the person. The list is the register's, so it reaches the
    person whether or not the check reports, as T16 meant.
  - *In chapter 1 the check had nothing to hold the chapter to*, and was asked on both reviewed
    versions all the same; it found the order put into the pocket of a robe Timur was wearing on
    the headland — the Continuity checker's work. It is asked from chapter 2 on.
  - *A kinship misread, not in the text.* The Reader took Artyom, Vera's brother, drowned three
    years ago, for Timur's father under the twenty-year cross, and the Author rejected the note
    as a link left implicit on purpose. The text and the register keep them apart (Artyom died
    three years ago; the father waited twenty), so nothing reached the story — but the Author's
    own reading was wrong, the kind of referent PR 12's staging pass is for.
- **Tests:** 4778 unit tests green (+11 over 4767), 327 `#[ignore]` (+1, the probe).

### Post-M9: Fabula — PR 12, the craft of the scenes and the lines (done)

The second of the two pull requests that act on what G2's readers found (docs/history/fabula.md §4,
*Before M3*): the faults of the story's deeper logic that the register does not reach —
every conflict resolved at once at no cost, lines that report the scene's state or open on
thanks, a kinship no reviewer could place.

- **The fork (T17 (a), the owner's, 2026-11-04):** the rules in the Author's and the
  characters' prompts, a scene's intent naming its collision and its price, and a staging
  pass that marks a line announcing a plan or opening on thanks. Not fields of their own in
  the plan, and not a fifth measure in the pick (T17 (c), which would change spec §7). The
  agent's choices inside it, below, are open to the owner's review.
- **The Author's rules** gain two. A scene is a collision: its intent names whose goals
  collide in it and what it may cost someone; no conflict ends without a price — a
  confession, a pardon or a win costs someone something they hold — the pressure set so that
  it does, the version where it is paid the one kept. And the reveals are paced: a secret is
  spent where it costs its keeper most, one at a time. The intent's description in the plan's
  schema says the same, so the plan that writes it reads it twice.
- **A line is a deed**, in the characters' rules and the prose's: a plan or a boundary acted
  on rather than announced, no reply that opens on thanks, apology or agreement the moment
  does not call for, a want shown in what is done. The prose may cut such a line of the record
  or show it in a deed, as long as what happened stays — the rule that the prose never
  contradicts the record holds. The World Master's rules are unchanged: it rules, it does not
  speak.
- **The staging pass** (`staging.rs`, `…/staging`, `Role::Continuity`'s sampling) reads each
  version's text for who is where and holds what, to whom a pronoun, a "who" or a tie of kin
  points, a line that announces and a reply that opens on thanks; a line that does what the
  moment calls for is no fault. It runs on every chapter, the first included, beside the
  Continuity checker and the keeper's check, in one batch: a run killed at it asks the
  checker's batch again and nothing the run stored (`craft_tests.rs`). Its notes are four kinds
  of their own (`staging`, `referent`, `announced`, `thanks`), triaged as the checker's; a note
  kind is a stored name in a free-text column, so no schema step. Severity: high when a reader
  would take a person, a place, a thing or a kin for the wrong one, or when one fault of the
  lines runs through the chapter.
- **Not the text alone, quite.** Built on the chapter's text alone, the first probe on Sonnet
  gave a high note on chapter 2's "let us go to Andrey" — "Andrey is never mentioned before",
  when chapter 1 named him. The pass now reads the published chapters' summaries first, the
  keeper's from their text alone (PR 11): a name they carry is known to the reader. With them
  the note was gone and the known answers held. No canon and no record reach it.
- **Tried and not kept: the ties of kin first.** A list in the reply before the findings —
  each tie of kin as its line states it, every pronoun put to its person — so the reply would
  hold the lines to each other before it judged them (property order is generation order). On
  Sonnet 5.5 it changed nothing (3 of 3 on each known answer, as without it). On Qwen 3.8 27B
  the ties were right — "Nikolai is Marya's son; Marya left with Nikolai", "Timur's mother
  took him to the mainland" — and the pass still did not hold them against each other: Marya's
  line in 1 run of 3 (0 without), a reply opening on thanks in 0 (2 without), two findings in
  all against seven. No gain for a longer reply, so the reply is the findings alone.
- **Tests.** `staging_tests.rs` (the schema keeps the dialect and decides last, each kind its
  own note kind, the prompt with the summaries and nothing of the canon, a reply made notes),
  `craft_tests.rs` on the scripted port (the pass on each version's text, its notes in the
  checker's batch and in the triage; chapter 2's pass reads chapter 1's summary; a run killed
  at it), the rules in `author_prompts_tests`, `prompts_tests` and `author_tests`. The runs
  killed at every call, chapter and take cover the new call unchanged. **Mutation check:** 7
  mutants in one build (the notes not written, the summaries not passed, the address, the
  blank note and the empty anchor kept, a kind stored as another, the summaries ignored by the
  prompt): all killed.
- **Live: known answers on G2's own chapters** (`staging_live_tests`, `MINDFORK_FABULA_G2_STORY`;
  three runs, the role sampled as the app samples it; chapter 2 read after chapter 1's summary
  as G2 stored it). The faults are the readers': "son of Marya, who left with him for the
  mainland", where the son says his mother took *him*; replies opening on thanks; the
  inspector's decision stated at the grave.

  | Of 3 runs | Sonnet 5.5, text alone | Sonnet 5.5, with the summaries | Qwen 3.8 27B, with the summaries |
  | --- | --- | --- | --- |
  | Marya's line, a referent | 3 | 3 | 0 |
  | A reply that opens on thanks | 3 | 3 | 2 |
  | A line that announces | 3 | 3 | 0 |
  | Findings in all, chapter 1 / chapter 2 | 34 / 36 | 34 / 32 | 3 / 4 |

  A call, one chapter read, took about 6,500 tokens and 11 seconds on Sonnet; on Qwen about
  14,000 tokens, five and a half minutes and $0.02. Things it found:
  - *On Sonnet the pass reads as G2's readers did*: the father "son of Marya" against the son's
    own words, high, every run; Timur and Galina told to sit while they already sit; the
    inspector's decision stated at his father's grave.
  - *About eleven findings a chapter on Sonnet*, most of them low: they reach the triage, and
    a low note alone starts no revision.
  - *On Qwen 3.8 27B the pass finds little*, as the keeper's check did (PR 11): what it names
    is right, the kinship it misses.

- **Live: a two-chapter story on Qwen** (`story_chat_live_story`, Qwen 3.8 27B on OpenRouter
  pinned to DeepInfra, a Russian profile, G2's sketches, the harness's three-hour limit):
  "The Last Ferry" again, from the sketches to the last acceptance in the chat — 2,365 words,
  both chapters accepted.

  | | Calls | Prompt tokens | Reply tokens | Cost |
  | --- | --- | --- | --- | --- |
  | Chapter 1 (two scenes, the first revision accepted) | 203 | 944,960 | 229,301 | $0.55 |
  | Chapter 2 (four scenes, one played twice, the second revision accepted) | 569 | 6,761,797 | 457,197 | $1.72 |
  | The whole story, readings included | 775 | 7,710,539 | 686,925 | $2.28 |

  Things it found:
  - *The intents name the collision and the price* in so many words, in Russian:
    "Collision: his business-like distance breaks on three days' isolation… Price: he loses
    control of his schedule and of what will be kept quiet".
  - *The staging pass gave six notes over four versions, all accepted*: a tray in Galina's
    hands and left on the pier in one sentence; the logbook "taken by the keeper" when Galina
    snatched it; a cup taken from a windowsill nobody put it on; a key Vera gave away back in
    her hand; "his brother", a person the text never has. Four calls, $0.09 — and the slowest
    call of each review on Qwen, up to 17 minutes against the checker's 8.
  - *Chapter 2 spent the default budget in its fourth scene*, as G2's did; the woken assistant
    said where and started nothing, and it was finished at 14,000,000.
  - *The keeper's check named open threads on Qwen this time*: three in the last chapter, which
    the Author rejected with its reasons, and the last landing named two threads left open. In
    PR 11's Qwen story it had named none.
  - *What Qwen writes stays weaker than Sonnet's*: chapter 2's father is "Ilya", whom Galina
    calls "Svet", and a "Nikita" shares his boat; the pass named one of its referents, not the
    rest. A reply opened on thanks once (none in PR 11's Qwen story): on Qwen that fault was
    rare before.

- **Live: G2 again** (T18), on Claude Sonnet 5.5 from the same sketches and the same script,
  for the owner to read against the first: "The Last Ferry", 2,716 words, both chapters
  accepted.

  | | Calls | Prompt tokens | Reply tokens | Cost (list price) |
  | --- | --- | --- | --- | --- |
  | Chapter 1 (three scenes, the second revision accepted) | 352 | 3,883,526 | 141,833 | $9.19 |
  | Chapter 2 (four scenes, the second revision accepted) | 468 | 10,796,413 | 178,037 | $23.37 |
  | The whole story, readings included | 823 | 14,686,287 | 319,954 | $32.57 |
  | The first G2, for comparison | 875 | 14,017,889 | 314,563 | $31.18 |

  Chapter 2 spent the default budget in its third scene (6,067,211 tokens), the woken
  assistant said so and where to raise it and started nothing, and the run was finished at
  14,000,000, the first G2's ceiling. The rules did not lengthen the scenes: chapter 2's
  branches ran 6.0 rounds on average, the first G2's 6.1; the chapter's cost is the story's,
  which grows with it (docs/history/fabula.md §5). Things it found:
  - *The scenes are planned as collisions*: every intent names whose goals clash and the price
    (the Russian plans write "Collision:" and "Price:"). The secrets are spent one at a time, over
    two chapters: Timur tells Galina at his father's grave in chapter 1 and Vera only in
    chapter 2; Galina's "my fault" and Vera's "I tore out the page myself" come before the
    brother's notebook is read; Timur owns that he wrote the estimate the closure was signed
    on, never having seen the island.
  - *No reply opens on thanks.* The first G2's accepted text opened five replies on thanks,
    three on an apology and one on agreement, and said "thank you" seven times; the second, in
    58 replies, none of them, and the word nowhere.
  - *The staging pass* gave 41 notes over the four versions reviewed — 21 staging, 7
    referents, 8 lines that announce, 4 of thanks — and the Author accepted 35: a notebook in
    Vera's hand, under her arm and on the table at once; "the two of them put on wood" when
    Timur alone did; "dawn" at noon. Four calls, 23,000 prompt tokens, about $0.09.
  - *The register held*: chapter 2 paid off all six of chapter 1's threads, and the two it
    opened — the mainland's answer to the act, Timur back by five — the last landing called an
    open ending.
  - *The landing's assumptions disagree with each other.* The woken assistant warned that the
    list it was sent answers "who signed the order" several ways and to trust the text: the
    Author meets the same doubt at the outline, at each scene's plan and at each pick, sees
    none of its earlier answers, and decides it again — nine of chapter 2's 22 assumptions
    (the story's 38), each different (the first G2's 37 were worded differently each time,
    and its chapter 2 still asked what the brother's notebook says four times; pacing the
    reveal kept this one open longest). Not this pull request's; a step that reads the
    chapter's earlier assumptions, or a landing that keeps the last answer to a doubt, would
    settle it — the next entry, *a chapter's choices stand*, and the counts corrected there.
- Unit tests: 4789 green (+11), 328 `#[ignore]` (+1, the probe).

### Post-M9: Fabula — a chapter's choices stand (done)

G2 again found the landing's assumptions answering one doubt nine ways (PR 12). Where the Author
could have asked the human and did not, it records the question and the answer it chose (spec
§14, *Pauses*) — at the outline, at each scene's plan and at each pick — and no step saw another's
answers, so the next one met the same doubt and decided it again.

- **The fault, counted.** Read by meaning, not by wording: an assumption *answers again* when an
  earlier one of its chapter asked what it asks. G2 again: 5 of chapter 1's 16 (whether Galina
  knows Timur for a local, six times) and 12 of chapter 2's 22 (who signed the closure order,
  nine times; whose voices the shop's telephone carries, seven; what Timur decides, three).
  PR 12's Qwen story: 2 of chapter 1's 11 and 7 of chapter 2's 22 (what Nikita's last entry says,
  three times; where Ilya's grave was moved, three). The first G2 too, in other words each time:
  what the brother's notebook says, four times in its chapter 2. Both models, every chapter:
  the cause is the loop's.
- **A correction to PR 12's entry.** It counted the nine answers among "the chapter's 38
  assumptions": 38 are the story's, chapter 2 has 22. And it said the first G2's 37 were all
  different doubts: they were differently worded, and chapter 2's held the notebook's question
  four times. The entry is corrected in place.
- **The forks (the agent's, the owner having asked for the fix after #874; open to review).**
  What fixes it: the chapter's choices so far reach every Author prompt of the chapter, and the
  landing lists each question once with its latest answer — not the landing alone (the scenes
  would still be planned on nine answers), not every doubt asked once at the outline (the ones
  met later would be lost). Whose: the chapter's own, every run and take of it — an earlier
  chapter's were the human's to read at its checkpoint and live on in its text, summary and
  register. A change: a later step may answer a question again when what was played or what
  the human asked calls for it, writing the question as it stands, and the latest answer stands
  — never would let a choice made before a scene was played outrank its record. The same
  question: by its words, letters and digits with case ignored, since the step copies the
  question it is shown — not a model's call judging which questions are one.
- **As built.** The chapter's assumptions are read when it opens and kept as the run makes them
  (`Run::choices`); `ChapterContext::choices` lists the ones that stand
  (`Assumption::standing`: each question once, where first asked, with its latest answer) under
  "What you chose in this chapter where you could have asked its human author… These choices
  stand: plan, pick and write by them. Only what was played or what the human author asked can
  change one." The outline, the plans, the draft and the revisions read it with the story so
  far; the pick, which reads no story so far, gets it after the scene's intent. The reviewers
  and the triage go without: the reviewers read the text, and the triage decides notes. The
  steps that record assumptions — the outline, the plans, the picks — close the list otherwise
  (`Doubts::Recorded`): "…and do not ask them again. Only what was played or what the human
  author asked can change one. A question they do not answer is a new one: record it among
  your assumptions." The assumptions field says the same: "Write every new one you met; leave
  out only a question your choices in this chapter already answer, since they stand", and to
  answer one again, its question as it stands. The landing lists the standing ones. No schema
  step: the rows are as before, every answer kept. (The wording is the second one; the live
  run below measured the first.)
- **Tests.** `choices_tests.rs` on the scripted port (the outline's choice in the later plans,
  picks, draft and revision and in no reviewer's prompt; a question answered again in its own
  words standing once with the new answer; a run killed after the outline shown its choice when
  resumed; Russian questions compared by their letters), `author_prompts_tests` (every prompt
  that plans, picks or writes, each with its closing, the triage without), `author_tests` (the
  assumptions' description on every reply that records them), `run_tests` (the landing),
  `manuscript` (case, spaces and punctuation; a question of no words compared as written).
  **Mutation check:** 14 mutants in two builds (the choices not kept, not read when the chapter
  opens, the first answer kept, case or punctuation compared, wordless questions made one, the
  pick or the story so far without them, every answer listed in the prompt or at the landing;
  then the closing that asks for new questions withheld from the plans, from the pick, or given
  to the draft, and the description's first wording): all killed.

- **Live: a two-chapter story on Qwen 3.8 27B from G2's sketches, three attempts.** The
  third: chapter 1 accepted (four scenes, 1,258 words); chapter 2 stopped at its third scene on
  its 14M-token budget, after a resume past the 3-hour limit — 1,232 calls, $4.27, 7 h 41 min.
  24 of its 28 branches ran to the 8-round cap (PR 12's Qwen story: 7 of 22; G2 again: 11 of
  22), which doubled the cost. The World Master sees none of the choices, which reach the
  Author alone, and one story cannot tell whether its plans made the scenes run long: an
  observation, not a finding.
- **No question answered again — and almost none asked.** None of chapter 1's 2 assumptions
  and none of chapter 2's 4 answers an earlier one again (PR 12's Qwen story: 2 of 11, 7 of
  22). But the 15 plans and picks after the outlines recorded 2 between them, where PR 12's
  recorded about two each. Their 15 prompts, replayed through the same provider twice each,
  interleaved: as sent, 6 assumptions in 30 calls; with the list cut and the description as
  PR 12 had it, 45 — 10 of them answering a standing question again, 35 new. Told only that
  its choices stand, the Author recorded a seventh of its new questions: choices the human
  would never learn were made for them. Not seen in the scripted tests, which script the
  replies.
- **The wording, measured on the same prompts.** (C) The description "Write every new one you
  met; leave out only a question your choices in this chapter already answer, since they
  stand", the list closing "…and do not ask them again… A question they do not answer is a new
  one: record it among your assumptions"; measured twice: 18 and 18 assumptions, 1 and 2 of
  them a standing question copied word for word (the landing lists it once), about 16 new.
  (D) "Record every one you met at this step", the closing "Any other question you meet is
  still yours to record": 24, of which 3 or 4 re-answer a standing question in other words —
  the landing would list them apart again, the fault this pull request fixes — about 20 new.
  C is built: the repeats gone, new questions at about half PR 12's rate on these prompts;
  whether the half not recorded was worth the human's reading is not measured. The draft and
  the revisions, whose replies record no assumptions, keep the closing without "record it".
  Three replays of 60 calls, $1.72; with the three attempts, the pull request's live spend is
  about $6.2.
- **Found, not this pull request's: a map with no roads.** The second live attempt's canon,
  composed by Qwen from the sketches, gave its four places no route at all, and the canon's
  check let it through: it checks that a route leads somewhere, not that a place can be
  reached. Chapter 1's first scene was played at the village and picked; the second, planned
  at the lighthouse, was refused by the world at its opening — "lighthouse cannot be reached
  from village" — 51 minutes and $0.23 in. The refusal ended the run as a failure to start
  ("the story could not run", where the run had kept a scene), and an approved canon cannot
  be mended, so the woken assistant composed a second story with the routes and asked again
  for its approval, which the script did not give. The five other canons of the live runs
  since PR 11 had their routes: a slip of the model's, which the check should catch — Vera
  started at the lighthouse, Timur and Galina at the village, and no one could ever reach
  anyone else's start — and a refusal mid-chapter should be told as one at its step. The
  first attempt
  had ended sooner: a call to the provider hung past the chat turn's 15 minutes, before any
  chapter, for cents.
- Unit tests: 4797 green (+8), 328 `#[ignore]`.

### Post-M9: Fabula — a map every scene can reach (done)

The choices' live story met a map with no roads (*a chapter's choices stand*, above): a canon
Qwen 3.8 composed from the sketches gave its four places no route at all, and the canon's check
let it through — it asked that a route lead somewhere, not that a place be reached. Chapter 1's
second scene, planned at the lighthouse with Timur, who stood in the village, was refused by the
world at its opening, and the refusal reached the run as the store's failure: "the story could
not run", 51 minutes and a kept scene in.

- **How a refusal travelled.** The opening's placement, `Effect::Place`, is admitted only when
  the place can be reached from where the character stands (`Canon::reachable`, any number of
  routes). The plan was held to the world before the scene (`held_to_the_world`) — but only for
  the living and someone present; the placement was first checked by the branch's commit, whose
  refusal (`StoryDbError::Refused`) went up as `SceneError::Store`, then `Halt::Store`, then
  `Ending::Failed`, told as "The story could not run" — in Russian, "could not start".
- **The forks (the agent's, the owner having asked for the fix on 2026-11-05; open to review).**
  The map: every place reachable from every other along the routes, back or around — a scene's
  opening brings everyone in it to its place from wherever they are, and the tool's description
  already asks for the way back — not every place reachable from each start (a place of no
  return would pass, and each plan bringing someone out of it would be refused), not the starts
  reachable from one another (a place no one can reach would pass). A plan: held to the world by
  its opening, the opening's events admitted against the world as the scene would commit them —
  not a reachability check of its own beside the opening's, one rule in two places. A refusal
  while a scene plays: a stop at the scene's step in the world's words — not every branch failed
  and the human asked (P3), reruns of a scene that cannot open and then a question to the human
  about an engine's fault.
- **As built.** `CanonProblem::Unreachable { from, to }`: each place is checked against the
  first, both ways — every place reaches every other exactly when each reaches the first and the
  first reaches it — so a roadless map of four places names six missing ways, and a place with
  no way back one. One-way routes stay the map's own while there is a way around. The world's
  refusal of a placement now names whom ("timur cannot be brought to lighthouse: no route leads
  there from village, where they are"), so an Author planning again knows whom to leave out.
  `held_to_the_world` admits the plan's opening events (`scene::opening_events`) against the
  world; a plan it refuses is asked for once more with the reason, as a plan with no one alive
  was; a rerun the pick asks for, refused, keeps the cast and the place of the scene it reruns
  (`rerun_held`; it kept only the cast, so a refused place still went to the opening).
  `Stop::Refused` is the world refusing an event while a scene plays, at the scene's step, and
  the landing says so (`tool.story.landing.refused`). A run that ends `Failed` now reads "The
  story's run failed", no longer "could not run" — in Russian, no longer "could not start".
- **Checked against the live canons.** Of the eight canons composed live since PR 11, the seven
  with routes all pass the new check, and the roadless one is refused with its six ways.
- **Tests.** The canon: a roadless map's problems, a place with no way back and its text, a
  one-way ring that passes. The world: the refusal's sentence. The chapter: a plan held to the
  world by its opening (whom it names, from where), the refused rerun, the stop at a scene's step
  and the store's failure still the store's. The landing: the refusal told. Mutation check: 10
  mutants in one build (`crate::mutant(n)` injected by the script, the recipe of PR 11), all
  killed.
- **Live.** `story_chat_live_map_mended` on Qwen 3.8 27B through OpenRouter pinned to DeepInfra, in
  Russian, from G2's sketches: the test's engine drops every route of the model's first
  `story_create` that holds a map — the slip the live story found — and the rest is the model's
  own. Five fresh chats in two runs, all five mended. Four on the call after the refusal, which
  named six or eight ways for maps of four and five places; each was stored with its ways back
  (three a star around the village or the pier, one every place joined to every other). The
  fifth first passed its canon twice as a string of JSON it could not close, which the tool
  refused as unreadable, as before; then a map of two places, the one slipped, its refusal naming
  two ways; then that map mended and stored, and its draft revised to four places with their
  roads. The first run's check read the first call's result rather than the slipped one's and
  failed there; it now finds the slipped call by its map. $0.007 in all.
- **The stored roadless story resumed.** A copy of the story the defect left, resumed with the
  new code on an engine that must not be called: no call, and the run stops at `ch1/sc2/r0` with
  `Stop::Refused` — "timur cannot be brought to lighthouse: no route leads there from village,
  where they are" — its landing saying so in English and Russian, where it had read "could not
  start". That scene was planned before plans were held to the world; one planned now is asked
  for again.
- Unit tests: 4802 green (+5), 329 `#[ignore]` (+1, `story_chat_live_map_mended`).

### Post-M9: Fabula — PR 13, M3's hidden runner and the pilot (done)

M3 measures the simulation against simpler systems at equal cost (spec §11). PR 13 builds the
runner those systems run in. The owner started M3 on 2026-11-05 and accepted the five forks the
runner needed (docs/history/fabula.md §6, T19–T23).

- **The premises.** Four agents drafted twenty candidates against the rubric of spec §15:
  - five each in four genres: a mystery, a clash of goals, a villain, a quiet story of a
    relationship;
  - each one a canon the canon's check passes, with three characters, five connected places
    and one chapter;
  - a planted token on every sheet, no token used twice across the twenty.

  The owner chose twelve on 2026-11-05, three a genre: `mystery-2`, `-4`, `-5`; `clash-3`,
  `-4`, `-5`; `villain-1`, `-3`, `-4`; `quiet-2`, `-3`, `-5`. They are frozen in
  `src/features/story/premises/`, their hashes in `SHA256SUMS`. The drafts were written on
  Windows with CRLF; the repository keeps LF (`.gitattributes`), so they were frozen as LF,
  and the hash is the same on every checkout. A test holds the twelve to their hashes and to
  the rubric: three a genre, three characters, five places, one chapter, a token on every
  sheet, none twice.
- **The forks.**
  - The model, T19: Qwen 3.8 27B was accepted, then reopened the same day. On a small model,
    stories too weak to tell apart would be judged by chance. So PR 13's live run is a pilot on
    Qwen and on Sonnet 5.5, and the full run's model is chosen after it.
  - The language: Russian (T20).
  - B0: one session to F's average cost or the window (T21).
  - A1: F's loop without the simulation (T22).
  - The ablations: after a GO (T23).
  - The owner also ruled that a run of days must not depend on their computer. The batch runs
    on a cloud machine as a service.
- **As built.**
  - **The systems are options of the chapter's own configuration**, so each differs from F in
    one thing:
    - A1 `simulate` off. Each scene's branch holds its opening alone, kept with no pick. The
      Author's system prompt says no one plays the scenes and the rest is its to invent. The
      checker is told so, so that what the chapter adds there departs from nothing.
    - A2: one branch.
    - A3: `review` off. No reviewer reads, nothing is revised, and the keeper's register and
      summary are still written.
    - A4: every event perceived, marked "Overheard" or "Done unseen", with the others' thoughts
      under their deeds; the sheets stay their own.
    - F's Author prompts were compared with main's byte for byte, twice: identical.
  - **B0** is `single.rs`, on `LlmPort::session`. The port's default reads a conversation as one
    prompt, for the replay; the engine sends the turns as they are.
    - Its system prompt is the canon as the Author reads it (`canon_brief`). Its rules are the
      prose's, with no record.
    - Its critique asks what F's reviewers look for.
    - It stops at the target (dollars where both sides report them, tokens otherwise), before a
      critique and revision that would not fit the window, or at a backstop.
    - A resume rebuilds the session from the call log.
  - **The seed** moves the routine-break draws; seed 0 draws as before. It is not sent as the
    requests' `seed`: sibling branches send byte-identical first prompts, and one seed for both
    would play them alike on a provider that honours it. This was caught in review, before any
    run.
  - **The batch.** A story is written into `DIR/<premise>/<system>/s<seed>/` with `story.md` and
    `trace.json`. A batch run again skips each story whose trace says it ended, tries a failed
    call again up to three times, and runs B0 after its premise's F stories, to their average
    spend.
  - **The engine** is named by the command's options. OpenRouter's provider is pinned there
    (`OpenAiClient::pinned_to`), by the runner alone: the app's routing stays the gateway's.
  - **`StoryDb::runs`.** B0's resume and the trace read every run's calls through it. The old
    reading stopped at the first run with no step and no call, and B0's session, started after
    such a run, was not found.
- **Tests.** The systems' wiring, A1 and A3 in the chapter's loop on the scripted port, B0's
  session through the engine adapter (to its target, resumed from its call log after a failure,
  stopped by the window), the premises held to their hashes, the command's arguments, the
  pauses' answers, B0's target, the batch's skipping, the time limit, a story end to end with
  its markdown and trace, A4's memory, the seed, the pin, the twelve premises held to the
  rubric, a broken-off version kept out of B0's story. Mutation check: 26 mutants, all
  killed.
- **A power cut mid-run** (2026-11-05):
  - It stopped the pilot 13 minutes in, with five stories at 5 to 26 calls each. It also left
    the mutation check's mutants in the sources, which their saved copies restored, the diff's
    fingerprint matching.
  - The batch run again resumed every story from its stores. The branches in flight were marked
    lost and replaced by the next index (`k3`), and A1's draft in flight was asked again. This is
    what a cloud host will rely on.
- **Live: every system on the harbour fixture, on Qwen 3.8 27B** (OpenRouter pinned to
  DeepInfra, seed 1, Russian, the app's budget). The batch was resumed once after the power
  cut; hours are counted from the resumption. Every story finished, and none leaked a token.

  | System | Calls | Words | Cost | Hours |
  | --- | --- | --- | --- | --- |
  | F | 338 | 1,129 | $0.73 | 2.4 |
  | B0, to F's $0.73 | 41 | 1,188 | $0.75 | 2.6, after F |
  | A1 | 12 | 1,201 | $0.07 | 0.1 |
  | A2 | 342 | 1,186 | $0.89 | 2.5 |
  | A3 | 242 | 993 | $0.38 | 1.0 |
  | A4 | 233 | 1,016 | $0.55 | 1.7 |

- **Live: T19's pilot**, F, B0 and A1 on the frozen `mystery-2`, seed 1, on Claude Sonnet 5.5
  and on Qwen 3.8 27B, for the owner to read. Sonnet's cost is the list price of its tokens
  ($2 and $10 a million): Anthropic reports no price, and the story's calls read nothing from
  its cache.

  | | Sonnet: calls | words | cost | minutes | Qwen: calls | words | cost | minutes |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | F | 426 | 1,655 | $11.05 | 25 | 329 | 960 | $0.89 | 130 |
  | B0 | 65 | 958 | $10.93 | 19 | 71 | 1,135 | $0.89 | 140 |
  | A1 | 20 | 1,181 | $0.51 | 3 | 19 | 1,039 | $0.16 | 33 |

  Sonnet's F spent 4,887,905 tokens of the chapter's 6,000,000. At these figures F, B0 and
  A1 on twelve premises and three seeds (108 stories) cost about $810 on Sonnet and $60–70
  on Qwen. PR 13's live runs spent $22.49 on Sonnet and $5.30 on Qwen.
- **The owner's reading** (2026-11-06). The page showed each model's stories in a shuffled
  order with the key folded, and the scene breaks evened out. The owner ranked them before
  opening the key:
  - Sonnet: B0 best, A1 and F good too;
  - Qwen on `mystery-2`: B0 so-so, A1 weak, F a failure;
  - Qwen on the harbour: A1 best, F fair with flaws, A4 and B0 atmospheric with glitches,
    A3 and A2 failures.

  F came first nowhere. One reader and one premise a model is no verdict: spec §11 asks for
  24 of 36 pairs. But it is the pilot's signal, and it is against the simulation. Sonnet's B0
  had 32 revisions of polish; F's prose is written from the scenes' record with two, and its
  seams show ("when the bells strike noon" in the wrong tense, a sentence about "three
  generations" tied to nothing). Qwen's F failing outright confirms the owner's fear: on that
  model the systems' differences drown in the model's.
- **After the reading: F + polish** (2026-11-06). Was F short only of polish? Sonnet's F story
  was given to B0's loop as its draft: its critique and revision turns, its prompts, eight
  revisions, on Sonnet 5.5, for $1.23 (F and the polish $12.28, B0 $10.93). It went from
  1,655 words to 1,041, and the first revision kept little of F's sentences. The owner read
  it against B0's: **not better**. It lost on the prose and on the drama's logic, and the
  polish erased what the simulation had given F's story, the very thing no other story had.
  A loop of critique and revision rewrites a story it did not invent into one of its own, so
  it is no remedy for F. The run was made by a scratch build, not committed (the draft and
  the number of revisions read from the environment). Its first try was invalid and is not
  counted: the seeded draft was dropped from the session after the first critique, the
  session being rebuilt from the call log, where the draft was not. No test covered the
  scratch build at first; one on the scripted engine, written before the second try, showed
  the draft in every turn.
- **What the pilot found.**
  - *A reply cut and reported finished.* One of Qwen's B0 revisions came back with 17,493
    tokens, its text ending in the middle of a word, under a finish reason of `stop`: the
    port's retry after a cut never saw a cut. It was one prose reply of 214 across the pilot,
    B0's, and its next turn mended it. F's last version is read by its reviewers
    before it is accepted, but B0's is read by no one before the judges. A version that breaks
    off mid-sentence now stays in the session, for the critique to read, and is not kept as
    the story's (`single::broken_off`; a test, four mutants killed).
  - *The length.* The chapter asks for 1,200 to 2,500 words. Of the twelve stories two are
    inside it, Qwen's A1 on the harbour at 1,201 and Sonnet's F at 1,655. Neither loop holds
    the length. Sonnet's B0 drafted 1,254 words, and every revision after was shorter, 783 to
    1,173; it ended at 958. Whether length is a confound for the judges is the owner's to
    weigh before the full run.
  - *Equal cost, by the cache.* On OpenRouter B0's session reads 86–93% of its prompt from
    the provider's cache, F's calls 12–23%. For F's dollars B0 bought about a fifth more
    tokens than F on the harbour (2,111,942 against 1,745,579) and 1.8 times as many on
    `mystery-2` (4,669,339 against 2,533,339). That is the protocol's equal money (spec
    §11). On Anthropic the runner has no price and matches tokens, and nothing is cached.
  - *B0, two ways.* Qwen's B0 settled. From its seventh version on, all but two revisions
    kept over 97% of the text before them, and by turn 40 its critique answered "No issues";
    the session went on to F's cost, as T21 has it. Sonnet's never settled: each revision kept
    3–44% of the one before, and its critiques kept finding what to mend, and to cut.
  - *The speed.* Sonnet wrote F in 25 minutes, and Qwen took 130 for the same premise.
  - *Marks for the judges.* Each writer marks its scene breaks as it pleases: `---` in eight of
    Qwen's nine stories, `* * *` in Sonnet's F, an escaped `\*` in its B0, none in its A1.
    PR 14 shows the judges a pair, and evening such marks out is for it to weigh.

### Post-M9: Fabula — the record is material, not a text to retell (done)

T19's pilot found F's story first nowhere (PR 13). Two diagnostics on Sonnet's F story on
`mystery-2` came after the polish one. Both were scratch runs: the engine's own adapter,
the Author's role and Sonnet 5.5, from an `#[ignore]` test that was not committed.

- **A line edit.** An editor was told to keep every event, every line's meaning and the order,
  and to change only the sentences.
  - The first pass, $0.1, changed 10 paragraphs of 53, all cosmetic. Its rules contradicted
    each other: keep every thought, and drop the narrator's explanations.
  - A second pass, with that settled, changed 28. It fixed the bells (a Muslim house in 1634
    tells noon by the call to prayer), a sentence tied to nothing, a motive explained before
    its deed, and an ambiguous "steward".
  - Three small facts drifted: the brother's gambling debt, pawning to paying, "steward" to
    "manager".
  - The owner read it: not closer to B0's story.
- **What the Author reads.** The draft is one call (`ch1/v1/write`), made after every scene
  is played, so the ending is known.
  - Its prompt is 94,247 characters: four scenes' record of about 22,000 each. That is some
    14,000 words, in English, round by round, with every character's long lines and their
    thoughts.
  - From it the Author writes 1,200–2,500 words of Russian, told to "tell what the record holds".
    It compresses six to ten times and translates as it goes.
  - The symptoms an outside reading named follow from that:
    - talks reported in indirect speech, "he asked whether…, she answered that…";
    - the narrator giving a secret away before its keeper confesses: the thoughts are in the
      record;
    - a plan that led nowhere, the summons of the forger, keeping its scene.
  - The bells came from the Author's own setup of scene 4, not from the cast.
- **The draft replayed.** The same call on the same record, with the one sentence of "tell" replaced
  by three rules, cost $0.11 and gave 1,249 words.
  - The secrets came on time.
  - The forger's line shrank to four words.
  - Indirect speech stayed in scene 3. The dead-end rule had compressed the whole scene,
    and the confession of the sale that sat inside it went into the summary.
  - A second outside reading, checked against the texts, put it well above F's own first
    draft and half a step behind B0's.
- **As built.** `writing_rules` now gives:
  - every writer (B0 too, as T21 gives it the same rules of the prose): a secret enters the
    prose when a scene spends it, and a talk keeps a line or two of direct speech and is never
    retold;
  - every writer from a record (F, A1–A4): what led nowhere is cut or told in a phrase, but a
    secret spent in such a scene is still told in direct speech;
  - a played record (not A1's openings): "it is your material, not a text to retell", in place
    of "tell what the record holds".

  The draft and every revision carry them; the plan does not.
- **Live.** The draft call replayed with the rules as the code builds them, the prompt
  identical before them: 1,239 words, $0.11 (36,592 tokens in, 3,329 out).
  - Scene 3's confession is now in direct speech.
  - The keeper's secret is not told before the harem scene.
  - Left from the record: the bells, "the brazier ticked", the ring "beside the ledger" in the
    belt, and a hint of Rüstem's secret one paragraph before he whispers it.
- **Tests.** Which writer gets which rule, and that the draft and the revision take them whole;
  B0's brief still names no record. Mutation check: 6 mutants, all killed.
- **Not decided here.** One story is no verdict. M3's full run tests the rules on the premises
  they were not drawn from; the model and the reading for it stay open (T19).

### Post-M9: Fabula — Claude's calls at list price, and the rules on `villain-4` (done)

The owner found Sonnet's full run, some $810, too dear, and asked whether Haiku 5.5 is the
better trade of price and quality. Before Haiku could run, B0's stop had to be fixed.

- **Why a price list.** B0 spends to F's average, in dollars where both sides have them
  (spec §11, T21). Anthropic's replies name no price, so on Claude B0 matched F in tokens.
  Equal tokens are not equal money on Haiku 5.5: a prompt past 100,000 tokens is priced at
  $0.50 and $2.50 a million, five times the $0.10 and $0.50 below it, and the whole call
  pays the long pair. B0's session grows past that line and F's calls never reach it.
- **As built.** The engine adapter takes a list price (`with_list_price`) and counts a call
  at it where the provider names none; a price the provider names is kept. The runner holds
  the two Claude models M3 may run on, Sonnet 5.5 at $2 and $10 and Haiku 5.5 at the two
  pairs above, and names the price in the trace. Another model on the Anthropic wire still
  goes unpriced, and B0 matches it in tokens as before.
- **Tests.** The long pair taken past the line and not at it; a provider's price kept; the
  two models priced and no other; B0 on Claude stopping at F's dollars. Mutation check: 7
  mutants, all killed.
- **Live, `villain-4`, seed 1, in Russian:** F and B0 on Haiku and on Sonnet, the first run
  of the new rules of the prose on a premise they were not drawn from.
  - Haiku's F finished in 24 minutes: 480 calls, 5.50 million tokens, $0.66, 1,347 words.
    No call of F's came near the line; its largest prompt was 42,348 tokens.
  - Haiku's B0 stopped at $0.66 after 47 calls and 24 versions, 1,395 words. Six of its
    calls were past 100,000 tokens and cost $0.37 of the $0.66. Matched in tokens it would
    have gone on to F's 5.50 million, nearly all of it at the long pair: some $2.2, over
    three times F's money.
  - Neither story leaked a token.
  - Sonnet's F stopped at scene 4's plan on the chapter's budget, 6,025,794 tokens of
    6,000,000, after $13.76. Its third scene had been played twice, and the second play
    alone took 1.9 million tokens and $4.34. Resumed under 9 million, it finished: 581
    calls, 7.34 million tokens, $16.80, 1,078 words, under the 1,200 asked. The reviewers
    left 48 continuity notes and 26 of the Reader's; Haiku's F had 11 and 25. No token leaked.
  - Sonnet's B0 was not run. The owner chose to read Sonnet's F beside Haiku's pair rather
    than pay some $17 more for it.
- **What it costs.** A premise and a seed of F, B0 and A1 cost some $36 on Sonnet here and
  $1.40 on Haiku; the 36 of the full run, some $1,300 and $50. A scene played again can take
  Sonnet past the app's chapter budget of 6 million (T11), so a run on Sonnet would need its
  budget raised.
- **A first reading, the agent's.** In both F stories Nina's confession is a line of direct
  speech. Sonnet's narrator keeps her secret until she speaks; Haiku's tells it in the first
  scene. Haiku's slips are of the language and the period: "permit" left in English, Pavel's
  patronymic changing within the story, B0's "residence permit" in Moscow in 1951. Sonnet's
  chapter ends at one in the night with the confrontation still ahead. The owner reads the
  three blind; the model for the full run stays open (T19).

### Post-M9: Fabula — the last version checked (done)

The owner read the three `villain-4` stories: Haiku far ahead of Qwen, with slips. An outside
reading by another model listed them. It put them down to error piling up over F's 480 calls.
But those calls are the simulation; the chapter is one draft and two revisions written from
the record. Each slip was traced to the call that made it, from the stored replies of
`ch1/v1/write`, `ch1/v2/revise` and `ch1/v3/revise`.

- **The last revision.** Spec §7's loop reviews a version, triages its notes and revises; the
  last revision goes into the story unread.
  - Haiku's draft called Pavel "Pavel Ignatyevich" twelve times. Its last revision added
    "Pavel Andreyevich" twice and left `permit` in English.
  - Sonnet's draft had 1,315 words and its first revision 1,227, ending as Galina lays the
    denunciation in the tray. The triage then accepted a note that the scene contradicted the
    record. The last revision cut it, fell to 1,078 words and ended at one in the night with
    the confrontation ahead. It also wrote both that Galina had long known Nina's secret and
    "if Nina's words were true".
- **The opening of a scene.** Haiku's plan of scene 2 opened on "the drawer broken, the
  letters gone". No event moved `brother_letters`, so the story had a theft with no thief and
  never came back to it. The chapter's goals the Author set had asked for the letters "seized
  or in the hands of those bound to report them".
- **The models' own.** Haiku's draft had a secretary handed the denunciation by the man it
  denounces, "I will not sign it", and the reviewers passed it. B0's Pavel guesses Galina's
  secret, which nothing in the story told him: one writer holds every sheet. That is the leak
  F's simulation is built to prevent, and PR 14's rubric should count it. B0's sheet also ends
  on a tray no one carried it to.
- **As built** (docs/history/fabula.md §4, *The last version checked*; the owner chose every
  recommendation on 2026-11-06):
  - F1. The last revision is reviewed and triaged, and never revised. When the Author accepts
    more high-severity notes on it than on the version before, that version's text goes on as
    a version of its own (`ch1/v3/restore`, no model call). A copy, not a step back: the
    checkpoint, a human's revision and a resume all take up the latest version. A first version
    that may not be revised (`max_revisions = 0`) is not reviewed, as before.
  - F2. `NoteKind::Length`: the engine counts each version's words, and outside the range asked
    is a high note of its own, as a planted marker is. The reviser is told the count of the
    text it revises. A word is a run between spaces with a letter or a digit in it, so a
    dialogue's dash is no word; the trace's `words` now counts the same way.
  - F3. The opening's `just_happened` may bring the people to the place and tell a sound, the
    weather, a message, but never changes what the world holds.
  - F4. A revision keeps every name, patronymic and form of address. The staging pass reports
    one person named or addressed two ways (a `referent`) and a word left in another language
    (`NoteKind::Language`). B0's critique lists both and the length, and its revision keeps the
    names and is told its last version's count: the same checks, as T21 has it.

  The story file was in no release and `review_note.kind` has no `CHECK`, so the two kinds
  need no schema step.
- **Tests.** The last revision worse than the draft gives way to the draft's text; no worse,
  it goes on reviewed; a draft that may not be revised is not reviewed; a run killed at any
  call of the text resumes to the draft's text, put back once; the length note at its bounds
  and its count; the reviser's count and the kept names; the opening's rule in the plan's
  schema; the staging pass's fifth kind; B0's asks and its count. Mutation check: 14 mutants,
  all killed.
  4859 tests.
- **The opening, measured.** Haiku's plan of scene 2 was replayed from its stored prompt, four
  times under the old description and four under the new, interleaved, for $0.017. Old: three
  of four said a thing had changed that no event changed: the letters gone, the locked drawer
  unlocked, and the drawer open (that one in the plan's pressure). New: none; one said the
  letters were locked in the drawer, as the world has them. Two plans of the eight named
  Pavel "Pyotr" in their private intent, a slip of the plan's own that F4 does not reach.
- **Live, `villain-4` again on Haiku 5.5**, seed 1, in Russian, $1.51 with the replay.
  - F finished in 21 minutes: 379 calls, $0.49, 1,288 words. Its draft (1,309 words) had ten
    high notes the Author accepted, two of them Pavel knowing a signature he never saw. The
    staging pass caught, as `language`, a Russian word spelled half in Latin letters; the
    Author's own opening of scene 4 had written it, and the draft took it up. The revision drew
    no high note, so the loop ended there, and F1 and F2 had nothing to do.
  - The revision renamed both leads, consistently: Galina Sergeyevna became Arkadyevna, and
    Pavel Arkadyevich became Ilyich. F4's rule did not hold on Haiku. A reader sees one name
    each, so the story is whole, and the staging pass, reading one text, cannot see it.
  - The letters stay in the locked drawer until Pavel takes them out in scene 3, as the record
    has him do. No opening of the four claimed a deed.
  - B0 first ran without its count and kept 938 words; its versions after the first sat at
    785–1,075. Its revision was then told its last version's count, as F's reviser is (T21), and
    it ran again: versions at 871–1,279, the last kept at 1,066 words, $0.51 in 43 calls. The
    first run is kept beside it, `villain-4-B0-uncounted`, and is not shown.
  - In both B0 sessions the story stops changing long before the dollars run out: the
    uncounted session wrote one text, word for word, as its versions 12 to 25, and the counted
    one as its versions 16 to 21. Each moved again only at its last version.
  - Neither story leaked a token.
- **Not decided here.** In all three F stories on `villain-4` the chapter ends before its goal:
  Nina will not sign, and four scenes are all a chapter has. The characters choose, and the
  Author's goals ("the denunciation, signed by both, lies in the tray by nine") are not theirs.
  B0, whose people do what its writer decides, closes the goal. Nothing in the loop asks
  whether a chapter reached its goal; the owner reads the two stories blind first.

### Post-M9: Fabula — a chapter that reaches its goal (done)

In all three F stories on `villain-4` the chapter ended before its goal, and B0 closed it in
both of its own. Five F records, those three and the pilot's two on `mystery-2`, were read for
why; one chapter of the five reached its goal, Sonnet's on `mystery-2`.

- **What the records showed.**
  - Every chapter played all four scenes. The Author never ended one at a plan, and after the
    fourth the chapter is written whatever its goals.
  - Ten of the twenty scenes kept ran to the eight-round cap, the characters playing for time.
  - Haiku's picks on `villain-4` put the outcome off "to the next chapter" four times in ten,
    on a story of one chapter. The plan and the pick said "Chapter 1. Its goals", never that it
    was the arc's last.
  - The world keeps no hour. Haiku's World Master struck nine in the first scene of both runs,
    a quarter past and half past after, and no director came; Sonnet's four scenes stayed near
    one in the night.
  - The pick scored tension, surprise, truth to character and consequences, never the goals.
  - The Author narrowed "someone is betrayed before nine" into "Nina signs", one character's
    decision, which the simulated Nina refused in all three runs.
- **As built** (docs/history/fabula.md §4, *A chapter that reaches its goal*; the owner chose every
  recommendation on 2026-11-06):
  - G1. The outline, the plan and the pick name the chapter as N of M, and the arc's last as
    the one no chapter comes after.
  - G2. The pick's fifth score, `goals`; in the chapter's last scene the version that moves them
    furthest is kept unless it breaks a character's truth. A reading recorded before it has no
    score and reads as 0 (`serde(default)`).
  - G3. Every plan asks for the hour in the opening, later than the scene before, and no scene
    past a deadline before the last; `just_happened` opens on it. The World Master's world event
    moves the clock only as far as the scene's events take it, never past a deadline its
    pressure names. The engine still keeps no clock of its own.
  - G4. The outline's goals are outcomes the story can reach by more than one road, never one
    character's decision.
  - G5. Past the cap, when the Author does not end the chapter, one closing scene: it opens at
    the moment the goals hang on, and nothing is planned after it.
- **The closing scene, measured twice.** F on Haiku 5.5, `villain-4` and `mystery-2`, seeds 1
  to 3, in Russian, before (the code of the last version checked) and after.
  - Played like the others, the closing scene cost 1.5 to 3.4 million tokens, a late scene's
    record being long, and three chapters of six stopped on their budget of 9 million: two
    inside it, one at a triage after it. The owner chose a light closing scene: one branch,
    half the rounds, no rerun.
  - Light, it cost 0.2 to 0.6 million. All six chapters finished, at 4.0 to 7.0 million tokens
    and $0.51 to $0.83, as the before chapters did at 4.6 to 6.6 million and $0.49 to $0.78.
  - The Author took the closing scene in all twelve after chapters and ended none at its plan.
- **Did the chapters reach their goals?** Read by the agent, from each chapter's ending, against
  the arc's goal:

  | | `villain-4` | `mystery-2` |
  | --- | --- | --- |
  | Before | no, no, partly | yes, yes, partly |
  | After (light closing scene) | partly, partly, yes | yes, yes, partly |

  - The `villain-4` chapter that reached it ends in the director's office at nine: Galina lays
    the denunciation out, names Nina as its source, and Nina says "Yes, I read them".
  - After: 25 openings of 30 named the hour (11 of 24 before); no chapter struck its deadline
    before its last scene (two before); no pick put the outcome off (two before, in one chapter).
  - Six chapters a side is a direction, not a verdict; Haiku's slips of language go on, a
    porter's "lodge" become a "boat" and Latin letters inside a Russian word.
- **Tests.** The prompts' place, hour, goals and last scene; the pick's fifth score, kept order
  and an old reading's default; the outline's goals; the World Master's clock; a chapter played
  to its cap having one closing scene, an Author ending it at the closing plan, and the closing
  scene's one branch, half the rounds and no rerun; the closing plan's place and hour.
  Mutation check: 18 mutants, all killed. 4864 tests.
- **The owner's reading, and where the closing scene opens.** The owner read the six
  `villain-4` stories blind, and two outside readings (Grok 4.7, Gemini 4 Argon) agreed with
  them on the best: the after chapter on seed 3. Checked against the records:
  - Its closing scene opened at nine sharp in the anteroom, the director calling for the head of
    the laboratory. The other two after chapters opened theirs on the stairs at half past eight
    and in the laboratory at two minutes to nine, and reached their goal in part. "The moment
    its goals hang on" was read loosely.
  - Gemini's reading had one after chapter open at half past eight and spend four scenes on the
    stairs. The records say otherwise: its scenes open at two, four, half past four, seven and
    half past eight; the chapter that opens at half past eight is a before one.
  - Confirmed: within each of the six, every name and patronymic holds, and no word is in Latin
    letters; no chapter laid a denunciation signed twice in the tray, and Galina's secret
    surfaced in none, which the goal does not ask.
  - As built, the owner's go-ahead: the closing plan asks for the deadline itself, neither
    before nor after, in the place where it falls due, with whoever decides there, arriving in
    its pressure if not of the cast (`CLOSING`).
  - Replayed from the six chapters' stored closing plans, twice with the new words and once
    with the old, interleaved, for $0.08: on `villain-4` the anteroom at nine six times of six,
    from none of three; on `mystery-2` the selamlık at noon two of six, from one of three. Two
    of its chapters had passed noon in their record before the closing scene, and an opening
    cannot go back. Haiku's own plans still slip into English ("padded" door).
- **Spent.** $13.03 on Haiku: $3.24 before, $5.56 after with the full closing scene, $4.15 after
  with the light one, $0.08 on the closing plan's replay. The first two came to $8.80 against
  some $6 the owner had approved; the owner was told and approved the third and the replay.

### Post-M9: Fabula — M3's full run (done)

The owner chose Haiku 5.5 for every system (T19) and ran the batch on a DigitalOcean droplet,
away from this computer's power and line. A Claude Code session on the droplet did the work
from a brief: it built `main` at `64c12819` (the code of PR #886) in 6 min 25 s, wrote the key
from the droplet's own variable into the unit's file without printing it, and started the unit
of docs/history/fabula.md §4 with `--parallel 8` and a 9-million-token chapter budget. On its own it
added a timer that summed the call logs' dollars every five minutes and would have stopped the
unit past $65.

- **The run.** 108 stories in 3 h 34 min: the first wave, F and A1, in 2 h 24 min, then B0 in
  1 h 10 min. $55.76 in all, against some $50 estimated and the owner's limit of $70: F $26.92,
  B0 $27.21, A1 $1.64. No 429, no story tried twice, no leak in any of the 108.
- **The endings.**

  | | stories | finished | median words | under 1,200 | median minutes |
  | --- | --- | --- | --- | --- | --- |
  | F | 36 | 31 | 1,151 | 20 of 32 | 26 |
  | B0 | 36 | 36 (spent) | 1,144 | 29 of 36 | 14 |
  | A1 | 36 | 36 | 1,240 | 12 of 36 | 4 |

- **Five F stories hold no accepted text.**
  - Four stopped on the chapter budget, each a few thousand tokens past 9 million, at about
    $1.05: `clash-4` s1, `mystery-2` s3 and `mystery-4` s3 in a rerun of their fourth scene,
    with no draft, and `quiet-5` s2 at its summary's check, after a draft of 1,529 words.
  - `clash-3` s2 failed. Haiku refused the reflection of Priya, the station's doctor, weighing
    her patient's heart against the plane's one place: every branch of a scene failed on it,
    twice, and the story stopped for good. All 30 refusals of the run, in 22,884 calls, were
    that step on `clash-3`; its seed 3 met six and finished. The refused replies were benign
    deliberation in her own voice, cut at a few hundred tokens: what docs/history/fabula.md §5 lists
    as a refusal of what reads as the model's own reasoning.
- **Equal cost.** B0 spent 5–12% above the average of its premise's finished F stories on every
  premise, 9% on the mean: its stop is checked before a critique, so the revision that crosses
  the target is kept and paid for.
- **Not decided here.** How a pair with no F story is judged: as F's loss, left out, or with the
  five completed (a larger budget for the four, and a refused reflection let pass rather than
  failing its branch). The owner decides before PR 14 reads a pair. The stories are in
  `target/fabula/m3-full/` on this machine and in the archive on the droplet.

### Post-M9: Fabula — the five F stories completed (done)

M3's full run left five F stories without an accepted text: four stopped on the chapter
budget, and one failed when Haiku refused a character's reflection. Judged as they stood, two
limits of the engine's plumbing would have decided five pairs. The owner chose to complete them
(2026-11-07).

- **A refused reflection.** A round asks every present character's reflection together, and one
  error failed the branch; on `clash-3`, Haiku's refusals of the doctor's reflection failed
  every branch of a scene, twice. A reflection is the character's own aside, which no event
  needs: one the model refuses is now left out and counted (`reflections_refused` in the
  branch's tally), and the branch plays on. Any other failure of it still fails the branch.
  Tests: a refused reflection left out, the others written, the tally and the trace; a failed
  one still failing the branch. Mutation check: 3 mutants, all killed. 4865 tests.
- **Resumed.** The five were resumed from their stores in `target/fabula/m3-full/` on this
  computer, with the fix and a chapter budget of 15 million tokens: four of them had spent
  9 million and needed a scene, the closing scene and the text after it, and `clash-3` s2 had
  spent 7.4 million and needed its third scene again.

  | | words | tokens in all | dollars in all | added |
  | --- | --- | --- | --- | --- |
  | `clash-3` s2 | 1,031 | 11.4 M | $1.38 | $0.49 |
  | `clash-4` s1 | 1,214 | 10.4 M | $1.25 | $0.18 |
  | `mystery-2` s3 | 1,225 | 12.3 M | $1.43 | $0.38 |
  | `mystery-4` s3 | 1,328 | 12.0 M | $1.41 | $0.35 |
  | `quiet-5` s2 | 1,529 | 9.0 M | $1.06 | $0.01 |

  All five finished and none leaked; `clash-3` s2 met nine more refusals of the doctor's
  reflection and left them out. $1.41 against some $3 estimated.
- **The run as it stood.** 108 finished stories for $57.17: F $28.32, B0 $27.21, A1 $1.64.
- **Equal cost, broken on four premises.** B0 had spent to the average of each premise's
  finished F stories. With the completed ones counted, F's average rises where they were, and
  B0 then spent 15–36% less than F on `clash-3`, `clash-4`, `mystery-2` and `mystery-4`, while
  it spent 2–12% more on the other eight; across the twelve, 4% less.
- **B0 carried on.** The owner chose to carry those twelve sessions on (2026-11-07). Each was
  resumed from its call log with the runner's own target over all three F stories of its
  premise (`story-eval run --system B0 --target-usd --target-tokens`): $0.94 on `clash-3`,
  $0.67 on `clash-4`, $0.92 on `mystery-2`, $0.80 on `mystery-4`.
  - Each took one to three more turns of critique and revision, $3.36 in all against some $2.7
    estimated: a turn late in a session reads the whole of it.
  - Seven of the twelve kept a new text; five rewrote their last one word for word, Haiku's
    session having stopped changing the story.
  - B0 now spends 2–13% more than F on every premise, 8% on the mean, as the batch left the other
    eight.
- **The run as it stands now.** 108 finished stories for $60.53: F $28.32, B0 $30.57, A1 $1.64.
  Under the 1,200 words asked: F 21 of 36, B0 29 of 36, A1 12 of 36.

### Post-M9: Fabula — PR 14, the blind judging by three models (done)

Spec §11 had three people judge a calibration set of 12 pairs before a panel of models took
the rest. The owner set that aside (2026-11-07, docs/history/fabula.md §6, T24): neither they nor the
friends who would read are literary professionals, and three flagship models, told what to
weigh and reasoning at their most, may read better. The judges are Claude Fable 5.1 on
Anthropic's API, and GPT-6 Astra and Gemini 4 Argon through OpenRouter, pinned to `openai` and
to Google's two providers.

- **The runner judges.** `story-eval judge` reads a run's pairs as one judge, each judge on its
  own wire with its own call log under the output directory; `story-eval verdict` counts them
  all. Written in the runner rather than as `tools/fabula_judge.py`, as the plan had it: the
  app's clients enforce the reading's schema on every wire, the call log records each reading,
  Fable's dollars are counted at its list price ($10 and $50 a million), and a stopped run
  resumes, a reading already written never asked again.
- **What a judge is shown.** Both stories as Story 1 and Story 2, the order said to be drawn by
  chance, nothing of the systems or the engine. The scene breaks, which the systems write as
  `---`, `***`, `* * *` or a lone `*`, are evened out to `* * *`; headings stay, since in
  `mystery-5` one names whose eyes the section is told through. Asked to weigh plot, character,
  surprise and prose, to hold length no merit, to rate each story 1–10 on the four, to say why
  in two or three sentences of Russian, and to choose: no tie.
- **Both orders, controls, and the count.** Each pair is read twice, its stories swapped; a
  judge's vote counts only where both readings choose the same story, a pair goes to the side
  with more votes, and a tie is no win of F, so the binomial test of spec §11 (24 of 36,
  p ≈ 0.03) counts it against F. A control sets a story against its own paragraphs shuffled
  (a draw of its own, never the order it had), which every judge must refuse. The verdict also
  reports each judge's consistency across the orders, how often it chose Story 1, the judges'
  agreement two by two, and how often the longer story won: models are known to favour length,
  and F's story is the longer in 20 of the 36 pairs against B0, A1's in 24 of the 36 against F.
- Tests: the pairs' names; the breaks evened out and the headings kept; the control's shuffle,
  its paragraphs the same and their order not; every pair asked both ways, each at its own
  address; a prompt naming no system; the binomial tail; the count, with a judge that changes
  its mind abstaining, a pair read one way being no vote, a tie, each judge alone, the
  agreement, the controls and the length; one judge's run written end to end with the order
  of what was sent, its sampling, its cost, and resumed asking nothing; a reading the model
  spoils left for the next run; the commands' arguments. Mutation check: 12 mutants, all
  killed. 4876 tests. SonarCloud found the count too complex for one function and a blocking
  write in the async command: the count is split by what it counts, and the files are read and
  written through `tokio::fs`.
- **The probe** (the owner's go-ahead, up to $5): `villain-4` seed 1, F against B0, read both
  ways by each judge. F's story has 1,248 words, B0's 1,317.

  | | effort | chose | dollars | tokens in | tokens out | minutes a reading |
  | --- | --- | --- | --- | --- | --- | --- |
  | Fable 5.1 | `max` | B0, B0 | $0.82 | 9,122 | 6,834 and 5,940 | 1.5 |
  | GPT-6 Astra | `max` | B0, B0 | $0.85 | 6,270 | 7,218 and 6,625 | 4.5 |
  | Gemini 4 Argon | `high` | B0, B0 | $0.11 | 6,556 | 3,693 and 4,413 | 1 |

  All three voted for B0 in both orders: the pair is B0's. Their reasons name what the owner's
  own readings had found in F's stories: Fable the letters "now from the camp, now to it" and
  an ending on an open door that resolves nothing; Argon a drawer opened with a hairpin only to
  hand the letters back at the director's door; Astra the unclear logic of the second
  signature and of the letters taken. Each judge rated the two alike in both orders, F's
  story 3–5 on the four measures and B0's 5–9; Astra was the sternest with B0's, 5–7 where the
  others gave 7–9, and named a flaw in it, the director's check on Galina's origins barely
  laid. The probe cost $1.78. One pair is no verdict; it shows the judges read closely, keep
  to their choice when the order turns, and agree.
- **The full run's estimate.** A pair read both ways costs the panel about $1.8: Fable $0.82,
  Astra $0.85, Argon $0.11. The 72 pairs of the two decisions come to some $130, and a
  control on each premise to some $20 more: about $150, some $70 of it on Anthropic's account
  and $80 on OpenRouter's. At four readings at a time per judge, Astra's five minutes a reading
  make it about three hours.

### Post-M9: Fabula — M3's judging (done)

The owner ran PR 14's panel on the DigitalOcean droplet, away from this computer's line
(2026-11-07). The droplet held the batch's stories as the run had left them, five F stories
unfinished and twelve B0 sessions not yet carried on, so the 108 finished stories went up from
this computer as an archive with their checksums. A Claude Code session there worked from a
brief: it built `main` at `689088c4`, checked the keys without printing them, and ran each
phase as a detached process, each judge a process of its own at six readings at a time, under
a limit of $170, $95 of it Fable's.

- **The run.** The controls came first, as a gate: 72 readings in 8 min for $9.91, every judge
  keeping the original in all 24 of its readings. Then the two decisions: 432 readings in
  1 h 29 min for $154.42, Argon's last reading 23 minutes in, Fable's 52, Astra's 89. $164.34
  in all, against some $150 estimated: Fable $85.24, Astra $72.29, Argon $6.80. Every call was
  answered at its first attempt: none failed, none was refused, none met a rate limit.
  - A decision reading cost Fable $0.57, Astra $0.46 and Argon $0.04.
  - Fable reasoned longer than in the probe, 9,676 output tokens a reading on the mean against
    6,387, and that is where the run went past the estimate.
  - The controls, an easy choice, cost half what was estimated.
- **The two decisions.** The last three columns are the pairs each judge's vote alone gave F,
  of 36.

  | | F won | F lost | tied | p | Fable | Astra | Argon |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | F against B0 | 3 | 33 | 0 | ≈ 1 | 0 | 3 | 2 |
  | F against A1 | 3 | 30 | 3 | ≈ 1 | 1 | 5 | 1 |

  Against B0, F took `clash-4`, `mystery-4` and `mystery-5`, all at seed 3. Against A1 it took
  `clash-4` at seeds 2 and 3 and `quiet-2` at seed 1, and tied `clash-3` s3, `mystery-4` s1
  and `quiet-5` s3. Astra voted for F in each of the six pairs F took.
- **The panel**, over the 72 pairs of the decisions:
  - **Consistency.** Fable and Astra kept their choice when the order turned on 65 and 67
    pairs, Argon on 58.
  - **Order bias.** Argon chose Story 1 in 86 of its 144 readings, Fable in 67 and Astra in 75.
    Whatever leaning on the order Argon has, the rule of both orders takes its vote away
    rather than counting it.
  - **Agreement.** Where two judges both voted they almost always agreed: Fable and Astra on
    58 of 61 pairs, Fable and Argon on 54 of 55, Astra and Argon on 58 of 58.
- **The ratings.** The sum of the four measures, 4 to 40, on the mean, by judge (Fable, Astra,
  Argon):
  - against B0: F 19.1, 18.4 and 18.3; B0 29.1, 24.8 and 29.3;
  - against A1: F 19.9, 18.5 and 18.7; A1 27.1, 22.9 and 28.9.

  Measure by measure, over all three judges, F's stories averaged 4.2–5.1, surprise the
  lowest; B0's 6.5–7.3; A1's 6.1–7.0. Astra was the sternest with every system, as in the
  probe.
- **Length.** Over the 432 readings of the decisions the longer story won 226, 52%. Against
  B0, F's story was the longer in 20 pairs and was chosen in 16 of their 120 readings; against
  A1, the longer in 12 pairs and chosen in 2 of their 72.
- **The reasons.** The agent read a sample and counted keywords over all 432 readings.
  - **Facts that do not hold.** The judges fault the story they turn down for facts that do not
    hold, whichever system wrote it: a stone sold at the bazaar that lies in the hero's palm, a
    relationship named two ways, motives that turn round. Such faults are named in 175 of the
    382 readings F lost and in 24 of the 50 it won.
  - **English words in Cyrillic.** One fault is F's own: English words spelt in Cyrillic in
    the Russian prose (*ledger*, *bundle*, *trunk*, a pasha's *steward*). They are named in 74
    of the 382 readings F lost and in 4 of the 50 it won.
  - **The turning scene left out.** The scene a story turns on falling between its scenes is
    named against F in 22 readings.
  - **Latin script.** F's stories hold more words in Latin script (96, against B0's 17 and
    A1's 7). They are Spanish and Turkish lines of the characters' speech, not English.
- **Checked here.** The results archive was unpacked on this computer and checked three ways:
  - every record's word counts are the final stories' own, read from the 108 traces;
  - every record's sides and choice agree with each other;
  - an independent recount in Python from the raw readings matches `verdict.json` pair by
    pair and judge by judge.
- **The rule.** By spec §11, F continues with 24 of 36 pairs against B0, and the simulation
  stays with 24 of 36 against A1. F has 3 and 3.
  - **What follows** turns on A1 against B0, which T23 did not judge. If A1 wins 24 of its 36
    pairs, the tools switch to A1's pipeline and the simulation is removed; with fewer, the
    track stops.
  - **The ratings do not settle it.** In these decisions each of B0 and A1 was set against F,
    and the two rated alike: B0 6.5–7.3, A1 6.1–7.0.
  - **The cost.** Judging A1 against B0, 36 pairs read both ways by the same panel, would cost
    some $77 at this run's rates: Fable $41, Astra $33, Argon $3.
  - **Not run.** Whether to run it is the owner's call. The readings are in
    `target/fabula-judge-results/` on this computer and in `~/fabula-judge/` on the droplet.

### Post-M9: Fabula — A1 against B0 (done)

With F beaten in both decisions, the owner had A1 judged against B0, the comparison the decision
rule needed to choose between its two branches left (2026-11-07). The Claude Code session on the
droplet worked from a brief. It ran the binary of the decisions, built from `689088c4`, with no
pull and no rebuild, so the judges were shown the pairs exactly as before. The three judges kept
their settings, and the run script gained one phase, `--pairs A1-B0 --seeds 1,2,3`. The limit was
$90, $50 of it Fable's, with the phase's cost read from the call logs every quarter of an hour.

- **The run.** 216 readings in 52 min, Argon's last 13 minutes in, Fable's 34, Astra's 52, for
  $93.62: Fable $50.87, Astra $38.89, Argon $3.86. Every call was answered at its first attempt,
  and the 504 readings of the controls and the decisions were left as they were.
  - **Past the estimate.** The estimate, $77, was F against B0's cost. On this pair every judge
    reasoned longer: on the mean Fable wrote 12,456 output tokens a reading against 9,620 on F
    against B0, Astra 9,383 against 7,975, Argon 4,145 against 3,204. A reading cost Fable $0.71,
    Astra $0.54 and Argon $0.05.
  - **Past the limit.** The limit was passed by $3.62, Fable's by $0.87. A limit checked from
    outside the runner holds only to within what is in flight between two checks, and Fable's
    six readings in flight are some $4.
- **The decision.** The last three columns are the pairs each judge's vote alone gave A1, of 36.

  | | A1 won | A1 lost | tied | p | Fable | Astra | Argon |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | A1 against B0 | 5 | 29 | 2 | ≈ 1 | 2 | 6 | 6 |

  A1 took `clash-4`, `mystery-4` and `mystery-5` at seed 3, `quiet-5` at seed 1 and `villain-1`
  at seed 3, and tied `mystery-5` s2 and `villain-4` s2. The first three are the three pairs F
  took against B0: those B0 stories lost to both. Fable voted for A1 in two pairs, `mystery-4` s3
  and `mystery-5` s3, and for B0 in 30.
- **The panel**, over the 36 pairs:
  - **Consistency.** Fable kept its choice when the order turned on 32 pairs, Astra on 28, Argon
    on 16.
  - **Order bias.** Argon chose Story 1 in 56 of its 72 readings, Astra in 44, Fable in 36. In
    the decisions Argon had chosen it in 86 of 144; on this closer pair its leaning on the order
    grew, and the rule of both orders took its vote away on 20 pairs.
  - **Agreement.** Fable and Astra agreed on 22 of the 24 pairs both voted on, Fable and Argon
    on 11 of 14, Astra and Argon on 13 of 14.
- **The ratings.** The sum of the four measures, 4 to 40, on the mean, by judge (Fable, Astra,
  Argon): A1 22.5, 20.8 and 24.3; B0 28.3, 23.9 and 26.1.
  - **A closer pair.** B0 led A1 by 5.8, 3.1 and 1.8, where it had led F by 10.0, 6.4 and 11.0.
  - **By measure.** Over the three judges A1's stories averaged 5.1–6.0, surprise the lowest,
    and B0's 6.2–7.0.
  - **Read beside a rival.** Set against B0, both rated lower than when each was set against F
    (A1 6.1–7.0, B0 6.5–7.3): the ratings move with the story they are read beside.
- **Length.** A1's stories average 1,253 words, B0's 1,119. A1's was the longer in 26 of the 36
  pairs and was chosen in 52 of their 156 readings; over the 216 readings the longer story won
  104, 48%.
- **The reasons.** The agent read a sample and counted keywords over the 216 readings.
  - **Facts that do not hold.** As in the decisions, the reasons turn on them: broken logic or a
    contradiction is named in 88 of the 156 readings B0 won and in 38 of the 60 A1 won.
  - **A1's faults in the sample:** a theft of ampoules confessed in front of a colleague and then
    booked as a shortage nobody can explain; a choice the plot makes for a character, a relay
    falling out of a pocket; English calques, a temple pond called a *tank*, a *compound*.
  - **B0's, where it lost:** a patient dead at three in the morning breathing in the next scene,
    a panel on the easel and on a shoulder at once.
- **Checked here.** The archive was unpacked on this computer, in a folder of its own, and
  checked:
  - the 504 earlier readings are byte for byte those of the decisions' archive, and the 216
    added are all A1 against B0, each pair read both ways by each judge;
  - every record's word counts are the final stories' own, read from the 108 traces, whose
    checksums match;
  - an independent recount in Python from the raw readings matches `verdict.json` pair by pair
    and judge by judge, in all four matchups;
  - the run script is the brief's, and each judge's log holds 72 readings asked, 72 chosen and
    none failed.
- **The rule.** By spec §11, A1's pipeline would take the tools with 24 of 36 pairs against B0.
  - **A1 has 5.** With F at 3 against B0, neither beats B0, and the track stops.
  - **What stops.** M4 is not built, and neither the simulation nor A1's pipeline is taken
    further.
  - **What is left.** The owner chose to keep the story tools, behind `tools.story` and off,
    running B0 (2026-11-08); a pull request switches them.
  - **Where the readings are.** In `target/fabula-judge-a1b0-results/` on this computer and in
    `~/fabula-judge/` on the droplet.

### Post-M9: Fabula — PR 15, the story tools on B0 (done)

M3's rule stopped the track, and the owner kept the story tools, behind `tools.story` and off,
running B0, and took every recommendation of the switch's forks (2026-11-08; docs/history/fabula.md
§6, T25–T28). This pull request is the switch; the next one removes F.

- **A chapter is B0's session** (`features/story/single_story.rs`). The session M3 judged is
  `single.rs`'s, now asked through an `Ask`: the chapter, its place in the arc, the accepted
  chapters' text, what the person asked of it, and the prefix of its addresses (`b0/` for M3,
  `ch<n>/b0/` for the tools, where the chapter's budget counts every call).
  - **One chapter is M3's, word for word.** A story of one chapter is asked M3's system
    prompt, draft, critique and revision; a longer arc says which chapter of how many it is,
    gives the accepted chapters whole and the person's notes, and its critique adds the
    chapters before and what the arc keeps for later.
  - **24 revisions** (T25 (b)): `most_revisions` is 24, which ends the session after the
    25th version, the judged B0's mean. No target: the judged B0's was F's spend.
  - **The budget is the ceiling.** It is checked before every turn against the whole
    chapter (`ch<n>/`), as `story_continue` checks it, and a spent one ends the session at
    its last version, which P2 asks about; with no version yet it stops the run. Found by
    the run tests: the session first counted only its own calls, so a chapter that an
    earlier run had spent went on.
  - **The window** is the settings' (`compaction.context_tokens`, a managed server's `-c`),
    else what the engine reports when the run starts, else 131,072 tokens. M3's B0 sessions
    peaked at 112,321 to 132,250 tokens in a call, so the default lets most reach their
    revisions.
- **The pauses** (T26 (a)). P1 is asked as F asked it, with no call, so `story_create` opens
  it through the new engine. P2 asks about the last version that does not break off. A
  change is one turn at `ch<n>/b0/h<version>`: the chapter's ask, the version the person
  read as the writer's reply, and their notes — not the session, whose critiques would wear
  the notes away. Its version is the person's (`Human`), and P2 asks about it in turn; a
  revision that breaks off is not kept and is asked again on the next run. Accepted, the
  next chapter opens with the notes left on it.
- **A bug the switch found.** The run's port, which writes the call in flight to the board,
  forwarded `json` and `text` but not `session`, whose default flattens the conversation
  into one prompt: through the app, B0 would have sent its session as a single user message.
  It forwards `session` now; the live run's requests carry the turns as turns.
- **What went.** The landing still reads its picks, assumptions and threads left open from
  the stores, empty under B0. The engine's human language is gone with the summaries it was
  for; the scene played again and P3 are no longer offered — the reading offers no rerun
  when a chapter keeps no scenes, as it already did. The tools' and the settings' texts, the
  README, the manual, spec §9.16 and the changelog's unreleased entries now say what ships.
- **Live: GO** (2026-11-08). `story_chat_live_story` ran on Gemma 4 26B-A4B Q4_1 on a local
  llama-server with a window of 65,536 tokens. It was in Russian, and the person asked for
  changes at chapter 1's checkpoint (`MINDFORK_FABULA_REVISE=1`).
  - **The story finished.** Both chapters were accepted, with 2,264 words, in 35 min 29 s.
  - **The run's settings.** It recorded the window from the server, 24 revisions and the
    budget of 6,000,000 tokens. Every request carried the session's turns as turns.
  - **Chapter 1.**
    - The window ended the session after 17 versions and 33 turns. Its largest call was 59,703
      tokens, and the versions grew from 1,078 words to 1,254.
    - The person's change was one turn: 3,947 tokens in, 32 s. It wrote version 18, a
      `human` one, and P2 asked about it.
    - In all: 1,068,543 tokens in 34 calls.
  - **Chapter 2.**
    - Its draft was given chapter 1's accepted text and the wish left on it, that the logbook
      bring the truth out. In the story, the logbook does.
    - The window ended it after 16 versions: 970,430 tokens in 31 calls.
  - **A model's slip, not the engine's.** Gemma answered one turn of the person's acceptance
    with "starting the second chapter" and made no call; the next turn called. It is the claim
    without a call known from Qwen ([tools.md](tools.md), *a background run is started by its
    call, not by the reply*).
  - **Where it is.** The transcript and the story are in `target/fabula/b0-live-gemma-ru/`.

### Post-M9: Fabula — PR 16, F removed (done)

T28 (a), on PR 15: the simulation, F's chapter loop and the systems A1–A4 go, with their tests
and live smokes (2026-11-08). The commit before it, PR 15's head, is tagged `fabula/f-final`.

- **What went.** Some 25,000 lines, 83 files.
  - `features/story/`: the scene runner, the simulation, the World Master's and the characters'
    contracts and prompts, the leaks' audit, the chapter loop, the Author's replies and
    prompts, the Canon keeper, the staging pass, the steps, the replay, and the harbour
    scene's fixture.
  - `entities/story/`: the events, the world's fold and the witnesses; the outline, the
    register, the review notes and decisions, the assumptions, the take; P3 and the `answer`
    decision.
  - The story database's actor, writers and tables for all of them. The live smokes of the
    scene, the simulation (Gate G1), the chapter, the register, the continuity, the staging and
    the schema probe; 171 unit tests and 15 `#[ignore]` ones. The landing's summary, picks,
    assumptions and threads left open, which nothing wrote under B0 any more.
- **The schema changed in place.** The story database was in no release, so `STORY_SCHEMA`
  stays 1. The simulation's tables leave the DDL, `question.kind` loses `scene` and
  `answer.decision` loses `answer`. A file an earlier build wrote still opens: the DDL is
  `CREATE … IF NOT EXISTS`, and the old tables are left as they were. `mindfork stats`
  reads the kept tables alone.
- **An approved canon is frozen.** The canon froze once the story had events, and under B0
  it never would. It now freezes once approved, which `story_create` already enforced.
- **The runner keeps B0 and the judging.**
  - **The target.** B0's equal cost had been F's average spend on the premise. Without F, it
    is the spend `--target-usd` or `--target-tokens` names, in `run` and in `batch`. Without
    either, the session ends on its 24 revisions, as the story tools' does.
  - **The names.** `--system` defaults to B0 and refuses any other. The names F and A1–A4
    stay, so that `verdict` and `judge` still read M3's stories on disk.
- **The dead-code allow went with it.** `shared::storage` had carried `#[allow(dead_code)]`
  on the story module "until the last consumer"; removing it found five items only F had
  used, now gone or `#[cfg(test)]`.
- **Checked here.**
  - B0's system prompt, draft, critique and revision, on the fixture and all twelve frozen
    premises, and a chapter's prompts for a longer arc, were dumped before and after the
    removal: byte for byte the same (158 KB).
  - `cargo test`: 4713 passed, 314 ignored. Clippy and every repository gate are clean.

### Post-M9: Fabula — the story settings in the user's words (done)

- **What.** The Russian names of the story engine's settings, its three tool labels in
  the feed, two help lines and the `mindfork stats` labels said *istoriya*: the word the
  same interface already uses for a conversation's history — "history compaction", the
  self-model's history, the LLM history, "read the summarized history". In the Tools tab
  *Istoriya: run time limit (s)* read as a setting of the chat's history, not of a text
  being written. They now say *rasskaz*, the everyday Russian for a written story: the
  group *Generatsiya rasskazov (experimental)* — story generation, the analogy with the
  *Image generation* group being the user's choice on the first screenshot of the change
  (2026-11-08) — the toggle *Instrumenty dlya rasskazov* (the tools for
  stories), the rows *Rasskaz: …*; the four descriptions, the help's "a subagent, a
  dialogue or a story", the gate's line and the stats' labels follow. The two tool results
  that send the user to the settings name the new group, in both locales. In English the
  group header is *Story writing (experimental)*, beside *Image generation* and *Web
  search*; the *Story tools* toggle and the *Story: …* rows keep their names, which the
  manual uses.
- **Why this noun.** *Rasskaz* is what a Russian speaker says for "write a story", it
  cannot be read as a history, and "a rasskaz in two or three chapters" is what the manual
  promises ("a short story of two chapters"). *Povest'* is the accurate genre for prose
  with chapters but bookish; *kniga* (a book) overstates two chapters; *syuzhet* is the
  plot. The new prefix is as wide as the old one, so the value column does not move; the
  widest new label is 30 cells under `LABEL_CAP` (35).
- **What stays.** The model-facing strings — the `tool.story_*` descriptions and results,
  some seventy — keep *istoriya*: the model reads them, nothing collides there, and the
  chapters and questions the user reads are the model's own words. The released CHANGELOG
  entries and the 0.24.0 post keep the name the release shipped under. The manual's
  section stays *Stories (experimental)*, its anchor with it; only the settings path in it
  changed.
- **Checked here.** No test or fixture pins these strings; the locale files are loaded by
  `include_str!`, so `cargo test` is the gate: 4717 passed, 307 ignored, as before this change. A wording change with no code
  behind it: no live run.

### Post-M9: a story as one text — `/story view`, `/story save` (done)

2026-12-17. The owner's first real story (three chapters, 31 thousand characters, on
`gemini-4-hydrogen`) was finished and stayed in chapters: nowhere was it one text. The
owner's question was a tool that joins files, or, *if the chapters are marked as the
story's*, commands over the story. They are marked: a chapter's source is
`story://<chat>/<story>/chapter/<n>`. So commands (F1 (a)): no turn of the model, no tokens,
the chapters word for word, and stories already written are covered. Design:
[docs/research/file-view-and-story-text.md](../research/file-view-and-story-text.md).

**What was done.** `/story` lists the chat's stories; `/story view` and `/story save` are
`/file view` and `/file save` over the whole text ([ui-feed.md](ui-feed.md), *a chat's file
read in the feed, and saved to disk*). `features/story/whole.rs` gathers,
`app/orchestrator/story_text.rs` answers.

**Decisions.**

- **Two sources, each with a gap.** An attachment is gone once the person takes the chapter
  out to save context; the database is kept under the chat the story was written in, so a
  clone has none. The attachments come first and the database fills in the rest.
- **Never a draft.** `export.rs` takes a chapter's latest version while it is being
  written; here it is the accepted one, or the one the last checkpoint asked about
  (`story_text_of`, read-only beside a run).
- **The title is read from the `story_create` call.** The story keeps only the id made of
  it (`prostoy-turist`, in Cyrillic), and no schema step was worth a heading.
- **`tools.story` does not gate them**: they read what exists.
- **An "attached" note cannot tell how to read a chapter.** It is wiped in the same landing
  by the refresh that shows the notification. The notification stays, so `/file view` with
  the chapter's name is said there, to the person and the model at once.

**Live: GO** (`a_finished_story_is_handed_over_e2e_live`, 2026-12-17, the native Gemini
client, English and Russian): the last chapter accepted with "how do I get the whole story
as one file?", and the same asked later in a fresh chat. The reply must name `/story save`
and hold no sentence of the chapters.

| | accepted and asked | asked later |
| --- | --- | --- |
| results name the commands, `gemini-4-hydrogen` | 4 of 4 | 4 of 4 |
| results name the commands, `gemma-4-31b-it` | 4 of 4 | **0 of 4**: no call, the chapters retyped |
| and `story_status`'s description, `gemma-4-31b-it` | 8 of 8 | 8 of 8 |
| and `story_status`'s description, `gemini-4-hydrogen` | 8 of 8 | 8 of 8 |

A result reaches a model that calls; what a model that does not call must know goes into
the description.

**The owner's story**, on a copy of the chat: *Prostoy turist* — three chapters, 55 KB, the
title and the headings in place; with chapter 2 taken out of the chat the text is the same.
The three attachments equal the accepted versions byte for byte. 5306 tests green, 336
ignored.

### Post-M9: the writer reads the idea itself, and a fresh editor a version that repeats (done)

2026-12-30. The owner asked how the story tools could write better, with two stories of one
idea: Claude Opus 5.5's in one pass, and the tools' on `gemini-4-hydrogen`. Then they
imported the chat the second was written in, whose database answered most of it. Design and
every measurement: [docs/research/story-writer-idea.md](../research/story-writer-idea.md).

**What was found in the owner's story.**

- Five of the idea's fifteen details were lost in the canon, which was all the writer saw.
- What the owner added when they approved the canon was recorded, called "taken into
  account" by the assistant, and read by no one: `advance` took notes from the chapters'
  checkpoints alone.
- 50 of 72 revisions were the version before, letter for letter, at 2.7–2.8 million tokens a
  chapter.
- The last chapter's title gave its ending away.

**What was done.**

- **The idea beside the canon** (`features/story/idea.rs`). The orchestrator lifts the
  person's messages before the canon and the files they attached, no model between; they are
  kept in the approval's evidence, so no schema step, and every chapter's system prompt has
  them with what was said at the approval.
- **A version that comes back unchanged opens the session again** (`single::opens_at`): the
  next critique has the chapter's ask and the text before it, and none of the session's
  critiques. The same text a third time ends the session (`Ended::Settled`). Read from the
  replies, so a resume needs no mark.
- **A title gives nothing away**: a clause in the prose's rules and in the critique.

**Two of the agent's own first advices were measured and were wrong.**

- *Cut the rounds to six or eight.* M3's 36 sessions had every version, so versions of one
  session were judged against each other: the last beat the draft 25 to 3, version 4 26 to 3
  and version 8 22 to 10. What is wasted is a round that changes nothing, not a late one.
- *Rewrite the prompts.* A writer with three treatments, a shorter form and a two-sided
  critique beat one pass 36 to 0 and lost to the engine as it stood 0 to 12. So this change
  mends what lost information or paid for nothing, and the craft goes one change at a time
  (roadmap).

**Live: GO** (`story_run_live_writes_a_story_from_an_idea`, `gemini-4-hydrogen`, native
client): three stories of the owner's idea to their end, 441 calls, none of them failed. 14
of 15 details in each; 31 of 216 revisions repeated the one before; 3.9–4.3 million tokens a
story against 8.26. The version a chapter ended on beat the one it first came back at 14
votes to 0, with 4 split. Against the owner's story 7 readings of 12, not settled; against
Opus's none of 12. No session settled, so that end is covered by the unit tests alone. The
investigation cost $36.4 of the owner's $50.

5458 tests green, 339 ignored.

### Post-M9: a model of its own for a story's writer (done)

2026-12-30. The owner read the story the engine wrote on Claude Opus 5.6, called it another
level, and asked how a writer could have a model of its own, doubting the settings: many
providers, local servers, sampling. Design, with what the owner decided and what the agent
did: [docs/research/story-writer-model.md](../research/story-writer-model.md).

**Why two rows were enough.** The impersonation engine, a full second engine, has 22 rows and
a sampling page. A writer needs neither: its sampling was fixed in the code from the start,
a provider has one key for the whole application, and its section keeps an address whichever
mode the chat is in. What is left to choose is who and which model. A local writer is the
chat's own, since a second managed server needs memory for a second model.

**What was done.**

- `tools.story_writer`: `shared` or one of the six clouds, a model kept for each. A field
  with an enum of its own: no schema step, the values named in the ledger.
- `features/story/writer.rs` reads it with the turn: the chat's model, a cloud's, or what is
  missing. The client is built when the run starts, by `shared/api/cloud.rs` — the factory
  taken out of the supervisor, which the roadmap had named as the groundwork.
- The model picker's list for the writer's row, from its provider's section and key.
- A run on a writer of its own takes neither the window nor the decoding the settings name
  for the chat's engine, and has a session budget of its own on a provider the chat is not on.
- The started line and the landing name the model; `/story` and the story's file do not.

**A third row the owner had not been told of**, the provider's key, shown while a cloud is
chosen: a key can be entered only where a slot is set to its provider, so with a local chat
there was nowhere to put one. The video and the picture slots had met the same.

**A missing writer is said where a spent budget is**, after the answer is read, so the
approval is kept and "go on" starts the chapter once the settings are mended. Said first, it
would also have refused the acceptance of the last chapter, which needs no writer.

**A gate that caught an omission.** The privacy policy has a Russian edition and four pages of
the installers made from the two; only `wizard_rtf.py --check` knew. The passage that says where a story's
chapters go now says it of a writer too, in both.

**Live: GO** (`story_chat_live_story`, `MINDFORK_FABULA_WRITER`): a chat on Gemini with a
writer on Claude Haiku 5.5, one on Haiku with a writer on `gemini-4-hydrogen`, and one on
Haiku with `google/gemma-4-31b-it` through OpenRouter. Each landed its first chapter; the call
log has the chapter under the writer's model alone and the person's reply read by the chat's.
OpenAI, Grok and DeepSeek have no key on the machine and were not run. With no
key for the writer nothing starts, and both chat models tried, Haiku and `gemini-4-hydrogen`,
say why.

**Found by the run without a key**: a variable set and empty counted as a key, so a run
started and ended with the provider's `401`, and a chat's engine said it was ready.
`resolve_api_key` reads it as none now.

5477 tests green, 341 ignored.
