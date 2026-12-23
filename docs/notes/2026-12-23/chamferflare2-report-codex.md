# `chamferflare2` (`6ab82c80`, on `main` `8931f031`): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report2.md`; the Codex engineer of `chamferflare1`, a resume, sandbox on, 2026-12-22 21:38 to 2026-12-23 00:18). Its tables, probes and logs are in `chamferflare2-evidence/` (its folder `s2/`; files over 300 KB left out and named in `left-out.txt`, but its table `pairs.tsv` is kept compressed as `pairs.tsv.gz`; a part is kept under `.solid.unchecked`). The message it answers is `docs/notes/2026-12-22/chamferflare2-message.md`.

---

**T with the end check and narrow E are on `chamferflare2` at `6ab82c80`.** Straight triangle cuts follow the stock trims and the engine checks the new rails on the finished body. The exact guard uses the section and the span of the two flat faces. On the 522 rows from `8931f031` to this head, exact answers rose from 255 to 274, refusals fell from 19 to 18, triangle volumes outside doubt fell from 157 to 1 and triangle skins outside doubt fell from 128 to 0. The 108 cylinder stress rows did not move. All 329 tracked roots match. **Two app tests expect a sharp edge that is now cut.** The model replay confirms the conflict in six cases. The app is untouched.

## 1. Change and limits

`finish/rails.rs` walks the incident face boundaries from each end, keeps the greatest reach across the strip and records the two rail contacts. It uses the actual rim at a square cylinder cap. The Boolean trims the cutter. The check requires an incoming segment on the cut facet at each contact within plane tolerance. At tiny welded ends it checks surface contact and uses the existing displacement check. A failed check passes to the next link or the existing refusal. No change to the doubt calculation.

This covers free ends of straight convex cuts with constant face normals. It does not certify corners where selected tools trim each other, concave fills or arbitrary varying-angle sweeps. Shallow polygon turns are separated by a chord test. Where an extended triangle Fillet joins a straight pick to a convex tangent run, the subsequent Chamfer can fold over near the radius. For one such open run with a common plane, the engine intersects supporting bevel planes at Size and checks its outside ends. It reuses the convex Shell construction.

On composite stock, `exact/span.rs` clips the two identified plane faces' line and circular trims to the strips, allowing for chord sagitta. For normal turn θ, the Chamfer section is s² sin(θ)/2 and the round section is r²(tan(θ/2) − θ/2). Each multiplies the projected span. Unverified cases keep the old allowance. The guard still rejects zero and excessive change. On the plate it now allows 80 instead of 32 for a removal of 37⅓ mm³. It could also admit a wrong removal between 32 and 80. All 19 new exact admissions agree with both hand figures within doubt.

No trial switches or probe logging came along. No merge, push, `app/` or `vendor/` changes. Only `crates/engine/src/exact.rs` overlaps `chamferweld1`.

## 2. Both changes together

Tables are in `s2/` beside this report. `main.tsv`, `last.tsv`, `pairs.tsv` and `summary.tsv` give both measures, raw and written figures, steps, doubts, sentences, hand results and counts. Right means within 0.0005 centrally. Inside and outside below count the remaining triangle answers. The doubt test allows 32 floating-point spacings for integration. Half/full count misses of half/one printed step among readable figures.

| Rows | Figure | Exact | Tri right | Inside | Outside | Refused | Newly right | Half/full |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Grid main | V | 255 | 0 | 91 | 157 | 19 | — | 89/29 |
| Grid head | V | 274 | 54 | 175 | 1 | 18 | 73 | 6/0 |
| Grid main | A | 255 | 0 | 120 | 128 | 19 | — | 64/4 |
| Grid head | A | 274 | 56 | 174 | 0 | 18 | 75 | 1/0 |
| Stress both | V | 21 | 0 | 29 | 58 | 0 | 0 | 23/4 |
| Stress both | A | 21 | 0 | 84 | 3 | 0 | 0 | 8/0 |

On 514 ordinary grid builds the volume count outside triangle doubt fell from 151 to 1. Eight forced mesh controls complete the grid. No right figure was lost. Across 630 rows, 233 changed. Volume steps became coarser on 81 and finer on 37, skin steps coarser on 76 and finer on 26. The larger actual cuts change what the existing calculation charges. Two grid and 26 stress skins remain unreadable.

`decisions.tsv` marks E admissions on every row. `bounds.tsv`, `admitted.tsv` and `routes.tsv` detail the 47 route changes. E took 18 from link 2 and recovered the refused Hole plate at height and Size 4, the only route change among 24 width equalities. T let 28 move from link 4 to link 2. `new_refusals.tsv` is empty. `refusals.tsv` lists two bore obstructions and 16 build failures at equality.

## 3. Regression test

`crates/model/tests/chamfer_flare/` generates all 630 rows and computes volume and skin independently. Six tests passed in 14.74 s on four threads. They check routes, counts, both measures, refusal words and the known exceptions. Two unchanged 100 mm tall Fillets miss the central volume tolerance by about 0.00097 inside doubt. An engine test displaces each of the four contacts in turn on closed Chamfer and Fillet bodies.

## 4. Named parts

The N-673(d) document now reads **6531.870 mm³ exact**, skin 2332.389 mm². Its top rail ends at x = ±5. Main gave 6552.291 ± 19.714, about 6600. On the four-point trapezoid, Size 2 gives **311.333 mm³** centrally and 353.267 mm², both at hand, with top ends x = ±2.25. Link 2 still writes about 310 at step 10 because its volume doubt is 3.667.

## 5. Classes

`classes.tsv` has both finishes, full precision, doubt and verbatim sentences. Below are central/hand figures at Size 4. Equal figures at three decimals appear once. Exact rows are silent. Link 2 cuts triangles of exact stock and link 4 uses plain triangles.

| Stock | Route | mm³ | mm² |
|---|---|---:|---:|
| Hole first | exact | 6531.870 | 2332.389 |
| Rectangular Cut | exact | 6490.667 | 2366.725 |
| Linear Pattern, two bodies | exact | 13402.667 | 4434.136 |
| Closed 3 mm Shell | 4 | 4785.960 | 3259.813 |
| 2° Draft | 4 | 6455.695 | 2152.439 |
| Support stop and open end | 2 | 5597.333 | 2169.019 |
| Curved end, Hole first | exact | 4856.124 | 1946.757 |
| R20 cylinder cut at x = −10 | 2 | 9560.106/9556.975 | 3366.001/3364.833 |

Shell reports the failed inward offset, Draft the circular sketch requirement, support the kernel end failure and cylinder the straight-face requirement. All twelve cylinder Chamfer readings match the stage 1 link trace.

## 6. Fillet and remaining misses

Fillet shares the straight cutter and check. The small R2 now gives 313.803253 ± 1.209568 for 313.803834, formerly 314.572966 ± 0.434951. The one Fillet row labelled L2 carries the preceding Chamfer's route.

`outside.tsv` names all 59 triangle volume misses with both figures and why. All are Fillets on a cylinder cut flat. The square caps are reached. The tangent-plane section misses the curved wall and the true removal exceeds the retained curved-face guard. The grid case at x = −10, R4 gives 9387.573 ± 464.665 for 8870.441. Of 58 stress misses, three also miss skin at (x, r) = (−18, 0.99), (−14, 2.97), (−8, 5.94). These need a curved section.

## 7. Independent take-outs

Each alone on the last head exited 101 with one failure. Each restoration exited 0 with one pass.

- Reach, `chamfer_flare/main.rs:39` — `the four-point trapezoid must build` failed with “The exact kernel reports that the 2 mm chamfer cannot end at (-0.250, 0.000, 3.000), where the selected edge ends.”
- Check, `finish/rails.rs:341` — `accepted a short rail at Vec3d { x: -2.25, y: 2.0, z: 3.0 }`
- Envelope, `chamfer_flare/main.rs:20` — `named plate took triangles at 6534.671729431147 mm³`

## 8. Other movement and verification

`roots.tsv` compares 329 roots, including four duplicate inputs. All fields agree, with 252 exact, one triangle and 76 refused. I reused the stage 1 baseline after verifying identical crates, vendor, manifests and tracked parts through `8931f031`. The volume gate compared all 39, zero skipped. Engine passed 556. Model passed 6 new, 19 `chamfer_runs`, 2 `chamferend`, 25 `shell_documents` and the tracked round-trip test.

`walls.tsv` lists the 24 changed torus removals out of 114 cells. Seven got closer and 17 farther from the smooth hand section on faceted stock. `torus.tsv` verifies all 24 whole volumes and skins inside doubt before and after. I updated the recorded removals and added the newly over-0.001 cell to the difference list.

`lofts.tsv` compares the changed entries from 700 labelled Loft and related checks. Fifty formerly refused rows build on plain triangles, 16 refusals change sentence and 30 moved-body readings now cover the whole run. The tests check all three pieces and raw removal for plain cuts, which have no exact walk record. At p1e5 two Loft.Bottom picks at 1.999 show 10507.423 ± 399.928 for 10801.592, raw 10801.530. The large placement discrepancy remains inside doubt.

**App handoff.** `app/src/mass_properties/about.rs` lines 415, 438, 494 and 524 use the one-leg hand figure and assert a surviving bottom edge in `interpolated_lofts_and_exact_twins` and `review_bq_saved_files`. `side.tsv` confirms on model geometry alone that all six Pair/Trio maxima change from 8 to 7 or 16 to 14. Those assertions will need the whole run. The first supplementary calculation assumed an unclipped bore. The comparison reran both builds with the clipped disk.

## 9. Exact misses left alone

`exact_misses.tsv` lists three unchanged exceptions. All are inside half the 0.001 written step.

| Case | Central ± doubt | Hand | Written |
|---|---:|---:|---:|
| Plain Chamfer L10 s8, V | 9109.333333236 ± 7.43e−11 | 9109.333333333 | 9109.333 |
| Plain Chamfer L12, 0°/−15°, s4, V | 3423.010547431 ± 4.05e−11 | 3423.010547426 | 3423.011 |
| Cylinder x5 R8, A | 5957.351640495 ± 0.000005957 | 5957.351796715 | 5957.352 |

## 10. Changelog

Extrude (−0.25,0), (0.25,0), (10.25,10), (−10.25,10) by 3 mm and Chamfer the short top edge at Size 2 to get 311.333 mm³ before rounding, previously 314. Some cuts at the full face width still refuse, and Fillets on a cylinder cut flat can still give a triangle volume outside its stated doubt.

## Runs and repository

`s2/runstats.tsv` records every run with its start from `date`, command, exit, counts, wall and CPU seconds. `s2/*.out` holds the outputs. All Cargo runs were release, offline, four jobs and four test threads, one at a time in the foreground. The probe harness ran serially with a CPU limit and requested builds with 120 CPU seconds. Probe runs used 2897.30 CPU seconds including builds and the supplementary torus integral. No row was cut.

The early failures covered varying angles, tiny welds, placements and grid expectations. `guard` had two Cargo filters and was corrected in `guards`. The first whole engine run failed three Shell cases, fixed by using the Boolean plane tolerance. The first model run failed two Loft tests and the wall record. The intervening Loft experiments include failed approaches and diagnostics. `last` and `lastTracked` are the final probes.

Starts are PST on December 22, rolling to December 23 at midnight. The reused baseline started December 22 at 20:26:36, exit 0, 329 rows, 1066.34 s. The gate and hand integral count bodies and comparisons in the adjacent table.

```
start run exit passed/failed seconds
21:38:57 main 0 1/0 51.02
21:42:57 firstT 0 1/0 36.03
21:43:51 firstTE 0 1/0 36.67
21:46:16 caps 0 1/0 50.26
21:47:11 narrow 101 57/4 35.04
21:48:26 diagnostic 101 0/4 29.35
21:49:18 contacts 101 2/2 22.53
21:49:52 tight 101 3/1 17.26
21:50:41 grid1 101 2/4 11.30
21:51:07 grid2 0 6/0 18.39
21:51:31 weld 0 1/0 9.11
21:51:47 checktest 0 1/0 11.77
21:52:10 loft 0 1/0 20.17
21:53:22 guard 1 0/0 0.03
21:53:29 guards 0 2/0 9.07
21:53:47 reachOut 101 0/1 12.91
21:54:01 reachIn 0 1/0 6.36
21:54:07 checkOut 101 0/1 6.68
21:54:14 checkIn 0 1/0 5.54
21:54:20 envelopeOut 101 0/1 5.28
21:54:26 envelopeIn 0 1/0 6.42
21:54:36 engine 101 553/3 1852.69
22:25:41 raildiag 101 0/2 10.53
22:26:09 scale 0 3/0 22.59
22:26:38 finalreachOut 101 0/1 6.96
22:26:45 finalreachIn 0 1/0 6.55
22:26:52 finalcheckOut 101 0/1 6.76
22:26:59 finalcheckIn 0 1/0 6.13
22:27:05 finalenvelopeOut 101 0/1 6.77
22:27:13 finalenvelopeIn 0 1/0 6.89
22:27:23 head 0 1/0 37.15
22:28:04 headTracked 0 1/0 1371.88
22:51:01 model 101 49/3 447.53
22:58:36 extra 101 3/2 21.83
22:59:04 double 101 3/2 20.15
22:59:48 inset 101 2/3 19.94
23:00:53 observe 101 0/1 11.49
23:03:06 miter 101 0/1 17.21
23:03:31 observe2 101 0/1 11.30
23:03:52 miter2 101 0/1 8.95
23:04:11 miter3 101 0/1 11.97
23:04:35 miter4 0 1/0 11.04
23:05:43 connected 101 17/2 58.27
23:06:46 connected2 101 3/2 23.66
23:08:23 rerun 101 14/5 58.43
23:11:03 loftfinal 0 19/0 65.82
23:12:20 finalengine 0 556/0 1715.70
23:41:01 origloft 0 19/0 74.81
23:42:22 latestreachOut 101 0/1 19.04
23:42:44 latestreachIn 0 1/0 7.71
23:42:52 latestcheckOut 101 0/1 7.04
23:42:59 latestcheckIn 0 1/0 7.10
23:43:07 latestenvelopeOut 101 0/1 7.83
23:43:15 latestenvelopeIn 0 1/0 7.61
23:43:23 finalmodel 0 52/0 450.92
23:50:54 roundtrip 0 1/0 16.44
23:51:10 gate 0 0/0 112.83
23:53:07 last 0 1/0 26.09
23:53:34 lastTracked 0 1/0 1140.73
00:12:39 side 0 1/0 2.99
00:13:00 sideBefore 0 1/0 15.98
00:13:16 sideAfter 0 1/0 13.98
00:14:15 torusBefore 0 1/0 15.61
00:14:31 torusAfter 0 1/0 15.60
00:14:47 torusHand 0 0/0 1.07
```

I did not build, run or test the app, open a window or run demos, as directed. The app’s Properties and export checks remain for handoff. No sandbox refusal occurred. No process listing, priority change or load reading was attempted.

`git log --oneline 8931f031..HEAD`

```
6ab82c80 Record the 24 round wall removals after carrying cuts to the trims
373bd471 Intersect bevel planes on convex runs joined by an extended triangle Fillet
abaaae7d Check the built rail segment at the Boolean's plane tolerance
440c3445 Check chamfer and fillet ends against 630 hand sections
a98feef5 Bound straight exact cuts by the section and the two incident strips
f8036959 Carry straight triangle cuts to the stock trims and check all four rail ends
```

`git status --short` was empty. All runs have returned and nothing of mine is still running.

