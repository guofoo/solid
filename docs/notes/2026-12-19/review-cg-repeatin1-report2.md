# Review CG, second read, of repeattoggle1 (`21b741ee`) on the trial `8ad485e5`: the Codex reviewer's report

Handed back on 2026-12-19 at 09:18; saved here at once. Kept as it came (`last2.txt` in its folder; `report2.md` there is the same text).

---

Not clean — changing Whole body while the repeated feature is suppressed loses working picks on re-enable. `main` keeps them.

## CG second read · trial `8ad485e5` against `bad73086`

**Hold the merge.** The original twenty cases are fixed. I found one new regression, reproduced in hidden windows with a single untick and with an on/off round trip. The trial saves the damaged pick. The row remains in the file but its geometry is missing.

### 1. A suppressed feature loses its original mark

**Shortest replay.** Open a copy of `results-bad73086/seedhole.solid.unchecked`. On the 100 × 100 × 10 plate, Hole 1 is Ø10, 4 deep at (−44, −14). Linear Pattern 1 repeats the whole plate twice at X spacing 88. Hole 2 is Ø3, 4 deep on the original floor. Both builds start at 187657.566 mm³. Suppress Hole 1, untick Whole body, then enable Hole 1.

- `main` builds both large holes and the smaller hole on the original. The volume is 100000 − 209π = **99343.407 mm³**. Sections through Hole 2 give floor heights 6, 2, 6 mm.
- The trial shows **99371.681 mm³** and “Hole 2: the floor of Hole 1 is gone. The saved pick needs a replacement.” The floor exists. The missing cut accounts for the entire 9π difference.
- The saved files `bad73086-single.solid.unchecked` and `8ad485e5-single.solid.unchecked` differ only in Hole 2’s pick. The trial drops item 4’s `instance 0` from item 3’s floor. In fresh trial windows the first file builds and the second fails. Both save back byte for byte.

**Round trip.** Start with `results-bad73086/pause-pre-line23.solid.unchecked`, a feature pattern with the Chamfer made afterwards. Suppress Union 1, tick Whole body, untick it, then enable Union 1. The trial loses the Chamfer on Extrude 2, Line 4 / end, showing 102304 instead of 102303 mm³. Mirror gave 101536 instead of 101535. Both `main` windows kept the Chamfer and saved unchanged bytes.

My 96 documents all built before suppression. After re-enabling, `main` built 96, the trial 48. **All 48 losses** are the following eight rows in each of six configurations. The configurations are X pitch 23 × 3 and 116 × 2, a 116 × 111 grid, a 180° circular pair about Z through (58, 0), and YZ Mirrors at offsets 0 and 65. Each lost the boss Chamfer, Fillet, Hole, sketch Extrude, projected-edge sketch Extrude and Up to Face, plus the junction Chamfer and Fillet. The six plate rows and two copy finishes per configuration kept volume and place. The single-untick Hole above is additional.

**Cause.** At `crates/model/src/document/history.rs:481–483` the toggle subtracts two sets computed by `repeated_items_for_insert`. Whole mode includes the suppressed feature’s subtree at line 601. Feature mode returns an empty set at line 609. Unticking therefore strips the mark even from the feature that will still repeat. Enabling it restores the engine’s mark without restoring the pick. Compute the toggle’s change in reach through suppressed seeds and chains, preserving existing marks on the feature. Keep the copy guard and the rule against inferring ownership on reopen. Both replays should be regression tests.

## What held

**The first review’s two sets.** Both Linear and Mirror now pass all five rows in each set. Volumes below are mm³ after unticking, in the same order for both repeats.

| Plate row | Rows 35–44, pitch or plane adjusted | Only the box changed |
|---|---:|---:|
| Chamfer | 101987.500 | 101523.500 |
| Fillet | 101994.635 | 101530.635 |
| Hole | 101971.726 | 101507.726 |
| Sketch Extrude | 102021.206 | 101557.206 |
| Up to Face | 101929.314 | 101465.314 |

Three triangle sections through each selected edge measured 0.353553 mm for Chamfer and 0.207107 for Fillet from the former corner. Crossing the Ø3 features in both directions gave the 6 mm floor, 13 mm cap or open bore, with 10 mm stock outside. I used mesh intersections independently of pick tolerance. The fixed-pitch Linear window gave 101523.5, Undo 201523.5, Redo and reopen 101523.5, then 100755.5 after removing only the pattern.

**Ordinary inserts and toggles.** Of my original 140 inserts, `main` built 50 and the trial 133. All 50 retained volume and place. The seven refusals were the partial grid’s five left and two front picks. My 68 toggles went from 16 successes to 61, with seven missing-original refusals. No loss in either table.

- On 128 documents with earlier rows, both directions of Whole body matched fresh inserts byte for byte. All 320 documents in this set, including 192 with picks made later, returned to their initial bytes after two changes. Each of 640 changes passed one-step Undo, Redo, Save and reopen. I removed the repeat alone from each reopened state.
- All 120 later original, plate and junction cases stayed in place. All 48 boss-copy cases stayed on their copy. The 24 plate-copy cases failed while that plate was absent and recovered when restored. Removing the repeat kept all 496 original-side checks and refused all 144 copy checks. No copy pick was rewritten.
- In 32 Mirror cases, inserting with Keep Original off matched inserting on then unticking. The marks stayed. With the original absent, 26 dependent cases failed and six unaffected plate cases stood. All 32 stood when restored. A real `main` window saved the unmarked off case. Ticking it on the trial changed only `keep`, and the same Chamfer still reported its edge gone.
- Across the 1700 ordinary sequence checks, 1109 built on `main` and 1503 on the trial. Every common success had the same volume and place. All successful volumes matched hand figures within 0.000002 mm³. For a separated feature copy, Up to Face cuts through 8 mm of boss. With its plate it cuts through 18 mm.

## Also on main

**Keep Original and the mirrored frame.** Of 18 picks made on a copy while the original was absent, the saved picks stayed unchanged on both builds. After ticking, nine stayed put, three Holes reported an entry outside the named face, and six sketch extrusions moved silently with the right volume. Plain and projected sketches on the copied boss moved from (153, −14) to (−23, 14) in both modes. Both on the copied plate moved from (130, 32) to (0, −32). These are the only misplaced successes in my section checks. The cap bounds matched on both builds. This is the queued `mirrorframe1` problem.

**The engineer’s expected failures.** I reran the 157 nested and merged cases and 230 made-after cases on both archives. Trial rows matched both supplied tables. The trial built 115 and 196 respectively, `main` 102 and 132. No common success changed volume or reported place. All 42 expected failures failed on `main` too.

- In both nesting orders, all five picks per order met a genuine outer refusal. The whole inner repeat “cannot be repeated as a feature.” For the two plate picks `main` additionally claimed the edge was gone. The trial correctly kept the plate Chamfer. The other 40 messages matched.
- The 31 Keep Original failures were eight nested, 21 merged and two partly merged. The original was absent, and the messages identified the missing pick or the row waiting for it.
- At pitch 6 the shifted plate covers the entry at the original Ø10 hole’s centre, 6 mm from the shifted centre and outside its 5 mm radius. “The hole entry is outside its named face” is accurate.

## Old parts, merge and changelog

All 387 repeat parts among 1345 tracked files opened on both builds. All 3528 history rows agreed on status and reason, including 148 failures. No missing histories. Three intermediate Circular Pattern 1 rows differed on the first pass. In `knob-probe.solid` and `knob-v1.solid` the trial returned approximations of 33502.17464276 and 22051.34611928. In `knob-n2.solid` it was `main` that returned 22051.34611928 approximately. Serial reruns reproduced the same approximations on both builds. With the full exact allowance both gave **33482.65049471, 22036.26548185 and 22036.26548185** respectively. The final bodies agreed throughout.

In windows on both builds I toggled `pattern-checkpoint.solid` on, saved, reopened, toggled off and saved. The volume went from 23981.150 to 30000 and back. The saves matched between builds at each step. Both upgraded the legacy file to version 14 and recorded Hole 1’s face.

The merged `exact.rs` retains `main`’s flat-face, trim-gap and kernel-plane checks and the branch’s accepted-face origins and merged-original records. Control 2 in `removealone1.rs` still tests the unqualified pick under a present repeat. Restoring the old picks isolates the build check, and the actual old-file replay confirms it. The revised Undo wording covers features and picks accurately. The original-absent, old-file, partial-merge, copy-removal and two queued limitations agree with the probes. The Whole body guarantee needs the suppression repair above.

## Take-outs

Each private mutation ran alone, then I restored the source. Each exited 101 with 0 passed, 1 failed, 0 ignored. Locations are in `crates/model/tests`.

| Removed | Test and panic | Seconds |
|---|---|---:|
| End qualification | `split_edge_ends_qualified_on_insert`, `repeatin1.rs:135:9` — “split/left/Linear1D/whole=true after: row 6 failed” and “has changed its ends” | 198 |
| Adjacent-piece reindex on insert | `split_face_piece_beside_reindexed_on_insert`, `repeatin1.rs:1938:9` — “expected piece_beside index to shift when border reordered (0 -> 0)” | 4 |
| Reindex on strip | Same test, `repeatin1.rs:1979:9` — “toggling Whole body off must shift piece_beside back to 0”, got Some(1) | 5 |
| Whole body rewrite | `whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places`, `repeattoggle1.rs:737:25` — “picks differ from fresh insert” | 11 |
| Undo grouping | Same test, `repeattoggle1.rs:749:25` — “1-step Undo did not restore exact pre-toggle document” | 9 |
| Marking an off Mirror | `mirror_keep_original_e2_e3_e4_and_copy_safety`, `repeattoggle1.rs:824:21` — “keep=false insert must match keep=true then untick” | 5 |

The split-edge test checks both 44 mm pieces, two modes and four repeats. **The adjacent-piece document is reachable with app tools.** From the model-built slotted stock, I picked the side in Right view, made the Ø3 × 4 Hole, mirrored Cut 3 about Top, ticked Whole body and set offset 70. Before and after, the pick matched the test except for an anchor difference below 0.000000000001 mm. The border index followed the merged bottom from 0 to 1. The section across the Hole was x = 150, 146, 150 and the volume was 365400 − 9π = 365371.726 mm³. At zero offset the overlapping Mirror caused the Hole to fail on both builds. It recovered at 70 on the trial.

## Runs and scope

Private archives, release offline, four build jobs and four test threads, one heavy run at a time. Wall seconds came from `date`.

| Trial run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Model · repeatin1, removealone1, repeattoggle1 | 0 | 14 | 0 | 0 | 200 |
| Engine · absent_original_instance, exact | 0 | 39 | 0 | 0 | 27 |
| App · seven guards | 0 | 43 | 0 | 0 | 91 |
| App · patterns:: | 0 | 68 | 0 | 0 | 207 |

App and remote builds exited 0 in 257 s on the trial and 253 s on `main`. The tracked comparisons exited 0 in 386 and 327 s, the serial knob checks in 220 and 237 s. A private probe initially failed to compile for a missing Boolean type. I corrected it and reran all affected checks. The four `review2-*.tsv` tables contain my paired results. `windows2.txt` lists all 26 hidden private windows. Each ended by remote `quit`, exited 0 and was confirmed gone.

No requested second-read probe was skipped. I started the split-face window from the model-built stock through Cut 3. I did not draw those upstream sketches by hand or rerun the engineer’s full 3704-case matrix. Whole crates, the volume gate and demos were assigned elsewhere. I changed no shared files, no commit. `git status --short` in `agyE` was empty.
