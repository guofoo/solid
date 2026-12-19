# shellwalls1 stage 1, second stop: exactdoubt1's tables, and a triangle-built size off by two steps (Codex engineer's report, sandbox on, 2026-12-19, 11:28 to 11:36)

## exactdoubt1

**78 exact Shell volumes missed by more than a written step.** The smallest observed width was 20000 mm. At 15000 mm none missed. A 20000 mm cube open at +X and ±Z with t = 0.1 reads 119999600.003 mm³ against st(3s − 2t) = 119999600, three steps out. The thickest observed failing wall was 1 mm, including a 30000 mm cube reading 2699940000.005 for 2699940000. These are partial sweep results. **I stopped on a two-step triangle size error at 70000 mm**, detailed below.

`stage1_exact.tsv` has 533 rows from 2796 exact results. The 78 written misses are all volume, 48 cubes and 30 blocks. Another 455 have an unrounded figure outside its estimate within a written step, including all 275 flagged in the first run. `estimates_all.tsv` includes the right rows. `stage1_controls.tsv` has 165 rows. All 54 exact controls passed at widths 15000 through 99998, with t = 0.05, 0.1 and 1. They use a centred through-slot t × s/2 in a cube, a square plate of thickness t with a hole of radius 0.4s, and a tube of height and diameter s with wall t. I used section area times height and twice section area plus total perimeter times height. This sample found no exact failure outside Shell.

**The 99998 mm cell reproduces unchanged on archived `18ea0829`.** Both trees write 1499939500.797 mm³, step 0.001, doubt 0.000014999395009085826, hand 1499939500.610. The first table’s plane areas came from triangles. `stage1_faces.tsv` compares all ten kernel faces with hand areas and their separate volume integrals.

| Rim | Kernel area | Area × 49999 | Kernel volume integral | Hand share |
|---|---:|---:|---:|---:|
| −Z | 14999.695001255692 | 749969750.3677833 | 749969750.3677833 | 749969750.305 |
| +Z | 14999.69500471608 | 749969750.5407994 | 749969750.4295514 | 749969750.305 |

The other eight shares are zero. Kernel areas times signed height overshoot by 0.2985827. The +Z integral is 0.1112480 below that product. The two integral errors, 0.0627833 and 0.1245514, account for the full 0.1873347 mm³.

`vendor/csg_brep_model/src/query.rs:44,389–394` calls separate volume and face-centroid integrations. In `vendor/csg_brep/src/mass/integrator/properties.rs:771–793,890–894,645–673`, both go through `face_properties` and `boundary_properties`. Lines 343–487 integrate each oriented trim by Cash–Karp and add signed contributions with ordinary floating-point addition. `topology/face/p2.rs:1951–1959,2113–2150` multiplies by z and normal Z inside the integration. Thin rims lose digits in cancellation before `crates/engine/src/digits.rs:263–285` prices rounding from the resulting face areas.

| Volume rounding term | Raw volume misses covered out of 533 | Written failures covered out of 78 | Right readings coarsened out of 2718 |
|---|---:|---:|---:|
| A, 1e−14 × summed | 5 | 0 | 0 |
| B, 2⁻⁵² × sum of projected bounding rectangles times absolute height | 328 | 50 | 69 |
| C, max(A, 8 × 2⁻⁵² × stock box volume) | 533 | 78 | 204 |

Coverage compares unrounded volume error alone. Coarsening retains other error terms. All three keep the 34567.9 × 30432.2 × 0.3211 reference plate at 0.001. I recommend testing C further as an empirical allowance. The factor eight is unproved. No exact repair was tried.

## shellwalls1

**Stopped at `cube-70000-2-31`.** Open ±X, ±Y and +Z, leaving only −Z. All three routes build triangles and write 70000 × 70000 × **0.102** mm for **0.100** mm. The checkout gives sizes no explicit doubt. I treated this two-step unqualified size miss as triggering the triangle stop. Volume, area and centre pass. Both wall planes remain.

The saved triangles span −35000 to −34999.9. `crates/engine/src/display.rs:120–140` retains double bounds but also converts positions to f32. `app/src/mass_properties.rs:30–39` uses those f32 bounds for triangles. Their difference is 0.1015625. The reference plate likewise reads 34567.898 instead of 34567.9 on both triangle routes.

`stage1_class.tsv` combines 6302 distinct cases from both runs, 18906 rows. There are 18021 right to a step, 804 refusals, 78 exact volume misses, three triangle size misses and no missing walls. `stage1_replay.tsv` remains 81 rows, 72 missing walls and nine right. The accepted cause remains the Boolean merging the inner Z planes in corefinement when its coordinate-scaled tolerance exceeds the gap, recorded in `cause.txt`.

**Unrun after the stop** were the rest of the size and height sweep, lost-wall limits, tracked-part builds and hand checks, all four private options, diffs, CPU measurements and Shell tests. I listed 1345 tracked files and inspected their JSON, with no engine reach run. No reach or options table, window, demo, process listing or suite. No project source changes or commits. `git status --short` was empty.

Started Sat Dec 19 11:28:16 PST 2026.
Ended Sat Dec 19 11:35:33 PST 2026.

