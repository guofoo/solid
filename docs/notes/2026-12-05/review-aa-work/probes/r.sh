# usage: source r.sh PID [bin-dir]
B=${2:-/Users/edwardtan/git/solid-new/.worktrees/tester/target/release}
P=$1
rc() { $B/solid-remote $P "$@"; }
press() { rc ui act "q=role=button name=\"$1\"" press wait=1 >/dev/null; }
texts() { rc ui | grep -E 'static_text|button "Delete|list' | grep -v 'Drag: orbit'; }
status() { rc ui | grep -E 'static_text' | grep -E ' 11,7[0-9][0-9] '; }
settle() { until ! rc ui | grep -qi "checking\|building"; do :; done; }
rows() { rc ui | grep -E '^    #[0-9a-f]+ button' | sed 's/.*button "\([^"]*\)".*/\1/' | tr '\n' '|'; echo; }
# print every distinct status until it stays the same for 40 polls and nothing builds
watch() { last=""; same=0; while [ $same -lt 40 ]; do s=$(rc ui | grep -E 'static_text' | grep -E ' 11,7[0-9][0-9] ' | sed 's/.*static_text "\(.*\)" 11,.*/\1/'); b=$(rc ui | grep -ci "checking\|building\|approximate"); if [ "$s" != "$last" ]; then echo "STATUS: $s"; last="$s"; same=0; else same=$((same+1)); fi; done; }
vol() { press "Part 1" ; settle; rc ui | grep -E 'volume' | sed 's/.*static_text "\(.*\)" 10.*/\1/'; }
bar() { rc ui | grep -E 'static_text|button' | awk '$0 ~ / [0-9]+,7[0-9][0-9] / || $0 ~ /Delete|Cancel|only/' | grep -v 'Drag: orbit'; }
F=""   # the document's path
exact() { until ! rc ui | grep -q "checking exact\|being built\|building"; do :; done; }
save() { press Save; until rc ui | grep -q 'static_text "Saved'; do :; done; cp $F $1; }
# opens a copy of a saved file in a second hidden app; prints its rows, status and volume, then quits it
opens() { local c=$1.open.solid; cp $1 $c; local q=$(sh /private/tmp/claude-501/s/283008210176/scratchpad/reviewAA/probes/start.sh $B/solid $c $1.open.log); local o=$P; P=$q; exact; watch | tail -1; rows; vol; rc quit >/dev/null; P=$o; }
save() { local m=$(stat -f %Fm $F); press Save; until [ "$(stat -f %Fm $F)" != "$m" ] && rc ui | grep -q 'static_text "Saved'; do :; done; cp $F $1; }
# cycle NAME ROW [BUTTON]: delete ROW (answer BUTTON), save, reopen, undo/redo byte checks
cycle() { local n=$1; save probes/$n-before.solid; press "$2"; press Delete; if [ -n "$3" ]; then bar | grep -E '#e[0-9a-f] '; press "$3"; fi; watch; exact; watch | tail -1; echo "ROWS: $(rows)"; echo "VOL: $(vol)"; save probes/$n-after.solid; echo "--reopen:"; opens probes/$n-after.solid; press Undo; watch | tail -1; exact; save probes/$n-undo.solid; cmp -s probes/$n-before.solid probes/$n-undo.solid && echo "UNDO bytes = before" || echo "UNDO BYTES DIFFER"; press Redo; watch | tail -1; exact; save probes/$n-redo.solid; cmp -s probes/$n-after.solid probes/$n-redo.solid && echo "REDO bytes = after" || echo "REDO BYTES DIFFER"; press Undo; watch|tail -1; exact; }
ask() { press "$1"; press Delete; watch | tail -1; bar | grep -E '#e[0-9a-f] ' | sed 's/ focusable.*//'; press Cancel; watch | tail -1; }
