# Review AG, second read of `refgone` at c551a069

Reviewer AG (Claude, Opus 5.5), 2026-12-07, from 04:17. Read-only. The worktree
`.worktrees/audit` is detached at c551a069. Private copy: `git archive c551a069` at
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/src`, with its own target folder.
Every figure below comes from a command's own output, and the logs are in
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/`.
Window runs: the app at c551a069 (`.worktrees/audit/target/release/solid`, built 04:19:12) and the
frozen `main-bin-9e8ca03a`, each hidden (`MAKEPAD_HIDE_WINDOWS=1`), with its own
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, on a copy, started `--remote`, and ended with `quit`
("app N gone status 0" on every run).

## Verdict: Not clean

The changelog says "Not on a piece that was not picked". N-158 breaks that, by a route the read
had not covered.

## Findings, worst first

### G1. N-158 rounds an unpicked piece without a word, where main refused (F1's class, a third route)

- **Steps.** Take review AG's own part h0: the block is 100 x 40 x 20 from Sketch 1's rectangle,
  and the hole r5 at x 0 through its front splits the top front edge. Fillet 1 (r2) is on the
  **left** piece, x -50..-5. Drag the block's left line (Sketch 1 points 1 and 4) from x -50 to
  x 6. The block now runs x 6..50, and the hole (Cut 1, still in the tree) no longer reaches it.
  The picked piece is gone. The edge that is left, x 6..50, lies wholly where the **right**
  piece, which was not picked, used to be.
- **Head, on the window.** Every row builds, volume 34662.23. With Fillet 1 off it is 34700
  (frozen's figure), so the fillet removed 37.77 = (4 - π) x 44, a round of 44 mm. The row, its
  panel and the Edges panel give no word ("Edge of Box 1, 44 mm" in the Box version).
- **Frozen `main-bin-9e8ca03a`, on the window.** "Fillet 1: Extrude 1 edge (Line 1 / end) is
  gone", volume 34700.
- **Saved files.**
  - `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/parts/s1-h0-left-line-dragged-to-6.solid`
  - The Box form: `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/parts/p1-1-block-left-end-past-hole.solid`.
    Head 35162.23, the fillet removing 37.7699. Frozen "Box 1 edge (front / top) is gone", 35200.
- **One step to the side.** Block x 2..50, so the hole still cuts its left end: refused, "has
  changed its ends" (P1-2). The rule turns on whether the cut still reaches the edge. It does
  not ask whether the piece picked is still there.
- **Who does it.** N-158: `own_whole` takes the one edge between front and top, from the block's
  left face to its right face, "whatever stood at the ends of the piece picked". Under N-151
  alone, the telling end (the hole's wall, still made) is not at the edge, and the edge is
  refused. Taken out, see below.
- **Against the changelog.** The changelog's price covers "a piece picked becomes the whole edge
  once what cut it no longer does". Here the piece picked does not become anything: it is gone,
  and the round lands on another piece.

### G2. A sketch feature built from the end of a projected piece moves 16 mm with no word (the price, 4a)

- **Steps.** On the bracket (by-hand-11 `bracket.solid`), in Sketch 4: a point Coincident with
  point 10 (the projected corner's left end), and a circle r3 with Pattern X 5 and Pattern Y 15
  from that point. Its sketch now cuts a second hole through the upright with Extrude 3 / Cut 1.
- **At Length 1 = 50.** Point 10 is (-34, 10), the circle's centre (-29, 25), volume 95889.7259.
  96115.921 - 95889.7259 = 226.195 = π x 3² x 8.
- **At Length 1 = 60.** Point 10 is (-50, 10), the centre (-45, 25), volume 105951.5312.
  106177.726 - 105951.5312 = 226.195. The same hole, 16 mm to the left.
- **On the window, at 50 and at 60.** Every row builds. The sketch shows its point and circle
  and says only "Under-constrained: 1 degree of freedom" (the radius is undimensioned). No word
  says that anything followed the end.
- **Saved files.**
  - `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/parts/b0-bracket-circle-50.solid`
  - `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/parts/b1-bracket-circle-60.solid`
- **Against the known list.** The list says the point "goes with the end, without a word". It
  does not say that what is built from it goes too. A hole lands 16 mm away and the volume does
  not tell.

### G3. The record

- The changelog's "Not on a piece that was not picked" does not hold (G1).
- The known list does not say that features built on the end follow it (G2).
- Otherwise the section checks out sentence by sentence (item 9).

## Items of the brief

### 1. My F1, F2 and F3 again, on this head

- **Built in tests on the saved parts** (zz_ag2 `ag2_first_read_parts`):
  - r2-1, the notch redrawn wider: refused, "Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends.", 74612.7702.
  - r1b: refused, 41726.4256.
  - t1: "Chamfer 1 ... has changed its ends", 79214.6018.
  - h1 refused 41726.4256, h3 refused 63214.6018, r1a refused 78714.6018.
  - h2 builds 41687.7679. h4 builds 79414.1593: the hole deleted gives the whole edge, which the
    known list names.
- **On the window at head.**
  - r2-1 74612.77, r1b 41726.426 and t1 79214.602, each with its row's words.
  - The Edges panel says "1 edge, 1 lost. Extrude 1 edge (Line 1 / end) has changed its ends; it
    stays as saved until Take Away Lost takes it out", the row's words. F3 is repaired.
- **F2 on the window.** The part is t0, rebuilt from t1 with hole 1 at x -20 (Sketch 2, Extrude 2
  and Cut 1 put back): `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/parts/t0-two-holes-rebuilt.solid`.
  - As opened it builds, 78414.187.
  - Delete on Cut 1: "Delete Cut 1 and what is built on it: Chamfer 1? Extrude 2 and Sketch 2 go with them", with the buttons Delete 4 and "Delete Cut 1 only".
  - "Delete Cut 1 only": Chamfer 1 fails, "has changed its ends", and the Edges panel gives the same words. Volume 79214.602 = 80000 - π·5²/2·20.
  - Undo: 78414.187.
  - F2 is repaired.
- **N-151 put out:** see "Runs".

### 2. N-158's conditions, each broken alone (zz_ag2; volumes from the build, hand figures beside)

- **(a) alone. Faces of two features** (P2): a Box block, a slot Box 2 Cut across the top, and a
  hole r3 splitting the slot's rim. Fillet r1 on one piece. The hole moved off: one edge,
  top / slot wall, from the block's front to its back.
  - Refused: "Fillet 1: edge at Box 1 top / Box 2 right has changed its ends".
  - 77434.5133 = 80000 - 2000 (slot) - π·9·20. Right.
- **(b) alone. Two edges between the same faces** (P4-2): two holes at x ±20, the Fillet on the
  middle piece, the left hole moved off the edge. Two pieces stand.
  - Refused, 77643.8055 = stock. Right.
- **(c) alone. An end at another feature's face** (P3-1): one hole, Fillet on the left piece. The
  hole moved inside the block, and Cut 2 (a 10 mm box) clips the edge's right end. One edge, from
  the block's left face to Cut 2's face.
  - Refused, 78304.2037 = 80000 - 1570.796 - 125. Right.
- **A piece between two cuts that both stay** (P4-1): the block shortened to x -22..22, both holes
  still cut.
  - The piece stays the piece. Removed 25.8114, the same as as-made. Right.
- **My F1 part with the edit N-158 now answers.** P1-1 and the sketch form of h0 rebuild silently
  on the unpicked piece: G1.
- **The hole moved off the edge** (P3-2), the documented price: the whole 100 mm is rounded,
  removed 85.8407 = (4 - π)·100, no word.
- **With N-158 out, each of P1-1, P2-1, P3-1, P3-2 and P4-2 is refused.** So P1-1 and P3-2 are
  N-158's: P1-1 is 35200 with N-158 out, against 35162.2301 with it.
- **The saved parts** are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r2/parts/`:
  p1-0, p1-1, p2-1, p3-1, p4-2, s1-h0-left-line-dragged-to-6, t0-two-holes-rebuilt.

### 3. The bracket by the designer's steps, on the window

- **Frozen `main-bin-9e8ca03a`.**
  - Length 1 50→60: "Sketch 4 and Fillet 1 failed. Showing Hole 1". Sketch 4 and Fillet 1 say "Extrude 1 edge (Line 4 / Line 5) is gone", and Cut 1 and Extrude 3 wait. Volume 107285.522.
  - At 70: 117285.522.
  - Back to 50: all build, 96115.921.
  - Undo ×3 and Redo ×3 retrace this.
- **Head.**
  - All build at 60 (106177.726, the test's hand figure), at 70 (116177.726) and at 50 (96115.921).
  - Undo ×3 gives 116177.726, 106177.726 and 96115.921. Redo ×3 gives the reverse.
  - Saved at 60, the file reopens on head at 106177.726 with every row built.
  - The same file opened on frozen fails four rows, "is gone", at 107285.522.

### 4. The price

- **(i) Fillet 1 at 60.**
  - The row says "Selected Fillet 1", and its panel says "1 edge", volume 106177.726.
  - The Edges panel says "Edge of Extrude 1, 100 mm. Fillet rounds it, Chamfer bevels it" and "Picked: 1 edge, 100 mm in all".
  - No word anywhere says that the edge grew from the 68 mm picked. The only trace is the length, 100 mm, in the Edges panel.
  - The changelog says the price in the changelog itself. I found no sentence that claims the window says it.
- **(ii) 4a.**
  - The point tied to point 10 goes from (-34, 10) to (-50, 10), 16 mm, as the test says.
  - A circle tied to it moves 16 mm and its hole moves with it, with no word: G2.
  - On the window, Sketch 4 opened at 50 and at 60 says "Under-constrained: 1 degree of freedom" and nothing about the move.

### 5. Sketch 4 "stored 2 mm lower"

- **Stored and solved points.**
  - Stored in by-hand-11's `bracket.solid`: points 9 and 10 at (±24, 8), slot points y 25.5..34.5.
  - Solved at 50: point 10 at (-34, 10), slot centre y 32 (Distance Point 6 to Line 4 = 22 holds in both).
  - Solved at 60: point 10 at (-50, 10).
- **On the window, Edit Sketch 4 at 50 and at 60.**
  - It reads "Fully constrained". The dimensions read 9, 11, 5.5 and 22, and the slot is drawn 22 above the projected corner.
  - Finish with nothing changed: volume unchanged (96115.921, 106177.726).
  - The saved file is byte-identical to the one saved without the Edit. At 50 that is byte-identical to the original.
  - Points 9 and 10 stay (±24, 8) in every saved file, at 60 too.
- **On the frozen build** the head-saved 60 file opens as frozen's own edit does: four rows, 107285.522.
- **Verdict.** It is a stored pose that lags and is never refreshed, not a misleading number. Every dimension on screen is the solved pose's. The stored points are 10 mm narrower and 2 mm lower: an older pose, not only 2 mm.

### 6. The 28 re-recorded cells

- **The change.** Between e9fba194 and 1b19a48a, 29 cells changed:
  - 27 of the link's cells moved by +0.0006 in the fourth decimal (58163.4907 → 58163.4913);
  - "notch in line 5" moved by +0.0031;
  - one cell changed kind: curves 4 and 5 redrawn, 38230.8366 → 60041.8672.
- **With N-158 out**, the table is identical to head's in 95 of 96 cells, the moved decimals
  included (17 cells at 58163.4913 in both, notch 57322.5780 in both). Only the flip cell goes
  back, to 38230.8366. The decimals are not N-158's.
- **The kernel.** The only other change in that range is the merge of main (643cfae7, step3's
  kernel, 13 files under vendor). I did not build 643cfae7^ to pin it further.
- **The flip cell's comparison.** It sets the volume beside the same document with Fillet 1 and
  Cut 1 suppressed. That holds only that the failing rows add nothing, and it cannot catch a boss
  placed wrong, since both sides build the bosses the same way. The absolute 60041.867 does: it
  is case 1's figure (Line 2 redrawn), reached by a different route, so a misplaced boss would
  have to fall on the same volume. I see no way for it to put a wrong figure in unnoticed.

### 7. Counts

- **Head:** "edge references: 804 found, 6 called lost while an edge between their faces is there, 21 rightly gone, 76 in rows that wait".
- **The six** are Sketch 4 and Fillet 1 in three link cells: curve 4 redrawn; line 4 trimmed away
  and drawn back; curves 4 and 5 redrawn. Each says "Extrude 1 edge (Arc 1 / top) has changed its
  ends".
- **Would a designer call the refusals right?** No. Arc 1 was not touched, and SolidWorks would
  keep it. But they are honest, not silent, and the known list names them (`redraw1`).
- **With N-158 out:** 798 / 6 / 23 / 80, as the changelog says.

### 8. The Edges panel and Delete's bar

- **The bracket at 60:** nothing lost, 100 mm.
- **The F2 part:** see item 1. The bar names Chamfer 1. After "only", the row and the panel say the same words.
- **The delete table:** "the bar against the build, over 106 cells: 8 where the bar names a row that builds, 2 where a row fails that the bar did not name".
  - The 8 are "Hole 1 builds" on CylinderEnd routes (StockChain/StoodOn, ToolBranch ×2, FinishBetween ×2, IntersectTop, UnionTop, FilletedCutter).
  - The 2 are "Tool by FinishBetween, StoodOn: Cut 2: its tool Fillet 1 failed" and "Face by IntersectTop, StoodOn: Chamfer 1 ... is gone".
  - These are the changelog's list: a Hole on a round face; a Cut whose tool is a failing Fillet; a Chamfer whose edge a deleted Intersect made.

### 9. The changelog section, sentence by sentence

- **Checked, and they hold:**
  - F1's two routes, with the words and volumes (74612.770, 41726.426);
  - the bracket figures (106177.726, the Edges panel at 100 mm), and "one gusset moved off ... has changed its ends";
  - Delete Union 1 only, and the four rows at 60041.867;
  - the F3 panel words;
  - the bar with F2;
  - the counts (804/6/21; 798/6/23);
  - "With N-158 taken out ... fail" (four tests in refgone plus the gussets' test, below);
  - the delete table's 106 / 8 / 2.
- **Does not hold:** "Not on a piece that was not picked" (G1).
- **Incomplete:** the known list on the point that follows the end (G2). The point is listed; what is built on it is not.
- **Not checked:** the "(N-142) rim that became whole" paragraph. It was unchanged since my first read, and I did not re-run it.

## Runs (counts from each test's own output)

### Private copy of c551a069, sources unmodified (`r2/run3-model-tests.log`)

- refgone: 18 passed, 0 failed (500.43 s).
- silent_ends: 4/0.
- delete_table: 1/0 (685.58 s).
- delete_references: 10/0.
- opens_as_main: 3/0.
- sketch_file_roundtrip: 6 passed, 1 failed. The failure is `every_tracked_part_round_trips`,
  "git ls-files failed: not a git repository": my archive copy has no .git. Run again in the
  worktree, below.

### N-158 out (`own_whole` false; `r2/run4-n158-out.log`)

- refgone: 4 failed, 14 passed:
  - `bracket_length_1_to_60_...`
  - `bracket_a_point_on_the_end_...`
  - `curves_4_and_5_redrawn_...`
  - `the_designers_parts_edited_every_everyday_way_...`
- silent_ends: 1 failed (`one_gusset_moved_off_...`).
- Counts 798 / 6 / 23 / 80. The table is identical to head's in 95 of 96 cells.
- zz_ag2: P1-1 and P3-2 refused.

### N-151 out (`ends_hold` true; `r2/run5-n151-out.log`)

- refgone: 5 failed, 13 passed:
  - `a_piece_told_only_by_an_end_that_was_redrawn_...`
  - `link_redraw_broken_...`
  - `curves_4_and_5_redrawn_...`
  - `case_1_line_2_redrawn_...`
  - the table
- Counts 807 / 3 / 21 / 76.
- silent_ends: 3 failed, 1 passed: F2's chamfer test and F1's two routes.
- The source was restored after each run.

### My probes (`r2/run2-probes.log`)

- zz_ag2: 4 passed.
- These print and do not assert. Each figure above is from their output.

### Window runs

- **Logs:** `r2/bracket-win.log`, `sk4.log`, `edges.log`, `4a.log`, `p1-win.log`, `del-t0.log`.
- **del-t0 needed a second run.** The first run of del-t0 hung, because my script pressed "Chamfer 1" where the row was named "Chamfer 1 (failed)". I stopped that app with `solid-remote 12805 quit` and stopped my own driver. The second run is the one reported above.

### Worktree at c551a069 (`r2/run6-worktree.log`)

- `tools/gate/volumes.sh`: "39 bodies compared, 0 not compared, all as recorded", exit 0.
- `sketch_file_roundtrip`: 7 passed, 0 failed, `every_tracked_part_round_trips` included.
- `git status --short` is empty afterwards.

### Relied on, not run by me

- The engineer's whole model run (843), engine (457), app (1015) and 34 demos.

## Not run

- **No window run in each condition-breaking part.** P2, P3, P4 and P1-2 were built in tests
  only. P1-1 and the sketch form of h0 were also built on both windows.
- **643cfae7^ not built.** The re-recorded decimals are laid to step3's kernel by elimination
  (N-158 out leaves them), not by a build of the merge's parent.
- **G1 not driven by the window's own steps.** The drag of Sketch 1's left line was made by
  editing a copy's JSON (points 1 and 4 x -50 → 6), and then built on both windows. Box P1-1 was
  edited through the document's own commands.
- **The 4a circle was added through the model's API**, not drawn on the window. It was opened
  and inspected on the window.
- **Not re-run:** the N-142 rim paragraph, the link's "Delete Union 1 only" on the window (the
  table test holds it), the app crate, the demos and the engine crate.
- **No SolidWorks comparison** of what it does when the picked piece vanishes. It is judged here
  against the changelog's own claim.
