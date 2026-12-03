#!/bin/sh
# The release check of the demo scripts (decision N-095): runs each demo, one after another, in
# a folder of its own, and reads its exit status and the last line of its standard output. A
# demo passed only if it ended with status 0 AND that line is "PASS <name>" (`demo_passed` in
# demos/lib/gate.sh). Neither is taken on its own: /bin/sh can end with 0 after a fatal error,
# and a step can fail after an older PASS line was printed (review I, second pass, finding 19). A demo that passed has its folder removed; one that did not keeps its folder,
# with its output (`stdout`, `stderr`) and its frames and logs, and the path is printed.
#
#   tools/gate/demos.sh                       # every demos/*.sh
#   tools/gate/demos.sh demos/v0.12.sh ...    # these
#
# Prints a line per demo and ends with "demos: N passed, M did not". Exits non-zero unless all passed.
set -u
root=$(cd "$(dirname "$0")/../.." && pwd) || exit 2
if [ "$#" -eq 0 ]; then set -- "$root"/demos/*.sh; fi
run=$(mktemp -d "${TMPDIR:-/tmp}/solid-gate-demos.XXXXXX") || exit 2
passed=0
failed=0
for demo in "$@"; do
    name=$(basename "$demo" .sh)
    case=$run/$name
    mkdir -p "$case/output" || exit 2
    sh "$demo" "$case/output" >"$case/stdout" 2>"$case/stderr"
    status=$?
    if [ "$status" -eq 0 ] && [ "$(tail -n 1 "$case/stdout")" = "PASS $name" ]; then
        echo "PASS $name"
        passed=$((passed + 1))
        rm -rf "$case"
    else
        echo "FAIL $name: it did not end by saying PASS $name (exit status $status; last line: $(tail -n 1 "$case/stdout")). Kept in $case"
        failed=$((failed + 1))
    fi
done
[ "$failed" -eq 0 ] && rm -rf "$run"
echo "demos: $passed passed, $failed did not"
[ "$failed" -eq 0 ]
