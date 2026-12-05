#!/bin/sh
set -eu
out=$(cd "$(dirname "$0")/.." && pwd)
bin=$1
input=$2
name=$3
script=$4
cp "$input" "$out/$name.solid"
MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR="$out/data" SOLID_LOCK_DIR="$out/locks" "$bin/solid" --remote "$out/$name.solid" > "$out/$name-app.log" 2>&1 &
p=$!
finish() {
  "$bin/solid-remote" "$p" quit
  wait "$p"
  if pgrep -x solid | grep -qx "$p"; then echo "pid $p still running"; return 1; fi
  echo "quit confirmed for $p"
}
trap finish EXIT
REVIEW_BIN="$bin" REVIEW_NAME="$name" python3 "$out/probes/$script" "$p"
