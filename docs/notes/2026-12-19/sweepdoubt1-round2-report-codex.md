# sweepdoubt1 round 2: the engineer's report (Codex, sandbox on, 19:32 to 21:51), 2026-12-19

Saved by the architect from the engineer's `report7.md`. Its tables are in `sweepdoubt1-round2-evidence/` (`round2_measures.tsv` compressed); its probes and run logs stay in its folder, `short7/`.

---

# sweepdoubt1 · Round 2 · N-576

**Committed D on `sweepdoubt1` at `35ad3cdb`.** All 4,260 cases on each of three routes held both the estimate and one written step for volume, area and centre. The ii-a mesh, end legs, held counts, later picks, tracked readings and demo figures stayed unchanged. Both named tests went red without the repair. All requested runs passed with it.

Start Sat Dec 19 19:32:51 PST 2026. End Sat Dec 19 21:51:09 PST 2026.

## What changed

D keeps the facet correction. It sets a minimum doubt for the tangent crossings of each arc, counting a shared crossing once. For station angle θ the radial scale is sec(θ/2). The allowance uses sec² − 1 times the length of the affected bands at the outer reach, multiplied by section area for volume and perimeter for wall area. The centre also allows for the radial displacement itself. This matters when the bend radius is much larger than the body's diagonal.

- F1 now writes **(5.2, 0.1, 0)** at step 0.1 for hand y = 0.120284. The fifteen-arc chain writes **38.6 mm³** at step 0.1 for 38.553142.
- The former R30, 30° round exception now reads 2776.358567 ± 0.928450 for 2775.826238, written 2780. It passes the ordinary test.
- A added the allowance to existing doubt. B imposed at least eight stations. C used the larger of the allowance and existing doubt. D added the direct centre check to C. B moved 1,942 of the 3,972 requested cases per route. A, C and D moved no mesh. Only D also covered every estimate and the extra thin bars without changing a tracked digit.

## Table

Each entry counts **outside estimate / outside half a step / outside one step**, per route. The three routes agreed. All 30 straight controls were 0/0/0 throughout.

| Cases | Build | Volume | Area | Centre |
|---|---|---:|---:|---:|
| 3,600 single arcs | 623ce5a8 | 84/162/6 | 198/200/2 | 27/61/2 |
| | A | 0/98/0 | 0/119/0 | 0/44/0 |
| | B | 41/123/0 | 0/99/0 | 0/62/0 |
| | C | 0/135/0 | 0/166/0 | 5/54/0 |
| | D | 0/135/0 | 0/166/0 | 0/51/0 |
| 72 chains | 623ce5a8 | 20/15/1 | 24/15/3 | 0/4/0 |
| | A | 0/9/0 | 0/10/0 | 0/4/0 |
| | B | 0/6/0 | 0/9/0 | 0/2/0 |
| | C, D | 0/11/0 | 0/12/0 | 0/4/0 |
| 270 original bends | 623ce5a8 | 1/3/0 | 0/6/0 | 0/1/0 |
| | A | 0/1/0 | 0/6/0 | 0/0/0 |
| | B | 2/3/0 | 0/6/0 | 0/2/0 |
| | C | 0/3/0 | 0/6/0 | 0/1/0 |
| | D | 0/3/0 | 0/6/0 | 0/0/0 |
| 288 extra thin bars | 623ce5a8 | 0/6/0 | 0/13/0 | 35/20/6 |
| | A | 0/5/0 | 0/8/0 | 28/10/2 |
| | B | 0/4/0 | 0/6/0 | 0/6/0 |
| | C | 0/6/0 | 0/13/0 | 35/19/5 |
| | D | 0/6/0 | 0/13/0 | 0/6/0 |

I used the original section integral. A strip at radius ρ contributes volume proportional to ρ and radial moment proportional to ρ². Pappus gives wall area, plus the two caps. I treated each tangent chain as one uninterrupted bend, choosing R5, R30 and R200, square side R/3 and round diameter R/2. The additional bars span 0.25°–9° and widths 1%, 3% and 5% of R.

At the finest step I included the final three-decimal formatting. That exposed two more misses than CO at R5, 5° round, diameter 1.5 for centre and 2.5 for volume. D repaired 14 readings per route across singles and chains. Another 225 changes were rounding only.

## Compatibility

Every candidate kept 474/474 counts, 577/577 later rows including 569 builds and eight unchanged refusals, and 572/572 saved byte sequences. No state, sentence, stored pick, description or target changed. Of 1,345 tracked parts, four contained bent Sweeps. D kept all nine checked rows in those parts and all eight fixture readings. v0.10 read **700 and 826** on the head and every candidate. 830 was the earlier ii reading. Both assertions held.

A changed 73 later volume readings and rounded the tracked drilled Sweep's centre y from 7.3 to 7 with unchanged raw geometry. The drill integral gives 7.331740 at both 128 and 1,024 intervals, within both steps. B, C and D changed no later volume reading.

Evidence beside `report7.md` includes `round2_summary.tsv`, `round2_measures.tsv`, `round2_thin.tsv`, `round2_rounding.tsv`, `round2_counts.tsv`, `round2_later.tsv`, `round2_fixtures.tsv` and `round2_demos.tsv`. The probes and run logs are in `short7/`.

## Commits and files

- `4086d2a8` — `crates/engine/src/digits.rs`, `mesh_engine.rs`, `sketch.rs`, `sweep.rs`
- `00b49c41` — `crates/model/tests/sweep_measures/main.rs`, `short_arcs.rs`
- `35ad3cdb` — `CHANGELOG.md`

## Take-out and runs

With the repair removed, both panics were at `crates/model/tests/sweep_measures/main.rs:124:5`.

```
1x6deg R100 round 0.1 new y wrote 0.11 at step 0.01 for 0.12028443183437787
15x6deg R5 round 0.5 new volume wrote 38.57 at step 0.01 for 38.553142191755306
```

Release, offline, four threads, one run at a time. Both whole crates used `--no-fail-fast`. Gate columns count bodies compared, mismatched and unexamined.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| exact_profiles alone on 623ce5a8 | 0 | 9 | 0 | 0 | 95 |
| Take-out | 101 | 0 | 2 | 0 | 6 |
| Engine | 0 | 481 | 0 | 0 | 489 |
| Model | 0 | 927 | 0 | 4 | 6,055 |
| Seven guards | 0 | 43 | 0 | 0 | 102 |
| Volume gate | 0 | 39 | 0 | 0 | 157 |

All eight Sweep tests passed after restoration. Neither exact-build timeout reproduced, alone or in the suite. The recorded volumes stayed unchanged. `git diff --check` and `git status --short` were empty.

No app window, demo script, UI rectangle check or process listing ran. Demo figures came from engine and export probes. `sweepfaces1` stage 2 remains paused.

