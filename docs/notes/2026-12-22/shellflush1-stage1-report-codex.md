# `shellflush1`, stage 1: the measurement of an exact Shell of a boss flush with a sloping wall (`6bbdacc2` on `fd2aad22`, trials only). The engineer's report (a fresh Codex engineer, 2026-12-22 19:30 to 21:13)

Saved by the architect from the engineer's folder as written (`report.md`; its last message is the same text). Its tables, probes and logs are in `shellflush1-stage1-evidence/` (files over 300 KB, its copy of the kernel for the kernel's own tests and `codex.log` left out and named in `left-out.txt`). The brief it answers is `shellflush1-stage1-brief.md`. The architect's ruling is decision N-717.

---

**Yes, the fault survives fd2aad22. I would build K.** The moved planes and their intersection curves are right. At a four-face corner, mating the edges overwrites one intersection with another and leaves a gap in two loops. The merge keeps one vertex where two and a short edge are needed. The integrator and tessellator then give different wrong answers. K closes the loops before merging. All 65 exact builds under K had both figures within step and every expected seam endpoint. F caught the faulty exact bodies, but its fallback still wrote six wrong results. These are local trials only.

## 1. Reduction

The smallest reproduction I found has nine stock faces and one such corner. Extrude the XZ trapezoid (−80,0), (80,0), (70,40), (−80,40) over y = −70 to 70. Raise the entire positive-y half of the deck by 12 with vertical sides. Open the bottom and shell inward 0.05 mm. The original two-ended boss needs only one slope. A full-width step, bare stock and zero slope pass.

| Original case | Plane V | Base written V | Base triangle V | K written V | F written V / A |
|---|---:|---:|---:|---:|---:|
| Loft 0.05 | 2098.792753 | 2099.787 | 2089.688584 | 2098.793 | 2000 / 80000 |
| Loft 3.95 | 155037.823876 | 155037.951 | 154584.471264 | 155037.824 | 200000 / 80000 |
| Wedge 0.05 | 2188.966988 | 2190.177 | 2179.018985 | 2188.967 | 2100 / 87590 |
| Wedge 3.95 | 161651.174190 | 161651.174 | 161157.035187 | 161651.174 | refused |

The first three volume misses are +994, +127 and +1210 steps. The four unshelled controls agree. All four inward shifts pass. Outward 0.001 and 0.01 mm give wrong exact results, 0.1 and 1 wrong triangles. Flush is sufficient here, not necessary. An overhang also creates four-face junctions. One slope plus a change of neighbours at the corner is enough. Moving the opening to the cap, opening both or closing both leaves the fault. The engine refuses a 0.01 mm wall below its minimum. The sweep reaches 3.999 of 4 mm. At 2 mm the single slope misses by 22,583 volume steps. At 3, 3.95, 3.99 and 3.999 its figures pass with missing endpoints.

The tables beside this report are cases.tsv, base.tsv, K.tsv, F.tsv, summary.tsv and endpoints.tsv. They give dimensions, route, raw and readable V/A in mm³/mm², steps, doubts, triangle integrals, signed misses and refusal text. Each predicted endpoint has its nearest vertex over all triangles and distance. The first 100-vertex diagnostic was superseded by this scan. I used MeshEngine::build_within with 120 CPU seconds and the engine’s readable figures at zero sketch miss. No app was run.

## 2. Class and counts

| Set | Exact within | Exact miss | Tri within | Tri miss | V withheld | Refused |
|---|---:|---:|---:|---:|---:|---:|
| Reduction, base | 12 | 34 | 0 | 2 | 0 | 2 |
| Reduction, K | 47 | 0 | 1 | 0 | 0 | 2 |
| Reduction, F | 7 | 0 | 28 | 4 | 2 | 9 |
| Related, base | 2 | 14 | 1 | 2 | 0 | 1 |
| Related, K | 18 | 0 | 1 | 0 | 0 | 1 |
| Related, F | 2 | 0 | 12 | 2 | 1 | 3 |

Within means both written figures within one step. Five base exact passes still lose endpoints, the four thick single slopes above and the thick wedge. At 0.05 and 1 mm, Rib, a one-face taper cut after the step, two slopes 0.25/0.1, Chamfer, both mirrors and reverse sketch order all miss on at least one figure. The pocket misses on triangles. The cylindrical boss passes. Draft acts on the whole extrusion here, so I tested that and made the one-face version by a triangular cut. Whole Draft gives triangles then refusal.

Order matters. At 0.05 the single slope shows the upper intersection at negative y and the lower at positive y. Reflecting x swaps them, reflecting y keeps that order, and reversing the sketch leaves both lower. The shape alone cannot explain the choice.

planes.py integrates the stock by quadratic sections and the step by its XZ polygon times depth, counting the sloping strip and subtracting the inner openings twice from combined area. The round control uses numerical quadrature of the rolling foot clipped by the slope. ends.rs and targets.tsv reproduce the final scan.

## 3. First divergence

On the nine-face stock at y = 0.05 the moved slope is x + 0.25z = 80 − 0.05√1.0625. It meets the deck at (69.960961180, 39.950000000) and the vertical wall at (69.950000000, 39.993844719) in XZ. Both triples must survive. Vertex 23 is the lower one and misses the vertical plane by 0.010961180 mm.

In vendor/csg_brep/src/offset/offset_geometry_creation.rs, mate_edges calls replace_edge_curves at 3679. Lines 2289 and 2299 write curve ends to existing vertices. gluesmall.out records slope vertex 7 and step vertex 35 taking the upper point then the lower. basesmall.out shows the distinct ends still on curves 6/7 and 35/34 after extension. In offset_executive/p2.rs, do_extended_offset only closes gaps for local steps at 789–794. At 843 piecewise_merge turns the separate copies into one shared corner. The two-ended case in trace.out even merges to intermediate coordinates. The defect starts before integration.

| Inner face | Hand area | Base area |
|---|---:|---:|
| Left | 6427.805000 | 6427.805000 |
| Cap | 10478.010000 | 10478.010000 |
| Vertical front | 835.735254 | 835.735254 |
| Slope | 5764.173557 | 5762.594023 |
| Step side | 1798.800240 | 1798.865767 |
| Deck | 10493.767283 | 10493.767283 |
| Negative end | 6188.443212 | 6188.443212 |
| Positive end | 7987.243452 | 7987.243452 |

small-faces.tsv and faces.tsv compare every inner plane, loop and area with the hand polygons for one and two junctions. On the minimum, kernel 2506.013247, triangles 2423.975184, hand 2500.657897. No pair agrees. K gives 2500.657897 both ways. Across its 63 exact planar rows the worst triangle volume error is below 7e−10 mm³.

## 4. Why it passes

checksmall.out records shell_wrong at ops.rs:959 testing 2506.013247 against 5002.750857, wall times total area. crossing at 1060 samples 43 vertices and face points with 0.020001 mm slack. Vertex 23 is 0.05 mm from stock. verify at shell_check.rs:1868 accepts the correct supporting planes and the open rim. The new net proof does not check loop connectivity. wall_too_thin sees 82 samples on eight inside faces and 20 edges against eight retained parents. It evaluates curve stations and interior points for thin walls. The curves have the right ends individually.

F checks each shared vertex against every incident inner plane within 1e−6 mm. Checking all four old parents at once would reject a valid split into two triples.

## 5. Trials

K, 1d13dcb5, calls the existing close_loop_gaps before extension for inward SolidOffset with extended convex edges. Shell uses SolidOffset. Ktrace tested the ineffective Shell enum guard, Ktrace2 established the working call. pin.rs passes on K and fails without K on the missing lower endpoint, with triangle incidence counts [6,5] versus [0,6].

F, 7232a9a8, independently removes 53 exact results, 44 to triangles and nine to refusal. All 48 exact misses are caught. The six triangle misses are the four overhangs and both pockets. The smaller two overhangs are newly routed there. Volume is withheld on width100, chamfer0.05 and minimum. The minimum’s triangle volume is 2500.657897 and its written area is 100000. A coarse passing step can hide bad geometry.

No D. The local gap is measurable, but a vertex residual does not bound a missing edge, the extent of the affected trim or the integration error after a topology change. I found no defensible general displacement bound from the accepted build.

## 6. What moves

All 109 Shell IDs match the supplied manifest. base-tracked.tsv, K-tracked.tsv and F-tracked.tsv are identical including raw V/A, 109 exact, plus three mesh-only builds and 106 mesh-only refusals. Both gates compared all 39 bodies unchanged. No correct tracked Shell or required facade success was lost, and I found no changed pinned figure in the tests run. The existing stepped-wall test passed on both trials. No fixture or expected value changed.

## 7. Recommendation and runs

Build K with a regression on both triples, both integrals and the face areas. Review its scope because it also affects inward solid offsets outside Shell. Keep F as a separate guard candidate pending a safe fallback. Open cases include slope 0.01 falling back under K, slope 0.05 refused, whole Draft and more general curved trims. I did not run D, the app, demos, full engine/model suites, ignored tests or a separate kernel suite for facade-only F.

I copied vendor/csg_brep into the report folder, resolved the HAL dependency to the local checkout and copied the workspace’s three local crates.io overrides with absolute paths. All Cargo runs were foreground, release, offline and capped at four build and test threads. Probe commands used 933.75 CPU seconds including builds. No row was cut. runs.tsv has every command, date, exit, seconds and count. The following starts are PST on 2026-12-22. Counts are passed/failed/ignored. The gate rows count bodies.

| Run | Start | Exit | Seconds | Counts | Rows |
|---|---|---:|---:|---|---:|
| replay | 19:30:34 | 0 | 31 | 1/0/0 | 8 |
| trace | 19:31:42 | 0 | 25 | 1/0/0 | 1 |
| Ktrace | 19:32:23 | 0 | 14 | 1/0/0 | 1 |
| Ktrace2 | 19:32:48 | 0 | 14 | 1/0/0 | 1 |
| Kkernel | 19:33:15 | 0 | 281 | 2590/0/0 | – |
| Kprobe | 19:38:00 | 0 | 52 | 1/0/0 | 69 |
| Ktrack | 19:38:52 | 0 | 40 | 1/0/0 | 218 |
| Kvolumes | 19:39:32 | 0 | 78 | 0/0/0 | 39 |
| Kfacade | 19:40:50 | 0 | 2495 | 94/0/10 | – |
| Ksmall | 20:22:29 | 0 | 21 | 1/0/0 | 1 |
| basesmall | 20:22:50 | 0 | 12 | 1/0/0 | 1 |
| baseprobe | 20:23:02 | 0 | 50 | 1/0/0 | 69 |
| basetrack | 20:23:52 | 0 | 36 | 1/0/0 | 218 |
| gluesmall | 20:24:31 | 0 | 14 | 1/0/0 | 1 |
| Fsmall | 20:24:45 | 0 | 12 | 1/0/0 | 1 |
| Fprobe | 20:24:57 | 0 | 31 | 1/0/0 | 69 |
| Ftrack | 20:25:28 | 0 | 34 | 1/0/0 | 218 |
| Fvolumes | 20:26:02 | 0 | 71 | 0/0/0 | 39 |
| Ffacade | 20:27:13 | 0 | 2372 | 94/0/10 | – |
| Fendprobe | 21:06:48 | 0 | 42 | 1/0/0 | 70 |
| Fstep | 21:07:30 | 0 | 15 | 1/0/0 | 600 |
| baseendprobe | 21:07:45 | 0 | 43 | 1/0/0 | 70 |
| Kendprobe | 21:08:28 | 0 | 59 | 1/0/0 | 70 |
| Kstep | 21:09:27 | 0 | 12 | 1/0/0 | 600 |
| Kpinprobe | 21:10:08 | 0 | 11 | 1/0/0 | 1 |
| basepinprobe | 21:10:19 | 101 | 20 | 0/1/0 | 1 |
| checksmall | 21:10:50 | 0 | 5 | 1/0/0 | 1 |

The only failed run is the intentional K take-out. All foreground commands finished. Nothing of mine is still running. I did not list processes. The worktree is clean at F, with K reverted. Nothing was pushed or merged.

```text
git log --oneline fd2aad22..HEAD
6bbdacc2 Revert "Trial trace: measure the three stock checks with F removed"
ab5c7f84 Trial trace: measure the three stock checks with F removed
7232a9a8 Trial F: refuse inner plane trims with a vertex off the carrier
13ad18c2 Revert "Trial trace: locate the two corner writes and the glue call"
8edf351a Trial trace: locate the two corner writes and the glue call
c2b6a0e0 Revert "Trial trace: identify the vertex writer on a single four-face junction"
7e46d24e Revert "Trial K: close loop gaps before the inward mitre merge"
ef2feeac Trial trace: identify the vertex writer on a single four-face junction
1d13dcb5 Trial K: close loop gaps before the inward mitre merge
28f3a6cf Revert "Trial instrumentation only: record offset curve ends, vertices and Shell carriers"
bfbd889f Trial instrumentation only: record offset curve ends, vertices and Shell carriers
git status --short
```

