#!/bin/zsh
# usage: run.sh <name> <dir> <command...>   records start, exit, seconds in runs.tsv; output in logs/<name>.log
name=$1; dir=$2; shift 2
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dv
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd "$dir" || exit 99
start=$(date '+%H:%M:%S'); s0=$(date +%s)
"$@" > "$R/r2/logs/$name.log" 2>&1
rc=$?
s1=$(date +%s)
counts=$(/usr/bin/grep -E '^test result:' "$R/r2/logs/$name.log" | /usr/bin/awk '{p+=$4; f+=$6; i+=$8} END {print p"/"f"/"i}')
printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$name" "$start" "$rc" "$((s1-s0))" "$counts" "$dir" >> "$R/r2/runs.tsv"
printf '%s start %s exit %s seconds %s counts %s\n' "$name" "$start" "$rc" "$((s1-s0))" "$counts"
