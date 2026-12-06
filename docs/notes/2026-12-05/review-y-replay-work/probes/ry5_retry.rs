
// ---------------- Review Y replay probes (appended in a private copy) ----------------
fn ry5_pose(d: &Document, s: ItemId) -> Vec<(u32, P2)> { let mut v = geometry(d, s).points; v.sort_by_key(|r| r.0); v }
fn ry5_diff(a: &[(u32, P2)], b: &[(u32, P2)]) -> f64 {
    let mut m: f64 = 0.;
    for (id, p) in a { match b.iter().find(|r| r.0 == *id) { Some(q) => m = m.max((p[0] - q.1[0]).abs()).max((p[1] - q.1[1]).abs()), None => return f64::INFINITY } }
    m
}
fn ry5_centre(d: &Document, s: ItemId, k: u32) -> Option<P2> {
    match curve(d, s, k)? { Curve::Circle { center, .. } | Curve::Arc { center, .. } => Some(xy(d, s, center)), _ => None }
}
/// +1 external contact (centres on opposite sides of the point), -1 internal, 0 not two rounds.
fn ry5_side(d: &Document, s: ItemId, b: &Built) -> i32 {
    let (Some(c0), Some(c1)) = (ry5_centre(d, s, b.curves[0]), ry5_centre(d, s, b.curves[1])) else { return 0 };
    let p = xy(d, s, b.point);
    let dot = (c0[0] - p[0]) * (c1[0] - p[0]) + (c0[1] - p[1]) * (c1[1] - p[1]);
    if dot < 0. { 1 } else { -1 }
}

#[test]
fn ry5_retry() {
    use std::sync::atomic::Ordering::Relaxed;
    let holds = [Hold::Nothing, Hold::End, Hold::PointOn, Hold::Coincident, Hold::ZeroDistance, Hold::Midpoint];
    let steps: [[f64; 2]; 10] = [[3., 4.], [4., 3.], [-4., 3.], [1., 0.], [0., 5.], [8., 6.], [-10., 0.], [0., -15.], [20., 0.], [0.5, 0.5]];
    let (mut total, mut went_single, mut went_retry, mut rescued, mut lost, mut flips_retry, mut flips_fine, mut flips_single) = (0, 0, 0, 0, 0, 0, 0, 0);
    let mut worst_vs_fine: f64 = 0.;
    let mut max_to = [0usize; 3];
    let mut retried_nonround = 0;
    for pair in PAIRS { for h0 in holds { for h1 in holds {
        if !possible(pair.0, h0) || !possible(pair.1, h1) { continue; }
        let Ok(b) = build(pair, [h0, h1]) else { continue };
        let s = b.s;
        let rounds = ry5_centre(&b.d, s, b.curves[0]).is_some() && ry5_centre(&b.d, s, b.curves[1]).is_some();
        for variant in 0..4 {
            let mut d0 = Document::from_json(&b.d.to_json()).unwrap();
            if variant & 1 == 1 { let Some(k) = b.hold_relations[0].or(b.hold_relations[1]) else { continue }; d0.sketch_unconstrain(s, k); }
            if variant & 2 == 2 { d0.sketch_unconstrain(s, b.size); }
            let far = match curve(&d0, s, b.curves[1]).unwrap() {
                Curve::Circle { center, .. } => center,
                Curve::Line { a, b: e } | Curve::Arc { start: a, end: e, .. } => { let (pa, pe) = (xy(&d0, s, a), xy(&d0, s, e)); if (pa[0]-T[0]).hypot(pa[1]-T[1]) > (pe[0]-T[0]).hypot(pe[1]-T[1]) { a } else { e } }
            };
            let side0 = ry5_side(&d0, s, &b);
            for (which, p) in [("point", b.point), ("far", far)] {
                for step in steps {
                    total += 1;
                    let at = xy(&d0, s, p);
                    let to = [at[0] + step[0], at[1] + step[1]];
                    let tag = format!("{:?}+{:?} {h0:?}/{h1:?} v{variant} {which} by {step:?}", pair.0, pair.1);
                    // With the retry.
                    let mut d1 = Document::from_json(&d0.to_json()).unwrap();
                    solid_engine::RY_TO.store(0, Relaxed); solid_engine::RY_RETRY.store(0, Relaxed);
                    let r1 = d1.sketch_move_point(s, p, to);
                    let (n1, retried) = (solid_engine::RY_TO.load(Relaxed), solid_engine::RY_RETRY.load(Relaxed));
                    // Without it.
                    let mut d2 = Document::from_json(&d0.to_json()).unwrap();
                    solid_engine::RY_NORETRY.store(true, Relaxed);
                    solid_engine::RY_TO.store(0, Relaxed);
                    let r2 = d2.sketch_move_point(s, p, to);
                    let n2 = solid_engine::RY_TO.load(Relaxed);
                    solid_engine::RY_NORETRY.store(false, Relaxed);
                    // As a window drag would go if the pose followed the pointer: 64 small moves.
                    let mut d3 = Document::from_json(&d0.to_json()).unwrap();
                    let mut r3 = Ok(());
                    for i in 1..=64 { let f = i as f64 / 64.; let q = xy(&d3, s, p); let _ = q; r3 = d3.sketch_move_point(s, p, [at[0] + step[0] * f, at[1] + step[1] * f]); if r3.is_err() { break; } }
                    if retried > 0 && !rounds { retried_nonround += 1; }
                    let kind = if r1.is_ok() && r2.is_ok() { "both" } else if r1.is_ok() { "rescued" } else if r2.is_ok() { "LOST" } else { "neither" };
                    let k = match kind { "both" => 0, "rescued" => 1, _ => 2 };
                    max_to[k] = max_to[k].max(n1);
                    if r1.is_ok() { went_retry += 1; }
                    if r2.is_ok() { went_single += 1; }
                    if kind == "rescued" { rescued += 1; }
                    if kind == "LOST" { lost += 1; }
                    let (p1, p2, p3) = (ry5_pose(&d1, s), ry5_pose(&d2, s), ry5_pose(&d3, s));
                    let same_single = if kind == "both" { ry5_diff(&p1, &p2) } else { f64::NAN };
                    let vs_fine = if r1.is_ok() && r3.is_ok() { ry5_diff(&p1, &p3) } else { f64::NAN };
                    if kind == "rescued" && vs_fine.is_finite() { worst_vs_fine = worst_vs_fine.max(vs_fine); }
                    let (s1, s2, s3) = (ry5_side(&d1, s, &b), ry5_side(&d2, s, &b), ry5_side(&d3, s, &b));
                    if r1.is_ok() && s1 != side0 { flips_retry += 1; }
                    if r2.is_ok() && s2 != side0 { flips_single += 1; }
                    if r3.is_ok() && s3 != side0 { flips_fine += 1; }
                    let reach = { let q = xy(&d1, s, p); (q[0] - to[0]).hypot(q[1] - to[1]) };
                    let held = tangents_true(&Document::from_json(&d1.to_json()).unwrap(), s);
                    eprintln!("RY5 {tag}: {kind} to-calls retry {n1} single {n2} retried {retried} | single {:?} | retry {:?} | fine {:?} | same-as-single {same_single:e} vs-fine {vs_fine:e} side {side0}->{s1}/{s2}/{s3} reach {reach:e} held {:?}",
                        r2.as_ref().err(), r1.as_ref().err(), r3.as_ref().err(), held.err());
                }
            }
        }
    }}}
    eprintln!("RY5 total {total}: single went {went_single}, retry went {went_retry}, rescued {rescued}, lost {lost}; flips retry {flips_retry} single {flips_single} fine {flips_fine}; worst rescued vs fine {worst_vs_fine:e}; max to-calls both {} rescued {} refused {}; retried outside two rounds {retried_nonround}", max_to[0], max_to[1], max_to[2]);
}
