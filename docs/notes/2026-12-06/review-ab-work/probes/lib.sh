# source probes/lib.sh BINDIR ; then: start FILE LOG -> sets P
S=/private/tmp/claude-501/s/283008210176/scratchpad/reviewAB
B=${1:-/Users/edwardtan/git/solid-new/.worktrees/v016/target/release}
HANG=900
start() { (MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=$S/data SOLID_LOCK_DIR=$S/locks $B/solid --remote "$1" > "$2" 2>&1 &); local t0=$SECONDS; until grep -q "pid=" "$2"; do [ $((SECONDS-t0)) -gt $HANG ] && { echo "TIMEOUT waiting for pid"; return 1; }; done; P=$(sed -n 's/.*pid=\([0-9]*\).*/\1/p' "$2" | head -1); }
rc() { $B/solid-remote $P "$@"; }
press() { rc ui act "q=role=button name=\"$1\"" press wait=1 >/dev/null; }
status() { rc ui | grep -E 'static_text' | grep -E ' 11,7[0-9][0-9] ' | sed 's/.*static_text "\(.*\)" 11,.*/\1/'; }
rows() { rc ui | grep -E '^    #[0-9a-f]+ button' | sed 's/.*button "\([^"]*\)".*/\1/' | tr '\n' '|'; echo; }
exact() { local t0=$SECONDS; while rc ui | grep -qi "checking\|being built\|building\|approximate"; do [ $((SECONDS-t0)) -gt $HANG ] && { echo "TIMEOUT waiting for the exact body"; return 1; }; done; }
watch() { local last="" same=0 t0=$SECONDS; while [ $same -lt 40 ]; do s=$(status); if [ "$s" != "$last" ]; then echo "STATUS: $s"; last="$s"; same=0; else same=$((same+1)); fi; [ $((SECONDS-t0)) -gt $HANG ] && { echo "TIMEOUT watch"; return 1; }; done; }
vol() { press "Part 1"; exact; rc ui | grep -iE 'volume' | sed 's/.*static_text "\(.*\)" [0-9]*,.*/\1/'; }
quit() { rc quit >/dev/null; local t0=$SECONDS; while pgrep -f "solid --remote" | grep -qx "$P"; do [ $((SECONDS-t0)) -gt $HANG ] && { echo "TIMEOUT quit $P"; return 1; }; done; }
# probe FILE TAG: open a copy, settle, print last status, rows, volume, quit
probe() { cp "$1" $S/parts/$2.solid; start $S/parts/$2.solid $S/runs-$2.log || return 1; exact; watch | tail -1; exact; watch >/dev/null; echo "VOL: $(vol)"; watch >/dev/null; echo "ROWS: $(rows)"; echo "STATUS: $(status)"; quit; }
