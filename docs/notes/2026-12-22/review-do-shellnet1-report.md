# Review DO: `shellnet1` (`02d16f37`) on `main`. The reviewer's report (a fresh agy reviewer on Gemini Neon, 2026-12-22 14:03 to 16:11; trial `463fbd0c` against `main` `a825dcd5`)

Saved by the architect from the reviewer's report file, as written. Its probes, tables, logs and the two parts it opened (renamed) are in `review-do-shellnet1-evidence/`.

---

Clean

# Review DO — `shellnet1` (`463fbd0c` vs `main` `a825dcd5`)

Worktrees:
- Trial: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm` (detached at `463fbd0c`)
- Main: `/Users/edwardtan/git/solid-new/.worktrees/new/chamferM` (detached at `a825dcd5`)
- Evidence folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-do`

## Findings

**No findings against this branch.** Every wrong net tested in item 1 failed `verify`, all three new calls independently broke the engineer's tests when removed and passed when restored, 0 of 180 custom Shell builds lost exact status or changed figures against `main`, every written figure on narrow far bevels lay within its written step of the hand figure, the engine's new test hand figures and routes check out, CPU overhead is at most `1.048×`, and all completed verification suites and hidden windows passed.

**Listed apart (pre-existing on `main`, not a finding against this branch):**
- On the 10 km (`1e7 mm`) triangle fallback route for thin-walled (`2 mm`) chamfered posts (item 4), the raw triangle volume is `~3967–4019 mm³` against hand `3342–3393 mm³` (`+625 mm³`, exceeding raw `err_v ≈ 169–219 mm³`, though `rounded_within` writes `4000` within its `1000 mm³` written step). This is the known pre-existing covered-opening fault on `main` (`shellcover1`, also noted in `crates/engine/tests/shell_far.rs` and `notes/shellnet1-report-codex.md`).

---

## 1. A wrong net must fail

Probe: `item1_probe.rs` (temporarily included in `shell_check::tests`, reverted immediately after). Tested on `bevel_at(k, 0.)` and `bevel_at(k, 262_160.)`, plus a wide bevel (`r=60,000, h=100,000, c=30,000, wall=5,000`) at `Y=0` and `Y=262,160` so pushing a single inner control point `(2,1)` puts distance over `1e-6 mm` while keeping normal angle strictly under `1e-10 rad`. Logs: `item1.log`, `item1_v2.log`.

Baseline `bevel_at`:
- `Y = 0`: `dist_bud = 1.0000e-6`, `ang_bud = 9.9968e-11`, `sp = 1.0817e-14`, `ang_limit = 9.9979e-11`; baseline `cone_net dist = 1.0390e-13`, `ang = 4.5542e-14`, `chg = 3.4724e-14` → PASS.
- `Y = 262,160`: `dist_bud = 9.9255e-7`, `ang_bud = 9.9835e-11`, `sp = 1.7723e-10`, `ang_limit = 2.7707e-10`; baseline `cone_net dist = 6.2277e-11`, `ang = 1.2246e-10`, `chg = 0` → PASS.

| Mutation | Y mm | Under / Over | Parameter | `verify` | `fast` | `mid` | `ConeNet` bound | What refused it |
|---|---:|---|---|---|---:|---:|---|---|
| Meridian tilt at non-seam `i=2, j=1` | 0 | under (0.98×) | `dz=+2.1445e-11` | PASS | false | true | `ang=9.7977e-11`, `chg=9.7967e-11 <= 9.9968e-11` | — |
| Meridian tilt at non-seam `i=2, j=1` | 0 | over (1.02×) | `dz=+2.2321e-11` | REFUSED | false | true | `ang=1.0199e-10`, `chg=1.0197e-10 > 9.9968e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| Meridian tilt at weighted corner `i=1, j=1` | 0 | under (0.90×) | `ratio=0.90` | PASS | false | true | `ang=9.0401e-11`, `chg=9.0391e-11 <= 9.9968e-11` | — |
| Meridian tilt at weighted corner `i=1, j=1` | 0 | over (1.10×) | `ratio=1.10` | REFUSED | false | true | `ang=1.1014e-10`, `chg=1.1012e-10 > 9.9968e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| Meridian tilt at non-seam `i=2, j=1` | 262,160 | under (0.98×) | `dz=-3.3175e-11` | PASS | false | true | `ang=2.7398e-10`, `chg=9.6750e-11 <= 9.9835e-11` | — |
| Meridian tilt at non-seam `i=2, j=1` | 262,160 | over (1.02×) | `dz=-3.4529e-11` | REFUSED | false | true | `ang=2.8016e-10`, `chg=1.0293e-10 > 9.9835e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| Twist about axis (row `j=1`) | 0 | under (0.98×) | `θ=2.0590e-6` | PASS | false | true | `ang=9.9261e-11`, `chg=9.9250e-11 <= 9.9968e-11` | — |
| Twist about axis (row `j=1`) | 0 | over (1.02×) | `θ=2.1430e-6` | REFUSED | false | true | `ang=1.0402e-10`, `chg=1.0401e-10 > 9.9968e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| Twist about axis (row `j=1`) | 262,160 | under (0.98×) | `θ=2.3774e-6` | PASS | false | true | `ang=1.5929e-10`, `chg=0 <= 9.9835e-11` | — |
| Twist about axis (row `j=1`) | 262,160 | over (1.02×) | `θ=2.4744e-6` | REFUSED | false | true | `ang=3.8887e-10`, `chg=2.1164e-10 > 9.9835e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| One weight changed `(1,1)` (`x,y,z,w *= 1+ε`) | 0 | under (0.98×) | `ε=1.2584e-11` | PASS | false | true | `ang=9.7980e-11`, `chg=9.7969e-11 <= 9.9968e-11` | — |
| One weight changed `(1,1)` (`x,y,z,w *= 1+ε`) | 0 | over (1.02×) | `ε=1.3098e-11` | REFUSED | false | true | `ang=1.0166e-10`, `chg=1.0165e-10 > 9.9968e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| One weight changed `(1,1)` (`x,y,z,w *= 1+ε`) | 262,160 | under | `ε=3.7538e-11` | PASS | false | true | `ang=2.6368e-10`, `chg=8.6447e-11 <= 9.9835e-11` | — |
| One weight changed `(1,1)` (`x,y,z,w *= 1+ε`) | 262,160 | over | `ε=4.2901e-11` | REFUSED | false | true | `ang=2.8565e-10`, `chg=1.0842e-10 > 9.9835e-11` | `ConeNet::bound` (`bound.charge() > budget_a`) |
| One inner control `(2,1)` pushed off cone (wide bevel `c=30000`, angle << limit) | 0 | under (0.98×) | `δ=2.4697e-7` | PASS | false | true | `dist=9.7636e-7 <= 9.9624e-7`, `chg=1.9362e-11` | — |
| One inner control `(2,1)` pushed off cone (wide bevel `c=30000`, angle << limit) | 0 | over (1.02×) | `δ=2.5705e-7` | REFUSED | false | true | `dist=1.0162e-6 > 9.9624e-7`, `chg=2.0152e-11` | `ConeNet::bound` (`bound.distance > budget_d`) |
| One inner control `(2,1)` pushed off cone (wide bevel `c=30000`, angle << limit) | 262,160 | under (0.98×) | `δ=2.4568e-7` | PASS | false | true | `dist=9.7105e-7 <= 9.9085e-7`, `chg=1.9255e-11` | — |
| One inner control `(2,1)` pushed off cone (wide bevel `c=30000`, angle << limit) | 262,160 | over (1.02×) | `δ=2.5570e-7` | REFUSED | false | true | `dist=1.0107e-6 > 9.9085e-7`, `chg=2.0042e-11` | `ConeNet::bound` (`bound.distance > budget_d`) |
| One inner control `(2,1)` pushed off cone (narrow `bevel_at`, `δ≈2.14e-6`) | 0 & 262,160 | over | `δ≈2.14e-6` | REFUSED | false | true | `dist≈5.2e-6 > 1e-6`, `chg≈1.38e-5 > 1e-10` | `ConeNet::bound` (distance & angle) |
| Net orientation reversed (`j=0..3` reversed) | 0 & 262,160 | reversed | reversed `v` | REFUSED | false | false | `None` | `point_within` (`mid=false`, opposite normal sign) AND `ConeNet::bound` directly returns `None` (`denom.0 <= 0.`) |
| Coordinate `NaN` (`cpt(2,1).z = NaN`) | 0 & 262,160 | invalid | `z=NaN` | REFUSED | false | false | `None` | Midpoint evaluation fails (`mid=false`) AND `ConeNet::bound` directly returns `None` (interval poisoning) |
| Zero weight (`cpt(2,1).w = 0.0`) | 0 & 262,160 | invalid | `w=0.0` | REFUSED | false | false | `None` | Midpoint evaluation fails (`mid=false`) AND `ConeNet::bound` directly returns `None` (`w > 1e-12` guard) |
| Negative weight (`cpt(2,1).w = -1.0`) | 0 & 262,160 | invalid | `w=-1.0` | REFUSED | false | **true** | `None` | **`ConeNet::bound` alone** (`w > 1e-12` guard; midpoint `u=0.5` is unaffected so `mid=true`) |

No wrong net passed.

---

## 2. The take-outs

Each of the three calls in `vendor/csg_brep_model/src/ops/shell_check.rs` was removed alone, tested with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p makepad-csg-brep-model --lib law_v_cone_`, then restored (`git checkout -- vendor/csg_brep_model/src/ops/shell_check.rs`) and re-tested green.

1. **Take-out 1 (`rev_bound_against_cone` `ConeNet` call removed):**
   - Start: `Tue Dec 22 14:18:02 PST 2026`, exit `101`, 8 passed / 1 failed, `2.79s` (`item2_takeout1_facade.log`).
   - Failed test: `ops::shell_check::tests::law_v_cone_holds_the_net_on_both_sides_of_the_spacing_limit`
   - Panic line: `net tilt (Y, factor, rad, refusal): [(0.0, 1.02, 9.997919829137947e-11, None), (262160.0, 1.02, 2.7706697909250976e-10, None)]`
2. **Take-out 2 (`build_parent_ref` `SurfaceKind::Cone` non-zero slope `ConeNet` call removed):**
   - Start: `Tue Dec 22 14:18:57 PST 2026`, exit `101`, 8 passed / 1 failed, `2.96s` (`item2_takeout2_facade.log`).
   - Failed test: `ops::shell_check::tests::law_v_cone_checks_the_parent_net_including_a_cylinder`
   - Panic line: `edited 10`
3. **Take-out 3 (`build_parent_ref` `SurfaceKind::Cone` cylinder `nurb_bound_against_cylinder` call removed):**
   - Start: `Tue Dec 22 14:19:59 PST 2026`, exit `101`, 8 passed / 1 failed, `2.23s` (`item2_takeout3_facade.log`).
   - Failed test: `ops::shell_check::tests::law_v_cone_checks_the_parent_net_including_a_cylinder`
   - Panic line: `edited 12`
4. **Restored:**
   - `git checkout -- vendor/csg_brep_model/src/ops/shell_check.rs` (`git status --short` empty).
   - Start: `Tue Dec 22 14:20:24 PST 2026`, exit `0`, 9 passed / 0 failed, `2.57s` (`item2_restored.log`).

---

## 3. Nothing exact is lost that should be exact

180 custom Shell documents built through `MeshEngine::build_within` (120 s CPU) on both `trial` (`463fbd0c`) and `main` (`a825dcd5`), across 10 shape families × 17 poses + 10 wall-sweep rows (untracked probe `crates/engine/tests/review_do_probe.rs` removed from both worktrees after runs; full tables in `trial_item3_s0..3.tsv` and `main_item3_s0..3.tsv`):
- Shapes: plain posts (`w=0.05`, `w=5.0`), 45° cone (`w=2.0`), steep cone (`slope=0.1, w=1.5`), nearly flat cone (`slope=10, w=0.5`), nearly straight cone (`slope=3.33e-4, w=1.0`), countersunk Hole in box (`w=1.5`), Chamfer on round rim (`w=2.0`), Fillet on round rim (`w=2.0`), Revolve with slanted line (`w=2.5`), plus wall sweep `0.05..5.0` on 45° cone (rotated `37.3°` at 1 km Y) and chamfered rim (at 1 km Y).
- Poses: origin; 1 m, 1 km, 100 km on X, Y, Z and diagonal `(d,d,d)`; turned `30°` and `37.3°` about X at origin and at 1 km Y.

Summary across all 180 rows:
- **Main (`a825dcd5`):** 102 exact, 38 triangles, 40 refused.
- **Trial (`463fbd0c`):** 102 exact, 38 triangles, 40 refused.
- **Rows exact on `main` and lost on `trial`:** **0**.
- **Rows gained on `trial`:** **0**.
- **Rows whose reason or status changed:** **0**.
- **Rows whose volume or area differed by > 1e-9:** **0**.
- **Exact rows disagreeing with hand figures by > 1e-4:** **0**.

---

## 4. A narrow face far out

36 builds on the trial (`trial_item4.tsv`): bevel widths `0.01`, `0.001`, `0.0001 mm` × distances `10 km (1e7 mm)` and `1,000 km (1e9 mm)` on Y × walls `2 mm` (`r=12, h=20`) and `20 mm` (`r=60, h=100`), across three constructions: (A) chamfered post whose surviving inner bevel has leg `w` (`c = t*(2 - sqrt(2)) + w`), (B) chamfered post whose outer bevel has leg `w` (`c = w`), and (C) stepped Revolve whose 45° bevel has leg `w` on both skins.

- At **1,000 km (`1e9 mm`)**: all 18 builds are cleanly refused (`The shell walls do not close` or `The ... chamfer did not change one of the selected edges`); no figure is written.
- At **10 km (`1e7 mm`)**: 9 builds succeed (9 refused). **Every written figure (`rounded_within`) on all 9 built bodies is within its written step (`shown_step`) of the hand figure:**
  - `inner_bevel_y_w0.001_d1e7_t20` (surviving inner bevel `0.001 mm` wide, `spacing_angle ≈ 1.86e-6 rad`, wall `20 mm`): **EXACT** — `V = 704656.908531` vs hand `704656.908537` (`|diff| = 6.46e-6 <= err 1.53e-4 <= step 1e-3`); `A = 77658.502480` vs hand `77658.502480` (`|diff| = 8.26e-8 <= err 7.77e-5 <= step 1e-3`).
  - `inner_bevel_y_w0.01_d1e7_t20` and `w0.0001_d1e7_t20`: triangles (`exact=false`), `|shown_v - hand_v| ≈ 161 mm³ << err_v ≈ 108,850 mm³` (written `1,000,000` within step `1,000,000` of `704,621..704,660`).
  - `inner_bevel` / `outer_bevel` at `1e7 mm`, `t = 2 mm` (6 rows): triangles (`exact=false`), written `4000 mm³` within written step `1000 mm³` of hand `3342..3393 mm³` (raw triangle volume `~3967..4019` reflects the pre-existing `main` covered-opening bug noted above).

---

## 5. The engine's new test (`crates/engine/tests/shell_far.rs`)

- **Hand figures confirmed independently** (60-digit `Decimal`, using cylinder + frustum formula for `r=12, h=20, c=1.5, t=2`, open bottom):
  - Inner bevel leg `c_i = 1.5 - 2(2 - √2) = 0.328427124746... mm`
  - Volume = `3314.982917698135... mm³` → **`3314.982918 mm³`** (matches)
  - Area = `3462.309257644929... mm²` → **`3462.309258 mm²`** (matches)
- **Are the 22 routes what the law gives, or what the output was?**
  - **8 `Exact` rows** (`(250_000,0)`, `(0,200_000)`, `(0,225_000)`, `(130_000,130_000)`, `(0,262_144)`, `(0,262_160)`, `(0,500_000)`, `(0,3_500_000)`): **what the law gives** — both generator and stored net satisfy `1e-6 mm` and `1e-10 + spacing/width`, and all walls hold `2 mm` within `1e-9 mm`.
  - **`(0, 4_000_000)` (`AtSize(UNPROVED)`)**: **what the law gives** (the only route whose refusal reason changed from `main`'s `AtSize(TRIANGLE_CHECK)`).
  - **`(500_000,500_000)`, `(3_500_000,0)`, `(3_500_000,3_500_000)`, `(4_000_000,0)`, `(4_000_000,4_000_000)`**: refusing exact is **what the law gives** (inner bevel net's real angle exceeds `1e-10 + spacing/width`: `4.24e-10 > 2.77e-10`, `1.60e-9..4.38e-9 > 1.52e-9`), while the specific string (`UNPROVED` vs `NOT_VERIFIED`) records **what the output was** (whether `point_within` at the midpoint fell under or over strict `1e-10`).
  - **`(262_144,0)`, `(262_160,0)`, `(500_000,0)`, `(262_144,262_144)`, `(262_160,262_160)`**: **what the output was** (pre-existing behaviour identical to `main`, not what the `ConeNet` spacing law alone dictates — all 5 have inner bevel nets within `1e-10 + spacing/width`, `1.57e-10..2.37e-10 <= 2.77e-10`, and distance `<= 3.8e-10 << 1e-6`, but are refused earlier before `ConeNet` runs).
  - **`(0,20_000_000)`, `(20_000_000,0)`, `(20_000_000,20_000_000)`**: **what the output was** (midpoint `point_within` fails strict `1e-10` → `NOT_VERIFIED` on Y/X; `ops::shell` fails before `verify` → `NO_OFFSET` on diagonal).
- **Two routes explained from the code:**
  1. **`(0, 4_000_000)` → `AtSize(UNPROVED)`:** In `build_parent_ref` → `rev_bound_against_cone`, the parent bevel's `ConeNet::charge()` is `0` (`angle 2.84e-11 < spacing 3.10e-10`), while the generator bound charges `3.6485e-11 rad`, leaving `budget_a = 6.3515e-11 rad`. For the inner bevel (`width = 0.328427 mm`, `place = 4e6 mm`), `ConeNet::bound` grants `spacing_angle = (4e6.next_up() - 4e6) / 0.328427 = 1.41785e-9 rad`, giving a total allowed angle of `1.48137e-9 rad`. The inner bevel's stored net has real normal error `1.48534e-9 rad` (60-digit) and interval bound `1.49821e-9 rad`, so `bound.charge() = 8.036e-11 > budget_a = 6.3515e-11`, causing `rev_bound_against_cone` to return `Ok(None)`. Because `RefSurface::point_within` at `uv_domain.mid()` passed, `verify` sets `unproved = true` (`UNPROVED`), which the engine's Chamfer-at-Size fallback wraps as `AtSize(UNPROVED)`.
  2. **`(262_144, 0)` → `AtSize(UNPROVED)` (whereas `(0, 262_144)` is `Exact`):** On a post sketched at `(262_144, 0)`, the revolution's generator curve lies in the XZ plane at `x = 262_144 + r` (large X, ULP `5.82e-11 mm`), whereas at `(0, 262_144)` the generator has constant `y = 262_144` and varies only in small `(x, z) ≈ (10, 18)` (ULP `~3e-15 mm`). In `rev_bound_against_cone` (`shell_check.rs:1375-1383`), the 1D generator loop checks `a_bound > budget_a` against strict `ANGLE = 1e-10` with no spacing allowance *before* `ConeNet` is called (line 1389). At `x = 262_144`, the quantized generator's own angle bound exceeds `1e-10`, refusing the face before `ConeNet` is ever reached (`point_within` at midpoint passes → `AtSize(UNPROVED)`).

---

## 6. The cost

10 Shell builds (`item6_cpu_cost`, `--test-threads=1`, median of 3 runs per case via `solid_engine::exact_cost` process CPU; `main_item6.tsv` vs `trial_item6.tsv`).

| Case | Exact (main/trial) | Main CPU ms (median) | Trial CPU ms (median) | Ratio (trial/main) |
|---|---|---:|---:|---:|
| `1_post_chamfer_orig` | true / true | 2587.04 | 2454.82 | 0.949× |
| `2_post_chamfer_262160` | true / true | 3064.65 | 2890.74 | 0.943× |
| `3_post_chamfer_3500000` | true / true | 3435.15 | 3346.58 | 0.974× |
| `4_cone_45_orig` | true / true | 1645.09 | 1570.18 | 0.954× |
| `5_cone_45_rot37_1kmY` | true / true | 1625.64 | 1525.01 | 0.938× |
| `6_cone_straight_orig` | true / true | 5058.51 | 4936.94 | 0.976× |
| `7_revolve_slant_1kmY` | true / true | 1931.87 | 1920.35 | 0.994× |
| `8_csk_hole_orig` | true / true | 6895.32 | 7228.95 | **1.048×** |
| `9_fillet_rim_orig` | true / true | 3932.50 | 3997.99 | 1.017× |
| `10_post_plain_1kmY` | false / false | 117.28 | 119.59 | 1.020× |

**Largest ratio:** **`1.048×`** (`8_csk_hole_orig`).

---

## 7. Runs and windows

### All command runs (serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

| Run | Start (PST, `date`) | Exit | Passed / Failed / Ignored | Seconds | Log |
|---|---|---:|---|---:|---|
| Item 1 probe v1 (`review_do_item1_wrong_nets`) | Tue Dec 22 14:09:56 | 0 | 1 / 0 / 0 | 173.29 | `item1.log` |
| Item 1 probe v2 (`review_do_item1_wrong_nets`) | Tue Dec 22 14:15:34 | 0 | 1 / 0 / 0 | 54.15 | `item1_v2.log` |
| Item 2 baseline (`law_v_cone_`) | Tue Dec 22 14:17:13 | 0 | 9 / 0 / 0 | 2.12 | `item2_baseline.log` |
| Item 2 Take-out 1 (`rev_bound_against_cone`) | Tue Dec 22 14:18:02 | 101 | 8 / 1 / 0 | 2.79 | `item2_takeout1_facade.log` |
| Item 2 Take-out 2 (`build_parent_ref` cone) | Tue Dec 22 14:18:57 | 101 | 8 / 1 / 0 | 2.96 | `item2_takeout2_facade.log` |
| Item 2 Take-out 3 (`build_parent_ref` cylinder) | Tue Dec 22 14:19:59 | 101 | 8 / 1 / 0 | 2.23 | `item2_takeout3_facade.log` |
| Item 2 restored (`law_v_cone_`) | Tue Dec 22 14:20:24 | 0 | 9 / 0 / 0 | 2.57 | `item2_restored.log` |
| Item 3 trial (`review_do_probe item3_shard`, 180 rows) | Tue Dec 22 14:23:26 | 0 | 4 / 0 / 0 | 352.97 | `trial_item3.log` |
| Item 4 trial (`review_do_probe item4_narrow_far`, 36 rows) | Tue Dec 22 14:29:36 | 0 | 1 / 0 / 0 | 861.99 | `trial_item4.log` |
| Item 6 trial (`review_do_probe item6_cpu_cost --test-threads=1`) | Tue Dec 22 14:43:58 | 0 | 1 / 0 / 0 | 57.50 | `trial_item6.log` |
| Item 3 main (`review_do_probe item3_shard`, 180 rows) | Tue Dec 22 14:45:35 | 0 | 4 / 0 / 0 | 371.91 | `main_item3.log` |
| Item 6 main (`review_do_probe item6_cpu_cost --test-threads=1`) | Tue Dec 22 14:52:06 | 0 | 1 / 0 / 0 | 58.55 | `main_item6.log` |
| `tools/gate/volumes.sh` (trial) | Tue Dec 22 14:55:02 | 0 | 39 matched / 0 skipped | 82.00 | `item7_volumes.log` |
| `solid-model` (`shell_documents`, `shell_walls`, `chamfer_runs`) | Tue Dec 22 14:57:33 | 0 | 46 / 0 / 0 (`19+24+3`) | 302.00 | `item7_model.log` |
| `solid` app (`mass_properties::`, `export::`, 25 source guards; pre-run `ps` count `0`) | Tue Dec 22 15:03:11 | 0 | 208 / 0 / 0 | 815.07 | `item7_app.log` |
| Build trial `solid` + `solid-remote-client` | Tue Dec 22 15:17:58 | 0 | build | 8.59 | `build_trial_app.log` |
| Build main `solid` + `solid-remote-client` | Tue Dec 22 15:18:34 | 0 | build | 17.82 | `build_main_app.log` |
| Hidden windows v3 (4 windows, trial & main) | Tue Dec 22 15:26:13 | 0 | 4 / 0 / 0 | 14.00 | `item7_windows_v3.log` |
| `solid-engine --test shell_far` (trial) | Tue Dec 22 15:27:12 | 0 | 2 / 0 / 0 | 101.97 | `item7_shell_far.log` |
| `makepad-csg-brep-model` whole crate (trial) | Tue Dec 22 15:29:21 | 0 | 94 / 0 / 10 | 2386.00 | `item7_facade.log` |

### Hidden windows on both trees

Post `r=12, h=20, Chamfer 1.5, Shell 2` open at bottom, sketched at `Y = 262,160 mm` and `Y = 3,500,000 mm`, opened hidden (`MAKEPAD_HIDE_WINDOWS=1`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, document copies in report folder, `Shell 1` selected, read with `ui find state=visible json=1` after exact build settled):

| Tree | Place | PID | Properties shown | Ended with |
|---|---|---:|---|---|
| Trial (`463fbd0c`) | `Y = 262,160 mm` | `56811` | `24 x 24 x 20 mm, volume 3314.983 mm3` \| `Mass 3.315 g` \| `area 3462.309 mm2, centre (0, 262160, 11.481)` (exact) | `solid-remote 56811 quit` → `{"ok":1}`, exit `0` |
| Main (`a825dcd5`) | `Y = 262,160 mm` | `56880` | `24 x 24 x 20 mm, volume 3314.983 mm3` \| `Mass 3.315 g` \| `area 3462.309 mm2, centre (0, 262160, 11.481)` (exact, identical) | `solid-remote 56880 quit` → `{"ok":1}`, exit `0` |
| Trial (`463fbd0c`) | `Y = 3,500,000 mm` | `56849` | `24 x 24 x 20 mm, volume 3314.983 mm3` \| `Mass 3.315 g` \| `area 3462.309 mm2, centre (0, 3500000, 11.481)` (exact) | `solid-remote 56849 quit` → `{"ok":1}`, exit `0` |
| Main (`a825dcd5`) | `Y = 3,500,000 mm` | `56914` | `24 x 24 x 20 mm, volume 3314.983 mm3` \| `Mass 3.315 g` \| `area 3462.309 mm2, centre (0, 3500000, 11.481)` (exact, identical) | `solid-remote 56914 quit` → `{"ok":1}`, exit `0` |

(All earlier diagnostic window launches — pids `54044, 54606, 54975, 55659, 56406, 56422, 56440, 56458` — were likewise stopped only with `solid-remote <pid> quit` → `{"ok":1}` and exited cleanly with code `0`.)

### Not run (and why)

- **`solid-engine` whole crate (`cargo test --release --offline -p solid-engine`, ~27 min):** not run because the two-hour budget ended when `makepad-csg-brep-model`'s 40-minute whole-crate run finished at `16:09:07 PST`. The modified engine test binary (`cargo test --release --offline -p solid-engine --test shell_far`) was run and passed (2/0/0 in 101.97s), alongside 180+36+10 custom `solid-engine` probe builds.
- Per scope, not owed: the kernel's own crate, the rest of `solid-model`'s crate, and the demos.

---

## Tree cleanliness and processes

Checked at `Tue Dec 22 16:09:29 PST 2026`:
- Trial (`/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm`): `HEAD` at `463fbd0c`, `git status --short` empty.
- Main (`/Users/edwardtan/git/solid-new/.worktrees/new/chamferM`): `HEAD` at `a825dcd5`, `git status --short` empty.
- Nothing of mine is still running (`ps -Ao pid,command` confirms zero child `solid`, `cargo`, or probe processes remain).
