Hold: a Trim rewrites a Tangent at a point that it did not cut, and the receipt says every relation stays; a Trim at a place where three curves cross ties the three uncut curves together

Review Y of `trim2` at `2511f9cd` (the fourth round, commits after `64ba9e22`), read-only, against the
frozen build of `main` `b9f1f85e`. Started Sat Dec 5 15:20:28 PST 2026, ended 16:37 (every run of mine had ended; no `solid` of mine running, pgrep empty). Scratch folder:
/private/tmp/claude-501/s/283008210176/scratchpad/reviewY (probes in `probes/`, parts in `parts/`, logs
in `logs/`, window saves at the top level). Nothing in the worktree was edited; the faults were put back
in a private `git archive` of the head (`branch/`), with its own target, and taken out again
(`diff -rq` against the worktree: no difference).

## Findings, worst first

1. **CONFIRMED (hidden window) · a Trim changes a relation it did not cut, and says nothing · of the
   class that held the branch (a Trim that changes what the person did not click) · `main` does not
   have it (main has no Tangent at a point).**
   Steps: copy `parts/shared.solid` (a line and an arc that share Point 2, and an unrelated cross of two
   lines at x = 40). Edit Sketch 1; Tangent; click the joint (529,370), the line (449,370), the arc
   (586,393): "Tangent added". Save: relation 1 is `tangent_at` (Line 1, Arc 1, Point 2), file version 43
   (`shared-w-tangent.solid`). Trim; click the unrelated vertical line at (850,410): the receipt reads
   "Trimmed Line 2 between Line 3 and its end. Every relation and dimension stays." Save: relation 1 is
   now a plain `tangent` (Line 1, Arc 1), file version 17 (`shared-w-trimmed.solid`). Neither curve was
   cut. The cause is the loop at `crates/model/src/document/sketch/trim.rs:253`-`265` ("A line and an
   arc that come to share the point named are tangent there as saved before"), which runs over every
   Tangent at a point of the sketch, not only those the cut wrote. The engineer's own invariant
   (`checked_trim`) fails on it: "relation 1 Tangent(1, 2) after the cut was not there before, names no
   piece of the curve cut and ties no new end to its cutter" (`logs/probes-2.log`). The solved figure does
   not change (the solver reads a plain Tangent at a shared end as the same direction at that end), but
   the relation the person made is renamed in the saved file ("Tangent: Line 1, Arc 1 at Point 2" becomes
   "Tangent: Line 1, Arc 1") and its later fate differs (a Tangent at a point goes with its point; a plain
   Tangent stays on the piece kept). Ruling 2: "a curve beside it keeps exactly the relations it had".
   No table has a Tangent at a point that was made by the person on a shared end and is not cut.

2. **CONFIRMED (hidden window and model) · a Trim constrains curves the person did not click · of the
   class (a Trim that constrains what the person did not click; ruling 3's "a curve that was not cut has
   the freedoms it had") · `main` does not have this one (main's Trim splits the three crossing lines
   there instead, its own, different fault that this branch repairs).**
   Steps: copy `parts/three.solid` (Line 1 along y = 0, and Lines 2, 3, 4 that merely cross it and each
   other at (5,0), no relations, 16 freedoms). Edit Sketch 1; Trim; click (846,450) on Line 1 right of
   the crossing. The receipt: "Trimmed Line 1 between Line 2 and Line 3 and Line 4 and its end. Every
   relation and dimension stays." The status: 13 freedoms. The save (`three-branch-saved.solid`) has
   three new relations, Point on: Point 9 on Line 2, on Line 3 and on Line 4. The new end needs one tie
   (15 freedoms), or two to sit at the crossing (14); the third makes Lines 2, 3 and 4 concurrent, which
   nobody asked for. At the model level (`probes/review_y_both.rs`, `logs/probes-2.log`), dragging an end
   of Line 4 from (0,5) to (0,7): before the cut its other end stays at (10,−5); after it, its other end
   is pulled to (7.692,−3.460). Frozen main (`three-main-saved.solid`) instead cuts Lines 2, 3 and 4 at the
   crossing (7 lines, "Lines branch at a point", 16 freedoms). The cause is the loop at
   `trim.rs:155`-`173`, which ties the new end to every curve met there; the invariant in
   `checked_trim` permits it ("ties a new end to its cutter") and no table counts the freedoms of the
   cutters. The brief named this case ("three cutters at one place").

3. **CONFIRMED (model) · a drag refused that has a pose · small · this branch only (main cannot state
   the relation).** Two circles with a Tangent at a point, the first circle's Diameter fixed, nothing else
   fixed: a single-step drag of the Tangent's point by (3, 4) mm is refused, "The drag could not reach a
   constrained position", in 12 circle–circle cases across 10 hold combinations, all of them cases
   where one of the point's two point-on equations comes from another relation (a Point on, a
   Coincident, a zero distance) and the other from the Tangent itself (`holds_table::review_y2_drag_the_point`,
   `logs/probes-2.log`: of 434 drags over every pairing and hold, 416 went and 18 were refused, all
   circle–circle; the other 6 are with the Diameter deleted too, 2 of them "That would shrink Circle 2 to
   nothing"). No line pairing refused. The pose exists (move everything by the drag). Smaller
   drags (0.1 to 1 mm, (−2,1)) go, and the same drag goes when both equations are the Tangent's own or
   both another relation's (`review_y3_drag_sizes`, `logs/probes-3.log`). The bytes are kept. Not tried in
   the window, where a drag arrives in small steps.

4. **CONFIRMED (model) · small · this branch only.** Files written by this branch's earlier rounds: of 61
   (the last reviewer's `.solid-trim2` parts and the version-43 saves in its work folder, in
   `parts/old/`), 52 open with the same bytes on save and every Tangent true; 9 are refused as damaged
   with the solver's conflict ("This Solid document is damaged: item 2 Refused: the constraints cannot
   all hold. Conflicts with Point on: Point 4, Line 2, Tangent: Line 1, Circle 1 at Point 4"); these are
   the saves that held a Tangent across a gap (`repick-two`, `authored-repicked`, `r-damaged` and their
   kin). Four that open list a redundant relation (`r-face-joint-after`, `r-face-notice-window`,
   `r-old-explicit-split`, `r-old-split-after`). No released build wrote any of them.

5. **CONFIRMED (window) · small · the words are main's function.** Replace Reference of "Point on:
   Point 4, Line 1" to the other box edge (`replace-2-before`, click (659,300); `replace-8-before`, click
   (610,300)) is refused, and the saves keep the old bytes. The refusal is honest: the Tangent at Point 4
   names Line 1, so the point cannot be on both edges (x = 1 and x = −1) whatever the sizes. But what the
   person reads names the wrong relation: "The sketch cannot follow the changed part edges while holding
   Diameter 1 = 6 mm." (`crates/engine/src/part_reference/solve.rs:281` lists the dimensions; it does
   not name the Tangent).

6. **CONFIRMED (model) · small.** The receipt of a cut at a T drawn with a Point on says "Removed Point
   on: Point 3, Line 1 (Point 3 is now an end of the piece it lay on …)" while the same cut writes a new
   "Point on: Point 3, Line 1" under a new id (the tie of the right piece onto the left piece, which kept
   the name Line 1). Both statements are true of different curves, but the person reads that a relation
   went and then sees it in the list.

7. **Observation, by design · small.** A T whose end merely lies on a line (no relation): trimming the
   line between the T and a crossing ends the piece on the T's own end (the shared point is the tie,
   "two ends at one place"), and the tie between the pieces then holds the T's end on the line: 12
   freedoms become 11 (a new end with a Point on onto the T would have kept 12). Ruling 3 allows joining
   a new end to what it was cut against; I note it because the freedom of the uncut T changes.

8. **Small, numbers.** In the lever by the designer's steps, after the first cut a plain Tangent of the
   uncut small circle reads a gap of 2.4e-9 mm (over the brief's 1e-9), and the re-solve moved uncut
   points by up to 2.7e-5 mm (first cut) and 3.1e-4 mm (second cut). After both cuts every Tangent is
   under 1e-9. Before any trim the same plain Tangent already reads 1.2e-9 mm (`review_y4`,
   `logs/probes-4.log`): the solver's tolerance on a plain Tangent, the same solver as main's. Not a
   fault of the cut; noted because the brief's bar is 1e-9.

## 1. The last review's seven findings on this head

| # | Probe, as found | Result |
|---|---|---|
| 1 | Replace Reference, window, `replace-2-before` (659,300) and `replace-8-before` (610,300) | **Gone.** Refused ("…while holding Diameter 1 = 6 mm", finding 5 above), Save gives the old bytes (`cmp`: same) for both. |
| 2 | `angle-triangle-before`, window, Trim (491,598), Finish, Extrude 1 | **Gone.** 125 mm3 before and after; base stays (20,0)–(10,0), 10 mm; the receipt names Angle 1 = 60° and both Point on as gone with Line 1, and says which curves they no longer hold. |
| 3 | `loose-point-input`, window, Trim (813,446) | **Gone.** "Point 3 is a point, not a curve: Trim cuts curves, so nothing was cut." Bytes same. |
| 4 | `weld-input`, window, Trim (650,510) | **Gone.** Points 3 and 5 stay their own; 8 freedoms. |
| 5 | `joint-input`, window, Trim (659,307) | **Gone.** The Tangent keeps Point 4, nothing redundant, 9 freedoms (4+3+4 −1 Point on −1 direction; the line's own end needs no equation). |
| 6 | `zero-input`, window, Distance 1 to 0, delete "Point on: Point 3, Circle 1" | **Gone.** 2 freedoms (as the Coincident control); the saved Tangent keeps Point 3 on both curves: Point 3 at (8,6), |p| = 10, line ⟂ radius. |
| 7 | exit-delete, window: Trim, Delete, click (580,649) | **Gone.** "Trim ended. Pick an outline curve, point, dimension or relation to delete"; the click selects Line 1; bytes same before and after. |

## 2. A file that `main` opens, this branch opens the same

The model level (`probes/corpus.rs`, the last reviewer's harness, compiled into a private copy of
`b9f1f85e` and of the head; `logs/corpus-main.log`, `logs/corpus-branch*.log`, results in `out-main/`,
`out-branch/`, `out-branch2/`, compared by `probes/cmp2.py`): each document opened, its notes, per sketch
the freedom, the ordered redundant list, every solved point and radius, the bytes of a save with no
edit, and the display worker's final volume of every visible body. **517 of 517 the same** (figures to
1e-9, everything else the same text, saves byte for byte): the last reviewer's **78 of 78**; **21 of 21**
of my own (its stored and line pairings rescaled by 3.7 or 0.41, moved, every dimension scaled, the
order of the relations reversed); and **418 of 418** other documents from the notes that are in neither
the engineer's corpus nor the last reviewer's (by-hand 4 to 7, reviews I3, L, N, R and W). None was
refused by either build.

The window: 36 documents (the last reviewer's 12 further documents, its 3 window documents and my 21)
opened with the frozen main and with the branch, saved with no edit, Sketch 1 pressed: **36 of 36 the
same bytes and the same status lines** (freedoms, open points, outlines; `logs/gui-pair.txt`).

The engineer's record (`crates/model/tests/opens_as_main.rs`, fixtures `opens-as-main/`): it compares,
per file, whether it opens, its notes, whether a save with no edit gives the same bytes (else an FNV-1a
hash and length of the save), and per sketch the freedom, the redundant list, the solved points and
radii (to 1e-9), over 537 files and 288 authored cells. It was recorded at 02:24 and re-recorded at 07:20
(`2be34b6d`, `ba2954f4`) with "a build of main" of that morning, not with `b9f1f85e`; it still passes on
this head, which contains `b9f1f85e`. My direct comparison above is against `b9f1f85e`. By reading: every
engine change is inside the rows of a Tangent at a point (`relation_rows`, `point_on_given`), the row
owner map gives one row per relation for any file without one, and the reader's and `uses_removed`'s
changes touch only `TangentAt`, which no file of version 42 or earlier can hold.

## 3. A Tangent at a point holds its own point

- Routes that did it before: Replace Reference (refused, honest, words name the Diameter: finding 5);
  deleting the other relation at the point (all pairings and holds, saved and reopened: the point stays
  on both curves, every gap under 1e-9); a distance typed to zero (window, finding 6 above; model:
  freedom 5, nothing redundant, saved true).
- Routes no table has (`probes/review_y.rs`, `logs/probes-1.log`): a drag of the point by (4,−3) and of a
  far point, every pairing: true after each. Mirror of the pair, then Ø12, Undo, Redo: true. Row of three,
  Ø12, a drag: true. Ring of three about a curve point, Ø12: true. The point Coincident with a free point
  far away: goes, true; Coincident with the circle's centre: refused with the old bytes ("Conflicts with
  Tangent: Line 1, Circle 1 at Point 4, Diameter 1 = 20 mm, Coincident: Point 4, Point 3"), honest.
  Extruded 5 mm, then Ø12 and a drag: volume 565.4866776 mm3 = π·36·5, saved true; two Undos give
  1570.796 back. The box under `replace-2-before` widened to 6 mm in the window: the sketch follows with
  1 freedom and the saved Tangent true; with the circle's centre fixed the sketch is not built ("The part
  references conflict with Diameter 1 = 6 mm") and the saved sketch is the old, true pose.
  The curve made construction and back: **not run**, no shipped command turns an existing curve to
  construction.
- Is every refusal honest: the 27 refused cells of the table are all "the point deleted" where the point
  is a curve's own end, refused with "Select points that stand on their own" (main's rule for a curve's
  end, not the Tangent's). None of the 447 cells refuses a change of size, a drag or a deletion of a
  relation. Replace Reference: honest (above). The drag of finding 3 is the one refusal I found of an
  edit that has a pose.
- The other row deleted, saved, reopened, freedoms (every pairing × the six holds × which row): the point
  is held in every case, and the freedoms are the hand count (for example line–circle, nothing else: 9 −
  Ø − 3 = 5; Point on to the circle, then deleted: 5 and 5; Coincident to a point on the circle, then the
  Coincident deleted: 5, then 6 as the other point is free on the circle). My control (a plain Tangent
  with a Point on to each curve) cannot be made on either build: the solver calls the Tangent redundant
  there (main and branch alike, `logs/both-drag-*.log`), so the comparison is by hand count, not by a
  control file.
- Regularity from a rough drawing (0.7 mm off), each pairing at an end and inside a span (circle–circle
  has no end): all ten solve, nothing redundant, gaps 0 to 5.3e-12 mm, a drag of a far point and of the
  point itself go and stay true (`RY regular` lines).
- Earlier rounds' files: finding 4.
- The relation's own point-on equations taken out (private copy): engine table **26 of 30** cells fail;
  model: holds table **68 of 447**, and 6 tests fail in all (trim table 50 of 127, fate table 7 of 189,
  the version test, the neighbour Tangent, the Replace Reference test). The engineer's figures stand.

## 4. Trim moves no relation onto a curve it did not cut, and joins nothing it did not cut

- `angle-triangle-before`: the 60° goes and is named, the base stays 10 mm, 125 mm3 (window).
- My ten (`review_y_trims`, relations by id before and after, the receipt, how far uncut points moved):
  a T with a Point on; a T without; a circle with a Diameter cut by two lines, then Ø30; an arc cut in its
  middle; a line cut in its middle, one half then rotated; three cutters at one place (finding 2); a Row
  member; a slant with an Angle and a Distance going whole; a line cut twice; a line with a plain Tangent
  cut at the touch. Every relation that went is named in the receipt; uncut points moved 0 in all ten;
  the invariant held in all but the three cutters (permitted by it, finding 2) and the unrelated trim
  (finding 1).
- Every Trim of the engineer's tables (all of `trim_meetings`, the invariant's 611 trims plus mine),
  with `checked_trim` extended in the private copy to look up the receipt: **no relation that went is
  missing from the receipt** (0 unnamed). 63 trims change a relation and still say "Every relation and
  dimension stays"; in every table trim the changed relation is the cut curve's own (moved to a piece, or
  a plain Tangent at the touch turned into a Tangent at the new end), which the invariant allows; the one
  that names no cut curve is finding 1.
- Between the pieces of one cut: a line in two gets Point on of the other piece's ends onto the kept
  piece (or Horizontal and one Point on); an arc in two gets the shared centre and Equal. Rotating one
  half by a drag rotates both (collinear) and drags the cutters with them; resizing the cut circle's arc
  (Ø20 to Ø30) goes. Both relations are true after the edits; they do pin the halves to one line and the
  arc pieces to one radius, which the person can delete.
- A curve cut twice, a Row member trimmed, a dimension to a curve that goes: as listed, named.
- The lever from a blank sketch by the designer's steps (`review_y2_lever_receipts`): the two cuts remove
  only the four Point on that became ends ("Point 3 is now an end of the piece it lay on"), named; all
  four Tangents and both Diameters stay; 0 freedoms; **2514.416, 3013.634 (100 apart), 3474.982 (Ø36)
  mm2 and 34,749.824 mm3**. Nothing a designer drew is lost on this path.
- The heir put back (private copy: `trim/relations.rs` and `holds.rs` from `64ba9e22`, `hand_on` called
  again): **4 tests fail**, 16 of 44 neighbour cells and 21 of 189 fate cells, including the triangle.
  The engineer's figure is 6 tests and 34 of 44; my reversion (the whole old file) is not the same
  mutation as theirs, so I do not confirm their count, only that the tables catch it.

## 5. The thing under the pointer is the thing clicked (window)

`parts/r4.solid`: a click 0.1 mm from a construction line and 0.5 mm from a drawn one is the
construction line's refusal, bytes same; a click nearer the drawn one cuts it. A click equally near two
crossing lines: "Click inside a piece, away from the place where the curves meet", bytes same. A free
point over a line: finding 3 of the last review, gone. A reference edge (`replace-2-before`, (679,300)):
"Use Release Reference before trimming a converted edge", bytes same. A dimension's text: on "Ø20" of
`parts/r4dim.solid` (three clicks on the text) "Click a drawing curve to trim", nothing cut; on "Ø6" of
`replace-2-before`, (673,423), the circle beneath was taken as the curve clicked and refused for its own
reason ("meets Line 1 at one place only"). Trim's ranking does not include dimension text, so a text
lying within reach of a cuttable curve would cut that curve; I did not build that case (not run).

## 6. While Trim is armed the next click is Trim's, or Trim has ended and says so (window)

Trim and Tangent, each by eight exits (Escape, another tool, Delete, Undo, Redo, a click on the current
tree row, Finish Sketch, the row menu's Rename), on `parts/exit-input.solid`
(`logs/exits-branch.txt`): Escape, another tool, Delete and Finish end the command and say so, and
nothing is cut or saved half-done (bytes same). Undo, Redo, the tree row and Rename leave the command
armed and the status says so ("… Click a piece to trim", "Trim: click the piece to remove …", "Click a
line or a round curve for the Tangent relation …"); the next click is Trim's (it cuts the Row member)
or Tangent's (it selects Line 1 for the relation). Ruling 5 holds as worded.

The 86 cells not repaired: five tried on both builds (Line + Delete, Circle + Delete, Coincident +
Delete, Line + Undo, Arc + the row menu's Edit Sketch, `logs/exits-86.txt`): identical status lines and
identical bytes on the frozen main and on the branch. They are main's.

## 7. The fate table takes its kinds from the model's own list

A new kind added to `Constraint` (private copy): the engine does not compile (3 matches, including
`point_on_given`); with inert arms there, the model does not compile at 6 matches, among them both
matches of `Sketch::fate` (`trim/relations.rs:38`, `:90`). The list test reads the enum's source text
and would fail next. Something fails.

## 8. The runs (worktree, one at a time)

Worktree `.worktrees/reviewB` at `2511f9cd`, one after another (`logs/runs.txt`, `logs/run-*.log`):

| Run | Start – end | Result |
|---|---|---|
| `SOLID_SKETCH_COMPARE=1 cargo test --release --offline -p solid-model --no-fail-fast` | 15:39:40 – 16:08:28 | **745 passed, 0 failed** |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 16:08:28 – 16:13:58 | **443 passed, 0 failed** |
| `cargo test --release --offline -p solid --no-fail-fast` (the app's whole crate) | 16:13:58 – 16:22:30 | **907 passed, 0 failed, 4 ignored** |
| `tools/gate/volumes.sh` | 16:22:30 – 16:23:37 | **39 bodies compared, all as recorded** |
| `tools/gate/demos.sh` (every demo) | 16:23:37 – 16:36:20 | **34 passed, 0 did not** |

The private-copy runs (probes, mutations, the corpus) overlapped the model run's test phase with
`CARGO_BUILD_JOBS` of 6 or 2; the corpus runs used one core each.

## Probes not run, and why

- The construction toggle and back: no shipped command does it.
- A dimension's text lying over a cuttable curve within reach: not built (see §5).
- Finding 3's drag in the window: not tried; a window drag arrives in small steps.
- Finding 2's drag in the window: done at the model level only; the window shows the three ties and 13
  freedoms.
- The 86 exit cells: five of them, not all.
- The engineer's exact heir mutation: mine is a different reversion (§4).
- The runtime list test of ruling 6 with a new kind: stopped at the compile errors.
