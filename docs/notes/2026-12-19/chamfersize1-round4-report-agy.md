# chamfersize1, round 4 (law C (d), N-511): the agy engineer's report

Handed back on 2026-12-19 at 09:38; saved here at once. Kept as it came (`report.md` in its folder). The run ended once at 08:15 on a refused command and was resumed in the same conversation at 08:17 (N-518).

---

# chamfersize1, round 4 hand-back (decision N-511)

- **Branch / worktree:** `chamfersize1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
- **Base -> Head:** `baffe04f` -> `9c3f1dfd` (`9d13d6ac` merge of `main`, plus 4 commits: `99de5abf`, `e927ae4b`, `355baa29`, `9c3f1dfd`)
- **Start / end (`date`):** `Sat Dec 19 07:40:35 PST 2026` -> `Sat Dec 19 09:36:36 PST 2026`
- **Nothing under `vendor/csg_brep/` was modified. `ops::fillet` is untouched. `tools/gate/volumes.txt` is unchanged. No tolerances were changed (`CHAMFER_RAIL_TOL = 1e-6`, `MATCH_DIST = 1e-5`, `MATCH_COS = 0.99999`, `PER_SPAN = 33`).**

---

## 1. Population table (`round4_population.tsv`) and go-on check

Generated from lists and built through the engine's door (`MeshEngine`, using `Solid::Chamfer` and `Document::from_json` -> `solid_of` for the reviewer's parts), 122 cells across all required stocks (box, thin box, box with Fillet R = 1, 2, 3, 5, two parallel Fillets, box with Chamfer C = 3 and collinear notches, vertex-split edges symmetric/asymmetric/notch-elsewhere/split-face, concave L, 60°/120°/150° convex & concave prisms and narrow 60° prism, cylinder & thin cylinder & cone rims, Hole rim, outer & inner slots, shaft with flat, Pattern & Mirror, good+bad multi-edge picks, and all 5 reviewer parts from `review-cb-chamfersize1-read2-evidence/`). Saved beside this report in `round4_population.tsv` (alongside `pop_main.tsv`, `pop_head.tsv`, `pop_change.tsv`, `round4_pop_probe.rs`, `summarize_pop.py`).

### Counts against the go-on rule (122 cells)

| Verdict | On head (`9d13d6ac`) | With Law C (d) (`9c3f1dfd`) | Go-on rule |
|---|---:|---:|:---:|
| `kept` (exact & right on `main`, exact & equal here) | 58 | **74** | — |
| `lost` (exact & right on `main`, not exact here) | 16 | **0** | **PASS (`0`)** |
| `fixed` (wrong exact on `main`, exact & right by hand here — non-90° constant angles) | 10 | **10** | — |
| `gained` (not exact on `main`, exact & right by hand here — `prism_narrow60_w3_s2`, `s3`) | 1 | **2** | — |
| `caught` (wrong exact on `main`, refused by measured rail here) | 7 | **7** | **PASS (0 let through)** |
| `not_exact_both` (approx or refused on both `main` and here) | 29 | **28** | — |
| `wrong` (exact here and off hand figure — `rev_ac0.05`, Finding 2 inherited from `main`) | 1 | **1** | queued as `chamfermid1` |
| **Total** | **122** | **122** | — |

### The 16 cells `lost` on head — all 16 recovered (`0 lost`)

- **8 Fillet `Size == R` tangent-chain cells (recovered by (d1), all with `unmeasured = 0`):**
  `box_fillet_r1_chain_s1` (`7976.184364`), `box_fillet_r3_chain_s3` (`7794.234502`), `box_fillet_r5_chain_s5` (`7452.249235`), `box_2fillet_r3_chain5_s3` (`7678.469005`), `box_fillet_r3_both_chains_s3` (`7627.097336`), `pattern_2x_fil3_ch3` (`15588.469005`), `mirror_keep_fil3_ch3` (`15588.469005`), `rev_fil3_3` (`7794.234502`).
  *(Note: `box_fillet_r2_chain_s2` and `slot_boss_r5_s5` both pass `ops::chamfer` with our change and then hit `main`'s own `"the exact surface failed its triangle check"`, matching `main` rather than being refused by the rail measure.)*
- **5 vertex-split edge cells (recovered by (d2), all with `unmeasured = 0`):**
  `split_vertex_sym_s1` (`7990`), `split_vertex_sym_s2` (`7960`), `split_vertex_sym_s5` (`7750`), `split_vertex_sym_plus_back_s2` (`7920`), `split_vertex_asym_s2` (`7960`).
- **3 `Size == face_width` consumed-face cells (recovered by (d3), `unmeasured = 1`):**
  `thin_box_w4_s4` (`1440`), `L_concave_s10` (`7000`), `cyl_thin_h3_s3` (`688.008791`).

### Named cells: the 1 `wrong` cell and the 4 cells with an unmeasured target

| Cell | Hand V (mm³) | `main` | Head (`9d13d6ac`) | With change (`unmeasured`) | Why |
|---|---:|---|---|---|
| `rev_ac0.05` (`ac0.05.solid.unchecked`) | `19960.215304` | exact `19960.000000` | exact `19960.000000` (`wrong`) | exact `19960.000000` (`0`, `wrong`) | Review CB Finding 2 (midpoint aliasing on imported wall returning to tangent plane at `y = 0, 1, 2`); inherited from `main`, queued as `chamfermid1` (N-511). |
| `thin_box_w4_s4` (`20×4×20`, `Size = 4`) | `1440.000000` | exact `1440.000000` | err (`lost`: rail-size refusal) | exact `1440.000000` (`1`, `kept`) | `Size == face_width` completely consumes the 4 mm front face; surviving bottom rail is measured at `4.000000` mm (Pass 3), consumed side stands unmeasured (d3). |
| `L_concave_s10` (L arm `10`, `Size = 10`) | `7000.000000` | exact `7000.000000` | err (`lost`: rail-size refusal) | exact `7000.000000` (`1`, `kept`) | `Size == arm_width` completely consumes both 10 mm inner faces; stands unmeasured (d3). |
| `cyl_thin_h3_s3` (`R = 10, H = 3`, `Size = 3`) | `688.008791` | exact `688.008791` | err (`lost`: rail-size refusal) | exact `688.008791` (`1`, `kept`) | `Size == height` completely consumes the 3 mm cylinder wall; surviving top cap rail is measured at `3.000000` mm (Pass 3), consumed wall stands unmeasured (d3). |
| `prism_narrow60_w3_s3` (`60°`, `w = 3`, `Size = 3`) | `77.942286` | err (ball radius 3 fails blend) | err (`not_exact_both`: scaled ball builds, rail measure refuses) | exact `77.942286` (`1`, `gained`) | Layer A scales radius to `3·tan(30°) = 1.732`, consuming both 3 mm faces into the exact triangular prism; stands unmeasured (d3). |

### Go-on checks 2 & 3

- **Nothing caught by a measured rail on head was let through:** all 7 `caught` cells in `round4_population.tsv` (`shaft_flat_h0_s1/2/4`, `shaft_flat_h10_s1/2/4`, `rev_high0.01`), `shaft_flat_h10_good_and_bad_s2`, `rev_multi`, all cut cylinders/spheres/torus/bent sweep cap (`curved_across_bevel_cuts_are_refused_by_rail_measure`), `high0.0005`..`high0.01`, and `probe_a` returning-trim stay refused by positive measured evidence.
- **235 tracked `.solid` parts (`tracked_round4_final.tsv`):** `cmp -s` **byte-identical (`61,698` bytes)** to `earlier-probes/tracked_n501_final.tsv`: 235 files (129 unique), 0 open errors, 249 Chamfer rows, 234 `exact_90_only` (max spread `1.563194019e-13°`), 0 `EXACT_NON90`, 0 `approximate`, 1 `suppressed`, 14 `failed/err`.

---

## 2. Commits (facade first; nothing under `vendor/csg_brep`)

1. **`9d13d6ac`** — `Merge branch 'main' into chamfersize1` (resolved `CHANGELOG.md` keeping `main`'s "Thin walls with several faces open" entry whole first and the branch's entry whole after it).
2. **`99de5abf`** — `Exact chamfer: refuse on measured rail evidence only, measure shrunk vertices and merged bevels (N-511)`
   - Strictly under `vendor/csg_brep_model/src/`: `tess.rs`, `ops.rs`, `engine.rs`, `ops/shell_round.rs`.
   - `DisplayProperties::chamfer_unmeasured` propagates the count of unmeasured targets from `ops::chamfer_measured` through `Kept` to callers (nothing shown to a person).
3. **`e927ae4b`** — `Add facade tests for shrunk-vertex rails, merged split bevels, and consumed faces (N-511)`
   - `vendor/csg_brep_model/tests/chamfer_size.rs`: `shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`.
4. **`355baa29`** — `Add engine-door tests for Fillet chains, split edges, and consumed faces (N-511)`
   - `crates/engine/src/{lib.rs,display.rs,exact.rs}` (+4 lines exposing `Mesh::chamfer_unmeasured` for tests/tables, untouched by `app/` and `crates/viewport/`).
   - `crates/engine/tests/chamfer_size.rs`: `fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`, `split_edge_and_consumed_face_chamfers_stay_exact_through_engine`, `mixed_good_and_bad_edges_in_one_feature_still_refuse_through_engine`.
5. **`9c3f1dfd`** — `Update chamfer changelog for Law C (d) measurement scope and still-open limits (N-511)`
   - `CHANGELOG.md`: states what is measured (rail edges, shrunk vertices, merged smooth bevels) and what stands unmeasured (consumed faces, undroppable samples, unknown-carrier overhangs), removes the overbroad "every exact rail" and "within its written doubt" claims, and lists `chamferabout1` and `chamfermid1` under **Still open**.

### Facade function inventory (`vendor/csg_brep_model/src/tess.rs` and `ops.rs`)

- **`tess.rs`**
  - `ChamferTarget::shares_smooth_vertex` (**d2**): checks whether two selected edges share a pre-blend vertex (by `VertexId` or within `1e-6` mm) with parallel end tangents (`|dot| >= 0.9999`), identifying edges `blend` can merge into one bevel face.
  - `RailMeasure::is_fully_measured` (**d3**): returns `true` only when finite stats were recorded and no sample/piece went unmeasured (`stats.is_some() && !has_unmeasured`).
  - `TargetRailStats::is_fully_measured` (**d3**): returns `true` only when both `rail1` and `rail2` are fully measured.
  - `merge_finite_stats` (**d3**): combines two optional `RailStats` while rejecting any non-finite (`NaN`/`Inf`) field and flagging `saw_nonfinite` instead of letting `f64::min`/`max` swallow `NaN`.
  - `merge_rail_measure` (**d3**): combines two `RailMeasure` values via `merge_finite_stats`, propagating `has_unmeasured` whenever either side is unmeasured or non-finite.
  - `measure_sample_point` (**d1, d2, d3**): drops one 3D sample point onto `target`, extends along known carriers (`Line`/circle) or marks overhangs past an unknown carrier unmeasured (d3), checks midpoint distance to `old_face` (returning `None` on failed drop as unmeasured, d3), and merges finite stats.
  - `measure_vertex_rail` (**d1**): measures a rail that shrunk to a single vertex `p` against `target` and `old_face` (using the arc midpoint when `p` sits on a circular arc's axis, and `measure_sample_point` otherwise).
  - `measure_merged_rail` (**d2**): samples a single rail edge spanning multiple smooth-connected targets (adding each target's endpoints as breaks for 33 samples per piece) and routes each sample to its nearest target via `measure_sample_point`.
  - `smooth_target_components` (**d2**): partitions candidate targets on a new face into connected components under `shares_smooth_vertex`.
  - `score_component_for_edges` (**d1, d2**): scores each smooth target component against a new face's rail edges by mean minimum midpoint distance so disjoint targets sharing a face pair stay separated.
  - `measure_chamfer_rails` (**d1, d2, d3**): updated to run three passes over post-blend new faces — Pass 1 for edge-to-edge matches and smooth merged bevels (d2), Pass 2 for unclaimed faces with one edge rail and one shrunk-vertex rail (d1), and Pass 3 for unclaimed faces whose opposite pre-blend face was completely consumed so surviving-side positive evidence still refuses while the consumed side stays unmeasured (d3).
  - *(Modified existing functions in `tess.rs`: `inspect_chamfer_edge` now captures `v_start`, `v_end`, `p_start`, `p_end`, `tan_start`, `tan_end` on `ChamferTarget` for (d2); `measure_one_rail` delegates per-sample measurement to `measure_sample_point` for (d3).)*
- **`ops.rs`**
  - `chamfer_measured` (**d3**): runs `chamfer_prepare`, `snapshot_chamfer_faces`, `blend`, `check_solid`, and `verify_chamfer_rails`, returning `Result<usize, BrepError>` with the count of unmeasured targets (`ops::chamfer` delegates to it).
  - `evaluate_chamfer_rail_stats` (**d3**): counts targets where `!is_fully_measured()` without refusing, and refuses only on positive finite evidence (`max_mid_gap > CHAMFER_RAIL_TOL` or `|d - size| > CHAMFER_RAIL_TOL`).
  - `verify_chamfer_rails` (**d3**): calls `tess::measure_chamfer_rails` and `evaluate_chamfer_rail_stats`, returning the unmeasured target count to `chamfer_measured`.

---

## 3. Tests and audit of facade continued/split bevel tests

### New tests

- **Facade unit (`ops.rs::chamfer_verdict_tests`):**
  - `rail_measure_never_merges_nan_and_unmeasured_does_not_refuse` (d3: `(2,2,0)` merged with `NaN` in either order sets `has_unmeasured`; missing/partial rails return `Ok(1)` without refusing; bad measured rail or midpoint gap alongside unmeasured still refuses).
  - `overhang_on_unknown_carrier_counts_unmeasured_without_refusing` (d3: B-spline overhang marks unmeasured and returns `Ok(1)`; perpendicular endpoint still measures `2.0`).
- **Facade integration (`vendor/csg_brep_model/tests/chamfer_size.rs`):**
  - `shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`: Fillet `R = 1, 2, 3, 5` full 3-edge tangent chains under and at `R` (`Ok(0)` + hand volume); symmetric & asymmetric split edges passing BOTH collinear pieces `[e_left, e_right]` (`Ok(0)` + `7960.0`); consumed-face `thin_box_w4_s4` (`Ok(1)` + `1440.0`) and `cyl_thin_h3_s3` (`Ok(1)` + `219·π`).
- **Engine-door (`crates/engine/tests/chamfer_size.rs`):**
  - `fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`: `R = 1, 2, 3, 5` at Size under, at, and over `R`, plus 2-fillet 5-edge chain and Pattern/Mirror over `fil3_3`, asserting `exact == true`, `chamfer_unmeasured == 0`, and exact hand volume for every buildable case (and matching `main` on `R = 2, S = 2` triangle check and over-`R` fit refusal).
  - `split_edge_and_consumed_face_chamfers_stay_exact_through_engine`: symmetric (`S = 1, 2, 5`), asymmetric (`S = 2`), split + opposite edge (`S = 2`) with `exact == true`, `chamfer_unmeasured == 0`, hand volumes; plus consumed-face `thin_box_w4_s4`, `L_concave_s10`, `cyl_thin_h3_s3` with `exact == true`, `chamfer_unmeasured == 1`, hand volumes.
  - `mixed_good_and_bad_edges_in_one_feature_still_refuse_through_engine`: cut cylinder `h = 10` picking two good rims + one bad axial edge -> refused with `CURVED_FACE_REASON`.

### Can the app pass each facade continued/split bevel test's edges that way?

Audit of `continued_bevels_stay_exact_with_rails_at_size_and_hand_volume` (`vendor/csg_brep_model/tests/chamfer_size.rs`):

| Sub-case | Edges passed to `ops::chamfer` | Can the app pass them that way? |
|---|---|---|
| (a) & (b)(2) 12 notched-block rows (`w = 6, 2, 1, 0.5`) | Feature 1: `[e1]`; Feature 2: `[e2]` (separated by notch) | **Yes** — disjoint segments; each pick's tangent chain is 1 edge. |
| (b)(1) `split_no_notch` (vertex-split edge, no notch) | `[e1]` (only 1 of the 2 collinear pieces) | **No** — the app's `exact/recipe.rs` expands either pick to its tangent chain `[e_left, e_right]` (2 pieces). Now covered with both pieces in `shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d` and through `MeshEngine` in `split_edge_and_consumed_face_chamfers_stay_exact_through_engine`. |
| (b)(3) `three_collinear` (two notches) | Three features, 1 piece each | **Yes** — 3 disjoint segments separated by notches. |
| (b)(4) `corner_ortho_2_2`, `corner_ortho_2_3` | Feature 1: `[e1]`; Feature 2: `[e2]` (meet at 90°) | **Yes** — non-tangent corner; each pick's tangent chain is 1 edge. |
| (b)(5) `circular_rim_R10_halves_s2`, `R3_halves_s1.5` | Feature 1: upper arc; Feature 2: lower arc (separated by 1 mm slot) | **Yes** — disjoint arcs separated by the slot. |
| (b)(6) `concave_L_web_w2_s2`, `w1_s2` | Feature 1: lower segment; Feature 2: upper segment (separated by web) | **Yes** — disjoint segments separated by the central web. |
| (b)(7) `chamfer_beside_fillet_w1_s2`, `w2_s2` | Feature 1 Fillet `[e1]`; Feature 2 Chamfer `[e2]` (separated by notch) | **Yes** — disjoint across the notch (distinct from a tangent-connected Fillet chain like `fil3_3`, where the app passes `[straight, fillet_arc, straight]`, now tested in both facade and engine suites). |

---

## 4. Take-outs (isolated, each alone; worktree restored clean after each)

### Take-out (d1): Pass 2 (shrunk-to-vertex rail measurement) disabled in `tess.rs`

- **Facade (`makepad-csg-brep-model --test chamfer_size shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`):** exit 101, 0 passed, **1 failed**:
  `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:1251:17: assertion left == right failed: R=1 S=1: shrunk-vertex arc rail must be measured (unmeasured=0) left: 1 right: 0`
- **Engine (`solid-engine --test chamfer_size fillet_tangent_chain_chamfer_under_at_and_over_radius_through_engine`):** exit 101, 0 passed, **1 failed**:
  `panicked at crates/engine/tests/chamfer_size.rs:1243:17: assertion left == right failed: R=1 S=1: shrunk-vertex arc rail must be measured (unmeasured=0) left: 1 right: 0`

### Take-out (d2): `smooth_target_components` reverted to singletons `[c]` in `tess.rs`

- **Facade (`makepad-csg-brep-model --test chamfer_size shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`):** exit 101, 0 passed, **1 failed**:
  `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:1277:13: assertion left == right failed: split_sym_s2: merged bevel must measure both targets (unmeasured=0) left: 1 right: 0`
- **Engine (`solid-engine --test chamfer_size split_edge_and_consumed_face_chamfers_stay_exact_through_engine`):** exit 101, 0 passed, **1 failed**:
  `panicked at crates/engine/tests/chamfer_size.rs:1316:9: assertion left == right failed: split_sym s=1: merged bevel must be measured (unmeasured=0) left: 1 right: 0`

### Take-out (d3): `evaluate_chamfer_rail_stats` refuses `!is_fully_measured()`, `merge_rail_measure` reverted to raw `f64::min/max`, unknown-carrier overhang reverted to `(q_bounded, d_bounded)`

- **Facade unit (`makepad-csg-brep-model --lib chamfer_verdict_tests`):** exit 101, 3 passed, **2 failed**:
  - `panicked at vendor/csg_brep_model/src/ops.rs:1186:9: merging (2,2,0) with NaN must mark unmeasured`
  - `panicked at vendor/csg_brep_model/src/ops.rs:1312:9: overhang on unknown carrier must mark unmeasured`
- **Facade integration (`makepad-csg-brep-model --test chamfer_size shrunk_vertex_rails_split_edges_and_consumed_faces_law_c_d`):** exit 101, 0 passed, **1 failed**:
  `panicked at vendor/csg_brep_model/tests/chamfer_size.rs:26:76: called Result::unwrap() on an Err value: Kernel("an exact chamfer could not keep the requested size along both faces")`
- **Engine (`solid-engine --test chamfer_size split_edge_and_consumed_face_chamfers_stay_exact_through_engine`):** exit 101, 0 passed, **1 failed**:
  `panicked at crates/engine/tests/chamfer_size.rs:1346:10: called Result::unwrap() on an Err value: BuildError { message: "The exact kernel reports that an exact chamfer could not keep the requested size along both faces.", ... }`

---

## 5. Final verification runs on head `9c3f1dfd`

All runs executed with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`, one heavy run at a time:

| Run | Command | Exit | Passed | Failed | Ignored | Wall (s) | Notes |
|---|---|---:|---:|---:|---:|---:|---|
| 1 | `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size` | 0 | 13 | 0 | 0 | 16 | 12.94 s test binary |
| 2 | `cargo test --release --offline -p makepad-csg-brep-model --lib chamfer_verdict_tests` | 0 | 5 | 0 | 0 | 2 | 0.01 s test binary |
| 3 | `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 492 | 0 | 0 | 521 | 49 test binaries (`8m41s`) |
| 4 | `cargo test --release --offline -p solid-model --test volumes --test named_files` | 0 | 17 | 0 | 0 | 156 | `named_files` 4 (34.77 s), `volumes` 13 (116.49 s) |
| 5 | `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | 132 | `39 bodies compared, 0 not compared, all as recorded`; 312.6 s CPU; `volumes.txt` unchanged |
| 6 | `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` | 0 | 65 | 0 | 10 | 2144 | 15 test binaries (`35m44s`; includes 900.00 s idle-worker test and 839.71 s `kernel_tangent_end`); 10 ignored are the pre-existing `kernel_close_faces`/`kernel_faults`/`kernel_fitted_edges`/`kernel_tangent_end` ignored tests |

---

## 6. What was not run

- `cargo test --release --offline -p solid` (the app crate) — not in the brief's run list; no file under `app/` or `crates/viewport/` was modified.
- App source guards (`tests::seam::` .. `tests::demo_lines::`) — not required because no file under `app/` or `crates/viewport/` was changed.
- `tools/gate/demos.sh` — not in the brief's run list; left for the architect's merged-tree run.
- Hidden `solid` window — not needed and not started.
- `vendor/csg_brep` (kernel) tests — nothing under `vendor/csg_brep/` was changed.

---

## 7. Git log and status

`git log --first-parent --oneline baffe04f..HEAD` (the 5 commits on `chamfersize1`; full `git log --oneline baffe04f..HEAD` also walks the 192 commits pulled in from `main` by merge `9d13d6ac`, 197 total):

```text
9c3f1dfd (HEAD -> chamfersize1) Update chamfer changelog for Law C (d) measurement scope and still-open limits (N-511)
355baa29 Add engine-door tests for Fillet chains, split edges, and consumed faces (N-511)
e927ae4b Add facade tests for shrunk-vertex rails, merged split bevels, and consumed faces (N-511)
99de5abf Exact chamfer: refuse on measured rail evidence only, measure shrunk vertices and merged bevels (N-511)
9d13d6ac Merge branch 'main' into chamfersize1
```

`git status --short`:

```text
(empty)
```

Verification diffs against `main` (`9d13d6ac^2`):
- `git diff 9d13d6ac^2..HEAD -- tools/gate/volumes.txt vendor/csg_brep`: empty.
- `git diff --stat 9d13d6ac^2..HEAD -- CHANGELOG.md`: `1 file changed, 64 insertions(+)` (only the branch's own lines, after `main`'s entry).

