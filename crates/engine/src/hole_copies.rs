//! Whether each entry of a Hole row has something to remove (by-hand 8, finding 6, and the
//! rulings on it after review L).
//!
//! One rule for every Hole kind and depth rule and every way a row gets more than one entry
//! (a Linear or Circular Pattern, a Mirror, a Hole at the points of a sketch): **a copy is the
//! seed's drill taken to the copy's place, and it is left out only when the cut it would make
//! removes nothing**; the copies that cut are built, and a repeater none of whose own copies
//! cuts has made nothing and fails (`bindings::land`).
//!
//! The copy's drill begins where the seed's begins, moved with the pattern: at its stored
//! point, which for every entry that was placed is on its face (a Hole on a face, on a round
//! face, or at a sketch point found along its axis, `sketch_holes::ROUND_ENTRY_LIFT` above a
//! round face). From there it travels along its axis, through air if air is there: a Blind
//! depth is measured from that beginning; Up to Next stops at the first void it reaches after
//! it has entered material; Through All goes through. A copy over a smaller hole enlarges it.
//! `hole_shape::cutters_at` builds a drill found along its axis from that beginning when no
//! face is there (`along_window`).
//!
//! Whether the cut removes anything is measured, not guessed: a copy that begins on a face of
//! the part cuts (its drill enters material at once); one that begins off its face is cut
//! from the stock on the exact kernel, and its volume compared (`removes`); an Up to Next copy
//! cuts when a void to stop in is found after material. What is left out says which it is: in
//! an opening of the part (its wall named), off the part, or with no void to stop in.
use crate::display::{cross, dot, sub, unit};
use crate::{Mesh, Solid, P3};

/// An entry of a Hole row that was left out of the build, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct LeftOutCopy {
    /// The row that made this entry: the pattern or mirror for a copy, the Hole for an entry
    /// of its own (a sketch point).
    pub owner: u64,
    /// The copy's slot in that row (a pattern's copy index, a mirror's 1), or the sketch
    /// point's id.
    pub slot: u32,
    /// How many entries of the Hole row that row made, this one included.
    pub of: u32,
    /// The Hole whose drill this is.
    pub hole: u64,
    /// What the entry does, in words that follow "The copy ... ": "lands in ... and removes nothing".
    pub reason: String,
    /// What kind of landing this is.
    pub kind: LeftOutKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeftOutKind {
    /// Its cut removes nothing: it is in an opening of the part.
    InVoid,
    /// It would cut, but a Hole on a flat face is drilled from that face, which is not at the
    /// copy's place (a known limit: such a copy is left out and said).
    PartlyInVoid,
    /// Its cut removes nothing: it is off the part.
    OffPart,
    /// Up to Next with no void to stop in.
    NoGap,
}

/// How far from its stored point an entry's face may be and still be the face it begins on:
/// the display's chord, and the lift of an entry found on a round face (`ROUND_ENTRY_LIFT`).
/// A Hole put on a flat face keeps the backends' axial tolerance for its entry.
pub(crate) fn window(along: bool) -> f64 {
    let lift = if along { crate::sketch_holes::ROUND_ENTRY_LIFT } else { crate::finish::DRILL_AXIAL_TOLERANCE };
    lift + crate::exact::DISPLAY_CHORD + 1e-6
}

/// The same for a drill found along its axis: farther than this below its stored point, the
/// face it meets is not the one it was put on, and the drill begins at its stored point.
pub(crate) fn along_window() -> f64 { window(true) }

fn perpendicular(d: P3) -> (P3, P3) {
    let other = if d[0].abs() < 0.9 { [1., 0., 0.] } else { [0., 1., 0.] };
    let u = unit(cross(d, other)).unwrap_or([0., 0., 1.]);
    (u, cross(d, u))
}

/// The nearest face the half-line from `p` along `d` enters at or after `from`.
fn entering(mesh: &Mesh, p: P3, d: P3, from: f64) -> Option<(f64, u32)> {
    mesh.face_triangles().filter_map(|(face, [a, b, c])| {
        let normal = cross(sub(b, a), sub(c, a));
        let denom = dot(normal, d);
        if denom >= 0. { return None; }
        let t = dot(normal, sub(a, p)) / denom;
        if !(t >= from) { return None; }
        let hit: P3 = std::array::from_fn(|i| p[i] + t * d[i]);
        let scale = dot(normal, normal);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
            .then_some((t, face))
    }).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// The copy's drill as a solid, for measuring what it removes: a cylinder from `begin` along
/// `drill`, `length` long (`None`: through the stock's bounds), a hair narrower and shorter
/// than the drill so that a wall or floor it would only touch is not counted.
pub(crate) fn drill_solid(mesh: &Mesh, begin: P3, drill: P3, radius: f64, length: Option<f64>) -> Solid {
    const HAIR: f64 = 1e-4;
    let [lo, hi] = bounds(mesh);
    let (center, height): (P3, f64) = match length {
        Some(d) => (std::array::from_fn(|i| begin[i] + drill[i] * d / 2.), (d - 2. * HAIR).max(HAIR)),
        None => {
            let middle: P3 = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.);
            let t = dot(sub(middle, begin), drill);
            let span = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt() + 2.;
            (std::array::from_fn(|i| begin[i] + drill[i] * t), 2. * span)
        }
    };
    let (u, w) = perpendicular(drill);
    let (position, rotation) = crate::placement_from_matrix(std::array::from_fn(|i| [u[i], drill[i], w[i], center[i]]));
    let r = radius - HAIR;
    Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r, top_radius: r, height }), position, rotation }
}

fn bounds(mesh: &Mesh) -> [P3; 2] {
    mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)])
}

/// Whether the copy's drill, a cylinder of `radius` from `begin` along `drill` for `length`
/// (or the whole line), cannot meet the stock's bounds at all: off the part.
pub(crate) fn off_part(mesh: &Mesh, begin: P3, drill: P3, radius: f64, length: Option<f64>) -> bool {
    let [lo, hi] = bounds(mesh);
    let (mut near, mut far) = match length { Some(l) => (0., l), None => (f64::NEG_INFINITY, f64::INFINITY) };
    for i in 0..3 {
        let (low, high) = (lo[i] - radius, hi[i] + radius);
        if drill[i].abs() < 1e-12 {
            if begin[i] < low || begin[i] > high { return true; }
            continue;
        }
        let (a, b) = ((low - begin[i]) / drill[i], (high - begin[i]) / drill[i]);
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    near > far
}

/// What the copy at `p` lands in, for its words: the wall of the opening around it, looked for
/// across the drill a little below its point, or the part's outside.
pub(crate) fn describe(mesh: &Mesh, p: P3, drill: P3, radius: f64, off: bool) -> (LeftOutKind, String) {
    if off {
        return (LeftOutKind::OffPart, "lands off the part and removes nothing: check the pattern's spacing, count or plane".into());
    }
    let (u, v) = perpendicular(drill);
    let depth = radius.max(0.1);
    let q: P3 = std::array::from_fn(|i| p[i] + depth * drill[i]);
    let wall = (0..16).filter_map(|k| {
        let (s, c) = (std::f64::consts::TAU * f64::from(k) / 16.).sin_cos();
        let across: P3 = std::array::from_fn(|i| c * u[i] + s * v[i]);
        entering(mesh, q, across, 0.)
    }).min_by(|a, b| a.0.total_cmp(&b.0));
    let name = wall.and_then(|(_, face)| mesh.face_description(face as usize)).filter(|d| !d.is_empty());
    match name {
        Some(name) => (LeftOutKind::InVoid, format!("lands in {name} and removes nothing")),
        None => (LeftOutKind::InVoid, "lands in an opening of the part and removes nothing".into()),
    }
}
