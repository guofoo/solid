#!/bin/bash
set -e
cd "$REVIEW"
for name in basecheck branchcheck; do
 python3 ./link.py "$name" stepcheck.rs > "$name.link" 2>&1
 ./"$name" parts/*-*.step > "$name.log" 2>&1
done
python3 ./link.py branchturn candidate/crates/engine/examples/turns.rs > branchturn.link 2>&1
./branchturn > branchturn.log 2>&1
