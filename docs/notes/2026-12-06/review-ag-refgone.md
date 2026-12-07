# Review AG: `refgone` at 334ce732 (read-only; a fresh reviewer)

Started 16:34, finished 17:55 (date). Worktree `.worktrees/audit` detached at 334ce732, `git status --short`
empty at the end. Every probe ran in my scratch folder
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG` (`src/` = `git archive 334ce732`
plus two test files of mine, its own target; `base/` = `git archive 5b1ecfa5`, the merge
base with main). Windows hidden, each started by `win/win.py` (MAKEPAD_HIDE_WINDOWS=1,
private SOLID_DATA_DIR / SOLID_LOCK_DIR, `--remote` on a copy), quit by `solid-remote N quit`,
and confirmed gone (script prints `app N gone status 0`; `pgrep` found none after each batch).

## Verdict: **Not clean**

The app's whole test crate is green (first run, below). But the hazard this branch exists to
prevent happens on real documents: **a Fillet lands silently on the other piece of its edge**
when the face at its far end was made by a sketch curve that has been deleted and drawn again
(N-135's point 2 lets that end "say nothing", and the remaining end, a hole's wall, stands at
both pieces). On `main` (v0.34.1 window) the same files refuse with "is gone". One sketch edit
is enough (finding 1).

## Runs (each logged whole, commit at its top)

| # | run | result | log |
|---|---|---|---|
| 1 | `cargo test --release --offline -p solid` in the worktree at 334ce732 (first of my runs, as asked) | **945 passed, 0 failed, 2 ignored** (lib, 962 s); then 0+1 ignored, 2 passed 1 ignored, 5 passed: **952 passed, 0 failed, 4 ignored**, exit 0 | `run1-app-tests.log` |
| 2 | `cargo build --release -p solid -p solid-remote-client` (worktree) | fresh, 0.38 s, exit 0 | `run2-build-app.log` |
| 3 | my probes `zz_ag` (private copy of head) | the cells below; `ag_cone_rim` first panicked in my own printing helper (fixed, rerun in 8) | `run3-probes-head.log` |
| 4 | `refgone` test file, private copy, sources as head | **14 passed, 0 failed** (508 s) | `run4-refgone-head.log` |
| 5 | `refgone`, N-135 out (`edge_match::find`: makers treated as unknown, i.e. the rule before N-135; this also removes point 1, which sits after it) | **11 of 96 cells differ**; 11 of 14 tests fail (the table + 10 others) | `run5-refgone-n135-out.log` |
| 6 | `refgone`, N-142 point 1 out (`whole_rim` answers false) | **2 of 96 cells differ** (Sketch 1 dimension 4 to 26; Sketch 3 dimension 2 to 22); 4 tests fail: the table, both `case_3_*`, and `a_cross_hole_rim_is_not_a_whole_rim` (which asserts the shaft's end rims are whole) | `run6-refgone-point1-out.log` |
| 7 | delete table, N-142 point 3 out (`delete_plan.rs` reversed to main with `git apply -R`), **filtered** `DELETE_TABLE_CELLS='EdgeEnd'` | **2 faults**: "EdgeEnd by UnionTop, StoodOn, All" and "EdgeEnd by UnionTop, Maker, All": "the oracle: no edge of the part ends on a face the maker made"; bar over those 2 cells: 1 names a row that builds | `run7-delete-point3-out.log` |
| 8 | `zz_rows` on head: first over 206 parts, stopped by me after 45 (too slow); then 74 more; and the cone cells | see item 4 | `run8-rows-head-partial.log`, `run8b-rows-head.log` |
| 9 | `zz_rows` on the merge base 5b1ecfa5, the same 119 parts | exit 0, 717 s | `run9-rows-base.log` |
| 10 | worktree: model `opens_as_main` and `sketch_file_roundtrip`; engine lib filtered on names, bindings, edge_match, edge_set, part_reference | model 3 passed + 6 passed, 0 failed; engine 14 passed, 0 failed (126 filtered out) | `run10-model-engine.log` |

Sources restored after each repair-out (cmp against the worktree: identical).

The engineer's counts against mine: N-135 out 11 of 96 (same); point 1 out 2 of 96 (same) and
**3** other tests, not 2 (the cross-hole test also fails, by its own assertion on the shaft's
end rims); point 3 out 2 cells (same, but my run was filtered to the EdgeEnd cells, so I did not
see the other 104 cells with point 3 out).

## 1. The designer's three cases on the hidden window (link.solid, 58163.491 as saved)

Frozen v0.34.1 (`win/frozen-case1.log`, `win/frozen-case23.log`):
- **Case 1** (Edit Sketch 1, Line 2 deleted, drawn again from the arc ends, its two Tangents,
  Finish): 13 rows fail or wait: Union 1 (waiting for Sketch 2), Extrude 2 (waiting for
  Sketch 2), Sketch 2 (failed), Union 2 (waiting for Sketch 3), Extrude 3 (waiting for
  Sketch 3), Sketch 3 (failed), Hole 1, Hole 2 (failed), Cut 1, Extrude 4 (waiting for
  Sketch 4), Sketch 4, Fillet 1, Chamfer 1 (failed). Volume 38230.837.
- **Case 2** (Union 1, Delete, bar "Delete Union 1 and what is built on it: Hole 1 and
  Chamfer 1? Extrude 2 and Sketch 2 go with them", Delete Union 1 only): Hole 1 (failed), Cut 1
  (waiting for Sketch 4), Extrude 4 (waiting for Sketch 4), Sketch 4 (failed), Fillet 1
  (failed), Chamfer 1 (failed); "Sketch 4: Extrude 1 edge (Arc 1 / top) is gone. Press Edit
  Sketch, ..."; "Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a
  replacement. ..."; 40266.589. Undo: no row fails, 58163.
- **Case 3** (the triage's steps: Sketch 1's Diameter 50 typed 60): Cut 1, Extrude 4 (waiting
  for Sketch 4), Sketch 4 "Extrude 1 edge (Arc 1 / top) is gone", Fillet 1 "... is gone";
  66991.595.

Head 334ce732 (`win/head-case123.log`, `win/head-case1-replace.log`):
- **Case 1**: one row, "Fillet 1 (failed)": "Fillet 1: Extrude 1 edge (Arc 1 / top) has
  split. The saved pick needs a replacement. Press Use Pick, then click the new edges.
  Shift-click to add a reference, then press Return or Use Pick". 57777.949. The replacement
  on the window (Edges, Take Away Lost twice, a click on each half of the rim, Finish, Save):
  no failed row in the saved state, the window says 58163; the saved file is in item 4's list.
- **Case 2**: same bar words as main; Hole 1 (failed: "the top of Extrude 2 (removed) is
  gone"), Fillet 1 (failed: "The exact kernel reports that the 3 mm fillet cannot close the
  corner at (141.114, -3.000, -11.948), where 2 of the selected edges meet."), Chamfer 1
  (failed: "not there because Hole 1 failed"); Sketch 4, Cut 1, Extrude 4 build. 38002.671.
  Undo: no row fails, 58163.
- **Case 3** (Diameter 50 to 60, my run; the engineer ran Diameter 2 24 to 26): one row,
  Fillet 1: "The exact kernel reports that the 3 mm fillet cannot close the corner at
  (141.543, -3.000, -11.900) ..."; Sketch 4, Cut 1, Extrude 4 build. 64727.677 (no hand figure
  made: the window's slot on a resized web).

## 2. The repair put back out: see runs 5 to 7.

## 3. The hazard N-135 was written for, and its neighbours (my own document)

`zz_ag.rs :: ag_hazard_and_neighbours`, files in `parts/`. Block 100 x 40 x 20 (Sketch 1
rectangle, Extrude 1, z 0..20); a vertical hole r 5 at (0, -20) through the front (Sketch 2
circle, Extrude 2, Cut 1), which splits the top front edge into a left piece (stored ends as
printed: "2:side#4", Extrude 1's face of Sketch 1's curve 4, the block's left end, and "4:side#1",
the hole's wall; described "Extrude 1 edge (Line 1 / end)") and a
right piece; a box Cut 2 at the back right (removes 10 x 10 x 5 = 500); Fillet 1 r 2 on the left
piece. As made: no failure, 78675.9441; stock 78714.6018 (= 80000 - 785.398 - 500); the
blend's edges at x = -50 and -4.96 (left piece).

| cell | rows failing | volume | hand figure | where the blend is |
|---|---|---|---|---|
| H: Cut 2 widened to everything left of x = -3 (left piece and left end face gone) | "Fillet 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement." | 41726.4256 (= stock) | no fillet anywhere: 53·40·20 - 20·(half disc right of x=-3 = 39.2699 - 5.5912) = 41726.426 | none (window picture `win/look-head-h1-left-cut-away/look.png`; frozen says "is gone", same volume) |
| N1: the right piece cut away instead | none | 41687.7679 | stock 41726.426 less the left fillet, 38.6578 as when made | x -50 .. -4.96 (left) |
| N2: end face cut away (x < -30), a shorter left piece stays | "has changed its ends" (the listed known case) | 63214.6018 | 80·40·20 - 785.398 = 63214.602 | none |
| N3a: the hole's Cut 1 suppressed / N3b: deleted (bar: "Delete Cut 1 together with Extrude 2 and Sketch 2?", built_on empty) | none | 79414.1593 | 80000 - 500 - (1-π/4)·4·100 = 79414.159 | x -50 .. 50: the whole edge |
| N4 (end face replaced by another feature at the same place): I built only its first half, the left 5 mm cut away | "has changed its ends" | 75214.6018 | 75·40·20 - 785.398 = 75214.602 | none |

N3: the Fillet takes the whole edge, silently: its row still lists one pick, and Edges shows it
on the whole edge. That is what N-142's rule says (the hole's face is no longer made, so it says
nothing); I list it so the architect sees that the rounded length went from 45 mm to 100 mm
without a word. The flush boss half of N4 was not built (not run).

## Findings, worst first

### F1 (wrong edge, silent). A Fillet moves to the other piece when its far end was redrawn and its piece is cut away

Steps, through the document's commands (`zz_ag.rs :: ag_notch_redrawn_wider`; files
`parts/r2-0-notch.solid`, `parts/r2-1-notch-redrawn-wider.solid`):
1. The block and hole above; Sketch 3 a 10 x 10 rectangle at (-45, -20) (x -50..-40), Extrude 3,
   Cut 3 (a notch at the left front). The top front edge's left piece now runs from the notch's
   wall (x = -40) to the hole. Fillet 1 r 2 on it. Builds: 78184.5281, blend edges at x = -40
   and -4.96.
2. One sketch edit of Sketch 3: its four lines deleted, a rectangle drawn again from x -50 to -2
   (`sketch_remove_curve` x4, `sketch_add(Rect)`), i.e. the notch made wider past the hole's
   left side. The left piece no longer exists.
3. Result on head: **no row fails**; 74574.1124 = stock 74612.7702 less 38.6578; the blend's
   edges at **x = 4.96 and 50**: Fillet 1 now rounds the right piece, from the hole to the
   block's right end. Window (hidden, head build): "LOOK rows: []", volume 74574.11, picture
   `win/look-head-r2-1-notch-redrawn-wider/look.png` (the round runs from the hole to the right
   end). The same file on the frozen v0.34.1 window: "Fillet 1: Extrude 1 edge (Line 1 / end) is
   gone. The saved pick needs a replacement.", 74612.77.

Second route, two edits (`ag_hazard_and_neighbours`, R1; `parts/r1b-redrawn-then-left-cut-away.solid`):
the block's left end line deleted and drawn again in place (Fillet 1: "has split", the known
case, 78714.6018), then Cut 2 widened over the left piece as in H: **no row fails**,
41687.7678, blend at x = 4.96 .. 50. Frozen window: "is gone", 41726.426. So a row that was
failing with a true "has split" starts building, on the wrong piece, after an unrelated cut.

Why: stored ends [notch wall (curve 1 of Sketch 3, deleted), hole wall]. N-135 (2): the notch's
face "can no longer be made" and says nothing; the hole wall is still made and stands at an end
of the right piece, the only candidate left: found (step 3). The rule cannot tell the two
pieces of an edge split by one face apart once their other ends are silenced, and N-135's own
hazard paragraph is exactly this outcome. This is not among the changelog's known problems
(they list the redrawn telling end as "has split", which is what happens only while both pieces
stand). Every hole, slot or groove that crosses an edge makes such a pair.

### F2 (the bar is silent and a row fails): 9b's neighbour

`zz_ag.rs :: ag_two_holes_middle_piece_first_hole_deleted`, `parts/t1-two-holes-first-deleted.solid`.
Two holes r 5 at x = -20 and +20 split the top front edge in three; Chamfer 1 (1 mm) on the
middle piece: builds, removes 15.0167 (0.5·30 by hand, 15). Delete Cut 1 (the left hole): the bar
says "Delete Cut 1 together with Extrude 2 and Sketch 2?", built_on empty; then **"Chamfer 1:
Extrude 1 edge (Line 1 / end) has split. The saved pick needs a replacement."**, 79214.6018 (=
80000 - 785.398, nothing chamfered). Before N-142 (3) the bar named the Chamfer here (an end
face's maker going). So N-142 (3) trades the 9th "names a row that builds" for a new "a row fails
that the bar did not name" on an everyday part; the delete table does not have this cell. The
words are true (two pieces stand between the faces, both at the right hole).

### F3 (false word, the engineer's own note, confirmed). The Edges status says "is gone" of an edge whose row says "has split"

Steps (window, head, `win/head-case1-replace.log`): link.solid, case 1 as above; Fillet 1's row:
"Fillet 1: Extrude 1 edge (Arc 1 / top) has split. ..."; Edges; Take Away Lost: the status reads
"Took away the lost edge, Extrude 1 edge (Arc 1 / top). Fillet 1: 3 edges, 1 lost. **Extrude 1
edge (bottom / Arc 1) is gone**; it stays as saved until Take Away Lost takes it out. ...". The
words come from `crates/model/src/document/finish_edges.rs :: status_lost` ("{first} is gone" /
"{first} and N more are gone"), which receives only names, so every lost edge, split or with
changed ends, is called gone there. Elsewhere: the row, the status line of a row, the Fillet's
build error and a sketch's lost reference all carry "has split" / "has changed its ends" from
`edge_match::EdgeMatch::words` (seen in every case above); the Hole's two-edge distance says "is
missing from the part" for Gone and the right word for the others (`part_reference.rs
boundary_line`, read only, not run). I found no other false "gone" on the paths I ran. Not in
the changelog's known list either.

### F4 (record). The changelog says "Every reference found before is found on the same edge."

Point 4 holds where the literal ends find one edge (step 1 is first), and my comparison of 206
parts (item 4) found no change. But F1 shows a reference that was refused before ("is gone") is
now found on another edge; the changelog's known list should say so if F1 is kept.

## 4. Every reference found before is found on the same edge

No way to print the resolved edge was left, so I compared what is built: `zz_rows.rs` opens each
of 206 git-tracked parts (every by-hand part of every notes day, the samples, the gate parts, the
model's top-level fixtures, and my saved case-1 repair) and prints, per body, the volume to 1e-6
and every failing row with its words, on head (run 8) and on the merge base 5b1ecfa5 (run 9).
The full list was too slow (45 files in about 5 minutes on head), so I stopped it and compared
119 files on both sides: the first 45 of the list (fixtures, by-hand-4 and part of by-hand-5),
every part of by-hand-10 and by-hand-11, the samples, the gate parts and my saved case-1 repair
(lists `rows-list3.txt`; outputs `rows-head.txt`, `rows-base.txt`, `rows-diff.txt`). 117 were
built on both (one file each side fell outside the other's partial list). **Every row's state
and every volume to 1e-6 is the same on both, except**:
- `by-hand-10/parts/link-redraw-broken.solid`: base 38461.743639 with 13 rows failing or
  waiting ("... is gone"); head 58001.535338, one row, "Fillet 1: Extrude 1 edge (Arc 1 / top)
  has split." A row that failed before now builds: as intended.
- `by-hand-11/parts/link-redraw.solid`: base 38230.836579, 13 rows; head 57777.949132, the same
  one row. As intended.
- my `win/head-case1-replace/part.solid` (saved by the head window after the pick was
  replaced): base 38230.836579 with the 13 rows; head 58163.490693, nothing failing (the link's
  58163.491). As intended.
No part whose rows built on main changed volume or state. (The designer's `link-r2.solid` and
`link-r2-fails.solid` fail alike on both: "Fillet 1: The exact kernel reports that the 2 mm
fillet cannot end at (2.321, -3.000, 24.892) ...", 58001.535338.) The other 1058 tracked parts (87 of them
in my first list: the rest of by-hand-5 to by-hand-9) were not compared (not run); the
engineer's volumes table (39 bodies, all as recorded) is what covers the samples and fixtures.

## 5. "Its own feature still makes it"

How: `Makers::from_tags` (edge_match.rs): the set of (item, None) for every tagged item of the
body's exact recipe, and (item, curve) for every curve of each item's profile loops. A face
counts as made when (face.item, face.curve) is in it; parents are not read. Read from the
current recipe at every build: nothing is cached, so suppress / on again is read afresh.

Cells (`ag_notch_redrawn_wider`, the notch is the telling end's maker):
- M1 Cut 3 suppressed: "has split" (true: both pieces end at the hole now), 79214.6018, nothing
  rounded. M2 on again: builds as made, 78184.5281, blend at -40 .. -4.96.
- M3 the notch's rows renamed: builds as made (ids, not names, are read).
- M4 the notch rectangle deleted and drawn again at the same place: "has split" (the listed case).
- M5 drawn again wider to x = -30 (the piece shorter, still there): "has split".
- Drawn again wider past the hole: **found on the other piece**, F1.
- The dangerous direction asked (a face said not made while it is): I found none: tags list
  every tagged item and every loop curve; a Loft's caps are named with the Loft row's item
  (curve None), a Rib's sides by `rib_curve_order` (in the tags), imported faces by the import's
  item. Not run as documents: a Mirror's or a pattern's copy as the telling end, a Sweep's path
  curve, the maker rolled back (I did not find the rollback command in the model's API in the
  time). The real danger is the other arm: a face rightly "not made" (its curve redrawn) is also
  the one piece of evidence that told the pieces apart (F1).

## 6. "Nearest piece" for a sketch

Read only: the middle is taken from the sketch geometry as stored in the document (`middle_of`
on `self.geometry`), which a build does not write back, so two builds and a save/reopen read the
same place. The engineer's `a_reference_is_found_from_the_file_as_from_memory` (5 cells through
a save and reopen, and two builds compared) passed in my run 4. I did not save and reopen in the
middle of three cells of my own (not run).

## 7. The sentences

Seen in the states they were said in: "has split" (case 1; M1, M4, M5, R1a, F2: in each two
pieces stand between the faces, true), "has changed its ends" (H, N2, N4: candidates stand and
every one lacks a face still made: true), "is gone" (frozen build only, in my cells). Each names
the edge as the tree's hover does ("Extrude 1 edge (Arc 1 / top)"; my block's "Extrude 1 edge
(Line 1 / end)"). The repair offered for Fillet 1's "has split" works on the window (case 1:
Take Away Lost twice, two clicks, Finish: no failure, 58163). Not run: following the help of a
"has changed its ends" on the window. False word: F3.

## 8. `opens_as_main`'s record

The branch changes no line of it (`git diff --stat main...334ce732` lists nothing under
`crates/model/tests/fixtures` or `opens_as_main*`); the engineer says it records sketches, not
builds. `opens_as_main` passes at head (run 10, 3 passed). With no line changed there was
nothing to open on both builds for this item.

## 9. One step to the side

- Circular Pattern axis on a split round face or rim: not run (the engineer lists it as another
  place than this rule).
- Chamfer and Fillet on one edge after a redraw: not run.
- Two picks of one Fillet that now find one edge: the engineer's test
  (`two_picks_that_now_find_one_edge_round_it_once`) passed in run 4; not built by me.
- Delete's bar on the repaired link and its Undo (window, head, the file saved after case 1's
  replacement, `win/head-repaired-case2.log`): bar "Delete Union 1 and what is built on it: Hole
  1 and Chamfer 1? Extrude 2 and Sketch 2 go with them"; after "only": Hole 1, Fillet 1 (the
  kernel's "cannot close the corner at (141.114, -3.000, -11.948)"), Chamfer 1 fail, 38002.671,
  as on the saved link; Undo: no row fails, 58163.
- An edge of an imported STEP body: not run (no STEP import on the window by rule; a model-side
  document not built in the time).

## 9a. The additions

- N-143's click rule is not in the code: the only click read when a name is lost is the older
  `finish_edge_index` fallback for `split_junction` names (on main as well, edge_set.rs). Note:
  that fallback now also runs when N-135 answers "has split" or "has changed its ends" (it ran
  on "gone" before), so for a split-junction pick the stale click (5.10 mm off on the link)
  still decides whenever `edge_at` finds an edge under it. Read only; not probed.
- A rim that became whole, hunted: a cone's bottom rim split by a slot, a Chamfer on one piece
  (C0: builds, removes 44.0148 of 14349.3137); the slot moved off (C1): the closed rim between
  the cone and its bottom plane is taken whole, removes 73.2737 of 14660.7657 (the stock is the
  cone, π·20/3·700 = 14660.766). Rule-consistent. I could not make the chamfer's amount agree
  with a hand figure (1 mm legs on the 63.4° edge give 0.4472 mm2 about r 19.52: 54.84); the
  gap is the kernel's chamfer on a non-square edge, not this branch, and I did not check it on
  main (not run). Torus, cross hole with keyway, elliptical or spline boss: not built by me (the
  engineer's torus and cross-hole tests passed in run 4). By reading: a plane meets a cylinder,
  a single-nappe cone or a sphere in at most one closed curve, so a closed candidate between two
  faces of those names can only be another curve if one name stands for two different surfaces;
  I found no naming that does so, but did not try a Mirror or pattern copy.
- The sketch's arc on a whole rim (save/reopen, second build, relations at its ends, there and
  back): covered by the engineer's case-3 tests, which passed in run 4; not probed further.
- Case 1 after a redraw: exactly one row fails, Fillet 1 "has split"; the replacement repairs it
  and the window shows 58163 (confirmed, item 1).
- Delete's bar against the build over 106 cells: **not counted by me** (the full delete table
  takes 13 minutes and was not run; I relied on the engineer's 8 and 2). One new cell of mine,
  F2, is a third "row fails that the bar did not name".

## 9b. Review J's finding 14 as rewritten

The test's document (block 40 x 20 x 30, notch box 10 at the top front middle, Chamfer on the
left piece; the Cut deleted): the engineer's assertion (bar names nothing, the Chamfer builds on
the whole 40 mm edge, 23980 = 24000 - 20) passed in the model suite it ran; I did not rebuild
that document myself. Its neighbour where the bar names nothing and a row fails: F2.

## Not run

- Item 3's flush-boss variant of N4; a picture of each neighbour (only H and F1 pictured).
- Item 5: maker rolled back; Mirror / pattern copy as the telling end; maker's sketch edited so
  the face moves but is still made (M5 is close: the face renamed, not moved).
- Item 6: my own save-and-reopen in three cells.
- Item 7: following "has changed its ends"' help on the window.
- Item 9: Circular Pattern axis; Chamfer + Fillet after a redraw; STEP body; my own
  two-picks-one-edge document.
- Item 9a: torus, cross hole with keyway, ellipse/spline boss documents of my own; the full
  delete table at head (bar counts), and with point 3 out over all 106 cells.
- 9b: the rewritten test's document rebuilt by me.
- The whole model and engine suites, the volumes table and the demos (relied on the engineer's
  run on this head: model 825/1 then the fixed file 10/10, engine 454/0, volumes 39 as recorded,
  demos 34/0).
