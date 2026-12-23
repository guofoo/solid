set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test -z "$(git status --short)"
cp "$Q/probe.rs" crates/model/tests/flare_probe.rs
code=0
bash "$Q/batch.sh" last table || code=$?
if test "$code" = 0; then
 bash "$Q/batch.sh" lastTracked tracked || code=$?
fi
mv crates/model/tests/flare_probe.rs "$Q/lastprobe.rs"
git status --short
exit "$code"
