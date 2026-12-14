set -eu
source "$(dirname "$0")/env"
cd "$P"
rrun otherfollow cargo test --release --offline -p solid-engine --test finish --test names --test attached_plane --test dimensions -- follow
cd "$V/private";export CARGO_TARGET_DIR="$V/private/target"
f=crates/engine/src/bindings/sketch.rs
trap 'cp "$P/$f" "$f"; cp "$P/app/src/combine.rs" app/src/combine.rs' EXIT
sed -i '' 's/^                    refs.built_profile(\&g)?;/                    refs.profile(\&g)?;/' "$f"
diff "$P/$f" "$f" >"$V/plane.diff" || :
rrun plane cargo test --release --offline -p solid-model --test follows_as_tag || :
cp "$P/$f" "$f"
printf '\n#[allow(dead_code)] fn example_call(o: &solid_engine::Outline) { let _ = solid_engine::Outline::validate(o); }\n' >>app/src/combine.rs
rrun guardextra cargo test --release --offline -p solid --bin solid -- tests::zero_callers
