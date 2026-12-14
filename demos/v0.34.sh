#!/bin/sh
# v0.34 "Straight on the part" on the hidden window, one script per part of the roadmap's demo:
#   demos/lib/v034-cylinder-hole.py   steps 1 to 4 and 7: a Hole on the flanged hub's round side
#   demos/lib/v034-edges-delete.py    steps 5 and 6: a Fillet's edges changed (Edges), and Delete
#                                     on a keyway that names the Chamfer built on it and asks
#   demos/lib/v034-revolve-cut.py     step 8: a groove by Revolve Cut pressed in the sketch
#   demos/lib/v034-status-over-view.py  the bar: a status of two or three lines is painted over
#                                     the view, which keeps its rectangle and answers under it
# A later step adds its own script to the list below; each writes into a folder of its own.
#
#   demos/v0.34.sh [output-folder]
#
# Needs a release build: cargo build --release --offline -p solid -p solid-remote-client
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/demos/lib/gate.sh"
out=${1:-$(mktemp -d "${TMPDIR:-/tmp}/solid-demo-v0.34.XXXXXX")}
mkdir -p "$out"
export SOLID_LOCK_DIR=$(mktemp -d "$(cd "$out" && pwd)/leases.XXXXXX")
export SOLID_DATA_DIR=$(mktemp -d "$(cd "$out" && pwd)/data.XXXXXX")
for step in v034-cylinder-hole v034-edges-delete v034-revolve-cut v034-status-over-view; do
    mkdir -p "$out/$step"
    python3 -I "$root/demos/lib/$step.py" "$root" "$out/$step"
done
demo_passed
