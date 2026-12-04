use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{Document, ExtrusionEnd, ItemId, PlaneSupport, ReferencePlane, RevolveAxis, Shape, ShapeKind};

fn boxed(d: &mut Document, at: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: 20., height: 10., depth: 10. });
    d.set_position(b, at);
    b
}
fn parts(d: &Document) -> String {
    let mut e = MeshEngine::new();
    d.roots().into_iter().filter(|i| i.is_body()).map(|i| {
        let m = e.build(&d.solid_of(i.id).unwrap()).unwrap();
        format!("{}={:.4}{}", d.part_name(i.id).unwrap_or(i.name.clone()), m.volume, if m.exact { "" } else { "~" })
    }).collect::<Vec<_>>().join(" ")
}
fn cut(label: &str, d: &mut Document, s: ItemId, command: &str, turn: Option<(RevolveAxis, f64)>) -> Option<ItemId> {
    let draft = d.draft_cut(command, &[s], None);
    let draft = match (draft, turn) { (Ok(x), Some((a, t))) => x.with_turn(a, t), (x, _) => x };
    let draft = match draft { Ok(x) => x, Err(e) => { println!("RC3 {label} [{command}]: REFUSED {e} | {}", parts(d)); return None } };
    let edit = match draft.build(&mut MeshEngine::new(), &|| false) { Ok(x) => x, Err(e) => { println!("RC3 {label} [{command}]: REFUSED {} | {}", e.message, parts(d)); return None } };
    match d.commit_extrusion(edit) {
        Ok((c, _)) => {
            let into = d.inputs_of(c).first().and_then(|i| d.part_name(i.id).or(Some(i.name.clone())));
            println!("RC3 {label} [{command}]: cut {into:?} | {}", parts(d));
            Some(c)
        }
        Err(e) => { println!("RC3 {label} [{command}]: commit refused {e}"); None }
    }
}
fn rect(d: &mut Document, s: ItemId, c: [f64; 2], size: [f64; 2]) { d.try_sketch_add(s, Outline::Rect { center: c, size }).unwrap(); }

fn face(doc: &Document, body: ItemId, at: [f64; 3], normal: [f64; 3]) -> (solid_model::PlaneFace, solid_engine::PickName) {
    let mesh = MeshEngine::new().build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let f = mesh.face_at(at, normal).unwrap();
    let (name, grid, plane) = mesh.sketch_support(f as usize).unwrap();
    (solid_model::PlaneFace { target: body, grid, plane }, name)
}

#[test]
fn zzk_rc3_midway_between_two_parts() {
    // A at z -5..5, B at z -25..-15; a plane midway between A's back face and B's front face (z = -10).
    for order in ["A then B", "B then A"] {
        for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
            let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); let b = boxed(&mut d, [0., 0., -20.]);
            let fa = face(&d, a, [0., 0., -5.], [0., 0., -1.]);
            let fb = face(&d, b, [0., 0., -15.], [0., 0., 1.]);
            let (faces, names) = if order == "A then B" { ([fa.0, fb.0], vec![fa.1, fb.1]) } else { ([fb.0, fa.0], vec![fb.1, fa.1]) };
            let p = match d.add_reference_plane(ReferencePlane { support: PlaneSupport::Midway(faces), offset: 0. }, names) { Ok(p) => p, Err(e) => { println!("RC3 midway refused {e}"); continue } };
            let s = d.add_sketch_on_plane(p).unwrap(); rect(&mut d, s, [3., 0.], [4., 4.]);
            println!("RC3   midway {order}: sketch_stock {:?} (A {a}, B {b})", d.sketch_stock(s));
            cut(&format!("midway plane, faces {order} (hand: 4*4*5 = 80 from whichever is cut)"), &mut d, s, command, turn);
        }
    }
    // An offset plane from A's back face, 10 out (z = -15): a plane made from A, the profile reaching B only.
    for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
        let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [0., 0., -30.]);
        let fa = face(&d, a, [0., 0., -5.], [0., 0., -1.]);
        let p = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(fa.0), offset: 15. }, vec![fa.1]).unwrap();
        let s = d.add_sketch_on_plane(p).unwrap(); rect(&mut d, s, [3., 0.], [4., 4.]);
        println!("RC3   offset from A's back face by 15 (z = -20): sketch_stock {:?}", d.sketch_stock(s));
        cut("plane offset 15 from A's back face, B at z -35..-25 (hand: B loses 80 if cut toward it)", &mut d, s, command, turn);
    }
}
