# chamfersize1, round 3 after N-501 ruling: hand-back

- **Branch / worktree:** `chamfersize1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
- **Base -> Head:** `afb7e81a` -> `baffe04f` (2 new commits: `b5102771`, `baffe04f`)
- **Start / end (`date`):** `Sat Dec 19 03:53:43 PST 2026` -> `Sat Dec 19 05:44:02 PST 2026`
- **Nothing under `vendor/csg_brep/` was modified. `ops::fillet` is untouched. No narrowing from Item 2 was added.**
- **All go-on rules passed before any source was committed.**

---

## 1. Measurement tables and counts against the go-on rule

All tables are saved beside this report in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/`.

### Item 2 — Large body cost row for the record (`round3_cost_large.tsv`)

Measured on `afb7e81a` (before Item 3, using counted thread CPU `makepad_hal::clock::thread_cpu_ns()`), 250 × 250 × 10 mm plate with a 23 × 23 grid of circular through holes (`r = 2.5 mm`, 529 holes), one `Size = 2` Chamfer on an outer top edge (`hand dV = 0.5 * 2^2 * 250 = 500.000000 mm³`):

| Body | Faces before -> after | `snap` (ms) | `blend` (ms) | `meas` (ms) | `meas / blend` | `matches_old_face` calls | Measured `dV` (mm³) | Hand `dV` (mm³) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `plate_23x23_circ_holes_250x250x10_r2.5_size2` | `535 -> 536` | `2.347` | `1159.304` | `253.912` | `0.219` | `286,760` (`536 × 535`) | `500.000000` | `500.000000` |

No narrowing was added to the branch, per N-501.

### Item 3 (a) & (b) — Continued bevels (`round3_continued2.tsv`, 24 rows)

Measured uncommitted before committing:

| Case | Hand V (mm³) | `1540feb7` exact / V | `afb7e81a` exact / V | With change exact / V (`dV`) | Max rail err / mid gap (mm) | Notes |
|---|---:|:---:|:---:|:---:|---:|---|
| `notch_w6_long_same_2_2` | `15716.000000` | `true` / `15716.000000` | `true` / `15716.000000` | `true` / `15716.000000` (`-1.82e-12`) | `0.000e+00` / `0.000e+00` | group (a) |
| `notch_w6_long_diff_2_3` | `15673.500000` | `true` / `15673.500000` | `true` / `15673.500000` | `true` / `15673.500000` (`+0.00e0`) | `0.000e+00` / `0.000e+00` | group (a) |
| `notch_w2_long_same_2_2` | `15852.000000` | `true` / `15852.000000` | `true` / `15852.000000` | `true` / `15852.000000` (`-1.82e-12`) | `3.997e-15` / `3.553e-15` | group (a) |
| `notch_w2_long_diff_2_3` | `15804.500000` | `true` / `15804.500000` | `true` / `15804.500000` | `true` / `15804.500000` (`-1.82e-12`) | `3.997e-15` / `3.553e-15` | group (a) |
| `notch_w2_short2_same_2_2` | `9882.000000` | `true` / `9882.000000` | **`false`** / `9882.000000` | **`true`** / `9882.000000` (`+0.00e0`) | `0.000e+00` / `0.000e+00` | group (a); fixed |
| `notch_w2_short2_diff_2_3` | `9872.000000` | `true` / `9872.000000` | `true` / `9872.000000` | `true` / `9872.000000` (`+0.00e0`) | `0.000e+00` / `0.000e+00` | group (a) |
| `notch_w2_short2_diff_2_1` | `9888.000000` | `true` / `9888.000000` | `true` / `9888.000000` | `true` / `9888.000000` (`-1.82e-12`) | `0.000e+00` / `0.000e+00` | group (a) |
| `notch_w1_short_same_2_2` | `4742.000000` | `true` / `4742.000000` | **`false`** / `4742.000000` | **`true`** / `4742.000000` (`+9.09e-13`) | `0.000e+00` / `0.000e+00` | group (a); fixed |
| `notch_w1_short_diff_2_3` | `4728.250000` | `true` / `4728.250000` | `true` / `4728.250000` | `true` / `4728.250000` (`+0.00e0`) | `3.997e-15` / `3.553e-15` | group (a) |
| `notch_w1_short_diff_2_1` | `4750.250000` | `true` / `4750.250000` | `true` / `4750.250000` | `true` / `4750.250000` (`-9.09e-13`) | `7.105e-15` / `3.553e-15` | group (a) |
| `b1_split_no_notch_same_2_2` | `7960.000000` | `true` / `7960.000000` | `true` / `7960.000000` | `true` / `7960.000000` (`+9.09e-13`) | `1.110e-15` / `0.000e+00` | `blend` (`tangent_propagate=1`) propagates across the vertex in feature 1 and makes **1 single bevel face** spanning `[0, 20]` (`faces_init=7`, `bevels_after_1=1`) |
| `b2_notch_narrow_w0.5_long_s2` | `7943.000000` | `true` / `7943.000000` | `true` / `7943.000000` | `true` / `7943.000000` (`+0.00e0`) | `0.000e+00` / `0.000e+00` | notch `w=0.5 < Size=2` |
| `b2_notch_narrow_w0.5_short_s2` | `3963.000000` | `true` / `3963.000000` | **`false`** / `3963.000000` | **`true`** / `3963.000000` (`+0.00e0`) | `3.997e-15` / `3.553e-15` | notch `w=0.5 < Size=2`; fixed |
| `b3_three_collinear_pieces_s2` | `7892.000000` | `true` / `7892.000000` | **`false`** / `7904.000000` | **`true`** / `7892.000000` (`-9.09e-13`) | `0.000e+00` / `0.000e+00` | 3 features in a row; fixed |
| `b4_corner_ortho_same_2_2` | `7922.666667` | `true` / `7922.666667` | `true` / `7922.666667` | `true` / `7922.666667` (`-9.09e-13`) | `3.997e-15` / `3.553e-15` | orthogonal corner, trims 1st bevel (`8000 - 80 + 8/3`) |
| `b4_corner_ortho_diff_2_3` | `7874.666667` | `true` / `7874.666667` | `true` / `7874.666667` | `true` / `7874.666667` (`+0.00e0`) | `0.000e+00` / `0.000e+00` | orthogonal corner (`8000 - 40 - 90 + 14/3`) |
| `b5a_circular_rim_2arc_noslot_s2` | `6165.899181` | `false` / `6283.185377` | `false` / `6283.185377` | `false` / `6283.185377` | `-` / `-` | 2-arc NURBS extrusion fails inside `blend` (`NoRoom`) identically on all three |
| `b5b_circular_rim_slotted_two_halves_s2` | `6049.951131` | `true` / `6049.950356` | `true` / `6049.950356` | `true` / `6049.950356` (`-7.76e-4`) | `1.110e-14` / `2.463e-14` | slotted R=10 cylinder, 2 rim halves as 2 features |
| `b5c_circular_rim_R3_slotted_halves_s1.5` | `514.249042` | `true` / `514.249420` | `true` / `514.249420` | `true` / `514.249420` (`+3.78e-4`) | `7.105e-15` / `1.019e-14` | slotted R=3 cylinder, 2 rim halves as 2 features |
| `b5d_circular_rim_R5_adj_quads_s2` | `1433.778797` | `true` / `1433.779333` | `true` / `1433.779333` | `true` / `1433.779333` (`+5.36e-4`) | `7.105e-15` / `5.617e-15` | adjacent 90° quadrants on same cone |
| `b6_concave_L_web_w2_s2` | `3124.000000` | `true` / `3124.000000` | `true` / `3124.000000` | `true` / `3124.000000` (`+0.00e0`) | `2.220e-15` / `0.000e+00` | concave inside of L (growing end faces) |
| `b6b_concave_L_web_w1_s2` | `3110.000000` | `true` / `3110.000000` | **`false`** / `3110.000000` | **`true`** / `3110.000000` (`+0.00e0`) | `2.220e-15` / `0.000e+00` | concave inside of L (`w=1`); fixed |
| `b7_chamfer_beside_fillet_w1_s2` | `4748.278760` | `true` / `4748.278759` | `true` / `4748.278759` | `true` / `4748.278759` (`-1.65e-7`) | `0.000e+00` / `0.000e+00` | Chamfer beside Fillet (`w=1`) |
| `b7b_chamfer_beside_fillet_w2_s2` | `9903.690260` | `true` / `9903.690259` | `true` / `9903.690259` | `true` / `9903.690259` (`-1.40e-6`) | `0.000e+00` / `0.000e+00` | Chamfer beside Fillet (`w=2`) |

### Item 3 (c) — All 795 edges of `round3_rails.tsv` and `round3_about.tsv`

| Check | Result | Go-on rule |
|---|---|:---:|
| Rows exact at `1540feb7` and right by hand in (a)+(b) | `23 / 23` exact with the change (fixing all 5 regressions on `afb7e81a`); `b5a` fails in `blend` identically on all three | pass |
| 20 wrong edges of `round3_rails.tsv` (`round3_lost.tsv`) | `0 / 20` became exact; all 20 remain refused with identical verdicts | pass |
| Facade + Review CB 15-digit rail comparison (`afb7e81a` vs change) | `37 / 37` edges byte-identical to 15 decimal places (`diff` empty) | pass |
| Engine 12 Chamfer suites 15-digit rail comparison (`afb7e81a` vs change) | `103 / 103` edges byte-identical to 15 decimal places (`diff` empty) | pass |
| Tracked 235 `.solid` files rail & scan comparison | `384 / 384` unique cached edges matched `round3_rails.tsv` to the last digit (`0` unmatched); full 235-file scan byte-identical (`61,698 B`) to `tracked_round3_final.tsv` | pass |
| `round3_about.tsv` (10 approximate bodies) | Unchanged (all 10 remain approximate with identical outputs) | pass |

---

## 2. Commits (`afb7e81a..HEAD`)

1. **`b5102771`** — **Exact chamfer: refuse untargeted edges and keep target on zero normal (N-497, N-501)**
   - `vendor/csg_brep_model/src/ops.rs`: added `CHAMFER_UNTARGETED_REFUSAL` (`"an exact chamfer needs an edge between two measurable faces"`); `chamfer_prepare` refuses with it whenever `inspect_chamfer_edge` returns `Ok(None)`; added unit test `ops::chamfer_verdict_tests::zero_normal_sample_keeps_target_and_unmeasured_face_is_refused`.
   - `vendor/csg_brep_model/src/tess.rs`: in `inspect_chamfer_edge`, a zero-length normal (`l1 <= 1e-30 || l2 <= 1e-30`) now `break`s out of the early angle loop only and keeps `Ok(Some(target))`; in `snapshot_chamfer_faces`, replaced `targets.retain_mut` with explicit refusal `Err(BrepError::Kernel(CHAMFER_UNTARGETED_REFUSAL.into()))` if either face cannot be snapshotted.
   - `vendor/csg_brep_model/tests/chamfer_size.rs`: added `untargeted_edges_are_refused_in_plain_words` (cylinder vertical seam edge, cylinder top rim + vertical seam edge, open sheet boundary edge, box edge with missing face surface).
2. **`baffe04f`** — **Exact chamfer: match surviving faces by unpadded symmetric box containment (N-501)**
   - `vendor/csg_brep_model/src/tess.rs`: removed `pad = size * 2.0 + 1e-2` from `measure_chamfer_rails` and `matches_old_face`; snapshotted each pre-blend face's interior point `p_int` in `ChamferOldFace`; added `point_in_box` using the existing `MATCH_DIST` (`1e-5`) and checked `point_in_box(p_int, old.bbox_min, old.bbox_max, MATCH_DIST) || point_in_box(old.p_int, after_min, after_max, MATCH_DIST)` while leaving `MATCH_DIST`, `MATCH_COS`, and the surface/normal check untouched (no new number, no `face_classify_uv`).
   - `vendor/csg_brep_model/tests/chamfer_size.rs`: added `continued_bevels_stay_exact_with_rails_at_size_and_hand_volume` covering all 10 notch rows, narrow notch `w=0.5`, split no-notch edge, 3 collinear pieces, orthogonal corner bevels (same and different Sizes), circular rim halves (R=10 and R=3), concave L continued (growing end faces, `w=2` and `w=1`), and Chamfer beside a Fillet (`w=1` and `w=2`), asserting exact build, volume against hand figure, and both rails at Size.

**Changelog:** Unchanged. The continued bevel was never refused on `main`, and untargeted edges (seam/sheet/missing-surface) cannot be picked for Chamfer in the app and change 0 tracked parts/volumes/tests.

---

## 3. Tests and take-outs (exact panic lines; tree restored clean after each)

### Take-out 1 (Item 1): missing-target refusal removed (`chamfer_prepare` + `snapshot_chamfer_faces`) and zero-normal `break` reverted to `return Ok(None)`

- **Facade (`chamfer_size::untargeted_edges_are_refused_in_plain_words`):** 0 passed, **1 failed**:
  - `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:853:13: cylinder seam err = blend::fillet_executive::p2: upstream status 1007`
- **Facade lib (`ops::chamfer_verdict_tests::zero_normal_sample_keeps_target_and_unmeasured_face_is_refused`):** 2 passed, **1 failed**:
  - `panicked at vendor/csg_brep_model/src/ops.rs:1107:9: zero-length normal at a sample must end early check only and keep the target`

### Take-out 2 (Item 3): `pad = size * 2.0 + 1e-2` put back in `tess.rs` (`b5102771`'s `tess.rs`)

- **Facade (`chamfer_size::continued_bevels_stay_exact_with_rails_at_size_and_hand_volume`):** 0 passed, **1 failed**:
  - `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:26:76: called Result::unwrap() on an Err value: Kernel("an exact chamfer could not keep the requested size along both faces")`

---

## 4. Final verification runs on head `baffe04f`

All run offline, release, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one heavy run at a time:

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size` | 0 | 12 | 0 | 0 | 12.87 |
| `cargo test --release --offline -p makepad-csg-brep-model --lib chamfer_verdict_tests` | 0 | 3 | 0 | 0 | 0.01 |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 476 | 0 | 0 | 527 (466.02 summed test s) |
| 235-file tracked scan (`scan_all_tracked_chamfer_files`) -> `tracked_n501_final.tsv` | 0 | 1 | 0 | 0 | 234.01 (239 wall) |
| `tools/gate/volumes.sh` (`39 bodies compared, 0 not compared, all as recorded`; `297.1 s` CPU; same 18 over 5 s) | 0 | 39 | 0 | 0 | 330 |
| `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` (includes 900 s idle test) | 0 | 61 | 0 | 10 | 2456 (2446.46 summed test s) |

- **Tracked scan comparison:** `tracked_n501_final.tsv` is **byte-for-byte identical** (`cmp -s`, `61,698` bytes) to `tracked_round3_final.tsv`: 235 files, 249 Chamfer rows, 234 `exact_90_only` (max spread `1.563194019e-13°`), 0 `EXACT_NON90`, 0 `approximate`, 1 `suppressed`, 14 `failed/err`.

---

## 5. What was not run

- App crate (`-p solid`), app source guards, and `tools/gate/demos.sh` on the merged tree (the architect's, per brief).
- No `solid` application window was started.

---

## 6. Git state (`Sat Dec 19 05:44:02 PST 2026`)

`git log --oneline afb7e81a..HEAD`:
```
baffe04f Exact chamfer: match surviving faces by unpadded symmetric box containment (N-501)
b5102771 Exact chamfer: refuse untargeted edges and keep target on zero normal (N-497, N-501)
```

`git status --short`:
```
(empty)
```
