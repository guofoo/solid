Can this be merged: Yes

`repairs2` is clean at `80eb702` and includes `main` through `d2df24f`. All four repairs are included.

| Audit finding | Repair and verification |
| --- | --- |
| **4. Selection** | `9bb6644` separates selection refresh from document planning and indexes items and parents. Selecting an uncached nested input can request its measurement. Repair and rollback keep their build paths. The nested-row test verifies that inspection leaves the displayed build generation alone. |
| **3. Obsolete work** | `1652763` cancels invalidated commands and coalesces waiting cuts and replacements. The gated tests cover a preview superseded by an exact result, competing offsets and bodies, a pick or section change reusing packed geometry, and an unrelated edit retaining the only pending exact result. |
| **11. Worker failure** | `d0e3c04` reports startup failures and disconnections. The injected startup, section disconnection and Hole disconnection tests failed before the fix and pass now. A window-controller test confirms that a later request starts a fresh geometry worker. |
| **9. Build state and cause** | `1a66f5d` carries typed state and diagnostics through the panel, History, exact fallback, retries and STEP omission. The regression tests cover parentheses in an approximation, a coincidental feature-name prefix and misleading words in a backend error. The existing hidden measurement label also retains its building and updating text. |

### Measurements

| Release controller probe, median of 21 | Before | Final |
| --- | ---: | ---: |
| Select among 1,000 boxes | 2.55 ms | 17.2 µs |
| Select among 2,000 boxes | 10.78 ms | 15.3 µs |
| Select among 4,000 boxes | 53.07 ms | 16.7 µs |
| Edit one width among 4,000 boxes | 67.15 ms | 2.79 ms |

These timings cover the controller. A width edit still takes a document-wide undo snapshot and plans the recipe list. Its planning cost should follow the edited body and its dependents. Sketch solving also remains on the UI thread. [Before probe](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/selection-before.log) · [Final probe](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/final-gate/selection.log)

The hidden bracket storm sent 200 hovers, 50 row selections and 100 drag moves. Both builds started, finished and published **one replacement and 97 cuts**. Both reached an offset of 38.035 mm with the last cut published by the final pointer round trip. The remote input cadence left no queue backlog in that run. With the worker held, the regression test reproduced obsolete previews and verified that only the newest replacement was prepared. I checked the cut through the boss at zero and the arrow at the final offset. [Before log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/storm-before.log) · [After log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/storm-after.log) · [Cut through the boss](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/storm-after/section-before.png) · [Final offset](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/storm-after/section-after.png)

| Exact build, median of three under load | Before worker repairs | Final |
| --- | ---: | ---: |
| Flange | 2,448 ms | 2,807 ms |
| Bracket | 2,234 ms | 2,519 ms |
| Plate | 369 ms | 402 ms |

All paired `SOLID_ENGINE_TRACE=1` runs agreed on the final volumes and triangle counts. Concurrent builds and the intervening v0.22 and v0.27 integrations make timing attribution uncertain. Active exact work still stops at kernel checkpoints. [Timing log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/timings.log)

### Release checks and changes

- `CARGO_BUILD_JOBS=4 cargo build --release --offline -p solid -p solid-remote-client` passed. `CARGO_BUILD_JOBS=4 cargo test --release --offline --no-fail-fast` passed **1,216**, failed **0**, and ignored **2** manual benchmarks. Seven subprocess test invocations also passed. The controller benchmark was run separately. [Build](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/final-gate/build.log) · [Suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/final-gate/suite.log)
- **26 of 26 demos passed on the final release.** v0.14 passed its isolated retry after a selection timeout under load. v0.15 had an earlier remote timeout and passed its retry and its final run. v0.9 initially compared the unsaved version-8 fixture with the normal version-10 save. It now waits for both Save receipts and still requires byte-for-byte equality. [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/final-gate/demo-results.txt)
- The v0.27 merge exposed an import path that bypassed the item index. `ef71506` refreshes the index after import. Both failing named-import tests now pass, along with the v0.27 demo. [Import tests](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/gate-v027/import-index-green.log)
- New visible text reports that the engine, display or repair preview worker “could not start”, that “The section and geometry worker stopped”, or that the geometry worker stopped while finding a sketch face or plane faces. A disconnected Hole calculation says “Face coordinates unavailable: the geometry worker stopped”. The existing demo text assertions still pass.
- API changes include a fallible `Worker::new`, structured `BuildError`, `HistoryRow::failure` and `HistoryRow::reason()`, `StepOmission`, and viewport methods for keyed preparation, buffer reuse and geometry-worker failure. The local B-rep facade carries typed diagnostics to Solid. The read-only Makepad mesh interface still supplies legacy errors as text.
- The changelog and the architecture’s Threads section record the repairs. The file inventory lists every changed path and the overlaps with the open branches. All hidden processes started for this work have exited. [Changed files](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/changed-files.txt) · [Shared files by branch](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019/repairs2/shared-files.txt)
