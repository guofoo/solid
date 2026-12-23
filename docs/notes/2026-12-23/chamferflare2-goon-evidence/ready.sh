set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
Q=$(dirname "$0")
test -z "$(git status --short)"
bash "$Q/probe.sh" merged probe
python3 "$Q/run.py" gridCheck python3 "$Q/verify.py" grid
python3 "$Q/run.py" grid cargo test --release --offline -p solid-model --test chamfer_flare --test chamfer_weld --no-fail-fast
