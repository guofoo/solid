#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
python3 "$S/off.py" "$D/kernel"
result=0
bash "$S/kernel.sh" kernel_off inset_step_has_both_triple_points || result=$?
cp vendor/csg_brep/src/kernel.rs "$D/kernel/src/kernel.rs"
test "$result" = 101
grep 'both triples must bound' "$S/kernel_off.out"
bash "$S/kernel.sh" kernel
