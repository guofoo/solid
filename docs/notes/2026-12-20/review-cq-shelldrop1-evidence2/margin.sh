set -e
python3 - <<'PY'
from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text().replace('let mut tmp=shell.clone();','').replace('let ss=face_samples(k,&mut tmp,id)?;', 'let ss=face_samples(k,shell,id).unwrap_or_else(|e|{eprintln!("sample error {e:?}");vec![]});').replace('parent,&ss,t)?;','parent,&ss,t);').replace('parent,&ss,0.)?;','parent,&ss,0.);')
p.write_text(s)
PY
TRACE_MARGIN=1 bash "$D/run" margins cargo test --release --offline -p solid-model --test review_cq2_replay -- matrix --nocapture --test-threads=1
git checkout -- vendor/csg_brep_model/src/ops/shell_check.rs vendor/csg_brep_model/src/ops.rs
bash "$D/side.sh" trial
bash "$D/run" fresh cargo test --release --offline -p solid-model --test review_cq2_replay -- matrix --nocapture --test-threads=1
EXTRA=1 bash "$D/run" extra cargo test --release --offline -p solid-model --test review_cq2_replay -- matrix --nocapture --test-threads=1
bash "$D/restore.sh"
