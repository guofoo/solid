set -e
python3 "$P/m-$1.py"
git diff --stat
git add -- crates/engine/src/shell.rs crates/engine/src/mesh_engine.rs crates/engine/src/shell/mitres.rs
git commit -m "Trial $1: $2"
bash "$P/m-suite.sh" "$1"
