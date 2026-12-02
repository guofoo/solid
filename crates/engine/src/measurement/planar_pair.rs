//! A minimum between two bounded planar faces is attained on a boundary
//! of at least one face, including when their interiors overlap.
use super::trim::{Boundary, Region};
use super::*;

impl Region {
    pub(super) fn measure_region(&self, other: &Self) -> MeasuredGap {
        let p = self.nearest(self.origin);
        let mut best = Best::new([p, other.nearest(p)]);
        let parallel = norm2(cross(self.normal, other.normal)) < 1e-28;
        let mut complete = true;
        for (src, dst, reverse) in [(self, other, false), (other, self, true)] {
            for boundary in &src.boundaries {
                let compare = |[p, q]: Pair| if reverse { [q, p] } else { [p, q] };
                match *boundary {
                    Boundary::Segment([a, b]) => {
                        let [q, p] = dst.to_line(Line::edge(a, b));
                        best.consider(compare([p, q]));
                    }
                    Boundary::Circle { center, radius } => {
                        let mut consider = |p| best.consider(compare([p, dst.nearest(p)]));
                        consider(at(center, src.u, radius));
                        if parallel {
                            // A contained rim attains the plane gap. Two crossing rims
                            // also attain it, even if their centres lie in holes.
                            for boundary in &dst.boundaries {
                                if let Boundary::Circle {
                                    center: c,
                                    radius: r,
                                } = *boundary
                                {
                                    let delta = sub(c, center);
                                    let offset = at(delta, src.normal, -dot(delta, src.normal));
                                    let d = norm2(offset).sqrt();
                                    let Some(u) = unit(offset) else { continue };
                                    consider(at(center, u, radius));
                                    consider(at(center, u, -radius));
                                    if d <= radius + r && d >= (radius - r).abs() {
                                        let x = 0.5 * (d + (radius - r) * (radius + r) / d);
                                        let y = ((radius - x) * (radius + x)).max(0.).sqrt();
                                        let middle = at(center, u, x);
                                        let v = cross(src.normal, u);
                                        consider(at(middle, v, y));
                                        consider(at(middle, v, -y));
                                    }
                                }
                            }
                        } else {
                            complete &= rim_to_region(src, center, radius, dst, &mut best, reverse);
                        }
                    }
                }
                if best.squared < 1e-20 {
                    return MeasuredGap {
                        points: best.points,
                        approximate: false,
                    };
                }
            }
        }
        MeasuredGap {
            points: best.points,
            approximate: !complete,
        }
    }
}

// For skew planes, bound each circular arc by its chord. The closest point
// on the chord and any point on the corresponding arc differ by at most the
// sagitta. This brackets the minimum even when the projected arc enters a hole.
fn rim_to_region(
    src: &Region,
    center: P3,
    radius: f64,
    dst: &Region,
    best: &mut Best,
    reverse: bool,
) -> bool {
    let circle = |angle: f64| {
        let (s, c) = angle.sin_cos();
        at(at(center, src.u, radius * c), src.v, radius * s)
    };
    let mut arcs: Vec<_> = (0..4)
        .map(|i| {
            let quarter = std::f64::consts::FRAC_PI_2;
            (i as f64 * quarter, (i + 1) as f64 * quarter)
        })
        .collect();
    let mut visits = 0;
    while let Some((start, end)) = arcs.pop() {
        let a = circle(start);
        let b = circle(end);
        let [q, p] = dst.to_line(Line::edge(a, b));
        let sagitta = 2. * radius * ((end - start) * 0.25).sin().powi(2);
        let lower = (norm2(sub(p, q)).sqrt() - sagitta).max(0.);
        if lower >= best.squared.sqrt() - 1e-8 {
            continue;
        }
        let on_rim = at(center, unit(sub(p, center)).unwrap_or(src.u), radius);
        let on_face = dst.nearest(on_rim);
        best.consider(if reverse {
            [on_face, on_rim]
        } else {
            [on_rim, on_face]
        });
        if lower < best.squared.sqrt() - 1e-8 {
            // Keep a valid nearest-points estimate on exceedingly large or
            // nearly parallel curves, with its uncertainty visible to the user.
            visits += 1;
            if visits >= 2048 {
                return false;
            }
            let mid = (start + end) * 0.5;
            arcs.extend([(mid, end), (start, mid)]);
        }
    }
    true
}
