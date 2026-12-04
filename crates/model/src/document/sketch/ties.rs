//! Which curves a point placed at a place is tied to (N-093, N-095). The document decides it;
//! the window asks for the hover and for the click, with the same question, and shows what it
//! was told.
use super::*;
use solid_engine::ProjectedCurve;

/// What a placed point is tied to: a curve of the sketch, one of its own axes, a point of it,
/// its origin, or an edge of the part projected into a sketch on a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchTie {
    Curve(CurveId),
    Axis(SketchDatum),
    /// On a point of the sketch: the new point is that point (a corner shared by identity, or
    /// coincident with it).
    Point(PointId),
    /// On the sketch's origin.
    Origin,
    /// On edge `index` of the part's edges the window passed in (`PartEdge`): its first or last
    /// end, its centre, or anywhere along it.
    Edge(usize, EdgeAnchor),
}

/// Where on a projected edge of the part a point is tied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeAnchor {
    First,
    Last,
    Center,
    Curve,
}

/// An edge of the part as the sketch sees it, a candidate like the sketch's own curves.
#[derive(Clone, Debug)]
pub struct PartEdge {
    pub curve: ProjectedCurve,
    /// Whether its first and its last end are corners a point can land on.
    pub ends: [bool; 2],
    pub name: Option<solid_engine::PickName>,
}

impl SketchTie {
    /// The drawing relation that ties new corner `corner` to this curve. An edge of the part is
    /// converted into the sketch first, by the window's part snap, and has none here.
    pub fn relation(self, corner: usize) -> Option<DrawRelation> {
        Some(match self {
            Self::Curve(curve) => DrawRelation::PointOn(corner, curve),
            Self::Axis(axis) => DrawRelation::OnAxis(corner, axis),
            Self::Point(point) => DrawRelation::Coincident(corner, point),
            Self::Origin => DrawRelation::Origin(corner),
            Self::Edge(..) => return None,
        })
    }
}

/// The kinds of thing a click can land on. A new kind (a projected outline, say) is a new
/// variant here, its candidates in `Sketch::place_on`, and a row of the table of pairs in
/// `app/src/sketch_tools/on_curve/tests/review.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TargetKind {
    Point,
    Origin,
    EdgeEnd,
    Crossing,
    Curve,
    Edge,
    Axis,
}

impl TargetKind {
    /// A point-like target: one place, not a curve through the pointer.
    fn pointlike(self) -> bool {
        matches!(self, Self::Point | Self::Origin | Self::EdgeEnd | Self::Crossing)
    }
}

/// Where a point placed near curves goes, and everything it is tied to there.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedOn {
    pub at: P2,
    pub ties: Vec<SketchTie>,
    /// What was chosen, and how many other candidates of its kind were exactly as near (said
    /// in the status).
    pub kind: TargetKind,
    pub alike: usize,
    /// The words for the part's edges among the ties, by index.
    pub edge_names: Vec<(usize, String)>,
}

impl PlacedOn {
    /// The sketch point the new point is, when it landed on one.
    pub fn point(&self) -> Option<PointId> {
        self.ties.iter().find_map(|t| match t { SketchTie::Point(p) => Some(*p), _ => None })
    }
}

/// A coordinate as the status writes it: to the micrometre, without trailing zeros.
fn show(x: f64) -> String {
    let s = format!("{:.3}", if x.abs() < 5e-4 { 0. } else { x });
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn length(v: P2) -> f64 {
    v[0].hypot(v[1])
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// A curve as a place: a segment (an axis is a long one), or a circle or an arc of it.
#[derive(Clone, Copy, Debug)]
enum Locus {
    Line { a: P2, b: P2, whole: bool },
    Round { center: P2, radius: f64, sweep: Option<(P2, P2, bool)> },
}

impl Locus {
    fn projected(curve: ProjectedCurve) -> Self {
        match curve {
            ProjectedCurve::Line { a, b } => Self::Line { a, b, whole: false },
            ProjectedCurve::Circle { center, radius } => Self::Round { center, radius, sweep: None },
            ProjectedCurve::Arc { center, start, end, clockwise } =>
                Self::Round { center, radius: length(sub(start, center)), sweep: Some((start, end, clockwise)) },
        }
    }

    fn of(curve: Curve, g: &SketchGeometry) -> Option<Self> {
        let at = |id| g.points.iter().find(|(k, _)| *k == id).map(|(_, p)| *p);
        Some(match curve {
            Curve::Line { a, b } => Self::Line { a: at(a)?, b: at(b)?, whole: false },
            Curve::Circle { center, radius } => Self::Round { center: at(center)?, radius, sweep: None },
            Curve::Arc { center, start, end, clockwise } => {
                let (c, s, e) = (at(center)?, at(start)?, at(end)?);
                Self::Round { center: c, radius: length(sub(s, c)), sweep: Some((s, e, clockwise)) }
            }
        })
    }

    /// The angle travelled from the arc's start to `p`, against its own sweep to the end.
    fn within_sweep(center: P2, (s, e, clockwise): (P2, P2, bool), p: P2, slack: f64) -> bool {
        let turn = |q: P2| {
            let (u, v) = (sub(s, center), sub(q, center));
            let angle = cross(u, v).atan2(dot(u, v));
            (if clockwise { -angle } else { angle }).rem_euclid(std::f64::consts::TAU)
        };
        let full = turn(e);
        let at = turn(p);
        at <= full || length(sub(p, s)) <= slack || length(sub(p, e)) <= slack
    }

    /// The distance from `p` to the curve as drawn.
    fn distance(self, p: P2) -> f64 {
        match self {
            Self::Line { a, b, whole } => {
                let v = sub(b, a);
                let n = dot(v, v);
                if n == 0. { return length(sub(p, a)); }
                let t = dot(sub(p, a), v) / n;
                let t = if whole { t } else { t.clamp(0., 1.) };
                length(sub(p, [a[0] + t * v[0], a[1] + t * v[1]]))
            }
            Self::Round { center, radius, sweep } => {
                let radial = (length(sub(p, center)) - radius).abs();
                match sweep {
                    Some(arc @ (s, e, _)) if !Self::within_sweep(center, arc, self.foot(p).unwrap_or(s), 0.) =>
                        length(sub(p, s)).min(length(sub(p, e))),
                    _ => radial,
                }
            }
        }
    }

    /// The nearest place on the curve's line or circle (an arc's circle; the sweep is
    /// checked by `holds`).
    fn foot(self, p: P2) -> Option<P2> {
        match self {
            Self::Line { a, b, .. } => {
                let v = sub(b, a);
                let n = dot(v, v);
                if n == 0. { return None; }
                let t = dot(sub(p, a), v) / n;
                Some([a[0] + t * v[0], a[1] + t * v[1]])
            }
            Self::Round { center, radius, .. } => {
                let d = sub(p, center);
                let n = length(d);
                if n == 0. { return None; }
                Some([center[0] + radius * d[0] / n, center[1] + radius * d[1] / n])
            }
        }
    }

    /// Whether `p` lies on the curve as drawn, to `tolerance`.
    fn holds(self, p: P2, tolerance: f64) -> bool {
        self.distance(p) <= tolerance
    }

    /// The places where two curves' lines or circles meet (then kept where both are drawn).
    fn meet(self, other: Self) -> Vec<P2> {
        use Locus::*;
        match (self, other) {
            (Line { a, b, .. }, Line { a: c, b: d, .. }) => {
                let (u, v) = (sub(b, a), sub(d, c));
                let denominator = cross(u, v);
                // Parallel lines do not cross: the test is of directions, free of where they lie.
                if denominator.abs() <= 1e-12 * length(u) * length(v) { return vec![]; }
                let t = cross(sub(c, a), v) / denominator;
                vec![[a[0] + t * u[0], a[1] + t * u[1]]]
            }
            (Line { a, b, .. }, Round { center, radius, .. }) | (Round { center, radius, .. }, Line { a, b, .. }) => {
                let u = sub(b, a);
                let n = length(u);
                if n == 0. { return vec![]; }
                let u = [u[0] / n, u[1] / n];
                let t0 = dot(sub(center, a), u);
                let foot = [a[0] + t0 * u[0], a[1] + t0 * u[1]];
                let h = length(sub(center, foot));
                if h > radius { return vec![]; }
                let s = (radius * radius - h * h).max(0.).sqrt();
                vec![[foot[0] - s * u[0], foot[1] - s * u[1]], [foot[0] + s * u[0], foot[1] + s * u[1]]]
            }
            (Round { center: c1, radius: r1, .. }, Round { center: c2, radius: r2, .. }) => {
                let d = length(sub(c2, c1));
                if d == 0. || d > r1 + r2 || d < (r1 - r2).abs() { return vec![]; }
                let a = (r1 * r1 - r2 * r2 + d * d) / (2. * d);
                let h = (r1 * r1 - a * a).max(0.).sqrt();
                let u = [(c2[0] - c1[0]) / d, (c2[1] - c1[1]) / d];
                let m = [c1[0] + a * u[0], c1[1] + a * u[1]];
                vec![[m[0] - h * u[1], m[1] + h * u[0]], [m[0] + h * u[1], m[1] - h * u[0]]]
            }
        }
    }
}

impl Sketch {
    /// What a click lands on (N-093, N-095): the one place that decides it, asked with the same
    /// question for the hover and for the click. Every kind of target is a candidate: a point of
    /// the sketch, the origin, an end or a centre of a part's edge, a crossing of two curves, a
    /// curve of the sketch, an edge of the part, a sketch axis; the grid comes last. Within
    /// `reach` (the snap's radius on the screen, in sketch millimetres at the pointer) the
    /// nearest curve under the pointer wins, unless a point-like target lies ON that curve (the
    /// same place on what was clicked, said more exactly: an end, a crossing) or is itself
    /// nearer to the pointer than the curve is. Two equally near are ranked by kind, then by id:
    /// the same every time. The answer is the place and everything through it, and nothing
    /// after this moves the point or works the ties out again; `None` means the grid's own
    /// place, untied.
    pub fn place_on(&self, g: &SketchGeometry, edges: &[PartEdge], pointer: P2, grid: P2, reach: f64,
        moving: Option<PointId>) -> Option<PlacedOn> {
        // "The same place" is a fraction of the reach, a length on the screen: the same at the
        // origin and a million millimetres from it.
        let tolerance = reach * 1e-6;
        let uses = |c: &Curve| moving.is_some_and(|p| super::loops::curve_points(*c).any(|q| q == p));
        // Every curve under the pointer: the sketch's own, then the part's edges.
        let mut near: Vec<(SketchTie, Locus, f64)> = g.curves.iter()
            .filter(|(id, c)| self.datum_axis(*id).is_none() && !uses(c))
            .filter_map(|&(id, c)| {
                let locus = Locus::of(c, g)?;
                let d = locus.distance(pointer);
                (d <= reach).then_some((SketchTie::Curve(id), locus, d))
            })
            .collect();
        // Where two of the part's edges project onto the same curve, the first is the one (the
        // window orders them: the sketch's own boundary, then the visible one).
        let same = |a: ProjectedCurve, b: ProjectedCurve| {
            let at = |p: P2, q: P2| length(sub(p, q)) <= tolerance;
            match (a, b) {
                (ProjectedCurve::Line { a, b }, ProjectedCurve::Line { a: c, b: d }) => (at(a, c) && at(b, d)) || (at(a, d) && at(b, c)),
                (ProjectedCurve::Circle { center, radius }, ProjectedCurve::Circle { center: c, radius: r }) => at(center, c) && (radius - r).abs() <= tolerance,
                (ProjectedCurve::Arc { center, start, end, .. }, ProjectedCurve::Arc { center: c, start: s, end: e, .. }) =>
                    at(center, c) && ((at(start, s) && at(end, e)) || (at(start, e) && at(end, s))),
                _ => false,
            }
        };
        // An edge already converted into the sketch is that sketch curve: the sketch's own
        // curve and its ends are the candidates, not the edge a second time.
        let at = |id| g.points.iter().find(|(k, _)| *k == id).map(|(_, p)| *p);
        let drawn: Vec<ProjectedCurve> = g.curves.iter().filter_map(|&(_, c)| Some(match c {
            Curve::Line { a, b } => ProjectedCurve::Line { a: at(a)?, b: at(b)? },
            Curve::Circle { center, radius } => ProjectedCurve::Circle { center: at(center)?, radius },
            Curve::Arc { center, start, end, clockwise } => ProjectedCurve::Arc { center: at(center)?, start: at(start)?, end: at(end)?, clockwise },
        })).collect();
        let edges: Vec<(usize, &PartEdge)> = edges.iter().enumerate()
            .filter(|(i, e)| !edges[..*i].iter().any(|f| same(f.curve, e.curve)) && !drawn.iter().any(|d| same(*d, e.curve)))
            .collect();
        near.extend(edges.iter().filter_map(|&(i, e)| {
            let locus = Locus::projected(e.curve);
            let d = locus.distance(pointer);
            (d <= reach).then_some((SketchTie::Edge(i, EdgeAnchor::Curve), locus, d))
        }));
        let through = |at: P2| near.iter().filter(|(_, l, _)| l.holds(at, tolerance)).map(|(t, ..)| *t).collect::<Vec<_>>();
        let key = |t: &SketchTie| match t {
            SketchTie::Curve(c) => u64::from(*c),
            SketchTie::Edge(i, _) => (1 << 32) + *i as u64,
            _ => 0,
        };
        // Every candidate: (distance from the pointer, kind, a tie-breaking id, place, ties,
        // the curve it is, for a curve-like target).
        let mut candidates: Vec<(f64, TargetKind, u64, P2, Vec<SketchTie>, Option<Locus>)> = Vec::new();
        for &(id, at) in &g.points {
            if Some(id) == moving || matches!(self.point_datum(id), Some(SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis)) { continue; }
            let d = length(sub(at, pointer));
            if d > reach { continue; }
            if self.point_datum(id) == Some(SketchDatum::Origin) {
                candidates.push((d, TargetKind::Origin, 0, at, vec![SketchTie::Origin], None));
            } else {
                candidates.push((d, TargetKind::Point, u64::from(id), at, vec![SketchTie::Point(id)], None));
            }
        }
        if !g.points.iter().any(|&(id, _)| self.point_datum(id) == Some(SketchDatum::Origin)) {
            let d = length(pointer);
            if d <= reach { candidates.push((d, TargetKind::Origin, 0, [0.; 2], vec![SketchTie::Origin], None)); }
        }
        for &(i, e) in &edges {
            let ends = match e.curve {
                ProjectedCurve::Line { a, b } => vec![(a, EdgeAnchor::First, e.ends[0]), (b, EdgeAnchor::Last, e.ends[1])],
                ProjectedCurve::Arc { center, start, end, .. } => vec![(start, EdgeAnchor::First, e.ends[0]),
                    (end, EdgeAnchor::Last, e.ends[1]), (center, EdgeAnchor::Center, true)],
                ProjectedCurve::Circle { center, .. } => vec![(center, EdgeAnchor::Center, true)],
            };
            for (at, anchor, corner) in ends {
                let d = length(sub(at, pointer));
                if corner && d <= reach {
                    candidates.push((d, TargetKind::EdgeEnd, (1 << 32) + i as u64, at, vec![SketchTie::Edge(i, anchor)], None));
                }
            }
        }
        for (i, (ta, a, _)) in near.iter().enumerate() {
            for (tb, b, _) in &near[i + 1..] {
                // A crossing has a curve of the sketch in it; two edges of the part meet at
                // their ends, which are candidates of their own.
                if matches!((ta, tb), (SketchTie::Edge(..), SketchTie::Edge(..))) { continue; }
                for at in a.meet(*b) {
                    let d = length(sub(at, pointer));
                    if a.holds(at, tolerance) && b.holds(at, tolerance) && d <= reach {
                        candidates.push((d, TargetKind::Crossing, key(ta) << 33 | key(tb), at, through(at), None));
                    }
                }
            }
        }
        for &(tie, locus, d) in &near {
            let on = |p: P2| locus.foot(p).filter(|q| locus.holds(*q, tolerance));
            // On the curve where the grid puts it across, or under the pointer: the curve's own
            // place, never a grid place beside it.
            let Some(at) = on(grid).filter(|q| length(sub(*q, pointer)) <= reach).or_else(|| on(pointer)) else { continue };
            let mut ties = vec![tie];
            ties.extend(through(at).into_iter().filter(|t| *t != tie));
            let kind = if matches!(tie, SketchTie::Edge(..)) { TargetKind::Edge } else { TargetKind::Curve };
            candidates.push((d, kind, key(&tie), at, ties, Some(locus)));
        }
        // A sketch axis is drawn only as the grid's own line: a point goes on it where the grid
        // puts it there, never pulled onto it from a grid place beside it.
        for (axis, along, off, at, line) in [
            (SketchDatum::HorizontalAxis, grid[1], pointer[1], [grid[0], 0.], ([-1., 0.], [1., 0.])),
            (SketchDatum::VerticalAxis, grid[0], pointer[0], [0., grid[1]], ([0., -1.], [0., 1.]))] {
            if along == 0. && off.abs() <= reach {
                let mut ties = vec![SketchTie::Axis(axis)];
                ties.extend(through(at));
                candidates.push((off.abs(), TargetKind::Axis, axis as u64, at, ties, Some(Locus::Line { a: line.0, b: line.1, whole: true })));
            }
        }
        // Distances that differ by less than "the same place" are equal: a crossing computed a
        // hair off the pointer is as near as the curve under it.
        let step = |d: f64| (d / tolerance).round() as u64;
        let order = |a: &(f64, TargetKind, u64, P2, Vec<SketchTie>, Option<Locus>), b: &(f64, TargetKind, u64, P2, Vec<SketchTie>, Option<Locus>)|
            step(a.0).cmp(&step(b.0)).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2));
        // The curve under the pointer: the nearest curve-like target.
        let curve = candidates.iter().filter(|c| !c.1.pointlike()).min_by(|a, b| order(a, b)).cloned();
        // A point-like target wins over it only when it lies on that curve (an end of it, a
        // crossing on it: the same place, said more exactly) or is itself nearer the pointer.
        let point = candidates.iter().filter(|c| c.1.pointlike()).filter(|c| match &curve {
            None => true,
            Some(curve) => curve.5.is_some_and(|l| l.holds(c.3, tolerance)) || step(c.0) < step(curve.0),
        }).min_by(|a, b| order(a, b)).cloned();
        let chosen = point.or(curve).or_else(|| {
            // The grid's own place is the origin there: a point saved at (0, 0) is on the origin,
            // so the status names it.
            (grid == [0.; 2]).then(|| (f64::MAX, TargetKind::Origin, 0, grid, vec![SketchTie::Origin], None))
        })?;
        let (d, kind, _, at, mut ties, _) = chosen;
        // Point-like targets at the same place are one place: a rim's centre at the origin is
        // tied to both.
        if kind.pointlike() {
            let here: Vec<_> = candidates.iter().filter(|c| c.1.pointlike() && c.1 != TargetKind::Crossing && length(sub(c.3, at)) <= tolerance).collect();
            // A point of the sketch there already stands for the part's corner it was made from.
            let drawn_point = here.iter().any(|c| c.1 == TargetKind::Point);
            for c in here {
                if drawn_point && c.1 == TargetKind::EdgeEnd { continue; }
                // A corner where two of the part's edges meet is one corner: the first edge's.
                if c.1 == TargetKind::EdgeEnd && ties.iter().any(|t| matches!(t, SketchTie::Edge(..))) { continue; }
                ties.extend(c.4.iter().copied());
            }
            if drawn_point { ties.retain(|t| !matches!(t, SketchTie::Edge(..))); }
        }
        let alike = candidates.iter().filter(|c| step(c.0) == step(d) && c.1 == kind && length(sub(c.3, at)) > tolerance).count();
        // Any place at (0, 0) is on the origin too, whatever else it is on.
        if at == [0.; 2] && !ties.contains(&SketchTie::Origin) { ties.push(SketchTie::Origin); }
        // Each tie once, the chosen target's own first.
        let mut seen = Vec::new();
        ties.retain(|t| if seen.contains(t) { false } else { seen.push(*t); true });
        Some(PlacedOn { at, ties, kind, alike, edge_names: Vec::new() })
    }

    /// "on Line 3", "on the centreline Line 1 and Arc 2", "on the Horizontal axis".
    pub fn tie_words(&self, placed: &PlacedOn) -> String {
        let name = |tie: SketchTie| match tie {
            SketchTie::Axis(axis) => format!("the {}", axis.name()),
            SketchTie::Origin => "the Origin".into(),
            SketchTie::Point(p) => self.point_name(p),
            SketchTie::Edge(i, anchor) => {
                let name = placed.edge_names.iter().find(|(k, _)| *k == i).map_or("an edge of the part", |(_, n)| n.as_str());
                match anchor {
                    EdgeAnchor::First | EdgeAnchor::Last => format!("the end of {name}"),
                    EdgeAnchor::Center => format!("the centre of {name}"),
                    EdgeAnchor::Curve => name.to_owned(),
                }
            }
            SketchTie::Curve(curve) => {
                let name = self.curve_name(curve).unwrap_or_else(|| "a curve".into());
                match self.curve(curve) {
                    _ if self.is_part_curve(curve) => format!("the part's {name}"),
                    Some(Curve::Line { .. }) if self.is_construction(curve) => format!("the centreline {name}"),
                    Some(_) if self.is_construction(curve) => format!("the construction {name}"),
                    _ => name,
                }
            }
        };
        let names: Vec<_> = placed.ties.iter().map(|&t| name(t)).collect();
        let what = match placed.kind {
            TargetKind::Crossing => "where they cross",
            _ => "",
        };
        let place = format!("at ({}, {})", show(placed.at[0]), show(placed.at[1]));
        let mut words = format!("on {}{}{}, {place}", names.join(" and "), if what.is_empty() { "" } else { " " }, what);
        if placed.alike > 0 {
            words.push_str(&format!(" (the nearest of {} alike)", placed.alike + 1));
        }
        words
    }
}

/// What a point let go after a drag came to (N-095): a typed answer, never a status text.
#[derive(Clone, Debug, PartialEq)]
pub enum Dropped {
    /// The point did not move (it is held, or the drag was refused); nothing changed.
    Unmoved,
    /// The point moved. `tied` counts the ties made where it was let go on curves;
    /// `refused` says why a tie that was offered could not be made.
    Moved { reached: bool, tied: usize, refused: Option<String> },
}

impl Document {
    /// Where a point placed at `pointer` goes and which curves it is tied to, with `grid` the
    /// place the grid snap gives and `reach` the snap's radius at the pointer in sketch
    /// millimetres. `pose` is the geometry the window shows (a sketch on a part shows the pose
    /// solved against it); `moving` is a point being dragged, whose own curves are not offered.
    pub fn sketch_place_on(&self, sketch: ItemId, pose: Option<&SketchGeometry>, pointer: P2, grid: P2, reach: f64,
        moving: Option<PointId>) -> Option<PlacedOn> {
        self.sketch_place_on_part(sketch, pose, &[], pointer, grid, reach, moving)
    }

    /// As [`Document::sketch_place_on`], with the part's edges projected into a sketch on a face
    /// as candidates like the sketch's own curves (N-101: one ranking, not a path beside it).
    #[allow(clippy::too_many_arguments)]
    pub fn sketch_place_on_part(&self, sketch: ItemId, pose: Option<&SketchGeometry>, edges: &[PartEdge], pointer: P2,
        grid: P2, reach: f64, moving: Option<PointId>) -> Option<PlacedOn> {
        let s = self.sketch(sketch)?;
        let stored;
        let g = match pose { Some(g) => g, None => { stored = s.geometry(); &stored } };
        let mut placed = s.place_on(g, edges, pointer, grid, reach, moving)?;
        placed.edge_names = placed.ties.iter().filter_map(|t| match t {
            SketchTie::Edge(i, _) => Some((*i, edges.get(*i)?.name.as_ref()
                .map_or_else(|| "an edge of the part".to_owned(), |n| format!("the part's {}", self.pick_words(n, None))))),
            _ => None,
        }).collect();
        Some(placed)
    }

    /// The same ranking over the part's edges alone (an empty sketch on them).
    pub fn place_on_edges(edges: &[PartEdge], pointer: P2, grid: P2, reach: f64) -> Option<PlacedOn> {
        let s = Sketch::new(Plane::Xy);
        s.place_on(&s.geometry(), edges, pointer, grid, reach, None)
    }

    pub fn sketch_tie_words(&self, sketch: ItemId, placed: &PlacedOn) -> Option<String> {
        Some(self.sketch(sketch)?.tie_words(placed))
    }

    /// Move point `p` toward `to` and, only if it moved and reached `to`, tie it to `ties`:
    /// one undo step. A tie that adds nothing is left out; one that cannot be made is said.
    pub fn sketch_drop_point(&mut self, sketch: ItemId, p: PointId, to: P2, ties: &[SketchTie]) -> Result<Dropped, String> {
        let at = |doc: &Document| doc.sketch(sketch).and_then(|s| s.point(p).ok());
        let before = at(self).ok_or("The point is gone.")?;
        self.begin_group();
        let moved = self.sketch_move_point(sketch, p, to);
        let result = moved.map(|()| {
            let now = at(self).unwrap_or(before);
            if now == before { return Dropped::Unmoved; }
            let reached = length(sub(now, to)) <= 1e-6 * (1. + length(to));
            let (mut tied, mut refused) = (0, None);
            if reached {
                for &tie in ties {
                    let relation = match tie {
                        SketchTie::Curve(curve) => Ok(Constraint::PointOn(p, curve)),
                        SketchTie::Axis(axis) => self.sketch_datum(sketch, axis).map(|c| Constraint::PointOn(p, c)),
                        SketchTie::Point(q) => Ok(Constraint::Coincident(p, q)),
                        SketchTie::Origin => self.sketch_datum(sketch, SketchDatum::Origin).map(|o| Constraint::Coincident(p, o)),
                        // A drag is not offered the part's edges (the window asks without them).
                        SketchTie::Edge(..) => continue,
                    };
                    match relation.and_then(|c| self.sketch_constrain(sketch, c)) {
                        Ok(_) => tied += 1,
                        Err(reason) if reason.contains("redundant") => {}
                        Err(reason) => refused = Some(reason),
                    }
                }
            }
            Dropped::Moved { reached, tied, refused }
        });
        self.end_group();
        result
    }
}
