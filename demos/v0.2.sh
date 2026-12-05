#!/bin/sh
# v0.2 "Combine": plays the demo script of docs/ROADMAP.md on a hidden window and checks each step
# from the app's semantic tree: a plate (a box), four holes (cylinders) cut through it, a hole's
# radius changed, undo and redo, save, STL export, reopen.
#
#   demos/v0.2.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# and python3 (to read the binary STL). The output folder (default: a fresh temporary one) receives
# the saved document, the STL, the app's logs and a frame per step. Exits non-zero at the first
# failed check; always quits the app it started. The STL is written by the command line
# (`solid --export-stl`): the Export STL button raises a native dialog, which a script must not.
#
# Everything is driven through the ui tree (buttons and list rows by name, fields by order), so
# nothing here depends on where the toolbar puts its buttons.

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.2.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
FILE="$OUT/plate.solid"
STL="$OUT/plate.stl"
PID=""
RUN=0
CHECK="start"
FRAME=0

command -v python3 >/dev/null 2>&1 || { echo "FAIL: python3 is needed to read the STL"; exit 2; }
for bin in "$APP" "$REMOTE"; do
    if [ ! -x "$bin" ]; then
        echo "FAIL: $bin is missing; build with: cargo build --release --offline -p solid -p solid-remote-client"
        exit 2
    fi
done

# --- The app's life ------------------------------------------------------------------------------

stop_app() {
    [ -n "$PID" ] || return 0
    if kill -0 "$PID" 2>/dev/null; then
        "$REMOTE" "$PID" quit >/dev/null 2>&1
        deadline=$(demo_deadline)
        while kill -0 "$PID" 2>/dev/null && demo_waiting "$deadline"; do
            sleep 0.1
        done
        if kill -0 "$PID" 2>/dev/null; then
            echo "  (the app did not quit; stopping pid $PID)"
            kill "$PID" 2>/dev/null
        fi
    fi
    PID=""
}

trap 'stop_app' EXIT
trap 'stop_app; exit 130' INT TERM

fail() {
    echo "FAIL [$CHECK]: $*"
    if [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; then
        "$REMOTE" "$PID" grab out="$OUT/failed.png" >/dev/null 2>&1 && echo "  frame: $OUT/failed.png"
    fi
    echo "  log: $OUT/app-$RUN.log"
    stop_app
    exit 1
}

# Starts the app on FILE (a new document that saves there, or the file opened).
start_app() {
    stop_app
    RUN=$((RUN + 1))
    MAKEPAD_HIDE_WINDOWS=1 "$APP" --remote "$1" >"$OUT/app-$RUN.log" 2>&1 &
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        PID=$(sed -n 's/.*\[makepad-remote\] pid=\([0-9][0-9]*\).*/\1/p' "$OUT/app-$RUN.log" | head -n 1)
        [ -n "$PID" ] && break
        sleep 0.1
    done
    [ -n "$PID" ] || fail "the app did not announce its remote endpoint"
    retry window_is_up || fail "the window did not appear"
}

# Waits (bounded) for the app to exit by itself; then it is no longer ours to quit.
expect_exit() {
    deadline=$(demo_deadline)
    while kill -0 "$PID" 2>/dev/null && demo_waiting "$deadline"; do
        sleep 0.1
    done
    kill -0 "$PID" 2>/dev/null && fail "$1"
    PID=""
}

# --- Talking to it -------------------------------------------------------------------------------

rc() {
    "$REMOTE" "$PID" "$@"
}

retry() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        "$@" && return 0
        sleep 0.1
    done
    return 1
}

window_is_up() {
    rc ui find role=window 2>/dev/null | grep -q ' window "'
}

title() {
    rc ui find role=window | sed -n 's/^#[0-9a-f]* window "\(.*\)" .*/\1/p' | head -n 1
}

# The n-th text field of the properties panel: 0 name, then the sizes, position X Y Z, rotation.
field() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | head -n 1
}

field_node() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#\([0-9a-f]*\) text_field .*/\1/p' | head -n 1
}

list_names() {
    rc ui | awk '
        / list / && !inlist { inlist = 1; match($0, /^ */); depth = RLENGTH; next }
        inlist {
            match($0, /^ */)
            if (RLENGTH <= depth) { inlist = 0; next }
            if ($0 ~ / button "/) { sub(/^[^"]*"/, ""); sub(/".*$/, ""); names = names sep $0; sep = ", " }
        }
        END { print names }'
}

# The status bar: the text at the bottom left.
status_text() {
    rc ui find role=static_text | awk '/ 11,789 / { sub(/^[^"]*"/, ""); sub(/" [0-9][0-9]*,789 .*$/, ""); print; exit }'
}

press() {
    answer=$(rc ui act q="role=button name=\"$1\"" press wait=1 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "pressing \"$1\": $answer" ;;
    esac
}

# A key, with optional modifiers (logo=1 shift=1 ...).
key() {
    rc key c="$@" wait=1 >/dev/null || fail "key $*"
}

click() {
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$1" y="$2" wait=1 >/dev/null || fail "click"
}

# Replaces the text of the n-th field (it keeps the focus).
type_field() {
    node=$(field_node "$1")
    [ -n "$node" ] || fail "no text field $1"
    old=$(field "$1")
    answer=$(rc ui type node="$node" t="$2" from=0 to=${#old} 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "typing \"$2\" into field $1: $answer" ;;
    esac
}

# Types into the n-th field and presses Return.
enter_field() {
    type_field "$1" "$2"
    key ReturnKey
}

expect() {
    what=$1
    want=$2
    shift 2
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        got=$("$@")
        [ "$got" = "$want" ] && return 0
        sleep 0.1
    done
    fail "$what is \"$got\", expected \"$want\""
}

expect_field() {
    expect "field $1 ($2)" "$3" field "$1"
}

expect_status() {
    expect "the status bar" "$1" status_text
}

pointer_down() {
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=down x="$1" y="$2" wait=1 >/dev/null || fail "pointer down"
}

pointer_moves() {
    while [ $# -ge 2 ]; do
        rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
        shift 2
    done
}

pointer_up() {
    rc mouse k=up x="$1" y="$2" wait=1 >/dev/null || fail "pointer up"
}


# --- For this demo ---------------------------------------------------------------------------------

# The object list as "Name, >Input, >>Nested, ...": one ">" per indentation step of 16 points.
tree() {
    rc ui | awk '
        / list / && !inlist { inlist = 1; match($0, /^ */); depth = RLENGTH; next }
        inlist {
            match($0, /^ */)
            if (RLENGTH <= depth) { inlist = 0; next }
            if ($0 ~ / button "/) {
                line = $0
                sub(/^[^"]*"/, "", line); name = line; sub(/".*$/, "", name)
                rest = line; sub(/^[^"]*" [a-z,]* /, "", rest); split(rest, xy, ","); x = xy[1] + 0
                n++; names[n] = name; xs[n] = x
                if (n == 1 || x < min) min = x
            }
        }
        END {
            for (i = 1; i <= n; i++) {
                pad = ""
                for (k = 0; k < (xs[i] - min) / 16 - 0.5; k++) pad = pad ">"
                out = out sep pad names[i]; sep = ", "
            }
            print out
        }'
}

# The measure line of the properties panel (the one that ends in mm3).
. "$ROOT/demos/lib/measure.sh"

# The volume a combination's measure line gives ("40 x 5 x 30 mm, about 5435 mm3").
measured_volume() {
    measure | sed -n 's/ (approximate: .*)$//;s/^.* \([0-9.]*\) mm3$/\1/p'
}

within() { # within VALUE WANT PERCENT
    awk -v v="$1" -v w="$2" -v p="$3" 'BEGIN { d = v - w; if (d < 0) d = -d; exit !(v != "" && d <= w * p / 100) }'
}

# Waits until the combination's measure reads a volume within 1% of $1 (it says "building" first).
expect_volume() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        got=$(measured_volume)
        [ -n "$got" ] && within "$got" "$1" 1 && return 0
        sleep 0.1
    done
    fail "the measure line is \"$(measure)\", expected a volume within 1% of $1 mm3"
}

expect_size() {
    expect "the size in the measure line" "$1" measure_size
}

# Clicks a list row by its name with Shift held (adds it to the selection, after the others).
shift_click_row() {
    bounds=$(rc ui find q="role=button name=\"$1\"" | sed -n 's/^#[0-9a-f]* button "[^"]*" [a-z,]* \([0-9.]*\),\([0-9.]*\) \([0-9.]*\)x\([0-9.]*\).*/\1 \2 \3 \4/p' | head -n 1)
    [ -n "$bounds" ] || fail "no row named \"$1\""
    set -- $bounds
    x=$(awk -v a="$1" -v b="$3" 'BEGIN { printf "%d", a + b / 2 }')
    y=$(awk -v a="$2" -v b="$4" 'BEGIN { printf "%d", a + b / 2 }')
    rc mouse k=move x="$x" y="$y" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$x" y="$y" shift=1 wait=1 >/dev/null || fail "shift-click"
}

heading() {
    rc ui find q='role=static_text text~=position' | sed -n 's/^#[0-9a-f]* static_text "\([^"]*\)".*/\1/p' | head -n 1
}

frame() {
    FRAME=$((FRAME + 1))
    name=$(printf '%02d-%s.png' "$FRAME" "$1")
    rc grab out="$OUT/$name" >/dev/null || fail "grabbing a frame"
}

step() {
    CHECK=$1
    echo "ok   $1"
}

# The plate with four holes of radius 3 (one of them 4): its exact volume, mm3.
V_ALL3=$(awk 'BEGIN { printf "%.3f", 40 * 5 * 30 - 4 * 3.141592653589793 * 9 * 5 }')
V_ONE4=$(awk 'BEGIN { printf "%.3f", 40 * 5 * 30 - 3 * 3.141592653589793 * 9 * 5 - 3.141592653589793 * 16 * 5 }')

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.2 demo; output in $OUT"

CHECK="1 make a plate"
start_app "$FILE"
expect "the title" "plate.solid - Solid" title
press Box
# Box fields: 0 name, 1 width, 2 height, 3 depth, 4..6 position X Y Z.
enter_field 1 40
enter_field 2 5
enter_field 3 30
enter_field 5 2.5
expect_field 1 width 40
expect_field 2 height 5
expect_field 3 depth 30
expect_field 5 "position Y" 2.5
expect_size "40 x 5 x 30 mm"
step "1 a plate: Box 1, 40 x 5 x 30 mm, resting on the ground"

CHECK="2 four cylinders through it"
# Cylinder fields: 0 name, 1 radius, 2 height, 3..5 position X Y Z.
for spot in "1 -12 -8" "2 12 -8" "3 -12 8" "4 12 8"; do
    set -- $spot
    press Cylinder
    expect_field 0 name "Cylinder $1"
    enter_field 1 3
    enter_field 3 "$2"
    enter_field 4 10
    enter_field 5 "$3"
    expect_field 1 radius 3
    expect_field 3 "position X" "$2"
    expect_field 5 "position Z" "$3"
done
expect "the object list" "Part 1, >Box 1, Part 2, >Cylinder 1, Part 3, >Cylinder 2, Part 4, >Cylinder 3, Part 5, >Cylinder 4" tree
frame placed
step "2 four cylinders of radius 3 at X +-12, Z +-8, through the plate"

CHECK="3 cut"
press "Box 1"
for n in 1 2 3 4; do
    shift_click_row "Cylinder $n"
done
selection_labels() {
    rc ui find 'q=role=static_text text="Selected 5 objects: Box 1, Cylinder 1, Cylinder 2, Cylinder 3, Cylinder 4"' | tail -n 1
}
expect "the same five selected rows in Properties and status" "-- 2 matches" selection_labels
press Cut
expect_status "Cut 1: Box 1 minus 4 bodies"
expect "the object list" "Part 1, >Box 1, >Cut 1, >>Cylinder 1, >>Cylinder 2, >>Cylinder 3, >>Cylinder 4" tree
expect_field 0 name "Cut 1"
expect_size "40 x 5 x 30 mm"
expect_volume "$V_ALL3"
frame cut
step "3 plate first, then the cylinders, Cut: Box 1 then Cut 1 with its four cylinders, about $(measured_volume) mm3 (exact $V_ALL3)"

CHECK="4 change a hole's radius"
press "Cylinder 2"
expect "the position heading" "Cylinder 2 position in Part 1 (mm)" heading
expect_field 1 radius 3
enter_field 1 4
expect_status "Radius 4 mm"
expect_field 1 radius 4
press "Cut 1"
expect_volume "$V_ONE4"
frame radius
step "4 Cylinder 2 (\"Cylinder 2 position in Part 1\") to radius 4: Cut 1 now about $(measured_volume) mm3 (exact $V_ONE4)"

CHECK="5 undo and redo"
press Undo
expect_volume "$V_ALL3"
press Redo
expect_volume "$V_ONE4"
press "Cylinder 2"
expect_field 1 radius 4
step "5 Undo brings back radius 3 (exact $V_ALL3 mm3), Redo radius 4 (exact $V_ONE4 mm3)"

CHECK="6 save"
press Save
expect "the title" "plate.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
cp "$FILE" "$OUT/plate-saved.solid"
step "6 save: $FILE"

CHECK="7 export STL"
stop_app
answer=$("$APP" --export-stl "$STL" "$FILE" 2>&1) || fail "the export failed: $answer"
case "$answer" in
    "Exported 1 body, "*" triangles to $STL") ;;
    *) fail "the export said: $answer" ;;
esac
facts=$(python3 -I - "$STL" <<'PY'
import struct, sys
data = open(sys.argv[1], "rb").read()
count = struct.unpack_from("<I", data, 80)[0]
lo, hi, volume = [float("inf")] * 3, [float("-inf")] * 3, 0.0
for i in range(count):
    a, b, c = (struct.unpack_from("<3f", data, 84 + 50 * i + 12 + 12 * k) for k in range(3))
    for p in (a, b, c):
        for k in range(3):
            lo[k], hi[k] = min(lo[k], p[k]), max(hi[k], p[k])
    volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6
print(len(data), count, *("%.3f" % (hi[k] - lo[k]) for k in range(3)), "%.1f" % volume)
PY
) || fail "reading the STL"
set -- $facts
[ "$2" -gt 0 ] || fail "the STL has no triangles"
[ "$1" -eq $((84 + 50 * $2)) ] || fail "the STL is $1 bytes, expected 84 + 50 x $2"
[ "$3 $4 $5" = "40.000 5.000 30.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 40 x 5 x 30"
within "$6" "$V_ONE4" 1 || fail "the STL encloses $6 mm3, expected within 1% of $V_ONE4"
step "7 export: $2 triangles, $1 bytes, 40 x 5 x 30 mm, $6 mm3 enclosed"

CHECK="8 reopen"
start_app "$FILE"
expect "the title" "plate.solid - Solid" title
expect "the object list" "Part 1, >Box 1, >Cut 1, >>Cylinder 1, >>Cylinder 2, >>Cylinder 3, >>Cylinder 4" tree
press "Cut 1"
expect_size "40 x 5 x 30 mm"
expect_volume "$V_ONE4"
REOPENED=$(measured_volume)
press "Cylinder 2"
expect_field 1 radius 4
expect_field 3 "position X" 12
expect_field 5 "position Z" -8
press "Box 1"
expect_field 1 width 40
expect_field 2 height 5
frame reopened
press Save
cmp -s "$FILE" "$OUT/plate-saved.solid" || fail "the reopened document saves differently from the first save"
step "8 reopen: the same tree, Cut 1 about $REOPENED mm3, Cylinder 2 radius 4; saved again byte for byte"

stop_app
demo_passed
