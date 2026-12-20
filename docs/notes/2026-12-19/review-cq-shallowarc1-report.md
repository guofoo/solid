# Review CQ of shallowarc1 on trial 4e4d8471 against main 3965e2f1: the reviewer's report (Codex, sandbox on, 18:29 to 21:46), 2026-12-19

Saved by the architect from the reviewer's `report.md`. Its probes, tables and logs are in `review-cq-shallowarc1-evidence/`.

---

**Not clean.** Review CQ of `shallowarc1` on `4e4d8471` against `3965e2f1`. The trial accepts a synthetic 2 mm Shell with a 2.08 mm floor. The first parent refuses it. I found no loss of work or newly wrong number in the tracked parts or the real arc builds.

Started Sat Dec 19 18:29:22 PST 2026. Finished Sat Dec 19 21:46:09 PST 2026.

## Blocking finding — a wrong offset passes between samples

In `vendor/csg_brep_model/src/ops/shell_check.rs`, `face_samples` at line 321 checks a fixed grid, an interior point and edge stations. At lines 506–538, `verify` accepts a face when those points match one parent. A spline can change both position and normal between them.

Start with a centred 40 × 40 × 10 mm box, open +Z, wall 2. The floor should be at z = −3 over a 36 × 36 square. Its volume by hand is 16000 − 36² × 8 = 5632 mm³. Keep the trims and replace the cavity floor with a degree-4 tensor spline. In each normalized parameter put a span from 0.10 to 0.15 with multiplicity four at its ends. Raise the middle control point of that patch by 0.08 / 0.375² mm. This leaves every edge and the interior sample unchanged.

At (−13.5, −13.5) the floor reaches z = −2.92. All 26 samples miss the plane by at most 2.23 × 10⁻¹⁵ mm. The parent reads as a plane and the cavity carrier is unreadable. The kernel integrates **5632.073728 mm³**, exactly the extra 0.073728 mm³ predicted by integrating the bump. Moving its centre from ⅛ to ¼ in both parameters puts it on a sample and both revisions refuse it.

| Additional synthetic case | Built | Required by hand | Trial |
|---|---:|---:|---|
| Same bump with a centred through bore of radius 15.5, 16 grid points survive, 21 samples | 5781.299379 mm³ | 5781.225651 mm³ | Accepts |
| Extend the bump across the floor in one direction and bow both corresponding edges with degree-4 splines | 5634.764800 mm³ | 5632 mm³ | Accepts |
| Put the bump on the parent underside alone, leaving the candidate flat | 1.92 mm at the peak | 2 mm | Accepts |

The first parent refuses all three. Both refuse the spline ridge at ¼. These are synthetic inputs to `verify`. I did not establish a user command that generates these deformations. The reproducer is `synthetic5.rs`, with `fifth.py`, `trial_synthetic.log` and `main_synthetic.log`. I would keep these cases as regression tests and require a bound over the spline spans before accepting an unrecognized surface. A denser fixed grid leaves the same gap.

## Replay and margins

I integrated the circular height fields by 2,048-panel Simpson quadrature, using the rationalized drop from the crown and an inner radius reduced by the signed wall. I subtracted the cavity over its actual width and depth. For the 40 × 20 × 10 outline bowed out 0.001 mm with wall 2, volumes are in mm³.

| Open faces | First parent | Trial | Hand | Trial display |
|---|---:|---:|---:|---|
| +Z | 3392 | 3392.056427431 | 3392.056427444 | 3392.06 |
| ±Z | 2240 | 2240.003867627 | 2240.003867639 | 2240 |
| ±Z and +X | 1920 | 1920 | 1920.001934486 | about 1920 |

The first two inner walls moved from 18 to 18.001 mm. The third still falls back to triangles at 18 mm. Bowed inward with three openings gave 1919.998067827 against 1919.998067819.

Of 72 builds, the same 60 as the engineer’s became exact, all within half a displayed step. Three stayed exact and nine stayed triangles. The largest exact midspan error among the 60 was 8.29 × 10⁻⁹ mm. The display mesh alone missed by up to 0.000116 mm.

**The TSV is reproducible.** Printing the successful comparisons inside `matches_parent_sampled` reproduced all 66 rows of `stage2_accepted_faces.tsv` to its precision. The report differs in 28 kinds, 29 counts, 51 distances and 48 angles. Maximum distance was 4.97156 × 10⁻¹⁰ mm and maximum angle 3.75687 × 10⁻¹¹ rad. Zero exceeded half of either limit. Display chords 0.01, 0.05 and 0.2 mm gave identical face tables. One and four concurrent facade test workers gave the same decisions and maxima.

**Near the limit outside the 60.** On a 5 mm cube, wall 0.5, bows ±0.00003, one or two ends open, four angles reached 93.17–96.45% of the limit. Inward with two ends open reached 9.64521 × 10⁻¹¹ rad, volume 44.999972000532 against 44.999972000614. No chord or worker variation flipped these cases.

The six unreadable-parent cases at chord 40 and bow ±0.00001 passed. Worst raw volume was 1920.002301 against 1920.000019, displayed 1920. In 312 additional builds, 192 became exact, including 62 with unreadable parents. Their largest midspan error was 2.74 × 10⁻⁸ mm. No newly exact result missed a written step. All 19 exact results outside one step were unchanged at chord 200. For example, bow +0.00002, one end open, wall 5 gave 230499.999856 against 230500.013776, displayed 230500 at step 0.001 on both.

## Tracked parts and CPU

All 1,345 tracked files opened. The 109 Shell rows in `main_parts.tsv` and `trial_parts.tsv` match byte for byte in route, volume, area, formatted size and volume, area text and reason. One suppressed row made no Shell call. Both initial builds of `shelled-fillet.solid` timed out to triangles at 2337.786899 mm³, 4679.998059 mm², “about 2400 mm3”. Both final display replies were exact at 2337.569251 mm³ and 4679.327292 mm².

Process CPU seconds from user plus system time, measured inside 108 exact Shell calls and separately around ten refusals of the same candidate.

| Work | First parent | Trial |
|---|---:|---:|
| Tracked Shell calls | 17.857234 + 0.086600 | 11.699212 + 0.060209 |
| Ten refused checks | 0.058003 + 0.000031 | 0.593475 + 0.000893 |

No tracked face used the fallback. I would draw no speedup conclusion from single passes on a shared machine. For the refusal, shell a regular 64-gon of radius 100 extruded 30, closed, wall 2. Translate and rotate the candidate as in `many.rs` so all 132 faces miss the 66 parents. Both refuse. Verification alone cost 5.80 versus 59.44 ms CPU per refusal, about 10.2×. The timed check excluded face logging.

## Take-outs and runs

The complete first-parent file removes the new unit tests too. With that file both engine tests failed on offset verification, including all 60 table rows. Restoring just the old `verify` while retaining the tests and helpers failed the shallow-arc unit test. The cylinder/cone test calls the helper directly and stayed green. Making that helper return false as well failed both, the second on the good cylinder.

| Release, offline, serial runs | Exit | Passed | Failed | Ignored |
|---|---:|---:|---:|---:|
| Facade | 0 | 49 | 0 | 10 |
| Engine | 0 | 490 | 0 | 0 |
| Model, first run stopped early | 101 | 211 | 1 | 2 |
| Model, whole rerun with `--no-fail-fast` | 0 | 919 | 0 | 4 |
| Seven guards | 0 | 44 | 0 | 0 |
| Volume gate, bodies | 0 | 39 | 0 | 0 |
| Engine take-out | 101 | 0 | 2 | 0 |
| Old verifier with helpers | 101 | 1 | 1 | 0 |
| Old verifier and disabled helper | 101 | 0 | 2 | 0 |

The first model run timed out on `pillow-v1.solid`, Chamfer 1, giving about 191560.578374 against 191555.398. The volume gate matched 191555.397846 and the test passed on the full rerun. The fixture has no Shell. `runs.tsv` lists every probe exit too. Early synthetic setups failed on spline domain, owner and tolerance metadata. The final paired runs supplied all three and completed all six cases.

## Changelog and scope

The replay figures hold. “Carrier refit”, “cause A” and “cause C” need plain wording. The three-opening result depends on the bow and size. I would say that Shell now keeps the slight curve in the one- and two-opening example, that some three-opening parts still lose it and that extremely shallow arcs can still become straight.

Skipped all demos, window and GPU checks under N-531. Zero requested table cells needed a window. I used the holed trim option and skipped a separate diagonal strip. I did not run the full app or standalone kernel suites, another compiler, or the unrelated commands in the 704-cell study. Both worktrees are clean. Nothing remains running, committed or published by this review.

