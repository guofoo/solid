. "$R/timer.sh"
cd "$A" || exit 1
timed_review_run build cargo build --release --offline -p solid -p solid-remote-client
timed_review_run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
timed_review_run ask cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::
timed_review_run visit cargo test --release --offline -p solid -- replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::
timed_review_run entry cargo test --release --offline -p solid -- editor_entry:: edit_gate::
timed_review_run viewport cargo test --release --offline -p solid-viewport
timed_review_run demos tools/gate/demos.sh demos/v0.5.sh demos/v0.8.sh demos/v0.10.sh demos/v0.12.sh demos/v0.22.sh demos/v0.30.sh demos/v0.31.sh
timed_review_run extra-gate tools/gate/demos.sh demos/v0.3.sh demos/v0.4.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.15.sh demos/v0.16.sh demos/v0.17.sh demos/v0.19.sh demos/v0.21.sh demos/v0.24.sh demos/v0.25.sh demos/v0.28.sh demos/v0.33.sh
