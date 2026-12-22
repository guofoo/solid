#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
name=$1
shift
start=$(date)
echo "$start $name $*"
SECONDS=0
/usr/bin/time -p "$@" >"$D/$name.log" 2>&1
status=$?
printf '%s\t%s\t%s\t%s\t%s\n' "$name" "$start" "$status" "$SECONDS" "$*" >> "$D/times.tsv"
tail -10 "$D/$name.log"
exit "$status"
