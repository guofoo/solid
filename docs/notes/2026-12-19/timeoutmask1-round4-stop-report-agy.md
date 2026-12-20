# timeoutmask1, round 4: stop report — poll counts vary from run to run (decision N-553)

- **Status:** **STOPPED before changing any code or test** per the N-553 stop rule (*"If the number of polls of one build is not the same from run to run, say so with the counts of 20 runs before changing anything, and stop: then the seam has to sit elsewhere and I rule again."*).
- **Start / end (`date`):** `Sat Dec 19 15:12:23 PST 2026` / `Sat Dec 19 15:17:42 PST 2026`
- **Branch / HEAD:** `timeoutmask1` at `263abddd` (only `git merge main` on top of `cfb47caf`; no code or test changed)
- **Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP`
- **Report folder:** `/private/tmp/claude-501/s/283008210176/scratchpad/agy/timeoutmask1/`
- **Evidence beside this report:** `round4_polls_20runs.tsv`, `r4_polls_20runs.log`, `progress.md`

---

## 1. Merge with `main`

Ran `git merge main --no-edit` (`aa779c81` into `cfb47caf`) -> commit `263abddd` (`Merge branch 'main' into timeoutmask1`), **zero conflicts** (`Merge made by the 'ort' strategy.`).

- **Files under `crates/engine/src` or `vendor/` touched by the merge:**
  - `crates/engine/src/shell.rs` (+106/-17, from `main` cleanly with no conflict; untouched by `timeoutmask1`).
  - Nothing under `vendor/`.
- Other files brought from `main`: `CHANGELOG.md` (auto-merged cleanly), `crates/engine/tests/finish.rs`, `crates/engine/tests/shell_openings.rs`, `docs/DECISIONS.md`, and `docs/notes/2026-12-19/`.

---

## 2. 20-run poll counts (`BuildBudget::expired()`) — why we stopped

Before editing any kept source or test, a temporary `#[cfg(test)]` counter (`polls: Cell<usize>`) incremented on every call to `BuildBudget::expired(&self)` (`crates/engine/src/mesh_engine.rs:84`) was run 20 consecutive times on an idle machine for each build of the four tests (`r4_polls_20runs.log`, `round4_polls_20runs.tsv`), then immediately reverted (`git checkout -- crates/engine/src/mesh_engine.rs`, `git status --short` empty).

| Door | Recipe | Min `P` | Max `P` | Equal across 20 runs? | 20-run counts | Calls `engine.rs:ask(..., Some(stop))`? |
| --- | --- | ---: | ---: | --- | --- | --- |
| `exact_until` | `torus_50_15` | **3** | **4** | **no** | `[4, 3, 4, 3, 3, 3, 4, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]` | yes (`exact.rs:235` `display_properties`) |
| `exact_until` | `chamfer_width_box_25mm` | 15 | 15 | yes (quiet) | `[15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15]` | yes (`finish_width::shortage` `entities_cancellable`) |
| `exact_until` | `hole_counterbore_inverted` | 3 | 3 | yes | `[3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]` | no |
| `exact_until` | `loft_circle_to_rect` | 2 | 2 | yes | `[2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]` | no |
| `exact_until` | `hole_off_body` | 3 | 3 | yes | `[3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]` | no |
| `build_named` | `named_chamfer_25mm` | 34 | 34 | yes (quiet) | `[34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34]` | yes (`Plate` `display_properties`/`entities` + `Chamfer` `entities`) |

### Root cause (every poll site accounted for)

`exact_until` (`crates/engine/src/mesh_engine.rs:165`) passes `bounded_stop = || stop() || deadline.expired()` into `exact.build`, which passes it as `cancelled: Option<&dyn Fn() -> bool>` into `vendor/csg_brep_model/src/engine.rs:389-393` (`Engine::ask`):

```rust
loop {
    match answer.recv_timeout(Duration::from_millis(5)) {
        Ok(a) => return a,
        Err(RecvTimeoutError::Disconnected) => return Err(gone()),
        Err(RecvTimeoutError::Timeout) => {
            if cancelled.is_some_and(|c| c()) { ... }
```

Every 5 ms of **wall time** spent waiting for the B-rep worker thread invokes `cancelled` -> `bounded_stop` -> `BuildBudget::expired()`.

- **`torus_50_15`:** `Round::identify` matches it (`exact.rs:205`), so it skips `recipe::lower` and has exactly **3 deterministic polls**:
  1. `exact.rs:237`: `check_cancelled(stop)?` after `display_properties`
  2. `exact.rs:245`: `check_cancelled(stop)?` after analytic `primitive.mesh`
  3. `mesh_engine.rs:169`: `let expired = deadline.expired();` after `exact.build` returns
  - Plus **0, 1, 2, ... wall-clock polls** inside `exact.rs:235` (`worker.display_properties` -> `engine.rs:390` `recv_timeout(5ms)`). When `display_properties` finishes in `< 5 ms`, `P = 3`; when it takes `5–10 ms`, `P = 4`; under load (e.g. four parallel cargo builds or a slower node), `P` increases with wall time.
- **`chamfer_width_box_25mm` and `named_chamfer_25mm`:** both also call `engine.rs:ask(..., Some(stop))` (`entities_cancellable` / `display_properties`). They were constant (`15` and `34`) on these 20 quiet runs only because every worker `ask` finished in `< 5 ms`; under load (such as the required 40 loaded runs with four parallel cargo runs), any `ask` taking `>= 5 ms` adds wall-clock `recv_timeout(5ms)` polls and changes `P` on those builds too.
- **`hole_counterbore_inverted` (3), `loft_circle_to_rect` (2), `hole_off_body` (3):** fail during lowering before any `engine.rs:ask` call, so their poll counts are purely deterministic.

### Consequence for the proposed seam (for the architect's ruling)

If `BuildBudget`'s test maker counts every call to `BuildBudget::expired()`:
1. `P` is not equal across runs (already fails `torus_50_15` 3 vs 4 on an idle machine, and will fail `chamfer_width_box_25mm` / `named_chamfer_25mm` under load).
2. A probe run measuring `P` and a follow-up build expiring at `N = P` (intended to fall at the post-attempt `let expired = deadline.expired();` check) can disagree: if the follow-up build incurs one more `recv_timeout(5ms)` poll than the probe, expiry fires inside `ask` (`TimedOut`); if it incurs one fewer `recv_timeout(5ms)` poll than the probe, `N = P` is never reached and `expired` stays `false`.

Possible seams for the architect to rule on (none implemented):
- **Post-attempt expiry maker on `BuildBudget` (no `vendor/` change):** a `#[cfg(test)]` mode on `BuildBudget` that stays un-expired during `exact.build` (`bounded_stop`) and expires specifically at the post-attempt check `mesh_engine.rs:169` (and at `build_named`'s `resolve_timed_out` check `mesh_engine.rs:367`), paired with a separate deterministic sweep over host checkpoints (where `N`-th poll stops inside lowering/validation) — or expiring at the post-attempt check for "late truth" and at poll `1..=K` for early stops.
- **Exclude `engine.rs:390` `recv_timeout` polls from the counted seam (touches `vendor/csg_brep_model`):** distinguish deterministic checkpoints from the 5 ms wall-clock wait loop in `Engine::ask`, so `P` counts only deterministic checkpoints + the post-attempt check (`torus_50_15` = 3, `chamfer_width_box_25mm` = 15, `named_chamfer_25mm` = 34 under any load).

---

## 3. Four tests before / after, maker, take-outs, 80 runs, and suites — not run due to stop rule

- **Maker:** not added (stopped before changing code).
- **Four tests before / after:** unchanged at `263abddd` (`crates/engine/tests/timeoutmask.rs:76-99, 121-142, 163-181`, `crates/engine/src/mesh_engine.rs:1352-1420`).
- **Take-outs:** not run (stopped before changing code).
- **80 runs (40 loaded + 40 alone):** not run (stopped before changing code).
- **Engine whole crate and 7 app guards:** not run (stopped before changing code).
- **App window:** not started.

---

## 4. Git state and times

- **`git log --oneline --first-parent cfb47caf..HEAD`:**
  ```
  263abddd Merge branch 'main' into timeoutmask1
  ```
- **`git status --short`:** *(empty)*
- **Times (`date`):**
  - Round 4 start & `git merge main`: `Sat Dec 19 15:12:23 PST 2026`
  - 20-run poll-count probe complete, probe reverted, stopped: `Sat Dec 19 15:17:42 PST 2026`
