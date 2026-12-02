// Review E, second pass: names under an approximate Rib on a part with two coplanar
// bottom faces and two collinear bottom edges (a groove across the base).
use solid_engine::*;

fn path(corners: &[P2]) -> Solid {
    Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Path { start: [0., 0.], segments: corners.iter().map(|&to| Segment::Line { to }).collect() }] },
        plane: Plane::Xy, height: 80., both: true,
    }
}

fn grooved() -> Solid {
    let mut tag = NodeTag::new(1, "Extrude 1");
    tag.curves = (1..=6).map(|n| (n, format!("Line {n}"))).collect();
    let l = path(&[[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.]]).tagged(tag);
    let groove = Solid::Placed { solid: Box::new(Solid::Box { size: [10., 6., 100.] }), position: [25., 0., 0.], rotation: [0.; 3] }
        .tagged(NodeTag::new(2, "Groove"));
    let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(l), tools: vec![groove] }.tagged(NodeTag::new(3, "Cut 1"));
    Solid::Fillet { solid: Box::new(cut), radius: 5., edges: vec![[6., 6., 0.]] }.tagged(NodeTag::new(4, "Fillet 1"))
}

fn bent_rib(stock: Solid) -> Solid {
    Solid::Rib {
        solid: Box::new(stock),
        path: Box::new(SweepPath {
            frame: SketchFrame { plane: Plane::Xy, position: [0., 0., 30.], rotation: [0.; 3] },
            start: [6., 36.], segments: [[20., 25.], [36., 6.]].into_iter().map(|to| Segment::Line { to }).collect(), closed: false,
        }),
        thickness: 6., flipped: false, include_stock: true,
    }.tagged(NodeTag::new(5, "Bent rib"))
}

#[test]
fn probe_names_under_an_approximate_rib_match_the_exact_body_below() {
    let mut engine = MeshEngine::new();
    let exact = engine.build(&grooved()).unwrap();
    assert!(exact.exact);
    let approx = engine.build(&bent_rib(grooved())).unwrap();
    eprintln!("PROBE names: rib exact={} reason={:?}", approx.exact, approx.approximation_reason());
    let m = placement_matrix([0.; 3], [0.; 3]);
    // Faces: two coplanar bottom pieces, the groove floor, the touched base top, the wall's outside.
    for (p, n) in [([45., 0., -10.], [0., -1., 0.]), ([10., 0., -10.], [0., -1., 0.]), ([25., 3., 0.], [0., -1., 0.]),
                   ([50., 6., 0.], [0., 1., 0.]), ([50., 6., 30.], [0., 1., 0.]), ([0., 30., 0.], [-1., 0., 0.]), ([6., 50., 0.], [1., 0., 0.])] {
        let fe = exact.face_at(p, n).map(|i| exact.face_name(i as usize).cloned());
        let fa = approx.face_at(p, n).map(|i| approx.sketch_support(i as usize).map(|s| s.0));
        let same = match (&fe, &fa) { (Some(Some(a)), Some(Some(b))) => a.faces == b.faces, _ => false };
        eprintln!("PROBE face at {p:?}: approximate name {} the exact one{}", if matches!(fa, Some(Some(_))) { if same { "equals" } else { "DIFFERS FROM" } } else { "missing; no reference" },
            if matches!(fa, Some(Some(_))) && !same { format!(" exact={fe:?} approx={fa:?}") } else { String::new() });
        if let Some(Some(_)) = fa { assert!(same, "face at {p:?} took another face's name"); }
    }
    // Edges: two collinear pieces of the front-bottom edge, split by the groove.
    let bottom = FacePick { point: [45., 0., -10.], normal: [0., -1., 0.] };
    let names = |mesh: &std::sync::Arc<Mesh>| {
        let face = mesh.face_at(bottom.point, bottom.normal).unwrap() as usize;
        let name = if mesh.exact { mesh.face_name(face).cloned() } else { mesh.sketch_support(face).map(|s| s.0) };
        let hole = HolePlacement::new(mesh, m, bottom, name.as_ref());
        [[45., 0., 40.], [10., 0., 40.], [45., 0., -40.], [60., 0., 0.]].map(|p| {
            let h = hole.as_ref()?;
            h.edge_at(mesh.edge_at(p)? as usize, p)
        })
    };
    let (e, a) = (names(&exact), names(&approx));
    for i in 0..4 {
        let same = match (&e[i], &a[i]) { (Some(x), Some(y)) => x.faces == y.faces && x.ends == y.ends, _ => false };
        eprintln!("PROBE edge {i}: exact {} approx {} -> {}", e[i].is_some(), a[i].is_some(), if a[i].is_none() { "not offered" } else if same { "same" } else { "DIFFERENT" });
        if a[i].is_some() { assert!(same, "edge {i} took another edge's name: {:?} vs {:?}", e[i], a[i]); }
    }
}

#[test]
fn probe_a_hole_under_the_rib_on_an_inherited_face_is_refused() {
    let mut engine = MeshEngine::new();
    let approx = engine.build(&bent_rib(grooved())).unwrap();
    let m = placement_matrix([0.; 3], [0.; 3]);
    let open = FacePick { point: [50., 6., 30.], normal: [0., 1., 0.] };
    let face = approx.face_at(open.point, open.normal).unwrap() as usize;
    let name = approx.sketch_support(face).map(|s| s.0).expect("named");
    let hole = HolePlacement::new(&approx, m, open, Some(&name)).expect("placement on the open part of the face");
    // Under the rib footprint (z 27..33, x 14 is between the wall fillet and the rib line).
    let c = hole.coordinates(open);
    for (label, target) in [("open", open.point), ("under rib", [14., 6., 30.])] {
        let d = [target[0] - open.point[0], target[2] - open.point[2]];
        // try both axis assignments; report whichever lands on the target
        let mut results = vec![];
        for (u, v) in [(d[0], d[1]), (d[1], d[0]), (-d[0], d[1]), (d[0], -d[1]), (-d[1], d[0]), (d[1], -d[0])] {
            if let Ok((pick, _)) = hole.at_offset([c[0] + u, c[1] + v]) {
                if (pick.point[0] - target[0]).abs() < 1e-6 && (pick.point[2] - target[2]).abs() < 1e-6 { results.push("accepted"); }
            }
        }
        eprintln!("PROBE hole {label}: {}", if results.is_empty() { "refused" } else { "ACCEPTED" });
        if label == "under rib" { assert!(results.is_empty(), "a hole under the rib was accepted on the inherited face"); }
    }
}
