timed_test() {
 name=$1
 shift
 start=$(/bin/date +%s)
 command cargo test --release --offline -p "$@" > "$P/$name.log" 2>&1
 result=$?
 echo "$name $start $result $(($(/bin/date +%s)-start))" | /usr/bin/tee -a "$P/timing"
 /usr/bin/tail -5 "$P/$name.log"
}
timed_test facade makepad-csg-brep-model --test chamfer_size
timed_test verdict makepad-csg-brep-model --lib chamfer_verdict_tests
timed_test engine solid-engine --no-fail-fast
timed_test guards solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::
