use solid_engine::{BoolMode, Engine, FacePick, MeshEngine, NodeTag, Solid};
fn box_body(id: u64, size: [f64; 3]) -> Solid {
    Solid::Box { size }.tagged(NodeTag::new(id, format!("Box {id}")))
}
fn place(s: Solid, position: [f64; 3], rotation: [f64; 3]) -> Solid {
    Solid::Placed {
        solid: s.into(),
        position,
        rotation,
    }
}
fn drill(s: Solid, t: NodeTag, p: [f64; 3], normal: [f64; 3]) -> Solid {
    Solid::Hole {
        solid: s.into(),
        diameter: 2.,
        depth: Some(3.),
        at: FacePick { point: p, normal },
    }
    .tagged(t)
}
#[test]
fn resizing_an_identical_sibling_preserves_both_distinct_owners() {
    let mut e = MeshEngine::new();
    let source = |w| {
        Solid::Boolean {
            mode: BoolMode::Union,
            a: box_body(1, [20., 10., 20.]).into(),
            tools: vec![place(box_body(2, [w, 10., 20.]), [40., 0., 0.], [0.; 3])],
        }
        .tagged(NodeTag::new(3, "Union"))
    };
    let p = [0., 5., 0.];
    let n = [0., 1., 0.];
    let mut t = NodeTag::new(4, "Hole");
    t.capture = true;
    let before = e.build(&drill(source(18.), t.clone(), p, n)).unwrap();
    assert!(before.captured[0].is_some());
    t.picks = before.captured.clone();
    t.capture = false;
    let b = e.build(&source(20.)).unwrap();
    eprintln!(
        "exact {}, unchanged top {:?}, sibling {:?}",
        b.exact,
        b.face_name(b.face_at(p, n).unwrap() as usize),
        b.face_name(b.face_at([40., 5., 0.], n).unwrap() as usize)
    );
    for (p, id) in [([0., 5., 0.], 1), ([40., 5., 0.], 2)] {
        assert_eq!(
            b.face_name(b.face_at(p, n).unwrap() as usize)
                .map(|name| name.faces[0].item),
            Some(id)
        );
    }
    let after = e.build(&drill(source(20.), t, p, n));
    eprintln!("after {:?}", after.as_ref().map(|m| m.centre));
    assert!(after.is_ok());
}

#[test]
fn a_named_oblique_hole_uses_evaluation_precision_at_every_placement() {
    let mut e = MeshEngine::new();
    let rot = [22., 17., 13.];
    let mat = solid_engine::placement_matrix([0.; 3], rot);
    let at = [6., 5., 2.];
    let p = mat.map(|[a, b, c, d]| a * at[0] + b * at[1] + c * at[2] + d);
    let n = mat.map(|r| r[1]);
    let src = |pos| place(box_body(1, [40., 10., 22.]), pos, rot);
    let mut t = NodeTag::new(4, "Hole");
    t.capture = true;
    let m = e.build(&drill(src([0.; 3]), t.clone(), p, n)).unwrap();
    t.capture = false;
    t.picks = m.captured.clone();
    assert!(t.picks[0].is_some());
    for pos in [
        [0.; 3],
        [1000., 330., -770.],
        [10000., 3300., -7700.],
        [0.; 3],
    ] {
        let solid = src(pos);
        let at = e
            .build(&solid)
            .unwrap()
            .named_face_pick(
                t.picks[0].as_ref().unwrap(),
                FacePick {
                    point: p,
                    normal: n,
                },
                false,
            )
            .unwrap();
        for i in 0..3 {
            assert!((at.point[i] - pos[i] - p[i]).abs() < 1e-7);
        }
        let r = e.build(&drill(solid, t.clone(), p, n));
        assert!(r.is_ok());
        eprintln!(
            "translated previously named source {pos:?} -> {:?}",
            r.as_ref().map(|m| (m.exact, m.centre))
        );
    }
}
