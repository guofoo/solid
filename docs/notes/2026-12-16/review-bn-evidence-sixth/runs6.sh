export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
timed_review_run(){
    run_name=$1
    shift
    /bin/date '+%s %T' > "$R/$run_name.times"
    "$@" > "$R/$run_name.out" 2>&1
    answer=$?
    /bin/date "+%s %T $answer" >> "$R/$run_name.times"
    /bin/cat "$R/$run_name.times"
    /usr/bin/grep -E '^(test result:|demos:|error)' "$R/$run_name.out" | /usr/bin/head -10
}
timed_review_run build cargo build --release --offline -p solid -p solid-remote-client
timed_review_run modules cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::
timed_review_run visit cargo test --release --offline -p solid -- visit::
timed_review_run actions cargo test --release --offline -p solid -- actions::tests:: refresh::tests::drafts:: sections::tests::
timed_review_run replies cargo test --release --offline -p solid -- replies:: worker_failures:: working_files::
timed_review_run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
timed_review_run viewport cargo test --release --offline -p solid-viewport
timed_review_run demos tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh
timed_review_run extra-gate tools/gate/demos.sh demos/v0.3.sh demos/v0.4.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.15.sh demos/v0.16.sh demos/v0.17.sh demos/v0.19.sh demos/v0.21.sh demos/v0.24.sh demos/v0.25.sh demos/v0.28.sh demos/v0.33.sh
