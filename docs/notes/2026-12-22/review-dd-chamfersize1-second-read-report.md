# Review DD, the second read: `chamfersize1` round 9 (`566c0563`) on the trial `dfa8c3d7` against `main` `cac12ebf`. The reviewer's report (Codex), 2026-12-22

Saved by the architect at 06:52, verbatim from its `read2/report.md` (review DD in its own Codex session,
sandbox on, 06:25 to 06:51; its last message is the same text). Its tables and saved parts are in
`review-dd-chamfersize1-second-read-evidence/` beside this note. The message it worked from is
`review-dd-chamfersize1-second-read-message.md`.

---

Not clean

**Hold the merge.** I found three problems reachable with app commands. All three survived saving, reopening with named picks and rebuilding history (`warm.tsv`). I found no fitting Chamfer that failed where `main` built it.

1. **Drilling a distant Hole first changes the bevel and puts the truth outside the figure.** Extrude (−1,0), (1,0), (11,10), (11,30), (−11,30), (−11,10) by 12. Drill Ø4 through at (0,20) and Chamfer the 2 mm top edge at (0,0,12), Size 4. Link 2 gives **6552.291 ± 19.714 mm³**, written about 6600. Chamfer first and drill last gives **6531.870 exact**. At depth y into the bevel the width is 2+2y. Integrating (2+2y)(4−y) from 0 to 4 removes 37⅓ from 6720−48π. The exact top rail reaches x = ±5. The triangle cut ends at ±1 and leaves the original corners. The whole-run check misses the ends. The composite finish check in `exact/acceptance.rs:79` allows only 32, rejecting the correct cut. The trial then understates the error. Main already misses at 6553.239 ± 16.156. In `follow.tsv`, 39 of 43 link 2 and all 18 plain triangle results miss this section integral. Four Hole-first misses have exact reverse-order controls. See `S-named-S-order-1-2-4.solid.unchecked` and `S-named-S-order-2-2-4.solid.unchecked`.
2. **Link 3 checks the seed before placement.** Loft centred XZ rectangles 16×8 and 30×15 at y = 0 and 40. Fillet the bottom +Z edge by 2, Chamfer its +X arc at 1.99, set all three position fields to 100000 and pattern twice along X, spacing 60. Main refuses the stored pick. Trial history succeeds with **118 zero-area triangles out of 640**, 28 edges used more than twice and eight with unbalanced directions in the displayed f32 mesh. The figure 21618.367 ± 196.824 covers 21604.846. The local check in `exact.rs` precedes Placed and Pattern in `mesh_engine.rs`. The final triangles fail the very first degeneracy rule in `exact/acceptance.rs`. At Size 1 link 2 loses 216 of 1072 triangles the same way. See `S-named-S-move-seed-1.99-1.solid.unchecked`, `extra.tsv` and `surfaces.tsv`. No window was used.
3. **A fitting cut gets a wrong exact volume.** Extrude (0,0), (20,0), (21.478,0.256), (21.478,10), (0,10) by 200. Chamfer the upright at (20,0) by 1.5. Width w = 1.50000666665. Trial **42879.757** with doubt below 0.000000001 against **42879.763** by hand. The lost sliver accounts for the full difference, 100 × (10−0.256) × 1.478 × (1−1.5/w) = 0.00640068. The mesh skips the original corner between the new rail and the next side. In `width3.tsv`, 35 of 109 fitting exact cuts miss by over 0.001, excluding repeats. See `S-named-S-tall-170.17-false-1.5.solid.unchecked`.

## N-670

- **Width.** I used a 1.5 mm segment at 180°−a to the first line, followed by a line or a radius 5 quarter-circle. All ten 1.6 mm refusals named 1.5 correctly. The engineer’s literal 0.75 by 1.299 segment is 1.49996699964. Both edges say 1.499967 at Size 1.6.
- **Turn.** At 1.49 all ten build exact. At 1.50001 both 60° cases still build exact and both 100° cases take link 2 despite the shortage. Both 120° cases give a triangle error, 150° and 170° give FinishWidth. All ten refuse at 1.5001. The transition follows Size with a small inconsistent band. Main still builds all eight obtuse cases at 1.6. Its 120° setback is 0.924.
- **Equality.** At 1.5 all ten are exact and match stock minus 5 S² sin(a) for height 10. At 100°, 120°, 150°, 170° the straight cases give 2013.044, 2060.386, 2119.407, 2143.844. Both literal edges build at the measured and printed widths. Just below, at 1.49996, the second gives 2064.503 against 2064.504.
- **History.** All ten omitted the refused Chamfer, retained the exact stock and drilled the later Ø2 through Hole. At 120° that takes 2070.129 to 2038.713, a loss of 10π.
- **Acute.** Main fails at 60° straight, Size 1.5. Trial gives 1920.128607 exact as calculated. See `width2.tsv`, `width3.tsv`, `history.tsv`, `clean.tsv` and `printed.tsv`.

## Nine checks

1. **Replay.** All 36 circular drafts built. Main was exact under its old law. Trial had 22 exact and 14 link 2, zero retained rim samples and maximum error 2.28% of doubt. The away row at 5.9994 gives 1630.945 ± 475.730 against 1640.752. Its words identify the failed triangle check and the cut at Size on the exact stock. The three prior saved away parts reopened. See `circle.tsv`.
2. **Real ends.** `class.tsv` pairs bodies, figures and words. I reached Ready, FinishWidth, all three Size refusals, a kernel blend refusal, General, Triangles, Finish, Explained and CurvedRibContact. Varying reached link 3, curved and rail reached link 2. The rail used a hand-made STEP spline. Mesh-only was an engine control. The Finish and blend cases exposed finding 1. I did not reach cancellation, TriangleBudget, Volume, bare Shell, panic, timeout, watchdog, stuck or Unsupported(None) with real Chamfer commands. A detailed Shell refusal maps to Explained. I did not induce resource exhaustion or count forced ends as real documents.
3. **Link 3.** All twelve specified rows failed on both trees with “The edge is no longer at the stored point. Pick it again.” All twenty alternatives at scales 1.8 and 0.52 built exact on main and through link 3 within doubt on trial. Finding 2 limits the hold after placement.
4. **Gap hunt.** In `hunt2.tsv` the other 180 rows covered six lofts, two Fillet directions, five near-fit Sizes and three placements. Both failed 97, trial alone built eight, both built 75. All trial attempts met the varying-angle refusal. I also cut toward the opposite Fillet on 126 rows in `opposite.tsv`. Trial built 116 exact and ten link 2, all covered. No General or Explained gap found. The run references use integrated normal sections with end corrections.
5. **Later features.** In `ends2.tsv`, `additional.tsv` and `later.tsv`, the cone Shell gave 12621.154 ± 150.169 against 12639.895, curved Rib 190374.927 ± 259.996 against 190358.459, tiny Hole 7989.974875 against 7989.974867, and a 400 mm circle Pattern 3261.888 ± 951.462 against 3281.504. Link 2 identified the prior exact stock and the respective failure. The rectangular draft stayed on plain triangles with its circular-sketch explanation, 11244.991 ± 9.889 against 11244.942. No false change of cause found.
6. **Shell cache.** On a leaning Loft with 2 mm walls, closed and open, cold and warm, link 2 contributed 23.828 once and link 3 contributed 128.532 once. Placement added zero. The opening band added 193.494 once. Wall and facet terms reconcile to the displayed doubt. The uninstrumented rerun matched all eight. I bounded the convex shell between the cut outer volume less the uncut cavity and the uncut shell, extending the open end by one wall and allowing its cut strip. All four ranges lie inside the figures. See `ledger.tsv` and `bounds.tsv`.
7. **Moved tests.** Offsetting the cone and bevel lines by 1 and summing frusta gives 10483.394709 at c = 0.58. Clipping the wedge by inward unit offsets gives 40 × 2399.400924 − 39 × 2181.014983 = 10916.452608 at c = 1.2. Both builds agree, walls 1. The generated assertions remain. All five thin rows lost mandatory refusal and its sentence on the exact path, including boss, cylinder and revolve. The replacement samples wall thickness and skips distances ≤ 0.15t. Only the two cones took that path, walls 0.5 and 1.
8. **Take-outs.** Each alone went red and was restored. The restored filters all passed. Panic excerpts and run times follow. Full test names and lines are in `panics.tsv`.
9. **Changelog.** The 1640.752 figure and route check out. The top disc has radius 0.0006, diameter **0.0012**. “Only” applies to timed ends of normal fallback, with feature errors, cancellation and mesh-only outside it. The single-precision promise fails after placement. A rejected rolling-ball mesh also need not mean total failure if plain triangles succeed.

## Run record

All starts from `date`, 2026-12-22 PST. Release, offline, four build jobs and test threads, serial Cargo commands. My probes used one test thread and 120 CPU seconds per exact request. M is `reviewSm` cac12ebf, S is `reviewS` dfa8c3d7. Probe entries give start, exit, tests passed and wall seconds. The first width, ends and hunt harnesses failed to compile on private `BuildError.kind`. I corrected them to use the public refusal accessor.

| Probe | M | S |
|---|---|---|
| circle | 06:25:49 0 1 77 | 06:27:08 0 1 97 |
| width | 06:28:48 101 0 1 | 06:28:49 101 0 0 |
| ends | 06:28:49 101 0 1 | 06:28:50 101 0 0 |
| hunt | 06:28:50 101 0 1 | 06:28:51 101 0 0 |
| width2 | 06:29:01 0 1 3 | 06:29:04 0 1 3 |
| ends2 | 06:29:07 0 1 373 | 06:35:20 0 1 199 |
| hunt2 | 06:38:41 0 2 39 | 06:39:20 0 2 18 |
| additional | 06:39:38 0 2 2 | 06:39:40 0 2 2 |
| width3 | 06:39:42 0 1 6 | 06:39:48 0 1 5 |
| later | 06:39:53 0 3 13 | 06:40:06 0 3 14 |
| follow | 06:40:25 0 1 6 | 06:40:31 0 1 12 |
| extra | 06:40:54 0 2 34 | 06:41:28 0 2 7 |
| opposite | 06:44:50 0 1 6 | 06:44:56 0 1 6 |
| warm | 06:47:28 0 1 4 | 06:47:32 0 1 4 |
| clean | 06:47:58 0 2 6 | 06:48:04 0 2 2 |
| printed | 06:48:19 0 1 1 | 06:48:20 0 1 3 |

Every red run exited 101 with 0 passed and 1 failed. T1, T3–T7 use `chamfer_runs.rs`, T2 and N use `mesh_engine.rs`, T8 and L3 use `chamfer_size.rs`. N5 kept the mesh-only exclusion. N5all removed it as well.

| Out | Start | Seconds | Panic |
|---|---|---:|---|
| T1 | 06:45:02 | 11 | 444:5 “48 bad rows” |
| T2 | 06:45:13 | 15 | 1570:9 “the stock is not cut” |
| T3 | 06:45:28 | 8 | 629:5 “4 bad rows” |
| T4 | 06:45:36 | 15 | 506:5 “18 bad rows” |
| T5 | 06:45:51 | 4 | 585:5 “6 bad rows” |
| T6 | 06:45:55 | 5 | 674:41 “size 1: no run in []” |
| T7 | 06:46:00 | 8 | 629:5 “8 bad rows” |
| T8 | 06:46:08 | 5 | 1176:13 “probe (a) expected post-blend rail refusal, got” built as before |
| N1 | 06:46:13 | 4 | 1639:9 “28 of 68 rows” |
| N2 | 06:46:18 | 2 | 1639:9 “8 of 68 rows” |
| N3 | 06:46:20 | 2 | 1639:9 “28 of 68 rows” |
| N4 | 06:46:23 | 5 | 1639:9 “20 of 68 rows” |
| N5 | 06:46:28 | 5 | 1639:9 “6 of 68 rows” |
| L3 | 06:46:33 | 5 | 1244:17 “R=2 S=2: expected main's answer, got” about |
| L3b | 06:46:38 | 2 | chamferabout1.rs:449:41 “Fault 1 must fail under Law A1 on app instead of showing an open mesh” |
| N5all | 06:48:06 | 2 | 1639:9 “8 of 68 rows” |

All other trial runs exited 0 with no failures or ignored tests.

| Run | Start | Passed | Seconds |
|---|---|---:|---:|
| Hand sections | 06:41:35 | 1 | 52 |
| Both shelldrop filters | 06:42:27 | 2 | 143 |
| Engine whole-run and 68-row filters | 06:46:40 | 2 | 3 |
| Engine chamfer_size | 06:46:43 | 12 | 8 |
| Engine chamferabout1 fault_1 | 06:46:51 | 1 | 1 |
| Model chamfer_runs | 06:46:52 | 17 | 36 |
| 68-row filter restored again | 06:48:08 | 1 | 2 |

`runs.tsv` and `commands` index the logs. In paired tables the target is the Size reference even for main, except `circle.tsv` which uses each law. −1 means no fitting reference. Shell targets in `later.tsv` use the uncut cavity, with ranges in `bounds.tsv`.

**Limits.** I omitted seven additional cone Shell variants on trial after the main sweep. I did not test a nonzero Shell placement spread, exhaust all stocks, or run the app, windows, demos, vendor tests, whole crates or the tracked corpus. No sandbox refusal occurred.

`git status --short` was empty in both `reviewS` and `reviewSm`. All temporary edits were restored. Nothing of mine is still running.

