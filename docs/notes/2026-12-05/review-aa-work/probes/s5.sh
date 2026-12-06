# s5.sh BINDIR FILE ROW TAG: open a copy, wait, delete ROW, print the status sequence, undo, quit
S=/private/tmp/claude-501/s/283008210176/scratchpad/reviewAA
cp $2 $S/parts/s5-$4.solid
P=$(sh $S/probes/start.sh $1/solid $S/parts/s5-$4.solid $S/app-s5-$4.log)
source $S/probes/r.sh $P $1
exact; echo "-- open:"; watch; exact; watch | tail -1; echo "ROWS: $(rows)"
press "$3"; echo "-- select: $(status | sed 's/.*static_text "\(.*\)" 11,.*/\1/')"
press Delete; [ -n "$5" ] && press "$5"; echo "-- delete:"; watch; exact; watch | tail -1
bar | grep -E '#e[0-9a-f] ' | sed 's/ focusable.*//'
echo "ROWS: $(rows)"
press Undo; echo "-- undo:"; watch; exact; watch | tail -1
rc quit >/dev/null
