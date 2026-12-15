use super::{transform_bounds, Document, Item, ItemId, Kind, Solid};
use solid_engine::{
    plane_axes, Constraint, ConstraintId, Curve, CurveId, Outline, Plane, PointId, Profile,
    SketchGeometry, Solved, P2,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
mod inspection;

mod drawing;
mod datums;
pub use datums::SketchDatum;
mod references;
mod paths;
mod topology;
mod sections;
mod fillet;
mod loops;
mod fields;
mod names;
mod relations;
mod centre_rectangle;
mod copies;
mod trim;
mod intersections;
mod offset;
mod points;
mod revolve_axis;
mod ties;
pub use ties::{Dropped, EdgeAnchor, PartEdge, PlacedOn, SketchTie, TargetKind};
pub use revolve_axis::RevolveAxis;
pub use copies::{SketchPattern, SketchPatternLayout, SketchPatternMember, SketchRowDirection};
pub(crate) use copies::PatternEntities;
pub use drawing::{DrawRelation, LooseCurve, SketchPoint};

/// Identifies an outline within its sketch. Address outlines by (ItemId, OutlineId).
pub type OutlineId = u64;
/// Next point, curve and constraint id. The exhausted sentinel is u32::MAX + 1.
pub(crate) type SketchIds = [u64; 3];
fn take_id(next: &mut u64) -> Result<u32, String> {
    let id = u32::try_from(*next).map_err(|_| "No sketch ids left.")?;
    *next += 1;
    Ok(id)
}

/// Why a sketch made from a clicked face keeps only its authored placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FixedFace { Triangles, Ambiguous }

#[derive(Clone, Debug, PartialEq)]
pub struct Sketch {
    pub fixed_face: Option<FixedFace>,
    /// Stock for feature commands. It supplies no geometry to this fixed plane.
    pub(crate) fixed_stock: Option<(ItemId, bool)>,
    datums: datums::Datums,
    inputs: Arc<inspection::Inspected>,
    pub attachment: Option<Box<super::SketchAttachment>>,
    pub plane: Plane,
    pub outlines: Vec<(OutlineId, Vec<CurveId>)>,
    // Construction curves remain available to the solver and to legacy sweep rails.
    pub(crate) construction: BTreeSet<CurveId>,
    // Constraint guides are visible, but never become Sweep rails.
    pub(crate) guides: BTreeSet<CurveId>,
    // Older handwritten files could explicitly own curves in overlapping closed chains.
    pub(crate) legacy_outlines: BTreeSet<OutlineId>,
    // Cap identities carried by surviving curves while their chain is open.
    pub(crate) open_caps: BTreeMap<CurveId, OutlineId>,
    // Preserve the rectangle tool's typed-size editor even after one of its relations is removed.
    pub(crate) rectangles: BTreeSet<OutlineId>,
    pub(crate) curve_numbers: BTreeMap<CurveId, u32>,
    pub(crate) dimension_numbers: BTreeMap<ConstraintId, u32>,
    // The centre and shared endpoints define an arc. Preserve the tool's choice of through
    // point only as long as it describes that exact arc after solving.
    pub(crate) arc_through: BTreeMap<CurveId, P2>,
    pub(crate) explicit_closures: BTreeSet<OutlineId>,
    pub(crate) patterns: Vec<SketchPattern>,
    /// Projected references saved by curve. None means an edge-on projection on the attached face's body.
    pub(crate) projected_sources: BTreeMap<CurveId, Option<ItemId>>,
}

#[derive(Clone)]
enum SketchEdit<'a> {
    Drag(PointId, P2),
    Dimension(ConstraintId),
    Relations(&'a [Constraint]),
    NewGeometry,
    HoldTrimmedPose,
    Corners(OutlineId),
    RetypeCircle(CurveId,PointId),
    Size(CurveId, Vec<PointId>),
}

fn drag_pose(
    geometry: &SketchGeometry, point: PointId, target: P2, anchors: &[PointId],
) -> Result<Solved, solid_engine::SolveError> {
    drag_pose_held(geometry, point, target, anchors).map(|(pose, _)| pose)
}

/// [`drag_pose`], with the points its pose held: the dragged point, and the anchors when the
/// pose kept them. A drag's end settles with these still (N-119); a drag's tick does not settle.
fn drag_pose_held(
    geometry: &SketchGeometry, point: PointId, target: P2, anchors: &[PointId],
) -> Result<(Solved, Vec<PointId>), solid_engine::SolveError> {
    let drag = (point, target);
    let only = vec![point];
    if anchors.is_empty() { return geometry.inspect(Some(drag)).map(|pose| (pose, only)); }
    let with = || anchors.iter().copied().chain([point]).collect::<Vec<_>>();
    let miss = |pose: &Solved| {
        let at = pose.points.iter().find(|(id, _)| *id == point).unwrap().1;
        (at[0] - target[0]).hypot(at[1] - target[1])
    };
    let kept = geometry.inspect_drag_holding(drag, anchors);
    if kept.as_ref().is_ok_and(|pose| miss(pose) <= solid_engine::SMALLEST_LENGTH) {
        return kept.map(|pose| (pose, with()));
    }
    let free = geometry.inspect(Some(drag));
    match (kept, free) {
        (Ok(kept), Ok(free)) if miss(&free) + solid_engine::SMALLEST_LENGTH < miss(&kept) => Ok((free, only)),
        (Ok(kept), _) => Ok((kept, with())),
        (Err(_), free) => free.map(|pose| (pose, only)),
    }
}

impl Sketch {
    pub fn new(plane: Plane) -> Self {
        Self {
            datums: Default::default(),
            inputs: Default::default(),
            attachment:None,
            fixed_face: None,
            fixed_stock: None,
            plane,
            outlines: vec![],
            construction: Default::default(),
            guides: Default::default(),
            legacy_outlines: Default::default(),
            open_caps: Default::default(),
            rectangles: Default::default(),
            curve_numbers: Default::default(),
            dimension_numbers: Default::default(),
            arc_through: Default::default(),
            explicit_closures: Default::default(),
            patterns: Vec::new(),
            projected_sources: Default::default(),
        }
    }
    pub(crate) fn minimum_ids(&self) -> SketchIds {
        fn next<T>(entries: &[(u32, T)]) -> u64 {
            entries.iter().map(|(id, _)| u64::from(*id) + 1).max().unwrap_or(1)
        }
        [next(&self.points), next(&self.curves), next(&self.constraints)]
    }
    pub fn geometry(&self) -> SketchGeometry {
        SketchGeometry {
            origin: self.datum_ids()[0],
            points: self.points.clone(),
            curves: self.curves.clone(),
            constraints: self.constraints.clone(),
        }
    }
    fn curve(&self, id: CurveId) -> Option<Curve> {
        self.curves.iter().find(|(k, _)| *k == id).map(|(_, c)| *c)
    }
    /// Whether curve `id` is a whole circle (Delete's bar reads a rim by it, N-151).
    pub(crate) fn is_circle(&self, id: CurveId) -> bool {
        matches!(self.curve(id), Some(Curve::Circle { .. }))
    }
    fn outline(
        &self,
        g: &SketchGeometry,
        id: OutlineId,
        curves: &[CurveId],
    ) -> Result<Outline, solid_engine::BuildError> {
        use solid_engine::Segment;
        let mut outline = g.outline(curves)?;
        if let Outline::Path { start, segments } = &mut outline {
            for (segment, curve) in segments.iter_mut().zip(curves) {
                if let (Segment::Arc { through, .. }, Some(click)) = (segment, self.arc_through.get(curve)) {
                    *through = *click;
                }
            }
            if segments.len() < curves.len() && self.explicit_closures.contains(&id) {
                segments.push(Segment::Line { to: *start });
            }
        }
        Ok(outline)
    }
    fn try_profile(&self, g: &SketchGeometry) -> Result<Profile, String> {
        let outlines = self
            .outlines
            .iter()
            .map(|(id, curves)| self.outline(g, *id, curves).map_err(|e| format!("Outline {id}: {e}")))
            .collect::<Result<_, _>>()?;
        Ok(Profile { outlines })
    }
    /// A broken contour still carries its cap on the surviving sides. Until it
    /// closes, other contours cannot determine the material of this sketch.
    pub fn has_closed_profile(&self) -> bool {
        !self.outlines.is_empty() && self.open_caps.is_empty()
    }

    pub fn profile(&self) -> Profile {
        if !self.has_closed_profile() {
            return Profile { outlines: vec![] };
        }
        self.try_profile(&self.geometry()).expect("committed loops are valid")
    }
    /// Solve an edit's pose. With the profile, the points the taken solve held, for the settle of
    /// the pose once the edit is taken ([`Self::settle`]).
    fn solve(&mut self, edit: Option<SketchEdit<'_>>, first: SketchIds) -> Result<(Profile, Vec<PointId>), String> {
        let mut moving = BTreeSet::new();
        let relations: &[Constraint] = match edit {
            Some(SketchEdit::Drag(p, to)) => {
                let anchors = self.drag_anchors(p);
                let mut still = Vec::new();
                let profile = self.solve_with(false, |g| {
                    let (pose, held) = drag_pose_held(g, p, to, &anchors)?;
                    g.apply_solution(&pose);
                    still = held;
                    Ok(())
                })?;
                return Ok((profile, still));
            }
            None => return self.solve_with(false, |g| g.solve_edit(None, first[2])).map(|p| (p, vec![])),
            Some(SketchEdit::Size(curve, points)) => {
                // The retyped curve carries the requested size. First try
                // the centred placement, letting linked geometry follow.
                // If the centre must move, release only the point holds.
                let mut trial = self.clone();
                if let Ok(profile) = trial.solve_with(false, |g| g.solve_relation_holding(first[2], &points, &[curve])) {
                    *self = trial;
                    return Ok((profile, points));
                }
                return self.solve_with(false, |g| g.solve_relation_holding(first[2], &[], &[curve]))
                    .map(|p| (p, vec![]));
            }
            Some(SketchEdit::RetypeCircle(curve,center)) => {
                // Propagate a field edit from the picked circle to its linked copies. The
                // permanent constraints still decide whether its requested size can be held.
                let mut trial=self.clone();
                if let Ok(profile)=trial.solve_with(false,|g|g.solve_relation_holding(first[2], &[center], &[curve])) {
                    *self=trial;
                    return Ok((profile, vec![center]));
                }
                return self.solve_with(false, |g|g.solve_edit(None,first[2])).map(|p| (p, vec![]));
            }
            Some(SketchEdit::Corners(id)) => return self.solve_corners(id, first[2]),
            Some(SketchEdit::HoldTrimmedPose) => {
                let held: Vec<_> = self.points.iter().map(|&(id, _)| id).collect();
                return self.solve_with(false, |g| g.solve_edit_holding(first[2], &held, None)).map(|p| (p, held));
            }
            Some(SketchEdit::NewGeometry) => {
                moving.extend(self.points.iter().map(|&(p, _)| p).filter(|&p| u64::from(p) >= first[0]));
                &[]
            }
            Some(SketchEdit::Relations(relations)) => relations,
            Some(SketchEdit::Dimension(id)) => {
                let (_, c) = self.constraints.iter().find(|(k, _)| *k == id).ok_or("Missing dimension.")?;
                std::slice::from_ref(c)
            }
        };
        for &c in relations {
            self.moving_points(c, &mut moving);
        }
        let radius = match relations {
            [Constraint::Radius(curve, _) | Constraint::Diameter(curve, _)] => Some(*curve),
            _ => None,
        };
        // Contacts of every linked round must be free to slide on a shared radius edit.
        let mut linked = BTreeSet::new();
        if let Some(seed) = radius {
            linked.insert(seed);
            loop {
                let count = linked.len();
                for (_, relation) in &self.constraints {
                    if let Constraint::Equal(a, b) = relation {
                        if linked.contains(a) || linked.contains(b) { linked.extend([*a, *b]); }
                    }
                }
                if count == linked.len() { break; }
            }
            for &curve in &linked {
                if matches!(self.curve(curve), Some(Curve::Arc { .. })) {
                    self.moving_points(Constraint::Radius(curve, 0.), &mut moving);
                }
            }
        }
        // Both opposite corners cannot stay fixed on a width edit. Keep the
        // dimensioned edge's start when releasing the rest of an H/V rectangle.
        let rectangle_start = match relations {
            [Constraint::Length(line, _)] => self.rectangle_side_start(*line),
            _ => None,
        };
        let (reference, construction) = match edit {
            Some(SketchEdit::Dimension(_)) => self.dimension_anchors(relations[0]),
            _ => (Vec::new(), Vec::new()),
        };
        let anchors: Vec<_> = reference.iter().chain(&construction).copied().collect::<BTreeSet<_>>().into_iter().collect();
        let held: Vec<_> = self.points.iter().map(|&(p, _)| p)
            .filter(|p| !moving.contains(p) || anchors.binary_search(p).is_ok()).collect();
        let still = [&held[..], &anchors, &construction, &reference, rectangle_start.as_slice()];
        let dimension = matches!(edit, Some(SketchEdit::Dimension(_)));
        if linked.len() > 1 {
            // A shared radius may need to move an attached endpoint. Keep the tangent
            // guides even when none of the temporary point holds can be kept.
            return self.solve_prefer_points(first[2], &still, radius, radius, dimension);
        }
        if let Some(SketchEdit::Relations(added)) = edit {
            if let Some((trial, profile, still)) = self.try_relation_sizes(added, first[2], &held) {
                *self = trial;
                return Ok((profile, still));
            }
        }
        self.solve_prefer_points(first[2], &still, radius, None, dimension)
    }

    fn solve_prefer_points(
        &mut self, first: u64, holds: &[&[PointId]], radius: Option<CurveId>, final_radius: Option<CurveId>, dimension: bool,
    ) -> Result<(Profile, Vec<PointId>), String> {
        // Validate each candidate before accepting it. A failed attempt leaves the
        // pose, including any stored arc through-point, available to the next one.
        for (i, &points) in holds.iter().enumerate() {
            if points.is_empty() || holds[..i].contains(&points) {
                continue;
            }
            let mut trial = self.clone();
            if let Ok(profile) = trial.solve_with(false, |g| g.solve_edit_holding(first, points, radius)) {
                *self = trial;
                return Ok((profile, points.to_vec()));
            }
        }
        self.solve_with(false, |g| if dimension {
            g.solve_typed_dimension(first, final_radius)
        } else if final_radius.is_some() {
            g.solve_edit_holding(first, &[], final_radius)
        } else {
            g.solve_edit(None, first)
        }).map(|p| (p, vec![]))
    }

    fn dimension_anchors(&self, dimension: Constraint) -> (Vec<PointId>, Vec<PointId>) {
        use Constraint::*;
        let reference = match dimension {
            Distance(_, point, _) => vec![point],
            DistanceToLine(_, line, _) | DiameterToLine(_, line, _) | Angle(_, line, _) => {
                self.curve(line).into_iter().flat_map(loops::curve_points).collect()
            }
            _ => Vec::new(),
        };
        let construction = self.construction_curves()
            .filter_map(|id| self.curve(id))
            .flat_map(loops::curve_points)
            .collect::<BTreeSet<_>>().into_iter().collect();
        (reference, construction)
    }

    fn construction_curves(&self) -> impl Iterator<Item = CurveId> + '_ {
        self.construction.iter().copied().filter(|id| !self.guides.contains(id))
    }

    /// What a typed size moved, by the one notice (N-157): each anchor that travelled, how far,
    /// and whether a Fix on it could have held it. A Fix is offered only where the sketch keeps
    /// a freedom after the edit that the moved point or curve has a part in: in a sketch that is
    /// fully constrained after the edit, or where the relations hold the moved thing, the move is
    /// what the relations demand, and a Fix would fight them.
    pub(super) fn dimension_movement(&self, previous: &Self) -> Option<(String, Vec<(String, String, bool)>)> {
        if self.constraints.len() != previous.constraints.len() { return None; }
        let mut changed = self.constraints.iter().zip(&previous.constraints)
            .filter(|(a, b)| a != b);
        let (&(id, constraint), &(old_id, old)) = changed.next()?;
        if changed.next().is_some() || id != old_id || constraint.dimension_value().is_none()
            || std::mem::discriminant(&constraint) != std::mem::discriminant(&old)
            || constraint.operands() != old.operands() { return None; }
        let name = self.constraint_name(id)?;
        let dimension = name.split(" =").next().unwrap();
        let travel = |point| {
            let a = previous.point(point).ok()?;
            let b = self.point(point).ok()?;
            Some((a[0] - b[0]).hypot(a[1] - b[1]))
        };
        // One rule for every kind of size (review AJ F5): the notice names what the size is
        // measured from, where that moved, and every centreline that moved, each by how far; what
        // the size itself sets (a length's line, a distance's first point, an angle's first
        // line) is not named. The line of a distance or a diameter to a line and of an angle are
        // named here as curves; a distance's second point and a typed radius's or diameter's
        // centre below. A length has no reference, and a distance to a round is measured from a
        // round edge of the part, which the part holds.
        let reference_line = match constraint {
            Constraint::DistanceToLine(_, line, _) | Constraint::DiameterToLine(_, line, _)
            | Constraint::Angle(_, line, _) => Some(line),
            _ => None,
        };
        let subjects = self.construction_curves().chain(reference_line).collect::<BTreeSet<_>>();
        // The sketch is inspected only when something moved enough to be said: an edit that
        // moves nothing costs the solver no more than before (settle_cost).
        let solved = std::cell::OnceCell::new();
        let solved = || solved.get_or_init(|| self.inspect().filter(|s| s.freedom > 0)).as_ref();
        let free_point = |point: PointId| solved().is_some_and(|s| s.free_points.contains(&point));
        let free_curve = |curve: CurveId| solved().is_some_and(|s| s.free_radii.contains(&curve))
            || self.curve(curve).is_some_and(|c| loops::curve_points(c).any(free_point));
        let notice = |name: String, displacement: f64, could_hold: &dyn Fn() -> bool| {
            if displacement <= solid_engine::SMALLEST_LENGTH { return None; }
            let distance = format!("{displacement:.6}");
            let distance = distance.trim_end_matches('0').trim_end_matches('.');
            Some((name, distance.to_owned(), could_hold()))
        };
        let mut notices: Vec<_> = subjects.iter().copied().filter(|c| !self.is_part_curve(*c)).filter_map(|curve| {
            let displacement = loops::curve_points(self.curve(curve)?)
                .filter_map(travel).fold(0., f64::max);
            let mut name = self.curve_name(curve)?;
            if self.is_construction(curve) && matches!(self.curve(curve), Some(Curve::Line { .. })) {
                name.push_str(", a centreline,");
            }
            notice(name, displacement, &|| free_curve(curve))
        }).collect();
        // The point a size is measured from: a distance's second point, and the centre of a
        // round curve whose radius or diameter is typed (smalls1 item 8: a radius typed on a
        // free arc threw its centre 64.6 mm away without a word). A centreline circle is
        // named above, as a curve.
        let reference = match constraint {
            Constraint::Distance(_, reference, _) => Some(reference),
            Constraint::Radius(curve, _) | Constraint::Diameter(curve, _) if !subjects.contains(&curve) =>
                self.curve(curve).and_then(|c| c.center()),
            _ => None,
        };
        if let Some(reference) = reference {
            if let Some(note) = travel(reference).filter(|_| !self.is_part_point(reference))
                .and_then(|d| notice(self.point_name(reference), d, &|| free_point(reference))) {
                notices.push(note);
            }
        }
        (!notices.is_empty()).then(|| (dimension.to_owned(), notices))
    }

    fn drag_anchors(&self, dragged: PointId) -> Vec<PointId> {
        let mirrors = self.constraints.iter().filter_map(|&(_, relation)| match relation {
            Constraint::Symmetric(_, _, axis) => Some(axis),
            _ => None,
        });
        let rows = self.patterns.iter().filter_map(|p| match p.layout {
            SketchPatternLayout::Row { direction: SketchRowDirection::Line(line), .. } => Some(line),
            _ => None,
        });
        let rings = self.patterns.iter().filter_map(|p| match p.layout {
            SketchPatternLayout::Ring { pivot, .. } => Some(pivot),
            _ => None,
        });
        self.construction_curves().chain(mirrors).chain(rows).filter_map(|id| self.curve(id))
            .flat_map(loops::curve_points).chain(rings).filter(|&p| p != dragged)
            .collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// The same point move is used for the live preview and the committed edit.
    pub fn preview_point_move(
        &self, geometry: &SketchGeometry, point: PointId, target: P2,
    ) -> Result<Solved, solid_engine::SolveError> {
        drag_pose(geometry, point, target, &self.drag_anchors(point))
    }

    fn rectangle_side_start(&self, line: CurveId) -> Option<PointId> {
        let (_, edges) = self.outlines.iter().find(|(_, edges)| edges.len() == 4 && edges.contains(&line))?;
        let has = |c| self.constraints.iter().any(|(_, r)| *r == c);
        let horizontal_first = has(Constraint::Horizontal(edges[0]));
        for (i, &edge) in edges.iter().enumerate() {
            let horizontal = (i % 2 == 0) == horizontal_first;
            let relation = if horizontal { Constraint::Horizontal(edge) } else { Constraint::Vertical(edge) };
            if !has(relation) { return None; }
        }
        self.rectangle_center_point(edges).or_else(|| self.curve(line)?.ends().map(|(a, _)| a))
    }

    fn moving_points(&self, relation: Constraint, points: &mut BTreeSet<PointId>) {
        use Constraint::*;
        let mut curve = |id| {
            if let Some(c) = self.curve(id) {
                points.extend(loops::curve_points(c));
            }
        };
        match relation {
            Fix(p) => points.extend([p]),
            TranslationX(a,b,_) | TranslationY(a,b,_) | Coincident(a, b) | Distance(a, b, _)
            | HorizontalPoints(a, b) | VerticalPoints(a, b) => points.extend([a, b]),
            ArcContact(p,l) | Midpoint(p,l) | FilletCorner(p, l, _) | PointOn(p, l) | DistanceToLine(p, l, _) | DiameterToLine(p, l, _) => {
                curve(l);
                points.insert(p);
            }
            DistanceToRound(spec, _) => match spec.from {
                solid_engine::RoundDistanceFrom::Point(p) => { points.insert(p); }
                solid_engine::RoundDistanceFrom::Line(line) => curve(line),
            },
            Symmetric(a,b,l) => { curve(l); points.extend([a,b]); }
            Horizontal(l) | Vertical(l) | Length(l, _) | Diameter(l,_) | Radius(l, _) => curve(l),
            OffsetRadius(a,b,_) | Parallel(a, b) | Perpendicular(a, b) | Equal(a, b) | Tangent(a, b) => {
                curve(a);
                curve(b);
            }
            TangentAt(a, b, p) => {
                curve(a);
                curve(b);
                points.insert(p);
            }
            Angle(a, b, _) => {
                if let Some(ends) = self.geometry().angle_far_ends(a, b) {
                    points.extend(ends);
                }
            }
        }
    }

    pub(crate) fn solve_with(
        &mut self,
        stored: bool,
        solve: impl FnOnce(&mut SketchGeometry) -> Result<(), solid_engine::SolveError>,
    ) -> Result<Profile, String> {
        #[cfg(test)]
        fillet::SOLVES.set(fillet::SOLVES.get() + 1);
        self.assign_names()?;
        let mut g = self.geometry();
        let held = self.hold_part(&mut g);
        solve(&mut g).map_err(|e| {
            let message = self.radius_refusal(&e).unwrap_or(e.message);
            let names: Vec<_> = e.failing.iter().filter_map(|id| self.constraint_name(*id)).collect();
            if names.is_empty() {
                message
            } else {
                format!("{} Conflicts with {}.", message, names.join(", "))
            }
        })?;
        held.restore(&mut g);
        self.keep_arc_through(&g);
        let profile = self.try_profile(&g)?;
        for ((id, _), o) in self.outlines.iter().zip(&profile.outlines) {
            if stored { o.validate_stored() } else { o.validate() }.map_err(|e| format!("Outline {id}: {e}"))?;
        }
        self.points = g.points;
        self.curves = g.curves;
        self.constraints = g.constraints;
        Ok(profile)
    }
    /// Keep a tool's arc through-point only while it describes the arc of `g` exactly.
    fn keep_arc_through(&mut self, g: &SketchGeometry) {
        self.arc_through.retain(|id, click| {
            let at = |p| g.points.iter().find(|(k, _)| *k == p).map(|(_, xy)| *xy);
            let Some((_, Curve::Arc { center, start, end, clockwise })) = g.curves.iter().find(|(k, _)| k == id) else {
                return false;
            };
            let (a, b, c) = (at(*start).unwrap(), at(*end).unwrap(), at(*center).unwrap());
            solid_engine::arc_center(a, *click, b).is_ok_and(|arc| arc == (c, *clockwise))
        });
    }

    /// Settle the pose of an edit that is taken (N-119; G1): once, after every check of the edit
    /// has passed, so a refused edit, a trial, a drag's tick and an inspection settle nothing.
    /// `still`: the points the taken solve held. A settled pose whose outlines would not validate
    /// is not taken (the solved pose is stored as it is); the caller checks the rest again.
    /// The settled pose's profile when the settle moved the pose, None when it left it as it was.
    pub(super) fn settle(&mut self, still: &[PointId]) -> Option<Profile> {
        let mut g = self.geometry();
        let held = self.hold_part(&mut g);
        g.settle_to_store(still);
        held.restore(&mut g);
        if g.points == self.points && g.curves == self.curves { return None; }
        let profile = self.try_profile(&g).ok()?;
        if self.outlines.iter().zip(&profile.outlines).any(|(_, o)| o.validate().is_err()) { return None; }
        self.keep_arc_through(&g);
        self.points = g.points;
        self.curves = g.curves;
        Some(profile)
    }

    pub(super) fn axis_points(&self, id: CurveId) -> Result<[P2; 2], String> {
        let curve = self.curve(id).ok_or_else(|| format!("Missing revolve axis curve {id}."))?;
        let Curve::Line { a, b } = curve else {
            return Err("The revolve axis must be a line.".into());
        };
        if self.outlines.iter().any(|(_, edges)| edges.contains(&id)) {
            return Err("The revolve axis belongs to an outline. Pick a loose line.".into());
        }
        Ok([self.point(a)?, self.point(b)?])
    }

    pub(crate) fn check_axis(&self, profile: &Profile, axis: Option<CurveId>) -> Result<(), String> {
        let line = axis.map(|id| self.axis_points(id)).transpose()?.unwrap_or([[0., 0.], [0., 1.]]);
        profile.revolve_frame(self.plane, line).map(|_| ()).map_err(|e| e.message)
    }

    fn typed_outline(&self, id: OutlineId) -> Option<Outline> {
        let (_, curves) = self.outlines.iter().find(|(k, _)| *k == id)?;
        let o = self.outline(&self.geometry(), id, curves).ok()?;
        if self.rectangles.contains(&id) {
            let [[l, b], [r, t]] = o.bounds();
            let scale = (r - l).max(t - b).max(1.);
            let close = |a: f64, b: f64| (a - b).abs() < 1e-9 * scale;
            let corner = |[x, y]: P2| (close(x, l) || close(x, r)) && (close(y, b) || close(y, t));
            if let Outline::Path { start, segments } = &o {
                if corner(*start)
                    && segments.iter().all(|s| matches!(s, solid_engine::Segment::Line { to } if corner(*to)))
                {
                    return Some(Outline::Rect { center: [l + (r - l) / 2., b + (t - b) / 2.], size: [r - l, t - b] });
                }
            }
        }
        Some(o)
    }

    /// The visible diameter, width or height can edit its existing driver.
    pub fn outline_size_dimension(&self, outline: OutlineId, axis: usize) -> Option<(ConstraintId, f64)> {
        let (_, edges) = self.outlines.iter().find(|(id, _)| *id == outline)?;
        self.constraints.iter().find_map(|&(id, c)| {
            if self.is_reference_dimension(c) { return None; }
            match c {
                Constraint::Diameter(curve, value) if axis == 0 && edges == &[curve] => Some((id, value)),
                Constraint::Length(line, value) if axis < 2 && self.rectangles.contains(&outline) && edges.contains(&line) => {
                    let (a, b) = self.curve(line)?.ends()?;
                    let (a, b) = (self.point(a).ok()?, self.point(b).ok()?);
                    ((b[1 - axis] - a[1 - axis]).abs() <= solid_engine::SMALLEST_LENGTH)
                        .then_some((id, value))
                }
                _ => None,
            }
        })
    }

    pub fn radius_refusal(&self, error: &solid_engine::SolveError) -> Option<String> {
        Some(format!("That would shrink {} to nothing", self.curve_name(error.collapsed_curve?)?))
    }
    pub(super) fn curve_name(&self, id: CurveId) -> Option<String> {
        if let Some(datum) = self.datum_axis(id) { return Some(datum.name().into()); }
        Some(format!("{} {}", names::curve_kind(self.curve(id)?), self.curve_numbers.get(&id)?))
    }
    fn constraint_name(&self, id: ConstraintId) -> Option<String> {
        let &(_, c) = self.constraints.iter().find(|(k, _)| *k == id)?;
        self.constraint_label(id, c)
    }
    pub fn point_name(&self, id: PointId) -> String {
        self.point_datum(id).map_or_else(|| format!("Point {id}"), |datum| datum.name().into())
    }

    pub fn constraint_label(&self, id: ConstraintId, c: Constraint) -> Option<String> {
        use Constraint::*;
        let curve = |k| self.curve_name(k).unwrap_or_else(|| format!("Curve {k}"));
        if self.datum_fix(c) { return None; }
        let point = |p| self.point_name(p);
        let number = || self.dimension_numbers[&id];
        let label = match c {
            Fix(p) => format!("Fix: {}", point(p)),
            Coincident(a, b) => format!("Coincident: {}, {}", point(a), point(b)),
            FilletCorner(p, c, _) => format!("Corner: {} on {}", point(p), curve(c)),
            ArcContact(p,c) | PointOn(p, c) => format!("Point on: {}, {}", point(p), curve(c)),
            Horizontal(c) => format!("Horizontal: {}", curve(c)),
            Vertical(c) => format!("Vertical: {}", curve(c)),
            Parallel(a, b) => format!("Parallel: {}, {}", curve(a), curve(b)),
            Perpendicular(a, b) => format!("Perpendicular: {}, {}", curve(a), curve(b)),
            Tangent(a, b) => format!("Tangent: {}, {}", curve(a), curve(b)),
            TangentAt(a, b, p) => format!("Tangent: {}, {} at {}", curve(a), curve(b), point(p)),
            Equal(a, b) => format!("Equal: {}, {}", curve(a), curve(b)),
            Length(_, v) => format!("Length {} = {} mm", number(), shown(v)),
            Distance(_, _, v) => format!("Distance {} = {} mm", number(), shown(v)),
            DistanceToLine(p, c, v) if self.is_construction(c) && !self.guides.contains(&c) && !self.is_part_curve(c) =>
                format!("Radius {} to {} = {} mm", point(p), curve(c), shown(v)),
            DistanceToLine(p, c, v) => format!("Distance {} to {} = {} mm", point(p), curve(c), shown(v)),
            DistanceToRound(spec, value) => self.round_distance_label(spec, value, &curve(spec.rim)),
            Midpoint(p,l) => format!("Midpoint: {}, {}", point(p), curve(l)),
            Symmetric(a,b,l) if [a,b].iter().any(|&p| self.datum_ids()[0] == Some(p)) => {
                format!("Symmetric: {} and {} about {}", point(a), point(b), curve(l))
            }
            Symmetric(a,b,l) => format!("Symmetric: Points {a} and {b} about {}", curve(l)),
            TranslationX(a,b,v) => format!("Pattern X: Points {a} and {b}, {} mm", shown(v)),
            TranslationY(a,b,v) => format!("Pattern Y: Points {a} and {b}, {} mm", shown(v)),
            HorizontalPoints(a,b) => format!("Horizontal: {}, {}", point(a), point(b)),
            VerticalPoints(a,b) => format!("Vertical: {}, {}", point(a), point(b)),
            OffsetRadius(a,b,d) => format!("Offset: {} from {}, {} mm",curve(b),curve(a),shown(d)),
            Diameter(_,v) => format!("Diameter {} = {} mm", number(), shown(v)),
            DiameterToLine(_,_,v) => format!("Diameter {} = Ø{} mm", number(), shown(v)),
            Radius(_, v) => format!("Radius {} = {} mm", number(), shown(v)),
            Angle(_, _, v) => format!("Angle {} = {}°", number(), shown(v)),
        };
        Some(if self.is_reference_dimension(c) { format!("{label} (reference)") } else { label })
    }
}

/// A value in a name: up to three decimals, no trailing zeros (as the panels show numbers).
fn shown(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        text = "0".into();
    }
    text
}

pub(crate) fn valid_height(height: f64) -> bool {
    height.is_finite() && height != 0.
}
pub(crate) fn valid_angle(angle: f64) -> bool {
    angle > 0. && angle <= 360.
}

impl Document {
    /// A new, empty root sketch in the origin-based plane.
    pub fn add_sketch(&mut self, plane: Plane) -> ItemId {
        self.insert_feature("Sketch", Kind::Sketch(Sketch::new(plane)))
    }

    /// Insert and place a sketch in one undo step. Invalid coordinates leave the document alone.
    pub fn add_sketch_placed(&mut self, plane: Plane, position: [f64; 3], rotation: [f64; 3]) -> Option<ItemId> {
        self.add_face_sketch_placed(plane, position, rotation, None)
    }

    pub fn add_face_sketch_placed(&mut self, plane: Plane, position: [f64; 3], rotation: [f64; 3], fixed: Option<(FixedFace, ItemId)>) -> Option<ItemId> {
        let mut sketch = Sketch::new(plane);
        if let Some((reason, stock)) = fixed {
            if !self.item(stock).is_some_and(Item::is_body) { return None; }
            sketch.fixed_face = Some(reason);
            sketch.fixed_stock = Some((stock, false));
        }
        position
            .iter()
            .chain(&rotation)
            .all(|x| x.is_finite())
            .then(|| self.insert_feature_placed("Sketch", Kind::Sketch(sketch), position, rotation))
    }

    fn insert_feature(&mut self, label: &str, kind: Kind) -> ItemId {
        self.insert_feature_placed(label, kind, [0.; 3], [0.; 3])
    }

    fn insert_feature_placed(&mut self, label: &str, kind: Kind, position: [f64; 3], rotation: [f64; 3]) -> ItemId {
        self.insert(Item {
            id: self.next_id,
            name: format!("{label} {}", self.next_number(label)),
            kind,
            position,
            rotation,
            color: self.next_color(),
            density: 1.,
            visible: true,
            part_name: None, plane_link: None,
            pick_names: vec![], suppressed: false,
        })
    }

    fn sketch(&self, id: ItemId) -> Option<&Sketch> {
        self.item(id)?.sketch()
    }

    /// The current outlines, in drawing order and in sketch coordinates.
    pub fn profile_of(&self, sketch: ItemId) -> Option<Profile> {
        Some(self.sketch(sketch)?.profile())
    }

    /// Advisory profile check for the status after an edit. An overlapping outline stays editable.
    pub fn sketch_buildable(&self, sketch: ItemId) -> Result<(), String> {
        self.profile_of(sketch).ok_or("The selected item is not a sketch.")?
            .check_buildable_outlines().map_err(|e| e.message)
    }

    /// Detached geometry for solving a preview on a worker.
    pub fn sketch_geometry(&self, sketch: ItemId) -> Option<SketchGeometry> {
        Some(self.sketch(sketch)?.geometry())
    }
    /// Largest miss (mm) of the dimensions and relations of sketches used
    /// as stored in `id`. The mesh adds the miss of sketches solved against
    /// the part when bounding the digits it can report (N-088, N-323).
    pub fn sketch_miss(&self, id: ItemId) -> f64 {
        let mut seen = std::collections::HashSet::new();
        let mut pending = vec![id];
        let mut worst = 0f64;
        while let Some(id) = pending.pop() {
            if !seen.insert(id) { continue; }
            let Some(item) = self.item(id) else { continue };
            // A sketch with part edges is solved again at build time. The
            // mesh carries that pose's miss, not the stored seed's (N-323).
            if let Some(sketch) = item.sketch().filter(|s| s.part_curves.is_empty()) {
                worst = worst.max(sketch.geometry().miss().min(1.));
            }
            pending.extend(item.input_ids().copied());
        }
        worst
    }
    /// Current degrees of freedom, movable points and redundant constraints.
    pub fn sketch_state(&self, sketch: ItemId) -> Option<&Solved> {
        self.sketch(sketch)?.inspect()
    }
    /// An inspection already completed for this pose. The inner option is empty if it failed.
    pub fn cached_sketch_state(&self, sketch: ItemId) -> Option<Option<&Solved>> {
        self.sketch(sketch)?.cached_inspection()
    }
    pub fn sketch_curve_name(&self, sketch: ItemId, id: CurveId) -> Option<String> {
        self.sketch(sketch)?.curve_name(id)
    }
    pub fn sketch_constraint_name(&self, sketch: ItemId, id: ConstraintId) -> Option<String> {
        let s = self.sketch(sketch)?;
        let c = s.constraints.iter().find(|row| row.0 == id)?.1;
        self.sketch_constraint_label(sketch, id, c)
    }

    /// The legacy typed-size editor can present rectangle fields while the four edges are axis-aligned.
    /// Other loops are returned in the same form as profile_of.
    pub fn sketch_outline(&self, sketch: ItemId, id: OutlineId) -> Option<Outline> {
        self.sketch(sketch)?.typed_outline(id)
    }

    // Allocation happens on the candidate too. Only a committed edit consumes ids, and undo
    // restores the geometry while leaving the high-water marks in the document.
    fn edit_sketch<T>(
        &mut self,
        id: ItemId,
        preference: Option<SketchEdit<'_>>,
        edit: impl FnOnce(&mut Sketch, &mut SketchIds) -> Result<T, String>,
    ) -> Result<(T, bool), String> {
        let typed = match preference {
            Some(SketchEdit::Dimension(key)) => Some(fields::Typed::Driver(key)),
            _ => None,
        };
        self.edit_sketch_checked(id, typed, preference, edit, |_, _| Ok(()))
    }

    fn edit_sketch_checked<T>(
        &mut self,
        id: ItemId,
        typed: Option<fields::Typed>,
        preference: Option<SketchEdit<'_>>,
        edit: impl FnOnce(&mut Sketch, &mut SketchIds) -> Result<T, String>,
        accept: impl FnOnce(&Sketch, &Sketch) -> Result<(), String>,
    ) -> Result<(T, bool), String> {
        let prior = self.sketch(id).ok_or("The selected item is not a sketch.")?;
        let mut sketch = prior.clone();
        let mut ids = self.sketch_next_ids(id, &sketch);
        let first = ids;
        let value = edit(&mut sketch, &mut ids)?;
        sketch.retain_patterns(prior);
        if prior.patterns.iter().any(|pattern| pattern.has_points()
            && !sketch.patterns.iter().any(|kept| kept.id() == pattern.id())) {
            return Err("This edit would break a linked point pattern. Select a seed or copy to edit its Count or Spacing.".into());
        }
        // External holds use the candidate's coordinates. A tool must never reseed
        // a surviving support edge through an ordinary curve that shares its point.
        for &(curve, _) in &prior.part_curves {
            if let Some(kept) = sketch.curve(curve) {
                if Some(kept) != prior.curve(curve)
                    || loops::curve_points(kept).any(|p| sketch.point(p) != prior.point(p))
                {
                    return Err("This geometry follows the part. Release its reference before changing it.".into());
                }
            }
        }
        let parent = self.parent_of(id).and_then(|p| self.item(p));
        if sketch.constraints.len() < prior.constraints.len() {
            let revolve_axis = match parent.map(|p| &p.kind) {
                Some(Kind::Revolve { axis, .. }) => *axis,
                _ => None,
            };
            sketch.discard_unused_datums(revolve_axis);
        }
        let mut next_outline = self.next_outline_id;
        if prior.curves != sketch.curves || prior.outlines != sketch.outlines || prior.construction != sketch.construction {
            sketch.find_outlines(&mut next_outline)?;
        }
        let dimension_edit = matches!(preference, Some(SketchEdit::Dimension(_)));
        let explicit = matches!(preference, Some(SketchEdit::Relations(_)));
        let (profile, still) = match typed {
            Some(field) => sketch.solve_field(prior, field, preference, first)?,
            None => sketch.solve(preference, first)?,
        };
        // What the edit must pass, at the pose it is checked at.
        let checks = |sketch: &Sketch, profile: &Profile| -> Result<(), String> {
            if explicit {
                let added: Vec<_> = sketch.constraints.iter()
                    .map(|&(id, _)| id).filter(|&id| u64::from(id) >= first[2]).collect();
                let mut geometry = sketch.geometry();
                sketch.hold_part(&mut geometry);
                geometry.check_added_constraints(&added).map_err(|e| e.message)?;
            }
            if let Some(Kind::Revolve { axis, .. }) = parent.map(|p| &p.kind) {
                sketch.check_axis(profile, *axis)?;
            }
            if let Some(parent) = parent {
                if sketch.has_closed_profile() || matches!(parent.kind, Kind::Sweep { path, .. } if path == id) {
                    sketch.check_section_input(id, &parent.kind)?;
                }
            }
            Ok(())
        };
        checks(&sketch, &profile)?;
        // Every check has passed: the edit is taken, and its pose is settled to be stored. A settled
        // pose that would not pass the same checks is not taken: the solved pose is stored as it is.
        let solved = sketch.clone();
        if let Some(settled) = sketch.settle(&still) {
            if checks(&sketch, &settled).is_err() { sketch = solved; }
        }
        // A typed value is a condition on the stored pose, including settling. Check
        // before touching the document, the undo stack or any of its allocators.
        if let Some(field) = typed {
            prior.check_followers(&sketch, field)?;
        }
        accept(prior, &sketch)?;
        // Removed curves lose their source names in the same undo step.
        let removed: Vec<_> = sketch.part_curves.iter().enumerate().filter(|(_,r)|sketch.curve(r.0).is_none()).map(|(i,_)|i).collect();
        for &i in removed.iter().rev() {
            let (curve, _) = sketch.part_curves.remove(i);
            sketch.projected_sources.remove(&curve);
        }
        // Compare the pose supplied to this solve, including a rebuilt support.
        // A worker or an edit on the part carries this measurement to the undo step.
        let motion = if dimension_edit { self.sketch_motion(id, prior, &sketch) } else { None };
        let changed = self.change(id, |item| {
            item.kind = Kind::Sketch(sketch);
            for &i in removed.iter().rev() {if item.pick_names.len()>i+1 {item.pick_names.remove(i+1);}}
            // A sketch left with no named pick keeps none: the file reads "[null]" as none, and
            // must open as the bytes it was saved as (delete4: the plate's lost circles deleted).
            if item.pick_names.iter().all(Option::is_none) { item.pick_names.clear(); }
        });
        if changed {
            if let Some(motion) = motion { self.record_sketch_motion(motion); }
            self.sketch_ids.insert(id, ids);
            self.next_outline_id = next_outline;
        }
        Ok((value, changed))
    }
    /// Append a tool's closed outline as one undo step.
    pub fn sketch_add(&mut self, sketch: ItemId, outline: Outline) -> Option<OutlineId> {
        self.try_sketch_add(sketch, outline).ok()
    }
    /// Append an outline, returning a displayable reason if it cannot be committed.
    pub fn try_sketch_add(&mut self, sketch: ItemId, outline: Outline) -> Result<OutlineId, String> {
        self.sketch_add_with(sketch, outline, &[])
    }

    fn new_outline(
        &mut self,
        sketch: ItemId,
        add: impl FnOnce(&mut Sketch, OutlineId, &mut SketchIds) -> Result<(), String>,
    ) -> Result<OutlineId, String> {
        if !self.can_add_outline() {
            return Err("No outline ids left.".into());
        }
        let id = self.next_outline_id;
        self.edit_sketch(sketch, Some(SketchEdit::NewGeometry), |s, ids| add(s, id, ids))?;
        self.next_outline_id = self.next_outline_id.max(id + 1);
        Ok(id)
    }
    pub fn sketch_set(&mut self, sketch: ItemId, id: OutlineId, outline: Outline) -> bool {
        self.try_sketch_set(sketch, id, outline).unwrap_or(false)
    }
    /// Retype a loop. Ok(false) means the constraints kept the current geometry.
    pub fn try_sketch_set(&mut self, sketch: ItemId, id: OutlineId, outline: Outline) -> Result<bool, String> {
        self.set_outline_checked(sketch, id, &outline, false, |_| true)
    }
    pub fn sketch_remove(&mut self, sketch: ItemId, id: OutlineId) -> bool {
        self.try_sketch_remove(sketch, id).unwrap_or(false)
    }
    pub fn try_sketch_remove(&mut self, sketch: ItemId, id: OutlineId) -> Result<bool, String> {
        self.edit_sketch(sketch, None, |s, _| s.remove_outline(id)).map(|(_, changed)| changed)
    }
    /// Insert a relation or driving dimension, solve, and return its stable sketch-local id.
    pub fn sketch_constrain(&mut self, sketch: ItemId, c: Constraint) -> Result<ConstraintId, String> {
        Ok(self.sketch_constrain_many(sketch, &[c])?[0])
    }
    /// A measured gap keeps straight sides parallel when they are not held that way yet.
    pub fn sketch_constrain_dimension(
        &mut self, sketch: ItemId, dimension: Constraint, parallel: Option<(CurveId, CurveId)>,
    ) -> Result<ConstraintId, String> {
        if let Some((a, b)) = parallel {
            let s = self.sketch(sketch).ok_or("Pick a sketch.")?;
            let mut g = s.geometry();
            s.hold_part(&mut g);
            if g.needs_parallel(a, b).map_err(|e| e.message)? {
                // Locate first, then keep both lines pointing the same way. The
                // parallel relation is implicit in the dimension operation.
                return Ok(self.sketch_constrain_many(sketch, &[dimension, Constraint::Parallel(a, b)])?[0]);
            }
        }
        self.sketch_constrain(sketch, dimension)
    }
    /// Apply one toolbar operation to several entities in a single solve and undo step.
    pub fn sketch_constrain_many(
        &mut self,
        sketch: ItemId,
        constraints: &[Constraint],
    ) -> Result<Vec<ConstraintId>, String> {
        let source = self.sketch(sketch).ok_or("The selected item is not a sketch.")?;
        if constraints.iter().any(|&c| matches!(c, Constraint::DistanceToRound(spec, _) if !source.is_part_curve(spec.rim))) {
            return Err("Pick a round edge of the part for this dimension.".into());
        }
        if constraints.iter().any(|&c| c.dimension_value().is_none() && source.operands_are_external(c)) {
            return Err("The relation is redundant. The part already holds the picked geometry.".into());
        }
        let (added, changed) = self.edit_sketch(sketch, Some(SketchEdit::Relations(constraints)), |s, ids| {
            constraints.iter().map(|&c| s.add_constraint(c, ids)).collect()
        })?;
        if changed {
            match constraints {
                [Constraint::Diameter(..)] => self.name_last_edit("Diameter"),
                [Constraint::Midpoint(..)] => self.name_last_edit("Midpoint"),
                _ => {}
            }
        }
        Ok(added)
    }
    pub fn sketch_unconstrain(&mut self, sketch: ItemId, id: ConstraintId) -> bool {
        self.edit_sketch(sketch, None, |s, _| {
            let index = s.constraints.iter().position(|(k, _)| *k == id).ok_or("Missing constraint.")?;
            if s.datum_fix(s.constraints[index].1) { return Err("Sketch datums are fixed.".into()); }
            s.constraints.remove(index);
            Ok(())
        })
        .is_ok()
    }
    /// Edit the driving value in millimetres or degrees. Return a panel-ready error on failure.
    pub fn sketch_set_dimension(&mut self, sketch: ItemId, id: ConstraintId, value: f64) -> Result<(), String> {
        use Constraint::*;
        if self.sketch(sketch).is_some_and(|s| s.constraints.iter().any(|&(k,c)| k==id && s.is_reference_dimension(c))) {
            return Err("This reference dimension measures the part. Change the part to change its size.".into());
        }
        let (diameter, changed) = self.edit_sketch(sketch, Some(SketchEdit::Dimension(id)), |s, _| {
            let (_, c) = s.constraints.iter_mut().find(|(k, _)| *k == id).ok_or("Missing dimension.")?;
            match c {
                Length(_, v) | Distance(_, _, v) | DistanceToLine(_, _, v) | DiameterToLine(_, _, v) | DistanceToRound(_, v) | Radius(_, v) | Diameter(_,v) | Angle(_, _, v) => {
                    *v = value
                }
                _ => return Err(format!("Constraint {id} is not a driving dimension.")),
            }
            Ok(matches!(c, Diameter(..) | DiameterToLine(..)))
        })?;
        if diameter && changed { self.name_last_edit("Change Diameter"); }
        Ok(())
    }

    /// Change the way a distance across a revolve axis is written. Its physical
    /// offset is unchanged and the stable ID still selects the same dimension.
    pub fn sketch_set_axis_measure(&mut self, sketch: ItemId, id: ConstraintId, diameter: bool) -> Result<(), String> {
        if self.sketch_axis_measure(sketch, id).ok_or("Pick a dimension to a centreline.")? == diameter {
            return Ok(());
        }
        self.edit_sketch(sketch, None, |s, _| {
            let (_, c) = s.constraints.iter_mut().find(|(key, _)| *key == id).unwrap();
            *c = match *c {
                Constraint::DistanceToLine(p, axis, radius) if (2. * radius).is_finite() => {
                    Constraint::DiameterToLine(p, axis, 2. * radius)
                }
                Constraint::DiameterToLine(p, axis, diameter) => Constraint::DistanceToLine(p, axis, 0.5 * diameter),
                _ => return Err("The diameter is too large to store.".into()),
            };
            let kind = names::dimension_kind(*c);
            let number = s.dimension_numbers.get(&id);
            if s.constraints.iter().any(|&(other, c)| other != id && names::dimension_kind(c) == kind
                && s.dimension_numbers.get(&other) == number) {
                s.dimension_numbers.remove(&id);
            }
            Ok(())
        })?;
        self.name_last_edit("Change how the axis dimension is shown");
        Ok(())
    }
    /// Commit a finished drag. A fixed point stays where it is and creates no undo step.
    pub fn sketch_move_point(&mut self, sketch: ItemId, p: PointId, to: P2) -> Result<(), String> {
        if self.sketch(sketch).is_some_and(|s|s.is_part_point(p)){return Err("This point follows the part. Release its reference to move it.".into())}
        self.edit_sketch(sketch, Some(SketchEdit::Drag(p, to)), |_, _| Ok(())).map(|_| ())
    }

    fn root_profile(&self, id: ItemId) -> Option<&Sketch> {
        let s = self.sketch(id)?;
        (s.has_closed_profile() && self.parent_of(id).is_none()).then_some(s)
    }

    /// Make a one-sided extrusion from a nonempty root sketch.
    pub fn extrude(&mut self, sketch: ItemId, height: f64) -> Option<ItemId> {
        self.check_feature_inputs(&[sketch]).ok()?;
        self.root_profile(sketch)?;
        if !valid_height(height) {
            return None;
        }
        Some(self.insert_feature("Extrude", Kind::Extrude { sketch, height, both: false, draft: 0. }))
    }

    /// Turn a nonempty root sketch about its v axis.
    pub fn revolve(&mut self, sketch: ItemId, angle: f64) -> Option<ItemId> {
        self.insert_revolve(sketch, None, angle).ok()
    }

    /// The directed axis is a loose line of this sketch. Either side can contain the profile.
    pub fn revolve_about(&mut self, sketch: ItemId, axis: CurveId, angle: f64) -> Result<ItemId, String> {
        self.insert_revolve(sketch, Some(axis), angle)
    }
    fn insert_revolve(&mut self, sketch: ItemId, axis: Option<CurveId>, angle: f64) -> Result<ItemId, String> {
        self.check_feature_inputs(&[sketch])?;
        let s = self.root_profile(sketch).ok_or("Revolve needs an unused sketch with a closed outline.")?;
        if !valid_angle(angle) {
            return Err("The revolve angle must be greater than zero and at most 360 degrees.".into());
        }
        s.check_axis(&s.profile(), axis)?;
        Ok(self.insert_feature("Revolve", Kind::Revolve { sketch, angle, axis }))
    }

    /// Select a different line, or None to restore the plane's vertical axis.
    pub fn set_revolve_axis(&mut self, id: ItemId, axis: Option<CurveId>) -> Result<(), String> {
        let Some(Kind::Revolve { sketch, .. }) = self.item(id).map(|i| &i.kind) else {
            return Err("Pick a revolve feature to change its axis.".into());
        };
        let s = self.sketch(*sketch).expect("a revolve owns its sketch");
        s.check_axis(&s.profile(), axis)?;
        self.change(id, |i| {
            if let Kind::Revolve { axis: current, .. } = &mut i.kind {
                *current = axis
            }
        });
        Ok(())
    }

    /// Set the total signed height and whether the extrusion straddles the plane.
    pub fn set_extrude(&mut self, id: ItemId, height: f64, both: bool) -> bool {
        let single_sided = self.parent_of(id).and_then(|parent| self.extrusion_settings(parent))
            .is_some_and(|s| s.tool == id && matches!(s.end, crate::ExtrusionEnd::UpToFace | crate::ExtrusionEnd::UpToNext));
        valid_height(height) && (!both || !single_sided)
            && self.change(id, |item| {
                if let Kind::Extrude { height: h, both: b, .. } = &mut item.kind {
                    *h = height;
                    *b = both;
                }
            })
    }

    /// Set the turn in degrees, greater than zero and at most 360.
    pub fn set_revolve(&mut self, id: ItemId, angle: f64) -> bool {
        valid_angle(angle)
            && self.change(id, |item| {
                if let Kind::Revolve { angle: a, .. } = &mut item.kind {
                    *a = angle;
                }
            })
    }

    pub(super) fn sketch_solid(&self, id: ItemId, feature: impl FnOnce(Profile, Plane) -> Solid) -> Option<Solid> {
        let item = self.item(id)?;
        let sketch = item.sketch()?;
        if !sketch.has_closed_profile() {
            return Some(Solid::Invalid(format!("{} has no closed outline", item.name)));
        }
        Some(item.place(feature(sketch.profile(), sketch.plane)))
    }

    /// Conservative bounds for adding a primitive, without building a solid on the UI thread.
    /// A partial revolve fits inside the full turn about its axis.
    pub(super) fn feature_bounds(
        &self,
        id: ItemId,
        extrusion: Option<(f64, bool)>,
        axis: Option<CurveId>,
    ) -> [[f64; 3]; 2] {
        let item = self.item(id).expect("a feature owns its sketch");
        let sketch = item.sketch().expect("a feature input is a sketch");
        if !sketch.has_closed_profile() {
            return [item.position; 2];
        }
        let profile = sketch.profile();
        let (profile, plane, position, rotation) = if let Some(axis) = axis {
            let line = sketch.axis_points(axis).expect("committed revolve axis");
            let (radial, at, rotate) = profile.revolve_frame(sketch.plane, line).expect("committed revolve profile");
            let (at, rotate) = solid_engine::compose_placements((item.position, item.rotation), (at, rotate));
            (radial, Plane::Xy, at, rotate)
        } else {
            (profile, sketch.plane, item.position, item.rotation)
        };
        let (u, v, n) = plane_axes(plane);
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for outline in &profile.outlines {
            let [[u0, v0], [u1, v1]] = outline.bounds();
            let (us, ns) = match extrusion {
                Some((h, true)) => ([u0, u1], [-h / 2., h / 2.]),
                Some((h, false)) => ([u0, u1], [0., h]),
                None => {
                    let radius = u0.abs().max(u1.abs());
                    ([-radius, radius], [-radius, radius])
                }
            };
            // Each world axis is exactly one signed sketch axis, so opposite corners suffice.
            for (x, y, z) in [(us[0], v0, ns[0]), (us[1], v1, ns[1])] {
                for axis in 0..3 {
                    let p = x * u[axis] + y * v[axis] + z * n[axis];
                    min[axis] = min[axis].min(p);
                    max[axis] = max[axis].max(p);
                }
            }
        }
        transform_bounds(position, rotation, [min, max])
    }
}
