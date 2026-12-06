# usage: start.sh bin file log ; prints pid
S=/private/tmp/claude-501/s/283008210176/scratchpad/reviewAA
(MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=$S/data SOLID_LOCK_DIR=$S/lock $1 --remote $2 > $3 2>&1 &)
until grep -q "pid=" $3; do :; done
sed -n 's/.*pid=\([0-9]*\).*/\1/p' $3 | head -1
