Not clean — short-arc (2°–9°) and chained-short-arc bent Sweeps still write volumes, areas, and a centre more than one written step from the hand figure (up to 1.69–1.79 steps), including one new centre regression (`arc_6deg_R100_round_0.1`) where `main` was within one step.

Review CO of `sweepdoubt1` (`623ce5a8`) on trial `c3f98864` against `main` `60f65f1a`.
Start: `Sat Dec 19 16:08:04 PST 2026`. End: `Sat Dec 19 19:01:23 PST 2026`.
Worktrees: `reviewL` at `c3f98864` (`git status --short` empty), `reviewLm` at `60f65f1a` (`git status --short` empty). No `solid` processes left running (`pgrep -l solid` empty).
Evidence folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/`.

---

## Findings

All findings arise from the same mechanism in `crates/engine/src/sketch.rs:477-483` (`ii-a`): for every arc segment, stations `j == 0` and `j + 1 == count` stay at `main`'s tangent crossings. When `tolerance().segments(arc.radius, arc.sweep)` yields `count <= 2`, **zero** stations move onto the arc (`ii-a` is a no-op identical to `main`); when `count == 3`, only 1 of 3 stations moves onto the arc, which can shrink the reported doubt step while leaving two tangent legs' bias intact.

### F1 — New centre regression on the trial (`count == 3`, right on `main`)

- **`6°` arc, `R = 100 mm`, `10 mm` round bar (`arc_6deg_R100_round_0.1`, `count = 3`)**:
  - Hand centre (confirmed by independent 3D midpoint quadrature): `(5.234474, 0.120284, 0.000000)`.
  - **`main` hidden window**: `about 820 mm3`, `about 486 mm2`, `centre (5.2, 0.1, 0)` (centre step `0.1`, `val = (5.235025, 0.109774, 0) ± 0.028157` -> `y` miss `0.0203 mm = 0.20 steps`, **within 1 step**).
  - **Trial hidden window**: `about 823 mm3`, `about 486 mm2`, **`centre (5.23, 0.11, 0)`** (centre step `0.01`, `val = (5.234855, 0.113012, 0) ± 0.004753` -> **`y` miss `0.010284 mm = 1.03` written steps**, `val_y` off by `0.007272 mm = 1.53×` doubt).
  - Moving only the single interior station `j = 1` onto the arc shrank the centre doubt from `0.028` (step `0.1`) to `0.0048` (step `0.01`), exposing the bias of the two tangent end legs `j = 0, 2`.

### F2 — Short-arc (`2°–9°`, `count <= 2`) and chained-short-arc bent Sweeps still > 1 written step off on the trial

Across a 3,600-case sweep (`1°..45°`, `60°`, `120°`, `150°` × radii `5, 15, 30, 100, 200` × sizes `0.1, 0.3, 0.5` × shapes `square, round, in, out, tube`), 7 more cells remain more than one written step from their hand figure on the trial (identical to `main`, because `count <= 2` makes `ii-a` a no-op; also present on `main`, listed apart below). Five were replayed in hidden windows of both builds and confirmed on screen:

| Case | Qty | Hand figure | Trial window (step) | Engine `val ± err` | Written miss (steps) |
| --- | --- | ---: | --- | --- | ---: |
| `5°`, `R=30`, `15 mm` round (`arc_5deg_R30_round_0.5`) | Volume | `462.637706` | `about 462.8 mm3` (`0.1`) | `462.802523 ± 0.040708` | `0.1623` (**1.62**) |
| `6°`, `R=5`, `2.5 mm` round (`arc_6deg_R5_round_0.5`) | Volume | `2.570209` | `about 2.572 mm3` (`0.001`) | `2.571529 ± 0.000241` | `0.0018` shown / `0.0013` raw (**1.79 / 1.32**) |
| `3°`, `R=200`, `100 mm` round (`arc_3deg_R200_round_0.5`) | Volume | `82246.703342` | `about 82260 mm3` (`10`) | `82257.262418 ± 2.939878` | `13.297` (**1.33**) |
| `4°`, `R=100`, `30 mm` round (`arc_4deg_R100_round_0.3`) | Volume | `4934.802201` | `4936` (`1`, engine) | `4935.926289 ± 0.413079` | `1.198` (**1.20**) |
| `5°`, `R=15`, `4.5 mm` round (`arc_5deg_R15_round_0.3`) | Volume | `20.818697` | `20.83` (`0.01`, engine) | `20.826117 ± 0.001933` | `0.0113` (**1.13**) |
| `9°`, `R=15`, `7.5 mm` square (`arc_9deg_R15_square_0.5`) | Area | `183.185835` | `about 183.3 mm2` (`0.1`) | `183.255 ± ...` | `0.1142` (**1.14**) |
| `2°`, `R=30`, `9 mm` square (`arc_2deg_R30_square_0.3`) | Area | `199.699112` | `199.71` (`0.01`, engine) | — | `0.0109` (**1.09**) |

Chaining tangent short arcs compounds the `count <= 2` bypass across a full 90° bend (every sub-arc resets `j == 0 || j + 1 == count` at internal tangent joins):
- **90° bend of `R = 5 mm`, `2.5 mm` round bar built from 15 tangent `6°` arcs (`chain_15x6deg_R5_round_0.5`)**:
  - Hand volume: `38.553142 mm³`.
  - Trial hidden window: **`about 38.57 mm3`** at step `0.01` (`val = 38.572937 ± 0.003612`), off by **`+0.0169 mm³` = `1.69` written steps** (`5.48×` doubt). Identical on `main`.
- **90° bend of `R = 30 mm`, `10 mm` square built from 18 tangent `5°` arcs (`chain_18x5deg_R30_sq_0.33`)**:
  - Hand area: `2084.955592 mm²`.
  - Trial engine: **`about 2086 mm2`** at step `1`, off by **`+1.044 mm²` = `1.04` written steps**. Identical on `main`.

Every single case in the branch's own 10°–350° class (`270` bent Sweeps + `30` straight controls), the Item 1 replays, straight Sweeps, ends, `main`-saved later features, and non-Sweep arc/circle features held cleanly.

---

## 1. Replay in hidden windows of `main` and of the trial

All 5 parts were opened in hidden GPU windows of both `main` (`60f65f1a`) and the trial (`c3f98864`), read in full with `solid-remote <pid> ui json=1`, and matched against engine `shown_step(error)` and our own hand figures (analytical Pappus + Simpson / 2D quadrature).

### 1a. 20 mm square swept round a quarter circle of radius 30 (`sq20_r30.solid.unchecked`)
- **Hand figures**: Volume `400 × 15π = 18849.556 mm³`; Area `80 × 15π + 800 = 4569.911 mm²`; Centre `(560/(9π), 30 - 560/(9π), 0) = (19.806, 10.194, 0.000)`.
- **`main` window**: `about 40 x 40 x 20 mm, about 18870 mm3` (step **`10`**, `val 18873.047 ± 1.548`, **2.04 steps off**); `about 4570 mm2` (step **`10`**, `0.01` steps); `centre (19.8, 10.2, 0)` (step **`0.1`**, `0.06` steps).
- **Trial window**: `about 40 x 40 x 20 mm, about 18900 mm3` (step **`100`**, `val 18855.926 ± 33.663`, **0.50 steps — right**); `about 4570 mm2` (step **`10`**, `0.01` steps); `centre (20, 10, 0)` (step **`1`**, `0.19` steps).

### 1b. Holes cut into bent Sweeps
1. **Ø8 through-hole on flat top wall `z = +10` at 45° midpoint of `sq20_r30` (`sq20_r30_tophole.solid.unchecked`)**:
   - **Hand figures**: Volume `18849.556 - 320π = 17844.246 mm³`; Area `4569.911 + 128π = 4972.035 mm²`; Centre `(19.727, 10.273, 0.000)`.
   - **`main` window**: `about 17900 mm3` (step **`100`**, `val 17867.361 ± 8.050`, `0.56` steps, outside estimate); `about 4980 mm2` (step **`10`**, `0.80` steps); `centre (20, 10, 0)` (step **`1`**, `0.27` steps).
   - **Trial window**: `about 17900 mm3` (step **`100`**, `val 17851.892 ± 33.663`, `0.56` steps, inside estimate); `about 4970 mm2` (step **`10`**, `0.20` steps); `centre (20, 10, 0)` (step **`1`**, `0.27` steps).
2. **Ø8 radial through-hole through curved outer and inner walls at 45° of `sq20_r30` (`sq20_r30_wallhole.solid.unchecked`)**:
   - **Hand figures** (Simpson quadrature, `n = 4096`): Volume `18849.556 - 1007.845 = 17841.711 mm³`; Area `4974.264 mm²`; Centre `(19.729, 10.271, 0.000)`.
   - **`main` window**: `about 17900 mm3` (step **`100`**, `val 17869.250 ± 29.161`, `0.58` steps); `about 4980 mm2` (step **`10`**, `0.57` steps); `centre (20, 10, 0)` (step **`1`**, `0.27` steps).
   - **Trial window**: `about 17800 mm3` (step **`100`**, `val 17847.814 ± 28.770`, `0.42` steps); `about 4970 mm2` (step **`10`**, `0.43` steps); `centre (20, 10, 0)` (step **`1`**, `0.27` steps).
3. **Tracked `arc-sweep-hole.solid` (`R = 20`, Ø8 round bar, Ø2 axial through-hole from start end)**:
   - **Hand figures** (2D quadrature): Volume `1579.137 - 41.400 = 1537.737 mm³`; Area `963.415 mm²`; Centre `(13.028, 7.332, 0.000)`.
   - **`main` window**: `about 1540 mm3` (step **`10`**, `val 1540.635 ± 0.831`, outside estimate by `3.49×`); `about 960 mm2` (step **`10`**, `0.34` steps); `centre (13, 7.3, 0)` (step **`0.1`**, `0.32` steps).
   - **Trial window**: `about 1540 mm3` (step **`10`**, `val 1538.070 ± 0.782`, inside estimate, `0.23` steps); `about 960 mm2` (step **`10`**, `0.34` steps); `centre (13, 7.3, 0)` (step **`0.1`**, `0.32` steps, `val (13.028, 7.332, 0)`).

### 1c. Handle (`Sweep 1`) of `samples/handle-and-funnel.solid`
- **Hand figures**: circle `r = 3` centred `1.954258 mm` inside path (`L = 30.663118 + (π/2)(18.423764 - 1.954258) + 45 = 101.533357 mm`), item `position = [0, 3, 0]`:
  - Volume: `9π × 101.533357 = 2870.788 mm³`.
  - Area: `6π × 101.533357 + 18π = 1970.407 mm²`.
  - Centre (world, including `+3` in `Y`): `(36.026, 21.774, 0.000)` (local `(36.026, 18.774, 0.000)`).
- **`main` window**: `about 50.133 x 64.47 x 6 mm, about 2870 mm3` (step **`10`**, raw `2867.610`, `val 2872.190 ± 0.561`, outside estimate); `about 1970 mm2` (step **`10`**, `0.04` steps); `centre (36, 21.8, 0)` (step **`0.1`**, `0.26` steps).
- **Trial window**: `about 50.133 x 64.47 x 6 mm, about 2870 mm3` (step **`10`**, raw `2866.373`, `val 2870.943 ± 0.546`, inside estimate, `0.08` steps); `about 1970 mm2` (step **`10`**, `0.04` steps); `centre (36, 21.8, 0)` (step **`0.1`**, `0.26` steps).

---

## 2. Take-outs (each put back alone in `reviewL`, then restored)

1. **`main`'s stations in place of the branch's** (`git checkout 60f65f1a -- crates/engine/src/sketch.rs crates/engine/src/sweep.rs`):
   - Command: `cargo test --release --offline -p solid-model --test sweep_measures -- bent_sweep_figures_follow_the_drawn_path`
   - Result: exit `101`, `0 passed; 1 failed; 0 ignored` (26s total, 0.04s test).
   - Panic line:
     `thread 'bent_sweep_figures_follow_the_drawn_path' (311379208) panicked at crates/model/tests/sweep_measures/main.rs:133:9:`
     `10_R5_square_0.5 new area 21.231878303468502 ± 0.003415826609867066 for 21.22664625997165`
   - Restored with `git checkout HEAD -- crates/engine/src/sketch.rs crates/engine/src/sweep.rs`; `git status --short` empty.

2. **`ii` (stations on the arc with no tangent legs) in place of `ii-a`** (removed `if j == 0 || j + 1 == count` branch in `crates/engine/src/sketch.rs:477-483`):
   - Command: `cargo test --release --offline -p solid-model --test sweep_measures -- counts::later_faces_and_edges_stay_whole`
   - Result: exit `101`, `0 passed; 1 failed; 0 ignored` (42s total, 0.18s test).
   - Panic line:
     `thread 'counts::later_faces_and_edges_stay_whole' (311386852) panicked at crates/model/tests/sweep_measures/counts.rs:204:21:`
     `assertion \`left == right\` failed: 90_R5_round end_fillet (faces, edges)`
     `  left: (5, 5)`
     ` right: (4, 3)`
   - Restored with `git checkout HEAD -- crates/engine/src/sketch.rs`; `git status --short` empty.

---

## 3. One step to the side

- **Sweep on a path of lines alone (8 cases)**: single line (square, round, tube), 90° L-corner (square, round), 135° L-corner (square), 3-line U-path, closed rectangle path. **0 of 8 differed** from `main` in exactness, triangle/face/edge counts, raw or shown volume/area/centre, or saved `.solid` bytes (FNV-1a hash + length identical in all 8).
- **The ends (12 cases across `R30_sq20`, `R20_round8`, `R5_round2.5` × end Fillet, end Chamfer, end-face Sketch + Extrude Boss, end-face Sketch + Extrude Cut; 3 replayed in hidden windows)**:
  - All 6 end face normals on the trial are exact `(-1.000000000, 0, 0)` and `(0, 1.000000000, 0)`.
  - All 12 built on the trial with the same face/edge counts as `main` and all 12 landed within 1 written step of their hand figures (0.06–0.63 steps; on `main`, 6 of 12 were off by 1.13–2.76 steps).
  - Hidden windows confirmed on `R30_sq20`: `end_fillet` (`about 18800 mm3`, `about 4550 mm2`, `centre (20, 10, 0)` for hand `18832.388`; `main` wrote `18860` at step 10), `end_chamfer` (`about 18800 mm3`, `about 4540 mm2`, `centre (20, 10, 0)` for hand `18809.556`; `main` wrote `18830` at step 10), `end_boss` standalone Extrude (`volume 785.398 mm3`, `area 471.239 mm2`, `centre (-5, 0, 0)` exact on both; joined body `about 19600 mm3` for hand `19634.954`).
- **Rows made on `main` (48 documents saved by `main` across 4 bent Sweeps × 12 ops: Shell, end/wall Fillet, end/wall Chamfer, end/wall Hole, end Extrude Cut, box Cut, Mirror, Linear Pattern, Circular Pattern)**:
  - Opened and evaluated on the trial: **48 of 48 built** (`0` failures), **48 of 48 re-saved byte-for-byte identically** (`0` JSON hash diffs), **48 of 48 resolved stored picks to the same face/edge index** (`0` switched picks; only curved-wall sample points and wall-edge lengths shifted as the wall moved onto the arc, e.g. `62.859 -> 62.822` for hand `62.832`).
  - Face/edge count diffs: 4 of 48, all 4 on `shell` (`sweepfaces1`, wrong to wrong: `208/30 -> 202/30`, `12/11 -> 13/20`, `1490/964 -> 1556/964`, `332/24 -> 333/22`). All 44 non-Shell rows kept identical face and edge counts.
- **Who else reaches the change**:
  - Code read of `crates/engine/src/sketch.rs`: `impl Outline` is untouched; `SweepStation` and the changed `impl crate::SweepPath::stations` sit immediately after `impl Outline`'s closing brace (producing `impl Outline {` only in git's hunk header). `grep` across `crates/` and `app/` confirms `SweepPath::stations` is called only at `crates/engine/src/sweep.rs:36` (`Rail::new`).
  - Empirical check (7 runs on both builds: exact and mesh-only Extrude of an arc-bounded D-profile, Revolve 270° of an arc-bounded profile, Loft between two circles `r=10` and `r=5`, plus imported `ph-spline.solid`): **0 of 7 differed** in figures, counts, or saved bytes.
- **Paths the class did not have**:
  - *Two arcs turning opposite ways*: tangent `R=20` 90° CCW + `R=40` 90° CW (`8 mm` square & `r=3` round), tangent `R=30` 120° CCW + 60° CW (`8 mm` square), and gentle 10° non-tangent kink (`R=30`, `2 mm` square): all 4 built, all within `0.07–0.52` written steps of hand volume/area/centre. Sharp 60° non-tangent kink (`6 mm` square) refused on both builds with `"The path corner is too sharp for this profile. Lengthen a leg or round the corner."` (miter setback exceeds first arc chord).
  - *Single arc > half turn*: 210°, 240°, 300° at `R=30` (`10 mm` square & `r=4` round, 6 cases): all 6 built, all within `0.09–0.48` written steps on the trial (4 of 6 were `1.36–2.20` steps off on `main`).
  - *Full circle*: closed 2×180° arcs (`10 mm` square & `r=4` round) and 3×120° arcs (`10 mm` square): all 3 built, within `0.00–0.52` written steps (`main` was `2.04` steps off on 2×180° square). A single `Outline::Circle` sketch passed to `Document::sweep` is refused on both builds with `"Sketch 2 has no path"` (since `Circle` has no open/closed `Curve::ends()` endpoints).
  - *Spline*: sketch curves have no spline variant (`Line`, `Arc`, `Circle` only); imported B-spline sweep `ph-spline.solid` builds exact (`3200 mm³`) identically on both builds.
  - *Arc radius <= half section width*: `R=8`, `R=9.99`, `R=10` with `20 mm` square, and `R=4` with `r=5` circle (4 cases): all 4 refused with `"The path corner is too sharp for this profile. Lengthen a leg or round the corner."`. Just above (`R=10.5` with `20 mm` square): built, trial `about 6600 mm3` at step `100` for hand `6597.345` (`0.03` steps; `main` wrote `6610` at step `1`, `12.66` steps off).
  - *Two lines meeting at a corner*: 90°, 135°, 45° (`10 mm` square): all 3 built, exact to `0.001` (`6000`, `5828.427`, `5828.427` mm³), identical to `main`. Hairpin and short-leg (`8 mm` leg with `20 mm` square) refused with `"The path corner is too sharp for this profile. Lengthen a leg or round the corner."`.
  - *Non-tangent line + arc*: 10° kink with `2 mm` square built (`0.15` steps); 45° kink with `10 mm` square refused with the corner sentence.
  - *Scale extremes*: `R=0.5, 0.2 mm` square (`0.02` steps) and `R=1000, 200 mm` square (`0.15` steps; `main` `2.15` steps off).
  - *Short arcs (`1°..45°`, `60°`, `120°`, `150°`, 3,600 cases) & chained short arcs*: **8 of 3,600 single-arc cases and 2 chained-arc cases exceeded 1 written step** — see Findings F1 and F2 above.
- **Area and centre outside half a step in the 270 bent cases**:
  - Reproduced the exact counts: **3 volumes, 6 areas, 1 centre** outside `0.5` step, **0** outside `1.0` step (`main`: `136` volumes, `29` areas, `10` centres outside `0.5` step; `74` outside `1.0` step).
  - Four checked independently by hand:
    1. `30_R5_out_0.5` area: `8.75 × 5.625(π/6) + 9.375 = 35.145877 mm²`; trial writes `35.2` at step `0.1` (`0.541` steps).
    2. `90_R5_round_0.5` area: `6.25π² + 3.125π = 71.502505 mm²`; trial writes `71` at step `1` (`0.503` steps).
    3. `LAL_R5_out_0.5` centre: `(7.524914, 2.475086, 0)`; trial writes `(7.53, 2.47, 0)` at step `0.01` (`0.509` steps).
    4. `180_R30_square_0.5` area: `1800π + 450 = 6104.866776 mm²`; trial writes `6110` at step `10` (`0.513` steps).
- **The corpus row (`crates/model/tests/loftnames/faces.txt`)**:
  - Verified on `Sweep, a rectangle (four curves), bent path` (quarter arc `R = 10` around `(20, 10)`, `4 × 2` section -> outer wall `R = 11`, inner wall `R = 9`, `z ∈ [-2, 2]`):
    - Face 4 (`normal=None`): `middle = (20.756849, -0.971842, -0.666667)`, distance `0.000000000` to triangle centroid with vertices at radii `[11.009405, 11.009405, 11.000000]` from `(20, 10)` (`r = 10.997915`, on the outer curved wall).
    - Face 5 (`normal=None`): `middle = (28.953923, 9.133763, 0.666667)`, distance `0.000000000` to triangle centroid with vertices at radii `[9.000000, 9.000000, 9.007695]` from `(20, 10)` (`r = 8.995727`, on the inner curved wall).

---

## 4. Changelog against the build

Every sentence of the branch's `CHANGELOG.md` entry was checked:
1. *"A bent Sweep and a Hole cut into it now show volumes within one step of the last digit shown in the cases we checked."* — True for the branch's checked cases (`10°..350°`); fails outside them on `2°..9°` short arcs and chained short arcs (F1, F2).
2. *"A 20 mm square swept around a quarter circle of radius 30 mm has a volume of 18,849.556 mm³. It used to read “about 18,870”, off by more than two steps of 10. It now reads “about 18,900”, to the nearest 100."* — Verified in hidden windows of both builds.
3. *"The sections follow the arc except for the tangent legs at each end (ii-a), so an end stays square to the wall for a Fillet or Chamfer."* — Verified on code, normals, end Fillets/Chamfers, and Take-out 2.
4. *Still open (`draftdoubt1`)*: drafted round Extrude `r = 5 -> 2.5, h = 10` reads `457.9` (step `0.1`, `val 457.910`) on `command` and `mesh` routes vs `458.149` exact; at 4× (`r = 20 -> 10, h = 40`) reads `29310` (step `10`, `val 29306.215`) on `command` and `mesh` vs `29321.531` exact. Verified on both builds.
5. *Still open (`sweepfaces1` Shell)*: hollowed round bar on 5 mm quarter bend (`counts.rs` arc `xy(90.to_radians())`): **25 faces and 7 edges** on trial, **26 and 5** on `main` (hand 5 and 4). Verified exact match. (Note: replacing `xy(90°)` with exact `[5.0, 5.0]` — 1 ULP — gives `17 faces, 9 edges` on trial vs `17, 5` on `main`, showing `sweepfaces1`'s Shell counts are also 1-ULP sensitive.)
6. *Still open (`sweepfaces1` wall Fillet/Chamfer)*: off-centre rectangular section (`in`) on full circle `R = 30`: Fillet **92 faces, 179 edges** (previously **58, 111**), Chamfer **69 faces, 196 edges** (previously **67, 190**), hand 5 and 5. Verified exact match on both builds.

---

## `main` has it too

- **Short-arc (`count <= 2`) and chained-short-arc wrong figures (F2)**: all 7 single-arc `count <= 2` cells (`arc_5deg_R30_round_0.5`, `arc_6deg_R5_round_0.5`, `arc_3deg_R200_round_0.5`, `arc_4deg_R100_round_0.3`, `arc_5deg_R15_round_0.3`, `arc_9deg_R15_square_0.5`, `arc_2deg_R30_square_0.3`) and both chained-arc cases (`chain_15x6deg_R5_round_0.5`, `chain_18x5deg_R30_sq_0.33`) produce bit-identical meshes and the exact same wrong figures on `main`. (By contrast, F1 `arc_6deg_R100_round_0.1` is **not** on `main`: `main` writes `(5.2, 0.1, 0)` at step `0.1`, within 1 step.)
- **`draftdoubt1` and `sweepfaces1`**: verified present on `main` as documented in the changelog.
- **`exact_profiles` pillow-block exact-build timeout under machine load**: in our full `solid-model` run, two tests in `crates/model/tests/exact_profiles.rs` (no `Sweep` in that test file) failed with `the exact build timed out`; on standalone rerun, `the_pillow_block_base_resized_every_10_mm_centred_and_off_centre_stays_exact` passed while `the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` still hit `v1: about 191560.57837421552 (Some("the exact build timed out"))` under shared-machine load.

---

## Runs (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time)

| Run | Exit | Passed | Failed | Ignored | Seconds | Notes |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Build trial (`solid`, `solid-remote-client`) | 0 | — | — | — | 48 | `c3f98864` |
| Build `main` (`solid`, `solid-remote-client`) | 0 | — | — | — | 1 | `60f65f1a` |
| Take-out 1 (`main` stations -> `sweep_measures`) | 101 | 0 | 1 | 0 | 26 | `main.rs:133:9` |
| Take-out 2 (`ii` -> `sweep_measures::counts`) | 101 | 0 | 1 | 0 | 42 | `counts.rs:204:21` |
| Seven app guards (`-p solid -- tests::...`) | 0 | 43 | 0 | 0 | 112 | `1449+9` filtered out |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 129 | 39 compared, 0 mismatched, 225.2 s CPU |
| `tools/gate/demos.sh v0.6 v0.10 v0.14 v0.18` | 0 | 4 | 0 | 0 | 145 | `PASS v0.6`, `v0.10`, `v0.14`, `v0.18` |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 481 | 0 | 0 | 475 | 49 targets |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 101 | 921 | 2 | 4 | 6595 | 103 targets; `sweep_measures` 4/4 ok (48.9s), `loftnames` 4/4 ok (1.25s); 2 failed in `exact_profiles.rs` (pillow-block exact timeout) |
| Standalone rerun `-p solid-model --test exact_profiles` | 101 | 8 | 1 | 0 | 117 | `base_resized` passed; `testers_resized` hit `exact build timed out` on `v1` |

---

## Probes not run

- The app's whole test crate and the remaining 30 demo scripts (explicitly not owed: run on another machine on this commit).
- Standalone `exact_profiles` on `main` (`reviewLm`) to compare pillow-block timeout timing under the same machine load.
- Hidden-window replay of `draftdoubt1` or `sweepfaces1` (checked via `solid-engine` / `solid-model` probes only; all Item 1 parts, 6 finding parts, and 3 end-feature parts were opened in hidden windows).
- Interactive mouse drawing of a bent Sweep from scratch inside the Sketch UI (covered by `demos/v0.10.sh`, which passed).
