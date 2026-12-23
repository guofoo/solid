set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test -z "$(git status --short)"
git apply -R "$Q/replayloft.diff"
cp "$Q/torus.rs" crates/model/tests/flare_probe.rs
code=0
bash "$Q/batch.sh" torusBefore table || code=$?
mv crates/model/tests/flare_probe.rs "$Q/usedtorusBefore.rs"
git apply "$Q/replayloft.diff"
test -z "$(git status --short)"
test "$code" = 0
cp "$Q/torus.rs" crates/model/tests/flare_probe.rs
bash "$Q/batch.sh" torusAfter table || code=$?
mv crates/model/tests/flare_probe.rs "$Q/usedtorusAfter.rs"
git status --short
exit "$code"
