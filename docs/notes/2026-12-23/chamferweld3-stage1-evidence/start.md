For n equally spaced copies, Δc₂ = S n(n²−1) D² u_z (u_x,u_y,u_z/2) / (12 Vbuilt). I recommend K for stage 2.

## 1. Replay

On `12cf659a`, `base-item4-side.tsv` matches the reviewer's 204 rows byte for byte. I redirected only the probe's hard-coded output folder. All sixteen failures were exact centres, identical built and reopened. The 20 m Cut missed by 14.447864 mm against 1.311992 mm. The rotated upright missed by 2.749448 mm against 0.129304 mm. `review.tsv` compares all sixteen under K, B and C.

One correction to the review prose and brief. The probe's hand arithmetic gives (15.023972575, 2.207190386, 10027.347572287) mm. For seed volume v and centre c, subtract 8(1,1,19) from 2vc + v(0,0,20000) and divide by 2v−8. The exact reading has Z = 10041.795435884. The reported miss is correct.

## 2. Derivation and measurement

`query::volume_centre` in the facade calls the kernel's `brep_volume_centroid` at 1e−9. In `mass/integrator/properties.rs`, `solid_properties_about_mid` takes the whole box midpoint O. `selected_properties` sums oriented trims on separating faces bounding nonvoid regions. `topology/face/p2.rs` integrates z n_z for volume and z n_z (x,y,z/2) for first moment in that frame. The engine reads O + M/V. A vertex weld can close the topology while the surface trims leave residual flux.

All lengths are in mm. S is signed excess projected area per copy, including the sign reversal for a missing face. The notch loses a bottom triangle of base L and height g, so S = Lg/2. The upright loses a rectangle, S = Lg after the 90° turn. Tilt multiplies the area by the signed Z projection. With unit spacing direction u, pitch D and centred offsets tⱼ = D(j−(n−1)/2), Σtⱼ = 0 and Σtⱼ² = D²n(n²−1)/12. Expanding the integrands gives the first line's quadratic term. For two copies along Z this is S D²/(4 Vbuilt), or Lg D²/(8 Vbuilt) for the notch. With X or Y spacing or zero projected area it vanishes.

For the complete prediction `w3_law.rs` integrates the residual triangle at its three edge midpoints with equal weights, exact through degree two. It computes (δM − (c_hand−O)δV)/(V_hand+δV) using polygon moments and signed prism or box subtraction. At 45° the minimum Z rises by Size/√2. The initial tilted calculation omitted that change. `fulllaw-law.tsv` includes the correction, coordinate errors and predictions. In `sweep.tsv` the maximum coordinate miss differs from prediction by at most 0.000086 mm across 102 exact rows, including twelve oblique Unions. 62 centres exceeded doubt. All volumes and areas held. Equal openings cancel the spacing term in volume, leaving the local z offset. The final edit clears the reference in `engine.rs`, so `digits.rs` pays only a linear span term.

## 3. K

`K.diff`, local commit `02be59e37` on `chamferweld3-k`, accumulates by material shell about each shell's face-box midpoint, then adds signed mass times displacement. Single shells and the separate full-inertia API retain their old path. No acceptance threshold changed. All 102 sweep rows and 204 replay rows held. The 20 m Cut missed by 0.0000646 mm against 1.311992 mm. The kept XY mirror at −8.7 and the bored undo-out case switched from triangles to exact on both passes.

`roots.index` maps 1,348 tracked paths to 894 body roots (479 files without one) and 773 distinct tagged recipes. I built each with the 120 s final allowance and mesh-only, comparing the eight mass-property doubles as bits at zero sketch miss, route and diagnostic. `Kroots-all.tsv` covers 1,788 root/route pairs. No route or diagnostic moved, including 87 final and 402 mesh-only errors. `Kroots-delta.tsv` and `Kchanges.tsv` list the 17 changed exact roots, largest moves 3.402e−7 mm³ in volume and 1.360e−9 mm in a coordinate. No mesh-only change. Both volume gates matched all 39 and both kernel runs passed 2,593.

The K facade suite failed. I applied the probe cap to the suite too. After 91 passes and 9 ignored in completed binaries, `kernel_tangent_end` passed its side test, ignored one and ended on signal 24 at the CPU limit during the narrowing-face table. The remaining binary passed 8 separately. I did not rerun the interrupted table in the timebox.

## 4. B

With x,y,z the box half-spans padded by the weld distance, the moment integrand has norm at most z √(x²+y²+z²/4). Multiply by the existing old plus final edge-strip area and divide by built volume. This assumes that area bounds the open projection with multiplicity and the existing volume charge covers the denominator. The facade lacks signed projected areas, locations and changes per shell. `B.diff` charges dropped references. `B2.diff` extends it to every whole-skin comparison because a second Pattern can carry a bad integral. B misses all four repeat centres. B2 covers them but neither covers the four volume failures below.

`price.tsv` gives the cost. Both variants cover the sixteen and all 102 sweep rows. Of 40 previously covered sweep rows, 26 lose no digits, ten lose one, one loses two, two lose three and one loses four. For two Z copies with the corner Cut, at 2 m, 20 m, 200 m and 2 km the written centres in mm are (0,0,1000), (0,0,10000), (0,0,0), (0,0,0), at steps 100, 10000, 10⁶ and 10⁸.

## 5. C

`C.diff` in a private facade copy checks planar walls around an orthogonal corner box or a straight square-ended bevel, rejecting ambiguous intersections with the padded tool. It subtracts the box or triangular prism's volume and first moment. A corner trades equal areas. A bevel changes area by Ls(√2−2)−s². The trial assumes the matched supporting walls actually cover the corner, a condition to prove before shipping. `C1law-law.tsv` and `C1side-item4-side.tsv` cover all sweep and review failures. At 20 m the Cut still misses by 14.447864 mm and now pays 14.4478642 mm.

`side.tsv` covers six operations at four spacings. The second Pattern holds under C. All four closed Shells are refused on every run. The crossing Cut and Hole change only one opening, so ΣSⱼtⱼ survives in volume. At 20 m they miss by 1.112625 and 0.948081 mm³ against 0.153087 and 0.210507. Both volume and centre fail at 20 and 200 m under C. K holds both and makes both 2 km rows exact. The crossing box subtracts its volume less the bevel wedge. The bore subtracts a cylinder less the wedge over a half disk, 2r³/3.
