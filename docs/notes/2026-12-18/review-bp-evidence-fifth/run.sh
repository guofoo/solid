. "$FIRST/review-run.sh"
review_run build cargo build --release --offline -p solid -p solid-remote-client
review_run app cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::
review_run model cargo test --release --offline -p solid-model --test copykept
review_run files cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::
review_run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
review_run demos tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh
