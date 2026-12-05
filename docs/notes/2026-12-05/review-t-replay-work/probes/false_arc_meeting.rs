use solid_engine::{Constraint::*,Plane,Segment};
use solid_model::Document;
use std::path::PathBuf;
#[test]fn off_arc_end_is_not_a_meeting_of_the_trimmed_curves(){
    let dest=PathBuf::from(std::env::var("REVIEW_DEST").unwrap());
    for with_tangent in [false,true]{
        let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
        let arc=d.sketch_add_path(s,[10.,0.],&[Segment::Arc{through:[50f64.sqrt(),50f64.sqrt()],to:[0.,10.]}],&[]).unwrap()[0];
        let line=d.sketch_add_path(s,[-10.,0.],&[Segment::Line{to:[-10.,5.]}],&[]).unwrap()[0];
        let pt=d.sketch_geometry(s).unwrap().curves.iter().find(|c|c.0==line).unwrap().1.ends().unwrap().0;
        d.sketch_constrain(s,PointOn(pt,arc)).unwrap();
        if with_tangent{eprintln!("add tangent {:?}",d.sketch_constrain(s,Tangent(line,arc)));}
        d.save(&dest.join(format!("off-arc-{with_tangent}-before.solid"))).unwrap();
        eprintln!("POINTS BEFORE {:?}",d.sketch_state(s).unwrap().points);
        let receipt=d.sketch_trim(s,arc,[50f64.sqrt(),50f64.sqrt()]);
        eprintln!("tangent {with_tangent} trim result {receipt:?}, survivors {:?}",d.sketch_geometry(s).unwrap().curves);
        d.save(&dest.join(format!("off-arc-{with_tangent}-after.solid"))).unwrap();
    }
}

