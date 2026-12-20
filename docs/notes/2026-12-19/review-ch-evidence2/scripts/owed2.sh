#!/bin/sh
R=/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
cd $R/trial2 || exit 1
run() { name=$1; shift; echo "== $name start $(date)"; "$@" > $R/owed2-$name.log 2>&1; echo "== $name exit $? end $(date)"; }
run guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
run editor_entry cargo test --release --offline -p solid -- editor_entry::
run refresh cargo test --release --offline -p solid -- refresh::
run model cargo test --release --offline -p solid-model --no-fail-fast
