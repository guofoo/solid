set -e
python3 "$D/setup.py" "$1"
bash "$D/run" "$1_syn" cargo test --release --offline -p makepad-csg-brep-model --lib -- cq_ '::bernstein::' --nocapture --test-threads=1
function replaycase {
 bash "$D/run" "$1" cargo test --release --offline -p solid-model --test review_cq2_replay -- "$2" --nocapture --test-threads=1
}
replaycase "$1_parts" tracked
export TRACE_MARGIN=1
replaycase "$1_matrix" matrix
export EXTRA=1
replaycase "$1_extra" matrix
