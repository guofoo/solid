# Review CO, second read of sweepdoubt1 (`45c89db1`, rounds 2, 3 and 3b) on trial `b4a50a95`: clean (the reviewer's report, agy), 2026-12-20

Saved by the architect from the reviewer's `report2.md` (agy, 02:01 to 02:54; the conversation of the first read). The brief: `review-co-sweepdoubt1-second-read-message.md` (decision N-601). Its scripts, probe, window results, run and take-out logs and its 22 parts (as `.solid.unchecked`): `review-co-sweepdoubt1-evidence2/`. The run's error file ended "root agent idle; waiting for 1 background task(s) to finish"; the report was written, every log is whole, the three worktrees are clean and nothing of the review was left running (checked by the architect at 02:57).

---

Clean

Review CO (second read) of `sweepdoubt1` (`45c89db1`, rounds 2, 3, and 3b) on trial `b4a50a95` (`trial/sweepdoubt1-main2`) against `main` `87ddeb55`, with probe tree `f95934e9` (`probe/sweepdoubt1-chamferabout1-2`) for item 5.

- **Times (`date`)**: Start `Sun Dec 20 02:01:27 PST 2026`, End `Sun Dec 20 02:53:52 PST 2026`.
- **Builds (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, `-p solid -p solid-remote-client`)**:
  - Trial `reviewL` (`b4a50a95`): `39.63 s` (`02:03:33`–`02:04:13`).
  - `main` `reviewLm` (`87ddeb55`): `39.07 s` (`02:04:43`–`02:05:22`).
  - Probe `reviewLp` (`f95934e9`, fresh build of `solid` and `solid-remote-client` only): **`284.59 s`** (4m 44s; `02:05:54`–`02:10:38`).
- **Worktrees at end**: `reviewL` (`b4a50a95`), `reviewLm` (`87ddeb55`), `reviewLp` (`f95934e9`), all with `git status --short` empty; nothing committed.
- **Evidence folder**: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-co/second/`.

---

## 1. F1 and F2 again, in hidden windows and at the engine's door

All 9 cases from the first read (F1 + 7 short arcs + 15×6° chain) plus the first read's 18×5° square chain (`10` cases total) were evaluated at the engine's door across all three routes (`new`, `command`, `mesh_only`, `0` route diffs on any case) and opened in hidden GPU windows of both `main` (`87ddeb55`) and the trial (`b4a50a95`), read in full with `solid-remote <pid> ui json=1`.

On the trial, **every written volume, area, and centre across all 10 cases (30 route-evaluations and 10 hidden windows) is within one written step of the hand figure** (maximum miss: **`0.533` steps**).

| Case | Hand (V / A / C) | `main` hidden window | Trial hidden window | Trial max miss (steps) |
| --- | --- | --- | --- | ---: |
| F1: `6° R100 round 0.1` | `822.467` / `486.066` / `(5.234, 0.120, 0)` | `about 820 mm3`, `about 486 mm2`, `(5.2, 0.1, 0)` | `about 823 mm3`, `about 486 mm2`, `(5.2, 0.1, 0)` | `0.533` |
| `5° R30 round 0.5` | `462.638` / `476.799` / `(1.329, -0.430, 0)` | `about 462.8 mm3` (**1.62**), `about 477 mm2`, `(1.33, -0.44, 0)` | `about 463 mm3`, `about 477 mm2`, `(1.3, -0.4, 0)` | `0.362` |
| `6° R5 round 0.5` | `2.5702` / `13.930` / `(0.266, -0.069, 0)` | `about 2.572 mm3` (**1.79**), `about 13.9 mm2`, `(0.27, -0.07, 0)` | `about 2.57 mm3`, `about 13.9 mm2`, `(0.3, -0.1, 0)` | `0.344` |
| `3° R200 round 0.5` | `82246.7` / `18997.8` / `(5.317, -3.032, 0)` | `about 82260 mm3` (**1.33**), `about 19000 mm2`, `(5.3, -3, 0)` | `about 82300 mm3`, `about 19000 mm2`, `(5, -3, 0)` | `0.533` |
| `4° R100 round 0.3` | `4934.80` / `2071.69` / `(3.509, -0.481, 0)` | `about 4936 mm3` (**1.20**), `about 2070 mm2`, `(3.5, -0.5, 0)` | `about 4940 mm3`, `about 2070 mm2`, `(3.5, -0.5, 0)` | `0.520` |
| `5° R15 round 0.3` | `20.8187` / `50.314` / `(0.658, -0.065, 0)` | `about 20.83 mm3` (**1.13**), `about 50.3 mm2`, `(0.66, -0.07, 0)` | `about 20.8 mm3`, `about 50.3 mm2`, `(0.7, -0.1, 0)` | `0.422` |
| `9° R15 square 0.5` | `132.536` / `183.186` / `(1.200, -0.250, 0)` | `about 133 mm3`, `about 183.3 mm2` (**1.14**), `(1.2, -0.3, 0)` | `about 133 mm3`, `about 183 mm2`, `(1.2, -0.3, 0)` | `0.504` |
| `2° R30 square 0.3` | `84.823` / `199.699` / `(0.527, -0.219, 0)` | `about 84.8 mm3`, `about 199.71 mm2` (**1.09**), `(0.5, -0.2, 0)` | `about 84.8 mm3`, `about 199.7 mm2`, `(0.5, -0.2, 0)` | `0.275` |
| `15×6° R5 round 0.5` | `38.5531` / `71.503` / `(3.233, 1.767, 0)` | `about 38.57 mm3` (**1.69**), `about 72 mm2`, `(3.23, 1.77, 0)` | `about 38.6 mm3`, `about 72 mm2`, `(3.2, 1.8, 0)` | `0.497` |
| `18×5° R30 sq 1/3` | `4712.39` / `2084.96` / `(19.275, 10.725, 0)` | `about 4710 mm3`, `about 2086 mm2` (**1.04**), `(19, 11, 0)` | `about 4710 mm3`, `about 2090 mm2`, `(19, 11, 0)` | `0.504` |

**Digits lost where doubt was widened:**
- On F1 (`6° R100 round 0.1`), the trial's volume is actually **one digit finer** than `main` (`823` at step `1`, vs `main` `820` at step `10`) and right (`0.533` steps), while centre returned to `main`'s `(5.2, 0.1, 0)` at step `0.1` (`err 0.0160`), fixing round 1's wrong `(5.23, 0.11, 0)`.
- On the 9 F2 cases, the measure that was wrong on `main` widened by **one power of 10** (never more than needed to bring it within 1 step). Note that on five volume-widened cases (`5° R30`, `6° R5`, `3° R200`, `5° R15`, `15×6° R5`), because `shown_centre` computes `2 * volume.error * size / volume`, widening volume by one step also widened centre by one step (e.g. `(1.33, -0.44, 0)` to `(1.3, -0.4, 0)`, and `(3.23, 1.77, 0)` to `(3.2, 1.8, 0)`), even though `main`'s centre was already within 1 step (`0.28–0.99` steps).

---

## 2. Take-outs (performed in `reviewL` when idle, restored immediately)

### 2a. Round 2's floor taken out
- **How taken out**: `git checkout 623ce5a8 -- crates/engine/src/sketch.rs crates/engine/src/sweep.rs`, and removed round 2's `tangent` field/key/floor in `crates/engine/src/mesh_engine.rs` and `crates/engine/src/digits.rs` while keeping `main`'s `FinishSpread` intact.
- **Command**: `cargo test --release --offline --no-fail-fast -p solid-model --test sweep_measures -- short_arcs::six_degree_round_bar_centre short_arcs::fifteen_six_degree_arcs_volume`
- **Result**: exit `101`, `0 passed; 2 failed; 0 ignored` (`0.04 s` test).
- **Panic lines**:
  - `short_arcs::six_degree_round_bar_centre`:
    `thread 'short_arcs::six_degree_round_bar_centre' (318286250) panicked at crates/model/tests/sweep_measures/main.rs:124:5:`
    `1x6deg R100 round 0.1 new y wrote 0.11 at step 0.01 for 0.12028443183437787`
  - `short_arcs::fifteen_six_degree_arcs_volume`:
    `thread 'short_arcs::fifteen_six_degree_arcs_volume' (318286249) panicked at crates/model/tests/sweep_measures/main.rs:124:5:`
    `15x6deg R5 round 0.5 new volume wrote 38.57 at step 0.01 for 38.553142191755306`
- **Restored** (`git checkout HEAD -- crates/engine/src/`, `git status --short` empty): rerun exited `0`, `2 passed; 0 failed` (`0.15 s`).

### 2b. Round 3's combination — finish's spread dropped from the sum
- **How taken out**: in `crates/engine/src/digits.rs`, dropped `+ self.finish.volume` (line 123) and `+ facets.finish.area` (line 362), keeping `.max(self.tangent.volume)` and `.max(facets.tangent.area)`.
- **Tests run**:
  - `solid-model --test sweep_measures`: **passed** (`8 passed; 0 failed`, `101.52 s`) — no Sweep test in `sweep_measures` holds `FinishSpread`.
  - `solid-engine --test curved_wall_volumes --test facet_digits`: **passed** (`1 passed` + `3 passed`, `8.95 s`).
  - `solid -- mass_properties::about::review_bq_saved_files` (existing `main` N-412 test): **FAILED**, exit `101`, `0 passed; 1 failed` (`0.66 s`).
- **Panic line**:
  `thread 'mass_properties::about::review_bq_saved_files' (318307237) panicked at app/src/mass_properties/about.rs:331:5:`
  `12 bad cells`
  `BChamfer V 10891.782 vs 10888.945189900345 step 0.001` (plus 11 more cells across `BChamfer`, `BSide`, `BFillet`, `BPair`).
- **Note**: `main`'s `mass_properties::about::review_bq_saved_files` holds the finish spread in `digits.rs`; no test in `sweep_measures` or `curved_wall_volumes` currently exercises a finished bent Sweep where dropping `+ self.finish.*` alone breaks a Sweep test.
- **Restored** (`git checkout HEAD -- crates/engine/src/digits.rs`, `git status --short` empty): rerun of `mass_properties::about::review_bq_saved_files` exited `0`, `1 passed; 0 failed` (`0.55 s`).

### 2c. Round 3's combination — tangent floor dropped from the larger-of
- **How taken out**: in `crates/engine/src/digits.rs`, dropped `.max(self.tangent.volume)` (line 123), `.max(facets.tangent.area)` (line 362), and `.max(rise)` (line 379), keeping `+ self.finish.volume` and `+ facets.finish.area`.
- **Command**: `cargo test --release --offline --no-fail-fast -p solid-model --test sweep_measures -- short_arcs::six_degree_round_bar_centre short_arcs::fifteen_six_degree_arcs_volume short_arcs::short_thin_bars`
- **Result**: exit `101`, `0 passed; 3 failed; 0 ignored` (`0.10 s`).
- **Panic lines**:
  - `short_arcs::six_degree_round_bar_centre`: `1x6deg R100 round 0.1 new y wrote 0.11 at step 0.01 for 0.12028443183437787`
  - `short_arcs::fifteen_six_degree_arcs_volume`: `15x6deg R5 round 0.5 new volume wrote 38.57 at step 0.01 for 38.553142191755306`
  - `short_arcs::short_thin_bars`: `1x0.5deg R5 round 0.01 new y 0.000008429871822146278 ± 0.000012710022009658365 for 0.000032212117446306365`
- **Restored** (`git checkout HEAD -- crates/engine/src/digits.rs`, `git status --short` empty): rerun exited `0`, `3 passed; 0 failed` (`1.98 s`).

---

## 3. Round 3's merge

### 3a. 20 non-Sweep finishes: digit-for-digit against `main`
- **Selection rule**: 5 non-Sweep stock kinds (`Box 20×14×10`, `Cylinder r=8 h=20`, `Extrude` of `16×12` rect with `r=3` hole `h=10`, `Revolve` 270° of `8×12` rect at `R=14`, `Loft` `16×16` square to `r=5` circle `h=24`) × 2 finish kinds (`Fillet`, `Chamfer`) × 2 sizes each = **20 distinct non-Sweep finish documents**, each evaluated on both `MeshEngine::mesh_only()` (all 20 exercising `FinishSpread` on triangles) and `MeshEngine::new()` (`40` evaluations total).
- **Result**: **0 diffs across all 40 evaluations** — raw and shown volume, area, centre, size, errors, steps, readability/unavailability (including unavailable volume on `cyl_fillet_0.8` and `cyl_fillet_2` in `mesh_only`), and face/edge/triangle counts match `main` (`87ddeb55`) digit for digit.

### 3b. 10 finishes on bent Sweeps where the finish ran
Evaluated 5 end Chamfers (round and tube bent Sweeps, including short `6° R100`) and 5 end Fillets on a square bar's end edge (including `6° R100` and `15×6° R30` chain) across all 3 engine routes (`30` evaluations, `0` route diffs). **All 10 landed within one written step of independent hand volume, area, and centre** (max miss: **`0.541` steps**):

| Case | Hand V / A / C | Trial miss (V, A, C steps) |
| --- | --- | --- |
| `90° R30 round s=15` end Chamfer `0.6` | `8319.223` / `2557.059` / `(19.416, 10.614, 0)` | `(0.192, 0.443, 0.416)` |
| `90° R30 tube s=15` end Chamfer `0.6` | `6237.353` / `3579.032` / `(19.497, 10.542, 0)` | `(0.374, 0.421, 0.497)` |
| `180° R30 round s=15` end Chamfer `0.6` | `16646.701` / `4777.720` / `(19.407, 30.015, 0)` | `(0.467, 0.222, 0.407)` |
| `90° R5 round s=2.5` end Chamfer `0.1` | `38.515` / `71.029` / `(3.236, 1.769, 0)` | `(0.485, 0.103, 0.360)` |
| `6° R100 round s=10` end Chamfer `0.4` | `820.021` / `478.497` / `(5.250, 0.121, 0)` | `(0.200, 0.215, 0.250)` |
| `90° R30 square s=15` end Fillet `0.6` | `10601.716` / `3273.416` / `(19.499, 10.505, 0)` | `(0.017, 0.266, 0.499)` |
| `180° R30 square s=15` end Fillet `0.6` | `21204.592` / `6100.849` / `(19.498, 30.002, 0)` | `(0.541, 0.008, 0.025)` |
| `90° R5 square s=2.5` end Fillet `0.1` | `49.082` / `90.928` / `(3.250, 1.751, 0)` | `(0.082, 0.093, 0.250)` |
| `6° R100 square s=10` end Fillet `0.4` | `1046.854` / `617.094` / `(5.237, 0.101, 0)` | `(0.315, 0.171, 0.237)` |
| `15×6° R30 square s=10` end Fillet `0.5` | `4711.852` / `2082.702` / `(19.278, 10.726, 0)` | `(0.119, 0.173, 0.278)` |

---

## 4. What got coarser, tracked parts, and demos

### 4a. Six coarsened cases in hidden windows (`main` `87ddeb55` vs trial `b4a50a95` vs hand)
Picked 6 of the 26 text-changed rows from `round3_later.tsv`, spanning all four categories (end Chamfer, end Fillet, wall Chamfer, Shell). Because `main` (`87ddeb55`) already carries `FinishSpread`, 5 of 6 already read the same coarser numbers on `main`, and the 6th (`90_R30_tube_end_fillet`) moved closer to hand (`6300` -> `6200` for `6242.033`):

| Case | Hand (V / A / C) | `main` (`87ddeb55`) window | Trial (`b4a50a95`) window |
| --- | --- | --- | --- |
| `90_R5_round` end Chamfer | `38.515` / `71.029` / `(3.236, 1.769, 0)` | `about 39 mm3`, `about 70 mm2`, `(3.2, 1.8, 0)` | `about 39 mm3`, `about 70 mm2`, `(3.2, 1.8, 0)` |
| `90_R30_round` end Chamfer | `8319.223` / `2557.059` / `(19.416, 10.614, 0)` | `about 8300 mm3`, `about 3000 mm2`, `(19, 11, 0)` | `about 8300 mm3`, `about 3000 mm2`, `(19, 11, 0)` |
| `90_R30_round` end Fillet | `8323.903` / `2561.795` / `(19.405, 10.608, 0)` | `about 8300 mm3`, `about 2600 mm2`, `(19, 11, 0)` | `about 8300 mm3`, `about 2600 mm2`, `(19, 11, 0)` |
| `90_R30_tube` end Fillet | `6242.033` / `3583.768` / `(19.483, 10.534, 0)` | `about 6300 mm3`, `about 3600 mm2`, `(19, 11, 0)` | `about 6200 mm3`, `about 3600 mm2`, `(19, 11, 0)` |
| `closed_R30_square` wall Chamfer | `42369.316` / `11226.451` / `(0, 30, -0.007)` | `about 42000 mm3`, `about 11000 mm2`, `(0, 30, 0)` | `about 42000 mm3`, `about 11000 mm2`, `(0, 30, 0)` |
| `LAL_R30_round` Shell | `3352.906` / `9966.344` / `(43.348, 18.410, 0)` | `about 3000 mm3`, `about 10000 mm2`, `(40, 20, 0)` | `about 3000 mm3`, `about 10000 mm2`, `(40, 20, 0)` |

### 4b. Tracked `.solid` parts and demos with a Sweep
Scanned all `1,345` tracked `.solid` files in the repo; `7` contain a Sweep (`crates/model/tests/shown-as-tag/newpath.solid`, `path2.solid`, `sweep.solid`, `docs/notes/2026-12-04/by-hand-9/parts/hf.solid`, `docs/notes/2026-12-05/review-w-work/parts/arc-sweep.solid`, `arc-sweep-hole.solid`, `samples/handle-and-funnel.solid`), plus the `v0.10` demo's `handle20` and `handle30`.
- **Written figures differing from `main` (`87ddeb55`)**: **0** across all 7 tracked parts (all 12 solid roots) and both `v0.10` handles. Volume, area, centre, and size text are identical to `main` (only unrounded raw mesh volumes shift on bent Sweeps, e.g., `handle-and-funnel.solid` raw `2867.610 -> 2866.373` while both write `about 2870 mm3`; `v0.10` `handle20` raw `699.284 -> 698.950` while both write `about 700 mm3`; `handle30` raw `824.788 -> 824.455` while both write `about 826 mm3`).

---

## 5. The 29 Fillets that did not run (+ 30th stock pass)

### 5a. Hidden windows on `main` (`87ddeb55`), trial (`b4a50a95`), and probe (`f95934e9`)
Opened 3 unchanged Fillets (`#06`, `#11`, `#14`) and 3 partial Fillets (`#02`, `#10`, `#12`) in hidden windows of all three builds:
- **3 unchanged (`4° R5 round 0.3 f=0.034034`, `9° R5 round 0.1 f=0.025`, `14° R5 round 0.5 f=0.041997`)**:
  - **`main` and trial**: silently accepted as built (`Selected Fillet 1`, `approximate: the exact kernel could not verify this shape`), writing the un-filleted stock figures (`about 0.62 mm3` / `about 5.18 mm2`, `about 0.15 mm3` / `about 1.63 mm2`, `about 6 mm3` / `about 19.4 mm2` — all three areas `1.29–7.01` steps from filleted hand figures).
  - **Probe (`f95934e9`)**: **all 3 cleanly refused**. Status bar reads:
    - `#06`: `Selected Fillet 1. Showing Sweep 1. The 0.034033920413889425 mm fillet did not change one of the selected edges.`
    - `#11`: `Selected Fillet 1. Showing Sweep 1. The 0.025 mm fillet did not change one of the selected edges.`
    - `#14`: `Selected Fillet 1. Showing Sweep 1. The 0.04199698512611356 mm fillet did not change one of the selected edges.`
    Properties explicitly displays the surviving stock `Sweep 1` measures with the note `while Fillet 1 fails`.
- **3 partial (`1° R30 round 0.3 f=0.051051`, `8° R5 tube 0.5 f=0.057596`, `9° R5 round 0.1 f=0.06`)**:
  - **`main`, trial, and probe**: all 3 still accepted as built (`Selected Fillet 1`, `approximate: this sweep needs a straight path for an exact build`), writing identical figures across all three builds:
    - `#02`: `about 0.6 x 9 x 9 mm, about 33.3 mm3`, `about 142 mm2, centre (0.3, -0.2, 0)`
    - `#10`: `about 0.87 x 2.5 x 2.5 mm, about 2.6 mm3`, `about 16 mm2, centre (0.4, -0.1, 0)`
    - `#12`: `about 0.82 x 0.6 x 0.5 mm, about 0.15 mm3`, `about 1.6 mm2, centre (0.4, 0, 0)`

### 5b. Does `sweepdoubt1` make any of the 30 worse than `main`?
- **No — 0 of 30 worsened on the trial** (checked all 30 on `new` against `main` `87ddeb55` and the hand figures). Every quantity within 1 written step on `main` stayed within 1 written step on the trial, and **5 improved** from > 1 step on `main` to <= 1 step on the trial: `#17` area (`2.46 -> 0.35` steps), `#23` volume (`1.86 -> 0.03`), `#24` volume (`4.44 -> 0.29`), `#28` volume (`1.14 -> 0.15`), and `#29` volume (`2.93 -> 0.03`).

### 5c. Rim set-back measured on the 8 partial Fillets (for the `chamferabout1` engineer)
Measured directly on the output vs stock triangle meshes around the start rim (`x = 0`, outer radius `a = R · ratio / 2`, 72-gon rim). In **all 8 cases**, the fillet ran uniformly around **all 72/72 rim segments**, with equal radial set-back on the end face (`dr` at the rim vertices) and axial set-back along the adjacent wall (`dx`) — **only `3.20%` to `11.81%` of the requested radius `f`** (the remaining `~0.05 mm` appears to be eaten by a ~0.05 mm clamp/threshold, matching why every `f <= 0.0461 mm` case produced zero change):

| # | Case | Rim `a` (mm) | Requested `f` (mm) | Set-back at rim mid (`dr = dx`, mm) | Ratio `setback / f` | Changed rim segments |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `#02` | `1° R30 round 0.3` | `4.50` | `0.051051` | **`0.001634`** | **`0.0320`** (3.20%) | `72/72` |
| `#25` | `5° R15 round 0.3` | `2.25` | `0.053178` | **`0.002908`** | **`0.0547`** (5.47%) | `72/72` |
| `#10` | `8° R5 tube 0.5` | `1.25` | `0.057596` | **`0.005597`** | **`0.0972`** (9.72%) | `72/72` |
| `#12` | `9° R5 round 0.1` | `0.25` | `0.060000` | **`0.007085`** | **`0.1181`** (11.81%) | `72/72` |
| `#16` | `18° R5 tube 0.1` | `0.25` | `0.060000` | **`0.007085`** | **`0.1181`** (11.81%) | `72/72` |
| `#18` | `24° R5 round 0.1` | `0.25` | `0.060000` | **`0.007085`** | **`0.1181`** (11.81%) | `72/72` |
| `#20` | `33° R5 tube 0.1` | `0.25` | `0.060000` | **`0.007085`** | **`0.1181`** (11.81%) | `72/72` |
| `#22` | `39° R5 round 0.1` | `0.25` | `0.060000` | **`0.007085`** | **`0.1181`** (11.81%) | `72/72` |

*(Note: on solid `round` bars, the triangle-centroid/chord-midpoint `dr_max` is slightly higher — `0.003107`, `0.004824`, `0.007316 mm` — because of the 72-gon's own sagitta `a(1 - cos 2.5°)`; at every rim vertex and along the wall `dx`, the set-back is uniformly `0.001634`, `0.002908`, `0.005597`, and `0.007085 mm`.)*

---

## 6. The handle (round 3b arithmetic and demos `v0.10` & `v0.14`)

- **Independent arithmetic check**:
  - Circle `r = 2 mm` (`A_circle = 4π = 12.566370614 mm²`); path `20 + 5π + 20 = 55.707963268 mm` -> exact smooth tube **`700.046912596 mm³`**.
  - Inscribed 72-gon area: `A_72 = 36 · 2² · sin(5°) = 12.550426956 mm²`.
  - 18-station quarter bend (`R = 10`, `step = 5°`, `h = 2.5°`):
    - On `main` (all 18 stations at `R sec h`): effective length `40 + 36 R tan(2.5°) = 55.717939447 mm` -> `A_72 · L = 699.283929150 mm³`.
    - On trial `ii-a` (first and last stations at `R sec h`, 16 interior at `R`): two straight legs `40` + two end half-legs `2 R tan(2.5°)` + two transition wedges `2 · (R sec 2.5° · sin 5°) = 4 R sin(2.5°)` + 15 interior wedges `15 R sin(5°)` = `55.691355625 mm`. Multiplying by `A_72` gives **`698.950292590 mm³`** (confirmed to `1.7e-12` by direct 3D triangulated sweep integration `698.950292590` and matching the engine's `698.950292590`).
    - After `Length 1: 20 -> 30`: `+10 A_72 = +125.504269557` -> **`824.454562146 mm³`** (engine `824.454562146`, within `0.159 < 0.5` of `698.950 + 40π`).
- **`tools/gate/demos.sh demos/v0.10.sh demos/v0.14.sh`**: **PASS v0.10**, **PASS v0.14** (`demos: 2 passed, 0 did not`, `103.96 s`).
- **What the panel reads at each step of `demos/v0.10.sh`** (captured from an unmodified run of `demos/v0.10.sh`):
  - Step 3 (`Sweep 1`, handle20): `about 32 x 32 x 4 mm`, **`about 700 mm3`** (demo still compares within `2` of stale `V_HANDLE=699.284`; trial raw `698.950`, corrected `700.068 ± 0.134`).
  - Step 5 (`Loft 1`, funnel): `about 20 x 40 x 20 mm`, **`about 7900 mm3`** (raw `7922.145`).
  - Step 6 (`Extrude 1`, boss, Draft 5°): `20 x 20 x 20 mm`, exact **`volume 5247.895 mm3`** (`5247.895`).
  - Step 8 (`Sweep 1` after `Length 1` -> `30`, handle30): `about 32 x 42 x 4 mm`, **`about 826 mm3`** (demo compares within `10` of stale `V_HANDLE30=824.788`; trial raw `824.455`, corrected `825.573 ± 0.143`).
  - Step 9 (Undo -> `about 700 mm3`, `about 32 x 32 x 4 mm`; Redo -> `about 826 mm3`, `about 32 x 42 x 4 mm`; funnel and boss unchanged).
  - Step 11 (STL export): `3 bodies, 5638 triangles, 281984 bytes, 120.000 x 42.000 x 20.000 mm, 13968.5 mm3 enclosed` (within 1% of both `13994.828` and updated `13994.494`).
  - Step 12 (Reopen): same tree, `about 826 mm3` / `about 7900 mm3` / `volume 5247.895 mm3`, re-saved byte for byte.

---

## 7. One step to the side

All 23 side cases evaluated on both `main` (`87ddeb55`) and trial (`b4a50a95`) at the engine's door:
- **Arcs under `2°` (7 cases: `0.25°`, `0.5°`, `1.0°`, `1.5°` across `R=5..200`, `round`, `square`, `tube`, including thin `0.03` & `0.05`)**: all 7 built on trial, all within **`0.505` written steps** of hand V/A/C.
- **Chain of 30 arcs of `3°` (4 cases, 90° bend: `R5 round 0.5`, `R30 sq 1/3`, `R100 round 0.1`, `R30 tube 0.3`)**: all 4 built on trial, all within **`0.761` steps** (on `main`, `30×3° R30 sq 1/3` missed area by **`1.044` steps**; trial fixed it to **`0.504` steps**).
- **Short arcs on a hollow section (`tube`, 5 cases: `2° R30 0.3`, `3° R5 0.1`, `5° R30 0.5`, `6° R100 0.1`, `6° R5 0.5`)**: all 5 built on trial, all within **`0.529` steps**.
- **Short arcs with a Hole through them (3 cases: `5° R30 sq15` top through-hole Ø2, `6° R100 round10` blind end hole Ø3×4, `6° R100 sq10` top through-hole Ø2)**: all 3 built on trial, all within **`0.572` steps** of hand V/A/C.
- **Line + short `6°` arc + line whose ends are not tangent (4 cases)**:
  - Sharp kinks (`45°` with `s=10`, `60°` with `s=6`): **refused on both `main` and trial in identical words**: `"The path corner is too sharp for this profile. Lengthen a leg or round the corner."`
  - Gentle kinks (`10°` with `s=2`, `5°` with `s=1`): built on both `main` and trial; trial within **`0.434` steps** of hand V and A.

---

## 8. Changelog against the windows

Every sentence of the `Volume of a bent Sweep` entry in `CHANGELOG.md` was verified on today's builds (`main` `87ddeb55` and trial `b4a50a95`):
1. *"A bent Sweep now shows volume, area and centre within one step of the last digit shown in the bends we checked, including short arcs and chains of tangent arcs. The figures can show fewer digits where the tangent legs matter."* — True across all bends, short arcs, thin bars, and chains checked (Items 1, 7, and `sweep_measures`).
2. *"A quarter bend made of fifteen 6° arcs with a 5 mm bend radius and a 2.5 mm round bar now reads “about 38.6” for 38.553 mm³, previously “about 38.57”."* — Confirmed verbatim in hidden windows (`main`: `about 38.57 mm3`; trial: `about 38.6 mm3`; hand `38.553 mm³`).
3. *"The volume after a Hole also held one step in the drilled bend we checked."* — Confirmed (`hole_after_a_quarter_bend` passed, plus 3 short-arc Holes in Item 7).
4. *"A 20 mm square swept around a quarter circle of radius 30 mm has a volume of 18,849.556 mm³. It used to read “about 18,870”, off by more than two steps of 10. It now reads “about 18,900”, to the nearest 100."* — Re-confirmed verbatim in hidden windows of today's builds (`main` `87ddeb55`: `about 18870 mm3`; trial `b4a50a95`: `about 18900 mm3`).
5. *"The sections follow the arc except for the tangent legs at each end (ii-a), so an end stays square to the wall for a Fillet or Chamfer."* — Confirmed by code, `counts::later_faces_and_edges_stay_whole`, and Item 3b.
6. *Still open (`draftdoubt1`, `sweepfaces1`)* — Unchanged from first read (`curved_wall_volumes` pins `457.9` and `29310` for `draftdoubt1` and passes; `sweepfaces1` counts confirmed in first read and unchanged by rounds 2–3b).

---

## Owed runs (`reviewL` at `b4a50a95`, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

App tests (`sections::` and the seven guards) were run **last**, starting at `02:49:55 PST` and finishing at `02:52:12 PST`.

| Run | Start–End (PST) | Exit | Passed | Failed | Ignored | Real (s) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `cargo test --release --offline --no-fail-fast -p solid-engine` | `02:32:55`–`02:41:54` | `0` | `491` | `0` | `0` | `539.14` |
| `cargo test --release --offline --no-fail-fast -p solid-model --test sweep_measures --test sweep_loft_draft --test sketch_tools` | `02:43:00`–`02:44:37` | `0` | `73` (`44`+`21`+`8`) | `0` | `0` | `97.01` |
| `tools/gate/volumes.sh` | `02:45:14`–`02:47:08` | `0` | `39 bodies` | `0` | `0` | `114.50` |
| `tools/gate/demos.sh demos/v0.10.sh demos/v0.14.sh` | `02:47:40`–`02:49:24` | `0` | `2` (`v0.10`, `v0.14`) | `0` | `0` | `103.96` |
| `cargo test --release --offline --no-fail-fast -p solid -- sections::` | `02:49:55`–`02:50:03` | `0` | `19` | `0` | `0` | `7.97` |
| `cargo test --release --offline --no-fail-fast -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | `02:50:57`–`02:52:12` | `0` | `49` | `0` | `0` | `74.96` |

*(Plus unmodified `sh demos/v0.10.sh .../v010_out` at `02:53:17`–`02:53:33`, exit `0`, `PASS v0.10`, `16 s`, to capture step-by-step panel lines for Item 6.)*

---

## Window quits confirmed

- **52 reviewer hidden windows** (`50` in `second/run_windows.py`: `20` Item 1 + `12` Item 4 + `18` Item 5a, PIDs `92402`–`93152`; plus `2` in `second/check_changelog_sq20.py`, PIDs `8263`, `8281`) were each stopped solely with `solid-remote <pid> quit` and confirmed exited (`proc.poll() is not None`).
- All hidden windows opened by `demos/v0.10.sh` and `demos/v0.14.sh` exited cleanly on `PASS`.
- Final `pgrep -l solid` at `02:53:52 PST` showed zero of our `solid` app processes (only two other workers' test binaries `solid-10fe08cdd` and `solid-ef84cd113`).

---

## Probes not run

- **`solid-model` whole crate and `solid` whole crate**: excluded by brief (run once on the batch's trial).
- **Item 5b on `command` and `mesh_only` routes**: evaluated all 30 Fillets on `new` only (bent Sweeps always build via triangles, identical across routes as verified in `round3_misses.tsv` and Items 1 & 3b).
- **Remaining 21 of 27 coarsened rows in hidden windows**: checked 6 across all 4 op categories (end Chamfer, end Fillet, wall Chamfer, Shell) in hidden windows.
- **Remaining 18 of 21 unchanged and 5 of 8 partial Fillets in hidden windows**: checked 3 unchanged + 3 partial across `main`, trial, and probe in hidden windows, and measured all 30 at the engine's door (plus rim set-back on all 8 partial Fillets).
- **Full 3,600-arc sweep on `main`**: already run in first read; on trial it was executed inside `short_arcs::single_arcs_and_tangent_chains`.
