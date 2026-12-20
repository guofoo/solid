set -eu
source "$D/r3/functions.sh"
R="$S";name=$1;shift
for side in "$@";do
 cat "$S/common" "$S/$name.rs" > "$D/$side/crates/model/examples/$name.rs"
 (cd "$D/$side";measure_run "$side-$name" cargo run --release --offline -p solid-model --example "$name")
done
