Not clean — one exact figure is wrong. An exact Chamfer on an edge whose angle changes only between two of the 17 sample points is built exact with one radius, and its rails land up to 0.25 mm short of Size 2 (at 1.750 mm). The branch's changelog says every such edge is refused. Main builds the same body (volumes within 3e-8 mm³), so this is not a regression, and I found no way to reach it with the app's own sketch tools. No loss of work, and no other wrong part or number on the branch.

(Saved by the architect from the reviewer's final message, 2026-12-18; the reviewer's write of `report.md` was refused, so this is the only copy.)

# Review BY of `chamfersize1` at `e890483b`

Started Fri Dec 18 20:38:20 PST 2026, finished Fri Dec 18 21:03:52 PST 2026 (times from `date`). Reviewer: a fresh Opus 5.5 subagent. I changed nothing in the worktree and committed nothing.

**Folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-by/`
- `br/`: a private copy of the branch (`git archive e890483b`), built into its own `target/`.
- "Main's facade" means `ops.rs` and `tess.rs` from main at `3a9194ae`. `git diff` between `df78d684` (the branch base) and `3a9194ae` is empty for `vendor`, `crates/engine` and `crates/model`, so the copy with those two files swapped in is main.
- Probes: `probes/review_by_probe.rs`, `probes/review_by_engine.rs`, `probes/review_by_model.rs`. Arithmetic: `py/figures.py`, `py/loft35.py`.
- Logs: `rows-branch.tsv` and `rows-main.tsv` (branch and main side by side), `eprobe-*.log`, `takeouts/`, `run-*.log`, `win1/`, `win2/`.

## Findings

### F1 (unsafe side: an exact figure that is wrong): a change of angle between two samples is not seen

**The body:** a facade Sweep of a 20 × 20 square along a straight 128 mm path, 129 path points. The scale is 1 except a raised-cosine bump at station 64 (half-width 3 stations, so ±4 mm of support). Its corner edges are 90° except near the bump.

**Steps:**
1. Run a copy of the branch's sampler on a corner edge at 17 points and at 4097 points. The two faces' trim points agree with the edge's own point to 1.7e-13 mm.
2. Run `ops::chamfer` with Size 2.
3. Measure each new rail against the original edge at 2001 points.

| bump peak | spread at 17 samples | spread at 4097 samples | branch result | nearest rail (mm) | dV (mm³) |
| --- | --- | --- | --- | --- | --- |
| none | 0 | 0 | exact | 2.000000 | 256.000000000 |
| 0.01 | 2.2e-8° | 0.089° | **exact** | 1.996894 | 255.987987769 |
| 0.04 | 6.1e-7° | 1.398° | **exact** | 1.952061 | 255.807266962 |
| 0.1 | 5.8e-6° | 7.770° | **exact** | **1.749809** | 254.900279730 |
| 0.04, half-width 6 stations (±7 mm) | 1.7e-4° | 0.458° | **exact** | 1.984081 | 255.888831982 |
| 0.04, centred at station 68 (between samples) | 0.0276° | 1.398° | refused in plain words | – | – |

**By hand:** a ball of radius 2 meets an edge of angle a at 2/tan(a/2) from it. At the peak, a = 97.770°: 2/tan(48.885°) = 2/1.1453 = 1.746 mm. The probe measured 1.7498 mm. Size along each face would put both rails at 2.000 mm.

**What it costs in volume:**
- At the peak the cut is 0.5·1.746²·sin 97.77° = 1.51 mm² of cross-section, against 0.5·4·sin 97.77° = 1.98 mm² by the rule.
- Over the bump that comes to about 1.1 mm³ less removed (254.900 against 256.000 for the edge with no bump).

**When it passes unseen:**
- A bump centred on a sample point (where its slope is zero) with support of about 1/16 of the edge passes. With support of 1/9 of the edge it still passed.
- Height does not stop it. The smallest I made pass was a 0.1 mm bump (rails at 1.9969 mm); a 1 mm bump also passed (rails at 1.750 mm).
- A bump centred between two samples was refused.

**Reach:**
- In the facade: a sweep with a scale per path point, or a loft through many sections.
- In the app: the sketch tools have only lines and arcs, and the exact Sweep takes only a straight path. A cylinder cut by a plane tilted 0.002° is already refused.
- An imported STEP body is an exact source (`crates/engine/src/exact/recipe.rs:163`) and could carry B-spline faces with such a feature. I did not probe that.

**Main:** builds the same body, volumes within 3e-8 mm³. So this is not a regression, but the changelog's "Still open" paragraph is untrue here.

### F2 (a fault of main's, not this branch): the twisted Loft

See (c) below. Main's approximate Loft is not the corner-to-corner loft that the exact kernel builds; it is 615 mm³ (2.8 %) bigger. The shown doubt holds against the engine's own solid but not against the corner-to-corner one.

### F3 (no wrong figure; a gap in the tests)

Nothing holds the refusal of an edge that turns from an outside to an inside corner. Take-out T4 drops `mixed` from the check, and all ten new tests still pass.

By my reasoning, such a turn needs the two faces to be tangent at a point inside the edge, where the intersection curve is singular and the kernel would split the edge. So the check may never fire on its own. I did not build such an edge.

### F4 (the record)

The changelog's sentence that a saved part "changes shape when it is opened" is true, but two things go unsaid:
- The window gives no word. It says only "Opened …", the title gets no star, and Properties shows the new volume with no "about".
- Save rewrites identical bytes, so the same file opens as the old shape on an older build.

The "Still open" claim that every varying edge is refused is contradicted by F1.

### Notes (safe side, or outside this change)

- **Near 180°:** 179° and 179.9° are refused on the branch and on main with kernel words ("blend::fillet_executive::p2: upstream status 1007"). 170° and 175° build correctly on the branch, matching the hand figures 6.945927107 and 3.486229710. On main, 175° builds with 0.087 mm rails.
- **Knife edges:** 10°, 5° and 1° are refused on the branch ("chamfer: the result is not a closed solid"), and main refuses them too. The engine then builds them approximately.
- **Facade only:** a Chamfer on a line that runs smoothly into an unselected arc (a box united with a frustum) returns Ok with a body of volume −17143.236. Main does the same. The engine refuses it ("not a closed solid") and builds approximately (17045.956 ± 26.056).
- **Mixed corners at 120° and 135°:** the kernel builds the half-space intersection, so the top chamfer plane also trims a sliver of the next face beyond the edge's end. Main does the same.

## Figures by my own arithmetic

**Flat faces** (s = 2, H = 20): the cut is a triangle with sides s and s and the edge angle between them, so dV = 0.5·s²·sin a·H.

| angle | dV, branch (outside and inside corner) | main's rail | main's dV |
| --- | --- | --- | --- |
| 60° | 34.641016151 | 3.464102 | 103.923048 |
| 90° | 40 | 2 | 40 |
| 120° | 34.641016151 | 1.154701 | 11.547005 |
| 135° | 28.284271247 | 0.828427 | 4.852814 |

The kernel on the branch agrees with these in all eight cases to 1e-9. I measured the rails my own way, from the new vertices on the bottom face: all at 2.000000000 mm on their face lines.

**Cone rims** (Pappus on the cut triangle in the (r, y) half-plane):
- Bottom rim (63.434948823°): rails at (18, −10) and (19.105572809, −8.211145618); dV 213.949903516.
- Top rim (116.565051177°): rails at (8, 10) and (10.894427191, 8.211145618); dV 108.254932147.
- The kernel's dV and new circles match. Main gives 41.954 for the top rim.

**60° rhombus, side 3:** V1 = 70·√3 = 121.243556530. The branch builds it exact with rails at 2; main refuses it.

**Corners** (volume of the half-space intersection by slicing and Simpson's rule):
- Box, three edges: V = 7886.000000000.
- 60°+90° and 120°+90°: 92.176914536 removed. 135°+90°: 86.122510790 removed.
- The facade test asserts the kernel against these (1e-6, and 1e-9 for the box) and passes.
- Three edges, 60°+90°+90°: 148.597713100 by hand; 135°+90°+90°: 142.017941291. Not run in the kernel.

**Room check** (engine, branch against main):
- 60°, faces 3 mm, Size 2.5: exact 101.757984945, equal to the hand figure. Main went approximate ("Fillet Surface Computation Failure").
- 120°, faces 1.8 mm, Size 2: refused with "The face is 1.8 mm wide beside this edge. A 2 mm chamfer needs 2 mm." That is true. Main built it exact at 44.571 with 1.155 mm rails.
- 135°, faces 1.9 mm: refused the same way, true.
- 60°, Size 3.2: refused on both, true.
- 120° and 135°, faces 2.5 mm, Size 2: exact 73.612159322 and 60.104076401, equal to the hand figures.

## What held

- **The 1e-12 line:** 90° ± {1e-9, 1e-11, 2e-12, 5e-13, 0} rad all remove 40.000000000 to within 2.6e-10. The body is continuous across the line. Main drifts by 8e-8 at 1e-9, as a radius-2 ball should.
- **Different angles in one feature:** all four edges of the 60/120 prism remove 138.564064606 = 4 × 34.641016151 (main: 230.940107676).
- **A smooth chain of a 90° line and a 116.565° arc:** line plus arc, or arc alone, is refused with "...runs on smoothly into an edge that is not selected (select that edge too)". The whole loop is refused ("Unable to Process Rollover"). Main answers the same.
- **Fillet is untouched:** box corner r 3, frustum top rim r 2 and 60° wedge r 2 are equal on branch and main to 12 decimals (7888.634923950660, 14644.798843867873, 15533.669007634429).
- **Closed edges:** the 17 samples cover the whole circle, with the seam sampled twice (16 distinct points).

## Take-outs (in the private copy; the facade's and the engine's `chamfer_size` tests)

- **T1, the scaling** (`radii.push(size)`): facade 1 passed, 4 failed; engine 1 passed, 4 failed. Panic lines:
  - `chamfer_size.rs:175:13: convex 60° rail1 = 3.464101615, want 2`, plus `:230:13` and `:434:13`.
  - The narrow wedge: unwrap of `Kernel("the 2 mm chamfer cannot be built along a selected edge (Fillet Surface Computation Failure)")`.
  - Engine `:144:13: exact convex=true 60° rail1=3.464102`.
  - Engine `:175:9: 3.1 bottom rim: dV = 542.581887091, want 213.949903516`.
  - Engine `:188:5: 3.9 should be exact: Some("The exact kernel reports that the 2 mm chamfer cannot be built ...")`.
  - Engine `:394:9: 60°+90° dV = 158.534445942, want 92.176914536`.
- **T2, the refusal block removed:** facade 4 passed, 1 failed (`:298:63: 3.3 must refuse: ()`); engine 4 passed, 1 failed (`:341:9: 3.3 cyl-30deg must NOT be exact`).
- **T3 (mine), 2 samples instead of 17:** facade fails at `:355:63: 3.6 must refuse: ()`; engine fails at `:341:9: 3.6 perp-cyls must NOT be exact`.
- **T4 (mine), `mixed` dropped:** 5 of 5 pass in both crates (F3).

The copy was put back afterwards; `cmp` against the branch's files shows them identical.

## (a) Trim curves made before the blend

I built ten bodies and gave each an exact right-angle Chamfer, picking edges from the raw curves so that no trim curve existed beforehand:
- a Boolean step (one inside edge, two outside edges);
- a boss's inside rim and outside rim;
- a Shell rim, outer and inner edges;
- a Loft prism's bottom edge;
- the cap loop of a bent Sweep;
- a mirrored box;
- a patterned pair;
- the top loop beside a Fillet.

All ten volumes are identical on the branch and on main (commit `3a9194ae`) to 12 decimals, for example 19042.108886232105 and 17802.517401751058.

Also, `tess::edge_is_convex`, which `query::edges` calls on every edge on main too, already calls `get_or_create_uv_trim_curve` with the same arguments.

## (b) Seventeen samples

- **Closed edges:** covered over the whole circle.
- **A change between samples:** F1. The exact route builds with one radius on an edge whose angle varies; the rails land 0.25 mm short and about 1.1 mm³ less is removed.
- **The smallest feature that passed unseen:** a 0.1 mm bump with 8 mm support, rails at 1.9969 mm.
- **At the tolerance itself:** a cylinder cut by a plane tilted 0.0005° shows a spread of 1.000e-3° and is refused.

## (c) The twisted Loft

The engine's approximate route (`sections.rs`) starts each ring where the +u ray through the centroid crosses it, then matches points by perimeter fraction. For the turned square that start point is (15.963, 0). As a result:
- the turned square's corner (8.965, 19.226) is joined to the bottom point (9.54, 15);
- the bottom corner (15, 15) is joined to (10.832, 14.095), a point on the turned square's side.

My figures (`py/loft35.py`):
- The engine's ruled solid: V0 = 22662.969466, exact by Simpson's rule because the section area (900, 909.778, 900) is quadratic in height.
- Its 8-band mesh: 22503.079729, which equals the engine's printed mesh volume, 22503.079729281.
- Removed volume, integrating 0.5·s²·sin a(x) across the picked side: 59.729629 on the engine's solid, 59.549776 on the corner-to-corner one.

| solid | true V1 | against shown 23530.176767 ± 1255.646417 |
| --- | --- | --- |
| The engine's own | 22603.239837 | off by 926.94, inside the doubt |
| Corner to corner (the author's 21988.144880, which I reproduce) | 21988.144880 | off by 1542.03, outside the doubt |

So neither the hand integral nor the doubt is miscalculated: they are figures of two different solids. The fault is main's (F2): its approximate twisted Loft is 615 mm³ off the exact loft in the stock alone (22662.97 against 7500·(2 + cos 20°) = 22047.69), and the doubt does not cover that.

Also, the base's shown value (23595.94 ± 1272.94) adds 1093 mm³ to a mesh that is only 160 mm³ below its own surface. That is inside the doubt, but the doubt is 5.6 % of the volume.

## A saved part (window 1)

**The file:** `docs/wedge60-chamfer.solid`, a 60/120 parallelogram 30 mm a side, extruded 20 mm, with Size 2 on a 60° edge. Main's model wrote it with main's facade in place; it is unchanged on reopen. sha1 `cda45ea0109bb035ecbf7ddfc45085a0cdcf6697`.

**Opened on the branch** (hidden, private, pid 43231). What the person sees:
- the bar: "Opened wedge60-chamfer.solid", and no star in the title;
- Properties: "44 x 25.981 x 20 mm, volume 15553.816 mm3" and "area 3915.382 mm2, centre (22.548, 13.018, 10)", with no "about";
- the engine trace: `exact volume=15553.816`.

**By hand:**
- Volume: 15588.457 − 34.641 = 15553.816 (main would show 15484.534).
- Area: 3958.846 − 3.464 − 80 + 40 = 3915.382.
- Centre x: 22.548.

So the body is the new one. The file's bytes were unchanged on open, and Save rewrote identical bytes.

## The command by hand (window 2)

The same wedge without the Chamfer, written by main's model, opened hidden and private (pid 47001), Iso view.

**60° edge:**
1. Clicked the edge; the bar said "Picked: Extrude 1 edge (Line 2 / Line 3). Pick edges on one body to bevel, ... Press Return or Apply."
2. Typed Size 2 and read the field back whole as "2".
3. Apply. The bar said "Created Chamfer 1".
4. Properties (exact): volume 15553.816 mm³, area 3915.382 mm², centre (22.452, 12.963, 10). By hand x = 22.452.
5. Measure, rail to rail: "...Chamfer 1 blend: 2 mm" (2.000 by hand).

**120° edge (Line 1 / Line 2), as Chamfer 2:**
1. The bar said "Created Chamfer 2".
2. Properties: volume 15519.175 mm³ (15519.175 by hand), area 3901.2 mm² (3901.200 by hand).
3. Measure from the Bottom view: "...Chamfer 2 blend: 3.464 mm" (3.464 by hand).

## Runs (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release)

| run | exit | passed | failed | ignored | seconds |
| --- | --- | --- | --- | --- | --- |
| `cargo test -p makepad-csg-brep-model --test chamfer_size` (worktree) | 0 | 5 | 0 | 0 | 2.2 |
| the same in the copy, first build | 0 | 5 | 0 | 0 | 172 |
| `cargo test -p solid-engine --no-fail-fast` (worktree) | 0 | 472 | 0 | 0 | 354 |
| facade probes, branch and main | 0 / 0 | 7 / 7 | 0 | 0 | 8 / 11 |
| engine probes, branch and main (e1, e2), and e3 | 0 | all | 0 | 0 | a few |
| model probe, main's facade | 0 | 1 | 0 | 0 | 18 |

## Windows

- Window 1, pid 43231, `win1/wedge60-chamfer.solid`: ended with `quit`, exit 0.
- Window 2, pid 47001, `win2/wedge-plain.solid`: ended with `quit`, exit 0, nothing saved; its file is unchanged.

Both were hidden, with `--remote`, a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. pgrep finds no window of mine left. The only Save was in window 1, on a file with a path. I never pressed Open, Import STEP, Save As or any Export.

## Probes I did not run

- An imported STEP body with B-spline faces, which is the app's possible reach for F1.
- The largest bump the kernel will still build exact.
- An actual edge that turns from outside to inside corner (F3 rests on reasoning).
- The three-edge mixed corners in the kernel (hand figures only).
- The 90° face width by Measure in the window.
- A Size that does not fit, typed in the window (I ran it in the engine only).
- The tracked-parts scan and `volumes.sh` (the author's; not repeated).
- The facade's whole crate, the app's whole crate and its source guards (nothing under `app/` or `crates/viewport/` changed), the demos, and the trial merge with main. These are the architect's.

## `git status --short` in the worktree

Empty. The `report.md` write to my folder was refused ("Subagents should return findings as text"), so this message is the whole report.
