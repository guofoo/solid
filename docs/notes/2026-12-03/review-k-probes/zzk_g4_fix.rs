use solid_engine::Plane3;
use solid_model::{CombineMode, Document, Shape, ShapeKind};
#[test]
fn zzk_g4_window_fixtures() {
    // The filleted box, alone.
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box); d.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    d.fillet(b, 2., vec![]).unwrap();
    std::fs::write("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/g4w/filleted.solid", d.to_json()).unwrap();
    // The ball, alone; two balls mirrored (K2); a ball r10 less a cylinder r3 (napkin ring); a ball shelled 0.3.
    for (name, build) in [("ball", 0), ("mirrored", 1), ("ring", 2), ("shell", 3)] {
        let mut d = Document::new();
        let s = d.add(ShapeKind::Sphere); d.set_shape(s, Shape::Sphere { radius: 10. });
        match build {
            1 => { d.set_position(s, [15., 0., 0.]); d.mirror(s, Plane3::Yz, 0., true).unwrap(); }
            2 => { let c = d.add(ShapeKind::Cylinder); d.set_shape(c, Shape::Cylinder { radius: 3., height: 30. }); d.combine(CombineMode::Cut, &[s, c]).unwrap(); }
            3 => { println!("shell api: {:?}", d.shell(s, 0.3, None).is_some()); }
            _ => {}
        }
        std::fs::write(format!("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/g4w/{name}.solid"), d.to_json()).unwrap();
    }
}
