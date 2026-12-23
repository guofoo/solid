use solid_engine::{MeshEngine, FacePick, Plane, Outline};
use solid_model::Document;
use std::time::Duration;
#[test]
fn loft_at_side() {
 for (stock, k) in [("interpolated",1.0_f64),("interpolated",2.0),("saved",1.0)] {
  for drilled in [false,true] {
   let (d,id) = if stock=="saved" {
    let s=include_str!("../../../docs/notes/2026-12-15/review-bq-evidence/parts/m-rect-top-together.solid.unchecked");
    (Document::from_json(s).unwrap(),if drilled{7}else{6})
   } else {
    let mut d=Document::new();
    let mut sections=vec![];
    for (y,r) in [(0.,8.),(20.,11.5),(40.,15.)] {
     let i=d.add_sketch_placed(Plane::Xz,[0.,y*k,0.],[0.;3]).unwrap();
     d.sketch_add(i,Outline::Rect{center:[0.;2],size:[r*2.*k,r*k]}).unwrap();
     sections.push(i);
    }
    let a=d.loft(&sections).unwrap();
    let b=d.fillet(a,2.*k,vec![[0.,0.,4.*k]]).unwrap();
    let c=d.chamfer(b,k,vec![[11.5*k,20.*k,5.75*k]]).unwrap();
    let id=if drilled{d.hole(c,5.*k,None,FacePick{point:[0.,40.*k,0.],normal:[0.,1.,0.]}).unwrap()}else{c};
    (d,id)
   };
   let body=d.tagged_solid_of(id).unwrap();
   let m=MeshEngine::mesh_only().build_within(&body,Duration::from_secs(120)).unwrap();
   let x=m.positions.iter().filter(|p| (p[1] as f64).abs()<0.001*k).map(|p|p[0] as f64).fold(f64::NEG_INFINITY,f64::max);
   let v=m.shown_volume(d.sketch_miss(id));
   let a=m.shown_area(d.sketch_miss(id));
   let hand=(40.*818./3.-11.270367088656-23.720488-if drilled{bore(stock=="saved")}else{0.})*k.powi(3);
   println!("\nDATA\t{stock}\t{k}\t{drilled}\t{}\t{x}\t{}\t{}\t{}\t{hand}\t{}\t{}\t{}",8.*k,m.volume,v.value,v.error,a.value,a.error,m.area);
  }
 }
}

// Clip the off-centre disk at each y against the +Z round or wall.
fn bore(offset:bool)->f64 {
 let b=7.0f64/80.;
 let zc=4.+2.*b-2.*b.hypot(1.);
 let n=200000;
 let dy=40./n as f64;
 (0..n).map(|i| {
    let y=(i as f64+0.5)*dy;
    let z=if y<2.-2.*b/b.hypot(1.) {zc+(4.-(y-2.).powi(2)).sqrt()}else{4.+b*y};
    let h=((z-if offset{3.}else{0.})/2.5).clamp(-1.,1.);
    dy*6.25*(std::f64::consts::PI-h.acos()+h*(1.-h*h).sqrt())
 }).sum()
}
