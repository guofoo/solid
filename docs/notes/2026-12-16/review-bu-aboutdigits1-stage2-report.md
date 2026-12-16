# Review BU of `aboutdigits1` stage 2 (`ee7e753b`): the fresh Codex reviewer's report, 2026-12-16, 10:05 to 12:04

The reviewer's last message, kept as it came (a Codex session of its own that wrote none of the code). Its tables, scripts, run outputs and the parts it made (as `.solid.unchecked`) are in
`review-bu-evidence/`; its two private builds and the 579 windows' readings stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/`, which a reboot clears.

---

Not clean — valid Shells refused and positive measurements displayed as zero

Review BU, 16 December 2026. I compared `aboutdigits1` at `ee7e753b` with a private archive of `main` at `43b8f981`. Its product sources matched `217cb0f3`. I found no lost document edits. I would hold the merge.

## Branch findings

**1. Four closed Shells now fail on open.** Open `parts/{box,flat}-0.01-shell-{2,3}-0.1.solid` and select Shell 1. The inputs are a Box and a constant three-section Loft, each 0.20 × 0.24 × 0.12 mm, wall 0.001 mm. Open both Y ends, then try both ends and +X.

| Openings | Hand volume in mm³ | Main Box | Main Loft |
|---|---:|---:|---:|
| Two | 0.00015264 | 0.000152640000000045 | 0.000152640000000077 |
| Three | 0.00012432 | 0.000124320000000043 | 0.000124320000000044 |

Subtract the cavity cross-section, 0.198 × 0.118 or 0.199 × 0.118, from 0.20 × 0.12 and multiply by 0.24. Main builds the shells and says “volume unavailable” because they fall below display resolution. Head says “The shell walls do not close. Change the thickness or choose another opening.” It shows the solid Box or Loft at 0.006 mm³. Both normal and mesh-only evaluation regress.

In all four main meshes, each directed edge has one reverse and no duplicate at 10⁻¹² and 10⁻¹⁰ mm. In `crates/engine/src/shell.rs:380–390` the 10⁻⁸ mm grid merges distinct vertices. The two-opening Box has an edge only 1.964 × 10⁻⁹ mm long. The four meshes have 2, 2, 8 and 4 collapsed directed uses respectively in Box 2, Box 3, Loft 2, Loft 3 order. Check already paired edges before welding unmatched seams. Keep these four acceptance cases alongside the open-shell refusal.

**2. A 140 mm² face reads zero.** Open `parts/Face.solid`, select Chamfer 1, Top, Fit, then click the viewport centre at (710, 565) in the 1440 × 1050 window. The 5 mm bevel leaves 20 × (12 − 5) = 140 mm². Main gives 140 in both places. Head says “Flat face on Chamfer 1, about 0 mm2” and “Selected: 1 face, about 0 mm2 in all”. The body allowance of 225 mm² gives a 1000 mm² step. `app/src/parts.rs:121–124,194–219` formats the face and total without checking for a meaningful digit. Withhold both zero results.

**3. Two new false-zero centres.** Open each file and select its last finish.

- `flat-0.05-big.solid` is a 1 × 1.2 × 0.6 Loft with a 0.575 Chamfer. Subtracting the triangular prism gives 0.5546875 mm³ and centre (0, 0.478305, −0.032286). Main gives 0.555 and (0, 0.478, −0.032). Head gives “about 1 mm3” and “area unavailable, centre (0, 0, 0)”. The centre allowance is 0.99739 mm.
- `round-2-second.solid` is a Ø32 × 48 Loft with matching radius 3 Fillets at opposite rims. Symmetry gives (0, 24, 0). Main gives (0, 20, 0), head (0, 0, 0). The allowance is 5.216 mm, below even the smallest half-width of 16 mm, but twice that allowance takes the step to 100 mm. **The half-width rule alone misses this case.** Check the final step too in `app/src/mass_properties.rs:75–80`.

## Shell coverage and the original failure

I found 143 tracked Shell documents. Four damaged Rface/Rplane fixtures failed to load on both versions. All 139 readable documents built exact Shell rows on both normal evaluations. Forced mesh gave 133 common refusals, five common successes and only the intended BQ refusal. Of 216 generated Shell cases, normal evaluation kept 149 exact and 45 approximate successes and 18 common refusals, with the four regressions above. The set included boxes, cylinders, Lofts, straight Sweeps, Revolves, drilled and cut stock, one to three planar openings, walls 0.1, 1 and 5.8 scaled with the part, and selected ×0.01 and ×100 controls.

For `m-rect-top-shell.solid.unchecked`, force mesh and select Shell 1. Main gives 5738.99 instead of 5012.094692 mm³. Head refuses with the sentence above and shows Loft 1’s 10906.667, 10.907 g, 3359.012 mm² and (0, 23.936, 0). Only one of eight identical selections said “Showing Loft 1”. Seven gave Use Pick directions without naming the measured stock. The refusal was consistent, the bar was not.

The extracted `closed()` rejected a spatially sealed T-junction at ×0.01, ×1 and ×100. It never splits the long edge. Two and three sheets touching on a line passed. A doubled tetrahedron failed. Opposite coincident triangles and a reversed tetrahedron pass incidence alone. The signed material check rejects either alone, but checks the total only. The weld uses rounded cells. A 0.4 × 10⁻⁸ mm seam displacement passed at ×1 and failed at ×100. A real edge that small collapsed at ×1 and survived at ×100.

## Measurements and tests

I read full `ui json=1` trees. `compared.tsv` records displayed values, hand values, misses, steps and allowances. In the independent matrix, 1,807 approximate and 1,098 exact figures were within one writer step. The zero findings above concern whether a figure should appear at all. I also checked visible digits separately in `window-misses.tsv`. Trimmed zeros make the step ambiguous, particularly for zero itself.

The matrix used flat and round stock at two scales, small parts, 30° and 150° extruded wedges, Fillet, Chamfer, Shell, Hole, Cut, both patterns, Mirror and Union. It included a finished tool cutting a box, a finished Loft united with a box, a finish on a copy, nested patterns, a second Fillet and Fillet–Hole–Pattern. A 9.5 Chamfer on a 10 × 10 right triangle extruded 20 removes 90.25% of the stock. Head withheld volume at both scales. A 37° turned bevel at 10 m repeated three times gave 350 × 24 × 70 against 348.900 × 24 × 71.133.

Creation Undo/Redo, editing Size from 1 to 0.02 and back, suppression, rollback, save/reopen, 3 to 40 copies and both Mirror modes held. Two exact arrivals cleared “about”, including 5800 → 5750 mm³. Measure kept 7.071 mm between picks and 5 mm to each plane on both builds. These are local distances. I found no second whole-body writer in receipts, captions, Section or export. `dimensions/display.rs:218` reads sketch fill. Face selection is the separate failure above.

The stage 1 inventory resolves to **49** cases, all covered. Four stocks plus nine operations on each of F1, F2, R1 and R2, three extra F1 Chamfers and six B evaluations give 49. The printed report omits four stocks. `about.rs` uses hand volumes for most single operations and round combinations, engine twins for interacting flat cuts and carried cases, and twin bounds, area and centre generally. The flat wall sweep integrates all nine by hand. Twins assert `m.exact` in the same run without reading the twin window. Tests parse three formatter strings, taking steps from engine errors. The sweep pins acceptance only at wall index 20 per scale. The other 58 rows can turn into matching refusals.

No existing numerical tolerance changed. Only four shaft expectations changed, Open, TypedNear, UndoBack and Redo. Integrating the two Ø5 bores gives 28279.781528 mm³. The old 28300 missed by 20.218, the new 28000 by 279.782, within 1000.

## Changed sizes and precision

| Parts | True mm | Old → new | Absolute miss before → after |
|---|---:|---|---|
| 3 arc7, X and Y | 17.647059 | 17.647 → 17.6 | .000059 → .047059 |
| 8 handles, X | 50.132624 | 50.133 → 50.1 | .000376 → .032624 |
| Same 8, Y | 64.469506 | 64.47 → 64.5 | .000494 → .030494 |
| Ball bore Y | 22.627417 | 22.618 → 22.6 | .009417 → .027417 |
| Torus slice Z | 18 | 17.956 → 18 | .044 → 0 |
| Channel Z | 263.95 | 263.947 → 263.9 | .003 → .05 |
| Arc union X | 40 | 39.991 → 40 | .009 → 0 |

Thirteen of fifteen moved farther away. All stayed within a step. `sizes-check.tsv` identifies every path. The ten largest step increases among changed numeric area and volume readings that main got right follow. Ties are by case name. The unrounded estimates missed by less than 10⁻⁸ in every row.

| Case | Places lost | Main → head | Truth | Display miss | Allowance |
|---|---:|---|---:|---:|---:|
| flat-2-big area | 7 | 6996.076 → 10000 | 6996.076 | 3003.924 | 2369 |
| sweep-2-ch area | 6 | 8013.137 → 8000 | 8013.137 | 13.137 | 164 |
| flat-2-chlin area | 6 | 24039.411 → 24000 | 24039.411 | 39.411 | 492 |
| flat-2-ch area | 6 | 8013.137 → 8000 | 8013.137 | 13.137 | 164 |
| flat-1-chlin area | 6 | 6009.853 → 6000 | 6009.853 | 9.853 | 123 |
| box-2-ch area | 6 | 8013.137 → 8000 | 8013.137 | 13.137 | 164 |
| W30-2-angle area | 6 | 22266.782 → 22000 | 22266.782 | 266.782 | 98 |
| sweep-1-ch volume | 5 | 5750 → 5800 | 5750 | 50 | 10 |
| sweep-1-ch area | 5 | 2003.284 → 2000 | 2003.284 | 3.284 | 41 |
| flat-1-chlin volume | 5 | 17250 → 17300 | 17250 | 50 | 30 |

## Shared with main

- The exact double-size Shell gives 40096.7561378112 mm³ with an allowance of 1.3441 × 10⁻⁹. Integrating outer minus inward-offset quadratic cross-sections gives 40096.757533628. Both windows give 40096.756, **1.534 last digits low**. No kernel change.
- `flat-1000-by-1.1e-7-extruded.solid` shows 1000 × 0 × 10 on both. The positive width survives the check before formatting to zero. Head correctly drops main’s “Mass about 0 g”.
- Both show (0, 0, 0) instead of (32, 11.944, 0) on `round-1-filcirc` and (1000, 0, 0) instead of (624, 11.944, 0) on `round-1-lin40`. The dual Chamfer rules, short finishes and thick round lip remain separate.

## Runs

B means `cargo build --release --offline -p solid -p solid-remote-client`. T means `cargo test --release --offline`. All used both four-thread limits. Times are whole seconds from `date`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| B head / main | 0 / 0 | — | — | — | 2 / 257 |
| T -p solid-model --no-fail-fast | 0 | 914 | 0 | 4 | 7100 |
| T -p solid-engine --no-fail-fast | 0 | 467 | 0 | 0 | 347 |
| T -p solid --bin solid -- mass_properties:: | 0 | 26 | 0 | 0 | 129 |
| T -p solid -- measurement:: finish:: features:: patterns:: refresh::tests::approx1:: | 0 | 280 | 0 | 0 | 625 |
| T -p solid -- source guards | 0 | 38 | 0 | 0 | 63 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 154 |
| tools/gate/demos.sh head / main | 0 / 0 | 22 / 10 | 0 | 0 | 795 / 453 |
| Shell and part scans main / head | 0 / 0 | — | — | — | 130 / 128 |

Guards used `tests::{seam,clocks,temp_places,sources,new_features,window,demo_lines}::` as separate filters. Head demos were v0.4, 6–11, 14, 16–21, 23, 26–28, 30–31, 33–34. Main ran 4, 6, 9, 14, 16, 21, 23, 26–28. All passed the unmodified gate.

I ran the take-outs in a private head archive with its own target and restored each source before the next run. The first six used T with `-p solid --bin solid -- --exact mass_properties::about::<test> --nocapture`. BQ means `review_bq_saved_files`, carry means `carried_by_each_operation`, size means `interpolated_lofts_and_exact_twins`. Box used T with `-p solid-engine --test facet_table -- --nocapture`.

| Removed and test | Failure on content | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|---:|
| Volume, BQ | BFillet V 10895.49 vs 10895.39629957801 step 0.01 | 101 | 0 | 1 | 0 | 414 |
| Area, BQ | BFillet A 3349 vs 3346.518633627282 step 1 | 101 | 0 | 1 | 0 | 11 |
| Size, size | R2Stock X 59.98 vs 60 step 0.001 | 101 | 0 | 1 | 0 | 48 |
| Repeat, carry | 11.246562506568276 < 33.6965022835393 | 101 | 0 | 1 | 0 | 24 |
| Mirror, carry | 11.241763905863541 < 22.46433485569287 | 101 | 0 | 1 | 0 | 22 |
| Closure, BQ | BShell accepted open result, 5738.99 vs 5012.0946917035 | 101 | 0 | 1 | 0 | 13 |
| Parallel-box exception, box | One edge filleted 2 at ×1 written to 100 where it bears 0.0396 | 101 | 1 | 1 | 0 | 140 |

Only the solid-body facet test failed on that last removal. The hollow test passed.

## Limits and end state

I did not run a spline Revolve because sketch segments support lines and arcs. I used a revolved rectangle. I did not assign straight-wedge truth to unequal-aspect perimeter-matched Lofts, test three curved openings, independently integrate every tracked Shell, prove general intersection safety, open file panels, run the full app crate, all demos or kernel tests. Two initial reads caught “building” and were repeated to completion. Initial probe compilation errors were corrected before use.

Evidence and this report are in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/`. All 579 direct hidden launches received remote quit, exited zero and were confirmed gone with pgrep. The gates managed their own windows. No job remains. The restored private engine sources match head. `git diff --check 217cb0f3 HEAD` passed and `git status --short` was empty. No commit or shared-checkout change.