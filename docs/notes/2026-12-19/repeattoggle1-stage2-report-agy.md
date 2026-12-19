# repeattoggle1 stage 2 (the build): the agy engineer's report

Handed back on 2026-12-19 at 07:35; saved here at once. Kept as it came (`report2.md` in its folder).

---

# repeattoggle1, stage 2 (the build): hand-back report (decision N-502)

- **Started:** `Sat Dec 19 03:56:51 PST 2026`
- **Finished:** `Sat Dec 19 07:34:35 PST 2026`
- **Worktree / branch:** `/Users/edwardtan/git/solid-new/.worktrees/new/agyF`, branch `repeattoggle1` (from `eed457b2`)
- **Final head:** `fab7bfe3` (3 commits above `eed457b2`)
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/`

## Summary

**Law R(e) (N-502 (e1)–(e4)) is built, tested, taken out and verified, replayed in a hidden private window, and green across all five final-head runs with zero failures.** No source under `vendor/`, `crates/engine/`, or `app/` was changed.

Two process notes requested by the resumption message:
1. **First run of `measure_e3_insert_keep_off` (`stage2_measure.log` vs `stage2_e3.log`):** In `stage2_measure.log`, `measure_e3_insert_keep_off` panicked at `stage2_measure_probe.rs:803` (`called Option::unwrap() on a None value`) because the probe's copy-row sub-check called `dc.chamfer(m_koff, ...)` where `m_koff` was already wrapped by `b.root` (so `m_koff` was no longer a root body). Between the two runs I changed only that probe line to `dc.chamfer(b.root, ...)` — testing both the failed pre-insert original Chamfer and the new mirrored-copy Chamfer in the same document — and re-ran `measure_e3_insert_keep_off` in `stage2_e3.log` (`322` rows, passed in `31.49s`). In that probe's output, 2 of 322 rows (`Hole` and `HoleInLinear` with `whole_body = false`, `Chamfer`) reported `copy_untouched_ok = false` solely because a circular hole chamfer's triangle centroid lay `9.48 mm` across the `10 mm`-diameter ring from `cep` (outside the probe's `8.0 mm` radius check); verified separately in [check_hole_copy.log](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/check_hole_copy.log) that both chamfers build cleanly (`ch=None ch_copy=None`, `cn == after_cn`, volumes `198772.684` and `197516.047`, one blend on the original hole and one on the mirrored copy).
2. **Permission-mode refusal:** Before committing, an unsandboxed command running `cargo test --release --offline -p solid-model every_tracked_part_round_trips -- --nocapture 2>&1 | grep -E "every_tracked_part_round_trips|test result:.*passed" | grep -v "0 passed"` was refused by the permission mode. I needed it as a quick pre-commit check of `every_tracked_part_round_trips`. I did not re-send or work around it; `every_tracked_part_round_trips` ran as part of the full final-head `solid-model` suite and passed (`25.27s`), alongside `tools/gate/volumes.sh` (`39/39`).

---

## 1. Real-code measurement tables against the go-on rule (run uncommitted before committing)

Probe: [stage2_measure_probe.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/stage2_measure_probe.rs) calling real `Document::wrap_body`, `Document::set_whole_body`, and `Document::set_mirror` (no probe rule).

| Table / File | Rows | Counts & result | Go-on rule |
| --- | ---: | --- | --- |
| [insert_keep_off.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/insert_keep_off.tsv) (N-502 (e3)) | 322 | `picks_eq_keep_on_then_off = 322/322`; `after_insert_ok = 86/322` (the 63 feature-mode `RestOfBody` + 23 `PlaneDirect` below wrapper build at exact place; all 236 original-dependent rows rightly fail with `"is gone"`); `after_tick_ok = 322/322`, `vol_ok = 322/322`, `place_ok = 322/322`; `undo_insert_ok = 322/322`, `redo_insert_ok = 322/322`, `reopen_tick_ok = 322/322`, `remove_alone_ok = 322/322`; copy Chamfer made while `keep=false` untouched & on copy (`320/322` in probe + `2/2` circular holes confirmed in `check_hole_copy.log` = **322/322**) | **Met** |
| [stage2_toggle_rule.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/stage2_toggle_rule.tsv) | 3,704 | `doc_eq_fresh = 3,704/3,704` (100% — all `whole_body` AND all `keep` transitions); `whole_off_to_on`, `whole_on_to_off`, `whole_off_on_off`, `whole_on_off_on`: `2,416/2,416` build to exact hand volume & place (including all **10 `repeatin1` regression cells** and all **8 `BetweenTwo` cells**); `keep_off_to_on` & `keep_on_off_on`: `644/644` build to exact hand volume & place; `keep_on_to_off` & `keep_off_on_off`: `172/172` non-original rows build, `472/472` removed-original rows rightly fail | **Met** |
| [stage2_toggle_roundtrip.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/stage2_toggle_roundtrip.tsv) | 3,232 | `undo_exact_json = 3,232/3,232` (1-step Undo byte-for-byte including `next_id`), `redo_exact_json = 3,232/3,232`, `reopen_ok = 3,232/3,232`, `remove_alone_asks = false` & `remove_alone_ok = 3,232/3,232` | **Met** |
| [stage2_toggle_made_after.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/stage2_toggle_made_after.tsv) | 230 | `copy_moved_to_orig = 0/230`; `RestOfBody` made after in feature mode: `24/24` build on `whole_off_to_on` & `24/24` on `whole_on_to_off`; `Original` `48/48`, `BetweenOrigPlate` `16/16`, `Copy` `48/48` survive `whole_body` toggles at exact place; `BetweenCopyPlate` `8/8` rightly fail on `whole_on_to_off` (copied plate gone); `Mirror` copy `keep` toggle shows the 6 queued `item_frames` cells (`0` moved to original) | **Met** |
| [stage2_toggle_nested_merged.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/stage2_toggle_nested_merged.tsv) | 157 | `nested` `outer_whole_off_to_on` `10/10`, `outer_whole_on_to_off` `10/10`, `inner_whole_on_to_off` `9/9`, `inner/outer_keep_on_off_on` `20/20`, `merged42` `whole` `28/28` & `keep_on_off_on` `21/21`, `half_merged` `whole` `2/2` & `keep_on_off_on` `2/2`, `overlapping_hole` `whole_off_on_off` `1/1` — all at exact place; only expected failures (queued `inner_whole_off_to_on` under outer feature repeat `10`, removed mirror originals `31`, shifted-plate-covers-hole `1`) | **Met** |

Sample failure sentences after `Mirror { keep: false }` insert under (e3) (`Boss`, `whole_body = false`, `RepeatedOnly` — identical wording to before (e3)):
- `Fillet`: `Fillet 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.`
- `Chamfer`: `Chamfer 1: Extrude 2 edge (Line 2 / end) is gone. The saved pick needs a replacement.`
- `HoleFace` / `HoleTwoEdges`: `Hole 1: the end of Extrude 2 is gone. The saved pick needs a replacement.`
- `SketchFaceExtrude`: `Sketch 3: the end of Extrude 2 is gone. Pick a flat face. || Extrude 3 waits for Sketch 3, which failed: the end of Extrude 2 is gone. Pick a flat face. || Union 2: its tool Extrude 3 failed`
- `ShellOpen`: `Shell 1: the end of Extrude 2 is gone. The saved pick needs a replacement.`
- `UpToFace`: `Up to Face: the end of Extrude 2 is gone. Pick a flat face and set End to Up to Face again.`
- `PlaneAboveFinish`: `Plane 1: the end of Extrude 2 is gone. Pick a flat face. || Plane 1: the end of Extrude 2 is gone. Pick a flat face. || Extrude 3 waits for Sketch 3, which failed: Plane 1: the end of Extrude 2 is gone. Pick a flat face.`

---

## 2. Commits on `repeattoggle1` (above `eed457b2`)

```text
fab7bfe3 (HEAD -> repeattoggle1) changelog: update repeatin1 entry for Whole body and Keep original (repeattoggle1, N-500, N-502)
d804620b tests: add repeattoggle1 matrix, keep=false e2/e3/e4, copy safety and update repeatin1 e3 case
77ffbcda model: rewrite whole_body reach delta in one Undo group and qualify keep=false Mirror insert (N-502 R(e))
```

1. **`77ffbcda` — Model (N-502 R(e1)–(e4)):**
   - [history.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/history.rs):
     - **(e3):** `qualify_picks_for_inserted_repeat` uses `wrapper_item.kind.whole_body()`, qualifying picks for `Kind::Mirror` regardless of `keep`.
     - **(e1):** extracted shared `pick_slots_seeing_wrapper` (handling body ancestors, attached/fixed sketches + `projected_sources`, and reference planes) and added `rewrite_picks_for_whole_body_toggle` with private helpers `pick_has_copy_of` and `strip_original_for_repeat` (preserving canonical ordering of `faces`, `curve_labels`, `corner_first`/`set_corner`, `piece_beside`, and `ends`).
   - [patterns.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/patterns.rs):
     - **(e1):** `Document::set_whole_body` wraps the `whole_body` edit and `rewrite_picks_for_whole_body_toggle` in `self.begin_group()` / `self.end_group()` (one Undo step, no build).
     - **(e2)/(e4):** `Document::edit_mirror` / `set_mirror` untouched (writes nothing to picks; never infers on legacy unmarked picks).
2. **`d804620b` — Tests:**
   - [repeatin1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/tests/repeatin1.rs#L878) and [repeatin1.rs:1371-1388](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/tests/repeatin1.rs#L1371-L1388): updated the `Mirror { keep: false }` stage 2 test (previously asserted `keep=false must write nothing`) to assert N-502 (e3) (`keep=false` insert writes `instance 0`, fails with `"is gone"` while `keep=false`, and builds to exact hand volume `101995` / `201995` when `Keep original` is ticked on).
   - [repeattoggle1.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/tests/repeattoggle1.rs): 3 permanent tests generated from the matrix lists:
     - `whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places` (`1,392` cells across all 7 repeatable stocks, target kinds, later rows, repeats, transitions, hand volumes, places, pick-for-pick fresh-insert equality, 1-step byte-for-byte Undo & Redo, Save+Reopen, Delete-alone);
     - `mirror_keep_original_e2_e3_e4_and_copy_safety` (all 9 stocks × feature/whole for (e3) and (e2), (e4) legacy unmarked `keep=false` control, Table 3 copy safety across all 4 repeats, coexisting original + copy chamfers);
     - `nested_and_merged_whole_body_and_keep_toggles` (Table C chains, merged `PlaneAboveFinish`, half-merged `orig_far`, overlapping parallel hole `whole_off_on_off`).
3. **`fab7bfe3` — Changelog:**
   - [CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/CHANGELOG.md#L486-L526): updated the `repeatin1` entry under `## v0.34.6 (in work, untagged)` with `repeattoggle1` (Whole body and Keep original behaviour) and stated (e4) and the two queued items plainly under "Still open".

---

## 3. Take-outs (each failing on content, then restored)

1. **Take-out 1 — Delta out of `set_whole_body`** (`self.rewrite_picks_for_whole_body_toggle(...)` removed in [patterns.rs:559](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/patterns.rs#L559); log [takeout1_delta.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/takeout1_delta.txt)):
   ```text
   thread 'whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places' (302063760) panicked at crates/model/tests/repeattoggle1.rs:737:25:
   whole_off_to_on/Boss/RepeatedOnly/PlaneAboveFinish/Linear1D: picks differ from fresh insert
   ```
2. **Take-out 2 — Group out of `set_whole_body`** (`self.begin_group()` and `self.end_group()` removed in [patterns.rs:554-561](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/patterns.rs#L554-L561); log [takeout2_group.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/takeout2_group.txt)):
   ```text
   thread 'whole_body_toggle_rewrites_delta_in_one_undo_step_with_hand_volumes_and_places' (302069002) panicked at crates/model/tests/repeattoggle1.rs:749:25:
   assertion `left == right` failed: whole_off_to_on/Boss/RepeatedOnly/PlaneAboveFinish/Linear1D: 1-step Undo did not restore exact pre-toggle document
   ```
   (One Undo reverted only `Chamfer 1`'s picks while leaving `Linear Pattern 1` with `whole_body: true` instead of `"whole_body": false` — Undo took two steps.)
3. **Take-out 3 — (e3) out of `wrap_body`** (`Kind::Mirror { whole_body, keep: true, .. }` restored in [history.rs:439](file:///Users/edwardtan/git/solid-new/.worktrees/new/agyF/crates/model/src/document/history.rs#L439); log [takeout3_e3.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/takeout3_e3.txt)):
   ```text
   thread 'mirror_keep_original_e2_e3_e4_and_copy_safety' (302075961) panicked at crates/model/tests/repeattoggle1.rs:824:21:
   e3/Boss/w=false/RepeatedOnly/Fillet: keep=false insert must match keep=true then untick
   ```

---

## 4. Hidden private window replay

Driver: [replay_toggle.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/window_toggle/replay_toggle.py), transcript: [replay_transcript.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/window_toggle/replay_transcript.txt), saved file: [toggle-run.solid](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/window_toggle/toggle-run.solid). Launched with `MAKEPAD_HIDE_WINDOWS=1`, `MAKEPAD_WINDOW=1320x900@1`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, `--remote <file>`, stopped solely via `solid-remote <pid> quit` (`{"ok":1}`, exit 0), and verified gone with `pgrep`.

| Step | Action | Tree / Status / Properties shown |
| --- | --- | --- |
| 1 | Open `toggle-run.solid` (plate 100×100×10 + boss 10×10×10 at `(-20,-15)`), select `Part 1` | `100 x 100 x 20 mm, volume 101000 mm3`, `Mass 101 g` |
| 2 | `Front`, `Fit`, click plate edge `(-50, 0, 10)` at `(420, 490)` | `Selected Extrude 1 edge (Line 4 / end)` |
| 3 | Press `Fillet` (default radius `2`) | `Created Fillet 1`; `1 edge picked: Extrude 1 edge (Line 4 / end)`; `volume 100914.159 mm3`, `Mass 100.914 g` |
| 4 | Select `Union 1`, press `Linear Pattern`, tick `Whole body` ON | Status: `Copying the whole body`; `check_box "Whole body" on`; `button "Linear Pattern 1"` & `button "Fillet 1"` (not failed); selecting `Fillet 1`: `134 x 100 x 20 mm, volume 136914.159 mm3`, `Mass 136.914 g` |
| 5 | Select `Linear Pattern 1`, untick `Whole body` OFF | Status: `Repeating the feature on its body`; `check_box "Whole body" off`; `button "Fillet 1"` stands (**not** failed); selecting `Fillet 1`: `1 edge picked: Extrude 1 edge (Line 4 / end)`, `100 x 100 x 20 mm, volume 102914.159 mm3`, `Mass 102.914 g` |
| 6 | Press `Undo` **once** | `Linear Pattern 1` shows `check_box "Whole body" on`; `Fillet 1` stands with `134 x 100 x 20 mm, volume 136914.159 mm3`, `Mass 136.914 g` |
| 7 | Press `Redo` **once** | `Linear Pattern 1` shows `check_box "Whole body" off`; `Fillet 1` stands with `100 x 100 x 20 mm, volume 102914.159 mm3`, `Mass 102.914 g` |
| 8 | Press `Save`, quit `pid=8023` (`{"ok":1}`, exit 0) | `Saved .../toggle-run.solid`; saved `Fillet 1` carries clean unmarked `Extrude 1` faces with `"source": 7`, `"whole_body": false` |
| 9 | Reopen `toggle-run.solid` in fresh hidden window (`pid=8190`), select `Linear Pattern 1` and `Fillet 1`, quit (`{"ok":1}`, exit 0) | `check_box "Whole body" off`; `button "Fillet 1"` stands; `1 edge picked: Extrude 1 edge (Line 4 / end)`; `100 x 100 x 20 mm, volume 102914.159 mm3`, `Mass 102.914 g` |

---

## 5. Final-head runs (`fab7bfe3`)

All runs exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one heavy run at a time.

| Command | Exit | Passed | Failed | Ignored | Test / CPU s | Wall s | Log |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `cargo test --release --offline -p solid-engine --no-fail-fast` | 0 | 471 | 0 | 0 | 423.77s | 472s | [final_solid_engine.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/final_solid_engine.txt) |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 38 | 0 | 0 | 226.18s | 267s | [final_app_guards.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/final_app_guards.txt) |
| `cargo test --release --offline -p solid -- patterns::` | 0 | 68 | 0 | 0 | 182.50s | 183s | [final_app_patterns.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/final_app_patterns.txt) |
| `tools/gate/volumes.sh` | 0 | 39 bodies | 0 | 0 | 301.7s CPU | 498s | [final_volumes.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/final_volumes.txt) |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 0 | 926 | 0 | 4 | 9651.91s | 9766s | [final_solid_model.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/final_solid_model.txt) |

Key suites inside the final `solid-model` run: `removealone1.rs` 5/5 (`8.87s`), `repeatin1.rs` 4/4 (`69.91s`), `repeattoggle1.rs` 3/3 (`63.26s`), `every_tracked_part_round_trips` PASS (`25.27s`), `every_part_builds_to_the_recorded_table_of_volumes` PASS (`230.68s`).

---

## 6. What was not run

- `tools/gate/demos.sh` (not in this stage's required run list).
- The rest of the `solid` app crate outside the source guards and `patterns::` (reserved for the architect's merged run).
- The 4 existing `#[ignore]`d measurement tests in `solid-model`.

---

## 7. Final repository state

`git log --oneline eed457b2..HEAD`:
```text
fab7bfe3 (HEAD -> repeattoggle1) changelog: update repeatin1 entry for Whole body and Keep original (repeattoggle1, N-500, N-502)
d804620b tests: add repeattoggle1 matrix, keep=false e2/e3/e4, copy safety and update repeatin1 e3 case
77ffbcda model: rewrite whole_body reach delta in one Undo group and qualify keep=false Mirror insert (N-502 R(e))
```

`git status --short`:
```text
(empty)
```

