#!/bin/sh
# usage: onewin.sh <worktree> <tag> <part copy> <rows...>
W="$1"; TAG="$2"; PART="$3"; shift 3
S=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-cu/win
R="$W/target/release/solid-remote"
LOG="$S/$TAG.log"
MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR="$S/$TAG-data" SOLID_LOCK_DIR="$S/$TAG-locks" "$W/target/release/solid" --remote "$PART" > "$LOG" 2>&1 &
APP=$!
i=0; PID=""
while [ -z "$PID" ] && [ $i -lt 600 ]; do PID=$(/usr/bin/grep -m1 -o "pid=[0-9]*" "$LOG" | /usr/bin/cut -d= -f2); i=$((i+1)); [ -z "$PID" ] && "$R" 0 status >/dev/null 2>&1; done
echo "window $TAG pid=$PID (shell job $APP)"
"$R" "$PID" ui wait q=Objects timeout_ms=60000 > /dev/null 2>&1
sh "$S/props.sh" "$R" "$PID" "Part 1" > /dev/null
echo "settle: $("$R" "$PID" ui wait q=checking gone=1 timeout_ms=120000 2>&1 | tail -1 | /usr/bin/cut -c1-120)"
for row in "$@"; do echo "== $TAG: $row"; sh "$S/props.sh" "$R" "$PID" "$row"; done
ID=$("$R" "$PID" ui | /usr/bin/grep 'button "Bottom"' | /usr/bin/sed -E 's/^ *#([0-9a-f]+) .*/\1/'); "$R" "$PID" ui act node=$ID press wait=1 >/dev/null 2>&1
ID=$("$R" "$PID" ui | /usr/bin/grep 'button "Fit"' | /usr/bin/sed -E 's/^ *#([0-9a-f]+) .*/\1/'); "$R" "$PID" ui act node=$ID press wait=1 >/dev/null 2>&1
"$R" "$PID" grab out="$S/$TAG-bottom.png" > /dev/null 2>&1
echo "quit: $("$R" "$PID" quit 2>&1 | head -1)"
wait $APP; echo "app exit $?"
/usr/bin/pgrep -f "$PART" > /dev/null && echo "STILL RUNNING" || echo "gone"
