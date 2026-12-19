# Review BN, seventh read: dimvalue1, round 7, the cut completed (message to the Codex reviewer), 2026-12-18

Your sixth report ("Not clean": a refused click outliving its ask, an
accessibility replacement on another road, two fields apart) did not go back as
three repairs. Decision N-434 completed the cut: **while an ask awaits its answer
the window takes no input at all.** The same engineer built it. Its round 7 is in
the same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, clean,
`dimvalue1` at `d4650ac1`, three commits on the `e3686d76` you read). This read's
report is `report7.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-dimvalue1/`.

**The law has changed again, and is simpler.** Read N-434 before anything.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, rows N-434 (the cut completed, law S (c) withdrawn) and
  N-439 (round 7 in).
- `docs/notes/2026-12-16/dimvalue1-round7-message.md`: what the engineer was asked.
- `docs/notes/2026-12-18/dimvalue1-round7-handback-codex.md`: what it built, its
  tables with what was red before, the 1,031 expectations it changed
  (`dimvalue1-round7-expectations.tsv` beside it), its five take-outs, its
  windows, its runs, and what the remote cannot generate. Its evidence is in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/`.

## The law you are judging against

**Law S (b), whole (N-434).** From the moment a value is sent until its answer is
delivered, the window takes no input that the person makes: no press, no key, no
text, no composition's commit, no accessibility action that changes or activates
anything. Each is refused where it arrives, is queued nowhere, changes nothing,
and the bar says so, in the wait and first with the answer (N-423), until the
person's next input that is taken.

**Live in the wait, exactly this list:** hover, the wheel and scroll (an
accessibility scroll too), window events, redraws; a gesture begun before the
send, with its moves and release (S (f)); the release of a key or button that was
down at the send and the repeats of a key that was down at the send (dropped
without a note); a modifier pressed alone (dropped without a note); Close and the
remote's `quit` (never refused, deferred to the answer as on `main`).

**The tables' law.** The result is the settled result of the same sequence with
every input made in an ask's wait taken out, and the bar carries the note. No
second ask starts from input made in a wait.

**Decided, and not a finding by itself:** typing ahead while a dimension solves
is given up and announced; Cmd-S in the wait is not taken and announced; a wait
whose worker never answers cannot be left, as on `main` in an ordinary edit
(listed); ordinary solves keep `main`'s queue; the tap count is the person's
(N-423).

## What I ask of this read

1. **Your sixth read's three findings by your own steps**, in windows on 200
   curves, both fields: nothing typed or replaced in a wait reaches a file; no
   second solve starts; the two fields agree. A sample of your fourth and fifth
   reads' cases.
2. **Each repair put back** (five take-outs are listed): yourself, each alone.
3. **One step to the side.**
   - *Something still taken.* The engineer names what the remote cannot make:
     paste with its metadata, a composition's updates, a range replacement, IME
     Done, selection handles, clipboard events, a native menu's command, a long
     press, real held-key repeats. By private tests through the window's own
     event path: is each refused, queued nowhere? A key other than Return
     pressed while Return is still held. Return pressed twice. An input in the
     same turn of the loop as the answer, on either side of it.
   - *Something refused that should live.* The list above, each once; a window
     resize and a move to another screen size during the wait; the drag begun
     before Return, on the field, a label, a tree row, a canvas point.
   - *Where the wait begins and ends.* An ordinary solve whose queue still holds
     keys when an ask is sent (a size typed while drawing, then a dimension's
     value): which rule takes each key? An ask sent from each of the three
     senders; an ask refused and an ask reached; two asks one after the other by
     input made after the first answer.
   - *After the answer.* The very next key, press and accessibility action are
     taken; what clears the note and what does not; a note never carried into
     the next ask.
   - *A refused accessibility action is answered as refused* (the engineer says
     `ActionResult::Disabled`): what a script and the remote are told, for each
     of the 16 actions; that scroll stays live.
   - *Cmd-S in the wait.* Not written; the bar says so; the title still shows
     unsaved; Close after the answer asks. Is there any road by which a person
     believes a file was saved that was not?
   - *The ten files that changed* (six corrections before a press, four digits
     in a pre-send drag): each is the law's, by your own hand.
   - *Other waits are not this one:* a sample on `main`, round 4 and head.
4. **What the tables prove**: where each expected reading comes from; what a
   cell would not catch; whether the source check that "the filter never queues"
   would catch a new queue call.
5. **The changelog** against the build.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::`
- `cargo test --release --offline -p solid -- replies:: visit:: worker_failures:: working_files::`
- `cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `cargo test --release --offline -p solid-viewport`
- the demos of your sixth read

Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`; I run that beside your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch against the law above (N-322): what `main`
does too is listed apart, with the build you saw it on; what the cut gives up by
decision is listed apart as well, with what the bar said. Then: findings, each
with the steps, what was shown and saved, what should have been; what held; the
take-outs with their failing lines; what the tables prove; the runs as a table
(command, exit, passed, failed, ignored, seconds); every probe you did not run;
the windows counted, each ended with `quit` and seen gone; the tree clean. Times
from `date`. Your last message is the report in full, the same text in
`report7.md`.

## Rules (unchanged; the ones that bite)

- You change nothing in the worktree: no commit, no edit left behind. Private
  tests and builds live in your folder or in an archive of the head with a target
  of its own.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
