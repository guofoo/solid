//! Review EC probe (not for commit): the flared arc part's Fillet 2 and Chamfer 1 of the 0.4 mm edge.
use solid_engine::MeshEngine;
use solid_model::Document;
use std::time::Duration;
const FINAL: Duration = Duration::from_secs(120);
#[test]
fn review_ec_flared() {
    let text = include_str!("/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ec/probes/flared-arc.solid.unchecked");
    let base = Document::from_json(text).unwrap();
    let stock = base.tagged_solid_of(2).unwrap();
    for (route, mut e) in [("exact", MeshEngine::new()), ("mesh_only", MeshEngine::mesh_only())] {
        match e.build_within(&stock, FINAL) {
            Ok(m) => println!("FL\tstock\t{route}\texact={}\traw_V={:.6}\tshown={:.6}±{:.6}", m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error),
            Err(x) => println!("FL\tstock\t{route}\tERR {}", x.message),
        }
    }
    for round in [true, false] {
        let mut doc = Document::from_json(text).unwrap();
        let id = if round { doc.fillet(2, 2., vec![[0., 0., 10.]]) } else { doc.chamfer(2, 1., vec![[0., 0., 10.]]) }.unwrap();
        let solid = doc.tagged_solid_of(id).unwrap();
        for (route, mut e) in [("exact", MeshEngine::new()), ("mesh_only", MeshEngine::mesh_only())] {
            match e.build_within(&solid, FINAL) {
                Ok(m) => println!("FL\t{}\t{route}\texact={}\traw_V={:.6}\tshown={:.6}±{:.6}\truns={:?}\treason={:?}", if round {"F2"} else {"C1"}, m.exact, m.volume, m.shown_volume(0.).value, m.shown_volume(0.).error, m.finish_runs, m.approximation_reason()),
                Err(x) => println!("FL\t{}\t{route}\tERR {}", if round {"F2"} else {"C1"}, x.message),
            }
        }
    }
}
