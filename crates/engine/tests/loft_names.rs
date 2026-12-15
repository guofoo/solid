use solid_engine::{
    Engine, FacePick, MeshEngine, NodeTag, Outline, Plane, Profile, ProfileSection, SketchFrame,
    Solid,
};
fn drill(s: Solid, t: NodeTag, p: [f64; 3], normal: [f64; 3]) -> Solid {
    Solid::Hole {
        shape: Default::default(),
        solid: s.into(),
        diameter: 2.,
        depth: Some(3.),
        at: FacePick { point: p, normal },
    }
    .tagged(t)
}
fn loft(w: f64, r: f64, plane: Plane) -> Solid {
    let sections = [(0., 40.), (10., w)].map(|(d, x)| {
        let mut frame = SketchFrame {
            plane,
            position: [0.; 3],
            rotation: [0., r, 0.],
        };
        frame.position = solid_engine::plane_axes(plane).2.map(|n| n * d);
        ProfileSection {
            frame,
            profile: Profile {
                outlines: vec![Outline::Rect {
                    center: [0.; 2],
                    size: [x, 22.],
                }],
            },
        }
    });
    let mut tag = NodeTag::new(3, "Loft 1");
    tag.curves = (1..=4).map(|i| (i, format!("Line {i}"))).collect();
    Solid::Loft {
        sections: sections.to_vec(),
    }
    .tagged(tag)
}
#[test]
fn equal_and_tapered_lofts_keep_the_same_section_cap() {
    let mut e = MeshEngine::new();
    let p = [3., 10., 2.];
    let normal = [0., 1., 0.];
    let mut t = NodeTag::new(4, "Hole 1");
    t.capture = true;
    let m = e
        .build(&drill(loft(40., 0., Plane::Xz), t.clone(), p, normal))
        .unwrap();

    t.capture = false;
    t.picks = m.captured.clone();
    let s = loft(38., 0., Plane::Xz);
    let base = e.build(&s).unwrap();
    assert!(base.exact);

    let after = e.build(&drill(s, t, p, normal));

    assert!(after.unwrap().exact);
}
#[test]
fn rotating_both_loft_sections_turns_the_bore_with_the_cap() {
    let mut e = MeshEngine::new();
    let p = [6., 10., 2.];
    let n = [0., 1., 0.];
    let mut t = NodeTag::new(4, "Hole 1");
    t.capture = true;
    let m = e
        .build(&drill(loft(40., 0., Plane::Xz), t.clone(), p, n))
        .unwrap();
    t.capture = false;
    t.picks = m.captured.clone();
    let turned = e.build(&drill(loft(40., 90., Plane::Xz), t, p, n)).unwrap();

    assert!((turned.centre[2] + m.centre[0]).abs() < 1e-6);
}
#[test]
fn a_loft_section_moving_below_its_partner_carries_its_bore() {
    let mut e = MeshEngine::new();
    let p = [3., 10., 2.];
    let n = [0., 1., 0.];
    let mut tag = NodeTag::new(4, "Pocket");
    tag.capture = true;
    let before = e
        .build(&drill(loft(38., 0., Plane::Xz), tag.clone(), p, n))
        .unwrap();
    tag.capture = false;
    tag.picks = before.captured.clone();
    let mut reversed = loft(38., 0., Plane::Xz);
    if let Solid::Tagged { solid, .. } = &mut reversed {
        if let Solid::Loft { sections } = solid.as_mut() {
            sections[1].frame.position[1] = -10.;
        }
    }
    let src = e.build(&reversed).unwrap();
    let hole = e.build(&drill(reversed, tag.clone(), p, n)).unwrap();
    let name = tag.picks[0].as_ref().unwrap();
    let hit = src
        .named_face_pick(
            name,
            FacePick {
                point: p,
                normal: n,
            },
            false,
        )
        .unwrap();

    assert!(hole.exact);
    assert!(hit.point[1] < -9.99 && hit.normal[1] < -0.999999);
}

/// The caps by their sections; since `loftnames1` (N-315) the four sides by the line of the
/// first section an edge of each lies on, each line once.
#[test]
fn loft_caps_have_section_names_on_each_plane_and_the_sides_their_first_sections_lines() {
    for plane in [Plane::Xz, Plane::Xy, Plane::Yz] {
        let mut shape = loft(38., 0., plane);
        let Solid::Tagged { tag, .. } = &mut shape else {
            unreachable!()
        };
        tag.loft_sections = vec![70, 91];
        let mesh = MeshEngine::new().build(&shape).unwrap();
        let n = solid_engine::plane_axes(plane).2;
        for (height, sign, id) in [(0., -1., 70), (10., 1., 91)] {
            let face = mesh
                .face_at(n.map(|v| height * v), n.map(|v| sign * v))
                .unwrap();
            assert_eq!(
                mesh.face_name(face as usize).unwrap().faces[0].parents[0].item,
                id
            );
        }
        assert_eq!(mesh.face_names.iter().flatten().count(), 6);
        let mut sides: Vec<_> = mesh.face_names.iter().flatten().map(|n| &n.faces[0])
            .filter(|f| f.role == "side").map(|f| f.curve).collect();
        sides.sort();
        assert_eq!(sides, [Some(1), Some(2), Some(3), Some(4)], "{plane:?}");
    }
}
