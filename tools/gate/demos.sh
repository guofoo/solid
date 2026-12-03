#!/bin/sh
# The release check of the demo scripts (decision N-095): runs each demo, one after another, in
# a folder of its own, and judges it by `demo_verdict` (demos/lib/verdict.sh): status 0 and the
# last line of its standard output "PASS <name>", both. A demo that passed has its folder
# removed; one that did not keeps its folder,
# with its output (`stdout`, `stderr`) and its frames and logs, and the path is printed.
#
#   tools/gate/demos.sh                       # every demos/*.sh
#   tools/gate/demos.sh demos/v0.12.sh ...    # these
#
# Prints a line per demo and ends with "demos: N passed, M did not". Exits non-zero unless all passed.
set -u
root=$(cd "$(dirname "$0")/../.." && pwd) || exit 2
if [ "$#" -eq 0 ]; then set -- "$root"/demos/*.sh; fi
. "$root/demos/lib/verdict.sh" || exit 2
run=$(mktemp -d "${TMPDIR:-/tmp}/solid-gate-demos.XXXXXX") || exit 2
passed=0
failed=0
for demo in "$@"; do
    name=$(basename "$demo" .sh)
    # A folder of its own for each demo run, whatever the script is called: a pass removes only it.
    case=$(mktemp -d "$run/$name.XXXXXX") || exit 2
    mkdir "$case/output" || exit 2
    sh "$demo" "$case/output" >"$case/stdout" 2>"$case/stderr"
    status=$?
    if demo_verdict "$name" "$status" "$case/stdout"; then
        echo "PASS $name"
        passed=$((passed + 1))
        rm -rf "$case"
    else
        echo "FAIL $name: it did not end with status 0 and the line PASS $name (exit status $status; last line: $(tail -n 1 "$case/stdout")). Kept in $case"
        failed=$((failed + 1))
    fi
done
[ "$failed" -eq 0 ] && rm -rf "$run"
echo "demos: $passed passed, $failed did not"
[ "$failed" -eq 0 ]
