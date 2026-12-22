# Review CQ, the fourth probe (the Shell that became exact with `shelldrop1`, measured on `ready8b` `87a241f3` and on the trial `2b67b30c`): the reviewer's report (Codex), 2026-12-22

Saved by the architect at the hand-back (02:13 to 02:19), verbatim. Its tables and the saved
part are in `review-cq-shelldrop1-evidence4/` beside this note.

---

Clean

**No exact Shell was wrong. Every exact result was right to its written step.** All chambers were hollow, the neck closed or opened at the expected width, and the Hole retained its wall. Across 24 exact cases on `ready8b` and the app document on the trial, volume, area and all three centre coordinates were within 0.475 of a 0.001 step. All 25 exact builds also passed STEP readback. The two app tests have a stale expectation for this document.

## Hand figures

Lengths are mm, volumes mm³ and areas mm². The Hole is diameter 2. Its reflection across YZ is at (−7,7), outside the stock. For one through bore the stock section A = 820 − π and perimeter P = 176 + 2π. With cavity section B and perimeter Q, V = 10A − 8B and S = 2A + 10P + 8Q. The floor replaces the area removed from the top.

My first calculation assumed square-ended chambers, as in the undrilled engine test. That gives B = 512 − 9π and Q = 128 + 6π. The drilled stock uses a rolling offset. At each neck mouth two radius-2 arcs about the stock corners meet on the centreline. Each sweeps asin(1/2) = π/6. Each mouth adds

- floor area E = 2∫₀¹(2 − √(4 − u²)) du = 4 − √3 − 2π/3 = 0.173554090,
- perimeter F = 2π/3 − 2 = 0.094395102.

Thus B = 512 − 9π + 2E and Q = 128 + 6π + 2F. Subtracting the cavity's first moments at Z = 6 from the drilled stock's at Z = 5 gives centre (24.183888299, 9.863981383, 4.098561336). The mouth additions together are centred at (25,10), the bore and collar at (7,7).

| Predicted body | V | S |
|---|---:|---:|
| Correct rolling offset | 4296.002 | 4632.855 |
| Right chamber solid | 6345.390 | 4120.100 |
| Left chamber solid, bore still through | 6119.196 | 3969.304 |
| Both solid | 8168.584 | 3456.549 |
| Collar missing, bore through floor only | 4094.940 | 4431.794 |
| Bore omitted, same rolling joins | 4101.223 | 4425.510 |
| Two bores | 4490.781 | 4840.201 |
| Both mouths stopped square | 4298.779 | 4631.345 |
| Full 2-wide straight slot through both inset walls | 4074.779 | 4823.345 |
| Top left closed with a 2 mm cap | 5264.147 | 5306.924 |

At width 2 the bridge should stay solid. At width 4.1, filling the required 10 × 0.1 × 8 passage between X = 20 and 30 would add 8 volume and remove 158.4 area, giving 4478.110 / 4667.876 on drilled stock. See `hand.md` and `alternatives.tsv`.

## The app document on both trees

I built the tagged model with `MeshEngine::build_within` and 120 CPU seconds. Both documents had identical bytes. The Hole and Mirror stages each measured 8168.584073 / 3456.548668 with 15 faces. History omitted no feature.

| Build | Route | V | S | Centre | Faces |
|---|---|---:|---:|---|---:|
| ready8b 87a241f3 | Exact | 4296.001879089 | 4632.855436775 | (24.183888299, 9.863981383, 4.098561336) | 33 |
| Trial 2b67b30c | Exact | 4296.001879089 | 4632.855436775 | (24.183888299, 9.863981383, 4.098561336) | 33 |

Both have two upward floors at Z = 2, spanning Y = 2 to 18. Face 23 on the left spans X = 2 to 18.267949 and measures 227.899220. Face 32 on the right spans X = 31.732051 to 48 and measures 256.173554. These agree with 256 + E − 9π and 256 + E.

The bore wall runs from Z = 0 to 10 at R1, area 62.831853. The collar stands from Z = 2 to 10 at R3, area 150.796447. Its top annulus measures 25.132741. At X = 7, Z = 5.123, the section crosses the collar at Y = 4, 6, 8, 10. Both sides are 2 thick. At X = 25 the only crossings are Y = 9 and 11.

Each STEP file was 37,113 bytes and read back as one 33-face body, V = 4296.001879087 and S = 4632.855436782. Its six cylindrical surfaces have radii 1, 3 and four times 2. Evidence is in `ready_faces.tsv`, `trial_faces.tsv`, the corresponding `_cuts.tsv` files, `walls.tsv` and `step.tsv`.

## Side cases on ready8b

Default neck width 2, centre Y = 10, wall 2, pick (12,7). Each V / S pair below is **both the built and hand figure** at 0.001. E means exact, T triangles. Every T gave “the exact kernel could not offset the shell walls inward by 2 mm”, with 1 mm substituted for wall 1.

| Hole and pick | Route | V / S | Hollow |
|---|---|---:|---:|
| None, (12,7) | T | 4104.000 / 4424.000 | 2/2 |
| None, (5,5), model and direct engine | T | 4104.000 / 4424.000 | 2/2 |
| (7,7), with or without YZ Mirror | E | 4296.002 / 4632.855 | 2/2 |
| (37,7), with or without YZ Mirror | E | 4296.002 / 4632.855 | 2/2 |
| (7,7) and (37,7), separate Holes | E | 4490.781 / 4840.201 | 2/2 |
| (7,7) mirrored about X = 25 to (43,7) | E | 4490.781 / 4840.201 | 2/2 |

| Change | No Hole, route and V / S | Hole (7,7), with and without YZ Mirror | Hollow |
|---|---:|---:|---:|
| Width 1 | T 4004.000 / 4424.000 | E 4198.442 / 4631.517 | 2/2 |
| Width 2 | T 4104.000 / 4424.000 | E 4296.002 / 4632.855 | 2/2 |
| Width 3.9 | T 4294.000 / 4424.000 | E 4464.034 / 4655.135 | 2/2 |
| Width 4 | T 4304.000 / 4424.000 | E 4471.310 / 4667.876 | 2/2 |
| Width 4.1 | E 4302.800 / 4646.400 | E 4470.110 / 4826.276 | 2/2 |
| Width 6 | E 4280.000 / 4616.000 | E 4447.310 / 4795.876 | 2/2 |
| Wall 1, width 2 | T 2368.000 / 4696.000 | E 2441.956 / 4886.195 | 2/2 |
| Three chambers, two necks | T 6256.000 / 6736.000 | E 6445.225 / 6946.366 | 3/3 |
| Neck centre Y = 6 | T 4104.000 / 4424.000 | E 4296.002 / 4632.855 | 2/2 |

For wall t and width w I used inset squares of side 20 − 2t, cavity depth 10 − t, collar radius 1 + t and slot width g = max(0, w − 2t). Each open slot adds (10 + 2t)g to the inset square areas. For rolling corners I also integrated the four corner strips per neck to min(t,w/2) as above. I counted hollow chambers by vertical sections and checked the floors separately. At width 4 the section had no passage. At 4.1 the inner crossings were 9.95 and 10.05, at 6 they were 9 and 11. The connected chambers share one floor.

`ready.tsv` gives all 33 builds, 24 exact and 9 triangles, including the direct engine control. `restored.tsv` reproduced it byte for byte. The largest exact STEP readback errors were 1.21e-8 in volume and 1.38e-8 in area, rounded up.

## Why the Hole changes the route

`needs_planar_mitres` in `vendor/csg_brep_model/src/ops.rs:631–664` selects intersecting offset planes for the all-flat concave stock. That path branches at `p2.rs:441` before the new region selection and fails here with kernel code 1001. The bore makes the stock curved, selecting the rolling offset. The mirrored copy misses the stock.

On the drilled document I traced three finite regions. At (24.5,11,2.380952381) the third region's boundary lay directly on the stock side, distance 0 against a required 2 less 0.00001. `cavity_regions` dropped region 2 and kept regions 1 and 0. Both chamber floors survived.

With only `ad86991e` removed the document returned triangles, V = 4298.441709 and S = 4630.037218, and STEP omitted it with the old reason. Restoring the commit restored the exact result. Separately, reversing the corner choice made the drilled case approximate and the plain case exact with rolling mouths, 4101.223 / 4425.510 as predicted. See `diagnosis.tsv`, `trace.log` and `swap.log`.

**For the two export tests**, the undrilled document at either pick still exercises the intended omission. At (12,7) I also confirmed approximate history with no omitted feature and the old STEP reason. The drilled document supplies a positive export case.

## Runs

22 December 2026 PST, starts from `date`. Serial release offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, probe CPU limit 1800 seconds. Counts are test functions. The first seven runs used the model probe, the last the engine's named neck test.

| Run | Start | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|---:|
| ready | 02:15:16 | 0 | 1 | 0 | 0 | 18 |
| trial | 02:15:34 | 0 | 1 | 0 | 0 | 5 |
| noK | 02:15:45 | 0 | 1 | 0 | 0 | 24 |
| trace | 02:16:25 | 0 | 1 | 0 | 0 | 20 |
| swap | 02:16:45 | 0 | 1 | 0 | 0 | 8 |
| restored | 02:17:27 | 0 | 1 | 0 | 0 | 41 |
| trial_final | 02:18:08 | 0 | 1 | 0 | 0 | 2 |
| finish | 02:18:10 | 0 | 1 | 0 | 0 | 2 |

**Not run.** No app tests, window, demos, whole crates or standalone kernel or facade tests. I exercised STEP through the engine. No requested measurement was skipped and no sandbox step was refused.

Both `git status --short` outputs were empty. Nothing committed or left running. Started Tue Dec 22 02:13:52 PST 2026. Finished Tue Dec 22 02:19:41 PST 2026.
