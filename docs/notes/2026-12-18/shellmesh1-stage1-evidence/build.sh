set -e
python3 "$P/insert.py"
cp "$P/measure.rs" crates/model/examples/measure_shell.rs
sh "$P/run.sh" measurebuild cargo build --offline --release -p solid-model --example measure_shell
cp target/release/examples/measure_shell "$P/measure"
cp "$P/original.rs" crates/engine/src/shell.rs
mv crates/model/examples/measure_shell.rs "$P/measure_built.rs"
git status --short
