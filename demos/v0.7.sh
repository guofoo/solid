#!/bin/sh
# v0.7 "Patterns and mirror": plays the demo script of docs/ROADMAP.md on a hidden window and checks
# each step from what the app reports (status bar, object list, fields, measure line): half a
# bracket sketched on the Front plane is mirrored into a whole one (Keep Original off and on again)
# and moved aside; a plate gets a row of four holes from one cylinder (Linear Pattern, then Cut);
# the pattern's count goes from 4 to 5 and the plate rebuilds; a flange gets six bolt holes from one
# cylinder (Circular Pattern, then Cut); undo and redo; save; STL export; reopen.
#
#   demos/v0.7.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# and python3 (to read the binary STL). The output folder (default: a fresh temporary one) receives
# the saved document, the STL, the app's logs and a frame per step. Exits non-zero at the first
# failed check; always quits the app it started. The STL is written by the command line
# (`solid --export-stl`): the Export STL button raises a native dialog, which a script must not.
#
# Buttons, list rows and fields are found through the ui tree. Only the clicks that draw the
# bracket's outline are positions in the view. The bracket comes first for that reason: a new
# sketch on an empty document shows the plane 200 mm high around its origin in the middle of the
# view (1 mm is 5 thousandths of the view's height, u to the right and v up, clicks snap to whole
# millimetres); with bodies in the document the sketch is framed around them instead.
#
# The numbers, worked out by hand (mm, mm2, mm3):
#   Half bracket on Front: (0,0) (30,0) (30,30) (24,30) (24,6) (0,6), a base 30 x 6 and an upright
#     6 x 24 at its outer end: 180 + 144 = 324 mm2; extruded 20: 6480.
#   Mirror across the Right plane (x = 0), keeping the original: a U, 60 x 30 x 20, 12960 (the halves
#     meet on the plane: no overlap). Without the original: 30 x 30 x 20, 6480 again.
#   Plate: a box 100 x 10 x 40 (40000), the cutter a cylinder of radius 4, 20 high, at X -40.
#     Linear Pattern starts with 3 along X, 18 apart (the cutter's 8 mm width + 10); 3 copies span
#     8 + 2 x 18 = 44 in X. Spacing 20 and count 4: 8 + 3 x 20 = 68, holes at X -40 -20 0 20.
#     One hole: pi * 4^2 * 10 = 502.655. Four: 40000 - 2010.619 = 37989.381.
#     Count 5 (a hole at X 40 too): 40000 - 2513.274 = 37486.726.
#   Flange: a cylinder of radius 40, 10 high: pi * 1600 * 10 = 50265.482. The cutter: radius 3, 20
#     high, at X 28. choose Y for 6 about Y through the origin over 360 degrees:
#     copies at 0, 60, ... 300 degrees on a circle of 28; X from -31 to 31 (62), Z from
#     -(28 sin 60 + 3) to 28 sin 60 + 3 (54.497). One hole: pi * 9 * 10 = 282.743; six: 1696.460;
#     the flange: 48569.022.
#   Together: 12960 + 37486.726 + 48569.022 = 99015.748.
# The mirror's volume is exact (flat faces); the plate's holes are checked to within 20 mm3 and the
# flange to within 150 mm3 (its rim and holes are facets: about 60 low), so one hole more or less
# (283 or 503 mm3) always shows.

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.7.XXXXXX") || exit 1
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

# The volume the measure line gives, exact ("volume 6480 mm3") or from a mesh ("about 37992 mm3").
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

# The text fields from the n-th on, joined by "|" (the properties of the selected item).
fields() {
    rc ui find role=text_field | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | awk -v from="$1" -v to="$2" '
        NR - 1 >= from && NR - 1 <= to { out = out sep $0; sep = "|" } END { print out }'
}

toggle() {
    answer=$(rc ui act q="role=check_box name=\"$1\"" toggle wait=1 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "toggling \"$1\": $answer" ;;
    esac
}

checked() {
    rc ui find q="role=check_box name=\"$1\"" | sed -n 's/^#[0-9a-f]* check_box "[^"]*" \([a-z]*\) .*/\1/p' | head -n 1
}

# Makes a primitive with the toolbar and types its sizes and position: add KIND SIZE... X Y Z.
# A box has three sizes (fields 1-3, position 4-6), a cylinder two (fields 1-2, position 3-5).
add() {
    kind=$1
    shift
    press "$kind"
    i=1
    for v in "$@"; do
        enter_field "$i" "$v"
        expect_field "$i" "$kind field $i" "$v"
        i=$((i + 1))
    done
}

V_HALF=6480
V_BRACKET=12960
V_PLATE4=$(awk 'BEGIN { printf "%.3f", 40000 - 4 * 3.141592653589793 * 16 * 10 }')
V_PLATE5=$(awk 'BEGIN { printf "%.3f", 40000 - 5 * 3.141592653589793 * 16 * 10 }')
V_FLANGE=$(awk 'BEGIN { pi = 3.141592653589793; printf "%.3f", pi * 1600 * 10 - 6 * pi * 9 * 10 }')
V_ALL=$(awk -v a="$V_BRACKET" -v b="$V_PLATE5" -v c="$V_FLANGE" 'BEGIN { printf "%.3f", a + b + c }')
BRACKET="Part 1, >Extrude 1, >>Sketch 1, >Mirror 1"
PLATE="Part 2, >Box 1, >Cut 1, >>Cylinder 1, >>Linear Pattern 1"
FLANGE="Part 3, >Cylinder 2, >Cut 2, >>Cylinder 3, >>Circular Pattern 1"

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.7 demo; output in $OUT"

CHECK="1 half a bracket"
start_app "$FILE"
expect "the title" "parts.solid - Solid" title
press "Sketch Front"
expect_status "Line: click the corners. Return closes the outline"
corners=0
for p in "0 0" "150 0" "150 -150" "120 -150" "120 -30" "0 -30"; do
    set -- $p
    view_click "$1" "$2"
    corners=$((corners + 1))
    expect_status "$corners corner$([ "$corners" -eq 1 ] || printf s). A click here places nothing: move the pointer farther from the corner, zoom in, or type a length"
done
view_click 0 0
expect_status "Outline added: 3 horizontal, 3 vertical, 1 coincident with the origin"
expect "the sketch" "1 closed outline, area 324 mm2" outlines
press "Finish Sketch"
press Extrude
expect_status "Created Extrude 1"
enter_field 1 20
expect_field 1 depth 20
expect "the measure line" "30 x 30 x 20 mm, volume $V_HALF mm3" measure
frame half-bracket
step "1 Sketch Front, an L of 324 mm2 (a base and an upright at its end), Extrude 20: 30 x 30 x 20 mm, $V_HALF mm3"

CHECK="2 mirrored into a whole one"
press Mirror
expect_status "Pick a flat face or a reference plane, or choose Front, Top or Right for Mirror"
press "Right plane"
expect_status "Mirror 1: Extrude 1 across the world Right plane (YZ), offset 0 mm, keeping the original"
expect "the object list" "$BRACKET" tree
expect "the mirror's fields (name, plane, offset)" "Mirror 1|Right|0" fields 0 2
expect "Keep Original" on checked "Keep Original"
expect "the measure line" "60 x 30 x 20 mm, volume $V_BRACKET mm3" measure
frame bracket
toggle "Keep Original"
expect_status "Only the mirrored body"
expect "the measure line" "30 x 30 x 20 mm, volume $V_HALF mm3" measure
toggle "Keep Original"
expect_status "Keep the original body"
expect "the measure line" "60 x 30 x 20 mm, volume $V_BRACKET mm3" measure
enter_field 1 Q
expect_status "Plane must be Front, Top or Right"
expect_field 1 plane Right
# Out of the way of the plate and the flange: the mirror plane moves with the feature.
enter_field 5 100
expect_field 5 "position Z" 100
expect "the measure line" "60 x 30 x 20 mm, volume $V_BRACKET mm3" measure
step "2 Mirror: Right plane, offset 0, Keep Original: 60 x 30 x 20 mm, $V_BRACKET mm3; Keep Original off: $V_HALF, on again; plane Q refused; moved to Z 100"

CHECK="3 a plate with a row of four holes"
add Box 100 10 40 0 5 -100
expect "the measure line" "100 x 10 x 40 mm, volume 40000 mm3" measure
add Cylinder 4 20 -40 5 -100
press "Linear Pattern"
expect_status "Linear Pattern 1: 3 of Cylinder 1 along X, 18 mm apart"
expect "the object list" "$BRACKET, Part 2, >Box 1, Part 3, >Cylinder 1, >Linear Pattern 1" tree
expect "the pattern's fields (name, axis, spacing, count)" "Linear Pattern 1|X|18|3" fields 0 3
expect_size "44 x 20 x 8 mm"
enter_field 2 20
expect_status "Spacing 20 mm"
enter_field 3 4
expect_status "Count 4"
expect_size "68 x 20 x 8 mm"
enter_field 3 1
expect_status "Count must be a whole number from 2 to 200"
expect_field 3 count 4
enter_field 2 0
expect_status "Spacing must be a finite, nonzero number"
expect_field 2 spacing 20
press "Box 1"
shift_click_row "Linear Pattern 1"
expect_status "Selected 2 objects: Box 1, Linear Pattern 1"
press Cut
expect_status "Cut 1: Box 1 minus 1 body"
expect "the object list" "$BRACKET, $PLATE" tree
expect_size "100 x 10 x 40 mm"
expect_volume_near "$V_PLATE4" 20
frame plate-4
step "3 Linear Pattern of Cylinder 1 (X, 18, 3), Spacing 20, Count 4 (Count 1 and Spacing 0 refused); Box 1 then Pattern 1, Cut: about $(any_volume) mm3 (exact $V_PLATE4)"

CHECK="4 the count from 4 to 5"
press "Linear Pattern 1"
expect "the position heading" "Linear Pattern 1 position in Part 2 (mm)" heading
enter_field 3 5
expect_status "Count 5"
expect_size "88 x 20 x 8 mm"
press "Cut 1"
expect_volume_near "$V_PLATE5" 20
frame plate-5
step "4 Pattern 1 (inside Cut 1), Count 5: the plate rebuilds with five holes, about $(any_volume) mm3 (exact $V_PLATE5)"

CHECK="5 a flange with six bolt holes"
add Cylinder 40 10 0 5 0
add Cylinder 3 20 28 5 0
press "Circular Pattern"
# A press made before the part is measured waits for it (holes6): the axis question
# opens when the command runs. Answer it once it is on screen.
answer_y_axis() {
    rc ui act q="role=button name=\"Y axis\"" press wait=1 2>&1 | grep -q '^handled:'
}
retry answer_y_axis || fail "the axis question (Y axis) did not open"
expect_status "Circular Pattern 1: 6 of Cylinder 3 about Y through the world origin, over 360 degrees"
expect "the object list" "$BRACKET, $PLATE, Part 3, >Cylinder 2, Part 4, >Cylinder 3, >Circular Pattern 1" tree
expect "the pattern's fields (name, axis, centre X Y Z, angle, count)" "Circular Pattern 1|Y|0|0|0|360|6" fields 0 6
expect_size "62 x 20 x 54.497 mm"
frame circular-pattern
enter_field 5 400
expect_status "Angle must be greater than zero and at most 360 degrees"
expect_field 5 angle 360
press "Cylinder 2"
shift_click_row "Circular Pattern 1"
expect_status "Selected 2 objects: Cylinder 2, Circular Pattern 1"
press Cut
expect_status "Cut 2: Cylinder 2 minus 1 body"
expect "the object list" "$BRACKET, $PLATE, $FLANGE" tree
expect_size "80 x 10 x 80 mm"
expect_volume_near "$V_FLANGE" 150
press Fit
frame flange
step "5 Circular Pattern of Cylinder 3 (Y, centre 0 0 0, 360, 6; Angle 400 refused); Cylinder 2 then Pattern 2, Cut: about $(any_volume) mm3 (exact $V_FLANGE)"

CHECK="6 undo and redo"
press Undo
expect "the object list after Undo" "$BRACKET, $PLATE, Part 3, >Cylinder 2, Part 4, >Cylinder 3, >Circular Pattern 1" tree
press Undo
expect "the object list after two Undos" "$BRACKET, $PLATE, Part 3, >Cylinder 2, Part 4, >Cylinder 3" tree
press Redo
press Redo
expect "the object list after two Redos" "$BRACKET, $PLATE, $FLANGE" tree
press "Cut 2"
expect_volume_near "$V_FLANGE" 150
press "Cut 1"
expect_volume_near "$V_PLATE5" 20
press "Mirror 1"
expect "the measure line" "60 x 30 x 20 mm, volume $V_BRACKET mm3" measure
step "6 Undo twice (Cut 2, then Pattern 2 gone), Redo twice: the flange, plate and bracket as before"

CHECK="7 save"
press Save
expect "the title" "parts.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
SAVED_VERSION=$(sed -n 's/^ *"version": \([0-9][0-9]*\),*$/\1/p' "$FILE" | head -n 1)
[ -n "$SAVED_VERSION" ] && [ "$SAVED_VERSION" -ge 6 ] || fail "$FILE is not a version 6 or later file (version \"$SAVED_VERSION\")"
grep -q '"pattern": {"source": [0-9]*, "type": "linear", "axis": "x", "spacing": 20.0, "count": 5}' "$FILE" || fail "$FILE has no linear pattern of 5"
grep -q '"type": "circular"' "$FILE" || fail "$FILE has no circular pattern"
grep -q '"mirror": {"source": [0-9]*, "plane": "yz", "offset": 0.0, "keep": true}' "$FILE" || fail "$FILE has no mirror"
cp "$FILE" "$OUT/parts-saved.solid"
step "7 save: $FILE (version $SAVED_VERSION, with the two patterns and the mirror)"

CHECK="8 export STL"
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
# X: the plate's 100 (the flange is 80, the bracket 60). Y: the bracket's 30. Z: the plate's far
# side at -120 to the bracket's at 100 + 20 (it is extruded towards +Z from the Front plane).
[ "$3 $4 $5" = "100.000 30.000 240.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 100 x 30 x 240"
awk -v v="$6" -v w="$V_ALL" 'BEGIN { d = v - w; if (d < 0) d = -d; exit !(d <= 200) }' || fail "the STL encloses $6 mm3, expected within 200 mm3 of $V_ALL"
step "8 export: 3 bodies, $2 triangles, $1 bytes, $3 x $4 x $5 mm, $6 mm3 enclosed (exact $V_ALL)"

CHECK="9 reopen"
start_app "$FILE"
expect "the title" "parts.solid - Solid" title
expect "the object list" "$BRACKET, $PLATE, $FLANGE" tree
press "Mirror 1"
expect "the mirror's fields (name, plane, offset)" "Mirror 1|Right|0" fields 0 2
expect "Keep Original" on checked "Keep Original"
expect "the measure line" "60 x 30 x 20 mm, volume $V_BRACKET mm3" measure
press "Cut 1"
expect_volume_near "$V_PLATE5" 20
press "Linear Pattern 1"
expect "the pattern's fields" "Linear Pattern 1|X|20|5" fields 0 3
press "Cut 2"
expect_volume_near "$V_FLANGE" 150
press "Circular Pattern 1"
expect "the pattern's fields" "Circular Pattern 1|Y|0|0|0|360|6" fields 0 6
press Fit
frame reopened
press Save
cmp -s "$FILE" "$OUT/parts-saved.solid" || fail "the reopened document saves differently from the first save"
step "9 reopen: the same tree, volumes and pattern and mirror fields; saved again byte for byte"

stop_app
demo_passed
