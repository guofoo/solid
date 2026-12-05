include!("replay_edges_helpers.inc");
#[test]fn make_guides(){use solid_model::{LooseCurve,SketchPoint::At};for name in ["thin","clear"]{let(mut d,s)=simple();l(&mut d,s,[-20.,0.],[20.,0.]);let y=if name=="thin"{0.25}else{2.};let guide=d.sketch_add_curve(s,LooseCurve::Line{a:At([-20.,y]),b:At([20.,y])}).unwrap();l(&mut d,s,[5.,-8.],[5.,8.]);save(&mut d,&format!("near-guide-{name}"));let before=d.to_json();let msg=d.sketch_trim(s,guide,[12.,y]);eprintln!("GUIDE {name} {msg:?} unchanged={}",d.to_json()==before);}}

