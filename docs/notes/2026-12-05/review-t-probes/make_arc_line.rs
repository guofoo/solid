use solid_engine::{Constraint::*, Plane,Segment};
use solid_model::Document;
use std::path::PathBuf;
#[test]fn an_independently_drawn_round_end(){
    let out=PathBuf::from(std::env::var("REVIEW_OLD").unwrap());
    for name in ["tied-arc-line","coincident-arc-line"]{
        let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
        let a=d.sketch_add_path(s,[10.,0.],&[Segment::Arc{through:[2f64.sqrt()*5.,2f64.sqrt()*5.],to:[0.,10.]}],&[]).unwrap()[0];
        let l=d.sketch_add_path(s,[0.,10.],&[Segment::Line{to:[-20.,10.4]}],&[]).unwrap()[0];
        let g=d.sketch_geometry(s).unwrap();
        let p=g.curves.iter().find(|c|c.0==l).unwrap().1.ends().unwrap().0;
        let q=g.curves.iter().find(|c|c.0==a).unwrap().1.ends().unwrap().1;
        if name=="tied-arc-line"{d.sketch_constrain(s,PointOn(p,a)).unwrap();}else{d.sketch_constrain(s,Coincident(p,q)).unwrap();}
        d.sketch_constrain(s,Tangent(l,a)).unwrap();
        d.save(&out.join(format!("{name}.solid"))).unwrap();
    }
}

