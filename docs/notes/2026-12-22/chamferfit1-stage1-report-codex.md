# chamferfit1, stage 1 (the measurement): the engineer's report (Codex, a fresh engineer, sandbox on; 2026-12-22 08:21 to 14:02; branch `chamferfit1`, head `4bc34e2d`, trials only, nothing to merge)

Saved by the architect from the engineer's folder as written. Its tables are in `chamferfit1-stage1-evidence/` (files over 200 KB and folders left out).

**Choose K for the geometry repair.** In `vendor/csg_brep/src/intersect/curve_class/p9.rs:365`, `CurveClassification::edge_solutions` admits a separate stock edge as coincident with the rail within **0.000050 mm on either side of the width**. The merge then moves the corner. K restored the example’s sliver and returned exact volumes within doubt on all 110 original fitting cuts in `width3`. D covered every fitting figure but left the wrong body. F missed welds at just one end. **None of the trials is ready to merge.**

## 1. Band

I built through `MeshEngine::build_within` with 120 s of CPU. `primary.tsv` contains the four requested stocks. `band.tsv` adds four scale controls. Each case lists angle, curved flag, extrusion height, stock length, width and Size in that order. I swept ±0.001 mm by decades through 1e−12, included equality and ±0.00005, then bisected changes in topology, exact acceptance and coverage. `base-bounds.tsv` gives the brackets in Size minus width. Its three flags mean consumed topology, exact route and exact miss.

| Stock | Under by, outer weld edge | Under by, inner miss edge | Over by, last exact near width |
|---|---:|---:|---:|
| 90° | 5.0e−5 | 9.6e−12 | 5.0e−5 |
| 120° | 5.0e−5 | 8.5e−12 | 4.1e−7 |
| 150° | 5.0e−5 | 6.9e−12 | 2.5e−7 |
| 90° arc | 5.0e−5 | 1.3e−8 | 5.0e−5 |

All distances are mm. The kernel’s oversize weld also ends at about +5.0e−5. The engine can reject the result sooner. The inner miss edge is where the error falls inside the doubt near equality. At floating-point resolution the last few samples can alternate. At −5.0e−5 itself the 90° straight stock kept the face, 150° lost it and the arc went to triangles.

Changing the upright from 200 to 20 and 2,000, stock length from 20 to 2,000, or width from 1.5 to 3 left the outer edge at 5.0e−5. The tolerance is in mm. Lost volume scales with the upright. At 90° the loss is ½ × 4 × shortfall × height. The 2,000 mm upright lost up to 0.199844 mm³.

For fitting cuts the hand figure is stock volume less ½ × height × Size² × sin(angle). Over width there is no fitting hand figure. The band tables compare with the limiting figure at width, separately. `width.tsv` preserves DD’s unscored oversizes. Coverage tests the unrounded `shown_volume(0)` against its own doubt. The written column uses `readable(None)`, three decimal places with trailing zeros removed, and “about” on triangle routes. These are engine readings. A dash in topology means no checked Chamfer reached the rail measure.

## 2. Line

The default stock zone is 1e−5 mm. `blend/fillet_executive/p2.rs:521,727` gives the solver four edge zones. `edge_solutions` adds the boundary zone to the source zone and passes 5e−5 to the curve intersection. `intersect/curve_class/p7.rs:1223–1405`, `set_do_filleting_geometry_with`, copies the other interval’s vertex points and edge curve onto the classified stock topology.

In `9e960e60` I halved only the blend insertion edge intersection tolerance. All four stocks lost the face at 2.49e−5 short and kept it at 2.51e−5, where the base still lost it. The retained straight face there had 8/16/10 and failed the triangle check. Changing the solver factor from four to one in `476158f5` moved the 90° under edge to 2.0e−5. Halving only `edge_end_vertex_snap` or only the vertex drop did not cure the weld. See `line.tsv`, `trace-small.out` and `limits.diff`.

## 3. Doubt

`crates/engine/src/digits.rs` adds 1e−11 × integrated area × box diagonal, 1e−14 × the magnitude summed, and fitted trim strips in `Mesh::volume_error`. `shown_volume` adds sketch spread. At 1.49999 the first and third terms were zero. The remaining 3.6374999e−10 mm³ measures rounding on the body already changed. Straight planar trims carry no record of the displaced corner.

At 1.50001, `fitted_trims` counted a nearly straight circle of length 2.12132742 mm. Its measured strip was 7.50002524e−6 mm² at reach 100 mm. That added 0.000750002524, curved integration 0.000001219837 and rounding 0.000000000364 mm³. **36375.001750703 ± 0.000751223 excludes 36375** by about 0.00099948. The 0.01 display step happens to print 36375. The strip measures trim fit. The corner displacement goes uncharged.

## 4. Trials

The entries below count **held / outside doubt / no figure**. The four stocks are a subset of the full sweep. The 120 fitting width rows include ten reopens.

| Sample | Base | K | F | D |
|---|---:|---:|---:|---:|
| Four stocks, fitting | 69/74/0 | 140/0/3 | 112/0/31 | 143/0/0 |
| Full sweep, fitting | 133/152/0 | 260/22/3 | 253/1/31 | 285/0/0 |
| Full sweep, over, versus limit | 119/146/71 | 82/18/236 | 88/0/248 | 265/0/71 |
| Width, fitting | 77/43/0 | 120/0/0 | 111/2/7 | 120/0/0 |

All 22 width stock controls held. Of 111 width oversizes, base and D returned four figures, K and F none. DD’s 35 counts original fitting exact misses over 0.001 mm³. Including reopens gives 38. Against each figure’s own doubt the counts are 39 and 43.

- **K `aa924b0a`** tightened stock and bevel topology during insertion near distinct corners, then restored the stock zone. At 1.49999 the 90° result changed from 7/15/10, one unmeasured, 36374.999 to 8/18/12, zero unmeasured, 36375.003 exact. Across the four fitting stocks 33 exact rows went to the cut at Size, 28 to “built as before”, three curved cuts failed and one triangle row became exact. At 1.49999999 the 90° triangle check gave “about 36000”. The 22 misses were 14 on the 2,000 mm long stock and eight at width 3, all below 4.5e−8 mm³.
- **F `dc89b1f0`** restricted the pre-blend width query to each consumed side. It compared stock area × width discrepancy with a lower bound on exact doubt from rounding and curved faces. It omits fitted strips and curved trims on planes. At 1.49999 it gave “about 36000” and “The exact kernel reports that an exact chamfer could not keep the requested size along both faces.” At 100°, Size 1.49995, just one end welded on both neighbours. Both rails measured. Errors of 0.003700 and 0.007454 mm³ survived.
- **D `4bc34e2d`** charged the pre-blend surface area times the larger near-zone displacement from old corners or missing-rail width, carried through the body cache. At 1.49999 the 90° body stayed 7/15/10 and read 36375 with doubt 0.1174483 mm³. No route changed. The written figure changed on 78 fitting sweep and 43 fitting width rows. This is a conservative trial estimate for these extrusions, without a general bound for arbitrary later operations.

`summary.tsv` counts every route. `routes.tsv` names all 870 route changes with figures and sentences. L2 cuts at Size on exact stock triangles, L3 builds as before and L4 is plain triangles. The Ffinal and Dfinal charge tables give the measurements. `parts.tsv` covers all 235 tracked files and 237 body roots. **No part changed** route, raw or written volume, doubt or failure sentence. Each run had 181 exact roots and the same 56 failures. `parts-changed.tsv` has only its header.

## 5. Recommendation and checks

Pursue K under N-109. A general intersection tolerance is useful for fitted geometry. Applying it to two distinct straight boundaries here moves the neighbouring face and changes the solid a later feature receives. Scope the production change to the participating boundaries. Trial K tightens both bodies broadly, still collapses some tiny ends and loses three fitting arc results. D is the strongest numerical safeguard if the weld must stand. It cannot restore the missing face.

Each final trial passed 2,590 kernel tests, 90 facade tests with 10 ignored, 19 model tests across `chamfer_runs` and `chamferend`, and 39 recorded volumes. **Each whole engine run failed, 543 passed and one failed.** `shell_far` expects shorter sentences for Chamfer2 and Chamfer2V at 1e6. The same failure reproduced with K removed. The base engine test first failed to compile on two missing worker variants. Trial `aa7271d9` adds both test rows. The kernel manifest first found the enclosing workspace, then lacked offline smallvec. I temporarily gave it its own workspace and the root’s local dependency paths, then restored it.

`runs.tsv` beside this report records all 108 build, probe and test runs with date start, exit, counts, seconds and command. Release, offline, four build and test threads, one foreground run at a time. No requested corpus check was skipped. No app, window, app tests or demos by instruction. No process listing or load check. All my commands returned and nothing of mine is still running. No merge or push. `git diff --check 92cf6f4c..HEAD` passed. `git status --short` was empty.

`git log --oneline 92cf6f4c..HEAD`

```
4bc34e2d trial D: charge the sweep for either direction of the corner weld
25e2f975 trial: remove movement-only D before accounting for the other direction of snap
e553e6ef trial D: carry swept volume from near-corner movement into the exact doubt
8e225a49 trial: return to the instrumented base before D
dc89b1f0 trial F: compare consumed-side width sweep with exact rounding and curved-face doubt
d30062c1 trial: remove the rounding-only F screen before including curved faces
1ff4a5eb trial F: measure width on each consumed side and refuse excess sweep
8e2d2d83 trial: return to the instrumented base before F
aa7271d9 trial: include the two worker exits missing from the base engine test matrix
aa924b0a trial K: keep both ends distinct during near-fit bevel insertion
7f49664c trial: remove the K screen that kept faces but still collapsed their ends
0600854f trial K: intersect straight blend rails at coordinate rounding
d7c3b153 trial: restore full intersection zones before K
9e960e60 trial: halve the boundary intersection allowance only for blend insertion
5404ad78 trial: restore the vertex drop after the second control
048560ae trial: halve only the vertex drop tolerance during curve classification
252c8fc3 trial: restore the blend solver factor
476158f5 trial: use one edge tolerance for the blend solver instead of four
739f3fb7 trial: restore the point snap after a negative control
8790896c trial: halve the edge-end snap distance in curve classification
1d2bd55c trial: count the chamfer body before the rail verdict
```
