//! Picking and editing the active sketch, in plane-local millimetres.
use super::*;
use solid_engine::{Constraint, Curve, SketchGeometry, P2};
use solid_model::SketchDatum;

pub mod display;
mod tool;
pub(super) use tool::TOOL_HINT;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod ask_table;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Point(u32),
    Curve(u32),
    Label(u32),
    Datum(SketchDatum),
}

pub fn lookup<T: Copy>(entries: &[(u32, T)], id: u32) -> Option<T> {
    entries.iter().find(|(key, _)| *key == id).map(|(_, value)| *value)
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn length([x, y]: P2) -> f64 {
    x.hypot(y)
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub(super) fn curve_distance(g: &SketchGeometry, curve: Curve, p: P2) -> Option<f64> {
    let at = |id| lookup(&g.points, id);
    Some(match curve {
        Curve::Line { a, b } => solid_viewport::math::dist_point_segment_2d(p, at(a)?, at(b)?),
        Curve::Circle { center, radius } => (length(sub(p, at(center)?)) - radius).abs(),
        Curve::Arc {
            center,
            start,
            end,
            clockwise,
        } => {
            let (c, a, b) = (at(center)?, at(start)?, at(end)?);
            let first = sub(a, c);
            let sweep = |q| {
                let v = sub(q, c);
                let angle = cross(first, v).atan2(dot(first, v));
                (if clockwise { -angle } else { angle }).rem_euclid(std::f64::consts::TAU)
            };
            if sweep(p) <= sweep(b) {
                (length(sub(p, c)) - length(first)).abs()
            } else {
                length(sub(p, a)).min(length(sub(p, b)))
            }
        }
    })
}

// Projection can give coincident lines slightly different distances. Keep the
// first curve (the seed before its generated guides) for a sub-pixel tie.
fn nearest(entries: impl Iterator<Item = (Pick, f64)>, reach: f64) -> Option<Pick> {
    entries
        .filter(|(_, distance)| *distance <= reach)
        .reduce(|best, next| if next.1 + reach * 1e-5 < best.1 { next } else { best })
        .map(|(pick, _)| pick)
}

pub fn hit(g: &SketchGeometry, p: P2, reach: f64) -> Option<Pick> {
    nearest(g.points.iter().map(|&(id, q)| (Pick::Point(id), length(sub(p, q)))), reach).or_else(|| {
        nearest(g.curves.iter().filter_map(|&(id, c)| Some((Pick::Curve(id), curve_distance(g, c, p)?))), reach)
    })
}

pub fn hit_projected(g: &SketchGeometry, at: P2, project: impl Fn(P2) -> Option<P2>) -> Option<Pick> {
    nearest(point_hits(g, at, POINT_PICK_PIXELS, &project, true), POINT_PICK_PIXELS).or_else(|| {
        nearest(g.curves.iter().filter_map(|&(id, _)| {
            let distance = g.curve_segments(id).ok()?.into_iter().filter_map(|[a, b]| {
                Some(solid_viewport::math::dist_point_segment_2d(at, project(a)?, project(b)?))
            }).min_by(f64::total_cmp)?;
            Some((Pick::Curve(id), distance))
        }), 8.)
    })
}

fn point_hits<'a>(g: &'a SketchGeometry, at: P2, radius: f64, project: &'a impl Fn(P2) -> Option<P2>,
    projected: bool) -> impl Iterator<Item = (Pick, f64)> + 'a {
    g.points.iter().filter_map(move |&(id, p)| {
        let pixel = project(p)?;
        let distance = length(sub(at, pixel));
        if distance > radius { return None; }
        // At low zoom even a short edge needs a pickable middle. Reserve a
        // third of its projected length at each end for its corners.
        if !projected { return Some((Pick::Point(id), distance)); }
        let reach = g.curves.iter().filter_map(|&(_, curve)| {
            let Curve::Line { a, b } = curve else { return None };
            let other = if a == id { b } else if b == id { a } else { return None };
            let span = length(sub(pixel, project(lookup(&g.points, other)?)?));
            (span > 1e-6).then_some(span / 3.)
        }).fold(radius, f64::min);
        (distance <= reach).then_some((Pick::Point(id), distance))
    })
}

const POINT_PICK_PIXELS: f64 = 3.;

/// The projection a sketch click was made with: plane points to window pixels, and a window
/// pixel to its plane point with the reach of a snap there.
pub trait Projects {
    fn project(&self, point: P2) -> Option<P2>;
    fn hit(&self, at: P2) -> Option<(P2, f64)>;
}

impl Projects for solid_viewport::view::SketchProjection {
    fn project(&self, point: P2) -> Option<P2> { solid_viewport::view::SketchProjection::project(self, point) }
    fn hit(&self, at: P2) -> Option<(P2, f64)> { solid_viewport::view::SketchProjection::hit(self, at) }
}

pub(super) fn hit_datum(at: P2, reach: f64, project: impl Fn(P2) -> Option<P2>) -> Option<Pick> {
    hit_datum_with_point_reach(at, reach, reach, project)
}

pub(super) fn hit_datum_projected(at: P2, project: impl Fn(P2) -> Option<P2>) -> Option<Pick> {
    hit_datum_with_point_reach(at, 8., POINT_PICK_PIXELS, project)
}

fn hit_datum_with_point_reach(at: P2, reach: f64, point_reach: f64, project: impl Fn(P2) -> Option<P2>) -> Option<Pick> {
    if project([0.; 2]).is_some_and(|p| length(sub(at, p)) <= point_reach) {
        return Some(Pick::Datum(SketchDatum::Origin));
    }
    nearest(SketchDatum::ALL.into_iter().filter_map(|datum| {
        let [a, b] = datum.line()?;
        let line = [project(a)?, project(b)?];
        (length(sub(line[1], line[0])) > 1e-8).then(|| (Pick::Datum(datum), length(sub(at, foot(at, line)))))
    }), reach)
}

pub(super) fn prefer_point(hit: Option<Pick>, datum: Option<Pick>) -> Option<Pick> {
    match (hit, datum) {
        (Some(Pick::Curve(_)), Some(Pick::Datum(SketchDatum::Origin))) => datum,
        _ => hit.or(datum),
    }
}

pub fn select(picked: &mut Vec<Pick>, hit: Option<Pick>, additive: bool) {
    if !additive || hit.is_none() {
        picked.clear();
    }
    if let Some(hit) = hit {
        if let Some(i) = picked.iter().position(|p| *p == hit) {
            picked.remove(i);
        } else {
            picked.push(hit);
        }
    }
}

impl Pick {
    pub(super) fn materialize(self, doc: &mut Document, sketch: ItemId) -> Result<Self, String> {
        let Self::Datum(datum) = self else { return Ok(self) };
        let key = doc.sketch_datum(sketch, datum)?;
        Ok(if datum == SketchDatum::Origin { Self::Point(key) } else { Self::Curve(key) })
    }

    pub fn exists(self, s: &solid_model::Sketch) -> bool {
        match self {
            Self::Point(id) => lookup(&s.points, id).is_some(),
            Self::Curve(id) => lookup(&s.curves, id).is_some(),
            Self::Label(id) => lookup(&s.constraints, id).is_some(),
            Self::Datum(_) => true,
        }
    }
    pub fn outline(self, s: &solid_model::Sketch) -> Option<solid_model::OutlineId> {
        let Self::Curve(c) = self else { return None };
        s.outlines.iter().find(|(_, ids)| ids.contains(&c)).map(|(id, _)| *id)
    }
}

impl State {
    // Coincident's second pick competes at the click, in the same coordinates and with
    // the same reach as the first. Keep short edges' middles available for Point On.
    pub(super) fn next_coincident_point(&self, g: &SketchGeometry, at: P2, plane_reach: Option<f64>,
        project: impl Fn(P2) -> Option<P2>) -> Option<Pick> {
        let first = self.editor.as_ref()?.coincident_first()?;
        let reach = plane_reach.unwrap_or(POINT_PICK_PIXELS);
        let origin = project([0.; 2]).map(|q| (Pick::Datum(SketchDatum::Origin), length(sub(at, q))));
        point_hits(g, at, reach, &project, plane_reach.is_none()).chain(origin)
            .filter(|&(pick, d)| pick != first && d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|(pick, _)| pick)
    }

    pub fn select_sketch(&mut self, pick: Option<Pick>, additive: bool) -> String {
        let Some(e) = &mut self.editor else {
            return String::new();
        };
        let sk = features::sketch(&self.doc, e.id).unwrap();
        // With no other point in reach keep the first pick and its prompt. In particular
        // do not toggle it off, or redirect a second pick of a part point to the first.
        if let Some(first) = e.coincident_first() {
            if pick == Some(first) { return "That point is already selected".into(); }
        }
        // At a snap, the projected datum and the drawn point occupy the same pixel.
        // Picking that pixel edits the drawn point. The datum itself is available along its curve.
        let pick = pick.map(|hit| match hit {
            Pick::Point(p) if sk.is_part_point(p) && e.coincident_first().is_none() => sk.constraints.iter().find_map(|&(_,c)| match c {
                Constraint::Coincident(a,b) if a == p && !sk.is_part_point(b) => Some(Pick::Point(b)),
                Constraint::Coincident(a,b) if b == p && !sk.is_part_point(a) => Some(Pick::Point(a)),
                _ => None,
            }).unwrap_or(hit),
            _ => hit,
        });
        // A relation's second click where two points lie takes the one not yet picked (N-157,
        // ruling 4): the drawn point, or the origin under it.
        let pick = match pick {
            Some(Pick::Point(p)) if additive && e.extends_pick_set() && e.picked.contains(&Pick::Point(p)) => {
                let at = self.doc.sketch_geometry(e.id).and_then(|g| lookup(&g.points, p));
                let other = at.and_then(|at| {
                    let g = self.doc.sketch_geometry(e.id)?;
                    let same = |q: P2| (q[0] - at[0]).hypot(q[1] - at[1]) <= 1e-6;
                    g.points.iter().filter(|&&(q, place)| q != p && same(place) && !e.picked.contains(&Pick::Point(q)))
                        .min_by_key(|&&(q, _)| sk.is_datum_point(q)).map(|&(q, _)| Pick::Point(q))
                        .or_else(|| (same([0., 0.]) && !e.picked.contains(&Pick::Datum(SketchDatum::Origin)))
                            .then_some(Pick::Datum(SketchDatum::Origin)))
                });
                other.or(pick)
            }
            _ => pick,
        };
        if !additive { e.source_picks.clear(); }
        select(&mut e.picked, pick.filter(|p| p.exists(sk)), additive);
        self.picked_words()
    }

    /// The bar's words for what is picked in the editor: a dimension as drawn, and while the
    /// part's edges are being checked with no figure of the pose held (N-323, laws 3 and 4).
    pub fn picked_words(&self) -> String {
        let Some(e) = &self.editor else { return String::new() };
        let Some(sk) = features::sketch(&self.doc, e.id) else { return String::new() };
        match &e.picked[..] {
            [] => "No outline selected".into(),
            // A projected edge is named as the sketch's list names it, not as a centreline
            // (smalls2 D.9, the fourteenth by-hand session, finding 4).
            [Pick::Curve(c)] if sk.is_construction(*c) && !sk.is_part_curve(*c) => match lookup(&sk.curves, *c) {
                Some(Curve::Line { .. }) => "Selected centreline. Press Delete to remove it".into(),
                _ => "Selected construction curve. Press Delete to remove it".into(),
            },
            [Pick::Curve(c)] => format!("Selected {}. Press Delete to remove it", self.doc.sketch_curve_name(e.id, *c).unwrap()),
            [Pick::Point(p)] => format!("Selected {}", sk.point_name(*p)),
            [Pick::Datum(datum)] => format!("Selected {}", datum.name()),
            [Pick::Label(k)] => self.display_geometry(e.id).and_then(|g| lookup(&g.constraints, *k))
                .and_then(|c| self.shown_constraint_label(e.id, *k, c))
                .unwrap_or_else(|| self.doc.sketch_constraint_name(e.id, *k).unwrap()),
            picks => format!("{} sketch items selected", picks.len()),
        }
    }
    pub fn pick_sketch_label(&mut self, label: u32, plane_hit: Option<(P2, f64)>, shift: bool) -> Result<String, &'static str> {
        let id = self.editor.as_ref().ok_or("Edit a sketch first")?.id;
        features::sketch(&self.doc, id).and_then(|s| lookup(&s.constraints, label))
            .ok_or("That dimension or relation is no longer in the sketch")?;
        let geometry = plane_hit.and_then(|(p, reach)| {
            prefer_point(hit(&self.pick_geometry(id)?, p, reach), hit_datum(p, reach, Some))
        });
        Ok(self.select_sketch(Some(geometry.unwrap_or(Pick::Label(label))), shift))
    }
    pub fn pick_sketch_at(&mut self, p: P2, reach: f64, shift: bool) -> String {
        if let Some(message) = self.choose_reference_at(p,reach) { return message; }
        let pick = self
            .editor
            .as_ref()
            .and_then(|e| self.pick_geometry(e.id))
            .and_then(|g| self.next_coincident_point(&g, p, Some(reach), Some).or_else(|| hit(&g, p, reach)));
        let datum = hit_datum(p, reach, Some);
        if pick.is_none() && datum != Some(Pick::Datum(SketchDatum::Origin)) {
            if let Some(msg) = self.pick_source_at(p, reach, shift, datum.is_none()) { return msg; }
        }
        self.select_sketch(prefer_point(pick, datum), shift)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Horizontal,
    Vertical,
    Parallel,
    Perpendicular,
    Tangent,
    Equal,
    Coincident,
    Fix,
    Dimension,
    Midpoint,
}
fn point(g: &SketchGeometry, id: u32) -> P2 {
    lookup(&g.points, id).expect("curve references a sketch point")
}
fn ends(g: &SketchGeometry, c: Curve) -> Option<[P2; 2]> {
    let (a, b) = c.ends()?;
    Some([point(g, a), point(g, b)])
}
fn radius(g: &SketchGeometry, c: Curve) -> Option<f64> {
    match c {
        Curve::Circle { radius, .. } => Some(radius),
        Curve::Arc { center, start, .. } => Some(length(sub(point(g, center), point(g, start)))),
        _ => None,
    }
}
fn foot(p: P2, [a, b]: [P2; 2]) -> P2 {
    let v = sub(b, a);
    let t = dot(sub(p, a), v) / dot(v, v);
    [a[0] + t * v[0], a[1] + t * v[1]]
}
pub fn value(c: Constraint) -> Option<f64> {
    c.dimension_value()
}

impl Command {
    fn need(self) -> &'static str {
        match self {
            Self::Horizontal => "Horizontal needs a line or two points. Pick both points to put them level.",
            Self::Vertical => "Vertical needs a line or two points. Pick both points to put one above the other.",
            Self::Fix => "Fix needs one or more points",
            Self::Parallel => "Parallel needs two lines",
            Self::Perpendicular => "Perpendicular needs two lines",
            Self::Equal => "Equal needs two lines or two round curves",
            Self::Tangent => "Tangent needs a line and a round curve, or two round curves",
            Self::Coincident => "Coincident needs two points or a point and a curve",
            Self::Midpoint => "Midpoint needs a point and a line",
            Self::Dimension => {
                "Dimension needs one line, two points, a point and a line, a circle or arc, or two lines"
            }
        }
    }

    fn constraints(self, g: &SketchGeometry, picks: &[Pick]) -> Result<Vec<Constraint>, String> {
        use Pick::{Curve as C, Point as P};
        let curve = |id| lookup(&g.curves, id);
        let line = |id| matches!(curve(id), Some(Curve::Line { .. }));
        let round = |id| curve(id).is_some_and(|c| c.center().is_some());
        let line_ends = |id| ends(g, curve(id).unwrap()).unwrap();
        if self == Self::Fix && !picks.is_empty() {
            let mut fixed: std::collections::HashSet<_> = g.constraints.iter().filter_map(|(_, c)| {
                if let Constraint::Fix(id) = c { Some(*id) } else { None }
            }).collect();
            loop {
                let before = fixed.len();
                for (_, constraint) in &g.constraints {
                    if let Constraint::Coincident(a, b) = *constraint {
                        if fixed.contains(&a) || fixed.contains(&b) {
                            fixed.extend([a, b]);
                        }
                    }
                }
                if fixed.len() == before { break; }
            }
            let mut add = Vec::new();
            for pick in picks {
                let P(id) = *pick else { return Err(self.need().into()) };
                if fixed.insert(id) { add.push(Constraint::Fix(id)); }
            }
            if add.is_empty() {
                return Err(match picks {
                    [P(id)] => format!("Point {id} is already fixed"),
                    _ => "The selected points are already fixed".into(),
                });
            }
            return Ok(add);
        }
        if !picks.is_empty() && matches!(self, Self::Horizontal | Self::Vertical) {
            if let [P(a), P(b)] = picks {
                return Ok(vec![if self == Self::Horizontal {
                    Constraint::HorizontalPoints(*a, *b)
                } else {
                    Constraint::VerticalPoints(*a, *b)
                }]);
            }
            return picks
                .iter()
                .map(|pick| match (self, *pick) {
                    (Self::Horizontal, C(id)) if line(id) => Ok(Constraint::Horizontal(id)),
                    (Self::Vertical, C(id)) if line(id) => Ok(Constraint::Vertical(id)),
                    _ => Err(self.need().into()),
                })
                .collect();
        }
        // Tangent at a point both curves pass through (trim2): the relation itself holds the
        // point on each curve and the tangency there (round four, ruling 1).
        if let (Self::Tangent, [P(p), C(a), C(b)]) = (self, picks) {
            if !(round(*a) || round(*b)) || a == b {
                return Err(self.need().into());
            }
            for k in [*a, *b] {
                let c = curve(k).unwrap();
                let end = c.ends().is_some_and(|(s, e)| s == *p || e == *p);
                let near = curve_distance(g, c, point(g, *p)).is_some_and(|d| d <= 1e-4);
                if !end && !near {
                    return Err("Tangent at a point needs a point both curves pass through".into());
                }
            }
            return Ok(vec![Constraint::TangentAt(*a, *b, *p)]);
        }
        let c = match (self, picks) {
            (Self::Midpoint, [P(p), C(l)] | [C(l), P(p)]) if line(*l) => Constraint::Midpoint(*p,*l),
            (Self::Parallel, [C(a), C(b)]) if line(*a) && line(*b) => Constraint::Parallel(*a, *b),
            (Self::Perpendicular, [C(a), C(b)]) if line(*a) && line(*b) => Constraint::Perpendicular(*a, *b),
            (Self::Tangent, [C(a), C(b)]) if round(*a) || round(*b) => Constraint::Tangent(*a, *b),
            (Self::Equal, [C(a), C(b)]) if line(*a) && line(*b) || round(*a) && round(*b) => Constraint::Equal(*a, *b),
            (Self::Coincident, [P(a), P(b)]) => Constraint::Coincident(*a, *b),
            (Self::Coincident, [P(p), C(c)] | [C(c), P(p)]) => Constraint::PointOn(*p, *c),
            (Self::Dimension, [C(c)]) if line(*c) => {
                let [a, b] = g.dimension_ends(*c).unwrap().map(|p| point(g, p));
                Constraint::Length(*c, length(sub(b, a)))
            }
            (Self::Dimension, [C(c)]) if matches!(curve(*c), Some(Curve::Circle{..})) => Constraint::Diameter(*c, 2.*radius(g,curve(*c).unwrap()).unwrap()),
            (Self::Dimension, [C(c)]) if round(*c) => Constraint::Radius(*c, radius(g, curve(*c).unwrap()).unwrap()),
            (Self::Dimension, [P(a), P(b)]) => Constraint::Distance(*a, *b, length(sub(point(g, *a), point(g, *b)))),
            (Self::Dimension, [P(p), C(c)] | [C(c), P(p)]) if line(*c) => {
                let q = point(g, *p);
                Constraint::DistanceToLine(*p, *c, length(sub(q, foot(q, line_ends(*c)))))
            }
            (Self::Dimension, [C(a), C(b)]) if line(*a) && line(*b) => {
                Constraint::Angle(*a, *b, g.line_angle(*a, *b).map_err(|e| e.message)?)
            }
            (Self::Dimension, [C(a), C(b)]) if line(*a) && round(*b) || line(*b) && round(*a) => {
                let (side, round) = if line(*a) { (*a, *b) } else { (*b, *a) };
                let centre = curve(round).unwrap().center().unwrap();
                let at = point(g, centre);
                Constraint::DistanceToLine(centre, side, length(sub(at, foot(at, line_ends(side)))))
            }
            _ => return Err(self.need().into()),
        };
        Ok(vec![c])
    }
}

fn freedom(n: usize) -> String {
    format!("{n} degree{} of freedom", if n == 1 { "" } else { "s" })
}
pub fn state_note(doc: &Document, id: ItemId) -> String {
    let Some(s) = doc.sketch_state(id) else {
        return String::new();
    };
    if features::sketch(doc, id).is_some_and(|sk| sk.points.is_empty()) { return "Empty sketch".into(); }
    let mut state = state_text(&doc.item(id).unwrap().name, s.freedom);
    if let Some(hint) = doc.sketch_free_motion(id) { state.push_str(&format!(". {hint}")); }
    if let Some(warning) = doc.sketch_axis_warning(id) { state.push_str(&format!(". {warning}")); }
    match build_note(doc, id) {
        Some(warning) => format!("{state}. {warning}"),
        None => state,
    }
}
/// Whether an edit has left outlines overlapping, so that Extrude would refuse the sketch.
fn build_note(doc: &Document, id: ItemId) -> Option<String> {
    doc.sketch_buildable(id).err()?;
    features::extrude_warning(&doc.profile_of(id)?)
}
fn state_text(name: &str, n: usize) -> String {
    if n == 0 {
        format!("{name} is fully constrained")
    } else {
        format!("{name} has {} left", freedom(n))
    }
}
pub fn with_state(doc: &Document, id: ItemId, message: String) -> String {
    format!("{}. {}", message.trim_end_matches('.'), state_note(doc, id))
}

impl State {
    pub fn constrain_picked(&mut self, cmd: Command) -> String {
        if cmd==Command::Dimension && self.editor.as_ref().is_some_and(|e|!e.source_picks.is_empty()) {
            return self.dimension_to_source()
        }
        let Some(e) = &self.editor else {
            return "Edit a sketch first".into();
        };
        let id = e.id;
        if cmd == Command::Fix && match e.picked.as_slice() {
            [Pick::Datum(SketchDatum::Origin)] => true,
            [Pick::Point(p)] => features::sketch(&self.doc, id).and_then(|sk| sk.point_datum(*p)) == Some(SketchDatum::Origin),
            _ => false,
        } {
            return with_state(&self.doc, id, "Origin is already fixed".into());
        }
        let pose = self.display_pose(id);
        let pairs = cmd == Command::Dimension && e.drawing.tool == SketchTool::Dimension;
        let axis = e.picked.iter().position(|pick| matches!((cmd, pick),
            (Command::Horizontal, Pick::Datum(SketchDatum::HorizontalAxis))
            | (Command::Vertical, Pick::Datum(SketchDatum::VerticalAxis))));
        // truth2: a dimension takes its measure without the solver's noise
        // (fields::without_noise); one that the other relations fix a hair away keeps the measure.
        let rounded = std::cell::Cell::new(false);
        let apply = |doc: &mut Document, cs: &[Constraint]| {
            match cs {
                [dimension, Constraint::Parallel(a, b)] if cmd == Command::Dimension => {
                    doc.sketch_constrain_dimension(id, *dimension, Some((*a, *b))).map(|key| vec![key])
                }
                _ => doc.sketch_constrain_many(id, cs),
            }
        };
        let mut result = Err(String::new());
        for shown in [true, false] {
            let constraints = |g: &SketchGeometry, picks: &[Pick]| {
                let measured = if let Some(axis) = axis { tool::axis_relation(cmd, g, picks, axis) } else {
                    let between = pairs.then(|| tool::parallel_distance(g, picks)).flatten();
                    between.map_or_else(|| cmd.constraints(g, picks), Ok)
                }?;
                let written: Vec<_> = measured.iter().map(|&c| crate::fields::dimension_from_geometry(c)).collect();
                rounded.set(written != measured);
                Ok(if shown { written } else { measured })
            };
            result = if e.picked.iter().any(|p| matches!(p, Pick::Datum(_))) {
                self.doc.edit_on_part(id, pose.as_deref(), |doc| {
                    let picks = e.picked.iter().map(|&pick| pick.materialize(doc, id)).collect::<Result<Vec<_>, _>>()?;
                    let cs = constraints(&doc.sketch_geometry(id).unwrap(), &picks)?;
                    apply(doc, &cs)
                })
            } else {
                let g = self.display_geometry(id).unwrap();
                constraints(&g, &e.picked).and_then(|cs| {
                    if let Some(pose) = pose.as_deref() {
                        self.doc.edit_on_part(id, Some(pose), |d| apply(d, &cs))
                    } else {
                        apply(&mut self.doc, &cs)
                    }
                })
            };
            if result.is_ok() || !rounded.get() { break; }
        }
        let message = match result {
            Ok(ids) => {
                if cmd == Command::Dimension {
                    self.editor.as_mut().unwrap().picked = vec![Pick::Label(ids[0])];
                }
                let reference = features::sketch(&self.doc,id).is_some_and(|s| s.constraints.iter().any(|&(k,c)| k == ids[0] && s.is_reference_dimension(c)));
                let note = if reference { " (reference)" } else { "" };
                return with_state(&self.doc, id, format!("{cmd:?} added{note}"));
            }
            Err(reason) => reason,
        };
        with_state(&self.doc, id, message)
    }
    pub fn delete_sketch_picks(&mut self) -> String {
        let Some(e) = &self.editor else {
            return "Edit a sketch first".into();
        };
        let id = e.id;
        let sk = features::sketch(&self.doc, id).unwrap();
        let curves: Vec<_> = e.picked.iter().filter_map(|p| match p { Pick::Curve(id) => Some(*id), _ => None }).collect();
        let labels: Vec<_> = e.picked.iter().filter_map(|p| match p { Pick::Label(id) => Some(*id), _ => None }).collect();
        let free: Vec<_> = sk.free_points().into_iter().map(|(p, _)| p).collect();
        let points: Vec<_> = e.picked.iter().filter_map(|p| match p { Pick::Point(id) if free.contains(id) => Some(*id), _ => None }).collect();
        if curves.is_empty() && labels.is_empty() && !points.is_empty() {
            // A free-standing point is a hole position: it goes with its dimensions and relations.
            let names: Vec<_> = points.iter().filter_map(|&p| self.doc.sketch_point_label(id, p)).collect();
            if let Err(reason) = self.doc.sketch_remove_points(id, &points) { return reason; }
            self.editor.as_mut().unwrap().picked.clear();
            return with_state(&self.doc, id, format!("Deleted {}", names.join(" and ")));
        }
        if curves.is_empty() && labels.is_empty() {
            return "Pick an outline curve, point, dimension or relation to delete".into();
        }
        let mut removed: Vec<_> = curves.iter().filter_map(|&c| self.doc.sketch_curve_name(id, c)).collect();
        let prior: Vec<_> = sk.constraints.iter().filter(|(k, _)| !labels.contains(k)).copied().collect();
        if labels.len() > 1 && labels.iter().all(|k| lookup(&sk.constraints, *k).is_some_and(|c| value(c).is_none())) {
            removed.push(format!("{} relations", labels.len()));
        } else {
            for k in &labels {
                if let Some(name) = self.doc.sketch_constraint_name(id, *k) {
                    removed.push(name.split(" = ").next().unwrap().to_owned());
                }
            }
        }
        // Free-standing points picked with the curves go in the same step (review F, finding 8).
        let point_names: Vec<_> = points.iter().filter_map(|&p| self.doc.sketch_point_label(id, p)).collect();
        // A point shared with a drawn line survives Delete. Like Release
        // Reference, dropping its last support can turn its size into a driver.
        let pose = self.display_pose(id);
        if let Err(reason) = self.doc.edit_on_part(id, pose.as_deref(), |doc| {
            doc.sketch_remove_entities(id, &[], &curves, &labels)?;
            if !points.is_empty() { doc.sketch_remove_points(id, &points)?; }
            Ok(())
        }) {
            return reason;
        }
        removed.extend(point_names);
        self.editor.as_mut().unwrap().picked.clear();
        let sk = features::sketch(&self.doc, id).unwrap();
        let mut counts = [0; 2];
        for (k, c) in prior {
            if !sk.constraints.iter().any(|(live, _)| *live == k) {
                counts[usize::from(value(c).is_some())] += 1;
            }
        }
        for (n, noun) in counts.into_iter().zip(["relation", "dimension"]) {
            if n > 0 { removed.push(format!("{n} {noun}{}", if n == 1 { "" } else { "s" })); }
        }
        if curves.is_empty() {
            with_state(&self.doc, id, format!("Removed {}", removed.join(", ")))
        } else {
            let mut message = format!("Deleted {}", removed.join(" and "));
            if let Some(note) = sk.outline_warning() { message.push_str(&format!(". {note}")); }
            message
        }
    }
    pub fn sketch_panel(&self, id: ItemId) -> Panel {
        let Some(sk) = features::sketch(&self.doc, id) else {
            return Panel::default();
        };
        #[cfg(test)]
        if self.doc.cached_sketch_state(id).is_none() {
            sketch_presentation::INSPECTION_ROWS.set(sketch_presentation::INSPECTION_ROWS.get() + sk.constraints.len());
        }
        let Some(solved) = self.doc.sketch_state(id) else {
            return Panel { state: "Sketch constraints could not be inspected".into(), ..Default::default() };
        };
        let n = solved.freedom;
        let mut panel = Panel {
            state: if sk.points.is_empty() {
                "Empty sketch".into()
            } else if n == 0 {
                "Fully constrained".into()
            } else {
                format!("Under-constrained: {}", freedom(n))
            },
            ..Default::default()
        };
        if let Some(note) = sk.outline_warning() {
            panel.state.push_str(&format!(". {note}"));
        }
        if let Some(note) = self.doc.sketch_axis_warning(id) {
            panel.state.push_str(&format!(". {note}"));
        }
        let Some(e) = self.editor.as_ref().filter(|e| e.id == id) else {
            return panel;
        };
        let g = self.display_geometry(id).unwrap();
        // N-323, law 3: while the part's edges are being checked, no figure of the pose held.
        let unchecked = self.support_unchecked(id);
        let mut names = std::collections::HashSet::new();
        panel.rows = g
            .constraints
            .iter()
            .filter_map(|&(k, c)| {
                let mut name = self.shown_constraint_label(id, k, c)?;
                if !names.insert(name.clone()) {
                    name = format!("{name} (#{k})");
                }
                Some((k, name))
            })
            .collect();
        panel.picked = e
            .picked
            .iter()
            .filter_map(|&p| match p {
                Pick::Point(p) if unchecked => Some(format!("{} at {}", sk.point_name(p), edit_gate::UPDATING)),
                Pick::Point(p) => {
                    let [u, v] = point(&g, p);
                    Some(format!("{} at ({}, {})", sk.point_name(p), show_number(u), show_number(v)))
                }
                Pick::Curve(k) if unchecked => Some(format!("{}, {}", self.doc.sketch_curve_name(id, k)?, edit_gate::UPDATING)),
                Pick::Curve(k) => {
                    let c = lookup(&g.curves, k)?;
                    let measure = if let Some(r) = radius(&g, c) {
                        if matches!(c,Curve::Circle {..}) { format!("diameter {} mm",show_number(2.*r)) }
                        else { format!("radius {} mm", show_number(r)) }
                    } else {
                        let [a, b] = g.dimension_ends(k)?;
                        let overall = if Some((a, b)) == c.ends() { "" } else { " overall" };
                        format!("{} mm{overall}", show_number(length(sub(point(&g, b), point(&g, a)))))
                    };
                    Some(format!("{}, {measure}", self.doc.sketch_curve_name(id, k)?))
                }
                Pick::Label(k) => self.shown_constraint_label(id, k, lookup(&g.constraints,k)?),
                Pick::Datum(datum) => Some(datum.name().into()),
            })
            .collect::<Vec<_>>()
            .join("\n");
        panel.fields = match e.picked.as_slice() {
            // A point's place and an outline's size are figures of the pose: not shown.
            [Pick::Point(_)] if unchecked => Vec::new(),
            [Pick::Point(p)] => {
                let [u, v] = point(&g, *p);
                crate::fields::shown::point(u, v)
            }
            [Pick::Label(k)] => {
                let mut fields = lookup(&g.constraints, *k)
                    .filter(|c| !sk.is_reference_dimension(*c))
                    .and_then(value)
                    .map(|v| vec![("Value", crate::fields::full_number(v))])
                    .unwrap_or_default();
                if !fields.is_empty() {
                    if let Some(diameter) = self.doc.sketch_axis_measure(id, *k) {
                        fields.push(("Measure as", if diameter { "Diameter" } else { "Radius" }.into()));
                    }
                }
                if let Some(measure) = self.doc.sketch_round_measure(id, *k) {
                    fields.push(("Measure to", measure.label().into()));
                }
                fields
            }
            _ if unchecked && e.picked_outline(&self.doc).is_some() => Vec::new(),
            _ => {
                let o = e
                    .picked_outline(&self.doc)
                    .and_then(|key| self.shown_outline(id, key));
                sketch_ui::params(self.doc.item(id).unwrap(), o.as_ref())
            }
        };
        panel
    }
}
#[derive(Default)]
pub struct Panel {
    pub state: String,
    pub picked: String,
    pub rows: Vec<(u32, String)>,
    pub fields: Vec<(&'static str, String)>,
}

pub fn move_point(doc: &mut Document, id: ItemId, p: u32, target: P2) -> String {
    let Some(state) = doc.sketch_state(id) else {
        return "Sketch no longer exists".into();
    };
    let name = features::sketch(doc, id).unwrap().point_name(p);
    let msg = if !state.free_points.contains(&p) {
        format!("{name} is fully constrained")
    } else {
        match doc.sketch_move_point(id, p, target) {
            Err(reason) => reason,
            Ok(()) => {
                let at = lookup(&features::sketch(doc, id).unwrap().points, p).unwrap();
                point_position_note(&name, at, target)
            }
        }
    };
    with_state(doc, id, msg)
}

fn point_position_note(name: &str, at: P2, target: P2) -> String {
    let position = format!("{name} at ({}, {})", show_number(at[0]), show_number(at[1]));
    if length(sub(at, target)) < 1e-6 {
        position
    } else {
        format!("{position}, as far as the constraints allow")
    }
}

pub struct PointDrag {
    pub point: u32,
    pub target: P2,
    pub preview: SketchGeometry,
    pub solved: solid_engine::Solved,
}
pub enum Drag {
    Foreign,
    Point(PointDrag),
}

impl State {
    pub fn begin_point_drag(&mut self, index: usize) {
        let Some(e) = self.editor.as_ref().filter(|e| e.drawing.tool == SketchTool::Pick) else {
            return;
        };
        let g = self.display_geometry(e.id).unwrap();
        let sk = features::sketch(&self.doc, e.id).unwrap();
        let grabbed = g.points.iter().filter(|(id, _)| !sk.is_datum_point(*id)).nth(index).copied();
        let e = self.editor.as_mut().unwrap();
        // Real sketch points always form the prefix. Construction and face snaps follow.
        e.drag = Some(match grabbed {
            Some((point, target)) => Drag::Point(PointDrag {
                point,
                target,
                preview: g,
                solved: self.doc.sketch_state(e.id).unwrap().clone(),
            }),
            None => Drag::Foreign,
        });
    }
    pub fn preview_point_drag(&mut self, target: P2) -> Option<String> {
        let id = self.editor.as_ref()?.id;
        let mut geometry = self.display_geometry(id)?;
        let sk = features::sketch(&self.doc, id)?;
        let held = sk.hold_part(&mut geometry);
        let e = self.editor.as_mut()?;
        let Some(Drag::Point(d)) = &mut e.drag else { return None };
        solid_engine::sketch_trace::mark("drag-move");
        d.target = target;
        let message = match sk.preview_point_move(&geometry, d.point, target) {
            Ok(solved) => {
                geometry.apply_solution(&solved);
                held.restore(&mut geometry);
                let msg = if solved.free_points.contains(&d.point) {
                    point_position_note(&sk.point_name(d.point), point(&geometry, d.point), target)
                } else {
                    format!("{} is fully constrained", sk.point_name(d.point))
                };
                d.preview = geometry;
                d.solved = solved;
                msg
            }
            Err(reason) => features::sketch(&self.doc, e.id)?.radius_refusal(&reason).unwrap_or(reason.message),
        };
        let state = state_text(&self.doc.item(e.id)?.name, d.solved.freedom);
        let hint = sk.free_motion(&d.solved).map_or_else(String::new, |hint| format!(". {hint}"));
        Some(format!("{}. {state}{hint}", message.trim_end_matches('.')))
    }
    pub fn end_point_drag(&mut self) -> Option<String> {
        let e = self.editor.as_mut()?;
        let Drag::Point(d) = e.drag.take()? else { return None };
        let id = e.id;
        let g = self.display_geometry(id)?;
        let original = lookup(&g.points, d.point)?;
        if original == d.target {
            return Some(with_state(&self.doc, id, "Point unchanged".into()));
        }
        Some(if self.display_pose(id).is_some() {
            self.doc.edit_on_part(id, Some(&g), |doc| Ok(move_point(doc, id, d.point, d.target))).unwrap_or_else(|e| e)
        } else {
            move_point(&mut self.doc, id, d.point, d.target)
        })
    }
}

impl Editor {
    pub fn remember_fillet_value(&mut self, sketch: &solid_model::Sketch) {
        if let Some((id, last)) = &mut self.last_fillet {
            if let Some(Constraint::Radius(_, value)) = lookup(&sketch.constraints, *id) { *last = value; }
        }
    }
}

impl State {
    pub fn sketch_fillet(&mut self, size: &str) -> String {
        let pose = self.editor.as_ref().and_then(|e| self.display_pose(e.id));
        let need = "Pick corners where two lines of an outline meet";
        let Some(e) = self.editor.as_mut() else { return need.into() };
        if e.drawing.tool != SketchTool::Pick {
            e.drawing.choose(SketchTool::Pick);
        }
        let Some(corners) = e.picked.iter().map(|pick| match *pick {
            Pick::Point(p) => Some(p), _ => None,
        }).collect::<Option<Vec<_>>>() else { return need.into() };
        let Some(&corner) = corners.first() else { return need.into() };
        e.remember_fillet_value(features::sketch(&self.doc, e.id).unwrap());
        let radius = if !size.trim().is_empty() {
            match read_value(size, Quantity::Length) {
                Ok(radius) => radius,
                Err(error) => return error.explain(size, || "Enter a positive fillet radius in Size".into()),
            }
        } else if let Some((_, last)) = e.last_fillet {
            last
        } else {
            let g = self.doc.sketch_geometry(e.id).unwrap();
            let shortest = g.curves.iter().filter_map(|(_, c)| match *c {
                Curve::Line { a, b } if a == corner || b == corner => Some(length(sub(point(&g, a), point(&g, b)))),
                _ => None,
            }).reduce(f64::min).unwrap_or(0.);
            (shortest / 5.).round().max(1.)
        };
        let round = |doc: &mut Document| doc.sketch_fillet_corners(e.id, &corners, radius);
        let result = match pose {
            Some(g) => self.doc.edit_on_part(e.id, Some(&g), round),
            None => round(&mut self.doc),
        };
        let arc = match result {
            Ok(arc) => arc,
            Err(reason) => return reason,
        };
        let sk = features::sketch(&self.doc, e.id).unwrap();
        let &(k, _) = sk.constraints.iter().find(|(_, c)| matches!(c, Constraint::Radius(id, _) if *id == arc))
            .expect("sketch_fillet creates a radius dimension");
        e.last_fillet = Some((k, radius));
        e.picked = vec![Pick::Label(k)];
        if corners.len() > 1 {
            return format!("{} corners rounded at {} mm. Change Value to resize them", corners.len(), show_number(radius));
        }
        format!("Corner rounded at {} mm. Change Value to resize it", show_number(radius))
    }
}
