#!/bin/bash
set -e
cd "$REVIEW/candidate"
/bin/bash "$REVIEW/run.sh" labbuild build --offline --release -p solid-model --examples
for mode in default off skip dense forced; do
 case "$mode" in
 default) flags=();;
 off) flags=(OFF=1);;
 skip) flags=(OFF=1 SKIP_AREA=1);;
 forced) flags=(OFF=1 SKIP_AREA=1 STRIP=1);;
 dense) flags=(OFF=1 DENSE=1);;
 esac
 /bin/date >> "$REVIEW/times"
 started=$(/bin/date +%s)
 /usr/bin/env "${flags[@]}" ./target/release/examples/review > "$REVIEW/$mode.log" 2>&1
 /bin/echo "$mode $? $(($(/bin/date +%s)-started))" >> "$REVIEW/times"
done
./target/release/examples/checkstep "$REVIEW"/parts/*-*.step > "$REVIEW/stepmap.log" 2>&1
/bin/bash "$REVIEW/takeouts.sh"
