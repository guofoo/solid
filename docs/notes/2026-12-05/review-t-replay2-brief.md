# Review T, the second replay: `trim2` after its third round

For reviewer T (the same Codex session that wrote review T and its replay). Your replay
held `trim2` ("Hold merge. Trim can remove a surviving Tangent or cut the wrong line,
and a saved Tangent can span a 4 mm gap."). The engineer has answered it and says
"Can this be merged: Yes". You replay once more, read-only as before: you fix
nothing and commit nothing.

- The rulings this round was held to (F to K, written from your replay):
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/trim2-round3-brief.md
- Its hand-back, with the architect's reading at the end:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/trim2-handback-3.md
- Your own reports and probes: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/
  (`review-t-replay.md`, `review-t-replay-work/`), and your scratch folder
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT . Put this replay's
  work in `replay2/` there.
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB : first
  `git checkout --detach 64ba9e22` there (the round is the commits after `2551aba9`;
  `main` is merged in, with the large change to how tools hold their picks and the
  kernel's repair), then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- A build of `main` to compare with, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bcf42d04/solid (with its
  `solid-remote` beside it; `main` at `bcf42d04`, which holds everything the branch
  merged from `main` and nothing of Trim).

**What the verdict decides.** This was the third round on Trim. If you find a fault of
the class that held it twice (a relation that a saved document claims and the geometry
does not keep; a Trim that cuts or constrains what the person did not click; a file
that `main` opens read differently), the work goes to a fresh engineer briefed from
your report, so say plainly which findings are of that class and which are small.

## What to do, in this order

1. **Your eight findings on the new head**, each by the probe that found it, on the
   hidden window or in a test as it was found: one line each, "gone", "still there" or
   "changed to ..." with the figure. (7, `exact_profiles`, is `main`'s and not this
   branch's: say only whether it still fails for you.)
2. **Ruling A again, because the branch has merged `main` and changed the model**: your
   54 documents and at least ten new ones, each opened with the frozen build of `main`
   and with the branch: the same solved figures to 1e-9, the same freedoms, the same
   redundant list, the same bytes on save. The engineer's corpus (537 files, 288
   cells): read whether K's change (a hash of the saved bytes) is what the record now
   compares.
3. **F, a Tangent at a point is true only while its point is held on both curves.**
   - Your two window cases (`release-in-window.py`, `round-gap-saved`): what is saved,
     what the person reads, the gap at every Tangent after the change of size.
   - The one place every edit passes: read it. Then the edits that are NOT in the
     engineer's table: at least a drag that pulls the point off, a dimension typed to
     zero, the curve made construction and back, a Row or a Mirror of the tangent
     pair, the point merged into another by a Coincident, the sketch edited after a
     feature was built on it, Undo and Redo across the conversion (the same id, the
     relation whole again), Save and reopen in between.
   - A file holding a Tangent at a point that is not held, written by hand: what the
     reader does, and whether the file on disk is unchanged until the person saves.
     The engineer says such a file opens as the plain Tangent with a note, and is
     refused as damaged where the plain Tangent cannot hold (your `round-gap`): the
     words, and the bytes on disk after the refusal.
   - "Ø6 is refused" in your round case: in what words, and what the frozen build of
     `main` says of the same sketch with a plain Tangent.
   - With F taken out in a private copy: how many cells fail (the engineer's figure
     is in the hand-back).
4. **G, one function decides a relation's fate at a cut, with no catch-all.** Read it:
   is there any `_ =>` or `matches!` that lets a new kind through? Add a kind to the
   model's list in a private copy: does it fail to compile? Your two-cut case; then one
   step to the side: three cuts; a Tangent at a point whose point is the cut itself; a
   relation naming both pieces after the cut (Equal, Collinear, Parallel between the
   two halves of one line). The Tangent at a point's arm taken out: the cells that fail.
5. **H, Trim never makes a surviving curve less free.** Your case of the two lines.
   Read the test of "already true by the sketch's relations": is it the solver's own
   redundancy answer (the engineer: the freedoms unchanged, or named redundant), or a
   second opinion written for Trim? What Trim writes between two pieces (a line: both
   ends Point on the piece kept; a Horizontal or Vertical line: the same relation and
   one end Point on; a round: a shared centre with Equal or a shared end): does a
   sketch cut and saved by the last round's build still read as pieces? Then the neighbours that
   are nearly pieces: a line Collinear by relation and not by an earlier Trim; a line
   made collinear by two Point on relations; an arc on the same circle as the arc
   that goes (Concentric and Equal; Concentric alone); the two pieces of an earlier
   Trim after one was dragged. For each: what moved, and does the survivor's far end
   still drag as before? The old rule (lying along) put back: the cells that fail.
6. **I, J, K**, a line each: a click on a centreline beside a drawn line on the hidden
   window (and on a construction arc, a reference edge, a point); the sentence of a
   Row or Ring against what the saved document holds, for lines and for circles; the
   changelog's way round the lever's open outline, done by you on the designer's
   snapshot; the record's hash.
7. **The merge with `main`**: the app's side of Trim and of Tangent now runs under
   `app/src/visit/`. Every way of leaving Trim (Escape, another tool, a menu command,
   Delete, Undo, a click on a tree row, Finish Sketch): the sketch is what it was, the
   status says the tool ended, nothing half-cut is saved. Is Trim in the generated
   exit tables by the lists, or by a line written by hand?
8. **The runs**, once: the model's whole test crate with `SOLID_SKETCH_COMPARE=1`,
   the engine's tests, the app's whole test crate, `tools/gate/volumes.sh`,
   `tools/gate/demos.sh` on every demo.

## Rules (as in your first brief, all of them)

Read-only: no product file edited in the worktree, nothing committed; private copies
for faults put back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is
shared by five workers. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> <the binary> --remote <a COPY of a file, in your scratch folder> > app.log 2>&1
&`, and stopped with `solid-remote N quit` (confirm with pgrep that it has gone); never
kill or pkill; never touch a `solid` process you did not start. The demo scripts and
the tests start the app their own way, and that is allowed. Never press Open, Import
STEP, Save As, Export STL or Export STEP in a window, and never Save a document with no
path. Build nothing and change nothing in the shared checkout. A check that a body is
exact uses the display worker's final answer. Times from `date`. Wait for your own
runs to end.

About an hour and a half.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT/review-t-replay2.md
(probes and parts beside it, in `replay2/`), its first line **"Clean"** (no loss of
work, no wrong part or number, nothing a saved file loses or changes, no relation a
document claims that its geometry does not keep) or what holds the merge. Then the
findings worst first, each with its kind, CONFIRMED or SUSPECTED, the steps and the
file, and **whether it is of the class that held the branch before or small**; the
eight, a line each; your documents against `main`; the faults put back with counts;
the runs; and every probe you did not run, and why. Your final message: at most 300
words, the first line the report's first line, then the findings in a line each, the
counts, and the report's path.
