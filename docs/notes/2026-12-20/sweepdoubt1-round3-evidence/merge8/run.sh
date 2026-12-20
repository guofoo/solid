set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd "$F"
dst="$1"; shift
mkdir -p "$dst"
manifest="$D/Cargo.toml"
if [ -f "$F/$dst/Cargo.toml" ]; then manifest="$F/$dst/Cargo.toml"; fi
cd "$dst"
cat "$F/files" > files
for bin in "$@"; do
 date > "$bin.time"
 cargo run --offline --release --bin "$bin" --manifest-path "$manifest" --target-dir "$D/target" > "$bin.log" 2>&1 || { tail -30 "$bin.log"; exit 1; }
 date >> "$bin.time"
 echo "$dst $bin"; cat "$bin.time"
done
