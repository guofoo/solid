#!/bin/bash
set -eu
export TREE=$1 PART=$2
if [[ "$TREE" == base ]]; then cd ../runE; fi
file=crates/model/tests/eb.rs
test ! -e "$file"
trap '/bin/rm -f "$file"' EXIT
cat "$S/common.rs" "$S/$PART.rs" > "$file"
bash "$S/run.sh" "$TREE-$PART${3:-}" cargo test --release --offline -p solid-model --test eb -- --nocapture
