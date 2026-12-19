set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 MAKEPAD_HIDE_WINDOWS=1
runner="$REPORT/run-stage.sh"
date
git rev-parse HEAD
git status --short
bash "$runner" r3build cargo build --release --offline -p solid -p solid-remote-client
bash "$runner" r3window python3 "$PROBE/windows.py" "$1"
bash "$runner" r3guards cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::
bash "$runner" r3engine cargo test --release --offline -p solid-engine --no-fail-fast
bash "$runner" r3volumes tools/gate/volumes.sh
bash "$runner" r3demos tools/gate/demos.sh
bash "$runner" r3modules cargo test --release --offline -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection::
