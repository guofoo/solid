#!/bin/sh
# v0.1 "Blocks": plays the demo script of docs/ROADMAP.md on a hidden window and checks each step
# from the app's semantic tree (the `ui` command of the remote control).
#
#   demos/v0.1.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# The output folder (default: a fresh temporary one) receives the saved file, the app's log and a
# frame per step. Exits non-zero at the first failed check; always quits the app it started.
#
# Pointer positions in the view are relative to the view (see "Where the 3D view is" below), with
# the default camera. A cylinder added after a box sits at X 55: its Move handle's middle is at
# about (272, 54) and its X arrow passes (379, 84); moved to X 23, its Rotate handle's middle is
# at about (108, 7).

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.1.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
FILE="$OUT/demo.solid"
PID=""
STEP="start"
FRAME=0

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
    echo "FAIL [$STEP]: $*"
    if [ -n "$PID" ]; then
        "$REMOTE" "$PID" grab out="$OUT/failed.png" >/dev/null 2>&1 && echo "  frame: $OUT/failed.png"
    fi
    echo "  log: $OUT/app-$RUN.log"
    stop_app
    exit 1
}

RUN=0
start_app() {
    RUN=$((RUN + 1))
    MAKEPAD_HIDE_WINDOWS=1 "$APP" --remote "$FILE" >"$OUT/app-$RUN.log" 2>&1 &
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        PID=$(sed -n 's/.*\[makepad-remote\] pid=\([0-9][0-9]*\).*/\1/p' "$OUT/app-$RUN.log" | head -n 1)
        [ -n "$PID" ] && break
        sleep 0.1
    done
    [ -n "$PID" ] || fail "the app did not announce its remote endpoint"
    # Ready once the window is in the tree.
    retry window_title_is_set || fail "the window did not appear"
    find_view
}

# --- Talking to it -------------------------------------------------------------------------------

rc() {
    "$REMOTE" "$PID" "$@"
}

# Poll the condition until it succeeds or the hang deadline expires.
retry() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        "$@" && return 0
        sleep 0.1
    done
    return 1
}

window_title_is_set() {
    rc ui find role=window 2>/dev/null | grep -q ' window "'
}

title() {
    rc ui find role=window | sed -n 's/^#[0-9a-f]* window "\(.*\)" .*/\1/p' | head -n 1
}

# The text of the n-th text field of the properties panel (0 name, then sizes, position, rotation).
field() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | head -n 1
}

# The names in the object list, joined by ", ".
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

. "$ROOT/demos/lib/measure.sh"

status_text() {
    rc ui find role=static_text | awk '/ 11,789 / { sub(/^[^"]*"/, ""); sub(/" [0-9].*$/, ""); print; exit }'
}

# Presses a toolbar button (or a list row) by its name.
press() {
    answer=$(rc ui act q="role=button name=\"$1\"" press wait=1 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "pressing \"$1\": $answer" ;;
    esac
}

# expect WHAT WANT COMMAND...: retries COMMAND until it prints WANT.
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

# Replaces the text of the n-th text field (see `field`) and leaves the caret in it.
type_field() {
    line=$(rc ui find role=text_field nth="$1")
    node=$(echo "$line" | sed -n 's/^#\([0-9a-f]*\) text_field .*/\1/p' | head -n 1)
    [ -n "$node" ] || fail "no text field $1"
    old=$(echo "$line" | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | head -n 1)
    answer=$(rc ui type node="$node" t="$2" from=0 to=${#old} 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "typing \"$2\" into field $1: $answer" ;;
    esac
}

# A pointer drag through the given points: press at the first, move through the rest, release.
drag() {
    set -- $(vxy "$1" "$2") "$@"
    x=$1
    y=$2
    shift 4
    rc mouse k=move x="$x" y="$y" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=down x="$x" y="$y" wait=1 >/dev/null || fail "pointer down"
    while [ $# -ge 2 ]; do
        set -- $(vxy "$1" "$2") "$@"
        x=$1
        y=$2
        shift 4
        rc mouse k=move x="$x" y="$y" wait=1 >/dev/null || fail "pointer move"
    done
    rc mouse k=up x="$x" y="$y" wait=1 >/dev/null || fail "pointer up"
}

frame() {
    FRAME=$((FRAME + 1))
    name=$(printf '%02d-%s.png' "$FRAME" "$1")
    rc grab out="$OUT/$name" >/dev/null || fail "grabbing a frame"
}

step() {
    STEP=$1
    echo "ok   $1"
}

# Cylinder fields: 0 name, 1 radius, 2 height, 3..5 position X Y Z, 6..8 rotation X Y Z.
expect_cylinder() {
    expect_field 0 name "$1"
    expect_field 1 radius "$2"
    expect_field 3 "position X" "$3"
    expect_field 6 "rotation X" "$4"
}

# --- Where the 3D view is --------------------------------------------------------------------------

# Points in the 3D view are given relative to the view, not the window: x and y from its middle,
# in thousandths of its height (right and down are positive). The default camera's picture scales
# with the view's height whatever its width, and so do the handles, so these stay right when the
# toolbar or the panels change. The view's rectangle is read from the ui tree, where the view is a
# canvas node named "3D view".
VIEW=""
find_view() {
    VIEW=$(rc ui find role=canvas | awk '{
        for (i = 1; i < NF; i++)
            if ($i ~ /^[0-9.]+,[0-9.]+$/ && $(i + 1) ~ /^[0-9.]+x[0-9.]+$/) {
                split($i, at, ","); split($(i + 1), size, "x"); print at[1], at[2], size[1], size[2]; exit
            }
    }')
    [ -n "$VIEW" ] || fail "the 3D view (a canvas node) is not in the ui tree"
}

# vxy DX DY: prints the window layout point of a point of the view.
vxy() {
    awk -v view="$VIEW" -v dx="$1" -v dy="$2" 'BEGIN {
        split(view, r, " ")
        printf "%d %d", r[1] + r[3] / 2 + dx * r[4] / 1000 + 0.5, r[2] + r[4] / 2 + dy * r[4] / 1000 + 0.5
    }'
}

# --- The demo ------------------------------------------------------------------------------------

rm -f "$FILE"
echo "Solid v0.1 demo; output in $OUT"

STEP="1 start the app"
start_app
expect "the title" "demo.solid - Solid" title
expect "the object list" "" list_names
frame start
step "1 the app starts with an empty document"

STEP="1 add a box"
press Box
expect "the object list" "Part 1, Box 1" list_names
expect "the title" "demo.solid * - Solid" title
expect_field 0 name "Box 1"
step "1 add a box: Box 1 in the list, the title shows unsaved changes"

STEP="1 add a cylinder"
press Cylinder
expect "the object list" "Part 1, Box 1, Part 2, Cylinder 1" list_names
expect_cylinder "Cylinder 1" 15 55 0
expect_field 4 "position Y" 20
expect "the measure line" "30 x 40 x 30 mm, volume 28274.334 mm3" measure
frame added
step "1 add a cylinder: Cylinder 1, radius 15, at X 55 beside the box"

STEP="2 drag the cylinder onto the box"
press Move
# The red X arrow, pulled 32 mm towards the box.
drag 332.1 74.29  323.1 71.61  305.11 66.26  278.13 58.23  242.15 47.53  215.17 39.5  188.18 31.47
expect_cylinder "Cylinder 1" 15 23 0
expect_field 4 "position Y" 20
expect_field 5 "position Z" 0
frame moved
step "2 drag the X arrow: the cylinder moves to X 23, into the box (which spans X -20..20)"

STEP="2 rotate the cylinder 90 degrees"
press Rotate
# The red X ring round the cylinder at X 23, turned a quarter of the way round.
drag 168.16 68.67  182.7 29.55  191.87 -12.61  194.45 -52.79  192.21 -87.85  183.77 -117.56  168.07 -138.97
expect_cylinder "Cylinder 1" 15 23 90
expect_field 7 "rotation Y" 0
expect_field 8 "rotation Z" 0
frame rotated
step "2 drag the X ring: the cylinder turns 90 degrees about X"

STEP="3 change the radius"
type_field 1 22.5
rc key c=ReturnKey wait=1 >/dev/null || fail "pressing Return"
expect_cylinder "Cylinder 1" 22.5 23 90
expect "the measure line" "45 x 40 x 45 mm, volume 63617.251 mm3" measure
frame radius
step "3 type radius 22.5: the size reads 45 x 40 x 45 mm, volume 63617.251 mm3"

STEP="4 undo three times"
press Undo
expect_cylinder "Cylinder 1" 15 23 90
press Undo
expect_cylinder "Cylinder 1" 15 23 0
press Undo
expect_cylinder "Cylinder 1" 15 55 0
expect "the object list" "Part 1, Box 1, Part 2, Cylinder 1" list_names
frame undone
step "4 undo three times: radius 15, then rotation 0, then back at X 55"

STEP="4 redo three times"
press Redo
expect_cylinder "Cylinder 1" 15 23 0
press Redo
expect_cylinder "Cylinder 1" 15 23 90
press Redo
expect_cylinder "Cylinder 1" 22.5 23 90
expect "the measure line" "45 x 40 x 45 mm, volume 63617.251 mm3" measure
frame redone
step "4 redo three times: X 23, rotation 90, radius 22.5 again"

STEP="5 save"
press Save
expect "the title" "demo.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
cp "$FILE" "$OUT/saved-first.solid"
step "5 save: $FILE written, the title no longer shows unsaved changes"

STEP="5 new document"
press New
expect "the title" "Untitled - Solid" title
expect "the object list" "" list_names
frame new
step "5 new document: empty, Untitled"

STEP="5 open the saved file"
# Open shows a native file dialog, which a script must not raise: the app is started again with
# the file instead, which opens it the same way.
stop_app
start_app
expect "the title" "demo.solid - Solid" title
expect "the object list" "Part 1, Box 1, Part 2, Cylinder 1" list_names
press "Cylinder 1"
expect_cylinder "Cylinder 1" 22.5 23 90
expect_field 2 height 40
expect_field 4 "position Y" 20
expect_field 5 "position Z" 0
expect_field 7 "rotation Y" 0
expect_field 8 "rotation Z" 0
expect "the measure line" "45 x 40 x 45 mm, volume 63617.251 mm3" measure
press "Box 1"
expect_field 0 name "Box 1"
expect_field 1 width 40
expect_field 2 height 20
expect_field 3 depth 30
expect_field 4 "position X" 0
expect_field 5 "position Y" 10
expect "the title" "demo.solid - Solid" title
frame reopened
# Saved again unchanged, the file is the same byte for byte.
press Save
expect "the title" "demo.solid - Solid" title
cmp -s "$FILE" "$OUT/saved-first.solid" || fail "the reopened document saves differently from the first save"
step "5 reopen: Box 1 and Cylinder 1 come back as saved (radius 22.5, X 23, rotation 90), file identical"

stop_app
demo_passed
