Shelve — `spacing-0.0001.solid` writes `volume 164292 mm3` on the branch and `volume 164291.837 mm3` on frozen main. Main is right to the thousandth.

**Confirmed wrong behaviour under N-110.** Open [the document](replay/side/spacing-0.0001.solid) and select Feature 3. The two 10 mm drills cut a 30 × 200 × 30 mm plate. For drill radius r=5 and spacing d=0.0001, the removed section is πr² + 2r² asin(d/2r) + d√(r²−d²/4). The remaining volume is **164291.836732051 mm³**. The two products actually write the different numerals above. The unrounded kernel value is identical on both builds, 164291.83673206918. Its written half-width widens from 0.000016207781510 to 0.204466690784 mm³. [Branch panel](replay/windows/head-side/spacing-0.0001.txt) · [Frozen main panel](replay/windows/main-side/spacing-0.0001.txt)

At 0.00015 mm the adjacent case gives branch 164292, frozen main 164291.737, reference 164291.736732051. At 0.000201 mm both give 164291.635, reference 164291.634732051. The 0.0001 mm case also appears among the engineer’s N3 rows. The separate original and reconstructed captures agree. [Engineer’s row on the branch](replay/windows/head-engineer/N3-30-0.0001.txt) · [Same row on frozen main](replay/windows/main-engineer/N3-30-0.0001.txt).

The regression is also present on the original `same-pattern-1e-5.solid`. Branch `volume 164292 mm3`, main `volume 164292.037 mm3`, reference 164292.016732051. At that spacing the kernel loses a sliver. At 0.0001 mm it resolves the sliver. The branch widens both in the same way. `crates/engine/src/digits.rs:264,312,345,397` adds the near-drill allowance to the kernel interval used as the fallback. The table at `crates/model/tests/measure_table.rs:470` compares with that altered baseline. An offer can fail every check and the fallback still differs from the frozen product.

Reviewed a3951c3a. Start Sat Dec 5 05:53:43 PST 2026. Frozen product SHA-256 bb4d6fe1a4a7afaecd91d205b483a25827cffc2a8b3f9ddfeb7e67cb1c890ce4.


**Confirmed wrong last digit, same displayed precision.** [Mirrored crossed bore](replay/cusp/cusp-mirror-cross-2.7.solid), final Feature 4. Branch `Mass 47.974 g`, main `Mass 47.975 g`, independent mass **47.974500000000022643… g**. [Branch panel](replay/windows/head-cusp/cusp-mirror-cross-2.7.txt) · [Main panel](replay/windows/main-cusp/cusp-mirror-cross-2.7.txt). [Four-copy pattern](replay/cusp/cusp-pattern-cross-2.7.solid) independently reproduces it. Branch `Mass 47.474 g`, main `Mass 47.475 g`, reference **47.474500000000014649… g**. [Branch panel](replay/windows/head-cusp/cusp-pattern-cross-2.7.txt) · [Main panel](replay/windows/main-cusp/cusp-pattern-cross-2.7.txt).

I deliberately chose densities within a few floating-point units of a decimal rounding boundary. The volumes themselves get closer. For the mirror the true volume is 24225.0785269211622995…, the new estimate 24225.0785269211410, and the kernel 24225.07883908177. The measure’s error interval contains the true volume. The formatter rounds its midpoint even when its endpoints print different characters. The independent oracle first sums a binomial series for the intersection of transverse cylinders, then integrates the product of their chords by 32- and 64-point Gauss–Legendre quadrature after a rational change of variables. Both decimal calculations agree well beyond the distinguishing digit. Treating the file’s dimensions and density as decimal numbers or as the doubles read by the application gives the same verdict. See [two independent mass calculations](replay/mass-second.log) and [series and chosen densities](replay/cusp.log). Relevant paths are `app/src/mass_properties.rs:94`, `crates/engine/src/digits.rs:249,537` and `crates/model/tests/measure_table.rs:479`. The table asserts raw interval containment and omits the derived mass.

**Mixed fallback, observed.** The [eccentric tube](replay/tubes/mixed-centre.solid) keeps both the kernel’s volume value and half-width, yet returns a measured centre. Both panels write `volume 1.106 mm3`. The branch centre is `(-2.346, 0, 0)`, frozen main `(-2.35, 0, 0)`. Subtract the first moment of the offset bore from the centred stock to get x = −δr²/(R²−r²). Both numerals correctly round at their respective steps. This demonstrates the per-quantity mechanism, as distinct from an entire-body refusal. [Branch](replay/windows/head-mixed/mixed-centre.txt) · [Main](replay/windows/main-mixed/mixed-centre.txt)


## 1. The corpus on both builds

W contains 208 named files and 209 root selections. E adds 243 recipes and placements from the engineer’s table. G adds 39 gate selections. W’s 209 and E’s 243 are the 452 rows. Gates that also occur as recipe inputs are counted in both requested populations. Each paired build result contributes volume, mass, area, three centre coordinates and its first available face, if supplied. Failure and undisplayed values are recorded separately. All further face picks are retained in the full comparison.

| Group | Paired measured roots | Quantities | Identical text | Finer, bound holds | Finer, misses | Finer, unknown | Coarser | Same step, different | Exact/triangles change | More literal decimals | Fewer literal decimals | Other differing text |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| W | 206 | 1442 | 1348 | 92 | 0 | 0 | 2 | 0 | 0 | 91 | 2 | 1 |
| E | 235 | 1645 | 1580 | 53 | 0 | 0 | 12 | 0 | 0 | 53 | 12 | 0 |
| G | 37 | 259 | 239 | 20 | 0 | 0 | 0 | 0 | 0 | 20 | 0 | 0 |
| all | 478 | 3346 | 3167 | 165 | 0 | 0 | 14 | 0 | 0 | 164 | 14 | 1 |

Among the 179 changed primary numerals, both displayed rounding bins contain the reference on 169, and only the branch does on 10. The ledger gives the result for each document.

Among numerals that literally gained decimals, the branch half-width contains the reference in 164 cases, misses in 0, and has no reference in 0.

The first classification uses the actual rounding step, the second counts the digits after the decimal point after trailing zeros are removed. “Bound holds” tests the unrounded estimate ± its half-width. “Digit right” tests the visible numeral at the formatting step, equivalent to checking its rounding bin away from ties. Main in the numerical ledger is the frozen revision’s calculation; the literal window captures use the supplied binary. A raw bound can miss even when its displayed digit is right. Mass units, the approximate qualifier and the three-decimal limit are preserved.

[All primary characters and references](replay/comparison-primary.tsv) · [Every face and bound](replay/comparison-all.tsv) · [Every changed character named by document and quantity, with which build is right](replay/named-character-differences.tsv) · [Actual GPU panels with independent references and the preceding feature named on failure](replay/physical-reference.tsv) · [Worker/GUI differences](replay/panel-worker-mismatch.tsv) · [Build refusals](replay/comparison-errors.tsv) · [Quantities without an independent reference](replay/unverified-reference.tsv).

The W display harness was linked separately to the release engine/model libraries of each revision. It submits real documents or exact recipes to DisplayWorker, waits for the final result and runs the same formatting as the panel and face pick. The engineer supplies both saved feature chains and engine recipes without document files. For these recipes the two-worker replay is the window-character check. The final physical panel survey is an additional check on saved W documents and G entries. I also picked the R10 sphere on both GPU windows; each said “Curved face of Feature 1, 1256.637 mm2”, reference 400π. The initial trimmed-ball selections timed out on both builds, as did three fresh opens. I then used Rebuild on the selected feature, waited for final exact geometry, and picked its spherical face. Branch “Picked: 1 face, 1782.116 mm2 in all”, frozen main “Picked: 1 face, 1782.1 mm2 in all”, independent retained area 1782.116204281 mm². [Branch face pick](replay/windows/head-rebuilt-pick/picked.txt) · [Frozen face pick](replay/windows/main-rebuilt-pick/picked.txt).

### Named losses of precision and changed numerals with the same or fewer decimal characters

| Document | Quantity | Branch | Frozen main | Reference | Digit right, branch / main |
| --- | --- | --- | --- | --- | --- |
| E/N3: plate 300x1000x300 bored 100, patterned 1e-4 apart | v | volume 82146000 mm3 | volume 82146008.4 mm3 | 82146008.36602552 | yes / yes |
| E/N3: plate 300x1000x300 bored 100, patterned 1e-4 apart, a million out | v | volume 82146000 mm3 | volume 82146008.4 mm3 | 82146008.36602552 | yes / yes |
| E/N3: plate 300x1000x300 bored 100, patterned 1e-5 apart | v | volume 82146020 mm3 | volume 82146018.5 mm3 | 82146017.3660255 | yes / no |
| E/N3: plate 300x1000x300 bored 100, patterned 1e-5 apart, a million out | v | volume 82146020 mm3 | volume 82146018.5 mm3 | 82146017.3660255 | yes / no |
| E/N3: plate 300x1000x300 bored 100, patterned 3e-5 apart | v | volume 82146020 mm3 | volume 82146015.4 mm3 | 82146015.36602552 | yes / yes |
| E/N3: plate 300x1000x300 bored 100, patterned 3e-5 apart, a million out | v | volume 82146020 mm3 | volume 82146015.4 mm3 | 82146015.36602552 | yes / yes |
| E/N3: plate 30x200x30 bored 10, patterned 1e-4 apart | v | volume 164292 mm3 | volume 164291.837 mm3 | 164291.83673205104 | yes / yes |
| E/N3: plate 30x200x30 bored 10, patterned 1e-4 apart, a million out | v | volume 164292 mm3 | volume 164291.837 mm3 | 164291.83673205104 | yes / yes |
| E/N3: plate 30x200x30 bored 10, patterned 1e-5 apart | v | volume 164292 mm3 | volume 164292.037 mm3 | 164292.01673205104 | yes / no |
| E/N3: plate 30x200x30 bored 10, patterned 1e-5 apart, a million out | v | volume 164292 mm3 | volume 164292.037 mm3 | 164292.01673205104 | yes / no |
| E/N3: plate 30x200x30 bored 10, patterned 3e-5 apart | v | volume 164292 mm3 | volume 164292.037 mm3 | 164291.97673205103 | yes / no |
| E/N3: plate 30x200x30 bored 10, patterned 3e-5 apart, a million out | v | volume 164292 mm3 | volume 164292.037 mm3 | 164291.97673205103 | yes / no |
| W/hundred-metres | area | area 20001600011 mm2 | area 20001600000 mm2 | 20001600010.995575 | yes / yes |
| W/same-pattern-1e-5 | v | volume 164292 mm3 | volume 164292.037 mm3 | 164292.01673205104 | yes / no |
| W/same-pattern-3e-5 | v | volume 164292 mm3 | volume 164292.037 mm3 | 164291.97673205103 | yes / no |


## 2. The nine findings

1. **Gone.** Pole drill 7147.238 / 7147.2. Plane cuts at z=3 and x=3 both give 4948.008 on both builds. All three formerly negative drills now give 7092.21 / 7092.2.
2. **Gone.** Shallow frustum centre (0, 0, 0) on both. True axial coordinate 3.33333333e−8 mm.
3. **Gone.** The displaced crossed bores read 45350.06 on both. Reference 45350.05601040144.
4. **Gone.** Ø7 bored block at X=1000000 reads 23230.31 on both. Reference 23230.3097998705.
5. **Still there.** Two explicit Boolean tools 0.00003 apart give 164292.037 on both. Reference 164291.976732051.
6. **Changed.** Both still give area 31926.106 for the 0.00001 pattern, reference 31926.109474500. Volume now reads 164292 / 164292.037. Independent volume 164292.016732051.
7. **Still there.** Step 0.00001 gives 18000 and “The cut removes no material” on both. Reference 17999.991. The grazing cut retains the old raw-bound miss but rounds correctly.
8. **Still there.** A 0.01 × 0.01 × 2 mm notch gives 1000000 and “The cut removes no material” on both. The stock read 1000000.001. The remaining volume is 1000000.0003500000.
9. **Still there.** Quarter-arc sweep reads “about 1580 mm3” on both. Reference 1579.136704. The triangle bound misses even though the approximate text rounds correctly.

[Original documents, with full panel characters including the subsidiary cases](replay/nine.tsv).

## 3. Selection and fallback

`crates/engine/src/digits.rs:249` implements `refined`. It requires a finite, nonnegative new half-width, complete containment (absolute difference of values plus the new half-width ≤ kernel half-width), and a strictly finer formatting step. Volume, total area and each selected face call it independently. The three centre coordinates are tested separately, but all three must pass together or all three fall back (line 441). A body-wide refusal in `Written::checked` suppresses all refinements. A volume-only rejection allows another quantity through. The final panel transforms the selected local centre to world coordinates and passes its single error to each component. The panel computes mass by scaling the selected volume and error. Neither computed quantity is compared to main’s final characters. A certified interval may cross a rounding boundary.

The value and bound actually returned on rejection are the branch kernel pair. They contain no contribution from the rejected quadrature. They do carry the branch’s extra near-drill uncertainty. That is the source of the difference from frozen main. In the table itself, the large N3 plate spaced 3e-5 at x=1e6 uses kernel volume and measured surface area. The route list records material-property families only and omits individual faces and mass.

“Measure” means at least one of five bounded pairs differs from the branch kernel pair, possibly with identical printed text. “Kernel, measure checked” means the integral completed and passed the shape-level checks, but every tested bounded pair came from the kernel. The estimates need not agree. A failed containment or equal/coarser step suffices. For sphere-plane-z3 the raw estimates differ by 0.00008755 mm³, far more than the kernel’s 0.000000577 half-width. Both would print 4948.008. Frusta with near-coincident radii can also hit the 0.001 formatter floor. “Refused” means an unknown surface/edge, failed closure, or other body-wide rejection led to the kernel. “Triangles” bypasses the exact measure. A modeling failure produces no measurement row. The independent table run has 299 checked-and-unused rows when the three control frusta are included, 296 without those controls. It has 73 Measure, 11 Refused, 58 Triangles, and 11 not built. The 296 are not confirmations of numerical agreement. The per-quantity rejection string returned by refined is dropped by unwrap_or(kernel). Mesh::measure_refused() at digits.rs:498 preserves the body-wide refusal. A caller can see that an offer finished without learning each rejected quantity’s specific reason from that field.

## 4. Geometric checks and repairs taken out

`crates/engine/src/exact/measure.rs:578` chooses the midpoint of vertex extents, subtracts it before moments and restores it to the centre. The long shallow cone’s primitive also gets a local base when its apex lies too far away. `measure.rs:968` bisects a loop piece while its volume/area difference warrants it, to at most depth 12, with a convergence threshold after depth four. The accepted leaf contributes componentwise absolute high/low differences to the bound. The three axis-volume integrals are checked pairwise, each using the sum of their respective errors. The reported volume error includes at least their full range. The normal-flux test uses the largest component error for all three axes, with a fitted-edge allowance. The bounding-box check at digits.rs:226 allows the centre error plus 0.001 times body size beyond the extrema. Both first-moment formulas and the normal-flux sum are checked (`measure.rs:736–772`). Whole sphere/torus candidates use face-use orientation before adding the full surface for the complement. On surfaces that are not closed in both parameters the code still chooses the sign that makes the single bounded region positive (`measure.rs:702`). This is normalization of the uniquely bounded region, so the stronger claim that no signed area is ever examined is inaccurate.

An unsettled endpoint or face projection fails the edge and hence the offer. The threshold is 1e−12 times one plus the absolute **world** position norm. A fitted point may move 5e−5 mm, ten times the kernel’s fit tolerance. The loop-gap threshold instead depends on body size. These are numerical acceptance tests, not proofs of topology. Whole-body acceptance is necessary and insufficient to certify a printed rounding bin (see the mass documents).


### Faults reintroduced in the private archive

| Fault restored | Distinct named rows failing | Cause of failure |
| --- | --- | --- |
| Fallback widened around measure | 299 | 299 route mismatches. 14 rows failed figure assertions and one other failed placement. Thus 15 without route checks. |
| Closure checks removed | 5 | All five failed both figure and route. |
| Positive-area sign convention restored | 11 | Route only. Four trimmed drill/ball documents, five plane cuts and two mirror/pattern copies are identified individually below in the assertion ledger. |
| World origin for the integration frame | 7 | Six placement comparisons, one recorded route. |
| Convergence requirements removed | 6 | Route only. The numerical assertions alone catch zero. |

I reapplied the engineer’s specified mutation edits to my own archived source, then ran the suite and counted failing named assertions from my own logs. The convergence mutation relaxed both the residual and maximum movement limits. Each private mutation ran the full 452-row suite, using its own build target. All five independently failed. The two acceptance-only mutations (signed-area and convergence) can return the same printed text through different routes. [Exact mutation and failing assertions, named row by row](replay/mutation-details.tsv) · [Summary](replay/mut-summary.txt) · [Mutation scripts](replay/probes/putback-local.py).

With the widening, old sign selection and permissive edge iteration restored together, the isolated closure diagnostic rejects both plane cuts (|Σn dA|≈848.2 mm²), the pole drill (46.43 mm²), and the shifted crossed bores (5.375e−4 versus tolerance 3.185e−8 mm²). The three other drills produce negative volumes and are refused before the closure diagnostic. [All independent axis integrals and refusals](replay/closure-only.log).

## 5. New documents

The first pair in each field is branch / frozen main. These are new saved documents, including an at-origin reconstruction of the engineer’s 0.0001 mm N3 control. Each has an independent geometric volume reference. Complete areas, centres, picked face areas, bounds and the two formatted outputs for every quantity are in the linked tables. Formulae use slice integrals of cylinder chords, disk unions, coaxial torus sections and the first moments of removed material. The two-body file contributes two independently selected roots.

| New part or selected root | Branch volume | Frozen main | Independent mm³ | Branch bound holds |
| --- | --- | --- | --- | --- |
| C/cusp-mirror-cross-2.7 | volume 24225.079 mm3 | volume 24225.08 mm3 | 24225.078526921163 | yes |
| C/cusp-pattern-cross-2.7 | volume 48450.157 mm3 | volume 48450.2 mm3 | 48450.157053842326 | yes |
| S/chamfer-after-drill | volume 23561.819 mm3 | volume 23561.819 mm3 | 23561.819497250202 | yes |
| S/far-y-turned | volume 12316.306 mm3 | volume 12316.31 mm3 | 12316.306202262555 | yes |
| S/far-z-turned | volume 12316.306 mm3 | volume 12316.31 mm3 | 12316.306202262555 | yes |
| S/fillet-after-drill | volume 23622.21 mm3 | volume 23622.21 mm3 | 23622.2097486251 | yes |
| S/metre-plate | volume 8399998.492 mm3 | volume 8400000 mm3 | 8399998.492035527 | yes |
| S/mirror-cross-2.7 | volume 24225.079 mm3 | volume 24225.08 mm3 | 24225.078526921152 | yes |
| S/pattern-cross-2.7 | volume 48450.157 mm3 | volume 48450.2 mm3 | 48450.157053842304 | yes |
| S/shell-1.3 | volume 3305.016 mm3 | volume 3305.016 mm3 | 3305.0160000000014 | yes |
| S/spacing-0.0001 | volume 164292 mm3 | volume 164291.837 mm3 | 164291.83673205104 | yes |
| S/spacing-0.00012 | volume 164292 mm3 | volume 164291.797 mm3 | 164291.79673205104 | yes |
| S/spacing-0.00015 | volume 164292 mm3 | volume 164291.737 mm3 | 164291.73673205104 | yes |
| S/spacing-0.000175 | volume 164292 mm3 | volume 164291.687 mm3 | 164291.68673205105 | yes |
| S/spacing-0.00019 | volume 164292 mm3 | volume 164291.657 mm3 | 164291.65673205105 | yes |
| S/spacing-0.000199 | volume 164292 mm3 | volume 164291.639 mm3 | 164291.63873205107 | yes |
| S/spacing-0.000201 | volume 164291.635 mm3 | volume 164291.635 mm3 | 164291.63473205105 | yes |
| S/spacing-8e-05 | volume 164292 mm3 | volume 164291.877 mm3 | 164291.87673205102 | yes |
| S/tiny-prism | about 0 mm3 | about 0 mm3 | 1.68e-06 | yes |
| S/torus-cut-r13.2 | volume 624.966 mm3 | volume 624.966 mm3 | 624.9660669242099 | yes |
| S/torus-cut-x4.25 | volume 1311.888 mm3 | volume 1312 mm3 | 1311.8884291924485 | yes |
| S/two-new-roots#1 | volume 1452 mm3 | volume 1452 mm3 | 1452 | yes |
| S/two-new-roots#2 | volume 363.168 mm3 | volume 363.168 mm3 | 363.16811075498003 | yes |
| T/mixed-centre | volume 1.106 mm3 | volume 1.106 mm3 | 1.1058345319402298 | yes |
| T/tube-0.00016 | volume 0.804 mm3 | volume 0.804 mm3 | 0.8042445023281098 | yes |
| T/tube-0.00022 | volume 1.106 mm3 | volume 1.106 mm3 | 1.1058345319402298 | yes |
| T/tube-0.0003 | volume 1.508 mm3 | volume 1.508 mm3 | 1.5079531639895474 | yes |
| T/tube-0.0004 | volume 2.011 mm3 | volume 2.011 mm3 | 2.010599192104485 | yes |
| T/tube-0.001 | volume 5.026 mm3 | volume 5.026 mm3 | 5.026422582037526 | yes |
| T/tube-0.003 | volume 15.079 mm3 | volume 15.079 mm3 | 15.078513763875716 | yes |

The seven thin tubes test cancellation between almost-equal cylinders, including the tube that mixes kernel volume and measured centre. All 30 new root volumes lie inside their branch bounds. The two density-tuned copies prove an incorrect mass digit at the same displayed precision on two different modifier chains. Independent volume and mass references are in the findings at the top.

[All seven quantities on each new body](replay/side-characters.tsv) · [New documents](replay/side) · [Eccentric tubes](replay/tubes) · [Density witnesses](replay/cusp) · [Dimensions and closed forms](replay/probes/side.py) · [New surface areas and centroids](replay/probes/side-geometry.py).

## 6. Six changed gate entries

Numbers here are mm³. These are the six-decimal regression-file entries. The panel formatter is capped at three fractional places. The two knob2 files are separate gate entries.

| Gate document | Frozen baseline | Branch | Independent integral |
| --- | ---: | ---: | ---: |
| crates/model/tests/fixtures/knob2.solid | 22036.265483 | 22036.265822 | 22036.265822438 |
| tools/gate/parts/knob2.solid | 22036.265483 | 22036.265822 | 22036.265822438 |
| crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid | 21954.234547 | 21954.234888 | 21954.234888209 |
| samples/flange.solid | 77851.393468 | 77851.393462 | 77851.393462236 |
| tools/gate/parts/pb2.solid | 248503.238908 | 248503.238912 | 248503.238911544 |
| tools/gate/parts/pillow-v1.solid | 191555.397846 | 191555.397850 | 191555.397850276 |

**The branch is nearer on all six.** For the knob, integrate the disk area remaining after twelve intersecting flute disks over the straight wall and toroidal rim. Subtract the D-bore and, on the drilled variant, integrate the difference of the two cylinder chords across the M4 tool disk. The tabbed flange uses horizontal circular slices clipped against both rectangular ears through the top chamfer. The pillow variants start with the extruded arch and bore, add rib and concave-fillet material, then subtract the slots, radial drill and two bore chamfers. For pb2 the 70 mm depth and 20 mm bore radius matter. [Flange and pb2 convergence](replay/gate-reference.log) · [Knob volume, area and centroid oracle](replay/probes/knob-area.py) · [Pillow calculation from W](probes/gate-truth.py)

## 7. CPU and application thread

The official volume gate used **217.0 s CPU on the branch and 206.8 s CPU on baseline**, a difference of 10.2 s (4.9%). The measured integral itself used **11.8 s** of kernel-thread CPU, or 5.4% of branch CPU. Both are single process-tree measurements on the shared machine. The gate runs the model’s test executable. I ran the baseline gate in a private source archive at c8ae5172. Its engine and model trees are identical to merge base 2787a6be. I verified this with git diff. The physical panel comparisons used the specified frozen executable. It was not necessary to build the shared checkout. [Branch gate](replay/volumes.log) · [Baseline gate](replay/base-volumes.log)

The display worker’s exact loop rebuilds on its background thread (`crates/engine/src/display_worker.rs:371`). The exact body read performs and times the integral on the kernel worker (`crates/engine/src/exact.rs:245`). The UI polls results and reads bounded values already attached to the mesh (`app/src/mass_properties.rs:32`); face picking reads the selected face’s existing bounded pair (`app/src/parts.rs:191`). The UI carries engine types and no B-rep kernel type on these paths. The logs record visible provisional measurements, then final exact values, without a wait for integration on the UI thread.


## 8. Tests, demos and expectations

The specified release build passed. Solid-engine passed 443 tests. The full app test crate passed 880, with four existing ignored tests. The model measure table passed all five tests, and the official volume gate reproduced all 39 lines on both revisions. The table gives 26 volume-only offers, 26 volume-and-area, 16 volume, area and all centre coordinates, and five area-only, for 73 refinements. Face-area and mass selection do not enter that route tally.

All 34 demos passed. [Direct demo-gate log](replay/demos.log) · [Engine and complete app logs](replay/suite.log) · [Unmodified measurement table](replay/table.log).

The three repair commits change no app or demo expectation relative to the previous measure hand-back. The model volume-gate oracle has six changed six-decimal lines and a comment change in its test. I checked all six numerically above. Earlier in the branch the mass-panel test switched from its own volume expectation to the chosen shown volume. This checks wiring and no longer independently checks which value ought to appear. The volume table permits the recorded kernel-error exceptions, skips bound checks without independent references and returns early for triangle rows. Its “no worse” comparison uses the branch’s altered kernel bound. No assertion checks a derived mass at a decimal rounding boundary. The new translated rows, per-leaf checks and route comparisons do add coverage, as the mutation results demonstrate.


## Coverage, repeatability and checks not run

The two GUI captures include 2 C, 35 E, 39 G, 21 S, 7 T, 209 W root selections. W is the original review, E the engineer’s saved stages and at-origin N3 documents, G the gate, S the new cases, T the eccentric tubes and C the two mass witnesses. The six panel fields give 1733 identical and 135 differing pairs, including the extra documents and fallback-to-input panels. Individual face text comes from the native display harness. [All actual panel pairs and their references](replay/physical-reference.tsv) · [Actual differences only](replay/physical-differences.tsv) · [Selection completeness](replay/physical-completeness.tsv).

The native survey contains 3346 original/engineer/gate property pairs and 210 new ones. 0 primary pairs lack a numerical design or independent surface reference. The extended face ledger keeps every returned index, including 599 property entries without a separate oracle. A blank cell means unverified. [Every unverified primary entry](replay/unverified-reference.tsv) · [Unverified entries including additional faces](replay/unverified-other-faces.tsv) · [All 30 new root/property sets](replay/side-characters.tsv).

A refused final feature has no final-body reference to compare. The app can explicitly show the last successful feature. For example concentric.solid says “Feature 3 failed. The hole axis no longer meets the body. Showing Feature 2”. I associated those panel characters with the preceding feature rather than attributing its volume to the requested cut. Both the model error and the physical readout are retained. Operational success and measurement accuracy are separate columns in the evidence.

For the 243 engineer recipes I did not synthesize 243 extra document files. The frozen and branch release worker harnesses replay every recipe, including every million-millimetre translation. 35 saved or reconstructed recipe selections were also opened on both real windows. I did not manually click each returned face. The native sweep exercises the same bounded face-area and formatter calls as a pick, for all supplied indices. I did not change release watchdog or build allowances.

Most numerical references are design integrals. Where such a calculation was unavailable I independently integrated the exported surface in Python. It reads the STEP topology, integrates area and first moments over its boundaries and translates moments back to the part frame. This measures the exported representation, which can carry fitted-edge error. It is weaker evidence of design intent than a closed form. The underlying file for each supplemental entry is listed. Faces with unique candidate areas were matched by geometry; clipped arcs and symmetric split faces were integrated separately when needed. [STEP references](replay/step-references.tsv) · [Independent code](replay/probes/step-quantities.py) · [Clipped faces, caps, curved sweeps and lofts](replay/probes/surface-oracles.py) · [First moments and spline-cut faces](replay/probes/remaining-surfaces.py).

I tried a STEP export from gate copies truncated by feature ID as an auxiliary face check. Four files had dependencies with larger IDs, so that construction failed. I discarded those temporary files and exported the actual tagged recipe without truncation in a separate native probe. The deliberate Sweep and Loft triangle routes have no exact STEP export; their sweep/section integrals are in the ledger. [Selected gate bodies](replay/recipe-gate.log) · [Selected engineer bodies](replay/recipe-author.log) · [Disjoint components](replay/multi-step.log).

In the first native pass the following had different final exact/triangle states. This table retains that run independently of the comparison ledger. Where a fresh pair returned exact bodies, the main count uses this repeated pair.

- G/tools/gate/parts/knob2.solid first returned 22000 (branch exact False) / 22036 (main exact True). Repeat 22036.266 exact / 22036 exact.

The knob2 discrepancy cleared on repeat and the two separate knob2 gate files agree when exact. The first-pass change in face count also changed which surface was face zero. The displayed warning, tested state and retry are distinct from the two reproducible N-110 counterexamples. [First worker pass](replay/first-worker-representation.tsv) · [Fresh runs](replay/worker-retries.log).

The four ignored app tests are the existing manual timing/latency checks and the test that separately replays every demo against the solver. I ran the complete requested app test crate with its default ignored flags, plus the sanctioned real demo gate. No manual persistence or export-dialog test was requested by this replay. I did not rerun the shelved first implementation’s mutation suite. All new mutation and measurement evidence here is for a3951c3a.


Final clock Sat Dec  5 07:28:15 PST 2026. The reviewed product worktree was clean at hand-back.
