set -eu
source "$D/r3/functions.sh"
R="$S"
for side in "$@"; do
 cp "$D/law/crates/model/examples/fuse.rs" "$D/$side/crates/model/examples/stage.rs"
 (cd "$D/$side"
 for MODE in head main; do export MODE DEST="$D/r5/law-full"
 if [ "$MODE" = main ];then DEST="$D/r5/main-full";fi
 measure_run "$side-$MODE" cargo run --release --offline -p solid-model --example stage
 done)
done
