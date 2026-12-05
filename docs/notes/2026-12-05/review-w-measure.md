Hold — the exact window writes zero volume for a drilled ball, a centre outside a frustum, and a wrong last digit for crossed bores.

Review W, detached head `096ab411`. Figures below use mm, mm² and mm³. Paths to saved documents, unrounded results and captured windows are relative to this report. “Written bound” means the half-width supplied to the formatter. The actual words on screen are quoted separately.

## Findings, worst first

1. **CONFIRMED · wrong number · regression. A substantial exact body reads as empty.** Revolve a radius-12 semicircle around its diameter and subtract a Ø3 through cylinder, perpendicular to that axis and 10 mm off centre. Open `parts/ball-trim-pole.solid`, select Feature 4. Main writes **7147.2 mm³, 1899.4 mm²**. Head goes from “about 7150” to **“volume 0 mm3”, “area 0 mm2”**, without an approximation notice. Kernel **7147.237500465508**; new **128.537360347940 ±2.46724e−10**; independent **7147.237520722432**. Even the widened written bound, **±7018.700140117568**, ends 0.000020257 below the truth. The spherical face contributes only the two patches that the drill removed. Its signed area at the two orders is −27.441164187048894 and −27.44116418704899. The retained spherical area should be 4π12²−27.44116418705. Both orders agree to 13 decimal places on the wrong region. The cylindrical wall contributes the correct 117.234315198589. See `diag-sphere.log`, `oracles.log`, `windows/{main,head}/ball-trim-pole.ui`. The whole-sphere shortcut requires seams alone at `crates/engine/src/exact/measure.rs:636`. The loop path and area sign selection at lines 596 and 773 accept the two holes as the bounded region. `crates/engine/src/digits.rs:225` widens around that result. The captured frame shows a shaded, drilled ball at density 1 g/cm³ beside **Mass 0 g**, against 7.147237521 g. [GPU frame](windows/head-frames/ball-trim-pole.png). Picking the same spherical face gives **“Picked: 1 face, 0 mm2 in all”** on head and **1782.1 mm²** on main. The two unrounded face values are 27.441164187049 and 1782.116191621993; the retained face is 1782.116204280672 mm². See `face-measures.tsv`, `picked-ui.log` and [the face selection](windows/head-pick/ball-trim-pole-picked.png). A plane cut alone reproduces the complement fault: retain z≤3 of the same R12 ball. The kernel gives 4948.008341850, the new volume 2714.336052702 ±4.65e−10, and the spherical-cap formula π·15²(12−15/3) gives 4948.008429404. Main writes 4948.008; head writes 0. A separated mirror and a three-copy pattern of the drilled ball reproduce the failure. Three other drill orientations give a **negative** raw volume and silently revert to the kernel.
2. **CONFIRMED · wrong number · regression. The centre lies outside the body.** Create a 40-high frustum with radii 20 and 20.0000001, centred at the origin, `parts/shallow-1e-07.solid`. The kernel's axial centre is **+3.33333330e−8**. The new integral and the written bound give **+121.905043051 ±44.656122668**. Its true centre is **+3.33333333e−8**, by integrating yπr(y)² and by subtracting similar cones. Main writes (0,0,0). Head writes **(0,100,0)**. Even a radius difference of 0.00001 writes −0.01 instead of 0. The apex used as the integration reference at `measure.rs:484` can lie billions of mm away. The rounding term in the first moment uses only the body's diagonal at line 626. `digits.rs:233` does not compare the coordinates with the kernel centre. See `display.tsv` and `windows/head/shallow-1e-07.ui`.
3. **CONFIRMED · wrong number · regression. A crossed bore loses its correctly written hundredth.** Bore a 40×30×40 block along X and Y at radii 4 and 3. Offset the second axis 0.00001 along Z. `parts/cross-near-axis.solid`. Kernel **45350.055996897900**; new **45350.051747922691 ±5.887997e−9**; independent **45350.05601040144**. Head enlarges the bound to **±0.004248975209** and writes **45350.05**; main writes **45350.06**, as the hand integral rounds. The largest endpoint of the written interval is the kernel, already 0.000013504 too low. `digits.rs:225–232`. The negative offset reproduces it. See `parts/near-cross--1e-05.solid`, `oracles.log` and both windows.
4. **CONFIRMED · wrong number · translation regression.** A 40×20×30 block with a Ø7 bore, placed at X=1,000,000, `parts/million-radius-3.5.solid`. Kernel **23230.309799864608**, written **23230.309463046960 ±0.000339626619**, truth **23230.309799870500**. Its interval contains the truth but crosses the 0.3095 rounding boundary. Head writes **23230.309**, main **23230.31**. A Ø6 bore in 40.0000006×20×30 at the same location has kernel area **5520.442510665572**, new area **5520.442361154202 ±0.000149511370** after widening (raw ±0.000030986782), truth **5520.442510666159**. The written interval misses by 5.87e−10 mm² and head writes **5520.442** where main and the same local dimensions near the origin write **5520.443**. Its untuned 40-mm counterpart also misses the bound, although its printed area rounds correctly. See `parts/translate-case-1000000-plus.solid`, `parts/translate-case-size-twin.solid`, `digits.rs:225,449–462` and both captured windows. The formatter selects a decimal step from the width alone; it does not check whether the two endpoints round to the same digit.

5. **CONFIRMED · wrong number · existing Boolean fault persists through the new bound.** Two Ø10 through tools in 30×200×30 stock, centres 0.00003 apart, `parts/boolean-3e-5.solid`. Kernel **164292.036732073**; new **164292.036732051 ±2.20e−8**; truth **164291.976732051**. Both windows write **164292.037**. At 0.00001 the missed volume is 0.020. For concentric Ø10 and Ø10.00002, kernel **164292.036732073**, new **164292.036732051 ±2.20e−8**, truth **164291.973900135**. The B-rep has seven faces. Both integrals measure the stock with one bore. The recipe scan at `digits.rs:252–295` misses subtractive cylinders. The volume of the union of two through discs equals the height times their union area. The concentric case needs only the larger radius.
6. **CONFIRMED · wrong number · area.** Use a Hole and a two-instance linear pattern instead. At spacing 0.00001, `parts/same-pattern-1e-5.solid`, the volume allowance covers the merged sliver, while the surface area does not. Kernel **31926.105557698**, new area **31926.105674500 ±0.000116802265** after cross-checking, exact **31926.109474500**; window **31926.106**. The union perimeter is 2πr+4r asin(d/2r). Multiply by height and subtract two union openings from the stock surface. At `digits.rs:231–232` only volume gets the document-to-body allowance. Main shows the same area.
7. **CONFIRMED · wrong number · unresolved planar and grazing cuts.** `parts/step-near.solid` overlaps 30×20×30 stock by 0.00001 across a 30×30 face. Kernel **18000**, new **18000 ±1.808e−9**, truth **17999.991**. The window writes 18000 and “The cut removes no material”. At the outer tangent in `parts/wall-near-outside.solid`, kernel **24000**, new **24000.000000000004 ±2.403e−9**, truth **23999.99999733333**. The latter still rounds to the displayed 24000. The cross-check at `digits.rs:225` compares two integrals of the same deficient B-rep. Neither of these configurations enters `unresolved_drills`. The near-planar fault is present on main.
8. **CONFIRMED · wrong behaviour · inherited decision.** A corner notch 0.01×0.01×2 in a 100×100×100.000000055 block changes its displayed volume from **1000000.001 to 1000000**. The same panel says **“The cut removes no material”**. Final kernel **1000000.0003499999**, new **1000000.0003499998 ±1.007e−7**, truth **1000000.0003500000**. Both estimates confirm the loss of 0.0002. The threshold of 0.0005 at `crates/engine/src/combination.rs:56–65` straddles the rounding boundary. Both builds do this. `parts/decision-stock.solid` and `parts/decision-0.01.solid`, with before/after windows for both.
9. **CONFIRMED · wrong number · existing approximate estimator, separate from the new exact integral.** A radius-4 disc swept on a 90° arc of radius 20 has triangle volume **1578.134807391**, corrected **1582.156645377 ±0.753006779**, truth **1579.136704174**. The label says “about 1580”. The same sweep with a Ø2 end drill misses again. The almost-aligned equal crossed bores in `parts/saddle-1e-05.solid` give triangle volume **44826.564347549**, corrected **44963.524923410 ±140.360520238**, truth **44822.749561301**. The interval misses by 0.414842. Main and head use the facet correction on this route, at `crates/engine/src/digits.rs:365`. For these rows there is no accepted B-rep integral. See `parts/arc-sweep.solid`, `parts/arc-sweep-hole.solid` and `final-display.tsv`.

**Stage 0 decision under the engineer’s brief: No.** All 184 exact configurations in §2 return an empty unknown-face list. The new value differs from its reference by more than the stage limit of 0.0005 mm³ in 27 configurations. 22 raw volume intervals miss. Widening for the displayed number still leaves 11 misses. The brief requires every recognized row to pass.

| Brief item | Result |
| --- | --- |
| 1. Volume, area and centre with individual error bounds | Fails on a spherical trim and a shallow cone. |
| 2. True curve between surfaces | Corrects the ordinary crossed-bore control. A fitted-curve fallback and an exhausted Newton iteration can still yield an accepted point. |
| 3. Measured bound and disclosed fallback | Two orders agree on the wrong retained patch. Controls that explicitly return unknown fall back for the whole solid, with no indication in the window. |
| 4. Written digits, kernel cross-check, UI seam | The seam holds. The radius-3.5 translated example shows the screen can choose the wrong rounding bin even when the interval contains the hand value. |
| 5. Modeling decisions keep their existing input | Confirmed by reading and by comparing the corner-notch message on both builds. |
| 6. Worker, CPU and vendor | The integral is timed on the kernel worker. The branch has no change under `vendor/`. |

## 1. Replay of the author's claims

The requested offline release build and unfiltered `measure_table` both passed on the supplied head. There are **120 data rows, 110 with an accepted exact result and ten without**. The first hand-back refers to the earlier list. This head adds 16 pattern configurations. I excluded the column header from the row count. Of the added N3 cases four patterns report that the copy removes nothing. Six facet-table rows report that the body needs triangles. The test explicitly accepts those outcomes at `crates/model/tests/measure_table.rs:227`. Known ordinary rows check volume, the document hand tolerance and the width against 0.0005. N3 checks the written volume bound. Neither area nor first moment is tested by these assertions (lines 246–266). CPU of the benchmarked calls was 58.0 s for the kernel's separately requested 1e−9 integral and 1.4 s for the new integral. See `table.log`.

| Document and two checks | Kernel | New ± raw bound | Independent volume | Exact window |
| --- | ---: | ---: | ---: | ---: |
| Box 10×20×30. Multiply dimensions, or sum six face pyramids from the centre | 6000 | 6000.000000000001 ±6.01e−10 | 6000 | 6000 |
| Ball R10. Integrate π(R²−y²) over its diameter, or integrate 4πr² dr | 4188.790204786391 | 4188.790204786391 ±4.19e−10 | 4000π/3 = 4188.790204786391 | 4188.79 |
| Frustum (6,2,15). Integrate the squared linear radius, or subtract similar cones of heights 22.5 and 7.5 | 816.814089933453 | 816.814089933346 ±1.27e−10 | 260π = 816.814089933346 | 816.814 |
| Box 40×20×30 with one long R2 round. Remove a 2×2 prism and restore a quarter cylinder, or integrate the rounded section in strips | 23965.663706171370 | 23965.663706143609 ±3.19e−9 | 24000−40(4−π) = 23965.66370614359 | 23965.664 |
| Crossed through cylinders, R10×40 less r2 | 12316.306491368287 | 12316.306202262551 ±1.83e−9 | 12316.30620226256 | 12316.306 |

For the cross, write k=r/R and integrate 4√(R²−z²)√(r²−z²) from −r to r. Substituting z=r sin θ and reducing to complete elliptic integrals gives (8R/3)[(R²+r²)E(k)−(R²−r²)K(k)]. The power series in k² gave K(0.2)=1.5868678474541662 and E(0.2)=1.5549685462425291. Overlap 250.0644120966149. Separate direct Simpson integration of the chord product with that substitution gave 250.0644120966156, so both evaluations agree to 1e−9. The test's five printed references are the same to its six decimals. See `probes/parts.py`, `head-cap.tsv`, five `parts/replay-*.solid` and `windows/head/replay-*.ui`.

## 2. Real documents beyond the author’s choices

Each linked file opens as a part. K is the accepted kernel volume for an exact body and the plain triangle volume for a faceted body. M ± e is the new integral before presentation. W ± e is the final display worker’s value with the document’s sketch allowance. A dash means that the route produced no exact integral or no body. Intervals were checked with the unrounded numbers. A matrix row is a part and feature ID, so the two independent roots count separately. Saved inputs with the same mathematical figure are separate configurations. The five replay rows count once here. A dash in the last column means I did not capture that root in a separate hidden-window reading. The gate fixtures and designer stage reads are separate populations.

**209 root configurations:** 173 of 184 exact written volume bounds held. 162 of 184 raw volume bounds contained their document reference. 19 of 22 final approximate bounds held. 3 roots were refused. Area and centroid checks are separate below.

### Five replay controls

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [replay-ball](parts/replay-ball.solid) | 4188.790204786391 | 4188.790204786391 ± 4.1888e-10 | 4188.790204786391 ± 4.1888e-10 | 4188.790204786391 | yes / yes | volume 4188.79 |
| [replay-box](parts/replay-box.solid) | 6000 | 6000.000000000001 ± 6.0068e-10 | 6000.000000000001 ± 6.0068e-10 | 6000 | yes / yes | volume 6000 |
| [replay-cone](parts/replay-cone.solid) | 816.8140899334526 | 816.8140899333461 ± 1.2702e-10 | 816.8140899333461 ± 1.2702e-10 | 816.8140899333462 | yes / yes | volume 816.814 |
| [replay-cross](parts/replay-cross.solid) | 12316.30649136829 | 12316.30620226255 ± 1.8292e-09 | 12316.30620226255 ± 1.8292e-09 | 12316.30620226256 | yes / yes | volume 12316.306 |
| [replay-fillet](parts/replay-fillet.solid) | 23965.66370617137 | 23965.66370614361 ± 3.1916e-09 | 23965.66370614361 ± 3.1916e-09 | 23965.66370614359 | yes / yes | volume 23965.664 |

### Drills, intersections and tangencies

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [ball-bore](parts/ball-bore.solid) (triangles) | 6045.382579567671 | — | 6066.549551465609 ± 2.5461 | 6066.016171565556 | — / yes | about 6070 |
| [breakout](parts/breakout.solid) | 23015.94328649617 | 23015.94328649606 ± 4.7513e-09 | 23015.94328649606 ± 4.7513e-09 | 23015.94328649606 | yes / yes | volume 23015.943 |
| [cone-apex-bore](parts/cone-apex-bore.solid) | 1334.129680224524 | 1334.129680224466 ± 2.1469e-10 | 1334.129680224466 ± 2.1469e-10 | 1334.129680224465 | yes / yes | volume 1334.13 |
| [cone-bore](parts/cone-bore.solid) (triangles) | 1332.436995126202 | — | 1334.559587892326 ± 2.4379 | 1334.129680224465 | — / yes | about 1330 |
| [cone-cross-0](parts/cone-cross-0.solid) | 2056.730762839684 | 2056.730763500855 ± 3.9038e-10 | 2056.730763500855 ± 3.9038e-10 | 2056.730763500855 | yes / yes | volume 2056.731 |
| [cone-cross-2.2](parts/cone-cross-2.2.solid) | 2067.840370300102 | 2067.840362343518 ± 3.9038e-10 | 2067.840362343518 ± 3.9038e-10 | 2067.840362343518 | yes / yes | volume 2067.84 |
| [conical-tool](parts/conical-tool.solid) | 5194.099853937823 | 5194.099853935123 ± 9.0765e-10 | 5194.099853935123 ± 9.0765e-10 | 5194.099853935124 | yes / yes | volume 5194.1 |
| [conical-tool-cross](parts/conical-tool-cross.solid) | 4858.555064812947 | 4858.555064800717 ± 7.6609e-10 | 4858.555064800717 ± 7.6609e-10 | 4858.555064800721 | yes / yes | volume 4858.555 |
| [cross-block](parts/cross-block.solid) | 45317.53370183126 | 45317.53369608989 ± 5.9547e-09 | 45317.53369608989 ± 5.9547e-09 | 45317.53369608988 | yes / yes | volume 45317.534 |
| [frustum-bore](parts/frustum-bore.solid) | 1393.689040948797 | 1393.689040948771 ± 2.5486e-10 | 1393.689040948771 ± 2.5486e-10 | 1393.689040948772 | yes / yes | — |
| [grazing](parts/grazing.solid) | 23999.91569789847 | 23999.91569789847 ± 2.4256e-09 | 23999.91569789847 ± 2.4256e-09 | 23999.91569789847 | yes / yes | volume 23999.916 |
| [primitive-torus-bore](parts/primitive-torus-bore.solid) (triangles) | 1171.264193382753 | — | 1183.189006462609 ± 16.378 | 1179.014610846883 | — / yes | about 1200 |
| [sphere-revolved-bore](parts/sphere-revolved-bore.solid) | 6066.016171569348 | 6066.016171565563 ± 7.7915e-10 | 6066.016171565563 ± 7.7915e-10 | 6066.016171565556 | yes / yes | volume 6066.016 |
| [tangent](parts/tangent.solid) (triangles) | 22431.19663054216 | — | 22429.8941098483 ± 1.3025 | 22429.2036732051 | — / yes | about 22430 |
| [torus-arcs-bore](parts/torus-arcs-bore.solid) | 1179.014610854183 | 1179.014610846881 ± 4.8934e-10 | 1179.014610846881 ± 4.8934e-10 | 1179.014610846883 | yes / yes | volume 1179.015 |
| [torus-bore](parts/torus-bore.solid) (triangles) | 1175.953144058219 | — | 1180.50151490031 ± 2.3031 | 1179.014610846883 | — / yes | about 1180 |
| [torus-revolved-arcs](parts/torus-revolved-arcs.solid) | 2131.834550633561 | 2131.834550635299 ± 4.1685e-10 | 2131.834550635299 ± 4.1685e-10 | 2131.834550635301 | yes / yes | — |

### Finishing, shell, draft, rib and revolve

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [all-corner](parts/all-corner.solid) | 9822.265361922568 | 9822.2653619305 ± 1.3022e-07 | 9822.2653619305 ± 1.3022e-07 | 9822.265361880023 | yes / yes | — |
| [draft-pocket](parts/draft-pocket.solid) | 17594.78401356405 | 17594.78401356493 ± 2.0693e-09 | 17594.78401356493 ± 2.0693e-09 | 17594.78401356493 | yes / yes | volume 17594.784 |
| [fillet-axial-bore](parts/fillet-axial-bore.solid) | 23188.33300464479 | 23188.33300466015 ± 1.1214e-08 | 23188.33300466015 ± 1.1214e-08 | 23188.33300466013 | yes / yes | volume 23188.333 |
| [fillet-with-bore](parts/fillet-with-bore.solid) (triangles) | 23620.69980788431 | — | 23620.8681450544 ± 0.58644 | 23620.93163126233 | — / yes | about 23620 |
| [quarter-1mm](parts/quarter-1mm.solid) | 706.8583470579676 | 706.8583470577026 ± 6.3139e-10 | 706.8583470577026 ± 6.3139e-10 | 706.8583470577034 | yes / yes | volume 706.858 |
| [quarter-thin](parts/quarter-thin.solid) (triangles) | 14.125158273448 | — | 14.13973654221317 ± 0.014578 | 14.13716694115407 | — / yes | about 14.1 |
| [rib](parts/rib.solid) | 219357.8875421058 | 219357.8875411188 ± 5.2546e-07 | 219357.8875411188 ± 0.0050803 | 219357.8875183835 | **MISS** / yes | volume 219357.9 |
| [round-rim-chamfer](parts/round-rim-chamfer.solid) | 6165.899181449286 | 6165.899181445565 ± 8.3203e-10 | 6165.899181445565 ± 8.3203e-10 | 6165.899181445568 | yes / yes | volume 6165.899 |
| [round-rim-fillet](parts/round-rim-fillet.solid) | 6231.659467367139 | 6231.659467357695 ± 8.3919e-10 | 6231.659467357695 ± 8.3919e-10 | 6231.659467357696 | yes / yes | volume 6231.659 |
| [shelled-fillet](parts/shelled-fillet.solid) | 2337.569250765818 | 2337.569250803111 ± 1.5236e-07 | 2337.569250803111 ± 1.5236e-07 | 2337.569250752492 | yes / yes | volume 2337.569 |
| [trihedral-ball-patch](parts/trihedral-ball-patch.solid) | 23830.69242809154 | 23830.69242807797 ± 4.1201e-08 | 23830.69242807797 ± 4.1201e-08 | 23830.69242805789 | yes / yes | volume 23830.692 |
| [two-radii-chain](parts/two-radii-chain.solid) | 23781.19105061892 | 23781.19107550875 ± 1.2864e-07 | 23781.19107550875 ± 1.2864e-07 | 23781.19107554589 | yes / yes | volume 23781.191 |

### Sweeps and lofts, including imported spline surfaces

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [arc-sweep](parts/arc-sweep.solid) (triangles) | 1578.134807391293 | — | 1582.156645376515 ± 0.75301 | 1579.136704174297 | — / **MISS** | about 1580 |
| [arc-sweep-hole](parts/arc-sweep-hole.solid) (triangles) | 1536.761561003938 | — | 1540.634813672747 ± 0.83063 | 1537.736756831132 | — / **MISS** | about 1540 |
| [circle-square-loft](parts/circle-square-loft.solid) (triangles) | 1870.514778693322 | — | 1874.246967403383 ± 7.4993 | 1871.305658723459 | — / yes | about 1900 |
| [circle-square-loft-hole](parts/circle-square-loft-hole.solid) (triangles) | 1807.762643915015 | — | 1811.494832625076 ± 7.4993 | 1808.473805651663 | — / yes | about 1800 |
| [nurbs-loft](parts/nurbs-loft.solid) | 1876.808021415473 | 1876.808021415276 ± 4.3494e-10 | 1876.808021415276 ± 4.3494e-10 | 1876.808021415276 | yes / yes | — |
| [nurbs-loft-hole](parts/nurbs-loft-hole.solid) | 1865.525984373785 | 1865.525984373139 ± 4.5399e-10 | 1865.525984373139 ± 4.5399e-10 | 1865.525984373139 | yes / yes | volume 1865.526 |
| [ph-spline](parts/ph-spline.solid) | 3199.999999990123 | 3200.000000000001 ± 5.1025e-10 | 3200.000000000001 ± 5.1025e-10 | 3200 | yes / yes | — |
| [ph-spline-cut](parts/ph-spline-cut.solid) | 3174.861360301913 | 3174.861360311799 ± 5.5713e-10 | 3174.861360311799 ± 5.5713e-10 | 3174.861360311798 | yes / yes | — |
| [ph-spline-end-hole](parts/ph-spline-end-hole.solid) | 3162.857418851981 | 3162.857418861684 ± 5.6755e-10 | 3162.857418861684 ± 5.6755e-10 | 3162.857418861681 | yes / yes | volume 3162.857 |
| [ph-spline-hole](parts/ph-spline-hole.solid) (triangles) | 3170.883386088296 | — | 3175.371803671269 ± 14.77 | 3174.861360311798 | — / yes | — |

### Position, size and separate pieces

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [hundred-metres](parts/hundred-metres.solid) | 39999999996.85841 | 39999999996.85841 ± 0.0040165 | 39999999996.85841 ± 0.0040165 | 39999999996.85841 | yes / yes | volume 39999999996.86 |
| [million-radius-1](parts/million-radius-1.solid) | 23937.16814692713 | 23937.16836236793 ± 0.00021041 | 23937.16836236793 ± 0.00021544 | 23937.1681469282 | **MISS** / yes | volume 23937.168 |
| [million-radius-1.5](parts/million-radius-1.5.solid) | 23858.62833059153 | 23858.62838966119 ± 0.00033755 | 23858.62838966119 ± 0.00033755 | 23858.62833058846 | yes / yes | — |
| [million-radius-2](parts/million-radius-2.solid) | 23748.67258771639 | 23748.67256056713 ± 1.7751e-05 | 23748.67256056713 ± 2.7149e-05 | 23748.67258771282 | **MISS** / yes | — |
| [million-radius-2.5](parts/million-radius-2.5.solid) | 23607.3009183012 | 23607.30121088304 ± 0.00043361 | 23607.30121088304 ± 0.00043361 | 23607.30091830128 | yes / yes | — |
| [million-radius-2.75](parts/million-radius-2.75.solid) | 23524.83411114494 | 23524.83396465129 ± 0.00019976 | 23524.83396465129 ± 0.00019976 | 23524.83411114454 | yes / yes | — |
| [million-radius-3.1](parts/million-radius-3.1.solid) | 23396.18589198068 | 23396.1863187007 ± 0.00076934 | 23396.1863187007 ± 0.00076934 | 23396.18589198004 | yes / yes | — |
| [million-radius-3.2](parts/million-radius-3.2.solid) | 23356.60182454631 | 23356.60194635362 ± 0.0004266 | 23356.60194635362 ± 0.0004266 | 23356.60182454481 | yes / yes | — |
| [million-radius-3.25](parts/million-radius-3.25.solid) | 23336.33855192488 | 23336.33840151729 ± 0.00044547 | 23336.33840151729 ± 0.00044547 | 23336.33855192916 | yes / yes | volume 23336.338 |
| [million-radius-3.3](parts/million-radius-3.3.solid) | 23315.7611200249 | 23315.7612434718 ± 0.000276 | 23315.7612434718 ± 0.000276 | 23315.76112004814 | yes / yes | — |
| [million-radius-3.5](parts/million-radius-3.5.solid) | 23230.30979986461 | 23230.30946304696 ± 0.00033963 | 23230.30946304696 ± 0.00033963 | 23230.3097998705 | yes / yes | volume 23230.309 |
| [million-radius-4](parts/million-radius-4.solid) | 22994.69035084665 | 22994.69014614717 ± 0.00024011 | 22994.69014614717 ± 0.00024011 | 22994.69035085127 | yes / yes | — |
| [million-radius-4.5](parts/million-radius-4.5.solid) | 22727.65497529014 | 22727.65517908244 ± 0.00073626 | 22727.65517908244 ± 0.00073626 | 22727.65497529613 | yes / yes | volume 22727.66 |
| [million-radius-5](parts/million-radius-5.solid) | 22429.20367319974 | 22429.20376701375 ± 0.00033942 | 22429.20376701375 ± 0.00033942 | 22429.2036732051 | yes / yes | — |
| [million-radius-5.5](parts/million-radius-5.5.solid) | 22099.33644457636 | 22099.3365041888 ± 0.00060953 | 22099.3365041888 ± 0.00060953 | 22099.33644457818 | yes / yes | — |
| [parted](parts/parted.solid) | 21600 | 21600 ± 2.3274e-09 | 21600 ± 2.3274e-09 | 21600 | yes / yes | volume 21600 |
| [placed-million](parts/placed-million.solid) | 23434.51332235085 | 23434.5134468461 ± 0.00073945 | 23434.5134468461 ± 0.00073945 | 23434.51332235384 | yes / yes | volume 23434.51 |
| [placed-zero](parts/placed-zero.solid) | 23434.51332234665 | 23434.51332235384 ± 2.6207e-09 | 23434.51332235384 ± 2.6207e-09 | 23434.51332235384 | yes / yes | — |
| [tiny](parts/tiny.solid) (triangles) | 1e-06 | — | 1e-06 ± 1.0392e-17 | 1e-06 | — / yes | about 0 |
| [translate-case-1000](parts/translate-case-1000.solid) | 23434.51332234665 | 23434.51332235384 ± 3.6894e-09 | 23434.51332235384 ± 3.6894e-09 | 23434.51332235384 | yes / yes | — |
| [translate-case-100000](parts/translate-case-100000.solid) | 23434.51332234671 | 23434.5133348138 ± 1.2904e-05 | 23434.5133348138 ± 1.2904e-05 | 23434.51332235384 | yes / yes | — |
| [translate-case-1000000-plus](parts/translate-case-1000000-plus.solid) | 23434.51368234989 | 23434.51380684828 ± 0.00073945 | 23434.51380684828 ± 0.00073945 | 23434.51368235383 | yes / yes | volume 23434.51 |
| [translate-case-10000000](parts/translate-case-10000000.solid) (triangles) | 23435.2311468549 | — | 23434.73817160025 ± 0.49298 | 23434.51368235383 | — / yes | — |
| [translate-case-million-fraction](parts/translate-case-million-fraction.solid) | 23434.51368234952 | 23434.51352192117 ± 0.00066859 | 23434.51352192117 ± 0.00066859 | 23434.51368235383 | yes / yes | — |
| [translate-case-minus-million](parts/translate-case-minus-million.solid) | 23434.51368234701 | 23434.51371712285 ± 0.00017293 | 23434.51371712285 ± 0.00017293 | 23434.51368235383 | yes / yes | — |
| [translate-case-size-twin](parts/translate-case-size-twin.solid) | 23434.51368234665 | 23434.51368235384 ± 2.6216e-09 | 23434.51368235384 ± 2.6216e-09 | 23434.51368235383 | yes / yes | volume 23434.514 |
| [two-roots #1](parts/two-roots.solid) | 1320 | 1320 ± 1.3282e-10 | 1320 ± 1.3282e-10 | 1320 | yes / yes | — |
| [two-roots #2](parts/two-roots.solid) | 282.7433388231196 | 282.7433388230814 ± 3.827e-11 | 282.7433388230814 ± 3.827e-11 | 282.7433388230814 | yes / yes | volume 282.743 |

### Imported and repeated bodies

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [import-export-ball](parts/import-export-ball.solid) | 4188.790204809053 | 4188.790204786391 ± 4.1888e-10 | 4188.790204786391 ± 4.1888e-10 | 4188.790204786391 | yes / yes | volume 4188.79 |
| [import-export-cross](parts/import-export-cross.solid) | 12316.30649504082 | 12316.30620226255 ± 1.5334e-09 | 12316.30620226255 ± 1.5334e-09 | 12316.30620226256 | yes / yes | volume 12316.306 |
| [import-export-frustum](parts/import-export-frustum.solid) | 816.814089933451 | 816.8140899333461 ± 1.049e-10 | 816.8140899333461 ± 1.049e-10 | 816.8140899333462 | yes / yes | volume 816.814 |
| [import-hand-bracket](parts/import-hand-bracket.solid) | 96115.92092278411 | 96115.92055421465 ± 1.8705e-07 | 96115.92055421465 ± 0.00036857 | 96115.9205542155 | yes / yes | volume 96115.921 |
| [mirror-cross](parts/mirror-cross.solid) | 24632.61298295437 | 24632.61240452508 ± 6.9012e-09 | 24632.61240452508 ± 6.9012e-09 | 24632.61240452511 | yes / yes | volume 24632.612 |
| [mirror-fillet](parts/mirror-fillet.solid) | 12463.3189347585 | 12463.31893471538 ± 3.1887e-09 | 12463.31893471538 ± 3.1887e-09 | 12463.31893471539 | yes / yes | — |
| [mirror-pole](parts/mirror-pole.solid) | 14294.47500085841 | 257.0747206958853 ± 7.3259e-10 | 257.0747206958853 ± 14037 | 14294.47504144486 | **MISS** / **MISS** | volume 0 |
| [mirror-round](parts/mirror-round.solid) | 5541.769440978516 | 5541.769440932397 ± 1.0916e-09 | 5541.769440932397 ± 1.0916e-09 | 5541.769440932395 | yes / yes | volume 5541.769 |
| [pattern-cross](parts/pattern-cross.solid) | 36948.91947407644 | 36948.91860678767 ± 1.1011e-08 | 36948.91860678767 ± 1.1011e-08 | 36948.91860678767 | yes / yes | — |
| [pattern-fillet](parts/pattern-fillet.solid) | 18694.97840199387 | 18694.97840207308 ± 2.5785e-08 | 18694.97840207308 ± 2.5785e-08 | 18694.97840207309 | yes / yes | volume 18694.978 |
| [pattern-pole](parts/pattern-pole.solid) | 21441.71250105655 | 385.6120810438372 ± 1.1087e-09 | 385.6120810438372 ± 21056 | 21441.7125621673 | **MISS** / **MISS** | volume 0 |
| [pattern-round](parts/pattern-round.solid) | 5089.380098843714 | 5089.380098815464 ± 1.0715e-09 | 5089.380098815464 ± 1.0715e-09 | 5089.380098815464 | yes / yes | volume 5089.38 |

### Close geometry, trimmed faces, saddles and decision boundaries

| Part | K / triangles | M ± e | W ± e | Hand figure | Held (raw / written) | Actual window volume |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| [ball-trim-axial](parts/ball-trim-axial.solid) | 7092.210434554206 | -35.05994041697124 ± 1.0239e-10 | 7092.210434554206 ± 0.0062046 | 7092.210433084907 | **MISS** / yes | volume 7092.2 |
| [ball-trim-oblique](parts/ball-trim-oblique.solid) | 7092.21047189299 | -30.92438273196845 ± 1.0044e-10 | 7092.21047189299 ± 0.031068 | 7092.210433084907 | **MISS** / yes | — |
| [ball-trim-pole](parts/ball-trim-pole.solid) | 7147.237500465508 | 128.53736034794 ± 2.4672e-10 | 128.53736034794 ± 7018.7 | 7147.237520722432 | **MISS** / **MISS** | volume 0 |
| [ball-trim-transverse](parts/ball-trim-transverse.solid) | 7092.210584223323 | -14.38215199196081 ± 1.2998e-10 | 7092.210584223323 ± 0.04601 | 7092.210433084907 | **MISS** / yes | — |
| [boolean-1e-5](parts/boolean-1e-5.solid) | 164292.0367319878 | 164292.0367320509 ± 2.9991e-08 | 164292.0367320509 ± 2.9991e-08 | 164292.016732051 | **MISS** / **MISS** | — |
| [boolean-3e-5](parts/boolean-3e-5.solid) | 164292.0367320733 | 164292.036732051 ± 2.2035e-08 | 164292.036732051 ± 2.2035e-08 | 164291.976732051 | **MISS** / **MISS** | volume 164292.037 |
| [chart-0.0004](parts/chart-0.0004.solid) | 0.08 | 0.08 ± 1.4292e-12 | 0.08 ± 1.4292e-12 | 0.08 | yes / yes | — |
| [chart-0.0004-at-1000000](parts/chart-0.0004-at-1000000.solid) | 0.08 | 0.08 ± 1.4292e-12 | 0.08 ± 1.4292e-12 | 0.08 | yes / yes | — |
| [chart-0.0004-at-10000000](parts/chart-0.0004-at-10000000.solid) | 0.08 | 0.08 ± 1.4292e-12 | 0.08 ± 1.4292e-12 | 0.08 | yes / yes | — |
| [chart-0.0004-world-1000000](parts/chart-0.0004-world-1000000.solid) | 0.079999999999884 | 0.07999999999995 ± 9.3138e-08 | 0.07999999999995 ± 9.3138e-08 | 0.08 | yes / yes | — |
| [chart-0.0004-world-10000000](parts/chart-0.0004-world-10000000.solid) | 0.079999999999069 | 0.08000000000025 ± 7.451e-07 | 0.08000000000025 ± 7.451e-07 | 0.08 | yes / yes | — |
| [chart-0.0009](parts/chart-0.0009.solid) | 0.18 | 0.18 ± 7.2878e-13 | 0.18 ± 7.2878e-13 | 0.18 | yes / yes | — |
| [chart-0.0009-at-1000000](parts/chart-0.0009-at-1000000.solid) | 0.18 | 0.18 ± 7.2878e-13 | 0.18 ± 7.2878e-13 | 0.18 | yes / yes | — |
| [chart-0.0009-at-10000000](parts/chart-0.0009-at-10000000.solid) | 0.18 | 0.18 ± 7.2878e-13 | 0.18 ± 7.2878e-13 | 0.18 | yes / yes | — |
| [chart-0.0009-world-1000000](parts/chart-0.0009-world-1000000.solid) | 0.179999999999738 | 0.179999999999969 ± 4.6573e-08 | 0.179999999999969 ± 4.6573e-08 | 0.18 | yes / yes | — |
| [chart-0.0009-world-10000000](parts/chart-0.0009-world-10000000.solid) | 0.179999999997905 | 0.179999999998304 ± 7.4516e-07 | 0.179999999998304 ± 7.4516e-07 | 0.18 | yes / yes | — |
| [chart-0.0011](parts/chart-0.0011.solid) | 0.22 | 0.22 ± 1.4435e-12 | 0.22 ± 1.4435e-12 | 0.22 | yes / yes | — |
| [chart-0.0011-at-1000000](parts/chart-0.0011-at-1000000.solid) | 0.22 | 0.22 ± 1.4435e-12 | 0.22 ± 1.4435e-12 | 0.22 | yes / yes | — |
| [chart-0.0011-at-10000000](parts/chart-0.0011-at-10000000.solid) | 0.22 | 0.22 ± 1.4435e-12 | 0.22 ± 1.4435e-12 | 0.22 | yes / yes | — |
| [chart-0.0011-world-1000000](parts/chart-0.0011-world-1000000.solid) | 0.21999999999968 | 0.219999999999913 ± 4.6574e-08 | 0.219999999999913 ± 4.6574e-08 | 0.22 | yes / yes | — |
| [chart-0.0011-world-10000000](parts/chart-0.0011-world-10000000.solid) | 0.219999999997439 | 0.219999999999628 ± 7.4518e-07 | 0.219999999999628 ± 7.4518e-07 | 0.22 | yes / yes | — |
| [chart-0.002](parts/chart-0.002.solid) | 0.4 | 0.4 ± 4.0756e-14 | 0.4 ± 4.0756e-14 | 0.4 | yes / yes | — |
| [chart-0.002-at-1000000](parts/chart-0.002-at-1000000.solid) | 0.4 | 0.4 ± 4.0756e-14 | 0.4 ± 4.0756e-14 | 0.4 | yes / yes | — |
| [chart-0.002-at-10000000](parts/chart-0.002-at-10000000.solid) | 0.4 | 0.4 ± 4.0756e-14 | 0.4 ± 4.0756e-14 | 0.4 | yes / yes | — |
| [chart-0.002-world-1000000](parts/chart-0.002-world-1000000.solid) | 0.399999999999418 | 0.399999999999874 ± 4.6581e-08 | 0.399999999999874 ± 4.6581e-08 | 0.4 | yes / yes | — |
| [chart-0.002-world-10000000](parts/chart-0.002-world-10000000.solid) | 0.399999999995343 | 0.399999999999434 ± 1.4906e-06 | 0.399999999999434 ± 1.4906e-06 | 0.4 | yes / yes | — |
| [chart-0.02](parts/chart-0.02.solid) | 4 | 3.999999999999996 ± 4.0506e-13 | 3.999999999999996 ± 4.0506e-13 | 4 | yes / yes | — |
| [chart-0.02-at-1000000](parts/chart-0.02-at-1000000.solid) | 4 | 3.999999999999996 ± 4.0506e-13 | 3.999999999999996 ± 4.0506e-13 | 4 | yes / yes | — |
| [chart-0.02-at-10000000](parts/chart-0.02-at-10000000.solid) | 4 | 3.999999999999996 ± 4.0506e-13 | 3.999999999999996 ± 4.0506e-13 | 4 | yes / yes | — |
| [chart-0.02-world-1000000](parts/chart-0.02-world-1000000.solid) | 3.999999999994179 | 4.000000000000321 ± 4.6712e-08 | 4.000000000000321 ± 4.6712e-08 | 4 | yes / yes | — |
| [chart-0.02-world-10000000](parts/chart-0.02-world-10000000.solid) | 3.999999999953434 | 3.999999999994976 ± 7.4733e-07 | 3.999999999994976 ± 7.4733e-07 | 4 | yes / yes | — |
| [chart-0.2](parts/chart-0.2.solid) | 40 | 39.99999999999996 ± 5.5117e-12 | 39.99999999999996 ± 5.5117e-12 | 40 | yes / yes | — |
| [chart-0.2-at-1000000](parts/chart-0.2-at-1000000.solid) | 40 | 39.99999999999996 ± 5.5117e-12 | 39.99999999999996 ± 5.5117e-12 | 40 | yes / yes | — |
| [chart-0.2-at-10000000](parts/chart-0.2-at-10000000.solid) | 40 | 39.99999999999996 ± 5.5117e-12 | 39.99999999999996 ± 5.5117e-12 | 40 | yes / yes | — |
| [coax-intersection0](parts/coax-intersection0.solid) (triangles) | 164311.9035532235 | — | 164293.0799325299 ± 18.824 | 164291.9739001351 | — / yes | — |
| [coax-intersection1](parts/coax-intersection1.solid) | 164291.9739001574 | 164291.9739001351 ± 2.2036e-08 | 164291.9739001351 ± 2.2036e-08 | 164291.9739001351 | yes / yes | — |
| [coax-opposed-through-1](parts/coax-opposed-through-1.solid) | 164291.9739001574 | 164291.984372121 ± 0.31926 | 164291.984372121 ± 0.31926 | 164291.9739001351 | yes / yes | — |
| [coax-opposed-through-100](parts/coax-opposed-through-100.solid) | 164291.9739001574 | 164291.984372121 ± 0.31926 | 164291.984372121 ± 0.31926 | 164291.9739001351 | yes / yes | — |
| [coax-opposed-through-199](parts/coax-opposed-through-199.solid) | 164291.9739001572 | 164291.984372121 ± 0.31926 | 164291.984372121 ± 0.31926 | 164291.9739001351 | yes / yes | — |
| [coax-opposed-through-50](parts/coax-opposed-through-50.solid) | 164291.9739001574 | 164291.984372121 ± 0.31926 | 164291.984372121 ± 0.31926 | 164291.9739001351 | yes / yes | — |
| [coax-union0](parts/coax-union0.solid) | 164292.0367320733 | 164292.036732051 ± 2.2033e-08 | 164292.036732051 ± 2.2033e-08 | 164292.036732051 | yes / yes | — |
| [coax-union1](parts/coax-union1.solid) (triangles) | 164311.9663054179 | — | 164290.4591222564 ± 21.507 | 164292.036732051 | — / yes | — |
| [concentric](parts/concentric.solid) (refused) | — | — | — | 164291.9739001351 | — / — | — |
| [concentric-blind](parts/concentric-blind.solid) | 164292.0084577471 | 164292.0074104902 ± 0.31926 | 164292.0074104902 ± 0.31926 | 164292.0021744973 | yes / yes | volume 164292 |
| [concentric-tools](parts/concentric-tools.solid) | 164292.0367320733 | 164292.036732051 ± 2.2031e-08 | 164292.036732051 ± 2.2031e-08 | 164291.9739001351 | **MISS** / **MISS** | volume 164292.037 |
| [cross-near-axis](parts/cross-near-axis.solid) | 45350.0559968979 | 45350.05174792269 ± 5.888e-09 | 45350.05174792269 ± 0.004249 | 45350.05601040144 | **MISS** / **MISS** | volume 45350.05 |
| [cross-near-touch](parts/cross-near-touch.solid) | 45141.15068522525 | 45141.1506852333 ± 5.9094e-09 | 45141.1506852333 ± 5.9094e-09 | 45141.15068523438 | yes / yes | volume 45141.151 |
| [decision-0.009](parts/decision-0.009.solid) | 1000000.000388 | 1000000.000388 ± 1.0063e-07 | 1000000.000388 ± 1.0063e-07 | 1000000.000388 | yes / yes | volume 1000000 |
| [decision-0.01](parts/decision-0.01.solid) | 1000000.00035 | 1000000.00035 ± 1.0066e-07 | 1000000.00035 ± 1.0066e-07 | 1000000.00035 | yes / yes | volume 1000000 |
| [decision-0.012](parts/decision-0.012.solid) | 1000000.000262 | 1000000.000262 ± 1.0035e-07 | 1000000.000262 ± 1.0035e-07 | 1000000.000262 | yes / yes | — |
| [decision-0.015](parts/decision-0.015.solid) | 1000000.0001 | 1000000.0001 ± 1.0029e-07 | 1000000.0001 ± 1.0029e-07 | 1000000.0001 | yes / yes | — |
| [decision-0.018](parts/decision-0.018.solid) | 999999.9999020001 | 999999.999902 ± 1.0029e-07 | 999999.999902 ± 1.0029e-07 | 999999.999902 | yes / yes | — |
| [decision-0.023](parts/decision-0.023.solid) | 999999.999492 | 999999.9994920001 ± 1.008e-07 | 999999.9994920001 ± 1.008e-07 | 999999.999492 | yes / yes | — |
| [decision-stock](parts/decision-stock.solid) | 1000000.00055 | 1000000.00055 ± 1.0023e-07 | 1000000.00055 ± 1.0023e-07 | 1000000.00055 | yes / yes | volume 1000000.001 |
| [inclined-15-2](parts/inclined-15-2.solid) (triangles) | 36706.87321513405 | — | 37389.63084969919 ± 684.89 | 36752.87151025869 | — / yes | — |
| [inclined-30-0](parts/inclined-30-0.solid) | 37198.98301302228 | 37198.9830188843 ± 7.8255e-09 | 37198.9830188843 ± 7.8255e-09 | 37198.98301888428 | yes / yes | — |
| [inclined-30-4](parts/inclined-30-4.solid) | 37241.72489557936 | 37241.72490351839 ± 7.8332e-09 | 37241.72490351839 ± 7.8332e-09 | 37241.72490351857 | yes / yes | — |
| [inclined-30-7.99999](parts/inclined-30-7.99999.solid) (triangles) | 37365.02730864471 | — | 37694.88455148757 ± 330.27 | 37411.8871833562 | — / yes | — |
| [inclined-45-11.98](parts/inclined-45-11.98.solid) | 37699.10391585933 | 37699.1039073346 ± 5.2293e-09 | 37699.1039073346 ± 5.2293e-09 | 37699.10390733463 | yes / yes | — |
| [inclined-45-8](parts/inclined-45-8.solid) (triangles) | 37448.86962724393 | — | 37493.54159952646 ± 44.984 | 37496.01392785776 | — / yes | — |
| [inclined-67-6](parts/inclined-67-6.solid) | 37483.43902843264 | 37483.43899679537 ± 8.3535e-09 | 37483.43899679537 ± 8.3535e-09 | 37483.43899679542 | yes / yes | — |
| [inclined-67-8.00001](parts/inclined-67-8.00001.solid) (triangles) | 37495.79451543987 | — | 37540.97233642422 ± 45.416 | 37543.09800373465 | — / yes | — |
| [inclined-90-9.25](parts/inclined-90-9.25.solid) | 37617.01485725945 | 37617.01499343319 ± 5.5705e-09 | 37617.01499343319 ± 5.5705e-09 | 37617.01499343324 | yes / yes | — |
| [near-cross--1e-05](parts/near-cross--1e-05.solid) | 45350.05599690151 | 45350.05174792268 ± 5.8886e-09 | 45350.05174792268 ± 0.004249 | 45350.05601040144 | **MISS** / **MISS** | volume 45350.05 |
| [near-cross-0.0001](parts/near-cross-0.0001.solid) | 45350.05599680408 | 45350.0560103076 ± 5.8861e-09 | 45350.0560103076 ± 5.8861e-09 | 45350.05601030758 | yes / yes | — |
| [near-cross-0.001](parts/near-cross-0.001.solid) | 45350.05598739999 | 45350.0560009221 ± 5.8867e-09 | 45350.0560009221 ± 5.8867e-09 | 45350.0560009221 | yes / yes | — |
| [near-cross-0.01](parts/near-cross-0.01.solid) | 45350.05504868381 | 45350.0550623688 ± 5.8863e-09 | 45350.0550623688 ± 5.8863e-09 | 45350.05506236878 | yes / yes | — |
| [near-cross-0.1](parts/near-cross-0.1.solid) | 45349.96114049148 | 45349.96115416857 ± 5.8902e-09 | 45349.96115416857 ± 5.8902e-09 | 45349.96115416856 | yes / yes | — |
| [near-cross-1e-06](parts/near-cross-1e-06.solid) | 45350.05599689882 | 45350.05601040237 ± 5.8871e-09 | 45350.05601040237 ± 5.8871e-09 | 45350.05601040238 | yes / yes | — |
| [opposed-1e-5](parts/opposed-1e-5.solid) (refused) | — | — | — | 164292.016732051 | — / — | — |
| [opposed-3e-5](parts/opposed-3e-5.solid) (refused) | — | — | — | 164291.976732051 | — / — | — |
| [opposed-blind](parts/opposed-blind.solid) | 164292.0367321093 | 164292.0367320509 ± 0.31923 | 164292.0367320509 ± 0.31923 | 164292.034732051 | yes / yes | volume 164292 |
| [saddle-0](parts/saddle-0.solid) | 44822.74953958167 | 44822.74956131278 ± 5.9512e-09 | 44822.74956131278 ± 5.9512e-09 | 44822.74956131277 | yes / yes | — |
| [saddle-0.0001](parts/saddle-0.0001.solid) | 44822.74963309371 | 44822.74956033869 ± 6.1921e-09 | 44822.74956033869 ± 6.1921e-09 | 44822.74956033868 | yes / yes | — |
| [saddle-0.001](parts/saddle-0.001.solid) | 44822.74954171318 | 44822.74948232485 ± 6.186e-09 | 44822.74948232485 ± 6.186e-09 | 44822.74948232483 | yes / yes | — |
| [saddle-0.01](parts/saddle-0.01.solid) | 44822.74356199826 | 44822.74350458921 ± 6.1819e-09 | 44822.74350458921 ± 6.1819e-09 | 44822.7435045892 | yes / yes | — |
| [saddle-0.1](parts/saddle-0.1.solid) | 44822.32811347086 | 44822.32810503689 ± 6.1697e-09 | 44822.32810503689 ± 6.1697e-09 | 44822.32810503688 | yes / yes | — |
| [saddle-1.0](parts/saddle-1.0.solid) | 44799.08181497447 | 44799.08181826826 ± 6.1353e-09 | 44799.08181826826 ± 6.1353e-09 | 44799.08181826825 | yes / yes | — |
| [saddle-1e-05](parts/saddle-1e-05.solid) (triangles) | 44826.5643475488 | — | 44963.52492341036 ± 140.36 | 44822.74956130119 | — / **MISS** | about 45000 |
| [same-pattern-1e-5](parts/same-pattern-1e-5.solid) | 164292.0370225154 | 164292.036732051 ± 4.5657e-08 | 164292.036732051 ± 0.020736 | 164292.016732051 | **MISS** / yes | volume 164292 |
| [same-pattern-3e-5](parts/same-pattern-3e-5.solid) | 164292.0367325667 | 164292.0267319978 ± 0.95778 | 164292.0267319978 ± 1.0191 | 164291.976732051 | yes / yes | volume 164290 |
| [seat-0.002](parts/seat-0.002.solid) | 17352.83417596553 | 17352.83417596644 ± 2.2236e-09 | 17352.83417596644 ± 2.2236e-09 | 17352.83417596643 | yes / yes | — |
| [seat-0.02](parts/seat-0.02.solid) | 17352.90342458693 | 17352.90342458793 ± 2.2017e-09 | 17352.90342458793 ± 2.2017e-09 | 17352.90342458793 | yes / yes | — |
| [seat-1e-05](parts/seat-1e-05.solid) | 17352.83191415969 | 17352.83191433829 ± 0.045387 | 17352.83191433829 ± 0.045387 | 17352.8319141605 | yes / yes | volume 17352.8 |
| [shallow-0.001](parts/shallow-0.001.solid) | 50267.99577348129 | 50267.99577347008 ± 6.7078e-05 | 50267.99577347008 ± 6.7078e-05 | 50267.99577344747 | yes / yes | — |
| [shallow-1e-05](parts/shallow-1e-05.solid) | 50265.50759021594 | 50265.50759065468 ± 0.0067109 | 50265.50759065468 ± 0.0067109 | 50265.5075901821 | yes / yes | volume 50265.5 |
| [shallow-1e-07](parts/shallow-1e-07.solid) | 50265.48270879799 | 50265.48408407371 ± 0.67037 | 50265.48408407371 ± 0.67037 | 50265.4827087641 | yes / yes | volume 50270 |
| [sphere-plane-x-10](parts/sphere-plane-x-10.solid) | 142.4187796095732 | 142.4188669627382 ± 2.1214e-11 | 142.4188669627382 ± 8.7353e-05 | 142.4188669627373 | yes / yes | — |
| [sphere-plane-x-11.9](parts/sphere-plane-x-11.9.solid) | 0.375943424848285 | 0.375943920879628 ± 1.6155e-13 | 0.375943920879628 ± 4.9603e-07 | 0.375943920879576 | yes / yes | — |
| [sphere-plane-x-3](parts/sphere-plane-x-3.solid) | 2290.221753830751 | 2290.221044466963 ± 2.5999e-10 | 2290.221044466963 ± 0.00070936 | 2290.221044466959 | yes / yes | — |
| [sphere-plane-x0](parts/sphere-plane-x0.solid) | 3619.114736929667 | 3619.114736935429 ± 3.696e-10 | 3619.114736935429 ± 3.696e-10 | 3619.114736935442 | yes / yes | — |
| [sphere-plane-x10](parts/sphere-plane-x10.solid) | 7095.810694249642 | 603.1857894892405 ± 2.0198e-10 | 603.1857894892405 ± 6492.6 | 7095.810606908146 | **MISS** / yes | volume 0 |
| [sphere-plane-x11.9](parts/sphere-plane-x11.9.solid) | 7237.85353043447 | 30.15928947446257 ± 2.0271e-11 | 30.15928947446257 ± 7207.7 | 7237.853529950004 | **MISS** / yes | — |
| [sphere-plane-x3](parts/sphere-plane-x3.solid) | 4948.007720028526 | 2714.336052701582 ± 4954.2 | 2714.336052701582 ± 4954.2 | 4948.008429403924 | yes / yes | volume 0 |
| [sphere-plane-y-10](parts/sphere-plane-y-10.solid) | 142.4188669638679 | 142.4188669627374 ± 1.7296e-11 | 142.4188669627374 ± 1.7296e-11 | 142.4188669627373 | yes / yes | — |
| [sphere-plane-y-11.9](parts/sphere-plane-y-11.9.solid) | 0.375943920964681 | 0.375943920879586 ± 1.4945e-13 | 0.375943920879586 ± 1.4945e-13 | 0.375943920879576 | yes / yes | — |
| [sphere-plane-y-3](parts/sphere-plane-y-3.solid) | 2290.221044461025 | 2290.22104446696 ± 2.5334e-10 | 2290.22104446696 ± 2.5334e-10 | 2290.221044466959 | yes / yes | — |
| [sphere-plane-y0](parts/sphere-plane-y0.solid) | 3619.114736937755 | 3619.114736935443 ± 3.9543e-10 | 3619.114736935443 ± 3.9543e-10 | 3619.114736935442 | yes / yes | — |
| [sphere-plane-y10](parts/sphere-plane-y10.solid) | 7095.810606921832 | 7095.810606908149 ± 7.3761e-10 | 7095.810606908149 ± 7.3761e-10 | 7095.810606908146 | yes / yes | — |
| [sphere-plane-y11.9](parts/sphere-plane-y11.9.solid) | 7237.853529946648 | 7237.853529950008 ± 7.4108e-10 | 7237.853529950008 ± 7.4108e-10 | 7237.853529950004 | yes / yes | — |
| [sphere-plane-y3](parts/sphere-plane-y3.solid) | 4948.008429407313 | 4948.008429403926 ± 5.3728e-10 | 4948.008429403926 ± 5.3728e-10 | 4948.008429403924 | yes / yes | — |
| [sphere-plane-z-10](parts/sphere-plane-z-10.solid) | 142.4181245070818 | 142.4188669627378 ± 2.4343e-11 | 142.4188669627378 ± 0.00074246 | 142.4188669627373 | yes / yes | — |
| [sphere-plane-z-11.9](parts/sphere-plane-z-11.9.solid) | 0.375883943734365 | 0.375943920879602 ± 1.7017e-13 | 0.375943920879602 ± 5.9977e-05 | 0.375943920879576 | yes / yes | — |
| [sphere-plane-z-3](parts/sphere-plane-z-3.solid) | 2290.221132009541 | 2290.22104446696 ± 2.7986e-10 | 2290.22104446696 ± 8.7543e-05 | 2290.221044466959 | yes / yes | — |
| [sphere-plane-z0](parts/sphere-plane-z0.solid) | 3619.11473692967 | 3619.114736935438 ± 3.6914e-10 | 3619.114736935438 ± 3.6914e-10 | 3619.114736935442 | yes / yes | — |
| [sphere-plane-z10](parts/sphere-plane-z10.solid) | 7095.811349351156 | 603.1857894892415 ± 2.0151e-10 | 603.1857894892415 ± 6492.6 | 7095.810606908146 | **MISS** / yes | — |
| [sphere-plane-z11.9](parts/sphere-plane-z11.9.solid) | 7237.853589915275 | 30.15928947446363 ± 2.0246e-11 | 30.15928947446363 ± 7207.7 | 7237.853529950004 | **MISS** / yes | — |
| [sphere-plane-z3](parts/sphere-plane-z3.solid) | 4948.008341849687 | 2714.336052701583 ± 4.6477e-10 | 2714.336052701583 ± 2233.7 | 4948.008429403924 | **MISS** / **MISS** | volume 0 |
| [sphere-void-0](parts/sphere-void-0.solid) | 6714.630698261043 | 6714.630698272591 ± 7.7618e-10 | 6714.630698272591 ± 7.7618e-10 | 6714.630698272584 | yes / yes | — |
| [sphere-void-45](parts/sphere-void-45.solid) | 6714.630698259643 | 6714.630698272591 ± 7.7618e-10 | 6714.630698272591 ± 7.7618e-10 | 6714.630698272584 | yes / yes | — |
| [step-near](parts/step-near.solid) | 18000 | 18000 ± 1.8077e-09 | 18000 ± 1.8077e-09 | 17999.991 | **MISS** / **MISS** | volume 18000 |
| [torus-plane-x-12](parts/torus-plane-x-12.solid) (triangles) | 155.9457800316164 | — | 157.0857108497803 ± 0.16149 | 157.1064849352441 | — / yes | — |
| [torus-plane-x-3](parts/torus-plane-x-3.solid) | 894.3555096115279 | 894.3555880126476 ± 2.819e-09 | 894.3555880126476 ± 2.819e-09 | 894.3555880126462 | yes / yes | — |
| [torus-plane-x0](parts/torus-plane-x0.solid) | 1065.91727531678 | 1065.917275317649 ± 1.9772e-10 | 1065.917275317649 ± 1.9772e-10 | 1065.917275317651 | yes / yes | — |
| [torus-plane-x10](parts/torus-plane-x10.solid) | 1761.182401703971 | 1761.182360114136 ± 4.6612e-10 | 1761.182360114136 ± 4.6612e-10 | 1761.182360114146 | yes / yes | — |
| [torus-plane-x12](parts/torus-plane-x12.solid) | 1974.728086407096 | 1974.728065700056 ± 4.4167e-10 | 1974.728065700056 ± 4.4167e-10 | 1974.728065700057 | yes / yes | — |
| [torus-plane-x14](parts/torus-plane-x14.solid) | 2111.940471404088 | 2111.940473624933 ± 4.4174e-10 | 2111.940473624933 ± 4.4174e-10 | 2111.940473624935 | yes / yes | — |
| [torus-plane-x14.99](parts/torus-plane-x14.99.solid) | 2131.832444269341 | 2131.83244436177 ± 4.288e-10 | 2131.83244436177 ± 4.288e-10 | 2131.832444361773 | yes / yes | — |
| [torus-plane-x3](parts/torus-plane-x3.solid) | 1237.479041022184 | 1237.47896262265 ± 2.6719e-10 | 1237.47896262265 ± 2.6719e-10 | 1237.478962622655 | yes / yes | — |
| [torus-plane-x9](parts/torus-plane-x9.solid) | 1652.276926720858 | 1652.276880921752 ± 3.8093e-10 | 1652.276880921752 ± 3.8093e-10 | 1652.276880921763 | yes / yes | — |
| [torus-side-inner](parts/torus-side-inner.solid) | 2114.357677052256 | 2114.357673227398 ± 4.1456e-10 | 2114.357673227398 ± 4.1456e-10 | 2114.357673227399 | yes / yes | — |
| [torus-side-outer](parts/torus-side-outer.solid) | 2113.250487197065 | 2113.250485477157 ± 4.2227e-10 | 2113.250485477157 ± 4.2227e-10 | 2113.250485477158 | yes / yes | — |
| [torus-side-seam](parts/torus-side-seam.solid) | 2113.537289128009 | 2113.537287343667 ± 4.2461e-10 | 2113.537287343667 ± 4.2461e-10 | 2113.53728734367 | yes / yes | — |
| [wall-near-inside](parts/wall-near-inside.solid) | 22429.20367587183 | 22429.20367587173 ± 2.9796e-09 | 22429.20367587173 ± 2.9796e-09 | 22429.20367587177 | yes / yes | volume 22429.204 |
| [wall-near-outside](parts/wall-near-outside.solid) | 24000 | 24000 ± 2.4027e-09 | 24000 ± 2.4027e-09 | 23999.99999733333 | **MISS** / **MISS** | volume 24000 |

### Why each remaining root used triangles or refused

| Runtime reason | Saved configurations |
| --- | --- |
| The hole axis no longer meets the body. | concentric, opposed-1e-5, opposed-3e-5 |
| a ball inside a combination is built from triangles | ball-bore |
| a dimension is outside the exact size range | tiny |
| a hole on a curved face needs a flat entry for an exact cut | ph-spline-hole |
| a loft between a round and a straight-sided section uses triangles | circle-square-loft, circle-square-loft-hole |
| a pointed cone inside a combination is built from triangles | cone-bore |
| a sketch detail is smaller than the exact surface tolerance | quarter-thin |
| a torus inside a combination is built from triangles | primitive-torus-bore |
| revolving a circle uses triangles | torus-bore |
| the exact kernel could not verify this shape | coax-intersection0, coax-union1, fillet-with-bore, inclined-45-8, saddle-1e-05, tangent, torus-plane-x-12 |
| the exact surface failed its triangle check | inclined-15-2, inclined-30-7.99999, inclined-67-8.00001, translate-case-10000000 |
| this sweep needs a straight path for an exact build | arc-sweep, arc-sweep-hole |

### Additional surface area and centre checks

96/109 area intervals and 14/18 checked centre-coordinate intervals contained their independent references. Values are computed from the saved document. For very shallow spherical caps I used πh(4R−h) with the serialized binary cutting-plane position and 55-digit decimal arithmetic.

| Part | Quantity | Kernel / triangles | Written | Written half-width | Independent | Held |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| [ball-trim-axial](parts/ball-trim-axial.solid) | area | 1986.5884234636362 | 1986.5884234636362 | 0.004137948579038971 | 1986.5884116264226 | yes |
| [ball-trim-axial](parts/ball-trim-axial.solid) | x | -0.12287881836107512 | -0.12287881836107512 | 7.273325016491797e-05 | -0.12287881946350444 | yes |
| [ball-trim-oblique](parts/ball-trim-oblique.solid) | area | 1986.5884303850182 | 1986.5884303850182 | 0.004144283373656902 | 1986.5884116264226 | yes |
| [ball-trim-oblique](parts/ball-trim-oblique.solid) | z | -0.12287880137044102 | -0.12287880137044102 | 0.0003641924223228273 | -0.12287881946350444 | yes |
| [ball-trim-pole](parts/ball-trim-pole.solid) | area | 1899.3505059858014 | 144.67547938563786 | 1754.675026600164 | 1899.3505194792606 | **MISS** |
| [ball-trim-pole](parts/ball-trim-pole.solid) | y | -0.12554049733531614 | 6.024345811272355 | 4539.721138022555 | -0.12554046103737593 | yes |
| [ball-trim-transverse](parts/ball-trim-transverse.solid) | area | 1986.588428349036 | 1986.588428349036 | 0.004137948331144245 | 1986.5884116264226 | yes |
| [ball-trim-transverse](parts/ball-trim-transverse.solid) | y | -0.12287868931542222 | -0.12287868931542222 | 0.0005393564526512205 | -0.12287881946350444 | yes |
| [boolean-1e-5](parts/boolean-1e-5.solid) | area | 31926.1056744826 | 31926.105674500097 | 9.735800218209152e-10 | 31926.109474500096 | **MISS** |
| [boolean-3e-5](parts/boolean-3e-5.solid) | area | 31926.105674497783 | 31926.105674500097 | 3.598984717996318e-10 | 31926.117074500096 | **MISS** |
| [breakout](parts/breakout.solid) | area | 5260.065998745083 | 5260.065998743996 | 2.296089581122913e-10 | 5260.065998743997 | yes |
| [breakout](parts/breakout.solid) | x | -0.7442408033407475 | -0.7442408033410398 | 1.909748953365273e-11 | -0.7442408033410399 | yes |
| [chart-0.0004](parts/chart-0.0004.solid) | area | 400.024 | 400.02399999999966 | 4.37485125997425e-12 | 400.024 | yes |
| [chart-0.0004-at-1000000](parts/chart-0.0004-at-1000000.solid) | area | 400.024 | 400.02399999999966 | 4.37485125997425e-12 | 400.024 | yes |
| [chart-0.0004-at-10000000](parts/chart-0.0004-at-10000000.solid) | area | 400.024 | 400.02399999999966 | 4.37485125997425e-12 | 400.024 | yes |
| [chart-0.0004-world-1000000](parts/chart-0.0004-world-1000000.solid) | area | 400.0239999994179 | 400.0240000000051 | 2.083643853988064e-08 | 400.024 | yes |
| [chart-0.0004-world-10000000](parts/chart-0.0004-world-10000000.solid) | area | 400.0239999953434 | 400.0240000008589 | 1.673679999464858e-07 | 400.024 | yes |
| [chart-0.0009](parts/chart-0.0009.solid) | area | 400.054 | 400.05399999999963 | 4.216307238160748e-12 | 400.054 | yes |
| [chart-0.0009-at-1000000](parts/chart-0.0009-at-1000000.solid) | area | 400.054 | 400.05399999999963 | 4.216307238160748e-12 | 400.054 | yes |
| [chart-0.0009-at-10000000](parts/chart-0.0009-at-10000000.solid) | area | 400.054 | 400.05399999999963 | 4.216307238160748e-12 | 400.054 | yes |
| [chart-0.0009-world-1000000](parts/chart-0.0009-world-1000000.solid) | area | 400.0539999994179 | 400.0540000000051 | 1.042401086981306e-08 | 400.054 | yes |
| [chart-0.0009-world-10000000](parts/chart-0.0009-world-10000000.solid) | area | 400.05399999534336 | 400.05400000085774 | 1.673693151415969e-07 | 400.054 | yes |
| [chart-0.0011](parts/chart-0.0011.solid) | area | 400.06600000000003 | 400.0659999999997 | 4.375278199201807e-12 | 400.066 | yes |
| [chart-0.0011-at-1000000](parts/chart-0.0011-at-1000000.solid) | area | 400.06600000000003 | 400.0659999999997 | 4.375278199201807e-12 | 400.066 | yes |
| [chart-0.0011-at-10000000](parts/chart-0.0011-at-10000000.solid) | area | 400.06600000000003 | 400.0659999999997 | 4.375278199201807e-12 | 400.066 | yes |
| [chart-0.0011-world-1000000](parts/chart-0.0011-world-1000000.solid) | area | 400.06599999941795 | 400.06600000000503 | 1.042401276860018e-08 | 400.066 | yes |
| [chart-0.0011-world-10000000](parts/chart-0.0011-world-10000000.solid) | area | 400.0659999953434 | 400.0660000008585 | 1.673681903808795e-07 | 400.066 | yes |
| [chart-0.002](parts/chart-0.002.solid) | area | 400.12 | 400.11999999999966 | 4.058165475183951e-12 | 400.12 | yes |
| [chart-0.002-at-1000000](parts/chart-0.002-at-1000000.solid) | area | 400.12 | 400.11999999999966 | 4.058165475183951e-12 | 400.12 | yes |
| [chart-0.002-at-10000000](parts/chart-0.002-at-10000000.solid) | area | 400.12 | 400.11999999999966 | 4.058165475183951e-12 | 400.12 | yes |
| [chart-0.002-world-1000000](parts/chart-0.002-world-1000000.solid) | area | 400.1199999994179 | 400.120000000005 | 1.042412111602062e-08 | 400.12 | yes |
| [chart-0.002-world-10000000](parts/chart-0.002-world-10000000.solid) | area | 400.1199999953434 | 400.12000000085845 | 3.339699177813655e-07 | 400.12 | yes |
| [chart-0.02](parts/chart-0.02.solid) | area | 401.2 | 401.19999999999965 | 4.069819869568862e-12 | 401.2 | yes |
| [chart-0.02-at-1000000](parts/chart-0.02-at-1000000.solid) | area | 401.2 | 401.19999999999965 | 4.069819869568862e-12 | 401.2 | yes |
| [chart-0.02-at-10000000](parts/chart-0.02-at-10000000.solid) | area | 401.2 | 401.19999999999965 | 4.069819869568862e-12 | 401.2 | yes |
| [chart-0.02-world-1000000](parts/chart-0.02-world-1000000.solid) | area | 401.1999999994179 | 401.2000000000053 | 1.042623923546046e-08 | 401.2 | yes |
| [chart-0.02-world-10000000](parts/chart-0.02-world-10000000.solid) | area | 401.1999999953434 | 401.20000000085344 | 1.673745045994825e-07 | 401.2 | yes |
| [chart-0.2](parts/chart-0.2.solid) | area | 412.0 | 411.99999999999966 | 4.49994957131532e-12 | 412.0 | yes |
| [chart-0.2-at-1000000](parts/chart-0.2-at-1000000.solid) | area | 412.0 | 411.99999999999966 | 4.49994957131532e-12 | 412.0 | yes |
| [chart-0.2-at-10000000](parts/chart-0.2-at-10000000.solid) | area | 412.0 | 411.99999999999966 | 4.49994957131532e-12 | 412.0 | yes |
| [coax-intersection0](parts/coax-intersection0.solid) | area | 31924.323378524165 | 31926.491007258777 | 4.510905620930155 | 31926.11761255155 | yes |
| [coax-intersection1](parts/coax-intersection1.solid) | area | 31926.11761254925 | 31926.11761255155 | 3.625133884477435e-10 | 31926.11761255155 | yes |
| [coax-opposed-through-1](parts/coax-opposed-through-1.solid) | area | 31926.11792670883 | 31926.11792671113 | 0.008178019672006485 | 31926.11761255155 | yes |
| [coax-opposed-through-100](parts/coax-opposed-through-100.solid) | area | 31926.117926708826 | 31926.11792671113 | 0.00817801967273284 | 31926.11761255155 | yes |
| [coax-opposed-through-199](parts/coax-opposed-through-199.solid) | area | 31926.117926708837 | 31926.11792671113 | 0.0081780196749119 | 31926.11761255155 | yes |
| [coax-opposed-through-50](parts/coax-opposed-through-50.solid) | area | 31926.11792670883 | 31926.11792671113 | 0.008178019671823345 | 31926.11761255155 | yes |
| [coax-union0](parts/coax-union0.solid) | area | 31926.105674497783 | 31926.105674500097 | 3.591026639355805e-10 | 31926.105674500097 | yes |
| [coax-union1](parts/coax-union1.solid) | area | 31924.311443662686 | 31927.152800567874 | 6.034013085526087 | 31926.105674500097 | yes |
| [grazing](parts/grazing.solid) | area | 5200.000005061496 | 5200.000005061452 | 5.561277801108919e-11 | 5200.000005061453 | yes |
| [grazing](parts/grazing.solid) | x | -7.023794643882403e-05 | -7.023794643843031e-05 | 1.087223484391096e-11 | -7.023794643735547e-05 | yes |
| [hundred-metres](parts/hundred-metres.solid) | area | 20001600010.99557 | 20001600010.995564 | 0.0002114606928383242 | 20001600010.995575 | yes |
| [hundred-metres](parts/hundred-metres.solid) | x | -1.2581625521844043e-12 | 1.4069825407400429e-13 | 2.837663276479091e-08 | 0 | yes |
| [import-export-ball](parts/import-export-ball.solid) | area | 1256.6370614442142 | 1256.6370614359173 | 1.256637061435917e-11 | 1256.6370614359173 | yes |
| [million-radius-1](parts/million-radius-1.solid) | area | 5319.380520838464 | 5319.380353136115 | 0.0001677023483352968 | 5319.380520836412 | yes |
| [million-radius-1.5](parts/million-radius-1.5.solid) | area | 5374.35839227329 | 5374.358211465907 | 0.0003602482816763831 | 5374.358392274234 | yes |
| [million-radius-2](parts/million-radius-2.solid) | area | 5426.194671058049 | 5426.194780460395 | 0.0001094023464247584 | 5426.194671058465 | yes |
| [million-radius-2.5](parts/million-radius-2.5.solid) | area | 5474.889357188224 | 5474.889026042563 | 0.0003311456603114493 | 5474.889357189107 | **MISS** |
| [million-radius-2.75](parts/million-radius-2.75.solid) | area | 5498.058603008634 | 5498.058525634907 | 0.0001144118583334488 | 5498.058603009332 | yes |
| [million-radius-3.1](parts/million-radius-3.1.solid) | area | 5529.176078241399 | 5529.175784164493 | 0.0007555858467852076 | 5529.176078243138 | yes |
| [million-radius-3.2](parts/million-radius-3.2.solid) | area | 5537.784042111567 | 5537.783886177509 | 0.0003600331241784764 | 5537.7840421139745 | yes |
| [million-radius-3.25](parts/million-radius-3.25.solid) | area | 5542.040900159354 | 5542.041059928971 | 0.0003423833961749123 | 5542.040900159589 | yes |
| [million-radius-3.3](parts/million-radius-3.3.solid) | area | 5546.266342284079 | 5546.266434606802 | 0.0001598266185542289 | 5546.266342278667 | yes |
| [million-radius-3.5](parts/million-radius-3.5.solid) | area | 5562.85395148916 | 5562.853944866751 | 0.0001078599359243557 | 5562.853951489621 | yes |
| [million-radius-4](parts/million-radius-4.solid) | area | 5602.123859658841 | 5602.1240216193455 | 0.0002854006793815477 | 5602.123859659494 | yes |
| [million-radius-4.5](parts/million-radius-4.5.solid) | area | 5638.252175175161 | 5638.2520243571125 | 0.0003752024523179436 | 5638.252175175776 | yes |
| [million-radius-5](parts/million-radius-5.solid) | area | 5671.2388980375335 | 5671.238970814917 | 0.0003810468379464054 | 5671.238898038469 | yes |
| [million-radius-5.5](parts/million-radius-5.5.solid) | area | 5701.084028246789 | 5701.083943355903 | 0.000232145453957654 | 5701.084028247572 | yes |
| [parted](parts/parted.solid) | area | 6000.0 | 5999.999999999998 | 6.414956957683897e-11 | 6000 | yes |
| [parted](parts/parted.solid) | x | -2.0210993372731743e-15 | -4.105358028836134e-16 | 1.159072894656253e-11 | 0 | yes |
| [ph-spline](parts/ph-spline.solid) | area | 1599.9999999987624 | 1599.9999999999995 | 2.563419743027994e-11 | 1600 | yes |
| [placed-million](parts/placed-million.solid) | area | 5520.442450665566 | 5520.442301153866 | 0.0001495117003287305 | 5520.442450666159 | **MISS** |
| [placed-million](parts/placed-million.solid) | x | 999999.8793474672 | 999999.8793474853 | 1.864214588766339e-06 | 999999.8793474672 | yes |
| [placed-zero](parts/placed-zero.solid) | area | 5520.442450666937 | 5520.442450666158 | 6.030506724556668e-11 | 5520.442450666159 | yes |
| [placed-zero](parts/placed-zero.solid) | x | -0.12065253284225737 | -0.12065253284068718 | 1.203900355716323e-11 | -0.12065253284068703 | yes |
| [replay-ball](parts/replay-ball.solid) | area | 1256.6370614359173 | 1256.6370614359173 | 1.256637061435917e-11 | 1256.6370614359173 | yes |
| [replay-box](parts/replay-box.solid) | area | 2200.0 | 2199.9999999999995 | 2.398951966012828e-11 | 2200 | yes |
| [same-pattern-1e-5](parts/same-pattern-1e-5.solid) | area | 31926.105557697832 | 31926.105674500097 | 0.0001168022645288147 | 31926.109474500096 | **MISS** |
| [same-pattern-3e-5](parts/same-pattern-3e-5.solid) | area | 31926.105374483453 | 31926.105374532006 | 0.02453406120514666 | 31926.117074500096 | yes |
| [shallow-0.001](parts/shallow-0.001.solid) | area | 7540.073700747665 | 7540.073700732745 | 2.126949999039277e-08 | 7540.073700740221 | yes |
| [shallow-0.001](parts/shallow-0.001.solid) | y | 0.00033332500013583187 | 0.00033309326560167956 | 2.767008647820305e-07 | 0.0003333250001388889 | yes |
| [shallow-1e-05](parts/shallow-1e-05.solid) | area | 7539.824881897537 | 7539.824880153416 | 9.984586863188053e-07 | 7539.8248818900975 | **MISS** |
| [shallow-1e-05](parts/shallow-1e-05.solid) | y | 3.333332499192415e-06 | -0.0058066525188466235 | 0.0006870818647648157 | 3.3333325000001394e-06 | **MISS** |
| [shallow-1e-07](parts/shallow-1e-07.solid) | area | 7539.822393755687 | 7539.822804299593 | 0.0004105439065824612 | 7539.822393748244 | **MISS** |
| [shallow-1e-07](parts/shallow-1e-07.solid) | y | 3.333333300332576e-08 | 121.90504305116465 | 44.65612266807502 | 3.333333325e-08 | **MISS** |
| [sphere-plane-x-10](parts/sphere-plane-x-10.solid) | area | 289.0264350353481 | 289.0265241302619 | 8.909491384656576e-05 | 289.02652413026095 | yes |
| [sphere-plane-x-11.9](parts/sphere-plane-x-11.9.solid) | area | 15.04822372848507 | 15.048228810696099 | 5.082211028906158e-06 | 15.048228810695056 | yes |
| [sphere-plane-x-3](parts/sphere-plane-x-3.solid) | area | 1102.6991381325224 | 1102.6990214100183 | 0.000116722504117206 | 1102.6990214100174 | yes |
| [sphere-plane-x0](parts/sphere-plane-x0.solid) | area | 1357.1680263562805 | 1357.1680263507874 | 1.454184622773994e-11 | 1357.1680263507906 | yes |
| [sphere-plane-x10](parts/sphere-plane-x10.solid) | area | 1796.9910869594203 | 289.026524130261 | 1507.964562829159 | 1796.9909978533617 | yes |
| [sphere-plane-x11.9](parts/sphere-plane-x11.9.solid) | area | 1809.5259576352644 | 15.048228810695381 | 1794.477728824569 | 1809.525952541185 | yes |
| [sphere-plane-x3](parts/sphere-plane-x3.solid) | area | 1555.088246815435 | 1102.6990214100176 | 482.2178054504092 | 1555.0883635269477 | yes |
| [sphere-plane-y-10](parts/sphere-plane-y-10.solid) | area | 289.0265241302007 | 289.026524130261 | 3.200381487167318e-12 | 289.02652413026095 | yes |
| [sphere-plane-y-11.9](parts/sphere-plane-y-11.9.solid) | area | 15.04822881073013 | 15.048228810695381 | 2.037415939174814e-13 | 15.048228810695056 | **MISS** |
| [sphere-plane-y-3](parts/sphere-plane-y-3.solid) | area | 1102.6990214108962 | 1102.6990214100176 | 1.19369597580123e-11 | 1102.6990214100174 | yes |
| [sphere-plane-y0](parts/sphere-plane-y0.solid) | area | 1357.1680263555131 | 1357.168026350791 | 1.454020370345797e-11 | 1357.1680263507906 | yes |
| [sphere-plane-y10](parts/sphere-plane-y10.solid) | area | 1796.9909978604396 | 1796.9909978533624 | 1.944660763959271e-11 | 1796.9909978533617 | yes |
| [sphere-plane-y11.9](parts/sphere-plane-y11.9.solid) | area | 1809.5259525532795 | 1809.5259525411855 | 2.022497227657477e-11 | 1809.525952541185 | yes |
| [sphere-plane-y3](parts/sphere-plane-y3.solid) | area | 1555.088363532023 | 1555.0883635269483 | 1.63847164488808e-11 | 1555.0883635269477 | yes |
| [sphere-plane-z-10](parts/sphere-plane-z-10.solid) | area | 289.0264350353541 | 289.0265241302616 | 8.909490748010285e-05 | 289.02652413026095 | yes |
| [sphere-plane-z-11.9](parts/sphere-plane-z-11.9.solid) | area | 15.048223728484547 | 15.048228810695562 | 5.082211014695304e-06 | 15.048228810695056 | yes |
| [sphere-plane-z-3](parts/sphere-plane-z-3.solid) | area | 1102.699138132524 | 1102.6990214100178 | 0.0001167225061635691 | 1102.6990214100174 | yes |
| [sphere-plane-z0](parts/sphere-plane-z0.solid) | area | 1357.168026356279 | 1357.1680263507897 | 1.471800364623475e-11 | 1357.1680263507906 | yes |
| [sphere-plane-z10](parts/sphere-plane-z10.solid) | area | 1796.9910869594125 | 289.0265241302615 | 1507.964562829151 | 1796.9909978533617 | yes |
| [sphere-plane-z11.9](parts/sphere-plane-z11.9.solid) | area | 1809.5259576352637 | 15.048228810695917 | 1794.477728824568 | 1809.525952541185 | yes |
| [sphere-plane-z3](parts/sphere-plane-z3.solid) | area | 1555.0882468154382 | 1102.6990214100176 | 452.3892254054206 | 1555.0883635269477 | **MISS** |
| [sphere-void-0](parts/sphere-void-0.solid) | area | 2123.7166338407233 | 2123.716633826701 | 2.123716633826701e-11 | 2123.7166338267 | yes |
| [sphere-void-45](parts/sphere-void-45.solid) | area | 2123.7166338397783 | 2123.716633826701 | 2.123716633826701e-11 | 2123.7166338267 | yes |
| [step-near](parts/step-near.solid) | area | 4200.0 | 4199.999999999999 | 4.56379788070917e-11 | 4199.998799999999 | **MISS** |
| [step-near](parts/step-near.solid) | y | -3.918840560699108e-15 | 6.039611729301547e-16 | 9.403583351060441e-12 | -5e-06 | **MISS** |
| [tangent](parts/tangent.solid) | area | 5671.238841115084 | 5671.482285690786 | 0.6196774071908687 | 5671.2388980384685 | yes |
| [tangent](parts/tangent.solid) | x | -1.049076914150292 | -1.049076914150292 | 0.006254412269116474 | -1.0505029623531204 | yes |
| [tiny](parts/tiny.solid) | area | 0.0006 | 0.0006 | 1.039230461312715e-17 | 0.0006 | yes |
| [tiny](parts/tiny.solid) | x | 0.0 | 0.0 | 3.59999983906746e-13 | 0 | yes |
| [torus-side-inner](parts/torus-side-inner.solid) | area | 1448.7607932035003 | 1448.7607812013437 | 1.599494952577464e-11 | 1448.7607812013448 | yes |
| [torus-side-outer](parts/torus-side-outer.solid) | area | 1451.4782497676033 | 1451.478237235321 | 1.5615366483889e-11 | 1451.4782372353202 | yes |
| [torus-side-seam](parts/torus-side-seam.solid) | area | 1450.7493225078765 | 1450.7493080685715 | 1.561231870154245e-11 | 1450.7493080685722 | yes |
| [translate-case-1000](parts/translate-case-1000.solid) | area | 5520.442450666937 | 5520.442450666157 | 1.018602121902673e-10 | 5520.442450666159 | yes |
| [translate-case-100000](parts/translate-case-100000.solid) | area | 5520.442450666967 | 5520.442451881821 | 1.462383397899469e-05 | 5520.442450666159 | yes |
| [translate-case-1000000-plus](parts/translate-case-1000000-plus.solid) | area | 5520.442510665572 | 5520.4423611542015 | 0.0001495113701821538 | 5520.442510666159 | **MISS** |
| [translate-case-10000000](parts/translate-case-10000000.solid) | area | 5520.394645511785 | 5520.553991052183 | 0.3664950402237532 | 5520.442510666159 | yes |
| [translate-case-million-fraction](parts/translate-case-million-fraction.solid) | area | 5520.442510665606 | 5520.442565827712 | 0.0004626956949745634 | 5520.442510666159 | yes |
| [translate-case-minus-million](parts/translate-case-minus-million.solid) | area | 5520.442510667186 | 5520.442559130514 | 4.846332831220934e-05 | 5520.442510666159 | **MISS** |
| [translate-case-size-twin](parts/translate-case-size-twin.solid) | area | 5520.442510666936 | 5520.442510666158 | 5.939557314696042e-11 | 5520.442510666159 | yes |
| [wall-near-inside](parts/wall-near-inside.solid) | area | 5670.438898440603 | 5670.438898438472 | 6.18313452250154e-11 | 5670.438898438482 | yes |
| [wall-near-inside](parts/wall-near-inside.solid) | x | -1.0505036601855826 | -1.050503660185697 | 1.429688992260831e-11 | -1.0505036601856756 | yes |
| [wall-near-outside](parts/wall-near-outside.solid) | area | 5200.0 | 5199.999999999999 | 5.620641299569978e-11 | 5200.000000000002 | yes |
| [wall-near-outside](parts/wall-near-outside.solid) | x | -1.0601438375347846e-15 | -2.0901798810276278e-16 | 1.077873682485875e-11 | -2.222226893725739e-09 | **MISS** |

### Designer’s saved stages

I rebuilt 49 feature stages from the two supplied visits, including intermediate cuts rather than just the final roots. Three final requests were refused: the 3 mm lever fillet in the built and changed documents (0.004 / 0.002 mm available), and the open-ended plate Rib on its repaired file. All three produced the same refusal on the supplied main build. The successful stages and unrounded bounds are in `designer.tsv`. The hand figures in the visit reports have limited precision. I do not treat them as exact to unprinted decimals.

For the bushing I independently recalculated both revisions. Its base is an annular flange and sleeve, plus a concave R2 foot fillet. The Ø6.6 bolt circle removes six axial cylinders. The rectangular notch crosses one bolt opening, so subtract the circular segment shared with it. The radial Ø3 grease hole removes half the difference of two unequal Steinmetz intersections. The C1 entry/exit chamfers remove 2π(r+1/3). The built grease stage is **41755.1277943976**, whereas the visit’s hand note is 41755.1276. The changed final bushing is **49074.200394174644**, versus 49074.2005 in the note. The head gives 41755.127794397595 and 49074.200394174513, respectively. Independent quadrature of the radial chord agrees with the elliptic calculation within 2e−12. See `probes/bushing.py`, `bushing-oracle.log`.

| File | Successful feature IDs and volumes (mm³) |
| --- | --- |
| block-built.solid | #2 72000.000000, #3 65214.159868, #4 61842.266447, #7 61122.266447, #8 60925.916906, #9 60406.816073, #10 58985.119733, #11 56141.727054, #12 57563.423394, #13 54720.030715, #14 54480.030715 |
| bushing-built.solid | #2 44133.093598, #3 44232.586666, #6 43872.088909, #7 43598.393357, #8 42229.915597, #11 41797.594748, #12 41755.127794, #13 41677.635176 |
| lever-built.solid | #2 25144.163293, #5 29385.313375, #8 30013.631906, #9 26796.641029, #10 25854.163232, #13 24131.419894 |
| bushing-changed.solid | #6 51470.816140, #13 49074.200394 |
| block-changed.solid | #14 62813.888180 |
| lever-changed.solid | #10 33040.035990, #13 31661.841319 |
| sheave-built.solid | #2 61826.543423, #5 57009.434687, #10 56779.869804, #12 54065.533752, #13 54004.146593, #14 53926.874247 |
| clamp-built.solid | #2 54000.000000, #5 44575.222039, #10 43854.220534, #11 42412.524030, #12 42349.600922 |
| bracket.solid | #7 98704.000000, #14 98654.000000, #9 97285.522240, #12 95984.584230, #13 96115.920554 |

### Independent remeasurement of the ninth visit

I calculated both revisions of the lever, manifold and bushing from their saved dimensions. For the lever I integrated the saved line and arc outlines and separately used the convex hull of the two tangent circles. The slot removes its stadium area (6×24 + 9π) times the web thickness. Its built cut is **24131.419893710**, which explains the visit’s displayed 24131.42 and corrects the more detailed handwritten 24131.4233 in the running notes. For the manifold I integrated the four blind-drill discs in strips, splitting at the pocket walls and where each drill meets the previous cross bore. The two original long bores share a Steinmetz volume. The counterbores remove π(3.3²×23.5+5.5²×6.5) apiece and the four vertical chamfers remove 240. The changed manifold is **62813.88817951415**; the changed lever before its refused fillet is **31661.841318687**. See `probes/lever.py`, `probes/manifold.py`, `probes/bushing.py`, and the corresponding `*-oracle.log` files.

| Archived configuration | Feature | Kernel | New written ± half-width | Independent | Held |
| --- | ---: | ---: | ---: | ---: | --- |
| lever-built | 2 | 25144.163292818663 | 25144.163292808622 ± 1.2957e-05 | 25144.163292821435 | yes |
| lever-built | 5 | 29385.313375156886 | 29385.313375069520 ± 1.5428e-05 | 29385.313375167658 | yes |
| lever-built | 8 | 30013.631905886748 | 30013.631905779472 ± 1.5709e-05 | 30013.631905885617 | yes |
| lever-built | 9 | 26796.641028620365 | 26796.641028503524 ± 1.648e-05 | 26796.641028609669 | yes |
| lever-built | 10 | 25854.163232546267 | 25854.163232426581 ± 1.6902e-05 | 25854.163232532730 | yes |
| lever-built | 13 | 24131.419893744362 | 24131.419893603499 ± 1.7524e-05 | 24131.419893709648 | yes |
| lever-changed | 2 | 27799.859443501562 | 27799.859443557296 ± 2.7961e-05 | 27799.859443557318 | yes |
| lever-changed | 5 | 35942.867601743106 | 35942.867601613943 ± 3.1934e-05 | 35942.867601662059 | yes |
| lever-changed | 8 | 37199.504663200452 | 37199.504663032683 ± 3.2772e-05 | 37199.504663097978 | yes |
| lever-changed | 9 | 33982.513785941970 | 33982.513785756739 ± 3.4021e-05 | 33982.513785822026 | yes |
| lever-changed | 10 | 33040.035989844939 | 33040.035989679804 ± 3.4709e-05 | 33040.035989745091 | yes |
| lever-changed | 13 | 31661.841318812534 | 31661.841318621333 ± 3.53e-05 | 31661.841318686627 | yes |
| block-built | 2 | 72000.000000000000 | 72000.000000000015 ± 8.7825e-09 | 72000.000000000000 | yes |
| block-built | 3 | 65214.159868196584 | 65214.159868246054 ± 1.0055e-08 | 65214.159868246046 | yes |
| block-built | 4 | 61842.266022476928 | 61842.266447076756 ± 1.0837e-08 | 61842.266447076749 | yes |
| block-built | 7 | 61122.266022476928 | 61122.266447076763 ± 1.0913e-08 | 61122.266447076749 | yes |
| block-built | 8 | 60925.916481620690 | 60925.916906227401 ± 1.1905e-08 | 60925.916906227387 | yes |
| block-built | 9 | 60406.815634899118 | 60406.816072631103 ± 1.5899e-08 | 60406.816072631089 | yes |
| block-built | 10 | 58985.119295475619 | 58985.119733175576 ± 1.7419e-08 | 58985.119733175561 | yes |
| block-built | 12 | 57563.422955998823 | 57563.423393720055 ± 2.0651e-08 | 57563.423393720041 | yes |
| block-built | 11 | 56141.726616577900 | 56141.727054264527 ± 2.3349e-08 | 56141.727054264513 | yes |
| block-built | 13 | 54720.030277104997 | 54720.030714809000 ± 2.6303e-08 | 54720.030714808992 | yes |
| block-built | 14 | 54480.030277415201 | 54480.030714809815 ± 3.4945e-08 | 54480.030714808992 | yes |
| block-changed | 2 | 84000.000000000000 | 84000.000000000000 ± 1.0673e-08 | 84000.000000000000 | yes |
| block-changed | 3 | 73224.337198108507 | 73224.337198187015 ± 1.252e-08 | 73224.337198187015 | yes |
| block-changed | 4 | 70120.284684874190 | 70120.284695316965 ± 1.3738e-08 | 70120.284695316979 | yes |
| block-changed | 7 | 69400.284684874190 | 69400.284695316965 ± 1.3992e-08 | 69400.284695316979 | yes |
| block-changed | 8 | 69203.935144029951 | 69203.935154467588 ± 1.5621e-08 | 69203.935154467617 | yes |
| block-changed | 9 | 68740.673528020372 | 68740.673537336217 ± 2.1581e-08 | 68740.673537336246 | yes |
| block-changed | 10 | 67318.977188576595 | 67318.977197880697 ± 2.2642e-08 | 67318.977197880726 | yes |
| block-changed | 12 | 65897.280849106202 | 65897.280858425147 ± 2.593e-08 | 65897.280858425191 | yes |
| block-changed | 11 | 64475.584509640474 | 64475.584518969634 ± 3.0596e-08 | 64475.584518969670 | yes |
| block-changed | 13 | 63053.888170160651 | 63053.888179514121 ± 3.5529e-08 | 63053.888179514150 | yes |
| block-changed | 14 | 62813.888170485239 | 62813.888179514106 ± 4.0936e-08 | 62813.888179514150 | yes |
| bushing-built | 2 | 44133.093597591396 | 44133.093597629399 ± 1.9113e-08 | 44133.093597629413 | yes |
| bushing-built | 3 | 44232.586665612282 | 44232.586665750627 ± 1.9236e-08 | 44232.586665750634 | yes |
| bushing-built | 6 | 43872.088908612684 | 43872.088908751197 ± 2.0336e-08 | 43872.088908751204 | yes |
| bushing-built | 7 | 43598.393356646266 | 43598.393356770466 ± 1.7078e-08 | 43598.393356770459 | yes |
| bushing-built | 8 | 42229.915596596562 | 42229.915596866762 ± 3.9948e-08 | 42229.915596866747 | yes |
| bushing-built | 11 | 41797.594747337353 | 41797.594747611853 ± 1.424e-07 | 41797.594747611853 | yes |
| bushing-built | 12 | 41755.127793957065 | 41755.127794397595 ± 1.4251e-07 | 41755.127794397602 | yes |
| bushing-built | 13 | 41677.635175177493 | 41677.635175604220 ± 2.7015e-07 | 41677.635175609052 | yes |
| bushing-changed | 2 | 51371.323071446022 | 51371.323071500170 ± 3.1974e-08 | 51371.323071500294 | yes |
| bushing-changed | 3 | 51470.816139400027 | 51470.816139621391 ± 3.2201e-08 | 51470.816139621515 | yes |
| bushing-changed | 6 | 51470.816139400027 | 51470.816139621391 ± 3.2201e-08 | 51470.816139621515 | yes |
| bushing-changed | 7 | 51197.120587460457 | 51197.120587640638 ± 2.6489e-08 | 51197.120587640769 | yes |
| bushing-changed | 8 | 49828.642827488613 | 49828.642827736934 ± 4.1079e-08 | 49828.642827737058 | yes |
| bushing-changed | 11 | 49192.565381895249 | 49192.565382054876 ± 7.7703e-08 | 49192.565382055021 | yes |
| bushing-changed | 12 | 49164.259383292847 | 49164.259383577410 ± 7.7887e-08 | 49164.259383577555 | yes |
| bushing-changed | 13 | 49074.200393881460 | 49074.200394174513 ± 8.3153e-08 | 49074.200394174644 | yes |

50 of 50 separately measured archived stages contained these references in their written volume intervals. These historical stages are additional to the 208 constructed documents.

I also imported the five original STEP files from the ninth visit. These are different input files from the fresh exports described below. Every import accepted all solids. The changed block and lever agree with the preceding independent calculations within their written bounds.

| Historical STEP | Source flux | Built kernel | New written ± half-width |
| --- | ---: | ---: | ---: |
| bushing-visit | 41677.635195846800343 | 41677.635175121431530 | 41677.635175612951571 ± 1.303287949073459e-7 |
| clamp-visit | 42349.600921925441071 | 42349.600922133467975 | 42349.600921831217420 ± 1.378704711696448e-8 |
| lever-changed-visit | 31661.841318614413467 | 31661.841318742153817 | 31661.841318620969105 ± 1.649413003678334e-6 |
| block-changed-visit | 62813.887784457634552 | 62813.888089599204250 | 62813.888179514076910 ± 3.825066421070734e-8 |
| bracket-visit | 96115.920554216383607 | 96115.920554244425148 | 96115.920554215859738 ± 1.356337035205898e-7 |

The original bracket STEP gives a different source integral from a fresh export of the native bracket. Both import and both produce the same written 96115.921. Exact source files and native copies are in `designer/`, with the source-curve and built-body reads in `designer-step.log`.

The native arc Sweep and circle-to-square Loft end as triangles. The stored sketch segment types are Line and Arc (`crates/engine/src/sketch.rs:81`). The exact builder explicitly requires a straight sweep or compatible loft sections in `crates/engine/src/exact/recipe.rs:388,443`. I exercised the native features, including actual Hole features on both. A polynomial spline cannot be saved as a native Sweep guide in this file format.

To test the **actual spline-surface integral**, I also constructed two exact STEP solids independently. The first is a normal 8×10 rectangular sweep on the cubic guide C(t)=30(t−t³/3,t²,0), 0≤t≤1. Its unit normal is (−2t,1−t²,0)/(1+t²). The offset sides are degree-five rational Bézier surfaces. Speed 30(1+t²) integrates to length 40, so the solid is 3200 and its surface area 1600. An actual Ø2 Hole from its flat end exits through its inner spline side. Integrating 2√(1−y²) times the x intercept of that offset yields **3162.857418861681**, window **3162.857**. A crosswise Ø2 Boolean cuts both spline sides and yields **3174.861360311798**. A Hole started on the curved side falls back to triangles with a named reason. The second STEP solid has four ruled rational patches from a radius-4 circle to a 12-mm square over 20 mm. Integrating the areas of its end and mid sections gives **1876.808021415276**. A Ø1.2 Hole in the top at x=5 breaks out through one patch. Integrating the ray length over the drill disc gives **1865.525984373139**, window **1865.526**. Both exact Hole bounds hold. The native loft uses equal-perimeter correspondence, while this imported loft uses rational quadratic correspondence. They have different intermediate sections. Files `step/ph-spline.step`, `step/nurbs-loft.step`, `parts/ph-spline*.solid`, `parts/nurbs-loft*.solid`; generation and independent calculations in `probes/ph_sweep.py`, `ph_hole.py`, `loft_step.py`, `nurbs_oracles.py`.

The supplemental transverse cone controls use a second, independent integral. A tapered stock with radius 6−y/3 loses ∫2√(r(y)²−z²) over the transverse Ø4 drill disc. Integrating in Cartesian strips and in polar coordinates agrees to 1e−13 mm³, both on the centreline and at a 2.2 mm offset. A crosswise conical tool in R9 stock removes 230.825034014744 mm³ by integrating each tool disc clipped by the stock chord. The pointed, revolved-triangle control gives an accepted exact counterpart to the faceted primitive. See `side-cone-oracles.log` and `probes/side_cones.py`.

Other reference constructions are in `probes/side*.py` and `truth.json` (one formula per document). The centred spherical bore is the napkin-ring integral 4π(R²−r²)³ᐟ²/3. The coaxial torus cut is the outer half of a circular section revolved about the axis, π²Rr²+4πr³/3. For a displaced bore through the tube, I independently integrated the vertical torus chord in two coordinate systems. For the sphere at offsets 6 and 10 I integrated both Cartesian strips (one antiderivative) and polar rings on the drill disk. The 32/64/96-node answers agree within 2e−13. For the 2-radius fillet, the first long R4 edge leaves end area A(d)=(20−2d)(30−2d)−(1−π/4)(4−d)² after an inward offset d. The second R2 rounds the end, giving 38A(0)+∫ A(2−√(4−u²)) du from 0 to 2. Three meeting R3 fillets have the volume of one octant of an 80×40×60 rounded box. For the shell I subtracted nested rounded boxes. The Rib's nominal figure falls outside the raw B-rep half-width; the saved sketch has a measured residual and the window's 0.005080281 allowance covers that difference.

The 0.01 mm cube gives an explicit approximate dimension-range message and “about 0 mm3”; its unrounded volume is 0.000001. The 100 m square plate 4 mm thick with a Ø1 hole reads **39999999996.86** against 40000000000−π. The translated ordinary stock reduces the written volume from thousandths to hundredths; a surface-area regression on the translated stock is documented in the findings. Independent roots measure 1320 and 90π. The split body measures 21600, and its panel reports two pieces. See `display.tsv`, `special-display.tsv` and the corresponding captured windows.

### STEP cross-check

There are two integrations in the engine, in addition to the kernel's own integral. The STEP source reader uses the STEP loops in `crates/engine/src/exact/import/flux.rs`; `import.rs:168,181,189` compares that result with a newly built kernel solid at relative tolerance 1e−6. The body subsequently shown goes through `exact/measure.rs`, with different trim, Gauss-order, edge correction and bound code. The built-body value stored with the import is not the source integral. I logged the source return directly on a scratch build (`step-flux.log`).

| Part | STEP source flux | Imported kernel | New volume | Reference |
| --- | ---: | ---: | ---: | ---: |
| R10 ball | 4188.790204786391 | 4188.790204786391 | 4188.790204786391 | 4188.790204786391 |
| Frustum 6/2 | 816.814089933346 | 816.814089933451 | 816.814089933346 | 816.814089933346 |
| Crossed bore | 12316.306401918964 | 12316.306495040822 | 12316.306202262551 | 12316.30620226256 |
| Designer's bracket, exported STEP | 96115.916292661379 | 96115.920922784106 | 96115.920554214652 | 96115.9205542 |
| Spline sweep | 3200.000000000000 | 3199.999999990123 | 3200.000000000001 | 3200 |
| Rational circle-square loft | 1876.808021370706 | 1876.808021415473 | 1876.808021415276 | 1876.808021415276 |

The bracket's written bound grows to **0.000368569454**. The hidden window writes **96115.921**. This is a successful disagreement check. The source flux for this specific saved STEP is 0.00426 below the new answer; the importer's relative criterion admits it. I also requested STEP export for the two-arc full torus. Its self-read failed with “the boundary does not enclose a positive solid”; it wrote no STEP. The native two-arc torus and its bore built exact.

I exported nine named copies through both release binaries. Seven succeeded on each. The STEP DATA sections have identical SHA-256 digests between the two binaries for ball-trim-pole, nurbs-loft-hole, parted, ph-spline-end-hole, shallow-1e-07, sphere-plane-z3, two-roots. In the split body both serialized solids give 10800 mm³. The independent roots export as 1320 and 90π. The other two exports explicitly refused on both releases. The two-arc torus failed the closed-positive-solid check, and the crossed bores with 1e−5 offset failed triangulation of five boundary edges on face 6. For the drilled sphere the STEP reader gives **7147.237329418903**, the imported B-rep kernel **7147.237530888321** and the new measure **128.537360347940**. The source representation retains material even when the window says zero. See `exchange.log`.

## 3. Attack on the bound

### The cap

On `7ec093a2` the **raw** cap bound was **0.000024175451535**, roughly one ninth of its subsequent 0.000213790045 movement. The kernel's then-reported bound was 0.000187041695. The kernel/measure difference widened the bound to 0.000212386556 before sketch propagation, still 0.00000140349 less than the inter-version change. With the actual sketch residual, the **window** bound was **0.000335804416**, which covers both the change and the hand value. This separates a false integration bound from the full presentation bound. `first-display.tsv`, `first-instrument.tsv`: first run used an unmodified archive and a diagnostic example, second also logged the internal bounds.

| Measurement | Volume | Raw half-width | Full window half-width |
| --- | ---: | ---: | ---: |
| Kernel on both builds | 85877.942335649044 | 0.000187041695 (old display estimate) | — |
| First layer | 85877.942548035600 | 0.000024175452 | 0.000335804416 |
| Head | 85877.942334245556 | 0.000014152088 | 0.000137569948 |

By the nominal dimensions the volume is **85877.942329604**. Start with π(50²·8+20²·30). Remove π15²·15, the 2-mm-deep annulus π(26.5²−23.5²)·2 and four stepped holes π(3.3²·1.2+5.5²·6.8) each. Add the R2 concave shoulder using shells at r=22−2sin θ with height 2(1−cos θ). Subtract π(R−1/3) at each outside chamfer R=20,50. Finally remove half the common volume of R20 and R2 perpendicular cylinders for the radial hole. Simpson refinement 256 to 16384 panels gives a stable last nine decimals. Head is closer to this *nominal* figure.

The supplied saved file has a pocket radius of **14.99999999499995**, increasing volume by 0.000007068654370. The six saved revolve vertices agree within 2.2e−13 mm with a meridional rotation of 4.76757e−12 radians and a translation. Applying Pappus to the turned, filleted and chamfered section increases volume by another 0.000000462332. The resulting **saved-dimension estimate is 85877.94233713**, about ±0.0000001 allowing for where the counterbores seat and the radial drill ends; the four seats contribute at most 5.3e−8 and the radial end less than 5e−9 in this calculation. Both round to **85877.942**. A separately requested 1e−9 legacy integration returned 85877.942337227869. The kernel is nearer to the saved-dimension reference. Both current results are inside the head bound. The first-layer raw interval misses on either interpretation. See `probes/cap_saved.py`, `cap-saved.log`, `probes/gate-truth.py` and `gate-truth.log`.

I instrumented the head's split criterion without changing its arithmetic (`probes/floor.py`, `floor.log`). For this cap 335 leaves stopped on slow convergence, on faces 0/8/23 (166/150/19), none at depth 12. Absolute high–low volume differences of stopped leaves sum to **2.1326920e−5**; across all leaves **2.3445533e−5**. The propagated absolute differences *after signed accumulation within each face* sum to **2.5936316e−6**. Add **3.4221869e−8** rounding and **1.1524235e−5** maximum normal residual times area to obtain 1.4152088e−5. The two-order comparisons are measurements. Treating their signed aggregate as an enclosure is an assumption. Lines 799–808 look only at area and volume during subdivision. Line 607 takes absolute values after the face sum, so errors of opposite sign on different leaves cancel. First-layer node count 1,426,240; head 27,920.

### Trims, Newton and close geometry

The drilled sphere in finding 1 supplies an accepted, recognized face on which the two orders agree and both are wrong. The actual retained spherical area and wall area add to **1899.350519479261**. The area supplied by the new integral is **144.675479385638 ±2.5144e−12**. The kernel's area **1899.350505985801** is the widened upper endpoint, which also misses. Other offsets produce a negative integrated volume without an unknown-face flag. At offset 6 with the axial drill the raw figure is **−35.059940416971 ±1.024e−10**, the kernel is **7092.210434554206**, and truth is **7092.210433084907**. The final window writes **7092.2**, without any indication that the new integral was discarded. The unmodified body has two faces.

`measure.rs:330–374` uses the fitted curve as a seed, two surface normal distances plus a plane normal to the original tangent as its three equations. An edge judged tangent at its middle, a seam, a canonical line/circle/ellipse or a nearly linear curve bypasses correction. At a node, normals within a cross-product magnitude of 1e−4 or a singular tangent-rate solve also fall back to the fitted edge. The code records largest displacement, but the bound at lines 623–627 uses the final *normal miss*. A point on the other branch of an intersection can have zero normal miss. Vertex iterations have the same limitation. The zero-offset equal-radius Steinmetz saddle passed. At offset 1e−5 the kernel refused exact and the final facet bound missed. The unequal-bore ±1e−5 exact failures are reproducible. I did not establish an individual Newton node switching branches in those parts; the volume errors alone do not prove it. `diag.log` records fitted directions, corrections and face contributions. On the sphere, edge iteration can run all 30 steps and still accept the point. This sphere's tiny residual is consistent with accurate cut curves; the wrong spherical complement independently explains the gross measurement.

`measure.rs:955` marks nonfinite face bounds unknown. Failed per-face quadrature records the face and reason at line 612. A fatal walk error becomes `None` in `exact.rs:246`; `digits.rs:221` also rejects nonfinite/nonpositive total properties and any unknown face. In all these cases the entire body gets the old kernel values and bounds. The normal inspector has no message for this fallback. General supported parametric evaluators are tried on other surface kinds. A finite but wrong result from a known face can pass. No kernel type or unsupported curvature is replaced by a plane in this path. `plane: true` on the analytic cone describes how its polynomial primitive is integrated.

For close parallel drills the new finite allowance examines same-frame Hole/Holes with positive aligned axes and radii within its threshold. It compares the lateral component of their separation. Applying this allowance to volume alone explains why the identical Boolean route is unprotected and the dedicated Hole's area fails. The explicit projected-distance formula can lose relative precision when nearly coincident axes differ greatly along their length. The table distinguishes that code observation from the cases actually reproduced. For the equal-radius two-Hole counterexamples with one start in the existing empty bore the app expressly refuses the root. Using partial-depth bores from each end creates buildable opposed and concentric controls.

### What the close cases actually wrote

The full unrounded triples and both bounds appear in §2. These are final property-panel strings, read through Makepad remote control.

| Configuration | Actual window volume in mm³ |
| --- | --- |
| cross-near-axis | volume 45350.05 |
| near-cross--1e-05 | volume 45350.05 |
| cross-near-touch | volume 45141.151 |
| concentric-tools | volume 164292.037 |
| concentric-blind | volume 164292 |
| opposed-blind | volume 164292 |
| wall-near-inside | volume 22429.204 |
| wall-near-outside | volume 24000 |
| step-near | volume 18000 |
| same-pattern-1e-5 | volume 164292 |
| same-pattern-3e-5 | volume 164290 |
| seat-1e-05 | volume 17352.8 |
| translate-case-1000000-plus | volume 23434.51 |
| million-radius-3.5 | volume 23230.309 |
| mirror-cross | volume 24632.612 |
| mirror-pole | volume 0 |
| pattern-pole | volume 0 |
| import-hand-bracket | volume 96115.921 |
| nurbs-loft-hole | volume 1865.526 |
| ph-spline-end-hole | volume 3162.857 |
| decision-stock | volume 1000000.001 |
| decision-0.01 | volume 1000000 |

For the unequal crossed bores, I also integrated the cylindrical **face areas**, independently of the closed volume. If z=d+b sin θ, the material removed from the X-bore wall is 4ab²∫cos²θ/√(a²−z²) dθ and from the Y-bore wall 4b∫√(a²−z²) dθ, over ±π/2. The outer four trims and remaining two box walls account for 8000−2π(a²+b²). At d=1e−5 the X interior face should have area 943.560647047084. The new quadratures give 943.564047045 at both orders, and its flux is −1258.085396060 rather than −1258.080862729. The top and bottom Y interiors are symmetric, each **219.456677639792**. The new measure gives **219.456677640 and 219.456406788**. At d=0.001 the same traces give both halves correctly. Nonzero displacement 6.0638e−6 and final normal residual 2.3093e−14 are insufficient to characterize the boundary-area error. See `cross-face-oracle.log` and `diag.log`.

At the pole-bore intersection I separately logged the termination criterion. At two accepted nodes the 30th Newton increment was 2.4062e−14 and 2.1309e−14 mm, both above the 1.3e−14 criterion. Their residuals were 6.94e−15 and 6.81e−15; there was no convergence failure signal. See `newton2-stop.log`. In a private negative control I marked the first face of the otherwise-correct crossed-bore part explicitly unknown, then separately made the body walk return an error. Both kept the displayed body exact, with no approximation reason, and silently returned the old **12316.306491368287 ±0.001513452318**. The undisturbed engine normally measures that body as **12316.306202262551 ±1.83e−9**. See `unknown2-{raw,display,walk}.log` and `probes/fallback.py`. The negative-volume sphere is an unmodified production example of the same fallback path.

The simple chart-box stress set uses six degree-one spline faces, dimensions 20×10×0.0004 through 0.2. Files with `-at-` move only the document’s outer pose and the B-rep remains in its local frame. In files with `-world-` I instead wrote the STEP control points and trims at X=1e6 or 1e7; the directly measured centroid confirms that the B-rep really was there. Their exact volume intervals held. Box translation is therefore not sufficient by itself to trigger the round-bore regression.

On the exact equal-radius saddle, 1,996 samples on the cylindrical intersection used the unmodified curve. The two branches are the planes y=x and y=−x, and all 1,964 samples more than 1e−8 mm from the crossing stayed on the fitted branch. At a 0.0001 axial offset 16,480 samples went through correction, with maximum movement 0.000228608036 mm. None of the tested points switched cylindrical quadrant. This test by itself cannot prove continuation on every possible curve. See `probes/saddle_nodes.py`, `saddle-nodes-summary.log`. Counts include repeated evaluations by the measurement driver.

A cut at **x=3** supplies an independently verified failure of the inner closest-surface iteration at `crates/engine/src/exact/measure.rs:239–262`. The point (3.0000000000, −9.0218210052, 7.3216627722) lies on both the plane and the radius-12 sphere. After all 50 steps, the function returned the surface point (−2.1018695575, −11.7423383247, −1.3037005145), **10.3839866764 mm away**, including 4.4927991373 mm of reported normal miss. The accepted kernel volume is **4948.007720028526**, the new integral **2714.336052701582 ±4954.205212073334**, the closed volume **4948.008429403924**. The window writes **0 mm³**. The allowance contains this truth. The same cut on Z has tiny residual and misses even its widened bound. See `sphere-plane-x3-foot.log`, `sphere-plane-x3-nodes.log`, `foot-window.log`.

For the drilled ball, the old volume and area half-widths were 0.0492822483 mm³ and 0.00582088254 mm², and both enclosed the independent references. The original kernel half-width for the unequal crossed-bores counterexample was **0.000813558749** around 45350.055996897900, which contains 45350.05601040144. The head expands only to the old central value, discarding the far side of that original uncertainty. For the translated Ø7 bore the previous volume half-width was 0.00000148814836, and the shallow frustum’s previous centre half-width was 0.00000001440277. See `main-bound-references.tsv`.

## 4. Three faults put back independently

Each mutation ran alone in the private head archive `mutation/`, with its own target directory. `probes/mutate.py` restores the pristine source between runs. The unified diffs are `probes/kernel.diff`, `edge.diff` and `quadrature.diff`. The model table, both engine tables and the app’s window-digit test were run from their ordinary entry points. The following matrix identifies every model-table row that the actual assertion rejected. Some rows have two failing assertions.

| Mutation | Failed model rows / assertions | Engine tests | App digits test |
| --- | --- | --- | --- |
| Write the kernel's result (clear `mesh.measured`; preserve the head’s document uncertainty rule) | 93 / 93 | `every_exact_body_of_the_table_is_written_to_three_decimals` failed on ball r500 and crossed fitted edges. Both other facet tests and `plane_frames` passed. | Failed on the reviewer's Ø32 crossed-bores block, writes to 0.1 |
| Leave every edge on its fitted curve, including its original span | 10 / 12 | All four tests in the two engine targets passed. | Failed on R10 drilled by r2, writes to 0.1 |
| Keep only the Gauss spread, remove the residual and rounding allowances in raw volume, area and moments | 27 / 49 | The exact facet test and the base-plane test failed; details below. | Passed |

The original “12 rows” claim describes old rows that lose three-decimal precision. On head, **21** kernel-window rows have a width above 0.0005, including **nine N3** cases added later. Twelve old rows remain. The **93** failures also include equality-to-the-new-integral and minimum-bound assertions. A failing bitwise equality is not evidence that the corresponding visible digit changed.

**Rows whose kernel width exceeds 0.0005:** a cylinder r 10 drilled r 2 along Z, a cylinder r 10 drilled r 2 along 45 degrees, two equal cylinders r 5 crossed (Steinmetz), bores 16 and 16 crossing in a block, 0 apart, bores 16 and 12 crossing in a block, 0 apart, bores 16 and 8 crossing in a block, 4 apart, a hole of 0.5 through a cylinder r 1000, clamp-built.solid: the chamfer on the slit rims, clamp.solid: the chamfer on the slit rims, sheave-built.solid: the second set screw (hand, 4 decimals), N3: plate 30x200x30 bored 10, patterned 1e-4 apart, N3: plate 30x200x30 bored 10, patterned 3e-5 apart, N3: plate 30x200x30 bored 10, patterned 1e-5 apart, N3: plate 300x1000x300 bored 100, patterned 1e-3 apart, N3: plate 300x1000x300 bored 100, patterned 5e-4 apart, N3: plate 300x1000x300 bored 100, patterned 2e-4 apart, N3: plate 300x1000x300 bored 100, patterned 1e-4 apart, N3: plate 300x1000x300 bored 100, patterned 3e-5 apart, N3: plate 300x1000x300 bored 100, patterned 1e-5 apart, (facets' table) a ball r500, (facets' table) two bores crossed (edges the kernel fits).

| Model table row | Kernel | Fitted edge | Gauss only |
| --- | --- | --- | --- |
| a box | failed | — | failed |
| a cylinder | failed | — | — |
| a cone (frustum 6/2, 15) | failed | — | — |
| a torus by a Revolve of a D (20/5) | failed | — | — |
| a box, one edge filleted 2 | failed | — | failed |
| a box, four edges filleted 5 | failed | — | — |
| a box, one edge chamfered 3 | failed | — | — |
| a drafted Extrude up | failed | — | failed |
| a drafted Extrude down | failed | — | — |
| a bore along X through a block | failed | — | failed |
| a bore along Y through a block | failed | — | — |
| a bore along Z through a block | failed | — | — |
| a bore at 45 degrees through a block | failed | — | — |
| a cylinder r 10 drilled r 2 along Z | failed | failed | — |
| a cylinder r 10 drilled r 2 along X | failed | failed | failed |
| a cylinder r 10 drilled r 2 along 45 degrees | failed | failed | — |
| two equal cylinders r 5 crossed (Steinmetz) | failed | — | — |
| bores 16 and 16 crossing in a block, 0 apart | failed | — | failed |
| bores 16 and 12 crossing in a block, 0 apart | failed | failed | failed |
| bores 16 and 8 crossing in a block, 4 apart | failed | failed | — |
| a hole of 0.5 through a cylinder r 1000 | failed | failed | failed |
| a block with a round boss, mirrored and kept | failed | — | — |
| a round boss and its mirror image on a block | failed | — | — |
| a round cut and its mirror image in a block | failed | — | — |
| a hole 5 deep from each side of a plate | failed | — | — |
| a hole 7 deep from each side of a plate | failed | — | failed |
| a box shelled 2 | failed | — | failed |
| a cylinder shelled 2, its top open | failed | — | — |
| a Loft of two circles (10, 5, 20) | failed | — | — |
| a Sweep of a D along 25 | failed | — | — |
| clamp-built.solid: the bore | failed | — | — |
| clamp-built.solid: the slit | failed | — | — |
| clamp-built.solid: the cross hole | failed | — | — |
| clamp-built.solid: the chamfer on the slit rims | failed | failed | — |
| clamp.solid: the bore | failed | — | — |
| clamp.solid: the slit | failed | — | failed |
| clamp.solid: the cross hole | failed | — | — |
| clamp.solid: the chamfer on the slit rims | failed | failed | — |
| bracket.solid: the L and gussets | failed | — | — |
| bracket.solid: the chamfer | failed | — | — |
| bracket.solid: the holes | failed | — | — |
| bracket.solid: the slot | failed | — | — |
| bracket.solid: the fillet | failed | — | — |
| sheave-built.solid: the Revolve | failed | — | — |
| sheave-built.solid: the groove (hand, 4 decimals) | failed | — | — |
| sheave-built.solid: the keyway (hand, 4 decimals) | failed | — | — |
| sheave-built.solid: the lightening holes (hand, 4 decimals) | failed | — | — |
| sheave-built.solid: the first set screw (Up to Next into the bore) (hand, 4 decimals) | failed | failed | — |
| sheave-built.solid: the second set screw (hand, 4 decimals) | failed | failed | — |
| N3: plate 30x200x30 bored 10, patterned 1e-3 apart | — | — | failed |
| N3: plate 30x200x30 bored 10, patterned 5e-4 apart | — | — | failed |
| N3: plate 30x200x30 bored 10, patterned 2e-4 apart | — | — | failed |
| N3: plate 30x200x30 bored 10, patterned 3e-5 apart | failed | — | — |
| N3: plate 300x1000x300 bored 100, patterned 1e-3 apart | — | — | failed |
| N3: plate 300x1000x300 bored 100, patterned 5e-4 apart | — | — | failed |
| N3: plate 300x1000x300 bored 100, patterned 1e-5 apart | failed | — | — |
| (facets' table) a cone | failed | — | — |
| (facets' table) a torus | failed | — | failed |
| (facets' table) a cylinder | failed | — | — |
| (facets' table) a frustum | failed | — | — |
| (facets' table) a block with a round boss | failed | — | — |
| (facets' table) a plate with four holes | failed | — | — |
| (facets' table) a shelled box | failed | — | failed |
| (facets' table) a box with one edge filleted 2 | failed | — | failed |
| (facets' table) a box with four edges filleted 2 | failed | — | failed |
| (facets' table) a box with every edge filleted 2 | failed | — | — |
| (facets' table) a box with one edge filleted 5 | failed | — | — |
| (facets' table) a box with four edges filleted 5 | failed | — | — |
| (facets' table) a box with every edge filleted 5 | failed | — | — |
| (facets' table) a cone r1 h50 | failed | — | — |
| (facets' table) a ball r0.7 | failed | — | failed |
| (facets' table) a ball r500 | failed | — | — |
| (facets' table) a ball moved and turned | failed | — | — |
| (facets' table) a thin washer | failed | — | — |
| (facets' table) a long thin rod | failed | — | — |
| (facets' table) a filleted and shelled box | failed | — | — |
| (facets' table) a needle (a cone's tip) | failed | — | — |
| (facets' table) a block with one tiny fillet | failed | — | — |
| (facets' table) two bores crossed (edges the kernel fits) | failed | — | — |
| (facets' table) a cylinder cut short, the cut's edge chamfered 0.1 | failed | — | — |
| (facets' table) a ball shelled 0.3 | — | — | failed |
| (facets' table) a cylinder shelled 0.3 | failed | — | — |
| (facets' table) a cylinder shelled 0.3, its top open | failed | — | — |
| (facets' table) a cone shelled 0.3 | failed | — | — |
| (facets' table) a torus shelled 0.3 | failed | — | failed |
| (facets' table) a rounded box shelled 0.3 | failed | — | — |
| (facets' table) a ball shelled 1 | — | — | failed |
| (facets' table) a cylinder shelled 1 | failed | — | — |
| (facets' table) a cylinder shelled 1, its top open | failed | — | — |
| (facets' table) a cone shelled 1 | failed | — | — |
| (facets' table) a torus shelled 1 | failed | — | failed |
| (facets' table) a rounded box shelled 1 | failed | — | — |
| (facets' table) a ball shelled 2 | — | — | failed |
| (facets' table) a cylinder shelled 2 | failed | — | — |
| (facets' table) a cylinder shelled 2, its top open | failed | — | — |
| (facets' table) a cone shelled 2 | failed | — | — |
| (facets' table) a torus shelled 2 | failed | — | failed |
| (facets' table) a rounded box shelled 2 | failed | — | — |
| (facets' table) a block with a blind bore | failed | — | — |
| (facets' table) a block with a through bore | failed | — | — |
| (facets' table) a ring | failed | — | — |

**Engine rows with Gauss-only errors:**

**every_exact_body_of_the_table_is_written_to_three_decimals**

- a torus: 9869.604401 +- 0.0e0 does not hold 9869.604401
- a shelled box: 9024.000000 +- 1.3e-11 does not hold 9024.000000
- a box with one edge filleted 2: 23965.663706 +- 1.2e-11 does not hold 23965.663706
- a box with four edges filleted 2: 23862.654825 +- 2.0e-11 does not hold 23862.654825
- a ball r0.7: 1.436755 +- 0.0e0 does not hold 1.436755
- a ball shelled 0.3: 365.794482 +- 0.0e0 does not hold 365.794482
- a torus shelled 0.3: 1148.821952 +- 0.0e0 does not hold 1148.821952
- a ball shelled 1: 1135.162145 +- 0.0e0 does not hold 1135.162145
- a torus shelled 1: 3553.057584 +- 0.0e0 does not hold 3553.057584
- a ball shelled 2: 2044.129620 +- 0.0e0 does not hold 2044.129620
- a torus shelled 2: 6316.546817 +- 0.0e0 does not hold 6316.546817

**every_kind_of_solid_on_every_base_plane_holds_its_closed_form_and_reads_back**

- a drafted Extrude up on Xy: written 5247.894567706248 +- 2.0e-12 for 5247.894567706252
- a Hole through a plate on Xy: written 14060.707993412294 +- 6.1e-12 for 14060.707993412303
- a Hole through a plate on Xz: written 14060.707993412294 +- 6.0e-12 for 14060.707993412303
- a drafted Extrude down on Yz: written 5247.894567706248 +- 3.3e-12 for 5247.894567706252
- a Cut down through a plate on Yz: written 13457.522203923054 +- 6.5e-12 for 13457.522203923061
- a Hole through a plate on Yz: written 14060.707993412294 +- 6.5e-12 for 14060.707993412303

Full engine/app replay, quadrature — finished. Failing test names recorded so far: every_exact_body_of_the_table_is_written_to_three_decimals, every_kind_of_solid_on_every_base_plane_holds_its_closed_form_and_reads_back.

The extra full engine and app sweep under the quadrature-only mutation returned 1321 passed, 2 failed, 4 ignored. The only failing targets were facet_table and plane_frames.

Additional edge / mass-bin replay: 17 passed, 1 failed, 0 ignored. Failed: mass_properties::the_volume_the_window_writes_is_true_to_its_last_digit.

Additional edge / kernel-decisions replay: 3 passed, 0 failed, 0 ignored. 

Additional kernel / mass-bin replay: 17 passed, 1 failed, 0 ignored. Failed: mass_properties::the_volume_the_window_writes_is_true_to_its_last_digit.

Additional kernel / kernel-decisions replay: 3 passed, 0 failed, 0 ignored. 

The kernel and fitted-edge mutations received the model table, the exact facet and plane tables and the app window-digit regression individually. The extra full engine/app sweep was limited to quadrature within the review timebox. Extra mass tests run on the app binary target; the package declares no lib target.

## 5. Cost, decisions, gate and scope

`tools/gate/volumes.sh` matched **39/39**, with zero omitted comparisons. The table includes a recorded failed root. It consumed **295.6 s process CPU**, including **15.2 s** of the new integration measured on the kernel worker. The first hand-back recorded 379 / 84.6 s, the second 286 / 15.3 s, and an earlier main run 183 s on a quieter machine. Those three are historical, not measurements of this review.

I also rebuilt each of the 39 rows in a separate fresh process, waiting for the same final display-worker answer as the gate. Process CPU is user + system for the complete child, which includes in-process worker threads, preview and exact builds, retries and accepted intermediate features. “New CPU” is the independent thread CPU counter accumulated only inside the new integral. The third and fourth columns below are directly comparable drivers, repeatedly reading the same saved documents. The main driver was linked in scratch to the already-built gate libraries; I did not build or change anything in the gate checkout. The final two columns separately time a single legacy 1e−9 kernel volume/area integration after a successful exact build. They are a separate experiment and should not be added to the preceding totals.

| Gate file, in measured descending head CPU order | Feature | Head process CPU s | Main process CPU s | Head new CPU s | Head kernel-only s | Main kernel-only s |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid | #13 | 38.682 | 39.716 | 2.577 | 4.028 | 4.520 |
| tools/gate/parts/knob2.solid | #13 | 25.298 | 27.044 | 1.475 | 3.506 | 4.111 |
| crates/model/tests/fixtures/knob2.solid | #13 | 22.889 | 24.022 | 1.488 | 3.319 | 4.241 |
| crates/model/tests/fixtures/by-hand-5/cover-fresh-hole-timeout.solid | #15 | 22.827 | 17.810 | 1.271 | no accepted body | no accepted body |
| crates/model/tests/fixtures/by-hand-5/cap.solid | #16 | 16.758 | 11.351 | 1.140 | 0.391 | 0.517 |
| tools/gate/parts/cover.solid | #14 | 16.308 | 16.006 | 0.653 | 0.454 | 0.391 |

For all 39 per-file runs the head consumed 273.22 s, of which 14.87 s were in the new integral. Main consumed 292.20 s in the same driver. These isolated-process totals are separate from the volume-gate run. The two knob2 files have identical SHA-256 hashes. The first five distinct fixtures are knob-hole, knob2, cover-fresh-hole, cap and cover. Main had zero CPU from the new integral. Both binaries refused cover-fresh-hole #15, naming the four ineffective copies. The preceding accepted #14 cost 0.287293083 s head and 0.281442333 s main for a single legacy integral. The first direct main attempt for knob-hole timed out; its independent retry is logged in `main-kernel-retry.tsv`. Full timings: `all-cpu-{head,main}.tsv`, `{head,main}-kernel-cpu.tsv`.

I separately opened copies in the supplied **real main binary** and the release head binary with hidden windows. From startup through the final visible selection, the processes consumed these CPU seconds (head / main): **cap 26.62 / 33.31; knob-hole 82.41 / 68.94; knob2 27.42 / 27.81; cover 28.77 / 38.92; cover-fresh-hole #14 69.16 / 56.04**. Selecting the actual failed #15 gave **64.10 / 65.44**. These numbers include drawing and remote UI reads; run-to-run differences are not isolated integration cost. The property panel visibly goes from “checking exact geometry” and an approximate value to its final value on both. Knob-hole took more process CPU to reach that state on head; cap took less. No elapsed-time performance assertion was made. Both sides’ output and every owned PID/quit check are in `windows/` and `*perf-window*.log`.

### Modeling seam and decisions

The only changed app file is `app/src/mass_properties.rs`, with modifications in test code. Its production `BodyMeasures::from_mesh` reads engine Bounded values via `shown_volume`, `shown_area`, and `shown_centre`. I found no kernel type exposed to app or viewport and no call from their UI event handler into the integrator. `crates/engine/src/exact.rs:243–253` requests the measure on the kernel thread, counts thread CPU and returns to the exact-build worker. `vendor/csg_brep_model/src/engine.rs:881–900` clones the kept B-rep for this read; preparing trim curves mutates that private copy. The mesh keeps its original measures; `exact.rs:595` attaches a separate Written record only after acceptance. No vendor file differs. A superseded caller can leave a cancellable read, but the outer quadrature loop itself has no explicit stop argument. I did not measure cancellation latency.

I read the call sites of `combination::same_volume` and `copies_cut`, `crates/engine/src/hole_copies.rs`, `exact/acceptance.rs` and the stock/tool volumes and effects in `exact.rs`. The decisions still take worker kernel volumes (or the existing triangle values for a triangle decision). The acceptance tests compare original geometry/mesh data. No decision in those paths reads Written or a shown getter. The corner notch demonstrates exactly how the message and the visible change can coexist. It also happens on main because the unchanged decision uses a half-last-digit change threshold. The larger planar overlap at 1e−5 is a different case: both accepted integrals see an unchanged, already-snapped box.

### Gate values and independent references

| Part | Main gate | First layer | Head gate | Hand volume | Nearer |
| --- | ---: | ---: | ---: | ---: | --- |
| crates/model/tests/fixtures/knob2.solid | 22036.265483 | 22036.265822 | 22036.265822 | 22036.265822437 | head |
| crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid | 21954.234547 | 21954.234888 | 21954.234888 | 21954.234888209 | head |
| crates/model/tests/fixtures/by-hand-5/cap.solid | 85877.942336 | 85877.942548 | 85877.942334 | 85877.942329604 nominal; ≈85877.94233713 saved | head to nominal; main to saved |
| tools/gate/parts/pillow.solid | 215555.397888 | 215555.397853 | 215555.397853 | 215555.397850276 | head |

The knob reference integrates the outer R20 cylinder, the R4 toroidal top (outer radius 16+4cos θ), twelve radial circle-lens flute intersections and the D-shaped axial bore. The transverse M4 hole removes half the difference of the Ø25-stock/r1.65 and r3/r1.65 common cylinder volumes. The pillow reference uses the extruded upright with bored semicircular head, two concave R3 fillets on the 42 mm exposed beside each rib, two 20×20/2×8 ribs, two slotted openings of depth 12 from the top of the base, the difference of two common-cylinder integrals for the oil hole, and both bore-rim chamfers. The cap formula and saved-dimension correction are in §3. The tighter independent kernel re-integration gave 85877.942337227869 on both builds, close to the saved-dimension reference. See `probes/gate-truth.py`, `pillow-stages.tsv`, `gate-truth.log`, `cap-saved.log`.

The pillow ranking compares the gate against its nominal design dimensions. For the 120-mm base in pillow-v1 the same integral gives **191555.397850276** and head is nearer. Requesting the kernel’s 1e−9 integral still gave **215555.397889456** for the main pillow, so tightening the kernel’s integration does not reproduce the nominal hand figure. See `pillow-kernel-tight.tsv`. The actual pillow windows read head 215555.4, main 215555.4 mm³. See `pillow-windows.log`.

The first layer changed 20 file rows. The final head changes **19**. The pillow-h60 line returned to the main value, while cap changed a second time. The table shows all 20 first-layer rows, including the reverted row; I only rank which value is closer where an independent reference was available.

| Gate file | Main | First layer | Head |
| --- | ---: | ---: | ---: |
| crates/model/tests/fixtures/by-hand-5/cap.solid | 85877.942336 | 85877.942548 | 85877.942334 |
| crates/model/tests/fixtures/by-hand-5/cover-mirror-timeout.solid | 61755.921458 | 61755.921457 | 61755.921457 |
| crates/model/tests/fixtures/by-hand-5/cover-planecut-timeout.solid | 61755.921458 | 61755.921457 | 61755.921457 |
| crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid | 21954.234547 | 21954.234888 | 21954.234888 |
| crates/model/tests/fixtures/cover-6x4.solid | 90936.681206 | 90936.681205 | 90936.681205 |
| crates/model/tests/fixtures/knob2.solid | 22036.265483 | 22036.265822 | 22036.265822 |
| crates/model/tests/fixtures/recheck-border.solid | 163441.273438 | 163441.273432 | 163441.273432 |
| samples/bracket.solid | 116586.567629 | 116586.567630 | 116586.567630 |
| samples/flange.solid | 77851.393468 | 77851.393462 | 77851.393462 |
| tools/gate/parts/bracket-session8.solid | 96115.920555 | 96115.920554 | 96115.920554 |
| tools/gate/parts/cover-6x4.solid | 90936.681206 | 90936.681205 | 90936.681205 |
| tools/gate/parts/cover.solid | 90936.681206 | 90936.681205 | 90936.681205 |
| tools/gate/parts/enclosure.solid | 77973.774294 | 77973.774293 | 77973.774293 |
| tools/gate/parts/flange.solid | 255840.376008 | 255840.376009 | 255840.376009 |
| tools/gate/parts/knob2.solid | 22036.265483 | 22036.265822 | 22036.265822 |
| tools/gate/parts/pb2.solid | 248503.238908 | 248503.238912 | 248503.238912 |
| tools/gate/parts/pillow-160-approx.solid | 215555.397888 | 215555.397853 | 215555.397853 |
| tools/gate/parts/pillow-h60-approx.solid | 222167.666318 | 222167.666311 | 222167.666318 |
| tools/gate/parts/pillow-v1.solid | 191555.397846 | 191555.397850 | 191555.397850 |
| tools/gate/parts/pillow.solid | 215555.397888 | 215555.397853 | 215555.397853 |

### Unmodified release tests and demos

- Engine: 443 passed, 0 failed, 0 ignored by the test declarations. Cargo status 0.
- App (all targets): 880 passed, 0 failed, 4 ignored by the test declarations. Cargo status 0.
- All release demos: demos: 34 passed, 0 did not. Invoked `tools/gate/demos.sh` directly against the branch release binary, with no wrapper around the executable. See `demos.log`.
- App-declared ignores: two controller timing checks, `time_sketch_dimension_and_drag`, and the sketch-solver parity replay of the demos. The ordinary app test command ran the entire crate at its default settings. They are excluded from the pass count.

## Preservation, remaining limits and replay evidence

I saved five previously copied paths through the real toolbar and reopened them. Parsing the on-disk documents before and after with the same serializer gave identical canonical JSON for the split solid, two independent roots, the shallow frustum, the crossed bores and the drilled sphere. Selecting the independently defined box, sphere and box again gave 1000, 0 and 1000 mm³. The sphere's incorrect figure follows its own selected root. I found no loss of document contents or selection of another root in those probes. See `save-check.log`, `selection.log`, and `windows/head-selection/`.

The saved bodies are in `parts/`, STEP sources in `step/`, remote panel text and GPU captures in `windows/`, and every temporary source, mutation diff and reference calculation in `probes/`. I did not run manual edits for every shape on both releases. The volume matrix identifies the head window readings by root. All numerical comparisons use independent references where identified. I did not find the identity of a wrongly selected Newton branch. I did not recover a native polynomial-spline Sweep guide from a file format that cannot represent one. I used the native arc and loft plus real imported spline solids and native Hole features instead. I did not identify a naturally unknown face on an accepted exact root; forced unknown and fatal-walk controls exercise those paths directly. I did not compare every entry in the volume gate against an independent hand integral, or time the duration of drawing on the shared machine. The cost section identifies the independent references and the CPU measurements taken. The declared ignored app tests were excluded by the ordinary test command.

The final `git status --short` was empty at detached `096ab411`. No commit or product-file edit was made. The private mutation source was restored after the replays.

The final `pgrep -x solid` and command-path check found zero remaining review windows among 136 recorded process IDs. All manual launches used named scratch copies and the hidden GPU window.


Clock readings from `date` were Sat Dec  5 02:18:56 PST 2026 and Sat Dec  5 03:33:52 PST 2026.
