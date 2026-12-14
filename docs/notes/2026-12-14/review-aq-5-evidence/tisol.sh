set -eu
source "$(dirname "$0")/env";cd "$V/private";export CARGO_TARGET_DIR="$PWD/target"
trap 'python3 -I "$V/mutate.py" restore' EXIT
python3 -I "$V/mutate.py" bare
rrun asread cargo test --release --offline -p solid-model --test trace -- --nocapture
