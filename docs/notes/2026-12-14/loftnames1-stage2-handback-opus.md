# loftnames1, stage 2: hand-back of the engineer (Opus 5.5), 2026-12-14 04:50

Saved by the architect from the engineer's hand-back message, unchanged. The engineer's
detail file follows it.

## The message

loftnames1 stage 2 is done on branch `loftnames1` in `.worktrees/reviewB`, head 85a2f30f. The facade change has a commit of its own for you to read. Two things to look at first: the engine whole run had 2 failures, now rewritten and re-run; and there are six commits after the merge, not the three asked.

**Merge (3888dab3).**
- Every recorded line of either side is unchanged except main's count line.
- The built table equals the record (cmp).

**Point 1: measurement, with the probe rule.**
- 100×4→2×2: both short sides take long curves (left gets 3, right gets 1). 2 of 4 wrong.
- 2×2→100×4: 3 of 4 wrong.

**Rule as built (8c2dc57f, `names.rs` only).**
- A face that is not a cap gets `Side(i)` only when exactly one first-section curve i has some edge of the face with every sample within `ON_CURVE = 1e-3` mm (`lies_along`, using `query::edges`, `edge_faces`, `curve_closest_point`). Otherwise it gets no role.
- The Revolve's check now uses the same constant.
- Both long-rectangle Lofts now have each side on its own curve. A test checks 17 named sides against the curve under each face.

**Engine (bf1c5c54).**
- A Loft's `Side(i)` becomes "side" along `tag.curves[i]`.
- "section cap" is added to the caps in `Makers::stops`.
- "Curve 2" came from the model's `face_words`, which skipped Lofts. It now reads the first section's sketch, so it says "Line 2".
- refgone did not move: the 96 cell lines equal its record, which is unchanged from main, and the count lines are byte-identical to stage 1's.
- The promises table did not move: 10,830 output lines are identical with and without the repairs, after rejoining one line the test output split.

**Point 3.** Each against a hand figure:
- Sketch on Face on a sloping side, extruded: 48.
- Hole from two edges: lands at (−3, −2).
- Linear Pattern along an edge.
- Fillet and Chamfer of 1 stored with names: 4.292 and 10.
- Measure: area 309.233, now with the words "the side of Loft 1 along Line 1".
- A Fillet on a split piece follows the whole edge when the cut moves off and says so: 1969.142 → 1937.854.
- Still refused: bodies of triangles have no names.

**Table counts.**
- refsay before: said 43, silent with a number moved 16. After: said 55, silent with a number moved 4 (the triangles cells, now held by a check).
- 91 lines: `loft-start` stays silent as saved, and says the move once its edge is picked again.
- `faces.txt` goes from 20 to 22 lines.

**Rule-outs** (each repair taken out alone):
- Facade: 3 loftnames tests, 8 refsay faults, 2 engine tests fail.
- Side arm: 3 loftnames tests, 12 refsay faults, 2 engine tests fail.
- Label: 13 refsay lines differ.
- section cap: nothing failed at first. A new cell now fails ("has changed its ends").
- Probe rule put back: the curve test fails.

**Runs** (real/user/sys s):
- Model whole: 880 passed, 0 failed (4250.96/5751.61/62.33).
- Engine whole: 457 passed, 2 failed (408.28/753.81/31.94). The two had pinned "Loft sides have no names". I rewrote them in bcef5fb7 and re-ran those two files: 26 passed.
- Facade crate: 36 passed (2105.45/4277.82/5.22).
- `volumes.sh`: 39 compared, all as recorded. main's `volumes.txt` is identical (181.83/293.46/1.52).
- App filtered (promises, health tables, Measure, parts): 85 passed (5663.81/10860.14/90.77).

**Not run:** the app's whole crate (no app file changed), the demos, and the engine whole crate again after bcef5fb7.

**Changelog:** written under v0.34.5 with the still-open items.
- main lacks chamferend1's `tess.rs` repair, so the conical Chamfer cell stays in `DIFFERS` (21.519 against 22.625).
- The cone's volume is listed as 78262.9622 against 78262.9611 by hand, from this table's output. The brief's 0.0006 figure is not in the output.

**Commits after the merge (six, not three):**
- 8c2dc57f facade
- bf1c5c54 engine
- d9767bb1 tests, record and changelog
- bcef5fb7 engine tests
- edeb65ba the section cap test
- 85a2f30f changelog

The tree is clean and nothing of mine is running. The full detail is in `/private/tmp/claude-501/s/283008210176/scratchpad/loftnames/loftnames1-stage2-detail.txt`.

## The detail file

```
loftnames1, stage 2: detail (2026-12-14). Worktree .worktrees/reviewB, branch loftnames1, head 85a2f30f.

0. MERGE
3888dab3 merges main (735e5d9c). Conflicts in refsay.rs and refsay/cells.txt. main's eleventh-read block was kept,
calling made(..).unwrap(), since made() returns a Result on this branch.
The record was made again (refsay and loftnames, 61.19 real / 92.54 user / 2.20 sys s).
- Every line of main's cells.txt is in the merged record except its count line ("49 cells").
- Every line of 6ccd2894's cells.txt is in it unchanged.
- No line is in neither side.
- The built table equals the record (cmp).

1. MEASUREMENT (private copy, the stage-1 probe rule = nearest curve of the first section to the face's inside point
moved down the axis; taper_probe; 166.19/565.53/12.14 s)

100x4 -> 2x2 (curves: 1 front y-2, 2 right x50, 3 back y2, 4 left x-50):
  face0 normal(-0.378,0,0.926) = left  -> probe Side 3 (WRONG, is 4)
  face1 normal(0,-0.999,0.05)  = front -> Side 1 (right)
  face2 normal(0.378,0,0.926)  = right -> Side 1 (WRONG, is 2)
  face3 normal(0,0.999,0.05)   = back  -> Side 3 (right)
  So 2 of 4 were wrong.

2x2 -> 100x4:
  left  -> 3 (WRONG)
  front -> 1
  right -> 1 (WRONG)
  back  -> 2 (WRONG)
  So 3 of 4 were wrong.

Under the rule as built every side has its own curve, each curve once, both ways:
- loftnames/faces.txt lines "Loft of a long rectangle 100 x 4 ..." and its reverse;
- the test a_lofts_side_is_named_only_by_the_curve_it_rises_from checks 17 named sides of 5 exact Lofts against the
  curve under the face's normal.

RULE AS BUILT (facade, 8c2dc57f, names.rs only)
- For a BrepOp::Loft, before the face loop:
  - the first section's curves are taken in the lofted frame (origin w*first.at);
  - every body edge is taken with its samples (query::edges) and its faces (edge_faces).
- A face that is not a cap gets Role::Side(i) only if exactly one curve i has some edge of the face all of whose samples
  lie within ON_CURVE = 1e-3 mm of it (lies_along, via curve_closest_point). Otherwise it gets no role.
- The Revolve's `d < 1e-3` now reads `d < ON_CURVE`.
- Nothing under vendor/csg_brep is touched, and neither is tess.rs.

2. ENGINE (bf1c5c54)
- exact/names.rs: a `Role::Side(i) if self.lofts.contains(&tag.item)` arm gives "side" with curve tag.curves[i] and its
  label (the tag's curves are the first section's loop).
- edge_match.rs Makers::stops: "section cap" was added to the caps.
- model document.rs face_words: a Loft's curve label now comes from its first section's sketch. This is where "Curve 2"
  came from: the match covered Extrude, Revolve, Rib and Sweep only, so a Loft fell to the stand-in.

Proof that refgone did not move:
- the whole model run with REFGONE_TABLE wrote 96 cell lines identical to refgone/cells.txt;
- refgone/cells.txt is unchanged from main;
- the counts tail (found 804, middle 6, gone 21, waiting 76) is byte-identical to stage 1's no-probe run.

Proof that the promises table did not move:
- edge_edit::tests::promises was run on the head, and in a private copy with the facade and the engine's three changes
  taken out;
- each run gave 10,830 printed cell and count lines, sorted;
- they are identical after one line that libtest split was rejoined on the head's side;
- the pinned counts held in both.

3. WHAT NAMES MAKE POSSIBLE (test a_lofts_named_sides_carry_..., hand figures)

Loft 20x20 -> 10x10, height 20:
- volume 4666.667 (hand 20/3*700);
- the front side's area 309.233 (hand 15*sqrt(425));
- its words: "the side of Loft 1 along Line 1", both selected (the mesh's description, which Measure shows) and in the
  document's words.

Further results, each against its hand figure:
- Sketch on Face on the sloping side, a 4x4 square extruded 3: 48.000 (hand 48).
- A Hole from two edges of the top, 3 and 2: at z(-3.000,-2.000) (hand).
- A Linear Pattern along the top's front edge, 2 apart, x3: x 0,-2,-4 at y -2 (hand: 0,2,4 or 0,-2,-4).
- A Fillet of 1 and a Chamfer of 1 on the side/side edge of the equal-squares Loft, stored with names: 4.292 and 10.000
  (hand 20(1-pi/4), 10).
- section cap (test a_fillet_on_a_lofts_edge_between_a_side_and_its_section_cap_...): a Fillet of 1 on the left piece
  of a 10x10 Loft's top front edge, split by a slot:
  - as picked: 1969.142 (hand 2000-30-4(1-pi/4));
  - with the slot moved off the edge: 1937.854 (hand 2000-60-10(1-pi/4)), the whole edge, and one end said elsewhere.

Refused / not newly possible:
- bodies of triangles have no names;
- Measure's area was already shown without a name, so only its words are new.

4. TABLE TURNS
refsay count line:
- before: said 43, silent+moved 16, silent+same 15, not made 10;
- after: said 55, silent+moved 4, silent+same 15, not made 10.

Changes to the record:
- The 12 Loft cells now say "no longer ends at the side of Loft 1 along Line 2 / Circle 1 ...".
- The 4 cells on triangles bodies stay silent. A new check makes any silent moved cell outside those two changes a fault.
- 91 lines: added "review AL's loft-start, its edge picked again" -> said ("... along Line 4"). The loft-start as saved
  stays silent.
- loftnames/faces.txt went from 20 to 22 lines:
  - 3 Lofts now fully named;
  - 2 new lines for the long rectangle Lofts.

5. RULE-OUTS (private copy, each taken out alone and put back; model refsay+loftnames and engine loft_names+names)

r1, facade reverted:
- loftnames: 3 failed (4 table lines);
- refsay: 8 faults;
- engine: loft_names 1 and names 1 failed;
- the equal-squares Loft stays named, since it is lowered to an Extrude.

r2, engine Side arm removed:
- loftnames: 3 failed;
- refsay: 12 faults;
- engine: 2 failed.

r3, document label reverted: refsay has 13 lines that differ ("along Curve 2"). loftnames passes, because the pick's saved
label carries "Line 1".

r4, "section cap" removed:
- before the section-cap test was added, nothing failed;
- after it, that test fails with "Fillet 1: Loft 1 edge (section cap / Line 1) has changed its ends. The saved pick needs a
  replacement."

r5, the probe's nearest rule in place of the proved one:
- a_lofts_side fails ("100 x 4 to 2 x 2: face 0 ... is named by curve 3");
- 2 table lines differ;
- refsay loft-start picked again differs;
- engine names fails.

6. RUNS (CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4; real/user/sys s)
- model whole (at d9767bb1's content): 880 passed, 0 failed, 4 ignored; 4250.96/5751.61/62.33.
  - After edeb65ba, loftnames was re-run alone: 4 passed.
- engine whole: 457 passed, 2 failed; 408.28/753.81/31.94.
  - The 2 failures were tests that pinned "Loft sides have no names"; they were rewritten in bcef5fb7.
  - The two binaries were re-run: 4 + 22 passed; 5.85/8.36/0.58.
- makepad-csg-brep-model whole: 36 passed, 0 failed, 10 ignored; 2105.45/4277.82/5.22.
- tools/gate/volumes.sh: "39 bodies compared, 0 not compared, all as recorded". main's volumes.txt is identical (cmp,
  39 lines). 181.83/293.46/1.52.
- app, filtered: promises, refresh::tests::health_table, measurement::tests, parts::tests: 85 passed, 0 failed;
  5663.81/10860.14/90.77.
- app promises in the copy without the repairs: 10 passed; 121.96/400.67/8.91.
- Not run: the app's whole crate (no file under app/ changed), the demos, engine whole again after bcef5fb7 (only its two
  test files changed; those binaries were re-run).

Chamfer at the conical Loft: it stays in DIFFERS (21.519 against 22.625). main does not hold chamferend1's tess.rs repair.
The cone's part after reads 78262.9622 against 78262.9611 (listed).

Commits after the merge, six rather than three:
- 8c2dc57f facade
- bf1c5c54 engine
- d9767bb1 tests+record+changelog
- bcef5fb7 engine tests
- edeb65ba section-cap test
- 85a2f30f changelog

The tree is clean and nothing of mine is running.
```
