# Review DZ's reviewer: the measurement after the join's second read. The finding's rows on the cut `ready23h` (`0f59c2a6`: the joined head of `mitretopo2` with `scalestock1`): the report (Opus), 2026-12-23

Saved by the architect from the reviewer's last message, word for word (review DZ's Opus reviewer, resumed in its session; 2026-12-23 08:13 to 08:17). Its tables and its two probes are beside this file in `review-dz-mitretopo2-join-measure-evidence/`. Decision N-753 is the reading.

---

Repaired on the cut.

**The answer:** with `scalestock1` in, all thirteen triangle rows are inside their own bounds and within their steps. The finding's row (Single, slope 0.05, wall 0.5) now writes 92939.113 at step 0.001, against 92939.1131 by hand.

This is review DZ's measurement on the cut `ready23h` (`.worktrees/new/trialB` at `0f59c2a6`), compared with the joined head (`.worktrees/new/reviewP` at `00765221`). Start 08:13; the tables are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dz/join/cut/`.

## 1. My probe, unchanged, on the cut (82 rows)
- **No row changes its route.** All 82 rows have the same result and the same route on the cut as on the trial.
- **69 rows are identical to the bit** (route, raw figures, shown readings, steps, written figures, sentence). The exact row at slope 0.005 in the list apart is among them and is unchanged.
- **The other 13 are the triangle rows.** On every one of them:
  - Raw figures are the same as on the trial and equal to my hand to 3e-10.
  - The facet term's area move is now +0.0000, where the trial had −0.16 to −5.09.
  - The volume move is now 0, where the trial had −1.92 to −87.95.
  - The claimed errors are now 1.6e-5 to 2.1e-5 for both volume and area, so every figure is written at step 0.001, where the trial wrote at steps 1 to 1000.

| Row | Trial: area move / claimed error; written V (step), A (step), steps off | Cut: area move / claimed error; written V, A (step 0.001), steps off |
|---|---|---|
| Single 0.01, wall 0.05 | −0.1589 / 0.0662; 2350 (10), 93950 (1); 0.20, 0.07 | 0 / 2.06e-5; 2347.998, 93949.925; 0.12, 0.28 |
| Single 0.05, wall 0.05 | −0.7726 / 0.3729; 2300 (100), 93387 (1); 0.34, 0.92 | 0 / 2.04e-5; 2333.948, 93387.924; 0.13, 0.50 |
| Draft 0.25, wall 0.05 | −3.2707 / 2.834; 2000 (100), 81080 (10); 0.26, 0.47 | 0 / 1.78e-5; 2026.346, 81084.745; 0.42, 0.38 |
| Draft 0.25, wall 1 | −3.2707 / 2.834; 39800 (100), 80360 (10); 0.75, 0.79 | 0 / 1.76e-5; 39875.114, 80367.938; 0.38, 0.12 |
| Single 0.02, wall 0.05 | −0.3157 / 0.1365; 2340 (10), 93807 (1); 0.44, 0.75 | 0 / 2.05e-5; 2344.444, 93807.749; 0.31, 0.07 |
| **Single 0.05, wall 0.5** | −0.7726 / 0.3729; 23200 (100), **92938 (1)**; 0.40, **1.11** | 0 / 2.04e-5; 23159.757, **92939.113**; 0.42, 0.15 |
| Single 0.05, wall 2 | −0.7726 / 0.3729; 90300 (100), 91466 (1); 0.34, 0.47 | 0 / 2.0e-5; 90266.132, 91466.472; 0.33, 0.41 |
| Single 0.01, wall 1 | −0.1589 / 0.0662; 46200 (10), 92995 (1); 0.23, 0.47 | 0 / 2.04e-5; 46197.729, 92995.466; 0.39, 0.31 |
| Draft 0.05, wall 0.05 | −0.7726 / 0.3729; 2300 (100), 91147 (1); 0.22, 0.35 | 0 / 2.0e-5; 2277.933, 91147.347; 0.24, 0.48 |
| Draft 0.1, wall 0.05 | −1.4880 / 0.8492; 2200 (100), 88380 (10); 0.09, 0.01 | 0 / 1.94e-5; 2208.745, 88379.947; 0.04, 0.09 |
| Draft 0.5, wall 0.05 | −5.0911 / 7.409; 2000 (1000), 71800 (100); 0.21, 0.25 | 0 / 1.57e-5; 1794.778, 71824.658; 0.02, 0.34 |
| Draft 0.1, wall 1 | −1.4880 / 0.8492; 43400 (100), 87530 (10); 0.64, 0.04 | 0 / 1.92e-5; 43463.857, 87530.408; 0.03, 0.22 |
| Draft 0.25, wall 2 | −3.2707 / 2.834; 78300 (100), 79620 (10); 0.92, 0.56 | 0 / 1.74e-5; 78391.651, 79625.562; 0.35, 0.49 |

## 2. Verdict on the rows
- No row on the cut is outside its step.
- No shown reading is outside its own bound, for volume or area. The shown reading equals the raw figure, which stands within 3e-10 of the hand against a claimed error of about 2e-5.
- The finding's row (Single, slope 0.05, wall 0.5) writes area 92939.113 at step 0.001 against my hand 92939.1131 (0.15 of a step), and volume 23159.757 against 23159.7566. On the trial it wrote 92938 at step 1 (1.11 steps off).

## 3. The tests both sides touched, on the cut
All green.

| Test | Passed |
|---|---|
| `shell_flush` | 2 |
| `shell_mitres` | 5 |
| `topo_sections` | 9 |
| `topo_far` | 1 |
| `planar_triangles` | 1 |
| `scale_stock` | 1 |
| engine `--lib shell::` | 13 |

## 4. Which faces carried the term on the trial
Only the boss's flush face, not the sloping face:
- On the trial, one face of 21 is not planar on both rows I probed: area 96.0000 mm², middle (78, 1.333, 44) for Single 0.05 / 0.5 and (70, 1.333, 44) for Draft 0.25 / 1. That is the boss's 8 × 12 face, flush with the top of the slope.
- The sloping face stays a planar face of its own, so the two faces were not joined into one.
- On the cut, that same face is planar with normal (1, 0, 0), and no face is curved.

I found this with a second small probe, `join/cut/review_dz_faces.rs`. It reads `FaceInfo.normal` for those two rows.

## Runs
Every cargo command below was release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `ulimit -t 3600`, in the foreground.

| Run | Tree | Start | Exit | Seconds | Result |
|---|---|---|---|---|---|
| `join-rows-cut` (probe, 82 rows) | cut | 08:14:01 | 0 | 33 | 1 passed |
| `faces-trial` | trial | 08:15:02 | 0 | 2 | 1 passed |
| `faces-cut` | cut | 08:15:12 | 0 | 2 | 1 passed |
| `cut-model` (the six model binaries) | cut | 08:15:20 | 0 | 33 | 19 passed |
| `cut-unit` (engine `--lib shell::`) | cut | 08:16:00 | 0 | 20 | 13 passed |

The builds were short (33 s on a tree said to be unbuilt, 2 s for the face probe). The results show the cut's code ran, since the moves and steps differ from the trial's.

## End state
- My probes are removed from both worktrees; copies are kept in `join/` and `join/cut/`.
- `git status --short` is empty in both. `reviewP` is detached at `007652214`, `trialB` is detached at `0f59c2a65`, and no branch was switched.
- No app was started, and nothing of mine is still running.
