# removealone1, stage 2: the agy engineer's hand-back (head `e787d107`)

Handed back on 2026-12-18 at 21:03; saved here at 21:04. The engineer's report, kept as it came. Its logs are in `removealone1-stage2-evidence/` beside this note.

---

# removealone1, stage 2: hand-back report (decision N-448)

- **Started:** `Fri Dec 18 17:31:09 PST 2026`
- **Finished:** `Fri Dec 18 21:00:51 PST 2026`
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyE`
- **Branch:** `removealone1` (branched from `6cf517db`, ahead by 4 commits; `main` has since moved to `35d140ef`)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/`

---

## 0. First lines — Finding from "The other side" (a)

**YES: the app's ordinary Pattern and Mirror commands break an ordinary later row (36 of 36 cells fail).**

In `app/src/patterns/attached.rs:50-52`, `can_repeat` returns `true` for any in-place inner feature (`Boss`/`Union` from an attached sketch, `Cut`, `Hole`, `Rib`) with no rollback required, and `default_whole_repeat` is `false` (`app/src/patterns.rs:386`). When a user already has a Fillet, Chamfer, Hole, or Sketch+Extrude on a boss and selects the boss to run Linear Pattern, Circular Pattern, or Mirror, `app/src/patterns.rs:1038` calls `Document::wrap_body`, inserting the repeat directly between the boss and the existing later row. That turns the boss's faces in the body from unqualified names into `instance 0` names while the later row still holds the unqualified saved pick made before the repeat existed, so **every** later Fillet, Chamfer, Hole, and Sketch+Extrude immediately fails with `"is gone"`. It behaves identically when repeating the whole body (`whole_body = true`). This is the next ruling; nothing was built for this side in stage 2.

---

## 1. The other side (measured only, on unmodified `main` `6cf517db`)

Raw logs: `stage2_precheck.txt`, `stage2_deep_and_fixtures.txt` in the report folder.

### (a) Everyday case and neighbours via `Document::wrap_body`

Tested 36 cells: 3 modes (`boss_feature` with `whole_body=false`, `repeats_in_place=true`, `default_whole=false`; `boss_whole` with `whole_body=true`; `whole_body` standalone prism with `whole_body=true`) × 4 later rows (`Fillet`, `Chamfer`, `Hole`, `Sketch+Extrude`) × 3 repeats (`Linear Pattern`, `Circular Pattern`, `Mirror`) inserted via `Document::wrap_body`.

- **Before inserting repeat:** 36/36 build cleanly (`true`).
- **After inserting repeat via `wrap_body`:** **0/36 build (`36/36 fail`)**. Whole-body and feature-mode fail identically.

| Mode | Later row | Repeats (`linear`, `circular`, `mirror`) | `whole_body` | `before_ok` | `after_ok` | Verbatim failure sentence(s) after `wrap_body` |
| --- | --- | --- | --- | --- | --- | --- |
| `boss_feature` | `Fillet` | all 3 | `false` | `true` | `false` | `Fillet 1: Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `boss_feature` | `Chamfer` | all 3 | `false` | `true` | `false` | `Chamfer 1: Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `boss_feature` | `Hole` | all 3 | `false` | `true` | `false` | `Hole 1: Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` |
| `boss_feature` | `Sketch+Extrude` | all 3 | `false` | `true` | `false` | `Union 2: Union 2: its tool Extrude 3 failed \|\| [waiting] Extrude 3: Extrude 3 waits for Sketch 3, which failed: the end of Extrude 2 is gone. Pick a flat face. \|\| Sketch 3: Sketch 3: the end of Extrude 2 is gone. Pick a flat face.` |
| `boss_whole` | `Fillet` | all 3 | `true` | `true` | `false` | `Fillet 1: Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `boss_whole` | `Chamfer` | all 3 | `true` | `true` | `false` | `Chamfer 1: Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `boss_whole` | `Hole` | all 3 | `true` | `true` | `false` | `Hole 1: Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement.` |
| `boss_whole` | `Sketch+Extrude` | all 3 | `true` | `true` | `false` | `Union 2: Union 2: its tool Extrude 3 failed \|\| [waiting] Extrude 3: Extrude 3 waits for Sketch 3, which failed: the end of Extrude 2 is gone. Pick a flat face. \|\| Sketch 3: Sketch 3: the end of Extrude 2 is gone. Pick a flat face.` |
| `whole_body` | `Fillet` | all 3 | `true` | `true` | `false` | `Fillet 1: Fillet 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_body` | `Chamfer` | all 3 | `true` | `true` | `false` | `Chamfer 1: Chamfer 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_body` | `Hole` | all 3 | `true` | `true` | `false` | `Hole 1: Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement.` |
| `whole_body` | `Sketch+Extrude` | all 3 | `true` | `true` | `false` | `Union 1: Union 1: its tool Extrude 2 failed \|\| [waiting] Extrude 2: Extrude 2 waits for Sketch 2, which failed: the end of Extrude 1 is gone. Pick a flat face. \|\| Sketch 2: Sketch 2: the end of Extrude 1 is gone. Pick a flat face.` |

### (b) What distinguishes a pre-repeat pick from an old pre-slot copy pick

- **File version does NOT tell them apart:**
  - `pick_names` were introduced in file version **13** (`crates/model/src/file/names.rs:5`, `SINCE = 13`).
  - Repeat `instance <slot>` markers were added to `SurfaceName::recognizes_role` in commit `eb8a3a15` (2026-12-02, right after `v0.27`, when `VERSION` was `24` / `IMPORT_SINCE`), **without bumping the file version**.
  - Furthermore, `Document::to_json` (`crates/model/src/file.rs:325`) always saves using the **minimum** file version required by the features present in the document (so a modern document containing a Pattern + Fillet still saves as version 13, 16, or 17).
- **What else the file holds — `item.id` (useful, not airtight):**
  - Item IDs are assigned monotonically from `next_id` and never reused. A feature `F` created *before* repeat `R` was inserted via `wrap_body` has `F.id < R.id`, whereas a pick made on a copy of `R` in an old pre-`eb8a3a15` file has `R.id < F.id`.
  - Two exceptions mean `item.id` alone is not airtight for arbitrary old files:
    1. `Document::duplicate` (`crates/model/src/document.rs:1263-1325`) renumbers duplicated items in subtree order, turning `F.id < R.id` into `R.id < F.id`.
    2. Re-picking an older feature `F` onto a copy of `R` in a pre-`eb8a3a15` build would leave `F.id < R.id` with an unqualified copy pick.
  - Note: a write-time fix in `wrap_body` (qualifying existing downstream picks on the wrapped target with `instance 0` of the newly inserted repeat when `wrap_body` inserts it) would avoid ambiguity on file open altogether.

### (c) Every tracked `.solid` file with a repeat

Scanned all tracked `*.solid` files across the repository on unmodified `main` (`6cf517db`):

| Metric | Count |
| --- | --- |
| Tracked `*.solid` files | `1,345` |
| Open errors | `0` |
| Files containing an unsuppressed Pattern or Mirror | `377` |
| Files with at least one pick on a row above an unsuppressed repeat | `190` |
| Total picks above an unsuppressed repeat | `1,429` |
| Unqualified primary face picks (`pick.faces`) under a present repeat | **`0`** |
| Unqualified piece-border end faces (`pick.ends`) under a present repeat | **`1`** |

The single unqualified piece-border end is:
- `crates/model/tests/fixtures/recheck-border.solid` (version `13`): `Hole 3` (`id=17`) above `Linear Pattern 1` (`id=8`, `whole_body=false`, `id_cmp=row>rep`, `ends[0]` has unqualified `the top of Extrude 1`). It **builds today (`builds=true`, no error)** via the existing older piece-border fallback (`crates/engine/src/bindings.rs:145`).

---

## 2. What changed, by file and commit

Four commits on `removealone1` (base `6cf517db`), kept separate by layer and avoiding every function touched by `copysay1` (`remember_removed_names`, `splice_source`, `take_rows_out`, `sketch_hole_points`, `land`, `delete_plan.rs:626`):

### Commit 1 — `96392482` (`Engine: treat a saved instance 0 of an absent repeat as the original (N-448)`)

One asymmetric rule in `crates/engine/src/names.rs` (`SurfaceName::is_original_instance`, `without_absent_originals`, `same_saved_faces`, and `PickName::for_body` / `for_makers`), wired into every place a saved pick meets a body's names:

- `crates/engine/src/names.rs` (`+122/-1`):
  - `SurfaceName::is_original_instance`: true iff `role == "instance 0" && curve.is_none() && parents.is_empty()`.
  - `SurfaceName::without_absent_originals(present)`: recursively strips `instance 0` parents whose repeat `item` is not in the body (`!present(p.item)`), re-sorting `parents` to preserve canonical order.
  - `SurfaceName::same_saved_faces(body, saved, makers)`: the single comparison rule (`body == saved`, else if `makers` is `Some` and `saved` contains any `instance 0`, strips absent `instance 0` from `saved`, re-sorts, and compares to `body`). Strictly asymmetric: an unqualified `saved` name never matches an `instance 0` in `body` while the repeat is present.
  - `PickName::for_body(present)` / `PickName::for_makers(makers)`: resolves a saved `PickName` against the body's present makers (updating `faces`, `curve_labels`, `ends`, and `piece_beside`), borrowing without allocation when no absent `instance 0` exists.
- `crates/engine/src/edge_match.rs` (`+11/-1`):
  - `Makers::has_item(id)` helper; `Makers::from_tags` also records `tag.hole_instances` repeat IDs.
  - `find_with`: passes `makers` into `SurfaceName::same_saved_faces` (`same` closure), and fixes `same_ends` argument order from `(a, b)` to `(b, a)` so `cx.same` always receives `(body, saved)`.
- `crates/engine/src/bindings.rs` (`+15/-2`):
  - `index` and `index_of_edge_ends` compare through `SurfaceName::same_saved_faces(body, saved, makers)`.
  - `resolve_pick` / edge & hole binding passes `makers` (preserving `hole_profiles.rs:223` and `copy_names.rs:153` untouched).
- `crates/engine/src/face_plane.rs` (`+7/-2`):
  - `Mesh::sketch_plane_with_normal`, `Mesh::sketch_face_index`, `Mesh::preview_plane_normal`, and `Mesh::project_edges` resolve the saved pick via `PickName::for_makers(self.makers.as_ref())` and compare via `SurfaceName::same_saved_faces`.
- `crates/engine/src/part_reference.rs` (`+19/-8`):
  - `ProjectedEdge::same_faces` and `Mesh::boundary_line` compare via `SurfaceName::same_saved_faces` (using `makers`); `Mesh::outline_pieces` resolves through `for_makers`.
- `crates/engine/src/part_reference/solve.rs` (`+13/-4`):
  - `Solid::has_origin` checks whether the saved pick's `instance 0` repeat is present in the solid's own makers before matching (stripping absent `instance 0` via `without_absent_originals`).
- `crates/engine/src/legacy_picks.rs` (`+5/-2`):
  - Resolves legacy pick face comparisons through `SurfaceName::same_saved_faces` with `makers`.

### Commit 2 — `d63352f3` (`Model: do not count instance 0 as a Delete dependency on a repeat (N-448)`)

- `crates/model/src/document/delete_plan.rs` (`+3/-0`):
  - In `named_items::walk` (line 125): `if face.is_original_instance() { return; }` so an `instance 0` parent is not recorded as holding a Delete dependency on the repeat row, while `instance 1+` (copies) and the original feature itself are still recorded as before.
  - `remember_removed_names`, `splice_source`, and `take_rows_out` are untouched.

### Commit 3 — `d9368cef` (`Tests: hand-figure tables, main-saved fixtures and controls for N-448 (removealone1)`)

- `crates/engine/tests/absent_original_instance.rs` (`+230`): direct engine tests covering every lookup path (`bindings`, `edge_match`, `sketch_plane_with_normal`, `sketch_face_index`, `project_edges`, `ProjectedEdge::same_faces`, `boundary_line`, `Solid::has_origin`), copy failure, and chained repeats retaining surviving inner `instance 0` / `instance 1`.
- `crates/model/tests/removealone1.rs` (`+1,178`): full model tables with hand-computed volumes, geometric place checks, Delete plan checks, Undo/Redo/Save+Reopen, neighbours, added pick kinds, `main`-saved fixtures, and controls.
- `crates/model/tests/removealone1/main_fixtures.rs` (`+386`): 6 JSON documents generated on unmodified `main` (`6cf517db`) after removing a repeat alone (each verified broken on `main`).

### Commit 4 — `e787d107` (`Changelog: features on the original survive removing a pattern or mirror (removealone1, N-448)`)

- `CHANGELOG.md` (`+23/-0`): entry under `## v0.34.6 (in work, untagged)` describing what changed for a person and what remains open.

---

## 3. Effect of the `removed_owners` entry left behind (Ruling item 3)

Per N-448, `remember_removed_names` was not changed (avoiding `copysay1` conflict), so removing a repeat alone still appends `[repeat_id, "<Repeat Name>"]` to `pick.removed_owners` on saved picks. Measured on unmodified `main` (`stage2_precheck.txt`): **this entry has zero effect on any sentence shown for an original pick**, because `describe_surface` only looks up `removed_owners` for non-zero copy slots or the primary face item itself.

| Case | `pick_description` | `edge_words` | `saved_pick().words()` (`owner_removed`) | `finish_edges` stored words | If original boss is also later deleted |
| --- | --- | --- | --- | --- | --- |
| `chamfer_orig` | `Extrude 2 edge (Line 2 / end)` | `Extrude 2 edge (Line 2 / end)` | `Extrude 2 edge (Line 2 / end)` (`false`) | `1 edge picked: Extrude 2 edge (Line 2 / end). …` | `Extrude 2 (removed) edge (Line 2 / top)` |
| `hole_orig` | `the end of Extrude 2` | — | `the end of Extrude 2` (`false`) | — | `the top of Extrude 2 (removed)` |
| `chamfer_orig_renamed` (`Extrude 2` → `Lug`) | `Lug edge (Line 2 / end)` | `Extrude 2 edge (Line 2 / end)` | `Extrude 2 edge (Line 2 / end)` (`false`) | `1 edge picked: Lug edge (Line 2 / end). …` | — |
| `chamfer_copy_ctrl` | `Extrude 2 edge (Line 2 / end)` | `Extrude 2, copy 2 of Linear Pattern 1 edge (Line 2 / end)` | `Extrude 2, copy 2 of Linear Pattern 1 edge (Line 2 / end)` (`false`) | `1 edge picked: Extrude 2 edge (Line 2 / end). …` | — |

---

## 4. Tables built and what was red before

Every volume assertion uses an exact hand formula written from elementary geometry (never computed from the build under test), and every cell also asserts geometric place (blend face centroid at picked edge, hole floor/wall at exact point, sketch/extrusion cap at exact point, shell inner cavity wall, up-to-face bore wall, reference plane Z and normal, consumer bounding box).

| Test / Table | Scope | Red before (`main` `6cf517db`) | Now (`removealone1`) | Hand volume & place assertions |
| --- | --- | --- | --- | --- |
| `absent_original_instance` (`solid-engine`, 2 tests) | Direct engine lookups across all 6+ sites for Linear/Circular/Mirror absent, copy failure, and chained Mirror-of-Linear keeping inner instance | **2/2 red** (`"Face: the top of Box 1 is gone. The saved pick needs a replacement."`) | **2/2 pass** | Face index & `face_at` exact center `[0, 10, 0]` / `[50, 10, 0]` |
| `original_picks_survive_removing_repeat_alone_with_hand_volumes_and_places` (`solid-model`) | **160 cells**: 6 originals (`Boss`, `Pocket`, `Hole`, `WholeBody`, `BossWhole`, `Rib`) × 4 repeats (`Linear1D`, `Linear2D`, `Circular`, `Mirror`) × 8 features (`Chamfer`, `Fillet`, `SketchExtrude`, `Hole`, `Shell` [non-recessed], `UpToFace`, `Plane`, `PlaneConsumer`; `Rib` × `Chamfer`/`Fillet`) | **160/160 red** (build failed with `"is gone"` AND Delete asked `"Delete <Repeat> and what is built on it: …?"`) | **160/160 pass** | Exact hand `vol_before` & `vol_after`, geometric place, Delete asks nothing (`"Delete <Repeat>?"`), `Removed <Repeat>`, Undo=before, Redo=after, Save+Reopen=after |
| `neighbours_suppress_with_unrelated_and_chained_repeats` (`solid-model`) | **166 cells**: 96 suppress/re-enable (4 core originals × 4 repeats × features, reopen suppressed, re-enable, undo/redo) + 40 remove with unrelated Fillet + 40 remove with unrelated Box (`80` paired removals) + 30 chained Mirror-of-Linear1D removing outer Mirror alone | **All red** on `main` (engine `"is gone"` on suppress/remove/chained AND Delete asked on paired/chained removals) | **All pass** | Exact hand single volume (or 2-instance `Linear1D` volume for chained), place, Delete asks nothing, Undo/Redo, Save+Reopen |
| `added_pick_kinds_survive_removing_repeat_alone` (`solid-model`) | **24 cells**: attached sketch projected edge (4 repeats), Hole from 2 edges on plate & on whole body (8), radial Hole on cylindrical boss & whole body (4, elliptic integral hand volume `2·S(R, r)`), second repeat on face / along edge / about cylinder wall (6), outermost-wall Cut opened by Shell (2) | **24/24 red** (engine `"is gone"` AND Delete asked; radial Hole tested with `plan_deletion_measured` as app supplies) | **24/24 pass** | Exact hand volumes (`101000+20π`, `101000-20π`, `5120-20π`, `100000+576π-2S(6,1.5)`, `1280π-2S(8,1.5)`, `10240`, `200000-160π`, `24184`), exact face/bound places, Delete asks nothing |
| `documents_saved_broken_by_main_build_cleanly_when_opened_here` (`solid-model`) | **6 genuine `main`-saved JSON fixtures** (generated on `6cf517db` after removing the repeat alone): `boss_linear1d_chamfer`, `whole_mirror_sketch_extrude`, `hole_circular_hole`, `whole_linear2d_shell`, `pocket_linear1d_uptoface`, `chained_boss_plane_consumer` | **6/6 red** on `main` (verified failing before saving) | **6/6 pass** | Exact hand volumes (`100995.0`, `5157.6991`, `199343.4071`, `1396.0`, `199049.2036`, `37.6991`), exact face/blend/bounds/plane Z=25 |
| `controls_copy_unqualified_and_recessed_shell` (`solid-model`) | **18 control cells**: 7 copy-pick controls (Delete asks, names dependent, `"Delete <Repeat> only"`, exact failure sentence on removal) + 3 unqualified-under-present-repeat controls (still fail with `"is gone"`) + 8 recessed pocket/hole Shell controls (`Pocket`/`Hole` × 4 repeats) | Copy (7) & unqualified (3) were green; **8/8 recessed Shell controls were red** (gave `"Shell 1: the end of Extrude 2 is gone…"` instead of Shell's own refusal, and Delete asked) | **18/18 pass** | Copy picks keep exact sentences & Delete prompts; unqualified under present repeat still fails; recessed Shell now gives `"Only the outermost face can be opened. The picked plane is at 12.000 mm and the outermost is at 20.000 mm along its normal."` and Delete asks nothing |

Existing name tests (`crates/engine/tests/copy_names.rs:153` and `crates/engine/tests/hole_profiles.rs:223`) required **zero changes** and pass untouched.

---

## 5. Take-outs (verbatim failing lines)

Both take-outs were run cleanly while nothing else was running, and the tree was restored immediately afterward (`git status --short` empty). Logs saved as `takeout1_engine.txt`, `takeout1_model.txt`, `takeout2_model.txt`.

### Take-out 1 — Engine rule disabled (`has_absent_original`, `without_absent_originals`, `same_saved_faces` reverted to identity/literal equality; `named_items` change kept)

- `cargo test --release --offline -p solid-engine --test absent_original_instance --no-fail-fast` → **exit 101** (`0 passed; 2 failed`):
  - `original_pick_survives_absent_repeat_across_every_engine_lookup`:
    `linear face: Face: the top of Box 1 is gone. The saved pick needs a replacement.`
  - `copy_pick_fails_and_chained_repeats_keep_surviving_inner_instance`:
    `called Result::unwrap() on an Err value: BuildError { message: "Face: the top of Box 1 is gone. The saved pick needs a replacement.", hole_failure: None, feature: Some(ErrorFeature { label: "Face", detail_start: Some(6) }), kind: MissingPick, beside: None, lost: Some(Gone) }`
- `cargo test --release --offline -p solid-model --test removealone1 --no-fail-fast` → **exit 101** (`0 passed; 5 failed`):
  - `documents_saved_broken_by_main_build_cleanly_when_opened_here`:
    `boss_linear1d_chamfer: row 7 failed: Some("Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.")`
  - `added_pick_kinds_survive_removing_repeat_alone`:
    `build 9: Sketch 3: edge at Extrude 1 end / Extrude 2 Line 2 is gone.`
  - `neighbours_suppress_with_unrelated_and_chained_repeats`:
    `suppress/Boss/Linear1D/Chamfer off: row 7 failed: Some("Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.")`
  - `original_picks_survive_removing_repeat_alone_with_hand_volumes_and_places`:
    `Boss/Linear1D/Chamfer after: row 7 failed: Some("Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.")`
  - `controls_copy_unqualified_and_recessed_shell`:
    `assertion left == right failed: recessed_shell/Pocket/Linear1D`
    `  left: "Shell 1: the end of Extrude 2 is gone. The saved pick needs a replacement."`
    ` right: "Only the outermost face can be opened. The picked plane is at 12.000 mm and the outermost is at 20.000 mm along its normal."`

### Take-out 2 — `named_items` change reverted (`git checkout main -- crates/model/src/document/delete_plan.rs`; engine rule kept)

- `cargo test --release --offline -p solid-model --test removealone1 --no-fail-fast` → **exit 101** (`1 passed; 4 failed`; the 1 pass is `documents_saved_broken_by_main_build_cleanly_when_opened_here`, which only opens already-saved files and does not run Delete):
  - `added_pick_kinds_survive_removing_repeat_alone`:
    `attached_proj/Linear1D: Delete Linear Pattern 1 and what is built on it: Union 2, Extrude 3 and Sketch 3?`
  - `original_picks_survive_removing_repeat_alone_with_hand_volumes_and_places`:
    `Boss/Linear1D/Chamfer: Delete should ask nothing, got: Delete Linear Pattern 1 and what is built on it: Chamfer 1?`
  - `controls_copy_unqualified_and_recessed_shell`:
    `recessed_shell/Pocket/Linear1D` (`!doc.delete_plan(...).asks()` failed)
  - `neighbours_suppress_with_unrelated_and_chained_repeats`:
    `with_fillet/Boss/Linear1D/Chamfer: Delete Linear Pattern 1 and Fillet 1 and what is built on them: Chamfer 1?`

---

## 6. Runs on the final head (`e787d107`)

All commands run offline, release, one heavy run at a time, with `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Logs saved in the report folder (`run_engine.txt`, `run_model.txt`, `run_volumes.txt`, `build_app.txt`, `run_demos.txt`).

| Command | Exit | Passed | Failed | Ignored | Seconds | Notes / Verbatim summary |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | `0` | `469` | `0` | `0` | `487` | 46 test targets (incl. doc-tests); `copy_names` (4/4), `hole_profiles` (6/6), `absent_original_instance` (2/2) all pass |
| `cargo test --release --offline -p solid-model --no-fail-fast` | `0` | `919` | `0` | `4` | `7352` | 102 test targets (incl. doc-tests); `every_tracked_part_round_trips` ok, `every_part_builds_to_the_recorded_table_of_volumes` ok, `removealone1` (5/5) ok |
| `tools/gate/volumes.sh` | `0` | `39` | `0` | `0` | `141` | `volumes: 39 bodies compared, 0 not compared, all as recorded` (`293.3 s of CPU`) |
| `cargo build --release --offline -p solid -p solid-remote-client` | `0` | — | — | — | `87` | Built release binaries required by `tools/gate/demos.sh` (an earlier `demos.sh` invocation before building failed with `solid is missing`) |
| `tools/gate/demos.sh` | `0` | `34` | `0` | `0` | `1447` | `demos: 34 passed, 0 did not` |

---

## 7. What was not run

- The `solid` app crate's full test suite on the head merged with `main` (explicitly "Not yours" per the stage 2 brief).
- The app's source guards (`tests::seam::`, etc.) — neither `app/` nor `crates/viewport/` was modified.
- No direct invocation of `./target/release/solid` was made outside `tools/gate/demos.sh`.

---

## 8. Final git state (`Fri Dec 18 21:00:51 PST 2026`)

`git status --short`:

```text
(empty)
```

`git log --oneline main..removealone1`:

```text
e787d107 (HEAD -> removealone1) Changelog: features on the original survive removing a pattern or mirror (removealone1, N-448)
d9368cef Tests: hand-figure tables, main-saved fixtures and controls for N-448 (removealone1)
d63352f3 Model: do not count instance 0 as a Delete dependency on a repeat (N-448)
96392482 Engine: treat a saved instance 0 of an absent repeat as the original (N-448)
```
