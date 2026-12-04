//! Which curves a point placed at a place is tied to (N-093, N-095). The document decides it;
//! the window asks for the hover and for the click, and shows what it was told.
use super::*;

/// A curve a placed point is tied to: a curve of the sketch, or one of its own axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchTie {
    Curve(CurveId),
    Axis(SketchDatum),
    /// On a point of the sketch: the new point is that point (a corner shared by identity, or
    /// coincident with it).
    Point(PointId),
    /// On the sketch's origin.
    Origin,
}

impl SketchTie {
    /// The drawing relation that ties new corner `corner` to this curve.
    pub fn relation(self, corner: usize) -> DrawRelation {
        match self {
            Self::Curve(curve) => DrawRelation::PointOn(corner, curve),
            Self::Axis(axis) => DrawRelation::OnAxis(corner, axis),
            Self::Point(point) => DrawRelation::Coincident(corner, point),
            Self::Origin => DrawRelation::Origin(corner),
        }
    }
}

/// The kinds of thing a click can land on, in the order they win within reach.
/// A new kind (a projected outline, say) is a new variant here and a new row of the table of
/// pairs in `crates/model/tests/ties.rs`; `Sketch::place_on` ranks every kind the same way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TargetKind {
    Point,
    Origin,
    Crossing,
    Curve,
    Axis,
}

/// Where a point placed near curves goes, and every curve it is tied to there, nearest first.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacedOn {
    pub at: P2,
    pub ties: Vec<SketchTie>,
    /// What was chosen, and how many other candidates were exactly as near (said in the status).
    pub kind: TargetKind,
    pub alike: usize,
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
    /// What a click lands on (N-093, N-095): the one place that decides it, for the hover and
    /// for the click. Every kind of target is a candidate: a point of the sketch, the origin, a
    /// crossing of two curves, a curve, a sketch axis. Within `reach` (the snap's radius on the
    /// screen, in sketch millimetres at the pointer) the kinds win in that order, and within a
    /// kind the nearest to the pointer, then the lowest id: the same every time. Something drawn
    /// always wins over the grid. The answer is the
    /// place and every curve through it, and nothing after this moves the point or works the
    /// ties out again; `None` means the grid's own place, untied.
    pub fn place_on(&self, g: &SketchGeometry, pointer: P2, grid: P2, reach: f64, moving: Option<PointId>) -> Option<PlacedOn> {
        // "The same place" is a fraction of the reach, a length on the screen: the same at the
        // origin and a million millimetres from it.
        let tolerance = reach * 1e-6;
        let uses = |c: &Curve| moving.is_some_and(|p| super::loops::curve_points(*c).any(|q| q == p));
        let near: Vec<(SketchTie, Locus, f64)> = g.curves.iter()
            .filter(|(id, c)| self.datum_axis(*id).is_none() && !uses(c))
            .filter_map(|&(id, c)| {
                let locus = Locus::of(c, g)?;
                let d = locus.distance(pointer);
                (d <= reach).then_some((SketchTie::Curve(id), locus, d))
            })
            .collect();
        let through = |at: P2| near.iter().filter(|(_, l, _)| l.holds(at, tolerance)).map(|(t, ..)| *t).collect::<Vec<_>>();
        // Every candidate: (distance from the pointer, kind, a tie-breaking id, place, ties).
        let mut candidates: Vec<(f64, TargetKind, u64, P2, Vec<SketchTie>)> = Vec::new();
        for &(id, at) in &g.points {
            if Some(id) == moving || matches!(self.point_datum(id), Some(SketchDatum::HorizontalAxis | SketchDatum::VerticalAxis)) { continue; }
            let d = length(sub(at, pointer));
            if d > reach { continue; }
            if self.point_datum(id) == Some(SketchDatum::Origin) {
                candidates.push((d, TargetKind::Origin, 0, at, vec![SketchTie::Origin]));
            } else {
                candidates.push((d, TargetKind::Point, u64::from(id), at, vec![SketchTie::Point(id)]));
            }
        }
        if !g.points.iter().any(|&(id, _)| self.point_datum(id) == Some(SketchDatum::Origin)) {
            let d = length(pointer);
            if d <= reach { candidates.push((d, TargetKind::Origin, 0, [0.; 2], vec![SketchTie::Origin])); }
        }
        for (i, (ta, a, _)) in near.iter().enumerate() {
            for (tb, b, _) in &near[i + 1..] {
                for at in a.meet(*b) {
                    let d = length(sub(at, pointer));
                    if a.holds(at, tolerance) && b.holds(at, tolerance) && d <= reach {
                        let key = |t: &SketchTie| match t { SketchTie::Curve(c) => u64::from(*c), _ => 0 };
                        candidates.push((d, TargetKind::Crossing, key(ta) << 32 | key(tb), at, through(at)));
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
            let id = match tie { SketchTie::Curve(c) => u64::from(c), _ => 0 };
            candidates.push((d, TargetKind::Curve, id, at, ties));
        }
        // A sketch axis is drawn only as the grid's own line: a point goes on it where the grid
        // puts it there, never pulled onto it from a grid place beside it.
        for (axis, along, off, at) in [(SketchDatum::HorizontalAxis, grid[1], pointer[1], [grid[0], 0.]),
            (SketchDatum::VerticalAxis, grid[0], pointer[0], [0., grid[1]])] {
            if along == 0. && off.abs() <= reach {
                let mut ties = vec![SketchTie::Axis(axis)];
                ties.extend(through(at));
                candidates.push((off.abs(), TargetKind::Axis, axis as u64, at, ties));
            }
        }
        // The grid's own place is the origin there: a point saved at (0, 0) is on the origin, so
        // the status names it.
        if grid == [0.; 2] && length(pointer) > reach {
            candidates.push((f64::MAX, TargetKind::Origin, 0, grid, vec![SketchTie::Origin]));
        }
        // Distances that differ by less than "the same place" are equal: a crossing computed a
        // hair off the pointer is as near as the curve under it, and wins by its kind.
        let step = |d: f64| if d == f64::MAX { u64::MAX } else { (d / tolerance).round() as u64 };
        // A kind before a farther kind: a point of a curve, or a crossing on it, is never nearer
        // the pointer than the curve itself, so by distance alone a click could not land on an
        // end or a crossing; within reach a point wins, then a crossing, a curve, an axis. Then
        // the nearer, then the lower id.
        candidates.sort_by(|a, b| a.1.cmp(&b.1).then(step(a.0).cmp(&step(b.0))).then(a.2.cmp(&b.2)));
        let mut chosen = candidates.into_iter();
        let (d, kind, _, at, mut ties) = chosen.next()?;
        // Any place at (0, 0) is on the origin too, whatever else it is on.
        if at == [0.; 2] && !ties.contains(&SketchTie::Origin) { ties.push(SketchTie::Origin); }
        let alike = chosen.filter(|c| step(c.0) == step(d) && c.1 == kind && length(sub(c.3, at)) > tolerance).count();
        // Each tie once, the chosen target's own first.
        let mut seen = Vec::new();
        ties.retain(|t| if seen.contains(t) { false } else { seen.push(*t); true });
        Some(PlacedOn { at, ties, kind, alike })
    }

    /// "on Line 3", "on the centreline Line 1 and Arc 2", "on the Horizontal axis".
    pub fn tie_words(&self, placed: &PlacedOn) -> String {
        let name = |tie: SketchTie| match tie {
            SketchTie::Axis(axis) => format!("the {}", axis.name()),
            SketchTie::Origin => "the Origin".into(),
            SketchTie::Point(p) => self.point_name(p),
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
        let s = self.sketch(sketch)?;
        let stored;
        let g = match pose { Some(g) => g, None => { stored = s.geometry(); &stored } };
        s.place_on(g, pointer, grid, reach, moving)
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
