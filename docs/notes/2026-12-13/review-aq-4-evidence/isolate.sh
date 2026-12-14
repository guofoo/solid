set -eu
source "$(dirname "$0")/env"
cd "$V/private"
export CARGO_TARGET_DIR="$V/private/target"
file=crates/engine/src/bindings/sketch.rs
cmp "$file" "$P/$file"
trap 'cp "$P/$file" "$file"' EXIT
sed 's/refs\.profile(\&g)/refs.built_profile(\&g)/g' "$P/$file" > "$file"
diff -u "$P/$file" "$file" > "$V/control.diff" || true
rrun isolate cargo build --release --offline -p solid -p solid-remote-client
sed -e "s/for p in ('new','old'):/w=r\/'private'\nfor p in ('new',):/" -e "s/'stale'/'isolate'/" -e "s/if p=='new' else/if False else/" "$V/stale.py" >"$V/isolate.py"
rrun control python3 -I "$V/isolate.py"
