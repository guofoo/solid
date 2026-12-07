
// ---------------------------------------------------------------- review AG, fifth read (private)
fn ag5_block_with(circles: &[[f64; 2]]) -> (Document, ItemId, ItemId, ItemId, ItemId) {
    // Sketch 1 rect 100 x 40 (x -50..50, y -20..20), Extrude 1 20 high; Sketch 2 circles r5 on
    // the front line (y -20), Extrude 2 40 high; Cut 1 = Extrude 1 - Extrude 2.
    let mut d = Document::new();
    let s1 = d.add_sketch(Plane::Xy);
    d.sketch_add(s1, Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(Plane::Xy);
    for c in circles { d.sketch_add(s2, Outline::Circle { center: *c, radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    (d, s1, s2, e2, cut)
}
fn ag5_fillet(d: &mut Document, body: ItemId, at: [f64; 3]) -> ItemId {
    let n = ag3_name(d, body, at);
    eprintln!("  picked {} ends {:?}", n.description, n.ends.iter().map(|e| e.iter().map(|f| format!("{}:{}{:?}", f.item, f.role, f.curve)).collect::<Vec<_>>()).collect::<Vec<_>>());
    let f = d.fillet(body, 1., vec![at]).unwrap();
    d.set_pick_names(f, vec![Some(n)]);
    f
}
fn ag5_front(d: &Document, body: ItemId) -> Vec<String> {
    let h = history(d); let m = h.rows[&body].mesh.clone().unwrap();
    let mut v: Vec<String> = (0..m.edge_info.len()).filter_map(|i| {
        let n = m.edge_name(i)?; if n.description.contains("front / top") || n.description.contains("Line 1 / end") || n.description.contains("end / Line 1") { Some(format!("{} {:.3}", n.description, m.edge_info[i].length)) } else { None } }).collect();
    v.sort(); v
}
fn ag5_circle_curves(d: &Document, s: ItemId) -> Vec<u32> {
    geometry(d, s).curves.iter().filter(|r| matches!(r.1, Curve::Circle { .. })).map(|r| r.0).collect()
}

#[test]
fn ag5_two_circles_one_deleted() {
    for (tag, at) in [("middle", [0., -20., 20.]), ("left", [-40., -20., 20.])] {
        let (mut d, _s1, s2, _e2, cut) = ag5_block_with(&[[-20., -20.], [20., -20.]]);
        let f = ag5_fillet(&mut d, cut, at);
        let _ = f;
        ag3_report(&d, &format!("TC0 {tag} piece, two circles"));
        eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
        ag3_save(&mut d, &format!("tc0-{tag}.solid"));
        let cs = ag5_circle_curves(&d, s2);
        eprintln!("  circles {cs:?}; deleting the left one (first)");
        // the circle at x -20
        let g = geometry(&d, s2);
        let left = *cs.iter().find(|c| matches!(crv(&g, **c), Curve::Circle { center, .. } if pt(&g, center)[0] < 0.)).unwrap();
        d.sketch_remove_curve(s2, left).unwrap();
        ag3_report(&d, &format!("TC1 {tag} piece, the left circle deleted"));
        eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
        ag3_save(&mut d, &format!("tc1-{tag}-left-circle-deleted.solid"));
    }
}

#[test]
fn ag5_rectangle_drawn_again() {
    for (tag, centre, size) in [("same", [0., 0.], [100., 40.]), ("larger", [0., 0.], [140., 40.]), ("elsewhere", [10., 0.], [100., 40.])] {
        let (mut d, s1, _s2, _e2, cut) = ag5_block_with(&[[0., -20.]]);
        ag5_fillet(&mut d, cut, [-30., -20., 20.]);
        ag3_report(&d, &format!("RR0 the left piece, one circle at x 0 ({tag})"));
        eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
        let lines: Vec<u32> = geometry(&d, s1).curves.iter().map(|r| r.0).collect();
        for c in lines { d.sketch_remove_curve(s1, c).unwrap(); }
        d.sketch_add(s1, Outline::Rect { center: centre, size }).unwrap();
        ag3_report(&d, &format!("RR1 the rectangle deleted and drawn again: {tag} {centre:?} {size:?}"));
        eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
        ag3_save(&mut d, &format!("rr1-{tag}.solid"));
    }
    // The same as a drag (the left line moved to x -70): said?
    let (mut d, s1, _s2, _e2, cut) = ag5_block_with(&[[0., -20.]]);
    ag5_fillet(&mut d, cut, [-30., -20., 20.]);
    let g = geometry(&d, s1);
    for (id, at) in g.points.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>() {
        if at[0] < 0. { d.sketch_move_point(s1, id, [-70., at[1]]).unwrap(); }
    }
    ag3_report(&d, "RD1 the left line dragged to x -70 (the same part as 'larger')");
    eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
    ag3_save(&mut d, "rd1-dragged.solid");
}

#[test]
fn ag5_lines_drawn_again() {
    // The left piece (left side .. the circle's wall); the left line, then also the circle, drawn again.
    let (mut d, s1, s2, _e2, cut) = ag5_block_with(&[[0., -20.]]);
    ag5_fillet(&mut d, cut, [-30., -20., 20.]);
    let g = geometry(&d, s1);
    let left = g.curves.iter().find(|r| matches!(r.1, Curve::Line { a, b } if pt(&g, a)[0] < 0. && pt(&g, b)[0] < 0.)).unwrap().0;
    redraw(&mut d, s1, left, false).unwrap();
    ag3_report(&d, "LD1 the left line drawn again");
    eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
    ag3_save(&mut d, "ld1-left-line.solid");
    let c = ag5_circle_curves(&d, s2)[0];
    redraw(&mut d, s2, c, false).unwrap();
    ag3_report(&d, "LD2 and the circle drawn again");
    eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
    ag3_save(&mut d, "ld2-left-line-and-circle.solid");
    // By trim, a fresh part
    let (mut d, s1, _s2, _e2, cut) = ag5_block_with(&[[0., -20.]]);
    ag5_fillet(&mut d, cut, [-30., -20., 20.]);
    let g = geometry(&d, s1);
    let left = g.curves.iter().find(|r| matches!(r.1, Curve::Line { a, b } if pt(&g, a)[0] < 0. && pt(&g, b)[0] < 0.)).unwrap().0;
    let r = redraw(&mut d, s1, left, true);
    ag3_report(&d, &format!("LD3 the left line trimmed away and drawn again ({r:?})"));
    eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
    // Every line of the profile drawn again, one by one
    let (mut d, s1, _s2, _e2, cut) = ag5_block_with(&[[0., -20.]]);
    ag5_fillet(&mut d, cut, [-30., -20., 20.]);
    let lines: Vec<u32> = geometry(&d, s1).curves.iter().map(|r| r.0).collect();
    for l in lines { let r = redraw(&mut d, s1, l, false); if r.is_err() { eprintln!("  redraw {l}: {r:?}"); } }
    ag3_report(&d, "LD4 every line of the profile drawn again");
    eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
    ag3_save(&mut d, "ld4-every-line.solid");
    // The circle replaced by two arcs (the same circle)
    let (mut d, _s1, s2, _e2, cut) = ag5_block_with(&[[0., -20.]]);
    ag5_fillet(&mut d, cut, [-30., -20., 20.]);
    let c = ag5_circle_curves(&d, s2)[0];
    d.sketch_remove_curve(s2, c).unwrap();
    let r = d.sketch_add_path(s2, [-5., -20.], &[Segment::Arc { through: [0., -15.], to: [5., -20.] }, Segment::Arc { through: [0., -25.], to: [-5., -20.] }], &[]);
    ag3_report(&d, &format!("LD5 the circle drawn again as two arcs ({:?})", r.as_ref().map(|_| ())));
    eprintln!("  front top edges: {:?}", ag5_front(&d, cut));
    ag3_save(&mut d, "ld5-two-arcs.solid");
}

#[test]
fn ag5_suppressed() {
    let (mut d, _s1, _s2, e2, cut) = ag5_block_with(&[[0., -20.]]);
    ag5_fillet(&mut d, cut, [-30., -20., 20.]);
    let a = d.set_suppressed(cut, true);
    let b = d.set_suppressed(e2, true);
    ag3_report(&d, &format!("SU1 Cut 1 suppressed ({a}), Extrude 2 suppressed ({b})"));
    ag3_save(&mut d, "su1.solid");
}
