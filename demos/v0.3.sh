#!/bin/sh
# v0.3 "Sketch and extrude": plays the demo script of docs/ROADMAP.md on a hidden window and checks
# each step from the app's semantic tree: an L sketched on the Top plane with the Line tool,
# extruded; a circle sketched on Top and cut through it; the L widened by editing its sketch;
# undo and redo; save; STL export; reopen.
#
#   demos/v0.3.sh [output-folder]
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
# With the extruded L present, Sketch Top frames the L instead: its origin is at (-355, 236) and
# 10 mm is 118 thousandths. The circle's centre is read back by Pick, so a change of that framing
# fails clearly.

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.3.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
FILE="$OUT/bracket.solid"
STL="$OUT/bracket.stl"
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

# In sketch mode the Size field comes first among the text fields: the panel's fields follow it.
SIZE_FIELD=0

V_L60=16000
V_CUT60=$(awk 'BEGIN { printf "%.3f", 16000 - 3.141592653589793 * 16 * 10 }')
V_CUT80=$(awk 'BEGIN { printf "%.3f", 20000 - 3.141592653589793 * 16 * 10 }')

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.3 demo; output in $OUT"

CHECK="1 sketch an L on Top"
start_app "$FILE"
expect "the title" "bracket.solid - Solid" title
press "Sketch Top"
expect "the object list" "Sketch 1" tree
expect_status "Line: click the corners. Return closes the outline"
# The L: 60 along u, 40 along v, legs 20 thick. Corners (0,0) (60,0) (60,20) (20,20) (20,40) (0,40).
# (The helpers use n; this counter has its own name.)
corners=0
for p in "0 0" "300 0" "300 -100" "100 -100" "100 -200" "0 -200"; do
    set -- $p
    view_click "$1" "$2"
    corners=$((corners + 1))
    expect_status "$corners corner$([ "$corners" -eq 1 ] || printf s). A click here places nothing: move the pointer farther from the corner, zoom in, or type a length"
done
view_click 0 0
expect_status "Outline added: 3 horizontal, 3 vertical, 1 coincident with the origin"
expect "the sketch" "1 closed outline, area 1600 mm2" outlines
frame l-drawn
press "Finish Sketch"
expect_status "Sketch 1: 1 closed outline. Extrude makes a body from it"
step "1 Sketch Top, six Line clicks and a click on the first corner: an L of 1600 mm2"

CHECK="2 extrude"
press Extrude
expect_status "Created Extrude 1"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1" tree
expect_field 1 depth 10
expect "the measure line" "60 x 10 x 40 mm, volume 16000 mm3" measure
frame extruded
step "2 Extrude: Extrude 1, 10 mm high, 60 x 10 x 40 mm, volume 16000 mm3"

CHECK="3 sketch a circle"
press "Sketch Top"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, Sketch 2" tree
press Circle
expect_status "Circle: click the centre"
view_click -236.4 117.5
type_field "$SIZE_FIELD" 8
key ReturnKey
expect_status "Added closed outline"
expect "the sketch" "1 closed outline, area 50.265 mm2" outlines
press Pick
view_click -189.1 117.5
expect_status "Selected Circle 1. Press Delete to remove it"
expect_field 2 "centre u" 10
expect_field 3 "centre v" 10
expect_field 4 diameter 8
frame circle
press "Finish Sketch"
expect_status "Sketch 2: 1 closed outline. Extrude makes a body from it"
step "3 Sketch Top, Circle: a click at (10, 10) and Size 8"

CHECK="4 extrude cut"
press "Extrude 1"
shift_click_row "Sketch 2"
press "Extrude Cut"
expect_status "Cut 1 is Blind at 10 mm. Change End or Depth on the right"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Cut 1, >>Extrude 2, >>>Sketch 2" tree
expect_size "60 x 10 x 40 mm"
expect_volume "$V_CUT60"
CUT60=$(measured_volume)
frame cut
step "4 Extrude 1 and Sketch 2, Extrude Cut: Cut 1 about $CUT60 mm3 (exact $V_CUT60)"

CHECK="5 edit the L"
press "Sketch 1"
press "Edit Sketch"
expect_status "Pick: click an outline to edit it"
view_click 0 236.4
expect_status "Selected Line 1. Press Delete to remove it"
expect_field 2 corners "0,0; 60,0; 60,20; 20,20; 20,40; 0,40"
type_field 2 "0,0; 80,0; 80,20; 20,20; 20,40; 0,40"
key ReturnKey
expect_status "Updated outline"
expect "the sketch" "1 closed outline, area 2000 mm2" outlines
frame edited
press "Finish Sketch"
press "Cut 1"
expect_size "80 x 10 x 40 mm"
expect_volume "$V_CUT80"
CUT80=$(measured_volume)
step "5 Edit Sketch on Sketch 1, Pick the L, corners to 80 long: Cut 1 rebuilds to about $CUT80 mm3 (exact $V_CUT80)"

CHECK="6 undo and redo"
press Undo
expect_volume "$V_CUT60"
expect_size "60 x 10 x 40 mm"
press Redo
expect_volume "$V_CUT80"
expect_size "80 x 10 x 40 mm"
step "6 Undo: back to 60 long; Redo: 80 long again"

CHECK="7 save"
press Save
expect "the title" "bracket.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
cp "$FILE" "$OUT/bracket-saved.solid"
step "7 save: $FILE"

CHECK="8 export STL"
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
[ "$3 $4 $5" = "80.000 10.000 40.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 80 x 10 x 40"
within "$6" "$V_CUT80" 1 || fail "the STL encloses $6 mm3, expected within 1% of $V_CUT80"
step "8 export: $2 triangles, $1 bytes, 80 x 10 x 40 mm, $6 mm3 enclosed"

CHECK="9 reopen"
start_app "$FILE"
expect "the title" "bracket.solid - Solid" title
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Cut 1, >>Extrude 2, >>>Sketch 2" tree
press "Cut 1"
expect_size "80 x 10 x 40 mm"
expect_volume "$V_CUT80"
REOPENED=$(measured_volume)
press "Sketch 1"
expect "Sketch 1" "1 closed outline, area 2000 mm2" outlines
press "Sketch 2"
expect "Sketch 2" "1 closed outline, area 50.265 mm2" outlines
press "Extrude 1"
expect_field 1 depth 10
frame reopened
press Save
cmp -s "$FILE" "$OUT/bracket-saved.solid" || fail "the reopened document saves differently from the first save"
step "9 reopen: the same tree, Cut 1 about $REOPENED mm3, the sketches' areas as saved; saved again byte for byte"

CHECK="10 the cue after a resize under a still pointer"
# N-153 (review AF's C1): what is under a still pointer is told again when the view changes (the
# view's draw, events.rs), so the cue and a press there agree. The pointer rests 30 layout points
# past the second corner, and the window is resized under it: the cue is made again for the place
# now under the pointer, and a press with no move makes that segment.
press "Sketch Top"
expect_status "Line: click the corners. Return closes the outline"
view_click 0 0
view_click 100 0
expect_status "2 corners. A click here places nothing: move the pointer farther from the corner, zoom in, or type a length"
set -- $(vxy 100 0)
QX=$(($1 + 30)); QY=$2
rc mouse k=move x="$QX" y="$QY" wait=1 >/dev/null || fail "pointer move"
# The status line sits at the foot of the window, whatever its height.
any_status() {
    rc ui find role=static_text | awk '/ 11,7[0-9][0-9] / { sub(/^[^"]*"/, ""); sub(/" 11,[0-9]+ .*$/, ""); print; exit }'
}
# Waits for a cue "Segment ..., 2 corners" (with what its end goes on, if anything) other than $1.
segment_cue() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        CUE=$(any_status)
        case "$CUE" in "Segment "*", 2 corners" | "Segment "*", 2 corners. "*) [ "$CUE" != "$1" ] && return 0 ;; esac
        sleep 0.1
    done
    fail "the status is \"$CUE\", expected a cue \"Segment ..., 2 corners\" other than \"$1\""
}
segment_cue ""
BEFORE=$CUE
rc resize w=1100 h=760 >/dev/null || fail "resizing the window"
segment_cue "$BEFORE"
# A press where the pointer rests, with no move: it makes the segment the cue measured.
rc mouse k=click x="$QX" y="$QY" wait=1 >/dev/null || fail "click"
deadline=$(demo_deadline)
while demo_waiting "$deadline"; do
    case "$(any_status)" in "3 corners. "*) break ;; esac
    sleep 0.1
done
case "$(any_status)" in "3 corners. "*) ;; *) fail "the press after \"$CUE\" made no corner: \"$(any_status)\"" ;; esac
key Escape
deadline=$(demo_deadline)
while demo_waiting "$deadline"; do
    case "$(any_status)" in "Kept as an open path"*) break ;; esac
    sleep 0.1
done
case "$(any_status)" in "Kept as an open path"*) ;; *) fail "Escape did not keep the path: \"$(any_status)\"" ;; esac
press Save
expect "the title" "bracket.solid - Solid" title
MADE=$(python3 -I - "$FILE" <<'PY'
import json, math, sys
sk = [i for i in json.load(open(sys.argv[1]))['items'] if 'sketch' in i][-1]['sketch']
at = {p['id']: p['at'] for p in sk['points']}
lines = [c for c in sk['curves'] if not c.get('construction') and c.get('kind', 'line') == 'line' and 'a' in c and 'b' in c]
a, b = at[lines[-1]['a']], at[lines[-1]['b']]
print(f"{math.hypot(b[0] - a[0], b[1] - a[1]):.3f}")
PY
)
SAID=$(printf '%s' "$CUE" | sed -n 's/^Segment \([0-9.]*\) mm.*/\1/p')
within "$MADE" "$SAID" 0.01 || fail "the cue said \"$CUE\", the saved segment is $MADE mm long"
step "10 Sketch Top, two corners, the window resized under the still pointer: \"$CUE\", and the press makes it ($MADE mm saved)"

stop_app
demo_passed
