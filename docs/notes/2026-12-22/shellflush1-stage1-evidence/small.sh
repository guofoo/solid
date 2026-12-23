#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 SMALL=1 SFTRACE=1
ulimit -t 180
bash "$D/run.sh" "${1}small" cargo test --release --offline -p solid-model --test sf matrix -- --exact --nocapture
