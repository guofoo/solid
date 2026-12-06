# source me: BIN=<solid binary dir> S=<session dir>
R="$BIN/solid-remote"
start() { # $1 file in $S
  mkdir -p "$S/data" "$S/lock"
  MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR="$S/data" SOLID_LOCK_DIR="$S/lock" "$BIN/solid" --remote "$1" > "$S/app.log" 2>&1 &
  for i in $(seq 1 200); do PID=$(sed -n 's/.*pid=\([0-9]*\).*/\1/p' "$S/app.log" | head -1); [ -n "$PID" ] && "$R" $PID ui find role=canvas >/dev/null 2>&1 && break; sleep 0.2; done
  echo "pid $PID"
}
rc() { "$R" "$PID" "$@"; }
status() { rc ui find role=static_text | awk '/ 11,789 / { sub(/^[^"]*"/, ""); sub(/" [0-9]+,789 .*$/, ""); print; exit }'; }
title() { rc ui find role=static_text | head -1; }
press() { rc ui act q="role=button name=\"$1\"" press wait=1; }
stop() { rc quit; for i in $(seq 1 100); do ps -p $PID >/dev/null || break; sleep 0.2; done; ps -p $PID >/dev/null && echo "STILL RUNNING $PID" || echo "stopped $PID"; }
field() { # old new
  node=$(rc ui find role=text_field | grep -v offscreen | grep "text_field =\"$1\"" | sed -n 's/^#\([0-9a-f]*\) .*/\1/p' | head -1)
  [ -n "$node" ] || { echo "no field $1"; return 1; }
  rc ui type node="$node" t="$2" from=0 to=${#1} >/dev/null; rc key c=ReturnKey wait=1 >/dev/null; echo "field $1 -> $2"
}
waitgone() { for i in $(seq 1 600); do rc ui | grep -q "$1" || { echo "gone: $1"; return 0; }; sleep 0.2; done; echo "still: $1"; }
rows() { rc ui find role=button | grep -v offscreen | awk -F'"' '/ (5[0-9]|[6-9][0-9]|1[0-9][0-9]),[0-9]+ [0-9]+x23 /{print $2}'; }
