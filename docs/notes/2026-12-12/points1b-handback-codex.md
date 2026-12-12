# `points1b` (a fresh Codex engineer, `gpt-6.3-astra`), 2026-12-12: both corner checks are held by a near-tangent arc; the Hole path does not reproduce; tests only

The engineer's final message, word for word, as its run ended at 11:51, and below it its
`report.md` whole. Started at 11:22 on `points1b-codex-prompt.txt`. Head `ec5daf3d`
(`7e69f15c` item 1, `ec5daf3d` item 2; two test files, no production line). Its review is
review AO's (Opus), on a trial merge of `main` and this head; decision N-230.

---

**Ready for review.** `points1b` is clean at `ec5daf3d`. Both commits are tests only. All 20 hidden windows exited cleanly. Nothing remains running.

**Item 1 — `7e69f15c`.** All 36 straight-line poses agreed with both checks removed. The join measures the actual span first.

| Target motion | Size kept |
|---|---|
| Across | Horizontal |
| Along | Length |
| Fixed | Neither |

`joined_span` holds these results. A nearly tangent arc exposed both checks.

- Removing the first check fails `tangent_refuses_join`. A 0.000649 mm move wrongly commits the join.
- Removing the second fails `tangent_refuses_only_length`. Adding length increases movement from 0.000433 to 0.000585 mm. The reopened extrusion matched 1527.056893 mm³.

The unjoined Escape fallback can still move the arc corner.

**Item 2 — `ec5daf3d`.** No reproduction. From fixed (−30,−20), enter `36.0555 33.69`, then Hole. The hidden window said “Created Hole 1: at the point of sketch 1. The length and angle follow from the join and were not added”.

Hole closes the editor before checking fields. Selecting a dimension already ends Line. The queued command receives the worker’s draft and creates its own receipt. All 248 exit cells passed. Dropping replayed omissions failed six. `hole_and_dimension_blur` also passed.

| Run | Passed | Real/user/sys seconds |
|---|---:|---|
| Tools | 212 | 94.97/179.79/14.34 |
| UI | 12 | 11.05/12.17/0.57 |
| Seam | 4 | 0.54/0.09/0.10 |
| Sources | 8 | 0.80/0.08/0.12 |
| Files | 10 | 14.88/17.09/0.24 |
| App | 1089 | 940.91/4595.15/208.91 |

**Changelog:** Remove “Not yet checked”. Suggested wording and complete evidence are in [report.md](/private/tmp/claude-501/s/283008210176/scratchpad/codex/points1b/report.md).

No status-table path changed. Skipped `health_table`, `orders`, `meanings`, four ignored tests, full model/engine, demos, volumes, kernel and release checks.

---

# points1b hand-back for review AO

Local branch `points1b` from `b68dc9da`, head `ec5daf3d32945d870fac5019220b556b41373e27`. Item 1 is `7e69f15c` and item 2 is `ec5daf3d`. Both commits are tests only. No production path changed, including the fields, worker, deferred input, receipts, status or any code exercised by the three status tables.

## D — both corner checks matter

Before adding tests I instrumented the actual insertion trials and ran the Line tool. `slides` and `slides-off` record every trial and final document with both checks on and both bypassed. `trials.tsv` puts every point by ID beside the freedom counts, with one row per pose and setting. `figures` gives the summary. The 216 trials per setting (cue and act) agreed exactly. No point moved. Each row below covers both signs of 0.00049 mm at 3, 30 and 300 mm. The counts show remaining freedoms after the joint, the length trial and the direction trial. A declined length is absent from the direction trial.

| Target motion | Open | Closed | What stayed |
| --- | --- | --- | --- |
| Across | 1 → 1 → 0 | 3 → 3 → 2 | Horizontal |
| Along | 1 → 0 → 0 | 3 → 2 → 2 | Length at the actual span |
| Fixed | 0 → 0 → 0 | 2 → 2 → 2 | Neither |

`prepare_typed_join` measures the snapped span with `hypot` before trial. At perpendicular contact the length removes no freedom, so `choose_sizes` classifies it as implied before calling the per-size check. `joined_span` reopens all 36 cases and checks all points, sizes and omission wording. The 18 closed extrusions at 10 mm matched span² × 10 / 4 (22.5, 2250 and 225000 mm³). On the hidden window, `30.00049 0` from (10,10) joined (40,10), closed, and said “The length follows from the join and was not added”. `slideSlide.solid` saved Horizontal alone on that side.

The decisive cases use a near tangent. From fixed (18,26) take Arc to (30,30) through (30−d,10+3d), d = (20+bump)/√10, then click (60,30) and type `4.00049 270` to fixed (60,26). For the closed case a single existing Line links the two fixed points. See `BOTH_ON=1`, `NO_FIRST=1`, `NO_SECOND=1` for measured poses.

| Radial bump in mm | Arc end moved at joint | With 4 mm | Result |
| --- | --- | --- | --- |
| 0.00005 | 0.00021649 | 0.00029270 | Both sizes held |
| 0.00010 | 0.00043297 | 0.00058537 | Vertical only, despite freedom 3 → 2 with length |
| 0.00015 | 0.00064944 | No trial | Join declined |

- `tangent_refuses_join` holds the first check. Returning None restores the draft, so the probe sees no revision change. The small-sketch cue offers no join and Return places the end where typed in the ongoing draft. Escape saves the unjoined 4.00049 mm leg. The separate unjoined Escape solve still infers Tangent and moves the arc end to (29.999345,30.000165), outside the joined-side check. This is an existing limit, unchanged here. Removing only the first check wrongly ended the Line with “Joined at (60, 26)” and both sizes refused (`out-first`).
- `tangent_refuses_only_length` holds the second. Both open and closed receipts say “The length could not be held with the join and was not added”. Every reopened point including the arc centre moved less than 0.0005 mm. The drawing kept Vertical and no Length. Rectangle plus sector minus triangle at the solved tangent point, times 10, gave 1527.056893284174 mm³ against exact 1527.0568932790275. Removing only the filter stored 4 mm, moved the corner and lost the sentence (`out-second`). Using the requested length in place of the measured span failed `joined_span` and `tangent_refuses_only_length` (`out-actual`).

## Hole and the worker

No reproduction. On Front with a fixed point at (−30,−20) and a separate hole point, start Line at the fixed point and Return on `36.0555 33.69` to the origin. With two and 64 circles, each of Hole, Rib, Sweep, Finish Sketch and Coincident said the omissions once. With a block, even after the exact answer, “Created Hole 1: at the point of sketch 1. The length and angle follow from the join and were not added”. Volume 168803.65 mm³ against 130 × 130 × 10 − π × 2.5² × 10 = 168803.650459 mm³. Without a body, the same note followed “Select the sketch and the part to drill (Shift-click the part), then press Hole”.

I also pressed Diameter 1 after the join, changed 2 to 2.5 and tried all five commands. Selecting the label switches Line to Pick and discards the draft. No command had a chain to commit. The two saved Hole cases in `verify.txt` have diameter 2, one new line and one note, versus diameter 2.5, no new line and no note. `win.txt`, `inspect.txt`, `verify.txt` and `stock.txt` cover all 20 hidden launches, each quit by the remote with exit 0 and absence checked by PID using pgrep.

- At 64 curves or constraints a changed dimension or round measure can hold input. A blur in `apply_action_batch` precedes toolbar dispatch. The queued press or command therefore precedes any receipt. Hole alone finishes the chain before the later `commit_fields(None)`. `finish_sketch` takes the editor, `document_changed` rebuilds the selected sketch's fields without dimension bindings, and dispatch has dismissed the driving inspector. No field left there can start that worker. Sweep and Rib check fields before preparing the chain. Finish Sketch incorporates the receipt directly. Coincident may submit the drawing itself and the worker returns its complete words.
- `joined_receipts_by_exit` passed 248 cells. Commands in the worker cases queue during the join. Other exits check the actual drawing answer. Replay gets the returned draft and makes its own receipt. No omissions wait in State, Drawing or App. Deliberately dropping the note only for replayed Hole failed six worker cells on the sentence (`out-replay`, origin and part × three nonempty omissions). `hole_and_dimension_blur` checks the actual button batch, dimension worker submission, closed editor fields, receipt and reopened geometry. Removing the switch to Pick failed it on a still-live draft (`out-pick`). No production repair was needed.

## Changelog

The “Not yet checked” line can go. Suggested wording for the existing behaviour follows.

Type `36.0555 33.69` from a fixed point at (−30,−20) to the origin. If you press Hole with another point available to drill, the reply says “The length and angle follow from the join and were not added”, even in a large sketch. If keeping a joined side’s length would move an earlier corner enough to show at three decimal places, Line leaves out that length and tells you why.


## Final runs on ec5daf3d

All six commands exited 0. Release, offline, four build jobs and four test threads. Times below are seconds from `/usr/bin/time -p`. See `runs.txt` and the six individual transcripts. Started 11:33:18 PST, finished 11:51:02 PST on December 12 by `date`.

| Run | Passed | Real | User | System |
| --- | ---: | ---: | ---: | ---: |
| sketch_tools:: | 212 | 94.97 | 179.79 | 14.34 |
| sketch_ui:: | 12 | 11.05 | 12.17 | 0.57 |
| tests::seam | 4 | 0.54 | 0.09 | 0.10 |
| tests::sources | 8 | 0.80 | 0.08 | 0.12 |
| opens_as_main and sketch_file_roundtrip | 3 + 7 | 14.88 | 17.09 | 0.24 |
| App except three status modules | 1082 + 2 + 5 = 1089 | 940.91 | 4595.15 | 208.91 |

Skipped 70 tests in `refresh::tests::{health_table,orders,meanings}`. Four app tests ignored by the suite. Did not run the full model or engine suites, demo scripts, volume gate, kernel or release checks. The hidden window covered the 30 mm slide, not the arc perturbations or the rest of the slide matrix. Worker ordering and the part-corner matrix were exercised through the window handlers in tests. No pending runs, no app left running, working tree clean.
