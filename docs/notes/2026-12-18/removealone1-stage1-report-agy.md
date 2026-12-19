# removealone1, stage 1: the agy engineer's measurement (2026-12-18, 17:08 to 17:24)

The engineer's report (`report.md` in its folder), kept as it came; its three tables and its probe are in `removealone1-stage1-evidence/` beside this note. No source changed, no commit.

---

# removealone1, stage 1: measurement report

- **Branch / HEAD:** `removealone1` at `6cf517db` (matches `main`; no source kept changed, no commits added)
- **Started:** `Fri Dec 18 17:08:42 PST 2026`
- **Finished:** `Fri Dec 18 17:24:28 PST 2026`
- **Probe:** [removealone1_probe.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/removealone1_probe.rs) (run as `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid-model --test removealone1_probe -- --nocapture --test-threads=1`, `3 passed; 0 failed; finished in 49.67s`, then removed from the worktree and copied here; `solid` binary was never run)
- **Tables beside this report:**
  - [main_table.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/main_table.tsv) (360 rows: 112 original cells + 112 `ctrl_before_wrap` + 24 `ctrl_before_root` + 112 `ctrl_copy`)
  - [extra_table.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/extra_table.tsv) (120 rows: missing/boundary cells)
  - [neighbours_table.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/neighbours_table.tsv) (308 rows: suppress, remove with unrelated finish, remove with unrelated part, chained Mirror of Linear Pattern 1D)
- **Stop conditions:** Fault reproduces on `main` (104/104 buildable core cells fail). **Zero** cells lost work beyond a failed row (0 unexpected item removals, 0 silent wrong-face picks, 0 volume mismatches against ground truth across all 788 measured rows).

---

## 1. The table of what fails

### Core matrix (`main_table.tsv`, 4 originals × 4 repeats × 7 later features = 112 cells + 248 controls)

Originals:
- `boss`: 10×10×10 boss (`CombineMode::Union`) on a 100×100×10 plate, repeated as a feature (`whole_body = false`).
- `pocket`: 10×10×8 blind pocket (`CombineMode::Cut`) in a 100×100×20 plate, repeated as a feature (`whole_body = false`).
- `hole`: Ø10×8 blind `Hole` in a 100×100×20 plate, repeated as a feature (`whole_body = false`).
- `whole_body`: single 16×16×20 `Extrude`, repeated whole (`whole_body = true`).

Repeats (all with `keep = true` for Mirror): `linear_1d`, `linear_2d`, `circular`, `mirror`.

Later features on the **original**: `chamfer` (1 mm), `fillet` (1 mm), `sketch_extrude` (attached face sketch + circle + Union Extrude), `hole` (Ø3×4 blind Hole with anchored pick), `shell` (1 mm opening the original face), `up_to_face` (Cut from z = −2 Up to Face), `plane` (offset Reference Plane on the original face, evaluated by `reference_plane_query`; its consumer `build_history` is also measured in `extra_table.tsv` under `plane_with_consumer`).

Removal: `doc.delete_rows(&[repeat_id], &HashSet::new())`, matching `app/src/selection/delete.rs` (`delete_alone` / `delete_unasked`) when keeping the later feature.

| Variant | Rows | Before → After | `plan.asks()` = true | Undo matches before | Redo matches after | Save+Reopen matches after | Work loss |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| `original` (main) | 112 | **104 `OK -> FAIL`**, 8 `FAIL -> FAIL`\* | **112 / 112** | 112 / 112 | 112 / 112 | 112 / 112 | 0 |
| `ctrl_before_wrap` | 112 | **88 `FAIL -> OK`**, 16 `OK -> OK`\*\*, 8 `FAIL -> FAIL`\* | 0 / 112 | 112 / 112 | 112 / 112 | 112 / 112 | 0 |
| `ctrl_before_root` (`whole_body`, non-plane) | 24 | **24 `OK -> OK`** | 0 / 24 | 24 / 24 | 24 / 24 | 24 / 24 | 0 |
| `ctrl_copy` | 112 | **104 `OK -> FAIL`**, 8 `FAIL -> FAIL`\* | 112 / 112 | 112 / 112 | 112 / 112 | 112 / 112 | 0 |

\* **The 8 `FAIL -> FAIL` cells** are `pocket + shell` (4 repeats) and `hole + shell` (4 repeats). A recessed blind pocket floor or blind hole floor (at z = 12) is not outermost along `+Z` (plate top is at z = 20), so `Shell` refuses **before** removal with:
`Shell 1: Only the outermost face can be opened. The picked plane is at 12.000 mm and the outermost is at 20.000 mm along its normal.`
After removal of the repeat alone, the error changes to the missing-pick failure (because pick lookup runs before the outermost check):
`Shell 1: Shell 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` (pocket) and
`Shell 1: Shell 1: the floor of Hole 1 is gone. The saved pick needs a replacement.` (hole).
An end-trimming Cut whose wall **is** outermost (`cut_outermost_shell` in `extra_table.tsv`) builds `OK` before removal and fails `FAIL` after removal.

\*\* **The `ctrl_before_wrap` finding (symmetric fault):** When a later feature is made on the original **before** the repeat exists (so its saved `PickName` has no `instance 0`), and the repeat is then inserted between original and later via `doc.wrap_body` (rollback + insert repeat):
- For the 16 `plane` cells (`OK -> OK`): `wrap_body` updates `sk.attachment.target` but does not repoint `PlaneFace.target`, so `Plane` stayed targeting `orig` below the repeat and succeeded both before and after.
- For the other 88 buildable cells (`FAIL -> OK`): the later feature **fails while the repeat is present** with the exact same `"is gone"` message (because the body now adds `instance 0`, which fails `p.faces == name.faces` against the unqualified saved name), and **recovers (`OK`, exact ground-truth volume)** once the repeat is removed.

#### Verbatim failure sentences for all 112 `original` cells (identical across `linear_1d`, `linear_2d`, `circular`, `mirror`)

Copied verbatim from `main_table.tsv` (`after_err`; `reopen_err` and `redo` are byte-identical in all 112 rows):

| Original | Feature | Before → After | Verbatim failed row sentence(s) |
| --- | --- | --- | --- |
| `boss` | `chamfer` | `OK -> FAIL` | `Chamfer 1: Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `boss` | `fillet` | `OK -> FAIL` | `Fillet 1: Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `boss` | `sketch_extrude` | `OK -> FAIL` | `Union 2: Union 2: its tool Extrude 3 failed \|\| [waiting] Extrude 3: Extrude 3 waits for Sketch 3, which failed: the end of Extrude 2 is gone. Pick a flat face. \|\| Sketch 3: Sketch 3: the end of Extrude 2 is gone. Pick a flat face.` |
| `boss` | `hole` | `OK -> FAIL` | `Hole 1: Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` |
| `boss` | `shell` | `OK -> FAIL` | `Shell 1: Shell 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` |
| `boss` | `up_to_face` | `OK -> FAIL` | `Cut 1: Up to Face: the end of Extrude 2 is gone. Pick a flat face and set End to Up to Face again.` |
| `boss` | `plane` | `OK -> FAIL` | `Plane 1: Plane 1: the end of Extrude 2 is gone. Pick a flat face.` |
| `pocket` | `chamfer` | `OK -> FAIL` | `Chamfer 1: Chamfer 1: edge at Extrude 1 end / Extrude 2 Line 2 is gone. The saved pick needs a replacement.` |
| `pocket` | `fillet` | `OK -> FAIL` | `Fillet 1: Fillet 1: edge at Extrude 1 end / Extrude 2 Line 2 is gone. The saved pick needs a replacement.` |
| `pocket` | `sketch_extrude` | `OK -> FAIL` | `Union 1: Union 1: its tool Extrude 3 failed \|\| [waiting] Extrude 3: Extrude 3 waits for Sketch 3, which failed: the end of Extrude 2 is gone. Pick a flat face. \|\| Sketch 3: Sketch 3: the end of Extrude 2 is gone. Pick a flat face.` |
| `pocket` | `hole` | `OK -> FAIL` | `Hole 1: Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` |
| `pocket` | `shell` | `FAIL -> FAIL` | `Shell 1: Shell 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` |
| `pocket` | `up_to_face` | `OK -> FAIL` | `Cut 2: Up to Face: the end of Extrude 2 is gone. Pick a flat face and set End to Up to Face again.` |
| `pocket` | `plane` | `OK -> FAIL` | `Plane 1: Plane 1: the end of Extrude 2 is gone. Pick a flat face.` |
| `hole` | `chamfer` | `OK -> FAIL` | `Chamfer 1: Chamfer 1: edge at Extrude 1 end / Hole 1 wall is gone. The saved pick needs a replacement.` |
| `hole` | `fillet` | `OK -> FAIL` | `Fillet 1: Fillet 1: edge at Extrude 1 end / Hole 1 wall is gone. The saved pick needs a replacement.` |
| `hole` | `sketch_extrude` | `OK -> FAIL` | `Union 1: Union 1: its tool Extrude 2 failed \|\| [waiting] Extrude 2: Extrude 2 waits for Sketch 2, which failed: the floor of Hole 1 is gone. Pick a flat face. \|\| Sketch 2: Sketch 2: the floor of Hole 1 is gone. Pick a flat face.` |
| `hole` | `hole` | `OK -> FAIL` | `Hole 2: Hole 2: the floor of Hole 1 is gone. The saved pick needs a replacement.` |
| `hole` | `shell` | `FAIL -> FAIL` | `Shell 1: Shell 1: the floor of Hole 1 is gone. The saved pick needs a replacement.` |
| `hole` | `up_to_face` | `OK -> FAIL` | `Cut 1: Up to Face: the floor of Hole 1 is gone. Pick a flat face and set End to Up to Face again.` |
| `hole` | `plane` | `OK -> FAIL` | `Plane 1: Plane 1: the floor of Hole 1 is gone. Pick a flat face.` |
| `whole_body` | `chamfer` | `OK -> FAIL` | `Chamfer 1: Chamfer 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_body` | `fillet` | `OK -> FAIL` | `Fillet 1: Fillet 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_body` | `sketch_extrude` | `OK -> FAIL` | `Union 1: Union 1: its tool Extrude 2 failed \|\| [waiting] Extrude 2: Extrude 2 waits for Sketch 2, which failed: the end of Extrude 1 is gone. Pick a flat face. \|\| Sketch 2: Sketch 2: the end of Extrude 1 is gone. Pick a flat face.` |
| `whole_body` | `hole` | `OK -> FAIL` | `Hole 1: Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement.` |
| `whole_body` | `shell` | `OK -> FAIL` | `Shell 1: Shell 1: the end of Extrude 1 is gone. The saved pick needs a replacement.` |
| `whole_body` | `up_to_face` | `OK -> FAIL` | `Cut 1: Up to Face: the end of Extrude 1 is gone. Pick a flat face and set End to Up to Face again.` |
| `whole_body` | `plane` | `OK -> FAIL` | `Plane 1: Plane 1: the end of Extrude 1 is gone. Pick a flat face.` |

**Notable `delete_plan` finding across all 112 `original` cells:** `doc.delete_plan(&[repeat], &HashSet::new())` reports `asks() = true` and puts the later feature(s) in `built_on` for **all 112 / 112** original cells (offering `Delete <Repeat> only` on all 112), because `delete_plan::named_items` walks `face.parents` and treats `instance 0` as a `Reference::Face` dependency on the repeat.

### Added / missing cells (`extra_table.tsv`, 120 rows) and why each was added

| Category | Rows | Why added | Before → After | `plan.asks()` | Representative verbatim sentence |
| --- | ---: | --- | --- | ---: | --- |
| `boss_whole_body` | 24 | `Kind::default_whole_pattern()` defaults Union (boss) to `whole_body = true` | **24 `OK -> FAIL`** | 24/24 | `Chamfer 1: Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `both_faces_repeated` | 16 | Pocket/Hole floor edges have **both** incident faces from the repeated feature (main rim edges have 1 plate face + 1 feature face) | **16 `OK -> FAIL`** | 16/16 | `Chamfer 1: Chamfer 1: Hole 1 edge (floor / wall) is gone. The saved pick needs a replacement.` |
| `cut_outermost_shell` | 2 | End-trimming Cut whose wall IS outermost so `Shell` builds cleanly before removal | **2 `OK -> FAIL`** | 2/2 | `Shell 1: Shell 1: the side of Extrude 2 along Line 2 is gone. The saved pick needs a replacement.` |
| `attached_sketch_proj_edge` | 4 | Sketch attached to the **plate** top (no `instance 0` on face) projecting an edge of the repeated boss (`instance 0` on edge): `ProjectedEdge.source` is `None` | **4 `OK -> FAIL`** | 4/4 | `[waiting] Union 2: Union 2 waits for Sketch 3, which failed: Sketch 3: edge at Extrude 1 end / Extrude 2 Line 2 is gone. \|\| [waiting] Extrude 3: Extrude 3 waits for Sketch 3, which failed: Sketch 3: edge at Extrude 1 end / Extrude 2 Line 2 is gone. \|\| Sketch 3: Sketch 3: edge at Extrude 1 end / Extrude 2 Line 2 is gone.` |
| `free_plane_proj_edge` | 4 | Sketch on a **free base plane** projecting an edge of repeated `whole_body`: `ProjectedEdge.source` is `Some`, which invokes `same_original_surfaces` (`part_reference.rs:165`) | **4 `OK -> OK`** | **4/4** (!) | *(succeeds, exact volume — yet `delete_plan` still falsely claims the sketch is `built_on` the repeat!)* |
| `hole_two_edges_on_plate` | 4 | Hole on plate top (no `instance 0` on face) positioned from two straight edges of the repeated boss (uses `Mesh::boundary_line`) | **4 `OK -> FAIL`** | 4/4 | `Hole 1: Hole 1: edge at Extrude 1 end / Extrude 2 Line 2 is gone. Pick two edges again.` |
| `hole_two_edges_on_orig` | 4 | Hole on `whole_body` top positioned from two straight edges of `whole_body` (fails on face lookup before edges) | **4 `OK -> FAIL`** | 4/4 | `Hole 1: Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement.` |
| `radial_hole` | 4 | `RadialHole` (`hole_on_cylinder`) on a cylindrical boss or cylindrical whole body | **4 `OK -> FAIL`** | 4/4 | `Hole 1: Hole 1: the side of Extrude 2 along Circle 1 is gone. Press Replace Reference, then click the new cylindrical face.` |
| `hole_at_sketch_points` | 2 | Hole at 2 sketch points repeated as feature (`hole_instances` carries both point id and `(repeat, 0)`) | **2 `OK -> FAIL`** | 2/2 | `Chamfer 1: Chamfer 1: edge at Extrude 1 end / Hole 1 at Point 1 wall is gone. The saved pick needs a replacement.` |
| `second_repeat_pick` | 6 | Later `mirror_on_face`, `pattern_on_edge`, `pattern_about_pick` referencing an original face, edge, or Hole cylinder wall | **6 `OK -> FAIL`** | 6/6 | `Mirror 1: Mirror: the side of Extrude 1 along Line 3 is gone. Choose Front, Top or Right in Plane, or recreate the mirror with another face.` / `Linear Pattern 2: Pattern: Extrude 1 edge (Line 2 / end) is gone. Choose X, Y or Z in Direction, or recreate the pattern with another edge.` / `Circular Pattern 1: Pattern: the wall of Hole 1 is gone. Choose X, Y or Z in Axis, or recreate the pattern with another pick.` |
| `rib_feature` | 2 | `Rib` is also in `Kind::repeatable()`; Chamfer on original Rib edge | **2 `OK -> FAIL`** | 2/2 | `Chamfer 1: Chamfer 1: Rib 1 edge (Line 1 / top) is gone. The saved pick needs a replacement.` |
| `plane_with_consumer` | 16 | Reference Plane on original face + Sketch on Plane + Extrude, evaluated via `build_history` (4 originals × 4 repeats) | **16 `OK -> FAIL`** | 16/16 | `[waiting] Extrude 3: Extrude 3 waits for Sketch 3, which failed: Plane 1: the end of Extrude 2 is gone. Pick a flat face. \|\| Sketch 3: Plane 1: the end of Extrude 2 is gone. Pick a flat face.` |
| `plate_own_face` | 12 | Control: Chamfer/Sketch+Extrude/Hole/Shell on the **plate's own** face/edge under a feature repeat (boss/pocket/hole) | **12 `OK -> OK`** | 0/12 | *(all 12 succeed with exact volume)* |
| `whole_body_merged` | 8 | Touching whole-body Linear 1D where all copies' top faces merge into one face (`exact/names.rs:283` `common_surface` strips `instance`) vs unmerged left side | **4 `OK -> OK`** (merged top), **4 `OK -> FAIL`** (left side) | 0/4 (top), 4/4 (side) | `Hole 1: Hole 1: the side of Extrude 1 along Line 4 is gone. The saved pick needs a replacement.` |
| `feature_mirror_touching` | 12 | Pocket/boss touching the mirror plane: merged top/floor faces have `instance` stripped by `common_surface`; unmerged outer wall `Line 4` keeps `instance 0` | **9 `OK -> OK`** (merged face), **2 `OK -> FAIL`** (unmerged wall chamfer), 1 `FAIL -> FAIL` (recessed pocket shell) | 0/10 (merged), 2/2 (unmerged) | `Chamfer 1: Chamfer 1: Extrude 2 edge (Line 4 / end) is gone. The saved pick needs a replacement.` |

---

## 2. The cause, per kind of failure

### One root cause across all failing cells

When a repeat (`Pattern` or `Mirror { keep: true }`) is lowered to the exact kernel, it qualifies **the original (slot 0)** as well as every copy with an explicit `SurfaceName { item: repeat_id, role: "instance 0", curve: None, parents: [] }` inside `SurfaceName::parents`:

- **Whole-body and fused feature `Pattern`** ([recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/recipe.rs#L800-L807)): wraps `source` in an identity `Op::Place` and calls `origins.instance(graph, base, owner, 0, worker)`.
- **Whole-body and fused feature `Mirror { keep: true }`** ([recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/recipe.rs#L786-L790) + [names.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/names.rs#L140-L149)): `origins.instance(graph, image, owner, 1, worker)`, and `Origins::translate` translates `Role::Corner(seed)` (the kept original face) as `slot = 0`, calling `face.add_instance(item, 0)`.
- **Feature `Hole` repeat (Pattern or Mirror with `keep: true`)** ([repeat.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/repeat.rs#L252-L265) + [recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/recipe.rs#L707-L711) + [names.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/names.rs#L273-L275)): pushes `(item, 0)` onto `tag.hole_instances` for `i = 0`, which adds `instance 0` to the original hole's wall and floor.
- **Separate-copies feature `Pattern`** ([recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/recipe.rs#L911-L919)): loops `i in 0..*count` with `step.slot(0) == 0`, calling `origins.instance(graph, copy, owner, 0, worker)`. *(Note: separate-copies feature `Mirror` at [recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/recipe.rs#L897) leaves `sources.clone()` unqualified — an asymmetry with fused `Mirror`.)*
- The only case where the original does **not** receive `instance 0` is when every copy contributes the same coplanar surface to one merged physical face, where `Origins::common_surface` ([exact/names.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/names.rs#L283-L310)) strips the `instance` parent (verified in `whole_body_merged` and `feature_mirror_touching`).

### What removal (`delete_rows` → `splice_source`) does and does not do

In [finish.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/finish.rs#L274-L320) (`Document::splice_source`):
1. **Rewires inputs and supports:** Replaces `repeat_id` with `source` in every `item.input_ids_mut()` (lines 310-314), and repoints `SketchAttachment`, `PlaneSupport`, `FixedStock`, and `Projection` targets from `repeat_id` to `source` via `item.repoint_supports(...)` (lines 293-300).
2. **Does NOT re-make or strip `pick_names`:** `SurfaceName::parents` retains `{"item": repeat_id, "role": "instance 0", "arity": 0}`.
3. **Writes `removed_owners`:** Calls `self.remember_removed_names(&[id])` ([document.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document.rs#L793-L802)), which walks `face.parents` recursively and inserts `[repeat_id, "<Repeat Name>"]` into `pick.removed_owners` — even though `slot == 0` is the original and is not shown in the description (`SurfaceName::slots()` skips `slot == 0`).

### Failure kinds: saved pick, body pick after removal, and exact first failing function

| Failure kind (features) | Saved pick in `.solid` JSON (before → after removal) | Original's face/edge name in post-removal body | First function where they fail to meet (file:line) |
| --- | --- | --- | --- |
| **1. Finishing & feature face picks** (`Hole` flat, `Shell`, `Up to Face`, `RadialHole`, `Mirror on Face`, `CircularPattern about cylinder`) | Before (boss `Hole`): `{"faces":[{"item":4,"role":"top","parents":[{"item":4,"role":"outline 2","arity":0},{"item":6,"role":"instance 0","arity":0}]}],"description":"the end of Extrude 2","curve_labels":[null],"anchor":[-20.0, -15.0, 10.0]}`<br>After: identical `faces`, plus `"removed_owners":[[6,"Linear Pattern 1"]]` | `faces=[4:top[4:outline 2]]` (no `6:instance 0`) | `index` at [crates/engine/src/bindings.rs:125](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L125) (`p.faces == name.faces` returns 0 candidates; returns `BuildError::missing_pick` at [bindings.rs:205](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L205)). Reached via `Mesh::face_index` ([bindings.rs:344](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L344)) from `Bindings::finish` (`bindings.rs:1032`), `extrusion_end::to_face` (`extrusion_end.rs:176`), `RadialHole::resolve` (`radial_hole.rs:238`), and `DeferredRepeat` (`bindings.rs:845, 864, 875`). |
| **2. Finishing & repeat edge picks** (`Chamfer`, `Fillet`, `LinearPattern along edge`, `CircularPattern about edge`) | Before (boss `Chamfer`): `{"faces":[{"item":4,"role":"side","curve":2,"parents":[{"item":6,"role":"instance 0","arity":0}]},{"item":4,"role":"top","parents":[{"item":4,"role":"outline 2","arity":0},{"item":6,"role":"instance 0","arity":0}]}],"description":"Extrude 2 edge (Line 2 / end)","curve_labels":["Line 2",null]}`<br>After: identical `faces`, plus `"removed_owners":[[6,"Linear Pattern 1"]]` | `faces=[4:side(c2); 4:top[4:outline 2]]` (for pocket/hole top rim: `[2:top[2:outline 1]; 4:side(c2)]` or `[2:top[2:outline 1]; 3:wall]`, still differing on the second face) | `index` at [crates/engine/src/bindings.rs:125](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L125) (`p.faces == name.faces` empty), then `edge_match::find_with` at [crates/engine/src/edge_match.rs:206](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L206) called with `same = \|a, b\| a == b` ([bindings.rs:178](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L178)), returning `EdgeMatch::Gone` at [edge_match.rs:208](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L208). |
| **3. Face-backed plane resolution** (`Sketch` on a face, `Plane` on a face) | Before (whole_body `Plane`): `{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0},{"item":3,"role":"instance 0","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null]}`<br>After: identical `faces`, plus `"removed_owners":[[3,"Linear Pattern 1"]]` | `faces=[2:top[2:outline 1]]` | `Mesh::sketch_plane_with_normal` at [crates/engine/src/face_plane.rs:286](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/face_plane.rs#L286) (`n.faces == name.faces` skips every face; returns `missing()` `"is gone. Pick a flat face."` at [face_plane.rs:303](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/face_plane.rs#L303)). When `!name.ends.is_empty()`, fails first in `Mesh::sketch_face_index` ([face_plane.rs:239-244](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/face_plane.rs#L239-L244)) → `bindings::index`. |
| **4. Attached-sketch projected edge** (Convert Entities / dimension to part edge on an attached sketch) | Before (`boss` edge on plate-top sketch): `pick_names[1]` has `faces=[2:top[2:outline 1]; 4:side(c2)[6:instance 0]]`<br>After: identical `faces`, plus `"removed_owners":[[6,"Linear Pattern 1"]]` | `faces=[2:top[2:outline 1]; 4:side(c2)]` | `ProjectedEdge::same_faces` at [crates/engine/src/part_reference.rs:165](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/part_reference.rs#L165) (`ours == saved \|\| self.source.is_some() && same_original_surfaces(ours, saved)`): for an attached sketch `self.source` is `None`, so `same_original_surfaces` is skipped; `edge_match::find_with` at [edge_match.rs:206-208](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L206-L208) returns `EdgeMatch::Gone` (called from `ReferenceSketch::find_edge_ends` at [part_reference/solve.rs:413-436](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/part_reference/solve.rs#L413-L436)). *(For a free-plane sketch, `self.source` is `Some`, so `same_original_surfaces` runs and the cell succeeds.)* |
| **5. Hole positioned from two straight edges** (face without `instance 0`, edges with `instance 0`) | `pick_names[0]` = plate top (no `instance 0`), `pick_names[1..3]` = boss edges carrying `6:instance 0` (plus `removed_owners` after removal) | `faces=[2:top[2:outline 1]; 4:side(c2)]` | `Mesh::boundary_line` at [crates/engine/src/part_reference.rs:583](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/part_reference.rs#L583) (`let same = \|a, b\| a == b;`) passed to `edge_match::find` → `EdgeMatch::Gone` at [edge_match.rs:208](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L208), returning `"{} is gone. Pick two edges again."` at [part_reference.rs:590](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/part_reference.rs#L590). |
| **6. Non-exact fallback (`has_origin`)** *(code-read; not triggered when stock builds exact)* | Saved `SurfaceName::parents` contains `{item: repeat_id, role: "instance 0"}` | `repeat_id` is absent from `Solid` tags | `Solid::has_origin` at [crates/engine/src/names.rs:365-374](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/names.rs#L365-L374) checks `face.parents.iter().all(\|p\| self.has_origin(p))` → `false`, triggering `"is gone"` in `bindings.rs:795`, `827`, `984`. |

*(Also before removal: `named_items` in [crates/model/src/document/delete_plan.rs:106-112](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/delete_plan.rs#L106-L112) walks `face.parents` unconditionally, causing `delete_plan` to mark all 112 original cells — and even the 4 `free_plane_proj_edge` cells that do not fail — as `built_on` the repeat.)*

---

## 3. Neighbours (`neighbours_table.tsv`, 308 rows)

All 308 rows pass Undo, Redo, and Save+Reopen checks (0 mismatches).

| Neighbour | Rows | Before → After | Sentences vs delete-alone | Document / plan observation |
| --- | ---: | --- | --- | --- |
| **Repeat suppressed** (`set_suppressed(repeat, true)`) | 112 (4×4×7) | **104 `OK -> FAIL`**, 8 `FAIL -> FAIL`\* | **0 diffs** (byte-identical failure sentences in all 112 rows) | `removed_owners` stays empty (0/112 have it). `history_recipe` omits the suppressed repeat, so the post-suppress body omits `instance 0` and fails at the exact same engine lines. |
| **Removed with unrelated finish on same part** (`delete_rows(&[repeat, far_fillet])`) | 112 (4×4×7) | **104 `OK -> FAIL`**, 8 `FAIL -> FAIL`\* | Same failure (only 16 rows say `Fillet 2` instead of `Fillet 1` because the unrelated finish was `Fillet 1`) | `delete_plan` lists the same `built_on` rows; `delete_rows` splices both features out and leaves `instance 0` untouched. |
| **Removed with unrelated second part** (`delete_rows(&[repeat, other_box])`, Linear 1D & Mirror) | 56 (4×2×7) | **52 `OK -> FAIL`**, 4 `FAIL -> FAIL`\* | **0 diffs** | `delete_plan` lists the same `built_on` rows; `other_box` is deleted cleanly; repeat leaves `instance 0` behind. |
| **Chained repeats: Mirror of Linear Pattern 1D, outer (Mirror) removed alone** | 28 (4×7) | **26 `OK -> FAIL`**, 2 `FAIL -> FAIL`\* | Same failure sentences as single-repeat removal | Saved pick before removal carries **both** `instance 0` markers: e.g. `parents: [{"item":4,"role":"outline 2","arity":0},{"item":6,"role":"instance 0","arity":0},{"item":7,"role":"instance 0","arity":0}]`. After removing Mirror (item 7) alone: `saved_after` adds `"removed_owners":[[7,"Mirror 1"]]` and keeps both `instance 0` markers; post-removal body has `faces=[4:top[4:outline 2,6:instance 0]]` (only the surviving Linear Pattern's `instance 0`), so `p.faces == name.faces` fails. `delete_plan(&[mirror])` has `asks = true` on all 28/28. *(Attempting to delete the inner Linear Pattern first is refused for feature repeats — `Linear Pattern 1 was not deleted: Mirror 1 repeats it. Delete Mirror 1 first` — and allowed for `whole_body`.)* |

\* Same recessed `pocket + shell` and `hole + shell` cells as in Section 1.

---

## 4. What a repair would meet, and interaction with `copysay1`

### Functions a repair would touch

1. **In `crates/model` (document / delete planning & removal):**
   - `named_items` ([crates/model/src/document/delete_plan.rs:106-127](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/delete_plan.rs#L106-L127)): currently treats `role == "instance 0"` in `face.parents` as `Reference::Face` on the repeat, making Delete ask to delete features on the original.
   - `Document::remember_removed_names` ([crates/model/src/document.rs:793-802](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document.rs#L793-L802)) and removal entry points (`Document::splice_source` in [finish.rs:274](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/finish.rs#L274), `Document::delete_planned` in [delete_plan.rs:626](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/delete_plan.rs#L626), `Document::remove` in [document.rs:1246](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document.rs#L1246)): currently record `removed_owners` for `instance 0` and leave `instance 0` in `pick_names`.
   - `Document::build_history` ([crates/model/src/document/history.rs:255-269](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/history.rs#L255-L269)): walks `face.parents` for `result.omitted.contains(&face.item)` — if a repeat fails and is omitted while passing stock on, an `instance 0` parent would blame the failed repeat.
2. **In `crates/engine` (pick resolution & origin checks):**
   - `bindings::index` ([crates/engine/src/bindings.rs:123-209](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L123-L209)), `bindings::index_of_edge_ends` ([bindings.rs:106-117](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/bindings.rs#L106-L117)), and `edge_match::find_with` / `same_ends` ([crates/engine/src/edge_match.rs:177-247](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L177-L247)).
   - `Mesh::sketch_plane_with_normal` and `Mesh::sketch_face_index` ([crates/engine/src/face_plane.rs:239-303](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/face_plane.rs#L239-L303)).
   - `ProjectedEdge::same_faces`, `ProjectedEdge::orientation_for`, `same_original_surfaces`, and `Mesh::boundary_line` ([crates/engine/src/part_reference.rs:163-206, 577-600](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/part_reference.rs#L163-L206)), plus `ReferenceSketch::find_edge_ends` ([part_reference/solve.rs:413-436](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/part_reference/solve.rs#L413-L436)).
   - `Solid::has_origin` ([crates/engine/src/names.rs:365-374](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/names.rs#L365-L374)).
   - `edge_set::same_edge_name` ([crates/engine/src/edge_set.rs:146-148](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_set.rs#L146-L148)) if duplicate-edge checks compare stored vs fresh names.
   - *(If changing generation instead of lookup)* `exact/recipe.rs:789, 806, 917`, `exact/names.rs:144, 274`, `repeat.rs:259`.

### Honest design choices and what each covers or breaks

1. **Choice A — Strip `instance 0` for the removed repeat from saved `pick_names` at removal (and ignore `instance 0` in `delete_plan::named_items` and `remember_removed_names`):**
   - *Covers:* Every delete-alone cell (single repeat, with unrelated rows, chained outer repeat) and fixes Delete's false confirmation prompt (`plan.asks()` becomes `false` for picks on the original). Keeps saved `.solid` files clean (no dangling `instance 0` or spurious `removed_owners`).
   - *Does NOT cover:*
     - **Suppressing** the repeat (`set_suppressed(repeat, true)` — all 104 buildable cells still fail, since no removal occurred).
     - **Rolling back** past or omitting a failed repeat.
     - **Existing `.solid` files** already saved after removing a repeat alone on `main`.
     - **Inserting** a repeat before an existing feature via rollback/`wrap_body` (`ctrl_before_wrap`).
2. **Choice B — Engine matches a saved `instance 0` whose repeat is absent from the input body (plus `named_items` in `delete_plan.rs`):**
   - *Crucial constraint from existing tests:* `crates/engine/tests/copy_names.rs:153` (`all_coincident_copies_share_the_original_wall_but_no_single_survivor_can_answer_for_it`) and commit `eb8a3a15` explicitly require that while a repeat **is** present, an unqualified saved pick (`[]`) must **not** bind to a single surviving `instance 0` when `instance 1` was cut away. Therefore, blind symmetric stripping (like `same_original_surfaces` in `part_reference.rs:196`) would **break `copy_names.rs:153`**!
   - Instead, **asymmetric stripping when the repeat is absent** — ignoring `SurfaceName { item: r, role: "instance 0" }` in the **saved** name only when `r` is not present in the body's `Makers` (or recipe tags, and similarly in `Solid::has_origin` skipping `role == "instance 0"`) — **preserves `copy_names.rs:153`** and **fixes**:
     - Delete alone (single, with unrelated rows, chained outer repeat — only the removed repeat `r` is absent, while the surviving inner repeat stays present and is still matched!),
     - **Suppress** (`set_suppressed(repeat, true)` — the suppressed repeat is not in `Makers`!),
     - **Failed/omitted repeat** passing stock on,
     - **Older `.solid` files** already broken by `main`.
   - *Caveat:* Alone (without cleaning `delete_plan::named_items` and `remember_removed_names`), Delete would still falsely ask `"Delete Linear Pattern 1 and what is built on it: Chamfer 1?"` and still pollute `removed_owners` with the repeat on original picks.
3. **Choice A + B combined:**
   - Engine ignores `instance 0` for any repeat absent from `Makers` / recipe tags (covers suppress, omitted repeats, rollback, existing files, and delete-alone uniformly across all 5 engine lookup sites), **and** `delete_plan::named_items` ignores `instance 0` (so Delete stops falsely claiming original picks depend on the repeat), **and** `take_rows_out` / `remember_removed_names` strips removed `instance 0` parents instead of recording them in `removed_owners` (keeps saved files clean and prevents stale `instance 0` markers accumulating across edits).
   - *Note:* Neither A nor B fixes `ctrl_before_wrap` (inserting a repeat before an already-made feature); fixing `ctrl_before_wrap` would conflict directly with `copy_names.rs:153` unless distinguished by file version or explicit repeat insertion.
4. **Choice C — Stop tagging the original with `instance 0` at generation time (`exact/recipe.rs`, `exact/names.rs`, `repeat.rs`):**
   - Directly breaks `crates/engine/tests/copy_names.rs:153` (`all_coincident_copies_share_the_original_wall_but_no_single_survivor_can_answer_for_it`), `crates/engine/tests/hole_profiles.rs:223` (`assert_eq!(slots, ["instance 0", "instance 1"])`), and `eb8a3a15`'s guarantee against old unqualified picks binding to one survivor.

### Overlap with branch `copysay1` (`git diff main...copysay1`, read only)

`copysay1` modifies 52 files (`+3582 / -310`). Overlapping functions/files from the list above:
- **`crates/model/src/document.rs`:** `copysay1` introduces `take_rows_out(Removal)` (called from `remove`, `delete_plan.rs:626`, and `finish.rs:303`) and rewrites `remember_removed_names` ([document.rs:848-902 on `copysay1`]). `copysay1`'s `remember_removed_names` **still** walks `face.parents` and inserts `instance 0`'s repeat id into `name.removed_owners` (it skips `removed_repeats` for `instance 0` only because `repeat_slots` uses `SurfaceName::slots()`, which filters `slot > 0`).
- **`crates/model/src/document/delete_plan.rs`:** `copysay1` replaces lines 626-631 with `work.take_rows_out(super::Removal::Delete(&gone))`; it does **not** touch `named_items`.
- **`crates/model/src/document/finish.rs`:** `copysay1` replaces lines 303-304 in `splice_source` with `self.take_rows_out(super::Removal::Splice { row: id, source })`.
- **`crates/model/src/document/history.rs`:** `copysay1` changes line 263 to use `self.pick_description(pick)` when `pick.on_copy()` (which uses `slots()`, so `false` for `instance 0`).
- **`crates/engine/src/names.rs`:** `copysay1` adds `PickName::removed_repeats`, `PickName::on_copy()`, and `NodeTag::instance_kinds`; it does **not** touch `Solid::has_origin` or `SurfaceName`.
- **`crates/engine/src/bindings.rs`:** `copysay1` only touches `sketch_hole_points` and `land` (hole-copy notices); it does **not** touch `index`, `index_of_edge_ends`, `finish`, `resolve_face`, or `DeferredRepeat` lookup.
- **`crates/model/src/file/names.rs`:** `copysay1` adds `removed_repeats` serialization/readback (`read_removed_repeats`) and `description(doc, pick)`; it does **not** touch `faces` or `parents` serialization or matching.
- **Not touched by `copysay1`:** `crates/engine/src/face_plane.rs`, `crates/engine/src/edge_match.rs`, `crates/engine/src/part_reference.rs`, `crates/engine/src/part_reference/solve.rs`, `crates/engine/src/exact/names.rs`, `crates/engine/src/exact/recipe.rs`, `crates/model/src/document/delete_plan.rs::named_items`.

**Does `copysay1` change any cell of our tables?**
- **`original` cells (main, extra, neighbours): 0 cells changed** in build outcome, `plan_asks`, or failure sentence. For an original pick (`slot == 0`), `SurfaceName::slots()` is empty, so `pick.on_copy()` is `false`, `pick_owner_removed` is `false` (the original feature item is still live), `removed_repeats` stays empty, `face_words` still formats the live original face name without any repeat clause, and none of the five failing lookup sites in `crates/engine` is modified.
- **`ctrl_copy` control cells (112 cells in `main_table.tsv`): failure sentences DO change** (by design of `copysay1`, N-397). On `main`, `ctrl_copy` loses the copy clause after removal (e.g. `Chamfer 1: Extrude 2 edge (Line 2 / end) is gone.`) because `face_words` drops a slot whose repeat is gone; on `copysay1`, `remember_removed_names` records `removed_repeats` and re-makes `description` with the removed repeat's kind and name (e.g. `Extrude 2, copy 2 of Linear Pattern 1 (removed) edge (Line 2 / end) is gone.`). Every `ctrl_copy` cell still rightly fails (`OK -> FAIL`).

---

## What was not measured and why

- **Window / UI layer (`solid` binary):** Not run per brief ("nothing starts the application in this task: do not run the `solid` binary"). All measurements ran through `solid_model::Document` and `solid_engine::MeshEngine` (release, offline, exact backend).
- **Approximate / mesh-only fallback (`SOLID_ENGINE=mesh` or timed-out exact stock):** Not probed dynamically; the `Solid::has_origin` path (`names.rs:365`, `bindings.rs:795, 827, 984`) was verified by source reading only.
- **Separate-copies feature `Mirror` fallback (`exact/recipe.rs:897`):** Source reading shows `feature_copies` for `Mirror { keep: true }` does not add `instance 0` to `sources.clone()` (unlike fused `Solid::Mirror` at `recipe.rs:789` + `names.rs:144`). Our touching-mirror probe (`feature_mirror_touching`) succeeded in the fused path (where `common_surface` stripped `instance` on the merged face and kept `instance 0` on the unmerged wall), so we did not construct a geometry that forces the kernel to fail fused Mirror and fall back to `separate_copies = true`.
- **Other `Kind::Plane` combinations (`PlaneSupport::Midway`) and `Loft`/`Sweep`/`Revolve` originals repeated whole:** Not separately tabulated because they lower through the exact same whole-body `Solid::Pattern` / `Solid::Mirror` (`recipe.rs:789, 806`) and `OnFace` / `sketch_plane_with_normal` paths.
- **Chained repeats with `inner` removed after `outer`:** Tested removing outer (Mirror) alone and checking inner (Pattern) refusal before outer removal; did not tabulate removing both sequentially (after outer is removed, the saved pick still holds both `[pat:instance 0, mir:instance 0]`, and removing inner too leaves both absent).

---

## Repository state

```text
$ git status --short
(empty)

$ git log --oneline main..removealone1
(empty)

$ git rev-parse --short HEAD
6cf517db
```
