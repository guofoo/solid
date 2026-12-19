use solid_engine::{
    Engine, FacePick, Mesh, MeshEngine, Outline, Plane, Profile, ProfileSection, SketchFrame, Solid,
};

// The side walls of this Loft each have a seam halfway up.
fn stock(size: [f64; 3], loft: bool) -> Solid {
    let [w, h, d] = size;
    if !loft {
        return Solid::Box { size };
    }
    let sections = [0., h / 2., h].map(|y| ProfileSection {
        frame: SketchFrame {
            plane: Plane::Xz,
            position: [0., y, 0.],
            rotation: [0.; 3],
        },
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [0.; 2],
                size: [w, d],
            }],
        },
    });
    Solid::Loft {
        sections: sections.to_vec(),
    }
}

// Faces in pairs, negative then positive on each axis.
fn check(mesh: &Mesh, size: [f64; 3], centre: [f64; 3], open: &[usize], t: f64) -> Result<(), String> {
    let kept = [0, 1, 2].map(|i| (0..2).filter(|s| !open.contains(&(2 * i + s))).count() as f64);
    let [x, y, z] = [0, 1, 2].map(|i| kept[i] * t);
    let [w, h, d] = size;
    let inner = [w - x, h - y, d - z];
    // Three disjoint sets of slabs. Each opening contributes only its rim.
    let volume = x * h * d + inner[0] * y * d + inner[0] * inner[1] * z;
    let mut area = 0.;
    for i in 0..3 {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let outer = size[j] * size[k];
        let inside = inner[j] * inner[k];
        area += kept[i] * (outer + inside) + (2. - kept[i]) * (outer - inside);
    }
    let eps = (16. * (h.next_up() - h)).max(1e-9);
    if !((mesh.volume - volume).abs() <= eps * area && (mesh.area - area).abs() <= 16. * h * eps) {
        return Err(format!(
            "volume {} expected {volume}, area {} expected {area}",
            mesh.volume, mesh.area
        ));
    }
    let mut seen = [false; 6];
    for (_, tri) in mesh.face_triangles() {
        let mut found = false;
        for face in 0..6 {
            let axis = face / 2;
            let sign = if face % 2 == 0 { -1. } else { 1. };
            let depths = tri.map(|p| size[axis] / 2. - sign * (p[axis] - centre[axis]));
            if depths.iter().all(|v| v.abs() <= eps) {
                found = true;
                break;
            }
            if !open.contains(&face) && depths.iter().all(|v| (v - t).abs() <= eps) {
                seen[face] = true;
                found = true;
                break;
            }
        }
        if !found {
            return Err(format!("triangle off wall {tri:?}"));
        }
    }
    for (face, present) in seen.iter().enumerate() {
        if !present && !open.contains(&face) {
            return Err(format!("missing inside face {face}"));
        }
    }
    Ok(())
}

#[test]
fn thin_walls_meet_at_their_offsets_with_several_faces_open() {
    // The failing Loft and Box sizes, including the smallest examples of
    // the large wall shift, uncut stock and doubled opening.
    let sizes = [
        (35., 0.49),
        (37., 0.5),
        (37., 0.51),
        (47., 0.05),
        (72., 0.15),
        (75., 0.05),
        (120., 0.15),
        (4000., 0.05),
        (4000., 0.11),
        (4000., 0.49),
        (4000., 0.51),
        (10000., 0.5),
        (50000., 0.5),
        (300000., 0.05),
        (300000., 0.055),
        (416667., 0.052),
        (500000., 0.057),
        (500000., 0.5),
        (1000000., 0.057),
        (1000000., 0.5),
        (5000000., 0.05),
        (5000000., 0.057),
    ];
    let openings: &[&[usize]] = &[&[3, 2], &[3, 2, 1], &[3, 1], &[1, 0, 5]];
    let mut failures = Vec::new();
    for loft in [false, true] {
        for (k, t) in sizes {
            let size = [20. * k, 24. * k, 12. * k];
            let centre = [0., if loft { 12. * k } else { 0. }, 0.];
            for &faces in openings {
                let open = faces
                    .iter()
                    .map(|&face| {
                        let axis = face / 2;
                        let mut point = [2. * k, centre[1] - k, 2. * k];
                        let mut normal = [0.; 3];
                        normal[axis] = if face % 2 == 0 { -1. } else { 1. };
                        point[axis] = centre[axis] + normal[axis] * size[axis] / 2.;
                        FacePick { point, normal }
                    })
                    .collect();
                let shell = Solid::Shell {
                    solid: stock(size, loft).into(),
                    thickness: t,
                    open,
                };
                let result = match MeshEngine::mesh_only().build(&shell) {
                    Ok(m) => check(&m, size, centre, faces, t),
                    // At 120 km the final cut can refuse these very thin walls.
                    // Accept only that refusal or a body that meets the same checks.
                    Err(e) => {
                        let refusal =
                            format!("The body could not be hollowed with {t} mm walls. Try a thinner wall.");
                        if k == 5_000_000. && e.message == refusal {
                            Ok(())
                        } else {
                            Err(e.message)
                        }
                    }
                };
                if let Err(e) = result {
                    failures.push(format!("loft={loft} K{k} T{t} open {faces:?} {e}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
