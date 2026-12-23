#!/bin/bash
set -e
name=$1
shift
cp -R "$P/h-test" crates/model/tests/hmatrix
python3 "$P/h-instrument.py"
bash "$P/hrun.sh" "$name" cargo test --release --offline -p solid-model --test hmatrix -- --nocapture --test-threads=1 "$@" || true
mv crates/model/tests/hmatrix "$P/h-$name-test"
git restore -- crates/engine/src/shell.rs crates/engine/src/shell/mitres.rs
python3 "$P/h-tally.py" "$name"
