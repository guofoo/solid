export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd 8ad485e5 || exit 1
sh ../run.sh second-model cargo test --release --offline -p solid-model --test repeatin1 --test removealone1 --test repeattoggle1
sh ../run.sh second-engine cargo test --release --offline -p solid-engine --test absent_original_instance --test exact
sh ../run.sh second-guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
sh ../run.sh second-patterns cargo test --release --offline -p solid -- patterns::
