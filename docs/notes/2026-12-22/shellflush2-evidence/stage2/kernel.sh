#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
bash "$S/run.sh" "$1" cargo test --release --offline --manifest-path "$D/kernel/Cargo.toml" "${@:2}"
