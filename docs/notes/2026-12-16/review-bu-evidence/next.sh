#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
set -u
bash "$REVIEW/timed.sh" engine cargo test --release --offline -p solid-engine --no-fail-fast
bash "$REVIEW/timed.sh" mass cargo test --release --offline -p solid --bin solid -- mass_properties::
bash "$REVIEW/timed.sh" guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
bash "$REVIEW/timed.sh" modules cargo test --release --offline -p solid -- measurement:: finish:: features:: patterns:: refresh::tests::approx1::
bash "$REVIEW/timed.sh" volumes tools/gate/volumes.sh
bash "$REVIEW/timed.sh" demos tools/gate/demos.sh $(rg -il 'shell|fillet|chamfer|loft|pattern' demos/*.sh | sort)
