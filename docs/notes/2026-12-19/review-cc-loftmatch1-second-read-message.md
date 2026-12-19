# Review CC of loftmatch1, the second read: the message, 2026-12-19 (decision N-492)

You are the reviewer of `loftmatch1` (review CC). Your first read, at
`6ac97f5b`, was not clean on five items (decision N-482). The engineer's
round 3 is in. This is your second read, of the head `ae492320` in the
worktree `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`.

## What came in

- The engineer's report, whole:
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/loftmatch1-round3-report-opus.md`.
- Its tables, logs and the ten files as it used them:
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/loftmatch1-round3-evidence/`
  (`round3_picks.tsv`, `round3_shown.tsv`, `round3_seam.tsv`,
  `round3_chord.tsv`, `takeouts.log`, `table_a.py`, `ccten/`). The same
  and more are in its own folder,
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/r3/`.
- The message it worked from, with laws J (c) and J (d):
  `/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/loftmatch1-round3-message.md`.
- Six commits on `6ac97f5b`: `ac9bf1ec` (the seam), `6a4663ea` (the chord
  bound), `118ebeed` (saved finishes carried: the new
  `crates/engine/src/loft_before.rs`, `finish::carried_picks` in
  `crates/engine/src/finish.rs`, four lines of
  `crates/engine/src/mesh_engine.rs`), `82c03ffd` (flat faces told to the
  display, a slight twist's volume: `crates/engine/src/sections.rs`, and
  one line of the recorded `crates/model/tests/loftnames/faces.txt`),
  `c5e0a351` (tests: `crates/engine/tests/loft_saved_finishes.rs`,
  `crates/engine/tests/loft_joining.rs`), `ae492320` (the changelog).
  Nothing under `vendor/`. `digits.rs` and `display.rs` are not changed.

`main` has moved since your first read (it now holds the merge of
`finishsay1`). The branch merges with it without a conflict; the merged
tree is mine to run. You read the branch's head, and you compare with
`main` as it is today for "main has it too".

## What a second read is

1. **Replay each finding of your first read on the head**, with your own
   files and your own harness, not the engineer's: the ten saved
   finishes; the three figures out of their step (`tiny`, the `-aux`
   part, `tilt-hole`); the seam beside a corner at 45 degrees; the chord
   of a steep twist; the changelog's sentences.
2. **Put each repair back out** in a private copy in your folder (never
   in the worktree) and see the engineer's test for it fail on content:
   the five rows of its take-out table.
3. **One step to the side** of each, and of what the repairs touched
   (below).
4. **List every probe you did not run.**

The first line of your report is `Clean` or `Not clean`, by the owner's
definition: clean confirms no loss of work and no wrong part or number
**that `main` does not have**. A fault `main` has too is listed apart,
under its own heading, and does not make the read not clean.

## Four things I ask for by name

**A. The Chamfer's end wedge. A table first; the rule is the one you
already have.** The engineer reports that every Chamfer carried to the
edge of length sqrt(725) (the `broken`, `slope` and `tilt` stocks: 84
generated rows and three of your ten files) builds on the right edge and
0.008333 mm3 over its hand figure, written "about 14996.643" against
14996.634272 with a doubt of 0. It gives the cause as `straight_tool`
(`crates/engine/src/finish.rs`, line 413 on the branch, 396 on `main`),
which cuts the tool square at the edge's ends and leaves a wedge where
the edge meets an end aslant. I have read the diff: the branch does not
change `straight_tool`. Its own test allows the difference
(`CHAMFER_END`, `crates/engine/tests/loft_saved_finishes.rs:40`).

I have not measured what `main` writes for these files. So, before any
judgement, a table `read2/chamfer_end.tsv`: for each of the three
Chamfer files, and for six generated rows of your choosing (two per
stock, one bare and one with a row between), built by `main` as it is
today and by the head: the route (exact or triangles), the mesh's own
volume, the doubt, the written figure, and a hand figure of the shape
that build makes (for `main`'s older joining, work it from `main`'s own
triangles' corner points, not from the branch's shape). And one control
on each build: a fresh Chamfer, on the triangle route, on a straight
edge that meets an end aslant, on a body whose shape `main` and the
branch agree on.

Then the rule you were given at the first read, applied row by row: **a
last written answer that was within its step on `main` and is out of its
step on the head is the branch's**, whatever file the cause lies in, and
is a finding. A row that is out of its step on `main` too, by the same
wedge, is `main`'s: list it apart. Say also what the wedge is as a
shape: where on the part, how large, whether a person sees it.
And check the test's allowance cannot hide a pick that lands on another
edge: what is the smallest difference a wrong edge would make, against
the 1/120 it allows.

**B. The picks that are not carried.** 198 rows that `main` built are
refused on the head: 33 picks on creases of `main`'s shape in the last
pair of the stock of four squares turned 0, 10, 20 and 65 degrees. This
is ruled (law J (c), N-482): a stored point that lay on no side edge
from a corner is not carried and keeps the sentence "The edge is no
longer at the stored point. Pick it again." I ask you to check the
boundary with your own arithmetic, not the engineer's `table_a.py`:
every pick that `main` built and the head refuses lies on no old side
edge from a corner; no pick on an old corner edge is refused; no refused
pick changes the body anywhere (the body is the body without that
finish); the row says so; opening changes no byte. Give the count of
`main`'s built picks the head refuses, in all, over a table of your own
that includes a stock the engineer's lists do not have (five or six
sides, or a turn past 45 degrees in the first pair).

**C. The recorded face names.** One line of
`crates/model/tests/loftnames/faces.txt` changed: the Loft of three
squares (20, 14 and 10) had 6 faces, four of them `curved`, on `main`
and at your first read; it has 10 now, eight of them planes. Check that
it is true of the shape. Then the step to the side: **a pick that names
a whole face**, saved by `main` on one of those four sides, opened on
the head. At least: a Shell that opens that side; a Hole on it; a
Fillet or Chamfer on the crease at the middle section, if `main` offers
one there; a Mirror or a sketch on it, if `main` allows either. For
each: what `main` built, what the head builds, the volumes against a
hand figure, and whether a row that now does something else says so. A
saved part that opens to another shape with no word is a finding.

**D. What the engineer did not run**: `main`'s own figures for
`tilt-shell` (the head shows 3143.356751 with a doubt of 0 against about
3143.356479; it says stage 2 was the same) and a hand figure for
`slope-hole` (14998.448024 +- 0.000104). The same rule as A.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` on every cargo command, release,
offline. On the head: the engine's whole crate with `--no-fail-fast`;
the model's five Loft binaries (`loft_grids`, `loftcopies`, `loftnames`,
`loftsides`, `sweep_loft_draft`; `loft_grids` took the engineer 1,289 s);
the two corpus tests (`every_tracked_part_round_trips`,
`every_part_builds_to_the_recorded_table_of_volumes`);
`tools/gate/volumes.sh`; the app's guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`).
The app's whole crate and the demos are mine, on the merged tree.

## Rules, as at your first read

The common rules: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
The worktree is read-only to you: every changed source lives in a
private copy under your folder,
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/`,
and what this read adds goes in `read2/` there. You commit nothing. The
app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the
remote client's `quit`; never `kill` or `pkill` in any form, signal 0
included. The `solid` binary has no `--help`: `solid --help`, `solid`
alone or an unknown flag opens a real window on the owner's screen.
Never Open, Import STEP, Save As, Export STL or Export STEP on a window,
and never Save a document without a path. No wait on a file or a
process without a bound and an end you can reach. `patch` in this shell
is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. A part you keep is named `.solid.unchecked` unless you
have opened it on `main`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the head does not start, stop and say what you had.

## The report

`read2/report.md` in your folder, and the same as your last message:
the first line; the replay of the five findings; the take-outs with
their panic lines; A, B, C and D each with its table's name and its
counts; "main has it too", apart; the runs with exit, passed, failed,
ignored and seconds from `date`; the windows you started and how each
ended; every probe you did not run; `git status --short` of the
worktree.
