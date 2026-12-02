use solid_engine::*;
use std::f64::consts::PI;

fn rounded_profile(length: f64, width: f64, radius: f64) -> Profile {
    use Segment::{Arc, Line};
    let x = length / 2. - radius;
    let y = width / 2. - radius;
    let q = radius * std::f64::consts::FRAC_1_SQRT_2;
    Profile {
        outlines: vec![Outline::Path {
            start: [x, -y - radius],
            segments: vec![
                Arc {
                    through: [x + q, -y - q],
                    to: [x + radius, -y],
                },
                Line {
                    to: [x + radius, y],
                },
                Arc {
                    through: [x + q, y + q],
                    to: [x, y + radius],
                },
                Line {
                    to: [-x, y + radius],
                },
                Arc {
                    through: [-x - q, y + q],
                    to: [-x - radius, y],
                },
                Line {
                    to: [-x - radius, -y],
                },
                Arc {
                    through: [-x - q, -y - q],
                    to: [-x, -y - radius],
                },
            ],
        }],
    }
}

fn top_shell(body: Solid, height: f64, thickness: f64) -> Solid {
    Solid::Shell {
        solid: body.into(),
        thickness,
        open: vec![FacePick {
            point: [0., height, 0.],
            normal: [0., 1., 0.],
        }],
    }
}

fn enclosure_volume(l: f64, w: f64, h: f64, r: f64, t: f64) -> f64 {
    let section = |l: f64, w: f64, r: f64| l * w - (4. - PI) * r * r;
    section(l, w, r) * h - section(l - 2. * t, w - 2. * t, r - t) * (h - t)
}

#[test]
fn rounded_sketch_makes_an_exact_open_enclosure() {
    let stock = Solid::Extrude {
        profile: rounded_profile(100., 70., 6.),
        plane: Plane::Xz,
        height: 40.,
        both: false,
    };
    let shell = top_shell(stock, 40., 2.);
    let m = MeshEngine::new().build(&shell).unwrap();
    assert!(
        m.exact,
        "{:?}, volume {}",
        m.approximation_reason(),
        m.volume
    );
    assert!(
        (m.volume - enclosure_volume(100., 70., 40., 6., 2.)).abs() < 0.0005,
        "{}",
        m.volume
    );
    // A quarter-cylinder has lateral area pi*r*h/2. Check the actual curved
    // faces and their tessellated points as well as the independent mass integral.
    let mut inner_arcs = 0;
    for (id, face) in m
        .face_info
        .iter()
        .enumerate()
        .filter(|(_, f)| f.normal.is_none())
    {
        if (face.area - PI * 4. * 38. / 2.).abs() > 0.0005 {
            continue;
        }
        inner_arcs += 1;
        for (triangle, _) in m
            .indices
            .chunks_exact(3)
            .zip(&m.face_of)
            .filter(|(_, f)| **f as usize == id)
        {
            for &v in triangle {
                let [x, _, z] = m.positions[v as usize].map(f64::from);
                assert!(((x.abs() - 44.).hypot(z.abs() - 29.) - 4.).abs() < 1e-5);
            }
        }
    }
    assert_eq!(inner_arcs, 4);
}

#[test]
fn vertical_fillets_make_the_same_exact_enclosure() {
    let edges = vec![
        [-50., 0., -35.],
        [-50., 0., 35.],
        [50., 0., 35.],
        [50., 0., -35.],
    ];
    let blank = cuboid(100., 40., 70.);
    let group = Solid::Fillet {
        solid: blank.clone().into(),
        radius: 6.,
        edges: edges.clone(),
    };
    let separate = edges.into_iter().fold(blank, |body, edge| Solid::Fillet {
        solid: body.into(),
        radius: 6.,
        edges: vec![edge],
    });
    for stock in [group, separate] {
        let m = MeshEngine::new().build(&top_shell(stock, 20., 2.)).unwrap();
        assert!(m.exact, "{:?}", m.approximation_reason());
        assert!(
            (m.volume - enclosure_volume(100., 70., 40., 6., 2.)).abs() < 0.0005,
            "{}",
            m.volume
        );
    }
}

fn placed(s: Solid, at: [f64; 3]) -> Solid {
    Solid::Placed {
        solid: s.into(),
        position: at,
        rotation: [0.; 3],
    }
}
fn boolean(a: Solid, mode: BoolMode, tools: Vec<Solid>) -> Solid {
    Solid::Boolean {
        mode,
        a: a.into(),
        tools,
    }
}
fn cylinder(r: f64, h: f64) -> Solid {
    Solid::Cylinder {
        radius: r,
        top_radius: r,
        height: h,
    }
}
fn cuboid(x: f64, y: f64, z: f64) -> Solid {
    Solid::Box { size: [x, y, z] }
}

#[test]
fn complete_enclosure_keeps_its_exact_volume_after_every_feature() {
    let (l, w, h, r, t) = (100., 70., 40., 6., 2.);
    let source = Solid::Extrude {
        profile: rounded_profile(l, w, r),
        plane: Plane::Xz,
        height: h,
        both: false,
    };
    let mut e = MeshEngine::new();
    let mut check = |label: &str, b: &Solid, v: f64| {
        let m = e.build(b).unwrap();
        eprintln!("{label}: {} {:?}", m.volume, m.approximation_reason());
        assert!(
            m.exact && (m.volume - v).abs() < 0.0005,
            "{label}: expected {v}, got {} {:?}",
            m.volume,
            m.approximation_reason()
        );
    };
    let mut vol = (l * w - (4. - PI) * r * r) * h;
    check("stock", &source, vol);
    let shell = top_shell(source, h, t);
    vol = enclosure_volume(l, w, h, r, t);
    check("shell", &shell, vol);
    let mut bosses = Vec::new();
    let mut holes = Vec::new();
    for x in [-38., 38.] {
        for z in [-23., 23.] {
            bosses.push(placed(cylinder(4., 30.), [x, 17., z]));
            holes.push(placed(cylinder(1.5, 13.), [x, 26.5, z]));
        }
    }
    let joined = boolean(shell, BoolMode::Union, bosses);
    vol += 4. * PI * 16. * 30.;
    check("bosses", &joined, vol);
    let drilled = boolean(joined, BoolMode::Difference, holes);
    vol -= 4. * PI * 2.25 * 12.;
    check("bores", &drilled, vol);
    let vents = (-2..=2)
        .map(|i| placed(cuboid(2., 15., 4.), [f64::from(i) * 8., 18., 34.]))
        .collect();
    let cut = boolean(drilled, BoolMode::Difference, vents);
    vol -= 5. * 2. * 15. * t;
    check("vents", &cut, vol);
    let notch = boolean(
        cut,
        BoolMode::Difference,
        vec![placed(cuboid(4., 8., 10.), [49., 38., 0.])],
    );
    vol -= 10. * 6. * t;
    check("notch", &notch, vol);
    let bevel = Solid::Chamfer {
        solid: notch.into(),
        size: 1.,
        edges: vec![[0., 0., 35.]],
    };
    let perimeter = 2. * (l + w - 4. * r) + 2. * PI * r;
    check("chamfer", &bevel, vol - perimeter / 2. + PI / 3.);
}

#[test]
fn a_reversed_blind_notch_reports_no_cut_on_a_rounded_enclosure() {
    let enclosure = top_shell(Solid::Extrude {
        profile: rounded_profile(100., 70., 6.),
        plane: Plane::Xz,
        height: 40.,
        both: false,
    }, 40., 3.);
    let tool = |height| placed(Solid::Extrude {
        profile: Profile { outlines: vec![Outline::Rect { center: [0., 0.], size: [10., 12.] }] },
        plane: Plane::Yz, height, both: false,
    }, [50., 35., 0.]);
    let mut engine = MeshEngine::new();
    let original = engine.build(&enclosure).unwrap();
    for (height, unchanged, removed) in [(10., Some(0), 0.), (-10., None, 330.)] {
        let result = engine.build(&boolean(enclosure.clone(), BoolMode::Difference, vec![tool(height)])).unwrap();
        assert!(result.exact, "{:?}", result.approximation_reason());
        assert!((original.volume - result.volume - removed).abs() < 1e-5);
        assert_eq!(result.combination.unwrap().unchanged_tool, unchanged);
    }
}

#[test]
fn a_drilled_block_a_boss_and_a_revolved_cup_are_exact() {
    let block = cuboid(50., 20., 40.);
    let bore = Solid::Hole {
        shape: Default::default(),
        solid: block.clone().into(),
        diameter: 8.,
        depth: None,
        at: FacePick {
            point: [10., 10., 0.],
            normal: [0., 1., 0.],
        },
    };
    let boss = boolean(
        block.clone(),
        BoolMode::Union,
        vec![placed(cylinder(6., 10.), [0., 15., 0.])],
    );
    let cup = Solid::Revolve {
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [5., 9.],
                size: [10., 18.],
            }],
        },
        plane: Plane::Xy,
        angle: 360.,
    };
    for (label, s, v) in [
        (
            "drilled",
            top_shell(bore, 10., 2.),
            (50. * 40. - PI * 16.) * 20. - (46. * 36. - PI * 36.) * 18.,
        ),
        // At the re-entrant boss root the cavity has a quarter-torus transition.
        // Integrate pi*(6-sqrt(2²-u²))² from u=0..2 instead of a sharp radius-4 bore.
        (
            "boss",
            top_shell(boss, 20., 2.),
            50. * 40. * 20. + PI * 36. * 10.
                - (46. * 36. * 16. + PI * 16. * 12. + PI * (48. - 8. / 3. - 12. * PI)),
        ),
        (
            "revolve",
            top_shell(cup, 18., 2.),
            PI * (100. * 18. - 64. * 16.),
        ),
    ] {
        let m = MeshEngine::new().build(&s).unwrap();
        eprintln!(
            "{label}: {} {:?}, expected {v}",
            m.volume,
            m.approximation_reason()
        );
        assert!(m.exact && (m.volume - v).abs() < 0.0005, "{label}");
    }
}

#[test]
fn two_and_three_open_faces_leave_the_expected_walls_in_both_engines() {
    let stock = cuboid(50., 30., 20.);
    let mut faces = Vec::new();
    for (axis, inside) in [
        (0, 48. * 26. * 16.),
        (1, 48. * 28. * 16.),
        (2, 48. * 28. * 18.),
    ] {
        let mut normal = [0.; 3];
        normal[axis] = 1.;
        let point = normal.map(|n| n * [25., 15., 10.][axis]);
        faces.push(FacePick { point, normal });
        let body = Solid::Shell {
            solid: stock.clone().into(),
            thickness: 2.,
            open: faces.clone(),
        };
        for (mut engine, exact) in [(MeshEngine::new(), true), (MeshEngine::mesh_only(), false)] {
            let m = engine.build(&body).unwrap();
            assert_eq!(m.exact, exact);
            assert!((m.volume - (30000. - inside)).abs() < 0.0005);
        }
    }
    // Opposite openings remove both end walls; the length of that axis does not limit the offset.
    let ends = [-1., 1.].map(|sign| FacePick {
        point: [0., sign, 0.],
        normal: [0., sign, 0.],
    });
    let tube = Solid::Shell {
        solid: cuboid(50., 2., 20.).into(),
        thickness: 3.,
        open: ends.to_vec(),
    };
    let m = MeshEngine::new().build(&tube).unwrap();
    assert!(m.exact && (m.volume - 2. * (1000. - 44. * 14.)).abs() < 0.0005);
}

#[test]
fn the_floor_walls_and_rim_keep_their_generators_after_a_resize() {
    let tray = |length, t| {
        let mut tag = NodeTag::new(10, "Outline");
        tag.curves = (1..=8).map(|id| (id, format!("Curve {id}"))).collect();
        tag.loops = vec![tag.curves.clone()];
        tag.outline_ids = vec![1];
        let stock = Solid::Extrude {
            profile: rounded_profile(length, 70., 6.),
            plane: Plane::Xz,
            height: 40.,
            both: false,
        }
        .tagged(tag);
        top_shell(stock, 40., t).tagged(NodeTag::new(11, "Shell"))
    };
    let mut engine = MeshEngine::new();
    let before = engine.build(&tray(100., 2.)).unwrap();
    let after = engine.build(&tray(140., 3.)).unwrap();
    assert!(before.exact && after.exact);
    let mut inner = 0;
    for (id, face) in before.face_info.iter().enumerate() {
        let name = before
            .face_name(id)
            .expect("each of the rounded tray's faces has a generator");
        let next = after.named_face_index(name).unwrap();
        if name.faces[0].role == "inner face" {
            inner += 1;
            assert_eq!(name.faces[0].parents.len(), 1);
            if face.normal == Some([0., 1., 0.]) {
                assert!((face.middle[1] - 2.).abs() < 1e-6);
                assert!((after.face_info[next].middle[1] - 3.).abs() < 1e-6);
            }
        }
    }
    assert_eq!(inner, 9);
    // Use only names saved on the original body to locate the features again.
    // The rim keeps the generating top cap. Its inner and outer right edges
    // move with their respective walls, so their midspan locates the notch.
    let name_at = |normal, height: f64| {
        let i = before
            .face_info
            .iter()
            .position(|f| {
                f.normal == Some(normal)
                    && (f.middle.iter().zip(normal).map(|(a, b)| a * b).sum::<f64>() - height).abs()
                        < 1e-6
            })
            .unwrap();
        before.face_name(i).unwrap().clone()
    };
    let floor = name_at([0., 1., 0.], 2.);
    let rim = name_at([0., 1., 0.], 40.);
    let outer_right = name_at([1., 0., 0.], 50.);
    let inner_right = name_at([-1., 0., 0.], -48.);
    let inner_front = name_at([0., 0., -1.], -33.);
    let plane_point =
        |name: &PickName| after.face_info[after.named_face_index(name).unwrap()].middle;
    let y = plane_point(&floor)[1];
    let x = (plane_point(&inner_right)[0] + plane_point(&outer_right)[0]) / 2.;
    let top = plane_point(&rim)[1];
    assert_eq!(rim.faces[0].role, "top");
    assert!((x - 68.5).abs() < 1e-6 && (y - 3.).abs() < 1e-6 && (top - 40.).abs() < 1e-6);
    let boss_x = plane_point(&inner_right)[0] - 10.;
    let boss_z = plane_point(&inner_front)[2] - 10.;
    assert!((boss_x - 57.).abs() < 1e-6 && (boss_z - 22.).abs() < 1e-6);
    let boss = placed(cylinder(4., 30.), [boss_x, y + 15., boss_z]);
    let notch = placed(cuboid(5., 8., 10.), [x, top - 2., 0.]);
    let joined = boolean(tray(140., 3.), BoolMode::Union, vec![boss]);
    let result = engine
        .build(&boolean(joined, BoolMode::Difference, vec![notch]))
        .unwrap();
    assert!(
        result.exact
            && (result.volume - (enclosure_volume(140., 70., 40., 6., 3.) + PI * 16. * 30. - 180.))
                .abs()
                < 0.0005
    );
}

#[test]
fn an_extruded_cavity_cannot_return_after_its_floor_fills_the_body() {
    let stock = Solid::Extrude {
        profile: rounded_profile(100., 70., 6.),
        plane: Plane::Xz,
        height: 4.,
        both: false,
    };
    for t in [3.5, 4., 4.1, 8., 12.] {
        let result = MeshEngine::new().build(&top_shell(stock.clone(), 4., t));
        assert_eq!(
            result.is_ok(),
            t < 4.,
            "{t} mm: {:?}",
            result.map(|m| (m.exact, m.volume))
        );
    }
}

#[test]
fn a_fillet_shell_and_a_boss_root_report_the_faces_they_can_identify() {
    let tray = |length: f64, wall| {
        let blank = cuboid(length, 40., 70.).tagged(NodeTag::new(1, "Blank"));
        let mut edges = Vec::new();
        for x in [-length / 2., length / 2.] {
            for z in [-35., 35.] {
                edges.push([x, 0., z]);
            }
        }
        let rounded = Solid::Fillet {
            solid: blank.into(),
            radius: 6.,
            edges,
        }
        .tagged(NodeTag::new(2, "Fillet"));
        top_shell(rounded, 20., wall).tagged(NodeTag::new(3, "Shell"))
    };
    let mut e = MeshEngine::new();
    let original = e.build(&tray(100., 2.)).unwrap();
    let resized = e.build(&tray(140., 3.)).unwrap();
    assert!(original.exact && resized.exact);
    assert_eq!(original.face_info.len(), 19);
    for i in 0..original.face_info.len() {
        let name = original
            .face_name(i)
            .expect("every filleted tray wall has an origin");
        let next = resized
            .named_face_index(name)
            .expect("each face still resolves uniquely");
        assert_eq!(resized.face_info[next].normal, original.face_info[i].normal);
    }
    let base = cuboid(50., 20., 40.).tagged(NodeTag::new(1, "Plate"));
    let boss = placed(
        cylinder(6., 10.).tagged(NodeTag::new(2, "Post")),
        [0., 15., 0.],
    );
    let joined = boolean(base, BoolMode::Union, vec![boss]).tagged(NodeTag::new(3, "Join"));
    let make = |t| top_shell(joined.clone(), 20., t).tagged(NodeTag::new(4, "Shell"));
    let thin = e.build(&make(2.)).unwrap();
    let thick = e.build(&make(3.)).unwrap();
    assert!(thin.exact && thick.exact);
    // The bore offsets the cylindrical wall; the rolling transition is made
    // by two faces. They must not share a name even where they are tangent.
    let mut transitions = 0;
    for i in 0..thin.face_info.len() {
        let name = thin.face_name(i).unwrap();
        assert_eq!(thin.named_face_index(name).unwrap(), i);
        let next = thick.named_face_index(name).unwrap();
        assert_eq!(thick.face_info[next].normal, thin.face_info[i].normal);
        if name.faces[0].role == "blend" {
            transitions += 1;
            let parents = &name.faces[0].parents;
            assert_eq!(parents.len(), 2);
            assert_eq!((&*parents[0].role, &*parents[1].role), ("top", "wall"));
        }
    }
    assert_eq!(transitions, 1);
}

#[test]
fn shrinking_a_round_to_a_sharp_corner_cannot_create_a_negative_radius() {
    let blank = Solid::Extrude {
        profile: rounded_profile(100., 70., 6.),
        plane: Plane::Xz,
        height: 40.,
        both: false,
    };
    let mut engine = MeshEngine::new();
    let outer = (100. * 70. - (4. - PI) * 36.) * 40.;
    for t in [0.01_f64, 5.8, 6., 6.01, 8., 34.99, 35., 35.1] {
        let result = engine.build(&top_shell(blank.clone(), 40., t));
        if t >= 35. {
            assert!(result.unwrap_err().message.contains("fills the body"));
            continue;
        }
        let mesh = result.unwrap();
        if t == 0.01 {
            assert!(!mesh.exact);
            assert!(mesh
                .approximation_reason()
                .unwrap()
                .contains("0.05 to 100000 mm"));
            continue;
        }
        let v = outer
            - ((100. - 2. * t) * (70. - 2. * t) - (4. - PI) * (6. - t).max(0.).powi(2)) * (40. - t);
        assert!(
            mesh.exact && (mesh.volume - v).abs() < 0.0005,
            "wall {t} expected {v}, built {}",
            mesh.volume
        );
    }
}

#[test]
fn opening_both_caps_of_a_filleted_box_or_a_revolved_cup_removes_both_floors() {
    let rounded = Solid::Fillet {
        solid: cuboid(100., 40., 70.).into(),
        radius: 6.,
        edges: vec![
            [-50., 0., -35.],
            [-50., 0., 35.],
            [50., 0., -35.],
            [50., 0., 35.],
        ],
    };
    let turned = Solid::Revolve {
        profile: Profile {
            outlines: vec![Outline::Rect {
                center: [5., 9.],
                size: [10., 18.],
            }],
        },
        plane: Plane::Xy,
        angle: 360.,
    };
    let area = |x: f64, y: f64, r: f64| x * y - (4. - PI) * r * r;
    for (solid, lo, hi, expected) in [
        (
            rounded,
            -20.,
            20.,
            (area(100., 70., 6.) - area(96., 66., 4.)) * 40.,
        ),
        (turned, 0., 18., PI * (100. - 64.) * 18.),
    ] {
        let tube = Solid::Shell {
            solid: solid.into(),
            thickness: 2.,
            open: vec![
                FacePick {
                    point: [0., lo, 0.],
                    normal: [0., -1., 0.],
                },
                FacePick {
                    point: [0., hi, 0.],
                    normal: [0., 1., 0.],
                },
            ],
        };
        for mut engine in [MeshEngine::new(), MeshEngine::for_command()] {
            let m = engine.build(&tube).unwrap();
            assert!(
                m.exact && (m.volume - expected).abs() < 0.0005,
                "{} {:?}",
                m.volume,
                m.approximation_reason()
            );
        }
    }
}
