# shellmesh1 stage 1 (the cause of the wrong triangle Shells, a measurement): the Codex engineer's report

Handed back on 2026-12-18 at 23:38 (the run: 23:21 to 23:38); saved here at once. Kept as it came.

---

# Shell triangle measurement, stage 1

**The first wrong geometry was the inner tool in 156 of 170 failures and the last subtraction in 14.** All 170 reproduced on the triangle route at `59d87aa7`. The platform returned the wrong triangles. Our `check_volume` let them through. At K4000 T0.49 it compared 368639999999999.94 with 368640000000000 and accepted the unchanged stock.

[Evidence folder](/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellmesh1/) · [Five boundaries](./where.tsv) · [All 170](./how_often.tsv) · [Public reproductions](./ours_or_theirs.tsv)

## First wrong boundary

C means the evaluated cavity, D the final difference. Numbers refer to the mechanisms below. Each name in a grouped row has the same finding. The ten additions sample smaller failures, matched walls, both stocks and both opening counts across all three scans. Four further rows in the data cover the missed cut and both D outcomes.

| Document | First | Finding |
|---|---|---|
| flat_3K4000T0.49, flat_3K4000T0.51 | C1 | 24 unmatched edges each, then solid stock |
| flat_3K37T0.5, flat_3K37T0.51, flat_3K35T0.49 | C2 | Recessed +X patch, then excess area |
| flat_2K47T0.05, flat_2K75T0.05, flat_3K72T0.15 | C3 | Displaced walls |
| flat_2K120T0.15, flat_2K4000T0.49, flat_3K1000000T0.5 | C3 | Displaced walls |
| box_3K4000T0.11, box_2K50000T0.5 | C1 | 12 unmatched edges each. Ordinary evaluation of the first Box is exact and right |
| flat_2K410000T0.05 | C1 | 38 unmatched edges |
| box_3K300000T0.05, flat_3K500100T0.0501 | C4 | Motion of at least a wall thickness within rounding |
| flat_2K4000T0.05, box_3K300000T0.0501 | C5 | One wall cut effectively skipped |
| box_3K300000T0.055 | D6 | Whole stock |
| box_3K416667T0.052 | D7 | Double sheet at −Y |
| flat_3K500100T0.05 | None | 292 raw triangles, 290 displayed, figures within step |
| flat_3K1T1.0, flat_3K1T2.0, box_3K1T1.0, two_3K1T1.0 | None | 1200, 2304, 1200, 1200 mm³ |

The three-section stock has 26 triangles. The two bands share whole edges and +X also splits at Z = 0. Seeds 24, 21 and 9 reached 3/3, 3/3 and 8/8 on +Y, −Y and +X. Every flood completed with `split_cap=false`. All used `wall_layers`, with eight offsets and 12 or 20 hulls on these Lofts. The cavity terminates flush at openings. Of 2326 hulls checked, 33 had exact convexity residuals below one floating-point step of stock height. I found no larger hull error.

## Mechanisms and possible repairs

Counts in parentheses follow ordinary, stretch and long scan order. These are measured signatures, sometimes overlapping within a build. I assigned each document once, giving an open cavity priority over motion, then distinguishing large motion from a missed cut. The seven `mechanism_*.tsv` files include the paired hand figures.

**1. Open cavity, 91 (2/6/83).** K4000 T0.49 loses faces at hull 11 of 12, leaving a signed sum of 245750811649754.47 against 368630215726099.2 mm³. The platform's `cells::select` reports two label conflicts and `boolean_of` already has the gap at assembly, before welding. K1 at the same wall passes.

For proven rectangular stock, build the cavity directly from the retained planes. Keep the general route for disconnected or vanishing regions, since a single box would bridge the narrow neck.

**2. Crease flip, 3 (2/1/0).** At K37 T0.5 the welded cavity is right, then `remove_slivers` flips across a crease within its plane tolerance, recessing +X by 0.000000764 mm. The final cut leaves 49861.65 mm² on +X and about 48973.65 just inside it, against 888 total intended. At T0.49 it passes.

Sweep a whole verified flat rectangle once to avoid the diagonal that triggers the flip. Combining disjoint islands or filling a hole would remove wanted material.

**3. Wall drift, 6 (5/1/0).** In `build_classes`, repeated near-coplanar placements move the wall vertices that `KeyPool::positions` emits. K47 cut 19 moves X from 469.950000451 to 469.950001356. Changing only T to 1 passes.

Derive each flat wall once from its original support plane. Limit this to verified planar intersections because extending a finite face can erase a recess.

**4. Large motion, 44 (0/2/42).** At Box K300000 T0.05, cut 4 moves X from 3000000 to 2999999.95. The class placement permits 32 times the plane tolerance, here about 0.1152 mm. T0.051 passes.

Construct the verified rectangular section directly in local coordinates. Recentering alone failed on the already centred Box, and an axis-aligned shortcut would misplace rotated stock.

**5. Missed wall cut, 12 (1/0/11).** K4000 with two openings and T0.05 loses essentially no volume at cut 16 despite remaining material there. All twelve show a selection conflict, and the reduced Box trace shows seam evidence overriding inside evidence for the cutter. K1 with the same wall passes.

Replace the paired triangular sweeps with one complete wall slab where its extent is proved. Extending it beyond a partial wall could cut another branch.

**6. Whole stock at D, 7 (0/1/6).** Box K300000 T0.055 reaches D with the right cavity. In `cells::select` a seam overrides 53 inside votes for the tool, and the join retains stock. T0.051 passes.

Extend the cutter through verified openings to avoid coincident caps. Check for another wall along the extension or it could pierce a second chamber.

**7. Double sheet at D, 7 (0/2/5).** Box K416667 T0.052 retains opposing patches on −Y, adding 20833366016679.5 mm². The platform refuses a class placement to avoid a triangle flip and emits both skins at selection without a label conflict. T0.055 passes.

For rectangular through-openings, extrude the material section with its rims directly. A fixed section would get tapered walls wrong. Moving only near-cap coordinates onto the intended planes cleared 13/14 D cases, so snapping alone is insufficient.

## Wall distances and independent check

**The mesh is wrong.** Summing the stored binary coordinates with integer determinants gives 169640.068335, 431982.545768 and 970367.934325 mm³ against 169639.92, 431982 and 970367.04. The displayed misses are 1.8, 5 and 8.6 steps. Result ranges in mm follow, with full locations in `walls.tsv`.

| K | −X | +X | −Z | +Z |
|---|---|---|---|---|
| 47 | 0.050000000 | 0.049998644–0.050000907 | 0.049999097–0.050000905 | 0.050000000–0.050001088 |
| 75 | 0.050000000–0.050000001 | 0.049999995–0.050000001 | 0.049998891–0.050001748 | 0.050000000 |
| 72 | 0.150000000 | open | 0.150000000 | 0.149999999–0.150000971 |

The independent rectangular probe checks triangle supports, winding, rim intrusion, trimmed inner walls and kept-plane coverage including pairwise overlap. It uses the larger of 10⁻⁹ mm and 16 floating-point steps of height, with coverage allowance eight times that distance times height. It refused **170/170 wrong and 0/5 right** in the requested tables. Across all 206 builds it also refused one extra wrong reading and 11 of 32 within-step readings. Three further mesh builds were already refused. This is a diagnostic, with no general acceptance threshold established.

Keep the v0.21 neck at about 4104 mm³ with two cavities, all Shell tests and both recorded Shell histories, `recheck-border.solid` and `enclosure.solid`. No repair was made.

## Runs and limits

I recovered the missing `long-run.tsv` and parts from the reviewer's local r3 folder. I rebuilt every flagged document, the controls and selected comparisons. I did not repeat the full scans, open a window, run demos, the volumes gate or the full suite.

All completed runs below exited 0. Seconds came from `date`. Only the first row is a test suite.

| Release run or probe | Result | Seconds |
|---|---|---:|
| solid-engine shell | 29 passed, 0 failed, 0 ignored | 279 |
| Trace build and three captures | 187 + 14 + 5 documents | 12, 5, 1, 0 |
| Clean model build, driver, both routes | 206/206 mesh readings matched, 203 mesh and 204 ordinary successes | 9, 1, 11 |
| Public replay and private cuts | 374/374 mesh matches, 2513 differences | 17, 21 |
| Hull precision, reduction, contact, coverage | 2326 hulls, 7 inputs, 17 cases, 206 checks | 11, 8, 2, 0 |

The first standalone graph compile exited 1 in 0 seconds from missing dependency search paths. The retry passed in 1 second. Four private traces differed in indexing after disjoint cuts, with identical triangle coordinates verified in `skips.tsv`. The public inputs `case1.in` through `case7.in` run with `graph.rs`. I reduced complete hull pairs where possible and used the captured cavity for the last two. I did not prove global minimality or reproduce these signatures below the smallest listed scan scales. Full timings are in `times`.

`git diff --check` and `git status --short` were empty. No commit.