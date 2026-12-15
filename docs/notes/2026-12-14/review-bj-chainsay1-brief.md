# Review BJ of `chainsay1`: the brief (to a fresh Codex reviewer, gpt-6.3-astra, high effort), 2026-12-14

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. You review one
branch, `chainsay1`, which you did not write. This is review BJ. You repair nothing and
commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA   (branch `trial/chainsay1`, `aced0cc0`: `main` with `chainsay1` at `043147d8` merged in; the merge was clean)
    report folder: /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-chainsay1/   (the report is `report.md`)

The rules of the house are at the end of this brief. Read them first; every line binds
you. Three of your own. **The binary has no `--help`: `solid --help`, `solid` alone or
any flag it does not know opens a real window on the owner's screen.** The app is started
only hidden: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours>
<worktree>/target/release/solid --remote <a file path>`, driven with
`target/release/solid-remote <pid> ...`, ended with its `quit` and seen gone with pgrep;
never `kill` or `pkill`. **Never Open, Import STEP, Save As, Export STL or Export STEP,
and never Save on a document without a path**: each opens a panel of the system on the
owner's screen. And every cargo command and gate script has `CARGO_BUILD_JOBS=4
RUST_TEST_THREADS=4` in its environment.

## What the branch is

A Fillet or a Chamfer made on one edge runs on round the edges tangent to it: that is
the rule, and the part built is right. The window did not say so: a designer picked an
edge of 8 mm, read "1 edge, 8 mm in all" and "Created Fillet 2", and got seven edges
rounded, 141.115 mm of them (the fifteenth by-hand session's first finding). `chainsay1`
makes the window say how far a finish runs: before the build wherever a finish's picks
are spoken of, in the receipt, and on the row after the build. Read, in
`/Users/edwardtan/git/solid-new/`:

- `docs/DECISIONS.md`: N-339 (the six laws), N-340 (what is said before a build is the
  rule's reach, what is said after it is what was built), N-322 (a review judges its
  branch: a fault of `main`'s by a route the branch does not touch is reported and does
  not hold the branch), N-284 (your first line), N-101 (what clean is: no loss of work
  and no wrong part or number), N-342 (the app's whole crate on the trial);
- `docs/notes/2026-12-14/`: `chainsay1-stage1-brief.md` and
  `chainsay1-stage1-handback-opus.md` with `chainsay1-stage1-evidence/` (the measurement:
  the by-hand part, 30 rows of parts, the figures by hand); `chainsay1-stage2-message.md`,
  `chainsay1-stage2-stop-handback-opus.md` and `chainsay1-stage2-answer.md` (the part
  where four tangent edge ends meet and the kernel refuses the finish);
  `chainsay1-stage2-handback-opus.md` (what the engineer says it did);
  `chainsay1-branch.solid.unchecked` (that part);
- the engineer's folder `/private/tmp/claude-501/s/283008210176/scratchpad/chainsay1/`
  (its parts under `parts/`, its tools, its put-backs).

The code: `app/src/finish.rs`, `app/src/finish/reach_table.rs` (the table: 8 parts by 6
routes by 2 tools) with its parts under `app/src/finish/reach_parts/`,
`app/src/parts.rs`, `app/src/refresh.rs` (`refresh_edges_said`), `app/src/state.rs`,
`crates/model/src/document/finish_edges.rs` (`FinishReach`), one line each in the
engine's `lib.rs` and `exact/recipe.rs` (a run's length). `git diff main...chainsay1`
is the whole of it.

## What to do

**1. The by-hand finding, on hidden windows of the release build of the trial.** The
by-hand part (`s11-f2.orig.solid` in the engineer's `parts/`): Fillet, click the 8 mm
edge: the line says the pick and that the finish runs on, with 7 edges and 141.115 mm;
Return: the receipt says it; when the build's answer arrives the row says it with no
pick between; the volume is 17344.726. The same with Chamfer and from Edges and Use
Pick. Once on the last tag's binary
(`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`): "1 edge, 8 mm".

**2. The count said before is the count built.** This is the law a wrong number can
hide behind. On parts of your own, not the table's: count for yourself, on the built
body, which edges were rounded (by the volume against a hand figure, by measuring, by a
picture), and compare with what the line before said and what the row says after.
Try at least: several picks on one run; picks on two runs; a pick whose run is itself
alone (is anything said of a run then?); a closed loop; an arc tangent to a line within
and just outside the tolerance (0.02 degrees, 1 degree); a run that passes a corner
where three or four tangent edge ends meet; an edge of a patterned or mirrored feature; a
part of two bodies. **An exact body whose line before names a run the build did not
make, or a row that names another count than the body shows, is a finding.**

**3. Nothing said of a body that is not the one the finish is made on** (law 4). The
row's line reads the body before the finish, from the history or from a copy kept while
that body's recipe is unchanged. Try to make it stale: change an earlier feature so that
the run gets longer or shorter (a width, a radius), suppress and enable a feature before
the finish, put a feature in before it, Roll Back and Roll Forward, Undo and Redo, save
and reopen. After each, when building has stopped: is the row's count and length that of
the body as it is now? Does an old length ever stand?

**4. After the build's answer, no run the build did not make** (N-340). The part of
`chainsay1-branch.solid.unchecked` and a failed finish (a radius too large): before,
the rule's reach; after, the picks and the clause, with no count and no length, on the
row and on the bar. Then the door this opens: the bar is said again when the answer
arrives. **Do something else before it arrives** (select another row, rename, start a
tool, Save): is a newer sentence on the bar ever replaced by the old receipt said again?
Is anything of the first receipt lost that should stay (a row's notice, "Created Fillet
1")? Is it said once?

**5. The bar's fit.** The new sentences are long. At 1320, 1000 and 760 points wide:
within three lines, ending on a whole word or number, nothing else on the bar pushed
out that was shown before (compare with `main`: build it in a worktree of your own for
this, removed afterwards).

**6. The put-backs**, each alone, failing on content and not on a wait: the line before
out (the engineer says 40 cells), the receipt out (20), the refresh at the answer out
(56), N-340's rule out (16, with "4 edges, 122.832 mm" said of the branch part). In a
copy (`git archive HEAD | tar -x -C <a folder of yours>`), or in the worktree with the
tree restored before the next run.

**7. The table and the changed tests.** Are the table's expected counts and lengths
figures typed from a hand calculation, or the answer of the code under test read back?
`crates/model/tests/fillet_runs_on.rs` and `app/src/refresh/tests/bar_fit.rs` had
expectations changed to the new words: is each change only that?

**8. The changelog's piece** (it sits under v0.34.5 on the branch and moves under the
next version at the merge): true as written, its limits included?

## Runs (release, offline, four threads; count and seconds for each)

- **The app's whole crate on the trial**, once, started at the beginning as a task
  beside your reading (about two and a half hours):
  `cargo test --release --offline -p solid --no-fail-fast`. The engineer ran it one
  commit earlier, with one failure of its own that it then repaired and two that were
  `main`'s and are repaired on `main` since. `main` has no test known red today: a
  failure is the branch's until you show the same on `main`.
- The guards that read the sources (the house rules give the command).
- The model's `fillet_runs_on`, `refgone`, `refsay`, `finish_ties` and
  `every_tracked_part_round_trips` (the branch adds five parts under
  `app/src/finish/reach_parts/`); the engine's whole crate.
- `tools/gate/volumes.sh`; `tools/gate/demos.sh`, all of it, as it stands.

## The report

`report.md` in your folder, and its substance as your last message in at most 600 words.
**The first line is "Clean by N-101" or "Not clean" and which** (N-284). Then: each of
the eight, what you did and what it showed, with the figures and the files; the
put-backs with counts; the runs; a fault of `main`'s that you met, apart; **every probe
you did not run**. Every hidden window ended with `quit` and seen gone; the tree clean
and nothing of yours running. The piece is for v0.34.6: no tag waits for this read.
