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
python3 - "$out/$name-app.log" "$p" <<'WAIT_FOR_ENDPOINT'
from pathlib import Path
import sys,os,time
log,pid=sys.argv[1:]
deadline=time.monotonic()+int(Path('/Users/edwardtan/git/solid-new/.worktrees/reviewB/tools/gate/hang-seconds').read_text())
while time.monotonic()<deadline:
 if ('[makepad-remote] pid='+pid) in Path(log).read_text(errors='replace'):break
 try:os.stat(log);os.getpgid(int(pid))
 except ProcessLookupError:raise SystemExit('App exited before opening its endpoint')
 time.sleep(.04)
else:raise SystemExit('Timed out waiting for remote endpoint')
WAIT_FOR_ENDPOINT
finish() {
  "$bin/solid-remote" "$p" quit
  wait "$p"
  if pgrep -x solid | grep -qx "$p"; then echo "pid $p still running"; return 1; fi
  echo "quit confirmed for $p"
}
trap finish EXIT
REVIEW_BIN="$bin" REVIEW_NAME="$name" python3 "$out/probes/$script" "$p"
