use solid_model::Document;
use solid_engine::Constraint::*;
use std::path::PathBuf;
#[test]fn check_the_claim_against_readding_by_hand(){
    let out=PathBuf::from(std::env::var("REVIEW_SIDE").unwrap());let path=out.join("fixed-ends-after.solid");
    let mut d=Document::open(&path).unwrap();let s=d.items()[0].id;
    let print=|d:&Document|eprintln!("diagnostics {:?}", d.sketch_state(s).map(|x|(x.freedom,&x.redundant)));
    print(&d);
    eprintln!("change to 22 {:?}",d.sketch_set_dimension(s,2,22.));
    let mut d=Document::open(&path).unwrap();assert!(d.sketch_unconstrain(s,2));print(&d);
    eprintln!("restore original diameter by hand {:?}",d.sketch_constrain(s,Diameter(1,20.)));print(&d);
}
