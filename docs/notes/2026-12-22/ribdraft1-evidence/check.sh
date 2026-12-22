#!/bin/bash
set -e
bash "$P/run.sh" planes python3 "$P/planes.py"
bash "$P/run.sh" sweep python3 "$P/sweep.py"
bash "$P/run.sh" tracked python3 "$P/tracked.py"
bash "$P/run.sh" engine "$P/target/release/probe"
bash "$P/run.sh" compare python3 "$P/compare.py"
bash "$P/run.sh" witness python3 "$P/witness.py"
for name in planes sweep witness; do cp "$P/$name.out" "$P/$name.tsv"; done
bash "$P/run.sh" audit python3 "$P/audit.py"
