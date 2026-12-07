#!/bin/sh
# v0.10 "Sweep, loft and draft": plays the demo script of docs/ROADMAP.md on a hidden window and checks
# each step from what the app reports (status bar, the sketch's state line, the picked thing, the
# list of dimensions and relations, fields, object list, measure line): a bent handle is swept from a
# small circle along a path of a line, an arc and a line drawn with the Path tool; a funnel is lofted
# from a square to a circle 40 mm above it; a round boss is extruded with a 5 degree draft (and a
# draft that closes it is refused with the last good body kept); a dimension of the path changes
# and the handle follows; undo and redo; save; STL export; reopen.
#
#   demos/v0.10.sh [output-folder]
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
# thousandths of the view's height, u to the right and v up; clicks snap to whole millimetres. A
# new sketch in a document with a body is framed around the bodies instead (measured on frames):
#   the funnel's two sketches (Top, beside the handle): the origin 272.0 thousandths left of the
#     view's middle, 1 mm is 16.93 thousandths;
#   the boss's sketch (Top, between the funnel and the handle): the origin 76.0 thousandths right
#     of the middle, 1 mm is 8.556 thousandths.
# Every click that places geometry in those sketches is read back (the panel names the point and
# its coordinates), so a change of framing fails clearly.
#
# The numbers, worked out by hand (mm, mm2, mm3):
#   Handle: a circle of radius 2 on Right, centred on the origin, swept along a path on Front from
#     (0,0): a line to (20,0), a quarter arc of radius 10 about (20,10) to (30,10) through (26,2)
#     (6^2 + 8^2 = 10^2), a line up to (30,30). The path's first leg leaves the origin along +X, so
#     the circle (in the YZ plane) is square to it and the tube is centred on the drawn path.
#     Along 20 + 5 pi + 20 = 55.708 the exact tube encloses 4 pi * 55.708 = 700.047; the circle is
#     a 72-sided polygon (12.550 mm2), so about 699.16; the engine reports 699.284 (its bend is
#     mitred ring by ring), checked to within 1 (the measure line gives whole mm3 for meshes).
#     Bounds: X 0..32, Y -2..30, Z -2..2: 32 x 32 x 4.
#   The path's relations by themselves: the first leg horizontal, the last vertical, the arc
#     tangent at both ends (4). Its points (start, two joints, the end, the arc's centre: 10
#     coordinates) less those 4 and the arc's own rule (1): 5 degrees of freedom; Fix on the joint
#     (30,10) (2) and the last leg's length 20 (1) leave 2.
#   Path dimension 20 -> 30: the joint (30,10) is fixed, so the last leg grows up to (30,40): along
#     65.708, about 824.66 for the polygon; the engine reports 824.788. Bounds 32 x 42 x 4.
#   Funnel: a 20 x 20 square on Top and a circle of radius 4 on Top 40 above it (Position Y 40),
#     both moved to X -40. Loft matches the two outlines at equal fractions of their perimeters
#     from the point straight right of each middle, so the square's corners meet the circle at 45
#     degrees, and joins them by straight lines: the side is that ruled surface. Its volume is
#     h / 3 (A + M + B), with A = 400, B = 16 pi and M = 144.051 the mixed area of the matched
#     outlines: 7924.215 for a true circle, 7922.145 for its 72-sided polygon (checked to within 1).
#     Bounds X -50..-30, Y 0..40, Z -10..10: 20 x 40 x 20.
#   Boss: a circle of radius 10 on Top at X 60, extruded 20 up with a draft of 5 degrees: the top's
#     radius is 10 - 20 tan 5 = 8.250; a frustum of 20 pi / 3 (100 + 82.502 + 68.066) = 5247.895,
#     checked against the exact body (within 2).
#     Draft 45 would close the outline after 10 mm: refused, the body kept as it was.
#   STL: X -50..70, Y -2..40, Z -10..10: 120 x 42 x 20; enclosed 824.788 + 7922.145 + 5247.895 =
#     13994.828, checked to within 1%.

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.10.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
FILE="$OUT/parts.solid"
STL="$OUT/parts.stl"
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
# Since v0.33.12 a body built from triangles is written to the digits its facets bear out, with
# their shortfall added back: the handle to the mm3 (within 2 of the engine's facets), the longer
# handle to the ten mm3 and the funnel's loft to the hundred mm3, so those are the steps compared.
# The boss is exact.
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

# The note Finish Sketch puts beside the status ("Sketch 1 is fully constrained").
sketch_note() {
    rc ui find role=static_text | awk '/,789 / && !/ 11,789 / && !/Drag: orbit/ { sub(/^[^"]*"/, ""); sub(/" [0-9][0-9]*,789 .*$/, ""); print; exit }'
}

view_click() {
    click $(vxy "$1" "$2")
}

shift_view_click() {
    set -- $(vxy "$1" "$2")
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$1" y="$2" shift=1 wait=1 >/dev/null || fail "shift-click"
}

# The panel's line about a sketch's outlines ("1 closed outline, area 400 mm2"; not the status
# "Added closed outline" of the Circle tool).
outlines() {
    rc ui find q='role=static_text text~=closed outline' | sed -n 's/^#[0-9a-f]* static_text "\([^"]*\)".*/\1/p' | grep ' area ' | head -n 1
}

# Clicks a list row by its name with Shift held (adds it to the selection, after the others). A
# pause first: two clicks on the same row within the double-click time would edit the sketch.
shift_click_row() {
    sleep 0.6
    bounds=$(rc ui find q="role=button name=\"$1\"" | sed -n 's/^#[0-9a-f]* button "[^"]*" [a-z,]* \([0-9.]*\),\([0-9.]*\) \([0-9.]*\)x\([0-9.]*\).*/\1 \2 \3 \4/p' | head -n 1)
    [ -n "$bounds" ] || fail "no row named \"$1\""
    set -- $bounds
    x=$(awk -v a="$1" -v b="$3" 'BEGIN { printf "%d", a + b / 2 }')
    y=$(awk -v a="$2" -v b="$4" 'BEGIN { printf "%d", a + b / 2 }')
    rc mouse k=move x="$x" y="$y" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$x" y="$y" shift=1 wait=1 >/dev/null || fail "shift-click"
}

# The first two sketches (an empty document): a point (u, v) in mm is at (5u, -5v) thousandths.
pxy() {
    awk -v u="$1" -v v="$2" 'BEGIN { printf "%.1f %.1f", u * 5, -v * 5 }'
}
plain_click() {
    view_click $(pxy "$1" "$2")
}

# The funnel's sketches (Top, framed around the handle; see the top).
txy() {
    awk -v u="$1" -v v="$2" 'BEGIN { printf "%.1f %.1f", -272.0 + u * 16.93, -v * 16.93 }'
}
funnel_click() {
    view_click $(txy "$1" "$2")
}

# The boss's sketch (Top, framed around the handle and the funnel; see the top).
bxy() {
    awk -v u="$1" -v v="$2" 'BEGIN { printf "%.1f %.1f", 76.0 + u * 8.556, -v * 8.556 }'
}
boss_click() {
    view_click $(bxy "$1" "$2")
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


V_HANDLE=699.284
V_HANDLE30=824.788
V_FUNNEL=7922.145
V_BOSS=5247.895
if [ "${SOLID_ENGINE:-}" = mesh ]; then V_BOSS=5240.312; fi
V_ALL=$(awk -v a="$V_HANDLE30" -v b="$V_FUNNEL" -v c="$V_BOSS" 'BEGIN { printf "%.3f", a + b + c }')
PATH_ROWS="Horizontal: Line 1, Vertical: Line 2, Tangent: Line 1, Arc 1, Tangent: Arc 1, Line 2, Coincident: Point 1, Origin"
PATH_DIMS="Fix: Point 3, Length 1 = 20 mm"
TREE_ALL="Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2, Part 2, >Loft 1, >>Sketch 3, >>Sketch 4, Part 3, >Extrude 1, >>Sketch 5"
DRAFT_FAILED="This draft closes or crosses an outline before the full height. Use a smaller angle or height."

# The properties panel's note when a body could not be built.
build_note() {
    rc ui find q='role=static_text text~=closes or crosses' | awk '/ 1083,/ { sub(/^[^"]*"/, ""); sub(/" 1083,.*$/, ""); print; exit }'
}

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.10 demo; output in $OUT"

CHECK="1 the handle's profile"
start_app "$FILE"
expect "the title" "parts.solid - Solid" title
press "Sketch Right"
expect "the object list" "Sketch 1" tree
press Circle
expect_status "Circle: click the centre"
plain_click 0 0
type_field "$SIZE_FIELD" 4
key ReturnKey
expect_outlines "1 closed outline, area 12.566 mm2"
press Pick
plain_click 0 0
expect_picked "Point 1 at (0, 0)"
press "Finish Sketch"
expect_status "Sketch 1: 1 closed outline. Extrude makes a body from it"
step "1 Sketch Right, Circle at (0,0), Size 4: a circle of radius 2, 12.566 mm2"

CHECK="2 the path"
press "Sketch Front"
expect "the object list" "Sketch 1, Sketch 2" tree
press Path
expect_status "Path: click the corners. Return finishes the path"
plain_click 0 0
expect_status "Segment 0 mm, 1 corner"
plain_click 20 0
expect_status "Segment 0 mm, 2 corners"
key KeyA
expect_status "Arc: click the end"
plain_click 30 10
expect_status "Arc: click a point on the arc"
plain_click 26 2
expect_status "Segment 8.944 mm at -116.565 degrees, 3 corners"
plain_click 30 30
expect_status "Segment 0 mm, 4 corners"
frame path-drawn
key ReturnKey
expect_status "Path added: 1 horizontal, 1 vertical, 2 tangent, 1 coincident with the origin"
expect_rows "$PATH_ROWS"
expect_state "Under-constrained: 3 degrees of freedom. The outline is open at 2 points"
expect_outlines "0 closed outlines, area 0 mm2"
press Pick
plain_click 30 10
expect_picked "Point 3 at (30, 10)"
press Fix
expect_status "Fix added. Sketch 2 has 1 degree of freedom left. Point 4 can still move"
plain_click 30 20
expect_picked "Line 2, 20 mm"
press Dimension
expect_status "Dimension added. Sketch 2 is fully constrained"
expect_rows "$PATH_ROWS, $PATH_DIMS"
press "Finish Sketch"
expect_status "Sketch 2: 1 path, no closed outline"
step "2 Sketch Front, Path (0,0) (20,0), A, arc to (30,10) through (26,2), (30,30), Return: horizontal, vertical, tangent by themselves; Fix the joint, the last leg 20"

CHECK="3 sweep"
press "Sketch 1"
press Sweep
expect_status "Sweep needs a profile sketch and a path sketch: Shift-click them in the list"
expect "the object list" "Sketch 1, Sketch 2" tree
shift_click_row "Sketch 2"
expect_status "Selected 2 objects: Sketch 1, Sketch 2"
press Sweep
expect_status "Sweep 1: Sketch 1 along Sketch 2"
expect "the object list" "Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2" tree
expect "the sweep's name" "Sweep 1" field 0
expect_volume_near "$V_HANDLE" 2
expect_size "about 32 x 32 x 4 mm"
HANDLE=$(any_volume)
press Iso
press Fit
press Select
view_click 0 -480
expect_status "Nothing selected"
park
frame handle
step "3 Sweep with Sketch 1 alone refused; Sketch 1, Shift Sketch 2, Sweep: Sweep 1, 32 x 32 x 4 mm, about $HANDLE mm3 (engine $V_HANDLE)"

CHECK="4 the funnel's sections"
press "Sketch Top"
expect "the object list" "Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2, Sketch 3" tree
press Rectangle
funnel_click -10 -10
type_field "$SIZE_FIELD" "20 20"
key ReturnKey
expect_status "Outline added: 2 horizontal, 2 vertical"
expect_outlines "1 closed outline, area 400 mm2"
press Pick
funnel_click -10 -10
expect_picked "Point 1 at (-10, -10)"
funnel_click 10 10
expect_picked "Point 3 at (10, 10)"
press "Finish Sketch"
expect_status "Sketch 3: 1 closed outline. Extrude makes a body from it"
enter_field 1 -40
expect "the square's place (name, X, Y, Z)" "Sketch 3|-40|0|0" fields 0 3
press "Sketch Top"
expect "the object list" "Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2, Sketch 3, Sketch 4" tree
press Circle
funnel_click 0 0
type_field "$SIZE_FIELD" 8
key ReturnKey
expect_outlines "1 closed outline, area 50.265 mm2"
press Pick
funnel_click 0 0
expect_picked "Point 1 at (0, 0)"
press "Finish Sketch"
enter_field 1 -40
enter_field 2 40
expect "the circle's place (name, X, Y, Z)" "Sketch 4|-40|40|0" fields 0 3
step "4 Sketch Top, a 20 x 20 square about the origin, moved to X -40; Sketch Top, a circle of radius 4, moved to X -40 and 40 up"

CHECK="5 loft"
press "Sketch 4"
shift_click_row "Sketch 3"
expect_status "Selected 2 objects: Sketch 4, Sketch 3"
press Loft
expect_status "Loft 1: 2 sections: Sketch 3, Sketch 4"
expect "the object list" "Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2, Part 2, >Loft 1, >>Sketch 3, >>Sketch 4" tree
expect_volume_near "$V_FUNNEL" 100
expect_size "about 20 x 40 x 20 mm"
FUNNEL=$(any_volume)
press Fit
press Select
view_click 0 -480
park
frame funnel
step "5 Sketch 4, Shift Sketch 3 (out of order), Loft: Loft 1 from Sketch 3 to Sketch 4, 20 x 40 x 20 mm, about $FUNNEL mm3 (ruled $V_FUNNEL)"

CHECK="6 the boss"
press "Sketch Top"
expect "the object list" "Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2, Part 2, >Loft 1, >>Sketch 3, >>Sketch 4, Sketch 5" tree
press Circle
boss_click 0 0
type_field "$SIZE_FIELD" 20
key ReturnKey
expect_outlines "1 closed outline, area 314.159 mm2"
press Pick
boss_click 0 0
expect_picked "Point 1 at (0, 0)"
press "Finish Sketch"
enter_field 1 60
expect "the boss sketch's place (name, X, Y, Z)" "Sketch 5|60|0|0" fields 0 3
press Extrude
expect_status "Created Extrude 1"
expect "the object list" "$TREE_ALL" tree
enter_field 1 20
expect "the measure line" "20 x 20 x 20 mm, volume 6283.185 mm3" measure
expect "the extrusion's fields (name, depth, draft)" "Extrude 1|20|0" fields 0 2
enter_field 2 5
expect_status "Draft 5 degrees"
expect_volume_near "$V_BOSS" 2
expect_size "20 x 20 x 20 mm"
press Select
view_click 0 -480
park
frame boss
press "Extrude 1"
BOSS=$(any_volume)
step "6 Sketch Top, Circle Size 20 at X 60, Extrude, Depth 20, Draft 5: 20 x 20 x 20 mm, about $BOSS mm3 (engine $V_BOSS, a true frustum 5247.895)"

CHECK="7 a draft that closes the outline"
enter_field 2 45
# status1 (N-137): the part's sentence is made from the tree's marks, in the health's words.
expect_status "Draft 45 degrees. Extrude 1 failed. ${DRAFT_FAILED%.}"
expect "the object list" "Part 1, >Sweep 1, >>Sketch 1, >>Sketch 2, Part 2, >Loft 1, >>Sketch 3, >>Sketch 4, Part 3, >Extrude 1 (failed), >>Sketch 5" tree
expect "the panel's note" "$DRAFT_FAILED" build_note
park
frame draft-failed
press Undo
expect "the object list after Undo" "$TREE_ALL" tree
expect "the extrusion's fields" "Extrude 1|20|5" fields 0 2
expect_volume_near "$V_BOSS" 2
step "7 Draft 45: \"failed\" with its reason, the row marked (failed), the last good body kept; Undo: Draft 5 again"

CHECK="8 the path changed"
press "Sketch 2"
expect_state "Fully constrained. The outline is open at 2 points"
press "Edit Sketch"
expect_status "Pick: click an outline to edit it"
press "Length 1 = 20 mm"
expect_field "$VALUE_FIELD" value 20
enter_field "$VALUE_FIELD" 30
expect_status "Length 1 = 30 mm. Sketch 2 is fully constrained"
expect_rows "$PATH_ROWS, Fix: Point 3, Length 1 = 30 mm"
press "Finish Sketch"
expect_status "Sketch 2: 1 path, no closed outline"
press "Sweep 1"
expect_volume_near "$V_HANDLE30" 10
expect_size "about 32 x 42 x 4 mm"
press Fit
press Select
view_click 0 -480
park
frame all-three
press "Sweep 1"
step "8 Edit Sketch 2, Length 1 to 30: the handle follows, 32 x 42 x 4 mm, about $(any_volume) mm3 (engine $V_HANDLE30)"

CHECK="9 undo and redo"
press Undo
press "Sweep 1"
expect_volume_near "$V_HANDLE" 2
expect_size "about 32 x 32 x 4 mm"
press Redo
press "Sweep 1"
expect_volume_near "$V_HANDLE30" 10
expect_size "about 32 x 42 x 4 mm"
expect "the object list" "$TREE_ALL" tree
press "Loft 1"
expect_volume_near "$V_FUNNEL" 100
press "Extrude 1"
expect "the extrusion's fields" "Extrude 1|20|5" fields 0 2
expect_volume_near "$V_BOSS" 2
step "9 Undo: the last leg back to 20 and the handle with it; Redo: 30 again; the funnel and the boss unchanged"

CHECK="10 save"
press Save
expect "the title" "parts.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
SAVED_VERSION=$(sed -n 's/^ *"version": \([0-9][0-9]*\),*$/\1/p' "$FILE" | head -n 1)
[ "$SAVED_VERSION" = 26 ] || fail "$FILE did not save the sketch origin relation in version 26 (version \"$SAVED_VERSION\")"
grep -q '"sweep": {"profile": [0-9]*, "path": [0-9]*}' "$FILE" || fail "$FILE has no sweep"
grep -q '"loft": {"sections": \[[0-9]*, [0-9]*\]}' "$FILE" || fail "$FILE has no loft of two sections"
grep -q '"extrude": {"sketch": [0-9]*, "height": 20.0, "both": false, "draft": 5.0}' "$FILE" || fail "$FILE has no extrusion with a draft of 5"
cp "$FILE" "$OUT/parts-saved.solid"
step "10 save: $FILE (version $SAVED_VERSION: the sweep, the loft, the draft)"

CHECK="11 export STL"
stop_app
answer=$("$APP" --export-stl "$STL" "$FILE" 2>&1) || fail "the export failed: $answer"
case "$answer" in
    "Exported 3 bodies, "*" triangles to $STL") ;;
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
[ "$3 $4 $5" = "120.000 42.000 20.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 120 x 42 x 20"
within "$6" "$V_ALL" 1 || fail "the STL encloses $6 mm3, expected within 1% of $V_ALL"
step "11 export: 3 bodies, $2 triangles, $1 bytes, $3 x $4 x $5 mm, $6 mm3 enclosed (engine $V_ALL)"

CHECK="12 reopen"
start_app "$FILE"
expect "the title" "parts.solid - Solid" title
expect "the object list" "$TREE_ALL" tree
press "Sweep 1"
expect_volume_near "$V_HANDLE30" 10
expect_size "about 32 x 42 x 4 mm"
press "Loft 1"
expect_volume_near "$V_FUNNEL" 100
expect_size "about 20 x 40 x 20 mm"
press "Extrude 1"
expect "the extrusion's fields" "Extrude 1|20|5" fields 0 2
expect_volume_near "$V_BOSS" 2
press "Sketch 2"
expect_state "Fully constrained. The outline is open at 2 points"
press "Edit Sketch"
expect_rows "$PATH_ROWS, Fix: Point 3, Length 1 = 30 mm"
press "Finish Sketch"
press Iso
press Fit
press Select
view_click 0 -480
park
frame reopened
press Save
cmp -s "$FILE" "$OUT/parts-saved.solid" || fail "the reopened document saves differently from the first save"
step "12 reopen: the same tree, volumes, draft and path dimension; saved again byte for byte"

stop_app
demo_passed
