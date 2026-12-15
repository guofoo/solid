# Review BJ of `chainsay1`: the reviewer's report (Codex, gpt-6.3-astra, session 01a27691), 2026-12-14 13:59 to 18:00, trial `aced0cc0`

Saved by the architect from the reviewer's last message and its report file, unchanged. Its scripts, outputs, the part of the fit exception and its two pictures are in `review-bj-evidence/`.

## Last message

Clean by N-101 — review BJ of `chainsay1`, trial `aced0cc0`. No lost work, wrong part or wrong number attributable to the branch.

[Full report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-chainsay1/report.md>)

1. **Original finding reproduced.** The tag said “1 edge, 8 mm in all.” The trial correctly reported 7 edges and 141.115 mm before Return, in the receipt and on the completed row. Fillet yielded 17344.726 mm³, Chamfer 17393.941 mm³. Edges and Use Pick agreed.
2. **Independent geometry.** All 24 finishes checked against saved-body measurements. Exact results agreed with the predicted counts, including multiple picks, two loops, a mirror and two bodies. The actual tangent cutoff is 3°. I tested 0.02°, 1°, 2.95°, 3.05° and 4°.
3. **History.** Changing the earlier radius updated 141.115 to 140.257 mm. Suppression, enabling, insertion, rollback, undo, redo and reopening left no stale settled figure.
4. **Refusal.** Both tools withdrew the junction’s predicted 4 edges and 122.832 mm. Selection, rename, Chamfer and Save during the outstanding build retained their newer messages.
5. **Fit exception.** At 760 points the longer receipt can hide the navigation hint. With three failed rows it displaced one notice that `main` displayed, substituting “There is more.” Receipts remained within three lines.
6. **Put-backs.** All failed on content as expected — 40, 20, 56 and 16 cells respectively.
7. **Tests.** Expected counts and lengths come from hand dimensions. No weakened assertion found in the changed tests.
8. **Changelog.** Qualify the failure wording. An oversized radius edit gives the specific failure on the bar and the unknown-run clause on the row.

| Release run | Passed | Seconds |
|---|---:|---:|
| App | 1,363 | 11,643 |
| Guards | 34 | 75 |
| Model checks | 42 | 537 |
| Engine | 461 | 381 |
| Volumes | 39 | 87 |
| Demos | 34 | 748 |

Four app tests were ignored. No requested category was skipped. The report lists individual probes and limitations.

**Separate `main` fault:** Edges on a permanently approximate body still asks the user to click again when exact geometry arrives. Reproduced on both builds.

All 38 reviewer windows quit and were verified gone. Comparison worktree removed, trial tree clean, nothing left running. No repairs or commits.

## Report

Clean by N-101 — BJ, chainsay1 at 043147d8 on trial aced0cc0. I found no lost work, wrong part or wrong number attributable to this branch.

The bar lost space for other messages. The changelog overstates what it says after failure. Neither changed the part or its numbers. I made no repairs or commits. Evidence paths below are relative to this report.

## 1. The original pick

The engineer’s s11-f2.orig.solid already has Fillet 2. I removed only that last feature from a private copy and reset next_id to 5 (parts/lug.solid). Front, Fit, Fillet, click (830,456), Return. On v0.34.4 I saw “Picked: 1 edge, 8 mm in all” and “Created Fillet 2”. On the trial I saw “Picked: 1 edge, 8 mm. Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all”. The receipt repeated the run after “Created Fillet 2”. The row went from the named pick to the same run at 17344.726 mm³ without another click. Chamfer 1 gave the same run and 17393.941 mm³. Selecting first, Edges adding the other 8 mm end and taking away the first, and Use Pick on the suppressed finish all gave the same final runs and volumes. Edges showed two picks totaling 16 mm on one seven-edge run. Only the picks lit.

See windows/tag-lug, windows/trial-lug-*, windows/instant-*, ui-trial.out and lug.py. Each window has the UI text, captures, command trace, local document and app output.

## 2. Independent counts

I made new profiles in figures.py. The release app test in geometry.rs ran 12 cases with both tools through a private copy of the command and widget code. It recorded the line, receipt, row, worker result and saved parts (geometry.out, parts/). check.rs reopened all 24 on the final display worker and measured distances from original edge midpoints to the nearest sharp segment on the output (gaps.out). Zero means a sharp edge remains there. Infinity means no sharp segment anywhere. No production run lookup enters this measurement.

* Two 54 mm lines and two radius 9 semicircles give 108 + 18π = 164.549 mm. Three picks on the closed top loop gave 4 edges. Picking top and bottom gave 8 and 329.097 mm. Sharp edges disappeared on precisely those loops. From 14717.628 mm³, the independent swept-section calculation gave 14578.788 and 14439.947 for Fillet, 14636.401 and 14555.174 for Chamfer. All four matched. A mirrored half and the same loop with a second body agreed with the single loop. The second body stayed at 2002 mm³. The isolated 18 mm edge had no run sentence and alone lost its sharp edge, at 9071.363 and 9077.814 mm³.
* The cutoff is 3° in vendor/csg_brep_model/src/names.rs, function chain. Two sloping 35 mm rises and a radius 9 semicircle give 70/cos(angle) + 9π. At 0° the exact three-edge result was 98.274 mm and 9003.659 or 9038.200 mm³. At 0.02°, 1° and 2.95° both tools predicted three edges, respectively 98.274, 98.285 and 98.367 mm. All six results were approximate. All three sampled edges lost their sharp outline and neither final message confirmed a run. At 3.05° and 4° both tools made exact single-edge finishes with no run sentence. Only the right straight disappeared. Arc gaps were at most 0.040 mm against at least 1 mm on the finished edge. I used direct measurement here because ideal straight sweeps in figures.txt omit trimming at the ends. For example 3.05° Fillet gave 9841.804316, versus 9839.985505 for that simplified sweep. Both real windows displayed 9841.8 (windows/angle-*).
* My four-way junction was a 74 mm edge split 42 + 32 against a radius 8 foot. Four edges, 124.265 mm before. Both builds refused the corner, only the picked half lost its sharp edge on the approximate body, and no final run stood. See fork in both outputs.

## 3. Changes upstream

windows/history2 and windows/reopen show 141.115 → 140.257 mm when the earlier radius went from 2 to 3. The hand length is 2(10−r + 30−r) + π(r+20). Undo restored 141.115 and Redo restored 140.257. Suppression left a single edge at 17489.203 mm³. Enabling restored 140.257 and 17302.543 mm³. Roll Back showed the earlier feature, Roll Forward restored the correct run, and saving and reopening retained it. In windows/insert2 I rolled back before Fillet 1, finished the 10 mm vertical, and rolled forward. Fillet 1 went from one edge to five, 38 + π + 28 + 20π + 30 = 161.973 mm, at 17352.74 mm³. The row updated and the bar said only “Rolled forward to the whole part”. No stale settled length seen.

A maintenance concern remains. app/src/finish.rs:390–405 guards reads by recipe equality but retains full recipes and meshes. I found no pruning on deletion or in app/src/state.rs:386 clear_builds, which does clear hole_inputs. A failed recipe comparison prevents reuse but does not free the entry. I did not measure memory growth.

## 4. Refusal, failure and later actions

On a copy of chainsay1-branch.solid.unchecked, Front and Fit then (520,450) picked 30 mm. The panel and first receipt gave 4 edges, 122.832 mm. Both tools then removed the figure on the bar and row, kept the creation text once and named the approximate body. Properties showed about 27100 mm³ and the refusal at (0,5,20). See windows/trial-branch-*.

Each windows/during-* intervening.txt shows checking still underway. Selecting Box 1, renaming to Round over, starting Chamfer and saving the named file all kept their newer answer or its proper successor. No old receipt returned. A separate failed row’s notice survived once in windows/marked-trial.

At radius 40 on an existing Fillet 2, the row said the run was unknown while it fails. The bar gave the width and required radius and no run, without the unknown clause. A new oversized command was refused before insertion, leaving no new row. See windows/reopen/oversized.txt and windows/large-new/final.txt. The bar correction in app/src/refresh.rs:1072 only applies to a still-current creation receipt that stated a run.

## 5. Fit exception

I built main 04074c78 separately and compared final GPU frames and UI bounds at 1320, 1000 and 760 by 820. Receipts ended whole within three lines. Other information did lose space. In fit.txt and windows/{main,trial}-{lug,branch}-*, the 381-point navigation hint on main became 151 points for lug Fillet at 760. Refused Chamfer left 284 points at 1000 and no hint at 760. All four ordinary receipts left the whole hint at 1320. The unchanged fit_bar gives the hint remaining space.

Reproduce the more consequential case with parts/stack.solid. Front, Fit, Chamfer, (577,450), Return, wait for the refusal, resize. Compare windows/stack-{main,trial}/760.png. At 760 main shows the failures of Fillets 2, 3 and 4. The trial shows 2 and 3 and substitutes “There is more: select a marked row in the tree to read it” for 4. All three rows remain marked. At 1000 and 1320 the trial shows all three notices. The status heights were 57, 57 and 38 points at increasing widths. This is a visible tradeoff under the existing three-line rule.

## 6. Put-backs

Each started from the unmodified trial sources in an isolated archive with its own target. mutate.py and ruleouts.sh reproduce them. All four returned 101 on content. No wait failures. The mutated files were restored and compared byte for byte.

| Removed | Cells failing of 96 | Rust tests failing of 8 | Seconds | Evidence |
|---|---:|---:|---:|---|
| Before line | 40 | 5 | 95 | before.out, lug reverted to 1 edge, 8 mm in all |
| Receipt run | 20 | 5 | 87 | receipt.out, Created Fillet 2 alone |
| Refresh on answer | 56 | 6 | 109 | refresh.out, missing run or clause |
| N-340 row and receipt correction | 16 | 2 | 110 | unknown.out, 4 edges, 122.832 mm on the refused junction |

## 7. Test inspection

app/src/finish/reach_table.rs uses hand counts and lengths from straight pieces and arc radii and angles, independently formatted. Eight documents × six enumerated routes × two tools. Volumes generally subtract calculated swept areas at their centroids from the measured input. The lug also has an absolute 17344.726 check. The 96 cells do not all assert volume. Every-edge cases, refusal and interacting removals have narrower checks, and triangle Edges stops at the refusal. The table does not compare every picked name or test changed recipes. The two older tests retain their failure, edge identity and volume checks where present. fillet_runs_on now supplies the history answer and checks length as well as owner and both counts. bar_fit strengthens the failed pick prefix. Both replace the failed run with the unknown clause. No weakened assertion found.

## 8. Changelog

The lug, no second click, ordinary single-edge behavior, highlighting limit and insertion example hold. “Nothing says so” means no explicit change warning. The row does give the new run. Narrow the claim that the row and bar both explain an unknown run to creation receipts that previously gave one. A radius edit reports the specific failure instead. Also qualify “words are unchanged” for single picks on approximate bodies, whose row now carries the clause.

## Separate fault on main

windows/mesh-main and windows/mesh-trial, parts/mesh.solid. Properties says revolving a circle uses triangles. Edges on that final body twice said the exact body was still being built and to click again. Same on both builds, outside this repair.

## Release runs

Every command used four build and four test threads, offline. The matching .out and .time files contain command output and date-derived wall seconds.

| Run | Passed or matched | Seconds |
|---|---:|---:|
| App including integration binaries | 1363, 4 ignored | 11643 |
| Source guards | 34 | 75 |
| fillet_runs_on | 2 | 8 |
| refgone | 32 | 485 |
| refsay | 1 | 22 |
| finish_ties | 6 | 6 |
| every_tracked_part_round_trips | 1, 1276 tracked paths | 16 |
| Engine | 461 | 381 |
| volumes.sh | 39 | 87 |
| demos.sh unchanged | 34 | 748 |
| Private geometry probe | 1 covering 24 finishes | 240 |
| Private saved-body measurement | 1 covering 24 results | 24 |

The trial and main builds took 2 and 193 seconds. The first history driver missed the suppressed row’s changed label and the first insertion driver missed the resized edge. Both stopped and quit, then passed with corrected targeting (history2.out, insert2.out). No requested category skipped. I used four tangent ends and a mirror, without separate three-end or pattern cases. I did not force the ignored app tests (three timing checks and the solver replay), a worker timeout, or every possible interleaving. Independent geometry ran in the release widget and display-worker harnesses. The visual checks used hidden real windows.

All 38 windows I launched logged remote quit, exited zero and were absent from pgrep (closed.txt). The gate handled its own windows. The main comparison worktree was removed, trial git status was clean and no review process remained.
