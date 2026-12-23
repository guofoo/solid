set -eu
Q=$(dirname "$0")
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
bash "$Q/lofts.sh" || exit $?
bash "$Q/latest.sh" || exit $?
python3 "$Q/run.py" finalmodel cargo test --release --offline -p solid-model --test chamfer_flare --test chamfer_runs --test chamferend --test shell_documents --no-fail-fast
python3 "$Q/run.py" roundtrip cargo test --release --offline -p solid-model --test sketch_file_roundtrip every_tracked_part_round_trips
python3 "$Q/run.py" gate tools/gate/volumes.sh
