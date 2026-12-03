# The versioned demos live one directory below the repository root.
export SOLID_TEST_HANG_SECONDS
SOLID_TEST_HANG_SECONDS=$(cat "$(dirname "$0")/../tools/gate/hang-seconds")
demo_deadline() { echo $(( $(date +%s) + SOLID_TEST_HANG_SECONDS )); }
demo_waiting() { [ "$(date +%s)" -lt "$1" ]; }

# A demo passes only when it has said so (decision N-095): its last act is `demo_passed`, which
# prints the line "PASS <name>" (`PASS v0.12`) and nothing comes after it. Whoever runs a demo
# reads that line, as the last line of the demo's standard output, and never takes the exit
# status alone: /bin/sh can end with 0 after a fatal error, such as a helper that cannot be
# sourced, and a demo that stops before its last line has not passed, whatever its status.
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
# temporary directory. It reads the demo's last line: a demo that passed has its folder removed
# (and says so instead of naming it); a demo that did not keeps it and says where. Given a
# folder, a demo leaves it to whoever gave it.
if [ "$#" -eq 0 ] && [ -z "${SOLID_DEMO_OWN_FOLDER:-}" ]; then
    demo_own=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-$demo_name.XXXXXX") || exit 1
    SOLID_DEMO_OWN_FOLDER=$demo_own/output
    mkdir "$SOLID_DEMO_OWN_FOLDER" || exit 1
    export SOLID_DEMO_OWN_FOLDER
    # Every spelling of the folder's path that a demo may print is shown as its words.
    demo_logical=$(cd "$demo_own" && pwd)
    demo_physical=$(cd "$demo_own" && pwd -P)
    # The demo's lines pass through as they come; the last is held back until the end, and
    # the folder's path is written as words, since the folder goes if the demo passes.
    sh "$0" "$SOLID_DEMO_OWN_FOLDER" | awk -v own="$demo_own" -v logical="$demo_logical" -v physical="$demo_physical" \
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
    if [ "$(cat "$demo_own/last-line" 2>/dev/null)" = "PASS $demo_name" ]; then
        rm -rf "$demo_own"
        echo "The demo passed, so its own folder, with its frames and logs, was removed. To keep them, give it a folder: sh demos/$demo_name.sh <folder>"
        echo "PASS $demo_name"
        exit 0
    fi
    [ -f "$demo_own/last-line" ] && cat "$demo_own/last-line"
    echo "FAIL $demo_name: it stopped before it said PASS $demo_name. Its output is kept in $SOLID_DEMO_OWN_FOLDER"
    exit 1
fi
