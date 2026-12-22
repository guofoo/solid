#!/bin/bash
set -e
python3 "$P/instrument.py" add
cp "$P/tracked2.rs" crates/model/tests/rdcounts.rs
bash "$P/run2.sh" "rows_$1" cargo test --release --offline -p solid-model --test shell_documents steps:: -- --nocapture
bash "$P/run2.sh" "flat_$1" cargo test --release --offline -p solid-engine --test shell_flat -- --nocapture --test-threads=1
bash "$P/run2.sh" "tracked_$1" cargo test --release --offline -p solid-model --test rdcounts -- --nocapture
python3 "$P/instrument.py" remove
mv crates/model/tests/rdcounts.rs "$P/rdcounts-$1.rs"
