export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
bash "$REPORT/run-stage.sh" "$1" cargo test --release --offline -p solid --bin solid -- outside_the_shell_range saved_thin_shell several_failed_rows mixed_centre_fits slit_centres tiny_edge_and_total oblique_support_planes openings_at_three_scales centre_uses_the_written_step each_side_keeps every_bounded_writer first_measure_pick
