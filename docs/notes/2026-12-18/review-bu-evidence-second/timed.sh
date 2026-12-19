#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
name=$1
shift
start=$(date +%s)
echo "$name $start $*" >> "$SECOND/starts"
"$@" > "$SECOND/$name.out" 2>&1
result=$?
finish=$(date +%s)
echo "$name $result $((finish-start)) $*" >> "$SECOND/times"
tail -8 "$SECOND/$name.out"
exit "$result"
