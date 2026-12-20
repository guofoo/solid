export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for test in "$@"; do
case $test in 
before) filters="sections::tests::the_v010_demo_builds_the_handle_funnel_and_boss_then_a_driving_path_length_changes_the_handle --exact --nocapture";;
sections) filters="sections:: --nocapture";;
guards) filters="tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::";;
esac
date > "$B/$test.time"
cargo test --release --offline -p solid -- $filters > "$B/$test.log" 2>&1
echo $? > "$B/$test.exit"
date >> "$B/$test.time"
cat "$B/$test.time" "$B/$test.exit"; rg 'result:|699\.3|Handle after|Demo volume:' "$B/$test.log" |head -14
done
