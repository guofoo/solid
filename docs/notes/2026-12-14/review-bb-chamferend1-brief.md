You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. This is review BB:
one repair, `chamferend1`, written by another engineer (a Codex agent). You wrote none of
it and you start without its author's context. You read it and run it; you change nothing
and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/audit   (branch `trial/chamferend1`: the branch's head `cb2d6f07` with `main` merged into it by the architect, `d849eebf`)
    evidence folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBB/

Read first, in this order:

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. Every line binds you, the ones about starting the app above all.
2. `docs/DECISIONS.md`, rows N-315 and N-319 (in the main checkout,
   `/Users/edwardtan/git/solid-new/`, which you read and never build in or edit).
3. In `/Users/edwardtan/git/solid-new/docs/notes/`: `2026-12-13/chamferend1-stage1-brief.md`,
   `2026-12-13/chamferend1-stage1-handback-codex.md` (what was measured),
   `2026-12-13/chamferend1-stage2-message.md` (what was ruled and asked), and
   `2026-12-14/chamferend1-stage2-handback-codex.md` (what the engineer says it did; long:
   the message at its head, then the detail).

## The repair

A Chamfer on a straight edge that ends at a curved wall (a cut by a conical Loft, by a
revolved arc) was shown as an approximate body that said its exact surface had failed its
triangle check, and in the first report its bevel ended short of the wall. Measured: the
kernel's bevel is right; the facade's triangulation of the bevel's plane took two trim
ends close together for a pole and dropped a corner. The repair is three lines in
`vendor/csg_brep_model/src/tess.rs` (a plane has no pole) with two facade tests
(`vendor/csg_brep_model/tests/corners.rs`). **That facade change is read by the architect
in person and is not yours to review** (it is accepted: the corpus of 829 bodies is
unchanged by it, and no pole is ever inserted on a plane in it). Yours is everything
else: `crates/model/tests/chamferend.rs` with `chamferend/cells.txt` (ten walls by two
finishes by three sizes, plus cells; 114 lines), the changelog's piece, and what a person
sees on the window.

`git diff main...cb2d6f07` is the branch's own work. The trial merge's only conflict was
the changelog (both sides added entries at the same two places; both kept).

## What a review is here

- **Your first line** is "Clean by N-101" or "Not clean" and which fault (N-284). A review
  is clean when it confirms no loss of work and no wrong part or number.
- **You judge the branch** (N-322). A fault that is `main`'s by a route this branch does
  not touch is reported apart, under "Of main", with how you know (the same on a build of
  `main`), and does not decide your first line.
- **Replay the known fault** on hidden windows of the trial merge's release build: the
  part of the first report (the block cut by a conical Loft; the engineer's detail names
  its file and how it is made), Chamfer 1 mm on the top edge that ends at the wall: the
  body is exact, nothing is said of an approximation, the bevel reaches the wall (a
  frame), and the volume removed is the hand figure (22.625 mm3; check the arithmetic
  yourself from the table's own method, do not take the figure). Then the same with the
  repair out (the three lines removed in your worktree, the tree restored and confirmed
  clean before any other run): the approximation comes back and six cells of the table
  fail on content.
- **Are the table's hand figures hand figures?** `cells.txt` gives, for each cell, the
  volume removed, "by hand", and the difference. Read how `chamferend.rs` makes "by hand"
  (an integral of the corner up to the wall): is it independent of the body it is compared
  with? Check four cells by your own arithmetic or your own numerical integral, one on
  each of a plane wall, the conical Loft, the revolved arc and the torus arc.
- **The 23 cells that still miss** (the faceted revolved circle): are they all of that
  one kind, and is each said to the person as approximate (never an exact body with a
  wrong volume)? One on a window.
- **The test and the clock.** `chamferend.rs` imports `Duration` and `Instant`. A test
  here waits for something it can observe, up to the seconds in
  `tools/gate/hang-seconds`, and never depends on the clock otherwise. Say what it uses
  them for.
- **Go one step to the side**, by parts of your own making on the window: the Chamfer at
  the other end of the edge and on both ends at once; a Fillet where the Chamfer was; a
  Chamfer of 0.1 and of 5 mm (larger than the wall's reach); the same edge after the
  Loft's circle is edited so the wall moves (does the bevel follow, is anything said);
  Undo, Redo, save and reopen of the chamfered part (the volume the same to the digit).
  And the two command-line exports of that part
  (`solid --export-step in.solid out.step` and `--export-stl`, the only forms allowed):
  do they succeed and is the STL's volume the body's.
- **The record on the trial merge.** `main` took `refsay1` after this branch last merged
  it, and `refsay1`'s table may hold a cell that records this very Chamfer as it was
  (approximate). Run the model's `refsay`, `refgone` and `chamferend` suites on the trial
  merge. A cell that now differs because the Chamfer is exact is expected and is a
  finding to report with its old and new words (the engineer changes the record by the
  rule, not you); a cell that differs otherwise is a fault.
- **The changelog's piece**: each sentence against what you saw. Its "Still open" list
  stands far from its heading; say so, I move it at the merge.
- **Runs**, serial, release, offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`: the
  three model suites above; the facade's two new tests
  (`cargo test --release --offline --manifest-path vendor/csg_brep_model/Cargo.toml --test corners`);
  the app's `edge_edit` tests; `tools/gate/demos.sh` for v0.12, v0.24 and v0.34;
  `tools/gate/volumes.sh`. The engineer ran the whole engine and model crates, 82 app
  tests and all 34 demos on its head: do not repeat those.
- **List every probe you did not run**, and every one you ran, with counts and seconds.

About two hours. If a probe would take you past two and a half, list it as not run.

## The hand-back

Your last message is the report (also write it as `report.md` in your evidence folder if
you can): the first line as above; the replay and the put-back; the four cells you
checked by hand; the side steps, by part and figure; the record's cells on the trial
merge; the runs; "Of main" if anything; what you did not run. Every hidden window you
started is ended with the remote client's `quit` and confirmed gone. Say plainly what
failed and what was skipped.
