# Review DN: `mirrorfuse1` round 4 (`71c540f5`) on today's `main`, the third read. The reviewer's report (a fresh Opus reviewer, 2026-12-22 13:38 to 14:24; trial `65ad912e` against `main` `b58ed93b`)

Saved by the architect from the reviewer's hand-back, as written. Its probes, tables, documents and logs are in `review-dn-mirrorfuse1-third-read-evidence/`.

---

Not clean

Review DN of mirrorfuse1 round 4: trial `65ad912e` (worktree reviewQ) against main `b58ed93b` (reviewQm). Started Tue Dec 22 13:37:46 PST 2026, finished 14:24 PST.

There is one finding. A Radial Hole that main builds at its hand place is refused on the trial, whether or not any faces join. Everything the round claims held: the second read's ten placements, the nine take-outs, the app's filters and the changelog examples I checked.

## Finding 1: a Radial Hole on a cylinder in a tight Circular Pattern is refused, with no join and no copy touching it

**Recipe**
- One Ø10 × 10 cylinder at (12, 0), extruded on XY.
- Circular Pattern about Z, 360°, 6 copies. Neighbouring cylinders are 12 mm apart centre to centre, so there is a 2 mm gap between them. Nothing touches and no faces join.
- A Radial Hole Ø2, depth 3, From end Lower 5, on copy 2 (the copy at 60°), or on the original.

**Hand place**
- Copy 2: the centre of copy 2 (6, 10.392) plus 3.5 mm along its outward direction (0.5, 0.866), at z 5, gives (7.744, 13.413, 5).
- Original: (15.488, 0, 5).

**What main does:** builds the Hole exactly, at (7.743772, 13.412606, 5.000000) for copy 2 and (15.487543, 0, 5) for the original, dv −9.345839.

**What the trial does**
- The Hole cannot be made at all: `cylinder_hole_pick` answers "Pick the cylinder again."
- Main's saved file, opened on the trial, fails: "Hole 1: the side of Extrude 1, copy 2 of Circular Pattern 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face." For the pick on the original it reads "…the side of Extrude 1 along Circle 1 is gone…".
- In hidden windows, main's file opens on main as `Hole 1`, "Selected Hole 1", volume 4703.043 mm3. On the trial it shows `Hole 1 (failed)` with the sentence above and volume 4712.389 mm3.
- Controls build on both trees, at the same place: radius 16 (6 mm gaps), radius 20, a 3-copy pattern at 120°, and a Linear Pattern across X with a 0.5 mm gap.

**Cause:** `Mesh::sibling_obstructs` (`crates/engine/src/names/frames/extent/siblings.rs`).
- It tests every copy's box around the *uncut* seed against the picked face, using separating axes.
- For a round seed that box is a 10 × 10 square. Two such squares turned 60° to each other, with centres 12 apart, overlap, although the circles are 2 mm apart.
- `CylinderFrame::for_pick` (`radial_hole.rs`, `if mesh.sibling_obstructs(i, name) { return None; }`) runs this test on every marked pick and every pick on the original, joined or not.

With the crossing check taken out (siblings.rs returning false), both R12 holes build at the hand place above. Put back, they fail again.

By the law, case 3 refuses only where another copy takes part of the face, or where the engine cannot tell. Here no copy touches the face, and main builds the row at hand, so this is a lost cell. Any tight bolt circle or ring of pins is exposed: the boxes overlap once the gap is below roughly 40% of the diameter. The changelog's "another copy covers part of the picked face" does not describe it.

## Item 1: the branch's own tests on the trial, and the three merged files

**Runs**
- Engine `--lib names::`: 13:38:16, exit 0, 4 passed, 18 s.
- Engine `--test names --test plane_frames --test copy_names --test repeat_seed`: 13:38:34, exit 0, 22 + 1 + 4 + 1 passed, 40 s.
- Model `--test copy_frames --test copykept --test removealone1`: 13:39:14, exit 0, 23 + 13 + 5 passed, 0 failed, 92 s.

**Merged files:** `git merge-tree --write-tree b58ed93b 71c540f5` conflicts only in `CHANGELOG.md`. Its `app`, `crates` and `vendor` are identical to the trial's (`git diff --stat` is empty).
- `display.rs` adds one field (`joined_faces`).
- `lib.rs` adds the field.
- `exact.rs` adds the joined-face recording and passes the whole mesh to `cylinder_ends::complete`. Main's `chamfer_unmeasured` and the rest of main's hunks are present.
- Each side is whole.

## Item 2: round 4 against the law

**Where "whole over the face" is decided:** in `Mesh::seed_centre` (`extent.rs`), on the exact body, not the mesh.
- The part of the face the pick stands on is the joined face's kernel boundary clipped to the seed's carried cell, and to the outline's footprint for a seed that is not a rectangle.
- The boundary is `face_boundaries[i]`: the kernel's straight trims, plus round trims from `part_edges` that must agree on radius within 1e-8.
- Every boundary edge must be one of these, and the plane must be a kernel plane; otherwise the row fails in main's words.
- The centre is the midpoint of that part's range along each seed axis. The only snapping is within 1e-9 of the seed's bounds.
- A trim smaller than a triangle is still a kernel edge, so it cannot pass. Display triangles are used only for the plane's height.
- Radial: the trimmed range comes from the kernel's limits query on every joined cylinder (`limits_query(joined)`), intersected with the seed's slab along the axis.
- Before a join, main's `grid_centre` takes the bounding box of the mesh vertices. After a join, `seed_centre` uses exact arcs. On a round trim the two can differ by up to a chord's sagitta. I did not probe this.

**Telling "stock or a later feature took part" from "another copy took part":** done only by `sibling_obstructs`, on boxes of the uncut seed (above).
- A cap with another copy flush beside it, and coaxial cylinders, do not count as covered.
- It returns true (refuse) where it cannot tell: no datum frame, no face boundary, a Drills step, or more than 4096 instances.
- It is conservative to the point of Finding 1.

**Not owed, but noted:** an unmarked pick on the original (a pick on the original carries no `fixed_to`) still takes the seed measure, because `joined_instance` does not look at the mark. Effect: the trial places it at hand where main moves it with no word. See items 5 and 9.

## Item 3: the second read's nine placements and the refused drill

Ten placements, made through documents, at made / edit / Undo / Redo / reopen. Tables: `tables/item3-trial.tsv` and `tables/item3-main.tsv`.

- **Trial:** all 10 at the hand place in every state.
  - Stock wall, Centre (−18, −5, 19) and Offset (−17, −5, 19).
  - Cut after the pattern on the boss, (−10, −17, 19) and (−9, −17, 19).
  - Cut after the pattern on the original cylinder, z 6.
  - Stock embedding the cylinder: z 7; fe5 z 9 (approximate at made and Undo on both trees, z 9.449723, exact at 9 once joined); h12 z 9.5.
  - The Mirror's copy, cut after the Mirror and cut 2 mm: z 14 and 14.
- **Main:** at the hand place for the four that were lost; fails in its own words for the other six.

**Windows**, hidden, each ended by the remote client's `quit` with exit 0. The Hole's place was read from Properties (From end / Angle, or X / Y in the seed's frame), and the file each state saved was measured.

| Case | Trial | Main |
|---|---|---|
| cyl_embed_h12 | `Hole 1`, 7939.538 mm3, z 9.5, every state | same |
| stock_wall | `Hole 1`, 159193.717 mm3, X −18 Y −15, files at (−18, ∓5, 19) | `Hole 1 (failed)`, "…copy 2 of Linear Pattern 1 is gone…" |
| mirror_cut2mm | 1382.46 mm3, z 14 | `Hole 1 (failed)`, "…the copy of Mirror 1 along Circle 1 is gone…" |

## Item 4: take-outs

Each piece was taken out alone in reviewQ, red, restored, green (`logs/take-*`, 14:17:19–14:19:30, each 4–17 s). The panic lines match the engineer's.

| Piece | Out | Panic line | Back |
|---|---|---|---|
| Flat clipping | exit 101, 1 failed | `copy_frames.rs:31:5 material at [-20.000000000907875, -4.999999997298375, 19.000000000041688], expected [-18.0, -5.0, 19.0]` | 1 passed |
| Axial clipping | exit 101 | `copy_frames.rs:31:5 … [1.17e-7, 1.14e-8, 5.500000064172869], expected [0.0, 0.0, 9.5]` | green |
| Crossing check | exit 101 | `trimmed.rs:226:9 left: None, right: Some("Hole 1: the end of Extrude 1 is gone. …")` | green |
| Radial limits | exit 101 | `copy_frames.rs:31:5 … 5.0000000374241065], expected [0.0, 0.0, 15.0]` | green |
| Flat centre | exit 101, 2 failed | `copy_frames.rs:31:5 … [-9.999999998910896, -14.99…], expected [0.0, -15.0, 19.0]` and `copy_frames.rs:12:9 row 10 failed: Some("The hole entry is outside its named face.")` | 2 passed |
| Edge refusal | exit 101 | `extents.rs:240:5 left: Some("Hole 1: Extrude 2, copy 3 of Linear Pattern 1 edge (Line 2 / end) is gone. Pick two edges again.")` | green |
| Joined lookup | exit 101 | `joined.rs:79:9 Sketch at [-10.0, -15.0, 20.0]: [Some("Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face.")]` | green |
| Removed label | exit 101 | `joined.rs:306:13 left: Some("Sketch 3: the end of Extrude 2 is gone. Pick a flat face.")` | green |
| SketchHoles descent | exit 101 | `frames.rs:338:5 SketchHoles lost the stock's repeat path` | green |

The SketchHoles arm is already on main; the branch adds only its test.

## Item 5: one step to the side

Tables: `tables/item5-*.tsv` and `tables/s1-*.tsv`. Each cell is judged by continuity.

**At hand on the trial, failed in main's words on main**
- S1c: Circular Pattern of 6 caps, count changed 6 → 8 so the caps join by a sliver. Centre on copy 2 goes (6, 10.392) → (8.485, 8.485).
- S2: Fillet and Chamfer after the repeat, copy 2.
- S4: Shell after the repeat, (−20, ∓5, 19.5).
- S5: a Hole through the top, then Centre. Approximate on both trees, at the same place carried with the copy.
- S6: the join comes and goes (20 → 10 → 20 → 10), reopen at each, three Undo, three Redo: all 12 at hand.

**At hand on the trial, silently elsewhere on main** (main's fault, repaired here)
- S2: Fillet and Chamfer after the repeat with Centre on the original: trial (−20, −14, 19), main (−20, −9, 19).

**Same on both**
- S1r: rectangular bosses, Circular Pattern of 12 → 13, Centre on a side face: at hand on both, (21.206954, 13.388991, 5).
- S9: 10 m from the origin, turned 30°, radial on the original: at hand on both, z 3009.5.
- S8: unmarked (all `fixed_to` removed) Centre on copy 2: fails identically on both.

**Differs from main, at hand on the trial**
- S8: unmarked Centre on the original under the stock wall: trial (−18, −15, 19) at hand; main (−18, −10, 19), silently elsewhere.
- The changelog's barejoin1 example (a Radial Hole on the original, upper end 3, z 7, pattern 20 → 10; also main's saved file opened on the trial): trial 7, main 17.
- The brief expected "the same place as main" here. The trial is right where main is wrong.

**Lost from main:** S1, the Radial Hole in a Circular Pattern (Finding 1).

**Not run:** a second repeat over a trimmed seed, a slanted-plane Mirror, sketch-on-face and Plane readers on a trimmed copy (S7 not made: probe set-up error), Hole by two edges, and a Hole made before the repeat (only the stripped-mark form was run).

## Item 6: where the branch meets what main gained

- **Chamfer the chain builds:** a D-shaft (flat cut at x 3) with a 0.5 mm Chamfer on the flat-to-cylinder edge, then a Mirror with Keep. On both trees: approximate, 1339.007260 and 2678.014520 mm³, no faults, identical.
  - A named Hole on a copy of an approximate body cannot be made through the model on either tree (`face_name` is None).
  - Doubt figures were not read.
- **Hole on copy 2, then a Shell:** identical before the join (14285.952482 mm³, centre (−0.291412, −0.074729, 4.636931)).
  - After the join, the trial keeps the Hole: 14128.911192 mm³.
  - Main fails the Hole ("is gone"): 14124.000000 mm³.
  - That is the same body but for the Hole.

## Item 7: the removed repeat's name

**Run:** app `patterns::` on the trial: 13:48:53, exit 0, 74 passed, 0 failed, 751 s. App test count before the run was 1.

**The rule in `copy_sequences.rs`:** I checked it against the table's generator, not against printed cells (a passing test prints none).
- `Ledger::support()` gives ", copy 3 of <repeat>" while the repeat is present.
- It gives ", a copy of <name> (removed)" once the repeat is removed, but only when `whole` holds.
- `whole` holds exactly when the pick's `fixed_to` is the repeat, and the new assert enforces that.
- An unmarked support, and every edge word, is unchanged.

**My own document** (Hole and Sketch on copy 2, the repeat renamed "Boss Row", then deleted alone):
- Trial: "Hole 1: the end of Extrude 2, a copy of Boss Row (removed) is gone…"; the unmarked Sketch 2 still reads "the end of Extrude 1".
- The file (version 46, `removed_owners` [[6, "Boss Row"]]) opens and saves byte for byte on the trial.
- Today's main also opens it byte for byte and reads "the end of Extrude 2 is gone". The engineer's report says main refuses such files ("file version 46"); that held for main `5caca27e` and no longer does.

## Item 8: the app and the windows

**Runs**
- `mass_properties::` and `export::`: 14:01:24, exit 0, 72 passed, 598 s.
- The 25 guard filters: 14:11:22, exit 0, 136 passed, 289 s.

**Three bosses** (Linear Pattern, Centre Hole on the last boss, spacing typed 15 → 12 → 10), hidden window on each tree:
- Trial: row `Hole 1`, volume 102993.717 mm3 throughout; Properties shows X −20, Y −15 (the seed's frame) in every state; the saved file at 10 measures (0, −15, 19), at hand. The picture (`tables/win-trial/three-sp10.png`) shows the hole on the last third of the joined bar.
- Main: fine at 15 and 12; at 10, `Hole 1 (failed)`, "…copy 3 of Linear Pattern 1 is gone…", 103000 mm3.

## Item 9: the changelog

Checked by probe on the trial and true:
- 20 → 10 mm, Centre on the last boss moves from x 20 to 0.
- Two 10 mm cylinders: z 25 → 15.
- The removed repeat is named.

Two sentences need changes:

1. "A radial Hole 7 mm up a 10 mm cylinder can end up 17 mm up when a second cylinder joins it end to end (barejoin1)." Main does this; the trial keeps the Hole at 7, also for main's saved file. Suggested wording: "A Hole made on a boss or cylinder before a Pattern or Mirror can move without warning when the faces join. A Hole picked on the original after the repeat stays where it was." The example should be replaced, or dropped until it is measured for a Hole made before the repeat (not run).
2. "If another copy covers part of the picked face, Solid can refuse…" Unless Finding 1 is repaired, add: "Solid also refuses a radial Hole on a cylinder in a tight Circular Pattern even where no copy touches it: on six 10 mm cylinders 12 mm from the axis, 2 mm apart, the Hole cannot be placed, and one saved by an earlier version says its face is gone."

Not checked: "a small bore at one corner / a 10 mm tube" and "fixed coordinates" sentences.

## Housekeeping

- **Cargo runs:** one at a time, release, offline, four threads. Several were started in the harness's background mode and waited on until they exited, rather than strictly in the foreground.
- **Not run:** the whole engine, model and kernel crates, volumes and demos (not owed).
- **Worktrees:** the probe `crates/model/examples/dnprobe.rs` was removed from both. `git status --short` is empty in both: reviewQ at 65ad912e, reviewQm at b58ed93b.
- **App processes:** all 19 windows I started (pids 48797–50860) were ended by `quit`; `ps -p` finds none.
- **Nothing of mine is running.**

Probe sources and window scripts (`dnprobe.rs`, `win_dn.py`, `takeouts.py`, `apptests.sh`) are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dn/probes/`; tables, documents and logs are under `tables/` and `logs/` in the same folder.
