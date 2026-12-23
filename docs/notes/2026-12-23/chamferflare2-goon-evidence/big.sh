set -eu
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
Q=$(dirname "$0")
test -z "$(git status --short)"
python3 "$Q/run.py" engine cargo test --release --offline -p solid-engine --no-fail-fast
python3 "$Q/run.py" model cargo test --release --offline -p solid-model --test chamfer_runs --test chamferend --test shell_documents --no-fail-fast
python3 "$Q/run.py" roundtrip cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips
python3 "$Q/run.py" gate tools/gate/volumes.sh
bash "$Q/probe.sh" mergedRoots roots
python3 "$Q/run.py" rootsCheck python3 "$Q/verify.py" roots
