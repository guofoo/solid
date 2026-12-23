# `chamferflare2`, the go-on (`992ae309`: the join with `main` and three commits on `6ab82c80`): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report3.md`; the Codex engineer of `chamferflare1` and `chamferflare2`, a resume, sandbox on, 2026-12-23 00:32 to 01:20). Its tables are in `chamferflare2-goon-evidence/` (files over 300 KB compressed or named in `left-out.txt`). The message it answers is `docs/notes/2026-12-23/chamferflare2-goon-message.md`; the first report is `chamferflare2-report-codex.md`.

---

**Both app tests now check the whole run and compiled successfully. The merged head holds the 630-row table.** On `chamferflare2` at `992ae309`, 626 rows match `6ab82c80` in every field. Law W increases only the doubts on four full-width Chamfers. No route, raw figure, printed digit, step, sentence or count changed. All 329 tracked roots match the fresh `main` baseline at `bd5a8c13`. The engine, requested model tests and 39-body gate passed. The app tests and source guards were compiled and left for review to run.

## 1. The two app tests

I merged first, then ran the six cases on both routes in the model before editing the app. `interpolated_lofts_and_exact_twins` and `review_bq_saved_files` now share the model test’s `flat_pair_trio_whole_run_hand`, `assert_run_cut` and checks against each measure’s own doubt. The bottom face must end at x = 7k, one Size in from 8k. The check also samples the side, arc and bottom edge. With the main engine restored, the new test failed at `whole_run.rs:270` with `saved=false k=1 drilled=false plain=true: bottom reaches x = 8, expected 7`. Restored, it passed. No doubt was widened.

All tables are in `s3/`. In the table below, Δ is the raw plain triangle body minus the cut on the kernel’s stock, in mm³ and mm². Pair is the Fillet and Chamfer. Trio adds the Hole. The last two rows use the saved BQ document. Both routes’ doubts cover the differences and their respective errors against the whole-run hand figures in all six cases.

| Case | Hand V | Hand A | ΔV | ΔA | Plain V before → after | About, both |
|---|---:|---:|---:|---:|---:|---:|
| k1 Pair | 10871.676 | 3318.380 | +0.825 | −0.360 | 10875.444 → 10871.615 | 10900 |
| k1 Trio | 10086.281 | 3907.389 | +0.816 | −0.291 | 10091.047 → 10087.217 | 10100 |
| k2 Pair | 86973.406 | 13273.521 | +1.338 | −2.872 | 87003.553 → 86972.918 | 87000 |
| k2 Trio | 80690.250 | 15629.556 | +1.320 | −2.837 | 80728.373 → 80697.738 | 81000 |
| Saved Pair | 10871.676 | 3318.380 | +0.825 | −0.360 | 10875.444 → 10871.615 | 10900 |
| Saved Trio | 10124.649 | 3792.426 | +0.526 | −0.293 | 10129.326 → 10125.497 | 10100 |

**Opening a saved part.** On the three-section Loft the bevel now follows the arc and the bottom edge, even though the rounded volume stays the same. The two-section BQ file already takes link 2 on ordinary opening. Its raw volumes stay at 10870.790 and 10124.971 mm³. I recorded both cases in `CHANGELOG.md`. `pairMain.tsv`, `pairHead.tsv` and `changes.tsv` distinguish forced triangles, kernel stock and ordinary builds. Window readings are inferred from the engine’s readable figures. No window was opened.

**N-595.** I ran `git grep` with 669 fixed strings on main and head over `app/`, `demos/`, `crates/` and `tools/`. `patterns.tsv` lists the figures and `hits.tsv` gives every matching line and disposition. Each revision had 134 hits. The 114 recorded cells include the 24 updated torus removals, verified by `chamferend`. I kept 11 sketch coordinate matches, six tolerance filenames, two angle comments and one independent rounding input per revision. No other figure needed changing.

## 2. The join with main

`git merge main` joined `6ab82c80` and `bd5a8c13` as `3727961e` without conflicts. `docs/` and `vendor/` match the main parent. The mitred run reuses convex corner construction, ordering and triangulation. The covered-opening decision stays on the Shell path. The exact volume guard uses the strip allowance and the weld charge reaches the finished measures.

| Rows | Measure | Exact | Triangle right | Other inside | Outside | Refused |
|---|---|---:|---:|---:|---:|---:|
| Grid 522 | V | 274 | 54 | 175 | 1 | 18 |
| Grid 522 | A | 274 | 56 | 174 | 0 | 18 |
| Stress 108 | V | 21 | 0 | 29 | 58 | 0 |
| Stress 108 | A | 21 | 0 | 84 | 3 | 0 |

`merged.tsv`, `delta.tsv` and `summary.tsv` compare the prior head and merged build. Outside counts triangles. The 59 cylinder Fillet volume misses and three exact exceptions remain in `mergedOutside.tsv`. The 80 mm³ guard for a 37⅓ mm³ removal remains a review item.

**Weld band.** All 24 rows in `width.tsv` are equalities. Twelve are Chamfers and twelve Fillet controls. Eight of each refuse at 4.001, 4.1, 6 and 8 mm, with and without a Hole. The eight exact answers below print at step 0.001. Disabling just the added weld charge reproduced the prior figures and doubts on all 24. `charges.tsv` gives the four increments.

| Height = Size or radius | Chamfer V / A | Fillet V / A |
|---|---:|---:|
| 2 | 1113.333 / 1298.225 | 1117.516 / 1300.990 |
| 4 | 2202.667 / 1468.451 | 2226.997 / 1478.257 |
| 2, Hole | 1088.201 / 1298.225 | 1092.383 / 1300.990 |
| 4, Hole | 2152.401 / 1493.584 | 2176.731 / 1503.390 |

`roots.tsv` compares 252 exact, one triangle and 76 refused roots. Every field agrees. The engine passed 558 tests. The model passed 7 in `chamfer_flare`, 19 in `chamfer_runs`, 2 in `chamferend`, 1 in `chamfer_weld` covering 627 cases, 30 in `shell_documents` and the tracked round trip. The gate compared 39 and skipped zero.

**Take-outs.** Each exited 101 with one failure, then 0 with one pass after restoration.

- Reach, `chamfer_flare/main.rs:41` — “The exact kernel reports that the 2 mm chamfer cannot end at (-0.250, 0.000, 3.000), where the selected edge ends.”
- Check, `finish/rails.rs:341` — `accepted a short rail at Vec3d { x: -2.25, y: 2.0, z: 3.0 }`
- Envelope, `chamfer_flare/main.rs:22` — `named plate took triangles at 6534.671729431147 mm³`

### Files and guards

`files.tsv` maps all 21 files to checks. Under `crates/engine/src/` the engine suite, roots and gate cover `exact.rs`, `exact/{acceptance,recipe,span}.rs`, `finish.rs`, `finish/rails.rs`, `mesh_engine.rs`, `shell.rs` and `shell/direct/{convex,mod}.rs`. Under `crates/model/tests/` the corresponding binaries cover `chamfer_flare/{grid,hand,loft,main,stock,whole_run}.rs`, `chamfer_runs.rs`, `chamferend.rs` and `chamferend/cells.txt`. The measured tables cover `CHANGELOG.md`. The app compile covers `app/src/mass_properties/about.rs` and the shared test helper.

Per N-725, no app test, window or demo ran. This includes the seven app guards `seam`, `clocks`, `temp_places`, `sources`, `new_features`, `window` and `demo_lines`. The shared source walk includes engine and model tests. The compile warned about `makepad_os`, unused `show_number` and unused press helpers. No requested non-app run was skipped. No sandbox refusal occurred.

### Runs

December 23 PST, starts from `date`. `runstats.tsv` has commands, counts and wall and CPU seconds. Cargo ran release, offline, four jobs and four test threads, serially in the foreground. Probes used bounded inputs and CPU limits, with 120 CPU seconds for exact builds. The Rust probes used 2420.94 CPU seconds including builds. No row was cut.

```
start    run                exit  count                 seconds
00:32:59 baseline              0  329 roots              291.93
00:37:56 modelFirst            0  1 pass                  13.50
00:38:22 pairMain              0  18 builds               13.62
00:38:36 oldRun              101  1 failed                 1.08
00:38:37 pairHead              0  18 builds               13.47
00:38:56 figures               0  268 hits                 2.74
00:39:22 compile               0  4 executables           41.08
00:40:07 merged                0  630 rows                27.90
00:40:35 gridCheck             0  630 compared             0.07
00:40:35 grid                  0  8 passed                39.16
00:41:30 files                 0  21 files                 0.06
00:41:31 latestreachOut      101  1 failed                 5.32
00:41:36 latestreachIn         0  1 passed                 5.38
00:41:42 latestcheckOut      101  1 failed                17.64
00:42:00 latestcheckIn         0  1 passed                 5.75
00:42:06 latestenvelopeOut   101  1 failed                 6.10
00:42:12 latestenvelopeIn      0  1 passed                 6.51
00:42:24 noCharge              0  24 rows                  7.29
00:42:31 fileAudit             0  21 files                 0.07
00:42:32 engine                0  558 passed            1322.52
00:42:42 weights               0  24 compared              0.24
01:04:34 model                 0  51 passed              475.23
01:12:29 roundtrip             0  1 passed                13.00
01:12:42 gate                  0  39 matched              68.12
01:13:51 mergedRoots           0  329 roots              299.24
01:18:50 rootsCheck            0  329 matched              0.06
```

`git log --oneline bd5a8c13..HEAD`

```
992ae309 Describe how reopening a flared plate or a Loft changes its shape and volume
69ed61d4 Check both Properties routes against the complete Loft chamfer
0f911eb8 Hold the six Loft Pair and Trio cases to one whole-run calculation on both routes
3727961e Merge branch 'main' into chamferflare2
6ab82c80 Record the 24 round wall removals after carrying cuts to the trims
373bd471 Intersect bevel planes on convex runs joined by an extended triangle Fillet
abaaae7d Check the built rail segment at the Boolean's plane tolerance
440c3445 Check chamfer and fillet ends against 630 hand sections
a98feef5 Bound straight exact cuts by the section and the two incident strips
f8036959 Carry straight triangle cuts to the stock trims and check all four rail ends
```

`git diff --check bd5a8c13..HEAD` passed. `git status --short` was empty. All runs have returned and nothing of mine is still running.

