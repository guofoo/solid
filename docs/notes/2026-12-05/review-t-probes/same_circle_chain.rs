use solid_model::Document;
use solid_engine::{Constraint::*,Segment,Plane};
use std::path::PathBuf;
#[test]fn stops_on_one_analytic_circle(){
    let dest=PathBuf::from(std::env::var("REVIEW_OLD").unwrap());
    let a=10./2f64.sqrt();
    for (name,delta) in [("same-support",0.),("near-support",0.00001),("offset-support",0.01)]{
        let mut doc=Document::new();let s=doc.add_sketch(Plane::Xy);
        let arcs=doc.sketch_add_path(s,[10.,0.],&[Segment::Arc{through:[a,a],to:[0.,10.]},Segment::Arc{through:[-a,a+delta],to:[-10.,0.]}],&[]).unwrap();
        match doc.sketch_constrain(s,Tangent(arcs[0],arcs[1])){
            Ok(_)=>{eprintln!("ACCEPTED {name} {:?}",doc.sketch_state(s));doc.save(&dest.join(format!("{name}.solid"))).unwrap();}
            Err(e)=>eprintln!("REFUSED on main {name} {e}")
        }
    }
}

