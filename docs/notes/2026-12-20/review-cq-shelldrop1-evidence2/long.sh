set -e
for name in long_old long_new; do
 p=vendor/csg_brep_model/src/ops/shell_check.rs
 trap 'git checkout -- "$p"' EXIT
 if [ "$name" = long_old ]; then git show 4e4d8471:"$p" >"$p";fi
 echo "#[cfg(test)] mod review_cq2_long { use super::*; include!(\"$D/review_cq2_long.rs\"); }" >>"$p"
 bash "$D/run" "$name" cargo test --release --offline -p makepad-csg-brep-model --lib -- review_cq2_long --nocapture --test-threads=1
 git checkout -- "$p"
 git status --short
done
