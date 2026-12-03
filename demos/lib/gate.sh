# The versioned demos live one directory below the repository root.
export SOLID_TEST_HANG_SECONDS
SOLID_TEST_HANG_SECONDS=$(cat "$(dirname "$0")/../tools/gate/hang-seconds")
demo_deadline() { echo $(( $(date +%s) + SOLID_TEST_HANG_SECONDS )); }
demo_waiting() { [ "$(date +%s)" -lt "$1" ]; }
# A demo run without an output folder works in a folder of its own that mktemp makes under the
# temporary directory, and removes it when the demo passes; a demo that fails keeps it and says
# where. Given a folder, a demo leaves it to whoever gave it.
if [ "$#" -eq 0 ] && [ -z "${SOLID_DEMO_OWN_FOLDER:-}" ]; then
    SOLID_DEMO_OWN_FOLDER=$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-$(basename "$0" .sh).XXXXXX") || exit 1
    export SOLID_DEMO_OWN_FOLDER
    demo_status=0
    sh "$0" "$SOLID_DEMO_OWN_FOLDER" || demo_status=$?
    if [ "$demo_status" -eq 0 ]; then
        rm -rf "$SOLID_DEMO_OWN_FOLDER"
    else
        echo "the demo's output is kept in $SOLID_DEMO_OWN_FOLDER" >&2
    fi
    exit "$demo_status"
fi
