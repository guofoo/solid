use solid_engine::{Engine, FacePick, MeshEngine};
use solid_model::{Axis, Document, PatternKind, PatternDirection, Shape, ShapeKind};
#[test]
fn zzk_h3_coincide() {
    for (name, kind) in [
        ("upY2", PatternKind::Linear { axis: Axis::Y, spacing: 20., count: 2 }),
        ("gridXY", PatternKind::LinearGrid { axis: Some(Axis::X), spacing: 14., count: 3, second: PatternDirection { axis: Axis::Y, spacing: 12., count: 2 } }),
    ] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box); d.set_shape(b, Shape::Box { width: 100., height: 10., depth: 60. });
        let h = d.hole(b, 4., None, FacePick { point: [-40., 5., -18.], normal: [0., 1., 0.] }).unwrap();
        let p = d.pattern(h, kind).unwrap();
        let m = MeshEngine::new().build(&d.solid_of(p).unwrap()).unwrap();
        let bore = std::f64::consts::PI * 4. * 10.;
        println!("CO {name}: volume {:.4} = 60000 - {:.3} bores; left out {:?}", m.volume, (60000. - m.volume) / bore, m.left_out.iter().map(|c| c.reason.clone()).collect::<Vec<_>>());
        std::fs::write(format!("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/h3c/{name}.solid"), d.to_json()).unwrap();
    }
}
