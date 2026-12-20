<!-- chamfersize1 round 4, the owed model tests: the agy engineer's report, saved by the architect 2026-12-19 12:47 -->
# chamfersize1, round 4 owed model tests hand-back (decisions N-522, N-529)

- **Branch / worktree:** `chamfersize1` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`
- **Previous head -> Final head:** `9c3f1dfd` -> `4b718598` (3 commits: `a12bfc85`, `1ae9eb91`, `4b718598`)
- **Start / end (`date`):** `Sat Dec 19 09:40:37 PST 2026` -> `Sat Dec 19 12:44:26 PST 2026`
- **Nothing under `vendor/csg_brep/` was modified. `crates/model/tests/chamferend/cells.txt` and `tools/gate/volumes.txt` are unchanged. No tolerances were changed.**

---

## 1. What was red on head `9c3f1dfd`

Ran `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-model --test chamferend --test loft_grids --no-fail-fast` on head `9c3f1dfd` (exit 101, 726 s wall):

1. **`crates/model/tests/chamferend.rs` (`1 passed, 1 failed`, 186.25 s):**
   - `one_millimetre_at_the_conical_loft`: ok.
   - `finishes_up_to_a_wall`: **FAILED** at `crates/model/tests/chamferend.rs:404`. All 114 data rows matched `exact` and `silent` (no row changed status or hit `DIFFERS`), but **22 rows** differed in the 6th decimal place (`+0.000001` to `+0.000007` mm³; `-0.000001` on one row) — the exact same 22 rows reported by the node in `node-l2091-model-failures.txt`: all 12 `conical Loft` Chamfer rows and 10 of 12 `torus (arc)` Chamfer rows (the other 2 `torus (arc)` Chamfer rows differed by `+4.6e-8` and `+5.3e-8` mm³, below the 6-decimal rounding threshold).
2. **`crates/model/tests/loft_grids.rs` (`2 passed, 1 failed`, 536.72 s):**
   - `stored_reversed_pairs_keep_their_first_section_and_sides`: ok.
   - `two_sections_on_every_pair_of_sketch_grids`: ok (`14160, 8550, 480, 0, 0, 0, 0, 0`).
   - `old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed`: **FAILED** at `crates/model/tests/loft_grids.rs:696`:
     `[-8.0, 0.0, 0.0] false 17108.249129201493` (note: the printed `false` is `fillet`, i.e. Chamfer, not `mesh.exact`; `mesh.exact` is `true` and `chamfer_unmeasured` is `0`). Both Chamfer rims (`[-8, 0, 0]` and `[-15, 0, -40]`) differ from `main`'s recorded rolling-ball-1 expectations (`17115.181897` and `17068.435913`).

---

## 2. Table of differing figures (`owed_rows.tsv`) and isolated take-outs

Saved in full at `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1-r4/owed_rows.tsv` (alongside `owed_probe.rs` and the per-takeout raw TSVs `owed_main.tsv`, `owed_head.tsv`, `owed_no_radius.tsv`, `owed_no_rail_measure.tsv`, `owed_clone_pre_only.tsv`, `owed_clone_both.tsv`, `owed_no_d1.tsv`, `owed_no_d2.tsv`, `owed_no_d3.tsv`).

### Hand-figure methodology and convergence

- **24 `chamferend` Chamfer rows (12 `conical Loft`, 12 `torus (arc)`):** 2D composite Simpson quadrature of `∫_0^s ∫_0^(s-u) (50 - m·offset(u, w)) dw du` (`m = 1` one end, `m = 2` both ends), where `offset(u, w) = sqrt(r(w)^2 - u^2)` with `r(w) = 4.75 + lean·w/20` (conical Loft) or `r(w) = 12 + sqrt(25 - (lean - w)^2)` (torus arc). Checked convergence across `n = 200`, `800`, and `1600` per axis: `|V(800) - V(1600)| <= 3.13e-13` mm³ across all 24 rows (converged to 12+ decimal places, far beyond the 6 decimals shown in `cells.txt`).
- **2 `loft_grids` conical rim Chamfer rows:** exact closed-form frustum volume arithmetic (details in Section 3).

### Full table (26 rows: 22 `chamferend` rows differing at 6 dp + 2 `torus (arc)` rows differing at 7th+ dp + 2 `loft_grids` rims)

| Row | Diff at 6 dp | Hand figure (mm³) | `main` (mm³) | Head `9c3f1dfd` (mm³) | Head − `main` | Nearer | Moved by (isolated take-out) | After clone fix (`4b718598`) |
|---|:---:|---:|---:|---:|---:|:---:|---|---:|
| `conical Loft, widens below, one end \| Chamfer 0.5` | yes | 5.655756610770 | 5.655765828138 | 5.655766604410 | +0.000000776272 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 5.655765828138 |
| `conical Loft, widens below, one end \| Chamfer 1` | yes | 22.625459364610 | 22.625482427844 | 22.625482997668 | +0.000000569824 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 22.625482427844 |
| `conical Loft, widens below, one end \| Chamfer 2` | yes | 90.575688952812 | 90.575731402059 | 90.575735634862 | +0.000004232803 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 90.575731402059 |
| `conical Loft, narrows below, one end \| Chamfer 0.5` | yes | 5.657841101060 | 5.657850322037 | 5.657851097902 | +0.000000775865 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 5.657850322037 |
| `conical Loft, narrows below, one end \| Chamfer 1` | yes | 22.642163322603 | 22.642184613491 | 22.642185182689 | +0.000000569198 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 22.642184613491 |
| `conical Loft, narrows below, one end \| Chamfer 2` | yes | 90.710252173890 | 90.710304172491 | 90.710308143534 | +0.000003971043 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 90.710304172491 |
| `conical Loft, widens below, both ends \| Chamfer 0.5` | yes | 5.061513221540 | 5.061532576001 | 5.061533352273 | +0.000000776272 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 5.061532576001 |
| `conical Loft, widens below, both ends \| Chamfer 1` | yes | 20.250918729220 | 20.250965472544 | 20.250966042368 | +0.000000569824 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 20.250965472544 |
| `conical Loft, widens below, both ends \| Chamfer 2` | yes | 81.151377905624 | 81.151473480626 | 81.151477713443 | +0.000004232817 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 81.151473480626 |
| `conical Loft, narrows below, both ends \| Chamfer 0.5` | yes | 5.065682202121 | 5.065701565356 | 5.065702341220 | +0.000000775864 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 5.065701565356 |
| `conical Loft, narrows below, both ends \| Chamfer 1` | yes | 20.284326645207 | 20.284369847272 | 20.284370416470 | +0.000000569198 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 20.284369847272 |
| `conical Loft, narrows below, both ends \| Chamfer 2` | yes | 81.420504347780 | 81.420601960519 | 81.420605931562 | +0.000003971043 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 81.420601960519 |
| `torus (arc), widens below, one end \| Chamfer 0.5` | yes | 4.134076395411 | 4.134067372404 | 4.134069403925 | +0.000002031521 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 4.134067372404 |
| `torus (arc), widens below, one end \| Chamfer 1` | yes | 16.527630786834 | 16.527546286437 | 16.527546339494 | +0.000000053057 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 16.527546286437 |
| `torus (arc), widens below, one end \| Chamfer 2` | yes | 66.106452043141 | 66.106295034624 | 66.106295908874 | +0.000000874250 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 66.106295034624 |
| `torus (arc), narrows below, one end \| Chamfer 0.5` | yes | 4.142595840832 | 4.142587846669 | 4.142589598705 | +0.000001752036 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 4.142587846669 |
| `torus (arc), narrows below, one end \| Chamfer 1` | no (7th+ dp) | 16.596134533771 | 16.596056770257 | 16.596056815819 | +0.000000045562 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 16.596056770257 |
| `torus (arc), narrows below, one end \| Chamfer 2` | yes | 66.666372001840 | 66.666281967657 | 66.666282712307 | +0.000000744650 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 66.666281967657 |
| `torus (arc), widens below, both ends \| Chamfer 0.5` | yes | 2.018152790822 | 2.018137455831 | 2.018139471853 | +0.000002016022 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 2.018137455831 |
| `torus (arc), widens below, both ends \| Chamfer 1` | no (7th+ dp) | 8.055261573667 | 8.055086080669 | 8.055086133725 | +0.000000053056 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 8.055086080669 |
| `torus (arc), widens below, both ends \| Chamfer 2` | yes | 32.212904086283 | 32.212557559338 | 32.212557957915 | +0.000000398577 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 32.212557559338 |
| `torus (arc), narrows below, both ends \| Chamfer 0.5` | yes | 2.035191681665 | 2.035174612261 | 2.035181824394 | +0.000007212133 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 2.035174612261 |
| `torus (arc), narrows below, both ends \| Chamfer 1` | yes | 8.192269067543 | 8.192115118436 | 8.192113912286 | -0.000001206150 | `main` | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 8.192115118436 |
| `torus (arc), narrows below, both ends \| Chamfer 2` | yes | 33.332744003679 | 33.332633780097 | 33.332634897612 | +0.000001117515 | head | rail measure post-blend in-place mutation (`verify_chamfer_rails`) | 33.332633780097 |
| `loft_grids small rim [-8,0,0] \| Chamfer 1` | yes | 17108.249129218788 | 17115.181896529914 | 17108.249129201493 | -6.932767328421 | **head** | ball radius rule (Layer A) | 17108.249129201493 |
| `loft_grids large rim [-15,0,-40] \| Chamfer 1` | yes | 17086.942805898903 | 17068.435912855319 | 17086.942805885086 | +18.506893029768 | **head** | ball radius rule (Layer A) | 17086.942805885086 |

### Isolated take-out summary

- **Ball radius rule (Layer A) taken out alone (`owed_no_radius.tsv`):** 0 change on all 24 `chamferend` rows (identical to head to 12 dp); on both `loft_grids` rims, the unscaled rolling ball of radius 1 is refused by Layer C (`"The exact kernel reports that an exact chamfer could not keep the requested size along both faces."`) and falls back to approximate (`17086.542935` and `17065.263644`), proving Layer A is what moves both Loft rims to exact `Size = 1`.
- **Rail measure (Layer C) taken out alone (`owed_no_rail_measure.tsv`):** restores ALL 24 `chamferend` rows to `main`'s figures to 12 dp; both `loft_grids` rims stay at `17108.249129201493` and `17086.942805885086`.
- **Pre-blend vs post-blend isolation (`owed_clone_pre_only.tsv` vs `owed_clone_both.tsv`):**
  - Cloning only pre-blend (`chamfer_prepare` + `snapshot_chamfer_faces` on `&mut b.clone()`) gave 0 diff from head across all 26 rows.
  - Cloning both pre-blend and post-blend (`verify_chamfer_rails` on `&mut b.clone()`) restored ALL 24 `chamferend` rows to `main` to **12 decimal places** (`0` diff against `owed_main.tsv` and `owed_no_rail_measure.tsv`).
  - **Root cause:** `verify_chamfer_rails` -> `measure_chamfer_rails` -> `face_sample_and_normal` called `face_internal_point(k, b, f)` **in place on `b` after `blend`**. As documented in `vendor/csg_brep/src/query/api_queries.rs:833-838`, `face_internal_point` leaves lazy edits on `b` ("UV trim curves, gap caches, tolerance growth"), which perturbed the subsequent exact volume integration of the conical Loft and TorusArc faces by `+5e-8` to `+7.2e-6` mm³ (moving 13 of 24 rows — all 12 conical Loft rows plus `torus (arc), narrows below, both ends | Chamfer 1` — **away** from the hand figure).
- **(d1), (d2), (d3) each taken out alone (`owed_no_d1.tsv`, `owed_no_d2.tsv`, `owed_no_d3.tsv`):** 0 diff from head across all 26 rows.

---

## 3. The Loft's rims (`loft_grids.rs`) apart

The stock is a circular conical frustum Loft from radius `r = 8` at `z = 0` to `R = 15` at `z = -40` (height `H = 40`, slope `k = ±7/40 = ±0.175`, stock volume `π·40/3·(8² + 8·15 + 15²) = 17132.151937576338` mm³).

- **Small rim `[-8, 0, 0]` (`r = 8`, `k = +7/40`):**
  - **Dihedral angle along the rim:** constant `π/2 + atan(7/40) = 99.926245507°` (obtuse).
  - **Hand figure for Chamfer of `1` measured along each face:** cap rail at `r_cap = 8 - 1 = 7`; wall rail at `z = 1 / √(1 + k²) = 0.9850368416`, `r_wall = 8 + k·z = 8.1723814473` (rolling-ball radius `1·tan(a/2) = √(1+k²) + k = 1.190197025`). Removing the bevel frustum `π·z/3·((r² + r·r_wall + r_wall²) - (r_cap² + r_cap·r_wall + r_wall²)) = 23.902808357552` mm³ gives **`17108.249129218788`** mm³ (`17108.249129`).
  - **What `17115.181897` on `main` is:** the old rolling-ball-of-radius-1 formula (documented in `loft_grids.rs`'s own comment: "the chord between tangencies (`t=1`)"), which cuts only `1 / tan(a/2) = 0.840197` mm along each face and removes `16.970041029098` mm³ (`17115.181896547241` mm³) — the exact non-90° fault repaired by N-412 / N-445.
  - **Our built body:** **`exact = true`**, `chamfer_unmeasured = 0`, volume **`17108.249129201493`** mm³ (`-1.73e-8` mm³ from hand).
- **Large rim `[-15, 0, -40]` (`r = 15`, `k = -7/40`):**
  - **Dihedral angle along the rim:** constant `π/2 - atan(7/40) = 80.073754493°` (acute).
  - **Hand figure for Chamfer of `1` measured along each face:** cap rail at `r_cap = 15 - 1 = 14`; wall rail at `z = 1 / √(1 + k²) = 0.9850368416`, `r_wall = 15 - (7/40)·z = 14.8276185527` (rolling-ball radius `1·tan(a/2) = √(1+k²) - k = 0.840197025`). Removing `45.209131677435` mm³ gives **`17086.942805898903`** mm³ (`17086.942806`).
  - **What `17068.435913` on `main` is:** the old rolling-ball-of-radius-1 formula, cutting `1.190197` mm along each face (`63.716024706880` mm³ removed -> `17068.435912869460` mm³).
  - **Our built body:** **`exact = true`**, `chamfer_unmeasured = 0`, volume **`17086.942805885086`** mm³ (`-1.38e-8` mm³ from hand).

---

## 4. What changed and why (3 commits)

1. **`a12bfc85` — `Run chamfer pre-inspection and rail verification on clones of Body (N-522, N-529)`** (facade only: `vendor/csg_brep_model/src/ops.rs`, +11/−3):
   - Runs `chamfer_prepare` + `snapshot_chamfer_faces` on `&mut b.clone()` before `blend` and `verify_chamfer_rails` on `&mut b.clone()` after `blend` (matching `ops::shell`'s existing `shell_check::verify(k, &mut b.clone(), ...)` pattern).
   - Eliminates in-place lazy mutation of `b` by kernel queries (`get_or_create_uv_trim_curve`, `face_internal_point`), restoring all 24 `chamferend` rows to `main`'s exact figures to 12 decimal places without touching `crates/model/tests/chamferend/cells.txt` or any tolerance.
   - **Take-out proof:** without `&mut b.clone()` (on `9c3f1dfd`), `crates/model/tests/chamferend.rs::finishes_up_to_a_wall` fails on the 22 rows above (13 moving away from hand).
2. **`1ae9eb91` — `Update loft_grids conical rim chamfer volumes to equal-distance hand figures (N-445, N-522, N-529)`** (`crates/model/tests/loft_grids.rs`, +14/−6):
   - Updates the two Chamfer expectations in `old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed` from the old rolling-ball-1 values (`17115.181897`, `17068.435913`) to the exact Size=1 along-each-face hand figures (`17108.249129`, `17086.942806`), with the closed-form hand arithmetic beside them in the test comment. Fillet expectations (`17104.795530`, `17017.324415`) are untouched.
3. **`4b718598` — `Clarify CHANGELOG saved-part size change on tapered Loft and Cone rims (N-445, N-522, N-529)`** (`CHANGELOG.md`, +11/−9):
   - Notes explicitly in a person's words that a saved part with an exact Chamfer on a non-right-angle edge — such as the rim of a tapered Loft or a Cone — now builds to the new equal-distance size when opened (cutting less on an acute rim and more on an obtuse one), referencing N-522 and N-529.

---

## 5. Final runs on head `4b718598`

All runs executed on head `4b718598`, one heavy run at a time, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline:

| Command | Start -> End (`date`) | Exit | Passed | Failed | Ignored | Wall seconds | Notes |
|---|---|---:|---:|---:|---:|---:|---|
| `cargo test --release --offline -p solid-model --no-fail-fast` | `10:13:33` -> `11:49:26` | 0 | 919 | 0 | 4 | 5726 s (`1h35m26s`) | 102 test suites (incl. doc-tests); `chamferend.rs` 2/2 ok (`cells.txt` unchanged), `loft_grids.rs` 3/3 ok, `volumes.rs` 13/13 ok |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | `11:49:26` -> `11:58:23` | 0 | 492 | 0 | 0 | 500 s (`8m20s`) | 49 test suites (incl. doc-tests); `chamfer_size.rs` 12/12 ok |
| `tools/gate/volumes.sh` | `11:58:23` -> `12:01:30` | 0 | 39 bodies | 0 | 0 | 150 s (`2m30s`) | `volumes: 39 bodies compared, 0 not compared, all as recorded`; `200.7 s` CPU; `tools/gate/volumes.txt` unchanged |
| `cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast` | `12:01:30` -> `12:43:42` | 0 | 65 | 0 | 10 | 2472 s (`41m12s`) | 15 test suites (incl. doc-tests); includes 900 s idle test `a_worker_that_never_replies_times_out_and_receives_no_more_jobs`; `chamfer_size.rs` 13/13 ok |

---

## 6. What was not run

- `solid` app crate (`cargo test --release --offline -p solid`) and the app source guards (no file under `app/` or `crates/viewport/` changed).
- `tools/gate/demos.sh` and hidden app window runs (not requested for this owed model-tests pass).
- Kernel crate tests (`vendor/csg_brep`, untouched; verified empty diff in `git diff 9d13d6ac^2..HEAD -- tools/gate/volumes.txt vendor/csg_brep crates/model/tests/chamferend/cells.txt`).
- Re-running the round 4 122-cell population scan / 235 tracked-parts scan (the only geometry/code change in `a12bfc85` is cloning `Body` before pre-inspection and post-blend rail verification so `Body` is not mutated in place; `chamfer_size` in both facade and engine, `solid-model` whole crate including `named_files`/`volumes`/`chamferend`/`loft_grids`, `solid-engine` whole crate, and `tools/gate/volumes.sh` all ran and passed on `4b718598`).

---

## 7. Git state on hand-back

`git log --first-parent --oneline 9c3f1dfd..HEAD`:

```text
4b718598 (HEAD -> chamfersize1) Clarify CHANGELOG saved-part size change on tapered Loft and Cone rims (N-445, N-522, N-529)
1ae9eb91 Update loft_grids conical rim chamfer volumes to equal-distance hand figures (N-445, N-522, N-529)
a12bfc85 Run chamfer pre-inspection and rail verification on clones of Body (N-522, N-529)
```

`git status --short`:

```text
(empty)
```

`git diff 9d13d6ac^2..HEAD -- tools/gate/volumes.txt vendor/csg_brep crates/model/tests/chamferend/cells.txt`:

```text
(empty)
```

