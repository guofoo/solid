<!-- shellwalls1 stage 1, the completed measurement: the Codex engineer's report (sandbox on), saved by the architect 2026-12-19 12:57 -->
## Other wrong figures

`stage1_other.tsv` has 4855 rows. No kept wall or inner partner was missing in the 22770 successful ordinary class builds.

* **One tracked exact Shell has the wrong inside shape.** In `demos/fixtures/history-plate.solid`, item 13, the 2 mm inward offset of the boss chamfer should satisfy r + y = 40.5 − 2√2. At y = 28 the radius should be 9.671573. Faces 29–31 in `rfaces` show the cylinder continuing at radius 10 to a flat cap. That predicts both written figures, 20030.879 mm³ and 20749.700 mm². The offset by hand gives 20034.230804 mm³ and 20737.471601 mm², both at step 0.001. See `hand.py`.
* **144 triangle volumes miss outside their doubt with every wall plane present.** These are 48 slabs at widths 1000000 and 10000000 on all three routes. At least one inner Z plane carries only about half its expected area or less. In `slab-1000000-0-18` a corner 0.0005 mm off the plane tilts a triangle across half the cavity. Written 51580000000 mm³, hand 51499992450.00025, step 10000000, doubt 2913353. Corefinement retains the planes. Changing only the Boolean finish tolerance from 0.001 to 0.0005 mm takes the raw miss from about 83332909 to under 1 mm³ (`slab.txt`).
* The other rows are 244 exact volumes and 4466 triangle sizes.

## Frame and size controls

**The exact volume fault occurs outside Shell.** For a square frame extruded by s, V = 4st(s − t). All 18 exact frames exceed their raw allowance and 12 miss by more than a written step, starting at s = 30000 for all three walls. At t = 0.05 the frame reads 179999699.983 for 179999700 mm³. All 54 exact slot, drilled plate and tube controls passed. `stage1_controls.tsv` has 219 rows including the reference plate. Sixteen triangle tube rows had no volume available.

Across class and controls, `stage1_exact.tsv` flags 790 of 3727 exact builds. There are 232 Shell and 12 frame written misses, all volume, plus 546 raw-only rows including the original 275. The first Shell miss is at width 20000, wall 0.1, and the thickest is 9.9999 at width 99999. Signed trim contributions cancel in `properties.rs:343–487` before `digits.rs:263–285` estimates error from net areas. The two Z rims account for the 99998 cube’s entire 0.187335 mm³ miss (`stage1_faces.tsv`). On the completed table the earlier A, B and C terms cover 6, 473 and 790 raw volume errors and coarsen 0, 127 and 326 of 3483 right readings. No kernel change or new estimate trial.

On archived `18ea0829`, `new`, `for_command` and `mesh_only` all write **70000 × 70000 × 0.1** for the remaining wall and **34567.9 × 30432.2 × 0.321** for the plate. The first is triangles throughout. The plate is exact on `new` and triangles on the other two. `Mesh::shown_size` uses double bounds, avoiding the checkout’s 0.102 and 34567.898 (`trial/size.tsv`).

## Lost walls

* `stage1_replay.tsv` covers 27 documents, the eight named and the reviewer’s 24 with five overlaps. All 81 builds used triangles. The same 24 lost walls on all three routes, giving 72 wrong and nine right.
* `stage1_class.tsv` covers 15432 cases and 46296 rows. There are 37781 right to a step, 3552 refusals with a sentence, 4840 other misses and **123 missing-wall rows**. All three routes agree on the 35 block and six prism cases that lose walls. `routes.tsv` gives the split by size. Only `new` built exact, up to width 100000.
* **Smallest failing block by longest side** was 100000000 × 119999998 × 60000000 mm in class at t = 0.06, and 100000000 × 100000000 × 60000000 at t = 0.05 in replay. The thickest lost block wall was 0.1 mm at width 1000000000. A triangular prism that wide lost 1 mm walls. That last engine recipe exceeds the sketch input limit in `sketch.rs:16`. These are sampled limits. For +X and both Y ends open at 0.06 the failure also occurs at heights 119999998 and 119999999, then clears at 120000000 and returns one mm higher.

I used every nonempty opening mask, bits +X, −X, +Y, −Y, +Z, −Z, and both ends open for the prisms. An inner plane has prefix i. I subtracted t per kept face from each span, subtracted cavity volume and first moments from stock, and added cavity face area on kept sides or subtracted the aperture on open sides. Prism sections use intersections of inward offset lines, polygon area and moments, and both perimeters times height plus both rims.

**The first loss is in the platform Boolean.** `shell.rs:34–93,118–124,291–298` produces the complete cutter and skips `wall_layers`. At line 348 the difference uses `tri_tri.rs:420–424` and `corefine.rs:91–125`. The Z gap changes from 0.0600000061095 to 0.0599999986589 mm while the joint tolerance rises from 0.06000000006 to 0.06000000056. The two cutter planes snap to stock. Only −X remains. Its closed positive volume passes `shell.rs:461–469` and reads 430000000000000 for 1872000014735999.9928 mm³. See `cause.txt`.

## Reach

`stage1_reach.tsv` has 327 rows. All 1345 files from `git ls-files '*.solid'` opened through `Document::from_json`. I built each Shell item’s tagged solid and used `Mesh::exact` to tell the route. There were 109 files with a Shell, including one suppressed in `recheck-border.solid` scored as stock. All 109 were exact on `new`. All 109 command builds and three mesh-only builds used triangles, with 106 mesh-only refusals. All 112 triangle volumes and areas passed to a step. The history plate above was the only written volume or area miss. Of the 109 files, 103 share the same rounded enclosure.

## Private options

`stage1_options.tsv` separates replay, class and reach. I count each table row, including recipes shared between tables. “Size off” means the wall pairs returned and only the displayed dimensions missed. CPU is median child user plus system seconds over three batches of 2000 fresh mesh-only builds near 80 × 50 × 30 mm, wall 2, mask 13. Baseline was 0.898 s and 103 tests passed.

| Option | Missing to right | To size off | To refusal | Still missing | Right to refusal | Right to off | Right digits changed | Tests passed | CPU s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| i Volume | 0 | 0 | 153 | 42 | 75 | 0 | 0 | 103 | 1.160 |
| ii Plane pairs | 0 | 0 | 153 | 42 | 0 | 0 | 0 | 103 | 0.911 |
| iii Direct | 78 | 105 | 0 | 12 | 0 | 0 | 275 | 102 | 0.245 |
| iv Direct near tolerance | 78 | 105 | 0 | 12 | 0 | 0 | 6 | 103 | 0.878 |
| ii extended to fallback | 0 | 0 | 195 | 0 | 0 | 0 | 0 | 103 | 0.733 |

**I recommend the extended plane check, `option5.diff`.** At `shell.rs:348` it checks the finished planar result even when `prism` declined and `wall_layers` built the cavity. It requires a triangle on each kept plane and an opposite-facing one t inside, with all corners within min(t/8, max(10⁻⁸ mm, 64 machine epsilons × stock diagonal)). All 195 returned “The shell lost a wall or its inside face. Try a thicker wall.” It changed 75 existing refusal messages and no tracked row. A separate alternating comparison against unchanged source gave 0.669 s stock and 0.668 s extended over six batches each (`paired.tsv`). No clear CPU penalty was measurable.

This guard refuses damaged builds. It cannot restore them or verify full wall coverage, so the 144 tilted-slab readings remain. A surviving fragment can satisfy it, and coplanar islands can share a plane. It leaves the exact and size faults untouched.

* Options i and ii check only recognized planar cutters. Option i compares unrounded triangle `shown_volume(0).value` with stock less cavity, allowing `shown_volume(0).error`. Prism cavity volume uses inset area times height less the kept end thicknesses. No exact reading enters the check. It refused the 144 slab misses and 75 slabs whose raw volume exceeded its doubt within a written step.
* Options iii and iv write outer faces, inner faces and rims directly. Option iv does so only for t ≤ (largest absolute stock coordinate + t) × (10⁻⁹ + 64 machine epsilons). Both leave four billion-mm prism cases on the fallback, turn 1995 refusals right and 312 into size-only misses. Only iii corrected the 144 slab misses. Its closure check refused the corner-touching posts in `finish.rs:763`. Option iv changed six centres. No option changed tracked written figures.

## Run limits

Private diffs `option1.diff` through `option5.diff`, test outputs, `bench.tsv` and `transitions.tsv` are alongside the tables. I ran the engine probes and selected Shell tests release offline. I did not run the window, demos, a separate Save/reopen cycle, process listing, the whole suite or volume gate. I did not retest the full sweep on `18ea0829`, isolate every slab individually, combine the options or try the deferred kernel measurement. No project source, vendor or platform changes and no commits. `git status --short` was empty.

Started Sat Dec 19 12:17:48 PST 2026 on `shellwalls1` at `12fbeb1d`.
Ended Sat Dec 19 12:49:34 PST 2026.

