Convex flat Shells now use the intersection of inset support planes, keeping open planes at the rim. **Zero written misses in 6,094 test rows** on `lofthex1`. Of these, 5,016 built and 1,078 were refused. No passing baseline row became a refusal. The baseline CPU limit left 143 rows unpaired.

## mitretopo2

Merged `scalestock1` as `0f76018e0`. Only `docs/DECISIONS.md` conflicted and I took it from `main`. The code comparison with `0f59c2a6` was empty. Commit `e829b45f1` adds nine cases, bringing `shell_flush` to 79 rows. The 13 triangle builds passed raw, claimed-error, written-step and seam checks. Disabling `mesh_engine.rs:1060–1061` for the extrusion tag broke the claimed bound on 12, all except Draft 0.5/0.05. Single 0.05/0.5 wrote 92938 at step 1 against 92939.113146 mm². Restored green.

```
thread 'a_step_at_a_slope' (344885568) panicked at crates/model/tests/shell_flush/main.rs:133:5:
```

The 19 model tests, 185 engine units and 58 source guards passed. `git status --short` was empty at `e829b45f16e511e3055327b99254851be49ddcda`, the head of `mitretopo2` and base of `lofthex1`.

## 0. Cause

I intersected the built triangles with a horizontal ray through each side midpoint direction, then measured the inner hit perpendicular to the outer support plane. Side 2, counting from zero, gave these thicknesses in mm before repair.

| Stock | 0.1 below rim | Mid-height | Requested |
|---|---:|---:|---:|
| Leaning 22 → 14 | 0.479744 | 0.500000 | 0.5 |
| Centered 22 → 14 | 0.500000 | 0.500000 | 0.5 |
| Leaning 20 → 26 → 16 | 1.502712 | 2.000000 | 2 |
| Centered 20 → 26 → 16 | 1.790691 | 2.000000 | 2 |

The normal foot near the opening falls beyond the finite wall. The sweep’s tangent facet ends early where another normal clips it. The straight frustum holds, but a second band alone can clip the facet. In the three-section part the middle is a junction, so I also checked the upper band halfway up at z = 18, where side 2 measured 2 mm. The repair restores the requested rim thicknesses. See `h-rim.tsv` and `h-fixedrim.tsv` for 72 samples each.

## 1. Routes

- Polygon sketches → Loft → Shell reaches convex erosion when the preview has planar faces and no prism solution. The table includes triangles, rectangles, pentagons and hexagons, two through four sections, centered and leaning, widening and narrowing. A straight prism can bypass the cutter. The final exact route can replace a triangle preview.
- A 32-sided sketch → Extrude → Draft → Shell has 34 support planes, exceeding the direct builder’s 32. It reaches the same convex arm.
- A straight L Loft with a 4 mm arm reaches box erosion after the arm fills. Its aligned facets reach the opening because independent square offsets do not trim one another. Of 96 such previews, 89 built at the integrals and seven retained their existing closure or covered-opening refusals.
- Two shallow triangular Lofts bypassed the cutter for sampled hollowing. Their raw volumes missed by 17.070 and 12.338 mm³. I added a separate check for straight sections, the emitted band layout, coplanar triangle pairs and supporting planes. It leaves the display threshold and Loft matching unchanged.

## 2. Table

`shell_loft` builds documents. The independent arithmetic clips a polygon on each plane, sums signed pyramid volumes and subtracts the opening footprints from the area. It brackets cavity disappearance and tests 99% of that wall alongside 0.05, 0.5 and 2 mm. The main matrix crosses four openings with scales 0.1, 1 and 10, at the origin, 1 m away and rotated 17° about X. Returned figures must be within their written steps and raw integrals within 1e-6 at unit scale.

| Version | Exact | Triangles | Refused | Outside step |
|---|---:|---:|---:|---:|
| Base measured | 720 | 4,034 | 1,197 | 1,817 |
| Head paired | 720 | 4,189 | 1,042 | 0 |
| Head full | 720 | 4,296 | 1,078 | 0 |

Of 1,817 misses, 1,793 now build correctly and 24 have a covered opening. All 2,937 written passes stayed within step, including 133 previously outside the raw check. Another 179 refused builds now pass. The head refusals comprise 1,062 covered openings, four closure failures and 12 filled spans. The test computes coverage independently on the convex stock and names the seven orthogonal exceptions.

| Hexagon | Wall | Opening | Base V | Head V | Plane V | Head A |
|---|---:|---|---:|---:|---:|---:|
| Two | 0.5 | Top | 2047.968 | 2048.081 | 2048.080951 | 8236.954 |
| Two | 2 | Both | 5528.993 | 5530.568 | 5530.568274 | 5955.997 |
| Three | 0.5 | Top | 2327.827 | 2328.878 | 2328.878250 | 9374.720 |
| Three | 2 | Top | 8664.016 | 8678.818 | 8678.818347 | 8907.184 |
| Three | 1 | Bottom | 4197.373 | 4198.451 | 4198.450661 | 8528.586 |
| Three | 1.5 | Both | 5328.467 | 5339.517 | 5339.517321 | 7476.770 |

Volumes are mm³ and areas mm². Both steps are 0.001. See `h-before.tsv`, `h-after.tsv`, `h-six.tsv`, `h-moves.tsv`, `h-before-misses.tsv` and `h-unmeasured.tsv`. The tool column describes the preview. The route column describes the final answer.

## 3. Take-outs

Removing the convex intersection alone failed the leaning matrix and hexagon tests. Removing only the shallow-panel check failed its own test. All five passed after restoration.

```text
thread 'hexagons_at_the_open_rim' (345453081) panicked at crates/model/tests/shell_loft/main.rs:123:17:
two/0.5/Top raw [2047.9676665098013, 8234.423676303584], expected [2048.0809513187014, 8236.954387568578], wrote 2047.968 at 0.001 for measure 0
thread 'shallow_bands_are_flat_even_below_the_display_crease' (345443992) panicked at crates/model/tests/shell_loft/main.rs:123:17:
shallow/3 raw [1437.8427073896164, 56832.62320599708], expected [1420.7727304545115, 56844.35066082899], wrote 2000 at 1000 for measure 0
```

## 4. Controls

The 1,348 tracked files gave 1,527 identical entries on both revisions, including empty documents and roots without a solid. There were 719 exact builds, 88 triangle builds and 87 errors. Routes, raw and shown figures, errors, steps and sentences matched byte for byte in `h-baseparts.tsv` and `h-headparts.tsv`. The comparison `h-parts.diff` is empty.

## 5. CPU cost

The 5,951 paired builds took 2,717.287 CPU seconds before and 61.583 after. All 6,094 on the head took 63.214 CPU seconds, with a maximum of 0.130. The baseline 32-sided draft at wall 0.05, top open, took 1,845.343 CPU seconds and refused. The wall 0.5 build was still running at the probe’s 3,600 CPU-second cutoff. I left it and the remaining 142 baseline draft rows unmeasured. The only other completed build over 60 was the centered four-section pentagon at scale 0.1, top open and wall 4.758225, refused after 74.958 CPU seconds.

## 6. Far out

With sketch frames 1 km and 100 km out, the first hexagon writes 2048.081 mm³ and 8236.954 mm² at 0.001. At 100 km the raw volume is 2048.080947531 against 2048.080951319, a 0.000003787 mm³ difference for `mitrefar1`. These two measurements are separate from the test counts. See `h-far.tsv`.

## 7. Changelog

A 2 mm Shell open at the top of a Loft through hexagons of radii 20, 26 and 16 mm, each 12 mm higher and 4 mm farther across, now reads 8678.818 mm³ instead of 8664.016 mm³.

The reported hexagon problem is gone on this head. I left the changelog for integration.
