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
//! cuts when a void to stop in is found after material. The entries are then taken in their
//! order, each cut from the body as it stands after the entries before it: one whose cut
//! removes nothing more (measured, or the same cut as an earlier one, `same_cut`) is left out
//! and not counted. What is left out says which it is, in words chosen in one place from
//! what was measured (`words`, from a `Landing`).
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
    /// For `LeftOutKind::Coincides`: the row and slot of the entry whose cut this one lies in,
    /// so that the window can name it in its own words (`coinciding_words`).
    pub lands_on: Option<(u64, u32)>,
    /// Whether what it removes was measured (its words then give the tolerance).
    pub measured: bool,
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
    /// Its cut lies inside the cut of an earlier entry of the same row (the seed's, or a copy
    /// before it): it removes nothing more, and is not counted as cut.
    Coincides,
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

/// The face over a copy that begins inside the part, along its axis (`n`, out of the part at
/// the seed's face): the face it would have had to come through, by its name.
pub(crate) fn face_over(mesh: &Mesh, begin: P3, n: P3) -> Option<&str> {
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
    over.and_then(|(_, face)| mesh.face_description(face as usize)).filter(|d| !d.is_empty())
}

/// What was measured of an entry of a Hole row that is left out: the one source of its words
/// (`words`). Each variant is a fact found on the exact stock, not a guess from where the
/// entry's axis starts.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Landing<'a> {
    /// Its drill cannot meet the part's bounds.
    OffPart,
    /// Its cut, measured on the stock, removes nothing: it is in an opening that is already
    /// there, named by the wall around it when the part names it. `measured`: the cut was
    /// measured to `NOTHING`'s tolerance (and the words say so).
    InOpening { wall: Option<&'a str>, measured: bool },
    /// It begins inside material, under a face higher than the seed's (named when known), and
    /// would cut there.
    Inside { under: Option<&'a str> },
    /// A counterbore or countersink whose axis is not on a face at the seed's level: how much
    /// of its seat is on the face at that level, as measured (`seat_on_face`).
    Seat(SeatOn),
    /// Up to Next: it drills material and reaches no void to stop in.
    NoGap,
    /// Up to Next: it would cut, but its axis meets no face, so Up to Next has no wall to
    /// start from.
    NoWall,
    /// Up to Next: it would cut, but where it stops cannot be told (the reason, in the words
    /// of the check that found it).
    Unresolved(&'a str),
    /// Its cut, taken after the cuts of the entries before it, removes nothing more: it lies
    /// in the cut of the earlier entry named (`None`: of several together). `measured`: found
    /// by measuring, to `NOTHING`'s tolerance, rather than as the same cut (`same_cut`).
    Coincides { with: Option<&'a str>, measured: bool },
}

/// The words for an entry left out, from what was measured of it: the one place a copy's
/// reason is chosen. They follow "The copy ... " (or "Hole copy N, ").
pub(crate) fn words(landing: Landing) -> (LeftOutKind, String) {
    match landing {
        Landing::OffPart => (LeftOutKind::OffPart, "lands off the part and removes nothing: check the pattern's spacing, count or plane".into()),
        Landing::InOpening { wall, measured } => {
            let place = match wall {
                // A Hole's or a cut cylinder's wall: the opening is that feature's own.
                Some(name) => match name.strip_prefix("the wall of ") {
                    Some(owner) => format!("{}, an opening already there,",
                        owner.split(" along ").next().and_then(|o| o.split(", the piece beside ").next()).unwrap_or(owner)),
                    None => format!("the opening bounded by {name}"),
                },
                None => "an opening of the part".to_owned(),
            };
            (LeftOutKind::InVoid, format!("lands in {place} and removes nothing{}", if measured { NOTHING } else { "" }))
        }
        Landing::Inside { under: Some(name) } => (LeftOutKind::InMaterial,
            format!("begins inside the part, under {name} along its axis, where a drill cannot begin: it is left out")),
        Landing::Inside { under: None } => (LeftOutKind::InMaterial,
            "begins inside the part, under a face higher than the seed's, where a drill cannot begin: it is left out".into()),
        Landing::Seat(SeatOn::Nothing) => (LeftOutKind::NoSeat,
            "is over a lower face or an opening, with no face at the seed's level for its counterbore or countersink to seat on: it is left out".into()),
        Landing::Seat(SeatOn::Part) => (LeftOutKind::NoSeat,
            "would have a seat that is not whole: part of its counterbore or countersink is on the face at the seed's level and part is over an opening, a lower face or past the part's edge: it is left out".into()),
        Landing::Seat(SeatOn::Whole) => (LeftOutKind::NoSeat,
            "has its whole seat on the face at the seed's level, but its axis is over an opening, where a counterbore or countersink is not drilled: it is left out (a known limit)".into()),
        Landing::NoGap => (LeftOutKind::NoGap,
            "drills into material and finds no void to stop in: Up to Next would go through the part".into()),
        Landing::NoWall => (LeftOutKind::PartlyInVoid,
            "would cut, but is left out: its axis meets no face of the part (it is over a hole narrower than the drill or over an edge), so Up to Next has no wall to start from. Choose Blind or Through All".into()),
        Landing::Unresolved(why) => (LeftOutKind::PartlyInVoid, format!("would cut, but is left out: {}", why.trim_end_matches('.'))),
        Landing::Coincides { with: Some(with), measured } => (LeftOutKind::Coincides,
            format!("lands where {with} has already cut, and removes nothing more{}", if measured { NOTHING } else { "" })),
        Landing::Coincides { with: None, measured } => (LeftOutKind::Coincides,
            format!("lands where earlier copies of the row have already cut, and removes nothing more{}", if measured { NOTHING } else { "" })),
    }
}

/// The words for an entry whose cut lies inside the cut of the entry named `with` (a name the
/// window gives it): `words` for `Landing::Coincides`.
pub fn coinciding_words(with: &str, measured: bool) -> String { words(Landing::Coincides { with: Some(with), measured }).1 }

/// How much of a seat is on a face at the seed's level, measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeatOn { Nothing, Part, Whole }

/// How much of the seat of a copy whose axis begins in the air (the ring between the drill's
/// `radius` and the seat's `seat` radius around its axis, at the seed's level) is on a face
/// there: `begins` asked at points across the ring.
pub(crate) fn seat_on_face(mesh: &Mesh, begin: P3, n: P3, radius: f64, seat: f64, seed: Option<crate::FacePick>) -> SeatOn {
    let (u, v) = perpendicular(n);
    let (mut on, mut all) = (0, 0);
    for ring in 0..4 {
        let rho = radius + (seat - radius) * (f64::from(ring) + 0.5) / 4.;
        for k in 0..32 {
            let (s, c) = (std::f64::consts::TAU * f64::from(k) / 32.).sin_cos();
            let p: P3 = std::array::from_fn(|i| begin[i] + rho * (c * u[i] + s * v[i]));
            all += 1;
            if matches!(begins(line_hits(mesh, p, n), n, seed), Begins::OnFace(_)) { on += 1; }
        }
    }
    match on { 0 => SeatOn::Nothing, _ if on == all => SeatOn::Whole, _ => SeatOn::Part }
}

/// The extent of an entry's cut, for telling when a later entry's cut lies inside an earlier
/// one's: the drill begins at `from` and goes along `drill` for `length` (`None`: through).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CutExtent {
    pub from: P3,
    pub drill: P3,
    pub length: Option<f64>,
}

/// How close two entries' beginnings must be to be the same cut, in mm: the same point, to the
/// rounding of a pattern's transform.
const SAME_CUT: f64 = 1e-6;

/// Whether `later` is provably the same cut as `earlier`, or a shorter one of it (both of one
/// row: the same drill and seat): the same direction, the same beginning, and no deeper. Only
/// then does it stand in for measuring; anything else is measured (`bindings::land`).
pub(crate) fn same_cut(earlier: CutExtent, later: CutExtent) -> bool {
    let reach = |l: Option<f64>| l.unwrap_or(f64::INFINITY);
    dot(earlier.drill, later.drill) >= 1. - 1e-12
        && dot(sub(later.from, earlier.from), sub(later.from, earlier.from)).sqrt() <= SAME_CUT
        && reach(later.length) <= reach(earlier.length) + SAME_CUT
}

/// An entry's cut as solids, for measuring it: its drill from where it begins (Through All: past
/// the stock's far side), and its counterbore or countersink at its beginning.
pub(crate) fn cut_solids(mesh: &Mesh, cut: CutExtent, radius: f64, recess: Option<crate::hole_shape::Recess>) -> Vec<Solid> {
    let mut solids = vec![drill_solid(mesh, cut.from, cut.drill, radius, cut.length)];
    if let Some(r) = recess {
        let center: P3 = std::array::from_fn(|i| cut.from[i] + cut.drill[i] * r.depth / 2.);
        let (u, w) = perpendicular(cut.drill);
        let (position, rotation) = crate::placement_from_matrix(std::array::from_fn(|i| [u[i], cut.drill[i], w[i], center[i]]));
        solids.push(Solid::Placed { solid: Box::new(Solid::Cylinder { radius: r.mouth, top_radius: r.bottom, height: r.depth }), position, rotation });
    }
    solids
}

/// The box an entry's cut lies in (its drill and seat, `widest` the larger of their radii).
pub(crate) fn cut_box(mesh: &Mesh, cut: CutExtent, widest: f64) -> ([f64; 3], [f64; 3]) {
    let length = cut.length.unwrap_or_else(|| through_length(mesh, cut.from, cut.drill));
    let end: P3 = std::array::from_fn(|i| cut.from[i] + cut.drill[i] * length);
    let mut lo = [0.; 3];
    let mut hi = [0.; 3];
    for i in 0..3 {
        let spread = widest * (1. - cut.drill[i] * cut.drill[i]).max(0.).sqrt();
        lo[i] = cut.from[i].min(end[i]) - spread;
        hi[i] = cut.from[i].max(end[i]) + spread;
    }
    (lo, hi)
}

/// How far a Through All drill from `begin` goes to pass the stock's far side.
fn through_length(mesh: &Mesh, begin: P3, drill: P3) -> f64 {
    let [lo, hi] = bounds(mesh);
    (0..8).map(|k: usize| {
        let corner: P3 = std::array::from_fn(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
        dot(sub(corner, begin), drill)
    }).fold(0., f64::max) + 1.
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
    let (center, height): (P3, f64) = match length {
        Some(d) => (std::array::from_fn(|i| begin[i] + drill[i] * d / 2.), d),
        // Through All: from its beginning, forward, past the stock's far side; never back
        // into what is behind its beginning.
        None => {
            let far = through_length(mesh, begin, drill);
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

/// What the copy at `p` lands in: the wall of the opening around it, looked for across the
/// drill a little below its point, by its name (`None`: the part does not name it).
pub(crate) fn wall_around(mesh: &Mesh, p: P3, drill: P3, radius: f64) -> Option<&str> {
    let (u, v) = perpendicular(drill);
    let depth = radius.max(0.1);
    let q: P3 = std::array::from_fn(|i| p[i] + depth * drill[i]);
    let wall = (0..16).filter_map(|k| {
        let (s, c) = (std::f64::consts::TAU * f64::from(k) / 16.).sin_cos();
        let across: P3 = std::array::from_fn(|i| c * u[i] + s * v[i]);
        entering(mesh, q, across, 0.)
    }).min_by(|a, b| a.0.total_cmp(&b.0));
    wall.and_then(|(_, face)| mesh.face_description(face as usize)).filter(|d| !d.is_empty())
}
