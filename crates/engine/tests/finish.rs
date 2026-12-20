use solid_engine::*;
use std::f64::consts::PI;

fn block() -> Solid {
    Solid::Box { size: [60., 40., 20.] }
}
fn l() -> Solid {
    Solid::Extrude {
        plane: Plane::Xy,
        height: 10.,
        both: false,
        profile: Profile {
            outlines: vec![Outline::Path {
                start: [0., 0.],
                segments: [[80., 0.], [80., 20.], [20., 20.], [20., 40.], [0., 40.]]
                    .map(|to| Segment::Line { to })
                    .to_vec(),
            }],
        },
    }
}
fn fillet(source: Solid, radius: f64, edges: Vec<P3>) -> Solid {
    Solid::Fillet { solid: Box::new(source), radius, edges }
}
fn pick(point: P3, normal: P3) -> FacePick {
    FacePick { point, normal }
}
fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} expected {b} within {tol}");
}
fn mesh_only(s: &Solid) -> std::sync::Arc<Mesh> { MeshEngine::mesh_only().build(s).unwrap() }

fn build(s: &Solid) -> std::sync::Arc<Mesh> {
    MeshEngine::new().build(s).unwrap()
}

#[test]
fn a_boss_root_fillet_or_chamfer_stays_above_the_bottom_of_the_plate() {
    let plate = Solid::Box { size: [120., 10., 80.] };
    let boss = Solid::Placed {
        solid: Box::new(Solid::Cylinder { radius: 20., top_radius: 20., height: 25. }),
        position: [0., 17.5, 0.],
        rotation: [0.; 3],
    };
    let source = Solid::Boolean { mode: BoolMode::Union, a: Box::new(plate), tools: vec![boss] };
    let mut engine = MeshEngine::new();
    let before = engine.build(&source).unwrap();
    for size in [4., 6.] {
        let root = vec![[0., 5., -20.]];
        for (name, feature) in [
            ("fillet", fillet(source.clone(), size, root.clone())),
            ("chamfer", Solid::Chamfer { solid: Box::new(source.clone()), size, edges: root }),
        ] {
            // Rotate the filled section around the 20 mm boss. The quarter-round
            // area is r²(1-pi/4), with radial first moment r³(5/6-pi/4).
            // The bevel triangle has area r²/2 and its centroid is at r/3.
            let (area, moment) = if name == "fillet" {
                (size*size*(1.-PI/4.), size.powi(3)*(5./6.-PI/4.))
            } else { (size*size/2., size.powi(3)/6.) };
            let mesh = engine.build(&feature).unwrap();
            assert!(mesh.exact);
            near(mesh.volume, before.volume + 2.*PI*(20.*area+moment), 0.0001);
            assert_eq!((mesh.min,mesh.max), (before.min,before.max));
        }
    }
}

#[test]
fn one_box_edge_loses_the_volume_of_a_quarter_round_or_a_bevel() {
    let p = vec![[0., 20., 10.]];
    let expected = (1. - PI / 4.) * 4. * 60.;
    near(48000. - build(&fillet(block(), 2., p.clone())).volume, expected, 0.02 * expected);
    near(48000. - build(&Solid::Chamfer { solid: Box::new(block()), size: 2., edges: p }).volume, 120., 0.01);
}

#[test]
fn an_empty_pick_list_finishes_every_edge() {
    for s in [fillet(block(), 2., vec![]), Solid::Chamfer { solid: Box::new(block()), size: 2., edges: vec![] }] {
        let m = build(&s);
        for e in &build(&block()).edge_info {
            assert!(!m.edge_info.iter().any(|other| other.middle == e.middle));
        }
        assert!(m.volume < 48000. - 300.);
    }
}

#[test]
fn each_edge_midpoint_selects_just_its_own_chain() {
    let cut = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(block()),
        tools: vec![Solid::Cylinder { radius: 4., top_radius: 4., height: 50. }],
    };
    for source in [block(), l(), cut, fillet(block(), 2., vec![[0., 20., 10.]])] {
        let mut engine = MeshEngine::new();
        let before = engine.build(&source).unwrap();
        for e in &before.edge_info {
            let rounded = engine.build(&fillet(source.clone(), 0.5, vec![e.middle])).unwrap();
            // At a convex or concave sharp edge the old middle is no longer on the boundary.
            assert!(surface_distance(&rounded, e.middle) > 0.03, "{source:?}, {e:?}");
            for other in &before.edge_info {
                if other.middle != e.middle {
                    // On each rounded end the two trimmed lines (38, 18) and
                    // the quarter circle (radius 2) are one finish selection.
                    let end_chain = |member: &EdgeInfo| matches!(source, Solid::Fillet { .. })
                        && (member.middle[0].abs()-30.).abs()<1e-8
                        && [38.,18.,PI].iter().any(|len|(member.length-len).abs()<1e-6);
                    if end_chain(e) && end_chain(other) && (e.middle[0]-other.middle[0]).abs()<1e-8 {
                        assert!(surface_distance(&rounded,other.middle)>0.03);
                        continue;
                    }
                    assert!(
                        surface_distance(&rounded, other.middle) < 0.003,
                        "also changed {other:?} when picking {e:?}"
                    );
                }
            }
        }
    }
}

// Closest point on the union of the triangles (orthogonal projection inside, else nearest side).
fn surface_distance(mesh: &Mesh, p: P3) -> f64 {
    let sub = |a: P3, b: P3| std::array::from_fn(|i| a[i] - b[i]);
    let dot = |a: P3, b: P3| (0..3).map(|i| a[i] * b[i]).sum::<f64>();
    let cross = |a: P3, b: P3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    mesh.indices
        .chunks_exact(3)
        .map(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| mesh.positions[i as usize].map(f64::from));
            let n = cross(sub(b, a), sub(c, a));
            let sides = [(a, b), (b, c), (c, a)];
            if dot(n, n) > 0. && sides.iter().all(|&(a, b)| dot(cross(sub(b, a), sub(p, a)), n) >= 0.) {
                dot(sub(p, a), n).abs() / dot(n, n).sqrt()
            } else {
                sides
                    .map(|(a, b)| {
                        let d = sub(b, a);
                        let k = (dot(sub(p, a), d) / dot(d, d)).clamp(0., 1.);
                        let v = sub(sub(p, a), d.map(|x| x * k));
                        dot(v, v).sqrt()
                    })
                    .into_iter()
                    .fold(f64::INFINITY, f64::min)
            }
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn face_and_edge_tables_describe_the_triangles_and_segments() {
    let m = build(&block());
    assert_eq!((m.face_of.len(), m.edge_of.len()), (m.indices.len() / 3, m.edges.len()));
    assert_eq!((m.face_info.len(), m.edge_info.len()), (6, 12));
    for (id, f) in m.face_info.iter().enumerate() {
        assert_eq!(m.face_of.iter().filter(|&&i| i as usize == id).count(), 2);
        assert!([800., 1200., 2400.].contains(&f.area));
        let n = f.normal.unwrap();
        near(n.iter().map(|x| x * x).sum(), 1., 1e-12);
        assert!(n.iter().zip(f.middle).map(|(a, b)| a * b).sum::<f64>() > 0.);
        near(surface_distance(&m, f.middle), 0., 1e-8);
    }
    let cyl = build(&Solid::Cylinder { radius: 4., top_radius: 4., height: 20. });
    assert_eq!(cyl.face_info.iter().filter(|f| f.normal.is_none()).count(), 1);
    assert_eq!(cyl.edge_info.iter().filter(|e| e.closed).count(), 2);
}

#[test]
fn a_blind_or_through_hole_follows_each_face_normal() {
    for (rotation, n, point, h) in [
        ([0.; 3], [0., 1., 0.], [0., 20., 0.], 40.),
        ([0.; 3], [1., 0., 0.], [30., 0., 0.], 60.),
        ([0., 0., 30.], [-0.5, 3f64.sqrt() / 2., 0.], [-10., 10. * 3f64.sqrt(), 0.], 40.),
    ] {
        for depth in [None, Some(7.)] {
            let source = Solid::Placed { solid: Box::new(block()), position: [0.; 3], rotation };
            let m = build(&Solid::Hole { shape: Default::default(), solid: Box::new(source), diameter: 6., depth, at: pick(point, n) });
            let v = 9. * PI * depth.unwrap_or(h);
            near(48000. - m.volume, v, 0.005 * v);
        }
    }
}

#[test]
fn a_shell_leaves_walls_and_opens_the_picked_side() {
    for (open, inside) in [
        (None, 56. * 36. * 16.),
        (Some(pick([1., 20., 0.], [0., 1., 0.])), 56. * 38. * 16.),
        (Some(pick([0., -20., 0.], [0., -1., 0.])), 56. * 38. * 16.),
        (Some(pick([30., 0., 0.], [1., 0., 0.])), 58. * 36. * 16.),
    ] {
        let m = build(&Solid::Shell { solid: Box::new(block()), thickness: 2., open: open.into_iter().collect() });
        near(m.volume, 48000. - inside, 0.02 * (48000. - inside));
        if let Some(face) = open {
            assert!(surface_distance(&m, face.point) > 2.);
        }
    }
}

#[test]
fn an_inside_step_cannot_open_the_outer_wall() {
    let s = Solid::Shell { solid: Box::new(l()), thickness: 2., open: vec![pick([40., 20., 5.], [0., 1., 0.])] };
    let msg = MeshEngine::new().build(&s).unwrap_err().message;
    assert!(msg.contains("outermost") && msg.contains("20"), "{msg}");
}

#[test]
fn impossible_rounds_and_invalid_parameters_are_refused_promptly() {
    let (done, result) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for s in [block(), l()] {
            for r in [0., -1., f64::NAN, f64::INFINITY, 1000.] {
                assert!(MeshEngine::new().build(&fillet(s.clone(), r, vec![])).is_err());
            }
        }
        done.send(()).unwrap();
    });
    result.recv_timeout(crate::GATE_WAIT).expect("timed out waiting for invalid rounds to return");
    let bad = pick([0.; 3], [0.; 3]);
    for s in [
        fillet(block(), 1., vec![[f64::NAN; 3]]),
        Solid::Chamfer { solid: Box::new(block()), size: 0., edges: vec![] },
        Solid::Shell { solid: Box::new(block()), thickness: -1., open: vec![] },
        Solid::Shell { solid: Box::new(block()), thickness: 20., open: vec![] },
        Solid::Shell { solid: Box::new(block()), thickness: 1., open: vec![bad] },
        Solid::Hole { shape: Default::default(), solid: Box::new(block()), diameter: 0., depth: None, at: bad },
        Solid::Hole { shape: Default::default(), solid: Box::new(block()), diameter: 4., depth: Some(-1.), at: pick([0.; 3], [0., 1., 0.]) },
        Solid::Hole { shape: Default::default(), solid: Box::new(block()), diameter: 4., depth: None, at: bad },
        fillet(Solid::Sphere { radius: 4. }, 1., vec![]),
    ] {
        assert!(MeshEngine::new().build(&s).is_err(), "{s:?}");
    }
}

#[test]
fn placements_round_trip_and_compose_including_at_gimbal_lock() {
    let outer = ([7., 8., 9.], [35., -75., 103.]);
    let a = placement_matrix(outer.0, outer.1);
    for x in [-180., -40., 0., 135.] {
        for y in [-120., -90., -60., 0., 90., 179.] {
            for z in [-90., 0., 20., 175.] {
                let inner = ([3., 2., 1.], [x, y, z]);
                let b = placement_matrix(inner.0, inner.1);
                let (p, r) = placement_from_matrix(b);
                let back = placement_matrix(p, r);
                let (p, r) = compose_placements(outer, inner);
                let composed = placement_matrix(p, r);
                for i in 0..3 {
                    for j in 0..4 {
                        near(back[i][j], b[i][j], 1e-10);
                        near(
                            composed[i][j],
                            (0..3).map(|k| a[i][k] * b[k][j]).sum::<f64>() + if j == 3 { a[i][3] } else { 0. },
                            1e-10,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn face_sketches_align_their_grid_to_the_body_and_keep_vertical_up() {
    for (normal, expected) in [
        ([1., 0., 0.], Plane::Yz),
        ([-1., 0., 0.], Plane::Yz),
        ([0., 0., 1.], Plane::Xy),
        ([0., 0., -1.], Plane::Xy),
        ([0., 1., 0.], Plane::Xz),
        ([0., -1., 0.], Plane::Xz),
        ([0.6, 0., 0.8], Plane::Xy),
        ([0., 0.6, 0.8], Plane::Xy),
    ] {
        let hit = [3., 4., 5.];
        let (plane, p, r) = sketch_placement_on_face(pick(hit, normal));
        assert_eq!(plane, expected);
        if normal == [0., 1., 0.] {
            assert_eq!(r, [0.; 3]);
        }
        let (_, v, n) = plane_axes(plane);
        let m = placement_matrix(p, r);
        let h = (0..3).map(|i| hit[i] * normal[i]).sum::<f64>();
        for i in 0..3 {
            near(p[i], h * normal[i], 1e-10);
            near((0..3).map(|k| m[i][k] * n[k]).sum(), normal[i], 1e-10);
        }
        if normal[1].abs() < 1. {
            near((0..3).map(|k| m[1][k] * v[k]).sum(), (1. - normal[1] * normal[1]).sqrt(), 1e-10);
        }
    }
}

#[test]
fn finish_builds_observe_the_workers_stop_check() {
    let checks = std::cell::Cell::new(0);
    let s = fillet(block(), 2., vec![]);
    let e = MeshEngine::new()
        .build_cancellable(&s, &|| {
            checks.set(checks.get() + 1);
            checks.get() > 2
        })
        .unwrap_err();
    assert!(e.message.to_lowercase().contains("cancel"));
}

#[test]
fn a_shell_requires_material_at_the_pick_and_can_open_a_slanted_face() {
    let at = |point, normal| Some(FacePick { point, normal });
    let outside = Solid::Shell { solid: Box::new(block()), thickness: 2., open: at([90., 20., 0.], [0., 1., 0.]).into_iter().collect() };
    assert!(MeshEngine::new().build(&outside).is_err());
    let turned = Solid::Placed { solid: Box::new(block()), position: [10., 3., -1.], rotation: [20., 35., 80.] };
    let source = build(&turned);
    let face = source.face_info.iter().find(|f| (f.area - 1200.).abs() < 1e-5).unwrap();
    let pick = FacePick { point: face.middle, normal: face.normal.unwrap() };
    let m = build(&Solid::Shell { solid: Box::new(turned), thickness: 2., open: vec![pick] });
    near(m.volume, 48000. - 56. * 38. * 16., 280.);
    assert!(surface_distance(&m, pick.point) > 2.);
}

#[test]
fn rounds_that_consume_a_whole_face_are_refused_at_the_limit() {
    for (source, half) in [(block(), 10.), (l(), 5.)] {
        for radius in [half, half + 1.] {
            assert!(MeshEngine::new().build(&fillet(source.clone(), radius, vec![])).is_err());
        }
    }
    // A single edge has the whole width of each adjoining face available.
    assert!(MeshEngine::new().build(&fillet(block(), 12., vec![[0., 20., 10.]])).is_ok());
    assert!(MeshEngine::new().build(&fillet(block(), 21., vec![[0., 20., 10.]])).is_err());
}

#[test]
fn an_inside_corner_adds_the_volume_of_the_requested_round() {
    let v = build(&l()).volume;
    let m = build(&fillet(l(), 2., vec![[20., 20., 5.]]));
    let added = (1. - PI / 4.) * 4. * 10.;
    near(m.volume - v, added, 0.02 * added);
}

#[test]
fn a_round_wider_than_a_cylindrical_body_cannot_wrap_around_its_rim() {
    let body = Solid::Cylinder { radius: 4., top_radius: 4., height: 80. };
    let rim = build(&body).edge_info[0].middle;
    for radius in [10., f64::MAX] {
        let err = MeshEngine::new().build(&fillet(body.clone(), radius, vec![rim])).unwrap_err();
        assert!(err.message.contains(&radius.to_string()), "{err}");
    }
}

#[test]
fn a_bevel_in_an_inside_corner_ends_flush_with_the_end_faces() {
    let b = l();
    let m = build(&Solid::Chamfer { solid: Box::new(b), size: 2., edges: vec![[20., 20., 5.]] });
    near(m.volume - 20000., 20., 0.01);
    assert_eq!((m.min[2], m.max[2]), (0., 10.));
}

/// Each representative point must lie in a triangle assigned to that face.
fn check_flat_face_middles(m: &Mesh) {
    let mut one = m.clone();
    for (id, face) in m.face_info.iter().enumerate().filter(|(_, f)| f.normal.is_some()) {
        one.indices.clear();
        for (tri, &f) in m.indices.chunks_exact(3).zip(&m.face_of) {
            if f as usize == id {
                one.indices.extend_from_slice(tri);
            }
        }
        near(surface_distance(&one, face.middle), 0., 2e-5);
    }
}

#[test]
fn rounding_a_top_edge_leaves_two_flat_faces_and_the_round_between_them() {
    let m = build(&fillet(block(), 2., vec![[0., 20., 10.]]));
    assert_eq!(m.face_info.len(), 7);
    assert_eq!(m.face_info.iter().filter(|f| f.normal.is_none()).count(), 1);
    for (n, area) in [([0., 1., 0.], 60. * 18.), ([0., 0., 1.], 60. * 38.)] {
        let flat = m.face_info.iter().find(|f| f.normal == Some(n)).unwrap();
        near(flat.area, area, 1e-4);
    }
    assert!(m
        .edges
        .iter()
        .all(|[a, b]| !(a[0] != b[0] && ((a[1] == 20. && a[2] == 8.) || (a[1] == 18. && a[2] == 10.)))));
    check_flat_face_middles(&m);
}

#[test]
fn rounding_all_box_edges_keeps_all_six_flat_faces() {
    let m = mesh_only(&fillet(block(), 2., vec![]));
    let flat: Vec<_> = m.face_info.iter().filter_map(|f| f.normal).collect();
    assert_eq!(
        flat.len(),
        6,
        "planes {:?}",
        m.face_info.iter().filter(|f| f.normal.is_some()).map(|f| f.area).collect::<Vec<_>>()
    );
    for axis in 0..3 {
        for sign in [-1., 1.] {
            assert!(flat.iter().any(|n| (n[axis] - sign).abs() < 1e-8));
        }
    }
    // The rounds meet across the corners. Boolean slivers must not become individual picks.
    assert_eq!(m.face_info.iter().filter(|f| f.normal.is_none()).count(), 1);
    check_flat_face_middles(&m);
}

#[test]
fn tessellated_curves_stay_one_face_each() {
    for (s, flats) in [
        (Solid::Cylinder { radius: 5., top_radius: 5., height: 20. }, 2),
        (Solid::Cylinder { radius: 5., top_radius: 0., height: 20. }, 1),
        (Solid::Sphere { radius: 8. }, 0),
        (Solid::Torus { radius: 10., tube: 2. }, 0),
    ] {
        let m = build(&s);
        assert_eq!(m.face_info.len(), flats + 1, "{s:?}");
        assert_eq!(m.face_info.iter().filter(|f| f.normal.is_none()).count(), 1);
        check_flat_face_middles(&m);
    }
}

#[test]
fn a_shell_shows_its_outside_and_opening_without_subcell_cavity_creases() {
    let shell = Solid::Shell { solid: Box::new(block()), thickness: 2., open: vec![pick([0., 20., 0.], [0., 1., 0.])] };
    let m = build(&shell);
    assert!(m.edge_info.len() < 100, "{} chains", m.edge_info.len());
    // All twelve original box edges and all four edges along the top opening.
    for e in build(&block()).edge_info.iter() {
        assert!(m.edge_info.iter().any(|v| v.middle == e.middle), "missing outer edge {e:?}");
    }
    for [x, z] in [[28., 0.], [-28., 0.], [0., 8.], [0., -8.]] {
        assert!(
            m.edge_info.iter().any(|e| (e.middle[0] - x).abs() < 0.5
                && (e.middle[1] - 20.).abs() < 1e-5
                && (e.middle[2] - z).abs() < 0.5),
            "opening at {x}, {z}"
        );
    }
    for f in build(&block()).face_info.iter() {
        let axis = f.normal.unwrap().iter().position(|n| n.abs() == 1.).unwrap();
        assert!(m
            .face_info
            .iter()
            .any(|flat| flat.normal == f.normal && (flat.middle[axis] - f.middle[axis]).abs() < 1e-5));
    }
    check_flat_face_middles(&m);
}

#[test]
fn drilling_a_moved_shell_keeps_the_small_hole_rim_and_the_cavity_outlines() {
    let shell = Solid::Shell { solid: Box::new(block()), thickness: 2., open: vec![pick([0., 20., 0.], [0., 1., 0.])] };
    let position = [3., 1., 0.];
    let moved = Solid::Placed { solid: Box::new(shell), position, rotation: [0.; 3] };
    let hole =
        Solid::Hole { shape: Default::default(), solid: Box::new(moved), diameter: 0.4, depth: Some(0.8), at: pick([33., 1., 0.], [1., 0., 0.]) };
    let m = build(&hole);
    assert!(m.edge_info.len() < 100, "{} chains", m.edge_info.len());
    // Both drill circles are shorter than the cavity's two-millimetre cutoff.
    for x in [33., 32.2] {
        assert!(
            m.edge_info
                .iter()
                .any(|edge| edge.closed && (edge.length - 0.4 * PI).abs() < 0.02 && (edge.middle[0] - x).abs() < 1e-5),
            "missing drill edge at x={x}"
        );
    }
}

fn open_at(source: Solid, point: P3, normal: P3) -> Solid {
    Solid::Shell { solid: Box::new(source), thickness: 2., open: vec![pick(point, normal)] }
}

#[test]
fn a_box_has_a_single_flat_pick_for_each_wall_its_bottom_its_floor_and_its_rim() {
    let m = build(&open_at(block(), [0., 20., 0.], [0., 1., 0.]));
    assert_eq!(m.face_info.len(), 11);
    assert!(m.face_info.iter().all(|f| f.normal.is_some()));
    for (axis, coordinate, sign, area) in [
        (0, -28., 1., 38. * 16.),
        (0, 28., -1., 38. * 16.),
        (2, -8., 1., 38. * 56.),
        (2, 8., -1., 38. * 56.),
        (1, -18., 1., 56. * 16.),
        (1, 20., 1., 60. * 20. - 56. * 16.),
    ] {
        let n = std::array::from_fn(|i| if i == axis { sign } else { 0. });
        let face =
            m.face_info.iter().find(|f| f.normal == Some(n) && (f.middle[axis] - coordinate).abs() < 1e-6).unwrap();
        near(face.area, area, 1e-6);
    }
    near(m.volume, 13952., 1e-5);
    assert!(m.indices.len() / 3 < 100);
}

#[test]
fn every_inside_box_edge_follows_the_intersection_of_its_two_planes() {
    let m = build(&open_at(block(), [0., 20., 0.], [0., 1., 0.]));
    let planes = [[-28., 28.], [-18., 20.], [-8., 8.]];
    for free in 0..3 {
        let a = (free + 1) % 3;
        let b = (free + 2) % 3;
        for &u in &planes[a] {
            for &v in &planes[b] {
                let mid = 0.5 * (planes[free][0] + planes[free][1]);
                let id = m
                    .edge_info
                    .iter()
                    .position(|e| {
                        (e.middle[a] - u).abs() < 1e-5
                            && (e.middle[b] - v).abs() < 1e-5
                            && (e.middle[free] - mid).abs() < 1e-5
                    })
                    .expect("one continuous chain for this inner corner");
                near(m.edge_info[id].length, planes[free][1] - planes[free][0], 1e-5);
                for (seg, _) in m.edges.iter().zip(&m.edge_of).filter(|(_, i)| **i == id as u32) {
                    for p in seg {
                        near(f64::from(p[a]), u, 1e-5);
                        near(f64::from(p[b]), v, 1e-5);
                    }
                }
            }
        }
    }
    assert_eq!(m.edge_info.len(), 24);
}

#[test]
fn shelling_an_l_and_its_square_through_cut_leaves_whole_planar_faces() {
    let tool = Solid::Placed {
        solid: Box::new(Solid::Box { size: [4., 4., 20.] }),
        position: [10., 10., 5.],
        rotation: [0.; 3],
    };
    let cut = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(l()), tools: vec![tool] };
    for (s, n, floor_area, source_volume) in [(l(), 15, 1536., 20000.), (cut, 24, 1472., 19840.)] {
        let m = build(&open_at(s, [30., 10., 10.], [0., 0., 1.]));
        assert_eq!(m.face_info.len(), n);
        assert!(m.face_info.iter().all(|f| f.normal.is_some()));
        let floor =
            m.face_info.iter().find(|f| f.normal == Some([0., 0., 1.]) && (f.middle[2] - 2.).abs() < 1e-6).unwrap();
        near(floor.area, floor_area, 1e-5);
        let mut rims: Vec<_> = m
            .face_info
            .iter()
            .filter(|f| f.normal == Some([0., 0., 1.]) && (f.middle[2] - 10.).abs() < 1e-6)
            .map(|f| f.area)
            .collect();
        rims.sort_by(f64::total_cmp);
        let expected = if n == 24 { vec![48., 464.] } else { vec![464.] };
        assert_eq!(rims.len(), expected.len());
        for (a, b) in rims.into_iter().zip(expected) {
            near(a, b, 1e-5);
        }
        near(m.volume, source_volume - floor_area * 8., 1e-4);
    }
}

#[test]
fn a_shelled_cylinder_has_a_round_bore_and_one_flat_floor() {
    let m = build(&open_at(Solid::Cylinder { radius: 20., top_radius: 20., height: 40. }, [0., 20., 0.], [0., 1., 0.]));
    assert_eq!(m.face_info.len(), 5);
    assert_eq!(m.face_info.iter().filter(|f| f.normal.is_none()).count(), 2);
    let floor =
        m.face_info.iter().find(|f| f.normal == Some([0., 1., 0.]) && (f.middle[1] + 18.).abs() < 1e-6).unwrap();
    near(floor.area, PI * 18. * 18., 2.);
    assert_eq!(m.edge_info.iter().filter(|e| e.closed).count(), 4);
    near(m.volume, PI * (400. * 40. - 324. * 38.), 25.);
}

#[test]
fn the_rounds_of_a_finished_box_meet_without_edges_for_a_later_chamfer() {
    let all = build(&block()).edge_info.iter().map(|e| e.middle).collect();
    for points in [Vec::new(), all] {
        let rounded = fillet(block(), 2., points);
        let m = build(&rounded);
        assert!(m.edge_info.iter().all(|e| e.length >= 2.), "short crease on a 2 mm corner");
        assert!(m.edge_info.is_empty());
        assert_eq!(m.face_info.iter().filter(|f| f.normal.is_some()).count(), 6);
        let err = MeshEngine::new()
            .build(&Solid::Chamfer { solid: Box::new(rounded), size: 0.5, edges: Vec::new() })
            .unwrap_err();
        assert!(err.message.contains("no sharp edges"), "{err}");
    }
}

#[test]
fn a_shell_around_a_blind_square_pocket_keeps_the_recessed_floor_and_the_walls_under_it() {
    let tool = Solid::Placed {
        solid: Box::new(Solid::Box { size: [12., 12., 8.] }),
        position: [0., 20., 0.],
        rotation: [0.; 3],
    };
    let source = Solid::Boolean { mode: BoolMode::Difference, a: Box::new(block()), tools: vec![tool] };
    let m = build(&open_at(source.clone(), [20., 20., 0.], [0., 1., 0.]));
    near(m.volume, 14912., 1e-4);
    // A display-space hit can round off its plane.
    let clicked = build(&open_at(source.clone(), [20., 20.000001, 0.], [0., 1., 0.]));
    near(clicked.volume, m.volume, 1e-4);
    assert!(m.face_info.iter().all(|f| f.normal.is_some()));
    for (h, n, area) in [(14., [0., 1., 0.], 96.), (12., [0., -1., 0.], 192.)] {
        let floor = m.face_info.iter().find(|f| f.normal == Some(n) && (f.middle[1] - h).abs() < 1e-6).unwrap();
        near(floor.area, area, 1e-4);
    }
    let moved = Solid::Placed { solid: Box::new(source), position: [30., -5., 16.], rotation: [25., 37., 16.] };
    let pose = placement_matrix([30., -5., 16.], [25., 37., 16.]);
    let top = pose.map(|r| 20. * r[0] + 20. * r[1] + r[3]);
    let slant = build(&open_at(moved, top, pose.map(|r| r[1])));
    near(slant.volume, m.volume, 1e-4);
    assert_eq!(slant.face_info.len(), m.face_info.len());
}

#[test]
fn every_retained_edge_of_a_box_shell_picks_only_its_own_corner() {
    let shell = open_at(block(), [0., 20., 0.], [0., 1., 0.]);
    let mut engine = MeshEngine::new();
    let base = engine.build(&shell).unwrap();
    for edge in &base.edge_info {
        let result = engine.build(&fillet(shell.clone(), 0.5, vec![edge.middle])).unwrap();
        for e in &base.edge_info {
            let d = surface_distance(&result, e.middle);
            if e.middle == edge.middle {
                assert!(d > 0.03);
            } else {
                assert!(d < 0.003);
            }
        }
    }
}

fn prism(points: &[P2]) -> Solid {
    Solid::Extrude {
        plane: Plane::Xy,
        height: 10.,
        both: false,
        profile: Profile {
            outlines: vec![Outline::Path {
                start: points[0],
                segments: points[1..].iter().map(|&to| Segment::Line { to }).collect(),
            }],
        },
    }
}

#[test]
fn each_inside_wall_of_a_shallow_sided_polygon_is_a_flat_pick() {
    let ring: Vec<_> = (0..16)
        .map(|i| {
            let (s, c) = (2. * PI * i as f64 / 16.).sin_cos();
            [20. * c, 20. * s]
        })
        .collect();
    let shell = build(&open_at(prism(&ring), [0., 0., 10.], [0., 0., 1.]));
    let apothem = 20. * (PI / 16.).cos() - 2.;
    for i in 0..16 {
        let (s, c) = (2. * PI * (i as f64 + 0.5) / 16.).sin_cos();
        let id = shell
            .face_info
            .iter()
            .position(|f| {
                f.normal.is_some_and(|n| (n[0] + c).abs() < 1e-7 && (n[1] + s).abs() < 1e-7)
                    && (c * f.middle[0] + s * f.middle[1] - apothem).abs() < 1e-6
            })
            .expect("whole plane of an inside wall");
        for (tri, _) in shell.indices.chunks_exact(3).zip(&shell.face_of).filter(|(_, i)| **i == id as u32) {
            for &v in tri {
                let n = shell.normals[v as usize];
                near(f64::from(n[0]), -c, 1e-6);
                near(f64::from(n[1]), -s, 1e-6);
            }
        }
    }
}

#[test]
fn both_open_ends_of_an_l_leave_just_the_inset_walls() {
    let m = mesh_only(&Solid::Shell {
        solid: Box::new(l()),
        thickness: 2.,
        open: vec![pick([5., 5., 0.], [0., 0., -1.]), pick([5., 35., 10.], [0., 0., 1.])],
    });
    let rim = 80. * 20. + 20. * 20. - (76. * 16. + 16. * 20.);
    near(m.volume, 10. * rim, 1e-7);
    near(m.area, 2. * rim + 10. * (240. + 224.), 1e-7);
}

#[test]
fn two_open_faces_follow_the_block_when_it_turns() {
    let (s, c) = 37_f64.to_radians().sin_cos();
    let turned = Solid::Placed {
        solid: Box::new(block()),
        position: [10., 20., 30.],
        rotation: [0., 0., 37.],
    };
    let top = pick([10. - 20. * s, 20. + 20. * c, 30.], [-s, c, 0.]);
    let right = pick([10. + 30. * c, 20. + 30. * s, 30.], [c, s, 0.]);
    let shell = |second| Solid::Shell {
        solid: Box::new(turned.clone()),
        thickness: 2.,
        open: vec![top, second],
    };
    let m = mesh_only(&shell(right));
    near(m.volume, 60. * 40. * 20. - 58. * 38. * 16., 1e-7);
    let other = pick([top.point[0], top.point[1], 34.], top.normal);
    let error = MeshEngine::mesh_only().build(&shell(other)).unwrap_err();
    assert!(error.message.contains("picked twice"), "{error}");
}

#[test]
fn a_neck_narrower_than_two_walls_splits_the_cavity_into_two_flat_bottomed_chambers() {
    let s = prism(&[
        [0., 0.],
        [20., 0.],
        [20., 9.],
        [30., 9.],
        [30., 0.],
        [50., 0.],
        [50., 20.],
        [30., 20.],
        [30., 11.],
        [20., 11.],
        [20., 20.],
        [0., 20.],
    ]);
    let m = build(&open_at(s, [5., 5., 10.], [0., 0., 1.]));
    assert!(!m.exact);
    assert_eq!(m.approximation_reason(), Some("the exact kernel could not offset the shell walls inward by 2 mm"));
    near(m.volume, 8200. - 2. * 16. * 16. * 8., 1e-5);
    let mut floors: Vec<_> = m.face_info.iter()
        .filter(|f| f.normal == Some([0., 0., 1.]) && (f.middle[2] - 2.).abs() < 1e-6)
        .collect();
    floors.sort_by(|a, b| a.middle[0].total_cmp(&b.middle[0]));
    assert_eq!(floors.len(), 2);
    for (floor, x) in floors.into_iter().zip([10., 40.]) {
        near(floor.area, 256., 1e-6);
        // The representative point belongs to the face and can lie off centre.
        assert!((floor.middle[0] - x).abs() <= 8.);
        assert!((floor.middle[1] - 10.).abs() <= 8.);
    }
    assert!(m.face_info.iter().all(|f| f.normal.is_some()));
}

#[test]
fn very_small_and_near_limit_box_rounds_keep_their_six_flats_and_no_corner_seams() {
    for radius in [0.0001, 9.99] {
        let rounded = Solid::Placed {
            solid: Box::new(fillet(block(), radius, vec![])),
            position: [4., -8., 12.],
            rotation: [35., 53., 10.],
        };
        let mut engine = MeshEngine::mesh_only();
        let m = engine.build(&rounded).unwrap();
        assert!(m.edges.is_empty(), "corner seam at radius {radius}");
        assert_eq!(m.face_info.len(), 7);
        assert_eq!(m.face_info.iter().filter(|f| f.normal.is_some()).count(), 6);
        let follow = Solid::Chamfer { solid: Box::new(rounded), size: 0.001, edges: vec![] };
        assert!(engine.build(&follow).unwrap_err().message.contains("no sharp edges"));
    }
}

#[test]
fn shell_opens_the_picked_corner_touching_post() {
    let height = 10000.;
    let post = Solid::Box { size: [10., height, 10.] };
    let posts = Solid::Boolean {
        mode: BoolMode::Union, a: Box::new(post.clone()),
        tools: vec![Solid::Placed { solid: Box::new(post), position: [10., 0., 10.], rotation: [0.; 3] }],
    };
    for (v, open, covered) in [(5.001, 10., 0.), (4.999, 0., 10.)] {
        let shell = build(&Solid::Shell { solid: Box::new(posts.clone()), thickness: 1.,
            open: vec![pick([v, height / 2., v], [0., 1., 0.])] });
        near(surface_distance(&shell, [covered, height / 2., covered]), 0., 1e-8);
        assert!(surface_distance(&shell, [open, height / 2., open]) > 1.);
    }
}

#[test]
fn blind_hole_leaves_the_upstream_plate_intact() {
    let plate = Solid::Box { size: [10., 4., 10.] };
    let pair = Solid::Boolean {
        mode: BoolMode::Union, a: Box::new(plate.clone()),
        tools: vec![Solid::Placed { solid: Box::new(plate.clone()), position: [0., 4.5, 0.], rotation: [0.; 3] }],
    };
    let drill = |s| build(&Solid::Hole { shape: Default::default(), solid: Box::new(s), diameter: 2., depth: Some(1.),
        at: pick([0., 2., 0.], [0., 1., 0.]) });
    let result = drill(pair);
    near(result.volume - drill(plate).volume, 400., 1e-7);
    near(surface_distance(&result, [0., 2.5, 0.]), 0., 1e-7);
}

#[test]
fn superseded_graph_construction_stops_inside_a_cached_boolean() {
    let solid = Solid::Boolean { mode: BoolMode::Union, a: Box::new(block()), tools: vec![block(); 8] };
    let mut engine = MeshEngine::new();
    engine.build(&solid).unwrap();
    for limit in [1, 5] {
        let polls = std::cell::Cell::new(0);
        let result = engine.build_cancellable(&solid, &|| {
            polls.set(polls.get() + 1);
            polls.get() == limit
        });
        assert!(result.unwrap_err().message.contains("cancelled"));
        assert_eq!(polls.get(), limit);
    }
}

#[test]
fn a_tall_post_does_not_make_a_lower_ledge_an_outermost_shell_face() {
    let post = |x, top| Solid::Placed { solid: Box::new(Solid::Box { size: [10., 10000., 10.] }),
        position: [x, top - 5000., 0.], rotation: [0.; 3] };
    let body = Solid::Boolean { mode: BoolMode::Union, a: Box::new(post(0., 0.)), tools: vec![post(10., -0.005)] };
    let shell = open_at(body, [10., -0.005, 0.], [0., 1., 0.]);
    assert!(MeshEngine::new().build(&shell).err().is_some_and(|e| e.message.contains("outermost")));
}

#[test]
fn finishing_a_whole_body_with_too_many_edges_tells_the_person_what_to_pick() {
    let solid = Solid::Extrude { plane: Plane::Xy, height: 3., both: false,
        profile: Profile { outlines: (0..9).map(|i| Outline::Rect {
            center: [10. * f64::from(i), 0.], size: [5., 5.]
        }).collect() } };
    for (feature, verb) in [(fillet(solid.clone(), 1., vec![]), "round"),
        (Solid::Chamfer { solid: Box::new(solid.clone()), size: 1., edges: vec![] }, "bevel")] {
        let error = MeshEngine::new().build(&feature).unwrap_err();
        assert_eq!(error.message, format!("This body has 108 sharp edges. Pick the ones to {verb}, at most 96 at a time"));
    }
}

#[test]
fn the_worker_checks_for_supersession_at_each_drill_entry() {
    let seed = solid_engine::FacePick { point: [0., 5., 0.], normal: [0., 1., 0.] };
    let miss = solid_engine::FacePick { point: [20., 5., 0.], ..seed };
    let polls_before_miss = |good| {
        let mut engine = solid_engine::MeshEngine::mesh_only();
        let stock = Solid::Box { size: [10.; 3] };
        engine.build(&stock).unwrap();
        let mut picks = vec![seed; good];
        picks.push(miss);
        let recipe = Solid::Holes { layout: Default::default(), shape: Default::default(), solid: Box::new(stock), seed: Some(seed), picks, ends: vec![], diameter: 1., depth: None };
        let polls = std::cell::Cell::new(0);
        let err = engine.build_cancellable(&recipe, &|| { polls.set(polls.get() + 1); false }).unwrap_err();
        // The entry by its place in the row as given, counted from 1 (copysay1): the first is
        // the seed's position.
        let entry = if good == 0 { "The seed position".to_owned() } else { format!("Copy {}", good + 1) };
        assert!(err.message.starts_with(&format!("{entry} does not land")), "{}", err.message);
        polls.get()
    };
    assert!(polls_before_miss(84) >= polls_before_miss(0) + 84);
}

#[test]
fn oblique_seed_and_copied_bores_open_uphill_and_keep_their_blind_floor() {
    let plate = Solid::Box { size: [16., 20., 20.] };
    let level = Solid::Placed { solid: Box::new(plate.clone()), position: [-10., 0., 0.], rotation: [0.; 3] };
    let slope = 20f64.to_radians();
    let tilted = Solid::Placed { solid: Box::new(plate), position: [10., 10. - 10. / slope.cos(), 0.], rotation: [0., 0., 20.] };
    let web = Solid::Placed { solid: Box::new(Solid::Box { size: [27., 4., 4.] }), position: [0., -5., 0.], rotation: [0.; 3] };
    let stock = Solid::Boolean { mode: BoolMode::Union, a: Box::new(level), tools: vec![tilted, web] };
    let seed = pick([-10., 10., 0.], [0., 1., 0.]);
    let copy = pick([10., 10., 0.], seed.normal);
    for recipe in [
        Solid::Hole { shape: Default::default(), solid: Box::new(stock.clone()), at: copy, diameter: 4., depth: Some(3.) },
        Solid::Holes { layout: Default::default(), shape: Default::default(), solid: Box::new(stock), seed: Some(seed), picks: vec![seed, copy], ends: vec![], diameter: 4., depth: Some(3.) },
    ] {
        for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
            let body = engine.build(&recipe).unwrap();
            assert!(surface_distance(&body, [10.8, 10. + 0.8 * slope.tan(), 0.13]) > 1., "uphill bore is roofed");
            near(surface_distance(&body, [10.8, 7., 0.13]), 0., 1e-6);
        }
    }
}

#[test]
fn both_evaluators_report_the_actual_drill_entries_and_directions_of_the_outer_row() {
    let stock = Solid::Box { size: [20., 10., 20.] };
    let seed = pick([0., 5., 0.], [0., 1., 0.]);
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
        for next in [seed, pick([4., 5., 0.], seed.normal), pick(seed.point, [0.6, 0.8, 0.])] {
            let recipe = Solid::Holes { layout: Default::default(), shape: Default::default(), solid: Box::new(stock.clone()), seed: Some(seed), picks: vec![seed, next], ends: vec![], diameter: 2., depth: Some(2.) };
            let mesh = engine.build(&recipe).unwrap();
            let row = mesh.hole_row.unwrap();
            assert_eq!(row.entries, 2);
            assert_eq!(row.all_coincide, next == seed);
            let shell = Solid::Mirror { solid: Box::new(recipe), plane: solid_engine::Plane3::Yz, offset: 25., keep: false };
            assert!(engine.build(&shell).unwrap().hole_row.is_none());
        }
    }
}

#[cfg(test)]
const GATE_WAIT: std::time::Duration = std::time::Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

/// F9 of the fourth by-hand session: a repeated hole cannot be picked again, so its failure
/// says which copy misses the part and what can be done, in both engines.
#[test]
fn a_hole_copy_that_misses_the_part_says_so_and_never_asks_for_a_pick() {
    let top = |x, y| FacePick { point: [x, y, 0.], normal: [0., 1., 0.] };
    let recipe = |copy| Solid::Holes {
        layout: Default::default(),
        shape: Default::default(),
        solid: Box::new(Solid::Box { size: [10.; 3] }),
        seed: Some(top(0., 5.)),
        picks: vec![top(0., 5.), copy],
        ends: vec![],
        diameter: 1.,
        depth: None,
    };
    // Beside the part the copy does not land, and says so, with what can be done.
    for (copy, words) in [(top(20., 5.), "Copy 2 does not land on the part.")] {
        for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
            let message = engine.build(&recipe(copy)).unwrap_err().message;
            assert!(message.starts_with(words), "{message}");
            assert!(message.contains("Move the seed hole") && message.contains("delete the repeat"), "{message}");
            assert!(!message.contains("Pick it again") && !message.contains("off the body"), "{message}");
        }
    }
    // Below its seed's face or above it, the copy is on that face (the ruling on hole3's third
    // review): it begins where its axis meets the face and goes through. Both drills take 10
    // deep of radius 0.5.
    for copy in [top(2., 2.), top(2., 8.)] {
        for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
            let built = engine.build(&recipe(copy)).unwrap();
            if built.exact {
                let hand = 1000. - 2. * std::f64::consts::PI * 0.25 * 10.;
                assert!((built.volume - hand).abs() < 1e-6, "{} against {hand}", built.volume);
            }
        }
    }
    // A copy that lands still builds.
    assert!(MeshEngine::new().build(&recipe(top(2., 5.))).unwrap().exact);
}

/// N-367: the words for an instance are one match over the closed list of kinds of repeat. The
/// table: every kind of [`RepeatKind::ALL`] by slots (1; a second row's first and second; 199;
/// 200 and over), each against words typed here, never made by the function under test. A
/// number is said only where the window shows it or a person counts it: a pattern's copy along
/// its row ("copy 3", the panel's "Copy 3"); a grid's row and column (the panel's words, N-349,
/// also for a pattern that has lost its second direction, N-359); a Mirror's one copy; a bore by
/// the id of its sketch's point (Edit Sketch's "Point 4"); otherwise no number.
#[test]
fn a_surface_names_the_copies_it_lies_in_and_leaves_the_original_plain() {
    let marker = |item, slot: u32| SurfaceName { item, role: format!("instance {slot}"), curve: None, parents: vec![] };
    let wall = |parents| SurfaceName { item: 2, role: "wall".into(), curve: None, parents };
    let label = |kind: RepeatKind| match kind {
        RepeatKind::Uncounted => "Extrude 3",
        RepeatKind::Mirror => "Mirror 1",
        RepeatKind::LinearRow | RepeatKind::LinearGrid => "Linear Pattern 1",
        RepeatKind::Circular => "Circular Pattern 1",
        RepeatKind::SketchPoints => "Hole 4",
    };
    let slots = [1, 2, 200, 201, 199, 402];
    let typed = |kind: RepeatKind| -> [&str; 6] {
        match kind {
            RepeatKind::Uncounted => [", a copy of Extrude 3"; 6],
            RepeatKind::Mirror => [", the copy of Mirror 1"; 6],
            RepeatKind::LinearRow => [", copy 2 of Linear Pattern 1", ", copy 3 of Linear Pattern 1", ", the copy in row 2, column 1 of Linear Pattern 1",
                ", the copy in row 2, column 2 of Linear Pattern 1", ", copy 200 of Linear Pattern 1", ", the copy in row 3, column 3 of Linear Pattern 1"],
            RepeatKind::LinearGrid => [", the copy in row 1, column 2 of Linear Pattern 1", ", the copy in row 1, column 3 of Linear Pattern 1",
                ", the copy in row 2, column 1 of Linear Pattern 1", ", the copy in row 2, column 2 of Linear Pattern 1",
                ", the copy in row 1, column 200 of Linear Pattern 1", ", the copy in row 3, column 3 of Linear Pattern 1"],
            RepeatKind::Circular => [", copy 2 of Circular Pattern 1", ", copy 3 of Circular Pattern 1", ", a copy of Circular Pattern 1",
                ", a copy of Circular Pattern 1", ", copy 200 of Circular Pattern 1", ", a copy of Circular Pattern 1"],
            RepeatKind::SketchPoints => [", the hole of Hole 4 at Point 1", ", the hole of Hole 4 at Point 2", ", the hole of Hole 4 at Point 200",
                ", the hole of Hole 4 at Point 201", ", the hole of Hole 4 at Point 199", ", the hole of Hole 4 at Point 402"],
        }
    };
    let mut faults = vec![];
    for kind in RepeatKind::ALL {
        let name = |id| (id == 3).then(|| RepeatName { label: label(kind).into(), kind });
        assert_eq!(wall(vec![marker(3, 0)]).copy_label("Hole 1", name), "Hole 1", "{kind:?}: the original is plain");
        for (slot, want) in slots.into_iter().zip(typed(kind)) {
            let got = wall(vec![marker(3, slot)]).copy_label("Hole 1", name);
            if got != format!("Hole 1{want}") { faults.push(format!("{kind:?} slot {slot}: {got:?}, typed {:?}", format!("Hole 1{want}"))); }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    // A bore at its own Hole's point: the owner's words run on, "Hole 1 at Point 4".
    let own = |id| (id == 2).then(|| RepeatName { label: "Hole 1".into(), kind: RepeatKind::SketchPoints });
    assert_eq!(wall(vec![marker(2, 4)]).copy_label("Hole 1", own), "Hole 1 at Point 4");
    // A mirror of the pattern: both instances are named, the pattern's first.
    let nested = wall(vec![marker(4, 1), SurfaceName { parents: vec![marker(3, 1)], ..marker(99, 0) }]);
    assert_eq!(nested.slots(), [(3, 1), (4, 1)]);
    let both = |id| match id {
        3 => Some(RepeatName { label: "Circular Pattern 1".into(), kind: RepeatKind::Circular }),
        4 => Some(RepeatName { label: "Mirror 1".into(), kind: RepeatKind::Mirror }),
        _ => None,
    };
    assert_eq!(nested.copy_label("Hole 1", both), "Hole 1, copy 2 of Circular Pattern 1, the copy of Mirror 1");
    assert_eq!(solid_engine::grid_place(402), (2, 2));
}
