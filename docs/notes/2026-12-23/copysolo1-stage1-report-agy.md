# `copysolo1`, stage 1 (law S measured as one thin trial; branch `copysolo1` `64f49ef4` over `main` `d0ec362f`): the engineer's report (agy), 2026-12-23

Saved by the architect from the engineer's `report.md` as written (a fresh agy engineer, 2026-12-23 01:23 to 03:27; the brief is `docs/notes/2026-12-23/copysolo1-stage1-brief.md`). Its probes and tables are in `copysolo1-stage1-evidence/`. The architect's reading and ruling are decision N-735.

---

# `copysolo1` Stage 1 Report: Law S (Solo Instance) Measurement

**Does S hold on the table?**
Yes on the existing corpus, and cleanly: on Review DR's 10,560-cell table (`dr_item2.rs`), Trial S (`64f49ef4b`) puts **7,326** of 7,920 separate-at-made cells at hand (vs `main`'s 5,688 and round 6 `93ae37ab`'s 7,128) with **0** silently elsewhere and **0** lost from `main`, and **1,252** of 2,640 joined-at-made cells at hand (vs `main`'s 1,158 and round 6's 1,188) with **0** lost from `main` and all 436 `ELSEWHERE` cells at `main`'s exact coordinate (`0` differ from `main`). Across every other corpus probe (`class.rs` 24 edited cells: **20** at hand / 4 `main`-identical `has split` / 0 elsewhere; `dr2_item1`: **34/34** at hand; `dr2_item4{,b,c}` `:after`: **25/36** at hand, **0** elsewhere, **0** lost from `main` vs round 6's 4 elsewhere and 8 lost; Review DN `item3`+`s1`+`cl`+`bare`: **76/76** at hand), Trial S repairs every finding of Reads 1 and 2 and loses **0** cells from `main`. One step to the side (Item 4) and large multi-pick parts (Item 5), however, prove four sharp structural limits of Law S as stated — including **3 real losses from `main`** where a later join-edge Chamfer, a Cut on that bevel, or a Shell opening Copy 2 makes Copy 1's solo body fail, plus the failure of a second Hole on Copy 2 when an earlier Hole sits on Copy 1.

---

## 1. How it is made today

### How a pick's frame and face measure are made (`main` vs round 6 `93ae37ab`)

On `main`, `crates/engine/src/names/frames.rs` walks a `Solid` tree to build `ItemFrames`, recording `legacy` (one `(Axes, P3)` frame per item id, ignoring multi-copy repeats) and `paths`/`steps` (a linked chain of `Place`, `Pattern(id, step, count)`, `Mirror(id, plane, offset)`, and flattened `Drills(DrillStep)`). When a new face pick is captured (`Mesh::datum_name`), `PickName::fixed_to` records the repeat ids on the maker's path that appear in the face's `placement_slots()` (`slot > 0`). On resolve, `Mesh::datum_frame` requires a complete `fixed_to` mark for any copy and composes the steps along the path; an original (`slot == 0`) or legacy pick has empty `fixed_to` and reads `legacy`.

Flat-face Holes (`Bindings::finish` → `Mesh::named_face_pick` → `Mesh::project_named_entry`) look up the face index via `Mesh::face_index`, then compute the entry from `outer_rim_centre(i)` or `grid_for_name(i, Some(name))` (display-triangle bounding box in the datum frame's `u, v`) for `Centre`/`Offset`, or directly from `datum_frame` for `Anchor`. Radial Holes (`Bindings::prepare_node` → `RadialHole::resolve`) look up `Mesh::cylinder_frames[i]`, reorient it via `datum_frame` in `CylinderFrame::for_pick`, take axial ends from adjacent planar caps or B-rep edge bounds (`exact/cylinder_ends.rs`), and verify `first_entry` on the cylindrical face. When copies merge coplanarly or coaxially, `exact/names.rs` (`Origins::common_surface`) collapses all instances of that repeat onto one base surface: copies (`slot > 0`) fail `"is gone"`, while the original (`slot == 0`) binds to the joined face via `merged_originals` and measures the joined extent (moving silently).

Round 6 (`93ae37ab`) adds `joined_faces` and 923 lines of boundary accounting beside `frames.rs`:
- `extent.rs`: records uncut prism dimensions (`Extent`) of `Box`/`Cylinder`/`Extrude` seeds and `Boolean` tools; for a joined face, clips kernel trims (`face_boundaries[i]` + `part_edges`) to the seed's carried cell (`seed_centre`) or intersects `cylinder_ends` trims with the seed's axial slab (`seed_limits`).
- `extent/whole.rs`: checks whether face `i`'s kernel boundary matches the carried uncut seed boundary within `1e-7 * (1 + |origin| + size)`.
- `extent/siblings.rs`: enumerates sibling boxes/outlines (`sibling_obstructs`) and accounts for each end of face `i` as seed end, stock (`f.item < last_repeat`), or one later convex prism (`tool_takes_beyond`), refusing in `main`'s words whenever an end is unaccounted for.

### Where a solo body can be had, which route builds it, and what the measure is read from

- **Engine tree (`Solid`)**: By the time `Bindings::finish` (flat-face Holes) or `Bindings::prepare_node` (`Solid::RadialHole`) runs on a feature's input `source: &Solid`, `Bindings::prepare` has already lowered every upstream `OnFace`, `OnPlane`, `DeferredRepeat`, `ExtrudeUntil`, `HoleToNext`, `SketchHoles`, and `RadialHole` inside `source`. Every repeat on a face pick's path is an explicit `Solid::Tagged(repeat_id)` wrapping `Solid::Pattern`, `Solid::Mirror` (including `Across` as `Placed/Mirror/Placed`, whole-body or inside `Boolean::tools` for feature repeats), or `Solid::Holes` carrying `tag.drill_steps`/`tag.hole_instances`. Reducing every repeat on the pick's path to its picked slot yields a plain `Solid` (`solo_solid`) with every other feature untouched.
- **Exact route and caches**: `MeshEngine::build_named_with_budget` resolves `Bindings::prepare` through `exact_until` → `Exact::build` → `exact/recipe.rs::lower`. Three caches sit beneath it: the kernel worker's per-node B-rep cache (`makepad_csg_brep_model::engine::Engine`, keyed by `graph::Key`), `Exact::meshes` (keyed by `(root.key, origins.tags, hole_row, combination)`), and process-wide `exact::kept` (weak cache by `Solid`). Because the full stock has just been built, the seed B-rep and all pre-repeat features are already cached in `worker`; reducing a repeat to one instance reuses them and skips every other copy.
- **Triangle route**: `MeshEngine::build_preview` and `named_preview` produce unnamed triangle meshes (`exact = false`, `face_names` empty). Named flat-face Holes (`ResolveInput::HoleReferences`) and Radial Holes (`ResolveInput::RadialHole`) always require the exact route; the triangle route never resolves named face picks or builds solo bodies.
- **Solo route and measure**: Trial S builds `solo_solid` through the exact route (`build(&solo_solid, ResolveInput::HoleReferences)` or `ResolveInput::RadialHole`) **only** when another instance of a repeat on the pick's path meets the picked face (merged into `raw_origins` or adjacent across an edge/shoulder blend). The measure is read straight from the exact `solo_mesh` using `main`'s own readers (`named_face_pick` / `hole_between_edges` / `CylinderFrame::for_pick` + `entry` + `first_entry`), then verified against the named face on the built full `mesh`.

---

## 2. Trial S

Built directly on `main` (`d0ec362f`) on branch `copysolo1`, with **zero** boundary-operation accounting (`extent.rs`, `whole.rs`, `siblings.rs` are not used). Two commits, 9 files under `crates/engine/src/` (+885 / −15 lines total):

1. `de9ed1236` — *Trial S: measure repeat face picks on picked instance built alone*
   - `crates/engine/src/exact/names.rs` & `crates/engine/src/exact.rs`: record pre-collapse `raw_origins`, `joined_faces` (both `common_surface` collapses and partial multi-instance merges), per-face `face_instances` (all `(repeat_id, slot)` recursively through `parents`), and edge-adjacency `face_neighbors`.
   - `crates/engine/src/lib.rs` & `crates/engine/src/display.rs`: add `joined_faces`, `face_instances`, `face_neighbors` to `Mesh`, plus atomic `solo_builds_count()` / `reset_solo_builds_count()` for Item 5.
   - `crates/engine/src/names/frames.rs` & `crates/engine/src/names/frames/solo.rs`: `Mesh::solo_slots`, `Mesh::face_meets_other_instance`, `reduce_to_instance` (explicitly matching every `Solid` variant with no wildcard, handling `Pattern`, `Mirror`, `Across`, feature repeats in `Boolean::tools`, and `Holes`/`drill_steps`), and `strip_reduced_pick`.
   - `crates/engine/src/bindings.rs`: `missing_face`, `Mesh::joined_face`, `Mesh::point_inside_face`, joined lookup in `face_index`, and Law S resolution in `Bindings::finish` for `Centre`, `Offset`, and two-edge Holes; calls `RadialHole::resolve_with_solo` in `Bindings::prepare_node`.
   - `crates/engine/src/radial_hole.rs`: `RadialHole::resolve_with_solo` (builds solo only when `face_meets_other_instance`, measures on `solo_mesh`, verifies `on_cylinder` on built `mesh`, fails in `main`'s words if covered).
   - `crates/engine/src/face_plane.rs`: 3-line `joined_face` fallback in `sketch_plane_with_normal` for Sketch on Face and Reference Plane.
2. `64f49ef4b` — *Trial S: match undivided solo face when pick was split only by another copy*
   - `crates/engine/src/names/frames/solo.rs`, `bindings.rs`, `radial_hole.rs`: added `Mesh::solo_face_index`. When a pick was made on a face already split by another copy (`gap < 0`, non-empty `ends` naming the neighbor copy), that face is whole (`ends` empty) on the solo body; matching the unique undivided face of `solo_name.faces` eliminated all 40 `gap < 0` losses seen in commit 1 (`de9ed1236`).

---

## 3. The table (`main` `d0ec362f` vs round 6 `93ae37ab` vs Trial S `64f49ef4b`)

All tables are saved beside this report under `tables/` (`item3-corpus-summary.tsv`, `corpus-3way-diffs.txt`, `dr_item2-{main,solo}.tsv`, `dr_item3_4{,b,c}-{main,r6,solo}.tsv`, `dr2_item1-{main,r6,solo}.tsv`, `dr2_item4{,b,c}-{main,r6,solo}.tsv`, `dr2_item5_6_7-{main,r6,solo}.tsv`, `dn_{item3,item5,s1,cl,bare,chain}-{main,r6,solo}.tsv`). Round 6 `dr_item2` is `notes/review-dr-mirrorfuse1-r6-second-read-evidence/item2-trial-r6.tsv.gz`; every other table was run live on all three trees.

| Suite | Tree | At hand | Failed in `main`'s words | Failed otherwise | Silently elsewhere | Lost from `main` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `dr_item2` separate (`gap > 0`, 7,920) | `main` | 5,688 | 2,016 | 0 | 216 | — |
| | round 6 (`93ae37ab`) | 7,128 | 792 | 0 | 0 | 0 |
| | **Trial S (`64f49ef4b`)** | **7,326** | **594** | **0** | **0** | **0** |
| `dr_item2` joined (`gap < 0`, 2,640, N-615) | `main` | 1,158 | 646 | 336 | 500 | — |
| | round 6 (`93ae37ab`) | 1,188 | 704 | 336 | 412 | 0 |
| | **Trial S (`64f49ef4b`)** | **1,252** | **616** | **336** | **436** (`0` ≠ `main`) | **0** |
| `class.rs` (24 edited cells via `dr2_item5_6_7`) | `main` | 10 | 4 (`has split`) | 0 | 10 | — |
| | round 6 (`93ae37ab`) | 18 | 6 | 0 | 0 | 0 |
| | **Trial S (`64f49ef4b`)** | **20** | **4 (`has split`)** | **0** | **0** | **0** |
| `dr2_item1` (Read 1 findings, 34 rows) | `main` | 28 | 6 | 0 | 0 | — |
| | round 6 (`93ae37ab`) | 28 | 6 | 0 | 0 | 0 |
| | **Trial S (`64f49ef4b`)** | **34** | **0** | **0** | **0** | **0** |
| `dr2_item4{,b,c}` (`:after`, 36 cells) | `main` | 13 | 16 | 0 | 7 | — |
| | round 6 (`93ae37ab`) | 9 | 23 | 0 | 4 | **8** |
| | **Trial S (`64f49ef4b`)** | **25** | **11** | **0** | **0** | **0** |
| Review DN `item3`+`s1`+`cl`+`bare` (76 rows) | `main` | 46 | 24 | 0 | 6 | — |
| | round 6 (`93ae37ab`) | 76 | 0 | 0 | 0 | 0 |
| | **Trial S (`64f49ef4b`)** | **76** | **0** | **0** | **0** | **0** |

Additional corpus suites (`corpus-3way-diffs.txt`):
- **`dr_item3_4` (116 rows), `dr_item3_4b` (39 rows), `dr_item3_4c` (36 rows), `dr2_item5_6_7::ITEM6` (`apart.rs`, 7 rows)**: **0 lost from `main`**, **0 silently elsewhere** on Trial S. Every row where `main` silently moved and round 6 failed `"is gone"` — `3A_rect30_linX_*` (11 rows + 5 edit rows + 5 `ITEM6` rows, `main` at `(3.407477, -2.098076)` vs hand `(3.464102, -2.000000)`), `3C_hex_uneven_250` (`main` `y = 0.057587` vs hand `0.0`), `3C_cancel_orig` (`main` `2.182821` vs hand `3.152963`), `3D_cut2.5_fe5`, `3D_cut3.0_fe4.5`, `3D_joinedZ_cut2.5_fe5` (`main` `z = 7.5` vs hand `5.0`/`4.5`), `3E_circX_edit_centre` (`main` `y = 10.636745` vs hand `10.5`) — plus `3C_cancel_joined_c2`, `3D_mir_copy`, and `3D_mir_copy_uf` (where both `main` and round 6 failed `"is gone"`) land **exact at hand** on Trial S. Where a copy covers the drill entry (`3B_wedge_orig_deg*`, `3C_cover_centre_sp5.5_centre`), Trial S fails in `main`'s `"is gone"` words.
- **`dn_item5` (102 rows) & `dn_chain` (3 rows)**: **0 lost from `main`**, **0 silently elsewhere**. Trial S matches round 6 at hand on `S1c`, `S2_{fillet,chamfer}_orig`, `S4_shell`, `S5_hole_through_top`, `S6_wall_comego`, `S8_unmarked_wall_orig`, `S10_hole_copy2_then_shell`, and `dn_chain`. The one difference from round 6 is **6 rows** (`S2_fillet_after_pattern_centre_copy2` and `S2_chamfer_after_pattern_centre_copy2`, `edit`/`redo`/`reopen`): a Fillet/Chamfer placed on the **original's** edge (`[-20, -20, 20]`) while the Hole sits on **Copy 2** (`[-20, -5, 20]`). Round 6 builds at hand `(-20, -5, 19)`; Trial S fails `"is gone"` (same as `main`, so `0` lost from `main`) because removing the original in Copy 2's solo build leaves the Fillet/Chamfer's edge missing.

### Cells where Trial S is silently elsewhere or loses from `main` on the corpus

- **Lost from `main` across the entire corpus**: **0 cells**.
- **Silently elsewhere on separate-at-made faces across the entire corpus**: **0 cells**.
- **Silently elsewhere on joined-at-made faces (`dr_item2`, `gap = -0.5`)**: **436 cells** (`0` differ from `main`'s exact coordinate). Breakdown by `(seed, repeat, stock, reader, slot)` (all 4 states `made`, `edit_join`, `undo`, `reopen` unless noted; full rows in `tables/dr_item2-solo.tsv`):
  - `Centre` on already-joined caps where `common_surface` had stripped the collapsed repeat at pick time (so the pick carries no instance of the joined repeat and measures the joined cap identically to `main`): `{dshape, hex, slot} × {lin45, mirpat, patpat} × {free, plate} × {orig, last}` (24 groups, `4×` or `3×`, accounting for 24 cells more than round 6's 412 because round 6's `sibling_obstructs` refused `dshape × {mirpat, patpat} × centre` at `edit_join = -1.0`), plus `{dshape, hex, slot} × {circ5, circ7}` where the cap joined at `-0.5`.
  - `Offset` (`Anchor`) and `CentreSide` where `made` at `gap = -0.5` had already captured the joined/trimmed pick frame identically to `main`.
  - Every single one of the 436 cells has `S.actual == main.actual` (`differ_from_main = 0`).

---

## 4. One step to the side

Probed in `probes/probe_item4.rs` and `probes/probe_item4_extra.rs`, saved in `tables/item4-{main,solo}.tsv` and `tables/item4_extra-{main,solo}.tsv`.

### 4.1 A later feature that needs the joined body (or another copy)

| Case | Hand place | `main` (`d0ec362f`) | Trial S (`64f49ef4b`) | Verdict |
| --- | --- | --- | --- | --- |
| `4.1c_chamfer_on_join_edge_flat_side`: 45°-rotated 10×10 box, `Linear X` `sp=10`, Chamfer 0.5 on join edge `(5, 2.071, 5)`, centred Hole on Copy 1's untouched back-left side | `(-2.828427, -2.828427, 5)` | **AT HAND** `(-2.828427, -2.828427, 5)` | **FAIL `"is gone"`** | **LOSS FROM `main`** (join edge disappears in solo build; triggered because top cap neighbor is joined) |
| `4.1k_cut_on_join_chamfer_bevel_hole_side`: Cut sketched on the bevel face of `4.1c`'s join-edge Chamfer, centred Hole on Copy 1's untouched side | `(-2.828427, -2.828427, 5)` | **AT HAND** `(-2.828427, -2.828427, 5)` | **FAIL `"is gone"`** | **LOSS FROM `main`** (same: upstream join-edge Chamfer fails on solo body) |
| `4.1g_shell_open_copy2_outer_hole_copy1_left`: two 10×10 boxes joined at `sp=10`, Shell 1 mm opening Copy 2's outermost `+X` face `(15,0,5)`, centred Hole on Copy 1's untouched `-X` face `(-5,0,5)` | `(-4.75, 0, 5)` | **AT HAND** `(-4.750000, 0, 5)` | **FAIL `"is gone"`** | **LOSS FROM `main`** (Shell's opening face on Copy 2 disappears in Copy 1's solo build) |
| `4.1j_cut_on_joined_cap_hole_copy1_left`: Cut sketched on joined top cap cutting `x ∈ [-5,-3], z ∈ [8,10]`, centred Hole on Copy 1's `-X` face | `(-4, 0, 4)` | **AT HAND** `(-4, 0, 4)` | **AT HAND** `(-4, 0, 4)` | Both exact (`Bindings::prepare` lowers `OnFace` on the full body first, so `solo_solid` receives a placed Cut) |
| `4.1e_cut_sketched_on_copy2_cutting_copy1:after`: Cut sketched on Copy 2's cap cutting Copy 1, edit `sp=15 → 10` | `(-4, 0, 9)` | `BASE_FAIL` (`Sketch 2: ... copy 2 is gone`) | `FAIL` (`Hole 1: the end of Extrude 1 has split`) | Both fail in `main`'s words (joined cap cut in two) |
| `4.1f_fillet_on_copy2_hole_on_copy1:after`: Fillet on Copy 2's edge, Hole on Copy 1, edit `sp=20 → 10` | `(0, 0, 9)` | `BASE_FAIL` (Fillet edge gone) | `BASE_FAIL` (Fillet edge gone) | Identical |
| `4.1h_shell_bottom_hole_copy2_cap:after`: plate + 2 bosses, Shell opening plate bottom, Hole on Copy 2 top cap, `sp=20 → 10` | `(0, 0, 13.75)` | FAIL `"is gone"` | **AT HAND** `(0, 0, 13.75)` | S repairs it (plate bottom opening still exists on solo body) |
| `4.1i_shell_inner_ceiling_copy2:after`: same Shell, Hole on Copy 2's inner ceiling (`inner face of Shell 1, copy 2`) | `(0, 0, 13.25)` | FAIL `"is gone"` | FAIL `"is gone"` | Derived face after repeat: `face.item == Shell 1`, so `item_frames.path` has no repeat |
| `two_copies_seq_holes_c1_then_c2` (from Item 5 probe): 2 boxes `sp=20 → 10`, `Hole 1` centred on Copy 1, `Hole 2` centred on Copy 2 | `Hole 1: (0,0,9)`, `Hole 2: (10,0,9)` | `Hole 1` moves to `(5,0,9)`, `Hole 2` FAIL `"is gone"` | `Hole 1` AT HAND, **`Hole 2` FAIL `"is gone"`** | **Major Law S limit**: `Hole 1` (on Copy 1) is in `Hole 2`'s stock; when Copy 2 is built alone, `Hole 1` drills into empty air and fails `drill::cutters`, aborting `Hole 2`'s solo build |

*(Note: `4.1a`/`4.1b` join-edge Fillet/Chamfer on two overlapping cylinders made the body approximate on both trees: `MAKE_ERR: Wait for the exact face before placing a round Hole.`; `4.1d` bevel face had no `sketch_support` on both trees.)*

### 4.2 Repeats of repeats

| Case | Hand place | `main` | Trial S |
| --- | --- | --- | --- |
| `4.2a_pat_of_pat_both_join` (2×2 bosses, `sp=20 → 10`, Hole on `(2,2)`) | `(10, 10, 9)` | FAIL `"is gone"` | **AT HAND** `(10.000000, 10.000000, 9.000000)` |
| `4.2b_mir_of_pat_radial` (`Linear Z 2` then `Mirror XY`, both join, Radial Hole on mirrored copy 2) | `(3.487543, 0, 27)` | FAIL `"is gone"` | **AT HAND** `(3.487543, 0, 27.000000)` |
| `4.2c_whole_mir_of_feat_pat` (plate + feature `Linear X 2` bosses, then whole-body `Mirror YZ`, both join) | `(60, 0, 13)` | FAIL `"is gone"` | **AT HAND** `(60.000000, 0, 13.000000)` |
| `4.2d_repeat_of_drills_floor_overlap` (blind Ø6 Hole patterned `sp=10 → 4` so floors merge, Ø2 Hole on Copy 2 floor) | `(-1, 0, 4)` | FAIL `"is gone"` | FAIL `"is gone"` — `exact/recipe.rs`'s `parallel::cut` collapses the two parallel cutters into one 2D-unioned extrusion before `common_surface`, so `joined_faces` has no entry for `floor@(LinPat, 1)` |

### 4.3 Repeat inserted before an earlier feature (`Document::wrap_body`)

| Case | Hand place | `main` | Trial S |
| --- | --- | --- | --- |
| `4.3a_wrap_pat_before_cap_hole` (Box + centred Hole, then `wrap_body` inserts `Linear X sp=10`) | `(0, 0, 9)` | Silently moves 5 mm to `(5, 0, 9)` | **AT HAND** `(0, 0, 9)` |
| `4.3b_wrap_patZ_before_radial` (Cylinder + Radial Hole `upper=true, fe=3`, then `wrap_body` inserts `Linear Z sp=10`) | `(3.487543, 0, 7)` | Silently moves 10 mm to `(3.487543, 0, 17)` | **AT HAND** `(3.487543, 0, 7)` |
| `4.3c_wrap_patX_before_cut_and_radial` (Cylinder + partial Cut + Radial Hole, then `wrap_body` inserts `Linear X sp=6`) | `(-3.487543, 0, 5)` | Silently moves 2.5 mm to `(-3.487543, 0, 7.5)` | **AT HAND** `(-3.487543, 0, 5)` |
| `4D_wrap_body_cut_id` (Review DR Read 2 Finding 2, in `dr2_item4`) | `(-3.487543, 0, 15)` | FAIL `"is gone"` (round 6 silently moved 2.5 mm to `12.5`) | **AT HAND** `(-3.487543, 0, 15)` |

Because `wrap_body` qualifies downstream picks with `instance 0` and Law S rewrites the `Solid` tree directly (never comparing `ItemId`s), `wrap_body` has zero ordering bugs under Law S.

### 4.4 Original crossed by a copy; face between two copies of a Circular Pattern

| Case | Hand place | `main` | Trial S |
| --- | --- | --- | --- |
| `4.4a_orig_crossed_partial:after9` (tilted boss, Copy 2 crosses `+u` edge, `u=0` still exposed) | `(2.182821, 0, 8.731283)` | Silently moves to `(1.567402, 0, 8.885137)` | **AT HAND** `(2.182821, 0, 8.731283)` |
| `4.4a_orig_covered_centre:after4` (Copy 2 covers `u=0`) | FAIL (`"is gone"`) | Silently moves to `(-0.785539, 0, 9.473372)` | **FAIL `"is gone"`** |
| `4.4b_circ6_between_copies:clip_corner_R6.8` (6 squares around Z, Hole on `+Y` side facing copy 2; corner clipped, mid exposed) | `(6.8, 2, 5)` | Silently moves 0.698 mm to `(7.498076, 2, 5)` | **AT HAND** `(6.800000, 2, 5)` |
| `4.4b_circ6_between_copies:cover_mid_R5.0` (copy 2 covers midpoint of `+Y` side) | FAIL (`"is gone"`) | Silently moves 1.598 mm to `(6.598076, 2, 5)` | **FAIL `"is gone"`** |
| `4.4c_circ4_facing_wall:vanished_5` (4 squares meet flush; facing wall vanishes inside solid) | FAIL (`"is gone"`) | FAIL `"is gone"` | **FAIL `"is gone"`** |

### 4.5 Picks made on a face that was already joined (N-615)

- **Coplanar/coaxial already-joined face (`4.5a`, `4.5b`)**: Because `common_surface` already collapsed the repeat before the pick was captured, the stored `PickName` carries **no** `instance` parent for that repeat (`faces = [Extrude 1, top, outline 1]`, `fixed_to = []`). It names the **joined face as a whole**, not any individual instance. A person clicking the 20×10 joined bar and pressing Centre gets `(5, 0, 9)` (the bar's midpoint), moving to `(4, 0, 9)` when edited to `sp=8` and failing `"is gone"` when split back apart (`sp=15`) — identical on `main` and Trial S, and matching what a person clicking a single joined bar expects. That is also why the 436 `ELSEWHERE` cells in `dr_item2` (`gap = -0.5`) are identical to `main`: the probe's `expected` coordinate assumed the user meant one copy, whereas the stored pick named the joined bar.
- **Already-crossed non-coplanar face (`4.5c`)**: When Copy 1's side face is already crossed (not coplanar-joined) at pick time, its `PickName` **does** carry `instance 0`. On `main`, clicking Centre at `sp=10` drills at the visible trimmed piece's midpoint `(1.793, 3.864, 5)` and jumps to `(2.828, 2.828, 5)` if later separated. On Trial S, Law S measures Copy 1 alone even at `made`, placing the Hole at `(2.828, 2.828, 5)` — which stays fixed across edits, **but differs from the `HolePlacement::centred()` UI preview on the trimmed face at click time** (unless `HolePlacement` also measures on the solo body).

### 4.6 Scale and distance from the origin (2 mm, 2,000 mm, 1 km, 100 km)

| Case | Hand place | `main` | Trial S |
| --- | --- | --- | --- |
| `4.6_size_2mm_cap:after` (2 mm cube, `sp=4 → 2`) | `(2.0, 0, 1.8)` | FAIL `"is gone"` | **AT HAND** `(2.000000, 0, 1.800000)`, `exact=true` |
| `4.6_size_2mm_radial:after` (Ø2×2 cyl, `sp=4 → 2`) | `z = 3.0` | FAIL `"is gone"` | **AT HAND** `(0.697508, 0, 3.000000)`, `exact=true` |
| `4.6_size_2000mm_cap:after` (2,000 mm cube, `sp=4000 → 2000`) | `(2000, 0, 1900)` | FAIL `"is gone"` | **AT HAND** `(2000.000000, 0, 1900.000000)`, `exact=true` |
| `4.6_2000mm_radial_exact:after` (Ø100×2,000 cyl, Ø20×30 hole) | `z = 3000` | `(34.875433, 0, 3000.000028)`, `exact=true` | **AT HAND** `(34.875433, 0, 3000.000028)`, `exact=true` |
| `4.6_dist_1km_cap:after` (10 mm cube at `x = 1,000,000 mm`) | `(1000010, 0, 9)` | FAIL `"is gone"` | **AT HAND** `(1000010.000000, 0, 9.000000)`, `exact=false` (matches `before`) |
| `4.6_dist_100km_cap`, `4.6_dist_{1km,100km}_radial` | — | Kernel limit (`no face_name` / `Wait for the exact face`) | Identical kernel limit |

---

## 5. The cost (CPU time only, never wall clock)

### Corpus as a whole (`main` `d0ec362f` vs Trial S `64f49ef4b`)

| Workload | `main` CPU (s) | Trial S CPU (s) | Delta | Notes |
| --- | ---: | ---: | ---: | --- |
| 14 fast corpus probes (`fast-runs-{main,solo}.tsv`) | 192.802 | 194.295 | +1.493 s (+0.77%) | Virtually identical |
| `dr_item2` 10,560 cells (`os.wait4` user+sys, 4 threads) | 1,019.774 | 1,182.308 | +162.534 s (+15.9%) | Trial S also executes **1,732 more exact Hole Booleans** that `main` failed immediately with `"is gone"` |
| **Total corpus** | **1,212.576** | **1,376.603** | **+164.027 s (+13.5%)** | |

### Five large parts (`probes/probe_item5.rs`, `probe_item5_extra.rs`; `tables/item5-{main,solo}.tsv`, `tables/item5_extra-solo.tsv`)

Measured cold (`MeshEngine::new()`) with `CLOCK_PROCESS_CPUTIME_ID` under both `LAST_ALLOWANCE` (120 s) and `FIRST_ALLOWANCE` (5 s):

| Part | `main` 120 s CPU / result | Trial S 120 s CPU / solos / result | `main` 5 s | Trial S 5 s |
| --- | --- | --- | --- | --- |
| `P1a_pat20_boss_apart` (20 bosses apart, Hole on copy 20) | 0.7836 s / OK exact | 0.8692 s / **0 solos** / OK exact | OK exact | OK exact |
| `P1a_pat20_boss_joined` (20 bosses joined, Hole on copy 20) | 0.0894 s / FAIL `"is gone"` | 0.1654 s / **1 solo** / **OK exact** | FAIL `"is gone"` | **OK exact** (0.1565 s) |
| `P1b_pat20_cyl_apart` (20 cyls apart, Radial on copy 20) | 4.4053 s / OK exact | 4.8803 s / **0 solos** / OK exact | OK exact | OK exact |
| `P1b_pat20_cyl_joined` (20 cyls joined along Z) | 0.6397 s / FAIL `"is gone"` | 0.6943 s / **0 solos** / FAIL `"is gone"`* | FAIL | FAIL |
| `cyl_join_N=12` (12 cyls joined along Z, Radial on copy 12) | — | 0.5644 s / **1 solo** / **OK exact** | — | OK (< 1 s) |
| `P2a_pat100_single_node` (single Pattern count=100) | 0.0435 s / OK approx (`> 32`) | 0.0443 s / **0 solos** / OK approx | OK approx | OK approx |
| `P2b_pat10x10_100_apart` (10×10 exact bosses apart) | 5.4303 s / OK exact | 5.4207 s / **0 solos** / OK exact | OK approx (5.03 s) | OK approx (5.02 s) |
| `P2b_pat10x10_100_joined` (10×10 exact bosses joined) | 0.0813 s / FAIL `"is gone"` | 0.0882 s / **0 solos** / FAIL `"is gone"`* | FAIL | FAIL |
| `boss_grid_3x3=9` (3×3 exact bosses joined, Hole on `(3,3)`) | — | 0.0583 s / **1 solo** / **OK exact** | — | OK (< 0.1 s) |
| `P3_circ6_linZ4_apart` (Circ 6 × Lin Z 4 apart, Radial on `(6,4)`) | 3.4195 s / OK exact | 3.3211 s / **0 solos** / OK exact | OK exact | OK exact |
| `P3_circ6_linZ4_joined` (radial + axial join; splits cylinder) | 1.5434 s / FAIL `"is gone"` | 1.6589 s / **0 solos** / FAIL `"is gone"` | FAIL | FAIL |
| `P4_pat20_3picks_apart` (20 bosses apart, 3 seq Holes on c1, c10, c20) | 1.4750 s / OK exact | 1.1733 s / **0 solos** / OK exact | OK exact | OK exact |
| `P4_pat20_3picks_joined` (20 bosses joined, 3 seq Holes on c1, c10, c20) | 0.1759 s / FAIL on Hole 2 | 0.1506 s / **2 solos** / FAIL on Hole 2† | FAIL | FAIL |
| `pat20_3indep_picks_shared_eng` (20 bosses joined, 3 independent Holes on c1, c10, c20) | — | 0.2988 s / **3 solos** / **all 3 OK exact** | — | OK (< 0.3 s) |
| `P5_pat20_cyl_cut_3radial_apart` (20 cyls + Cut + 3 seq Radial) | 9.0987 s / OK exact | 8.1888 s / **0 solos** / OK exact | timed out (5.00 s) | timed out (5.01 s) |
| `P5_pat20_cyl_cut_3radial_joined` (20 cyls + Cut + 3 seq Radial) | 6.2900 s / FAIL on Hole 2 | 5.6364 s / **1 solo** / FAIL on Hole 2† | timed out (5.01 s) | timed out (5.01 s) |

- **Allowance verdict**: **Zero** builds that `main` finishes inside either `FIRST_ALLOWANCE` (5 s) or `LAST_ALLOWANCE` (120 s) run out on Trial S. Every apart build triggers **0 solo builds** (`solos = 0`); each solo build on a joined 20-copy part costs only **~0.04–0.08 s CPU** because the seed B-rep is already cached in `worker` and the solo body has 1 copy instead of 20.
- \*Why `cyl_join_N >= 16` (`P1b`) and `boss_grid >= 4×4 = 16` (`P2b`) failed with `0 solos` on both `main` and Trial S: `vendor/csg_brep_model/src/names.rs:41` (`const SAMPLES: usize = 6`) samples at most 6 points per merged face to attribute input faces. Once ≥ 16 copies merge into one B-rep face, those samples miss contributors, so `common_surface` cannot collapse all copies and `face_names[f]` becomes `None` on every tree (`main`, round 6, and Trial S alike).
- †Why `P4`/`P5` sequential 3-picks failed on `Hole 2`: `Hole 1` (drilled on Copy 1) is in `Hole 2`'s stock; when `Hole 2` builds Copy 10 alone, `Hole 1` misses Copy 10 in empty air and fails `drill::cutters` (same failure reproduced on just 2 copies in `two_copies_seq_holes_c1_then_c2`).

---

## 6. Nothing else moves

- **All 1,348 tracked `.solid` parts (`tracked-list.txt`, 894 body roots)**: compared `tables/tracked-roots-main.tsv` (`d0ec362f`) vs `tables/tracked-roots-solo.tsv` (`64f49ef4b`) across route (`exact`/`approx`/`FAIL`), raw `volume.to_bits()` (64-bit hex), written volume (`shown_volume(0.).shown()`), and approximation/error sentence — **`cmp -s` exit 0: 0 bytes differ, 894/894 roots identical to the bit.**
- **`tools/gate/volumes.sh`**: `volumes: 39 bodies compared, 0 not compared, all as recorded` (290.7 s CPU, exit 0, `tables/item6-volumes.log`).
- **`solid-engine` whole crate**: 57 test binaries/doctests, **556 passed, 0 failed, 0 ignored** (exit 0, `tables/item6-engine.log`).
- **`solid-model` tests**: `copy_frames` (12/12), `copykept` (13/13), `removealone1` (5/5), and `every_tracked_part_round_trips` (1/1) — **31 passed, 0 failed** (exit 0, `tables/item6-model-tests.log`, `tables/item6-roundtrip.log`).
- **Source guards (N-551)**: **0 files** changed under `app/`, `crates/viewport/`, `crates/engine/tests/`, or `crates/model/tests/`. Files changed (9, all under `crates/engine/src/`):
  `crates/engine/src/bindings.rs`, `crates/engine/src/display.rs`, `crates/engine/src/exact.rs`, `crates/engine/src/exact/names.rs`, `crates/engine/src/face_plane.rs`, `crates/engine/src/lib.rs`, `crates/engine/src/names/frames.rs`, `crates/engine/src/names/frames/solo.rs`, `crates/engine/src/radial_hole.rs`.

---

## 7. Recommendation

**Recommend Law S within three well-defined limits (not the boundary accounting, and not Law S unmodified).**

The counts settle Law S vs boundary accounting decisively:
- On the reviewers' corpus (10,560-cell `dr_item2` + `class.rs` + `dr2_item1` + `dr2_item4{,b,c}` + `dr_item3_4{,b,c}` + Review DN), Trial S beats round 6's 923-line accounting on **every metric** with less code and zero boundary-operation lists: **+262 more cells at hand** in `dr_item2` (7,326 + 1,252 vs 7,128 + 1,188), **20/24** vs 18/24 on `class.rs`, **34/34** vs 28/34 on `dr2_item1`, **25/36** vs 9/36 on `dr2_item4{,b,c}` with **0** silent moves and **0** losses from `main` (vs round 6's 4 silent moves and 8 losses), **0** bit changes across 894 tracked part roots, and negligible CPU cost (+0.04–0.08 s per solo build; +0.77% on fast probes, +15.9% on `dr_item2` while building 1,732 extra exact Holes).

However, Items 4 and 5 exposed **three concrete defects in naive Law S** that must be bounded before shipping a stage 2:

1. **Tighten the solo trigger so untouched faces never lose to `main` (`4.1c`, `4.1k`, `4.1g`)**: Checking `face_neighbors` indiscriminately caused an untouched side face whose adjacent top cap joined to trigger a solo build and fail when an unrelated later Chamfer/Shell depended on the join or another copy. For a flat face whose own `face_names[i]` is intact (not joined) and whose own boundary edges do not touch another instance's non-coplanar face (only a joined adjacent cap on the same plane of the seed's cap), `main` already measures it cleanly without a solo build — or even simpler, when `solo_solid` fails to build on a face that was **not** joined and whose own boundary did not lose to another copy, don't refuse what `main` built.
2. **Later copy-local features in the solo tree (`two_copies_seq_holes_c1_then_c2`, `P4`, `P5`, `S2_{fillet,chamfer}_copy2`, `4.1g`)**: This is Law S's single largest practical limitation. When `Hole 1` sits on Copy 1 and `Hole 2` sits on Copy 2 of the same joined Pattern, reducing the Pattern to Copy 2 leaves `Hole 1` drilling into empty air, which aborts `Hole 2`'s solo build! A stage-2 Law S needs one explicit rule for upstream features above the repeat that miss the solo body: **omit (pass through) any upstream `Hole`/`Holes` (or `Fillet`/`Chamfer`/`Shell`) whose resolved entry/edge/opening lies strictly outside the solo body's bounding box** (a feature sitting on Copy 1 cannot change the boundary of Copy 2 when Copy 1 is gone — checking spatial separation against the solo body's box is purely geometric, never asks which operation cut a boundary, and repairs `two_copies_seq_holes_c1_then_c2`, `P4`, `P5`, `S2_*_copy2`, and `4.1g` in one stroke!).
3. **What Law S still cannot do (honest limits to document)**:
   - **A later feature genuinely on the join edge/face that also touches the picked face** (e.g., a Fillet/Chamfer on the intersection crease between Copy 1 and Copy 2 that runs into Copy 1's picked face, or a Shell whose removed interior wall changes an inner face of Copy 1): no solo body has that join edge, so Law S must fail in `main`'s words (never silently move).
   - **Kernel face-name attribution at ≥ 16 merged copies** (`P1b`, `P2b`, `vendor/csg_brep_model/src/names.rs` `SAMPLES = 6`) and **`parallel::cut` merged drill floors** (`4.2d`): upstream kernel/recipe naming limits shared with `main` and round 6, not Law S itself.
   - **Derived faces created after the repeat** (`4.1i`, `inner face of Shell 1`): `ItemFrames` only tracks repeats on `face.item`'s path, shared with `main`.
   - **Interactive UI preview (`HolePlacement`, `cylinder_hole_guide`)**: `HolePlacement::new` and `cylinder_hole_guide` currently take only `&Mesh` (no `MeshEngine`), so on an already-crossed face (`4.5c`) the preview shows the trimmed face's midpoint while build uses the solo midpoint, and `cylinder_hole_guide` on a joined cylinder needs cached solo limits or engine access if Properties is to show the solo span.

---

## Runs

All cargo commands ran one at a time in the foreground with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 --release --offline` (no app windows, no demos).

| Run | Start (`date`) | Exit | Counts / result | Seconds (wall / CPU) |
| --- | --- | ---: | --- | --- |
| `solid-engine --lib names::` (commit 1 `de9ed1236`) | Wed Dec 23 01:36:55 PST 2026 | 0 | 3 passed, 0 failed | 24 s wall |
| `solid-model --test copy_frames` (commit 1 `de9ed1236`) | Wed Dec 23 01:37:52 PST 2026 | 0 | 12 passed, 0 failed | 34 s wall (5.64 s test) |
| 14 fast corpus probes on Trial S (`de9ed1236`) | Wed Dec 23 01:40:49 PST 2026 | 0 | 13 exit 0, `dn_s1` exit 101 (missing dir, fixed below) | 144 s wall / 145.93 s CPU |
| `dn_s1` + `dr_item2` (10,560 cells) on Trial S (`de9ed1236`) | Wed Dec 23 01:43:37 PST 2026 | 0 | 6 + 10,560 rows (exposed 40 `gap < 0` split-piece losses) | 263 s wall / 1,049.97 s CPU |
| Full corpus (14 fast + `dr_item2`) on Trial S (`64f49ef4b`) | Wed Dec 23 01:50:06 PST 2026 | 0 | all 15 probes exit 0; 10,560 + 577 rows; **0 lost from `main`** | 529 s wall / 1,376.60 s CPU |
| Build private copy of `main` (`d0ec362f`) | Wed Dec 23 02:00:20 PST 2026 | 0 | built 10 probe examples | 235 s wall |
| Full corpus (14 fast + `dr_item2`) on `main` (`d0ec362f`) | Wed Dec 23 02:04:35 PST 2026 | 0 | all 15 probes exit 0; 10,560 + 577 rows | 462 s wall / 1,212.58 s CPU |
| Build + 14 fast corpus probes on round 6 (`93ae37ab`) | Wed Dec 23 02:12:58 PST 2026 | 0 | all 14 fast probes exit 0; 577 rows | 381 s wall / 155.35 s CPU |
| Item 4 probe (`p_item4`) on Trial S & `main` | Wed Dec 23 02:23:18 PST 2026 | 0 | 66 lines × 2 trees | 18 s wall |
| Item 4 follow-up (`p_item4_extra`) on Trial S & `main` | Wed Dec 23 02:24:48 PST 2026 | 0 | 8 lines × 2 trees | 11 s wall |
| Item 5 large-parts benchmark (`p_item5`) on Trial S & `main` | Wed Dec 23 02:26:19 PST 2026 | 0 | 13 parts × 2 allowances × 2 trees | 167 s wall |
| Item 5 follow-up (`p_item5_extra`) on Trial S | Wed Dec 23 02:30:41 PST 2026 | 0 | 14 measurements | 21 s wall |
| Tracked `.solid` roots (1,348 files, 894 roots) on Trial S & `main` | Wed Dec 23 02:33:13 PST 2026 | 0 | 894/894 roots bit-identical (`cmp -s` exit 0) | 946 s wall |
| `tools/gate/volumes.sh` on Trial S (`64f49ef4b`) | Wed Dec 23 02:49:46 PST 2026 | 0 | 39 bodies compared, 0 not compared, all as recorded | 86 s wall / 290.7 s CPU |
| `solid-model` (`copy_frames`, `copykept`, `removealone1`) | Wed Dec 23 02:51:49 PST 2026 | 0 | 12 + 13 + 5 = 30 passed, 0 failed | 42 s wall |
| `solid-model` `every_tracked_part_round_trips` | Wed Dec 23 02:52:31 PST 2026 | 0 | 1 passed, 0 failed | 21 s wall |
| `solid-engine` whole crate (`64f49ef4b`) | Wed Dec 23 02:53:20 PST 2026 | 0 | 57 binaries/doctests, **556 passed, 0 failed, 0 ignored** | 1,775 s wall |

## Not run and why

- The application binary, hidden windows, and `demos/*.sh`: explicitly out of scope per brief ("Do not start the application: this work needs no window", "The app, a window and the demos are not yours to run").
- App source guards (`solid --bin solid -- tests::seam:: ...`): no files under `app/`, `crates/viewport/`, `crates/engine/tests/`, or `crates/model/tests/` were modified (N-551).
- Re-running `dr_item2` (10,560 cells) on round 6 (`93ae37ab`): round 6's `item2-trial-r6.tsv.gz` was already present in `notes/review-dr-mirrorfuse1-r6-second-read-evidence/` and verified against our live `dr_item2-main.tsv` (identical row counts and `main` baseline: 5,688 / 2,016 / 0 / 216 and 1,158 / 646 / 336 / 500). All 14 fast corpus probes (including Review DN's `dnprobe.rs`) were run live on `93ae37ab`.

## Git state and housekeeping

Branch `copysolo1` over its base (`d0ec362f`, `main` at branch creation):

```text
64f49ef4b (HEAD -> copysolo1) Trial S: match undivided solo face when pick was split only by another copy
de9ed1236 Trial S: measure repeat face picks on picked instance built alone
```

`git status --short`: *(empty — working tree clean)*.
Private extraction directories (`trees/main`, `trees/r6`) and temporary `crates/model/examples/p_*.rs` files were removed.
Nothing of ours is still running (no background tasks, no app windows, no probe processes).
