#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
name=$1
shift
start=$(date +%s)
echo "$name $start $*" >> "$REVIEW/starts"
"$@" > "$REVIEW/$name.out" 2>&1
result=$?
finish=$(date +%s)
echo "$name $result $((finish-start)) $*" >> "$REVIEW/times"
tail -8 "$REVIEW/$name.out"
exit "$result"
