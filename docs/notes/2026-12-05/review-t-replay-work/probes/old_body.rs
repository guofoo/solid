use solid_model::Document;
use std::path::PathBuf;
#[test]fn extrude_the_old_tangent_circle(){
    let folder=PathBuf::from(std::env::var("REVIEW_BODY").unwrap());
    let mut doc=Document::open(&folder.parent().unwrap().join("old/end-on-circle.solid")).unwrap();
    let s=doc.items()[0].id;
    let f=doc.extrude(s,10.).unwrap();
    eprintln!("extrusion {f}; volume {:?}",doc.volume_of(f));
    doc.save(&folder.join("tangent-extruded.solid")).unwrap();
}
