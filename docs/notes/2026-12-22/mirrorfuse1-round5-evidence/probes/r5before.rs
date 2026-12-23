//! Item 3 (d): a Hole made before the repeat. The Hole is placed on the
//! seed alone; the Pattern is then inserted around the seed (wrap_body, the
//! command the history's insertion uses), then edited
//! so that the copies join. Where is the Hole?
use solid_engine::{FacePick, HolePlacement, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};

fn rows(d: &Document, root: ItemId) -> Result<solid_model::HistoryBuild, String> {
    d.build_history(root, &mut MeshEngine::new(), &|| false).ok_or_else(|| "history".to_string())
}

fn place(d: &Document, hole: ItemId) -> String {
    let h = match rows(d, hole) { Ok(h) => h, Err(e) => return e };
    if let Some(r) = h.rows.get(&hole).and_then(|r| r.reason()) { return format!("FAIL {r}"); }
    let parent = d.inputs_of(hole)[0].id;
    let (Some(a), Some(b)) = (h.rows[&parent].mesh.clone(), h.rows[&hole].mesh.clone()) else { return "no mesh".into() };
    let dv = b.volume - a.volume;
    let c: Vec<f64> = (0..3).map(|k| (b.volume * b.centre[k] - a.volume * a.centre[k]) / dv).collect();
    format!("on row {parent}: removed {:.6} at ({:.6}, {:.6}, {:.6})", -dv, c[0], c[1], c[2])
}

// R5_SAVE=dir writes each document as made; R5_LOAD=dir edits the saved one instead.
fn saved(d: Document, tag: &str) -> Document {
    if let Some(dir) = std::env::var_os("R5_SAVE") {
        std::fs::write(std::path::Path::new(&dir).join(format!("{tag}.json")), d.to_json()).unwrap();
    }
    match std::env::var_os("R5_LOAD") {
        Some(dir) => Document::from_json(&std::fs::read_to_string(std::path::Path::new(&dir).join(format!("{tag}.json"))).unwrap()).unwrap(),
        None => d,
    }
}

fn order(d: &Document) -> String { d.items().iter().map(|i| format!("{}", i.id)).collect::<Vec<_>>().join(",") }

fn cylinder(upper: bool) {
    for (made, edit) in [(20., 10.), (10., 20.)] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude(s, 10.).unwrap();
        let m = rows(&d, seed).unwrap().rows[&seed].mesh.clone().unwrap();
        let point: P3 = [5., 0., 7.];
        let normal = [1., 0., 0.];
        let part = MeshPart::Face(m.face_at(point, normal).unwrap());
        let mut pick = m.cylinder_hole_pick(MeshHit { part, point, normal }).unwrap().unwrap();
        pick.location.upper = upper;
        pick.location.from_end = if upper { 3. } else { 7. };
        let h = d.hole_on_cylinder(seed, pick, 2.).unwrap();
        assert!(d.set_hole(h, 2., Some(3.)));
        let before = place(&d, h);
        let kind = |spacing| PatternKind::Linear { axis: Axis::Z, spacing, count: 2 };
        let p = d.wrap_body(seed, |d| d.pattern(seed, kind(made))).expect("wrap");
        let o = order(&d);
        let at_made = place(&d, h);
        let tag = format!("cyl-{}-{made}", if upper { "upper" } else { "lower" });
        let d = &mut saved(d, &tag);
        let at_made = format!("{at_made}; as opened: {}", place(d, h));
        assert!(d.set_pattern(p, kind(edit)));
        let at_edit = place(d, h);
        let text = d.to_json();
        let re = Document::from_json(&text).unwrap();
        println!("cylinder, radial measured from the {} end, pattern on the seed {made} -> {edit} (order {o}):\n  alone: {before}\n  after Pattern at {made}: {at_made}\n  after edit to {edit}: {at_edit}\n  reopened: {}", if upper { "upper" } else { "lower" }, place(&re, h));
    }
}

fn boss(offset: bool) {
    for (made, edit) in [(20., 10.), (10., 20.)] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [100.; 2] }).unwrap();
        let plate = d.extrude(s, 10.).unwrap();
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [10.; 2] }).unwrap();
        let b = d.extrude_on_body(CombineMode::Union, plate, s, 10.).unwrap().0;
        let m = rows(&d, b).unwrap().rows[&b].mesh.clone().unwrap();
        let point: P3 = [-18., -14., 20.];
        let normal = [0., 0., 1.];
        let i = m.face_at(point, normal).unwrap();
        let (at, mut name) = m.anchored_hole_entry(m.face_name(i as usize).unwrap(), FacePick { point, normal }).unwrap();
        let h = d.hole(b, 2., Some(2.), at).unwrap();
        if offset { name.set_offset([1., 0.]); } else {
            let hp = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), at, Some(&name)).unwrap();
            let (cp, cn) = hp.centred().unwrap();
            d.set_hole_pick(h, cp);
            name = cn;
        }
        d.set_pick_names(h, vec![Some(name)]);
        let before = place(&d, h);
        let kind = |spacing| PatternKind::Linear { axis: Axis::X, spacing, count: 2 };
        let p = d.wrap_body(b, |d| d.pattern(b, kind(made))).expect("wrap");
        if d.item(p).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(p, false)); }
        let o = order(&d);
        let at_made = place(&d, h);
        let tag = format!("boss-{}-{made}", if offset { "offset" } else { "centre" });
        let d = &mut saved(d, &tag);
        let at_made = format!("{at_made}; as opened: {}", place(d, h));
        assert!(d.set_pattern(p, kind(edit)));
        let at_edit = place(d, h);
        let re = Document::from_json(&d.to_json()).unwrap();
        println!("boss 10 x 10 on a plate, Hole {} on its top, pattern on the boss {made} -> {edit} (order {o}):\n  alone: {before}\n  after Pattern at {made}: {at_made}\n  after edit to {edit}: {at_edit}\n  reopened: {}", if offset { "offset 1 from the centre" } else { "at the centre" }, place(&re, h));
    }
}

fn main() {
    cylinder(true);
    cylinder(false);
    boss(false);
    boss(true);
}
