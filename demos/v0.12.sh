#!/bin/sh
# v0.12 "Views and dimensions", on a hidden Metal window. Usage: demos/v0.12.sh [output-folder]
# Build with cargo build --release --offline -p solid -p solid-remote-client.
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
FIRST_ROW_Y=3
OUT=${1:-}
[ -n "$OUT" ] || OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.12.XXXXXX")
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
FILE="$OUT/plate.solid"
PID=""
CHECK="start"
RUN=0

rc() { "$REMOTE" "$PID" "$@"; }

stop_app() {
    [ -n "$PID" ] || return 0
    if ps -p "$PID" >/dev/null; then
        rc quit >/dev/null || return 1
        deadline=$(demo_deadline)
        while demo_waiting "$deadline"; do
            ps -p "$PID" >/dev/null || break
            sleep 0.1
        done
        if ps -p "$PID" >/dev/null; then
            echo "FAIL: app $PID is still running after remote quit" >&2
            return 1
        fi
    fi
    wait "$PID" || true
    PID=""
}

trap 'stop_app' EXIT
trap 'stop_app; exit 130' INT TERM

fail() {
    echo "FAIL [$CHECK]: $*" >&2
    if [ -n "$PID" ]; then
        rc ui >"$OUT/failed-ui.txt" 2>&1 || true
        rc grab out="$OUT/failed.png" >/dev/null 2>&1 || true
    fi
    exit 1
}

start_app() {
    RUN=$((RUN + 1))
    MAKEPAD_HIDE_WINDOWS=1 "$APP" --remote "$FILE" >"$OUT/app-$RUN.log" 2>&1 &
    PID=$!
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        if rc ui find role=canvas >/dev/null 2>&1; then return; fi
        sleep 0.1
    done
    fail "window did not appear; see $OUT/app-$RUN.log"
}


expect_status() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        got=$(status_text)
        case "$got" in *"$1"*) return ;; esac
        sleep 0.1
    done
    fail "status '$got' does not contain '$1'"
}

press() {
    answer=$(rc ui act q="role=button name=\"$1\"" press wait=1 2>&1) || fail "pressing $1: $answer"
    case "$answer" in handled:*) ;; *) fail "pressing $1: $answer" ;; esac
}

field() {
    rc ui find role=text_field nth="$1" | sed -n 's/^#[0-9a-f]* text_field ="\([^"]*\)".*/\1/p' | head -n 1
}

enter_field() {
    node=$(rc ui find role=text_field nth="$1" | sed -n 's/^#\([0-9a-f]*\) text_field .*/\1/p' | head -n 1)
    old=$(field "$1")
    [ -n "$node" ] || fail "no text field $1"
    rc ui type node="$node" t="$2" from=0 to=${#old} >/dev/null || fail "typing into field $1"
    rc key c=ReturnKey wait=1 >/dev/null || fail "Return"
}

find_view() {
    VIEW=$(rc ui find role=canvas | awk '{
        for (i = 1; i < NF; i++)
            if ($i ~ /^[0-9.]+,[0-9.]+$/ && $(i+1) ~ /^[0-9.]+x[0-9.]+$/) {
                split($i, at, ","); split($(i+1), size, "x"); print at[1], at[2], size[1], size[2]; exit
            }
    }')
    [ -n "$VIEW" ] || fail "no viewport rectangle"
}


click() {
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "move to $1 $2"
    rc mouse k=click x="$1" y="$2" wait=1 shift="${3:-0}" >/dev/null || fail "click at $1 $2"
}

park() {
    set -- $VIEW
    rc mouse k=move x=$(($1 + $3 - 20)) y=$(($2 + $4 - 20)) wait=1 >/dev/null || fail "park pointer"
}

frame() {
    rc grab out="$OUT/$1.png" >/dev/null || fail "grabbing $1"
}

# All bodies fit inside [-40,-6,-27.5] to [40,22,27.5]. In Top, the orbit target is (0,8,0).
# Sketch on Face looks down -Y with the same magnification as perspective at the top (Y 10).
top_xy() {
    awk -v view="$VIEW" -v x="$1" -v z="$2" -v y="$3" '
        BEGIN {
            split(view, a); h=a[4]; pi=atan2(0,-1); t=16*pi/180;
            dist=sqrt(80^2+28^2+55^2)*0.54/sin(t)
            k=h/(2*(sin(t)/cos(t))*(dist+8-y))
            printf "%d %d\n", a[1]+a[3]/2+x*k+0.5, a[2]+h/2+z*k+0.5
        }'
}

iso_xy() {
    python3 -I - "$VIEW" "$@" <<'PY'
import math, sys
vx, vy, vw, vh = map(float, sys.argv[1].split())
x, y, z = map(float, sys.argv[2:])
t = math.radians(16)
d = math.hypot(80, 28, 55) * 0.54 / math.sin(t)
s, c = math.sin(0.6155), math.cos(0.6155)
y -= 8
across = (x - z) / math.sqrt(2)
along = (x + z) / math.sqrt(2)
up = y * c - along * s
k = vh / (2 * math.tan(t) * d)
print(round(vx + vw / 2 + across * k), round(vy + vh / 2 - up * k))
PY
}

# The view is read where it is at each click: a sketch's toolbars can take another row when the
# window does not hold their buttons (toolwrap1), as with Circle's "Diameter" in a sketch on a part.
top_click() { find_view; click $(top_xy "$1" "$2" 10) "${3:-0}"; }
top_double_click() {
    find_view
    set -- $(top_xy "$1" "$2" 10)
    rc mouse k=dblclick x="$1" y="$2" wait=1 >/dev/null || fail "double-click at $1 $2"
}

# Read the remote's RGB(A) PNG directly, including PNG scanline filters.
pixels() {
    python3 -I - "$OUT" "$VIEW" "$@" <<'PY'
import math, pathlib, struct, sys, zlib
out = pathlib.Path(sys.argv[1])
vx, vy, vw, vh = map(int, sys.argv[2].split())
mode, *args = sys.argv[3:]

def png(name):
    data = (out / (name + ".png")).read_bytes()
    pos, parts = 8, []
    while pos < len(data):
        n, tag = struct.unpack_from(">I4s", data, pos)
        chunk = data[pos+8:pos+8+n]
        if tag == b"IHDR":
            w, h, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
        if tag == b"IDAT":
            parts.append(chunk)
        pos += n + 12
    assert depth == 8 and color in (2, 6) and not interlace
    bpp = 4 if color == 6 else 3
    stride = w * bpp
    raw = zlib.decompress(b"".join(parts))
    prev, rows = bytearray(stride), []
    for y in range(h):
        start = y * (stride + 1)
        fil, row = raw[start], bytearray(raw[start+1:start+1+stride])
        if fil:
            for x in range(stride):
                a = row[x-bpp] if x >= bpp else 0
                b = prev[x]
                c = prev[x-bpp] if x >= bpp else 0
                if fil == 4:
                    p = a + b - c
                    f = min((a, b, c), key=lambda q: abs(p-q))
                else:
                    f = (a, b, (a+b)//2)[fil-1]
                row[x] = (row[x] + f) & 255
        rows.append(row)
        prev = row
    return lambda x, y: tuple(rows[y][x*bpp:x*bpp+3])

def plate(r, g, b):
    return r - b >= 18 and r - g >= 7

def sketch(r, g, b):
    return r < 65 and 75 < g < 145 and b > 190

def guide(r, g, b):
    return r == g == b and 148 <= r <= 158

def teal(r, g, b):
    return r < 30 and 125 <= g <= 195 and 130 <= b <= 200 and abs(g-b) < 22

def boss(r, g, b):
    return 25 <= b - r <= 60 and b - g >= 12

def near(pic, test, x, y, tol):
    return any(test(*pic(px, py))
               for px in range(x-tol, x+tol+1) for py in range(y-tol, y+tol+1))

if mode == "hole":
    cx, cy, ex, _ = map(int, args)
    radius = ex - cx
    before, after = png("hole-rim"), png("sketch-over-hole")
    aperture = aligned = 0
    for i in range(48):
        theta = math.tau * i / 48
        def at(r):
            return round(cx+r*math.cos(theta)), round(cy+r*math.sin(theta))
        aperture += not plate(*before(*at(radius-4))) and plate(*before(*at(radius+3)))
        aligned += near(after, sketch, *at(radius), 2)
    assert aperture >= 44, f"only {aperture}/48 rays had open air up to the hole rim"
    assert aligned >= 44, f"only {aligned}/48 rays hit the circle at the hole rim"
    print(f"{aperture}/48 open to the rim and {aligned}/48 at the circle outline")
elif mode == "axis":
    name, dpi = args[0], int(args[1])
    pic = png(name)
    weights = []
    for y in range((vy + 22)*dpi, (vy + 170)*dpi):
        # Above the plate, sum the green axis ink across each row, relative to the grid.
        row = [g-r for r, g, b in (pic(x, y) for x in range((vx+vw//3)*dpi, (vx+2*vw//3)*dpi))]
        x = row.index(max(row))
        if row[x] < 22 or not 6 <= x < len(row)-6:
            continue
        background = (row[x-5] + row[x+5])/2
        weights.append(sum(max(0, ink-background) for ink in row[x-3:x+4]))
    weights.sort()
    assert len(weights) >= 100*dpi, "green axis missing above the plate"
    low, high = weights[len(weights)//10], weights[9*len(weights)//10]
    # 1.4 points of green ink at 75% opacity; allow for the underlying grid.
    assert 100*dpi <= low <= high <= 135*dpi, f"uneven axis ink at {dpi}x: {low}..{high}"
elif mode == "guides":
    before, after = png("rectangle-undimensioned"), png("dimensioned-rectangle")
    for i in range(0, len(args), 2):
        x, y = map(int, args[i:i+2])
        assert not near(before, guide, x, y, 1), f"gray stroke already present at {x}, {y}"
        assert near(after, guide, x, y, 2), f"missing dimension stroke near {x}, {y}"
else:
    def cap(r, g, b):
        return abs(r-86) <= 2 and abs(g-74) <= 2 and abs(b-57) <= 2
    mask = {"arrow": teal, "boss": boss, "cap": cap}[mode]
    pic = png(args[0])
    hit = [(x,y) for y in range(vy+1,vy+vh-1) for x in range(vx+1,vx+vw-1) if mask(*pic(x,y))]
    if mode == "arrow":
        assert len(hit) > 25, f"only {len(hit)} section handle pixels"
        # Front-section normal in Iso points down and left. Grab its cone.
        tip = sorted(hit)[:14]
        print(round(sum(x for x,y in tip)/len(tip)), round(sum(y for x,y in tip)/len(tip)))
    else:
        print(len(hit), round(sum(x for x,y in hit)/max(1,len(hit))))
PY
}

# Open returns before all visible roots have been drawn and fitted. Sample the
# first fitted picture; an uneven stroke on that picture is an immediate failure.
check_fitted_axis() {
    deadline=$(demo_deadline)
    while demo_waiting "$deadline"; do
        frame "$1"
        if reason=$(pixels axis "$1" "$2" 2>&1); then return; fi
        case "$reason" in
            *"green axis missing above the plate") ;;
            *) fail "$reason" ;;
        esac
        sleep 0.1
    done
    fail "green axis missing above the plate at ${2}x after Open"
}

# A 16 mm plate with an off-centre 12 mm through-hole and a 12 mm boss. The boss is
# turned 25 degrees in plan to give On Face a genuinely oblique side to pick.
cat >"$FILE" <<'SOLID'
{
  "format": "solid-document",
  "version": 9,
  "units": "mm",
  "next_id": 4,
  "items": [
    {"id": 1, "name": "Plate stock", "shape": {"type": "box", "width": 80, "height": 16, "depth": 55}, "position": [0, 0, 0], "rotation": [0, 0, 0], "color": [204, 176, 136], "visible": true},
    {"id": 2, "name": "Plate", "hole": {"source": 1, "diameter": 12, "depth": null, "at": {"point": [-24, 8, 11], "normal": [0, 1, 0]}}, "suppressed": false, "position": [0, 2, 0], "rotation": [0, 0, 0], "color": [204, 176, 136], "visible": true},
    {"id": 3, "name": "Boss", "shape": {"type": "box", "width": 14, "height": 12, "depth": 14}, "position": [20, 16, -8], "rotation": [0, 25, 0], "color": [138, 160, 186], "visible": true}
  ]
}
SOLID

echo "Solid v0.12 demo; output in $OUT"

CHECK="sketch over the hole"
start_app
expect_status "Opened plate.solid"
press Plate
. "$ROOT/demos/lib/measure.sh"
deadline=$(demo_deadline)
while demo_waiting "$deadline"; do
    measure | grep -q '80 x 16 x 55' && break
    sleep 0.1
done
measure | grep -q '80 x 16 x 55' || fail "plate did not build"
press Top
expect_status "Top view"
find_view
click $(top_xy -7 10 8)
press "Sketch on Face"
find_view
rc ui find q='role=static_text text="Sketch on the top of Plate stock"' | grep -q 'Sketch on the top of Plate stock' || fail "sketch plane is not the plate top"
press Circle
expect_status "Circle: click the centre"
# Circle's "Diameter" can give the sketch's toolbar another row (toolwrap1): the hole's picture
# is taken with the view where the circle will be drawn, so that the two pictures line up.
find_view
park
frame hole-rim
top_click -24 11
top_click -18 11
expect_status "Outline added: 1 coincident. Snapped to the part"
park
frame sketch-over-hole
proof=$(pixels hole $(top_xy -24 11 10) $(top_xy -18 11 10)) || fail "circle and hole pixel check"
echo "ok   sketch circle over the through-hole ($proof)"

CHECK="rectangle dimension strokes"
press Rectangle
expect_status "Rectangle: click the first corner"
top_click -35 19
top_click 34 -19
expect_status "Outline added: 2 horizontal, 2 vertical"
press Pick
park
frame rectangle-undimensioned
top_click -6 19
press Dimension
expect_status "Dimension added"
rc ui find q='role=button name="Length 1 = 69 mm"' | grep -q 'Length 1 = 69 mm' || fail "missing width dimension"
top_click 34 6
press Dimension
expect_status "Dimension added"
rc ui find q='role=button name="Length 2 = 38 mm"' | grep -q 'Length 2 = 38 mm' || fail "missing height dimension"
park
frame dimensioned-rectangle
# Both dimension lines, their witness lines, and the four pairs of arrow wings.
pixels guides $(top_xy -15 25 10) $(top_xy -35 22 10) $(top_xy 34 22 10) \
    $(top_xy -33.5 24.37 10) $(top_xy -33.5 25.63 10) \
    $(top_xy 32.5 24.37 10) $(top_xy 32.5 25.63 10) \
    $(top_xy 38.56 -9 10) $(top_xy 36.28 -19 10) $(top_xy 36.28 19 10) \
    $(top_xy 37.93 -17.5 10) $(top_xy 39.19 -17.5 10) \
    $(top_xy 37.93 17.5 10) $(top_xy 39.19 17.5 10) || fail "rectangle guide pixels"
top_double_click -0.5 25
rc ui find q='role=static_text text="Length 1 = 69 mm"' | grep -q 'Length 1 = 69 mm' || fail "width label pick"
echo "ok   69 by 38 rectangle with witnesses, both arrowheads and the original number pick"

CHECK="eight driving dimensions"
dimension() {
    top_click "$1" "$2"
    if [ "$#" = 4 ]; then top_click "$3" "$4" 1; fi
    press Dimension
    expect_status "Dimension added"
}
dimension -30 11
dimension -24 11 -35 -8
dimension -24 11 10 19

press Circle
expect_status "Circle: click the centre"
top_click 6 -7
top_click 10 -7
expect_status "Added closed outline"
press Pick
dimension 10 -7
dimension 6 -7 24 -19

press Centreline
top_click -16 -13
top_click -6 -9
expect_status "Centreline added"
top_click -6 -9
top_click -3 -3
expect_status "Centreline added"
press Pick
dimension -11 -11 -4.5 -6
dimensions=$(rc ui find role=button | awk '/button "(Length|Distance|Radius|Angle|Diameter) .* = / { n++ } END { print n+0 }')
[ "$dimensions" = 8 ] || fail "expected eight driving dimensions, found $dimensions"
park
frame eight-dimensions
press "Finish Sketch"
expect_status "Sketch 1"
press Save
expect_status "Saved $FILE"
cp "$FILE" "$OUT/before-looking.solid"
stop_app
echo "ok   eight driving dimensions including diameter, distance and angle; sketch saved"

# Reopen to establish an empty undo history before exercising the ways of looking.
CHECK="six standard views"
start_app
expect_status "Opened plate.solid"
find_view
park
check_fitted_axis toolbar 1
rc ui find role=button | awk -v row_y="$FIRST_ROW_Y" '
    BEGIN { row = "^[0-9]+," row_y "$" }
    {
        for (i=1; i<NF; i++) if ($i ~ row) {
            split($i, at, ","); split($(i+1), size, "x")
            buttons++
            if (size[1]<1 || at[1]+size[1]>1320) bad=1
        }
    }
    END { exit (bad || buttons!=29) }
' || fail "all 29 first-row button bounds must fit the 1320-point window"
view_center=$(echo "$VIEW" | awk '{ print $1+$3/2 }')
for view in Front Back Top Bottom Right Left; do
    press "$view"
    expect_status "$view view"
    frame "$view"
    set -- $(pixels boss "$view")
    case "$view" in
        Front|Top|Right) [ "$1" -gt 1300 ] && [ "$2" -gt "$view_center" ] || fail "$view boss pixels: $*" ;;
        Back|Left) [ "$1" -gt 1300 ] && [ "$2" -lt "$view_center" ] || fail "$view boss pixels: $*" ;;
        Bottom) [ "$1" -lt 150 ] || fail "$view ought to show plate underside covering the boss: $*" ;;
    esac
done
echo "ok   six opposite views, verified by which side shows the boss; all toolbar buttons fit"

CHECK="section handle and live offset"
press Iso
expect_status "Isometric view"
press Section
expect_status "Section on"
find_view
[ "$(field 0)" = Front ] && [ "$(field 1)" = 0 ] || fail "expected Front section at 0"
park
frame section-before
set -- $(pixels arrow section-before)
grab_x=$1
grab_y=$2
rc mouse k=move x="$grab_x" y="$grab_y" wait=1 >/dev/null
rc mouse k=down x="$grab_x" y="$grab_y" wait=1 >/dev/null
rc mouse k=move x=$((grab_x - 48)) y=$((grab_y + 28)) wait=1 >/dev/null
live_offset=$(field 1)
awk -v offset="$live_offset" 'BEGIN { exit !(offset > 4 && offset < 24) }' || fail "live offset is $live_offset"
expect_status "Section Offset $live_offset mm"
frame section-drag-live
rc mouse k=up x=$((grab_x - 48)) y=$((grab_y + 28)) wait=1 >/dev/null
[ "$(field 1)" = "$live_offset" ] || fail "offset moved again on release"
park
frame section-dragged
set -- $(pixels cap section-before) $(pixels cap section-dragged)
[ "$1" -gt 2000 ] && [ "$3" -gt 2000 ] && [ "$2" -gt $(( $4 + 15 )) ] || fail "cut did not follow the offset: $*"
echo "ok   Section arrow moved Front from 0 to $live_offset mm while held, with cap following"

CHECK="Escape restores the section at the start of the drag"
set -- $(pixels arrow section-dragged)
rc mouse k=down x="$1" y="$2" wait=1 >/dev/null
rc mouse k=move x=$(($1 + 40)) y=$(($2 - 20)) wait=1 >/dev/null
[ "$(field 1)" != "$live_offset" ] || fail "second drag did not move the offset"
frame section-before-escape
rc key c=Escape wait=1 >/dev/null
[ "$(field 1)" = "$live_offset" ] || fail "Escape left the offset at $(field 1), expected $live_offset"
rc mouse k=move x=$(($1 + 64)) y=$(($2 - 32)) wait=1 >/dev/null
rc mouse k=up x=$(($1 + 64)) y=$(($2 - 32)) wait=1 >/dev/null
[ "$(field 1)" = "$live_offset" ] || fail "release resumed the cancelled drag"
park
frame section-restored
[ "$(pixels cap section-restored)" = "$(pixels cap section-dragged)" ] || fail "Escape did not restore the cut"
echo "ok   Escape restored the cut and its offset through pointer release"

CHECK="section on an oblique face"
press "On Face"
expect_status "Pick a flat face for Section"
set -- $VIEW
click $(($1 + 20)) $(($2 + 20))
expect_status "Pick a flat face for Section"
boss_face=$(python3 -I - <<'PY'
from math import cos, radians, sin
a = radians(25)
print(20 + 7*sin(a), 16, -8 + 7*cos(a))
PY
)
click $(iso_xy $boss_face)
expect_status "Section on face"
[ "$(field 0)" = Face ] && [ "$(field 1)" = 8.201903 ] || fail "the 25° face plane fields are $(field 0) | $(field 1)"
park
frame section-on-face
set -- $(pixels cap section-on-face)
[ "$1" -gt 2000 ] || fail "oblique section did not cap the plate: $*"
press Section
expect_status "Section off"
echo "ok   On Face aligned to the boss's 25° side; the oblique cut capped the plate"

CHECK="point to face height"
press Top
expect_status "Top view"
find_view
press Measure
expect_status "Pick the first point to measure"
click $(top_xy 20 -8 8)
expect_status "Pick the second point to measure"
click $(top_xy 31 10 8)
expect_status "12 mm. Face angle 0°. Faces parallel, 12 mm apart"
park
frame boss-height
echo "ok   boss height 12 mm square to the plate despite a slanted pick-to-pick distance"

CHECK="nonparallel measurement"
rc key c=Escape wait=1 >/dev/null
expect_status "Pick the first point to measure"
click $(top_xy 20 -8 8)
expect_status "Pick the second point to measure"
press Iso
expect_status "Isometric view"
click $(iso_xy $boss_face)
expect_status "Face angle 90°"
measurement=$(status_text)
case "$measurement" in *": 0 mm. Face angle 90°") ;; *) fail "the top and its adjoining side should touch: $measurement" ;; esac
park
frame nonparallel-distance
press Select
echo "ok   the boss top meets its side at zero distance and 90 degrees"

CHECK="document bytes and undo"
title=$(rc ui find role=window)
case "$title" in *'"plate.solid - Solid"'*) ;; *) fail "changed document title: $title" ;; esac
press Undo
expect_status "Nothing to undo"
press Save
expect_status "Saved $FILE"
cmp "$FILE" "$OUT/before-looking.solid" || fail "view changes altered the saved document"
stop_app
echo "ok   no undo step or modified title, saved document byte for byte the same"

CHECK="the slightly tilted plate axis has even weight at both pixel scales"
FILE="$ROOT/samples/plate.solid"
for dpi in 1 2; do
    MAKEPAD_WINDOW="1320x820@${dpi}" start_app
    expect_status "Opened plate.solid"
    find_view
    park
    check_fitted_axis "plate-axis-${dpi}x" "$dpi"
    stop_app
done
echo "ok   the plate axis has even weight at 1x and 2x"
demo_passed
