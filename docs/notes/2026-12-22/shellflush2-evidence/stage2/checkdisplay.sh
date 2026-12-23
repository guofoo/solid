#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
git diff --exit-code -- vendor
python3 "$S/off.py" vendor/csg_brep
result=0
bash "$S/run.sh" display_off cargo test --release --offline -p solid-model --test shell_flush || result=$?
cp "$D/kernel/src/kernel.rs" vendor/csg_brep/src/kernel.rs
git diff --exit-code -- vendor
test "$result" = 101
grep 'counts \[' "$S/display_off.out"
bash "$S/run.sh" display_on cargo test --release --offline -p solid-model --test shell_flush
