Stopped: Law V (h) puts all 54 non-rolled-back pairs (108/108 cells, including Findings 1a, 1b, and 2) clean with `free == used` and leaves `jobs_at_opening` (42/42) and (g)'s refresh counts unchanged, but all 3 rolled-back walk-up pairs (6 cells) fail `free == used` and expected classes, hitting the stop rules ("if a used cell is wrong", "if the change needs more than the model's one answer and the app's readers", "if it does not come clean"). Nothing committed; worktree restored to `bde1a4fd`.

Report written: `Sat Dec 19 09:49:46 PST 2026`.

## 1. Table summary (`round3_routes.tsv`) and go-on check

Full 114-row table (57 `(route, pos)` pairs × `{used, free}`, measured on `bde1a4fd` before and with the candidate Law V (h) change archived at [law_v_h_candidate.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/law_v_h_candidate.diff)): [round3_routes.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_routes.tsv) (probe source archived at [round3_probe.rs](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_probe.rs)).

| Metric | Before (`bde1a4fd`) | With Law V (h) | Go-on rule | Status |
| --- | ---: | ---: | --- | --- |
| Total cells (pairs) | 114 (57) | 114 (57) | — | — |
| Non-rolled-back cells with expected class | 105 / 108 | **108 / 108** | 108 / 108 | **PASS** |
| Non-rolled-back pairs with `free == used` | 51 / 54 | **54 / 54** | 54 / 54 | **PASS** |
| Rolled-back walk-up cells with expected class | 2 / 6 | **2 / 6** | 6 / 6 | **STOP** |
| Rolled-back walk-up pairs with `free == used` | 0 / 3 | **0 / 3** | 3 / 3 | **STOP** |
| Total cells with expected class | 107 / 114 | 110 / 114 | 114 / 114 | **STOP** |
| Total pairs with `free == used` | 51 / 57 | 54 / 57 | 57 / 57 | **STOP** |
| `jobs_at_opening` (42 cells) | 42, 0 red | **42, 0 red** | unchanged | **PASS** |
| (g) refresh counts (`law_v_restored_support_refreshes_free_sketch_once`) | 1 / 0 | **1 / 0** | unchanged | **PASS** |
| `law_v_orders_used_and_free_clean_at_rest` (24 ordered) | 0 wrong | **0 wrong** | 0 wrong | **PASS** |
| Review CH 120 random orders | — | not run (stopped) | 0 wrong | not run |

### All non-trivial, changed, or disagreeing pairs in `round3_routes.tsv`

(All other 45 pairs — all 19 original routes `off` and `on`, `TransitiveWalkUp`, `WalkUpChamfer200`, `WalkUpShell50`, `WalkUpHoleOff`, `WalkUpPatternFails`, `WalkUpRibFails`, `WalkUpRepeatFails` — are `clean` with `free == used` both before and after; `R3CHECK` confirmed that `Mirror 1`, `Circular Pattern 1`, `Rib 1`, and `Hole 1`/`Linear Pattern 1` all genuinely failed in their respective routes.)

| Route (`on`) | Hand class | Before `used` | Before `free` | Before eq | After `used` | After `free` | After eq |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `GoneCutRemovesEdgeFillet200` (Finding 1a) | `is gone` | `is gone` | `waits for Fillet 1` | false | `is gone` | `is gone` | **true** |
| `GoneFillet1Chamfer200` (Finding 1b) | `is gone` | `is gone` | `waits for Chamfer 1` | false | `is gone` | `is gone` | **true** |
| `PassBelowNonPassFillet200Intersect` (Finding 2) | `waits for Intersect 1` | `waits for Intersect 1` | `waits for Fillet 1` | false | `waits for Intersect 1` | `waits for Intersect 1` | **true** |
| `GoneCutRemovesEdgeIntersectDisjoint` | `waits for Intersect 1` | `waits for Intersect 1` | `waits for Intersect 1` | true | `waits for Intersect 1` | `waits for Intersect 1` | **true** |
| `NonPassingIntersectWalkUp` | `waits for Intersect 1` | `waits for Intersect 1` | `waits for Intersect 1` | true | `waits for Intersect 1` | `waits for Intersect 1` | **true** |
| `NonPassingIntersectWithFilletWalkUp` | `waits for Intersect 1` | `waits for Intersect 1` | `waits for Intersect 1` | true | `waits for Intersect 1` | `waits for Intersect 1` | **true** |
| `PassAboveNonPassIntersectFillet200` | `waits for Intersect 1` | `waits for Intersect 1` | `waits for Intersect 1` | true | `waits for Intersect 1` | `waits for Intersect 1` | **true** |
| `WalkUpCutBlindEmpty` | `waits for Cut 1` | `waits for Cut 1` | `waits for Cut 1` | true | `waits for Cut 1` | `waits for Cut 1` | **true** |
| `WalkUpMirrorNoKeepFails` | `waits for Mirror 1` | `waits for Mirror 1` | `waits for Mirror 1` | true | `waits for Mirror 1` | `waits for Mirror 1` | **true** |
| `RolledBackWalkUpFillet200` | `clean` | `clean` | `is gone` | false | `clean` | **`is gone`** | **false** |
| `RolledBackWalkUpIntersect` | `clean` | `waits for Intersect 1` | `is gone` | false | **`waits for Intersect 1`** | **`is gone`** | **false** |
| `RolledBackWalkUpCutRemovesEdgeIntersect` | `is gone` | `waits for Intersect 1` | `is gone` | false | **`waits for Intersect 1`** | `is gone` | **false** |

After Law V (h), on Finding 1a (`GoneCutRemovesEdgeFillet200`) and Finding 1b (`GoneFillet1Chamfer200`), both `used` and `free` read identically:
- Row: `Sketch 1 (failed)`
- Failure sentence: `Sketch 1: Box 1 edge (front / right) is gone.`
- Advice: `Sketch 1: Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete to remove it`
- Bar after Edit Sketch: `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it`

On Finding 2 (`PassBelowNonPassFillet200Intersect`), both `used` and `free` read identically:
- Row: `Sketch 1 (waiting for Intersect 1)`
- Failure sentence: `Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume.`
- Advice: `Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume. Press Use Pick, then click the new flat face`
- Bar after Edit Sketch: `Pick: click an outline to edit it`

## 2. Answer on the rolled-back walk-up (why this stops here)

> Brief question: *"a rolled-back walk-up (the helper is called with an empty rolled set where the projection has the real one: say whether that is a third case of this fault)"*

**Yes — and it is deeper than `evaluated_support_ids`/`failed_support` alone.**

In all three rolled-back walk-up documents, Part 1 (`Box 1 -> F`, or `Box 1 -> Cut 1 -> Intersect 1`) is rolled back to before `F`, so `rolled = {F}` and Part 1 displays `Box 1` (or `Cut 1`) cleanly without running `build_history` on `F`. Neither `self.history.rows` nor `self.history.omitted` nor `self.failures` contains `F`.

Meanwhile, **three places outside `failed_support_in`/`failed_input` walk up with `&HashSet::new()` (empty `rolled`)** where `sketch_projection_query` ([app/src/combine.rs:807](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/combine.rs#L807)) and `entry_projection_changed` ([app/src/combine.rs:869](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/combine.rs#L869)) pass `&self.rolled_rows()`:

1. `State::nested_recipe` ([app/src/combine.rs:813](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/app/src/combine.rs#L813)): whenever a free sketch is not currently the `projection_target()` (i.e. at rest, outside Edit Sketch), it falls through to `self.doc.nested_body_recipe(item.id, omitted)` -> `drawing_plane_in_history` -> `on_sketch_support` -> `on_sketch_projection(..., &HashSet::new(), ...)`.
2. `Document::tagged_solid_of` -> `on_sketch_support` ([crates/model/src/document/attachment.rs:365](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/crates/model/src/document/attachment.rs#L365)): builds a used sketch's consumer (`Extrude 1` in Part 2) via `on_sketch_projection(..., &HashSet::new(), ...)`.
3. `Document::build_history` ([crates/model/src/document/history.rs:108-156](file:///Users/edwardtan/git/solid-new/.worktrees/new/trialD/crates/model/src/document/history.rs#L108-L156)): walks `history_support_ids` and builds `drawing_plane_in_history` with an empty `rolled` set.

Consequences observed in `round3_routes.tsv`:
- **`RolledBackWalkUpFillet200`** (`Box 1 -> Fillet 1 (r 200)`, rolled back before `Fillet 1`):
  - `used` (`Extrude 1` in Part 2) walks past the rollback bar via `tagged_solid_of`/`build_history`, builds and omits `Fillet 1`, and settles **`clean`**.
  - `free` (`Sketch 1`) walks past the rollback bar via `nested_body_recipe` (empty `rolled`) into `Fillet 1`, which is **not** in `self.history.omitted` because Part 1 is rolled back; the engine fails on `Fillet 1` and `free` shows a false **`Sketch 1 (failed): Box 1 edge (front / right) is gone.`** (`free != used`).
  - Note: for a free sketch created during rollback (`rollback_sketches`), editing it passes `&rolled` (clean on `Box 1`), exiting Edit Sketch falls back to `nested_body_recipe` (empty `rolled`, flips to `is gone`), and pressing Edit Sketch again flips back to clean.
- **`RolledBackWalkUpIntersect`** (`Box 1 -> Intersect 1 (disjoint)`, rolled back before `Intersect 1`) and **`RolledBackWalkUpCutRemovesEdgeIntersect`** (`Box 1 -> Cut 1 (removes edge) -> Intersect 1`, rolled back before `Intersect 1`):
  - `used` (`Extrude 1` in Part 2) walks past Part 1's rollback bar into `Intersect 1` and reads **`Sketch 1 (waiting for Intersect 1)`**, disagreeing with Part 1's rolled-back stock (`Box 1` / `Cut 1`).
  - `free` (`Sketch 1`) walks past Part 1's rollback bar via `nested_body_recipe` into `Intersect 1`, which has no history row or failure entry while Part 1 is rolled back, so `free` reads **`Sketch 1 (failed): Box 1 edge (front / right) is gone.`** (wrong under both rolled-back and unrolled expectations; `free != used`).

### Why Law V (h) alone cannot resolve those 3 pairs — ruling needed

Passing `&rolled` to `failed_support_in`/`evaluated_support_ids` alone does not change `nested_recipe` (`combine.rs:813`), `tagged_solid_of`, or `build_history`. Even changing `nested_recipe` alone to pass `&rolled` for free sketches would make `RolledBackWalkUpFillet200` (`free` = `clean` = `used`) and `rollback_sketches` clean, while leaving `RolledBackWalkUpIntersect` (`free` = `clean`, `used` = `waits for Intersect 1`) and `RolledBackWalkUpCutRemovesEdgeIntersect` (`free` = `is gone`, `used` = `waits for Intersect 1`) with `free != used`.

Ruling options for the architect:
1. **Accept Law V (h) for non-rolled-back documents now** (all 54 non-rolled-back pairs = 108/108 cells clean and `free == used`, fixing Findings 1a, 1b, and 2), and track the pre-existing cross-part rollback walk-up policy separately.
2. **Also pass `&rolled` in `nested_recipe` (`app/src/combine.rs:813`) for free projected sketches** (fixes `RolledBackWalkUpFillet200` and `rollback_sketches` exit flicker, while keeping Part 2's `tagged_solid_of`/`build_history` unrolled — meaning `free` follows the rolled-back stock and `used` in another part follows the unrolled document).
3. **Thread `rolled` through `nested_body_recipe`, `tagged_solid_of` (displayed cross-part roots), and `build_history`** so both `free` and `used` follow the rolled-back stock while Part 1 is rolled back (more than Law V (h)'s one answer and app readers).

## 3. Additional finding during candidate verification (`refresh::tests::orders::`)

In the first pass of the candidate Law V (h) patch (where `failed_support_in` only consulted `row_of(id)`), `refresh::tests::orders::a_first_solid_that_cannot_build_in_every_order` and `a_part_with_two_causes_in_every_order` **failed** (`r3-order-fail.txt`): during a transient in-flight round before `Extrude 1`'s `History` arrived, `self.history.row(Extrude 1)` was `None`, so `failed_support_in(Plane 1)` returned `None` and `Plane 1` / `Sketch 2` / `Sketch 3` / `Sketch 4` briefly displayed `(failed)` instead of `(checking)`.

Adding a `pending_failure: impl Fn(ItemId) -> bool` fallback to `Document::failed_support_in` (used only when `row_of(id)` is `None`, passing `|_| false` in `build_history` and `|k| self.failures.contains_key(&k)` in `app/src/combine.rs`, with reference planes expanding their `reference_ids()` before falling back to `pending_plane`) keeps `row_of(id)` authoritative whenever a history row exists (at rest, after `install_history`) while preserving `(checking)` during in-flight rounds. Both `orders` tests then passed (`r3-orders-fix.txt`, 2/2 in 84.44s). That version is archived in [law_v_h_candidate.diff](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/law_v_h_candidate.diff).

## 4. Commits and take-outs

- **Commits in round 3:** None (stopped at the Measure-first gate before committing).
- **Take-outs:** Not run (stopped before committing).

## 5. Window readings (before only)

Hidden private windows (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, private `SOLID_DATA_DIR` / `SOLID_LOCK_DIR`, each ended with `solid-remote <pid> quit`, confirmed gone with `pgrep` -> `NO_TRIALD_SOLID_RUNNING`), using Finding 1's free sketch copy (`review-ch/out-main/route-cut_removes_edge_fillet200-free.solid`, script [win_finding1.py](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/win_finding1.py), output [round3_window_before.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_window_before.txt)):

- **Before (`bde1a4fd`, 09:15:58–09:16:02 PST, 3/3 openings identical):**
  - Row: `Sketch 1 (waiting for Fillet 1)`
  - Sentence/panel: `Selected Sketch 1. Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (bottom / left). Two 200 mm fillets need 400 mm. Press Use Pick, then click the new flat face. ...`
  - Bar after Edit Sketch: `Pick: click an outline to edit it || Sketch 1 waits for Fillet 1, which failed: The face of Box 1 is 20 mm wide beside this edge, Box 1 edge (bottom / left). Two 200 mm fillets need 400 mm. Press Use Pick, then click the new flat face`
- **After:** Not run (stopped before committing).

## 6. Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline; times from `date`)

| Run | Start–End (PST) | Exit | Passed | Failed | Ignored | Seconds | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| Hidden windows before (`bde1a4fd`, 3 openings) | 09:15:58–09:16:02 | 0 | 3 | 0 | 0 | 4 | [round3_window_before.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_window_before.txt) |
| `round3_probe::measure_round3_routes` (`before`, `bde1a4fd`, 114 cells) | 09:28:11–09:29:52 | 0 | 1 | 0 | 0 | 89.92 | [r3-measure-before.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-measure-before.txt) |
| `round3_probe::measure_round3_routes` (`after`, first pass without `pending_failure`) | 09:32:18–09:34:09 | 0 | 1 | 0 | 0 | 91.59 | — (overwritten by final pass) |
| `refresh::tests::orders::` + `law_v::` (first pass without `pending_failure`, cancelled early after 2 `orders` failures) | 09:35:02–09:38:04 | — | 4 | 2 | 0 | — | [r3-orders-check.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-orders-check.txt) |
| `orders::a_first_solid_that_cannot_build_in_every_order` + `a_part_with_two_causes_in_every_order` (with `pending_failure`) | 09:40:14–09:41:55 | 0 | 2 | 0 | 0 | 84.44 | [r3-orders-fix.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-orders-fix.txt) |
| `round3_probe::measure_round3_routes` (`after`, with `pending_failure`, 114 cells) | 09:42:31–09:44:05 | 0 | 1 | 0 | 0 | 94.22 | [r3-measure-after.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-measure-after.txt) |
| `editor_entry::tests::law_v::` + `editor_entry::tests::jobs::` (with `pending_failure`, 42/42 `jobs_at_opening`) | 09:44:50–09:48:44 | 0 | 5 | 0 | 0 | 233.57 | [r3-goon-checks.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-goon-checks.txt) |

## 7. What was not run (stopped at Measure-first gate)

- Review CH's 120 random-order probe (`ch_orders_random`).
- Full `refresh::tests::orders::` suite beyond the two tests that failed in the first pass.
- Commits (model, app, tests, changelog), permanent route-table test, and Law V (h) take-out.
- After hidden windows (3 openings of Finding 1's free sketch).
- Final-head owed runs: whole `solid-model` crate (`cargo test --release --offline -p solid-model --no-fail-fast`), full `editor_entry::`, the seven source guards, and `tools/gate/volumes.sh`.

## 8. Repository state (`Sat Dec 19 09:49:20 PST 2026`)

`git log --oneline main..HEAD`:
```
bde1a4fd (HEAD -> entryomit1) entryomit1: update changelog for free and used sketches following a failed feature (N-496)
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
