#!/bin/sh
# usage: launch.sh <worktree> <tag> <part copy>; starts the hidden app and waits for it to end
W="$1"; TAG="$2"; PART="$3"
S=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cu/r3/win
mkdir -p "$S"
LOG="$S/$TAG.log"
date +%T
MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR="$S/$TAG-data" SOLID_LOCK_DIR="$S/$TAG-locks" "$W/target/release/solid" --remote "$PART" > "$LOG" 2>&1 &
APP=$!
echo "shell job $APP"
wait $APP
echo "app exit $?"
date +%T
