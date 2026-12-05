use solid_model::Document; use solid_engine::{Curve,Constraint::*,Outline,Plane,Segment, P2};
use std::path::PathBuf;
fn ends(d:&Document,s:u64,id:u32)->(u32,u32){d.sketch_geometry(s).unwrap().curves.into_iter().find(|(k,_)|*k==id).unwrap().1.ends().unwrap()}
fn xy(d:&Document,s:u64,p:u32)->P2{d.sketch_geometry(s).unwrap().points.into_iter().find(|(k,_)|*k==p).unwrap().1}
fn unit(d:&Document,s:u64,l:u32)->P2{let(a,b)=ends(d,s,l);let(a,b)=(xy(d,s,a),xy(d,s,b));let u=[b[0]-a[0],b[1]-a[1]];let n=u[0].hypot(u[1]);[u[0]/n,u[1]/n]}
#[test]fn two_surviving_overhangs(){
    let out=PathBuf::from(std::env::var("REVIEW_SIDE").unwrap());
    let mut d=Document::new();let s=d.add_sketch(Plane::Xy);d.try_sketch_add(s,Outline::Circle{center:[0.,0.],radius:10.}).unwrap();
    let cut=d.sketch_add_path(s,[-15.,-7.5],&[Segment::Line{to:[15.,7.5]}],&[]).unwrap()[0];
    let reference=d.sketch_add_path(s,[18.,14.],&[Segment::Line{to:[22.,16.]}],&[]).unwrap()[0];
    d.sketch_constrain(s,Parallel(cut,reference)).unwrap();d.sketch_constrain(s,Length(cut,30_f64.hypot(15.))).unwrap();
    let orig=ends(&d,s,cut);
    d.save(&out.join("overhangs-before.solid")).unwrap();
    eprintln!("FIRST {}",d.sketch_trim(s,1,[0.,10.]).unwrap());eprintln!("FIRST geometry {:?}",d.sketch_geometry(s).unwrap().curves);
    d.save(&out.join("overhangs-once.solid")).unwrap();
    eprintln!("SECOND {}",d.sketch_trim(s,cut,[0.,0.]).unwrap());
    d.save(&out.join("overhangs-twice.solid")).unwrap();
    let g=d.sketch_geometry(s).unwrap();let mut lines=g.curves.iter().filter(|(id,c)|matches!(c,Curve::Line{..})&&*id!=reference).map(|q|q.0);let(l,r)=(lines.next().unwrap(),lines.next().unwrap());assert!(lines.next().is_none());
    let cosine=|d:&Document|{let(a,b)=(unit(d,s,l),unit(d,s,r));(a[0]*b[0]+a[1]*b[1]).abs().clamp(0.,1.).acos().to_degrees()};
    eprintln!("angle before drag {}",cosine(&d));
    d.sketch_move_point(s,orig.0,[-15.,-3.5]).unwrap();
    let angle=cosine(&d);eprintln!("angle after moving one outside end up 4 mm {}",angle);assert!(angle>1.);
}
