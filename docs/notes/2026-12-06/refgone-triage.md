# refgone triage: why a sketch calls an edge "gone" that is on the screen

Engineer's report, 2026-12-06, read-only. Nothing repaired, nothing committed. Worktree
`.worktrees/fixhist` (tag v0.34.1) left unchanged; every probe ran in private copies:

- `refgone/solid` = `git archive v0.34.1`, own target, test `crates/model/tests/refgone.rs`
- `refgone/v034/solid` = `git archive v0.34`, own target, the same test adapted (older API)
- `refgone/case2.sh` drives a frozen build's hidden window (Delete Union 1 only)
- run outputs: `refgone/v034-run.txt`, `refgone/table-run.txt`, `refgone/table.md`,
  `refgone/run-*/app.log`

Started 08:30 (date), causes done 08:47, table run from 08:48.

## The three cases

### (i) Reproduced on the tag's code (all three) and on the tag's window (case 2)

Steps, through the document's commands on a copy of `parts/link.solid` (test
`case1_redraw_one_line`, `case2_delete_union1_only`, `case3_size_changed`):

1. Sketch 1: `sketch_remove_curve(Sketch 1, curve 4)` (Line 2, point 7 -> point 6), then
   `sketch_add_path` from point 7 to point 6 with `Shared(0,7)`, `Shared(1,6)` (new curve 7),
   then `Tangent(7, Arc 2)` and `Tangent(7, Arc 1)`; sketch buildable. Result: **13 rows fail
   or wait**: Sketch 2 "Extrude 1 edge (Arc 1 / top) is gone", Sketch 3 "(Arc 2 / top) is
   gone", Sketch 4 "(Arc 1 / top) is gone", Fillet 1 "(Arc 1 / top) is gone. The saved pick
   needs a replacement", Hole 1, Hole 2, Chamfer 1 failed, Union 1, Extrude 2, Union 2,
   Extrude 3, Cut 1, Extrude 4 wait. (The designer counted 11; the test counts the two
   Extrudes of the bosses as well.)
2. `delete_rows([Union 1])` (what "Delete Union 1 only" does): Hole 1, Sketch 4 ("Extrude 1
   edge (Arc 1 / top) is gone"), Fillet 1 ("... is gone"), Chamfer 1 fail; Cut 1 and Extrude 4
   wait. Bar (`plan_deletion_measured`): "Delete Union 1 and what is built on it: Hole 1 and
   Chamfer 1? Extrude 2 and Sketch 2 go with them" [Delete 5 | Delete Union 1 only].
   **On the hidden window of the frozen v0.34.1 build** (Union 1 row, Delete, "Delete Union 1
   only"): the same bar words, then "Hole 1 (failed)", "Cut 1 (waiting for Sketch 4)",
   "Extrude 4 (waiting for Sketch 4)", "Sketch 4 (failed)", "Fillet 1 (failed)",
   "Chamfer 1 (failed)", and on Sketch 4: "Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.
   Press Edit Sketch, click the lost curve, ...".
3. Sketch 1 Diameter (Arc 1) 50 -> 60 with the boss at 50, and 50 with the boss at 40 (the
   designer's state): both give Sketch 4 "Extrude 1 edge (Arc 1 / top) is gone", Fillet 1 "...
   is gone", Cut 1 and Extrude 4 wait (4 rows).

Cases 1 and 3 were not driven on the window (sketch editing by remote not scripted in the
time); they were run through the document's commands only.

### (ii) Is it this batch's, or older?

- **Case 1 is older: v0.34 has it.** The same test on `git archive v0.34` (link saved down to
  version 42: the three `split_junction` marks removed) gives the same 13 rows and the same
  words (with v0.34's tail "Edit the sketch to replace or release the reference."). The body
  of Extrude 1 holds the same one edge with ends `[side#5, side#7]` against the stored
  `[side#4, side#5]`, exactly as on v0.34.1.
- **Cases 2 and 3 are this batch's: first in `main-bin-5cf94c13`** (merge fillet2, which
  brings commit 264e026f "Keep split boss junction picks", the `split_junction` names, file
  version 44). Run:
  - `main-bin-5cf94c13` and `main-bin-v0.34.1`, window, `link.solid`, Delete Union 1 only:
    Sketch 4 fails "is gone" (both).
  - `reviewAB/bin-v034` and `main-bin-c84ea8e3` cannot open version 44; they ran on
    `link-v42-noends.solid` (version 42, Sketch 4's and Fillet 1's piece names without ends,
    which is how those builds name a piece of the split rim: the v0.34 probe prints both
    pieces with `ends[]`). As opened: "Sketch 4 and Fillet 1 failed and are left out" (the
    v0.34 test gives the words: "Extrude 1 edge (Arc 1 / top) has split"). After Delete
    Union 1 only: Hole 1, Fillet 1 ("A 3 mm fillet does not fit"), Chamfer 1 fail, and
    **Sketch 4 builds**. In the v0.34 test, case 3 (60/50 and 50/40) also leaves Sketch 4
    built.
  - So before 5cf94c13 a reference to one half of the flush boss rim could not be held at
    all ("has split" on the next rebuild); since 5cf94c13 it is held, by an end that is only
    there while the rim is split, and is lost when the rim is whole again.
  - Not run: the builds bcf42d04, b9f1f85e (bracketed by v0.34 and c84ea8e3, which agree);
    26754ccd, bc746045 (bracketed by 5cf94c13 and v0.34.1, which agree). Not built from source
    at 5cf94c13 or c84ea8e3.

### (iii) The cause, by running

**How a sketch's reference to an edge is stored.** In the item's `pick_names` (one per part
curve) and the sketch's `part_curves` `[curve, first point, source]`. The name
(`crates/engine/src/names.rs:13`) is: `faces` = the two incident surface names (item, role,
curve number, parents such as `outline 3`); `ends` = for an open edge, **the other faces at
each end**; `split_junction`; a description; curve labels. No position, no piece number, no
signature of the curve is used for matching. The last solved pose of the projected curve is
kept in the sketch's own geometry, but not used to choose. As saved in `link.solid`:

- Sketch 2: faces `[2:side#1, 2:top<outline 3>]`, ends `[[2:side#4], [2:side#5]]` (side#4 is
  the face of Line 2, side#5 of Line 3).
- Sketch 4: the same faces, ends `[[], [2:side#4]]`, `split_junction: true` (one half of the
  rim, split where the flush boss's seam meets it at (25, 0)).

**How it is found again.** `ReferenceSketch::project_sources`
(`crates/engine/src/part_reference/solve.rs:323-331`) takes every edge of the rebuilt input
body, keeps those for which `ProjectedEdge::orientation_for`
(`crates/engine/src/part_reference.rs:160-182`) answers, and needs exactly one: none ->
**"is gone" (solve.rs:329)**, two or more -> "has split". `orientation_for` asks: faces equal
(exact, curve numbers and parents included), and then `name.ends.is_empty() ||
(same number of ends && every end's face list equal)` (part_reference.rs:179). The ends are
written by `EndFaces::name` (`crates/engine/src/exact/names.rs:489-497`) for **every open
edge**, not only "when the face pair repeats" as the field's comment (names.rs:18) says;
`qualify_shared_edges` (exact/names.rs:505-547) writes them for the flush-boss halves. The
Fillet's resolver (`crates/engine/src/bindings.rs:87-152`, `index`) has the same literal rule
(`name.ends == p.ends`, line 89), with fallbacks only for blends and for faces, and says "is
gone" at line 150: that is why Fillet 1 fails with the same words in all three cases.

**What the body holds under that name at that moment** (probe prints, both trees):

| case | stored (faces / ends) | body holds, same two faces | ends now |
|---|---|---|---|
| 1, Sketch 2 | side#1+top / `[side#4],[side#5]` | **one** edge, the same arc, ends (2.32, +-24.89), centre 0 | `[side#5],[side#7]` (Line 2 is now curve 7) |
| 1, Sketch 4 | side#1+top / `[],[side#4]` | one edge (whole rim) | `[side#5],[side#7]` |
| 2, Sketch 4 | side#1+top / `[],[side#4]` | **one** edge, the whole rim (no boss, no seam) | `[side#4],[side#5]` |
| 3, Sketch 4 | side#1+top / `[],[side#4]` | **one** edge, the whole rim (rim no longer flush with the boss) | `[side#4],[side#5]` |

Before the edit (link as saved) the body holds two pieces, ends `[],[side#4]` and
`[],[side#5]`. In no case is there no edge, or several pieces: there is always exactly one
edge between the same two faces, on the same circle; only its end faces differ.

### (iv) The rule the code implements

A reference to an edge is found again only if the rebuilt body has exactly one edge between
the two same-named faces whose list of faces at each end is also the same, name for name,
as when it was picked (a reference stored without ends takes any edge between the two faces).
It differs from "the edge between the same two faces, and if there are several pieces, the
piece nearest where it was" in two ways: the end faces are a condition, not a tie-breaker, so
an edge whose neighbour at an end was redrawn (a new curve number) or which is no longer cut
by a seam is "gone" though it is the only edge between those faces; and no place is kept or
used, so between several pieces nothing chooses by position.

### (v) What Delete's bar counts and why Sketch 4 was not in it

`plan_deletion_measured` (`crates/model/src/document/delete_plan.rs:288-360`) names a row as
"built on" what goes when one of its references names a row that goes, read by `named_items`
(delete_plan.rs:106-117): the items of every face in the name, their parents, and the items
of the faces at the edge's ends. Sketch 4's reference names only item 2 (Extrude 1):
`2:side#1`, `2:top<2:outline 3>` and the end `2:side#4`. Nothing of Union 1, Extrude 2 or
Sketch 2 appears in it, although the end `[]` (the seam vertex) exists only because Extrude 2's
flush cylinder splits the rim. The bar reads names, the resolver reads the topology; the
dependence on the boss is in neither name. Fillet 1 (the same piece name) is left out of the
bar for the same reason; Hole 1 is named (its face is "the top of Extrude 2") and Chamfer 1
(Hole 1's wall).

## How wide

Test `table` in `refgone/solid/crates/model/tests/refgone.rs`, on copies of `link.solid`,
`cover.solid`, `plate.solid` from `docs/notes/2026-12-06/by-hand-10/parts/`. Each cell opens the
part afresh, makes one edit through the document's commands, builds every part
(`build_history`, `MeshEngine`, exact) and, for every stored reference of every row that is not
suppressed (sketch part references, sketch support faces, Hole faces, Fillet/Chamfer edges,
pattern axes), looks on the body that reference is resolved on (a sketch's `support_ids`, a
feature's first input) and counts:

- **survive**: exactly one edge (face) of the same two face names and the same ends;
- **GONE while pair exists**: none with the same ends, but one or more between the same two
  faces (the count that matters);
- **renamed**: no edge between faces of those names, but one between faces of the same maker and
  role whose curve number (or parent) changed: the curve that made the face was itself
  replaced, so the face has a new lasting name (rightly lost by name; a person may still call it
  the same face);
- **rightly gone**: no edge or face of those names, and its maker built;
- **downstream**: its maker did not build (lost behind an earlier failure; not counted).

My counting mirrors the rule of (iv) (faces equal; ends empty or equal; a corner name matched
against either end); it is not the resolver itself. Every row's own words are printed beside
it (`table-run.txt`); in each of the 9 cells with a middle count, the rows holding the counted
references fail with "<that edge> is gone" (Sketch 2/3/4, Fillet 1). In all 31 middle-count references across the table the body held
**exactly one** edge between the same two faces (`pair 1, ends-exact 0`): never none, never
several.

Edits that could not be made as written (not run): cover Sketch 3 "Line 1 trimmed away, drawn
back" (the relation Distance Origin to Line 4 = 42 refused the trim); cover "Delete Hole 2 only"
and "Delete Hole 3 only" (refused: a Circular Pattern repeats each). Not in the table: a redrawn
arc on the cover or plate (their referenced sketches have no arc: a circle redrawn stands for
it); edits to the link's Sketch 4 and the plate's Sketches 2 to 4 (nothing refers to their
faces except through the Cuts, which are in the table); the "relations made again" after a
redrawn arc lost the origin's Fix with the orphaned centre (`relation Coincident(10, 2): Missing
point 2`), so that cell is a web whose arc centre is free, which builds.

### The table (second run, 08:54-08:59; `table.md`; first run without the downstream column in `table-first-run.md`)

Counts are references (a Fillet of four edges holds four). "rows failing (new)" includes rows
that wait.

| part | sketch / row | edit | rows failing (new) | refs survive | refs GONE while pair exists | refs lost because a face was renamed | refs rightly gone | refs downstream of a failed row (not counted) | first words |
|---|---|---|---|---|---|---|---|---|---|
| link | — | as saved | 0 | 16 | 0 | 0 | 0 | 0 | |
| link | Sketch 1 | line redrawn (Line 2) | 13 (13 new) | 2 | **5** | 0 | 0 | 9 | Sketch 2: Sketch 2: Extrude 1 edge (Arc 1 / top) is gone.; Sketch 3: Sketch 3: Extrude 1 edge (Arc 2 / top) is gone.; Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Hole 2: Hole 2: the top of Extrude 3 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Sketch 1 | arc redrawn (Arc 1) | 9 (9 new) | 9 | **0** | 4 | 0 | 3 | Sketch 2: Sketch 2: Extrude 1 edge (Arc 1 / top) is gone.; Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 bottom / Hole 1 wall is not there because Hole 1 failed |
| link | Sketch 1 | Line 2 trimmed away, drawn back | 13 (13 new) | 2 | **5** | 0 | 0 | 9 | Sketch 2: Sketch 2: Extrude 1 edge (Arc 1 / top) is gone.; Sketch 3: Sketch 3: Extrude 1 edge (Arc 2 / top) is gone.; Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Hole 2: Hole 2: the top of Extrude 3 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Sketch 1 | point moved: centre distance 140->145 | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Sketch 1 | notch in Line 3 | 13 (13 new) | 2 | **5** | 0 | 0 | 9 | Sketch 2: Sketch 2: Extrude 1 edge (Arc 1 / top) is gone.; Sketch 3: Sketch 3: Extrude 1 edge (Arc 2 / top) is gone.; Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Hole 2: Hole 2: the top of Extrude 3 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Sketch 1 | notch in Line 3, taken out | 13 (13 new) | 2 | **5** | 0 | 0 | 9 | Sketch 2: Sketch 2: Extrude 1 edge (Arc 1 / top) is gone.; Sketch 3: Sketch 3: Extrude 1 edge (Arc 2 / top) is gone.; Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Hole 2: Hole 2: the top of Extrude 3 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Sketch 1 | Extrude 1 Mid Plane -> Blind | 1 (1 new) | 16 | **0** | 0 | 0 | 0 | Fillet 1: The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm. |
| link | Sketch 1 | Extrude 1 direction | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Sketch 2 | circle redrawn | 2 (2 new) | 13 | **0** | 1 | 2 | 0 | Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 bottom / Hole 1 wall is not there because Hole 1 failed |
| link | Sketch 2 | dia 50->48 | 4 (4 new) | 13 | **3** | 0 | 0 | 0 | Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement. |
| link | Sketch 2 | Extrude 2 Mid Plane -> Blind | 2 (2 new) | 14 | **1** | 0 | 1 | 0 | Fillet 1: Fillet 1: Extrude 1 edge (bottom / Arc 1) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 bottom / Hole 1 wall is gone. The saved pick needs a replacement. |
| link | Sketch 3 | circle redrawn | 6 (6 new) | 10 | **0** | 4 | 2 | 0 | Hole 2: Hole 2: the top of Extrude 3 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: edge at Extrude 1 top / Extrude 3 Circle 1 is gone.; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 3 Circle 1 is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Sketch 3 | dia 24->22 | 4 (4 new) | 15 | **1** | 0 | 0 | 0 | Sketch 4: Sketch 4: edge at Extrude 1 top / Extrude 3 Circle 1 is gone.; Fillet 1: The face of Extrude 1 is 1 mm wide beside this edge. A 3 mm fillet needs 3 mm. |
| link | Sketch 3 | Extrude 3 Mid Plane -> Blind | 2 (2 new) | 14 | **0** | 0 | 2 | 0 | Fillet 1: Fillet 1: edge at Extrude 1 bottom / Extrude 3 Circle 1 is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is gone. The saved pick needs a replacement. |
| link | Union 1 | Delete only | 6 (6 new) | 9 | **3** | 0 | 3 | 0 | Hole 1: Hole 1: the top of Extrude 2 (removed) is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 bottom / Hole 1 wall is not there because Hole 1 failed |
| link | Union 1 | suppressed | 6 (6 new) | 10 | **3** | 0 | 3 | 0 | Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: Extrude 1 edge (Arc 1 / top) is gone.; Fillet 1: Fillet 1: Extrude 1 edge (Arc 1 / top) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 bottom / Hole 1 wall is not there because Hole 1 failed |
| link | Union 1 | suppressed, on again | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Union 2 | Delete only | 6 (6 new) | 9 | **0** | 0 | 6 | 0 | Hole 2: Hole 2: the top of Extrude 3 (removed) is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: edge at Extrude 1 top / Extrude 3 (removed) Circle 1 is gone.; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 3 (removed) Circle 1 is gone. The saved pick needs a repla; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Union 2 | suppressed | 6 (6 new) | 10 | **0** | 0 | 6 | 0 | Hole 2: Hole 2: the top of Extrude 3 is gone. The saved pick needs a replacement.; Sketch 4: Sketch 4: edge at Extrude 1 top / Extrude 3 Circle 1 is gone.; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 3 Circle 1 is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 3 bottom / Hole 2 wall is not there because Hole 2 failed |
| link | Union 2 | suppressed, on again | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Hole 1 | Delete only | 1 (1 new) | 13 | **0** | 0 | 2 | 0 | Chamfer 1: Chamfer 1: edge at Extrude 2 top / Hole 1 (removed) wall is gone. The saved pick needs a replacemen |
| link | Hole 1 | suppressed | 1 (1 new) | 13 | **0** | 0 | 2 | 0 | Chamfer 1: Chamfer 1: edge at Extrude 2 top / Hole 1 wall is gone. The saved pick needs a replacement. |
| link | Hole 1 | suppressed, on again | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Hole 2 | Delete only | 1 (1 new) | 13 | **0** | 0 | 2 | 0 | Chamfer 1: Chamfer 1: edge at Extrude 3 top / Hole 2 (removed) wall is gone. The saved pick needs a replacemen |
| link | Hole 2 | suppressed | 1 (1 new) | 13 | **0** | 0 | 2 | 0 | Chamfer 1: Chamfer 1: edge at Extrude 3 top / Hole 2 wall is gone. The saved pick needs a replacement. |
| link | Hole 2 | suppressed, on again | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Cut 1 | Delete only | 0 (0 new) | 13 | **0** | 0 | 0 | 0 |  |
| link | Cut 1 | suppressed | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Cut 1 | suppressed, on again | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| link | Hole 3 | Delete only | 0 (0 new) | 15 | **0** | 0 | 0 | 0 |  |
| link | Hole 3 | suppressed | 0 (0 new) | 15 | **0** | 0 | 0 | 0 |  |
| link | Hole 3 | suppressed, on again | 0 (0 new) | 16 | **0** | 0 | 0 | 0 |  |
| cover | — | as saved | 0 | 9 | 0 | 0 | 0 | 0 | |
| cover | Sketch 1 | circle redrawn | 12 (12 new) | 0 | **0** | 4 | 0 | 5 | Sketch 2: Sketch 2: the top of Extrude 1 is gone. Pick a flat face.; Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Hole 2: Hole 2: the top of Extrude 1 is gone. The saved pick needs a replacement.; Circular Pattern 1: Circular Pattern 1: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Cut 1: Cut 1: its tool Extrude 3 failed; Sketch 3: Sketch 3: the top of Extrude 1 is gone. Pick a flat face.; Hole 3: Hole 3: the top of Extrude 2 is gone. The saved pick needs a replacement.; Circular Pattern 2: Circular Pattern 2: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 2 Circle 2 is gone. The saved pick needs a replacement. |
| cover | Sketch 1 | dia 100->104 | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 1 | Extrude 1 Blind -> Mid Plane | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 1 | Extrude 1 direction | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 2 | circle redrawn | 5 (5 new) | 4 | **0** | 3 | 2 | 0 | Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Circular Pattern 1: Circular Pattern 1: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Hole 3: Hole 3: the top of Extrude 2 is gone. The saved pick needs a replacement.; Circular Pattern 2: Circular Pattern 2: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 2 Circle 2 is gone. The saved pick needs a replacement. |
| cover | Sketch 2 | dia 50->54 | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 2 | Extrude 2 Blind -> Mid Plane | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 3 | line redrawn (Line 1) | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 3 | Line 1 trimmed away, drawn back | not made: Refused: the constraints cannot all hold. Conflicts with Distance Origin to Line 4 = 42 mm. | | | | |
| cover | Sketch 3 | point moved: 42->40 | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 3 | notch in Line 3 | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Sketch 3 | notch in Line 3, taken out | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Union 1 | Delete only | 5 (5 new) | 2 | **0** | 0 | 5 | 0 | Hole 1: Hole 1: the top of Extrude 2 (removed) is gone. The saved pick needs a replacement.; Circular Pattern 1: Circular Pattern 1: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Hole 3: Hole 3: the top of Extrude 2 (removed) is gone. The saved pick needs a replacement.; Circular Pattern 2: Circular Pattern 2: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 2 (removed) Circle 2 is gone. The saved pick needs a repla |
| cover | Union 1 | suppressed | 5 (5 new) | 4 | **0** | 0 | 5 | 0 | Hole 1: Hole 1: the top of Extrude 2 is gone. The saved pick needs a replacement.; Circular Pattern 1: Circular Pattern 1: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Hole 3: Hole 3: the top of Extrude 2 is gone. The saved pick needs a replacement.; Circular Pattern 2: Circular Pattern 2: edge at Extrude 2 top / Hole 1 wall is not there because Hole 1 failed; Fillet 1: Fillet 1: edge at Extrude 1 top / Extrude 2 Circle 2 is gone. The saved pick needs a replacement. |
| cover | Union 1 | suppressed, on again | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Hole 1 | Delete only | 2 (2 new) | 6 | **0** | 0 | 2 | 0 | Circular Pattern 1: Pattern: edge at Extrude 2 top / Hole 1 (removed) wall is gone. Choose X, Y or Z in Axis, ; Circular Pattern 2: Pattern: edge at Extrude 2 top / Hole 1 (removed) wall is gone. Choose X, Y or Z in Axis,  |
| cover | Hole 1 | suppressed | 2 (2 new) | 6 | **0** | 0 | 2 | 0 | Circular Pattern 1: Pattern: edge at Extrude 2 top / Hole 1 wall is gone. Choose X, Y or Z in Axis, or recreat; Circular Pattern 2: Pattern: edge at Extrude 2 top / Hole 1 wall is gone. Choose X, Y or Z in Axis, or recreat |
| cover | Hole 1 | suppressed, on again | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Hole 2 | Delete only | not made: "Hole 2 was not deleted: Circular Pattern 1 repeats it. Delete Circular Pattern 1 first" | | | | |
| cover | Hole 2 | suppressed | 0 (0 new) | 8 | **0** | 0 | 0 | 0 |  |
| cover | Hole 2 | suppressed, on again | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Cut 1 | Delete only | 0 (0 new) | 8 | **0** | 0 | 0 | 0 |  |
| cover | Cut 1 | suppressed | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Cut 1 | suppressed, on again | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| cover | Hole 3 | Delete only | not made: "Hole 3 was not deleted: Circular Pattern 2 repeats it. Delete Circular Pattern 2 first" | | | | |
| cover | Hole 3 | suppressed | 0 (0 new) | 8 | **0** | 0 | 0 | 0 |  |
| cover | Hole 3 | suppressed, on again | 0 (0 new) | 9 | **0** | 0 | 0 | 0 |  |
| plate | — | as saved | 0 | 18 | 0 | 0 | 0 | 0 | |
| plate | Sketch 1 | line redrawn (Line 1) | 2 (2 new) | 11 | **0** | 3 | 4 | 0 | Fillet 1: Fillet 1: Extrude 1 edge (Line 1 / Line 4) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 top / Fillet 1 blend is not there because Fillet 1 failed |
| plate | Sketch 1 | Line 1 trimmed away, drawn back | 2 (2 new) | 11 | **0** | 3 | 4 | 0 | Fillet 1: Fillet 1: Extrude 1 edge (Line 1 / Line 4) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 top / Fillet 1 blend is not there because Fillet 1 failed |
| plate | Sketch 1 | point moved: length 150->160 | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |
| plate | Sketch 1 | notch in Line 3 | 2 (2 new) | 11 | **0** | 3 | 4 | 0 | Fillet 1: Fillet 1: Extrude 1 edge (Line 2 / Line 3) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 top / Fillet 1 blend is not there because Fillet 1 failed |
| plate | Sketch 1 | notch in Line 3, taken out | 2 (2 new) | 11 | **0** | 3 | 4 | 0 | Fillet 1: Fillet 1: Extrude 1 edge (Line 2 / Line 3) is gone. The saved pick needs a replacement.; Chamfer 1: Chamfer 1: edge at Extrude 2 top / Fillet 1 blend is not there because Fillet 1 failed |
| plate | Sketch 1 | Extrude 1 Blind -> Mid Plane | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |
| plate | Sketch 1 | Extrude 1 direction | 4 (4 new) | 12 | **0** | 6 | 0 | 0 | Hole 1: The hole entry is outside its named face.; Linear Pattern 1: Linear Pattern 1: Hole 1 failed, so there is no feature to repeat; Mirror 1: Mirror 1: Linear Pattern 1 failed, so there is no feature to repeat; Chamfer 1: Chamfer 1: Extrude 1 edge (Line 1 / bottom) is gone. The saved pick needs a replacement. |
| plate | Cut 1 | Delete only | 1 (1 new) | 12 | **0** | 0 | 5 | 0 | Chamfer 1: Chamfer 1: edge at Extrude 2 (removed) top / Fillet 1 blend is gone. The saved pick needs a replace |
| plate | Cut 1 | suppressed | 1 (1 new) | 13 | **0** | 0 | 5 | 0 | Chamfer 1: Chamfer 1: edge at Extrude 2 bottom / Fillet 1 blend is gone. The saved pick needs a replacement. |
| plate | Cut 1 | suppressed, on again | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |
| plate | Cut 2 | Delete only | 0 (0 new) | 17 | **0** | 0 | 0 | 0 |  |
| plate | Cut 2 | suppressed | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |
| plate | Cut 2 | suppressed, on again | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |
| plate | Cut 3 | Delete only | 0 (0 new) | 17 | **0** | 0 | 0 | 0 |  |
| plate | Cut 3 | suppressed | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |
| plate | Cut 3 | suppressed, on again | 0 (0 new) | 18 | **0** | 0 | 0 | 0 |  |

### Totals over the 71 cells made (python over `table.md`)

| part | survive | **GONE while the pair exists** | renamed (curve replaced) | rightly gone | downstream |
|---|---|---|---|---|---|
| link | 389 | **31** | 9 | 33 | 39 |
| cover | 181 | **0** | 7 | 16 | 5 |
| plate | 241 | **0** | 18 | 26 | 0 |
| all | 811 | **31** | 34 | 75 | 44 |

All 31 are on the link, in 9 cells, and every one of them is an **open edge whose end faces
changed** while the edge itself stayed: redraw, trim-and-redraw, notch, notch taken out of
Sketch 1 (5 each: Sketch 2, Sketch 3, Sketch 4, Fillet 1 twice); the boss no longer flush with
the web's end (boss dia 50->48: 3; small boss 24->22: 1, Sketch 4's "edge at Extrude 1 top /
Extrude 3 Circle 1"); Extrude 2 Blind instead of Mid Plane (1: Fillet 1's "bottom / Arc 1",
the bottom rim no longer split); Union 1 deleted alone or suppressed (3 each). Every one has
exactly one edge between the same two faces in the body (`pair 1`). The cover's references
are to closed rims (no ends) and faces, the plate's to straight edges whose end faces are the
plate's own top and bottom: none of them meets this fault in these edits.

Not this fault, seen on the way (for the record, not diagnosed): a redrawn curve renames its
own faces, so references to them are lost by design (34; e.g. the plate's Line 1 redrawn loses
Fillet 1's "Line 1 / Line 4"); the plate's Extrude 1 direction flipped: "Hole 1: The hole entry
is outside its named face" and Chamfer 1 "Extrude 1 edge (Line 1 / bottom) is gone" (top and
bottom trade names); the link's Extrude 2 Blind and Extrude 3 Blind make Chamfer 1 "edge at
Extrude 2 bottom / Hole 1 wall is gone" (the bottom of the boss moved, rightly).

## One cause or not

One rule explains all three cases: the end faces are a condition of the match
(`part_reference.rs:179`, and `bindings.rs:89` for Fillet and Chamfer). Two ways of changing
them meet it: a neighbour curve replaced (case 1, older than v0.34) and a seam that comes and
goes with the boss (cases 2 and 3, since 5cf94c13, whose split-junction names made a piece
reference hold at all). Case 2's silence in Delete's bar is a second, smaller cause: the bar
reads the items named in the reference, and the seam's maker is not among them.

## What a repair would have to change (not built)

The matcher (both resolvers) would have to take the edge between the same two faces when it is
the only one, and among several pieces use the ends, then the stored pose (the nearest piece
to where the sketch last held it), only as a tie-breaker, keeping a corner reference's end;
and Delete's bar would then have nothing new to name.

## Not run

- Cases 1 and 3 on a window (document commands only); case 2 on the windows of 5cf94c13,
  v0.34.1 (link.solid), c84ea8e3, v0.34 (a version-42 file I derived, not a part made on those
  builds by hand).
- Frozen builds bcf42d04, b9f1f85e, 26754ccd, bc746045 (bracketed by builds that agree).
- No part was made again from scratch on v0.34; its behaviour on the split rim was read from
  the v0.34 code's own naming of the pieces (`ends[]`) and from `link-v42-noends.solid`.
- The four not-made cells above; arcs on the cover and plate; the plate's Sketches 2 to 4 and
  the link's Sketch 4 as edited sketches.
- No STEP, no volumes, no `cargo test` of the crates (nothing was changed in them).
