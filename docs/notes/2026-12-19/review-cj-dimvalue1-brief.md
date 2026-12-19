# Review CJ of dimvalue1 (round 9, `3050d3aa`), on its trial with today's `main` (`125d6a1a`): the brief, 2026-12-19 (decision N-539)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
author was an engineer of another kind, and so was the reviewer of the
eight reads before yours: you are fresh on purpose. Read the common
rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief (make it). Your last
message is the report and its only copy.

## What the branch is

`dimvalue1`: a driving dimension's value is asked in the bar, in two
fields that show one text (Size and Value); from the send of a value to
its answer the window takes no input (law S (b)); and a stored number
is never changed by an end made without typed text (law N). It touches
`app/` (34 files), `crates/viewport` (3), seven demo scripts and the
changelog. The engine, the model and the kernel are `main`'s.

**You read the trial, not the branch's head:**

    trial/dimvalue1-main3 = 125d6a1a
      parents: main 1e969ec2, dimvalue1 3050d3aa

No conflict. Take the trial into a private copy
(`git -C /Users/edwardtan/git/solid-new archive 125d6a1a | tar -x -C <folder>`)
and `main` for comparison the same way (`git archive 1e969ec2`).
Nothing is built in the shared checkout or in a worktree; the
engineer's worktree (`.worktrees/new/trialC`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-450, N-453, N-463, N-487, N-513,
  N-519, N-531, N-532, N-539.**
- `docs/notes/2026-12-19/review-bn-dimvalue1-eighth-read-message.md`:
  the laws this branch is judged against, in five points, and the list
  of what is **decided and not a finding by itself**. Both bind this
  read as they stand.
- The last two reports of the earlier reviewer, with their evidence:
  `docs/notes/2026-12-18/review-bn-dimvalue1-report7.md`
  (`2026-12-18/review-bn-evidence-seventh/`) and
  `docs/notes/2026-12-19/review-bn-dimvalue1-report8.md`
  (`2026-12-19/review-bn-evidence-eighth/`).
- Round 9, all in `docs/notes/2026-12-19/`:
  `dimvalue1-round9-message.md` (the ruling and the table asked for),
  `dimvalue1-round9-report-codex.md`, and the table itself,
  `dimvalue1-round9-evidence/round9_numbers.tsv` (6,762 rows).

The engineer's files:
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/`.

## The law of this round (N-519)

(a) In an open ask Size and Value show one text. Whether a person
typed it is one record: a change is an operation that altered the text
or put characters in. A notification from the platform is not a
change, from either field; nor is one field's text set by the other. A
text brought back to what was given by taking characters out, by the
field's Undo or its Redo writes nothing.
(b) A standing draft that the ask offers is text a person typed.
Return, Tab, a click away, Save and Cmd-S write its number; Escape
keeps the stored one. Whether there is anything to write is decided by
numbers, the draft's against the stored one, never by the text shown:
where they are the same number nothing is written and no worker starts.

## What is different about this round: nobody has seen it in a window

The engineer worked with its sandbox on (N-531): it could not start
the app. Its table runs in the app's test harness, in process. **Every
figure of round 9 is the harness's.** So this read begins in hidden
windows, and the number is read from the bytes Save wrote.

## What I ask of this read

1. **The eighth read's two findings, by its steps, in windows of the
   trial** (and on `main` where the report says what `main` does). A
   distance stored as 42.059481736, shown as 42.059482.
   Finding 1: Cmd-A, Left, Backspace in Value; click Size; the same
   there; then each of Return, Tab, a click away, Save, Cmd-S: the file
   keeps 42.059481736. Its variants (a 7 typed and taken out; an empty
   Backspace, a Delete at the end, 44 typed and undone, in Size).
   Finding 2: `42.059482` typed into Size before the ask; double-click
   Distance 1; the bar offers it; each sending end writes 42.059482,
   Escape keeps the stored number; a draft of 44 is written; a draft of
   the stored digits in full writes nothing and starts no worker.
2. **The harness against the window.** At least 60 cells of the
   engineer's table, chosen by you across its six stored values, its
   operations, both field orders, the standing drafts and the seven
   ends, done in windows: the file's number, and whether a worker
   started (say how you saw it). A cell where the window and the
   harness disagree is a finding, whoever is right.
3. **Each repair put back, alone, and restored:** round 9's two
   take-outs (the unconditional touch from Size; adoption by the text
   shown) with the tests that go red and their panic lines; and one
   each of round 8's and the second merge's, as point 3 of the eighth
   read's message names them.
4. **One step to the side.**
   - *What counts as typed, across the two fields:* the same digits
     pasted over a selection; other digits pasted, then Undo; the same
     digits typed over a selection (typed text is taken, also when it
     equals what the field shows); an accessibility value set to the
     text already there and to another; focus moved between Size and
     Value with nothing typed; typed in Size, taken out in Value; a
     selection made by dragging and a Delete of nothing.
   - *Drafts:* one that is not a number; one with a space or a unit
     after it; one typed, then Value edited; one typed, the ask closed
     with Escape, and the ask opened again.
   - *Numbers of your own,* not the engineer's six: lengths, an angle
     near 0 and near 180, a radius and a diameter, a negative one where
     the model allows it; and a second dimension of the same sketch
     that nobody touched keeps its digits.
   - *The wait still holds with the new record:* the seventh read's
     finding by its steps on a sample (Save sends an ask's value; the
     file holds [44, 2]; no second ask); a press that begins before the
     send and ends in the wait.
   - *Where today's `main` meets the branch:* `main` gained
     `shellmesh1` since the last read; one Shell with two faces open
     built in a window of the trial, its figure against `main`'s.
5. **The changelog against the build:** each sentence of the branch's
   entry about keeping digits and about taking Size, tried in a window.
6. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one heavy run at a time, in your private copy):
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::`;
   `editor_entry:: edit_gate::`; the viewport's crate; and the seven
   demo scripts the branch changes (`demos/v0.5.sh`, `v0.8.sh`,
   `v0.10.sh`, `v0.12.sh`, `v0.22.sh`, `v0.30.sh`, `v0.31.sh`) with
   `tools/gate/demos.sh <scripts>`, which the engineer could not run.
   **Not yours:** the whole crates, the volumes and all demos run on
   another machine on this same commit.

## Rules

The worktree is read-only to you: changed sources live in private copies
under your folder, and you commit nothing. The app is started only
hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0 included.
The `solid` binary has no `--help`: `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP on a window, and never
Save a document without a path. No wait on a file or a process without
a bound and an end you can reach; every command in the foreground. A
part you keep is named `.solid.unchecked` unless you opened it on
`main`. `patch` in this shell is an alias that fetches from the
network: use `git apply` or `/usr/bin/patch`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

Your last message (and `report.md` in your folder, the same text).
First line `Clean` or `Not clean — …`. A review is clean when it
confirms no loss of work and no wrong part or number (N-101). **Here a
finding is a stored number changed with no text given in that visit, a
given text lost, or the window taking input during a wait.** Then: the
replay; the cells you did in windows, with the count that agree with
the harness; the take-outs with their panic lines; what you added,
with counts; the changelog; "`main` has it too", apart; the runs with
exit, passed, failed, ignored and seconds; times from `date`; every
probe you did not run.

**The timebox (N-519):** this was the one round on the ask's second
field. If you find a fault, say plainly whether it is of that class (a
number written or kept wrongly because of how Size and Value share a
text): if it is, the two-field ask's design goes to another engineer
and there is no tenth round.
