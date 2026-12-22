# Review DD, the probe after its second read: findings 2 and 3 of `chamfersize1` round 9 are `main`'s too. The reviewer's report (Codex), 2026-12-22

Saved by the architect at 07:01, verbatim from its `read3/report.md` (review DD in its own Codex session,
sandbox on, 06:56 to 06:59; its last message is the same text). Its two tables are beside this note as
`review-dd-chamfersize1-third-probe-A.tsv` and `-B.tsv`. The message it answers is
`review-dd-chamfersize1-third-probe-message.md`.

---

Finding 3 — `main`'s too. At 90°, width 1.5, Size 1.49999, both return exact 36374.999 against 36375.003 mm³ and lose the same face.
Finding 2 — `main`'s too. A plain 0.0075 mm step patterned at (100000,100000,100000) gives both trees 8 zero-area triangles, 6 overused edges and 4 unbalanced edges.

Your reading of finding 1 is right. Of 108 rows in `follow.tsv`, 47 hold on both, 39 miss on main’s plain triangles and trial link 2, 18 miss on both plain routes, and four miss only on main. Zero miss only on trial.

## A. The sliver

**A1. Right angles.** I extruded (0,0), (20,0), (20,w), (16,10), (0,10) by 200. The curved alternative leaves (20,w) on a radius 5 arc from 30° to 90°, then runs vertically to y = 10. The upright at (20,0) loses 100 S² mm³ where the cut fits. Both trees agree except in the split row below. Values are mm³ with doubt rounded for display here.

| Neighbour | Width | Size | Hand | Built ± doubt | Route |
|---|---:|---:|---:|---:|---|
| Straight | 1.5 | 1.49995 | 36375.01499975 | 36375.01499975 ± 4e−10 | Exact |
| Straight | 1.5 | 1.49999 | 36375.00299999 | 36374.99899999 ± 4e−10 | Exact |
| Straight | 1.5 | 1.5 | 36375 | 36375 ± 4e−10 | Exact |
| Straight | 1.5 | 1.50001 | No fit | 36375.001751 ± 0.000751 | Exact |
| Straight | 1.50000667 | 1.5 | 36375.002668 | 36375 ± 4e−10 | Exact |
| Curved | 1.5 | 1.49995 | 33949.261191 | 33949.638715 ± 228.684122 | Main plain |
| Curved | 1.5 | 1.49995 | 33949.261191 | 33955.519593 ± 254.454077 | Trial link 2 |
| Curved | 1.5 | 1.49999 | 33949.249191 | 33949.246673 ± 0.000002792 | Exact |
| Curved | 1.5 | 1.5 | 33949.246191 | 33949.246192 ± 0.000002792 | Exact |
| Curved | 1.5 | 1.50001 | No fit | 33949.246461 ± 0.000754 | Exact |
| Curved | 1.50000667 | 1.5 | 33949.251967 | 33949.250288 ± 0.000002792 | Exact |

**A2. Main’s own law.** I used the straight stocks of read 2. For setback d, Size = d tan(a/2) and the loss is 100 d² sin(a). All four builds were exact with doubt about 4e−10 mm³. Three miss.

| Angle | Short by mm | Size mm | Hand mm³ | Main mm³ |
|---|---:|---:|---:|---:|
| 120° | 0.00005 | 2.597989609 | 41207.729416 | 41207.729416 |
| 120° | 0.00001 | 2.598058891 | 41207.719024 | 41207.714674 |
| 150° | 0.00005 | 5.597889609 | 42388.155853 | 42388.115800 |
| 150° | 0.00001 | 5.598038891 | 42388.149853 | 42388.141843 |

**A3. The body itself loses the sliver.** I counted kernel faces, edges and vertices separately on both trees. The straight 90° control at 1.49995 has 8/18/12. At 1.49999 both have 7/15/10, as at equality. The rails run from z = 0 to 200 at (18.50001,0) and (20,1.49999). The latter joins straight to (16,10), skipping (20,1.5). That removes another ½ × 4 × 0.00001 × 200 = 0.004 mm³.

Trial reports one unmeasured target, zero on the control. The consumed face has **no rail to measure**. The surviving rail is at Size. In `vendor/csg_brep_model/src/tess.rs:1969–2010` pass 3 measures the surviving side. In `ops.rs:817`, `let Some(r) = &rail.stats else { continue };` skips the missing measurement. Line 832 returns the unmeasured count as success.

## B. The displayed mesh

Two copies along X, spacing 60. Far means all three position fields set to 100000 before Pattern. Counts use f32 positions welded by coordinate. Overused means more than two uses, unbalanced means unequal opposite directions. All returned meshes had zero singly used edges.

| Body | Place | Main / trial | Triangles | Zero area | Overused | Unbalanced |
|---|---|---|---:|---:|---:|---:|
| Step | Origin | Plain / plain | 40 | 0 | 0 | 0 |
| Step | Far | Plain / plain | 40 | 8 | 6 | 4 |
| Step with −2° draft | Far | Plain / plain | 40 | 4 | 4 | 2 |
| Chamfer 1.49625 | Origin | Exact / exact | 40 | 0 | 0 | 0 |
| Chamfer 1.49625 | Far | Plain / link 2 | 56 | 12 | 8 | 4 |
| Chamfer 1.49 | Far | Exact / exact | 40 | 0 | 0 | 0 |
| Chamfer 1.499 | Far | Plain / link 2 | 56 | 18 | 14 | 6 |
| Finding 2 Loft, 1.99 | Origin | Trial link 3 | 640 | 0 | 0 | 0 |

The step changes x from 10.00375 to 9.99625 at y = 8 on a 12 mm extrusion. Both x values round to the same f32 at 100 m. The exact control uses A1’s straight outline with w = 1.50375 and height 12. Both trees reject its far exact surface at Size 1.49625, then return defective triangles. The defect occurs without the chain. The original Loft’s link 3 picture is clean at the origin.

## Runs and limits

Starts from `date`, 2026-12-22 PST. All release, offline, four build jobs and test threads, one Cargo command at a time. Model probes used one harness thread and `MeshEngine::build_within` with 120 CPU seconds. The engine topology probe separately counted the raw B-rep. All runs exited 0 with zero failures.

| Probe | Main start / seconds | Trial start / seconds | Passed per tree |
|---|---|---|---:|
| Model probe | 06:57:00 / 2 | 06:57:02 / 1 | 2 |
| Model control | 06:57:29 / 2 | 06:57:31 / 1 | 1 |
| Engine topology | 06:57:54 / 1 | 06:57:55 / 1 | 1 |

`A.tsv` and `B.tsv` include controls. An extra Fillet 2 / Chamfer 1.99 box failed to close its corner on both trees at both places, so it supplied no mesh. I did not repeat the full review, run app or vendor tests, or open a window. No sandbox refusal occurred.

`git status --short` was empty on both `reviewS` dfa8c3d7 and `reviewSm` cac12ebf. Nothing of mine is still running.

