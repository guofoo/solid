#!/bin/sh
# v0.9 "Look inside": plays the demo script of docs/ROADMAP.md on a hidden window and checks each
# step from what the app reports (status bar, the section strip's fields, the measure and mass
# lines, the title) and from the frames themselves: the v0.4 bracket (fillet, chamfer, a 4 mm
# pocket, a 6 mm hole) and a 2 mm shelled box, opened from a file this script writes, are cut by a
# section plane (Front at its first offset, then Top at 8 mm, flipped, then Right at -50 mm); the
# view goes to wireframe and back; the pocket's depth and the shell's wall thickness are measured;
# the area and centre of mass are checked against the hand calculation; and none of it changes the
# document (not modified, nothing to undo, saved and exported byte for byte as before).
#
#   demos/v0.9.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# and python3 (to read the frames). The output folder (default: a fresh temporary one) receives the
# document, the STL files, the app's log and a frame per step. Exits non-zero at the first failed
# check; always quits the app it started. STL files are written by the command line
# (`solid --export-stl`): the Export STL button raises a native dialog, which a script must not.
#
# Buttons and fields are found through the ui tree. With the section on, its strip is a row under the
# toolbar's rows (since v0.10.3; it was the second row): its two fields come first among the text fields
# and the 3D view is one row lower.
#
# What the frames are checked for. The cap of a cut is unlit, 42% of the body's colour: the
# bracket's (204, 176, 136) gives (86, 74, 57) and the box's (138, 160, 186) gives (58, 67, 78).
# No lit face can take these colours (the lighting never goes below 52%), so the script counts the
# pixels of the view within 6 of each (with nothing selected and the pointer on empty ground, so
# that no tint is mixed in): thousands where a cap must be, none where it must not. Lit bracket is
# told from the ground and the axes by its hue (red over blue by 25 or more and green over blue by
# 12 or more). The pocket and the shell are found on the frame (the bounding box of the matching
# pixels whose neighbours two pixels away match too, so that lines and edges drop out), and the
# measuring clicks go to their middles: no position on screen is written into this script.
#
# The numbers, worked out by hand (mm, mm2, mm3):
#   The L (Extrude 1): legs 80 x 20 and 20 x 20 on Top, 10 high: area 2 x 2000 + 10 x 240 = 6400;
#     centre of mass x = (1600 x 40 + 400 x 10) / 2000 = 34, z = (1600 x -10 + 400 x -30) / 2000 = -14,
#     y = 5. The pocket is 20 x 10, 4 deep (its floor at y 6, the top at 10); the hole 6 through.
#   Box 1: 40 x 20 x 30, placed by its shell at (-50, 10, 0): area 2 (800 + 1200 + 600) = 5200,
#     centre (-50, 10, 0).
#   Shell 1: walls 2, top open: outside 5200 - 1200 = 4000, inside 36 x 26 + 2 (36 + 26) x 18 =
#     3168, rim 1200 - 936 = 264: area 7432; volume 24000 - 36 x 18 x 26 = 7152; its centre of mass
#     is the box's (y 10) less the cavity's (y 11): y = (24000 x 10 - 16848 x 11) / 7152 = 7.644.
#   The section starts on Front through the middle of everything: z from -40 to 15, -12.5.
#   A 180 degree orbit is a drag of pi / 0.008 = 393 points (the camera turns 0.008 rad a point).

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.9.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
FILE="$OUT/inside.solid"
STL="$OUT/inside.stl"
PID=""
RUN=0
CHECK="start"
FRAME=0

command -v python3 >/dev/null 2>&1 || { echo "FAIL: python3 is needed to read the frames"; exit 2; }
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

key() {
    rc key c="$@" wait=1 >/dev/null || fail "key $*"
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

expect_status() {
    expect "the status bar" "$1" status_text
}

# Like expect, for a value that must end with the given text.
expect_end() {
    what=$1
    want=$2
    shift 2
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        got=$("$@")
        case "$got" in *"$want") return 0 ;; esac
        sleep 0.1
    done
    fail "$what is \"$got\", expected it to end with \"$want\""
}

# The text fields of the window, in order: with the section on, the strip's Section Plane and
# Section Offset come first.
field() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | head -n 1
}

field_node() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#\([0-9a-f]*\) text_field .*/\1/p' | head -n 1
}

# Replaces the text of the n-th field and presses Return.
enter_field() {
    node=$(field_node "$1")
    [ -n "$node" ] || fail "no text field $1"
    old=$(field "$1")
    answer=$(rc ui type node="$node" t="$2" from=0 to=${#old} 2>&1)
    case "$answer" in
        handled:*) ;;
        *) fail "typing \"$2\" into field $1: $answer" ;;
    esac
    key ReturnKey
}

# The section strip's fields, as "plane|offset"; checks they are the strip's (at its height).
section_fields() {
    rc ui find role=text_field | awk 'NR <= 2 && / [0-9.]+,129 / { sub(/^[^"]*"/, ""); sub(/".*$/, ""); out = out sep $0; sep = "|" } END { print out }'
}

checkbox_flip() {
    rc ui find q='role=check_box name="Flip"' | sed -n 's/^#[0-9a-f]* check_box "Flip" \([a-z]*\) .*/\1/p' | head -n 1
}

# The measure line of the properties panel (the one that ends in mm3) and the mass line under it.
. "$ROOT/demos/lib/measure.sh"
mass() {
    [ -n "$(measure)" ] || return
    rc ui find q='role=static_text text~=centre (' | sed -n 's/^#[0-9a-f]* static_text "\(.*\)" [0-9].*/\1/p' | head -n 1
}

# --- Where the 3D view is --------------------------------------------------------------------------

# The view's rectangle "x y width height", from the ui tree (a canvas node named "3D view"). It is
# read again whenever the section strip comes or goes.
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

click() {
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=click x="$1" y="$2" wait=1 >/dev/null || fail "click"
}

# Moves the pointer onto empty ground near the view's lower right corner (no hover tint).
park() {
    set -- $VIEW
    x=$(awk -v a="$1" -v w="$3" 'BEGIN { printf "%d", a + w - 40 }')
    y=$(awk -v a="$2" -v h="$4" 'BEGIN { printf "%d", a + h - 20 }')
    rc mouse k=move x="$x" y="$y" wait=1 >/dev/null || fail "pointer move"
}

# An empty click on the ground (nothing selected).
deselect() {
    park
    set -- $VIEW
    x=$(awk -v a="$1" -v w="$3" 'BEGIN { printf "%d", a + w - 40 }')
    y=$(awk -v a="$2" -v h="$4" 'BEGIN { printf "%d", a + h - 20 }')
    rc mouse k=click x="$x" y="$y" wait=1 >/dev/null || fail "click"
}

# A drag over the ground near the view's bottom, DX points to the right (it orbits).
orbit_drag() {
    set -- $VIEW "$1"
    y=$(awk -v a="$2" -v h="$4" 'BEGIN { printf "%d", a + h - 20 }')
    x0=$(awk -v a="$1" 'BEGIN { printf "%d", a + 30 }')
    rc mouse k=move x="$x0" y="$y" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=down x="$x0" y="$y" wait=1 >/dev/null || fail "pointer down"
    i=1
    while [ $i -le 8 ]; do
        rc mouse k=move x=$((x0 + $5 * i / 8)) y="$y" wait=1 >/dev/null || fail "pointer move"
        i=$((i + 1))
    done
    rc mouse k=up x=$((x0 + $5)) y="$y" wait=1 >/dev/null || fail "pointer up"
}

frame() {
    FRAME=$((FRAME + 1))
    LAST_FRAME="$OUT/$(printf '%02d-%s.png' "$FRAME" "$1")"
    rc grab out="$LAST_FRAME" >/dev/null || fail "grabbing a frame"
}

# pixels CLASS [interior]: "count x0 y0 x1 y1" of the last frame's view pixels of a colour class
# (capbrown, capblue, brown, litbrown, blue); with "interior", of the largest connected region of
# the pixels whose neighbours two pixels away are of the class too (lines and edges drop out).
pixels() {
    python3 -I - "$LAST_FRAME" "$VIEW" "$1" "${2:-}" <<'PY' || fail "reading $LAST_FRAME"
import struct, sys, zlib
path, view, kind, interior = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4] == "interior"
data = open(path, "rb").read()
pos, idat = 8, b""
while pos < len(data):
    n, = struct.unpack(">I", data[pos:pos + 4]); tag = data[pos + 4:pos + 8]; body = data[pos + 8:pos + 8 + n]; pos += 12 + n
    if tag == b"IHDR": w, h, depth, ctype = struct.unpack(">IIBB", body[:10])
    elif tag == b"IDAT": idat += body
raw = zlib.decompress(idat); bpp = 4 if ctype == 6 else 3; stride = w * bpp
rows, prev, i = [], bytearray(stride), 0
for y in range(h):
    f = raw[i]; i += 1; line = bytearray(raw[i:i + stride]); i += stride
    for x in range(stride):
        a = line[x - bpp] if x >= bpp else 0; b = prev[x]; c = prev[x - bpp] if x >= bpp else 0
        if f == 1: line[x] = (line[x] + a) & 255
        elif f == 2: line[x] = (line[x] + b) & 255
        elif f == 3: line[x] = (line[x] + ((a + b) >> 1)) & 255
        elif f == 4:
            p = a + b - c; pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
            line[x] = (line[x] + (a if pa <= pb and pa <= pc else (b if pb <= pc else c))) & 255
    rows.append(line); prev = line
near = lambda r, g, b, c: abs(r - c[0]) <= 6 and abs(g - c[1]) <= 6 and abs(b - c[2]) <= 6
tests = {
    "capbrown": lambda r, g, b: near(r, g, b, (86, 74, 57)),
    "capblue": lambda r, g, b: near(r, g, b, (58, 67, 78)),
    "brown": lambda r, g, b: r - b >= 25 and g - b >= 12,
    "litbrown": lambda r, g, b: r - b >= 25 and g - b >= 12 and not near(r, g, b, (86, 74, 57)),
    "blue": lambda r, g, b: b - r >= 30 and b - g >= 15,
}
test = tests[kind]
vx, vy, vw, vh = (float(v) for v in view.split())
x0, y0, x1, y1 = int(vx) + 1, int(vy) + 1, int(vx + vw) - 1, int(vy + vh) - 1
def hit(x, y):
    r = rows[y]
    return test(r[x * bpp], r[x * bpp + 1], r[x * bpp + 2])
count, inner = 0, set()
for y in range(y0, y1):
    for x in range(x0, x1):
        if not hit(x, y):
            continue
        count += 1
        if all(x0 <= x + dx < x1 and y0 <= y + dy < y1 and hit(x + dx, y + dy) for dx, dy in ((2, 0), (-2, 0), (0, 2), (0, -2))):
            inner.add((x, y))
# The box of all the pixels, or of the largest connected region of interior ones.
box = None
if interior:
    best, seen = [], set()
    for start in inner:
        if start in seen:
            continue
        seen.add(start); todo, region = [start], []
        while todo:
            x, y = todo.pop(); region.append((x, y))
            for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if q in inner and q not in seen:
                    seen.add(q); todo.append(q)
        if len(region) > len(best):
            best = region
    points = best
else:
    points = [(x, y) for y in range(y0, y1) for x in range(x0, x1) if hit(x, y)]
if points:
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    box = (min(xs), min(ys), max(xs), max(ys))
print(len(points) if interior else count, *(box or (0, 0, 0, 0)))
PY
}

# count_of CLASS: the number of the last frame's pixels of the class.
count_of() {
    set -- $(pixels "$1")
    echo "$1"
}

# middle_of CLASS: "x y" of the middle of the class's interior box on the last frame.
middle_of() {
    set -- $(pixels "$1" interior)
    [ "$1" -gt 0 ] && [ "$4" -gt "$2" ] && [ "$5" -gt "$3" ] || fail "no $1 region on $LAST_FRAME"
    echo $((($2 + $4) / 2)) $((($3 + $5) / 2))
}

at_least() { # at_least WHAT COUNT MIN
    [ "$2" -ge "$3" ] || fail "$1: $2 pixels, expected at least $3 (frame $LAST_FRAME)"
}
at_most() { # at_most WHAT COUNT MAX
    [ "$2" -le "$3" ] || fail "$1: $2 pixels, expected at most $3 (frame $LAST_FRAME)"
}

step() {
    CHECK=$1
    echo "ok   $1"
}

# --- The document ---------------------------------------------------------------------------------

TREE="Part 1, Extrude 1, Sketch 1, Fillet 1, Chamfer 1, Cut 1, Extrude 2, Sketch 2, Hole 1, Part 2, Box 1, Shell 1"
MEASURE_BRACKET="80 x 10 x 40 mm, volume 18857.942 mm3"
MEASURE_SHELL="40 x 20 x 30 mm, volume 7152 mm3"
MASS_L="area 6400 mm2, centre (34, 5, -14)"
MASS_BOX="area 5200 mm2, centre (-50, 10, 0)"
MASS_SHELL="area 7432 mm2, centre (-50, 7.644, 0)"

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

# Reads the measure and mass lines of an item of the object list.
expect_item() { # expect_item NAME MEASURE MASS
    press "$1"
    expect "the measure line of $1" "$2" measure
    expect "the mass line of $1" "$3" mass
}

rm -f "$FILE" "$STL" "$OUT/before.stl"
echo "Solid v0.9 demo; output in $OUT"

# The bracket of demos/v0.4.sh as that script saves it (the app's own format, version 8): the L
# with a fillet, a chamfer, a pocket 4 deep and a hole 6 through; Box 1 shelled with 2 mm walls at
# (-50, 10, 0), its top open.
cat >"$FILE" <<'SOLID'
{
  "format": "solid-document",
  "version": 8,
  "units": "mm",
  "next_id": 11,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xz", "next_ids": [7, 7, 1], "points": [{"id": 1, "at": [0.0, 0.0]}, {"id": 2, "at": [80.0, 0.0]}, {"id": 3, "at": [80.0, 20.0]}, {"id": 4, "at": [20.0, 20.0]}, {"id": 5, "at": [20.0, 40.0]}, {"id": 6, "at": [0.0, 40.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 5}, {"id": 5, "number": 5, "type": "line", "a": 5, "b": 6}, {"id": 6, "number": 6, "type": "line", "a": 6, "b": 1}], "constraints": [], "outlines": [{"id": 1, "curves": [1, 2, 3, 4, 5, 6]}]},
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
    },
    {
      "id": 3,
      "name": "Fillet 1",
      "fillet": {"source": 2, "radius": 3.0, "edges": [[0.0, 5.0, 0.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 4,
      "name": "Chamfer 1",
      "chamfer": {"source": 3, "size": 2.0, "edges": [[10.0, 10.0, -40.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 5,
      "name": "Sketch 2",
      "sketch": {"plane": "xz", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [40.0, 5.0]}, {"id": 2, "at": [60.0, 5.0]}, {"id": 3, "at": [60.0, 15.0]}, {"id": 4, "at": [40.0, 15.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 2, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 10.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [168, 156, 200],
      "visible": true
    },
    {
      "id": 6,
      "name": "Extrude 2",
      "extrude": {"sketch": 5, "height": -4.0, "both": false},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [122, 176, 176],
      "visible": true
    },
    {
      "id": 7,
      "name": "Cut 1",
      "combine": {"mode": "cut", "inputs": [4, 6]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 8,
      "name": "Hole 1",
      "hole": {"source": 7, "diameter": 6.0, "depth": null, "at": {"point": [11.0, 9.999999999999986, -26.0], "normal": [0.0, 1.0, 0.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 9,
      "name": "Box 1",
      "shape": {"type": "box", "width": 40.0, "height": 20.0, "depth": 30.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 10,
      "name": "Shell 1",
      "shell": {"source": 9, "thickness": 2.0, "open": {"point": [-1.0493919108653245, 9.999999999999986, -1.3541426155212264], "normal": [0.0, 1.0, 0.0]}},
      "suppressed": false,
      "position": [-50.0, 10.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    }
  ]
}
SOLID
cp "$FILE" "$OUT/original.solid"
answer=$("$APP" --export-stl "$OUT/before.stl" "$FILE" 2>&1) || fail "the export before the demo failed: $answer"

# --- The demo --------------------------------------------------------------------------------------

CHECK="1 open"
start_app "$FILE"
expect "the title" "inside.solid - Solid" title
# The file above is written by hand as version 8. A newer app saves its own, later version, so
# the baseline for "the document unchanged" is the file as the app first saves it, untouched.
press Save
expect_status "Saved $FILE"
expect "the title" "inside.solid - Solid" title
cp "$FILE" "$OUT/original.solid"
expect "the object list" "$TREE" list_names
expect_item "Hole 1" "$MEASURE_BRACKET" "area 6727.776 mm2, centre (33.751, 4.864, -13.95)"
expect_item "Shell 1" "$MEASURE_SHELL" "$MASS_SHELL"
press Select
deselect
expect_status "Nothing selected"
park
frame opened
SECTION_OFF_VIEW=$VIEW
step "1 open: the bracket ($MEASURE_BRACKET) and the shelled box ($MEASURE_SHELL), area and centre under each"

CHECK="2 section on"
press Section
expect_status "Section on"
expect "the section strip" "Front|-12.5" section_fields
expect "Flip" "off" checkbox_flip
find_view
[ "$VIEW" != "$SECTION_OFF_VIEW" ] || fail "the view did not make room for the section strip"
expect "the title" "inside.solid - Solid" title
park
frame section-front
at_least "the bracket's cap through the pocket" "$(count_of capbrown)" 2000
at_least "the box's cap" "$(count_of capblue)" 300
step "2 Section: on, Front at -12.5 (the middle of everything); caps on the bracket and the box; the document not modified"

CHECK="3 Top at 8"
press Top
press Fit
park
frame top-view-front-section
enter_field 0 Top
expect_status "Section Plane Top"
enter_field 1 8
expect_status "Section Offset 8 mm"
expect "the section strip" "Top|8" section_fields
park
frame section-top-8
CAP_BROWN=$(count_of capbrown)
CAP_BLUE=$(count_of capblue)
at_least "the bracket's cap at 8 seen from the top" "$CAP_BROWN" 8000
at_least "the shell's walls cut at 8" "$CAP_BLUE" 1000
set -- $(pixels litbrown interior)
at_least "the pocket's floor seen through the cap" "$1" 500
POCKET="$(( ($2 + $4) / 2 )) $(( ($3 + $5) / 2 ))"
POCKET_WIDTH=$(( $4 - $2 ))
step "3 Top view, Section Plane Top, Offset 8: the bracket's cap ($CAP_BROWN pixels) with the pocket's floor and the hole in it, the box's walls ($CAP_BLUE pixels)"

CHECK="4 refusals"
enter_field 0 Diagonal
expect_status "Section Plane must be Front, Top or Right"
expect "the section strip" "Top|8" section_fields
enter_field 1 deep
expect_status "Section Offset must be a number"
expect "the section strip" "Top|8" section_fields
step "4 Section Plane Diagonal and Section Offset deep are refused with the reason; the fields go back"

CHECK="5 flip"
rc ui act q='role=check_box name="Flip"' toggle wait=1 >/dev/null || fail "toggling Flip"
expect_status "Section flipped"
expect "Flip" "on" checkbox_flip
park
frame flipped
at_most "cap pixels with the cap facing away" "$(count_of capbrown)" 50
at_least "the bracket's top above the plane" "$(count_of litbrown)" 8000
rc ui act q='role=check_box name="Flip"' toggle wait=1 >/dev/null || fail "toggling Flip"
expect_status "Section flip cleared"
step "5 Flip: the part above 8 mm is kept, no cap faces the eye; Flip again"

CHECK="6 Right at -50"
enter_field 0 Right
enter_field 1 -50
expect "the section strip" "Right|-50" section_fields
press Iso
press Fit
park
frame section-right
at_most "bracket pixels with all of it past the plane" "$(count_of brown)" 0
at_least "the box cut in half" "$(count_of capblue)" 300
step "6 Section Plane Right, Offset -50: the bracket is cut away entirely (background where it was), the box in half"

CHECK="7 wireframe"
enter_field 0 Top
enter_field 1 8
press Top
press Fit
park
press Wireframe
expect_status "Wireframe"
park
frame wireframe
at_most "caps in wireframe" "$(count_of capbrown)" 0
WIRE=$(count_of litbrown)
at_most "filled bracket faces in wireframe" "$WIRE" 3000
press "Shaded Edges"
expect_status "Shaded Edges"
park
frame shaded-again
at_least "the cap back" "$(count_of capbrown)" 8000
step "7 Wireframe: no fill and no cap ($WIRE bracket line pixels); Shaded Edges: as before"

CHECK="8 the pocket's depth"
# The pocket was found on the frame of step 3, with this camera and this section: its floor in
# the middle, a point of the long leg's top a pocket's width to its left. A Front plane at -2 keeps
# both (the pocket runs from z -5 to -15, the leg to -20).
enter_field 0 Front
enter_field 1 -2
press Measure
expect_status "Pick the first point to measure"
set -- $POCKET
click "$1" "$2"
expect_status "Pick the second point to measure"
click $(( $1 - POCKET_WIDTH )) "$2"
expect_end "the measurement" "Face angle 0°. Faces parallel, 4 mm apart" status_text
POCKET_TEXT=$(status_text)
park
frame pocket-measured
step "8 Measure, the pocket's floor, the top beside it: \"$POCKET_TEXT\""

CHECK="9 the wall's thickness"
key Escape
expect_status "Pick the first point to measure"
enter_field 1 0
press Front
press Fit
park
frame front-section-0
WALL=$(middle_of capblue)
set -- $WALL
click "$1" "$2"
expect_status "Pick the second point to measure"
orbit_drag 393
park
frame from-behind
set -- $(middle_of blue)
click "$1" "$2"
expect_end "the measurement" "Face angle 180°. Faces parallel, 2 mm apart" status_text
WALL_TEXT=$(status_text)
park
frame wall-measured
step "9 Front at 0, Front view: the back wall's inside through the cut; orbit 180 degrees; its outside: \"$WALL_TEXT\""

CHECK="10 restart, Escape, Select"
click "$1" "$2"
expect_status "Pick the second point to measure"
key Escape
expect_status "Pick the first point to measure"
press Select
expect_status "Select: click a body to select it"
step "10 a third click starts again, Escape clears, Select leaves Measure"

CHECK="11 area and centre"
expect_item "Extrude 1" "80 x 10 x 40 mm, volume 20000 mm3" "$MASS_L"
expect_item "Box 1" "40 x 20 x 30 mm, volume 24000 mm3" "$MASS_BOX"
expect_item "Shell 1" "$MEASURE_SHELL" "$MASS_SHELL"
expect_item "Hole 1" "$MEASURE_BRACKET" "area 6727.776 mm2, centre (33.751, 4.864, -13.95)"
step "11 area and centre: Extrude 1 $MASS_L, Box 1 $MASS_BOX, Shell 1 $MASS_SHELL (by hand); volumes as before"

CHECK="12 the document unchanged"
press Section
expect_status "Section off"
expect "the title" "inside.solid - Solid" title
press Undo
expect_status "Nothing to undo"
press Save
expect_status "Saved $FILE"
expect "the title" "inside.solid - Solid" title
cmp -s "$FILE" "$OUT/original.solid" || fail "saving after the demo changed the file"
stop_app
answer=$("$APP" --export-stl "$STL" "$FILE" 2>&1) || fail "the export failed: $answer"
cmp -s "$STL" "$OUT/before.stl" || fail "the STL after the demo differs from the one before"
step "12 Section off; not modified, nothing to undo; saved byte for byte as opened; the same STL as before the demo"

stop_app
echo "PASS"
