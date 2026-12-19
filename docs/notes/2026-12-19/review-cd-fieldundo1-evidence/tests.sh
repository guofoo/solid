#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
function run_review_suite {
    local label="$1"
    shift
    local start=$(date +%s)
    date
    command cargo test --release --offline -p solid -- "$@" > "$D/$label.log" 2>&1
    local ret=$?
    date
    echo "$label exit $ret seconds $(($(date +%s)-start))" | /usr/bin/tee -a "$D/timing"
    tail -12 "$D/$label.log"
}
run_review_suite requested field_numbers:: fields:: edit_gate:: bar_answers:: picking:: recovery:: deferred_input::
run_review_suite guards tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
