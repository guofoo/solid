#!/bin/sh
# v0.5 "Dimensions": plays the demo script of docs/ROADMAP.md on a hidden window and checks each
# step from what the app reports (status bar, the sketch's state line, the picked thing, the list
# of dimensions and relations, fields, object list, measure line): a rectangle sketched on the Top
# plane is dimensioned 60 by 40 and fixed at a corner (fully constrained); a circle gets a diameter
# of 5 and distances of 15 from the left and bottom sides; it is extruded 10 high; in the sketch
# the width becomes 80 and the body follows; a second width is refused and nothing changes;
# the height dimension is removed (one degree of freedom) and the top-right corner dragged up 10;
# undo and redo; save; STL export; reopen.
#
#   demos/v0.5.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# and python3 (to read the binary STL). The output folder (default: a fresh temporary one) receives
# the saved document, the STL, the app's logs and a frame per step. Exits non-zero at the first
# failed check; always quits the app it started. The STL is written by the command line
# (`solid --export-stl`): the Export STL button raises a native dialog, which a script must not.
#
# Buttons, list rows and fields are found through the ui tree. Only the clicks in the view are
# positions, relative to the view (see "Where the 3D view is" below). A new sketch on an empty
# document shows the plane 200 mm high around its origin in the middle of the view: 1 mm is 5
# thousandths of the view's height, u to the right and v up; clicks snap to whole millimetres.
# Edit Sketch frames the body and its sketch instead: the middle of the plate is in the middle of
# the view, and 1 mm is 11.81 thousandths for the 60 x 40 plate, 9.62 for the 80 x 40 one
# (measured on frames: the plate's sides 7.775 and 6.33 points per mm of a 658-point-high view).
# Every pick is read back (the status names the point, or the panel the line), so a change of
# framing fails clearly.
#
# The numbers, worked out by hand (mm, mm2, mm3):
#   Rectangle: 4 points (8 coordinates), 4 relations (H, V, H, V): 4 degrees of freedom.
#   Width and height dimensions: 2 left; a fixed corner: 0, fully constrained.
#   Circle: 3 more (centre u, v and diameter); diameter 10 and two distances of 15: 0 again.
#   The circle's area: pi * 5^2 = 78.540.
#   60 x 40 plate: 2400 - 78.540 = 2321.460 mm2; extruded 10: 24000 - 785.398 = 23214.602.
#   Width 80: 3200 - 78.540 = 3121.460 mm2; 32000 - 785.398 = 31214.602.
#   A second width repeats the first (80) through the two vertical sides: refused.
#   Without the height dimension the only freedom left is the height: 1 degree of freedom.
#   Top-right corner (80, 40) dragged to (80, 50): 80 x 50, 4000 - 78.540 = 3921.460 mm2;
#   extruded: 40000 - 785.398 = 39214.602.

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.5.XXXXXX") || exit 1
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
    find_view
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
    rc ui find q='role=static_text text~=Position' | sed -n 's/^#[0-9a-f]* static_text "\([^"]*\)".*/\1/p' | head -n 1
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


# The selected item's measure line without its volume part ("60 x 10 x 40 mm").
size_text() {
    measure | sed -n 's/^\([^,]*\),.*/\1/p'
}

# The properties panel's line about a sketch's outlines ("1 closed outline, area 1600 mm2").
outlines() {
    rc ui find q='role=static_text text~=outline' | awk '/ 1083,/ { sub(/^[^"]*"/, ""); sub(/" 1083,.*$/, ""); print; exit }'
}

# A click in the view at a layout point.
# A click at a point of the view (see vxy).
view_click() {
    click $(vxy "$1" "$2")
}

# --- For this demo ---------------------------------------------------------------------------------

# In sketch mode the Size field comes first among the text fields, then Name, then the picked
# thing's fields (a point's U and V, a dimension's Value, an outline's numbers).
SIZE_FIELD=0
VALUE_FIELD=2

# The properties panel's first line in a sketch: its state ("Fully constrained", "Under-constrained:
# 3 degrees of freedom").
sketch_state() {
    rc ui find q='role=static_text text~=onstrained' | awk '/ 1083,/ { sub(/^[^"]*"/, ""); sub(/" 1083,.*$/, ""); print; exit }'
}

# The panel's description of what is picked ("Line 1, 60 mm", "Point 3 at (80, 50)"): the static
# text that follows the state line.
picked_text() {
    rc ui find role=static_text | awk '
        / 1083,/ && /onstrained/ { getline; if ($0 ~ / 1083,/ && $0 !~ /"Name"/) { sub(/^[^"]*"/, ""); sub(/" 1083,.*$/, ""); print }; exit }'
}

# The sketch's dimensions and relations, as the panel lists them (rows are buttons at x 1080).
rows() {
    rc ui find role=button | awk '/ 1080,/ { sub(/^[^"]*"/, ""); sub(/".*$/, ""); out = out sep $0; sep = ", " } END { print out }'
}

# The note Finish Sketch puts beside the status ("Sketch 1 is fully constrained").
sketch_note() {
    demo_label sketch_status
}

shift_view_click() {
    set -- $(vxy "$1" "$2")
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$1" y="$2" shift=1 wait=1 >/dev/null || fail "shift-click"
}

# A point of the sketch (u, v in mm) in the edit view, as view thousandths (see the top): the
# view's middle shows the sketch point (CU, CV), and 1 mm is SCALE thousandths.
CU=40
CV=20
SCALE=9.62
sxy() {
    awk -v u="$1" -v v="$2" -v cu="$CU" -v cv="$CV" -v s="$SCALE" 'BEGIN { printf "%.1f %.1f", (u - cu) * s, (cv - v) * s }'
}
sketch_click() {
    view_click $(sxy "$1" "$2")
}
shift_sketch_click() {
    shift_view_click $(sxy "$1" "$2")
}

expect_state() {
    expect "the sketch's state" "$1" sketch_state
}
expect_picked() {
    expect "the picked thing" "$1" picked_text
}
expect_rows() {
    expect "the list of dimensions and relations" "$1" rows
}

V_CIRCLE=$(awk 'BEGIN { printf "%.3f", 3.141592653589793 * 25 * 10 }')
V60=$(awk -v c="$V_CIRCLE" 'BEGIN { printf "%.3f", 24000 - c }')
V80=$(awk -v c="$V_CIRCLE" 'BEGIN { printf "%.3f", 32000 - c }')
V80x50=$(awk -v c="$V_CIRCLE" 'BEGIN { printf "%.3f", 40000 - c }')
RELATIONS="Horizontal: Line 1, Vertical: Line 2, Horizontal: Line 3, Vertical: Line 4, Coincident: Point 1, Origin"
ROWS_FULL="$RELATIONS, Length 1 = 60 mm, Length 2 = 40 mm, Diameter 1 = 10 mm, Distance Point 6 to Line 4 = 15 mm, Distance Point 6 to Line 1 = 15 mm"
ROWS_80=$(printf '%s' "$ROWS_FULL" | sed 's/Length 1 = 60 mm/Length 1 = 80 mm/')
ROWS_NO_HEIGHT=$(printf '%s' "$ROWS_80" | sed 's/Length 2 = 40 mm, //')

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.5 demo; output in $OUT"

CHECK="1 sketch a rectangle on Top"
start_app "$FILE"
expect "the title" "plate.solid - Solid" title
press "Sketch Top"
expect "the object list" "Sketch 1" tree
press Rectangle
expect_status "Rectangle: click the first corner"
view_click 0 0
view_click 300 -200
expect_status "Outline added: 2 horizontal, 2 vertical, 1 coincident with the origin"
expect "the sketch" "1 closed outline, area 2400 mm2" outlines
expect_state "Under-constrained: 2 degrees of freedom"
expect_rows "$RELATIONS"
frame rectangle
step "1 Sketch Top, Rectangle from (0, 0) to (60, 40): four lines with H, V, H, V; 4 degrees of freedom"

CHECK="2 dimension it 60 by 40 and fix a corner"
press Pick
expect_status "Pick: click an outline to edit it"
view_click 100 0
expect_picked "Line 1, 60 mm"
press Dimension
expect_status "Length 1 = 60 mm. Type its value and press Return, or Escape to keep 60. Sketch 1 has 1 degree of freedom left. Point 3 can still move"
expect_picked "Length 1 = 60 mm"
expect_field "$VALUE_FIELD" value 60
view_click 300 -60
expect_picked "Line 2, 40 mm"
press Dimension
expect_status "Length 2 = 40 mm. Type its value and press Return, or Escape to keep 40. Sketch 1 is fully constrained"
expect_field "$VALUE_FIELD" value 40
view_click 0 0
expect_status "Selected Point 1"
expect_picked "Point 1 at (0, 0)"
press Fix
expect_status "Point 1 is already fixed. Sketch 1 is fully constrained"
expect_state "Fully constrained"
step "2 Dimension on Line 1 (60) and Line 2 (40), Fix on Point 1: fully constrained"

CHECK="3 a circle with a diameter and two distances"
press Circle
expect_status "Circle: click the centre"
view_click 75 -75
type_field "$SIZE_FIELD" 10
key ReturnKey
# A typed circle is held by the diameter typed (smalls2 D.3).
expect_status "Outline added: 1 diameter dimension"
expect_state "Under-constrained: 2 degrees of freedom"
press Pick
view_click 100 -75
expect_picked "Circle 1, diameter 10 mm"
press Dimension
expect_status "The driving dimension is redundant. Conflicts with Diameter 1 = 10 mm. Sketch 1 has 2 degrees of freedom left. Point 6 can still move"
view_click 75 -75
expect_status "Selected Point 6"
expect_picked "Point 6 at (15, 15)"
shift_view_click 0 -60
expect_status "2 sketch items selected"
press Dimension
expect_status "Distance Point 6 to Line 4 = 15 mm. Type its value and press Return, or Escape to keep 15. Sketch 1 has 1 degree of freedom left. Point 6 can still move"
expect_field "$VALUE_FIELD" value 15
view_click 75 -75
shift_view_click 100 0
press Dimension
expect_status "Distance Point 6 to Line 1 = 15 mm. Type its value and press Return, or Escape to keep 15. Sketch 1 is fully constrained"
expect_state "Fully constrained"
expect_rows "$ROWS_FULL"
expect "the sketch" "2 closed outlines, area 2321.46 mm2" outlines
frame fully-constrained
step "3 Circle at (15, 15) diameter 10; Dimension: Ø10, 15 from the left side, 15 from the bottom: fully constrained"

CHECK="4 finish and extrude"
press "Finish Sketch"
expect_status "Sketch 1: 2 closed outlines. Extrude makes a body from it"
expect "the note beside the status" "Sketch 1 is fully constrained" sketch_note
press Extrude
expect_status "Created Extrude 1"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1" tree
expect_field 1 depth 10
expect "the measure line" "60 x 10 x 40 mm, volume $V60 mm3" measure
frame extruded
step "4 Finish Sketch, Extrude: Extrude 1, 60 x 10 x 40 mm, volume $V60 mm3"

CHECK="5 the width to 80"
press "Sketch 1"
expect_state "Fully constrained"
press "Edit Sketch"
expect_status "Pick: click an outline to edit it"
press "Length 1 = 60 mm"
expect_status "Length 1 = 60 mm"
expect_field "$VALUE_FIELD" value 60
enter_field "$VALUE_FIELD" 80
expect_status "Length 1 = 80 mm. Sketch 1 is fully constrained"
expect_rows "$ROWS_80"
expect "the sketch" "2 closed outlines, area 3121.46 mm2" outlines
frame width-80
press "Finish Sketch"
press "Extrude 1"
expect "the measure line" "80 x 10 x 40 mm, volume $V80 mm3" measure
frame body-80
step "5 Edit Sketch, the row Length 1, Value 80: the sketch follows and Extrude 1 is 80 x 10 x 40 mm, $V80 mm3"

CHECK="6 a second width is refused"
press "Sketch 1"
press "Edit Sketch"
sketch_click 20 40
expect_picked "Line 3, 80 mm"
# Since v0.8 a dimension that repeats another is refused when it is added, so there is no second
# width to set to 70. Line 3 stays picked: no Delete here (it would remove the outline).
press Dimension
expect_status "The driving dimension is redundant. Conflicts with Length 1 = 80 mm. Sketch 1 is fully constrained"
expect_picked "Line 3, 80 mm"
expect "the sketch" "2 closed outlines, area 3121.46 mm2" outlines
frame refused
expect_rows "$ROWS_80"
step "6 a second width (Line 3, 80): refused as a repeat of Length 1, nothing added, nothing moves"

CHECK="7 remove the height"
press "Length 2 = 40 mm"
expect_status "Length 2 = 40 mm"
key Delete
expect_status "Removed Length 2. Sketch 1 has 1 degree of freedom left. Point 3 can still move"
expect_state "Under-constrained: 1 degree of freedom"
expect_rows "$ROWS_NO_HEIGHT"
frame under-constrained
step "7 the row Length 2 (the height) and Delete: 1 degree of freedom"

CHECK="8 drag the top-right corner"
set -- $(vxy $(sxy 80 40))
pointer_down "$1" "$2"
for v in 41 43 46 49 50; do
    set -- $(vxy $(sxy 80 $v))
    pointer_moves "$1" "$2"
done
expect_status "Point 3 at (80, 50). Sketch 1 has 1 degree of freedom left. Point 3 can still move"
expect "the sketch while dragging" "2 closed outlines, area 3121.46 mm2" outlines
frame dragging
pointer_up "$1" "$2"
expect_status "Point 3 at (80, 50). Sketch 1 has 1 degree of freedom left. Point 3 can still move"
expect "the sketch" "2 closed outlines, area 3921.46 mm2" outlines
expect_rows "$ROWS_NO_HEIGHT"
sketch_click 80 50
expect_picked "Point 3 at (80, 50)"
sketch_click 80 0
expect_picked "Point 2 at (80, 0)"
sketch_click 15 15
expect_picked "Point 6 at (15, 15)"
frame dragged
step "8 Point 3 dragged from (80, 40) to (80, 50): only the height changed (Point 2 and the circle stay)"

CHECK="9 undo and redo"
press Undo
expect "the sketch" "2 closed outlines, area 3121.46 mm2" outlines
press Redo
expect "the sketch" "2 closed outlines, area 3921.46 mm2" outlines
press "Finish Sketch"
expect "the note beside the status" "An under-constrained sketch can still be extruded. Sketch 1 has 1 degree of freedom left. Point 3 can still move" sketch_note
press "Extrude 1"
expect "the measure line" "80 x 10 x 50 mm, volume $V80x50 mm3" measure
frame body-80x50
step "9 Undo: back to 40 high; Redo: 50 high; Extrude 1 is 80 x 10 x 50 mm, $V80x50 mm3"

CHECK="10 save"
press Save
expect "the title" "plate.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
# v0.5 introduced version 5; later versions write a later one. The check is that the app writes
# its current format (5 or later).
SAVED_VERSION=$(sed -n 's/^ *"version": \([0-9][0-9]*\),*$/\1/p' "$FILE" | head -n 1)
[ -n "$SAVED_VERSION" ] && [ "$SAVED_VERSION" -ge 5 ] || fail "$FILE is not a version 5 or later file (version \"$SAVED_VERSION\")"
cp "$FILE" "$OUT/plate-saved.solid"
step "10 save: $FILE (version $SAVED_VERSION)"

CHECK="11 export STL"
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
[ "$3 $4 $5" = "80.000 10.000 50.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 80 x 10 x 50"
within "$6" "$V80x50" 1 || fail "the STL encloses $6 mm3, expected within 1% of $V80x50"
step "11 export: $2 triangles, $1 bytes, 80 x 10 x 50 mm, $6 mm3 enclosed"

CHECK="12 reopen"
start_app "$FILE"
expect "the title" "plate.solid - Solid" title
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1" tree
press "Extrude 1"
expect "the measure line" "80 x 10 x 50 mm, volume $V80x50 mm3" measure
press "Sketch 1"
expect_state "Under-constrained: 1 degree of freedom"
expect "Sketch 1" "2 closed outlines, area 3921.46 mm2" outlines
press "Edit Sketch"
expect_rows "$ROWS_NO_HEIGHT"
press "Finish Sketch"
frame reopened
press Save
cmp -s "$FILE" "$OUT/plate-saved.solid" || fail "the reopened document saves differently from the first save"
step "12 reopen: the same tree, volume and sketch (1 degree of freedom, the same dimensions); saved again byte for byte"

stop_app
demo_passed
