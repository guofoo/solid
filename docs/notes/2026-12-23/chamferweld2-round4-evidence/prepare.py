import os
from pathlib import Path
w=Path(os.environ['W']);s=w.parent;e=Path(os.environ['E'])/'probes'
for name in ['dw_regressions_vs_base','dw_item2_3','dw_item4_5','dw_item6_7_9']:
 src=(e/(name+'.rs')).read_text().replace('/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/tables',str(w)).replace('/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/notes/chamferweld2-evidence/parts3.tsv',str(s/'parts3.tsv'))
 if '6_7' in name:
  src=src.replace('for _ in 0..4 {','for _ in 0..2 {').replace('.lines().skip(1)', '.lines().skip(1).take(474)')
 if 'regressions' in name:
  src=src.replace('let (c, dc) = m.shown_centre(0.0);','''let (c, dc) = m.shown_centre(0.0);
        if name.ends_with("_single") {
            let world=d.world_matrix(id);
            let mapped:[f64;3]=std::array::from_fn(|i|world[i][3]+(0..3).map(|j|world[i][j]*c[j]).sum::<f64>());
            eprintln!("ROOT {c:?} {mapped:?} {c_hand:?} {dc}");
            assert!((0..3).all(|i|(mapped[i]-c_hand[i]).abs()<=dc));
        }''')
 (w/(name+'.rs')).write_text(src)
