#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for test in mixed tracked figures; do
 folder=crates/model/tests
 package=solid-model
 if [[ $test == mixed ]]; then
 folder=vendor/csg_brep_model/tests
 package=makepad-csg-brep-model
 fi
 file="$folder/flush_probe.rs"
 test ! -e "$file"
 cp "$S/$test.rs" "$file"
 result=0
 bash "$S/run.sh" "probe_$test" cargo test --release --offline -p "$package" --test flush_probe -- --nocapture || result=$?
 mv "$file" "$S/$test.rs"
 test "$result" = 0
done
