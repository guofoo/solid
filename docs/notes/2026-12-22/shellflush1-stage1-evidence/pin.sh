#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cp "$D/pin.rs" crates/model/tests/sf.rs
git apply -R "$D/F.diff"
git apply "$D/K.diff"
git diff --exit-code 1d13dcb5 -- vendor
bash "$D/run.sh" Kpinprobe cargo test --release --offline -p solid-model --test sf -- --nocapture
git apply -R "$D/K.diff"
git diff --exit-code fd2aad22 -- vendor
status=0
bash "$D/run.sh" basepinprobe cargo test --release --offline -p solid-model --test sf -- --nocapture || status=$?
git apply "$D/F.diff"
git diff --exit-code -- vendor
test $status == 101
grep 'both ends of the new edge are required' "$D/basepinprobe.out"
