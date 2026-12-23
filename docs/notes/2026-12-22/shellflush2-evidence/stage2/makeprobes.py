import os
from pathlib import Path
d=Path(os.environ['D'])
s=Path(os.environ['S'])
raw=(d/'ends.rs').read_text()
(s/'tracked.rs').write_text(raw[raw.index('#[test]'):raw.index('fn run(row:')])
(s/'figures.rs').write_text('''#[path="shell_flush/cases.rs"] mod cases;
#[path="shell_flush/document.rs"] mod document;
#[path="shell_flush/planes.rs"] mod planes;
use solid_engine::{MeshEngine,shown_step};
use std::time::Duration;

#[test]
fn figures(){
 for case in cases::reduction().into_iter().chain(cases::related()){
  let s=document::recipe(case);
  let hand=planes::figures(case);
  let mut engines=vec![("new",MeshEngine::new())];
  if matches!(case.shape,cases::Shape::Loft|cases::Shape::Wedge){engines.push(("cmd",MeshEngine::for_command()));}
  for (route,mut e) in engines {
    let name=format!("{:?}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{route}\\t{}\\t{}",case.shape,case.slope,case.wall,case.inset,case.length,case.width,case.height,hand[0],hand[1]);
    match e.build_within(&s,Duration::from_secs(120)){
      Err(err)=>eprintln!("ROW\\t{name}\\trefused\\t{}",err.message),
      Ok(mesh)=>{
        let [v,a]=[mesh.shown_volume(0.),mesh.shown_area(0.)];
        let ends=planes::seam(case);
        let mut nearest=vec![f64::INFINITY;ends.len()];
        for (_,tri) in mesh.face_triangles(){for p in tri{for (q,d) in ends.iter().zip(&mut nearest){*d=d.min((0..3).map(|i|(p[i]-q[i]).powi(2)).sum::<f64>().sqrt());}}}
        eprintln!("ROW\\t{name}\\t{}\\t{}\\t{}\\t{:.3}\\t{:.3}\\t{}\\t{}\\t{nearest:?}",if mesh.exact{"exact"}else{"tri"},mesh.volume,mesh.area,v.readable(None).unwrap(),a.readable(None).unwrap(),shown_step(v.error),shown_step(a.error));
      }
    }
  }
 }
}
''')
