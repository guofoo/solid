//! A point placed on a curve is tied to it (N-093): on a line, a centreline, an arc, a circle
//! or the sketch's own Horizontal or Vertical axis, as SolidWorks makes a point dropped on a
//! line coincident with it. The tie is shown before the click and made with the point.
use solid_engine::{Curve, SketchGeometry, P2};
use solid_model::{DrawRelation, Sketch, SketchDatum};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    Curve(u32),
    Axis(SketchDatum),
}

impl Tie {
    pub fn relation(self, corner: usize) -> DrawRelation {
        match self {
            Self::Curve(curve) => DrawRelation::PointOn(corner, curve),
            Self::Axis(axis) => DrawRelation::OnAxis(corner, axis),
        }
    }
}

/// Where a click lands on a curve, and the curves it is tied to there: the nearest, and a
/// second one that passes through the same place (where two lines cross).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnCurve {
    pub at: P2,
    pub ties: [Option<Tie>; 2],
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn length(v: P2) -> f64 {
    v[0].hypot(v[1])
}

#[derive(Clone, Copy)]
enum Locus {
    Line(P2, P2),
    Round { center: P2, radius: f64, arc: Option<(Curve, u32)> },
}

impl Locus {
    fn of(tie: Tie, curve: Option<Curve>, g: &SketchGeometry) -> Option<Self> {
        let at = |id| crate::dimensions::lookup(&g.points, id);
        Some(match (tie, curve) {
            (Tie::Axis(axis), _) => {
                let [a, b] = axis.line()?;
                Self::Line(a, b)
            }
            (Tie::Curve(_), Some(Curve::Line { a, b })) => Self::Line(at(a)?, at(b)?),
            (Tie::Curve(_), Some(Curve::Circle { center, radius })) => Self::Round { center: at(center)?, radius, arc: None },
            (Tie::Curve(id), Some(c @ Curve::Arc { center, start, .. })) => {
                let center = at(center)?;
                Self::Round { center, radius: length(sub(at(start)?, center)), arc: Some((c, id)) }
            }
            _ => return None,
        })
    }

    /// The nearest place on the curve: on a line extended, round a circle, or on an arc only
    /// within its sweep.
    fn foot(self, p: P2, g: &SketchGeometry) -> Option<P2> {
        match self {
            Self::Line(a, b) => {
                let v = sub(b, a);
                let n = v[0] * v[0] + v[1] * v[1];
                if n == 0. { return None; }
                let t = ((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / n;
                Some([a[0] + t * v[0], a[1] + t * v[1]])
            }
            Self::Round { center, radius, arc } => {
                let d = sub(p, center);
                let n = length(d);
                if n == 0. { return None; }
                let q = [center[0] + radius * d[0] / n, center[1] + radius * d[1] / n];
                match arc {
                    Some((c, _)) if crate::dimensions::curve_distance(g, c, q).is_none_or(|d| d > radius * 1e-9 + 1e-9) => None,
                    _ => Some(q),
                }
            }
        }
    }
}

/// The tie a click at `raw` would make, with `grid` the place the grid snap gives it and
/// `reach` the snap's radius in sketch millimetres. Datum curves are the sketch's axes and are
/// taken as whole lines; every other curve as drawn.
pub fn find(sk: &Sketch, g: &SketchGeometry, raw: P2, grid: P2, reach: f64) -> Option<OnCurve> {
    find_for(sk, g, raw, grid, reach, None)
}

/// As [`find`], for the point `moving` being dragged: the curves it ends or centres are not
/// offered.
pub fn find_for(sk: &Sketch, g: &SketchGeometry, raw: P2, grid: P2, reach: f64, moving: Option<u32>) -> Option<OnCurve> {
    let uses = |c: &Curve| moving.is_some_and(|p| c.ends().is_some_and(|(a, b)| a == p || b == p) || c.center() == Some(p));
    let mut candidates: Vec<(Tie, Option<Curve>, f64)> = g.curves.iter()
        .filter(|(id, c)| sk.datum_axis(*id).is_none() && !uses(c))
        .filter_map(|&(id, c)| Some((Tie::Curve(id), Some(c), crate::dimensions::curve_distance(g, c, raw)?)))
        .collect();
    // A sketch axis is drawn only as the grid's own line: a point goes on it where the grid
    // puts it there, and is never pulled onto it from a grid place beside it.
    if grid[1] == 0. { candidates.push((Tie::Axis(SketchDatum::HorizontalAxis), None, raw[1].abs())); }
    if grid[0] == 0. { candidates.push((Tie::Axis(SketchDatum::VerticalAxis), None, raw[0].abs())); }
    // The nearest wins; a curve drawn in the sketch wins a tie with an axis it lies on.
    let (tie, curve, distance) = candidates.iter().copied()
        .reduce(|best, next| if next.2 + reach * 1e-5 < best.2 { next } else { best })?;
    if distance > reach {
        return None;
    }
    let locus = Locus::of(tie, curve, g)?;
    let at = locus.foot(grid, g).filter(|p| length(sub(*p, raw)) <= reach)
        .or_else(|| locus.foot(raw, g))?;
    let close = 1e-9 * (1. + length(at));
    // A second curve through the same place (where two lines cross) is tied too; a sketch
    // axis only ever alone, so a centreline drawn along an axis is the one the point is on.
    let second = candidates.iter().filter(|(other, ..)| *other != tie && matches!(other, Tie::Curve(_))).find_map(|&(other, c, _)| {
        let on = Locus::of(other, c, g)?.foot(at, g)?;
        let within = match c { Some(c) => crate::dimensions::curve_distance(g, c, at)?, None => length(sub(on, at)) };
        (length(sub(on, at)) <= close && within <= close).then_some(other)
    });
    Some(OnCurve { at, ties: [Some(tie), second] })
}

/// The words for the status: "on Line 3", "on the centreline Line 1", "on the Horizontal axis".
pub fn words(sk: &Sketch, doc: &solid_model::Document, id: solid_model::ItemId, on: &OnCurve) -> String {
    let name = |tie: Tie| match tie {
        Tie::Axis(axis) => format!("the {}", axis.name()),
        Tie::Curve(curve) => {
            let name = doc.sketch_curve_name(id, curve).unwrap_or_else(|| "a curve".into());
            match crate::dimensions::lookup(&sk.curves, curve) {
                _ if sk.is_part_curve(curve) => format!("the part's {name}"),
                Some(Curve::Line { .. }) if sk.is_construction(curve) => format!("the centreline {name}"),
                Some(_) if sk.is_construction(curve) => format!("the construction {name}"),
                _ => name,
            }
        }
    };
    let names: Vec<_> = on.ties.iter().flatten().map(|&t| name(t)).collect();
    format!("on {}", names.join(" and "))
}

impl crate::State {
    /// The tie a dragged point would get where it is let go (N-093), with `raw` the pointer
    /// and `grid` the place the grid snap gives it.
    pub(crate) fn on_curve_for_drag(&self, raw: P2, grid: P2, reach: f64, snap: solid_viewport::Snap) -> Option<OnCurve> {
        if snap != solid_viewport::Snap::Grid { return None; }
        let e = self.editor.as_ref()?;
        let Some(crate::dimensions::Drag::Point(d)) = &e.drag else { return None };
        let sk = crate::features::sketch(&self.doc, e.id)?;
        let g = self.display_geometry(e.id)?;
        find_for(sk, &g, raw, grid, reach, Some(d.point))
    }

    /// Tie the point just let go to the curves it was dropped on, inside the drag's undo step.
    /// A tie the sketch already holds is left out; one that clashes is left out and said.
    pub(crate) fn tie_dropped_point(&mut self, point: u32, on: OnCurve) -> Option<String> {
        let id = self.editor.as_ref()?.id;
        let mut refused = None;
        for tie in on.ties.into_iter().flatten() {
            let curve = match tie {
                Tie::Curve(curve) => curve,
                Tie::Axis(axis) => match self.doc.sketch_datum(id, axis) { Ok(curve) => curve, Err(e) => { refused = Some(e); continue; } },
            };
            if let Err(reason) = self.doc.sketch_constrain(id, solid_engine::Constraint::PointOn(point, curve)) {
                if !reason.contains("redundant") { refused = Some(reason); }
            }
        }
        refused.map(|reason| format!("The point is not tied to the curve it was dropped on: {}", reason.trim_end_matches('.')))
    }

    /// The tie the active tool's next click would make at `raw` (the pointer on the plane),
    /// `grid` (where the grid snap puts it) within `reach`; none when the click does not place
    /// a point, lands on a point, or is placed free.
    pub(crate) fn on_curve_at(&self, raw: P2, grid: P2, reach: f64, snap: solid_viewport::Snap) -> Option<OnCurve> {
        if snap != solid_viewport::Snap::Grid { return None; }
        let e = self.editor.as_ref()?;
        if !e.drawing.next_click_places_point() { return None; }
        let sk = crate::features::sketch(&self.doc, e.id)?;
        let g = self.display_geometry(e.id)?;
        find(sk, &g, raw, grid, reach)
    }
}

#[cfg(test)]
mod tests;
