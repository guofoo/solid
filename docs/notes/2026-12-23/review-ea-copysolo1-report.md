# Review EA of `copysolo1` (law S, copy frames: a pick on one copy is measured on that copy alone; the trial `27c2f988`, `main` with the branch at `061b59fc`, against `a6e09bb8`): the report (Opus), 2026-12-23

Saved by the architect from the reviewer's last message, word for word (a fresh Opus reviewer, 2026-12-23 06:47 to 08:43; the harness refused it a report file, so the message is the only copy). Its probes, tables, logs, saved documents and window pictures are beside this file in `review-ea-copysolo1-evidence/`. Decision N-754 is the reading.

---

Not clean

Review EA of `copysolo1` (head `061b59fc`). The trial is `.worktrees/new/trialC`, detached at `27c2f988` (main plus the branch). The base is `.worktrees/new/reviewS`, detached at `a6e09bb8`. I worked 06:47 to 08:43 PST on 2026-12-23. I changed no product code and committed nothing.

The harness refused `report.md` ("Subagents should return findings as text, not write report files"). I did not try another way, so this message is the whole report. My evidence is under `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ea/`: `logs/`, `tables/`, `files/`, `win/` and `probes/`.

## Findings

**Finding 1. A Union whose tool makes a second, separate piece on the picked copy alone moves the Hole 0.5 mm, exact and silent. The pick was made on separate faces.**
- **Smallest document:**
  - Box 10×10×10 (sketch on XY at z 0), Linear Pattern X, 2 copies, spacing 15.
  - Union: a sketch at z 10 with two rectangles, extruded 2 mm onto the body. The first is centre (12, 5.5), size 16×3; it spans both copies. The second is centre (−2, 0), size 2×2, on copy 1 only.
  - Centred Hole Ø2, depth 2, picked apart on copy 2's cap at (15, −1, 10).
  - Then the spacing is set to 9.
- **Hand place:** copy 2's cap is x 4..14. The Union strip covers y 4..5 of it, so the cap is y −5..4. Its middle, 1 mm down, is (9, −0.5, 9).
- **Trial:** joined, redone and reopened all build (9.000000000, 0.000000001, 9.000000000), exact, with no message. That is 0.5 mm off. Apart and undone are at hand at (15, −0.5, 9).
- **Base:** fails in main's words: "Hole 1: the end of Extrude 1, copy 2 of Linear Pattern 1 is gone. The saved pick needs a replacement."
- **Control:** the same document with only the first rectangle (`i5_union_one_piece`) is at hand on the trial.
- **Cause:** `solo_apply_boolean` in `crates/engine/src/exact/recipe.rs` (lines 1018–1046). When `split_pieces` finds a second outward shell after the Union, it returns `base`. That drops the whole Union step, including the part that meets the copy. The engineer's report (line 33) says instead that it "retains the piece(s) meeting the solo body".
- **No test catches it:** my take-out M3 (split check off) left copy_frames green, 23 passed. On my hand table M3 put this cell at hand and changed no other cell.
- **Effect:** this breaks "no cell silently elsewhere on picks made on separate faces".

**Finding 2, for the architect to rule on (not counted in the verdict). On a face already crossed by another copy at pick time, the trial moves main's Centre place by 1.46 mm.** This is stage 1's case 4.5c.
- **Document:** box 10×10×10 turned 45° about Z, Linear Pattern X spacing 10 (the copies cross). Hole Ø2 depth 2 on copy 1's crossed +X+Y side, clicked at (2.5, 4.5710678, 5), then Centre.
  - On the visible, trimmed part of that face, the hand centre is (2.5, 4.571, 5). The bore centroid 1 mm in is (1.793, 3.864, 5); this is main's place.
  - Measured on copy 1 alone, the bore centroid is (2.828, 2.828, 5).
- **Model:** base builds (1.792893219, 3.863961031, 5). Trial builds (2.828427125, 2.828427125, 5). My rule-3 arithmetic: the trial's entry is on the visible face, 2.07 mm from the crossing edge, and the hole fits.
- **File made on the base and opened on the trial:** the Hole moves from main's place to (2.828, 2.828, 5). At spacing 11 the base place becomes (2.043, 3.614, 5) and the trial stays put.
- **Window, both trees:** the opened document shows X −5, Y 1.464466. After Centre, the trial shows Y 0 and builds there. The base keeps Y 1.464466. So rule 5 holds on the trial: what is shown is what is built.
- **Why I do not count it:**
  - Against it: the brief says picks on faces already joined keep main's place to the bit, and N-579/N-615 say such a pick names the joined face.
  - For the trial: the face is crossed, not merged into one face. Stage 1's report (line 145) described this move. The stage 2 message (item 5) asked only that a test hold "your 4.5c: the place shown equals the place built". The test `law_s_rule5_4_5c_shown_centre_equals_built_place` asserts the move on purpose.
  - Please rule whether a crossed face counts as "already joined".

## Base faults, listed apart

- The base silently builds three of my cells elsewhere. On the trial each is at hand.
  - `i5_three_123_h1` and `i5_three_132_h1`: three holes added in order; hole 1 lands elsewhere on base.
  - `i5_twenty_pick1`: 20 boxes, the pick on copy 1, joined.
- On both trees, circular and grid drills from another copy fail with "Hole 2 … is gone": the through drill splits the merged top face. This is allowed by rule 4.

## Items

**1. App modules** (count of app test runs 0 before starting).
- Run 06:48:02–07:03:32: `mass_properties:: finish::` plus the 25 guard filters.
- 305 passed, 0 failed, 1412 filtered out, 876.08 s, exit 0.

**2. Class table, both trees** (`ea_class`).
- Trial 07:04:37–07:05:32, 185.29 s CPU. Base 07:05:32–07:06:11, 123.09 s CPU. Both exit 0.
- 234 made cells × 5 states.
  - Base to trial: at hand on both 474; main's words to at hand 612; main's words on both 84.
  - Lost 0, elsewhere 0, other failures 0, on either tree.
- Every trial failure is in main's words and also fails on base:
  - the finish's own edge "is gone" when Fillet or Chamfer are on the picked copy or through both;
  - RadialHole on Circular or Feature-Linear: "has split".
- The three "cannot be made" cells were all made:
  - Intersect keeping both copies: trial at hand (15,0,9)/(10,0,9); base fails in main's words.
  - Shell opening copy 2's −Y side: at hand apart; joined, both trees fail at the Shell itself.
  - Union bridging both caps: trial at hand; base fails in main's words.
  - Run 07:32:06–07:33:30, trial 82.93 s CPU, base 57.14 s CPU.

**3. Forty hand-place cells, by my own centre-rule arithmetic** (`ea_hand`).
- Trial 07:06:52–07:07:18, 88.34 s CPU. Base 07:07:18–07:07:36, 61.37 s CPU.
- 80 cells. Four fail setup on both trees (filletY edges: "no edge 1").
- Apart and undone: 76 at hand on both trees.
- Joined, redone and reopened:
  - trial 48 at hand and 28 in main's words (the finish's own edge "is gone" on both trees);
  - base 76 in main's words.
- No cell is more than 1e-6 mm off on the trial.

**4. Later steps on Circular, kept Mirror, Feature Pattern, Feature Mirror and the 3×3 grid.**
- Trial cells are at hand or in main's words.
- grid_shellPicked: the Shell is gone on both trees.
- circ/grid drillFromOther: Hole 2 is gone on both trees.

**5. One step to the side.**
- At hand on the trial:
  - drill3/pick3 and the 18 three-hole orders;
  - Hole then Pattern; suppress or release a later step;
  - a 17° turn; scale 0.1 and 10 km; twenty copies with the pick on copy 1, 10 or 20;
  - Position move y+3 and turn Z17 of the Pattern after the join: (10, 3, 9) and (9.563047559, 2.923717048, 9), against hand (9.563047560, 2.923717047). Base fails both.
- x1000: within 1.4e-6 of hand on both trees (rounding noise).
- far90km: setup fails on both trees.
- cut_takes_copy and cut_splits_cap: main's words on both trees.
- Stacked cylinders with a Radial Hole on the last copy: trial at hand for 2, 3 and 12, within 1.1e-5 of hand for 4 to 10. From 14 copies up (14, 15, 16, 20) both trees fail in main's words. Base fails every joined count.
- Run times: `ea_more` 08:01:49–08:03:12 (trial 130.38 s, base 115.40 s CPU); 08:04:46–08:06:40 (trial 193.29 s, base 161.20 s CPU); `ea_pos` 08:04:17–08:04:20.
- Probe faults on my side:
  - The −951 mm reading in my first Position probe compared two frames. It was re-measured in one frame with `ea_pos`.
  - `i5x_delete_later` joined before the edit, so it was not a valid probe of deleting a later step.

**6. Base-saved documents opened on the trial and back** (`ea_open`, 07:08:20–07:10:41, exit 0).
- 110 cases, 220 files.
- Feature place:
  - 108 identical where the base builds;
  - 3 differ, all base faults corrected on the trial;
  - 75 base failures now build on the trial;
  - 33 fail the same way on both;
  - 1 fails on both in different words (grid_drillFromOther).
- Stock: 176 identical, 31 fail the same, 11 base failures build on the trial, 2 differ (the stock of three-hole h2 follows base's moved h1).
- Re-saved files are byte-identical in all four combinations.
- 221 files written by the same commands on both trees are byte-identical.

**7. Windows.** All hidden, with private data and lock folders, ended by the remote client's quit (exit 0). No signal was sent.
- **W1** (07:17), bosses 15 apart with a centred Hole, spacing set to 10:
  - Trial shows X 0 / Y 0 and builds 20×10×10, volume 1993.717.
  - Base shows "is gone … Press Use Pick", volume 2000.
  - Undo and Redo agree on both. Save then reopen agree on both.
  - On the trial, while its figures are pending, the X and Y labels show with no fields and no Centre button.
- **Radial** (cylinders 15 apart on Z, spacing set to 10):
  - Trial shows From end 5 and "From the start of Extrude 1", and builds volume 1561.45.
  - Base shows "… along Circle 1 is gone", volume 1570.796.
- **W2** (a click on an already-merged face, then Centre): identical on both trees.
- **Two edges** (08:09:52 and 08:09:55):
  - Trial shows Edge 1 = 3 and Edge 2 = 3 after the join, and the body centre (4.978, −0.006, 4.987) matches a hole at (12, 2) by my arithmetic.
  - Base fails in main's words.
  - The script then raised an exception: there is no Centre button in two-edge mode. This was a fault in my script; the app was still ended by quit.
- **Crossed face** (08:10:12 and 08:10:15): as in Finding 2.
- **Thread:** `solo_face_for_pick` and `solo_face_for_hit` run inside `prepare_replacement` closures on the viewport worker and on the patterns modifier worker, not on the UI thread.

**8. Take-outs.** Each was made alone on the trial, nothing running; the tree was restored and `git status` was empty after each.
- **T1, solo measure off:** exit 101, 6 red. Among them:
  - `class::a_cut_and_a_copy_across_a_joined_cap_keep_the_hand_place`, at class.rs:233:5 "At([2.18…, 5.00…, 8.73…])";
  - `law_s_class_table`, at 505:32 "BodyLinearxCentre EditedJoin: got [4.99…] hand [10.0,0,9]";
  - stage1, at 882:46 "The hole entry is outside its named face."
- **T2, drills meeting nothing kept:** green, 23 passed. Harmless, so no test can catch it.
- **T2b, a drill meeting nothing fails:** exit 101.
  - stage1 at 882:46: "Hole 2: the end of Extrude 1, copy 2 … is gone";
  - `law_s_class_table` at 507:31: Later(Hole, OnOtherCopy).
- **T2c, drill not replayed:** the same two tests red.
- **T3, a missing edge fails:** exit 101.
  - stage1 at 907:51: "Hole 1: the side of Extrude 1 along Line 4 is gone";
  - `law_s_class_table` at 507:31: Later(Fillet, OnOtherCopy).
- **T4, rule-3 check off:** exit 101. `corpus::review_dr_read2_silent_moves_repaired_at_hand` at corpus.rs:226:38 (unwrap_err on an Ok Mesh).
- **M1, `needs_solo_pick` returns no** (app): exit 101.
  - tests.rs:2295:5 "Copy 1's crossed side face must trigger solo measurement";
  - tests.rs:2411:5 "solo guide span must be 10 mm (copy 2 alone), got 20".
- **M2, Rib not replayed:** exit 101. `law_s_later_rib_on_other_copy` at 836:44: "Hole 1: the end of Extrude 2, copy 2 … is gone".
- **M3, Union pieces kept:** green. **No test catches it**; this is Finding 1.
- **M4, the Radial guide's cache ignores the mesh:** green, 122 passed under `finish:: radial`. **No test catches it.**
- After restoring: app `law_s_rule5` plus `tests::seam::` 07:53:57–07:54:04, 8 passed, exit 0.

**9. Nothing else moves.**
- **Tracked files** (`ea_tracked`): 438 files, of which 390 use Pattern or Mirror.
  - Trial 07:18:58–07:25:22, base 07:25:22–07:31:46.
  - 419 body roots are identical to the bit, every row of Pattern/Mirror files included.
  - 46 failures, the same on both trees.
- **Model, after restoring** (07:45:36–07:47:16, exit 0):
  - copy_frames: 23 passed, 2 ignored, 56.20 s;
  - copykept: 13 passed;
  - removealone1: 5 passed;
  - sketch_file_roundtrip: 7 passed, including `every_tracked_part_round_trips`.
- **copy_frames' two ignored tests** (07:47:21–07:53:46, exit 0): `dr_item2_full_10560_cells` and `law_s_class_table_full` both passed, 384.67 s.
  - `dr_item2` only counts cells; it never compares them with main.
- **`tools/gate/volumes.sh`** (07:54:12–07:55:53, exit 0): "39 bodies compared, 0 not compared, all as recorded", 247.3 s CPU.
- **Demos with Pattern or Mirror** on the trial (07:56:05–08:01:18): v0.6, 0.7, 0.11, 0.14, 0.16, 0.18, 0.19, 0.20, 0.24, 0.25, 0.26, 0.28, 0.30, 0.31 and 0.33. Result "15 passed, 0 did not".
- **Engine crate, whole** (trial, 08:10:35–08:30:28, exit 0): 57 binaries, 558 passed, 0 failed.

**10. Cost in CPU.**
- Tracked rows, CPU seconds, base against trial:

| Rows | Base | Trial | Trial ÷ base |
| --- | --- | --- | --- |
| All rows | 1320.16 | 1321.53 | 1.001 |
| Pattern/Mirror rows | 1271.26 | 1267.52 | 0.997 |

- `ea_cost`: 20 boxes, spacing 12 then 10, cold builds, three each (trial 08:06:51–08:08:15, base 08:08:16–08:09:20).

| Holes | Apart, trial | Apart, base | Joined, trial | Joined, base |
| --- | --- | --- | --- | --- |
| 1 | 0.48 s | 0.50 s | 0.09 s, 1 of 1 at hand | fails |
| 3 | 0.78 s | 0.81 s | 0.26 s, 3 of 3 at hand | fails |
| 10 | 3.07 s | 3.18 s | 1.98 s, 10 of 10 at hand | fails |

- Engine `shell_flat`: trial 623.27 s, base 719.40 s (wall time at different loads). No sign of added cost.
- Not measured: the size of `whole_tools` and `prepared_source`.
  - `whole_tools` is stored on every exact mesh.
  - `face_neighbors` is computed for every mesh.

**11. Code, keepability.**
- In `bindings.rs` (1150–1205), the two-edge and centred solo blocks are near-duplicates.
- In `solo.rs` (lines 464 and 466), there are inner `_ => {}` arms, although the report says "no wildcard". They only fall through to the general path.
- `resolve_with_solo` (radial_hole.rs) repeats `resolve()`'s checks. `apply_replace_cylinder_hole` repeats `replace_cylinder_hole`.
- The replay matches by absolute tolerances that do not follow the body's size: drill 1e-3, edge (0.1·len).min(0.06).max(1e-5), Shell 1e-8.
- `solo_face_for_pick` uses an uncancellable `&|| false` and a 120 s budget. It returns Ok(None) on Unsupported or TimedOut, and the app uses `.ok().flatten()`. The display then falls back to main's measure while the build fails in main's words. That is a possible rule-5 mismatch; I did not show that it can be reached.
- The solo Rib returns the raw prism where the whole build returns the trimmed one.
- `lib.rs`: `solo_builds_count` and `reset_solo_builds_count` were inserted between a doc comment and `FaceBoundary`, so the comment is now attached to the wrong item. `SOLO_BUILDS` is a global counter.
- law_s_class.rs:763 has a no-op: `if later == Union {0.} else {0.}`.
- `bindings.rs` grew from 1934 to 2069 lines, `recipe.rs` from 1123 to 1442.
- The seam guard's red was a false positive, and the rename in `2960ac710` is honest. The guard still does not see scope.

**12. Changelog.**
- The engineer's example reproduces: the trial builds (10, 0, 9); base says "is gone", in the window too.
- **Limit 1 ("sixteen or more copies") is not what the trial does.**
  - 3, 16 and 20 overlapping cylinders, with the pick on the last copy's cap, are at hand on the trial.
  - Stacked cylinders with a Radial Hole fail in main's words from **14** copies up, not 16.
  - Both are allowed by rule 4, but the sentence's number is wrong.
- **Limit 3:** a Shell opening copy 2's top, then a pick on the inner floor. Both trees fail at the Shell itself, so the pick is never reached.
- **Limit 2:** not built.
- The changelog text I checked is in the report's section 8; the branch changes no changelog file.

## Not run, and why

- Limit 2's document (drill floors merged by the parallel cutter): time went to Findings 1 and 2.
- The size of `whole_tools` and `prepared_source`: no reader for them through the interface.
- The model's whole crate: I ran only the named tests.
- The demos, volumes and engine crate on the base: the trial's results match the recorded ones.
- The window with Centre after a two-edge join: there is no Centre button in that mode.
- Rule-5 reachability of the Ok(None) fallback.
- A test for the Shell match at large scale.

## End state

- Both worktrees are clean at their heads: trialC `27c2f988b`, reviewS `a6e09bb80`. The nine `crates/model/examples/ea_*.rs` probes were removed from both after copying them to `probes/`.
- No command or window of mine is running.
- Earlier I wrote one stray file at `/tmp/x`. I removed it, and it is gone.
