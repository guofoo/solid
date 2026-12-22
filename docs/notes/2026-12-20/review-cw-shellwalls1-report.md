# Review CW, `shellwalls1` round 3: the reviewer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

Not clean

Review CW: shellwalls1 round 3 on trial b4212bf6, with main at 7c190e60. I started at 15:25:56 PST and ended at 16:13:58 PST, 2026-12-20, both times from `date`.

Why it is not clean: there is one wrong number on rows that only the trial builds. It is finding 1. It shows only very far from the origin (2.8e11 mm and beyond) and the repair is small. Everything the brief named as this round's work held: the three Boxes, both repairs, the places table, the Mirror, the cache, the edge of the refusal, and the cost within 1e7 mm.

## Findings, most serious first

**1. Far out, the centre of mass is written to 0.001 with a stated error of 0, up to 199 steps from the hand figure.** These are rows the trial builds and main refuses or gets wrong.
- Cause: `Mesh::size()` (`crates/engine/src/digits.rs:245`) takes the body's size from `Mesh.min`/`max`, which are `[f32; 3]` (`lib.rs:427`). Past a few hundred million mm these collapse, so `size()` becomes 0. `shown_centre`'s error is `2·V.error·size/V`, so it becomes 0 and the centre is written to the 0.001 floor. The round-3 placement spread enters `V.error` but is then multiplied by that 0. The code is unchanged from main; this branch is what now builds these rows.
- Rows on the trial, the stock moved before the Shell:
  - edge stock, scale 1000, wall 0.5, both ends open, at 5.52e12 mm on every axis: Cx written 5519117041771.272, hand 5519117041771.471, step 0.001, so 199 steps. Main refuses this row.
  - L, scale 1000, wall 5, both ends open, at 5.52e13: Cx and Cy 6 steps off. Main refuses ("must leave a cavity").
  - draft, scale 1, wall 0.05, bottom open, at 4.69e11: Cz written 469124961059.719, hand …059.7178, 1.26 steps. Main refuses ("walls do not close").
  - Block, scale 1, wall 5, at 5.5e13: the coordinate is written to 0.001 where the doubles there are 0.0078 apart.
- Extent: 55 of 924 built rows near the edge of the refusal (my sweep G3), from 2.8e11 mm outward. The rows' volume, area and sides are right; only the centre misses.
- Reach: a sketch in a document is limited to ±1e8 mm ("Sketch coordinates must be finite and within ±100000000 mm"). So a document gets there only through a Mirror or Pattern offset.
- Suggested repair: take the size from the f64 `facet_bounds`, or add the corners' rounding `d` to the centre's error.

**2. Same on main, not this branch's: a Shell moved after it is built is written outside its step.** This contradicts the changelog's "also works after a move".
- In engine terms this is `Placed{Shell}`. A document makes it by combining a moved, shelled body with another body beside it.
- Document case, run on both trees: a 200×240×120 Box with a 0.05 wall, both Y ends open, moved to (−334664010.6)³, unioned with a 1 mm Box 2 mm away.
  - Trial: written 7678.602 at step 0.001. Hand is 7677.6 + 1 = 7678.6, so 2 steps off.
  - Main: the same.
  - Scale 1000 at 4.6e10: written 76804000 against 76799761 at step 1000, so 4.2 steps off.
- At 1e7 and 3.3e7 mm the figures are right.
- If the second body is near the origin instead, the size term makes the figure coarse and right (written 8000 at step 1000).
- Engine sweep G1, Shell then moved: 116 rows off by up to 9 steps, from 3.35e8 mm (1e6 lengths) outward. 38 draft rows are wrong on the trial where main is right (14) or refuses (24); 72 go the other way. The two routes triangulate differently.
- The round-3 bound counts the rounding only where the Shell is built (`direct::placement` on the Shell's mesh). `Placed`, `Pattern` and `Mirror` with `keep` do not re-count it at the copy's place.

**3. Window: Box 3's volume cannot be read in Properties.**
- The panel shows "about 100000000 x 120000000 x 60000000 mm, about" and the figure itself is clipped. The label is two lines high; its text, "…about 1600000000000000 mm3", needs three.
- Picture: `win/box3-sel.png`.
- Main refuses this body, so the clipping is new here. I did not check whether other long figures clip on main.

**4. What the refusal costs a person within 1e7 mm: no refusal, but a lost digit.**
- No Shell within 1e7 mm is refused on the trial and built on main. This holds by arithmetic and by sweep.
  - Arithmetic: `resolved` needs `0.05 ≤ 100·4ε·(reach+size)`, so reach+size ≥ 5.6e11 mm. Walls under 0.05 are refused by the range check on both trees.
  - Sweep G4: Block and L, sizes 0.1 to 1e7 mm, walls 1e-4 to 5, places at the origin, ±(1e7 − half-size) on every axis, and along X only; Shell of the moved stock and the Shell moved; both engines; 2688 rows. No row is refused on the trial and built on main, and the trial has no figure misses.
- Figures do get coarser. A 200×240×120 mm part sketched 3 km out, 0.05 wall:
  - Main writes 7677.600 (raw miss 1.1e-5, stated error 1.0e-4).
  - The trial writes "about 7677.6" at step 0.01 (stated 9.2e-4), about 80 times the actual miss.
  - Same for a Mirror at 3e6 (body at 6e6), and for the sketch at 1e7.

**5. `exactstep1`: same on main, not made worse.** An L at scale 100 placed 3 km out on the exact route is written 3 to 11 steps off at step 0.001, on 6 rows. Example: 33598559.991 against 33598560. Main writes identical figures.

**6. Smaller notes.**
- `places.rs` asks `engine().build()`, not `build_within`, on `MeshEngine::new()`. From scale 1e4 up the exact kernel refuses the size, so the answers are the same.
- In the far window the viewport draws the 200×240×120 mm mirrored stock at 6e11 mm as a flat sheet.
- At 3 km the reason line reads "approximate: the exact surface failed its triangle check". Main is also not exact there.

## What held

**The red test, replayed with my own exact hand figures** (fractions; body minus cavity box, independent of the test's formulas):
- Main refuses all three Boxes on both engines: "The body could not be hollowed with t mm walls. Try a thinner wall."
- The trial builds them "about" on both engines, with identical figures. CPU 0.2 to 1.5 ms per build.

| Box | Volume written (hand) | Area written (hand) | Centre written (hand) |
|---|---|---|---|
| 2, wall 0.057 | 2.2e15 (2188799998440480), 0.11 step of 1e14 | 7.68e16 (76799999981759999.97) | (0, 0, 0) (0, 0, 0), step 1e7 |
| 3, wall 0.057 | 1.8e15 (1778399999220240), 0.22 step | 6.24e16 (62400000015960000) | Cx −1e7 (−11538461.515), 0.15 step |
| 3, wall 0.05 | 1.6e15 (1559999999400000), 0.40 step | 6.24e16 (62400000014000000) | Cx −1e7 (−11538461.518), 0.15 step |

- Sides, in the body's frame: X at ±5e7 and inner ±49999999.943; Z at ±3e7 and inner ±29999999.943 (±29999999.95 for the 0.05 wall); Y rims at ±6e7. Every side is carried, Box 3 has no inner +X face, and inner sides are within 4e-9 mm.
- The recipe builds the Box at the origin (the document applies the part's position outside the engine). So the 6e7 the app writes for centre Y is the item position.

**Step to the side, trial against main** (hand figures exact; sides checked corner by corner against hand planes):

| Rows | Trial | Main |
|---|---|---|
| G1, stock moved before the Shell (one axis, face diagonal, negative, a non-multiple 1.37P+0.123g, −0.71P, 2.9P; Block, L, draft, edge; scale 1 to 1e5; 10 to 1e6 lengths; 1792 rows) | 1608 right with sides, centre included for draft and edge; 184 refused in the cut's words; 0 wrong | 1118 refused across G1; e.g. 61 L, 99 draft, 68 edge rows wrong that the trial builds right |
| G2, Mirror of a Shell and Shell of a mirrored stock (offsets 0, 0.37s, 5e4s, −1e5s; 768 rows) | 708 right with sides, 60 refused, 0 wrong | 88 wrong, 299 refused |
| G3, edge of the refusal (wall over 100 roundings from 0.98 to 20, ×4 stocks, ×3 walls, ×3 scales) | ratio < 1: all 144 refused in the cut's words. Just above: volume, area and sides right on every row; centre misses as in finding 1. Edge stock: some refusals above the edge too, "could not be hollowed" or "did not leave the requested walls" (refused, not wrong) | 350 wrong, 665 refused, out of 1152 rows (Shell moved after included) |
| G3 at ratio < 1 with the factor set to 0 | volume, area and sides right; only the centre misses | — |
| G4, within 1e7 mm (2688 rows) | no row refused that main builds; 0 wrong | 380 wrong |
| G5, walls 0.07 / 0.3 / 1.3 / 3.7, three openings, L arm at 0.9, 1.0, 1.1 and 1.5 times two walls | right everywhere except the 6 `exactstep1` rows (same on main). An arm no thicker than two walls is built solid, which my hand figure confirms (5400 / 19310 mm²). An arm-end opening on a solid arm stays covered (the listed `shellcover1`) | 67 wrong |
| G6, the same document asked twice, then after a downstream Mirror and an edit of the Mirror offset, one engine | 96 answers bit-identical to fresh engines, all right | 18 wrong, 18 refused |

**The table:**
- Its counts are what the lists give: 2632 built / 568 refused, and 1352 / 568. I recounted with the `resolved` formula from the lists; every refusal there is `resolved`'s.
- Three hand figures matched mine exactly:
  - six (convex builder), n3, wall 0.5, scale 10, origin: 436394.2784262119, 1748241.927809453, centre (−91.4276, −6.5331, 0), 13 planes.
  - T (cells builder), n2, wall 0.057, scale 1000, 3 km: 638399480.16, 22400013679.974007, centre Cx 2994285.7096.
  - L, n1, wall 5, scale 1e5, 1e5 lengths out: 719998900000500, 287999700000200, centre (1019803236051.43, …347162.71, …458275.93).
- It asserts what was built: the written figures and face corners of the built mesh against hand figures from the profile.
- Its gaps: no centre or sides for draft and edge, and only diagonal multiples of the size as places.

## Put-backs (each alone, restored, tree clean after)

- **The two `picks.spread +=` lines commented out:** `shell_flat` red, 6 passed, 2 failed. `places.rs:315`: "17 rows: Block open 1 wall 0.05 scale 10000 place (0.0, 1000000.0): volume written 8878000000 vs 8879996000.000502 step 1000000 (raw 8877828031.583334, error 125357.90635328952)". `places.rs:305`: 110 rows, first "…scale 10 …: volume written 8876.003 vs 8876.000499999998 step 0.001".
- **`resolved` factor `1e2` set to `0.`:** red, 2 failed, 8 rows each. First: "L open 2 wall 0.05 scale 5000000 place (0.0, 1000000.0): area written 360000000000000000 vs 560000000060000000 step 1000000000000000".
- **App, moved side (convex inset `p.d - 2. * t`), count read 0:** red at `walls.rs:512`: "Box 2 wall 0.057 forced false: a face at z = 29999999.886, 29999999.886, 29999999.886 is on no side of [-30000000.0, -29999999.943, 29999999.943, 30000000.0]".
- **App, wrong figure with sides in place (`shown_volume` + 2 steps), count read 1:** red at `walls.rs:512`: "Box 2 wall 0.057 forced false volume Some(2400000000000000.0) vs 2188799998440480 step 100000000000000". No side lines.

## The changelog's "Shell on flat faces"

- "…block, a bevelled block, a straight or drafted extrusion, or a right-angled part with a narrow arm": **true** (G1, G2, G5 rows, sides included).
- "This also works after a move or a mirror": **mirror true** (G2). **Move true only for a stock moved before the Shell.** A Shell moved after it is built (finding 2) is wrong at 3.3e8 mm and beyond, as on main. Suggested wording: "on a moved or mirrored stock".
- "Previously the cut could leave solid stock, lose a wall…": **true** for solid stock and a lost wall. Example: main writes 128000000 for an L of 51998 (scale 10, 1e4 lengths out, Shell then moved). The far Mirror document on main writes 5281.026 for 7677.6. "Tilt" is untested.
- "allows the extra material … sharp notch": **untested**.
- "Properties still rounds approximate measurements, sometimes to a large step": **true** (the Boxes at step 1e14).
- Table row 1: hand figure **checked** (1872000014735999.99); the written value I did not measure. Rows 2 and 3: **untested**.
- "tries the older cut … 'did not leave the requested walls and cavity'": **seen** on 33 far edge rows in G3; nothing further tested.
- The nested-Shell paragraph (105 min, 103661401.55): **untested**.
- Still-open bullets: `shellcover1` is consistent with G5; the others are untested.
- To add:
  - Far out, a Shell is refused with "The body could not be hollowed with 0.05 mm walls. Try a thinner wall." What a person reads in the window: that line, "Shell 1 (failed)", "Showing Mirror 1", and "Press Use Pick, then click the new opening faces…". The real cause is the distance from the origin (`shellsay1`).
  - Far figures are written about a decade coarser: at 3 km "about 7677.6", where main wrote 7677.600.
  - Finding 2 as a still-open item, until it is repaired.

## Windows (hidden, private data and lock folders, scratch copies, each ended with `quit` and checked gone)

1. `box3.solid`, pid 59582. Properties: "about 100000000 x 120000000 x 60000000 mm, about 1600000000000000 mm3", "Mass about 1600000000 kg", "about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)", "approximate: a dimension is outside the exact size range". All within step of the hand figures; the volume is clipped on screen (finding 3).
2. `coarse.solid`, pid 59904, the sketch 3 km out. "about 200 x 240 x 120 mm, about 7677.6 mm3", "about 307167.98 mm2, centre (3000000, 3000000, 60) (approximate)", "approximate: the exact surface failed its triangle check". Right, and a decade coarser than main.
3. `far.solid`, pid 60141, a Box mirrored in a plane 3e11 mm out, then shelled. Status line: "Opened far.solid. Shell 1 failed. The body could not be hollowed with 0.05 mm walls. Try a thinner wall. Showing Mirror 1". Properties shows the mirrored stock: "about 200 x 240 x 120 mm, about 5760000 mm3", "about 201600 mm2, centre (600000000000, 120, 0)". No figure is written with more digits than it has; the advice is `shellsay1`'s.

## Runs (release, offline, 4 jobs / 4 threads)

| Run | Exit | Passed | Failed | Ignored | Seconds | Count read |
|---|---|---|---|---|---|---|
| Engine, whole crate (trial) | 0 | 521 | 0 | 0 | 482 | — |
| Model `shell_documents` + `shell_walls` (trial) | 0 | 13 | 0 | 0 | 19 | — |
| App `mass_properties::` | 0 | 39 | 0 | 0 | 682 | 1 |
| App, the nine guards | 0 | 109 | 0 | 0 | 352 | 1 |
| `shell_flat`, put-back a | 101 | 6 | 2 | 0 | 21 | — |
| `shell_flat`, put-back b | 101 | 6 | 2 | 0 | 20 | — |
| `shell_flat`, temporary `cw_print` (removed) | 0 | 1 | 0 | 0 | about 10 | — |
| App, put-back c | 101 | 0 | 1 | 0 | 1.4 | 0 |
| App, put-back d | 101 | 0 | 1 | 0 | 1.3 | 1 |

- Probes: a model-crate test file in both trees, about 25 runs, single-threaded, under `ulimit -t`, each case written to the output file before it was built.
- Main's G4 sweep stopped once with no message, at a case that replayed fine alone; I reran the rest.
- One overlap: at about 15:47:30 a 0.03 s replay of my own probe (its build already done) ran while my background sweep was running the main-tree probes. Otherwise one cargo command ran at a time. None is left running; the cargo processes on the machine now are another worker's (`loadX`).

## Probes I did not run

- No whole app crate, no demo scripts, no `volumes.sh`, no whole model crate.
- No T or hexagon stocks in my own sweeps (only three of the table's rows by hand).
- No rotated placements; no Pattern of a Shell; no Mirror with keep = 1.
- The written value of changelog table row 1; table rows 2 and 3.
- The sharp-notch sentence and "tilt"; the nested Shell.
- Exact-route sides and centres below 1e4 (only G5's rows).
- I did not check the far Mirror document's refusal at 5e11 to 6e11 mm by hand.
- I did not run finding 1's rows on `new()` (G3 was mesh_only).
- I did not check whether Properties clips long figures on main.
- Finding 2 through a Pattern or a Mirror is not shown in a document (only through Combine).
- The draft and edge hand figures take √2 and the slant to 60 digits. The thin-arm L hand treats an opening at the arm's end as closed.

## `git status --short`

- reviewP (b4212bf6): empty.
- reviewQm (7c190e60): empty.

## Where my files are

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cw/`:
- `logs/`: every run.
- `probe/zz_cw_probe.rs`, `probe/places_print.rs`: the probes.
- `cases/`: the case lists.
- `py/`: hand figures (`hand.py`, `handbox.py`), analysis and runners.
- `out/`, `out2/`, `out3/`: results and analyses.
- `files-trial/`, `files-main/`: documents.
- `win/`: window copies, logs and pictures (`box3.png`, `box3-sel.png`, `coarse-sel.png`, `far-sel.png`).
