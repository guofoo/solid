# mirrorframe1 round 3 is in; the guards it owes; then a measurement of the rows that say "is gone" on a copy whose face is there (message to the Codex engineer), 2026-12-19 (decision N-551)

Round 3 is accepted as whole on its two tables: 2,374 marks, none
unequal; 31 kinds of body with no wildcard, 369 of 378 states right
and the nine others the old unmarked Hole entries that N-510 keeps.
The trial with today's `main` is `trial/mirrorframe1-main2` =
`603e71c7`; the node runs the whole suite and every demo on it, and a
second read with windows follows.

## Owed first: the guards (my gap, N-460)

My message tied the app's guards to a change under `app/`. The rule is
wider: a round that changes a Rust file under `crates/model/tests` or
`crates/engine/tests` owes them too, because the guards read the test
sources (`tests::temp_places`, `tests::sources`). Yours added to
`crates/model/tests/copy_frames.rs`. On `c585d5d5`:

    export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
    cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
    cargo test --release --offline -p solid -- patterns::

Exit, passed, failed, ignored, seconds. If a guard is red on something
this branch added, repair it on the branch in a commit of its own, run
both again and the model's `copy_frames` test, and put it first in the
report. If it is red on something else, stop with the output.

## Then: a measurement (nothing committed)

Review CI found, apart from your branch and on `main` as well, rows on
a copy that say their face "is gone" when it is there. A row that says
so is failed, and the feature it holds is not built. Queued as
`mirrorfuse1` and `circslot1`; you know the names and the slots.

The three as the reviewer met them
(`docs/notes/2026-12-19/review-ci-mirrorframe1-report.md`, "Main has it
too"):

1. A circular Pattern about a picked axis, at an angle of 80 or a
   count of 2: "copy 4 … is gone". The reviewer puts it at the slot
   naming.
2. A copy fused to its original (an Across mirror on the boss's side
   face, the coplanar tops merged): the row is named by the original's
   merged face and is unmarked; Keep unticked fails with "the end of
   Extrude 2 is gone", though the copy's face is there.
3. A repeat deleted alone: "Sketch 3: the end of Extrude 2 is gone.
   Pick a flat face." The original's face is still there.

**The question:** when does a row on a copy's face say "is gone" for a
face that is there, or build somewhere else; what causes each; what
would each repair move.

**No stop on what you find.** The stage stops only where it cannot
measure. A row that builds **in a wrong place with no word** is not
this stage's sentence but worse: it goes into `stage1_other.tsv` with
its cell and its hand place, first in the report, and the stage goes
on.

- **The replay,** through the model's door, on `main` and on your
  head: the three above by the reviewer's steps, the sentence and what
  is built.
- **The class, `stage1_gone.tsv`.** Copies: a Mirror across a face and
  across a plane, of a feature and of a whole body, Keep ticked and
  not; a linear Pattern; a circular Pattern about a picked axis and
  about an origin axis, counts 2 to 6, angles 30, 45, 60, 80, 90, 120,
  180, 270 and 360; one repeat inside another. Where the copy stands:
  apart from the original; touching it; fused with it so that coplanar
  faces merge; overlapping it. The row on the copy's face: a Sketch, a
  Hole, a Plane, an Extrude, a Cut. The edits: Keep toggled; count,
  angle, spacing and offset changed; the repeat deleted alone;
  Suppress and Resume; undo and redo; save and reopen. For each cell,
  on `main` and on your head: **right** (built on the copy's face at
  its hand place); **wrong place**; **failed, and true** (the face is
  really gone); **failed, and untrue** (the face is there), with the
  sentence.
- **The cause** of each untrue kind, file and lines: the slot's number
  for a circular copy; the name of a merged face; what a deleted
  repeat leaves in the name. `cause_gone.txt`.
- **The reach:** the tracked parts and the demo fixtures with a row on
  a copy: how many are named by a merged face, how many fail, with
  what sentence.
- **Private options,** priced as in your earlier tables (untrue to
  right; untrue to true; right to changed; bytes of a saved file
  changed; the model's and the engine's tests that touch names;
  whether a file written by `main` still opens as on `main`, N-510).
  Recommend one for each cause.

## Rules

As in round 3: the sandbox is on (no window, no demo script, no
process listing). After the guards nothing is committed; a private
change lives in a copy under your folder, and `git status --short` is
empty when you hand back. `git apply` or `/usr/bin/patch`, never the
bare `patch`. One heavy run at a time, four threads. A part you keep
is named `.solid.unchecked`.

## Hand back

`report5.md` in your folder and your last message the same text:
start and end from `date`; the guards; anything in `stage1_other.tsv`;
the replay; the class with its counts by copy, by where it stands and
by edit; the causes; the reach; the options with a recommendation;
every probe not run; `git log --oneline c585d5d5..HEAD` and
`git status --short`.
