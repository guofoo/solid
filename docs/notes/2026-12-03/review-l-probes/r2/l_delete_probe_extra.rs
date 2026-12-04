

/// Review L: the Face entry's Chamfer of 0.1 on each route: exact or not, its volume, the plain
/// cut's, and what the window would write.
#[test]
fn l_face_chamfers() {
    for r in ROUTES {
        let mut c = route(r, &HashSet::new());
        let plain = c.top.and_then(|t| build(&c.d, t).ok()).map(|m| (m.volume, m.exact));
        if entry(&mut c, Entry::Face).is_err() { println!("L chamfer {r:?}: no Face cell"); continue; }
        let dep = c.id("dep").unwrap();
        match MeshEngine::new().build(&c.d.tagged_solid_of(dep).unwrap()) {
            Ok(m) => {
                let v = m.shown_volume(c.d.sketch_miss(dep));
                println!("L chamfer {r:?}: exact={} reason={:?} volume {:.6} plain cut {:?}; window: value {:.4} +- {:.4} written {} ; plain - chamfered = {:.6}",
                    m.exact, m.approximation_reason(), m.volume, plain, v.value, v.error, v.shown(), plain.map_or(0., |p| p.0) - m.volume);
            }
            Err(e) => println!("L chamfer {r:?}: error {}", e.message),
        }
    }
}

/// Review L: does the table's measure (volume, and bounds from the mesh's vertices) see a radial
/// Hole moved along a cylinder by 4 mm and by 0.05 mm?
#[test]
fn l_moved_hole_seen() {
    let mut measures = vec![];
    for shift in [0., 4., 0.05] {
        let mut d = Document::new();
        let cyl = d.add(ShapeKind::Cylinder);
        d.set_shape(cyl, Shape::Cylinder { radius: 12., height: 40. });
        d.set_position(cyl, [0.; 3]);
        let mesh = build(&d, cyl).unwrap();
        let p: P3 = [12., -5. + shift, 0.];
        let face = mesh.face_at(p, [1., 0., 0.]).unwrap();
        let pick = mesh.cylinder_hole_pick(MeshHit { part: MeshPart::Face(face), point: p, normal: [1., 0., 0.] }).unwrap().unwrap();
        let h = d.hole_on_cylinder(cyl, pick, 4.).unwrap();
        let ps = parts(&d).unwrap();
        println!("L moved hole by {shift}: parts {:?}", ps);
        measures.push(ps);
    }
    println!("L the table's close() sees 4 mm: {}, sees 0.05 mm: {}", !close(&measures[0], &measures[1]), !close(&measures[0], &measures[2]));
}
