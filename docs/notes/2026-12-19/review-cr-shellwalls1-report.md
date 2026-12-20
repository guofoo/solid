# Review CR of shellwalls1 on trial f20a2edb (main eed3b512): the reviewer's report (agy, 19:43 to 22:23), 2026-12-19

Saved by the architect from the reviewer's `report.md`. A selection of its files is in `review-cr-shellwalls1-evidence/`; the rest stays in its folder.

---

Not clean — V5 refuses valid non-orthogonal re-entrant Shells that built right on `main` (all three routes, including the final answer and a hidden window), and `direct::supported` does not unwrap `Solid::Tagged`/`Solid::Placed` around `Solid::DraftedExtrude`, so every real `Document`'s drafted extrusion bypasses both A2 and V5 in the app (leaving a 9.4% wrong, asymmetric Shell shown with no word and 37 drafted Shells refused where A2 builds them on bare `Solid`).

Review CR of `trial/shellwalls1-main` (`f20a2edb`, parents `main` `eed3b512` and `shellwalls1` `1d1879a0`).
Start: `Sat Dec 19 19:43:27 PST 2026`. End: `Sat Dec 19 22:23:09 PST 2026`.
Worktrees clean at end (`reviewR` at `f20a2edb`, `reviewRm` at `eed3b512`, `git status --short` empty in both).

---

## Findings

### 1. V5 refuses right non-orthogonal re-entrant Shells that built right on `main` (regression)
- **Cause:** `crates/engine/src/shell/verify.rs:74-81` rejects any non-sampled fallback Shell where an interior point at distance `d > 1.74 * t + eps` from all kept triangles lies inside `result` (`dst.inside(p)`), assuming an orthogonal mitre ($\sqrt{3}\,t \approx 1.732\,t$). At a non-orthogonal re-entrant corner with notch angle $\theta < 2\arcsin(1/1.74) \approx 70.1^\circ$, true mitred wall material reaches $t / \sin(\theta/2) > 1.74\,t$.
- **Repro (ordinary size, triangle route):** 60 × 60 × 30 mm extruded chevron with a 50° V-notch (310° solid re-entrant corner, mitre reach $2.366\,t$), wall `4 mm`, open at `+Z` (`chevron50_topZ_t4`) or both Z ends (`chevron50_bothZ_t4`):
  - `main`: `mesh_only` and `for_command` build exact `40041.956513 mm³` (top open) and `30576.642130 mm³` (both Z open), matching `new` (`exact=true`) to 9+ digits.
  - `trial`: `mesh_only` refuses both with `"The shell did not leave the requested walls and cavity. Try another thickness."` (`for_command` loses its triangle preview and falls back to exact).
- **Repro (final answer and hidden window, no exact form):** Same chevron scaled 10,000× to 600,000 × 600,000 × 300,000 mm, wall `40000 mm`, top `+Z` open (`docs/finding1_chev600m.solid.unchecked`):
  - `main` (`mesh_only`, `for_command`, `new`): `OK`, `ex=false`, `40041956512863968.000 mm³`. Hidden window Properties: `"about 600000 x 600000 x 300000 mm, about 40041956510000000 mm3"`, `"Mass about 40041956510 kg"`, `"about 2109030000000 mm2, centre (0, 623.992, 119269.961) (approximate)"`.
  - `trial` (`mesh_only`, `for_command`, `new`): **refused on all three routes** with `"The shell did not leave the requested walls and cavity. Try another thickness."`. Hidden window: `Shell 1 (failed)` with the same sentence.

### 2. Real `Document` drafted extrusions bypass both A2 and V5 (wrong body shown with no word, 37 drafted Shells refused, changelog false in the app)
- **Cause:** `Document::tagged_solid_of` wraps every feature in `Solid::Tagged` (and `Solid::Placed` when moved/rotated). `crates/engine/src/shell/direct/mod.rs:12-16` checks `known_planar(stock) || matches!(stock, Solid::DraftedExtrude { .. })`, while `known_planar` (`crates/engine/src/shell.rs:25-32`) does not include `Solid::DraftedExtrude` (nor `Solid::Mirror`). Because `direct::supported` only matches unwrapped top-level `Solid::DraftedExtrude`, **neither A2 (`direct::build`) nor V5 (`verify::fallback`) ever executes on any real `Document`'s drafted extrusion**. The branch's own tests (`crates/engine/tests/shell_flat/stocks.rs`) only tested bare `Solid::DraftedExtrude`.
- **Measured over `shell_flat`'s `draft` class (3 scales × 4 walls × 14 ratios × 2 openings, `MeshEngine::new()`):**
  - Bare `Solid::DraftedExtrude` on `trial`: `0` wrong bodies (A2 builds all cleanly to hand).
  - Real `Document` (`tagged_solid_of`) on `trial`:
    - **1 wrong body shown with no error and no word** (`s=1, t=1, ratio=1.2, n=2`: 80 × 60 × 40 mm drafted extrusion, draft `atan(1.2/40) = 1.718358°`, wall `1 mm`, both Z ends open, `docs/finding2_draft_wrong.solid.unchecked`): hand volume `10852.808 mm³` (symmetric centre `x=0`), bare `Solid::DraftedExtrude` builds `10852.808 mm³`, while `Document::tagged_solid_of` and the real hidden window of `trial` show `"about 80 x 60 x 40 mm, about 9832.236 mm3"`, `"Mass about 9.832 g"`, `"about 20256.774 mm2, centre (-4.014, 1.049, 19.096) (approximate)"` — **1,020.57 mm³ (9.4%) short and visibly asymmetric (`centre x = -4.014 mm`)** on all three routes.
    - **37 drafted Shells refused** in real `Document`s (`s=1 t=0.5 r=0.55 n=1/2`, `s=1 t=2 r=1 n=1`, `s=1 t=5 r=0.4/0.5/1.2`, `s=0.1 t=0.5 r=0.5/1`, etc.) where bare `Solid::DraftedExtrude` builds them to `1e-16` via A2.
  - Similarly, `Solid::Mirror` is omitted from `known_planar`: a mirrored 80 × 60 × 40 block with four 1 mm top chamfers (`t = 1`, bottom open) skips A2 and V5 and returns `17028.042 mm³` for hand `17025.141 mm³` (+2.90 mm³) on all three routes.

---

## 1. The three replays (hand arithmetic, engine door, and hidden windows)

Independent 50-digit `Decimal` hand arithmetic (non-overlapping slabs / exact frustum integrals):
1. **Box 100,000,000 × 120,000,001 × 60,000,000 mm, wall `0.06` mm, open `+X`, `+Y`, `-Y` (mask 13):**
   - Kept walls: `-X`, `+Z`, `-Z`. Cavity: `99,999,999.94 × 120,000,001 × 59,999,999.88`.
   - Hand volume: `0.06·120000001·60000000 + 0.12·99999999.94·120000001 = 1,872,000,014,735,999.9928 mm³`.
   - Hand area: `62,400,000,536,799,999.8656 mm²`.
2. **Block 80 × 60 × 40 mm, four 1 mm top chamfers, wall `1` mm, bottom (`-Y`) open:**
   - Outer stock: `192000 - (120·1² - 4/3·1³) = 191,881.333333333333 mm³`.
   - Inner cavity ($w_i=78, h_i=59, d_i=38, b=\sqrt{2}-1$): `174876 - 116b² + (4/3)b³ = 174,856.192303553045 mm³`.
   - Hand volume: `17,025.141029780288 mm³`. Hand area: `34,289.177490060914 mm²`.
3. **Slab 1,000,000 × 1,000,000 × 10,000 mm, wall `0.05` mm, open `+Z` and `-X` (mask 18):**
   - Cavity: `999,999.95 × 999,999.90 × 9,999.95`.
   - Hand volume: `51,499,992,450.000250 mm³`. Hand area: `2,059,999,899,000.0050 mm²`.
   - (Also checked Y-up orientation `1,000,000 × 10,000 × 1,000,000`, open `+Y` and `+X`, mask 5: same hand figures.)

### Engine door (`mesh_only`, `for_command`, `new` identical on all four) & ray-sampled wall/opening check

| Case | Build | Raw volume (mm³) | Raw area (mm²) | Opening & inner wall check |
|---|---|---:|---:|---|
| 1. 120 km box | `main` | `432000020766137.938` | `14400000141600000.0` | FAIL: `+Z` and `-Z` walls missing (`d0=None, d1=None`) |
| 1. 120 km box | `trial` | `1871999658535594.750` | `62400000536800000.0` | PASS: all 3 openings clear; all 3 kept walls at `d0=0, d1=0.06` |
| 2. 4-chamfer block | `main` | `191881.333333333` | `20657.754400720` | FAIL: solid stock; bottom opening covered (`d=0, 60`); no inner wall |
| 2. 4-chamfer block | `trial` | `17025.141029780` | `34289.177490061` | PASS: bottom opening clear; all 5 kept walls at `d0=0, d1=1.0` |
| 3a. 1 km slab (Z-height) | `main` | `51583325358.667` | `2059999899000.004` | Walls present, volume tilted +83.3M mm³ (8 steps off) |
| 3a. 1 km slab (Z-height) | `trial` | `51499992451.500` | `2059999899000.006` | PASS: both openings clear; all 4 kept walls at `d0=0, d1=0.05` |
| 3b. 1 km slab (Y-height) | `main` | `51499992449.333` | `2059999899000.005` | PASS (only Z-height tilted on `main`) |
| 3b. 1 km slab (Y-height) | `trial` | `51499992450.667` | `2059999899000.006` | PASS: both openings clear; all 4 kept walls at `d0=0, d1=0.05` |

### Hidden windows (`main` vs `trial`, word-for-word Properties, all 8 windows exited 0 with `pgrep` clean)
On every case below, the first answer showed the same numbers accompanied by `(checking exact geometry: the exact body is still being built)` and settled to the final answer below:

- **Case 1 (`case1_120km.solid.unchecked`):**
  - `main` final: `"about 0.06 x 120000001 x 60000000 mm, about 430000000000000 mm3"` / `"Mass about 430000000 kg"` / `"about 14400000000000000 mm2, centre (—, 60000000, 0) (approximate)"` / `"approximate: a dimension is outside the exact size range"`
  - `trial` final: `"about 100000000 x 120000001 x 60000000 mm, about 1900000000000000 mm3"` / `"Mass about 1900000000 kg"` / `"about 62400000000000000 mm2, centre (-10000000, 60000000, 0) (approximate)"` / `"approximate: a dimension is outside the exact size range"`
- **Case 2 (`case2_chamfer4.solid.unchecked`):**
  - `main` final: `"about 80 x 60 x 40 mm, about 192000 mm3"` / `"Mass about 192 g"` / `"about 21000 mm2, centre (0, 30, 0) (approximate)"` / `"approximate: a wall of 1 mm is thicker than the part allows at [-38.6 29.0 19.0]: its inside faces would cross there"`
  - `trial` final: `"about 80 x 60 x 40 mm, about 17000 mm3"` / `"Mass about 17 g"` / `"about 34000 mm2, centre (0, 30, 0) (approximate)"` / `"approximate: a wall of 1 mm is thicker than the part allows at [-38.6 29.0 19.0]: its inside faces would cross there"`
- **Case 3a (`case3_slab1km_z.solid.unchecked`):**
  - `main` final: `"about 1000000 x 1000000 x 10000 mm, about 51580000000 mm3"` / `"Mass about 51580 kg"` / `"about 2060000000000 mm2, centre (4000, 500000, -5000) (approximate)"` / `"approximate: a dimension is outside the exact size range"`
  - `trial` final: `"about 1000000 x 1000000 x 10000 mm, about 51500000000 mm3"` / `"Mass about 51500 kg"` / `"about 2060000000000 mm2, centre (5000, 500000, -5000) (approximate)"` / `"approximate: a dimension is outside the exact size range"`
- **Case 3b (`case3_slab1km_y.solid.unchecked`):**
  - `main` and `trial` final (identical): `"about 1000000 x 10000 x 1000000 mm, about 51500000000 mm3"` / `"Mass about 51500 kg"` / `"about 2060000000000 mm2, centre (-5000, 0, 0) (approximate)"` / `"approximate: a dimension is outside the exact size range"`

---

## 2. Take-outs (each alone, restored with `git checkout --`, verified clean)

1. **A2 out** (`direct::build` disabled in `crates/engine/src/shell.rs`):
   - `solid-engine --test shell_flat`: exit `101` (`2 passed; 4 failed`). Panic lines:
     - `flat_stocks_by_wall_bevel_and_openings` (`crates/engine/tests/shell_flat/main.rs:84:39`): `cell 10 one scale=1 wall=0.5 c=0.295 open=1 The shell did not leave the requested walls and cavity. Try another thickness.`
     - `through_prisms_keep_the_whole_section_at_large_sizes` (`crates/engine/tests/shell_flat/main.rs:227:63`): `called Result::unwrap() on an Err value: BuildError { message: "The shell did not leave the requested walls and cavity. Try another thickness.", ... }`
     - `solid_stock_1390_and_partly_hollow_1139` (`crates/engine/tests/shell_flat/main.rs:53:62`): `called Result::unwrap() on an Err value: BuildError { message: "The shell did not leave the requested walls and cavity. Try another thickness.", ... }`
     - `flat_plane_controls_including_vanishing_partners` (`crates/engine/tests/shell_flat/main.rs:117:83`): `called Result::unwrap() on an Err value: BuildError { message: "The shell did not leave the requested walls and cavity. Try another thickness.", ... }`
   - `solid-model --test shell_walls`: exit `101` (`0 passed; 3 failed`). Panic lines:
     - `large_blocks_keep_both_skins` (`crates/model/tests/shell_walls.rs:76:42`): `called Result::unwrap() on an Err value: BuildError { message: "The shell did not leave the requested walls and cavity. Try another thickness.", ... }`
     - `thin_slabs_stay_parallel` (`crates/model/tests/shell_walls.rs:76:42`): same `BuildError`.
     - `four_chamfers_survive_save_and_reopen` (`crates/model/tests/shell_walls.rs:163:22`): same `BuildError`.
   - Restored cleanly (`git status --short` empty).

2. **V5 and the volume check out** (`verify::fallback` skipped in `crates/engine/src/mesh_engine.rs` and `check_volume` reverted to `material > 0. && material < stock` in `crates/engine/src/shell.rs`):
   - `solid-engine --test shell_flat`: exit `101` (`3 passed; 3 failed`). Panic lines:
     - `rounded_lip_6630_must_leave_the_cavity` (`crates/engine/tests/shell_flat/main.rs:135:5`): `assertion left == right failed: cell 6630` (`left: "The shell walls do not close. Change the thickness or choose another opening."`, `right: "The shell did not leave the requested walls and cavity. Try another thickness."`)
     - `fallback_at_a_lip_must_leave_the_cavity` (`crates/engine/tests/shell_flat/main.rs:133:9`): `cell 2170 returned a body`
     - `flat_stocks_by_wall_bevel_and_openings` (`crates/engine/tests/shell_flat/main.rs:24:9`): `cell 2170 lip scale=0.1 wall=1 c=0.7 open=1 raw volume 133.86733332197022 expected 134.61456274847714`
   - `solid-engine --lib shell::seams`: exit `101` (`7 passed; 1 failed`). Panic line:
     - `shell::seams::a_rounding_difference_from_the_stock_is_not_a_cavity` (`crates/engine/src/shell/seams.rs:231:5`): `assertion failed: check_volume(&stock, &copy).is_err()`
   - `solid-model --test shell_walls`: exit `0` (`3 passed` — expected since A2 builds them directly).
   - Restored cleanly (`git status --short` empty).

---

## 3. One step to the side

### Flat stocks of our own (`1,482` route rows across `probe_p1`, plus `probe_findings`)
- **Passed (no regression vs `main`, raw volume and area within `1e-6` of hand):**
  - L-shape (`side_L`, 48 rows, walls `0.001` to `10.5`, 1 & 2 openings, inner step pick): all match hand (`t=0.001` refused by range check; `t=9.95` right; `t=10, 10.5` refused; inner step rightly refused as non-outermost). *Exception noted below under `main` has it too: thin-arm opening `L_open_thin_arm_end_t2`.*
  - T-shape (`side_T`, 18 rows, walls `0.5` to `5.5`, 1 & 3 openings): all match hand.
  - U-shape (`side_U`, 21 rows, walls `0.5` to `5.5`, top Z, single split coplanar tip `+Y`, both split tips `+Y`): all match hand (`U_open_one_tip_t1.5` and `U_open_both_tips_t1.5` both exact).
  - Comb of 10 teeth (`side_comb10`, 15 rows, walls `0.5, 1.5, 2.95, 3.0, 3.5` including solid teeth for `t >= 3`): all match hand.
  - Block with through-slot (`side_slot`, 21 rows, walls `0.5` to `8.0`, 1 & 2 openings, inner slot face pick): all match hand (including split two-chamber cavities at `t=7.5` and `t=8.0`: `40875` and `41696 mm³`).
  - Prisms of 32, 33, and 40 sides (`side_prism`, 54 rows, 1 & 2 openings, `t=0.05, 1, 5`): raw `mesh.volume` matches hand to `0.000000` on both `main` and `trial` across all routes. *(Note: `shown_volume(0.)` adds circle facet correction on 32/33/40-gons equally on `main` and `trial`.)*
  - Right-triangle wedge (`side_wedge`, 15 rows, `t=0.5, 2, 9.95, 10, 10.5`): all match hand.
  - Box turned 30° about two axes (`side_turned30`, 45 rows, 1, 2 opp, 2 adj, 3, 5 openings, `t=0.05, 1, 5`): all match hand.
  - Union of two boxes (`side_union`, 6 rows: flush coplanar split-face union and stepped L-union): all match hand.
  - Box after Cut (`side_cut`, 6 rows: corner notch and blind pocket): all match hand.
  - Box opening combinations (`side_openings` 189 rows + `box_all_masks` 192 rows): all 63 non-empty opening masks (`0..62`) on 40×30×20 (`t=2`) build exact with `WALLS_OK`; mask 63 (all 6 open) refused on both builds; walls `0.001, 0.049` refused by range check; `0.05..9.95` exact; `10.0, 10.5` refused when filling a span.
- **Failed (Findings 1 & 2 above):**
  - Non-orthogonal re-entrant 50° V-notch chevron (`side_chevron`, 18 rows + 15 scaled rows): **Finding 1** — right on `main`, refused on `trial` (`mesh_only` at `s=1, 100`; all three routes and hidden window at `s=10000`).
  - Drafted extrusion (`draft_bare` 354 rows vs `draft_doc` 354 rows + full 14-ratio sweep): **Finding 2** — `bare` builds cleanly via A2, `doc` (`Solid::Tagged`) bypasses A2 and V5, leaving 1 wrong body (`9832.236` vs `10852.808`) and 37 refusals.
  - Mirrored 4-chamfer block (`mirror_chamfer4`): skips A2 and V5 (`Solid::Mirror` missing from `known_planar`), returns `17028.042` vs `17025.141`.

### Later features (30 documents saved by `main` with triangle Shells + later feature)
- Built and saved 30 documents on `main` (`later30/d01..d30`): 6 Fillets, 6 Chamfers, 6 Holes, 6 Cuts, 6 Patterns/Mirrors on triangle Shells (`exact=false` on `main`; 24/30 change triangle counts under A2 on `trial`, e.g. `40 -> 64`, `56 -> 80`, `46 -> 64`).
- Reopened on `trial`: **30/30 build cleanly** on all three routes (`mesh_only`, `for_command`, `new`), **0** `"is gone"` / stale-pick notices, **30/30 re-save byte-for-byte identical** to `main`'s JSON. One `0.0005` rounding-midpoint last-digit flip (`449.15` vs `449.151` for `449.150500000`; `429.201` vs `429.2` for `429.200500000`), within one step.
- *(Note on Sketch on Face: `mesh.sketch_support` returns `None` on approximate bodies (`exact=false`) on both `main` and `trial`, so named face-attached sketches are not supported on triangle-only Shells; see Probes Not Run for `(fixed)` face sketches.)*

### Exact Shells (20 Shells `exact=true` on `main`)
- 16 from `probe_p1` (`ex01..ex05, ex07, ex09, ex10, ex12..ex18, ex20`) + 4 from `probe_p2` (`ex21..ex24`) = **20/20** `exact=true` on `main` and **20/20** `exact=true` on `trial` with identical raw volume, raw area, and shown figures (0 diffs).

### Tracked parts (all 109 tracked `.solid` parts with a Shell)
- Found `109 / 1,345` tracked `.solid` files containing a Shell (`327` route evaluations).
- **`new` (final answer): 109/109 identical** (`exact`, raw volume, raw area, shown volume, shown area, errors).
- **`for_command` (first answer): 109/109 identical**.
- **`mesh_only`: 109/109 identical**.

### The sentence (`"The shell did not leave the requested walls and cavity. Try another thickness."`)
Triggered in **four** distinct ways on `trial`:
1. **Narrow bevel lip (`lip_bevel_8x6x4_c07_t1`, V5 reference check):** fallback cut returned `133.867` vs reference `134.615`. True that the cut missed the requested walls; note a valid body exists at `t = 1`, so `"Try another thickness."` is a workaround rather than a geometric impossibility.
2. **Rounded lip (`lip_round_800x600x400_r075_t05`, V5 sampled deep-point check):** sampled cavity stayed solid (`main` said `"The shell walls do not close. Change the thickness or choose another opening."`). True that the sampled build failed to leave a cavity.
3. **Drafted extrusion via `Document` (`draft_doc s1_t2_r1_n1`, `check_volume`):** `main` said `"The shell must leave a cavity and some material. Reduce its thickness."` (108 rows in `probe_p1`), while `trial` now says `"The shell did not leave the requested walls and cavity. Try another thickness."` (57 `draft_doc` rows; the 51 `draft_bare` rows now build via A2). On these cases, `t = 2 mm` on an 80×60×40 body is *not* too thick — the Boolean failed numerically — so **`trial`'s `"Try another thickness."` is truer advice than `main`'s `"Reduce its thickness."`**
4. **Non-orthogonal re-entrant chevron (`chevron50_600m` / `chevron50_topZ_t4` on `mesh_only`, V5 `1.74 * t` check):** **FALSE** — the built Shell *did* leave the exact requested walls and cavity (Finding 1).

### Cost (user + system process CPU seconds via `getrusage(RUSAGE_CHILDREN)`, single-threaded, no wall clock)

| Case | Route | `main` user / sys / total | `trial` user / sys / total |
|---|---|---:|---:|
| Comb of 40 teeth (`2,644` tris) | `for_command` | `0.0339s / 0.0111s / 0.0450s` | `0.0871s / 0.0093s / 0.0964s` |
| Comb of 40 teeth (`2,644` tris) | `mesh_only` | `0.0341s / 0.0055s / 0.0396s` | `0.0850s / 0.0065s / 0.0915s` |
| Prism of 32 sides (34 planes, `412` tris) | `for_command` | `0.0090s / 0.0047s / 0.0137s` | `0.0161s / 0.0061s / 0.0222s` |
| Prism of 32 sides (34 planes, `412` tris) | `mesh_only` | `0.0092s / 0.0045s / 0.0138s` | `0.0125s / 0.0046s / 0.0170s` |
| Prism of 30 sides (32 planes, A2 cap) | `for_command` | `0.0083s / 0.0041s / 0.0124s` | `0.0053s / 0.0029s / 0.0082s` |
| Prism of 30 sides (32 planes, A2 cap) | `mesh_only` | `0.0080s / 0.0044s / 0.0124s` | `0.0053s / 0.0030s / 0.0083s` |

---

## 4. Changelog against the build

### New entry ("Shell on flat faces") & still-open list
- **Block, bevelled block, straight extrusion, right-angled part with narrow arm:** verified on flat stocks and the three table rows (`1900000000000000`, `17000`, `51500000000` match hidden windows word-for-word).
- ***"a straight or drafted extrusion"*:** **FALSE in real Documents / the app** (Finding 2: `Solid::Tagged(DraftedExtrude)` never reaches A2 or V5).
- ***"Each selected opening must reach the cavity."***: **Misleading/incomplete** — `cells::build` enforces this (`omit != reached`), but then falls back to `wall_layers`, which builds a body whose selected opening is completely covered (`L_open_thin_arm_end_t2`: `7984 mm³`, `has_face_at_x20=true`), and V5 passes it.
- **Still-open examples checked:**
  - `shellsay1` (all 6 faces open on 40×30×20 box): refused with `"The body could not be hollowed with 2 mm walls. Try a thinner wall."` — matches changelog.
  - `shallowarc1` (40×20×10, 0.001 mm bow, `t=2`): `3392.000` (`shown=3392`) for `3392.056427` — matches changelog.
  - `cone_20_12_24_t006`: refused with `"The shell walls do not close. Change the thickness or choose another opening."` — matches changelog.
  - `shellcurve1` (800×600×400, 2 adj top fillets `r=4`, `t=2`, bottom open): builds on both routes (known still-open).
  - Narrow bevel lip (`8×6×4`, `c=0.7`, `t=1`): `main` built `133.867` (shown `100`), `trial` refuses with new sentence — matches changelog.
  - Rounded lip (`800×600×400`, `r=0.75`, `t=0.5`): `main` refused with `"The shell walls do not close..."`, `trial` refuses with new sentence — matches changelog.
  - `shellmass1` (800×600×400, 4 top fillets `r=6`, `t=2`, bottom & front open): `exact=true`, `2428736.441` for `2544886.463` — matches changelog.
  - `shelldrop1`: `demos/v0.16.sh` passes with `20030.879` — matches changelog.
  - `exactdoubt1` (20000 cube, `t=0.1`, 3 open): approximate `119999400` (`shown=119999000`) on triangles — known still-open.

### Dropped sentences from `main`'s "Thin walls with several faces open" and `shellsay1`
- *"hollows a rectangular block with any combination of faces open"*: **still true** on `trial` (`63/63` masks `0..62` exact and `WALLS_OK`; mask 63 refused).
- *"or a straight-sided prism with both ends open"*: **still true** on `trial` (`side_L`, `side_slot`, `side_prism` 32/33/40-gon, `through_prisms` — **except** Finding 1's 50° V-notch chevron at `t=4`!).
- *"walls of 0.05 and 0.057 mm refused on a 120 km block"* and *"On a Box of 100 × 120 × 60 km with three faces open, a wall of 0.05 mm is refused that way and a thicker one, 0.06 mm, builds"*: **no longer true (repaired by A2)** — on `trial`, the 100×120×60 km block now builds cleanly at `0.05`, `0.057`, and `0.06 mm` with both 3 faces open (`1560000220626944`, `1778400515588096`, `1872000014735999`) and 1 face open (`2159999831419563`, `2462399603583659`, `2591999755201195`). Dropping those sentences was right.
- **What a person should know that is no longer said / missing:**
  - The 32-plane convex cap and 36-coordinate rectilinear cap (where flat parts fall back to the cut + V5, which currently breaks on non-orthogonal re-entrant corners like Finding 1).
  - That a drafted extrusion in a saved document does not currently use the direct builder (Finding 2, until fixed).

---

## `main` has it too (apart)

- **Covered opening on a thin arm (`L_open_thin_arm_end_t2`):** L-shape with 20×40×20 vertical leg and 20×3×20 horizontal arm, `t = 2 mm`, opening at `+X` end of the 3 mm arm (`x = 20`). Both `main` and `trial` return `7984.000 mm³` (`exact=false`) on all three routes with the picked opening completely covered (`has_face_at_x20=true`) and a sealed cavity inside the vertical leg.
- **Mirrored 4-chamfer block (`mirror_chamfer4`):** `17028.042 mm³` vs hand `17025.141 mm³` on both `main` and `trial` (`Solid::Mirror` omitted from `known_planar`).
- **Drafted extrusion `s=1, t=1, r=1.2, n=2` (`finding2_draft_wrong`):** `main` also shows `9832.236 mm³` with asymmetric centre `(-4.014, 1.049, 19.096)` (on `trial`, this becomes a branch finding because A2+V5 were meant to repair drafted extrusions and only failed to engage due to `Solid::Tagged`).
- **32/33/40-gon `shown_volume(0.)` circle facet correction:** on both `main` and `trial`, raw `mesh.volume` matches hand to `0.000000`, while `shown_volume(0.)` adds circle facet correction (`10749.12` vs `10025.91` on a 32-gon).

---

## 5. Required runs on `reviewR` (`f20a2edb`, release, offline, 4 threads, one at a time)

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo test --release --offline -p solid-engine` | 0 | 495 | 0 | 0 | 555 |
| Seven guards (`cargo test --release --offline -p solid -- tests::seam:: ...`) | 0 | 44 | 0 | 0 | 137 |
| `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | 107 (298.8s CPU) |
| `tools/gate/demos.sh` (v0.4, v0.6, v0.9, v0.14, v0.16, v0.21, v0.23, v0.26, v0.28) | 0 | 9 demos | 0 | 0 | 252 |
| `cargo test --release --offline --no-fail-fast -p solid-model` | 0 | 922 | 0 | 4 | 5699 |

All 39 volume-gate bodies matched (`0 not compared`). All 9 demos printed `PASS <name>` (`demos: 9 passed, 0 did not`). `exact_profiles` passed inside the full model run (no timeout rerun needed).

---

## Probes not run

- **App's whole crate** and **the other demos** (explicitly excluded by brief).
- **`(fixed)` face sketches on triangle-only Shells:** tested `mesh.sketch_support` on 6 triangle Shells (`d31..d36`), which returns `None` on approximate bodies on both `main` and `trial`; did not construct separate `(fixed)` face-sketch documents on top of triangle Shells.
- **Interactive mouse/UI creation of Shells from scratch in a hidden window** (the hidden-window replays opened documents saved by `Document::to_json()`, selected `Shell 1`, and read Properties at first answer and at rest).
- **Peak memory measurement** and **vendor kernel tests** (no file under `vendor/` changed).

