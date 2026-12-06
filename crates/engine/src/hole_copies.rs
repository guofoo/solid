//! Placement and material tests for the nominal drills of a Hole row. The binding
//! pass records one decision per drill. Both evaluators build its accepted cutters.
use crate::display::{cross, dot, sub, unit};
use crate::{Mesh, Solid, P3};

pub(crate) mod section;

/// Transient evaluation data. A later repeater moves every nominal entry, including
/// those omitted from this build. Both geometry backends consume the accepted drills.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HoleLayout {
    pub(crate) count: Option<HoleCount>,
    pub(crate) entries: crate::BuiltHoleRow,
    pub(crate) left_out: Vec<LeftOutCopy>,
    /// Position within the repeater, independent of display names.
    pub(crate) slots: Vec<u32>,
    /// False for every moved drill, even when a later row keeps its seed position.
    pub(crate) originals: Vec<bool>,
    /// The drill locations were authored as sketch points, including a single unnamed point.
    pub(crate) sketch_points: bool,
    /// Sketch point id when the original seed has several drills.
    pub(crate) points: Vec<Option<u32>>,
    /// The original curved-face seat for each nominal drill, in stock coordinates.
    pub(crate) round_seeds: Vec<Option<crate::FacePick>>,
    pub(crate) supports: Vec<Option<crate::FacePick>>,
    pub(crate) cuts: Vec<(usize, Drill)>,
    /// A row with no new cut passes its placed input body on.
    /// Keep this beside the nominal drill locations so a later row can move them.
    pub(crate) passed_body: Option<std::sync::Arc<Solid>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drill {
    pub at: crate::FacePick,
    pub clearance: f64,
    pub length: f64,
}

impl HoleLayout {
    pub(crate) fn needs_placement(&self, seed: Option<crate::FacePick>, entries: &[crate::FacePick]) -> bool {
        self.count.is_none() && (!self.slots.is_empty() || entries.len() != 1 || seed.as_slice() != entries)
    }
}

/// Physical holes cut, including the seed position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoleCount {
    pub owner: u64,
    pub cut: u32,
    pub of: u32,
}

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
    /// Sketch point id within a multi-drill seed.
    pub point: Option<u32>,
    /// Positions of the seed's inner repeaters, from the Hole outward.
    pub seed_positions: Vec<(u64, u32)>,
    /// One-based nominal drill within the moved seed row, including its omitted drills.
    pub(crate) seed_ordinal: usize,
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
    pub(crate) proof: Option<CutProof>,
}

impl LeftOutCopy {
    pub fn point_description(&self) -> Option<String> {
        if self.seed_positions.is_empty() {
            return self.point.map(|point| format!("the hole at point {point}"));
        }
        let mut drill = format!("the hole at point {} of its seed row", self.seed_ordinal);
        if let Some(point) = self.point {
            drill.push_str(&format!(" (sketch point {point})"));
        }
        Some(drill)
    }

    pub fn coincides_with(&self, earlier: &str) -> String {
        self.proof.map_or_else(
            || self.reason.clone(),
            |proof| words(Landing::Coincides { with: Some(earlier), proof }).1,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CutProof {
    Contained,
    Bounded,
    Measured,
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
    TooClose,
}

/// The native topology merges faces below approximately 1.5e-4 mm (N-109).
/// Change this limit when the kernel can retain closer distinct bore walls.
pub(crate) const BORE_SEPARATION_MM: f64 = 1.5e-4;

/// Distance accuracy requested from the trimmed face / drill line intersection.
pub(crate) const ROUND_ENTRY_MM: f64 = 1e-8;

/// Roundoff in an axial distance computed from these two positions. A coordinate
/// perpendicular to the axis contributes nothing to the error budget.
pub(crate) fn plane_tolerance(a: P3, b: P3, n: P3) -> f64 {
    let scale: f64 = (0..3).map(|i| n[i].abs() * (a[i].abs() + b[i].abs())).sum();
    128. * f64::EPSILON * scale.max(1.)
}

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
    dot(seed.normal, hit.normal) >= 1. - 1e-12
        && dot(sub(hit.point, seed.point), seed.normal).abs()
            <= plane_tolerance(seed.point, hit.point, seed.normal)
}

/// The one rule for where a flat-face copy begins, from every crossing of its axis line with
/// the part's faces: `(distance along the outward normal n from the beginning, the face's
/// outward normal there and point)`, and the seed's own face (where the seed begins, `None`
/// when it is not known). The binding pass asks this once for each
/// nominal drill using the trimmed crossings of the original stock.
///
/// First, is the seed's own face on this copy's axis? Then the copy is on it, above or below
/// its level, and begins where its axis meets it (the nearest such crossing to its level, if
/// the face is in pieces). Otherwise the copy is over or under a different face: on it at its
/// level to axial roundoff, in the air over it, or inside material under it.
pub(crate) fn begins(
    hits: impl IntoIterator<Item = (f64, crate::FacePick)>,
    begin: P3,
    n: P3,
    seed: Option<crate::FacePick>,
) -> Begins {
    let mut own: Option<(f64, crate::FacePick)> = None;
    let mut on: Option<(f64, crate::FacePick)> = None;
    let mut above: Option<(f64, bool)> = None;
    for (t, hit) in hits {
        let facing = dot(hit.normal, n);
        if facing.abs() < 1e-10 {
            continue;
        }
        if facing > 0. && seed.is_some_and(|s| on_seed_face(s, hit)) {
            if own.is_none_or(|(d, _)| t.abs() < d) {
                own = Some((t.abs(), hit));
            }
            continue;
        }
        if t.abs() <= plane_tolerance(begin, hit.point, n) {
            if facing > 0. && on.is_none_or(|(d, _)| t.abs() < d) {
                on = Some((t.abs(), hit));
            }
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

pub(crate) fn triangle_hits(
    triangles: impl Iterator<Item = [P3; 3]>,
    p: P3,
    n: P3,
) -> Vec<(f64, crate::FacePick)> {
    triangles
        .filter_map(|[a, b, c]| {
            let normal = cross(sub(b, a), sub(c, a));
            let denom = dot(normal, n);
            let scale = dot(normal, normal);
            if denom.abs() <= 1e-12 * scale.sqrt() {
                return None;
            }
            let t = dot(normal, sub(a, p)) / denom;
            let hit: P3 = std::array::from_fn(|i| p[i] + t * n[i]);
            [(a, b), (b, c), (c, a)]
                .iter()
                .all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
                .then(|| Some((t, crate::FacePick { point: hit, normal: unit(normal)? })))
                .flatten()
        })
        .collect()
}

/// The face over a copy that begins inside the part, along its axis (`n`, out of the part at
/// the seed's face): the face it would have had to come through, by its name.
pub(crate) fn face_over(mesh: &Mesh, begin: P3, n: P3) -> Option<&str> {
    let over = mesh
        .face_triangles()
        .filter_map(|(face, [a, b, c])| {
            let normal = cross(sub(b, a), sub(c, a));
            let denom = dot(normal, n);
            if denom <= 0. {
                return None;
            }
            let t = dot(normal, sub(a, begin)) / denom;
            if !(t > plane_tolerance(begin, a, n)) {
                return None;
            }
            let hit: P3 = std::array::from_fn(|i| begin[i] + t * n[i]);
            let scale = dot(normal, normal);
            [(a, b), (b, c), (c, a)]
                .iter()
                .all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
                .then_some((t, face))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    over.and_then(|(_, face)| mesh.face_description(face as usize)).filter(|d| !d.is_empty())
}

/// What was measured of an entry of a Hole row that is left out: the one source of its words
/// (`words`). Each variant is a fact found on the exact stock, not a guess from where the
/// entry's axis starts.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Landing<'a> {
    /// Its drill cannot meet the part's bounds.
    OffPart,
    PointOffPart,
    Close { distance: f64, previous: &'a str },
    /// Its cut, measured on the stock, removes nothing: it is in an opening that is already
    /// there, named by the wall around it when the part names it. `measured`: the cut was
    /// measured to `NOTHING`'s tolerance (and the words say so).
    InOpening {
        wall: Option<&'a str>,
        measured: bool,
    },
    /// It begins inside material, under a face higher than the seed's (named when known), and
    /// would cut there.
    Inside {
        under: Option<&'a str>,
    },
    /// A counterbore or countersink whose axis is not on a face at the seed's level: how much
    /// of its seat is on the face at that level, as measured (`seat_on_face`).
    Seat(SeatOn),
    InsideRound(f64),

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
    /// by measuring, to `NOTHING`'s tolerance, rather than by a closed bound on the cutter.
    Coincides {
        with: Option<&'a str>,
        proof: CutProof,
    },
}

/// A length or angle in a drill report. Preserve a nonzero sub-nanometre
/// separation in scientific notation when nine decimal places would hide it.
pub fn drill_measure(value: f64) -> String {
    let trim = |s: &str| s.trim_end_matches('0').trim_end_matches('.').to_owned();
    if value != 0. && value.abs() < 1e-9 {
        let scientific = format!("{value:.9e}");
        let (digits, exponent) = scientific.split_once('e').unwrap();
        return format!("{}e{exponent}", trim(digits));
    }
    if value == 0. { return "0".into(); }
    trim(&format!("{value:.9}"))
}

/// The words for an entry left out, from what was measured of it: the one place a copy's
/// reason is chosen. They follow "The copy ... " (or "Hole copy N, ").
pub(crate) fn words(landing: Landing) -> (LeftOutKind, String) {
    match landing {
        Landing::PointOffPart => (LeftOutKind::OffPart, "lands off the part and removes nothing: move the sketch point onto the part".into()),
        Landing::Close { distance, previous } => {
            let mut mm = drill_measure(distance);
            if distance < BORE_SEPARATION_MM && mm == drill_measure(BORE_SEPARATION_MM) {
                mm = format!("just under {mm}");
            }
            (LeftOutKind::TooClose, format!("is {mm} mm from {previous}, closer than two bores can be told apart: it is left out"))
        }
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
        Landing::Seat(SeatOn::OffLine(distance)) => (LeftOutKind::NoSeat,
            format!("meets the round face {} mm off the seed's line: it is left out", drill_measure(distance))),
        Landing::Seat(SeatOn::OtherRadius { seed, copy }) => (LeftOutKind::NoSeat,
            format!("meets the cone at radius {} mm (seed radius {} mm): it is left out", drill_measure(copy), drill_measure(seed))),
        Landing::InsideRound(depth) => (LeftOutKind::InMaterial,
            format!("begins inside the part, {} mm below the round face along its axis: it is left out", drill_measure(depth))),
        Landing::Seat(SeatOn::RoundLevel(distance)) => (LeftOutKind::NoSeat,
            format!("begins {} mm {} the round face along its axis: it is left out", drill_measure(distance.abs()), if distance < 0. { "above" } else { "below" })),
        Landing::Seat(SeatOn::OtherAngle) => (LeftOutKind::NoSeat,
            "meets the round face at a different angle from the seed: it is left out".into()),
        Landing::Seat(SeatOn::RoundEdge) => (LeftOutKind::NoSeat,
            "would have a seat that is not whole on the round face: its ring crosses the edge of that face: it is left out".into()),
        Landing::Seat(SeatOn::MissingRoundFace) => (LeftOutKind::NoSeat,
            "has no matching round face under its seat: it is left out".into()),
        Landing::Seat(SeatOn::Unverified) => (LeftOutKind::NoSeat,
            "is left out because the boundary of its seat could not be verified".into()),
        Landing::NoGap => (LeftOutKind::NoGap,
            "drills into material and finds no void to stop in: Up to Next would go through the part".into()),
        Landing::NoWall => (LeftOutKind::PartlyInVoid,
            "would cut, but is left out: its axis meets no face of the part (it is over a hole narrower than the drill or over an edge), so Up to Next has no wall to start from. Choose Blind or Through All".into()),
        Landing::Unresolved(why) => (LeftOutKind::PartlyInVoid, format!("would cut, but is left out: {}", why.trim_end_matches('.'))),
        Landing::Coincides { with, proof } => {
            let previous = with.map_or_else(|| "earlier copies of the row have".into(), |name| format!("{name} has"));
            let detail = match proof {
                CutProof::Contained => "and its drill fits entirely within that cut".into(),
                CutProof::Measured => format!("and removes nothing more{NOTHING}"),
                CutProof::Bounded => "and can remove less than 0.0005 mm3, by the bound on its cutter".into(),
            };
            (LeftOutKind::Coincides, format!("lands where {previous} already cut, {detail}"))
        }
    }
}

/// The words for an entry whose cut lies inside the cut of the entry named `with` (a name the
/// window gives it): `words` for `Landing::Coincides`.
pub fn coinciding_words(with: &str, measured: bool) -> String {
    words(Landing::Coincides {
        with: Some(with),
        proof: if measured { CutProof::Measured } else { CutProof::Contained },
    })
    .1
}

/// How much of a seat is on a face at the seed's level, measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SeatOn {
    Unverified,
    OffLine(f64),
    OtherRadius { seed: f64, copy: f64 },
    /// Signed distance from the entry to the outward crossing along the drill normal.
    RoundLevel(f64),
    OtherAngle,
    RoundEdge,
    MissingRoundFace,
    Nothing,
    Part,
    Whole,
}

/// Test the continuous ring against each boundary of its supporting plane. One
/// interior witness suffices when no boundary crosses the connected annulus.
#[derive(Clone, Copy)]
pub(crate) struct SeatRing {
    pub round_seed: Option<crate::FacePick>,
    pub center: P3,
    pub axis: P3,
    pub plane_normal: Option<P3>,
    pub shaft: f64,
    pub mouth: f64,
}

impl SeatRing {
    pub fn witness(self) -> P3 {
        let dir = perpendicular(self.axis).0;
        std::array::from_fn(|i| self.center[i] + 0.5 * (self.shaft + self.mouth) * dir[i])
    }

    pub fn radial(self, p: P3) -> P3 {
        cross(sub(p, self.center), self.axis)
    }

    pub(crate) fn on_plane(self, face: crate::FacePick) -> bool {
        self.plane_normal.is_none_or(|n| dot(face.normal, n) >= 1. - 1e-12)
            && dot(face.normal, self.axis) > 0.
            && dot(sub(face.point, self.center), face.normal).abs()
                <= plane_tolerance(face.point, self.center, face.normal)
    }

    pub fn crosses_segment(self, ends: [P3; 2]) -> bool {
        let [a, b] = ends.map(|p| self.radial(p));
        let ab = sub(b, a);
        let t = if dot(ab, ab) > 0. { (-dot(a, ab) / dot(ab, ab)).clamp(0., 1.) } else { 0. };
        let closest = std::array::from_fn(|i| a[i] + t * ab[i]);
        dot(closest, closest) < self.mouth * self.mouth && dot(a, a).max(dot(b, b)) > self.shaft * self.shaft
    }

    /// The facet stock's planar boundary after cancelling internal triangulation edges.
    fn on_facets(self, mesh: &Mesh, ids: &[usize]) -> SeatOn {
        use std::collections::HashSet;
        let mut boundary = HashSet::new();
        let mut inside = false;
        let key = |p: P3| p.map(|x| (x + 0.).to_bits());
        for (id, t) in mesh.face_triangles().filter(|(id, _)| ids.contains(&(*id as usize))) {
            let normal = mesh.face_info[id as usize].normal.unwrap();
            let w = self.witness();
            let along = dot(sub(t[0], w), normal) / dot(normal, self.axis);
            let p: P3 = std::array::from_fn(|j| w[j] + along * self.axis[j]);
            let edges = [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]];
            inside |= edges.iter().all(|&[a, b]| dot(cross(sub(b, a), sub(p, a)), normal) >= 0.);
            for segment in edges {
                let mut ends = segment.map(key);
                ends.sort_unstable();
                if !boundary.insert(ends) {
                    boundary.remove(&ends);
                }
            }
        }
        if boundary.into_iter().any(|ends| self.crosses_segment(ends.map(|bits| bits.map(f64::from_bits)))) {
            return SeatOn::Part;
        }
        if inside {
            SeatOn::Whole
        } else {
            SeatOn::Nothing
        }
    }
}

pub(crate) fn seat_on_face(mesh: &Mesh, ring: SeatRing) -> Option<SeatOn> {
    let faces: Vec<_> = mesh
        .face_info
        .iter()
        .enumerate()
        .filter_map(|(i, f)| {
            let normal = f.normal?;
            ring.on_plane(crate::FacePick { point: f.middle, normal }).then_some(i)
        })
        .collect();
    if faces.is_empty() {
        return Some(SeatOn::Nothing);
    }
    if !mesh.exact {
        return Some(ring.on_facets(mesh, &faces));
    }
    let w = ring.witness();
    let mut partial = 0;
    let mut unknown = false;
    for i in faces {
        let face = &mesh.face_info[i];
        let n = face.normal?;
        let t = dot(sub(face.middle, w), n) / dot(n, ring.axis);
        let witness = std::array::from_fn(|i| w[i] + t * ring.axis[i]);
        match mesh.measure_trims.get(&(i as u32)).and_then(|trim| {
            Some((
                trim.crosses_seat(ring.center, ring.axis, ring.shaft, ring.mouth)?,
                trim.contains_with_margin(witness, 0.)?,
            ))
        }) {
            Some((false, true)) => return Some(SeatOn::Whole),
            Some((true, _)) => partial += 1,
            Some((false, false)) => (),
            None => unknown = true,
        }
    }
    // When several pieces cross the ring their shared edge can be internal.
    if unknown || partial > 1 {
        None
    } else if partial == 1 {
        Some(SeatOn::Part)
    } else {
        Some(SeatOn::Nothing)
    }
}

/// The extent of an entry's cut, for telling when a later entry's cut lies inside an earlier
/// one's: the drill begins at `from` and goes along `drill` for `length` (`None`: through).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CutExtent {
    pub from: P3,
    pub drill: P3,
    pub length: Option<f64>,
    pub clearance: f64,
}

/// Upper bound on the volume extending beyond an earlier parallel drill. A translated
/// disk sweeps at most its diameter times the lateral displacement. The end caps sweep
/// their area times the axial displacement. Apply that bound to shaft and seat separately.
pub(crate) fn additional_volume_bound(
    mesh: &Mesh,
    earlier: CutExtent,
    later: CutExtent,
    radius: f64,
    recess: Option<crate::hole_shape::Recess>,
) -> f64 {
    let length = |c: CutExtent| c.length.unwrap_or_else(|| through_length(mesh, c.from, c.drill));
    let delta = sub(later.from, earlier.from);
    // The recess on an inclined face extends above its mouth. Bound its actual
    // tool, including the outward growth of a countersink.
    if earlier.drill != later.drill || earlier.clearance != 0. || later.clearance != 0. {
        let parts = |e: CutExtent| {
            crate::hole_shape::drill_parts([0.; 3], e.drill.map(|x| -x), length(e), e.clearance, radius, recess)
        };
        let (Ok((a, head_a)), Ok((b, head_b))) = (parts(earlier), parts(later)) else {
            return f64::INFINITY;
        };
        // Corresponding points of the two convex tools differ by at most d.
        // The outer parallel shell of the enclosing ball bounds that volume
        // (surface area and mean breadth are monotone for convex bodies).
        let shell = |a: &crate::hole_shape::RoundCutter, b: &crate::hole_shape::RoundCutter| {
            let r = b.top.max(b.bottom).hypot(b.height / 2.);
            // Subtract the cutter-local centres before adding a tiny station shift.
            let shift = std::array::from_fn(|i| delta[i] + (b.center[i] - a.center[i]));
            let axis = sub(a.normal, b.normal);
            let d = dot(shift, shift).sqrt()
                + dot(axis, axis).sqrt() * r
                + ((a.height - b.height) / 2.).hypot((a.top - b.top).abs().max((a.bottom - b.bottom).abs()));
            let enclosing = a.top.max(a.bottom).hypot(a.height / 2.);
            4. * std::f64::consts::PI * d * (enclosing * enclosing + enclosing * d + d * d / 3.)
        };
        return shell(&a, &b) + head_a.zip(head_b).map_or(0., |(a, b)| shell(&a, &b));
    }
    let axial = dot(delta, later.drill);
    let lateral = cross(delta, later.drill);
    let lateral = dot(lateral, lateral).sqrt();
    let bound = |r: f64, h: f64, prior: f64| {
        let end = (-axial).max(0.) + (axial + (h - prior)).max(0.);
        2. * r * h * lateral + std::f64::consts::PI * r * r * end
    };
    let shaft = bound(radius, length(later), length(earlier));
    // Translating a frustum along its axis sweeps at most its largest section at each end.
    let seat = recess.map_or(0., |s| {
        bound(s.mouth.max(s.bottom), length(later).min(s.depth), length(earlier).min(s.depth))
            + std::f64::consts::PI * s.mouth.powi(2) * axial.abs()
    });
    shaft + seat
}

/// Measure the extra material between parallel, coextensive bores. When every
/// stock boundary through the new disk is perpendicular to its axis, the occupied
/// axial intervals are constant across that disk. Integrate the crescent itself,
/// avoiding cancellation between two large integral volumes. Works on multiple
/// layers, rotated stock and through or blind holes.
pub(crate) fn parallel_removes_material(
    mesh: &Mesh,
    prior: impl Iterator<Item = CutExtent>,
    second: CutExtent,
    r: f64,
    recess: Option<crate::hole_shape::Recess>,
    stop: &dyn Fn() -> bool,
) -> Option<bool> {
    if second.clearance != 0. {
        return None;
    }
    let outer = recess.map_or(r, |seat| seat.mouth);
    let mut nearest: Option<(P3, f64)> = None;
    let mut offsets = Vec::new();
    let mut collinear = true;
    for first in prior {
        if first.clearance != 0. || first.drill != second.drill || first.length != second.length {
            return None;
        }
        let offset = sub(second.from, first.from);
        if dot(offset, second.drill) != 0. {
            return None;
        }
        let dist2 = dot(offset, offset);
        if let Some((other, _)) = nearest {
            // For co-linear centres on one side, convexity of the disk makes
            // every overlap with a farther bore a subset of the nearest overlap.
            collinear &= cross(other, offset) == [0.; 3] && dot(other, offset) >= 0.;
        }
        offsets.push(offset);
        if nearest.is_none_or(|(_, d)| dist2 < d) {
            nearest = Some((offset, dist2));
        }
    }
    let (delta, _) = nearest?;
    let axis = second.drill;
    if !mesh.exact || mesh.face_boundaries.len() != mesh.face_info.len() {
        return None;
    }
    // Curved walls outside the full cutter cannot interrupt its stock layers.
    // A coaxial wall wholly inside the shaft may still change the *crescent*
    // when the bores are far apart, so leave that case to the general measure.
    for (id, (face, bounds)) in mesh.face_info.iter().zip(&mesh.face_boundaries).enumerate() {
        if let Some(normal) = face.normal {
            if cross(normal, axis) != [0.; 3] && !bounds.curved_trims.is_empty() {
                return None;
            }
        } else {
            let cylinder = mesh.round_face(id)?;
            if cross(cylinder.axis, axis) != [0.; 3] {
                return None;
            }
            let across = cross(sub(cylinder.center, second.from), axis);
            if (dot(across, across).sqrt() - cylinder.diameter / 2.).abs() <= outer {
                return None;
            }
        }
    }
    let project = |p| {
        let v = sub(p, second.from);
        let h = dot(v, axis);
        (h, std::array::from_fn(|j| v[j] - h * axis[j]))
    };
    for (id, tri) in mesh.face_triangles() {
        let Some(n) = mesh.face_info[id as usize].normal else { continue };
        if cross(n, axis) == [0.; 3] {
            continue;
        }
        let pts = tri.map(project);
        if pts.iter().all(|(h, _)| *h <= 0.) || second.length.is_some_and(|l| pts.iter().all(|(h, _)| *h >= l)) {
            continue;
        }
        let [a, b, c] = pts.map(|(_, p)| p);
        // The perpendicular projection can collapse a triangle onto a segment.
        let q = if dot(cross(sub(b, a), sub(c, a)), axis) == 0. {
            [[a, b], [b, c], [c, a]]
                .map(|[a, b]| makepad_csg_brep_model::query::on_segment([0.; 3], a, b))
                .into_iter()
                .min_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)))?
        } else {
            makepad_csg_brep_model::query::on_triangle([0.; 3], a, b, c)
        };
        if dot(q, q) < outer * outer {
            return None;
        }
    }
    let mut hits = line_hits(mesh, second.from, axis);
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    let d = dot(delta, delta).sqrt();
    let section = |radius| {
        if collinear {
            return Some(crescent_area(radius, d));
        }
        let (u, v) = perpendicular(axis);
        let mut centers = offsets.iter().map(|&p| [dot(p, u), dot(p, v)]).collect::<Vec<_>>();
        centers.push([0.; 2]);
        crate::hole_shape::parallel::added_area(&centers, radius, stop)
    };
    let shaft_area = section(r)?;
    let head_area = match recess {
        Some(seat) if seat.mouth == seat.bottom => section(seat.mouth)?,
        _ => 0.,
    };
    let mut enter = None;
    let mut volume = 0.;
    let mut unmeasured_seat = false;
    for (t, face) in hits {
        if dot(face.normal, axis) < 0. {
            enter = Some(t.max(0.));
        } else if let Some(start) = enter.take() {
            let end = t.min(second.length.unwrap_or(f64::INFINITY));
            if end <= start {
                continue;
            }
            let seat_end = recess.map_or(start, |seat| seat.depth.clamp(start, end));
            volume += (end - seat_end) * shaft_area;
            if seat_end > start {
                let seat = recess?;
                if seat.mouth == seat.bottom {
                    volume += (seat_end - start) * head_area;
                } else if !collinear {
                    // The shaft beyond this seat is independent of its taper.
                    // Its measured volume alone can establish that material was cut.
                    unmeasured_seat = true;
                } else {
                    let taper = (seat.mouth - seat.bottom) / seat.depth;
                    let radii = [start, seat_end].map(|z| seat.mouth - taper * z);
                    let integral = radii.map(|r| integrated_crescent(r, d));
                    // At a very shallow taper subtraction may lose digits.
                    // The area is monotone between these two radii.
                    let thickness = seat_end - start;
                    let layer = (integral[0] - integral[1]) / taper;
                    volume += layer
                        .clamp(thickness * crescent_area(radii[1], d), thickness * crescent_area(radii[0], d));
                }
            }
        }
    }
    if volume >= crate::combination::COUNTED_MM3 {
        Some(true)
    } else if unmeasured_seat {
        None
    } else {
        Some(false)
    }
}

fn crescent_area(radius: f64, separation: f64) -> f64 {
    let half = (separation / 2.).min(radius);
    2. * (radius.powi(2) * (half / radius).asin() + half * ((radius - half) * (radius + half)).sqrt())
}

// Antiderivative in radius of the exposed area of two equal disks. A conical
// seat changes radius linearly with depth. At r=d/2 the two expressions agree.
fn integrated_crescent(r: f64, d: f64) -> f64 {
    let a = d / 2.;
    if a == 0. {
        return 0.;
    }
    if r <= a {
        return std::f64::consts::PI * r.powi(3) / 3.;
    }
    let tangent = ((r - a) * (r + a)).sqrt();
    (2. * r.powi(3) * (a / r).asin() + 4. * a * r * tangent - 2. * a.powi(3) * (r / a).acosh()) / 3.
}

/// An entry's cut as solids, for measuring it: its drill from where it begins (Through All: past
/// the stock's far side), and its counterbore or countersink at its beginning.
pub(crate) fn cut_tools(
    mesh: &Mesh,
    cut: CutExtent,
    radius: f64,
    recess: Option<crate::hole_shape::Recess>,
) -> Result<Vec<crate::hole_shape::RoundCutter>, crate::BuildError> {
    let length = cut.length.unwrap_or_else(|| through_length(mesh, cut.from, cut.drill));
    let (shaft, head) =
        crate::hole_shape::drill_parts(cut.from, cut.drill.map(|x| -x), length, cut.clearance, radius, recess)?;
    Ok(head.into_iter().chain([shaft]).collect())
}

impl crate::hole_shape::RoundCutter {
    pub(crate) fn solid(&self) -> Solid {
        let rotation = self.rotation();
        Solid::Placed {
            solid: Box::new(Solid::Cylinder { radius: self.bottom, top_radius: self.top, height: self.height }),
            position: self.center,
            rotation,
        }
    }
}

/// Enclose the complete cutters, including the extended uphill lip.
pub(crate) fn cut_box(tools: &[crate::hole_shape::RoundCutter]) -> (P3, P3) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for t in tools {
        for i in 0..3 {
            let spread = t.height / 2. * t.normal[i].abs()
                + t.top.max(t.bottom) * (1. - t.normal[i].powi(2)).max(0.).sqrt();
            let rounding = 8. * f64::EPSILON * (t.center[i].abs() + spread).max(1.);
            lo[i] = lo[i].min(t.center[i] - spread - rounding);
            hi[i] = hi[i].max(t.center[i] + spread + rounding);
        }
    }
    (lo, hi)
}

/// How far a Through All drill from `begin` goes to pass the stock's far side.
pub(crate) fn through_length(mesh: &Mesh, begin: P3, drill: P3) -> f64 {
    let [lo, hi] = bounds(mesh);
    (0..8)
        .map(|k: usize| {
            let corner: P3 = std::array::from_fn(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
            dot(sub(corner, begin), drill)
        })
        .fold(0., f64::max)
        + 1.
}

/// Only the original sketch/radial seed is deliberately lifted from curved
/// preview stock. Its uncertainty is the display chord plus the stored lift.
pub(crate) fn along_window() -> f64 {
    crate::sketch_holes::ROUND_ENTRY_LIFT + crate::exact::DISPLAY_CHORD
}

fn perpendicular(d: P3) -> (P3, P3) {
    let other = if d[0].abs() < 0.9 { [1., 0., 0.] } else { [0., 1., 0.] };
    let u = unit(cross(d, other)).unwrap_or([0., 0., 1.]);
    (u, cross(d, u))
}

/// The nearest face the half-line from `p` along `d` enters at or after `from`.
fn entering(mesh: &Mesh, p: P3, d: P3, from: f64) -> Option<(f64, u32)> {
    mesh.face_triangles()
        .filter_map(|(face, [a, b, c])| {
            let normal = cross(sub(b, a), sub(c, a));
            let denom = dot(normal, d);
            if denom >= 0. {
                return None;
            }
            let t = dot(normal, sub(a, p)) / denom;
            if !(t >= from) {
                return None;
            }
            let hit: P3 = std::array::from_fn(|i| p[i] + t * d[i]);
            let scale = dot(normal, normal);
            [(a, b), (b, c), (c, a)]
                .iter()
                .all(|&(x, y)| dot(cross(sub(y, x), sub(hit, x)), normal) >= -1e-12 * scale)
                .then_some((t, face))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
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
    let (position, rotation) =
        crate::placement_from_matrix(std::array::from_fn(|i| [u[i], drill[i], w[i], center[i]]));
    Solid::Placed { solid: Box::new(Solid::Cylinder { radius, top_radius: radius, height }), position, rotation }
}

fn bounds(mesh: &Mesh) -> [P3; 2] {
    mesh.exact_bounds.unwrap_or(mesh.facet_bounds)
}

/// Whether the copy's drill, a cylinder of `radius` from `begin` along `drill` for `length`
/// (or the whole line), cannot meet the stock's bounds at all: off the part.
pub(crate) fn off_part(mesh: &Mesh, begin: P3, drill: P3, radius: f64, length: Option<f64>) -> bool {
    off_bounds(bounds(mesh), begin, drill, radius, length)
}

/// The same, against the part's bounds.
pub(crate) fn off_bounds([lo, hi]: [P3; 2], begin: P3, drill: P3, radius: f64, length: Option<f64>) -> bool {
    let (mut near, mut far) = (0.0_f64, length.unwrap_or(f64::INFINITY));
    for i in 0..3 {
        let (low, high) = (lo[i] - radius, hi[i] + radius);
        if drill[i] == 0. {
            if begin[i] < low || begin[i] > high {
                return true;
            }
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
    let wall = (0..16)
        .filter_map(|k| {
            let (s, c) = (std::f64::consts::TAU * f64::from(k) / 16.).sin_cos();
            let across: P3 = std::array::from_fn(|i| c * u[i] + s * v[i]);
            entering(mesh, q, across, 0.)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    wall.and_then(|(_, face)| mesh.face_description(face as usize)).filter(|d| !d.is_empty())
}
