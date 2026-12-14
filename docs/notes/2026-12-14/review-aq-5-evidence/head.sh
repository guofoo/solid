source "$(dirname "$0")/env"
cd "$P"
export MAKEPAD_HIDE_WINDOWS=1
rrun build cargo build --release --offline -p solid -p solid-remote-client
rrun model cargo test --release --offline --no-fail-fast -p solid-model --test follows_as_tag --test builds_as_tag --test read_as_tag --test fallback_at_open --test opens_as_main
rrun tracked cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips -- --nocapture
rrun app cargo test --release --offline -p solid --bin solid -- features::door_tests features::shown_tests close_tests part_sketch tests::zero_callers
rrun engine cargo test --release --offline -p solid-engine --lib -- follow part_reference::solve::measurements
