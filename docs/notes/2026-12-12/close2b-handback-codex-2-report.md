# close2 second round · N-213 · 2026-12-12

Local branch `close2`. The repair and cells are `4d726a75`. The changelog limit is `f74c5e89`. A source guard correction brings the final head to `6d67e9809d1a3f12439808689d0db4c101b61a29`. The repair needs AM's independent read before merge. All evidence for this round is in `r2/` beside this file.

## Why the earlier answer was wrong

I reproduced 33 false trades of 216 and eight Line-tool variants on `e6ac7fb8` before changing it. The previous tests held the costs and the short-link examples but missed the dilution when many points move together. The independent displacements could cancel on projection. At 13 and 21 corners a return the tool claimed was held actually changed by 0.06351 mm when dragged (`e6-tool.lines`). A small change after cancellation was insufficient evidence to discard a dimension.

## What changed

Each probe starts from the accepted trial without the typed length. It drags one free point in positive x or positive y. The step remains 16 × sqrt(2 L × 0.000001) mm. A change over 0.000001 mm or a failed drag declines the trade. The new `SketchGeometry::probe_points` uses the same drag and verification as inspection and skips redundancy diagnostics. It returns only positions. No displaced seed, refined solve or half-step retry remains. The existing zero-freedom and independent two-translation shortcuts remain.

The app walks the chain's curves, their points and the trial relations using the engine's exhaustive `Constraint::operands`. Each relation connects every non-anchor operand. Explicit fixed points, the origin and part holds break a path. Curves have their own identities so that a free radius can still carry a relation past a fixed centre. The walk does not treat points that merely look determined as anchors. Only the intersection with the solver's free points is dragged, in sketch order.

Two drags per point are sufficient on all of AM's probes below. They allow 32 connected free points in 64 drag queries. If more would be needed the check makes zero queries, leaves the typed length in the file and reports “was not squared”. This is the sole intended difference from `b7aad797`. It can decline a true trade. The 33-point example did so. The 32-point control took the trade. No AM example differed. The limit applies to the check alone. Trial solves and other work in the close still run, and the cost of an individual solve can increase with the whole sketch.

## The runs that decided two versus four

The private tree came from git archive and had its own target. I copied AM's sources and appended the probes there. I ran two drags against AM's four-drag `b7aad797` records, first on the candidate (`two-*`) and again from the final head (`final-*`). Production sources were the branch's. The independent drag and changed-dimension checks were AM's. The fourth read used the b7 instrument, which appends a dash because the displaced pose is absent.

| AM cases | b7aad797 | Two drags on 6d67e980 |
|---|---|---|
| Grid | 32,764 closes, 3,960 trades, 0 false, 0 moved unsaid | All 32,764 lines identical |
| Angles | 272 of 272, 1,360 rectangles of 1,912 after the edit | Same |
| Side cases | 540, 0 false, 0 true refused | 540 identical lines |
| Tiny rounds | 96 including 72 true trades and 24 controls | All 96 recorded verdicts identical |
| Body on the trial | 216 refused, 216 can change | 216 identical lines |
| Reversed tool layout | 72 no trade | 72 identical lines |
| Staircase through Line | 48 no trade | 48 identical lines, including 13 and 21 corners |

The grid kept 31,188 agreements, 1,576 differences with a receipt and 1,016 cues followed by a refusal to square. See `final-check.txt`, `final-ram_grid.time`, `final-ram3_angle_cells.time` and `final-ram3_side.time`. The fourth-read rows compare the full saved output lines. The tiny-round comparison strips the receipt as AM's record does. The new direct test independently drags a far point 0.5 mm before judging each refusal. The tool test reads the actual saved lengths and closing relation after reopening.

## Counts and CPU

The counter for drag queries also sees Cartesian solves, which can avoid the platform's counted solve. Both counts are tested. The old count expectations are the whole-commit platform calls on `e6ac7fb8`. Each new count is constant beside 5, 21 and 63 curves.

| Chain | Old calls | New calls | Drag queries |
|---|---:|---:|---:|
| Tied to arc | 45 | 57 | 14 |
| Untied beside arcs | 12 | 18 | 8 |
| Tied to line | 39 | 49 | 12 |
| Untied beside lines | 10 | 8 | 8 |

Thread CPU of `Drawing::commit` on Return, seconds, single test thread, final sources. The first two columns use AM's third-read harness, including the test replay, extended to the untied arc start. The last two use the count cells with typed headings and the harness-only replay disabled. “Origin” is tied to the origin. “Curve” starts on the middle curve. See `cpu.txt`.

| Curves | AM origin | AM untied | Curve | Untied |
|---|---:|---:|---:|---:|
| 63 arcs | 0.176 | 0.402 | 1.037415 | 0.363684 |
| 21 arcs | 0.009 | 0.018 | 0.049696 | 0.016623 |
| 63 lines | 0.005 | 0.006 | 0.035748 | 0.005657 |
| 100 lines | 0.012 | 0.016 | 0.066683 | 0.014272 |

The component table uses the typed count harness with a separate arc so the platform counter sees the general solver in every row.

| Connected free points | Drag queries | Total platform calls | Thread CPU seconds |
|---:|---:|---:|---:|
| 4 | 8 | 18 | 0.000225 |
| 8 | 16 | 26 | 0.000442 |
| 16 | 32 | 42 | 0.001171 |
| 32 | 64 | 74 | 0.005241 |
| 33 | 0 | 10 | 0.000543 |

## Faults restored in the private copy

Each failed on content with exit 101. The first launch of the replay helper stopped before testing because its shell loop overwrote the fault name. I made that variable local and ran the complete set. The copy was restored between replays.

- `out-loop.txt` — The old all-point loop failed both counts. Five tied arcs took 119 platform calls and 63 took 815, against 57.
- `out-pose.txt` — The previous pose and engine query failed 33 of 216 direct cases and eight of 48 tool cases, the 13 and 21 corner chains from the origin, both exits, with and without the three unrelated lines.
- `out-anchor.txt` — Allowing anchors to join made the true trade beside a fixed joint say “was not squared”. The common-anchor and origin tests also failed.
- `out-relation.txt` — Omitting Parallel disconnected arms 0 and 1 in its present-relation row. The table tests 22 multi-operand forms including both DistanceToRound origins, with and without the relation, on verified poses.
- `out-budget.txt` — Without the bound the 33-point case dropped Line 31's 30 mm length.
- `out-always.txt` — Unconditional true failed the free-neighbour and exact-contact cells on first-edit geometry.
- `out-diagnose.txt` — Restoring inspection diagnostics failed the engine test at three calls against one. The test also checks the returned motion, residual, equality with the inspector and unchanged subsequent inspection.


## Source guard and final runs

The first app run on `f74c5e89` failed after 835 s, 1,050 passed, one failed, two ignored, 65 filtered in the first binary. The guard `tests::sources::the_walk_reads_every_folder_of_tests` reserves the spelling `.operands` for selection code. `trade_component.rs` used that spelling to query a sketch relation. I postponed the rest of the runs and qualified the same query as `Constraint::operands(relation)` in `6d67e980`. No guard or expectation was relaxed. The guard and both component tests passed together in 4 s. I repeated the probes, timings, sketch-tools and the specified app run on the corrected head. The failed head's output remains in `r2/f74c5e89/`.

Final runs on `6d67e980`, 2026-12-12 PST, offline release, four build jobs and four test threads, one heavy run at a time. The app ran in the foreground under `/usr/bin/time -p`. The per-run `.time` files record the exact command, head where run in the worktree, start and finish from date, wall seconds and result. The comparison and CPU harnesses ran on copies of the final sources in the private archive.

| Run | Start–end | Wall seconds | Result |
|---|---|---:|---|
| Fourth-read probes | 08:36:00–08:36:09 | 9 | 3 tests, all matched |
| Grid, angles, side, tiny | 08:36:09–08:36:20 | 11 | 4 tests, all matched |
| CPU | 08:36:20–08:36:29 | 9 | 3 serial tests passed |
| sketch_tools:: | 08:36:29–08:37:55 | 86 | 191 passed including 34 close tests |
| App with N-211 skips | 08:37:55–08:52:04 | 849 | 1,058 passed, 0 failed, 4 ignored, 65 filtered |
| Engine | 08:52:04–08:57:47 | 343 | 452 passed, 0 failed, 0 ignored |
| Model files | 08:57:47–08:58:00 | 13 | opens_as_main 3 and sketch_file_roundtrip 7 passed |
| Build app and client | 08:58:00–08:58:01 | 1 | passed |
| Demo gate | 08:58:01–09:09:06 | 665 | 34 passed by demo_verdict, 0 failed |
| Hidden release windows | 09:09:06–09:09:38 | 32 | 20 scripts and Arc 32, all 21 saves byte-identical to b7aad797 |

The app's timing was real 848.94 s, user 4087.60 s, sys 177.73 s. The three modules omitted as instructed were `refresh::tests::health_table`, `refresh::tests::orders` and `refresh::tests::meanings`. They passed in the earlier 1,116-test run on `e6ac7fb8`. No ignored timing or differential demo tests, whole workspace, whole model or volume gate this round. No requested check remains unrun.

Arc 32 on a copy of the 63-arc file said “Outline added: 2 horizontal, 2 vertical, 1 coincident, 2 length dimension. The length of Line 3, 30 mm, follows from the close and was not added”. The saved file held PointOn at Arc 32, Horizontal 64 and 66, Vertical 65 and 67, Length 64 = 30 and Length 65 = 40. The UI thread still spent 1.035 s across Return (0.110 to 1.145), compared with about 33 s in AM's third read. The last ready frame was 622 ms old before and 1,717 ms old after. See `windows/close-arcs63.txt` and `windows/close-arcs63/close.png`. The driver quit only through the remote and confirmed all 21 exits with pgrep. The worktree is clean. No process from the runs remains. Nothing was pushed.

**Hand-back.** Ready for AM's independent read. The safe decline over 32 connected free points is documented. The close can still take visible time on a large sketch below the worker threshold. The existing cue limit remains.
