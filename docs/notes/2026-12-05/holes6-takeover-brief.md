# holes6, taken over: one wrong count and three small things, then it merges

You are taking over the branch `holes6` (repeated Holes: a row, a pattern or a mirror
of Holes builds what cuts, says what it left out, and fails only when it made nothing)
in the worktree `/Users/edwardtan/git/solid-new/.worktrees/v017`, head `8bcd35f9`,
clean. You wrote none of it. Its engineer (a Codex session) was stopped by its
provider's usage limit during its final runs and cannot be resumed; the branch has
been read at that head by the reviewer who has followed it through four reads.

Read first, whole:
- `/Users/edwardtan/git/solid-new/AGENTS.md` (the project's rules).
- The fourth read: `/Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-r-replay4.md`
  (it says what the last round did, and its verdict is your work). Its probes, logs and
  parts are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/` (`probes/chain4.py`,
  `side4b.py`; `replay4/chain-Lin-Mir-quick-1.solid` is the part of finding 1).
- Decisions N-104 and N-116 in `docs/DECISIONS.md`, and the last ruling sent to the
  branch, `holes6-followup-4.md`, beside the report.

Your scratch folder: `/private/tmp/claude-501/s/283008210176/scratchpad/holes7` (make it).

## What stands

The reviewer confirms the last round's design: a part's body is decided in one place
below the commands (the Hole row's own build, `land` in `crates/engine/src/bindings.rs`),
no caller has a second answer, a command pressed early waits and is never dropped, and
the settled status after a command is the receipt of the row it made. A timing table
of 612 cells walks the visit's own list of tools. Chamfer is made 18 times of 18;
every repeat is on its hand figure but the one below. Do not redesign any of this.

## What holds the merge

**1. A copy that cuts is counted as cutting nothing** (wrong count, wrong sentence and
a wrong part; older than the last round). On the reviewer's `over-deep-pocket`: Row 5,
then Linear Pattern (13 mm, 3), then Mirror on the Right plane. Mirror 1 says "9 of 12
holes cut ... the hole at point 5 of its seed row lands where Linear Pattern 1 has
already cut, and removes nothing more". That drill (x=6 mirrored to x=-6, radius 2)
lies partly over the drill at x=-7 and partly over the pocket, and the part of it over
neither is 1.501 mm2 by 5 mm = 7.51 mm3. With it, the part is 62682.31 mm3 by hand; the
window builds about 62690 (62689.82 without it). The reviewer points at
`Bindings::overlap` (`crates/engine/src/bindings.rs`, about line 1338) through
`hole_copies::parallel_removes_material`, and found two near relatives right (a copy
over ONE earlier drill), so the fault needs a copy near two earlier cuts.

- **First reproduce it and find the cause**: what `overlap` is given for that copy,
  what it compares it with (one earlier cut at a time? the nearest? the stock?), and
  why two neighbours make it answer "nothing".
- **The rule**: whether a copy removes material is one question asked of the stock as
  it stands when that copy is drilled: everything already cut, together. It is never
  answered against earlier cuts one at a time. A copy that lies partly over what is
  already cut and partly over material is a cut, and is counted, built and named so.
  The allowance below which a cut "removes nothing more" stays what it is (0.0005 mm3)
  and is compared with what the drill removes from that stock.
- **Held by** a table generated from lists, of real documents, in
  `crates/model/tests/hole_copies` beside the others: what the copy lies over (one
  earlier drill; two earlier drills; a drill and a pocket; a drill and the part's
  edge; a pocket alone; two drills and a pocket) by how (wholly inside what is cut;
  partly over material by a sliver just over the allowance and by a tenth of its
  disk; just touching) by the repeat that makes the copy (a row, a Linear Pattern, a
  Circular Pattern, a Mirror, a Mirror of a pattern). Each cell asserts the count,
  that the built volume equals a hand figure (the lens of two circles, worked in the
  test's own comments) to the part's exactness, and the sentence. With your repair
  taken out the table fails: the count by cell kind in the hand-back. The reviewer's
  part is a cell: 10 of 12, 62682.31.

## Three small things, in one further commit each

2. The settled-receipt invariant (`tests::status::receipt`, called from
   `publish_build_notices` in `app/src/replies.rs`) runs only for a document with no
   path, and every window has one. It runs for every document.
3. Save's "Saved ..." is replaced by a build's notice that arrives after it (2 of 2 in
   the reviewer's `side4b.py edit-circ-save`; once in twelve chained runs it was never
   seen). A receipt that is not a row's (Save, Undo, Redo) is followed by a notice,
   not replaced by it: one rule for "what a notice may do to the status that stands",
   in the one place that publishes notices, and the status invariant gains it.
4. "Waiting for the body of Circular Pattern 1 before running the command" is said
   with and without a final stop: one writer.

## Then

`git merge main` (it will hold the kernel's second repair, `kernel2`, if that has
merged by then: `vendor/` changes under you and nothing in it is yours to touch; say
whether any Hole table moved). Then the runs, once, **one at a time**: build every
target; the engine's tests; the model's `hole_copies`, `patterns`, `holes_from_planes`,
`review_h_grid`, `sketch_holes`; the app's whole test crate; `tools/gate/volumes.sh`;
`tools/gate/demos.sh` on every demo. The timing table takes about forty minutes here:
plan for it, and never run two tables side by side (the last engineer ran five and
put the machine at a load of a hundred).

About two hours. If finding 1's cause is not what the reviewer suspects and the rule
cannot be had in that time, hand back "No" with what stands in the way.

## Rules that are not negotiable

Work only in your worktree and your scratch folder; never edit the shared checkout
`/Users/edwardtan/git/solid-new` in place; commit on the branch `holes6`, never rewrite
its history, never push. `../mp/makepad`, `../mp/relax` and `../solid` are read-only;
nothing under `vendor/`; no network requests, no installs, no new crates. UI code
reaches geometry only through `engine`; the UI thread never blocks. By hand the app is
started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file,
in your scratch folder> > app.log 2>&1 &`, always with a file path, and stopped with
`./target/release/solid-remote <pid> quit` (confirm with pgrep that it has gone);
never kill or pkill; never touch a `solid` process you did not start. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path. A test waits for something it can observe and never on the
clock; a check that a body is exact uses the display worker's final answer; a test
takes its temporary folder from `TempPlace`. A repair is done when its test fails with
the repair taken out. Times from `date`. Honest reporting: a failure is a failure, a
check not run is not run.

## What to hand back

At most 300 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `8bcd35f9`; finding 1: the cause in two sentences, the rule as built,
the table's lists and cells, how many fail with the repair out, the reviewer's part
now (count, volume, sentence); findings 2 to 4 in a line each with what fails when
each is taken out; whether `main` held `kernel2` and what moved; every sentence and
expectation that changed, old and new; the runs with counts; what is left.
