//! The table of two fixed things tied to one point (N-119, ruling 2; review Z, finding 3): what the
//! two are, how far apart, which wins. Shared with the build of `main` that wrote
//! `fixed_places-main.tsv`.
#![allow(dead_code)]
use solid_engine::{hold_external, Constraint, Curve, SketchGeometry, P2};

/// The kinds of fixed thing, in the order their numbers win.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fixed { Origin, Fix, Reference }

pub const PAIRS: [(Fixed, Fixed); 5] = [
    (Fixed::Origin, Fixed::Fix), (Fixed::Origin, Fixed::Reference), (Fixed::Fix, Fixed::Reference),
    (Fixed::Fix, Fixed::Fix), (Fixed::Reference, Fixed::Reference),
];
pub const APART: [f64; 4] = [0., 1e-10, 9e-7, 1.1e-6];

/// One cell: the first thing at `base`, the second `apart` away at 30 degrees, a free point 3
/// coincident with both. `swap` gives the second thing the lower point and relation ids. Returns
/// the geometry (built by `make`, which sets the sketch's origin where the build has one), and the
/// ids of the first and the second fixed point.
pub fn cell(pair: (Fixed, Fixed), apart: f64, swap: bool,
            make: fn(Vec<(u32, P2)>, Vec<(u32, Curve)>, Vec<(u32, Constraint)>, Option<u32>) -> SketchGeometry)
            -> (SketchGeometry, u32, u32) {
    let base = if pair.0 == Fixed::Origin { [0., 0.] } else { [3.25, -1.5] };
    let second = [base[0] + apart * 30f64.to_radians().cos(), base[1] + apart * 30f64.to_radians().sin()];
    let (a, b) = if swap { (2, 1) } else { (1, 2) };
    let mut points = vec![(a, base), (b, second), (3, [base[0] + 4e-7, base[1] - 3e-7])];
    let (mut curves, mut constraints, mut held, mut origin) = (Vec::new(), Vec::new(), Vec::new(), None);
    for (thing, id, at) in [(pair.0, a, base), (pair.1, b, second)] {
        match thing {
            Fixed::Origin => { origin = Some(id); constraints.push((id, Constraint::Fix(id))); }
            Fixed::Fix => constraints.push((id, Constraint::Fix(id))),
            Fixed::Reference => {
                let far = id + 3;
                points.push((far, [at[0] + 5., at[1] + 2.]));
                curves.push((id, Curve::Line { a: id, b: far }));
                held.push(id);
            }
        }
    }
    constraints.push((10, Constraint::Coincident(a, 3)));
    constraints.push((11, Constraint::Coincident(b, 3)));
    let mut g = make(points, curves, constraints, origin);
    hold_external(&mut g, &held);
    (g, a, b)
}

/// Every cell's name.
pub fn cells() -> Vec<((Fixed, Fixed), f64, bool, String)> {
    let mut out = Vec::new();
    for pair in PAIRS {
        for apart in APART {
            for swap in [false, true] {
                out.push((pair, apart, swap, format!("{:?}-{:?} {apart:e} {}", pair.0, pair.1, if swap { "second-lower" } else { "first-lower" })));
            }
        }
    }
    out
}

/// What a solve answers, in words a record can hold.
pub fn answer(result: Result<solid_engine::Solved, solid_engine::SolveError>) -> String {
    match result {
        Ok(s) => format!("ok {:?}", s.points.iter().find(|p| p.0 == 3).map(|p| p.1)),
        Err(e) => format!("refused {} failing {:?}", e.message, e.failing),
    }
}
