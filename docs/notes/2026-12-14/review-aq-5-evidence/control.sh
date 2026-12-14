set -eu
source "$(dirname "$0")/env"
cd "$V/private"
export MAKEPAD_HIDE_WINDOWS=1 CARGO_TARGET_DIR="$V/private/target"
trap 'python3 -I "$V/mutate.py" restore' EXIT
for key in b1 readout summary state fill b6 bare;do
 python3 -I "$V/mutate.py" "$key"
 case $key in
 b1)
 rrun out-model cargo test --release --offline -p solid-model --test follows_as_tag || true
 rrun out-app cargo test --release --offline -p solid --bin solid -- part_sketch::follows_tests || true;;
 b6|bare) rrun out-$key cargo test --release --offline -p solid-engine --lib -- part_reference::solve::measurements || true;;
 *) rrun out-$key cargo test --release --offline -p solid --bin solid -- features::shown_tests || true;;
 esac
done
