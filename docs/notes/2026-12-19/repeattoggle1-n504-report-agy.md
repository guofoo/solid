# repeattoggle1: the two items of review CG (N-504): the agy engineer's report

Handed back on 2026-12-19 at 08:00; saved here at once. Kept as it came (`report3.md` in its folder).

---

# repeattoggle1 — Review CG follow-up (decision N-504): hand-back report

- **Started:** `Sat Dec 19 07:37:39 PST 2026`
- **Finished:** `Sat Dec 19 07:59:07 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyF`, branch `repeattoggle1` (above `eed457b2`; prior stage 2 report handed back in [report2.md](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/report2.md))
- **Final head:** `21b741ee` (2 commits above `fab7bfe3`; 5 commits above `eed457b2`)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/`

---

## 1. New permanent tests: split-edge `ends` and split-face `piece_beside`

Commit `cff8ffa9` adds two permanent tests to [repeatin1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/tests/repeatin1.rs#L1534-L1991). No source files under `crates/engine/`, `crates/model/src/`, `app/`, or `vendor/` were changed.

### 1a. Split-edge `ends` (`split_edge_ends_qualified_on_insert`, [repeatin1.rs:1539-1767](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/tests/repeatin1.rs#L1539-L1767))

- **Geometry & hand figures:** `100 × 100 × 10` plate (`100_000 mm³`) with a `12 × 16 × 6` front notch centered at `(0, -50, 10)` (`12 × 8 × 6 = 576 mm³` removed -> `99_424 mm³`), splitting the front-top edge (`y = -50, z = 10`) into two collinear `44 mm` pieces: left (`x ∈ [-50, -6]`, midpoint `[-28, -50, 10]`) and right (`x ∈ [6, 50]`, midpoint `[28, -50, 10]`). A `0.5 mm` Chamfer on one piece removes `0.5 × 0.5² × 44 = 5.5 mm³` -> `99_418.5 mm³` before insert.
- **Matrix (16 cells):** `2` pieces (`left`, `right`) × `2` modes (`whole_body = true`, `whole_body = false`) × `4` repeats (`Linear1D`, `Linear2D`, `Circular`, `Mirror`):
  - Whole-body `Linear1D`, `Circular`, `Mirror`: `2 × 99_424 - 5.5 = 198_842.5 mm³`.
  - Whole-body `Linear2D`: `4 × 99_424 - 5.5 = 397_690.5 mm³`.
  - Feature-mode `Linear1D` (`Axis::Y, 100`), `Circular` (`90°`), `Mirror` (`Plane3::Xz`): repeats only the notch (which appears **only** in `pick.ends`, not in `pick.faces`), giving `100_000 - 2 × 576 - 5.5 = 98_842.5 mm³`.
  - Feature-mode `Linear2D` (`Axis::X ±16` away from the chamfered piece, `Axis::Y 50`): `100_000 - 2 × 576 - 2 × 1_152 - 5.5 = 96_538.5 mm³`.
- **Assertions per cell:** `pick.ends.len() == 2` with non-empty end faces before insert; built body has 0 row failures, matches the closed-form hand volume, has exactly 1 `"blend"` face whose midpoint sits on the chosen piece (`x ∈ [-50, -6]` or `[6, 50]`), has a `"blend"` face at `[x, -49.75, 9.75]` and none at `[-x, -49.75, 9.75]`; Undo (1 step, restores pre-insert document & `99_418.5`), Redo, Save+Reopen, and Delete-alone (asks nothing, restores `99_418.5` + chosen side); and `written.faces == eng.faces`, `written.ends == eng.ends`, `written.piece_beside == eng.piece_beside`.

### 1b. Split-face `piece_beside` (`split_face_piece_beside_reindexed_on_insert`, [repeatin1.rs:1792-1991](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/tests/repeatin1.rs#L1792-L1991))

A real document **does** reach `piece_beside` re-indexing — both in `PickName::qualify_for_inserted_repeat` (`crates/engine/src/names.rs:368-370`) and in `strip_original_for_repeat` (`crates/model/src/document/history.rs:714-716`):

- **Why it happens:** `SurfaceName` orders lexicographically by `(item, role, curve, parents)`. When two distinct border surfaces `u < v` of the same split face share `(item, role, curve)` with `u.parents` a strict prefix of `v.parents`, appending `(R2, "instance 0")` (where `R2` is newer and thus has a larger `item` id than the extra parent in `v.parents`) flips `u < v` to `v' < u'`: `[outline, R1 inst 1, R2 inst 0] < [outline, R2 inst 0]`.
- **Real document construction (4 cells across `Linear1D`, `Linear2D`, `Circular`, `Mirror`):**
  1. `100 × 100 × 10` plate with two `2 mm`-deep bottom cuts (`y ∈ [-10, 20]` full width, and `x ∈ [-50, -20], y ∈ [-50, -10]`), leaving a full-width northern bottom strip and a partial-width southern bottom strip (`91_600 mm³`).
  2. Whole-body touching `Linear Pattern` `R1` (`Axis::X, 100, count 2`): the northern `Extrude 1 bottom` merges across both instances (`u`, `parents = [outline]`), while the southern `Extrude 1 bottom` on copy 1 stays separate (`v`, `parents = [outline, R1 inst 1]`), with `u < v`.
  3. A `5 × 10 × 10` vertical slot on `x = 150, y ∈ [-35, -25]` (`182_700 mm³`) splits `x = 150` (`Extrude 1 side`, `R1 inst 1`) into Piece A (`y ∈ [-25, 50]`, bordering unique `u` [`uses = 1`] and shared `v` [`uses = 2`]) and Piece B (`y ∈ [-50, -35]`, bordering `v` only). Because `"bottom" < "side" < "top"`, `exact.rs` selects `u` as `piece_beside = Some(0)`.
  4. A `Ø3 × 4` Hole on Piece A (`182_700 - 9π mm³`) is then wrapped by an outer whole-body repeat `R2` (`Linear1D`, `Linear2D`, `Circular`, `Mirror`). Sorting `ends[0]` swaps `u'` from index `0` to index `1` (`v'` moves to index `0`).
- **Assertions per cell:** `piece_beside` shifts from `Some(0)` to `Some(1)` and matches `eng.piece_beside`; `written.ends[0][1]` still has `slots().is_empty()` (the merged bottom `u'`, not `copy 1` `v'`); `doc.pick_description_on_face(written, [1, 0, 0])` does not drift onto `"copy 1"`; full `verify_round_trip` (hand volumes `2 × 182_700 - 9π` or `4 × 182_700 - 9π`, hole floor at `x = 146`, Undo, Redo, Reopen, Delete-alone); and toggling `Whole body` off on `R2` (`strip_original_for_repeat`) shifts `piece_beside` back to `Some(0)`.

---

## 2. Take-outs (each failing on content, then restored)

1. **Take-out 1 — `ends` skipped in `PickName::qualify_for_inserted_repeat`** ([names.rs:351-373](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/engine/src/names.rs#L351-L373) wrapped in `if false`; log [n504_takeout_ends.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/n504_takeout_ends.log)):
   ```text
   thread 'split_edge_ends_qualified_on_insert' (305142398) panicked at crates/model/tests/repeatin1.rs:135:9:
   split/left/Linear1D/whole=true after: row 6 failed: Some("Chamfer 1: Extrude 1 edge (Line 1 / end) has changed its ends. The saved pick needs a replacement.")
   ```
2. **Take-out 2 — `piece_beside` re-indexing skipped in `PickName::qualify_for_inserted_repeat`** ([names.rs:368-370](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/engine/src/names.rs#L368-L370) replaced with `let _ = beside;`; log [n504_takeout_beside.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/n504_takeout_beside.log)):
   ```text
   thread 'split_face_piece_beside_reindexed_on_insert' (305150935) panicked at crates/model/tests/repeatin1.rs:1938:9:
   assertion `left != right` failed: piece_beside/Linear1D: expected piece_beside index to shift when border reordered (0 -> 0)
     left: 0
    right: 0
   ```
3. **Take-out 3 — `piece_beside` re-indexing skipped in `strip_original_for_repeat`** ([history.rs:714-716](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/history.rs#L714-L716) replaced with `let _ = beside;`; log [n504_takeout_beside_strip.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/n504_takeout_beside_strip.log)):
   ```text
   thread 'split_face_piece_beside_reindexed_on_insert' (305161243) panicked at crates/model/tests/repeatin1.rs:1979:9:
   assertion `left == right` failed: piece_beside/Linear1D: toggling Whole body off must shift piece_beside back to 0
     left: Some(1)
    right: Some(0)
   ```

All three take-outs were restored immediately via `git checkout -- <file>`.

---

## 3. Changelog changes (`21b741ee`, [CHANGELOG.md:486-507](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/CHANGELOG.md#L486-L507))

- **Heading:** added `N-504`.
- **Undo sentence (what a person sees, without overclaiming internal id-counter reset):**
  - *Before:* `including when every instance of the pattern or mirror merges into one face or one overlapping blind-hole floor. Undo restores the document as it was before the insert, Redo brings it back, and removing the pattern or mirror alone leaves the earlier features intact on the original.`
  - *After:* `including on one piece of a split edge or face, and when every instance of the pattern or mirror merges into one face or one overlapping blind-hole floor. Undo puts every feature and pick back to where it was before the insert, Redo brings the repeat back, and removing the pattern or mirror alone leaves the earlier features standing on the original.`
- **Keep original sentences (what a person now meets under Law R(e), without overstating already-failed rows as broken by ticking):**
  - *Before:* `Unticking Keep original on a Mirror preserves those original marks so rows on the original fail while it is absent and recover cleanly when Keep original is ticked back on; a Mirror inserted with Keep original off also recovers its original rows when Keep original is ticked on later.`
  - *After:* `Unticking Keep original on a Mirror keeps the original marks in place, so features on the original fail while the original is absent and build again when Keep original is ticked back on. A Mirror added with Keep original off likewise marks earlier features as belonging to the original, so they fail while the original is absent and build again if Keep original is ticked on later.`
- **Figures checked:** the old Whole body / Keep original counts (`14 of 24`, `7 of 10`) were already removed in `fab7bfe3`; the only remaining figure in the entry (`2 of 4 in a grid`) matches the `2×2` grid partial-merge cell in `repeatin1.rs`.

---

## 4. Final-head runs (`21b741ee`)

All runs exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one heavy run at a time.

| Command | Exit | Passed | Failed | Ignored | Test s | Wall s | Log |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-model --test repeatin1 --test removealone1 --test repeattoggle1 --no-fail-fast` | 0 | 14 (`removealone1` 5 + `repeatin1` 6 + `repeattoggle1` 3) | 0 | 0 | 155.34s (`10.53` + `80.35` + `64.46`) | 160s | [n504_final_model_tests.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/n504_final_model_tests.log) |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 77.84s | 95s | [n504_final_app_guards.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/n504_final_app_guards.log) |

**Not re-run on `21b741ee`:** the whole `solid-engine`, `solid-model`, `solid -- patterns::`, and `tools/gate/volumes.sh` suites (all ran green with zero failures on `fab7bfe3` as recorded in [report2.md](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/report2.md), and no library or app source changed between `fab7bfe3` and `21b741ee` — only `crates/model/tests/repeatin1.rs` and `CHANGELOG.md`).

---

## 5. Final repository state

`git log --oneline eed457b2..HEAD`:
```text
21b741ee (HEAD -> repeattoggle1) changelog: refine Undo and Keep original wording per Review CG (N-504)
cff8ffa9 tests: cover split-edge ends and split-face piece_beside re-indexing on repeat insert (N-504)
fab7bfe3 changelog: update repeatin1 entry for Whole body and Keep original (repeattoggle1, N-500, N-502)
d804620b tests: add repeattoggle1 matrix, keep=false e2/e3/e4, copy safety and update repeatin1 e3 case
77ffbcda model: rewrite whole_body reach delta in one Undo group and qualify keep=false Mirror insert (N-502 R(e))
```

`git status --short`:
```text
(empty)
```

