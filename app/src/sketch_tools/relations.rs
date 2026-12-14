#[path = "trade_component.rs"]
mod trade_component;

#[path = "closework.rs"]
pub(crate) mod closework;

use super::*;
use solid_model::{Document, DrawRelation, ItemId, LooseCurve, SketchPoint};

#[derive(Default, Clone, Copy)]
pub struct Placement {
    pub point: Option<u32>,
    pub free: bool,
}

/// The curves a click landed on (N-093), tied to the new point in the same step.
pub type Ties = Vec<super::on_curve::Tie>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// The one rule for a segment drawn square (sketch9): from `a` towards `b`, within two degrees
/// of the sketch's horizontal or vertical, or within `reach` (in the sketch's millimetres) of the
/// axis through `a`, whichever is wider. A clicked segment has no reach (its end is where it was
/// clicked); a typed one has the Line tool's snap reach for the pointer that shows its direction
/// (`Drawing::next_line`). Within the reach of both axes, the pointer is too near the start to
/// tell an axis from a slope by the reach, and only the two degrees count.
pub fn square_within(a: P2, b: P2, reach: f64) -> Option<Axis> {
    let (dx, dy) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs());
    let angle = dy.atan2(dx).to_degrees();
    if dx > dy && (angle <= 2. || (dy <= reach && dx > reach)) {
        Some(Axis::Horizontal)
    } else if dy > dx && (angle >= 88. || (dx <= reach && dy > reach)) {
        Some(Axis::Vertical)
    } else {
        None
    }
}

/// A clicked segment's rule: [`square_within`] with no reach.
pub fn square(a: P2, b: P2) -> Option<Axis> {
    square_within(a, b, 0.)
}

fn relation(i: usize, axis: Axis) -> DrawRelation {
    match axis {
        Axis::Horizontal => DrawRelation::Horizontal(i),
        Axis::Vertical => DrawRelation::Vertical(i),
    }
}

fn direction(i: usize, a: P2, b: P2) -> Option<DrawRelation> {
    square(a, b).map(|axis| relation(i, axis))
}

/// A chain, whose directions are asked of the sketch before they are added (rule 2).
struct Chain {
    /// Typed angles skip the automatic direction trials. A joined side has its own trials.
    typed: Vec<usize>,
    /// The corner each segment ends at, by segment: the next corner, or the first for the side
    /// that closes the chain.
    far_corners: Vec<usize>,
    /// In drawing order, including the return to the start for a closed chain.
    corners: Vec<P2>,
}

/// What a close said of its closing side's direction beside the relations made (N-157, ruling 1).
#[derive(Clone, Copy, Debug, PartialEq)]
enum CloseNote {
    /// The direction was kept and this typed length left out: segment `side`'s, `length` mm.
    Traded { side: usize, length: f64 },
    /// The direction was left out, the closing side already held, and the length was kept.
    Held,
    /// Squaring would have moved a point visibly or cost a length (N-182, N-191).
    NotSquared { start: P2, last: P2, axis: Axis },
}

impl CloseNote {
    /// The receipt's sentence; for `Held`, what is known to hold the closing side (N-164, 2):
    /// the lengths and directions where the chain has nothing else; its last corner's tie to a
    /// curve or an axis where it has one; else only that it is held.
    /// `line` names a segment of the outline as added ("Line 3").
    fn words(self, plan: &Relations, doc: &Document, id: ItemId, line: impl Fn(usize) -> Option<String>) -> String {
        if let CloseNote::NotSquared { start, last, axis } = self {
            return unsquared_receipt(start, last, axis);
        }
        if self == CloseNote::Held {
            let only_sizes = plan.inferred.iter().all(|r| matches!(r,
                DrawRelation::Horizontal(_) | DrawRelation::Vertical(_) | DrawRelation::Length(..) | DrawRelation::Origin(_)));
            if only_sizes { return "The closing side follows from the lengths".into(); }
            let corner = plan.chain.as_ref().and_then(|c| c.far_corners.len().checked_sub(1));
            let tie = corner.and_then(|c| plan.inferred.iter().find_map(|r| match *r {
                DrawRelation::PointOn(k, curve) if k == c => doc.sketch_curve_name(id, curve),
                DrawRelation::OnAxis(k, axis) if k == c => Some(match axis {
                    solid_model::SketchDatum::HorizontalAxis => "the Horizontal axis".to_owned(),
                    solid_model::SketchDatum::VerticalAxis => "the Vertical axis".to_owned(),
                    _ => return None,
                }),
                _ => None,
            }));
            return match tie {
                Some(name) => format!("The closing side is already held, its last corner tied to {name}, and was given no direction"),
                None => "The closing side is already held, and was given no direction".into(),
            };
        }
        let CloseNote::Traded { side, length } = self else { unreachable!() };
        let name = line(side).unwrap_or_else(|| format!("side {}", side + 1));
        // The value as typed, every digit (N-169, 3: "20.00001 mm").
        format!("The length of {name}, {} mm, follows from the close and was not added", crate::fields::full_number(length))
    }
}

/// Ruling 1b's place for the last corner `last` of a close along `axis` to `start`, the side
/// before it running from `from` (square along `before_axis`, or slanted): where the closing
/// side's axis through `start` meets the axis of the side before through `from`, or its own
/// line. None where the side before is parallel to the closing axis, which it never meets: the
/// first check keeps a square side from a place off its own line, the second guards the
/// division by its run across the axis. The bound and the kept direction in [`moved_alone`]
/// refuse such a move as well (review Z found no chain that only these catch).
fn squared_last(start: P2, from: P2, last: P2, axis: Axis, before_axis: Option<Axis>) -> Option<P2> {
    let (a, b) = match axis { Axis::Horizontal => (1, 0), Axis::Vertical => (0, 1) };
    if before_axis == Some(axis) { return None; }
    if before_axis.is_some() {
        let mut p = [0.; 2];
        p[a] = start[a];
        p[b] = from[b];
        return Some(p);
    }
    let d = [last[0] - from[0], last[1] - from[1]];
    if d[a].abs() < 1e-9 { return None; }
    let t = (start[a] - from[a]) / d[a];
    let mut p = [from[0] + t * d[0], from[1] + t * d[1]];
    p[a] = start[a];
    Some(p)
}

/// What a close inside the squaring band does with its closing side (N-168, 1; N-172, 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CloseSquare {
    /// Square already: the last corner on the closing axis through the first corner to the
    /// model's smallest length; or (N-177, c; N-181, 2) its distance from that axis reads as
    /// nothing at the digits the words use, it is tied to nothing, the chain is typed in full,
    /// and the one freedom the close leaves, the length that ruling 1 gives way ([`gives_way`]),
    /// is predicted to take up the hair by a move that reads as nothing. The commit checks
    /// the solved positions before keeping the direction (N-182).
    Already,
    /// The last corner moves alone to this place, however little, and the closing side is
    /// squared: the solver has nothing to move. Said where the move reads as more than nothing.
    Moves(P2),
    /// Not squared: no corner moves and the closing side gets no direction; [`unsquared_words`]
    /// say how far off it is, in degrees, millimetres, or "less than 0.001 mm" (N-177, d).
    Not,
}

/// The side before the last corner, as a close sees it.
pub(crate) struct SideBefore {
    /// Where it starts.
    pub from: P2,
    /// A line (not an arc).
    pub line: bool,
    /// Its typed length, as the Length dimension holds it; none for a click.
    pub length: Option<f64>,
    /// The direction it was given, if square.
    pub axis: Option<Axis>,
    /// Its direction is held: squared, or a typed angle (N-177, b).
    pub held: bool,
}

/// The one answer for a close whose closing side, from `last` to `start`, lies within the
/// squaring band of `axis`, for the cue, the click and Return, in every tool that closes a chain
/// on its first corner (N-168, N-169, N-177, N-182). The cue predicts without solving.
/// With d the last corner's distance from the closing axis through the first corner,
/// an exact close needs no move. Otherwise, in order:
/// (b) the last corner moved alone onto the closing axis, to a place found without a solve, no
/// further than a click squared at the band's edge would move it (the closing side's length times
/// tan 2 degrees), always: along the side before it, a line whose length was not typed (not
/// parallel to the axis; it keeps its direction and a length); or, only where d reads as
/// nothing, swung about the corner before it where the side before is a line with a typed length
/// and no held direction (the typed length kept, the pointer's direction giving way); the last
/// corner tied to nothing in both;
/// (a) d within the model's smallest length: try the direction as drawn;
/// (c) square already where the last corner is tied to nothing, the chain is typed in full
/// (every side before the closing one has its typed length and a held direction) and the
/// length that gives way at the close ([`gives_way`]) takes up the hair by what reads as
/// nothing: `lever` is that side's length over its run across the closing axis, given only
/// where the chain is typed in full and a length gives way, and the corners after the hair
/// move by d times it at most (N-181, 2);
/// (d) otherwise not squared. No answer here reads an angle: an angle that reads as nothing on a
/// long side is a distance that does not. The words come from one rounding,
/// [`crate::fields::show_number`].
pub(crate) fn close_square(start: P2, last: P2, axis: Axis, tied: bool, before: Option<SideBefore>, lever: Option<f64>) -> CloseSquare {
    let a = match axis { Axis::Horizontal => 1, Axis::Vertical => 0 };
    let d = (last[a] - start[a]).abs();
    if d == 0. { return CloseSquare::Already; }
    // Replay AK-3 with the old cue to exercise the commit independently of the move.
    #[cfg(test)]
    if OLD_CLOSE_ORDER.get() && d <= solid_engine::SMALLEST_LENGTH { return CloseSquare::Already; }
    if let Some(moved) = before.and_then(|before| moved_alone(start, last, axis, tied, before)) {
        return CloseSquare::Moves(moved);
    }
    if d <= solid_engine::SMALLEST_LENGTH { return CloseSquare::Already; }
    if reads_as_nothing(d) && !tied && lever.is_some_and(|k| reads_as_nothing(d * k)) {
        return CloseSquare::Already;
    }
    CloseSquare::Not
}

/// Where the last corner goes if it can be moved alone (N-168, 1; N-177, b), else none.
fn moved_alone(start: P2, last: P2, axis: Axis, tied: bool, before: SideBefore) -> Option<P2> {
    if tied || !before.line { return None; }
    let moved = match before.length {
        None => {
            let moved = squared_last(start, before.from, last, axis, before.axis)?;
            // Along the side, not past its start: it keeps its direction and a length.
            let (d, e) = ([last[0] - before.from[0], last[1] - before.from[1]], [moved[0] - before.from[0], moved[1] - before.from[1]]);
            if d[0] * e[0] + d[1] * e[1] <= 0. || e[0].hypot(e[1]) <= solid_engine::SMALLEST_LENGTH { return None; }
            moved
        }
        Some(length) => swung_last(start, last, axis, &before, length)?,
    };
    let bound = distance(last, start) * 2f64.to_radians().tan();
    (distance(last, moved) <= bound * (1. + 1e-12)).then_some(moved)
}

/// N-177 (b)'s second arm: where the closing axis through `start` meets the circle of the typed
/// `length` about the corner before, the nearer of the two meetings to `last`; only where the
/// last corner's distance from that axis reads as nothing and the side before holds no
/// direction. None where the circle does not reach the axis.
fn swung_last(start: P2, last: P2, axis: Axis, before: &SideBefore, length: f64) -> Option<P2> {
    let (a, b) = match axis { Axis::Horizontal => (1, 0), Axis::Vertical => (0, 1) };
    if before.held || !reads_as_nothing((last[a] - start[a]).abs()) { return None; }
    let across = start[a] - before.from[a];
    if across.abs() > length { return None; }
    let along = (length * length - across * across).sqrt();
    let mut moved = [0.; 2];
    moved[a] = start[a];
    moved[b] = [before.from[b] + along, before.from[b] - along].into_iter()
        .min_by(|x, y| (x - last[b]).abs().total_cmp(&(y - last[b]).abs()))?;
    (distance(moved, start) > solid_engine::SMALLEST_LENGTH).then_some(moved)
}

/// Ruling 1's pick (N-157; N-168, 3; N-181, 1): of a chain's sides before the closing one, each
/// its typed length (none for a click or an arc) and its run, the one whose length gives way to
/// the closing side's direction along `axis`, if any. A typed length can give way only where its
/// side runs back across the closing axis by at least as much as it runs along it: the others
/// (a wall that leans by a few degrees, a side along the axis) are left out. The first of those
/// that remain says which way is forward; of those that run back against it, the longest, the
/// later of two equal. The short ones are a thickness or a step; the long one is the sum the
/// designer did not choose. The one function for the cue and the commit: both read it from the
/// chain's own record.
pub(crate) fn gives_way(sides: &[(Option<f64>, P2)], axis: Axis) -> Option<usize> {
    let (across, along) = match axis { Axis::Horizontal => (1, 0), Axis::Vertical => (0, 1) };
    // At least as much: a side at 45 degrees to the axis is kept, whatever its last bit.
    let crossing: Vec<(usize, f64, f64)> = sides.iter().enumerate().filter_map(|(j, &(length, run))| {
        let length = length?;
        (run[across] != 0. && run[across].abs() >= run[along].abs() * (1. - 1e-9)).then_some((j, length, run[across]))
    }).collect();
    let forward = crossing.first()?.2.signum();
    crossing.into_iter().filter(|t| t.2 * forward < 0.)
        .max_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0))).map(|t| t.0)
}

#[cfg(test)]
thread_local! {
    static OLD_CLOSE_ORDER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Tests only: each pick asked, by the cue ("cue") and by the commit's trade ("trade"), so
    /// that a test holds the two to one answer.
    pub(crate) static PICKS: std::cell::RefCell<Vec<(&'static str, Option<usize>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether a difference reads as nothing at the digits the cue and the receipt say it in.
pub(crate) fn reads_as_nothing(v: f64) -> bool {
    crate::fields::show_number(v) == "0"
}

/// "1 degree", "1.432 degrees": an angle as the words say it.
pub(crate) fn degrees_words(v: f64) -> String {
    let shown = crate::fields::show_number(v);
    let unit = if shown == "1" || shown == "-1" { "degree" } else { "degrees" };
    format!("{shown} {unit}")
}

/// How far the closing side from `last` to `start` lies off `axis`, in degrees.
pub(crate) fn degrees_off(start: P2, last: P2, axis: Axis) -> f64 {
    let (dx, dy) = ((start[0] - last[0]).abs(), (start[1] - last[1]).abs());
    match axis { Axis::Horizontal => dy.atan2(dx), Axis::Vertical => dx.atan2(dy) }.to_degrees()
}

/// Where the words of a close left unsquared are said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Said {
    /// The cue, after "Segment 40.012 mm": " at -91.432 degrees", or ", 0.008 mm off vertical".
    Cue,
    /// Return's receipt, after "The closing side is ": "0.006 degrees off vertical", or "0.008
    /// mm off vertical".
    Receipt,
}

/// The one function for the words of a close left unsquared, from `last` to `start` inside
/// the band of `axis` (N-172, 2; N-177, d): they never read as nothing and never read as the
/// axis. The receipt says the angle off the axis where it reads as more than nothing, otherwise
/// the last corner's distance from the axis where that does, otherwise "less than 0.001 mm off
/// vertical". The cue says the side's own angle, as every segment's cue does, except where that
/// angle reads as an axis's (0, 90, -90, 180, -180): there the distance, or "less than".
pub(crate) fn unsquared_words(start: P2, last: P2, axis: Axis, said: Said) -> String {
    let a = match axis { Axis::Horizontal => 1, Axis::Vertical => 0 };
    let name = match axis { Axis::Horizontal => "horizontal", Axis::Vertical => "vertical" };
    let across = (last[a] - start[a]).abs();
    // A difference that reads as nothing both ways is said as less than the last digit (N-177, d).
    let by_distance = if reads_as_nothing(across) { format!("less than 0.001 mm off {name}") }
        else { format!("{} mm off {name}", crate::fields::show_number(across)) };
    match said {
        Said::Cue => {
            let angle = (start[1] - last[1]).atan2(start[0] - last[0]).to_degrees();
            if ["0", "90", "-90", "180", "-180"].contains(&crate::fields::show_number(angle).as_str()) {
                format!(", {by_distance}")
            } else {
                format!(" at {}", degrees_words(angle))
            }
        }
        Said::Receipt => {
            let off = degrees_off(start, last, axis);
            if reads_as_nothing(off) { by_distance } else { format!("{} off {name}", degrees_words(off)) }
        }
    }
}

/// The same sentence for Return and for a trial that overrules a closing cue.
fn unsquared_receipt(start: P2, last: P2, axis: Axis) -> String {
    format!("The closing side is {} and was not squared", unsquared_words(start, last, axis, Said::Receipt))
}

/// What a close by Return did that no cue at the pointer said (N-164, N-168).
enum CloseMade {
    /// The last corner moved from, to; the closing side squared along the axis.
    Moved {
        from: P2, to: P2, axis: Axis,
        squared: Effect,
        /// A typed side swings only in trials that hold this direction (N-191).
        swing: Option<DrawRelation>,
    },
    /// The closing side, from the last corner to the first, lies off the axis and was not
    /// squared.
    NotSquared { start: P2, last: P2, axis: Axis },
}

impl CloseMade {
    fn words(&self) -> String {
        let n = crate::fields::show_number;
        let name = |axis| match axis { Axis::Horizontal => "horizontal", Axis::Vertical => "vertical" };
        match *self {
            // A move that reads as nothing is made and not said (N-169, 3).
            CloseMade::Moved { from, to, .. } if reads_as_nothing(distance(from, to)) => String::new(),
            CloseMade::Moved { from, to, axis, .. } => format!(". The last corner moved {} mm to ({}, {}) so that the closing side is {}",
                n(distance(from, to)), n(to[0]), n(to[1]), name(axis)),
            CloseMade::NotSquared { start, last, axis } => format!(". {}", unsquared_receipt(start, last, axis)),
        }
    }
}

/// Whether a segment as its cue showed it holds its direction: squared, or a typed angle.
fn held(line: super::next::NextLine) -> bool {
    line.axis.is_some() || line.angle.is_some()
}

/// The corner tied to a point, the origin, a curve, an axis or a fix.
fn tied_corner(r: &DrawRelation) -> Option<usize> {
    match *r {
        DrawRelation::Fix(k) | DrawRelation::Coincident(k, _) | DrawRelation::Origin(k)
        | DrawRelation::PointOn(k, _) | DrawRelation::OnAxis(k, _) | DrawRelation::Shared(k, _) => Some(k),
        _ => None,
    }
}

impl Chain {
    /// The inferred direction of a side back to the first corner.
    fn closing_axis(&self, r: DrawRelation) -> Option<Axis> {
        match r {
            DrawRelation::Horizontal(i) if self.far_corners[i] == 0 => Some(Axis::Horizontal),
            DrawRelation::Vertical(i) if self.far_corners[i] == 0 => Some(Axis::Vertical),
            _ => None,
        }
    }

    /// Both path inserts append the sides in drawing order, before any new datum axes.
    /// Finding outlines may reverse a curve. Compare its own ends either way, including
    /// shared points, and check every pre-existing point by id, even off the chain.
    fn stayed(&self, before: &solid_model::Sketch, solved: &solid_model::Sketch) -> bool {
        let at: std::collections::HashMap<_, _> = solved.points.iter().copied().collect();
        let same = |id, p| at.get(&id).is_some_and(|&q| p == q || reads_as_nothing(distance(p, q)));
        before.points.iter().all(|&(id, p)| same(id, p))
            && self.corners.windows(2).enumerate().all(|(i, pair)| {
                let Some((a, b)) = solved.curves.get(before.curves.len() + i).and_then(|(_, c)| c.ends()) else { return false };
                (same(a, pair[0]) && same(b, pair[1])) || (same(a, pair[1]) && same(b, pair[0]))
            })
    }

    /// Check the solved trade, with the proposed length absent. An untied
    /// chain has both translations, so if those exhaust the freedoms no
    /// side can change length. A fully constrained sketch needs no probe either.
    ///
    /// Drag one point at a time. Points moving as one can cancel out
    /// when given different steps together. Even if the ends look fixed,
    /// dragging a neighbour can change the length at second order.
    fn length_follows(&self, sketch: &solid_model::Sketch, state: &solid_engine::Solved,
        selected: &[DrawRelation], first: usize, side: usize,
    ) -> bool {
        if state.freedom == 0 { return true; }
        let untied = !selected.iter().any(|r| tied_corner(r).is_some());
        if untied && state.freedom == 2 { return true; }

        // The same range checked by stayed, in drawing order.
        let sides = &sketch.curves[first..first + self.far_corners.len()];
        let Some((a, b)) = sides[side].1.ends() else { return false };
        let mut g = sketch.geometry();
        sketch.hold_part(&mut g);
        let Some(i) = g.points.iter().position(|p| p.0 == a) else { return false };
        let Some(j) = g.points.iter().position(|p| p.0 == b) else { return false };
        // A true trade can take up a rounding difference. Its reference
        // is the accepted span in the trial, before any free motion.
        let length = distance(g.points[i].1, g.points[j].1);
        // A perpendicular slide d at contact changes length L by about
        // d²/(2L). Give that change room to clear the solver's tolerance.
        let tolerance = solid_engine::SMALLEST_LENGTH;
        let step = 16. * (2. * length * tolerance).sqrt();
        // N-213. Check every free point connected to the chain, or
        // keep the typed length if the whole check exceeds the budget.
        const BUDGET: usize = 64;
        const AXES: usize = 2;
        let connected = trade_component::points(&g, sides);
        let free: std::collections::HashSet<_> = state.free_points.iter().copied()
            .filter(|p| connected.contains(p)).collect();
        if free.len() > BUDGET / AXES { return false; }
        for &(point, [x, y]) in &g.points {
            if !free.contains(&point) { continue; }
            let targets: [P2; AXES] = [[x + step, y], [x, y + step]];
            for to in targets {
                #[cfg(test)]
                PROBES.with(|c| c.set(c.get() + 1));
                let Ok(points) = g.probe_points((point, to)) else { return false };
                if (distance(points[i].1, points[j].1) - length).abs() > tolerance { return false; }
            }
        }
        true
    }

    /// Whether segment `i` brings nothing but its join to the one before, its length and its
    /// direction (N-145): its far end is a new point tied to nothing (no point, origin, curve,
    /// axis or part edge it lands on, and not the chain's own first corner), and the tool infers
    /// nothing else of the segment. What the Line tool infers of a segment beside its join, its
    /// Length and its Horizontal or Vertical: a Tangent at either joint, a typed angle (Heading,
    /// or CornerAngle with the segment before or after). Its far end's two freedoms are then
    /// taken by its length (or left free) and its direction only, so the direction cannot be
    /// redundant: it is kept without a trial.
    fn brings_only_its_direction(&self, i: usize, inferred: &[DrawRelation]) -> bool {
        let Some(&end) = self.far_corners.get(i) else { return false };
        if end == 0 { return false; }
        !inferred.iter().any(|r| match *r {
            DrawRelation::Fix(k) | DrawRelation::Coincident(k, _) | DrawRelation::Origin(k)
            | DrawRelation::PointOn(k, _) | DrawRelation::OnAxis(k, _) | DrawRelation::Shared(k, _) => k == end,
            DrawRelation::Tangent(a, b) | DrawRelation::CornerAngle(a, b) => a == i || b == i,
            DrawRelation::TangentArc(k) => k == i || k == i + 1,
            DrawRelation::Heading(k, _) => k == i,
            DrawRelation::Horizontal(_) | DrawRelation::Vertical(_) | DrawRelation::Length(..) | DrawRelation::Diameter(..) => false,
        })
    }
}

#[cfg(test)]
thread_local! {
    /// Drag queries, including those that take the Cartesian shortcut.
    pub(crate) static PROBES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Tests only: every direction of a chain is tried, as before N-144's second rule, so that
    /// the tables can be run both ways and compared.
    pub(crate) static TRY_EVERY_DIRECTION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Tests only: the inspections of a copy of the document the trial has asked.
    pub(crate) static INSPECTIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn try_every_direction() -> bool {
    TRY_EVERY_DIRECTION.with(|c| c.get())
}

#[cfg(not(test))]
fn try_every_direction() -> bool {
    false
}

#[cfg(test)]
thread_local! {
    /// Test switch: the edit solves its relations again instead of taking the trial that solved
    /// them (N-156), to show both give the same bytes and to count what taking one saves.
    pub(crate) static SOLVE_AGAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The closes that took a trial's copy as the edit.
    pub(crate) static TAKEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The whole edits a chain's commit solved: each trial's, and the edit's own when it did not
    /// take a trial's (the check above, made again in tests only, is not counted).
    pub(crate) static EDITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// A test that counts the solver's work leaves out the check above (it compares the bytes
    /// itself).
    /// The most trial copies held at once in a close.
    pub(crate) static HELD: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(crate) static COUNTING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(test)]
fn take_a_trial() -> bool {
    !SOLVE_AGAIN.with(std::cell::Cell::get)
}
#[cfg(not(test))]
fn take_a_trial() -> bool {
    true
}

fn rectangle_corners(outline: &Outline) -> [P2; 4] {
    let [[l, b], [r, t]] = outline.bounds();
    [[l, b], [r, b], [r, t], [l, t]]
}

fn rectangle_path(outline: &Outline) -> Outline {
    let [start, b, c, d] = rectangle_corners(outline);
    Outline::Path { start, segments: [b, c, d].map(|to| Segment::Line { to }).to_vec() }
}

struct SegmentDirections {
    start: P2,
    end: P2,
    curved: bool,
    free: bool,
}

impl SegmentDirections {
    fn tangent_to(&self, next: &Self) -> bool {
        if self.free || next.free || self.curved == next.curved {
            return false;
        }
        let (u, v) = (self.end, next.start);
        let turn = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        turn.abs().to_degrees() <= 5.
    }
}

/// Counts on the solved copy, including what the model actually kept.
#[derive(Clone, Copy)]
struct Trial {
    freedom: usize,
    ties: usize,
}

#[derive(Default)]
struct Relations {
    inferred: Vec<DrawRelation>,
    corners: Vec<(P2, usize)>,
    rectangle: bool,
    slot: bool,
    chain: Option<Chain>,
    close: Option<CloseNote>,
    // In drawing order, length then direction. Decide these after making the joints.
    join_sizes: Vec<(DrawRelation, Option<DrawRelation>)>,
}

impl Relations {
    /// A typed join may already have both ends held. The drawing solver can silently
    /// discard an implied length, or keep an implied angle. Ask what each size actually
    /// removes from the solved sketch, keeping earlier sizes when only one is needed.
    fn choose_sizes(&mut self, swing: Option<P2>,
        trial: impl Fn(&Relations, &[DrawRelation]) -> Option<Trial>,
        holds: impl Fn(&Chain, &[DrawRelation], Option<usize>) -> bool,
    ) -> Option<String> {
        self.add_only_what_holds(swing, &trial, &holds);
        if self.join_sizes.is_empty() { return Some(String::new()); }
        let chain = self.chain.as_mut()?;
        if let (Some(original), Some(CloseNote::NotSquared { .. })) = (swing, self.close) {
            // The fallback undid the swing. Check subsequent sizes against that corner.
            let last = chain.corners.len() - 2;
            chain.corners[last] = original;
        }
        let mut left = trial(self, &[])?.freedom;
        let chain = self.chain.as_ref()?;
        if !holds(chain, &self.inferred, None) { return None; }
        let mut note = String::new();
        for (length, direction) in std::mem::take(&mut self.join_sizes) {
            let mut implied = Vec::new();
            let mut refused = Vec::new();
            for size in std::iter::once(length).chain(direction) {
                let name = match size {
                    DrawRelation::Length(..) => "length",
                    DrawRelation::Horizontal(_) => "horizontal direction",
                    DrawRelation::Vertical(_) => "vertical direction",
                    _ => "angle",
                };
                let n = self.inferred.len();
                self.inferred.push(size);
                // A rejected size says nothing about the joint or the next size.
                let solved = trial(self, &self.inferred[..n]);
                // The trade was proved before the joined sizes (N-219). They can only
                // restrict that motion. Check each new pose, including the final one,
                // without charging a second set of drags to the trade.
                if solved.is_some_and(|t| t.freedom >= left) {
                    self.inferred.pop();
                    implied.push(name);
                } else if let Some(t) = solved.filter(|_| holds(chain, &self.inferred, None)) {
                    left = t.freedom;
                } else {
                    self.inferred.pop();
                    refused.push(name);
                }
            }
            match implied.as_slice() {
                [one] => note.push_str(&format!(". The {one} follows from the join and was not added")),
                [a, b] => note.push_str(&format!(". The {a} and {b} follow from the join and were not added")),
                _ => {}
            }
            match refused.as_slice() {
                [one] => note.push_str(&format!(". The {one} could not be held with the join and was not added")),
                [a, b] => note.push_str(&format!(". The {a} and {b} could not be held with the join and were not added")),
                _ => {}
            }
        }
        Some(note)
    }

    /// Rule 2 of sketch9: a Horizontal or Vertical a chain would get by itself is added only if
    /// the sketch has one freedom fewer with it, so a chain is never given a direction it already
    /// holds or one that conflicts. `trial_of` is made on a copy of the document: the freedom
    /// left with these relations and the points' ties to curves and axes kept, or none if they
    /// are refused. A direction for which the document leaves out a tie it implies (a line drawn
    /// on an axis) holds what that tie held, and is kept, as before. The chain is asked once
    /// with none of the directions it tries and once more for each, in the order drawn (the
    /// closing side last): k + 1 inspections for k directions tried. A direction typed as an
    /// angle is kept, not asked; so is the direction of a segment that brings nothing but its
    /// join, its length and its direction (N-145, `Chain::brings_only_its_direction`), which
    /// cannot be redundant. A chain typed by lengths alone tries only its closing side: at most
    /// two inspections, whatever its length. If the trial with none is refused, nothing is left
    /// out here: the document's own answer and the fallback that keeps the snapped joints stand.
    ///
    /// At the close a direction outranks a typed length (N-157, ruling 1): when the closing side's
    /// direction is left out, except in a swing, try it once more with the typed length
    /// chosen by gives_way left out. The trade must preserve freedom and ties (N-191).
    /// The receipt says which length,
    /// or that the closing side follows from the lengths. `trial_of` is also given the relations
    /// accepted so far, whose copy the edit may yet take (the others need not be kept).
    /// The last trial to hold the closing direction must also leave the sketch and the
    /// chain where they were drawn (N-182), whether or not a length gave way.
    fn add_only_what_holds(&mut self, swing: Option<P2>,
        trial_of: impl Fn(&Relations, &[DrawRelation]) -> Option<Trial>,
        holds: impl Fn(&Chain, &[DrawRelation], Option<usize>) -> bool,
    ) {
        let Some(chain) = &self.chain else { return };
        let every = try_every_direction();
        let asked: Vec<usize> = (0..self.inferred.len()).filter(|&k| match self.inferred[k] {
            DrawRelation::Horizontal(i) | DrawRelation::Vertical(i) =>
                !chain.typed.contains(&i) && (every || !chain.brings_only_its_direction(i, &self.inferred)),
            _ => false,
        }).collect();
        let trial_of = |trial: &Relations, kept: &Relations| {
            #[cfg(test)]
            INSPECTIONS.with(|c| c.set(c.get() + 1));
            trial_of(trial, &kept.inferred)
        };
        if asked.is_empty() { return; }
        // Each trial holds its relations in the order the edit would store them, so the trial
        // that holds what the edit keeps is that edit, and the edit takes it (N-156).
        let mut chosen: Vec<bool> = (0..self.inferred.len()).map(|k| !asked.contains(&k)).collect();
        let with = |chosen: &[bool]| Relations {
            rectangle: self.rectangle, slot: self.slot,
            inferred: (0..self.inferred.len()).filter(|&k| chosen[k]).map(|k| self.inferred[k]).collect(),
            ..Relations::default()
        };
        let Some(mut left) = trial_of(&with(&chosen), &Relations::default()) else { return };
        let mut closing = None;
        for &k in &asked {
            let kept = with(&chosen);
            chosen[k] = true;
            let trial = trial_of(&with(&chosen), &kept);
            if let Some(axis) = chain.closing_axis(self.inferred[k]) { closing = Some((k, axis, trial)); }
            match trial {
                Some(t) if t.freedom + 1 == left.freedom || (t.freedom == left.freedom && t.ties + 1 == left.ties) => left = t,
                _ => chosen[k] = false,
            }
        }
        if let Some((closing, axis, both)) = closing {
            let mut traded = None;
            // A swing can give up only the pointer's direction. If the
            // trial fails, keep the lengths and the original corner.
            let mut refuse = !chosen[closing] && swing.is_some();
            if !chosen[closing] && !refuse {
                self.close = Some(CloseNote::Held);
                if let Some(length) = self.trade(&chosen, axis) {
                    let kept = with(&chosen);
                    let mut swap = chosen.clone();
                    swap[closing] = true;
                    swap[length] = false;
                    let trade = trial_of(&with(&swap), &kept);
                    if let Some(t) = trade.filter(|t| t.freedom == left.freedom && t.ties == left.ties) {
                        // The count can rule a trade out. At a singular pose
                        // equality alone cannot rule it in (N-191).
                        refuse = both.is_some_and(|held| t.freedom > held.freedom);
                        if !refuse {
                            chosen = swap;
                            let DrawRelation::Length(side, mm) = self.inferred[length] else { unreachable!() };
                            self.close = Some(CloseNote::Traded { side, length: mm });
                            traded = Some((length, side));
                        }
                    }
                }
            }
            // On refusal, take the previous trial without the closing
            // direction. It still has every typed length.
            let omitted = traded.map(|(_, side)| side);
            if refuse || (chosen[closing] && !holds(chain, &with(&chosen).inferred, omitted)) {
                chosen[closing] = false;
                if let Some((length, _)) = traded { chosen[length] = true; }
                let last = swing.unwrap_or(chain.corners[chain.corners.len() - 2]);
                self.close = Some(CloseNote::NotSquared { start: chain.corners[0], last, axis });
            }
        }
        let mut k = 0;
        self.inferred.retain(|_| { k += 1; chosen[k - 1] });
    }

    /// The typed length that could give way to the closing direction, by the cue's
    /// own pick (N-168, 3; N-181, 1).
    fn trade(&self, chosen: &[bool], axis: Axis) -> Option<usize> {
        let chain = self.chain.as_ref()?;
        let c = chain.far_corners.len() - 1;
        // Each side's typed length as the edit holds it (its index in `inferred`), and its run.
        let lengths: Vec<Option<(usize, f64)>> = (0..c).map(|j| {
            (0..self.inferred.len()).filter(|&k| chosen[k]).find_map(|k| match self.inferred[k] {
                DrawRelation::Length(i, mm) if i == j => Some((k, mm)),
                _ => None,
            })
        }).collect();
        let sides: Vec<_> = chain.corners.windows(2).zip(&lengths).map(|(p, length)| {
            (length.map(|t| t.1), [p[1][0] - p[0][0], p[1][1] - p[0][1]])
        }).collect();
        let pick = gives_way(&sides, axis);
        #[cfg(test)]
        PICKS.with(|p| p.borrow_mut().push(("trade", pick)));
        pick.and_then(|j| lengths[j]).map(|t| t.0)
    }

    fn snap(&mut self, i: usize, click: Option<&(P2, Placement)>, on: Ties) {
        let Some(&(p, placement)) = click else { return };
        self.corners.push((p,i));
        if p == [0., 0.] && !placement.free && !self.inferred.contains(&DrawRelation::Origin(i)) {
            self.inferred.push(DrawRelation::Origin(i));
        }
        if let Some(id) = placement.point.filter(|_| !placement.free) {
            let relation = DrawRelation::Coincident(i, id);
            if !self.inferred.contains(&relation) {
                self.inferred.push(relation);
            }
        }
        if placement.point.is_none() && !placement.free {
            for relation in on.into_iter().filter_map(|tie| tie.relation(i)) {
                if !self.inferred.contains(&relation) {
                    self.inferred.push(relation);
                }
            }
        }
    }

    fn summary(&self) -> String {
        Self::words(self.counts())
    }

    /// The summary of what the sketch was given: a direction or a tangency that the sketch
    /// already held is left out by the document (N-093), and is not said either.
    fn summary_of_made(&self, before: &[(u32, solid_engine::Constraint)], after: &[(u32, solid_engine::Constraint)]) -> String {
        use solid_engine::Constraint as C;
        let mut counts = self.counts();
        let new = after.iter().filter(|(id, _)| !before.iter().any(|(old, _)| old == id));
        let mut made = [0; 10];
        for (_, c) in new {
            match c {
                C::Horizontal(_) => made[0] += 1, C::Vertical(_) => made[1] += 1, C::Tangent(..) | C::TangentAt(..) => made[3] += 1,
                C::PointOn(..) => made[2] += 1, C::Length(..) => made[6] += 1, C::Angle(..) => made[7] += 1,
                C::Diameter(..) => made[9] += 1, _ => {}
            }
        }
        // A size the document left out as implied by the others is not counted (sketch9).
        for k in [0, 1, 3, 6, 7, 9] { counts[k] = counts[k].min(made[k]); }
        let ties = self.inferred.iter().filter(|r| r.is_on_curve()).count();
        counts[2] -= ties.saturating_sub(made[2]).min(counts[2]);
        Self::words(counts)
    }

    fn counts(&self) -> [usize; 10] {
        let mut counts = [0; 10];
        if self.rectangle {
            counts[0] = 2;
            counts[1] = 2;
        }
        if self.slot {
            counts[3] = 4;
            counts[4] = 1;
        }
        for r in &self.inferred {
            counts[match r {
                DrawRelation::Horizontal(_) => 0,
                DrawRelation::Vertical(_) => 1,
                DrawRelation::Coincident(..) | DrawRelation::Shared(..) | DrawRelation::PointOn(..) | DrawRelation::OnAxis(..) => 2,
                DrawRelation::Tangent(..) | DrawRelation::TangentArc(_) => 3,
                DrawRelation::Fix(_) => 5,
                DrawRelation::Length(..) if self.rectangle => continue,
                DrawRelation::Length(..) => 6,
                DrawRelation::Heading(..) | DrawRelation::CornerAngle(..) => 7,
                DrawRelation::Origin(_) => 8,
                // A typed size is a dimension the tool made, and the receipt says it (smalls2
                // D.3: a circle typed at 100 said "1 coincident with the origin" alone).
                DrawRelation::Diameter(..) => 9,
            }] += 1;
        }
        counts
    }

    fn words(counts: [usize; 10]) -> String {
        counts
            .into_iter()
            .zip(["horizontal", "vertical", "coincident", "tangent", "parallel", "fixed", "length dimension", "angle dimension", "coincident with the origin", "diameter dimension"])
            .filter(|(n, _)| *n > 0)
            .map(|(n, name)| format!("{n} {name}"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Even when no new relation is counted, a closing click needs to say
/// if the trial overruled its cue.
fn added(name: &str, summary: &str, note: &str, moved: &str) -> String {
    let mut what = if !summary.is_empty() {
        format!("{name} added: {summary}")
    } else if name == "Outline" {
        "Added closed outline".into()
    } else {
        format!("{name} added")
    };
    what.push_str(note);
    what.push_str(moved);
    what
}

impl Drawing {
    #[cfg(test)]
    pub fn place(&mut self, p: P2, reach: f64, at: Placement) -> Effect {
        self.place_tied(p, reach, at, Vec::new())
    }

    /// Place a point that lands on the curves `on`; the point is tied to them when the
    /// drawing is added (N-093).
    pub fn place_tied(&mut self, p: P2, reach: f64, at: Placement, on: Ties) -> Effect {
        if let Some(effect) = self.typed_click(p, at) { return effect; }
        let i = self.placements.len();
        self.ties.retain(|(k, _)| *k < i);
        if !on.is_empty() { self.ties.push((i, on)); }
        self.place_untied(p, reach, at)
    }

    fn tie(&self, click: usize) -> Ties {
        self.ties.iter().find(|(k, _)| *k == click).map_or_else(Vec::new, |(_, on)| on.clone())
    }

    fn place_untied(&mut self, p: P2, reach: f64, at: Placement) -> Effect {
        self.completed = None;
        self.placements.push((p, at));
        let tangent = self.tangent_armed();
        let arc_end = matches!(self.arc_stage, ArcStage::Through(_))
            .then(|| self.placements.iter().rev().nth(1).copied()).flatten();
        // The straight segment a click here makes, as the cue showed it (N-144): kept with the
        // segment, whose direction it gives.
        let index = self.segments.len();
        let pointer = self.pointer.replace(p);
        let clicked = if self.in_progress() { self.next_line("", at.free) } else { None };
        self.pointer = pointer;
        let mut effect = self.click_at(p, reach);
        if let Some(super::next::Next::Line(line)) = clicked {
            if let Some(draft) = self.completed.as_mut().filter(|_| matches!(effect, Effect::Add(_) | Effect::Path { .. })) {
                draft.made.push((index, line));
            } else if self.segments.len() > index {
                self.made.push((index, line));
            }
        }
        let end = arc_end.map_or(at, |(_, at)| at);
        if !tangent && self.tool == SketchTool::Line && end.point.is_some() && !end.free
            && effect == Effect::Preview && !self.arc_armed() && !self.segments.is_empty() {
            effect = self.finish_path(None);
        }
        if matches!(effect, Effect::Say(_) | Effect::Pick(..) | Effect::Trim(..)) {
            self.placements.pop();
        }
        self.completed_by_click = self.completed.is_some();
        effect
    }

    fn relations(&self, effect: &Effect) -> Relations {
        let mut plan = Relations::default();
        let mark = |i: usize| self.placements.get(i).map(|&(_, placement)| placement)
            .unwrap_or(Placement { point: None, free: self.free_return });
        match effect {
            Effect::Centreline(a, b) | Effect::Slot(a, b, _) => {
                plan.snap(0, self.placements.first(), self.tie(0));
                plan.snap(1, self.placements.get(1), self.tie(1));
                let slot = matches!(effect, Effect::Slot(..));
                plan.slot = slot;
                if !mark(1).free {
                    // The direction its cue showed, kept with the click (N-144, N-161); a draft
                    // with none takes the rule from its ends.
                    let axis = match self.made.iter().find(|(i, _)| *i == 0) {
                        Some((_, line)) => line.axis,
                        None => square(*a, *b),
                    };
                    plan.inferred.extend(axis.map(|axis| relation(0, axis)));
                    if slot {
                        plan.inferred.extend(axis.map(|axis| relation(2, axis)));
                    }
                }
            }
            Effect::Add(Outline::Circle { radius, .. }) => {
                plan.snap(0, self.placements.first(), self.tie(0));
                if self.typed_size { plan.inferred.push(DrawRelation::Diameter(0, crate::fields::without_noise(2. * radius))); }
            }
            Effect::Point(_) => plan.snap(0, self.placements.first(), self.tie(0)),
            Effect::Add(o @ Outline::Rect { .. }) => {
                plan.rectangle = !mark(1).free;
                let corners = rectangle_corners(o);
                for (index, click @ &(p, _)) in self.placements.iter().enumerate() {
                    if self.tool == SketchTool::CentreRectangle && index == 0 {
                        plan.snap(4, Some(click), self.tie(index));
                        continue;
                    }
                    // Computing the rectangle centre and bounds can round the clicked coordinate.
                    let i =
                        (0..4).min_by(|&i, &j| distance(p, corners[i]).total_cmp(&distance(p, corners[j]))).unwrap();
                    plan.snap(i, Some(click), self.tie(index));
                }
            }
            Effect::Add(Outline::Path { start, segments }) | Effect::Path { start, segments } => {
                // Each segment owns its end click. Only a three-point arc has a through click.
                let mut edges = segments.clone();
                let end = |seg: &Segment| match *seg {
                    Segment::Line { to } | Segment::Arc { to, .. } => to,
                };
                let outline = matches!(effect, Effect::Add(_));
                if outline && edges.last().is_some_and(|s| end(s) != *start) {
                    edges.push(Segment::Line { to: *start });
                }
                let closed = edges.last().is_some_and(|s| end(s) == *start);
                let mut click = 1;
                let mut from = *start;
                let mut tangents = Vec::new();
                let mut typed = Vec::new();
                let mut corners = vec![*start];
                plan.snap(0, self.placements.first(), self.tie(0));
                for (i, edge) in edges.iter().enumerate() {
                    let to = end(edge);
                    corners.push(to);
                    let mut at = mark(click);
                    // The value the act committed for this segment, as its cue showed it (N-144).
                    let made = self.made.iter().find(|(index, _)| *index == i).map(|(_, line)| *line);
                    if let Some(line @ super::next::NextLine { length: Some(length), angle, .. }) = made {
                        // The size of a side joined to an existing point is already
                        // geometry. Rounding it again could move that point.
                        let size = |v| if mark(click).free { crate::fields::without_noise(v) } else { v };
                        let closing = closed && i + 1 == edges.len();
                        if angle.is_some() { typed.push(i); }
                        let direction = match (line.axis, angle) {
                            // Drawn square by the pointer or typed along an axis.
                            (Some(axis), _) => Some(relation(i, axis)),
                            (None, Some(_)) if closing => None,
                            (None, Some(_)) if i > 0 => Some(DrawRelation::CornerAngle(i - 1, i)),
                            (None, Some(a)) => Some(DrawRelation::Heading(i, size(a))),
                            (None, None) => None,
                        };
                        // A typed end has a free placement unless it joined (typed_line).
                        if closing {
                            plan.inferred.extend(direction);
                        } else if at.free {
                            plan.inferred.push(DrawRelation::Length(i, size(length)));
                            plan.inferred.extend(direction);
                        } else {
                            plan.join_sizes.push((DrawRelation::Length(i, length), direction));
                        }
                        // The typed direction wins over a nearby automatic snap.
                        at.free = true;
                    }
                    plan.snap(if closed && i + 1 == edges.len() { 0 } else { i + 1 }, self.placements.get(click), self.tie(click));
                    click += 1;
                    let data = match *edge {
                        Segment::Line { .. } => {
                            if !at.free {
                                // A clicked segment: the direction its cue showed; the closing side
                                // Return draws has no cue and takes the same rule from its ends.
                                match made {
                                    Some(line) => plan.inferred.extend(line.axis.map(|axis| relation(i, axis))),
                                    None => plan.inferred.extend(direction(i, from, to)),
                                }
                            }
                            let v = [to[0] - from[0], to[1] - from[1]];
                            SegmentDirections { start: v, end: v, curved: false, free: at.free }
                        }
                        Segment::Arc { through, .. } => {
                            let free = if self.is_tangent_arc(i) {
                                plan.inferred.push(DrawRelation::TangentArc(i));
                                at.free
                            } else {
                                let free = at.free || mark(click).free;
                                click += 1;
                                free
                            };
                            let (c, cw) = solid_engine::arc_center(from, through, to).expect("validated arc");
                            let sign = if cw { -1. } else { 1. };
                            let tangent = |p: P2| [sign * (c[1] - p[1]), sign * (p[0] - c[0])];
                            SegmentDirections { start: tangent(from), end: tangent(to), curved: true, free }
                        }
                    };
                    tangents.push(data);
                    from = to;
                }
                if !outline {
                    for relation in &mut plan.inferred {
                        if let DrawRelation::Coincident(i, id) = *relation {
                            *relation = DrawRelation::Shared(i, id);
                        }
                    }
                }
                for (i, current) in tangents.iter().enumerate() {
                    let next = (i + 1) % tangents.len();
                    // Only the start of a constructed arc already has its Tangent.
                    // Test its other joint as usual, even at the close.
                    if (next != 0 || closed) && !self.is_tangent_arc(next) && current.tangent_to(&tangents[next]) {
                        plan.inferred.push(DrawRelation::Tangent(i, next));
                    }
                }
                let far_corners = (0..edges.len()).map(|i| if closed && i + 1 == edges.len() { 0 } else { i + 1 }).collect();
                plan.chain = Some(Chain { typed, far_corners, corners });
            }
            _ => unreachable!(),
        }
        if let Effect::Slot(_, _, width) = effect {
            if self.typed_size { plan.inferred.push(DrawRelation::Diameter(1, crate::fields::without_noise(*width))); }
        }
        plan.inferred.sort_by_key(|r| matches!(r, DrawRelation::Origin(_)));
        plan
    }

    /// A close inside the squaring band, by Return or by a click on the first corner, in every
    /// tool that closes a chain there (the Line and the Path), whatever its number of sides
    /// (N-169, 1 and 2), answered by [`close_square`] (N-157, ruling 1b; N-168, 1; N-170)
    /// before the relations are added: square already, the direction stays (ruling 1); where
    /// the last corner can be moved alone and a little, it is moved, so that the solver has
    /// nothing to move, and the relations are made again from the moved outline; otherwise the
    /// closing side's direction is left out and no corner moves. What was done, for a close by
    /// Return to say.
    fn square_the_close(&self, effect: &Effect, plan: &mut Relations, links: &[DrawRelation]) -> Option<CloseMade> {
        let end = |s: &Segment| match *s { Segment::Line { to } | Segment::Arc { to, .. } => to };
        // The closing side's index, `n`: the Line's outline draws it after its last segment; the
        // Path tool's closing click adds it as the last segment, a line to the first corner.
        let (start, segments, n) = match effect {
            Effect::Add(Outline::Path { start, segments }) => { let n = segments.len(); (start, segments, n) }
            Effect::Path { start, segments } if segments.len() >= 2
                && matches!(segments.last(), Some(Segment::Line { to }) if to == start) => { let n = segments.len() - 1; (start, segments, n) }
            _ => return None,
        };
        if n == 0 { return None; }
        let last = end(&segments[n - 1]);
        // Closed by an arc onto the first corner: there is no closing side.
        if last == *start { return None; }
        let Some((k, axis)) = plan.inferred.iter().enumerate().find_map(|(k, r)| match *r {
            DrawRelation::Horizontal(i) if i == n => Some((k, Axis::Horizontal)),
            DrawRelation::Vertical(i) if i == n => Some((k, Axis::Vertical)),
            _ => None,
        }) else { return None };
        let made = |i: usize| self.made.iter().find(|(k, _)| *k == i).map(|(_, line)| *line);
        let before = SideBefore {
            from: if n >= 2 { end(&segments[n - 2]) } else { *start },
            line: matches!(segments[n - 1], Segment::Line { .. }),
            length: made(n - 1).and_then(|line| line.length).map(crate::fields::without_noise),
            axis: plan.inferred.iter().find_map(|r| match *r {
                DrawRelation::Horizontal(i) if i == n - 1 => Some(Axis::Horizontal),
                DrawRelation::Vertical(i) if i == n - 1 => Some(Axis::Vertical),
                _ => None,
            }),
            held: made(n - 1).is_some_and(held),
        };
        let tied = plan.inferred.iter().chain(links).any(|r| tied_corner(r) == Some(n));
        let mut corners = vec![*start];
        corners.extend(segments[..n].iter().map(end));
        let lever = self.closing_lever(&corners, |i| matches!(segments[i], Segment::Line { .. }), axis, false);
        let swing = before.length.map(|_| plan.inferred[k]);
        match close_square(*start, last, axis, tied, Some(before), lever) {
            CloseSquare::Already => None,
            CloseSquare::Moves(moved) => {
                let mut segments = segments.clone();
                segments[n - 1] = Segment::Line { to: moved };
                let squared = match effect {
                    Effect::Path { .. } => Effect::Path { start: *start, segments },
                    _ => Effect::Add(Outline::Path { start: *start, segments }),
                };
                Some(CloseMade::Moved { from: last, to: moved, axis, squared, swing })
            }
            CloseSquare::Not => {
                plan.inferred.remove(k);
                Some(CloseMade::NotSquared { start: *start, last, axis })
            }
        }
    }

    /// The closing side a click with the field blank on the first corner makes, as the close
    /// will make it, for the cue to say and draw: by [`close_square`], the answer the close
    /// itself takes: `from` the last corner, or where the close moves it; along `axis` where it
    /// is squared, along none where it is not.
    pub(crate) fn closing_line(&self, axis: Option<Axis>) -> super::next::NextLine {
        let (start, last) = (self.corners[0], *self.corners.last().unwrap());
        let line = |from: P2, axis: Option<Axis>| super::next::NextLine { from, to: start, axis, length: None, angle: None, unsquared: None };
        let n = self.segments.len();
        let Some(axis) = axis else { return line(last, None) };
        let made = |i: usize| self.made.iter().find(|(k, _)| *k == i).map(|(_, line)| *line);
        // The last corner's click: tied to a point, the origin, a curve or the part.
        let tied = self.placements.len().checked_sub(1).is_some_and(|i| {
            let (p, at) = self.placements[i];
            p == last && !at.free && (at.point.is_some() || p == [0., 0.]
                || self.ties.iter().any(|(k, on)| *k == i && !on.is_empty()) || self.part_snaps.iter().any(|(k, _)| *k == i))
        });
        let before = (n >= 1).then(|| SideBefore {
            from: self.corners[n - 1],
            line: matches!(self.segments[n - 1], Segment::Line { .. }),
            length: made(n - 1).and_then(|line| line.length).map(crate::fields::without_noise),
            axis: made(n - 1).and_then(|line| line.axis),
            held: made(n - 1).is_some_and(held),
        });
        let lever = self.closing_lever(&self.corners[..=n], |i| matches!(self.segments[i], Segment::Line { .. }), axis, true);
        match close_square(start, last, axis, tied, before, lever) {
            CloseSquare::Already => line(last, Some(axis)),
            CloseSquare::Moves(moved) => line(moved, Some(axis)),
            CloseSquare::Not => super::next::NextLine { unsquared: Some(axis), ..line(last, None) },
        }
    }

    /// N-181 (2): for a close of the chain through `corners` (the first, then each side's end,
    /// the last corner last) along `axis`, where the chain is typed in full (every side a line,
    /// `line(i)`, with its typed length and a held direction), the length that gives way at
    /// the close ([`gives_way`], read from the chain's record as the commit's trade reads it from
    /// its relations) over its side's run across the axis: what a hair is multiplied by where
    /// that length takes it up. None where the chain is not typed in full or no length gives way.
    fn closing_lever(&self, corners: &[P2], line: impl Fn(usize) -> bool, axis: Axis, cue: bool) -> Option<f64> {
        let made = |i: usize| self.made.iter().find(|(k, _)| *k == i).map(|(_, line)| *line);
        let n = corners.len().checked_sub(1)?;
        let sides: Vec<(Option<f64>, P2)> = (0..n).map(|j| (made(j).and_then(|line| line.length).map(crate::fields::without_noise),
            [corners[j + 1][0] - corners[j][0], corners[j + 1][1] - corners[j][1]])).collect();
        let pick = gives_way(&sides, axis);
        #[cfg(test)]
        if cue { PICKS.with(|p| p.borrow_mut().push(("cue", pick))); }
        #[cfg(not(test))]
        let _ = cue;
        let typed_in_full = n >= 1 && (0..n).all(|i| line(i) && made(i).is_some_and(|line| line.length.is_some() && held(line)));
        let j = pick.filter(|_| typed_in_full)?;
        let across = match axis { Axis::Horizontal => 1, Axis::Vertical => 0 };
        Some(sides[j].0? / sides[j].1[across].abs())
    }

    fn rectangle_sizes(&self, size: P2, relations: &mut Vec<DrawRelation>) {
        if self.typed_size {
            relations.extend(size.into_iter().enumerate().map(|(i, n)| DrawRelation::Length(i, crate::fields::without_noise(n))));
        }
    }

    fn restore_draft(&mut self, draft: Drawing) {
        let by_click = self.completed_by_click;
        *self = draft;
        self.free_return = false;
        self.typed_size = false;
        self.made.retain(|(i, _)| *i < self.segments.len());
        if by_click {
            self.placements.pop();
        }
    }

    pub fn commit(&mut self, doc: &mut Document, id: ItemId, effect: Effect) -> String {
        self.commit_receipt(doc, id, effect).words
    }

    pub(crate) fn commit_receipt(&mut self, doc: &mut Document, id: ItemId, effect: Effect) -> DrawingReceipt {
        #[cfg(test)]
        let _count = closework::watch(self, doc, id, &effect);
        if effect == Effect::CheckJoin { return DrawingReceipt::plain(self.check_join(doc, id)); }
        let Some(draft) = self.completed.as_ref().filter(|d| !d.part_snaps.is_empty()) else {
            return self.commit_outline(doc, id, effect, &[]);
        };
        let corners = draft.relations(&effect).corners;
        let clicks: Vec<_> = draft.part_snaps.iter().filter_map(|(i,snap)| {
            let (p, at) = draft.placements.get(*i)?;
            if at.free || *p != snap.at { return None; }
            // Record the tool's new corner index before auto-horizontal, tangent or a
            // dimension moves it. Radius and three-point arc guides create no point.
            let &(_, corner) = corners.iter().find(|(at,_)| at == p)?;
            Some((corner,snap.clone()))
        }).collect();
        doc.edit_on_part(id, None, |candidate| {
            let mut links = Vec::new();
            for (corner,snap) in clicks {
                let link = snap.draw_relation(candidate,id,corner)?;
                if !links.contains(&link) { links.push(link); }
            }
            let before = candidate.revision();
            let mut receipt = self.commit_outline(candidate, id, effect, &links);
            if candidate.revision() == before { return Err(receipt.words); }
            if !links.is_empty() { receipt.words.push_str(". Snapped to the part"); }
            Ok(receipt)
        }).unwrap_or_else(DrawingReceipt::plain)
    }

    #[cfg(test)]
    pub(crate) fn place_on_part(&mut self, snap: crate::part_sketch::Snap, reach: f64, placement: Placement) -> Effect {
        self.place_landed(snap.at, reach, placement, Vec::new(), vec![snap])
    }

    /// Place a point the document decided (N-095): at `p`, tied to the sketch's curves `on` and
    /// to the part's edges `part` (converted into the sketch when the drawing is added).
    pub(crate) fn place_landed(&mut self, p: P2, reach: f64, placement: Placement, on: Ties, part: Vec<crate::part_sketch::Snap>) -> Effect {
        if let Some(effect) = self.typed_click(p, placement) { return effect; }
        let i = self.placements.len();
        self.part_snaps.retain(|(k, _)| *k < i);
        self.part_snaps.extend(part.into_iter().map(|snap| (i, snap)));
        self.place_tied(p, reach, placement, on)
    }

    fn commit_outline(&mut self, doc: &mut Document, id: ItemId, effect: Effect, links: &[DrawRelation]) -> DrawingReceipt {
        let joined = self.completed.as_deref().and_then(Drawing::join_words);
        let retained = self.completed.as_ref().is_some_and(|d| d.tool == SketchTool::Line) && matches!(effect, Effect::Path { .. });
        // A last length typed back to the chain's own first corner closes it as Return does.
        let typed_close = matches!(&effect, Effect::Path { start, segments }
            if matches!(segments.last(), Some(Segment::Line { to } | Segment::Arc { to, .. }) if to == start));
        let before = crate::features::sketch(doc, id).map_or(0, |sk| sk.outlines.len());
        let arc = self.completed.as_mut().filter(|d| d.tangent_armed()).and_then(|d| d.take_arc_receipt());
        let mut omissions = String::new();
        let message = self.commit_completed(doc, id, effect, links, &mut omissions);
        if self.in_progress() { return DrawingReceipt::plain(message); }
        let receipt = if retained {
            let sk = crate::features::sketch(doc, id).unwrap();
            if typed_close && sk.outlines.len() > before && !message.contains("without automatic") && !message.contains("were dropped") {
                // The receipt says what was added, as for the other ways of closing (sketch9).
                match message.strip_prefix("Path added") {
                    Some("") => "Added closed outline".into(),
                    Some(rest) => format!("Outline added{rest}"),
                    None => message,
                }
            } else {
                let kept = if sk.outlines.len() > before {
                    "Closed outline".to_owned()
                } else if !sk.outline_marks().1.is_empty() {
                    sk.outline_warning().unwrap()
                } else {
                    "Kept as an open path. An outline must be closed to extrude".to_owned()
                };
                let kept = match joined {
                    Some(words) => format!("{words}. {kept}"),
                    None => kept,
                };
                if message.contains("without automatic") || message.contains("were dropped") {
                    format!("{kept}. {message}")
                } else { kept }
            }
        } else { message };
        let receipt = match arc { Some(words) => format!("{words}. {receipt}"), None => receipt };
        DrawingReceipt { words: receipt + &omissions, omissions: omissions.trim_start_matches(". ").to_owned() }
    }

    fn commit_completed(&mut self, doc: &mut Document, id: ItemId, effect: Effect, links: &[DrawRelation], omissions: &mut String) -> String {
        let Some(draft) = self.completed.take() else { return "No drawing in progress".into() };
        if matches!(effect, Effect::Add(_) | Effect::Slot(..)) && !doc.can_add_outline() {
            self.restore_draft(*draft);
            return "No outline ids left.".into();
        }
        if draft.tool == SketchTool::CentreRectangle {
            if let Effect::Add(Outline::Rect { center, size }) = effect {
                let placement = draft.placements.first().map(|(_, p)| *p).unwrap_or_default();
                let mut corner = links.to_vec();
                draft.rectangle_sizes(size, &mut corner);
                if placement.point.is_none() && !placement.free {
                    corner.extend(draft.tie(0).into_iter().filter_map(|tie| tie.relation(4)));
                }
                if let Some(&(at, Placement { point, free: false })) = draft.placements.get(1) {
                    let corners = rectangle_corners(&Outline::Rect { center, size });
                    let i = (0..4).min_by(|&i,&j| distance(at,corners[i]).total_cmp(&distance(at,corners[j]))).unwrap();
                    if let Some(p) = point { corner.push(DrawRelation::Shared(i,p)); }
                    if at == [0.; 2] { corner.push(DrawRelation::Origin(i)); }
                    if point.is_none() { corner.extend(draft.tie(1).into_iter().filter_map(|tie| tie.relation(i))); }
                }
                return match doc.sketch_centre_rectangle(id, center, size, placement.point.filter(|_| !placement.free), !placement.free, &corner) {
                    Ok(_) => "Added Centre Rectangle".into(),
                    Err(e) => { self.restore_draft(*draft); e }
                };
            }
        }
        let mut plan = draft.relations(&effect);
        let moved = draft.square_the_close(&effect, &mut plan, links);
        // N-191: the trial without a swing's closing direction is the fallback.
        // Make it with the original corner so taking that copy undoes the move too.
        let mut swing = None;
        if let Some(CloseMade::Moved { squared, from, swing: direction, .. }) = &moved {
            plan = draft.relations(squared);
            swing = direction.map(|_| *from);
        }
        if let Effect::Add(Outline::Rect { size, .. }) = effect {
            draft.rectangle_sizes(size, &mut plan.inferred);
        }
        if let Some(sk) = crate::features::sketch(doc, id) {
            if matches!(effect, Effect::Add(Outline::Path { .. } | Outline::Rect { .. })) {
                for relation in &mut plan.inferred {
                    if let DrawRelation::Coincident(i, point) = *relation {
                        if sk.curves.iter().any(|(id, c)| !sk.is_construction(*id) &&
                            c.ends().is_some_and(|(a,b)| a == point || b == point)) {
                            *relation = DrawRelation::Shared(i, point);
                        }
                    }
                }
            }
            let fixed_joints: Vec<_> = plan.inferred.iter().filter_map(|r| match *r {
                DrawRelation::Shared(i, point) if sk.constraints.iter().any(|(_, c)| *c == solid_engine::Constraint::Fix(point)) => Some(i),
                _ => None,
            }).collect();
            plan.inferred.retain(|r| !matches!(r, DrawRelation::Origin(i) if fixed_joints.contains(i)));
        }
        plan.inferred.extend_from_slice(links);
        let name = match &effect {
            Effect::Path { .. } => "Path",
            Effect::Slot(..) => "Slot",
            Effect::Centreline(..) => "Centreline",
            Effect::Point(_) => "Point",
            _ => "Outline",
        };
        let geometry = |plan: &Relations| match &moved {
            Some(CloseMade::Moved { squared, swing, .. }) if swing.is_none_or(|r| plan.inferred.contains(&r)) => squared,
            _ => &effect,
        };
        let insert = |doc: &mut Document, plan: &Relations| match geometry(plan) {
            Effect::Path { start, segments } => doc.sketch_add_path(id, *start, segments, &plan.inferred).map(|_| ()),
            Effect::Add(o) => {
                let outline =
                    if matches!(o, Outline::Rect { .. }) && !plan.rectangle { rectangle_path(o) } else { o.clone() };
                doc.sketch_add_with(id, outline, &plan.inferred).map(|_| ())
            }
            Effect::Centreline(a, b) => doc
                .sketch_add_curve_with(
                    id,
                    LooseCurve::Line { a: SketchPoint::At(*a), b: SketchPoint::At(*b) },
                    &plan.inferred,
                )
                .map(|_| ()),
            Effect::Slot(a, b, width) => {
                doc.sketch_slot_with(id, *a, *b, *width, plan.slot, &plan.inferred).map(|_| ())
            }
            Effect::Point(p) => doc.sketch_add_point(id, *p, &plan.inferred).map(|_| ()),
            _ => unreachable!(),
        };
        // Each trial is the whole edit, made on a copy of the document; the copies are kept, and
        // the edit takes the one that solved the relations it stores, in their order, from the
        // same document: the same computation, not made again (N-156).
        let tried = std::cell::RefCell::new(Vec::new());
        let failure = std::cell::RefCell::new(None);
        let Some(note) = plan.choose_sizes(swing, |trial, kept| {
            let mut copy = doc.build_snapshot();
            #[cfg(test)]
            EDITS.with(|c| c.set(c.get() + 1));
            if let Err(reason) = insert(&mut copy, trial) {
                failure.replace(Some(reason));
                return None;
            }
            let constraints = &crate::features::sketch(&copy, id)?.constraints;
            let ties = constraints.iter().filter(|(_, c)| matches!(c, solid_engine::Constraint::PointOn(..))).count();
            let freedom = copy.sketch_state(id)?.freedom;
            // The edit takes the copy of the relations kept so far or this one: the two held.
            let mut tried = tried.borrow_mut();
            tried.retain(|(r, _): &(Vec<DrawRelation>, Document)| r.as_slice() == kept);
            tried.push((trial.inferred.clone(), copy));
            #[cfg(test)]
            HELD.with(|c| c.set(c.get().max(tried.len())));
            Some(Trial { freedom, ties })
        }, |chain, selected, omitted| {
            let tried = tried.borrow();
            let Some((_, copy)) = tried.iter().find(|(r, _)| r == selected) else { return false };
            crate::features::sketch(doc, id).zip(crate::features::sketch(copy, id))
                .is_some_and(|(before, solved)| {
                    chain.stayed(before, solved) && omitted.is_none_or(|side| {
                        let Some(state) = copy.sketch_state(id) else { return false };
                        chain.length_follows(solved, state, selected, before.curves.len(), side)
                    })
                })
        }) else {
            self.restore_draft(*draft);
            return failure.into_inner().unwrap_or_else(|| "Could not solve the joined side".into());
        };
        *omissions = note;
        // A click already had a cue. Both ways of closing must say when
        // the trial overruled it, without also reporting a move we undid.
        let moved = moved.as_ref().filter(|_| !self.completed_by_click && !matches!(plan.close, Some(CloseNote::NotSquared { .. })))
            .map(CloseMade::words).unwrap_or_default();
        let summary = plan.summary();
        let before = crate::features::sketch(doc, id).map(|sk| sk.constraints.clone()).unwrap_or_default();
        let solved = tried.into_inner().into_iter().rev().find(|(relations, _)| *relations == plan.inferred && take_a_trial());
        let taken = match solved {
            Some((_, copy)) => {
                // Tests: the edit made again on the document gives the same file, byte for byte.
                #[cfg(test)]
                let fresh = (!COUNTING.with(std::cell::Cell::get))
                    .then(|| { let mut fresh = doc.build_snapshot(); insert(&mut fresh, &plan).map(|_| fresh) });
                // A copy that is not of the document as it stands is refused, and the edit is
                // solved again below.
                let taken = doc.take_sketch_edit(id, copy);
                #[cfg(test)]
                if taken {
                    TAKEN.with(|c| c.set(c.get() + 1));
                    let bytes = |d: &Document| d.save_snapshot().into_document().to_json();
                    if let Some(fresh) = fresh {
                        let fresh = fresh.expect("the edit a trial made is refused when made again");
                        assert!(bytes(doc) == bytes(&fresh), "the trial's copy taken differs from the edit made again");
                    }
                }
                taken
            }
            None => false,
        };
        let result = if taken { Ok(()) } else {
            #[cfg(test)]
            EDITS.with(|c| c.set(c.get() + 1));
            insert(doc, &plan)
        };
        let summary = match crate::features::sketch(doc, id) {
            Some(sk) if result.is_ok() && !summary.is_empty() => plan.summary_of_made(&before, &sk.constraints),
            _ => summary,
        };
        // The outline as added names its sides ("Line 3").
        let line = |side: usize| crate::features::sketch(doc, id)
            .and_then(|sk| sk.outlines.last().and_then(|(_, curves)| curves.get(side).copied()))
            .and_then(|curve| doc.sketch_curve_name(id, curve));
        let note = plan.close.map(|note| format!(". {}", note.words(&plan, doc, id, line))).unwrap_or_default();
        match result {
            Ok(()) => added(name, &summary, &note, &moved),
            Err(reason) => {
                // Sketch-local allocation fails before the solver runs. Refuse the whole edit.
                let required = plan.inferred.iter().any(|r| matches!(r, DrawRelation::TangentArc(_)));
                let reason = if required || summary.is_empty() || reason == "No sketch ids left." {
                    reason
                } else {
                    // A shared path endpoint is geometry. Keep the joint when a suggested
                    // direction or tangency conflicts with a fixed point.
                    // A point tied to the curve it was placed on (N-093) is kept while it can be;
                    // if the tie itself clashes, it is left out and the status says so once.
                    let ties = plan.inferred.iter().any(|r| r.is_on_curve() && !links.contains(r));
                    let mut last = reason.clone();
                    for keep_ties in [true, false].into_iter().filter(|keep| !keep || ties) {
                        let mut fallback = Relations { slot: plan.slot, ..Relations::default() };
                        fallback.inferred.extend(plan.inferred.iter().copied().filter(|r| links.contains(r) || r.is_dimension()
                            || matches!(r, DrawRelation::Shared(..) | DrawRelation::Origin(_)) || (keep_ties && r.is_on_curve())));
                        let untied = if ties && !keep_ties { ". The point is not tied to the curve it was placed on" } else { "" };
                        match insert(doc, &fallback) {
                            Ok(()) if fallback.inferred.iter().any(|r| matches!(r, DrawRelation::Origin(_))) => {
                                return format!("{name} added: {}. Other automatic relations were dropped: {reason}{untied}", fallback.summary());
                            }
                            Ok(()) if !fallback.inferred.is_empty() => {
                                return format!("{name} added with snapped joints, without automatic directions or tangencies: {reason}{untied}");
                            }
                            Ok(()) => return format!("{name} added without automatic relations: {reason}{untied}"),
                            Err(geometry_error) => last = geometry_error,
                        }
                    }
                    last
                };
                self.restore_draft(*draft);
                crate::features::outline_error(reason)
            }
        }
    }
}

#[cfg(test)]
#[path = "close_tests.rs"]
mod close_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::{Constraint, Plane};
    fn setup() -> (Document, ItemId, Drawing) {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        (doc, id, Drawing::default())
    }
    fn place(d: &mut Drawing, p: P2, snap: Option<u32>, free: bool) -> Effect {
        d.place(p, 0.1, Placement { point: snap, free })
    }
    #[test]
    fn only_lines_within_two_degrees_and_non_free_clicks_get_direction_relations() {
        for (angle, vertical, free, expected) in [
            (1.9_f64, false, false, "1 horizontal"),
            (2.1, false, false, ""),
            (88.1, true, false, "1 vertical"),
            (87.9, true, false, ""),
            (0., false, true, ""),
        ] {
            let (mut doc, id, mut d) = setup();
            d.choose(SketchTool::Centreline);
            place(&mut d, [0., 0.], None, false);
            let r = angle.to_radians();
            let e = place(&mut d, [10. * r.cos(), 10. * r.sin()], None, free);
            let message = d.commit(&mut doc, id, e);
            let g = doc.sketch_geometry(id).unwrap();
            if expected.is_empty() {
                assert_eq!(message, "Centreline added: 1 coincident with the origin");
                assert_eq!(g.constraints.len(), 2);
                assert_eq!(g.constraints[1].1, Constraint::Coincident(1, 3));
            } else {
                assert_eq!(message, format!("Centreline added: {expected}, 1 coincident with the origin"));
                assert_eq!(
                    g.constraints[0].1,
                    if vertical { Constraint::Vertical(1) } else { Constraint::Horizontal(1) }
                );
            }
        }
    }

    #[test]
    fn a_snapped_outline_corner_and_a_forward_tangent_arc_make_removable_relations_in_one_step() {
        for (angle, tangent) in [(0_f64, true), (4.9, true), (5.1, false), (180., false)] {
            let (mut doc, id, mut d) = setup();
            doc.sketch_add(id, Outline::Circle { center: [-10., 0.], radius: 1. }).unwrap();
            let before = doc.sketch_geometry(id);
            place(&mut d, [-10., 0.], Some(1), false);
            place(&mut d, [0., 0.], None, false);
            d.three_point_arc();
            let r = angle.to_radians();
            let rot = |x: f64, y: f64| [r.cos() * x - r.sin() * y, r.sin() * x + r.cos() * y];
            place(&mut d, rot(0., 10.), None, false);
            place(&mut d, rot(5., 5.), None, false);
            if angle == 180. {
                place(&mut d, [-12., -14.], None, false);
            }
            let e = d.close();
            assert!(matches!(e, Effect::Add(_)), "{angle}: {e:?}");
            let msg = d.commit(&mut doc, id, e);
            assert!(msg.contains("1 coincident"), "{msg}");
            assert_eq!(msg.contains("1 tangent"), tangent, "{msg}");
            let g = doc.sketch_geometry(id).unwrap();
            let k = g.constraints.iter().find(|(_, c)| matches!(c, Constraint::Coincident(_, 1))).unwrap().0;
            assert!(doc.sketch_unconstrain(id, k));
            assert!(doc.undo());
            assert!(doc.undo());
            assert_eq!(doc.sketch_geometry(id), before);
        }
    }

    #[test]
    fn exhausting_constraint_ids_refuses_the_drawing_and_keeps_the_draft() {
        for tool in [SketchTool::Rectangle, SketchTool::Centreline, SketchTool::Slot] {
            let (doc, id, mut d) = setup();
            let json = doc.to_json().replace(r#""next_ids": [1, 1, 1]"#, r#""next_ids": [1, 1, 4294967296]"#);
            let mut doc = Document::from_json(&json).unwrap();
            let revision = doc.revision();
            d.choose(tool);
            d.click([0., 0.], 1.);
            let second = if tool == SketchTool::Rectangle { [10., 5.] } else { [10., 0.] };
            let mut effect = d.click(second, 1.);
            if tool == SketchTool::Slot { effect = d.typed("4"); }
            assert_eq!(d.commit(&mut doc, id, effect), "No sketch ids left.", "{tool:?}");
            assert!(d.in_progress());
            assert_eq!(doc.revision(), revision);
            assert_eq!(doc.to_json(), json);
            assert!(!doc.can_undo());
        }
    }

    #[test]
    fn outline_id_exhaustion_refuses_an_arc_and_a_slot_but_allows_a_centreline() {
        let (doc, id, mut d) = setup();
        let json = doc.to_json().replace(r#""items": ["#, r#""next_outline_id": 9223372036854775806, "items": ["#);
        let mut doc = Document::from_json(&json).unwrap();
        let saved = doc.to_json();
        for tool in [SketchTool::Line, SketchTool::Slot] {
            d.choose(tool);
            if tool == SketchTool::Line { d.arc(); }
            d.click([0., 0.], 1.);
            d.click([10., 0.], 1.);
            let effect = if tool == SketchTool::Slot { d.typed("4") } else {
                d.click([5., 5.], 1.);
                d.close()
            };
            assert_eq!(d.commit(&mut doc, id, effect), "No outline ids left.");
            assert!(d.in_progress());
            assert_eq!(doc.to_json(), saved);
            assert!(!doc.can_undo());
        }
        d.choose(SketchTool::Centreline);
        d.click([0., 0.], 1.);
        let effect = d.click([10., 0.], 1.);
        assert_eq!(d.commit(&mut doc, id, effect), "Centreline added: 1 horizontal, 1 coincident with the origin");
    }

    #[test]
    fn conflicting_inferences_fall_back_to_geometry_and_undo_takes_only_one_step() {
        let (mut doc, id, mut d) = setup();
        for (i, center) in [[0., 0.], [10., 0.2]].into_iter().enumerate() {
            doc.sketch_add(id, Outline::Circle { center, radius: 1. }).unwrap();
            doc.sketch_constrain(id, Constraint::Fix(i as u32 + 1)).unwrap();
        }
        let before = doc.sketch_geometry(id);
        d.choose(SketchTool::Centreline);
        place(&mut d, [0., 0.], Some(1), false);
        let e = place(&mut d, [10., 0.2], Some(2), false);
        let msg = d.commit(&mut doc, id, e);
        assert!(msg.starts_with("Centreline added: 1 coincident with the origin. Other automatic relations were dropped"), "{msg}");
        let g = doc.sketch_geometry(id).unwrap();
        assert_eq!(g.curves.len(), 3);
        assert_eq!(g.constraints.len(), 4);
        assert_eq!(g.constraints[3].1, Constraint::Coincident(3, 5));
        assert!(doc.undo());
        assert_eq!(doc.sketch_geometry(id), before);
    }
}

#[cfg(test)]
mod placement_tests {
    use super::*;
    use solid_engine::{Constraint, Plane};

    #[test]
    fn slot_alt_releases_external_snaps_and_keeps_tangent_parallel_and_equal_radii() {
        for (free_first, free_second, free_width) in [
            (false, false, false), (true, false, false), (false, false, true), (true, true, true),
        ] {
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            for p in [[2., 3.], [12., 3.]] {
                doc.sketch_add_curve(id, LooseCurve::Circle { center: SketchPoint::At(p), radius: 1. }).unwrap();
            }
            let before = doc.sketch_geometry(id).unwrap();
            let mut d = Drawing::default();
            d.choose(SketchTool::Slot);
            d.place([2., 3.], 0.1, Placement { point: Some(1), free: free_first });
            d.place([12., 3.], 0.1, Placement { point: Some(2), free: free_second });
            let e = d.place([19., 6.], 0.1, Placement { point: None, free: free_width });
            let msg = d.commit(&mut doc, id, e);
            assert!(!msg.contains("without"), "{msg}");
            let g = doc.sketch_geometry(id).unwrap();
            let centers = [g.curves[5].1.center().unwrap(), g.curves[3].1.center().unwrap()];
            for (i, center) in centers.into_iter().enumerate() {
                let has = g.constraints.iter().any(|(_, c)| *c == Constraint::Coincident(center, i as u32 + 1));
                assert_eq!(has, if i == 0 { !free_first } else { !free_second });
            }
            assert_eq!(g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Tangent(..))).count(), 4);
            assert!(g.constraints.iter().any(|(_, c)| matches!(c, Constraint::Parallel(..))));
            assert_eq!(g.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Horizontal(..))).count(),
                if free_second { 0 } else { 2 });
            assert!(doc.undo());
            assert_eq!(doc.sketch_geometry(id).unwrap(), before);
            assert!(doc.redo());
            let cap = g.curves[3].0;
            let dimension = doc.sketch_constrain(id, Constraint::Radius(cap, 3.)).unwrap();
            doc.sketch_set_dimension(id, dimension, 4.).unwrap();
            let edited = doc.sketch_geometry(id).unwrap();
            for &(_, shape) in &edited.curves[2..] {
                if let solid_engine::Curve::Arc { center, start, .. } = shape {
                    let point = |id| crate::dimensions::lookup(&edited.points, id).unwrap();
                    assert!((distance(point(center), point(start)) - 4.).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn the_circle_and_a_rectangle_drawn_backwards_use_only_the_points_reported_by_the_view() {
        for tool in [SketchTool::Rectangle, SketchTool::Circle] {
            for free in [false, true] {
                let mut doc = Document::new();
                let id = doc.add_sketch(Plane::Xy);
                doc.sketch_add_curve(id, LooseCurve::Circle { center: SketchPoint::At([6., 4.]), radius: 1. }).unwrap();
                let mut d = Drawing::default();
                d.choose(tool);
                d.place([6., 4.], 0.1, Placement { point: Some(1), free });
                let e = d.place([0., 0.], 0.1, Placement { point: None, free });
                let msg = d.commit(&mut doc, id, e);
                assert!(!msg.contains("without"), "{msg}");
                let g = doc.sketch_geometry(id).unwrap();
                let k = g.points.iter().find(|&&(k, p)| k != 1 && p == [6., 4.]).unwrap().0;
                assert_eq!(g.constraints.iter().any(|(_, c)| *c == Constraint::Coincident(k, 1)), !free);
                if free {
                    assert!(g.constraints.is_empty());
                }
            }
        }
    }

    #[test]
    fn return_can_start_a_closing_arc_and_backspace_can_retake_its_end_or_the_first_arc_start() {
        let mut d = Drawing::default();
        d.arc();
        d.click([2., 0.], 1.);
        d.backspace();
        assert_eq!(d.status(), "Arc: click the start (three-point arc)");
        assert!(matches!(d.escape(), Effect::Say(_)));
        d.click([0., 0.], 1.);
        d.click([10., 0.], 1.);
        d.three_point_arc();
        assert_eq!(d.close(), Effect::Preview);
        d.backspace();
        assert_eq!(d.status(), "Arc: click the end (three-point arc)");
        assert_eq!(d.close(), Effect::Preview);
        let e = d.click([5., 5.], 1.);
        assert!(matches!(e, Effect::Add(Outline::Path { ref segments, .. }) if segments.len() == 2));
    }

    #[test]
    fn a_document_refusal_keeps_the_arc_draft_and_its_clicks_for_a_retry() {
        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        doc.sketch_add(id, Outline::Circle { center: [12., 15.], radius: 2. }).unwrap();
        doc.revolve(id, 360.).unwrap();
        let rev = doc.revision();
        let mut d = Drawing::default();
        d.click([2., 0.], 1.);
        d.click([2., 10.], 1.);
        d.three_point_arc();
        d.click([2., 0.], 1.);
        let e = d.click([-3., 5.], 1.);
        let reason = d.commit(&mut doc, id, e);
        assert!(reason.contains("one side"), "{reason}");
        assert_eq!(doc.revision(), rev);
        assert!(d.in_progress());
        let e = d.click([7., 5.], 1.);
        assert_eq!(d.commit(&mut doc, id, e), "Outline added: 1 vertical");
        assert!(!d.in_progress());
    }

    #[test]
    fn an_outline_infers_the_closing_edge_and_skips_a_free_segment_or_arc_through_click() {
        for (angle, inferred) in [(1.9_f64, true), (2.1, false)] {
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let mut d = Drawing::default();
            d.click([0., 0.], 1.);
            let y = angle.to_radians().tan() * 10.;
            d.click([10., y], 1.);
            d.place([10., 10.], 1., Placement { point: None, free: true });
            d.click([0., 10.], 1.);
            let e = d.close();
            let msg = d.commit(&mut doc, id, e);
            let g = doc.sketch_geometry(id).unwrap();
            assert_eq!(g.constraints.iter().any(|(_, c)| *c == Constraint::Horizontal(1)), inferred, "{msg}");
            assert!(!g.constraints.iter().any(|(_, c)| *c == Constraint::Vertical(2)));
            assert!(g.constraints.iter().any(|(_, c)| *c == Constraint::Vertical(4)));
        }

        let mut doc = Document::new();
        let id = doc.add_sketch(Plane::Xy);
        let mut d = Drawing::default();
        d.click([-10., 0.], 1.);
        d.click([0., 0.], 1.);
        d.three_point_arc();
        d.click([0., 10.], 1.);
        d.place([5., 5.], 1., Placement { point: None, free: true });
        let e = d.close();
        assert_eq!(d.commit(&mut doc, id, e), "Outline added: 1 horizontal, 1 coincident with the origin");
    }
}

#[test]
fn dropping_a_path_end_on_the_origin_adds_a_removable_relation_unless_alt_is_held() {
    for free in [false, true] {
        let mut doc = Document::new();
        let id = doc.add_sketch(solid_engine::Plane::Xy);
        let mut d = Drawing::default();
        d.choose(SketchTool::Path);
        d.place([0., 0.], 0.1, Placement { point: None, free });
        d.click([10., 0.], 0.1);
        let effect = d.close();
        let message = d.commit(&mut doc, id, effect);
        assert_eq!(message.contains("1 coincident with the origin"), !free, "{message}");
        let g = doc.sketch_geometry(id).unwrap();
        let sk = crate::features::sketch(&doc, id).unwrap();
        let origin = g.points.iter().find(|(p, _)| sk.is_datum_point(*p)).map(|(p, _)| *p);
        let relation = origin.and_then(|origin| g.constraints.iter().find(|(_, c)| *c == solid_engine::Constraint::Coincident(1, origin)));
        assert_eq!(relation.is_some(), !free);
        if let Some((k, _)) = relation { assert!(doc.sketch_unconstrain(id, *k)); }
    }
}

#[test]
fn rectangle_circle_and_slot_centres_stay_on_the_origin_until_the_relation_is_removed() {
    use solid_engine::{Constraint, Plane};
    use solid_model::Document;
    for (tool, size, second_cap) in [
        (SketchTool::CentreRectangle, "60 40", false), (SketchTool::Circle, "14", false),
        (SketchTool::Slot, "6", false), (SketchTool::Slot, "6", true),
    ] {
        for free in [false, true] {
            let mut doc = Document::new();
            let id = doc.add_sketch(Plane::Xy);
            let mut drawing = Drawing::default();
            drawing.choose(tool);
            if second_cap { drawing.click([12., 6.], 0.1); }
            drawing.place([0., 0.], 0.1, Placement { point: None, free });
            if tool == SketchTool::Slot && !second_cap { drawing.click([12., 6.], 0.1); }
            let effect = drawing.typed(size);
            let status = drawing.commit(&mut doc, id, effect);
            assert_eq!(doc.profile_of(id).unwrap().outlines.len(), 1, "{status}");
            let center = |doc: &Document| {
                let sketch = crate::features::sketch(doc, id).unwrap();
                sketch.points.iter().find(|(p, at)| !sketch.is_datum_point(*p) && *at == [0.; 2]).unwrap().0
            };
            let p = center(&doc);
            let relation = doc.sketch_geometry(id).unwrap().constraints.into_iter().find(|(_, c)| {
                matches!(c, Constraint::Coincident(point, datum) if *point == p
                    && crate::features::sketch(&doc, id).unwrap().is_datum_point(*datum))
            });
            assert_eq!(relation.is_some(), !free, "{tool:?}: {status}");
            if let Some((key, _)) = relation {
                assert!(doc.sketch_constraint_name(id, key).unwrap().contains("Origin"));
                let _ = doc.sketch_move_point(id, p, [4., 3.]);
                assert_eq!(center(&doc), p);
                assert!(doc.sketch_unconstrain(id, key));
            }
            doc.sketch_move_point(id, p, [4., 3.]).unwrap();
            let after = doc.sketch_geometry(id).unwrap();
            assert!(distance(crate::dimensions::lookup(&after.points, p).unwrap(), [0., 0.]) > 1.);
        }
    }
}
