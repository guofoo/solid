set -e
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for version in main head; do
 mkdir -p "$B/$version"
 cd "$B/$version"
 m=$D/Cargo.toml
 if [ "$version" = main ]; then m=$F/main/Cargo.toml; fi
 date > class.time
 cargo run --offline --release --bin class8b --manifest-path "$m" --target-dir "$D/target" >class.log 2>&1 || { tail -16 class.log; exit 1; }
 date >> class.time
 cat class.time; tail -7 class.log
done
