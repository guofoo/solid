use solid_model::{Document, Shape, ShapeKind};
#[test]
fn zzk_g5_window_fixtures() {
    for (name, kind, t, twice) in [("ball03", 0, 0.3, false), ("ball1", 0, 1., false), ("cyl2", 1, 2., false), ("ball3then1", 0, 3., true)] {
        let mut d = Document::new();
        let s = if kind == 0 { let s = d.add(ShapeKind::Sphere); d.set_shape(s, Shape::Sphere { radius: 10. }); s }
                else { let s = d.add(ShapeKind::Cylinder); d.set_shape(s, Shape::Cylinder { radius: 10., height: 20. }); s };
        let sh = d.shell(s, t, None).unwrap();
        if twice { d.shell(sh, 1., None).unwrap(); }
        std::fs::write(format!("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/g5w/{name}.solid"), d.to_json()).unwrap();
    }
}
