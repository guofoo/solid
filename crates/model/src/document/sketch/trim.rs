//! Remove one interval, splitting its neighbours at the same point identities.
mod relations;
use super::*;
use intersections::{delta, norm, Span, EPS};
use std::collections::HashSet;

#[derive(Clone)]
struct Crossing {
    t: f64,
    xy: P2,
    others: Vec<CurveId>,
}

impl Document {
    pub fn sketch_trim(&mut self, sketch: ItemId, curve: CurveId, at: P2) -> Result<String, String> {
        let ((dimensions, relations), _) = self.edit_sketch(sketch, Some(SketchEdit::HoldTrimmedPose), |s, ids| {
            s.trim(curve, at, ids)
        })?;
        self.name_last_edit("Trim");
        Ok(format!(
            "Trimmed the curve. Removed {dimensions} dimension{} and {relations} relation{}",
            if dimensions == 1 { "" } else { "s" },
            if relations == 1 { "" } else { "s" }
        ))
    }
}

impl Sketch {
    fn trim(&mut self, id: CurveId, at: P2, ids: &mut SketchIds) -> Result<(usize, usize), String> {
        let curve = self.curve(id).ok_or("Pick a curve to trim.")?;
        if self.is_part_curve(id) {
            return Err("Use Release Reference before trimming a converted edge.".into());
        }
        if self.is_construction(id) {
            return Err("Pick a drawing curve to trim.".into());
        }
        let span = Span::new(self, curve)?;
        if !at.iter().all(|v| v.is_finite()) {
            return Err("The trim point must be finite.".into());
        }
        if matches!(span, Span::Round{c,..} if norm(delta(c,at)) <= EPS) {
            return Err("Click the round edge to trim.".into());
        }
        let circle = matches!(curve, Curve::Circle { .. });
        let mut crossings: Vec<Crossing> = Vec::new();
        for &(other, c) in &self.curves {
            if id == other || (self.is_construction(other) && !self.is_part_curve(other)) {
                continue;
            }
            let other_span = Span::new(self, c)?;
            for xy in span.intersections(other_span) {
                if let Some(crossing) = crossings.iter_mut().find(|x| norm(delta(x.xy, xy)) <= EPS) {
                    crossing.others.push(other);
                } else {
                    crossings.push(Crossing {
                        t: span.parameter(xy),
                        xy,
                        others: vec![other],
                    });
                }
            }
        }
        if crossings.is_empty() || circle && crossings.len() < 2 {
            return Err("Trim needs two crossings on a circle or a crossing on a line or arc.".into());
        }
        if !circle {
            for t in [0., 1.] {
                if !crossings.iter().any(|x| x.t == t) {
                    crossings.push(Crossing {
                        t,
                        xy: span.at(t),
                        others: Vec::new(),
                    });
                }
            }
        }
        crossings.sort_by(|a, b| a.t.total_cmp(&b.t));
        let click = span.parameter(at);
        if crossings.iter().any(|x| norm(delta(span.at(click), x.xy)) <= EPS) {
            return Err("Click inside a piece, away from the crossing.".into());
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
        let mut neighbor_cuts: BTreeMap<CurveId, Vec<(f64, PointId)>> = BTreeMap::new();
        let mut boundary = Vec::new();
        let mut joins = Vec::new();
        let old_constraints: Vec<_> = self
            .constraints
            .iter()
            .map(|&(id, c)| (id, names::dimension_kind(c).is_some()))
            .collect();
        for &k in &[lo, hi] {
            let x = &crossings[k];
            let mut ends = BTreeSet::new();
            for cid in std::iter::once(&id).chain(&x.others) {
                if let Some((a, b)) = self.curve(*cid).and_then(Curve::ends) {
                    for p in [a, b] {
                        if norm(delta(self.point(p)?, x.xy)) <= EPS {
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
            for &other in &x.others {
                let neighbor = self.curve(other).unwrap();
                if self.is_part_curve(other) {
                    if !neighbor.ends().is_some_and(|(a,b)| a == p || b == p) {
                        let contact = match neighbor {
                            Curve::Arc { .. } => Constraint::ArcContact(p, other),
                            _ => Constraint::PointOn(p, other),
                        };
                        if !self.constraints.iter().any(|r| r.1 == contact) {
                            self.add_constraint(contact, ids)?;
                        }
                    }
                    continue;
                }
                let t = Span::new(self, neighbor)?.parameter(x.xy);
                neighbor_cuts.entry(other).or_default().push((t, p));
            }
        }
        for (removed, kept) in joins {
            self.join_trim_endpoints(removed, kept);
        }
        let curve = self.curve(id).unwrap();
        let mut old_points = HashSet::new();
        for (neighbor, mut cuts) in neighbor_cuts {
            let c = self.curve(neighbor).unwrap();
            // A whole circle has no endpoint. A second break diametrically opposite the first
            // gives two ordinary arcs if just one of the boundaries lands on it.
            if matches!(c, Curve::Circle { .. }) && cuts.len() == 1 {
                let t = (cuts[0].0 + 0.5) % 1.;
                let p = self.add_point(Span::new(self, c)?.at(t), ids)?;
                cuts.push((t, p));
            }
            let intervals = pieces(c, &mut cuts);
            if intervals.len() > 1 {
                self.replace_pieces(neighbor, c, intervals, ids, &mut old_points)?;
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
        self.replace_pieces(id, curve, intervals, ids, &mut old_points)?;
        for &(_, c) in &self.curves {
            for p in loops::curve_points(c) {
                old_points.remove(&p);
            }
        }
        self.points.retain(|(p, _)| !old_points.contains(p));
        self.constraints
            .retain(|(_, c)| !loops::uses_removed(*c, &old_points, &HashSet::new()));
        let live: HashSet<_> = self.constraints.iter().map(|(id, _)| *id).collect();
        let removed: Vec<_> = old_constraints
            .into_iter()
            .filter(|(id, _)| !live.contains(id))
            .collect();
        let dims = removed.iter().filter(|(_, d)| *d).count();
        Ok((dims, removed.len() - dims))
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
    ) -> Result<(), String> {
        old_points.extend(loops::curve_points(old));
        self.arc_through.remove(&id);
        if intervals.is_empty() {
            self.remove_curves(&HashSet::from([id]));
            return Ok(());
        }
        // Keep the longest piece. Equal pieces are ordered from the stored start.
        let retained = intervals
            .iter()
            .enumerate()
            .reduce(|a, b| if b.1 .2 > a.1 .2 + 1e-12 { b } else { a })
            .unwrap()
            .0;
        let line = matches!(old, Curve::Line { .. });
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
                pieces.push(self.add_curve(c, ids)?);
            }
        }
        let aligned = self.constraints.iter().find_map(|(_, c)| match *c {
            Constraint::Horizontal(l) if l == id => Some(true),
            Constraint::Vertical(l) if l == id => Some(false),
            _ => None,
        });
        if matches!(old, Curve::Circle { .. }) {
            self.curve_numbers.remove(&id);
        }
        self.trim_relations(id, old, &pieces)?;
        for piece in pieces {
            if let Some(horizontal) = aligned {
                self.add_constraint(
                    if horizontal {
                        Constraint::Horizontal(piece)
                    } else {
                        Constraint::Vertical(piece)
                    },
                    ids,
                )?;
            } else if !line {
                self.add_constraint(Constraint::Equal(id, piece), ids)?;
            }
        }
        Ok(())
    }
}

type Break = (f64, PointId);
type Interval = (Break, Break, f64);

fn pieces(curve: Curve, cuts: &mut Vec<Break>) -> Vec<Interval> {
    if let Some((a, b)) = curve.ends() {
        cuts.extend([(0., a), (1., b)]);
    }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    cuts.dedup_by_key(|p| p.1);
    let mut intervals: Vec<_> = cuts
        .windows(2)
        .map(|pair| (pair[0], pair[1], pair[1].0 - pair[0].0))
        .collect();
    if matches!(curve, Curve::Circle { .. }) {
        let (first, last) = (cuts[0], *cuts.last().unwrap());
        intervals.push((last, first, 1. + first.0 - last.0));
    }
    intervals
}
