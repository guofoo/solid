//! Rectangle less a crossing disk. Split at every change of boundary so the
//! same material intervals supply the fill, the cut query and the area.
use super::{Outline, Profile, P2};

pub(super) struct Notch {
    pub triangles: Vec<[P2; 3]>,
    pub area: f64,
}

pub(super) fn notch(profile: &Profile) -> Option<Notch> {
    let (
        plate,
        Outline::Circle {
            center: [cx, cy],
            radius: r,
        },
    ) = profile.edge_hole()?
    else {
        return None;
    };
    let [lo, hi] = plate.bounds();
    let (cx, cy, r) = (*cx, *cy, *r);
    let span = |x: f64| (r * r - (x - cx).powi(2)).max(0.).sqrt();
    let mut cuts = vec![lo[0], hi[0]];
    let n = super::tolerance().segments(r, std::f64::consts::PI).max(36);
    cuts.extend((0..=n).map(|i| cx + r * (std::f64::consts::PI * i as f64 / n as f64).cos()));
    for y in [lo[1], hi[1]] {
        if (y - cy).abs() < r {
            let dx = (r * r - (y - cy).powi(2)).sqrt();
            cuts.extend([cx - dx, cx + dx]);
        }
    }
    cuts.retain(|x| *x >= lo[0] && *x <= hi[0]);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let primitive = |x: f64| {
        let d = (x - cx).clamp(-r, r);
        0.5 * (d * span(x) + r * r * (d / r).asin())
    };
    let clamp = |y: f64| y.clamp(lo[1], hi[1]);
    let mut out = Notch {
        triangles: Vec::new(),
        area: 0.,
    };
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mid = (a + b) * 0.5;
        let dx = b - a;
        let bound_integral = |sign: f64| {
            let y = cy + sign * span(mid);
            if y <= lo[1] || y >= hi[1] {
                dx * clamp(y)
            } else {
                dx * cy + sign * (primitive(b) - primitive(a))
            }
        };
        out.area += dx * (hi[1] - lo[1]) - (bound_integral(1.) - bound_integral(-1.));
        for (ya, yb, ta, tb) in [
            (lo[1], lo[1], clamp(cy - span(a)), clamp(cy - span(b))),
            (clamp(cy + span(a)), clamp(cy + span(b)), hi[1], hi[1]),
        ] {
            if tb > yb {
                out.triangles.push([[a, ya], [b, yb], [b, tb]]);
            }
            if ta > ya {
                out.triangles.push([[a, ya], [b, tb], [a, ta]]);
            }
        }
    }
    Some(out)
}
