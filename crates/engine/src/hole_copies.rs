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
    /// It would cut, but where its Up to Next stops cannot be told (a known limit: such a
    /// copy is left out and said).
    PartlyInVoid,
    /// Its cut removes nothing: it is off the part.
    OffPart,
    /// Up to Next with no void to stop in.
    NoGap,
    /// A copy of a Hole on a flat face whose beginning, the seed's moved, is inside material
    /// (a face higher than the seed's is over it): a drill cannot begin there.
    InMaterial,
    /// A counterbored or countersunk copy with no face at the seed's level under it: its
    /// seat would not be whole.
    NoSeat,
}

/// How far a face other than the seed's own may be from a flat-face copy's beginning and
/// still be the face it begins on, in mm: the same point, to rounding. The seed's own face is
/// found by what it is, not by a distance (`begins`).
pub(crate) const ON_FACE: f64 = 1e-6;

/// How much further back than its uphill lip a copy that leans on its face reaches, in mm: in
/// the air above the face, it removes nothing there.
pub(crate) const LEAN_CLEARANCE: f64 = 1e-3;

/// Where a copy of a Hole on a flat face begins: its seed's beginning moved with the pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Begins {
    /// On a face of the part, facing out along the drill's back: drilled from that face. The
    /// seed's own face wherever the copy's axis meets it, above or below the copy's level.
    OnFace(crate::FacePick),
    /// In the air: over a lower face, a pocket, a hole or off the part. The copy is its
    /// seed's drill moved, and begins there; whether it cuts is measured (`bindings::land`).
    InAir,
    /// Inside material: the first face above it along its axis faces out.
    InMaterial,
}

/// Whether `hit` is on the seed's own face: the face the seed begins on (`seed`, its point and
/// outward normal), continued as that face runs, so also a piece of it that a slot or a hole
/// divides off. A flat face is its plane: the same outward normal and the same plane, to the
/// rounding of the part's coordinates. This is what the face is, not how far the copy is from
/// it: a part turned by a hair puts every copy a little under or over its seed's face, and it
/// is still that face.
pub(crate) fn on_seed_face(seed: crate::FacePick, hit: crate::FacePick) -> bool {
    let scale = seed.point.iter().chain(&hit.point).fold(1., |m: f64, v| m.max(v.abs()));
    dot(seed.normal, hit.normal) >= 1. - 1e-12
        && dot(sub(hit.point, seed.point), seed.normal).abs() <= 1e-9 * scale
}

/// The one rule for where a flat-face copy begins, from every crossing of its axis line with
/// the part's faces: `(distance along the outward normal n from the beginning, the face's
/// outward normal there and point)`, and the seed's own face (where the seed begins, `None`
/// when it is not known). Both backends and the landing of a row's copies (`bindings::land`)
/// ask it, each with the faces it has.
///
/// First, is the seed's own face on this copy's axis? Then the copy is on it, above or below
/// its level, and begins where its axis meets it (the nearest such crossing to its level, if
/// the face is in pieces). Otherwise the copy is over or under a different face: on it at its
/// level (`ON_FACE`), in the air over it, or inside material under it.
pub(crate) fn begins(hits: impl IntoIterator<Item = (f64, crate::FacePick)>, n: P3, seed: Option<crate::FacePick>) -> Begins {
    let mut own: Option<(f64, crate::FacePick)> = None;
    let mut on: Option<(f64, crate::FacePick)> = None;
    let mut above: Option<(f64, bool)> = None;
    for (t, hit) in hits {
        let facing = dot(hit.normal, n);
        if facing.abs() < 1e-10 { continue; }
        if facing > 0. && seed.is_some_and(|s| on_seed_face(s, hit)) {
            if own.is_none_or(|(d, _)| t.abs() < d) { own = Some((t.abs(), hit)); }
            continue;
        }
        if t.abs() <= ON_FACE {
            if facing > 0. && on.is_none_or(|(d, _)| t.abs() < d) { on = Some((t.abs(), hit)); }
        } else if t > 0. && above.is_none_or(|(d, _)| t < d) {
            above = Some((t, facing > 0.));
        }
    }
    match (own, on, above) {
        (Some((_, face)), _, _) | (None, Some((_, face)), _) => Begins::OnFace(face),
        (None, None, Some((_, true))) => Begins::InMaterial,
        _ => Begins::InAir,
    }
}

/// Every crossing of the line through `p` along `n` with the display's faces, for `begins`.
pub(crate) fn line_hits(mesh: &Mesh, p: P3, n: P3) -> Vec<(f64, crate::FacePick)> {
    triangle_hits(mesh.face_triangles().map(|(_, t)| t), p, n)
}

pub(crate) fn triangle_hits(triangles: impl Iterator<Item = [P3; 3]>, p: P3, n: P3) -> Vec<(f64, crate::FacePick)> {
    triangles.filter_map(|[a, b, c]| {
        let normal = cross(sub(b, a), sub(c, a));
        let denom = dot(normal, n);
        let scale = dot(normal, normal);
        if denom.abs() <= 1e-12 * scale.sqrt() { return None; }
        let t = dot(normal, sub(a, p)) / denom;
        let hit: P3 = std::array::from_fn(|i| p[i] + t * n[i]);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
            .then(|| Some((t, crate::FacePick { point: hit, normal: unit(normal)? }))).flatten()
    }).collect()
}

/// The words for a copy that begins inside the part, naming the face over it along its axis
/// (`n`, out of the part at the seed's face): the face it would have had to come through.
pub(crate) fn inside_words(mesh: &Mesh, begin: P3, n: P3) -> String {
    let over = mesh.face_triangles().filter_map(|(face, [a, b, c])| {
        let normal = cross(sub(b, a), sub(c, a));
        let denom = dot(normal, n);
        if denom <= 0. { return None; }
        let t = dot(normal, sub(a, begin)) / denom;
        if !(t > ON_FACE) { return None; }
        let hit: P3 = std::array::from_fn(|i| begin[i] + t * n[i]);
        let scale = dot(normal, normal);
        [(a, b), (b, c), (c, a)].iter().all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
            .then_some((t, face))
    }).min_by(|a, b| a.0.total_cmp(&b.0));
    match over.and_then(|(_, face)| mesh.face_description(face as usize).filter(|d| !d.is_empty())) {
        Some(name) => format!("begins inside the part, under {name} along its axis, where a drill cannot begin: it is left out"),
        None => begins_words(LeftOutKind::InMaterial),
    }
}

/// The words for a copy left out by where it begins.
pub(crate) fn begins_words(kind: LeftOutKind) -> String {
    match kind {
        LeftOutKind::InMaterial => "begins inside the part, under a face higher than the seed's, where a drill cannot begin: it is left out".into(),
        _ => "is over a lower face or an opening, with no face at the seed's level for its counterbore or countersink to seat on: it is left out".into(),
    }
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

/// The copy's drill as a solid, for measuring what it removes: the cylinder the build cuts,
/// from `begin` along `drill`, `length` long (`None`: through the stock's bounds). A removal
/// below `crate::combination::COUNTED_MM3` is taken as nothing, and the words say so.
pub(crate) fn drill_solid(mesh: &Mesh, begin: P3, drill: P3, radius: f64, length: Option<f64>) -> Solid {
    let [lo, hi] = bounds(mesh);
    let (center, height): (P3, f64) = match length {
        Some(d) => (std::array::from_fn(|i| begin[i] + drill[i] * d / 2.), d),
        // Through All: from its beginning, forward, past the stock's far side; never back
        // into what is behind its beginning.
        None => {
            let far = (0..8).map(|k: usize| {
                let corner: P3 = std::array::from_fn(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
                dot(sub(corner, begin), drill)
            }).fold(0., f64::max) + 1.;
            (std::array::from_fn(|i| begin[i] + drill[i] * far / 2.), far)
        }
    };
    let (u, w) = perpendicular(drill);
    let (position, rotation) = crate::placement_from_matrix(std::array::from_fn(|i| [u[i], drill[i], w[i], center[i]]));
    Solid::Placed { solid: Box::new(Solid::Cylinder { radius, top_radius: radius, height }), position, rotation }
}

fn bounds(mesh: &Mesh) -> [P3; 2] {
    mesh.exact_bounds.unwrap_or_else(|| [mesh.min.map(f64::from), mesh.max.map(f64::from)])
}

/// Whether the copy's drill, a cylinder of `radius` from `begin` along `drill` for `length`
/// (or the whole line), cannot meet the stock's bounds at all: off the part.
pub(crate) fn off_part(mesh: &Mesh, begin: P3, drill: P3, radius: f64, length: Option<f64>) -> bool {
    off_bounds(bounds(mesh), begin, drill, radius, length)
}

/// The same, against the part's bounds.
pub(crate) fn off_bounds([lo, hi]: [P3; 2], begin: P3, drill: P3, radius: f64, length: Option<f64>) -> bool {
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

/// What "removes nothing" means for a measured copy: the tolerance it was measured to.
pub(crate) const NOTHING: &str = " (under 0.0005 mm3, measured with the drill that cuts)";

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
        None => (LeftOutKind::InVoid, format!("lands in an opening of the part and removes nothing")),
    }
}
