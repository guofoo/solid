#!/bin/sh
# v0.34 "Straight on the part": a Hole on the flanged hub's round side.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.34.XXXXXX")}
mkdir -p "$out"
export SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX")
export SOLID_DATA_DIR=$(mktemp -d "$(cd "$out" && pwd)/data.XXXXXX")
python3 -I "$root/demos/lib/v034-cylinder-hole.py" "$root" "$out"
# Step 8: a groove by Revolve Cut pressed in the sketch (decision N-093).
python3 -I "$root/demos/lib/v034-revolve-cut.py" "$root" "$out"
