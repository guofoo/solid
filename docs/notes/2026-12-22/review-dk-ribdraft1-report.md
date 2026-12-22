# Review DK: `ribdraft1` (`c981bf7a`), a Shell's walls on a stepped part with a leaning face: the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at its end (10:33 to 11:47, one resume at 10:41 in its own conversation), verbatim from its `report.md`. First line "Not clean": eight findings, each `main`'s too by its own probes (the ruling is in decision N-691). Its documents (`*.solid.unchecked`), probe program, hand calculation, window scripts and probe outputs are in `review-dk-ribdraft1-evidence/` beside this note. The brief it answers is `review-dk-ribdraft1-brief.md` (decision N-682).

---

Not clean

## Findings

The branch (`c981bf7a`) repairs the single-step drafted/lofted/chamfered cases held by its 600-row table, but **leaves silent wrong volumes and areas (written to `±0.001` with no warning) and false refusals inside the exact class it claims to repair** (a flat-faced part with a leaning flat face and a step). Whenever `mitres::cutter` returns `None`, `wall_layers` (`crates/engine/src/shell.rs:411-415`) silently falls back to the unfixed body-wide normal-hull erosion, and `verify::fallback` (`crates/engine/src/shell/verify.rs:53-70`) does not catch re-entrant corner flaring because flared points sit farther than `t` from the outer skin. Worse, two findings below (**F1** and **F2**) have **no topology change at all** — `mitres::cutter` rejects them on a spurious global infinite-plane test (`crates/engine/src/shell/mitres.rs:217-223`) and silently writes wrong numbers.

### F1. Two ordinary wide steps with overlapping X/Y projections silently fail `mitres::cutter` (no topology change)
- **What happens:** On an inward-drafted `80×60×40` block (`k = 0.03`) with a `20×12×12` Rib (`x ∈ [-10, 10], y ∈ [-6, 6]`) and a completely separate `12×12×12` Boss (`x ∈ [8, 20], y ∈ [-24, -12]`, 6 mm clear in Y), neither step vanishes at `t = 1, 1.5, 2 mm`. Yet `mitres::cutter` (`mitres.rs:217-223`) tests every corner against every non-incident face's infinite plane (`b * a.signum() <= EPS`). Because the Boss's `-X` plane (`x = 8`) lies 2 mm inside the Rib's `+X` corner (`x = 10`), `t >= 1` trips the check (`MITRES_MISS_EROSION`), falls back to the old erosion, and silently writes wrong figures with `±0.001` precision (and refuses `t = 2` altogether):
  - `t = 1.0` (all 3 routes): branch `16306.588 mm³` / `32893.414 mm²` (`±0.001`) vs hand `16307.988` / `32895.982` (**`dv = -1.399 mm³`, `da = -2.568 mm²`**).
  - `t = 1.5` (all 3 routes): branch `24074.419 mm³` / `32519.665 mm²` (`±0.001`) vs hand `24077.308` / `32522.999` (**`dv = -2.889 mm³`, `da = -3.334 mm²`**).
  - `t = 2.0` (all 3 routes): **refused** (`The shell did not leave the requested walls and cavity. Try another thickness.`).
- **Reachable with app commands:** Yes (`Sketch Front` → `Extrude` + `Draft` → `Sketch Top` → `Rib` → `Sketch on Face` → `Extrude` Union → `Shell`).
- **`main` (`e411f75b`):** Has it too (bit-identical): `t = 1.0` → `16306.588152085045` (`dv = -1.399427234`), `32893.413983859595` (`da = -2.568292453`); `t = 1.5` → `24074.418699249582` (`dv = -2.889329026`), `32519.665232787571` (`da = -3.333674268`); `t = 2.0` → refused (`The shell did not leave the requested walls and cavity.`). (`t = 0.5` was wrong on `main` by `-0.379 mm³` and is fixed on branch.)
- **Documents beside report:** `f1_two_steps_plane_cross_t1.solid.unchecked`, `f1_two_steps_plane_cross_t1.5.solid.unchecked`, `f1_two_steps_plane_cross_t2_refused.solid.unchecked`.

### F2. Two equal-height steps with one top open and one top closed silently fail `mitres::cutter` (no topology change)
- **What happens:** On an inward-drafted `80×60×40` block (`k = 0.03`) with two identical `16×16×12` Bosses on top (`z ∈ [40, 52]`, centred at `x = ±15`), opening the bottom and Boss 1's top while leaving Boss 2's top closed creates two coplanar `Face` entries at `z = 52` (`shift = 0` vs `shift = t`). `mitres.rs:217-219` (`if a.abs() <= EPS { if b.abs() > EPS { return None; } }`) rejects Boss 1's corners against Boss 2's closed top plane (`MITRES_MISS_EROSION`), falling back to the old erosion with no topology change:
  - `t = 0.5` (all 3 routes): **refused** (`The shell walls do not close. Change the thickness or choose another opening.`).
  - `t = 1.0` (all 3 routes): branch `16302.355 mm³` / `32940.948 mm²` (`±0.001`) vs hand `16303.988` / `32943.982` (**`dv = -1.632 mm³`, `da = -3.034 mm²`**).
  - `t = 2.0` (all 3 routes): branch `31684.457 mm³` / `32341.156 mm²` (`±0.001`) vs hand `31690.064` / `32345.841` (**`dv = -5.607 mm³`, `da = -4.685 mm²`**).
- **Reachable with app commands:** Yes (`Extrude` + `Draft`, two equal-height `Extrude` Unions, `Shell` picking bottom + one boss top).
- **`main` (`e411f75b`):** Has it too (bit-identical): `t = 0.5` → refused (`The shell walls do not close.`); `t = 1.0` → `16302.355295162284` (`dv = -1.632284157`), `32940.948272638583` (`da = -3.034003675`); `t = 2.0` → `31684.457446076918` (`dv = -5.606883366`), `32341.156221289581` (`da = -4.684635527`).
- **Documents beside report:** `f2_same_height_one_open_t0.5_refused.solid.unchecked`, `f2_same_height_one_open_t1.solid.unchecked`, `f2_same_height_one_open_t2.solid.unchecked`.

### F3. A second narrow step that vanishes elsewhere on a drafted block causes the surviving Rib to flare silently
- **What happens:** Inward-drafted `80×60×40` block (`k = 0.03`) + `20×12×12` Rib + narrow `4×8×8` Boss at `(-28, -18)`, bottom open. For `t >= 2`, the 4 mm Boss becomes solid while the `20×12` Rib stays hollow. `mitres::cutter` gives up (`MITRES_MISS_EROSION`), and the old erosion flares the surviving Rib with no warning:
  - `t = 2.0` (all 3 routes): `30886.786 mm³` / `31399.245 mm²` (`±0.001`) vs hand `30890.064` / `31385.841` (**`dv = -3.278 mm³`, `da = +13.404 mm²`**).
  - `t = 2.5` (all 3 routes): `37973.150 mm³` / `31066.013 mm²` (`±0.001`) vs hand `37977.170` / `31068.508` (**`dv = -4.020 mm³`, `da = -2.496 mm²`**).
  - `t = 3.0` (all 3 routes): `44836.269 mm³` / `30752.525 mm²` (`±0.001`) vs hand `44841.539` / `30755.001` (**`dv = -5.270 mm³`, `da = -2.476 mm²`**).
- **Reachable with app commands:** Yes.
- **`main` (`e411f75b`):** Has it too (bit-identical at `t = 2, 2.5, 3`: `dv = -3.278, -4.020, -5.270 mm³`; `t = 0.5, 1` were also wrong on `main` and are fixed on branch).
- **Documents beside report:** `f3_narrow_second_step_t2.solid.unchecked`, `f3_narrow_second_step_t2.5.solid.unchecked`, `f3_narrow_second_step_t3.solid.unchecked`.

### F4. Wall thick enough to vanish the Rib cavity (`t >= 6 mm` on 12 mm Rib, outward Draft) silently writes wrong figures or refuses
- **What happens:** Outward-drafted `80×60×40` block (`k = -0.03`) + `20×12×12` Rib, bottom open. For `t >= 6`, `mitres::cutter` returns `None` (`MITRES_MISS_EROSION`) and the old erosion runs:
  - `outward t = 6.0` (all 3 routes): `86643.763 mm³` / `30472.460 mm²` (`±0.001`) vs hand `86652.421` / `30377.261` (**`dv = -8.659 mm³`, `da = +95.199 mm²`**).
  - `outward t = 8.0` (all 3 routes): `108232.990 mm³` / `29354.240 mm²` (`±0.001`) vs hand `108233.037` / `29355.027` (**`dv = -0.047 mm³`, `da = -0.787 mm²`** — outward draft mouth straightening).
  - `outward t = 6.5, 7.0` and `inward t = 6.0`: **refused** (`The shell did not leave the requested walls and cavity. Try another thickness.`).
- **Reachable with app commands:** Yes.
- **`main` (`e411f75b`):** Has it too (bit-identical at `t = 6, 6.5, 7, 8`; `t = 5.5` was wrong on `main` by `-9.020 mm³` and is fixed on branch).
- **Documents beside report:** `f4_vanish_rib_outward_t6.solid.unchecked`, `f4_vanish_rib_outward_t8.solid.unchecked`, `f4_vanish_rib_outward_t6.5_refused.solid.unchecked`, `f4_vanish_rib_inward_t6_refused.solid.unchecked`.

### F5. Closing neck between two pockets on a drafted block with a Boss silently writes wrong figures by 10–13 mm³
- **What happens:** Inward-drafted `80×60×40` block (`k = 0.03`) + two `12×12×12` pockets separated by a 4 mm vertical neck + `20×12×12` Boss, bottom open. For `t >= 2`, the neck closes, `mitres::cutter` returns `None` (`MITRES_MISS_EROSION`), and the old erosion runs:
  - `t = 2.0` (all 3 routes): `33311.828 mm³` / `33550.183 mm²` (`±0.001`) vs hand `33322.064` / `33497.841` (**`dv = -10.236 mm³`, `da = +52.343 mm²`**).
  - `t = 2.5` (all 3 routes): `40984.072 mm³` / `33218.030 mm²` (`±0.001`) vs hand `40997.170` / `33228.508` (**`dv = -13.098 mm³`, `da = -10.479 mm²`**).
  - `t = 3.0` (all 3 routes): refused (`The body could not be hollowed with 3 mm walls. Try a thinner wall.`).
- **Reachable with app commands:** Yes.
- **`main` (`e411f75b`):** Has it too (bit-identical at `t = 2, 2.5, 3`; `t = 1` was refused on `main` and is fixed to `0` error on branch).
- **Documents beside report:** `f5_closing_neck_t2.solid.unchecked`, `f5_closing_neck_t2.5.solid.unchecked`, `f5_closing_neck_t3_refused.solid.unchecked`.

### F6. Non-supporting top bevel on a Boss vanishes, rejecting `mitres::cutter` and flaring the Boss foot on all 3 routes
- **What happens:** `80×60×40` box + `24×16×12` Boss + 1 mm Chamfer on the Boss's top edge `[12, 0, 32]`, bottom open. At `t = 2, 3`, the exact B-rep kernel fails and all 3 routes enter `wall_layers`. Because the Boss chamfer is not a global supporting plane (`!supports[i]`, `mitres.rs:118`), `redundant()` skips it, `mitres::cutter` returns `None` (`MITRES_MISS_EROSION`), and the old erosion sweeps the 45° chamfer normal across the Boss foot:
  - `t = 2.0` (all 3 routes): raw `31983.765 mm³` / `32542.765 mm²` vs hand `31992.000` / `32549.627` (**`dv = -8.235 mm³`, `da = -6.863 mm²`**; written `32000 ± 100` due to Chamfer finish uncertainty, though the built cavity mesh is physically beveled).
  - `t = 3.0` (all 3 routes): raw `46572.558 mm³` / `31886.421 mm²` vs hand `46588.000` / `31893.627` (**`dv = -15.442 mm³`, `da = -7.206 mm²`**; written `46600 ± 100`).
- **Reachable with app commands:** Yes (`Box`, `Sketch on Face` + `Extrude` Union, `Chamfer` top edge of Boss, `Shell`).
- **`main` (`e411f75b`):** Has it too (bit-identical at `t = 2, 3`; `t = 0.5, 1` `mesh_only` were also wrong on `main` by `-0.643, -2.402 mm³` and are fixed on branch).
- **Documents beside report:** `f6_boss_top_bevel_t2.solid.unchecked`, `f6_boss_top_bevel_t3.solid.unchecked`.

### F7. Threshold gap between `redundant()` and `cutter()` just below bevel disappearance (`t* - 1e-8`, `t* - 1e-9`)
- **What happens:** `80×60×40` box + 1 mm vertical Chamfer + Rib or Pocket, at `t = 1/(2 - √2) - 1e-8` and `- 1e-9`. `redundant()` (`mitres.rs:143`) keeps the bevel because `limit > -f.shift`, while `cutter()` (`mitres.rs:222`) rejects it because `b * a.signum() <= EPS (1e-8)`, falling back to erosion (`MITRES_MISS_EROSION`) which fails V5 (`The shell did not leave the requested walls and cavity.`) on `mesh_only` (`new`/`for_command` are rescued by exact B-rep, though a drafted stock without exact B-rep hits the same gap).
- **Reachable with app commands:** Narrowly (requires wall thickness within `1e-8` mm below `bevel / (2 - √2)`).
- **`main` (`e411f75b`):** Has it too (`mesh_only` refused across `m1e-3` through `m1e-9`, and `pocket_exact` wrong by `-12.000 mm³` on all 3 routes; branch fixes `m1e-3..m1e-7` and `exact..p1e-6`, leaving `m1e-8` and `m1e-9` refused on `mesh_only`).
- **Documents beside report:** `f7_bevel_threshold_rib_m1e-8_refused.solid.unchecked`, `f7_bevel_threshold_pocket_m1e-8_refused.solid.unchecked`.

### F8. Four-plane corners (pyramid tip on plinth, step flush with leaning wall) reject `mitres::cutter`
- **What happens:** `mitres.rs:192` requires every corner to be the intersection of exactly 3 planes (`try_into().ok()?`). A nonconvex `40×40×20` square pyramid on a `60×60×10` plinth (`t = 1`, `mesh_only`) and an inward-drafted block with a Boss flush at `x = 38.8` (`t = 1, 2`, all 3 routes) fall back to old erosion and are refused (`The shell did not leave the requested walls and cavity.`).
- **Reachable with app commands:** Yes.
- **`main` (`e411f75b`):** Has it too (bit-identical).
- **Documents beside report:** `f8_pyramid_plinth_t1_refused.solid.unchecked`, `f8_flush_step_t1_refused.solid.unchecked`.

## 1. Fault replay and table checks in a window

Built from an empty document purely via app commands (`Sketch Front`, `Centre Rectangle` 80 × 60, `Finish Sketch`, `Extrude` depth 40 + draft `atan(0.03)` = `1.718358001655457°`, `Sketch Top` open polyline `(-10,-40)→(-10,-52)→(10,-52)→(10,-40)` via `Line` + `Pick` U/V fields, `Finish Sketch`, `Rib` thickness 12, `Select` + `Back` + `Fit` + click bottom face, `Shell` thickness 0.5, `Save`) in hidden windows (`MAKEPAD_HIDE_WINDOWS=1`) on both worktrees:

| Build | Properties (Size & Volume) | Properties (Area & Centre) | Mass | Approx. reason |
|---|---|---|---|---|
| Branch (`c981bf7a`) | `about 80 x 60 x 52 mm, about 8007.189 mm3` | `about 32168.791 mm2, centre (0, 0, 26.634) (approximate)` | `about 8.007 g` | `this draft needs a circular sketch for an exact build` |
| `main` (`e411f75b`) | `about 80 x 60 x 52 mm, about 8006.971 mm3` | `about 32167.946 mm2, centre (0, 0, 26.633) (approximate)` | `about 8.007 g` | `this draft needs a circular sketch for an exact build` |
| Independent hand (`hand_calc.py`, 50-digit Decimal) | `8007.189423063575 mm³` (`8007.189`) | `32168.790964588711 mm²` (`32168.791`) | — | — |

Three chosen rows from different stocks of `steps.rs`, checked against independent 50-digit Decimal arithmetic (`hand_calc.py`), on all 3 engine routes and in hidden windows:

| Row | Independent Hand (V mm³ / A mm²) | Branch window Properties | `main` window Properties | Branch engine (raw V / A) |
|---|---|---|---|---|
| Row A: Outward Draft + Boss 24×16×12, `t=2`, 2 open | `32541.896163295606` / `33230.633122572529` | `about 32541.896 mm3`, `about 33230.633 mm2` | `about 32538.158 mm3`, `about 33227.118 mm2` (wrong by `-3.738 mm³`, `-3.515 mm²`) | `32541.896163295645` / `33230.633122572537` (`dv=+0`, `da=+0`) |
| Row B: Loft 80×60→72×54 + Pocket 24×16×12, `t=1`, 1 open | `15176.116525481828` / `30632.939617532642` | `volume 15176.117 mm3`, `area 30632.94 mm2` (exact) | `volume 15176.117 mm3`, `area 30632.94 mm2` (exact) | exact `15176.116525481688` / `30632.939617532647`; mesh `15176.116525481810` / `30632.939617532644` |
| Row C: FineChamfer(1) + RibYZ 12×20×12, `t=2`, 2 open | `31340.000000000000` / `31991.568542494924` | `about 31300 mm3`, `about 32000 mm2` (`±100`/`±1000`) | `about 31300 mm3`, `about 32000 mm2` (`±100`/`±1000`) | `31340.000000000004` / `31991.568542494930` (`dv=+0`, `da=+0`) |

## 2. Repair take-out

- With the call to `mitres::cutter` in `crates/engine/src/shell.rs:411-413` commented out:
  - `cargo test --release --offline -p solid-model --test shell_documents -- step_walls_meet_the_shoulder_at_their_own_planes` exited `101` (0 passed, 1 failed, 13 s).
  - Panic line:
    `thread 'steps::step_walls_meet_the_shoulder_at_their_own_planes' panicked at crates/model/tests/shell_documents/../../../engine/tests/shell_flat/table.rs:30:9:`
    `Inward RibXZ wall=0.05 both=false route=0 raw volume 811.3472687921268 expected 811.3495857587259`
- Restored via `git checkout -- crates/engine/src/shell.rs` (`git status --short` empty) and re-run: exited `0` (1 passed, 0 failed, 15 s).

## 3. Where the old erosion still runs

Path attribution (`MITRES_HIT` vs `MITRES_MISS_EROSION`) was confirmed directly by an instrumented run of `wall_layers` (`REVIEW_TRACE_MITRES=1`, later reverted and `git status --short` verified empty) and cross-checked against `main` (`e411f75b`) raw figures (bit-identical whenever `mitres::cutter` returned `None`).

| Case | Path on branch | Branch (all 3 routes unless noted) | Hand (V / A) | Error (`dv` / `da`) | `main` (`e411f75b`) |
|---|---|---|---|---|---|
| `3a` Inward Draft + RibXZ `t=5.5` | `MITRES_HIT` | `75668.301` / `29052.843` (`±0.001`) | `75668.301` / `29052.843` | `0` / `0` | WRONG (`-8.996` / `+0.216`) |
| `3a` Inward Draft + RibXZ `t=6.0` | `MITRES_MISS_EROSION` | REFUSED (`The shell did not leave...`) | `81242.548` / `28571.630` | refused | REFUSED (same) |
| `3a` Inward Draft + RibXZ `t=6.5, 7, 8` | `MITRES_MISS_EROSION` | `86560.222`, `91687.582`, `101427.672` (`±0.001`) | match | `0` / `0` | OK (same) |
| `3a` Outward Draft + RibXZ `t=5.5` | `MITRES_HIT` | `80682.038` / `30883.284` (`±0.001`) | `80682.038` / `30883.284` | `0` / `0` | WRONG (`-9.020` / `-0.376`) |
| `3a` Outward Draft + RibXZ `t=6.0` | `MITRES_MISS_EROSION` | **WRONG** `86643.763` / `30472.460` (`±0.001`, no word) | `86652.421` / `30377.261` | **`-8.659` / `+95.199`** | WRONG (bit-identical) |
| `3a` Outward Draft + RibXZ `t=6.5, 7` | `MITRES_MISS_EROSION` | REFUSED (`The shell did not leave...`) | valid cavity | refused | REFUSED (same) |
| `3a` Outward Draft + RibXZ `t=8.0` | `MITRES_MISS_EROSION` | **WRONG** `108232.990` / `29354.240` (`±0.001`, no word) | `108233.037` / `29355.027` | **`-0.047` / `-0.787`** | WRONG (bit-identical) |
| `3b1` Narrow 2nd step (`4×8×8`) `t=0.5, 1` | `MITRES_HIT` | `8095.189`, `15939.988` (`±0.001`) | match | `0` / `0` | WRONG (`-0.291`, `-1.050`) |
| `3b1` Narrow 2nd step (`4×8×8`) `t=2.0` | `MITRES_MISS_EROSION` | **WRONG** `30886.786` / `31399.245` (`±0.001`, no word) | `30890.064` / `31385.841` | **`-3.278` / `+13.404`** | WRONG (bit-identical) |
| `3b1` Narrow 2nd step (`4×8×8`) `t=2.5` | `MITRES_MISS_EROSION` | **WRONG** `37973.150` / `31066.013` (`±0.001`, no word) | `37977.170` / `31068.508` | **`-4.020` / `-2.496`** | WRONG (bit-identical) |
| `3b1` Narrow 2nd step (`4×8×8`) `t=3.0` | `MITRES_MISS_EROSION` | **WRONG** `44836.269` / `30752.525` (`±0.001`, no word) | `44841.539` / `30755.001` | **`-5.270` / `-2.476`** | WRONG (bit-identical) |
| `3b2` Two wide steps (`12×12×12`) `t=0.5` | `MITRES_HIT` | `8283.189` / `33272.791` (`±0.001`) | `8283.189` / `33272.791` | `0` / `0` | WRONG (`-0.379` / `-1.457`) |
| `3b2` Two wide steps (`12×12×12`) `t=1.0` | `MITRES_MISS_EROSION` | **WRONG** `16306.588` / `32893.414` (`±0.001`, no word) | `16307.988` / `32895.982` | **`-1.399` / `-2.568`** | WRONG (bit-identical) |
| `3b2` Two wide steps (`12×12×12`) `t=1.5` | `MITRES_MISS_EROSION` | **WRONG** `24074.419` / `32519.665` (`±0.001`, no word) | `24077.308` / `32522.999` | **`-2.889` / `-3.334`** | WRONG (bit-identical) |
| `3b2` Two wide steps (`12×12×12`) `t=2.0` | `MITRES_MISS_EROSION` | REFUSED (`The shell did not leave...`) | valid cavity | refused | REFUSED (same) |
| `3b3` Two equal-height Bosses, 1 open `t=0.5` | `MITRES_MISS_EROSION` | REFUSED (`The shell walls do not close.`) | valid cavity | refused | REFUSED (same) |
| `3b3` Two equal-height Bosses, 1 open `t=1.0` | `MITRES_MISS_EROSION` | **WRONG** `16302.355` / `32940.948` (`±0.001`, no word) | `16303.988` / `32943.982` | **`-1.632` / `-3.034`** | WRONG (bit-identical) |
| `3b3` Two equal-height Bosses, 1 open `t=2.0` | `MITRES_MISS_EROSION` | **WRONG** `31684.457` / `32341.156` (`±0.001`, no word) | `31690.064` / `32345.841` | **`-5.607` / `-4.685`** | WRONG (bit-identical) |
| `3c` Closing neck (4 mm between 2 pockets) `t=1.0` | `MITRES_HIT` | `17027.988` / `34335.982` (`±0.001`) | `17027.988` / `34335.982` | `0` / `0` | REFUSED |
| `3c` Closing neck `t=2.0` | `MITRES_MISS_EROSION` | **WRONG** `33311.828` / `33550.183` (`±0.001`, no word) | `33322.064` / `33497.841` | **`-10.236` / `+52.343`** | WRONG (bit-identical) |
| `3c` Closing neck `t=2.5` | `MITRES_MISS_EROSION` | **WRONG** `40984.072` / `33218.030` (`±0.001`, no word) | `40997.170` / `33228.508` | **`-13.098` / `-10.479`** | WRONG (bit-identical) |
| `3c` Closing neck `t=3.0` | `MITRES_MISS_EROSION` | REFUSED (`The body could not be hollowed...`) | valid cavity | refused | REFUSED (same) |
| `3d1` 1 mm Chamfer + Rib/Pocket `t* - 1e-3..1e-7` | `MITRES_HIT` | `OK` (all 3 routes) | match | `0` (mesh) | `mesh` REFUSED |
| `3d1` 1 mm Chamfer + Rib/Pocket `t* - 1e-8, 1e-9` | `MITRES_MISS_EROSION` | `new`/`cmd` `OK` (exact); **`mesh` REFUSED** | match | refused (`mesh`) | `mesh` REFUSED |
| `3d1` 1 mm Chamfer + Rib/Pocket `t*` (`exact`) | `MITRES_HIT` | `OK` (`tri`, all 3 routes) | match | `0` / `0` | Pocket **WRONG** (`-12.000` / `-14.059`, all 3 routes) |
| `3d3` Non-supporting 1 mm top bevel on Boss `t=0.5, 1` | `MITRES_HIT` | `OK` (all 3 routes) | match | `0` / `0` | `mesh` WRONG (`-0.643`, `-2.402`) |
| `3d3` Non-supporting 1 mm top bevel on Boss `t=2.0` | `MITRES_MISS_EROSION` | **WRONG** raw `31983.765` / `32542.765` (`±100`) | `31992.000` / `32549.627` | **`-8.235` / `-6.863`** | WRONG (bit-identical) |
| `3d3` Non-supporting 1 mm top bevel on Boss `t=3.0` | `MITRES_MISS_EROSION` | **WRONG** raw `46572.558` / `31886.421` (`±100`) | `46588.000` / `31893.627` | **`-15.442` / `-7.206`** | WRONG (bit-identical) |

## 4. A second Shell

`mitres::cutter` returns before `nested` (`crates/engine/src/shell.rs:411-413`), because `mitres::cutter` constructs one closed cavity mesh (`closed(&out)` checked at `mitres.rs:245`) rather than subtracting overlapping per-triangle sweep hulls, and when `mitres::cutter` returns `None`, the fallback erosion still reads `nested` and retries in reverse order.

| Case | Path on branch | Branch (all 3 routes) | Hand (V / A) | `main` (`e411f75b`) |
|---|---|---|---|---|
| `4a` Inward Draft + RibXZ + Shell1(`5`) → Shell2(`0.5`, bot rim) | `MITRES_HIT nested=true` | `OK` `14009.746` / `56301.033` (`dv=0`, `da=0`, `<0.2 s`) | `14009.746` / `56301.033` | Did not finish in >90 s on 1 `mesh_only` call (hundreds of eroded triangles in Shell 1) |
| `4a` Inward Draft + RibXZ + Shell1(`5`) → Shell2(`1.0`, bot rim) | `MITRES_HIT nested=true` | `OK` `27996.183` / `56520.351` (`dv=0`, `da=0`) | `27996.183` / `56520.351` | Not run (`4a` `t2=0.5` stalled >90 s) |
| `4a` Inward Draft + RibXZ + Shell1(`5`) → Shell2(`2.0`, bot rim) | `MITRES_HIT nested=true` | `OK` `55922.440` / `56993.950` (`dv=0`, `da=0`) | `55922.440` / `56993.950` | Not run (same) |
| `4a` Inward Draft + RibXZ + Shell1(`5`) → Shell2(`2.5, 3.0`, bot rim) | `MITRES_MISS_EROSION nested=true` | REFUSED (`The body could not be hollowed...`) | walls fill `5 mm` | Not run (same) |
| `4a` Inward Draft + RibXZ + Shell1(`5`) → Shell2(`1.0`, Rib top open) | `MITRES_HIT nested=true` | `OK` `28596.146` / `57256.303` (`dv=-4.7e-11`, `da=-1.7e-11`) | `28596.146451` / `57256.302503` | Not run (same) |
| `4b` Box + Shell1(`6`) → Shell2(`0.5, 1, 2`, bot rim) | `direct::cells` / `exact` | `OK` `13559`, `27088`, `54080` (`dv=0`, `da=0`) | exact | Bit-identical (`OK`) |
| `4b` Box + Shell1(`6`) → Shell2(`3.0`, bot rim) | `MITRES_MISS_EROSION nested=true` | REFUSED (`The body could not be hollowed...`) | walls fill `6 mm` | Bit-identical (REFUSED) |
| `4b` Box + RibXZ + Shell1(`5`) → Shell2(`1.0`, bot rim) | `direct::cells` / `exact` | `OK` `28904.000` / `58336.000` (`dv=0`, `da=0`) | `28904` / `58336` | Bit-identical (`OK`) |
| `4b` Box + RibXZ + Shell1(`6`) → Shell2(`0.5, 1, 2`, bot rim) | `direct::cells` | `OK` `13931`, `27808`, `55424` (`dv=0`) | exact | Bit-identical (`OK`) |
| `4b` Box + RibXZ + Shell1(`6`) → Shell2(`3.0`, bot rim) | `MITRES_MISS_EROSION nested=true` | REFUSED (`The body could not be hollowed...`) | walls fill `6 mm` | Bit-identical (REFUSED) |

## 5. Nothing that was right moves

- `solid-engine` `shell_flat`: 8 passed, 0 failed (28 s).
- `solid-model` `shell_documents` and `shell_walls`: 11 + 3 passed, 0 failed (23 s).
- `solid-model` `every_tracked_part_round_trips`: 1 passed, 0 failed (19 s).
- `tools/gate/volumes.sh`: `volumes: 39 bodies compared, 0 not compared, all as recorded` (72 s wall, 241.5 s CPU).
- **20 ordinary flat-faced Shells on both worktrees (`g5`, 60 route-rows = 20 parts × 3 routes `new`, `for_command`, `mesh_only`)**:
  - 58 of 60 route-rows (18 of 20 parts across all 3 routes, plus `new`/`for_command` of parts 18 and 20) are **bit-identical** to 12 decimal places in raw volume and raw area between branch and `main`.
  - The 2 route-rows that changed on `mesh_only` both improved:
    - `18_cham_pocket` (`80×60×36` box + 4 mm vertical chamfer + `30×20×12` pocket, `t=2`, 1 open): `main` `mesh_only` was wrong (`30519.529004` / `31074.842713`, off by `-16.471 mm³` from exact `30536.000` / `31091.314`); branch `mesh_only` matches exact (`30536.000000` / `31091.313708`).
    - `20_cham_boss_2open` (`80×60×36` box + 3 mm vertical chamfer + `24×18×10` boss, `t=1.5`, 2 open): `main` `mesh_only` `21992.624999999811` / `29848.863961030671`, branch `mesh_only` `21992.624999999967` / `29848.863961030675` (`+1.56e-10 mm³` closer to exact `21992.625`).
  - Nothing that was right moved.

| Part | Branch `new`/`cmd` raw V / A | Branch `mesh` raw V / A | `main` vs Branch |
|---|---|---|---|
| `01_box_1open` | `10438.500000000000` / `14188.000000000000` | `10438.500000000000` / `14188.000000000000` | same (all 3 routes bit-identical) |
| `02_box_2open` | `19600.000000000015` / `21168.000000000000` | `19600.000000000000` / `21168.000000000000` | same (all 3 routes bit-identical) |
| `03_box_3open` | `13347.000000000000` / `9600.000000000000` | `13347.000000000000` / `9600.000000000000` | same (all 3 routes bit-identical) |
| `04_box_1cham` | `18391.882250993905` / `24836.737590053242` | `18391.882250993924` / `24836.737590053232` | same (all 3 routes bit-identical) |
| `05_box_2cham` | `16042.010101267741` / `16958.696392768779` | `16042.010101267790` / `16958.696392768787` | same (all 3 routes bit-identical) |
| `06_box_4cham` | `18229.265368539585` / `24618.201876678548` | `18229.265368539600` / `24618.201876678580` | same (all 3 routes bit-identical) |
| `07_L_1open` | `15471.999999999985` / `15911.999999999998` | `15472.000000000000` / `15912.000000000000` | same (all 3 routes bit-identical) |
| `08_L_2open` | `18720.000000000000` / `13727.999999999998` | `18720.000000000000` / `13728.000000000000` | same (all 3 routes bit-identical) |
| `09_L_cham` | `11806.417370208532` / `16070.132467631853` | `11806.417370208546` / `16070.132467631853` | same (all 3 routes bit-identical) |
| `10_T_1open` | `15527.999999999975` / `16007.999999999998` | `15528.000000000000` / `16008.000000000000` | same (all 3 routes bit-identical) |
| `11_T_2open` | `16100.000000000065` / `14030.000000000004` | `16100.000000000000` / `14030.000000000000` | same (all 3 routes bit-identical) |
| `12_T_cham` | `11860.160010895674` / `16171.789321881346` | `11860.160010895672` / `16171.789321881348` | same (all 3 routes bit-identical) |
| `13_hex_1open` | `17737.307336920130` / `18157.307336920199` | `17737.307336920185` / `18157.307336920210` | same (all 3 routes bit-identical) |
| `14_hex_2open` | `17964.692563912820` / `13174.107880202726` | `17964.692563912791` / `13174.107880202722` | same (all 3 routes bit-identical) |
| `15_hex_cham` | `13510.198723167872` / `18327.902145134427` | `13491.777468968656` / `18302.830853925618` | same (all 3 routes bit-identical) |
| `16_box_pocket` | `30688.000000000015` / `31248.000000000000` | `30688.000000000000` / `31248.000000000000` | same (all 3 routes bit-identical) |
| `17_box_pocket_2open` | `16621.500000000000` / `23110.000000000000` | `16621.500000000000` / `23110.000000000000` | same (all 3 routes bit-identical) |
| `18_cham_pocket` | `30536.000000000044` / `31091.313708498987` | `30536.000000000029` / `31091.313708498983` | `new`/`cmd` same; `mesh` `main`=`30519.529003842908`/`31074.842712514099` (fixed) |
| `19_box_boss` | `29616.000000000051` / `30176.000000000000` | `29616.000000000000` / `30176.000000000000` | same (all 3 routes bit-identical) |
| `20_cham_boss_2open` | `21992.624999999935` / `29848.863961030678` | `21992.624999999967` / `29848.863961030675` | `new`/`cmd` same; `mesh` `main`=`21992.624999999811`/`29848.863961030671` (`+1.56e-10`) |

## 6. One step to the side

| Probe | Branch (`new` / `cmd` / `mesh`) | `main` (`mesh`) | Verdict |
|---|---|---|---|
| **6a. Draft on a hexagon** (`R=40, h=40, k=±0.03`, alone and + `20×12×12` Boss, `t=0.5, 1, 2`) | All 24 rows `OK` (`dv=0`, `da=0`, `tri`) | Alone `OK`; with Boss ALL 6 `WRONG` (`dv = -0.138` to `-1.864 mm³`, `da = -0.538` to `-1.699 mm²`) | Right on branch; fixed vs `main` |
| **6b. Non-similar rectangular Loft** (`80×60 → 56×54`, alone, + Boss, + Rib, `t=0.5, 1, 2`) | `new`/`cmd`: ALL 14 rows `OK` (`exact`, `dv=0`, `da=0`). `mesh`: `tri` sampled (`dv = -44.7` to `-71.2 mm³`, written `±1000`/`±10000` covers exact) because `matched_rings` blends non-similar rectangles by perimeter arc length, making sides non-planar | `mesh`: bit-identical to branch | Exact routes right; `mesh` route honest approximate (`±1000`/`±10000`) due to pre-existing arc-length loft triangulation |
| **6c. Step whose wall meets leaning wall exactly** (Inward Draft + Boss/Rib flush at `x=38.8`, `t=0.5, 1, 2`) | `flush_edge`: `t=0.5` built `8088.518` (`±100`, pre-existing Union stock `190142.405 ± 100` vs `190156.8`); `t=1, 2` refused (`The shell did not leave the requested walls and cavity.`). `rib_flush`: `t=0.5, 1` built (`±100`, stock `192375.363 ± 100`) | Bit-identical on all 5 rows (`mesh`) | 4-plane corners at flush edge reject `mitres::cutter` and fall back to erosion (and coplanar-edge Union stock itself already drops a sliver) |
| **6d. Four planes at one corner (square pyramid tip)** (`40×40×20` pyramid alone & on `60×60×10` plinth, `t=1, 2`) | Convex alone (`t=1, 2`): all 6 `OK` (`exact`/`tri`, `dv=0`). Plinth (`t=1, 2`): `new`/`cmd` `OK` (`exact`, `dv=0`); `mesh` `t=1` **REFUSED** (`The shell did not leave the requested walls and cavity.`), `t=2` `OK` (`tri`, `dv=0`) | Bit-identical (`mesh`: convex `OK`, plinth `t=1` refused, `t=2` `OK`) | Convex handled by `direct::convex`; nonconvex 4-plane apex rejects `mitres::cutter` (`mitres.rs:192`) and falls back to erosion (refused at `t=1` on `mesh`) |
| **6e. Stock with a through pocket** (Inward Draft + `20×12` through cut, `t=0.5, 1, 2`, 1 & 2 open) | All 12 rows `OK` (`dv=0`, `da=0`, `tri`) | `t=0.5, 1, 2` 1-open `OK`; `t=1` 2-open `WRONG` (`dv=-0.001`, `da=-0.120 mm²`) | Right on branch; fixed 2-open vs `main` |
| **6f. Opening on a leaning face / on step's own side** (Inward Draft + RibXZ; Outward Draft + flush Boss) | Leaning `+X` face (`t=0.5, 1, 2`): all 9 rows `OK` (`dv=0`, `da=0`). Interior Rib `+X` side: refused in true words (`Only the outermost face can be opened. The picked plane is at 10.000 mm and the outermost is at 40.000 mm along its normal.`). Outward flush Boss `+X` side (`x=41.2`): `t=0.5` refused, `t=1` built via erosion (`MITRES_MISS_EROSION`) | Leaning `+X` face ALL 3 `WRONG` (`dv = -0.218, -0.816, -2.803 mm³`); interior Rib side same true refusal; outward flush side identical | Leaning opening right & fixed; interior step side refused in true words; outward flush side falls back to erosion (4-plane corner) |
| **6g. Placed 10 m & 1 km off, and mirrored** (Inward Draft + RibXZ + Shell 0.5) | `10m_x`: `OK` (`dv=-1e-9`). `1km_x`: `OK` (`dv=+4.5e-7`). `1km_xyz`: `OK` (`dv=+9.1e-7`). Mirrored `yz_0`, `yz_50`, `xy_0`: all 9 `OK` (`dv=0`, `da=0`) | All 3 far placements `REFUSED`; `mirror_xy_0` `REFUSED`; `mirror_yz_0/50` `WRONG` (`-0.218 mm³`) | All 18 rows right on branch; major improvement over `main` |
| **6h. 0.05 mm wall on a 2 m long part** (`2000×60×40` + Rib & `2000×1500×1000` + Boss, drafted `k=0.03`) | `2000×60×40`: `OK` (`dv=+1e-9`, `14014.940 ± 0.01`). `2000×1500×1000`: `OK` (`dv=-4.5e-8`, `507805 ± 1`) | `2000×60×40` `REFUSED`; `2000×1500×1000` `WRONG` (`dv=+0.400`, `da=-2.326 mm²`) | Both right on branch; fixed vs `main` |

## 7. Stopping

Tested `Engine::build_cancellable` across EVERY SINGLE `stop()` checkpoint (`k = 1..=N`, where `stop` returns `true` on the `k`-th call) for two representative bodies that exercise `mitres::planes`, `mitres::redundant`, `mitres::cutter`, and `mitres::check_edges`:

| Case | Route | Checkpoints (`N`) | Cancelled (`"Build cancelled."`) | Wrong `Ok` bodies | Other errors |
|---|---|---:|---:|---:|---:|
| Inward Draft + RibXZ + Shell 0.5 | `mesh_only` | 204 | 204 | 0 | 0 |
| Inward Draft + RibXZ + Shell 0.5 | `new` | 215 | 215 | 0 | 0 |
| FineChamfer(1) + Pocket + Shell 2.0 | `mesh_only` | 266 | 266 | 0 | 0 |
| FineChamfer(1) + Pocket + Shell 2.0 | `new` | 306 | 306 | 0 | 0 |

Every one of 991 checkpoints returned `Err(BuildError { message: "Build cancelled." })` with no wrong body and no hang.

## 8. The app

Before each app test run, `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'` reported `0` running instances. All three runs were executed with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- ...`:

| Module / Filter set | Start (PST) | Exit | Counts | Seconds |
|---|---|---:|---|---:|
| `mass_properties::` | 2026-12-22 11:21:58 | 0 | 39 passed, 0 failed, 0 ignored (1645 filtered out) | 830 (793.58 s test) |
| `export::` | 2026-12-22 11:36:41 | 0 | 26 passed, 0 failed, 0 ignored (1658 filtered out) | 71 (70.59 s test) |
| All 25 filters of `notes/app-source-guards.txt` | 2026-12-22 11:38:44 | 0 | 136 passed, 0 failed, 0 ignored (1548 filtered out) | 356 (356.01 s test) |

All 201 app tests across `mass_properties::`, `export::`, and the 25 source-guard filters passed with 0 failures.

## Runs

| Start (PST) | Command / Check | Exit | Counts | Seconds |
|---|---|---:|---|---:|
| 2026-12-22 10:36:48 | `cargo test --release --offline -p solid-engine --test shell_flat` (branch) | 0 | 8 passed, 0 failed | 28 |
| 2026-12-22 10:37:52 | `cargo test --release --offline -p solid-model --test shell_documents --test shell_walls` (branch) | 0 | 11 + 3 passed, 0 failed | 23 |
| 2026-12-22 10:41:52 | `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips` (branch, all binaries) | 0 | 1 passed, 0 failed | 186 |
| 2026-12-22 10:45:41 | `tools/gate/volumes.sh` (branch) | 0 | 39 bodies compared, 0 not compared, all as recorded | 72 |
| 2026-12-22 10:49:41 | `cargo test --release --offline -p solid-model --test sketch_file_roundtrip -- every_tracked_part_round_trips` (branch) | 0 | 1 passed, 0 failed | 19 |
| 2026-12-22 10:50:28 | `cargo build --release --offline -p solid` (branch) | 0 | 1 bin | 12 |
| 2026-12-22 10:51:19 | `cargo build --release --offline --manifest-path .../reviewSm/Cargo.toml -p solid` (main) | 0 | 1 bin | 33 |
| 2026-12-22 10:58:10 | `python3 window_replay.py both` (fault replay in hidden windows on branch & main) | 0 | 2 windows | 18 |
| 2026-12-22 10:58:54 | `cargo test --release --offline -p solid-model --test review_dk_probe` (branch: g1, g3, g4, g5, g6, g7) | 0 | 1 passed (380+ rows, 991 stop checkpoints) | 274 |
| 2026-12-22 11:05:00 | `python3 window_rows.py` (Rows A–C in hidden windows on branch & main) | 0 | 6 windows | 8 |
| 2026-12-22 11:05:42 | Take-out: `cargo test --release --offline -p solid-model --test shell_documents -- step_walls_meet_the_shoulder_at_their_own_planes` | 101 | 0 passed, 1 failed | 13 |
| 2026-12-22 11:06:58 | `REVIEW_TRACE_MITRES=1 PROBE_ONLY=g_extra` (branch) | 0 | 1 passed | 13 |
| 2026-12-22 11:08:35 | `REVIEW_TRACE_MITRES=1 PROBE_ONLY=g3` (branch) | 0 | 1 passed | 62 |
| 2026-12-22 11:09:40 | `REVIEW_TRACE_MITRES=1 PROBE_ONLY=g4` (branch) | 0 | 1 passed | 3 |
| 2026-12-22 11:10:52 | Restored: `cargo test --release --offline -p solid-model --test shell_documents -- step_walls_meet_the_shoulder_at_their_own_planes` | 0 | 1 passed, 0 failed | 15 |
| 2026-12-22 11:11:57 | `cargo build --release --offline --manifest-path .../probe_main/Cargo.toml` (main probe binary) | 0 | 1 bin | 200 |
| 2026-12-22 11:15:20 | `probe_main` `g3` (`main` `e411f75b`, ended 11:16:50) | 0 | 156 rows | 90 |
| 2026-12-22 11:18:10 | `probe_main` `g3, g5, g1, g_extra, g4b` (`main` `e411f75b`, ended 11:19:12) | 0 | 288 rows | 62 |
| 2026-12-22 11:19:15 | `probe_main` `g6` `mesh_only` (`main` `e411f75b`, ended 11:20:03) | 0 | 49 rows | 48 |
| 2026-12-22 11:20:35 | `probe_main` `g4a` (`main` `e411f75b`, cancelled after >90 s on 1st `mesh_only` call) | — | 0 completed (stalled in old erosion) | >90 |
| 2026-12-22 11:21:58 | `cargo test --release --offline -p solid --bin solid -- mass_properties::` (branch) | 0 | 39 passed, 0 failed | 830 |
| 2026-12-22 11:36:41 | `cargo test --release --offline -p solid --bin solid -- export::` (branch) | 0 | 26 passed, 0 failed | 71 |
| 2026-12-22 11:38:44 | `cargo test --release --offline -p solid --bin solid --` (25 filters of `notes/app-source-guards.txt`, branch) | 0 | 136 passed, 0 failed | 356 |

## Windows opened

| Label | Worktree | PID | File | How ended | Exit |
|---|---|---|---|---|---:|
| `fault_branch` (trial 1, field key discovery) | `reviewRm` | 46728 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_branch` (trial 2, node key discovery) | `reviewRm` | 46866 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_branch` (trial 3, trees key discovery) | `reviewRm` | 46991 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_branch` (trial 4, zoomed sketch coords) | `reviewRm` | 47098 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_main` (trial 4, zoomed sketch coords) | `reviewSm` | 47214 | `fault_main.solid` | `solid-remote quit` | 0 |
| `fault_branch` (trial 5, sketch_size index) | `reviewRm` | 47482 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_main` (trial 5, sketch_size index) | `reviewSm` | 47663 | `fault_main.solid` | `solid-remote quit` | 0 |
| `fault_branch` (trial 6, auto H/V timeout) | `reviewRm` | 48113 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_branch` (final exact replay) | `reviewRm` | 52003 | `fault_branch.solid` | `solid-remote quit` | 0 |
| `fault_main` (final exact replay) | `reviewSm` | 52649 | `fault_main.solid` | `solid-remote quit` | 0 |
| `rowA_branch` | `reviewRm` | 56735 | `rowA_branch.solid` | `solid-remote quit` | 0 |
| `rowB_branch` | `reviewRm` | 56746 | `rowB_branch.solid` | `solid-remote quit` | 0 |
| `rowC_branch` | `reviewRm` | 56762 | `rowC_branch.solid` | `solid-remote quit` | 0 |
| `rowA_main` | `reviewSm` | 56773 | `rowA_main.solid` | `solid-remote quit` | 0 |
| `rowB_main` | `reviewSm` | 56786 | `rowB_main.solid` | `solid-remote quit` | 0 |
| `rowC_main` | `reviewSm` | 56807 | `rowC_main.solid` | `solid-remote quit` | 0 |

## Probes not run

- **`4a` (`nested_draft_rib`) on `main` (`e411f75b`):** Stopped after >90 s on the very first `mesh_only` call (`Shell 1` at `t1 = 5` on `main` runs the old erosion and produces a dense mesh with many triangles, making `Shell 2` at `t2 = 0.5` blow up in the old per-triangle erosion loop). On the branch, all 18 route-rows of `4a` finished in `< 3 s` total and matched hand figures to 12 digits.
- **`4b_nested_hex_boss`:** The probe's pick point `[32, 0, 0]` missed the hexagonal bottom rim (inner vertex at `r = 34.23`); Item 4 is already covered by `4a` (drafted block + Rib) and `4b` (box alone and box + Rib across 4 thicknesses).
- **`g6` `new` and `for_command` routes on `main`:** On `main`, `g6` was run on `mesh_only` (the path the branch touches; exact B-rep code is untouched by `e411f75b..c981bf7a`). On the branch, all three routes (`new`, `for_command`, `mesh_only`) were run on every `g6` probe.
- **Full `solid-engine` crate suite and `demos/*.sh`:** Not requested by the brief; ran `shell_flat`, `shell_documents`, `shell_walls`, `every_tracked_part_round_trips`, `tools/gate/volumes.sh`, and Item 8's app test suites (`mass_properties::`, `export::`, and all 25 filters of `notes/app-source-guards.txt`).

## Worktree status and processes

- `git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm` (`c981bf7a`): empty (clean).
- `git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewSm` (`e411f75b`): empty (clean).
- Nothing of mine is still running (`manage_task list`: no background tasks; `ps` confirms zero `solid`, `probe_main`, or probe Python processes).
