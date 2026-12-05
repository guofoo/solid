use solid_engine::{Constraint, Engine, MeshEngine, ProjectedCurve};
use solid_model::Document;
use std::path::PathBuf;
#[path="support/temp_place.rs"] mod temp_place;

fn open(name:&str)->Document {
    let root=PathBuf::from(std::env::var("REPLAY_ROOT").unwrap());
    Document::open(&root.join(format!("{name}.solid"))).unwrap()
}

#[test]
fn replacing_one_hold_cannot_save_a_false_tangent() {
    let mut doc=open("replace-2-before");
    let query=MeshEngine::new().build(&doc.sketch_plane_query(2).unwrap()).unwrap();
    let edges=&query.sketch_edges;
    let other=edges.iter().find(|edge| edge.boundary &&
        matches!(edge.curve,Some(ProjectedCurve::Line{a,b}) if (a[0]+1.).abs()<1e-9 && (b[0]+1.).abs()<1e-9)).unwrap();
    doc.replace_part_edge(2,1,&[1],other,None,edges).unwrap();
    let place=temp_place::TempPlace::new("trim-review-valid-tangent");
    let path=place.join("saved.solid");
    doc.save(&path).unwrap();
    let opened=Document::open(&path).unwrap();
    assert_eq!(opened.to_json(),doc.to_json(),"reopening an explicit Save changed the relation or the sketch");
}

#[test]
fn trimming_outside_the_triangle_preserves_its_base() {
    let mut doc=open("angle-triangle-before");
    doc.sketch_trim(1,1,[5.,0.]).unwrap();
    let g=doc.sketch_geometry(1).unwrap();
    let (a,b)=g.curves.iter().find(|r|r.0==2).unwrap().1.ends().unwrap();
    let xy=|p|g.points.iter().find(|r|r.0==p).unwrap().1;
    let (p,q)=(xy(a),xy(b));let length=(p[0]-q[0]).hypot(p[1]-q[1]);
    assert!((length-10.).abs()<1e-9,"triangle's unclicked base is {length} mm");
}

#[test]
fn whole_trim_keeps_independent_survivors_as_free_as_delete() {
    let mut control=open("weld-input");
    control.sketch_remove_curve(1,1).unwrap();
    let mut doc=open("weld-input");
    doc.sketch_trim(1,1,[0.,-5.]).unwrap();
    assert_eq!(doc.sketch_state(1).unwrap().freedom,control.sketch_state(1).unwrap().freedom);
}

#[test]
fn shared_point_renumbering_keeps_the_named_tangent() {
    let mut doc=open("joint-input");
    doc.sketch_trim(1,4,[1.5,12.]).unwrap();
    let g=doc.sketch_geometry(1).unwrap();
    let contact=g.curves.iter().find(|r|r.0==3).unwrap().1.ends().unwrap().0;
    assert!(g.constraints.contains(&(1,Constraint::PointOn(contact,2))));
    assert!(g.constraints.contains(&(2,Constraint::TangentAt(3,2,contact))),"{:?}",g.constraints);
}

#[test]
fn zero_distance_and_coincident_report_the_same_freedom() {
    let freedom=|name| {
        let mut doc=open(name);
        assert!(doc.sketch_unconstrain(1,4));
        doc.sketch_state(1).unwrap().freedom
    };
    assert_eq!(freedom("f-zero-before"),freedom("f-zero-control"));
}
