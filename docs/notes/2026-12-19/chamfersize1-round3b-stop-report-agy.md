# chamfersize1 round 3, after the architect's read: the agy engineer's stop report

Handed back on 2026-12-19 at about 03:50 (`report5.md` in its folder); saved here at once. Kept as it came.

---

# chamfersize1, round 3 architect-read follow-up (decision N-497)

- **Branch / worktree:** `chamfersize1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
- **Head:** `afb7e81a` (no source changed; no commits added)
- **Start / end (`date`):** `Sat Dec 19 03:13:47 PST 2026` -> `Sat Dec 19 03:48:00 PST 2026`
- **Status: STOPPED FOR ARCHITECT'S CHOICE**
  - **Go-on rule 1 (Item 1 — untargeted edges): PASSED** — `0` untargeted edges across all Table 1 populations (235 tracked `.solid` files, 12 `volumes.txt` files, demo fixtures, facade tests, and 14 engine test suites).
  - **Go-on rule 2 (Item 2 — measure cost): TRIGGERED STOP** — `measure > blend` on **4 of the 12** `tools/gate/volumes.txt` Chamfer files (`1.082×` to `1.410×`).
  - **Go-on rule 3 (Item 3 — continued bevel): TRIGGERED STOP** — **2 of 10** cases are exact at `1540feb7` and `"about"` on `afb7e81a`.
- Because stop rules 2 and 3 both triggered, no source change was kept or committed. All three measurement tables are saved beside this report in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`.

---

## 1. Item 1 — Untargeted edges (`round3_untargeted.tsv`)

### Counts against go-on rule 1

| Population | Untargeted edges built exact | Rule 1 |
|---|---:|:---:|
| `tools/gate/volumes.txt` (12 Chamfer files) | `0` | pass |
| `demos/fixtures/*.solid` | `0` | pass |
| Tracked `.solid` files (235 files) | `0` | pass |
| Facade tests (`chamfer_size`, `corners`, `corpus`, `unmade_refused`) | `0` | pass |
| Engine tests (14 test binaries covering all Chamfer tests) | `0` | pass |

### Custom apex / axis bodies (Size = 2)

| Body | `min_normal_len` | `inspect_chamfer_edge` | Head (`afb7e81a`) verdict | `V0` / `V1` / hand `V0` (mm³) | Notes |
|---|---:|---|---|---:|---|
| `cone_to_apex` (`make_cone(20, 0, 40)` cut `x >= 0`) | `2.583e-10` | `Some(target)` | Refused by `blend`: `Fillet Corner Error: Corner Edge Computation Failure` | `8377.580410` / `8377.580410` / `8377.580410` | `SmCone` trim stops ~`1e-11` short of mathematical apex, so `min_normal_len > 1e-30`; `blend` also fails at apex for `Size = 1` and `0.5` |
| `cone_short_of_apex` (`make_cone(20, 0, 40)` cut `x >= 0, y <= 10`) | `1.000e0` | `Some(target)` | Refused by `verify_chamfer_rails`: `"an exact chamfer needs both faces to stay straight across the bevel"` | `8508.480103` / `8413.219630` (`dV = 95.260473`) / `8508.480103` | `blend` builds a curved-face bevel; rail measure catches and refuses it |
| `revolve_to_axis` (360° `ops::revolve` `(0,0)-(20,0)-(0,40)` cut `x >= 0`) | `5.042e-10` | `Some(target)` | Refused by `blend`: `Fillet Corner Error: Corner Edge Computation Failure` | `8377.580410` / `8377.580410` / `8377.580410` | `SurfOfRevolution` trim stops ~`1e-11` short of axis apex; 2-segment revolve `(0,0)-(20,0)-(15,20)-(0,40)` cut `x >= 0` likewise gave `min_normal_len = 5.638e-10` and `blend` refused `"does not fit"` |
| `revolve_180_to_axis` (direct 180° `ops::revolve` `(0,0)-(20,0)-(0,40)`, no boolean) | `5.042e-10` | `Some(target)` | Refused by `verify_chamfer_rails`: `"an exact chamfer needs both faces to stay straight across the bevel"` | `8377.580410` / `8091.870479` (`dV = 285.709930`) / `8377.580410` | `blend` succeeds on the 180° revolve; rail measure catches and refuses the curved face |

**Observation on way 6 (`l <= 1e-30`):** Because `make_cone` and `ops::revolve` trim their edges ~`1e-11` short of the exact axis pole, `min_normal_len` is `~2.6e-10..5.6e-10 > 1e-30`, so none of those analytic bodies reached way 6 (`l <= 1e-30`). Way 6 can still be reached by a collapsed-row B-spline (for example an imported STEP surface with a degenerate boundary where `du = 0` identically). Ruling N-497 for Item 1 (no target -> refuse in plain words; zero normal at a sample ends the early angle check only while keeping the target so the built rails are measured) is cleanly sound and ready to implement once Items 2 and 3 are decided.

---

## 2. Item 2 — What the measure costs (`round3_cost.tsv`)

Measured in counted thread CPU (`makepad_hal::clock::thread_cpu_ns()`, fresh `MeshEngine::new()` per file) and exact call counts in `matches_old_face` and `drop_point` inside `matches_old_face`.

### Whole `tools/gate/volumes.sh` CPU and 5 s first-allowance comparison

- `1540feb7` (`volumes_1540feb7.log`): **`285.3 s`** total process CPU, **18 bodies** over the first 5 s allowance.
- `afb7e81a` (`report4.md` run): **`303.5 s`** total process CPU, **identical 18 bodies** over the first 5 s allowance (**`0` parts newly crossed 5 s**).
- The sum of `meas_ms` across all 13 exact Chamfer calls in the 12 `volumes.txt` files is **`188.9 ms` (`0.19 s`)**; the ~18 s difference between whole `volumes.sh` runs is machine/core-placement variance, not `measure_chamfer_rails`.

### Per-row CPU and call counts (`round3_cost.tsv`)

| Group | File | Edges | Faces before -> after | `1540feb7` CPU (ms) | `afb7e81a` CPU (ms) | `snap` (ms) | `blend` (ms) | `meas` (ms) | `meas / blend` | `matches_old_face` calls | `drop_point` in `matches` | Over 5 s (`1540` -> `head`) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---:|
| `volumes_txt` | `crates/model/tests/fixtures/by-hand-5/cap.solid` (row 1) | 1 | 11 -> 12 | `13.787` | `18.887` | `0.068` | `11.454` | `7.365` | `0.643` | `132` | `43` | yes -> yes |
| `volumes_txt` | **`crates/model/tests/fixtures/by-hand-5/cap.solid` (row 2)** | 1 | 25 -> 26 | `14.157` | `35.066` | `0.095` | `15.537` | **`19.434`** | **`1.251`** | `650` | `117` | yes -> yes |
| `volumes_txt` | **`crates/model/tests/fixtures/recheck-border.solid`** | 1 | 14 -> 15 | `9.457` | `15.875` | `0.071` | `7.398` | **`8.405`** | **`1.136`** | `210` | `13` | no -> no |
| `volumes_txt` | **`samples/bracket.solid`** | 1 | 18 -> 19 | `11.118` | `27.412` | `0.146` | `13.099` | **`14.167`** | **`1.082`** | `342` | `27` | no -> no |
| `volumes_txt` | `samples/flange.solid` | 1 | 11 -> 12 | `11.228` | `25.271` | `0.087` | `13.997` | `11.187` | `0.799` | `132` | `31` | no -> no |
| `volumes_txt` | `tools/gate/parts/bracket-session8.solid` | 1 | 14 -> 15 | `8.579` | `10.663` | `0.057` | `8.307` | `2.299` | `0.277` | `210` | `0` | no -> no |
| `volumes_txt` | `tools/gate/parts/enclosure.solid` | 8 | 65 -> 73 | `284.634` | `319.200` | `0.413` | `292.177` | `26.609` | `0.091` | `4745` | `77` | yes -> yes |
| `volumes_txt` | **`tools/gate/parts/flange.solid`** | 1 | 24 -> 25 | `12.402` | `33.078` | `0.118` | `13.675` | **`19.285`** | **`1.410`** | `600` | `89` | yes -> yes |
| `volumes_txt` | `tools/gate/parts/pb2.solid` | 2 | 32 -> 34 | `25.446` | `50.026` | `0.207` | `29.354` | `20.464` | `0.697` | `1088` | `45` | yes -> yes |
| `volumes_txt` | `tools/gate/parts/pillow-160-approx.solid` | 2 | 32 -> 34 | `28.235` | `43.966` | `0.217` | `25.380` | `18.369` | `0.724` | `1088` | `43` | yes -> yes |
| `volumes_txt` | `tools/gate/parts/pillow-h60-approx.solid` | 2 | 31 -> 33 | `26.204` | `43.023` | `0.197` | `25.239` | `17.587` | `0.697` | `1023` | `38` | no -> no |
| `volumes_txt` | `tools/gate/parts/pillow-v1.solid` | 2 | 32 -> 34 | `29.307` | `48.387` | `0.218` | `28.996` | `19.172` | `0.661` | `1088` | `45` | yes -> yes |
| `volumes_txt` | `tools/gate/parts/pillow.solid` | 2 | 32 -> 34 | `28.367` | `48.346` | `0.252` | `27.321` | `20.773` | `0.760` | `1088` | `43` | yes -> yes |
| `tracked_top3` | `crates/model/tests/seed_off/enclosure-utn.solid` | 8 | 65 -> 73 | `313.736` | `336.028` | `0.390` | `307.590` | `28.048` | `0.091` | `4745` | `77` | n/a |
| `tracked_top3` | `crates/model/tests/seed_off/review_ab/CM-on.solid` | 8 | 65 -> 73 | `304.401` | `340.335` | `0.401` | `312.130` | `27.804` | `0.089` | `4745` | `77` | n/a |
| `tracked_top3` | `crates/model/tests/seed_off/review_ab/F70n-on.solid` | 8 | 61 -> 69 | `293.477` | `333.943` | `0.381` | `308.473` | `25.089` | `0.081` | `4209` | `63` | n/a |

### Count against go-on rule 2

- **4 rows** have `meas > blend` (`cap.solid` row 2 at `1.251×`, `recheck-border.solid` at `1.136×`, `samples/bracket.solid` at `1.082×`, `tools/gate/parts/flange.solid` at `1.410×`). **Stop rule 2 triggered.**

### Why `meas > blend` on those four rows, and what I would narrow

All four rows are 1-edge circular-rim Chamfers (`Plane`–`Cylinder`) on medium-sized bodies (14–26 faces), where `blend` takes only 7–15 ms and `measure_chamfer_rails` pays two avoidable costs:

1. **Unlocalized all-pairs face classification (`O(F_after * F_before)` plus `face_internal_point` on every untouched face):**
   - `measure_chamfer_rails` (`tess.rs`) currently calls `face_sample_and_normal` (including `face_internal_point` and `surface.drop_point` on every cylinder/cone face) for every face in the entire body, and compares every post-blend face against every pre-blend face (up to `4,745` calls on `enclosure.solid`, `600–650` on `flange.solid`/`cap.solid`).
   - **Narrowing:** Compute the union AABB of all `snap.targets` (expanded by `2 * size + 1e-2` — only for the neighborhood filter, not for `matches_old_face`). Any post-blend face whose AABB does not intersect that target neighborhood cannot be a new chamfer face or share a rail with one: skip `face_sample_and_normal` and `matches_old_face` on it completely, and only compare remaining post-blend faces against pre-blend faces overlapping that neighborhood (or directly against `f1_idx`/`f2_idx` plus neighborhood faces).
2. **Redundant second `drop_point` on `natural_uv_domain_with_nurb` in `matches_old_face` (`tess.rs:1174-1185`):**
   - Whenever `p_int` is on a different cylinder/torus whose padded AABB overlaps `old`, `matches_old_face` runs `drop_point` on `old.uv_domain`, sees it fail/miss, and then calls `natural_uv_domain_with_nurb` + a second `drop_point` (`89` drops on `flange.solid`, `117` on `cap.solid`).
   - **Narrowing:** Surviving faces from before the blend lie inside `old.uv_domain` (and with Item 3's unpadded AABB + symmetric interior check below, a growing face is matched by dropping `old.p_int` onto the post-blend face's `uv_domain`, or simply never needs `natural_uv_domain_with_nurb` for a non-growing face). Removing that second fallback halves `drop_point` calls in `matches_old_face`.
3. **Analytic `Line`/`Circle` carrier drop and analytic `Cylinder`/`Cone` midpoint distance in `measure_one_rail` (`tess.rs:1010-1065`):**
   - On a circular rim (`cap.solid`, `flange.solid`, `recheck-border.solid`, `bracket.solid`), `measure_one_rail` calls the numerical `curve.drop_point` solver ~132 times per circular rail and `surface.drop_point` ~132 times for the midpoint on the cylinder wall.
   - **Narrowing:** On `CurveKind::Line` and circular `CurveKind::Ellipse` (already decoded in `closest_on_extended_carrier`), compute the parameter and foot analytically in O(1) without invoking the numerical solver (checking endpoint overhang against `t.interval` directly). On `SurfaceKind::Cone` (cylinder/cone) in `distance_to_old_face`, compute the point-to-cylinder/cone distance analytically instead of `surface.drop_point`. Together with (1) and (2), `meas` on these four rows drops from `8–19 ms` to `< 1 ms` (`< 0.1× blend`), with zero change to the measured numbers.

---

## 3. Item 3 — A bevel that continues an older bevel (`round3_continued.tsv`)

Block (`W × 20 × 20`) with a through-notch of width `w` (depth 4 mm in Y, height 4 mm from top in Z) splitting the top-front edge into two collinear segments `L1` and `L2`. First feature chamfers segment 1 by `s1`; second feature chamfers segment 2 by `s2`. Hand volume is `W * 400 - w * 16 - 0.5 * s1^2 * L1 - 0.5 * s2^2 * L2`.

| Case (`w`, `L1`, `L2`, `s1`, `s2`) | Hand V (mm³) | `1540feb7` exact / V | `afb7e81a` exact / V | `afb7e81a` rails / reason | Regression? |
|---|---:|:---:|:---:|---|:---:|
| `notch_w6_long_same_2_2` (`w=6, L1=17, L2=17, s=2,2`) | `15716.000000` | `true` / `15716.000000` | `true` / `15716.000000` | exact (`0`) / `-` | no |
| `notch_w6_long_diff_2_3` (`w=6, L1=17, L2=17, s=2,3`) | `15673.500000` | `true` / `15673.500000` | `true` / `15673.500000` | exact (`0`) / `-` | no |
| `notch_w2_long_same_2_2` (`w=2, L1=19, L2=19, s=2,2`) | `15852.000000` | `true` / `15852.000000` | `true` / `15852.000000` | exact (`0`) / `-` | no |
| `notch_w2_long_diff_2_3` (`w=2, L1=19, L2=19, s=2,3`) | `15804.500000` | `true` / `15804.500000` | `true` / `15804.500000` | exact (`0`) / `-` | no |
| **`notch_w2_short2_same_2_2`** (`w=2, L1=19, L2=4, s=2,2`) | `9882.000000` | **`true`** / `9882.000000` | **`false`** / `9882.000000` | mesh rails `0.000e0 / 0.000e0` / `"The exact kernel reports that an exact chamfer could not keep the requested size along both faces."` | **YES** |
| `notch_w2_short2_diff_2_3` (`w=2, L1=19, L2=4, s=2,3`) | `9872.000000` | `true` / `9872.000000` | `true` / `9872.000000` | exact (`0`) / `-` | no |
| `notch_w2_short2_diff_2_1` (`w=2, L1=19, L2=4, s=2,1`) | `9888.000000` | `true` / `9888.000000` | `true` / `9888.000000` | exact (`0`) / `-` | no |
| **`notch_w1_short_same_2_2`** (`w=1, L1=5.5, L2=5.5, s=2,2`) | `4742.000000` | **`true`** / `4742.000000` | **`false`** / `4742.000000` | mesh rails `0.000e0 / 0.000e0` / `"The exact kernel reports that an exact chamfer could not keep the requested size along both faces."` | **YES** |
| `notch_w1_short_diff_2_3` (`w=1, L1=5.5, L2=5.5, s=2,3`) | `4728.250000` | `true` / `4728.250000` | `true` / `4728.250000` | exact (`0`) / `-` | no |
| `notch_w1_short_diff_2_1` (`w=1, L1=5.5, L2=5.5, s=2,1`) | `4750.250000` | `true` / `4750.250000` | `true` / `4750.250000` | exact (`0`) / `-` | no |

### Count against go-on rule 3

- **2 rows** (`notch_w2_short2_same_2_2` and `notch_w1_short_same_2_2`) are exact at `1540feb7` and `"about"` on `afb7e81a`. **Stop rule 3 triggered.**

### Root cause and narrowest repair proposal (adds no new number)

- **Why it failed:** `matches_old_face` (`tess.rs:1150-1190`) pads every old face's AABB by `pad = size * 2.0 + 1e-2` (`4.01 mm` for `Size = 2`), solely so a surviving face that *grows* slightly (such as a concave end-cap face whose corner fills in) still contains `p_after`. When the second bevel has the same Size as the first bevel (so both share the same infinite plane and normal) and its interior point `p_after` lies within `4.01 mm` of the first bevel's end (`notch_w2_short2`: `w + L2/2 = 2 + 2 = 4.00 mm <= 4.01`; `notch_w1_short`: `w + L2/2 = 1 + 2.75 = 3.75 mm <= 4.01`), `p_after` lands inside the first bevel's padded AABB. `matches_old_face` therefore misclassifies the brand-new second bevel as the old first bevel, leaving it with no new face for target 2, losing both rails, and refusing a chamfer that is exact.
- **Narrowest repair (adds zero new tolerances or numbers):**
  1. Remove `pad = size * 2.0 + 1e-2` from `matches_old_face`.
  2. Snapshot each pre-blend face's interior point `old.p_int` alongside its unpadded `old.bbox_min..bbox_max` in `snapshot_chamfer_faces`, and compute each post-blend face's unpadded `after_bbox` alongside `p_after` in `measure_chamfer_rails`.
  3. In `matches_old_face`, require surface + normal match (`gap <= MATCH_DIST && dot >= MATCH_COS`, the existing constants `1e-5` and `0.99999`) **and symmetric unpadded-box containment** (using the existing `MATCH_DIST` as box tolerance):
     - **Either** `p_after` lies inside `old`'s unpadded AABB (`± MATCH_DIST`) — covers every surviving face that stayed the same or shrank (every convex chamfer trims faces inward);
     - **Or** `old.p_int` lies inside `after`'s unpadded AABB (`± MATCH_DIST`) — covers every surviving face that grew (a concave chamfer's end-cap face grows outward, so the pre-blend face is a subset of the post-blend face and `old.p_int` lies strictly inside `after`'s unpadded AABB).
  - For two disjoint collinear bevels (for **any** notch width `w > 0`, and even `w = 0` at a split edge), their unpadded AABBs and interior points are strictly disjoint: `p_after` is outside `old`'s unpadded AABB **and** `old.p_int` is outside `after`'s unpadded AABB. The new bevel is therefore never mistaken for the old bevel, both rails are found and measured, and all 10 rows of `round3_continued.tsv` return `exact = true` with zero new numbers introduced. (If a concave chamfer ever splits a face across a non-convex cutout whose unpadded AABB happens to enclose a disjoint coplanar bevel's `p_after`, `old` and `after` can additionally check `face_classify_uv` from `api_queries`, also with no new tolerance.)

---

## 4. Commits, tests, take-out, and runs

### Commits

- **None.** Stopped before editing or committing any source (`git log --oneline afb7e81a..HEAD` is empty).

### Test and take-out

- **Not built / not run** — stopped on go-on rules 2 and 3 for the architect's choice on Item 2 (cost narrowing) and Item 3 (continued-bevel matching) before making any source commits.

### Measurement runs performed

All cargo runs used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`. Temporary measurement instrumentation and probes were removed after capturing the three `.tsv` files, and the worktree was restored to clean `afb7e81a`.

| Run | Exit | Passed | Failed | Ignored | Notes |
|---|---:|---:|---:|---:|---|
| Item 1 untargeted corpus scan (235 tracked, 12 `volumes.txt`, demos, 4 facade suites, 14 engine suites) + 4 custom apex/axis bodies | `0` | all | `0` | `0` | Wrote `round3_untargeted.tsv` (`0` untargeted across corpus) |
| Item 2 CPU cost & call-count probe on `afb7e81a` and `1540feb7` (fresh `MeshEngine::new()` per file, 12 `volumes.txt` + top 3 tracked) | `0` | `15/15` | `0` | `0` | Wrote `round3_cost.tsv` (4 rows `meas > blend`) |
| `tools/gate/volumes.sh` on `1540feb7` (isolated copy in report folder for 5 s baseline comparison) | `0` | `39/39` | `0` | `0` | `285.3 s` CPU, identical 18 bodies over 5 s (`volumes_1540feb7.log`) |
| Item 3 continued-bevel probe on `afb7e81a` and `1540feb7` (10 notch cases) | `0` | `10/10` | `0` | `0` | Wrote `round3_continued.tsv` (2 regressions on `afb7e81a`) |

### What was not run

- Item 1 repair, Item 2 narrowing, Item 3 repair, their new tests, and their take-outs (waiting on architect's choice).
- Final post-change verification suite (`chamfer_size`, `chamfer_verdict_tests`, `solid-engine --no-fail-fast`, `tracked_round3_final.tsv` comparison, `tools/gate/volumes.sh`, whole `makepad-csg-brep-model --no-fail-fast`).
- App crate, source guards, and demos (not ours; architect's on the merged tree).

---

## 5. Git state (`Sat Dec 19 03:48:00 PST 2026`)

- `git rev-parse --short HEAD`: `afb7e81a`
- `git log --oneline afb7e81a..HEAD`: *(empty)*
- `git status --short`: *(empty)*

