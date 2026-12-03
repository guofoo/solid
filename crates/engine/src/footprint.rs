//! Clip a projected polygon against a rectangular measurement footprint.
use crate::display::sub;
use crate::{P2, P3};

pub(crate) fn clip(mut poly: Vec<P3>, lo: P2, hi: P2) -> Vec<P3> {
    for i in 0..2 {
        poly = clip_to_half_plane(poly, i, lo[i], 1.);
        poly = clip_to_half_plane(poly, i, hi[i], -1.);
    }
    poly
}

pub(crate) fn area(poly: &[P3]) -> f64 {
    signed_area(poly).abs()
}

pub(crate) fn signed_area(poly: &[P3]) -> f64 {
    let Some((&first, rest)) = poly.split_first() else {
        return 0.;
    };
    rest.windows(2)
        .map(|pair| {
            let a = sub(pair[0], first);
            let b = sub(pair[1], first);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum::<f64>() / 2.
}

fn clip_to_half_plane(poly: Vec<P3>, axis: usize, bound: f64, sign: f64) -> Vec<P3> {
    clip_by(poly, |p| sign * (p[axis] - bound))
}

pub(crate) fn clip_by(poly: Vec<P3>, side: impl Fn(P3) -> f64) -> Vec<P3> {
    let mut clipped = Vec::new();
    let Some(&last) = poly.last() else {
        return clipped;
    };
    let mut a = last;
    for b in poly {
        let (da, db) = (side(a), side(b));
        if (da >= 0.) != (db >= 0.) {
            let mix = da / (da - db);
            clipped.push(std::array::from_fn(|i| a[i] + mix * (b[i] - a[i])));
        }
        if db >= 0. {
            clipped.push(b);
        }
        a = b;
    }
    clipped
}

// Clipping adjacent coplanar facets can leave a strip a few ulps wide.
pub(crate) fn has_area(poly: &[P3], tol: f64) -> bool {
    let span = poly
        .iter()
        .zip(poly.iter().cycle().skip(1))
        .map(|(a, b)| (b[0] - a[0]).abs().max((b[1] - a[1]).abs()))
        .fold(0., f64::max);
    area(poly) > tol * span
}

// Partition a convex polygon by another's projected sides. Coordinates and
// heights on the split edges stay in the subject's frame.
pub(crate) fn partition(
    mut poly: Vec<P3>,
    cover: &[P3],
    mut outside: impl FnMut(Vec<P3>),
) -> Vec<P3> {
    let sign = signed_area(cover).signum();
    for (a, b) in cover.iter().zip(cover.iter().cycle().skip(1)) {
        let side = |p: P3| sign * ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]));
        if poly.iter().all(|&p| side(p) >= 0.) {
            continue;
        }
        if poly.iter().all(|&p| side(p) <= 0.) {
            outside(poly);
            return Vec::new();
        }
        outside(clip_by(poly.clone(), |p| -side(p)));
        poly = clip_by(poly, side);
    }
    poly
}

pub(crate) fn subtract(
    pieces: Vec<Vec<P3>>,
    cover: &[P3],
    tol: f64,
    applies: impl Fn(&[P3]) -> bool,
) -> Vec<Vec<P3>> {
    let mut next = Vec::new();
    for piece in pieces {
        let start = next.len();
        let overlap = partition(piece.clone(), cover, |p| {
            if has_area(&p, tol) {
                next.push(p);
            }
        });
        if !has_area(&overlap, tol) || !applies(&overlap) {
            // A disjoint triangle must not fragment the remaining cells.
            next.truncate(start);
            next.push(piece);
        }
    }
    next
}
