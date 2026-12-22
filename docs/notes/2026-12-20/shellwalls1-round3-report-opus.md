# shellwalls1, round 3: the engineer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

# shellwalls1, round 3: report (13:04 to 15:19 PST, 2026-12-20, times from `date`)

## Short answer

The three Boxes are right. They build on the flat route as "about" bodies. Their volume, area and centre are all written within their step of the hand figures, and every side is where the document puts it. The test's Box half was out of date, and I rewrote it.

Going one step past the brief's sweep, I found two real faults far from the origin and repaired both in the engine:
- The route's stated bound did not cover the rounding of corners at the body's place, so some figures were written outside their step.
- Where a wall is finer than the doubles at that place, an L or a T came back with a third of its area missing and no word.

I also found a separate fault that I did not repair: exact Shells that miss their step. It is the same on `main`, so it is not this branch's.

## Findings of my own (first)

1. **Placed bodies far out were written outside their step** (direct route, not covered by the bound). These were stocks placed 1e5 and 1e6 lengths out on every axis, on the branch at `ready5`.
   - 218 rows were written up to 12.2 steps from the hand figure.
   - The first in sweep order: Block open +Y, 0.05 mm wall, scale 10, 1e6 lengths out. Written 8876.003 against a hand figure of 8876.0005, step 0.001, which is 2.5 steps off.
   - Already at 3 km, a scale-1 Block's raw miss was 2.77 times its stated error. Only the 0.001 floor kept the written figure in step.
2. **Wrong body with no word.** An L or T, open at both ends, wall 0.05 or 0.057 mm, about 5e14 mm out (scale 5e6 at 1e6 lengths, or scale 5e7 at 1e5 lengths). Area written 3.6e17 (T: 2.8e17) against a hand figure of 5.6e17. The cells route merges the coordinates x and x−t when the wall is finer than the doubles there.
3. **Not repaired, the same on `main`: exact Shells outside their step.** These are `MeshEngine::new()` rows on the exact kernel, at scales 1e2 and 1e3, for L, T, the hexagon and the chamfered block, mostly with both ends open.
   - 63 of 421 exact rows write the volume to 0.001, but miss by up to 0.508 mm³ (508 steps).
   - Worst: L, both ends open, 0.05 mm wall, scale 1e3, 10 lengths out. Written 559999600.508, hand 559999600.000.
   - On `main` the same 63 rows show the same written values.
   - This is the exact route's volume bound (`digits.rs` `volume_error`) or the kernel. It is outside this brief and not repaired.

## Stage 1: the measurement

### The three Boxes

I built each one through a document exactly as `walls.rs` does, with `build_within` of 900 s.

| Box | Branch, `new()` | Branch, `mesh_only()` | `main`, both routes |
|---|---|---|---|
| Box 2, wall 0.057 | built, about ("a dimension is outside the exact size range") | built, about | refused |
| Box 3, wall 0.057 | built, about (same reason) | built, about | refused |
| Box 3, wall 0.05 | built, about (same reason) | built, about | refused |

`main`'s refusal is "The body could not be hollowed with t mm walls. Try a thinner wall.". Both routes on the branch give the same figures:

| Box | Written volume (hand) | Step | Miss | Written area (hand) | Written centre X (hand) |
|---|---|---|---|---|---|
| 2, 0.057 | 2200000000000000 (2188799998440480) | 1e14 | 0.11 steps; raw miss −1.24e9 against error 1.29e13 | 76800000000000000 (76799999981760000), 2e-7 steps | 0 (0) |
| 3, 0.057 | 1800000000000000 (1778399999220240) | 1e14 | 0.22 steps; raw +5.2e8 | 62400000000000000, 1.6e-7 steps | −10000000 (−11538461.5), 0.15 steps of 1e7 |
| 3, 0.05 | 1600000000000000 (1559999999400000) | 1e14 | 0.40 steps; raw +2.2e8 | 62400000000000000, 1.4e-7 steps | −10000000 (−11538461.5), 0.15 steps |

- Centre Y and Z are in step on every row.
- **Sides:** every axis face lies on a document side, and every side carries faces. Outer sides are exact. Inner sides are within 7.45e-9 mm, about 2 units in the last place at 3e7 to 5e7. The answer carries f64 corners, so that is the precision.
- **CPU:** 0.1 to 1.5 ms per build on the branch; 0.6 to 2.7 ms per refusal on `main`.
- **The changelog's first table row** (100000000 × 120000001 × 60000000, 0.06 mm wall) is written 1900000000000000 at step 1e14 on both routes. Hand figure 1872000014735999.99. True.

### Where the figure comes from, and whether the bound covers it

- **How the corners are made.** The convex route intersects the stock's planes about its box centre and then adds the centre back. The cells route uses absolute grid coordinates x and x±t.
- **How the figures are made.** Volume, area and centre come from `display::mass_properties`, a tetrahedron sum taken about the facets' box middle.
- **The stated bound.** For a body of triangles it is the facets' shortfall (zero for flat faces) plus 1e-12 × area × size. The centre's error is 2 × error × size / volume.
- **What it covers.** The sum's own rounding, about n·ε·area·size. That holds while n is below about 5e4 triangles. For the three Boxes the miss is 1e-4 of the stated error.
- **What it does not cover.** Each corner is the nearest double to its point, so it can be off by about ε × |coordinate|. That depends on the body's place, not its size, and moves the volume by up to that times the area.
  - At the origin this is negligible.
  - At 3 km it is hidden by the 0.001 floor.
  - At 1e5 to 1e6 lengths out it put figures outside their step (finding 1).
  - Where the doubles at the place are coarser than the wall, no bound helps (finding 2).
- **So:** inside the brief's places the bound covers what the route does; further out it did not.

### The sweep

The stocks (each against hand figures):
- Block (the test's 20×24×12 per unit, convex route).
- Hexagonal extrusion (convex).
- L and T (cells route).
- Drafted extrusion and edge-chamfered block (the `table.rs` stocks; volume and area only).

The lists:
- Openings: 1, 2, 3 (draft and chamfer 1 and 2 only).
- Walls: 0.05, 0.057, 0.5, 5.
- Scales: 1 to 1e6 in decades, then 5e6, 1e7, 5e7.
- Places: the origin, 3 km on every axis, and 10 lengths out.

Each place has 1920 cases per route. Prism hand figures are worked out edge by edge as trapezoids, so nothing cancels at any scale.

- **Branch, `mesh_only`:** 1920 built, 0 refused. Every figure in step (largest 0.5 steps). Sides within 2.5 units in the last place. Largest raw miss over stated error 2.77, on the three scale-1 Block rows at 3 km.
- **Branch, `new()`:** 1920 built, 421 of them exact. 0 "about" rows out of step. 63 exact rows out (finding 3).
- **`main`, for comparison:**
  - `mesh_only`: 1321 built, 599 refused, 410 figure rows out of step. For example, the Block open at one end at scale 5e7, 10 lengths out, is written as the whole stock: 7.2e26 against 2.2e17.
  - `new()`: 444 figure rows out of step.
- **First row out of step:** none in the brief's sweep for the flat route; finding 1's row once I went further out.

### The changelog against the table

| Sentence | Verdict |
|---|---|
| "build the inside directly from the flat faces of a block, a bevelled block, a straight or drafted extrusion, or a right-angled part with a narrow arm" | True: every stock of the sweep is built. |
| "also works after a move" | True: the 3 km and 10-lengths rows. |
| "…or a mirror" | Untested. |
| "Previously the cut could leave solid stock…" | True for solid stock (`main` writes the whole stock); "lose a wall / tilt" untested directly. |
| "allows the extra material … inside a sharp notch" | Untested. |
| "Properties still rounds approximate measurements, sometimes to a large step" | True: the Boxes are written to two digits. |
| Table row 1 | True (above). |
| Table row 2 | Held by `solid_stock_1390` (passed); not re-measured. |
| Table row 3 | Untested. |
| "Shell tries the older cut … 'did not leave the requested walls'" | True for the lip rows of `table.rs`; nothing further tested. |
| Your paragraph on the second Shell (105 min, 103661401.55) and the still-open bullets | Untested. |
| The removed sentence ("can still refuse … 0.05 and 0.057 mm walls on a 120 km block") | Right to remove: they now build. |

Owed now, for you to word:
- Far from the origin, a flat Shell whose wall is under a hundred times the rounding of the coordinates there is refused with "The body could not be hollowed with … Try a thinner wall." The advice is wrong in that case, which is the open `shellsay1` item.
- Figures there are written one decade coarser. At 3 km, a scale-10 block's volume step goes from 0.001 to 0.01.

## Which case, and what I changed (commit `1806f58e`)

Both cases. The three Boxes are right, but rows further out were not.

1. **Test, `app/src/mass_properties/about/walls.rs`.** The Box half now asserts either the cut's refusal, or volume, area and centre within their step of the hand figures with every axis face on a document side and every side carrying a face. The hand formulas are expanded so nothing cancels. The Loft half is unchanged.
2. **Engine, the bound made true.** In `crates/engine/src/shell/direct/mod.rs`, `placement` takes a rounding d = 4ε × (largest |coordinate| + size) and returns d × area for the volume and d × the sum of triangle perimeters for the area. `mesh_engine.rs` adds that to `picks.spread` for a Direct construction only; the shell cache now carries it.
3. **Engine, refusal.** `direct::resolved` requires the wall to be more than 100 × d, so the side stands to a hundredth of the wall. Otherwise `exact_shell` refuses with the cut's words, for every known-planar stock.
   - Measured: the worst wrong row had wall/d = 1.19; right rows exist down to 0.1.
   - The cost: about 470 far rows that were right are now refused. In the table, 568 of the 1280 far rows are refused.
   - Choosing a factor of 10 instead of 100 would keep about 170 more of them, with an 8× margin.
4. **New table, `crates/engine/tests/shell_flat/places.rs`.** It is generated from the lists of stocks, openings, walls, scales and the five places, on both routes (`new()` from 1e4 up, where nothing is exact). It asserts the written figures against hand figures, the sides, no exactness, and the counts (2632 built / 568 refused, and 1352 / 568). It runs in about 1.5 s.
   - The non-Block stocks are placed at multiples of √10400·g, a little under their diagonal (√11600·g). That is how it caught the L/T row the probe had missed.

At the origin and 10 lengths out, no written figure changed. At 3 km, 56 (`mesh_only`) and 36 (`new()`) scale-10 rows went one decade coarser.

## Take-outs (each alone, then restored and run green)

| Take-out | Result |
|---|---|
| The bound (the two `picks.spread +=` lines) | `places` red: 110 and 17 rows. "Block open 1 wall 0.05 scale 10000 place (0.0, 1000000.0): volume written 8878000000 vs 8879996000.000502 step 1000000 (raw 8877828031.583334, error 125357.90635328952)" |
| The refusal (factor set to 0) | `places` red: 8 rows each. "L open 2 wall 0.05 scale 5000000 place (0.0, 1000000.0): area written 360000000000000000 vs 560000000060000000 step 1000000000000000" |
| App, moved side (convex inset `p.d - 2. * t`) | Red, `walls.rs:512`. "Box 2 wall 0.057 forced false: a face at z = 29999999.886, … is on no side of [-30000000.0, -29999999.943, 29999999.943, 30000000.0]", plus the volume line (4400000000000000 against 2188799998440480). |
| App, wrong figure with sides in place (`digits.rs` shown volume + 2 steps) | Red, `walls.rs:512`. "Box 2 wall 0.057 forced false volume Some(2400000000000000.0) vs 2188799998440480 step 100000000000000"; no side lines. |

## Tests that assert a Shell refusal (N-595)

| Test | Does the flat route now build it? |
|---|---|
| app `walls.rs` `the_named_thin_shells_are_refused_or_right` | Yes, on both routes. Now refused-or-right. |
| app `walls.rs` `outside_the_shell_range` (range sentence) | No: refused in `check_cavity` before any route. |
| app `walls.rs` `ordinary_shell_walls`, Cone 0.06 ("do not close") | No: a Cone is not planar. |
| app `digits.rs:105` (range) | No: refused before any route. |
| app `bar_answers.rs` `refused_shell_names_the_body…` (a Loft) | No: still refused, passed. |
| engine `enclosure.rs` ("fills the body", range) | No: arcs, so not planar; refused before any route. |
| engine `facet_table.rs` `the_six_former_thin_walls…` (range) | No: refused before any route. |
| engine `shell_openings.rs` (120 km) | Built on `mesh_only`; that test accepts the refusal or a checked body. |
| engine `names.rs` ("too thick to leave a cavity") | No: `check_cavity`. |
| engine `finish.rs` ("picked twice") | No: the flat route declines and the older cut refuses. |
| engine `table.rs` lip rows ("did not leave…") | No: still refused. |
| demos/, model tests | None name a refusal sentence. |

## Runs (release, offline, 4 jobs / 4 threads, one at a time)

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|
| Engine, whole crate | 0 | 521 | 0 | 0 | 415 |
| Model, whole crate | 0 | 982 | 0 | 4 | 5127 |
| `tools/gate/volumes.sh` (39 bodies, all as recorded) | 0 | — | — | — | 81 (254 s of CPU) |
| App `mass_properties::` (count read: 1) | 0 | 39 | 0 | 0 | about 640 (591 in the binary) |
| App: the seven guards plus `refused_shell_names_the_body_in_properties_on_every_selection` (count read: 0) | 0 | 50 | 0 | 0 | 46 |
| App take-out, moved side (count read: 1) | 101 | 0 | 1 | — | 8 |
| App take-out, wrong figure (count read: 1) | 101 | 0 | 1 | — | 8 |
| `shell_flat` whole binary | 0 | 8 | 0 | 0 | 12 |

Probes: in scratch, built inside `ulimit -t`; none was committed.

Run notes:
- Several long runs went to the background after 180 s, or were started there. They still ran one at a time, and I waited for each.
- After the app and model runs I changed one comment in `direct/mod.rs`. Nothing else changed since those runs.

## What I did not run

- No whole app crate, no demos, and no window opened.
- Lofts are not in my sweep: the flat route never takes one (`known_planar` leaves out Loft).
- Mirror not tested.
- No centre or sides checks for the draft and chamfer stocks.
- `main`'s `new()` route at the far places not run.
- Exact-route rows below 1e4 are not in the table, because of finding 3.
- Places along a single axis or a face diagonal not tried.

Scratch, with logs, probes and the analysis scripts: /private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r3/. The `main` worktree `shellM` has been removed.

`git log --oneline ready5..HEAD`:
```
1806f58e Hold flat Shells to their written step at every place: count the corners' rounding, refuse a wall the place cannot hold, and read the three named Boxes as built (round 3, N-635)
```
`git status --short`: (empty)

Files are in `/Users/edwardtan/git/solid-new/.worktrees/new/shellW/`:
- `app/src/mass_properties/about/walls.rs`
- `crates/engine/src/mesh_engine.rs`
- `crates/engine/src/shell.rs`
- `crates/engine/src/shell/direct/mod.rs`
- `crates/engine/tests/shell_flat/main.rs`
- `crates/engine/tests/shell_flat/places.rs`
