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

fn signed_area(poly: &[P3]) -> f64 {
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

/// The projected intersection of two convex clipped triangles.
pub(crate) fn overlap(mut a: Vec<P3>, b: &[P3]) -> f64 {
    let sign = signed_area(b).signum();
    let Some(&last) = b.last() else { return 0.; };
    for (&start, &end) in std::iter::once(&last).chain(b).zip(b) {
        let [x, y, _] = sub(end, start);
        a = clip_by(a, |p| sign * (x * (p[1] - start[1]) - y * (p[0] - start[0])));
        if a.is_empty() { break; }
    }
    area(&a)
}

fn clip_by(poly: Vec<P3>, side: impl Fn(P3) -> f64) -> Vec<P3> {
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
