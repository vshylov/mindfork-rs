# Lessons

Traps this project has already hit, and the practices that came out of them.

The engineering journal (`CLAUDE.md`, split into `docs/journal/`) records every track
in full. While it was one file it was loaded whole into every session, so an agent
working on *anything* incidentally knew about every trap the project had ever hit.
This file replaces that serendipity: the subset that would change what you do on an
**unrelated** task.

Read it before implementing, not after. Each entry is a rule, the incident that
produced it, and a pointer to the journal entry holding the full story. Where a trap
is recorded more than once, that is noted — the recurrence is the evidence of how easy
it is to hit.

Sections 1–4 apply to any task and are the ones to read first; 5–10 are area-specific,
so read the section that matches what you are touching.

1. Process and tooling traps — delegation, git, scripts, pipes
2. Testing discipline — mutation testing, vacuous and wrong-premise tests
3. Measure; do not assume — instruments that lied, plans the numbers overturned
4. The recurring defect class: a message must close the door
5. Terminal and ratatui rendering — wide glyphs, redraw, clusters
6. Windows and cross-platform — paste, `PATHEXT`, keyboard protocols
7. i18n, gates and localization — the two axes, dynamic keys, scanner blind spots
8. Storage, schema and data safety — migrations, additive change, backups
9. Live runs and model behaviour — fixtures, controls, go/no-go
10. CI and infrastructure — caches, minutes, gates that pass for the wrong reason

---

## 1. Process and tooling traps

**A write that reads the same file inside its own argument list truncates it
first.** `open(p, "w").write(open(p).read().replace(a, b))` — Python evaluates
`open(p, "w")` before the inner read, so the file is already empty when it is
read, and the result is a zero-byte file. It cost `site/templates/base.html`
(restored from git). Read into a variable, then open for writing — or use a small
`edit(path, old, new)` helper and never write the pattern again.
— *stage 5b of the public-release track*.

**A template engine reports a broken parent as broken children.** With
`base.html` truncated to nothing, Zola/Tera said *"Block `title` is not defined
in any parent template"* against `404.html`, `blog.html` and every other
template — none of which had been touched. When a build suddenly fails in files
you did not edit, check the file they all extend before reading a single one of
them.
— *stage 5b of the public-release track*.

**A crate's `include` list is a build input list, and only a verification build
knows what is on it.** Trimming `cargo package` from 26.8 MiB to what "a build
needs" dropped two things that a build did need: the Russian legal texts, which
`shared/credits.rs` pulls in with `include_str!` (a missing file there is a
compile error, not a missing document), and `assets/mindfork.ico`, which
`build.rs` embeds into the Windows `.exe` — its absence is only a *warning*, and
the consequence is a binary with no icon. `cargo package --no-verify` reports
neither. Run the real one, and read its warnings.
— *stage 5a of the public-release track*.

**A pull request that must not be merged yet is a draft, not a paragraph.** The
site's texts for a release were a pull request of their own, to be merged after
the version bump — before it, the site deploys at once, since the gate holds a
deploy only while `Cargo.toml` names an unpublished version. That was written at
the top of its description, of the release's, and in three reports. It was
merged with the four pull requests under it, and the site described the mode a
release early. A description is read by whoever opens it; the merge button reads
one thing, and a stack being merged is a row of green buttons. Mark what must
wait as a draft the moment it is opened, and say in the body what makes it
ready.
— *release 0.13.0*.

**Never `git checkout -- <file>` to undo a scripted mutation.** It discards *all*
uncommitted work in that file, not just the mutation. Commit first, back the file up,
or apply the mutation as a reversible patch. **Recorded five times** — the fifth
(*help keycaps no longer looked up as keys*) took the backup first and then undid the
mutation with `git checkout` anyway, out of habit; the backup, not the revert, kept the
fix. Restore **from** the backup. The first four cost a
`Cargo.toml` feature trim plus the whole of `code.rs`, then all of `apply.rs`, then a
third file that had to be reconstructed by hand — and then, in the session that had
this very entry in context, an hour of a stage's work in one file, because the
mutation being undone was a *one-line* experiment and the revert looked
proportionate to it. That is the shape of the trap: the command is scoped to the
mutation in the author's head and to the file on disk. What made the fourth cheap
was accidental — every edit had been applied by a script kept outside the tree, so
re-running three scripts rebuilt the file. **Make that deliberate**: commit before
mutating, and treat "I will just revert it after" as the moment to commit rather
than the reason not to.
— *vendored syntax grammars for 19 languages*, *MCP servers in the settings window*,
*collapsible tool calls, and the collapse state per chat*, *the code workspace —
stage 2*.

**Keep subagents out of a second build of the same crate.** An agent building in a
*copy* of the tree poisons the shared `target/`, so `cargo test` runs artifacts
compiled from other sources — seven tests "failed", six with `Cargo.toml` /
`Cargo.lock` / `assets` **not found** (`CARGO_MANIFEST_DIR` baked in from the copy).
`cargo clean -p mindfork-rs` fixed it. Treat a cluster of path-not-found failures as a
build-artifact symptom, not a code one. Cost ~20 minutes of false debugging.
— *embedding-model change — stage 2 (re-embedding in place)*.

**Never pipe a command whose exit code you are checking.** `cargo clippy … | tail`
reports **`tail`'s** exit code, so a `&&` chain sails past a failing gate — that is how
a commit landed with clippy red. Same shape with `./mindfork-rs restore … | tail`,
where a refusal read as `exit=0`. **Recorded four times**: the third was
`cargo fmt && cargo clippy … | tail -5 && git add -A && git commit …` written by an agent
with this very entry in its context — the lint failed, `tail` succeeded, and the commit
landed red. The fourth hid the *reading*, not the chain: a loop over the repository
gates printed each one's `| tail -1`, and `wizard_rtf.py --check` ends on an `OK` line
*after* the two `STALE` lines that failed it — the installer's privacy pages, which are
generated from `PRIVACY.md` alongside the site's, so an edit to the policy owes both
regenerators (`site_legal_pages.py` and `wizard_rtf.py`). Reading a gate's output is exactly when the pipe is tempting, so put the
output in a file and let the **command's own** status drive the chain:
`if cargo clippy … > log 2>&1; then commit; else read the log; fi`.
— *in-feed text search (`Ctrl+F`)*, *password-protected backups*, *sandbox file exchange —
stage 3*, *a fetched page and its birth turn*.

**Re-apply and re-verify your own edits to any file a running agent owns.** An agent
finished writing a file *after* the main session had edited it and silently reverted
the edit — a section-number fix the first time, an i18n key rename the second.
**Recorded twice.** Give parallel agents disjoint file sets; split large files at
heading boundaries so they cannot conflict.
— *confirmation before dangerous tool calls*, *history compression — stage 1*,
*English source-language migration*.

**A batch-patch script that asserts mid-batch and dies writes nothing** — silently
losing the whole batch. It cost an early return in `handle_key`, found by a test rather
than by eye. Validate the whole batch before writing any of it. Related: parse a
structured file before writing it back — a locale bundle value may be a string *or* an
array of strings, so a single-line regex edit mangles multi-line hints.
— *in-feed text search (`Ctrl+F`)*, *the assistant can watch a YouTube video*.

**Renumbering a spec section: grep by keyword, not by file**, or you renumber the
neighbouring feature's references too.
— *confirmation before dangerous tool calls*.

**The `(.+?)\s*$` trim idiom is quadratic in Python; pin both edges with `\S`.**
`.` matches whitespace too, so the lazy group and the trailing `\s*` re-split the
same tail on every expansion — the shape SonarQube flags as S8786. It cost
`link_check.py` its code-span regex (rewritten as a manual scanner), and the very
next tools script shipped it again in two title patterns, measured at 397 ms on
one 8 KB line. Capture `(\S(?:.*\S)?)` instead, or trim outside the regex; atomic
groups need Python 3.11+, which the tools cannot assume. **Recorded twice.**
— *SonarQube backlog — triage + stage 1 (Python tools)*, *SonarQube follow-up —
the doc gate's regexes and one test's complexity*.

**A new `tools/*.py` that takes a CLI path must canonicalize and confine it
before touching the file system.** SonarQube's agentic-workflows rule
(`pythonsecurity:S8707`) reads every `open`/`mkdir`/`read_text` on an unvalidated
argparse path as an injection sink — two of them dropped a PR's new-code
security rating to C and blocked the gate. The fix it accepts: `Path.resolve()`
then `is_relative_to(base)` against the directory the tool is meant to work in —
not a `startswith` prefix test, which the rule's own documentation calls out as
the partial-path-traversal pitfall.
**And the guard has to sit next to the call it protects**: the same family fired
twice more on a script that ran `cargo test <name from argv>` — first
`pythonsecurity:S8701` for interpolating the name into a `shell=True` command
line, then, once that became an argv list, `S8705` on the surviving path,
because the name was validated in `main` while the subprocess call lived in
another function and a taint analysis does not follow a guard across that
boundary. What it accepts is validating immediately before use and passing the
**match object'''s own output** rather than the string it came from. The rule is
right for a human reader too: a check one function away reads as safe and is one
refactor from being gone. **Recorded five times** — and the fifth shows the
cheaper answer the paragraph above only hints at. The web demo's build tools
took `--binary`, `--libs`, `--out`, `--node` between steps of **one** pipeline:
nobody outside it ever chose those paths, so confining them would have been
ceremony. They went: each step reads what the one before wrote, in places one
module names (`tools/web_demo/paths.py`), and the findings left with the
arguments. **Before giving a tool a path argument, ask who would ever pass a
different one**; if the answer is "the next script", it is a constant. The same
pull requests add a rule about **stacks**: each pull request of a stack is judged
against its own base, so a probe's pull request stays red on findings its
successor has already rewritten away — and a fix made on top never reaches it.
Look at the gate of every pull request in the stack, not the top one.
— *demo screenshots — stage 1*, *the code workspace — stages 0 and 1*,
*Scoop and the AUR*, *website — the web demo's manifest, its asset, and the
release's job*.

**The `LICENSE` file is a machine input; keep it byte-identical to the canonical
text.** An addendum appended to it — however clearly marked as "not part of the MIT
License" — makes the `MIT` SPDX identifier published in `Cargo.toml`, `nfpm.yaml` and
the README badge untrue, and license scanners that match by *similarity* (GitHub's
`licensee`, distribution audits) start reporting "Other"; MIT is short enough that a
few lines is a large fraction of it. Anything the project wants to say around the
license goes in a separate file, and a gate test pins the license file's shape.
— *a disclaimer for what the models say and do*.

**To re-render the screenshots you need JetBrains Mono as TTF, and the machine
probably does not have it.** The family is deliberately not vendored, so
`tools/screenshots.py` probes the system and exits when the probe misses. Do not
go hunting for an installer: the woff2 faces the website already ships
(`site/static/fonts/`) are the **full** family, not a subset, and `fontTools`
(with `brotli`) writes them back out as TTFs for `--font-dir`. Confirm the faces
are faithful before trusting a regeneration — re-render at the *old* settings
first and check the images come back byte-identical, which is cheap because the
pipeline is deterministic.
— *the canvas padding measured in cells*.

**When only the change can be carried into a committed screenshot, compare in RGB
and mask per channel.** The committed PNGs are Windows renders, so a Linux render
differs in a fallback icon's box, and the way to regenerate is to paste into the
committed image only the pixels where the new Linux render differs from the old
one. Two Pillow defaults make that step lie: `getbbox()` on an RGBA difference
looks at the **alpha** band alone and reports "no change" for two images that differ
everywhere else, and a mask made with `convert("L")` drops a difference that sits in
one channel and rounds to zero in luminance. Convert to RGB, build the mask from the
per-band maximum, and check the result against both images — differing from the
committed one in the change's box only, and from the new render in the icon's box
only.
— *backup and restore on a pool of threads*.

**Anything a build script stamps into the binary goes stale the moment the script
declares `rerun-if-changed`.** Cargo then re-runs it for those paths *only* — ours
are `dictionaries/`, `assets/`, `syntaxes/` — so editing `src/` rebuilds the binary
without re-running the script, and a compiled-in timestamp/SHA freezes at whenever
one of those directories last moved. Forcing a re-run on every build pays for it in
the script's own work on every `cargo check`; watching `src/` too buys *partial*
accuracy, which is the worse failure — the value looks equally confident when it is
right and when a `Cargo.toml` edit relinked the binary behind it. The way out is to
show the value only where it is true (the "About" tab's build date is release-only,
`credits::build_date()` returning `None` under `debug_assertions`) and to make the
gate a test, not a comment. And prefer a fact the build owns over a fact the
filesystem owns: the executable's mtime is accurate until a copy, a backup restore
or a rewriting tool turns "built on" into "touched on", with no way to tell.
— *the build date on the "About" tab*.

**A build script's output outside `OUT_DIR` is also one of its inputs — declare it.**
`build.rs` copies `dictionaries/` into `target/<profile>/data/dictionaries/` so a dev
build has spellcheck, and it declared only the *source* as `rerun-if-changed`. Delete
the destination — wiping `data/` is the ordinary way to get the app back to a fresh
install — and nothing ever recreates it: cargo re-runs a build script for its declared
paths alone, so neither a no-op build nor one that recompiles and relinks the whole
binary for a `src/` edit touches it, and the build quietly runs with spellcheck off.
A declared path that does not exist counts as changed, so naming the destination is
the fix; naming it *naively* costs a re-run on every build, because the copy stamps
"now" on files cargo then compares against the fingerprint. Copy only what differs and
give the copy its source's timestamp, and the destination settles. The same shape
applies to anything a script writes where cargo is not looking.
— *the dictionaries that were copied exactly once*.

**A top-level directory here is a build input, so renaming one is not a docs edit.**
`assets/` (ex-`artwork/`) reaches the `.exe` through `build.rs` (`rerun-if-changed`
plus the `winresource` icon), the Linux packages through `nfpm.yaml`, the Windows
installer through two backslash paths in `mindfork.iss`, the site deploy through a
workflow `paths:` trigger, and two tests through `CARGO_MANIFEST_DIR` joins. Only
that last group fails `cargo test` — a sweep that fixes the prose and the Rust leaves
a green suite and a silently broken installer. So before renaming anything at the
repository root, grep the name in `build.rs`, `packaging/`, `.github/workflows/`,
`tools/`, `.gitignore` and `.dockerignore`; `git mv` first so history follows; rewrite
by pattern, not by eye; and assert that the ordinary English word which happens to
match survives the substitution — here the OFL's permission "to create artwork".
— *`artwork/` renamed to `assets/`*.

---

**Remove a scratch print by reversing its replacement, never by `git checkout --`
of a file that carries the stage's uncommitted work.** A scratch `eprintln!` for a
live measurement was dropped with `git checkout -- tool_loop.rs`, which restored
HEAD and took the stage's own patch in that file with it; the live runs before it
were valid, the build after it was not, and the patch had to be re-applied from
its script. Keep the print's insertion and its reverse in one scratch script, or
commit the stage before measuring and revert only then.
— *the loops' timings*.

**`default-features = false` removes behaviour, not just weight — read what each
default feature *does* before trimming it.** `reqwest` has been declared that way
since M1, to choose its TLS backend, and two of the defaults it dropped were not dead
weight: without `charset`, `Response::text()` is `String::from_utf8_lossy` whatever
the response declares, and without the decompression features a body a server
compresses unasked arrives compressed. Neither fails. Every letter of a windows-1251
page simply came back as U+FFFD — into a tool result, into the attachment made of it,
and into that attachment's search index — while the method kept its name and its
signature and only its meaning changed. When a feature list is trimmed, grep the
crate's source for `cfg(feature = "…")` and `cfg(not(feature = "…"))` on the methods
the project actually calls.
— *a fetched page is read in its own encoding*.

**Before a browser check, confirm the server answering is yours.** `python3 -m
http.server <port> &` on a port another process holds prints `Address already in use`
to the log nobody reads and exits, and the browser keeps getting answers from the
process that holds it. The release 0.26.1 draft's web demo, checked that way on port
8765, said `mindfork v0.25.0` and a build date two days old: a preview server left
running since 2026-11-10 was serving the repository's own old build from
`target/web-demo/site`, while the draft's state held 0.26.1. Time went into an
emulator that was not at fault. Pick a port `ss -ltn` shows free, and before the browser
starts, `curl` a file only the thing under test has — the asset's `manifest.json` names
its application and commit.
— *release 0.26.1, the draft*.

**A doc link is checked by `cargo doc`, not by clippy or the tests.** `[`Item`]` in a
doc comment is resolved only by rustdoc, which nothing ran until 2026-11-20: by then 61
links and tags were broken. Most were renames (`execute_call`, `provider_order`, the
status bar's `lines`) and items out of scope; the trap worth remembering is the rest —
**a link to an item that exists only under `cfg(test)`** (a test helper, a gate test,
`MockSupervisor`) **or only on one platform** reads fine in the source and is broken
wherever that `cfg` is off. Name such an item in a plain code span, not a link. The
reverse holds too: a doc comment *inside* `#[cfg(windows)]` code is checked only on
Windows — two such links were found only by the Windows job. A private item in another
module does not resolve either, even in a binary crate that documents its private items.
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` now runs in CI beside clippy, on Linux,
Windows and macOS.
— *quality — rustdoc lints are a gate*.

## 2. Testing discipline

**A smoke that something "is not interrupted" must outlast every grace the old code
had.** The smoke for MCP's per-server apply started a call on one server, edited
another, and asserted the call answered. Held for 2 s it passed on the code it was
written to catch — that code killed the untouched server too, but a stopping server
gets 3 s (`SHUTDOWN_GRACE`) to finish on its own while the tool still holds its
connection, so the call finished first. Held for 5 s, the old code cut it ("connection
closed by the server"). Before trusting a green "survived", find the timeouts, grace
periods and retries on the path, make the operation longer than all of them, and run
the control.
— *MCP: restart only the server that changed*.

**Mutation-test every load-bearing line, and read a surviving mutation twice.** A
surviving mutation indicts the *mutation* as often as the test: one "survived" only
because it had been applied to a different section than the test measured. Conversely,
nine mutations in one change caught eight defects and the ninth exposed a genuinely
untested claim, without which the whole fix was never consulted. A third outcome is
neither: the mutation is real but **no realistic input distinguishes it**. Loosening an
exact string match to `contains` survived because no provider error name contains
another as a substring — the fixture, not the code, was the problem. The fix is to
assert the *input contract* instead (feed it the one shape a call site could plausibly
confuse it with), or to stop claiming the property in the comment.
— *self-model injection — per-section budgets*, *MCP servers — secrets for the `env`
map and JSON import*, *engine failures stop being silent*.

**Put the thing under test second, and more than one of it: a value of 0 or 1 makes
several operators one.** Nineteen mutants lived in the feed's landing code and in the
orchestrator's refresh because each fixture stood on a degenerate value. One blank row between two lines is a distance of
1, where `a - b` and `a / b` agree. A block that is never the feed's first is held by
`first + rows` and by `first * rows` alike — and one that is always a block's first
line has `last.row == 0`, where `row - last.row` is `row + last.row`. A view held at
row 0, or scrolled to the far end, never stood a few rows down. And a count of events
(*more than one landing, every one a hold*) was met by the hold that delivered the
notice, so the rebuild after the turn was never required. Give the fixture two blank
rows, a second line in two pieces, the first block **and** a later one, a view at row
4 — and assert the event that matters by what it carries, not by how many there were.
— *nineteen survivors of one pull request's replay*.

**A fixture ordered the opposite way to production hides an ordering bug behind a
green test.** The self-model screen reversed the list it was handed, under a comment
claiming "newest on top"; the snapshot already arrived newest-first, so the screen
showed the **oldest** observation at the top for as long as the feature existed. The
one render any gate looked at was the demo capture — and the demo fixture lists its
observations oldest-first, so `.rev()` produced a correct-looking screenshot. Build
the fixture the way the producer actually emits it (here: the `ORDER BY … DESC` the
query really uses), and assert the order, not just the geometry.
— *the self-model screen lists its observations newest first*.

**A test that waits on an event must bound the wait, or a regression hangs instead of
failing.** The orchestrator's `wait_for` helper blocks until the event channel
*closes*, so removing the code under test made a run sit past ten minutes; wrapped in
a five-second `timeout` it fails immediately and says what it was waiting for. In CI a
hang reads as broken infrastructure rather than a broken promise, which is the worse
of the two failure modes. **Recorded twice**: two client tests joined a scripted stub's
thread with a bare `join()`, and the first mutation that changed the order of requests
left the stub waiting for a connection that never came — the mutation run sat for
sixteen minutes at zero CPU and looked, from outside, like a stuck task. The obvious
repair was wrong too, and the next run said so: a `tokio::time::timeout` around
`spawn_blocking(join)` makes the test *panic* on time, and then the runtime's shutdown
waits for that blocking task, which is still running — the §1 entry on runtime drop,
met from the other side — so the run hung past its cap exactly as before. Bound the
**thread itself**: the stub accepts under a deadline and returns what it saw, and a
plain `join` then fails on the missing request. Give a mutation harness its own
wall-clock cap as well, so a hang is reported as a finding rather than waited out.
**A third time**, with this entry unread: a new test joined `path_server`, a stub that
had never been bounded, and a mutant that skipped `/props` held the run for half an
hour with no cap on the harness either. Bounding one stub fixes one test — when you
touch a test file, bound **every** stub a test joins, through one shared accept
(`accept_before` in `openai/client.rs`).
**And a fourth, the same day, on the event side**: a live smoke waited with bare
`wait_for` for the note its fix emits, and its control arm — the fix switched off —
emits no note, so the red run sat for ten minutes instead of failing in eighteen
seconds. The event a change *produces* is exactly the one its control arm will not:
bound every wait for it, in the unit test as well as in the smoke.
**A fifth**, and what it cost this time was a verdict: a test on a paused clock waited
with bare `wait_for` for the status of a restart, its mutant made the restart never
happen, and the run stopped there; killing the hung process to let the run go on
recorded the mutant as *survived*, since a killed process prints no `FAILED`. On a
paused clock a bound costs nothing — the timeout fires the moment the runtime is idle.
**A sixth**, with no mutant involved: a new test's scripted engine gave its second
reply to the title request the first exchange fires, so the regeneration under test
was handed the third script — an error — and a bare `wait_for` for its landing sat
until the run's own limit. A scripted engine is read by **every** request the app
makes, not only the turn's: start such a test from `no_auto_cfg`, and bound the waits
so the next surprise is a failure with a name.
**A seventh, and the last of this kind**: six recordings each bounded the one wait
that had bitten, and the helper under all of them stayed as it was — 519 calls of the
orchestrator tests' `wait_for` against 4 of its bounded variant. A mechanical pass
(cargo-mutants over two pull requests' diffs) found it in an afternoon: 25 of the 27
mutants that ended in a timeout were that helper, waiting under a handler that did
nothing. **Bound the helper, not the call**: `wait_for` itself fails after a minute
now, and a thread stub accepts through `shared::http_stub::accept_before`. A trap
recorded for the third time is a defect in the shared code, not in the next test.
**And a loop is a wait.** `while !rows[1].contains(…) { feed.scroll_down(1); … }` ends
only when the feed moves; with `scroll_down` or `render` doing nothing it ran for
ever, where every assertion around it would have failed in a millisecond. A test's
loop that waits for the code under test to make progress is a `for` over more steps
than an honest run takes, with a `break` and the assertion after it — not a counter
and a bail-out inside, which are lines a green run never executes and the quality
gate counts as uncovered new code. Which stubs need a deadline is the same
question asked of a socket: only the ones a test **waits for** — a thread it joins,
a task it awaits; of twenty bare `accept()`s that was two.
— *engine failures stop being silent*, *a tool's images reach the model through a
gateway*, *whether a gateway's model takes images comes from its catalogue*, *a chat
whose history carries images, on an engine that takes none*, *`Ctrl+R` and `Ctrl+E`
keep what they cut as a branch*, *the tests' shared waits are bounded*, *the stubs a
test waits for, and the loops that wait*.

**A paused clock fast-forwards an idle runtime, and real I/O is idle.** A test paused
tokio's clock to make ten minutes of a monitor's polling free, against a real TCP stub.
Waiting on a socket is the runtime having nothing to do, so the clock jumped to the next
timer — the probe's 10 s connect timeout — and a connection still on its way failed
in 0.7 ms of real time. It happened once in forty CI runs, on macOS. The same sleep also
let the test end after none of the polls it was about. If a test needs both a paused
clock and real I/O, keep the runtime busy (`yield_now` polls the I/O driver without
moving a paused clock), move the clock with `advance` in small steps, and count the
events the test is about at the far end of the socket rather than trusting the clock
to have produced them.
— *the steady-monitor test on a paused clock*.

**On a path built to degrade gracefully, `is_ok()` can never be the assertion.** A test
asserted `is_ok()` on a tool that turns an index failure into a normal answer, so
bypassing the query escaping entirely still passed. Assert *which* answer comes back.
— *history compression — stage 3 (the read-back tools)*.

**Beware the vacuous assertion — a value equal to the type's default proves nothing.**
A language assertion passed with the seeding code removed, because the builder defaults
to the same value the config deserializes to. Two more in the same change: a "don't
rewrite" test compared bytes of a file the program had itself written (a rewrite
reproduces them exactly), and a "corrupt config" test never reached the guard it was
meant to exercise. All three found by mutation, not by passing.
— *the Windows installer can provision the Python sandbox*.

**Tests that assert an absence can pass for the wrong reason.** Converting a fixture to
in-memory storage failed six tests loudly — and two more *kept passing*, because they
assert an absence and an always-empty store satisfies them either way. The hazard is
not the six that shout, it is the two that do not. Elsewhere, two specified checks
turned out structurally incapable of failing at all.
A third shape: an assertion that a *debounced* side effect did **not** fire passed with
the defect applied, because the test's `Quit` was handled before the debounce expired —
the wrong restart was queued and simply never flushed. Absence has to be read against a
later event that proves the flush ran (follow it with a change that *does* fire, and count
against **that**).
— *orchestrator fixtures — two convertible, the rest not*, *full-text search over chat
content — stage 1*, *the external server's API key, entered in settings*.

**When a test and the code disagree, work out which is wrong.** Several times the
*test* was fixed: an assertion that HTML-block lines fit the panel width invented a
promise the writer never made. Equally, when the *plan* and the code disagree, fix the
code — a screen hardcoding one sort order while the plan said "your existing sort" was
invisible only because the default toggle matched.
— *raw HTML blocks render their text*, *collapsible tool calls*, *chat content search —
stage 2*.

**A guard that lives next to the call site is a habit; a guard inside the type is an
invariant.** The address policy shipped first as a check function each caller had to
remember, with the risky path (`reqwest::Client::get`) still in reach — and the wire test
promptly connected to `127.0.0.1` through a fully "guarded" client, because `hyper` parses
an IP-literal host itself and never consults the DNS resolver the guard lived in. Wrapping
the client so the unchecked path is unreachable is what fixed it. When a security check has
an "and also call this" step, assume the step will be skipped, including by you.
— *an address policy for model-chosen URLs*.

**A gate that passes is indistinguishable from a gate that does nothing.**
Mutation-test gates in *both* directions: re-break a link and it must go red; a file of
only code-span links must stay green; add one real broken link and it must go red
again. Same for "code equals asset" gates (a glyph table against its SVG, a manifest
against vendored files).
— *broken documentation links*, *branding — logo and wordmark*, *live-smoke diagnostic
log in English*.

**Check that a gate can see its subject at all — untracked files are invisible to
most of them.** `link_check.py` and `cyrillic_scan.py` walk **git-tracked** files.
While a new directory is untracked they report *clean* without ever reading it: the
documentation refactor got three consecutive green `link_check` runs over a
`docs/journal/` holding **106 broken links**, and the gate only spoke up after
`git add`. When you add a tree, stage it before you believe a gate about it, and
prefer a filesystem walk to a git listing when writing the fix.
— *the documentation refactor — CLAUDE.md became a router*.

**A provider's *optional* output cannot be an assertion — assert the deterministic
half.** A smoke required Anthropic's `display:"summarized"` to yield non-empty
"thoughts"; measured, the turn returns `thoughts=0, signature=380, text=50` — thinking
really ran (a signature that long only exists for a real thinking block) and the
provider simply summarized a short one to nothing. Assert the signature, which is empty
the moment `thinking` leaves the request, and *log* the summary. Weakening an assertion
is only safe if the remaining one can still fail: verify that with a live mutation.
— *engine failures stop being silent*.

**A smoke's target can trigger the model's own refusal, and then it measures nothing.**
An address-policy smoke aimed at `169.254.169.254` had the model decline on its own —
*"I am not permitted to access internal network addresses"* — without ever calling the
tool, so the guard under test never ran. What caught it was asserting that the tool **was**
called; without that the run reads as a pass. Pick a target the model has no opinion about,
and keep the "it was actually exercised" assertion. A plain loopback service looked like
one and was not: `127.0.0.1` in the URL still let gpt-oss and Qwen predict the refusal
now and then — a flake on two models of three. A name that resolves to the service (pinned
in the test, never in the machine's resolver) carries no opinion at all: 15 of 15 calls on
three models. Same family as the fixture traps below.
— *an address policy for model-chosen URLs*; *the first Qwen dispatch since August*.

**When a live smoke fails, suspect the fixture before the feature.** One took **four**
attempts, each failing its own precondition: the model could answer from memory; the
target was the only named entry, so the summary kept exactly what had to be lost;
sixty entries were compressible by structure, so the fixture went to 200 against a
120-word limit — arithmetic rather than a hope about the model's judgement; and finally
**the control question was itself the confound**, making the target the most salient
thing in the range. Note the mirror image: in a sibling smoke the control *helps*,
because that test wants the fact kept. The same device is an aid or a confound
depending on which way the assertion runs.
— *history compression — stage 3 (the read-back tools)*, *… — stage 1*.

**A smoke's request is part of what it measures — the tools in it included.** The
withheld-chart smoke gave `python_exec` no parameters and its earlier call `{}`; on the
gate's Q4 file Qwen 3.8 went back to the tool by writing `python_exec({})` again and
again, once about 380 times until the cap, and the smoke read the cut as a failed
decline. With the app's schema the loop was gone (8 of 15 → 0 of 15). The fix has its
own trap: real code can answer the question — with the data and the default legend
inline, 5 of 20 reasoned "it does not overlap" out of the code. Give the model what the
app gives it, and check that the question still needs what the smoke withholds.
— *the chart smoke sends the tool the app sends*.

**Assert the symptom or the property, not the mechanism.** A highlighting test asserts
the block carries RGB colours and no reverse-video line style — the path taken, not the
table lookup. A degraded-message test asserts every locale names two stable tool ids,
not the prose. A rendering gate is behavioural: no diff update may target the second
half of a wide glyph.
— *Zig code blocks are highlighted*, *`youtube_watch` — a degraded answer has to close
the door*, *emoji popup — a "hanging" selection ghost after closing*.

**Some bugs are only visible on the second pass.** Hidden chats were re-parsed on every
startup because "forget" dropped the bookkeeping too — 43 of 171 chats, 27 ms per
launch. A single-pass test cannot see it.
— *full-text search over chat content — stage 1*.

**A default-on background engine call eats scripted test engines out of turn.** The
automatic chat title — one extra request after the first exchange — broke 8 orchestrator
tests at once: a finite `sequence` script had an entry consumed by the title task, and
`CapturingBackend::last` held the *title* request where the assertion expected the
turn's. The failures are loud but read as unrelated. Fixture-driven tests opt out via
`no_auto_cfg()` (one line, at the fixture), while the trigger's own tests run the true
default; any future automatic background call (auto-summary, auto-anything) re-creates
the same interference and should budget for the same opt-out at design time.
— *automatic chat titling on the first exchange*.

**A blocking `join()` on a stub thread deadlocks a `#[tokio::test]` whose work is a
spawned task.** A test paired an OS-thread TCP stub with the readiness probe the code
spawns, then called `JoinHandle::join()` — that blocks the current-thread runtime, so the
probe never gets polled, never connects, and the stub waits on an `accept` that will not
come; the run sat past five minutes instead of failing. `tokio::task::spawn_blocking(move
|| h.join())` awaits it instead and yields, so both sides progress. The neighbouring test
that looked identical was fine because it `await`s the request itself rather than letting
the code spawn it — which is exactly the difference to check before copying such a
fixture. Related: **read a stub's request to the end of the headers, not into a fixed
buffer**, whenever the value under assertion can be any length — a 2 KiB read truncated a
`PATH`-sourced key and the comparison failed on the tail, which reads as a resolution bug.
— *the external server's API key, entered in settings*.

**A `contains()` assertion over a rendered buffer cannot see a layout defect —
render the screen once and look at it.** Fifteen passing tests said the changes
screen drew its file list, its diff, its hunk headers and its confirmation; what
it actually drew ran the two panes together (`+12 −4@@ -940,7 +940,9 @@`) and left
the counts column ragged, because each row sized it to its own text. Every
assertion was true and the screen was unusable. A single `println!` of the
rendered buffer, read by eye, found both in a minute — and both then got tests
that pin the **symptom** (no `−4@@` in the output; two rows' counts ending at the
same column) rather than the layout arithmetic. Budget one look at the real
render before calling a screen done; text assertions verify presence, not
composition.
— *the code workspace — stage 4*.

**A process-wide gate in production code makes sibling async tests fail each
other.** The code workspace runs one project command at a time through a
`static Semaphore` — correct for the application, and it means two
`#[tokio::test]`s that spawn commands refuse each other with the "busy" message,
with the loser decided by the scheduler. It reads as a flaky feature and is a
flaky *test harness*. Make such tests queue behind a `SERIAL` mutex of their own,
and assert the gate's behaviour in a test written for it rather than meeting it
by accident. The rule generalizes to any process-wide singleton the tests touch:
if production says "one at a time", the tests have to say it too.
— *the code workspace — stage 3*.

**An assertion that reads a rendered screen at scroll 0 is an "everything fits"
assumption, and it fails as "the thing is missing".** Two rows added to the help
overlay pushed `/tts` below the fold, and the test said `missing the /tts
command` — which points at the command, not at the page. Reading at both scroll
extremes was still not enough: the tab had grown past *two* screens, so five rows
were invisible in both frames. Either render tall enough that the frames overlap,
or assert against the model behind the screen. The failure mode is worth
recognizing on sight: a render test that names a long-standing item as missing is
usually reporting a layout change.
— *the code workspace — stage 3*.

**A state applied by the next frame is tested with the events that arrive before that
frame.** The feed's landing — "stand on this message" — is asked for by an activation
and becomes a scroll row inside `render`. The orchestrator sends a note right behind
two of those activations, both events are applied before a frame is drawn, and a note
scrolls a feed that follows its tail to its end, which dropped the pending request.
Every screen test applied one event and drew, so the first build passed its tests and
did nothing in the app; the same sequence had already shipped to `main` for a search hit
in a parked branch. The pty run found it in its first check. Where the orchestrator
sends two events for one action, the screen's test applies both before it draws — and a
request that waits for a frame says, at the place that takes it, what it does to the
state the events in between read.
— *where the feed stands after an activation — a variant switch, a reference, the way
back*.

**A funnel that is the only way to do a second thing gives it every side effect of the
first.** `activate` opens a chat: the last row, the search closed, the lists closed,
the input box loaded from the draft. It was also the only way to *rebuild* the open
chat's feed, so six deliveries — a background run's result, a follow-up, rows from the
messenger — called it, and each sent a reader to the bottom and reset the cursor in
the box they were typing in. Nobody wrote that behaviour; the funnel had no other
door. When a funnel's callers start saying "the same, because the feed must be
rebuilt", the rebuild wants a name of its own before it has six callers.
— *what arrives in the open chat by itself touches nothing of the person's*.

**An estimate that is applied to its own result is a walk, and one step does not show
it.** Keeping the view through a rewrap was first "the same share of the way through
the block": a row off at most, and every test — one resize, a message still on the
screen — passed. A window dragged by its edge is a resize at every width it passes, each
starting from the row the last one left, so a row off a step is tens of rows over a
drag. The fix was to stop estimating: name the row by something the operation does not
change (what its line says) and find it again. When a function's output is its own next
input, test it composed with itself many times, and prefer an invariant to a formula.
The same run gave a second, smaller one: the first form of that test **passed with the
fix switched off**, because its fixture (one-line messages) made the estimate exact —
a control run is what said the test proved nothing.
— *a rewrap keeps the line on the view's first row, and a search hit lands on its match*.

**Instrument traps to know by name.** ratatui's `Buffer` `Debug` prints row content
**without escaping quotes**, so an assertion containing `"` against
`format!("{:?}", buffer)` can never match — a render test written that way passed while
the popup showed raw JSON; join the rows by hand. Extract panel text *between* the
borders, or a border glyph lands between joined rows and breaks a match on wrapped
text. `wait_for` **drains** events, so an earlier one must be pulled before waiting on a
later one or the test hangs.
— *confirmation before dangerous tool calls*, *a settings hint always fits its panel*,
*plugins — stage 3a: MCP host core*.

**A hand-rolled HTTP stub must say `Connection: close`, or the client pools a socket the
stub has already dropped.** A one-connection-at-a-time stub that answers and closes is
telling the truth only if the response says so: without the header `reqwest` reuses the
connection for the next redirect hop, and the request fails in transport instead of
following. It is **Windows-only in practice** — closing a socket with unread bytes sends
RST there rather than FIN, and a reset is a hard error where a FIN is just a stale pooled
connection the client silently reopens. Two redirect tests were green locally and on
Linux and red on the Windows runner; neither machine reproduces the other, so the CI run
is the instrument. **Recorded twice, and the second time not Windows-only**: the
`scripted_server` stub behind the reasoning-refusal tests had lacked the header since it
was written, and stayed green while each test sent its requests back to back; a new test
put a catalogue `GET` in front of the turn, and the next CI run reset the pooled socket on
both runners (`10054` on Windows, `104` on Linux), failing the new tests *and* two old ones
that had never changed. A stub that answers once per connection says so in every
response — check the other stubs in the file when you add one.
— *images in a message — attach by URL*, *a tool's images reach the model through a
gateway*.

**A slow test is usually paying a real cost, not misbehaving.** A "probe a dead port"
test ran **63 s**: a connect to a closed local port costs ~2.0 s on Windows (SYN retry)
and the probe retries 30 times. Virtual time was already working — the *connect* was
the cost. Making the stub actually listen took it to 2 s.
— *readiness probe for the embedding server*.

**A committed render that shows a calendar date shows it in local time — keep fixture
timestamps mid-day UTC.** The screens format dates through the local offset, so a
narrative segment stamped 21:55 UTC rendered `[2026-07-31]` on the regenerating machine
(UTC+3) and would render `[2026-07-30]` on CI (UTC) — a gate that compares committed
renders goes red on one side or the other. Mid-day UTC times are stable across every
timezone the dumps travel between. Corollary: a screen that lists items newest-first
*by insertion* needs its fixture vec appended in chronological order, or the visible
dates scramble.
— *demo screenshots — a uniform gallery and a richer hero*.

**The duplication gate matches *normalized* tokens against a *density* bar — bulk
fixture data belongs in one flat literal.** A PR failed at **24.7%** new-code
duplication (bar ≤ 3%) with every literal different: repeated constructor blocks and
same-shape one-line tuple rows are sliding self-duplicates once literals are
normalized away — `jscpd`, which compares exact tokens, reports 0% on the same files,
which is how you tell the two models apart. And because the bar is a density, shapes
that big PRs got away with fail a small PR. Hoist table-shaped fixture data into one
raw-string literal parsed by a few unique lines: one string is one token, and there is
nothing left to match. **Recorded four times**. The second time it was right about the
*code*: a clipboard-paste PR failed at 8.2% because the paste handler was the attach
handler copied with a different pixel source — the fix was a shared seam that made the
source the only difference, and the same seam then absorbed a third source (a URL) for
almost nothing. The third was a **production const table**: regrouping the help tables
into nested slices rewrote every long-lived tuple row, and 50 same-shape rows in changed
lines scored 16.1%. Keeping the rows byte-identical to `main` and inserting an
identifier-sentinel row between the groups still failed at 3.3% — the tables' line
ranges stay flagged whatever token the inserted line carries, and each inserted line is
a *new* line inside a flagged range. Structure a stable table **from outside it**: the
breaks moved to a separate labels const the renderer consults, the tables carry zero
new lines, and a gate pins each named label to exactly one row (the desync the
indirection trades for).
The fourth was three small copies at once: a scoped twin of a search query, a sibling
reader's parameter schema, and a live smoke's bootstrap prologue — each "the same
tokens with one difference" — summed to 4.7% on a PR that added them all. The fix was
the paste-PR seam three times over: one SQL body with an optional `IN`, one
paged-reader schema helper next to `search_parameters`, one narrow-profile smoke
helper. When a new thing is a sibling of an existing thing, budget for the seam at
design time — the pair's *contract* was shared from the start, its boilerplate was not.
The **sixth** is the same mechanism as the third, in a place easier to walk into: a file
whose *existing* code is triplicated (three sections with identical `cloud()`/`cloud_mut()`
accessors) has no safe place to add a method — a six-line addition to each landed **inside
the already-flagged ranges** and 18 lines counted as duplicated, at 3.8% against a 3% bar,
though nothing was copied from anything. Before adding a sibling method to a family of
same-shaped types, check whether that family is *already* flagged; if it is, the addition
belongs outside it — here one trait holding the decision once, with each type contributing
two one-liners. Adjacent small impls are safe when what differs between them is
**identifiers** (type, enum, constant), which the detector does not normalize — the earlier
cases were invisible precisely because only *literals* differed.
The fifth came from **test fixtures written in the same PR**, and scored the worst yet
at **19.8%**: six tests of one back-stack, each spelling out the five locals `dispatch`
and `apply_event` take plus the same three-step "arrive here" prologue. Nothing was
copied from older code — the copies were of each other, written minutes apart, which is
exactly the shape that reads as thorough while being sliding self-duplication. A test
harness (one struct owning the loop's state, one method per step) collapsed each
prologue to two lines with no test losing a word of what it asserts. **The rule
generalizes past production code: if the third test starts the same way as the first
two, that opening is a fixture, not a test.**
The **seventh** was that rule ignored in the PR whose author had just re-read it: two
e2e prologues in one new test file — a `MockBackend::sequence` of same-shape
`vec![Text, Finished]` blocks plus spawn-and-activate, written minutes apart — scored
6.0% against the 3% bar, and also matched the *impersonation* suite's prologue across
files. Collapsed the same way: a one-line `script()` and one spawn fixture. The gate
fired **after** the PR was opened, so check the Sonar analysis before calling a PR
done, not after the reviewer does.
The **eighth** hit both known mechanisms in one small PR (4.6%) and adds the tool for
seeing them before the push. Half was the fifth again — three launcher tests written
minutes apart sharing a write-parts/launch/assert opening, collapsed into one fixture.
The other half was the sixth **from the other side**: what lands in an already-flagged
range need not be new code at all. Two identical `active_model_name` copies sit inside a
range `cloud()`/`cloud_mut()` already have flagged, so *rewriting* their five-line arm
wrote six new lines into it — and extracting a shared helper made it worse, both call
sites becoming the same six lines. What passed was the smallest edit: one changed line
inside each copy, the rest byte-identical to `main` (an import is what kept the arm on
one line). **When the flagged pair is old code and not your PR's subject, minimize the
lines you touch instead of fixing it.** The tool: a ~40-line throwaway script that
normalizes literals away, hashes every 10-line window across `sonar.sources` and reports
the windows containing changed lines — it read **1.2%** where Sonar then read **2.1%** on
the same tree, so it finds the right blocks and under-reports the density. Iterate on it
offline, but leave margin against the 3% bar rather than stopping at the first number
under it.
— *demo screenshots — a uniform gallery and a richer hero*, *pasting an image from the
clipboard*, *images in a message — attach by URL*, *the help dialog sizes itself, and
its tables align*, *cross-chat search for the assistant*, *`Esc` retraces a followed
`chat://` reference*, *the external server's API key, entered in settings*, *automatic
chat titling on the first exchange*, *a model split across several GGUF files*.

**A documented call-order contract is tested at its real call site, or it is not
tested.** `set_child_view` said "applied *before* `activate_chat` builds the feed", the
field's doc repeated it — and every screen test obeyed, calling the pair in the
documented order by hand. The one real call site, the `ChatActivated` dispatch arm, had
it backwards from the day it was written: every feed built with the previous chat's
child view (a transcript opening without its persona, the chat opened next inheriting
it), and 2554 green tests unable to see it, because the layer that owns the ordering
had no test driving it. A doc comment saying "call me before X" is one decision split
across two calls: either fold it into one call, or pin the order with a test through
the real seam — here `apply_event` with the real event, asserted on the rendered frame.
— *sub-agent chats — the child view arrives before the feed is built*.

---

**A parser's green tests say nothing about whether the caller ever reaches it.** The
in-stream error envelope llama.cpp sends (`{"error":{...}}` inside an open `200`
stream) had a parser, a transience rule and unit tests for both — and the client
asked the parser only when the ordinary chunk parse *failed*, which it never did:
every field of the chunk type has a `#[serde(default)]`, so the envelope deserialized
as an empty chunk and was skipped in silence. A colliding sub-agent pair therefore
landed as two *completed* runs with a reply cut mid-word, and the defect the parser
existed to fix was live for as long as the parser was. Only a live control arm that
expected a *failure* caught it. Test the caller's order of asking with the real wire
shape after a real delta (an `sse_server` test), not the parser on its own — and keep
one arm in every live smoke that must see the failure path fire.
— *admission by budget*.

**Test a design's claim on the input it is about, not on the easiest one.** The
speech design said "a short message goes as a single request", and every chunker
test chunked a single paragraph — while the speech extractor puts each block on a
line of its own and the chunker cut per line. A structured reply went as 38
requests, one per heading and list item, and fell silent after its short blocks
for three months before anyone measured it. The same shape of mistake sat beside
it: a prefetch bounded by a **count** of items, which hides nothing when the items
differ in size — a two-second heading cannot hide a paragraph's twenty seconds of
synthesis. Bound look-ahead by what it is there to hide.
— *speech without pauses between a reply's blocks*.

**A runtime's drop does not wait for work still queued on its blocking pool.** A test
dropped a job directory inside `block_on`, dropped the runtime, and then asserted the
directory was gone — on the belief that `Runtime::drop` waits for `spawn_blocking` work. It
waits for what is *running*: a task still in the queue when shutdown begins is dropped
unrun (tokio 1.52, `runtime/blocking/pool.rs` drains the queue through
`shutdown_or_run_if_mandatory`, and `spawn_blocking` is not mandatory). The test passed on
every local run and failed in CI once on Windows and once on Ubuntu, which is the shape of
a race and not of a platform. Wait for the effect while the runtime is alive, with a
deadline; and in production, anything a `Drop` hands to the pool at exit needs a fallback
that does not depend on it running — here, the sweep of stale job directories.
— *a test that believed a runtime's drop waits for its blocking pool*.

**A mutation script that rewrites a source file and restores it in `finally`
does not restore it when the run is stopped.** Stopped at its sixth mutant for
being slow, such a run left `paint_canvas` where `finish_frame` had been — a line
that compiles, reads plausibly, and is precisely the defect the tests exist to
catch, sitting in the working tree with nothing to say it was not written on
purpose. Two habits. Fingerprint the tree before (`git diff | sha1sum`) and
compare after, whatever the script reports. And switch mutants at **run time**
where they can be: every one written in at once, each behind a
`crate::mutant(N)` that reads an environment variable, so the crate is built
once — 25 seconds a mutant instead of 150 — and there is one restore, from a
copy, at the end. A mutant that cannot be an expression under a switch is rarer
than it looks: a deleted statement is `if !mutant(N) { … }`, a flipped guard is
`guard && !mutant(N)`.
**The restore is from the text, never by the reverse replacement.** A runner that
undid each mutant by swapping `new` back to `old` met a mutant that *deleted* a line:
`new` was the empty string, which occurs everywhere, so the undo refused — inside a
`finally`, which ended the run with the file mutated. Read the file before touching
it and write that back; and check every anchor of the whole plan before the first
mutant, so that one the formatter has since re-wrapped costs nothing.
— *colour modes — the monochrome mode*.

**A port a test lets go of is the next bind's to take.** On macOS ephemeral ports are
picked at random, so in a test binary full of stub servers the number a test just dropped
can be handed to another test before the first one binds it again — a control "the freed
port is free" failed that way once in forty CI runs, and never on Windows, which hands
ports out in sequence. A control on a freed port retries with a fresh one (bounded, and
only the freed half); a "dead URL" made by dropping a listener has the same window.
— *the port tests' control survives a stranger on the freed port*.

**An orchestrator test's embedder is not the `MockEmbedder` the function tests use —
it is the mock under the app's embedding guard, which calibrates the similarity
scale against it.** A floor read through `similarity_scale()` then moves: a note at
cosine 0.60 to its query, picked by the function in isolation, fell under the floor
the running app applied, and the block a test expected never came. Through the app,
make a fixture as near its query as the mock allows — `a`, `q` and `1` share one of
its 16 buckets, so "aaaa qq1" is at cosine 1 to "aaaa" — and as far as it allows for
the control; test the threshold itself at the function, over `Storage` and the bare
mock.
— *the companion's notes in the prompt*.

**A test that reads the log must keep two subscribers alive.** `tracing` decides once,
for every thread, whether a call site is wanted, and while a single scoped subscriber
exists it asks only the default of the thread that reaches the line first. A test
that captured the orchestrator's log with `set_default` passed alone and came back
**empty** beside its module's other tests: their threads, with no subscriber, reached
`notification sent` first and switched it off for everyone. A second `Dispatch` kept
alive for the test (a `NoSubscriber`) makes `tracing` ask every subscriber. The same
mechanism is why a field of a `tracing` call shows as uncovered: it is evaluated only
when something listens.
— *Windows Terminal shows OSC 777 only from Preview 1.26 — a correction*.

**Kill a resumable run more than once — one kill a run hides what compounds.** The story
engine's offline test killed a chapter at each of its calls in turn, once a run, and every
resume reached the same checkpoint. The live run was killed four times at random, and two
kills in a row cut the two branches of one scene in flight. A cut branch could not be
taken back, so it counted as failed, and each attempt left with no branch counted against
the scene. Two of its three attempts went that way, one short of asking the human about a
failure no model made. A lost step is replaced now and counts against nothing; a retry
budget counts only the failures of what it retries. When a run can resume, test kills in a
row too: the second one lands on what the first one left.
— *Fabula — PR 6, the Author's loop*.

**Put a random name into an expected value last.** A test expected
`line.replace("dr", "drafts/")`, and the line held a temporary folder's path. One run in
several hundred the folder was called `.tmpFdrlNf`, the replacement went into its name,
and a pull request that touched no Rust went red on Windows. Write the expected line out
with a placeholder and substitute the path into both sides. The same goes for a check that
a short word is absent from text with such a path in it. To make a failure of this kind
happen every time, put the fragment into `TMPDIR` - a short path, since some tests bind a
Unix socket in their folder.
— *a completion test that failed on the name of its temporary folder*.

## 3. Measure; do not assume

**Before a check that fires on change, watch how the thing really changes.** The MCP
catalog pin was one hash over every tool's text, and ten releases of one reference
server showed it firing five times in four months — once for nothing but the JSON
Schema dialect identifier an SDK upgrade rewrote in all 14 tools, once for two tools
that were only added. A check that cries wolf on every release teaches the person to
press Enter, which is the failure it exists to prevent. Take the real history of the
data first (old releases, old files), count what each kind of change would trigger,
and leave out what carries nothing the check protects.
— *MCP: a changed catalog holds only what changed*.

**"We index only the text" is a claim about a field; read what the field holds for
every kind of row.** Chat search was built to index `message.text` only, so that
tool JSON and thoughts would stay out — and thoughts did. But a tool's result is a
message of its own whose `text` *is* the result, so every note the assistant read
was indexed under the chat that read it, and a note read in every chat made every
chat a match. The same row has no block in the feed (the result is drawn in its
round's card), so `Enter` on such a hit landed at the chat's tail. **Before saying
what a field-based rule leaves out, list the roles that fill the field; anything
that targets a message by id in the feed has to map a `tool` message to its
round.** — *ui-screens — the person's search leaves tool results out*.

**A design's claim about when data arrives is a hypothesis until it is read in the
code.** The one-block fold names a block by the stored messages' ids, and its design
said the reply being written has none "until the turn ends and the chat is drawn from
stored messages". Nothing redraws it: the feed keeps the streamed bubble, without ids,
until the chat is opened again. Every test built its feed from stored messages and
passed. The owner's first real use was the reply he had just read, and it would not
fold. **When a feature keys on something, find every path that produces it (loaded,
streamed, resumed, rebuilt) and test the one the user meets first.** That is usually
the newest, live one, not the fixture.
— *ui-feed — a reply written in this session folds too*.

**One pixel column at two scales is a sample, not a measurement.** Asked whether the
site's SVG stills had the same breaks in their bars as the PNGs, the first check
read one pixel column down one bar at 100 % and 125 %, found it one colour, and
called the SVG clean. Every column of every bar, at 150 % too and in the gallery's
half-size pictures, found 17 bars of 18 broken — by up to 198 of 255, plainly
visible. Where a seam falls depends on where a row's edge lands between pixels,
which changes with the scale, the picture's size on the page and its offset;
one column at one size hits it or not by luck. **A "no defect" needs the whole
region, at every size the thing is shown at** — and the check that says it should
first be shown to find the defect somewhere: a seam detector that has never
reported a seam is not yet one.
— *release — block elements drawn as parts of their cells*.

**An emulated display scale is not a display scale.** To look at a page at 125%
the headless browser was given Playwright's `device_scale_factor` — the developer
tools' emulation. `devicePixelRatio` reads 1.25 under it, and the screenshots come
out at that density, so it passes for the real thing; but a canvas that asks for
its size in device pixels (`ResizeObserver`'s `devicePixelContentBoxSize`, which
is what xterm.js's WebGL renderer asks) is answered in CSS pixels. The renderer
drew a 1287-pixel frame into a 1030-pixel buffer, and the first pictures showed a
terminal magnified and cut off — a defect of the measurement that looked exactly
like one of the page. A browser *started* at the scale
(`--force-device-scale-factor=1.25`, with the context's viewport emulation off)
answers both questions truthfully. **When the thing under test reads device
pixels — a canvas, WebGL, a pixel-snapped layout — give the browser the scale, not
the page**; and when a picture shows something a user would have reported, check
the instrument before the code.
— *website — the web demo's rehearsal, and its page at `/try/`*.

**Write the user's document from the code, and treat a sentence that cannot be
written as a finding.** The privacy policy's paragraph on two attribution headers was
drafted as "every request carries them", which is what the switch's own description
said; writing it from the code, the model list's request turned out to be made by
another client and to carry neither. No test had asked. A document that promises
something to a reader is a specification with an audience — the place to find that a
claim is true of one call site and not of the next.
— *OpenRouter as a provider of its own — stage 1*.

**A measured fact about someone else's release has a date on it — and a check
that cannot parse must not pass.** The download research measured, on
2026-09-09, that llama.cpp ships no CUDA build for Linux; upstream began
shipping one on 2026-09-14, under a runtime-archive name the pairing rule — also
measured, also true that day — did not match, so `llama setup` refused CUDA on
Linux while the document said there was none to refuse. The same week the server
began logging a line ahead of its `--version`, and the build-number check, written
as "if both numbers parse and differ, fail", found one number, **skipped itself,
and told nobody** — only the `#[ignore]` install smoke noticed, because it
asserts the number rather than its absence. Two habits: a rule derived from a
listing goes into the code as a *derivation* anchored on both ends, never as a
formatted name; and the arm where a guard cannot read its input says so out
loud. Re-run the live smoke of anything that reads an upstream surface before
building on top of it.
— *the Linux CUDA fix, 2026-09-21*.

**A catalogue endpoint pages, and the page is smaller than the catalogue.**
Gemini's `GET /v1beta/models` answers **50** of its 58 models without
`pageSize`, and Anthropic's `/v1/models` defaults to `limit=20`; both cap at
1000. A list feature that never asks for a page size does not fail — it quietly
shows fewer models than exist, which is indistinguishable from the provider not
having them. Ask for the maximum, and count the answer against what the provider
publishes elsewhere.
— *the model picker, stage 4b*.

**A merged pull request upstream is not a feature the user has — read the release
notes, and the default.** *Notify me* was documented as "Windows Terminal shows OSC
777 since mid-2026", read off a closed issue whose fix merged in June. It shipped in
October, in a **preview**, **off** unless a profile setting turns it on; the stable
release and the owner's 1.24 ignore it, and the owner's first look found nothing on
screen. For any claim "terminal/server/provider X supports Y", name the first
release that ships it, whether that release is stable, and the setting it needs —
the user's version is what the claim is about. **Recorded twice**: rxvt-unicode
was on the same list because the escape is called its — 777 is the number its perl
extensions answer to — and as shipped it has no extension for `notify` and shows
nothing (9.31, measured). A protocol's name says who numbered it, not who
implements it.
— *notifications for someone not looking, the owner's look; the Linux look*.

**Measure a feature in the state it exists for, not in the one easiest to set up.**
*Notify me* told tmux users to set `allow-passthrough on`, the value guides name for
passthrough, and it works — while the app's pane is on screen. A notification exists
for someone not looking, and inside tmux that is someone in another window, where
`on` drops the escape and only `all` passes it (tmux 3.8, measured: zero
notifications against one). Before a setting goes into a user's document, run the
feature with the person where the feature says they are.
— *notifications for someone not looking, the Linux look*.

**"The field is ignored" and "the field selects" can be the same field on two
servers of the same kind.** A single-model `llama-server` ignores a request's
`model` entirely — measured: `no-such-model-xyz` answered `200` from the loaded
model — while the same build in router mode, LM Studio and every gateway route
on exactly that string. So a value written there must be the endpoint's own id,
verbatim, rather than anything prettified for display: the prettified form is
harmless on the server that ignores it and wrong on the one that reads it.
— *the model picker, stage 4b*.

**A provider's "unsupported parameters are ignored" is not a promise that a
request cannot be refused.** OpenRouter documents exactly that rule, and this
project reasoned from it to a "change nothing" on `reasoning_effort: "none"`: the
worst case looked like paying for reasoning nobody asked for. One `curl` of the
body the silent turns actually send answered `400 "Reasoning is mandatory for
this endpoint and cannot be disabled"` — so a *recognised* parameter asking for
something the endpoint cannot do is refused, not shrugged off, and the title, the
compaction roll and impersonation were failing while ordinary chat worked. Read
such a rule as being about parameters the endpoint has no use for. And when a
documented rule is what stands between you and a wire change, spend the one
minute it costs to send the real body — the same minute would have turned this
from a shipped wrong conclusion into a finding.
— *`external` against a gateway*.

**A provider's recommended field is a statement about its newest models — send it
to the oldest one you serve.** Gemini's API reference marks the older schema fields
deprecated and recommends `generationConfig.responseFormat`, and the design took
that field. One request per listed model, before any code: `gemini-2.5-flash`, still
listed and served, answered `200` and the word "hello" 4 times of 4, the field
ignored in silence, while the older `responseJsonSchema` held on 2.5, 3.5, 3.8 and
Gemma 4. An ignored field fails as prose that reads like the model's choice; a
refused one fails as a `400`. When two fields disagree, take the one that fails
loudly, and keep the probe that told them apart.
— *Fabula PR 5, the schema on the cloud wires*.

**A probe of one prompt at one setting measures that prompt — measure the role before
acting on it.** PR 5 asked `gemini-3.8-flash` to "think it through" at the lowest level,
three calls an arm: 69–98 thought tokens under a schema, 737–838 without. It read as
"a World Master on Gemini 3.x rules on a tenth of its thought", and the fallback was the
obvious fix. Measured in the role, over 8 scenes an arm: at the low level the World Master
thought a median of 0 tokens under the schema and 0 without it, and at the high level
1,811 and 1,496. The setting decided, not the schema, and the fix would have bought
nothing. Before a single prompt's finding changes a design, run the role it is about, at
the settings it runs with.
— *Fabula — PR 6, the Author's loop*.

**Assume the measurement will overturn the plan, because it repeatedly has.** Defender
was blamed for CI slowness and the runner reported `RealTimeProtectionEnabled = False`;
vendoring grammars was predicted to *shrink* the binary and added 181 KiB (LTO already
dropped the unused dumps); an HTML fix estimated at 77% of a gap closed 26%; a media
resolution setting documented as a 3x saving is a **no-op** on newer models. The number,
not the reasoning, decided each design.
— *cutting the Windows CI job from 19 minutes*, *vendored syntax grammars for 19
languages*, *raw HTML blocks render their text*, *`youtube_watch` — a degraded answer
has to close the door*.

**Per-test times need neither nightly nor nextest.** libtest's
`--format json --report-time` sits behind `-Z unstable-options`, and the test binary
checks `RUSTC_BOOTSTRAP` when it runs: build as usual, then run the binary with
`RUSTC_BOOTSTRAP=1`. The suite runs in the same single process CI uses; nextest's process
per test is what Windows charges most for. Stamp each line as it arrives
(`perl -MTime::HiRes=time -ne 'printf "%.3f %s", time, $_'`), and the timeline shows who
ran beside whom. libtest's own sum-over-wall "parallelism" counts waiting as running, so
it read 4.0x on a suite that was faster at one thread.
— *why the Windows tests were slow*.

**Use the project's own client as the instrument, not curl and awk.** A curl+awk cosine
measurement returned corrupted values (0.97 on everything, 1.000 on antonyms); the real
numbers came from `OpenAiClient`. A CHANGELOG-extraction "bug" was an artifact of a
quoted heredoc collapsing `\\[` to `\[`, turning an awk regex into a character class —
`od -c` on the real file showed the workflow was always correct.
— *narrative as notes — Tier 2, step C*, *the mindfork.io site URL in project
metadata*, *impersonation sends the compacted conversation*.

**An instrumentation bug looks exactly like evidence.** Two diagnostics "proved" usage
events were missing; in fact the test helper drains events up to `Finished` and had
already consumed them — twice. Only isolating the question to the client answered it.
Same family: two provider probes were wrong fixtures (a trailing assistant turn is a
*prefill*, not a rejection; a 64-token cap starves reasoning models because thinking
counts against it), and the control arm is what made both diagnosable.
— *history compression — stage 2*, *impersonation sends the compacted conversation*.

**Calibrate thresholds from live data; never by analogy.** A similarity gate set to
0.85 by analogy silently missed genuine paraphrases (0.77 on a real pair); measuring
gave paraphrases 0.73–0.83 against unrelated 0.51–0.69, hence 0.72. The second-order
finding matters more: such constants are positions inside *one model's* distribution —
on another embedding model an unrelated pair scores 0.751 and an antonym 0.887, flipping
every gate from "silently never fires" to "fires on everything".
— *narrative as notes — Tier 2, step C*, *self-model consolidation — stage A2*,
*embedding-model change — stage 3 (per-model similarity thresholds)*.

**A rule taken from one example describes that example.** `fetch_url` named an attachment
by its `<h1>` first because docs.vlang.io repeats one `<title>` on every page; the next
report was the mirror image — sector.biz.ua repeats one banner `<h1>` — and swapping the
order would have broken the first site to fix the second. What a site repeats is visible
only across two of its pages: over 43 sites, the `<h1>`-first rule named every page of six
after the site, and the rule that replaced it was chosen by counting collisions, not by
the report.
— *a fetched page's attachment is named after the page*.

**Exercise decision logic against fabricated data before spending anything.** A
sweeper's logic run against a fake listing caught a real bug: the fractional-second
truncation in the timestamp parser also ate the timezone offset's digits, so **every**
endpoint would have read as "age unknown" — a main path, not a corner.
— *the remote live e2e gate on HF Inference Endpoints*.

**Beware APIs that silently coerce instead of rejecting.** An endpoint-type field
accepted three values and quietly coerced an unknown one, producing a network-isolated
endpoint no CI runner could reach — with a healthy-looking 200. The client now refuses
to continue when the echoed value differs from the requested one.
— *the remote live e2e gate on HF Inference Endpoints*.

**Read the existing code before designing; it repeatedly shrinks or reshapes the
task.** Reading first turned a "one-line gate" into the discovery that the agentic loop
only *emits* events and needed a reverse channel; turned an editor into a change needing
no new command, event or storage; and turned a planned embedding index into reusing the
full-text index that already covered every message. It also *found* defects up front — a
startup path that would have discarded the installer's language choice, and a staleness
comparison that would have left a server running with an old secret. It equally invalidates
premises the project *itself* wrote down: a deferred note said attaching an image by URL
would inherit "the SSRF care `fetch_url` already had to take", and `fetch_url` validates the
scheme and nothing else — the guard to be reused did not exist, so the question had to be
answered rather than inherited. Treat a recorded rationale as a claim with a date on it.
**Recorded three times**: an accepted design doc likewise stated that deleting a profile
was "already confirmed today" — it is not, `Ctrl+D` deletes the selected row outright —
which turned a parenthetical into that track's one deliberate parity break, needing a
justification of its own. The claim was a day old and written by the same author. The
third time the item under attack was a *roadmap entry*: OSC 52 was filed with JupyterLab
as its motivating case, and JupyterLab embeds xterm.js **without** the clipboard addon, so
it drops the escape — the feature was still worth building, but for a different host, with
a different failure to fix (over plain SSH the old behaviour was not "the wrong clipboard"
but "no copy at all"). Check the *beneficiary* of a feature, not only its mechanism.
— *confirmation before dangerous tool calls*, *MCP servers in the settings window*,
*history compression — stage 3*, *images in a message — attach by URL*,
*command-only control — stage 2*.

**A headless Chromium screenshot narrower than ~500px fabricates overflow on
Windows.** `--window-size=375` (old and new headless alike) still lays the page
out at the OS minimum window width and then crops the image to the requested
size, so text appears cut mid-word at the right edge — a defect the DOM does not
reproduce (`scrollWidth` equalled the viewport in a real 375px browser). Judge
narrow-viewport layout from DOM geometry, or capture at ≥500px and reason from
the breakpoints.
— *website — the hero fetch panel*.

**A `200` is not proof a parameter works — send a wrong type to find out.** xAI
silently ignores fields outside its request schema, so `{"totally_bogus_field": 1}`
and `{"top_k": 40}` both answer `200`; sending `"top_k": "banana"` separates them —
a field the server actually knows fails deserialization (`422`), an unknown one is
still dropped. That one probe turned four "supported" sampling knobs into two
honoured, two silently discarded, and kept the settings UI from offering knobs that
do nothing. Applies to any permissive API, not just xAI. **Recorded twice**: the
settings' thinking switch went to OpenRouter as `thinking`, and `thinking: "banana"`
answered `200` while `reasoning.enabled: "banana"` answered `400` — so the toggle the
settings screen offered had never been read there, in either direction. The offer was
right; the wire made it a lie. Probe the **switches** too, not just the knobs.
— *Grok (xAI) as a cloud provider*, *the thinking switch reaches a gateway*.

**Translating a switch into another dialect means translating every field that
carries its intent.** The gateway fix mapped `thinking` onto `reasoning.enabled`, and
the first draft read `thinking` alone — while the orchestrator mutes some turns with
`reasoning_budget: 0` and leaves the user's `thinking: true` in place (the empty-reply
re-ask, the director's checkpoints, a page summary). Read naively, those turns would
have been sent `enabled: true`: the recovery built to stop a thinking spiral would
have asked for one. What caught it was grepping every site that sets the budget before
writing the rule; the Responses and Anthropic wires had already read the budget as
"off", which is the precedent that should have been looked for first.
— *the thinking switch reaches a gateway*.
**And again, from the other side**: a new caller muted its turns with `thinking: false`
alone, and on the local llama.cpp Qwen 3.8 thought about 6,000 characters a call — a
template with thinking baked in stops only at `reasoning_budget: 0`. A turn is muted
the way the application mutes its own (`thinking: false`, effort `none`, budget `0`, as
`app/orchestrator/title.rs` does).
— *Fabula — PR 3, the reply's schema on the wire*.
**And once more, on the wire itself**: the Anthropic wire sent no `thinking` field for
a muted turn, reading absence as off — and the 5.5 generation thinks when the field is
absent, so every muted turn the application ran on Claude thought. An absent switch is
the provider's default, not "off": find out what the default is, then send the off.
— *Thinking off reaches Claude*.

**A value the orchestrator sets on its own turns can break only the background.**
`reasoning_effort: "none"` is never typed by a user — the app sets it for title
generation, compaction and impersonation. A provider that rejects that one *value*
(xAI does) leaves ordinary chat working while exactly those three fail, which reads
as "the app is flaky" rather than "the provider disagrees". When adding a provider,
enumerate what the code sends without being asked, not just what the settings expose.
— *Grok (xAI) as a cloud provider*.

**A fix for one client is a question for its siblings — and "this model takes it" is
not "this provider takes it".** The refusal of `"none"` was met three times and fixed
three times, each where it was found: xAI by configuration, a gateway by a recovery,
the gateway mode by its catalogue. The Responses client kept sending the value
unconditionally, because every OpenAI model of the day took it — until `gpt-6.1-sol`
did not, and the same three turns failed in the same silence a fourth time. When a
provider-shaped defect is fixed in one `EngineBackend`, grep the others for the same
value before closing the task; and a capability measured on a model is that model's,
so the code that depends on it needs the refusal's path even while nothing refuses.
— *a muted turn on an OpenAI model that has no "none"*.

**A rule drawn from one model is a guess about the provider — measure the row before
writing the sentence.** The fix above shipped with a rule in the spec, *an effort the
user chose is reported as it came*, argued from `gpt-6.1-sol` alone. One table a day
later — ten OpenAI models, seven values — showed five different sets, nine models
refusing `minimal`, and a gateway that maps such values itself; the sentence was
withdrawn, and the code that implemented its other half (reading a refusal's list by
scanning the whole message) would have offered the refused value back once that
value could be a depth. The same table, run on the neighbours, found the same defect
live on Gemini's two newest Flash models, behind a name heuristic. Seventy requests
of a few tokens each: when a fix turns on what "the provider" accepts, the table is
cheaper than the second pull request.
— *an effort value a model does not have, stage 1*.

**"Nothing publishes it" is a claim about an endpoint — ask the endpoint.** The same
track wrote, in its research and in two doc comments, that a model's supported
efforts are published "nowhere but in the refusal". It had probed seventy chat
requests, and listed each provider's models only to read their ids. Anthropic's
model object lists
`capabilities.effort` and `capabilities.thinking.types` per model; xAI's lists
`capabilities.reasoning_effort` — which shows one of that client's two configured
answers to be wrong for an older model. The design survived on other grounds, but a
fork had been closed to the user as "not available" when it was. Before writing that
a provider does not say something, fetch the object where it would say it: the model,
the catalogue, the `/props`.
— *thinking on the Claude 4.5 generation*.

**A name test for "the new generation" sends every newer one to the old branch —
test for the old one.** The Gemini wire chose `thinkingLevel` by
`contains("gemini-3")`, written when 3.x was the newest; Gemini 4 then fell to 2.5's
`thinkingBudget`, which it takes as a legacy knob and reads loosely, and Gemma 4
refused it outright. Nothing failed for the owner's model, so nothing showed. Where
a provider's knob changed once, the generation that will not change any more is the
legacy one: spell the test as the exception (`gemini-2.x`, `1.x`) and the rule covers
the next generation by default. Then read the provider's model list and ask each
family once — twenty requests found Gemma's partial set of levels and its unnamed
refusal.
— *Gemini 4 takes thinking levels* ([journal/engine.md](journal/engine.md)).

**A field left out is a value too — the provider's default — and has to be
measured like one.** xAI refuses `reasoning_effort: "none"`, so in August the
Grok client was made to leave the field out, and its comment said what that
meant: "Grok simply reasons at its default depth instead". Nobody measured the
default. On `grok-4.5`–`4.7` it is `high` — published, as it turned out, on the
same model entry as the list of efforts — so the title, the summary and
impersonation were asked for nearly the most reasoning those models have, in the
one place the app asks for none; and on `grok-4.3`, which *can* be switched off,
each reasoned three hundred tokens for nothing. Nothing failed, so nothing
showed: a `400` is fixed the day it is met, a default that costs three seconds a
title is not. When a request cannot be made as written, list what it could be
made as — "without the field" among them — and measure each: the omission is one
of the candidates, not the absence of a choice.
— *the efforts xAI lists, read instead of configured*.

**Record sub-decisions before implementing, then re-read them.** Writing them down is
what caught a hole in one: the argument for a single wording held for the chat-level
gate but not for a profile that can switch the tools off — precisely the failure the
wording existed to prevent.
— *history compression — stage 3 (the read-back tools)*.

---

**When a measurement decides whether something ships, budget more for the
instrument than for the thing.** The code-workspace track's semantic index took
one afternoon to build as a probe and **six revisions of the measurement** to
get an answer — and every defect was found by reading the raw turns, never by
reading the summary table, which looked plausible every single time. In order:
the tool under test was never called at all; one pass was treated as a rate (the
control scored 5/5 then 3/5 on the same questions); two questions were padding
both arms could skip; "wrong" conflated a retrieval miss with an empty turn and
with a turn that never looked; the grader had false positives, then false
negatives once tightened; and the harness was starving both arms at the default
token ceiling. Four of the six moved the headline number, two reversed its
direction. The rule that falls out: **before believing a table, read enough raw
trials to reconstruct one of its cells by hand.**
— *the code workspace — stage 5*.

**An effect that changes sign when you change a denominator is smaller than your
instrument.** The same 96 turns said the index was ahead (19/48 against 16/48 of
all turns) or behind (19/29 against 16/22 of the turns that looked), depending on
whether an unusable turn counts as a failure. That is not a result to argue
about — it is the measurement telling you it cannot resolve the question. Say so
and stop, or build a better instrument; picking the flattering denominator is how
a feature ships on nothing.
— *the code workspace — stage 5*.

**A keyword grader cannot resolve an open-ended prose answer.** Loose markers
graded a general-knowledge guess *correct* on a turn that made no tool call at
all (it matched `mutex`); markers tightened to literals only the source contains
then graded "machine-bound encryption … ADR 0008" *wrong* for missing `dpapi`.
Every marker set trades false positives for false negatives, and the residual
error lands in the same range as the effect being chased. A keyword marker is
fine for "did the model reach the one fact only this file has"; it is not an
instrument for "was this answer good". That needs a judge model, and budgeting
for one is part of designing the measurement, not a fallback.
— *the code workspace — stage 5*.

**A negative measurement needs both ends of the channel proven, not just one.**
**Recorded twice in one track**, from opposite ends. First: the OSC 11 spike's
JupyterLab run reported *no answer* to all four queries — wrong, because the pty
had been created through the REST API with no browser attached, and the emulator
that answers is xterm.js **in the page**; the server log (no
`terminals/websocket/N`) caught it, and the retry answered in 382 ms. Then, in
the live check of the finished feature, the app reported not asking at all — the
harness ran it as `mindfork >/dev/null`, so `stdout` was not a terminal and the
app correctly declined. Silence, absence and *never having asked* are one
indistinguishable outcome from the outside. Two things follow: a negative row
needs independent evidence that the channel was live at both ends, and **the code
should log the negative case too** — the second incident was diagnosed in one
run only because a "not a terminal on both ends" line had just been added beside
the success line.
— *terminal background detection*.

**Multiplexer passthrough is output-only, so a wrapped query measures the
wrapper.** Inside tmux, `ESC P tmux; … ESC \` carries a query out to the terminal
behind tmux, but that terminal's reply arrives on **tmux's** input and is
consumed there as a terminal report — it never reaches the pane. So "wrapped
query, no answer" says nothing about whether tmux itself implements the request;
`allow-passthrough on` changing nothing is the tell that the query was getting
out fine. Ask the multiplexer unwrapped before concluding it is silent.
— *terminal background detection*.

**A guard keyed on the app's own count is blind to what the server does
where the app writes nothing.** `pool_for` answered *no pool* at one session
— "one permit; no two streams ever overlap" — and at one session the
launcher writes no `-np`, where a `llama-server` runs **four unified slots**
on its own. Every request the app made outside the turn machinery (the
compaction roll first among them: sized by the conversation, fired when it
is largest) landed on those slots beside the turn, and the collective
failure the admission track had measured and guarded against above one
session stayed live at the default — silently, since the silent loops read
the in-stream error as a round's end and land `Ok`. Two designs had put
those requests "outside the budget" on the argument that they had always
shared the server; sharing was the hazard. When a rule says *this cannot
overlap*, ask what the server does by default in the configuration the rule
calls safe — and reproduce it through the app's own paths before believing
either answer (the probe took an afternoon; the fix an evening).
— *the silent tasks under the app-wide budget*.

**The client's end of a cancelled stream is not the server's release — a
request sent in between is placed as if the stream were still running.**
The preemption probe cancelled a turn, saw `Finished(Cancelled)` in 1 ms and
sent the next turn at once; the server's `cancel task` came 1 ms later and
the slot's release 110 ms after that, so the new request was placed by LRU
on a *different* slot and prefilled its 1300-token prompt cold — 36 s on the
CPU build, for a prefix the cancelled slot still held. Sent after the
release it landed on that slot by prefix similarity and answered in 0.79 s.
The room a waiter needs is free at the release either way; what the gap
costs is the cache, and only for a request whose prefix lives on the
cancelled slot — which is why the product adds no delay and the probe
waits 300 ms. A latency measured across such a gap measures the placement,
not the mechanism.
— *the silent stream yields to the turn*.

**A ratio that "calibrates" one shape can be a missing term in disguise — check
what the estimate counts before trusting what the ratio corrects.** The session
budget scaled every prompt estimate by the latest exact-to-estimate ratio a round
had recorded, read as the tokenizer's density; it was the tool schemas' overhead,
which the estimator never counted (85 estimated against 4358 exact on a fresh
chat), and it fell from 51 to 6 across one conversation. The ratio corrected the
requests that carried the same schemas and mispriced every other — the
compression roll, without tools, nine times over. One print of a request's parts
beside its exact count showed the term; the ratio's history alone never would.
— *the roll's usage for the budget*.

**When upstream owns the names, derive the list; do not enumerate it — and check
the history before deciding how much shape you may assume.** A table of
third-party assets looks like the safe choice and is only safe while the names
hold still. Three llama.cpp releases sampled across fourteen months disagreed on
all of it: the Linux and macOS archives were `.zip` in 2025 and are `.tar.gz`
now, the AMD build went `win-hip-radeon-x64` → `win-rocm-10.0-x64`, the
architecture is not always the last token (`…-x86-aclgraph`), the OS not always
the first (`310p-openEuler-…`), and the Linux CPU build carries no backend token
at all — an empty middle that a naive split reads as a backend named "". A fixed
enum would have broken twice already; what survived all three sets was a parse
anchored on **both** ends, skipping anything that does not match exactly rather
than interpreting it. Sampling one release would have produced a parser tuned to
a single afternoon.
— *the engine, downloaded*.

**Prefer the source that ships a digest, even when the other one is what was
asked for.** The llama.cpp releases page carries every download link, so
scraping it works; the API carries the same links plus `digest: "sha256:…"` per
asset, in an eighth of the bytes. Without a published digest the integrity check
falls back to a pin table maintained by hand — the very thing the naming drift
above says cannot be maintained. Its one cost, 60 unauthenticated requests an
hour per address, is one request per command invocation.
— *the engine, downloaded*.

**An equality over a lossy view is not an equality — compare the bytes, or show the view
loses nothing first.** The changes screen decided *changed* against *left as it was* by
comparing two `String::from_utf8_lossy` renderings of a file. When an edit rewrote every
Cyrillic letter of a windows-1251 source as `EF BF BD`, both sides read as the same run of
`U+FFFD`, and the one surface built to show what the assistant did reported a single
changed line over a file damaged on every line that held a letter. The shape waits
wherever text is normalized before it is compared — lossy decoding, case folding,
whitespace or line-ending normalization, a hash of a rendering. Where the normalization is
the point (line endings deliberately are not a change), prove the view drops nothing else
before trusting it, and where that cannot be shown, fall back to the bytes.
— *local files are read in their own encoding*.

**A security property in a decision record is a claim until a test tries to break it.**
ADR 0005, the spec and the research doc all said the sandbox's `site-packages` was
mounted read-only; the code passed a plain `--volume`, and `wasmer` has no read-only form
at all. One call wrote `/sp/sitecustomize.py` and the next, clean call ran it — code the
model ran once, persisted into every later call in every chat. Nothing had ever written
there from inside, because every smoke tested what the sandbox *can* do. For each
isolation property keep one test that attempts the violation and asserts it failed,
across the boundary that matters: here the next call, and the file on the host.
— *Python sandbox — the starter set grows*, *the sandbox's packages, packed read-only*.

**A cache can turn an offline test into an online one.** The packed `site-packages` ran
against a dead proxy in 0.6 s and was written down as working offline; it worked because
the call before it, online and in the same compilation cache, had resolved its
`python/python` dependency. On a fresh cache the same command failed — "Unable to find
python/python@=3.13.5 in the registry". An offline claim needs a cold cache that no
online run has touched, the same shape as a negative needing both ends of its channel.
— *Python sandbox — the starter set grows*, *the sandbox's packages, packed read-only*.

**A provider's value the domain has no name for lands on the arm that means "fine".**
Every reason map had a wildcard to its success value — `_ => Stop` "so as not to
fail" — and every provider reports a content-filter stop, under four spellings. So a
moderated fragment read as a finished answer on three wires, and on Responses as a
length cut that offered `/continue` into the filter. The same class, earlier: an
Anthropic in-stream `error` event parsed as `Other` and ended as `Stop`, and a
gateway's `delta.reasoning` deserialized away. When a provider has a word for a fact
the user must see, give the domain a value for it and walk **every** client's map in
the same change — the wildcard stays for what is truly unknown, and a test per wire
drives the real stream to the new value.
— *a reply the content filter stopped says so*.

**A tool's `--version` output is a measurement, not a guess.** A pinned installer asserted
the version it had just installed by looking for a `version:` line; nfpm prints an ASCII
banner and then `GitVersion:    2.47.0`, so the script rejected the copy it had correctly
downloaded and hash-verified. The assertion was right to exist — it is what stops a stale
copy already on PATH being used silently — and it cost one container run to get right,
which is one release run saved.
— *public release readiness — stage 3, the release pipeline*.

**A template is not verified by reading it.** Three defects in one small
structured-data pass survived review and died on the first real build: a `json_encode`
whose output the engine then HTML-escaped, so every page shipped `&quot;` and *all* of
its JSON-LD was invalid; a `default` filter that fires on an undefined value and not on
an empty one, so a field rendered as `""`; and a date field that, by being top-level,
silently enrolled nine evergreen pages into a release-news feed. None of the three is
visible in the template's text, and the middle one is invisible even to a check that
only parses the output — `"dateModified": ""` is valid JSON and means nothing. Build the
thing and read what a consumer would read. And where the generator is version-pinned,
build with **that** version: the locally installed one was a major version behind and
could not parse the site's own syntax at all, so it would have reported nothing either
way — a green run from the wrong toolchain is not evidence.
— *structured data, authorship and dates a crawler can read*.

**Before adding support for an environment convention, run the app with the
variable set: a dependency may have been honouring it all along — its own
way.** The roadmap carried "`NO_COLOR` is ignored" for months. It was not:
crossterm reads the variable itself and, when it is set, writes no colour — and
in place of every colour change writes `ESC[;m`, which resets every attribute.
So under `NO_COLOR` the app had been drawing without colours *and* without
whichever bold happened to be set in the same cell as a colour, with nothing
said in their place: the selected row's backdrop, the open chat, the active tab
were simply gone. Nobody had run it that way. What found it was the control arm
of a live check written for something else — "with `NO_COLOR` set, choose
`system` in settings; the frame must be coloured" — which came back with two
colour pairs where the same screen has six. And it changes the feature: a mode
chosen in settings has to flip the dependency's switch as well
(`force_color_output`), or "a chosen mode wins over the variable" is true in
`settings.json` and false on the screen.
— *colour modes — the monochrome mode*.

**A rule for "how far" is silent about whatever has no "far enough" — and the
silence is implemented as "leave it".** A user theme's missing colours were
decided to be "the built-in theme's, moved along lightness until they clear the
contrast floors". Two of the palette's colours have no floor, on purpose: the
selection backdrop and the plain border. Read to the letter, the rule leaves
them where the built-in theme has them — and the dark theme's backdrop on
another dark canvas, Solarized's, is 1.04:1: every selected row in the app
invisible, in a theme that passes every check the rule defines. Nothing in the
decision was wrong; it was written about text. Before implementing a rule over
a list, walk the list for the members the rule's condition cannot be asked of,
and measure what "unchanged" does to them. Here they keep their *distance* from
the canvas rather than their colour, and the design document says where that
departs from the decision as worded.
— *colour modes — themes of the user's own*.

**A dependency's feature is a name, and a major version can change what it
means — for crates that never asked.** `zip`'s `deflate` meant
`flate2/rust_backend` in 2.4.2 and means `flate2/zlib-rs` since 3.0. Features
unify per package, so a bump of the crate behind backups would have moved the
decoder under fetched pages, PDFs and downloaded archives from one written in
safe Rust to one that is not — with the build green and every test passing,
because both decoders are correct. Nothing in the diff shows it: the manifest
line is unchanged, and the lock file had listed `zlib-rs` under `flate2` all
along (a weak `zlib-rs?/std` feature is enough for Cargo to record a dependency
nothing turns on). What shows it is
`cargo tree -f '{p} [{f}]' -i <shared-crate>` on both sides of the bump. Run it
for every crate the bumped one shares with the rest of the graph, and when a
feature set grew, ask for the narrow feature by name instead of the umbrella.
— *`zip` 2.4.2 → 8.6.0 — what a green build does not say about a bump*.

**An advisory against an API you do not call can still describe your code.** zip's
three advisories of 2026-10 were all about its own `extract()`, which mindfork never
calls — its extractors are its own, for zip-slip's sake. One of those extractors
applied an entry's `unix_mode()` as it came, set-user-ID included: the first
advisory's flaw, written again. So read an advisory for **what goes wrong**, then
grep for your own code doing that, not only for the function it names.
— *`zip` 8.6.0 → 9.0.5 — three advisories, and the mode `llama setup` copied*.

**A crash-loop guard is only as good as the success that resets it.** The
relaunch budget — three per five minutes, cleared on `Ready` — was right, and a
RunPod pod still relaunched the embedder 17 times in ten seconds: `Ready` came
from a probe that takes any answer but `503` as alive, nginx held the port, and
every cycle bought a fresh budget before the child died on its bind. A guard
that resets on a signal inherits every way that signal can lie; ask what else
can produce it. The same log held a quieter twin: one death reported twice — by
the probe's verdict and by the watch after it — reached the orchestrator as two
deaths, the second landing after the relaunch and killing it. When two paths
can announce one event, decide which one owns it, or the consumer counts both.
— *a pod's failures say what they are*.

**A probe's output is not its verdict — read how it exited.** `llama setup` runs
a fresh build's `--version` to prove the build is complete, and on a bare image
the dynamic loader answered for it: `…: error while loading shared libraries:
libgomp.so.1: …`, exit 127. The probe took whatever text came back, so that line
was printed as the version, the build-number check fell into its "said nothing
comparable" arm, and a binary that could not start was installed — then failed
at every launch with a guess about the model. A check that exists to prove a
program runs has to ask the exit status first and treat the text as what the
program said, not as proof it spoke.
— *llama.cpp on a bare image*.

**A documented *never* with no gate has drifted by the time anyone reads it.**
architecture.md §2 called `screens` never importing `app` *the key FSD invariant
in the code*, and the first survey of the tree found the chat and tasks screens
importing eleven event payload types from `app::events` — the first on
2026-08-23, every later one written by an agent with the rule in its context,
copying the neighbour that had it; by the tasks-screen track a research doc
cited the leak as a given. The other half of the same sentence, `entities →
shared` as a one-way arrow, had been wrong the other way since M2. Before
building on an invariant the documents state, grep for it; and when it holds,
gate it in `lint` the way `list_scroll_check.py` holds the scroll rule — a
convention is what let both spread (`tools/layer_check.py`).
— *the FSD layer rule gets a gate*.

**A memory estimate is a measurement waiting to happen.** The research for the
backup's in-memory compaction costed it at RAM equal to the database; the release run
measured 584 MB of RSS for a 285 MB database — SQLite's `memdb` grows its buffer by
doubling, which no line of the plan had asked about. The cap the owner decided (a
quarter of memory) was kept by halving the size it admits. Measure the peak of any
"holds it in memory" design on the real binary before writing down its cost.
— *a big database compacted in memory for its backup*.

**A look approved on one page is two comparisons, not one.** The home page's new
hero was tried on a copy of the site, where the quickest stylesheet restyled what
it found: `.lede`, `.btn` and the light theme's `--shadow`. The owner looked at the
home page and approved it — and the same three are the lede of four other
templates, the button of `/try/` and the shadow of every screenshot on the site,
which nobody had looked at. The branch scoped each to the hero, and it took two
measurements to say so: the hero against the approved picture (no pixel off by
more than 3 levels of 255), and every other page, with the home page below the
hero, against `main` (not one). **A shared class is a change to every page that
uses it: prove the page matches the picture, and that no other page moved.**
— *website — the hero: a headline in three phrases, a lede in two voices, a dark
panel*.

**A comparison against `main` says nothing changed, not that `main` is right.**
The check of the hero's pull request photographed seven other pages on both builds
and reported "0 pixels differ" for each. One of those lines read
`privacy (544, 44522)` — a page 544 px wide in a 375 px window — and it was read
as a pass, because both builds had it. The same run had printed `scrollWidth 364`
at 320 px and marked it a failure of the branch, until `main` turned out to have
it too. Measured on its own, the site scrolled sideways on 14 of 156
page-and-width pairs. **A regression check answers one question; when its output
holds a number that would be a defect on its own, that is a second finding, not a
match.**
— *website — a phone no longer scrolls a page sideways*.

**A provider's report is not "once, at the end" until the wire says so — and an
atomic counter will not tell you it went below zero.** The turn's token counter
corrected itself by `exact − streamed` on every `usage` report, written for wires
that send one at the end. Gemini sends one on every chunk, a running total, so the
gap was taken away once per chunk; the `AtomicU64` wrapped (`fetch_sub` wraps even
in a debug build, where a plain `-` would have panicked at the cause) and the
panic came two layers later, in a widget's `+`. A release build showed a plausible
number for two months. **Make a report replace what its earlier ones set rather
than adjust by a gap, and keep a shared counter's arithmetic to amounts its writer
put in.** — *engine — the token counter on a wire that reports usage on every
chunk*.

**A late round that looks wasteful is measured against its own session, not cut by eye.**
A story's writer revises a chapter 24 times; what came after the ninth version took 84% of
the tokens, and the last versions were nine tenths the same as the ones before them, so the
first advice was "stop at six or eight". The sessions kept every version, so the last was judged blind against the draft,
the fourth and the eighth of the same session, for $9.49, and won each time. What was wasted
was a round that changed *nothing* — something to detect, where a lower number would have
cut the good rounds with the empty ones. **Where a loop keeps its intermediate results, judge
them against each other before changing how long it runs** — and judge a rewrite against what
it replaces, not only against the baseline: one that beat a single pass 36 to 0 lost to the
engine it was to replace 0 to 12.
— *stories — the writer reads the idea itself*.

## 4. The recurring defect class: a message must close the door

**Never let a message describe a situation without saying what is and is not possible
next.** This is the project's most-repeated defect — **five separate instances**, each
found live, each costing a user a wasted turn:

- A **by-reference attachment block** stated the situation without stating the route,
  so the model improvised with `fs_list`, `fs_read` and four `web_search` calls and
  ended on a suggestion the user could not act on.
- **`youtube_watch` unconfigured** said what was missing and how the *user* could fix
  it, but not that the content was unreachable by any other route. The model spent
  **eight tool calls** rediscovering dead ends the project had already measured —
  including `pip install` in a sandbox with no pip, and a signed captions URL that
  returns 200 with an empty body.
- **`python_exec`** never said each call gets a fresh sandbox, so state written to
  `/tmp` vanished between calls with no explanation.
- An **MCP status row** read `ready · tools: 1` while the assistant said it had no such
  tool — the double opt-in working as designed, with nothing on screen saying so.
- The **OSC 52 copy note** told a JupyterLab user their terminal "may not support the
  sequence" and stopped there. Every word of it was true and carefully hedged — the
  protocol really does not acknowledge, and the research really had established that
  JupyterLab drops the escape — but the message named no way forward, and `/export`,
  built in the very next track for exactly that host, went unmentioned. The lesson has
  a sharper edge than the earlier four: **an honest description of a dead end is still
  a dead end**, and hedging ("may not") is not a substitute for a route. Watch for it
  in the messages of a feature whose *whole point* is that it can fail invisibly.

The fix is always the same: name the routes that do *not* work, and the one that does.
Two corollaries. **Only advertise what exists** — an attachment entry names the search
tool only for a file that really has an index — and exists **now**: a page `fetch_url`
attached is readable in the next round but indexed only when the turn lands, so the
result that offered search sent the model into "no index was built" and 20 guessed pages
of 72 (*a fetched page and its birth turn*). And **distinguish "nothing here" from
"no hits"**, since they call for different next actions. An error pointing at a command
that would refuse is the same bug in politer clothing.
— *chat file attachments — stage 2 (`attachment_read`)*, *`youtube_watch` — a degraded
answer has to close the door*, *page fidelity for `fetch_url`*, *MCP servers in the
settings window*, *history compression — stage 2*, *OSC 52 — the note that did not
close the door*.

**`let x = thing?` inside a handler that owes the user an answer turns a refusal
into silence.** `/rename` began `let id = self.active_chat?` — with no chat open
the `?` returned `None` from the whole command, so the app did nothing and said
nothing. The bug shipped *inside the very track built to remove that silence*, and
a test caught it, not review: `?` reads as "nothing to do here" while the
surrounding function's contract is "always answer". Wherever a function's job
includes explaining itself, spell the early exit out (`let Some(x) = … else`) so
the explanation has somewhere to live.
— *command-only control — stage 1*.

**A promise with nothing behind it is the same lie in miniature**: a collapsed tool card
with no arguments and no result gets no "expand me" pill.
— *collapsible tool calls, and the collapse state per chat*.

**A note the feed has not been built yet cannot say anything.** A startup message sent
before `bootstrap` is wiped by the `activate` inside it, which rebuilds the feed from
the chat's messages — the event is delivered, the note is gone, and the door the text
was written to close is open again. Anything pushed into the feed at startup goes
*after* the rebuild, and the test asserts the **order**, not just that the event was
sent. The same shape one layer down: a fact about a file (was it there before we opened
it?) has to be read before the code that creates it runs, or the answer is `false`
forever.
— *a launch that finds chats but no `data.db` says so*.

**A note at the feed's end speaks only to a feed that stands at its end.** The
editing mode answered a held key (`Ctrl+N`: *finish the edit first*) with a note,
and every unit test saw the note arrive. In the pty run `Ctrl+N` did nothing at all:
the mode stands the feed on the edited message, seldom the last, and `push_note`
appends below the view. A test that reads the feed's items proves a note was
written, not that it was seen. Before an answer goes to the feed, ask where the feed
stands when the key is pressed; where it may stand anywhere, the answer belongs to a
surface the scroll cannot move — the status bar's chip.
**Recorded twice, two days apart.** `/story view` stands the feed on the first row of a
400-row text, and the `/story save` typed next wrote its note below all of it: the unit
tests read the note in the feed's items, and the first look at the real story showed a
screen on which nothing had changed. The same had been true of `/file list` for anyone who
had scrolled up, for as long as the command existed. An answer the person must act on takes
the feed to itself (`ChatScreen::push_answer`); one that only confirms is said on the bar.
— *`/edit N` — a message edited in place*, *a chat's file read in the feed, and saved*.

**A flag that means two things is right until a second thing arrives, and then every
hint derived from it lies.** The chat screen's `generating` meant *this feed is
streaming*, and three surfaces read it as *your turn is running*: the status bar's
`Esc` hint said "cancel", the input box's title said the same, and the key really did
dispatch a cancel. Both readings were the same fact until a feed streamed under **no
turn** — the open transcript of a sub-agent run out in the background — where `Esc`
cancelled a turn that did not exist (a no-op the footer was advertising) and the one
key that would have helped, stopping the run, existed only as a typed command. The
repair is not a second flag next to the first but the distinguishing fact carried
from where it is known: the orchestrator already knew which table the run came from,
so `LiveTurn` says `background` and the screen derives both keys from it. Before
adding a surface that streams, ask what `generating` will mean on it — and if the
answer is "something else", widen the event, not the screen's guesswork.
— *sub-agents in the background — stage 2*.

**A lazily-synced state trails every intent dispatched in the same loop iteration.**
The input draft flushes at the *top* of the next tick while a key's intent goes out at
the *bottom* of this one, so four handlers reading `chat.draft` saw the spent command:
`/takeback` glued it onto the restored message, `/regen` re-loaded it into the box,
`/clone` copied it into the clone, `/new` left it on the old chat forever. One
mechanism, four symptoms — and the confirmation-popup path hid it, because its round
trip gave the flush time to land, which is exactly the arm the stage-1 tests had
covered. Flush before dispatching (one seam at the dispatch site), and pin the
**channel order** in a test, not the UI state. When a handler reads state the UI syncs
lazily, ask when that sync last ran — and mistrust the answer that came from the
gated path.
— *commands — stage 3 (the residue fix)*.

---

**A tool the system prompt does not name does not get used — even with its
schema in the request.** Stages 1–3 wrote the workspace block against one fear,
the one §9.7 records: it must never promise a tool the turn does not have. Stage
5 measured the converse and it is just as strong. The probe's `code_search` was
registered, gated in and its schema sent, and the first measurement came back
with the tool called **zero times in twenty turns** — because the block
enumerates the turn's tools in words, was built from a list the new tool was not
in, and the model believed the block over its own tool list. That block is not
documentation of the turn; it is the model's working inventory. Anything added to
a family has to be added to both.
— *the code workspace — stage 5*.

**A message that names the wrong knob is the same defect as a message that names
none.** Two limits ended a turn — the tool-round budget and the workspace
ceiling — and the note always quoted `max_tool_rounds`, sending the user to
change a setting that was not the problem. Same shape as an under-described
capability: the workspace system block still named the three read-only tools a
stage after the editors shipped. The durable fix in both cases was to derive the
text from the state it describes (which limit fired; which tools this turn
actually offers) rather than to correct the sentence, because a sentence
maintained by hand drifts again on the next stage.
— *the code workspace — stage 3*.

**Deriving a label proves it tracks the axis you chose — and nothing about the
axis you did not model.** The status bar's `Esc` hint was built to be *derived,
not mirrored*, precisely so it could never drift from the navigation state — and
it still spent every turn lying, because during generation `Esc` cancels instead
of going back, and the back-stack it derives from knows nothing about turns. The
tell was in the code that already existed: the key handler's own `if generating`,
an input box titled "Esc cancel" a row above, and a pair of commands (`/stop`,
`/chats`) that exist *only* because the key is overloaded — a key that needed
disambiguating in the command layer was never going to be described by one word
from one source. Before trusting a derived label, read the handler it describes
and check that **every branch of its condition reaches the label**; where a
second axis exists, resolve the label in the handler's own order of precedence,
off one snapshot, so the surfaces cannot disagree within a frame.
— *mid-turn the `Esc` hint says "cancel"*.

**A rule followed by one of six surfaces is a coincidence, not a rule.** The
spec has said since the chat list shipped that *an advertised key that is a
no-op is worse than a missing hint*, and the chat list obeyed it three times
over — dropping `Del`/`Ctrl+D` on a transcript, `Ctrl+G` outside content mode,
`Ctrl+O` on a chat with no transcripts. The other five footers were arrays of
string constants next to key handlers that branch: `Enter edit` on a self-model
observation the editor has always refused, `R put this file back` on a file
already gone, `←→ choose` on a field with nothing to cycle. The failure is a
weaker form of the one above — those labels were not *derived from the wrong
axis*, they were not derived at all — and it is the more common one, because a
constant reads as intentional in review. Two habits close it: when a key handler
branches on a value, the hint for that key is built from **the same value in the
same frame**; and when a rule is meant to hold across surfaces, it is worth a
test **per surface** — a walk over every row, asserting the footer against the
handler's own dispatch value — since a sentence in the spec cannot fail.
— *one hint grid, and footers that name only the keys that work*.

**Two implementations of one layout diverge on the first improvement to either.**
The hotkey grid existed twice — `Palette::hotkey_grid` and
`status_bar::hotkey_lines` — computing identical cell widths and differing only
in alignment. The bar's copy then got two reworks in a week; the other got
neither, so four screens kept the left-aligned arrangement the bar had already
rejected by measurement. Nothing failed: both were correct, and neither drifted
from *itself*. Look for this wherever a helper was copied "for one caller" —
the tell is a doc comment naming the other callers as future work
(`screen_chrome` did exactly that, and the note was a year of drift waiting to
happen). Extract to the layer both callers already depend on, and keep only what
is genuinely specific to one of them behind it — here the chat bar's capped,
shedding column choice, which exists solely because the status pill competes for
the same row.
— *one hint grid, and footers that name only the keys that work*.

**A property kept in two lists is missing from one of them.** Which settings fields
hold a secret was said twice: by the match that maps a field to its stored key, asked by
the commit, `Del` and the row's status, and by a `matches!` of field ids, asked by the
editor. The Tavily key was added to the first alone, and nothing failed to compile: its
row worked, and its editor opened unmasked on the row's own words, *set (this computer)*,
which the next `Enter` stored as the key. The tests could not tell either — each new
secret row had been given a test of its own, and this one's asked only the first list.
Derive the second answer from the first, and test the property by a **walk over every
row**, through the key a person presses, so that the next row is covered by existing.
— *no editor opens on what a row shows in place of a value*.

**A path check validates the string, not the thing the string names.**
`is_file()` on the managed server's GGUF passes for part 1 of a three-part model
whose other parts never finished downloading, and for part 2 of a model
llama.cpp refuses to load at all — and both then surface as "the process exited
before it was ready", the message that says something went wrong and nothing
about what. Whenever a configured path *implies* other files — a split model's
siblings, a projector beside the weights — the preflight owes their names: the
file to point at, or the file to fetch. A generic exit message is what a check
looks like when it stopped one step short of the format it was checking.
— *a model split across several GGUF files*, *managed — preflight model-file
check*.

**A classifier anchored on someone else's prose expires without telling you.**
`web_search` decides "blocked" versus "genuinely empty", and the first version of
that check matched five phrases from the anti-bot page's body. Those phrases were
copied from the real interstitial, so the fix was measured and correct — and it
went silently dead the day the operator reworded the page, putting the false "the
web knows nothing" straight back in front of the model. Prose belonging to a
third party is the least stable thing on a page and the easiest thing to test
against; **anchor on structure instead** — what a page calls *itself* (`<title>`),
a status code, an element's presence — and keep the prose list only as a second
signal. The same applies to any check reading someone else's HTML, JSON error
strings, or CLI output. Where a stale anchor cannot be avoided, make its failure
loud: a check that silently stops matching is indistinguishable from a check that
matches nothing, which is why this one took two rounds to find.
— *`web_search` said "no results" while it was blocked, again*.

**A claim about an outcome belongs to the stage that decides it.** `python_exec` ended a
chart's line with "shown to you below" when it *offered* the image; the loop, which later
learns whether the engine takes images and whether the pixels survive preparation, withheld
it and said so in a note — and the model got both claims in one result. Each half was
correct where it was written. When a producer's text states what a downstream stage will
do, that stage can make it false: hand it the anchor (here, the line that names the image)
and let the one place that knows write the claim, rather than teaching the producer to
predict it or the consumer to edit the producer's words.
— *a chart's line no longer says it was shown to a model that takes no images*.

**A shared refusal blames the user for an input the program supplied.** `restore` falls
back to the backup password stored in the settings, and when that one did not open the
archive the answer was "wrong backup password" — to a user who had typed none, with no
route named. It went unseen because the machine that wrote the test has no stored
password; the first live run of `stats` on a machine that has one hit it at once, and
an archive from another computer meets it by construction (each machine stores its
own). When a value can come from the user **or** from the program, the failure message
has to know which — and the second command that reuses the seam is when to look.
A sibling from the same run: **a prompt belongs on stderr the moment a command's
stdout becomes data** — `stats --json > file` would have hidden the password question
from the user and written it into the file.
— *`mindfork stats` — which copy of the data is the newest*.

**Advice in a tool's result is read in the state after the call.** The duplicate gates
of `add_insight` and `note_save` run once the entry is written, and told the model to
rewrite the old one "instead of a new entry" — advice for a moment that had passed. A
model that took it literally rewrote the old observation beside the copy and kept both;
Qwen 3.8 did so, or went the long way round through `note_revise`, `note_supersede` and
only then `note_merge`, in 7 of 11 turns of the gate's own smoke, and once took 186 s
and 18.8K characters of thinking to get there. Saying that the entry is already there
and naming the one call that folds it (`note_merge`, both ids) made it 10 of 10 at
once, on every model measured. When a result advises a next step, read it as the
model will — after the side effect — and check that the step still fits.
The same change also rewrote the system prompt's sentence about the moment *before* the
write. That sentence had needed nothing, but it came out as a ban ("instead of
add_insight"), and the model then declined an explicit "record it, keep both" 4 times in
80. Fix the moment that was wrong and leave the other as it was: a rule made stricter
for one case is weighed against requests in every case.
— *the duplicate gate's hint: the repeat is already written*, *an observation asked for
is recorded*.

**A reader that turns every failure into "nothing there" hands the refusal the wrong
reason.** The clipboard readers fold an open failure into `None` — right for routing,
whose next step is the same — and `/image paste` then told a person on GNOME without
XWayland, or in a pod's web terminal, that the clipboard held no image and to copy one:
advice that cannot work where there is no clipboard. Where the message is written, ask
again for the reason or carry it there, and let the session's own facts speak before a
library's error that names the wrong thing — "X11 server connection timed out" on a
Wayland desktop.
— *the clipboard on GNOME and KDE, and a paste refused for a clipboard that will not
open*.

**A condition read off the presence of data holds only while one consumer needs that
data.** `history_read` named `branch_read` whenever the turn's snapshot of the parked
branches was there — and it was there only on a turn that offered the reader, so its
presence *was* the condition, and a comment said so. `branch_search` needed the same
snapshot. Built for a turn that offers the search alone, it would have made a read of the
folded part name a reader the turn does not have — the defect this section is about,
arriving through a field nobody changed. When a second consumer starts to need a snapshot,
find every place that asks "is it there" and give each the question it meant: here, a
flag for the reader beside the snapshot, and a test for a turn that has the snapshot
without it.
— *a search of the parked branches*.

**An input that is recorded and acknowledged can still have no reader.** The person approved a
story's canon with a correction; it was stored, the assistant said it was taken into account,
and no chapter's prompt ever held it, because the code that reads such notes looked at the
chapters' checkpoints only. Every test of the approval passed: they asserted the row. **Test
what a person says at the far end — in the prompt, the file, the screen it was said for — not
where it is stored.**
— *stories — the writer reads the idea itself*.

## 5. Terminal and ratatui rendering

**A popup over a screen is measured on the screen's content, not on the window.** The
MCP catalog review was sized from `frame.area()` minus a margin: every buffer test of
it passed, and a pty run of the real app showed its bottom edge on the settings' footer
and one-column slivers of the dimmed fields at its sides, read as stray letters
(`│r│`, `╯w`). Measured on the content area the screen's chrome hands back (inside its
frame, above its key rows), it sat inside the frame at every size. A test that reads
back the popup's own cells cannot see what it covers; look at the whole frame — a pty
run, or the small-window gate's full rows.
— *MCP: the catalog review window*.

**A bar is one shape, not a row of glyphs per line: shapes antialiased apart do not
meet.** Three renderers of this project's terminal pictures drew `█` and `▌` as the
typeface's glyph, cell by cell, and all three showed a line of the background between
the rows of a bar: the web demo's terminal (xterm.js's default renderer), the raster
of the screenshots and the animation, and the SVG stills. The causes differ — a cell
rounded to whole pixels that the glyph is a fraction short of; rows drawn as separate
text, each edge antialiased by itself, so two half-covered edges that meet between
pixels let the canvas through — and the fix is the same: a block element is a part of
its cell, filled as geometry, and what meets is drawn as one shape (xterm.js's WebGL
renderer does this itself; the raster fills rectangles on shared pixel edges; the SVG
joins the boxes and writes one `<path>` per colour). The same holds for a background
over several rows: a `<rect>` per row has the seam. Box-drawing lines get away with
glyphs because theirs overhang the cell and overlap.
— *release — block elements drawn as parts of their cells*.

**A state that a key can put the user into needs a key that takes them out — check a
"keys are off" rule against the keys that *open* things.** The "window too small" notice
was designed for a window the user had shrunk: every key but quit is dropped, since a key
pressed at a screen that is not shown answers something nobody read, and the way out is
the window's edge. But a popup raises what the window has to hold, so `Ctrl+P` in a window
that fits the chat and not the settings put the notice up **with no resize** — and no key
to take it down. The research had reasoned about how one *arrives* under the notice by
resizing only; the live run arrived by a keypress in its third scenario. `Esc`, which only
ever closes or declines, now reaches the layer in front. Enumerate the ways into a modal
state, not just the way the design had in mind.
— *a window too small for the frame says so*.

**A feed note that arrives while a reply streams splits the reply.** `push_note` appends
after the streaming bubble, and the next chunk, finding the note last, opens a new bubble
(`ensure_streaming_bubble`). Anything a background job reports during a turn — an index
finishing, a run landing — either goes to a non-feed surface (the banner) or is held
until the turn's own events are out. Found designing in-turn attachment indexing, where
it would have become routine; held on `IndexBoard` until the file lands.
— *a fetched page searchable in its birth turn*.

**One wide label in an aligned table re-wraps every description in it.** The help
overlay aligns its label column to the widest entry, so a 44-character command
(`/project build-cmd|run-cmd|test-cmd [line]`) squeezed the description column
across the *whole tab* and broke phrases other tests asserted on — a change that
announces itself somewhere entirely unrelated to what was edited. Keep a new row
the width of its neighbours and let the description carry the rest; the sibling
subcommands read just as well there.
— *the code workspace — stage 3*.

**The settings hint panel is as tall as the tallest hint in the catalog — so
lengthening one hint costs every tab a row.** `desc_panel_height` measures every
field set the screen can show, on purpose (a per-section height jerked the layout
on every `Tab`), which means the one hint that is longest sets the field list's
height on all eight sections at once. A sentence added to the "Sessions" hint
made it the longest and turned the screenshot drift gate red on the *Tools*
tab's dumps, which nothing had edited. Before growing a hint, compare it with
the tallest one (`sub_background`, in both locales) and trim elsewhere in the
same hint to stay below it; if it must be the tallest, the screenshots are part
of the change.
— *the "Sessions" hint names the knob that widens the group*.

**A wide glyph's trailing cell is where terminal rendering goes wrong.** ratatui resets
it to the default style, `Buffer::diff` normally omits it, and `CrosstermBackend::draw`
tracks `last_pos` **by cell number without accounting for glyph width** — so when the
trailing cell *is* emitted it prints one column right and the whole row drifts. Three
symptoms came from this one mechanism: a selection ghost surviving a popup close, an
emoji vanishing from a grid, and a "broken" frame. A fourth lies upstream.
— *emoji popup — a "hanging" selection ghost after closing*, *ratatui-core/crossterm
update 0.1.1 to 0.1.2*.

**A click's "inside" is what the user sees, not the model's span.** The feed's
selection kept itself on a click "inside" it, and inside was asked of the two ends in
reading order. That span holds the empty cells beside every row a selection crosses, so
a long selection survived most clicks beside it: erratic to the user, and seemingly tied
to scrolling, because scrolling is what makes selections long. Hit-test against what
was painted (`painted_on`), and treat a double click on nothing as a click.
— *the feed's own text selection*.

**A hit test checked against its own geometry proves nothing — read back what was
drawn.** The settings' menu passed every test of a click on a section, and a click in
a pty picked the section below. The test found the row to click through the same
`item_at` it was testing, so the two agreed with each other. The list's title took its
top row without a border, and `view_h` was off by one. A test of a click map asks the
buffer which text is on the row the map names.
— *the mouse on every screen*.

**A `Line`'s style covers the whole row, not just its text** — so any padding you
prepend to a styled line inherits it. Indenting markdown output by two spaces made a
level-1 heading's `UNDERLINED` run out to the left of the text: the writer puts a
heading's style on the `Line`, not on its spans. Fold a line style into the content
spans (`line_style.patch(span.style)` keeps each span's own overrides) whenever you
add decoration cells around it.
— *a disclaimer for what the models say and do*.

**Use `shared/ui.rs::prime_full_redraw` for a full repaint; never `terminal.clear()`
and never a plain back-buffer reset.** `clear()` emits `ESC[2J` and flickers. A plain
`swap_buffers` is *worse*: the diff then compares "empty to frame" and **skips space
cells**, leaving old content visible — the diff only emits cells that differ. The
sentinel writes a space plus the `HIDDEN` modifier: the space matches a wide glyph's
trailing cell so no shift is triggered, while the modifier forces every other cell to
repaint.
— *scrolling with VS16 emoji without flicker*, *emoji popup — a "hanging" selection
ghost after closing*.

**Decide a full redraw *before* the render, not from render state.** Deriving it from a
cache miss worked but was one frame late, so the artifact still flashed — and a bad
frame cannot be hidden behind synchronized output, because conhost (where the problem
lives) ignores mode 2026. A screen switch needs one too: the incoming buffer holds a
foreign symbol in a wide glyph's trailing cell.
— *emoji popup — a "hanging" selection ghost after closing*, *a full redraw on screen
switch and in the input box with VS16*.

**Wrap every frame in synchronized output (DEC 2026).** ratatui writes the diff with the
cursor visible and flushes cursor moves separately, so Windows Terminal shows an
intermediate state — the cursor visibly jumping to a token counter or spinner at
~20 fps. Emit the closing sequence on the error path and in the panic hook so the
terminal never stays buffering.
— *synchronized output (DEC 2026) — fixing the "jumping cursor"*.

**Cursors and deletion move by grapheme cluster; widths are causal, not per-character.**
`unicode-width` gives a variation-selector cluster width 1 while the terminal draws 2,
and a skin-tone sequence measured 4 instead of 2 — hence `width_at`, which looks at the
previous character. Movement and deletion follow UAX #29 boundaries, or a `Backspace`
leaves an orphaned selector and phantom glyphs.
— *emoji paste from clipboard (cluster width + clipboard recovery)*, *InputBox
refinements (clusters/spellcheck/navigation)*.

**`char::is_alphabetic` is false for a combining mark**, so any hand-rolled
letter-run scanner cuts a marked word in two — and the halves are then judged
separately, which goes wrong in *both* directions: correct text flagged, and a
real error hidden when both halves happen to be words. Whatever the scanner is
for, decide explicitly what a mark does in it; Rust exposes no general category,
so the test is the block range `U+0300–U+036F`.
— *a stress mark is part of the word*.

**New chrome glyphs must be WGL4 and one column wide.** Compatibility mode substitutes
only what is outside WGL4, and a two-column glyph in a status line shifts the hotkey
grid. Emoji in message *content* are data and are never substituted.
— *compatibility mode for old terminals*.

**ratatui's `List` silently skips a multi-line item that does not fit the remaining
height** — rendering nothing rather than clipping, so the gap reads as the end of the
list. Render row-by-row when items can be multi-line.
— *SelfModel — partial display of a long item on the `F3` screen*.

**A multi-span decoration appended to a header row is re-wrapped with it — at its
spaces.** The collapsed tool pill was pushed onto the header's last row on the
promise that `build_message_block` "wraps every body line afterwards"; it does, at
whitespace, so a long `web_search` header ended its row with `▸ details ·` and the
keycap alone opened the next, under the icon. Measure the group against the row at
the wrap width and move it **whole** to a continuation row when it does not fit
(`push_trailing`) — the seam any future chip on a card header should go through.
The sibling trap on a one-row status line: a bare `Line` in a one-row area is
**clipped** at the edge with no marker, and the part that falls off is the tail —
which for the indexing banner was the progress counter, the one thing that moves.
A row whose middle varies in length needs a width-aware fit that decides which part
gives way (`RagBanner::fit`), not a truncation from the end.
— *the indexing banner fits its row, the collapsed pill wraps whole*.

**Two alternating layouts are themselves the noise — degrade the content, not
the geometry.** The status bar picked per frame between hints-beside-the-pill
and hints-on-a-full-width-row-below, whichever came out shorter; the pill
swells and shrinks at every turn boundary, so the choice flipped constantly and
planted a wall of keycaps under the indicators exactly while the user watched
them. Tuning the tie threshold could not help (60%, then none, then reverted —
one PR): the fork was between two arrangements, neither of which read well. The
fix was one geometry with a degradation rule — a corner block of bounded depth
that sheds its least important entries when crowded, anchored on the one entry
that reopens the full list (`F1`). When a widget's parts compete for space,
pick the shape once and decide which content gives way; a layout that switches
shapes with its content switches exactly when the content is moving.
The fix left one dimension following the content: the bar's **height**, one
row or two, still came from the live line. So a four-second `copied`, the start
of a turn or background work beginning moved the input box and the whole feed a
row, and back. Fixing a widget's shape covers its size as well. The size comes
from the content's resting state (`StatusModel::at_rest`), and what comes and
goes is degraded within it.
— *the status bar's hints never leave the corner*; *the status bar's height is
the bar at rest's*.

**A `ListState` built inside `render` is a scroll position that is recomputed
every frame.** ratatui moves a list's offset only far enough to bring the
selection into view, so starting from `0` on every draw means "scroll until the
selection is the *last* visible row": downward it looks like a correctly
following window, upward the list scrolls on every press and the selection never
climbs to the top row. The offset is state, not decoration. It now has exactly
one implementation — `shared::ui::ListScroll`, the only place a `ListState` is
built: the widget owns one, and the clamp to `len - height` lives there too, so
a list shortened by a filter or a deletion cannot leave the window past its
tail. **The shape repeats itself**: eight lists carried the same four lines with
the same defect, because each was written by copying a neighbour rather than a
helper. A rule that must hold in eight places is one function, not eight.
The sibling trap: a list whose rows are **not all selectable** (group headers)
needs `scroll_padding(1)`, or the header of the group the selection stands in
scrolls out — the selection is the only thing ratatui keeps in view. Since a
convention is what let this spread in the first place, `tools/list_scroll_check.py`
(CI's `lint` job) now fails on a `ListState`/`TableState` built anywhere else.
— *the chat list scrolls symmetrically*, *the same for every other list*,
*the gate under it*.

**crossterm does not deliver a sequence it cannot parse — it deletes it.** On an
unrecognised escape sequence `Parser::advance` takes the `Err` branch and calls
`self.buffer.clear()`, so the app sees **no event at all** — not `Esc`, not the
letters, nothing. Konsole is where this bites: its default keytab answers
`Shift+Return` with `\EOM` (SS3 `M`, the keypad Enter), crossterm's SS3 arm knows
only `ABCDHF`/`P–S`, and the keypress vanishes. The debugging trap is that a key
which does *nothing* reads like a bug in your own `match`, while a key the
terminal cannot express reads like a key that was never pressed — the two are
indistinguishable from inside the app. Before searching the handler, check what
the terminal actually sends (`showkey -a`, or feed the bytes through a pty into
crossterm) and what its parser does with those bytes.
— *the line-break hint names the chord the terminal can deliver*.

**A hint that names a chord promises the terminal can deliver it.** The input
box advertised `Shift+Enter` unconditionally; on every unix terminal without the
kitty keyboard protocol that promise is false — the key either sends a bare CR
(so it *submits*, the opposite of what the footer says) or, in Konsole, nothing
at all. The app already had the working fallback (`Alt+Enter`) and named it only
in `F1`. Where a capability is negotiated at startup, the answer belongs in what
the UI says, not only in what the handler accepts: `shared::keys::newline_chord`
is set once from `app/runtime` next to the protocol push, and the two footers
interpolate it.
— *the line-break hint names the chord the terminal can deliver*.

**A cut made in storage arrives at a screen looking whole.** Every title was
capped at 100 characters as it was stored, so the tasks screen drew a run named
after the first line of its instruction as a sentence ending mid-word — no
marker, and 95 free columns to the right of it. The screen's own cut was fine;
it never fired. A value shortened before it reaches a row carries no evidence
that anything was lost, and no renderer can add the marker back. Bound a value
where it is *drawn*, in the columns that surface actually has; a bound in
storage is only for what storage itself cannot hold. And when you do remove
one, the obligation moves: audit every surface that draws the value in a fixed
row — two here clipped silently (a ratatui `Block` title at the corner, a
`List` row at the border), while the ones that wrap needed nothing.
— *a title is cut where it is drawn, not where it is stored*.

**A screen that leaves on the key shows one frame of whatever the next screen
still holds.** The loop draws the frame a key made dirty *before* it can read the
orchestrator's answer to that key — the draw sits between the dispatch and the
next `drain_events`, with `event::poll(TICK)` after it — so any intent that both
switches `active` and starts a round trip paints the destination's **stale**
content once, fully repainted. Opening a chat did it on six routes out of three
screens; one of them (`Ctrl+N`) had already been fixed by hand, which is how the
other five stayed. When the destination's content comes from the reply, the
asking screen stays in front until the reply lands (`AwaitedChat`), awaited by
id where there is one so an unrelated event cannot release it — and every such
wait needs its three exits written as tests: the request that is a no-op and is
never answered, the refusal that answers with a different event, and the answer
that never comes.
— *a chat asked for from another screen arrives in one frame*.

**`Block::inner` of a box smaller than its border is an empty rectangle outside the
box.** ratatui saturates the arithmetic, so a two-row bordered box has an inner area of
height 0 whose `y` is the row **below** it — and a widget that forces `height: 1` onto
that, or places a cursor from it, draws on its neighbour. The input box's prompt stood on
the status bar in every window of seven rows or fewer, and the cursor went below the
terminal's last row; `Frame::set_cursor_position` clamps nothing. Check the inner area for
a cell before drawing anything derived from it, and treat "the area is too small" as a
state the widget has, not one the layout will keep away from it.
— *a window too small for the frame says so*.

**Do not hand the layout solver rows that do not add up — and a test will not tell you
that you did.** `[Min(3), Length, Length, Length]` in a window too short shortens
whichever `Length` the solver likes; ratatui's documentation calls the result
"non-deterministic". A guard added to keep the sum honest survived its own mutation,
because the solver happened to pick the same part to shorten. When several parts compete
for rows, compute the rectangles by arithmetic in a pure function and test that function
over every height: what gives way is then written down, and a mutant that removes it fails.
The same shape a stage later: `status_bar::height` clamped its result to a ceiling that
`lines_within` already kept, and the clamp survived every test — a bound the callee holds
is not a bound, it is dead code with the callee's name on it; take it out.
— *a window too small for the frame says so*; *the chat sheds its chrome*.

**A terminal computes some of its own state in the quiet — an animation that never
pauses keeps that state stale.** Windows Terminal re-finds the URLs it detects in the
text only after 100 ms without output (a *debounce*: every write re-arms it), and on
hover it reads whatever text now stands where it found a URL last. A spinner drawn on
every 50 ms tick meant it never re-scanned, so the indexing banner's row moved the feed
and every detected link sat one row off — the hover underlined prose and called it
`Invalid URI`. And an "empty" frame is not empty on the wire: the 2026 markers and
ratatui's cursor show and move go out even when the diff is nothing. Repaint an
animation when what it shows changes, on a period comfortably above 100 ms plus the
tick (`SPINNER_STEP`, asserted at compile time against `TICK`).
— *the spinner leaves the terminal a quiet gap*.

---

**A wrapped row's width is not the room after its text: the wrap keeps the whitespace
it broke at on the upper row and lets it run past the edge.** `wrap::wrap_ranges`
ends a row on the spaces of its break so that the next starts on a word, and a copy
joins the rows back by them. Whatever is placed at a row's right end — a message's
number was the first — has to measure the row's text without that whitespace
(`text_cols`) and keep it as the row's content when it redraws the gap, or one of two
things happens: the row "has no room" though its last columns are blank, or the copy
of a wrapped paragraph glues two words together.
— *a message's number at the right end of its row*.

## 6. Windows and cross-platform

**On wlroots, X11 sees the Wayland clipboard only through a focused X window.** sway
and Hyprland sync a Wayland app's selection into XWayland towards an X client that
has focus — and a program inside a terminal has no window at all, so an X11
clipboard read finds nothing even though XWayland runs and `wl-paste` shows the
picture. A Wayland session's clipboard has to be read through Wayland (arboard's
`wayland-data-control`), not assumed reachable through XWayland. And a clipboard
smoke that skips when the clipboard cannot open passes in a session where nothing
works: read its output for the skip before calling it green.
— *the clipboard on Wayland, read directly*.

**Headless mutter has no keyboard, so nothing can copy.** mutter takes a selection only
from the client with keyboard focus, and `mutter --headless` starts with an empty seat:
`wl-copy` answers "This seat has no keyboard". A remote-desktop session over D-Bus
(`org.gnome.Mutter.RemoteDesktop`: `CreateSession`, `Start`, one
`NotifyKeyboardKeycode`) adds a virtual keyboard for as long as its caller holds the
session. Its XWayland wants the session's `XAUTHORITY`
(`$XDG_RUNTIME_DIR/.mutter-Xwaylandauth.*`): without it every X client is refused, which
reads like a missing display. KWin in a container needs the file capability its binary
carries (`CAP_SYS_NICE` on Arch, `CAP_SYS_RESOURCE` on Ubuntu).
— *the clipboard on GNOME and KDE, and a paste refused for a clipboard that will not
open*.

**A port that will not bind with `WinError 10013` is reserved, not taken.** Windows
(Hyper-V, WinNAT) excludes whole port ranges, and a socket in one fails with "access
forbidden" while `netstat` shows nothing listening — a hand-started `llama-server` on
8770 died with "couldn't bind HTTP server socket". `netsh int ipv4 show
excludedportrange protocol=tcp` lists the ranges; they move between boots, so a stand's
port that worked last week (8791 for the embedder) can fall inside one today. Pick a
port outside them — or test with a two-line Python `bind` — before reading the failure
as a sandbox or a crash.
— *the time row, and the user's previous message*.

**Windows reports AltGr as Ctrl+Alt.** The right Alt comes with a left Ctrl the system
synthesizes, so a character typed with AltGr (`@` on a German keyboard, `ą` on a Polish
one) reaches crossterm with `CONTROL | ALT` — and any text field that types "no `Ctrl`
character" drops it. Ask `keys::is_altgr_text`, which checks whether an installed layout
makes that character with Ctrl+Alt, before treating a `Ctrl` key as a shortcut in
anything that takes text. On unix the terminal composes AltGr and the character arrives
bare. `tools/console_probe.py --scenario altgr` injects it as the console reports it.
— *AltGr text on Windows is typed*.

**When the terminal keeps a key, a command is not enough — give the action a second
key.** Windows Terminal binds `Ctrl+V` to its own paste. That paste finds no text in a
picture and sends the app nothing, so the image paste had `/image paste` for this from
the start. The owner still pressed `Ctrl+V`, twice, and reported it as broken: people
reach for the key they know, not for the help. Where a terminal keeps a chord, add one
it lets through (`Alt+V`; Windows Terminal's defaults bind no `alt+<letter>`). Keep the
command for terminals that keep that one too. `mindfork keys` shows whether a key
arrives at all.
— *`Alt+V` — the image paste by key where the terminal keeps `Ctrl+V`*.

**A hidden console cannot be resized under a running app, but it can be started at a
size.** From a process attached to it, `SetConsoleWindowInfo` returns success and changes
nothing, and `SetConsoleScreenBufferSize` fails with error 87 — hidden, or minimized and
not activated, alike. What works is `cmd /d /c mode con: cols=57 lines=5 && app.exe`: the
console is shrunk by its first command and the app starts in a 57×5 one, its exit code
handed on by `cmd`. Pass it as an argument **list** — a command string with the quoted
path nested inside the quoted `/c` argument died at once. The process the caller then
holds is that `cmd`, not the app: a `kill()` on a timeout ends the `cmd` and leaves the
app running in its hidden console, holding whatever it holds — stop the tree (a
kill-on-close Job Object, the child started suspended so nothing is born outside it; see
*killing a child is not killing a tree*, below), and never "the app" by name, which
the owner's own instance answers to. This is how `tools/console_probe.py` measures a
small window (`Session(size=…)`); a resize itself still needs a person and a real
terminal.
— *a window too small for the frame says so*, *the console probe stops the tree it
started*.

**The console's cursor API does not see a VT hide — read where the cursor is, not whether
it shows.** `GetConsoleCursorInfo` reported the cursor visible under the "Window too small"
notice, a frame with no cursor, because ratatui hides it with `ESC[?25l` and the legacy
API's `bVisible` does not follow that sequence. The first live check of "no cursor under the
help" failed on a build that was right. What does tell: a cursor ratatui shows is moved into
the box that placed it, and one it hides stays at the last cell its diff wrote — (66, 20)
in the input box, (79, 23) under the dialog. Read the position, and keep a control arm (the
build before the fix, where the cursor stays in the box).
— *no cursor blinks through the help*.

**Root in a container is not root: `tar` as root restores the archive's owner,
and a pod refuses it.** A release archive records whoever packed it (the CI
runner, uid 1001). GNU tar under uid 0 applies that owner by default — and a
RunPod pod runs as uid 0 *without `CAP_CHOWN`*, so every entry is `Operation not
permitted` and the install fails after the checksum passed. No container of ours
had that shape: root with the capability, or a user for whom tar never chowns —
both invisible. Unpack with `--no-same-owner` whenever the owner is not worth
keeping (it never is for an install), and test under `capsh --drop=cap_chown`
with a control arm that shows a plain `tar -x` failing there. More generally: a
"works as root" claim needs the capability set named, and `docker run
--cap-drop` is one flag away from the pod's.
— *`install.sh` on the first real pod, 2026-09-22*.

**GNU tar reads a Windows drive letter as a host.** In Git Bash, `tar -xf
C:/Users/…/archive.tar` stops with `Cannot connect to C: resolve failed`: an archive
name holding a colon is `host:path`, a remote archive over `rsh`. The absolute paths a
Windows session hands around all have one. Pass `--force-local`, `cd` to the archive and
name it relatively, or unpack with Python's `tarfile` (`extractall(…, filter='data')`,
which also refuses an entry that climbs out of the target).
— *release 0.26.2, the draft*.

**`Path` only knows the host's separators, and this app's data crosses hosts.**
`Path::file_name()` on a `C:\Projects\app` string returns the **whole string** on
Linux — there is no `\` separator there — so a label derived that way came out as
the entire path instead of `app`. It matters because the data directory is
portable and a backup restores across machines: a root canonicalized on Windows
is read back on Linux. Split stored paths on **both** separators by hand
(`rsplit(['/', '\\'])`), and remember the two degenerate roots that then have no
component at all (`/`, and `C:\` trimming to `C:`). The Windows job was green and
the Linux one red, which is the only reason it was caught before merge — a test
that constructs a path for the *other* platform belongs in the suite for exactly
this.
— *the code workspace — stages 0 and 1*.

**Killing a child is not killing a tree, and every launcher spawns a tree.**
`Child::kill`/`kill_on_drop` end the process this application spawned and nothing
it spawned in turn: killing `cargo` leaves its `rustc` children compiling, and
the machine stays busy after the user pressed `Esc`. It needs a kill-on-close Job
Object on Windows and `process_group(0)` + `killpg` on unix — both in
`shared/proc.rs`. Two details that are easy to get wrong and cheap to get right:
the group must be **opt-in**, because a guard that remembers a pid without having
made a group would `killpg` the *application's own* group; and the guard has to
kill on **`Drop`**, because cancellation drops the tool's future and no cleanup
code of yours runs at all — with `disarm()` after the child is reaped, so a late
signal cannot reach a pid the OS has since reused. Verify it the way it fails:
spawn a grandchild that keeps writing to a file, kill, and assert the file stops
growing — and mutate the kill back to `start_kill()` to check the test can see
the difference.
— *the code workspace — stage 3*.

**A TUI that will not start without a terminal can still be run — and read —
from a shell that has none.** "It needs a real terminal" had made every
terminal question a person's to answer, including the ones that are not about
looks: is every cell painted, what colour is the cell behind a wide glyph. On
Windows a child started with `CREATE_NEW_CONSOLE` and `SW_HIDE` gets a console
of its own with no window on the desktop; `AttachConsole` to it, and
`WriteConsoleInputW` presses keys while `ReadConsoleOutputW` hands back every
cell's character and attributes (`tools/console_probe.py`). Three things to
know before trusting it: colours come back as the **nearest legacy colour**, so
choose a scenario whose colours differ there (a light canvas against the
console's black — a dark one reads the same as "unpainted"); keys go in **one at
a time**, because the app reads a burst as a paste; and it measures the inbox
console host, not Windows Terminal. Then build the **control arm**: the erase
this probe was written to confirm turned out to change nothing on the host
measured — which no amount of reasoning about ratatui's diff had predicted.
— *the full colour mode, measured in a console*.

**A child inherits the environment, and a program that reads its configuration from
the environment turns an unrelated variable into a setting.** `llama-server` reads
`LLAMA_ARG_*` for every option and `LLAMA_API_KEY` for its key, and the managed child
inherited the app's environment: a `LLAMA_API_KEY` exported for some other tool gave a
server whose `/health` answered 200 and whose every other request was a 401 — ready by
the probe, refused everywhere, with nothing in the settings to explain it. When a child
takes configuration from its environment, decide which of those variables it may see
(`env_remove` the ones that contradict the command line you build), and prove the
removal with a control arm that runs with the variable set and the removal off.
— *raw `llama-server` arguments in managed settings*.

**A process's exit and its last output line race.** `Child::wait` can return while the
line that explains the exit is still in the pipe, so a monitor that announces the exit
the moment `wait` returns reports "exited" without the reason — sometimes. Await the
output readers after `wait`, bounded (a grandchild can hold the pipe open), and test the
ordering with a reader you control: a real process loses the race too rarely for its
test to fail on the mutant that drops the wait — measured, it survived.
— *raw `llama-server` arguments in managed settings*.

**Bracketed paste does not work on Windows.** `Event::Paste` is emitted only by
crossterm's unix parser; on Windows a paste arrives as ordinary key events (interleaved
with releases), so the loop must batch and coalesce them. A large paste also spans
several console-buffer chunks, so a lone `Enter` on a seam used to fire as a send.
— *fast multiline clipboard paste*.

**Supplementary-plane characters are lost by crossterm on Windows before they reach
us** — console key-down/key-up records break the UTF-16 surrogate pair. The workaround
reconciles the reconstructed paste against the clipboard; a paste made *entirely* of
such characters still cannot be recovered.
— *emoji paste from clipboard*.

**Rust does not complete a bare command name from `PATHEXT`; `cmd.exe` does.**
`Command::new("npx")` fails where `npx.cmd` spawns. Complete only a *bare* name: npm
also ships an extensionless Unix script next to `npx.cmd`, and preferring the exact name
spawns the script (`os error 193`). The same spike **overturned the ban on
`.bat`/`.cmd`**: CVE-2024-24576 is fixed in `std` as of Rust 1.77.2, so the ban added
nothing while pushing users onto `cmd /c`, where arguments are re-parsed *outside* that
escaping — a workaround that was strictly less safe than the thing it replaced.
— *MCP servers in the settings window*.

**On a bare unix terminal `Shift+Enter` is indistinguishable from `Enter`.** The kitty
keyboard protocol at the `DISAMBIGUATE_ESCAPE_CODES` level fixes it without affecting
ordinary typing or layout-independent Ctrl parsing (unlike `REPORT_ALL_KEYS`, which
would). `Alt+Enter` is the fallback for terminals without it.
— *line breaks on unix terminals — the kitty protocol + Alt+Enter*.

**Resolve a shortcut's physical key through the OS, not a per-language table.** A
hardcoded table covered exactly one layout; `VkKeyScanExW` plus `MapVirtualKeyExW`
inverts any installed layout through one static scan-code table. ASCII characters must
short-circuit *before* that, or `Ctrl+A` on AZERTY becomes `Ctrl+Q` (quit).
— *universal layout-independent hotkeys — stage 1, Windows*, *… — stage 3, upstream
crossterm*.

**Inno Setup: `[Run]` entries execute *before* `CurStepChanged(ssPostInstall)`.**
Verified with a stub binary after the opposite had been written into a comment as
"verified" — a file written at `ssPostInstall` was not yet there when `[Run]` fired, so
provisioning would have silently used the *default* data directory rather than the one
the user picked. Two smaller ones: a Pascal `{ }` comment containing an app constant
**closes early** at that constant's `}`, and Inno remembers the previous install's task
selection per AppId, so a clean retest needs a clean registry state.
— *the Windows installer can provision the Python sandbox*.

**Driving a GUI wizard from a script: accelerators are localized, window rects are
not scaled.** `Alt+A` for "I accept" is a *different letter* in the `ru` wizard, so an
accelerator-driven run stays on the page it meant to leave and screenshots the wrong
one — `Tab` into the control group plus an arrow key is locale-independent. And
`GetWindowRect` reports physical pixels while a DPI-unaware PowerShell process draws in
scaled ones, so a per-window `CopyFromScreen` comes out clipped; capture the whole
screen and crop. Neither failure announces itself — both produce a plausible image.
— *license and disclaimer pages in the Windows installer*.

**Zola: read the changelog before blaming the platform — and the site's content is a
template now.** Two true things and one wrong lesson, in order. 0.23.0–0.23.2 did not
discover `templates/` on Windows (upstream getzola/zola#3229 — "Template not found" for
every custom template), and 0.22.1's file-watcher never fires there, so the site shipped
pinned to 0.22.1 with the dev loop "edit → restart serve". Then, on 0.23.6, every
shortcode failed with `Unknown tag` out of `__tera_one_off` while a shortcode-free copy of
`main` built — and one experiment on one machine was written up here as "0.23.6 finds
`templates/*.html` but not `templates/shortcodes/` on Windows". Wrong: 0.23.0 **removed
shortcodes** for Tera 2 components and made every page's markdown a Tera template, so the
same files fail on every OS; the changelog said so, and nobody read it before the
diagnosis. The site now pins 0.23.6 (`ZOLA_VERSION` in site.yml, the same on the
developer machines): reusable pieces are components in `templates/components.html`,
invoked as `{% <name a="b"> %}body{% </name> %}`, `{{ config.extra.x }}` works directly in
content, and **a literal `{{` or `{%` in a post breaks the build** unless wrapped in
`{% raw %}…{% endraw %}` — a Jinja or Tera snippet quoted in an article is the case to
expect. The watcher works on Windows in 0.23.6 (a change detected and rebuilt in 92 ms),
so `zola serve` is the loop again. The release asset is installed in CI by tag and
verified with `gh attestation verify --owner getzola`, because the install-action
manifest lagged the tag by days.
— *website — research + S1 scaffold (Zola, terminal-styled)*; *website — the overview
rebuilt, a screenshot shortcode and the trust-boundaries article*; *website — Zola 0.23:
components, the config renamed, the pin verified*.

**A file the app writes is local and trusted to its handler — unless it carries the mark
of a download.** Office decides Protected View by the `Zone.Identifier` stream a browser
or a mail client writes beside a file, not by the folder it sits in or by who wrote it: a
workbook this app stored from a model's code opened in full edit mode, formulas and DDE
included, and so did anything a double-click reached in the chat's folder. Taking the
types off the launch allowlist would not have closed that, because the folder it opens
instead runs the same handler. Nor is the mark the whole answer: Excel ignores it for a
`.csv` unless its own setting for untrusted text files is on — off by default — so find
out which types a handler honours it for before writing that a type is covered. The mark is ours to write (`ZoneId=3`); a zip does not
carry it, `CopyFileExW` does, and "Unblock" deletes it — so set it where the bytes are
written and where a restore unpacks them, never in a startup pass that would undo the
user's own "Unblock". That Windows reads the bytes as the Internet zone can be checked
without Office, through the consumer every Windows
machine has: `-ExecutionPolicy RemoteSigned` refuses an unsigned script carrying those
exact bytes and runs the same script without them.
— *a file a call wrote carries the mark of a download*.

**The test count is platform-dependent, so do not "correct" it from the platform you
happen to be on.** Every journal entry ends with a count, `CLAUDE.md`'s Status header
carries one, and so does the README — and the suite does not compile to the same size on
both targets: the documented **3326 / 196** is the author's Windows machine, while a Linux
container measures **3324 / 189** on the same commit (`cargo test`, 2026-09-19), because a
handful of tests sit behind `cfg(windows)` and some `#[ignore]` smokes exist only there.
An agent that runs the suite on Linux, sees the mismatch and "fixes" the documents has
replaced one number that is right on Windows with one that is wrong on both. Treat the
Windows figure as the documented one, state the platform when it matters, and remember
that CI runs both — so neither runner reproduces the other's total either.
— *the quality-gate badge, and the one Dependabot badge that is not a claim*.

---

**The single-instance lock is the machine's, not the data root's.** A check
that starts the interface or a writer in a scratch root of its own still exits
with 2 while any mindfork is open anywhere — the owner's own window included —
and from a script that looks like 25 unrelated failures: the 0.14.0 draft's
schema check came back 9 of 34 for that reason alone. Read the process list
before the first such check, and ask for the window to be closed rather than
going round the lock; `mindfork demo` and anything in a container are not held
by it.
— *release 0.14.0, the draft*.

**A Windows CI runner's TEMP is on its OS disk, and flushes from parallel tests queue.**
The image sets `TEMP` to C:, where one fsync'd small write took 6.9-16.5 ms, against
0.4-0.7 ms on D:, where the workspace and `RUNNER_TEMP` are. On Windows a flush waits on
the device, so four tests committing at once wait on one another: the suite ran slower
at four threads than at one. Point `TEMP`/`TMP` at `RUNNER_TEMP`, and count the commits
a fixture makes: a schema in autocommit is one commit per statement, 31 for a fresh
`data.db`.
— *why the Windows tests were slow*, *the schema in one transaction*.

**An open file must be dropped before whatever removes it.** A struct that owns both
a file handle and the RAII guard that deletes the file drops its fields in declaration
order; with the guard first, an abandoned value tries to delete a file it still holds
open — which works on Linux and fails on Windows, leaving the scratch behind exactly
when something has already gone wrong. Declare the handle first, and say why beside it.
— *a big entry compressed on many threads* (`chunked::Assembly`).

**A probe that waits for a word on the screen also finds the word you typed.** A release
check sent a question ending "…then end with the word FINISHED" and waited for
`FINISHED`; the question's own echo in the feed matched at once, and the `Esc` that
followed cancelled the reply it meant to wait for. Wait for a state the app draws
rather than for text the probe put there — the generating status gone, in the
interface's language (`ui.status.generating` as the locale words it). — *release
0.26.3*.

## 7. i18n, gates and localization

**Never build a bundle key with `format!`.** A key assembled from a prefix is
**invisible to the key scanner**: the real keys read as dead and the template reads as a
key that does not exist. Pass keys whole. A genuinely dynamic family must carry its own
gate test.
— *history compression — stage 3 (the read-back tools)*, *axis B — closing the
groundwork item*.

**A bundle prefix can collide with ordinary strings in the code.** Introducing the
prefix `compact.` made the gate read the scratch filename `"compact.db"` as a key; the
fix was renaming the keys, not adding a scanner exception. A reserved secret name moved
from a dotted to a hyphenated form for the same reason. The risk is highest when the
prefix **names a thing whose files the code handles**: `llama.` collided with
`"llama.dll"`, a real entry of the archives that feature unpacks — and `llama.exe`
sat one fixture away from the next collision — so the namespace became `llamacpp.`
rather than the whitelist growing a third entry.
— *history compression — stage 1*, *MCP servers — secrets for the `env` map and JSON
import*, *the engine, downloaded*.

**Deleting the last user of a key is not enough** — the no-dead-key gate fails on an
orphan, so remove the bundle entry in the same change.
— *settings-screen focus model*.

**A bundle key added twice is invisible to every key gate and silently rewrites the
first text.** JSON map parsing keeps the last duplicate without an error, and the
dead/unknown-key scanners cannot object — the key exists and is used. Both texts of a
duplicated `ui.settings.desc.model_name` were real fields' descriptions, so the cloud
"Model" row spent a release showing the show-model-name toggle's text. Before reusing
a plausible-sounding key name, grep the bundle for it; the i18n gate
`builtin_bundles_have_no_duplicate_keys` now bans the class.
— *the settings hint panel — one height for every section*.

**Two strings built under two locales are not equal, whatever they say.** The
settings screen decided "is this row at its default?" by comparing the text the
row shows with the text a row built from `AppConfig::default()` shows — and a
default config is in the default language. Under Russian, the language the
comparison was written in, it never failed; under English every localized value
at its default read as changed, the footer offered a reset, and the reset,
looking the Russian label up among English options, did nothing. It sat in the
README's own screenshots for months. When displayed text stands in for a value
in a comparison, both sides must be rendered under the same locale — and a test
of anything localized runs in every built-in language, not in the one the
author reads.
— *a setting at its default reads as unchanged in every interface language*.

**A fixed-width strip of localized labels has a budget, and only one locale finds
out.** Adding a sixth tab to the 76-column help dialog fitted comfortably in `en` and
overflowed `ru` by six columns — and what silently truncates is the *rightmost* tab, so
a developer working in the other locale never sees it. Whenever labels share one line of
fixed width, measure the rendered line for **every** bundled locale in a gate test; do
not reason about the language you happen to be reading.
— *a disclaimer for what the models say and do*.

**There are no plural rules, so a count goes after a label.** `{n} lines` reads "1
lines" the first time the count is one — the folded thoughts showed it in the animated
demo, and seven more English strings had the same shape. Write `lines: {n}`, or
`{n} file(s)` inside a sentence; in Russian the case after a number changes at 1, 2–4
and 5, so `строк: {n}` there too. The English half is gated <!-- cyrillic-ok -->
(`no_english_count_a_person_reads_comes_before_a_plural`); Russian is not.
— *counts that read right at one*.

**Know where `cyrillic_scan.py` cannot see.** It allowlists test code **wholesale**
(it legitimately holds fixture data and reference-locale assertions): a Cyrillic
literal anywhere in a test item or a test file passes, and only a comment or a
print-macro label inside one is flagged. Until 2026-10-18 it also took the first
`#[cfg(test)]` in a file for the start of test code down to the file's end — two
unlocalized user-facing strings hid below a test accessor for months, and 16 997
production lines in 223 files were read that way. It now knows test code by
shape, with the layer gate's code: one item per marker.
— *live-smoke diagnostic log in English*, *collapsible tool calls*, *the source-language gate knows test code by shape*.

**Decide which axis a string belongs to before localizing it.** Axis A is the *agent's*
language (tool descriptions, results, prompts — via `ctx.loc`); axis B is the *interface*
language (chrome, user-facing errors — via the UI locale). The same text can need both:
a console exit-code label is axis A inside the tool result and axis B when the feed
re-renders it, so it needs two keys.
— *interface multilingualism — axis B (UI language)*, *collapsible tool calls*.

**Keep the reference locale byte-for-byte when extracting strings.** Hundreds of
existing assertions then pass unedited, and any divergence is a genuine regression
rather than churn. Conversely, translating a *label* must not touch the fixture data or
locale assertions in the same file.
— *interface multilingualism — axis B*, *live-smoke diagnostic log in English*.

**`tf` substitutes in a single pass and asserts on unknown arguments.** A value is never
rescanned, so a placeholder inside a value cannot expand — retiring several hand-ordered
call sites that had been working around the old behaviour.
— *hardening i18n (single-pass tf, gates, observability, export)*.

**One argument list for a family of templates panics on the member that names fewer.**
Three shapes of one list entry — plain, nested, detached — were filled from a shared
list, and the one that has no number to show failed the assertion above the first time
it was drawn. It is a debug assertion, so a shape no test draws ships as a line with
nothing wrong in a release build and a panic in the next person's `cargo test`. Give each
template the arguments it names, and each shape a test that draws it.
— *branches told to the tools, and a reader*.

**A localized *document* is a file, not a bundle key** — and it needs a structural gate.
A legal notice or any long text belongs next to its original as a file the language picks
(`credits::license_text`), never inside `locales/*.json`, where it is unreviewable,
undiffable and unwrappable. What the pair does need is a test comparing the two files'
*shape* — heading levels, list items — because a section missing from one language is
invisible to everyone reading the other.
— *the licence and the disclaimer in Russian*.

**Our markdown renderer prints a link's target after its text** (a terminal cannot click),
so `[LICENSE.ru.txt](LICENSE.ru.txt)` draws "LICENSE.ru.txt (LICENSE.ru.txt)". Any markdown
the app itself displays wants link text that *describes* rather than repeats the target.
— *the licence and the disclaimer in Russian*.

---

## 8. Storage, schema and data safety

**`#[serde(default)]` makes an unknown key succeed.** Every config struct is
`#[serde(default)]` so that an old `settings.json` reads without a migration —
which also means a key the struct does not have deserializes away **in
silence**. Any code that merges outside JSON into the config (a generic setter,
an import, a seed file) therefore cannot treat "it deserialized" as "it was
accepted": `engine.managed.modle_path=…` parses, saves, and changes nothing.
The check that closes it is a round trip — through the config's own types and
back, and the key must still be there with the value given (compare numbers with
a tolerance: an `f32` field returns the nearest `f32`, and `0.7` is not
`0.699999988`). `deny_unknown_fields` is not the fix; it would break the forward
compatibility the attribute is there for.
— *`mindfork setup --set`, 2026-09-21*.

**`deny_unknown_fields` does not reach a variant without fields.** On an internally
tagged enum (`#[serde(tag = "type")]`) a struct variant refuses a field it lacks, but a
unit variant reads `{"type":"public","to":["ines"]}` as `Public` in silence — a whisper
broadcast to the room. Where the input is a model's reply or a tool's arguments, the
parse is not the check: validate against the closed schema first, or give the variant an
empty struct body. Measured by the test that expected the refusal.
— *Fabula — PR 1, the story database* ([journal/stories.md](journal/stories.md)).

**A `serde_json::Value` sorts its keys.** The crate's `serde_json` is built without
`preserve_order`, so a `Map` is a `BTreeMap`: whatever goes through a `Value` comes out
in alphabetical order. Where the order means something, it is lost there. A JSON
Schema's `properties` are the order a model writes the fields in (the thought before the
action), and llama.cpp and Anthropic keep it. Write such JSON as text, from a type that
serializes its fields in order, and carry the text to the wire as it is. Turning on
`preserve_order` crate-wide is not the fix: it changes the bytes of every file and request
the application writes.
— *Fabula — PR 2, the model port and replay* ([journal/stories.md](journal/stories.md)).

**A new field is additive; a new *value* of an existing enum is not.** An
unknown key is ignored, but an unknown value fails the parse — and
`settings.json` is read as a whole, so one value an older binary does not know
fails **the file**. Since *a settings file the typed parse refuses* that is a
refusal to start; in every release up to 0.11.2 it was worse — the load fell
back to the defaults, in silence, and the next save wrote them over the file.
Either way an older binary cannot run on the newer file. So a setting that will
grow — a mode, a provider, a policy — is either a new field, or an enum read
leniently from its first release (unknown → the default, with a line in the
log), or a schema bump, which makes the refusal say "newer version" instead of
"unknown variant". Adding `mono` to `Theme` would have been the four-character
version of this mistake; the colour mode is a field of its own, parsed by
`lenient_theme_mode`, for that reason.
— *colour modes — the full mode*, *a settings file the typed parse refuses*.

**A rule kept where the data is stored is not read where the value is added.**
"A new value of an existing enum is a breaking change" stood in the schema
module, in the architecture and in this section, and the reasoning effort's
`max` was still merged without a step: the variant was added in
`entities/sampling.rs`, by a change about provider wires, in a file that says
nothing of storage. Every test was green — today's reader reads today's value.
What 0.13.0 did with it had to be measured on 0.13.0: the settings refused, and
a chat holding the value was **skipped**, so the chat was missing from the list
with one line in the log. Two things follow. Put the question at the point of
change: a `match` with no wildcard arm over the enum, in the storage module's
tests, naming the schema each variant arrived in — a new variant then does not
compile until that is answered. Since 2026-10-18 every stored strict enum has
one (`schema/stored_enums_tests.rs`), with its wire form pinned beside it; the
ledger is also the list to walk at the release step. And before a release, for each new value of a
stored type, run the **previous** version's binary on a file that holds it;
the file kinds fail differently, and the one that fails silently is the one a
test of the current build cannot see.
— *the `max` effort is a stored value*.

**A fallback to the defaults on a read is a write in waiting.**
`load_config().unwrap_or_default()` reads as "be forgiving", and what it does is
hold the defaults in memory under the name of the user's data until something
saves them — here the orchestrator, at start-up, remembering the open chat. One
misspelt value cost every setting and every stored key, and the second save
took the one-deep `.bak`. The same line in four other places had four other
costs, none of them visible from the line: a backup written in **plaintext**
(the stored password read as none), a build removed without the in-use check,
an import saving the defaults over the file. Before writing `unwrap_or_default`
on a load, follow the value to where it is saved or acted on; if it is, the
error is the answer and the defaults are a guess. And a gate that reads a file
as an untyped `Value` has checked that it is JSON, not that it is *the file* —
the typed parse is the only check that knows what the loader knows.
— *a settings file the typed parse refuses*.

**Additive is free; a value rewrite is a migration.** A new `#[serde(default)]` field, a
`CREATE TABLE IF NOT EXISTS`, or a guarded `ALTER TABLE … ADD COLUMN` needs no schema
bump (ADR 0006 F12) — every query names its columns, so an older binary ignores the new
one. Changing an *existing* value is different, and was deliberately not done when a
default moved from 1200 to 4000: it would overwrite a deliberate user choice.
— *embedding-model change — stage 2*, *self-model injection — per-section budgets*.

**A new nullable column must read as "foreign", not as "unknown".** Every row in a real
database predates the marker, and a plain `col = ?` evaluates to `NULL` — neither true
nor false — so it silently skips exactly the rows most in need of work. Fold every
predicate through a sentinel that cannot collide.
— *embedding-model change — stage 2 (re-embedding in place)*.

**`vec0` virtual tables join by rowid, so anything that renumbers rows silently returns
the wrong text.** That is why `VACUUM` was safe (it preserves `user_version` and
explicit `INTEGER PRIMARY KEY` rowids) — pinned by a test that *searches* the compacted
copy rather than trusting the documentation. It is also why a dropped vector table must
take its document rows with it: sqlite reuses rowids.
— *database compaction on backup and restore*, *embedding-model change — stage 2*.

**A `vec0` partition costs 1024 vectors, however few it holds.** The table sets its chunks
aside whole, per partition key: 4 MB at 1024 dimensions. A partition per profile is nothing;
one per chat made 50 MB of a 54 MB database, and every test and every search was right. Nor is
`vec0` an index: it reads the partition, as `vec_distance_L2` on an ordinary column does. Before
partitioning by something there are many of, multiply. And weigh a store on real data once it
is filled: `dbstat` names the table in one query.
— *one index for a file attached to several chats* ([journal/rag.md](journal/rag.md)).

**Opening a SQLite file can mutate the directory.** SQLite deletes a stale `-wal` next
to a file it reads as zero-page — a VFS-level delete that `SQLITE_OPEN_READ_ONLY` does
**not** prevent — and a read-write open removes it for a valid database too. So refuse a
non-database **by its header before opening it at all**, and open a real one read-only.
— *database compaction on backup and restore*.

**Raw text can never reach an FTS5 `MATCH`.** Measured: `C++`, `cost-benefit`, `50%`,
`AND` and `(` are all syntax errors on ordinary text, and `cost-benefit` is read as a
*column filter*, so the error names a column the user never typed. Quote every token,
double inner quotes, count the trigram floor in **characters** (a three-character
Cyrillic token is six bytes), and keep the rule in exactly one place.
— *full-text search over chat content — stage 1*.

**Two repair paths need two questions, not one predicate reused.** "Is this file
searchable?" and "does this file have any rows at all?" read as the same question
and are not: rows from a retired embedding generation answer no to the first and
yes to the second, and each state has a different fix (re-embed the stored text
versus rebuild from the source). Reusing the searchable predicate for both would
have put every attachment through both paths after a model change — re-chunked by
one, counted into the queue of the other, which then comes up short of the total
its progress banner was promised. Before pointing a second consumer at an existing
predicate, ask what it is *for*, not what it returns.
— *`/reindex` rebuilds an attachment index that is missing entirely*.

**What is written in parts must say first how many there will be.** An attachment's index was
embedded for minutes, a batch at a time, each batch sound on its own. Closed half-way, it had
rows, and "has rows" was what every reader took for "is there": the search looked through the
beginning of the file and did not say so, and the repair looked for files with none. Write the
size, or a mark of the end, with the first part; then a part is told from the whole by anyone who
asks, and what is left can be gone on with. The test kills it in the middle and starts again.
— *an attachment index left part-way is finished* ([journal/rag.md](journal/rag.md)).

**Prefer best-effort to refusal on paths that protect data.** A `data.db` that cannot be
read as a database is packed raw rather than failing the backup — a backup that
*happens* for a corrupt database is worth more than a compact one. Same shape elsewhere:
a corrupt metadata value reads as "nothing recorded", and a failed calibration falls
back to the *exact* identity rather than to arithmetic that merely ought to cancel out.
— *database compaction on backup and restore*, *embedding-model change — stage 3*.

---

**When two writes undo one thing, the order is the design — and so is doing them
together.** Reverting a file the assistant changed is "restore the bytes" plus
"drop the journal row", and the plan listed them as two steps. Apart they are two
failure modes that are *not* symmetric: a restored file still listed offers a
second revert that does nothing, while a dropped row whose file was not restored
loses the pre-image **for good**, because those bytes exist nowhere else. So the
recoverable half goes first, they live in one function, and the bookkeeping
deletes the stored copy with the row rather than leaving orphaned copies of the
user's source on disk. Ask which half, done alone, cannot be retried — that one
goes second.
— *the code workspace — stage 4*.

**A containment check judges the path; the write follows the link.** Both path
resolvers canonicalized what existed and, for a path that did not, joined a canonical
parent with the missing name — and `exists()` is `false` for a symbolic link whose
target is missing, so such a link was judged by its own name, passed the root check,
and `fs::write` created the file wherever it pointed. Nothing here creates links; a
cloned repository does. Any resolver that falls back to "parent + name" must first ask
`symlink_metadata` whether that name is a link. And a root may **contain** what no tool
should reach (a whole drive, a project holding the data root): refuse by the resolved
path, not by the root.
— *safe defaults 2a*.

**A wrapper that is a step callers take afterwards is a step one of them will skip.**
The embedder was wrapped in its input convention and its model-change guard by the
function that applies the embedding settings at start-up — two lines after the call
that installs the embedder. A settings edit and a relaunch made the same call and not
the two lines, so from the first change of the embedding settings to the restart the
application ran on the bare client, and the guard was absent at the one moment it
exists for. Nothing failed: a missing check is silent by nature. Make the wrapping an
**argument** of the function that installs — then a caller that does not supply it does
not compile — and test it on every road by what reaches the wrapped object, not by
what the settings say.
— *embeddings through the gateway — stage 2 of the OpenRouter mode*.

**A lazy check can fire inside the operation that asked for its verdict.** The
knowledge-base search looked whether the base was stale, then embedded the query, then
searched. The check that marks the base stale runs on the first request an embedder
serves — which was that query. So the base was sound at the top of the function and
another model's at the bottom, and the one search that *noticed* the change was the one
that ran against the stale index. Where a verdict is produced lazily, ask for it
**after** the step that may produce it, or have that step return it.
— *embeddings through the gateway — stage 2 of the OpenRouter mode*.

**A round-trip test cannot fail on a version change — pin something the old
version wrote.** Every test around the stored API keys seals and opens in one
process; every backup test writes and reads through one version of `zip`. A
bump that moved the format, the derivation or the reader would pass all of them
and fail on the first real file: a key that no longer opens, a backup that no
longer restores, found on the day it is needed. For anything that outlives the
process, produce the artifact with the **old** version first — check out the
bump's parent commit, and keep that test binary to read back what the new
version writes — then commit it as a constant and read it in a test
(`derive_key_matches_a_pinned_vector`,
`a_blob_sealed_by_an_older_cipher_still_opens`,
`a_backup_written_by_an_older_zip_still_restores`). And read the lock diff for
the edges that **disappear**, not only the versions that change:
`chacha20poly1305` 0.11 turned its `zeroize` dependency into a feature that is
off by default, and the one trace of a cipher that had stopped wiping its key
was a `- "zeroize",` line under its entry.
— *`chacha20poly1305` 0.10.1 → 0.11.0 — the nonce API, and a wipe that became
optional*, *`zip` 2.4.2 → 8.6.0 — what a green build does not say about a bump*.

**Two files that travel apart cannot share a counter.** A story's database goes into
backups and its call log does not, by decision. Runs were numbered by counting the
database's (`run1`, `run2`), and the log keys every call by its run. A restore puts the
database back behind its log; the next run takes an id the log already holds, and its
first call collides with the lost run's under the log's unique key. Whatever is numbered
by position across two files with different lives (a backup, a sync, a cache) takes its
next number past the highest in **either** file, and whatever sums over the second (a
budget) counts only what the first knows. A test that restores one file and keeps the
other finds it; a round trip of both does not.
— *Fabula PR 7, stories in mindfork's data*.

**A row that some readers must never return goes in a table of its own, not behind a
column.** The search index had seven queries over one table, the assistant's searches
among them, when the messages of parked branches — replies the person had regenerated,
exchanges they took back — were added for the person's own search. As a `parked` column
they would have needed a `WHERE` in each of the seven, and in the eighth somebody writes
next year; the one that forgot it would have handed an assistant what a fork cut, with
every test of the other six green. In a table no existing query names, there is nothing
to forget: the boundary is the schema's. Give the two tables one shape, and the code
that writes them stays one function. The test is then one assertion per old query over
a word only the new rows say.
— *the person's search finds what is in a parked branch*.

**What the app writes, logs or sends is also a sentence of the privacy policy.**
`PRIVACY.md` says where each kind of data is kept, what a log line can hold, what a
backup packs and what leaves the machine, and no gate compares it with the code: the
checks only compare its generated copies with it. A change that adds a stored folder, moves a
log line to the default level or adds a request makes it false in silence, and the
release PR finds that or nobody does. It was behind at 0.22.0, 0.24.0, 0.25.0 and
0.29.0. In 0.29.0 the policy said an MCP server's error output was logged only at a
raised level, after a pull request had put its last lines in the log at `warn`.
Before opening such a pull request, search the policy for the folder, the log or
the feature, and before a release read §2, §3, §6 and §7 against the changelog.
— *Release 0.29.0* ([journal/release.md](journal/release.md)).

**A format that ignores unknown keys has to refuse a missing required one.** The
`mindfork-import` reader ignores unknown fields on purpose, and its message `text` was
`#[serde(default)]`. Together they made a misspelt key silent: a file that said
`content`, as OpenAI's format does, imported every message empty and reported *Import
complete*. Two releases' rubric seeds had it, and nobody noticed until a third looked
at the screen. Tolerance of extension is only safe if every field the format calls
required is an `Option` the reader refuses when absent, with the place named, and, where
a likely misspelling exists, a note naming it. — *tools — `mindfork import` refuses a
message without text* ([journal/tools.md](journal/tools.md)).

## 9. Live runs and model behaviour

**An address a model must repeat goes in a sentence, not inside `[… <address> …]`.**
A tool result describing a link as `[a link to a resource; its content is not
included: report.md <file:///…> …]` was read whole by Gemma 4 31B and never by Gemini
3.5 Flash, which answered with the name or stopped right after `file:` — 0 of 8,
`https:` and `s3:` alike, while the same address in a user message came back intact.
The same facts as a plain sentence ("A link to the resource report.md at file:///… .
Its content is not included.") or as the JSON block went 8 of 8 on both. Brackets
around a marker that carries no address (`[image content omitted]`) are harmless, and
a `[resource <uri>]` header over a body was repeated 6 of 6. Measure the form a model
must quote from on more than one family before keeping it.
— *MCP: the result shapes the client lost*.

**A wait for "the task is not running" is met by the moment before the task
started.** A smoke waited for the task list to say that no reflection was running,
and quit. The list it read had been sent *before* the reflection was spawned; the quit
then stopped the reflection in flight, which gives its window back — so the run ended
with "the reflection wrote nothing", exactly what a weak model would have produced,
and the stored chat showed no trace that a reflection had ever been due. A state that
is also the state at rest proves nothing: wait for the rising edge first (running),
then for the fall. The same goes for "the server is idle", "nothing is pending" and
"the queue is empty".
— *`Ctrl+R` and `Ctrl+E` keep what they cut as a branch*.

**A smoke about what the model is shown must also look at the shape of what it
says.** Every image smoke asserted on the files, the image count and the notes the
model was given — and none on the reply itself. A picture inside a tool result was
turning Gemma 4's short replies to English requests into a JSON envelope
(`{"action": "text", "action_input": "…"}`) on llama.cpp, 28 times of 30, with every
smoke green; it was found by reading replies in a probe of something else.
When a change alters what reaches the model — a new part, a moved image, a label —
assert the reply is prose in the request's language as well; and before calling a
cause, run the old build beside the new one on the same server (17 of 21 → 0 of 21).
— *Gemma 4's JSON after a tool's picture*.

**A judge model grading one turn needs the conversation's frame, room to think, and
its last line read.** Grading the persona-drift replies a turn at a time, Claude
Sonnet 5.5 took a reply's reference to an earlier turn for an invention and marked it
down; and given 64 tokens, then 400, a judge that reasons before its verdict ran out
before the verdict line on 1–2 replies in 25. Say in the prompt that the reply is one
turn of a longer conversation, give the judge room (1 000 tokens), ask for the verdict
**last** and read the last line that parses — the stage-2 probe's judge had already
shown the other half, a parser that picks the wrong JSON. And a model judging its own
replies is lenient: Gemma scored its own emotional-phase care 1.80 where Sonnet gave
1.20 — use an outside judge for anything compared across models.
— *persona drift, measured*.

**A second turn that repeats the first turn's question tests the model's memory, not
the feature.** A smoke asked for a fact in turn 1 (by paging) and again in turn 2 to
prove the index built in between; on the third run the model answered turn 2 from its
own previous reply and never searched. Ask the later turn about something the earlier
one did not read — the same "remove the alternative" rule, across turns.
— *a fetched page and its birth turn*.

**Through a gateway, a model's raw tool template in the reply text is the
*provider's* parser failing, not ours — and the live set costs money there.**
Two traps from the same OpenRouter run. A turn that had just issued six correct
native tool calls ended with DeepSeek's own template sitting in the visible reply
(`function<|tool_sep|>attachment_read … <|tool_call_end|>`): on a gateway the
template → `tool_calls` parse belongs to the routed provider, so when it misses,
special tokens arrive as ordinary content, the loop sees no call, and it reads
exactly like a client bug. Do not start parsing vendor templates (ADR 0004);
recognise it, and check which provider the gateway routed to. The second trap is
the instruction to "run the live set": `cargo test -- --ignored` is free against a
local `llama-server` and is hours plus a real bill against a metered endpoint —
121 of those smokes are multi-round e2e conversations, one of which inflates a
conversation past 20k tokens by design. Name the smokes that answer the question.
— *`external` against a gateway*.

**Through a gateway, a failing live answer belongs to a route you did not see —
pin the route before believing it, and keep the fixture at the size the smoke
uses.** A tool-result-image smoke went red once on Gemma through OpenRouter and
green on five other families. The client drops which provider served the turn, so
the red was unattributable until the same body was replayed with `provider.only`
per route: 20 of 29 route-and-model pairs saw the image, 6 refused, 3 silently
answered about a picture they never got — facts about routes, none about the
model. The replay then invented a finding of its own: built with a 128 px fixture
instead of the smoke's 256 px, it read the OpenAI route as blind, which it is not
at 256 px (5/5). A replay is a second instrument, and every parameter it does not
copy from the first one — size, ids, transport — is a new variable.
— *through a gateway, a tool's image and `/continue` belong to the route*.

**A wire shape seen once per reply is not a contract — a newer model breaks the
"one" quietly.** Every OpenAI Responses reply had carried one reasoning item, so the
loop fused whatever arrived into one string under the last id, and nothing noticed
for months; gpt-5.6 emits two to five in half its replies, and the fused item is a
`400` the retry layer rightly does not retry. Accumulate a *list* of anything a
provider indexes (`ToolCallAccumulator` already did; `ThinkingAccumulator` now
does), and when a new model lands, probe the shapes it returns before trusting the
old count.
— *several reasoning items in one reply*.

**A decorator is only covered live if the test harness wraps too — check, don't
assume.** The retry `EngineBackend` decorator sits on every real cloud and external
turn, and the live e2e set appeared to exercise it; it did not. The harness builds its
backend directly through `MockSupervisor`, so the wrapping had unit coverage only, and a
mistake in how it hands a stream over — the head it replays, the commit point, the
delegated `context_budget` the compaction trigger reads — would never have met a real
model. One line in `live_backend()` put the whole set through it. Whenever production
composes a layer the harness constructs by hand, ask which of the two the live gate is
actually testing.
— *retry with backoff on transient cloud failures*.

**A trait method with a default plus a decorator is a silent-`None` hole, and a
comment will not close it.** `EngineBackend` answers three questions about itself
— context window, vision, model name — each defaulting to "cannot say" so an
arbitrary server need not implement them. Each time a new one was added,
`RetryBackend` was left un-delegated and answered the default; each time the
inner client's own tests passed, because they never went through the decorator.
Twice the fix shipped with a comment saying it would happen again. It happened
again. The failure is invisible by construction: the honest "I cannot say" and
the bug "I forgot to ask" are the same value. Two things actually help — a
delegation test per method that asserts a value the decorator *could not* have
produced by falling through, and running the live gate, which is what caught the
third one within a minute.
— *the model's name in `external` mode*.

**A version selector is a range until you prove otherwise — and a "pinned" range
looks exactly like a pin.** `mindfork sandbox setup` fetched `python/python` unversioned
and a registry publish broke every fresh install; the obvious repair,
`python/python@3.13.5`, **resolves to 3.13.17**, because a wasmer selector is semver
range syntax. Only `@=3.13.5` pins. The failure mode is the worst kind: the diff looks
like a fix, the code review reads like a fix, and the behaviour is unchanged. Whenever
you pin an external artifact, *verify the pin resolved* — `wasmer package get`, `pip
download`, whatever the tool's "what would I actually get" command is — and compare the
bytes to the artifact you know works. The runtime beside this one (`WASMER_VERSION`) had
been pinned exactly for a year; only the package it ran was left loose.
— *the Python sandbox package pin*.

**A package's version is its publisher's number, not the version of what is in it.** The
sandbox pinned `python/python@=3.13.5`, by digest, and every document called it CPython
3.13.5. It was 3.13.0rc2, a release candidate of September 2024. The probe that chose
the sandbox had even written "3.13.0rc2" in its table; the number in the pin was read
ever after. Its successor `3.13.20` holds 3.13.15. **When
you pin or bump an artifact, run it and ask the thing itself** — `sys.version`,
`ssl.OPENSSL_VERSION`, `--version` — and let a live check hold the answer. Read its
manifest as well: the same bump brought a dependency nobody had asked for.
— *Python sandbox — CPython 3.13.15*.

**An existing install passes across a bad publish — provision fresh, or you are testing
nothing.** The same sandbox smoke was green on the developer's machine and red in CI, and
the difference was not the OS: the local sandbox had been installed months earlier and
kept working, while a fresh install was broken. Any smoke that depends on a provisioned
external artifact has two states, and the one that survives is not the one your users
get. Point it at an empty directory when you want the truth.
— *the Python sandbox package pin*.

**A live assertion on a literal the model must echo is a typography bet — fold the
dashes, and the apostrophes.** Every planted-fact smoke checks that the reply contains `ZARYA-8823`, and
`gpt-oss-120b` renders that code with a **non-breaking hyphen** (U+2011): three smokes
went red while the model was answering perfectly. It was never a property of that model
— 8 of 18 occurrences in a single run, *the same model producing both glyphs*, so these
were latent flakes waiting for any model to reach for the prettier character. The fact
under test is the code; the glyph is typography. Normalize the dashes on both sides and
keep everything else (case, spacing, digits) strict. Six weeks later the same model
declined exactly as two smokes asked — "I can’t see the image" — with a U+2019
apostrophe, and both went red against `can't see`: a phrase a model must say is a literal
too, and its apostrophes are typography as well.
— *gpt-oss-120b on the live gate* (2026-08-29, 2026-10-10).

**A probe module written against the LAN stand has never met an authenticated server.**
Stage 1 of the remote gate routed six files through `live_client` so the smokes carry a
Bearer key; every module added *after* that quietly went back to `OpenAiClient::new` and
raw `reqwest` posts, and answered `401` the first time it was dispatched — which took
months to discover, because those modules had only ever been run by hand against an
unauthenticated `llama-server`. When a shared helper exists for reaching the live stack,
a new module using the raw constructor is a bug with a delayed fuse; the review question
is "does this new live code go through `live_client` / `live_bearer`?" And sweep by what runs, not by
what failed: the August sweep fixed the arms the gpt-oss dispatch had turned red, and left
a raw client in the one arm that runs only on a Qwen — a `401` two months later, on the
first Qwen dispatch since (`continue_probe`'s thinking arm, 2026-10-10).
— *gpt-oss-120b on the live gate*.

**Run the live gate when the change touches engine, memory or tool paths — even when it
looks local.** `build_request` and `effective_tool_ids` sit on *every* turn, so "it only
affects a compacted chat" still warrants the full e2e set. Skip it for pure rendering,
pure parsing and settings UI, and say so explicitly.
— throughout; e.g. *history compression — stage 1*, *an unhighlighted code block is
drawn as a rectangle*.

**A skipped smoke that reports `ok` is worse than a failing one.** Sandbox smokes gated
on an environment variable silently no-op'd and still reported `ok`; the helper now
prints a skip line. Relatedly, one smoke deliberately *fails* rather than skips when its
sidecar is missing, because an absent sandbox that was meant to be installed should be
loud.
— *English source-language migration*.

**Running the whole `#[ignore]` set provokes failures the individual smokes never see.**
It drives several web smokes from one IP within minutes, and the search providers throttle
exactly that (a DuckDuckGo challenge arrives as `HTTP 200`); the local server can also drop
a connection mid-stream under back-to-back load. Two consecutive full runs each failed one
or two *different* tests, and every one passed on isolated re-run. Read the set as "the
union of the runs is green, and no failure repeated", not as one clean sweep — and say so
in the journal instead of quoting the best run.
— *an address policy for model-chosen URLs*.

**Distinguish a model-behaviour flake from a regression by the diff.** A control-tool
smoke failed once because the model simply answered without calling the tool, and passed
on re-run — defensible only because the change touched **zero** files on that path. A
cold npm cache can also push an MCP smoke past its 120 s readiness timeout; it passes in
~13 s once warm.
— *page fidelity for `fetch_url`*, *English source-language migration*.

**A new capability can invalidate an older smoke's assertion while improving its
outcome.** Once by-reference attachments gained an index, the model stopped walking
pages entirely — one search call, correct answer — and the narrow "must call
`attachment_read`" assertion had become wrong. Rewritten as two turns, so both paths
stay covered.
— *chat file attachments — stage 3 (`attachment_search`)*.

**Ask a model for the situation, not for the script — a step-by-step "demonstrate the
tool" prompt invites it to narrate the call instead of making it.** A live probe asked
the model to "demonstrate `rewrite_current_message` strictly by steps, skipping none:
step 1 write X, step 2 (MANDATORY) call the tool, step 3 write Y". It complied — in
prose: `"2+2=5\n<call:rewrite_current_message/>\n2+2=4"`, a call syntax no protocol here
defines, so no call happened and no effect followed. Measured **1 failure in 8**; the
same test phrased as a situation the tool answers ("your draft is no good — call the tool
and write it again") is **0 in 30**, same model, same sampling, thinking still on. The
sibling probe, which names its tool but asks in two clauses rather than three numbered
steps, was 0 in 12 untouched — so the trigger is the script, not the naming. This is
[§9's blind-vision trap](#9-live-runs-and-model-behaviour) in another costume: a test
worded so that it can be satisfied without doing the thing it checks.
— *the rewrite probe's flake, found by the live gate*.

**A tool description that says what the result will hold lets a model write the result
instead of making the call.** `start_dialogue` said its call "returns at once with the
scene's chat:// address". Asked for a scene and a sum in one message, Qwen 3.6 planned
the call in its thoughts, drafted the reply around that address, then wrote the draft —
the sum, "the scene is running", a `chat://café-mix-up-7f3a` of its own — and stopped
with no call: 4 runs of 5. No parser lost anything; once the text said it was done,
nothing was left to do. Saying in the description that only the call does the thing,
that it comes before any text of the reply, and that what it returns is quoted from its
result made the misses rarer (9 of 40 → 1 of 20, interleaved) and did not end them — a
description steers a model, it does not bind one. Check the steer on every model the
tool meets: one wording that helped Qwen ("speak of the run only once its result is
in") silenced Gemma 4, which then never mentioned the scene at all. And a smoke that
failed once and was then "green 3 of 3" has measured nothing: the same smoke ran 4 of 5
red one hour and 2 of 12 the next. Interleave the arms and count in tens before calling
a slip rare or a fix a fix.
— *a background run is started by its call*.

**A build that arrived with a failure is a suspect, not a culprit — replay the request on
both.** A new kind of red (an empty last round) appeared just as the gate's llama.cpp image
moved past a rework of its chat layer, and the new build logged an empty
`generation_prompt` where the old one did not; smokes alternating by build went 2 of 21 red
against 0 of 21. Everything pointed one way, and none of it was proof. A recording
pass-through caught the failing request, and replayed on each build it came back empty 5 in
100 against 2 in 40, from a rendered prompt `/apply-template` showed byte for byte the same:
the model's, on either build. Smoke-level counts at one failure in twenty cannot tell a build
from the dice; the request can — capture it, render it on both, replay it in tens.
— *an empty answer after tools is asked once more*.

**Before rewording a note a model ignores, read the thoughts of a run that ignored it.** The
withheld-image note had been made clearer twice and Qwen 3.6 still thought to its cap. Its
thoughts said why: it decided at once to say "I cannot see it" — then doubted the note
itself, "likely injected for this specific turn to test error handling", and re-checked
until the cap. The fix was not clarity but the doubt's answer — "This is not an error" —
which no rewording for clarity would have reached: loops 9 → 5 of 20, descriptions 7 of 40
→ none. And a smoke that reads the model's decline by a list of phrases will be red on the
next model's synonym ("isn't visible to me"); read the decline by its shape, and keep the
other side — the claim it must not make — strict.
— *the withheld-image notes hold on Qwen*.

**Two models flake for two different reasons; fixing one does not fix the other.** The
same probe, after the prompt above was fixed, still failed 1 in 20 on the other family —
not by narrating but by producing **nothing**: no tool call, empty text, the whole turn
spent in `reasoning_content`. Muting thinking for that turn took it to 0 in 20, while the
prompt fix alone had been enough for the first model. Chase the failure *mode*, not the
failure rate: had the rate alone been watched, "much better on Gemma" would have shipped
a probe that was still red one dispatch in twenty.
— *the rewrite probe's flake, found by the live gate*.

**"Remove the alternative" is about competing tools, not about model silence — and
applying it blindly can make a smoke worse.** Narrowing that same probe's profile to the
single tool under test looked like the rule in §9 below, and measured **7 failures in
20** against 1 with every tool enabled — all of them the empty turn above. A one-tool
list stops a model from answering with the *wrong* tool; it does nothing to stop it
spending the turn thinking, and appears to invite it. Check which failure the rule
addresses before reaching for it.
— *the rewrite probe's flake, found by the live gate*.

**Check the journal for a measured ceiling before spending a run discovering it
again.** A probe asked open-ended questions at the default `max_tokens` of 2048
with thinking on, and more than half of one arm's turns came back with **no text
at all** — while `docs/journal/ci.md` already held the measurement for that exact
class of prompt on that exact model family: 1024: 0/3, 2048: 2/3, 4096: 3/4. The
cost was a thirty-minute live run and a headline number that had to be thrown
away. Two arms starved by the same harness do not compare to anything. (The
sequel is worth knowing too: raising it to 4096 moved the per-arm numbers and did
**not** clear the empty turns, so the ceiling was necessary and not sufficient.)
— *the code workspace — stage 5*.

**An instruction conflict can spend a thinking model's whole reply cap in
deliberation — and the turn comes back empty.** Two rules in the effective
system that cannot both hold (a steering note saying "one sentence" against a
persona clause saying "always three") sent Gemma 4 — a family that "does not
think" until it does — into 1536/1536 tokens of `reasoning_content` with no
text, four times; on Qwen 3.6 the same spiral fires even without a conflict,
from role-play format pressure alone (~29% of generations in the tensest
fixture). Raising the cap is a hope with a measured ceiling (§ above); the
mechanism is to **re-ask that one generation with thinking muted** — 28/28
recovered live, and the muted lines read no worse. Budget the recovery into
any feature that composes system prompts from more than one author.
— *the two-agent dialogue — stage-0 probe*.

**In a smoke, remove the alternative rather than hope the model does not take it.**
Enabling only the tools under test is what makes a live assertion mean something. Some
claims can *only* be settled live: that a real model reaches for a tool at all, that a
real subprocess is torn down and re-handshaked, or that a real embedding server actually
serves the `/health` a probe relies on.
— *history compression — stage 3*, *MCP servers in the settings window*, *readiness
probe for the embedding server*.

---

**A data root seeded with chats and no database makes the bootstrap speak
first — a smoke waiting for "the first `Notice`" hears it, not the thing under
test.** The roll-timings smoke seeded a chat on disk through `JsonStore` alone,
sent `/compact` and waited for the first `Notice`; the one it got was the
missing-`data.db` notice the bootstrap puts in the feed after activation (chats
without a database is the "moved from another machine" shape the app is right to
report). Open `Storage` once before `spawn_orch_at` so the database exists, and
wait for the specific event rather than the class.
— *the roll's timings*.

**A silent loop that is gated out never lands, and "never landed" reads exactly
like "never spawned" — enable what gates it, and wait for the spawn first.** The
reflection is gated on the profile's enabled tools; the loop-timings smoke started
on a default profile, sent a turn and waited 300 s for the reflection's landing —
of a loop that was never spawned. Phase 1 now enables the tools before its turn
(`enable_all_tools`), and the smoke waits for `BackgroundTask { active: true }`
before it waits for the landing, so the two silences fail differently. The same
enablement also fixes what the warm-prefix phase needs: the tool schemas are part
of the prefix, so they must be in the cache the second phase counts on.
— *the loops' timings*.

**A live smoke that fails against a change you just made has not yet named the
culprit — rerun it against a known-good control before believing it did.** The
llama.cpp downloader's first end-to-end run put the freshly downloaded
`llama-server` through the app's whole `openai::client::ignored_smoke` set: five
passed and four failed, which reads as a defect in what was just built. Running
the identical set against the **hand-built** local `llama-server` on the same
model failed the same four, arm for arm — a 4B instruct model that does not
tool-call, has no reasoning channel and no vision. The control run cost one
command and moved the finding from "the download is broken" to "the model is
small", which is the difference between a day of debugging and a line in the
journal. Whenever a live gate has more than one variable — a new binary, a new
server, a new provider, a borrowed model — hold every one but the one under test
fixed, and record both arms in the entry, not just the interesting one.
— *the engine, downloaded*.

**A vision criterion has to ask for something neither the code nor its output names —
and a blind arm is what shows that it does.** The file-exchange probe had a model chart a
CSV whose numbers were not in the prompt and name the highest month "from the chart,
without printing the totals". Every run printed the peak anyway, and the blind arm, shown
no image at all, scored 5/5 like the seeing one — while saying "looking at the chart". The
drafted alternative, quoting the chart's title, fails the same way: the title is in the
model's own code. What discriminated was a property the harness set and nothing printed —
the plotting area's colour, through `matplotlibrc` — asked in a follow-up with no tools:
4/5 and 5/5 with the image on two model families, 0/5 blind on both. Before trusting "the model saw it", name the other channel
the answer could have come through, and close it.
— *sandbox file exchange — stage 1* ([sandbox-file-exchange.md](history/sandbox-file-exchange.md) §10).

**The first event of a kind is not the answer.** A live test of a switch between two
engines read the engine's facts off the first `EngineSlots` and `EngineSamplingFields`
it saw. The slot count is announced twice — as gone, when the engine is replaced, and
as answered — and the engine is asked again on every flip of its status, so the test
asserted on the announcement and then sent its message while the new engine was still
`Connecting`, which the app refuses: no `Finished`, and a wait with no bound. Wait for
the **state** — ready, and both facts said after it became ready — under a deadline
that reports the last thing seen; and give a turn helper an arm for the error, since a
refused turn ends with one.
— *OpenRouter as a provider of its own — stage 1*.

**A fixture the app would never send measures the fixture.** A smoke of a tool's image
built the image without the label every image of the app carries, and on one model the
reply came back with the model's scratch text in it, or empty — 8 of 8, and 8 clean of
8 with the label. Nothing in the app was wrong; the smoke had been asking about a
request the app does not make. It is the ordering entry of §2 met on a live run: build
the fixture through what production builds it with, or state in the smoke which
property of production it leaves out. (The finding itself was worth keeping — the
label turned out to be load-bearing, and is documented where it is built.)
— *OpenRouter as a provider of its own — stage 1*.

**"Heard back" has to be said of what the application plays, not of what the server
sent.** The research for the speech stage transcribed every model's answer with a
speech-to-text model and found eighteen that answer an MP3. What was transcribed was the
gateway's bytes. The application's decoder had seen none of them: on the first it saw it
panicked, and another it would have cut at half its length without a word — both from one
default of the library, which trusts a number a streaming server writes before it knows
it. A check that goes around the application's last step proves the service. Put that
step in the loop: the smoke now transcribes **what the decoder made of the container**,
and the sentence has to be there to its last word — "a clip came back" and "the clip
decodes" would both have passed on the one that was cut.
— *speech through the gateway — stage 3 of the OpenRouter mode*.

**What the wrong request costs is a measurement too — make it before the request
goes into a gate.** A probe's negative arm — a YouTube address with a time in it, to see
the gateway not read it as a video — was answered as expected, with no video tokens, and
with 558 136 prompt tokens of the page instead: seventeen cents for one request, ninety
times the price of watching the video. A smoke built on it would have spent that on every
run of the gate. The gate sends the cheap form of the same defect (a link to a page of a
few bytes: a `200`, no video tokens, $0.000005), and the expensive one is a recorded
measurement and a unit test on the body that came back. Before a negative arm becomes
permanent, read its bill, not only its verdict.
— *a video through the gateway — stage 4 of the OpenRouter mode*.

**A filter one list takes, its sibling may not.** The gateway's public list takes
`?input_modalities=video` — 85 entries — and so, by stage 3's measurement, its account
list takes `?output_modalities=speech`. The account list asked for video answered 461: the
whole list, the filter ignored with a `200`. Read from the code, the two requests were one
pattern; a picker written from the pattern would have offered every chat model as a model
that watches. A parameter that is ignored is not refused — count what came back.
— *a video through the gateway — stage 4 of the OpenRouter mode*.

**A reply can arrive whole and in the wrong channel.** One reasoning model, on the
provider a gateway routed it to, delivered its entire reply — the answer included — as
`reasoning`, with no `content` and `finish_reason: "stop"`, in 2 runs of 4. Read the
raw stream outside the app before blaming the client, and do not let a smoke's
assertion depend on a split the provider makes: pick the model whose split was
measured, and say in the smoke why.
— *OpenRouter as a provider of its own — stage 1*.

**Taking the tools out of a request does not tell the model they are gone.** The round
limit's final round re-sent the request that had just produced a call, minus its tool
list, and Gemma 4 answered the same prompt with the same call — written out as text,
which became the user's reply, three times of three. A request's tools are rendered into
the prompt the model reads, but their absence is not news to it; say it in the
conversation, where the model is looking, and in the user's language, or the note's
language becomes the reply's.
— *a dialogue staged once, and a round limit that ends in prose*.

**An empty answer at the cap is not proof that the cap is small — raise it once and
look.** On Qwen 3.6 a smoke's 2048-token fixture came back empty two runs of three,
`Length` after ~8.7K characters of thoughts that had already reached the right answer,
and the fix looked obvious: the app ships 16384 precisely because the budget covers
the reasoning. At 16384 the same two runs of three thought on to the end of the
context — 16 028 tokens, seven minutes, the same empty answer. It was a loop, not a
short budget; muting the thinking then showed the second half of the truth (the model
invented the answer two runs of five). One measurement at the larger cap cost
twenty minutes and saved a commit that would only have made the red slower; print the
finish reason and the length of the thoughts with the failure, so the next one says
which it is.
— *the first Qwen dispatch since August*.

**Probe a server with the request the app sends, not a bare one.** Asked to continue
`"1, 2, 3, 4,"` in a body of two messages, DeepSeek's `/v1` answered with the count
from one — a restart — and the stage was written up as "`/continue` doubled a reply".
The app's own request, run through the app for the next stage, carries a system
prompt, the tool schemas and the thinking switch on, and the same API refused it with a
`400` about the reasoning: the user had been seeing an error, not a doubled reply. A
server's answer is a function of the whole body, so a probe that trims it to the field
under study measures another request. Send the body the client builds — the request
dump, or the client itself — or vary one field at a time from it. And a count is the
wrong fixture for a continuation either way: a restart repeats it byte for byte, which
the echo filter takes for llama.cpp's echo; cut in prose, where a fresh start cannot
reproduce the cut.
— *DeepSeek — a mode of its own, stages 1 and 2*.

**A fixture that says "tomorrow" has to be dated in whole days, not "N hours ago".**
With the time rows on, the model reads the hour a message was written. A woken smoke
stamped *"Tomorrow at 10 is the interview"* twenty hours before now; run at 22:00,
that is 02:00 the same day — the interview still ahead — and Haiku's silence was the
right answer to a story the fixture had not meant to tell. Anchor such a conversation
to local dates (the evening of the day before yesterday, the interview yesterday) so
it means the same thing at any hour the smoke runs.
— *follow-ups the companion plans*.

**A smoke that asserts which tool a model used must not offer a shorter way to the
answer.** The check was "asked where the dock is in another chat, the turn reads it with
`chat_read`" — and the notice under that read was the thing under test. With `chat_search`
in the profile's set, Gemma 4 31B answered from a search hit, correctly, and never read
the line: the smoke failed on a model doing its job. Offer the tool under test and tools
that have nothing to do with the question; a tool that also answers it turns the
assertion into a guess about the model's taste.
— *branches told to the tools, and a reader*.

**A model's own earlier failure stays in the history and fails the next turns —
replay the round before suspecting the change that came just before it.** A Gemini
reply had leaked its reasoning into its text, starting with the word `thought`. The
turns after it failed the day a client fix shipped, and the fix looked guilty. The
failing round could be replayed exactly: the chat file stores the call, its thought
signature and the tool's result, and a recording proxy in front of a copy of the
app gave the rest of the body. Ten replays split it in minutes. The old knob failed
as the new one did, and that one word in an old reply decided it (dirty 1 in 10,
the word removed 3 in 3). A failure that follows a change in time is a hypothesis,
and a replay is cheaper than a revert.
— *a reply Gemini discards as malformed* ([journal/engine.md](journal/engine.md)).

**Two models compared on the owner's own profile are compared on a prompt that
moves, and one turn is one sample.** "Neon used no tool in this chat, and Hydrogen
did on the next turn" looked like the model. The request was rebuilt through a
recording proxy and confirmed against the log by `countTokens`, to the token. On that
body, Neon called a tool on turn 3 in 18 runs of 18, though the real run had not.
Turn 4 drew a call from both models in 4 runs of 4. Between the two turns, an
observation of the self-model had been rewritten in another chat to say that Neon
had missed the memory here. The pick by the chat's opening put it into this chat's
prompt, and it sent Hydrogen into the earlier chats. Before blaming a model for a
turn, look for notes and observations written between the turns compared. Prove the
rebuilt body by its token count, and replay it several times on each model.
— *Neon left its tools alone and Hydrogen did not* ([journal/engine.md](journal/engine.md)).

**A smoke kept to watch an undocumented behaviour watches only while something runs it.**
Gemini's continuation of a trailing `model` turn was measured, called "working but
unwarranted", and its probe kept in the smoke set to catch the day it stopped. It
stopped: the API answers `400` on every current model. The rented live gate carries no
Gemini key, and nobody ran the probe by hand, so `/continue` kept being offered on
Gemini into an error. Nobody noticed until a question about a new model ran the smoke
set. When a capability rests on behaviour a provider does not promise, name the gate
that runs its probe. If none does, say so where the capability is written down, and
re-run the probe when the next model of that provider is checked.
— *`/continue` no longer offered on Gemini* ([journal/engine.md](journal/engine.md)).

**A shape a template refuses is refused in every request that sends it.** Gemma 3's
chat template refuses a conversation that opens with the model's turn; the impersonation
track measured that and folded the turn away in impersonation's builder only. A profile's
greeting puts the same turn at the head of every ordinary request, and on Gemma 3 every
turn of a greeting chat was a `400` for three months, until a question about another
refusal led to it. When a measurement says "this engine refuses shape X", list every
builder that can send X — the ordinary turn, impersonation, a continuation, a background
request — and fix or test each, not the one that found it.
— *a conversation's edges — a greeting chat on Gemma 3, `Ctrl+U`'s unanswered tail and an
empty chat*.

## 10. CI and infrastructure

**A pinned download wants a second place to come from; the hash makes any place
safe.** The web demo's build fetched two packages from Launchpad — chosen because
it keeps every published build for good, so a pin never goes stale there — and
from nowhere else. On the day 0.26.0 was tagged Canonical's network was down:
`launchpad.net` did not resolve (its name servers timed out) and did not answer by
address either. The job is not a gate, so the release went to its draft
**without the one file the release was about**, and a published draft would have
put a post on the site about a demo that was not there. The same two files, with
the same hashes, were on kernel.org's and MIT's mirrors all along. A download
pinned by hash does not need to trust its source, so it can have several: the
archival one first, mirrors on other networks after, each answer checked against
the pin — and a time limit on each, because a host that is down hangs rather than
refuses. Two further things the day showed: **a tolerated failure needs someone
to read the run before the draft is published** (the workflow was green), and a
rehearsal proves the pipeline, not the internet on the day. **And the mirrors are a
second place only while the pin is current**: a mirror of a live archive drops a
build once it is superseded. Four days after Ubuntu replaced the pinned one, both
mirrors answered 404, the archival source failed too, and a pull request that had
not touched the script went red. Nothing warns of it while the first source
answers, so when the distribution updates the package, move the pin. And have each
source passed over say why: `curl -s` without `-S` left two identical failures with
no cause in the log. **Recorded twice**: the fix went to the one script that had
failed, and its sibling `fetch.py`, with nine more pinned downloads, kept one source
each. On the day 0.32.1 was tagged, musl.libc.org hung on HTTPS, and the release went
to its draft without the demo again. A practice learned from one failing file belongs
to every file that does the same thing.
— *release — release 0.26.0; the web demo's ALSA pin moved to 0.5; every pinned
download of the web demo gets a mirror*.

**An Arch image is upgraded whole before anything is installed into it.** Two steps
of `packaging.yml` ran `pacman -Sy --noconfirm <packages>` in `archlinux:latest`:
refresh the package lists, install what the job needs, leave the image as built.
It worked for months and failed on the release pull request of 0.26.0, the day
Arch's repositories moved to OpenSSL 4 — curl's new `openssl` "breaks dependency
`libcrypto.so=3-64` required by pacman", and by every other package of the image
still linked to OpenSSL 3. Arch has no partial upgrades: once the lists are
refreshed, a package is resolved against libraries newer than the installed ones.
`-Syu` upgrades the image first and is what its own documentation asks for. The
general shape: **a rolling distribution's image is a snapshot, and the repositories
it points at are not** — on apt and dnf the lists and the packages move together
within a release, on Arch they do not. The failure had nothing to do with the pull
request it appeared on, so read a red job's first error before the diff.
— *release — release 0.26.0*.


**A test file the coverage report does not recognise is production code to the gate.**
`cargo llvm-cov` leaves out of its report what it takes for a test file by its path — a
`tests/` directory, a name ending in `tests.rs` — and counts every other file compiled
into the test binary. A file of `#[ignore]` live smokes named `gateway_live.rs` was
therefore 352 executable lines at 0 %, and took a branch whose production lines were
96.5 % covered to 77.3 %, under the gate's 80. The orchestrator's live smokes had never
shown it: they live under `tests/`. Name a test file as one. And when the new-code
figure is red, **compute it before writing a test for it**: the same LCOV report CI
makes, the lines `git diff -U0` adds against the base, their intersection — ten minutes,
and it names the lines, where the dashboard gives a percentage. Here it said that one
rename was the whole of the gate, and that fifty-one lines were worth reading anyway.
— *OpenRouter as a provider of its own — stage 1*.

**A failed `needs` dependency skips the dependent job regardless of its `if`.** A
docs-only gate reading `!= 'true'` still skipped the test job when the classifier job
failed to start — observed for real. Add `!cancelled()`; `always()` would be wrong,
because cancelling the workflow must still cancel the job.
— *skipping the test job for docs-only pull requests*.

**"Upload succeeded" is not "analysis accepted".** A scanner logging `ANALYSIS
SUCCESSFUL` means the report was *uploaded*; processing is asynchronous, and a report
rejected server-side left CI green while the platform's own check read failed. Waiting
on the verdict collapses the two.
— *what the first real CI run of the remote gate found*, *the SonarQube quality gate
became blocking*.

**A cache belongs to the branch that wrote it.** With `save-if` at its default, every PR
branch stored its own copy of the same build and pushed the shared ones out by age. Save
on the default branch only — but keep an exception for any OS the default branch does
not otherwise build, or nothing ever writes that cache. And a cache key fingerprints the
*dependencies*, so a source-only change correctly does not re-save it.
— *one Actions cache per job instead of one per branch*, *cutting the Windows CI job
from 19 minutes*.

**A docs-only classifier reads the whole PR file list, not the last push.** Merging a CI
branch into a docs PR therefore correctly makes it non-docs-only. Its allowlist must
exclude files that *look* like docs but are read by the build or a gate test (`LICENSE`,
`assets/` SVGs, locale JSON, `Cargo.toml`) — established by grepping `include_str!` /
`include_bytes!` / `CARGO_MANIFEST_DIR`, not by assumption. **Recorded twice**, and the
second time was a different tool with the same premise: a `.dockerignore` written to keep
the build context small excluded `/docs` wholesale, and `shared/credits.rs` pulls
`docs/legal/*` through `include_str!` — which surfaces as a compile error at the *end* of
a ten-minute build, not at the start. Generalise it: **anything that filters the tree**
(build context, package manifest, release archive, a docs-only gate) is making a claim
about the crate's compile-time inputs, and those are not confined to `src/`. Run the same
grep before writing the filter.
— *one Actions cache per job instead of one per branch*, *skipping the test job for
docs-only pull requests*, *a containerised test environment*.

**A refactor moves long-uncovered lines into the "new code" ledger.** Three pure
extraction PRs failed a new-code coverage gate with zero new issues and unchanged
project coverage: extraction rewrites lines, and complexity concentrates exactly where
unit tests cannot reach (the TUI loop, network and audio paths). The percentage also
understates reality where the real coverage comes from `#[ignore]` live smokes a
coverage run does not execute.
— *the quality gate stopped judging new-code coverage*.

**A green PR quality gate still ships maintainability findings — it judges new-code
*ratings*, not counts.** A handful of new smells cannot flip an A rating, so they
surface as open issues on the next `main` analysis instead: twice now (two S8786
regexes + one S3776 after the 2026-08-07/08 merges; an S3776 at complexity 50 + an
S1871 in the screenshots SVG writer after 2026-08-10) — while the security-class
S8707, which does move a rating, blocked its PR on the spot. For a new or reshaped
`tools/*.py`, or any function a change grew, run the file through the Sonar MCP
snippet analyzer before the PR: one tool call, the server's own rules, and the
backlog stays at zero. **That pre-check is unavailable for Rust** — the analyzer
takes no such language — so on this side of the codebase the shape has to be
watched by eye, and the PR analysis is the first real measurement. The shape that
caught one out: a **dispatch `match` with nineteen arms** scored S3776 complexity
16 against a bar of 15 on the strength of five short `if`s inside it, no single
arm looking remotely complex. Delegating each precondition-carrying arm to a
named method fixed it and read better — a table of one-liners. **And the snippet
analyzer runs the rule engine, not the taint engine**: two new `tools/*.py` came
back clean from it *after* the PR analysis had flagged one of them BLOCKER for
path traversal — a file written to a path built from a CLI argument, which only
the whole-project analysis sees. The taint findings are also the ones that move
`new_security_rating` to E and redden the gate outright, so for a script that
opens, writes or executes anything, expect the PR to be the first place that is
measured — and prefer a fixed path over an argument nobody needed.
**A nested function's branches are scored in the function that holds it, and the
MCP will not tell you which condition failed.** `tools/indexnow.py` shipped with
`self_test` at S3776 complexity **18** while no piece of it looked tangled: its
two helpers were `def`s inside the body, and Sonar folds their `for`/`if`/
`except` into the enclosing score. Hoisting them to module level and splitting
the body along the seams its own comments already drew took it to about 3 with
not one scenario changed — so when a test driver is flagged and every visible
branch is shallow, look for the closures before reaching for the logic. The same
file re-taught the `python:S5332` shape a second time, and it is the
security-class one that actually reddens a gate: it fires on an **XML namespace
URI** (`http://www.sitemaps.org/schemas/sitemap/0.9`), an identifier that must
match the document byte for byte, not a request — the first instance was
`link_check.py`'s `SKIP_SCHEME`. When such a rule is switched off per file
(`resourceKey` has no line granularity), it takes a real guarantee with it, so
pair the entry with a check that asserts the thing by hand — here `--self-test`
now refuses a non-https `ENDPOINT`, measured by flipping it. And **the Sonar MCP's
PR calls do not agree on a parameter name**: `get_project_quality_gate_status`
takes `pullRequest`, `search_sonar_issues_in_projects` takes `pullRequestId`,
and handing the gate call the wrong one **does not error — it silently answers
about `main`**. That reads as a green gate on a red PR, and the only tell is
that the numbers come back byte-identical to the branch's. With the right name
it names the failing condition exactly (`new_security_rating` 2 against a
threshold of 1). `get_component_measures` is separately broken — it forwards
neither `component` nor `componentKey`, so it answers 400 whatever is passed.
The SonarCloud bot's comment on the pull request states the failed condition in
one line and is the cheapest cross-check on all of it.
— *SonarQube follow-up — the IndexNow tool's three findings*.

— *SonarQube follow-up — the doc gate's regexes and one test's complexity*,
*SonarQube follow-up — the screenshots SVG writer*, *command-only control —
stage 2*, *public release readiness — stage 3, the release pipeline*.

**A `tools/*.sh` is analysed by Sonar's shell rules, and nothing makes you look.**
`sonar.sources` holds `tools/`, so a script there is scored on `[[` over `[`
(`shelldre:S7688`), an explicit `return` closing every function (`S7682`) and `$1`
named by a `local` before use (`S7679`) — while `packaging/linux/*.sh`, outside the
sources, is never looked at. The findings are maintainability-class: the PR
analysis records them and the gate stays green, so they land on `main` as a
backlog, and the snippet analyzer takes no shell to catch them sooner. Twice now:
`install_nfpm.sh` (fixed on its own PR, which a security finding elsewhere had
reddened), and `pod_probe.sh` — 20 findings merged green with #609 and open on `main` a
week later. Write a new one in that shape from the start — `tools/install_nfpm.sh`
is the model — and when an existing one is reshaped, a stub `PATH` (fake `curl`,
the binary, the server) run against the old and the new copy with the two reports
diffed is how "no behaviour changed" is measured for a script that cannot run here.
— *SonarQube follow-up — the pod probe's shell findings*.

**An invariant enforced only where data is *written* is not enforced.** The code
workspace's journal reset lived inside `Journal::record` — correct, and useless for the
window it mattered in: re-attaching a chat to another project left the old journal in
place until the assistant's next edit, and that window is exactly when the changes screen
gets looked at. Reverting a file both projects have then wrote the old project's bytes
into the new one's tree. Ask of any such rule: *who reads this between the event and the
next write?* — and put the check in the reader too, so it cannot be undone by a new caller
of the writer.
— *the change journal followed the chat, not the project*.

**`cargo clippy -D warnings` green is not "Sonar-clean" for Rust.** The analyzer's
rule set is broader than clippy's default warn set, so an analyzer update raises findings
on code nobody has touched — 22 of one 30-issue backlog dated back two months. Measured on
a scratch crate: `rust:S1612` is clippy's `redundant_closure_for_method_calls`, which is
*pedantic* and therefore off; `rust:S8863` is `redundant_static_lifetimes`, which is on by
default but never reaches an **associated** const or a `'static` nested inside a generic
argument — enabling it explicitly changes nothing. Expect a periodic lint backlog that no
local gate could have caught, and do not read it as a regression.
— *SonarQube follow-up — two new lint families, and eight complexity findings*.

**An `async fn` takes `tokio::fs`, not `std::fs` — the fire-and-forget
`let _ = std::fs::remove_dir_all(..)` included.** SonarQube's `rust:S7493` reads every
`std::fs` call inside an `async fn` as a **bug** of HIGH reliability impact, and a bug —
unlike the smells above — moves a *rating*: fourteen such lines from one merge dropped
`main`'s new-code reliability to C and turned the gate red, with `cargo clippy -D warnings`
green on all of them. The rule arrived with an analyzer update, backdated to the lines'
blame dates (five in `sandbox_setup` from July). The swap is `tokio::fs::x(..).await`,
one call at a time. What the rule does *not* see blocks just the same — `Path::is_file()`
/ `exists()`, and a sync helper called from the async fn (unpacking an archive is the
heavy part of both setup paths) — so treat a clean analysis as the floor, not the proof.
Recorded again twice, both in `#[ignore]` live harnesses that write their traces from an
async test: the story engine's PR 4 and PR 6, each a red gate on its pull request. A harness
is code the rule reads like any other.
— *SonarQube follow-up — blocking file calls in the two setup paths*; *Fabula — PR 6, the
Author's loop*.

**`anyhow`'s context is `.with_context(|| ..)` whenever the message is computed.**
`rust:S2629` flags `.context(loc.t(..).to_string())` and `.context(format!(..))`, because the
message is built even when nothing fails — and it flags `err.context(..)` inside an error arm
too, where nothing is wasted. An `if let Err(err) = f() { cleanup; return
Err(err.context(..)); }` reads as `f().inspect_err(|_| cleanup).with_context(|| ..)?`.
Clippy does not ask for either. Raised twice so far: `features/tools/web.rs`, `features/companion_carry.rs`.
— *SonarQube follow-up — blocking file calls in the two setup paths*, *SonarQube
follow-up — the companion carry's six contexts*.

**On CI, distrust a single run.** Identical code produced Windows test phases of
359 / 469 / 376 / 386 / 927 s; a controlled local measurement is the trustworthy one. The
outlier was diagnosed by joining per-test CI timings against local ones — a 3.9x median
but 8–19x on disk-bound tests, and parallel efficiency of 2.0x against 4.4x locally: the
signature of contention on one shared resource, not a slow CPU.
— *cutting the Windows CI job from 19 minutes*, *tool tests run against in-memory
storage*.

**Validate workflow YAML by rendering it, not by reading it.** A matrix written as
`os: '["ubuntu-latest","windows-latest"]'` expands only inside a `${{ }}` expression; as
a plain string it silently produces one entry with that literal name. Likewise, extract
a `run:` block and execute it against stubs — six scenarios of a docs-only classifier
were verified that way, including the truncated-listing case.
— *cutting the Windows CI job from 19 minutes*, *skipping the test job for docs-only
pull requests*.

**Every job gets a `timeout-minutes`, sized from its measured history; so does every
step that talks to the network.** GitHub's default ceiling is **six hours**, billed.
A stalled `apt-get update` behind an unhealthy Ubuntu mirror — a ten-second step —
held four Linux jobs across two runs for 2.5 hours until someone noticed, and would
have held them for 24 hours of billable minutes otherwise; the runner was never
frozen, and the "hung runner" reading only survived until the step logs were opened.
The asymmetry decides it: a ceiling that fires on a legitimately slow run costs one
rerun, a missing one costs six hours per job. Size each value from the job's run
history (p50/max, with room for a cold cache), and write the figure next to the value.
And when a job does hang, read the *step* timestamps before blaming the machine: four
jobs stopping on the same line is a dependency, not a runner.
— *a ceiling on every job, and two orphaned workflows*.

**A workflow's refusal paths are only ever reached by the thing it guards going wrong.**
A release runs once per version; a guard written inline in its YAML — the tag against
`Cargo.toml`, the CHANGELOG section that becomes the notes — is first exercised by a
release that fails, which is the most expensive place to discover a typo in it. Put the
logic in a script the workflow calls, give the script a `--self-test` that drives every arm
against fixtures, and run that in the ordinary lint job: the arms are then checked on every
pull request, for a tenth of a second. The same reasoning as extracting a `run:` block and
executing it against stubs, one step further — the extraction becomes the shipped shape.
— *public release readiness — stage 3, the release pipeline*, *the workflows before
strangers can open a pull request*.

**A conflict in `Cargo.lock` is resolved by cargo, not by choosing a side.** Two bumps
that meet in one hunk usually need a line from each. `main` merged into two dependency
branches, one side taken whole in each, left one with an old version in `credits.rs` and
the other with a dependency its crate no longer has. The second passed every test: cargo
repairs a stale lock file on the runner and says nothing, so only a build with `--locked`
(the packages, a release, crates.io) refuses it. Take `main`'s lock file whole, let
`cargo metadata` resolve the branch's `Cargo.toml` against it, and then bring `credits.rs`
to the result. To check a file somebody else resolved, run `cargo metadata --locked`
before anything else of cargo's: once another command has run, the file is already
repaired and the question answers yes. `lint` asks it through `git diff` for that reason.
— *the lock file is checked against the manifest*.

**A required status check must have a name that exists even when the job does not run.**
A branch ruleset waits for a *context*, not a job. A skipped ordinary job still reports
under its own name, and GitHub counts that as satisfied — but a skipped **matrix** job
never expands: the check that arrives is literally named `Tests (${{ matrix.os }})`, and
the contexts the rule asks for (`Tests (ubuntu-latest)`, `Tests (windows-latest)`) never
appear at all. The pull request is then green and permanently unmergeable — all checks
passing, `mergeStateStatus: BLOCKED` — and no amount of re-running helps, because nothing
will ever produce that name. Require a single aggregate job that always runs and reads
`needs.*.result` instead. And check the evidence before trusting it: the "documentation-only
pull request where all four required checks appeared" that this rule was verified against
had touched `Cargo.toml`, so its matrix *had* expanded — the guard it was meant to exercise
never ran.
— *public release readiness — stage 6, the flip*, *one context the ruleset can require*.

**Adopting a resource created by hand does not always need a resource import.** The
designed path refuses a simple Route53 record set outright: the import API demands the
whole primary identifier `[Name, HostedZoneId, Type, SetIdentifier]`, and the client
rejects an empty `SetIdentifier` — the only value a non-weighted record has. Reported
experience said the ordinary update then fails with `Tried to create resource record set
[...] but it already exists`; it does not, because CloudFormation issues `UPSERT` for a
record set, so a byte-identical declaration took ownership without touching DNS at all.
The move that generalises is the cheap one: when a provider's create-on-existing
behaviour is uncertain, a change set holding **exactly one `Add`** against a template
otherwise identical to the deployed one is a free probe — a failure creates nothing and
therefore rolls back nothing, so the attempt *is* the measurement, and no separate
experiment is needed. Diff the deployed template against the repository first, or
"otherwise identical" is one more assumption. Two things that will not help afterwards:
`detect-stack-resource-drift` does not support `AWS::Route53::RecordSet`, and a
comment-only edit produces no change set at all, so the stack's stored template keeps the
older wording until the next real change.
— *mindfork.io in Google Search Console*.

**A role that trusts a branch cannot be assumed from the event that makes a release — hang
the job on `workflow_run`.** An OIDC deploy role scoped to `repo:…:ref:refs/heads/main`
refuses a run on `release: published`, whose ref is the tag, and widening the trust to tags
lets a tag on *any* commit deploy. A `workflow_run` run belongs to the default branch
whatever started the upstream workflow: it checks out `main`, never the tag or a pull
request's head, and its subject is `refs/heads/main` — measured, the role was assumed from
one a second after the upstream completed. Three properties to know before relying on it.
`types: [completed]` fires on a **failed** upstream too (the rehearsal's upstream was red
and the chain still ran), so the downstream must decide for itself whether to act — here a
gate that asks whether the release is public, which is also what makes a failed crate
upload unable to strand the announcement. The trigger exists only once the workflow file
is on the default branch, so it **cannot be shown on the pull request that adds it**: plan
the rehearsal as a post-merge step and say so in the pull request. And the chain hangs on
the upstream workflow's *name*, a string nothing checks — put the manual way out in the
checklist a human follows on the day.
— *website — the site waits for the release*.

**The README is two pages, and the second one renders less HTML than the first.**
crates.io shows the same README.md, through its own pipeline: a relative `<img src>`
is rewritten to an absolute `github.com/<owner>/<repo>/raw/HEAD/…?sanitize=true`, but
`<source srcset>` is copied through untouched — so every `<picture>` whose dark half is
a relative path resolves against `crates.io/crates/`, a 404, and the crate page is blank
there for anyone whose system is dark. Measured on the published rendering
(`static.crates.io/readmes/<crate>/<crate>-<version>.html`, which is fetchable and is the
cheapest way to see what the registry actually kept) and in a dark-scheme browser, where
all six images reported `naturalWidth` 0. Two consequences worth keeping: write an
absolute URL wherever the markup needs one that crates.io will not fix, and remember that
the rendering is a **snapshot taken at publish time** — a README fix reaches the registry
only with the next published version, however long that is.
— *the README's screenshots are the dark ones*.

**A signal handler guards only the process the signal reaches — so drill through the real
event.** GitHub cancels a step, and a job's timeout is a cancellation, by signalling the
step's own process and nothing below it. The live gate's runner sat under the step's
`bash`, so its SIGINT handler, the code that deletes the rented GPUs, never ran, and three
endpoints outlived the job; the runner itself was killed as an orphan at the job's end.
The drill that had proved the handler signalled the runner directly on a dev box, a path a
CI cancellation never takes. Two habits: `exec` the long-lived process, so the signal is
its own; and give the cleanup that matters an `if: always()` step of its own that needs
nothing from the dead one but an identity it can derive names from. Then drill it the way
it will happen — a `gh run cancel` against a dispatched run, under $0.20 here.
— *a cancelled live job deletes its endpoints*.

**Splitting a rented job multiplies the provider's refusals — make each part fail alone.**
Four shards of the live gate asked HF for four L40S at once; three were refused
(`Endpoint failed to start`), and the rerun's three again, while one alone had come up
minutes earlier — 8 of 13 creates that evening, in the card's only region. The catalogue
said `available` throughout. What made it cheap: each shard creates, names and deletes
its own endpoints, the matrix does not cancel siblings on a red, and `gh run rerun
--failed` runs only the refused parts. A ceiling sized for the suite alone was the other
casualty: readiness measured 2–18 minutes, and a job's budget has to hold that too.
— *the live gate dealt across shards*.

**A fix to one stand is not a fix to the others — and a smoke red on one stand only is
the stands' difference until shown otherwise.** The birth-turn smoke's 560-token chunk was
refused by an embedder on llama.cpp's default 512 physical batch; the track fixed its
local stand (`-ub 8192 -b 8192`) and wrote it down. The rented gate's embedder kept the
default, and the smoke was red there on every full run — three times read as the model's
judgment, while the model was searching, being told *no index*, and answering right by
reading. The embedder's log said it in one line. When a stand is fixed, find every other
place the same server is configured (the managed launcher, the local recipe, the rented
payload) and carry the fix — or a check — to each.
— *the gate's embedders batch a whole chunk*.

**A live smoke should reach only the services it is about — and a step it does not test
is still a step it must see succeed.** `summary_usage_e2e_live` measures the summary's
token accounting; it reached its JSON page through `api.github.com`, which allows an
address sixty unauthenticated requests an hour, and a CI runner shares its address. The
runner got a `403`, the summary was never asked for, and the smoke reported "a JSON page
under-counts" about a page it never had — a red that pointed at the code under test. Read
such a page from a fixture (the same bytes, frozen), and where a real fetch is the
subject, assert that it loaded before asserting anything that follows from it.
— *the gpt-oss gate on main, 2026-10-10*.

**rust-cache turns incremental compilation off — a job that builds one crate many times
has to turn it back on.** The action exports `CARGO_INCREMENTAL=0` for the whole job,
which is right for a job that builds once and wrong for one that edits a line and
builds again: in a probe of cargo-mutants every mutant rebuilt the crate from nothing,
99 s where the droplet's incremental build takes 31; with the variable set back to `1`
on the step it was 43. And size such a job from a run on the runner, not from the
droplet: the same suite's run took 107 s there against 75 here, so a plan that fitted
in ten minutes on paper took thirty.
— *cargo-mutants — researched, probed, and not adopted as a job in CI*.

**A bumped crate's "no longer panics" is a crash this app may have shipped — read the
notes of what runs uncaught.** Dependabot's `mermaid-text` 0.58.0 merged green, its notes
saying a flowchart box holding a lone `/` "no longer panics". `mermaid.rs` does not
`catch_unwind` by design, so for us that panic was an exit: the published 0.29.0 exited
with code 101 on opening a chat holding `A[/] --> B[\]` — at every start, since the last
chat opens by itself. No test of ours had that diagram, and CI could not have seen it.
**At a release, read each bump's notes for "panic" and "crash" where the crate runs on
the drawing path, reproduce on the published binary, and pin the case with a test that
calls our own wrapper** — that test, not the version number, is what keeps a later
downgrade honest. — *release — Release 0.30.0*.
