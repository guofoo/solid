//! Item 3 (a)-(c): a second repeat over a trimmed seed, a Mirror across a
//! slanted plane, a sketch and a Plane on a trimmed copy. Each row is
//! placed, its material measured, against a hand figure; then an edit,
//! Undo, Redo and a reopen.
use solid_engine::{FacePick, HolePlacement, MeshEngine, MeshHit, MeshPart, Outline, Plane, Segment, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind, PlaneFace, PlaneSupport, ReferencePlane};
use std::f64::consts::PI;

fn mesh(d: &Document, root: ItemId) -> Result<std::sync::Arc<solid_engine::Mesh>, String> {
    let h = d.build_history(root, &mut MeshEngine::new(), &|| false).ok_or("history")?;
    for r in h.rows.values() { if let Some(s) = r.reason() { return Err(s.to_string()); } }
    let m = h.rows[&root].mesh.clone().ok_or("no mesh")?;
    if !m.exact { return Err("not exact".into()) }
    Ok(m)
}

fn place(d: &Document, row: ItemId) -> Result<P3, String> {
    let parent = d.inputs_of(row)[0];
    if !parent.is_body() {
        // A witness standing alone: its own centre.
        return Ok(mesh(d, row)?.centre);
    }
    let (a, b) = (mesh(d, parent.id)?, mesh(d, row)?);
    let dv = b.volume - a.volume;
    Ok(std::array::from_fn(|k| (b.volume * b.centre[k] - a.volume * a.centre[k]) / dv))
}

fn verdict(got: &Result<P3, String>, hand: P3) -> String {
    match got {
        Ok(p) if (0..3).all(|k| (p[k] - hand[k]).abs() < 1e-3) => format!("AT ({:.6}, {:.6}, {:.6})", p[0], p[1], p[2]),
        Ok(p) => format!("ELSEWHERE ({:.6}, {:.6}, {:.6}) for ({:.6}, {:.6}, {:.6})", p[0], p[1], p[2], hand[0], hand[1], hand[2]),
        Err(e) => format!("FAILED {e}"),
    }
}

fn states(label: &str, d: &mut Document, row: ItemId, hand: P3, edit: impl FnOnce(&mut Document) -> bool, hand_edit: P3) {
    println!("{label}");
    println!("  made:   {}", verdict(&place(d, row), hand));
    let re = Document::from_json(&d.to_json()).unwrap();
    println!("  reopen: {}", verdict(&place(&re, row), hand));
    if !edit(d) { println!("  edit refused"); return; }
    println!("  edit:   {}", verdict(&place(d, row), hand_edit));
    assert!(d.undo());
    println!("  undo:   {}", verdict(&place(d, row), hand));
    assert!(d.redo());
    println!("  redo:   {}", verdict(&place(d, row), hand_edit));
}

fn plate(d: &mut Document, size: f64, h: f64) -> ItemId {
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Rect { center: [0.; 2], size: [size; 2] }).unwrap();
    d.extrude(s, h).unwrap()
}

fn radial(d: &mut Document, body: ItemId, centre: [f64; 2], dir: [f64; 2], z: f64, from: f64) -> Result<ItemId, String> {
    let m = mesh(d, body)?;
    let normal = [dir[0], dir[1], 0.];
    let point = [centre[0] + 5. * dir[0], centre[1] + 5. * dir[1], z];
    let part = MeshPart::Face(m.face_at(point, normal).ok_or("face_at")?);
    let mut pick = m.cylinder_hole_pick(MeshHit { part, point, normal }).map_err(|e| e.message)?.ok_or("no pick")?;
    pick.location.upper = false;
    pick.location.from_end = from;
    let h = d.hole_on_cylinder(body, pick, 2.).ok_or("hole")?;
    d.set_hole(h, 2., Some(3.));
    Ok(h)
}

fn centred(d: &mut Document, body: ItemId, point: P3, normal: P3) -> Result<ItemId, String> {
    let m = mesh(d, body)?;
    let i = m.face_at(point, normal).ok_or("face_at")?;
    let (at, name) = m.anchored_hole_entry(m.face_name(i as usize).ok_or("name")?, FacePick { point, normal }).ok_or("entry")?;
    let h = d.hole(body, 2., Some(2.), at).ok_or("hole")?;
    let hp = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), at, Some(&name)).ok_or("placement")?;
    let (cp, cn) = hp.centred().map_err(|e| e.message)?;
    d.set_hole_pick(h, cp);
    d.set_pick_names(h, vec![Some(cn)]);
    Ok(h)
}

fn witness(d: &mut Document, body: ItemId, point: P3, on_plane: bool) -> Result<ItemId, String> {
    let m = mesh(d, body)?;
    let fi = m.face_at(point, [0., 0., 1.]).ok_or("face_at")? as usize;
    let (name, grid, plane) = m.sketch_support(fi).ok_or("support")?;
    let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| format!("{e:?}"))?;
    let (u, v, _) = frame.axes();
    let center = [u, v].map(|a| (0..3).map(|j| a[j] * (point[j] - frame.position[j])).sum());
    let s = if on_plane {
        let id = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: body, grid, plane }), offset: 3. }, vec![name])?;
        d.add_sketch_on_plane(id).ok_or("sketch on plane")?
    } else {
        let s = d.add_sketch(plane);
        d.attach_sketch(s, body, name, grid, plane, (frame.position, frame.rotation)).map_err(|e| format!("{e:?}"))?;
        s
    };
    d.try_sketch_add(s, Outline::Rect { center, size: [1.; 2] }).map_err(|e| format!("{e:?}"))?;
    d.extrude(s, 2.).ok_or_else(|| "witness".into())
}

// (a) Six cylinders in a plate, then a Linear Pattern of the six by 40 along X.
fn second_repeat() {
    for slot in [0u32, 2] {
        let mut d = Document::new();
        let p = plate(&mut d, 200., 4.);
        let s = d.add_sketch_placed(Plane::Xy, [12., 0., 0.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        let seed = d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0;
        let c = d.pattern(seed, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        if d.item(c).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(c, false)); }
        let kind = |spacing| PatternKind::Linear { axis: Axis::X, spacing, count: 2 };
        let Some(l) = d.pattern(c, kind(40.)) else { println!("(a) second Pattern refused"); return };
        if d.item(l).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(l, false)); }
        let a = PI / 3. * f64::from(slot);
        let dir = [a.cos(), a.sin()];
        let centre = [12. * dir[0] + 40., 12. * dir[1]];
        let label = format!("(a) radial Hole on copy {} of the circle's copy 2 of the line, in a 4 mm plate; edit the line to 50", slot + 1);
        match radial(&mut d, l, centre, dir, 7., 3.) {
            Ok(h) => {
                let out = 12. + 3.487543;
                let hand = [out * dir[0] + 40., out * dir[1], 7.];
                states(&label, &mut d, h, hand, |d| d.set_pattern(l, kind(50.)), [hand[0] + 10., hand[1], 7.]);
            }
            Err(e) => println!("{label}\n  made: FAILED at the pick: {e}"),
        }
    }
}

// (b) A triangle mirrored across a Plane 3 mm out from its slanted side.
fn slanted_mirror() {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.try_sketch_add(s, Outline::Path { start: [-5., -5.], segments: [[5., -5.], [0., 5.]].map(|to| Segment::Line { to }).to_vec() }).unwrap();
    let b = d.extrude(s, 10.).unwrap();
    let m = mesh(&d, b).unwrap();
    let n = [2. / 5f64.sqrt(), 1. / 5f64.sqrt()];
    let fi = m.face_at([2.5, 0., 5.], [n[0], n[1], 0.]).unwrap() as usize;
    let (name, grid, plane) = m.sketch_support(fi).unwrap();
    let pl = d.add_reference_plane(ReferencePlane { support: PlaneSupport::Face(PlaneFace { target: b, grid, plane }), offset: 3. }, vec![name]).unwrap();
    let Some(r) = d.mirror_on_plane(b, pl) else { println!("(b) mirror on the plane refused"); return };
    // The plane: n . p = sqrt 5 + 3. A point reflects to p - 2 (n . p - c) n.
    let c = 5f64.sqrt() + 3.;
    let refl = |p: P3| { let k = 2. * (n[0] * p[0] + n[1] * p[1] - c); [p[0] - k * n[0], p[1] - k * n[1], p[2]] };
    for (what, seed_pick, seed_normal, seed_hand) in [
        ("Hole at the centre of the copy's top", [0., -2., 10.], [0., 0., 1.], [0., 0., 9.]),
        ("Hole at the centre of the copy's bottom side", [0., -5., 5.], [0., -1., 0.], [0., -4., 5.]),
    ] {
        let mut d = d.build_snapshot();
        let pick = refl(seed_pick);
        let nn = { let k = 2. * (n[0] * seed_normal[0] + n[1] * seed_normal[1]); [seed_normal[0] - k * n[0], seed_normal[1] - k * n[1], seed_normal[2]] };
        let label = format!("(b) Mirror across a Plane 3 mm out from the slanted side: {what}; edit Keep original off");
        match centred(&mut d, r, pick, nn) {
            Ok(h) => states(&label, &mut d, h, refl(seed_hand), |d| d.set_mirror(r, solid_engine::Plane3::Yz, 0., false), refl(seed_hand)),
            Err(e) => println!("{label}\n  made: FAILED at the pick: {e}"),
        }
    }
}

// (c) Three bosses on a plate, a Cut strip across all of them, then a
// sketch or a Plane on copy 2's trimmed top. Edit the spacing 20 -> 25.
fn trimmed_copy() {
    for on_plane in [false, true] {
        let mut d = Document::new();
        let p = plate(&mut d, 100., 10.);
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 10.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [-20., -15.], size: [10.; 2] }).unwrap();
        let b = d.extrude_on_body(CombineMode::Union, p, s, 10.).unwrap().0;
        let kind = |spacing| PatternKind::Linear { axis: Axis::X, spacing, count: 3 };
        let r = d.pattern(b, kind(20.)).unwrap();
        if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
        let s = d.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
        d.try_sketch_add(s, Outline::Rect { center: [0., -10.5], size: [90., 3.] }).unwrap();
        let cut = d.extrude_on_body(CombineMode::Cut, r, s, -5.).unwrap().0;
        let label = format!("(c) {} on copy 2's top, trimmed by a Cut strip; edit the spacing to 25", if on_plane { "a Plane 3 mm up and a sketch on it" } else { "a sketch" });
        match witness(&mut d, cut, [1., -16., 20.], on_plane) {
            Ok(w) => {
                let z = if on_plane { 24. } else { 21. };
                states(&label, &mut d, w, [1., -16., z], |d| d.set_pattern(r, kind(25.)), [6., -16., z]);
            }
            Err(e) => println!("{label}\n  made: FAILED at the pick: {e}"),
        }
    }
}

fn main() {
    second_repeat();
    slanted_mirror();
    trimmed_copy();
}
