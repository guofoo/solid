#!/bin/bash
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
bash "$SECOND/timed.sh" build cargo build --release --offline -p solid -p solid-remote-client
bash "$SECOND/timed.sh" model cargo test --release --offline -p solid-model --no-fail-fast
bash "$SECOND/timed.sh" engine cargo test --release --offline -p solid-engine --no-fail-fast
bash "$SECOND/timed.sh" modules cargo test --release --offline -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection::
bash "$SECOND/timed.sh" guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
bash "$SECOND/timed.sh" volumes tools/gate/volumes.sh
bash "$SECOND/timed.sh" demos tools/gate/demos.sh demos/v0.{10,11,14,16,17,18,19,20,21,23,26,27,28,30,31,33,34,4,6,7,8,9}.sh
