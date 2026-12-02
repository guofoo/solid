#!/bin/sh
# macOS only. Native panels may flash on screen. The Solid window stays hidden.
# Includes Import STEP, Export STL and Export STEP. Each panel is cancelled in-process. Accepted filenames use Makepad's hosted
# reply format. This does not exercise the panel service's Open, Save or Replace.
# Usage: demos/manual/dialogs.sh [--replies-only | parent directory for a fresh scratch directory]
set -eu
unset SOLID_DATA_DIR  # A demo never inherits the user's application data directory.
cd "$(dirname "$0")/../.."
export SOLID_TEST_HANG_SECONDS
SOLID_TEST_HANG_SECONDS=$(cat tools/gate/hang-seconds)
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
# Deliver destination replies to the window controller without creating a native panel.
cargo test --release --offline -p solid --bin solid disk::window_tests::
[ "${1:-}" != --replies-only ] || exit 0
[ "$(uname)" = Darwin ] || { echo "macOS required" >&2; exit 1; }
out=$(mktemp -d "${1:-${TMPDIR:-/tmp}}/solid-dialogs.XXXXXX")
out=$(cd "$out" && pwd -P)
SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX") || exit 1
export SOLID_LOCK_DIR
echo "Dialog check files in $out"
cargo build --offline --release -p solid -p solid-remote-client
clang -fobjc-arc -Wall -Werror -c demos/manual/dialogs.m -o "$out/controls.o"
cargo rustc --offline --release -p solid --example dialog_reply -- "--emit=obj=$out/reply.o"
cargo rustc --offline --release -p solid --bin solid -- \
    -C "link-arg=$out/controls.o" -C "link-arg=$out/reply.o" "--emit=link=$out/solid-check"
cp samples/bracket.solid "$out"
exec python3 demos/manual/dialogs.py "$out"
