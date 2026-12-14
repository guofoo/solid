set -eu
source "$(dirname "$0")/env"
cd "$V/private"; export CARGO_TARGET_DIR="$V/private/target"
for f in app/src/{features,sections}.rs;do cmp "$P/$f" "$f";done
trap 'for f in app/src/{features,sections}.rs;do cp "$P/$f" "$f";done' EXIT
sed '/if let Err(reason) = self.doc.sketch_door(id)/d' "$P/app/src/features.rs" > app/src/features.rs
sed '/let door = |kind: &Kind| match kind {/,/if let (true, Some(reason)) = (candidates.is_empty(), refusal)/d' "$P/app/src/sections.rs" > app/src/sections.rs
rrun caller cargo test --release --offline -p solid --bin solid -- features::door_tests close_tests::n304
