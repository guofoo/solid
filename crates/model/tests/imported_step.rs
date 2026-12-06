use solid_engine::{
    Engine, FacePick, MeshEngine, Outline, Plane, Profile, Segment, Solid, StepFile,
};
use solid_model::{CombineMode, Document, HoleKind, HoleSpec, ItemId, Kind, Metric, PlaneFace, PlaneSupport, ReferencePlane, ShapeKind};

fn stock() -> String {
    exchange(&Solid::Box {
        size: [60., 20., 40.],
    })
}

fn exchange(body: &Solid) -> String {
    let mut file = StepFile::default();
    file.add("Stock", body, [0.; 3], [0.; 3]).unwrap();
    String::from_utf8(file.finish().unwrap()).unwrap()
}

#[test]
fn imported_stock_survives_native_save_and_named_sketch_boss_and_pocket() {
    for (mode, height) in [(CombineMode::Union, 8.), (CombineMode::Cut, -3.)] {
        let (mut doc, omitted) = Document::from_step(&stock()).unwrap();
        assert!(omitted.is_empty() && doc.is_modified());
        let id = doc.items()[0].id;
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&doc.tagged_solid_of(id).unwrap()).unwrap();
        let top = mesh.face_at([12., 10., 0.], [0., 1., 0.]).unwrap();
        let (name, grid, plane) = mesh.sketch_support(top as usize).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let sketch = doc.add_sketch(plane);
        doc.attach_sketch(
            sketch,
            id,
            name,
            grid,
            plane,
            (frame.position, frame.rotation),
        )
        .unwrap();
        doc.sketch_add(
            sketch,
            Outline::Circle {
                center: [0., 0.],
                radius: 3.,
            },
        )
        .unwrap();
        let tool = doc.extrude(sketch, height).unwrap();
        let root = doc.combine_on_face(mode, id, tool).unwrap();
        let text = doc.to_json();
        let rebuilt = Document::from_json(&text).unwrap();
        assert_eq!(doc.items(), rebuilt.items());
        assert!(!rebuilt.is_modified() && rebuilt.unknown_fields().is_none());
        assert_eq!(rebuilt.to_json(), text);
        let mesh = MeshEngine::new()
            .build(&rebuilt.tagged_solid_of(root).unwrap())
            .unwrap();
        let expected = 48000. + std::f64::consts::PI * 9. * height;
        assert!(
            mesh.exact && (mesh.volume - expected).abs() < expected * 1e-6,
            "{:?} {}",
            mesh.approximation_reason(),
            mesh.volume
        );
    }
}

#[test]
fn imported_sources_alone_require_their_file_version_and_reject_damaged_geometry() {
    let (doc, _) = Document::from_step(&stock()).unwrap();
    let saved = doc.to_json();
    assert!(saved.contains("\"version\": 24,") && saved.contains("MANIFOLD_SOLID_BREP"));
    for invalid in [
        saved.replace("\"version\": 24,", "\"version\": 23,"),
        saved.replace("CLOSED_SHELL", "OPEN_SHELL"),
    ] {
        assert!(Document::from_json(&invalid).is_err());
    }
    let mut native = Document::new();
    native.add(ShapeKind::Box);
    assert!(native.to_json().contains("\"version\": 10,"));
}

#[test]
fn identically_named_coincident_solids_keep_distinct_face_owners_after_reopen() {
    let mut file = StepFile::default();
    for _ in 0..2 {
        file.add("Stock", &Solid::Box { size: [20.; 3] }, [0.; 3], [0.; 3])
            .unwrap();
    }
    let source = String::from_utf8(file.finish().unwrap()).unwrap();
    let (doc, omitted) = Document::from_step(&source).unwrap();
    assert!(omitted.is_empty());
    let reopened = Document::from_json(&doc.to_json()).unwrap();
    assert_eq!(doc.items(), reopened.items());
    let named_tops = |d: &Document| {
        let mut engine = MeshEngine::new();
        d.items()
            .iter()
            .map(|item| {
                assert_eq!(item.name, "Stock");
                let mesh = engine.build(&d.tagged_solid_of(item.id).unwrap()).unwrap();
                let face = mesh.face_at([3., 10., 0.], [0., 1., 0.]).unwrap();
                let (name, _, _) = mesh.sketch_support(face as usize).unwrap();
                assert_eq!(name.faces.len(), 1);
                assert_eq!(name.faces[0].item, item.id);
                name.faces
            })
            .collect::<Vec<_>>()
    };
    let tops = named_tops(&doc);
    assert_eq!(tops.len(), 2);
    assert_ne!(tops[0], tops[1]);
    assert_eq!(tops, named_tops(&reopened));
}

#[test]
fn a_separate_boss_keeps_its_imported_support_when_the_hole_misses() {
    let (mut doc, _) = Document::from_step(&stock()).unwrap();
    let imported = doc.items()[0].id;
    assert!(doc.inputs_of(imported).is_empty());
    let top = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
    let hole = doc.hole(imported, 2., None, top).unwrap();
    let mut engine = MeshEngine::new();
    let plate = engine.build(&doc.tagged_solid_of(hole).unwrap()).unwrap();
    let face = plate.face_at([12., 10., 0.], top.normal).unwrap();
    let (name, grid, plane) = plate.sketch_support(face as usize).unwrap();
    let frame = plate.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, hole, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    doc.set_separate_body(sketch, true);
    doc.sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 2. }).unwrap();
    let boss = doc.extrude(sketch, 4.).unwrap();
    let good = engine.build(&doc.tagged_solid_of(boss).unwrap()).unwrap();

    doc.set_hole_pick(hole, FacePick { point: [1000., 10., 0.], ..top });
    let support = doc.build_history(hole, &mut engine, &|| false).unwrap();
    assert!(support.rows[&hole].failure.is_some());
    assert!((support.rows[&hole].mesh.as_ref().unwrap().volume - 48_000.).abs() < 1e-6);
    let result = doc.build_history(boss, &mut engine, &|| false).unwrap();
    assert_eq!(result.omitted, [hole].into());
    assert!(result.failed_items(&doc).next().is_none());
    let rebuilt = result.rows[&boss].mesh.as_ref().unwrap();
    assert!(rebuilt.exact && (rebuilt.volume - 16. * std::f64::consts::PI).abs() < 1e-6);
    assert_eq!(rebuilt.centre, good.centre);
}

#[test]
fn losing_a_mirror_plane_preserves_its_imported_seed_for_the_next_feature() {
    let (mut doc, _) = Document::from_step(&stock()).unwrap();
    let seed = doc.items()[0].id;
    let other = doc.add(ShapeKind::Box);
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&doc.tagged_solid_of(other).unwrap()).unwrap();
    let face = mesh.face_at([20., 0., 0.], [1., 0., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face as usize).unwrap();
    let datum = doc.add_reference_plane(ReferencePlane {
        support: PlaneSupport::Face(PlaneFace { target: other, grid, plane }), offset: 60.,
    }, vec![name]).unwrap();
    let mirror = doc.mirror_on_plane(seed, datum).unwrap();
    let round = doc.fillet(mirror, 1., vec![]).unwrap();
    let mirrored = engine.build(&doc.tagged_solid_of(mirror).unwrap()).unwrap();
    assert!((mirrored.volume - 96_000.).abs() < 1e-6);
    doc.delete_features(&[other]).unwrap();

    let result = doc.build_history(round, &mut engine, &|| false).unwrap();
    assert_eq!(result.omitted, [mirror].into());
    assert!(result.rows[&mirror].reason().unwrap().contains("gone"));
    let recovered = result.rows[&mirror].mesh.as_ref().unwrap();
    assert!(recovered.exact && (recovered.volume - 48_000.).abs() < 1e-6);
    let finished = result.rows[&round].mesh.as_ref().unwrap();
    assert!(result.rows[&round].failure.is_none() && finished.exact && finished.volume < recovered.volume);
}

#[test]
fn a_step_product_name_is_the_default_heading_and_a_native_rename_survives_a_new_feature() {
    let (mut doc, _) = Document::from_step(&stock()).unwrap();
    let stock = doc.roots()[0].id;
    assert_eq!(doc.part_name(stock).as_deref(), Some("Stock"));
    assert!(!doc.to_json().contains("part_name"));
    doc.rename_part(stock, "Fixture");
    let round = doc.fillet(stock, 1., vec![]).unwrap();
    let file = doc.to_json();
    let opened = Document::from_json(&file).unwrap();
    assert!(opened.unknown_fields().is_none());
    assert_eq!(opened.part_name(round).as_deref(), Some("Fixture"));
    assert!(doc.rename_part(round, "Stock"));
    assert!(!doc.to_json().contains("part_name"));
}

fn imported_plate_with_hole(kind: HoleKind, size: &str, depth: Option<f64>) -> (Document, ItemId) {
    let (mut doc, omissions) = Document::from_step(&stock()).unwrap();
    assert!(omissions.is_empty());
    let plate = doc.items()[0].id;
    let at = FacePick {
        point: [0., 10., 0.],
        normal: [0., 1., 0.],
    };
    let mesh = MeshEngine::new()
        .build(&doc.tagged_solid_of(plate).unwrap())
        .unwrap();
    let face = mesh.face_at(at.point, at.normal).unwrap();
    let name = mesh.face_name(face as usize).unwrap().clone();
    assert!(name
        .faces
        .iter()
        .any(|f| f.item == plate && f.role.starts_with("imported face ")));
    let hole = doc.hole(plate, 3., depth, at).unwrap();
    doc.set_pick_names(hole, vec![Some(name)]);
    let legacy = doc.to_json();
    assert!(legacy.contains("\"version\": 24,"));
    assert_eq!(Document::from_json(&legacy).unwrap().items(), doc.items());

    let (spec, diameter) = HoleSpec::preset(kind, Metric::named(size).unwrap());
    assert!(doc.set_hole_spec(hole, spec, diameter, depth));
    (doc, hole)
}

#[test]
fn m8_counterbore_floor_on_imported_stock_retains_its_name_and_sketch_plane_after_reopen() {
    let (mut doc, hole) = imported_plate_with_hole(HoleKind::Counterbore, "M8", None);
    let mesh = MeshEngine::new()
        .build(&doc.tagged_solid_of(hole).unwrap())
        .unwrap();
    let floor = mesh.face_at([6., 1.4, 0.], [0., 1., 0.]).unwrap();
    let (name, grid, plane) = mesh.sketch_support(floor as usize).unwrap();
    assert!(name
        .faces
        .iter()
        .any(|f| f.item == hole && f.role == "counterbore floor"));
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(
        sketch,
        hole,
        name.clone(),
        grid,
        plane,
        (frame.position, frame.rotation),
    )
    .unwrap();
    let mut reopened = Document::from_json(&doc.to_json()).unwrap();
    assert_eq!(reopened.items(), doc.items());
    assert_eq!(reopened.unknown_fields(), None);
    let saved_name = reopened.item(sketch).unwrap().pick_names[0]
        .as_ref()
        .unwrap()
        .clone();
    assert_eq!(name, saved_name);
    for (size, pilot, seat, depth) in [("M8", 4.5_f64, 7.5_f64, 8.6), ("M10", 5.5, 9., 10.8)] {
        let (spec, diameter) =
            HoleSpec::preset(HoleKind::Counterbore, Metric::named(size).unwrap());
        reopened.set_hole_spec(hole, spec, diameter, None);
        let mesh = MeshEngine::new()
            .build(&reopened.tagged_solid_of(hole).unwrap())
            .unwrap();
        let expected = 48000.
            - std::f64::consts::PI * (20. * pilot.powi(2) + depth * (seat.powi(2) - pilot.powi(2)));
        assert!(
            mesh.exact && (mesh.volume - expected).abs() < 0.0005,
            "{size}: {}",
            mesh.volume
        );
        let frame = mesh
            .resolve_sketch_plane(&saved_name, &grid, plane)
            .unwrap();
        assert!((frame.position[1] - (10. - depth)).abs() < 1e-6);
    }
}

#[test]
fn imported_stock_and_m3_tapped_hole_round_trip_together_at_version_25() {
    let (doc, hole) = imported_plate_with_hole(HoleKind::Tapped, "M3", Some(8.));
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 25,"));
    assert!(bytes.contains("MANIFOLD_SOLID_BREP"));
    assert!(Document::from_json(&bytes.replace("\"version\": 25,", "\"version\": 24,")).is_err());
    let reopened = Document::from_json(&bytes).unwrap();
    assert_eq!(reopened.items(), doc.items());
    assert_eq!(reopened.unknown_fields(), None);
    assert_eq!(reopened.to_json(), bytes);
    let with_note = bytes.replace(
        "\"size\": \"M3\"",
        "\"size\": \"M3\", \"thread_note\": \"gauge\"",
    );
    let opened = Document::from_json(&with_note).unwrap();
    assert_eq!(
        opened.unknown_fields(),
        Some("1 unrecognised field (thread_note). Save will not keep it")
    );
    // Version 43 was trim2's own while it was developed apart, and no released build wrote it.
    let reserved = bytes.replace("\"version\": 25,", "\"version\": 43,");
    assert!(Document::from_json(&reserved).err().unwrap().contains("does not read file version 43"));
    let newer = bytes.replace("\"version\": 25,", "\"version\": 46,");
    let refusal = Document::from_json(&newer)
        .err()
        .expect("version 46 must be refused");
    assert!(refusal.contains("file version 46") && refusal.contains("reads up to version 45"));
    let Kind::Hole { spec, diameter, .. } = reopened.item(hole).unwrap().kind else {
        panic!("missing hole")
    };
    assert_eq!(spec.description(diameter), "M3 tapped");
    let mesh = MeshEngine::new()
        .build(&reopened.tagged_solid_of(hole).unwrap())
        .unwrap();
    let expected = 48000. - std::f64::consts::PI * 1.25_f64.powi(2) * 8.;
    assert!(mesh.exact && (mesh.volume - expected).abs() < 0.0005);
}

#[test]
fn one_line_rib_closes_against_imported_bracket_faces_and_rebuilds_after_reopen() {
    let outline = Outline::Path {
        start: [0., 0.],
        segments: [[60., 0.], [60., 6.], [6., 6.], [6., 60.], [0., 60.]]
            .map(|to| Segment::Line { to })
            .to_vec(),
    };
    let native = Solid::Extrude {
        profile: Profile {
            outlines: vec![outline],
        },
        plane: Plane::Xy,
        height: 80.,
        both: true,
    };
    let (mut doc, omissions) = Document::from_step(&exchange(&native)).unwrap();
    assert!(omissions.is_empty());
    let source = doc.items()[0].id;
    let sketch = doc.add_sketch(Plane::Xy);
    doc.sketch_add_path(sketch, [6., 36.], &[Segment::Line { to: [36., 6.] }], &[])
        .unwrap();
    let rib = doc
        .commit_built_section(
            doc.revision(),
            &Kind::Rib {
                source,
                sketch,
                thickness: 6.,
                flipped: false,
            },
        )
        .unwrap();
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 25,"));
    assert!(Document::from_json(&bytes.replace("\"version\": 25,", "\"version\": 24,")).is_err());
    let reopened = Document::from_json(&bytes).unwrap();
    assert_eq!(reopened.items(), doc.items());
    assert_eq!(reopened.unknown_fields(), None);
    for d in [&doc, &reopened] {
        let mesh = MeshEngine::new()
            .build(&d.tagged_solid_of(rib).unwrap())
            .unwrap();
        let expected = 684. * 80. + 30. * 30. * 6. / 2.;
        assert!(
            mesh.exact && (mesh.volume - expected).abs() < 0.0005,
            "{} {:?}",
            mesh.volume,
            mesh.approximation_reason()
        );
        assert!(mesh.face_at([15., 15., 3.], [0., 0., 1.]).is_some());
    }
}

#[test]
fn a_named_part_with_a_tapped_hole_keeps_the_seat_and_heading_at_version_27() {
    let (mut doc, hole) = imported_plate_with_hole(HoleKind::Tapped, "M3", Some(8.));
    assert!(doc.rename_part(hole, "Mount"));
    let bytes = doc.to_json();
    assert!(bytes.contains("\"version\": 27,"));
    let opened = Document::from_json(&bytes).unwrap();
    assert_eq!(opened.part_name(hole).as_deref(), Some("Mount"));
    assert_eq!(opened.item(hole), doc.item(hole));
    assert_eq!(opened.unknown_fields(), None);
    assert_eq!(opened.to_json(), bytes);
}

#[test]
fn reopening_a_native_import_leaves_geometry_for_the_build_worker() {
    let (original, _) = Document::from_step(&stock()).unwrap();
    let saved = original.to_json();
    let read = Document::from_json(&saved).unwrap();
    let id = read.items()[0].id;
    assert_eq!(read.items(), original.items());
    assert_eq!(read.to_json(), saved);
    assert_eq!(read.volume_of(id), None, "Open already measured the STEP body");
    let mesh = MeshEngine::new().build(&read.tagged_solid_of(id).unwrap()).unwrap();
    assert!(mesh.exact && (mesh.volume - 48000.).abs() < 1e-6);
    assert_eq!(read.to_json(), saved);
}

#[test]
fn a_native_edit_keeps_the_embedded_step_source_verbatim() {
    let (doc, _) = Document::from_step(&stock()).unwrap();
    let saved = doc.to_json().replace("DATA;", "DATA; /* authored spacing and note */ ");
    let mixed = saved.replace("ENDSEC;\\nEND-ISO", "#90000=OPEN_SHELL('Gasket',());\\nENDSEC;\\nEND-ISO");
    let reason = Document::from_json(&mixed).err().expect("sheet was silently accepted");
    assert!(reason.contains("Gasket"), "{reason}");
    let mut opened = Document::from_json(&saved).unwrap();
    opened.add(ShapeKind::Box);
    let Kind::Imported(source) = &opened.items()[0].kind else { panic!() };
    let original = source.step().to_owned();
    let reopened = Document::from_json(&opened.to_json()).unwrap();
    let Kind::Imported(source) = &reopened.items()[0].kind else { panic!() };
    assert!(original.contains("authored spacing"));
    assert_eq!(source.step(), original);
}

fn mapped_gauges(count: usize) -> String {
    use std::fmt::Write;
    let base = include_str!("../../engine/tests/step_fixtures/inch-tetrahedron.stp")
        .replace("(#321,#301,#302)", "(#300,#301,#302)");
    let mut rows = String::from("#330=AXIS2_PLACEMENT_3D('',#1,$,$);\n#331=REPRESENTATION_MAP(#330,#304);\n");
    let mut items = Vec::new();
    for i in 0..count {
        let p = 1000 + 3 * i;
        writeln!(rows, "#{p}=CARTESIAN_POINT('',({}.,0.,0.));", 2*i).unwrap();
        writeln!(rows, "#{}=CARTESIAN_TRANSFORMATION_OPERATOR_3D('','',$,$,#{p},1.,$);", p+1).unwrap();
        writeln!(rows, "#{}=MAPPED_ITEM('',#331,#{});", p+2, p+1).unwrap();
        items.push(format!("#{}", p+2));
    }
    writeln!(rows, "#332=SHAPE_REPRESENTATION('',({}),#303);",items.join(",")).unwrap();
    base.replace("ENDSEC;\nEND-ISO", &format!("{rows}ENDSEC;\nEND-ISO"))
}

#[test]
fn mapped_occurrences_share_their_source_and_keep_their_individual_placements() {
    let count = 16;
    check_mapped_gauges(count);
}

#[test]
#[ignore = "5,000-placement process memory and timing measurement"]
fn five_thousand_mapped_gauges() {
    check_mapped_gauges(5000);
}

fn check_mapped_gauges(count: usize) {
    let text = mapped_gauges(count);
    let start = std::time::Instant::now();
    let (doc, omitted) = Document::from_step(&text).unwrap();
    eprintln!("{} input bytes, {} bodies in {:.3} seconds", text.len(), doc.items().len(), start.elapsed().as_secs_f64());
    assert!(omitted.is_empty(), "{omitted:?}");
    assert_eq!(doc.items().len(), count);
    let mut definitions = std::collections::HashSet::new();
    for item in doc.items() {
        let Kind::Imported(body) = &item.kind else { panic!("lost imported body") };
        definitions.insert(body.step().as_ptr());
        assert!((body.known_volume().unwrap() - 1./6.).abs() < 1e-7);
    }
    assert_eq!(definitions.len(), 1, "one STEP definition is resident once per placement");
    for (i, item) in doc.items().iter().enumerate() {
        assert_eq!(item.position, [2.*i as f64,0.,0.]);
    }
}

#[test]
fn coincident_and_rotated_maps_share_geometry_and_keep_their_pose_after_save() {
    let text = mapped_gauges(3)
        .replace("(2.,0.,0.)", "(0.,0.,0.)")
        .replace("3D('','',$,$,#1006,1.,$)", "3D('','',#24,$,#1006,1.,#28)");
    let (doc, notes) = Document::from_step(&text).unwrap();
    assert!(notes.is_empty());
    let pointers: std::collections::HashSet<_> = doc.items().iter().filter_map(|item| {
        if let Kind::Imported(body) = &item.kind { Some(body.step().as_ptr()) } else { None }
    }).collect();
    assert_eq!(pointers.len(), 1, "a rotated occurrence duplicated the definition");
    let restored = Document::from_json(&doc.to_json()).unwrap();
    for (i,item) in restored.items().iter().enumerate() {
        let mut output = StepFile::default();
        output.add("Gauge", &restored.solid_of(item.id).unwrap(), item.position, item.rotation).unwrap();
        let text = String::from_utf8(output.finish().unwrap()).unwrap();
        let b = solid_engine::ImportedBody::from_step_source(&text).unwrap();
        let expected = if i == 2 { [[3.,0.,0.],[4.,1.,1.]] } else { [[0.;3],[1.;3]] };
        for (v, target) in b.bounds().into_iter().flatten().zip(expected.into_iter().flatten()) {
            assert!((v-target).abs() < 1e-7, "{i}: {v} != {target}");
        }
    }
}

#[test]
fn an_auxiliary_trim_without_an_authored_chart_is_named_on_import() {
    let base = include_str!("../../engine/tests/step_fixtures/inch-tetrahedron.stp");
    let text = base.replace("(#321,#301,#302)", "(#300,#301,#302)")
        .replace("#11,#12,#22,.T.", "#11,#12,#410,.T.")
        .replace("PLANE('',#57)", "QUASI_UNIFORM_SURFACE('',1,1,((#1,#2),(#3,#411)),.UNSPECIFIED.,.F.,.F.,.F.)")
        .replace("ENDSEC;\nEND-ISO", r#"
#400=CARTESIAN_POINT('',(0.,0.));
#401=CARTESIAN_POINT('',(1.,0.));
#402=B_SPLINE_CURVE_WITH_KNOTS('',1,(#400,#401),.UNSPECIFIED.,.F.,.F.,(2,2),(0.,1.),.UNSPECIFIED.);
#403=(GEOMETRIC_REPRESENTATION_CONTEXT(2) REPRESENTATION_CONTEXT('','2D'));
#404=DEFINITIONAL_REPRESENTATION('',(#402),#403);
#405=PCURVE('',#58,#404);
#410=SURFACE_CURVE('',#22,(#405),.CURVE_3D.);
#411=CARTESIAN_POINT('',(1.,1.,0.));
ENDSEC;
END-ISO"#);
    let (doc, notes) = Document::from_step(&text).unwrap();
    assert_eq!(doc.items().len(), 1);
    assert!(notes.iter().any(|s| s.contains("edge #23") && s.contains("pcurve #405")
        && s.contains("explicit knots")), "{notes:?}");
}
