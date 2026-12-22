# Review DL: `propswrap1` round 3 (`ee9b125f`) on the batch `31465347`. The report (a fresh Opus reviewer), 2026-12-22

Saved by the architect on its arrival (about 10:43), verbatim: the hand-back is the only copy of an Opus reviewer's report. The brief it answers is `review-dl-propswrap1-r3-brief.md` (decision N-685). Worktree `.worktrees/new/reviewS`, 10:23 to 10:41.

---

Clean

Review DL: `propswrap1` round 3 (`ee9b125f`, `git diff c50b0752 ee9b125f`, one file `app/src/mass_properties/settle.rs`, +32/-6), read and run on the batch `31465347` in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewS`. Reviewer: Opus, fresh, wrote none of it. Window 10:23:50 to 10:41:16 PST (from `date`).

## Findings

**Against this round: none.** All five rows match the engine. The texts are complete and the `rebuild` and `failed` flags are right. Nothing the table held before was lost. The counts are right: 59 outcomes and 885 rows, of which 477 are law-3 rows and 408 law-4 rows, all green. The comment "All 16 variants" is right too: the enum has 16.

**Observations (not against this round):**

- **O1. Three of the five rows are not held by the guard.** These are the `WorkerStopped` texts other than the one keyed `WorkerStopped`. Taking any one of them out leaves the guard green, as does a third `on_exit` name added in the engine. The reason is that the guard requires only a row keyed with each enum variant's name, and it never reads `on_exit`'s callers or `solid_worker::Exit`. This is the class of texts the engine composes, already queued as `propsrows1` item 2. The engineer said the same thing implicitly: they took out one row only, the keyed one.
- **O2. The guard truncates each engine file at its first `#[cfg(test)]`.** The line is `app/src/mass_properties/settle.rs:428`, `text.split("#[cfg(test)]").next()`. That marker is not always the start of a test module: it can be an attribute on a field or an item. So the guard reads:
  - `crates/engine/src/display_worker.rs` only to line 44 of 617 (the marker at 45 is on a struct field). Both `on_exit` call sites (160, 363) and the `WorkerStart` site (378) are past that point.
  - `crates/engine/src/mesh_engine.rs` only to line 91 of 2754.
  - `crates/engine/src/lib.rs` to line 45 of 723.
  - `crates/engine/src/exact.rs` to line 136 of 1073.
  - `crates/engine/src/sketch_holes.rs` to line 85 of 486.

  I wrote a scanner (`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dl/notes/hidden.py` and variants) that replicates the guard over whole files. Today it finds 37 `explain(` / `unsupported(` / `Approximation::Explained(` literals, all in the table, and none beyond any file's first `#[cfg(test)]`. So nothing is hidden today, but a new literal reason added past line 91 of `mesh_engine.rs`, for example, would not be seen. This code is from rounds 1 and 2, not this diff. I suggest giving it to `propsrows1` item 2 ("the guard is made to see the class").
- **O3. `failed: true` refusals from the same machinery are covered only by `RefusalFailedShort` and are not listed.** When a worker exits with no preview, `on_exit` gives `Err(BuildError::new("The display … worker stopped|panicked"))`. When the preview worker cannot start, `start_error` gives "The display worker could not start: {io error}". These are refusals, not approximations, and they are short. Not this round's scope; noted for completeness.

## Item 1: the five rows against the engine's sources

**Complete list of texts: yes, four for `WorkerStopped` and one for `WorkerStart`.**
- **Where `WorkerStopped` is made.** Outside test code it is made in one place only: `Shared::on_exit`, `crates/engine/src/display_worker.rs:77-103`, which formats `format!("The {name} {exit}")` and builds `Approximation::WorkerStopped(message)` at line 91. The other constructions are in test code: `final_answers.rs` is `#[cfg(test)] mod` (`lib.rs:48-49`), and `mesh_engine.rs:1690` sits after its `#[cfg(test)]` at 1650.
- **Names `on_exit` is called with.** Two: `"display preview"` (`display_worker.rs:160`) and `"display refinement"` (`display_worker.rs:363`). No other callers anywhere in `crates/` or `app/`.
- **Words of the worker's `Exit`.** Two: `Exit::Stopped` gives "worker stopped" and `Exit::Panicked` gives "worker panicked" (`crates/worker/src/lib.rs:12-24`).
- **The table.** Its four rows are exactly the 2 × 2 products, each prefixed "approximate: " (by `MeasureState::About`, `app/src/combine.rs:123`), with the capital "The" the engine writes.
- **`WorkerStart`.** It is made only at `display_worker.rs:378-379`; its words are "the exact worker could not start" (`approximation.rs:67`). The row's text is "approximate: the exact worker could not start". Correct.

**`rebuild` is false for both: correct.**
- `panel_rebuild_target` (`app/src/combine.rs:397-403`) requires `exact_given_up(id)`.
- That is `Mesh::exact_given_up` (`approximation.rs:128-130`), which reads `Approximation::given_up` (`approximation.rs:34-40`). It is `Some` only for `TimedOut`, `Stuck` and `Watchdog`.
- Its fallback, `BuildError::given_up` (`crates/engine/src/lib.rs:649-651`), reads only `BuildErrorKind::Refused(reason)`. In the `Err` branch, `WorkerStart` goes into `exact_failure`, not `kind`, so the fallback is `None` as well.
- The tree row (`app/src/combine/tree.rs:136`) gets no "(not exact: …)" mark either.

**`failed` is false for both: correct.**
- `app/src/refresh.rs:1320-1325` hides `size_note_slot` and `mass_note_slot` only when `self.s.failures` has the item and the history has no recovered mesh.
- Both reasons reach the panel only on an `Ok(mesh)` settled preview: `settled(mesh, reason)` at `display_worker.rs:94` and `:378`. So the body is in `bodies`, not `failures`.
- The no-preview cases are plain `BuildError` refusals without these reasons (see O3).

**What a person sees with "the exact worker could not start", and what they can do** (this is `main`'s behaviour, not the round's):
- **When it happens.** The display worker's refinement thread could not be spawned, for example because the OS thread limit was reached. Each body keeps its triangle preview.
- **What Properties shows.** "about" figures: "about X x Y x Z mm, about V mm3", "Mass about …", and the area and centre note marked "(approximate)". Below them the build state reads "approximate: the exact worker could not start". There is no Rebuild button beside it.
- **The tree.** The row shows its plain name, with no "(not exact: …)" mark.
- **Status line.** No message: `WorkerStart` does not set `Shared::failure`, so `take_failure()` returns `None`. The worker is also not "stopped", so the app does not replace it.
- **What they can do.**
  - Rebuild from the row's right-button menu (offered on every row of a part, `app/src/tree_menu.rs:134-136`), or press Ctrl+B (`app/src/commands.rs:21`).
  - Or make any edit to the part.
  - Each of these submits a new job. The preview loop keeps `refiner` as `None` after a failed spawn, so the next job that needs refinement tries the spawn again (`display_worker.rs:357`).
- **The gap.** Nothing in the panel tells the person that Rebuild may help. The panel offers Rebuild only for time-outs.

## Item 2: the row the round replaced

- **Where the old row came from.** The row keyed "the exact worker could not start" (text "approximate: the exact worker could not start", `rebuild: false`, `failed: false`) was made for `Approximation::Explained("the exact worker could not start")`. That was at `display_worker.rs:367` on `8ed0cde8`.
- **What `main` did.** It replaced that construction with `Approximation::WorkerStart`, which has the same words (`approximation.rs:67`). On `c50b0752` no `explain(`, `unsupported(` or `Explained(` literal with those words is left (checked with `git grep`).
- **What the new row holds.** The `WorkerStart` row has the same text and flags. The guard's literal check would still be satisfied by it if such a literal came back.
- **The `Explained` row.** It is unchanged (same wall text and flags). It moved from before the old row to after the four `WorkerStopped` rows, and the "Every explain(...)" section comment moved below it. That is now correct, because `Explained` is the 16th enum variant.
- **Counts.** Rows keyed in the table: `c50b0752` has 55, `ee9b125f` 59, `31465347` 59 (counted with `git show … | grep -c '^        key:'`). That is 55 − 1 + 5 = 59.
  - Settle rows on the batch: `[settle-table] total=885 (law3=477, law4=408), failed=0` (run 2).
  - 825 before is 55 × 5 shapes × 3 widths. I did not rebuild `c50b0752` to see it printed.
  - The split agrees with the arithmetic: 4 net outcomes × 9 law-3 cells = +36 (441 → 477), and 4 × 6 law-4 cells = +24 (384 → 408).
- **Nothing lost.**

## Item 3: take-outs

Each was done alone with `/usr/bin/sed -i ''`, the guard run, and the file restored with `git checkout --`. `git status --short` was empty after each one. Filter: `mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table`. Each log shows "Compiling solid" (or the engine as well), so each was a real rebuild.

| Take-out | Result | Panic line |
| --- | --- | --- |
| `WorkerStart` row (lines 142-147) | **red**, exit 101 | `panicked at app/src/mass_properties/settle.rs:472:5: engine approximation reasons missing from SETTLE_OUTCOMES: Approximation::WorkerStart` |
| `WorkerStopped` row (refinement panicked, 150-155) | **red**, exit 101 | `panicked at app/src/mass_properties/settle.rs:472:5: … Approximation::WorkerStopped` |
| `WorkerStoppedRefinementStopped` (156-161) | green, exit 0 | none (O1) |
| `WorkerStoppedPreviewPanicked` (162-167) | green, exit 0 | none (O1) |
| `WorkerStoppedPreviewStopped` (168-173) | green, exit 0 | none (O1) |
| A third `on_exit` name, added after `display_worker.rs:103` | green, exit 0 | none: **the guard does not see it** (O1; queued in `propsrows1` item 2) |

The added line was `#[allow(dead_code)] fn probe_exit(&self) { self.on_exit("display probe", Exit::Stopped) }`. The guard has no needle for `on_exit`: it scans only `explain(`, `unsupported(` and `Approximation::Explained(` (`settle.rs:430`). It would also cut `display_worker.rs` off at line 44 (O2).

The engineer's take-out panicked at line 470; mine panicked at 472. Both are the `assert!` at the same place: line numbers differ by the two lines between their tree and the batch's. The message is the same.

## Item 4: runs, on the batch

All with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, `--release --offline -p solid --bin solid`, one at a time.

| # | Start (`date`) | Count before | Filters | Exit | Passed / failed | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 10:25:43 | 0 | `mass_properties::settle:: mass_properties::wrap::` | 0 | 5 / 0 | 6 (test 6.10) |
| 2 | 10:26:01 | 0 | `mass_properties::settle::settle_keeps --nocapture` (to read the counts) | 0 | 1 / 0 | 2 (test 1.64) |
| 3 | 10:26:20 | 0 | guard, `WorkerStart` taken out | 101 | 0 / 1 | 7 |
| 4 | 10:26:32 | 0 | guard, `WorkerStopped` taken out | 101 | 0 / 1 | 5 |
| 5 | 10:26:44 | 0 | guard, refinement-stopped taken out | 0 | 1 / 0 | 5 |
| 6 | 10:26:53 | 0 | guard, preview-panicked taken out | 0 | 1 / 0 | 4 |
| 7 | 10:27:02 | 0 | guard, preview-stopped taken out | 0 | 1 / 0 | 4 |
| 8 | 10:28:03 | 0 | guard, third `on_exit` name in the engine | 0 | 1 / 0 | 13 (engine rebuilt) |
| 9 | 10:28:28 | n/a | `--no-run` rebuild of the restored tree (no tests) | 0 | n/a | 11 |
| 10 | 10:28:46 | 0 | `mass_properties::` (whole module) | 0 | **46 / 0** (1645 filtered) | 743 (test 741.87) |

Notes on the runs:
- **Run 2, the law-4 growth list.** It is unchanged in kind: only `Explained` (+1 row), `FinishDetail` (+3), `Watchdog` (+3), `Stuck` (+4), `RefusalRecoveredLong` (+4) and `RefusalFailedLong` (+6, or +4 / +1 on the long-figure shapes) move a field. None of the five new keys appears. This matches the engineer's list.
- **Run 10.** It is longer than the 600 s cap of a foreground call, so I started it as a background task and waited for its completion notice. I started no cargo command until it ended; the only other calls in that time were read-only (`sed -n`, `grep`).
- **Module count.** 46 tests, against the engineer's 44 on `propswrap1b`. The batch carries another branch's additions to `app/src/mass_properties/about.rs` (+434 lines).
- **Pre-check logs.** `precheck-guards.log` shows `mass_properties::` and the 25 guard filters on this tree: 182 passed, 0 failed in 777.98 s. That includes both settle tests and the three wrap tests. As asked, I did not repeat the guards.

## Item 5: anything else in the diff

- The comment change from 14 to 16 variants is correct.
- The new comment ("All four texts `Shared::on_exit` × `solid_worker::Exit` can place in `Approximation::WorkerStopped`") is accurate.
- Keys are unique. The `WorkerStopped` key is needed by the guard. The other three keys are descriptive, but the guard does not check them (O1).
- No other file changed in the round.
- Nothing else found.

## Probes not run, and why

- I did not rebuild `c50b0752` to see 825 / 55 printed: the arithmetic and `git show` row counts agree.
- I did not take out a third `Exit` variant: same class as the third `on_exit` name, and the guard reads nothing under `crates/worker` at all.
- I did not plant a literal `explain("…")` past an early `#[cfg(test)]` to turn O2 into a passing-guard demonstration. The scanner and the reading of `settle.rs:428` show it; that probe belongs to `propsrows1`.
- No hidden window, so no picture of the panel with the worker reasons: the brief asked for none, and the `solid` binary was not run at all.
- No whole crates, demos or volumes: outside this review's brief. The guards were not repeated, per the brief.

## Worktree state

`git -C /Users/edwardtan/git/solid-new/.worktrees/new/reviewS status --short`: empty (read at 10:41:16). Every take-out was restored and nothing was committed.

Nothing of mine is still running. My background test run ended at 10:41:09 with exit 0, and its watcher ended with it. The app-test count at 10:41:16 read 0. The cargo and devhub processes on the machine belong to other agents and the architect, and I left them alone.

My scratch files (logs, `takeout.sh`, `hidden*.py`) are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dl/notes/`.
