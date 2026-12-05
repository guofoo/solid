#!/bin/sh
# v0.4 "Finish": plays the demo script of docs/ROADMAP.md on a hidden window and checks each step
# from what the app reports (status bar, picked-part hint, properties, object list): the v0.3
# bracket, opened from a version 3 file this script writes, becomes a finished part. An outer
# vertical edge is filleted at 5 mm and another edge chamfered; a rectangle sketched on the top face
# is cut 4 mm deep as a pocket; a 6 mm hole is drilled through; a separate box is shelled with its
# top open; the fillet's radius changes and the part rebuilds; a feature is suppressed and enabled
# again; undo and redo; save; STL export; reopen.
#
#   demos/v0.4.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# and python3 (to read the binary STL). The output folder (default: a fresh temporary one) receives
# the documents, the STL, the app's logs and a frame per step. Exits non-zero at the first failed
# check; always quits the app it started. The STL is written by the command line
# (`solid --export-stl`): the Export STL button raises a native dialog, which a script must not.
#
# Buttons, list rows and fields are found through the ui tree. Edges and faces are picked by
# clicking the view, at points relative to the view (see "Where the 3D view is" below) for the
# camera the app chooses when it opens the bracket; every pick is checked by the hint the app gives
# for it ("Edge of Extrude 1, 10 mm. ..."), so a change of that framing fails clearly.
#
# The expected volumes, worked out by hand (mm, mm3):
#   L: 80 x 40 outline with legs 20 wide, area 80*20 + 20*20 = 2000, extruded 10:   20000
#   fillet R on the outer vertical edge (10 long) removes (1 - pi/4) R^2 * 10:
#       R5: 53.650     R3: 19.314
#   chamfer 2 on the 20 long top edge at the end of the short leg removes 2*2/2 * 20:  40
#   pocket 20 x 10, 4 deep, in the long leg:                                          800
#   hole 6 mm through the 10 thick short leg removes pi * 3^2 * 10:                   282.743
#   so the bracket goes 20000 -> 19946.350 -> 19906.350 -> 19106.350 -> 18823.607,
#   and with the fillet at R3 it is 18823.607 + 53.650 - 19.314 = 18857.943
#   (18897.943 with the chamfer suppressed).
#   The shelled box: 40 x 20 x 30 with 2 mm walls, top open: 24000 - 36*18*26 = 7152.
# The bracket's volumes are checked to within 3 mm3 (the fillet is facets); the shell's to within
# 1% (its inside is sampled from a distance field).

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.4.XXXXXX") || exit 1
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


frame() {
    FRAME=$((FRAME + 1))
    name=$(printf '%02d-%s.png' "$FRAME" "$1")
    rc grab out="$OUT/$name" >/dev/null || fail "grabbing a frame"
}

step() {
    CHECK=$1
    echo "ok   $1"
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


# --- For this demo: parts --------------------------------------------------------------------------

# The hint at the bottom right: the picked part's description, or the mouse help.
hint() {
    rc ui find role=static_text | awk '/,789 / && !/ 11,789 / { sub(/^[^"]*"/, ""); sub(/" [0-9][0-9]*,789 .*$/, ""); print; exit }'
}

# The properties panel's note about the picked parts ("Selected: 1 edge, 10 mm in all").
selected_note() {
    rc ui find q='role=static_text text~=Selected:' | sed -n 's/^#[0-9a-f]* static_text "\(.*\)" [0-9].*/\1/p' | head -n 1
}

# The hint, up to the first comma ("Flat face of Cut 1"): areas of meshed faces are not round.
hint_head() {
    hint | sed 's/,.*$//'
}

# A click in the view that must pick the part the hint then names.
pick() { # pick DX DY HINT-UP-TO-THE-FIRST-COMMA
    view_click "$1" "$2"
    expect "the picked part" "$3" hint_head
}

# Moves the pointer off the bodies (the hover would tint a face in the frame).
park() {
    set -- $(vxy 600 450)
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
}

# Waits until the measure line reads a volume within $2 mm3 of $1.
expect_volume_near() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        got=$(measured_volume)
        [ -n "$got" ] && awk -v v="$got" -v w="$1" -v t="$2" 'BEGIN { d = v - w; if (d < 0) d = -d; exit !(d <= t) }' && return 0
        sleep 0.1
    done
    fail "the measure line is \"$(measure)\", expected a volume within $2 mm3 of $1 mm3"
}

# The bracket's volume, read from its top item.
expect_bracket() { # expect_bracket VOLUME
    press "Hole 1"
    expect_volume_near "$1" 3
}

toggle_suppressed() {
    answer=$(rc ui act q='role=check_box name="Suppressed"' toggle wait=1 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "toggling Suppressed: $answer" ;;
    esac
}

V_L=20000
V_R5=$(awk 'BEGIN { printf "%.3f", 20000 - (1 - 3.141592653589793 / 4) * 25 * 10 }')
V_CHAMFER=$(awk -v v="$V_R5" 'BEGIN { printf "%.3f", v - 40 }')
V_THROUGH=$(awk -v v="$V_CHAMFER" 'BEGIN { printf "%.3f", v - 2000 }')
V_POCKET=$(awk -v v="$V_CHAMFER" 'BEGIN { printf "%.3f", v - 800 }')
V_HOLE=$(awk -v v="$V_POCKET" 'BEGIN { printf "%.3f", v - 3.141592653589793 * 9 * 10 }')
V_R3=$(awk -v v="$V_HOLE" 'BEGIN { printf "%.3f", v + (1 - 3.141592653589793 / 4) * (25 - 9) * 10 }')
V_R3_NO_CHAMFER=$(awk -v v="$V_R3" 'BEGIN { printf "%.3f", v + 40 }')
V_SHELL=7152
V_ALL=$(awk -v a="$V_R3" -v b="$V_SHELL" 'BEGIN { printf "%.3f", a + b }')
TREE_BRACKET="Part 1, >Extrude 1, >>Sketch 1, >Fillet 1, >Chamfer 1, >Cut 1, >>Extrude 2, >>>Sketch 2, >Hole 1"
TREE_ALL="$TREE_BRACKET, Part 2, >Box 1, >Shell 1"

# --- The demo --------------------------------------------------------------------------------------

rm -f "$FILE" "$STL"
echo "Solid v0.4 demo; output in $OUT"

# The v0.3 bracket as a version 3 file: Sketch 1 on Top (an L, u along X, v along -Z), Extrude 1.
cat >"$FILE" <<'SOLID'
{
  "format": "solid-document",
  "version": 3,
  "units": "mm",
  "next_id": 3,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xz", "outlines": [{"id": 1, "type": "path", "start": [0.0, 0.0], "segments": [{"type": "line", "to": [80.0, 0.0]}, {"type": "line", "to": [80.0, 20.0]}, {"type": "line", "to": [20.0, 20.0]}, {"type": "line", "to": [20.0, 40.0]}, {"type": "line", "to": [0.0, 40.0]}]}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 10.0, "both": false},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
SOLID

CHECK="1 open the v0.3 bracket"
start_app "$FILE"
expect "the title" "bracket.solid - Solid" title
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1" tree
press "Extrude 1"
expect "the measure line" "80 x 10 x 40 mm, volume 20000 mm3" measure
press Select
park
frame opened
step "1 open a version 3 file: the bracket, Extrude 1 of Sketch 1, 80 x 10 x 40 mm, volume $V_L mm3"

CHECK="2 fillet"
pick -438.17 -26.15 "Edge of Extrude 1"
expect "the hint" "Edge of Extrude 1, 10 mm. Fillet rounds it, Chamfer bevels it" hint
expect "the selection note" "Selected: 1 edge, 10 mm in all" selected_note
frame edge-picked
press Fillet
expect_status "Created Fillet 1"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Fillet 1" tree
expect_field 1 radius 2
enter_field 1 5
expect_status "Radius 5 mm"
expect_volume_near "$V_R5" 3
FILLET5=$(measured_volume)
park
frame filleted
step "2 pick the outer vertical edge (10 mm), Fillet, Radius 5: about $FILLET5 mm3 (exact $V_R5)"

CHECK="3 chamfer"
pick -133.18 -188.4 "Edge of Extrude 1"
expect "the hint" "Edge of Extrude 1, 20 mm. Fillet rounds it, Chamfer bevels it" hint
press Chamfer
expect_status "Created Chamfer 1"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Fillet 1, >Chamfer 1" tree
expect_field 1 size 1
enter_field 1 2
expect_status "Size 2 mm"
expect_volume_near "$V_CHAMFER" 3
CHAMFERED=$(measured_volume)
park
frame chamfered
step "3 pick the top edge at the end of the short leg (20 mm), Chamfer, Size 2: about $CHAMFERED mm3 (exact $V_CHAMFER)"

CHECK="4 sketch on the top face"
pick 68.57 27.43 "Flat face of Extrude 1"
press "Sketch on Face"
expect_status "Line: click the corners. Return closes the outline"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Fillet 1, >Chamfer 1, Sketch 2" tree
# The empty sketch shows Size and Name. Placement fields return on Finish Sketch.
expect "a placement field in the sketch" "" field_node 2
expect "the plane" "Sketch on the top of Extrude 1" sh -c "\"$REMOTE\" $PID ui find q='role=static_text text=\"Sketch on the top of Extrude 1\"' | sed -n 's/^#[0-9a-f]* static_text \"\\([^\"]*\\)\".*/\\1/p' | head -n 1"
press Rectangle
view_click 0 152
type_field "$SIZE_FIELD" "20 10"
key ReturnKey
expect_status "Outline added: 2 horizontal, 2 vertical"
expect "the sketch" "1 closed outline, area 200 mm2" outlines
press Pick
view_click 0 121.6
expect_status "Selected Line 4. Press Delete to remove it"
# The first corner was clicked at (40, 5) on the face: the rectangle's middle is (50, 10).
expect_field 2 "centre u" 50
expect_field 3 "centre v" 10
expect_field 4 width 20
expect_field 5 height 10
frame face-sketch
press "Finish Sketch"
expect_status "Sketch 2: 1 closed outline. Extrude adds to the support body. Choose Separate body for a new part"
expect_field 2 "position Y" 10
step "4 pick the top face, Sketch on Face: Sketch 2 on Top at Y 10; a 20 x 10 rectangle at (50, 10)"

CHECK="5 pocket"
press "Chamfer 1"
shift_click_row "Sketch 2"
press "Extrude Cut"
expect_status "Cut 1 is Blind at 10 mm. Change End or Depth on the right"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Fillet 1, >Chamfer 1, >Cut 1, >>Extrude 2, >>>Sketch 2" tree
expect_volume_near "$V_THROUGH" 3
press "Extrude 2"
expect_field 1 depth 10
enter_field 1 4
expect_status "Depth 4 mm"
press "Cut 1"
expect_volume_near "$V_POCKET" 3
POCKET=$(measured_volume)
park
frame pocket
step "5 Extrude Cut goes into the body (10 deep: $V_THROUGH mm3); Depth 4: a pocket, about $POCKET mm3 (exact $V_POCKET)"

CHECK="6 hole"
pick -203.4 -136.7 "Flat face of Extrude 1"
press Hole
expect_status "Created Hole 1"
expect "the object list" "$TREE_BRACKET" tree
expect_field 1 diameter 5
expect_field 2 depth "Through All"
enter_field 1 6
expect_status "Diameter 6 mm"
expect_volume_near "$V_HOLE" 3
HOLE=$(measured_volume)
park
frame hole
step "6 pick the short leg's top, Hole, Diameter 6, through: about $HOLE mm3 (exact $V_HOLE)"

CHECK="7 shell a box"
press Box
expect_status "Added Box 1"
expect_field 1 width 40
enter_field 4 -50
expect_status "Position X -50 mm"
press Select
press Fit
pick -302 -108 "Flat face of Box 1"
expect "the hint" "Flat face of Box 1, 1200 mm2. Shell, Hole or Sketch on Face" hint
press Shell
expect_status "Created Shell 1"
expect "the object list" "$TREE_ALL" tree
expect_field 1 thickness 2
expect_volume "$V_SHELL"
SHELL=$(measured_volume)
park
frame shelled
step "7 Box, X -50, pick its top, Shell: walls 2, top open, about $SHELL mm3 (exact $V_SHELL)"

CHECK="8 change the fillet"
press "Fillet 1"
enter_field 1 3
expect_status "Radius 3 mm"
expect_bracket "$V_R3"
R3=$(measured_volume)
park
frame radius-3
step "8 Fillet 1 to Radius 3: Hole 1 rebuilds to about $R3 mm3 (exact $V_R3)"

CHECK="9 suppress"
press "Chamfer 1"
toggle_suppressed
expect_status "Chamfer 1 suppressed"
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Fillet 1, >Chamfer 1 (suppressed), >Cut 1, >>Extrude 2, >>>Sketch 2, >Hole 1, Part 2, >Box 1, >Shell 1" tree
expect_bracket "$V_R3_NO_CHAMFER"
press "Chamfer 1 (suppressed)"
toggle_suppressed
expect_status "Chamfer 1 enabled"
expect "the object list" "$TREE_ALL" tree
expect_bracket "$V_R3"
step "9 Chamfer 1 suppressed: $V_R3_NO_CHAMFER mm3; enabled again: $V_R3 mm3"

CHECK="10 undo and redo"
press Undo
expect "the object list" "Part 1, >Extrude 1, >>Sketch 1, >Fillet 1, >Chamfer 1 (suppressed), >Cut 1, >>Extrude 2, >>>Sketch 2, >Hole 1, Part 2, >Box 1, >Shell 1" tree
press Undo
expect "the object list" "$TREE_ALL" tree
press Undo
expect_bracket "$V_HOLE"
press "Fillet 1"
expect_field 1 radius 5
press Redo
press Redo
press Redo
expect "the object list" "$TREE_ALL" tree
expect_bracket "$V_R3"
press "Fillet 1"
expect_field 1 radius 3
step "10 three Undos: suppressed, enabled, Radius 5 ($V_HOLE mm3); three Redos: Radius 3, enabled ($V_R3 mm3)"

CHECK="11 save"
press Save
expect "the title" "bracket.solid - Solid" title
[ -s "$FILE" ] || fail "$FILE was not written"
# v0.4 introduced version 4; later versions write a later one. The check is that the app writes
# its current format (4 or later), not the version 3 file this script opened.
SAVED_VERSION=$(sed -n 's/^ *"version": \([0-9][0-9]*\),*$/\1/p' "$FILE" | head -n 1)
[ -n "$SAVED_VERSION" ] && [ "$SAVED_VERSION" -ge 4 ] || fail "$FILE is not a version 4 or later file (version \"$SAVED_VERSION\")"
cp "$FILE" "$OUT/bracket-saved.solid"
step "11 save: $FILE (version $SAVED_VERSION)"

CHECK="12 export STL"
stop_app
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
[ "$2" -ge 500 ] && [ "$2" -le 500000 ] || fail "the STL has $2 triangles, expected between 500 and 500000"
[ "$1" -eq $((84 + 50 * $2)) ] || fail "the STL is $1 bytes, expected 84 + 50 x $2"
# The bracket spans X 0..80, Y 0..10, Z -40..0; the box X -70..-30, Y 0..20, Z -15..15.
[ "$3 $4 $5" = "150.000 20.000 55.000" ] || fail "the STL's bounds are $3 x $4 x $5, expected 150 x 20 x 55"
within "$6" "$V_ALL" 0.5 || fail "the STL encloses $6 mm3, expected within 0.5% of $V_ALL"
step "12 export: 2 bodies, $2 triangles, $1 bytes, 150 x 20 x 55 mm, $6 mm3 enclosed (exact $V_ALL)"

CHECK="13 reopen"
start_app "$FILE"
expect "the title" "bracket.solid - Solid" title
expect "the object list" "$TREE_ALL" tree
expect_bracket "$V_R3"
REOPENED=$(measured_volume)
press "Shell 1"
expect_volume "$V_SHELL"
press "Fillet 1"
expect_field 1 radius 3
press "Chamfer 1"
expect_field 1 size 2
press "Hole 1"
expect_field 1 diameter 6
expect_field 2 depth "Through All"
press "Extrude 2"
expect_field 1 depth 4
press "Sketch 2"
expect "Sketch 2" "1 closed outline, area 200 mm2" outlines
press Select
park
frame reopened
press Save
cmp -s "$FILE" "$OUT/bracket-saved.solid" || fail "the reopened document saves differently from the first save"
step "13 reopen: the same tree, Hole 1 about $REOPENED mm3, the features' sizes as saved; saved again byte for byte"

stop_app
demo_passed
