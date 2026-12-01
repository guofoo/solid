use solid_engine::*;
use std::f64::consts::PI;
use std::time::Duration;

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
fn build(s: &Solid) -> std::sync::Arc<Mesh> {
    MeshEngine::new().build(s).unwrap()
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
            let m = build(&Solid::Hole { solid: Box::new(source), diameter: 6., depth, at: pick(point, n) });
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
        let m = build(&Solid::Shell { solid: Box::new(block()), thickness: 2., open });
        near(m.volume, 48000. - inside, 0.02 * (48000. - inside));
        if let Some(face) = open {
            assert!(surface_distance(&m, face.point) > 2.);
        }
    }
}

#[test]
fn an_inside_step_cannot_open_the_outer_wall() {
    let s = Solid::Shell { solid: Box::new(l()), thickness: 2., open: Some(pick([40., 20., 5.], [0., 1., 0.])) };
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
    result.recv_timeout(Duration::from_secs(2)).expect("invalid rounds must return within two seconds");
    let bad = pick([0.; 3], [0.; 3]);
    for s in [
        fillet(block(), 1., vec![[f64::NAN; 3]]),
        Solid::Chamfer { solid: Box::new(block()), size: 0., edges: vec![] },
        Solid::Shell { solid: Box::new(block()), thickness: -1., open: None },
        Solid::Shell { solid: Box::new(block()), thickness: 20., open: None },
        Solid::Shell { solid: Box::new(block()), thickness: 1., open: Some(bad) },
        Solid::Hole { solid: Box::new(block()), diameter: 0., depth: None, at: bad },
        Solid::Hole { solid: Box::new(block()), diameter: 4., depth: Some(-1.), at: pick([0.; 3], [0., 1., 0.]) },
        Solid::Hole { solid: Box::new(block()), diameter: 4., depth: None, at: bad },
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
    let outside = Solid::Shell { solid: Box::new(block()), thickness: 2., open: at([90., 20., 0.], [0., 1., 0.]) };
    assert!(MeshEngine::new().build(&outside).is_err());
    let turned = Solid::Placed { solid: Box::new(block()), position: [10., 3., -1.], rotation: [20., 35., 80.] };
    let source = build(&turned);
    let face = source.face_info.iter().find(|f| (f.area - 1200.).abs() < 1e-5).unwrap();
    let pick = FacePick { point: face.middle, normal: face.normal.unwrap() };
    let m = build(&Solid::Shell { solid: Box::new(turned), thickness: 2., open: Some(pick) });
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
    let m = build(&fillet(block(), 2., vec![]));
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
    let shell = Solid::Shell { solid: Box::new(block()), thickness: 2., open: Some(pick([0., 20., 0.], [0., 1., 0.])) };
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
    let shell = Solid::Shell { solid: Box::new(block()), thickness: 2., open: Some(pick([0., 20., 0.], [0., 1., 0.])) };
    let position = [3., 1., 0.];
    let moved = Solid::Placed { solid: Box::new(shell), position, rotation: [0.; 3] };
    let hole =
        Solid::Hole { solid: Box::new(moved), diameter: 0.4, depth: Some(0.8), at: pick([33., 1., 0.], [1., 0., 0.]) };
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
