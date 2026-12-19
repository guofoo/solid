. "$FIRST/review-run.sh"
review_run build cargo build --release --offline -p solid -p solid-remote-client
review_run app cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::
review_run model cargo test --release --offline -p solid-model --test copykept
review_run files cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::
review_run tracked cargo test --release --offline -p solid-model -- every_tracked_part_round_trips
review_run fileextra cargo test --release --offline -p solid-model --test sketch_file_roundtrip -- --skip every_tracked_part_round_trips
review_run engine cargo test --release --offline -p solid-engine --no-fail-fast
if grep 'a_through_nick_in_a_sphere.*FAILED' "$REVIEW/engine.out"; then review_run nick cargo test --release --offline -p solid-engine --lib -- a_through_nick_in_a_sphere --nocapture; fi
review_run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
review_run demos tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh
