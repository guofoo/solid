**Yes. `v012` can be merged.** I merged `main` into `v012` before making the two fixes, `3ca5d58` and `562eae0`.

| Finding | Result and regression test | Neighbouring cases tested |
|---|---|---|
| 21. Discard confirmation | **Fixed.** `a_failed_named_hole_rebuild_between_two_new_commands_does_not_disarm_discard` reproduces the reviewer’s edit. In the hidden window, the first New warned, the Hole worker reported its failure, and the second New opened an empty document. [Window log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/discard-final-4.log) | A feature reply that commits a field and retries its command preserves Close, even across a revision change. An STL worker error, status update, hover, timer and stray chooser reply preserve Quit. User commands, keys, wheel and clicks still disarm the warning. Open still checks for edits made after chooser approval. |
| Architecture note 1. Selecting a cached Hole | **Fixed.** `selecting_a_hole_on_the_bracket_never_scans_its_cached_input_on_the_ui_thread` recorded **62 UI face scans before and zero after**. Cached and newly delivered inputs now use the same replacement worker. | Duplicate refreshes share a job. Replies for an old selection, revision or input mesh are ignored. An unavailable face is remembered until its input changes. A reply preserves a diameter being typed, and a second mesh delivery preserves an offset being typed. |

**Bracket timing.** Median UI time over 31 selections per input, excluding the worker wait. [Before](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/cached-before.log) · [After](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/cached-verified.log)

| Cached input | Selection before | Selection after | Publish worker result |
|---|---:|---:|---:|
| Shipped Hole 1 input, 1,678 triangles | 93.50 µs | 12.21 µs | 1.13 µs |
| Additional Hole on the finished bracket, 10,550 triangles | 621.33 µs | 13.21 µs | 1.79 µs |

Four successive selections of Hole 1 showed diameter 16, depth `through`, X and Y at 0, and the Centre button. [Bracket frame](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/bracket-hole.png)

**Interface changes.** No user-visible text, widget ID, demo expectation, public API or file format changed. Build and replacement failures and STL preparation no longer clear the warning. Worker retries resume the original command. The Hole panel derives its worker request from the selected Hole. The face calculation itself is unchanged.

**Verification.** `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client` passed. `CARGO_BUILD_JOBS=5 cargo test --release --offline` passed **883**, failed **0**, ignored **1**. The ignored timing test passed separately. [Suite log](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/final-suite-verified.log) · [Timing test](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/ignored-verified.log)

**Release demos.** All **14 passed** in the final serial run. An earlier v0.6 run failed on the flange’s Union 1, which showed an approximate volume. The final run returned the exact volume, 77,851.393 mm³. The earlier log does not identify the fallback reason. All windows launched for this round have exited. [Final demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/verified/demos/results) · [Earlier v0.6 failure](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v012/seventh/demos/v0.6.log)