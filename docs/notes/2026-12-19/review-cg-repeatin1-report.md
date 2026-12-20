# Review CG of repeatin1 at `eed457b2`: the Codex reviewer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

Not clean

**CG review of `repeatin1` at `eed457b2`.** Switching Whole body off after insertion loses ten working plate features relative to both `e787d107` and starting `main` (`b963972b`). The rows remain in the file and report failure. I found no silent move to a copy, wrong successful volume or lost document data. Hold this head for the toggle repair now recorded in N-502.

## Replay

On a 100 × 100 × 10 plate with a 10 mm cube boss at (−20, −15), I picked the top edge at (−15, −15, 20), made a radius 2 Fillet, selected Union 1 and pressed Linear Pattern. Three bosses at 17 mm spacing give 103000 mm³. Rounding just the original takes out 10(4 − π), leaving **102991.416 mm³**.

- Both starting main and the base showed 103000 and “Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.” Head showed 102991.416. Three mesh sections through the original edge measured 0.828427 mm from its former corner, as expected for radius 2.
- One Undo restored 100991.416 on all three. Redo and Save followed by fresh-window reopen reproduced each result. Deleting only the pattern restored 100991.416.
- In head windows, Circular Pattern about Z with Chamfer gave 104607, Top-plane Mirror keeping the original with Hole gave 101507.726, and Linear Pattern with sketch Extrude, Up to Face, Shell and a Plane’s Extrude gave 102325.206, 102176.765, 23972 and 37.699 respectively. Whole-body Linear Pattern inserted by rolling back before Chamfer then forward gave 19197.5. Whole Mirror with Chamfer and whole Linear with Hole reopened at 201535 and 201507.726.

## Take-outs

I restored each change before the next. The five specified mutations each exited 101 with 0 passed, 1 failed and 0 ignored. Locations below are in `crates/model/tests/repeatin1.rs` except T4. Times are wall seconds from `date`.

| Removed | Test and panic | Seconds |
|---|---|---:|
| Insert rewrite | `insert_repeat_writes_instance_zero_and_matches_engine_with_hand_volumes` 803:29, “Boss/RepeatedOnly/Fillet/Linear1D/whole=false slot 0 faces” lacked item 7 instance 0 | 200 |
| Merged allowance | `merged_faces_overlapping_holes_partial_merge_derived_and_picked_refs` 135:9, “merged/boss_mirror_cut_feat/Chamfer after: row 6 failed” with Line 1 / end gone | 8 |
| Body marks, reverting to maker presence | `nested_72_cells_finding1_and_unsafe_controls` 1422:25, “mirror_of_pattern/a/pattern: Finding 1 must build” with Line 2 / end gone | 5 |
| T4 argument order | `same_ends_passes_body_before_saved_for_asymmetric_equality`, `crates/engine/src/edge_match.rs:542:9`, left Gone, right Found(0) | 22 |
| T5 origin stripping | `drafted_extrude_t5_has_origin_reports_could_not_verify` 1521:5, “is gone” instead of “could not verify” | 4 |

**Test gap.** Marking faces and skipping all ends survived all four permanent `repeatin1` tests (exit 0, 4/0/0, 87 s). My split-edge probe caught it at `crates/model/examples/cgprobe.rs:631:2`, “split edge at -28, ends missing repeat 0” (exit 101, 14 s). A front notch leaves two 44 mm edges. On head, either pick matched the engine’s ends and removed 5.5 from 198848 on the chosen side. The mutant left 198848 and said “has changed its ends.” Keep this case as a regression test.

## Unsafe direction and independent sweep

**Zero unintended landings.** I checked finishes by intersecting mesh triangles at three stations across the original edge. For size 0.5 the expected corner distances are 0.353553 for Chamfer and 0.207107 for Fillet. I used the floor, cap, bore wall, cavity or plane height for the other rows. A first check using the app’s pick tolerance could still hit a rounded-away corner on a wide part. The section checks supersede it.

My 140 inserts used a 12 × 8 × 8 boss at (−23, −14) on the plate. The base built 50, head 133. **All 50 retained volume and place.** All 133 agreed with hand figures within 0.000002 mm³ at printed precision. Each boss adds 768. For length L the two finishes remove L/8 and L(1 − π/4)/4, adding at concave edges. Hole removes 9π, sketch adds 6.75π and Up to Face removes 2.25π times height.

Every changed cell went from failure to success. Each row below means every listed repeat crossed with every listed pick group. The five operations are Chamfer, Fillet, Hole, sketch Extrude and Up to Face. The two finishes are Chamfer and Fillet.

| Repeats | Picks that gained | Count |
|---|---|---:|
| X, Y, Circular, Mirror, separated grid | Five on boss left edge or top, two front finishes, two boss/plate junction finishes | 45 |
| Whole Linear, whole Mirror | All nine above plus five on plate | 28 |
| Touching X, Mirror cutting through boss | Two left and two junction finishes | 8 |
| Partly merged grid | Two junction finishes | 2 |

The seven unchanged failures were the five boss and two front picks on the partly merged grid. The two junction finishes still found the original. Full rows are in `probe-e787d107-raw.txt` and `probe-eed457b2-raw.txt`.

- Four nested X/Y pairs used pitches 12 or 23 and 8 or 22. Both, either or neither merged. All four original Holes gave 103043.726 at the original floor. Eight slot-1 lookups refused the four merged directions and identified the correct copy in the other four. Two actual copy Holes failed when pitch changed from 25 to 12 or 7. The joined blind-hole floor held at 100107.874. Two separate overlapping groups refused the later Hole.
- The three-pocket row with two touching and one off the plate gave 99039. With every copy off it gave 99519. Cutting away the boss copy gave 98847 and swallowing it gave 102687. Suppression, removal and switching off the inner repeat each gave 100767. A deliberately invalid Mirror support failed while the later Chamfer stood at 101535. Count one was refused by document and raw engine.
- Neither picked-edge Pattern nor picked-face Mirror acquired its own mark. Both gave 101535. The unrelated body’s pick stayed identical at 1997.5. Attached sketch and projected edge matched the built names. A Plane directly on the seed kept that target. A Plane above a finish gained the mark. Both consumers gave 12π. In both insertion orders under a whole repeat, marks 7 then 8 matched the engine and the result was 203071. Insertion under a feature repeat was refused unchanged.
- Fillet, ordinary Hole, sketch-point Hole and radial Hole inserted before later rows wrote identical bytes on base and head.

## Files and Undo

The two older windows saved identical broken files. Head opened main’s file with the same failure and sentence and saved identical bytes. Control 2 still tests the unmarked name under a present repeat. Restoring the picks reproduces that state, although the control alone does not test disk I/O.

All 387 Pattern or Mirror parts among 1345 tracked files matched across base and head. All 3528 reported history rows agreed on failure text, exactness and volumes to eight decimal places, including 148 existing failures. No missing histories. The comparison file is empty.

Main’s Fillet and Hole both left `next_id` at 8 after undoing item 7. The repeat did likewise. All other saved bytes returned, Redo was byte-identical and a new sketch took 8 with no leftover mark.

## Toggles and changelog

| Change | Base built | Head built |
|---|---:|---:|
| Whole off → on | 0/24 | 10/24 |
| Whole on → off | 10/24 | 10/24 |
| Keep on → off | 3/10 | 3/10 |
| Keep off → on | 3/10 | 3/10 |

**The ten regressions are data rows 35–44** of the toggle table. Each of Linear and Mirror loses plate Chamfer, Fillet, Hole, sketch Extrude and Up to Face. The base volumes respectively were 101987.500, 101994.635, 101971.726, 102021.206 and 101929.314. Head shows 102000 for all ten. Ten boss rows recover in each Whole direction.

The table run adjusted pitch or plane for the destination geometry. A second set changing only Whole body reproduced all ten losses. In the two Linear windows at fixed pitch 116, base went from failed to 101523.5 and head from standing to failed at 101536. Both warned of disconnected pieces. The saved files differ only in item 7’s marks on both plate faces. `history.rs` marks the whole subtree on insert. `set_whole_body` leaves those marks when unticked. The boss still marks the repeat, so `resolve_for_makers` keeps the plate’s now-invalid marks.

The changelog’s ordinary inserts, complete merges, inner suppression, removal, old files and partial-merge limits agree with the tested cases. Undo needs the allocator qualification above. Both 14/24 and both 7/10 failure counts match. “Turning Keep original back on ... breaks rows” overstates causality. Those seven were already failed and stayed failed. The Whole counts hide the ten regressions.

## Side probes and main

Duplication and removal followed by another repeat with stale and new marks both gave 101535. Changing count and pitch gave 102303. A staged refusal after creation and an app refusal on an already repeated seed both left saved bytes unchanged.

**Main has it too.** The original insert failure, raised allocator and base toggle outcomes reproduced on starting main. The ten newly failed plate outcomes did not. Main advanced to `12804ea0` during review. I kept the original snapshot for comparison. N-502 independently records the toggle finding.

## Runs and windows

Private release archives, offline, four threads, one heavy run at a time. All rows below exited 0. Seconds from `date`.

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| App and remote builds, main / base / head | — | — | — | 290 / 288 / 296 |
| Engine, no fail fast | 471 | 0 | 0 | 413 |
| Four requested model targets | 20 | 0 | 0 | 128 |
| App guards | 38 | 0 | 0 | 222 |
| Patterns and finish | 184 | 0 | 0 | 364 |
| Volume gate | 39 | 0 | 0 | 555 |
| Tracked parts, base / head | 387 each | 0 | 0 | 1258 / 1083 |

All 20 hidden windows ended by remote `quit`, exit 0, confirmed absent by `pgrep`. Main replay 70913/71121, base replay 32288/32552, head replay 76578/76813, old file 76907, Circular 77061/77296, Mirror 77383, sketch 77494, Up to Face 77650, Shell 77740, Plane 77873, whole examples 77937/77991, toggle 78690/78861, refusal 1916, whole insert 26718. The first Circular driver failed at frame capture after checking volume. I reran it successfully.

**Not run.** No requested test target skipped. I did not run the full model or app crates, demos, a separate piece-beside-only mutation, a count-one built document, the newer main merge or the separate toggle repair. I used the permanent tests for Rib coverage. The worktree’s `git status --short` was empty. No commits or worktree edits.
