# repeatin1, stage 1 (measurement): the agy engineer's report

Handed back on 2026-12-18 at 22:50; saved here at 22:54. The engineer's report, kept as it came. Its tables and probes are in `repeatin1-stage1-evidence/` beside this note.

---

# repeatin1, stage 1: measurement report (decisions N-464 and N-466)

## First lines — The rule the insert can write, its exact match count, and where it differs

**The document-only rule for `Document::wrap_body(body, create)` when `wrapper` is a `Pattern` or a `Mirror { keep: true, .. }`:**

1. **Which items are repeated (`repeated_items`):**
   - If `whole_body == true`: every body item (`item.is_body()`) in `body`'s input subtree (walking `inputs_of` recursively from `body`).
   - If `whole_body == false`: walk down through any existing feature-mode repeats (`whole_body() == Some(false)`) starting at `body`. If `body` or any repeat/seed on that chain is `suppressed`, `repeated_items = ∅` (`patterns.rs:278`). Otherwise, at the seed item:
     - `Kind::Combine { mode: Union | Cut, inputs, .. }`: every body item in the subtrees of `&inputs[1..]` (the tools, never the stock `inputs[0]`).
     - `Kind::Hole { .. }` or `Kind::Rib { .. }`: `{ seed.id }`.
   - If `Kind::Mirror { keep: false, .. }`: do nothing (no `instance 0` exists).
2. **Which picks are rewritten (`affected_picks`):** Let `above` be all strict ancestors of `wrapper` in the parent/input tree (`parent_of(wrapper)`, …). Rewrite every `PickName` whose queried body is `wrapper` or in `above`:
   - every `PickName` on every body row in `above`;
   - on every `Sketch`: slot `0` (`pick_names[0]`) iff its `attachment.target` or `fixed_stock.0` is `wrapper` or in `above` (note: `wrap_body` already moves `sketches_on_stock_slot(body)` to `wrapper`); each converted-edge slot `1 + idx` (`part_curves[idx]`) iff its `projected_sources[curve]` (defaulting to the sketch's `attachment.target` when `None`) is `wrapper` or in `above`;
   - on every `ReferencePlane`: slot `k` (`pick_names[k]`) iff `plane.support.faces()[k].target` is `wrapper` or in `above`.
3. **How each `PickName` is rewritten (depth and order):**
   - For each `SurfaceName` `f` in `pick.faces` and in each `end` of `pick.ends`, recurse top-down:
     - stop on metadata parents (`role.starts_with("instance ")`, `role.starts_with("outline ")`, `role == "section"`);
     - if `repeated_items.contains(&f.item)`: insert `SurfaceName { item: wrapper, role: "instance 0", curve: None, parents: [] }` into `f.parents`, call `f.parents.sort()`, and **stop** (do not recurse into `f.parents`: an already-built `blend`/`inner face` inside `body` gets `instance 0` at its top level, depth 1);
     - else (a derived face built *above* `wrapper`, such as a later `blend`, `inner face`, `corner`, or `supported side`): recurse into each child in `f.parents` and call `f.parents.sort()` (puts `instance 0` at depth ≥ 2 on the repeated ancestor inside `parents`).
   - Canonicalize `pick`: if `pick.faces.len() == 2 && pick.faces[0] > pick.faces[1]`, swap `faces[0..2]` and `curve_labels[0..2]`; sort & dedup each `end` in `pick.ends` (tracking `piece_beside` for `faces.len() == 1`, slot `0`); if `pick.faces.len() == 2 && pick.corner_first().is_none()`, call `pick.ends.sort()`.

**Match count against the engine's own names on the built body (1,449 measured pick cells across `table_a.tsv` [1,428] + `table_a_special.tsv` [21]):**

- **Equals the engine's own name: `1,396 / 1,449` cells** — **`1,396 / 1,396` (100.0%) of every non-overlapping, non-merged, `keep = true` cell** (including all 9 stocks, all 4 repeats × feature & whole-body, all 11 later-row kinds, repeated-only / rest-of-body / between-two, nested repeats, split plate edges whose `ends` carry a repeated boss face, free-plane sketches, and derived `blend` / `inner face` picks at both depth 1 and depth 2).
- **Does NOT equal the engine's own name: `53 / 1,449` cells**, in exactly **4 geometric classes**:
  1. **45 cells — `Origins::common_surface` face merges** (`42` in `table_a.tsv` [`MergedMirrorCut` 21 + `MergedTouchingLinear` 21] + `2` `half_merged_mirror_orig_far` + `1` `split_plate_edge_with_boss_end whole=true` where the 100 mm plate overlapped itself at spacing 30): when *every* copy contributes the same coplanar surface to one face, `exact/names.rs:283` strips `instance 0`, so the engine gives e.g. `4:top[4:outline 2]` while the document rule gives `4:top[4:outline 2, 7:instance 0]`.
  2. **4 cells — overlapping parallel blind holes (`exact/parallel.rs`)** (`overlapping_hole_linear_s6` × 2 + `overlapping_hole_in_linear_circular` × 2): when *any* two parallel blind holes in the row overlap (even two copies, not the original!), `exact/recipe.rs:736` routes the whole `Solid::Holes` row through `parallel::cut`, whose shared extrusion strips all `instance` markers from `3:floor` (giving `faces=(3:floor) ends=[{3:wall[4:instance 0,6:instance 0]}]` or `faces=(3:floor | 3:wall[4:instance 0,6:instance 0])` where the rule gives `3:floor[4:instance 0,6:instance 0]`).
  3. **2 cells — self-coincident Mirror** (`self_coincident_mirror_x_neg20`, feature & whole): copy lies identically on original, so `lasting_faces` refuses all coincident faces (`engine = <NONE>`).
  4. **2 cells — `Mirror { keep: false }`** (feature & whole): original is not kept (`engine = <NONE>` at original's edge; only `instance 1` exists); trivially excluded by checking `keep == true` in the rule.

---

- **Started:** `Fri Dec 18 22:23:53 PST 2026`
- **Finished:** `Fri Dec 18 22:49:33 PST 2026`
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyE`, branch `repeatin1` at `e787d107` (no source changed, nothing committed)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/`
- **Saved tables & probes:** `table_a.tsv`, `table_a_special.tsv`, `table_c.tsv`, `table_d.tsv`, `repeatin1_probe_ab.rs`, `repeatin1_probe_cd.rs`, `repeatin1_probe_derived.rs`, `progress.md`

---

## Table A — What the insert must write (`table_a.tsv` + `table_a_special.tsv`)

### A.1 Non-merged matrix (`table_a.tsv`, 1,386 pick cells)

All 1,386 cells built cleanly before insert (`1,386/1,386`). Without the rule, `1,068/1,386` failed (`raw_after_ok = 318/1,386`: only `RestOfBody` under feature repeats and `PlaneDirect` survived). With the rule, **`1,386/1,386` match the engine's name identically and `1,386/1,386` build cleanly**.

| Axis | Breakdown (`pred_eq_engine` / total, `raw_after_ok`) |
| --- | --- |
| **By stock** | `Boss` 256/256 (raw 60), `Pocket` 184/184 (raw 42), `Hole` 160/160 (raw 42), `Rib` 160/160 (raw 42), `WholeBody` 52/52 (raw 4), `BossInLinear` 188/188 (raw 42), `BossInMirror` 188/188 (raw 42), `HoleInLinear` 160/160 (raw 42), `WholeInLinear` 38/38 (raw 2) |
| **By target kind** | `RepeatedOnly` 598/598 (raw 38), `RestOfBody` 528/528 (raw 280), `BetweenTwo` 260/260 (raw 0) |
| **By later row** | `Fillet` 102/102, `Chamfer` 176/176, `HoleFace` 120/120, `HoleTwoEdges` 234/234, `SketchFaceExtrude` 120/120, `SketchFollowsEdge` 352/352, `ShellOpen` 22/22, `UpToFace` 120/120, `PlaneDirect` 70/70 (`sees_wrapper=false`), `PlaneAboveFinish` 70/70 (`sees_wrapper=true`) |

### A.2 Derived-face depth & special cases (`table_a_special.tsv`, 21 cells; 10 eq, 11 mismatch)

| Case | `whole` | `eq` | `pred_builds` | Saved before | Predicted by rule | Engine on built body |
| --- | --- | --- | --- | --- | --- | --- |
| `derived_chamfer_bevel_wrap_below_feature` | `false` | `true` | `true` | `6:blend[4:side#c2,4:top[4:outline 2]]` | `6:blend[4:side#c2[8:instance 0],4:top[4:outline 2,8:instance 0]]` | identical |
| `derived_chamfer_bevel_wrap_below_whole` | `true` | `true` | `true` | `6:blend[4:side#c2,4:top[4:outline 2]]` | `6:blend[4:side#c2[8:instance 0],4:top[4:outline 2,8:instance 0]]` | identical |
| `derived_chamfer_bevel_wrap_above_whole` | `true` | `true` | `true` | `6:blend[4:side#c2,4:top[4:outline 2]]` | `6:blend[4:side#c2,4:top[4:outline 2],8:instance 0]` | identical |
| `derived_shell_inner_wrap_below_whole` | `true` | `true` | `true` | `3:inner face[2:bottom[2:outline 1]]` | `3:inner face[2:bottom[2:outline 1,5:instance 0]]` | identical |
| `derived_shell_inner_wrap_above_whole` | `true` | `true` | `true` | `3:inner face[2:bottom[2:outline 1]]` | `3:inner face[2:bottom[2:outline 1],5:instance 0]` | identical |
| `split_plate_edge_with_boss_end` | `false` | `true` | `true` | `(2:side#c4 \| 2:top) ends=[{2:side#c1};{4:side#c1}]` | `(2:side#c4 \| 2:top) ends=[{2:side#c1};{4:side#c1[7:instance 0]}]` | identical |
| `free_plane_sketch_on_ancestor=false/true` | `false` | `true` | `true` | `(4:side#c2 \| 4:top)` | unchanged (`false`) / `[8:instance 0]` (`true`) | identical |
| `sketch_hole_on_body` / `standalone_sketch_on_body` | `false` | `true` | — | `(4:top[4:outline 2])` | unchanged (`attachment.target` stayed `body=5`) | — |

### A.3 Complete list of all 53 cells where the document-only rule ≠ engine name

| Class | Count | Representative cell(s) | `raw_ok` | `pred_builds` | Predicted (document rule) | Engine on built body |
| --- | ---: | --- | --- | --- | --- | --- |
| **1a. `MergedMirrorCut` & `MergedTouchingLinear`** (`table_a.tsv`: Boss & WholeBody × feature & whole × 7 later rows) | **42** | `Boss/MergedMirrorCut/Chamfer/Mirror/whole=false` | `true` (42/42) | `false` (0/42) | `4:side#c1[7:instance 0] \| 4:top[4:outline 2,7:instance 0]` | `4:side#c1 \| 4:top[4:outline 2]` (`common_surface` stripped `7:instance 0`) |
| **1b. Half-merged edge (`half_merged_mirror_orig_far`)** | **2** | Boss + Mirror YZ `x=-17`, edge at `[-25,-15,20]`, feature & whole | `false` | `false` | `4:side#c4[7:instance 0] \| 4:top[4:outline 2,7:instance 0]` | `4:side#c4[7:instance 0] \| 4:top[4:outline 2]` (only `top` merged; `side#c4` kept `instance 0`) |
| **1c. Overlapping whole-body plate edge (`split_plate_edge_with_boss_end`)** | **1** | 100 mm plate repeated `+30 Y` (`whole=true`) | `true` | `true` | `(2:side#c4[7:i0] \| 2:top[2:o1,7:i0]) ends=[{2:side#c1[7:i0]};{4:side#c1[7:i0]}]` | `(2:side#c4 \| 2:top[2:o1]) ends=[{2:side#c1[7:i0]};{4:side#c1[7:i0]}]` (`plate` faces merged via `common_surface`, ends kept `7:i0`) |
| **2. Overlapping parallel blind holes (`exact/parallel.rs`)** | **4** | `overlapping_hole_linear_s6` (HoleFace, Chamfer) & `overlapping_hole_in_linear_circular` (HoleFace, Chamfer) | `true` (1) / `false` (3) | `false` (0/4) | `3:floor[4:i0,6:i0]` (and `\| 3:wall[4:i0,6:i0]`) | `3:floor ends=[{3:wall[4:i0,6:i0]}]` (and `3:floor \| 3:wall[4:i0,6:i0]`; `parallel::cut` drops floor `instance` even when only two *copies* overlap) |
| **3. Self-coincident Mirror** | **2** | `self_coincident_mirror_x_neg20` (feature & whole) | `false` | `false` | `4:side#c2[7:i0] \| 4:top[4:outline 2,7:i0]` | `<NONE>` (`lasting_faces` refuses coincident copies) |
| **4. `Mirror { keep: false }`** | **2** | `mirror_keep_false` (feature & whole) | `false` | `false` | `4:side#c2[7:i0] \| 4:top[4:outline 2,7:i0]` | `<NONE>` (only `instance 1` exists; excluded by checking `keep == true`) |

---

## Table B — The edit (`Document::wrap_body` and app state)

1. **How `wrap_body` finds rows today (`crates/model/src/document/history.rs:369-426`):**
   - Rewires `parent = self.parent_of(body)` (`body` → `wrapper`).
   - Rewires `self.sketches_on_stock_slot(body)` (`crates/model/src/document/attachment.rs:471-489`): walks `inputs[1..]` ONLY when `parent` is `Kind::Combine { inputs: [body, ..] }`, repointing `sk.attachment.target` and `sk.fixed_stock.0` from `body` to `wrapper`.
   - **Notable observations from measurement:**
     - `PlaneDirect` (`PlaneFace.target == body`), standalone attached `Sketch` (`attachment.target == body` with no parent `Combine`), `Sketch` used by `Kind::Hole { source: body, sketch: Some(sk) }`, and free-plane `Sketch` with `projected_sources[c] == Some(body)` are **NOT** repointed by `wrap_body`: their target stays `body` (below `wrapper`), so they do **not** see `wrapper` and their picks must **not** be given `wrapper`'s `instance 0`.
     - Any row whose input chain or support target is `wrapper` or in `above` (including `PlaneAboveFinish`, `DerivedBlendChamfer`, `SketchFollowsEdge` on `wrapper` or `above`, and free-plane sketches with `projected_sources[c] == Some(ancestor_in_above)`) **does** see `wrapper` and must be qualified.
2. **One Undo step, Redo, Save/Reopen, and insert + remove-alone (measured on all 1,386 non-merged cells in `table_a.tsv`):**
   - `wrap_body` already wraps all edits on `staged` inside `staged.begin_group()` + `self.adopt_staged(staged)` (`history.rs:383, 424`), so qualifying downstream `pick_names` inside `wrap_body` on `staged` stays **one single Undo step**.
   - Measured results across all 1,386 non-merged cells: **`undo_ok = 1,386/1,386`**, **`redo_ok = 1,386/1,386`**, **`reopen_ok = 1,386/1,386`**, **`remove_alone_ok = 1,386/1,386`** (Delete asks nothing, removes the repeat, and stage 2's N-448 engine rule restores the exact pre-insert volume).
   - Save writes the updated `pick_names` with `instance 0` of `wrapper` cleanly at the existing file version (no file-format change needed).
3. **What else in `app/` holds a pick across the insert:**
   - **Selection (`app/src/state.rs:159`, `visit.rs:35`):** `app/src/patterns.rs:1046` calls `self.select_finished_feature(id)` immediately after `wrap_body`, replacing selection with `vec![id]` and closing `visit`.
   - **Pending worker answers (`pending_pattern`, `pending_modifier`, `pending_sections`, `pending_revolve`, `pending_extrusion`, `pending_plane`, `pending_face_sketch`):** `pending_pattern` is consumed at `patterns.rs:953`; every other pending task compares `revision == s.doc.revision()`, so `document_changed` (`refresh.rs:636-657`) cancels stale replies and `cancel_replacements(cx)` clears any repair/pick prompts once `wrap_body` bumps `doc.revision()`.
   - **Cached feature inputs (`finish_inputs`, `hole_inputs`, `hole_entries`):** keyed by exact `Solid` recipe equality (`finish_input_mesh`, `captured_hole_input`), so changing downstream recipes via `wrap_body` invalidates stale caches automatically.
   - **Inner preview cache (`patterns.rs:1054-1056`):** when `parent_of(id).is_some() && rollback_body() != Some(id)`, `patterns.rs` caches the preview only in `nested_measures`, not as the root body, so the root rebuilds all later features above the insert.
   - **Rollback (`state.rs:193`):** if the user rolled back to `body` and inserted a repeat, `wrap_body` still qualifies rolled-back rows above `wrapper` in the document, so **Roll Forward** builds them cleanly.
   - **Later toggle of `Whole body` (`app/src/patterns.rs` properties checkbox):** toggling `Whole body` *after* insert is a separate edit (not `wrap_body`); if a user inserts in feature mode and later ticks `Whole body` while a later row stands on the rest of the body (e.g. plate edge), that later edit is outside `wrap_body` (noted as out of scope unless ruled).

---

## Table C — Reviewer's Finding 1 (`table_c.tsv`)

Measured all nested states (both orders of review-bz's 72 cells) plus single-repeat, seed-suppressed, whole-over-feature, hole-all-copies-off, `keep=false`, partial-merge, and chained-hole cases:

| Scenario | `repeats_in_makers` | `repeats_marking_body` | `in_makers_not_marking` | `slots_in_body` | `orig_builds_now` | Note |
| --- | --- | --- | --- | --- | --- | --- |
| `nested/mirror_of_pattern/both_on` | `{6, 7}` | `{6, 7}` | `[]` | `(6,0),(6,1),(7,0),(7,1)` | `true` | `unqual_ok=false` |
| `nested/mirror_of_pattern/inner_off` | `{7}` | `{}` | **`[7]`** | `{}` | **`false` (`is gone`)** | **Finding 1** (`patterns.rs:278` passes stock through with outer tag `7` still in `origins.tags`; `b,c,d` genuinely absent; `a` should build!) |
| `nested/mirror_of_pattern/outer_off` | `{6}` | `{6}` | `[]` | `(6,0),(6,1)` | `true` | `c_ok=true`, `b,d,unqual=false` |
| `nested/mirror_of_pattern/both_off` | `{}` | `{}` | `[]` | `{}` | `true` | `b,c,d=false`, `unqual=true` |
| `nested/pattern_of_mirror/inner_off` | `{7}` | `{}` | **`[7]`** | `{}` | **`false` (`is gone`)** | **Finding 1** (symmetric order) |
| `nested_hole_inner_suppressed` | `{5}` | `{}` | **`[5]`** | `{}` | **`false` (`is gone`)** | **Finding 1** on chained Hole repeat |
| `seed_boss_suppressed_under_linear_feature` | `{6}` | `{}` | **`[6]`** | `{}` | `false` (`is gone`) | Boss itself is off (rightly gone) |
| `seed_boss_suppressed_under_chain` | `{6, 7}` | `{}` | **`[6, 7]`** | `{}` | — | Seed itself is off |
| `whole_mirror_over_suppressed_inner_linear` | `{7}` | `{7}` | `[]` | `(7,0),(7,1)` | `true` | Whole-body outer still marks body |
| `hole_repeat_all_copies_off_part_passed_body` | `{4}` | `{4}` | `[]` | `(4,0)` | `true` | `origins.hole_instances` still tags original `(4,0)` |
| `mirror_keep_false` | `{6}` | `{6}` | `[]` | `(6,1)` | `false` (`is gone`) | Body has `(6,1)` → `6` IS in `repeats_marking_body` (`copy=true`, `orig=false`!) |
| `mirror_cutting_boss_partial_merge` | `{6}` | `{6}` | `[]` | `(6,0),(6,1)` | — | Unmerged sides carry `(6,0),(6,1)`; merged top has no mark |
| `pocket_mirror_copy_off_plate` | `{6}` | `{6}` | `[]` | `(6,0)` | `true` | Original pocket carries `(6,0)` |

*Note on review-bz's Finding 1 wording about pick `b` ("the outer copy of the inner original"):* when the inner repeat is suppressed, `patterns.rs:278` causes the outer feature repeat to make **zero copies** (body volume is `101000`, only the single original boss exists). Pick `b` carries `outer:instance 1`, which genuinely does **not** exist in the `101000` body and **must still fail**. Only pick `a` (`inner:instance 0, outer:instance 0`) stands on the surviving original and should build at `100995`.

**What the engine can ask instead (and why the unsafe direction stays shut):**
- At `crates/engine/src/exact.rs:337`, `exact` already has `face_origins` (every face's translated `SurfaceName`s, right after `common_surface`). Store `marked_repeats: HashSet<u64>` inside `Makers` (populated by walking every `SurfaceName` in `face_origins` and recording every `p.item` with `p.role.starts_with("instance ")` — **any slot `0, 1, ...`**, not just slot `0`!).
- `SurfaceName::same_saved_faces` and `PickName::for_makers` ask `makers.marks_repeat(id)` instead of `makers.has_item(id)`.
- **Safety proof:**
  - *Copy never becomes original:* `without_absent_originals` only strips `role == "instance 0"`, never `instance 1+`.
  - *Original of `Mirror { keep: false }` never matches:* the body carries `(mirror, 1)`, so `mirror` IS in `marked_repeats` (and even if stripped, `body` has `instance 1`, never unmarked).
  - *Unqualified pick never matches an original under a present repeat:* `same_saved_faces` is strictly asymmetric (only strips from `saved`, never from `body`).
  - *Self-coincident copies:* `face_origins` retains both `(repeat, 0)` and `(repeat, 1)` before `lasting_faces` rejects the ambiguous face, so `repeat` stays in `marked_repeats`.

---

## Table D — Reviewer's Finding 4: the three unheld lines (`table_d.tsv`)

| Line | Deciding body exists? | Evidence & Recommendation |
| --- | --- | --- |
| **T3:** `hole_instances` loop in `Makers::from_tags` (`crates/engine/src/edge_match.rs:59-61`) | **Raw engine API only** (impossible via `Document`) | `Repeat::solid_for(tagged_hole, Some(99))` without an outer `.tagged(NodeTag::new(99, ...))` has `has_tag_99 = false` while `body_markers = {(99, 0), (99, 1)}`; resolving `2:floor[99:instance 0, 77:instance 0]` succeeds with T3 (`lookup_ok = true`) and fails without T3. Through `Document::recipe_of`, line `document.rs:949` **always** wraps every tagged repeat in `.tagged(tag_for())`. **Recommendation:** under Finding 1's fix (`marked_repeats` from `face_origins`), `99` is recorded directly from `2:floor`/`2:wall`'s `(99, 0/1)` marks, so **remove T3** (and its twin in `Solid::has_origin_item` if unused) in stage 2. |
| **T4:** `same_ends` argument swap `(cx.same)(b, a)` (`crates/engine/src/edge_match.rs:195`) | **Direct `edge_match` call only** (impossible via current production callers) | All 3 callers of `edge_match::find*` pre-resolve `name` (and `others`): `bindings.rs:186` and `part_reference.rs:586` pass symmetric `|a, b| a == b`; `part_reference/solve.rs:410` passes asymmetric `probe.same_faces` but already runs `name.for_makers(makers)` at line 417, so neither `resolved.ends` nor `body.ends` contains an absent `instance 0` and `same_faces(a, b) == same_faces(b, a)` on every built body. However, lines 229 and 264 of `edge_match.rs` pass `(body, saved)` to `cx.same`, whereas `same_ends` previously passed `(saved, body)`. **Recommendation:** either keep `(b, a)` and add a direct `edge_match::tests` unit test with asymmetric `same_saved_faces` (making take-out fail), or revert to `(a, b)` if `Context::same` is documented as symmetric. Keeping `(b, a)` + unit test is cleaner. |
| **T5:** `without_absent_originals` in `Solid::has_origin` (`crates/engine/src/names.rs:426`) | **YES — real `Document` bodies!** | `has_origin` is called only when `build(source, ResolveInput::Exact)` returns `Ok(None)` (`bindings.rs:803, 835, 992`), i.e., an approximate (triangle-only) input body. Tested on `Extrude 1` (rectangular prism) + `Linear Pattern 1` + `Chamfer 1` (and `Cut 1 UpToFace`), remove `Linear Pattern 1` alone, then `set_extrude_draft(Extrude 1, 5.0)` (drafted rectangle builds as triangles while `Extrude 1` stays in the recipe): **with T5**, both truthfully report `General` (`"Chamfer 1: could not verify Extrude 1 edge (Line 2 / end) on its input."` / `"Could not verify the end of Extrude 1 on the input."`); **without T5**, both falsely flip to `MissingPick` (`"… is gone"`). **Recommendation:** **keep T5** and add this exact drafted-extrude test in stage 2. |

---

## Table E — `copysay1` overlap (`git diff main...copysay1 -- crates/model crates/engine`)

Inspected read-only (44 files changed on `copysay1`). Overlap with every function our recommendation touches:

| File | Our recommendation touches | `copysay1` touches | Conflict? |
| --- | --- | --- | --- |
| `crates/model/src/document/history.rs` | `Document::wrap_body` (line 369) + helper | `build_history` failure wording (line 260, +4/-1) | **None** (100+ lines apart, different function) |
| `crates/engine/src/names.rs` | `SurfaceName::same_saved_faces` / `PickName::for_makers` (lines 111–268); `Solid::has_origin` (line 425) | `PickName::removed_repeats` field (line 18), `PickName::on_copy` (line 106), `NodeTag::instance_kinds` (line 198) | **None** (different structs/methods) |
| `crates/engine/src/edge_match.rs` | `Makers` (`marked_repeats`, `marks_repeat`, remove T3 lines 59–61); `edge_match::tests` for T4 | Not modified by `copysay1` | **None** |
| `crates/engine/src/exact.rs` | Line 337 (`Makers::from_tags` → pass `face_origins` to populate `marked_repeats`) | Not modified by `copysay1` | **None** |
| `crates/engine/src/bindings.rs` | Not modified by our recommendation | `sketch_hole_points` (line 765), `land` (lines 1605–1731) | **None** |
| `crates/model/src/document/delete_plan.rs` | Not modified by our recommendation | `delete_planned` (line 626) | **None** |
| `crates/model/src/document/patterns.rs` | Not modified (or read-only helper) | `Kind::repeated_by` signature adds `label: &str` (line 276) | **None** |

---

## Recommendation for stage 2 (the build)

1. **Part A/B (N-464 — insert writes `instance 0` in `Document::wrap_body`):**
   - Implement the exact document-only rule in `Document::wrap_body` (`crates/model/src/document/history.rs`, inside the existing `staged.begin_group()` transaction right after rewiring `parent` and `sketches_on_stock_slot`), for `Kind::Pattern` and `Kind::Mirror { keep: true, .. }`.
   - **Decision point for the architect on `common_surface` merged faces (45 cells in Table A.3):**
     - With the pure document-only rule alone, **100% of disjoint repeats (1,396/1,396)** build cleanly, while inserting a *merged* repeat (such as a Mirror cutting the boss at `x=-17` or a touching Linear Pattern) writes `instance 0` onto faces whose `instance 0` `Origins::common_surface` strips — turning 42 cells that previously stayed green (`raw_ok=true`) red (`pred_builds=false`), and leaving the 2 half-merged edges (`half_merged_mirror_orig_far`) red as before.
     - **Recommended clean resolution (optional, tiny, strictly safe):** in `exact.rs` / `Makers`, also record the set of `common_surfaces: HashSet<SurfaceName>` (faces from which `Origins::common_surface` stripped `instance *` because **all** copies merged into that one face). In `SurfaceName::same_saved_faces` / `without_absent_originals`, allow stripping `(repeat, instance 0)` either when `!makers.marks_repeat(repeat)` (Finding 1 + N-448) **or** when the stripped face is in `makers.common_surfaces` (explicitly merged by all instances of `repeat`!). That keeps the unsafe direction 100% shut (copies `instance 1+` never strip; unqualified picks under a present repeat never match; `keep=false` never merges all instances so never enters `common_surfaces`), requires **zero** geometry build inside `wrap_body`, stays one Undo step, and turns **all 45 `common_surface` merged/half-merged cells green too**!
     - *(Overlapping parallel blind holes — 4 cells — stay safely refused or split unless `parallel::cut` preserves per-hole floor origins, which is a separate kernel-lowering concern.)*
2. **Part C (Finding 1):**
   - Populate `Makers::marked_repeats: HashSet<u64>` from `face_origins` at `crates/engine/src/exact.rs:337` (every `instance <slot>` repeat ID present on any face of the built body, any slot `0, 1, ...`), and switch `same_saved_faces` / `for_makers` from `makers.has_item(id)` to `makers.marks_repeat(id)`.
3. **Part D (Finding 4):**
   - **T3:** Remove `hole_instances` from `Makers::from_tags` (`edge_match.rs:59-61`), now superseded by `marked_repeats`.
   - **T4:** Keep `(cx.same)(b, a)` in `same_ends` (`edge_match.rs:195`) and add a unit test in `edge_match::tests` that fails if swapped back.
   - **T5:** Keep `without_absent_originals` in `Solid::has_origin` (`names.rs:426`) and add the drafted-extrude `Chamfer` + `UpToFace` test proving take-out flips `General` ("could not verify") to `MissingPick` ("is gone").

---

## What was not measured

- No live hidden-window run of the `solid` binary was made in stage 1 (item 5's real-app failure was already captured in `review-bz/item5-item5-branch.txt`).
- Toggling `Whole body` or `Keep original` on an *already-inserted* Pattern/Mirror (a later property edit rather than `wrap_body` insert).
- Pattern along a picked edge/cylinder (`LinearEdge`, `LinearCylinder`), circular pattern about a picked axis (`CircularPick`), and `Mirror` on a picked face/reference plane inserted via `wrap_body` (mechanically identical in `wrap_body` because `Kind::whole_body()` and `Kind::Mirror { keep, .. }` govern the rule identically, though their own `pick_names` are on `wrapper` itself, which is not in `above`).
- Full crate suites (`solid-engine`, `solid-model`, `volumes.sh`, `demos.sh`) — stage 1 is measurement only, no source changed.

---

## Final git state (`Fri Dec 18 22:49:33 PST 2026`)

`git status --short`:

```text
(empty)
```

`git log --oneline e787d107..HEAD`:

```text
(empty — no commits made in stage 1; HEAD is e787d107 on branch repeatin1)
```
