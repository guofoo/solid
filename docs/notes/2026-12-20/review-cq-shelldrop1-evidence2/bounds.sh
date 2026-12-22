set -e
python3 - <<'PY'
from pathlib import Path
import os
D=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/src/ops/shell_check.rs')
s=p.read_text()
key='''            Ok(nurb_bound_against_cylinder(
                k, shell, id, mid, normal, axis, kappa, wall, budget_d, budget_a,
            )?
            .is_some())'''
assert key in s
s=s.replace(key,'''            let result=nurb_bound_against_cylinder(
                k, shell, id, mid, normal, axis, kappa, wall, budget_d, budget_a,
            )?;
            if let Some((d,a))=result{
                eprintln!("BOUND\\t{id:?}\\t{wall}\\t{d:e}\\t{a:e}\\t{budget_d:e}\\t{budget_a:e}\\t{:e}\\t{:e}",d+(DIST-budget_d),a+(ANGLE-budget_a));
            }
            Ok(result.is_some())''')
p.write_text(s)
q=Path('crates/model/tests/review_cq2_bounds.rs')
q.write_text(f'#[path="{D}/review_cq2_trial.rs"] mod bounds;')
PY
trap 'git checkout -- vendor/csg_brep_model/src/ops/shell_check.rs; /bin/rm -f crates/model/tests/review_cq2_bounds.rs' EXIT
bash "$D/run" bounds cargo test --release --offline -p solid-model --test review_cq2_bounds -- matrix --nocapture --test-threads=1
