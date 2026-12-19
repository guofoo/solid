# sweepdoubt1 stage 1: the measurement (Codex engineer's report, sandbox on, 2026-12-19, 10:42 to 10:54)

**Drafted Extrude also exceeds its doubt.** A circular draft from radius 5 to 2.5 over 10 mm reads “about 457.9” for 458.148929 on both command and mesh routes. The corrected 457.909605 misses by 0.239324 against 0.035460 allowed. At four times the size it reads “about 29310” for 29321.531434. Both final builds are exact and right. The matching Loft isolates the difference. Draft offsets a 72-gon by the inset along each edge normal, shrinking the top vertex radius to 2.497618. Using that radius and replacing π by 36 sin(π/36) in the frustum formula gives the observed raw 457.318613. See engine `mesh_engine.rs:740–753` and Makepad `csg_cad/src/solids.rs:59–70`, `region.rs:289–308`.

**Sweep recommendation — option iv.** Correct the volume from the drawn section and centroid travel on an uncut, tangent planar Sweep. Keep the existing doubt and the “about” label. This fixed every wrong Sweep digit measured, preserved every right one and left the mesh and recorded volumes unchanged.

## Measurement

Start Sat Dec 19 10:42:09 PST 2026. End Sat Dec 19 10:54:09 PST 2026. Branch `sweepdoubt1` at `a731acb1` matched `main` at `ec548023` outside docs and on every tracked part. Evidence is beside `report.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/sweepdoubt1/`.

Release, offline, four threads. Each case used `MeshEngine::new()`, `for_command()` and `mesh_only()`. Final DisplayWorker answers agreed with new on all 356 cases. Text follows `app/src/mass_properties.rs:37–61` and `fields.rs:7–10`. Volumes are mm³. The estimate tests the unrounded corrected value. Half and full steps test the displayed numeral. “Right” means within half a step. For a wrong digit the verdict then checks exactness and the estimate. No failed builds or wrong exact digits.

| Table | Rows | Outside estimate | Beyond half | Beyond full |
|---|---:|---:|---:|---:|
| stage1_replay.tsv | 12 | 12 | 12 | 12 |
| stage1_class.tsv | 900 | 606 | 411 | 222 |
| stage1_arms.tsv | 138 | 4 | 6 | 4 |
| stage1_reach.tsv | 12 | 12 | 0 | 0 |
| stage1_demo.tsv | 6 | 6 | 0 | 0 |

All four original recipes reproduced, reading about 18870, 37750, 9490 and 2360. An initial rotated construction of the small quarter used 18 subdivisions and read 2361. The original XZ construction used 19 because the angle rounds across the ceiling in the segment count. Both fail.

Per route, 202 of 270 bent cases exceeded the estimate, 129 had a wrong digit outside doubt and 8 a wrong digit within it. All 30 straight controls were right. Only new built those 30 exactly. `exact/recipe.rs:388–415,971–976` requires one open line perpendicular to the profile and a successful exact extrusion. Even several collinear lines miss that route. Every arc and closed path stays approximate.

## Cause and arithmetic

`first.tsv` and `stations.tsv` reconstruct the 20 mm square from the returned triangles. `sketch.rs:442–459,471` puts 22 tangent intersections at radius 30.019127 between two ends at radius 30. With δ = π/44, the 24 stations give 23 legs totalling 44 × 30 tan(δ/2) = 47.143920 against 47.123890. `sweep.rs:52–65,104–105,211–229` stretches the radial width by sec(δ/2). Joint area is 400.255032, projected square to the leg it is 400. The miters preserve that projection. The longer rail alone explains 400 × 47.1439195634 = 18857.567825, already 8.011904 above 400 × 30π/2.

`display.rs:180,580–614` sums signed tetrahedra. Lines 186, 195–204 and 297–307 assume the vertices lie on the true surface, estimating missing volume as triangle area times summed normal turn divided by 24. The tangent mesh lies outside. The two signed contributions in `first.debug` are +20.639355 and −5.159839. Adding 15.479516 gives 18873.047341. Six percent of their absolute sum plus rounding gives 1.547952. A round profile also loses area to chords, so raw can be low. Reversing the whole correction would worsen that replay.

For class size s = 0.1R or 0.5R, use area times (line length + Σ R|θ| − d Σ θ), with signed left offset d. Square area s², disc πs²/4, concentric tube 3πs²/16, rectangles s × 0.75s at ±s/4. Line–arc–line adds two R legs to a quarter. Opposite quarters cancel the offset. Two semicircles close. Straight length is 2R.

The mesh arms in `mesh_engine.rs` are Embedded/Imported 672–673, Tagged 675, Rib 702, Box 711, Cylinder/Cone 717, Sphere 726, Torus 730, Sweep 738, Loft 739, Extrude/Draft 740, Revolve/About 765, Placed 780, Fillet/Chamfer 788, Hole/Holes 801, Shell 852, Mirror 888, Pattern 898 and Boolean 913. Deferred or unresolved inputs at 674, 698–701 and 710 refuse there. All feed display at 220. Remaining accumulation sites in `display.rs` are 295–297, 310–335, 431–456 and 499–506 for cavity, area, wall, doubt, signed sides and moments. `digits.rs:77–87,113–116,306–312,321–332` combines them, subtracts wall offset and adds sketch spread and rounding. `hole_shape/parallel.rs:175` corrects a planar cut calculation separately.

The 23 arm cases use k = 0.5 and 2, r = 10k, h = 2r, f = 2k, C = πr²h. Cylinder, placement, import and extrusion use C, copies 2C, cone C/3, frustum 7C/12, quarter annulus 3C/16, sphere 4πr³/3, torus 2π²rf². Subtract the inner cylinder for shell or axial bore. The radial bore removes 8∫√((f²−z²)(r²−z²)) dz from 0 to f. Simpson after z = f sin t agreed to 9 decimals at 1024 and 2048 panels. Cube h³ loses hf²(1−π/4) at one fillet. A rim fillet removes 2π[(r−f)f²(1−π/4)+f³/6], chamfer πf²(r−f/3). Rib is (80 × 684 + 3 × 30²)k³. Only Draft exceeded doubt. Small Loft crossed half a step within doubt.

## Reach

Opened all 1,345 files from `git ls-files '*.solid'` with `Document::from_json`. Seven `Kind::Sweep` rows, three collinear rails and four containing `Segment::Arc` in `Document::rail`. The sample and hf read about 2870 for 9π(30.663118 + 45 + 16.469506π/2) = 2870.788033. The radius includes a 1.954258 inward offset. Both arc-sweep files read about 1580 for 16π × 20π/2 = 1579.136704.

Separately, `stage1_after.tsv` and `after_options.tsv` cover the following Hole in arc-sweep-hole. All three routes read about 1540. Integrating √((20+√(16−z²))²−(20−y)²) over the unit drill disc removes 41.399947344, stable to nine decimals at 512, 1024 and 2048 panels. The resulting 1537.736757 lies outside 1540.634814 ± 0.830634. Only ii brought this inside.

The full assertions are in the reach table. v0.6 checks “mm, about ”, v0.14 waits for “mm3” and checks “assert final==first”, v0.18 checks “Left out Part 1: approximate: this sweep”. Only v0.10 tests the numeral with `expect_volume_near "$V_HANDLE" 2` and `expect_volume_near "$V_HANDLE30" 10` against 699.284 and 824.788. Its combined STL tolerance is 1%. Hand figures are 4π(20 + 5π + last leg), 700.047 and 825.711.

## Options

`stage1_options.tsv` has 4,272 rows including replay and demo controls. Below are transitions over class, arms and reach, 1,050 rows per option. “To within” counts an outside miss that remains beyond half but now holds its estimate. The four Draft misses and two Loft half-step misses remain unchanged in every option.

| Option | Off to right | To within | Right to off | Right changed finer / coarser |
|---|---:|---:|---:|---:|
| i | 411 | 0 | 0 | 411 / 0 |
| ii | 405 | 6 | 0 | 3 / 27 |
| iii | 336 | 75 | 21 | 0 / 45 |
| iv | 411 | 0 | 0 | 0 / 0 |

All four recovered 618 estimates and 222 whole-step misses. The private probe diffs i, iii and iv use the recipe’s three-point arcs and section dimensions independently of the hand column. i replaces facet doubt with rounding and sketch spread. iii uses raw and widens doubt to at least its discrepancy from the analytic volume plus rounding and spread. iv uses i’s value with the old doubt as a floor. All three preserve every face and end.

`ii.diff` projects interior rings and their miters onto the intended radii in a private engine copy. Recomputed facet doubt changes precision both ways. All 810 open approximate cap comparisons matched and no Sweep lost a face or changed placement. The curved walls moved in 822 comparison rows, risking later picks. Only ii changes `tools/gate/volumes.txt:24` from “about 2867.609669 mm3 | 1970.0380 mm2” to “about 2866.257448 mm3 | 1969.3579 mm2”, farther from 2870.788033. The gate records raw volume at `crates/model/tests/volumes.rs:136–141`.

Option iv leaves downstream cuts, arbitrary sections, sharp joints, area, centre and Draft for separate work. No window, remote, process listing, demo scripts, test suite, volume gate, export or general pick-rebinding sweep ran. Private trial source restored. No worktree edits or commits. `git status --short` was empty.

