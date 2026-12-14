# The versioned demos live one directory below the repository root.
export SOLID_TEST_HANG_SECONDS
SOLID_TEST_HANG_SECONDS=$(cat "$(dirname "$0")/../tools/gate/hang-seconds")
demo_deadline() { echo $(( $(date +%s) + SOLID_TEST_HANG_SECONDS )); }
demo_waiting() { [ "$(date +%s)" -lt "$1" ]; }

# A demo passes only when it has said so (decision N-095): its last act is `demo_passed`, which
# prints the line "PASS <name>" (`PASS v0.12`) and nothing comes after it; no other line of a
# demo or of its helpers prints a line that begins so (app/src/tests/demo_lines.rs). Whether a
# demo passed is decided in one place, `demo_verdict` (demos/lib/verdict.sh): status 0 and that
# last line, both.
. "$(dirname "$0")/lib/verdict.sh"

# A label of the window read by what it is: the static text whose widget path ends in the name
# given (`status`, `hint`, `sketch_status`), wherever the window puts it (review AS, ruling 3: a
# status read at a fixed point, 11,789, was lost when the bar's first line moved). `rc` is the
# demo's own call to the remote control, defined before the first read.
demo_label() {
    rc ui find path="$1" state=visible | awk '/^#[0-9a-f]+ static_text "/ { sub(/^[^"]*"/, ""); sub(/" -?[0-9]+,-?[0-9]+ [0-9]+x[0-9]+( .*)?$/, ""); print; exit }'
}
# The status bar's text: the one function every demo reads the status with.
status_text() { demo_label status; }
demo_name=$(basename "$0" .sh)
demo_passed() {
    demo_last=$?
    if [ "$demo_last" -ne 0 ]; then
        echo "FAIL $demo_name: its last step ended with status $demo_last"
        exit 1
    fi
    echo "PASS $demo_name"
    exit 0
}

# A demo run without an output folder works in a folder of its own that mktemp makes under the
# temporary directory, and `demo_verdict` judges it: a demo that passed has its folder removed
# (and says so instead of naming it); a demo that did not, or was interrupted, keeps it and
# says where. Given a folder, a demo leaves it to whoever gave it.
if [ "$#" -eq 0 ] && [ -z "${SOLID_DEMO_OWN_FOLDER:-}" ]; then
    demo_own=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-$demo_name.XXXXXX") || exit 1
    SOLID_DEMO_OWN_FOLDER=$demo_own/output
    mkdir "$SOLID_DEMO_OWN_FOLDER" || exit 1
    export SOLID_DEMO_OWN_FOLDER
    trap 'echo "STOPPED $demo_name: it was interrupted. Its output is kept in $SOLID_DEMO_OWN_FOLDER"; exit 130' INT TERM
    # Every spelling of the folder's path that a demo may print is shown as its words.
    demo_logical=$(cd "$demo_own" && pwd)
    demo_physical=$(cd "$demo_own" && pwd -P)
    # The demo's lines pass through as they come; the last is held back until the end, and
    # the folder's path is written as words, since the folder goes if the demo passes.
    { demo_status=0; sh "$0" "$SOLID_DEMO_OWN_FOLDER" || demo_status=$?; echo "$demo_status" > "$demo_own/status"; } | awk -v own="$demo_own" -v logical="$demo_logical" -v physical="$demo_physical" \
        -v words="(the demo's own folder)" -v last="$demo_own/last-line" '
        function plain(line,    forms, i, at) {
            forms[1] = own; forms[2] = logical; forms[3] = physical
            for (i = 1; i <= 3; i++) {
                while ((at = index(line, forms[i])) > 0) {
                    line = substr(line, 1, at - 1) words substr(line, at + length(forms[i]))
                }
            }
            gsub(/\(the demo.s own folder\)\/output/, words, line)
            return line
        }
        { if (NR > 1) { print plain(held); fflush() } held = $0 }
        END { if (NR > 0) print held > last }'
    if demo_verdict "$demo_name" "$(cat "$demo_own/status" 2>/dev/null || echo 1)" "$demo_own/last-line"; then
        rm -rf "$demo_own"
        echo "The demo passed, so its own folder, with its frames and logs, was removed. To keep them, give it a folder: sh demos/$demo_name.sh <folder>"
        echo "PASS $demo_name"
        exit 0
    fi
    [ -f "$demo_own/last-line" ] && cat "$demo_own/last-line"
    echo "FAIL $demo_name: it did not end with status 0 and the line PASS $demo_name (exit status $(cat "$demo_own/status" 2>/dev/null)). Its output is kept in $SOLID_DEMO_OWN_FOLDER"
    exit 1
fi
