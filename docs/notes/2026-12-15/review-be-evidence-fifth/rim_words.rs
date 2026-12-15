// Beside trial-control/hole.solid in the evidence directory. Run as a solid-model integration test.
use solid_engine::{Engine, MeshEngine, MeshHit, MeshPart};
use solid_model::Document;

#[test]
fn two_sketch_holes_on_a_loft_side_have_no_fifth_rim() {
    // The free points are at z = 14 and 6. Sketch 3's guide uses the two intervening IDs.
    let mut d=Document::from_json(include_str!("hole.solid")).unwrap();
    let body=5;
    let m=MeshEngine::new().build(&d.tagged_solid_of(body).unwrap()).unwrap();
    assert!(m.exact && (m.volume-(2000.-125.*std::f64::consts::PI)).abs()<0.001);
    let p=[5.,2.5,6.];
    let i=m.edge_at(p).unwrap();
    let hit=MeshHit{part:MeshPart::Edge(i),point:p,normal:[1.,0.,0.]};
    let picked=d.picked_surface(d.item(body).unwrap(),&m,hit).unwrap();
    let selected=picked.details.description.unwrap_or(&picked.origin).to_owned();
    let f=d.chamfer(body,1.,vec![p]).unwrap();
    d.set_pick_names(f,vec![Some(m.edge_name(i as usize).unwrap())]);
    let back=Document::from_json(&d.to_json()).unwrap();
    let panel=back.finish_edges(f).unwrap().names[0].clone().unwrap().description;
    let stored=back.item(f).unwrap().pick_names[0].clone().unwrap().description;
    let readings=[selected,panel,stored];
    println!("second of two bores, selection, Properties and file {readings:?}");
    assert!(readings.iter().all(|w| w.contains("Loft 1") && !w.contains("copy 5 of Hole 1")), "two bores, no copy 5: {readings:?}");
}
