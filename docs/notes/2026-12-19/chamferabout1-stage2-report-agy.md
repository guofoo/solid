<!-- chamferabout1 stage 2: the agy engineer's report, saved by the architect 2026-12-19 14:05 -->
# chamferabout1, stage 2 report (decision N-526)

- **Started:** `Sat Dec 19 11:48:41 PST 2026`
- **Finished:** `Sat Dec 19 14:01:42 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/meshS` on `chamferabout1` (base `18ea0829`, `trial/aboutdigits1-main3`; `main` not merged)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/`
- **Outcome:** **Law A1 kept and committed** (3 commits: engine, tests, changelog). **Law A2 measured and left out** because it failed 16 right `at`-radius Fillet cells on partial convex arcs, violating the go-on rule (`0` right cells lost). Every required final-head run passed with `0` failures and `0` volume changes.

---

## 1. Step 1: Law A1 re-verification on `chamferabout1` (`18ea0829` + `checkA.diff`)

Applied [checkA.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/checkA.diff) with `git apply` and re-ran all 1,548 rows ([s2_a1_chain.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/s2_a1_chain.tsv), [s2_a1_curved.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/s2_a1_curved.tsv), [s2_a1_fillet.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/s2_a1_fillet.tsv), [s2_a1_tracked.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/s2_a1_tracked.tsv)). All four outputs are byte-for-byte identical to Stage 1b (`checkA_chain.tsv`, `checkA_curved.tsv`, `checkA_fillet.tsv`, `tracked_afterA.tsv`).

| Corpus | Route | Rows | other part -> failed | right -> failed | unchanged built (same figure) | failed -> failed | other part -> other part | unreached / suppressed |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `table1_chain` (Chamfer chain) | `mesh_only` | 126 | 72 | 0 | 54 | 0 | 0 | 0 |
| `table2_curved` (69 curved + 14 ctrl) | `mesh_only` | 83 | 0 | 0 | 81 (79 in / 2 out doubt) | 2 | 0 | 0 |
| `fillet_chain` (Fillet chain) | `mesh_only` | 126 | 37 | 0 | 78 | 0 | 11 | 0 |
| `fillet_curved` (Fillet curved) | `mesh_only` | 69 | 0 | 0 | 61 (48 in / 13 out doubt) | 0 | 8 | 0 |
| `tracked_finish` (321 `.solid` files) | `app` | 554 | 0 | 0 | 515 (`exact`) | 38 | 0 | 1 suppressed |
| `tracked_finish` (321 `.solid` files) | `mesh_only` | 554 | 0 | 0 | 251 (`approx_closed`) | 302 | 0 | 1 suppressed |
| `demo_fixture` (3 fixtures) | `app` | 18 | 0 | 0 | 12 (`exact`) | 2 | 0 | 4 unreached |
| `demo_fixture` (3 fixtures) | `mesh_only` | 18 | 0 | 0 | 11 (`approx_closed`) | 3 | 0 | 4 unreached |
| **Total** | | **1,548** | **109** | **0** | **1,063** | **347** | **19** | **10** |

Zero tracked parts changed; zero demo fixtures changed; zero right cells lost.

---

## 2. Step 2: Uncommitted Law A2 measurement against the go-on rule

Table: [stage2_A2.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/stage2_A2.tsv) (1,548 rows); uncommitted patch saved as [checkA1_plus_A2.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/checkA1_plus_A2.diff) and reverted.

In `finish::fit` ([crates/engine/src/finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs)), `curve_arcs` thinned `< 1e-3 mm` boolean-intersection micro-chords on `EdgeShape::Curve` chains, fit verified circular arcs spanning `>= 0.15 rad`, and applied the exact same circle refusal test (`dot(inward, ray) > 0.99 * inward_len && setback >= radius * (1. - 1e-9)`) returning `finish_refusal::refusal(round, size, None, None)`.

### A1 alone vs A1 + A2 (`under`, `at`, `over` apart)

| Section | Route | Size vs R | Rows | right -> right | right -> failed | other part -> failed | other part -> other part | failed -> failed | other unchanged |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `chamfer_chain` | `mesh_only` | `under` | 42 | 42 | 0 | 0 | 0 | 0 | 0 |
| `chamfer_chain` | `mesh_only` | `at` | 42 | 6 (`slot_cutout_R4`) | 0 | 0 | 0 | 36 | 0 |
| `chamfer_chain` | `mesh_only` | `over` | 42 | 6 (`slot_cutout_R4`) | 0 | 0 | 0 | 36 | 0 |
| `fillet_chain` | `mesh_only` | `under` | 42 | 42 | 0 | 0 | 0 | 0 | 0 |
| `fillet_chain` | `mesh_only` | `at` | 42 | 20 | **16** | 0 | 0 | 6 (`slot_cutout_R4`) | 0 |
| `fillet_chain` | `mesh_only` | `over` | 42 | 0 | 0 | **11** | 0 | 31 | 0 |
| `chamfer_curved` | `mesh_only` | `NA` | 69 | 69 (67 in / 2 out) | 0 | 0 | 0 | 0 | 0 |
| `chamfer_ctrl` | `mesh_only` | `NA` | 14 | 12 | 0 | 0 | 0 | 2 | 0 |
| `fillet_curved` | `mesh_only` | `NA` | 69 | 61 (48 in / 13 out) | 0 | 0 | 8 | 0 | 0 |
| `tracked_finish` | `app` | `NA` | 554 | 515 (`exact`) | 0 | 0 | 0 | 38 | 1 suppressed |
| `tracked_finish` | `mesh_only` | `NA` | 554 | 251 (`approx_closed`) | 0 | 0 | 0 | 302 | 1 suppressed |
| `demo_fixture` | `app` | `NA` | 18 | 12 (`exact`) | 0 | 0 | 0 | 2 | 4 unreached |
| `demo_fixture` | `mesh_only` | `NA` | 18 | 11 (`approx_closed`) | 0 | 0 | 0 | 3 | 4 unreached |
| **Total** | | | **1,548** | **1,047** | **16** | **11** | **8** | **456** | **10** |

### Verdict against the go-on rule: **LEFT OUT**

- **Rule check:** "Go on with A2 only if no cell that is right with A1 alone fails with A2, no tracked part and no demo fixture changes, and every cell A2 refuses is one whose setback reaches the centre by your own arithmetic."
- **Why it failed:** Although A2 refused all 11 remaining `over`-radius Fillet cells (`rounded_rect_R4 r=5` (5), `closed_chain_stadium_R5 r=6` (6)) and changed 0 tracked parts and 0 demo fixtures, it also failed **16 right `at`-radius Fillet cells** (`rounded_rect_R4 r=4` (5), `plate_fillet_all_round_R4 r=4` (5), `closed_chain_stadium_R5 r=5` (6)).
- **Geometric cause:** On a full 360° circle rim (`EdgeShape::Circle`), `Fillet(R)` collapses the flat top disk to a single point, so `setback >= R` is invalid. On a partial convex arc (a 90° corner of a rounded rectangle/plate or a 180° stadium end), a rolling-ball `Fillet(R)` at `r == R` produces a valid closed solid (a spherical corner octant or hemisphere) whose triangle mesh matches its hand volume within doubt. Only `r > R` (strictly over the corner radius) is impossible for a Fillet on a partial arc. (On `cube_fillet_R*` `at` cells, the remaining 20 `at` Fillets only escaped the `>=` check because boolean facet discretization yielded a fitted arc radius of `R + ~1e-5`.)
- **Action taken:** Left A2 out, reverted `checkA1_plus_A2.diff`, and proceeded with **Law A1 alone**. (If A2 is revisited later, differentiating `setback > radius` for `round == true` on open/partial arcs vs `setback >= radius` for Chamfers and full circles would avoid the 16 `at`-radius Fillet regressions.)

---

## 3. Commits (`18ea0829..HEAD`)

1. `f64ec9e4` — `engine: show a triangle finish only if it is a closed, changed body (Law A1, N-526)`
   - [crates/engine/src/shell/closure.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/shell/closure.rs), [crates/engine/src/shell.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/shell.rs): expose `shell::closed` as `pub(crate)`.
   - [crates/engine/src/finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/finish.rs): return `Blend { node, uncertain, steps, chains }` from `finish::blend`; add `mesh_finish_error` (`BuildErrorKind::MeshFinish`), `check_blend_body` (`shell::closed` + interior sampling `chain_still_on_mesh` to reject unchanged picked chains).
   - [crates/engine/src/mesh_engine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/src/mesh_engine.rs): in `lower()` for `Solid::Fillet` / `Solid::Chamfer`, run `finish::check_blend_body`, verify positive finite tool volumes, and run `mesh_boolean::check_volume` on every Boolean step before `check_blend_bounds`.
2. `c269db1f` — `tests: add chamferabout1 Fault 1 and 252-cell chain body checks (N-526)`
   - [crates/engine/tests/chamferabout1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/crates/engine/tests/chamferabout1.rs):
     - `fault_1_cube_with_2mm_corner_radius_chamfer_2_fails_with_a_sentence`: builds the 20 mm cube + 2 mm Fillet + 2 mm Chamfer on both `MeshEngine::new()` and `MeshEngine::mesh_only()`, asserting failure with a `MeshFinish` sentence (whereas `main` showed "about 7972.6" for a part whose hand volume is `7906.643063`).
     - `every_chain_cell_shows_a_closed_changed_body_or_fails_with_a_sentence`: generated table across all 8 chain stocks × all picks × `{under, at, over}` sizes for both Chamfer (126 cells) and Fillet (126 cells) = 252 cells, verifying every built body is closed/manifold and has every member of its chain changed, every failed cell carries a sentence, and all 54 right Chamfer cells and 78 right Fillet cells match their hand figures within their doubt.
3. `6df5f7f8` — `changelog: record triangle finish body check (N-526) and open filletcurve1/sweepdoubt1 items`
   - [CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/meshS/CHANGELOG.md): records Law A1 under Fixed and lists the three still-open items under Known problems (`filletcurve1` curved-face Fillet doubt, `filletcurve1` 8 impossible closed curved-face Fillets, and `sweepdoubt1` bent Sweep stock off by 20 mm³ where step is 10).

---

## 4. Take-out proof

### Law A1 reverted (`git show f64ec9e4 | git apply -R`)

Command: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-engine --test chamferabout1` (log: [run_takeout.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_takeout.log)).

- **Exit:** `101` (`0 passed; 2 failed; 0 ignored; real 10.80s`)
- **Panic line 1 (Fault 1 shown again as an open triangle mesh):**
  ```text
  thread 'fault_1_cube_with_2mm_corner_radius_chamfer_2_fails_with_a_sentence' (310531369) panicked at crates/engine/tests/chamferabout1.rs:446:41:
  Fault 1 must fail under Law A1 on app instead of showing an open mesh: Mesh { exact: false, approximation: OnceLock(Triangles), ...
  ```
- **Panic line 2 (252-cell chain table catches the open/unchanged meshes):**
  ```text
  thread 'every_chain_cell_shows_a_closed_changed_body_or_fails_with_a_sentence' (310531368) panicked at crates/engine/tests/chamferabout1.rs:584:5:
  568 faults:
  cube_fillet_R1 Chamfer S1 s=1: shown open/non-manifold mesh (nm=39)
  ```
- **Restored clean** (`git checkout -- crates/engine/src/finish.rs crates/engine/src/mesh_engine.rs crates/engine/src/shell.rs crates/engine/src/shell/closure.rs`; `git status --short` empty) and re-ran `chamferabout1`: **Exit `0`**, `2 passed; 0 failed; 0 ignored; real 10.39s` ([run_restored_chamferabout1.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_restored_chamferabout1.log)).

### Law A2 take-out

Not applicable (Law A2 was left out per the go-on rule).

---

## 5. Final-head runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline`)

| Run | Command | Exit | Passed | Failed | Ignored | Real (s) | User / Sys (s) | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `solid-engine` whole crate (49 binaries) | `cargo test --release --offline -p solid-engine --no-fail-fast` | `0` | 490 | 0 | 0 | 428.55 | 732.83 / 28.05 | [run_engine.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_engine.log) |
| `solid-model` whole crate (102 binaries) | `cargo test --release --offline -p solid-model --no-fail-fast` | `0` | 919 | 0 | 4 | 5935.66 | 7512.68 / 73.25 | [run_model.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_model.log) |
| `solid` app `finish::` module (4 binaries) | `cargo test --release --offline -p solid -- finish::` | `0` | 116 | 0 | 0 | 251.32 | 545.85 / 49.83 | [run_app_finish.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_app_finish.log) |
| `solid` app seven guards (4 binaries) | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | `0` | 44 | 0 | 0 | 46.27 | 135.43 / 3.00 | [run_app_guards.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_app_guards.log) |
| Volume gate | `tools/gate/volumes.sh` | `0` | 39 bodies compared, 0 not compared, all as recorded | 0 | 0 | 120.30 | 267.94 / 3.20 (271.0 s CPU) | [run_volumes.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/run_volumes.log) |

---

## 6. What was not run

- `tools/gate/demos.sh` (not requested in Stage 2; no UI/app code changed, and the 3 demo fixtures were verified on both routes in Steps 1 and 2 with 0 changes).
- `solid` app test modules outside `finish::` and the seven source guards (not requested in Stage 2).
- Hidden GUI window drive (not needed; no UI files changed).
- Law A2 take-out (Law A2 was left out per the go-on rule).

---

## 7. Repository state

### `git log --oneline 18ea0829..HEAD`

```text
6df5f7f8 (HEAD -> chamferabout1) changelog: record triangle finish body check (N-526) and open filletcurve1/sweepdoubt1 items
c269db1f tests: add chamferabout1 Fault 1 and 252-cell chain body checks (N-526)
f64ec9e4 engine: show a triangle finish only if it is a closed, changed body (Law A1, N-526)
```

### `git status --short`

```text
(empty)
```

