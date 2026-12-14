use solid_engine::{MeshEngine, Outline, Plane, Segment};
use solid_model::Document;

#[test]
fn distinct_picks_across_a_notch_keep_their_own_rank() {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.sketch_add(s, Outline::Path {
        start: [-40., -25.],
        segments: [[-5.,-25.],[-5.,-15.],[5.,-15.],[5.,-25.],[40.,-25.],[40.,25.],[-40.,25.]]
            .map(|to| Segment::Line {to}).to_vec(),
    }).unwrap();
    for center in [[-20.,-16.],[20.,-15.],[0.,16.]] {
        d.sketch_add(s, Outline::Circle {center,radius:4.}).unwrap();
    }
    let id = d.extrude(s,15.).unwrap();
    let hist = d.build_history(id,&mut MeshEngine::new(),&||false).unwrap();
    let stock = hist.rows[&id].mesh.as_ref().unwrap();
    assert!(stock.exact);
    let points = vec![[20.,-25.,15.],[0.,25.,15.],[-20.,-25.,15.]];
    let names = points.iter().map(|&p| stock.edge_name(stock.edge_at(p).unwrap() as usize)).collect::<Vec<_>>();
    for (name,n) in names.iter().zip([5,7,1]) {
        assert_eq!(name.as_ref().unwrap().description,format!("Extrude 1 edge (Line {n} / end)"));
    }
    let f = d.chamfer(id,7.,points).unwrap();
    d.set_pick_names(f,names);
    let json = d.to_json();
    eprintln!("BEGIN DOCUMENT\n{json}\nEND DOCUMENT");
    let reopened = Document::from_json(&json).unwrap();
    let hist = reopened.build_history(f,&mut MeshEngine::new(),&||false).unwrap();
    let said = hist.rows[&f].reason().unwrap();
    eprintln!("REOPEN {said}");
    assert_eq!(said, "The face of Extrude 1 is 5 mm wide beside this edge, Extrude 1 edge (Line 7 / end). A 7 mm chamfer needs 7 mm.");
}
