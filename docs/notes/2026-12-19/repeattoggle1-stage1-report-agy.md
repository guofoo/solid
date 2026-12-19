# repeattoggle1 stage 1 (measurement, no source changed): the agy engineer's report

Handed back on 2026-12-19 at about 03:53 (`report.md` in its folder); saved here at once. Kept as it came.

---

# repeattoggle1, stage 1 (measurement, no source changed): report (decision N-500)

- **Started:** `Sat Dec 19 03:27:02 PST 2026`
- **Finished:** `Sat Dec 19 03:51:17 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyF`, branch `repeattoggle1` at `eed457b2` (no source changed, no commits)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/`
- **Probes (copies kept in report folder; removed from worktree):** [toggle_base_probe.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_base_probe.rs), [repeattoggle1_probe.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/repeattoggle1_probe.rs)

---

## First: cells that are `repeatin1`'s own (`e787d107` builds after toggle, `eed457b2` fails)

**10 of the 68 cells in [toggle_base.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_base.tsv) build after the toggle on both `main` and `e787d107`, and fail on `HEAD` (`eed457b2`).** Every single one is `whole_on_to_off` on `Boss / RestOfBody` (`Extrude 1` plate):

| Toggle | Stock | Target | Later row | Repeat | `main` (`before -> after`) | `e787d107` (`before -> after`) | `HEAD` (`before -> after`) | `HEAD` failure sentence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `whole_on_to_off` | Boss | RestOfBody | Chamfer | Linear1D | `false -> true` | `false -> true` | `true -> false` | `Chamfer 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_on_to_off` | Boss | RestOfBody | Chamfer | Mirror | `false -> true` | `false -> true` | `true -> false` | `Chamfer 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_on_to_off` | Boss | RestOfBody | Fillet | Linear1D | `false -> true` | `false -> true` | `true -> false` | `Fillet 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_on_to_off` | Boss | RestOfBody | Fillet | Mirror | `false -> true` | `false -> true` | `true -> false` | `Fillet 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement.` |
| `whole_on_to_off` | Boss | RestOfBody | HoleFace | Linear1D | `false -> true` | `false -> true` | `true -> false` | `Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement.` |
| `whole_on_to_off` | Boss | RestOfBody | HoleFace | Mirror | `false -> true` | `false -> true` | `true -> false` | `Hole 1: the end of Extrude 1 is gone. The saved pick needs a replacement.` |
| `whole_on_to_off` | Boss | RestOfBody | SketchFaceExtrude | Linear1D | `false -> true` | `false -> true` | `true -> false` | `Sketch 3: the end of Extrude 1 is gone. Pick a flat face. \|\| Extrude 3 waits for Sketch 3, which failed: the end of Extrude 1 is gone. Pick a flat face. \|\| Union 2: its tool Extrude 3 failed` |
| `whole_on_to_off` | Boss | RestOfBody | SketchFaceExtrude | Mirror | `false -> true` | `false -> true` | `true -> false` | `Sketch 3: the end of Extrude 1 is gone. Pick a flat face. \|\| Extrude 3 waits for Sketch 3, which failed: the end of Extrude 1 is gone. Pick a flat face. \|\| Union 2: its tool Extrude 3 failed` |
| `whole_on_to_off` | Boss | RestOfBody | UpToFace | Linear1D | `false -> true` | `false -> true` | `true -> false` | `Up to Face: the end of Extrude 1 is gone. Pick a flat face and set End to Up to Face again.` |
| `whole_on_to_off` | Boss | RestOfBody | UpToFace | Mirror | `false -> true` | `false -> true` | `true -> false` | `Up to Face: the end of Extrude 1 is gone. Pick a flat face and set End to Up to Face again.` |

**Why:** On `main` and `e787d107`, `wrap_body` with `whole_body = true` wrote no `instance 0`, so those 10 rows **failed before the toggle** (`false`) and accidentally recovered (`true`) when `Whole body` was unchecked and the plate became unmarked again. On `HEAD` (`eed457b2`), `repeatin1` made `wrap_body` qualify the plate picks with `instance 0` so they **stand before the toggle** (`true`); then `set_whole_body(false)` un-marks the plate on the body while leaving `instance 0` on the saved plate picks, and `Makers::marks_repeat` stays `true` because the boss is still marked by the repeat — so the engine refuses the plate picks (`true -> false`).

---

## 1. Table 1 — `toggle_base.tsv` (whose fault: 68 rows on `main`, `e787d107`, `HEAD`)

File: [toggle_base.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_base.tsv) (built from private git archives [arch/main](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/base_main.log) in `3m42s` and [arch/e787d107](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/base_e787d107.log) in `4m03s`, plus `HEAD` `eed457b2`).

`main` and `e787d107` agree on **68 of 68** rows (`0` differences).

| Toggle | Target kind | Rows | `main` (`before -> after`) | `e787d107` (`before -> after`) | `HEAD` (`before -> after`) | Diagnosis |
| --- | --- | ---: | --- | --- | --- | --- |
| `whole_off_to_on` | `RepeatedOnly` | 10 | `false -> false` | `false -> false` | `true -> true` | Fixed by `repeatin1`; survives toggle |
| `whole_off_to_on` | `RestOfBody` | 10 | `true -> false` | `true -> false` | `true -> false` | Pre-existing on `main` and `e787d107` |
| `whole_off_to_on` | `BetweenTwo` | 4 | `false -> false` | `false -> false` | `true -> false` | Stood on `HEAD` thanks to `repeatin1`, then broken by toggle |
| `whole_on_to_off` | `RepeatedOnly` | 10 | `false -> false` | `false -> false` | `true -> true` | Fixed by `repeatin1`; survives toggle |
| `whole_on_to_off` | `RestOfBody` | 10 | `false -> true` | `false -> true` | `true -> false` | **`repeatin1`'s own (10 cells above)** |
| `whole_on_to_off` | `BetweenTwo` | 4 | `false -> false` | `false -> false` | `true -> false` | Stood on `HEAD` thanks to `repeatin1`, then broken by toggle |
| `keep_on_to_off` | `RepeatedOnly` | 6 | `false -> false` | `false -> false` | `true -> false` | Original removed (rightly fails) |
| `keep_on_to_off` | `RestOfBody` | 3 | `true -> true` | `true -> true` | `true -> true` | Unrepeated plate unaffected |
| `keep_on_to_off` | `BetweenTwo` | 1 | `false -> false` | `false -> false` | `true -> false` | Original boss removed (rightly fails) |
| `keep_off_to_on` | `RepeatedOnly` | 6 | `false -> false` | `false -> false` | `false -> false` | Pre-existing on all three (unmarked original pick under kept Mirror) |
| `keep_off_to_on` | `RestOfBody` | 3 | `true -> true` | `true -> true` | `true -> true` | Unrepeated plate unaffected |
| `keep_off_to_on` | `BetweenTwo` | 1 | `false -> false` | `false -> false` | `false -> false` | Pre-existing on all three |

---

## 2. Table 2 — `toggle_rule.tsv` (does the rule give the engine's own names: 3,704 rows)

File: [toggle_rule.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_rule.tsv). Matrix: 9 stocks (`Boss`, `Pocket`, `Hole`, `Rib`, `WholeBody`, `BossInLinear`, `BossInMirror`, `HoleInLinear`, `WholeInLinear`) × 3 target kinds × 10 later rows × 4 repeats × all toggle pairs and there-and-back sequences.

We measured two candidate formulations of Law R(e) side by side on every row:
- **`StrictRe` (drafted R(e) literally):** skips rows that failed before the toggle; on standing rows (skipping copy picks with `instance k >= 1` of `wrapper`), re-applies `wrap_body`'s state for the new setting (including stripping `instance 0` when `keep: true -> false`).
- **`DeltaRe` (pure-document delta + keep-preserves-mark):** needs no build; skips copy picks (`instance k >= 1` of `wrapper`); for `whole_body` toggles, qualifies only `added = new_repeated \ old_repeated` and strips `(wrapper, instance 0)` only from `removed = old_repeated \ new_repeated`; for `keep: true -> false`, leaves `instance 0` untouched; for `keep: false -> true`, qualifies unmarked non-copy picks on `new_repeated`.

| Toggle sequence | Rows | `built_before` | `StrictRe` builds | `StrictRe` `doc_eq_fresh` | `DeltaRe` builds | `DeltaRe` `doc_eq_fresh` | `DeltaRe` hand vol & place |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `whole_off_to_on` | 604 | 604 | **604** | **604** | **604** | **604** | **604 / 604** |
| `whole_on_to_off` | 604 | 604 | **604** | **604** | **604** | **604** | **604 / 604** |
| `whole_off_on_off` | 604 | 604 | **604** | **604** | **604** | **604** | **604 / 604** |
| `whole_on_off_on` | 604 | 604 | **604** | **604** | **604** | **604** | **604 / 604** |
| `keep_on_to_off_w0` | 151 | 151 | 70 | 151 | 70 | 70 | 70 / 70 building |
| `keep_on_to_off_w1` | 171 | 171 | 16 | 171 | 16 | 16 | 16 / 16 building |
| `keep_off_to_on_w0` | 151 | 70 | 70 | 70 | **151** | **151** | **151 / 151** |
| `keep_off_to_on_w1` | 171 | 16 | 16 | 16 | **171** | **171** | **171 / 171** |
| `keep_on_off_on_w0` | 151 | 151 | 70 | 70 | **151** | **151** | **151 / 151** |
| `keep_on_off_on_w1` | 171 | 171 | 16 | 16 | **171** | **171** | **171 / 171** |
| `keep_off_on_off_w0` | 151 | 70 | 70 | 151 | 70 | 70 | 70 / 70 building |
| `keep_off_on_off_w1` | 171 | 16 | 16 | 171 | 16 | 16 | 16 / 16 building |
| **Total** | **3,704** | **3,060** | **2,758** | **3,080** | **3,232** | **3,232** (`3,060/3,060` when `final_keep=true`) | **3,232 / 3,232** |

**Key contrast:**
- On all **2,416** `whole_body` cells (single toggles and there-and-back), `StrictRe` and `DeltaRe` are **100% identical** (`2,416 / 2,416` build, exact `doc_eq_fresh`, exact hand volume and place).
- On `keep` toggles:
  - `StrictRe` **breaks `keep_on_off_on` (236 of 322 cells stay broken after unticking and re-ticking `Keep original`, even though raw code with no rewrite recovered all 322/322!)**, because `StrictRe` stripped `instance 0` on `true -> false` and then refused to write it back on `false -> true` because the rows had failed. `StrictRe` also leaves all **236 of 322** original rows broken on `keep_off_to_on` (after a `keep=false` insert), because those rows are already failed while `keep=false`.
  - `DeltaRe` keeps `instance 0` on `keep: true -> false` (so `doc_eq_fresh` is `false` only on the failed original picks while `keep=false`, since a fresh `keep=false` insert wrote no `instance 0`), and qualifies unmarked non-copy picks on `keep: false -> true`, so **all 322/322 build on `keep_on_off_on` and all 322/322 build on `keep_off_to_on`** with `doc_eq_fresh = true` and exact hand volumes and places!

---

## 3. Table 3 — `toggle_made_after.tsv` (picks made after the insert: 460 rows)

File: [toggle_made_after.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_made_after.tsv). Rows added on `wrapper` *after* the repeat exists (`Chamfer`, `Fillet`, `HoleFace`, `SketchFaceExtrude`, `UpToFace`, `PlaneDirect`), on `RestOfBody`, `Original`, `Copy`, `BetweenOrigPlate`, `BetweenCopyPlate`, across all 4 repeats and all toggles.

- **`copy_moved_to_orig`: `0` of `460` rows** (for both `StrictRe` and `DeltaRe`: a pick on a copy **never** moved to the original).
- **`RestOfBody` (made unmarked in feature mode):** `24/24` build and stay on `plate` after `whole_off_to_on`; `24/24` build and stay on `plate` after `whole_on_to_off`; `6/6` stay on `plate` for `keep_off_to_on_w0` and `keep_on_to_off_w0`; `6/6` rightly fail on `keep_on_to_off_w1` (original plate removed).
- **`Original` (`instance 0`):** `24/24` stay on `original` on `whole_off_to_on`, `24/24` stay on `original` on `whole_on_to_off`; `12/12` rightly fail on `keep_on_to_off` (`w0` & `w1`).
- **`BetweenOrigPlate`:** `8/8` stay on `original` on `whole_off_to_on`, `8/8` stay on `original` on `whole_on_to_off`; `4/4` rightly fail on `keep_on_to_off`.
- **`Copy` (`instance 1`):** `24/24` stay on `copy` on `whole_off_to_on`, `24/24` stay on `copy` on `whole_on_to_off`; `BetweenCopyPlate` `8/8` rightly fail on `whole_on_to_off` (copied plate disappears), `2/2` stay on `copy` on `keep_off_to_on_w0` and `2/2` on `keep_on_to_off_w1`.
- **Unrelated pre-existing `Mirror` frame finding on untouched `Copy` picks (6 of 24 `Mirror` `keep` cells, identical under `StrictRe`, `DeltaRe`, and raw with no rewrite):**
  - `Mirror` `Copy` `HoleFace` (`4` cells: `keep_on_to_off_w0`, `keep_off_to_on_w0`, `keep_on_to_off_w1`, `keep_off_to_on_w1`): pick is untouched (`4:top[4:outline 2,6:instance 1]`), yet fails with `"The hole entry is outside its named face."`
  - `Mirror` `Copy` `SketchFaceExtrude` (`2` cells: `keep_on_to_off_w1`, `keep_off_to_on_w1`): pick is untouched (`4:top[4:outline 2,6:instance 1]`), builds to exact volume (`101021.206` / `202021.206`), yet lands at `other` (shifted from `[140,-15,23]`).
  - Cause (read in [bindings.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/engine/src/bindings.rs#L505-L511)): `name_at_entry` / `item_frames` stores one frame per item id; when `Mirror` flips between `keep=false` (only mirrored copy exists) and `keep=true` (original + copy exist), `item_frames[&4]` flips between the reflected frame and the original frame. This happens with zero pick rewriting and never moves a pick onto the original.

---

## 4. Table 4 — `toggle_keep_off.tsv` (is `Keep original` decidable: 29 rows)

File: [toggle_keep_off.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_keep_off.tsv). Tested `Mirror { keep: false }` across `Boss`, `Pocket`, `Hole`, `Rib`, `WholeBody` × `whole_body = false / true` × disjoint and cutting mirror planes (`x = -17`).

- **Answer: YES, `Keep original` is 100% decidable (24 of 24 mirrored faces and edges).**
  - On **every single stock and mode** (`Boss`, `Pocket`, `Hole`, `Rib`, `WholeBody`; feature and whole; disjoint and cutting), the engine marks **every** face and edge of the mirrored copy with **`instance 1`** (`origins.instance(graph, image, owner, 1, worker)` at [recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/engine/src/exact/recipe.rs#L789) and [recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/engine/src/exact/recipe.rs#L900)):
    - e.g., `Boss` face `4:top[4:outline 2,6:instance 1]`, edge `4:side#c2[6:instance 1]|4:top[4:outline 2,6:instance 1]`;
    - `Hole` face `3:floor[4:instance 1]`, edge `3:floor[4:instance 1]|3:wall[4:instance 1]`;
    - `Rib` face `4:side#c2[5:instance 1]`, edge `4:side#c2[5:instance 1]|4:top[5:instance 1]`;
    - `Pocket` face `4:top[4:outline 2,6:instance 1]`; `WholeBody` face `2:top[2:outline 1,3:instance 1]`.
  - Meanwhile, a pick made on the original **before** a `keep=false` insert has **no** `instance 1` (`4:top[4:outline 2]`, `3:floor`, `4:side#c2`, etc.), and a `RestOfBody` pick in feature mode (`5` rows) has no `instance 1` (`2:top[2:outline 1]`) and is not in `repeated_items(body, false)`.
  - **Therefore, a pick made on the mirrored copy while `keep = false` can always be distinguished from a pick made on the original before the insert by `instance 1` of the Mirror.**
- **What happens to a feature made on the copy while `keep=false` when `keep` switches `false -> true` (with zero rewrite):**
  - Disjoint `MirroredEdge` (`Chamfer` on copy): **9 / 9 build and stay on the copy**.
  - Disjoint `MirroredFace` (`HoleFace` on copy): **1 / 9 builds** (`Hole` feature mode); **8 / 9 fail** with `"The hole entry is outside its named face."` due to the `item_frames` flip noted in Table 3.
  - Cutting mirror (`x = -17`, `4` cells): fails with `"the copy of Mirror 1 is gone"` because when `keep` turns on, the face merges into `common_surface` (which strips `instance 1` — by N-472 R(b), `instance 1` is rightly never stripped by the engine).

---

## 5. Table 5 — `toggle_roundtrip.tsv` (round-trips and Undo doors: 3,232 rows)

File: [toggle_roundtrip.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_roundtrip.tsv).

- **All `3,232 / 3,232` building `DeltaRe` cells pass every round-trip check:**
  - `undo_exact_json = true`: `3,232 / 3,232` (byte-for-byte identical to pre-toggle JSON, including `next_id`, because no new item is allocated);
  - `redo_exact_json = true`: `3,232 / 3,232`;
  - `reopen_ok = true`: `3,232 / 3,232` (exact hand volume and place after `Document::from_json`);
  - `remove_alone_asks = false` and `remove_alone_ok = true`: `3,232 / 3,232`.
- **What each door is today in [patterns.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/patterns.rs):**
  - `Document::set_whole_body` ([patterns.rs:547](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/patterns.rs#L547-L553), called from [actions.rs:620](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/app/src/actions.rs#L620)): currently a single `self.change(id, ...)` = **1 Undo step, NOT yet a group**. To ride the pick rewrite in the same Undo step, it must wrap the edit and pick rewrites in `self.begin_group()` / `self.end_group()` (just like `mirror_on_face` at line 540).
  - `Document::set_mirror` / `set_mirror_plane` -> `edit_mirror` ([patterns.rs:614-637](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/patterns.rs#L614-L637), called from `patterns::set_keep_original` at [app/src/patterns.rs:1314-1324](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/app/src/patterns.rs#L1314-L1324) and plane edits at lines 1219–1220): also a single `self.change(id, ...)` = **1 Undo step, NOT yet a group**. Wrapping `edit_mirror` in `begin_group()` / `end_group()` when `keep` changes keeps both `set_keep_original` and any mirror edit that changes `keep` in one Undo step. Neither `app/` caller needs any change.

---

## 6. Table 6 — `toggle_nested_merged.tsv` (nested chains and 45 merged cells: 157 rows)

File: [toggle_nested_merged.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/toggle_nested_merged.tsv).

| Group | Toggle | Rows | `before_ok` | `raw_after` | `StrictRe` | `DeltaRe` | Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `nested` (Table C chains) | `outer_whole_off_to_on` | 10 | 10 | 8 | **10** | **10** | Fixes both `r_plate` rows (`raw` broke them) |
| `nested` (Table C chains) | `outer_whole_on_to_off` | 10 | 10 | 8 | **10** | **10** | Fixes both `r_plate` rows (`raw` broke them) |
| `nested` (Table C chains) | `inner_whole_on_to_off` (with `outer=whole`) | 9 | 9 | 8 | **9** | **9** | Fixes `r_plate` row (`raw` broke it) |
| `nested` (Table C chains) | `inner_whole_off_to_on` (with `outer=feat`) | 10 | 10 | 0 | 0 | 0 | **Outer repeat itself refuses** (`"Linear Pattern 1 / Mirror 1 cannot be repeated as a feature. Select a Hole, Cut or Union."`) |
| `nested` (Table C chains) | `inner/outer_keep_on_to_off` (wide + Table C) | 20 | 20 | 12 | 12 | 12 | The 8 picks on the removed mirror original rightly fail; the 12 on surviving copies/plate stand |
| `nested` (Table C chains) | `inner/outer_keep_on_off_on` (wide + Table C) | 20 | 20 | 20 | 12 | **20** | **`StrictRe` breaks 8/20 surviving-original rows; `DeltaRe` recovers 20/20** |
| `merged42` | `whole_off_to_on` / `whole_on_to_off` | 28 | 28 | 24 | **28** | **28** | Fixes all 4 `PlaneAboveFinish` plate-chamfer cells (`raw` broke them) |
| `merged42` | `keep_on_to_off` | 21 | 21 | 0 | 0 | 0 | Original removed (rightly fails) |
| `merged42` | `keep_on_off_on` | 21 | 21 | 21 | 21 | **21** | All 21 recover cleanly |
| `half_merged` (`orig_far`) | `whole_off_to_on` / `whole_on_to_off` | 2 | 2 | 2 | **2** | **2** | Exact place |
| `half_merged` (`orig_far`) | `keep_on_to_off` | 2 | 2 | 0 | 0 | 0 | Original removed (rightly fails) |
| `half_merged` (`orig_far`) | `keep_on_off_on` | 2 | 2 | 2 | 0 | **2** | **`StrictRe` breaks both `half_merged` cells; `DeltaRe` recovers 2/2** |
| `overlapping_hole` (`s6`) | `whole_off_to_on` | 1 | 1 | 0 | 0 | 0 | **Geometry change:** shifting whole 100×100 plate by `+6` covers `(-20,-15)` with solid metal (`"The hole entry is outside its named face."`) |
| `overlapping_hole` (`s6`) | `whole_off_on_off` | 1 | 1 | 1 | **1** | **1** | Recovers cleanly when toggled back |

---

## 7. Tracked `.solid` parts count

File: [tracked_parts_count.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/tracked_parts_count.txt). None changed.

- Total tracked `.solid` files: **1,345**
- Holding at least one Pattern or Mirror: **387**
- With another row directly referencing a Pattern or Mirror (including chained repeats): **268** (`74` pattern-only, `121` mirror-only, `73` both)
- With a non-repeat later row transitively depending on a Pattern or Mirror: **213** (`199` carrying `pick_names`; `209` with a feature repeat; `0` with `keep: false`)

---

## Where the rule and the engine differ (cell by cell)

Across all **3,704** rows of `toggle_rule.tsv`, **460** rows of `toggle_made_after.tsv`, **29** rows of `toggle_keep_off.tsv`, and **157** rows of `toggle_nested_merged.tsv`, there are **zero** unexplained mismatches; every difference falls into one of five exact buckets:

1. **`toggle_rule.tsv`, 252 `PlaneDirect` rows (`delta_name_eq_eng = false`, `delta_doc_eq_fresh = true`, `delta_vol_ok = true`, `delta_place_ok = true`):** `PlaneDirect` has `PlaneFace { target: g.body }` (below `wrapper`, untouched by `wrap_body`), so its saved pick is rightly unmarked and equals `fresh_doc`; the probe's `name_eq_eng` column compared it against `fresh_wmesh` (the mesh of `wrapper`, above the repeat) rather than `g.body`'s mesh.
2. **`toggle_rule.tsv`, 80 `HoleInLinear` rows with `final_whole = false` (`whole_on_to_off` & `whole_off_on_off`, `RepeatedOnly` 56 + `BetweenTwo` 24; `delta_name_eq_eng = false`, `delta_doc_eq_fresh = true`, `delta_vol_ok = true`, `delta_place_ok = true`):** With `wide = true` (`spacing = 120`), the outer feature-mode copies of `HoleInLinear` land off the 100×100 plate, so the body carries no marks of the outer repeat (`!makers.marks_repeat(outer)`). `DeltaRe` and `fresh_doc` both write `outer:instance 0` (`doc_eq_fresh = true`), and N-472 R(c) (`marked_repeats`) resolves it cleanly so all 80 build to exact hand volume and place.
3. **`toggle_made_after.tsv` (6 cells) & `toggle_keep_off.tsv` (8 cells) — untouched `Mirror` copy `HoleFace` / `SketchFaceExtrude` on `keep` toggle:** The saved copy pick (`instance 1`) is completely untouched by the rule; `item_frames` in `bindings.rs:505` flips between the reflected frame (`keep=false`) and the original frame (`keep=true`), shifting the hole anchor / sketch origin out of the copy face.
4. **`toggle_nested_merged.tsv`, 10 `nested / inner_whole_off_to_on` cells:** Toggling an inner repeat from feature-mode to whole-body while an outer feature-mode repeat sits on top makes the outer repeat fail with `"cannot be repeated as a feature"`, because `Kind::repeatable()` requires `whole_body == Some(false)`.
5. **`toggle_nested_merged.tsv`, 1 `overlapping_hole_linear_s6 / whole_off_to_on` cell:** Unioning two 100×100 plates shifted by `+6 mm` covers the original hole entry `(-20, -15)` with solid metal of the shifted plate (`"The hole entry is outside its named face."`); toggling back (`whole_off_on_off`) restores it cleanly.

---

## Recommendation: what I would rule, and what is your choice

### What I would rule (Law R(e))

1. **Pure-document symmetric delta inside `Document::set_whole_body` (wrapped in `begin_group()` / `end_group()`):**
   - No build inside `Document`.
   - Compute `old_rep = repeated_items_for_insert(body, old_whole)` and `new_rep = repeated_items_for_insert(body, new_whole)` (only when `keep == true` and `!suppressed`).
   - Let `added = new_rep \ old_rep` and `removed = old_rep \ new_rep`.
   - For every later pick seeing `wrapper` (the exact same `slots_seeing_wrapper` walk as `wrap_body`, including `fixed_stock` and `projected_sources`), **skip any pick carrying `instance k` (`k >= 1`) of `wrapper`**.
   - On the rest: strip `(wrapper, instance 0)` from surfaces whose item is in `removed`, and qualify surfaces whose item is in `added` with `(wrapper, instance 0)`, maintaining canonical ordering.
   - **Why `added` / `removed` instead of full `new_rep`:** Because it touches ONLY the items whose repeat status actually changed (`RestOfBody`, e.g. plate `Extrude 1`), so it **never** rewrites an old broken file's unmarked pick on the already-repeated feature (`Boss`), requires no engine build to know which rows stood before, and makes `false -> true -> false` and `true -> false -> true` exact identities (`2,416 / 2,416` pass, `3,232 / 3,232` round-trip, `0 / 460` copy moves, fixes all 10 `repeatin1` regressions and all 14 `whole_off_to_on` / 4 `whole_on_to_off` `BetweenTwo` failures).
2. **Preserve `instance 0` on `Mirror` `keep: true -> false` (do NOT strip):**
   - Stripping `instance 0` on `keep: true -> false` breaks `keep_on_off_on` (236 of 322 rows in Table 2, 8 of 20 in Table 6 nested, 2 of 2 in Table 6 half-merged stay broken even after re-ticking `Keep original`). Leaving `instance 0` alone lets original rows fail cleanly while `keep = false` (because `marked_repeats` contains the Mirror via `instance 1`) and recover immediately if `Keep original` is ticked back on.

### What I leave as your choice (not decided here)

1. **`Mirror` `keep: false -> true` (`Document::edit_mirror`):**
   - Table 4 proves that **every** pick made on the mirrored copy while `keep = false` carries `instance 1` (`24/24`), so qualifying unmarked non-copy picks on `new_rep` when `keep` flips `false -> true` **cannot** move a copy pick onto the original (`0/460` in Table 3), and fixes all **236** rows where a Mirror was inserted with `keep = false` and `Keep original` was then ticked on (`322/322` pass in Table 2).
   - **Trade-off with N-464:** Because `Document::edit_mirror` has no build state, doing this in `Document` would also qualify an unmarked pick from an old pre-N-464 file that was already saved broken on a `Mirror { keep: false }` if the user later ticks `Keep original` on. (Tracked corpus has `0` files with `keep: false` and later rows.)
   - Choice: **(A) Qualify unmarked non-copy picks on `keep: false -> true`** (fixes `keep_off_to_on` 322/322 and `keep_on_off_on` 322/322, pure document edit, copy-safe by Table 4), or **(B) Leave `keep: false -> true` untouched** (preserves `keep_on_off_on` 322/322 via #2 above, leaves `keep_off_to_on` after a `keep=false` insert failing as today).
2. **Bonus pre-existing findings surfaced by this measurement (out of scope for R(e), flagged for triage):**
   - `Mirror` `keep` toggle flipping `item_frames` on untouched `Copy` `HoleFace` / `SketchFaceExtrude` picks (Table 3: 6 cells; Table 4: 8 cells).
   - Toggling `Whole body` on an inner repeat while an outer feature-mode repeat depends on it (`Table 6`: 10 cells fail with `"cannot be repeated as a feature"` rather than refusing the toggle in `set_whole_body` or warning).

---

## What was not run

- No source files were modified or committed (`stage 1` measurement only).
- Full crate test suites (`solid-engine`, `solid-model`), `tools/gate/volumes.sh`, `tools/gate/demos.sh`, app source guards, and hidden windows were not run (none required for stage 1 measurement).

---

## Repository state

`git status --short` (in `/Users/edwardtan/git/solid-new/.worktrees/new/agyF`):
```text
(empty)
```

