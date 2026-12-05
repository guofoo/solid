use solid_model::Document;
use solid_engine::Constraint::Fix;
use std::path::PathBuf;
#[test]fn freeze_the_previous_solved_pose(){
    let path=PathBuf::from(std::env::var("REVIEW_LOCKED").unwrap());let original=path.parent().unwrap().join("old/end-on-circle.solid");
    for seq in [[1,2,3],[3,1,2],[2,3,1]]{
        let mut d=Document::open(&original).unwrap();let s=d.items()[0].id;let name=format!("locked-{}{}{}.solid",seq[0],seq[1],seq[2]);
        for p in seq{eprintln!("{name} Fix{p} {:?}",d.sketch_constrain(s,Fix(p)));}
        let f=d.extrude(s,10.).unwrap();eprintln!("OLD {name} {f} {:?}",d.sketch_state(s));
        d.save(&path.join(&name)).unwrap();let reopened=Document::open(&path.join(&name)).unwrap();assert_eq!(reopened.to_json(),d.to_json());eprintln!("old open notes {:?}",reopened.open_notes());
    }
}
