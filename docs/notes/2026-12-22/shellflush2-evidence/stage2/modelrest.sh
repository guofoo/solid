#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
bash "$S/run.sh" roundtrip cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips
bash "$S/run.sh" volumes tools/gate/volumes.sh
bash "$S/run.sh" model_rest cargo test --release --offline -p solid-model --no-fail-fast --test shell_documents --test shell_walls --test chamfer_runs
