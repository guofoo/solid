//! Remove the piece under the click, between the nearest places where the curve meets
//! another, and keep what is still true of the pieces (trim2).
//!
//! A meeting is a crossing, a touch (a tangent point), another curve's end lying on this one,
//! or two ends at one place. A relation that says two curves meet (Tangent, a point on a
//! curve, coincident ends) is a meeting where it says, even when the solved pose puts them a
//! hair apart. Each new end is tied where it was cut: it is the end of the cutting curve, or
//! a point the cutting curve is split at, or a point on it.
mod relations;
use super::*;
use intersections::{delta, norm, Span, EPS};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

#[derive(Clone)]
struct Crossing {
    t: f64,
    xy: P2,
    others: Vec<CurveId>,
    /// A point standing at the meeting already: another curve's end tied to this one.
    point: Option<PointId>,
    /// The curves met here that a Tangent relation says touch this one here.
    tangent: Vec<CurveId>,
}

/// Why each relation or dimension a trim removed went.
type Reasons = HashMap<ConstraintId, String>;

/// How near a point tied by a relation must lie to a drawn curve to meet it there: the
/// solved pose of a tangent tie can stand a few millionths of a millimetre off.
const TIE: f64 = 1e-5;

const MOVES: &str = "The edit requires other points to move.";

impl Document {
    pub fn sketch_trim(&mut self, sketch: ItemId, curve: CurveId, at: P2) -> Result<String, String> {
        let trim = |s: &mut Sketch, ids: &mut SketchIds| s.trim(curve, at, ids);
        // The pose is held where it fits. An end tied to a tangent curve a hair from the
        // touch point (the solver's last digits) moves that hair to it.
        let (receipt, _) = match self.edit_sketch(sketch, Some(SketchEdit::HoldTrimmedPose), trim) {
            Err(e) if e == MOVES => self.edit_sketch(sketch, None, trim)?,
            result => result?,
        };
        self.name_last_edit("Trim");
        Ok(receipt)
    }
}

impl Sketch {
    fn trim(&mut self, id: CurveId, at: P2, ids: &mut SketchIds) -> Result<String, String> {
        let curve = self.curve(id).ok_or("Pick a curve to trim.")?;
        if self.is_part_curve(id) {
            return Err("Use Release Reference before trimming a converted edge.".into());
        }
        if self.is_construction(id) {
            let name = self.curve_name(id).unwrap_or_else(|| format!("Curve {id}"));
            return Err(format!("{name} is construction geometry: it marks where Trim cuts and is not cut itself. Click a drawing curve to trim."));
        }
        let prior = self.clone();
        let span = Span::new(self, curve)?;
        if !at.iter().all(|v| v.is_finite()) {
            return Err("The trim point must be finite.".into());
        }
        if matches!(span, Span::Round{c,..} if norm(delta(c,at)) <= EPS) {
            return Err("Click the round edge to trim.".into());
        }
        let name = |s: &Sketch, c: CurveId| s.curve_name(c).unwrap_or_else(|| format!("Curve {c}"));
        let names = |s: &Sketch, others: &[CurveId]| others.iter().map(|&c| name(s, c)).collect::<Vec<_>>().join(" and ");
        let this = name(self, id);
        let labels: HashMap<ConstraintId, String> = self
            .constraints
            .iter()
            .map(|&(k, c)| (k, self.constraint_label(k, c).unwrap_or_else(|| "a fixed point".into())))
            .collect();
        let circle = matches!(curve, Curve::Circle { .. });
        let mut crossings = self.meetings(id, span)?;
        if crossings.is_empty() {
            return Err(format!("{this} meets no other curve, so Trim has no place to cut it."));
        }
        if circle && crossings.len() < 2 {
            return Err(format!(
                "{this} meets {} at one place only. Trim cuts a circle between two places where it meets other curves.",
                names(self, &crossings[0].others)
            ));
        }
        if !circle {
            for t in [0., 1.] {
                if !crossings.iter().any(|x| x.t == t) {
                    crossings.push(Crossing {
                        t,
                        xy: span.at(t),
                        others: Vec::new(),
                        point: None,
                        tangent: Vec::new(),
                    });
                }
            }
        }
        crossings.sort_by(|a, b| a.t.total_cmp(&b.t));
        let click = span.parameter(at);
        if crossings.iter().any(|x| norm(delta(span.at(click), x.xy)) <= EPS) {
            return Err("Click inside a piece, away from the place where the curves meet.".into());
        }
        let right = crossings.partition_point(|x| x.t < click);
        let n = crossings.len();
        let (lo, hi) = if circle {
            ((right + n - 1) % n, right % n)
        } else if right > 0 && right < n {
            (right - 1, right)
        } else {
            return Err("Click inside the line or arc.".into());
        };
        let side = |x: &Crossing| if x.others.is_empty() { "its end".to_string() } else { names(self, &x.others) };
        let mut receipt = format!("Trimmed {this} between {} and {}.", side(&crossings[lo]), side(&crossings[hi]));
        let mut reasons = Reasons::new();
        let mut touches: Vec<(PointId, CurveId)> = Vec::new();
        let mut boundary = Vec::new();
        let mut joins = Vec::new();
        let mut ties = Vec::new();
        for &k in &[lo, hi] {
            let x = crossings[k].clone();
            // The removed piece runs to the curve's own end: no new end is made there, and
            // the curves met there are not cut (their ends drawn there are still welded).
            let own_end = !circle && (x.t == 0. || x.t == 1.);
            let mut ends = BTreeSet::new();
            for cid in std::iter::once(&id).chain(&x.others) {
                if let Some((a, b)) = self.curve(*cid).and_then(Curve::ends) {
                    for p in [a, b] {
                        if Some(p) == x.point || norm(delta(self.point(p)?, x.xy)) <= EPS {
                            ends.insert(p);
                        }
                    }
                }
            }
            // A converted endpoint may also belong to a drawn curve. Its ID
            // identifies a particular end of the named edge, even after a rebuild.
            let mut pinned = ends.iter().filter(|&&p| self.is_part_point(p));
            let first_pin = pinned.next();
            if pinned.next().is_some() {
                return Err("These endpoints follow different part references. Release one before joining them.".into());
            }
            let p = match first_pin.or(ends.first()) {
                Some(&p) => p,
                None => self.add_point(x.xy, ids)?,
            };
            joins.extend(ends.into_iter().filter(|&other| other != p).map(|other| (other, p)));
            boundary.push((x.t, p));
            if own_end {
                continue;
            }
            // Only the clicked curve changes. The new end is tied to each curve met there as
            // a designer would tie it: their own end where it is, else a point on it.
            for &other in &x.others {
                let neighbor = self.curve(other).unwrap();
                if neighbor.ends().is_some_and(|(a, b)| a == p || b == p) {
                    continue; // Two ends at one place: the shared point is the tie.
                }
                ties.push(match neighbor {
                    Curve::Arc { .. } if self.is_part_curve(other) => Constraint::ArcContact(p, other),
                    _ => Constraint::PointOn(p, other),
                });
            }
            touches.extend(x.tangent.iter().map(|&other| (p, other)));
        }
        for (removed, kept) in joins {
            for &(k, c) in &self.constraints {
                use Constraint::*;
                if let Coincident(a, b) | Distance(a, b, _) | HorizontalPoints(a, b) | VerticalPoints(a, b) | TranslationX(a, b, _) | TranslationY(a, b, _) = c {
                    if (a, b) == (removed, kept) || (b, a) == (removed, kept) {
                        reasons.insert(k, format!("Point {removed} and Point {kept} met where the cut is and are now one point"));
                    }
                }
            }
            self.join_trim_endpoints(removed, kept);
        }
        let curve = self.curve(id).unwrap();
        let mut old_points = HashSet::new();
        for tie in ties {
            if !self.constraints.iter().any(|r| r.1 == tie) {
                self.add_constraint(tie, ids)?;
            }
        }
        let [left, right] = [boundary[0], boundary[1]];
        let intervals = if circle {
            vec![(
                right,
                left,
                if left.0 > right.0 {
                    left.0 - right.0
                } else {
                    1. + left.0 - right.0
                },
            )]
        } else {
            let (a, b) = curve.ends().unwrap();
            let mut keep = Vec::new();
            if left.0 > 0. {
                keep.push(((0., a), left, left.0));
            }
            if right.0 < 1. {
                keep.push((right, (1., b), 1. - right.0));
            }
            keep
        };
        let family = self.replace_pieces(id, curve, intervals, ids, &mut old_points, &mut reasons)?;
        for &(_, c) in &self.curves {
            for p in loops::curve_points(c) {
                old_points.remove(&p);
            }
        }
        self.points.retain(|(p, _)| !old_points.contains(p));
        self.constraints.retain(|&(k, c)| {
            let gone = loops::uses_removed(c, &old_points, &HashSet::new());
            if gone {
                reasons.entry(k).or_insert_with(|| "it named a point the trim removed".into());
            }
            !gone
        });
        // A cut at a touch: the Tangent names the piece that ends there, in a form the solver
        // holds well. A line and an arc sharing that end are tangent there as saved before
        // (the solver's own reading of a shared end); any other pair is written as Tangent at
        // the point (file version 43), with the point on each curve by its end or a Point on.
        for (p, other) in touches {
            let ends_at = |c: Option<Curve>| c.and_then(Curve::ends).is_some_and(|(a, b)| a == p || b == p);
            let Some(piece) = family.iter().copied().find(|&k| ends_at(self.curve(k))) else { continue };
            let Some(slot) = self.constraints.iter().position(|&(_, r)| {
                matches!(r, Constraint::Tangent(a, b) if (family.contains(&a) && b == other) || (family.contains(&b) && a == other))
            }) else {
                continue;
            };
            let (piece_curve, other_curve) = (self.curve(piece).unwrap(), self.curve(other).unwrap());
            let line_and_arc = matches!(
                (piece_curve, other_curve),
                (Curve::Line { .. }, Curve::Arc { .. }) | (Curve::Arc { .. }, Curve::Line { .. })
            );
            let relation = &mut self.constraints[slot].1;
            *relation = if line_and_arc && ends_at(Some(other_curve)) {
                match *relation {
                    Constraint::Tangent(a, _) if a == other => Constraint::Tangent(other, piece),
                    _ => Constraint::Tangent(piece, other),
                }
            } else {
                Constraint::TangentAt(piece, other, p)
            };
        }
        // A line and an arc that come to share the point named are tangent there as saved before.
        for i in 0..self.constraints.len() {
            if let Constraint::TangentAt(a, b, p) = self.constraints[i].1 {
                let ends_at = |k| self.curve(k).and_then(Curve::ends).is_some_and(|(s, e)| s == p || e == p);
                let pair = matches!(
                    (self.curve(a), self.curve(b)),
                    (Some(Curve::Line { .. }), Some(Curve::Arc { .. })) | (Some(Curve::Arc { .. }), Some(Curve::Line { .. }))
                );
                if pair && ends_at(a) && ends_at(b) {
                    self.constraints[i].1 = Constraint::Tangent(a, b);
                }
            }
        }
        // A point tied onto a curve that it is now an end of needs no tie: the end holds it.
        let new_ends: HashSet<PointId> = boundary.iter().map(|b| b.1).collect();
        let curves = self.curves.clone();
        self.constraints.retain(|&(k, c)| match c {
            Constraint::PointOn(p, on) | Constraint::ArcContact(p, on)
                if new_ends.contains(&p)
                    && curves.iter().any(|&(i, c)| i == on && c.ends().is_some_and(|(a, b)| a == p || b == p)) =>
            {
                reasons.entry(k).or_insert_with(|| format!("Point {p} is now an end of the piece it lay on, which holds it there"));
                false
            }
            _ => true,
        });
        // A Sketch Row or Ring whose member was cut is no longer one that can be edited.
        let mut after = self.clone();
        after.retain_patterns(&prior);
        let mut counts = [0, 0];
        let mut ended = Vec::new();
        for pattern in &prior.patterns {
            let ring = matches!(pattern.layout, super::SketchPatternLayout::Ring { .. });
            counts[usize::from(ring)] += 1;
            if !after.patterns.iter().any(|kept| kept.id() == pattern.id()) {
                let (kind, word) = if ring { ("Sketch Ring", "ring") } else { ("Sketch Row", "row") };
                ended.push(format!(
                    "{kind} {} is no longer a {word} that can be edited: its curves keep their equal sizes and spacing.",
                    counts[usize::from(ring)]
                ));
            }
        }
        let live: HashSet<_> = self.constraints.iter().map(|(k, _)| *k).collect();
        let mut removed: Vec<_> = labels.into_iter().filter(|(k, _)| !live.contains(k)).collect();
        removed.sort_by_key(|(k, _)| *k);
        if removed.is_empty() {
            receipt.push_str(" Every relation and dimension stays.");
        } else {
            let items: Vec<_> = removed
                .into_iter()
                .map(|(k, label)| format!("{label} ({})", reasons.get(&k).map_or("it named the piece the trim removed", String::as_str)))
                .collect();
            let _ = write!(receipt, " Removed {}.", items.join("; "));
        }
        for line in ended {
            let _ = write!(receipt, " {line}");
        }
        Ok(receipt)
    }

    /// Where the curve meets the other curves: a place both pass through, between their ends
    /// (ruling B of trim2's second round). A relation (a point on a curve, Coincident ends, a
    /// Tangent) says which point is the meeting and that two curves within the tie tolerance
    /// of each other there meet; it never makes a meeting where the drawn curves do not pass.
    /// Construction curves cut as drawn ones do; the sketch's own axes do not.
    fn meetings(&self, id: CurveId, span: Span) -> Result<Vec<Crossing>, String> {
        let own = self.curve(id).and_then(Curve::ends);
        let is_own = |p: PointId| own.is_some_and(|(s, e)| p == s || p == e);
        let tied = |p: PointId, to: CurveId, ends_of: Option<(PointId, PointId)>| {
            self.constraints.iter().any(|&(_, r)| match r {
                Constraint::PointOn(q, c) | Constraint::ArcContact(q, c) => q == p && c == to,
                Constraint::Coincident(q, w) => {
                    let end = |x: PointId| ends_of.is_some_and(|(s, e)| x == s || x == e);
                    (q == p && end(w)) || (w == p && end(q))
                }
                _ => false,
            })
        };
        let mut found = Vec::new();
        for &(other, c) in &self.curves {
            if id == other || self.datum_axis(other).is_some() {
                continue;
            }
            let other_span = Span::new(self, c)?;
            // Another curve's end on this one (a T, a tangent line's end, two ends at one
            // place), or this one's end on the other: on both drawn curves, never beyond.
            let mut ends = Vec::new();
            if let Some((a, b)) = c.ends() {
                for p in [a, b] {
                    let xy = self.point(p)?;
                    let on = span.contains(xy) || tied(p, id, own) && span.distance(xy) <= TIE;
                    if is_own(p) || on {
                        ends.push((xy, p));
                    }
                }
            }
            if let Some((a, b)) = own {
                for p in [a, b] {
                    let xy = self.point(p)?;
                    if !ends.iter().any(|e| e.1 == p) && tied(p, other, c.ends()) && other_span.distance(xy) <= TIE {
                        ends.push((xy, p));
                    }
                }
            }
            let tangent = self.constraints.iter().any(|&(_, r)| {
                matches!(r, Constraint::Tangent(a, b) if (a, b) == (id, other) || (b, a) == (id, other))
            });
            found.extend(ends.iter().map(|&(xy, p)| (xy, other, Some(p), tangent)));
            // Two curves said to be tangent meet once: at an end tied there, or at the touch
            // point, where both drawn curves pass within the tie tolerance.
            let places = match (tangent, ends.is_empty()) {
                (true, false) => Vec::new(),
                (true, true) => span
                    .touch(other_span)
                    .filter(|&xy| span.distance(xy) <= TIE && other_span.distance(xy) <= TIE)
                    .into_iter()
                    .collect(),
                (false, _) => span.intersections(other_span),
            };
            for xy in places {
                if !ends.iter().any(|(e, _)| norm(delta(*e, xy)) <= EPS) {
                    found.push((xy, other, None, tangent));
                }
            }
        }
        let mut meetings: Vec<Crossing> = Vec::new();
        for (xy, other, point, tangent) in found {
            let m = match meetings.iter_mut().position(|m| norm(delta(m.xy, xy)) <= EPS) {
                Some(i) => &mut meetings[i],
                None => {
                    meetings.push(Crossing { t: span.parameter(xy), xy, others: vec![], point: None, tangent: vec![] });
                    meetings.last_mut().unwrap()
                }
            };
            if !m.others.contains(&other) {
                m.others.push(other);
            }
            if tangent && !m.tangent.contains(&other) {
                m.tangent.push(other);
            }
            m.point = m.point.or(point);
        }
        Ok(meetings)
    }

    // A geometric crossing can contain distinct endpoint IDs from independently drawn curves.
    // Weld the whole vertex so that other curves and dimensions attached to it come along.
    fn join_trim_endpoints(&mut self, removed: PointId, kept: PointId) {
        let replace = |p: &mut PointId| {
            if *p == removed {
                *p = kept;
            }
        };
        self.points.retain(|(id, _)| *id != removed);
        for (_, curve) in &mut self.curves {
            match curve {
                Curve::Line { a, b } => {
                    replace(a);
                    replace(b);
                }
                Curve::Arc { center, start, end, .. } => {
                    replace(center);
                    replace(start);
                    replace(end);
                }
                Curve::Circle { center, .. } => replace(center),
            }
        }
        let mut fixed = false;
        self.constraints.retain_mut(|(_, c)| {
            use Constraint::*;
            match c {
                Fix(p) => {
                    replace(p);
                    if *p == kept {
                        return !std::mem::replace(&mut fixed, true);
                    }
                }
                ArcContact(p, _) | PointOn(p, _) | DistanceToLine(p, _, _) | DiameterToLine(p, _, _) | Midpoint(p, _) => replace(p),
                DistanceToRound(spec, _) => {
                    if let solid_engine::RoundDistanceFrom::Point(point) = &mut spec.from {
                        replace(point);
                    }
                }
                FilletCorner(p, _, q)
                | Symmetric(p, q, _)
                | Coincident(p, q)
                | Distance(p, q, _)
                | TranslationX(p, q, _)
                | HorizontalPoints(p, q)
                | VerticalPoints(p, q)
                | TranslationY(p, q, _) => {
                    replace(p);
                    replace(q);
                }
                _ => {}
            }
            !matches!(*c,Coincident(a,b) | Distance(a,b,_) | TranslationX(a,b,_) | TranslationY(a,b,_)
                | HorizontalPoints(a,b) | VerticalPoints(a,b) if a==b)
        });
    }

    fn replace_pieces(
        &mut self,
        id: CurveId,
        old: Curve,
        intervals: Vec<Interval>,
        ids: &mut SketchIds,
        old_points: &mut HashSet<PointId>,
        reasons: &mut Reasons,
    ) -> Result<Vec<CurveId>, String> {
        let name = self.curve_name(id).unwrap_or_else(|| format!("Curve {id}"));
        old_points.extend(loops::curve_points(old));
        self.arc_through.remove(&id);
        if intervals.is_empty() {
            self.hand_on(id, old, &name, reasons);
            let whole = HashSet::from([id]);
            for &(k, c) in &self.constraints {
                if loops::uses_removed(c, &HashSet::new(), &whole) {
                    reasons.insert(k, format!("{name} went whole: it met nothing between its ends"));
                }
            }
            self.remove_curves(&whole);
            return Ok(Vec::new());
        }
        // Keep the longest piece. Equal pieces are ordered from the stored start.
        let retained = intervals
            .iter()
            .enumerate()
            .reduce(|a, b| if b.1 .2 > a.1 .2 + 1e-12 { b } else { a })
            .unwrap()
            .0;
        let mut pieces = Vec::new();
        for (i, &((_, a), (_, b), _)) in intervals.iter().enumerate() {
            let c = match old {
                Curve::Line { .. } => Curve::Line { a, b },
                Curve::Circle { center, .. } => Curve::Arc {
                    center,
                    start: a,
                    end: b,
                    clockwise: false,
                },
                Curve::Arc { center, clockwise, .. } => Curve::Arc {
                    center,
                    start: a,
                    end: b,
                    clockwise,
                },
            };
            if i == retained {
                self.curves.iter_mut().find(|(k, _)| *k == id).unwrap().1 = c;
            } else {
                pieces.push((self.add_curve(c, ids)?, c));
            }
        }
        if matches!(old, Curve::Circle { .. }) {
            self.curve_numbers.remove(&id);
        }
        let piece_ids: Vec<_> = pieces.iter().map(|p| p.0).collect();
        self.trim_relations(id, old, &piece_ids, &name, reasons)?;
        // The pieces stay one curve: what holds the retained piece holds them all, and a
        // relation of the whole curve stays once, on the piece it now concerns.
        let (ra, rb) = self.curve(id).unwrap().ends().unwrap();
        if matches!(old, Curve::Line { .. }) {
            // Pieces of a line lie on its line. A horizontal or vertical line's pieces are each
            // horizontal or vertical (so they stay so if the retained piece goes later), and a
            // piece apart from the retained one has one end on its line; any other piece has
            // each end not the retained piece's on its line.
            let aligned = self.constraints.iter().find_map(|(_, c)| match *c {
                Constraint::Horizontal(l) if l == id => Some(Constraint::Horizontal as fn(CurveId) -> Constraint),
                Constraint::Vertical(l) if l == id => Some(Constraint::Vertical as fn(CurveId) -> Constraint),
                _ => None,
            });
            let mut on_line: BTreeSet<PointId> = BTreeSet::from([ra, rb]);
            for &(piece, c) in &pieces {
                let (a, b) = c.ends().unwrap();
                let free: Vec<_> = [a, b].into_iter().filter(|p| !on_line.contains(p)).collect();
                let tie = match aligned {
                    Some(kind) => {
                        self.add_constraint(kind(piece), ids)?;
                        if free.len() == 2 { vec![free[0]] } else { vec![] }
                    }
                    None => free,
                };
                for p in tie {
                    self.add_constraint(Constraint::PointOn(p, id), ids)?;
                }
                on_line.extend([a, b]);
            }
        } else {
            // Pieces of a round share its centre. A piece joined end to end with one already
            // tied has that radius already; another is made equal to the retained piece.
            let mut joined: BTreeSet<PointId> = BTreeSet::from([ra, rb]);
            let mut left: Vec<_> = pieces.clone();
            loop {
                let before = left.len();
                left.retain(|&(_, c)| {
                    let (a, b) = c.ends().unwrap();
                    if joined.contains(&a) || joined.contains(&b) {
                        joined.extend([a, b]);
                        false
                    } else {
                        true
                    }
                });
                if left.len() == before {
                    break;
                }
            }
            if let Some(&(piece, c)) = left.first() {
                self.add_constraint(Constraint::Equal(id, piece), ids)?;
                let (a, b) = c.ends().unwrap();
                joined.extend([a, b]);
            }
            if left.len() > 1 {
                return Err("A trim leaves a round curve in three pieces apart.".into());
            }
        }
        Ok(std::iter::once(id).chain(pieces.iter().map(|p| p.0)).collect())
    }

    /// A curve that goes whole and was one of the pieces of an earlier trim hands what is
    /// still true of the whole curve (its size, its direction, a Tangent) to another piece
    /// that survives, so that a later cut takes nothing from the piece left.
    fn hand_on(&mut self, id: CurveId, old: Curve, name: &str, reasons: &mut Reasons) {
        use Constraint::*;
        let round = !matches!(old, Curve::Line { .. });
        let span = Span::new(self, old).ok();
        let along = |p: PointId| {
            let (Some(span), Ok(xy)) = (span, self.point(p)) else { return false };
            matches!(span, Span::Line { .. }) && {
                let t = span.parameter(xy);
                norm(delta(span.at(t), xy)) <= TIE
            }
        };
        // The surviving sibling: an arc Equal to this one about the same centre, or a line
        // with an end on this one's line.
        let heir = self.constraints.iter().find_map(|&(_, c)| match c {
            Equal(a, b) if round && (a == id || b == id) => {
                let other = if a == id { b } else { a };
                let same_centre = self.curve(other).and_then(|o| o.center()) == old.center();
                same_centre.then_some(other)
            }
            // A piece of this line: a line with an end tied onto it, lying along it.
            PointOn(p, l) if !round && l == id => self
                .curves
                .iter()
                .find(|(k, c)| {
                    *k != id
                        && c.ends().is_some_and(|(a, b)| {
                            (a == p || b == p) && matches!(c, Curve::Line { .. }) && along(a) && along(b)
                        })
                })
                .map(|(k, _)| *k),
            _ => None,
        });
        let Some(heir) = heir else { return };
        let heir_ends = self.curve(heir).and_then(Curve::ends);
        let heir_name = self.curve_name(heir).unwrap_or_else(|| format!("Curve {heir}"));
        let ours = |c: CurveId| if c == id { heir } else { c };
        let mut kept = Vec::new();
        for (k, c) in std::mem::take(&mut self.constraints) {
            let moved = match c {
                Equal(a, b) if (a == id && b == heir) || (b == id && a == heir) => None,
                PointOn(p, l) if l == id && heir_ends.is_some_and(|(a, b)| a == p || b == p) => None,
                Length(l, _) | Midpoint(_, l) if l == id => None,
                Horizontal(l) | Vertical(l) | Diameter(l, _) | Radius(l, _) if l == id => Some(match c {
                    Horizontal(_) => Horizontal(heir),
                    Vertical(_) => Vertical(heir),
                    Diameter(_, v) => Diameter(heir, v),
                    _ => Radius(heir, c.dimension_value().unwrap()),
                }),
                PointOn(p, l) if l == id => Some(PointOn(p, heir)),
                Parallel(a, b) if a == id || b == id => Some(Parallel(ours(a), ours(b))),
                Perpendicular(a, b) if a == id || b == id => Some(Perpendicular(ours(a), ours(b))),
                Tangent(a, b) if a == id || b == id => Some(Tangent(ours(a), ours(b))),
                Equal(a, b) if round && (a == id || b == id) => Some(Equal(ours(a), ours(b))),
                _ => Some(c),
            };
            match moved {
                Some(c) => kept.push((k, c)),
                None if matches!(c, Equal(..) | PointOn(..)) => {
                    reasons.insert(k, format!("{name} went whole, and {heir_name} holds what was true of both"));
                }
                None => kept.push((k, c)),
            }
        }
        // A dimension of a line's length or midpoint names the piece that went: leave it to go.
        self.constraints = kept;
        // A horizontal or vertical heir holds its direction already; one copy is enough.
        let mut seen = HashSet::new();
        self.constraints.retain(|&(k, c)| match c {
            Horizontal(l) | Vertical(l) if l == heir => {
                let fresh = seen.insert(std::mem::discriminant(&c));
                if !fresh {
                    reasons.insert(k, format!("{heir_name} holds it already"));
                }
                fresh
            }
            _ => true,
        });
    }
}

type Break = (f64, PointId);
type Interval = (Break, Break, f64);

