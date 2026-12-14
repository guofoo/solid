# whole1: the whole suite on `main` at `735e5d9c`, four threads (Codex tester, gpt-6.3-astra, session 01a273c1), 2026-12-14 00:52 to 04:48

Saved by the architect from the tester's last message and its report file, unchanged.

## Last message

**All seven runs passed on `735e5d9c`.** 2,822 tests passed, all 39 volumes matched, and all 34 demos passed.

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Release build | 1 | 0 | 0 | 24 |
| Engine | 459 | 0 | 0 | 393 |
| Model | 877 | 0 | 4 | 4,304 |
| App | 1,345 | 0 | 4 | 8,198 |
| Viewport, worker, remote client | 141 | 0 | 0 | 5 |
| Volumes | 39 | 0 | 0 | 188 |
| Demos | 34 | 0 | 0 | 955 |

### Failures

None. No isolated reruns or merge attribution were needed.

One compiler warning about unused variable `field` at `app/src/refresh/tests/field_numbers.rs:63:23`.

### What did not run

No requested run was skipped. Cargo ignored eight tests.

**Model**
- `measure_the_designers_new_features`
- `measure_the_knobs_reversed_hole_to_next`
- `where_the_time_goes`
- `five_thousand_mapped_gauges`

**App**
- `combine::time_row_selection_and_one_box_edit`
- `parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section`
- `time_sketch_dimension_and_drag`
- `demo_sketches_agree_with_the_reference_solver`

The worktree remains clean and detached at `735e5d9c`. At startup, `main` was one commit ahead, adding only this run’s brief. No Solid processes from this worktree remain. No source edits or commits.

[Report and links to all seven dated logs](</private/tmp/claude-501/s/283008210176/scratchpad/codex/whole1/report.md>)

## Report

# Whole suite on `735e5d9c` · 14 December 2026

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| [Release build of app and remote client](01-build.log) | 1 | 0 | 0 | 24 |
| [Engine](02-engine.log) | 459 | 0 | 0 | 393 |
| [Model](03-model.log) | 877 | 0 | 4 | 4,304 |
| [App](04-app.log) | 1,345 | 0 | 4 | 8,198 |
| [Viewport, worker and remote client](05-other.log) | 141 | 0 | 0 | 5 |
| [Body volumes](06-volumes.log) | 39 | 0 | 0 | 188 |
| [Demos](07-demos.log) | 34 | 0 | 0 | 955 |

## Failures

None. All seven commands exited 0. Cargo reported 2,822 tests passed and zero filtered out. All 39 bodies matched the recorded volumes. The demo runner reported `demos: 34 passed, 0 did not`, and the PASS names matched every script in `demos/*.sh`. The build row counts one build command. The remote client had zero tests.

The app test build warned about unused variable `field` at `app/src/refresh/tests/field_numbers.rs:63:23`.

## What did not run

No requested run, volume comparison or demo was skipped. Cargo ignored the following eight tests under the requested commands.

- Model, `tests/command_time.rs` — `measure_the_designers_new_features` and `measure_the_knobs_reversed_hole_to_next`
- Model, `tests/exact_time.rs` — `where_the_time_goes`
- Model, `tests/imported_step.rs` — `five_thousand_mapped_gauges`
- App, `src/main.rs` — `combine::time_row_selection_and_one_box_edit` and `parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section`
- App, `tests/sketch_latency.rs` — `time_sketch_dimension_and_drag`
- App, `tests/sketch_parity.rs` — `demo_sketches_agree_with_the_reference_solver`

No failures called for isolated reruns or checks at earlier merges.

## Run details

The detached worktree stayed at `735e5d9ca5facd47cd682bc44db4c370001afb72`. At the initial check, `main` was one commit ahead at `fd3a0ec5`, adding only this run’s brief. The seven commands ran serially from 00:53:20 to 04:47:48 PST, release and offline, with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4`. Seconds are differences between `date +%s` readings.

[Final verification](verification.log) found a clean worktree and no remaining Solid process from this worktree. No source edits or commits.

## verification.log

```
Mon Dec 14 04:47:55 PST 2026
## HEAD (no branch)
735e5d9ca5facd47cd682bc44db4c370001afb72
pgrep worktree binary status 1
01-build.log
Mon Dec 14 00:53:20 PST 2026
start_epoch=1797238400
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cargo build --release --offline -p solid -p solid-remote-client
Mon Dec 14 00:53:44 PST 2026
finish_epoch=1797238424 exit=0 seconds=24
02-engine.log
Mon Dec 14 00:53:44 PST 2026
start_epoch=1797238424
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cargo test --release --offline -p solid-engine --no-fail-fast
Mon Dec 14 01:00:17 PST 2026
finish_epoch=1797238817 exit=0 seconds=393
03-model.log
Mon Dec 14 01:00:17 PST 2026
start_epoch=1797238817
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cargo test --release --offline -p solid-model --no-fail-fast
Mon Dec 14 02:12:01 PST 2026
finish_epoch=1797243121 exit=0 seconds=4304
04-app.log
Mon Dec 14 02:12:01 PST 2026
start_epoch=1797243121
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cargo test --release --offline -p solid --no-fail-fast
Mon Dec 14 04:28:39 PST 2026
finish_epoch=1797251319 exit=0 seconds=8198
05-other.log
Mon Dec 14 04:28:40 PST 2026
start_epoch=1797251320
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cargo test --release --offline -p solid-viewport -p solid-worker -p solid-remote-client --no-fail-fast
Mon Dec 14 04:28:45 PST 2026
finish_epoch=1797251325 exit=0 seconds=5
06-volumes.log
Mon Dec 14 04:28:45 PST 2026
start_epoch=1797251325
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
tools/gate/volumes.sh
Mon Dec 14 04:31:53 PST 2026
finish_epoch=1797251513 exit=0 seconds=188
07-demos.log
Mon Dec 14 04:31:53 PST 2026
start_epoch=1797251513
735e5d9ca5facd47cd682bc44db4c370001afb72
CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
tools/gate/demos.sh
Mon Dec 14 04:47:48 PST 2026
finish_epoch=1797252468 exit=0 seconds=955
Demo filename vs PASS differences
diff status 0
```
