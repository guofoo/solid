# `workerfinal1`: the engineer's report (Codex), 2026-12-20

Saved by the architect at the hand-back (the task ended 17:35; read 17:38), verbatim. Head
`c0f5acbe` on `workerfinal1` (worktree `reviewR`), three commits on the trial `15d2d747`.
Its tables are beside this note: `workerfinal1-faults.tsv`, `workerfinal1-commands.tsv`,
`workerfinal1-app.tsv`, `workerfinal1-guards.txt`.

---

# workerfinal1 · c0f5acbe

**515 engine tests and 61 tests across 11 model targets passed, with zero failures or ignores.** The app test binaries compiled with warnings about `makepad_os` and unused `show_number`. No app files, figures or records changed.

## Engine and window

`Mesh::exact_build_failure()` returns the original words or `None`. The exhaustive split rejects `TimedOut`, `Stuck`, `Watchdog`, `Panicked`, `WorkerStart`, `WorkerStopped` and `MeshOnly`. I included deliberately disabled refinement because it cannot establish a final measurement. The geometry side allows `General`, `CurvedRibContact`, `TriangleBudget`, `Triangles`, `Volume`, `Finish`, `FinishDetail`, `Shell` and `Explained`. I added the same query to `BuildError` so a failed preview cannot hide a failed refiner start behind a recordable error.

**I left `take_failure()` unchanged under the brief’s UI exception.** Before and after, a failed refiner start returns the preview with “the exact worker could not start” or preserves the preview error. There is no separate notice and the next job can retry. Setting the stopped-worker failure would add a status notice through `replies.rs:147,263,518` and reject later submissions on that worker. That probe failed at `display_worker.rs:564`. A stopped thread still reports once. Both worker reasons now have dedicated variants and retain their wording.

## Faults and take-outs

`faults.tsv` gives all 30 cells and log lines. The unit test substitutes a real settled preview on the calling test thread. It exercises the shared `final_body` behind the model adapter, `final_mesh` and `LastAllowance::build`. With checks out, all 24 failure cells escaped and the table failed at `final_answers.rs:61`. Restored, every failure panicked with its reason at `support/answer.rs:12`, including both stopped-worker messages. All six geometric controls passed, including an explanation with timeout wording.

- Removing the worker classifications failed at `display_worker.rs:559,605`, dropping the failed-start marker on errors at 562, and misclassifying the guarded panic at `mesh_engine.rs:1256`. All four focused tests passed restored.
- `exact.rs` formerly checked only finality or allocation identity. Lines 655 and 720 check the answer first. The block must also be exact. CV’s panic failed both at `answer.rs:20`.
- A forced failed start failed `read_as_tag`, lever compatibility, chamfer and volumes at `answer.rs:12`. Checks now precede tag measurements, stock fallback at `lever_fillet.rs:71`, stock and finish use at `chamferend.rs:223`, and row formatting at `volumes.rs:125` before either comparison or writing. I also routed `fillet_runs_on` through the tag helper because it measured without an exact assertion. I found no demonstrated misclassification in CY’s engine/model list.
- `named_files.rs:143` relies on the checked last allowance instead of a time-only assertion. CY’s inner panic failed at `answer.rs:12`. The helper uses public `LAST_ALLOWANCE` and documents the preview pass.
- Consolidation reduced 23 starts to 21. Removing all six display checks and adding a start produced seven diagnostics at `display_starts.rs:115`. The restored guard passed. It scans source text and cannot resolve arbitrary Rust macros.

## App audit and runs

`app.tsv` matches all 64 factory calls in 37 files plus five direct starts, with one line per CY row including all 28 marked Possible. Edit-gate, editor-entry and health-table routes include volume checks. The thin-shell panel checks 5760. These are source findings only.

Beside `report.md`, `commands.tsv` records all 16 Cargo runs with command, start from `date`, exit, counts and wall seconds. `targets.tsv` breaks out test targets. Runs were sequential, release and offline with both thread limits set to four. Only deliberate probes exited nonzero.

I skipped the whole model crate, app execution and source guards, windows, demos, background priority, process listing, actual resource exhaustion and volume-table writing. The normal volume comparison passed. The app guards remain due on this head. `guards.txt` lists every changed test file under the following roots.

- `crates/engine/tests` — `display_starts.rs`, `exact.rs`, `support/answer.rs`, `support/display.rs`
- `crates/model/tests` — `chamferend.rs`, `fillet_runs_on.rs`, `lever_fillet.rs`, `named_files.rs`, `support/last_allowance.rs`, `support/tag_body.rs`, `volumes.rs`

`git log --oneline 15d2d747..HEAD`

```
c0f5acbe Reject interrupted final answers before measuring or recording them and classify every display start
81e8d8e7 Exercise the final-body helpers with settled previews inside engine unit tests
fe6cb67f Distinguish failed exact evaluation from a geometric approximation and expose the last allowance
```

The intermediate unit-test commit references the helper introduced in the following commit. Test the complete head. `git status --short` was empty and `git diff --check 15d2d747..HEAD` passed. All foreground runs exited. Nothing of mine is still running.
