# Review CA of shellexact1, second read at `6d65471f`: the Codex reviewer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

Clean — I found no loss of work or new wrong part or number on `6d65471f` compared with `main` at `e2e08ca6`, and finding 4 is closed.

## Finding 4 and what held

Import either `parts/bare-taper.step` or `parts/bare-straight.step`. On the +X wall at (23, 40, 0), make a normal Ø4 blind Hole 5 mm deep. Both files gave the same results.

| Measurement | By hand | Main | First read `7f9ee8b8` | Head |
|---|---:|---:|---:|---:|
| Volume (mm³) | 87190.501480262 | 87190.501 | 87190 | 87190.501 |
| Area (mm²) | 13498.878182606 | 13498.878 | 13500 | 13498.878 |

Over 0 ≤ y ≤ 80, integrating (32 + 0.35y)(16 + 0.175y) gives 87253⅓ mm³. The caps and four sloping walls give 512 + 1800 + 160(46√(1 + 0.0875²) + 23√(1 + 0.175²)) mm². The Hole subtracts 20π mm³ and adds 20π mm² because the floor replaces the entry disk. Main never lost these digits. The head restores the 0.001 step for both quantities.

I reopened the first read’s 16 saved parts on the head. The probe output matched `7f9ee8b8` byte for byte, including the face and edge names and the results of rebuilding saved picks. I found no new document failure.

## Repair removed

In a private copy of `6d65471f` I reversed only `7230daf1` in the facade copied to `lab/facade`. Both tests failed on content. After reapplying the patch I compared the restored file byte for byte with the original and reran both suites.

```text
thread 'query::tests::closed_rim_trim_gap_matches_dense_distance_at_both_ends' (299754239) panicked at lab/facade/src/query.rs:599:17:
closed rim trim_gap 8.918378e-2 vs dense at trim samples 1.785916e-6 (diff +8.918e-2)

thread 'imported_flat_spline_body_with_hole_holds_hand_digits' (299759488) panicked at crates/engine/tests/shellexact1.rs:753:5:
assertion `left == right` failed: hole volume error 2.241e0
  left: 10.0
 right: 0.001
```

## Adjacent probes

**(a) Rim position and shape.** Gaps below are in mm. I sampled 2,049 points per nonempty trim knot span. For imported rims I started from 256 edge samples and iterated along the tangent, checking endpoints separately. For constructed arcs and segments I used their geometry directly. Each row gives the maximum across the indicated edges.

| Rim | Head | Dense |
|---|---:|---:|
| Taper +X | 4.52837e−10 | 4.52838e−10 |
| Straight +X | 4.38624e−10 | 4.38620e−10 |
| −X and +Z, both imports | 4.52997e−10 | 4.52996e−10 |
| Oblique through cut, both imports | 7.08814e−12 | 7.09909e−12 |
| Two semicircles, both imports | 7.33373e−12 | 7.33373e−12 |

Rotating the 3D seam of a Ø4 Hole on a bilinear box face by 0°, 17°, 90°, 179° and 271° gave 1.785916e−6 at every angle, matching the dense check. The old search gave 0.05428 to 0.08918. Moving the blind Hole to −X or +Z or cutting it with two extruded semicircles kept the hand figures above on both builds. A Ø4 through cut along X at y = 40 removes 184π mm³ and adds (184 − 8√1.030625)π mm². Hand values 86675.280285 and 13988.584694 displayed as 86675.28 and 13988.585 on both builds.

**(b) Nearly closed edges and a return.** For circular arcs with end separations 1e−9, 1e−6 and 1e−3, the head reported 3.43e−14, 2.52e−14 and 3.40e−14 against dense 2.13e−14, 2.13e−14 and 1.82e−14. The exact gaps are zero. A 20 mm hairpin with legs 0.001 apart and a matching trim gave 0.001 against zero on both revisions. Choosing the wrong leg overstates uncertainty. At a sampled point the curved search only considers points on the edge, so a missed minimum can only increase the distance.

**The overall gap can be too small.** In `read2/probes.rs`, moving the first interior trim control point by 2e−6 on the 1e−3 arc gave 6.89712e−7 against dense 7.22312e−7. A narrow bend at parameter 0.49 gave 5e−6 against 9.95768e−6. Both peaks fell between samples. A 0.001 chord with a 1e−6 detour at 1/16 passed all seven straightness checks. The chord shortcut returned 1.08e−19 where projection onto the segments gives 9.99872e−7 even at a trim sample. These synthetic pairs expose a risk of excess precision in both branch revisions. Main lacks this gap calculation. I found no saved part or displayed error from them.

**(c) Periodic surface.** I shifted a full rim trim by one eighth of a period across the u seam of a radius-10 cylinder. Every evaluation succeeded. Both searches gave 9.73e−14 against dense 1.78e−15 and analytic zero. This exercised the query directly on a curved surface.

**(d) Cost.** I counted 3D curve evaluations inside each version of `trim_gap` on the same inputs. The two oblique cuts tied for heaviest at 740,920 → 752,586 each (+11,666, 1.57%). The obround went from 736,037 to 749,564. Each Hole went from 319,061 to 324,059. Each unpromoted Shell stayed at 288. Across 20 bodies and 440 edge–face pairs the total rose from 2,983,790 to 3,033,057 (+1.65%). Only the two Hole gaps changed. None of the 39 gate bodies called this query.

**(e) Baselines.** All four stage 2 tables passed, covering promoted Shells and controls, unpromoted digits, the tapered Cut and triangle counts. Double still went from 7,264 display triangles to 28, and its bare Loft from 5,236 to 12. All 39 recorded bodies matched with none skipped.

## Runs

Release, offline, four build jobs and four test threads. Seconds are from `date` on December 19, 2026 PST. The volume gate counts bodies.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Facade library `query::` | 0 | 1 | 0 | 0 | 2 |
| `kernel_seam_trims` and `face_width` | 0 | 3 | 0 | 0 | 60 |
| Full engine, no fail fast | 0 | 473 | 0 | 0 | 434 |
| Model tracked round trips and volumes | 0 | 2 | 0 | 0 | 384 |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 232 |
| Seven app guard groups | 0 | 39 | 0 | 0 | 120 |
| Repair removed, facade | 101 | 0 | 1 | 0 | 211 |
| Repair removed, engine | 101 | 0 | 1 | 0 | 30 |
| Restored facade query | 0 | 1 | 0 | 0 | 6 |
| Restored engine `shellexact1` | 0 | 5 | 0 | 0 | 17 |
| Instrumented Shell table | 0 | 1 | 0 | 0 | 4 |
| Instrumented model volumes | 0 | 13 | 0 | 0 | 298 |

The first direct link of the main probe failed to resolve dependencies (exit 1, 4 s). The private Cargo replay with main’s engine sources and unchanged dependencies succeeded (exit 0, 19 s). The instrumented import probe exited 0 in 95 s. Dense checks pushed some builds past their first CPU allowance, so I used uninstrumented engine display results for all figures. Evidence is in `read2/`.

**Windows and omissions.** No windows started, so no `quit` was needed. I did not repeat the first read’s GUI checks. No second-read probe was skipped. I did not run the full facade, kernel, model or app suites, merged-tree tests or demos.

`git status --short` was empty in `agyD`. I changed no worktree source or vendor files. No commits.
