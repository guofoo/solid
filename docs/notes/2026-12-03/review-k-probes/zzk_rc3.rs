//! Review K, revcut2 round 2: the rule that chooses the part, one step to the side.
use solid_engine::{Engine, MeshEngine, Outline, Plane};
use solid_model::{Document, ExtrusionEnd, ItemId, PlaneSupport, ReferencePlane, RevolveAxis, Shape, ShapeKind};

fn boxed(d: &mut Document, at: [f64; 3]) -> ItemId {
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: 20., height: 10., depth: 10. });
    d.set_position(b, at);
    b
}
fn parts(d: &Document) -> String {
    let mut e = MeshEngine::new();
    d.roots().into_iter().filter(|i| i.is_body()).map(|i| {
        let m = e.build(&d.solid_of(i.id).unwrap()).unwrap();
        format!("{}={:.4}{}", d.part_name(i.id).unwrap_or(i.name.clone()), m.volume, if m.exact { "" } else { "~" })
    }).collect::<Vec<_>>().join(" ")
}
fn cut(label: &str, d: &mut Document, s: ItemId, command: &str, turn: Option<(RevolveAxis, f64)>) -> Option<ItemId> {
    let draft = d.draft_cut(command, &[s], None);
    let draft = match (draft, turn) { (Ok(x), Some((a, t))) => x.with_turn(a, t), (x, _) => x };
    let draft = match draft { Ok(x) => x, Err(e) => { println!("RC3 {label} [{command}]: REFUSED {e} | {}", parts(d)); return None } };
    let edit = match draft.build(&mut MeshEngine::new(), &|| false) { Ok(x) => x, Err(e) => { println!("RC3 {label} [{command}]: REFUSED {} | {}", e.message, parts(d)); return None } };
    match d.commit_extrusion(edit) {
        Ok((c, _)) => {
            let into = d.inputs_of(c).first().and_then(|i| d.part_name(i.id).or(Some(i.name.clone())));
            println!("RC3 {label} [{command}]: cut {into:?} | {}", parts(d));
            Some(c)
        }
        Err(e) => { println!("RC3 {label} [{command}]: commit refused {e}"); None }
    }
}
fn rect(d: &mut Document, s: ItemId, c: [f64; 2], size: [f64; 2]) { d.try_sketch_add(s, Outline::Rect { center: c, size }).unwrap(); }

#[test]
fn zzk_rc3_rule_to_the_side() {
    for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
        // C1: meets A (x 4..10), touches B's face at x = 20. Hand: A loses 6*4*5 = 120.
        let mut d = Document::new(); boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [30., 0., 0.]);
        let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [12., 0.], [16., 4.]);
        cut("C1 meets A, touches B", &mut d, s, command, turn);
        // C1b: exactly between the faces x = 10 and x = 20; meets neither.
        let mut d = Document::new(); boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [30., 0., 0.]);
        let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [15., 0.], [10., 4.]);
        cut("C1b touches both, meets neither", &mut d, s, command, turn);
        // C2: a sliver of A (x 9.9..10) and B squarely (20..30). Hand: A 2, B 200.
        let mut d = Document::new(); boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [30., 0., 0.]);
        let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [19.95, 0.], [20.1, 4.]);
        cut("C2 sliver of A, B squarely", &mut d, s, command, turn);
    }
    // C4: profile over A, B behind it at z -35..-25; then Through All.
    for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
        let mut d = Document::new(); boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [0., 0., -30.]);
        let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [3., 0.], [4., 4.]);
        if let Some(c) = cut("C4 over A, B behind", &mut d, s, command, turn) {
            if turn.is_none() {
                println!("RC3   settings {:?}", d.extrusion_settings(c).map(|x| (x.end, x.height)));
                let r = d.set_extrusion_end(c, ExtrusionEnd::ThroughAll, None);
                println!("RC3 C4 then Through All {r:?}: {}  (hand: A 2000-160=1840; B 2000, or 1840 if every body it passes is cut)", parts(&d));
            }
        }
    }
    // C4b and C6: a sketch on a reference plane between two parts.
    for (label, bz, off) in [("C4b plane at z -15, A -5..5, B -35..-25", -30., -15.), ("C6 plane at z -8, A -5..5, B -25..-15", -20., -8.)] {
        for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
            let mut d = Document::new(); boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [0., 0., bz]);
            let p = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xy), offset: off }, vec![]).unwrap();
            let s = d.add_sketch_on_plane(p).unwrap(); rect(&mut d, s, [3., 0.], [4., 4.]);
            println!("RC3   {label}: sketch_stock {:?}", d.sketch_stock(s));
            cut(label, &mut d, s, command, turn);
        }
    }
    // C5: a Revolve Cut whose swept ring meets a part its flat profile does not.
    let mut d = Document::new(); boxed(&mut d, [0., 0., -32.]);
    let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [32., 0.], [4., 4.]);
    cut("C5 ring meets B only (B at z -32)", &mut d, s, "Revolve Cut", Some((RevolveAxis::Vertical, 360.)));
    let mut d = Document::new(); boxed(&mut d, [32., 0., 0.]); boxed(&mut d, [0., 0., -32.]);
    let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [32., 0.], [4., 4.]);
    cut("C5b profile over A, ring also meets B", &mut d, s, "Revolve Cut", Some((RevolveAxis::Vertical, 360.)));
    let mut d = Document::new(); boxed(&mut d, [32., 0., 0.]); boxed(&mut d, [0., 0., -32.]);
    let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [32., 0.], [4., 4.]);
    cut("C5c same, Extrude Cut", &mut d, s, "Extrude Cut", None);
}

#[test]
fn zzk_rc3_face_of_a_over_b() {
    // C3: a sketch on A's top face (y = 5) whose profile reaches over B (x 20..40).
    for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
        for centre in [[15., 0.], [-15., 0.], [0., 15.], [0., -15.]] {
            let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [30., 0., 0.]);
            let mut engine = MeshEngine::new();
            let mesh = engine.build(&d.tagged_solid_of(a).unwrap()).unwrap();
            let i = mesh.face_at([0., 5., 0.], [0., 1., 0.]).unwrap() as usize;
            let (name, grid, plane) = mesh.sketch_support(i).unwrap();
            let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let s = d.add_sketch(plane);
            d.attach_sketch(s, a, name, grid, plane, (frame.position, frame.rotation)).unwrap();
            let size = if centre[0] != 0. { [30., 4.] } else { [4., 30.] };
            rect(&mut d, s, centre, size);
            cut(&format!("C3 on A's top face, rect at {centre:?} {size:?} (hand: A loses 400; B 400 if cut)"), &mut d, s, command, turn);
        }
    }
}

#[test]
fn zzk_rc3_axis_cases() {
    use solid_engine::Segment;
    // A loose line drawn as an ordinary (solid) line beside a closed profile, and the same as construction.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    rect(&mut d, s, [20., 5.], [10., 10.]);
    d.sketch_add_path(s, [0., -20.], &[Segment::Line { to: [0., 40.] }], &[]).unwrap();
    let text = d.to_json();
    println!("RC3 axis: drawn loose line: centrelines {:?} names {:?}", d.revolve_centrelines(s), d.revolve_centrelines(s).iter().map(|c| d.sketch_curve_name(s, *c)).collect::<Vec<_>>());
    let i = text.rfind(", \"drawing\": true").unwrap();
    let cons = format!("{}{}", &text[..i], &text[i + ", \"drawing\": true".len()..]);
    let c = Document::from_json(&cons).unwrap();
    println!("RC3 axis: the same line as construction: centrelines {:?} names {:?}", c.revolve_centrelines(s), c.revolve_centrelines(s).iter().map(|k| c.sketch_curve_name(s, *k)).collect::<Vec<_>>());
    // Revolve Cut on a part with only the drawn loose line: which axis does the draft take with no axis chosen?
    let mut d = Document::from_json(&text).unwrap();
    let b = boxed(&mut d, [20., 5., 0.]);
    let _ = b;
    println!("RC3 axis: Revolve's default for the drawn loose line: {:?}", d.revolve_centrelines(s).first().map(|&k| d.revolve_axis_name(s, RevolveAxis::Line(k))));
    // A line drawn collinear with a projection of a part edge.
    let mut d = Document::new();
    let a = boxed(&mut d, [0., 0., 0.]);
    let s = d.add_sketch(Plane::Xy);
    rect(&mut d, s, [20., 0.], [6., 4.]);
    let m: std::sync::Arc<solid_engine::Mesh> = MeshEngine::new().build(&d.sketch_plane_query(s).unwrap()).unwrap();
    let e = m.sketch_edges.iter().find(|e| e.unique && e.source == Some(a) && matches!(e.curve, Some(solid_engine::ProjectedCurve::Line { a, b }) if (a[0] - 10.).abs() < 1e-6 && (b[0] - 10.).abs() < 1e-6)).cloned();
    if let Some(e) = e {
        let r = d.edit_on_part(s, None, |d| d.convert_edges(s, std::slice::from_ref(&e), true));
        println!("RC3 axis: projection {r:?}; centrelines now {:?}", d.revolve_centrelines(s));
        d.sketch_add_path(s, [10., -5.], &[Segment::Line { to: [10., 5.] }], &[]).unwrap();
        println!("RC3 axis: drawn line collinear with the projection: centrelines {:?} names {:?}", d.revolve_centrelines(s), d.revolve_centrelines(s).iter().map(|c| d.sketch_curve_name(s, *c)).collect::<Vec<_>>());
    } else { println!("RC3 axis: no projection of x = 10 offered"); }
}

fn saved_ids(doc: &Document, sketch: ItemId) -> String {
    let text = doc.to_json();
    let name = &doc.item(sketch).unwrap().name;
    let at = text.find(&format!(r#""name": "{name}""#)).unwrap();
    let ids = &text[at..][text[at..].find(r#""next_ids": "#).unwrap()..];
    ids[..ids.find(']').unwrap() + 1].to_owned()
}
fn edit_then_delete_undo(label: &str, doc: &mut Document, sketch: ItemId, feature: Option<ItemId>) {
    use solid_model::{LooseCurve, SketchPoint};
    let p = doc.sketch_add_point(sketch, [40., 40.], &[]);
    let l = doc.sketch_add_curve(sketch, LooseCurve::Line { a: SketchPoint::At([40., 30.]), b: SketchPoint::At([44., 30.]) });
    let k = l.as_ref().ok().map(|&line| doc.sketch_constrain(sketch, solid_engine::Constraint::Length(line, 4.)));
    let ids = saved_ids(doc, sketch);
    let before = doc.to_json();
    let del = feature.map(|f| doc.delete_rows(&[f], &Default::default()).map(|_| ()).and_then(|_| if doc.undo() { Ok(()) } else { Err("no undo".into()) }));
    let same = doc.to_json() == before;
    let opened = Document::from_json(&before).map(|o| (o.to_json() == before, saved_ids(&o, sketch) == ids));
    println!("RC3 ids {label}: point {:?} line {:?} dim {:?}; delete+undo {:?} same bytes {same}; ids {ids} kept {}; reopened (same, ids) {:?}",
        p.map(|_| ()), l.map(|_| ()), k.map(|r| r.map(|_| ())), del, saved_ids(doc, sketch) == ids, opened);
}

#[test]
fn zzk_rc3_edit_after_commands_that_do_not_stage() {
    use solid_engine::Segment;
    // Sketch Mirror: a rectangle mirrored about a drawn centreline.
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    rect(&mut d, s, [10., 0.], [4., 4.]);
    d.sketch_add_path(s, [0., -20.], &[Segment::Line { to: [0., 20.] }], &[]).unwrap();
    let curves: Vec<_> = d.sketch_geometry(s).unwrap().curves.iter().map(|c| c.0).collect();
    let axis = *curves.last().unwrap();
    let r = d.sketch_mirror(s, &curves[..4], axis);
    println!("RC3 Sketch Mirror {:?}", r.as_ref().map(|v| v.len()));
    edit_then_delete_undo("after Sketch Mirror", &mut d, s, None);
    // Loft between two circles on offset planes.
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s1, Outline::Circle { center: [0., 0.], radius: 10. }).unwrap();
    let p = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xy), offset: 30. }, vec![]).unwrap();
    let s2 = d.add_sketch_on_plane(p).unwrap();
    d.try_sketch_add(s2, Outline::Circle { center: [0., 0.], radius: 5. }).unwrap();
    match d.loft(&[s1, s2]) {
        Ok(f) => { println!("RC3 Loft ok"); edit_then_delete_undo("after Loft (first section)", &mut d, s1, Some(f)); edit_then_delete_undo("after Loft (second section)", &mut d, s2, Some(f)); }
        Err(e) => println!("RC3 Loft refused {e}"),
    }
    // Sweep: a circle on Front along a line drawn on Right.
    let mut d = Document::new();
    let prof = d.add_sketch(Plane::Xy);
    d.try_sketch_add(prof, Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
    let path = d.add_sketch(Plane::Yz);
    d.sketch_add_path(path, [0., 0.], &[Segment::Line { to: [-40., 0.] }], &[]).unwrap();
    match d.sweep(prof, path) {
        Ok(f) => { println!("RC3 Sweep ok"); edit_then_delete_undo("after Sweep (profile)", &mut d, prof, Some(f)); edit_then_delete_undo("after Sweep (path)", &mut d, path, Some(f)); }
        Err(e) => {
            let mut d2 = Document::new();
            let prof = d2.add_sketch(Plane::Xy);
            d2.try_sketch_add(prof, Outline::Circle { center: [0., 0.], radius: 3. }).unwrap();
            let path = d2.add_sketch(Plane::Yz);
            d2.sketch_add_path(path, [0., 0.], &[Segment::Line { to: [40., 0.] }], &[]).unwrap();
            match d2.sweep(prof, path) { Ok(f) => { println!("RC3 Sweep ok (other way)"); edit_then_delete_undo("after Sweep (profile)", &mut d2, prof, Some(f)); edit_then_delete_undo("after Sweep (path)", &mut d2, path, Some(f)); } Err(e2) => println!("RC3 Sweep refused {e} / {e2}") }
        }
    }
    // Revolve about a drawn centreline (the author's test covers the sketch's own axes).
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    rect(&mut d, s, [10., 0.], [4., 4.]);
    d.sketch_add_path(s, [0., -20.], &[Segment::Line { to: [0., 20.] }], &[]).unwrap();
    let axis = *d.revolve_centrelines(s).first().unwrap();
    match d.revolve_on(s, RevolveAxis::Line(axis), 360.) { Ok(f) => edit_then_delete_undo("after Revolve about Line 5", &mut d, s, Some(f)), Err(e) => println!("RC3 Revolve refused {e}") }
}

fn on_face(d: &mut Document, target: ItemId, at: [f64; 3], normal: [f64; 3]) -> Option<ItemId> {
    let mut engine = MeshEngine::new();
    let mesh = engine.build(&d.tagged_solid_of(target)?).ok()?;
    let i = mesh.face_at(at, normal)? as usize;
    let (name, grid, plane) = mesh.sketch_support(i)?;
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).ok()?;
    let s = d.add_sketch(plane);
    d.attach_sketch(s, target, name, grid, plane, (frame.position, frame.rotation)).ok()?;
    Some(s)
}

#[test]
fn zzk_rc3_copies_and_rollback() {
    use solid_model::{Axis, PatternKind};
    for (command, turn) in [("Extrude Cut", None), ("Revolve Cut", Some((RevolveAxis::Vertical, 90.)))] {
        // A pattern of A (copy at x = 40) and a separate B at x = 70; a sketch on the copy's top face.
        let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [70., 0., 0.]);
        let p = d.pattern(a, PatternKind::Linear { axis: Axis::X, spacing: 40., count: 2 }).unwrap();
        match on_face(&mut d, p, [40., 5., 0.], [0., 1., 0.]) {
            Some(s) => { println!("RC3   copy-face sketch_stock {:?} (pattern {p})", d.sketch_stock(s)); rect(&mut d, s, [2., 2.], [4., 4.]); cut("pattern copy's face, 4x4 (hand: pattern 4000 - 160 = 3840)", &mut d, s, command, turn); }
            None => println!("RC3 no face on the pattern's copy at x = 40"),
        }
        // A Mirror of A about a plane at x = 30 (copy at x = 60) and B at x = 100.
        let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [100., 0., 0.]);
        let plane = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Yz), offset: 30. }, vec![]).unwrap();
        match d.mirror_on_plane(a, plane) {
            Some(m) => match on_face(&mut d, m, [60., 5., 0.], [0., 1., 0.]) {
                Some(s) => { println!("RC3   mirror-face sketch_stock {:?} (mirror {m})", d.sketch_stock(s)); rect(&mut d, s, [2., 2.], [4., 4.]); cut("Mirror copy's face, 4x4 (hand: mirror 4000 - 160 = 3840)", &mut d, s, command, turn); }
                None => println!("RC3 no face on the Mirror's copy at x = 60 | {}", parts(&d)),
            },
            None => println!("RC3 mirror_on_plane refused"),
        }
        // Rolled back to A while the profile lies over B (as the window passes rolled_stock).
        let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [100., 0., 0.]);
        let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [100., 0.], [4., 4.]);
        let draft = d.draft_cut(command, &[s], Some(a));
        let draft = match (draft, turn) { (Ok(x), Some((ax, t))) => x.with_turn(ax, t), (x, _) => x };
        match draft.map_err(|e| e).and_then(|x| x.build(&mut MeshEngine::new(), &|| false).map_err(|e| e.message)) {
            Ok(edit) => { let r = d.commit_extrusion(edit); println!("RC3 rolled back to A, profile over B [{command}]: {:?} | {}", r.map(|(c, _)| d.inputs_of(c)[0].name.clone()), parts(&d)); }
            Err(e) => println!("RC3 rolled back to A, profile over B [{command}]: REFUSED {e}"),
        }
        let mut d = Document::new(); let a = boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [100., 0., 0.]);
        let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [3., 0.], [4., 4.]);
        let draft = d.draft_cut(command, &[s], Some(a));
        let draft = match (draft, turn) { (Ok(x), Some((ax, t))) => x.with_turn(ax, t), (x, _) => x };
        match draft.and_then(|x| x.build(&mut MeshEngine::new(), &|| false).map_err(|e| e.message)) {
            Ok(edit) => { let r = d.commit_extrusion(edit); println!("RC3 rolled back to A, profile over A [{command}]: {:?} | {}", r.map(|(c, _)| d.inputs_of(c)[0].name.clone()), parts(&d)); }
            Err(e) => println!("RC3 rolled back to A, profile over A [{command}]: REFUSED {e}"),
        }
    }
}

#[test]
fn zzk_rc3_through_all_past_a_into_b() {
    // A at z -5..5; B at z -35..-25 and C at z 25..35, so a part lies behind A whichever way the cut goes.
    let mut d = Document::new(); boxed(&mut d, [0., 0., 0.]); boxed(&mut d, [0., 0., -30.]); boxed(&mut d, [0., 0., 30.]);
    let s = d.add_sketch(Plane::Xy); rect(&mut d, s, [3., 0.], [4., 4.]);
    if let Some(c) = cut("C4' over A, B and C behind", &mut d, s, "Extrude Cut", None) {
        println!("RC3   reversed {:?}", d.extrusion_reversed(c));
        let r = d.set_extrusion_end(c, ExtrusionEnd::ThroughAll, None);
        println!("RC3 C4' Through All {r:?}: {}  (hand: A 1920 one way; the part behind 2000, or 1840 if every body it passes is cut)", parts(&d));
    }
}
