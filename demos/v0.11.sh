#!/bin/sh
# v0.11 Repeat and place. Run against the hidden release window.
# Optional argument: output directory for frames, files and logs.
set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.11.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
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
    if ps -p "$PID" >/dev/null; then
        "$REMOTE" "$PID" quit >/dev/null 2>&1
        deadline=$(demo_deadline)
        while ps -p "$PID" >/dev/null && demo_waiting "$deadline"; do
            sleep 0.1
        done
        if ps -p "$PID" >/dev/null; then
            echo "  (the app did not quit: pid $PID is still running; quit it with: $REMOTE $PID quit)"
        fi
    fi
    wait "$APP_PID" 2>/dev/null || :
    PID=""
}

trap 'stop_app' EXIT
trap 'stop_app; exit 130' INT TERM

fail() {
    echo "FAIL [$CHECK]: $*"
    if [ -n "$PID" ] && ps -p "$PID" >/dev/null; then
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
    APP_PID=$!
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

# The n-th text field of the properties panel: 0 name, then the sizes, position X Y Z, rotation.
field() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | head -n 1
}

field_node() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#\([0-9a-f]*\) text_field .*/\1/p' | head -n 1
}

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

frame() {
    FRAME=$((FRAME + 1))
    name=$(printf '%02d-%s.png' "$FRAME" "$1")
    rc grab out="$OUT/$name" >/dev/null || fail "grabbing a frame"
}

step() {
    CHECK=$1
    echo "ok   $1"
}

fields() {
    rc ui find role=text_field | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | awk -v from="$1" -v to="$2" '
        NR - 1 >= from && NR - 1 <= to { out = out sep $0; sep = "|" } END { print out }'
}

# Read the two editable face offsets from one panel snapshot. Position also has X/Y fields.
hole_xy() {
    rc ui find | awk '
        / static_text "[XY]" / { axis = substr($3, 2, 1); next }
        axis && / text_field ="-?[0-9]+([.][0-9]+)?" .*editable/ {
            value = $3; gsub(/[="]/, "", value); offset[axis] = value
        }
        { axis = "" }
        / button "Centre" / {
            if (("X" in offset) && ("Y" in offset)) print offset["X"] "|" offset["Y"]
            exit
        }'
}

read_initial_hole_xy() {
    before_centre=$(hole_xy)
    [ -n "$before_centre" ]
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

toggle() {
    answer=$(rc ui act q="role=check_box name=\"$1\"" toggle wait=1 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "toggling \"$1\": $answer" ;;
    esac
}

shift_click_row() {
    bounds=$(rc ui find q="role=button name=\"$1\"" | sed -n 's/^#[0-9a-f]* button "[^"]*" [a-z,]* \([0-9.]*\),\([0-9.]*\) \([0-9.]*\)x\([0-9.]*\).*/\1 \2 \3 \4/p' | head -n 1)
    [ -n "$bounds" ] || fail "no row named \"$1\""
    set -- $bounds
    x=$(awk -v a="$1" -v b="$3" 'BEGIN { printf "%d", a + b / 2 }')
    y=$(awk -v a="$2" -v b="$4" 'BEGIN { printf "%d", a + b / 2 }')
    rc mouse k=move x="$x" y="$y" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$x" y="$y" shift=1 wait=1 >/dev/null || fail "shift-click"
}


start_app "$OUT/plate.solid"
press Box
enter_field 1 100
enter_field 2 8
press Top
press Fit
view_click -240 0
press Hole
expect_status "Created Hole 1"
expect_volume_near 23843 1
frame drilled
press "Linear Pattern"
row_status() {
    [ "$(status_text)" = "Linear Pattern 1: Hole 1 repeated 2 times. Tick Whole body to copy the part. 3 of 3 holes cut" ]
}
retry row_status || fail "the status did not count all three holes in Linear Pattern 1"
enter_field 2 14
enter_field 3 4
expect "the row tree" "Part 1, >Box 1, >Hole 1, >Linear Pattern 1 (4 of 4 cut)" tree
expect_volume_near 23372 2
frame four
enter_field 3 5
expect_volume_near 23215 2
frame five
step "one plate with four holes, then five"

press "Hole 1"
expect "initial hole coordinates" "-28|0" hole_xy
enter_field 3 -30
expect "moved hole X" "-30|0" hole_xy
enter_field 4 7
expect "hole offsets" "-30|7" hole_xy
enter_field 4 80
expect_status "Centre outside the face. Edit the other coordinate or press Escape to cancel."
key Escape
expect_status "Hole position edit cancelled"
expect "unchanged hole coordinates" "-30|7" hole_xy
# The seed edit can still be rebuilding its row when the user selects it.
select_moved_row() {
    case "$(tree)" in
        *">Linear Pattern 1 (5 of 5 cut)") label="Linear Pattern 1 (5 of 5 cut)" ;;
        *">Linear Pattern 1") label="Linear Pattern 1" ;;
        *) return 1 ;;
    esac
    rc ui act q="role=button name=\"$label\"" press wait=1 | grep -q '^handled:'
}
retry select_moved_row || fail "the edited Hole row could not be selected"
expect "the five moved holes" "Part 1, >Box 1, >Hole 1, >Linear Pattern 1 (5 of 5 cut)" tree
expect_volume_near 23215 2
press Save
retry test -s "$OUT/plate.solid" || fail "plate was not saved"
"$APP" --export-stl "$OUT/row.stl" "$OUT/plate.solid" > "$OUT/export.log" || fail "exporting the row"
grep -q "Exported 1 bod" "$OUT/export.log" || fail "expected one exported plate"
# Check the four cardinal rim vertices of every moved bore on the exported plate.
python3 - "$OUT/row.stl" <<'PY' || fail "a bore did not follow its typed centre"
import struct, sys
data = open(sys.argv[1], 'rb').read()
vertices = set()
for tri in struct.iter_unpack('<12fH', data[84:]):
    for i in [3, 6, 9]:
        vertices.add((round(tri[i], 3), round(tri[i+2], 3)))
for i in range(5):
    x = -30 + 14*i
    for dx, dz in [(2.5, 0), (-2.5, 0), (0, 2.5), (0, -2.5)]:
        assert (x+dx, -7+dz) in vertices, (x+dx, -7+dz)
PY
frame moved
toggle "Whole body"
expect_volume_near 37440 1
press Fit
frame whole
toggle "Whole body"
expect_volume_near 23215 2
press Fit
enter_field 2 25
# Since v0.34.1 (by-hand 8, finding 6): a copy off the plate is left out and said, and the
# four that cut are built (one bore of 157.08 mm3 less than five).
expect "pattern with a copy off the plate" "Part 1, >Box 1, >Hole 1, >Linear Pattern 1 (4 of 5 cut)" tree
expect_volume_near 23372 2
case "$(status_text)" in *"Copy 5 lands off the part"*) ;; *) fail "the status did not name copy 5 off the part";; esac
frame copy-off
press Undo
expect_volume_near 23215 2
step "typed offsets move every bore; Whole body and a copy off the plate undo cleanly"

start_app "$OUT/boss.solid"
press Box
enter_field 2 8
enter_field 5 4
press Cylinder
enter_field 1 12
enter_field 2 12
enter_field 3 0
enter_field 4 10
press "Box 1"
shift_click_row "Cylinder 1"
press Union
expect "boss tree" "Part 1, >Box 1, >Union 1, >>Cylinder 1" tree
press Top
press Fit
view_click 70 -35
press Hole
expect_status "Created Hole 1"
expect_field 0 name "Hole 1"
retry read_initial_hole_xy || fail "Hole 1 face X and Y did not become editable before the hang deadline"
[ "$before_centre" != "0|0" ] || fail "the drilled hole must begin off centre"
enter_field 3 15
expect_status "Centre outside the face. Edit the other coordinate or press Escape to cancel."
key Escape
expect_status "Hole position edit cancelled"
expect "off-boss edit refused above the plate" "$before_centre" hole_xy
press Centre
expect_status "Hole centred on its face"
expect "centred offsets" "0|0" hole_xy
# Box 40 x 8 x 30, boss 12 radius x 8 proud, bore 2.5 radius x 16.
expect_volume_near 12905 9
frame concentric
step "Centre places the bore at the middle of the round boss"

start_app "$OUT/rectangle.solid"
press "Sketch Top"
press Rectangle
plate_click -30 -20
plate_click 30 20
press Pick
plate_click -30 -20
shift_plate_click 30 -20
shift_plate_click 30 20
shift_plate_click -30 20
expect_status "4 sketch items selected"
type_field 0 5
press "Sketch Fillet"
expect_status "4 corners rounded at 5 mm. Change Value to resize them"
expect_field 2 radius 5
radius_count=$(rc ui find role=button | grep -c 'button "Radius [0-9]* =')
equal_count=$(rc ui find role=button | grep -c 'button "Equal: Arc')
[ "$radius_count" = 1 ] && [ "$equal_count" = 3 ] || fail "expected one radius and three Equal rows"
frame rounded
enter_field 2 8
expect_field 2 radius 8
frame resized
press "Finish Sketch"
press Extrude
expect_field 0 name "Extrude 1"
# 10 mm times (60 x 40 minus four square corners plus one full circle).
expect_volume_near 23450.62 2
frame extrusion
step "one radius resizes four corners and preserves the plate sides"

start_app "$OUT/flange.solid"
press Cylinder
enter_field 1 30
enter_field 2 8
enter_field 4 4
press Cylinder
enter_field 1 3
enter_field 2 20
enter_field 3 21
enter_field 4 4
press "Cylinder 1"
shift_click_row "Cylinder 2"
press Cut
expect "flange tree" "Part 1, >Cylinder 1, >Cut 1, >>Cylinder 2" tree
press "Circular Pattern"
# A press made before the part is measured waits for it (holes6): the axis question
# opens when the command runs. Answer it once it is on screen.
answer_y_axis() {
    rc ui act q="role=button name=\"Y axis\"" press wait=1 2>&1 | grep -q '^handled:'
}
retry answer_y_axis || fail "the axis question (Y axis) did not open"
expect_status "Circular Pattern 1: Cut 1 repeated 5 times. Tick Whole body to copy the part"
expect_volume_near 21262.30 40
press Top
press Fit
frame flange
step "six equally spaced bolt holes cut into one flange"

# A version 9 document has no Whole body flag, including when its seed is a Hole.
python3 - "$OUT/plate.solid" "$OUT/older.solid" <<'PY' || fail "writing the older-format fixture"
import json, sys
with open(sys.argv[1]) as f:
    d = json.load(f)
assert d['version'] == 14
d['version'] = 9
p = next(i['pattern'] for i in d['items'] if 'pattern' in i)
del p['whole_body']
p['spacing'] = 120
with open(sys.argv[2], 'w') as f:
    json.dump(d, f)
PY
start_app "$OUT/older.solid"
press "Linear Pattern 1"
expect_volume_near 119215 2
expect "older pattern parameters" "X|120|5" fields 1 3
press Top
press Fit
frame legacy
step "opening version 9 restores five whole drilled plates"

start_app "$ROOT/samples/flange.solid"
press "Pattern 1"
expect "shipped bolt circle parameters" "Y|0|0|0|360|8" fields 1 6
# Eight radius-5, height-30 cylinders give 6000 pi.
if [ "${SOLID_ENGINE:-}" = mesh ]; then
    expect_volume_near 18825.64 1
else
    expect_volume_near 18849.556 1
fi
press "Mirror 1"
expect_volume_near 8000 1
press "Union 1"
press Top
press Fit
frame shipped-flange
step "the shipped version 9 flange retains its eight cutters and both mirrored ears"
stop_app
demo_passed
