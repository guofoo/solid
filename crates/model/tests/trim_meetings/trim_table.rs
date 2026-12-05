//! The table: curves clicked (line, circle, arc) by the meeting on each side of the click
//! (a crossing, a tangent touch, another curve's end on it, its own end, another curve's end
//! at its own end) by the curve that cuts it (line, circle, arc). Each cell is a real sketch;
//! each asserts on what was built. Cells that cannot exist are skipped by a rule.
use super::*;
use solid_model::DrawRelation::Shared;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Line,
    Circle,
    Arc,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Meeting {
    Crossing,
    Touch,
    /// Another curve's end lies on the clicked curve (a T), tied there by a point on it.
    EndOn,
    /// The clicked curve's own end, with nothing there.
    OwnEnd,
    /// The clicked curve's own end, shared with another curve's end (two ends at one place).
    SharedEnd,
}
const KINDS: [Kind; 3] = [Kind::Line, Kind::Circle, Kind::Arc];
const MEETINGS: [Meeting; 5] = [Meeting::Crossing, Meeting::Touch, Meeting::EndOn, Meeting::OwnEnd, Meeting::SharedEnd];

/// Why a cell cannot exist, or None.
fn impossible(clicked: Kind, sides: [Meeting; 2], cutter: Kind) -> Option<&'static str> {
    for side in sides {
        let at_own_end = matches!(side, Meeting::OwnEnd | Meeting::SharedEnd);
        if at_own_end && clicked == Kind::Circle {
            return Some("a circle has no end");
        }
        if side == Meeting::Touch && clicked == Kind::Line && cutter == Kind::Line {
            return Some("two lines cross, they do not touch");
        }
        if matches!(side, Meeting::EndOn | Meeting::SharedEnd) && cutter == Kind::Circle {
            return Some("a circle has no end to lie on the curve");
        }
    }
    // An own end has no cutter: those cells are counted once, under the line.
    if sides.iter().all(|&s| s == Meeting::OwnEnd) && cutter != Kind::Line {
        return Some("no cutter at all");
    }
    None
}

fn rot(v: P2, deg: f64) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1]]
}
fn add(a: P2, u: P2, k: f64) -> P2 {
    [a[0] + u[0] * k, a[1] + u[1] * k]
}
fn dist(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

struct Cell {
    d: Document,
    s: ItemId,
    clicked: u32,
    click: P2,
    /// Where each side's meeting is, and the curve cutting it there.
    places: [P2; 2],
    cutters: [Option<u32>; 2],
}

/// A place on the clicked curve: where it is, the unit direction away from the click along
/// the curve, and the unit normal (outward for a round).
fn place(clicked: Kind, left: bool, end: bool) -> (P2, P2, P2) {
    match clicked {
        Kind::Line => {
            let x = if end { 20. } else { 10. };
            let sign = if left { -1. } else { 1. };
            ([sign * x, 0.], [sign, 0.], [0., 1.])
        }
        _ => {
            let deg: f64 = match (left, end) {
                (true, false) => 135.,
                (false, false) => 45.,
                (true, true) => 170.,
                (false, true) => 10.,
            };
            let n = rot([1., 0.], deg);
            let away = if left { rot(n, 90.) } else { rot(n, -90.) };
            ([10. * n[0], 10. * n[1]], away, n)
        }
    }
}

fn arc(d: &mut Document, s: ItemId, c: P2, r: f64, from_deg: f64, to_deg: f64, start: Option<u32>) -> u32 {
    let a = add(c, rot([1., 0.], from_deg), r);
    let b = add(c, rot([1., 0.], to_deg), r);
    let through = add(c, rot([1., 0.], (from_deg + to_deg) / 2.), r);
    let shared: Vec<_> = start.into_iter().map(|p| Shared(0, p)).collect();
    d.sketch_add_path(s, a, &[Segment::Arc { through, to: b }], &shared).unwrap()[0]
}
fn angle(v: P2) -> f64 {
    v[1].atan2(v[0]).to_degrees()
}

fn build(clicked: Kind, sides: [Meeting; 2], cutter: Kind) -> Cell {
    let (mut d, s) = part();
    let id = match clicked {
        Kind::Line => line(&mut d, s, [-20., 0.], [20., 0.]),
        Kind::Circle => circle(&mut d, s, [0., 0.], 10.),
        Kind::Arc => arc(&mut d, s, [0., 0.], 10., 10., 170., None),
    };
    let click = match clicked {
        Kind::Line => [0., 0.],
        _ => [0., 10.],
    };
    let mut places = [[0.; 2]; 2];
    let mut cutters = [None; 2];
    for (i, &side) in sides.iter().enumerate() {
        let left = i == 0;
        let end = matches!(side, Meeting::OwnEnd | Meeting::SharedEnd);
        let (m, out, n) = place(clicked, left, end);
        places[i] = m;
        let own_end = || {
            let (a, b) = ends(&d, s, id);
            let near = |p| dist(xy(&d, s, p), m) < 1e-6;
            if near(a) { a } else { assert!(near(b)); b }
        };
        let cut = match (side, cutter) {
            (Meeting::OwnEnd, _) => None,
            (Meeting::Crossing, Kind::Line) => Some(line(&mut d, s, add(m, n, -4.), add(m, n, 4.))),
            (Meeting::Crossing, Kind::Circle) => Some(circle(&mut d, s, add(add(m, out, 3.), n, 4.), 5.)),
            (Meeting::Crossing, Kind::Arc) => {
                let c = add(add(m, out, 3.), n, 4.);
                let a = angle([m[0] - c[0], m[1] - c[1]]);
                Some(arc(&mut d, s, c, 5., a - 40., a + 40., None))
            }
            (Meeting::Touch, k) => {
                let cut = match k {
                    Kind::Line => line(&mut d, s, add(m, out, -5.), add(m, out, 5.)),
                    Kind::Circle => circle(&mut d, s, add(m, n, 4.), 4.),
                    Kind::Arc => {
                        let a = angle([-n[0], -n[1]]);
                        arc(&mut d, s, add(m, n, 4.), 4., a - 40., a + 40., None)
                    }
                };
                d.sketch_constrain(s, Tangent(cut, id)).unwrap();
                Some(cut)
            }
            (Meeting::EndOn | Meeting::SharedEnd, k) => {
                let shared = (side == Meeting::SharedEnd).then(own_end);
                let cut = match k {
                    Kind::Line => {
                        let shared: Vec<_> = shared.into_iter().map(|p| Shared(0, p)).collect();
                        d.sketch_add_path(s, m, &[Segment::Line { to: add(m, n, 6.) }], &shared).unwrap()[0]
                    }
                    _ => {
                        // A circle through the meeting, square to the clicked curve there,
                        // from the meeting 60 degrees away from it.
                        let c = add(m, out, 5.);
                        let a = angle([-out[0], -out[1]]);
                        let towards = angle(n) - a;
                        let sweep = if towards.rem_euclid(360.) < 180. { 60. } else { -60. };
                        arc(&mut d, s, c, 5., a, a + sweep, shared)
                    }
                };
                if side == Meeting::EndOn {
                    let (p, _) = ends(&d, s, cut);
                    d.sketch_constrain(s, PointOn(p, id)).unwrap();
                }
                Some(cut)
            }
        };
        cutters[i] = cut;
    }
    Cell { d, s, clicked: id, click, places, cutters }
}

/// Every cell that can exist, by the rule above.
fn cells() -> Vec<(Kind, [Meeting; 2], Kind)> {
    let mut all = Vec::new();
    for clicked in KINDS {
        for left in MEETINGS {
            for right in MEETINGS {
                for cutter in KINDS {
                    if impossible(clicked, [left, right], cutter).is_none() {
                        all.push((clicked, [left, right], cutter));
                    }
                }
            }
        }
    }
    all
}

/// What a cell's trim must build, and what it found.
fn check(clicked: Kind, sides: [Meeting; 2], cutter: Kind) -> Result<(), String> {
    let Cell { mut d, s, clicked: id, click, places, cutters } = build(clicked, sides, cutter);
    let diameter = matches!(clicked, Kind::Circle | Kind::Arc).then(|| d.sketch_constrain(s, Diameter(id, 20.)).unwrap());
    let horizontal = (clicked == Kind::Line).then(|| d.sketch_constrain(s, Horizontal(id)).unwrap());
    let length = (clicked == Kind::Line).then(|| d.sketch_constrain(s, Length(id, 40.)).unwrap());
    let curves_before: Vec<u32> = geometry(&d, s).curves.iter().map(|c| c.0).collect();
    let tangents_before = tangents(&d, s);
    let dof_before = freedom(&d, s);
    let result = checked_trim(&mut d, s, id, click);
    // Both sides at the curve's own ends: it meets nothing, and the refusal says so.
    if sides.iter().all(|&m| m == Meeting::OwnEnd) {
        return match result {
            Err(e) if e.contains("meets no other curve") => Ok(()),
            other => Err(format!("expected a refusal, got {other:?}")),
        };
    }
    let receipt = result.map_err(|e| format!("refused: {e}"))?;
    let name = |k: Kind| match k { Kind::Line => "Line", Kind::Circle => "Circle", Kind::Arc => "Arc" };
    if !receipt.starts_with(&format!("Trimmed {} 1 between ", name(clicked))) {
        return Err(format!("receipt {receipt:?}"));
    }
    let g = geometry(&d, s);
    // The pieces left of the clicked curve: the curve itself (kept) and the new curves of its kind.
    let pieces: Vec<(u32, Curve)> = g
        .curves
        .iter()
        .copied()
        .filter(|&(k, c)| {
            (k == id || !curves_before.contains(&k))
                && match (clicked, c) {
                    (Kind::Line, Curve::Line { a, b }) => xy(&d, s, a)[1].abs() < 1e-6 && xy(&d, s, b)[1].abs() < 1e-6,
                    (Kind::Circle | Kind::Arc, Curve::Arc { center, .. }) => dist(xy(&d, s, center), [0., 0.]) < 1e-6,
                    _ => false,
                }
        })
        .collect();
    let whole_gone = sides.iter().all(|&m| matches!(m, Meeting::OwnEnd | Meeting::SharedEnd));
    let expected_pieces = match clicked {
        Kind::Circle => 1,
        _ => sides.iter().filter(|&&m| !matches!(m, Meeting::OwnEnd | Meeting::SharedEnd)).count(),
    };
    if pieces.len() != expected_pieces {
        return Err(format!("{} pieces, expected {expected_pieces}: {pieces:?}", pieces.len()));
    }
    // Nothing of the clicked curve is left between the two meetings: the click is on no piece.
    for &(_, c) in &pieces {
        let (a, b) = c.ends().unwrap();
        let (a, b) = (xy(&d, s, a), xy(&d, s, b));
        let on = match clicked {
            Kind::Line => a[0].min(b[0]) < click[0] && click[0] < a[0].max(b[0]),
            _ => {
                let Curve::Arc { clockwise, .. } = c else { unreachable!() };
                let (sa, sb, sc) = (angle(a), angle(b), angle(click));
                let sweep = |from: f64, to: f64| if clockwise { (from - to).rem_euclid(360.) } else { (to - from).rem_euclid(360.) };
                sweep(sa, sc) < sweep(sa, sb)
            }
        };
        if on {
            return Err("a piece still runs under the click".into());
        }
    }
    // Each interior side: a piece ends at the meeting, tied there to the cutter.
    for (i, &side) in sides.iter().enumerate() {
        if matches!(side, Meeting::OwnEnd | Meeting::SharedEnd) {
            if !whole_gone && pieces.iter().any(|&(_, c)| {
                let (a, b) = c.ends().unwrap();
                [a, b].iter().any(|&p| dist(xy(&d, s, p), places[i]) < 1e-6)
            }) && clicked == Kind::Line
            {
                return Err(format!("side {i}: the removed piece's end is still there"));
            }
            continue;
        }
        let end = pieces.iter().find_map(|&(_, c)| {
            let (a, b) = c.ends().unwrap();
            [a, b].into_iter().find(|&p| dist(xy(&d, s, p), places[i]) < 1e-6)
        });
        let Some(end) = end else { return Err(format!("side {i}: no piece ends at the meeting")) };
        let cutter = cutters[i].unwrap();
        // Tied: an end of the cutter or of a piece of it at that place, or a point on it, or
        // (at a touch) the Tangent at the point, which holds the point on both curves.
        let tied = g.curves.iter().any(|&(k, c)| {
            !pieces.iter().any(|p| p.0 == k) && c.ends().is_some_and(|(a, b)| a == end || b == end)
        }) || g.constraints.iter().any(|&(_, r)| matches!(r, PointOn(p, c) | ArcContact(p, c) if p == end && c == cutter)
            || matches!(r, TangentAt(a, b, p) if p == end && (a == cutter || b == cutter)));
        if !tied {
            return Err(format!("side {i}: the new end {end} is not tied to the cutter"));
        }
    }
    // What is still true stays; only the length of a cut line goes, by its name.
    let kept = relations(&d, s);
    if whole_gone {
        // Nothing of it met anything between its ends: it goes whole, and its relations with it.
        if curve(&d, s, id).is_some() {
            return Err("the curve stayed".into());
        }
        let whole = format!("({} 1 went whole: it met nothing between its ends)", name(clicked));
        for (k, label) in [(diameter, "Diameter 1 = 20 mm "), (horizontal, "Horizontal: Line 1 "), (length, "Length 1 = 40 mm ")] {
            if k.is_some() && !receipt.contains(&format!("{label}{whole}")) {
                return Err(format!("the receipt does not name {label}: {receipt}"));
            }
        }
    } else if let Some(k) = diameter {
        if !g.constraints.iter().any(|&(c, r)| c == k && matches!(r, Diameter(_, v) if v == 20.)) {
            return Err("the diameter did not stay a diameter".into());
        }
    }
    if let Some(k) = horizontal {
        if !whole_gone && !g.constraints.iter().any(|&(c, _)| c == k) {
            return Err("Horizontal went".into());
        }
    }
    if let Some(k) = length {
        if g.constraints.iter().any(|&(c, _)| c == k) {
            return Err("the length of a cut line stayed".into());
        }
        if !receipt.contains("Length 1 = 40 mm (the length of Line 1, which was cut)") && !whole_gone {
            return Err(format!("receipt does not name the length: {receipt}"));
        }
    }
    let tangents_after = kept.iter().filter(|c| matches!(c, Tangent(..) | TangentAt(..))).count();
    if tangents_after != tangents_before && !whole_gone {
        return Err(format!("{tangents_before} Tangent before, {tangents_after} after: {receipt}"));
    }
    if !whole_gone && (receipt.contains("Tangent") || receipt.contains("Diameter") || receipt.contains("Horizontal:")) {
        return Err(format!("the receipt names a relation that stays: {receipt}"));
    }
    if receipt.contains("Removed") && receipt.matches('(').count() != receipt.matches(" (").count() {
        return Err(format!("an item without a reason: {receipt}"));
    }
    // The degrees of freedom: nothing redundant was added, and the count is the shape's own.
    let state = d.sketch_state(s).unwrap();
    if !state.redundant.is_empty() {
        return Err(format!("redundant relations {:?}", state.redundant));
    }
    // By hand: an end with nothing there takes its overhang's freedom with it; an end shared
    // with another curve lets that point off this curve; a cut line's length went. A curve that
    // goes whole takes its own freedom (its own ends, its centre and size, less its dimensions).
    let count = |m| sides.iter().filter(|&&s| s == m).count() as i64;
    let (own, shared) = (count(Meeting::OwnEnd), count(Meeting::SharedEnd));
    let change = match (clicked, whole_gone) {
        (Kind::Circle, _) => 0,
        (Kind::Line, false) => 1 - own + shared,
        (Kind::Arc, false) => -own + shared,
        (Kind::Line, true) => -(2 * own - 2),
        (Kind::Arc, true) => -(2 * own),
    };
    if state.freedom as i64 != dof_before as i64 + change {
        return Err(format!("{dof_before} degrees of freedom before, {} after, {change:+} by hand", state.freedom));
    }
    // Invariants of every sketch the table builds (trim2's second round, ruling A): freedoms
    // never exceed the coordinates, and removing a relation never lowers them.
    let coordinates = 2 * state.points.len() + state.radii.len();
    if state.freedom > coordinates {
        return Err(format!("{} freedoms over {coordinates} coordinates", state.freedom));
    }
    let text = d.to_json();
    for (k, _) in g.constraints.iter() {
        let mut less = Document::from_json(&text).unwrap();
        if less.sketch_unconstrain(s, *k) {
            let after = less.sketch_state(s).map(|x| x.freedom);
            if after.is_some_and(|f| f < state.freedom) {
                return Err(format!("removing relation {k} lowered the freedoms {} to {after:?}", state.freedom));
            }
        }
    }
    roundtrip(&d);
    Ok(())
}

#[test]
fn trim_cuts_wherever_two_curves_meet_and_keeps_what_is_still_true() {
    let cells = cells();
    let mut failed = Vec::new();
    for &(clicked, sides, cutter) in &cells {
        if let Err(why) = check(clicked, sides, cutter) {
            failed.push(format!("{clicked:?} {sides:?} by {cutter:?}: {why}"));
        }
    }
    assert_eq!(cells.len(), 127, "the cells that can exist");
    assert!(failed.is_empty(), "{} of {} cells failed:\n{}", failed.len(), cells.len(), failed.join("\n"));
}

#[test]
fn a_circle_met_at_one_place_only_is_not_cut_and_the_reason_says_what_was_found() {
    for cutter in [Kind::Line, Kind::Circle, Kind::Arc] {
        let Cell { mut d, s, clicked, click, .. } = build(Kind::Circle, [Meeting::Touch, Meeting::Touch], cutter);
        // Take the right touch away: one meeting is left.
        let g = geometry(&d, s);
        let right = g.curves.iter().map(|c| c.0).filter(|&k| k != clicked).last().unwrap();
        d.sketch_remove_curve(s, right).unwrap();
        let before = d.to_json();
        let e = checked_trim(&mut d, s, clicked, click).unwrap_err();
        assert!(e.starts_with("Circle 1 meets ") && e.contains(" at one place only"), "{e}");
        assert_eq!(d.to_json(), before);
    }
}

/// A relation of the whole curve stays when the place it concerns is cut away: a round
/// tangent to a line or an arc that touches only its support (the touch is not on the other
/// curve, so it is no meeting) is trimmed between two crossings round the touch point. The
/// piece left is still tangent to it. A whole circle always holds its touch point: skipped.
#[test]
fn a_tangent_whose_touch_point_is_cut_away_stays_on_the_pieces_left() {
    for clicked in [Kind::Circle, Kind::Arc] {
        for partner in [Kind::Line, Kind::Arc] {
            let Cell { mut d, s, clicked: id, click, .. } = build(clicked, [Meeting::Crossing, Meeting::Crossing], Kind::Line);
            let other = match partner {
                Kind::Line => line(&mut d, s, [3., 10.], [8., 10.]),
                _ => arc(&mut d, s, [0., 14.], 4., 0., 180., None),
            };
            let tangent = d.sketch_constrain(s, Tangent(other, id)).unwrap();
            let size = d.sketch_constrain(s, Diameter(id, 20.)).unwrap();
            let receipt = checked_trim(&mut d, s, id, click).unwrap();
            let g = geometry(&d, s);
            assert!(g.constraints.iter().any(|&(k, _)| k == tangent), "{clicked:?} by {partner:?}: {receipt}");
            assert!(g.constraints.contains(&(size, Diameter(id, 20.))), "{receipt}");
            assert!(!receipt.contains("Tangent"), "{receipt}");
            freedom(&d, s);
            roundtrip(&d);
        }
    }
}
