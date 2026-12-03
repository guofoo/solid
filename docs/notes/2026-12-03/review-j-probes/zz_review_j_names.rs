//! Review J throw-away probes: try to land a sketch on a wrong face under a right name.
use solid_engine::{Engine, MeshEngine};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, Plane3, Shape, ShapeKind};

fn boxed(doc: &mut Document, size: [f64; 3], at: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    doc.set_shape(id, Shape::Box { width: size[0], height: size[1], depth: size[2] });
    doc.set_position(id, at);
    id
}

/// Attach a new sketch to the face of `body` at `point` facing `normal`.
fn sketch_on(doc: &mut Document, e: &mut MeshEngine, body: ItemId, point: [f64; 3], normal: [f64; 3]) -> Option<ItemId> {
    let mesh = e.build(&doc.tagged_solid_of(body).unwrap()).unwrap();
    let face = mesh.face_at(point, normal)? as usize;
    let Some((name, grid, plane)) = mesh.sketch_support(face) else {
        println!("  no sketch support at {point:?}");
        return None;
    };
    println!("  picked '{}' at {point:?}", name.description);
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sk = doc.add_sketch(plane);
    doc.attach_sketch(sk, body, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    Some(sk)
}

fn where_is(doc: &Document, e: &mut MeshEngine, sk: ItemId, label: &str) {
    match e.build(&doc.sketch_plane_query(sk).unwrap()) {
        Ok(m) => {
            let f = m.sketch_frame.unwrap();
            println!("NAMES {label}: frame at {:?} rot {:?} boundary edges {}", f.position.map(|v| (v * 1e6).round() / 1e6), f.rotation.map(|v| (v * 1e6).round() / 1e6), m.sketch_edges.iter().filter(|x| x.boundary).count());
            let b: Vec<String> = m.sketch_edges.iter().filter(|x| x.boundary).map(|x| format!("{:?}", x.curve)).collect();
            println!("        boundary: {}", b.join(" ; ").chars().take(400).collect::<String>());
        }
        Err(err) => println!("NAMES {label}: ERR {}", err.message),
    }
}

#[test]
fn review_j_names() {
    let mut e = MeshEngine::new();
    // N1: a pattern whose count goes from 4 to 2 with a sketch on copy 3.
    {
        let mut doc = Document::new();
        let b = boxed(&mut doc, [10., 10., 10.], [0., 0., 0.]);
        let p = doc.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 }).unwrap();
        println!("N1");
        let sk = sketch_on(&mut doc, &mut e, p, [40., 5., 0.], [0., 1., 0.]).unwrap();
        where_is(&doc, &mut e, sk, "N1 copy 3 as made (x=40)");
        doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 4 });
        where_is(&doc, &mut e, sk, "N1 spacing 30 (want x=60)");
        doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 2 });
        where_is(&doc, &mut e, sk, "N1 count 2 (want a refusal)");
        doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 3 });
        where_is(&doc, &mut e, sk, "N1 count 3 (want x=60)");
        // N3: the seed becomes a sphere: no flat face on any copy.
        doc.set_shape(b, Shape::Sphere { radius: 5. });
        where_is(&doc, &mut e, sk, "N3 seed a sphere (want a refusal)");
        doc.set_shape(b, Shape::Cylinder { radius: 5., height: 10. });
        where_is(&doc, &mut e, sk, "N3 seed a cylinder (top flat, want x=60 y=5 or a refusal)");
    }
    // N2: a Mirror of a Mirror; sketch on the copy of the copy, then move the seed.
    {
        let mut doc = Document::new();
        let b = boxed(&mut doc, [10., 10., 10.], [10., 0., 0.]);
        let m1 = doc.mirror_with_mode(b, Plane3::Yz, 0., true, true).unwrap();
        let m2 = doc.mirror_with_mode(m1, Plane3::Xy, 20., true, true).unwrap();
        let mesh = e.build(&doc.tagged_solid_of(m2).unwrap()).unwrap();
        println!("N2 volume {} (want 4000)", mesh.volume);
        // The -X face of the box at (-10, 0, 40) is the copy (second mirror) of the copy (first mirror).
        println!("N2");
        let sk = sketch_on(&mut doc, &mut e, m2, [-15., 0., 40.], [-1., 0., 0.]);
        if let Some(sk) = sk {
            where_is(&doc, &mut e, sk, "N2 as made (want x=-15)");
            doc.set_position(b, [12., 0., 3.]);
            where_is(&doc, &mut e, sk, "N2 seed moved to (12,0,3) (want x=-17, the box at z=37)");
            doc.set_position(b, [-30., 0., 0.]);
            where_is(&doc, &mut e, sk, "N2 seed moved across the plane to x=-30 (want x=+35 or a refusal)");
        }
        // Also a sketch on the +X face of the box at (10,0,40) (copy by the second mirror only).
    }
    // N4: a face divided in three; the slots then reordered.
    {
        let mut doc = Document::new();
        let plate = boxed(&mut doc, [80., 10., 40.], [0., 0., 0.]);
        let a = boxed(&mut doc, [4., 10., 60.], [-20., 5., 0.]);
        let bb = boxed(&mut doc, [4., 10., 60.], [20., 5., 0.]);
        let cut = doc.combine(CombineMode::Cut, &[plate, a, bb]).unwrap();
        println!("N4");
        let sk = sketch_on(&mut doc, &mut e, cut, [0., 5., 0.], [0., 1., 0.]).unwrap();
        where_is(&doc, &mut e, sk, "N4 middle piece as made");
        doc.set_position(a, [30., 5., 0.]);
        where_is(&doc, &mut e, sk, "N4 slot A moved right of B");
        doc.set_position(a, [-20., 5., 0.]);
        where_is(&doc, &mut e, sk, "N4 slot A back");
        doc.set_shape(a, Shape::Box { width: 40., height: 10., depth: 60. });
        doc.set_position(a, [0., 5., 0.]);
        where_is(&doc, &mut e, sk, "N4 middle piece removed whole (want a refusal)");
        let saved = doc.to_json();
        let reopened = Document::from_json(&saved).unwrap();
        println!("NAMES N4 round trip same bytes: {}", reopened.to_json() == saved);
    }
    // N5: two coplanar faces of one maker (two outlines of one Extrude); the outlines swap places.
    {
        use solid_engine::{Outline, Plane};
        let mut doc = Document::new();
        let s = doc.add_sketch(Plane::Xy);
        let o1 = doc.try_sketch_add(s, Outline::Rect { center: [-20., 0.], size: [10., 10.] }).unwrap();
        let o2 = doc.try_sketch_add(s, Outline::Rect { center: [20., 0.], size: [10., 10.] }).unwrap();
        let ex = doc.extrude(s, 10.).unwrap();
        println!("N5");
        let sk = sketch_on(&mut doc, &mut e, ex, [20., 0., 10.], [0., 0., 1.]).unwrap();
        where_is(&doc, &mut e, sk, "N5 on outline 2's top as made");
        doc.sketch_set(s, o2, Outline::Rect { center: [-50., 0.], size: [10., 10.] });
        where_is(&doc, &mut e, sk, "N5 outline 2 moved to x=-50 (boundary should follow)");
        doc.sketch_remove(s, o2);
        where_is(&doc, &mut e, sk, "N5 outline 2 removed (want a refusal, not outline 1's top)");
        let _ = o1;
    }
}

#[test]
fn review_j_names_hole_on_copy() {
    use solid_engine::{MeshHit, MeshPart};
    use solid_model::HoleSpec;
    let mut e = MeshEngine::new();
    // A Hole at a sketch point on copy 3's top, then the count 4 -> 2 -> 4.
    let mut doc = Document::new();
    let b = boxed(&mut doc, [10., 10., 10.], [0., 0., 0.]);
    let p = doc.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 }).unwrap();
    let sk = sketch_on(&mut doc, &mut e, p, [40., 5., 0.], [0., 1., 0.]).unwrap();
    let q = e.build(&doc.sketch_plane_query(sk).unwrap()).unwrap();
    let f = q.sketch_frame.unwrap();
    println!("HOLECOPY frame {:?}", f.position);
    // The point at the centre of copy 3's top, in sketch coordinates: the frame is at the origin's projection, x along +X.
    doc.sketch_add_point(sk, [40., 0.], &[]).unwrap();
    let h = doc.hole_at_sketch_points(p, sk, HoleSpec::default(), 4., None);
    println!("HOLECOPY hole: {:?}", h);
    if let Ok(h) = h {
        let v = |doc: &Document, e: &mut MeshEngine| e.build(&doc.tagged_solid_of(h).unwrap()).map(|m| format!("{:.6}", m.volume)).map_err(|x| x.message.clone());
        println!("HOLECOPY count 4: {:?} want {:.6}", v(&doc, &mut e), 4000. - std::f64::consts::PI * 4. * 10.);
        doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 });
        println!("HOLECOPY count 2: {:?}", v(&doc, &mut e));
        doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 });
        println!("HOLECOPY count 4 again: {:?}", v(&doc, &mut e));
    }
    // A radial Hole on copy 3 of a pattern of cylinders, then the count 4 -> 2.
    let mut doc = Document::new();
    let c = doc.add(ShapeKind::Cylinder);
    doc.set_shape(c, Shape::Cylinder { radius: 5., height: 20. });
    doc.set_position(c, [0.; 3]);
    let p = doc.pattern(c, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 4 }).unwrap();
    let m = e.build(&doc.tagged_solid_of(p).unwrap()).unwrap();
    let face = m.face_at([40., 0., 5.], [0., 0., 1.]).unwrap();
    let pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point: [40., 0., 5.], normal: [0., 0., 1.] }).unwrap().unwrap();
    println!("RADCOPY pick '{}'", pick.face.description);
    let h = doc.hole_on_cylinder(p, pick, 2.).unwrap();
    let v = |doc: &Document, e: &mut MeshEngine| e.build(&doc.tagged_solid_of(h).unwrap()).map(|m| format!("{:.6}", m.volume)).map_err(|x| x.message.clone());
    println!("RADCOPY count 4: {:?}", v(&doc, &mut e));
    doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 });
    println!("RADCOPY count 2: {:?}", v(&doc, &mut e));
    doc.set_pattern(p, PatternKind::Linear { axis: Axis::X, spacing: 30., count: 4 });
    let m2 = e.build(&doc.tagged_solid_of(h).unwrap());
    println!("RADCOPY spacing 30 count 4: {:?}; hole on copy 3 at x=60? {:?}", v(&doc, &mut e), m2.ok().map(|m| (m.face_at([60., 0., 5.], [0., 0., 1.]).is_some(), m.face_at([60., 0., 0.], [1., 0., 0.]).is_some())));
}
