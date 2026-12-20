Clean

Independent review CL of `copysay1` after the cut (`c3310ae7`), read on trial `910fc748` (`reviewL`) against `main` `c4a55ca1` (`reviewLm`), 2026-12-19, 12:45–16:04 PST. No finding: outside a Hole row's notices nothing said, stored or written differs from `main`; every Hole notice tested names the right copy by hand coordinates and matches the selection's words in a hidden window; no pick is lost, no body changed, and no number is wrong.

Evidence paths below are under `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cl/`.

## 1. Replay of the seventh read's finding (hidden windows, trial vs `main`)

Replayed both directions from `review-bp-evidence-seventh/cause-head/before.solid.unchecked` (upper rim, `Y = 50`) and `repeat-low-head/before.solid.unchecked` (lower rim, `Y = -50`) in hidden windows of `main` (`c4a55ca1`) and `trial` (`910fc748`): standing selection, `Mirror 1` removed alone (`Remove Feature`), Save, `Hole 1` diameter changed to `100` mm (making `Hole 1` fail), Save, `Undo`, `Redo`, and cold reopen + re-Save of the failed file (`probe_item1.py`, `item1_results.json`, 8 hidden windows).

- **All 12 text stages** (`standing`, `mirror_removed`, `hole_failed`, `after_undo`, `after_redo`, `cold_open` × upper and lower) matched `main` identically across `status`, `size_heading`, `selection_note`, `measure`, `build_state`, `picked_lines`, `tree_rows`, and visible `property_scroll` texts.
- **All 6 saved files** matched `main` byte for byte: `gone` (`1,468` B), `failed` (`1,470` B), and `cold_resave` (`1,470` B) for both directions.
- **Upper rim (`Y = 50`) on `hole_failed`, `after_redo`, and `cold_open` (both builds):**
  - Bar: `Selected Chamfer 1. Chamfer 1: edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick. Hole 1 and Chamfer 1 failed. Showing Box 1`
  - Properties (`build_state`): `Chamfer 1: edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed. Press Use Pick, then click the new edges. Shift-click to add a reference, then press Return or Use Pick`
- **Lower rim (`Y = -50`) on `hole_failed`, `after_redo`, and `cold_open` (both builds):**
  - Bar & Properties say `edge at Box 1, the copy of Mirror 1 bottom / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed.` identically on both builds.

## 2. Paired documents of our own (hidden windows, trial vs `main`)

Built 10 paired documents of our own (`own_docs/` and `notice_docs/own_owner_removed.solid.unchecked`, none taken from the engineer's 279) and drove identical steps in hidden windows of `main` and `trial` (`probe_item2.py`, `item2_results.json`, plus `owner_removed_n532` in `probe_item3_picks.py`):

| Paired document | What was exercised | Saved bytes equal | Text stages equal | Diffs |
|---|---|---:|---:|---:|
| `linear_row_remove` | 1D Linear Pattern of sketch-point Hole removed via `Remove Feature`, Undo, Redo, cold open | 4/4 | 5/5 | 0 |
| `linear_row_delete_only` | Same, removed via `Delete` → `Only Linear Pattern 1`, Undo, Redo, cold open | 4/4 | 5/5 | 0 |
| `linear_grid_remove` | 2D Linear Grid (whole-body Extrude, Fillet on row 2 col 3) removed alone, Undo, Redo, cold open | 4/4 | 5/5 | 0 |
| `circular_remove` | Circular Pattern (4×360°, feature Hole, Chamfer on copy 3) removed alone, Undo, Redo, cold open | 4/4 | 5/5 | 0 |
| `mirror_sketch_remove` | Whole-body Mirror with Sketch on mirrored top + Extrude removed alone, Undo, Redo, cold open | 4/4 | 5/5 | 0 |
| `shell_circular_remove` | Whole-body Circular Pattern with Shell opening on copy 2 removed alone, Undo, Redo, cold open | 4/4 | 5/5 | 0 |
| `nested_rename_and_owner_rm` | Rename repeat (`Bolt Row`), Hole (`Mount Bore`), stock (`Base Block`), remove `Mirror 1` alone, Undo, Redo, cold open | 4/4 | 6/6 | 0 |
| `edges_keep_retained` | Rename repeat (`Bolt Row`), remove alone, Chamfer `Edges` keeping lost edge + Shift-click live rim (`Point 1`), `Finish`, Save, Undo, Redo, cold open | 5/5 | 7/7 | 0 |
| `old_removed_repeats_key` | File with both `removed_owners` and old `removed_repeats` key: open warning, select Chamfer, Save, cold open | 2/2 | 4/4 | 0 |
| `owner_removed_n532` | Remove live owner `Hole 1` alone under `Chamfer 1` (verifies `main`'s `removed_owners` and `(removed)` stay intact per N-532) | 1/1 | 1/1 | 0 |
| **Total (10 paired documents)** | | **36/36** | **48/48** | **0** |

Notable paired readings:
- **`old_removed_repeats_key`**: both builds warned on open: `Opened part.solid. 1 unrecognised field (removed_repeats). Save will not keep it. Chamfer 1 failed. Chamfer 1: edge at Box 1 top / Hole 1 at Point 4 wall is gone. The saved pick needs a replacement`; both wrote identical `1,847`-byte files dropping `removed_repeats` and keeping `removed_owners`.
- **`owner_removed_n532`**: both builds showed `Chamfer 1: edge at Box 1 top / Hole 1 (removed) wall is gone. The saved pick needs a replacement...` and wrote `"removed_owners":[[2,"Hole 1"]]` identically.
- **`edges_keep_retained`**: both builds wrote the exact same bytes across all 5 saves (`before_edges`, `after_finish`, `undo_finish`, `redo_finish`, `cold`) and produced identical picked-edge lines and stored descriptions (see "`main` has it too" below).

## 3. Hole notices (hand coordinates, live renames, and selection picks)

Tested all notice kinds in `notices.tsv` plus our own arrangements in hidden windows of `trial` (`probe_item3.py`, `probe_item3_picks.py`, `item3_results.json`, `item3_picks_results.json`):

- **3×2 Grid with one copy off the part (`grid_one_off`, L-plate `X ∈ [-40, 60]`, `Y ∈ [-30, 50]` minus notch `X ∈ [20, 60], Y ∈ [10, 50]`)**: seed `(-20, -10)`, spacing `(30, 40)` → 5 copies inside, only row 2 col 3 `(40, 30)` in the notch. Caption `Linear Pattern 1 (5 of 6 cut)`; notice: `5 of 6 holes cut. The copy in row 2, column 3, lands in the opening bounded by the side of Extrude 1 along Line 3 and removes nothing (under 0.0005 mm3, measured with the drill that cuts)`. Also tested a 45°-rotated Box 2×2 grid (`grid_diamond_one_off`, row 2 col 2 `(30, 30)` outside `|x|+|z| ≤ 56.57` → `3 of 4 holes cut. The copy in row 2, column 2, ...`) and a Cylinder `R = 40` 2×2 grid (`grid_cyl_one_off`, row 2 col 2 `(30, 30)` at `r = 42.43 > 40` → `3 of 4 holes cut. The copy in row 2, column 2, ...`).
- **2×2 and 3×3 Grids, columns `0.0001` mm apart (`grid_2x2_close`, `grid_3x3_close`)**: exact match to hand coordinates and changelog (`from Hole 1`, `from the copy in row 2, column 1`, `from the copy in row 3, column 1`; no `copy 201` / `copy 401`).
- **Circular Pattern**:
  - 4×360° about Y on Box `X ∈ [-50, 30], Z ∈ [-40, 40]`, Hole at `(-35, 20, 0)` → Copies 1, 2, 4 inside, Copy 3 at `(+35, 0)` off part (`3 of 4 holes cut. Copy 3 lands off the part and removes nothing: check the pattern's spacing, count or plane`).
  - 6×360° about Hole's own axis (`circular_6_coincide`): `1 of 6 holes cut. Copy 2 ... Copy 6 lands where Hole 1 has already cut, and its drill fits entirely within that cut`.
- **Mirror alone (`mirror_off`, `mirror_close`)**: `1 of 2 holes cut. The mirrored copy lands off the part ...` and `The mirrored copy is 0.0001 mm from Hole 1, closer than two bores can be told apart: it is left out`.
- **Pattern of a Mirror (`pattern_of_mirror`)**: Box `X ∈ [-60, 60]`, Hole at `(-10, -10)`, Mirror across `x = 0` → `(+10, -10)`, Linear Pattern along X spacing `55` count 2 → Copy 2 places original at `(+45, -10)` (in) and mirrored copy at `(+65, -10)` (off). Notice: `3 of 4 holes cut. At copy 2, Hole 1 in the copy of Mirror 1 lands off the part and removes nothing...`. **Live rename** `Mirror 1` → `Twin Side`: notice updated immediately in the window to `At copy 2, Hole 1 in the copy of Twin Side lands off the part...`.
- **Mirror of a Pattern (`mirror_of_pattern`)**: Box `X ∈ [-60, 60]`, Hole at `(-50, 0)`, Linear Pattern spacing `20` count 3 → `-50, -30, -10` (all in), Mirror across `x = 20` → `+90` (off), `+70` (off), `+50` (in). Notice: `4 of 6 holes cut. At the mirrored copy, Hole 1 lands off the part ... At the mirrored copy, Hole 1 in copy 2 of Linear Pattern 1 lands off the part ...`. **Live rename** `Linear Pattern 1` → `Bolt Line`: notice updated immediately in the window to `At the mirrored copy, Hole 1 in copy 2 of Bolt Line lands off the part...`.
- **Hole at sketch points (Points 1, 4, 5, with 2 & 3 deleted)**:
  - Alone (`sketch_points_close`, Point 5 at `10.0001` from Point 4 at `10`): `2 of 3 holes cut. The hole at Point 5 is 0.0001 mm from the hole at Point 4, closer than two bores can be told apart: it is left out`.
  - Under 1D Pattern (`sketch_points_under_pattern`, count 3 spacing `30`, Box `X ∈ [-40, 60]`): Copy 3 Point 1 at `+35` (in), Point 4 at `+70` (off) → `5 of 6 holes cut. At copy 3, Hole 1 at Point 4 lands off the part...`. **Live rename** `Hole 1` → `Dowel Bore`: notice updated immediately to `At copy 3, Dowel Bore at Point 4 lands off the part...`.
  - Under 2×2 Grid (`sketch_points_in_grid_close`): full 4-sentence notice matched verbatim in Properties (`At the copy in row 2, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1 in the copy in row 2, column 1...`); bar shortened to `Selected Linear Pattern 1. The rest is in Properties`.
- **Count above nine (`count_above_nine`)**: Box `X ∈ [-6, 94]`, Hole at `X = 0`, 12 copies along X spacing `10` → Copies 1..10 at `X = 0..90` cut, Copy 11 (`X = 100`) and Copy 12 (`X = 110`) off part. Notice: `10 of 12 holes cut. Copy 11 lands off the part ... Copy 12 lands off the part ...`.
- **Selection-pick word match in hidden windows** (6 widened twins where the omitted bore lands on the part, clicking the bore rim in Select mode):
  1. Count > 9: `Selected edge at Box 1 top / Hole 1, copy 11 of Linear Pattern 1 wall` (matches `Copy 11`).
  2. 3×2 Grid: `Selected edge at Box 1 front / Hole 1, the copy in row 2, column 3 of Linear Pattern 1 wall` (matches `The copy in row 2, column 3,`).
  3. Circular 4×360°: `Selected edge at Box 1 top / Hole 1, copy 3 of Circular Pattern 1 wall` (matches `Copy 3`).
  4. Pattern of Mirror: `Selected edge at Box 1 top / Hole 1, the copy of Mirror 1, copy 2 of Linear Pattern 1 wall` (matches `At copy 2, Hole 1 in the copy of Mirror 1`).
  5. Mirror of Pattern: `Selected edge at Box 1 top / Hole 1, copy 2 of Linear Pattern 1, the copy of Mirror 1 wall` (matches `At the mirrored copy, Hole 1 in copy 2 of Linear Pattern 1`).
  6. Sketch points under Pattern: `Selected edge at Box 1 top / Hole 1 at Point 4, copy 3 of Linear Pattern 1 wall` (matches `At copy 3, Hole 1 at Point 4`).

## 4. Diff audit (`final-source.diff` and full worktree diff)

Independently diffed `reviewLm` (`c4a55ca1`) against `reviewL` (`910fc748`) excluding `.git`, `target`, and `docs/notes`.
- **41 files differ** from `main` (nothing under `vendor/`, `docs/`, `tools/`, `crates/viewport/`, `crates/worker/`, `demos/`): 19 source/unit-test files under `app/src`, `crates/engine/src`, `crates/model/src`; 7 under `crates/engine/tests/`; 14 under `crates/model/tests/` (including 5 `.solid.unchecked` fixtures under `copykept/`); and `CHANGELOG.md`.
- Verified `final-source.diff` matches the actual diff of `app/src`, `crates/engine/src`, and `crates/model/src` line for line (`1,641` `+`/`-` lines, exact match `True`).
- Read all 2,047 lines of `final-source.diff`:
  - **Engine (`bindings.rs`, `finish.rs`, `hole_copies.rs`, `lib.rs`, `names.rs`, `pick_words.rs`, `repeat.rs`)**: introduces `Place` and `EntryName` built from `RepeatKind::place`, carries live `(id, RepeatName)` in `NodeTag::instance_kinds` / `Repeat::name`, formats Hole row notices via `LeftOutCopy::sentence` and `EntryName::inside`. `pick_words::instance_words` delegates to `kind.place(slot).in_pick(label, own)`, which is identical to `main` for every `slot > 0` (verified `SurfaceName::slots()` filters `slot > 0`). `finish.rs::copy_misses` formats the Hole row error for untagged explicit engine `Solid::Holes` arrays (`explicit = !repeated && tag.is_none() && layout.points.is_empty() && seed.is_some()`), not reachable from a `Document` row outside Hole rows.
  - **Model (`document.rs`, `document/patterns.rs`, `document/planes.rs`)**: only passes `&item.name` / `&tag.label` into `repeated_by` and `mirror_plane_use` to populate `Repeat::name`. Zero diffs in `document/history.rs`, `document/finish_edges.rs`, `document/finish.rs`, `document/delete_plan.rs`, `document/sketch/references.rs`, `file.rs`, `file/names.rs`.
  - **App (`patterns.rs`, `fields.rs`)**: `patterns.rs` passes `&tag.label` for preview recipes and replaces `omission_words` / `entry_name` / `copy_words` with `LeftOutCopy::sentence`. `fields.rs` removes the obsolete `"and copy names"` phrase from a comment.
  - **Tests only**: `app/src/combine.rs`, `app/src/fields/tests.rs` (retains an earlier test of rounded dimension digits), `app/src/patterns/tests.rs`, `app/src/patterns/tests/copysay.rs`, `app/src/patterns/tests/copy_sequences.rs`, `app/src/tests/copy_words.rs`, `crates/engine/src/mesh_engine.rs` (`mod tests`).
- No extra description-maker calls, no extra stored words, and no changed sentences outside Hole notices.

## 5. Take-outs

All take-outs were run in `reviewL` with nothing else running, then restored via `git checkout -- <file>` and verified clean (`git status --short` empty).

1. **Engineer's take-out (circular notice reverted to `main`'s `"The copy turned ...°"` in `app/src/patterns.rs`):**
   - Command: `cargo test --release --offline -p solid -- patterns::tests::copysay::every_notice_about_an_entry_names_it_as_a_picks_words_do` → exit `101` (`0 passed; 1 failed`).
   - Panic line:
     `thread 'patterns::tests::copysay::every_notice_about_an_entry_names_it_as_a_picks_words_do' panicked at app/src/patterns/tests/copysay.rs:172:5:`
     `4 of 75 cells say otherwise:` (`Circular Pattern, where another cut` Properties & status `"The copy turned 90°..."` vs `"Copy 2..."`; `Circular Pattern, off the part` Properties & status `"The copy turned 180°..."` vs `"Copy 2..."`).
   - Restored `app/src/patterns.rs` → same test passed (`1 passed; 0 failed`, exit `0`).
2. **Our take-out A (difference from `main` outside Hole notices — re-introducing the seventh read's fault at `crates/model/src/document/history.rs:264`, changing `pick.description` to `self.pick_description(pick)`):**
   - Command: `cargo test --release --offline -p solid-model --test copykept --test copysay --no-fail-fast` → exit `101` (`12 passed; 1 failed` in `copykept`, `1 passed` in `copysay`).
   - Panic line:
     `thread 'records::a_failed_hole_keeps_the_picked_side_in_the_chamfer_reason' panicked at crates/model/tests/copykept/records.rs:347:13:`
     `assertion left == right failed`
     `  left: Some("Chamfer 1: edge at Box 1 bottom / Hole 1 wall is not there because Hole 1 failed")`
     ` right: Some("Chamfer 1: edge at Box 1, the copy of Mirror 1 top / Hole 1, the copy of Mirror 1 wall is not there because Hole 1 failed")`
3. **Our take-out B (difference from `main` outside Hole notices — restoring removed-repeat `"(removed)"` fallback in `crates/model/src/document.rs` `face_words`):**
   - Command: `cargo test --release --offline -p solid-model --test copykept --test copysay --no-fail-fast` → exit `101` (`3 passed; 10 failed` in `copykept`; `0 passed; 1 failed` in `copysay`).
   - Sample panic lines:
     - `records::a_bad_kind_cannot_move_a_chamfer_to_the_other_bore` panicked at `crates/model/tests/copykept/records.rs:68:9`: `left: Some("edge at Box 1 top / Hole 1 at Point 4, a copy of Locating lugs (removed) wall")`, `right: Some("edge at Box 1 top / Hole 1 at Point 4 wall")`.
     - `a_repeat_removed_alone_leaves_its_copys_pick_named_as_it_stood` panicked at `crates/model/tests/copysay.rs:84:5`: `16 of 28 cells say otherwise`.
- **Assessment of what holds the rule:** the branch's kept regression tests (`copykept`, `copykept/records`, `copysay`, and `copy_sequences`) actively enforce the cut's specific non-Hole contracts (failed-Hole reason uses stored description, removed repeats drop from live words, stored descriptions stay unchanged, `removed_owners` preserved). As expected for a single-tree test suite, no in-tree test runs a general diff against `main` for arbitrary unrelated strings elsewhere in the app.

## 6. Tests

- Independently counted all `#[test]` functions across `app/`, `crates/`, and `tools/`:
  - **`main` (`c4a55ca1`):** `3,040` explicit `#[test]` functions (`3,040` `(file, name)` pairs, `3,040` unique names) + `8` macro-generated tests in `bar_answers.rs`, `health_table`, `lever_fillet/widths.rs` = **`3,048`**.
  - **`trial` (`910fc748`):** `3,063` explicit `#[test]` functions (`3,063` `(file, name)` pairs, `3,063` unique names) + the same `8` macro-generated tests = **`3,071`**.
  - **Missing from `main`:** `0` (`[]`). **Added on `trial`:** `23` (including `a_failed_hole_keeps_the_picked_side_in_the_chamfer_reason`).
- Checked all **6 removed tests** directly in pre-cut `ab26729c` (`git show ab26729c:...`); none existed on `main`, and each matches the engineer's stated reason:
  1. `a_row_taken_out_by_a_way_not_yet_written_keeps_its_copys_words` (`crates/model/src/document.rs`): called deleted `take_rows_out(Removal::Delete(...))` and asserted `"Locating lugs (removed)"`.
  2. `only_the_removal_primitive_shortens_the_live_item_list` (`crates/model/tests/copykept.rs`): scanned `document.rs` / `document/` for `.items.retain` to enforce the deleted single removal primitive.
  3. `bad_entries_leave_the_named_pick_and_every_body_alone` (`crates/model/tests/copykept/records.rs`): tested the deleted `removed_repeats` JSON parser/validator variants.
  4. `a_stale_pair_cannot_detach_the_sketch_or_lose_the_plane` (`crates/model/tests/copykept/records.rs`): asserted `open_notes()` and `"(removed)"` repeat wording for stale `removed_repeats` pairs.
  5. `a_loss_replaces_stale_records_in_memory_even_before_save` (`crates/model/tests/copykept/records.rs`): populated and asserted `p.removed_repeats` in memory.
  6. `a_live_slot_has_no_removed_repeat_but_an_edge_end_can_have_one` (`crates/model/tests/copykept/records.rs`): asserted `removed_repeats` handling on live slots and edge ends.

## 7. Changelog against the build

Diffed `CHANGELOG.md` between `reviewLm` and `reviewL` (`+20 −10` lines):
- The old `copysay1` grid-index limitation bullet is removed.
- `main`'s missing-copy limitation (`"A pattern or a mirror deleted alone, when a Fillet or Chamfer had its edge on one of its copies: the notice that the pick is gone says the edge without the pattern (\"edge at Extrude 1 end / Hole 1 at Point 4 wall is gone\"), as if it had been on the original."`) is restored verbatim and matches Item 2.
- Every sentence of the new **`Hole notices name copies as the selection does`** (`copysay1`) entry was checked in hidden windows of `trial`:
  - 2×2 and 3×3 grids (`0.0001` apart): `"The copy in row 2, column 2, is 0.0001 mm from the copy in row 2, column 1, closer than two bores can be told apart: it is left out"`, `"from the copy in row 3, column 1"`, and `"from Hole 1"` — matched (`grid_2x2_close`, `grid_3x3_close`).
  - Sketch points 1, 4, 5 (`0.0001` apart): `"The hole at Point 5 is 0.0001 mm from the hole at Point 4"` — matched (`sketch_points_close`).
  - Two sketch points in 2×2 grid: `"At the copy in row 2, column 2, Hole 1 at Point 1 is 0.0001 mm from Hole 1 at Point 1 in the copy in row 2, column 1"` — matched (`sketch_points_in_grid_close`).
  - Circular Pattern of 6 about Hole's own axis: `"Copy 3 lands where Hole 1 has already cut"` — matched (`circular_6_coincide`).
  - Nested mirror (`cover-fresh-hole-timeout.solid` on `Mirror 3`): `"At the mirrored copy, Hole 1 in the copy of Mirror 1 lands in the opening bounded by the side of Extrude 2 along Arc 5..."` — matched (`chg_nested`), plus both terrace files (`chg_terrace_circ`, `chg_terrace_mir`).

## `main` has it too

Observed during paired probes and confirmed identical on both `main` (`c4a55ca1`) and `trial` (`910fc748`):
- **`mirrorside1`**: in Item 1 (`upper` `Y = 50` and `lower` `Y = -50`), on `standing` and `mirror_removed`, `picked_lines` and the ordinary `"is gone"` failure detail name the opposite Box cap (`bottom` for the upper rim, `top` for the lower rim) on both builds.
- **`edgesrewrite1`**: in Item 2 (`edges_keep_retained`), finishing `Edges` with the retained lost edge and a newly added live rim rewrites the retained slot's stored description from `"edge at Box 1 top / Hole 1 at Point 4, copy 2 of Linear Pattern 1 wall"` to `"edge at Box 1 top / Hole 1 at Point 4 wall"` on both builds.
- **Removed repeat omitted from live pick wording**: when a pattern or mirror is removed alone, the `"is gone"` notice omits the removed repeat (`"edge at Box 1 top / Hole 1 at Point 4 wall is gone"`) on both builds (listed in `CHANGELOG.md`).
- **Cylinder bounding-box classifier**: in `grid_cyl_one_off`, row 2 col 2 at `(30, 30)` outside `R = 40` (but inside `[-40, 40]^2`) is classified by `hole_copies.rs` as `"lands in Cylinder 1, an opening already there, and removes nothing"` rather than `"off the part"`; unrelated to `copysay1` (the copy name `"The copy in row 2, column 2,"` is exact).

## Runs

All cargo and demo runs used `--release --offline` with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`, sequentially in the foreground, one heavy run at a time. Times from `date` (PST, 2026-12-19):

| Run | Start–End (PST) | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|---:|
| `cargo build -p solid -p solid-remote-client` (`reviewL`, trial) | 12:50:04–12:53:44 | 0 | — | — | — | 220 |
| `cargo build -p solid -p solid-remote-client` (`reviewLm`, `main`) | 12:54:09–12:58:25 | 0 | — | — | — | 256 |
| `probe_item1.py` (8 hidden windows: upper & lower, `main` & `trial`) | 13:02:13–13:02:48 | 0 | 12 stages, 6 files | 0 | 0 | 35 |
| `probe_item2.py` (36 hidden windows: 9 paired docs, `main` & `trial`) | 13:08:00–13:10:27 | 0 | 47 stages, 35 files | 0 | 0 | 147 |
| `probe_item3.py` + `probe_item3_picks.py` + 3 follow-up window checks (notices, renames, picks, `owner_removed_n532`) | 13:12:28–13:29:53 | 0* | 14 notice docs, 6 picks, 1 owner pair | 0 | 0 | 795 |
| Take-out 1 (`patterns.rs` circular reverted → red) | 13:31:04–13:31:50 | 101 | 0 | 1 | 0 | 46 |
| Take-out 1 restored (`patterns.rs` → green) | 13:32:19–13:32:37 | 0 | 1 | 0 | 0 | 18 |
| Take-out 2A (`history.rs:264` → red) | 13:33:25–13:34:00 | 101 | 13 | 1 | 0 | 35 |
| Take-out 2B (`document.rs` `face_words` → red) | 13:34:54–13:35:30 | 101 | 3 | 11 | 0 | 36 |
| Seven app source guards (`seam`, `clocks`, `temp_places`, `sources`, `new_features`, `window`, `demo_lines`) | 13:37:27–13:38:59 | 0 | 44 | 0 | 0 | 92 |
| `tools/gate/demos.sh demos/v0.11.sh demos/v0.16.sh demos/v0.20.sh demos/v0.31.sh` | 13:39:24–13:41:14 | 0 | 4 | 0 | 0 | 110 |
| `cargo test -p solid-engine --no-fail-fast` | 13:41:46–13:51:44 | 0 | 480 | 0 | 0 | 598 |
| `cargo test -p solid -- patterns:: finish:: tree_menu::` | 13:52:21–14:08:53 | 0 | 195 | 0 | 0 | 992 |
| `cargo test -p solid -- combine::tests::... fields::tests::...` (4 modified app tests) | 14:09:16–14:09:27 | 0 | 4 | 0 | 0 | 10 |
| `cargo test -p solid-model --no-fail-fast` | 14:10:02–16:03:30 | 0 | 934 | 0 | 4 | 6,808 |

\* `probe_item3.py` and `probe_item3_picks.py` exited 1 on script-side test-harness mismatches (L-plate/diamond opening phrasing, status bar length summary, and rectangular Fit aspect ratio on `pick_pts_under_pat`); all underlying notices and all 6 selection picks were confirmed verbatim including the follow-up `pick_pts_under_pat5` and changelog window runs (exit 0).

## Probes not run and end state

- **Not run (assigned elsewhere or out of scope):** the whole `app` crate (`solid`) beyond the requested filters and guards; `tools/gate/volumes.sh`; the demo scripts other than `v0.11`, `v0.16`, `v0.20`, `v0.31`; the 4 `#[ignore]` measurements in `solid-model` (`measure_the_designers_new_features`, `measure_the_knobs_reversed_hole_to_next`, `where_the_time_goes`, `five_thousand_mapped_gauges`); older-version builds (`v0.34.5`) re-saving files; every holder subtype in hidden windows beyond Chamfer, Fillet, Shell, Sketch, and Hole.
- **Sandbox note:** standard sandbox blocked access to `../mp` (for cargo builds) and macOS HAL window sessions (for hidden windows); those commands ran outside the sandbox as permitted.
- **End state (16:04:08 PST):**
  - All `111` hidden windows launched during this review ended via `solid-remote <pid> quit` with `exit=0` and were confirmed absent by `pgrep -x solid` (`windows.log`). `pgrep -x solid` is empty.
  - Nothing was committed in either worktree. `reviewL` is at `910fc748` with `git status --short` empty; `reviewLm` is at `c4a55ca1` with `git status --short` empty.
