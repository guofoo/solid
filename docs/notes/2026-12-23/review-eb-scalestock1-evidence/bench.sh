#!/bin/bash
set -eu
if [[ "$1" == base ]]; then cd ../runE; fi
file=crates/engine/tests/eb.rs
test ! -e "$file"
trap '/bin/rm -f "$file"' EXIT
/bin/cp "$S/bench.rs" "$file"
bash "$S/run.sh" "$1-bench${2:-}" cargo test --release --offline -p solid-engine --test eb -- --nocapture
