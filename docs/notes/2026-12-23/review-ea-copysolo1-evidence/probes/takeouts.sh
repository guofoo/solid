#!/bin/sh
# Review EA item 8: each take-out alone in the trial worktree (nothing else of mine running),
# the model's copy_frames run, the red tests and panic lines kept, the file restored before the next.
set -u
WT=/Users/edwardtan/git/solid-new/.worktrees/new/trialC
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ea
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd "$WT" || exit 2
for name in "$@"; do
    diff="$R/takeouts/$name.diff"
    log="$R/logs/takeout-$name.log"
    [ -z "$(git status --short --untracked-files=no)" ] || { echo "$name: tree not clean before"; exit 3; }
    git apply "$diff" || { echo "$name: did not apply"; exit 4; }
    echo "=== $name start $(date)" > "$log"
    cargo test --release --offline -p solid-model --test copy_frames > "$log.out" 2>&1
    st=$?
    echo "=== $name exit $st end $(date)" >> "$log"
    /usr/bin/grep -E "^test result|panicked at|^---- |FAILED|^error" "$log.out" | head -40 >> "$log"
    /usr/bin/grep -A3 "panicked at" "$log.out" | head -30 >> "$log"
    git checkout -- $(git diff --name-only)
    [ -z "$(git status --short --untracked-files=no)" ] || { echo "$name: not restored"; exit 5; }
    echo "$name exit $st"; /usr/bin/grep "^test result" "$log.out"
done
