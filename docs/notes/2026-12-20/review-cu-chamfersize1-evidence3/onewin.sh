#!/bin/sh
# usage: onewin.sh <worktree> <tag> <part copy> [grab-view]; reads Part 1 and Chamfer 1, quits, waits
W="$1"; TAG="$2"; PART="$3"; VIEW="$4"
S=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cu/r3
R="$W/target/release/solid-remote"
LOG="$S/win/$TAG.log"
echo "start $TAG $(date +%T) on $(basename $W) part $(basename $PART)"
MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR="$S/win/$TAG-data" SOLID_LOCK_DIR="$S/win/$TAG-locks" "$W/target/release/solid" --remote "$PART" > "$LOG" 2>&1 &
APP=$!
i=0; PID=""
while [ -z "$PID" ] && [ $i -lt 3000 ]; do PID=$(/usr/bin/grep -m1 -o "pid=[0-9]*" "$LOG" | /usr/bin/cut -d= -f2); i=$((i+1)); done
echo "window $TAG pid=$PID"
"$R" "$PID" ui wait q=Objects timeout_ms=60000 > /dev/null 2>&1
for row in "Part 1" "Chamfer 1"; do echo "== $TAG: $row"; sh "$S/props.sh" "$R" "$PID" "$row"; done
if [ -n "$VIEW" ]; then
  sh "$S/props.sh" "$R" "$PID" "Part 1" > /dev/null
  for b in "$VIEW" Fit; do ID=$("$R" "$PID" ui | /usr/bin/grep "button \"$b\"" | head -1 | /usr/bin/sed -E 's/^ *#([0-9a-f]+) .*/\1/'); "$R" "$PID" ui act node=$ID press wait=1 >/dev/null 2>&1; done
  "$R" "$PID" grab out="$S/win/$TAG-$VIEW.png" > /dev/null 2>&1
fi
echo "quit: $("$R" "$PID" quit 2>&1 | head -1)"
wait $APP; echo "app exit $? $(date +%T)"
/usr/bin/pgrep -f "$PART" > /dev/null && echo "STILL RUNNING" || echo "gone"
