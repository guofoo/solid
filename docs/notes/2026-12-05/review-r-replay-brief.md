# Review R, the replay: `holes6` after the engineer's answer to your findings

For reviewer R (the same reviewer who wrote review R). The engineer of `holes6` has
answered R0 to R5 and the case of copies closer than the kernel keeps apart, and says
it can merge. You replay, read-only as before: you fix nothing and commit nothing.

- What the engineer was told (the architect's rulings from your report):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-followup-1.md
- Its hand-back, with every changed expectation, its tolerances and the architect's
  reading at the end:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-handback-2.md
  The engineer's logs are in /private/tmp/claude-501/s/283008210176/scratchpad/holes6/r/
  (`expectations.diff`, `expectations-from-main.diff`, the `M*-mutant.log` and
  `close-mutant.log`, `final-matrix.log`, `demo-words.log`): read them, and take nothing
  from them on trust.
- Your own report, probes and parts:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/ (`review-r-holes6.md`,
  `review-r-work/`), and your scratch folder.
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/tester : first
  `git checkout --detach 606b71a8` there (the branch's head; the round is `71799c52`,
  `dc8715d1`, `72a6ae5d`, `52a914c4` and `d140d306` after `1307bfba`, plus merges of
  `main`), then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- A build of `main` to compare with: the frozen copy at
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid (with `solid-remote`
  beside it). Build nothing and change nothing in the shared checkout.

## What to do, in this order

1. **Replay R0 on the new head**, by the probes and parts that found it
   (`review-r-work/parts/roundseat-*.solid`), on the hidden window, to the saved file
   and the STEP file: the count, the words, the volume against your hand figures
   (27698.200, 27986.267; the engineer's 27861.359 for the countersink, which you work
   out yourself). Then R1 to R5, one line each: "gone", "still there" or "changed
   to ...".
2. **The ruling on a seat, against what the branch now does.** A copy's seat is judged
   against the seed's own seat: built where the copy meets the part as its seed does (a
   Circular Pattern about the round face's own axis, a Linear Pattern along it, a Mirror
   through the axis or square to it), left out otherwise, in words that are true of that
   copy. Read where it is decided (`HoleRow::place_drill`) and its tolerances
   (`tolerances.log`: the entry and the radius to 1e-8 mm, slopes to 1e-12). Then try
   where it might build a seat that is not whole, or leave out one that is: a seat
   hanging 0.01 mm and 1e-6 mm over an edge; a Circular Pattern about an axis parallel
   to the shaft's and 1e-3, 1e-6 and 1e-9 mm from it; a Linear Pattern across the
   shaft; a shaft with a keyway or a flat under one copy; a stepped shaft with a copy
   over the step; a seed on a cone's side (about its axis; along its axis, which is not
   along its side); a seed on a ball (any axis through its centre is the ball's own);
   a Mirror in a plane that holds the axis and in one that does not. For each: what is
   built, what is said, and the volume against a hand figure where every copy is built.
   A sentence said of a copy that is not true of it is a finding.
3. **Copies closer than the kernel keeps apart.** The ruling: such a copy is left out as
   any left-out copy is ("k of n cut", the distance and the copy named), the rest are
   built exact, no error, no triangles; one named constant (`BORE_SEPARATION_MM`,
   1.5e-4). Replay the failing test of the first hand-back. Then the step to the side
   that matters: **is the body right just above the constant?** Bores of radius 1, 5,
   25 and 50 by spacings of 1.6e-4, 3e-4, 5e-4, 1e-3 and 2e-3 mm, Linear and Circular,
   the built volume against the closed form for that many bores, on the branch and on
   `main`'s frozen build. The kernel engineer has measured that `main`'s kernel drops a
   second bore of radius 5 without a word up to about 5e-4 mm, refuses some in between,
   and that the band grows with the radius. A cell that is wrong on the branch and
   right on `main` holds the merge; a cell wrong on both is the kernel's (its repair is
   about to merge) and is listed with its figures, so that the constant can be set from
   them.
4. **Put the faults back** (N-103), each alone, in a private copy: the plane-only seat
   test (the engineer: 32 of 42 cells fail); the close-copy limit removed (18); the
   reviewer's M1, M3, M5 and M6 (319, 2, 3,557 and 1 cells), and say whether the table
   now reports every failing cell and not the first; R1, R4 and R5's repairs. One that
   fails nothing is a finding.
5. **The changed expectations** (the hand-back's list, `expectations.diff`, and
   `git diff 1307bfba..606b71a8` for `demos/` and for assertions): is each change what
   a ruling asks, and does any demo or test now check less than it did? In particular
   the tests whose counts fell (2 of 2 to 1 of 2, 3 of 3 to 1 of 3) at spacings below
   the constant: is the volume asserted still that of what was built, against a closed
   form?
6. **No loss of work**: your reopen-and-save checks and STEP round trips again on the
   new head, and one of each for a part of this round (a round seat; a row with a copy
   left out for closeness).
7. **The runs**: the engine's tests, the model's `hole_copies`, `patterns`,
   `holes_from_planes`, `review_h_grid` and `sketch_holes`, the app's whole test crate,
   `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo. The hand-back says
   "Earlier v0.30 quit returned 2 after exit" and does not say what that was: run
   `demos/v0.30.sh` three times more and say what you see.

## Rules (as in your first brief, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
for faults put back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`. By hand the app
is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file, in
your scratch folder> > app.log 2>&1 &`, and stopped with `solid-remote N quit` (confirm
with pgrep that it has gone); never kill or pkill; never touch a `solid` process you did
not start. The demo scripts and the tests start the app their own way (command-line
exports included), and that is allowed: run `tools/gate/demos.sh` against
`./target/release/solid` itself, wrapped in nothing. Never press Open, Import STEP, Save
As, Export STL or Export STEP in a window, and never Save a document with no path. A
part you save for the record that is not a Solid document, or is refused on purpose,
does not carry the name `.solid`. Times from `date`. Wait for your own runs to end
before you hand back. A probe not run is listed as not run.

About an hour and a half.

## What to hand back

Your final message, at most 300 words: its first line **"Clean"** (no loss of work, no
wrong part or number that `main` has right, no sentence that is not true) or what
holds the merge; then the findings worst first, a line each; R0 to R5; the cells of
step 3, branch beside `main`; the faults put back and what failed; the runs; the path
of your report (`review-r-replay.md` in your scratch folder), which lists every probe
you did not run and why.
