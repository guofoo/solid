#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
label="$1"
shift
started=$(/bin/date +%s)
/bin/date >> "$R/times"
command cargo "$@" > "$R/$label.log" 2>&1
result=$?
/bin/echo "$label $result $(($(/bin/date +%s)-started))" >> "$R/times"
/usr/bin/tail -5 "$R/$label.log"
exit "$result"
