<!-- entryomit1 round 3, final: the agy engineer's report, saved by the architect 2026-12-19 12:42 -->
Repaired (Law V (h), decisions N-524, N-533, N-534): on final head `e403bc58`, all 54 non-rolled-back pairs (108/108 cells, including Findings 1a, 1b, and 2) read by hand with `free == used`, the 6 rolled-back walk-up cells are recorded with their N-534 marks (and the free flip matches `main` byte-for-byte), Review CH's 120 random orders are 0 wrong, `jobs_at_opening` is 42/42 unchanged, both take-outs fail red on content, 3/3 after hidden windows on Finding 1's free sketch read `Sketch 1 (failed)` with `"is gone"` and Delete advice, and every owed final-head run passes with 0 failures (`solid-model` 918/918, `editor_entry::` 40/40, `refresh::tests::orders::` 16/16, 7 source guards 40/40, `volumes.sh` 39/39 as recorded).

Report written: `Sat Dec 19 12:40:00 PST 2026`.

## 1. The six rolled-back cells (`main` `842d7c3f` vs final head `e403bc58`) and route table counts

Full 114-cell table with `main` rollback columns: [round3_routes.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_routes.tsv) (standalone `main` 6-cell table [round3_main_rb.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_main_rb.tsv)).

- **Non-rolled-back pairs:** 54/54 pairs (108/108 cells) match their hand class and assert `free == used` across `(class, row_text, failure_sentence, advice, edit_bar)` — including Finding 1a (`GoneCutRemovesEdgeFillet200`: `is gone`), Finding 1b (`GoneFillet1Chamfer200`: `is gone`), Finding 2 (`PassBelowNonPassFillet200Intersect`: `waits for Intersect 1`), all 19 original routes `on`/`off`, `TransitiveWalkUp`, non-passing `Intersect`, Chamfer/Shell/Hole/CutBlindEmpty, PassAboveNonPass, MirrorNoKeep, Pattern, Rib, and Repeat.
- **Rolled-back walk-up cells (6 cells, `rollwalk1`, marked and held in `law_v_routes_used_and_free_table` per N-534):**

| # | Route (`on`) | Mode | `main` (`842d7c3f`) at rest | Head `e403bc58` at rest | N-534 mark & assertion in test |
| --- | --- | --- | --- | --- | --- |
| 1 | `RolledBackWalkUpFillet200` | `used` | `is gone` (`Sketch 1 (failed)`) | **`clean`** (`Sketch 1`) | `right by hand` (`clean`) |
| 2 | `RolledBackWalkUpFillet200` | `free` | `is gone` (`Sketch 1 (failed)`) | `is gone` (`Sketch 1 (failed)`) | `as main` (`is gone`) |
| 3 | `RolledBackWalkUpIntersect` | `used` | `is gone` (`Sketch 1 (failed)`) | `waits for Intersect 1` (`Sketch 1 (waiting for Intersect 1)`) | `as with nothing rolled back (rollwalk1)` — equals twin `NonPassingIntersectWalkUp` `used` |
| 4 | `RolledBackWalkUpIntersect` | `free` | `is gone` (`Sketch 1 (failed)`) | `is gone` (`Sketch 1 (failed)`) | `as main` (`is gone`) |
| 5 | `RolledBackWalkUpCutRemovesEdgeIntersect` | `used` | `is gone` (`Sketch 1 (failed)`) | `waits for Intersect 1` (`Sketch 1 (waiting for Intersect 1)`) | `as with nothing rolled back (rollwalk1)` — equals twin `GoneCutRemovesEdgeIntersectDisjoint` `used` |
| 6 | `RolledBackWalkUpCutRemovesEdgeIntersect` | `free` | `is gone` (`Sketch 1 (failed)`) | `is gone` (`Sketch 1 (failed)`) | `as main` (`is gone`) |

- **Free flip between rest and Edit Sketch (`rollback_sketches`, `as main`):** on both `RolledBackWalkUpFillet200` and `RolledBackWalkUpIntersect`, `main` (`842d7c3f`) and `e403bc58` match byte-for-byte: `rest=(Sketch 1 (failed), is gone)` -> `edit=(Sketch 1, clean, bar="Pick: click an outline to edit it")` -> `after_exit=(Sketch 1, clean)` while rollback stays active. Held in `law_v_routes_used_and_free_table`.
- **Go-on rule:** Passed per N-534 (zero cells outside these six moved; all 54 non-rolled-back pairs clean with `free == used`; 120/120 Review CH random orders 0 wrong; 42/42 `jobs_at_opening` unchanged; (g) refresh counts 1/0 unchanged).

## 2. Commits (round 3, on `entryomit1` above `bde1a4fd`)

1. `16a3381b` — `entryomit1: answer what a sketch waits for in one model helper (Law V (h), N-524/N-533)` ([crates/model/src/document/history.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/crates/model/src/document/history.rs)): adds `Document::failed_support_in` (with `pending_failure` fallback for supports without a history row yet), threads `rolled` into `evaluated_support_ids`/`history_support_ids`, and routes `Document::failed_support` through `failed_support_in`.
2. `8f80fc1c` — `entryomit1: ask model failed_support_in from app readers (Law V (h), N-524/N-533)` ([app/src/history.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/history.rs), [app/src/combine.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/combine.rs), [app/src/replies.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/replies.rs)): adds `History::is_omitted`, updates `State::failed_input` to ask `self.doc.failed_support_in` (no app walk for followed edges), and passes `&rolled` to `evaluated_support_ids`.
3. `4781eddc` — `entryomit1: add full Law V (h) route table, named findings, and 120 random orders (N-524/N-533/N-534)` ([app/src/editor_entry/tests/law_v.rs](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/editor_entry/tests/law_v.rs)): adds `law_v_routes_used_and_free_table` (114 cells + free rollback flip check), the 3 named finding tests (`finding1_cut_removes_edge_under_failing_fillet`, `finding1_fillet1_rounds_edge_under_failing_chamfer`, `finding2_failing_fillet_below_disjoint_intersect`), and `law_v_review_ch_120_random_orders` (120 random orders, 0 wrong).
4. `e403bc58` — `entryomit1: update changelog for Law V (h) and still-open rollwalk1 (N-524/N-533/N-534)` ([CHANGELOG.md](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/CHANGELOG.md)): updates the sketches-following-a-failed-feature entry so it holds for free sketches too, and adds both halves of the `rollwalk1` still-open bullet.

## 3. Take-outs (both red on content, then restored)

1. **Take-out 1: Law V (h) out** (`failed_input` in `app/src/combine.rs` reverted to pre-(h) walk; log [r3-takeout-h.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-takeout-h.txt), `10:14:17–10:14:49 PST`, exit 101, 0 passed / 3 failed in 12.30s; restored cleanly):
   - `finding1_cut_removes_edge_under_failing_fillet`:
     `panicked at app/src/editor_entry/tests/law_v.rs:885:5: assertion 'left == right' failed: GoneCutRemovesEdgeFillet200 free: ... left: "waits for Fillet 1", right: "is gone"`
   - `finding1_fillet1_rounds_edge_under_failing_chamfer`:
     `panicked at app/src/editor_entry/tests/law_v.rs:885:5: assertion 'left == right' failed: GoneFillet1Chamfer200 free: ... left: "waits for Chamfer 1", right: "is gone"`
   - `finding2_failing_fillet_below_disjoint_intersect`:
     `panicked at app/src/editor_entry/tests/law_v.rs:885:5: assertion 'left == right' failed: PassBelowNonPassFillet200Intersect free: ... left: "waits for Fillet 1", right: "waits for Intersect 1"`

2. **Take-out 2: `pending_failure` out** (`|_| false` passed for `pending_failure` in `app/src/combine.rs`; log [r3-takeout-pending.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-takeout-pending.txt), `10:15:18–10:16:19 PST`, exit 101, 0 passed / 2 failed in 45.84s; restored cleanly):
   - `refresh::tests::orders::a_first_solid_that_cannot_build_in_every_order`:
     `panicked at app/src/refresh/tests.rs:104:13: Plane 1 reads failed: Plane 1 failed. Plane 1: could not verify the end of Extrude 1. Extrude 1 and 3 other features failed. The features after them are being checked ["Plane 1 (failed)", ... "Sketch 2 (failed)", ... "Sketch 3 (failed)", ... "Sketch 4 (failed)", ...]` (7 faults in 11 orders)
   - `refresh::tests::orders::a_part_with_two_causes_in_every_order`:
     `panicked at app/src/refresh/tests.rs:104:13: Sketch 4 reads failed: Size 15 mm. Chamfer 1 and Sketch 4 failed. The features after them are being checked [..., "Chamfer 1 (failed)", "Hole 1 (checking)", ..., "Sketch 4 (failed)", "Fillet 1"]` (9 faults in 11 orders; `rounds that did not hold: ["a part with two causes"]`)

## 4. Hidden windows (Finding 1 free sketch: `route-cut_removes_edge_fillet200-free.solid`)

All windows hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`), with private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, ended with `solid-remote <pid> quit`, confirmed gone (`NO_TRIALD_SOLID_RUNNING`), via [win_finding1.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/win_finding1.py):

- **Before (`bde1a4fd`, `09:15:58–09:16:02 PST`, 3/3 identical, [round3_window_before.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_window_before.txt)):**
  - Row: `Sketch 1 (waiting for Fillet 1)`
  - Sentence/advice: `Selected Sketch 1. Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (bottom / left). Two 200 mm fillets need 400 mm. Press Use Pick, then click the new flat face. ...`
  - Bar after Edit Sketch: `Pick: click an outline to edit it || Sketch 1 waits for Fillet 1, which failed: ... Press Use Pick, then click the new flat face`
- **After (`e403bc58`, `10:17:50–10:17:54 PST`, 3/3 identical, [round3_window_after.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_window_after.txt)):**
  - Row: `Sketch 1 (failed)`
  - Sentence/advice: `Selected Sketch 1. Sketch 1: Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete to remove it. Fillet 1 failed. The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (bottom / left). Two 200 mm fillets need 400 mm. Showing Cut 1`
  - Bar after Edit Sketch: `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it`

## 5. Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline; times from `date`)

| Run | Start–End (PST) | Exit | Passed | Failed | Ignored | Seconds | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `main-tree` (`842d7c3f`): 6 rolled-back cells + 2 flip checks | 10:01:23–10:02:14 | 0 | 1 | 0 | 0 | 7.67 (51 total) | [r3-main-rb.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-main-rb.txt) |
| Pre-commit `editor_entry::tests::law_v::` (route table, 3 findings, 120 random orders) | 10:10:45–10:12:54 | 0 | 7 | 0 | 0 | 105.56 | [r3-lawv-test.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-lawv-test.txt) |
| Take-out 1: Law V (h) out (`law_v::finding`) | 10:14:17–10:14:49 | 101 | 0 | 3 | 0 | 12.30 | [r3-takeout-h.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-takeout-h.txt) |
| Take-out 2: `pending_failure` out (2 `orders` tests) | 10:15:18–10:16:19 | 101 | 0 | 2 | 0 | 45.84 | [r3-takeout-pending.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-takeout-pending.txt) |
| Release build `solid` + `solid-remote-client` (`e403bc58`) | 10:17:10–10:17:17 | 0 | — | — | — | 7 | [r3-build-release.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-build-release.txt) |
| Hidden windows after (`e403bc58`, 3 openings) | 10:17:50–10:17:54 | 0 | 3 | 0 | 0 | 4 | [round3_window_after.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_window_after.txt) |
| **Final head (`e403bc58`):** 7 source guards | 10:18:28–10:19:32 | 0 | 40 | 0 | 0 | 51.57 | [r3-final-guards.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-final-guards.txt) |
| **Final head (`e403bc58`):** `tools/gate/volumes.sh` | 10:19:56–10:21:58 | 0 | 39 bodies | 0 | 0 | 122 (269.0 CPU) | [r3-final-volumes.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-final-volumes.txt) |
| **Final head (`e403bc58`):** `editor_entry::` (includes `law_v::`, `jobs::`, 114-cell table, 120 random orders) | 10:22:26–10:41:27 | 0 | 40 | 0 | 0 | 1140.15 | [r3-final-entry.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-final-entry.txt) |
| **Final head (`e403bc58`):** `refresh::tests::orders::` (whole module) | 10:41:58–10:55:14 | 0 | 16 | 0 | 0 | 794.48 | [r3-final-orders.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-final-orders.txt) |
| **Final head (`e403bc58`):** `solid-model` whole crate (`--no-fail-fast`, 102 targets) | 10:55:42–12:39:43 | 0 | 918 | 0 | 4 | 6158.72 (6241 wall) | [r3-final-model.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-final-model.txt) |

## 6. What was not run

- The whole `solid` app crate outside `editor_entry::`, `refresh::tests::orders::`, and the seven source guards; `tools/gate/demos.sh`; and the trial merge with `main` (left to the architect per brief).

## 7. Repository state (`Sat Dec 19 12:40:00 PST 2026`)

`git log --oneline main..HEAD`:
```
e403bc58 (HEAD -> entryomit1) entryomit1: update changelog for Law V (h) and still-open rollwalk1 (N-524/N-533/N-534)
4781eddc entryomit1: add full Law V (h) route table, named findings, and 120 random orders (N-524/N-533/N-534)
8f80fc1c entryomit1: ask model failed_support_in from app readers (Law V (h), N-524/N-533)
16a3381b entryomit1: answer what a sketch waits for in one model helper (Law V (h), N-524/N-533)
bde1a4fd entryomit1: update changelog for free and used sketches following a failed feature (N-496)
18ca72a5 entryomit1: add Law V (a),(c),(f),(g) tables for delivery orders, free routes, and refresh counts
2a086b3e entryomit1: enforce Law V (a),(c),(f),(g) in app replies and evaluated_inputs
95290bca entryomit1: check history.row(sk) before opening in walkup app cell
82eeca64 entryomit1: changelog entry for Law V walked-up followed stocks
9d252450 entryomit1: resolve followed-edge stock in one helper for projection and history (Law V)
51a47d13 entryomit1: constrain rectangle curves and use all-edge fillet in walk-up tests
b2623cd5 entryomit1: add Law V tests for walked-up followed stocks (red before repair)
```

`git status --short`: *(empty)*
`pgrep -fl "trialD/target/release/solid"`: `NO_TRIALD_SOLID_RUNNING`

