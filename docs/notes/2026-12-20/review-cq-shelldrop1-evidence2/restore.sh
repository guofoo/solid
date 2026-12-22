git checkout -- vendor/csg_brep_model/src/ops/shell_check.rs vendor/csg_brep_model/src/ops.rs
python3 - <<'PY'
from pathlib import Path
for f in ['review_cq2_replay.rs','review_cq2_f.rs']:
 p=Path('crates/model/tests')/f
 if p.exists() and 'review_cq2' in p.read_text():p.unlink()
PY
git status --short
