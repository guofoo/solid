//! The oracle parses the STEP text in a separate process. It has no engine or writer dependency.
use solid_engine::*;
use std::{fs, process::Command};

fn block() -> Solid {
    Solid::Box {
        size: [20., 12., 16.],
    }
}
fn cylinder(lo: f64, hi: f64) -> Solid {
    Solid::Cylinder {
        radius: lo,
        top_radius: hi,
        height: 20.,
    }
}
fn profile(outline: Outline) -> Profile {
    Profile {
        outlines: vec![outline],
    }
}
fn check(name: &str, cases: Vec<(&str, Solid)>) {
    let mut file = StepFile::default();
    let mut trace = String::new();
    let mut expected=Vec::new();
    let dir = std::env::temp_dir().join(format!("solid-step-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (i, (label, solid)) in cases.into_iter().enumerate() {
        // A different rotation and translation for each root detects transforming just points or just axes.
        let position = [41. + 30. * i as f64, -7., 13.];
        let (v, a) = file
            .add(label, &solid, position, [13., 27., -38.])
            .unwrap_or_else(|error| panic!("{label}: {error}"));
        expected.push((label,v,a));
        trace.push_str(&format!(
            "[solid-step] {label:?} volume={v:.15} area={a:.15}\n"
        ));
    }
    let step = dir.join("test.step");
    let oracle = dir.join("expected.log");
    let initial = String::from_utf8(file.finish().unwrap()).unwrap();
    fs::write(&step, &initial).unwrap();
    let imported = import_step(&initial).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(
        imported.omitted.is_empty(),
        "{name}: {:?}",
        imported.omitted
    );
    assert_eq!(
        imported
            .bodies
            .iter()
            .map(|(_, s)| s.face_count())
            .sum::<usize>(),
        initial.matches("=ADVANCED_FACE(").count()
    );
    for (label, v, a) in expected {
        let parts = imported.bodies.iter().filter(|(n, _)| n == label);
        let (w, b) = parts.fold((0., 0.), |(v, a), (_, s)| (v + s.volume(), a + s.area()));
        assert!(
            (w - v).abs() <= v * 1e-6 && (a - b).abs() <= a * 1e-6,
            "{label}: {w} vs {v}, {a} vs {b}"
        );
    }
    let export = |parts: StepImport| {
        let mut file = StepFile::default();
        for (name, body) in parts.bodies {
            file.add(&name, &Solid::Imported(body), [0.; 3], [0.; 3])
                .unwrap();
        }
        String::from_utf8(file.finish().unwrap()).unwrap()
    };
    let second = export(imported);
    let third = export(import_step(&second).unwrap());
    assert_eq!(
        second.split_once("DATA;").unwrap().1,
        third.split_once("DATA;").unwrap().1
    );
    fs::write(&oracle, trace).unwrap();
    let result = Command::new("python3")
        .args([
            "-B",
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_readback/check.py"),
        ])
        .arg(&step)
        .arg("--trace")
        .arg(&oracle)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{name}: {}\n{}",
        String::from_utf8_lossy(&result.stderr),
        String::from_utf8_lossy(&result.stdout)
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn placed_analytic_primitives_keep_their_bounds_and_measures() {
    check(
        "primitives",
        vec![
            ("Pilot's Ø🙂", block()),
            ("cylinder", cylinder(3., 3.)),
            ("cone", cylinder(10., 0.)),
            ("expanding", cylinder(2., 6.)),
            ("sphere", Solid::Sphere { radius: 9. }),
            (
                "torus",
                Solid::Torus {
                    radius: 18.,
                    tube: 4.,
                },
            ),
        ],
    );
}
#[test]
fn trims_poles_rounds_blind_and_through_holes_and_cavities() {
    let top = FacePick {
        point: [0., 6., 0.],
        normal: [0., 1., 0.],
    };
    check(
        "finishes",
        vec![
            (
                "edge round",
                Solid::Fillet {
                    solid: block().into(),
                    radius: 1.,
                    edges: vec![[0., 6., 8.]],
                },
            ),
            (
                "all rounds",
                Solid::Fillet {
                    solid: block().into(),
                    radius: 1.,
                    edges: vec![],
                },
            ),
            (
                "chamfer",
                Solid::Chamfer {
                    solid: block().into(),
                    size: 1.,
                    edges: vec![[0., 6., 8.]],
                },
            ),
            (
                "open shell",
                Solid::Shell {
                    solid: block().into(),
                    thickness: 1.,
                    open: vec![top.clone()],
                },
            ),
            (
                "closed shell",
                Solid::Shell {
                    solid: block().into(),
                    thickness: 1.,
                    open: vec![],
                },
            ),
            (
                "through",
                Solid::Hole {
                    shape: Default::default(),
                    solid: block().into(),
                    diameter: 4.,
                    depth: None,
                    at: top.clone(),
                },
            ),
            (
                "blind",
                Solid::Hole {
                    shape: Default::default(),
                    solid: block().into(),
                    diameter: 4.,
                    depth: Some(4.),
                    at: top,
                },
            ),
        ],
    );
}
#[test]
fn booleans_patterns_and_disjoint_material_regions() {
    let overlap = Solid::Placed {
        solid: block().into(),
        position: [8., 0., 0.],
        rotation: [0.; 3],
    };
    check(
        "booleans",
        vec![
            (
                "elliptical bore rims",
                Solid::Boolean {
                    mode: BoolMode::Difference,
                    a: block().into(),
                    tools: vec![Solid::Placed {
                        solid: cylinder(3., 3.).into(),
                        position: [0.; 3],
                        rotation: [0., 0., 23.],
                    }],
                },
            ),
            (
                "bore",
                Solid::Boolean {
                    mode: BoolMode::Difference,
                    a: block().into(),
                    tools: vec![cylinder(3., 3.)],
                },
            ),
            (
                "union",
                Solid::Boolean {
                    mode: BoolMode::Union,
                    a: block().into(),
                    tools: vec![overlap.clone()],
                },
            ),
            (
                "intersection",
                Solid::Boolean {
                    mode: BoolMode::Intersection,
                    a: block().into(),
                    tools: vec![overlap],
                },
            ),
            (
                "three blocks",
                Solid::Pattern {
                    solid: block().into(),
                    step: PatternStep::Linear([23., 0., 0.]),
                    count: 3,
                },
            ),
        ],
    );
}
#[test]
fn curved_extrusions_partial_revolutions_sweeps_and_lofts() {
    let arc = profile(Outline::Path {
        start: [0., 0.],
        segments: vec![
            Segment::Arc {
                through: [3., -3.],
                to: [6., 0.],
            },
            Segment::Line { to: [6., 4.] },
            Segment::Line { to: [0., 4.] },
        ],
    });
    let ring = profile(Outline::Rect {
        center: [3.5, 3.],
        size: [3., 6.],
    });
    let frame = SketchFrame {
        plane: Plane::Yz,
        position: [11., 0., 0.],
        rotation: [0.; 3],
    };
    let section = ProfileSection {
        frame,
        profile: profile(Outline::Circle {
            center: [0., 2.],
            radius: 3.,
        }),
    };
    let mut end = section.clone();
    end.frame.position[0] = 31.;
    let rail = SweepPath {
        frame: SketchFrame {
            plane: Plane::Xy,
            position: [11., 5., 0.],
            rotation: [0.; 3],
        },
        start: [0.; 2],
        segments: vec![Segment::Line { to: [20., 0.] }],
        closed: false,
    };
    let mut offset = end.clone();
    offset.profile = profile(Outline::Circle {
        center: [4., 2.],
        radius: 2.,
    });
    check(
        "profiles",
        vec![
            (
                "arc extrusion",
                Solid::Extrude {
                    profile: arc,
                    plane: Plane::Xz,
                    height: 5.,
                    both: false,
                },
            ),
            (
                "full turn",
                Solid::Revolve {
                    profile: ring.clone(),
                    plane: Plane::Xy,
                    angle: 360.,
                },
            ),
            (
                "partial turn",
                Solid::Revolve {
                    profile: ring,
                    plane: Plane::Xy,
                    angle: 127.,
                },
            ),
            (
                "straight sweep",
                Solid::Sweep {
                    profile: section.clone().into(),
                    path: rail.into(),
                },
            ),
            (
                "oblique rational loft",
                Solid::Loft {
                    sections: vec![section.clone(), offset],
                },
            ),
            (
                "round loft",
                Solid::Loft {
                    sections: vec![section, end],
                },
            ),
        ],
    );
}

#[test]
fn world_vertices_and_deliberately_broken_step_files() {
    let dir = std::env::temp_dir().join(format!("solid-step-corrupt-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.step");
    let mut file = StepFile::default();
    file.add("Placed box", &block(), [13., -7., 11.], [0., 0., 90.])
        .unwrap();
    let count = file.body_count();
    assert!(matches!(
        file.add(
            "Invalid",
            &Solid::Invalid("A missing face".into()),
            [0.; 3],
            [0.; 3]
        ),
        Err(StepError::Omitted(_))
    ));
    assert!(matches!(
        file.add("Misplaced", &block(), [f64::NAN, 0., 0.], [0.; 3]),
        Err(StepError::Encoding(_))
    ));
    assert!(
        matches!(file.add("Too far",&block(),[1e20,0.,0.],[0.;3]),Err(StepError::Encoding(why)) if why.contains("nearer the origin"))
    );
    assert_eq!(file.body_count(), count);
    fs::write(&path, file.finish().unwrap()).unwrap();
    let result = Command::new("python3")
        .args([
            "-B",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/step_readback/test_oracle.py"
            ),
        ])
        .arg(&path)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    fs::remove_dir_all(dir).unwrap();
}

/// The tester's bracket: an L, a fillet in its inside corner and a gusset 10 mm in from one end.
#[test]
fn a_gusset_over_an_inside_fillet_reads_back_at_the_volume_of_the_formula() {
    use std::f64::consts::PI;
    let corners = [[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.]];
    let l = Solid::Extrude {
        profile: profile(Outline::Path { start: [0., 0.], segments: corners.into_iter().map(|to| Segment::Line { to }).collect() }),
        plane: Plane::Xy,
        height: 80.,
        both: true,
    };
    let dir = std::env::temp_dir().join(format!("solid-step-gusset-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let step = dir.join("gussets.step");
    let mut file = StepFile::default();
    let mut expected = Vec::new();
    for radius in [2., 5., 10.] {
        let rib = Solid::Rib {
            solid: Box::new(Solid::Fillet { solid: Box::new(l.clone()), radius, edges: vec![[6., 6., 0.]] }),
            path: Box::new(SweepPath {
                frame: SketchFrame { plane: Plane::Xy, position: [0., 0., 30.], rotation: [0.; 3] },
                start: [6., 36.],
                segments: vec![Segment::Line { to: [36., 6.] }],
                closed: false,
            }),
            thickness: 6.,
            flipped: false,
            include_stock: true,
        };
        let filled = radius * radius * (1. - PI / 4.);
        let label = format!("R{radius}");
        file.add(&label, &rib, [0.; 3], [0.; 3]).unwrap_or_else(|e| panic!("{label}: {e}"));
        expected.push((label, 80. * (684. + filled) + 6. * (450. - filled)));
    }
    fs::write(&step, file.finish().unwrap()).unwrap();
    let result = Command::new("python3")
        .args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_readback/check.py")])
        .arg(&step)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&result.stdout);
    assert!(result.status.success(), "{}\n{out}", String::from_utf8_lossy(&result.stderr));
    for (label, volume) in expected {
        // The reader prints one JSON object per solid: {"name": .., "area": .., "volume": .., ..}.
        let at = out.find(&format!("\"name\": \"{label}\"")).unwrap_or_else(|| panic!("{label} in {out}"));
        let rest = &out[at..];
        let v = rest[rest.find("\"volume\": ").unwrap() + 10..].split([',', '}']).next().unwrap();
        let read: f64 = v.trim().parse().unwrap();
        assert!((read - volume).abs() < 0.0005, "{label}: read {read} vs formula {volume}");
    }
    fs::remove_dir_all(dir).unwrap();
}

/// The product carries the name it is given, and two solids of one name stay two solids.
#[test]
fn a_named_product_and_two_solids_of_one_name_read_back_by_name() {
    let dir = std::env::temp_dir().join(format!("solid-step-names-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let read = |path: &std::path::Path, extra: &[&str]| {
        let result = Command::new("python3")
            .args(["-B", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/step_readback/check.py")])
            .arg(path)
            .args(extra)
            .output()
            .unwrap();
        (result.status.success(), String::from_utf8_lossy(&result.stderr).into_owned())
    };
    let path = dir.join("pins.step");
    let mut file = StepFile::default();
    file.add("Pin", &block(), [0.; 3], [0.; 3]).unwrap();
    file.add("Pin", &block(), [40., 0., 0.], [0.; 3]).unwrap();
    file.set_product("Pin's 'box'");
    assert_eq!(file.body_count(), 2);
    fs::write(&path, file.finish().unwrap()).unwrap();
    let (ok, why) = read(&path, &["--name", "Pin", "--name", "Pin", "--product", "Pin's 'box'"]);
    assert!(ok, "{why}");
    // The reader notices a wrong name, a missing solid and a wrong product.
    assert!(!read(&path, &["--name", "Pin", "--name", "Box"]).0);
    assert!(!read(&path, &["--name", "Pin"]).0);
    assert!(!read(&path, &["--product", "Solid"]).0);
    // Without a name the product is still "Solid", as before.
    let mut plain = StepFile::default();
    plain.add("Block", &block(), [0.; 3], [0.; 3]).unwrap();
    let path = dir.join("plain.step");
    fs::write(&path, plain.finish().unwrap()).unwrap();
    assert!(read(&path, &["--name", "Block", "--product", "Solid"]).0);
    fs::remove_dir_all(dir).unwrap();
}
