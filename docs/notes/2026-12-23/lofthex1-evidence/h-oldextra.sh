#!/bin/bash
set -e
git status --short
git restore --source=e829b45f1 --worktree -- crates/engine/src/shell.rs crates/engine/src/shell/direct/{convex,mod}.rs crates/engine/src/shell/mitres.rs crates/engine/src/topology.rs
cp -R "$P/h-filled-test" crates/model/tests/hmatrix
LIMIT=180 bash "$P/hrun.sh" oldextra cargo test --release --offline -p solid-model --test hmatrix -- --nocapture --test-threads=1 shallow arm || true
mv crates/model/tests/hmatrix "$P/h-oldextra-test"
git restore -- crates/engine/src/shell.rs crates/engine/src/shell/direct/{convex,mod}.rs crates/engine/src/shell/mitres.rs crates/engine/src/topology.rs
git status --short
python3 "$P/h-tally.py" oldextra
