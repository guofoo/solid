
// ---------------- Review Y probes (appended in a private copy) ----------------
fn ry_state(d: &Document, s: ItemId) -> (usize, Vec<u32>) {
    let st = d.sketch_state(s).unwrap();
    (st.freedom, st.redundant.clone())
}

/// Every refused cell of the table, by name and the words the person reads.
#[test]
fn review_y_refused_cells() {
    let mut n = 0;
    for &(pair, holds, edit) in &cells() {
        let mut b = match build(pair, holds) { Ok(b) => b, Err(e) => { eprintln!("RY BUILD-FAIL {pair:?} {holds:?}: {e}"); continue } };
        let s = b.s;
        let (point, size, other) = (b.point, b.size, b.hold_relations[1].or(b.hold_relations[0]));
        let far = {
            let k = b.curves[1];
            match curve(&b.d, s, k).unwrap() {
                Curve::Line { a, b: e } | Curve::Arc { start: a, end: e, .. } => {
                    let (pa, pe) = (xy(&b.d, s, a), xy(&b.d, s, e));
                    if (pa[0] - T[0]).hypot(pa[1] - T[1]) > (pe[0] - T[0]).hypot(pe[1] - T[1]) { a } else { e }
                }
                Curve::Circle { center, .. } => center,
            }
        };
        let r: Result<(), String> = match edit {
            Edit::OtherDeleted => match other { Some(k) => if b.d.sketch_unconstrain(s, k) { Ok(()) } else { Err("not deleted".into()) }, None => continue },
            Edit::PointDeleted => b.d.sketch_remove_points(s, &[point]),
            Edit::SizeChanged => b.d.sketch_set_dimension(s, size, 12.),
            Edit::Dragged => { let at = xy(&b.d, s, far); b.d.sketch_move_point(s, far, [at[0] + 1.5, at[1] + 2.]) }
        };
        if let Err(why) = r { n += 1; eprintln!("RY REFUSED {:?}+{:?} {:?}/{:?} {edit:?}: {why}", pair.0, pair.1, holds[0], holds[1]); }
    }
    eprintln!("RY refused total {n}");
}

/// Freedoms against the equivalent sketch said with a plain Tangent and Point on rows, before
/// and after the other row that named the point is deleted, each after a save and reopen.
#[test]
fn review_y_freedoms_against_control() {
    let holds = [Hold::Nothing, Hold::End, Hold::PointOn, Hold::Coincident, Hold::ZeroDistance, Hold::Midpoint];
    let (mut ok, mut bad) = (0, 0);
    for pair in PAIRS {
        for h0 in holds { for h1 in holds {
            if !possible(pair.0, h0) || !possible(pair.1, h1) { continue; }
            let Ok(b) = build(pair, [h0, h1]) else { eprintln!("RY build fail {pair:?} {h0:?} {h1:?}"); continue };
            let s = b.s;
            let reopen = |d: &Document| Document::from_json(&d.to_json()).unwrap();
            let t = reopen(&b.d);
            let (ft, rt) = ry_state(&t, s);
            // Control: plain Tangent and a Point on for each curve the point is not held on otherwise.
            let mut c = reopen(&b.d);
            assert!(c.sketch_unconstrain(s, b.tangent));
            let mut add = vec![Tangent(b.curves[0], b.curves[1])];
            for i in 0..2 { if [h0, h1][i] == Hold::Nothing { add.push(PointOn(b.point, b.curves[i])); } }
            let cr = c.sketch_constrain_many(s, &add);
            let c = reopen(&c);
            let (fc, rc) = ry_state(&c, s);
            let line = format!("{:?}+{:?} {h0:?}/{h1:?}: tangent-at {ft} {rt:?}; control {fc} {rc:?} {:?}", pair.0, pair.1, cr.as_ref().err());
            if ft != fc || !rt.is_empty() { bad += 1; eprintln!("RY FREEDOM-DIFF {line}"); } else { ok += 1; eprintln!("RY freedom {line}"); }
            // Delete the other row(s); save, reopen; is the point still on both curves, and the freedom the same?
            for i in 0..2 {
                let Some(k) = b.hold_relations[i] else { continue };
                let mut d = reopen(&b.d);
                if !d.sketch_unconstrain(s, k) { eprintln!("RY could not delete {k}"); continue; }
                let d = reopen(&d);
                let (fd, rd) = ry_state(&d, s);
                let held = tangents_true(&d, s);
                let mut c2 = reopen(&b.d);
                c2.sketch_unconstrain(s, b.tangent);
                c2.sketch_unconstrain(s, k);
                let mut add = vec![Tangent(b.curves[0], b.curves[1])];
                for j in 0..2 { if [h0, h1][j] == Hold::Nothing || j == i { add.push(PointOn(b.point, b.curves[j])); } }
                let cr2 = c2.sketch_constrain_many(s, &add);
                let c2 = reopen(&c2);
                let (fc2, rc2) = ry_state(&c2, s);
                // Then a drag of the point itself: it must stay on both curves.
                let mut dd = reopen(&d);
                let at = xy(&dd, s, b.point);
                let dr = dd.sketch_move_point(s, b.point, [at[0] + 3., at[1] + 4.]);
                let dd = reopen(&dd);
                let dheld = tangents_true(&dd, s);
                let line = format!("{:?}+{:?} {h0:?}/{h1:?} delete hold {i}: {fd} {rd:?} held {held:?}; control {fc2} {rc2:?} {:?}; drag {:?} held {dheld:?}", pair.0, pair.1, cr2.as_ref().err(), dr.as_ref().err());
                if fd != fc2 || !rd.is_empty() || held.is_err() || dheld.is_err() { bad += 1; eprintln!("RY DELETE-DIFF {line}"); } else { ok += 1; eprintln!("RY delete {line}"); }
            }
        }}
    }
    eprintln!("RY freedoms: {ok} same, {bad} differ");
}
