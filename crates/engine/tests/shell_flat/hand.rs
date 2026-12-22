//! Integrate sections of the stock and its inset independently of the mesh.
//! The mouth of each opening removes the same area from both closed skins.
use std::f64::consts::SQRT_2;
const LOSS: f64 = 2. - SQRT_2;

pub fn figures(kind: &str, scale: f64, t: f64, c: f64, n: usize) -> (f64, f64) {
    let (w, h, d) = (80. * scale, 60. * scale, 40. * scale);
    let ends = 2. - n as f64;
    if kind == "draft" {
        let slope = c / d;
        let slant = slope.hypot(1.);
        let layer = |u: f64| {
            let x = w - 2. * u * slant;
            let y = h - 2. * u * slant;
            let z = (d - ends * u).min(y / (2. * slope));
            let r = slope * z;
            (
                z * (x * y - (x + y) * r + 4. * r * r / 3.),
                2. * slant * z * (x + y - 2. * r),
                x * y,
                (x - 2. * r) * (y - 2. * r),
            )
        };
        let (v, a, b, f) = layer(0.);
        let (iv, ia, ib, ifront) = layer(t);
        return (v - iv, a + ia + b - ib + f + (2. * ends - 1.) * ifront);
    }
    if matches!(kind, "one" | "adj" | "opp" | "three" | "four" | "lip") {
        return bevels(kind, [w, h, d], t, c, n);
    }
    let (width, height, length) = if kind == "vert" { (w, d, h) } else { (w, h, d) };
    let section = |u: f64| {
        let (mut x, y) = (width - 2. * u, height - 2. * u);
        match kind {
            "L" | "T" if c < height => {
                let arm = (c - 2. * u).max(0.);
                (
                    (x - width / 2.) * y + arm * width / 2.,
                    2. * (x + y) - if arm == 0. { width } else { 0. },
                )
            }
            "L" | "T" => (x * y, 2. * (x + y)),
            "wedge" => {
                let a = 1.5_f64.atan();
                let g = 1. - u * (40. + 40_f64.hypot(60.)) / 2400.;
                let b = (c - u * (1. / (a / 2.).sin() - 1.) / (a / 2.).cos()).max(0.);
                (
                    2400. * g * g - b * b * a.sin() / 2.,
                    (80. + 2. * 40_f64.hypot(60.)) * g - 2. * b * (1. - (a / 2.).sin()),
                )
            }
            _ => {
                let count = match kind {
                    "edge" | "cut" => 1.,
                    "six" => 2.,
                    _ => 4.,
                };
                let mut b = (c - LOSS * u).max(0.);
                // If neighbouring bevels meet, the intervening side vanishes.
                if count == 4. && 2. * b > y {
                    x -= 2. * b - y;
                    b = y / 2.;
                }
                if count == 2. && 2. * b > x {
                    return clipped(x, y, b, true);
                }
                if b > x.min(y) {
                    return clipped(x, y, b, false);
                }
                (x * y - count * b * b / 2., 2. * (x + y) - count * LOSS * b)
            }
        }
    };
    let (a, p) = section(0.);
    let (b, q) = section(t);
    let depth = length - ends * t;
    (
        a * length - b * depth,
        p * length + q * depth + 2. * a - 2. * (n - 1) as f64 * b,
    )
}

// Clip the inset rectangle at the upper corners and use the shoelace sum.
fn clipped(x: f64, y: f64, b: f64, both: bool) -> (f64, f64) {
    let mut pts = vec![(0., 0.), (x, 0.), (x, y), (0., y)];
    for side in 0..if both { 2 } else { 1 } {
        let dist = |(w, h): (f64, f64)| y - h + if side == 0 { x - w } else { w } - b;
        let mut next = vec![];
        for (&p, &q) in pts.iter().zip(pts.iter().cycle().skip(1)) {
            let (s, t) = (dist(p), dist(q));
            if s >= 0. {
                next.push(p)
            }
            if s * t < 0. {
                let f = s / (s - t);
                next.push((p.0 + f * (q.0 - p.0), p.1 + f * (q.1 - p.1)))
            }
        }
        pts = next;
    }
    pts.iter()
        .zip(pts.iter().cycle().skip(1))
        .fold((0., 0.), |(a, l), (&(x, y), &(u, v))| {
            (a + (x * v - y * u) / 2., l + (x - u).hypot(y - v))
        })
}

fn bevels(kind: &str, [w, h, d]: [f64; 3], t: f64, c: f64, n: usize) -> (f64, f64) {
    let (m, l) = match kind {
        "one" => (1., 0.),
        "adj" => (1., 1.),
        "opp" => (2., 0.),
        "three" => (2., 1.),
        _ => (2., 2.),
    };
    let lip = kind == "lip";
    let front = n == 2 && !lip;
    let layer = |u: f64| {
        let x = w - 2. * u;
        let z = d - if front { u } else { 2. * u };
        let y = h - if lip && n == 2 { 0. } else { u };
        // A kept 45-degree bevel shrinks by (2-sqrt(2))t. At an
        // opening the adjacent plane stays put instead of moving in.
        let extended = c + (1. - LOSS) * u;
        let b = if lip {
            extended
        } else {
            (c - LOSS * u).max(0.)
        };
        let f = if front && l == 2. { extended } else { b };
        let mut start = (b - x / m).max(0.);
        if l > 0. {
            start = start.max(b - z / l)
        }
        if f > b {
            start = start.max((b + f - z) / 2.).max(f - z)
        }
        let mut volume = 0.;
        let mut area = 0.;
        // Exact two-point integral on each interval. Width and depth
        // are linear there, so their product is at most quadratic.
        for (lo, hi) in [(start, b), (start.max(b), f), (start.max(f), y)] {
            if hi <= lo {
                continue;
            }
            let half = (hi - lo) / 2.;
            for sign in [-1., 1.] {
                let level = lo + half * (1. + sign / 3_f64.sqrt());
                let a = (b - level).max(0.);
                let width = x - m * a;
                let depth = z - l * a - ((f - level).max(0.) - a);
                volume += width * depth * half;
                let slope = if level < b { SQRT_2 } else { 1. };
                let flanks = if front {
                    (if l > 0. { slope } else { 1. })
                        + if l == 2. && level < f { SQRT_2 } else { -1. }
                } else {
                    2. - l + l * slope
                };
                area += ((2. - m + m * slope) * depth + flanks * width) * half;
            }
        }
        let top = (x - m * b).max(0.) * (z - l * b - (f - b)).max(0.);
        if lip {
            (volume, area + x * z * (3. - 2. * n as f64), top)
        } else {
            (volume, area + top, x * z)
        }
    };
    let (v, a, mouth) = layer(0.);
    let (iv, ia, inner) = layer(t);
    let other = if n == 1 {
        0.
    } else if lip {
        w * d
    } else if l == 2. {
        w * (h - c)
    } else {
        w * h - m * c * c / 2.
    };
    (v - iv, a + ia + mouth - inner + 2. * other)
}
