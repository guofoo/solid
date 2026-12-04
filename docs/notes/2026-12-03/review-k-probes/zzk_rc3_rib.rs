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
fn zzk_rc3_rib() {
    use solid_engine::Segment;
    for (from, to) in [([-20., 5.], [0., 25.]), ([-15., 5.], [15., 5.]), ([-10., 20.], [10., 20.]), ([-20., 5.], [-20., 25.])] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 40., height: 10., depth: 40. });
        let wall = d.add(ShapeKind::Box);
        let _ = wall;
        let s = d.add_sketch(Plane::Xy);
        d.sketch_add_path(s, from, &[Segment::Line { to }], &[]).unwrap();
        match d.rib_candidate_for_selection(&[b, s], 4.) {
            Ok((kind, _)) => match d.commit_built_section(d.revision(), &kind) {
                Ok(f) => { println!("RC3 Rib {from:?}->{to:?} ok"); edit_then_delete_undo("after Rib", &mut d, s, Some(f)); return; }
                Err(e) => println!("RC3 Rib commit refused {e}"),
            },
            Err(e) => println!("RC3 Rib {from:?}->{to:?} refused {e}"),
        }
    }
}
