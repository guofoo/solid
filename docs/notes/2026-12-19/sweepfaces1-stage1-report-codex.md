# sweepfaces1 · N-558

**A saved second Chamfer silently widens on `623ce5a8`.** In `stage1_other.tsv` the first six cases are files made on `main`. In `faces5/oldpicks/closed_R5_in_wall_chamfer_fortyfive_chamfer0.01.solid.unchecked`, E28 stays E28 but grows from 0.202638 to 0.393947 mm. The second cut removes 0.000008579 → 0.000015346 mm³. Both builds succeed. The new vertices span x = 3.319–3.509 → 3.241–3.578 mm. I recommend reviewing these saves before integrating the station change. The earlier table stopped one feature sooner.

**A new pick can finish just a strip.** On the closed R5 offset rectangle with a 0.1 mm bevel, a second 0.01 mm Chamfer on E10 removes 0.000015346 mm³ in 2 of 72 sectors. The whole lower boundary would lose 0.001179617 mm³, using the 135° triangle area d²/√8 times 2π(5.3125 − d/(3√2)). The intact upper boundary loses 0.001156241 against 0.001157709 in all 72 sectors. On the round Shell, E3 takes 2.04% of the inner rim reference. In 234 follow-up builds across three routes, 36 Chamfers took only part of a continuous edge. **75 Fillets returned exactly the input triangles**, including on whole circles. That second fault survives a fix to grouping alone.

Start Sat Dec 19 15:22:43 PST 2026. End Sat Dec 19 16:21:45 PST 2026. Evidence beside `report5.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/sweepdoubt1/`.

## Guards

The seven requested app filters on `623ce5a8` exited 0. 43 passed, 0 failed, 0 ignored, 252 seconds by `date`. No guard repair or commit. `main` is pinned to N-558, `ca43d553`. It advanced to `ba2b65b1` during the runs. I did not retest that merge.

## Class

`stage1_faces.tsv` has 4,050 route cells, including 450 native spline slots unavailable because Segment accepts only Line and Arc, and 396 without a matching edge or end. Of 3,204 requests, 2,990 built. All 214 refusals were Shells, 60 at coplanar ends and 154 requiring the exact kernel for multiple openings. 2,170 pairs match by hand. 292 have excess, 288 in faces and 199 in edges. 573 have a deficit, including 45 with both excess and deficit. Tangent limits count by hand even when the display merges them.

Each pair below is **built / with excess**. The single-pick and repeated-chain cases intentionally overlap.

| Group | Counts |
|---|---|
| Route | new 998/96, command 998/98, mesh 994/98 |
| Arc | 30° 396/39, 45° 396/39, 90° 396/39, 180° 366/9, 360° 222/72 |
| Other paths | line–arc–line 396/39, reverse arcs 396/39, straight 422/16, spline 0/0 |
| Section | round 532/32, square 642/76, rectangle centred 642/76, offset 642/76, ring 532/32 |
| Stock and Shell | alone 240/0, one end 180/150, both ends 26/0 |
| Fillet | wall 144/18, end 210/0, chain 228/18, full rim 210/0 |
| Chamfer | wall 144/18, end 210/0, chain 228/18, full rim 210/66 |
| Other rows | Hole 240/0, Cut 240/4, Mirror 240/0, Pattern 240/0 |

Every built bent one-open Shell overcounts. The R30 quarter-bend tube reaches 9,902/121 for 8/8. The 72 wall and chain excesses are closed rectangular bends. The full-rim excesses are rectangular Chamfers at R30, including 12 straight controls. All four Cut excesses are straight exact round or ring controls. Of 2,270 volumes priced, none misses a written step. Twenty exceed the internal estimate, nine on the known short bend and its copies and eleven on straight controls.

Join `stage1_locations.tsv` by `detail` for each overfull family. It gives all pieces, middles, areas or lengths, locations and nearest stations. The entries account for 228,579 surplus faces and 24,321 surplus edges across routes. Spatial labels use the representative point. Ranking by size accounts for surplus without assuming a unique original fragment. `faces5/method.txt` and `faces5/summary.tsv` give the constructions, arithmetic and full counts.

## What a pick does

`stage1_losses.tsv` has 33 paired face and edge targets, 165 actions. 117 built, 26 failed, 22 needed a plane. Each finish built 25 of 33. All 33 Holes and 22 inward Sketch Cuts built. Shell built 12 of 22. Picking a tiny lip face or its main plane gave the same second Shell removal, 1.082238 mm³. Holes and fixed sketches act locally. At a bevel fragment the bore removes 0.000014623 against a clear flat disk’s 0.000028274. On the 30° R30 rectangular rim, F11’s middle resolves to F9 and E6’s to E5. In `stage1_together.tsv`, selecting all three pieces of the round inner rim takes 98.45% of its reference. The closed bevel and round bands have 216 and 214 open edges. Both exceed the 96-edge limit. On the straight Cut, picking one half or both gives the same removal.

## Cause and reach

`cause_faces.txt` gives the trace and source lines. In `crates/engine/src`, `sketch.rs` 460–499 and `sweep.rs` 35–69 and 198–247 give a faceted wall with no persistent wall ID. `display.rs` 151–187, `display/faces.rs` 53–78 and 114–230 and `topology.rs` 62–127 group welded triangles around sharp chains and dominant flat patches. The round R5 Shell has 2,393 candidate chains, 7 surviving and 25 faces for 4 edges and 5 faces. The two neck edges at x = 0.3125 come from the opening prism ending at thickness plus two cells in Makepad `csg_graph/src/eval.rs` 986–1044.

Makepad `csg_cad/src/edges.rs` 103–224, 229–324 and 342–401 chains creases, fits a circle and revolves an independent tool. Its bevel overrun leaves ledges at z = 1.146464466. ROUND suppresses planar recognition on Fillet triangles but leaves the chains. `finish.rs` 287–395 uses those chains again and checks outward growth. The platform’s minimum 0.02 mm arc enlargement can leave a small round tool clear of the corner.

`stage1_reach_faces.tsv` covers all 1,345 tracked parts opened by inspecting each Sweep rail for Arc. Four bent parts, all 3/2 as expected. Only `arc-sweep-hole.solid` depends on the Sweep. Its pick covers the whole 50.201708 mm² faceted start disk, none of the wall, and the result is 4/4 as expected. No bent stock in the three demo fixtures. The four scripts have no dependent finish.

## Private options

`stage1_face_options.tsv` compares against the branch. The first three columns count surplus readings restored to hand. No correct class count or build state was lost. The private diffs and detailed comparisons are in `faces5/`. The last two columns concern 64 distinct downstream targets on this branch, measured by resolution and area or length.

| Option | Faces | Edges | Both | Lost picks | Changed extent |
|---|---:|---:|---:|---:|---:|
| Smooth sampled cavity patches | 9 | 0 | 0 | 0 | 8 |
| Suppress cavity chains below 12 cells | 0 | 3 | 0 | 1 | 0 |
| Sweep an inset cavity and trim the far end | 150 | 105 | 150 | 2 | 18 |
| Finish the closed section before sweeping | 36 | 36 | 36 | 4 | 12 |

All 572 earlier saves kept bytes, stored picks, descriptions and resolved IDs in every option. `stage1_open.tsv` separately tests 48 new `main` saves with second finishes. All keep bytes. On the branch 33 still build, 15 still fail, and 19 secondary volume changes differ, including the six widened strips. The inset option turns a 0.093285 mm corner into a 2.275 mm side in three saved operations. Finishing the section takes six local cuts all the way around, loses six builds and gains three. It gives 5/5 for Chamfer but 4/3 for Fillet against 5/5.

**Recommend the inset cavity for new one-open Shells first**, with a versioned choice preserving earlier evaluation under N-510. Keep the old path for unmarked rows. Treat closed Chamfers separately and preserve explicit tangent limits before extending to Fillets. Neither threshold experiment repairs a full pair. No private change is ready to apply to existing files.

## Checks and limits

Each private option passed 24 focused engine and model checks. The inset, section, smooth and chain runs took 98, 66, 63 and 58 seconds. Eleven additional model checks ran once on the inset variant in 1,017 seconds. All exited 0 with 0 failed and 0 ignored. See `stage1_face_tests.tsv`. The private test copy initially lacked support files and the gate timeout include. I restored those inputs and reran. I discarded a shared-target comparison and rebuilt `main` separately, verifying all four parent counts and raw volumes against the earlier run.

No window, app launch, demo script, process listing, whole-suite rerun or volume gate this stage. No native spline, GUI hit test, exhaustive pick on every fragment, independent volume for 720 bent end finishes or every secondary cavity, general rotated-profile trial or versioned migration. The 33 paired follow-ups use the display route, with three-route checks on the focused edge cases. No worktree changes or commits. Both `git log --oneline 623ce5a8..HEAD` and `git status --short` were empty.
