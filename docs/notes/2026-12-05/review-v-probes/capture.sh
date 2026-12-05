#!/bin/sh
# capture.sh <bin dir> <label> <part file> <out dir>
# Opens a COPY of the part on the hidden window, grabs five states:
#  A as opened (pointer parked), B a face clicked (pointer parked), C a tree row pressed,
#  D pointer resting on an edge, E Section on (pointer parked).
# Every wait is on an observable (settled + two equal grabs), bounded by hang-seconds.
BIN=$1; LABEL=$2; PART=$3; OUT=$4
P=$(cd "$(dirname "$0")" && pwd)
HANG=$(cat /Users/edwardtan/git/solid-new/.worktrees/v016/tools/gate/hang-seconds)
R="$BIN/solid-remote"
mkdir -p "$OUT/data" "$OUT/locks"
cp "$PART" "$OUT/doc.solid"
MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR="$OUT/data" SOLID_LOCK_DIR="$OUT/locks" "$BIN/solid" --remote "$OUT/doc.solid" > "$OUT/app.log" 2>&1 &
end=$(( $(date +%s) + HANG ))
PID=""
while [ "$(date +%s)" -lt $end ]; do
    PID=$(sed -n 's/.*\[makepad-remote\] pid=\([0-9]*\).*/\1/p' "$OUT/app.log" | head -n 1)
    [ -n "$PID" ] && "$R" "$PID" ui find role=canvas >/dev/null 2>&1 && break
    perl -e 'select(undef,undef,undef,0.1)'
done
[ -n "$PID" ] || { echo "$LABEL: no pid (waited for the remote line)"; exit 1; }
echo "$PID" > "$OUT/pid"
VIEW=$("$R" "$PID" ui find role=canvas | awk '{for(i=1;i<NF;i++) if($i~/^[0-9.]+,[0-9.]+$/ && $(i+1)~/^[0-9.]+x[0-9.]+$/){split($i,a,",");split($(i+1),s,"x");print a[1],a[2],s[1],s[2];exit}}')
set -- $VIEW; VX=$1; VY=$2; VW=$3; VH=$4
PX=$((VX + VW - 12)); PY=$((VY + VH - 12))

stable() { # wait for settled and two equal consecutive grabs; leaves $OUT/$1.png
    end=$(( $(date +%s) + HANG ))
    "$R" "$PID" grab out="$OUT/.prev.png" >/dev/null
    while [ "$(date +%s)" -lt $end ]; do
        if "$R" "$PID" settled | grep -q '"settled":true' && ! "$R" "$PID" ui | grep -q 'checking exact\|being built\|building'; then
            "$R" "$PID" grab out="$OUT/$1.png" >/dev/null
            if cmp -s "$OUT/$1.png" "$OUT/.prev.png"; then return 0; fi
            cp "$OUT/$1.png" "$OUT/.prev.png"
        fi
        perl -e 'select(undef,undef,undef,0.2)'
    done
    echo "$LABEL: $1 never stable (waited for settled, no checking text, and two equal grabs)"; return 1
}

"$R" "$PID" mouse k=move x=$PX y=$PY wait=1 >/dev/null
stable A
FACE=$(python3 -I "$P/png.py" face "$OUT/A.png" $VX $VY $VW $VH)
EDGE=$(python3 -I "$P/png.py" edge "$OUT/A.png" $VX $VY $VW $VH)
echo "$LABEL view=$VIEW face=$FACE edge=$EDGE" > "$OUT/points.txt"
if [ -n "$FACE" ]; then
    set -- $FACE
    "$R" "$PID" mouse k=move x=$1 y=$2 wait=1 >/dev/null
    "$R" "$PID" mouse k=click x=$1 y=$2 wait=1 >/dev/null
    "$R" "$PID" mouse k=move x=$PX y=$PY wait=1 >/dev/null
fi
stable B
ROW=$("$R" "$PID" ui find role=button | awk -F'"' '/button "Sketch [0-9]+"/ {print $2; exit}')
[ -n "$ROW" ] || ROW=$("$R" "$PID" ui | awk -F'"' '/ list /{l=1;next} l && /button "/ {n++; if(n==2){print $2; exit}}')
echo "row=$ROW" >> "$OUT/points.txt"
"$R" "$PID" ui act q="role=button name=\"$ROW\"" press wait=1 >> "$OUT/points.txt" 2>&1
stable C
if [ -n "$EDGE" ]; then
    set -- $EDGE
    "$R" "$PID" mouse k=move x=$1 y=$2 wait=1 >/dev/null
fi
stable D
"$R" "$PID" mouse k=move x=$PX y=$PY wait=1 >/dev/null
"$R" "$PID" ui act q='role=button name="Section"' press wait=1 >> "$OUT/points.txt" 2>&1
stable E
"$R" "$PID" quit >/dev/null
end=$(( $(date +%s) + HANG ))
while [ "$(date +%s)" -lt $end ] && pgrep -f "$OUT/doc.solid" >/dev/null; do perl -e 'select(undef,undef,undef,0.1)'; done
pgrep -f "$OUT/doc.solid" >/dev/null && echo "$LABEL: app $PID still running" || echo "$LABEL: done, app $PID gone"
