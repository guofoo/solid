#!/bin/sh
# start.sh file.solid label  -> prints pid
W=/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/tester8
MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=$W/data SOLID_LOCK_DIR=$W/locks /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid --remote "$1" > $W/logs/$2.log 2>&1 &
for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
  sleep 0.5
  p=$(sed -n 's/.*pid=\([0-9]*\).*/\1/p' $W/logs/$2.log | head -1)
  if [ -n "$p" ]; then
    /Users/edwardtan/git/solid-new/.worktrees/tester/target/release/solid-remote $p ui 2>/dev/null | grep -q '3D view' && { echo $p; exit 0; }
  fi
done
echo FAILED; cat $W/logs/$2.log
