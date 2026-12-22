set -e
python3 - <<'PY'
from pathlib import Path
import os
d=Path(os.environ['D'])
p=Path('vendor/csg_brep_model/tests/kernel_tangent_end.rs')
s=p.read_text().replace('let table = cells();','''let full=cells();
    assert_eq!(full.len(),4032);
    let group:usize=std::env::var("CQ_GROUP").unwrap().parse().unwrap();
    let table=full[group*1008..(group+1)*1008].to_vec();''').replace('let r = guard::guarded','eprintln!("BEGIN\\t{c}");let r = guard::guarded').replace('let _ = send.send(match r {','eprintln!("END\\t{c}");let _ = send.send(match r {')
q=p.with_name('review_cq2_tangent.rs')
assert not q.exists()
q.write_text(s)
(d/q.name).write_text(s)
PY
trap '/bin/rm -f vendor/csg_brep_model/tests/review_cq2_tangent.rs; git status --short' EXIT
for i in 0 1 2 3; do
 CQ_GROUP=$i bash "$D/run" "tangent$i" cargo test --release --offline -p makepad-csg-brep-model --test review_cq2_tangent -- a_fillet_ending_where_the_face_beside_it_narrows_to_nothing_builds --exact --nocapture --test-threads=1 || tail -5 "$D/tangent$i.log"
done
