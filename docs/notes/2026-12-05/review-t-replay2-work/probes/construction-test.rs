#[cfg(test)]
#[test]
fn reviewer_construction_roundtrip() {
    let dir=std::path::PathBuf::from(std::env::var("REPLAY_ROOT").unwrap());
    let mut d=Document::open(&dir.join("oblique-point-related.solid")).unwrap();
    let original=d.to_json();
    for on in [true,false] {
        let result=d.edit_sketch(1,None,|s,_|{ if on {s.construction.insert(2);} else {s.construction.remove(&2);} Ok(()) });
        let g=d.sketch_geometry(1).unwrap();
        eprintln!("CONSTRUCTION {} {:?} {:?} {:?}",on,result,g.constraints,d.take_name_notes());
        assert!(g.constraints.iter().any(|(id,c)|*id==5 && *c==Constraint::TangentAt(2,1,3)));
        let path=dir.join(format!("construction-{on}.solid"));d.save(&path).unwrap();
        let restored=Document::open(&path).unwrap();
        eprintln!("restored matches {}",restored.to_json()==d.to_json());
    }
    eprintln!("back to original bytes {}",original==d.to_json());
}
