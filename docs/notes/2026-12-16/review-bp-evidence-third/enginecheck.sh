. "$FIRST/review-run.sh"
export SOLID_ENGINE_TRACE=1
review_run nick-head cargo test --release --offline -p solid-engine --lib -- a_through_nick_in_a_sphere --nocapture
(cd "$REVIEW/control" && export CARGO_TARGET_DIR="$REVIEW/control/target" && review_run nick-main cargo test --release --offline -p solid-engine --lib -- a_through_nick_in_a_sphere --nocapture)
review_run lib-head cargo test --release --offline -p solid-engine --lib
(cd "$REVIEW/control" && export CARGO_TARGET_DIR="$REVIEW/control/target" && review_run lib-main cargo test --release --offline -p solid-engine --lib)
review_run fileextra cargo test --release --offline -p solid-model --test sketch_file_roundtrip -- --skip every_tracked_part_round_trips
