//! Item 4: a boss whose top has a round end. Hole by Centre on the top,
//! alone, beside a copy that does not touch, and joined to a copy.
use solid_engine::{FacePick, HolePlacement, MeshEngine, Outline, Plane, Segment, P3};
use solid_model::{Axis, Document, ItemId, PatternKind};

fn mesh(d: &Document, root: ItemId) -> Result<std::sync::Arc<solid_engine::Mesh>, String> {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).ok_or("history")?;
    for r in h.rows.values() { if let Some(s) = r.reason() { return Err(s.to_string()); } }
    let m = h.rows[&root].mesh.clone().ok_or("no mesh")?;
    if !m.exact { return Err("not exact".into()) }
    Ok(m)
}

fn run(both: bool, spacing: Option<f64>, edit: Option<f64>, slot: f64) -> String {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    let mut segments = vec![Segment::Line { to: [5., -5.] }, Segment::Arc { through: [10., 0.], to: [5., 5.] }, Segment::Line { to: [-5., 5.] }];
    if both { segments.push(Segment::Arc { through: [-10., 0.], to: [-5., -5.] }); }
    d.try_sketch_add(s, Outline::Path { start: [-5., -5.], segments }).unwrap();
    let seed = d.extrude(s, 10.).unwrap();
    let body = match spacing { Some(sp) => d.pattern(seed, PatternKind::Linear { axis: Axis::X, spacing: sp, count: 2 }).unwrap(), None => seed };
    let m = match mesh(&d, body) { Ok(m) => m, Err(e) => return format!("body: {e}") };
    let point: P3 = [slot * spacing.unwrap_or(0.), 1., 10.];
    let normal = [0., 0., 1.];
    let i = m.face_at(point, normal).unwrap();
    let Some((at, name)) = m.anchored_hole_entry(m.face_name(i as usize).unwrap(), FacePick { point, normal }) else { return "no entry".into() };
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let Some(hp) = HolePlacement::new(&m, id, at, Some(&name)) else { return "no placement".into() };
    let (cp, cn) = match hp.centred() { Ok(x) => x, Err(e) => return format!("centred: {}", e.message) };
    let h = d.hole(body, 2., Some(2.), at).unwrap();
    d.set_hole_pick(h, cp);
    d.set_pick_names(h, vec![Some(cn)]);
    if let Some(e) = edit { assert!(d.set_pattern(body, PatternKind::Linear { axis: Axis::X, spacing: e, count: 2 })); }
    let m = match mesh(&d, body) { Ok(m) => m, Err(e) => return format!("body after edit: {e}") };
    let after = match mesh(&d, h) { Ok(m) => m, Err(e) => return format!("hole: {e}") };
    let dv = after.volume - m.volume;
    let c: Vec<f64> = (0..3).map(|k| (after.volume * after.centre[k] - m.volume * m.centre[k]) / dv).collect();
    format!("removed {:.9} at ({:.9}, {:.9}, {:.9}); pick {:?}", -dv, c[0], c[1], c[2], cp)
}

fn main() {
    for both in [false, true] {
        for (sp, edit, slot) in [(None, None, 0.), (Some(30.), None, 0.), (Some(30.), None, 1.), (Some(30.), Some(12.), 0.), (Some(30.), Some(12.), 1.), (Some(30.), Some(14.), 0.), (Some(30.), Some(14.), 1.)] {
            println!("{} ends, made {:?}, edit {:?}, copy {}: {}", if both { "two round" } else { "one round" }, sp, edit, slot, run(both, sp, edit, slot));
        }
    }
}
