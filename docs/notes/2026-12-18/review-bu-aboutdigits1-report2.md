# Review BU, second read of aboutdigits1 stage 2 (round 2, `3c953d5b`): the Codex reviewer's report

Handed back on 2026-12-16 at 21:24; saved here on 2026-12-18 (15:49). The reviewer's last message, kept as it came. Its evidence is in `review-bu-evidence-second/` beside this note where copied, and whole in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/r2/`, which a reboot clears.

---

Not clean — wrong Shell areas, a weld that accepts an over-wide gap, and centre coordinates shown or clipped incorrectly.

Review BU, second read, 16 December 2026. I compared `aboutdigits1` at `3c953d5b` with `ee7e753b` and my private `main` build at `43b8f981`. I found no loss of saved work. The original four small Shells, face area, centres and single-failure bar cases are repaired. The following findings still block a clean review.

## Branch findings

**1. A bad Shell now supplies a wrong area where main left the line blank.** Open `r2/parts/LocalNarrowWall-1-3.solid`. Select Shell 1 on the 20 × 24 × 12 mm Box, open at both Y ends and +X, wall 0.00000006 mm. Both normal and mesh-only builds say “about 20 x 24 x 12 mm, volume unavailable” and **“about 2736 mm2 (approximate)”**. Normal evaluation warns that the wall is outside the verified range. Save and reopen `W-1-3-6.solid`, the same case with the wall stored as 6.000000000000001e−8. `AgainShell.solid` retains the three picks and wall. The wrong line returns.

The U section has area 52t−2t² and perimeter 104−2t. Its surface is 24 times the perimeter plus two ends, or 2496+56t−4t². The answer is **2496.00000336 mm²**. The 0.001 step misses by nearly 240,000 steps. The two end planes contain 239.999979 mm² of triangles where the rims should total 0.00000624. The directional areas balance. A closed result can still contain the wrong material. Withhold the area unless it can be bounded, or refuse the bad result.

These are the seven newly exposed wrong areas in my window sample. In `W-k-3-j`, scale the Box by k and use wall k × j × 10⁻⁸ mm. Both routes agreed. Main built the same bad geometry but showed no area with unavailable volume. The area path dates to stage 2 and the bad skins also pass `ee7e753b`.

| k | j | Hand area mm², rounded to .001 | Head says about mm² |
|---|---|---:|---:|
| 1 | 1.2 | 2496 | 1440 |
| 1 | 3, 6, 12 | 2496 | 2736 |
| 1 | 16 | 2496 | 2784 |
| 2 | 1.2 | 9984 | 5760 |
| 2 | 3 | 9984 | 10944 |

**2. Renumbering an open mesh changes the Shell verdict.** In `r2/probe-body`, use vertices O, Z, X, Y of a tetrahedron with axis intercepts k, then L and R at X = ±0.8r around O, r = 5×10⁻⁹k. Use triangles OXZ, LZY, ZXY, RYX. The two edges to Y start 1.6r apart. At k = 1000 the gap is 0.000008 mm and the reach about 0.000005 mm.

Both `closed` and `check_volume` accept. Swap vertex numbers O and L and remap the indices without moving a triangle. Both refuse. This repeated at k = 0.01, 1, 100, 1000 and 4000. In `shell/closure.rs:102–146`, L and R can each weld to O without being compared to one another. The result should refuse in either order. `ee7e753b` refused both orders from k = 1 up. Main checks signed material only. This is a private mesh counterexample. I did not produce this particular split from a document.

**3. The projected box can authorize a useless centre digit.** In `Oblique.solid` loft identical XY triangles (0,0), (10,0), (0,10) at Z = 0, 10, 20. Chamfer the origin edge by 3 and turn −45° about Z. Both routes and the saved and reopened `Reloaded.solid` say “about 1000 mm2, centre (10, 0, 10) (approximate)”. Main says “about 738.696 mm2, centre (5.04, 0, 10) (approximate)”.

The remaining volume is 910 and centre X is 139√2/39 = 5.040402. The miss is 0.496 step, within ordinary Law D. But X runs only from 3/√2 to 10/√2, width **4.949747 mm**. The reported 10 lies outside the part. The doubt 4.845145 gives step 10. Law D(e) requires “centre (unavailable, 0, 10)”. `app/src/mass_properties.rs:75` projects the local box to 14.142136 mm. The forced-mesh Extrude repeats it. Translation to X = 1000 or −12 gives 1010 or −10. Without rotation the equal spans correctly lose both coordinates.

There is also a boundary case. Cut a centred 10 mm cube with an equal-width, taller, deeper Box shifted +0.001 along X (`Pin.solid`). Both routes write centre X −4.999 as on main. The requested width equals the step and should lose X. The computed widths are 0.0010000000000012221 exact and 0.001000000000000334 mesh. The direct equality test passes but misses this construction.

**4. The visible panel can lose the only surviving coordinate.** At 1320, 760 and 483 points the 40-copy row's JSON reads “about 60000 mm2, centre (1000, unavailable, unavailable) (approximate)”. The panel shows all three entries but clips “(approximate)” in its 42-point slot (`app/src/layout.rs:452`). At 483 the toolbars wrap and almost all canvas width goes to the tree and Properties.

In `ZDigits10000000.solid` make the same row along Z and move it to Z = 10000000. At 483 the visible text stops at “(unavailable, unavailable,”. JSON has 10001000, correct at step 1000 for 10000624. Main fits “centre (0, 0, 10001000) (approximate)”. At Z = 10000 the new 11000 still fits. The note needs room for the complete mixed centre.

## What held

- **Shell replay.** The ×0.01 Box and three-section Loft with 0.001 mm walls and two or three openings all built on both routes at 0.00015264 and 0.00012432 mm³ respectively. Each says “about 0.2 x 0.24 x 0.12 mm, volume unavailable”, with “about 0.307 mm2” or “about 0.25 mm2”. No fallback to solid stock.
- **Face and centres.** Both routes give “Flat face on Chamfer 1, area unavailable” and “Selected: 1 face, area unavailable” for the 140 mm² top of `Face.solid`. `flat-0.05-big`, `round-2-second` and `round-1-filcirc` say “centre unavailable”. `round-1-lin40` keeps X alone. Its true X is 624. The small part moved to X = 1000 still withholds the centre.
- **BQ.** Eight fresh mesh selections all said “Selected Shell 1. Showing Loft 1. The shell walls do not close. Change the thickness or choose another opening.” The panel gives 10906.667 mm³, 10.907 g, 3359.012 mm² and (0, 23.936, 0). At 760 the shorter failure sentence kept the name and dropped Use Pick. At 483 and 1320 the directions also fit the bar. Normal exact evaluation gives 5012.094 mm³. Main's mesh gave 5738.99.
- **Other failures.** Failed 100 mm Chamfer and Fillet selections name Loft 1. A nested single failure says “Properties measures Loft 1”. Hidden selection is refused. A Cut removing everything reports that and shows no measurements. Editing Chamfer to 1, Undo, Redo and Undo restored the 5800 and 5760 readings and the failure name. With two bodies and one failure on each, selecting the failures distinguished their stocks. On main eight of eight fresh failed Chamfer selections omitted the name.
- **Independent matrix.** I reread 326 documents through full `ui json=1`. Of 1807 approximate and 1098 exact prior figures, 1726 and 1097 remain. All retained strings matched and were within one step of the hand figures. Worst misses were 0.633 and 0.500 step. The only removals were 20 X, 32 Y and 29 Z centre entries whose step exhausted the span, and one exact zero mass. No unexplained removal in this matrix. See `r2/delta.tsv`. The additional thin-wall cases above are outside it.
- **Rounding.** 0.0005 survives and the direct side reads 0.001. 0.00049999 is withheld. At steps 1000 and 10, 500 and 5 give 1000 and 10. −5 gives −10 with span 11. Span 10 withholds and 10.00001 keeps the coordinate.

## Shell coverage and cost

The 143 tracked documents gave 139 normal exact successes and four unreadable fixtures. Forced mesh gave five successes, 133 common refusals and the intended BQ refusal. Of 216 generated documents, normal gave 148 exact, 50 approximate and 18 refusals. Forced mesh gave 162 successes and 54 refusals. Only the four small Shells changed versus `ee7e753b`, on both routes. No previously correct closed Shell was lost.

I also tried one to three openings at ×0.01, ×1 and ×100 on a Revolve, Cone, filleted Box and three-copy pattern. Normal built 5, 3, 7 and 9 of nine respectively, mesh 3, 3, 3 and 9. All three revisions agreed. A third curved-side pick cannot supply a flat opening. I corrected my first misplaced picks to use stock-local coordinates before counting these.

Of 240 further thin-wall documents, each route gave 224 builds, five common refusals and 11 refusals of wrong main results. None of those 11 had the hand volume and area. I read 45 suspect cases in both windows and both modes. `r2/walls.tsv` records the comparisons.

Private checks rejected a missing triangle, 1.01-reach slit, four-reach rim, gapped T, fin, duplicate triangle, reversed face and open third skin on two touching posts. They accepted a 0.99-reach slit, complete T, short split, short paired edge beside a seam and two closed posts. A shallow triangular hole 0.9 reach deep passed as a T. An extra reversed disconnected shell or coincident opposite faces can still pass with positive total material on both revisions.

On the largest corpus Shell, `shelled-fillet.solid` row 3, I reconstructed 231864 evaluation-precision triangles. Median process CPU ticks over five checks, old → head, were 49166 → 35730 paired and 37436 → 43484 after removing one triangle to force welding. This measures the checks on triangle soup, not total build time.

## Shared with main 43b8f981

- **Multiple failures in one part.** In `Between.solid` or `TwoBetween.solid` fail Chamfer 100, build a through Hole Ø4, then fail Fillet 90. Select Chamfer. At 483 and 1320 both builds say “Chamfer 1 and Fillet 1 failed. Showing Hole 1” while Properties reads the Loft's 5760. Hole 1 is 5760−96π = 5458.407, shown as 5458 on selecting Fillet. Law H(c) still needs “Properties measures Loft 1”. `health.rs:177–186` explicitly skips multiple failures. Selecting the separate Other block by tree or canvas also leaves “Showing Loft 1” in the failure summary beside the other block's 2400. That summary describes the failed part, not the panel.
- **Thin walls.** Another 31 of the 45 had an out-of-step figure also printed on main. For example `W-5-2-9` opens ±Y on 100 × 120 × 60 with wall 0.00000045. Both say 0.019 mm³, 82800 mm², centre (−1, 56, 1). Hand values are 0.01728, 76799.999856 and (0, 60, 0).
- **Other writers.** Front, Fit and centre click on the 0.0004 mm cube `LittleOrigin.solid` gives “Edge of Box 1, about 0 mm” and “Selected: 1 edge, about 0 mm in all” on both builds. `parts.rs` formats lengths directly. On `Face.solid` Measure says “about 7.071 mm” and “about 5 mm” to each plane. These are local picks. I found no second whole-body writer in the tree, receipts, tooltips, Section, export or save code. `dimensions/display.rs:218` reads sketch fill. Saved documents retain geometry and picks, not these readouts.

## Exact readings and tables

Thirteen ordinary exact samples matched main in all 117 fields. The fourteenth, `twinR-0.05-big`, drops “Mass 0 g” for 0.000482 g. `samples/plate.solid` matches at “100 x 23 x 50 mm, volume 39001.15 mm3”, “Mass 39.001 g”, “area 13698.761 mm2, centre (10.883, 4.507, -0.128)”.

These were all literal exact unavailabilities I observed.

| Part | Head | Main |
|---|---|---|
| TinyV, also at origin | “0.05 x 0.05 x 0.1 mm, volume unavailable” | Same. Both omit the note and mass at 0.00025 mm³ |
| Slit | “unavailable x 10 x 10 mm, volume 0.04 mm3”, “area 200.016 mm2, centre (unavailable, 12, 0)” | “0 x 10 x 10 mm, volume 0.04 mm3”, “area 200.016 mm2, centre (-5, 12, 0)” |
| Slice4 | “unavailable x 100 x 100 mm, volume 5 mm3”, “area 20000.2 mm2, centre (unavailable, 12, 0)” | “0 x 100 x 100 mm, volume 5 mm3”, “area 20000.2 mm2, centre (-5, 12, 0)” |

Slice4 asks for 0.0005 but the Cut returns 0.0004999999999997229. Slit, Pin, Pin2, Just and SmallMass omit main's “Mass 0 g”. The 10⁻⁷ mm side probes were approximate or refused. `Sliver` says “about 1000 x unavailable x 10 mm, about 0.001 mm3” and “centre (500, unavailable, unavailable)”.

The digit table uses hand bevel subtraction, moments, fixed strings and picked areas 140, 220 and 240. It checks a two-face total before rounding, a quarter turn and equality. It cannot catch oblique projection, floating cuts at a threshold or clipped text. The 72 opening cells compare engine volume with outer minus inner prism to 10⁻¹⁰ relative and check sub-resolution volume wording. They do not require exact arrival, inspect topology or test the area of the thin rims above. Older interacting cases use engine twins. The source guard counts known spellings in production lines. It misses raw length variables and could miss aliases. The bar table uses installed history, one failure and repeated selection.

The changelog accurately warns about the whole-change allowance, coarse 6996.076 → 10000 and 5750 → 5800 examples, different Chamfer rules, short ends and Shell lip. Its positive-measurement and stock-name claims are too broad for edges and multiple failures. It does not describe the wrong areas or clipped centre.

## Runs and take-outs

`T` means `cargo test --release --offline`. Times are seconds from `date`. All cargo and gate runs used both four-thread limits.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| cargo build --release --offline -p solid -p solid-remote-client | 0 | — | — | — | 4 |
| T -p solid-model --no-fail-fast | 0 | 914 | 0 | 4 | 6894 |
| T -p solid-engine --no-fail-fast | 0 | 471 | 0 | 0 | 340 |
| T -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection:: | 0 | 539 | 0 | 1 | 8137 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 49 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 110 |
| tools/gate/demos.sh, first-read list | 0 | 22 | 0 | 0 | 618 |
| T, positive check removed | 101 | 0 | 1 | 0 | 202 |
| T, centre check removed | 101 | 0 | 1 | 0 | 7 |
| T, exact pairing removed | 101 | 0 | 1 | 0 | 16 |
| T, fixed weld reach | 101 | 0 | 1 | 0 | 3 |
| T, selected stock omitted | 101 | 0 | 1 | 0 | 8 |

Demos were v0.4, 6–11, 14, 16–21, 23, 26–28, 30–31 and 33–34. I restored each private take-out before the next. All failed on content.

- `picked_face_and_selection_total`, about.rs:331, three bad cells including “Selected: 1 face, about 0 mm2 in all vs area unavailable”.
- `centre_uses_the_written_step_on_each_world_axis`, about.rs:331, six bad cells including “centre (1000, 0, 0)” versus “centre (1000, unavailable, unavailable)”.
- `short_paired_edges_are_preserved_even_with_an_unmatched_seam`, seams.rs:55, “paired edge on neighbouring skins at 0.01”.
- `seams_have_the_same_reach_at_every_scale`, seams.rs:30, “[(0.01, 6e-9, false), (100.0, 4e-9, true)]”.
- `refused_shell_names_the_body_in_properties_on_every_selection`, bar_answers.rs:297, selections 1–8 began “Selected Shell 1. The shell walls do not close” without the name.

Two private drivers exited 1 after 907 and 904 seconds waiting for “Shell 1” after its failed suffix appeared and for Properties on an unselectable hidden row. Corrected replays exited 0 in 17 and 23 seconds. I corrected a private library path, local pick coordinates and a comparison script syntax error. No timeout counted as a take-out.

## Limits and end state

I did not run the whole app crate or whole demo gate, independently remeasure every demo output or tracked Shell, read every thin-wall cell in a window, reproduce the three-way slit in a document, prove general skin validity, or exercise system file panels. The failed Cut left nothing to pick on the canvas. I checked saved-file content on the reproductions described above, not every variant. The demo gate managed its own windows.

All 756 direct windows (579 head, 177 main) acknowledged remote `quit`, exited 0 and were individually absent from `pgrep`. No review process remains. Private app and engine sources match the worktree. `git diff --check ee7e753b HEAD` and `git status --short` were empty. No worktree edits or commits. Evidence is beside this report under `r2/`.