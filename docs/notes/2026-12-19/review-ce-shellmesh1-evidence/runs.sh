export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
D=$(dirname "$0")
review_time() {
 name=$1
 shift
 start=$(date +%s)
 date >> "$D/dates"
 "$@" > "$D/$name.out" 2>&1
 code=$?
 echo "$name $code $(($(date +%s)-start))" >> "$D/times"
 date >> "$D/dates"
}
review_time engine cargo test --release --offline -p solid-engine --no-fail-fast
review_time model cargo test --release --offline -p solid-model --test volumes --test named_files --test sketch_file_roundtrip
review_time guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
review_time build cargo build --release --offline -p solid -p solid-remote-client
review_time volumes tools/gate/volumes.sh
review_time demos tools/gate/demos.sh
cat "$D/times"
