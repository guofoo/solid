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
    let single = INCH.replace(
        "(CONVERSION_BASED_UNIT('INCH',#320) LENGTH_UNIT() NAMED_UNIT(#322))",
        "CONVERSION_BASED_UNIT(#322,'inch',#320)",
    );
    close(sole(&single).volume(), 25.4f64.powi(3) / 6.);
    assert_eq!(imported.bodies[0].0, "Gauge 'A' Ø😀");
    for (text, scale) in [
        (INCH.to_owned(), 25.4),
        (mm_tetra(), 1.),
        (mm_tetra().replace(".MILLI.", ".CENTI."), 10.),
        (mm_tetra().replace(".MILLI.", "$"), 1000.),
    ] {
        let b = sole(&text);
        close(b.volume(), scale * scale * scale / 6.);
        close(b.area(), scale * scale * (3. + 3f64.sqrt()) / 2.);
        assert_eq!(b.face_count(), 4);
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
    close(ball.volume(), 4. * std::f64::consts::PI * 125. / 3.);
    assert_eq!(ball.face_count(), 1);
    let direct = sole(&SPHERE.replace("#9,#14,.T.", "#9,#13,.T."));
    close(ball.area(), direct.area());
    let cone = sole(CONE);
    close(cone.volume(), 1000. * std::f64::consts::PI / 3.);
    assert_eq!(cone.face_count(), 2);
    assert!(cone.step().contains("CONICAL_SURFACE"));
    let degree=additional(&CONE.replace("0.7853981633974483","45.").replace("(#300,#301,#302)","(#300,#352,#302)"),"#351=PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.017453292519943295),#301);\n#352=(CONVERSION_BASED_UNIT('degree',#351) NAMED_UNIT(*) PLANE_ANGLE_UNIT());");
    close(sole(&degree).volume(), cone.volume());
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
        .bounds()
        .into_iter()
        .flatten()
        .zip([-5.4, 4.6, 40., 20., 30., 65.4])
    {
        close(coord, want)
    }
    close(b.volume(), 25.4f64.powi(3) / 6.);
    let stored = ImportedBody::from_step_source(b.step()).unwrap();
    close(stored.area(), b.area());
    close(stored.bounds()[0][1], 4.6);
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
        assert_eq!(b.face_count(), 3);
        close(b.volume(), 12. * std::f64::consts::PI);
        close(b.area(), 20. * std::f64::consts::PI);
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
            close(sole(&text).volume(), 1. / 6.);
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
            open: vec![FacePick {
                point: [0., 9., 0.],
                normal: [0., 1., 0.],
            }],
        }),
        Box::new(|s| Solid::Hole {
            solid: s.into(),
            diameter: 4.,
            depth: Some(5.),
            shape: Default::default(),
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
#[test]
fn disconnected_faces_inside_one_shell_and_wrong_periodic_seams_are_refused() {
    let block = Solid::Box { size: [10.; 3] };
    let mut file = StepFile::default();
    file.add("First", &block, [0.; 3], [0.; 3]).unwrap();
    file.add("Second", &block, [20., 0., 0.], [0.; 3]).unwrap();
    let text = String::from_utf8(file.finish().unwrap()).unwrap();
    let shells = text
        .lines()
        .filter(|l| l.contains("=CLOSED_SHELL"))
        .collect::<Vec<_>>();
    let second_faces = shells[1]
        .split_once("'',(")
        .unwrap()
        .1
        .trim_end_matches("));");
    let both = text.replace(
        shells[0],
        &shells[0].replace("));", &format!(",{second_faces}));")),
    );
    let result = import_step(&both).unwrap();
    assert_eq!(result.bodies.len(), 1);
    assert_eq!(result.bodies[0].0, "Second");
    assert!(
        result.omitted[0].contains("disconnected faces"),
        "{:?}",
        result.omitted
    );
    assert!(error(&SPHERE.replace("(0.,0.,-5.)", "(5.,0.,0.)")).contains("seam"));
    assert!(error(&SPHERE.replace("(#36,#37)", "(#36,#999)")).contains("missing entity #999"));

    let mut file = StepFile::default();
    file.add(
        "Ring",
        &Solid::Torus {
            radius: 18.,
            tube: 4.,
        },
        [0.; 3],
        [0.; 3],
    )
    .unwrap();
    let text = String::from_utf8(file.finish().unwrap()).unwrap();
    let curves: Vec<_> = text
        .lines()
        .filter(|line| line.contains("=EDGE_CURVE("))
        .collect();
    assert_eq!(curves.len(), 2);
    // Keep each seam entity and all four edge uses. Point both at the same 3D circle.
    let circle = |line: &str| line.split(',').nth(3).unwrap().to_owned();
    let invalid = text.replace(
        curves[1],
        &curves[1].replace(&circle(curves[1]), &circle(curves[0])),
    );
    let why = error(&invalid);
    assert!(why.contains("torus seams"), "{why}");
}

#[test]
fn hand_authored_rectangular_polynomial_and_rational_surfaces_have_the_same_triangular_trim() {
    let flat = additional(&mm_tetra(), "#402=CARTESIAN_POINT('',(1.,1.,0.));");
    let net = "((#1,#2),(#3,#402))";
    let surface=format!("B_SPLINE_SURFACE_WITH_KNOTS('',1,1,{net},.UNSPECIFIED.,.F.,.F.,.F.,(2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.)");
    let rational=format!("(BOUNDED_SURFACE() B_SPLINE_SURFACE(1,1,{net},.UNSPECIFIED.,.F.,.F.,.F.) B_SPLINE_SURFACE_WITH_KNOTS((2,2),(2,2),(0.,1.),(0.,1.),.UNSPECIFIED.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(((1.,1.),(2.,2.))) REPRESENTATION_ITEM('') SURFACE())");
    for support in [&surface, &rational] {
        let b = sole(&flat.replace("PLANE('',#57)", support));
        close(b.volume(), 1. / 6.);
        close(b.area(), (3. + 3f64.sqrt()) / 2.);
        assert_eq!(b.face_count(), 4);
    }
}

#[test]
fn an_extruded_ellipse_keeps_its_elliptical_boundaries() {
    let cylinder = include_str!("step_fixtures/cylinder-seam.step");
    let source = cylinder
        .replace(
            "CYLINDRICAL_SURFACE('',#4,2.)",
            "SURFACE_OF_LINEAR_EXTRUSION('',#14,#17)",
        )
        .replace("CIRCLE('',#4,2.)", "ELLIPSE('',#4,2.,1.)")
        .replace("CIRCLE('',#7,2.)", "ELLIPSE('',#7,2.,1.)");
    let body = sole(&source);
    close(body.volume(), 6. * std::f64::consts::PI);
    assert!(body.step().contains("ELLIPSE") && body.step().contains("B_SPLINE_SURFACE"));
}

#[test]
fn complex_solid_components_get_their_inherited_shell_and_name() {
    let simple=SPHERE.replace("MANIFOLD_SOLID_BREP('Ball',#21)","(GEOMETRIC_REPRESENTATION_ITEM() MANIFOLD_SOLID_BREP(#21) REPRESENTATION_ITEM('Ball') SOLID_MODEL())");
    let got = import_step(&simple).unwrap();
    assert_eq!(got.bodies[0].0, "Ball");
    close(
        got.bodies[0].1.volume(),
        4. * std::f64::consts::PI * 125. / 3.,
    );
    let faceted = SPHERE.replace("MANIFOLD_SOLID_BREP(", "FACETED_BREP(");
    assert!(error(&faceted).contains("Export this part as an advanced B-rep"));
}
#[test]
fn alternatively_named_products_and_unicode_encodings_survive_reopening() {
    let name = r"Gauge ''A'' \X2\00D8D83DDE00\X0\";
    for encoded in [
        r"Gauge ''A'' \X4\000000D80001F600\X0\",
        r"Gauge ''A'' \PA\\S\X😀",
        "Gauge ''A'' Ø😀",
    ] {
        let src = INCH.replace(name, encoded);
        let got = import_step(&src).unwrap();
        assert_eq!(got.bodies[0].0, "Gauge 'A' Ø😀");
        let stored = import_step(got.bodies[0].1.step()).unwrap();
        assert_eq!(stored.bodies[0].0, got.bodies[0].0);
    }
    let blank = INCH
        .replace(name, "")
        .replace("'Part','Part'", "'017','Housing'")
        .replace(
            "CONFIG_CONTROL_DESIGN",
            "AP203_CONFIGURATION_CONTROLLED_3D_DESIGN_OF_MECHANICAL_PARTS_AND_ASSEMBLIES_MIM_LF",
        );
    assert_eq!(import_step(&blank).unwrap().bodies[0].0, "Housing");
    let linked=additional(&blank.replace("#311,#304","#311,#401"),"#401=SHAPE_REPRESENTATION('',(),#303);\n#402=SHAPE_REPRESENTATION_RELATIONSHIP('','',#401,#304);");
    assert_eq!(import_step(&linked).unwrap().bodies[0].0, "Housing");
}
#[test]
fn a_preferred_pcurve_must_match_the_spatial_edge_in_position_and_sense() {
    for side in ["PCURVE_S1", "PCURVE_S2"] {
        let src = SPHERE.replace("CURVE_3D", side);
        let b = sole(&src);
        close(b.volume(), 4. * std::f64::consts::PI * 125. / 3.);
        let bad = src
            .replace("0.,-1.5707963267948966", "1.5,-1.5707963267948966")
            .replace(
                "6.283185307179586,-1.5707963267948966",
                "1.5,-1.5707963267948966",
            );
        assert!(error(&bad).contains("preferred pcurve"));
        assert!(
            error(&src.replace("#28=DIRECTION('',(0.,1.))", "#28=DIRECTION('',(0.,-1.))"))
                .contains("direction")
        );
    }
}
#[test]
fn a_related_shape_uses_its_rigid_placement_and_a_bad_mapping_spares_an_independent_solid() {
    let source = additional(
        &mm_tetra().replace("#311,#304", "#311,#420"),
        r#"
#410=AXIS2_PLACEMENT_3D('',#1,$,$);
#411=CARTESIAN_POINT('',(5.,6.,7.));
#412=AXIS2_PLACEMENT_3D('',#411,$,$);
#413=ITEM_DEFINED_TRANSFORMATION('','',#410,#412);
#420=SHAPE_REPRESENTATION('',(#412),#303);
#421=(REPRESENTATION_RELATIONSHIP('','',#304,#420) REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#413) SHAPE_REPRESENTATION_RELATIONSHIP());"#,
    );
    let placed = sole(&source);
    for (a, b) in placed
        .bounds()
        .into_iter()
        .flatten()
        .zip([5., 6., 7., 6., 7., 8.])
    {
        close(a, b)
    }
    let mixed=additional(&source.replace("WITH_TRANSFORMATION(#413)","WITH_TRANSFORMATION(#4999)"),
        "#430=MANIFOLD_SOLID_BREP('Independent',#90);\n#431=ADVANCED_BREP_SHAPE_REPRESENTATION('',(#430),#303);");
    let got = import_step(&mixed).unwrap();
    assert_eq!(got.bodies.len(), 1);
    assert_eq!(got.bodies[0].0, "Independent");
    assert_eq!(got.omitted.len(), 1);
    assert!(got.omitted[0].contains("#4999"), "{:?}", got.omitted);
}
#[test]
fn preferred_planar_spline_and_circle_pcurves_match_their_three_dimensional_edges() {
    let tetra = additional(
        &mm_tetra().replace("#11,#12,#22,.T.", "#11,#12,#410,.T."),
        r#"
#400=CARTESIAN_POINT('',(0.,0.));
#401=CARTESIAN_POINT('',(1.,0.));
#402=B_SPLINE_CURVE_WITH_KNOTS('',1,(#400,#401),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.);
#403=(GEOMETRIC_REPRESENTATION_CONTEXT(2) REPRESENTATION_CONTEXT('','2D'));
#404=DEFINITIONAL_REPRESENTATION('',(#402),#403);
#405=PCURVE('',#58,#404);
#410=SURFACE_CURVE('',#22,(#405),.PCURVE_S1.);"#,
    );
    close(sole(&tetra).volume(), 1. / 6.);
    assert!(error(&tetra.replace("(#400,#401)", "(#401,#400)")).contains("direction"));

    let implicit = additional(&tetra, "#411=CARTESIAN_POINT('',(1.,1.,0.));").replace(
        "PLANE('',#57)",
        "QUASI_UNIFORM_SURFACE('',1,1,((#1,#2),(#3,#411)),.UNSPECIFIED.,.F.,.F.,.F.)",
    );
    assert!(error(&implicit).contains("Export explicit knots"));
    close(
        sole(&implicit.replace(".PCURVE_S1.", ".CURVE_3D.")).volume(),
        1. / 6.,
    );

    let cylinder = include_str!("step_fixtures/cylinder-seam.step");
    let disk = additional(
        &cylinder.replace("#13,#13,#9,.T.", "#13,#13,#410,.T."),
        r#"
#400=CARTESIAN_POINT('',(0.,0.));
#401=AXIS2_PLACEMENT_2D('',#400,$);
#402=CIRCLE('',#401,2.);
#403=(GEOMETRIC_REPRESENTATION_CONTEXT(2) REPRESENTATION_CONTEXT('','2D'));
#404=DEFINITIONAL_REPRESENTATION('',(#402),#403);
#405=PCURVE('',#8,#404);
#410=SURFACE_CURVE('',#9,(#405),.PCURVE_S1.);"#,
    );
    close(sole(&disk).volume(), 12. * std::f64::consts::PI);
    assert!(
        error(&disk.replace("CIRCLE('',#401,2.)", "ELLIPSE('',#401,2.,1.)")).contains("disagrees")
    );
}
#[test]
fn a_void_must_be_strictly_inside_its_material_shell() {
    fn void_file(x: f64, complex: bool) -> String {
        let mut file = StepFile::default();
        file.add("Block", &Solid::Box { size: [10.; 3] }, [0.; 3], [0.; 3])
            .unwrap();
        file.add("Void", &Solid::Box { size: [2.; 3] }, [x, 0., 0.], [0.; 3])
            .unwrap();
        let src = String::from_utf8(file.finish().unwrap()).unwrap();
        let roots = src
            .lines()
            .filter(|s| s.contains("=MANIFOLD_SOLID_BREP("))
            .collect::<Vec<_>>();
        let ids = roots
            .iter()
            .map(|s| s.split_once('=').unwrap().0)
            .collect::<Vec<_>>();
        let shells = roots
            .iter()
            .map(|s| s.rsplit_once(',').unwrap().1.trim_end_matches(");"))
            .collect::<Vec<_>>();
        let body = if complex {
            format!("(BREP_WITH_VOIDS(({})) GEOMETRIC_REPRESENTATION_ITEM() MANIFOLD_SOLID_BREP({}) REPRESENTATION_ITEM('Block') SOLID_MODEL())",ids[1],shells[0])
        } else {
            format!("BREP_WITH_VOIDS('Block',{},({}))", shells[0], ids[1])
        };
        let cavity = if complex {
            format!("(CLOSED_SHELL() CONNECTED_FACE_SET(*) GEOMETRIC_REPRESENTATION_ITEM() ORIENTED_CLOSED_SHELL({},.F.) REPRESENTATION_ITEM('') TOPOLOGICAL_REPRESENTATION_ITEM())",shells[1])
        } else {
            format!("ORIENTED_CLOSED_SHELL('',*,{},.F.)", shells[1])
        };
        src.replace(roots[0], &format!("{}={body};", ids[0]))
            .replace(roots[1], &format!("{}={cavity};", ids[1]))
            .replace(&format!("{},{})", ids[0], ids[1]), &format!("{})", ids[0]))
    }
    for complex in [false, true] {
        let b = sole(&void_file(2., complex));
        close(b.volume(), 992.);
        close(b.area(), 624.);
    }
    for pos in [4., 4.5, 8.] {
        let why = error(&void_file(pos, false));
        assert!(why.contains("void"), "{pos}: {why}");
    }
}

#[test]
fn omitted_placement_axes_use_the_step_projected_defaults() {
    // The tilted Z is almost parallel to global X. Projecting global X still
    // gives the authored X direction (5,0,-12)/13, not global Y.
    let source = additional(
        &mm_tetra(),
        r#"
#330=AXIS2_PLACEMENT_3D('',#1,$,$);
#331=REPRESENTATION_MAP(#330,#304);
#332=DIRECTION('',(12.,0.,5.));
#333=DIRECTION('',(0.,1.,0.));
#334=DIRECTION('',(5.,0.,-12.));
#335=CARTESIAN_TRANSFORMATION_OPERATOR_3D('','',$,$,#1,1.,#332);
#336=MAPPED_ITEM('',#331,#335);
#337=SHAPE_REPRESENTATION('',(#336),#303);"#,
    );
    let implied = sole(&source);
    let explicit = sole(&source.replace("'','',$,$,#1", "'','',#334,#333,#1"));
    for (actual, expected) in implied
        .bounds()
        .into_iter()
        .flatten()
        .zip(explicit.bounds().into_iter().flatten())
    {
        assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
    }
    let check = |source: &str, expected: [f64; 6]| {
        for (actual, want) in sole(source).bounds().into_iter().flatten().zip(expected) {
            assert!((actual - want).abs() < 1e-8, "{actual} != {want}");
        }
    };
    check(&source, [0., 0., -12. / 13., 12. / 13., 1., 5. / 13.]);
    // At either pole X really is parallel; STEP uses global Y for its reference.
    check(
        &source.replace("(12.,0.,5.)", "(1.,0.,0.)"),
        [0., 0., 0., 1., 1., 1.],
    );
    check(
        &source.replace("(12.,0.,5.)", "(-1.,0.,0.)"),
        [-1., 0., -1., 0., 1., 0.],
    );
    // Axis 2 selects the sign of the remaining perpendicular after projecting
    // axis 1 against Z. It cannot rotate the frame when axis 1 is absent.
    let tilted_y = source
        .replace("'','',$,$,#1,1.,#332", "'','',$,#333,#1,1.,$")
        .replace(
            "#333=DIRECTION('',(0.,1.,0.))",
            "#333=DIRECTION('',(1.,2.,1.))",
        );
    check(&tilted_y, [0., 0., 0., 1., 1., 1.]);
    assert!(error(&tilted_y.replace("(1.,2.,1.)", "(1.,0.,1.)")).contains("second axis"));
    assert!(error(&tilted_y.replace("(1.,2.,1.)", "(1.,-2.,1.)")).contains("reflects"));
}

#[test]
fn implicit_spline_knots_describe_the_same_analytic_trimmed_body() {
    let base = additional(
        &mm_tetra(),
        r#"
#401=CARTESIAN_POINT('',(0.5,0.,0.));
#402=CARTESIAN_POINT('',(1.,1.,0.));
#403=CARTESIAN_POINT('',(-0.5,0.,0.));
#404=CARTESIAN_POINT('',(1.5,0.,0.));"#,
    );
    for form in ["BEZIER", "QUASI_UNIFORM", "UNIFORM"] {
        let pts = if form == "UNIFORM" {
            "(#403,#401,#404)"
        } else {
            "(#1,#401,#2)"
        };
        for rational in [false, true] {
            let curve = if rational {
                format!("({form}_CURVE() BOUNDED_CURVE() B_SPLINE_CURVE(2,{pts},.UNSPECIFIED.,.F.,.F.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((1.,1.,1.)) REPRESENTATION_ITEM(''))")
            } else {
                format!("{form}_CURVE('',2,{pts},.UNSPECIFIED.,.F.,.F.)")
            };
            let net = "((#1,#2),(#3,#402))";
            let surface = if rational {
                format!("({form}_SURFACE() BOUNDED_SURFACE() B_SPLINE_SURFACE(1,1,{net},.UNSPECIFIED.,.F.,.F.,.F.) GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(((1.,1.),(2.,2.))) REPRESENTATION_ITEM('') SURFACE())")
            } else {
                format!("{form}_SURFACE('',1,1,{net},.UNSPECIFIED.,.F.,.F.,.F.)")
            };
            let source = base
                .replace("LINE('',#1,#21)", &curve)
                .replace("PLANE('',#57)", &surface);
            let body = sole(&source);
            assert_eq!(body.face_count(), 4);
            close(body.volume(), 1. / 6.);
            close(body.area(), (3. + 3f64.sqrt()) / 2.);
            let reopened = ImportedBody::from_step_source(body.step()).unwrap();
            close(reopened.volume(), body.volume());
        }
    }
}

#[test]
fn sheets_and_free_surfaces_are_named_alongside_the_solid() {
    let rows = "#500=OPEN_SHELL('Gasket skin',(#59));\n#501=SHELL_BASED_SURFACE_MODEL('Gasket',(#500));\n#502=PLANE('Datum surface',#57);";
    let text = additional(&mm_tetra().replace("(#91),#303", "(#91,#501,#502),#303"), rows);
    let got = import_step(&text).unwrap();
    assert_eq!(got.bodies.len(), 1);
    for name in ["Gasket", "Datum surface"] {
        assert!(got.omitted.iter().any(|s| s.contains(name)), "{:?}", got.omitted);
    }
    let only_sheet = text.replace("(#91,#501,#502)", "(#501,#502)").replace("MANIFOLD_SOLID_BREP(", "UNUSED(");
    assert!(error(&only_sheet).contains("Gasket"));
    let why = solid_engine::EmbeddedStep::read(&text).unwrap_err();
    assert!(why.contains("Gasket"), "{why}");
}

#[test]
fn a_broken_mapped_item_does_not_remove_its_valid_siblings() {
    for parent in ["#503=SHAPE_REPRESENTATION('Broken group',(#501),#303);", ""] {
        let mut text = additional(&mm_tetra(), &format!(
            "#501=MAPPED_ITEM('Bad placement',#502,#57);\n{parent}"
        ));
        if parent.is_empty() { text = text.replace("(#91),#303", "(#91,#501),#303"); }
        let got = import_step(&text).expect("the independent tetrahedron must survive");
        close(got.bodies[0].1.volume(), 1. / 6.);
        assert_eq!((got.bodies.len(), got.omitted.len()), (1,1));
        let reason = &got.omitted[0];
        assert!(reason.contains("Bad placement") && reason.contains("#502"), "{reason}");
    }
}

#[test]
fn an_excursion_between_samples_cannot_disappear_from_an_edge_description() {
    for (spatial, preference) in [(false,"PCURVE_S1"), (false,"CURVE_3D"), (true,"PCURVE_S1")] {
        let dim = if spatial { ",0." } else { "" };
        let row = |id,x,y| format!("#{id}=CARTESIAN_POINT('',({x},{y}{dim}));");
        let spline = "B_SPLINE_CURVE_WITH_KNOTS('',1,(#420,#421,#422,#423,#424),.UNSPECIFIED.,.F.,.F.,(2,1,1,1,2),(0.,.410,.414,.418,1.),.UNSPECIFIED.)";
        let mut rows = format!("{}\n{}\n{}\n{}\n{}\n", row(420,0.,0.),row(421,0.410,0.),row(422,0.414,0.2),row(423,0.418,0.),row(424,1.,0.));
        rows += "#400=CARTESIAN_POINT('',(0.,0.));\n#401=CARTESIAN_POINT('',(1.,0.));\n";
        let flat = "B_SPLINE_CURVE_WITH_KNOTS('',1,(#400,#401),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.)";
        rows += &format!("#402={};\n#403=(GEOMETRIC_REPRESENTATION_CONTEXT(2) REPRESENTATION_CONTEXT('','2D'));\n#404=DEFINITIONAL_REPRESENTATION('',(#402),#403);\n#405=PCURVE('',#58,#404);\n#410=SURFACE_CURVE('',#22,(#405),.{preference}.);", if spatial { flat } else { spline });
        let mut text = additional(&mm_tetra().replace("#11,#12,#22,.T.", "#11,#12,#410,.T."), &rows);
        if spatial { text = text.replace("LINE('',#1,#21)", spline); }
        let why = error(&text);
        assert!(why.contains("edge #23") && why.contains("pcurve"), "{why}");
        let within = text.replace(",0.2", ",0.0000001");
        close(sole(&within).volume(), 1./6.);
    }
}

#[test]
fn the_conical_rim_and_apex_are_an_unordered_set() {
    let pi = std::f64::consts::PI;
    for ring in ["FACE_BOUND", "FACE_OUTER_BOUND"] {
        for bounds in ["#21,#19", "#19,#21"] {
            for faces in ["#22,#23", "#23,#22"] {
                let text = CONE.replace("#19=FACE_OUTER_BOUND", &format!("#19={ring}"))
                    .replace("#21,#19", bounds)
                    .replace("#22,#23", faces);
                let body = sole(&text);
                close(body.volume(), 1000. * pi / 3.);
                close(body.area(), 100. * pi * (1. + 2f64.sqrt()));
                assert_eq!(body.face_count(), 2);
            }
        }
    }
}

#[test]
fn edge_breaking_recesses_round_trip_with_the_clipped_hole_volume() {
    use solid_engine::HoleShape;
    use std::f64::consts::PI;
    // The portion of a circular cross-section lying inside the edge of the plate.
    let clipped = |r: f64, d: f64| {
        if d >= r { PI*r*r } else { r*r*(PI - (d/r).acos()) + d*(r*r-d*d).sqrt() }
    };
    for d in [1., 3., 6.] {
        for x in [20. - d, d - 20.] {
            for shape in [HoleShape::Counterbore { diameter: 8., depth: 3. },
                          HoleShape::Countersink { diameter: 8., angle: 90. }] {
                let solid = Solid::Hole {
                    solid: Box::new(Solid::Box { size: [40.,8.,40.] }),
                    at: FacePick { point: [x,4.,0.], normal: [0.,1.,0.] },
                    diameter: 4., depth: None, shape,
                };
                let removed = match shape {
                    HoleShape::Counterbore { .. } => 5.*clipped(2.,d) + 3.*clipped(4.,d),
                    _ => {
                        // A 90° countersink increases its radius by 1 mm per mm of depth.
                        let n = 10_000;
                        6.*clipped(2.,d) + (0..n).map(|i|
                            clipped(2. + 2.*(i as f64 + 0.5)/n as f64, d)
                        ).sum::<f64>() * 2. / n as f64
                    }
                };
                let mut file = StepFile::default();
                let (volume, area) = file.add("Edge drill", &solid, [0.;3], [0.;3]).unwrap();
                close(volume, 12800. - removed);
                let body = sole(&String::from_utf8(file.finish().unwrap()).unwrap());
                close(body.volume(), 12800. - removed);
                close(body.area(), area);
            }
        }
    }
}

#[test]
fn an_exponential_map_is_named_and_leaves_the_independent_part() {
    use std::fmt::Write;
    let mut rows = "#500=AXIS2_PLACEMENT_3D('',#1,$,$);\n#501=CARTESIAN_TRANSFORMATION_OPERATOR_3D('','',$,$,#1,1.,$);\n".to_owned();
    let mut rep = 304;
    for level in 0..28 {
        let map = 600 + 4*level;
        writeln!(rows, "#{map}=REPRESENTATION_MAP(#500,#{rep});").unwrap();
        for i in [1,2] { writeln!(rows, "#{}=MAPPED_ITEM('',#{map},#501);",map+i).unwrap(); }
        rep = map + 3;
        writeln!(rows, "#{rep}=SHAPE_REPRESENTATION('',(#{} ,#{}),#303);",map+1,map+2).unwrap();
    }
    rows += "#900=MANIFOLD_SOLID_BREP('Independent',#90);\n#901=SHAPE_REPRESENTATION('',(#900),#303);";
    let got = import_step(&additional(&mm_tetra(), &rows)).unwrap();
    assert_eq!(got.bodies.len(), 1);
    assert_eq!(got.bodies[0].0, "Independent");
    assert_eq!(got.omitted.len(), 1, "{:?}",got.omitted);
    assert!(got.omitted[0].contains("expansion limit"));
}

#[test]
fn a_presentation_representation_and_a_layer_cannot_hide_a_named_sheet() {
    let text = additional(&mm_tetra(), r#"
#510=OPEN_SHELL('Skin',(#59));
#511=SHELL_BASED_SURFACE_MODEL('Gasket',(#510));
#512=STYLED_ITEM('Blue gasket',(),#511);
#513=MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION('Paint',(#512),#303);
#514=PRESENTATION_LAYER_ASSIGNMENT('Seals','',(#511));"#);
    let got = import_step(&text).unwrap();
    assert_eq!(got.bodies.len(), 1);
    for name in ["Gasket","Blue gasket","Seals"] {
        assert!(got.omitted.iter().any(|m| m.contains(name)), "{name}: {:?}", got.omitted);
    }
    assert!(solid_engine::EmbeddedStep::read(&text).unwrap_err().contains("Gasket"));
    assert!(ImportedBody::from_step_source(&text).unwrap_err().contains("Gasket"));
}
