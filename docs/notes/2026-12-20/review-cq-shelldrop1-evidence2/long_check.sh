set -e
for name in long_main long_clip; do
 p=vendor/csg_brep_model/src/ops/shell_check.rs
 trap 'git checkout -- "$p"' EXIT
 if [ "$name" = long_main ]; then git show 54dcd8fe:"$p" >"$p";fi
 if [ "$name" = long_clip ]; then
 python3 - <<'CLIP'
from pathlib import Path
p=Path("vendor/csg_brep_model/src/ops/shell_check.rs")
s=p.read_text()
assert "if whole_knot_box {" in s
p.write_text(s.replace("if whole_knot_box {","if false {"))
CLIP
 fi
 echo "#[cfg(test)] mod review_cq2_long { use super::*; include!(\"$D/review_cq2_long.rs\"); }" >>"$p"
 bash "$D/run" "$name" cargo test --release --offline -p makepad-csg-brep-model --lib -- review_cq2_long --nocapture --test-threads=1
 git checkout -- "$p"
 git status --short
done
