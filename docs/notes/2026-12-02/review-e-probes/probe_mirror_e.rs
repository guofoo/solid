// Review E probe: a feature Mirror of the bracket's slot cut whose copy lands in air.
use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, Plane3};

#[test]
fn probe_mirror_of_a_cut_into_air() {
    let doc0 = Document::open(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/bracket-slots.solid"))).unwrap();
    let cut = doc0.items().iter().find(|i| i.name == "Cut 1").unwrap().id;
    let base = MeshEngine::new().build(&doc0.tagged_solid_of(cut).unwrap()).unwrap();
    eprintln!("PROBE base: exact={} volume={}", base.exact, base.volume);
    for (plane, offset) in [(Plane3::Xz, 0.), (Plane3::Xz, -1.), (Plane3::Xy, 0.), (Plane3::Yz, 100.)] {
        let mut doc = Document::from_json(&doc0.to_json()).unwrap();
        let m = doc.mirror_with_mode(cut, plane, offset, true, false).unwrap();
        let built = MeshEngine::new().build(&doc.tagged_solid_of(m).unwrap());
        match built {
            Ok(mesh) => eprintln!("PROBE mirror {plane:?} at {offset}: exact={} volume={} reason={:?} report={:?}", mesh.exact, mesh.volume, mesh.approximation_reason(), mesh.combination),
            Err(e) => eprintln!("PROBE mirror {plane:?} at {offset}: error {}", e.message),
        }
    }
}
