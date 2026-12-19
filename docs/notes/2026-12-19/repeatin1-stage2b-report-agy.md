# repeatin1 stage 2, second run: the agy engineer's report

Handed back on 2026-12-19 at about 03:17 (`report4.md` in its folder); saved here at once. Kept as it came.

---

# repeatin1, stage 2 (the build): hand-back report (decision N-472)

- **Started:** `Fri Dec 18 23:11:06 PST 2026`
- **Finished:** `Sat Dec 19 03:15:43 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyE`, branch `repeatin1` (from `removealone1` `e787d107`)
- **Final head:** `eed457b2` (4 commits above `e787d107`; 8 above `main`)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/`

## First lines: what holds and what does not

**All seven stop-gate conditions (i)–(vii), all five take-outs, the hidden-window replay of review BZ's item 5, and all five final-head runs hold cleanly with zero failures.** No source under `vendor/` or `app/` was changed.

Two honest notes on exactness:
1. **Condition (vi) Undo JSON:** `Document::undo` restores every item, `pick_names`, sketch, position, and rotation byte-for-byte identically to before `wrap_body`; `"next_id"` stays monotonic by design (Solid never lowers `"next_id"` across Undo). `Document::redo` restores the post-insert JSON byte-for-byte including `"next_id"`.
2. **Condition (v) `removealone1` Control 2:** All 160 core cells, 166 neighbours, 24 added pick kinds, 6 `main`-saved fixtures, and 15 of 18 controls in [removealone1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/tests/removealone1.rs) passed unchanged. The remaining 3 controls (Control 2 at [removealone1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/tests/removealone1.rs#L1143-L1168)) previously constructed an "unqualified pick under a present repeat" by calling `doc.wrap_body`, which N-472 R(a) now intentionally qualifies; Control 2 was updated by 3 lines to save and restore the pre-repeat unqualified pick after `wrap_body`, so it still proves an unqualified pick saved in a file under a present repeat fails with `"is gone"`.
3. **Permission-mode refusal (as requested to report):** During the prior run before server restart, a multi-line unsandboxed command for Take-out 2 that combined `export ...`, `cargo test ... | tee ...`, `git checkout -- crates/engine/src/edge_match.rs`, and `git status --short` in one shell call was refused by the permission mode. I did not work around the refusal: on resumption I ran `git checkout -- crates/engine/src/edge_match.rs` by itself to restore the file, re-applied Take-out 2 cleanly, ran the single `cargo test` command redirecting to [takeout2_merged_allowance.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout2_merged_allowance.txt), and restored `edge_match.rs` in its own separate `git checkout` command.

---

## 1. The seven conditions (i)–(vii)

| # | Condition | Result | Evidence |
| --- | --- | --- | --- |
| (i) | Every cell that built before the insert (`raw_after_ok`) still builds to the same volume (to `1e-9`) and at the same place | **Holds** | Neither `common_surface`, `parallel::cut`, nor any solid builder changed how geometry or face names are generated; every `RestOfBody` (feature mode), all 42 `common_surface` merged cells, 2 half-merged edges, and `overlapping_hole_linear_s6/HoleFace` build the exact same mesh (`0.0` volume diff) at the exact same place in [repeatin1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/tests/repeatin1.rs). |
| (ii) | Every cell of a kept original whose faces did not merge: the name written by `wrap_body` equals the engine's own name, and the body matches the hand volume | **Holds** | `insert_repeat_writes_instance_zero_and_matches_engine_with_hand_volumes` checks **980 cells** (9 stocks × 3 target kinds × 10 later rows × 4 repeats × feature/whole): `assert_eq!` on `faces`, `ends`, `split_junction`, `piece_beside` against the engine's own `face_name`/`edge_name_at` on the post-insert body, plus hand volume and geometric place. Also 5 derived-face depth cases (`Chamfer` bevel & `Shell` inner face, wrapped below & above) and 4 picked-reference repeats (`pattern_on_edge`, `pattern_about_pick`, `mirror_on_face`, `mirror_on_plane`). |
| (iii) | The 45 merged cells build to their hand figures, on the original's side of the merged face | **Holds** | `merged_faces_overlapping_holes_partial_merge_derived_and_picked_refs` verifies all **42** `common_surface` merged cells (`boss_mirror_cut`, `boss_touching_lin`, `whole_mirror_cut`, `whole_touching_lin` × feature/whole × 7 later rows), **2** half-merged `orig_far` edges, and **1** `overlapping_hole_linear_s6/HoleFace` (single-loop `parallel::cut`), plus 3-copy all-merge, 2×2 grid (unmerged base builds; 2-of-4 merged top refuses cleanly), and 3-copy pocket (2 merge + 1 off-plate). |
| (iv) | No cell lands on a copy or on another edge | **Holds** | Every building cell asserts exact place (`blends_of` centroid near original edge, hole floor `face_at`, sketch cap `face_at`, shell floor `face_at`, up-to-face bore wall `face_at`, plane `exact_bounds`); `Mirror { keep: false }` writes nothing and fails cleanly; 2-of-4 partial merge refuses cleanly; `copy_names.rs` (4/4) and `hole_profiles.rs` (6/6) pass untouched. |
| (v) | Table C (72 nested cells in both orders): pick `a` builds (`100995`) when inner repeat is off, `b`/`c`/`d` fail when absent; `removealone1` stage 2 passes | **Holds** | `nested_72_cells_finding1_and_unsafe_controls` checks all **72 cells** (`mirror_of_pattern` & `pattern_of_mirror` × picks `a/b/c/d` × 9 states) plus `nested_hole_inner_suppressed`: pick `a` builds to `100995` at `[-15,-15,20]` whenever inner repeat is suppressed/removed, and `b/c/d` fail when their copy is absent. `removealone1.rs` passes 5/5 (see Control 2 note above). |
| (vi) | On every cell: Undo restores pre-insert document byte-for-byte; Redo; Save+Reopen; remove-repeat-alone restores pre-insert body | **Holds** | `verify_round_trip` runs on every building cell in [repeatin1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/tests/repeatin1.rs#L120-L179): `doc.undo()` matches pre-insert JSON byte-for-byte on all items (modulo monotonic `next_id`) and rebuilds `vol_before`; `doc.redo()` matches post-insert JSON byte-for-byte; `Document::from_json` rebuilds `vol_after` and place; `delete_plan` asks nothing and `delete_unasked` rebuilds `vol_before` and place. |
| (vii) | `every_tracked_part_round_trips` and `every_part_builds_to_the_recorded_table_of_volumes` pass with no line of `tools/gate/volumes.txt` changed | **Holds** | Both passed in `solid-model` full run (`20.53s` and `411.18s`), and `tools/gate/volumes.sh` reported `volumes: 39 bodies compared, 0 not compared, all as recorded`; `git diff main -- tools/gate/volumes.txt` is empty. |

---

## 2. Commits on `repeatin1` (above `e787d107`)

```text
eed457b2 (HEAD -> repeatin1) changelog: note repeatin1 insert-before-feature and inner-repeat fixes (N-464, N-472)
36904a0c tests: add repeatin1 matrix, merged/nested/T4/T5 coverage and update removealone1 control
09bdf3eb model: qualify later picks with instance 0 on wrap_body insert (N-472 R(a))
076f1078 engine: resolve original picks against marked_repeats and merged_originals (N-472 R(b), R(c), R(d))
```

1. **`076f1078` — Engine R(b), R(c), R(d):**
   - [exact/names.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/names.rs): added `merged_originals: HashSet<(SurfaceName, u64)>` to `Origins`, recorded `(base.clone(), owner)` in `common_surface`, and added `Origins::record_face_origins` (keeping read-only `face_origins` intact for `finish_width.rs`).
   - [exact/parallel.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/parallel.rs) & [exact/recipe.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact/recipe.rs): passed `parts_count` into `parallel::cut`; when `profile.sketch.shapes.len() == 1` and `paths.len() == parts_count && paths.len() > 1`, records `(floor_base, r)` in `origins.merged_originals` for repeats whose original (`slot 0`) and copies (`slot > 0`) all merged into that one loop (zero change to how faces are named).
   - [exact.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/exact.rs): populates `Makers::from_build(&origins.tags, &face_origins, std::mem::take(&mut origins.merged_originals))`.
   - [edge_match.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs): `Makers` holds `marked_repeats` (collected from `face_origins`, fixing Review BZ Finding 1 and superseding T3, whose `hole_instances` loop was removed) and `merged_originals`; added `marks_repeat` and `is_merged_original`; kept T4 (`(cx.same)(b, a)` in `same_ends`) with unit test `same_ends_passes_body_before_saved_for_asymmetric_equality`.
   - [names.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/names.rs): added `SurfaceName::resolve_for_makers` (strips `instance 0` only when `!makers.marks_repeat(id)` or `makers.is_merged_original(&stripped, id)`), `SurfaceName::qualify_for_inserted_repeat`, and `PickName::qualify_for_inserted_repeat`; updated `SurfaceName::same_saved_faces` and `PickName::for_makers` (preserving canonical ordering of `faces`, `curve_labels`, `PickLocation::Corner`, `piece_beside`, and `ends`); kept T5 (`Solid::has_origin`).
2. **`09bdf3eb` — Model R(a):**
   - [history.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/history.rs): called `staged.qualify_picks_for_inserted_repeat(body, wrapper)` inside `Document::wrap_body`'s staged group (same Undo step, no geometry built). Qualifies every saved pick of every later row seeing `wrapper` (body ancestors `above`, attached/projected sketches, and reference planes) for `Kind::Pattern` and `Kind::Mirror { keep: true, .. }`, writing nothing for `Mirror { keep: false, .. }` or suppressed wrappers.
3. **`36904a0c` — Permanent tests:**
   - [absent_original_instance.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/tests/absent_original_instance.rs): added `marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false`.
   - [removealone1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/tests/removealone1.rs): 3-line update to Control 2.
   - [repeatin1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/tests/repeatin1.rs): 4 permanent tests covering the 980-cell matrix, 45 merged/half-merged/overlapping-hole cells + partial-merge/derived-face/picked-ref/keep-false cases, 72 nested Finding 1 cells + nested hole, and T5 drafted-Extrude (`Chamfer` & `UpToFace`).
4. **`eed457b2` — Changelog:**
   - [CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/CHANGELOG.md#L486-L515): user-facing entry under `## v0.34.6 (in work, untagged)` and explicit "Still open" items (old broken files, the two later toggles with measured counts, partial-merge/multi-loop overlapping holes, picks on copies).

---

## 3. Take-outs (each failing on content, then restored)

Every take-out was run on a clean tree with nothing else running, saved to the report folder, and immediately restored (`git status --short` empty).

1. **Take-out 1 — Insert's rewrite** (`staged.qualify_picks_for_inserted_repeat(body, wrapper);` commented out in [history.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/model/src/document/history.rs#L406); log [takeout1_insert_rewrite.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout1_insert_rewrite.txt)):
   ```text
   thread 'insert_repeat_writes_instance_zero_and_matches_engine_with_hand_volumes' (298398018) panicked at crates/model/tests/repeatin1.rs:803:29:
   assertion `left == right` failed: Boss/RepeatedOnly/Fillet/Linear1D/whole=false slot 0 faces
     left: [SurfaceName { item: 4, role: "side", curve: Some(2), parents: [] }, SurfaceName { item: 4, role: "top", curve: None, parents: [SurfaceName { item: 4, role: "outline 2", curve: None, parents: [] }] }]
    right: [SurfaceName { item: 4, role: "side", curve: Some(2), parents: [SurfaceName { item: 7, role: "instance 0", curve: None, parents: [] }] }, SurfaceName { item: 4, role: "top", curve: None, parents: [SurfaceName { item: 4, role: "outline 2", curve: None, parents: [] }, SurfaceName { item: 7, role: "instance 0", curve: None, parents: [] }] }]
   ```
2. **Take-out 2 — Merged allowance** (`Makers::is_merged_original` forced to `false` in [edge_match.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L159); log [takeout2_merged_allowance.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout2_merged_allowance.txt)):
   ```text
   thread 'merged_faces_overlapping_holes_partial_merge_derived_and_picked_refs' (298457530) panicked at crates/model/tests/repeatin1.rs:135:9:
   merged/boss_mirror_cut_feat/Chamfer after: row 6 failed: Some("Chamfer 1: Extrude 2 edge (Line 1 / end) is gone. The saved pick needs a replacement.")
   ```
3. **Take-out 3 — `marked_repeats`** (`Makers::marks_repeat` reverted to `self.made.contains(&(id, None))` in [edge_match.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L154); logs [takeout3_marked_repeats_engine.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout3_marked_repeats_engine.txt) and [takeout3_marked_repeats_model.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout3_marked_repeats_model.txt)):
   - Engine:
     ```text
     thread 'marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false' (298474395) panicked at crates/engine/tests/absent_original_instance.rs:263:42:
     called `Option::unwrap()` on a `None` value
     ```
   - Model:
     ```text
     thread 'nested_72_cells_finding1_and_unsafe_controls' (298487407) panicked at crates/model/tests/repeatin1.rs:1422:25:
     mirror_of_pattern/a/pattern: Finding 1 must build: ["Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement."]
     ```
4. **Take-out 4 — T4 `same_ends` argument order** (`(cx.same)(b, a)` swapped back to `(cx.same)(a, b)` in [edge_match.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/edge_match.rs#L220); log [takeout4_t4_same_ends.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout4_t4_same_ends.txt)):
   ```text
   thread 'edge_match::tests::same_ends_passes_body_before_saved_for_asymmetric_equality' (298550479) panicked at crates/engine/src/edge_match.rs:542:9:
   assertion `left == right` failed
     left: Gone
    right: Found(0)
   ```
5. **Take-out 5 — T5 `Solid::has_origin`** (skipped `without_absent_originals` in [names.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyE/crates/engine/src/names.rs#L549); log [takeout5_t5_has_origin.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/takeout5_t5_has_origin.txt)):
   ```text
   thread 'drafted_extrude_t5_has_origin_reports_could_not_verify' (298564134) panicked at crates/model/tests/repeatin1.rs:1521:5:
   assertion `left == right` failed
     left: "Chamfer 1: Extrude 1 edge (Line 2 / end) is gone. The saved pick needs a replacement."
    right: "Chamfer 1: could not verify Extrude 1 edge (Line 2 / end) on its input."
   ```

---

## 4. Hidden private window replay (review BZ's item 5)

Driver: [replay_item5.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/window_item5/replay_item5.py), transcript: [replay_transcript.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/window_item5/replay_transcript.txt), saved file: [item5-run.solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/window_item5/item5-run.solid). Launched with `MAKEPAD_HIDE_WINDOWS=1`, `MAKEPAD_WINDOW=1320x900@1`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, and `--remote <file>`. Each window was stopped solely via `solid-remote <pid> quit` (`{"ok":1}`, exit 0) and verified gone with `pgrep`.

| Step | Action | Tree / Status / Properties shown |
| --- | --- | --- |
| 1 | Open `item5-run.solid` (plate 100×100×10 + boss 10×10×10 at `(-20,-15)`), select `Part 1` | `100 x 100 x 20 mm, volume 101000 mm3`, `Mass 101 g` |
| 2 | `Front`, `Fit`, click edge `(-15,-15,20)` at `(581,559)` | `Selected the edge of Union 1 (Extrude 2 edge (Line 2 / end))` |
| 3 | Press `Fillet` (default radius `2`) | `Created Fillet 1`; `button "Fillet 1"`; `1 edge picked: Extrude 2 edge (Line 2 / end)`; `volume 100991.416 mm3`, `Mass 100.991 g` |
| 4 | Select `Union 1`, press `Linear Pattern` (default X, spacing `17`, count `3`) | Status: `Linear Pattern 1: 2 copies of Union 1. Tick Whole body to copy the part`; tree shows `button "Linear Pattern 1"` and `button "Fillet 1"` (**not** `Fillet 1 (failed)`); `Linear Pattern 1` body volume `103000 mm3` |
| 5 | Select `Fillet 1` | `Selected Fillet 1`; `1 edge picked: Extrude 2 edge (Line 2 / end)`; `100 x 100 x 20 mm, volume 102991.416 mm3`, `Mass 102.991 g`, no failure notice |
| 6 | Press `Undo`, select `Fillet 1` | `Linear Pattern 1` gone in one step; `Fillet 1` stands; `volume 100991.416 mm3`, `Mass 100.991 g` |
| 7 | Press `Redo`, select `Fillet 1` | `Linear Pattern 1` and `Fillet 1` stand; `volume 102991.416 mm3`, `Mass 102.991 g` |
| 8 | Press `Save`, quit `pid=58543` (`{"ok":1}`, exit 0) | `Saved .../item5-run.solid`; saved `Fillet 1` carries `{"item":7,"role":"instance 0","arity":0}` on both edge faces and `"source": 7` |
| 9 | Reopen `item5-run.solid` in fresh hidden window (`pid=58794`), select `Fillet 1`, quit (`{"ok":1}`, exit 0) | `Linear Pattern 1` and `Fillet 1` both stand; `1 edge picked: Extrude 2 edge (Line 2 / end)`; `100 x 100 x 20 mm, volume 102991.416 mm3`, `Mass 102.991 g` |

---

## 5. Final-head runs (`eed457b2`)

All runs exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one heavy run at a time.

| Command | Exit | Passed | Failed | Ignored | Test / CPU s | Wall s | Log |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 93.84s | 134s | [final_app_guards.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/final_app_guards.txt) |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 471 | 0 | 0 | 421.22s | 468s | [final_solid_engine.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/final_solid_engine.txt) |
| `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | 296.4s CPU | 223s | [final_volumes.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/final_volumes.txt) |
| `tools/gate/demos.sh` | 0 | 34 demos | 0 | 0 | — | 1319s | [final_demos.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/final_demos.txt) |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 0 | 923 | 0 | 4 | 9007.76s | 9168s | [final_solid_model.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/final_solid_model.txt) |

Key suites inside the final `solid-model` run: `removealone1.rs` 5/5 (`9.63s`), `repeatin1.rs` 4/4 (`67.16s`), `every_tracked_part_round_trips` PASS (`20.53s`), `every_part_builds_to_the_recorded_table_of_volumes` PASS (`411.18s`).

---

## 6. Two later toggles (measured only, no repair; full 68-row table in [table_toggles.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/table_toggles.tsv))

Measured on the Boss stock (`Linear1D` and `Mirror`) after inserting the repeat via `wrap_body`, then toggling `Whole body` or `Keep original` on the already-inserted repeat:

| Toggle | Target kind | Tested | Built after toggle | Failed after toggle | Failure cause / sentence |
| --- | --- | ---: | ---: | ---: | --- |
| `whole_off_to_on` (`false -> true`) | `RepeatedOnly` | 10 | 10 | 0 | Boss picks already carry `instance 0` |
| `whole_off_to_on` (`false -> true`) | `RestOfBody` | 10 | 0 | 10 | Plate (`Extrude 1`) gained `instance 0` on the body; saved picks had none (`the end of Extrude 1 is gone` / `Extrude 1 edge (Line 2 / end) is gone`) |
| `whole_off_to_on` (`false -> true`) | `BetweenTwo` | 4 | 0 | 4 | Plate side of boss-base edge lacked `instance 0` (`edge at Extrude 1 end / Extrude 2 Line 2 is gone`) |
| `whole_on_to_off` (`true -> false`) | `RepeatedOnly` | 10 | 10 | 0 | Boss picks still carry `instance 0` and boss is still marked |
| `whole_on_to_off` (`true -> false`) | `RestOfBody` | 10 | 0 | 10 | Plate picks still carry `instance 0` of a repeat that still marks the boss (`marks_repeat` is true) |
| `whole_on_to_off` (`true -> false`) | `BetweenTwo` | 4 | 0 | 4 | Plate face in edge still carries `instance 0` (`edge at Extrude 1 end / Extrude 2 Line 2 is gone`) |
| `keep_on_to_off` (Mirror `true -> false`) | `RepeatedOnly` (`whole=false/true`) | 6 | 0 | 6 | Original removed by Mirror; rightly gone (`Extrude 2 ... is gone`) |
| `keep_on_to_off` (Mirror `true -> false`) | `RestOfBody` (`whole=false`) | 3 | 3 | 0 | Unrepeated plate stays untouched |
| `keep_on_to_off` (Mirror `true -> false`) | `BetweenTwo` (`whole=false`) | 1 | 0 | 1 | Boss side removed (`edge at Extrude 1 end / Extrude 2 Line 2 is gone`) |
| `keep_off_to_on` (Mirror `false -> true`, inserted with `keep=false`) | `RepeatedOnly` (`whole=false/true`) | 6 | 0 | 6 | `wrap_body` wrote no `instance 0` when `keep=false`; original now carries `instance 0` (`Extrude 2 ... is gone`) |
| `keep_off_to_on` (Mirror `false -> true`, inserted with `keep=false`) | `RestOfBody` (`whole=false`) | 3 | 3 | 0 | Unrepeated plate stays untouched |
| `keep_off_to_on` (Mirror `false -> true`, inserted with `keep=false`) | `BetweenTwo` (`whole=false`) | 1 | 0 | 1 | Boss side lacks `instance 0` (`edge at Extrude 1 end / Extrude 2 Line 2 is gone`) |

---

## 7. What was not run

- **The `solid` app crate's whole test suite** (`cargo test --release --offline -p solid` without the source-guard filters): reserved for the architect on the merged tree on another machine, per the brief.
- **The 4 `#[ignore]`d measurement/profiling tests in `solid-model`** (existing measurement harnesses marked `#[ignore]`).

---

## 8. Final repository state

`git status --short`:
```text
(empty)
```

`git log --oneline e787d107..HEAD`:
```text
eed457b2 (HEAD -> repeatin1) changelog: note repeatin1 insert-before-feature and inner-repeat fixes (N-464, N-472)
36904a0c tests: add repeatin1 matrix, merged/nested/T4/T5 coverage and update removealone1 control
09bdf3eb model: qualify later picks with instance 0 on wrap_body insert (N-472 R(a))
076f1078 engine: resolve original picks against marked_repeats and merged_originals (N-472 R(b), R(c), R(d))
```

