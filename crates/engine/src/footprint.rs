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
    let Some((&first, rest)) = poly.split_first() else {
        return 0.;
    };
    rest.windows(2)
        .map(|pair| {
            let a = sub(pair[0], first);
            let b = sub(pair[1], first);
            a[0] * b[1] - a[1] * b[0]
        })
        .sum::<f64>()
        .abs()
        / 2.
}

fn clip_to_half_plane(poly: Vec<P3>, axis: usize, bound: f64, sign: f64) -> Vec<P3> {
    let mut clipped = Vec::new();
    let Some(&last) = poly.last() else {
        return clipped;
    };
    let mut a = last;
    for b in poly {
        let (da, db) = (sign * (a[axis] - bound), sign * (b[axis] - bound));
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
