# shellmesh1 stage 2 (law M: the cavity of a proved prism or block built in one piece): the Codex engineer's report

Handed back on 2026-12-19 at 00:23; saved here at 00:3x. Kept as it came (head `c06b16f3`, three commits on `c2cd7817`).

---

# shellmesh1 stage 2

**203 right, 3 refused, 0 wrong on each route.** The largest displayed miss was half a step. All returned bodies were closed, all measured walls were within tolerance and neither the uncut stock nor a double sheet survived. No refusal replaced a correct build on main.

`stage2_direct.tsv` has 412 rows. The triangle and ordinary routes gave identical counts, shown once per route below. Seven ordinary builds used the exact kernel.

| Scan or stage 1 mechanism | Right | Refused | Wrong |
|---|---:|---:|---:|
| Ordinary scan | 10 | 0 | 0 |
| Stretch | 10 | 3 | 0 |
| Large | 147 | 0 | 0 |
| Controls and additional comparisons | 5 + 31 | 0 | 0 |
| 1 Open inner surface | 90 | 1 | 0 |
| 2 Crease flip | 3 | 0 | 0 |
| 3 Wall drift | 6 | 0 | 0 |
| 4 Large motion | 42 | 2 | 0 |
| 5 Missed wall cut | 12 | 0 | 0 |
| 6 Stock retained | 7 | 0 | 0 |
| 7 Double sheet | 7 | 0 | 0 |

The final cut refused `box_2K5000000T0.057` and `box_3K5000000T0.057` with “The body could not be hollowed with 0.057 mm walls. Try a thinner wall.” For `box_3K5000000T0.05` the same sentence said 0.05 mm. The tools were closed and extended through the openings.

**Seven occurrences of `wall_layers` across four shapes, zero wrong by volume** in `stage2_layers.tsv`. The narrow neck appears in the engine and v0.21 at 4104 mm³. The drafted rectangle gave 12691.505461 mm³, three forced triangle builds of the blind pocket gave 14912 mm³ each and the reviewer’s slotted block gave 5236.5 mm³. All 109 tracked Shell histories built exactly on the ordinary route. On forced mesh, 106 stopped before cavity construction at edge or face selection. I left nonrectangular side openings and the layer construction unchanged.

**Local commits** were `e85ef069` for construction, `3762f0e6` for tests and `c06b16f3` for the changelog. The tests cover 176 combinations, an L open at both ends, a rotated block, duplicate picks and the two separate neck floors. At 120 km all 16 combinations refused. The test permits only the specific hollowing refusal there or a correct body.

**Take-out** failed at `crates/engine/tests/shell_openings.rs:152:5` in `thin_walls_meet_at_their_offsets_with_several_faces_open`. Of 131 failing rows, 104 failed geometry checks and 27 returned unexpected refusals. All 23 ordinary and stretch examples plus the three additional smallest large cases failed on volume or area. Two panic lines follow. `takeout2.out` holds the full output.

```text
loft=true K47 T0.05 open [3, 2] volume 169640.0683341821 expected 169639.92, area 6785897.580149213 expected 6785897.58
loft=true K4000 T0.49 open [3, 2, 1] volume 368639999999999.94 expected 9784273900.8, area 32256000000 expected 39936109759.0396
```

| Release run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Initial engine and model trace | 101 | 90 | 1 | 0 | 476 |
| Curved command retest | 0 | 1 | 0 | 0 | 6 |
| Final targeted trace | 0 | 6 | 0 | 0 | 87 |
| New and strengthened tests | 0 | 4 | 0 | 0 | 7 |
| Construction taken out | 101 | 3 | 1 | 0 | 8 |
| Final engine | 0 | 471 | 0 | 0 | 406 |
| Model volumes and named_files | 0 | 17 | 0 | 0 | 217 |
| App guards | 0 | 40 | 0 | 0 | 179 |
| Volumes gate | 0 | 39 | 0 | 0 | 81 |
| App and remote build | 0 | — | — | — | 1 |
| Demo gate | 0 | 10 | 0 | 0 | 584 |
| Final replay against capture | 0 | 412 | 0 | 0 | 2 |

Both recorded Shell histories, `recheck-border.solid` and `enclosure.solid`, matched. Demos passed for v0.4, v0.6, v0.9, v0.14, v0.16, v0.21, v0.23, v0.26, v0.27 and v0.28. I included v0.27 for its STEP `CLOSED_SHELL` reference.

The first trace exposed a faceted preview replacing the exact command result for a rounded tube. I preserved the curved multi-opening handoff and reran it. Two scratch probes initially exited 101 in 0 seconds each, one on the 16 extreme refusals and one assuming a face pick was its centre. The final tests check the refusal text and the separate chamber locations. The app emitted warnings in unchanged files. The final replay matched all displayed triangles, readings and refusals. Timings from `date` and probe commands are in `times`.

I did not run the full app or model suites, unrelated demos or a merged-tree run. No platform, vendor, app, volume check or MeshEngine changes. `git status --short` was empty.
