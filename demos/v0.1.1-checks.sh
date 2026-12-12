#!/bin/sh
# v0.1.1: checks the code review's fixes on a hidden window, each in a fresh app, from the app's
# semantic tree (the `ui` command of the remote control). The regression net for later versions.
#
#   demos/v0.1.1-checks.sh [output-folder]
#
# Needs a release build:  cargo build --release --offline -p solid -p solid-remote-client
# The output folder (default: a fresh temporary one) receives the files, the app logs and a frame
# at each failure. Exits non-zero at the first failed check; always quits the apps it started.
# Never presses Open or Save As, and never Save on a document without a path (each raises a
# native file dialog).
#
# Pointer positions in the view are relative to the view (see "Where the 3D view is" below), with
# the default camera. A box alone sits at the origin: its middle is drawn at about (0, 24) and its
# X arrow passes (102, 56). A cylinder added after it sits at X 55, its X arrow passing (379, 84).

set -u
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.

ROOT=$(cd "$(dirname "$0")/.." && pwd)
. "$ROOT/demos/lib/gate.sh"
APP="$ROOT/target/release/solid"
REMOTE="$ROOT/target/release/solid-remote"
OUT=${1:-}
if [ -z "$OUT" ]; then
    OUT=$(mktemp -d "${TMPDIR:-/tmp}/solid-checks-v0.1.1.XXXXXX") || exit 1
fi
mkdir -p "$OUT" || exit 1
OUT=$(cd "$OUT" && pwd)
SOLID_LOCK_DIR=$(mktemp -d "$OUT/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
PID=""
RUN=0
CHECK="start"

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

# A click at a point of the view (see vxy).
click() {
    set -- $(vxy "$1" "$2")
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

# Pointer down, moves and up at points of the view (see vxy).
pointer_down() {
    set -- $(vxy "$1" "$2")
    rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
    rc mouse k=down x="$1" y="$2" wait=1 >/dev/null || fail "pointer down"
}

pointer_moves() {
    while [ $# -ge 2 ]; do
        set -- $(vxy "$1" "$2") "$@"
        rc mouse k=move x="$1" y="$2" wait=1 >/dev/null || fail "pointer move"
        shift 4
    done
}

pointer_up() {
    set -- $(vxy "$1" "$2")
    rc mouse k=up x="$1" y="$2" wait=1 >/dev/null || fail "pointer up"
}

check() {
    CHECK=$1
}

ok() {
    echo "ok   $CHECK: $1"
}

echo "Solid v0.1.1 checks; output in $OUT"

close_prompt_is_up() {
    rc ui | grep -q 'static_text "Save changes before closing?"'
}

# --- 1 Closing the window with unsaved changes ----------------------------------------------------

check "1 close"
start_app "$OUT/close.solid"
press Box
rc close >/dev/null || fail "asking to close"
retry close_prompt_is_up || fail "the close prompt did not appear"
kill -0 "$PID" 2>/dev/null || fail "the first close of a changed document closed the window"
# The window closes on this press, so its reply may never come: the exit is the answer.
rc ui act q='role=button name="Do Not Save"' press >/dev/null 2>&1
expect_exit "Do Not Save did not close the window"
[ -e "$OUT/close.solid" ] && fail "closing wrote the file"
start_app "$OUT/close-clean.solid"
rc close >/dev/null || fail "asking to close"
expect_exit "an unchanged document did not close at once"
ok "a changed document asks before closing; an unchanged one closes at once"

# --- 3 One discard confirmation --------------------------------------------------------------------

check "3 discard"
start_app "$OUT/discard.solid"
press Box
press New
expect_status "This document has unsaved changes. Click New again to discard them"
rc close >/dev/null || fail "asking to close"
retry close_prompt_is_up || fail "the close prompt did not appear"
press Cancel
press New
expect_status "This document has unsaved changes. Click New again to discard them"
expect "the object list" "Part 1, Box 1" list_names
press New
expect "the object list" "" list_names
expect "the title" "Untitled - Solid" title
ok "opening and cancelling the close prompt disarms New; only New straight after New discards"

# --- 2 Save keeps the path it was given ------------------------------------------------------------

check "2 save path"
mkdir -p "$OUT/save-path" || fail "making a folder"
printf '{"format": "solid-document", "version": 1, "units": "mm", "next_id": 1, "items": []}\n' >"$OUT/save-path/bracket"
printf 'another file\n' >"$OUT/save-path/bracket.solid"
start_app "$OUT/save-path/bracket"
expect "the title" "bracket - Solid" title
press Box
press Save
expect "the title" "bracket - Solid" title
grep -q '"Box 1"' "$OUT/save-path/bracket" || fail "the file named on the command line was not written"
[ "$(cat "$OUT/save-path/bracket.solid")" = "another file" ] || fail "Save wrote bracket.solid"
ok "a file without an extension is saved under its own name; bracket.solid is untouched"

# --- 4 A field commits only what was typed ---------------------------------------------------------

check "4 field"
start_app "$OUT/field.solid"
press Cylinder
enter_field 1 12.34567
expect_status "Radius 12.346 mm"
expect_field 1 radius 12.34567
press Save
expect "the title" "field.solid - Solid" title
cp "$OUT/field.solid" "$OUT/field-saved.solid"
node=$(field_node 1)
rc ui act node="$node" focus wait=1 >/dev/null || fail "focusing the radius"
click 0 -284.6
expect "the title" "field.solid - Solid" title
press Save
expect_status "Saved $OUT/field.solid"
cmp -s "$OUT/field.solid" "$OUT/field-saved.solid" || fail "leaving the field changed the saved document"
grep -q '"radius": 12.34567' "$OUT/field.solid" || fail "the radius is not stored as typed"
press "Cylinder 1"
press Undo
expect_field 1 radius 15
ok "radius 12.34567 is stored as typed; focusing the field and leaving changes nothing; one Undo takes the typing back"

# --- 11 Shortcuts outside text fields; Return and Escape in a field --------------------------------

check "11 shortcuts"
start_app "$OUT/keys.solid"
press Box
key KeyZ logo=1
expect "the object list" "" list_names
key KeyZ logo=1 shift=1
expect "the object list" "Part 1, Box 1" list_names
press "Box 1"
key KeyD logo=1
expect "the object list" "Part 1, Box 1, Part 2, Box 1 copy" list_names
enter_field 1 50
expect_field 1 width 50
key KeyZ logo=1
expect_field 1 width 40
type_field 1 77
key Escape
expect_status "Edit cancelled"
expect_field 1 width 40
key KeyZ logo=1
expect "the object list" "Part 1, Box 1" list_names
press "Box 1"
node=$(field_node 0)
rc ui act node="$node" focus wait=1 >/dev/null || fail "focusing the name"
key KeyQ
key Delete
expect "the object list" "Part 1, Box 1" list_names
ok "Cmd-Z, Cmd-Shift-Z and Cmd-D right after toolbar and list clicks; Return commits and Escape restores, then shortcuts work; keys typed in a field stay in it"

# --- B Every command reports in the status bar -----------------------------------------------------

check "B status"
start_app "$OUT/status.solid"
press Sphere
expect_status "Added Sphere 1"
enter_field 0 Ball
expect_status "Renamed to Ball"
enter_field 2 12.5
expect_status "Position X 12.5 mm"
enter_field 5 -45
expect_status "Rotation X -45 degrees"
node=$(rc ui find role=check_box nth=0 | sed -n 's/^#\([0-9a-f]*\) .*/\1/p')
rc ui act node="$node" toggle wait=1 >/dev/null || fail "hiding"
expect_status "Hidden Part 1"
node=$(rc ui find role=check_box nth=0 | sed -n 's/^#\([0-9a-f]*\) .*/\1/p')
rc ui act node="$node" toggle wait=1 >/dev/null || fail "showing"
expect_status "Shown Part 1"
press Ball
expect_status "Selected Ball"
ok "add, rename, typed position and rotation, hide, show and select each say what they did"

# --- 5 A handle drag owns the document until release -----------------------------------------------

check "5 drag"
start_app "$OUT/drag.solid"
press Box
press Cylinder
press Move
pointer_down 332.1 74.29
pointer_moves 323.1 71.61 305.11 66.26 278.13 58.23
expect_field 3 "position X" 43
press Undo
key KeyZ logo=1
press Delete
expect_field 3 "position X" 43
expect "the object list" "Part 1, Box 1, Part 2, Cylinder 1" list_names
pointer_moves 242.15 47.53 215.17 39.5 188.18 31.47
pointer_up 188.18 31.47
expect_field 3 "position X" 23
press Undo
expect_field 3 "position X" 55
press Undo
expect "the object list" "Part 1, Box 1" list_names
ok "Undo, Cmd-Z and Delete are ignored while an arrow is held; the whole drag is one undo step"

# --- 13 The release position counts ----------------------------------------------------------------

check "13 release"
start_app "$OUT/release.solid"
press Box
press Move
pointer_down 98.78 53.93
pointer_up 53.81 40.54
expect_field 4 "position X" -10
press Undo
expect_field 4 "position X" 0
ok "a press on the X arrow and a release 35 points away with no move between moves the box -10 mm"

# --- 12 A drag that ends where it began changes nothing --------------------------------------------

check "12 drag back"
start_app "$OUT/back.solid"
press Box
press Move
pointer_down 98.78 53.93
pointer_moves 80.79 48.57 53.81 40.54 80.79 48.57 98.78 53.93
pointer_up 98.78 53.93
expect_field 4 "position X" 0
expect "the title" "back.solid * - Solid" title
press Undo
expect "the object list" "" list_names
ok "an arrow dragged away and back records no undo step: one Undo removes the box"

# --- 9 An end-on handle is hidden and a press there does not orbit ---------------------------------

check "9 end-on"
start_app "$OUT/endon.solid"
press Box
press Move
press Front
expect_status "Front view"
pointer_down 0 0
pointer_moves 13.6 -13.6 40.7 -13.6 67.8 -13.6 94.9 -13.6
pointer_up 94.9 -13.6
expect_field 4 "position X" 0
expect_field 6 "position Z" 0
[ "$(status_text)" = "Orbited view" ] && fail "a press where the end-on Z arrow would be orbited the camera"
ok "in Front view a drag from the box's middle (the end-on Z arrow) neither orbits nor moves it"

# --- 8 Picking matches drawing ---------------------------------------------------------------------

check "8 pick"
start_app "$OUT/pick.solid"
press Cylinder
press Box
enter_field 2 60
press Right
key Escape
expect_status "Nothing selected"
click 0 -13.6
expect_status "Selected the right of Box 1"
key Escape
# Only perspective zoom can bring the near clip plane inside the box.
press Perspective
expect_status "Perspective view"
for i in 1 2 3 4 5 6; do
    set -- $(vxy 0 0)
    rc mouse k=scroll x="$1" y="$2" dy=-240 wait=1 >/dev/null || fail "zooming"
done
click 0 -13.6
expect_status "Selected the wall of Cylinder 1"
ok "from inside the box (Right view, zoomed in) a click selects the cylinder behind it"
key Escape
press Perspective
expect_status "Parallel view"
click 0 -13.6
expect_status "Selected the right of Box 1"
ok "returning to parallel projection views the box from outside again"


# --- 14 New resets the camera ----------------------------------------------------------------------

check "14 camera"
start_app "$OUT/camera.solid"
press Box
enter_field 4 600
press Fit
press New
press New
press Box
press Select
key Escape
click 0 24.4
expect_status "Selected Box 1 edge (front / top)"
ok "after a box at X 600 was fitted, New then Box shows the new box where a new document has it"

# --- A A new body is never added out of sight ------------------------------------------------------

check "A framing"
start_app "$OUT/framing.solid"
press Cone
press Sphere
press Torus
press Select
key Escape
click 149.1 176.2
expect_status "Selected the wall of Torus 1"
ok "the third body (a torus at X 121, partly outside the default view) is framed and can be clicked"

stop_app
check "Escape cancels Move and Rotate"
start_app "$OUT/cancel-transform.solid"
press Box
press Cylinder
press Move
pointer_down 332.1 74.29
pointer_moves 323.1 71.61 305.11 66.26 278.13 58.23
expect_field 3 "position X" 43
rc grab out="$OUT/move-held.png" >/dev/null || fail "frame during Move"
key Escape
expect_field 3 "position X" 55
pointer_moves 242.15 47.53 215.17 39.5
pointer_up 188.18 31.47
expect_field 3 "position X" 55
rc grab out="$OUT/move-cancelled.png" >/dev/null || fail "frame after Escape"

pointer_down 332.1 74.29
pointer_moves 323.1 71.61 305.11 66.26 278.13 58.23 242.15 47.53 215.17 39.5
pointer_up 188.18 31.47
expect_field 3 "position X" 23
press Rotate
pointer_down 168.16 68.67
pointer_moves 182.7 29.55 191.87 -12.61 194.45 -52.79 192.21 -87.85 183.77 -117.56 168.07 -138.97
expect_field 6 "rotation X" 90
rc grab out="$OUT/rotate-held.png" >/dev/null || fail "frame during Rotate"
key Escape
expect_field 6 "rotation X" 0
pointer_up 168.07 -138.97
expect_field 6 "rotation X" 0
rc grab out="$OUT/rotate-cancelled.png" >/dev/null || fail "frame after Escape"
press Undo
expect_field 3 "position X" 55
press Undo
expect "the object list" "Part 1, Box 1" list_names
ok "Escape restores the placement before release and leaves history intact"

demo_passed
