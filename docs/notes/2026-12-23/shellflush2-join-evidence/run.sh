#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 P="$D/notes/mitrefall1-stage1-evidence"
name=$1
shift
start=$(date +%s)
echo -e "$name\t$(date)\t$*" >> "$S/starts.tsv"
if [[ $name == *probe* || $name == *replay* || $name == *track* ]]; then ulimit -t 180; fi
/usr/bin/time -p "$@" > "$S/$name.out" 2>&1
result=$?
echo -e "$name\t$result\t$(($(date +%s)-start))\t$(tail -3 "$S/$name.out" | tr '\n' ' ')" >> "$S/ends.tsv"
tail -10 "$S/$name.out"
exit $result
