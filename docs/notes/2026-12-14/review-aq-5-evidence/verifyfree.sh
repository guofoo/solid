set -eu
source "$(dirname "$0")/env"
for side in tag/solid private;do
 cd "$V/$side";export CARGO_TARGET_DIR="$PWD/target"
 rrun "change2-${side%%/*}" cargo test --release --offline -p solid-model --test trace -- --nocapture || :
done
f=crates/engine/src/bindings/sketch.rs
trap 'cp "$P/$f" "$f"' EXIT
sed -i '' 's/^                    refs.built_profile(\&g)?;/                    refs.profile(\&g)?;/' "$f"
rrun planecase2 cargo test --release --offline -p solid-model --test trace -- --nocapture || :
