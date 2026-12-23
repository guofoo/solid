#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
name=$1
shift
start=$(date +%s)
(ulimit -t 1800; "$@") > "$S/$name.log" 2>&1
result=$?
echo "$name $result $(($(date +%s)-start))s" | tee -a "$S/runs"
rg 'test result|panicked at|^error' "$S/$name.log" | head -20
if [[ $result != 0 ]]; then tail -14 "$S/$name.log"; fi
exit "$result"
