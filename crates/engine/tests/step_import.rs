use solid_engine::{
    import_step, BoolMode, Engine, FacePick, ImportedBody, MeshEngine, PatternStep, Plane3, Solid,
    StepFile,
};
const INCH: &str = include_str!("step_fixtures/inch-tetrahedron.stp");
const SPHERE: &str = include_str!("step_fixtures/sphere-seam.step");
const CONE: &str = include_str!("step_fixtures/cone-apex.step");

fn sole(text: &str) -> ImportedBody {
    let mut got = import_step(text).unwrap();
    assert!(got.omitted.is_empty(), "{:?}", got.omitted);
    assert_eq!(got.bodies.len(), 1);
    got.bodies.remove(0).1
}
fn error(text: &str) -> String {
    import_step(text)
        .err()
        .expect("invalid source was accepted")
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * b.abs().max(1e-12), "{a} != {b}")
}
fn additional(source: &str, rows: &str) -> String {
    source.replace("ENDSEC;\nEND-ISO", &format!("{rows}\nENDSEC;\nEND-ISO"))
}
fn mm_tetra() -> String {
    INCH.replace("(#321,#301,#302)", "(#300,#301,#302)")
}
#[test]
fn hand_authored_schemas_escaped_name_and_units() {
    let imported = import_step(INCH).unwrap();
    assert_eq!(imported.bodies[0].0, "Gauge 'A' Ø😀");
    for (text, scale) in [
        (INCH.to_owned(), 25.4),
        (mm_tetra(), 1.),
        (mm_tetra().replace(".MILLI.", ".CENTI."), 10.),
        (mm_tetra().replace(".MILLI.", "$"), 1000.),
    ] {
        let b = sole(&text);
        close(b.volume, scale * scale * scale / 6.);
        close(b.area, scale * scale * (3. + 3f64.sqrt()) / 2.);
        assert_eq!(b.faces, 4);
        assert!(
            b.step().contains("AUTOMOTIVE_DESIGN") && b.step().contains("SI_UNIT(.MILLI.,.METRE.)")
        );
    }
    assert!(error(&INCH.replace("25.4),#300", "25.4),#321")).contains("Cyclic"));
    assert!(
        error(&INCH.replace("(#321,#301,#302)", "(#321,#300,#301,#302)"))
            .contains("conflicting length")
    );
    assert!(error(&INCH.replace("CONFIG_CONTROL_DESIGN", "NO_SUCH_SCHEMA")).contains("schema"));
}
#[test]
fn hand_authored_seam_and_cone_vertex_loop_have_their_file_mass() {
    let ball = sole(SPHERE);
    close(ball.volume, 4. * std::f64::consts::PI * 125. / 3.);
    assert_eq!(ball.faces, 1);
    let direct = sole(&SPHERE.replace("#9,#14,.T.", "#9,#13,.T."));
    close(ball.area, direct.area);
    let cone = sole(CONE);
    close(cone.volume, 1000. * std::f64::consts::PI / 3.);
    assert_eq!(cone.faces, 2);
    assert!(cone.step().contains("CONICAL_SURFACE"));
    let degree=additional(&CONE.replace("0.7853981633974483","45.").replace("(#300,#301,#302)","(#300,#352,#302)"),"#351=PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.017453292519943295),#301);\n#352=(CONVERSION_BASED_UNIT('degree',#351) NAMED_UNIT(*) PLANE_ANGLE_UNIT());");
    close(sole(&degree).volume, cone.volume);
    let wrong = CONE.replace("#20=VERTEX_LOOP('',#10)", "#20=VERTEX_LOOP('',#12)");
    assert!(error(&wrong).contains("apex"));
}
#[test]
fn rigid_placement_is_relative_to_mapping_origin_and_each_representation_uses_its_own_units() {
    let map=additional(INCH,r#"
#330=AXIS2_PLACEMENT_3D('',#2,$,$);
#331=REPRESENTATION_MAP(#330,#304);
#332=CARTESIAN_POINT('',(20.,30.,40.));
#333=DIRECTION('',(0.,1.,0.));
#334=DIRECTION('',(-1.,0.,0.));
#335=DIRECTION('',(0.,0.,1.));
#336=CARTESIAN_TRANSFORMATION_OPERATOR_3D('','',#333,#334,#332,1.,#335);
#337=MAPPED_ITEM('',#331,#336);
#338=(GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNIT_ASSIGNED_CONTEXT((#300,#301,#302)) REPRESENTATION_CONTEXT('','3D'));
#339=SHAPE_REPRESENTATION('',(#337),#338);"#).replace("#311,#304","#311,#339");
    let b = sole(&map);
    for (coord, want) in b
        .bounds
        .into_iter()
        .flatten()
        .zip([-5.4, 4.6, 40., 20., 30., 65.4])
    {
        close(coord, want)
    }
    close(b.volume, 25.4f64.powi(3) / 6.);
    let stored = ImportedBody::from_step_source(b.step()).unwrap();
    close(stored.area, b.area);
    close(stored.bounds[0][1], 4.6);
    assert!(error(&map.replace("#332,1.,#335", "#332,2.,#335")).contains("scaled"));
}
#[test]
fn failures_identify_the_solid_and_face_and_keep_a_valid_sibling() {
    let mixed = additional(
        &mm_tetra().replace("(#91),#303", "(#91,#403),#303"),
        r#"
#400=OFFSET_SURFACE('',#58,.5,.F.);
#401=ADVANCED_FACE('',(#54),#400,.T.);
#402=CLOSED_SHELL('',(#401,#69,#79,#89));
#403=MANIFOLD_SOLID_BREP('Housing',#402);"#,
    );
    let good = import_step(&mixed).unwrap();
    assert_eq!(good.bodies.len(), 1);
    assert_eq!(good.omitted.len(), 1);
    let why = &good.omitted[0];
    assert!(
        why.contains("Solid 2 'Housing'")
            && why.contains("face #401")
            && why.contains("OFFSET_SURFACE"),
        "{why}"
    );
    assert!(!good.bodies[0].1.step().contains("Housing"));
    assert!(ImportedBody::from_step_source(&mixed).is_err());
    for (text, reason) in [
        (mm_tetra().replace("#59,#69,#79,#89", "#59,#69,#79"), "edge"),
        (mm_tetra().replace("#69,#79,#89", "#69,#79,#9999"), "#9999"),
        (
            mm_tetra().replace("#58=PLANE('',#57)", "#58=PLANE('',#87)"),
            "off its surface",
        ),
        (
            mm_tetra().replace("#21=VECTOR('',#20,1.)", "#21=VECTOR('',#322,1.)"),
            "#322",
        ),
        (
            mm_tetra().replace("#90=CLOSED_SHELL", "#91=CLOSED_SHELL"),
            "occurs twice",
        ),
        (
            mm_tetra().replace("ENDSEC;\nEND-ISO", "ENDSEC\nEND-ISO"),
            "STEP line",
        ),
    ] {
        let why = error(&text);
        assert!(why.contains(reason), "{why} should contain {reason}")
    }
}
#[test]
fn linear_and_revolution_surfaces_share_the_bounded_cylinder_and_its_bore_axis() {
    let cylinder = include_str!("step_fixtures/cylinder-seam.step");
    for support in [
        "CYLINDRICAL_SURFACE('',#4,2.)",
        "SURFACE_OF_LINEAR_EXTRUSION('',#14,#17)",
        "SURFACE_OF_REVOLUTION('',#18,#19)",
    ] {
        let source = cylinder.replace("CYLINDRICAL_SURFACE('',#4,2.)", support);
        let b = sole(&source);
        assert_eq!(b.faces, 3);
        close(b.volume, 12. * std::f64::consts::PI);
        close(b.area, 20. * std::f64::consts::PI);
        let mesh = MeshEngine::new().build(&Solid::Imported(b)).unwrap();
        assert!(mesh.exact);
        assert!(
            (0..mesh.face_info.len())
                .filter_map(|i| mesh.round_face(i))
                .any(|face| (face.diameter - 4.).abs() < 1e-7),
            "{support}"
        );
    }
}
#[test]
fn curved_supports_accept_rational_and_polynomial_edge_curves_in_both_senses() {
    let curve="B_SPLINE_CURVE_WITH_KNOTS('',2,(#1,#402,#2),.UNSPECIFIED.,.F.,.F.,(3,3),(0.,1.),.UNSPECIFIED.)";
    let rational="(BOUNDED_CURVE() B_SPLINE_CURVE(2,(#1,#402,#2),.UNSPECIFIED.,.F.,.F.) B_SPLINE_CURVE_WITH_KNOTS((3,3),(0.,1.),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((1.,2.,1.)) REPRESENTATION_ITEM(''))";
    for basis in [curve, rational] {
        for reversed in [false, true] {
            let mut text = additional(&mm_tetra(), "#402=CARTESIAN_POINT('',(.3,0.,0.));")
                .replace("LINE('',#1,#21)", basis);
            if reversed {
                text = text
                    .replace("(#1,#402,#2)", "(#2,#402,#1)")
                    .replace("#11,#12,#22,.T.", "#11,#12,#22,.F.")
            }
            close(sole(&text).volume, 1. / 6.);
        }
    }
}
#[test]
fn a_native_generator_and_the_same_import_take_the_same_modeling_tools() {
    let block = Solid::Box {
        size: [30., 18., 24.],
    };
    let mut file = StepFile::default();
    file.add("Stock", &block, [0.; 3], [0.; 3]).unwrap();
    let imported = Solid::Imported(sole(std::str::from_utf8(&file.finish().unwrap()).unwrap()));
    let builders: Vec<Box<dyn Fn(Solid) -> Solid>> = vec![
        Box::new(|s| Solid::Placed {
            solid: s.into(),
            position: [9., -3., 4.],
            rotation: [12., 31., 8.],
        }),
        Box::new(|s| Solid::Fillet {
            solid: s.into(),
            radius: 1.,
            edges: vec![[0., 9., 12.]],
        }),
        Box::new(|s| Solid::Chamfer {
            solid: s.into(),
            size: 1.,
            edges: vec![[0., 9., 12.]],
        }),
        Box::new(|s| Solid::Shell {
            solid: s.into(),
            thickness: 1.,
            open: Some(FacePick {
                point: [0., 9., 0.],
                normal: [0., 1., 0.],
            }),
        }),
        Box::new(|s| Solid::Hole {
            solid: s.into(),
            diameter: 4.,
            depth: Some(5.),
            at: FacePick {
                point: [2., 9., 0.],
                normal: [0., 1., 0.],
            },
        }),
        Box::new(|s| Solid::Pattern {
            solid: s.into(),
            step: PatternStep::Linear([35., 0., 0.]),
            count: 2,
        }),
        Box::new(|s| Solid::Mirror {
            solid: s.into(),
            plane: Plane3::Yz,
            offset: 20.,
            keep: true,
        }),
    ];
    let mut engine = MeshEngine::new();
    let mut check = |a: Solid, b: Solid| {
        let a = engine.build(&a).unwrap();
        let b = engine.build(&b).unwrap();
        assert!(
            a.exact && b.exact,
            "{:?} {:?}",
            a.approximation_reason(),
            b.approximation_reason()
        );
        close(a.volume, b.volume);
        close(a.area, b.area);
        assert_eq!(a.face_info.len(), b.face_info.len());
    };
    for op in builders {
        check(op(block.clone()), op(imported.clone()))
    }
    for mode in [
        BoolMode::Union,
        BoolMode::Difference,
        BoolMode::Intersection,
    ] {
        let op = |s: Solid| Solid::Boolean {
            mode,
            a: s.into(),
            tools: vec![Solid::Placed {
                solid: block.clone().into(),
                position: [10., 0., 0.],
                rotation: [0.; 3],
            }],
        };
        check(op(block.clone()), op(imported.clone()))
    }
}
