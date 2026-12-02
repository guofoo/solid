Can this be merged: Yes

| Original profile, ms per edit (calls) | Solve attempts | Inspect freedom | Lines and fill | Labels | Panel |
| --- | ---: | ---: | ---: | ---: | ---: |
| 20 lines | 2.16 (2) | 0.045 (1) | 0.050 (1) | 0.015 (1) | 0.093 (1) |
| 61 tool-drawn curves | 65.33 (1) | 5.89 (1) | 15.79 (1) | 0.044 (1) | 15.58 (1) |
| 200 lines, shared points | 2,360.36 (2) | 33.16 (1) | 0.194 (1) | 0.148 (1) | 0.306 (1) |
| 200 lines, coincidences | 21,814.66 (2) | 280.02 (1) | 0.229 (1) | 0.276 (1) | 0.429 (1) |

These are medians of six edits profiled before optimization. The panel time includes its second mesh. On the two 200-line sketches, the first solve tried to hold other points still even though the new length required them to move. That failed attempt alone took 2.25 s and 21.11 s respectively. [Original traces](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v0251/baseline)

| Return to first updated frame, ms | Reference median | v0.25.1 median | Slowest of six | Target |
| --- | ---: | ---: | ---: | ---: |
| 20 lines | 5.11 | 3.25 | 4.62 | 10 |
| 61 curves, pattern, two mirrors and offset | 88.48 | 24.49 | 29.72 | 30 |
| 200 lines, shared points | 2,279.00 | 6.39 | 11.31 | 100 |
| 200 lines, coincidences | 21,424.22 | 9.14 | 19.15 | 300 |

**All 24 edits met their targets on the final combined build.** The 61-curve drag presented 180 frames in 3.2 s, with 134 changes of solved position (41.9/s). Its slowest two-second window presented 109 frames. The machine had 18 logical CPUs. One-minute load averages at the run boundaries ranged from 16.9 to 28.6. [Reference timing](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v0251/repairs-reference.log) · [Release timing](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v0251/repairs-optimized.log)

Timing starts when the app receives Return and ends when Makepad hands the updated frame to the compositor. The v0.25 method also launched the remote client and queried the UI tree. Its final-build medians were 439, 428, 457 and 269 ms respectively. In an earlier run, two 20-line edits took 16 ms end to end. Both finished sketch and panel work within 1 ms and waited for the scheduled draw.

The solver now rejects provably impossible point holds early. For independent horizontal and vertical systems, coordinate groups identify free points and a banded solve preserves the native damped step. The comparison caught a 4e-9 mm discrepancy in a mirrored circle radius during development. Independent circle sizes now retain the whole sketch’s damping. The panel shares the displayed fill, and the editor reuses its triangles only while they still cover the moving boundaries and holes. N-025 stays in force. Large nonlinear or redundant sketches can still pause the window on the last converged pose. Only converged edits enter undo.

**Verification.** All 26 unchanged demos passed. Their 726 solver comparisons covered 723 accepted poses and 3 refusals. All nine sketches across the four sample files also passed. Coordinates and radii agreed within 1e-9 mm. Freedom, movable entities and redundancy reports matched. The release suite passed 1,227 tests, with four ignored by default. Both new ignored checks ran separately. The last commit tightened the test reader for concurrent log writes. I checked all 26 saved logs with the stricter rule and reran sample parity. The gated app binary was unchanged. Replaying the gate after the audit merge took the hand-back a few minutes past the two-hour aim. [Demo replay](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v0251/repairs-gate.log) · [Release suite](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v0251/repairs-suite.log)

Repeat the measurement with `CARGO_BUILD_JOBS=4 cargo test --release --offline -p solid --test sketch_latency -- --ignored --nocapture`. Set `SOLID_SKETCH_REFERENCE=1` to measure the earlier path.

**Integration.** Branch `v0251`, commit `469efb9`, includes `main` through `2ff3c65`. The drag merge retained v0.22’s support givens. The audit-repair merge retained the new selection refresh and timed the complete panel refresh. The release entries and thread documentation from both branches are preserved. Shared files changed were `app/src/{combine.rs,dimensions.rs,dimensions/display.rs,main.rs,sketch_ui.rs}`, `crates/engine/src/{lib.rs,sketch.rs,sketch/solver.rs,sketch/solver/accuracy.rs}`, `CHANGELOG.md` and `docs/ARCHITECTURE.md`. [Saved hand-back](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/report-v0251.md)
