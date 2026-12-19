Stopped at N-533 Rule 3 gate before any commit: of the six rolled-back walk-up cells, four pass Rule 3 (matching `main` at `842d7c3f` or right by hand) and the free rollback-sketch flip is identical on `main` and on head with (h), while two **`used`** cells (`RolledBackWalkUpIntersect` used and `RolledBackWalkUpCutRemovesEdgeIntersect` used) read `waits for Intersect 1` — neither our rolled-back hand class (`clean` / `is gone`) nor `main`'s (`is gone`). Importantly, those two cells come from accepted Stage 2 Round 1 Law V (c) in `build_history` (`9d252450`) evaluating unrolled Part 2 (`Extrude 1`), **not** from Law V (h) or `app/src/combine.rs` (the cut of N-524 would not change them). Nothing committed; worktree clean at `bde1a4fd`.

Report written: `Sat Dec 19 10:04:31 PST 2026`.

## 1. The six rolled-back cells: `main` (`842d7c3f`) vs head with Law V (h)

Merged into [round3_routes.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_routes.tsv) (columns `main_class`, `main_row`, `main_failure_sentence`, `main_advice`, `main_edit_bar`; standalone 6-row table [round3_main_rb.tsv](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_main_rb.tsv); logs [r3-main-rb.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-main-rb.txt) and [r3-head-flip.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-head-flip.txt)).

| # | Route (`on`) | Mode | Hand class (rolled-back stock) | `main` (`842d7c3f`) at rest | Head with (h) at rest | `main` edit bar | Head with (h) edit bar | Rule 3 check |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `RolledBackWalkUpFillet200` | `used` | `clean` | `is gone` (`Sketch 1 (failed)`) | **`clean`** (`Sketch 1`) | `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it` | `Pick: click an outline to edit it` | **PASS** (right by hand) |
| 2 | `RolledBackWalkUpFillet200` | `free` | `clean` | `is gone` (`Sketch 1 (failed)`) | `is gone` (`Sketch 1 (failed)`) | `Pick: click an outline to edit it` | `Pick: click an outline to edit it` | **PASS** (identical to `main`) |
| 3 | `RolledBackWalkUpIntersect` | `used` | `clean` | `is gone` (`Sketch 1 (failed)`) | **`waits for Intersect 1`** (`Sketch 1 (waiting for Intersect 1)`) | `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it` | `Pick: click an outline to edit it` | **STOP** (neither hand nor `main`) |
| 4 | `RolledBackWalkUpIntersect` | `free` | `clean` | `is gone` (`Sketch 1 (failed)`) | `is gone` (`Sketch 1 (failed)`) | `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it` | `Pick: click an outline to edit it` | **PASS at rest** (identical row/sentence/advice to `main`; edit ends rollback -> Law V (c)) |
| 5 | `RolledBackWalkUpCutRemovesEdgeIntersect` | `used` | `is gone` | `is gone` (`Sketch 1 (failed)`) | **`waits for Intersect 1`** (`Sketch 1 (waiting for Intersect 1)`) | `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it` | `Pick: click an outline to edit it` | **STOP** (neither hand nor `main`) |
| 6 | `RolledBackWalkUpCutRemovesEdgeIntersect` | `free` | `is gone` | `is gone` (`Sketch 1 (failed)`) | `is gone` (`Sketch 1 (failed)`) | `Sketch 1: Box 1 edge (front / right) is gone. Click the lost curve, then press Delete to remove it` | `Pick: click an outline to edit it` | **PASS at rest** (right by hand and identical row/sentence/advice to `main`) |

Exact text of the sentences/advice:
- On `main` (`842d7c3f`), **all 6 cells** read identically at rest:
  - Row: `Sketch 1 (failed)`
  - Sentence: `Sketch 1: Box 1 edge (front / right) is gone.`
  - Advice: `Sketch 1: Box 1 edge (front / right) is gone. Press Edit Sketch, click the lost curve, then press Delete to remove it`
- On head with (h):
  - Cells 2, 4, 6 (`free`) read identically at rest to `main`: `Sketch 1 (failed)`, `Sketch 1: Box 1 edge (front / right) is gone.`, `... Press Edit Sketch, click the lost curve, then press Delete to remove it`.
  - Cell 1 (`RolledBackWalkUpFillet200` `used`) reads clean (`Sketch 1`, no failure, no advice).
  - Cells 3 and 5 (`RolledBackWalkUpIntersect` `used`, `RolledBackWalkUpCutRemovesEdgeIntersect` `used`) read:
    - Row: `Sketch 1 (waiting for Intersect 1)`
    - Sentence: `Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume.`
    - Advice: `Sketch 1 waits for Intersect 1, which failed: The intersection is empty because the bodies share no volume. Press Use Pick, then click the new flat face`

### Free sketch flip between rest and Edit Sketch (`rollback_sketches`)

Measured on both `main` (`842d7c3f`, [r3-main-rb.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-main-rb.txt)) and head with Law V (h) ([r3-head-flip.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-head-flip.txt)), keeping `sk` in `app.s.rollback_sketches` so entering Edit Sketch keeps Part 1 rolled back:

- **`RolledBackWalkUpFillet200` (`free`, `rb=Some(3)->Some(3)->Some(3)`):**
  - `main`: `rest=(Sketch 1 (failed), Sketch 1: Box 1 edge (front / right) is gone.)` -> `edit=(Sketch 1, "", bar=Pick: click an outline to edit it)` -> `after_exit=(Sketch 1, "")`
  - Head with (h): **identical byte-for-byte**.
- **`RolledBackWalkUpIntersect` (`free`, `rb=Some(4)->Some(4)->Some(4)`):**
  - `main`: `rest=(Sketch 1 (failed), Sketch 1: Box 1 edge (front / right) is gone.)` -> `edit=(Sketch 1, "", bar=Pick: click an outline to edit it)` -> `after_exit=(Sketch 1, "")`
  - Head with (h): **identical byte-for-byte**.

So **yes**: a free sketch kept under rollback already flips from `is gone` at rest to clean in Edit Sketch on `main`, identically to head with (h).

### Why Cells 3 and 5 differ from `main` (for the architect's ruling)

1. Cells 3 and 5 are **`used`** sketches owned by `Extrude 1` (Part 2) via `Document::build_history` in `crates/model/src/document/history.rs`.
2. They already read `waits for Intersect 1` on `9d252450` / `95290bca` (accepted Stage 2 Round 1, Law V (c)) and `bde1a4fd` (Round 2). **Taking the cut of N-524 (reverting `app/src/combine.rs` to `main`'s) does not change Cells 3 or 5 at all.**
3. The difference is solely Law V (c) applied to `main`'s pre-existing unrolled cross-part build:
   - Part 2 (`Extrude 1`) is not rolled back; on both `main` and this branch, `attachment.rs:365` and `build_history` walk up with `&HashSet::new()` to Part 1's unrolled head `Intersect 1` (disjoint, `!can_pass`).
   - `main` (without Law V (c)) failed `Sketch 1` with the false `"is gone"` sentence (even with no rollback at all, on `NonPassingIntersectWalkUp` and `GoneCutRemovesEdgeIntersectDisjoint`).
   - This branch (with Law V (c)) makes `Sketch 1` wait for `Intersect 1` — which is true for unrolled Part 2 (`Extrude 1` really cannot build while it reads unrolled `Intersect 1`), and differs from our rolled-back-stock hand class (`clean` / `is gone`) only because Part 2 ignores Part 1's rollback (`rollwalk1`).
4. Stopping here obeys the literal gate of N-533 Rule 3 (*"Stop if any of the six is wrong by hand and is not what `main` says"*). If you rule that Cells 3 and 5 are Law V (c) acting on `rollwalk1`'s unrolled Part 2 (and therefore acceptable to record as today's baseline alongside the other four rolled-back cells), I will immediately proceed with the 4 commits, take-outs, 120 random orders, after-windows, and all final-head runs.

## 2. Commits, take-outs, and windows

- **Commits in this turn:** None (stopped at N-533 Rule 3 gate).
- **Take-outs:** Not run (stopped before committing).
- **Windows:** Only the 3 before openings on `bde1a4fd` from earlier in Round 3 ([round3_window_before.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/round3_window_before.txt), 3/3 reproduced Finding 1); after windows not run (stopped before committing).

## 3. Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline; times from `date`)

| Run | Start–End (PST) | Exit | Passed | Failed | Ignored | Seconds | Log |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `main-tree` (`842d7c3f`): initial build (failed on `Command::ExitSketch` typo in probe) | 09:56:24–10:00:51 | 101 | 0 | 0 | 0 | 267 | — (overwritten by passing run) |
| `main-tree` (`842d7c3f`): `main_rb_probe::measure_six_rolled_back_cells_on_main` (6 cells + 2 flip checks) | 10:01:23–10:02:14 | 0 | 1 | 0 | 0 | 7.67 (51 total) | [r3-main-rb.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-main-rb.txt) |
| Candidate Law V (h): `head_rb_probe::measure_six_rolled_back_cells_on_main` (6 cells + 2 flip checks) + tree restore | 10:03:33–10:04:11 | 0 | 1 | 0 | 0 | 9.01 (39 total) | [r3-head-flip.txt](file:///private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/r3-head-flip.txt) |

## 4. What was not run (stopped at N-533 Rule 3 gate)

- Commits (model, app, tests, changelog) and the route-table test.
- Take-outs for Law V (h) and `pending_failure`.
- Review CH's 120 random orders.
- After hidden windows on Finding 1's free sketch.
- Final-head runs: whole `solid-model` crate, `editor_entry::`, whole `refresh::tests::orders::`, seven source guards, `tools/gate/volumes.sh`.

## 5. Repository state (`Sat Dec 19 10:04:31 PST 2026`)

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
