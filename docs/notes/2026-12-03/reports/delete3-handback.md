# delete3: a part keeps its body after "Delete ... only"; Delete says what it removed (by-hand 8 finding 2; review I3 findings 3, 4 and 9)

Engineer: Claude (Opus, high effort), the one who wrote Delete. Worktree
`.worktrees/v016`, branch `delete3`, handed back at `637996ac` on 2026-12-03 at about
20:40. Brief: the two messages summarised in `rulings/by-hand-8-assignments.md`.

## The hand-back, as given

**Can this be merged: Yes.** Branch `delete3` at 637996ac (`main` merged; it was already
up to date). Every target builds, all 34 demos pass, 2103 tests pass with none failing,
and the table of volumes reads "38, all as recorded".

**What the tester's "Delete Union 1 only" really did, and why.** I repeated it on the
hidden window and saw the same states.
- **Every row waited.** Sketch 4's projected circles named Extrude 2, which went, so
  Sketch 4 failed. The history then marked Hole 1 as waiting rather than failed, so it
  passed no body on and every row above it waited.
- **The view kept the bosses.** The window treated the Hole's point sketch as an open
  profile, so it kept drawing the part's last body.
- **The repair tries failed.** Release Reference itself works. My best explanation, not
  checked on the old build, is that a stale failure from an earlier raw build was never
  cleared, so the rows went on reading "waiting".
- **"Sketch 5 (waiting for Rib 1)" after Delete 6.** The Rib fails on its own once the
  bosses are gone. The slot's sketch then waited on that failed Rib instead of standing
  on the body the Rib passes on. Its cause is not the Rib's own sketch.

**What the plate does now on the hidden window**
- **Delete 6:** 35,280 mm3; Rib 1 failed, every other row left built.
- **Delete Union 1 only:** 35,280 mm3. Hole 1, Sketch 4 and Chamfer 1 fail, and the
  Hole's reason says where to press. The view shows the plate without the bosses.
- **Repair:** Edit Sketch opens with the words to click the lost curve and press Release
  Reference. After that, 34,940.708 mm3 (35,280 - 2 pi 9 6).

**Third pass**
- **Finding 3:** the receipt names the sketches that go: "Deleted Loft 1 with Sketch 1 and
  Sketch 2".
- **Finding 4:** a Hole's end is looked for on every branch under it.
- **Finding 9:** one choice of survivor for everything re-pointed.

**Tests:** `crates/model/tests/delete_only_states.rs` (the plate's states and volumes, the
repair, and every "only" the bar offers), `delete_references.rs`, and the tests in
`delete_plan.rs`.

**Shared files I changed:** `crates/model/src/document/history.rs` (the history rules);
app `history.rs` and `combine.rs` (one line each); `features.rs`, `finish.rs`,
`deletion.rs`.

**Not done:** the bar does not warn that the Rib will fail. The table is not yet tested
through every route: a pattern or Mirror copy, or Sweep, Revolve or Rib owners.

## The architect's reading before the merge

- No change under `vendor/`.
- The branch had merged `main` before `digits3` landed, so the two meet on `main`: one
  conflict, the changelog (both added an entry at the top). Resolved by making Delete the
  second piece of the one `## v0.34.1: repairs only` entry, with one list of known
  problems.
- The shared history rules, read (`crates/model/src/document/history.rs`,
  `app/src/history.rs`, `app/src/combine.rs`, `app/src/features.rs`): a failed finish
  passes its body on, so what stands on it stands on that body and does not wait (the
  same answer as when the finish is deleted, N-050); a Hole or a Rib whose sketch failed
  fails with a reason that says where to press, and passes its body on; a row the part's
  history built has no failure left over from an earlier raw request; a Hole's points
  and a Rib's line are not profiles, so the view no longer keeps the last body for them.
  Each is the rule stated once at the place every case passes.
- Checked on the merged tree before the commit: see the merge note at the end.

## Left, and sent back to the same engineer when a place is free

- Decision N-100's acceptance table is not complete: each entry of the table at the head
  of `delete_plan.rs` tested by every route to it (through the stock chain, a Boolean's
  tool branch, a pattern's or a Mirror's copy, a nested cutter; with Sweep, Revolve and
  Rib as owners of sketches), on what is observed to go, stay and move, with the same
  bytes after Undo. The reviewer's fourth pass will run exactly this.
- The bar does not say beforehand that a later feature with no reference to the deleted
  row will fail (known problem in the changelog).
- The engineer's explanation of why the tester's six repair tries failed is a best
  guess, not checked on the old build.

## The merge (architect, 21:11)

`git merge --no-ff delete3`, one conflict (the changelog), resolved as above. On the
merged tree: every target compiled; the model's and the app's tests: 1,538 passed, 0
failed; `tools/gate/demos.sh demos/v0.34.sh demos/v0.20.sh`: both passed.

## Second branch, `delete4`: the table by every route (decision N-100)

Handed back at `deed38dc`, in `.worktrees/v016`. **Not merged: it is reviewed on its
branch first** (review L, third branch, in `.worktrees/v018`).

**Can this be merged: Yes.** Branch `delete4` at deed38dc (main merged at 21:19; since then
main has only notes). Every target builds, all 34 demos pass, 2113 tests pass, and the
table of volumes reads "38, all as recorded".

**The table** (`crates/model/src/document/delete_table.rs`): 18 entries x 6 routes = 108
cells.
- **Entries:** every `Reference` kind, with the Sketch line split into its 7 owners
  (Extrude, Revolve, Revolve Cut, Loft, Sweep, Rib, Hole at points).
- **Routes:** the stock chain, a tool branch one deep, a tool branch two deep, a Pattern
  copy, a Mirror copy, and a finish between.
- **Kept complete by the compiler:** both lists are matched exhaustively, so a new entry or
  route does not compile without its cells.
- **Checked in each cell after the delete:** whether the row goes or stays; that what went
  equals what the bar named, or that the receipt names it; that nothing that stays has
  moved in the world; that nothing that stays keeps a reference to a row that went; every
  part's history: it has a body, and nothing waits for a row that did not fail on its own;
  the same JSON after one Undo.
- **Also with "Delete ... only":** 38 cells, wherever the bar offers it.
- **10 cells cannot be built,** each says why by name: Seed on 5 routes (the document
  repeats only the last feature of a part) and Plane link on 5 (a plane is deleted only
  directly).

**It found one fault, in 11 cells.** Deleting a Cut inside a Boolean's tool deleted the
outer Cut and everything on it. The tool reference now breaks only when the tool's body is
gone: the one rule in `Reference::needs_body`.

**Bar says beforehand what will fail:** not done. Whether the Rib has anything to reach is
known only by building the part without the row; the known problem now says so.

**Tester's six tries:** I ran the tag build on the tester's own file. Releasing both lost
circles repairs the part, which refutes my earlier guess. The cause is unconfirmed; my
reading is that while any one lost curve remained, the tag left every row waiting; my
branch now builds them either way.

## `delete4`, third hand-back (2026-12-04, about 00:50): the table runs; ten cells fail; nine of eleven faults caught

**Can this be merged: No.** Ten cells still fail. Nine of them may be a real misplacement
after Delete (0.078 mm), not found. Two mutations are not caught. Branch `delete4` at
5f619be7; the table runs without `#[ignore]`. The model's 698 tests pass and
`tools/gate/demos.sh demos/v0.34.sh` passes (run before the last history change was taken
back).

**Mutations** (`delete_table_mutations.md`), with the ten failing cells set aside: T2
caught, 4 cells; T9 caught, 1 cell (Stock by IntersectTop, First); T11 caught, 13 cells;
T13 not caught: no Projection cell on FinishBetween builds; T14 caught, 2 cells (EdgeEnd
by UnionTop); T15 caught, 1 cell; U3 caught (Loft); U4 caught, 2 cells; U9 not caught: no
Projection cell on IntersectTop builds; L4 caught, 4 cells; D4 caught, 4 cells. T12 cannot
be reached from a document built of named primitives; the unit test in `delete_plan.rs`
holds it.

**Stock cells:** the two rims are now chosen by place, not by role name. Nine cells still
differ from their oracle by a move of about 0.078 mm at equal volume. Whether Delete or
the oracle is wrong is not found; they are listed by name in `FAILING` and asserted to
still fail.

**Tool by FinishBetween, StoodOn, Only:** history skips a Cut whose tool failed. My
attempt to change that rule broke `a_failed_tool_skips_its_whole_cut...`, so I kept the
rule and listed this cell as failing.

**Counts:** 318 cells; 146 real (297 answers), 10 of them listed as failing; 172 cannot be
built, each with its reason. Last full run (before the last 3 cells were moved onto the
failing list): 351 s wall, about 2,000 s CPU for the model's tests.

## The architect's reading (00:52): a fresh engineer takes the branch

This was the fifth round on Delete's class by the engineer who wrote it, and the table is
now real and catches nine of eleven faults. By decision N-103 the rest goes to a fresh
engineer, briefed from the branch's own files and the review (`rulings/delete5-brief.md`):
first whether the 0.078 mm is Delete or the comparison (a wrong part if it is Delete; my
guess, to be tested, is two different facetings of the same round body); the Tool cell
written from the rule; the two projection cells; all eleven faults again.

## `delete4` finished by a fresh engineer (hand-back at `a78b3c7a`, 2026-12-04, about 02:00; in review L before it merges)

**Can this be merged: Yes.** No cell fails, and nothing is set aside. All ten faults the
table can reach fail it when put back, and the model's tests (705) and `demos.sh
demos/v0.34.sh` pass. Branch `delete4` (worktree `.worktrees/v016`) is at its final merge
of `main`, which brought only notes, and every target builds.

- **Nine cells: the comparison was wrong, not Delete.** The comparison part chose which rim
  to round from where a row stood. Without the maker it rounded the other end of the
  cylinder ("start/wall" against "end/wall"). Volumes matched to 1.1e-8 mm3, and the bounds
  were shifted by (0.007, 0.078, 0.078) mm. Rounding the same rim, they agree to 3.9e-7 mm
  in bounds and 2.8e-9 mm3 in volume; the 1e-3 mm tolerance is unchanged. A new check now
  asks that both parts round the same named edge: the old rule fails 12 cells by name.
- **Tool cell:** its comparison part is now built from history's rule (a Cut whose tool
  failed is skipped whole), so the other box stands uncut at 384,000 mm3. It passes.
- **T13 and U9:** both are caught now. Two route parts changed: on FinishBetween the finish
  rounds the maker's own edge, and on IntersectTop the maker box is turned 45 degrees.
  Projection cells on both routes now build a dimension 3 mm off the projected line.
- **Eleven faults:** T2 caught in 4 cells, T9 in 1, T11 in 17, T13 in 1, T14 in 2, T15 in 1,
  U3 in 2, U4 in 2, U9 in 1, L4 in 4, D4 in 4. T12 cannot be reached by the table; the unit
  test in `delete_plan.rs` holds it. The run was done twice, with the same result.
- **Cells:** 318 in all, 177 real (376 answers), 0 failing, 141 not buildable: 20 the
  document refuses; 37 have no row in that position; 84 the builder does not make.
- **Time:** the table took 420 s wall in the model run; alone it took 389 s wall and 387 s
  CPU, on one thread. The model's tests took 1,428 s wall and 2,099 s CPU.
- **Found in Delete:** nothing.
- **Found outside Delete (not checked in the window):** a 0.1 Chamfer where the Cut meets
  the cylinder's end is built only approximately. It reads 20.86 mm3 below the plain cut,
  where about 0.1 is expected.
- **Shared file touched:** `CHANGELOG.md`.

The architect's note: my guess about the 0.078 mm was wrong (not two facetings: the
comparison part rounded the other rim). The Chamfer that reads 20.86 off was passed to
the engineer on the estimate for bodies built from triangles, as a cell for its table.
The model's tests now take 24 minutes of wall time on the busy machine, seven of them
this table: accepted for the one table that holds this class, to be looked at again with
the hang limit.

**Reviewed again before its merge** (review L, 02:01 to 02:41,
`../review-l-delete4-second-round.md`): clean. By the reviewer's own hand 13 of 14 faults
put back are caught (the eleven listed, a kept body turned by a degree, a row left
waiting; a receipt one row short only on the planned path). The nine cells: the
comparison was wrong, not Delete (one cell worked by hand to its closed form). One blind
spot: a Hole moved inside its part leaves the same volume and bounds. 141 of 318 cells
are not built.

**Merged by the architect on 2026-12-04 at 02:50** (no conflict). On the merged tree:
every target compiled; the Delete tests, 21 passed, 0 failed (the table in 390 s); the
model's library tests, 107 passed; `demos/v0.34.sh` passed. The blind spot, the receipt
on the unasked path, a hand figure where the oracle and Delete share
`compose_placements`, and the cells most wanted went to the same fresh engineer as a
follow-up branch, `delete6`.

## Follow-up branch `delete6`: the blind spot closed, and two faults the table found in Delete (hand-back at `db9cfb1b`, 2026-12-04, about 03:45)

**Can this be merged: Yes**, after its review. Branch `delete6` (in `.worktrees/v016`,
commit db9cfb1b) is cut from delete4's head and has `main` merged in. All targets build,
and these pass: the model's library tests (107), `delete_only_states` (3),
`delete_references` (10) and the table. Two faults the table found in Delete are not
repaired; their 5 cells are listed as failing.

- **Smallest move seen:** each part's centre of mass, held to 1e-7 mm; passing cells
  differ by at most 1.6e-12 mm. A feature of volume v in a part of volume V is caught
  moved by 1e-7 V/v; the new Hole (226 mm3 in 17,865 mm3) by 8e-6 mm. Second moments are
  held to 1e-7 of the largest; passing cells differ by at most 2.7e-8.
- **Faults put back:** a Hole moved 0.05 mm on delete fails 11 cells, and moved 4 mm fails
  the same 11. The receipt one row short on the no-question path fails a new cell (two
  sketches deleted together). `compose_placements` with its two placements swapped fails
  Stock by IntersectTop, First, against the operand's place worked out by hand. The
  earlier 11 are still caught.
- **Cells:** 185 real (was 177), 134 not buildable. First is now taken for CylinderEnd,
  Attachment and Projection, by route in turn to save time. The table takes 446 s.
- **Found in Delete:** deleting a Fillet on a cylinder's end rim leaves a Hole on that end
  face failing ("the piece ... is gone"), with no question asked. Deleting the first
  feature of a part made by an Intersect deletes a sketch on the operand's face, which
  the question names; deleting the Intersect itself keeps that sketch.
- **Not built:** Seed by ToolBranch, EdgeEnd on StockChain and ToolBranch, and
  FilletedCutter Face.

The architect's rulings, sent back on the same branch before its review: a Hole (and
whatever else names a face a finish shaped) is re-pointed to that face on the body the
finish passes on when the finish is deleted, or the bar names it and asks, never left
failing with nothing said; and a row goes only when what it stands on goes, so a sketch
on the operand that stays stays, by the same answer whether the first feature of the
other operand or the Intersect itself is deleted.

## `delete6`, second hand-back: the two faults repaired (`9517a32d`, 2026-12-04, about 04:30; in review K before it merges)

**Can this be merged: Yes**, after its review. Branch `delete6`, commit 9517a32d, has
`main` merged in (it brought only notes). `FAILING` is empty.

- **Fault 1:** a Fillet's round face takes the name of the face it rounds, so the flat end
  was named as a piece of itself and "was gone" once the Fillet went. Repaired where names
  are read (`crates/engine/src/bindings.rs`, `index`): a piece told only by a border of its
  own name is the whole face again. This is engine code, not under `vendor/`, so worth a
  second look.
- **What else was repaired beside the Hole:** every row found by name now finds the whole
  face (sketches, planes, finishes, projections). A Plane on that end face is in the
  table, and the Hole's place and volume are checked against a hand figure.
- **Fault 2:** the sketch is on the operand that stays. Its body went, so it went, with no
  choice of survivor. Now `surviving_operand` decides for the plan, the delete and
  `splice_source`, so both routes agree.
- **The table's failure check changed:** sketches and planes are now built the way the
  window builds them (`nested_recipe`).
- **Put back:** fault 1 fails 4 cells (Stock, Standing, on four routes). Fault 2 fails 2
  (Attachment and Projection by IntersectTop, First). All 17 faults are caught.
- **Counts:** 186 real cells, 0 failing, 133 not built. 464 s.
- **Tests:** model: library 107, Delete tests 23, name tests 175. App tests: 877. All pass,
  and `demos.sh demos/v0.34.sh` passes.

The architect's reading: the ten lines in `bindings.rs` are a fallback that answers only
when a name found no face, the piece it names is told from the rest of its face only by
borders of the face's own name, and exactly one whole face of that name exists. Narrow;
but it changes how a lasting name is read, so the review was given to the reviewer who
read the names this morning, with every saved part to be compared against `main`.

**`delete6` reviewed before its merge** (review K, 04:33 to 04:49): clean. The fallback in
how a name is read answers only when a piece's borders all carry its own name and the
face is whole and alone; pieces bordered by a slot or a groove never reach it; a Hole on
a Fillet's own round face still reads "is gone" when the Fillet goes. Every saved part
(78 files, 588 rows) has the same state and volume on `main` and on the branch. Fault 1
by hand: 6,220.3535 after the Fillet is deleted, equal to its own figure and to the part
built without it; the same bytes after Undo. Put back: the fallback removed fails 4
cells, a Hole moved 0.001 mm fails 15, fault 2 fails 2. Not run: a groove then a fillet,
the divided-face slot cases, Mirror and pattern copies, another part's face of the same
name.

**Merged by the architect on 2026-12-04 at 05:24** (no conflict). On the merged tree:
every target compiled; the model's, the engine's and the app's tests, 2,025 passed, 0
failed; `tools/gate/volumes.sh`, 39 bodies, all as recorded; demos v0.34, v0.14 and v0.15
passed.
