#!/bin/sh
# The table of volumes (decision N-085): rebuild every sample, fixture and by-hand part on a
# release build and compare with tools/gate/volumes.txt. Prints
# "volumes: N bodies compared, M not compared, all as recorded", or the lines that differ, old
# and new, with the relative difference of each number. Exits non-zero on a difference. A body
# recorded as exact that is not exact now is a difference; only a body that ran out of time on
# both sides is not compared.
#
#   tools/gate/volumes.sh                         # compare
#   SOLID_VOLUMES_WRITE=1 tools/gate/volumes.sh   # write the table anew, after a difference is accepted
#
# The test waits for each body's final build, up to tools/gate/hang-seconds per event.
set -u
cd "$(dirname "$0")/../.." || exit 2
unset SOLID_ENGINE SOLID_ENGINE_TRACE
: "${CARGO_BUILD_JOBS:=6}"
export CARGO_BUILD_JOBS
log=$(mktemp -t solid-volumes) || exit 2
trap 'rm -f "$log"' EXIT
if ! cargo test --release --offline -p solid-model --test volumes --no-run >"$log" 2>&1; then
    cat "$log"
    echo "volumes: the test did not build"
    exit 2
fi
/usr/bin/time -p cargo test --release --offline -p solid-model --test volumes -- --nocapture >"$log" 2>&1
status=$?
awk '/^volumes:/ { p = 1 } /^note: run with|^test every_part|^thread / { p = 0 } p' "$log"
if [ "$status" -ne 0 ] && ! grep -q '^volumes:' "$log"; then
    cat "$log"
fi
awk '$1 == "user" { u = $2 } $1 == "sys" { s = $2 } END { if (u != "") printf "volumes: %.1f s of CPU (user and system, the whole test process)\n", u + s }' "$log"
exit "$status"
