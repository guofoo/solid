# Review AL, twelfth look: `refsay1` at a trial merge (`caf46061` = main `3b871087` + `refsay1` `b28cfefe`), Codex gpt-6.3-astra high, 2026-12-13 23:11 to 2026-12-14 00:49

Prompt: `docs/notes/2026-12-13/review-al-refsay1-twelfth-look-prompt.txt`. The reviewer's working folder (`read12/`) is in the session's scratchpad, which a reboot clears; the parts and observations of its finding are kept in `areawait1-evidence/`.

## The last message

Not clean — wrong number in Sketch Properties, also present on v0.34.4.

No wrong final body, new loss of work or red test on the trial merge.

## Findings

1. **Transient wrong area.** Open `read12/parts/mixed.solid`, select Extrude 3, wait for 3600 mm³, then select Sketch 3. Properties can show **540 mm² instead of 1200 mm²** for the 100 × 12 outline. `bothsplit.solid` shows the reverse error, 1200 instead of 660. Wrong on 7/9 trial starts and 5/9 tag starts. All corrected without another click. Captured in `windows/trial-area-mixed/first/02pic.png`.
2. **Circular advice.** Select Sketch 3 in `goneendsplit.solid`. The bar directs the designer to select a marked row while that sole marked row is already selected. Both instructions are available in Properties.
3. **Record qualification.** “Use X and Y, From two edges, keeps them” requires picking both edges again. The failed reference is replaced, not retained.

## Checks

1. Both merges preserve their parents’ changes. All 96 `refgone` rows reconcile exactly, including the five free-plane and four Fillet changes. Regeneration matches.
2. All 52 previous `refsay` lines unchanged. Three recorded silences reproduced, 2700→540 and twice 1980→1260 mm³. The narrowed changelog is accurate.
3. Both replacement orders work. Undo, Redo and reopened saves agree byte for byte. The old single instruction fails both new cells on content. Two splits, two longer edges and gone-plus-split checked. All 39 speaking rows give their reason once.
4. Split notices fit at 1320 × 900, selected and editing.
5. The four model lines classify sentences for display. No matcher input changed.
6. All 92 `approx1` cases agree. The link with an added projected reference gives both notices once and 20318.584 mm³.
7. All three documented tag problems reproduced.
8. An additional failed 8 mm Fillet beside both sketch warnings retains the correct 3600 mm³ body.

## Runs

| Run | Passed | Seconds |
|---|---:|---:|
| Release build / test builds | 134 executables | 5 / 25 |
| Model | 48 | 414 |
| Engine | 459 | 354 |
| Approximation / health | 31 / 43 | 212 / 4061 |
| Other app filters | 112 | 197 |
| Volumes | 39 | 123 |
| Demos | 3 | 105 |

Not run — point 5’s conditional corpus comparison, whole app/model and other demos. No other requested probe omitted.

`report-12.md` and `read12/` saved. Clean `trial/refsay1` at `caf46061`. All 155 windows confirmed gone. Nothing running.
## The report file

Not clean — wrong number in Sketch Properties on selection, also on v0.34.4. No wrong final body or loss of work observed.

Began 23:11:41 PST, 13 December. Parent order confirmed, tree clean. The kept report matches report-11.md after its cover. Read N-316, the closing brief and hand-back. Evidence is in read12.

## 1. Both merges

merge.py checks paths, modes and object IDs in each base, both parents and each result. b58a7f44 has 8,399 untouched paths, 22 first-parent changes, 324 second-parent changes. Six overlaps exactly match independent git merge-file output (patterns.rs and its tests, health_table.rs, engine exact.rs and lib.rs, model finish_edges.rs). No parent-only edit lost. Both conflicts were in records. In caf46061, 8,715 untouched, 31 first-parent and 29 second-parent changes. The sole overlap, CHANGELOG.md, matches the three-way result. Full inventories in *-files.tsv, including docs and modes.

The earlier notes about six and five changes refer to read 11. Relative to the merge base of 8a24ac29 and 36e650cf, the 96 refgone rows contain exactly the union of the five new sketch notices by row (2, 4, 8, 9, 12, two notices per row) and four edge names in Fillet failures (6, 10, 14, 18). Removing only those literal strings reproduces each parent. exact.py guards even the old measurements inside notices. No numerical allowance. The v0.34.5 section includes both sides. Removing the new section leaves each main parent except the three prior tag cross-references, all identical to read 11. No tests removed.

## 2. Split found by elimination

All 52 old refsay lines, including the summary, are identical to 8a24ac29. The new cases occupy 52–54 before the summary, outside its 49. The new text limits the “nearer” report to where something else has not already distinguished the pieces. The explicit exception matches the code. One remaining candidate after excluding the sibling returns Found with no comparison pool.

On both frozen tag and trial, read6/parts/pp-true-1.solid, Extrude 2 X to 20, Edit Sketch 3, pick the other piece at (908,614), Dimension, Finish, X to −40. The trial says split at 75 mm until the 15 mm reference is added. Then only “Position X -40 mm”. Undo and Redo give 2700 and 540 mm³. A radius 5 circle moves from x 30 to −30. Pieces on the left shrink from 75 to 15, multiplied by 12 × 3. The other two cases use x 10 to −10, widths 55 and 35, hence 1980 and 1260. The old pp-true-3 and pp-false-3 probes converted the right piece (read6/pieceplane.rs) without adding Length. The new builders add Length as the brief asks. Both bind the second projection by its ends. These are equivalent matching cases, not literally the original edit sequences.

## 3–4. Mixed sketch and window matrix

mixed.py, windows/first-long and first-split. Select Sketch 3 on mixed.solid. Both panel and three-line bar give 100 mm then the same-edge instruction, 55 mm then the choose-a-piece instruction, each once. Edit and replace (570,590) at (580,590), or (570,389) at (880,389). Finish after each. The other warning alone remains, then the row clears. Undo restores the remaining warning. Redo, both reopened saves and final bytes in either order agree. Driven volume stays 3600.

Remote labels on 49 trial windows, 23:14:14–23:14:47. All 39 speaking rows had their recorded reason once in each selected bar and panel, captions matched, ten silent. On opening, 31 specific reasons and eight failed-sketch summaries as before. Twenty separate panel instructions still duplicate, as listed below. See matrix-report.txt. At 1320 × 900, windows/split-face/first/01pic.png and 04pic.png show the complete notice through “it should follow.” on selection and during Edit Sketch. The selected bar also fits. The longer mixed case fits as well, including both instructions. Tree captions may still ellipsize.

## Finding — transient wrong area

Open read12/parts/mixed.solid, select Extrude 3, wait for its 3600 mm³, select Sketch 3 and look at Properties immediately. Trial frame windows/trial-area-mixed/first/02pic.png shows 540 mm² as a definite area alongside the current 100 mm reference. The outline is 100 × 12, hence 1200 mm², independently 3600 / 3. On bothsplit.solid the reverse error is 1200 for 55 × 12 = 660 mm² (1980 / 3). The figures are those of the old, unsolved rectangles. Timing affects reproduction. In three starts each of mixed, bothlong and bothsplit, the first sample was wrong on 7/9 trial and 5/9 v0.34.4 windows. All corrected without another click by the last of 32 observations. No claim about duration. See areas.py, watcharea.py, obs.txt and checks/watch*. The final dimensions were right. This is inherited, but a wrong number while shown.

The source suggests a race. combine.rs presents the profile area as ready. part_sketch.rs falls back to doc.profile_of when the display pose is absent, and combine.rs clears the cached readout on accepting the projection. I have not instrumented the worker to prove that route.

## Evidence supplement to 1–4

b58a7f44 already includes the tightened split description, both-door record and scope notes. These are deliberate additions at merge time, beyond pasting the two changelogs. The text for the untagged version on the first parent is reconciled with the actual v0.34.4 tag on the second. The 96 rebuilt refgone rows are byte-identical to the merge and trial record. refsay.out matches the full trial record. routes.txt compares both faces and ends for all six before/after names on the three routes.

In a private archive with its own target, changing only patterns.rs to b58a7f44 gave two content faults at health_table/notices.rs:55 in a_free_plane_sketch_s_unheld_end_and_a_split_whole_edge_are_health_in_every_order. Both “another row renamed” and “selected” lost the choose-a-piece instruction, and the keep-the-same instruction followed the split sentence. Six other cells stayed green. Both affected cells report zero faults on the trial. See ruleout.txt. Compiling the private app took 212 s and the expected red run 70 s. The private source was restored. The extra model builders took 1 s to build and 5 s for three passes.

More windows in checks/side-* and windows/side-*. Bothsplit says 55 and 61 mm then one piece instruction. Bothlong says 100 mm for each edge then one same-edge instruction. Inverted reverses the kinds in the file and still puts each with the right instruction. A gone end face and a split get both instructions in the panel. With that longer pair, selecting the only marked row produces “Selected Sketch 3. There is more: select a marked row in the tree to read it”. This is the three-line fallback. It is circular as advice but the selected panel has both. A truly missing edge instead fails the sketch, instructions for the lost curve only, no claim about the unsolved line. On gonesplit.solid, Edit Sketch 3, click (822,615), Replace Reference at (820,615). The other line immediately reports its 61 mm split with the piece instruction. See gone-replace.

## 5. Geometry

The four lines add UnheldWords.splits, a Boolean per rendered sentence from exactly the same grouped list as sentences. Only the app pairs them, to group the instructions. This is display state with no serialization, solving or geometry effect. The engine changes inherited through the merge record finish runs and identify the narrow edge for a failure. No changes since 8a24ac29 to find_with or the stored names, candidate faces, end comparisons or sibling choices it reads. No new N-135 corpus run. The gate compared all 39 bodies with zero skipped or changed.

## 6. The two branches

approx1 passed all 31 tests, including the 92 recorded routes. No discrepancy to adjudicate. The link in the table has no projected sketch line. link.py builds that control from the identical text and Fillet. Select Fillet 1 on link4.solid and type 5.5 instead of 4. It fails on the 5 mm face, volume 20318.584 mm³. The capsule minus two holes is (70 × 24 + π × (12² − 2 × 4²)) × 10 = 20318.583772. The far edge named is Line 2 / top, distinct from the picked Line 1 / top.

To check both at once, side.rs link12 adds a separate 16 mm³ body with Sketch 3 on Mirror 1, projecting the 22 mm segment between two notches as construction. It adds no material to the measured link. On link-notch.solid type 5.5 and edit Sketch 2, dragging the centre (15,24) to (15,15), then Finish. While notched, the fillet has a different, approximate result. With the two complete holes restored it is failed, the original volume is back, and Sketch 3 says the projected edge ends elsewhere, 70 mm now, naming the copy of Mirror 1. On link-restored.solid type 5.5, check the failure and volume first, then repeat the drag out and back in Edit Sketch. Both marks disappear at (15,24) and return at (15,15).

Each settled selected bar names each once. The Finish receipt can leave room for only the failure and “There is more”. The full named failure arrives with exact history. In the fixed-height failure readout scroll over the words to see “Type a smaller radius” (scroll/first/03pic.png). The selected sketch notice itself fits. Undo, Redo, reopen and resave match. See checks/link4-scan, edit2, link-restored-scan, relink and link-reopen (.txt) and their corresponding frames. The saved file hash begins 569a1057 for all final paths.

## 7. Three known problems

open-issues.py and verify.txt on trial and frozen v0.34.4 reproduce all three.

* HoleEdges-Gone.solid, Front, select Hole 1. Both “Pick two edges again” and “Press Use Pick, then click the new flat face” appear. Use Pick and (610,444) fix X/Y and remove both ties, including the surviving 20 mm. Volume 78963.274. Undo restores both names and Redo drops them again. A wording qualification to “Use X and Y, From two edges, keeps them” — pressing those two controls alone does not retain any ties. It asks for two new picks. Click (466,610) then (350,420) to restore the offsets, Line 5 replacing the missing Line 1, with Line 4 selected again.
* In the four named feature kinds across five failure cases, 20 panels repeat Press Use Pick. Ten of them repeat Shift-click too. Their reason is single.
* driven-0.solid, move Sketch 2's opening to y=0, replace the line in Sketch 5 on the coincident projection. Saved start / Line 1 becomes Line 1 / end and the new name is acknowledged. Extrude 5 remains 18000 mm³.

## 8. Extra case

badmixed.solid adds a failed all-edges 8 mm Fillet to the driven body in the mixed sketch case. Select Fillet 1 and then Sketch 3. The 3 mm face cannot take two 8 mm rounds. The 3600 mm³ body survives, with both distinct sketch instructions and the failure in the status. See windows/side-badmixed/first/03pic.png. The extra check against area × depth on selecting a sketch is what exposed the transient number above.

## Runs on the trial, PST 13 December into 14 December

All cargo invocations and scripts inherited both four-thread limits and offline mode. Elapsed seconds from date, with commands in run.sh and stamps in time1.txt, time2.txt and private-times.txt.

* Release app and remote client 5 s. All engine, model and app test binaries built with --no-run in 25 s. 134 executables. Pre-existing unused field binding warning in field_numbers.rs:63.
* Four model suites passed in 414 s. finish_edges 4, lasting_faces 11, refgone 32, refsay 1. See model.txt and the two regenerated outputs.
* Volume gate 39/39 in 123 s. approx1 31/31 in 212 s.
* 134 hidden remote window launches through scroll.py, each quit and confirmed absent by pgrep. See confirm.txt.
* health_table 43/43 in 4061 s. The four caught panics in health.txt are expected negative controls in two passing notice tests (notices.rs lines 258 and 286). The two mixed cases pass on the trial. Across the 24 promise outputs, 10,282 states, 8,160 made, 2,122 not made by the generator, 113,652 actions and zero faults.
* Other app filters passed 112/112 in 197 s. patterns 68, promises 10, bar_fit 11, temp_places 7, seam 4, clocks 2, demo_lines 2, sources 2.
* Engine whole passed 459/459 in 354 s. No test on the trial failed or was ignored within the filters.
* tools/gate/demos.sh passed v0.11, v0.32 and v0.34, 3/3 in 105 s. Private copies pointed to the trial binaries. The only edits to the demo scripts were substituting a private data folder for unset SOLID_DATA_DIR in v0.11 and v0.32. v0.34 unchanged. The wrappers retained launch logs and checked pgrep before the gate discarded its successful cases. Verified remote quit for 6 + 4 + 11 demo windows. Including the direct launches, 155/155 exited and were confirmed gone. See demo/records, confirm.txt and verification.txt.

## Limits and disposition

No required probe omitted in 1–4 or 6–8. In 5 I did not repeat the conditional corpus scan for the reason above. No whole app or model run, no other demos. All results and the private mutation are separate from the trial. On the trial there is no red test, no observed loss of work or wrong final part attributable to the merge, and no new change found in how references are resolved. The inherited transient wrong area is the reason for the verdict. The Hole can still lose ties via Use Pick as recorded. Final check 00:49 PST 14 December. Clean trial/refsay1 at caf460613fded1c17bec5ec8144704b40a2c2008. No commit. No review window, test or job left running.
