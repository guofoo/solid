#!/bin/sh
# usage: takeout.sh FAULT  (run in agyB)
D=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bx
cd /Users/edwardtan/git/solid-new/.worktrees/new/agyB || exit 9
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
/usr/bin/python3 -I $D/faults.py "$1" || exit 8
git diff --stat
date
cargo test --release --offline -p solid-engine --test loft_frames --test review_bx_cells --no-fail-fast -- --nocapture > $D/lt-$1.log 2>&1
echo "exit $?"
date
git checkout -- crates/engine/src/exact/recipe/loft.rs crates/engine/src/exact/recipe.rs
git status --short
/usr/bin/grep -E "^test .*(ok|FAILED)$|test result|CELL|panicked at|^[A-Z][a-z] (above|below) first" $D/lt-$1.log
