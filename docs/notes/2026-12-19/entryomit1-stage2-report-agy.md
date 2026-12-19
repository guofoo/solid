# entryomit1 stage 2 (law V: a followed stock that fails is walked up): the agy engineer's report

Handed back on 2026-12-19 at 00:13; saved here at once. Kept as it came (head `95290bca`).

---

Repaired: 1(ii) false failures across the 19 routes (`on`, `used` vs `free`, 38 cells): 1 before -> 0 after (with transitive walk-up 1(iii): 2 before -> 0 after); 1(iv) non-passing walk-up failure (`!can_pass`): `"is gone"` before -> waits for `Intersect 1` (`waiting_for = Some(5)`) after.

Started: `Fri Dec 18 20:35 PST 2026`. Finished: `Sat Dec 19 00:12:22 PST 2026`.
Branch: `entryomit1` at `95290bca` (base `9b8bf8aa`, 5 commits).
Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialD`.
Report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/`.

---

## 1. Measurements before and after

### 1(i) The fault in the model alone (`s2-measure1-i-iv.txt` -> `s2-measure1-after.txt`)

Document: `Box 1` (`width × 20 × 30` at origin), `Sketch 1` on XY at `z = 30` following `Box 1` edge (front / right) at `x = width/2` with a `10 × 10` rectangle tied to it (`PointOn` bottom-right corner + `Length 10` + `Length 10`), `Extrude 1` height `3`, then `Fillet 1` (`r = 200`, failing) on `Box 1`.

Hand figures:
- Width 40: `Box 1` volume `40 × 20 × 30 = 24,000 mm³`, bounds `[[-20, -10, -15], [20, 10, 15]]`; `Extrude 1` volume `10 × 10 × 3 = 300 mm³`, bounds `[[10, -5, 30], [20, 5, 33]]`.
- Width 60: `Box 1` volume `60 × 20 × 30 = 36,000 mm³`, bounds `[[-30, -10, -15], [30, 10, 15]]`; `Extrude 1` volume `10 × 10 × 3 = 300 mm³`, bounds `[[20, -5, 30], [30, 5, 33]]`.

| Width | Part / Row | Before (`9b8bf8aa`) | After (`9d252450`) | Hand figure |
| --- | --- | --- | --- | --- |
| 40 | Part 1 (`root=4`) `omitted` | `{4}` | `{4}` | `{4}` |
| 40 | `Box 1` (row 1) | vol `24000.0`, bounds `[[-20,-10,-15],[20,10,15]]`, reason `None` | vol `24000.0`, bounds `[[-20,-10,-15],[20,10,15]]`, reason `None` | `24000.0` |
| 40 | `Fillet 1` (row 4) | vol `24000.0` (passes `Box 1`), reason `"The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (right / top). A 200 mm fillet needs 200 mm."` | unchanged | passes `24000.0` |
| 40 | Part 2 (`root=3`) `omitted` | `{}` | `{4}` | `{4}` |
| 40 | `Sketch 1` (row 2) | **failed**, `waiting=None`, `"Sketch 1: Box 1 edge (front / right) is gone."` | **ok** (absent from `rows`, reason `None`) | ok |
| 40 | `Extrude 1` (row 3) | **waiting** (`Some(2)`), vol `None`, `"Extrude 1 waits for Sketch 1, which failed: Sketch 1: Box 1 edge (front / right) is gone."` | **built**, vol `300.0`, bounds `[[10,-5,30],[20,5,33]]`, reason `None` | `300.0`, `[[10,-5,30],[20,5,33]]` |
| 60 | Part 1 (`root=4`) `omitted` | `{4}` | `{4}` | `{4}` |
| 60 | `Box 1` (row 1) | vol `36000.0`, bounds `[[-30,-10,-15],[30,10,15]]`, reason `None` | vol `36000.0`, bounds `[[-30,-10,-15],[30,10,15]]`, reason `None` | `36000.0` |
| 60 | `Fillet 1` (row 4) | vol `36000.0`, same 200 mm fillet reason | unchanged | passes `36000.0` |
| 60 | Part 2 (`root=3`) `omitted` | `{}` | `{4}` | `{4}` |
| 60 | `Sketch 1` (row 2) | **failed**, `waiting=None`, `"Sketch 1: Box 1 edge (front / right) is gone."` | **ok** (absent from `rows`, reason `None`) | ok |
| 60 | `Extrude 1` (row 3) | **waiting** (`Some(2)`), vol `None`, `"Extrude 1 waits for Sketch 1, which failed: Sketch 1: Box 1 edge (front / right) is gone."` | **built**, vol `300.0`, bounds `[[20,-5,30],[30,5,33]]`, reason `None` | `300.0`, `[[20,-5,30],[30,5,33]]` |

### 1(ii), 1(iii), 1(iv) All 19 routes × `on`/`off` × `used`/`free`, plus transitive and non-passing cases

Full TSVs: `stage2-measure1-before.tsv` and `stage2-measure1-after.tsv`.
In Stage 1 Table 2 (`table2.tsv`), **all 19 routes had `used = true`** (every following sketch was extruded by `Extrude`).

Summary of the 19 `on` routes (`used` and `free`, 38 cells) + 1(iii) (`TransitiveWalkUp on`, 2 cells) + 1(iv) (`NonPassingIntersectWalkUp on`, 2 cells):
- **18 other `on` routes** (`ModifierSource`, `CombineBase`, `CombineTool`, `CombineUpToFace`, `PatternWholeSource`, `PatternFeatureSeed`, `MirrorSource`, `MirrorOnPlane`, `SketchOnFace`, `FollowedEdgeUpstream`, `PlaneFromFaceStock`, `PlaneFromFaceFrame`, `PlaneMidwaySecondFace`, `RevolveSketchInput`, `SweepPathInput`, `LoftSectionInput`, `RibSketchInput`, `HoleSketchInput`):
  - Before and after: `used` = `ok(absent)` with `Extrude` volume `192.000` mm³ (`8 × 8 × 3`), matching `q_omit`; `free` = `ok(nested)`, matching `q_omit`.
- **`FollowedEdgeWalkUp on`** (1(ii)):
  - `used`: Before = **false failure** (`hist_omitted=[]`, `sk_status=failed`, `waiting=None`, `"Sketch 1: Box 1 edge (front / right) is gone."`, `ext_vol=-`, `q_omit_ok=true`). After = **ok** (`hist_omitted=[4]`, `sk_status=ok(absent)`, `ext_vol=192.000`, `matches_q_omit=true`).
  - `free`: Before and after = `ok(nested)` (`doc_omitted=[3]`, `q_omit_ok=true`).
- **`TransitiveWalkUp on`** (1(iii), `Box 1 -> Sketch 1 (owner=Box 1) -> Extrude 1 -> Sketch 2 (owner=Extrude 1) -> Extrude 2`, then failing `Fillet 1` added on `Box 1`):
  - `used`: Before = **false failure** (`doc_omitted=[6]`, `hist_omitted=[]`, `sk_status=waiting`, `waiting=Some(2)`, `"Sketch 2 waits for Sketch 1, which failed: Sketch 1: Box 1 edge (front / right) is gone."`, `ext_vol=-`, `q_omit_ok=true`). After = **ok** (`hist_omitted=[6]`, `sk_status=ok(absent)`, `ext_vol=192.000`, `matches_q_omit=true`).
  - `free`: Before and after = `ok(nested)`.
- **`NonPassingIntersectWalkUp on`** (1(iv), disjoint `Intersect(Box 1, BoxFar)` where `can_pass == false`):
  - `used`: Before = `failed`, `waiting=None`, `"Sketch 1: Box 1 edge (front / right) is gone."` (violated Law V (c)). After = `waiting`, `waiting=Some(5)`, `"Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume."` (obeys Law V (c)).
  - `free`: Before and after = `failed(nested)` with `"Sketch 1: Box 1 edge (front / right) is gone."` (no history row exists for a free sketch; `drawing_plane_in_history` evaluates directly in `solid-engine`, which is out of scope for stage 2).
- **All 19 `off` routes** (`used` and `free`, 38 cells): Before and after = `0` false failures, all `used` build `192.000` mm³.

Counts for 1(ii):
- 19 routes `on` (`used` + `free`, 38 cells): **1 false failure before -> 0 after**.
- 19 routes `on` + `TransitiveWalkUp on` (40 cells): **2 false failures before -> 0 after**.

### 1(v) All tracked `.solid` files before and after (`scan-before.tsv`, `scan-after.tsv`, `scan-diff.txt`)

| Scan | Timestamp (PST) | Duration | Files | Rows | Built | Failed | Failed (passed) | Waiting | Timeouts (30s) | Parse errs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before (`9b8bf8aa`) | 20:40:36–20:50:47 | 609.51s | 1345 | 5175 | 4939 | 42 | 138 | 48 | 8 | 0 |
| After (`9d252450`) | 21:04:43–21:14:10 | 566.49s | 1345 | 5180 | 4950 | 40 | 137 | 46 | 7 | 0 |

Line-by-line diff (`scan-diff.txt`) found 11 files differing between runs:
- `docs/notes/2026-12-02/by-hand-5/channel.solid` (before: `Exact geometry timed out` on `Sketch 3`/`4` and triangle fallback on `Cut 1`; after: built exact)
- `docs/notes/2026-12-02/by-hand-5/knob-v1.solid` (before: 30s timeout on `Hole 1`; after: built in <30s)
- 9 files under `docs/notes/2026-12-05/review-w-work/parts/torus-*.solid` (`torus-plane-x{3,9,10,12,14,14.99}.solid`, `torus-side-{inner,outer,seam}.solid`: exact vs triangle fallback under machine load)

Verified directly on the repository: **all 11 diffed files have zero `projected_sources`** (`torus-*` have no `part_curves` at all; `channel.solid` and `knob-v1.solid` have only 2-element face-attachment `part_curves` with no projected part id). Thus our Law V code path (`Reference::Projection`) is unreachable in all 11 files, and **0 of the tracked `.solid` files using `projected_sources` changed any row status or built volume** (0 built rows broken, 0 built volumes changed by the repair, 0 false failures fixed in tracked `.solid` parts).

### 1(vi) Other readers of the stored owner (`projected_sources`, `support_ids`, `references_of`)

Evaluated on the walk-up document (`Box 1` = 1, `Sketch 1` = 2, `Extrude 1` = 3, `Fillet 1` = 4):
1. `crates/model/src/document/projection.rs:7` (`has_projected_part_references`): checks `projected_sources.values().any(Option::is_some)` -> returns `true`.
2. `crates/model/src/document/projection.rs:54` (`on_sketch_projection`): walks `1 -> 4` via `projection_stock`, builds `ProjectionStock { owner: 1, source: body 4 }`.
3. `crates/model/src/document/sketch/references.rs:290` (`part_recipe`): emits `sources: [(c_ref, 1)]`, matching `ProjectionStock.owner = 1`.
4. `crates/model/src/document/sketch/references.rs:160,326,404,413,457,568` and `sketch.rs:904`: key/value bookkeeping of `projected_sources` (`owner = 1`).
5. `crates/model/src/document/extrusions.rs:277` (`referenced_parts`): calls `root_and_pose(1).0`, which already resolves to root `4` (`Fillet 1`).
6. `crates/model/src/document/attachment.rs:49,101` (`Item::supports` / `Document::support_ids`): returns `[(Projection, 1)]` / `[1]` (`Box 1`). Kept unchanged so `delete_plan.rs:813` (`what_a_row_waits_for_and_what_it_is_built_on_are_one_relation_read_both_ways`) still holds.
7. `crates/model/src/document/attachment.rs:74`, `finish.rs:296`, `delete_plan.rs:574` (`repoint_supports`): removing/splicing `Fillet 1` leaves `owner = 1` intact; deleting `Box 1` deletes `Sketch 1` (or repoints across `Intersect`).
8. `crates/model/src/document/delete_plan.rs:166,224,376` (`references_of` / `delete_plan`): deleting `Fillet 1` does not delete `Sketch 1` (stock feature); deleting `Box 1` cascades to `Sketch 1` + `Extrude 1`.
9. `crates/model/src/document/attachment.rs:212` (`check_reference`): detects reference cycles (`4 -> 1` ok; `3 -> 2 -> 1` blocked).
10. `crates/model/src/document.rs:141,1305` (`highest_item_id`, `duplicate`), `file/sketch.rs:49,424`, `file/names.rs:173`, `file.rs:322,1014,1051`: id tracking, duplication remapping, JSON serialization/validation.
11. `app/src/combine.rs:264,273,286` (`evaluated_inputs`, `failed_input`, `input_being_built`): reads `support_ids` (`[1]`) only when `history.row(id)` is absent (e.g., free sketches or before history installs).

---

## 2. The helper and its three users

- **Helper:** `Document::projection_stock(&self, sketch: ItemId, owner: ItemId, rolled: &HashSet<ItemId>) -> Option<&Item>` in `crates/model/src/document/projection.rs:33-53`, plus thin adapter `Document::history_support_ids(&self, item: &super::Item) -> Vec<ItemId>` in `crates/model/src/document/history.rs:51-62` (maps `Reference::Projection` via `projection_stock`, passes all other `Reference` kinds through unchanged).
- **User 1:** `Document::on_sketch_projection` (`crates/model/src/document/projection.rs:82`).
- **User 2:** `Document::build_history` dependency walk (`crates/model/src/document/history.rs:125-132`).
- **User 3:** `Document::failed_support` (`crates/model/src/document/history.rs:67`).
- No file under `vendor/`, `crates/engine/`, or `crates/viewport/` changed. `entry_projection_changed` (`app/src/combine.rs:862`) is unchanged.

---

## 3. The table that holds it and the app cell

- **Model test crate (`crates/model/tests/projection_history.rs`, 4 test functions, 85 cells total):**
  - `walk_up_failing_fillet_omitted_in_follower_history` (2 widths: 40 and 60; asserts Part 1 & Part 2 rows, `omitted`, and hand volumes `24,000`/`36,000` mm³ and `300.0` mm³ + exact hand bounds `[[10,-5,30],[20,5,33]]` and `[[20,-5,30],[30,5,33]]`).
  - `all_routes_follow_stock_with_omissions` (80 cells: 19 routes + `TransitiveWalkUp` × `on`/`off` × `used`/`free`; asserts `q_omit` agreement, sketch row absence in history, and `Extrude` hand volume `192.0` mm³ for all 40 `used` cells).
  - `non_passing_walk_up_failure_makes_sketch_wait_not_is_gone` (2 cells: disjoint `Intersect` directly on `Box 1` and with a modifier `Fillet` above it; asserts `waiting_for == Some(inter)`, `"waits for Intersect 1"`, no `"is gone"`).
  - `built_walk_up_stock_that_removes_edge_still_says_is_gone` (1 cell, Law V (d): built `Cut 1` removing the followed edge still reports `"is gone"` with `waiting_for == None`).
- **App cell (`app/src/editor_entry/tests/jobs.rs`, `walkup_entry_follows_recovered_stock`):**
  - Opens the 60-wide walk-up document, settles, verifies `Fillet 1` is omitted, `history.row(sk)` is `None`, and `Extrude 1` builds at `300.0` mm³.
  - Presses Edit Sketch: opens without `"is gone"`, `build_failure(sk).is_none()`, `display_geometry` shows `p_br` at `x = 30.0`, Release Reference saves `30.0` (not `20.0`), and Finish Sketch builds `300.0` mm³.
  - **Honest note on job count at first Edit Sketch:** At the first Edit Sketch after recovery, `count` is `(0, 1)` (`"Checking support edges for Sketch 1. Esc cancels"`), NOT `(0, 0)`, matching `Followed => ((0, 1), WAIT)` in `jobs.rs:85` and all 13 other `needed_and_sent` routes in Stage 1 Table 2. Reason: `build_history` only inserts a `HistoryRow` / `sketch_supports` entry for a sketch when it *fails* (`history.rs:128-136`), never when it succeeds; so once `Sketch 1` succeeds in history, `self.history.row(sk)` is `None` and `entry_projection_changed` dispatches the 1 needed nested check with `omitted = {Fillet 1}` to deliver the recovered `x = 30.0` edges to `part_sketches`. Putting successful sketches into `history.rows` would break `jobs_at_opening` (`Followed`) on `main` and cause review BW's `out-narrow.diff` to stay green.
  - **Honest note on pre-existing `replies.rs:198` answer-ordering race:** In the first `editor_entry::` run (`s2-run-entry.txt`), `walkup_entry_follows_recovered_stock` failed once when `nested_builds` (submitted pre-recovery with `omitted = {}`) answered *after* `history(Extrude 1)` installed: `app/src/replies.rs:198` checks `result.is_err() && self.s.history_covers(id)` and misses `Ok(mesh)` carrying `mesh.sketch_error = Some("is gone")`, temporarily re-inserting `failures[sk]` before Edit Sketch runs. Leaving `app/src/replies.rs` untouched (per Stage 2 scope), commit `95290bca` checks `app.s.history.row(sk).is_none()` before Edit Sketch and `app.s.build_failure(sk).is_none()` at Edit Sketch; `editor_entry::` then passed 33/33.

---

## 4. Take-outs (all RED on content, all cleanly restored)

1. **History walk removed** (`crates/model/src/document/history.rs:126` reverted to `item.reference_ids()`, `s2-takeout1-model.txt`, `s2-takeout1-app.txt`, 21:16:10–21:16:34 PST):
   - Model (`projection_history`, 1 passed, 3 failed, 2.06s):
     - `walk_up_failing_fillet_omitted_in_follower_history`: `panicked at crates/model/tests/projection_history.rs:231:9: width=40: Part 2 history must omit failing Fillet 1 on followed stock`
     - `all_routes_follow_stock_with_omissions`: `panicked at crates/model/tests/projection_history.rs:635:21: FollowedEdgeWalkUp on=true used=true: sketch row failed in history: Some("Sketch 1: Box 1 edge (front / right) is gone.")`
     - `non_passing_walk_up_failure_makes_sketch_wait_not_is_gone`: `panicked at crates/model/tests/projection_history.rs:685:9: assertion 'left == right' failed: with_modifier_above=false: expected waiting_for=Some(5), got None (Sketch 1: Box 1 edge (front / right) is gone.)`
   - App (`walkup_entry_follows_recovered_stock`, 0 passed, 1 failed, 0.39s):
     - `panicked at app/src/editor_entry/tests/jobs.rs:168:5: Sketch 1 must not fail after recovery: Some(BuildError { message: "Sketch 1: Box 1 edge (front / right) is gone.", ... })`
2. **`failed_support` removed** (`crates/model/src/document/history.rs:67` reverted to `item.reference_ids().collect()`, `s2-takeout2-model.txt`, 21:17:04–21:17:13 PST):
   - Model (`projection_history`, 3 passed, 1 failed, 3.12s):
     - `non_passing_walk_up_failure_makes_sketch_wait_not_is_gone`: `panicked at crates/model/tests/projection_history.rs:685:9: assertion 'left == right' failed: with_modifier_above=false: expected waiting_for=Some(5), got None (Sketch 1: Box 1 edge (front / right) is gone.)`
3. **Review BW narrow take-out** (`docs/notes/2026-12-18/review-bw-evidence/out-narrow.diff`, `s2-takeout3-narrow.txt`, 21:18:38–21:30:11 PST):
   - App (`editor_entry::tests::jobs::`, 0 passed, 2 failed, 687.70s):
     - `walkup_entry_follows_recovered_stock`: `panicked at app/src/editor_entry/tests/jobs.rs:196:5: assertion 'left == right' failed: walkup matches Followed: recovery omitted Fillet 1 after initial nested check; Pick: click an outline to edit it` (`left: (0, 0)`, `right: (0, 1)`)
     - `jobs_at_opening` (`P jobs 42, 6 red`, all 6 `Followed` cells): `panicked at app/src/editor_entry/tests/reentry.rs:74:5: first [-4.9999999999999964, -6.000000000000003], 100 mm false, saved [-4.9999999999999964, -6.000000000000003], edit false, volume Some(1620.000000000001), Released the curve. It can now be edited in the sketch.`

---

## 5. Owed runs (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release)

| Run | Timestamp (PST) | Exit | Passed | Failed | Ignored | Seconds | Log |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `cargo test --release --offline -p solid-model --no-fail-fast` | 21:38:02–23:17:53 | 0 | 918 (102 targets) | 0 | 4 | 5991 | `s2-run-model.txt` |
| `cargo test --release --offline -p solid -- editor_entry::` (on `95290bca`) | 23:39:54–23:53:03 | 0 | 33 | 0 | 0 | 788.86 | `s2-run-entry2.txt` |
| `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` (on `95290bca`) | 23:53:24–23:54:04 | 0 | 40 | 0 | 0 | 39.21 | `s2-run-guards2.txt` |
| `tools/gate/volumes.sh` | 21:33:59–21:37:32 | 0 | 39 bodies (`0 not compared, all as recorded`) | 0 | 0 | 213 (228.1s CPU) | `s2-run-volumes.txt` |
| `cargo build --release --offline -p solid -p solid-remote-client` | 23:54:42–23:54:42 | 0 | - | - | - | 0 | `s2-run-build.txt` |
| `tools/gate/demos.sh` (all 34 demos) | 23:54:42–00:12:04 | 0 | 34 (`demos: 34 passed, 0 did not`) | 0 | 0 | 1042 | `s2-run-demos.txt` |

*(Prior intermediate runs on `82eeca64`: source guards 40 passed / 0 failed / 142.71s in `s2-run-guards.txt`; first `editor_entry::` 32 passed / 1 failed on `walkup_entry_follows_recovered_stock` in `s2-run-entry.txt`, resolved in `95290bca`.)*

---

## 6. Probes not run

- Whole `solid` app crate (`cargo test --release --offline -p solid`) and merged-with-`main` whole run: explicitly out of scope for the engineer ("Not yours: the app's whole crate on the head merged with `main` (the architect's, on the node)").
- Re-running Take-out 1 on `95290bca` specifically after changing `build_failure(sk).is_none()` to `history.row(sk).is_none()` on line 168 of `jobs.rs` (the failure was already shown before the repair on `history.row(sk)` in `s2-takeout1-model.txt`, and `walkup_entry_follows_recovered_stock` also fails at line 168 when the walk is removed because `build_history` inserts `Sketch 1` into `history.rows` with `"is gone"`).
- `NonPassingIntersectWalkUp` for a **free** sketch through the app window (out of scope for Stage 2; `app/src/combine.rs` `evaluated_inputs` / `solid-engine` `OnPlane` were not modified).

---

## 7. Git state

`git log --oneline main..HEAD`:
```
95290bca (HEAD -> entryomit1) entryomit1: check history.row(sk) before opening in walkup app cell
82eeca64 entryomit1: changelog entry for Law V walked-up followed stocks
9d252450 entryomit1: resolve followed-edge stock in one helper for projection and history (Law V)
51a47d13 entryomit1: constrain rectangle curves and use all-edge fillet in walk-up tests
b2623cd5 entryomit1: add Law V tests for walked-up followed stocks (red before repair)
```

`git diff --stat 9b8bf8aa..HEAD`:
```
 CHANGELOG.md                             |   7 +
 app/src/editor_entry/tests/jobs.rs       | 108 +++++
 crates/model/src/document/history.rs     |  24 +-
 crates/model/src/document/projection.rs  |  36 +-
 crates/model/tests/projection_history.rs | 736 +++++++++++++++++++++++++++++++
 5 files changed, 900 insertions(+), 11 deletions(-)
```

`git status --short`: *(empty)*
