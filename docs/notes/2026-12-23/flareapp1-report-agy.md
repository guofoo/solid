# `flareapp1`: the three red app tests of the batch `ready22z`, the engineer's report

agy engineer (fresh; conversation `fc9088aa-863f-4be2-867f-58b06ac2ab01`), worktree agyD, branch `flareapp1`, head `50c135235` (one commit over `125aaa39`); base folder runE at `c8f870f0`. Started 2026-12-23 08:36:33, ended 11:20:25 with status SUCCESS. Brief: `flareapp1-brief.md`. Evidence: `flareapp1-evidence/` (logs over 200 KB are gzipped). The report follows as written.

---

Arm A — all three previously red app tests are green on `flareapp1` head `50c135235`.

## 1. Measurement

### 1a. The three red tests on the batch (`125aaa39`)

Count of app test processes before run (`08:38:31 PST`): `1`.
Run start `08:39:00 PST`, end `08:39:55 PST`, exit `101`, `0 passed; 3 failed` in `10.82s` (wall `55s`). Log: `1a-three-tests.out`.

The three tests reproduced the node's panic lines word for word:
- `finish::reach_table::a_branch_the_kernel_will_not_round_says_its_reach_then_that_it_is_not_known` (`app/src/finish/reach_table.rs:419:5`): `10 of 12 cells of the branch failed` (`ToolThenClick` panic on `Option::unwrap()` at `reach_table.rs:312:79`; `SelectedThenTool` receipt is kernel refusal and no body drawn; `EdgesAdd` and `EdgesTakeAway` no body drawn; `UsePick` row says `Some("1 edge picked")` and `exact=true`).
- `finish::reach_table::all_three_failures_stay_on_the_bar_after_the_stack_chamfer` (`app/src/finish/reach_table.rs:482:5`): bar shows the kernel's refusal for Chamfer 1 + Fillet 2 & Fillet 3 failures + `"There is more: select a marked row in the tree to read it"` instead of `"Created Chamfer 1. The run round the edges tangent to the pick is not known on an approximate body"` + all three failures.
- `refresh::tests::bar_answers::support::supports_on_both_routes` (`app/src/refresh/tests/bar_answers/support.rs:223:5`): `no flat face on Fillet 1 among ["the back of Box 1", "the front of Box 1", "the left of Box 1", "the right of Box 1", "the bottom of Box 1", "the top of Box 1", "the wall of Cylinder 1", "the top of Cylinder 1"]` (because `Fillet 1` in `approx.solid.unchecked` fails on the batch and passes `Union 1` on; row 15 `curved triangles` also used `measured_part!("approx")` and had been masked by row 8 panicking first).

### 1b. Engine probe on `main` (`c8f870f0`) vs batch (`125aaa39`)

Probe: `probes/probe_1bd.rs`. Logs: `1bd-batch.out` (batch), `1b-main.out` (`main` in `runE`, left clean). Table: `tables/1b-branch.tsv`.

**Stock (`Union 1`):**
- Exact (`MeshEngine::new`): `V = 27141.592654 ± 0.000002 mm³` (written `27141.593`), `A = 7428.318531 ± 0.000007 mm²` (written `7428.319`), exact to hand `24000 + 1000π = 27141.592654` and `6800 + 200π = 7428.318531`.
- Plain triangles (`MeshEngine::mesh_only`): `raw_V = 27137.606739 mm³` (`3.985915 mm³` below exact, from the 72-sided cylinder polygon), `shown_V = 27141.502864 ± 0.312189` (step `1`, written `27142`), `raw_A = 7428.119178`, `shown_A = 7428.816315 ± 2.333785` (step `10`, written `7430`).

**Picked-half straight cut hand figures:**
- Fillet 2 mm (30 mm straight): removes `(1 - π/4)·4·30 = 25.752220 mm³` → `27115.840433` on exact stock, `27111.854519` on triangle stock.
- Chamfer 1 mm (30 mm straight): removes `0.5·30 = 15.000000 mm³` → `27126.592654` on exact stock, `27122.606739` on triangle stock.

**On `main` (`c8f870f0`):** both finishes fall through to link 4 (plain triangles, identical raw mesh to `mesh_only`):
- **Fillet 2 mm:** `raw_V = 27095.477969`, `raw_A = 7421.737418`, `shown_V = 27100.302003 ± 46.952804` (step `100`, written `27100`), `shown_A = 7422.483054 ± 127.812630` (step `1000`, written `7000`). Raw volume removed from triangle stock is **`42.128770 mm³`** (`16.376549 mm³` more than the 30 mm half-cut, `20.362464 mm³` below exact stock minus half-cut).
- **Chamfer 1 mm:** `raw_V = 27119.698514`, `raw_A = 7417.210843`, `shown_V = 27124.723168 ± 22.937311` (step `100`, written `27100`), `shown_A = 7418.000888 ± 68.231042` (step `1000`, written `7000`). Raw volume removed from triangle stock is **`17.908225 mm³`** (`2.908225 mm³` more than the 30 mm half-cut, `6.894140 mm³` below exact stock minus half-cut).

**What `main`'s body actually is at the end of the cut (faces within 3 mm of `(0, 5, 20)` and `(-3, 5, 19)`):**
The straight cutter's profile lifts above `y = 5` by `size` (`y = 7` for Fillet 2, `y = 6` for Chamfer 1) and **gouges a rectangular undercut pocket directly into the side of Cylinder 1**:
- **Fillet 2 mm** (pocket `x ∈ [-5.985, 0]`, `y ∈ [5, 7]`, `z ∈ [18, 20]`):
  - `face[5]`: overhanging ceiling `n = (0, -1, 0)` at `y = 7`, area `8.1346 mm²` (`8.1346 × 2 = 16.2692 mm³` gouged out of Cylinder 1, accounting for the `16.377 mm³` excess removal).
  - `face[7]`: vertical back wall `n = (0, 0, +1)` at `z = 18`, `y ∈ [5, 7]`, area `11.9707 mm²`.
  - `face[4]`: step wall `n = (-1, 0, 0)` at `x = 0`, `y ∈ [3, 7]`, `z ∈ [18, 20]`, area `4.8620 mm²` (`4.0` inside cylinder + `0.862` fillet spandrel).
  - `face[6]`: fillet round surface (`x ∈ [-30, 0]`, `y ∈ [3, 5]`, `z ∈ [18, 20]`), full area `94.2209 mm²`.
  - `face[0]` front `n = (0, 0, 1)` (full `540.0000`, local `144.0000`), `face[1]` top `n = (0, 1, 0)` (full `2034.3739`, local `8.7160` on `x ≥ 0`), `face[2]` cylinder wall (full `615.2765`, local `51.4709` near `(0, 5, 20)` and `41.8746` near `(-3, 5, 19)`).
- **Chamfer 1 mm** (pocket `x ∈ [-4.347, 0]`, `y ∈ [5, 6]`, `z ∈ [19, 20]`):
  - `face[5]`: overhanging ceiling `n = (0, -1, 0)` at `y = 6`, area `2.9082 mm²` (`2.908225 × 1 = 2.908225 mm³`, matching the excess removal `17.908225 - 15.000000 = 2.908225 mm³` to 6 decimals).
  - Back wall cluster in `face[2]`: `n = (0, 0, +1)` at `z = 19`, `y ∈ [5, 6]`, area `4.3474 mm²`.
  - `face[4]`: step wall `n = (-1, 0, 0)` at `x = 0`, `y ∈ [4, 6]`, `z ∈ [19, 20]`, area `1.5000 mm²` (`1.0` inside cylinder + `0.5` chamfer triangle).
  - `face[6]`: chamfer bevel `n = (0, 0.707, 0.707)` (`x ∈ [-30, 0]`), full area `42.4264 mm²`.
  - `face[0]` front `n = (0, 0, 1)` (full `570.0000`), `face[1]` top `n = (0, 1, 0)` (full `2059.1476`), `face[2]` cylinder wall (full `627.9680`).

**On the batch (`125aaa39`):** both finishes are refused on both routes:
- Normal route: `"The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet."` and `"The exact kernel reports that the 1 mm chamfer cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet."`
- `mesh_only` route: `"The triangle model could not verify the 2 mm fillet."` and `"The triangle model could not verify the 1 mm chamfer."`

### 1c. Which line refuses on the batch

Table: `tables/1c-refusal.tsv`. Logs: `1c-trace-out.out`, `1c-check-out.out`.

The refusal comes from **`crates/engine/src/finish.rs:743`** (`straight_tool`):
```rust
reach[i] = rails::trace(mesh, end, out, &points, rails).ok_or("unverified end")?;
```
At `end = (-30, 5, 20)` (`out = (-1, 0, 0)`), `rails::trace` returns `Some(0.0)` and records 2 rail ends. At `end = (0, 5, 20)` (`out = (1, 0, 0)`), there is neither a stock trim running across the front face nor a square cap at `x = 0`, so `rails::trace` returns `None` (`"unverified end"`), which `blend` turns into the finish refusal (and on the normal route `approximation::finish_error` surfaces the exact kernel's refusal sentence).

- **Taking out `rails::trace`'s refusal alone** (`unwrap_or(0.)` at `finish.rs:743`, keeping `check_blend_body`'s `rail.complete` check at `finish.rs:517`): builds `main`'s exact undercut body for both finishes on both routes (`Fillet 2`: `raw_V = 27095.477969`, `shown_V = 27100.302003 ± 46.952804`; `Chamfer 1`: `raw_V = 27119.698514`, `shown_V = 27124.723168 ± 22.937311`).
- **Taking out `check_blend_body`'s rail check alone** (`finish.rs:517`, keeping `rails::trace` intact): still refuses both finishes on both routes with the exact same sentences, because `straight_tool` returns `Err("unverified end")` before the Boolean and `check_blend_body` are reached.

**Decision: Arm A.** The refusal is law R's own end-verification check (`rails::trace` in `straight_tool`), and `main`'s body on `branch.solid` is not a finish of that edge: both Fillet 2 and Chamfer 1 gouge a rectangular undercut pocket (`16.377 mm³` and `2.908 mm³`) directly into Cylinder 1's side.

### 1d. Whether the situation of N-340 still exists on the batch

Table: `tables/1d-n340.tsv`. Probes: `probes/probe_1bd.rs`, `probes/probe_1d2.rs`, `probes/probe_1d3.rs`, `probes/probe_1d4.rs`. Logs: `1bd-batch.out`, `1d2-batch.out`, `1d3-batch.out`, `1d4-batch.out`.

**Search for `"not known on an approximate body"`:**
- Production code: `app/src/finish.rs:437` (`FinishAnswer::Approximate => "on an approximate body"` in `unsaid_run`) and `crates/model/src/document/finish_edges.rs:148` (`FinishAnswer::Approximate => return unknown("on an approximate body".into())`).
- Tests: `app/src/finish/reach_table.rs:350,359,478`.

**Does N-340's situation still exist on the batch? Yes.**
We tested 19 parts built from real commands with exact stocks and true corners (no tangent branch). Several parts with multi-edge tangent runs (`pre_run > 1 edge`) are refused by the exact kernel and still built from triangles on the batch with `exact = false` and `finish_runs = []` (producing `FinishAnswer::Approximate`, so the window states the reach before the build and then withdraws it with `"not known on an approximate body"` on both bar and row):
- **`flared0.4_arcR5`** (`app/src/finish/reach_parts/flared-arc.solid`): extruded sketch with a `0.4 mm` short edge, `45°` flare on the left and a tangent `R5` arc + `15 mm` right edge (`stock_exact = true`, exact hand tangent run `3 edges, 0.4 + 2.5π + 15 = 23.254 mm`). **Fillet 2 mm** is refused by the exact kernel (`Fillet Merge Failure: Result Is Not A Closed Manifold Solid`) and built from triangles (`exact = false`, `own_run = None`). **Chamfer 1 mm** is refused by the exact kernel (`chamfer: the result is not a closed solid`) and built from triangles via `chamfer_chain` Link 2, which verifies `cuts_whole_run` and reports `own_run = Some(3 edges, 23.254 mm)`.
- **`tilted_15deg_vR8`**: `Box 40×20×40` + vertical `Fillet R8` at `(20, 0, 20)` + `Box 100×20×100` cut tilted `15°` about X at `(0, 15, 0)` (`stock_exact = true`, `3 edges, 77.894 mm`; at `y = 16`, `3 edges, 74.030 mm`). **Fillet 2 mm** is exact-refused and triangle-built with `own_run = None`; **Chamfer 1 mm** is Link 2-built with `own_run = Some(3 edges)`.
- **`bend2deg`**: extruded sketch with two `20 mm` edges meeting at a `2°` bend (`stock_exact = true`, `2 edges, 40.000 mm`). **Fillet 2 mm** is exact-refused and triangle-built with `own_run = None`; **Chamfer 1 mm** is Link 2-built with `own_run = Some(2 edges, 40.000 mm)`.
- **`5a_lug_F2.5`** (7 edges, `141.115 mm`, Fillet 2.5) and **`6a_flared_arcR2_F2.5`** (3 edges, `23.142 mm`, Fillet 2.5): exact-refused and triangle-built with `own_run = None`.
- Single-edge true-corner exact-refused parts (`1a_trap4_C2`, `1b_trap4_F2`, `7_trap0.4_h4`, `8_flared0.4_hole`, `8a/b_cyl_flat_x-10`): exact-refused and triangle-built.

Every line of N-340 in `app/src/finish.rs:437` and `crates/model/src/document/finish_edges.rs:148` remains reachable on the batch.

## 2. Repair (Arm A, commit `50c135235`)

1. **`app/src/finish/reach_table.rs` — case `branch` and new case `flared arc`:**
   - Replaced `triangles`/`refused` booleans with an explicit `Outcome` enum (`Exact`, `Triangles`, `RefusedToTriangles`, `RefusedByBoth`).
   - **`branch` (`Outcome::RefusedByBoth`):** all 12 cells assert the refusal directly from the code that produces each sentence:
     - `ToolThenClick`, `SelectedThenTool`, `EveryEdge` (Chamfer): `finish_refusal.rs` kernel sentence (`"The exact kernel reports that the {size} mm {kind} cannot close the corner at (0.000, 5.000, 20.000), where {2|4} of the selected edges meet."`), no item added (`doc.items().len() == 3`), `Union 1` shown as it was (`input_volume`).
     - `EveryEdge` (Fillet): `finish_refusal.rs` `MeshFinish` via `approximation::finish_error` (`"The triangle model could not verify the 2 mm fillet."`), no item added, `Union 1` shown as it was.
     - `EdgesAdd`, `EdgesTakeAway`: `FinishEdges::applied_failed` receipt (`"{name} now has {n} edges, and it failed: {kernel}. Undo takes the edit back"`), `failures[&id]` holds the kernel sentence, no body of `id` drawn, `Union 1` shown as it was, row line from `FinishEdges::stored_words` (`FinishAnswer::Failed`: `". How far {name} runs on round the edges tangent to {it|them} is not known while {name} fails"`).
     - `UsePick`: `finish.rs:637` kernel sentence receipt, feature stays suppressed with its original seed edge unchanged, passed-on `Union 1` body unchanged under `id`, row line keeps `"1 edge picked"`.
   - **`flared arc` (`app/src/finish/reach_parts/flared-arc.solid`, `Outcome::RefusedToTriangles`, test `a_flared_arc_the_kernel_refuses_says_its_reach_then_that_it_is_not_known`):** keeps the N-340 subject across all 12 cells: Fillet 2 mm states `3 edges, 23.254 mm in all` before the build and in the receipt, then withdraws it with `"not known on an approximate body"` on both bar and row; Chamfer 1 mm confirms its verified 3-edge Link 2 run on triangles.

2. **`app/src/finish/reach_table.rs` — `all_three_failures_stay_on_the_bar_after_the_stack_chamfer`:**
   - Probed all 16 edges of `Union 1` in `stack.solid.unchecked` (`probe-stack-clear.out`). All 4 edges of the tangent branch at `(0, 5, 20)` refuse on the batch; all remaining 12 edges have `run = 1 edge` (`runs_on == false`), so the longest receipt the batch can create on `stack.solid.unchecked` is **`"Created Chamfer 1"`** (17 chars, vs `"Created Fillet 1"` 16, `"Created Shell 1"` 15, `"Created Hole 1"` 14), created on Box 1's back top edge `branch.seed = [0., 5., -20.]`.
   - Asserts `"Created Chamfer 1"` + all three failed Fillet notices on the status bar, `hint.visible()`, `hint.area().rect(&w.cx).size.x == 0.`, and `bar_lines == 3` at 760 pt.

3. **`app/src/refresh/tests/bar_answers/support.rs` — `supports_on_both_routes`:**
   - Generated `app/src/refresh/tests/bar_answers/triangle-fillet.solid` using `Document` (`Sketch` of the 4-point trapezoid `(-0.25,0),(0.25,0),(10.25,10),(-10.25,10)` + `Extrude 1` height 3 + `Fillet 1` radius 2 at `[0, 0, 3]`), which builds from triangles (`exact = false`) with 5 flat faces and 1 curved face on both `main` and the batch.
   - Used `TRIANGLE` (`include_str!("triangle-fillet.solid")`) for row 8 (`"triangle"`, `Face("flat face on Fillet 1")`, `FIXED`) and also row 15 (`"curved triangles"`, `Face("curved face on Fillet 1")`, `"That face on Fillet 1 is curved."`, which also pointed at `measured_part!("approx")` and had been masked by row 8 panicking first). All other 27 pairs are untouched.
   - Both `flared-arc.solid` and `triangle-fillet.solid` pass `every_tracked_part_round_trips` staged on `flareapp1` (`roundtrip.out`, `12.14s`) and open and build cleanly on `main` `c8f870f0` (`check-parts-main.out`).

4. **`app/src/finish/reach_table.rs` — `saved_approx_document_opens_with_fillet_failed_and_unchanged_on_save`:**
   - Opens a `TempPlace` copy of `docs/notes/2026-12-15/finishsay1-stage1-evidence/parts/approx.solid.unchecked` via `app.open_from` and settles. What a person reads verbatim on the batch:
     - **Tree:** `[("Part 1", Built), ("Box 1", Built), ("Union 1", Built), ("Cylinder 1", Built), ("Fillet 1 (failed)", Failed)]`.
     - **Status bar on open:** `"Opened approx.solid.unchecked. Fillet 1 failed. The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet"`.
     - **Status bar with `Fillet 1` selected:** `"Selected Fillet 1. The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick"`.
     - **Properties lines (`Fillet 1` selected):**
       - `selection_note`: `"Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick"`
       - `size_heading`: `"Size (mm)"`, Radius field in `shown_fields`: `"2"`
       - `edges_said`: `"1 edge picked: Box 1 edge (front / top). How far Fillet 1 runs on round the edges tangent to it is not known while Fillet 1 fails"`
       - `build_state`: `"The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick"`
       - `position_heading`: `"Part 1 position (mm)"`
     - **Document preserved:** `Fillet 1` (`id = 4`, `suppressed = false`, `source = 3`, `radius = 2.0`, `edges = [[-15.0, 5.0, 20.0]]`, `pick_names = [Some("Box 1 edge (front / top)")]`).
     - **Re-save unchanged:** `Command::Save` writes back the exact same bytes (`after_bytes == saved`).

5. **`crates/model/tests/chamfer_branch.rs` (beside `crates/model/tests/chamfer_flare/`):**
   - `tangent_branch_is_refused_on_both_routes`: asserts both Fillet 2 mm and Chamfer 1 mm on `Box 60×10×40 + Cylinder r=10 h=10 at (0, 10, 10)` refuse with the exact kernel sentence on `MeshEngine::new()` and `"The triangle model could not verify the {size} mm {tool}."` on `MeshEngine::mesh_only()`.
   - `clear_foot_builds_at_hand_figure_within_doubt`: asserts the same Box and Cylinder with `Cylinder 1` at `(0, 10, 5)` (foot 5 mm clear of `z = 20`) builds exact on `MeshEngine::new()` and in triangles on `MeshEngine::mesh_only()`, both inside doubt of hand volume and area (`Fillet 2`: `27090.088213 mm³`, `7375.097275 mm²`; `Chamfer 1`: `27111.592654 mm³`, `7392.171344 mm²`).

## 3. Take-outs (N-103)

Taking out the batch's check at `crates/engine/src/finish.rs:743` (`rails::trace(...).ok_or("unverified end")?` → `unwrap_or(0.)`) alone on head `50c135235`:
- **Model (`chamfer_branch`, `3-takeout-model-out.out`):** exit `101`, `1 passed; 1 failed` (`0.36s`) — panic line:
  `crates/model/tests/chamfer_branch.rs:43:14: fillet 2 mm must refuse on normal route: Mesh { exact: false, ... volume: 27095.47796919658 ... }`
- **App moved tests (`3-takeout-app-out.out`, app count before = `0`):** exit `101`, `0 passed; 2 failed` (`9.98s`) — panic lines:
  - `app/src/finish/reach_table.rs:614:5: assertion left == right failed` (`left: [..., ("Fillet 1", Built)]`, `right: [..., ("Fillet 1 (failed)", Failed)]`)
  - `app/src/finish/reach_table.rs:506:5: 10 of 12 cells of the branch failed` (`branch / ToolThenClick / Fillet: the receipt is "Created Fillet 1, which runs on round the edges tangent to the pick: 4 edges, 122.832 mm in all", expected "The exact kernel reports that the 2 mm fillet cannot close the corner at (0.000, 5.000, 20.000), where 2 of the selected edges meet."`, etc.)
- **Restored (`git checkout -- crates/engine/src/finish.rs`, `git status --short` empty):**
  - `chamfer_branch` (`3-takeout-model-in.out`): exit `0`, `2 passed; 0 failed` (`0.28s`).
  - App tests (`4-three-tests.out`, `4-app-finish.out`): exit `0`, all green.

## 4. Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, foreground)

All dates are `2026-12-23 PST`.

| Start | App count before | Run | Exit | Counts | Seconds (test / wall) | Log |
|---|---:|---|---:|---|---|---|
| 08:39:00 | 1 (08:38:31) | 1a: three failing app tests on `125aaa39` | 101 | 0 passed / 3 failed | 10.82s / 55s | `1a-three-tests.out` |
| 08:43:44 | — | 1b+1d probe on batch (`125aaa39`) | 0 | 2 passed / 0 failed | 5.41s / 7s | `1bd-batch.out` |
| 08:44:15 | — | 1b probe on `main` (`c8f870f0`, `runE`) | 0 | 1 passed / 0 failed | 0.13s / 2s | `1b-main.out` |
| 08:45:24 | — | 1c probe (`rails::trace` refusal out) | 0 | 1 passed / 0 failed | 0.13s / 4s | `1c-trace-out.out` |
| 08:46:10 | — | 1c probe (`rail.complete` check out) | 0 | 1 passed / 0 failed | 0.13s / 6s | `1c-check-out.out` |
| 08:48:10 | — | 1d2 candidate search on batch | 0 | 1 passed / 0 failed | 3.01s / 6s | `1d2-batch.out` |
| 08:49:25 | — | 1d3 tagged `tilted_top` probe on batch | 0 | 1 passed / 0 failed | 0.27s / 2s | `1d3-batch.out` |
| 08:50:52 | — | 1d4 tagged candidate search on batch | 0 | 1 passed / 0 failed | 2.05s / 4s | `1d4-batch.out` |
| 08:54:36 | — | Stack edges + clear-foot control probe | 0 | 1 passed / 0 failed | 2.31s / 3s | `probe-stack-clear.out` |
| 08:58:59 | — | Generate `triangle-fillet.solid` + verify tilted | 0 | 1 passed / 0 failed | 3.76s / 4s | `gen-parts.out` |
| 08:59:49 | — | Generate `flared-arc.solid` + verify all routes | 0 | 1 passed / 0 failed | 0.57s / 2s | `gen-flared-arc.out` |
| 09:07:32 | 0 (09:07:12) | 5 updated/new app tests | 0 | 5 passed / 0 failed | 39.63s / 49s | `2-5tests-pass.out` |
| 09:08:55 | — | `every_tracked_part_round_trips` (2 new `.solid` staged) | 0 | 1 passed / 0 failed | 12.14s / 107s | `roundtrip.out` |
| 09:11:36 | 0 (09:10:59) | App source guards (all 25 filters, `notes/app-source-guards.txt`) | 0 | 140 passed / 0 failed | 353.60s / 354s | `4-guards.out` |
| 09:18:13 | — | Verify 2 new `.solid` parts open on `main` (`runE`) | 0 | 1 passed / 0 failed | 0.03s / 3s | `check-parts-main.out` |
| 09:19:10 | — | Take-out (`finish.rs:743`): `chamfer_branch` | 101 | 1 passed / 1 failed | 0.36s / 9s | `3-takeout-model-out.out` |
| 09:20:00 | 0 (09:19:36) | Take-out (`finish.rs:743`): moved app tests | 101 | 0 passed / 2 failed | 9.98s / 22s | `3-takeout-app-out.out` |
| 09:20:45 | — | Take-out restored: `chamfer_branch` | 0 | 2 passed / 0 failed | 0.28s / 6s | `3-takeout-model-in.out` |
| 09:21:26 | — | Model `chamfer_branch`, `chamfer_flare`, `chamfer_runs`, `chamferend` | 0 | 30 passed / 0 failed (2+7+19+2) | 124.85s / 127s | `4-model-binaries.out` |
| 09:23:59 | — | Engine `solid-engine --lib` | 0 | 183 passed / 0 failed | 7.72s / 20s | `4-engine-lib.out` |
| 09:24:45 | — | `tools/gate/volumes.sh` | 0 | 39 compared / 0 skipped | 294.9s CPU / 107s wall | `4-volumes.out` |
| 09:27:14 | 0 (09:26:46) | 3 app tests by name on head `50c135235` | 0 | 3 passed / 0 failed | 45.95s / 53s | `4-three-tests.out` |
| 09:29:04 | 0 (09:28:24) | App `finish::` whole | 0 | 118 passed / 0 failed | 174.64s / 175s | `4-app-finish.out` |
| 09:32:47 | 0 (09:32:14) | App `mass_properties::` whole | 0 | 47 passed / 0 failed | 771.27s / 772s | `4-app-mass-properties.out` |
| 09:47:15 | 0 (09:46:41) | App `refresh::` whole | 0 | 253 passed / 0 failed | 5479.41s / 5480s | `4-app-refresh.out` |

Zero other tests of the app failed in any run.

## What was not run

- No window was opened and no demo script (`tools/gate/demos.sh`) was run, as directed ("This work opens no window: the app is not started, hidden or otherwise").
- The remaining app test modules outside `finish::`, `refresh::`, `mass_properties::`, and the 25 source-guard filters were not run (not requested; already green on the node's run of `ready22z`).
- The full `solid-model` and `solid-engine` integration test crates outside the requested binaries (`chamfer_flare`, `chamfer_runs`, `chamferend`, `chamfer_branch`, `every_tracked_part_round_trips`, `solid-engine --lib`) were not run (not requested; already green on the node's run of `ready22z`).

## Files changed over `125aaa39`

- `app/src/finish/reach_table.rs` — covered by all 25 app source guards (N-551, `4-guards.out`: `140 passed; 0 failed`) and `finish::` (`118 passed; 0 failed`).
- `app/src/finish/reach_parts/flared-arc.solid` — staged and verified by `every_tracked_part_round_trips` (`roundtrip.out`: `1 passed`) and on `main` (`check-parts-main.out`).
- `app/src/refresh/tests/bar_answers/support.rs` — covered by all 25 app source guards (N-551, `4-guards.out`: `140 passed; 0 failed`) and `refresh::` (`253 passed; 0 failed`).
- `app/src/refresh/tests/bar_answers/triangle-fillet.solid` — staged and verified by `every_tracked_part_round_trips` (`roundtrip.out`: `1 passed`) and on `main` (`check-parts-main.out`).
- `crates/model/tests/chamfer_branch.rs` — covered by all 25 app source guards (N-551, `4-guards.out`: `140 passed; 0 failed`) and `chamfer_branch` (`2 passed; 0 failed`).

## Repository state and running processes

- Branch: `flareapp1`, head `50c135235da9cb4f43c16c91a729d610dd6db0f2` (1 commit over `125aaa394`).
- `git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/agyD`: empty.
- Base folder `/Users/edwardtan/git/solid-new/.worktrees/new/runE`: detached at `c8f870f0a140c704d2b460556dbf24c05fbdee49`, `git status --short`: empty.
- Nothing of mine is still running.
