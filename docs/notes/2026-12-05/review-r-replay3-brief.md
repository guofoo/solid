# Review R, third read: what changed on `holes6` after G1 and G2

To reviewer R. Your second replay held `holes6` on G2 (a command lost by timing) and G1
(a sentence said twice), with two small ones. The engineer has answered them and
merged `main`, which now holds the kernel's repair (`kernel1`). Read and run only what
changed, read-only as before.

- What was sent: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-followup-3.md
- The hand-back, with the architect's reading:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-handback-4.md
- In `.worktrees/tester`: `git checkout --detach 1255dc7b`, then build. The changes:
  `git diff d809f865 1255dc7b -- app crates demos` (17 files, 485 lines in, 78 out;
  new: `app/src/patterns/source.rs`, `app/src/patterns/tests/source_timing.rs`,
  `app/src/tests/status.rs`). The merge of `main` is `a676599e`.
- The report goes to your scratch folder as `review-r-replay3.md`.

## What to do, in this order

1. **G2 on the window**: your `merge6.py` presses again, ten of them, at once after the
   row is selected and after the final answer: the row made every time, the saved file,
   the status. The same for Linear Pattern and Mirror of that row. The engineer says a
   pattern of a row that cut some of its holes now "repeats every nominal drill" (6 of
   12 on your part): the volume against a hand figure, and the count. A row that cut
   nothing: "Circular Pattern was not made: Row 5 cuts no hole. ...": is it said every
   time, and is anything saved?
2. **Is the cause the one given?** Read `app/src/patterns/source.rs` and the source
   stage in `patterns.rs`: one route to the row's body for Linear Pattern, Circular
   Pattern and Mirror, or still two? Is there another command that asks for a row's
   body before it acts and still goes the old way (a pattern of a pattern, a Mirror of
   a Mirror, Whole body ticked, Fillet or Chamfer on a failed row's part)? One step to
   the side on the window for each you find.
3. **The timing table** (`source_timing.rs`, 27 cells): does it hold the worker and
   wait for facts, never on the clock? Put the repair back: the engineer says 18 fail.
4. **G1**: your `merge5.py` again; the status after each exit, once and with stops. The
   invariant (`app/src/tests/status.rs`, 47,875 statuses): what does it run over, and
   with the repair out does it fail (6 of 6)? Does it weaken anything (a sentence that
   SHOULD be said twice because it is of two rows)?
5. **The two small ones**: the tilted mirror's sentence, the one writer of a length and
   an angle ("0.0001 mm", "turned 0.0005°"): any place the old forms are still said
   (grep the tests and try three of your seat parts).
6. **The kernel under the Holes**: `main` now builds two bores a few tolerances apart
   where it dropped one. `crates/model/tests/hole_copies.rs` and `review_r.rs` changed
   in this round: what, and is each change what a ruling asks or what the kernel now
   does? Your close-bore cells (step3.py, r 1/5/25/50, 1.6e-4 to 2e-3; step3c.py
   below the constant) on the new head: any number that moved.
7. **No loss of work**: your reopen-and-save checks and STEP round trips on the new
   head.
8. **The runs**, once: the engine's tests; the model's `hole_copies` (3,740 cells),
   `patterns`, `holes_from_planes`, `review_h_grid`, `sketch_holes`; the app's whole
   test crate (914 by the engineer); `tools/gate/volumes.sh`; `tools/gate/demos.sh` on
   every demo.

## Rules

As in your earlier briefs: read-only, private copies for repairs taken out; the hidden
window only, on a copy of a file, with private data and lock folders; `quit` and never
kill; never a `solid` process you did not start; no network, no installs;
`CARGO_BUILD_JOBS=6`; the machine is shared by five workers; times from `date`; wait
for your own runs to end.

About fifty minutes.

## What to hand back

At most 250 words: first line **"Clean"** (no loss of work, no wrong part or number, no
command whose outcome depends on when it is pressed, no sentence that is not true or
said twice) or what holds the merge; the findings worst first, a line each; the ten
presses; the repairs put back; the kernel's effect on the Hole tables; the runs; the
path of the report, which lists every probe not run and why. Hand back as before; if
that way is closed to you, send the same text with SendMessage to "main".
