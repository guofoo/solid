use solid_model::Document;
use solid_engine::Constraint::*;
use std::path::PathBuf;
#[test]fn restore_the_only_tangent(){
    let dir=PathBuf::from(std::env::var("REVIEW_OUT").unwrap());let mut d=Document::open(&dir.join("coarcs/same-support.solid")).unwrap();let s=1;
    fn brief(d:&Document){let st=d.sketch_state(1).unwrap();eprintln!("{} freedoms, redundant {:?}, points {:?}, radii {:?}",st.freedom,st.redundant,st.points,st.radii);}
    brief(&d);let (id,rel)=d.sketch_geometry(s).unwrap().constraints[0];assert!(matches!(rel,Tangent(..)));
    assert!(d.sketch_unconstrain(s,id));eprint!("WITHOUT TANGENT ");brief(&d);
    eprintln!("manual Tango {:?}",d.sketch_constrain(s,rel));brief(&d);
}

