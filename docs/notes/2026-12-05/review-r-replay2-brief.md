# Review R, second replay: what changed on `holes6` after your replay, and its merge with `picks`

To reviewer R. Your replay held `holes6` on five findings (F1 to F5); the engineer has
answered them and merged `main`, which now holds the large `picks` change. You read and
run only what changed, read-only as before.

- The findings as sent to the engineer:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-followup-2.md
- Its hand-back: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-handback-3.md
  (logs in /private/tmp/claude-501/s/283008210176/scratchpad/holes6/replay-f/ ; take
  nothing from them on trust).
- In your worktree /Users/edwardtan/git/solid-new/.worktrees/tester :
  `git checkout --detach d809f865`, then build (`CARGO_BUILD_JOBS=6 cargo build
  --release --offline -p solid -p solid-remote-client`). The repair is `8b469dd5`
  (`git diff 606b71a8 8b469dd5`); the merge is `d809f865` (its parents are `8b469dd5`
  and `main` at `1e01e088`; conflicts were in `app/src/combine.rs`,
  `app/src/selection.rs` and the changelog).
- Your scratch folder as before; the report goes there as `review-r-replay2.md`.

## What to do, in this order

1. **Each new sentence, on the hidden window, with your own parts** (`replay/`,
   `replay6/`): is it true, and is its figure the body's? The sentences are now
   "begins inside the part, D mm below the round face along its axis", "begins D mm
   above/below the round face along its axis", "meets the round face D mm off the
   seed's line", "meets the cone at radius R mm (seed radius S mm)", "meets the round
   face at a different angle from the seed", each ending ": it is left out". Quote
   each as the window says it, with the hand figure for D beside it: your `s2-lin-into`
   (1 mm in), `s2-lin-above` (1 mm out), `s2-mir-off-axis` (2 mm in), the Circular
   copies about an axis 1e-3 and 1e-6 off (0.002 and 0.000002 in for the 180 degree
   copy; the 90 and 270 degree copies off the line by how much?), the cone along its
   axis, the ball. How is a D of 1e-6 written, and is it written by the window's number
   writer?
2. **One step to the side for each new sentence**: a copy that is both off the line and
   deeper (which is said, and is it the one a designer can act on?); a cone turned
   about an axis a little off its own; a seed at 45 degrees on the shaft; a Mirror in a
   plane tilted 1 degree. A sentence said where it is false is a finding; a copy built
   where the seat is not the seed's is a wrong part.
3. **F2, F3, F4, F5** replayed: "Copy 2" for the copy turned 0.0000573 degrees (and at
   a whole turn; and what is a copy turned 0.001 degrees called?); the advice at copy 1
   and at copy 2 of `three-points-one-off`; the round-edge sentence's ending; the
   volume and the product counts asserted again (read the test; put one back wrong).
4. **Put the repairs back**, each alone in a private copy: the engineer says 22 of 54
   round-seat cells, both caption tests, the 4 of 6 cell, both edge cells, and eleven
   failures hidden when F5's checks are out.
5. **The merge with `picks`**: read the resolutions in `app/src/combine.rs` and
   `app/src/selection.rs` against both parents (`git show d809f865`, and each parent's
   version of the file). `picks`' rule is that a tool's picks live in its visit and a
   tool's end never changes the selection (`app/src/visit/`); `holes6`'s is that a row
   says once, with a capital, what was cut and what was left out. Is anything of either
   side dropped or said twice? On the window: a failed Hole row selected (your
   over-deep-pocket part), then Circular Pattern opened and left by Escape, by another
   tool, by a menu command and by Delete's Cancel: the selection and the row's words
   after each. A Hole row and a face picked together, then Linear Pattern: what is
   repeated, what is lit in the tree in blue and in amber.
6. **No loss of work**: your eleven reopen-and-save checks and the STEP round trips on
   the new head (`replay6.py`), the bytes compared.
7. **The runs**, once: the engine's tests; the model's `hole_copies` (3,738 cells),
   `patterns`, `holes_from_planes`, `review_h_grid`, `sketch_holes`; the app's whole
   test crate (909 by the engineer); `tools/gate/volumes.sh`; `tools/gate/demos.sh` on
   every demo.

## Rules

As in your first two briefs: read-only, private copies for repairs taken out; the
hidden window only, a copy of a file in your scratch folder, private data and lock
folders, `quit` and never kill; never a `solid` process you did not start; no network,
no installs; `CARGO_BUILD_JOBS=6`; the machine is shared by five workers; times from
`date`; wait for your own runs to end.

About an hour.

## What to hand back

At most 250 words: first line **"Clean"** (no loss of work, no wrong part or number, no
sentence that is not true) or what holds the merge; the findings worst first, a line
each; each new sentence with its figure against yours; the repairs put back; the merge;
the runs; the path of the report, which lists every probe not run and why. Hand back
as before; if that way is closed to you, send the same text with SendMessage to "main".
