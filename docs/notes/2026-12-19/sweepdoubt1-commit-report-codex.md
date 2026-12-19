**ii-a committed on `sweepdoubt1`.** Final head `623ce5a8` passed both crate suites and the volume gate. The worktree is clean.

Start Sat Dec 19 11:26:25 PST 2026. End Sat Dec 19 15:15:42 PST 2026. `git merge main` fast-forwarded to `68e7360d`. Evidence is beside `report4.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/sweepdoubt1/`.

## Placement and later rows

`sketch.rs` places each section as it builds the stations. `sweep.rs` uses the same cosine scale for the miter. Interior vertices lie on the drawn wall as the facet correction assumes. The first and last crossings keep the end legs tangent, the end planes square and tangent line/arc joins straight. No second projection pass was needed.

The implementation reproduced the private ii-a build, measure, cap, later-row and demo-figure tables byte for byte. The 20 mm square on the R30 quarter bend now reads **about 18,900 mm³** at step 100, previously 18,870 at step 10. Hand volume is 18,849.556. The corrected volume moved from 18,873.047 to 18,855.926. The tracked Hole moved from 1540.635 to 1538.070 against 1537.737 by integration.

`stage3_later.tsv` under ii-a and `final4/later.tsv` cover 577 rows. There were 569 builds and the same eight half-circle Shell refusals. No state, sentence, stored pick, description, resolved target or stock count changed. Of 29 changed result counts, zero went right to wrong, two went wrong to right and 27 stayed wrong. All 391 priced results held a full step and their estimate. Two lost half a step. All 572 saves and 810 cap comparisons matched. Straight controls were unchanged.

## Tests and take-outs

- The class covers 270 bent cases and 30 straight controls on three routes, plus the four original bends. Every bent volume, area and centre held one written step. Outside half a step per route were 3 volumes, 6 areas and 1 centre. Only `30_R30_round_0.5` exceeded its estimate, on each route. The test holds 2776.358567 ± 0.359147, written 2776 for 2775.826238.
- `held4.tsv` lists 474 count checks across 350 bent later features, 40 bent stocks and 84 straight controls. The drilled Sweep test integrates over the unit drill disc. The arms test covers 138 readings, holding the four `draftdoubt1` triangle readings at 457.9 and 29310. The changelog also records the existing `sweepfaces1` splits. The hollow round bar offers 25 faces and 7 edges, previously 26 and 5, for 5 and 4 by hand.
- With main’s stations, `sweep_measures/main.rs:133:9` panicked with `10_R5_square_0.5 new area 21.231878303468502 ± 0.003415826609867066 for 21.22664625997165`.
- With ii replacing ii-a, `sweep_measures/counts.rs:204:21` panicked with `90_R5_round end_fillet (faces, edges)`, actual `(5, 5)`, expected `(4, 3)`.

The first full model run failed one of 22 rows in the `loftnames` test record. I verified the two new curved-wall sample points as centroids of the largest triangles and updated that row in `crates/model/tests/loftnames/faces.txt`. All eight faces, names and six plane points were unchanged. Both suites and the gate ran again on the final commit.

## Recorded volume and runs

Only line 24 of `tools/gate/volumes.txt` changed for `samples/handle-and-funnel.solid | Sweep 1 #3`. Hand volume is 2870.788033 mm³.

| Reading | Raw mm³ | Area mm² |
|---|---:|---:|
| Before | 2867.609669 | 1970.0380 |
| After | 2866.373332 | 1969.4208 |

Release, offline, four build jobs and four test threads, one run at a time. Both full suites used `--no-fail-fast`. Gate counts are bodies compared, mismatched and unexamined.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Main placement take-out | 101 | 0 | 1 | 0 | 5 |
| ii take-out | 101 | 0 | 1 | 0 | 8 |
| Focused tests | 0 | 4 | 0 | 0 | 235 |
| First engine | 0 | 481 | 0 | 0 | 510 |
| First model | 101 | 922 | 1 | 4 | 5816 |
| First volume gate | 0 | 39 | 0 | 0 | 169 |
| **Final engine** | **0** | **481** | **0** | **0** | **471** |
| **Final model** | **0** | **923** | **0** | **4** | **6107** |
| **Final volume gate** | **0** | **39** | **0** | **0** | **195** |

No demo scripts, app window, UI rectangle checks or process listing ran. The engine comparisons held, including v0.10’s 700 and 826 against 699.284 ± 2 and 824.788 ± 10.

## Branch

`git log --oneline main..HEAD`

```text
623ce5a8 Record the two new wall sample points on the bent rectangular Sweep
5d8dd958 Describe bent Sweep readings and the remaining Draft and finish problems
8ca8fae3 Check curved wall figures, drilled Sweeps and later face and edge counts
dfd00796 Record the inscribed handle Sweep in the volume gate
e47546d7 Place Sweep sections on the arc and keep tangent end legs (ii-a)
```

`git status --short` returned empty.
