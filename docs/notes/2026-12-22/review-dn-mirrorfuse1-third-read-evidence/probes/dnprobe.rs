// Review DN probe: documents built through the model, measured on both trees.
// Four threads at most: this program is single-threaded.
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, MeshHit, MeshPart, Outline, Plane, Plane3, P3};
use solid_model::{Axis, CombineMode, Document, ItemId, PatternKind};
use std::sync::Arc;

const UP: P3 = [0., 0., 1.];

fn build_all(doc: &Document, root: ItemId) -> Result<(Arc<Mesh>, Vec<(ItemId, String)>), String> {
    let h = doc.build_history(root, &mut MeshEngine::new(), &|| false).ok_or("history: none")?;
    let mut faults: Vec<(ItemId, String)> =
        h.rows.iter().filter_map(|(&id, r)| r.reason().map(|s| (id, s.to_string()))).collect();
    faults.sort_by_key(|(id, _)| *id);
    let m = h.rows.get(&root).and_then(|r| r.mesh.clone()).ok_or_else(|| format!("NO-MESH {faults:?}"))?;
    Ok((m, faults))
}

fn measure(doc: &Document, base: ItemId, root: ItemId) -> String {
    let h = match doc.build_history(root, &mut MeshEngine::new(), &|| false) {
        Some(h) => h,
        None => return "HISTORY_NONE".into(),
    };
    let mut faults: Vec<(ItemId, String)> =
        h.rows.iter().filter_map(|(&id, r)| r.reason().map(|s| (id, s.to_string()))).collect();
    faults.sort_by_key(|(id, _)| *id);
    let fs = faults.iter().map(|(i, s)| format!("{i}: {s}")).collect::<Vec<_>>().join(" || ");
    let Some(after) = h.rows.get(&root).and_then(|r| r.mesh.as_ref()) else { return format!("NO_MESH\t\t\t\t{fs}") };
    let Some(b) = h.rows.get(&base).and_then(|r| r.mesh.as_ref()) else { return format!("BASE_NO_MESH\t\t\t\t{fs}") };
    let dv = after.volume - b.volume;
    if dv.abs() < 1e-9 {
        return format!("NONE\t0\t{:.6}\t{}\t{fs}", after.volume, after.exact);
    }
    let at: P3 = [0, 1, 2].map(|i| (after.volume * after.centre[i] - b.volume * b.centre[i]) / dv);
    format!("({:.6},{:.6},{:.6})\t{:.6}\t{:.6}\t{}\t{fs}", at[0], at[1], at[2], dv, after.volume, after.exact)
}

fn flat_hole(d: &mut Document, body: ItemId, at: P3, normal: P3, kind: &str, off: [f64; 2]) -> Result<ItemId, String> {
    let (m, faults) = build_all(d, body)?;
    if !faults.is_empty() { return Err(format!("seed faults: {faults:?}")); }
    if !m.exact { return Err("seed not exact".into()); }
    let fi = m.face_at(at, normal).ok_or("face_at None")? as usize;
    let fname = m.face_name(fi).ok_or("face_name None")?;
    let (hit, mut name) = m.anchored_hole_entry(fname, FacePick { point: at, normal }).ok_or("anchored None")?;
    let h = d.hole(body, 2., Some(2.), hit).ok_or("hole None")?;
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    if kind == "centre" {
        let hp = HolePlacement::new(&m, id, hit, Some(&name)).ok_or("HolePlacement None")?;
        let (cp, cn) = hp.centred().map_err(|e| e.message)?;
        d.set_hole_pick(h, cp);
        name = cn;
    } else if kind == "offset" {
        name.set_offset(off);
    }
    d.set_pick_names(h, vec![Some(name)]);
    Ok(h)
}

fn radial_hole(d: &mut Document, body: ItemId, pt: P3, normal: P3, upper: bool, fe: f64) -> Result<ItemId, String> {
    let (m, faults) = build_all(d, body)?;
    if !faults.is_empty() { return Err(format!("seed faults: {faults:?}")); }
    if !m.exact { return Err("seed not exact".into()); }
    let fi = m.face_at(pt, normal).ok_or("cyl face_at None")?;
    let mut pk = m
        .cylinder_hole_pick(MeshHit { part: MeshPart::Face(fi), point: pt, normal })
        .map_err(|e| e.message)?
        .ok_or("cylinder_hole_pick None")?;
    pk.location.upper = upper;
    pk.location.from_end = fe;
    d.hole_on_cylinder(body, pk, 2.).ok_or("hole_on_cylinder None".into())
}

fn square_on(doc: &mut Document, body: ItemId, p: P3, normal: P3, sx: f64, sy: f64, height: f64, mode: CombineMode) -> Result<ItemId, String> {
    let (m, _) = build_all(doc, body)?;
    let face = m.face_at(p, normal).ok_or("face_at")?;
    let (name, grid, plane) = m.sketch_support(face as usize).ok_or("sketch_support")?;
    let frame = m.resolve_sketch_plane(&name, &grid, plane).map_err(|e| format!("resolve {e:?}"))?;
    let (u, v, _) = frame.axes();
    let center = [u, v].map(|a| (0..3).map(|i| a[i] * (p[i] - frame.position[i])).sum());
    let sketch = doc.add_sketch(plane);
    doc.attach_sketch(sketch, body, name, grid, plane, (frame.position, frame.rotation)).map_err(|e| format!("{e:?}"))?;
    doc.try_sketch_add(sketch, Outline::Rect { center, size: [sx, sy] }).map_err(|e| format!("{e:?}"))?;
    Ok(doc.extrude_on_body(mode, body, sketch, height).map_err(|e| format!("extrude_on_body {e:?}"))?.0)
}

fn rect(d: &mut Document, pos: P3, rot: P3, c: [f64; 2], s: [f64; 2]) -> ItemId {
    let sk = d.add_sketch_placed(Plane::Xy, pos, rot).unwrap();
    d.try_sketch_add(sk, Outline::Rect { center: c, size: s }).unwrap();
    sk
}
fn circle(d: &mut Document, pos: P3, rot: P3, c: [f64; 2], r: f64) -> ItemId {
    let sk = d.add_sketch_placed(Plane::Xy, pos, rot).unwrap();
    d.try_sketch_add(sk, Outline::Circle { center: c, radius: r }).unwrap();
    sk
}
fn part(d: &mut Document, r: ItemId) {
    if d.item(r).unwrap().kind.whole_body() == Some(true) { assert!(d.set_whole_body(r, false)); }
}

/// made, edit, undo, redo, reopen (after redo)
fn states(out: &mut Vec<String>, label: &str, d: &Document, base: ItemId, root: ItemId, edit: &dyn Fn(&mut Document) -> bool) {
    let mut d = Document::from_json(&d.to_json()).unwrap();
    out.push(format!("{label}\tmade\t{}", measure(&d, base, root)));
    if !edit(&mut d) { out.push(format!("{label}\tedit\tEDIT_REFUSED")); return; }
    out.push(format!("{label}\tedit\t{}", measure(&d, base, root)));
    assert!(d.undo());
    out.push(format!("{label}\tundo\t{}", measure(&d, base, root)));
    assert!(d.redo());
    out.push(format!("{label}\tredo\t{}", measure(&d, base, root)));
    let text = d.to_json();
    let re = Document::from_json(&text).unwrap();
    let same = re.to_json() == text;
    out.push(format!("{label}\treopen\t{}\tbytes_same={same}", measure(&re, base, root)));
}

fn make(out: &mut Vec<String>, label: &str, r: Result<ItemId, String>) -> Option<ItemId> {
    match r {
        Ok(h) => Some(h),
        Err(e) => { out.push(format!("{label}\tmade\tMAKE_ERR {e}")); None }
    }
}

fn strip_marks(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("\"fixed_to\"") {
        let mut head = &rest[..i];
        let tail = &rest[i..];
        let j = tail.find(']').unwrap() + 1;
        let mut tail = &tail[j..];
        let t = tail.trim_start();
        if t.starts_with(',') { tail = &t[1..]; } else {
            let h = head.trim_end();
            if h.ends_with(',') { head = &h[..h.len() - 1]; }
        }
        out.push_str(head);
        rest = tail;
    }
    out.push_str(rest);
    out
}

fn lin(axis: Axis, spacing: f64, count: u32) -> PatternKind { PatternKind::Linear { axis, spacing, count } }

// ---------- item 3: the second read's nine placements and the refused drill ----------
fn item3(out: &mut Vec<String>) {
    // 3a_stock_wall_trims_boss_top: centre and offset on copy 2
    for kind in ["centre", "offset"] {
        let mut d = Document::new();
        let plate = { let s = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [100., 100.]); d.extrude(s, 10.).unwrap() };
        let wall = square_on(&mut d, plate, [-35.5, 0., 10.], UP, 29., 100., 20., CombineMode::Union).unwrap();
        let s3 = rect(&mut d, [0., 0., 10.], [0.; 3], [-20., -15.], [10., 10.]);
        let b = d.extrude_on_body(CombineMode::Union, wall, s3, 10.).unwrap().0;
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let l = format!("I3_stock_wall_trims_boss_top_{kind}");
        if let Some(h) = make(out, &l, flat_hole(&mut d, r, [-18., 5., 20.], UP, kind, [1., 0.])) {
            states(out, &l, &d, r, h, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2)));
        }
    }
    // 3a_cut_after_pattern_boss
    for kind in ["centre", "offset"] {
        let mut d = Document::new();
        let plate = { let s = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [100., 100.]); d.extrude(s, 10.).unwrap() };
        let b = square_on(&mut d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union).unwrap();
        let r = d.pattern(b, lin(Axis::X, 20., 2)).unwrap();
        part(&mut d, r);
        let sc = rect(&mut d, [0., 0., 20.], [0.; 3], [0., -12.], [80., 4.]);
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, -5.).unwrap().0;
        let l = format!("I3_cut_after_pattern_boss_{kind}");
        if let Some(h) = make(out, &l, flat_hole(&mut d, cut, [0., -17., 20.], UP, kind, [1., 0.])) {
            states(out, &l, &d, cut, h, &|doc| doc.set_pattern(r, lin(Axis::X, 10., 2)));
        }
    }
    // 3a_cut_after_pattern_cyl_orig
    {
        let mut d = Document::new();
        let s = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, lin(Axis::Z, 20., 2)).unwrap();
        let sc = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [20., 20.]);
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, 3.).unwrap().0;
        let l = "I3_cut_after_pattern_cyl_orig";
        if let Some(h) = make(out, l, radial_hole(&mut d, cut, [5., 0., 6.], [1., 0., 0.], false, 3.)) {
            states(out, l, &d, cut, h, &|doc| doc.set_pattern(r, lin(Axis::Z, 10., 2)));
        }
    }
    // 3a_stock_embeds_cyl_orig (fe 3, h10), _fe5 (h10), 3a_cyl_embed_h12_orig (fe 5.5, h12, spacing 12)
    for (l, h, fe, pt, sp) in [
        ("I3_stock_embeds_cyl_orig", 10., 3., 7., 10.),
        ("I3_stock_embeds_cyl_orig_fe5", 10., 5., 8., 10.),
        ("I3_cyl_embed_h12_orig", 12., 5.5, 8., 12.),
    ] {
        let mut d = Document::new();
        let sp0 = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [40., 40.]);
        let plate = d.extrude(sp0, 4.).unwrap();
        let sc = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, h).unwrap().0;
        let r = d.pattern(cyl, lin(Axis::Z, 20., 2)).unwrap();
        part(&mut d, r);
        if let Some(hh) = make(out, l, radial_hole(&mut d, r, [5., 0., pt], [1., 0., 0.], false, fe)) {
            states(out, l, &d, r, hh, &|doc| doc.set_pattern(r, lin(Axis::Z, sp, 2)));
        }
    }
    // 3a_mirror_cut_after_cyl_c2 (cut z 17..22, lower fe 3) and 3a_mirror_cut2mm_c2 (cut 18..20, lower fe 4)
    for (l, z0, fe, pt) in [("I3_mirror_cut_after_cyl_c2", 17., 3., 13.5), ("I3_mirror_cut2mm_c2", 18., 4., 14.)] {
        let mut d = Document::new();
        let s = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.mirror_with_mode(c, Plane3::Xy, 10., false, true).unwrap();
        let sc = rect(&mut d, [0., 0., z0], [0.; 3], [0., 0.], [20., 20.]);
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, 5.).unwrap().0;
        if let Some(h) = make(out, l, radial_hole(&mut d, cut, [5., 0., pt], [1., 0., 0.], false, fe)) {
            states(out, l, &d, cut, h, &|doc| doc.set_mirror(r, Plane3::Xy, 10., true));
        }
    }
}

// ---------- item 5: one step to the side ----------
fn plate_boss_y(d: &mut Document) -> (ItemId, ItemId) {
    let plate = { let s = rect(d, [0.; 3], [0.; 3], [0., 0.], [100., 100.]); d.extrude(s, 10.).unwrap() };
    let b = square_on(d, plate, [-20., -15., 10.], UP, 10., 10., 10., CombineMode::Union).unwrap();
    (plate, b)
}

fn item5(out: &mut Vec<String>) {
    // S1: Circular Pattern of 6 cylinders d10 at R12 about Z (gap 2 mm), radial hole on copy 2 and on the original.
    for (l, pt, n) in [
        ("S1_circ6_cyl_radial_copy2", [8.5, 14.722432, 5.], [0.5, 0.866025, 0.]),
        ("S1_circ6_cyl_radial_orig", [17., 0., 5.], [1., 0., 0.]),
    ] {
        let mut d = Document::new();
        let s = circle(&mut d, [0.; 3], [0.; 3], [12., 0.], 5.);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        if let Some(h) = make(out, l, radial_hole(&mut d, r, pt, n, false, 5.)) {
            // 6 -> 7: still apart (chord 10.41); then 8 overlaps by a sliver (chord 9.18)
            states(out, &format!("{l}_to7"), &d, r, h, &|doc| doc.set_pattern(r, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 7 }));
            states(out, &format!("{l}_to8"), &d, r, h, &|doc| doc.set_pattern(r, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 8 }));
        }
    }
    // S1c: the same, Centre on the cap of copy 2
    {
        let mut d = Document::new();
        let s = circle(&mut d, [0.; 3], [0.; 3], [12., 0.], 5.);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }).unwrap();
        let l = "S1c_circ6_cap_centre_copy2";
        if let Some(h) = make(out, l, flat_hole(&mut d, r, [6., 10.392305, 10.], UP, "centre", [0., 0.])) {
            states(out, &format!("{l}_to8"), &d, r, h, &|doc| doc.set_pattern(r, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 8 }));
        }
    }
    // S1r: rectangular bosses 10x10 on a plate, Circular 12 copies about Z at R25 (apart), Centre on a side face of copy 2 (normal tangential)
    {
        let mut d = Document::new();
        let s = rect(&mut d, [0.; 3], [0.; 3], [25., 0.], [10., 6.]);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 12 }).unwrap();
        // copy 2 at 30 deg; its +v side face centre: (25,3) rotated 30
        let (cs, sn) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
        let p = [25. * cs - 3. * sn, 25. * sn + 3. * cs, 5.];
        let l = "S1r_circ12_side_centre_copy2";
        if let Some(h) = make(out, l, flat_hole(&mut d, r, p, [-sn, cs, 0.], "centre", [0., 0.])) {
            states(out, &format!("{l}_to13"), &d, r, h, &|doc| doc.set_pattern(r, PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 13 }));
        }
    }
    // S2/S3: Fillet / Chamfer after the repeat on the original's -Y top edge; Centre on the original; pattern along Y joins.
    for fin in ["fillet", "chamfer"] {
        let mut d = Document::new();
        let (_, b) = plate_boss_y(&mut d);
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let f = if fin == "fillet" { d.fillet(r, 2., vec![[-20., -20., 20.]]) } else { d.chamfer(r, 2., vec![[-20., -20., 20.]]) };
        let Some(f) = f else { out.push(format!("S2_{fin}\tmade\tFINISH_REFUSED")); continue };
        for (who, p) in [("orig", [-20., -14., 20.]), ("copy2", [-20., 5., 20.])] {
            let l = format!("S2_{fin}_after_pattern_centre_{who}");
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            if let Some(h) = make(out, &l, flat_hole(&mut dd, f, p, UP, "centre", [0., 0.])) {
                states(out, &l, &dd, f, h, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2)));
            }
        }
    }
    // S4: Shell after the repeat (open the plate bottom), Centre on copy 2
    {
        let mut d = Document::new();
        let (_, b) = plate_boss_y(&mut d);
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let sh = d.shell(r, 1., Some(FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] }));
        match sh {
            Some(sh) => {
                let l = "S4_shell_after_pattern_centre_copy2";
                if let Some(h) = make(out, l, flat_hole(&mut d, sh, [-20., 5., 20.], UP, "centre", [0., 0.])) {
                    states(out, l, &d, sh, h, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2)));
                }
            }
            None => out.push("S4\tmade\tSHELL_REFUSED".into()),
        }
    }
    // S5: a Hole d6 through the copy 2 top at its -X edge (cuts the rim), then a Centre Hole on the same top
    {
        let mut d = Document::new();
        let (_, b) = plate_boss_y(&mut d);
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let m = build_all(&d, r).unwrap().0;
        let at = FacePick { point: [-24., 5., 20.], normal: UP };
        let fi = m.face_at(at.point, UP).unwrap() as usize;
        let (hit, name) = m.anchored_hole_entry(m.face_name(fi).unwrap(), at).unwrap();
        let h1 = d.hole(r, 6., Some(3.), hit).unwrap();
        d.set_pick_names(h1, vec![Some(name)]);
        let l = "S5_hole_through_top_then_centre_copy2";
        out.push(format!("{l}_first\tmade\t{}", measure(&d, r, h1)));
        if let Some(h) = make(out, l, flat_hole(&mut d, h1, [-18., 5., 20.], UP, "centre", [0., 0.])) {
            states(out, l, &d, h1, h, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2)));
        }
    }
    // S6: the stock wall case, a join that comes and goes, each state
    {
        let mut d = Document::new();
        let plate = { let s = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [100., 100.]); d.extrude(s, 10.).unwrap() };
        let wall = square_on(&mut d, plate, [-35.5, 0., 10.], UP, 29., 100., 20., CombineMode::Union).unwrap();
        let s3 = rect(&mut d, [0., 0., 10.], [0.; 3], [-20., -15.], [10., 10.]);
        let b = d.extrude_on_body(CombineMode::Union, wall, s3, 10.).unwrap().0;
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let l = "S6_wall_comego_centre_copy2";
        if let Some(h) = make(out, l, flat_hole(&mut d, r, [-18., 5., 20.], UP, "centre", [0., 0.])) {
            let seq: [(&str, f64); 3] = [("join10", 10.), ("part20", 20.), ("join10b", 10.)];
            for (s, sp) in seq {
                assert!(d.set_pattern(r, lin(Axis::Y, sp, 2)));
                out.push(format!("{l}\t{s}\t{}", measure(&d, r, h)));
                let re = Document::from_json(&d.to_json()).unwrap();
                out.push(format!("{l}\t{s}_reopen\t{}", measure(&re, r, h)));
            }
            for k in 0..3 { assert!(d.undo()); out.push(format!("{l}\tundo{k}\t{}", measure(&d, r, h))); }
            for k in 0..3 { assert!(d.redo()); out.push(format!("{l}\tredo{k}\t{}", measure(&d, r, h))); }
        }
        // S7 readers on the same document: a sketch on copy 2's trimmed top; Centre on the original
        let mut d2 = Document::from_json(&d.to_json()).unwrap();
        let l = "S7_wall_sketch_on_copy2";
        match square_on(&mut d2, r, [-18., 5., 20.], UP, 1., 1., 2., CombineMode::Union) {
            Ok(e) => states(out, l, &d2, r, e, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2))),
            Err(e) => out.push(format!("{l}\tmade\tMAKE_ERR {e}")),
        }
        let mut d3 = Document::from_json(&d.to_json()).unwrap();
        let l = "S7_wall_centre_orig";
        if let Some(h) = make(out, l, flat_hole(&mut d3, r, [-18., -15., 20.], UP, "centre", [0., 0.])) {
            states(out, l, &d3, r, h, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2)));
        }
    }
    // S8: unmarked picks: the S6 and I3 wall documents with every "fixed_to" removed (a file saved before marks)
    {
        let mut d = Document::new();
        let plate = { let s = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [100., 100.]); d.extrude(s, 10.).unwrap() };
        let wall = square_on(&mut d, plate, [-35.5, 0., 10.], UP, 29., 100., 20., CombineMode::Union).unwrap();
        let s3 = rect(&mut d, [0., 0., 10.], [0.; 3], [-20., -15.], [10., 10.]);
        let b = d.extrude_on_body(CombineMode::Union, wall, s3, 10.).unwrap().0;
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        for (who, p) in [("copy2", [-18., 5., 20.]), ("orig", [-18., -15., 20.])] {
            let mut dd = Document::from_json(&d.to_json()).unwrap();
            let l = format!("S8_unmarked_wall_centre_{who}");
            if let Some(h) = make(out, &l, flat_hole(&mut dd, r, p, UP, "centre", [0., 0.])) {
                let text = strip_marks(&dd.to_json());
                let n = text.matches("fixed_to").count();
                match Document::from_json(&text) {
                    Ok(u) => states(out, &format!("{l}_marks{n}"), &u, r, h, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2))),
                    Err(e) => out.push(format!("{l}\tmade\tOPEN_ERR {e:?}")),
                }
            }
        }
        // the embedded cylinder (I3_stock_embeds_cyl_orig_fe5) unmarked
        let mut d = Document::new();
        let sp0 = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [40., 40.]);
        let plate = d.extrude(sp0, 4.).unwrap();
        let sc = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, 10.).unwrap().0;
        let r = d.pattern(cyl, lin(Axis::Z, 20., 2)).unwrap();
        part(&mut d, r);
        let l = "S8_unmarked_cyl_fe5_orig";
        if let Some(h) = make(out, l, radial_hole(&mut d, r, [5., 0., 8.], [1., 0., 0.], false, 5.)) {
            let text = strip_marks(&d.to_json());
            let n = text.matches("fixed_to").count();
            match Document::from_json(&text) {
                Ok(u) => states(out, &format!("{l}_marks{n}"), &u, r, h, &|doc| doc.set_pattern(r, lin(Axis::Z, 10., 2))),
                Err(e) => out.push(format!("{l}\tmade\tOPEN_ERR {e:?}")),
            }
        }
    }
    // S9: the embedded cylinder 10 m from the origin, turned 30 deg about Z and 0 about the axis
    {
        let o = [10000., -7000., 3000.];
        let rot = [0., 0., 30.];
        let mut d = Document::new();
        let sp0 = rect(&mut d, o, rot, [0., 0.], [40., 40.]);
        let plate = d.extrude(sp0, 4.).unwrap();
        let sc = circle(&mut d, o, rot, [0., 0.], 5.);
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, 12.).unwrap().0;
        let r = d.pattern(cyl, lin(Axis::Z, 20., 2)).unwrap();
        part(&mut d, r);
        let l = "S9_far_turned_cyl_embed_h12_orig";
        let (cs, sn) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
        if let Some(h) = make(out, l, radial_hole(&mut d, r, [o[0] + 5. * cs, o[1] + 5. * sn, o[2] + 8.], [cs, sn, 0.], false, 5.5)) {
            states(out, l, &d, r, h, &|doc| doc.set_pattern(r, lin(Axis::Z, 12., 2)));
        }
        // and a boss wall case far and turned, Centre on copy 2 (pattern along world Y? no: along the turned edge is not available; use Mirror across a plane parallel? skipped)
    }
    // S10: Hole on a copy, then a Shell after it: body figures on both trees (made state only, no join)
    {
        let mut d = Document::new();
        let (_, b) = plate_boss_y(&mut d);
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let l = "S10_hole_copy2_then_shell";
        if let Some(h) = make(out, l, flat_hole(&mut d, r, [-20., 5., 20.], UP, "centre", [0., 0.])) {
            match d.shell(h, 1., Some(FacePick { point: [0., 0., 0.], normal: [0., 0., -1.] })) {
                Some(sh) => {
                    out.push(format!("{l}\thole\t{}", measure(&d, r, h)));
                    out.push(format!("{l}\tshell_vs_plain\t{}", measure(&d, r, sh)));
                    states(out, l, &d, r, sh, &|doc| doc.set_pattern(r, lin(Axis::Y, 10., 2)));
                }
                None => out.push(format!("{l}\tmade\tSHELL_REFUSED")),
            }
        }
    }
}

// S1 detail: radial holes on cylinders repeated by a turn, with controls; writes the made document when it can
fn s1(out: &mut Vec<String>, dir: &str) {
    let cases: Vec<(&str, f64, PatternKind, P3, P3)> = vec![
        ("circ6_R12_gap2_copy2", 12., PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }, [6. + 2.5, 10.392305 + 4.330127, 5.], [0.5, 0.866025, 0.]),
        ("circ6_R12_gap2_orig", 12., PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }, [17., 0., 5.], [1., 0., 0.]),
        ("circ6_R20_gap10_copy2", 20., PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }, [10. + 2.5, 17.320508 + 4.330127, 5.], [0.5, 0.866025, 0.]),
        ("circ6_R16_gap6_copy2", 16., PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 6 }, [8. + 2.5, 13.856406 + 4.330127, 5.], [0.5, 0.866025, 0.]),
        ("circ3_120deg_R12_copy2", 12., PatternKind::Circular { axis: Axis::Z, center: [0.; 3], angle: 360., count: 3 }, [-6. - 2.5, 10.392305 + 4.330127, 5.], [-0.5, 0.866025, 0.]),
        ("lin_x_gap0.5_copy2", -100., PatternKind::Linear { axis: Axis::X, spacing: 10.5, count: 2 }, [10.5, 5., 5.], [0., 1., 0.]),
    ];
    for (l, rr, kind, pt, n) in cases {
        let mut d = Document::new();
        let s = if rr > 0. { circle(&mut d, [0.; 3], [0.; 3], [rr, 0.], 5.) } else { circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.) };
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, kind).unwrap();
        let l = format!("S1x_{l}");
        match radial_hole(&mut d, r, pt, n, false, 5.) {
            Ok(h) => {
                assert!(d.set_hole(h, 2., Some(3.)));
                out.push(format!("{l}\tmade\t{}\tids r={r} h={h}", measure(&d, r, h)));
                std::fs::write(format!("{dir}/{l}.solid.unchecked"), d.to_json()).unwrap();
            }
            Err(e) => out.push(format!("{l}\tmade\tMAKE_ERR {e}")),
        }
    }
}

fn load(out: &mut Vec<String>, file: &str, base: ItemId, root: ItemId) {
    let text = std::fs::read_to_string(file).unwrap();
    match Document::from_json(&text) {
        Ok(d) => {
            let same = d.to_json() == text;
            out.push(format!("{file}\topened\t{}\tbytes_same={same}", measure(&d, base, root)));
        }
        Err(e) => out.push(format!("{file}\tOPEN_ERR {e:?}")),
    }
}

// Item 7: a Hole and a Sketch on copy 2, the repeat renamed and then deleted alone; save
fn removed(out: &mut Vec<String>, dir: &str) {
    let mut d = Document::new();
    let (_, b) = plate_boss_y(&mut d);
    let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
    part(&mut d, r);
    let h = flat_hole(&mut d, r, [-20., 5., 20.], UP, "centre", [0., 0.]).unwrap();
    let e = square_on(&mut d, h, [-17., 8., 20.], UP, 1., 1., 2., CombineMode::Union).unwrap();
    let renamed = d.rename(r, "Boss Row");
    out.push(format!("renamed={renamed:?} r={r} h={h} e={e}"));
    let del = d.delete_rows(&[r], &std::collections::HashSet::new());
    out.push(format!("delete={:?}", del.as_ref().map(|x| x.1.clone())));
    let text = d.to_json();
    std::fs::write(format!("{dir}/removed-repeat.solid.unchecked"), &text).unwrap();
    let h0 = d.build_history(e, &mut MeshEngine::new(), &|| false).unwrap();
    let mut rs: Vec<_> = h0.rows.iter().filter_map(|(&id, r)| r.reason().map(|s| format!("{id}: {s}"))).collect();
    rs.sort();
    out.push(format!("reasons\t{}", rs.join(" || ")));
    for it in d.items() { for n in it.pick_names.iter().flatten() { out.push(format!("pick\t{}\t{}\tfixed_to={:?}", it.name, d.pick_description(n), n.fixed_to)); } }
}

fn reasons(out: &mut Vec<String>, file: &str, root: ItemId) {
    let text = std::fs::read_to_string(file).unwrap();
    match Document::from_json(&text) {
        Ok(d) => {
            out.push(format!("opened bytes_same={}", d.to_json() == text));
            let h0 = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
            let mut rs: Vec<_> = h0.rows.iter().filter_map(|(&id, r)| r.reason().map(|s| format!("{id}: {s}"))).collect();
            rs.sort();
            out.push(format!("reasons\t{}", rs.join(" || ")));
            for it in d.items() { for n in it.pick_names.iter().flatten() { out.push(format!("pick\t{}\t{}", it.name, d.pick_description(n))); } }
        }
        Err(e) => out.push(format!("OPEN_ERR {e:?}")),
    }
}

// The changelog's barejoin1 example: a radial Hole 7 mm up a 10 mm cylinder (upper end, 3 mm), marked and unmarked
fn bare(out: &mut Vec<String>) {
    for strip in [false, true] {
        let mut d = Document::new();
        let s = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, lin(Axis::Z, 20., 2)).unwrap();
        let l = format!("B_radial_upper3_orig_unmarked={strip}");
        if let Some(h) = make(out, &l, radial_hole(&mut d, r, [5., 0., 7.], [1., 0., 0.], true, 3.)) {
            let text = if strip { strip_marks(&d.to_json()) } else { d.to_json() };
            let n = text.matches("fixed_to").count();
            let u = Document::from_json(&text).unwrap();
            if let Some(dir) = std::env::var_os("DN_SAVE") { std::fs::write(std::path::Path::new(&dir).join(format!("bare-{strip}.solid.unchecked")), &text).unwrap(); }
            out.push(format!("{l}\tids\tr={r} h={h}"));
            states(out, &format!("{l}_marks{n}"), &u, r, h, &|doc| doc.set_pattern(r, lin(Axis::Z, 10., 2)));
        }
    }
}

// Starting documents for the windows
fn stocks(out: &mut Vec<String>, dir: &str) {
    // cyl_embed_h12 (radial on the original), spacing 20 -> 12
    {
        let mut d = Document::new();
        let sp0 = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [40., 40.]);
        let plate = d.extrude(sp0, 4.).unwrap();
        let sc = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let cyl = d.extrude_on_body(CombineMode::Union, plate, sc, 12.).unwrap().0;
        let r = d.pattern(cyl, lin(Axis::Z, 20., 2)).unwrap();
        part(&mut d, r);
        let h = radial_hole(&mut d, r, [5., 0., 8.], [1., 0., 0.], false, 5.5).unwrap();
        std::fs::write(format!("{dir}/w_cyl_embed_h12.solid.unchecked"), d.to_json()).unwrap();
        out.push(format!("w_cyl_embed_h12\tbase={r}\thole={h}\t{}", measure(&d, r, h)));
    }
    // stock wall, Centre on copy 2, spacing 20 -> 10
    {
        let mut d = Document::new();
        let plate = { let s = rect(&mut d, [0.; 3], [0.; 3], [0., 0.], [100., 100.]); d.extrude(s, 10.).unwrap() };
        let wall = square_on(&mut d, plate, [-35.5, 0., 10.], UP, 29., 100., 20., CombineMode::Union).unwrap();
        let s3 = rect(&mut d, [0., 0., 10.], [0.; 3], [-20., -15.], [10., 10.]);
        let b = d.extrude_on_body(CombineMode::Union, wall, s3, 10.).unwrap().0;
        let r = d.pattern(b, lin(Axis::Y, 20., 2)).unwrap();
        part(&mut d, r);
        let h = flat_hole(&mut d, r, [-18., 5., 20.], UP, "centre", [0., 0.]).unwrap();
        std::fs::write(format!("{dir}/w_stock_wall.solid.unchecked"), d.to_json()).unwrap();
        out.push(format!("w_stock_wall\tbase={r}\thole={h}\t{}", measure(&d, r, h)));
    }
    // mirror cut 2 mm, radial on the Mirror's copy, Keep original false -> true
    {
        let mut d = Document::new();
        let s = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
        let c = d.extrude(s, 10.).unwrap();
        let r = d.mirror_with_mode(c, Plane3::Xy, 10., false, true).unwrap();
        let sc = rect(&mut d, [0., 0., 18.], [0.; 3], [0., 0.], [20., 20.]);
        let cut = d.extrude_on_body(CombineMode::Cut, r, sc, 5.).unwrap().0;
        let h = radial_hole(&mut d, cut, [5., 0., 14.], [1., 0., 0.], false, 4.).unwrap();
        std::fs::write(format!("{dir}/w_mirror_cut2mm.solid.unchecked"), d.to_json()).unwrap();
        out.push(format!("w_mirror_cut2mm\tbase={cut}\thole={h}\t{}", measure(&d, cut, h)));
    }
    // item 8: plate, three bosses by a Linear Pattern, a Hole by Centre on the last boss
    {
        let mut d = Document::new();
        let (_, b) = plate_boss_y(&mut d);
        let r = d.pattern(b, lin(Axis::X, 20., 3)).unwrap();
        part(&mut d, r);
        let h = flat_hole(&mut d, r, [20., -15., 20.], UP, "centre", [0., 0.]).unwrap();
        std::fs::write(format!("{dir}/w_three_bosses.solid.unchecked"), d.to_json()).unwrap();
        out.push(format!("w_three_bosses\tbase={r}\thole={h}\t{}", measure(&d, r, h)));
    }
}

fn figures(doc: &Document, root: ItemId) -> String {
    match build_all(doc, root) {
        Ok((m, f)) => format!("vol={:.6}\texact={}\tbox={:?}\tfaults={:?}", m.volume, m.exact, m.exact_bounds.map(|b| b.map(|p| p.map(|x| (x * 1e6).round() / 1e6))), f),
        Err(e) => format!("ERR {e}"),
    }
}

// Item 6: a D-shaft whose flat-to-cylinder edge is chamfered (the chain builds it), mirrored with Keep;
// a Hole by Centre on the copy's top cap; then the Mirror moved so the copies join.
fn chain(out: &mut Vec<String>) {
    let mut d = Document::new();
    let s = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
    let c = d.extrude(s, 20.).unwrap();
    let sc = rect(&mut d, [0., 0., 20.], [0.; 3], [5., 0.], [4., 20.]);
    let cut = d.extrude_on_body(CombineMode::Cut, c, sc, -20.).unwrap().0; // flat at x = 3
    let ch = d.chamfer(cut, 0.5, vec![[3., 4., 10.]]);
    let Some(ch) = ch else { out.push("C\tchamfer refused".into()); return };
    out.push(format!("C_chamfer\t{}", figures(&d, ch)));
    let r = d.mirror_with_mode(ch, Plane3::Yz, -8., true, true).unwrap();
    out.push(format!("C_mirror\t{}", figures(&d, r)));
    // the copy's top cap: copy centred at x = -16
    let m = build_all(&d, r).unwrap().0;
    let at = FacePick { point: [-16., 0., 20.], normal: UP };
    let r2 = m.face_at(at.point, UP).map(|fi| m.face_name(fi as usize).cloned());
    out.push(format!("C_copy_cap_face\t{:?}", r2.as_ref().map(|n| n.as_ref().map(|n| n.description.clone()))));
    if let Some(Some(name)) = r2 {
        if let Some((hit, name)) = m.anchored_hole_entry(&name, at) {
            let h = d.hole(r, 2., Some(2.), hit).unwrap();
            let mut name = name;
            if let Some(hp) = HolePlacement::new(&m, solid_engine::placement_matrix([0.; 3], [0.; 3]), hit, Some(&name)) {
                if let Ok((cp, cn)) = hp.centred() { d.set_hole_pick(h, cp); name = cn; }
            }
            d.set_pick_names(h, vec![Some(name)]);
            out.push(format!("C_hole_made\t{}\t{}", measure(&d, r, h), figures(&d, h)));
            let mut e = Document::from_json(&d.to_json()).unwrap();
            assert!(e.set_mirror(r, Plane3::Yz, -5., true)); // copy centred at x = -10, the two touch at x = -5
            out.push(format!("C_hole_join\t{}\t{}", measure(&e, r, h), figures(&e, h)));
            out.push(format!("C_mirror_join\t{}", figures(&e, r)));
        } else { out.push("C\tanchored None".into()); }
    }
}

// The changelog's examples
fn cl(out: &mut Vec<String>) {
    // two 10 mm cylinders, radial Hole 5 mm up the second, spacing 20 -> 10
    let mut d = Document::new();
    let s = circle(&mut d, [0.; 3], [0.; 3], [0., 0.], 5.);
    let c = d.extrude(s, 10.).unwrap();
    let r = d.pattern(c, lin(Axis::Z, 20., 2)).unwrap();
    if let Some(h) = make(out, "CL_two_cyl_5up_second", radial_hole(&mut d, r, [5., 0., 25.], [1., 0., 0.], false, 5.)) {
        states(out, "CL_two_cyl_5up_second", &d, r, h, &|doc| doc.set_pattern(r, lin(Axis::Z, 10., 2)));
    }
    // three-boss pattern 20 -> 10, centred Hole on the last boss
    let mut d = Document::new();
    let (_, b) = plate_boss_y(&mut d);
    let r = d.pattern(b, lin(Axis::X, 20., 3)).unwrap();
    part(&mut d, r);
    if let Some(h) = make(out, "CL_three_boss_last", flat_hole(&mut d, r, [20., -15., 20.], UP, "centre", [0., 0.])) {
        states(out, "CL_three_boss_last", &d, r, h, &|doc| doc.set_pattern(r, lin(Axis::X, 10., 3)));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut out = vec![];
    match args.get(1).map(String::as_str) {
        Some("item3") => item3(&mut out),
        Some("item5") => item5(&mut out),
        Some("removed") => removed(&mut out, &args[3]),
        Some("reasons") => reasons(&mut out, &args[3], args[4].parse().unwrap()),
        Some("bare") => bare(&mut out),
        Some("stocks") => stocks(&mut out, &args[3]),
        Some("chain") => chain(&mut out),
        Some("cl") => cl(&mut out),
        Some("s1") => s1(&mut out, &args[3]),
        Some("load") => load(&mut out, &args[3], args[4].parse().unwrap(), args[5].parse().unwrap()),
        other => panic!("unknown {other:?}"),
    }
    let text = out.join("\n") + "\n";
    std::fs::write(&args[2], &text).unwrap();
    print!("{text}");
}
