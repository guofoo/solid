# holes6, after review R: the engineer's second hand-back (Codex, gpt-6.2-astra), 05:32 on 2026-12-05

Branch `holes6`, worktree `.worktrees/v017`, head `606b71a8`. Session `01a24525-42ef-7441-9e49-3397d7c7863f`. What it was told: `holes6-followup-1.md`. The engineer's message, as it came:

> Can this be merged: Yes. The round-seat regression is repaired, and indistinguishable bores leave an exact body.
> 
> HEAD `606b71a8`. Repair commits after `1307bfba` were `71799c52`, `dc8715d1`, `72a6ae5d`, `52a914c4` and `d140d306`. Main merges were `6e8aacfc`, `1138aa05`, `4f80ff72` and `606b71a8`.
> 
> **R0.** `HoleRow::place_drill` compares the moved ring with its seed’s supporting surface. Entry and signed radius agree within 10⁻⁸ mm, slope and direction projections within 10⁻¹². Continuous trim extrema use 64ε × max(1 mm, mouth radius). Both 0.01 mm overhangs were rejected. Restoring the plane-only test failed 32/42 cells.
> 
> | Reviewer’s part | Window status | Window and STEP / hand, mm³ |
> |---|---|---:|
> | Circular counterbore | 4 of 4 holes cut | 27698.2 / 27698.200 |
> | Axial counterbore | 2 of 2 holes cut | 27986.27 / 27986.267 |
> | Circular countersink | 4 of 4 holes cut | 27861 / 27861.359 |
> 
> `BORE_SEPARATION_MM` is 0.00015. “Copy 2 is 0.000001000 mm from copy 1, closer than two bores can be told apart: it is left out.” All 30 closed-form and STEP cells passed. Removing the limit failed 18. Across decreasing spacings, Linear cut (3,3,2,1,1) and Circular (3,3,1,1,1), each out of three.
> 
> - **R1.** Failed rows name each omission once, capitalized. Reversion failed the selection test.
> - **R2.** All 3,716 cells passed in **1,071.23 CPU seconds**. M1/M3/M5/M6 broke 319/2/3,557/1 cells respectively.
> - **R3.** v0.11 checks the whole status. v0.31 requires four cut, five cut, then “Sketch 1: 4 points. Hole 1 drills at each”. Four former false positives reproduced.
> - **R4.** Main’s “Hole copy 5” became “at copy 2, the hole at point 1 of its seed row”. Three regression checks distinguish drill and position. Additional removal was zero.
> - **R5.** “Check the pattern’s spacing” became “move the sketch point onto the part”. Reversion failed its test.
> 
> Engine 442, model 89, app 884 passed. Four app tests ignored. Volumes 39/39, demos 34/34. Earlier v0.30 quit returned 2 after exit. Review N replayed. Independent review and N-109 remain. [Every changed expectation, old and new](/private/tmp/claude-501/s/283008210176/scratchpad/holes6/r/expectation-changes.txt) · [Tolerances](/private/tmp/claude-501/s/283008210176/scratchpad/holes6/r/tolerances.log)

## Every changed expectation, old and new (the engineer's file, scratch folder `holes6/r/expectation-changes.txt`)

> Changes since the reviewed 1307bfba
> 
> v0.11, row_status. The old check matched "Linear Pattern 1:" and any middle text before "3 of 3 holes cut". The full expected status is now "Linear Pattern 1: Hole 1 repeated 2 times. Tick Whole body to copy the part. 3 of 3 holes cut".
> v0.31, creating the Hole. "Created Hole 1: at the 4 points of sketch 1" or "Hole 1: 4 of 4 holes cut" became "Hole 1: 4 of 4 holes cut".
> v0.31, adding a point. "Sketch 1: 5 points. Hole 1 drills at each" or "Hole 1: 5 of 5 holes cut" became "Hole 1: 5 of 5 holes cut".
> v0.31, deleting a point from the earlier feature. "Sketch 1: 4 points. Hole 1 drills at each" or "Hole 1: 4 of 4 holes cut" became "Sketch 1: 4 points. Hole 1 drills at each".
> 
> a_failed_first_row_keeps_the_placed_seed_and_explains_the_mode_switch. The old test looked for "Hole copy 2", "Tick Whole body" and "1 of 3 holes cut". The new status reads "Linear Pattern 1 failed. 1 of 3 holes cut. Copy 2 lands off the part and removes nothing: check the pattern's spacing, count or plane. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane. Tick Whole body to copy the part".
> coincident_circular_feature_copies_explain_why_they_add_no_bores. The old error began "makes nothing: none of the 5 holes at its new positions cuts: the first, Hole copy 2, lands where Hole 1 has already cut, and its drill fits entirely within that cut" and excluded "repeated 5". The new one starts "Circular Pattern 1 failed. 1 of 6 holes cut." It names all five with "The copy turned N° lands where Hole 1 has already cut, and its drill fits entirely within that cut", at 60°, 120°, 180°, 240° and 300°, and ends "Tick Whole body to copy the part".
> 
> Flat-table OffPart cells for a Hole's own sketch points. "check the pattern's spacing, count or plane" became "move the sketch point onto the part".
> n3_long_near_coincident_drills_cut_a_measurable_crescent. For 0.00001, 0.0000011 and 0.000001 mm, 2/2 with two walls and a crescent became 1/2 with the seed wall and the seed volume. At 0.0003 mm both walls and the crescent remain.
> three_overlapping_drills_retain_the_volumes_of_their_exposed_arcs. For those three spacings the linear and circular expectations changed from 3/3 and three disks to 1/3 and one disk. At 2 mm they remain 3/3.
> the_volume_bound_and_measure_include_the_counterbore_and_the_conical_seat. At 0.000001 mm the build failure reporting 1/2 and "less than 0.0005 mm3, by the bound" became a completed 1/2 row naming the distance. At 0.0001 mm, 2/2 became 1/2. At 0.0003 mm both cut.
> overlapping_large_seats_retain_their_own_exposed_material. At 0.000001, 0.00001 and 0.0001 mm, 2/2 and a second exposed seat became 1/2 with the seed volume. At 0.001, 0.1 and 2 mm the two still cut.
> three_large_seats_retain_the_measured_drills became three_large_seats_retain_the_distinguishable_drills. At 0.000001 mm three expected cuts became one exact cut and two named omissions. The replacement checks all 30 combinations. For spacings 0.001, 0.0003, 0.0001, 0.00001 and 0.000001 mm the counts out of three are 3,3,2,1,1 linear and 3,3,1,1,1 circular. The STEP volume is checked against the union of the accepted drills in each cell.
> The close-copy omission reads "is D mm from copy N, closer than two bores can be told apart: it is left out".
> 
> The sole volumes.txt change against main is cover-fresh-hole-timeout.solid, Mirror 3 #15. "none of its 4 copies cuts: the first, Hole copy 5" on main ("none of the 4 holes at its new positions cuts: the first, Hole copy 2" at 1307bfba) became "none of the 4 holes at its new positions cuts: the first, at copy 2, the hole at point 1 of its seed row". The four mirrored drills are in existing openings. Their additional volume is zero. The window now identifies each omitted drill as "the hole at point 1 [2, 3, 4] of its seed row" where it formerly used the same mirrored-copy ancestry four times.
> 
> The rest of the table changes collect the same per-document assertions independently and add coverage. The original 3,639 cells remain. The literal test and demo diff is in expectations.diff. The earlier repair's changes are preserved in the reviewed hand-back and expectations-from-main.diff.
> Mirror slot zero. A retained seed position formerly said "At the mirrored copy", the same as its moved counterpart. In the 7 of 12 case the retained sixth drill says "At the seed position, the hole at point 6 of its seed row (sketch point 2)"; the moved sixth drill says "At the mirrored copy, the hole at point 6 of its seed row (sketch point 2)". The regression failed before the label change and passed after it.

## The tolerances it compares to (the engineer's file, `holes6/r/tolerances.log`)

```
crates/engine/src/hole_copies.rs

plane_tolerance — signed distance from a point to a plane (or along the drill), mm. Its absolute error is bounded here by 128 times f64 epsilon times max(1 mm, sum_i |normal_i| (|a_i| + |b_i|)). Used for coincident planes, axial level and named faces above an entry. A coordinate perpendicular to the normal has zero weight.
on_seed_face, SeatRing::on_plane — unit-normal dot product >= 1 - 1e-12. Dimensionless angular comparison.
begins — skip a crossing if |normal dot axis| < 1e-10. Both vectors are unit length.
triangle_hits — line parallel to triangle if |N dot axis| <= 1e-12 |N|, with N the triangle's unnormalised cross product.
triangle_hits, face_over, entering — signed edge-cross-product projected onto N >= -1e-12 |N|². The area-coordinate error scales with the triangle being tested.
Seat coverage — exact radial squared distances against mouth² and shaft²; a mere tangency leaves the open annulus whole. Facet interior tests use an inclusive zero. Curved-trim fallback in exact/drill.rs bounds radius extrema at 64 epsilon max(1 mm, mouth radius). Complete projected ellipses and projected trim bounding boxes can exclude a crossing before that solve, using the mouth and shaft radii.
additional_volume_bound / parallel_removes_material — cut threshold 0.0005 mm³, absolute. Only a closed bound strictly below the threshold skips measuring. A zero bound proves containment. A positive bound is described as a bound, never as a measured result. The actual cutter's radius, axial depth, relative displacement, tilt and seat geometry set the bound. Stock layers and the exposed cutter sections give the analytic material measure where their supports allow it.
cut_box — expand each Cartesian interval by 8 epsilon max(1 mm, |center_i| + spread_i) to avoid excluding a possible overlap by roundoff.
LEAN_CLEARANCE — 0.001 mm over the uphill lip of a leaning drill, in addition to its slope-dependent extension. through_length extends 1 mm past the farthest stock corner projected onto the axis. These are cutter extensions.
along_window — 0.5 mm intentional entry lift plus the 0.05 mm display chord, solely to recover an original sketch point on curved stock.
wall_around — diagnostic sampling depth max(radius, 0.1 mm), with 16 azimuths. perpendicular chooses a stable basis at |axis_x|=0.9. Neither classifies a physical cut.
Exact equality is used to dispatch to congruent parallel/collinear section integration. Other orientations go to the general measure. off_bounds uses an exact zero for a direction parallel to a slab.

crates/engine/src/bindings.rs, drilling and its inputs

land / HoleRow — the same plane tolerance and volume threshold above. A legacy remembered seed attaches within 2 mm along the axis, or up to 10 mm inside contiguous stock without an intervening exit. Moved entries do not reattach at that distance.
HoleRow::overlap — inclusive AABB intersection (zero extra distance; cut_box has already expanded the intervals), then bound < 0.0005 mm³ or measured removal < 0.0005 mm³. removes_material compares a measured intersection to the same absolute threshold. Its fallback accepts before/after on matching backends if the volume increase is no greater than 0.0005 mm³. A larger increase calls for another measure or an error.
Repeated rectangular grid — reject parallel axis 2 if |unit edge cross second|² <= 1e-16 |second|².
Original pick support — grid_for_name zeroes components below 1e-12 before choosing the top-view axes. outer_rim_centre identifies parallel rim/wall directions by |unit dot| > 1-1e-9, then checks the boundary lies within R + R*1e-8 + 1e-8 mm. replacement_entry and named_face_pick use squared point-to-trim distance <= 1e-10 mm².

Additional comparisons after review R
ROUND_ENTRY_MM = 1e-8 mm for the native crossing’s signed distance from the remembered round entry, and for comparing supporting radii and the position of the support’s axis or centre. Slope and unit normal/axis projections agree within 1e-12. To compare trims, match patches on the same supporting surface, remove shared seams and examine only the forward-facing branch. The solver compares continuous radial extrema with the open annulus at 64 machine epsilons times max(1 mm, mouth radius). At mouth radius 4 mm this is 5.7e-14 mm. A 0.01 mm overhang crosses the interval; both seat cells reject it.
BORE_SEPARATION_MM = 1.5e-4 mm is the current native face resolution (N-109). Separation is the larger centre displacement at the drill’s two ends. The rim displacement, mouth radius times the difference in unit directions, must also fit within the same threshold. Differences up to 64 epsilons times max(1 mm, widest radius + axial reach) are within arithmetic uncertainty; these take the existing closed bound or measurement route. The diagnostic normally prints nine decimal places. For offsets below 1e-9 mm or within 0.5e-9 mm of the limit, it preserves the measured value so a distinct offset does not print as zero or as the limit.
```

## The architect's reading (05:34)

- **R0 is answered as ruled**: a copy's ring is compared with its seed's own supporting
  surface (entry and radius to 1e-8 mm, slope to 1e-12), and the reviewer's three parts
  read 27698.2, 27986.27 and 27861 on the window against 27698.200, 27986.267 and
  27861.359. 32 of 42 cells fail with the plane-only test put back.
- **Close copies as ruled**: one constant, `BORE_SEPARATION_MM` = 1.5e-4, the words name
  the distance and the copy, 30 cells against closed forms and STEP. **To be looked at
  by the reviewer:** the kernel engineer has since measured that `main`'s kernel drops
  or refuses a second bore of radius 5 up to about 5e-4 mm, and further for larger
  radii (the angle d/r), so 1.5e-4 may be too small a figure for a large bore. That is
  the kernel's fault on `main` too and its repair is about to merge (`kernel1`); it
  holds this branch only if the branch is worse than `main` somewhere.
- R1 to R5 each repaired with its test; R2's table now reports every failing cell
  (3,716 cells in 1,071 s of CPU; M1, M3, M5, M6 break 319, 2, 3,557 and 1).
- **Not explained:** "Earlier v0.30 quit returned 2 after exit". The reviewer is asked.
- "Review N replayed" is the engineer's own replay; review N's session does its own
  after reviewer R.
- Tests reported: engine 442, model 89, app 884 passed (4 ignored), 39 of 39 volumes,
  34 of 34 demos.
