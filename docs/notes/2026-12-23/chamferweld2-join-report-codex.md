# `chamferweld2`, the join with the batch `ready22z` (round 5; head `12cf659a`): the report (Codex), 2026-12-23

Saved by the architect from the engineer's report file, word for word (the branch's Codex engineer in its session, sandbox on, 2026-12-23 08:28 to 09:06). Its tables, logs, probes and the test's diff are beside this file in `chamferweld2-join-evidence/`. Decision N-755 is the reading.

---

`chamferweld2` at `12cf659a3` — all 38 joined Chamfer tests passed.

## 1. Merge

Git merged `ready22z` (`125aaa394`) into `6f50c75b` as `6c99c96c3`. No hunk needed a hand, including those in `exact.rs` and `mesh_engine.rs`.

## 2. Before changing the test

**Three gaps took triangles and four stayed exact.** The review’s 6480.623 mm³ rows, `F3_whole_side_fitted_*`, chamfer an upright with two crossing cylinders cut into the back. That list skips −10 nm. The test chamfers the bottom of a V-notch with a half-round boss and a cross-bore. Its matching rows are `curved_inside_fitted_trim_*` in DW’s `r2-base-item3.tsv` and `r2-trial-item3.tsv`. Both tables and the fresh build agree at all seven gaps.

This follows law R, N-717(c)(3). The bore makes the stock composite (`crates/engine/src/exact/recipe.rs:843`). Line 881 uses the straight strip between planes, with section Size²/2 and span 30 mm (`span.rs:48,90`). At `recipe.rs:529`, `finish_volume` rejects a change above 15 × Size² plus 10⁻⁹ of the larger volume (`acceptance.rs:81`). Using the measured stock of 7080.7940731647 mm³ and round 4’s exact results, the welded cuts at −45, −30 and −10 nm exceed that limit by 0.006742881, 0.004492900 and 0.001492914 mm³. The other four pass. Link 2 cuts at Size in triangles on the exact stock. The batch alone takes the same routes. See `r5/law-r.tsv`.

Built and reopened readings were identical. Gap is Size minus 2 mm. All three triangle rows read “about”. Raw means the unrounded Properties reading. V is in mm³, A in mm² and centre coordinates in mm.

| Gap nm | Field | Written | Step | Raw | Hand | Doubt |
|---:|:---|---:|---:|---:|---:|---:|
| -45 | V | 7000 | 1000 | 7020.319000117 | 7020.796758236 | 66.158421085 |
| -45 | A | 3000 | 1000 | 2813.944402623 | 2813.159371776 | 126.976449837 |
| -45 | X | 20 | 10 | 16.396010898 | 16.396418473 | 0.751311834 |
| -45 | Y | 10 | 10 | 6.524525260 | 6.525919337 | 0.751311834 |
| -45 | Z | 10 | 10 | 10.079767702 | 10.079759566 | 0.751311834 |
| -30 | V | 7000 | 1000 | 7020.318100134 | 7020.795858253 | 66.159321068 |
| -30 | A | 3000 | 1000 | 2813.944079020 | 2813.159048173 | 126.977409836 |
| -30 | X | 20 | 10 | 16.396011077 | 16.396418652 | 0.751322151 |
| -30 | Y | 10 | 10 | 6.524525968 | 6.525920046 | 0.751322151 |
| -30 | Z | 10 | 10 | 10.079768867 | 10.079760730 | 0.751322151 |
| -10 | V | 7000 | 1000 | 7020.316900146 | 7020.794658265 | 66.160521056 |
| -10 | A | 3000 | 1000 | 2813.943647549 | 2813.158616702 | 126.978689836 |
| -10 | X | 20 | 10 | 16.396011316 | 16.396418891 | 0.751335906 |
| -10 | Y | 10 | 10 | 6.524526913 | 6.525920990 | 0.751335906 |
| -10 | Z | 10 | 10 | 10.079770419 | 10.079762282 | 0.751335906 |

At 0, +10, +30 and +45 nm all 40 exact readings passed. All 30 triangle readings passed too. **70/70 were within doubt and 70/70 written figures within one step** before changing the pins. `r5/figures.tsv` gives both passes at full precision, including the underlying mesh values before Properties corrections. The second probe reproduced all 70 readings.

## 3. Pins

`12cf659a3` pins each measured route separately and checks the raw and written volume, area and three centre coordinates against the test’s hand calculation on both passes. I used the measured −10 nm route because an exact pin there would fail on the batch itself. The complete [test diff against Git’s merge](r5/trim.diff) is `git diff 6c99c96c3..12cf659a3`, 30 insertions and 10 deletions in `crates/model/tests/chamfer_weld/trim.rs`.

## 4. Take-out

Applying `r4/out-max.diff` failed on the exact +10 nm volume at `trim.rs:133:21`.

```text
0.00001 built exact volume miss 0.0015148944512475282 exceeds 0.0015075327349729408
```

Restoring addition gave a doubt of 0.0018486501200205606 mm³. The test passed in the full weld run. No extra stock was needed.

## 5. Runs

Starts from `date` on 2026-12-23 PST. All runs were foreground, serial, release and offline with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. The bounded probes used `MeshEngine::build_within` with 120 CPU seconds. Commands, timings and logs are in `r5/commands`, `r5/runs.tsv` and `r5/*.out`.

| Start | Run | Exit | Passed/failed | Seconds |
|---|---|---:|---:|---:|
| 08:29:16 | Before pins, 70 readings | 0 | 1/0 | 99 |
| 08:31:28 | Trim with maximum | 101 | 0/1 | 20 |
| 08:31:48 | Restored `chamfer_weld` | 0 | 10/0 | 1452 |
| 08:56:00 | `chamfer_flare` 7, `chamfer_runs` 19, `chamferend` 2 | 0 | 28/0 | 113 |
| 08:57:53 | Engine `--lib` | 0 | 183/0 | 17 |
| 08:58:10 | Facade `--lib` | 0 | 47/0 | 12 |
| 08:58:22 | Common rules, seven source guard filters | 0 | 58/0 | 72 |
| 08:59:34 | Stock and bare mesh probe | 0 | 1/0 | 31 |
| 09:00:09 | Full 25 source guard filters, including the seven | 0 | 140/0 | 308 |

I skipped the facade deadline test as in round 4. I ran only the requested source guards from the app test binary. I did not launch the app, open a window, run demos or repeat the whole batch. The Fillet failures are assigned separately.

## 6. Scope and status

Only the trim test differs from Git’s merge. No engine or facade change remains, no test was dropped and no numerical bound was relaxed. The centre after a later cut on separated copies remains open for `chamferweld3` under N-751.

`git diff --check 6c99c96c3 HEAD` passed. `git status --short` was empty. All foreground commands finished and nothing of mine is still running.
