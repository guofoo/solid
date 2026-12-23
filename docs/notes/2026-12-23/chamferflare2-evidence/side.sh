set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test -z "$(git status --short)"
cp "$Q/side.rs" crates/model/tests/flare_probe.rs
code=0
bash "$Q/batch.sh" side table || code=$?
mv crates/model/tests/flare_probe.rs "$Q/usedside.rs"
git status --short
exit "$code"
