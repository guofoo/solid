# Review R, fifth read: `holes6` at `66fa1411`, after its takeover and three merges

To reviewer R. Your fourth read held `holes6` on one wrong count (a Mirror of a Linear
Pattern leaves out a drill that cuts) and three small things. A Claude engineer who
wrote none of the branch took it over, repaired them, and then took in three other
pieces of work that had merged meanwhile: the kernel's second repair, Circular
Pattern's axis (`cpaxis`), and the fillet at the foot of a boss (`fillet2`). It says
"Can this be merged: Yes". This branch is what the version in work waits for. You
read it and run it, read-only as before: you fix nothing and commit nothing.

- The hand-back, with the architect's reading at its end (it names what you are asked
  to settle): /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-takeover-handback.md
- What the engineer was held to: `holes6-takeover-brief.md` beside it. Your own
  fourth read: `review-r-replay4.md` there.
- The other sides of the merges, described: `review-x2-cpaxis.md` (with its probes in
  `review-x2-probes/`) for Circular Pattern's axis; `fillet2-handback-2.md` and
  `review-u-replay.md` (with `review-u-replay-work/`) for the fillet.
- In `.worktrees/tester`: `git checkout --detach 66fa1411`, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
  The work is the commits after `8bcd35f9`: `a50cb05a` (finding 1), `efab90f9`
  (finding 3), `eb11b567` (finding 2), `3f4ee3b1` (after the `cpaxis` merge), `6f960fdb`
  (the timing table after the `fillet2` merge), and the merges themselves, whose
  resolutions are work too: `0930b192` (`cpaxis`), `c211c5f6` (`main` with `fillet2`).
  `git show --diff-merges=dense-combined 0930b192` shows what a merge changed that
  neither side had.
- Builds of `main` to compare with, frozen, each with its `solid-remote` beside it:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5cf94c13/solid (`main` with
  `cpaxis` and `fillet2`, nothing of this branch) and
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-c84ea8e3/solid (`main` with
  `cpaxis` only).
- The engineer's logs and its sweep of the Circular Pattern files:
  /private/tmp/claude-501/s/283008210176/scratchpad/holes7/ (take nothing on trust).
- Your work goes in `replay5/` in your scratch folder, the report beside the others as
  `review-r-replay5.md`.

**One thing will move under you.** `main` takes `fillet2`'s follow-up (`6f0e1412`)
within the hour: a Fillet's or a Chamfer's refusal loses the kernel's trailing status,
and a refusal that was only a status reads "The exact kernel could not make this 3 mm
fillet." The engineer will then merge `main` once more and run the app's crate. You
will be sent that head; it is a merge and at most a line of the timing table, and you
read only that delta at the end.

## What to do, in this order

1. **Your four findings on the new head**, each by the probe that found it, on the
   hidden window as it was found: one line each, "gone", "still there" or "changed to
   ..." with the figure. For finding 4 the engineer says there was always one writer
   and that your probe cut the sentence at 70 characters: is that what you saw?
2. **Finding 1's repair, which is a new measure** (`a50cb05a`,
   `crates/engine/src/hole_copies/section.rs`, 221 lines: what a copy removes, "layer by layer on its
   cross-section", against all the earlier cuts near it together).
   - **The hand figure.** Yours was 63200 − 5·A = 62682.31; the engineer's cell holds
     62682.333 "against 62682.333 by hand". They differ by two hundredths. Work the
     part again and say which is right, and what the window and the exact body give.
   - **Is the measure exact, or bounded, and where does it stop?** Read it. What does
     it answer for: a copy whose removal is just above and just below the allowance
     (0.0005 mm3); a copy that touches an earlier cut along a line or at a point; a
     copy over two drills and a pocket at once; a blind copy whose floor lies inside
     an earlier cut; a copy with a counterbore or a countersink if Hole has them; a
     copy that is not parallel to the earlier cut (a Hole from another plane, a
     Circular Pattern about an axis that tilts it); a copy over a round face? And
     when it has no answer: the old fault was a fallback that said "nothing removed".
     Is there still any route by which "no answer" becomes "removes nothing"?
   - **The count and the sentence, on parts of your own**: ten parts where copies lie
     partly over earlier cuts, by Mirror, Linear and Circular Pattern and their
     nestings: the count, the holes the sentence names as left out, and the volume
     against a hand figure, each to 0.001 mm3 where the body is exact.
   - **The table** (`crates/model/tests/hole_copies/two_cuts.rs`, 121 cells): are its cells generated
     from the lists (6 kinds of what the copy lies over × 4 ways × 5 repeats) and do
     they assert a built volume against a hand figure, or a count only? The repair
     out, in a private copy: the cells that fail (the engineer's figure is 17).
   - **"The stated error of a body that is not exact runs up to 4% short when two
     drills touch"** (the hand-back's last line). Find it: what does the person read,
     on which part, by which steps; is the figure the window states wrong or only
     loose; does the frozen `main` say the same on the same part? Say plainly whether
     it is a wrong number of this branch, a wrong number `main` already has, or
     neither.
3. **Findings 2 and 3's repairs** put back, in a private copy: what fails. One step to
   the side of 3: Save while two builds are waiting; Save then Undo at once; what the
   person reads last.
4. **The merge with Circular Pattern's axis.** Both sides' rules must hold on one
   head: a press waits for its body and gets the one measured answer (yours); the
   axis is never a default and a nested pattern keeps its turned frame (theirs).
   - Reviewer X2's probes, replayed on this head (the axis asked for, the nested part
     at 42229.916, the straight edge as an axis, a coincident axis refused).
   - `3f4ee3b1`: Circular Pattern asks for its axis while a press waits for its body.
     On the hidden window: press Circular Pattern while the body is still building;
     what is shown first, what is asked, in which order; then Escape while it waits;
     another tool; Undo; a click on a tree row; Save. Is anything half-made saved?
   - Every tracked file that holds a Circular Pattern (the engineer swept 44, before
     the `fillet2` merge): opened and saved by this head and by the frozen `main`
     (`5cf94c13`): the bytes, the label, the status, the volume. The engineer says 35
     are the same and 9 differ by this branch's own changes (labels with counts, two
     files at your 47796.602, four now exact): each of the 9 against a hand figure.
   - The three demos that changed (`demos/v0.7.sh`, `v0.11.sh`, `v0.20.sh`, and
     `v0.26.sh` in the merge): read each change. A wait for a button a person also
     waits for is fair; an expectation moved to fit is a finding.
5. **The merge with the fillet.**
   - `combine.rs`: the fillet's names for a nested Fillet or Chamfer moved into
     `Document::nested_body_recipe`. Reviewer U's cases of a fillet inside a pattern
     or a mirror (`review-u-replay-work/`): the pick follows through the edits, the
     file takes version 44 only when it holds a split-junction name, the refusal's
     figure is the exact body's: on this head and on the frozen `main`, the same
     bytes, words and volumes.
   - `finish.rs` and `mesh_engine.rs`: read the resolutions. Is anything either side
     tested now untested (a function gone with its test, a condition kept that can
     no longer be reached)?
   - `6f960fdb`: 39 of the timing table's 612 cells failed on the fillet's new
     sentences and the table now accepts a refusal by its form. Was an expectation
     loosened so that a wrong sentence would pass? Name a sentence that should fail
     the table and show that it does.
6. **No loss of work and no wrong number**, as in every read: your reopen-and-save
   checks, your volumes against hand figures, your close-bore cells, on this head.
7. **The runs**, once, one at a time: the engine's tests; the model's WHOLE test
   crate (the engineer ran five suites of it; the fillet's own tests are in the
   rest); the app's whole test crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh`
   on every demo.

## Rules (as in every brief of yours, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
(`git archive` of the head into your scratch folder, its own target) for faults put
back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network
requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared
by five workers: one heavy run at a time. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> <the binary> --remote <a COPY of a file, in your scratch folder> > app.log 2>&1
&`, always with a file path, and stopped with `solid-remote N quit` (confirm with
pgrep that it has gone); never kill or pkill; never touch a `solid` process you did
not start. The demo scripts and the tests start the app their own way, and that is
allowed. Never press Open, Import STEP, Save As, Export STL or Export STEP in a
window, and never Save a document with no path. Build nothing and change nothing in
the shared checkout /Users/edwardtan/git/solid-new . A check that a body is exact uses
the display worker's final answer. Times from `date`. **Wait for your own runs in the
foreground of your own turn: do not leave a run in the background and end your
turn.** Honest reporting: a probe not run is listed as not run.

About an hour and a half. If time runs short, steps 1, 2, 4 and 7 come first.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewR/review-r-replay5.md , its
first line **"Clean"** (no loss of work, no wrong part or number, nothing a saved file
loses or changes) or what holds the merge. Then the findings worst first, each with
its kind, CONFIRMED or SUSPECTED, the steps and the file, whether it holds the merge
or is small, and whether the frozen `main` has it too; your four, a line each; the
hand figure settled; the measure's limits; the faults put back with counts; both
merges, a paragraph each; the runs; and every probe you did not run, and why. Your
final message (by SendMessage to "main" if your one hand-back is spent): at most 300
words, the first line the report's first line, then the findings in a line each, the
counts, and the report's path.
