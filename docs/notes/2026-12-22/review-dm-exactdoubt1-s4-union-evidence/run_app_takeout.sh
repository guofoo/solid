#!/bin/sh
set -u
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=4
CODEX="/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1"
OUT="/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm/takeouts"
mkdir -p "$OUT"

git apply "$CODEX/centre7.patch" || { echo "git apply failed"; exit 1; }
start_red="$(date)"
t0=$(date +%s)
cargo test --release --offline -p solid --bin solid -- fields::tests::tiny_centre_coordinates_are_written_to_their_doubt > "$OUT/app_centre_red.log" 2>&1
rc_red=$?
dt_red=$(( $(date +%s) - t0 ))
echo "RED|app_centre|$start_red|exit=$rc_red|sec=$dt_red"
/usr/bin/grep -E "panicked at|assertion|left:|right:|test result:|FAILED" "$OUT/app_centre_red.log"

git checkout -- crates/engine/src/digits.rs
st="$(git status --short)"
if [ -n "$st" ]; then
    echo "DIRTY after restore: $st"
    exit 1
fi

start_green="$(date)"
t0=$(date +%s)
cargo test --release --offline -p solid --bin solid -- fields::tests::tiny_centre_coordinates_are_written_to_their_doubt > "$OUT/app_centre_green.log" 2>&1
rc_green=$?
dt_green=$(( $(date +%s) - t0 ))
echo "GREEN|app_centre|$start_green|exit=$rc_green|sec=$dt_green"
/usr/bin/grep -E "test result:" "$OUT/app_centre_green.log"
git status --short
