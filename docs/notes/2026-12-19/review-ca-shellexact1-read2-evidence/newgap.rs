pub(crate) fn newgap(k: &Kernel, b: &Body, e: EdgeId, f: FaceId) -> Option<f64> {
    use makepad_csg_brep::math::Point2;
    use makepad_csg_brep::topology::edgeuse::p1 as eu1;

    let c3 = edge::curve(b, e).ok()??;
    let at_curve=|t|{ CALLS.with(|x|x.set(x.get()+1));c3.evaluate_point(k,t) };
    let ivl3 = edge::interval(b, e).ok()?;
    let surf = b.face(f).ok()?.surface.as_ref()?;
    let (lo3, hi3) = (ivl3.min(), ivl3.max());
    if !(lo3.is_finite() && hi3.is_finite() && hi3 > lo3) {
        return None;
    }

    let p0 = at_curve(lo3).ok()?;
    let p1 = at_curve(hi3).ok()?;
    let ab = p1 - p0;
    let len2 = ab.dot(ab);
    let straight = len2 > 1e-24
        && (1..8).all(|i| {
            let t = lo3 + (hi3 - lo3) * i as f64 / 8.0;
            at_curve(t).is_ok_and(|q| {
                let s = ((q - p0).dot(ab) / len2).clamp(0.0, 1.0);
                q.distance(p0 + ab * s) < 1e-12
            })
        });

    const N: usize = 64;
    let samples_3d: Vec<Point3> = if straight {
        Vec::new()
    } else {
        (0..=N)
            .map(|i| at_curve(lo3 + (hi3 - lo3) * i as f64 / N as f64))
            .collect::<Result<Vec<_>, _>>()
            .ok()?
    };

    let golden = |ps: Point3, mut a: f64, mut c: f64| -> Option<f64> {
        for _ in 0..80 {
            if c - a <= 1e-14 * (1.0 + a.abs().max(c.abs())) {
                break;
            }
            let m1 = a + (c - a) * 0.381_966_011_250_105_1;
            let m2 = c - (c - a) * 0.381_966_011_250_105_1;
            let d1 = ps.distance(at_curve(m1).ok()?);
            let d2 = ps.distance(at_curve(m2).ok()?);
            if d1 <= d2 {
                c = m2;
            } else {
                a = m1;
            }
        }
        Some(ps.distance(at_curve(0.5 * (a + c)).ok()?))
    };

    let dist_to_c3 = |ps: Point3| -> Option<f64> {
        if straight {
            let s = ((ps - p0).dot(ab) / len2).clamp(0.0, 1.0);
            return Some(ps.distance(p0 + ab * s));
        }
        let (best_i, _) = samples_3d
            .iter()
            .enumerate()
            .map(|(i, q)| (i, ps.distance(*q)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let at = |j: usize| lo3 + (hi3 - lo3) * j as f64 / N as f64;
        // On a closed (or nearly closed) edge, sample 0 and sample N coincide or lie close, so
        // picking either end must refine both [0, 1] and [N-1, N] rather than only one side.
        let mut best = golden(ps, at(best_i.saturating_sub(1)), at((best_i + 1).min(N)))?;
        if best_i == 0 {
            best = best.min(golden(ps, at(N - 1), at(N))?);
        } else if best_i == N {
            best = best.min(golden(ps, at(0), at(1))?);
        }
        Some(best.min(ps.distance(p0)).min(ps.distance(p1)))
    };

    let mut max_gap: Option<f64> = None;
    for &eu in &b.edge(e).ok()?.edgeuses {
        let Ok(Some(fu)) = eu1::faceuse(b, eu) else { continue };
        if b.faceuse(fu).ok()?.face != Some(f) {
            continue;
        }
        let Some(uvc) = b.edgeuse(eu).ok()?.uv_trim_curve.as_ref() else { continue };
        let uivl = uvc.natural_interval();
        let knots = uvc
            .knots(k, Some(&uivl))
            .map(|(ks, _)| ks)
            .ok()
            .filter(|ks| ks.len() >= 2)
            .unwrap_or_else(|| vec![uivl.min(), uivl.max()]);
        for pair in knots.windows(2) {
            let (a, b_end) = (pair[0], pair[1]);
            if !(b_end > a) {
                continue;
            }
            for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let tu = a + (b_end - a) * frac;
                let uv = uvc.evaluate_point(k, tu).ok()?;
                let ps = surf.evaluate_point(k, Point2::new(uv.x, uv.y)).ok()?;
                let d = dist_to_c3(ps)?;
                if !d.is_finite() {
                    return None;
                }
                max_gap = Some(max_gap.map_or(d, |g| g.max(d)));
            }
        }
    }
    max_gap
}
