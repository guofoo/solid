# `shellflush2` (`e0df02a8` on `8931f031`): the mitred inward offset closes its loops before the merge (K, in the kernel). The engineer's report (the Codex engineer of `shellflush1`, resumed 2026-12-22 21:31, handed back 23:08)

Saved by the architect from the engineer's folder as written (`report2.md`; its last message is the same text). Its tables, probes and logs are in `shellflush2-evidence/` (files over 300 KB left out and named in `left-out.txt`). The message it answers is `shellflush2-message.md`. The architect's reading of the kernel's commits is in decision N-721.

---

**K is built on `shellflush2`. No written volume or area missed its step.** The kernel now closes gaps in the inward mitred loops before the merge can lose the edge between two triple points. The new field defaults off. The facade already selects `UpstreamFixes::all()`, which turns it on. Across 70 rows, main’s behaviour gave 14 exact within step, 48 exact misses, one triangle result within step, four triangle misses and three refusals. Head gave **65 exact within step, two triangle results within step and three refusals**. All 248 predicted points on the exact builds landed on vertices. Two lower corners on the whole-Draft triangle fallback remain approximate.

## 1. Kernel repair

`vendor/csg_brep/src/kernel.rs` records `offset_close_inset_loop_gaps` under N-717 and enables it in `all()`. In `offset/offset_executive/p2.rs:792`, `do_extended_offset` calls the existing `close_loop_gaps` after edge mating for an opted-in `SolidOffset` with inset and extended convex edges. The step-wall edge splitting stays specific to local operations. No F or D change.

## 2. Reach

My search found one production caller outside the kernel. The facade’s `ops.rs:51–56` sets the fixes, and Shell at 883–887 passes negative thickness and the mitre decision. Ordinary offset at 1016 disables extension. In the kernel, `configured_shell_executive` uses `configured_executive` at 1588–1609. Both Shell and ordinary offset APIs, their simple wrappers and a directly configured executive can reach K. It requires neither openings nor a particular merge flag. Outward, unextended and local operations do not take this new branch.

## 3. Regressions

The nine-face kernel test checks each triple on three faces with two faces shared. At y = 0.05 the XZ points are (69.960961180, 39.950000000) and (69.950000000, 39.993844719). The kernel integral and signed triangle fans of the material loops both match **2500.657897 mm³** within 0.000001 mm³. All eight inside areas match the hand sections within 0.000001 mm². The reference polygons are in `small-faces.tsv`.

The model’s `shell_flush` generates the documents, integrates sections independently, pins each route and counts, checks readable figures and scans the emitted vertices. It also sums the engine’s actual triangles against the hand volume on all 63 exact planar rows. The greatest exact endpoint distance was 9.35 × 10⁻¹⁴ mm. See `stage2/figures.tsv` for the 70 rows and four command-entry repeats.

| Set | K | Exact within | Exact miss | Triangles within | Triangles miss | Withheld | Refused |
|---|---|---:|---:|---:|---:|---:|---:|
| Reduction | off | 12 | 34 | 0 | 2 | 0 | 2 |
| Reduction | on | 47 | 0 | 1 | 0 | 0 | 2 |
| Related | off | 2 | 14 | 1 | 2 | 0 | 1 |
| Related | on | 18 | 0 | 1 | 0 | 0 | 1 |

## 4. What stays open

Volumes are in mm³ and areas in mm². Each pair below is within its own steps.

| Case and wall in mm | Route | Written V / A | Hand V / A | Steps V / A |
|---|---|---:|---:|---:|
| Slope 0.01, 0.05 | triangles | 2350 / 93950 | 2347.998123 / 93949.925276 | 10 / 1 |
| Whole Draft, 0.05 | triangles | 2000 / 81080 | 2026.345580 / 81084.744618 | 100 / 10 |
| Cylinder, 0.05 | exact | 2251.770 / 90100.894 | 2251.766875 / 90100.893776 | 0.01 / 0.001 |
| Cylinder, 1 | exact | 44306.700 / 89218.530 | 44306.665442 / 89218.533603 | 0.1 / 0.01 |

Only the lower two whole-Draft fallback points need a wider test tolerance, 0.011 mm. Their nearest vertices are 0.010864 and 0.010961 mm away. All other points use 0.000001 mm. The cylinder control integrates the rolling foot clipped by the slope numerically. General curved trims remain open.

Slope 0.05 at wall 0.05 and whole Draft at wall 1 write nothing and say “The shell did not leave the requested walls and cavity. Try another thickness.” Wall 0.01 writes nothing and says “A Shell wall must be 0.05 to 100000 mm. This wall is 0.01 mm.”

## 5. Take-out

I reproduced main’s behaviour by switching only the field in `all()` off. Restoring it passed all three tests. The panic lines are condensed here.

```
inset_step_has_both_triple_points  inset_mitre.rs:112:5  both triples must bound the new edge  ([0, 0], 0) != ([3, 3], 2)
a_step_at_a_slope  shell_flush/main.rs:127:5  counts [12, 34, 0, 2, 0, 2]
different_histories_and_related_corners  shell_flush/main.rs:127:5  counts [2, 14, 1, 2, 0, 1]
```

`stage2/takeout.tsv` names every row with its diagnostics. In the reduction **41 failed**, all except the full-width step, bare stock, four inward shifts, slopes 0 and 0.05 and wall 0.01. In the related set **16 failed**, both walls for Rib, Pocket, DraftCut, TwoSlopes, Chamfer, MirrorX, MirrorY and Reverse. All 53 faulty exact meshes missed a triangle sum and a vertex. Wedge 3.95 and single slope walls 3, 3.95, 3.99 and 3.999 passed the written figures despite this. The minimum’s triangle sum fell to 2423.975184.

## 6. Unchanged results

`stage2/tracked.tsv` matches `K-tracked.tsv` byte for byte. All 109 normal builds were exact. Mesh-only gave three bodies and 106 refusals. All 39 gate bodies matched. No existing pin changed.

## 7. Branch intersections

Neither branch was merged. For `mitrefall2`, both `new` and `cmd` now give exact results at steps 0.001 / 0.001.

| Row | Written V | Written A |
|---|---:|---:|
| loft_flush_0.05 | 2098.793 | 83982.229 |
| loft_flush_3.95 | 155037.824 | 80902.633 |
| wedge_flush_0.05 | 2188.967 | 87589.110 |

Those six changes alone would move `loft_and_wedge` from [82, 6, 134] to [88, 0, 134]. The combined branch remains untested.

For `shellcorner2`, I forced the kernel mitre on the minimum with a through Hole of radius 4 at (−40, −35). Slopes 0.1, 0.2, 0.25, 0.5 and 1 crossed walls 0.05 and 1. I subtracted the drilled cylinder from each section integral, growing its cavity radius by the wall. Without K all ten missed both points, with maximum absolute errors 133.867498 mm³ and 22.688077 mm². With K all ten had both points and errors below 1.54 × 10⁻⁷ mm³ and 4.09 × 10⁻⁸ mm². See `stage2/mixed.tsv`.

## 8. Changelog

On a 160 × 140 × 40 mm block with one side receding 10 mm at the top and half the deck raised 12 mm vertically, a 0.05 mm Shell open at the bottom now reads 2500.658 mm³ and 100056.531 mm², previously 2506.013 and 100055.017. With a flush 20 × 8 × 12 mm boss and a 0.05 mm wall, a side slope of 0.01 still builds from triangles and 0.05 is refused.

## Runs

Starts are from `date` on 2026-12-22 PST. Seconds are wall time from the start and end timestamps. `stage2/runs.tsv` includes commands and CPU times. Runs were serial, foreground, release, offline, four jobs and four test threads. Engine builds used 120 CPU seconds, probes had a 180 CPU-second limit and none was cut.

| Run | Start | Exit | Seconds | Passed / failed / ignored or result |
|---|---|---:|---:|---|
| Engine | 21:31:40 | 0 | 1744 | 554 / 0 / 0 |
| Kernel take-out | 22:00:49 | 101 | 234 | 0 / 1 / 0 |
| Kernel restored | 22:04:43 | 0 | 206 | 2591 / 0 / 0 |
| Model take-out | 22:08:18 | 101 | 32 | 0 / 2 / 0 |
| Model restored | 22:08:52 | 0 | 29 | 2 / 0 / 0 |
| Drilled steps | 22:10:43 | 0 | 2 | 1 passed, 20 builds |
| Tracked | 22:10:45 | 0 | 37 | 1 passed, 218 builds |
| Figures | 22:11:22 | 0 | 52 | 1 passed, 74 builds |
| every_tracked_part_round_trips | 22:12:18 | 0 | 21 | 1 / 0 / 0 |
| tools/gate/volumes.sh | 22:12:39 | 0 | 80 | 39 compared, 0 skipped |
| chamfer_runs, shell_documents, shell_walls | 22:13:59 | 0 | 368 | 19 + 25 + 3 passed |
| Facade | 22:20:07 | 0 | 2670 | 94 / 0 / 10 |
| Model with triangle sum, off | 23:04:41 | 101 | 36 | 0 / 2 / 0 |
| Model with triangle sum, on | 23:05:18 | 0 | 33 | 2 / 0 / 0 |

I refreshed the private kernel copy with the worktree sources and verified identical `src` trees after restoration. Its standalone manifest uses the local Makepad HAL, bitflags, smallvec and unicode-segmentation paths. The engine ran with the final product change. Subsequent commits only added tests. The ten marked ignores are listed in `stage2/ignored.txt`. I omitted the app, windows, demos and remaining model binaries per scope. The architect retains the app checks. Before the engine run, an unexported folder variable caused denied writes to `/starts.tsv`, `/engine.out` and `/ends.tsv`. Cargo did not start in that attempt. I left those paths alone and set the authorized scratch folder.

## Local commits

`git log --oneline 8931f031..HEAD`

```
e0df02a8 Check the engine triangle sum against each exact planar Shell
2efba978 Exercise shell corner intersections and written figures on 70 document builds
71dde45b Check both junctions, eight inner faces and two volume sums on a mitred step
9635d01b Close inset mitre loop gaps before merging the offset when opted in
```

`vendor/csg_brep` has 9635d01b and 71dde45b. `vendor/csg_brep_model` has no changes. The other two commits are model tests. `git diff --check 8931f031..HEAD` passed and `git status --short` was empty. All foreground runs exited. Nothing of mine is still running.

