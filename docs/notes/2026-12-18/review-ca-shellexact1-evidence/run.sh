#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
label="$1"
shift
started=$(/bin/date +%s)
/bin/date >> "$REVIEW/times"
command cargo "$@" > "$REVIEW/$label.log" 2>&1
result=$?
/bin/echo "$label $result $(($(/bin/date +%s)-started))" >> "$REVIEW/times"
/usr/bin/tail -5 "$REVIEW/$label.log"
exit "$result"
