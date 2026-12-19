#!/bin/sh
# Model crate's tests on capclock1's tree (allowance as on main), four tests at a time, output shown per test, engine trace on.
D=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bx
cd /Users/edwardtan/git/solid-new/.worktrees/new/reviewP || exit 9
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
git status --short
date
SOLID_ENGINE_TRACE=1 cargo test --release --offline -p solid-model --no-fail-fast -- --show-output > $D/model-trace.log 2>&1
echo "exit $?"
date
/usr/bin/grep -E "^test result" $D/model-trace.log | /usr/bin/awk '{p+=$4; f+=$6; i+=$8} END {print "passed",p,"failed",f,"ignored",i}'
