# `closework1`, round 3: the engineer's hand-back (Codex), 2026-12-13, head `27acd8c5`

Its final message, then its whole report, as they reached the architect at 02:02 (the run: 01:00 to 02:02). The message it answers: `closework1-codex-followup-2.txt` (decision N-268). Its extended grid is kept beside this file as `closework1-grid-round3.csv`. What followed: decision N-269, review AV's second read.

---

Committed locally on `closework1` at **`27acd8c5`**. Worktree clean.

**Routing.** The source guard covers 14 call sites. Finish, row, double-click, heading, Hole, picked Hole, Sweep, applied Sweep, Rib, Save, Escape and Coincident use the sketch worker for costly commits. Working-file recovery already runs off-window.

All 120 paired exit cells passed. Forcing the window failed all 120 and AM’s three closes on weighted counts, from 18.35M against the 17.5M ceiling (25% margin).

**Window CPU, milliseconds — head / tag**

| Act | 63 arcs | 90 curves |
|---|---:|---:|
| Finish | 15.64 / 201.96 | 11.40 / 114.52 |
| Row | 15.90 / 184.29 | 11.06 / 97.77 |
| Hole | 15.22 / 198.38 | 9.48 / 116.53 |
| Save | 9.55 / 182.66 | 7.75 / 39.78 |

All nine saved files and final messages matched the tag.

**Measure.** `W = max(2M, forecast calls × adjusted cubic sketch and connected-group cost)`. Threshold 14M, floor 64. Across 1,056 production observations, worst kept **57.82 ms**, cheapest non-floor send **11.94 ms**. All named everyday cells passed.

The refusal table uses injected stale joints. ID exhaustion remains a conflicting early-exit case below 10 ms with zero solves.

Counts cannot detect slower individual solves. No ordinary-scale decisive refused drag found.

| Run | Passed | Real/user/sys seconds |
|---|---:|---|
| Sketch | 265 | 126.78/384.15/38.54 |
| Related | 68 | 91.43/312.37/26.48 |
| App | 1,130 | 1485.85/6216.99/337.54 |
| Demos | 2 | 161.20/136.49/8.82 |

Four ignored. Status tables, other demos, volumes and platform recalibration excluded.

[Report]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/r3/report.md) · [Grid](/private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/r3/grid.csv)
---

# closework1 round 3, N-268

Base 41d4de34. Read review AV and the ruling. Reuse the 627 stage 1 observations. Re-run AV geometry and extend it with Equal and Tangent circles 2 through 12, open exits and everyday drawings on the release test thread. Use thread_cpu_ns, count platform solves. Separate normal commit and test-only duplicate verification.
Sun Dec 13 01:01:35 PST 2026

## Grid and ruling requested

Thread CPU, excluding drawing setup and file IO, in ms. measure2.txt repeats the AV probe with the original release edit and with the test-only extra comparison, recorded separately. The first probe build lacked Clone for Effect, fixed for the temporary instrument. See probe.rs. The 8-circle Equal / 14-arc decline reproduced 85 actual release calls in 43.55 ms and 111 with verification in 56.86 ms. The test guard includes the latter. Fit predicts 136. A new named cell checks its route and refusal.

The trial fit was applied to the original 627 measured rows, the 25 additional stage 2 rows, and 234 new rows including the AV families, 2–12 linked circles each Equal and Tangent with 0, 4, 8, 12, 14, 16, 20 and 24 disjoint arcs and five open controls. Source inputs regenerated on all 575 distinct original fixtures. Repricing in the compiled program and via fit.py agreed on all 627 observations (including repeats). Replaying only the fitted classifier avoids repeating multi-second solves from round 1. Exits measured separately on the actual 100-cell table via instrument.py, exits.txt. Window-only trial was run for every act with the same active chain as in the paired tests. File and receipt checks are outside the CPU interval. The model is the forecast before any trial. The product comparison rule is strict greater-than.

Two instructions conflict on those exits. All 10 three-side open exits on the 63-curve outline cost 4.244–9.442 ms, with 1–2 platform calls. All 10 on the 20-arc background cost 6.309–7.212 ms, with 11–12 platform calls. Independent measurements with the original documents gave 9.766 and 9.141 ms. Both lie below 10 ms and below the 64 floor. Exhausting point IDs to refuse those drafts costs 0.006–0.012 ms across the five backgrounds, with zero solves. Item 1 asks for the worker even on refusal. Item 2b excepts only the old floor. The shared weighted ceiling cannot catch a zero-solve refusal on any finite price. The exit table therefore also counts actual commit entries on the window and requires zero on a worker route. Requested a ruling. With the initial fit the twenty test failed on one actual commit on the window.

## Caller inventory

14 call sites. The source guard compares file, containing function, callee and multiplicity after stripping strings and comments.

* finish_chain is called in State::finish_sketch (Finish, row, heading, after a Hole pick), finish_for_command (Hole, section tools), and working_files::run. The last is already on the working-files worker. On the UI the first two take an already prepared result for expensive paths.
* finish_for_command is called from finish_sketch_for_hole and prepare_feature_sketch. Rib and Sweep allow paths. Extrude, Revolve, cuts and Loft reject a live outline before reaching this commit. The finish after preparing a feature has no draft left. The picked Sweep and the tail of an accepted Hole pick have their own cells.
* save_chain is called from write_document for Save and its destinations. Only a Path with completed sides commits. Save with an unfinished Line leaves it alone.
* commit_path is called twice by finish_chain (Line, Path), by save_chain (Path) and by prepare_path on the sketch worker. On the window only a cheap act actually solves. An expensive act takes its one prepared answer including a refusal, then follows its original policy.
* commit_receipt is called by commit_path, Drawing::commit (worker, typed join trial, tests), and apply_drawing_effect with and without a part pose (direct only). Escape exercises the direct path in the table. The typed join decision is also asked at the pointer with the actual target.

The table spans ten exits, five backgrounds, taken and refused. The older floor is 90 curves with 63 arcs and 27 polyline edges. Every fixture has a free point so Hole reaches the commit. PickedHole enters after the pick has changed the model, without applying the pick twice. Save compares actual file bytes and normalizes only the private file path in its status. The other pairs compare the saved snapshot JSON. User-visible words come from the same act, including refusal. No time assertions.

## Distinguishing the draft from the background

The short cases above are quick controls. A bound based on background alone cannot separate them. The actual work differs on the very same backgrounds. With a single shared vertex on a short unconstrained open path, reserve four calls, as in the 90-curve measurement. The single-curve landing among 20 arcs takes the normal open-path allowance. Both of the cheap accepted controls stay on the window. The 90-curve sketch is always on the worker.

For the paired worker tests I used genuinely expensive three-contact paths on those same five backgrounds. A press on a row also has a double-click variant, so this is now eleven acts. The polyline in the 90 case starts at the review coordinates. The twenty has all twenty radius constraints. Each path touches Arc 1, Arc 2 and Arc 12. The stale-joint refusal seeds a joined size with an out-of-date landing on Arc 3, so that solving it would move the end. It is a constructed draft to reach the same real refusal through each API including Save, not a claim the pointer makes this state. This runs the solver before refusing. The earlier ID-exhaustion fault injection has no solving to price and is not used to establish a time bound. Its raw results remain in exits.txt. No decision to sacrifice either the 100 ms bound or the 10 ms ordinary-work target was needed for the solver grid.

Exploration in chord.txt, stale.txt, tiny.txt. Disjoint conflicting ties alone resulted in a path without automatic relations. The tiny edge did not force refusal either. A stale joined size does. I interrupted the initial right-angle version of the measurement (square-stale.txt) after it spent over eight seconds per stale contact conflict. Diagonal later sides avoid unrelated alignment trials. The full measurement follows in paid.txt. A prior focused run found hole_and_dimension_blur still expected no pending solve for Hole. It now checks the submitted dimension is present only on blur, waits for either answer, and preserves all document and receipt checks. Both that test and joined_receipts_by_exit passed on rerun.

Coincident also ends a Line before entering its picker. It reaches the existing apply_drawing_effect route directly. On the worker that used to stop at the commit and miss the picker. I included that continuation, bringing the generated table to twelve acts. EditRow tests the second click after selection, including the resulting editor. A single row also checks its final highlight. A prepared result belongs only to the act being resumed. The command consumes it once. The act's own text is the synchronous oracle. Hole has a selection prompt and Save puts its destination first on both routes. The post-pick Hole test starts at the tail of an accepted pick with its message, avoiding a second modification to the part.

I tried a stronger guard on the raw family estimate alone in pred.txt. That experiment failed 36 of 259 tests, including tiny sketches and tests that repeat every trial. The route already has a minimum allowance of 2M for small sketches. I am checking measured work against the whole forecast including that minimum, in addition to the hard ceiling. The grid still checks raw call counts separately.

## Fit

grid.csv compiled by fit.py. 1,056 production CPU observations, plus 234 test-verification rows. The product rows include 50 initial short exits, 120 taken and stale-joint exits. The 25 stage 2 observations cover failing trades, fixed part contact, two and three ties, and first pointer move. Repeated moves reusing a cue do no trial and are excluded. paid.txt contains compiled prices for the earlier fixtures and the forced edit measurements across twelve acts. The same preflight runs before either a worker trial or a direct trial. Prices agreed over 809 distinct fixtures in the original and AV sets. For inputs with no trade or join the final code omits an unused graph walk. A pending part target includes its actual fixed edge.

D = max(points + S, curves + S, constraints + 2S), S is prospective sides. T counts curve contacts and part references. A fixed edge contributes one contact and no extra free group. F is min(32, S + old reachable unfixed points) only for a possible trade. A join uses its identified target in the walk, with G the larger of F and the reached count capped at 32, otherwise G = F. For the trade, calls = 14 + 44T + 54 if a circle is touched + 2F. Otherwise 12 + 24T + 16 for a join, or 4 for a short unconstrained open path attached at one vertex. Price per solve is D cubed (quarter for all-line backgrounds, four fifths for a trade on a curved background with contact). For multiple contacts without a trade, allow T + 2 times that price for the conflict diagnosis and retries. Add 16G cubed, reduced to 4G cubed for a free group reached only through points without old constraints. The saturating product has a 2M minimum. Above 14M or at 64 curves or constraints use the worker. Calls made under verification have the same 17.5M hard ceiling, 25 percent above the route to tolerate extra test replays. Also assert actual weight is within forecast including the 2M setup allowance, except the deliberate test mode that tries all directions. That mode still pays the full hard ceiling. The forecast experiment initially failed one test that intentionally measures the extra trials. Focused rerun in lastfocus.txt.

332 production observations stayed. Worst 57.819459 ms beside 27 arcs, 22 forecast and 18 actual. Smallest non-floor send 11.93675 ms with 12 tangent circles and 8 arcs. Zero raw undercounts on retained grid rows, no sub-10 ms measured solver commits sent below the old floor. Maximum 5.651 ns per unit. Verification rows also have neither violation. This does not cover arbitrary early exits such as exhausting IDs before any solve. No general CPU guarantee, no calibration on new platform code. A slower solver per call is invisible to this guard. No designer-scale case found in which the refusal alone determines the outcome. The 100,000,000 mm construction arm is labeled as a mechanism check.

## Rule-outs on 27acd8c5

Ran negative.py and all_negative.py serially from a clean worktree, restoring sources before the next run. Without defer_chain the five tests failed immediately on Finish, from 43,253,760 to 1,780,987,065 weighted. With needs_worker false I caught the panics between cells and propagated the first in each test after the last act. All 120 exits and three AM closes tripped the hard count, minimum 18,350,080 on a refused 20, maximum 1,780,987,065 on the accepted 90. The three AM weights were 408,727,972 / 218,505,472 / 741,120,100. See without-all.txt. 8 failed functions, source test passed. No failure depended on timing.

Adding a stray finish_chain call failed the source guard. Reinstating 41d4de34's route failed the join cue, fixed-edge eight rectangles, free 30 sides and the eight Equal circles. Forty lines is a retention check and stayed direct. Removing the tree continuation lost the highlight (None instead of Some(2)). Removing the Coincident continuation left “Kept as an open path. An outline must be closed to extrude” instead of “Click a point or a curve for the Coincident relation.” See without-source, without-old, without-row and without-coin.

## Hidden release windows and final runs, 27acd8c5

uicounts.cpu_ns delta across the press through the final status. The tag was the frozen v0.34.3 program. Used private copies of AV arcs63-row and comp32-row with the same three sides, a free Hole point for Hole, and three clicked sides with Path for Save. For the join cue used five separate rectangles and a free target point. Each launch hidden, private locks and data, remote quit followed by pgrep. All 18 exits clean. All eight acts on the head showed “Solving sketch”. The five-rectangle cue on both read “Segment 30 mm, horizontal, 1 corner. The typed end joins Point 21, at (-40, -30) and ends the line”. The nine files on the head were byte identical to their tag counterparts. The nine final messages matched after normalizing only the directory of Save. Full words, tag and head milliseconds, byte equality and word equality in compare.txt.
arcs63 finish 201.959833 15.636208 True True Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline
arcs63 row 184.292459 15.90175 True True Kept as an open path. An outline must be closed to extrude. Sketch 1: 64 paths, no closed outline. Selected Sketch 2
arcs63 hole 198.378333 15.215709 True True Select the sketch and the part to drill (Shift-click the part), then press Hole
arcs63 save 182.658 9.553917 True True Saved <file>. Path added: 2 horizontal, 1 vertical, 1 coincident
arcs63 join 3.107834 3.967459 True True Joined at (-40, -30). Segment 30 mm at 0 degrees. Kept as an open path. An outline must be closed to extrude
comp32 finish 114.521666 11.3975 True True Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude
comp32 row 97.771 11.060375 True True Kept as an open path. An outline must be closed to extrude. Sketch 1 has no closed outline to extrude. Selected Sketch 2
comp32 hole 116.533208 9.477541 True True Select the sketch and the part to drill (Shift-click the part), then press Hole
comp32 save 39.782458 7.748042 True True Saved <file>. Path added: 2 horizontal, 1 vertical, 1 coincident

## Test and release commands

All on the clean branch with four cargo jobs and four test threads, release offline. Times in real/user/sys seconds from /usr/bin/time -p. releases.sh, whole.sh, demo.sh and window.sh in this folder record the runs. The release build warns about the unused row_notes method in unchanged patterns.rs.

* sketch  265 / 0 / 0 / 930 (pass, fail, ignored, filtered)   126.78/384.15/38.54
* related  68 / 0 / 0 / 1127 (pass, fail, ignored, filtered)   91.43/312.37/26.48
* build  release app and client   6.56/17.77/0.81
* app  1130 / 0 / 4 / 70 (pass, fail, ignored, filtered)   1485.85/6216.99/337.54
* demos  2 PASS (v0.34, v0.33)   161.20/136.49/8.82
* head-windows  9 clean remote exits   10.08/4.73/2.45
* tag-windows  9 clean remote exits   8.91/3.71/1.40
* without-all  1 / 8 / 0 / 1186 (pass, fail, ignored, filtered)   49.77/152.15/1.77
* without-exits  1 / 5 / 0 / 1189 (pass, fail, ignored, filtered)   9.58/21.04/1.01
* without-old  1 / 4 / 0 / 1190 (pass, fail, ignored, filtered)   16.26/20.13/1.10
* without-coin  0 / 1 / 0 / 1194 (pass, fail, ignored, filtered)   8.64/15.53/1.01
* without-row  0 / 1 / 0 / 1194 (pass, fail, ignored, filtered)   14.77/15.90/0.94
* without-source  0 / 1 / 0 / 1194 (pass, fail, ignored, filtered)   11.08/19.47/0.94

No status tables (health_table, orders, meanings), other demos, volumes or platform remeasurement. No production solver change. The 7 ns calibration remains to be repeated on platform update. One unrelated pre-existing dead-code warning. No work left running.
