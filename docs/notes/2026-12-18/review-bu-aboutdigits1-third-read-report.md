# Review BU of aboutdigits1, third read (`12d24a41`): the Codex reviewer's report

Handed back on 2026-12-18 at 23:01; saved here at 23:01. The reviewer's report, kept as it came.

---

Not clean — wrong Shell sizes, in-range Shells with wrong material or measurements, and a failed selection that can name the wrong stock.

Review BU, third read, 18 December 2026. I reviewed `aboutdigits1` at `12d24a41` against `3c953d5b` and my `main` build at `43b8f981`. **I found no loss of saved work.** The original seven wrong areas and 31 shared thin-wall failures are now refused. The new range does not ensure a correct Shell. I found an entire solid Box where the document asks for three open faces.

Documents below are in `r3/parts/` beside `report3.md`. The window records and captures are in `r3/ui/`. The prefixes `h` and `b` mean head and main, `a` and `m` ordinary and mesh-only evaluation.

## Findings on the branch

**1. Law D. Three Shells show side lengths that main got right.** This is an extreme-scale regression. Open `box_2K5000000T0.057.solid` and select Shell 1. The Box is 100000000 × 120000000 × 60000000 mm, wall 0.057 mm, both Y ends open. The outside dimensions must remain unchanged. Both routes report **“about 99999999.886 x 120000000.114 x 59999999.886 mm”**. Each side misses by 114 steps of 0.001 mm. Main writes the requested three sizes. The saved copy `Savedbox_2K5000000T0.057.solid` retains the feature and repeats the error.

With +X also open, `box_3K5000000T0.057.solid` gets Y and Z wrong by the same amounts. At 0.05 mm, `box_3K5000000T0.05.solid` gives Z = 59999999.95, 50 steps low. Main writes 60000000. Head warns that a dimension is outside the exact size range. It still claims those digits for the approximate result. `Mesh::shown_size` gives these axes zero error. The bad material is shared with main. The new precision exposes a wrong size. At 1320 points on the first part, the visible measure ends after the sides and the mass line stops at “Mass about”. JSON contains the full numbers.

**2. Law H(c). Selecting before the failure arrives still leaves the wrong name.** Open `Between.solid` on the ordinary route. Click Chamfer 1 while it still has its plain label. Wait for both failed labels, the final 100 mm Chamfer failure, 5760 in Properties and the end of the exact check. Do not reselect. The bar remains **“Selected Chamfer 1. Chamfer 1 and Fillet 1 failed. Showing Hole 1”**. Properties shows the Loft's 20 × 24 × 12 = 5760 mm³. Hole 1 has a Ø4 through hole and is 5760−96π = 5458.407 mm³.

This held in 12/12 settled replays across `Between` and `TwoBetween` at 483, 760 and 1320 points. Click Fillet 1, see 5458, then Chamfer 1 again. All 12 now say “Properties measures Loft 1”. The initial mesh-only selections in my replay already had the name. Main had the missing-name fault in round 2. This is the remaining path through the promised repair.

`selection.rs:210–212` records the failed selection only if the failure is already known. `health.rs:178` requires that recorded failure. Recomputing the sentence after history arrives does not supply the missing ID. The new test starts with installed history. Compare `r3/ui/h_a_Between@483final1/panel.png` and `again.png`, and `r3/settle.out`.

## In-range failures shared with main

**3. Law H(d) admits a Shell with no cavity.** Open `flat_3K4000T0.49.solid`. Loft three equal 80000 × 48000 mm rectangles at Y = 0, 48000 and 96000. Open ±Y and +X, wall 0.49. Select Shell 1. Head and main, both routes, say **“about 368640000000000 mm3”**, “Mass about 368640000 kg”, area 32256000000 mm² and centre (0, 48000, 0). The only approximation reason on the ordinary route is that an exact Loft needs two sections. There is no Shell failure. Save and reopen `BigReload.solid` and the result repeats.

For width W, height H, depth D and wall t, the U section is S = WD−(W−t)(D−2t). Volume is HS and area is 2S+H(4W+2D−2t). Here the answers are **9784273900.8 mm³ and 39936109759.0396 mm²**. All 90 display triangles lie on the six outer planes. There are no inner walls. The engine's raw volume is 368639999999999.94 against stock 368640000000000. The strict less-than test in `shell.rs::check_volume` accepts a rounding difference as evidence of a cavity. Wall 0.51 also fails. These stock dimensions are each below 100000 mm.

**4. Law D fails at much smaller sizes too.** Use the same three-section Loft and select Shell 1. Two openings mean ±Y. Three add +X. For two openings the section is WD−(W−2t)(D−2t). Both routes and main reproduced the following readings.

| Document | Hand figure | Window | Miss |
|---|---:|---:|---:|
| `flat_2K47T0.05`, 940 × 1128 × 564 | 169639.92 mm³ | 169640.1 | 1.8 steps |
| `flat_2K75T0.05`, 1500 × 1800 × 900 | 431982 mm³ | 431982.5 | 5 steps |
| `flat_3K72T0.15`, 1440 × 1728 × 864 | 970367.04 mm³ | 970367.9 | 8.6 steps |
| `flat_3K37T0.5`, 740 × 888 × 444 | 3418059 mm² | 3516006.3 | 9794730 steps |
| `flat_3K37T0.51`, same stock | 870879.1824 mm³ | 870879.2 | 1.76 steps |
| Same | 3418079.6796 mm² | 3516014.58 | 9793490.04 steps |

At 0.5 the open +X plane should carry only two strips totalling 888 mm². Its triangles total 98835.299949 mm². The surface pairs up. The extra area survives reopening `FlatReload.solid`. At 0.51 the volume and area both fail. “About” and the calculated allowance do not cover these discrepancies. I would check the cavity and openings independently before trusting their figures. Another wall threshold alone would miss the distinction.

The extended scans found out-of-step volume, area or centre in 10 of 1098 additional Loft and Cut documents, 13 of 264 scale probes and 147 of 1000 very large near-reach probes. These are document counts from engine readings, not 170 independently viewed windows. I replayed the first two sets of suspect documents on head and main. See `ordinary-run.tsv`, `stretch-run.tsv`, `long-run.tsv`, `morefaults-checks.tsv` and `faults-checks.tsv`.

## Refusals and closure

**A fourth refusal does displace a right ordinary build.** It is on the safe side. `flat_3K500100T0.05.solid` is the three-opening Loft above at 10002000 × 12002400 × 6001200 mm, wall 0.05. Hand volume is 15606240563988 mm³ and area 624249626360279.99 mm². Main gives about 15600000000000 and 624200000000000, both within their 10¹¹ step. Both head routes fail with “The shell walls do not close. Change the thickness or choose another opening.” They show Loft 1. The saved feature survives.

The raw mesh has 292 triangles. At `shell/closure.rs:28` the first collapsed triangle has indices [105, 82, 65] mapping to [65, 82, 65]. The display path discards two collapsed triangles. Main's remaining 290 pass head's closure check with zero unmatched edges. Independent plane sums agree with the intended walls and rims. See `diagnose.out`, `reject` and `four.out`. Three more huge cases had main figures within step but failed the sheet-contact check. I could not certify those skins as right.

The engineer's three refusals held. The 20 × 24 × 12 Box, ±Y open, wall 5, should give 5280 mm³ and 2552 mm². Ordinary builds do. Both forced builds refuse for lack of a cavity. The 10-to-6 radius Cone, height 24, top open, wall 0.06, should give 91.703955 mm³, 3059.093661 mm² and Y = 8.771684 from subtracting the inward-offset frustum. Main gives 98.302342, 3277.694345 and about 9.803. Head refuses both routes. None of these three lost a right build.

The private 1.6-reach split and its renumbering now both fail `closed` and `check_volume` at ×0.01, 1, 100, 1000 and 4000. A complete T and paired short edge survive. A missing triangle, gapped T, reversed face, fin and open third sheet fail. A notch 0.9 reach deep, opposite coincident faces and an extra reversed shell in positive material still pass. I did not establish any of those three specific mechanisms on a real document. The wrong real Shells above were marked approximate, with no warning that the measured result itself was wrong.

## What held

- All 45 prior suspect wall documents failed with the range sentence on both routes. `LocalNarrowWall-1-3` now says “A Shell wall must be 0.05 to 100000 mm. This wall is 0.00000006 mm.” It shows Box 1 at 5760 mm³. The formerly right 0.001 mm walls also fail as N-443 requires.
- I checked unchanged bytes on 150 replay copies and 96 boundary copies before Save. Four explicit saves retained the Shell data and reopened, including a 0.049999999 mm Cut-stock Shell and the former small Box. No lost edits or replaced feature.
- I read all 376 evaluations of the engineer's 188 documents through full window JSON. All 3163 surviving sides, volumes, masses, areas and coordinates were within one step of independent section and moment calculations. The largest miss was 0.704 step. The two 0.05 Cone scales on both routes keep sizes only, say “volume unavailable” and give no mass, area or centre. Those four prove no accuracy for the withheld quantities.
- My 48 boundary and control documents gave 53 builds and 43 refusals over both routes. All 453 retained figures on successes passed. I used rectangular and circular Sweeps, drilled and square-cut stock, and enlarged stock with room for 100000 mm. I checked 0.049999999, 0.05, 0.050000001, 99999.99999, 100000 and 100000.00001. The endpoints entered geometry evaluation. The two outside values failed the range check. A 100000 mm wall on the enlarged rectangular Sweep built at 115840000000000000 mm³.
- `Oblique` now reads “centre (—, 0, 10)”. The 40-copy X and distant Z patterns read “(1000, —, —)” and “(—, —, 10001000)”. The second Fillet says “centre unavailable”. I checked one, two and three missing coordinates at 483, 760 and 1320 points. The distant coordinate and suffix fit. Ninety additional coordinate checks passed, including turns −17°, −34°, −61°, 113°, 158° and 237° and translated thin Cuts. Exact Slit and Slice4 keep (−5, 12, 0). Forced Slice4 loses X. Pin keeps X under N-440.
- On `LittleOrigin` the edge caption, total and first Measure prompt all say “length unavailable”. On `Both` selecting Other block gives its 2400 while the failure summary still names Loft 1, as disclosed.

## Changed expectations and changelog

I found no loosened numeric tolerance. N-443 accounts for the 24 small opening refusals, the 0.01 rounded extrusion refusal and six 0.03 facet refusals on both routes. The other 48 opening cells retain their volume checks. At 0.05 the unit ball gives 4π(1−0.95³)/3 = 0.597426 → 0.6. The radius-1, height-2 closed cylinder gives π(2−1.9×0.95²) = 0.896139 → 0.9. Opening its top gives 0.754375 → 0.75. The cone's unavailable comparison moved with the wall. N-440 accounts for the dash substitutions, parser slots, exact centres and replacing equality with 9.9 and 10.1 on either side. The tests miss selection before failure and the additional Shell geometries above.

The changelog clearly gives up formerly correct thin walls, keeps saved features, states the inclusive range and describes platform, weld, Chamfer and finish limits. Its claim that the bar names the measured body even with several failures needs qualification. The in-range risk includes silently retaining the entire stock.

## Runs and take-outs

Times are seconds from `date`. Both four-thread limits were exported. `T` means `cargo test --release --offline`. The take-outs used my private head archive and its own target. Each was restored before the next. Each failed on content.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| cargo build --release --offline -p solid -p solid-remote-client | 0 | — | — | — | 2 |
| T -p solid-engine --no-fail-fast | 0 | 474 | 0 | 0 | 386 |
| T -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection:: | 0 | 548 | 0 | 1 | 8852 |
| T -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 41 |
| T -p solid-model --test reviewer, private raw-mesh probe | 0 | 1 | 0 | 0 | 7 |
| Private range scanner / window replay | 0 / 0 | 376 / 376 evaluations | 0 driver failures | — | 833 / 1227 |
| Private boundary scanner / window replay | 0 / 0 | 96 / 96 evaluations | 0 driver failures | — | 74 / 151 |

Each following row is one filtered release test with exit 101, 0 passed, 1 failed and 0 ignored.

| Removed | Test and panic line | Content | Seconds |
|---|---|---|---:|
| Weld grouping | closure_belongs_to_the_triangles, seams.rs:156 | 1920 wrong orders per scale at 1.6 reaches | 152 |
| Range | outside_the_shell_range, walls.rs:139 | Block 1 scale 0.01 built wall 0.049 | 111 |
| Doubt step | slit_centres_and_doubt_below_display_precision, about.rs:331 | 2 bad, 0.0004 gave (—, 12, 0) | 9 |
| Projected extent | oblique_support_planes, about.rs:331 | 18 bad, Z 30° gave (0, 0, 10) instead of (0, —, 10) | 9 |
| Exact exemption | slit_centres_and_doubt_below_display_precision, digits.rs:462 | area 20000.2 mm2, centre (—, 12, 0) | 7 |
| Size dash | each_side_keeps_only_positive_digits, about.rs:331 | 4 bad, unavailable x 10 x 10 | 7 |
| Centre dash | mixed_centre_fits_slot, about.rs:331 | 6 bad, (1000, unavailable, unavailable) overflowed | 6 |
| Inset | mixed_centre_fits_slot, about.rs:331 | 3 bad, x=246 width 220 in slot starting at 243 | 5 |
| Edge caption | tiny_edge_and_total, digits.rs:344 | Edge of Box 1, about 0 mm | 7 |
| Edge total | tiny_edge_and_total, digits.rs:344 | Selected: 1 edge, about 0 mm in all | 7 |
| Measure prompt | first_measure_pick_does_not_report_zero_length, measurement/tests.rs:771 | Edge of Box 1, about 0 mm | 8 |
| Stock name | several_failed_rows_name_the_measured_stock, bar_answers.rs:380 | 5760 with Showing Hole 1 alone | 8 |

## Limits and end state

I did not run the merged whole app, whole model crate, demos, volumes gate or ignored timing test this round. I did not open every extended scan cell, independently prove every accepted skin, reproduce the three artificial mesh limits in a saved part, or test system file panels. I used full JSON for numeric comparisons and sampled remote captures for layout. I corrected a private library path and a decimal-type error in my comparison script. All private timings and raw outputs are in `r3/times` and the adjacent files.

All 802 private windows, 744 head and 58 main, acknowledged remote `quit`, exited 0 and were checked absent by PID with `pgrep`. No review process remains. The private source copies match the worktree again. `git diff --check 3c953d5b HEAD` and `git status --short` were empty. No branch edits or commits.
