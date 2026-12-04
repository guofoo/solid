//! Where each entry of a Hole row lands on the part it drills (by-hand 8, finding 6).
//!
//! This is the one place that decides it, for every Hole kind and depth rule and for every
//! way a row gets more than one entry: a Linear or Circular Pattern, a Mirror, a Hole at the
//! points of a sketch, and repeats of those. The rule: **an entry that has nothing to remove
//! is left out of the build and said, in words that are true; it does not fail the entries
//! that cut.** A row none of whose entries cuts fails with the first entry's words.
//!
//! An entry's stored point is where its face was when it was placed (a Hole on a face, on a
//! round face, or at a sketch point found along its axis), moved rigidly with its copy. What
//! lies along the drill from that point decides the landing:
//!
//! - (e) a face of the part at the stored point (or the point buried under material, where
//!   the line rule of N-083 finds the entry above it): the entry is built as before.
//! - (a) no face there and no material within the drill's reach (Blind: its depth; Through
//!   All: the whole line; Up to Next: none, since a drill that starts in a void is already in
//!   the void it would stop at): left out, "lands in <the void's wall> and removes nothing".
//! - (c) as (a), with the stored point off the part's bounds: left out, and the words say it
//!   is probably a mistake ("lands off the part").
//! - (b) no face there but material within reach: a Blind drill found along its axis whose
//!   axis meets material within its depth is built as its seed's drill moved (from the stored
//!   point, to its depth), and so removes the part of the copy that overlaps material; a
//!   Through All drill is built as before (it goes through). An Up to Next drill, a drill put
//!   on a flat face, or a Blind drill whose axis is over the void, is measured from a face at
//!   its point or on its axis, which is not there: it is left out, and the words say so.
//! - (d) Up to Next with no void to stop in: left out, "finds no void to stop in".
use crate::display::{cross, dot, sub, unit};
use crate::{FacePick, Mesh, P3};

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
    /// (a) Wholly in a void of the part.
    InVoid,
    /// (b) Partly in a void, where the drill is measured from a face that is not there.
    PartlyInVoid,
    /// (c) Off the part.
    OffPart,
    /// (d) Up to Next with no void to stop in.
    NoGap,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Reach {
    Blind(f64),
    ThroughAll,
    Next,
}

#[derive(Clone, Debug)]
pub(crate) enum Landing {
    /// On a face at its point (or buried under material): built as before.
    Face,
    /// No face at its point; material within reach starts `gap` along the drill on its axis.
    Partly { gap: f64 },
    LeftOut(LeftOutKind, String),
}

/// How far from its stored point an entry's face may be and still be the face it was put on:
/// the display's chord, and the lift of an entry found on a round face (`ROUND_ENTRY_LIFT`).
/// A Hole put on a flat face keeps the backends' axial tolerance for its entry.
fn window(along: bool) -> f64 {
    let lift = if along { crate::sketch_holes::ROUND_ENTRY_LIFT } else { crate::finish::DRILL_AXIAL_TOLERANCE };
    lift + crate::exact::DISPLAY_CHORD + 1e-6
}

/// The nearest face the half-line from `p` along `d` crosses at or after `from`: its
/// parameter, its face, and whether the line enters material there.
fn next_hit(mesh: &Mesh, p: P3, d: P3, from: f64) -> Option<(f64, u32, bool)> {
    mesh.face_triangles().filter_map(|(face, [a, b, c])| {
        let normal = cross(sub(b, a), sub(c, a));
        let denom = dot(normal, d);
        if denom == 0. { return None; }
        let t = dot(normal, sub(a, p)) / denom;
        if !(t >= from) { return None; }
        let hit: P3 = std::array::from_fn(|i| p[i] + t * d[i]);
        let scale = dot(normal, normal);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
            .then_some((t, face, denom < 0.))
    }).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// The nearest hit behind `p` (looking back against `d`), and whether the line enters material
/// there going along `d`: whether `p` itself is inside material.
fn inside(mesh: &Mesh, p: P3, d: P3, margin: f64) -> bool {
    let back = d.map(|v| -v);
    // Going back, a face that the forward line enters is one that the backward line leaves.
    next_hit(mesh, p, back, margin).is_some_and(|(_, _, enters_back)| !enters_back)
}

pub(crate) fn landing(mesh: &Mesh, at: FacePick, radius: f64, reach: Reach, along: bool) -> Landing {
    let Some(normal) = unit(at.normal) else { return Landing::Face };
    let drill = normal.map(|v| -v);
    let p = at.point;
    let window = window(along);
    // A face at the stored point: from a little outside it, the first face the drill meets.
    let tol = crate::exact::DISPLAY_CHORD + 1e-6;
    // The display's faces are within its chord of the true ones: a point that close to a
    // face's edge is on it, so the axis and points around it within twice the chord are asked.
    let (u, v) = perpendicular(drill);
    let near = 2. * crate::exact::DISPLAY_CHORD;
    let on_face = |q: P3| next_hit(mesh, q, drill, -tol).is_some_and(|(t, _, enters)| enters && t <= window);
    if on_face(p) || (0..8).any(|k| {
        let (s, c) = (std::f64::consts::TAU * f64::from(k) / 8.).sin_cos();
        on_face(std::array::from_fn(|i| p[i] + near * (c * u[i] + s * v[i])))
    }) {
        return Landing::Face;
    }
    if inside(mesh, p, drill, tol) {
        return Landing::Face;
    }
    // The drill's cross-section, sampled at its axis and at two rings within its rim (inside
    // the display chord of a coincident wall), each looking for material along the drill.
    let mut samples = vec![p];
    for (ring, n) in [(0.5, 8), (0.9, 16)] {
        for k in 0..n {
            let (s, c) = (std::f64::consts::TAU * f64::from(k) / f64::from(n)).sin_cos();
            samples.push(std::array::from_fn(|i| p[i] + radius * ring * (c * u[i] + s * v[i])));
        }
    }
    let material = |q: P3| next_hit_entering(mesh, q, drill, -tol);
    // Up to Next from a void stops at once; only material at the point itself is reached.
    let limit = match reach { Reach::Blind(depth) => depth, Reach::ThroughAll => f64::INFINITY, Reach::Next => window };
    let gap = material(p);
    let reached = samples.iter().any(|&q| material(q).is_some_and(|t| t < limit));
    if !reached {
        let (kind, words) = describe_void(mesh, p, drill, radius);
        return Landing::LeftOut(kind, words);
    }
    match (reach, gap) {
        (Reach::ThroughAll, Some(_)) => Landing::Face,
        (Reach::Blind(depth), Some(gap)) if along && gap < depth => Landing::Partly { gap },
        _ => {
            let (_, words) = describe_void(mesh, p, drill, radius);
            let words = words.replace(" and removes nothing", "");
            let rule = if matches!(reach, Reach::Next) {
                "Up to Next is measured from a face at its point, and there is none"
            } else if along {
                "its depth is measured from where its axis meets the part, and its axis meets none within that depth"
            } else {
                "a Hole on a flat face is drilled from that face, and it is not there"
            };
            Landing::LeftOut(LeftOutKind::PartlyInVoid, format!("{words} only in part, so it is left out: {rule}"))
        }
    }
}

fn next_hit_entering(mesh: &Mesh, p: P3, d: P3, from: f64) -> Option<f64> {
    mesh.face_triangles().filter_map(|(_, [a, b, c])| {
        let normal = cross(sub(b, a), sub(c, a));
        let denom = dot(normal, d);
        if denom >= 0. { return None; }
        let t = dot(normal, sub(a, p)) / denom;
        if !(t >= from) { return None; }
        let hit: P3 = std::array::from_fn(|i| p[i] + t * d[i]);
        let scale = dot(normal, normal);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
            .then_some(t)
    }).min_by(f64::total_cmp)
}

fn perpendicular(d: P3) -> (P3, P3) {
    let other = if d[0].abs() < 0.9 { [1., 0., 0.] } else { [0., 1., 0.] };
    let u = unit(cross(d, other)).unwrap_or([0., 0., 1.]);
    (u, cross(d, u))
}

/// What the drill at `p` lands in: the wall of the void around it, looked for across the
/// drill a little below its point, or the part's outside.
fn describe_void(mesh: &Mesh, p: P3, drill: P3, radius: f64) -> (LeftOutKind, String) {
    let [lo, hi] = mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)]);
    let off = (0..3).any(|i| p[i] < lo[i] - radius || p[i] > hi[i] + radius);
    if off {
        return (LeftOutKind::OffPart, "lands off the part and removes nothing: check the pattern's spacing, count or plane".into());
    }
    let (u, v) = perpendicular(drill);
    let depth = radius.max(0.1);
    let q: P3 = std::array::from_fn(|i| p[i] + depth * drill[i]);
    let wall = (0..16).filter_map(|k| {
        let (s, c) = (std::f64::consts::TAU * f64::from(k) / 16.).sin_cos();
        let across: P3 = std::array::from_fn(|i| c * u[i] + s * v[i]);
        next_hit(mesh, q, across, 0.).filter(|&(_, _, enters)| enters)
    }).min_by(|a, b| a.0.total_cmp(&b.0));
    let name = wall.and_then(|(_, face, _)| mesh.face_description(face as usize)).filter(|d| !d.is_empty());
    match name {
        Some(name) => (LeftOutKind::InVoid, format!("lands in {name} and removes nothing")),
        None => (LeftOutKind::InVoid, "lands in an opening of the part and removes nothing".into()),
    }
}
