# run3b.sh BINDIR TAG files...
cd /private/tmp/claude-501/s/283008210176/scratchpad/reviewAB
source probes/lib.sh $1; T=$2; shift 2
for f in "$@"; do r=$(probe parts/v2/$f.solid $T-$f 2>&1); v=$(echo "$r" | sed -n 's/^VOL: .*volume \([0-9.]*\).*/\1/p'); rw=$(echo "$r" | sed -n 's/^ROWS: //p' | tr '|' '\n' | grep -E "^(Hole 1|Mirror|Cut 3)" | tr '\n' '|'); echo "$T $f | $v | $rw"; done
