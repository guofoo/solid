export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
D=$(dirname "$0")
cd "$D/reverse" || exit 1
start=$(date +%s)
cargo test --release --offline -p solid-engine --no-fail-fast --test shell_openings --test finish -- thin_walls_meet both_open_ends two_open_faces_follow a_neck_narrower > "$D/takeout.out" 2>&1
echo "takeout $? $(($(date +%s)-start))" >> "$D/times"
grep -A3 -E 'panicked|test result:' "$D/takeout.out"
