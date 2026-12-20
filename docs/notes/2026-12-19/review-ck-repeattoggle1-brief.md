# Review CK of repeattoggle1 (round 3, `f4bfa2f8`), on its trial with today's `main` (`569f59eb`): the brief, 2026-12-19 (decision N-544)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
engineer was of another kind, and so was the reviewer of the two reads
before yours: you are fresh on purpose. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief (make it). Your last
message is the report and its only copy.

## What the branch is

`repeattoggle1` (it holds `repeatin1`): a Mirror or a Pattern put in
before later features, and its Whole body and Keep original boxes
changed afterwards, keep the later features standing on the original.
The model marks a later pick that names the original with
`instance 0`; the engine resolves it. It touches `crates/model` (two
sources, three tests), `crates/engine` (six sources, one test) and the
changelog. Nothing under `app/` or `vendor/`.

**You read the trial, not the branch's head:**

    trial/repeattoggle1-main2 = 569f59eb
      parents: main 60830255, repeattoggle1 f4bfa2f8

No conflict. One file was changed on both sides and merged by git:
`crates/engine/src/exact.rs` (`main` +15 −2, the branch +6 −2). Read
the merged file where the two meet. Take the trial into a private copy
(`git -C /Users/edwardtan/git/solid-new archive 569f59eb | tar -x -C <folder>`)
and `main` the same way (`git archive 60830255`). The engineer's
worktree (`.worktrees/new/agyF`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-472, N-500, N-502, N-504, N-525,
  N-544.** Law R (a) to (f) is in them.
- The two earlier reads, in `docs/notes/2026-12-19/`:
  `review-cg-repeatin1-report.md` and `review-cg-repeatin1-report2.md`
  (tables, probes and the named parts in
  `review-cg-repeatin1-read2-evidence/`).
- Round 3, in the same folder: `repeattoggle1-round3-message.md`,
  `repeattoggle1-round3-report-agy.md`, and in
  `repeattoggle1-round3-evidence/` the table `round3_off.tsv` (5,148
  cells) and the probe that made it.

## The law of this round (N-525, R (f))

(f1) What a repeat reaches is read from what the repeat repeats, as if
every row were on. Suppressed, rolled back, failed or left out is never
a condition of a mark.
(f2) The document after Suppress, a change of the repeat and Resume is
the document after that change alone, byte for byte.

## What I ask of this read

1. **The second read's finding, by its steps, in hidden windows of the
   trial and of `main`.** A plate with a Hole, a Linear Pattern of the
   whole plate, a second Hole on the first one's floor. Suppress the
   first Hole, untick Whole body, resume the Hole: 100000 − 209π =
   99343.407 mm3, no failed row, and the saved file equal to the one
   made by unticking alone. The round trip (suppress, tick, untick,
   resume) keeps its Chamfer. Then that reviewer's 96 documents: all
   96 build after resuming.
2. **The equality (f2) on cells of your own,** not the engineer's:
   documents you make, the row that is off being the repeated feature,
   a row under it in a chain of repeats, the repeat itself, a later row
   that carries the pick; the change being Whole body each way and
   there and back, Keep original each way, a repeat put in, a repeat
   removed alone. Bytes of the saved file, one-step Undo and Redo, the
   built volume and place against a hand figure.
3. **Each repair put back, alone, and restored:** round 3's two
   take-outs (`history.rs`, the two guards on `suppressed`) with the
   tests that go red and their panic lines; two of the earlier rounds'
   six, as the second read names them.
4. **One step to the side.**
   - *The other ways a row is off.* The engineer's table has rows
     suppressed and rows rolled back. The law also names a row that
     has failed and a row that is left out. Make each (a row that
     fails because a dimension makes it impossible; a row left out as
     the app leaves one out) and put the same changes through.
   - *Rolled back, in a window.* The engineer's rolled-back cells are
     the model's. With the app's own rollback bar: roll back above the
     repeat, change Whole body, roll forward; Save while rolled back
     and reopen.
   - *A repeat put in while suppressed* (the guard removed at
     `crates/model/src/document/history.rs`, `qualify_picks_for_inserted_repeat`):
     resume it; remove it alone while suppressed; Undo each in one step.
   - *What still reads a row's state.* The engineer left
     `Kind::repeated_by`, `repeats_nothing_for`, `feature_repeat_bounds`,
     `copy_budget` and `makes_faces` as they were, saying they only
     evaluate or word a notice. Read each: does any of them decide
     something that is written into the document?
   - *Other arrangements:* a Pattern of a Mirror and a Mirror of a
     Pattern, a circular and a grid Pattern, a Mirror with Keep
     original off from the start.
   - *The earlier reads' held items, on a sample:* inserts that build
     on `main` unchanged in volume and place; tracked parts with
     repeats equal to `main` in status and reason.
   - *Where today's `main` meets the branch:* a Pattern removed alone
     (the original's Chamfer stands), and one Shell with two faces
     open, in a window of the trial.
5. **The changelog against the build:** each sentence of the branch's
   entry on putting a repeat in, Whole body, Keep original, Suppress
   and Resume, tried.
6. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time, in your private copy):
   the engine's whole crate (`--no-fail-fast`); the model's whole
   crate (`--no-fail-fast`; about two hours at four threads: start it
   early in the background and do the window work beside it); the
   seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `cargo test --release --offline -p solid -- patterns::`;
   `tools/gate/demos.sh demos/v0.20.sh demos/v0.34.sh`.
   **Not yours:** the app's whole crate, the volumes and all demos run
   on another machine on this same commit.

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
a bound and an end you can reach. A part you keep is named
`.solid.unchecked` unless you opened it on `main`. `patch` in this
shell is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

Your last message (and `report.md` in your folder, the same text).
First line `Clean` or `Not clean — …`. A review is clean when it
confirms no loss of work and no wrong part or number (N-101). **Here a
finding is a later feature that stands on `main` and fails or moves on
the trial, a mark put on or taken off by a row's state, or a saved
file that differs from the one the change alone makes.** Then: the
replay; your cells with counts; the take-outs with their panic lines;
what you added; the changelog; "`main` has it too", apart; the runs
with exit, passed, failed, ignored and seconds; times from `date`;
every probe you did not run.

**The timebox (N-103):** this is the third read on one class, a mark
put on or taken off wrongly when a repeat changes. If you find it
again, say so plainly: the work then goes to a fresh engineer briefed
from your report.
