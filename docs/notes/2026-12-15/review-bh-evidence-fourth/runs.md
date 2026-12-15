## Commands and results

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 MAKEPAD_HIDE_WINDOWS=1`. Wall seconds come from `date` in `time-run` and `times`. Counts are per invocation, excluding tests filtered out. The take-outs count failed Rust tests here and failed cells separately. A dash means the command has no such count.

| Run | Command | Passed | Failed | Ignored | Seconds |
|---|---|---:|---:|---:|---:|
| build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 0 |
| whole | `cargo test --release --offline -p solid --no-fail-fast` | 1397 | 0 | 4 | 6162 |
| gate-tests | `cargo test --release --offline -p solid --bin solid -- edit_gate:: tests::sources::` | 31 | 0 | 0 | 847 |
| sizes | `cargo test --release --offline -p solid --bin solid -- fields::tests::size dimension_edit::` | 23 | 0 | 0 | 115 |
| viewport | `cargo test --release --offline -p solid-viewport` | 140 | 0 | 0 | 2 |
| guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 36 | 0 | 0 | 107 |
| volumes | `tools/gate/volumes.sh` | 39 | 0 | 0 | 216 |
| demos | `tools/gate/demos.sh` | 34 | 0 | — | 1362 |
| main-build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 186 |
| probe (success) | `cargo build --release --offline -p solid` | — | — | — | 192 |
| probe-out (success) | `cargo build --release --offline -p solid` | — | — | — | 5 |
| door | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 106 |
| dropped | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 1 | 2 | 0 | 65 |
| dialog | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 1 | 2 | 0 | 65 |
| held-inner | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 62 |
| held-entry | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 63 |
| held | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 1 | 2 | 0 | 49 |
| replay | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doors:: tests::sources::every_caller_of_commit_fields tests::sources::every_place_that_applies --nocapture` | 2 | 1 | 0 | 53 |
| count | `cargo test --release --offline -p solid --bin solid -- edit_gate::tests::doubles:: edit_gate::tests::entries::a_refused_click --nocapture` | 1 | 4 | 0 | 91 |
| count-view | `cargo test --release --offline -p solid-viewport -- a_forgotten_press_is_not_a_tap --nocapture` | 0 | 1 | 0 | 4 |
| order | `cargo test --release --offline -p solid --bin solid -- fields::tests::size:: --nocapture` | 6 | 1 | 0 | 116 |
| current-build (success) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 179 |
