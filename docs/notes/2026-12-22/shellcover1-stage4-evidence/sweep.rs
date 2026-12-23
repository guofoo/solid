use solid_engine::{FacePick, MeshEngine, Outline, Plane};
use solid_model::Document;
use std::time::Duration;
#[test]
fn sweep() {
    for k in [1., 2.] {
        let mut stock = Document::new();
        let ids = [ (0., 8.), (20., 11.5), (40., 15.) ].map(|(y, r)| {
            let id = stock.add_sketch_placed(Plane::Xz, [0., y*k, 0.], [0.; 3]).unwrap();
            stock.sketch_add(id, Outline::Rect{center:[0.;2], size:[2.*r*k, r*k]}).unwrap();
            id
        });
        let id = stock.loft(&ids).unwrap();
        for j in 2..=31 {
            let mut d = Document::from_json(&stock.to_json()).unwrap();
            let pick = FacePick{point:[3.*k,40.*k,2.*k], normal:[0.,1.,0.]};
            let shell = d.shell(id, j as f64 / 10. * k, Some(pick)).unwrap();
            let r=MeshEngine::mesh_only().build_within(&d.tagged_solid_of(shell).unwrap(),Duration::from_secs(120));
            eprintln!("SWEEP {k} {j} {:?}",r.map(|m|m.volume).map_err(|e|e.message));
        }
    }
}
