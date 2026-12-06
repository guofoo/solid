#!/bin/sh
S=/private/tmp/claude-501/s/283008210176/scratchpad/reviewY/replay
cd /Users/edwardtan/git/solid-new/.worktrees/v016
run() { name=$1; shift; echo "== $name start $(date)" >> $S/logs/runs.txt; "$@" > $S/logs/run-$name.log 2>&1; st=$?; echo "== $name exit $st end $(date)" >> $S/logs/runs.txt; }
run model env SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid-model --no-fail-fast
run engine env CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid-engine --no-fail-fast
run app env CARGO_BUILD_JOBS=6 cargo test --release --offline -p solid --no-fail-fast
run volumes tools/gate/volumes.sh
run demos tools/gate/demos.sh
echo ALLDONE >> $S/logs/runs.txt
