set -eu
source "$(dirname "$0")/env";cd "$V/private";export CARGO_TARGET_DIR="$V/private/target"
trap 'for f in crates/engine/src/exact/finish_width.rs crates/model/tests/refgone.rs;do cp "$P/$f" "$f";done' EXIT
python3 -I "$V/strip.py"
rrun strip cargo test --release --offline -p solid-model --test refgone -- review_two --nocapture
