use solid_model::Document;
use solid_engine::{Plane,P2,Constraint::*,Segment};
use std::path::PathBuf;
fn on(a:f64)->P2{[10.*a.to_radians().cos(),10.*a.to_radians().sin()]}
#[test]fn distant_point_on_the_extended_circle(){
    let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
    let arc=d.sketch_add_path(s,on(0.),&[Segment::Arc{through:on(45.),to:on(90.)}],&[]).unwrap()[0];
    let q=d.sketch_add_point(s,on(180.),&[]).unwrap();
    let tie=d.sketch_constrain(s,PointOn(q,arc)).unwrap();
    let p=on(45.);d.sketch_add_path(s,[p[0],3.],&[Segment::Line{to:[p[0],12.]}],&[]).unwrap();
    let dir=PathBuf::from(std::env::var("REVIEW_SIDE").unwrap());
    d.save(&dir.join("round-extension-before.solid")).unwrap();
    eprintln!("BEFORE tie {tie} {:?} points {:?}",d.sketch_constraint_name(s,tie),d.sketch_geometry(s).unwrap().points);
    let r=d.sketch_trim(s,arc,on(75.)).unwrap();
    eprintln!("RECEIPT {r}");eprintln!("AFTER tie {:?}, points {:?}",d.sketch_constraint_name(s,tie),d.sketch_geometry(s).unwrap().points);
    d.save(&dir.join("round-extension-after.solid")).unwrap();
}

