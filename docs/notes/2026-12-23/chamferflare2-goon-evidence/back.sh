set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
test -z "$(git status --short)"
git apply -R "$Q/oldengine.diff"
code=0
bash "$Q/probe.sh" pairMain pairs || code=$?
red=0
python3 "$Q/run.py" oldRun cargo test --release --offline -p solid-model --test chamfer_flare pair_and_trio || red=$?
git apply "$Q/oldengine.diff"
test -z "$(git status --short)"
test "$red" = 101
test "$code" = 0
bash "$Q/probe.sh" pairHead pairs
