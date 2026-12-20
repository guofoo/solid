//! Engine-level proof of the N-448 asymmetric absent-repeat rule:
//! a saved `instance 0` of a repeat absent from the body is not part of the name,
//! while a present repeat's `instance 0`, every copy (`instance >= 1`), and any
//! unqualified pick under a present repeat keep their exact prior behaviour.
use solid_engine::{
    BoolMode, CylinderHolePick, ExtrusionLimit, FacePick, HolePlacement, HoleShape,
    MeshEngine, MeshHit, MeshPart, NodeTag, Outline, PatternStep, Plane, Plane3, Profile,
    RadialHole, Repeat, RepeatKind, RepeatName, RepeatOperation, Solid,
};
use std::f64::consts::PI;
use std::time::Duration;

const CPU: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn box_body() -> Solid {
    Solid::Box { size: [20., 20., 20.] }.tagged(NodeTag::new(4, "Box 1"))
}

fn cyl_body() -> Solid {
    Solid::Cylinder { radius: 8., top_radius: 8., height: 20. }.tagged(NodeTag::new(4, "Cylinder 1"))
}

fn repeated(seed: Solid, kind: &str, owner: u64) -> Solid {
    let op = match kind {
        "linear" => Solid::Pattern { solid: Box::new(seed), step: PatternStep::Linear([50., 0., 0.]), count: 2 },
        "grid" => Solid::Pattern {
            solid: Box::new(seed),
            step: PatternStep::Grid { first: [50., 0., 0.], second: [0., 0., 50.], columns: 2 },
            count: 4,
        },
        "circular" => Solid::Pattern {
            solid: Box::new(seed),
            step: PatternStep::Circular { degrees: [0., 90., 0.], center: [0., 0., -40.] },
            count: 2,
        },
        "mirror" => Solid::Mirror { solid: Box::new(seed), plane: Plane3::Yz, offset: 25., keep: true },
        _ => unreachable!(),
    };
    op.tagged(NodeTag::new(owner, "Repeat 1"))
}

#[test]
fn original_pick_survives_absent_repeat_across_every_engine_lookup() {
    let mut engine = MeshEngine::new();
    let alone = engine.build_within(&box_body(), CPU).unwrap();
    assert!(alone.exact);

    for kind in ["linear", "grid", "circular", "mirror"] {
        let rep = engine.build_within(&repeated(box_body(), kind, 6), CPU).unwrap();
        assert!(rep.exact);

        // 1. Face pick on the original (+Y top face at (0, 10, 0), normal [0, 1, 0])
        let f_rep = rep.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize;
        let face_name = rep.face_name(f_rep).unwrap().clone();
        assert!(face_name.faces[0].parents.iter().any(|p| p.item == 6 && p.role == "instance 0"), "{kind}: {face_name:?}");
        let (support, grid, plane) = rep.sketch_support(f_rep).unwrap();

        // 2. Edge pick on the original (+X / +Y top edge at (10, 10, 0))
        let e_pt = [10., 10., 0.];
        let e_rep = rep.edge_at(e_pt).unwrap() as usize;
        let edge_name = rep.edge_name_at(e_rep, e_pt).unwrap();
        assert!(edge_name.faces.iter().all(|f| f.parents.iter().any(|p| p.item == 6 && p.role == "instance 0")));

        // 3. Two-edge hole placement on original top face
        let entry = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
        let hp = HolePlacement::new(&rep, solid_engine::placement_matrix([0.; 3], [0.; 3]), entry, Some(&face_name)).unwrap();
        let e1 = hp.edge_at(rep.edge_at([10., 10., 0.]).unwrap() as usize, [10., 10., 0.]).unwrap();
        let e2 = hp.edge_at(rep.edge_at([0., 10., 10.]).unwrap() as usize, [0., 10., 10.]).unwrap();
        let (anchored_entry, hole_picks) = hp.from_edges(&[e1, e2]).unwrap();

        // Resolve on the original body alone (repeat 6 absent):
        // (a) named_face_index lands on the exact +Y top face at y = 10
        let f_alone = alone.named_face_index(&face_name).unwrap_or_else(|e| panic!("{kind} face: {}", e.message));
        assert_eq!(alone.face_info[f_alone].normal, Some([0., 1., 0.]));
        assert!((alone.face_info[f_alone].middle[1] - 10.).abs() < 1e-9);

        // (b) named_edge_index lands on the exact +X/+Y edge at (10, 10, 0)
        let e_alone = alone.named_edge_index(&edge_name).unwrap_or_else(|e| panic!("{kind} edge: {}", e.message));
        assert!((alone.edge_info[e_alone].middle[0] - 10.).abs() < 1e-9);
        assert!((alone.edge_info[e_alone].middle[1] - 10.).abs() < 1e-9);

        // (c) sketch_plane_with_normal / resolve_sketch_plane lands on y = 10
        let fr = alone.resolve_sketch_plane(&support, &grid, plane).unwrap_or_else(|e| panic!("{kind} sketch: {}", e.message));
        assert!((fr.position[1] - 10.).abs() < 1e-9);

        // (d) Chamfer on the original edge: hand volume = 20^3 - 0.5 * 1^2 * 20 = 7990.0
        let mut ch_tag = NodeTag::new(10, "Chamfer 1");
        ch_tag.picks = vec![Some(edge_name.clone())];
        let chamfer = Solid::Chamfer { solid: Box::new(box_body()), size: 1., edges: vec![e_pt] }.tagged(ch_tag);
        let ch_mesh = engine.build_within(&chamfer, CPU).unwrap();
        assert!(ch_mesh.exact && (ch_mesh.volume - 7_990.0).abs() < 1e-3, "{kind} chamfer vol={}", ch_mesh.volume);

        // (e) Shell opening the original +Y face: hand volume = 20^3 - 18*19*18 = 8000 - 6156 = 1844.0
        let mut sh_tag = NodeTag::new(11, "Shell 1");
        sh_tag.picks = vec![Some(face_name.clone())];
        let shell = Solid::Shell { solid: Box::new(box_body()), thickness: 1., open: vec![entry] }.tagged(sh_tag);
        let sh_mesh = engine.build_within(&shell, CPU).unwrap();
        assert!(sh_mesh.exact && (sh_mesh.volume - 1_844.0).abs() < 1e-3, "{kind} shell vol={}", sh_mesh.volume);

        // (f) Hole positioned by two straight edges: hand volume = 8000 - pi * 2^2 * 5 = 8000 - 20*pi
        let mut h_tag = NodeTag::new(12, "Hole 1");
        h_tag.picks = hole_picks;
        let hole = Solid::Hole {
            solid: Box::new(box_body()),
            shape: HoleShape::Straight,
            diameter: 4.,
            depth: Some(5.),
            at: anchored_entry,
        }.tagged(h_tag);
        let h_mesh = engine.build_within(&hole, CPU).unwrap();
        assert!(h_mesh.exact && (h_mesh.volume - (8_000.0 - 20. * PI)).abs() < 1e-3, "{kind} hole vol={}", h_mesh.volume);

        // (g) Extrude Up to Face to original +Y top face from y = -12: cuts circle r=2 through full 20mm height
        let tool = Solid::Placed {
            solid: Box::new(Solid::Extrude {
                profile: Profile { outlines: vec![Outline::Circle { center: [0., 0.], radius: 2. }] },
                plane: Plane::Xz,
                height: 5.,
                both: false,
            }),
            position: [0., -12., 0.],
            rotation: [0.; 3],
        };
        let utf = Solid::ExtrudeUntil {
            stock: Box::new(box_body()),
            tool: Box::new(tool),
            mode: BoolMode::Difference,
            end: ExtrusionLimit::Face(Box::new(face_name.clone())),
        };
        let utf_mesh = engine.build_within(&utf, CPU).unwrap();
        assert!(utf_mesh.exact && (utf_mesh.volume - (8_000.0 - 80. * PI)).abs() < 1e-3, "{kind} utf vol={}", utf_mesh.volume);

        // (h) Second repeat (Mirror on original +Y face): hand volume = 2 * 8000 = 16000.0
        let m2 = Repeat {
            name: RepeatName { label: "Mirror 1".into(), kind: RepeatKind::Mirror },
            operation: RepeatOperation::OnFace { name: Box::new(face_name.clone()), offset: 0., keep: true },
            position: [0.; 3],
            rotation: [0.; 3],
            whole_body: true,
            seed: None,
        }.solid_for(box_body(), Some(14)).unwrap();
        let m2_mesh = engine.build_within(&m2, CPU).unwrap();
        assert!(m2_mesh.exact && (m2_mesh.volume - 16_000.0).abs() < 1e-3, "{kind} mirror_on_face vol={}", m2_mesh.volume);

        // (i) Second repeat (Linear Pattern along original edge): hand volume = 16000.0
        let p2 = Repeat {
            name: RepeatName { label: "Linear Pattern 1".into(), kind: RepeatKind::LinearRow },
            operation: RepeatOperation::AlongEdge { name: Box::new(edge_name.clone()), spacing: 30., count: 2 },
            position: [0.; 3],
            rotation: [0.; 3],
            whole_body: true,
            seed: None,
        }.solid_for(box_body(), Some(15)).unwrap();
        let p2_mesh = engine.build_within(&p2, CPU).unwrap();
        assert!(p2_mesh.exact && (p2_mesh.volume - 16_000.0).abs() < 1e-3, "{kind} pattern_on_edge vol={}", p2_mesh.volume);
    }

    // (j) RadialHole on a cylindrical wall after removing Linear / Mirror
    for kind in ["linear", "mirror"] {
        let rep = engine.build_within(&repeated(cyl_body(), kind, 6), CPU).unwrap();
        let pt = [-8., 0., 0.];
        let n = [-1., 0., 0.];
        let f = rep.face_at(pt, n).unwrap();
        let CylinderHolePick { face, location, .. } = rep
            .cylinder_hole_pick(MeshHit { part: MeshPart::Face(f), point: pt, normal: n })
            .unwrap()
            .unwrap();
        let rh = Solid::RadialHole(Box::new(RadialHole {
            stock: Box::new(cyl_body()),
            face,
            location,
            shape: HoleShape::Straight,
            diameter: 3.,
            depth: Some(5.),
            label: "Hole 1".into(),
        }));
        let rh_mesh = engine.build_within(&rh, CPU).unwrap();
        let cyl_vol = PI * 64. * 20.;
        assert!(rh_mesh.exact && rh_mesh.volume < cyl_vol - 30. && rh_mesh.volume > cyl_vol - 50.,
            "{kind} radial hole vol={}", rh_mesh.volume);
    }
}

#[test]
fn copy_pick_fails_and_chained_repeats_keep_surviving_inner_instance() {
    let mut engine = MeshEngine::new();
    // Chain: Mirror (id 7, across Z = 25) of Linear Pattern (id 6, +50 X, count 2)
    let pat = Solid::Pattern {
        solid: Box::new(box_body()),
        step: PatternStep::Linear([50., 0., 0.]),
        count: 2,
    }.tagged(NodeTag::new(6, "Linear Pattern 1"));
    let mir = Solid::Mirror {
        solid: Box::new(pat.clone()),
        plane: Plane3::Xy,
        offset: 25.,
        keep: true,
    }.tagged(NodeTag::new(7, "Mirror 1"));

    let full = engine.build_within(&mir, CPU).unwrap();
    let only_pat = engine.build_within(&pat, CPU).unwrap();
    let alone = engine.build_within(&box_body(), CPU).unwrap();

    // Pick on original (0, 10, 0): carries (6, 0) and (7, 0)
    let orig_f = full.face_name(full.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize).unwrap().clone();
    // Pick on Linear copy 2 (50, 10, 0): carries (6, 1) and (7, 0)
    let pat_copy_f = full.face_name(full.face_at([50., 10., 0.], [0., 1., 0.]).unwrap() as usize).unwrap().clone();
    // Pick on Mirror copy of original (0, 10, 50): carries (6, 0) and (7, 1)
    let mir_copy_f = full.face_name(full.face_at([0., 10., 50.], [0., 1., 0.]).unwrap() as usize).unwrap().clone();

    // Remove outer Mirror (7 absent, 6 present):
    // - original resolves to the exact face at x = 0 (NOT x = 50)
    let i_orig = only_pat.named_face_index(&orig_f).unwrap();
    assert_eq!(only_pat.face_at([0., 10., 0.], [0., 1., 0.]), Some(i_orig as u32));
    // - copy 2 of Linear Pattern resolves to the exact face at x = 50 (NOT x = 0)
    let i_copy2 = only_pat.named_face_index(&pat_copy_f).unwrap();
    assert_eq!(only_pat.face_at([50., 10., 0.], [0., 1., 0.]), Some(i_copy2 as u32));
    // - mirrored copy (7, 1) is GONE
    let err = only_pat.named_face_index(&mir_copy_f).unwrap_err();
    assert!(err.message.contains("is gone"), "{}", err.message);

    // Remove both repeats (6 and 7 absent):
    // - original resolves to x = 0
    assert!(alone.named_face_index(&orig_f).is_ok());
    // - both copy picks are GONE
    assert!(alone.named_face_index(&pat_copy_f).unwrap_err().message.contains("is gone"));
    assert!(alone.named_face_index(&mir_copy_f).unwrap_err().message.contains("is gone"));

    // Asymmetric guarantee: an unqualified pick made on `alone` NEVER binds while `pat` is present
    let unqual = alone.face_name(alone.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize).unwrap().clone();
    assert!(only_pat.named_face_index(&unqual).is_err());
}

/// Decision N-472 R(c) & R(d) (T3 superseded): `marked_repeats` from `face_origins` recognizes
/// an untagged `Repeat::solid_for(hole, Some(99))` from its faces' `(99, 0/1)` marks, strips
/// an idle outer repeat whose tag is still in the recipe without marking any face (Finding 1),
/// and refuses `instance 0` on `Mirror { keep: false }` (where only `instance 1` marks the body).
#[test]
fn marked_repeats_supersedes_t3_fixes_idle_outer_tag_and_blocks_keep_false() {
    let mut engine = MeshEngine::new();
    // 1. Raw Repeat::solid_for(tagged_hole, Some(99)) without outer .tagged(NodeTag::new(99, ...))
    let plate = Solid::Box { size: [100., 100., 20.] }.tagged(NodeTag::new(1, "Box 1"));
    let hole = Solid::Hole {
        solid: Box::new(plate),
        shape: HoleShape::Straight,
        diameter: 10.,
        depth: Some(8.),
        at: FacePick { point: [-20., -15., 10.], normal: [0., 0., 1.] },
    }
    .tagged(NodeTag::new(2, "Hole 1"));
    let rep = solid_engine::Repeat {
        name: RepeatName { label: "Linear Pattern 1".into(), kind: RepeatKind::LinearRow },
        operation: solid_engine::RepeatOperation::Pattern {
            step: PatternStep::Linear([30., 0., 0.]),
            count: 2,
        },
        position: [0.; 3],
        rotation: [0.; 3],
        whole_body: false,
        seed: Some(2),
    }
    .solid_for(hole, Some(99))
    .unwrap();
    let m = engine.build_within(&rep, CPU).unwrap();
    let floor_i = m.face_at([-20., -15., 2.], [0., 0., 1.]).unwrap() as usize;
    let mut saved = m.face_name(floor_i).unwrap().clone();
    saved.faces[0].parents.push(solid_engine::SurfaceName {
        item: 77,
        role: "instance 0".into(),
        curve: None,
        parents: vec![],
    });
    saved.faces[0].parents.sort();
    // Repeat 99 marks the body (even with no NodeTag 99), repeat 77 does not: resolves cleanly.
    assert_eq!(m.named_face_index(&saved).unwrap(), floor_i);

    // 2. Idle outer tag in the recipe that marks ZERO faces (Review BZ Finding 1):
    let idle_outer = box_body().tagged(NodeTag::new(7, "Mirror 1"));
    let m_idle = engine.build_within(&idle_outer, CPU).unwrap();
    let mut from_chain = m_idle
        .face_name(m_idle.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize)
        .unwrap()
        .clone();
    for id in [6, 7] {
        from_chain.faces[0].parents.push(solid_engine::SurfaceName {
            item: id,
            role: "instance 0".into(),
            curve: None,
            parents: vec![],
        });
    }
    from_chain.faces[0].parents.sort();
    assert!(m_idle.named_face_index(&from_chain).is_ok());

    // 3. Mirror { keep: false }: body carries only (8, 1), so 8 marks the body and (8, 0) fails.
    let mir_no_keep = Solid::Mirror {
        solid: Box::new(box_body()),
        plane: Plane3::Xy,
        offset: 25.,
        keep: false,
    }
    .tagged(NodeTag::new(8, "Mirror 1"));
    let m_nk = engine.build_within(&mir_no_keep, CPU).unwrap();
    let mut orig_on_nk = m_idle
        .face_name(m_idle.face_at([0., 10., 0.], [0., 1., 0.]).unwrap() as usize)
        .unwrap()
        .clone();
    orig_on_nk.faces[0].parents.push(solid_engine::SurfaceName {
        item: 8,
        role: "instance 0".into(),
        curve: None,
        parents: vec![],
    });
    orig_on_nk.faces[0].parents.sort();
    assert!(m_nk.named_face_index(&orig_on_nk).is_err());
}
