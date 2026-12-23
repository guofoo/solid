#!/bin/bash
set -e
git status --short
git restore --source=e829b45f1 --worktree -- crates/engine/src/shell/mitres.rs crates/engine/src/shell/direct/{mod,convex}.rs
bash "$P/hrun.sh" out2 cargo test --release --offline -p solid-model --test shell_loft -- hexagons_at_the_open_rim convex_lofts_by_section || true
git restore -- crates/engine/src/shell/mitres.rs crates/engine/src/shell/direct/{mod,convex}.rs
git status --short
grep 'panicked' "$P/h-out2.out" -A1
cp "$P/h-test/controls.rs" "$P/h-ctrl.rs"
sed -i '' '/if t >= 10\./,+2d' "$P/h-test/controls.rs"
bash "$P/h-table.sh" head
cp "$P/h-ctrl.rs" "$P/h-test/controls.rs"
git status --short
bash "$P/hrun.sh" green cargo test --release --offline -p solid-model --test shell_loft
cp "$P/h-rim.rs" crates/model/tests/hrim.rs
bash "$P/hrun.sh" fixedrim cargo test --release --offline -p solid-model --test hrim -- --nocapture
mv crates/model/tests/hrim.rs "$P/h-fixedrim.rs"
grep '^RIM' "$P/h-fixedrim.err" > "$P/h-fixedrim.tsv"
cp "$P/hroots.rs" crates/model/tests/hroots.rs
bash "$P/hrun.sh" headparts cargo test --release --offline -p solid-model --test hroots -- --nocapture
mv crates/model/tests/hroots.rs "$P/h-headparts.rs"
grep '^ROOT' "$P/h-headparts.err" > "$P/h-headparts.tsv"
git status --short
