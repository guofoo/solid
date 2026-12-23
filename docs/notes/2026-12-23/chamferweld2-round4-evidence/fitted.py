import os
from pathlib import Path
w=Path(os.environ['W'])
src=(w/'dw_item2_3.rs').read_text()
t=src[src.index('    let gaps_ft ='):src.index('    // 5. Two edges')]
t=t.replace('    let gaps_ft', '''//! The trim fitted at the cross bore has its own error even though
//! the straight chamfer does not reach the boss (review DW).
use super::*;
use solid_model::{Shape,ShapeKind};
#[test]
fn fitted_trim_and_weld_add(){
let mut misses=vec![];
let place=TempPlace::new("weld-trim");
    let gaps_ft''').replace('        // (c) FITTED TRIM HYPOTHESIS TEST: V-notch plate + two crossing cylinders on far back wall (outside cut, 1 loop per flat face!)','''        // A half-round boss. Integrate the bore by slicing both
        // cylinders at y=14.5+2 cos(theta) with Simpson weights.''').replace('let ch = chamfer_at(&mut d, stock_id, s, &[[15.0, 0.0, 0.0]], true);\n            let solid = d.tagged_solid_of(ch).unwrap();','let ch=super::contact::bevel(&mut d,stock_id,s,true);').replace('hand_prism_bottom_chamfer(&poly, 20.0, s)','contact::wedge(&poly,s)')
t=t[:t.index('            log.record')]+'''
for pass in ["built","open"]{
if pass=="open"{let path=place.join("trim.solid");d.save(&path).unwrap();d=Document::open(&path).unwrap();}
let mesh=built(&d.tagged_solid_of(ch).unwrap()).unwrap();
assert!(mesh.exact);
let vol=mesh.shown_volume(0.);
let area=mesh.shown_area(0.);
let (p,dc)=mesh.shown_centre(0.);
if (vol.value-v).abs()>vol.error || (area.value-a).abs()>area.error || (0..3).any(|i|(p[i]-c[i]).abs()>dc){
misses.push(format!("{gap} {pass} dV {} +/- {}",(vol.value-v).abs(),vol.error));
}
}
}
}
assert!(misses.is_empty(),"{misses:?}");
}
'''
(w/'trim.rs').write_text(t)
