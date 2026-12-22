# `propswrap1` round 3 on `propswrap1b`: the worker's two reasons in the settle table. The engineer's report (agy, Gemini Neon), 2026-12-22

Saved by the architect at its end (the engineer of rounds 1 and 2 in its own conversation, 09:35 to 10:01), verbatim from its `report4.md`. Head `ee9b125f` on `propswrap1b`, worktree `.worktrees/new/reviewP`. The message it answers is `propswrap1-round3-message.md` (decision N-680).

---

# `propswrap1b` follow-up hand-back (`ee9b125f`, 2026-12-22)

Only `app/src/mass_properties/settle.rs` changed (`+32/-6` lines, commit `ee9b125f`). No layout fault was found; no other file was touched.

---

## 1. The two reasons in `SETTLE_OUTCOMES` (`app/src/mass_properties/settle.rs`)

### `Approximation::WorkerStart`
- **Engine's own words:** `"the exact worker could not start"` (`crates/engine/src/approximation.rs:67`). In Properties (`MeasureState::About` at `app/src/combine.rs:124`), `build_state` reads:
  - `"approximate: the exact worker could not start"`
  - *(This text previously lived under `Approximation::Explained(...)` on `8ed0cde8`; replaced that former `"the exact worker could not start"` row with `key: "WorkerStart"` in the `enum Approximation` section.)*
- **Rebuild button beside it:** **`false`**. `State::panel_rebuild_target` (`app/src/combine.rs:397–403`) requires `exact_given_up(id)` → `Mesh::exact_given_up` → `Approximation::given_up` (`crates/engine/src/approximation.rs:34–40`), which returns `Some(...)` only for `TimedOut | Stuck | Watchdog` and `None` for `WorkerStart` and `WorkerStopped(_)`.
- **Size and mass notes hide (`failed`):** **`false`**. In `crates/engine/src/display_worker.rs:378`, `Ok(mesh) => *mesh = settled(mesh.clone(), Approximation::WorkerStart)` settles a published preview mesh, so `self.failures` has no entry for the body and `size_note_slot` / `mass_note_slot` remain visible (`app/src/refresh.rs:1322–1325`).

### `Approximation::WorkerStopped(Arc<str>)`
- **Every text it can carry, from the engine's sources:**
  - `Approximation::WorkerStopped` is constructed in one place in production code: `Shared::on_exit(&self, name: &str, exit: Exit)` (`crates/engine/src/display_worker.rs:77–91`), which formats `format!("The {name} {exit}")`.
  - `on_exit` has two callers in `crates/engine/src/display_worker.rs`: `"display preview"` (line 160) and `"display refinement"` (line 363).
  - `solid_worker::Exit` (`crates/worker/src/lib.rs:12–23`) has two variants: `Exit::Stopped` → `"worker stopped"` and `Exit::Panicked` → `"worker panicked"`.
  - All four possible strings were given their own rows in `SETTLE_OUTCOMES` (formatted via `MeasureState::About` as `"approximate: ..."`):
    1. `WorkerStopped`: `"approximate: The display refinement worker panicked"`
    2. `WorkerStoppedRefinementStopped`: `"approximate: The display refinement worker stopped"`
    3. `WorkerStoppedPreviewPanicked`: `"approximate: The display preview worker panicked"`
    4. `WorkerStoppedPreviewStopped`: `"approximate: The display preview worker stopped"`
- **Rebuild button beside it:** **`false`** (same `Approximation::given_up` check as `WorkerStart`).
- **Size and mass notes hide (`failed`):** **`false`** for `Approximation::WorkerStopped`. In `crates/engine/src/display_worker.rs:93–96`, `Some(mesh) => Ok(settled(mesh, reason.clone()))` settles an existing preview mesh so `size_note_slot` and `mass_note_slot` stay visible; the `None` branch returns `Err(BuildError::new(message))` (a regular failed refusal without `Approximation::WorkerStopped` or `"approximate: "`, already covered by `RefusalFailedShort`).

---

## 2. What each does to the panel, and the complete Law 4 list

Measured directly by `mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones` across all 5 body shapes and all 3 window widths (`483`, `1320`, `1600`):

| Row key | `build_state` text | Lines at least window (`483`, `bs_w = 220.0`) | Lines in new window (`1320`, `bs_w = 220.0`) | Field movement on settle |
| --- | --- | --- | --- | --- |
| `WorkerStart` | `"approximate: the exact worker could not start"` | 2 | 2 | `0.00 px` (`0` rows) |
| `WorkerStopped` | `"approximate: The display refinement worker panicked"` | 2 | 2 | `0.00 px` (`0` rows) |
| `WorkerStoppedRefinementStopped` | `"approximate: The display refinement worker stopped"` | 2 | 2 | `0.00 px` (`0` rows) |
| `WorkerStoppedPreviewPanicked` | `"approximate: The display preview worker panicked"` | 2 | 2 | `0.00 px` (`0` rows) |
| `WorkerStoppedPreviewStopped` | `"approximate: The display preview worker stopped"` | 2 | 2 | `0.00 px` (`0` rows) |

All five take **2 rows** (`<= 3`-row base capacity of `build_state_row`'s `74 px`) at both `483` and `1320` (and `1600`), so **none of them moves any field** (`0.00 px` across all 5 body shapes).

### Complete list of settles that still move a field under Law 4 (unchanged)

For **53 of the 59** settle outcomes (including `Exact`, `WorkerStart`, all four `WorkerStopped` texts, `RefusalFailedShort`, `RefusalRecoveredShort`, `TimedOut`, `General`, `CurvedRibContact`, `TriangleBudget`, `Triangles`, `Volume`, `Finish`, `Shell`, `MeshOnly`, `Panicked`, and all 34 remaining `explain(...)` / `unsupported(...)` / loft reasons), **no field moves (`0.0 px`)**. Only the 6 outcomes whose `build_state` exceeds `main`'s 3-line base (8 lines on failure) still move fields, always downward once by whole rows (`19.2 px` each) and never upward:

| Settle outcome (`build_state` exceeds 3 lines / 8 failed) | Ordinary & 3-row (`box3` / `99999` Extrude) | 4-row preview (`hugebox` shrinking to 3-row) |
| --- | --- | --- |
| 4-row `Approximation::Explained(...)` | `+19.2 px` (`+1` row) | `+19.2 px` (`+1` row) |
| `Approximation::Watchdog` (6 lines beside `Rebuild`) | `+57.6 px` (`+3` rows) | `+57.6 px` (`+3` rows) |
| `Approximation::FinishDetail` (6 lines with kernel detail) | `+57.6 px` (`+3` rows) | `+57.6 px` (`+3` rows) |
| `Approximation::Stuck` (7 lines beside `Rebuild`) | `+76.8 px` (`+4` rows) | `+76.8 px` (`+4` rows) |
| `RefusalRecoveredLong` (7 lines on a recovered body) | `+76.8 px` (`+4` rows) | `+76.8 px` (`+4` rows) |
| `RefusalFailedLong` (14 lines vs 8-line failed base) | `+115.2 px` (`+6` rows; `+76.8 px` / `+4` rows on 3-row preview) | `+19.2 px` (`+1` row; preview already held `+5` rows) |

---

## 3. Laws hold: table counts before and after

- **Settle table (`mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones`):**
  - **Before (`079fd486`):** `825` rows (`441` Law 3, `384` Law 4; `55` outcomes × `5` shapes × `3` widths).
  - **After (`ee9b125f`):** **`885` rows** (`477` Law 3, `408` Law 4; `59` outcomes × `5` shapes × `3` widths) — **all 885 green (`0 failed`)**.
- **Wrap table (`mass_properties::wrap::every_properties_label_wraps_whole_at_every_width`):**
  - **Before and after:** **`108` cells** — **all 108 green (`0 failed`)**; all 3 `mass_properties::wrap::` tests green.

---

## 4. Take-out (red, restored, green)

- **Removed:** the `WorkerStopped` row in `app/src/mass_properties/settle.rs`.
- **Red (`mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table`):** exit `101`, `0 passed; 1 failed; 0 ignored` (`0.05s`).
  - Panic line:
    ```
    thread 'mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table' (335165906) panicked at app/src/mass_properties/settle.rs:470:5:
    engine approximation reasons missing from SETTLE_OUTCOMES:
    Approximation::WorkerStopped
    ```
- **Restored (`git checkout -- app/src/mass_properties/settle.rs`):** exit `0`, `1 passed; 0 failed; 0 ignored` (`0.04s`).

---

## Every run (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time)

| Run | Started (`date`) | Count | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| `mass_properties::settle:: mass_properties::wrap:: --nocapture` (first build on `propswrap1b`) | Tue Dec 22 09:37:57 PST 2026 | 1 | 0 | 5 / 0 / 0 | 78 (build 71s, test 6.37s) |
| `mass_properties::settle:: --nocapture` (read exact table counts) | Tue Dec 22 09:39:50 PST 2026 | 1 | 0 | 2 / 0 / 0 | 2 (test 2.01s) |
| `mass_properties::settle::settle_keeps_fitting_panels_still_and_only_grows_non_fitting_ones --nocapture` (temporary 1-line `bs_rows` measurement, removed before commit) | Tue Dec 22 09:40:17 PST 2026 | 1 | 0 | 1 / 0 / 0 | 8 (test 1.69s) |
| Take-out: `mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table` (`WorkerStopped` removed) | Tue Dec 22 09:41:13 PST 2026 | 1 | 101 | 0 / 1 / 0 | 5 (test 0.05s) |
| Take-out restored: `mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table` (`ee9b125f`) | Tue Dec 22 09:41:45 PST 2026 | 1 | 0 | 1 / 0 / 0 | 5 (test 0.04s) |
| **Owed (`ee9b125f`):** `mass_properties::` whole | Tue Dec 22 09:42:21 PST 2026 | 0 | 0 | 44 / 0 / 0 | 663 (test 662.39s) |
| **Owed (`ee9b125f`):** all 25 filters of `notes/app-source-guards.txt` | Tue Dec 22 09:53:55 PST 2026 | 0 | 0 | 136 / 0 / 0 | 412 (test 411.75s) |

---

## What was not run and why

- No hidden windows were started (`prompt4.txt`: "No window is needed for this round"; no layout or production code changed).
- Whole crates (`solid`, `solid-model`, `solid-engine`), `demos/*.sh`, `tools/gate/volumes.sh`, and `refresh::tests::bar_fit::` were not run: `prompt4.txt` owed only `mass_properties::` and `notes/app-source-guards.txt`, and only `app/src/mass_properties/settle.rs` changed.

---

## Git state and running processes

`git log --oneline -3`:
```
ee9b125f propswrap1: add WorkerStart and WorkerStopped rows to settle table
c50b0752 ready19a with propswrap1 round 2's own change (8ed0cde8..079fd486) alone, one parent, as e673b960 holds it on ready17
d5fde6cb Trial: main (5588a05f) with shelldrop1 (1d022eca) on main as it stands (1d022eca), for its review and its whole run
```

`git status --short`: *(empty — clean worktree on `ee9b125f`)*

Running processes / tasks: Nothing of mine is still running (zero background tasks, zero timers, zero hidden windows, zero test processes in this worktree).
