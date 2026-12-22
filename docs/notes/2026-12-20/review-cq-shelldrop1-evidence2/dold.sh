set -e
k=vendor/csg_brep/src/offset/offset_executive/p2.rs
p=vendor/csg_brep_model/src/ops/shell_check.rs
trap 'git checkout -- "$k" "$p"' EXIT
git show 4e4d8471:"$k" > "$k"
python3 "$D/install.py" old
bash "$D/run" original cargo test --release --offline -p makepad-csg-brep-model --lib -- review_cq2_trim --nocapture --test-threads=1
