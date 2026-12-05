use solid_model::Document;
use solid_engine::{Constraint::*,Segment,Plane};
use std::path::PathBuf;
#[test]fn integer_points_on_a_common_support(){
    let dir=PathBuf::from(std::env::var("REVIEW_OLD").unwrap());
    for (name,r,u,v) in [("three-four-five",5.,3.,4.),("five-twelve-thirteen",13.,5.,12.),("seven-twentyfour-twentyfive",25.,7.,24.)]{
        let mut d=Document::new();let s=d.add_sketch(Plane::Xy);
        let a=d.sketch_add_path(s,[r,0.],&[Segment::Arc{through:[u,v],to:[0.,r]},Segment::Arc{through:[-u,v],to:[-r,0.]}],&[]).unwrap();
        let outcome=d.sketch_constrain(s,Tangent(a[0],a[1]));
        eprintln!("{name} {outcome:?}");if outcome.is_ok(){d.save(&dir.join(format!("{name}.solid"))).unwrap();}
    }
}

