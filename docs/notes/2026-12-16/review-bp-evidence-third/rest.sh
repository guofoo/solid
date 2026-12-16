. "$FIRST/review-run.sh"
(cd "$REVIEW/control" && export CARGO_TARGET_DIR="$REVIEW/control/target" && review_run mainbuild cargo build --release --offline -p solid -p solid-remote-client)
(cd "$REVIEW/old/tag" && export CARGO_TARGET_DIR="$REVIEW/old/tag/target" && review_run tagbuild cargo build --release --offline -p solid -p solid-remote-client)
review_run model cargo test --release --offline -p solid-model --test copykept --test copysay --test copywords --test round_part_dimensions --test refgone --test loft_grids --no-fail-fast
review_run engine cargo test --release --offline -p solid-engine --no-fail-fast
review_run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
review_run files cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::
review_run demos tools/gate/demos.sh demos/v0.{2,4,6,7,9,11,12,14,16,17,18,19,20,22,24,25,26,27,28,30,31,32,33,34}.sh
