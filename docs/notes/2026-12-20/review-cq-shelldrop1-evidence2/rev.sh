set -e
python3 "$D/install.py" "$1"
trap 'git checkout -- vendor/csg_brep_model/src/ops/shell_check.rs' EXIT
bash "$D/run" "$1" cargo test --release --offline -p makepad-csg-brep-model --lib -- "${2:-review_cq2}" --nocapture --test-threads=1
