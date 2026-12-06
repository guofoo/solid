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

    /// Trim cuts curves. A click whose nearest pickable thing is a point is refused in these
    /// words, and nothing is cut (trim2, round four, ruling 4).
    pub fn sketch_trim_point(&self, _sketch: ItemId, point: PointId) -> String {
        format!("Point {point} is a point, not a curve: Trim cuts curves, so nothing was cut. Click a drawing curve to trim.")
    }
}

impl Sketch {
    /// The one curve a new end is tied to where several curves pass through the place it was
    /// cut: the lowest id among them (round five, ruling 2). One rule, here only.
    fn cutter(others: &[CurveId]) -> Option<CurveId> {
        others.iter().min().copied()
    }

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
        let mut ties = Vec::new();
        let mut held_on = Vec::new();
        for &k in &[lo, hi] {
            let x = crossings[k].clone();
            // The removed piece runs to the curve's own end: no new end is made there, and
            // nothing met there is joined to anything (round four, ruling 3).
            if !circle && (x.t == 0. || x.t == 1.) {
                let (a, b) = curve.ends().unwrap();
                boundary.push((x.t, if x.t == 0. { a } else { b }));
                continue;
            }
            // The new end. Where another curve's end stands at the cut already, the cut curve
            // ends there too (two ends at one place); else it is a new point. Nothing else is
            // joined: the ends of other curves that stand there stay their own.
            let mut ends = BTreeSet::new();
            for cid in &x.others {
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
            let first_pin = ends.iter().find(|&&p| self.is_part_point(p));
            let (p, made) = match first_pin.or(ends.first()) {
                Some(&p) => (p, false),
                None => (self.add_point(x.xy, ids)?, true),
            };
            boundary.push((x.t, p));
            // Only the clicked curve changes. One new end, one tie (round five, ruling 2): where
            // another curve's end stands at the cut, the shared end is the tie; else the new end
            // is tied to the curve it was cut against, `Sketch::cutter`, by a point on it or (at
            // a touch) by the Tangent at the point, which holds the point on both curves itself.
            // Nothing else that passes there is tied: that would join curves the trim did not cut.
            if made {
                if let Some(cutter) = Self::cutter(&x.others) {
                    if x.others.len() > 1 {
                        held_on.push((x.others.clone(), cutter));
                    }
                    if x.tangent.contains(&cutter) {
                        touches.push((p, cutter));
                    } else {
                        ties.push(match self.curve(cutter).unwrap() {
                            Curve::Arc { .. } if self.is_part_curve(cutter) => Constraint::ArcContact(p, cutter),
                            _ => Constraint::PointOn(p, cutter),
                        });
                    }
                }
            }
            for &other in &x.tangent {
                if self.curve(other).and_then(Curve::ends).is_some_and(|(a, b)| a == p || b == p) {
                    touches.push((p, other));
                }
            }
        }
        for (others, cutter) in &held_on {
            let _ = write!(receipt, " Its new end where {} meet is held on {} only.", names(self, others), name(self, *cutter));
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
        // the point (file version 45), which holds the point on both curves by itself.
        for (p, other) in touches {
            let ends_at = |c: Option<Curve>| c.and_then(Curve::ends).is_some_and(|(a, b)| a == p || b == p);
            let Some(piece) = family.iter().copied().find(|&k| ends_at(self.curve(k))) else { continue };
            let Some(slot) = self.constraints.iter().position(|&(_, r)| {
                matches!(r, Constraint::Tangent(a, b) if (family.contains(&a) && b == other) || (family.contains(&b) && a == other))
            }) else {
                // No Tangent says they touch here any more: the new end is tied by a point on.
                if !ends_at(self.curve(other)) {
                    self.add_constraint(Constraint::PointOn(p, other), ids)?;
                }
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
        // A Tangent at a point that this cut wrote or moved onto a piece, whose point the cut
        // made a shared end of a line and an arc, is saved as the plain Tangent of the shared
        // end, as files before version 45 say it (the solver reads a shared end so). Only a
        // relation naming a piece at one of this cut's new ends: a Tangent at a point anywhere
        // else in the sketch is the person's and stays as it is (round five, ruling 1).
        let new_ends: HashSet<PointId> = boundary.iter().map(|b| b.1).collect();
        for i in 0..self.constraints.len() {
            if let Constraint::TangentAt(a, b, p) = self.constraints[i].1 {
                if !(family.contains(&a) || family.contains(&b)) || !new_ends.contains(&p) {
                    continue;
                }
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
                    "{kind} {} is no longer a {word} that can be edited: {}",
                    counts[usize::from(ring)],
                    self.ties_left(&prior, pattern)
                ));
            }
        }
        // A relation this cut wrote again with the very meaning of one it removed keeps that
        // one's id: for the person nothing was removed (round five, finding 6).
        let prior_ids: HashSet<ConstraintId> = prior.constraints.iter().map(|r| r.0).collect();
        for i in 0..self.constraints.len() {
            let (k, c) = self.constraints[i];
            if prior_ids.contains(&k) {
                continue;
            }
            let free = |o: ConstraintId| !self.constraints.iter().any(|r| r.0 == o);
            if let Some(&(old, _)) = prior.constraints.iter().find(|&&(o, was)| was == c && free(o)) {
                self.constraints[i].0 = old;
                reasons.remove(&old);
            }
        }
        let live: HashSet<_> = self.constraints.iter().map(|(k, _)| *k).collect();
        let mut removed: Vec<_> = labels.into_iter().filter(|(k, _)| !live.contains(k)).collect();
        removed.sort_by_key(|(k, _)| *k);
        let removed_now = removed.clone();
        if removed.is_empty() {
            receipt.push_str(" Every relation and dimension stays.");
        } else {
            let items: Vec<_> = removed
                .into_iter()
                .map(|(k, label)| format!("{label} ({})", reasons.get(&k).map_or("it named the piece the trim removed", String::as_str)))
                .collect();
            let _ = write!(receipt, " Removed {}.", items.join("; "));
            // A curve the trim did not cut keeps exactly the relations it had that name nothing
            // that went (round four, ruling 2); where one that named what went held it, say
            // which curve and what no longer holds it.
            for (k, c) in &self.curves {
                if family.contains(k) || *k == id {
                    continue;
                }
                let own: HashSet<PointId> = loops::curve_points(*c).collect();
                let held: Vec<&str> = removed_now
                    .iter()
                    .filter(|(r, _)| prior.constraints.iter().find(|x| x.0 == *r).is_some_and(|&(_, was)| {
                        let (points, curves) = was.operands();
                        let named_gone = curves.iter().any(|&c| self.curve(c).is_none())
                            || points.iter().any(|&p| self.point(p).is_err());
                        named_gone && (curves.contains(k) || points.iter().any(|p| own.contains(p)))
                    }))
                    .map(|(_, label)| label.as_str())
                    .collect();
                if !held.is_empty() {
                    let _ = write!(receipt, " {} is no longer held by {}.", name(self, *k), held.join("; "));
                }
            }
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

    /// What is left of the ties among a pattern's curves, as the sketch now holds them: which
    /// of its curves have every point still placed by its relations and guides, and which
    /// do not (trim2, ruling J).
    fn ties_left(&self, prior: &Sketch, pattern: &super::SketchPattern) -> String {
        let live: Vec<Constraint> = pattern
            .relations
            .iter()
            .filter_map(|k| self.constraints.iter().find(|(id, _)| id == k).map(|r| r.1))
            .collect();
        let guides: HashSet<CurveId> = pattern.guides.iter().copied().filter(|&g| self.curve(g).is_some()).collect();
        let mut placed: HashSet<PointId> = HashSet::new();
        for c in &live {
            let (points, curves) = c.operands();
            placed.extend(points);
            for g in curves.into_iter().filter(|g| guides.contains(g)) {
                placed.extend(loops::curve_points(self.curve(g).unwrap()));
            }
        }
        for &g in &guides {
            placed.extend(loops::curve_points(self.curve(g).unwrap()));
        }
        let members = pattern.seeds.curves.iter().chain(pattern.copies.iter().flat_map(|c| &c.curves));
        let (mut held, mut loose, mut gone) = (Vec::new(), Vec::new(), Vec::new());
        for &k in members {
            match self.curve(k) {
                None => gone.push(prior.curve_name(k).unwrap_or_else(|| format!("Curve {k}"))),
                Some(c) => {
                    // By the name the person knew it by before the cut.
                    let name = prior.curve_name(k).unwrap_or_else(|| format!("Curve {k}"));
                    if loops::curve_points(c).all(|p| placed.contains(&p)) { held.push(name) } else { loose.push(name) }
                }
            }
        }
        let list = |names: &[String]| match names {
            [] => String::new(),
            [one] => one.clone(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        };
        let mut said = match (held.is_empty(), loose.is_empty()) {
            (true, true) => "none of its curves is left.".to_owned(),
            (true, false) => format!("its ties no longer fully place {}.", list(&loose)),
            (false, true) => format!("its ties still fully place {}.", list(&held)),
            (false, false) => {
                let verb = if loose.len() == 1 { "is" } else { "are" };
                format!("its ties still fully place {}. {} {verb} no longer fully placed by them.", list(&held), list(&loose))
            }
        };
        if !gone.is_empty() {
            write!(said, " {} went.", list(&gone)).unwrap();
        }
        said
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
            self.goes_whole(id, old, &name, reasons)?;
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

}

type Break = (f64, PointId);
type Interval = (Break, Break, f64);

