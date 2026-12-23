set -e
git diff --exit-code
git diff --cached --exit-code
python3 "$P/m-inset.py"
rustfmt --edition 2021 crates/model/tests/mitre_measure.rs
git add -- crates/model/tests/mitre_measure.rs
git commit -m 'Trial supplement: measure a boss on the floor of a pocket at each stock and fill'
paths='crates/engine/src/mesh_engine.rs crates/engine/src/shell.rs crates/engine/src/shell/mitres.rs'
export POCKET_FLOOR=1
for pair in base:c2594349 A:44379c50 B:e7bcc218 C:67d11c64; do
  git restore --source="${pair#*:}" --worktree -- $paths
  git diff --exit-code "${pair#*:}" -- $paths
  bash "$P/mrun.sh" "${pair%:*}_pocket" cargo test --release --offline -p solid-model --test mitre_measure matrix -- --nocapture || printf 'See supplement log\n'
done
git diff --exit-code
git status --short
