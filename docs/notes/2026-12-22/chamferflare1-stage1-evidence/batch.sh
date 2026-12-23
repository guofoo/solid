set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
P=$(dirname "$0")
export GROUP=$2
python3 "$P/run.py" "$1" cargo test --release --offline -p solid-model --test flare_probe -- --nocapture --test-threads=1
