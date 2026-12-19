# shellexact1, stage 2: the agy engineer's hand-back (head `7f9ee8b8`)

Handed back on 2026-12-18 at 22:21; saved here at 22:23. The engineer's report, kept as it came. Its logs and tables are in `shellexact1-stage2-evidence/` beside this note.

---

# shellexact1, stage 2: hand-back report

- Branch: `shellexact1` (HEAD `7f9ee8b8`)
- Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`
- Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/`
- Stage 2 started (`date`): `Fri Dec 18 17:06:01 PST 2026`
- Stage 2 finished (`date`): `Fri Dec 18 22:19:10 PST 2026`

## Refused tool writes during earlier runs

As requested:
1. At ~18:13 PST, `edit_file` on `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/hand_tables.py` was refused by the tool's permission check (before the report folder was added to the workspace).
2. At ~18:19 PST, `write_file` overwriting `/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/progress.md` was refused for the same reason.
Both resolved once the report folder was added to the workspace in the third run.

---

## 1. Measurement (a): what Part (1) moves (and promotion failure count)

Full table saved at `measure-a.tsv` (23 engine Loft/operation cases + 6 tracked `.solid` Loft bodies, built on commit `b509c165` with promotion OFF vs ON).

### Summary of results

- **Zero stop conditions met**: no exact body became approximate or refused; no tracked `.solid` volume moved; no Fillet or Chamfer test on a Loft failed.
- **Promotion failure count across the corpus**: **0 failures** out of **76 faces checked** across all bare exact Lofts and tracked `.solid` Loft bodies (31 engine bare-Loft faces with 12 planar B-spline walls promoted onto `SmPlane_TYPE`, plus 45 tracked-`.solid` faces with 0 flat non-plane faces and 0 failures).
- **`replace_surface` failure-safety audit** (`vendor/csg_brep/src/topology/brep/p2.rs:1677–1760`): `replace_surface` mutates `b` in place (`face1::set_surface_notified` at line 1719, `face2::set_uv_domain` at line 1731, `face1::remove_uv_trim_curves` at line 1734, and drops `old_surface` under `OldSurface::Delete` at line 1750) **before** calling `face_create_uv_trim_curves` at line 1755. A mid-call failure therefore leaves the face damaged (new surface installed, old surface dropped, UV trims missing). Accordingly, `ops::loft` promotes on `copy_body(k, &brep, 1)` (which preserves geometry owners for downstream fillets and booleans) and returns `promoted` only when every face returns `Ok(())`; on any error it discards the copy and returns the untouched `brep` intact (where Part (2) then accounts for the unpromoted face).

### Selected rows from `measure-a.tsv`

| Case | Exact (off/on) | Vol OFF (mm³) | Vol ON (mm³) | ΔVol (mm³) | Tris OFF → ON (disp) | Tris OFF → ON (`0.02`) | Faces OFF → ON | Promo (prom/chk/fail) |
| --- | --- | ---: | ---: | ---: | --- | --- | --- | --- |
| `flat-1x-t2-open1` | true/true | 5012.094281495 | 5012.094691704 | `+4.102e-4` | 3280 → 28 | 10196 → 28 | 8 BSpl, 3 Pl → 11 Pl | — |
| `flat-2x-t4-open1` (Double) | true/true | 40096.756137811 | 40096.757533628 | `+1.396e-3` | 7264 → 28 | 14112 → 28 | 8 BSpl, 3 Pl → 11 Pl | — |
| `flat-5x-t20-open1` | true/true | 1065812.445342521 | 1065812.448909813 | `+3.567e-3` | 13308 → 28 | 39372 → 28 | 8 BSpl, 3 Pl → 11 Pl | — |
| `flat-2x-t1-open1` | true/true | 11222.376901715 | 11222.378922315 | `+2.021e-3` | 10364 → 28 | 17572 → 28 | 8 BSpl, 3 Pl → 11 Pl | — |
| `flat-2x-t4-closed` | true/true | 44522.876958655 | 44522.878298535 | `+1.340e-3` | 7252 → 24 | 14080 → 24 | 8 BSpl, 4 Pl → 12 Pl | — |
| `flat-steep-t3-open1` | true/true | 21864.497771338 | 21864.498756297 | `+9.850e-4` | 10140 → 28 | 34448 → 28 | 8 BSpl, 3 Pl → 11 Pl | — |
| `flat-square-t4-open1` | true/true | 56915.046653896 | 56915.049843472 | `+3.190e-3` | 10636 → 28 | 17684 → 28 | 8 BSpl, 3 Pl → 11 Pl | — |
| `flat-const-t4-open1` | true/true | 26368.000000000 | 26368.000000000 | `0` | 28 → 28 | 28 → 28 | 11 Pl → 11 Pl | — |
| `round-taper-t4-open1` | true/true | 44700.975616731 | 44700.975616731 | `0` | 9026 → 9026 | 31520 → 31520 | 2 Cone, 3 Pl → same | — |
| `double-loft-bare` | true/true | 87253.333333333 | 87253.333333333 | `0` | 5236 → 12 | 8884 → 12 | 4 BSpl, 2 Pl → 6 Pl | 4/6/0 |
| `double-cut-wall` | true/true | 82053.334349696 | 82053.333333333 | `-1.016e-3` | 4762 → 28 | 8510 → 28 | 4 BSpl, 7 Pl → 11 Pl | — |
| `double-cut-oblique` | true/true | 83353.333353517 | 83353.333333333 | `-2.018e-5` | 4940 → 28 | 8694 → 28 | 4 BSpl, 7 Pl → 11 Pl | — |
| `double-chamfer-corner` | true/true | 87095.148750092 | 87095.144373390 | `-4.377e-3` | 5228 → 16 | 8766 → 16 | 4 BSpl, 3 Pl → 7 Pl | — |
| `double-chamfer-rim` | true/true | 87111.561519203 | 87111.561519203 | `+1.164e-10` | 5232 → 16 | 8800 → 16 | 4 BSpl, 3 Pl → 7 Pl | — |
| `double-fillet-corner` | true/true | 87185.784953728 | 87185.772017124 | `-1.294e-2` | 5610 → 400 | 9900 → 1166 | 4 BSpl, 1 Cone, 2 Pl → 1 Cone, 6 Pl | — |
| `double-fillet-rim` | true/true | 87190.565908035 | 87190.565935167 | `+2.713e-5` | 5630 → 414 | 9834 → 1038 | 4 BSpl, 1 Cone, 2 Pl → 1 Cone, 6 Pl | — |
| `d-loft` | true/true | 3141.592653594 | 3141.592653594 | `0` | 394 → 394 | 442 → 442 | 3 Pl, 1 Extr → same | 0/4/0 |
| `parallel-rot-loft` | true/true | 7200.000000000 | 7200.000000000 | `0` | 12 → 12 | 12 → 12 | 6 Pl → 6 Pl | 0/6/0 |
| `oblique-rect-loft` | true/true | 4984.177263652 | 4984.177263652 | `0` | 516 → 12 | 2100 → 12 | 4 BSpl, 2 Pl → 6 Pl | 4/6/0 |
| `loft-names-taper` | true/true | 4240.000000000 | 4240.000000000 | `-9.095e-13` | 1252 → 12 | 2196 → 12 | 4 BSpl, 2 Pl → 6 Pl | 4/6/0 |
| `digits-circle-loft` | true/true | 3665.191429190 | 3665.191429190 | `0` | 2630 → 2630 | 4510 → 4510 | 1 BSpl, 2 Pl → same | 0/3/0 |
| `digits-circle-loft-bore` | true/true | 3413.864016901 | 3413.864016901 | `0` | 3236 → 3236 | 5212 → 5212 | 1 BSpl, 1 Cyl, 2 Pl → same | — |
| `square-to-circle-loft` | false/false | 8887.251945618 | 8887.251945618 | `0` | 860 → 860 | — | approx → approx | — |
| `samples/handle-and-funnel.solid #6` | false/false | — | — | `0` | — | — | approx → approx | — |
| `crates/model/tests/shown-as-tag/loft.solid #3` | false/false | — | — | `0` | — | — | approx → approx | — |
| `crates/model/tests/copywords/hole.solid #3` | true/true | 2000.000000000 | 2000.000000000 | `0` | 12 → 12 | — | 6 Pl → 6 Pl | 0/6/0 |
| `crates/model/tests/copywords/chamfer.solid #3` | true/true | 2000.000000000 | 2000.000000000 | `0` | 12 → 12 | — | 6 Pl → 6 Pl | 0/6/0 |
| `app/tests/data/exchange-coupon.solid #20` | true/true | 830.427658099 | 830.427658099 | `0` | 942 → 942 | — | 1 BSpl, 2 Pl → same | 0/3/0 |
| `app/tests/data/exchange-coupon.solid #21` | true/true | 89970.099767663 | 89970.099767663 | `0` | 7706 → 7706 | — | 30 faces → same | 0/30/0 |

Note on `double-cut-wall`, `double-chamfer-corner`, and `double-fillet-corner`: the OFF volumes carried the exact same bilinear-B-spline UV-trim drift (`+1.016e-3`, `+4.377e-3`, `+1.294e-2` mm³ — every one of them bounded by Part (2)'s OFF allowance `3.716e-3`, `5.399e-2`, `9.209e-2` mm³). Promoting the Loft's flat faces removes the drift on all three (`double-cut-wall` matches the closed form `82053 + 1/3` to 12 digits; `double-chamfer-corner` matches its triangle mesh volume `87095.144373391` to `8.7e-11`).

---

## 2. Measurement (b): what is left for Part (2)

Full table saved at `measure-b.tsv` (38 engine shapes + all 39 entries of `tools/gate/volumes.txt`).

- With Part (1) ON:
  - Across all **38 engine shapes** (23 Loft/op cases + 15 `digits.rs` shapes): `flat_not_plane = 0`, `line_deg_gt1 = 0` on every exact body.
  - Across all **39 entries of `tools/gate/volumes.txt`** (36 exact, 2 approximate, 1 failed): `flat_not_plane = 0`, `line_deg_gt1 = 0` on all 36 exact bodies.
- Comparison against Stage 1's `volumes_reach.tsv`:
  - `changed_vol = 0`, `changed_verr = 0`, `changed_aerr = 0`, `coarsened = 0`.
  - All 8 tracked parts with coarse/curved-edge allowances read identically to Stage 1:
    - `crates/model/tests/fixtures/by-hand-5/knob-hole-timeout.solid` (`Hole 1 #13`): `vol_err 4.627e-1` → `4.627e-1`, shown `21954`
    - `crates/model/tests/fixtures/knob2.solid` (`Circular Pattern 1 #13`): `vol_err 4.625e-1` → `4.625e-1`, shown `22036`
    - `samples/flange.solid` (`Union 1 #10`): `vol_err 2.291e-2` → `2.291e-2`, shown `77851.4`
    - `tools/gate/parts/knob2.solid` (`Circular Pattern 1 #13`): `vol_err 4.625e-1` → `4.625e-1`, shown `22036`
    - `tools/gate/parts/pb2.solid` (`Chamfer 1 #15`): `vol_err 8.066e-4` → `8.066e-4`, shown `248503.24`
    - `tools/gate/parts/pillow-160-approx.solid` (`Chamfer 1 #15`): `vol_err 8.130e-4` → `8.130e-4`, shown `215555.4`
    - `tools/gate/parts/pillow-v1.solid` (`Chamfer 1 #15`): `vol_err 7.944e-4` → `7.944e-4`, shown `191555.4`
    - `tools/gate/parts/pillow.solid` (`Chamfer 1 #15`): `vol_err 8.130e-4` → `8.130e-4`, shown `215555.4`
- Because no exact body retains a non-plane flat face with Part (1) ON, the hold's integration tests (`Table 2`) disable promotion through the test-only facade switch `set_promote_loft_planes`, guarded by a process-wide `Mutex` + `Drop` guard in its own test binary (`crates/engine/tests/shellexact1.rs`) and enforced by a source guard (`app/src/tests/sources.rs`).

---

## 3. Changes by commit and file

1. **`8be67f3f` — `csg_brep: expose put_planar_face_on_its_plane for facade callers`**
   - `vendor/csg_brep/src/offset/offset_executive/p2.rs` (lines 1841, 1954–1981): made `put_planar_face_on_its_plane` `pub fn` and added `pub fn put_planar_face_on_its_plane_simple` supplying local notification stores (`attributes::simple_records`, `AttributeStore::default()`, `result_key_of: &attributes::original_key`) and toggling/restoring `editing_enabled`. Zero behaviour change for any existing caller.
2. **`793bde96` — `csg_brep_model: promote planar Loft faces onto planes on a copy`**
   - `vendor/csg_brep_model/src/ops.rs` (lines 388–425): added test-only `PROMOTE_LOFT_PLANES` + `#[doc(hidden)] pub fn set_promote_loft_planes(on: bool) -> bool`; in `ops::loft`, promotes every face on `copy_body(k, &brep, 1)` via `put_planar_face_on_its_plane_simple` and returns `promoted` only if every face succeeds, otherwise returns the untouched `brep`. Touched nothing near `blend`/`chamfer`.
3. **`923d1974` — `csg_brep_model: report non-plane flat faces and UV trim gaps on DisplayProperties`**
   - `vendor/csg_brep_model/src/query.rs` (lines 234–331): added `pub(crate) fn trim_gap` measuring max distance (mm) from `surface(uv_trim)` to the edge's 3D curve across every knot span of each trim (`None` if unmeasurable).
   - `vendor/csg_brep_model/src/engine.rs` (lines 103–107, 660–661, 954–1001): added `non_plane_flat_faces: HashSet<u32>` and `non_plane_flat_trim_gaps: HashMap<(u32, u32), Option<f64>>` beside `cylinders` on `DisplayProperties` (leaving `BrepEntity` unchanged); populated in `Want::Display` (only calling `face_area` / `trim_gap` when a flat non-`Plane` face exists).
   - `vendor/csg_brep_model/src/ops/shell_round.rs` (lines 133–134): initialized the two fields empty.
4. **`b509c165` — `engine: count non-plane flat faces in integrated_area and their trim gaps in fitted_trims`**
   - `crates/engine/src/lib.rs` (line 335): added `kernel_plane: bool` to `FaceBoundary`.
   - `crates/engine/src/exact.rs` (lines 368–376): passed `&properties.non_plane_flat_faces` and `&properties.non_plane_flat_trim_gaps` into `digits::fitted_trims` and set `kernel_plane: face.normal.is_some() && !properties.non_plane_flat_faces.contains(&face.id)`.
   - `crates/engine/src/digits.rs` (lines 159–256): touched ONLY `fitted_trims` and `integrated_area` (clear of `shown_*`, `Walls`, `Facets` for `aboutdigits1`). Non-plane flat faces count in `integrated_area`, and every edge touching one (including `"line"` edges) counts its measured trim gap or `ASSUMED_FIT` where unmeasured.
5. **`d4ac7a51` — `tests: add shellexact1 hand-figure tables, trim-gap fallback test, and switch guard`**
   - `crates/engine/tests/shellexact1.rs`: permanent hand-figure tables 1–4 using `PROMOTE_LOCK` + `PromoteGuard` (restores on drop/panic).
   - `crates/engine/src/tests.rs` (lines 1305–1354): unit test `non_plane_flat_face_uses_measured_trim_gap_and_falls_back_to_assumed_fit`.
   - `app/src/tests/sources.rs` (lines 303–347): source guard `set_promote_loft_planes_stays_inside_its_locked_test_guard`.
6. **`7f9ee8b8` — `changelog: note shellexact1 Loft plane promotion and non-plane flat face hold`**
   - `CHANGELOG.md` (lines 469–492): unreleased v0.34.6 entry + "Still open".

### Proposal for a cleaner per-engine seam (not implemented here)

Instead of a process-wide `AtomicBool` in `ops.rs`, `makepad_csg_brep_model::engine::Shared` (which is already private to each `MeshEngine` / `Exact` / `Engine` worker thread) could hold `promote_loft_planes: AtomicBool` (default `true`), exposed through a `#[doc(hidden)]` setter on `Engine` / `MeshEngine`, with `Worker::build` passing that bool to an `ops::loft_with_promotion(k, sections, degree, promote)` helper. That isolates the switch to one `MeshEngine` instance and its own worker thread with zero process-wide state and zero change to `BrepOp`.

---

## 4. The four permanent tables (`crates/engine/tests/shellexact1.rs`)

### Table 1: seven tapered Loft Shells, two controls, and four refusals (Part (1) ON)

| Case | Before (Stage 1) | Closed-form hand (V mm³, A mm², Cy mm) | Now: window writes | Status |
| --- | --- | --- | --- | --- |
| `flat-1x-t2-open1` | RED: wrote `5012.094` (`-4.10e-4` low vs `1.68e-10` bound) | 5012.094691703, 5191.430691887, 21.864359546 | `5012.095`, `5191.431`, `(0, 21.864, 0)` | PASS |
| `flat-2x-t4-open1` (Double) | RED: wrote `40096.756` (`-1.40e-3` low vs `1.34e-9` bound) | 40096.757533628, 20765.722767547, 43.728719092 | `40096.758`, `20765.723`, `(0, 43.729, 0)` | PASS |
| `flat-5x-t20-open1` | RED: wrote `1065812.445` (`-3.57e-3` low vs `1.66e-8` bound) | 1065812.448909813, 115446.328879804, 113.121418952 | `1065812.449`, `115446.329`, `(0, 113.121, 0)` | PASS |
| `flat-2x-t1-open1` | RED: wrote `11222.377` (`-2.02e-3` low vs `1.63e-9` bound) | 11222.378922315, 22625.619585118, 42.528577144 | `11222.379`, `22625.62`, `(0, 42.529, 0)` | PASS |
| `flat-2x-t4-closed` | RED: wrote `44522.877` (`-1.34e-3` low vs `1.30e-9` bound) | 44522.878298535, 22392.534199854, 47.137684475 | `44522.878`, `22392.534`, `(0, 47.138, 0)` | PASS |
| `flat-steep-t3-open1` | RED: wrote `21864.498` (`-9.85e-4` low vs `7.41e-10` bound) | 21864.498756297, 15181.952119083, 35.632631825 | `21864.499`, `15181.952`, `(0, 35.633, 0)` | PASS |
| `flat-square-t4-open1` | RED: wrote `56915.047` (`-3.19e-3` low vs `2.92e-9` bound) | 56915.049843472, 29421.397192591, 42.649708770 | `56915.05`, `29421.397`, `(0, 42.65, 0)` | PASS |
| `flat-const-t4-open1` (ctrl) | exact | 26368.0, 13568.0, 38.893203883 | `26368`, `13568`, `(0, 38.893, 0)` | PASS |
| `round-taper-t4-open1` (ctrl) | exact | 44700.975616737, 23107.511319648, 42.649708770 | `44700.976`, `23107.511`, `(0, 42.65, 0)` | PASS |
| `flat-2x-t4-open-bot` | refused (Shell offsetter) | — | exact=false (`could not offset the shell walls inward by 4 mm`) | PASS |
| `flat-2x-t4-open2` | refused (Shell offsetter) | — | exact=false (`could not offset the shell walls inward by 4 mm`) | PASS |
| `flat-3sec-curved-t4` | refused (Loft >2 sections) | — | exact=false (`an exact loft needs two sections`) | PASS |
| `flat-hex-t4-open1` | refused (Loft non-rect) | — | exact=false (`an exact loft needs identical outlines here, directly in line`) | PASS |

### Table 2: the seven without promotion and with Part (2) ON

| Case | Before (Stage 1, no hold) | Vol err / step | Window vol (hand) | Area err / step | Window area (hand) | Centre y (step `0.001`) |
| --- | --- | --- | --- | --- | --- | --- |
| `flat-1x-t2-open1` | RED: claimed `5012.094` (step `0.001`) | `4.412e-3` / `0.01` | `5012.09` (5012.0947) | `8.080e-4` / `0.01` | `5191.43` (5191.4307) | `21.864` |
| `flat-2x-t4-open1` | RED: claimed `40096.756` (step `0.001`) | `2.005e-2` / `0.1` | `40096.8` (40096.7575) | `1.845e-3` / `0.01` | `20765.72` (20765.7228) | `43.729` |
| `flat-5x-t20-open1` | RED: claimed `1065812.445` (step `0.001`) | `7.238e-2` / `1` | `1065812` (1065812.4489) | `4.254e-3` / `0.01` | `115446.33` (115446.3289) | `113.121` |
| `flat-2x-t1-open1` | RED: claimed `11222.377` (step `0.001`) | `2.254e-2` / `0.1` | `11222.4` (11222.3789) | `1.632e-3` / `0.01` | `22625.62` (22625.6196) | `42.529` |
| `flat-2x-t4-closed` | RED: claimed `44522.877` (step `0.001`) | `1.839e-2` / `0.1` | `44522.9` (44522.8783) | `1.750e-3` / `0.01` | `22392.53` (22392.5342) | `47.138` |
| `flat-steep-t3-open1` | RED: claimed `21864.498` (step `0.001`) | `6.851e-3` / `0.1` | `21864.5` (21864.4988) | `9.933e-4` / `0.01` | `15181.95` (15181.9521) | `35.633` |
| `flat-square-t4-open1` | RED: claimed `56915.047` (step `0.001`) | `4.611e-2` / `0.1` | `56915` (56915.0498) | `1.806e-3` / `0.01` | `29421.4` (29421.3972) | `42.65` |

Every reading is true to its last written digit; none contradicts the closed-form hand figure.

### Table 3: Cut across a tapered wall (`double-cut-wall`)

- Closed-form hand values (Double `32×16 → 60×30, H=80` less box `20×40×20` at `[0, 40, 15]`): `V = 82053.33333333333 mm³`, `A = 14212.98966901718 mm²`, `C = (0, 48.258043548911274, -0.527807117322067) mm`.
- Before (unpromoted, no hold): `82053.334349696` (`+1.016e-3` high, claimed `82053.334`).
- After (Part (1) ON): `82053.333333333` (`82053.333`, `14212.99`, `(0, 48.258, -0.528)` at step `0.001`).
- Unpromoted + Part (2) ON: `82053.33` at step `0.01` (honest).

### Table 4: Wall triangle counts before and after promotion

| Body | Before promotion | After promotion |
| --- | ---: | ---: |
| Double Shell (`flat-2x-t4-open1`), direct `tess(chord=0.02)` | `14,112` | `28` |
| Double Shell (`flat-2x-t4-open1`), display mesh | `7,264` | `28` |
| Double bare Loft, display mesh | `5,236` | `12` |
| Other 6 tapered Loft Shells, display mesh | `3,280 – 13,308` | `24` (closed) / `28` (open top) |

---

## 5. Take-outs (exact failing lines, full logs in `takeout1.txt`, `takeout2.txt`, `takeout3.txt`)

### Take-out 1: (1) out (`ops::loft` promotion disabled), (2) in
- Command: `cargo test --release --offline -p solid-engine --test shellexact1 --no-fail-fast`
- Result: **1 passed (`table_2`), 3 failed (`table_1`, `table_3`, `table_4`)**
- Failing lines from `table_1_promoted_loft_shells_controls_and_refusals`:
```text
flat-1x-t2-open1: steps (0.01, 0.01, 0.001) != 0.001 (errs 4.412e-3, 8.080e-4, 9.190e-5); shown vol=5012.09 area=5191.43
flat-1x-t2-open1: shown (5012.09, 5191.43, (0, 21.864, 0)) != expected (5012.095, 5191.431, (0, 21.864, 0))
flat-2x-t4-open1: steps (0.1, 0.01, 0.001) != 0.001 (errs 2.005e-2, 1.845e-3, 1.044e-4); shown vol=40096.8 area=20765.72
flat-2x-t4-open1: shown (40096.8, 20765.72, (0, 43.729, 0)) != expected (40096.758, 20765.723, (0, 43.729, 0))
flat-5x-t20-open1: steps (1, 0.01, 0.001) != 0.001 (errs 7.238e-2, 4.254e-3, 3.545e-5); shown vol=1065812 area=115446.33
flat-5x-t20-open1: shown (1065812, 115446.33, (0, 113.121, 0)) != expected (1065812.449, 115446.329, (0, 113.121, 0))
flat-2x-t1-open1: steps (0.1, 0.01, 0.001) != 0.001 (errs 2.254e-2, 1.632e-3, 4.194e-4); shown vol=11222.4 area=22625.62
flat-2x-t1-open1: shown (11222.4, 22625.62, (0, 42.529, 0)) != expected (11222.379, 22625.62, (0, 42.529, 0))
flat-2x-t4-closed: steps (0.1, 0.01, 0.001) != 0.001 (errs 1.839e-2, 1.750e-3, 8.627e-5); shown vol=44522.9 area=22392.53
flat-2x-t4-closed: shown (44522.9, 22392.53, (0, 47.138, 0)) != expected (44522.878, 22392.534, (0, 47.138, 0))
flat-steep-t3-open1: steps (0.1, 0.01, 0.001) != 0.001 (errs 6.851e-3, 9.933e-4, 6.391e-5); shown vol=21864.5 area=15181.95
flat-steep-t3-open1: shown (21864.5, 15181.95, (0, 35.633, 0)) != expected (21864.499, 15181.952, (0, 35.633, 0))
flat-square-t4-open1: steps (0.1, 0.01, 0.001) != 0.001 (errs 4.611e-2, 1.806e-3, 1.890e-4); shown vol=56915 area=29421.4
flat-square-t4-open1: shown (56915, 29421.4, (0, 42.65, 0)) != expected (56915.05, 29421.397, (0, 42.65, 0))
```
- `table_3`: `assertion left == right failed: left: 0.01, right: 0.001`
- `table_4`: `assertion left == right failed: left: 7264, right: 28`
- `table_2`: `ok`

### Take-out 2: (2) out (`digits.rs` ignores non-plane flat faces/trim gaps), promotion off
- Command: `cargo test --release --offline -p solid-engine --test shellexact1 -- table_2_unpromoted_loft_shells_hold_honest_digits`
- Result: **0 passed, 1 failed (`table_2`)**
- Failing lines (all 7 tapered Loft Shells fail):
```text
flat-1x-t2-open1: volume step 0.001 not coarser than 0.001 (err 1.680e-10, shown 5012.094 vs hand 5012.094692)
flat-1x-t2-open1: volume 5012.094281495 vs hand 5012.094691703 exceeds bound 1.680e-10 (off -4.102e-4)
flat-2x-t4-open1: volume 40096.756137811 vs hand 40096.757533628 exceeds bound 1.344e-9 (off -1.396e-3)
flat-2x-t4-open1: shown volume 40096.7561378112 contradicts hand 40096.757533628 at step 0.001
flat-5x-t20-open1: volume 1065812.445342521 vs hand 1065812.448909813 exceeds bound 1.661e-8 (off -3.567e-3)
flat-2x-t1-open1: volume 11222.376901715 vs hand 11222.378922315 exceeds bound 1.633e-9 (off -2.021e-3)
flat-2x-t4-closed: volume 44522.876958655 vs hand 44522.878298535 exceeds bound 1.300e-9 (off -1.340e-3)
flat-steep-t3-open1: volume 21864.497771338 vs hand 21864.498756297 exceeds bound 7.414e-10 (off -9.850e-4)
flat-square-t4-open1: volume 56915.046653896 vs hand 56915.049843472 exceeds bound 2.921e-9 (off -3.190e-3)
```

### Take-out 3: both in (clean restored HEAD `7f9ee8b8`, `git status --short` empty)
- Command: `cargo test --release --offline -p solid-engine --test shellexact1`
- Result: **4 passed, 0 failed** (`finished in 6.51s`).

---

## 6. Verification runs on clean HEAD (`7f9ee8b8`)

All commands run offline in release mode with `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one heavy run at a time.

| Command | Exit | Passed | Failed | Ignored | Seconds | Notes / log |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p makepad-csg-brep -- offset_executive skin` | 101 | 0 | 0 | 0 | 0 | Refused by Cargo: `vendor/csg_brep` is excluded from workspace and declares `[dev-dependencies] makepad-hal` |
| Private copy of `vendor/csg_brep` (`cargo test --release --offline --manifest-path .../kernel-test/csg_brep/Cargo.toml -- offset_executive skin`) | 0 | 115 | 0 | 0 | 313 | 2474 filtered out; test run 0.32 s (`run1_kernel.log`) |
| `cargo test --release --offline -p makepad-csg-brep-model` | 0 | 46 | 0 | 10 | 2331 | Includes 900 s deadline test (`run2_facade.log`) |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 472 | 0 | 0 | 508 | Includes 4 `shellexact1` + `non_plane_flat_face_uses_measured_trim_gap_and_falls_back_to_assumed_fit` (`run3_engine.log`) |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 0 | 914 | 0 | 4 | 7680 | Includes `loft_grids`, `sweep_loft_draft`, `volumes` (`run4_model.log`) |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 291 | `volumes: 39 bodies compared, 0 not compared, all as recorded`; 301.8 s CPU (`run5_volumes.log`) |
| `cargo build --release --offline -p solid -p solid-remote-client && tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1316 | `demos: 34 passed, 0 did not` (`run6_demos.log`) |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 72 | Includes new `set_promote_loft_planes_stays_inside_its_locked_test_guard` (`run7_guards.log`) |

### What was not run

- The app's whole test crate (`cargo test --release --offline -p solid`) and a merge with `main` (explicitly marked "Not yours" in the brief).
- `cargo test --release --offline -p makepad-csg-brep -- offset_executive skin` directly from the workspace root could not run because `vendor/csg_brep` is excluded from the workspace and requires dev-dependency `makepad-hal`; ran all 115 matching tests on an exact copy of `vendor/csg_brep` under the report folder instead (removed the temporary copy after verifying, keeping `run1_kernel.log`).

---

## 7. Git state (`date`: `Fri Dec 18 22:19:10 PST 2026`)

`git status --short`:
```text
(empty)
```

`git log --oneline main..shellexact1`:
```text
7f9ee8b8 changelog: note shellexact1 Loft plane promotion and non-plane flat face hold
d4ac7a51 tests: add shellexact1 hand-figure tables, trim-gap fallback test, and switch guard
b509c165 engine: count non-plane flat faces in integrated_area and their trim gaps in fitted_trims
923d1974 csg_brep_model: report non-plane flat faces and UV trim gaps on DisplayProperties
793bde96 csg_brep_model: promote planar Loft faces onto planes on a copy
8be67f3f csg_brep: expose put_planar_face_on_its_plane for facade callers
```
