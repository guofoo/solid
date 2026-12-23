# `mirrorfuse1`, round 6 (`93ae37ab`): the engineer's report (the Opus engineer of rounds 4 and 5, resumed 2026-12-22 20:39, handed back 22:32)

Saved by the architect from the engineer's hand-back, as written (the hand-back is the only copy). Its tables, take-out logs and probes are in `mirrorfuse1-round6-evidence/`. The message it answers is `mirrorfuse1-round6-message.md`; the review whose findings it repairs is `review-dr-mirrorfuse1-r5-report.md`.

---

## mirrorfuse1 round 6: report (Opus engineer, worktree /Users/edwardtan/git/solid-new/.worktrees/new/reviewQ, branch mirrorfuse1, head 93ae37ab)

**All three findings are fixed, and every run on the head passed.** The item 2 table is green and no row is lost from main.

- **Finding 1** (`3C_cancel_joined_c2`): now fails in main's words, "Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement." It does so made, reopened and after undo/redo. The single-number check (`measure_kept`) is gone.
- **Finding 2** (`3D_mir_copy_uf`): now fails in main's words, "Hole 1: the side of Extrude 1, the copy of Mirror 1 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face." The copies-only arc union is gone.
- **Finding 3**: the four cells `3A_cyl_circ6_plate_1e-8`, `1e-10`, `3A_cyl_h100_plate_5e-8` and `3A_cyl_h1000_plate_5e-7` build as on main. The allowance is now measured in the outlines' plane only: 64·ε·(1 + the largest coordinate of the two outlines), with no sweep height and no lift.

Rule (7) is in. The hand place (+1 / z=15) is not produced for findings 1 and 2; they fail instead. The same code does give the hand place in other cells: in the class table, a cap that a copy crosses after a Cut on the other side builds at the true hand place, x=±1.

### The repair
In `crates/engine/src/names/frames/extent/siblings.rs`:
- **Per-end accounting.** For each axis of the reader's measure, wherever a crossing copy reaches past one end of the face, that end must be one of:
  - the seed's own end;
  - only copies' trims (the copies' part is given back to the seed's end);
  - only trims of features made before the repeat;
  - one later feature alone, whose convex tool prism holds all of the face's region beyond the end.

  Then the measure on the face as built must equal the measure with the copies' part given back. Anything else fails in main's words.
- **Joined copy with no crossing.** Where the outlines are apart but the kernel still joined a copy's face strictly inside the seed's face, the pick fails in main's words.

To support this, the face boundary now keeps each trim's neighbouring face and points (`lib.rs`, `exact.rs`). The frames also record each Boolean tool's prism in a new `tools` map (`frames.rs`, `extent.rs`).

### Item 1: each round 5 rule now
Full table in `r6/item1-rules.tsv`.
- **Whole first:** kept unchanged. It shows nothing was taken; it gives up when any trim lies off the seed's boundary.
- **Outlines apart:** kept, with the law (8) allowance. It gives up when the outlines are within the allowance, or when the sweeps are not parallel (the copy then counts as crossing with the whole seed's reach).
- **Arc union** and **full-height rule:** removed. Each crossing copy now has a reach along every axis of the measure.
- **`measure_kept`:** removed, replaced by the per-end accounting above.
- **`flat_side`:** kept in `seed_centre`. The same one-side test picks the side's axis for the accounting; where there is no single side and a copy crosses, the pick fails.

### Item 2: the class table
In `crates/model/tests/copy_frames/class.rs`, generated from these lists:
- seeds {circle, square} × repeats {Linear, Mirror} × copy side {+, −};
- readers: the cap, with a Cut on each side; and the round side, with a Cut at the lower end of the whole section or of part of it;
- states: made, edited, reopened, undone, redone.

Every cell is at hand or fails in main's words. Of the 24 edited cells:
- 18 are at hand;
- 2 are "is gone";
- 4 are "has split. Press Replace Reference…": the radial cells with the copy coming from −x, where the kernel splits the side into pieces of one name. I did not run these cells on main.

The cells are listed in `r6/class-table-edited-cells.txt`. Named rows:
- class.rs: finding 1, finding 2, the two 3E cells, and the notched octagon (orig at (3.743585, 8.693332, −2.767949), copy at (20.256415, 8.693332, −2.767949), ΔV −3.534292);
- apart.rs: finding 3's four cells, plus one row for law (8) alone (cylinders 1e-8 apart above a later circular Cut).

### Item 3: nothing lost
The reviewer's probes were copied to `dr/` and run on the head. Main's tables are the reviewer's, read only.
- **Item 2** (`dr/item2-final-summary.txt`):
  - Separate at made: AT 7,128 (main 5,688), 0 lost, 0 elsewhere.
  - Joined at made: 0 lost. AT 1,188 (main 1,158). 412 elsewhere (main 500); all 412 are at exactly main's place.
- **Items 3, 4 and 6** (`dr/items3-4-6-final-vs-r5.txt`):
  - Item 6 and the octagon rows are identical to round 5.
  - In item 3, beyond the three findings, every changed row falls into one of these:
    - rows where main is elsewhere now fail in main's words (the four groups under item 5);
    - rows where round 5 refused and main builds at hand now build as on main: `3E_tilt_mir_radial_box_overlap_apart_trimmed` and the two cells of item 4;
    - two centre rows where round 5 built now fail at make with "hole None", exactly as main does.

### Item 4: the two cells (`r6/item4-cells.tsv`)
- **`3E_mir30_cross_trim_radial`:** the Cut takes the whole section, so the lower end is at its own z=2 and the hole sits at its own z=6. The hand place is (−0.020301, 0, 6.939924). Main is at hand at (−0.020299, 0, 6.939925), so round 5's refusal was a loss. The head now builds as main.
- **`3E_circX_radial_tight_y10.5_trim`:** the hand place is (3.487543, 10.5, 6). Main is at hand, so this was also a loss. The head now builds as main.

### Item 5: faults main has too (`r6/item5-shared-faults.tsv`)
My repair changes all four groups from drilling elsewhere to failing in main's words:
1. `3D_cut2.5_fe5`, `3D_cut3.0_fe4.5`, `3D_joinedZ_cut2.5_fe5` now fail with "the side … is gone". Same cause as finding 2, on the original.
2. `3C_cancel_orig` now fails with "the end of Extrude 1 is gone". Same cause as finding 1, on the original.
3. The `3A_rect30` flush cells at gaps 1e-6 to 1e-8 now fail with "the side … along Line 2 is gone".
4. `3E_circX_edit_centre` (original) now fails with "the end of Extrude 1 is gone".

### Item 6: take-outs
Each was made alone with nothing running, then restored with `git checkout`. Logs are `r6/takeout-*.log`; the summary is `r6/takeouts.txt`.
- **allowance** (old formula restored): the finding 3 four-cell row stayed green, because the accounting holds them anyway. The new law (8) row went red: `apart.rs:45:74`, "Pick the cylinder again."
- **unaccounted → pass:** finding 2 test red at `class.rs:288`; left = At(−3.487543, 0, 12.5).
- **given_back:** finding 1 test red at `class.rs:253`; left = At(2.182821, 10.0, 8.731283).
- **moved check:** the same red line as given_back.
- **later_alone:** red at `class.rs:320:74`, "Pick the cylinder again."
- **tool check:** finding 2 red at `class.rs:288`, At z=12.5.
- **joined_inside:** red at `apart.rs:209` (the hole built, so the reason was empty).
- **whole first:** octagon row red, "row 4 failed: Hole 1: the side of Extrude 1 along Line 8 is gone."
- **Restored:** copy_frames 34 passed (21:15:31, 55.9 s). The law (8) row was added after this and passed alone; it is in the final 35.

### Item 7: changelog sentences (`r6/changelog-sentences.md`)
- **A Hole made before the repeat** is read on the original as main reads it. Copies count only where they cross its face, and it stays only where every end of its measure is accounted for; otherwise it fails in main's words.
- **A file saved by an older version without a copy reference** opens and builds as on main. It is at the same place where its face is whole or crossed by nothing, and fails in main's words where a crossing copy leaves an end unaccounted for.
- **A copy that covers part of the picked face** leaves the Hole at the place measured without what the copies took, where each end is accounted for; otherwise it fails with "… is gone. …". It is never moved by what a copy took.

### Runs on 93ae37ab
All release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time.

| Run | Start | Exit | Result | Seconds |
|---|---|---:|---|---:|
| Model tests: copy_frames 35, copykept 13, copywords 4, hole_copies 29, removealone1 5, repeatin1 6, repeattoggle1 5 | 21:22:18 | 0 | 97 passed, 0 failed | 1072 |
| `every_tracked_part_round_trips` | 21:40:10 | 0 | 1 passed | 20 |
| Class table with output | 21:40:30 | 0 | 1 passed | 46 |
| Engine whole crate | 21:41:16 | 0 | 57 binaries, 552 passed, 0 failed, 0 ignored | 1730 |
| `tools/gate/volumes.sh` | 22:10:06 | 0 | 39 bodies, all as recorded | 70 |
| App: `patterns::`, `mass_properties::`, `export::` + 25 guards (count 0 before start) | 22:11:16 | 0 | 282 passed, 0 failed | 1231 |
| `dr_item2` (head) | 21:18:58 | 0 | see item 3 | 179 |
| `dr_item3_4` / `3_4b` / `3_4c` / `4_oct` / `6` | 21:18:06 to 21:18:52 | 0 | 112 / 35 / 24 / 6 / 18 rows | 28 / 11 / 6 / 1 / 1 |

- The engine count is one fewer than in the branch's own round: the covers_circle unit test went with that code. The reviewer's 556 was on the trial merge.
- The reviewer's app run had 284 tests on the trial merge, which includes main's.

### Not run, and one slip
- **Not run:** no app window, since nothing in `app/` or `crates/viewport/` changed. Main's side of my new class table was not run either; I may not edit reviewQm.
- **Slip:** my first two runs of `dr_item6` wrote `before-repeat-r6-sp10.solid.unchecked` and `three-bosses-r6-sp15.solid.unchecked` into the reviewer's `win/` folder. The probe hard-codes that path. I moved both files to `dr/win6/`, so no file of mine remains in the reviewer's folder, and pointed my copy of the probe at my own folder.

### State
```
93ae37ab A row for law (8) alone: cylinders 1e-8 apart above a later Cut that cannot hold an end (round 6)
6384038b Hold an end where one later feature's convex tool takes all of the face beyond it; the class of review DR's findings as a table (round 6)
0362d7c8 Account for each end of the reader's measure where a copy crosses the picked face (round 6, laws 6-8)
```
`git status --short`: clean. Nothing of mine is still running (checked 22:32:11).

Files are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/mirrorfuse1-r5/:
- r6/ (tables, take-out logs and scripts, final-*.log)
- dr/ (the reviewer's probes copied, my tables, compare_item2_r6.py)
