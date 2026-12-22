set -e
python3 - <<'PY'
import os
from pathlib import Path
p=Path('vendor/csg_brep_model/src/ops.rs')
s=p.read_text()
t='pub fn shell(k: &mut Kernel, b: &Body, thickness: f64, open: &[FaceId]) -> Result<Body, BrepError> {'
s=s.replace(t,t+'\n    let _cq_timer=Clock(cpu());')
p.write_text(s+f'\ninclude!("{os.environ["D"]}/cpu.rs");\n')
q=Path('crates/model/tests/review_cq2_cost.rs')
a=(Path(os.environ['D'])/('review_cq2_'+os.environ['RUN']+'.rs')).read_text()
a=a.replace('count+=1;', 'if it.suppressed {continue;} count+=1;').replace('eprintln!("PART','if count>50{return;} eprintln!("PART')
r=Path(os.environ['D'])/('review_cq2_cost_'+os.environ['RUN']+'.rs')
r.write_text(a)
q.write_text(f'#[path="{r}"] mod cost;')
PY
trap 'git checkout -- vendor/csg_brep_model/src/ops.rs; /bin/rm -f crates/model/tests/review_cq2_cost.rs' EXIT
bash "$D/run" "$RUN"_cost cargo test --release --offline -p solid-model --test review_cq2_cost -- tracked --nocapture --test-threads=1
