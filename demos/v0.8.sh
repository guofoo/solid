#!/bin/sh
# v0.8 "Sketch tools": plays the demo script of docs/ROADMAP.md on a hidden window and checks each
# step from what the app reports (status bar, the sketch's state line, the picked thing, the list
# of dimensions and relations, fields, object list, measure line): a 60 x 40 plate is drawn with
# the Line tool on the Top plane and its sides come out horizontal and vertical by themselves; two
# corners are rounded with Sketch Fillet (8 mm: the default for the first, typed for the second); a
# slot 20 long and 6 wide is added; plate and slot are dimensioned until the sketch is fully
# constrained; the plate is extruded 10 high; its width goes from 60 to 70 and the body follows;
# then half a profile and a centreline on the Front plane are revolved about the centreline into
# a ring; undo and redo; save; STL export; reopen.
#
#   demos/v0.8.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# and python3 (to read the binary STL). The output folder (default: a fresh temporary one) receives
# the saved document, the STL, the app's logs and a frame per step. Exits non-zero at the first
# failed check; always quits the app it started (with the remote's quit; if that fails it says so
# and leaves the app running). The STL is written by the command line (`solid --export-stl`): the
# Export STL button raises a native dialog, which a script must not.
#
# Buttons, list rows and fields are found through the ui tree. Only the clicks in the view are
# positions, relative to the view (see "Where the 3D view is" below). A new sketch on an empty
# document shows the plane 200 mm high around its origin in the middle of the view: 1 mm is 5
# thousandths of the view's height, u to the right and v up; clicks snap to whole millimetres.
# A new sketch in a document with a body is framed around the body instead: for the second sketch
# (Front, beside the 70 mm plate seen edge on) the origin is 439.2 thousandths left of the view's
# middle and 62.3 below it, and 1 mm is 12.527 thousandths (measured on a frame: the plate's 70 mm
# are 577 points of a 658-point-high view). Every click in that sketch is read back (the panel
# names the point and its coordinates), so a change of framing fails clearly.
#
# The numbers, worked out by hand (mm, mm2, mm3):
#   Plate: corners (0,0) (60,0) (60,40) (0,40), drawn with Line: each side within 2 degrees of level
#     or upright gets Horizontal or Vertical (4 relations): 8 coordinates - 4 = 4 degrees of freedom.
#   Sketch Fillet at (60,0): no Size, so a fifth of the shorter line (40 / 5 = 8). At (60,40): Size 8.
#     A fillet swaps one corner for an arc (centre, start, end: +2 points, +4 coordinates) held by its
#     two tangencies, its own arc rule and its radius dimension (4): the freedom stays 4. Each rounded
#     corner removes r^2 (1 - pi/4) = 64 * 0.214602 = 13.735: 2400 - 27.469 = 2372.531.
#   Slot: centres (20,20) and (40,20), width 6 (radius 3): two lines and two caps, tangent all
#     round, sides parallel and, drawn level, horizontal: 2 centres and the radius, less the one
#     direction (5 - 1) = 4 more degrees of freedom, 8 in all. Its area: 20 * 6 + pi * 9 = 148.274.
#     The sketch: 2372.531 - 148.274 = 2224.257.
#   Dimensions: Fix on the corner (0,0) (2), the left side 40 (1), the corner (0,0) to the right side
#     60 (1); the slot's cap radius 3 (1), its centres 20 apart (1), its left centre 20 from the left
#     side and 20 from the bottom (2): 8, fully constrained.
#   Extruded 10: 22242.566 (flat faces and exact arcs: the measure line gives it exactly).
#   Width 70: 2224.257 + 10 * 40 = 2624.257; extruded: 26242.566; 70 x 10 x 40 mm.
#   Ring: on Front, a 10 x 10 square from (40,20) to (50,30) and a vertical centreline at u = 30:
#     radii 10 and 20, 10 high (Y 20 to 30, above the plate): pi * (400 - 100) * 10 = 9424.778; the
#     measure line reads it from facets (about 12 low), so it is checked to within 30.
#   STL: the plate X 0..70, Y 0..10, Z -40..0 and the ring X 10..50, Y 20..30, Z -20..20: 70 x 30 x 60;
#     enclosed 26242.566 + 9424.778 = 35667.344, checked to within 1%.

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.8.XXXXXX") || exit 1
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
            echo "  (the app did not quit: pid $PID is still running; quit it with: $REMOTE $PID quit)"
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

# The volume the measure line gives, exact ("volume 6480 mm3") or from a mesh ("about 9413 mm3").
any_volume() {
    measure | sed -n 's/ (approximate: .*)$//;s/^.* \([0-9.]*\) mm3$/\1/p'
}

# Waits until the measure line reads a volume within $2 mm3 of $1 (it says "building" first).
expect_volume_near() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        got=$(any_volume)
        [ -n "$got" ] && awk -v v="$got" -v w="$1" -v t="$2" 'BEGIN { d = v - w; if (d < 0) d = -d; exit !(d <= t) }' && return 0
        sleep 0.1
    done
    fail "the measure line is \"$(measure)\", expected a volume within $2 mm3 of $1"
}

expect_size() {
    expect "the size in the measure line" "$1" measure_size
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

within() { # within VALUE WANT PERCENT
    awk -v v="$1" -v w="$2" -v p="$3" 'BEGIN { d = v - w; if (d < 0) d = -d; exit !(v != "" && d <= w * p / 100) }'
}

# The text fields from the n-th on, joined by "|" (the properties of the selected item).
fields() {
    rc ui find role=text_field | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | awk -v from="$1" -v to="$2" '
        NR - 1 >= from && NR - 1 <= to { out = out sep $0; sep = "|" } END { print out }'
}

# In sketch mode the Size field comes first among the text fields, then Name, then the picked
# thing's fields (a dimension's Value).
SIZE_FIELD=0
VALUE_FIELD=2

# The properties panel's first line in a sketch: its state ("Fully constrained", "Under-constrained:
# 3 degrees of freedom", "Empty sketch").
sketch_state() {
    rc ui find role=static_text | awk '/ 1083,/ && (/onstrained/ || /Empty sketch/) { sub(/^[^"]*"/, ""); sub(/" 1083,.*$/, ""); print; exit }'
}

# The panel's description of what is picked ("Line 1, 60 mm", "Point 3 at (80, 50)"): the static
# text that follows the state line.
picked_text() {
    rc ui find role=static_text | awk '
        / 1083,/ && /onstrained/ { getline; if ($0 ~ / 1083,/ && $0 !~ /"Name"/) { sub(/^[^"]*"/, ""); sub(/" 1083,.*$/, ""); print }; exit }'
}

# The sketch's dimensions and relations, as the panel lists them (rows are buttons at x 1080; a
# long list runs below the panel's bottom, where its rows are offscreen).
rows() {
    rc ui find role=button | awk '/ 1080,/ || /offscreen/ { sub(/^[^"]*"/, ""); sub(/".*$/, ""); out = out sep $0; sep = ", " } END { print out }'
}

# The properties panel's line about a sketch's outlines ("1 closed outline, area 1600 mm2"); with a
# long list of relations it can be below the panel's bottom.
outlines() {
    rc ui find q='role=static_text text~=closed outline' | sed -n 's/^#[0-9a-f]* static_text "\([^"]*\)".*/\1/p' | head -n 1
}

# The note Finish Sketch puts beside the status ("Sketch 1 is fully constrained").
sketch_note() {
    demo_label sketch_status
}

view_click() {
    click $(vxy "$1" "$2")
}

shift_view_click() {
    set -- $(vxy "$1" "$2")
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$1" y="$2" shift=1 wait=1 >/dev/null || fail "shift-click"
}

# The first sketch (Top, an empty document): a point (u, v) in mm is at (5u, -5v) thousandths.
pxy() {
    awk -v u="$1" -v v="$2" 'BEGIN { printf "%.1f %.1f", u * 5, -v * 5 }'
}
plate_click() {
    view_click $(pxy "$1" "$2")
}
shift_plate_click() {
    shift_view_click $(pxy "$1" "$2")
}

# The second sketch (Front, framed around the plate; see the top).
rxy() {
    awk -v u="$1" -v v="$2" 'BEGIN { printf "%.1f %.1f", -439.2 + u * 12.527, 62.3 - v * 12.527 }'
}
ring_click() {
    view_click $(rxy "$1" "$2")
}

# The first sketch after Fit: the plate's middle (30, 20) in the middle of the view, 1 mm is 12.325
# thousandths (measured on a frame: 60 mm are 487 points of a 658-point-high view).
fxy() {
    awk -v u="$1" -v v="$2" 'BEGIN { printf "%.1f %.1f", (u - 30) * 12.325, (20 - v) * 12.325 }'
}
fit_click() {
    view_click $(fxy "$1" "$2")
}
shift_fit_click() {
    shift_view_click $(fxy "$1" "$2")
}

# Moves the pointer off the view (a frame without the cursor's cross in it).
park() {
    rc mouse k=move x=1000 y=760 wait=1 >/dev/null || fail "pointer move"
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
expect_outlines() {
    expect "the sketch" "$1" outlines
}

V_PLATE=22242.566
V_PLATE70=26242.566
V_RING=$(awk 'BEGIN { printf "%.3f", 3.141592653589793 * 300 * 10 }')
V_ALL=$(awk -v a="$V_PLATE70" -v b="$V_RING" 'BEGIN { printf "%.3f", a + b }')
SIDES="Horizontal: Line 1, Vertical: Line 2, Horizontal: Line 3, Vertical: Line 4"
FILLETS="Tangent: Line 1, Arc 1, Tangent: Arc 1, Line 2, Radius 1 = 8 mm, Corner: Point 2 on Line 1, Corner: Point 2 on Line 2, Tangent: Line 2, Arc 2, Tangent: Arc 2, Line 3, Radius 2 = 8 mm, Corner: Point 3 on Line 2, Corner: Point 3 on Line 3"
SLOT="Horizontal: Line 5, Horizontal: Line 6, Tangent: Line 5, Arc 3, Tangent: Arc 3, Line 6, Tangent: Line 6, Arc 4, Tangent: Arc 4, Line 5, Parallel: Line 5, Line 6"
DIMENSIONS="Length 1 = 40 mm, Distance Point 1 to Line 2 = 60 mm, Radius 3 = 3 mm, Distance 1 = 20 mm, Distance Point 17 to Line 4 = 20 mm, Distance Point 17 to Line 1 = 20 mm"
ROWS_FULL="$SIDES, Coincident: Point 1, Origin, $FILLETS, $SLOT, $DIMENSIONS"
ROWS_70=$(printf '%s' "$ROWS_FULL" | sed 's/Distance Point 1 to Line 2 = 60 mm/Distance Point 1 to Line 2 = 70 mm/')

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.8 demo; output in $OUT"

CHECK="1 a plate drawn with Line"
start_app "$FILE"
expect "the title" "plate.solid - Solid" title
press "Sketch Top"
expect "the object list" "Sketch 1" tree
expect_status "Line: click the corners. Return closes the outline"
expect_state "Empty sketch"
corners=0
for p in "0 0" "60 0" "60 40" "0 40"; do
    plate_click $p
    corners=$((corners + 1))
    expect_status "$corners corner$([ "$corners" -eq 1 ] || printf s). A click here places nothing: move the pointer farther from the corner, zoom in, or type a length"
done
plate_click 0 0
expect_status "Outline added: 2 horizontal, 2 vertical, 1 coincident with the origin"
expect_outlines "1 closed outline, area 2400 mm2"
expect_state "Under-constrained: 2 degrees of freedom"
expect_rows "$SIDES, Coincident: Point 1, Origin"
park
frame plate-drawn
step "1 Sketch Top, Line (0,0) (60,0) (60,40) (0,40), back to (0,0): $SIDES by themselves; 4 degrees of freedom"

CHECK="2 two corners rounded"
press Pick
plate_click 60 0
expect_status "Selected Point 2"
expect_picked "Point 2 at (60, 0)"
press "Sketch Fillet"
expect_status "Corner rounded at 8 mm. Change Value to resize it"
expect_picked "Radius 1 = 8 mm"
expect_field "$VALUE_FIELD" value 8
plate_click 60 40
expect_status "Selected Point 3"
type_field "$SIZE_FIELD" 8
press "Sketch Fillet"
expect_status "Corner rounded at 8 mm. Change Value to resize it"
expect_field "$VALUE_FIELD" value 8
expect_outlines "1 closed outline, area 2372.531 mm2"
expect_state "Under-constrained: 2 degrees of freedom"
step "2 Pick (60,0), Sketch Fillet: Radius 1 = 8 mm (a fifth of 40); Pick (60,40), Size 8, Sketch Fillet: Radius 2 = 8 mm; area 2372.531 mm2"

CHECK="3 a slot"
press Slot
expect_status "Slot: click the first centre"
plate_click 20 20
expect_status "Slot: click the other centre"
plate_click 40 20
plate_click 20 23
expect_status "Slot added: 2 horizontal, 4 tangent, 1 parallel"
expect_outlines "2 closed outlines, area 2224.257 mm2"
expect_state "Under-constrained: 6 degrees of freedom"
step "3 Slot, centres (20,20) and (40,20), then click (20,23) for a 6 mm width: tangent caps, parallel horizontal sides; area 2224.257 mm2; 6 degrees of freedom"

CHECK="4 dimensioned until fully constrained"
# The slot is 20 points wide in this framing and its relation marks cover its right cap: Fit frames
# the sketch (the plate's middle (30, 20) in the middle of the view, 1 mm = 12.325 thousandths).
press Fit
expect_status "Fit to view"
press Pick
fit_click 0 0
expect_status "Selected Point 1"
expect_picked "Point 1 at (0, 0)"
press Fix
expect_status "Point 1 is already fixed. Sketch 1 has 6 degrees of freedom left. Arc 1 still has a free centre"
fit_click 0 10
expect_picked "Line 4, 40 mm"
press Dimension
expect_status "Length 1 = 40 mm. Type its value and press Return, or Escape to keep 40. Sketch 1 has 5 degrees of freedom left. Arc 1 still has a free centre"
expect_picked "Length 1 = 40 mm"
fit_click 0 0
shift_fit_click 60 20
expect_status "2 sketch items selected"
press Dimension
expect_status "Distance Point 1 to Line 2 = 60 mm. Type its value and press Return, or Escape to keep 60. Sketch 1 has 4 degrees of freedom left. Arc 3 can still change radius"
expect_picked "Distance Point 1 to Line 2 = 60 mm"
# The right cap at 45 degrees below its middle: (40 + 2.12, 20 - 2.12).
fit_click 42.12 17.88
expect_picked "Arc 3, radius 3 mm"
press Dimension
expect_status "Radius 3 = 3 mm. Type its value and press Return, or Escape to keep 3. Sketch 1 has 3 degrees of freedom left. Arc 3 still has a free centre"
expect_picked "Radius 3 = 3 mm"
fit_click 20 20
expect_picked "Point 17 at (20, 20)"
shift_fit_click 40 20
expect_status "2 sketch items selected"
press Dimension
expect_status "Distance 1 = 20 mm. Type its value and press Return, or Escape to keep 20. Sketch 1 has 2 degrees of freedom left. Arc 3 still has a free centre"
expect_picked "Distance 1 = 20 mm"
fit_click 20 20
shift_fit_click 0 10
press Dimension
expect_status "Distance Point 17 to Line 4 = 20 mm. Type its value and press Return, or Escape to keep 20. Sketch 1 has 1 degree of freedom left. Arc 3 still has a free centre"
expect_picked "Distance Point 17 to Line 4 = 20 mm"
fit_click 20 20
shift_fit_click 10 0
press Dimension
expect_status "Distance Point 17 to Line 1 = 20 mm. Type its value and press Return, or Escape to keep 20. Sketch 1 is fully constrained"
expect_picked "Distance Point 17 to Line 1 = 20 mm"
expect_state "Fully constrained"
expect_rows "$ROWS_FULL"
expect_outlines "2 closed outlines, area 2224.257 mm2"
park
frame plate-sketch
step "4 Fix (0,0), left side 40, (0,0) to the right side 60, cap radius 3, centres 20 apart, 20 from the left and the bottom: fully constrained"

CHECK="5 extrude"
press "Finish Sketch"
expect_status "Sketch 1: 2 closed outlines. Extrude makes a body from it"
expect "the note beside the status" "Sketch 1 is fully constrained" sketch_note
press Extrude
expect_status "Created Extrude 1"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1" tree
expect_field 1 depth 10
expect "the measure line" "60 x 10 x 40 mm, volume $V_PLATE mm3" measure
press Iso
press Fit
park
frame plate-extruded
step "5 Finish Sketch, Extrude: Extrude 1, 60 x 10 x 40 mm, volume $V_PLATE mm3"

CHECK="6 the width to 70"
press "Sketch 1"
expect_state "Fully constrained"
press "Edit Sketch"
expect_status "Pick: click an outline to edit it"
press "Distance Point 1 to Line 2 = 60 mm"
expect_status "Distance Point 1 to Line 2 = 60 mm"
expect_field "$VALUE_FIELD" value 60
enter_field "$VALUE_FIELD" 70
expect_status "Distance Point 1 to Line 2 = 70 mm. Sketch 1 is fully constrained. Line 2 moved 10 mm to make room for Distance Point 1 to Line 2."
expect_rows "$ROWS_70"
expect_outlines "2 closed outlines, area 2624.257 mm2"
press "Finish Sketch"
press "Extrude 1"
expect "the measure line" "70 x 10 x 40 mm, volume $V_PLATE70 mm3" measure
park
frame plate-70
step "6 Edit Sketch, the row Distance to line 1, Value 70: the plate follows, 70 x 10 x 40 mm, $V_PLATE70 mm3 (the slot stays 20 from the left)"

CHECK="7 half a profile and a centreline"
press "Sketch Front"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, Sketch 2" tree
expect_status "Line: click the corners. Return closes the outline"
expect_state "Empty sketch"
for p in "40 20" "50 20" "50 30" "40 30" "40 20"; do
    ring_click $p
done
expect_status "Outline added: 2 horizontal, 2 vertical"
expect_outlines "1 closed outline, area 100 mm2"
press Centreline
expect_status "Centreline: click the first end"
ring_click 30 15
ring_click 30 35
expect_status "Centreline added: 1 vertical"
expect_rows "$SIDES, Vertical: Line 5"
expect_outlines "1 closed outline, area 100 mm2"
press Pick
for p in "1 40 20" "3 50 30" "5 30 15" "6 30 35"; do
    set -- $p
    ring_click "$2" "$3"
    expect_picked "Point $1 at ($2, $3)"
done
park
frame centreline
step "7 Sketch Front: a 10 x 10 square from (40,20) to (50,30) with Line, a Centreline from (30,15) to (30,35), drawn thin and grey, not filled"

CHECK="8 revolve about the centreline"
press "Finish Sketch"
expect_status "Sketch 2: 1 closed outline and 1 centreline. Extrude makes a body from it"
press Revolve
expect_status "Created Revolve 1"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, Part 2, >Revolve 1, >>Sketch 2" tree
expect "the revolve's fields (name, angle, axis)" "Revolve 1|360|Line 5" fields 0 2
expect_volume_near "$V_RING" 30
expect_size "40 x 10 x 40 mm"
press Fit
park
frame ring
step "8 Revolve: about Line 5 (the centreline), 360 degrees: a ring 40 x 10 x 40 mm, about $(any_volume) mm3 (exact $V_RING)"

CHECK="9 undo and redo"
press Undo
expect "the object list after Undo" "Part 1, >Extrude 1, >>Sketch 1, Sketch 2" tree
press Redo
expect "the object list after Redo" "Part 1, >Extrude 1, >>Sketch 1, Part 2, >Revolve 1, >>Sketch 2" tree
press "Revolve 1"
expect "the revolve's fields" "Revolve 1|360|Line 5" fields 0 2
expect_volume_near "$V_RING" 30
press "Extrude 1"
expect "the measure line" "70 x 10 x 40 mm, volume $V_PLATE70 mm3" measure
step "9 Undo: the revolve is gone; Redo: it is back about Line 5; the plate unchanged"

CHECK="10 save"
press Save
expect "the title" "plate.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
SAVED_VERSION=$(sed -n 's/^ *"version": \([0-9][0-9]*\),*$/\1/p' "$FILE" | head -n 1)
[ -n "$SAVED_VERSION" ] && [ "$SAVED_VERSION" -ge 8 ] || fail "$FILE is not a version 8 or later file (version \"$SAVED_VERSION\")"
grep -q '"revolve": {"sketch": [0-9]*, "angle": 360.0, "axis": [0-9]*}' "$FILE" || fail "$FILE has no revolve about a drawn axis"
grep -q '"type": "arc"' "$FILE" || fail "$FILE has no arcs"
cp "$FILE" "$OUT/plate-saved.solid"
step "10 save: $FILE (version $SAVED_VERSION, the revolve with its axis)"

CHECK="11 export STL"
stop_app
# The export never writes over a document (v0.7.1): an STL named like the document is refused.
answer=$("$APP" --export-stl "$FILE" "$FILE" 2>&1) && fail "exporting over the document was accepted: $answer"
cmp -s "$FILE" "$OUT/plate-saved.solid" || fail "a refused export changed the document"
answer=$("$APP" --export-stl "$STL" "$FILE" 2>&1) || fail "the export failed: $answer"
case "$answer" in
    "Exported 2 bodies, "*" triangles to $STL") ;;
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
[ "$3 $4 $5" = "70.000 30.000 60.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 70 x 30 x 60"
within "$6" "$V_ALL" 1 || fail "the STL encloses $6 mm3, expected within 1% of $V_ALL"
step "11 export: over the document refused; 2 bodies, $2 triangles, $1 bytes, $3 x $4 x $5 mm, $6 mm3 enclosed (exact $V_ALL)"

CHECK="12 reopen"
start_app "$FILE"
expect "the title" "plate.solid - Solid" title
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, Part 2, >Revolve 1, >>Sketch 2" tree
press "Extrude 1"
expect "the measure line" "70 x 10 x 40 mm, volume $V_PLATE70 mm3" measure
press "Sketch 1"
expect_state "Fully constrained"
expect_outlines "2 closed outlines, area 2624.257 mm2"
press "Edit Sketch"
expect_rows "$ROWS_70"
press "Finish Sketch"
press "Revolve 1"
expect "the revolve's fields" "Revolve 1|360|Line 5" fields 0 2
expect_volume_near "$V_RING" 30
press Fit
park
frame reopened
press Save
cmp -s "$FILE" "$OUT/plate-saved.solid" || fail "the reopened document saves differently from the first save"
step "12 reopen: the same tree, volumes, fully constrained sketch with the same dimensions, the revolve about Line 5; saved again byte for byte"

stop_app
demo_passed
