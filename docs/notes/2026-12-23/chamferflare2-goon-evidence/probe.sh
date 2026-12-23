set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test ! -f crates/model/tests/flare_probe.rs
cp "$Q/$2.rs" crates/model/tests/flare_probe.rs
code=0
python3 "$Q/run.py" "$1" cargo test --release --offline -p solid-model --test flare_probe -- --nocapture || code=$?
mv crates/model/tests/flare_probe.rs "$Q/$1-used.rs"
exit "$code"
