# `closework1`, stage 2 (the build): the engineer's hand-back (Codex), 2026-12-12, head `41d4de34`

Its final message, then its whole report, as they reached the architect at 23:41. The message it answers: `closework1-codex-followup-1.txt` (decision N-262). What followed: decision N-265, review AV (Opus, fresh) when a place is free.

---

**Stage 2 complete. Head `41d4de34` on `closework1`, clean.** [Full report and measurements](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/s2/report.md).

`Drawing::needs_worker` serves `sketch_ui.rs` and `path.rs` before solving. The ruled 14M cutoff and large-sketch floor remain. A 2M minimum covers underestimated setup costs without changing routes.

The test guard counts actual solver calls × `(D³ + 16F³)`, pricing sketch size and connected drags. Ceiling **17,203,200**, 25% above the grid maximum. Forced-window failures were 510.8M, 248.4M and 912.2M for AM’s middle, outline and Equal cases. Worker and window files match byte-for-byte.

The six original tests retain their assertions. Both arc-cost tests, both probe-budget tests and the staircase receive worker results. `joined_budget` waits twice and reads worker probes. Four additional tangent/trial tests needed equivalent handling.

Replay preserves “Solving sketch”, then “The length of Line 3, 30 mm, follows from the close and was not added”, then Circle, Sketch 2 or Escape’s answer. Verified both routes. Removing preservation loses the receipt. The row ending clips at 1320 pixels and fits at 1800. Fitting untouched.

| Extra arcs | Failed trade | Part | Two ties | Three ties |
|---|---:|---:|---:|---:|
| 4 | 0.61 | 1.72 | 7.65 | 10.75 |
| 24 | 21.27 | 82.44 | 96.78 | 106.64 |

CPU ms. Pointer moves deferred solving from eight arcs, zero calls.

Chain-only probing loses 18 mm through radius, construction and Parallel/Equal. Ignoring refusal loses 30 mm. All fault checks failed as intended.

| Passed | Real/user/sys seconds |
|---|---|
| Sketch 254 | 124.89/298.35/19.59 |
| App 1,119 | 1048.66/5473.69/252.11 |
| Demo 1 | 107.22/122.24/6.41 |
| Hidden windows 18 | 28.89/22.91/7.53 |

Skipped requested status modules, four ignored tests, workspace and other demos.
---

# closework1 stage 2, N-262

On bd2fb791. The feature and replay driver from the first stage are removed. The two sites call Drawing::needs_worker. Dimension edits keep the previous floor. The classifier retains the grid's exact sides, attachments, and two cubic terms. The pre-solve walk shares the same graph as the length check. Pending joins and part snaps charge all prior points.

## Extra measurements

Release, same thread CPU clock as the grid. Raw lines in extra.txt and moves.txt. extra.rs is the temporary test, with instrument.rs from stage 1. The timed region is commit with test-only duplicate verification disabled, or prepare_typed_join, on the UI test thread. Part setup uses a real box, its top face, the projected midpoint of a straight edge and a supported sketch. Ties use a single start on two or three crossing lines. The failed trade uses the free 2 mm last step. It and the crossings kept their lengths, the supported rectangle gave way. Sizes below are extra disjoint arcs. Times in ms, in parentheses platform solve counts.

|Arcs|Failed trade|Supported|Two ties|Three ties|Join preview before change|
|---|---|---|---|---|---|
|0|.718 (13)|.588 (45)|7.040 (52)|9.059 (55)|.115 (6)|
|4|.607 (13)|1.716 (46)|7.647 (52)|10.751 (55)|.218 (8)|
|8|1.396 (13)|5.008 (46)|11.741 (52)|15.391 (55)|.595 (8)|
|16|6.530 (13)|27.708 (46)|35.874 (52)|41.254 (55)|3.367 (8)|
|24|21.267 (13)|82.440 (46)|96.780 (52)|106.643 (55)|10.183 (8)|

At zero extra arcs, rates for failed trade, supported snap, two ties, preview were 11.97, 7.36, 8.60, 17.55 ns/unit. Charge at least 2M units for setup (14 ms), which leaves the decision unchanged. No other undercharges above 7 ns/unit. See prices.txt. After routing, pointer.rs measured SketchHover through the widget action handler including cue updates and test replay, first move after discarding the join cache and second move to the same typed end. Excludes drawing frames and remote events. For 0, 4, 8, 16, 24 arcs respectively, first move .095, .226, .024, .026, .030 ms (7,10,0,0,0 solves), repeat .025, .026, .025, .027, .030 ms (all zero). The last three deferred solving to the act. Retained the test without the clock.

## Test cost

For each normal window commit, count actual platform solves times D³+16F³. Same weight as in the grid, so a solve grows with all independent curves as well as the costlier drags on a large connected component. Count reads do not reset the existing counters. Test-only equivalence replays are inside this span. The largest retained weighted count was 13,762,560, allowing 25% brings this to 17,203,200. Worker threads and deliberate DRAW_HERE references are excluded.

See ../counts.txt. Direct document tests execute expensive commits on a test worker and receive the actual document, drawing, receipt and both counters before asserting. The two arc tests use trading_close, the over-budget and two-drag tests use component_close, the staircase uses draw_steps. joined_budget instead waits for real UI worker signals at both acts and reads the probes returned by that worker. All previous assertions remain.

## Faults put back one at a time

negative.py ran each from a clean head and restored it before the next. All failed on content or counts (without-*.txt), each exit 101.

* Forced window. Middle 71 solves, 510812695 weighted. Outline 76, 248389888. Equal 119, 912219847. All three fail the shared ceiling before the dispatch assertion. The baseline in the same tests deliberately forces DRAW_HERE for a byte comparison. With the route restored the receipt and full document JSON match.
* Revert only the preview site to large. A hover expects deferral at eight background arcs and gets false.
* Skip the drawing message before replay. The tool test gets only Circle's prompt.
* Probe only the chain. Each saved document drops its 18 mm return and the receipt says it follows from the close. These are respectively a fixed centre with a moving radius, a construction line of fixed length, and a run of ten Parallel/Equal links. The far end can slide on a guide. At tangency only a neighbour exposes the second-order change.
* Continue past refused drags. A real 30 mm return now disappears. The independent replay of the exchanged trial finds the outward probe at the coordinate limit is the only drag the engine refuses.

## Real release window

e3d4753d. windows.sh and window.py opened ten private copies on the hidden GPU window, using wait=0 for Return and the next input in held cases. Every quit answered and pgrep found no matching process. See windows.txt (including statuses at each act), check.txt (verify.py, comparison of saved Sketch 1 and uicounts), individual frames and ui.txt. For the 64-curve floor, large.solid is AM Equal plus one construction line.

All showed “Solving sketch”. Across Return and observations, window-thread CPU ms were 22.91 middle, 18.73 outline, 42.97 Equal, 6.77 tied-plain. Each omitted 30 mm and said so (Line 3 except Line 30 on the outline). All presses were observed while still solving. Actual next-row status follows.

> Outline added: 2 horizontal, 2 vertical, 1 coincident, 2 length dimension. The length of Line 3, 30 mm, follows from the close and was not added. Sketch 1: 1 closed outline and 20 paths. Extrude makes a body from it. Selected Sketch 2

The other endings were “Circle: click the centre” and “Pick: click an outline to edit it”. The large case names Line 4 and reports 63 paths and a centreline. Comparisons found identical saved Sketch 1 contents across the four 20-arc runs and across the three 64-curve runs, with one outline and two lengths on its first two sides. The full status is in the accessible label. At 1320 × 820 the next-row frame shows the entire warning and the highlighted second sketch but clips the end of the selection text. Status fitting and refresh.rs are untouched. A queued drawing answer is joined to the resulting command answer at the end of replay, retaining current notices and health only once. Multiple successive solves within one backlog were not covered.

## Follow-up on the wider run

The first sketch run at e3d4753d (logs under e3d4753d/) failed 5 of 254, real/user/sys 121.38/273.53/21.39 s. Trial comparisons for long typed chains, a snap at every corner and the channel staircase made their edits directly on the calling thread. These triggered the count guard. They now run expensive edits and all their original counter modes on the test worker. The tangent arc_trade table tried to read a file before its queued save could start. It now waits for the real worker and takes its probes before saving. These four lie outside the six tests in the stage 1 inventory. Finally, in joined_receipts_by_exit, 8 of 248 cases found a duplicate. Finish had already prefixed the join. Replay now recognizes the existing complete prefix. No change to this last test. All 11 targeted checks passed after these changes (expanded.txt, 55.03/88.21/3.00 s).

## Final verification on 41d4de34aebd2798101dcb20d7c1dd5510f613b3

The fault runs were repeated on this head. All nine negative cells failed on the same counts or contents as above. The duplicate prefix fault was independently present on e3d4753d. See its sketch.txt for the eight Finish failures. All times below in real/user/sys seconds from /usr/bin/time -p, with four Cargo jobs and four test threads, offline release. See releases.sh, sketch.txt, app.txt, build.txt.

* sketch_tools:: (242) and sketch_ui:: (12) together 254 passed, zero failures. 124.89/298.35/19.59.
* App crate, excluding refresh::tests::{health_table,orders,meanings}. 1112 unit tests plus 2 sketch_parity and 5 step_exchange passed. No failures, 70 filtered and 4 ignored. 1048.66/5473.69/252.11.
* Release build app and remote 0.19/0.03/0.05 after the test builds. Existing dead code warning for patterns.rs row_notes. No whole workspace, other demos, or volume suite.
* tools/gate/demos.sh demos/v0.34.sh PASS v0.34, 1 passed, 0 did not, 107.22/122.24/6.41.
* Ten release windows, 21.89/20.80/6.31. AM middle, outline, Equal and tied-plain all said “Solving sketch” then the same receipts as in the preliminary run. Respectively 14.01, 12.73, 33.59, 5.55 ms of UI CPU across Return including sampling. The receipt and held action matched expectations on both routes. The first next-row verification failed on sampling. Its first read after the press already showed both answers. Repeating the same commands (second-row, 0.91/0.30/0.14) did the same. Taking an additional status read immediately after Return (row.py, next-row, 0.99/0.32/0.15) showed Solving sketch both before and after pressing Sketch 2. The verifier then passed. All have identical saved Sketch 1, including the two early answers. The first run is in first-row and windows.txt. Final head frames next-row and wide-row confirm the end of the row receipt clips at 1320 and fits at 1800. The message about the omitted length is fully visible at both widths.
* Five further real pointer windows plus wide-row, 5.10/1.49/0.93. From the origin, type 30 with the pointer diagonal then move level to meet (30,0), shift along the level line, move away then repeat. Extra framing points keep the origin centred. First/second move UI CPU ms from remote uicounts including event processing and sampling at 0,4,8,16,24 arcs respectively 1.370/1.687, 1.667/.931, 1.277/.915, 2.140/1.041, 1.953/.784. The cue switches from “The typed end joins” to “Will try to join” at eight in these rows, matching the widget action test. All 18 hidden runs quit remotely with exit 0 and no matching process. See extra-windows.txt, the per-window texts and PNGs.

## The original six tests

* a_return_from_the_middle_of_arc_32_keeps_the_tie_and_trades_the_third_length and a_trading_close_costs_the_same_number_of_solves_beside_free_curves get the receipt and solver counts from routed trading_close.
* two_drags_per_free_point_up_to_the_budget and over_budget_keeps_the_typed_length_and_says_so get actual probes and the edit from routed component_close.
* the_line_tool_keeps_the_staircase_return_length uses routed draw_steps.
* joined_budget waits at the join and at the close, using the returned worker's probe count for the latter.

No change to the 32-point cap, cancellation or dimension edit routing. Changes are local to closework1. The stage 1 CPU estimate remains empirical on this machine.
