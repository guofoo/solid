#!/bin/bash
set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
records=/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6
test "$(git branch --show-current)" = "dimvalue1"
test -z "$(git status --short)"
for name in "$@"; do
 case "$name" in
 replies) arguments='cargo test --release --offline -p solid -- replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::' ;;
 windows) arguments="python3 -u $records/r8-windows.py r8" ;;
 *) arguments=$(awk -v group="$name" '$1==group {for (i=6;i<=NF;i++)printf "%s ",$i;exit}' "$records/times") ;;
 esac
 test -n "$arguments"
 date
 printf 'Starting %s\n' "$arguments"
 bash "$records/measure.sh" "r8-$name" $arguments
 date
done
