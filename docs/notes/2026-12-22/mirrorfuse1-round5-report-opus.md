# `mirrorfuse1` round 5: the engineer's report (a fresh Opus engineer, 2026-12-22 15:06 to 17:49; head `d418600c`, four commits on `65ad912e`)

Saved by the architect from the engineer's hand-back, as written. Its probes, the summaries of its tables and its logs are in `mirrorfuse1-round5-evidence/`; the full tables are in its folder.

---

## mirrorfuse1 round 5: report (Opus engineer, worktree `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ`, branch `mirrorfuse1`, head `d418600c`)

**Summary.** I could not finish one part of the final runs. The app's `patterns::`, `mass_properties::` and `export::` tests and the 25 guard filters were **not run**: before starting, the app-test count read 2 (another worker's runs) at 17:48:19 and again at 17:48:48, and I was told to hand back while waiting for a place. I changed nothing under `app/` or `crates/viewport/`. Those runs are still owed on `d418600c`.

**What was wrong.** Review DN's finding 1 came from `Mesh::sibling_obstructs`. It compared oriented boxes around the uncut seeds. Around a round seed the box is a square, and turned squares overlap where the circles keep 2 mm apart. So six Ø10 cylinders on R12 refused a radial Hole that main places ("Pick the cylinder again."), and main's saved file opened as `Hole 1 (failed)`.

**The repair, following the ruling:**
1. Whole first: `seed_face_whole` (new file `extent/whole.rs`). If the face's kernel boundary is the seed face's own (a side with exactly its two end circles, a cap, or a flat side on an outline side), the crossing check is not asked.
2. Less than whole: decided on the seeds' own shapes (`relation()` in `siblings.rs`, `Outline::carried` and `apart` in the new `sketch/apart.rs`).
   - Parallel copies whose carried outlines are apart are skipped. Boundaries closer than a 1e-9 allowance count as touching.
   - Parallel equal cylinders that cross only take wedges from the side. The pick fails only if the union of those arcs closes the ring.
   - Otherwise a crossing copy fails the pick in main's words, unless what places the pick is still the seed's own (`measure_kept`): for a flat face, the part's middle equals the seed face's middle, with the height left out when every crossing copy is at least as tall; for a side, its own ends equal the seed's ends.
   - Non-parallel copies or outlines that cannot be carried fail in main's words.
   - I added `Extent::flat_side` so a flat side of any straight-sided outline can be measured, and `CylinderFrame::own_ends`.

**The two counts** (15,908 cells):

| | Silently elsewhere, picks made on separate faces | Silently elsewhere, picks made on a face already joined | Lost from main |
|---|---|---|---|
| Before (`65ad912e`) | 16 | 1,292 | 408 |
| After (`d418600c`) | 0 | 1,152 | 0 |

The 1,152 joined cells are "made on an already joined face" (gaps −1 and 0). Main has every one of them in the same class (1,556 there). The pick names the common face, so there is no copy to carry it with; N-615 ruled that such a pick means the joined face. No cell went silently elsewhere where main was right.

## 1. The table
- Generator: `/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/probes/r5table.rs`. Classifier: `probes/compare.py`.
- Size: 280 configurations, 3,220 jobs. Four seeds; Circular 3, 6, 8 and 12, Linear X, Linear 30° and Mirror; gaps −1, 0, 0.5, 2 and 6; free and in a 4 mm plate; seven readers (Radial, Centre, Offset, Edges, Sketch, Plane, centred side); the original and the last copy; six states.
- Tables are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/tables/`:
  - `main.tsv`, `before.tsv` and `before-cross.tsv`, with `before-cells.tsv` and `before-counts.txt`;
  - `final.tsv`, `final-cells.tsv`, `final-counts.txt`, `final-blocks.txt`;
  - `summary.txt`: counts by column, by block and by reader.
- Runs:
  - main `b58ed93b`: 15:20–15:26, 5 chunks, each exit 0;
  - before: 15:26–15:32, exit 0;
  - final on `d418600c`: 16:46:46–16:53:23, exit 0, byte for byte the same as the run before the last commit.
  - Cross pass (main's documents opened on my tree wherever mine refused at make): 58 jobs before the repair, 0 after.

| Separate at made | AT | Main's words | Otherwise | Elsewhere | Lost |
|---|---|---|---|---|---|
| main | 10,384 | 1,116 | 0 | 92 | – |
| before | 10,300 | 1,240 | 36 | 16 | 276 |
| after | 10,576 | 1,016 | 0 | 0 | 0 |

| Joined at made | AT | Main's words | Otherwise | Elsewhere | Lost |
|---|---|---|---|---|---|
| main | 1,736 | 976 | 48 | 1,556 | – |
| before | 1,604 | 1,350 | 70 | 1,292 | 132 |
| after | 1,736 | 1,380 | 48 | 1,152 | 0 |

- **Lost before (408):** every Circle Radial in the circular patterns, plus Linear and Mirror Radials, from the box test (free) or a face that was not whole (plate); centred sides of Rect and L in circ3 at g−1; Tri sides at g0.5, 2 and 6. All are recovered.
- **Explained "failed otherwise" after: 48.** These are Rect and Tri Mirror at g−1, edit and Undo states: the edit to gap −2 is refused by the document on both trees.
- **Combinations that cannot be made:** 644 make errors, the same on main ("not exact" builds and similar at gap 0).

## 2. Commits (`git log --oneline 65ad912e..HEAD`)
```
d418600c Tests: copies apart or crossing keep a pick at the seed's own place
9d114511 Ranges apart along the sweep are left to the boxes, which tell them exactly
b05f9988 A copy's face is judged whole first, then on the seeds' own shapes
3d3b3a58 Outlines carried rigidly, and whether two of them keep apart
```

## 3. What the reviewer did not run (`probes/r5side.rs`, `probes/r5before.rs`)
Outputs are `tables/side-{branch,main}.txt` and `tables/before-repeat-*.txt`.
- **(a) A second repeat over a trimmed seed** (six cylinders in a plate, then a Linear Pattern of the six): AT on both trees in made, reopen, edit 40→50, Undo and Redo, e.g. (55.487543, 0, 7) → (65.487543, 0, 7).
  - My first try used a plate too narrow for the edit. The copy then stood off the plate, and both trees cut at z = 3 from the stock bottom; that is case 2. It is kept in `side-*-plate120.txt`.
- **(b) A Mirror across a slanted Plane** 3 mm out from the triangle's side: the top-centre Hole at (9.366563, 4.683282, 9) and the bottom-side Hole at (12.566563, 2.283282, 5). AT on both trees in every state.
  - Not run: a plane tilted off the vertical, where sweeps are not parallel.
- **(c) A sketch and a Plane on a copy trimmed by a Cut strip:** (1, −16, 21) and (1, −16, 24), then (6, −16, …) after the spacing edit. AT on both trees.
- **(d) A Hole made before the repeat** (Pattern inserted around the seed with `wrap_body`):

| Case | main | my head |
|---|---|---|
| Radial 3 from the upper end, joined end to end | z = 17 | z = 7 |
| Boss centre | −15 | −20 |
| Boss offset | −14 | −19 |

  - My head keeps every case at hand in all states; round 4's head `65ad912e` does the same.
  - Main's own documents for these cases, opened on my head, show the Hole at 7 and −20. So an old file whose Hole main drew at 17 opens at 7, which is where the user put it.

## 4. The round trim (`probes/r5round.rs`; `tables/round-branch.txt`, `round-main.txt`)
- The boss top is a slot with one or two round ends; Hole by Centre; Pattern made at 30, then edited to 12 or 14 so the tops join.
- One round end on my head: (2.500000000, 0.000000000) before the join and (2.499999998, 0.000000003) after; copy 2 at 14.500000000.
- Two round ends: (−0.000000000) before and (−0.000000002) after.
- The bounding-box centre and the exact-arc centre agree within 6e-9, which is measurement noise. No repair was needed.
- Main after the join: the original goes to 8.5 (the merged face's centre, silently elsewhere) and copy 2 fails.

## 5. Tests and take-outs
- New file: `crates/model/tests/copy_frames/apart.rs`, five tests through documents, with hand figures. The drill integral gives 9.345840 mm³ removed, with its centre 3.487543 mm out from the axis; 1500π less that is 4703.043140 mm³.
  - `six_cylinders_two_millimetres_apart_take_a_radial_hole`: free (copy 2 and the original) and in a plate; checks reopen, Undo and Redo.
  - `overlapping_cylinders_keep_a_radial_hole_on_their_own_ends`
  - `a_triangle_between_its_copies_keeps_a_centred_side_hole`
  - `crossing_copies_centre_a_side_only_while_its_middle_is_the_seeds`
  - `a_flush_copy_takes_part_of_the_side_and_the_pick_fails_in_mains_words`
- Engine unit tests added: `sketch::apart` and `siblings::arcs_cover_the_circle_only_without_a_gap`.
- Take-outs were made in my worktree while nothing ran, and the tree was restored with `git checkout` before the next run. Each was red with one panic, then green:
  - **The whole repair** (engine as at `65ad912e`), 16:35: four red. The six cylinders gave `BuildError { message: "Pick the cylinder again." ...}` at `apart.rs:45:74`; the triangle gave `row 4 failed: Some("Hole 1: the side of Extrude 1, copy 6 of Circular Pattern 1 along Line 1 is gone. ...")`.
  - **Arc union** (16:25): overlapping cylinders red, "Pick the cylinder again."
  - **Carried outlines apart** (16:32): six cylinders in the plate red, "Pick the cylinder again."
  - **Full-height rule** (16:26): crossing test red, `row 7 failed: Some("Hole 1: the side of Extrude 2 along Line 4 is gone. ...")`.
  - **`measure_kept`** (16:27) and **`flat_side`** (16:28): crossing test red, `row 4 failed: ... along Line 4 is gone`.
  - **Clearance allowance** (16:29): flush test red at `apart.rs:200:5`.
  - **Whole-first alone stays green** (16:24, and again at 16:34 after the last change). For a whole face the carried outlines are apart and `measure_kept` holds, so the other two steps cover it. With whole-first, outlines-apart and `measure_kept` all taken out together (16:33), three tests go red. I kept whole-first because the ruling puts it first. Round 4's box test, taken out alone (16:33), also stays green.
- Round 4's tests stay green and unweakened: `copy_frames` 28, `copykept` 13 and `removealone1` 5 (in the final run).

## 6. Windows
All were hidden, used private data and lock folders under `win/`, and were ended by the remote client's `quit` with exit 0. Script: `probes/win_r5.py`.
- **Six cylinders, Hole made by clicking** on my build (Top view, Hole, click the original, Diameter 2, Depth 3, From end 5):
  - row `Hole 1`, volume **4703.043 mm³**, angle 35.970504 (where I clicked);
  - saved, then reopened: `Hole 1`, 4703.043.
  - Pids 16040 and 16232. A first try in the Front view hit the top cap and made a flat Hole; it was not saved (pid of that window not recorded).
- **Main's saved files opened on my build:** copy-2 pick (pid 15313) and original pick (pid 15524) are each `Hole 1`, "Selected Hole 1", **4703.043 mm³**.

## 7. Changelog (I changed nothing in it)
- **"A radial Hole 7 mm up … can end up 17 mm up when a second cylinder joins it end to end":** not true on my head for a Hole made before the repeat. It stays at 7 and the boss Hole stays on its own boss, as on round 4's head. Main does move it to 17. A file saved by main with the Hole at 17 opens at 7.
- **"If another copy covers part of the picked face, Solid can refuse a centred or radial Hole":** still true, but narrower.
  - It still refuses when the copy changes what places the pick: the tilted-cube example, uneven crossings, and the flush copy. The flush copy is now refused in main's words where main drilled 0.11 mm off.
  - It no longer refuses copies that stand apart, parallel cylinders that cross without closing the ring, or copies that cut a flat side evenly across its full height.

## Final runs on `d418600c`
| Run | Start | Exit | Result | Seconds |
|---|---|---|---|---|
| Engine, whole crate | 16:56:13 | 0 | 57 result lines, all ok | 1,704 |
| Model: `copy_frames`, `copykept`, `removealone1`, `hole_copies`, `copywords`, `repeatin1`, `repeattoggle1` | 17:24:59 | 0 | 28 / 13 / 5 / 29 / 4 / 6 / 5 passed | 1,217 |
| `every_tracked_part_round_trips` | 17:45:30 | 0 | 1 passed | 19 |
| `tools/gate/volumes.sh` | 17:45:49 | 0 | 39 bodies, all as recorded | 150 |
| App `patterns::`, `mass_properties::`, `export::`, 25 guard filters | – | – | **not run** (app-test count 2) | – |

The engine log is `logs-final-engine.log` in the report folder; the other logs are `logs-final-*.log` beside it.

## Still open
- A later Cut that removes the rest of a ring that copies already crossed was not measured.
- A Mirror across a plane tilted off the vertical was not measured.

## State
- `git status --short`: reviewQ is clean except nothing (the probes are removed from `crates/model/examples`); reviewQm is clean, detached at `b58ed93b`, probes removed. Nothing was committed there.
- Probes, tables and window files are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/`.
- **Nothing of mine is running:** the waiting watch was stopped and no app window or probe process of mine remains (checked at 17:48:48).
